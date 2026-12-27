//! ハンドラの節を剛な型パラメータで検査する（設計書 01-06「Typing effect declarations and handlers (first release)」、02-05）。
use super::super::{
    ClauseInfo, HandleInfo,
    context::{Body, ClauseContext, IArg, JoinSource, lift, reason, substitute},
    generate::{
        block_pattern_value_candidate, flow_with_reason_value, push_join, value_context_id,
    },
    infer::{Constraint, IEffect, IFnTy, ITy, ReasonKind},
    refine_ctx::{bind_param_terms, bind_result_terms},
};
use crate::base::{BindingId, NodeId, Span};
use crate::diag::internal::{FaultThread, internal_diagnostic};
use crate::diag::{DiagBuilder, DiagCode};
use crate::modules::ModuleKind;
use crate::resolve::{BindingKind, DeclSite};
use crate::syntax::ast::HandleExpr;
use crate::typeck::infer::{IContract, ValueCtxEntry};
use crate::types::builtin::{BuiltinEffectId, RangeIndex};
use crate::types::refine::{Term, TermVar};
use crate::types::scope::expr::RangeExpr;
use crate::types::signature::RangeSignature;
use crate::types::{EffectName, EffectSet, Ty};
use std::collections::BTreeMap;

/// 選択の入力は保護本体の効果だけであり、前の推論の型変数は持ち越さない。
#[derive(Clone, PartialEq, Eq)]
pub(in crate::typeck) struct Selection {
    ranges: BTreeMap<BindingId, Vec<RangeExpr>>,
    handled: EffectSet,
}

pub(in crate::typeck) struct CheckedHandle<'a> {
    expression: &'a HandleExpr,
    body_effect: IEffect,
    selected: Selection,
    /// ハンドラの式の型。節の剛な範囲の変数の漏れを解いた後に調べる。
    ty: ITy,
    /// 範囲パラメータを持つ利用者の操作の節の本体の型。節の番号・位置・型。
    rigid_clauses: Vec<(NodeId, Span, ITy)>,
    /// 漏れの診断を一度だけ出したか。
    leaked: bool,
}

fn select(ctx: &Body<'_, '_>, e: &HandleExpr, body: &EffectSet) -> Selection {
    let mut ranges = BTreeMap::new();
    let mut seen = BTreeMap::new();
    for clause in &e.clauses {
        let Some(op) = ctx.decls.reference(clause.op.id).filter(|op| {
            ctx.decls
                .resolved
                .bindings
                .get(*op)
                .is_some_and(|b| matches!(b.kind, BindingKind::Op { .. }))
        }) else {
            continue;
        };
        seen.insert(op, ());
        // 利用者の操作の範囲パラメータは、保護本体の効果から一つの閉じた範囲を選ばない。
        // 節の本体を全ての閉じた範囲の具体化について検査するので、剛な範囲の変数で扱う。
        // 組み込みの操作は従来どおり、保護本体の効果から節の一つの範囲を選ぶ。
        if let Some(signature) = ctx.decls.out.range_signatures.get(op)
            && signature.range_count() != 0
            && !user_declaration(ctx, op)
            && let Some(scheme) = ctx.decls.out.decl_types.get(op)
        {
            ranges.insert(op, signature.clause_ranges(scheme, body));
        }
    }
    let failure_op = ctx.decls.resolved.stdlib("Benitoite.Failure.raise");
    let failure = failure_op.is_some_and(|op| seen.contains_key(&op));
    let mut handled = EffectSet::empty();
    for (_, effect) in ctx.decls.out.effects.iter() {
        if !failure
            && effect.issuers.is_empty()
            && !effect.ops.is_empty()
            && effect.ops.iter().all(|op| seen.contains_key(op))
        {
            handled.insert_name(effect.name.clone());
            for atom in &body.names {
                if same_name(atom, &effect.name) {
                    handled.insert_name(atom.clone());
                }
            }
        }
    }
    Selection { ranges, handled }
}

/// 全ての節からの制約も解いた後、暫定値との一致を必ず確認する。
/// 関数の呼び出し元は不一致の選択だけを更新して本体を作り直す。
/// それ以外の入口でも、不一致の推論結果を受理しない。
pub(in crate::typeck) fn recheck(ctx: &mut Body<'_, '_>) {
    let mut changed_at = None;
    for checked in &ctx.checked_handlers {
        let body = ctx.solver.finalize_effect(&checked.body_effect);
        let selected = select(ctx, checked.expression, &body);
        if selected != checked.selected {
            changed_at.get_or_insert(checked.expression.span);
            ctx.handler_revisions
                .insert(checked.expression.id, selected);
        }
    }
    if let Some(span) = changed_at {
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0521)
                .primary(span)
                .help("annotation")
                .build(),
        );
    }
    // 節の剛な範囲の変数は、その節の本体の中だけで意味を持つ。節の結果の型や
    // handle の式の型へ漏れる形は、型の照合では受理されない形として断る
    // （設計書 01-06「Typing effect declarations and handlers (first release)」）。
    let mut leaks = Vec::new();
    for (index, checked) in ctx.checked_handlers.iter().enumerate() {
        if checked.leaked || checked.rigid_clauses.is_empty() {
            continue;
        }
        let clauses: std::collections::BTreeSet<_> = checked
            .rigid_clauses
            .iter()
            .map(|(clause, _, _)| *clause)
            .collect();
        let mut leak = None;
        for (_, span, ty) in &checked.rigid_clauses {
            let found = ctx.solver.finalize(ty, ctx.decls.resolved);
            if contains_clause_range(&found, &clauses) {
                leak = Some((*span, found));
                break;
            }
        }
        if leak.is_none() {
            let found = ctx.solver.finalize(&checked.ty, ctx.decls.resolved);
            if contains_clause_range(&found, &clauses) {
                leak = Some((checked.expression.span, found));
            }
        }
        if let Some((span, found)) = leak {
            leaks.push((index, span, found));
        }
    }
    for (index, span, found) in leaks {
        let expected = widen_clause_ranges(&found);
        let [expected_text, found_text] = ctx.show_types([&lift(&expected), &lift(&found)]);
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0401)
                .primary(span)
                .arg("expected", expected_text)
                .arg("found", found_text)
                .build(),
        );
        if let Some(checked) = ctx.checked_handlers.get_mut(index) {
            checked.leaked = true;
        }
    }
}

/// 節の剛な範囲の変数を含む型か。節の範囲は値の型、関数型の潜在効果、失敗の型に現れる。
fn contains_clause_range(ty: &Ty, clauses: &std::collections::BTreeSet<NodeId>) -> bool {
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            Ty::Con(_, args, index) => {
                if index
                    .clause_variable()
                    .is_some_and(|(clause, _, _)| clauses.contains(&clause))
                {
                    return true;
                }
                pending.extend(args);
            }
            Ty::App(_, args) => pending.extend(args),
            Ty::Fn(function) => {
                if function.effects.names.iter().any(|atom| {
                    atom.index()
                        .clause_variable()
                        .is_some_and(|(clause, _, _)| clauses.contains(&clause))
                }) {
                    return true;
                }
                pending.extend(function.effects.failures.iter());
                pending.extend(function.params.iter());
                pending.push(&function.ret);
            }
            Ty::Refined(refined) => pending.push(refined.base()),
            Ty::Param(_) | Ty::Rigid { .. } => {}
        }
    }
    false
}

/// 節の外から見た型。節の剛な範囲の変数は、範囲を選ばない Top として見る。
pub(in crate::typeck) fn widen_clause_ranges(ty: &Ty) -> Ty {
    match ty {
        Ty::Con(con, args, index) => Ty::Con(
            *con,
            args.iter().map(widen_clause_ranges).collect(),
            if index.clause_variable().is_some() {
                RangeIndex::TOP
            } else {
                index.clone()
            },
        ),
        Ty::App(head, args) => Ty::App(*head, args.iter().map(widen_clause_ranges).collect()),
        Ty::Fn(function) => Ty::Fn(Box::new(crate::types::FnTy {
            param_names: function.param_names.clone(),
            params: function.params.iter().map(widen_clause_ranges).collect(),
            ret: widen_clause_ranges(&function.ret),
            effects: widen_clause_ranges_effects(&function.effects),
        })),
        Ty::Refined(refined) => Ty::refined_shared(
            widen_clause_ranges(refined.base()),
            refined.binder().clone(),
            crate::types::refine::SharedPred::clone(refined.pred_shared()),
        ),
        Ty::Param(_) | Ty::Rigid { .. } => ty.clone(),
    }
}

fn widen_clause_ranges_effects(effects: &EffectSet) -> EffectSet {
    let mut out = EffectSet::empty();
    for name in &effects.names {
        let index = if name.index().clause_variable().is_some() {
            RangeIndex::TOP
        } else {
            name.index().clone()
        };
        out.insert_name(match name {
            EffectName::Builtin(id, _) => EffectName::Builtin(*id, index),
            EffectName::User(id, _) => EffectName::User(*id, index),
        });
    }
    for failure in &effects.failures {
        out.insert_failure(widen_clause_ranges(failure));
    }
    out
}

/// 利用者のモジュールの宣言か。組み込みと標準の署名は、閉じた範囲の選び方が別である。
fn user_declaration(ctx: &Body<'_, '_>, binding: BindingId) -> bool {
    ctx.decls
        .resolved
        .bindings
        .get(binding)
        .and_then(|binding| ctx.decls.modules.get(binding.module))
        .is_some_and(|module| {
            matches!(
                module.kind,
                ModuleKind::Entry | ModuleKind::User | ModuleKind::Package
            )
        })
}

fn has_range_parameters(ctx: &Body<'_, '_>, binding: BindingId) -> bool {
    ctx.decls
        .out
        .range_signatures
        .get(binding)
        .is_some_and(|signature| signature.range_count() != 0)
}

/// 利用者の操作の節の署名。宣言した範囲パラメータを、節に固有の剛な範囲の変数で
/// 置き換える。節の本体はこの署名で全ての閉じた範囲の具体化について検査される。
fn user_clause_signature(
    ctx: &Body<'_, '_>,
    op: BindingId,
    clause: NodeId,
    ranges: &RangeSignature,
) -> Option<crate::types::Scheme> {
    let scheme = ctx.decls.out.decl_types.get(op)?;
    let indices = ranges
        .kinds
        .iter()
        .enumerate()
        .map(|(index, kind)| {
            u32::try_from(index)
                .ok()
                .map(|index| RangeIndex::clause_var(clause, index, *kind))
        })
        .collect::<Option<Vec<_>>>()?;
    let mut opened = scheme.clone();
    opened.params = scheme
        .params
        .iter()
        .map(|ty| ty.instantiate_indices(&indices))
        .collect::<Option<Vec<_>>>()?;
    opened.ret = scheme.ret.instantiate_indices(&indices)?;
    opened.effects = scheme.effects.instantiate_indices(&indices)?;
    Some(opened)
}

/// 節の走査を後へ回す間も、書いた位置の局所と境界を保つ。
pub(in crate::typeck) struct PendingHandle<'a> {
    expression: &'a HandleExpr,
    ty: ITy,
    body_ty: ITy,
    body_effect: IEffect,
    clause_effect: IEffect,
    /// 範囲パラメータを持つ利用者の操作の節の効果。節の剛な範囲の変数を含む原子は
    /// Top の同名の原子だけが覆うので、構造上の包含ではなく被覆で外側の効果と比べる。
    rigid_clause_effect: IEffect,
    environment: Environment,
}

impl PendingHandle<'_> {
    pub(in crate::typeck) fn body_effect(&self) -> &IEffect {
        &self.body_effect
    }
}

struct Environment {
    effect: IEffect,
    ret: Option<ITy>,
    clauses: Vec<ClauseContext>,
    rigid_clauses: Vec<crate::base::NodeId>,
    placeholder_boundary: bool,
    return_owner: crate::typeck::context::ReturnOwner,
    return_annotation: Option<crate::base::Span>,
    die_message_boundary: bool,
}
impl Environment {
    fn capture(ctx: &Body<'_, '_>) -> Self {
        Self {
            effect: ctx.effect.clone(),
            ret: ctx.ret.clone(),
            clauses: ctx.clauses.clone(),
            rigid_clauses: ctx.solver.clause_context().to_vec(),
            placeholder_boundary: ctx.placeholder_boundary,
            return_owner: ctx.return_owner,
            return_annotation: ctx.return_annotation,
            die_message_boundary: ctx.die_message_boundary,
        }
    }
    fn restore(self, ctx: &mut Body<'_, '_>) {
        ctx.effect = self.effect;
        ctx.ret = self.ret;
        ctx.clauses = self.clauses;
        ctx.solver.set_clause_context(self.rigid_clauses);
        ctx.placeholder_boundary = self.placeholder_boundary;
        ctx.return_owner = self.return_owner;
        ctx.return_annotation = self.return_annotation;
        ctx.die_message_boundary = self.die_message_boundary;
    }
}

pub(super) fn check(ctx: &mut Body<'_, '_>, e: &HandleExpr) -> ITy {
    let ty = ctx.fresh_ty();
    let body_effect = ctx.fresh_effect();
    let clause_effect = ctx.fresh_effect();
    let rigid_clause_effect = ctx.fresh_effect();
    let body_ty = ctx.block_in(&e.body, body_effect.clone(), ctx.ret.clone());
    let Some(expression) = ctx.decls.handler_syntax.get(e.id).copied() else {
        ctx.diagnostic(internal_diagnostic(
            "check",
            "handler syntax is missing",
            None,
            FaultThread::Stage,
        ));
        return ITy::Error;
    };
    ctx.pending_handlers.push_back(PendingHandle {
        expression,
        ty: ty.clone(),
        body_ty,
        body_effect,
        clause_effect,
        rigid_clause_effect,
        environment: Environment::capture(ctx),
    });
    ty
}

/// 囲む本体の制約を使い切った後、暫定の添字で節を生成する。
pub(in crate::typeck) fn finish_next(ctx: &mut Body<'_, '_>) -> bool {
    let Some(pending) = ctx.pending_handlers.pop_front() else {
        return false;
    };
    let saved = Environment::capture(ctx);
    let mut waiting = std::mem::take(&mut ctx.pending_handlers);
    pending.environment.restore(ctx);
    finish(
        ctx,
        pending.expression,
        pending.ty,
        pending.body_ty,
        pending.body_effect,
        pending.clause_effect,
        pending.rigid_clause_effect,
    );
    ctx.pending_handlers.append(&mut waiting);
    saved.restore(ctx);
    true
}

fn finish<'d>(
    ctx: &mut Body<'_, 'd>,
    e: &'d HandleExpr,
    ty: ITy,
    body_ty: ITy,
    body_effect: IEffect,
    clause_effect: IEffect,
    rigid_clause_effect: IEffect,
) {
    let inferred_body = ctx.solver.finalize_effect(&body_effect);
    let selected = ctx
        .handler_overrides
        .get(&e.id)
        .cloned()
        .unwrap_or_else(|| select(ctx, e, &inferred_body));
    // 保護本体の値を結果の位置へ流す。結果が篩を持てば義務も積む。
    // ハンドラの結果は保護本体と節の本体の合流であり、末尾の値の候補を
    // 値の位置（`coerceBlock` から `blockAs`・`B_Last` を経る位置）へ渡す。
    let mut join_sources = Vec::new();
    let body_reason = reason(e.body.span, ReasonKind::HandleBody);
    let pattern_target = ctx
        .expected_destinations
        .get(e.id)
        .cloned()
        .unwrap_or_else(|| ty.clone());
    let body_value = block_pattern_value_candidate(ctx, &e.body, &pattern_target);
    join_sources.push(JoinSource {
        ty: body_ty.clone(),
        ctx: value_context_id(ctx),
        branch_ctx: ctx.value_context.unwrap_or_else(|| value_context_id(ctx)),
        never_returns: false,
        value: body_value.clone(),
        reason: body_reason.clone(),
    });
    flow_with_reason_value(ctx, body_ty, ty.clone(), body_reason, body_value);
    let failure_op = ctx.decls.resolved.stdlib("Benitoite.Failure.raise");
    let failure = e
        .clauses
        .iter()
        .any(|c| ctx.decls.reference(c.op.id) == failure_op && failure_op.is_some());
    if failure && e.clauses.len() != 1 {
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0518)
                .primary(e.span)
                .help("nest")
                .build(),
        );
    }
    let error_ty = ctx.fresh_ty();
    ctx.solver.layer_failure_scope(&error_ty, ctx.value_context);
    let mut seen = BTreeMap::new();
    let mut clauses = vec![];
    let mut rigid_clause_types = vec![];
    let mut rigid_clause_ids = vec![];
    let mut has_rigid = false;
    for clause in &e.clauses {
        let op = ctx.decls.reference(clause.op.id);
        let valid = op.is_some_and(|op| {
            ctx.decls
                .resolved
                .bindings
                .get(op)
                .is_some_and(|b| matches!(b.kind, BindingKind::Op { .. }))
        });
        // 利用者の操作の範囲パラメータは、節に固有の剛な範囲の変数として節の本体を
        // 全ての閉じた範囲の具体化について検査する。組み込みの操作は従来どおり、
        // 保護本体の効果から選んだ閉じた範囲で節の署名を具体化する。
        let rigid = op
            .filter(|_| valid)
            .is_some_and(|op| user_declaration(ctx, op) && has_range_parameters(ctx, op));
        let signature = op.filter(|_| valid).and_then(|op| {
            if let Some(ranges) = ctx.decls.out.range_signatures.get(op)
                && ranges.range_count() != 0
            {
                if rigid {
                    let opened = user_clause_signature(ctx, op, clause.id, ranges);
                    if opened.is_none() {
                        ctx.diagnostic(internal_diagnostic(
                            "check",
                            "user operation clause signature instantiation failed",
                            None,
                            FaultThread::Stage,
                        ));
                    }
                    return opened;
                }
                let scheme = ctx.decls.out.decl_types.get(op)?;
                let closed = selected
                    .ranges
                    .get(&op)
                    .and_then(|selection| ranges.instantiate(scheme, selection, true));
                if closed.is_none() {
                    ctx.diagnostic(internal_diagnostic(
                        "check",
                        "handler signature scope instantiation failed",
                        None,
                        FaultThread::Stage,
                    ));
                }
                closed
            } else {
                ctx.signature_at_top(op)
            }
        });
        if !valid {
            let mut d = DiagBuilder::new(DiagCode::E0507)
                .primary(clause.op.span)
                .arg(
                    "name",
                    clause
                        .op
                        .path
                        .iter()
                        .map(|n| n.text.as_str())
                        .collect::<Vec<_>>()
                        .join("."),
                );
            if op
                .and_then(|op| ctx.decls.resolved.bindings.get(op))
                .and_then(|b| ctx.decls.modules.get(b.module))
                .is_some_and(|m| matches!(m.kind, ModuleKind::Prelude | ModuleKind::Stdlib))
                && op.and_then(|op| ctx.signature_at_top(op)).is_some_and(|s| {
                    s.effects.names.contains(&EffectName::Builtin(
                        BuiltinEffectId::STATE,
                        crate::types::builtin::RangeIndex::TOP,
                    ))
                })
            {
                d = d.note("state");
            }
            ctx.diagnostic(d.build());
        }
        if let Some(op) = op.filter(|_| valid) {
            if let Some(first) = seen.insert(op, clause.op.span) {
                ctx.diagnostic(
                    DiagBuilder::new(DiagCode::E0508)
                        .primary(clause.op.span)
                        .secondary(first, "first")
                        .arg(
                            "name",
                            clause
                                .op
                                .path
                                .iter()
                                .map(|n| n.text.as_str())
                                .collect::<Vec<_>>()
                                .join("."),
                        )
                        .build(),
                );
                seen.insert(op, first);
            }
            clauses.push(ClauseInfo {
                failure_type: None,
                op,
                tail_resumptive: super::tail::resumptive(&clause.body),
            });
        }
        let (params, ret) = if let Some(s) = signature {
            let args: Vec<_> = s
                .type_params
                .iter()
                .enumerate()
                .map(|(i, _)| {
                    if failure && i == 1 {
                        return IArg::Ty(error_ty.clone());
                    }
                    IArg::Ty(ITy::Rigid {
                        clause: clause.id,
                        index: u32::try_from(i).unwrap_or(u32::MAX),
                    })
                })
                .collect();
            ctx.clause_params.insert(clause.id, s.type_params.clone());
            ctx.solver
                .clause_constraints
                .insert(clause.id, s.class_constraints.clone());
            // コードの探索の検査だけ: 節が受け取る辞書の制約の位置（操作の宣言の制約）を控える。制約の無い
            // 節は控えない
            if ctx.decls.ide
                && let Some(spans) =
                    op.and_then(|op| ctx.decls.out.ide_class_constraint_spans.get(op))
                && !spans.is_empty()
                && spans.len() == s.class_constraints.len()
            {
                let spans = spans.clone();
                ctx.decls
                    .out
                    .ide_clause_constraint_spans
                    .insert(clause.id, spans);
            }
            ctx.clause_ops.insert(
                clause.id,
                (
                    clause
                        .op
                        .path
                        .iter()
                        .map(|n| n.text.as_str())
                        .collect::<Vec<_>>()
                        .join("."),
                    clause.op.span,
                ),
            );
            // 剛な節だけが範囲変数を持ち、その逃げ出しの診断に名前を使う。
            if rigid && let Some(op) = op {
                let names = range_parameter_names(ctx.decls, op);
                ctx.clause_range_params.insert(clause.id, names);
            }
            (
                s.params
                    .iter()
                    .map(|t| substitute(t, &args, &[]))
                    .collect::<Vec<_>>(),
                substitute(&s.ret, &args, &[]),
            )
        } else {
            (vec![ITy::Error; clause.params.len()], ITy::Error)
        };
        let arity_ok = params.len() == clause.params.len();
        if !arity_ok {
            // 誤りの型を含むと単一化は個数の検査も省くため、個数だけを示す関数の型で検査する
            // （設計書 02-05「Error reporting and continuing checking」）。
            let unit = super::super::generate::basic(crate::types::builtin::BuiltinTypeId::UNIT);
            ctx.unify(
                &ITy::Fn(Box::new(IFnTy {
                    contract: IContract::Known(crate::base::parameter_names::positional_names(
                        params.len(),
                    )),
                    params: vec![unit.clone(); params.len()],
                    ret: unit.clone(),
                    effect: IEffect::default(),
                })),
                &ITy::Fn(Box::new(IFnTy {
                    contract: IContract::Known(crate::base::parameter_names::positional_names(
                        clause.params.len(),
                    )),
                    params: vec![unit.clone(); clause.params.len()],
                    ret: unit,
                    effect: IEffect::default(),
                })),
                &reason(clause.op.span, ReasonKind::HandleClause),
            );
        }
        // 節の引数の事実は節の本体の中だけに置く。節を出るときに元の文脈へ戻す。
        let clause_context = ctx.value_context;
        let clause_join_context = value_context_id(ctx);
        // 節の引数の型は前の引数を de Bruijn の番号で参照する。ラムダの引数と同じく、
        // 本体の局所の項へ置き換えてから値の文脈へ積む（Lean の `HasClausesQ.cons` の
        // `sg.context Γ t ε`）。置き換えないと、節の本体の問い合わせに開いた番号が
        // 残り、`OpenContext` になる。
        let mut param_terms = Vec::with_capacity(clause.params.len());
        for (i, param) in clause.params.iter().enumerate() {
            let t = if arity_ok {
                params.get(i).cloned().unwrap_or(ITy::Error)
            } else {
                ITy::Error
            };
            let t = bind_param_terms(i, &t, &param_terms);
            if let Some(id) = ctx.decls.binding(param.id) {
                ctx.locals.insert(id, t.clone());
                // 節の引数も値の文脈へ積む（Lean の `HasClausesQ.cons` が
                // `sg.context Γ t ε` で節の引数を文脈へ入れることに当たる）。
                if ctx.value_context.is_some() {
                    ctx.push_value_context(ValueCtxEntry::Binding {
                        binding: id,
                        ty: t.clone(),
                    });
                }
                param_terms.push(Term::Var(TermVar::Local(id)));
            } else {
                // 名前の無い引数（`_`）にも操作の引数の値は渡る。型が前の引数を
                // 読むので、節の引数のスロットを値の項にして閉じる。
                let slot = TermVar::ArgSlot {
                    call: clause.id,
                    index: u32::try_from(i).unwrap_or(u32::MAX),
                };
                if ctx.value_context.is_some() {
                    ctx.push_value_context(ValueCtxEntry::Arg {
                        call: clause.id,
                        index: u32::try_from(i).unwrap_or(u32::MAX),
                        ty: t.clone(),
                    });
                }
                param_terms.push(Term::Var(slot));
            }
            ctx.record_type(param.id, t);
        }
        // 操作の結果型も節の引数を参照する。`resume` の値の義務が開いた番号を
        // 持たないよう、全ての引数の項が揃ったときに限り移す。
        let ret = if param_terms.len() == clause.params.len() {
            bind_result_terms(&ret, &param_terms)
        } else {
            ret
        };
        let clause_type_params = if failure {
            1
        } else {
            ctx.clause_params
                .get(clause.id)
                .map_or(0, |params| params.len())
        };
        ctx.clauses.push(ClauseContext {
            failure,
            op_ret: ret,
            handle_ty: ty.clone(),
            rigid_ranges: rigid,
        });
        ctx.syntactic_clauses.push((clause.id, clause_type_params));
        // 剛な範囲の変数を含む節の効果は、外側の効果と被覆で比べる別の変数へ集める。
        // 組み込みの節の効果の構造上の包含は変えない。
        let open_effect = if rigid {
            has_rigid = true;
            rigid_clause_effect.clone()
        } else {
            clause_effect.clone()
        };
        // 節の本体は節の範囲の変数の内側で検査する。効果を集める変数は節の外で
        // 作られているので、この節が束縛する範囲の変数を許す（設計書 01-06
        // 「Typing effect declarations and handlers (first release)」）。
        ctx.solver.allow_effect_clause(&open_effect, clause.id);
        ctx.solver.enter_clause(clause.id);
        let t = ctx.block_in(&clause.body, open_effect, ctx.ret.clone());
        ctx.solver.leave_clause();
        ctx.clauses.pop();
        ctx.syntactic_clauses.pop();
        if rigid {
            rigid_clause_types.push((clause.id, clause.body.span, t.clone()));
            rigid_clause_ids.push(clause.id);
        }
        // 節の本体の値も結果の位置へ流し、篩があれば義務にする。節の末尾の値も
        // 合流の出どころであり、値の候補を義務へ渡す。
        let clause_reason = reason(clause.body.span, ReasonKind::HandleClause);
        let clause_value = block_pattern_value_candidate(ctx, &clause.body, &pattern_target);
        join_sources.push(JoinSource {
            ty: t.clone(),
            ctx: clause_join_context,
            branch_ctx: ctx.value_context.unwrap_or(clause_join_context),
            never_returns: false,
            value: clause_value.clone(),
            reason: clause_reason.clone(),
        });
        flow_with_reason_value(ctx, t, ty.clone(), clause_reason, clause_value);
        ctx.value_context = clause_context;
    }
    push_join(ctx, &ty, join_sources);
    let handled = selected.handled.clone();
    ctx.checked_handlers.push(CheckedHandle {
        expression: e,
        body_effect: body_effect.clone(),
        selected,
        ty: ty.clone(),
        rigid_clauses: rigid_clause_types,
        leaked: false,
    });
    if failure {
        let rest = ctx.fresh_effect();
        ctx.solver.require_no_fail(rest.clone(), e.span);
        ctx.failure_handles.push((e.id, error_ty.clone(), e.span));
        let mut upper = rest.clone();
        upper.failures.push(error_ty);
        ctx.add(Constraint::EffSub {
            relation: crate::typeck::infer::EffectRelation::Structural,
            sub: body_effect,
            sup: upper,
            reason: reason(e.span, ReasonKind::HandleBody),
        });
        ctx.add(Constraint::EffSub {
            relation: crate::typeck::infer::EffectRelation::Structural,
            sub: rest,
            sup: ctx.effect.clone(),
            reason: reason(e.span, ReasonKind::HandleBody),
        });
    } else {
        ctx.add(Constraint::EffSub {
            relation: crate::typeck::infer::EffectRelation::Structural,
            sub: body_effect,
            sup: IEffect {
                failures: vec![],
                fixed: handled.clone(),
                var: clause_effect.var,
            },
            reason: reason(e.span, ReasonKind::HandleBody),
        });
    }
    ctx.add(Constraint::EffSub {
        relation: crate::typeck::infer::EffectRelation::Structural,
        sub: clause_effect,
        sup: ctx.effect.clone(),
        reason: reason(e.span, ReasonKind::HandleClause),
    });
    if has_rigid {
        // 節の剛な範囲の変数を含む原子を覆えるのは、同名の Top の原子だけである。
        // 外の効果の変数へ流すときは、その原子を Top に丸めて節の変数を外の型に残さない
        // （設計書 01-06「Typing effect declarations and handlers (first release)」）。
        let clauses = rigid_clause_ids;
        ctx.solver
            .widen_clause_effects(&rigid_clause_effect, clauses);
        ctx.add(Constraint::EffSub {
            relation: crate::typeck::infer::EffectRelation::Cover,
            sub: rigid_clause_effect,
            sup: ctx.effect.clone(),
            reason: reason(e.span, ReasonKind::HandleClause),
        });
    }
    ctx.handlers.insert(e.id, HandleInfo { clauses, handled });
}

fn same_name(left: &EffectName, right: &EffectName) -> bool {
    match (left, right) {
        (EffectName::Builtin(left, _), EffectName::Builtin(right, _)) => left == right,
        (EffectName::User(left, _), EffectName::User(right, _)) => left == right,
        (EffectName::Builtin(_, _), EffectName::User(_, _))
        | (EffectName::User(_, _), EffectName::Builtin(_, _)) => false,
    }
}

/// 操作 `op` が宣言した範囲パラメータの名前を、宣言の順に返す。剛な範囲変数の
/// 脱出の診断で、位置の番号ではなく宣言の名前を示すために使う。
fn range_parameter_names(decls: &super::super::decls::Decls<'_>, op: BindingId) -> Vec<String> {
    let Some(DeclSite::Node(owner)) = decls.resolved.bindings.get(op).map(|binding| binding.decl)
    else {
        return Vec::new();
    };
    let mut names = decls
        .resolved
        .bindings
        .iter()
        .filter_map(|(_, binding)| match binding.kind {
            BindingKind::RangeParam {
                owner: declared,
                index,
            } if declared == owner => Some((index, binding.name.clone())),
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
            | BindingKind::Ctor { .. }
            | BindingKind::Tester { .. }
            | BindingKind::Trait
            | BindingKind::Method { .. }
            | BindingKind::Effect
            | BindingKind::BuiltinEffect(_)
            | BindingKind::Op { .. }
            | BindingKind::Module(_)
            | BindingKind::NamespaceRoot
            | BindingKind::TypeParam { .. }
            | BindingKind::EffectVar { .. }
            | BindingKind::RangeParam { .. }
            | BindingKind::Local(_)
            | BindingKind::RefinementBinder => None,
        })
        .collect::<Vec<_>>();
    names.sort_by_key(|(index, _)| *index);
    names.into_iter().map(|(_, name)| name).collect()
}
