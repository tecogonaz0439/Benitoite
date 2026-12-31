//! 関数の失敗型も位置を持つ。末尾を越えた位置を次の変数の頂上と取り違えない。

use super::super::*;

#[test]
fn positions_stop_at_the_owner_boundary() {
    let mut state = LayerState::default();
    let first = Owner::Variable(0);
    let next = Owner::Variable(1);
    assert!(state.owner_atoms(first).is_empty());
    state.shapes.insert(next, ITy::Param(0));
    state.shapes.insert(
        first,
        ITy::Fn(Box::new(IFnTy {
            contract: IContract::Known(vec!["input".into()]),
            params: vec![ITy::App(IHead::Param(1), vec![ITy::Param(0)])],
            ret: ITy::Param(1),
            effect: IEffect {
                failures: vec![ITy::Param(2)],
                ..IEffect::default()
            },
        })),
    );
    state.assign_cells();
    assert_eq!(state.cells.get(first, 4), Some(4));
    assert_eq!(state.cells.get(first, 5), None);
    assert_eq!(state.cells.get(next, 0), Some(5));
    assert_eq!(state.cells.get(next, usize::MAX), None);
    assert!(state.owner_atoms(Owner::Variable(2)).is_empty());
    let left = state.owner_atoms(first);
    let right = state.owner_atoms(next);
    state.equate(left.get(4..).unwrap_or_default(), &right, false);
    let root = state.root(5);
    let members: Vec<_> = state
        .cells
        .iter()
        .filter(|(_, id)| state.root(*id) == root)
        .collect();
    assert_eq!(members, [((first, 4), 4), ((next, 0), 5)]);
}
