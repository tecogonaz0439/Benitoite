//! 型構成子の適用の展開（設計書 02-05「Representation of types and effects」）。

use super::{IHead, ITy, Solver, TyHead};
use crate::types::builtin::RangeIndex;

impl Solver {
    // 型引数が空でも頭の変数には解があり得る。
    pub(super) fn zonked_app(&self, head: IHead, args: Vec<ITy>) -> ITy {
        match self.head(head) {
            Some(TyHead::Con(c)) => ITy::Con(c, args, RangeIndex::TOP),
            Some(TyHead::Param(i)) => ITy::App(IHead::Param(i), args),
            None => ITy::App(head, args),
        }
    }
}
