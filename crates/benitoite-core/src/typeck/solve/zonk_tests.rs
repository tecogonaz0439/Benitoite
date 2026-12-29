//! 篩の基の展開と型の上限（設計書 02-05「Representation of types and effects」、02-03「Nesting depth」）。

use super::*;
use crate::base::{BytePos, FileId};
use crate::typeck::limits::{MAX_TYPE_DEPTH, MAX_TYPE_NODES};
use crate::types::builtin::RangeIndex;
use crate::types::refine::{BinderName, SharedPred};

fn refined(base: ITy) -> ITy {
    ITy::Refined(Box::new(IRefinedTy {
        base,
        binder: BinderName("amount".into()),
        pred: SharedPred::new(Pred::False),
    }))
}

fn linked(solver: &mut Solver, ty: ITy) -> ITy {
    let var = solver.fresh_ty();
    if let ITy::Var(v) = var
        && let Some(node) = solver.node_mut(v)
    {
        node.binding = Some(ty);
    }
    var
}

#[test]
fn expansion_preserves_index_binder_and_recovery() {
    let mut solver = Solver::default();
    let base = ITy::Con(TyCon::Builtin(B::INTEGER), vec![], RangeIndex::var(3));
    let closed = refined(base.clone());
    let root = linked(&mut solver, closed.clone());
    let indirect = linked(&mut solver, base);
    let open = solver.fresh_ty();
    let diagnosed = solver.fresh_ty();
    solver.diagnose_result(
        &diagnosed,
        Span {
            file: FileId(0),
            start: BytePos(0),
            end: BytePos(1),
        },
    );
    let function = |ty| {
        ITy::Fn(Box::new(IFnTy {
            contract: IContract::Known(vec!["arg".into()]),
            params: vec![ITy::App(IHead::Param(0), vec![ty])],
            ret: refined(diagnosed.clone()),
            effect: IEffect {
                failures: vec![root.clone()],
                ..IEffect::default()
            },
        }))
    };
    let mut expected = function(closed.clone());
    if let ITy::Fn(f) = &mut expected {
        f.ret = refined(ITy::Error);
    }
    // 各行の右側は、基を一つの型引数として展開したときの結果。
    for (input, previous) in [
        (closed.clone(), closed.clone()),
        (root.clone(), closed.clone()),
        (refined(indirect), closed),
        (refined(open.clone()), refined(open)),
        (function(root.clone()), expected),
        (refined(diagnosed), refined(ITy::Error)),
    ] {
        let actual = solver.zonk_checked(&input).map_err(|_| ());
        assert_eq!(actual.as_ref(), Ok(&previous));
        // 型の等号は束縛名を無視する。入れ子の束縛名も表示で照合する。
        assert_eq!(format!("{actual:?}"), format!("Ok({previous:?})"));
    }
}

#[test]
fn nullary_children_keep_the_index_and_resolve_the_head() {
    let mut solver = Solver::default();
    let head = solver.fresh_head();
    let con = TyCon::Builtin(B::INTEGER);
    assert!(solver.bind_head(head, TyHead::Con(con)).is_ok());
    let indexed = ITy::Con(con, vec![], RangeIndex::var(5));
    let pair = |arg| ITy::App(IHead::Param(1), vec![indexed.clone(), arg]);
    assert_eq!(
        solver.zonk(&pair(ITy::App(head, vec![]))),
        pair(ITy::Con(con, vec![], RangeIndex::TOP))
    );
}

#[test]
fn reachability_distinguishes_visible_failures_from_counted_links() {
    let mut solver = Solver::default();
    let visible = refined(ITy::Param(0));
    let hidden = linked(&mut solver, visible.clone());
    let function = |failures| {
        ITy::Fn(Box::new(IFnTy {
            contract: IContract::Known(vec![]),
            params: vec![],
            ret: ITy::Param(0),
            effect: IEffect {
                failures,
                ..IEffect::default()
            },
        }))
    };
    assert!(solver.has_refinement_reachable(&hidden));
    assert!(solver.has_refinement_reachable(&function(vec![visible])));
    assert!(!solver.has_refinement_reachable(&function(vec![hidden])));
    let failures = vec![ITy::Param(0); MAX_TYPE_NODES];
    assert!(solver.has_refinement_reachable(&function(failures)));

    // 子から同じ型に戻ると、深さの上限までに篩が無いと確定できない。
    let cycle = solver.fresh_ty();
    if let ITy::Var(v) = cycle
        && let Some(node) = solver.node_mut(v)
    {
        node.binding = Some(ITy::App(IHead::Param(0), vec![cycle.clone()]));
    }
    assert!(solver.has_refinement_reachable(&cycle));
}

#[test]
fn expansion_counts_the_base_and_latent_failures_at_both_limits() {
    let solver = Solver::default();
    for size in [MAX_TYPE_DEPTH - 1, MAX_TYPE_DEPTH, MAX_TYPE_DEPTH + 1] {
        let ty = (1..size).fold(ITy::Param(0), |ty, _| refined(ty));
        let result = solver.zonk_checked(&ty);
        if size > MAX_TYPE_DEPTH {
            assert!(matches!(result, Err(TypeLimit::Depth)));
        } else {
            assert!(result.is_ok());
        }
    }
    for size in [MAX_TYPE_NODES - 1, MAX_TYPE_NODES, MAX_TYPE_NODES + 1] {
        let ty = ITy::Fn(Box::new(IFnTy {
            contract: IContract::Known(vec![]),
            params: vec![],
            ret: refined(ITy::Error),
            effect: IEffect {
                failures: vec![ITy::Param(0); size - 3],
                ..IEffect::default()
            },
        }));
        let result = solver.zonk_checked(&ty);
        if size > MAX_TYPE_NODES {
            assert!(matches!(result, Err(TypeLimit::Nodes)));
        } else {
            assert!(result.is_ok());
        }
    }
}
