//! 照合する値が複数の鎖にある場合の節の選択（設計書 02-05「Value terms and binding relations」）。

use super::*;
use crate::typeck::infer::ITy;

#[test]
fn repeated_calls_retain_all_matching_slots_in_order() {
    let arg = |id, index| ValueCtx {
        parent: None,
        entry: ValueCtxEntry::Arg {
            call: NodeId(id),
            index,
            ty: ITy::Error,
        },
    };
    let contexts = [arg(5, 0), arg(2, 0), arg(5, 1), arg(5, 0)];
    for count in [1, 256] {
        let slots = Positions::new(&contexts, count);
        for (id, expected) in [(5, vec![0, 3]), (2, vec![1]), (7, vec![]), (5, vec![0, 3])] {
            assert_eq!(slots.get(&contexts, NodeId(id)), expected);
        }
    }
}
