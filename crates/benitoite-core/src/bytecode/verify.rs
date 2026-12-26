//! コード生成の出力の範囲と生存の情報を確かめるテスト用の検証器（設計書 02-08「Execution procedure」）。
//! 本番の読み込みの経路からは呼ばない。値の種類と実行中の枠は保証しない。

use crate::builtin_catalog::builtin_decl;

use super::instr::Opcode;
use super::liveness::{LiveItem, compute_liveness, reg_use};
use super::program::{
    BuiltinRefIdx, CaptureSource, ConstDesc, CtorIdx, DictRecipe, ImplIdx, OpIdx, Proto, RangeArg,
};

use super::program::{CompiledProgram, ProtoIdx};

/// 検証器が受け付けなかった箇所。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct VerifyError {
    pub proto: ProtoIdx,
    /// 命令の位置。原型の表の不整合では `None`
    pub pc: Option<u32>,
    pub message: String,
}

/// コンパイル済みプログラムを検証する（設計書 02-08「Execution procedure」）。
pub fn verify(program: &CompiledProgram) -> Result<(), VerifyError> {
    verify_tables(program)?;
    for (index, proto) in program.protos.iter().enumerate() {
        let id = ProtoIdx(
            u32::try_from(index)
                .map_err(|_| error(ProtoIdx(0), None, "prototype table is too large"))?,
        );
        verify_proto(program, id, proto)?;
    }
    Ok(())
}

fn error(proto: ProtoIdx, pc: Option<u32>, message: &str) -> VerifyError {
    VerifyError {
        proto,
        pc,
        message: message.to_owned(),
    }
}

fn require(
    valid: bool,
    proto: ProtoIdx,
    pc: Option<u32>,
    message: &str,
) -> Result<(), VerifyError> {
    if valid {
        Ok(())
    } else {
        Err(error(proto, pc, message))
    }
}

fn verify_tables(p: &CompiledProgram) -> Result<(), VerifyError> {
    // 全体の表に属する違反には main（なければ 0）を記録し、命令の位置は付けない。
    let id = p.main.unwrap_or(ProtoIdx(0));
    let check = |valid, message| require(valid, id, None, message);
    check(
        p.main
            .is_none_or(|main| p.proto(main).is_some_and(|p| p.builder_inputs.is_empty())),
        "main prototype is missing",
    )?;
    check(
        u32::try_from(p.ranges.len()).is_ok(),
        "range table is too large",
    )?;
    for external in &p.externals.functions {
        check(
            usize::try_from(external.component)
                .ok()
                .and_then(|i| p.externals.components.get(i))
                .is_some(),
            "external component is missing",
        )?;
        check(
            usize::from(external.arity) == external.spec.params.len(),
            "external arity mismatch",
        )?;
    }
    for (_, proto) in &p.top_fns {
        check(
            p.proto(*proto).is_some_and(|p| p.builder_inputs.is_empty()),
            "top-level prototype is missing or requires builder inputs",
        )?;
    }
    for (index, desc) in p.consts.iter().enumerate() {
        let child = |k: &super::program::ConstIdx| {
            check(
                usize::try_from(k.0).is_ok_and(|i| i < index),
                "constant child must precede its parent",
            )
        };
        match desc {
            ConstDesc::Ctor { ctor, args } => {
                let info = p
                    .ctor(*ctor)
                    .ok_or_else(|| error(id, None, "constant constructor is missing"))?;
                check(
                    args.len() == usize::from(info.arity),
                    "constant constructor arity mismatch",
                )?;
                for k in args {
                    child(k)?;
                }
            }
            ConstDesc::List(items) | ConstDesc::Set(items) => {
                for k in items {
                    child(k)?;
                }
            }
            ConstDesc::Map(items) => {
                for (key, value) in items {
                    child(key)?;
                    child(value)?;
                }
            }
            ConstDesc::Func(proto) => {
                let target = p
                    .proto(*proto)
                    .ok_or_else(|| error(id, None, "constant prototype is missing"))?;
                check(
                    target.captures.is_empty() && target.builder_inputs.is_empty(),
                    "constant function requires captures",
                )?;
            }
            ConstDesc::Dict(imp) => {
                let info = p
                    .impl_info(*imp)
                    .ok_or_else(|| error(id, None, "constant implementation is missing"))?;
                check(
                    info.dict_arity == 0 && info.range_arity == 0,
                    "constant dictionary requires parameters",
                )?;
            }
            ConstDesc::Int(_)
            | ConstDesc::Float(_)
            | ConstDesc::Int8(_)
            | ConstDesc::Int16(_)
            | ConstDesc::Int32(_)
            | ConstDesc::UInt16(_)
            | ConstDesc::UInt32(_)
            | ConstDesc::UInt64(_)
            | ConstDesc::Float32(_)
            | ConstDesc::Str(_)
            | ConstDesc::Char(_)
            | ConstDesc::Bool(_)
            | ConstDesc::Unit
            | ConstDesc::Byte(_)
            | ConstDesc::Decimal { .. } => {}
        }
    }
    for info in &p.traits {
        for parent in &info.supers {
            check(p.trait_info(*parent).is_some(), "supertrait is missing")?;
        }
    }
    for info in &p.impls {
        let trait_info = p
            .trait_info(info.trait_)
            .ok_or_else(|| error(id, None, "implementation trait is missing"))?;
        check(
            info.methods.len() == trait_info.methods.len(),
            "implementation method count mismatch",
        )?;
        check(
            info.supers.len() == trait_info.supers.len(),
            "implementation supertrait count mismatch",
        )?;
        for method in &info.methods {
            check(
                p.proto(*method)
                    .is_some_and(|p| p.builder_inputs.is_empty()),
                "method prototype is missing or requires builder inputs",
            )?;
        }
        // 辞書の式は入れ子になりうるので、Rust の再帰を使わない。
        let mut pending: Vec<_> = info.supers.iter().collect();
        while let Some(recipe) = pending.pop() {
            match recipe {
                DictRecipe::Impl { imp, args, ranges } => {
                    let target = p.impl_info(*imp).ok_or_else(|| {
                        error(id, None, "dictionary recipe implementation is missing")
                    })?;
                    check(
                        args.len() == usize::from(target.dict_arity)
                            && ranges.len() == usize::from(target.range_arity),
                        "dictionary recipe arity mismatch",
                    )?;
                    check(
                        ranges
                            .iter()
                            .all(|r| usize::try_from(*r).is_ok_and(|r| r < p.ranges.len())),
                        "dictionary recipe range is missing",
                    )?;
                    pending.extend(args);
                }
                DictRecipe::Param(index) => check(
                    *index < info.dict_arity,
                    "dictionary recipe parameter is missing",
                )?,
                // Param の型クラスはこの表にない。上位の位置は値の辞書で実行中に確かめる。
                DictRecipe::Super { of, index: _ } => pending.push(of),
            }
        }
    }
    for op in &p.ops {
        check(
            op.builtin.is_none_or(|idx| p.builtin(idx).is_some()),
            "operation builtin reference is missing",
        )?;
    }
    for reference in &p.builtins {
        let decl = builtin_decl(reference.id)
            .ok_or_else(|| error(id, None, "builtin declaration is missing"))?;
        check(reference.arity == decl.arity, "builtin arity mismatch")?;
        let signature = crate::builtin_catalog::table::builtin_range_signature(reference.id)
            .ok_or_else(|| error(id, None, "builtin range signature is missing"))?;
        check(
            reference.ranges.len() == signature.kinds.len(),
            "builtin ranges are invalid",
        )?;
        let mut closed = Vec::new();
        let mut hidden = 0_u16;
        for (range, kind) in reference.ranges.iter().zip(&signature.kinds) {
            match range {
                RangeArg::Closed(range) => {
                    check(range.fits_kind(*kind), "builtin ranges are invalid")?;
                    closed.push(range.clone());
                }
                RangeArg::Hidden(i) => {
                    check(
                        *i == hidden && *i < reference.hidden,
                        "range value index is out of bounds",
                    )?;
                    hidden = hidden
                        .checked_add(1)
                        .ok_or_else(|| error(id, None, "hidden range count overflow"))?;
                }
            }
        }
        let environment = if let Some(plan) = &reference.refine {
            check(
                decl.name == "Refinement.check" && plan.outer_only,
                "invalid refinement builtin plan",
            )?;
            for (i, slot) in plan.env.iter().enumerate() {
                check(
                    matches!(slot.source, crate::types::check_plan::EnvSource::Hidden(index) if usize::from(index) == i),
                    "invalid refinement environment source",
                )?;
            }
            plan.env.len()
        } else {
            0
        };
        check(
            usize::from(hidden).checked_add(environment) == Some(usize::from(reference.hidden)),
            "hidden range count mismatch",
        )?;
        if hidden == 0 {
            check(signature.admits(&closed), "builtin ranges are invalid")?;
        }
        check(
            reference.capability == decl.capability,
            "builtin capability mismatch",
        )?;
        check(
            reference.op.is_none_or(|idx| p.op(idx).is_some()),
            "builtin operation is missing",
        )?;
    }
    for handler in &p.handlers {
        for clause in &handler.clauses {
            check(p.op(clause.op).is_some(), "handler operation is missing")?;
        }
    }
    Ok(())
}

fn verify_proto(p: &CompiledProgram, id: ProtoIdx, proto: &Proto) -> Result<(), VerifyError> {
    let check = |valid, message| require(valid, id, None, message);
    check(!proto.code.is_empty(), "empty prototype")?;
    check(u32::try_from(proto.code.len()).is_ok(), "code is too long")?;
    check(
        proto.num_params <= proto.num_regs && proto.range_params <= proto.num_params,
        "parameters exceed the register window",
    )?;
    check(
        proto.positions.len() == proto.code.len(),
        "position table length mismatch",
    )?;
    check(
        proto.method_traits.len() == proto.code.len(),
        "method trait table length mismatch",
    )?;
    check(
        proto.exit_reports.len() == proto.code.len(),
        "exit report table length mismatch",
    )?;
    for constant in &proto.consts {
        check(
            p.constant(*constant).is_some(),
            "prototype constant is missing",
        )?;
    }
    for handler in &proto.handlers {
        check(
            p.handler(*handler).is_some(),
            "prototype handler is missing",
        )?;
    }
    for (index, instr) in proto.code.iter().enumerate() {
        let pc = u32::try_from(index).map_err(|_| error(id, None, "code is too long"))?;
        let check = |valid, message| require(valid, id, Some(pc), message);
        let opcode = instr
            .opcode()
            .ok_or_else(|| error(id, Some(pc), "unknown opcode"))?;
        let method = proto.method_traits.get(index).copied().flatten();
        check(
            (opcode == Opcode::Method || opcode == Opcode::TailMethod) == method.is_some(),
            "unexpected or missing method trait",
        )?;
        // 空の並びでも始点が窓の終端を越えないことを別に確かめる。
        // reg_use が空の reads に番号を加えない場合にも、スライスの範囲を保証する。
        let range = match opcode {
            Opcode::Ext => p
                .external_call_operands(*instr)
                .map(|call| (call.args_start, call.arg_count)),
            Opcode::Prim | Opcode::Io => p
                .builtin(BuiltinRefIdx(u32::from(instr.b())))
                .and_then(|info| info.arity.checked_add(info.hidden).map(|n| (instr.c(), n))),
            Opcode::Con | Opcode::ConR => p
                .ctor(CtorIdx(u32::from(instr.b())))
                .map(|info| (instr.c(), info.arity)),
            Opcode::Dict => p.impl_info(ImplIdx(u32::from(instr.b()))).and_then(|info| {
                info.dict_arity
                    .checked_add(info.range_arity)
                    .map(|n| (instr.c(), n))
            }),
            Opcode::Perform => p
                .op(OpIdx(u32::from(instr.b())))
                .map(|info| (instr.c(), info.arity)),
            Opcode::List => Some((instr.b(), instr.c())),
            Opcode::Move
            | Opcode::LoadK
            | Opcode::GetCap
            | Opcode::Closure
            | Opcode::Call
            | Opcode::TailCall
            | Opcode::Return
            | Opcode::Escape
            | Opcode::GetDict
            | Opcode::Super
            | Opcode::Method
            | Opcode::TailMethod
            | Opcode::AddI
            | Opcode::SubI
            | Opcode::MulI
            | Opcode::DivI
            | Opcode::ModI
            | Opcode::NegI
            | Opcode::AddF
            | Opcode::SubF
            | Opcode::MulF
            | Opcode::DivF
            | Opcode::NegF
            | Opcode::AddD
            | Opcode::SubD
            | Opcode::MulD
            | Opcode::DivD
            | Opcode::NegD
            | Opcode::Concat
            | Opcode::EqI
            | Opcode::LtI
            | Opcode::LeI
            | Opcode::EqF
            | Opcode::LtF
            | Opcode::LeF
            | Opcode::EqD
            | Opcode::LtD
            | Opcode::LeD
            | Opcode::EqS
            | Opcode::LtS
            | Opcode::LeS
            | Opcode::EqC
            | Opcode::LtC
            | Opcode::LeC
            | Opcode::EqBt
            | Opcode::LtBt
            | Opcode::LeBt
            | Opcode::EqB
            | Opcode::EqV
            | Opcode::Not
            | Opcode::Field
            | Opcode::Jmp
            | Opcode::JmpF
            | Opcode::Switch
            | Opcode::Lazy
            | Opcode::Force
            | Opcode::Update
            | Opcode::Use
            | Opcode::Release
            | Opcode::Handle
            | Opcode::Resume
            | Opcode::BuilderNew
            | Opcode::BuilderAppend
            | Opcode::BuilderAppendAll
            | Opcode::BuilderCopy
            | Opcode::BuilderLength => None,
        };
        if let Some((start, count)) = range {
            check(
                u32::from(start).saturating_add(u32::from(count)) <= u32::from(proto.num_regs),
                "argument range outside window",
            )?;
        }
        // reg_use は全命令の読み書きと、表の arity に従う引数の並びを検査する。
        // 実行器と検証器で引数の数を別々に定義しない。
        reg_use(p, id, pc).map_err(|e| error(e.proto, Some(e.pc), &e.message))?;
        match opcode {
            Opcode::LoadK => check(
                proto.constant(instr.bx()).is_some(),
                "local constant index is missing",
            )?,
            Opcode::GetCap => check(
                usize::from(instr.b()) < proto.captures.len(),
                "capture index is missing",
            )?,
            Opcode::Closure | Opcode::Lazy => {
                let target = p
                    .proto(ProtoIdx(instr.bx()))
                    .ok_or_else(|| error(id, Some(pc), "closure prototype is missing"))?;
                for source in &target.captures {
                    check(
                        match source {
                            CaptureSource::Reg(reg) => *reg < proto.num_regs,
                            CaptureSource::Capture(capture) => {
                                usize::from(*capture) < proto.captures.len()
                            }
                        },
                        "closure capture source is missing",
                    )?;
                }
            }
            Opcode::Switch => {
                let table = proto
                    .switch_table(instr.bx())
                    .ok_or_else(|| error(id, Some(pc), "switch table is missing"))?;
                for offset in table.targets.iter().chain([&table.default]).flatten() {
                    check(
                        jump_in_code(pc, *offset, proto.code.len()),
                        "switch target is outside the code",
                    )?;
                }
            }
            Opcode::Jmp | Opcode::JmpF => check(
                jump_in_code(pc, instr.sbx(), proto.code.len()),
                "jump target is outside the code",
            )?,
            Opcode::Method | Opcode::TailMethod => {
                check(
                    method.is_some_and(|idx| p.trait_info(idx).is_some()),
                    "method trait is missing",
                )?;
            }
            Opcode::Move
            | Opcode::Call
            | Opcode::TailCall
            | Opcode::Return
            | Opcode::Prim
            | Opcode::Io
            | Opcode::Ext
            | Opcode::Escape
            | Opcode::GetDict
            | Opcode::Dict
            | Opcode::Super
            | Opcode::AddI
            | Opcode::SubI
            | Opcode::MulI
            | Opcode::DivI
            | Opcode::ModI
            | Opcode::NegI
            | Opcode::AddF
            | Opcode::SubF
            | Opcode::MulF
            | Opcode::DivF
            | Opcode::NegF
            | Opcode::AddD
            | Opcode::SubD
            | Opcode::MulD
            | Opcode::DivD
            | Opcode::NegD
            | Opcode::Concat
            | Opcode::EqI
            | Opcode::LtI
            | Opcode::LeI
            | Opcode::EqF
            | Opcode::LtF
            | Opcode::LeF
            | Opcode::EqD
            | Opcode::LtD
            | Opcode::LeD
            | Opcode::EqS
            | Opcode::LtS
            | Opcode::LeS
            | Opcode::EqC
            | Opcode::LtC
            | Opcode::LeC
            | Opcode::EqBt
            | Opcode::LtBt
            | Opcode::LeBt
            | Opcode::EqB
            | Opcode::EqV
            | Opcode::Not
            | Opcode::Con
            | Opcode::List
            | Opcode::Field
            | Opcode::ConR
            | Opcode::Force
            | Opcode::Update
            | Opcode::Use
            | Opcode::Release
            | Opcode::Handle
            | Opcode::Perform
            | Opcode::Resume
            | Opcode::BuilderNew
            | Opcode::BuilderAppend
            | Opcode::BuilderAppendAll
            | Opcode::BuilderCopy
            | Opcode::BuilderLength => {}
        }
        if index.saturating_add(1) == proto.code.len() {
            check(
                matches!(
                    opcode,
                    Opcode::Return
                        | Opcode::TailCall
                        | Opcode::TailMethod
                        | Opcode::Escape
                        | Opcode::Jmp
                        | Opcode::Switch
                ),
                "last instruction falls through",
            )?;
        }
    }
    super::builders::analyze(p, id).map_err(|e| error(e.proto, Some(e.pc), &e.message))?;
    verify_live(id, proto)?;
    let computed = compute_liveness(p, id).map_err(|e| error(e.proto, Some(e.pc), &e.message))?;
    require(
        proto.live == computed,
        id,
        None,
        "liveness does not match the code",
    )?;
    require(
        proto
            .live
            .live_in_at(0)
            .is_some_and(|regs| regs.iter().all(|reg| *reg < proto.num_params)),
        id,
        Some(0),
        "entry reads a non-parameter register",
    )
}

fn jump_in_code(pc: u32, offset: i32, len: usize) -> bool {
    i64::from(pc)
        .checked_add(1)
        .and_then(|n| n.checked_add(i64::from(offset)))
        .and_then(|n| usize::try_from(n).ok())
        .is_some_and(|n| n < len)
}

fn verify_live(id: ProtoIdx, proto: &Proto) -> Result<(), VerifyError> {
    let live = &proto.live;
    let check = |valid, message| require(valid, id, None, message);
    for (starts, len) in [
        (&live.starts, live.items.len()),
        (&live.live_in_starts, live.live_in.len()),
    ] {
        check(
            starts.len() == proto.code.len().saturating_add(1),
            "liveness starts length mismatch",
        )?;
        check(
            starts.first() == Some(&0)
                && starts
                    .last()
                    .is_some_and(|last| usize::try_from(*last) == Ok(len)),
            "liveness endpoints mismatch",
        )?;
        check(
            starts.windows(2).all(|pair| pair.first() <= pair.get(1)),
            "liveness starts are not monotonic",
        )?;
    }
    check(
        live.call_writes.len() == proto.code.len(),
        "call writes length mismatch",
    )?;
    check(
        live.call_writes
            .iter()
            .flatten()
            .all(|reg| *reg < proto.num_regs),
        "call write register outside window",
    )?;
    check(
        live.items.iter().all(|item| match item {
            LiveItem::Dead { reg } | LiveItem::LastUse { reg, .. } => *reg < proto.num_regs,
            LiveItem::Builder(local) => *local < proto.builder_slots,
        }),
        "liveness item outside window",
    )?;
    for index in 0..proto.code.len() {
        let pc = u32::try_from(index).map_err(|_| error(id, None, "code is too long"))?;
        let regs = live
            .live_in_at(pc)
            .ok_or_else(|| error(id, Some(pc), "live-in range is missing"))?;
        require(
            regs.iter().all(|reg| *reg < proto.num_regs)
                && regs.windows(2).all(|pair| pair.first() < pair.get(1)),
            id,
            Some(pc),
            "live-in registers are outside window or unordered",
        )?;
    }
    Ok(())
}

#[cfg(test)]
// 検証器の公開の結果を確かめる。壊した表と位置を直接指定する準備には添字と panic を使う。
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::base::{BindingId, SourceTable};
    use crate::builtin_catalog::Capability;
    use crate::builtin_catalog::{BuiltinId, lookup_builtin};
    use crate::bytecode::instr::Instr;
    use crate::bytecode::liveness::LiveInfo;
    use crate::bytecode::program::*;
    use std::sync::Arc;

    fn proto(code: Vec<Instr>, params: u16, regs: u16) -> Proto {
        Proto {
            name: "fixture".into(),
            origin: ProtoOrigin::UserFn,
            span: None,
            definition: None,
            boundary: true,
            positions: vec![None; code.len()],
            method_traits: vec![None; code.len()],
            exit_reports: vec![None; code.len()],
            code,
            consts: vec![ConstIdx(0)],
            switch_tables: vec![SwitchTable {
                targets: vec![Some(0)],
                default: Some(0),
            }],
            handlers: vec![HandlerIdx(0)],
            num_regs: regs,
            num_params: params,
            range_params: 0,
            captures: vec![CaptureSource::Reg(0)],
            builder_slots: 0,
            builder_sites: Vec::new(),
            builder_inputs: Vec::new(),
            builder_parent: None,
            live: LiveInfo::default(),
        }
    }

    // 関門: 隠れた値の番号は引数の並びの範囲内で、宣言順に並ぶ必要がある。
    // 公開の検証器を通し、表の有効な列と壊した列を同じ入口で比べる。
    #[test]
    fn range_value_index_is_checked() {
        let mut builder = crate::bytecode::asm::ProgramBuilder::new();
        let main = builder.proto("main", 2, 3).unwrap();
        let b = builder
            .named_builtin("Scope.pathInValue", 1, Capability::Pure, None)
            .unwrap();
        builder.program.builtins[usize::try_from(b.0).unwrap()].ranges = vec![RangeArg::Hidden(0)];
        builder.program.builtins[usize::try_from(b.0).unwrap()].hidden = 1;
        builder
            .code(main)
            .unwrap()
            .op(Opcode::Prim, 2, u16::try_from(b.0).unwrap(), 0);
        builder.code(main).unwrap().ret(2);
        let mut program = builder.finish(main).unwrap();
        verify(&program).unwrap();
        for (hidden, index, expected) in [
            (0, 0, "range value index is out of bounds"),
            (1, 1, "range value index is out of bounds"),
            (1, u16::MAX, "range value index is out of bounds"),
            (2, 0, "hidden range count mismatch"),
        ] {
            program.builtins[usize::try_from(b.0).unwrap()].hidden = hidden;
            program.builtins[usize::try_from(b.0).unwrap()].ranges = vec![RangeArg::Hidden(index)];
            assert_eq!(verify(&program).unwrap_err().message, expected);
        }
    }

    fn refresh(p: &mut CompiledProgram) {
        for index in 0..p.protos.len() {
            p.protos[index].live =
                compute_liveness(p, ProtoIdx(u32::try_from(index).unwrap())).unwrap();
        }
    }

    fn fixture(instr: Instr) -> CompiledProgram {
        let mut main = proto(vec![instr, Instr::abc(Opcode::Return, 0, 0, 0)], 16, 16);
        if matches!(instr.opcode(), Some(Opcode::Method | Opcode::TailMethod)) {
            main.method_traits[0] = Some(TraitIdx(0));
        }
        if matches!(
            instr.opcode(),
            Some(
                Opcode::BuilderNew
                    | Opcode::BuilderAppend
                    | Opcode::BuilderAppendAll
                    | Opcode::BuilderCopy
                    | Opcode::BuilderLength
            )
        ) {
            main.origin = ProtoOrigin::UserHandleBody;
            main.builder_slots = 1;
            main.builder_sites = vec![super::super::program::BuilderSite {
                local: 0,
                kind: crate::resolve::builders::BuilderClass::String,
                args: if matches!(
                    instr.opcode(),
                    Some(Opcode::BuilderAppend | Opcode::BuilderAppendAll)
                ) {
                    vec![0]
                } else {
                    vec![]
                },
            }];
            if instr.opcode() != Some(Opcode::BuilderNew) {
                main.builder_inputs = vec![super::super::program::BuilderInput {
                    source: 0,
                    target: 0,
                    kind: crate::resolve::builders::BuilderClass::String,
                }];
            }
        }
        let mut captured = proto(
            vec![
                Instr::abc(Opcode::GetCap, 0, 0, 0),
                Instr::abc(Opcode::Return, 0, 0, 0),
            ],
            0,
            1,
        );
        captured.captures = vec![CaptureSource::Reg(0), CaptureSource::Capture(0)];
        let mut method = proto(vec![Instr::abc(Opcode::Return, 0, 0, 0)], 1, 1);
        method.captures.clear();
        let entry = main.builder_inputs.is_empty().then_some(ProtoIdx(0));
        let mut p = CompiledProgram {
            entry_bases: Default::default(),
            ranges: Vec::new(),
            externals: Default::default(),
            protos: vec![main, captured, method],
            consts: vec![ConstDesc::Unit],
            top_fns: vec![(BindingId(0), ProtoIdx(2))],
            ctors: vec![CtorInfo {
                type_name: "T".into(),
                ctor_name: "C".into(),
                tag: 0,
                arity: 1,
            }],
            traits: vec![TraitInfo {
                name: "T".into(),
                methods: vec![MethodInfo {
                    name: "m".into(),
                    arity: 1,
                }],
                supers: vec![TraitIdx(0)],
            }],
            impls: vec![ImplInfo {
                name: "T[Unit]".into(),
                trait_: TraitIdx(0),
                dict_arity: 1,
                range_arity: 0,
                methods: vec![ProtoIdx(2)],
                supers: vec![DictRecipe::Param(0)],
            }],
            ops: vec![OpInfo {
                name: "Console.writeLine".into(),
                effect: "Console.Write".into(),
                arity: 1,
                builtin: Some(BuiltinRefIdx(1)),
            }],
            builtins: vec![
                BuiltinRef {
                    refine: None,
                    hidden: 0,
                    ranges: vec![],
                    id: lookup_builtin("String.byteLength").unwrap(),
                    arity: 1,
                    capability: Capability::Pure,
                    op: None,
                },
                BuiltinRef {
                    refine: None,
                    hidden: 0,
                    ranges: vec![],
                    id: lookup_builtin("Benitoite.IO.Console.writeLine").unwrap(),
                    arity: 1,
                    capability: Capability::Io,
                    op: Some(OpIdx(0)),
                },
            ],
            handlers: vec![HandlerDesc {
                clauses: vec![ClauseDesc {
                    op: OpIdx(0),
                    tail_resumptive: false,
                }],
            }],
            main: entry,
            main_kind: MainKind::Unit,
            sources: Arc::new(SourceTable::new()),
        };
        let source = Arc::new(crate::external_decl::ComponentSource {
            display: "x.wasm".into(),
            bytes: Arc::from([]),
        });
        p.externals.components.push(Arc::clone(&source));
        p.externals
            .functions
            .push(crate::bytecode::program::ExternalRef {
                spec: Arc::new(crate::external_decl::ExternalSpec {
                    result_check: None,
                    adapter: None,
                    id: 0,
                    function: "f".into(),
                    component: source,
                    instance: None,
                    export: "f".into(),
                    params: vec![crate::external_decl::WitPlan::S64],
                    result: Some(crate::external_decl::WitPlan::S64),
                    route: crate::external_decl::ExternalRoute::of(
                        &[crate::external_decl::WitPlan::S64; 1],
                        Some(&crate::external_decl::WitPlan::S64),
                    ),
                }),
                component: 0,
                arity: 1,
            });
        refresh(&mut p);
        p
    }

    // 関門: 74 命令の読み書きと表から求める引数の数の契約を verify の境界で守る。
    // 生存解析のテストは検証器の受理・拒否、VerifyError の位置を確かめていない。
    #[test]
    fn every_opcode_accepts_valid_operands_and_rejects_outside_registers() {
        let mut tested = 0;
        for byte in 0..=u8::MAX {
            let Some(op) = Instr(u64::from(byte)).opcode() else {
                continue;
            };
            let instr = if matches!(
                op,
                Opcode::BuilderNew
                    | Opcode::BuilderAppend
                    | Opcode::BuilderAppendAll
                    | Opcode::BuilderCopy
                    | Opcode::BuilderLength
            ) {
                Instr::abx(op, if op == Opcode::BuilderNew { 0 } else { 1 }, 0)
            } else if op == Opcode::Closure || op == Opcode::Lazy {
                Instr::abx(op, 1, 1)
            } else if op == Opcode::Io {
                Instr::abc(op, 1, 1, 0)
            } else if op == Opcode::Jmp || op == Opcode::JmpF {
                Instr::asbx(op, 0, 0)
            } else if op == Opcode::LoadK || op == Opcode::Switch {
                Instr::abx(op, 1, 0)
            } else {
                Instr::abc(op, 1, 0, 0)
            };
            let p = fixture(instr);
            assert_eq!(verify(&p), Ok(()), "{op:?}");
            let usage = reg_use(&p, ProtoIdx(0), 0).unwrap();
            if usage.write.is_some()
                || matches!(
                    op,
                    Opcode::Return | Opcode::Escape | Opcode::JmpF | Opcode::Switch | Opcode::Use
                )
            {
                let mut broken = fixture(instr);
                broken.protos[0].code[0] = Instr((instr.0 & !(0xffff << 8)) | (16 << 8));
                let err = verify(&broken).unwrap_err();
                assert_eq!((err.proto, err.pc), (ProtoIdx(0), Some(0)), "{op:?}");
                assert!(err.message.contains("window"), "{op:?}: {err:?}");
            }
            tested += 1;
        }
        assert_eq!(tested, 74);
        // 空の引数の並びは窓の終端から始めてよい。
        let p = fixture(Instr::abc(Opcode::List, 1, 16, 0));
        assert_eq!(verify(&p), Ok(()));
    }

    type Mutation = (&'static str, Option<u32>, fn(&mut CompiledProgram));

    // 関門: 範囲を省く根拠となる各表と生存の情報を一か所ずつ壊す。別の検査に
    // 拒まれても通らないように、違反の種類と命令の位置も確認する。
    #[test]
    fn rejects_table_and_liveness_contract_violations_at_the_right_site() {
        let cases: &[Mutation] = &[
            ("main prototype", None, |p| p.main = Some(ProtoIdx(99))),
            ("top-level prototype", None, |p| {
                p.top_fns[0].1 = ProtoIdx(99)
            }),
            ("parameters", None, |p| p.protos[0].num_params = 17),
            ("position table", None, |p| {
                p.protos[0].positions.pop();
            }),
            ("method trait table", None, |p| {
                p.protos[0].method_traits.pop();
            }),
            ("empty prototype", None, |p| p.protos[0].code.clear()),
            ("prototype constant", None, |p| {
                p.protos[0].consts[0] = ConstIdx(99)
            }),
            ("prototype handler", None, |p| {
                p.protos[0].handlers[0] = HandlerIdx(99)
            }),
            ("unknown opcode", Some(0), |p| {
                p.protos[0].code[0] = Instr(255)
            }),
            ("local constant", Some(0), |p| {
                p.protos[0].code[0] = Instr::abx(Opcode::LoadK, 1, 99)
            }),
            ("capture index", Some(0), |p| {
                p.protos[0].code[0] = Instr::abc(Opcode::GetCap, 1, 99, 0)
            }),
            ("captured prototype", Some(0), |p| {
                p.protos[0].code[0] = Instr::abx(Opcode::Closure, 1, 99)
            }),
            ("closure capture", Some(0), |p| {
                p.protos[0].code[0] = Instr::abx(Opcode::Closure, 1, 1);
                p.protos[1].captures[1] = CaptureSource::Capture(99);
            }),
            ("window", Some(0), |p| {
                p.protos[0].code[0] = Instr::abx(Opcode::Closure, 1, 1);
                p.protos[1].captures[0] = CaptureSource::Reg(99);
            }),
            ("jump target", Some(0), |p| {
                p.protos[0].code[0] = Instr::asbx(Opcode::Jmp, 0, -2)
            }),
            ("jump target", Some(0), |p| {
                p.protos[0].code[0] = Instr::asbx(Opcode::JmpF, 0, i32::MAX)
            }),
            ("switch table", Some(0), |p| {
                p.protos[0].code[0] = Instr::abx(Opcode::Switch, 0, 99)
            }),
            ("switch target", Some(0), |p| {
                p.protos[0].code[0] = Instr::abx(Opcode::Switch, 0, 0);
                p.protos[0].switch_tables[0].targets[0] = Some(-2);
            }),
            ("switch target", Some(0), |p| {
                p.protos[0].code[0] = Instr::abx(Opcode::Switch, 0, 0);
                p.protos[0].switch_tables[0].default = Some(i32::MAX);
            }),
            ("falls through", Some(1), |p| {
                p.protos[0].code[1] = Instr::abc(Opcode::Move, 0, 1, 0)
            }),
            ("unexpected or missing method", Some(0), |p| {
                p.protos[0].method_traits[0] = Some(TraitIdx(0))
            }),
            ("unexpected or missing method", Some(0), |p| {
                p.protos[0].code[0] = Instr::abc(Opcode::Method, 1, 0, 0)
            }),
            ("trait or method", Some(0), |p| {
                p.protos[0].code[0] = Instr::abc(Opcode::Method, 1, 0, 99);
                p.protos[0].method_traits[0] = Some(TraitIdx(0));
            }),
            ("trait or method", Some(0), |p| {
                p.protos[0].code[0] = Instr::abc(Opcode::TailMethod, 0, 0, 0);
                p.protos[0].method_traits[0] = Some(TraitIdx(99));
            }),
            ("constructor is missing", Some(0), |p| {
                p.protos[0].code[0] = Instr::abc(Opcode::Con, 1, 99, 0)
            }),
            ("implementation is missing", Some(0), |p| {
                p.protos[0].code[0] = Instr::abc(Opcode::Dict, 1, 99, 0)
            }),
            ("operation is missing", Some(0), |p| {
                p.protos[0].code[0] = Instr::abc(Opcode::Perform, 1, 99, 0)
            }),
            ("builtin reference is missing", Some(0), |p| {
                p.protos[0].code[0] = Instr::abc(Opcode::Prim, 1, 99, 0)
            }),
            ("handler descriptor", Some(0), |p| {
                p.protos[0].code[0] = Instr::abc(Opcode::Handle, 1, 0, 99)
            }),
            ("argument range", Some(0), |p| {
                p.protos[0].code[0] = Instr::abc(Opcode::List, 1, 17, 0)
            }),
            ("window", Some(0), |p| {
                p.protos[0].code[0] = Instr::abc(Opcode::Call, 1, 15, 1)
            }),
            ("argument range", Some(0), |p| {
                p.protos[0].code[0] = Instr::abc(Opcode::Con, 1, 0, 16)
            }),
            ("window", Some(0), |p| {
                p.protos[0].code[0] = Instr::abc(Opcode::Handle, 1, 15, 0)
            }),
            ("liveness starts length", None, |p| {
                p.protos[0].live.starts.pop();
            }),
            ("liveness endpoints", None, |p| {
                p.protos[0].live.starts[0] = 1
            }),
            ("liveness endpoints", None, |p| {
                p.protos[0].live.live_in_starts[2] = u32::MAX
            }),
            ("not monotonic", None, |p| {
                p.protos[0].live.starts[1] = u32::MAX
            }),
            ("liveness item", None, |p| {
                p.protos[0].live.items[0] = LiveItem::Dead { reg: 16 }
            }),
            ("call writes length", None, |p| {
                p.protos[0].live.call_writes.clear()
            }),
            ("call write register", None, |p| {
                p.protos[0].live.call_writes[0] = Some(16)
            }),
            ("live-in registers", Some(0), |p| {
                p.protos[0].live.live_in[0] = 16
            }),
            ("liveness does not match", None, |p| {
                p.protos[0].live.call_writes[0] = Some(1)
            }),
            ("supertrait is missing", None, |p| {
                p.traits[0].supers[0] = TraitIdx(99)
            }),
            ("implementation trait", None, |p| {
                p.impls[0].trait_ = TraitIdx(99)
            }),
            ("method count", None, |p| p.impls[0].methods.clear()),
            ("supertrait count", None, |p| p.impls[0].supers.clear()),
            ("method prototype", None, |p| {
                p.impls[0].methods[0] = ProtoIdx(99)
            }),
            ("recipe implementation", None, |p| {
                p.impls[0].supers[0] = DictRecipe::Impl {
                    imp: ImplIdx(99),
                    args: vec![],
                    ranges: vec![],
                }
            }),
            ("recipe arity", None, |p| {
                p.impls[0].supers[0] = DictRecipe::Impl {
                    imp: ImplIdx(0),
                    args: vec![],
                    ranges: vec![],
                }
            }),
            ("recipe parameter", None, |p| {
                p.impls[0].supers[0] = DictRecipe::Super {
                    of: Box::new(DictRecipe::Param(1)),
                    index: 0,
                }
            }),
            ("operation builtin", None, |p| {
                p.ops[0].builtin = Some(BuiltinRefIdx(99))
            }),
            ("builtin declaration", None, |p| {
                p.builtins[0].id = BuiltinId(u16::MAX)
            }),
            ("builtin arity", None, |p| p.builtins[0].arity = 2),
            ("builtin capability", None, |p| {
                p.builtins[0].capability = Capability::Io
            }),
            ("builtin operation", None, |p| {
                p.builtins[0].op = Some(OpIdx(99))
            }),
            ("handler operation", None, |p| {
                p.handlers[0].clauses[0].op = OpIdx(99)
            }),
        ];
        for (message, pc, mutate) in cases {
            let mut p = fixture(Instr::abc(Opcode::Move, 1, 0, 0));
            assert_eq!(verify(&p), Ok(()));
            mutate(&mut p);
            let err = verify(&p).unwrap_err();
            assert_eq!(
                (err.proto, err.pc),
                (p.main.unwrap_or(ProtoIdx(0)), *pc),
                "{message}: {err:?}"
            );
            assert!(err.message.contains(message), "expected {message}: {err:?}");
        }
        for desc in [
            ConstDesc::Ctor {
                ctor: CtorIdx(99),
                args: vec![],
            },
            ConstDesc::Ctor {
                ctor: CtorIdx(0),
                args: vec![],
            },
            ConstDesc::Ctor {
                ctor: CtorIdx(0),
                args: vec![ConstIdx(1)],
            },
            ConstDesc::List(vec![ConstIdx(1)]),
            ConstDesc::Set(vec![ConstIdx(1)]),
            ConstDesc::Map(vec![(ConstIdx(0), ConstIdx(1))]),
            ConstDesc::Map(vec![(ConstIdx(1), ConstIdx(0))]),
            ConstDesc::Func(ProtoIdx(99)),
            ConstDesc::Func(ProtoIdx(1)),
            ConstDesc::Dict(ImplIdx(99)),
            ConstDesc::Dict(ImplIdx(0)),
        ] {
            let mut p = fixture(Instr::abc(Opcode::Move, 1, 0, 0));
            p.consts.push(desc);
            let err = verify(&p).unwrap_err();
            assert_eq!(err.pc, None);
            assert!(err.message.starts_with("constant"), "{err:?}");
        }
        let mut p = fixture(Instr::abc(Opcode::Move, 1, 0, 0));
        p.protos[0].num_params = 0;
        refresh(&mut p);
        let err = verify(&p).unwrap_err();
        assert_eq!((err.proto, err.pc), (ProtoIdx(0), Some(0)));
        assert!(err.message.contains("entry reads"));

        let mut p = fixture(Instr::abc(Opcode::AddI, 1, 0, 2));
        assert_eq!(verify(&p), Ok(()));
        assert_eq!(p.protos[0].live.live_in_at(0), Some([0, 2].as_slice()));
        p.protos[0].live.live_in.swap(0, 1);
        let err = verify(&p).unwrap_err();
        assert_eq!((err.proto, err.pc), (ProtoIdx(0), Some(0)));
        assert!(err.message.contains("unordered"));
    }
    #[test]
    fn exit_report_tables_keep_reads_and_reject_malformed_sites() {
        fn reported() -> CompiledProgram {
            let mut p = fixture(Instr::abc(Opcode::Io, 3, 0, 0));
            let id = lookup_builtin("Benitoite.IO.Process.exit").unwrap();
            p.builtins[0].id = id;
            p.builtins[0].arity = 1;
            p.builtins[0].capability = crate::builtin_catalog::Capability::Io;
            p.builtins[0].op = None;
            let at = crate::base::Span {
                file: crate::base::FileId(0),
                start: crate::base::BytePos(0),
                end: crate::base::BytePos(1),
            };
            p.protos[0].exit_reports[0] = Some(ExitReportSite {
                cause_reg: 1,
                message_reg: Some(1),
                span: at,
            });
            refresh(&mut p);
            p
        }
        let mut p = reported();
        let at = p.protos[0].exit_reports[0].unwrap().span;
        for message in [None, Some(2), Some(1)] {
            p.protos[0].exit_reports[0] = Some(ExitReportSite {
                cause_reg: 1,
                message_reg: message,
                span: at,
            });
            refresh(&mut p);
            verify(&p).unwrap();
            let mut expected = vec![0, 1];
            expected.extend(message);
            assert_eq!(reg_use(&p, ProtoIdx(0), 0).unwrap().reads, expected);
            let live = p.protos[0].live.live_in_at(0).unwrap();
            assert!(live.contains(&1));
            if let Some(reg) = message {
                assert!(live.contains(&reg));
            }
            for reg in std::iter::once(1).chain(message) {
                assert!(!p.protos[0].live.at(0).iter().any(|item| match item {
                    LiveItem::LastUse { reg: r, .. } | LiveItem::Dead { reg: r } => *r == reg,
                    LiveItem::Builder(_) => false,
                }));
            }
        }
        for change in 0..7 {
            let mut broken = reported();
            let expected = match change {
                0 => {
                    broken.protos[0].exit_reports.pop();
                    assert!(reg_use(&broken, ProtoIdx(0), 0).is_err());
                    assert!(compute_liveness(&broken, ProtoIdx(0)).is_err());
                    "exit report table length"
                }
                1 => {
                    broken.protos[0].exit_reports[0].as_mut().unwrap().cause_reg = 16;
                    "register is outside"
                }
                2 => {
                    broken.protos[0].exit_reports[0]
                        .as_mut()
                        .unwrap()
                        .message_reg = Some(16);
                    "register is outside"
                }
                3 => {
                    broken.protos[0].code[0] = Instr::abc(Opcode::Prim, 3, 0, 0);
                    "exit report requires canonical"
                }
                4 => {
                    broken.builtins[0].id =
                        lookup_builtin("Benitoite.IO.Console.writeLine").unwrap();
                    "exit report requires canonical"
                }
                5 => {
                    broken.protos[0].exit_reports[1] = broken.protos[0].exit_reports[0];
                    "exit report requires canonical"
                }
                _ => {
                    broken.protos[0].exit_reports[0] = None;
                    "liveness does not match"
                }
            };
            let error = verify(&broken).unwrap_err();
            assert!(error.message.contains(expected), "case {change}: {error:?}");
        }
    }
}
