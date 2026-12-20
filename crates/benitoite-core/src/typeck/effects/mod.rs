//! エフェクトとハンドラ、遅延・リソース・試行の検査（設計書 02-05）。
mod declarations;
pub(super) use declarations::{duplicate_use, effect_name};
mod handle;
pub(super) use handle::finish_next as finish_next_handler;
pub(in crate::typeck) use handle::widen_clause_ranges;
pub(super) use handle::{CheckedHandle, PendingHandle, Selection, recheck as recheck_handlers};
mod special;
pub(in crate::typeck) use special::check_try_layers;
mod tail;
#[cfg(test)]
mod tests;

use super::{
    context::{Body, fixed, reason},
    decls::{Decls, Scope},
    generate,
    infer::{Constraint, ITy, Reason, ReasonKind, TryConstraintAction},
};
use crate::base::Span;
use crate::diag::internal::{FaultThread, internal_diagnostic};
use crate::diag::{DiagBuilder, DiagCode, Diagnostic};
use crate::syntax::ast::*;
use crate::types::builtin::{BuiltinEffectId, BuiltinTypeId as B};
use crate::types::{EffectName, EffectSet, TyCon};

pub(super) fn check_uses(d: &mut Decls<'_>, uses: &UsesList, scope: &Scope) {
    declarations::check_uses(d, uses, scope);
}
pub(super) fn check_entries(d: &mut Decls<'_>) {
    declarations::check_entries(d);
}
// 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
pub(super) fn expr(ctx: &mut Body<'_, '_>, e: &Expr) -> ITy {
    match e {
        Expr::Lazy(e) => lazy_expr(ctx, e),
        Expr::With(e) => with(ctx, e),
        Expr::Try(e) => try_expr(ctx, e),
        Expr::Handle(e) => handle::check(ctx, e),
        Expr::Resume(e) => resume_expr(ctx, e),
        Expr::Block(_)
        | Expr::Lit(_)
        | Expr::Interp(_)
        | Expr::Name(_)
        | Expr::Unit(_)
        | Expr::Paren(_)
        | Expr::List(_)
        | Expr::Call(_)
        | Expr::Record(_)
        | Expr::Binary(_)
        | Expr::Unary(_)
        | Expr::Pipe(_)
        | Expr::If(_)
        | Expr::Match(_)
        | Expr::Lambda(_)
        | Expr::Return(_)
        | Expr::Error(_) => {
            debug_assert!(false, "unexpected expression in effect hook");
            ITy::Error
        }
    }
}

// 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn lazy_expr(ctx: &mut Body<'_, '_>, e: &LazyExpr) -> ITy {
    let effect = ctx.fresh_effect();
    let ty = ctx.block_in(&e.body, effect.clone(), None);
    ctx.add(Constraint::EffSub {
        relation: crate::typeck::infer::EffectRelation::Structural,
        sub: effect,
        sup: fixed(EffectSet::empty()),
        reason: reason(e.span, ReasonKind::LazyBody),
    });
    ITy::Con(
        TyCon::Builtin(B::LAZY),
        vec![ty],
        crate::types::builtin::RangeIndex::TOP,
    )
}

// 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn try_expr(ctx: &mut Body<'_, '_>, e: &TryExpr) -> ITy {
    let target = ctx.expr(&e.value);
    let action = match &e.action {
        TryAction::ImplicitReturn | TryAction::Return { .. } => {
            let Some(ret) = ctx.ret.clone() else {
                debug_assert!(false, "try outside a function boundary");
                return ITy::Error;
            };
            TryConstraintAction::Return { ret }
        }
        TryAction::Die { span, message } => {
            if let Some(message) = message {
                let effect = ctx.fresh_effect();
                let clauses = std::mem::take(&mut ctx.clauses);
                let boundary = std::mem::replace(&mut ctx.die_message_boundary, true);
                let ty = ctx.expr_in(message, effect.clone(), None);
                ctx.clauses = clauses;
                ctx.die_message_boundary = boundary;
                generate::flow_with_reason(
                    ctx,
                    ty,
                    ITy::Con(
                        TyCon::Builtin(B::STRING),
                        vec![],
                        crate::types::builtin::RangeIndex::TOP,
                    ),
                    reason(message.span(), ReasonKind::DieMessage),
                );
                let mut r = reason(message.span(), ReasonKind::DieMessage);
                r.related = Some(Span {
                    start: span.end,
                    end: e.span.end,
                    ..*span
                });
                ctx.add(Constraint::EffSub {
                    relation: crate::typeck::infer::EffectRelation::Structural,
                    sub: effect,
                    sup: fixed(EffectSet::empty()),
                    reason: r,
                });
            }
            let Some(exit) = ctx.decls.resolved.stdlib("Benitoite.IO.Process.exit") else {
                missing_standard(ctx, "Process.exit");
                return ITy::Error;
            };
            let Some(effect) =
                crate::types::builtin::find_builtin_effect(&["IO", "Process"], "Exit")
            else {
                missing_standard(ctx, "Process.Exit");
                return ITy::Error;
            };
            ctx.add(Constraint::EffSub {
                relation: crate::typeck::infer::EffectRelation::Cover,
                sub: fixed(EffectSet {
                    failures: vec![],
                    names: vec![EffectName::Builtin(
                        effect,
                        crate::types::builtin::RangeIndex::TOP,
                    )],
                    vars: vec![],
                }),
                sup: ctx.effect.clone(),
                reason: reason(*span, ReasonKind::CallEffect),
            });
            TryConstraintAction::Die { exit, span: *span }
        }
    };
    // 対象の型が生成の時点で決まっている（引数、注釈のある束縛、生成の時点で
    // 解決した位置引数の呼び出しなど）なら、try の結果の型を対象の成功型
    // （篩を含む）にする。Lean の `E_TryResult` の `t` である。決まっていない形
    // （パイプ・後で解く名前付きの呼び出しなど）だけ、新しい変数にして
    // `Constraint::Try` の解く段で決める。
    let result = ctx.fresh_ty();
    ctx.remember_try_pattern(&result, &target);
    ctx.try_owners.insert(e.id, ctx.return_owner);
    ctx.add(Constraint::Try {
        target,
        action,
        result: result.clone(),
        node: e.id,
        reason: reason(e.span, ReasonKind::Try),
    });
    result
}

// 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn resume_expr(ctx: &mut Body<'_, '_>, e: &ResumeExpr) -> ITy {
    let argument_effect = ctx.fresh_effect();
    let value = ctx.expr_in(&e.value, argument_effect.clone(), ctx.ret.clone());
    ctx.add(Constraint::EffSub {
        relation: crate::typeck::infer::EffectRelation::Cover,
        sub: argument_effect,
        sup: ctx.effect.clone(),
        reason: reason(e.value.span(), ReasonKind::Resume),
    });
    let Some(clause) = ctx.clauses.last() else {
        let mut d = DiagBuilder::new(DiagCode::E0509).primary(e.span);
        if ctx.die_message_boundary {
            d = d.help("die_message");
        } else if ctx.placeholder_boundary {
            d = d.help("placeholder");
        }
        ctx.diagnostics.push(d.build());
        return ITy::Error;
    };
    if clause.failure {
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0516)
                .primary(e.span)
                .help("result")
                .build(),
        );
        return ITy::Error;
    }
    // 継続の入力は操作の結果型の位置へ流す。行き先が篩を持つ場合は、
    // 型の検査に加えて義務も積む（利用者のモジュールだけ）。
    let ty = clause.handle_ty.clone();
    let op_ret = clause.op_ret.clone();
    let candidate = crate::typeck::refine_value::value_candidate_for(ctx, &e.value, Some(&op_ret));
    generate::flow_with_reason_value(
        ctx,
        value,
        op_ret,
        reason(e.value.span(), ReasonKind::Resume),
        candidate,
    );
    ty
}

fn with(ctx: &mut Body<'_, '_>, e: &WithExpr) -> ITy {
    for bind in &e.binds {
        let ty = if let Expr::Call(call) = &bind.value
            && let Expr::Name(name) = call.callee.as_ref()
            && ctx
                .decls
                .reference(name.id)
                .is_some_and(|id| Some(id) == ctx.decls.resolved.stdlib("Benitoite.TaskGroup.open"))
            && !call.args.iter().any(|a| a.placeholder().is_some())
        {
            direct_open(ctx, call, name)
        } else {
            ctx.expr(&bind.value)
        };
        ctx.add(Constraint::Resource {
            ty: ty.clone(),
            reason: reason(bind.value.span(), ReasonKind::WithResource),
        });
        if let Some(id) = ctx.decls.binding(bind.id) {
            ctx.locals.insert(id, ty.clone());
        }
        ctx.record_type(bind.id, ty);
    }
    ctx.add(Constraint::EffSub {
        relation: crate::typeck::infer::EffectRelation::Structural,
        sub: fixed(EffectSet {
            failures: vec![],
            names: vec![EffectName::Builtin(
                BuiltinEffectId::STATE,
                crate::types::builtin::RangeIndex::TOP,
            )],
            vars: vec![],
        }),
        sup: ctx.effect.clone(),
        reason: reason(e.span, ReasonKind::WithState),
    });
    ctx.block(&e.body)
}

fn direct_open(ctx: &mut Body<'_, '_>, call: &CallExpr, name: &NameExpr) -> ITy {
    // E3 が直接の呼び出しだけを E4 に許す。引数の中の参照には印を渡さない
    // （設計書 02-05「Position checks」）。
    let callee = generate::name(ctx, name, true);
    ctx.record_type(name.id, callee.clone());
    let ret = super::calls::generate(ctx, call, None, None, Some(callee));
    ctx.record_type(call.id, ret.clone());
    ret
}

pub(super) fn name(ctx: &mut Body<'_, '_>, name: &NameExpr, direct_with: bool) {
    if !direct_with
        && ctx
            .decls
            .reference(name.id)
            .is_some_and(|id| Some(id) == ctx.decls.resolved.stdlib("Benitoite.TaskGroup.open"))
    {
        ctx.diagnostic(
            DiagBuilder::new(DiagCode::E0505)
                .primary(name.span)
                .help("with")
                .build(),
        );
    }
}
pub(super) fn solve_special(ctx: &mut Body<'_, '_>) {
    special::solve(ctx, true);
}
pub(super) fn solve_ready(ctx: &mut Body<'_, '_>) {
    special::solve(ctx, false);
}
pub(super) fn check_body(ctx: &mut Body<'_, '_>) {
    declarations::check_body(ctx);
}
pub(super) fn effect_failure(
    _: &mut Body<'_, '_>,
    _: &Reason,
    effect: &str,
    origin: Span,
) -> Diagnostic {
    DiagBuilder::new(DiagCode::E0503)
        .arg("effect", effect)
        .primary(origin)
        .help("lambda")
        .build()
}

fn missing_standard(ctx: &mut Body<'_, '_>, name: &str) {
    ctx.diagnostic(internal_diagnostic(
        "check",
        &format!("missing standard {name} for die"),
        None,
        FaultThread::Stage,
    ));
}
