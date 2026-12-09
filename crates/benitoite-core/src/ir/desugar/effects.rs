//! 関数の境界、解放、遅延、ハンドラを移す（設計書 01-12「First-release extensions」、02-06「Core IR」）。
use super::*;
use crate::typeck::TryKind;
use crate::types::EffectName;

mod text {
    pub(super) const OPTION_NONE: &str = "expected a value, got Option.None";
}

impl State<'_> {
    /// 01-12「Function boundaries and `escape`: mid-body `return` and `try`」の `Result` と `Option` の `try` の二つの行。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    pub(super) fn try_expr(&mut self, e: &ast::TryExpr) -> Result<Comp, InternalError> {
        let info = self
            .types
            .try_kinds
            .get(e.id)
            .cloned()
            .ok_or_else(|| error(format!("missing try_kinds for {:?}", e.id)))?;
        let Ty::Con(_, input_args, _) = self.ty(e.value.id())? else {
            return Err(error("try operand has no type arguments"));
        };
        let mut pending = vec![];
        let scrutinee = self.eval(&e.value, &mut pending)?;
        self.finish_try(e, info, input_args, pending, scrutinee)
    }

    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn finish_try(
        &mut self,
        e: &ast::TryExpr,
        info: crate::typeck::TryInfo,
        input_args: Vec<Ty>,
        pending: Vec<(Var, Comp)>,
        scrutinee: CoreVal,
    ) -> Result<Comp, InternalError> {
        let (success, failure) = match info.kind {
            TryKind::Result => ("Benitoite.Result.Ok", "Benitoite.Result.Error"),
            TryKind::Option => ("Benitoite.Option.Some", "Benitoite.Option.None"),
        };
        let y = self.var(
            None,
            input_args
                .first()
                .cloned()
                .ok_or_else(|| error("try success type missing"))?,
        )?;
        let (adt, ok_tag) = self.std_ctor(success)?;
        let (failure_adt, fail_tag) = self.std_ctor(failure)?;
        if adt != failure_adt {
            return Err(error("try constructors belong to different ADTs"));
        }
        let (fail_vars, fail_patterns, fail_values) = match info.kind {
            TryKind::Result => {
                let z = self.var(
                    None,
                    input_args
                        .get(1)
                        .cloned()
                        .ok_or_else(|| error("try error type missing"))?,
                )?;
                (
                    vec![z.clone()],
                    vec![CorePat::Var(z.id)],
                    vec![variable(&z, e.span)],
                )
            }
            TryKind::Option => (vec![], vec![], vec![]),
        };
        let failed = match (&e.action, info.action) {
            (
                ast::TryAction::ImplicitReturn | ast::TryAction::Return { .. },
                crate::typeck::TryActionInfo::Return { ret },
            ) => {
                let Ty::Con(_, ret_args, _) = &ret else {
                    return Err(error("try return has no type arguments"));
                };
                Comp {
                    kind: CompKind::Escape(value(
                        ValKind::Ctor {
                            adt,
                            tag: fail_tag,
                            tys: ret_args.clone(),
                            args: fail_values,
                        },
                        ret,
                        e.span,
                    )),
                    ty: self.ty(e.id)?,
                    eff: EffectSet::empty(),
                    origin: e.span,
                }
            }
            (
                ast::TryAction::Die { message, .. },
                crate::typeck::TryActionInfo::Die { show, exit },
            ) => self.die_failure(e, message.as_deref(), show.as_ref(), exit, &fail_values)?,
            _ => return Err(error("try action does not match typechecked action")),
        };
        let body = Comp {
            ty: self.ty(e.id)?,
            eff: failed.eff.clone(),
            origin: e.span,
            kind: CompKind::Match {
                scrutinee,
                rows: vec![
                    MatchRow {
                        pattern: CorePat::Ctor {
                            adt,
                            tag: ok_tag,
                            args: vec![CorePat::Var(y.id)],
                        },
                        arm: 0,
                    },
                    MatchRow {
                        pattern: CorePat::Ctor {
                            adt,
                            tag: fail_tag,
                            args: fail_patterns,
                        },
                        arm: 1,
                    },
                ],
                arms: vec![
                    MatchArm {
                        vars: vec![y.clone()],
                        guard: None,
                        body: returned(variable(&y, e.span)),
                    },
                    MatchArm {
                        vars: fail_vars,
                        guard: None,
                        body: failed,
                    },
                ],
            },
        };
        Ok(finish(pending, body, e.span))
    }

    // 説明と表示を失敗側にだけ束縛し、純粋な計算でも停止の順序と一回性を保つ
    // （設計書 02-06「Internal exit reporting」）。辞書と exit の選択は型検査済みの表に従う。
    #[inline(never)]
    fn die_failure(
        &mut self,
        e: &ast::TryExpr,
        message: Option<&ast::Expr>,
        show: Option<&crate::types::DictExpr>,
        exit: BindingId,
        failures: &[CoreVal],
    ) -> Result<Comp, InternalError> {
        let mut pending = vec![];
        let message = message
            .map(|m| self.eval(m, &mut pending).map(Box::new))
            .transpose()?;
        let cause = match (failures, show) {
            ([failure], Some(show)) => {
                let method = self
                    .resolved
                    .stdlib("Benitoite.Trait.Show.show")
                    .ok_or_else(|| error("missing standard Show.show"))?;
                let BindingKind::Method { index, .. } = self.binding(method)?.kind else {
                    return Err(error("standard Show.show is not a method"));
                };
                Comp {
                    kind: CompKind::Method(Box::new(MethodCall {
                        dict: self.dict(show, e.span)?,
                        method: index,
                        targs: TypeArgs::default(),
                        ranges: Vec::new(),
                        dicts: vec![],
                        args: vec![failure.clone()],
                    })),
                    ty: basic(BuiltinTypeId::STRING),
                    eff: EffectSet::empty(),
                    origin: e.span,
                }
            }
            ([], None) => returned(value(
                ValKind::Const(Const::Str(text::OPTION_NONE.into())),
                basic(BuiltinTypeId::STRING),
                e.span,
            )),
            _ => return Err(error("try failure does not match Show dictionary")),
        };
        let cause = Box::new(bind(self, cause, &mut pending)?);
        let id = self
            .resolved
            .builtin_ops
            .get(exit)
            .copied()
            .ok_or_else(|| error("die exit is not a builtin operation"))?;
        let func = self.builtin(
            id,
            Some(exit),
            Some(exit),
            TypeArgs {
                tys: vec![TypeArg::Ty(self.ty(e.id)?)],
                effects: vec![],
            },
            e.span,
        )?;
        let mut call = app(
            func,
            vec![],
            vec![value(
                ValKind::Const(Const::Int(1)),
                basic(BuiltinTypeId::INTEGER),
                e.span,
            )],
            e.span,
        )?;
        let CompKind::App { exit_report, .. } = &mut call.kind else {
            return Err(error("die exit did not produce an application"));
        };
        *exit_report = Some(ExitReportArgs { cause, message });
        Ok(finish(pending, call, e.span))
    }

    pub(super) fn std_ctor(&self, name: &str) -> Result<(BindingId, u32), InternalError> {
        let id = self
            .resolved
            .stdlib(name)
            .ok_or_else(|| error(format!("missing stdlib {name}")))?;
        match self.binding(id)?.kind {
            BindingKind::Ctor { data, tag } => Ok((data, tag)),
            BindingKind::Fn
            | BindingKind::BuiltinFn(_)
            | BindingKind::ImplFn { .. }
            | BindingKind::Const
            | BindingKind::Data
            | BindingKind::BuiltinType(_)
            | BindingKind::Alias
            | BindingKind::ExternalType
            | BindingKind::Record
            | BindingKind::Field { .. }
            | BindingKind::Tester { .. }
            | BindingKind::Trait
            | BindingKind::Method { .. }
            | BindingKind::Effect
            | BindingKind::BuiltinEffect(_)
            | BindingKind::Op { .. }
            | BindingKind::Module(_)
            | BindingKind::NamespaceRoot
            | BindingKind::TypeParam { .. }
            | BindingKind::RangeParam { .. }
            | BindingKind::EffectVar { .. }
            | BindingKind::Local(_)
            | BindingKind::RefinementBinder => {
                Err(error(format!("invalid stdlib constructor {name}: {id:?}")))
            }
        }
    }

    /// 01-12「Release frames and runtime-error continuations: `with`」の `with` の行。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    pub(super) fn with(
        &mut self,
        e: &ast::WithExpr,
        position: Position,
    ) -> Result<Comp, InternalError> {
        let body_position = match position {
            Position::Tail | Position::Result => Position::Result,
            Position::Other => Position::Other,
        };
        self.with_binds(&e.binds, &e.body, body_position)
    }
    fn with_binds(
        &mut self,
        binds: &[ast::WithBind],
        block: &ast::Block,
        position: Position,
    ) -> Result<Comp, InternalError> {
        let Some((b, rest)) = binds.split_first() else {
            return self.block(block, position);
        };
        let bound = self.expr(&b.value, Position::Other)?;
        let var = self.local(b.id, Some(b.name.text.clone()), self.ty(b.id)?)?;
        let body = self.with_binds(rest, block, position)?;
        let comp = Comp {
            ty: body.ty.clone(),
            eff: state_effect(&body.eff),
            origin: b.span,
            kind: CompKind::Use {
                resource: variable(&var, b.span),
                body: Box::new(body),
            },
        };
        Ok(let_comp(var, bound, comp, b.span))
    }

    /// 01-12「Store: mutable cells and explicit laziness」の `lazy` の規則。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    pub(super) fn lazy(&mut self, e: &ast::LazyExpr) -> Result<Comp, InternalError> {
        let id = self.body_id()?;
        let conts = std::mem::take(&mut self.conts);
        let return_ty = self.return_ty.take();
        let body = self.block(&e.body, Position::Other);
        self.return_ty = return_ty;
        self.conts = conts;
        let body = body?;
        Ok(Comp {
            ty: Ty::Con(
                TyCon::Builtin(BuiltinTypeId::LAZY),
                vec![body.ty.clone()],
                crate::types::builtin::RangeIndex::TOP,
            ),
            eff: EffectSet::empty(),
            origin: e.span,
            kind: CompKind::Lazy {
                id,
                body: Box::new(body),
            },
        })
    }

    /// 節が束縛する操作の範囲パラメータの列と個数。利用者の操作の範囲パラメータだけを
    /// 節に固有の剛な範囲の変数にする。組み込みの操作の節は保護本体の効果から選んだ
    /// 閉じた範囲で署名を具体化するので、束縛の個数は 0 である（設計書 01-06
    /// 「Typing effect declarations and handlers (first release)」）。
    fn clause_range_arguments(
        &self,
        op: BindingId,
        clause: NodeId,
    ) -> Result<(Vec<crate::types::builtin::RangeIndex>, u32), InternalError> {
        let Some(signature) = self.types.range_signatures.get(op) else {
            return Ok((Vec::new(), 0));
        };
        if signature.range_count() == 0 || self.resolved.builtin_ops.get(op).is_some() {
            return Ok((Vec::new(), 0));
        }
        let mut indices = Vec::with_capacity(signature.kinds.len());
        for (index, kind) in signature.kinds.iter().enumerate() {
            indices.push(crate::types::builtin::RangeIndex::clause_var(
                clause,
                number(index)?,
                *kind,
            ));
        }
        Ok((indices, number(signature.range_count())?))
    }

    /// 01-12「Handlers」の `handle` と節の規則。`Resume` のエフェクトは節を作った後に確定する。
    // 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    pub(super) fn handle(&mut self, e: &ast::HandleExpr) -> Result<Comp, InternalError> {
        let info = self
            .types
            .handlers
            .get(e.id)
            .cloned()
            .ok_or_else(|| error(format!("missing handlers for {:?}", e.id)))?;
        if e.clauses.len() != info.clauses.len() {
            return Err(error("handler clause count mismatch"));
        }
        let id = self.body_id()?;
        let body = self.block(&e.body, Position::Other)?;
        let mut clauses = vec![];
        for (clause, info) in e.clauses.iter().zip(&info.clauses) {
            let id = self.body_id()?;
            let mut params = vec![];
            for p in &clause.params {
                params.push(if let Some(n) = &p.name {
                    self.local(p.id, Some(n.text.clone()), self.ty(p.id)?)?
                } else {
                    self.var(None, self.ty(p.id)?)?
                });
            }
            let scheme = super::decls::erase_scheme(self.declared(info.op)?.clone());
            let rigid = scheme
                .type_params
                .iter()
                .enumerate()
                .map(|(i, _)| {
                    if i == 1
                        && let Some(t) = &info.failure_type
                    {
                        return Ok(TypeArg::Ty(t.clone()));
                    }
                    Ok(TypeArg::Ty(Ty::Rigid {
                        clause: clause.id,
                        index: number(i)?,
                    }))
                })
                .collect::<Result<Vec<_>, InternalError>>()?;
            // 利用者の操作の範囲パラメータは、節に固有の剛な範囲の変数として節の型に現れる。
            // 結果型の範囲変数もその列で具体化してから型引数を当てる（設計書 01-06
            // 「Typing effect declarations and handlers (first release)」）。
            let (clause_ranges, nranges) = self.clause_range_arguments(info.op, clause.id)?;
            let arg = if nranges == 0 {
                scheme.ret.subst(&rigid, &[])
            } else {
                let ret = scheme
                    .ret
                    .instantiate_indices(&clause_ranges)
                    .ok_or_else(|| error("clause result range instantiation failed"))?;
                ret.subst(&rigid, &[])
            };
            let cont = ContVar {
                id: VarId(fresh(&mut self.vars)?),
                arg,
            };
            let dict_params = scheme
                .class_constraints
                .iter()
                .map(|constraint| {
                    Ok(DictParam {
                        var: VarId(fresh(&mut self.vars)?),
                        constraint: *constraint,
                    })
                })
                .collect::<Result<Vec<_>, InternalError>>()?;
            self.clause_dicts.insert(clause.id, dict_params.clone());
            self.conts.push((cont.clone(), self.ty(e.id)?));
            let body = self.block(&clause.body, Position::Other)?;
            self.conts.pop();
            self.clause_dicts.remove(&clause.id);
            clauses.push(Clause {
                failure_type: info.failure_type.clone(),
                id,
                node: clause.id,
                op: info.op,
                dict_params,
                nranges,
                params,
                cont,
                tail_resumptive: info.tail_resumptive,
                body,
                span: clause.span,
            });
        }
        let mut handle = Handle {
            id,
            body,
            clauses,
            handled: info.handled,
        };
        settle_handle(&mut handle);
        let eff = handle_effect(&handle, &[]);
        Ok(Comp {
            kind: CompKind::Handle(Box::new(handle)),
            ty: self.ty(e.id)?,
            eff,
            origin: e.span,
        })
    }

    /// 01-12「Handlers」の `resume(v)` の規則。最も内側の節の継続を指す。
    pub(super) fn resume(&mut self, e: &ast::ResumeExpr) -> Result<Comp, InternalError> {
        let (cont, ty) = self
            .conts
            .last()
            .cloned()
            .ok_or_else(|| error(format!("no enclosing continuation for {:?}", e.id)))?;
        let mut pending = vec![];
        let value = self.eval(&e.value, &mut pending)?;
        Ok(finish(
            pending,
            Comp {
                kind: CompKind::Resume {
                    cont: cont.id,
                    value,
                },
                ty,
                eff: EffectSet::empty(),
                origin: e.span,
            },
            e.span,
        ))
    }
}

fn state_effect(eff: &EffectSet) -> EffectSet {
    let mut eff = eff.clone();
    eff.insert_name(EffectName::Builtin(
        BuiltinEffectId::STATE,
        crate::types::builtin::RangeIndex::TOP,
    ));
    eff
}
fn without(eff: &EffectSet, removed: &EffectSet) -> EffectSet {
    EffectSet {
        failures: eff
            .failures
            .iter()
            .filter(|t| !removed.failures.contains(t))
            .cloned()
            .collect(),
        names: eff
            .names
            .iter()
            .filter(|n| !removed.names.contains(n))
            .cloned()
            .collect(),
        vars: eff
            .vars
            .iter()
            .filter(|n| !removed.vars.contains(n))
            .copied()
            .collect(),
    }
}

/// 節自身の再開のエフェクトを除いて ε を求める。入れ子のハンドラも同じ規則で求める
/// （設計書 02-06「Core IR」の表の後の段落）。
fn handle_effect(h: &Handle<Comp>, skipped: &[VarId]) -> EffectSet {
    let mut removed = h.handled.clone();
    for clause in &h.clauses {
        if let Some(t) = &clause.failure_type {
            removed.insert_failure(t.clone());
        }
    }
    let mut eff = without(&effect_without(&h.body, skipped), &removed);
    let mut inner = skipped.to_vec();
    inner.extend(h.clauses.iter().map(|c| c.cont.id));
    for clause in &h.clauses {
        eff = eff.union(&effect_without(&clause.body, &inner));
    }
    // 節の本体の効果は handle の式の効果へ流れる。節が束縛した剛な範囲の変数の原子は、
    // 外の文脈の効果に残さず同名の Top の原子に丸める（型検査の被覆で Top を要求する
    // のと同じ扱い。設計書 01-06「Typing effect declarations and handlers (first release)」）。
    let clauses: Vec<_> = h.clauses.iter().map(|clause| clause.node).collect();
    widen_clause_atoms(&eff, &clauses)
}
/// 節が束縛した剛な範囲の変数を持つ原子を、同名の Top の原子にする。
fn widen_clause_atoms(eff: &EffectSet, clauses: &[crate::base::NodeId]) -> EffectSet {
    let mut out = EffectSet {
        failures: eff.failures.clone(),
        names: vec![],
        vars: eff.vars.clone(),
    };
    for name in &eff.names {
        let widened = if name
            .index()
            .clause_variable()
            .is_some_and(|(clause, _, _)| clauses.contains(&clause))
        {
            match name {
                EffectName::Builtin(id, _) => {
                    EffectName::Builtin(*id, crate::types::builtin::RangeIndex::TOP)
                }
                EffectName::User(id, _) => {
                    EffectName::User(*id, crate::types::builtin::RangeIndex::TOP)
                }
            }
        } else {
            name.clone()
        };
        out.insert_name(widened);
    }
    out
}
fn effect_without(c: &Comp, skipped: &[VarId]) -> EffectSet {
    match &c.kind {
        CompKind::BuilderLet { body, .. } => effect_without(body, skipped),
        CompKind::BuilderOp { .. } => EffectSet::empty(),
        CompKind::Return(_) | CompKind::Escape(_) | CompKind::Lazy { .. } => EffectSet::empty(),
        CompKind::Let { bound, body, .. } => {
            effect_without(bound, skipped).union(&effect_without(body, skipped))
        }
        CompKind::App { .. } | CompKind::Method(_) => c.eff.clone(),
        CompKind::Resume { cont, .. } => {
            if skipped.contains(cont) {
                EffectSet::empty()
            } else {
                c.eff.clone()
            }
        }
        CompKind::If {
            then_branch,
            else_branch,
            ..
        } => effect_without(then_branch, skipped).union(&effect_without(else_branch, skipped)),
        CompKind::Match { arms, .. } => arms.iter().fold(EffectSet::empty(), |e, a| {
            let e = e.union(&effect_without(&a.body, skipped));
            a.guard
                .as_ref()
                .map_or(e.clone(), |g| e.union(&effect_without(g, skipped)))
        }),
        CompKind::Use { body, .. } => state_effect(&effect_without(body, skipped)),
        CompKind::Handle(h) => handle_effect(h, skipped),
    }
}

fn settle_handle(h: &mut Handle<Comp>) {
    let eff = handle_effect(h, &[]);
    for clause in &mut h.clauses {
        patch_resume(&mut clause.body, clause.cont.id, &eff);
    }
}
/// 再開を確定して外へエフェクトを求め直す。ラムダと遅延には入り込まない（`resume` はそこに書けない。設計書 02-03「Context restrictions」）。
fn patch_resume(c: &mut Comp, target: VarId, eff: &EffectSet) {
    match &mut c.kind {
        CompKind::BuilderLet { body, .. } => {
            patch_resume(body, target, eff);
            c.eff = body.eff.clone();
        }
        CompKind::BuilderOp { .. } => {}
        CompKind::Resume { cont, .. } => {
            if *cont == target {
                c.eff = eff.clone();
            }
        }
        CompKind::Return(_)
        | CompKind::Escape(_)
        | CompKind::Lazy { .. }
        | CompKind::App { .. }
        | CompKind::Method(_) => {}
        CompKind::Let { bound, body, .. } => {
            patch_resume(bound, target, eff);
            patch_resume(body, target, eff);
            c.eff = bound.eff.union(&body.eff);
        }
        CompKind::If {
            then_branch,
            else_branch,
            ..
        } => {
            patch_resume(then_branch, target, eff);
            patch_resume(else_branch, target, eff);
            c.eff = then_branch.eff.union(&else_branch.eff);
        }
        CompKind::Match { arms, .. } => {
            c.eff = EffectSet::empty();
            for arm in arms {
                if let Some(g) = &mut arm.guard {
                    patch_resume(g, target, eff);
                    c.eff = c.eff.union(&g.eff);
                }
                patch_resume(&mut arm.body, target, eff);
                c.eff = c.eff.union(&arm.body.eff);
            }
        }
        CompKind::Use { body, .. } => {
            patch_resume(body, target, eff);
            c.eff = state_effect(&body.eff);
        }
        CompKind::Handle(h) => {
            patch_resume(&mut h.body, target, eff);
            for clause in &mut h.clauses {
                patch_resume(&mut clause.body, target, eff);
            }
            settle_handle(h);
            c.eff = handle_effect(h, &[]);
        }
    }
}
