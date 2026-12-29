//! 枝をまたがない文脈の順序と、除外に使う位置（設計書 02-05「Post-body checks」）。

use super::*;
use crate::types::refine::Pred;

#[test]
fn preserves_table_positions_and_stops_at_missing_parents() {
    let fact = |parent, pred| ValueCtx {
        parent,
        entry: ValueCtxEntry::Fact {
            pred,
            append: false,
        },
    };
    let root = fact(None, Pred::True);
    let other = fact(Some(ValueCtxId(7)), Pred::True);
    let leaf = fact(Some(ValueCtxId(0)), Pred::False);
    let contexts = [root.clone(), other.clone(), leaf.clone()];
    assert_eq!(
        iter(&contexts, ValueCtxId(2)).collect::<Vec<_>>(),
        [(2, &leaf.entry), (0, &root.entry)]
    );
    assert_eq!(
        iter(&contexts, ValueCtxId(1)).collect::<Vec<_>>(),
        [(1, &other.entry)]
    );
    assert_eq!(iter(&contexts, ValueCtxId(u32::MAX)).next(), None);
}
