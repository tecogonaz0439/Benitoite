//! 型の確定時に消す篩と、潜在効果に残る篩（設計書 02-05「Constraint solving」）。

use super::*;
use crate::typeck::context::lift;
use crate::types::builtin::RangeIndex;
use crate::types::refine::BinderName;

fn nested(arg: Ty, failure: Ty) -> Ty {
    let callback = Ty::Fn(Box::new(FnTy {
        param_names: vec!["value".into()],
        params: vec![Ty::App(2, vec![arg.clone()])],
        ret: arg,
        effects: EffectSet {
            failures: vec![failure],
            ..EffectSet::default()
        },
    }));
    Ty::Con(TyCon::Builtin(B::LIST), vec![callback], RangeIndex::TOP)
}

#[test]
fn interval_erasure_distinguishes_visible_and_latent_failures() {
    let resolved = ResolveOutput::default();
    let plain = Ty::Con(TyCon::Builtin(B::INTEGER), vec![], RangeIndex::TOP);
    let refined = Ty::refined(plain.clone(), BinderName("n".into()), Pred::False);
    let original = nested(refined.clone(), refined.clone());
    let visible = lift(&original);
    let mut latent = visible.clone();
    // 固定した効果の失敗は erase_refinements の走査に含まれず、効果の確定時に読む。
    if let ITy::Con(_, args, _) = &mut latent
        && let Some(ITy::Fn(f)) = args.first_mut()
    {
        f.effect.failures.clear();
        f.effect.fixed.failures.push(refined.clone());
    }
    let mut solver = Solver::default();
    for interval in [false, true] {
        solver.interval_input = interval;
        // 子ごとに展開して確定した場合の結果。引数と戻り値では常に同じ篩を消す。
        for (input, failure) in [(&visible, plain.clone()), (&latent, refined.clone())] {
            let previous = if interval {
                nested(plain.clone(), failure)
            } else {
                original.clone()
            };
            assert_eq!(solver.finalize(input, &resolved), previous);
            assert_eq!(solver.finalize_valid(input, &resolved), Some(previous));
        }
    }
}
