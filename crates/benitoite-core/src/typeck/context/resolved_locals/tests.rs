//! 確定型と推論用の型の局所の列の照合（設計書 02-05「Post-body checks」）。

use super::super::{collect_ty_locals, lift};
use super::*;
use crate::types::builtin::{BuiltinTypeId, RangeIndex};
use crate::types::refine::{BinderName, Pred, Term, TermVar};
use crate::types::{EffectSet, FnTy, TyCon};

#[test]
fn locals_match_lifted_types_including_order_and_duplicates() {
    let local = |id| Term::Var(TermVar::Local(BindingId(id)));
    let pair = |a, b| {
        Ty::refined(
            Ty::Param(0),
            BinderName("v".into()),
            Pred::Le(local(a), local(b)),
        )
    };
    let callback = Ty::Fn(Box::new(FnTy {
        param_names: vec!["a".into(), "b".into()],
        params: vec![pair(1, 2), Ty::App(0, vec![pair(3, 4), pair(5, 6)])],
        ret: pair(7, 8),
        effects: EffectSet {
            failures: vec![pair(9, 10)],
            ..EffectSet::default()
        },
    }));
    let nested = Ty::refined(
        Ty::Con(
            TyCon::Builtin(BuiltinTypeId::LIST),
            vec![callback],
            RangeIndex::TOP,
        ),
        BinderName("items".into()),
        Pred::Eq(local(11), local(3)),
    );
    let mut previous = vec![BindingId(9)];
    let mut actual = previous.clone();
    for ty in [nested, pair(10, 12)] {
        collect_ty_locals(&lift(&ty), &mut previous);
        collect(&ty, &mut actual);
        assert_eq!(actual, previous);
    }
}
