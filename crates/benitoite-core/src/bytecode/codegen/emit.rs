//! 計算と値の移し方（設計書 02-07「Code generation」）。

use super::*;
use crate::builtin_catalog::table::{ListPatternOp, list_pattern_builtin};

impl<'p> Gen<'p> {
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    pub(super) fn comp(
        &mut self,
        fg: &mut FnGen<'p>,
        c: &'p LComp,
        target: Target,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        match &c.kind {
            LCompKind::BuilderLet { .. } => self.let_(fg, c, target, future),
            LCompKind::BuilderOp { id, kind, op, args } => {
                let (local, actual) = fg
                    .builders
                    .get(id)
                    .cloned()
                    .ok_or_else(|| internal("unbound builder"))?;
                if actual != *kind {
                    return Err(internal("builder kind mismatch"));
                }
                let mark = fg.next_reg;
                let operands = args
                    .iter()
                    .map(|v| self.operand(fg, v, future).map(r16))
                    .collect::<CgResult<Vec<_>>>()?;
                let opcode = match op {
                    crate::resolve::builders::BuilderOp::Append => Opcode::BuilderAppend,
                    crate::resolve::builders::BuilderOp::AppendAll => Opcode::BuilderAppendAll,
                    crate::resolve::builders::BuilderOp::Copy => Opcode::BuilderCopy,
                    crate::resolve::builders::BuilderOp::Length => Opcode::BuilderLength,
                };
                let dst = fg.result(target);
                Self::builder_emit(
                    fg,
                    opcode,
                    r16(dst),
                    local,
                    kind.class(),
                    operands,
                    c.origin,
                )?;
                fg.returned(target, dst, Some(c.origin))?;
                fg.release(mark);
                Ok(())
            }
            LCompKind::Return(v) => self.return_(fg, v, target, c.origin, future),
            LCompKind::Let { .. } => self.let_(fg, c, target, future),
            LCompKind::App { .. } => self.app(fg, c, target, future),
            LCompKind::Method(m) => self.method(fg, m, target, c.origin, future),
            LCompKind::If { .. } => self.if_(fg, c, target, future),
            LCompKind::CaseCtor { .. } => self.case_ctor(fg, c, target, future),
            LCompKind::CaseConst { .. } => self.case_const(fg, c, target, future),
            LCompKind::CaseLength { .. } => self.case_length(fg, c, target, future),
            LCompKind::ListGet { list, from, index } => self.list_prim(
                fg,
                list,
                ListPatternOp::Get(*from),
                &[*index],
                (target, c.origin),
                future,
            ),
            LCompKind::ListSlice {
                list,
                drop_front,
                drop_back,
            } => self.list_prim(
                fg,
                list,
                ListPatternOp::Slice,
                &[*drop_front, *drop_back],
                (target, c.origin),
                future,
            ),
            LCompKind::Join { .. } => self.join(fg, c, target, future),
            LCompKind::Jump { label, args } => self.jump(fg, *label, args, c.origin, future),
            LCompKind::Escape(..) => self.escape_(fg, c, target, future),
            LCompKind::Use { .. } => self.use_(fg, c, target, future),
            LCompKind::Lazy { .. } => self.lazy_(fg, c, target, future),
            LCompKind::Handle(h) => self.handle(fg, h, target, c.origin),
            LCompKind::Resume { .. } => self.resume_(fg, c, target, future),
        }
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn escape_(
        &mut self,
        fg: &mut FnGen<'p>,
        c: &'p LComp,
        _target: Target,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        let LCompKind::Escape(v) = &c.kind else {
            return Err(internal("expected escape"));
        };

        let mark = fg.next_reg;
        let r = self.operand(fg, v, future)?;
        fg.emit(
            Instr::abc(
                if fg.boundary {
                    Opcode::Return
                } else {
                    Opcode::Escape
                },
                r16(r),
                0,
                0,
            ),
            Some(c.origin),
        )?;
        fg.release(mark);
        Ok(())
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn lazy_(
        &mut self,
        fg: &mut FnGen<'p>,
        c: &'p LComp,
        target: Target,
        _future: &Reads<'_>,
    ) -> CgResult<()> {
        let LCompKind::Lazy { body, .. } = &c.kind else {
            return Err(internal("expected lazy"));
        };

        let mark = fg.next_reg;
        let dst = fg.result(target);
        let index = self.body_proto(
            fg,
            body,
            &[],
            (
                false,
                text::LAZY.to_string(),
                ProtoOrigin::UserLazy,
                c.origin,
            ),
        )?;
        fg.emit(Instr::abx(Opcode::Lazy, r16(dst), index.0), Some(c.origin))?;
        fg.returned(target, dst, Some(c.origin))?;
        fg.release(mark);
        Ok(())
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn resume_(
        &mut self,
        fg: &mut FnGen<'p>,
        c: &'p LComp,
        target: Target,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        let LCompKind::Resume { cont, value } = &c.kind else {
            return Err(internal("expected resume"));
        };

        let mark = fg.next_reg;
        let k = self.key_operand(fg, Key::Var(*cont), c.origin)?;
        let v = self.operand(fg, value, future)?;
        let dst = fg.result(target);
        fg.emit(
            Instr::abc(Opcode::Resume, r16(dst), r16(k), r16(v)),
            Some(c.origin),
        )?;
        fg.returned(target, dst, Some(c.origin))?;
        fg.release(mark);
        Ok(())
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn return_(
        &mut self,
        fg: &mut FnGen<'p>,
        v: &'p LowVal,
        target: Target,
        origin: Span,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        match target {
            Target::Reg(r) => self.val(fg, v, r, future),
            Target::Tail => {
                let mark = fg.next_reg;
                let r = self.operand(fg, v, future)?;
                fg.returned(target, r, Some(origin))?;
                fg.release(mark);
                Ok(())
            }
        }
    }
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn let_(
        &mut self,
        fg: &mut FnGen<'p>,
        c: &'p LComp,
        target: Target,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        // 各boundの前に索引の接尾範囲を参照し、割り当てと別名の順を保つ。
        // 解放は本体の後で逆順に行い、文の数に比例する再帰を避ける
        // （設計書 02-07「Code generation」、02-01「Function calls and the language implementation stack」）。
        let mut current = c;
        let mut bindings = Vec::new();
        let mut builders = Vec::new();
        loop {
            if let LCompKind::BuilderLet { id, kind, body } = &current.kind {
                let local = Self::builder_slot(fg, current.origin)?;
                builders.push((*id, fg.builders.insert(*id, (local, kind.clone()))));
                Self::builder_emit(
                    fg,
                    Opcode::BuilderNew,
                    0,
                    local,
                    kind.class(),
                    vec![],
                    current.origin,
                )?;
                current = body;
                continue;
            }
            let LCompKind::Let { var, bound, body } = &current.kind else {
                break;
            };
            let mark = fg.next_reg;
            let r = fg.alloc();
            let next = Box::new(future.with(fg.analysis.range(Node::Comp(body))?));
            self.comp(fg, bound, Target::Reg(r), &next)?;
            fg.bind(Key::Var(var.id), Loc::Reg(r))?;
            if let LCompKind::Return(LowVal {
                kind: ValKind::Var(of),
                ..
            }) = &bound.kind
            {
                fg.alias(Key::Var(var.id), Key::Var(*of));
            }
            bindings.push((mark, var.id));
            current = body;
        }
        self.comp(fg, current, target, future)?;
        for (mark, var) in bindings.into_iter().rev() {
            fg.unbind(Key::Var(var));
            fg.release(mark);
        }
        for (id, old) in builders.into_iter().rev() {
            if let Some(old) = old {
                fg.builders.insert(id, old);
            } else {
                fg.builders.remove(&id);
            }
        }
        Ok(())
    }
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn app(
        &mut self,
        fg: &mut FnGen<'p>,
        c: &'p LComp,
        target: Target,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        let LCompKind::App {
            func,
            dicts,
            args,
            exit_report,
        } = &c.kind
        else {
            return Err(internal("expected application"));
        };
        let report = exit_report.as_ref();
        let origin = c.origin;
        let mark = fg.next_reg;
        // 報告値も引数の生成中に使う。捕捉した値はここでレジスタへ読み直す。
        // （設計書 02-07「Internal exit reporting」）
        let report_site = if let Some(report) = report {
            if !matches!(&func.kind, ValKind::Builtin { id, info, .. }
                if Some(*id) == crate::builtin_catalog::lookup_builtin("Benitoite.IO.Process.exit")
                    && info.class == Capability::Io && info.intrinsic.is_none())
                || !dicts.is_empty()
                || !matches!(
                    args.as_slice(),
                    [Val {
                        kind: ValKind::Const(Const::Int(1)),
                        ..
                    }]
                )
                || std::iter::once(&report.cause)
                    .chain(report.message.iter())
                    .any(|v| {
                        v.ty != Ty::Con(
                            TyCon::Builtin(BuiltinTypeId::STRING),
                            vec![],
                            crate::types::builtin::RangeIndex::TOP,
                        )
                    })
            {
                return Err(internal("invalid exit report call"));
            }
            let mut reads = future.with_values(&fg.analysis, args)?;
            for value in args
                .iter()
                .chain(std::iter::once(report.cause.as_ref()))
                .chain(report.message.as_deref())
            {
                reads.add(&fg.analysis, Node::Val(value))?;
            }
            let cause_reg = self.operand(fg, &report.cause, &reads)?;
            let message_reg = report
                .message
                .as_ref()
                .map(|v| self.operand(fg, v, &reads))
                .transpose()?;
            Some(ExitReportSite {
                cause_reg: r16(cause_reg),
                message_reg: message_reg.map(r16),
                span: origin,
            })
        } else {
            None
        };
        if let ValKind::Builtin {
            id,
            targs,
            info,
            ranges,
        } = &func.kind
        {
            if !dicts.is_empty() {
                return Err(internal("builtin with dictionary arguments"));
            }
            if let Some(intrinsic) = info.intrinsic {
                self.intrinsic(fg, intrinsic, targs, args, (target, origin), future)?;
            } else {
                let decl = crate::builtin_catalog::builtin_decl(*id)
                    .ok_or_else(|| internal("unknown builtin"))?;
                if usize::from(decl.arity) != args.len() || decl.capability != info.class {
                    return Err(internal("builtin call disagrees with declaration"));
                }
                let ranges = range_args(ranges)?;
                let b = self.scoped_builtin(*id, info.op, &ranges)?;
                let base = fg.alloc_block(count(args.len().saturating_add(hidden_count(&ranges)))?);
                self.vals(fg, args, base, future)?;
                self.hidden_ranges(
                    fg,
                    &func.kind,
                    base.saturating_add(count(args.len())?),
                    origin,
                )?;
                let dst = fg.result(target);
                let pc = fg.emit(
                    Instr::abc(
                        if info.class == Capability::Io {
                            Opcode::Io
                        } else {
                            Opcode::Prim
                        },
                        r16(dst),
                        r16(b.0),
                        r16(base),
                    ),
                    Some(origin),
                )?;
                *fg.exit_reports
                    .get_mut(pc)
                    .ok_or_else(|| internal("missing exit report slot"))? = report_site;
                fg.returned(target, dst, Some(origin))?;
            }
        } else if let ValKind::RefineCheck { plan } = &func.kind {
            self.refinement_call(fg, plan, dicts, args, (target, origin), future)?;
        } else if let ValKind::External { spec, .. } = &func.kind {
            if !dicts.is_empty() || args.len() != spec.params.len() {
                return Err(internal("external call disagrees with declaration"));
            }
            let index = self.external(spec)?;
            let base = fg.alloc_block(count(args.len())?);
            self.vals(fg, args, base, future)?;
            let dst = fg.result(target);
            fg.emit(
                Instr::abc(Opcode::Ext, r16(dst), r16(index), r16(base)),
                Some(origin),
            )?;
            fg.returned(target, dst, Some(origin))?;
        } else if let ValKind::Op { op, ranges, .. } = &func.kind {
            let index = self.operation(*op)?;
            let arity = self
                .out
                .op(index)
                .ok_or_else(|| internal("unknown operation"))?
                .arity;
            if usize::from(arity)
                != dicts
                    .len()
                    .saturating_add(ranges.len())
                    .saturating_add(args.len())
            {
                return Err(internal("wrong operation arity"));
            }
            let base = fg.alloc_block(u32::from(arity));
            self.dicts(fg, dicts, base)?;
            self.range_values(fg, ranges, base.saturating_add(count(dicts.len())?), origin)?;
            self.vals(
                fg,
                args,
                base.saturating_add(count(dicts.len().saturating_add(ranges.len()))?),
                future,
            )?;
            let dst = fg.result(target);
            fg.emit(
                Instr::abc(Opcode::Perform, r16(dst), r16(index.0), r16(base)),
                Some(origin),
            )?;
            fg.returned(target, dst, Some(origin))?;
        } else {
            let ranges = if let ValKind::TopFn { ranges, .. } = &func.kind {
                ranges.as_slice()
            } else {
                &[]
            };
            let n = count(
                dicts
                    .len()
                    .saturating_add(ranges.len())
                    .saturating_add(args.len()),
            )?;
            let base = fg.alloc_block(n.saturating_add(1));
            let mut next = future.with_values(&fg.analysis, args)?;
            for d in dicts {
                next.add(&fg.analysis, Node::Dict(d))?;
            }
            if let ValKind::TopFn { def, .. } = &func.kind {
                self.top_function(fg, *def, ranges.len(), base, origin)?;
            } else {
                self.val(fg, func, base, &next)?;
            }
            self.dicts(fg, dicts, base.saturating_add(1))?;
            let range_base = base.saturating_add(1).saturating_add(count(dicts.len())?);
            self.range_values(fg, ranges, range_base, origin)?;
            self.vals(
                fg,
                args,
                range_base.saturating_add(count(ranges.len())?),
                future,
            )?;
            let instr = match target {
                Target::Reg(r) => Instr::abc(Opcode::Call, r16(r), r16(base), r16(n)),
                Target::Tail => Instr::abc(Opcode::TailCall, 0, r16(base), r16(n)),
            };
            fg.emit(instr, Some(origin))?;
        }
        fg.release(mark);
        Ok(())
    }
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn method(
        &mut self,
        fg: &mut FnGen<'p>,
        m: &'p MethodCall<LComp>,
        target: Target,
        origin: Span,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        let mark = fg.next_reg;
        let class = self.trait_(m.dict.class)?;
        let base = fg.alloc_block(count(
            m.dicts
                .len()
                .saturating_add(m.ranges.len())
                .saturating_add(m.args.len())
                .saturating_add(1),
        )?);
        self.dict(fg, &m.dict, base)?;
        self.dicts(fg, &m.dicts, base.saturating_add(1))?;
        self.range_values(
            fg,
            &m.ranges,
            base.saturating_add(1).saturating_add(count(m.dicts.len())?),
            origin,
        )?;
        self.vals(
            fg,
            &m.args,
            base.saturating_add(1)
                .saturating_add(count(m.dicts.len().saturating_add(m.ranges.len()))?),
            future,
        )?;
        let instr = match target {
            Target::Reg(r) => Instr::abc(Opcode::Method, r16(r), r16(base), r16(m.method)),
            Target::Tail => Instr::abc(Opcode::TailMethod, 0, r16(base), r16(m.method)),
        };
        let pc = fg.emit(instr, Some(origin))?;
        *fg.method_traits
            .get_mut(pc)
            .ok_or_else(|| internal("missing method trait slot"))? = Some(class);
        fg.release(mark);
        Ok(())
    }
    fn intrinsic(
        &mut self,
        fg: &mut FnGen<'p>,
        intrinsic: Intrinsic,
        types: &TypeArgs,
        args: &'p [LowVal],
        site: (Target, Span),
        future: &Reads<'_>,
    ) -> CgResult<()> {
        let (target, origin) = site;
        let plan = plan(intrinsic, types)?;
        let mut regs = Vec::new();
        let next = future.with_values(&fg.analysis, args)?;
        for a in args {
            regs.push(self.operand(fg, a, &next)?);
        }
        let dst = fg.result(target);
        self.emit_plan(fg, plan, &regs, dst, Some(origin))?;
        fg.returned(target, dst, Some(origin))?;
        Ok(())
    }
    fn emit_plan(
        &mut self,
        fg: &mut FnGen<'p>,
        plan: Plan,
        args: &[u32],
        dst: u32,
        origin: Option<Span>,
    ) -> CgResult<()> {
        match plan {
            Plan::Bool(b) => {
                if args.len() != 2 {
                    return Err(internal("equality arity mismatch"));
                }
                let k = self.constant(ConstDesc::Bool(b))?;
                fg.load(dst, k, origin)?;
            }
            Plan::Unary(op) => {
                let [x] = args else {
                    return Err(internal("unary intrinsic arity mismatch"));
                };
                fg.emit(Instr::abc(op, r16(dst), r16(*x), 0), origin)?;
            }
            Plan::Binary { op, swap, negate } => {
                let [x, y] = args else {
                    return Err(internal("binary intrinsic arity mismatch"));
                };
                let (x, y) = if swap { (y, x) } else { (x, y) };
                fg.emit(Instr::abc(op, r16(dst), r16(*x), r16(*y)), origin)?;
                if negate {
                    fg.emit(Instr::abc(Opcode::Not, r16(dst), r16(dst), 0), origin)?;
                }
            }
        }
        Ok(())
    }
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn if_(
        &mut self,
        fg: &mut FnGen<'p>,
        c: &'p LComp,
        target: Target,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        let LCompKind::If {
            cond,
            then_branch,
            else_branch,
        } = &c.kind
        else {
            return Err(internal("expected if"));
        };
        let mark = fg.next_reg;
        let mut next = future.with(fg.analysis.range(Node::Comp(then_branch))?);
        next.add(&fg.analysis, Node::Comp(else_branch))?;
        let r = self.operand(fg, cond, &next)?;
        let jf = fg.jump(Opcode::JmpF, r, c.origin)?;
        fg.release(mark);
        let before = fg.reuse.clone();
        self.comp(fg, then_branch, target, future)?;
        let after = fg.reuse.clone();
        let end = fg.jump_to_end(target, c.origin)?;
        fg.patch_here(jf)?;
        fg.reuse = before;
        self.comp(fg, else_branch, target, future)?;
        merge_reuse(&mut fg.reuse, &after);
        fg.end(end)
    }
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn use_(
        &mut self,
        fg: &mut FnGen<'p>,
        c: &'p LComp,
        target: Target,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        let LCompKind::Use { resource, body } = &c.kind else {
            return Err(internal("expected use"));
        };
        let mark = fg.next_reg;
        let dst = fg.result(target);
        let next = future.with(fg.analysis.range(Node::Comp(body))?);
        let r = self.operand(fg, resource, &next)?;
        fg.emit(Instr::abc(Opcode::Use, r16(r), 0, 0), Some(c.origin))?;
        self.comp(fg, body, Target::Reg(dst), future)?;
        fg.emit(Instr::abc(Opcode::Release, 0, 0, 0), Some(c.origin))?;
        fg.returned(target, dst, Some(c.origin))?;
        fg.release(mark);
        Ok(())
    }
}

fn merge_reuse(into: &mut [state::Reuse], other: &[state::Reuse]) {
    for (a, b) in into.iter_mut().zip(other) {
        a.used |= b.used;
        a.captured |= b.captured;
    }
}

enum Plan {
    Bool(bool),
    Unary(Opcode),
    Binary {
        op: Opcode,
        swap: bool,
        negate: bool,
    },
}
fn binary(op: Opcode) -> Plan {
    Plan::Binary {
        op,
        swap: false,
        negate: false,
    }
}

// 型引数で原型の命令が変わるものだけ、型引数を原型の共有の鍵に含める。
// 新しい intrinsic はこの分類を明示する。
fn depends_on_type_args(intrinsic: Intrinsic) -> bool {
    match intrinsic {
        Intrinsic::Eq | Intrinsic::Ne => true,
        Intrinsic::Force | Intrinsic::Update | Intrinsic::Operator { .. } => false,
    }
}

fn plan(intrinsic: Intrinsic, types: &TypeArgs) -> CgResult<Plan> {
    match intrinsic {
        Intrinsic::Force => Ok(Plan::Unary(Opcode::Force)),
        Intrinsic::Update => Ok(binary(Opcode::Update)),
        Intrinsic::Eq | Intrinsic::Ne => {
            let ty = match types.tys.first() {
                Some(TypeArg::Ty(ty)) => ty,
                Some(TypeArg::Head(_)) | None => {
                    return Err(internal("equality has no value type argument"));
                }
            };
            equality(ty, intrinsic == Intrinsic::Ne)
        }
        Intrinsic::Operator { op, operand } => {
            use BuiltinTypeId as T;
            use OperatorKind as O;
            let opcode = match (op, operand) {
                (O::Add, T::INTEGER) => Opcode::AddI,
                (O::Sub, T::INTEGER) => Opcode::SubI,
                (O::Mul, T::INTEGER) => Opcode::MulI,
                (O::IntDiv, T::INTEGER) => Opcode::DivI,
                (O::Mod, T::INTEGER) => Opcode::ModI,
                (O::Neg, T::INTEGER) => Opcode::NegI,
                (O::Add, T::FLOAT) => Opcode::AddF,
                (O::Sub, T::FLOAT) => Opcode::SubF,
                (O::Mul, T::FLOAT) => Opcode::MulF,
                (O::Div, T::FLOAT) => Opcode::DivF,
                (O::Neg, T::FLOAT) => Opcode::NegF,
                (O::Add, T::DECIMAL) => Opcode::AddD,
                (O::Sub, T::DECIMAL) => Opcode::SubD,
                (O::Mul, T::DECIMAL) => Opcode::MulD,
                (O::Div, T::DECIMAL) => Opcode::DivD,
                (O::Neg, T::DECIMAL) => Opcode::NegD,
                (O::Add, T::STRING) => Opcode::Concat,
                (O::Lt | O::Gt, T::INTEGER) => Opcode::LtI,
                (O::Le | O::Ge, T::INTEGER) => Opcode::LeI,
                (O::Lt | O::Gt, T::FLOAT) => Opcode::LtF,
                (O::Le | O::Ge, T::FLOAT) => Opcode::LeF,
                (O::Lt | O::Gt, T::DECIMAL) => Opcode::LtD,
                (O::Le | O::Ge, T::DECIMAL) => Opcode::LeD,
                (O::Lt | O::Gt, T::STRING) => Opcode::LtS,
                (O::Le | O::Ge, T::STRING) => Opcode::LeS,
                (O::Lt | O::Gt, T::CHARACTER) => Opcode::LtC,
                (O::Le | O::Ge, T::CHARACTER) => Opcode::LeC,
                (O::Lt | O::Gt, T::BYTE) => Opcode::LtBt,
                (O::Le | O::Ge, T::BYTE) => Opcode::LeBt,
                _ => return Err(internal("unsupported operator and operand type")),
            };
            Ok(if op == O::Neg {
                Plan::Unary(opcode)
            } else {
                Plan::Binary {
                    op: opcode,
                    swap: matches!(op, O::Gt | O::Ge),
                    negate: false,
                }
            })
        }
    }
}

fn equality(ty: &Ty, negate: bool) -> CgResult<Plan> {
    use BuiltinTypeId as T;
    let op = match ty {
        Ty::Con(TyCon::Builtin(id), _, _) => match *id {
            T::INTEGER => Opcode::EqI,
            T::FLOAT => Opcode::EqF,
            T::DECIMAL => Opcode::EqD,
            T::STRING => Opcode::EqS,
            T::CHARACTER => Opcode::EqC,
            T::BYTE => Opcode::EqBt,
            T::BOOLEAN => Opcode::EqB,
            T::UNIT => return Ok(Plan::Bool(!negate)),
            T::LIST
            | T::MAP
            | T::SET
            | T::BYTES
            | T::INTEGER8
            | T::INTEGER16
            | T::INTEGER32
            | T::UNSIGNED_INTEGER16
            | T::UNSIGNED_INTEGER32
            | T::UNSIGNED_INTEGER64
            | T::FLOAT32 => Opcode::EqV,
            _ => return Err(internal("equality on an opaque type")),
        },
        Ty::Con(TyCon::Adt(_) | TyCon::External(_), _, _)
        | Ty::Param(_)
        | Ty::App(_, _)
        | Ty::Rigid { .. } => Opcode::EqV,
        Ty::Fn(_) => return Err(internal("equality on a function type")),
        // 義務の残る定義は受理しないので、コード生成に篩型は届かない。
        Ty::Refined(_) => return Err(internal("equality on a refinement type")),
    };
    Ok(Plan::Binary {
        op,
        swap: false,
        negate,
    })
}

impl<'p> Gen<'p> {
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn case_ctor(
        &mut self,
        fg: &mut FnGen<'p>,
        c: &'p LComp,
        target: Target,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        let LCompKind::CaseCtor {
            scrutinee,
            adt,
            arms,
            default,
        } = &c.kind
        else {
            return Err(internal("expected constructor case"));
        };
        let tag_count = self
            .input
            .adts
            .get(*adt)
            .ok_or_else(|| internal("case of unknown type"))?
            .ctors
            .len();
        let mark = fg.next_reg;
        let next = future.with(fg.analysis.range(Node::Comp(c))?);
        let s = self.operand(fg, scrutinee, &next)?;
        let table = fg.switch_tables.len();
        fg.switch_tables.push(SwitchTable {
            targets: vec![None; tag_count],
            default: None,
        });
        let switch = fg.emit(
            Instr::abx(Opcode::Switch, r16(s), count(table)?),
            Some(c.origin),
        )?;
        let arm_mark = fg.next_reg;
        let before = Box::new(fg.reuse.clone());
        let mut after = before.clone();
        let mut ends = Vec::new();
        for (i, arm) in arms.iter().enumerate() {
            fg.reuse = (*before).clone();
            let offset = relative(switch, fg.code.len())?;
            let slot = usize::try_from(arm.tag)
                .ok()
                .and_then(|i| fg.switch_tables.get_mut(table)?.targets.get_mut(i))
                .ok_or_else(|| internal("invalid case tag"))?;
            if slot.is_some() {
                return Err(internal("duplicate case tag"));
            }
            *slot = Some(offset);
            for (i, field) in arm.fields.iter().enumerate() {
                let r = fg.alloc();
                fg.bind(Key::Var(field.id), Loc::Reg(r))?;
                fg.emit(
                    Instr::abc(Opcode::Field, r16(r), r16(s), r16(count(i)?)),
                    Some(c.origin),
                )?;
            }
            let aliases = if let ValKind::Var(x) = scrutinee.kind {
                fg.aliases
                    .get(&Key::Var(x))
                    .cloned()
                    .unwrap_or_else(|| HashSet::from([Key::Var(x)]))
            } else {
                HashSet::new()
            };
            let captured = fg.analysis.captured(Node::Comp(&arm.body), &aliases)?;
            fg.reuse.push(state::Reuse {
                reg: s,
                captured,
                aliases,
                arity: arm.fields.len(),
                used: false,
            });
            self.comp(fg, &arm.body, target, future)?;
            fg.reuse.pop();
            merge_reuse(&mut after, &fg.reuse);
            for field in &arm.fields {
                fg.unbind(Key::Var(field.id));
            }
            fg.release(arm_mark);
            if (default.is_some() || i.saturating_add(1) < arms.len())
                && let Some(j) = fg.jump_to_end(target, c.origin)?
            {
                ends.push(j);
            }
        }
        if let Some(body) = default {
            fg.reuse = (*before).clone();
            let offset = relative(switch, fg.code.len())?;
            fg.switch_tables
                .get_mut(table)
                .ok_or_else(|| internal("missing switch table"))?
                .default = Some(offset);
            self.comp(fg, body, target, future)?;
            merge_reuse(&mut after, &fg.reuse);
        }
        fg.reuse = *after;
        for j in ends {
            fg.patch_here(j)?;
        }
        fg.release(mark);
        Ok(())
    }
    fn test_const(
        &mut self,
        fg: &mut FnGen<'p>,
        s: u32,
        test: &ConstTest,
        origin: Span,
    ) -> CgResult<Vec<usize>> {
        let mark = fg.next_reg;
        let t = fg.alloc();
        let mut jumps = Vec::new();
        match test {
            ConstTest::Eq(c) => {
                let k = self.constant(tables::scalar(c))?;
                fg.load(t, k, Some(origin))?;
                let ty = const_ty(c);
                self.emit_plan(fg, equality(&ty, false)?, &[s, t], t, Some(origin))?;
                jumps.push(fg.jump(Opcode::JmpF, t, origin)?);
            }
            ConstTest::Range(lo, hi) => {
                let op = match (lo, hi) {
                    (Const::Int(_), Const::Int(_)) => Opcode::LeI,
                    (Const::Char(_), Const::Char(_)) => Opcode::LeC,
                    _ => return Err(internal("invalid constant range")),
                };
                let k = self.constant(tables::scalar(lo))?;
                fg.load(t, k, Some(origin))?;
                fg.emit(Instr::abc(op, r16(t), r16(t), r16(s)), Some(origin))?;
                jumps.push(fg.jump(Opcode::JmpF, t, origin)?);
                let k = self.constant(tables::scalar(hi))?;
                fg.load(t, k, Some(origin))?;
                fg.emit(Instr::abc(op, r16(t), r16(s), r16(t)), Some(origin))?;
                jumps.push(fg.jump(Opcode::JmpF, t, origin)?);
            }
        }
        fg.release(mark);
        Ok(jumps)
    }
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn case_const(
        &mut self,
        fg: &mut FnGen<'p>,
        c: &'p LComp,
        target: Target,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        let LCompKind::CaseConst {
            scrutinee,
            arms,
            default,
        } = &c.kind
        else {
            return Err(internal("expected constant case"));
        };
        let mark = fg.next_reg;
        let s = self.operand(
            fg,
            scrutinee,
            &future.with(fg.analysis.range(Node::Comp(c))?),
        )?;
        // 腕も既定の枝も無い定数の `case` は、篩で網羅と判定した `match` の
        // 行の無い枝である。値が届いたら、構成子の分岐と同じく処理系の不具合
        // として止める（設計書 02-06「Lowering to decision trees」）。空の分岐表の `Switch` は、
        // どの値でも当たる枝が無いので `Stop::Internal` になる。
        if arms.is_empty() && default.is_none() {
            let table = fg.switch_tables.len();
            fg.switch_tables.push(SwitchTable {
                targets: Vec::new(),
                default: None,
            });
            fg.emit(
                Instr::abx(Opcode::Switch, r16(s), count(table)?),
                Some(c.origin),
            )?;
            fg.release(mark);
            return Ok(());
        }
        let before = Box::new(fg.reuse.clone());
        let mut after = before.clone();
        let mut ends = Vec::new();
        for (i, arm) in arms.iter().enumerate() {
            fg.reuse = (*before).clone();
            let compare = default.is_some() || i.saturating_add(1) < arms.len();
            let jumps = if compare {
                self.test_const(fg, s, &arm.test, c.origin)?
            } else {
                Vec::new()
            };
            self.comp(fg, &arm.body, target, future)?;
            merge_reuse(&mut after, &fg.reuse);
            if compare && let Some(j) = fg.jump_to_end(target, c.origin)? {
                ends.push(j);
            }
            for j in jumps {
                fg.patch_here(j)?;
            }
        }
        if let Some(body) = default {
            fg.reuse = (*before).clone();
            self.comp(fg, body, target, future)?;
            merge_reuse(&mut after, &fg.reuse);
        }
        fg.reuse = *after;
        for j in ends {
            fg.patch_here(j)?;
        }
        fg.release(mark);
        Ok(())
    }
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn case_length(
        &mut self,
        fg: &mut FnGen<'p>,
        c: &'p LComp,
        target: Target,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        let LCompKind::CaseLength {
            scrutinee,
            exact,
            at_least,
            otherwise,
        } = &c.kind
        else {
            return Err(internal("expected length case"));
        };
        let expected =
            usize::try_from(*at_least).map_err(|_| internal("length case bound overflow"))?;
        if exact.len() != expected
            || exact
                .iter()
                .enumerate()
                .any(|(index, arm)| usize::try_from(arm.len).ok() != Some(index))
        {
            return Err(internal(
                "length case arms must cover every length below the bound in order",
            ));
        }
        let mark = fg.next_reg;
        let len = fg.alloc();
        self.list_prim(
            fg,
            scrutinee,
            ListPatternOp::Length,
            &[],
            (Target::Reg(len), c.origin),
            &future.with(fg.analysis.range(Node::Comp(c))?),
        )?;
        let before = Box::new(fg.reuse.clone());
        let mut after = before.clone();
        let mut ends = Vec::new();
        if exact.is_empty() {
            self.comp(fg, otherwise, target, future)?;
            fg.release(mark);
            return Ok(());
        }
        // 大きい長さを先に分け、残る小さい長さを昇順で調べる（設計書 02-06「Lowering to decision trees」）。
        let temp_mark = fg.next_reg;
        let t = fg.alloc();
        let k = self.constant(ConstDesc::Int(i64::from(*at_least)))?;
        fg.load(t, k, Some(c.origin))?;
        fg.emit(
            Instr::abc(Opcode::LeI, r16(t), r16(t), r16(len)),
            Some(c.origin),
        )?;
        let jf = fg.jump(Opcode::JmpF, t, c.origin)?;
        fg.release(temp_mark);
        self.comp(fg, otherwise, target, future)?;
        merge_reuse(&mut after, &fg.reuse);
        if let Some(j) = fg.jump_to_end(target, c.origin)? {
            ends.push(j);
        }
        fg.patch_here(jf)?;
        for (i, arm) in exact.iter().enumerate() {
            // 残る長さは最後の分岐の長さに等しい。比較を省き、最後を必ず終端にする。
            let jumps = if i.saturating_add(1) < exact.len() {
                self.test_const(
                    fg,
                    len,
                    &ConstTest::Eq(Const::Int(i64::from(arm.len))),
                    c.origin,
                )?
            } else {
                Vec::new()
            };
            fg.reuse = (*before).clone();
            self.comp(fg, &arm.body, target, future)?;
            merge_reuse(&mut after, &fg.reuse);
            if i.saturating_add(1) < exact.len()
                && let Some(j) = fg.jump_to_end(target, c.origin)?
            {
                ends.push(j);
            }
            for j in jumps {
                fg.patch_here(j)?;
            }
        }
        fg.reuse = *after;
        for j in ends {
            fg.patch_here(j)?;
        }
        fg.release(mark);
        Ok(())
    }
    fn list_prim(
        &mut self,
        fg: &mut FnGen<'p>,
        list: &'p LowVal,
        op: ListPatternOp,
        indices: &[u32],
        site: (Target, Span),
        future: &Reads<'_>,
    ) -> CgResult<()> {
        let (target, origin) = site;
        let mark = fg.next_reg;
        let id =
            list_pattern_builtin(op).ok_or_else(|| internal("missing list pattern builtin"))?;
        let b = self.builtin(id, None)?;
        let base = fg.alloc_block(count(indices.len().saturating_add(1))?);
        self.val(fg, list, base, future)?;
        for (i, index) in indices.iter().enumerate() {
            let k = self.constant(ConstDesc::Int(i64::from(*index)))?;
            fg.load(
                base.saturating_add(1).saturating_add(count(i)?),
                k,
                Some(origin),
            )?;
        }
        let dst = fg.result(target);
        fg.emit(
            Instr::abc(Opcode::Prim, r16(dst), r16(b.0), r16(base)),
            Some(origin),
        )?;
        fg.returned(target, dst, Some(origin))?;
        fg.release(mark);
        Ok(())
    }
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn join(
        &mut self,
        fg: &mut FnGen<'p>,
        c: &'p LComp,
        target: Target,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        let LCompKind::Join {
            label,
            params,
            handler,
            body,
        } = &c.kind
        else {
            return Err(internal("expected join"));
        };
        let mark = fg.next_reg;
        let regs: Vec<u32> = params.iter().map(|_| fg.alloc()).collect();
        if fg
            .joins
            .insert(
                *label,
                state::JoinState {
                    params: regs.clone(),
                    target: None,
                    pending: Vec::new(),
                    reuse: fg.reuse.clone(),
                },
            )
            .is_some()
        {
            return Err(internal("duplicate join label"));
        }
        let next = Box::new(future.with(fg.analysis.range(Node::Comp(handler))?));
        self.comp(fg, body, target, &next)?;
        let end = fg.jump_to_end(target, c.origin)?;
        let here = fg.code.len();
        let join = fg
            .joins
            .get_mut(label)
            .ok_or_else(|| internal("missing join"))?;
        join.target = Some(here);
        let pending = std::mem::take(&mut join.pending);
        let incoming = join.reuse.clone();
        for pc in pending {
            fg.patch(pc, here)?;
        }
        for (param, reg) in params.iter().zip(regs) {
            fg.bind(Key::Var(param.id), Loc::Reg(reg))?;
        }
        // 合流へ跳んだ道筋だけで使用と捕捉を合わせる。合流を通らない道筋の使用で候補を失わない（02-07「In-place reuse」）。
        let mut saved = std::mem::replace(&mut fg.reuse, incoming);
        self.comp(fg, handler, target, future)?;
        merge_reuse(&mut saved, &fg.reuse);
        fg.reuse = saved;
        for param in params {
            fg.unbind(Key::Var(param.id));
        }
        fg.joins.remove(label);
        fg.end(end)?;
        fg.release(mark);
        Ok(())
    }
    fn jump(
        &mut self,
        fg: &mut FnGen<'p>,
        label: JoinId,
        args: &'p [LowVal],
        origin: Span,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        let params = fg
            .joins
            .get(&label)
            .ok_or_else(|| internal("jump to unknown join"))?
            .params
            .clone();
        if params.len() != args.len() {
            return Err(internal("jump arity mismatch"));
        }
        // 合流の引数が元の値を上書きしないよう、全引数を読んでから移す（02-07「Laying out branches and joins」）。
        let mark = fg.next_reg;
        let base = fg.alloc_block(count(args.len())?);
        self.vals(fg, args, base, future)?;
        for (i, r) in params.iter().enumerate() {
            fg.emit(
                Instr::abc(
                    Opcode::Move,
                    r16(*r),
                    r16(base.saturating_add(count(i)?)),
                    0,
                ),
                Some(origin),
            )?;
        }
        fg.release(mark);
        let pc = fg.jump(Opcode::Jmp, 0, origin)?;
        let join = fg
            .joins
            .get_mut(&label)
            .ok_or_else(|| internal("jump to unknown join"))?;
        merge_reuse(&mut join.reuse, &fg.reuse);
        if let Some(target) = join.target {
            fg.patch(pc, target)?;
        } else {
            join.pending.push(pc);
        }
        Ok(())
    }
}

impl<'p> Gen<'p> {
    fn operand(&mut self, fg: &mut FnGen<'p>, v: &'p LowVal, future: &Reads<'_>) -> CgResult<u32> {
        if let Some(r) = fg.reg_of(v) {
            return Ok(r);
        }
        let r = fg.alloc();
        self.val(fg, v, r, future)?;
        Ok(r)
    }
    fn key_operand(&mut self, fg: &mut FnGen<'p>, key: Key, origin: Span) -> CgResult<u32> {
        if let Some(Loc::Reg(r)) = fg.env.get(&key) {
            return Ok(*r);
        }
        let r = fg.alloc();
        self.key_into(fg, key, r, origin)?;
        Ok(r)
    }
    fn key_into(&mut self, fg: &mut FnGen<'p>, key: Key, dst: u32, origin: Span) -> CgResult<()> {
        if let Key::ImplParam(i) = key
            && fg.method_body
        {
            fg.emit(
                Instr::abc(Opcode::GetDict, r16(dst), r16(i), 0),
                Some(origin),
            )?;
            return Ok(());
        }
        match fg.lookup(key)? {
            Loc::Reg(r) => {
                if r != dst {
                    fg.emit(Instr::abc(Opcode::Move, r16(dst), r16(r), 0), Some(origin))?;
                }
            }
            Loc::Cap(i) => {
                fg.emit(
                    Instr::abc(Opcode::GetCap, r16(dst), r16(i), 0),
                    Some(origin),
                )?;
            }
        }
        Ok(())
    }
    fn vals(
        &mut self,
        fg: &mut FnGen<'p>,
        values: &'p [LowVal],
        base: u32,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        // 残る引数は連続する使用位置の範囲として引く。集合の作成・複製は行わない
        // （設計書 02-07「Function values and captures」）。
        for (i, v) in values.iter().enumerate() {
            let rest = values
                .get(i.saturating_add(1)..)
                .ok_or_else(|| internal("invalid argument suffix"))?;
            let next = future.with_values(&fg.analysis, rest)?;
            self.val(fg, v, base.saturating_add(count(i)?), &next)?;
        }
        Ok(())
    }
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn val(
        &mut self,
        fg: &mut FnGen<'p>,
        v: &'p LowVal,
        dst: u32,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        match &v.kind {
            ValKind::Var(x) => self.key_into(fg, Key::Var(*x), dst, v.origin),
            ValKind::Const(c) => {
                let k = self.constant(tables::scalar(c))?;
                fg.load(dst, k, Some(v.origin))
            }
            ValKind::ConstRef(binding) => {
                let k = self.const_ref(*binding)?;
                fg.load(dst, k, Some(v.origin))
            }
            ValKind::TopFn { def, ranges, .. } => {
                self.top_function_value(fg, *def, ranges, dst, v.origin)
            }
            ValKind::RefineCheck { .. } => Err(internal("refinement check used as a value")),
            ValKind::External { .. } => Err(internal("external function used as a value")),
            ValKind::Builtin { .. } => self.builtin_into(fg, v, dst),
            ValKind::Op { op, ranges, .. } => self.op_into(fg, *op, ranges, dst, v.origin),
            ValKind::Lambda(l) => {
                let mark = fg.next_reg;
                let params: Vec<Key> = l.params.iter().map(|p| Key::Var(p.id)).collect();
                let index = self.body_proto(
                    fg,
                    &l.body,
                    &params,
                    (
                        true,
                        text::LAMBDA.to_string(),
                        ProtoOrigin::UserLambda,
                        l.span,
                    ),
                )?;
                fg.emit(
                    Instr::abx(Opcode::Closure, r16(dst), index.0),
                    Some(v.origin),
                )?;
                fg.release(mark);
                Ok(())
            }
            ValKind::Ctor { .. } => self.ctor_val(fg, v, dst, future),
            ValKind::List(items) => {
                let mark = fg.next_reg;
                let n = count(items.len())?;
                let base = fg.alloc_block(n);
                self.vals(fg, items, base, future)?;
                fg.emit(
                    Instr::abc(Opcode::List, r16(dst), r16(base), r16(n)),
                    Some(v.origin),
                )?;
                fg.release(mark);
                Ok(())
            }
        }
    }
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn ctor_val(
        &mut self,
        fg: &mut FnGen<'p>,
        v: &'p LowVal,
        dst: u32,
        future: &Reads<'_>,
    ) -> CgResult<()> {
        let ValKind::Ctor { adt, tag, args, .. } = &v.kind else {
            return Err(internal("expected constructor"));
        };
        let ctor = self.ctor(*adt, *tag)?;
        if args.is_empty() {
            let k = self.constant(ConstDesc::Ctor {
                ctor,
                args: Vec::new(),
            })?;
            return fg.load(dst, k, Some(v.origin));
        }
        let mark = fg.next_reg;
        let n = count(args.len())?;
        let base = fg.alloc_block(n);
        let reads = Reads::default();
        let reads = reads.with_values(&fg.analysis, args)?;
        self.vals(
            fg,
            args,
            base,
            &future.with(fg.analysis.range(Node::Val(v))?),
        )?;
        let candidate = fg.reuse.iter_mut().rev().find(|candidate| {
            !candidate.used
                && !candidate.captured
                && candidate.arity == args.len()
                && !candidate
                    .aliases
                    .iter()
                    .any(|key| future.contains(&fg.analysis, key))
                && !candidate
                    .aliases
                    .iter()
                    .any(|key| reads.contains(&fg.analysis, key))
                && !(base..base.saturating_add(n)).contains(&candidate.reg)
        });
        if let Some(candidate) = candidate {
            candidate.used = true;
            let r = candidate.reg;
            fg.emit(
                Instr::abc(Opcode::ConR, r16(r), r16(ctor.0), r16(base)),
                Some(v.origin),
            )?;
            if dst != r {
                fg.emit(
                    Instr::abc(Opcode::Move, r16(dst), r16(r), 0),
                    Some(v.origin),
                )?;
            }
        } else {
            fg.emit(
                Instr::abc(Opcode::Con, r16(dst), r16(ctor.0), r16(base)),
                Some(v.origin),
            )?;
        }
        fg.release(mark);
        Ok(())
    }
    fn dicts(&mut self, fg: &mut FnGen<'p>, values: &[DictVal], base: u32) -> CgResult<()> {
        for (i, d) in values.iter().enumerate() {
            self.dict(fg, d, base.saturating_add(count(i)?))?;
        }
        Ok(())
    }
    fn dict(&mut self, fg: &mut FnGen<'p>, d: &DictVal, dst: u32) -> CgResult<()> {
        match &d.kind {
            DictKind::Param(x) => self.key_into(fg, Key::Var(*x), dst, d.origin),
            DictKind::ImplParam(i) => self.key_into(fg, Key::ImplParam(*i), dst, d.origin),
            DictKind::Super { of, index } => {
                let mark = fg.next_reg;
                let r = fg.alloc();
                self.dict(fg, of, r)?;
                fg.emit(
                    Instr::abc(Opcode::Super, r16(dst), r16(r), r16(*index)),
                    Some(d.origin),
                )?;
                fg.release(mark);
                Ok(())
            }
            DictKind::Impl {
                impl_decl,
                args,
                ranges,
                ..
            } => {
                let index = self.implementation(*impl_decl)?;
                if args.is_empty() && ranges.is_empty() {
                    let k = self.constant(ConstDesc::Dict(index))?;
                    fg.load(dst, k, Some(d.origin))
                } else {
                    // 辞書の値は制約の辞書の後に実装の範囲の値を持つ（設計書 02-08「Runtime scope arguments」）。
                    let mark = fg.next_reg;
                    let base = fg.alloc_block(count(args.len().saturating_add(ranges.len()))?);
                    self.dicts(fg, args, base)?;
                    self.range_values(
                        fg,
                        ranges,
                        base.saturating_add(count(args.len())?),
                        d.origin,
                    )?;
                    fg.emit(
                        Instr::abc(Opcode::Dict, r16(dst), r16(index.0), r16(base)),
                        Some(d.origin),
                    )?;
                    fg.release(mark);
                    Ok(())
                }
            }
        }
    }
    fn builder_slot(fg: &mut FnGen<'p>, origin: Span) -> CgResult<u16> {
        let local = fg.builder_slots;
        fg.builder_slots = local.checked_add(1).ok_or_else(|| {
            Box::new(CodegenError::Limit(vec![
                DiagBuilder::new(DiagCode::L0101)
                    .arg("name", &fg.def.name)
                    .primary(origin)
                    .note("limit")
                    .build(),
            ]))
        })?;
        Ok(local)
    }

    fn builder_emit(
        fg: &mut FnGen<'p>,
        opcode: Opcode,
        dst: u16,
        local: u16,
        kind: crate::resolve::builders::BuilderClass,
        args: Vec<u16>,
        origin: Span,
    ) -> CgResult<()> {
        let site = count(fg.builder_sites.len())?;
        fg.emit(Instr::abx(opcode, dst, site), Some(origin))?;
        fg.builder_sites.push(BuilderSite { local, kind, args });
        Ok(())
    }

    fn body_proto(
        &mut self,
        fg: &mut FnGen<'p>,
        body: &'p LComp,
        params: &[Key],
        meta: (bool, String, ProtoOrigin, Span),
    ) -> CgResult<ProtoIdx> {
        let (boundary, name, user_origin, span) = meta;
        let analysis = std::rc::Rc::clone(&fg.analysis);
        let free = analysis.captures(body)?;
        let mut inner = Box::new(self.fn_gen(fg.def, boundary));
        inner.analysis = std::rc::Rc::clone(&analysis);
        inner.method_body = false;
        inner.range_params = r16(count(
            params
                .iter()
                .filter(|key| matches!(key, Key::ClauseRange(..)))
                .count(),
        )?);
        for key in params {
            let r = inner.alloc();
            inner.bind(*key, Loc::Reg(r))?;
        }
        for (i, key) in free.iter().enumerate() {
            let loc = if let Key::ImplParam(_) = key
                && fg.method_body
            {
                Loc::Reg(self.key_operand(fg, *key, span)?)
            } else {
                fg.lookup(*key)?
            };
            inner.captures.push(match loc {
                Loc::Reg(r) => CaptureSource::Reg(r16(r)),
                Loc::Cap(i) => CaptureSource::Capture(r16(i)),
            });
            inner.bind(*key, Loc::Cap(count(i)?))?;
            for candidate in &mut fg.reuse {
                if candidate.aliases.contains(key) {
                    candidate.captured = true;
                }
            }
        }
        let needed = analysis.builders(body);
        if user_origin != ProtoOrigin::UserHandleBody && !needed.is_empty() {
            return Err(internal("builder captured by ordinary body"));
        }
        for (id, kind) in needed {
            let (source, actual) = fg
                .builders
                .get(id)
                .ok_or_else(|| internal("handle builder source missing"))?;
            if actual != kind {
                return Err(internal("handle builder kind mismatch"));
            }
            let target = Self::builder_slot(&mut inner, span)?;
            inner.builders.insert(*id, (target, kind.clone()));
            inner.builder_inputs.push(BuilderInput {
                source: *source,
                target,
                kind: kind.class(),
            });
        }
        let index = self.reserve_proto()?;
        let origin = if !needed.is_empty() || fg.def.origin == DefOrigin::User {
            user_origin
        } else {
            ProtoOrigin::StdlibHelper
        };
        self.pending.push_back(PendingBody {
            index,
            body,
            inner,
            name,
            origin,
            span,
            params: count(params.len())?,
        });
        Ok(index)
    }
    pub(super) fn drain_bodies(&mut self) -> CgResult<()> {
        while let Some(PendingBody {
            index,
            body,
            mut inner,
            name,
            origin,
            span,
            params,
        }) = self.pending.pop_front()
        {
            self.comp(&mut inner, body, Target::Tail, &Reads::default())?;
            let proto = self.finish(*inner, name, origin, Some(span), params)?;
            self.set_proto(index, proto)?;
        }
        Ok(())
    }
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn handle(
        &mut self,
        fg: &mut FnGen<'p>,
        h: &'p Handle<LComp>,
        target: Target,
        origin: Span,
    ) -> CgResult<()> {
        let mark = fg.next_reg;
        let base = fg.alloc_block(count(h.clauses.len().saturating_add(1))?);
        let index = self.body_proto(
            fg,
            &h.body,
            &[],
            (
                false,
                text::HANDLE.to_string(),
                ProtoOrigin::UserHandleBody,
                origin,
            ),
        )?;
        fg.emit(
            Instr::abx(Opcode::Closure, r16(base), index.0),
            Some(origin),
        )?;
        let mut clauses = Vec::new();
        for (i, cl) in h.clauses.iter().enumerate() {
            let op = self.operation(cl.op)?;
            let info = self
                .out
                .op(op)
                .ok_or_else(|| internal("missing operation"))?;
            let name = format!("{}{}>", text::CASE_PREFIX, info.name);
            let params = analysis::clause_params(cl);
            if usize::from(info.arity).saturating_add(1) != params.len() {
                return Err(internal("clause parameter count mismatch"));
            }
            let index = self.body_proto(
                fg,
                &cl.body,
                &params,
                (false, name, ProtoOrigin::UserHandleClause, cl.span),
            )?;
            fg.emit(
                Instr::abx(
                    Opcode::Closure,
                    r16(base.saturating_add(1).saturating_add(count(i)?)),
                    index.0,
                ),
                Some(cl.span),
            )?;
            clauses.push(ClauseDesc {
                op,
                tail_resumptive: cl.tail_resumptive,
            });
        }
        let index = HandlerIdx(count(self.out.handlers.len())?);
        self.out.handlers.push(HandlerDesc { clauses });
        let local = count(fg.handlers.len())?;
        fg.handlers.push(index);
        let dst = fg.result(target);
        fg.emit(
            Instr::abc(Opcode::Handle, r16(dst), r16(base), r16(local)),
            Some(origin),
        )?;
        fg.returned(target, dst, Some(origin))?;
        fg.release(mark);
        Ok(())
    }
    /// 閉じた範囲の式を範囲の表に置き、その番号を返す（設計書 02-08「Runtime scope arguments」）。
    pub(super) fn closed_range(
        &mut self,
        closed: &crate::types::scope::expr::RangeExpr,
    ) -> CgResult<u32> {
        if let Some(i) = self.out.ranges.iter().position(|r| r == closed) {
            count(i)
        } else {
            let i = count(self.out.ranges.len())?;
            self.out.ranges.push(closed.clone());
            Ok(i)
        }
    }
    #[inline(never)]
    fn range_values(
        &mut self,
        fg: &mut FnGen<'p>,
        ranges: &[crate::types::builtin::RangeIndex],
        base: u32,
        origin: Span,
    ) -> CgResult<()> {
        for (i, range) in ranges.iter().enumerate() {
            let dst = base.saturating_add(count(i)?);
            if let Some(closed) = range.range() {
                let index = self.closed_range(closed)?;
                let k = self.constant(ConstDesc::Int(i64::from(index)))?;
                fg.load(dst, k, Some(origin))?;
            } else if let Some(key) = Key::range(range) {
                self.key_into(fg, key, dst, origin)?;
            } else {
                return Err(internal("clause range is not supported by this version"));
            }
        }
        Ok(())
    }

    #[inline(never)]
    fn refinement_call(
        &mut self,
        fg: &mut FnGen<'p>,
        plan: &Arc<crate::types::check_plan::RefineCheckPlan>,
        dicts: &[DictVal],
        args: &'p [LowVal],
        (target, origin): (Target, Span),
        future: &Reads<'_>,
    ) -> CgResult<()> {
        if !dicts.is_empty() || args.len() != plan.env.len().saturating_add(1) {
            return Err(internal("refinement check call disagrees with plan"));
        }
        let index = self.refinement_builtin(plan)?;
        let base = fg.alloc_block(count(args.len())?);
        self.vals(fg, args, base, future)?;
        let dst = fg.result(target);
        fg.emit(
            Instr::abc(Opcode::Prim, r16(dst), r16(index.0), r16(base)),
            Some(origin),
        )?;
        fg.returned(target, dst, Some(origin))
    }

    #[inline(never)]
    fn hidden_ranges(
        &mut self,
        fg: &mut FnGen<'p>,
        kind: &ValKind<LComp>,
        base: u32,
        origin: Span,
    ) -> CgResult<()> {
        let ValKind::Builtin { ranges, .. } = kind else {
            return Err(internal("expected builtin range arguments"));
        };
        let mut offset = 0;
        for range in ranges {
            if range.range().is_none() {
                self.range_values(
                    fg,
                    std::slice::from_ref(range),
                    base.saturating_add(offset),
                    origin,
                )?;
                offset = offset.saturating_add(1);
            }
        }
        Ok(())
    }

    fn top_function(
        &mut self,
        fg: &mut FnGen<'p>,
        binding: BindingId,
        ranges: usize,
        dst: u32,
        origin: Span,
    ) -> CgResult<()> {
        if self.range_count(binding)? != count(ranges)? {
            return Err(internal("function range arity mismatch"));
        }
        let index = self
            .def_protos
            .get(&binding)
            .copied()
            .ok_or_else(|| internal("unknown top-level function"))?;
        let k = self.constant(ConstDesc::Func(index))?;
        fg.load(dst, k, Some(origin))
    }

    #[inline(never)]
    fn top_function_value(
        &mut self,
        fg: &mut FnGen<'p>,
        binding: BindingId,
        ranges: &[crate::types::builtin::RangeIndex],
        dst: u32,
        origin: Span,
    ) -> CgResult<()> {
        if ranges.is_empty() {
            return self.top_function(fg, binding, 0, dst, origin);
        }
        let def = self
            .input
            .defs
            .iter()
            .find(|d| d.binding == binding)
            .ok_or_else(|| internal("unknown function declaration"))?;
        let dicts = count(def.dict_params.len())?;
        let args = count(def.params.len())?;
        let nr = count(ranges.len())?;
        let mark = fg.next_reg;
        let captures = fg.alloc_block(nr);
        self.range_values(fg, ranges, captures, origin)?;
        let mut inner = self.fn_gen(fg.def, true);
        inner.alloc_block(dicts.saturating_add(args));
        let base = inner.alloc_block(
            dicts
                .saturating_add(nr)
                .saturating_add(args)
                .saturating_add(1),
        );
        self.top_function(&mut inner, binding, ranges.len(), base, origin)?;
        for i in 0..dicts {
            inner.emit(
                Instr::abc(
                    Opcode::Move,
                    r16(base.saturating_add(1).saturating_add(i)),
                    r16(i),
                    0,
                ),
                None,
            )?;
        }
        for i in 0..nr {
            inner
                .captures
                .push(CaptureSource::Reg(r16(captures.saturating_add(i))));
            inner.emit(
                Instr::abc(
                    Opcode::GetCap,
                    r16(base
                        .saturating_add(1)
                        .saturating_add(dicts)
                        .saturating_add(i)),
                    r16(i),
                    0,
                ),
                None,
            )?;
        }
        for i in 0..args {
            inner.emit(
                Instr::abc(
                    Opcode::Move,
                    r16(base
                        .saturating_add(1)
                        .saturating_add(dicts)
                        .saturating_add(nr)
                        .saturating_add(i)),
                    r16(dicts.saturating_add(i)),
                    0,
                ),
                None,
            )?;
        }
        inner.emit(
            Instr::abc(
                Opcode::TailCall,
                0,
                r16(base),
                r16(dicts.saturating_add(nr).saturating_add(args)),
            ),
            None,
        )?;
        let proto = self.finish(
            inner,
            def.name.clone(),
            ProtoOrigin::BuiltinValue,
            None,
            dicts.saturating_add(args),
        )?;
        let index = self.reserve_proto()?;
        self.set_proto(index, proto)?;
        fg.emit(Instr::abx(Opcode::Closure, r16(dst), index.0), Some(origin))?;
        fg.release(mark);
        Ok(())
    }

    #[inline(never)]
    fn builtin_into(&mut self, fg: &mut FnGen<'p>, v: &LowVal, dst: u32) -> CgResult<()> {
        let ValKind::Builtin {
            id,
            targs,
            info,
            ranges,
        } = &v.kind
        else {
            return Err(internal("expected builtin value"));
        };
        let mut captures = Vec::new();
        for range in ranges {
            if let Some(key) = Key::range(range) {
                captures.push(match fg.lookup(key)? {
                    Loc::Reg(r) => CaptureSource::Reg(r16(r)),
                    Loc::Cap(i) => CaptureSource::Capture(r16(i)),
                });
            }
        }
        let ranges = range_args(ranges)?;
        let captured = !captures.is_empty();
        let index = self.builtin_value(*id, targs, *info, &ranges, captures, fg.def)?;
        if captured {
            fg.emit(
                Instr::abx(Opcode::Closure, r16(dst), index.0),
                Some(v.origin),
            )?;
            Ok(())
        } else {
            let k = self.constant(ConstDesc::Func(index))?;
            fg.load(dst, k, Some(v.origin))
        }
    }

    fn builtin_value(
        &mut self,
        id: BuiltinId,
        types: &TypeArgs,
        info: BuiltinInfo,
        ranges: &[RangeArg],
        captures: Vec<CaptureSource>,
        def: &'p LowerDef,
    ) -> CgResult<ProtoIdx> {
        let key = (
            id,
            if info.intrinsic.is_some_and(depends_on_type_args) {
                types.tys.clone()
            } else {
                vec![]
            },
            range_key(ranges),
        );
        if captures.is_empty()
            && let Some(index) = self.builtin_protos.get(&key)
        {
            return Ok(*index);
        }
        let decl =
            crate::builtin_catalog::builtin_decl(id).ok_or_else(|| internal("unknown builtin"))?;
        let index = self.reserve_proto()?;
        let mut fg = self.fn_gen(def, true);
        let n = u32::from(decl.arity);
        fg.alloc_block(n.saturating_add(count(captures.len())?).max(1));
        fg.captures = captures;
        for i in 0..count(fg.captures.len())? {
            fg.emit(
                Instr::abc(Opcode::GetCap, r16(n.saturating_add(i)), r16(i), 0),
                None,
            )?;
        }
        if let Some(intrinsic) = info.intrinsic {
            let args: Vec<u32> = (0..n).collect();
            self.emit_plan(&mut fg, plan(intrinsic, types)?, &args, 0, None)?;
        } else {
            let b = self.scoped_builtin(id, info.op, ranges)?;
            fg.emit(
                Instr::abc(
                    if info.class == Capability::Io {
                        Opcode::Io
                    } else {
                        Opcode::Prim
                    },
                    0,
                    r16(b.0),
                    0,
                ),
                None,
            )?;
        }
        fg.emit(Instr::abc(Opcode::Return, 0, 0, 0), None)?;
        let proto = self.finish(
            fg,
            decl.name.to_string(),
            ProtoOrigin::BuiltinValue,
            None,
            n,
        )?;
        self.set_proto(index, proto)?;
        if hidden_count(ranges) == 0 {
            self.builtin_protos.insert(key, index);
        }
        Ok(index)
    }
    #[inline(never)]
    fn op_into(
        &mut self,
        fg: &mut FnGen<'p>,
        binding: BindingId,
        ranges: &[crate::types::builtin::RangeIndex],
        dst: u32,
        origin: Span,
    ) -> CgResult<()> {
        if self.range_count(binding)? != count(ranges.len())? {
            return Err(internal("operation range arity mismatch"));
        }
        if ranges.is_empty() {
            let index = self.op_value(binding, fg.def)?;
            let k = self.constant(ConstDesc::Func(index))?;
            return fg.load(dst, k, Some(origin));
        }
        let op = self.operation(binding)?;
        let info = self
            .out
            .op(op)
            .ok_or_else(|| internal("missing operation"))?;
        let name = info.name.clone();
        let total = u32::from(info.arity);
        let nr = count(ranges.len())?;
        let n = total
            .checked_sub(nr)
            .ok_or_else(|| internal("operation range arity mismatch"))?;
        let args = self
            .input
            .ops
            .iter()
            .find(|op| op.binding == binding)
            .ok_or_else(|| internal("missing operation declaration"))?
            .param_names
            .len();
        let dicts = n
            .checked_sub(count(args)?)
            .ok_or_else(|| internal("operation dictionary arity mismatch"))?;
        let mark = fg.next_reg;
        let captures = fg.alloc_block(nr);
        self.range_values(fg, ranges, captures, origin)?;
        let mut inner = self.fn_gen(fg.def, true);
        inner.alloc_block(n);
        let base = inner.alloc_block(total.max(1));
        // 操作を値にすると参照時の具体化が固定されるため、呼び出しごとの引数とは別に捕える（設計書 02-07「Function values and captures」）。
        for i in 0..dicts {
            inner.emit(
                Instr::abc(Opcode::Move, r16(base.saturating_add(i)), r16(i), 0),
                None,
            )?;
        }
        for i in 0..nr {
            inner
                .captures
                .push(CaptureSource::Reg(r16(captures.saturating_add(i))));
            inner.emit(
                Instr::abc(
                    Opcode::GetCap,
                    r16(base.saturating_add(dicts).saturating_add(i)),
                    r16(i),
                    0,
                ),
                None,
            )?;
        }
        for i in dicts..n {
            inner.emit(
                Instr::abc(
                    Opcode::Move,
                    r16(base.saturating_add(nr).saturating_add(i)),
                    r16(i),
                    0,
                ),
                None,
            )?;
        }
        inner.emit(Instr::abc(Opcode::Perform, 0, r16(op.0), r16(base)), None)?;
        inner.emit(Instr::abc(Opcode::Return, 0, 0, 0), None)?;
        let proto = self.finish(inner, name, ProtoOrigin::BuiltinValue, None, n)?;
        let index = self.reserve_proto()?;
        self.set_proto(index, proto)?;
        fg.emit(Instr::abx(Opcode::Closure, r16(dst), index.0), Some(origin))?;
        fg.release(mark);
        Ok(())
    }

    fn op_value(&mut self, binding: BindingId, def: &'p LowerDef) -> CgResult<ProtoIdx> {
        if let Some(index) = self.op_protos.get(&binding) {
            return Ok(*index);
        }
        let op = self.operation(binding)?;
        let info = self
            .out
            .op(op)
            .ok_or_else(|| internal("missing operation"))?;
        let name = info.name.clone();
        let n = u32::from(info.arity);
        let index = self.reserve_proto()?;
        let mut fg = self.fn_gen(def, true);
        fg.alloc_block(n.max(1));
        fg.emit(Instr::abc(Opcode::Perform, 0, r16(op.0), 0), None)?;
        fg.emit(Instr::abc(Opcode::Return, 0, 0, 0), None)?;
        let proto = self.finish(fg, name, ProtoOrigin::BuiltinValue, None, n)?;
        self.set_proto(index, proto)?;
        self.op_protos.insert(binding, index);
        Ok(index)
    }
}

fn const_ty(c: &Const) -> Ty {
    use BuiltinTypeId as T;
    Ty::Con(
        TyCon::Builtin(match c {
            Const::Int(_) => T::INTEGER,
            Const::Float(_) => T::FLOAT,
            Const::Int8(_) => T::INTEGER8,
            Const::Int16(_) => T::INTEGER16,
            Const::Int32(_) => T::INTEGER32,
            Const::UInt16(_) => T::UNSIGNED_INTEGER16,
            Const::UInt32(_) => T::UNSIGNED_INTEGER32,
            Const::UInt64(_) => T::UNSIGNED_INTEGER64,
            Const::Float32(_) => T::FLOAT32,
            Const::Str(_) => T::STRING,
            Const::Char(_) => T::CHARACTER,
            Const::Bool(_) => T::BOOLEAN,
            Const::Unit => T::UNIT,
            Const::Byte(_) => T::BYTE,
            Const::Decimal(_) => T::DECIMAL,
        }),
        Vec::new(),
        crate::types::builtin::RangeIndex::TOP,
    )
}

mod text {
    pub const LAMBDA: &str = "<lambda>";
    pub const LAZY: &str = "<lazy>";
    pub const HANDLE: &str = "<handle>";
    pub const CASE_PREFIX: &str = "<case ";
}

fn range_args(ranges: &[crate::types::builtin::RangeIndex]) -> CgResult<Vec<RangeArg>> {
    let mut hidden = 0_u16;
    ranges
        .iter()
        .map(|range| {
            if let Some(closed) = range.range() {
                Ok(RangeArg::Closed(closed.clone()))
            } else if Key::range(range).is_some() {
                let i = hidden;
                hidden = hidden
                    .checked_add(1)
                    .ok_or_else(|| internal("too many hidden range values"))?;
                Ok(RangeArg::Hidden(i))
            } else {
                Err(internal("clause range is not supported by this version"))
            }
        })
        .collect()
}

fn hidden_count(ranges: &[RangeArg]) -> usize {
    ranges
        .iter()
        .filter(|r| matches!(r, RangeArg::Hidden(_)))
        .count()
}

pub(super) fn range_key(ranges: &[RangeArg]) -> Vec<Option<crate::types::scope::expr::RangeExpr>> {
    ranges
        .iter()
        .map(|r| match r {
            RangeArg::Closed(r) => Some(r.clone()),
            RangeArg::Hidden(_) => None,
        })
        .collect()
}
