//! 非変数や未登録の番号は、固定の層の印を変えない。

use super::{ITy, KnownVariables};
use crate::typeck::infer::TyVar;

#[test]
fn only_registered_variables_are_marked() {
    let mut empty = KnownVariables::new(0);
    empty.mark(&ITy::Var(TyVar(0)));
    assert!(!empty.contains(0));

    let mut known = KnownVariables::new(3);
    known.mark(&ITy::Param(0));
    known.mark(&ITy::Var(TyVar(3)));
    known.mark(&ITy::Var(TyVar(u32::MAX)));
    known.mark(&ITy::Var(TyVar(2)));
    known.mark(&ITy::Var(TyVar(2)));
    assert!(!known.contains(0));
    assert!(!known.contains(1));
    assert!(known.contains(2));
    assert!(!known.contains(3));
}
