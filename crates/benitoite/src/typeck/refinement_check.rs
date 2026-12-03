//! 明示的な篩の検査の型引数を、推論の完了後に照合する
//! （設計書 02-05「Constraint solving」「Output」）。

use super::context::{Body, IArg, reason};
use super::infer::{ITy, ReasonKind};
use crate::diag::{DiagBuilder, DiagCode};
use crate::types::Ty;

pub(super) fn check(ctx: &mut Body<'_, '_>) {
    if ctx
        .diagnostics
        .iter()
        .chain(ctx.decls.diagnostics.iter())
        .any(crate::diag::Diagnostic::is_error)
    {
        return;
    }
    let Some(binding) = ctx.decls.resolved.stdlib("Benitoite.Refinement.check") else {
        return;
    };
    for (node, (args, _)) in ctx.type_args.iter() {
        if ctx.decls.resolved.refs.get(node).copied() != Some(binding) {
            continue;
        }
        let [IArg::Ty(input), IArg::Ty(target)] = args.as_slice() else {
            ctx.diagnostics
                .push(crate::runtime::report::internal_diagnostic(
                    "check",
                    "refinement check has invalid type arguments",
                    None,
                    crate::runtime::report::FaultThread::Stage,
                ));
            continue;
        };
        let Some(span) = ctx.expr_spans.get(&node).copied() else {
            ctx.diagnostics
                .push(crate::runtime::report::internal_diagnostic(
                    "check",
                    "refinement check has no expression span",
                    None,
                    crate::runtime::report::FaultThread::Stage,
                ));
            continue;
        };
        if ctx.solver.unresolved_type(target) {
            ctx.diagnostics.push(
                DiagBuilder::new(DiagCode::E0407)
                    .primary(span)
                    .help("annotate")
                    .build(),
            );
            continue;
        }
        let input = ctx.solver.finalize(input, ctx.decls.resolved).norm();
        let target = ctx.solver.finalize(target, ctx.decls.resolved).norm();
        if !admits(&input, &target) {
            ctx.diagnostics.push(
                DiagBuilder::new(DiagCode::E0401)
                    .primary(span)
                    .arg("expected", ctx.show_type(&super::context::lift(&target)))
                    .arg("found", ctx.show_type(&super::context::lift(&input)))
                    .build(),
            );
        }
    }
}

fn admits(input: &Ty, target: &Ty) -> bool {
    // Lean の PublicNames.checkAdmits: U.norm = (refined T p).norm。
    // 正規化は外側の層を内側から連言にするので、T の連言が U の先頭に残る必要がある。
    if input == target {
        // p = Pred.truth では篩の層が消え、U = T になる。
        return true;
    }
    let Ty::Refined(target) = target else {
        return false;
    };
    match input {
        Ty::Refined(input) => {
            let mut before = Vec::new();
            let mut after = Vec::new();
            crate::types::refine::extend_conjuncts(&mut before, input.pred());
            crate::types::refine::extend_conjuncts(&mut after, target.pred());
            input.base() == target.base() && after.starts_with(&before)
        }
        input @ (Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. }) => {
            input == target.base()
        }
    }
}

// 未指定の要素型は目標の基から決める。U が未決の間は入力から U を作らない。
// 型の大きな局所は再帰する呼び出し生成の枠へ置かない（AGENTS.md「再帰の深さ」）。
#[inline(never)]
pub(super) fn infer_inputs(ctx: &mut Body<'_, '_>, solver: &mut super::solve::Solver) {
    let Some(binding) = ctx.decls.resolved.stdlib("Benitoite.Refinement.check") else {
        return;
    };
    let pairs = ctx
        .type_args
        .iter()
        .filter_map(|(node, (args, _))| {
            if ctx.decls.resolved.refs.get(node).copied() != Some(binding) {
                return None;
            }
            let [IArg::Ty(input), IArg::Ty(target)] = args.as_slice() else {
                return None;
            };
            let span = *ctx.expr_spans.get(&node)?;
            Some((input.clone(), target.clone(), span))
        })
        .collect::<Vec<_>>();
    for (input, target, span) in pairs {
        let target = solver.source_signature(&target);
        let base = match target {
            ITy::Var(_) | ITy::Error => continue,
            ITy::Refined(refined) => refined.base,
            target @ (ITy::Con(..)
            | ITy::Fn(_)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }) => target,
        };
        // Lean: RefinementCheck.signature / instantiated。T は値の出どころの層でなく
        // U の基から選び、引数は通常の部分型の義務でその T へ渡す。
        let r = reason(span, ReasonKind::CallArg { index: 0 });
        match solver.equal(&base, &input, &r) {
            Ok(()) => solver.layer_state().known.push((input, base)),
            Err(code) => solver.pair_failure(ctx, code, &base, &input, &r),
        }
    }
}
