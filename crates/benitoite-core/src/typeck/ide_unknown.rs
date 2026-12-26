//! コードの探索の検査（`benitoite ide`）だけが使う、型が誤りを含むか決まらなかった式の判定。
//!
//! 出力の型 `Ty` は誤りの型を持たず、型を確定するときに、誤りの型・未確定の型変数・引数の名前の契約が
//! 決まらない関数の型を `Unit` に、未確定の型構成子の変数を `Option` に置き換える（設計書 02-05「Output」）。
//! 置き換えた型を `hover` が示さないよう、確定の前の推論の型を調べて種類を控える。判定は推論の中の型と
//! `Solver` を読むので、型検査の子のモジュールに置く。既存の三つの判定を呼ぶだけで、新しい型の辿り方は作らない。

use super::infer::{IHead, ITy};
use super::solve::{Solver, has_error};

/// 型が決まらなかった理由。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnknownKind {
    /// 型の誤りを含む
    Error,
    /// 未確定の型変数か、頭の決まらない型構成子の変数の適用を含む
    Unresolved,
    /// 引数の名前の契約が決まらないか数の合わない関数の型を含む
    InvalidContract,
}

impl UnknownKind {
    /// JSON の `unknownKind` の値。
    pub fn as_str(self) -> &'static str {
        match self {
            UnknownKind::Error => "error",
            UnknownKind::Unresolved => "unresolved",
            UnknownKind::InvalidContract => "invalidContract",
        }
    }
}

/// 推論の型 `t` が決まらなかった理由。誤りの型、未確定の型、不正な契約の順に調べ、最初に当たったものを返す。
/// 決まった型なら `None`。
pub(super) fn unknown_kind(solver: &Solver, t: &ITy) -> Option<UnknownKind> {
    if has_error(&solver.zonk(t)) {
        Some(UnknownKind::Error)
    } else if solver.unresolved_type(t) {
        Some(UnknownKind::Unresolved)
    } else if solver.invalid_contract(t) {
        Some(UnknownKind::InvalidContract)
    } else {
        None
    }
}

/// 型構成子の引数 `h` の頭が決まらなかったか。
pub(super) fn unknown_head(solver: &Solver, h: IHead) -> bool {
    solver.head(h).is_none()
}

#[cfg(test)]
mod tests {
    use super::super::infer::{IContract, IEffect, IFnTy};
    use super::*;
    use crate::types::TyCon;
    use crate::types::builtin::{BuiltinTypeId, RangeIndex};

    fn integer() -> ITy {
        ITy::Con(
            TyCon::Builtin(BuiltinTypeId::INTEGER),
            Vec::new(),
            RangeIndex::TOP,
        )
    }

    fn function(contract: IContract, params: Vec<ITy>, ret: ITy) -> ITy {
        ITy::Fn(Box::new(IFnTy {
            contract,
            params,
            ret,
            effect: IEffect::default(),
        }))
    }

    #[test]
    fn decided_types_are_not_unknown() {
        let solver = Solver::default();
        let known = function(
            IContract::Known(vec!["value".to_owned()]),
            vec![integer()],
            integer(),
        );
        assert_eq!(unknown_kind(&solver, &integer()), None);
        assert_eq!(unknown_kind(&solver, &known), None);
    }

    #[test]
    fn error_types_come_first() {
        let mut solver = Solver::default();
        let var = solver.fresh_ty();
        // 誤りの型と未確定の型変数を共に含むときは、誤りとする
        let both = ITy::Con(
            TyCon::Builtin(BuiltinTypeId::LIST),
            vec![function(
                IContract::Known(vec!["value".to_owned()]),
                vec![ITy::Error],
                var,
            )],
            RangeIndex::TOP,
        );
        assert_eq!(unknown_kind(&solver, &ITy::Error), Some(UnknownKind::Error));
        assert_eq!(unknown_kind(&solver, &both), Some(UnknownKind::Error));
    }

    #[test]
    fn unresolved_variables_and_heads_are_unresolved() {
        let mut solver = Solver::default();
        let var = solver.fresh_ty();
        let head = solver.fresh_head();
        assert_eq!(unknown_kind(&solver, &var), Some(UnknownKind::Unresolved));
        assert_eq!(
            unknown_kind(&solver, &ITy::App(head, vec![integer()])),
            Some(UnknownKind::Unresolved)
        );
        assert!(unknown_head(&solver, head));
    }

    #[test]
    fn undetermined_contracts_are_invalid() {
        let mut solver = Solver::default();
        let contract = solver.fresh_contract();
        let open = function(contract, vec![integer()], integer());
        // 引数の数と名前の数が合わない契約も、決まらない契約とする
        let short = function(
            IContract::Known(vec!["value".to_owned()]),
            vec![integer(), integer()],
            integer(),
        );
        assert_eq!(
            unknown_kind(&solver, &open),
            Some(UnknownKind::InvalidContract)
        );
        assert_eq!(
            unknown_kind(&solver, &short),
            Some(UnknownKind::InvalidContract)
        );
    }
}
