//! 型が決まった試行とリソースの制約を解く（設計書 02-05「Constraint solving」、01-09・01-10）。
use super::super::{
    TryKind,
    context::{Body, ReturnOwner},
    infer::{Constraint, DictSite, IClassArg, ITy, Reason, TryConstraintAction},
};
use crate::base::NodeId;
use crate::diag::{DiagBuilder, DiagCode};
use crate::types::TyCon;
use crate::types::builtin::BuiltinTypeClass;

/// この関数だけが解く、型が決まった試行とリソースの制約。
///
/// 入口で `Try`・`Resource` だけに絞るので、他の制約を捨てる腕を持たない。
/// 制約をそのまま持ち回すと、他の種類の腕で黙って義務を捨てる形が残る。
enum SpecialConstraint {
    Try {
        target: ITy,
        action: TryConstraintAction,
        result: ITy,
        node: NodeId,
        reason: Reason,
    },
    Resource {
        ty: ITy,
        reason: Reason,
    },
}

impl SpecialConstraint {
    fn target(&self) -> &ITy {
        match self {
            Self::Try { target, .. } => target,
            Self::Resource { ty, .. } => ty,
        }
    }

    fn into_constraint(self) -> Constraint {
        match self {
            Self::Try {
                target,
                action,
                result,
                node,
                reason,
            } => Constraint::Try {
                target,
                action,
                result,
                node,
                reason,
            },
            Self::Resource { ty, reason } => Constraint::Resource { ty, reason },
        }
    }
}

pub(super) fn solve(ctx: &mut Body<'_, '_>, final_pass: bool) {
    let mut pending: Vec<SpecialConstraint> = vec![];
    for c in std::mem::take(&mut ctx.constraints) {
        match c {
            Constraint::Try {
                target,
                action,
                result,
                node,
                reason,
            } => pending.push(SpecialConstraint::Try {
                target,
                action,
                result,
                node,
                reason,
            }),
            Constraint::Resource { ty, reason } => {
                pending.push(SpecialConstraint::Resource { ty, reason });
            }
            other @ (Constraint::Equal { .. }
            | Constraint::Flow { .. }
            | Constraint::Base { .. }
            | Constraint::OneOf { .. }
            | Constraint::Equality { .. }
            | Constraint::Key { .. }
            | Constraint::Class { .. }
            | Constraint::EffSub { .. }
            | Constraint::Refine(_)) => ctx.add(other),
        }
    }
    // 外側の try が内側の try の型を待つ場合も、型が決まる限り解き直す
    // （設計書 02-05「Constraint solving」の試行）。
    loop {
        let before = pending.len();
        let mut waiting = vec![];
        for c in pending {
            if matches!(ctx.solver.zonk(c.target()), ITy::Var(_)) {
                waiting.push(c);
                continue;
            }
            match c {
                SpecialConstraint::Try {
                    target,
                    action,
                    result,
                    node,
                    reason,
                } => {
                    solve_try(ctx, &target, &action, &result, node, &reason);
                }
                SpecialConstraint::Resource { ty, reason }
                    if !ctx.solver.contains_error(&ty)
                        && !matches!(ctx.solver.zonk(&ty),
                        ITy::Con(TyCon::Builtin(b), _, _) if b.def().is_some_and(|d| d.class == BuiltinTypeClass::Resource)) =>
                {
                    ctx.diagnostic(
                        DiagBuilder::new(DiagCode::E0443)
                            .arg("ty", ctx.show_type(&ty))
                            .primary(reason.span)
                            .help("resources")
                            .build(),
                    );
                    poison(ctx, &[ty], &reason);
                }
                SpecialConstraint::Resource { .. } => {}
            }
        }
        if waiting.len() == before {
            if !final_pass {
                ctx.constraints
                    .extend(waiting.into_iter().map(SpecialConstraint::into_constraint));
                break;
            }
            for c in waiting {
                match c {
                    SpecialConstraint::Try { target, reason, .. }
                    | SpecialConstraint::Resource { ty: target, reason } => {
                        ctx.require_type(target, reason);
                    }
                }
            }
            break;
        }
        pending = waiting;
    }
}
fn solve_try(
    ctx: &mut Body<'_, '_>,
    target: &ITy,
    action: &TryConstraintAction,
    result: &ITy,
    node: NodeId,
    r: &Reason,
) {
    if ctx.solver.contains_error(target)
        || matches!(action, TryConstraintAction::Return { ret } if ctx.solver.contains_error(ret))
    {
        poison(ctx, std::slice::from_ref(result), r);
        return;
    }
    let (kind, con, args) = match ctx.solver.zonk(target) {
        ITy::Con(TyCon::Adt(id), args, _)
            if Some(id) == ctx.decls.resolved.stdlib("Benitoite.Result.Result")
                && args.len() == 2 =>
        {
            (TryKind::Result, TyCon::Adt(id), args)
        }
        ITy::Con(TyCon::Adt(id), args, _)
            if Some(id) == ctx.decls.resolved.stdlib("Benitoite.Option.Option")
                && args.len() == 1 =>
        {
            (TryKind::Option, TyCon::Adt(id), args)
        }
        // 対象の種類は基の型で決まる。基に同じ処理を委ねる。
        ITy::Refined(rf) => {
            solve_try(ctx, &rf.base, action, result, node, r);
            return;
        }
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => {
            ctx.diagnostic(
                DiagBuilder::new(DiagCode::E0440)
                    .arg("ty", ctx.show_type(target))
                    .primary(r.span)
                    .help("kinds")
                    .build(),
            );
            poison(ctx, &[target.clone(), result.clone()], r);
            return;
        }
    };
    let Some(value) = args.first() else {
        return;
    };
    ctx.solver.layer_try(target.clone(), result.clone());
    ctx.unify(result, value, r);
    let TryConstraintAction::Return { ret } = action else {
        let TryConstraintAction::Die { span, .. } = action else {
            return;
        };
        if let Some(error) = args.get(1) {
            let Some(class) = ctx.decls.resolved.stdlib("Benitoite.Trait.Show") else {
                super::missing_standard(ctx, "Trait.Show");
                poison(ctx, std::slice::from_ref(result), r);
                return;
            };
            // 第一相で見えた誤り型は芯なので、実際の失敗型を別に射影する。
            // 辞書の引数型への義務が、不変位置の篩の忘却を断る。射影から
            // 対象へ層を戻さない（設計書 02-05「Determining refinement layers」、Lean の valTelInfo）。
            let show_reason =
                super::super::context::reason(*span, super::super::infer::ReasonKind::Try);
            let actual = if ctx.solver.records_layers() {
                let actual = ctx.fresh_ty();
                if !ctx.unify(&actual, error, &show_reason) {
                    return;
                }
                ctx.solver
                    .layer_state()
                    .try_error(actual.clone(), target.clone());
                actual
            } else {
                error.clone()
            };
            let method_arg =
                super::super::generate::erase_refinements(error).unwrap_or_else(|| error.clone());
            let (flow, _) =
                super::super::calls::argument_flow(ctx, actual, method_arg.clone(), show_reason);
            ctx.add(flow);
            ctx.add(Constraint::Class {
                class,
                arg: IClassArg::Ty(method_arg),
                site: DictSite::DieShow { node },
                reason: super::super::context::reason(*span, super::super::infer::ReasonKind::Try),
            });
        }
        ctx.try_kinds.insert(node, (kind, action.clone()));
        return;
    };
    let current_ret = ctx.solver.zonk(ret);
    if !matches!(&current_ret, ITy::Var(_))
        && !matches!(&current_ret, ITy::Con(c, a, _) if *c == con && a.len() == args.len())
    {
        let [target_name, return_name] = ctx.show_types([target, ret]);
        let d = DiagBuilder::new(DiagCode::E0441)
            .arg("ty", target_name)
            .arg(
                "needed",
                match kind {
                    TryKind::Result => text::RESULT,
                    TryKind::Option => text::OPTION,
                },
            )
            .arg("declared", return_name)
            .primary(r.span);
        ctx.diagnostic(return_note(ctx, node, d).help("convert").build());
        poison(ctx, &[ret.clone(), result.clone()], r);
        return;
    }
    // try は節の走査の後に解く。既知の戻り値の要素型はそのまま使い、未定なら戻り値の
    // 変数の範囲を引き継ぐ。節内のラムダが剛な型を返せるようにする（01-12 の Δ）。
    // 篩型は戻り値の形を変えないので、基の型で同じ選択をする。
    let mut current_base: &ITy = &current_ret;
    while let ITy::Refined(rf) = current_base {
        current_base = &rf.base;
    }
    let beta = match current_base {
        ITy::Var(v) => ctx.solver.fresh_ty_like(*v),
        ITy::Con(_, returned, _) => returned.first().cloned().unwrap_or(ITy::Error),
        ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error
        | ITy::Refined(_) => ITy::Error,
    };
    let layered =
        ctx.solver
            .layer_try_return(target.clone(), ret.clone(), result.clone(), node, r.clone());
    let mut wanted = vec![beta];
    if let Some(error) = args.get(1) {
        wanted.push(if layered {
            match &current_ret {
                ITy::Con(_, returned, _) => {
                    returned.get(1).cloned().unwrap_or_else(|| error.clone())
                }
                ITy::Var(_)
                | ITy::Fn(_)
                | ITy::Param(_)
                | ITy::App(..)
                | ITy::Rigid { .. }
                | ITy::Error
                | ITy::Refined(_) => error.clone(),
            }
        } else {
            error.clone()
        });
        if let ITy::Con(_, returned, _) = &current_ret
            && let Some(expected) = returned.get(1)
            && !layered
            && ctx.solver.equal(expected, error, r).is_err()
        {
            ctx.solver.clear_escape();
            let [expected_name, error_name, return_name] = ctx.show_types([expected, error, ret]);
            let d = DiagBuilder::new(DiagCode::E0442)
                .arg("expected", expected_name)
                .arg("found", error_name)
                .arg("declared", return_name)
                .primary(r.span);
            ctx.diagnostic(return_note(ctx, node, d).help("map_error").build());
            poison(ctx, &[ret.clone(), target.clone(), result.clone()], r);
            return;
        }
    }
    if ctx.unify(
        ret,
        &ITy::Con(con, wanted, crate::types::builtin::RangeIndex::TOP),
        r,
    ) {
        ctx.try_kinds.insert(node, (kind, action.clone()));
    }
}
#[cold]
#[inline(never)]
fn return_note(ctx: &Body<'_, '_>, node: NodeId, d: DiagBuilder) -> DiagBuilder {
    match ctx.try_owners.get(node) {
        Some(ReturnOwner::Lambda) => d.note("declared_lambda"),
        Some(ReturnOwner::Placeholder(span)) => d
            .secondary(*span, "placeholder_call")
            .note("declared_placeholder"),
        Some(ReturnOwner::Function) | None => d.note("declared"),
    }
}
fn poison(ctx: &mut Body<'_, '_>, tys: &[ITy], r: &Reason) {
    // 誤りの型との単一化が未確定の変数だけを誤りにする（02-05「Error reporting and continuing checking」）。
    for ty in tys {
        let unified = ctx.solver.equal(ty, &ITy::Error, r).is_ok();
        debug_assert!(unified, "error type must unify");
    }
}
mod text {
    pub(super) const RESULT: &str = "Result";
    pub(super) const OPTION: &str = "Option";
}

/// 芯の解決では忘れた誤り型の層を、書き戻しの後に同じ規則で検査する。
/// 成功型の部分型とは別の、E_TryResult の誤り型の同一性である。
pub(in crate::typeck) fn check_try_layers(
    ctx: &mut Body<'_, '_>,
    solver: &mut super::super::solve::Solver,
    record: &super::super::solve::layers::TryReturn,
) {
    let super::super::solve::layers::TryReturn {
        target,
        ret,
        result,
        node,
        reason: r,
        core_failed,
    } = record;
    let node = *node;
    let target_ty = solver.zonk(target);
    let ret_ty = solver.zonk(ret);
    // 対象は推論の core への coercion と同じく頂上だけを除く。戻り境界は
    // E_TryResult / E_TryOption の R = some (.data ...) をそのまま要求する
    // （設計書 02-05「Determining refinement layers」）。内側の失敗型の篩は残す。
    let mut target_base = &target_ty;
    while let ITy::Refined(refined) = target_base {
        target_base = &refined.base;
    }
    // 芯の解決が失敗した後は、poison や層の復元で外形が変わっても診断を残す。
    if *core_failed {
        let error = if let ITy::Con(_, args, _) = target_base {
            args.get(1).unwrap_or(target_base)
        } else {
            target_base
        };
        let expected = if let ITy::Con(_, args, _) = &ret_ty {
            args.get(1).unwrap_or(&ret_ty)
        } else {
            &ret_ty
        };
        try_error_mismatch(ctx, solver, record, expected, error);
        return;
    }
    if solver.contains_error(target) || solver.contains_error(ret) {
        return;
    }
    let ITy::Con(con, args, _) = target_base else {
        // 対象の種類は第一相でも検査する。復元した型にも同じ境界を要求する。
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0440)
                .arg("ty", ctx.show_type_with(solver, target))
                .primary(r.span)
                .help("kinds")
                .build(),
        );
        solver.poison(&[target.clone(), result.clone()]);
        return;
    };
    let returned = match &ret_ty {
        ITy::Con(c, returned, _) if c == con && returned.len() == args.len() => returned,
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error
        | ITy::Refined(_) => {
            let d = DiagBuilder::new(DiagCode::E0441)
                .arg("ty", ctx.show_type_with(solver, target))
                .arg(
                    "needed",
                    if args.len() == 2 {
                        text::RESULT
                    } else {
                        text::OPTION
                    },
                )
                .arg("declared", ctx.show_type_with(solver, ret))
                .primary(r.span);
            ctx.diagnostic(return_note(ctx, node, d).help("convert").build());
            solver.poison(&[ret.clone(), result.clone()]);
            return;
        }
    };
    let (Some(error), Some(expected)) = (args.get(1), returned.get(1)) else {
        // Option には失敗型が無い。戻り境界の外形は上で検査済みである。
        return;
    };
    if solver.unresolved_type(error) || solver.unresolved_type(expected) {
        return;
    }
    if solver.finalize(expected, ctx.decls.resolved) != solver.finalize(error, ctx.decls.resolved) {
        try_error_mismatch(ctx, solver, record, expected, error);
    }
}

#[cold]
#[inline(never)]
fn try_error_mismatch(
    ctx: &mut Body<'_, '_>,
    solver: &mut super::super::solve::Solver,
    record: &super::super::solve::layers::TryReturn,
    expected: &ITy,
    error: &ITy,
) {
    let d = DiagBuilder::new(DiagCode::E0442)
        .arg("expected", ctx.show_type_with(solver, expected))
        .arg("found", ctx.show_type_with(solver, error))
        .arg("declared", ctx.show_type_with(solver, &record.ret))
        .primary(record.reason.span);
    ctx.diagnostic(return_note(ctx, record.node, d).help("map_error").build());
    solver.poison(&[
        record.ret.clone(),
        record.target.clone(),
        record.result.clone(),
    ]);
}
