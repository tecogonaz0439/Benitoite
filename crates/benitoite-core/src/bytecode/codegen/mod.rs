//! 下位 IR をレジスタ型の命令へ移す（設計書 02-07「Code generation」）。
//! 表をすべて埋めてから生存の情報を求める。

mod analysis;
mod emit;
mod state;
mod tables;

use super::instr::{Instr, Opcode};
use super::liveness::{LiveInfo, compute_liveness};
use super::program::*;
use crate::base::{BindingId, NodeId, SourceTable, Span};
use crate::builtin_catalog::BuiltinId;
use crate::builtin_catalog::Capability;
use crate::diag::{DiagBuilder, DiagCode, Diagnostic};
use crate::ir::InternalError;
use crate::ir::core_ir::*;
use crate::ir::lower_ir::*;
use crate::types::builtin::BuiltinTypeId;
use crate::types::{ConstValue, EffectName, Ty, TyCon, TypeArg, TypeArgs};
use analysis::{BodyAnalysis, Key, Node, Reads};
use state::{FnGen, Loc, Target, count, internal, r16, relative};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

/// コード生成の失敗。
#[derive(Debug)]
pub enum CodegenError {
    /// 処理系の制限（原型ごとの L0101〜L0104 と、設計書 02-07「Implementation limits」の表の大きさの制限 L0105〜L0111）。原型ごとの同じ制限は当たった定義ごとに一つ、表の大きさの制限は表ごとに一つ
    Limit(Vec<Diagnostic>),
    Internal(InternalError),
}

type CgResult<T> = Result<T, Box<CodegenError>>;

/// 下位 IR からコンパイル済みプログラムを作る（設計書 02-07「Code generation」）。
pub fn codegen(
    program: &LowerProgram,
    sources: Arc<SourceTable>,
) -> Result<CompiledProgram, CodegenError> {
    generate(program, sources).map_err(|e| *e)?
}

fn generate(
    input: &LowerProgram,
    sources: Arc<SourceTable>,
) -> CgResult<Result<CompiledProgram, CodegenError>> {
    let mut g = Gen::new(input, sources);
    // テストの入口は後から top_fns で選ばれるので、各トップレベル定義の契約を保存する。
    // 全ての定義の要求を一度の走査で求める（定義ごとに到達を辿り直さない）。
    let entries = input.defs.iter().map(|def| def.binding).collect::<Vec<_>>();
    let mut required = crate::ir::required::required_bases_for(input, &entries)
        .map_err(|e| Box::new(CodegenError::Internal(e)))?;
    // 相互再帰と後の定義への参照のため、本体より先に番号を振る。
    for def in &input.defs {
        let index = g.reserve_proto()?;
        if g.def_protos.insert(def.binding, index).is_some() {
            return Err(internal("duplicate top-level binding"));
        }
        g.out.top_fns.push((def.binding, index));
        let bases = required
            .remove(&def.binding)
            .ok_or_else(|| internal("missing required bases of a top-level definition"))?;
        g.out.entry_bases.insert(index, bases);
    }
    for imp in &input.impls {
        let mut methods = Vec::new();
        for _ in &imp.methods {
            methods.push(g.reserve_proto()?);
        }
        if g.method_protos.insert(imp.impl_decl, methods).is_some() {
            return Err(internal("duplicate implementation"));
        }
    }
    for def in &input.defs {
        let index = *g
            .def_protos
            .get(&def.binding)
            .ok_or_else(|| internal("missing definition prototype"))?;
        g.definition(def, index)?;
        g.drain_bodies()?;
    }
    for imp in &input.impls {
        let indices = g
            .method_protos
            .get(&imp.impl_decl)
            .cloned()
            .ok_or_else(|| internal("missing method prototypes"))?;
        for (def, index) in imp.methods.iter().zip(indices) {
            g.definition(def, index)?;
            g.drain_bodies()?;
        }
    }
    g.out.main = input
        .main
        .map(|id| {
            g.def_protos
                .get(&id)
                .copied()
                .ok_or_else(|| internal("missing main prototype"))
        })
        .transpose()?;
    g.out.main_kind = if g.out.main.is_some() && input.main_returns_result {
        MainKind::Result
    } else {
        MainKind::Unit
    };
    if !g.diags.is_empty() {
        return Ok(Err(CodegenError::Limit(g.diags)));
    }
    if g.filled.iter().any(|filled| !filled) {
        return Err(internal("unfilled prototype slot"));
    }
    // 捕捉と命令の引数の数は表から引くので、表の生成の途中では計算しない。
    for i in 0..g.out.protos.len() {
        let live = compute_liveness(&g.out, ProtoIdx(count(i)?))
            .map_err(|e| internal(format!("liveness: {e:?}")))?;
        g.out
            .protos
            .get_mut(i)
            .ok_or_else(|| internal("missing prototype"))?
            .live = live;
    }
    Ok(Ok(g.out))
}

type BuiltinProtoKey = (
    BuiltinId,
    Vec<TypeArg>,
    Vec<Option<crate::types::scope::expr::RangeExpr>>,
);

struct Gen<'p> {
    input: &'p LowerProgram,
    out: CompiledProgram,
    filled: Vec<bool>,
    body_parents: HashMap<ProtoIdx, ProtoIdx>,
    def_protos: HashMap<BindingId, ProtoIdx>,
    method_protos: HashMap<NodeId, Vec<ProtoIdx>>,
    builtin_protos: HashMap<BuiltinProtoKey, ProtoIdx>,
    op_protos: HashMap<BindingId, ProtoIdx>,
    const_index: HashMap<tables::ConstKey, ConstIdx>,
    const_refs: HashMap<BindingId, ConstIdx>,
    ctor_index: HashMap<(BindingId, u32), CtorIdx>,
    trait_index: HashMap<BindingId, TraitIdx>,
    impl_index: HashMap<NodeId, ImplIdx>,
    op_index: HashMap<BindingId, OpIdx>,
    builtin_index: HashMap<tables::BuiltinKey, BuiltinRefIdx>,
    external_index: HashMap<u32, u32>,
    diags: Vec<Diagnostic>,
    limit_keys: HashSet<(DiagCode, String)>,
    definition_limit_keys: HashSet<(DiagCode, Span)>,
    pending: VecDeque<PendingBody<'p>>,
    instruction_counts: HashMap<BindingId, std::rc::Rc<std::cell::Cell<usize>>>,
}

struct PendingBody<'p> {
    index: ProtoIdx,
    body: &'p LComp,
    inner: Box<FnGen<'p>>,
    name: String,
    origin: ProtoOrigin,
    span: Span,
    params: u32,
}

impl<'p> Gen<'p> {
    fn new(input: &'p LowerProgram, sources: Arc<SourceTable>) -> Self {
        Self {
            input,
            out: CompiledProgram {
                entry_bases: Default::default(),
                ranges: Vec::new(),
                protos: Vec::new(),
                consts: Vec::new(),
                top_fns: Vec::new(),
                ctors: Vec::new(),
                traits: Vec::new(),
                impls: Vec::new(),
                ops: Vec::new(),
                builtins: Vec::new(),
                externals: crate::bytecode::program::ExternalTable::default(),
                handlers: Vec::new(),
                main: None,
                main_kind: MainKind::Unit,
                sources,
            },
            filled: Vec::new(),
            body_parents: HashMap::new(),
            def_protos: HashMap::new(),
            method_protos: HashMap::new(),
            builtin_protos: HashMap::new(),
            op_protos: HashMap::new(),
            const_index: HashMap::new(),
            const_refs: HashMap::new(),
            ctor_index: HashMap::new(),
            trait_index: HashMap::new(),
            impl_index: HashMap::new(),
            op_index: HashMap::new(),
            builtin_index: HashMap::new(),
            external_index: HashMap::new(),
            diags: Vec::new(),
            limit_keys: HashSet::new(),
            definition_limit_keys: HashSet::new(),
            pending: VecDeque::new(),
            instruction_counts: HashMap::new(),
        }
    }
    fn fn_gen(&mut self, def: &'p LowerDef, boundary: bool) -> FnGen<'p> {
        let counter = self.instruction_counts.entry(def.binding).or_default();
        let mut frame = FnGen::new(def, boundary);
        frame.instructions = std::rc::Rc::clone(counter);
        frame
    }

    fn reserve_proto(&mut self) -> CgResult<ProtoIdx> {
        let index = ProtoIdx(count(self.out.protos.len())?);
        self.out.protos.push(state::empty_proto());
        self.filled.push(false);
        Ok(index)
    }
    fn set_proto(&mut self, index: ProtoIdx, mut proto: Proto) -> CgResult<()> {
        for instruction in &proto.code {
            if instruction.opcode() == Some(Opcode::Closure) {
                let child = ProtoIdx(instruction.bx());
                if self
                    .body_parents
                    .insert(child, index)
                    .is_some_and(|old| old != index)
                {
                    return Err(internal("body generated by multiple parents"));
                }
            }
        }
        if !proto.builder_inputs.is_empty() {
            proto.builder_parent = Some(
                *self
                    .body_parents
                    .get(&index)
                    .ok_or_else(|| internal("builder body parent missing"))?,
            );
        }
        let i = usize::try_from(index.0).map_err(|_| internal("prototype index overflow"))?;
        *self
            .out
            .protos
            .get_mut(i)
            .ok_or_else(|| internal("invalid prototype index"))? = proto;
        *self
            .filled
            .get_mut(i)
            .ok_or_else(|| internal("invalid prototype index"))? = true;
        Ok(())
    }
    fn range_count(&self, binding: BindingId) -> CgResult<u32> {
        self.input
            .range_signatures
            .get(binding)
            .map_or(Ok(0), |s| count(s.kinds.len()))
    }
    /// 実装のメソッドなら、実装の範囲パラメータの数と実装の制約の辞書の数を返す。ほかの定義では (0, 0)。
    fn method_impl_ranges(&self, def: &LowerDef) -> CgResult<(u32, u32)> {
        let DefKind::Method { impl_decl, .. } = def.kind else {
            return Ok((0, 0));
        };
        let imp = self
            .input
            .impls
            .iter()
            .find(|imp| imp.impl_decl == impl_decl)
            .ok_or_else(|| internal("unknown implementation of a method"))?;
        Ok((count(imp.ranges.len())?, count(imp.dict_params.len())?))
    }
    fn definition(&mut self, def: &'p LowerDef, index: ProtoIdx) -> CgResult<()> {
        let mut fg = Box::new(self.fn_gen(def, true));
        fg.analysis = std::rc::Rc::new(BodyAnalysis::new(
            &def.body,
            def.dict_params
                .iter()
                .map(|p| Key::Var(p.var))
                .chain((0..self.range_count(def.binding)?).map(Key::Range))
                .chain(def.params.iter().map(|p| Key::Var(p.id)))
                .collect(),
        )?);
        for p in &def.dict_params {
            let r = fg.alloc();
            fg.bind(Key::Var(p.var), Loc::Reg(r))?;
        }
        let range_count = self.range_count(def.binding)?;
        // 範囲で量化した実装のメソッドでは、範囲の番号の先頭を実装の範囲変数が占める。その値は
        // 呼出しの引数でなく、メソッドを引いた辞書が持つ（設計書 02-08「Runtime scope arguments」）。
        let (impl_ranges, impl_dicts) = self.method_impl_ranges(def)?;
        let own_ranges = range_count
            .checked_sub(impl_ranges)
            .ok_or_else(|| internal("method range parameters disagree with implementation"))?;
        fg.range_params =
            u16::try_from(own_ranges).map_err(|_| internal("too many range parameters"))?;
        for i in impl_ranges..range_count {
            let r = fg.alloc();
            fg.bind(Key::Range(i), Loc::Reg(r))?;
        }
        for p in &def.params {
            let r = fg.alloc();
            fg.bind(Key::Var(p.id), Loc::Reg(r))?;
        }
        for i in 0..impl_ranges {
            let r = fg.alloc();
            fg.emit(
                Instr::abc(
                    Opcode::GetDict,
                    r16(r),
                    r16(impl_dicts.saturating_add(i)),
                    0,
                ),
                Some(def.span),
            )?;
            fg.bind(Key::Range(i), Loc::Reg(r))?;
        }
        self.comp(&mut fg, &def.body, Target::Tail, &Reads::default())?;
        let origin = match def.origin {
            DefOrigin::User => {
                if matches!(def.kind, DefKind::Method { .. }) {
                    ProtoOrigin::UserMethod
                } else {
                    ProtoOrigin::UserFn
                }
            }
            DefOrigin::StdlibPublic => ProtoOrigin::StdlibPublic,
            DefOrigin::StdlibHelper => ProtoOrigin::StdlibHelper,
        };
        let params = count(def.dict_params.len().saturating_add(def.params.len()))?
            .checked_add(own_ranges)
            .ok_or_else(|| internal("parameter count overflow"))?;
        let mut proto = self.finish(*fg, def.name.clone(), origin, None, params)?;
        // 定義の位置は呼出しの履歴に示さず、プロファイルの枠の行に使う（設計書 02-07「Prototype names and origin kinds」）。
        proto.definition = Some(def.span);
        self.set_proto(index, proto)
    }
    fn finish(
        &mut self,
        fg: FnGen<'p>,
        name: String,
        origin: ProtoOrigin,
        span: Option<Span>,
        params: u32,
    ) -> CgResult<Proto> {
        for (code, size, max) in [
            (
                DiagCode::L0101,
                usize::try_from(fg.max_regs).map_err(|_| internal("register count overflow"))?,
                65535,
            ),
            (DiagCode::L0102, fg.consts.len(), 65536),
            (DiagCode::L0103, fg.switch_tables.len(), 65536),
            (DiagCode::L0104, fg.handlers.len(), 65536),
        ] {
            if size > max && self.definition_limit_keys.insert((code, fg.def.span)) {
                self.diags.push(
                    DiagBuilder::new(code)
                        .arg("name", fg.def.name.clone())
                        .primary(fg.def.span)
                        .note("limit")
                        .build(),
                );
            }
        }
        Ok(Proto {
            name,
            origin,
            span,
            definition: None,
            boundary: fg.boundary,
            code: fg.code,
            consts: fg.consts,
            switch_tables: fg.switch_tables,
            handlers: fg.handlers,
            num_regs: r16(fg.max_regs),
            num_params: r16(params),
            range_params: fg.range_params,
            captures: fg.captures,
            builder_slots: fg.builder_slots,
            builder_sites: fg.builder_sites,
            builder_inputs: fg.builder_inputs,
            builder_parent: None,
            positions: fg.positions,
            method_traits: fg.method_traits,
            exit_reports: fg.exit_reports,
            live: LiveInfo::default(),
        })
    }
}
