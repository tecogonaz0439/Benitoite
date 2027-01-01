//! 消去前の計画と呼び出しごとの環境で篩を検査する（設計書 01-12「Closed predicate evaluation and capture」）。

use benitoite_core::builtin_catalog::table::tags;
use benitoite_core::types::check_plan::{CheckNode, EnvSource, RefineCheckPlan};
use benitoite_vm::runtime::Stop;
use benitoite_vm::runtime::heap::{CheckedLen, FieldsKind, Value};
use benitoite_vm::runtime::refine_check::{accepts, environment};
use benitoite_vm::vm::builtin_iface::{BuiltinDecl, builtin};

mod text {
    pub(super) const PLAN: &str = "refinement check requires an outer-only IR check plan";
    pub(super) const ENVIRONMENT: &str = "refinement check environment source is invalid";
}

builtin! {
    /// Lean の RefinementCheck.run・errorValue・ok に従い、元の値か期待型の表示を返す。
    name = "Refinement.check",
    pure fn check(ctx, value: Value<'e>) -> Value<'e> {
        let plan = ctx.refine_plan().ok_or_else(|| Stop::Internal(text::PLAN.into()))?;
        validate_plan(plan, ctx.hidden_values().len())?;
        let env = environment(&ctx, plan, ctx.hidden_values())?;
        let accepted = accepts(&ctx, value, plan, &env)?;
        check_result(&mut ctx, value, &plan.expected, accepted,
            |ctx, expected| ctx.alloc_str(expected, "Refinement.check"),
            |ctx, tag, value| ctx.alloc_fields(FieldsKind::Ctor, tag, &[value]))
    }
}

/// IR の計画と隠れた引数の契約は、値の表現に依存しないため共有する
/// （設計書 02-08「Reference interpreter」）。
pub fn validate_plan(plan: &RefineCheckPlan, count: usize) -> Result<(), Stop> {
    let root = usize::try_from(plan.root.0)
        .ok()
        .and_then(|i| plan.nodes.get(i));
    if !plan.outer_only || !matches!(root, Some(CheckNode::Refined { .. })) {
        return Err(Stop::Internal(text::PLAN.into()));
    }
    if count != plan.env.len() {
        return Err(Stop::Internal(text::ENVIRONMENT.into()));
    }
    for (i, slot) in plan.env.iter().enumerate() {
        if usize::from(match slot.source {
            EnvSource::Hidden(i) => i,
            EnvSource::ExternalArgument(_) => return Err(Stop::Internal(text::ENVIRONMENT.into())),
        }) != i
        {
            return Err(Stop::Internal(text::ENVIRONMENT.into()));
        }
    }
    Ok(())
}

/// 構成子の順序と長さの検査を共有し、確保だけを各実行器の値で行う。
/// 参照側の値を VM のヒープへ写さない（設計書 02-08「Reference interpreter」）。
/// `cx` は二つの閉包が順に可変で借りる文脈（値を作る確保の関数が `&mut` を取るため、閉包どうしで分けて渡す）。
pub fn check_result<C: ?Sized, V>(
    cx: &mut C,
    value: V,
    expected: &str,
    accepted: bool,
    string: impl FnOnce(&mut C, &str) -> Result<V, Stop>,
    mut ctor: impl FnMut(&mut C, u32, V) -> Result<V, Stop>,
) -> Result<V, Stop> {
    if accepted {
        ctor(cx, tags::RESULT_OK, value)
    } else {
        CheckedLen::bytes(super::count(expected.len())?, "Refinement.check")?;
        CheckedLen::elements(1, "Refinement.check")?;
        let text = string(cx, expected)?;
        let error = ctor(cx, tags::RECORD, text)?;
        ctor(cx, tags::RESULT_ERROR, error)
    }
}

pub const DECLS: &[BuiltinDecl] = &[check::DECL];

#[cfg(test)]
mod tests {
    // 試験の失敗は panic で表す（AGENTS.md「実装の規約」）。
    #![allow(clippy::unwrap_used, clippy::panic)]
    use super::*;
    use benitoite_core::types::check_plan::{CheckId, CheckNode, EnvSlot, Layer, RefineCheckPlan};
    use benitoite_core::types::refine::{Pred, Sort, Term, TermVar};
    use benitoite_vm::runtime::heap::{Heap, HeapConfig};
    use benitoite_vm::vm::builtin_iface::{CallCtx, Reply};

    fn plan(pred: Pred) -> RefineCheckPlan {
        RefineCheckPlan {
            expected: "refinement(x: Integer) where 0 < x".into(),
            root: CheckId(1),
            nodes: vec![
                CheckNode::Scalar(Sort::Integer),
                CheckNode::Refined {
                    inner: CheckId(0),
                    layer: Layer {
                        pred,
                        self_var: TermVar::Bound(0),
                        sort: Some(Sort::Integer),
                    },
                },
            ],
            decls: vec![],
            env: vec![],
            outer_only: true,
        }
    }

    #[test]
    fn result_matches_delta_and_unevaluable_is_error() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let rows = [
                // Lean: RefinementCheck.run_ok・ok。
                (Pred::True, tags::RESULT_OK),
                // Lean: RefinementCheck.run_rejected・errorValue。
                (Pred::False, tags::RESULT_ERROR),
                // Lean: RefinementCheck.run_refined_rejected（evalClosed = none）。
                (
                    Pred::Eq(Term::Var(TermVar::Bound(3)), Term::Integer(0)),
                    tags::RESULT_ERROR,
                ),
            ];
            for (pred, tag) in rows {
                let plan = plan(pred);
                let mut call =
                    CallCtx::new(ctx, None, None, None).with_refinement(Some(&plan), &[]);
                let Reply::Done(result) = (check::DECL.raw)(&mut call, &[Value::Int(443)]).unwrap()
                else {
                    panic!("pure check did not return a value");
                };
                assert_eq!(ctx.fields_header(result), Some((FieldsKind::Ctor, tag)));
                let payload = ctx.field(result, 0).unwrap();
                if tag == tags::RESULT_OK {
                    assert_eq!(payload.as_int(), Some(443));
                } else {
                    assert_eq!(
                        ctx.fields_header(payload),
                        Some((FieldsKind::Ctor, tags::RECORD))
                    );
                    assert_eq!(ctx.fields_len(payload), Some(1));
                    assert_eq!(
                        ctx.str(ctx.field(payload, 0).unwrap()),
                        Some(plan.expected.as_str())
                    );
                }
            }
        });
    }

    #[test]
    fn inconsistent_plan_or_environment_stops() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            // Lean: RefinementCheck.delta は正しい署名・型付きの値を前提とする。
            let good = plan(Pred::True);
            let mut all_layers = plan(Pred::True);
            all_layers.outer_only = false;
            let mut bare = plan(Pred::True);
            bare.root = CheckId(0);
            let mut missing_node = plan(Pred::True);
            missing_node.root = CheckId(99);
            let mut missing_env = plan(Pred::True);
            missing_env.env.push(EnvSlot {
                var: TermVar::Bound(2),
                source: EnvSource::Hidden(0),
                shape: CheckId(0),
            });
            let mut wrong_source = plan(Pred::True);
            wrong_source.env.push(EnvSlot {
                var: TermVar::Bound(2),
                source: EnvSource::ExternalArgument(0),
                shape: CheckId(0),
            });
            for plan in [
                None,
                Some(&all_layers),
                Some(&bare),
                Some(&missing_node),
                Some(&missing_env),
                Some(&wrong_source),
            ] {
                let mut call = CallCtx::new(ctx, None, None, None).with_refinement(plan, &[]);
                assert!(matches!(
                    (check::DECL.raw)(&mut call, &[Value::Int(1)]),
                    Err(Stop::Internal(_))
                ));
            }
            // Lean: RefinementCheck.accepts_refined の値の項は基のsortを持つ。
            let observed = plan(Pred::Eq(Term::Var(TermVar::Bound(0)), Term::Integer(1)));
            let mut call =
                CallCtx::new(ctx, None, None, None).with_refinement(Some(&observed), &[]);
            assert!(matches!(
                (check::DECL.raw)(&mut call, &[Value::Bool(true)]),
                Err(Stop::Internal(_))
            ));
            let mut call = CallCtx::new(ctx, None, None, None).with_refinement(Some(&good), &[]);
            assert!(matches!(
                (check::DECL.raw)(&mut call, &[Value::Int(1)]),
                Ok(Reply::Done(_))
            ));
        });
    }
}
