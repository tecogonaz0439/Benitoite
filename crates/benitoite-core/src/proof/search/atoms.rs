//! 枝の原子の矛盾と、登録済みの論理補題の葉の生成（設計書 01-12「Core calculus
//! formalization with refinements」「Refinement coefficients and primitive-operation accounting」）。
//!
//! 探索は原子を事実へ移すたびに、既にある反対の符号の原子と対になるかを調べ、
//! 対になれば `closeAtom` で枝を閉じる。閉じないときは、枝に現れた線形式の鍵と
//! 原子から、登録済みの論理補題の葉を作る。閉じた葉は `closed_true` で確かめ、
//! ほかの葉は `builtin::schema::candidates` が返す候補から選ぶ。原子の同一は `proof::term` の
//! 構造の一致（`pred_eq`）で決める。
//!
//! 補題の葉は、探索の証明書の `Builtin` の節になる。葉の述語は検査器が同じ鍵の
//! 表で正規化し直すので、葉の述語の線形の鍵は、葉を足した時点で探索の鍵の表へ
//! 足す。葉を足せなかった候補の鍵は表から戻す。葉の引数の比較・複製、事実の
//! 読取り、候補の生成、正規化、鍵の追加は、すべてその仕事の直前に計上する。
//! 上限が尽きたときは、その操作を行わずに `ProofStop::StepsExhausted` を返す。
//!
//! 候補の一覧と葉の受入の関係は、検査器の `PreparedLeaf.checkRaw` と同じである。
//! ここで足す葉は検査器が受理するものだけに限る（探索は受理を決めない）。

use std::collections::HashSet;

use super::super::builtin::field;
use super::super::builtin::schema;
use super::super::certificate::{
    BuiltinLemma, CertificateTree, PreparedLeaf, RefIx, RefutationNode,
};
use super::super::closed::{closed_true, constructors_equal, data_see_in, term_is_closed};
use super::super::keys::{KeyTable, pred_linear_keys};
use super::super::nnf::{NnfArena, NnfNode, linearize, normalize};
use super::super::regex::{
    RegexCompareForm, RegexStateTree, canonical_patterns, effective_positive, is_regex_atom,
    meter_regex_state, meter_regex_witness_copy, pred_mentions_regex, regex_match_atom_signed,
    regex_match_atom_signed_form, regex_pattern_atom_signed, regex_pattern_atom_signed_form,
};
use super::super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::super::term::{clone_pred, clone_term, pred_eq, pred_hash, term_eq, term_hash};
use super::branch::Branch;
use crate::types::refine::{
    Comparison, ConName, ErasedTy, FieldRef, FloatClass, FloatWidth, LogicBuiltin, Measure, Pred,
    ResultData, Sort, SortSlot, SymbolRef, Term, list_at_sig, list_slice_sig, logic_sig,
};

/// 探索の段。候補の生成もこの段で数える。
const PHASE: Phase = Phase::Search;

/// 探索の証明書の節を組み立てるときの、枝を閉じた節の上に重ねる遷移。
///
/// `Consume` は `consume` の一遷移、`Builtin` は補題の葉を足す一遷移である。
/// 探索は節を後置で作るので、枝が閉じたときに新しい順に重ねる。
pub(super) enum Wrapper {
    /// 待ちの先頭を読む遷移。
    Consume,
    /// 登録済みの論理補題の葉を足す遷移。
    Builtin(Box<PreparedLeaf>),
}

/// 探索が足す登録済みの論理補題。表の契機に現れる 11 種類だけを持つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum LemmaKind {
    Closed,
    MeasureNonnegative,
    BooleanApart,
    CompareComplement,
    CharactersSubset,
    ConstructorApart,
    ScalarOrder,
    CharacterCodeRange,
    CharacterCompare,
    FloatCompareClass,
    ListValueLength,
    DataEqRefl,
    DataEqChain,
    DataEqClosed,
    DataEqFieldCongr {
        reference: FieldRef,
        constructors: Vec<ConName>,
    },
    DataEqConstructedField {
        reference: FieldRef,
        constructors: Vec<ConName>,
    },
    DivMod,
    ListSliceLength,
    ListAtSlice {
        sort: Sort,
        constructors: Vec<ConName>,
        result_data: Option<(std::sync::Arc<str>, Vec<ErasedTy>)>,
    },
    ListSliceWhole,
    FieldAtom {
        sort: Sort,
        constructors: Vec<ConName>,
    },
    RegexUnsat {
        pos: Vec<String>,
        neg: Vec<String>,
        witness: Vec<crate::proof::regex::RegexStateTree>,
    },
    RegexLength {
        pattern: String,
    },
    RegexChars {
        pattern: String,
        lo: char,
        hi: char,
    },
    CharactersBytes {
        lo: char,
        hi: char,
    },
    RegexPatternOfMatch,
}

impl LemmaKind {
    /// 補題の種類を `BuiltinLemma` へ写す。
    ///
    /// `FieldAtom`・`Measured` は表の契機に無いので、この型は持たない。
    fn into_lemma(self) -> BuiltinLemma {
        match self {
            Self::Closed => BuiltinLemma::Closed,
            Self::MeasureNonnegative => BuiltinLemma::MeasureNonnegative,
            Self::BooleanApart => BuiltinLemma::BooleanApart,
            Self::CompareComplement => BuiltinLemma::CompareComplement,
            Self::CharactersSubset => BuiltinLemma::CharactersSubset,
            Self::ConstructorApart => BuiltinLemma::ConstructorApart,
            Self::ScalarOrder => BuiltinLemma::ScalarOrder,
            Self::CharacterCodeRange => BuiltinLemma::CharacterCodeRange,
            Self::CharacterCompare => BuiltinLemma::CharacterCompare,
            Self::FloatCompareClass => BuiltinLemma::FloatCompareClass,
            Self::ListValueLength => BuiltinLemma::ListValueLength,
            Self::DataEqRefl => BuiltinLemma::DataEqRefl,
            Self::DataEqChain => BuiltinLemma::DataEqChain,
            Self::DataEqClosed => BuiltinLemma::DataEqClosed,
            Self::DataEqFieldCongr {
                reference,
                constructors,
            } => BuiltinLemma::DataEqFieldCongr {
                reference,
                constructors,
            },
            Self::DataEqConstructedField {
                reference,
                constructors,
            } => BuiltinLemma::DataEqConstructedField {
                reference,
                constructors,
            },
            Self::DivMod => BuiltinLemma::DivMod,
            Self::ListSliceLength => BuiltinLemma::ListSliceLength,
            Self::ListAtSlice {
                sort,
                constructors,
                result_data,
            } => BuiltinLemma::ListAtSlice {
                sort,
                constructors,
                result_data,
            },
            Self::ListSliceWhole => BuiltinLemma::ListSliceWhole,
            Self::FieldAtom { sort, constructors } => {
                BuiltinLemma::FieldAtom { sort, constructors }
            }
            Self::RegexUnsat { pos, neg, witness } => {
                BuiltinLemma::RegexUnsat { pos, neg, witness }
            }
            Self::RegexLength { pattern } => BuiltinLemma::RegexLength { pattern },
            Self::RegexChars { pattern, lo, hi } => BuiltinLemma::RegexChars { pattern, lo, hi },
            Self::CharactersBytes { lo, hi } => BuiltinLemma::CharactersBytes { lo, hi },
            Self::RegexPatternOfMatch => BuiltinLemma::RegexPatternOfMatch,
        }
    }

    /// 補題の種類の番号。葉の同一性の比較に使う（導出の等号を数えないため）。
    fn tag(&self) -> u8 {
        match self {
            Self::Closed => 0,
            Self::MeasureNonnegative => 1,
            Self::BooleanApart => 2,
            Self::CompareComplement => 3,
            Self::CharactersSubset => 4,
            Self::ConstructorApart => 5,
            Self::ScalarOrder => 6,
            Self::CharacterCodeRange => 7,
            Self::CharacterCompare => 8,
            Self::FloatCompareClass => 9,
            Self::ListValueLength => 14,
            Self::DataEqRefl => 15,
            Self::DataEqChain => 16,
            Self::DataEqClosed => 17,
            Self::DataEqFieldCongr { .. } => 18,
            Self::DataEqConstructedField { .. } => 19,
            Self::DivMod => 20,
            Self::ListSliceLength => 21,
            Self::ListAtSlice { .. } => 22,
            Self::ListSliceWhole => 23,
            Self::FieldAtom { .. } => 12,
            Self::RegexUnsat { .. } => 24,
            Self::RegexLength { .. } => 25,
            Self::RegexChars { .. } => 26,
            Self::CharactersBytes { .. } => 27,
            Self::RegexPatternOfMatch => 28,
        }
    }
}

/// `BuiltinLemma` の種類の番号。`LemmaKind::tag` と同じ並びにする。
pub(super) fn lemma_tag(lemma: &BuiltinLemma) -> u8 {
    match lemma {
        BuiltinLemma::Closed => 0,
        BuiltinLemma::LengthNonnegative => 10,
        BuiltinLemma::MeasureNonnegative => 1,
        BuiltinLemma::BooleanApart => 2,
        BuiltinLemma::CompareComplement => 3,
        BuiltinLemma::CharactersSubset => 4,
        BuiltinLemma::ConstructorApart => 5,
        BuiltinLemma::SameObservation => 11,
        BuiltinLemma::ScalarOrder => 6,
        BuiltinLemma::CharacterCodeRange => 7,
        BuiltinLemma::CharacterCompare => 8,
        BuiltinLemma::FloatCompareClass => 9,
        BuiltinLemma::FieldAtom { .. } => 12,
        BuiltinLemma::Measured => 13,
        BuiltinLemma::ListValueLength => 14,
        BuiltinLemma::DataEqRefl => 15,
        BuiltinLemma::DataEqChain => 16,
        BuiltinLemma::DataEqClosed => 17,
        BuiltinLemma::DataEqFieldCongr { .. } => 18,
        BuiltinLemma::DataEqConstructedField { .. } => 19,
        BuiltinLemma::DivMod => 20,
        BuiltinLemma::ListSliceLength => 21,
        BuiltinLemma::ListAtSlice { .. } => 22,
        BuiltinLemma::ListSliceWhole => 23,
        BuiltinLemma::RegexUnsat { .. } => 24,
        BuiltinLemma::RegexLength { .. } => 25,
        BuiltinLemma::RegexChars { .. } => 26,
        BuiltinLemma::CharactersBytes { .. } => 27,
        BuiltinLemma::RegexPatternOfMatch => 28,
    }
}

/// 探索の鍵の表。葉を足すたびに葉の述語の線形の鍵を末尾へ足し、表を作り直す。
///
/// 検査器は証明書の `Builtin` の葉の述語の線形の鍵を、木を左から辿った順に
/// 足す。探索も葉を足した順（証明書の前置の順）に足すので、鍵の番号が一致する。
/// 表を作り直すときは、鍵の列を数える複製で写す（`KeyTable` は鍵の列を所有する）。
pub(super) struct SearchKeys {
    /// 鍵の列。位置は `KeyTable` の位置と同じ。
    terms: Vec<Term>,
    /// 鍵の列から作った表。
    table: KeyTable,
    /// 改善した鍵の追加（重複を省いて表へ足す）を使うか。使わない照会は
    /// 基準の形（列へ足して表を作り直す）を保つ。
    optimized: bool,
}

impl SearchKeys {
    /// 鍵の列から表を作る。
    #[cfg(test)]
    pub(super) fn from_terms<S: ActionSink>(
        terms: Vec<Term>,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Self, ProofStop> {
        Self::from_terms_mode(terms, meter, true)
    }

    /// 改善した鍵の追加を使うか指定して、鍵の列から表を作る。
    pub(super) fn from_terms_mode<S: ActionSink>(
        terms: Vec<Term>,
        meter: &mut StepMeter<'_, S>,
        optimized: bool,
    ) -> Result<Self, ProofStop> {
        let table = build_table(&terms, meter)?;
        Ok(Self {
            terms,
            table,
            optimized,
        })
    }

    /// 改善した鍵の追加を使うか。
    pub(super) fn optimized(&self) -> bool {
        self.optimized
    }

    /// 鍵の表。
    pub(super) fn table(&self) -> &KeyTable {
        &self.table
    }

    /// 鍵の列の長さ。葉を足す前の印に使う。
    pub(super) fn mark(&self) -> usize {
        self.terms.len()
    }

    /// 鍵を一つ末尾へ足す。追加の仕事を計上し、表にも同じ鍵を足す（表の作り直しはしない）。
    /// 既に表にある項は足さない。重複を末尾へ足し続けると表が膨らみ、線形式の
    /// 係数の列と算術の仕事がその分増えるためである。探索の鍵の番号は組み立ての
    /// 段で最終の鍵の表へ項で引き直すので、重複を省いても証明書は変わらない。
    fn push_key<S: ActionSink>(
        &mut self,
        key: Term,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<(), ProofStop> {
        if !self.optimized {
            meter.work(PHASE, Operation::Element)?;
            self.terms.push(key);
            return Ok(());
        }
        if self.table.lookup(&key, PHASE, meter)?.is_some() {
            return Ok(());
        }
        meter.work(PHASE, Operation::Element)?;
        let cloned = clone_term(&key, PHASE, meter)?;
        self.terms.push(key);
        self.table.push_key(cloned, PHASE, meter)
    }

    /// 足した鍵を一つずつ戻す。表からも同じ順に取り除く。改善を使わない照会は
    /// 基準の形に戻し、戻した後に表を作り直す。
    pub(super) fn rollback_to<S: ActionSink>(
        &mut self,
        mark: usize,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<(), ProofStop> {
        if mark > self.terms.len() {
            return Err(ProofStop::Malformed);
        }
        while self.terms.len() > mark {
            // 取り除く操作を、取り除きの直前に数える。上限が尽きたらその要素を
            // 残す（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
            meter.work(PHASE, Operation::Element)?;
            self.terms.pop();
            if self.optimized {
                self.table.pop_last(PHASE, meter)?;
            }
        }
        if !self.optimized {
            self.rebuild(meter)?;
        }
        Ok(())
    }

    /// 今の鍵の列から表を作り直す。
    fn rebuild<S: ActionSink>(&mut self, meter: &mut StepMeter<'_, S>) -> Result<(), ProofStop> {
        self.table = build_table(&self.terms, meter)?;
        Ok(())
    }
}

/// 鍵の列を数える複製で写してから、表を作る。
fn build_table<S: ActionSink>(
    terms: &[Term],
    meter: &mut StepMeter<'_, S>,
) -> Result<KeyTable, ProofStop> {
    let mut copied = Vec::new();
    for term in terms {
        let term = clone_term(term, PHASE, meter)?;
        meter.work(PHASE, Operation::Element)?;
        copied.push(term);
    }
    KeyTable::from_keys(copied, PHASE, meter)
}

/// 枝の事実から作る、補題の葉の契機。
///
/// 契機は事実の位置か鍵の位置だけを持ち、項と述語は葉を足すときに読み直す。
/// 位置を一つずつ数えて進めるので、中身の無い位置を飛ばして詰めない。
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum Trigger {
    /// 線形式の鍵に空リストの長さがある。
    EmptyListLength { key: u32 },
    /// 線形式の鍵に、要素を並べた空でないリストの値の長さがある。
    ListValueLength { key: u32 },
    /// 線形式の鍵に `Measure(m, t)` がある。
    MeasureNonnegative { key: u32 },
    /// 線形式の鍵に `Measure(CharacterCode, t)` がある。
    CharacterCodeRange { key: u32 },
    /// Character の `compare` の原子がある。
    CharacterCompare { fact: u32 },
    /// Boolean の `compare eq` の原子がある。
    BooleanApart { fact: u32 },
    /// `compare` の否定の原子がある。
    CompareComplement { fact: u32 },
    /// 同じ sort の `compare` の原子が二つ以上ある（つながる順の対）。
    ScalarOrder { first: u32, second: u32 },
    /// 一つの正の `compare eq` の原子がある（対称の規則）。
    ScalarEqSymm { fact: u32 },
    /// Float の `floatClass` の原子と、同じ値の `compare` の原子がある。
    FloatCompareClass {
        /// 分類の原子の位置。
        class: u32,
        /// 比較の原子の位置。分類だけの契機では空。
        compare: Option<u32>,
    },
    /// 同じ項の `charactersIn` の原子が二つある（前件が正、後件が否定の対）。
    CharactersSubset { first: u32, second: u32 },
    /// 同じ項の `constructorIs` の原子が二つある（順の対）。
    ConstructorApart { first: u32, second: u32 },
    /// 閉じた述語の原子がある。`negated` は葉の述語を `Not(atom)` にするか。
    Closed { fact: u32, negated: bool },
    /// 同じ項どうしの `dataEq` の原子がある（反射の規則。符号は問わない）。
    DataEqRefl { fact: u32 },
    /// 同じ類の二つの項を、正の `dataEq` の事実の列でつなぐ（鎖の規則）。
    DataEqChain {
        left: Term,
        right: Term,
        references: Vec<u32>,
    },
    /// 両辺が閉じ深い見方が等しい `dataEq` の原子がある（閉じた場合の規則。符号は問わない）。
    DataEqClosed { fact: u32 },
    /// 同じ類の受け手の対と欄の参照がある（欄の合同の規則）。
    DataEqFieldCongr {
        left: Term,
        right: Term,
        reference: FieldRef,
    },
    /// 正の `dataEq` の原子と、構成子の値と欄の射影の項の対がある（構成子の値の射影の規則）。
    DataEqConstructed {
        fact: u32,
        reference: FieldRef,
        value: Term,
        slot: Term,
    },
    /// 鍵の表に、0 でない定数の除数による整数の商または余りの適用がある。
    DivMod { key: u32 },
    /// リストの全体または部分を取り出す適用がある。
    ListSliceLength { arguments: Vec<Term> },
    /// 部分リストの要素を取り出す適用がある。
    ListAtSlice {
        sort: Sort,
        result_data: Option<(std::sync::Arc<str>, Vec<ErasedTy>)>,
        arguments: Vec<Term>,
    },
    /// 全体の部分リストの適用がある、または全体の部分リストの観測の等号が目標にある。
    ListSliceWhole { arguments: Vec<Term> },
    /// 閉じたリストの値と全体からの部分の適用の観測の等号がある。
    ListObsEqClosed { arguments: Vec<Term> },
    /// 正の `regexMatch` の原子がある。
    RegexMatch { fact: u32 },
    /// 正の `charactersIn` の原子がある。
    CharactersBytes { fact: u32 },
    /// 正の `regexMatch` の原子と、同じ項の負の `charactersIn` の原子がある。
    RegexChars { match_fact: u32, chars_fact: u32 },
    /// 正の `regexMatch` の原子（リテラルのパターン）と同じ対象の byte 数の鍵がある。
    RegexCharsForBytes { match_fact: u32 },
    /// 同じ対象の項について正負の `regexMatch` の原子の組がある。
    RegexUnsat {
        positive: Vec<u32>,
        negative: Vec<u32>,
    },
    /// 正の文字列の等号と正規表現の原子がある。
    RegexFieldTransfer {
        equality: u32,
        regex: u32,
        position: TransferPosition,
    },
    /// Boolean の等号の原子から真偽の網羅を導く。
    BooleanExhaust { fact: u32 },
    /// 正の一致の原子と負の正しさの原子がある。
    RegexPatternOfMatch { match_fact: u32, pattern_fact: u32 },
}

/// 文字列の等号が関わる正規表現の原子の位置。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum TransferPosition {
    /// 一致の対象の位置。
    Subject,
    /// パターンの位置。
    Pattern,
}

/// 枝の事実の `position` 番目が、それより前の反対の符号の原子と対になるなら
/// `closeAtom` で枝を閉じる。
///
/// 足した事実の位置だけを読み、その位置と既にある反対の符号の原子だけを比べる。
/// 既に読んだ事実どうしの対は、その事実を足したときに調べてあるので、ここでは
/// 読み直さない。位置を一つずつ数えて進める。
pub(super) fn close_atom_at<'id, S: ActionSink>(
    branch: &Branch<'id>,
    arena: &NnfArena,
    position: u32,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'id, S>,
    hashes: &mut Vec<Option<(u64, bool)>>,
    optimized: bool,
) -> Result<Option<RefIx>, ProofStop> {
    if !optimized {
        // 改善を使わない照会は、基準どおり前の原子を一つずつ数えて比べる。
        meter.work(PHASE, Operation::Node)?;
        let fact = branch.fact(position).ok_or(ProofStop::Malformed)?;
        let Some(NnfNode::Literal { atom, negative }) = arena.get(fact) else {
            return Ok(None);
        };
        let mut other_position: u32 = 0;
        while other_position < position {
            let other_fact = branch.fact(other_position).ok_or(ProofStop::Malformed)?;
            meter.work(PHASE, Operation::Node)?;
            if let Some(NnfNode::Literal {
                atom: other_atom,
                negative: other_negative,
            }) = arena.get(other_fact)
                && *other_negative != *negative
                && pred_eq(atom, other_atom, PHASE, meter)?
            {
                let (positive, negative) = if *negative {
                    (other_position, position)
                } else {
                    (position, other_position)
                };
                return Ok(Some(super::push_refutation(
                    tree,
                    RefutationNode::CloseAtom { positive, negative },
                    meter,
                )?));
            }
            other_position = other_position.checked_add(1).ok_or(ProofStop::Malformed)?;
        }
        return Ok(None);
    }
    // 事実ごとの原子の hash を一度だけ作って覚えておく。対になる原子だけが
    // 同じ hash を持つので、構造の一致の確認はその候補だけに行う。hash の
    // 計算と候補の読み取りは、その仕事の直前に数える。枝を戻すときは呼び手が
    // `hashes` を事実の数へ切り詰める。
    while hashes.len() <= usize::try_from(position).map_err(|_| ProofStop::Malformed)? {
        let index = u32::try_from(hashes.len()).map_err(|_| ProofStop::Malformed)?;
        meter.work(PHASE, Operation::Node)?;
        let fact = branch.fact(index).ok_or(ProofStop::Malformed)?;
        let entry = match arena.get(fact) {
            Some(NnfNode::Literal { atom, negative }) => {
                Some((pred_hash(atom, PHASE, meter)?, *negative))
            }
            _ => None,
        };
        hashes.push(entry);
    }
    let Some((current_hash, negative)) = hashes
        .get(usize::try_from(position).map_err(|_| ProofStop::Malformed)?)
        .copied()
        .flatten()
    else {
        return Ok(None);
    };
    let fact = branch.fact(position).ok_or(ProofStop::Malformed)?;
    let Some(NnfNode::Literal { atom, .. }) = arena.get(fact) else {
        return Err(ProofStop::Malformed);
    };
    let mut other_position: u32 = 0;
    while other_position < position {
        meter.work(PHASE, Operation::Node)?;
        let Some(Some((other_hash, other_negative))) =
            hashes.get(usize::try_from(other_position).map_err(|_| ProofStop::Malformed)?)
        else {
            other_position = other_position.checked_add(1).ok_or(ProofStop::Malformed)?;
            continue;
        };
        if *other_hash == current_hash && *other_negative != negative {
            let other_fact = branch.fact(other_position).ok_or(ProofStop::Malformed)?;
            if let Some(NnfNode::Literal {
                atom: other_atom, ..
            }) = arena.get(other_fact)
                && pred_eq(atom, other_atom, PHASE, meter)?
            {
                let (positive, negative) = if negative {
                    (other_position, position)
                } else {
                    (position, other_position)
                };
                return Ok(Some(super::push_refutation(
                    tree,
                    RefutationNode::CloseAtom { positive, negative },
                    meter,
                )?));
            }
        }
        other_position = other_position.checked_add(1).ok_or(ProofStop::Malformed)?;
    }
    Ok(None)
}

/// 枝の事実から、まだ足していない補題の葉を一つ足す。
///
/// 契機を事実の順に集め、候補を一つずつ試す。候補の正規化が通れば、その節を
/// 待ちの先頭へ足し、葉を返す。通らなければ鍵の表と配列を戻して次の候補へ進む。
/// どの候補も足せなければ `Ok(None)` を返し、呼ぶ側が開いた枝として止める。
#[cfg(test)]
pub(super) fn apply_leaf<'id, S: ActionSink>(
    branch: &mut Branch<'id>,
    arena: &mut NnfArena,
    keys: &mut SearchKeys,
    applied: &[Wrapper],
    meter: &mut StepMeter<'id, S>,
) -> Result<Option<PreparedLeaf>, ProofStop> {
    let triggers = collect_triggers_dispatch(branch, arena, keys, applied, meter)?;
    let mut applied_index: HashSet<(u8, u64)> = HashSet::new();
    for wrapper in applied {
        meter.work(PHASE, Operation::Node)?;
        if let Wrapper::Builtin(leaf) = wrapper {
            applied_index.insert((
                lemma_tag(&leaf.lemma),
                pred_hash(&leaf.predicate, PHASE, meter)?,
            ));
        }
    }
    for trigger in &triggers {
        if let Some(leaf) =
            apply_leaf_trigger(branch, arena, keys, applied, meter, &applied_index, trigger)?
        {
            return Ok(Some(leaf));
        }
    }
    Ok(None)
}

/// 枝の事実から葉の契機だけを集める。
pub(super) fn collect_leaf_triggers<'id, S: ActionSink>(
    branch: &Branch<'id>,
    arena: &NnfArena,
    keys: &SearchKeys,
    applied: &[Wrapper],
    meter: &mut StepMeter<'id, S>,
) -> Result<Vec<Trigger>, ProofStop> {
    collect_triggers_dispatch(branch, arena, keys, applied, meter)
}

/// 一つの契機から葉を一つ足す（`apply_leaf` の一回分）。
pub(super) fn apply_leaf_trigger<'id, S: ActionSink>(
    branch: &mut Branch<'id>,
    arena: &mut NnfArena,
    keys: &mut SearchKeys,
    applied: &[Wrapper],
    meter: &mut StepMeter<'id, S>,
    applied_index: &HashSet<(u8, u64)>,
    trigger: &Trigger,
) -> Result<Option<PreparedLeaf>, ProofStop> {
    let mut apply = Apply {
        branch,
        arena,
        keys,
        applied,
        applied_index,
        meter,
    };
    apply.trigger(trigger)
}

/// 葉を一つ足すための、探索の状態への借用。
struct Apply<'a, 'id, S: ActionSink> {
    branch: &'a mut Branch<'id>,
    arena: &'a mut NnfArena,
    keys: &'a mut SearchKeys,
    applied: &'a [Wrapper],
    /// `applied` の補題の種類の番号と述語の hash の索引。
    applied_index: &'a HashSet<(u8, u64)>,
    meter: &'a mut StepMeter<'id, S>,
}

impl<'id, S: ActionSink> Apply<'_, 'id, S> {
    /// 一つの契機から葉を一つ足す。
    fn trigger(&mut self, trigger: &Trigger) -> Result<Option<PreparedLeaf>, ProofStop> {
        match trigger {
            Trigger::EmptyListLength { key } => {
                let term = self.trigger_key(*key)?.ok_or(ProofStop::Malformed)?;
                self.meter.work(PHASE, Operation::Element)?;
                let zero = Term::Integer(0);
                self.meter.work(PHASE, Operation::Element)?;
                let equality = Pred::Eq(term, zero);
                if !closed_true(&equality, PHASE, self.meter)? {
                    return Err(ProofStop::Malformed);
                }
                self.try_candidate(LemmaKind::Closed, &[], equality)
            }
            Trigger::ListValueLength { key } => {
                // 候補は契機の鍵そのもの `List.length(listValue slots)` の等号一つだけである。
                // 要素の値を読まずに位置の数を長さにするので、束縛の変数や観測の無い
                // 位置を含むリストの値でも足せる（設計書 01-12「Closed predicate evaluation
                // and capture」の登録表の `listValueLength` の行）。
                let Some(arguments) = self.measure_arguments(*key)? else {
                    return Ok(None);
                };
                let candidates = schema::candidates(
                    &BuiltinLemma::ListValueLength,
                    &arguments,
                    PHASE,
                    self.meter,
                )?;
                for candidate in candidates {
                    if let Some(leaf) =
                        self.try_candidate(LemmaKind::ListValueLength, &arguments, candidate)?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::MeasureNonnegative { key } => {
                let Some(arguments) = self.measure_arguments(*key)? else {
                    return Ok(None);
                };
                // 契機の measure の鍵を含む候補だけを選ぶ。他の measure の候補は
                // 引数の項が鍵の表に無いので正規化できない（足すと鍵が増えて
                // 正規化できてしまうため、鍵の一致で選ぶ）。
                let Some(target) = self.trigger_key(*key)? else {
                    return Ok(None);
                };
                let candidates = schema::candidates(
                    &BuiltinLemma::MeasureNonnegative,
                    &arguments,
                    PHASE,
                    self.meter,
                )?;
                for candidate in candidates {
                    if candidate_has_key(&candidate, &target, self.meter)?
                        && let Some(leaf) = self.try_candidate(
                            LemmaKind::MeasureNonnegative,
                            &arguments,
                            candidate,
                        )?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::CharacterCodeRange { key } => {
                let Some(arguments) = self.measure_arguments(*key)? else {
                    return Ok(None);
                };
                let Some(target) = self.trigger_key(*key)? else {
                    return Ok(None);
                };
                let candidates = schema::candidates(
                    &BuiltinLemma::CharacterCodeRange,
                    &arguments,
                    PHASE,
                    self.meter,
                )?;
                for candidate in candidates {
                    if candidate_has_key(&candidate, &target, self.meter)?
                        && let Some(leaf) = self.try_candidate(
                            LemmaKind::CharacterCodeRange,
                            &arguments,
                            candidate,
                        )?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::CharacterCompare { fact } => {
                let Some((atom, arguments)) =
                    self.compare_arguments(*fact, Some(&Sort::Character))?
                else {
                    return Ok(None);
                };
                let candidates = schema::candidates(
                    &BuiltinLemma::CharacterCompare,
                    &arguments,
                    PHASE,
                    self.meter,
                )?;
                for candidate in candidates {
                    if contains_atom(&candidate, &atom, self.meter)?
                        && let Some(leaf) =
                            self.try_candidate(LemmaKind::CharacterCompare, &arguments, candidate)?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::BooleanApart { fact } => {
                let Some((atom, arguments)) = self.boolean_arguments(*fact)? else {
                    return Ok(None);
                };
                let candidates =
                    schema::candidates(&BuiltinLemma::BooleanApart, &arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if contains_atom(&candidate, &atom, self.meter)?
                        && let Some(leaf) =
                            self.try_candidate(LemmaKind::BooleanApart, &arguments, candidate)?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::CompareComplement { fact } => {
                let Some((atom, arguments)) = self.compare_arguments(*fact, None)? else {
                    return Ok(None);
                };
                let candidates = schema::candidates(
                    &BuiltinLemma::CompareComplement,
                    &arguments,
                    PHASE,
                    self.meter,
                )?;
                for candidate in candidates {
                    if contains_atom(&candidate, &atom, self.meter)?
                        && let Some(leaf) =
                            self.try_candidate(LemmaKind::CompareComplement, &arguments, candidate)?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::ScalarOrder { first, second } => {
                let Some((first_atom, second_atom, arguments)) =
                    self.scalar_arguments(*first, *second)?
                else {
                    return Ok(None);
                };
                let candidates =
                    schema::candidates(&BuiltinLemma::ScalarOrder, &arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if self.useful_b09_conclusion(&candidate)?
                        && contains_atom(&candidate, &first_atom, self.meter)?
                        && contains_atom(&candidate, &second_atom, self.meter)?
                        && let Some(leaf) =
                            self.try_candidate(LemmaKind::ScalarOrder, &arguments, candidate)?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::ScalarEqSymm { fact } => {
                let Some((atom, swapped, arguments)) = self.scalar_eq_arguments(*fact)? else {
                    return Ok(None);
                };
                // 対称の候補だけを選ぶ。引数 `[a, b, b]` の候補のうち、`a == b` と
                // `b == a` の両方を含むのは `eqSymm` だけである（`eqTrans` の結論は
                // `a == b` になる）。
                let candidates =
                    schema::candidates(&BuiltinLemma::ScalarOrder, &arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if self.useful_b09_conclusion(&candidate)?
                        && contains_atom(&candidate, &atom, self.meter)?
                        && contains_atom(&candidate, &swapped, self.meter)?
                        && let Some(leaf) =
                            self.try_candidate(LemmaKind::ScalarOrder, &arguments, candidate)?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::FloatCompareClass { class, compare } => self.float_candidate(*class, *compare),
            Trigger::CharactersSubset { first, second } => {
                let Some((first_atom, second_atom, arguments)) =
                    self.characters_arguments(*first, *second)?
                else {
                    return Ok(None);
                };
                let candidates = schema::candidates(
                    &BuiltinLemma::CharactersSubset,
                    &arguments,
                    PHASE,
                    self.meter,
                )?;
                for candidate in candidates {
                    if contains_atom(&candidate, &first_atom, self.meter)?
                        && contains_atom(&candidate, &second_atom, self.meter)?
                        && let Some(leaf) =
                            self.try_candidate(LemmaKind::CharactersSubset, &arguments, candidate)?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::ConstructorApart { first, second } => {
                let Some((first_atom, second_atom, arguments)) =
                    self.constructor_arguments(*first, *second)?
                else {
                    return Ok(None);
                };
                let candidates = schema::candidates(
                    &BuiltinLemma::ConstructorApart,
                    &arguments,
                    PHASE,
                    self.meter,
                )?;
                for candidate in candidates {
                    if contains_atom(&candidate, &first_atom, self.meter)?
                        && contains_atom(&candidate, &second_atom, self.meter)?
                        && let Some(leaf) =
                            self.try_candidate(LemmaKind::ConstructorApart, &arguments, candidate)?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::DataEqClosed { fact } => {
                let Some((left, right)) = self.data_eq_arguments_any_sign(*fact)? else {
                    return Ok(None);
                };
                if !term_is_closed(&left, PHASE, self.meter)?
                    || !term_is_closed(&right, PHASE, self.meter)?
                {
                    return Ok(None);
                }
                // 深い見方が得られない項は候補にしない（既定値への潰しを避ける）。
                let (Some(left_seen), Some(right_seen)) = (
                    data_see_in(&left, None, PHASE, self.meter)?,
                    data_see_in(&right, None, PHASE, self.meter)?,
                ) else {
                    return Ok(None);
                };
                if left_seen != right_seen {
                    return Ok(None);
                }
                let arguments = vec![left, right];
                let candidates =
                    schema::candidates(&BuiltinLemma::DataEqClosed, &arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if let Some(leaf) =
                        self.try_candidate(LemmaKind::DataEqClosed, &arguments, candidate)?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::DataEqRefl { fact } => {
                let Some((left, right)) = self.data_eq_arguments_any_sign(*fact)? else {
                    return Ok(None);
                };
                if !term_eq(&left, &right, PHASE, self.meter)? {
                    return Ok(None);
                }
                let arguments = vec![left];
                let candidates =
                    schema::candidates(&BuiltinLemma::DataEqRefl, &arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if let Some(leaf) =
                        self.try_candidate(LemmaKind::DataEqRefl, &arguments, candidate)?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::DataEqChain {
                left,
                right,
                references,
            } => {
                let predicate = Pred::ObsEq(Sort::Data, left.clone(), right.clone());
                self.try_candidate_refs(LemmaKind::DataEqChain, &[], predicate, references)
            }
            Trigger::DataEqFieldCongr {
                left,
                right,
                reference,
            } => {
                let arguments = vec![left.clone(), right.clone()];
                let kind = LemmaKind::DataEqFieldCongr {
                    reference: reference.clone(),
                    constructors: Vec::new(),
                };
                let candidates =
                    schema::candidates(&kind.clone().into_lemma(), &arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if let Some(leaf) = self.try_candidate(kind.clone(), &arguments, candidate)? {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::DataEqConstructed {
                fact: _,
                reference,
                value,
                slot,
            } => {
                let arguments = vec![value.clone(), slot.clone()];
                let kind = LemmaKind::DataEqConstructedField {
                    reference: reference.clone(),
                    constructors: Vec::new(),
                };
                let candidates =
                    schema::candidates(&kind.clone().into_lemma(), &arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if let Some(leaf) = self.try_candidate(kind.clone(), &arguments, candidate)? {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::DivMod { key } => {
                let Some(term) = self.trigger_key(*key)? else {
                    return Ok(None);
                };
                let (dividend, divisor) = {
                    let Term::App { arguments, .. } = &term else {
                        return Ok(None);
                    };
                    let [Some(dividend), Some(Term::Integer(divisor))] = arguments.as_slice()
                    else {
                        return Ok(None);
                    };
                    if *divisor == 0 || *divisor == i128::MIN {
                        return Ok(None);
                    }
                    (clone_term(dividend, PHASE, self.meter)?, *divisor)
                };
                let mut leaf_arguments = Vec::new();
                push_argument(&mut leaf_arguments, dividend, self.meter)?;
                self.meter.work(PHASE, Operation::Element)?;
                push_argument(&mut leaf_arguments, Term::Integer(divisor), self.meter)?;
                let candidates =
                    schema::candidates(&BuiltinLemma::DivMod, &leaf_arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if let Some(leaf) =
                        self.try_candidate(LemmaKind::DivMod, &leaf_arguments, candidate)?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::ListSliceLength { arguments } => {
                let candidates = schema::candidates(
                    &BuiltinLemma::ListSliceLength,
                    arguments,
                    PHASE,
                    self.meter,
                )?;
                for candidate in candidates {
                    if let Some(leaf) =
                        self.try_candidate(LemmaKind::ListSliceLength, arguments, candidate)?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::ListAtSlice {
                sort,
                result_data,
                arguments,
            } => {
                let kind = LemmaKind::ListAtSlice {
                    sort: sort.clone(),
                    constructors: Vec::new(),
                    result_data: result_data.clone(),
                };
                let candidates =
                    schema::candidates(&kind.clone().into_lemma(), arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if let Some(leaf) = self.try_candidate(kind.clone(), arguments, candidate)? {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::ListSliceWhole { arguments } => {
                let candidates = schema::candidates(
                    &BuiltinLemma::ListSliceWhole,
                    arguments,
                    PHASE,
                    self.meter,
                )?;
                for candidate in candidates {
                    if let Some(leaf) =
                        self.try_candidate(LemmaKind::ListSliceWhole, arguments, candidate)?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::ListObsEqClosed { arguments } => {
                let candidates =
                    schema::candidates(&BuiltinLemma::DataEqClosed, arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if let Some(leaf) =
                        self.try_candidate(LemmaKind::DataEqClosed, arguments, candidate)?
                    {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::RegexMatch { fact } => {
                let (text, pattern_string) = {
                    let (atom, negative) = literal_at(self.branch, self.arena, *fact, self.meter)?;
                    if negative {
                        return Ok(None);
                    }
                    let Some((text, pattern, internal, form)) = regex_match_atom_signed_form(atom)
                    else {
                        return Ok(None);
                    };
                    if !internal || form != RegexCompareForm::EqTrue {
                        return Ok(None);
                    }
                    let Term::String(pattern_string) = pattern else {
                        return Ok(None);
                    };
                    (
                        clone_term(text, PHASE, self.meter)?,
                        pattern_string.to_string(),
                    )
                };
                let kind = LemmaKind::RegexLength {
                    pattern: pattern_string,
                };
                let mut arguments = Vec::new();
                push_argument(&mut arguments, text, self.meter)?;
                let candidates =
                    schema::candidates(&kind.clone().into_lemma(), &arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if let Some(leaf) = self.try_candidate(kind.clone(), &arguments, candidate)? {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::CharactersBytes { fact } => {
                let (text, lo, hi) = {
                    let (atom, negative) = literal_at(self.branch, self.arena, *fact, self.meter)?;
                    if negative {
                        return Ok(None);
                    }
                    let Pred::CharactersIn { text, lo, hi } = atom else {
                        return Ok(None);
                    };
                    (clone_term(text, PHASE, self.meter)?, *lo, *hi)
                };
                let kind = LemmaKind::CharactersBytes { lo, hi };
                let mut arguments = Vec::new();
                push_argument(&mut arguments, text, self.meter)?;
                let candidates =
                    schema::candidates(&kind.clone().into_lemma(), &arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if let Some(leaf) = self.try_candidate(kind.clone(), &arguments, candidate)? {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::RegexChars {
                match_fact,
                chars_fact,
            } => {
                let (text, pattern, lo, hi) = {
                    let (match_atom, match_negative) =
                        literal_at(self.branch, self.arena, *match_fact, self.meter)?;
                    let Some((text, pattern_term, internal)) = regex_match_atom_signed(match_atom)
                    else {
                        return Ok(None);
                    };
                    if !effective_positive(internal, match_negative) {
                        return Ok(None);
                    }
                    let Term::String(pattern) = pattern_term else {
                        return Ok(None);
                    };
                    let (chars_atom, chars_negative) =
                        literal_at(self.branch, self.arena, *chars_fact, self.meter)?;
                    if !chars_negative {
                        return Ok(None);
                    }
                    let Pred::CharactersIn {
                        text: chars_text,
                        lo,
                        hi,
                    } = chars_atom
                    else {
                        return Ok(None);
                    };
                    if !term_eq(text, chars_text, PHASE, self.meter)? {
                        return Ok(None);
                    }
                    (
                        clone_term(text, PHASE, self.meter)?,
                        pattern.to_string(),
                        *lo,
                        *hi,
                    )
                };
                let kind = LemmaKind::RegexChars { pattern, lo, hi };
                let mut arguments = Vec::new();
                push_argument(&mut arguments, text, self.meter)?;
                let candidates =
                    schema::candidates(&kind.clone().into_lemma(), &arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if let Some(leaf) = self.try_candidate(kind.clone(), &arguments, candidate)? {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::RegexCharsForBytes { match_fact } => {
                let (text, pattern) = {
                    let (match_atom, match_negative) =
                        literal_at(self.branch, self.arena, *match_fact, self.meter)?;
                    if match_negative {
                        return Ok(None);
                    }
                    let Some((text, pattern_term, _, form)) =
                        regex_match_atom_signed_form(match_atom)
                    else {
                        return Ok(None);
                    };
                    if form != RegexCompareForm::EqTrue {
                        return Ok(None);
                    }
                    let Term::String(pattern) = pattern_term else {
                        return Ok(None);
                    };
                    (clone_term(text, PHASE, self.meter)?, pattern.to_string())
                };
                self.meter.work(PHASE, Operation::Element)?;
                let mut arena = crate::string_pattern::RegexArena::new();
                let Ok(id) = crate::string_pattern::parse(&mut arena, &pattern) else {
                    return Ok(None);
                };
                let Some((lo, hi)) = crate::string_pattern::bounds::char_bounds(&arena, id) else {
                    return Ok(None);
                };
                let kind = LemmaKind::RegexChars { pattern, lo, hi };
                let mut arguments = Vec::new();
                push_argument(&mut arguments, text, self.meter)?;
                let candidates =
                    schema::candidates(&kind.clone().into_lemma(), &arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if let Some(leaf) = self.try_candidate(kind.clone(), &arguments, candidate)? {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::RegexUnsat { positive, negative } => {
                let (text, pos, neg) = {
                    let mut text_term: Option<Term> = None;
                    let mut pos_patterns = Vec::new();
                    let mut neg_patterns = Vec::new();
                    for &fact in positive {
                        let (atom, negative_sign) =
                            literal_at(self.branch, self.arena, fact, self.meter)?;
                        let Some((text, pattern_term, internal)) = regex_match_atom_signed(atom)
                        else {
                            return Ok(None);
                        };
                        if !effective_positive(internal, negative_sign) {
                            return Ok(None);
                        }
                        let Term::String(pattern) = pattern_term else {
                            return Ok(None);
                        };
                        if text_term.is_none() {
                            text_term = Some(clone_term(text, PHASE, self.meter)?);
                        } else if let Some(existing) = &text_term
                            && !term_eq(existing, text, PHASE, self.meter)?
                        {
                            return Ok(None);
                        }
                        let pattern = pattern.to_string();
                        if !pos_patterns.contains(&pattern) {
                            pos_patterns.push(pattern);
                        }
                    }
                    for &fact in negative {
                        let (atom, negative_sign) =
                            literal_at(self.branch, self.arena, fact, self.meter)?;
                        let Some((text, pattern_term, internal)) = regex_match_atom_signed(atom)
                        else {
                            return Ok(None);
                        };
                        if effective_positive(internal, negative_sign) {
                            return Ok(None);
                        }
                        let Term::String(pattern) = pattern_term else {
                            return Ok(None);
                        };
                        if text_term.is_none() {
                            text_term = Some(clone_term(text, PHASE, self.meter)?);
                        } else if let Some(existing) = &text_term
                            && !term_eq(existing, text, PHASE, self.meter)?
                        {
                            return Ok(None);
                        }
                        let pattern = pattern.to_string();
                        if !neg_patterns.contains(&pattern) {
                            neg_patterns.push(pattern);
                        }
                    }
                    let Some(text) = text_term else {
                        return Ok(None);
                    };
                    (text, pos_patterns, neg_patterns)
                };
                let mut arena = crate::string_pattern::RegexArena::new();
                let mut pos_ids = Vec::new();
                for pattern in &pos {
                    self.meter.work(PHASE, Operation::Element)?;
                    let Ok(id) = crate::string_pattern::parse(&mut arena, pattern) else {
                        return Ok(None);
                    };
                    pos_ids.push(id);
                }
                let mut neg_ids = Vec::new();
                let mut neg_valid = Vec::new();
                for pattern in &neg {
                    self.meter.work(PHASE, Operation::Element)?;
                    let Ok(id) = crate::string_pattern::parse(&mut arena, pattern) else {
                        continue;
                    };
                    neg_valid.push(pattern.clone());
                    neg_ids.push(id);
                }
                if neg_valid.is_empty() && positive.len() < 2 {
                    return Ok(None);
                }
                let witness = {
                    let meter = &mut *self.meter;
                    crate::string_pattern::inclusion_witness_with(
                        &mut arena,
                        &pos_ids,
                        &neg_ids,
                        4096,
                        |arena_for_state, state| {
                            meter_regex_state(PHASE, arena_for_state, state, meter)
                        },
                    )?
                };
                let Some(states) = witness else {
                    return Ok(None);
                };
                meter_regex_witness_copy(PHASE, &arena, &states, self.meter)?;
                let Some(witness) = states
                    .iter()
                    .map(|state| RegexStateTree::from_arena(&arena, state))
                    .collect::<Option<Vec<_>>>()
                else {
                    return Ok(None);
                };
                let kind = LemmaKind::RegexUnsat {
                    pos: canonical_patterns(&pos),
                    neg: canonical_patterns(&neg_valid),
                    witness,
                };
                let mut arguments = Vec::new();
                push_argument(&mut arguments, text, self.meter)?;
                let candidates =
                    schema::candidates(&kind.clone().into_lemma(), &arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if let Some(leaf) = self.try_candidate(kind.clone(), &arguments, candidate)? {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::RegexFieldTransfer {
                equality,
                regex,
                position,
            } => {
                let (arguments, expected) = {
                    let (equality_atom, equality_negative) =
                        literal_at(self.branch, self.arena, *equality, self.meter)?;
                    if equality_negative {
                        return Ok(None);
                    }
                    let Pred::Compare {
                        sort: Sort::String,
                        op: Comparison::Eq,
                        left,
                        right,
                    } = equality_atom
                    else {
                        return Ok(None);
                    };
                    let (regex_atom, regex_negative) =
                        literal_at(self.branch, self.arena, *regex, self.meter)?;
                    let mut arguments = Vec::new();
                    let (first, second, x_is_left) = match position {
                        TransferPosition::Subject => {
                            let Some((text, pattern, _, form)) =
                                regex_match_atom_signed_form(regex_atom)
                            else {
                                return Ok(None);
                            };
                            if form != RegexCompareForm::EqTrue {
                                return Ok(None);
                            }
                            let x_is_left = if term_eq(text, left, PHASE, self.meter)? {
                                true
                            } else if term_eq(text, right, PHASE, self.meter)? {
                                false
                            } else {
                                return Ok(None);
                            };
                            let first = field::regex_match_atom_form(
                                left,
                                pattern,
                                RegexCompareForm::EqTrue,
                                PHASE,
                                self.meter,
                            )?;
                            let second = field::regex_match_atom_form(
                                right,
                                pattern,
                                RegexCompareForm::EqTrue,
                                PHASE,
                                self.meter,
                            )?;
                            let left = clone_term(left, PHASE, self.meter)?;
                            let right = clone_term(right, PHASE, self.meter)?;
                            let third = clone_term(pattern, PHASE, self.meter)?;
                            push_argument(&mut arguments, left, self.meter)?;
                            push_argument(&mut arguments, right, self.meter)?;
                            push_argument(&mut arguments, third, self.meter)?;
                            (first, second, x_is_left)
                        }
                        TransferPosition::Pattern => {
                            if let Some((text, pattern, _, form)) =
                                regex_match_atom_signed_form(regex_atom)
                            {
                                if form != RegexCompareForm::EqTrue {
                                    return Ok(None);
                                }
                                let x_is_left = if term_eq(pattern, left, PHASE, self.meter)? {
                                    true
                                } else if term_eq(pattern, right, PHASE, self.meter)? {
                                    false
                                } else {
                                    return Ok(None);
                                };
                                let first = field::regex_match_atom_form(
                                    text,
                                    left,
                                    RegexCompareForm::EqTrue,
                                    PHASE,
                                    self.meter,
                                )?;
                                let second = field::regex_match_atom_form(
                                    text,
                                    right,
                                    RegexCompareForm::EqTrue,
                                    PHASE,
                                    self.meter,
                                )?;
                                let left = clone_term(left, PHASE, self.meter)?;
                                let right = clone_term(right, PHASE, self.meter)?;
                                let third = clone_term(text, PHASE, self.meter)?;
                                push_argument(&mut arguments, left, self.meter)?;
                                push_argument(&mut arguments, right, self.meter)?;
                                push_argument(&mut arguments, third, self.meter)?;
                                (first, second, x_is_left)
                            } else if let Some((pattern, _, form)) =
                                regex_pattern_atom_signed_form(regex_atom)
                            {
                                if form != RegexCompareForm::EqTrue {
                                    return Ok(None);
                                }
                                let x_is_left = if term_eq(pattern, left, PHASE, self.meter)? {
                                    true
                                } else if term_eq(pattern, right, PHASE, self.meter)? {
                                    false
                                } else {
                                    return Ok(None);
                                };
                                let first = field::regex_pattern_atom_form(
                                    left,
                                    RegexCompareForm::EqTrue,
                                    PHASE,
                                    self.meter,
                                )?;
                                let second = field::regex_pattern_atom_form(
                                    right,
                                    RegexCompareForm::EqTrue,
                                    PHASE,
                                    self.meter,
                                )?;
                                let left = clone_term(left, PHASE, self.meter)?;
                                let right = clone_term(right, PHASE, self.meter)?;
                                push_argument(&mut arguments, left, self.meter)?;
                                push_argument(&mut arguments, right, self.meter)?;
                                (first, second, x_is_left)
                            } else {
                                return Ok(None);
                            }
                        }
                    };
                    let clauses = field::field_transfer(
                        &Sort::String,
                        &[],
                        left,
                        right,
                        [first, second],
                        PHASE,
                        self.meter,
                    )?;
                    let forward = !regex_negative == x_is_left;
                    let mut clauses = clauses.into_iter();
                    let expected = if forward {
                        clauses.next()
                    } else {
                        clauses.nth(1)
                    };
                    let Some(expected) = expected else {
                        return Ok(None);
                    };
                    (arguments, expected)
                };
                let kind = LemmaKind::FieldAtom {
                    sort: Sort::String,
                    constructors: Vec::new(),
                };
                let candidates =
                    schema::candidates(&kind.clone().into_lemma(), &arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if !pred_mentions_regex(&candidate) {
                        continue;
                    }
                    if !pred_eq(&candidate, &expected, PHASE, self.meter)? {
                        continue;
                    }
                    if let Some(leaf) = self.try_candidate(kind.clone(), &arguments, candidate)? {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::RegexPatternOfMatch {
                match_fact,
                pattern_fact,
            } => {
                let (text, pattern) = {
                    let (match_atom, match_negative) =
                        literal_at(self.branch, self.arena, *match_fact, self.meter)?;
                    if match_negative {
                        return Ok(None);
                    }
                    let Some((text, pattern_term, internal, form)) =
                        regex_match_atom_signed_form(match_atom)
                    else {
                        return Ok(None);
                    };
                    if !internal || form != RegexCompareForm::EqTrue {
                        return Ok(None);
                    }
                    let (pattern_atom, pattern_negative) =
                        literal_at(self.branch, self.arena, *pattern_fact, self.meter)?;
                    let Some((pattern_term2, internal2, _form2)) =
                        regex_pattern_atom_signed_form(pattern_atom)
                    else {
                        return Ok(None);
                    };
                    if effective_positive(internal2, pattern_negative) {
                        return Ok(None);
                    }
                    if !term_eq(pattern_term, pattern_term2, PHASE, self.meter)? {
                        return Ok(None);
                    }
                    (
                        clone_term(text, PHASE, self.meter)?,
                        clone_term(pattern_term, PHASE, self.meter)?,
                    )
                };
                let kind = LemmaKind::RegexPatternOfMatch;
                let mut arguments = Vec::new();
                push_argument(&mut arguments, text, self.meter)?;
                push_argument(&mut arguments, pattern, self.meter)?;
                let candidates =
                    schema::candidates(&kind.clone().into_lemma(), &arguments, PHASE, self.meter)?;
                for candidate in candidates {
                    if let Some(leaf) = self.try_candidate(kind.clone(), &arguments, candidate)? {
                        return Ok(Some(leaf));
                    }
                }
                Ok(None)
            }
            Trigger::BooleanExhaust { fact } => {
                let Some((atom, arguments)) = self.boolean_arguments(*fact)? else {
                    return Ok(None);
                };
                let Some(candidate) = schema::boolean_exhaust(&arguments, PHASE, self.meter)?
                else {
                    return Ok(None);
                };
                if contains_atom(&candidate, &atom, self.meter)? {
                    let result =
                        self.try_candidate(LemmaKind::BooleanApart, &arguments, candidate)?;
                    Ok(result)
                } else {
                    Ok(None)
                }
            }
            Trigger::Closed { fact, negated } => {
                let leaf = {
                    let (atom, _) = literal_at(self.branch, self.arena, *fact, self.meter)?;
                    let atom = clone_pred(atom, PHASE, self.meter)?;
                    if *negated {
                        // 閉じて偽の正の literal には `Not(atom)` を葉にする。
                        // 枝の正の原子と `closeAtom` の対になる。
                        self.meter.work(PHASE, Operation::Element)?;
                        Pred::Not(Box::new(atom))
                    } else {
                        atom
                    }
                };
                self.try_candidate(LemmaKind::Closed, &[], leaf)
            }
        }
    }

    /// 候補の一つを葉にできるか試す。
    ///
    /// 同じ補題・引数・述語の葉を既に足していれば足さない。候補の線形の鍵を
    /// 表へ足してから正規化し、通れば待ちの先頭へ足して葉を返す。正規化が
    /// 通らなければ、足した鍵と配列の節を戻す。
    fn try_candidate(
        &mut self,
        kind: LemmaKind,
        arguments: &[Term],
        candidate: Pred,
    ) -> Result<Option<PreparedLeaf>, ProofStop> {
        self.try_candidate_refs(kind, arguments, candidate, &[])
    }

    /// 参照を持つ候補の一つを葉にできるか試す。参照の写しは要素ごとに数える。
    fn try_candidate_refs(
        &mut self,
        kind: LemmaKind,
        arguments: &[Term],
        candidate: Pred,
        references: &[u32],
    ) -> Result<Option<PreparedLeaf>, ProofStop> {
        if self.is_applied(&kind, &candidate)? {
            return Ok(None);
        }
        let key_mark = self.keys.mark();
        let arena_mark = self.arena.len();
        let mut extra = Vec::new();
        pred_linear_keys(&candidate, &mut extra, PHASE, self.meter)?;
        for key in extra {
            self.keys.push_key(key, self.meter)?;
        }
        if !self.keys.optimized() {
            self.keys.rebuild(self.meter)?;
        }
        match normalize(
            self.keys.table(),
            &candidate,
            false,
            self.arena,
            PHASE,
            self.meter,
        )? {
            Some(added) => {
                self.branch.push_todo(added, self.meter)?;
                let arguments = clone_arguments(arguments, self.meter)?;
                let mut stored_references = Vec::with_capacity(references.len());
                for &reference in references {
                    self.meter.work(PHASE, Operation::Element)?;
                    stored_references.push(reference);
                }
                Ok(Some(PreparedLeaf {
                    predicate: candidate,
                    lemma: kind.into_lemma(),
                    arguments,
                    references: stored_references,
                }))
            }
            None => {
                self.arena.truncate(arena_mark, PHASE, self.meter)?;
                self.keys.rollback_to(key_mark, self.meter)?;
                Ok(None)
            }
        }
    }

    /// 同じ補題・述語の葉を既に足したか。
    ///
    /// 同じ補題でも引数が違えば述語が違いうるので、同一は述語の構造の一致で
    /// 決める（`[a, b, b]` と `[a, b, a]` の `eqSymm` は同じ述語である）。走査の
    /// 一歩ごとに `Operation::Node` を数える。`Consume` を飛ばす反復や、補題の
    /// 種類が違って飛ばす反復も、仕事として数える（設計書 01-12「Refinement coefficients
    /// and primitive-operation accounting」）。
    fn is_applied(&mut self, kind: &LemmaKind, candidate: &Pred) -> Result<bool, ProofStop> {
        if !self.keys.optimized() {
            // 改善を使わない照会は、基準どおり既適用の葉を一つずつ数えて比べる。
            for wrapper in self.applied {
                self.meter.work(PHASE, Operation::Node)?;
                let Wrapper::Builtin(leaf) = wrapper else {
                    continue;
                };
                if lemma_tag(&leaf.lemma) != kind.tag() {
                    continue;
                }
                if pred_eq(&leaf.predicate, candidate, PHASE, self.meter)? {
                    return Ok(true);
                }
            }
            return Ok(false);
        }
        // 候補の hash を一度数え、索引に同じ種類と hash があるときだけ、対応する
        // 既適用の葉を構造の一致で確かめる。索引の引きは一つの操作として数える。
        let candidate_hash = pred_hash(candidate, PHASE, self.meter)?;
        let tag = kind.tag();
        self.meter.work(PHASE, Operation::Node)?;
        if !self.applied_index.contains(&(tag, candidate_hash)) {
            return Ok(false);
        }
        for wrapper in self.applied {
            let Wrapper::Builtin(leaf) = wrapper else {
                continue;
            };
            if lemma_tag(&leaf.lemma) != tag {
                continue;
            }
            if pred_eq(&leaf.predicate, candidate, PHASE, self.meter)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// `scalarOrder` の葉が枝を閉じうるかを、結論の原子で決める。
    ///
    /// 結論が既に正の事実にある葉は、足しても新しい事実を増やさない。反射的な
    /// 結論は、その否定が事実にあるときだけ足す（反射則を使う規則が無いので、
    /// 否定が無い枝では閉じない）。
    fn useful_b09_conclusion(&mut self, candidate: &Pred) -> Result<bool, ProofStop> {
        let Some(conclusion) = candidate_conclusion(candidate) else {
            return Ok(true);
        };
        if let Pred::Compare {
            op: Comparison::Eq,
            left,
            right,
            ..
        } = conclusion
            && term_eq(left, right, PHASE, self.meter)?
        {
            // 反射的な結論は、その否定が事実にあるときだけ枝を閉じうる。無い枝では
            // 足さない（`eqTrans` の候補が反射的な等号を足し続けないようにする）。
            return negative_literal_exists(self.branch, self.arena, conclusion, self.meter);
        }
        let known = positive_literal_exists(self.branch, self.arena, conclusion, self.meter)?;
        Ok(!known)
    }

    /// 鍵の位置の `Measure(m, t)` から、葉の引数 `[t]` を作る。
    fn measure_arguments(&mut self, key: u32) -> Result<Option<Vec<Term>>, ProofStop> {
        let argument = {
            let Some(term) = self.keys.table().get(key) else {
                return Ok(None);
            };
            let Term::Measure(_, argument) = term else {
                return Ok(None);
            };
            clone_term(argument, PHASE, self.meter)?
        };
        let mut arguments = Vec::new();
        push_argument(&mut arguments, argument, self.meter)?;
        Ok(Some(arguments))
    }

    /// 契機の鍵の項を写す。
    fn trigger_key(&mut self, key: u32) -> Result<Option<Term>, ProofStop> {
        let Some(term) = self.keys.table().get(key) else {
            return Ok(None);
        };
        Ok(Some(clone_term(term, PHASE, self.meter)?))
    }

    /// 符号を問わず `dataEq` の原子から、葉の引数 `[left, right]` を作る。
    ///
    /// 反射と閉じた場合の葉は結論だけを持つため、否定の原子（ゴールが
    /// `dataEq` である照会の反証の前提）からも足せる。
    fn data_eq_arguments_any_sign(&mut self, fact: u32) -> Result<Option<(Term, Term)>, ProofStop> {
        let (atom, _) = literal_at(self.branch, self.arena, fact, self.meter)?;
        let Pred::ObsEq(Sort::Data, left, right) = atom else {
            return Ok(None);
        };
        Ok(Some((
            clone_term(left, PHASE, self.meter)?,
            clone_term(right, PHASE, self.meter)?,
        )))
    }

    /// `compare` の原子から、葉の引数 `[left, right]` を作る。
    ///
    /// `sort` が指定されていれば、その sort の比較だけを受ける。
    fn compare_arguments(
        &mut self,
        fact: u32,
        sort: Option<&Sort>,
    ) -> Result<Option<(Pred, Vec<Term>)>, ProofStop> {
        let (atom, left, right) = {
            let (atom, _) = literal_at(self.branch, self.arena, fact, self.meter)?;
            let Pred::Compare {
                sort: atom_sort,
                left,
                right,
                ..
            } = atom
            else {
                return Ok(None);
            };
            if let Some(expected) = sort
                && atom_sort != expected
            {
                return Ok(None);
            }
            let left = clone_term(left, PHASE, self.meter)?;
            let right = clone_term(right, PHASE, self.meter)?;
            (clone_pred(atom, PHASE, self.meter)?, left, right)
        };
        let mut arguments = Vec::new();
        push_argument(&mut arguments, left, self.meter)?;
        push_argument(&mut arguments, right, self.meter)?;
        Ok(Some((atom, arguments)))
    }

    /// Boolean の `compare eq` の原子から、葉の引数 `[t]` を作る。
    ///
    /// 定数の側があればもう一方を `t` にし、どちらも定数でなければ左を `t` にする。
    fn boolean_arguments(&mut self, fact: u32) -> Result<Option<(Pred, Vec<Term>)>, ProofStop> {
        let (atom, value) = {
            let (atom, _) = literal_at(self.branch, self.arena, fact, self.meter)?;
            let Pred::Compare {
                sort: Sort::Boolean,
                op: Comparison::Eq,
                left,
                right,
            } = atom
            else {
                return Ok(None);
            };
            let value = if matches!(right, Term::Boolean(_)) {
                left
            } else if matches!(left, Term::Boolean(_)) {
                right
            } else {
                left
            };
            let value = clone_term(value, PHASE, self.meter)?;
            (clone_pred(atom, PHASE, self.meter)?, value)
        };
        let mut arguments = Vec::new();
        push_argument(&mut arguments, value, self.meter)?;
        Ok(Some((atom, arguments)))
    }

    /// 同じ sort でつながる二つの `compare` の原子から、葉の引数 `[a, b, c]` を作る。
    fn scalar_arguments(
        &mut self,
        first: u32,
        second: u32,
    ) -> Result<Option<(Pred, Pred, Vec<Term>)>, ProofStop> {
        let (first_atom, second_atom, left, middle, right) = {
            let (first_atom, first_negative) =
                literal_at(self.branch, self.arena, first, self.meter)?;
            let (second_atom, second_negative) =
                literal_at(self.branch, self.arena, second, self.meter)?;
            if first_negative || second_negative {
                return Ok(None);
            }
            let Pred::Compare {
                sort: first_sort,
                left,
                right: middle,
                ..
            } = first_atom
            else {
                return Ok(None);
            };
            let Pred::Compare {
                sort: second_sort,
                left: second_left,
                right,
                ..
            } = second_atom
            else {
                return Ok(None);
            };
            if first_sort != second_sort || !term_eq(middle, second_left, PHASE, self.meter)? {
                return Ok(None);
            }
            let left = clone_term(left, PHASE, self.meter)?;
            let middle = clone_term(middle, PHASE, self.meter)?;
            let right = clone_term(right, PHASE, self.meter)?;
            (
                clone_pred(first_atom, PHASE, self.meter)?,
                clone_pred(second_atom, PHASE, self.meter)?,
                left,
                middle,
                right,
            )
        };
        let mut arguments = Vec::new();
        push_argument(&mut arguments, left, self.meter)?;
        push_argument(&mut arguments, middle, self.meter)?;
        push_argument(&mut arguments, right, self.meter)?;
        Ok(Some((first_atom, second_atom, arguments)))
    }

    /// 一つの正の `compare eq` の原子から、対称の葉の引数 `[a, b, b]` を作る。
    ///
    /// `scalarOrder` の候補を持つ sort の等号だけを受ける。引数の三つ目は
    /// 対称の規則が使わない `c` であり、`b` を置く（Lean の `eqSymm` の `a`・`b`）。
    fn scalar_eq_arguments(
        &mut self,
        fact: u32,
    ) -> Result<Option<(Pred, Pred, Vec<Term>)>, ProofStop> {
        let (atom, swapped, arguments) = {
            let (atom, negative) = literal_at(self.branch, self.arena, fact, self.meter)?;
            if negative {
                return Ok(None);
            }
            let Pred::Compare {
                sort,
                op: Comparison::Eq,
                left,
                right,
            } = atom
            else {
                return Ok(None);
            };
            if !scalar_equality_sort(sort) {
                return Ok(None);
            }
            let left = clone_term(left, PHASE, self.meter)?;
            let right = clone_term(right, PHASE, self.meter)?;
            let swapped = Pred::Compare {
                sort: sort.clone(),
                op: Comparison::Eq,
                left: clone_term(&right, PHASE, self.meter)?,
                right: clone_term(&left, PHASE, self.meter)?,
            };
            self.meter.work(PHASE, Operation::Element)?;
            let mut arguments = Vec::new();
            let first = clone_term(&left, PHASE, self.meter)?;
            push_argument(&mut arguments, first, self.meter)?;
            let second = clone_term(&right, PHASE, self.meter)?;
            push_argument(&mut arguments, second, self.meter)?;
            let third = clone_term(&right, PHASE, self.meter)?;
            push_argument(&mut arguments, third, self.meter)?;
            (clone_pred(atom, PHASE, self.meter)?, swapped, arguments)
        };
        Ok(Some((atom, swapped, arguments)))
    }

    /// Float の分類と比較から、葉の引数と候補の位置を決める。
    ///
    /// 比較を対にするのは、分類の値が比較の左辺にあるときだけである。Lean の
    /// `floatClass w c a b` の候補は `compare _ a b` を左辺 `a` で作るので、
    /// 値が右辺にある比較を対にしても候補が事実と一致しない。
    fn float_candidate(
        &mut self,
        class_fact: u32,
        compare_fact: Option<u32>,
    ) -> Result<Option<PreparedLeaf>, ProofStop> {
        let (index, value) = {
            let (atom, _) = literal_at(self.branch, self.arena, class_fact, self.meter)?;
            let Pred::FloatClass {
                width,
                class,
                value,
            } = atom
            else {
                return Ok(None);
            };
            let index = float_candidate_index(width, class).ok_or(ProofStop::Malformed)?;
            (index, clone_term(value, PHASE, self.meter)?)
        };
        let other = match compare_fact {
            Some(compare_fact) => {
                let (atom, _) = literal_at(self.branch, self.arena, compare_fact, self.meter)?;
                let Pred::Compare { left, right, .. } = atom else {
                    return Ok(None);
                };
                if !term_eq(left, &value, PHASE, self.meter)? {
                    return Ok(None);
                }
                clone_term(right, PHASE, self.meter)?
            }
            None => clone_term(&value, PHASE, self.meter)?,
        };
        let mut arguments = Vec::new();
        push_argument(&mut arguments, value, self.meter)?;
        push_argument(&mut arguments, other, self.meter)?;
        let candidates = schema::candidates(
            &BuiltinLemma::FloatCompareClass,
            &arguments,
            PHASE,
            self.meter,
        )?;
        for (position, candidate) in candidates.into_iter().enumerate() {
            if position == index
                && let Some(leaf) =
                    self.try_candidate(LemmaKind::FloatCompareClass, &arguments, candidate)?
            {
                return Ok(Some(leaf));
            }
        }
        Ok(None)
    }

    /// 同じ項の二つの `charactersIn` の原子から、葉の引数を作る。
    fn characters_arguments(
        &mut self,
        first: u32,
        second: u32,
    ) -> Result<Option<(Pred, Pred, Vec<Term>)>, ProofStop> {
        let (first_atom, second_atom, text, first_lo, first_hi, second_lo, second_hi) = {
            let (first_atom, _) = literal_at(self.branch, self.arena, first, self.meter)?;
            let (second_atom, _) = literal_at(self.branch, self.arena, second, self.meter)?;
            let Pred::CharactersIn {
                text: first_text,
                lo: first_lo,
                hi: first_hi,
            } = first_atom
            else {
                return Ok(None);
            };
            let Pred::CharactersIn {
                text: second_text,
                lo: second_lo,
                hi: second_hi,
            } = second_atom
            else {
                return Ok(None);
            };
            if !term_eq(first_text, second_text, PHASE, self.meter)? {
                return Ok(None);
            }
            let text = clone_term(first_text, PHASE, self.meter)?;
            (
                clone_pred(first_atom, PHASE, self.meter)?,
                clone_pred(second_atom, PHASE, self.meter)?,
                text,
                *first_lo,
                *first_hi,
                *second_lo,
                *second_hi,
            )
        };
        let mut arguments = Vec::new();
        push_argument(&mut arguments, text, self.meter)?;
        push_character(&mut arguments, first_lo, self.meter)?;
        push_character(&mut arguments, first_hi, self.meter)?;
        push_character(&mut arguments, second_lo, self.meter)?;
        push_character(&mut arguments, second_hi, self.meter)?;
        Ok(Some((first_atom, second_atom, arguments)))
    }

    /// 同じ項の二つの `constructorIs` の原子から、葉の引数を作る。
    fn constructor_arguments(
        &mut self,
        first: u32,
        second: u32,
    ) -> Result<Option<(Pred, Pred, Vec<Term>)>, ProofStop> {
        let (first_atom, second_atom, arguments) = {
            let (first_atom, _) = literal_at(self.branch, self.arena, first, self.meter)?;
            let (second_atom, _) = literal_at(self.branch, self.arena, second, self.meter)?;
            let Pred::ConstructorIs {
                value: first_value,
                constructor: first_constructor,
            } = first_atom
            else {
                return Ok(None);
            };
            let Pred::ConstructorIs {
                value: second_value,
                constructor: second_constructor,
            } = second_atom
            else {
                return Ok(None);
            };
            if !term_eq(first_value, second_value, PHASE, self.meter)? {
                return Ok(None);
            }
            let value = clone_term(first_value, PHASE, self.meter)?;
            let mut arguments = Vec::new();
            push_argument(&mut arguments, value, self.meter)?;
            push_name(&mut arguments, first_constructor, self.meter)?;
            push_name(&mut arguments, second_constructor, self.meter)?;
            (
                clone_pred(first_atom, PHASE, self.meter)?,
                clone_pred(second_atom, PHASE, self.meter)?,
                arguments,
            )
        };
        Ok(Some((first_atom, second_atom, arguments)))
    }
}

/// 事実の位置の原子を返す。線形式や中身の無い節は内部の不具合として断る。
///
/// 事実を一つ読む仕事を、読む直前に数える。
fn literal_at<'a, S: ActionSink>(
    branch: &Branch<'_>,
    arena: &'a NnfArena,
    position: u32,
    meter: &mut StepMeter<'_, S>,
) -> Result<(&'a Pred, bool), ProofStop> {
    meter.work(PHASE, Operation::Node)?;
    let fact = branch.fact(position).ok_or(ProofStop::Malformed)?;
    match arena.get(fact) {
        Some(NnfNode::Literal { atom, negative }) => Ok((atom, *negative)),
        Some(NnfNode::Truth)
        | Some(NnfNode::Falsity)
        | Some(NnfNode::Linear(_))
        | Some(NnfNode::And(..))
        | Some(NnfNode::Or(..))
        | None => Err(ProofStop::Malformed),
    }
}

/// 葉の引数を、数える複製で写す。
fn clone_arguments<S: ActionSink>(
    arguments: &[Term],
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Term>, ProofStop> {
    let mut copied = Vec::new();
    for argument in arguments {
        push_argument(&mut copied, clone_term(argument, PHASE, meter)?, meter)?;
    }
    Ok(copied)
}

/// 引数を一つ足す。
fn push_argument<S: ActionSink>(
    arguments: &mut Vec<Term>,
    argument: Term,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    meter.work(PHASE, Operation::Element)?;
    arguments.push(argument);
    Ok(())
}

/// 文字の定数の項を一つ足す。
fn push_character<S: ActionSink>(
    arguments: &mut Vec<Term>,
    value: char,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    meter.work(PHASE, Operation::Element)?;
    arguments.push(Term::Character(value));
    Ok(())
}

/// 構成子の名前の字面を `Term::String` として足す。
///
/// 字面の byte を読む仕事と、項を一つ作る仕事を数える。
fn push_name<S: ActionSink>(
    arguments: &mut Vec<Term>,
    name: &ConName,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let text = name.text();
    let count = u64::try_from(text.len()).map_err(|_| ProofStop::Malformed)?;
    meter.work_many(PHASE, Operation::ReadByte, count)?;
    meter.work(PHASE, Operation::Element)?;
    arguments.push(Term::String(std::sync::Arc::from(text.as_ref())));
    Ok(())
}

/// 候補の線形の鍵に、構造で等しい項があるか。
fn candidate_has_key<S: ActionSink>(
    candidate: &Pred,
    key: &Term,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    let mut keys = Vec::new();
    pred_linear_keys(candidate, &mut keys, PHASE, meter)?;
    for candidate_key in &keys {
        if term_eq(candidate_key, key, PHASE, meter)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// 述語のどこかに、構造で等しい原子があるか。連なりと `Not` は積み重ねで下りる。
fn contains_atom<S: ActionSink>(
    pred: &Pred,
    atom: &Pred,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    let mut pending = vec![pred];
    while let Some(current) = pending.pop() {
        meter.work(PHASE, Operation::Node)?;
        match current {
            Pred::And(left, right) | Pred::Or(left, right) => {
                pending.push(right);
                pending.push(left);
            }
            Pred::Not(inner) => pending.push(inner),
            Pred::True
            | Pred::False
            | Pred::Eq(..)
            | Pred::Le(..)
            | Pred::Lt(..)
            | Pred::Compare { .. }
            | Pred::FloatClass { .. }
            | Pred::DecimalRepresented(..)
            | Pred::CharactersIn { .. }
            | Pred::Member { .. }
            | Pred::ConstructorIs { .. }
            | Pred::ObsEq(..) => {
                if pred_eq(current, atom, PHASE, meter)? {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

/// 含意の候補の結論の原子。`scalarOrder` の候補は `Or(Not(前件), 結論)` の形をしている。
fn candidate_conclusion(candidate: &Pred) -> Option<&Pred> {
    let Pred::Or(_, conclusion) = candidate else {
        return None;
    };
    matches!(conclusion.as_ref(), Pred::Compare { .. }).then_some(conclusion.as_ref())
}

/// 枝の事実のうち、正の literal が `atom` と構造で等しいものがあるか。
///
/// 事実を一つ読むごとに `Operation::Node` を数える。線形式の事実は原子ではないので
/// 比較しない。
fn positive_literal_exists<S: ActionSink>(
    branch: &Branch<'_>,
    arena: &NnfArena,
    atom: &Pred,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    let count = u32::try_from(branch.fact_len()).map_err(|_| ProofStop::Malformed)?;
    let mut position: u32 = 0;
    while position < count {
        let fact = branch.fact(position).ok_or(ProofStop::Malformed)?;
        meter.work(PHASE, Operation::Node)?;
        if let Some(NnfNode::Literal {
            atom: other,
            negative: false,
        }) = arena.get(fact)
            && pred_eq(other, atom, PHASE, meter)?
        {
            return Ok(true);
        }
        position = position.checked_add(1).ok_or(ProofStop::Malformed)?;
    }
    Ok(false)
}

/// 枝の事実のうち、負の literal が `atom` と構造で等しいものがあるか。
///
/// 事実を一つ読むごとに `Operation::Node` を数える。線形式の事実は原子ではないので
/// 比較しない。
fn negative_literal_exists<S: ActionSink>(
    branch: &Branch<'_>,
    arena: &NnfArena,
    atom: &Pred,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    let count = u32::try_from(branch.fact_len()).map_err(|_| ProofStop::Malformed)?;
    let mut position: u32 = 0;
    while position < count {
        let fact = branch.fact(position).ok_or(ProofStop::Malformed)?;
        meter.work(PHASE, Operation::Node)?;
        if let Some(NnfNode::Literal {
            atom: other,
            negative: true,
        }) = arena.get(fact)
            && pred_eq(other, atom, PHASE, meter)?
        {
            return Ok(true);
        }
        position = position.checked_add(1).ok_or(ProofStop::Malformed)?;
    }
    Ok(false)
}

/// `scalarOrder` の候補を持つ sort か（Lean の `scalarSorts`）。
///
/// 順序を持つ 4 sort と、等号だけを持つ 3 sort である。整数の等号は
/// `scalarOrder` の候補に無いので、ここには含めない。
fn scalar_equality_sort(sort: &Sort) -> bool {
    matches!(
        sort,
        Sort::Character
            | Sort::Decimal
            | Sort::Float64
            | Sort::Float32
            | Sort::Boolean
            | Sort::String
            | Sort::Unit
    )
}

/// `floatCompareClass` の候補の位置。幅が先、類が後の順である
/// （Lean の `BuiltinSchema.floatCompareClass` の `widths` と `classes`）。
fn float_candidate_index(width: &FloatWidth, class: &FloatClass) -> Option<usize> {
    float_width_index(width)
        .checked_mul(6)?
        .checked_add(float_class_index(class))
}

/// 幅の位置。Lean の `[binary32, binary64]` の順。
fn float_width_index(width: &FloatWidth) -> usize {
    match width {
        FloatWidth::Binary32 => 0,
        FloatWidth::Binary64 => 1,
    }
}

/// 類の位置。Lean の `[finite, nan, +∞, −∞, +0, −0]` の順。
fn float_class_index(class: &FloatClass) -> usize {
    match class {
        FloatClass::Finite => 0,
        FloatClass::Nan => 1,
        FloatClass::PositiveInfinity => 2,
        FloatClass::NegativeInfinity => 3,
        FloatClass::PositiveZero => 4,
        FloatClass::NegativeZero => 5,
    }
}

/// 位置 `index` の literal が、値の決まった literal か。
fn is_decided(decided: &[bool], index: usize) -> bool {
    matches!(decided.get(index), Some(true))
}

/// 項に現れる欄の射影の項と構成子の値を集める。
fn collect_field_and_data_terms_from_term<S: ActionSink>(
    root: &Term,
    fields: &mut Vec<(FieldRef, Term)>,
    values: &mut Vec<Term>,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let mut terms: Vec<&Term> = vec![root];
    while let Some(term) = terms.pop() {
        meter.work(PHASE, Operation::Node)?;
        match term {
            Term::Var(_)
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
            Term::Field(reference, receiver) => {
                fields.push((reference.clone(), clone_term(receiver, PHASE, meter)?));
                terms.push(receiver);
            }
            Term::DataValue { .. } => {
                values.push(clone_term(term, PHASE, meter)?);
                if let Term::DataValue { fields: slots, .. } = term {
                    terms.extend(slots.iter().flatten());
                }
            }
            Term::ListValue(slots)
            | Term::SetValue(slots)
            | Term::App {
                arguments: slots, ..
            } => {
                terms.extend(slots.iter().flatten());
            }
            Term::MapValue {
                keys,
                values: item_values,
            } => {
                terms.extend(keys.iter().flatten());
                terms.extend(item_values.iter().flatten());
            }
            Term::Measure(_, argument) | Term::Neg(argument) | Term::Scale(_, argument) => {
                terms.push(argument);
            }
            Term::Add(left, right) => {
                terms.push(right);
                terms.push(left);
            }
        }
    }
    Ok(())
}

/// 述語の原子に現れる欄の射影の項と構成子の値を集める。
fn collect_field_and_data_terms<S: ActionSink>(
    atom: &Pred,
    fields: &mut Vec<(FieldRef, Term)>,
    values: &mut Vec<Term>,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let mut preds: Vec<&Pred> = vec![atom];
    let mut terms: Vec<&Term> = Vec::new();
    while let Some(pred) = preds.pop() {
        meter.work(PHASE, Operation::Node)?;
        match pred {
            Pred::True | Pred::False => {}
            Pred::Eq(left, right)
            | Pred::Le(left, right)
            | Pred::Lt(left, right)
            | Pred::ObsEq(_, left, right) => {
                terms.push(right);
                terms.push(left);
            }
            Pred::Compare { left, right, .. } => {
                terms.push(right);
                terms.push(left);
            }
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => terms.push(value),
            Pred::And(left, right) | Pred::Or(left, right) => {
                preds.push(right);
                preds.push(left);
            }
            Pred::Not(argument) => preds.push(argument),
        }
    }
    for term in terms {
        collect_field_and_data_terms_from_term(term, fields, values, meter)?;
    }
    Ok(())
}

/// 項のどこかに変数があるか。数えない判定であり、仕事は数えない。
fn term_contains_var(term: &Term) -> bool {
    match term {
        Term::Var(_) => true,
        Term::Integer(_)
        | Term::Character(_)
        | Term::Float64(_)
        | Term::Float32(_)
        | Term::Decimal { .. }
        | Term::Boolean(_)
        | Term::Unit
        | Term::String(_)
        | Term::BytesValue(_)
        | Term::TargetValue(_) => false,
        Term::Field(_, receiver) => term_contains_var(receiver),
        Term::DataValue { fields, .. } => fields.iter().flatten().any(term_contains_var),
        Term::ListValue(slots)
        | Term::SetValue(slots)
        | Term::App {
            arguments: slots, ..
        } => slots.iter().flatten().any(term_contains_var),
        Term::MapValue { keys, values } => {
            keys.iter().flatten().any(term_contains_var)
                || values.iter().flatten().any(term_contains_var)
        }
        Term::Measure(_, argument) | Term::Neg(argument) | Term::Scale(_, argument) => {
            term_contains_var(argument)
        }
        Term::Add(left, right) => term_contains_var(left) || term_contains_var(right),
    }
}

/// 述語のどこかに欄の射影の項・構成子の値があるか。数えない判定であり、仕事は数えない。
fn pred_has_field_or_value(pred: &Pred) -> bool {
    fn term_has(term: &Term) -> bool {
        match term {
            Term::Field(..) | Term::DataValue { .. } => true,
            Term::Var(_)
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => false,
            Term::ListValue(slots)
            | Term::SetValue(slots)
            | Term::App {
                arguments: slots, ..
            } => slots.iter().flatten().any(term_has),
            Term::MapValue { keys, values } => {
                keys.iter().flatten().any(term_has) || values.iter().flatten().any(term_has)
            }
            Term::Measure(_, argument) | Term::Neg(argument) | Term::Scale(_, argument) => {
                term_has(argument)
            }
            Term::Add(left, right) => term_has(left) || term_has(right),
        }
    }
    match pred {
        Pred::True | Pred::False => false,
        Pred::Eq(left, right)
        | Pred::Le(left, right)
        | Pred::Lt(left, right)
        | Pred::ObsEq(_, left, right)
        | Pred::Compare { left, right, .. } => term_has(left) || term_has(right),
        Pred::FloatClass { value, .. }
        | Pred::DecimalRepresented(value)
        | Pred::CharactersIn { text: value, .. }
        | Pred::Member { value, .. }
        | Pred::ConstructorIs { value, .. } => term_has(value),
        Pred::And(left, right) | Pred::Or(left, right) => {
            pred_has_field_or_value(left) || pred_has_field_or_value(right)
        }
        Pred::Not(argument) => pred_has_field_or_value(argument),
    }
}

/// 枝の事実から、葉の契機を集める（基準の形）。
///
/// `dataEq` の原子も欄の項も構成子の値も無い枝では、基準の順序と数えで契機を集める。
///
/// 閉じた述語を最初に置く。閉じて偽の正の literal には `Not(atom)` の葉を足すと、
/// 枝の正の原子と `closeAtom` の対になってすぐに閉じる。その後に、線形式の鍵と、
/// 補題の前件になる原子の契機を足す。
/// 整数の商・余りの適用で、除数が 0 でない整数の定数のものなら、その項を返す。
fn div_mod_key(term: &Term) -> Option<&Term> {
    let Term::App { head, arguments } = term else {
        return None;
    };
    let SymbolRef::Builtin(LogicBuiltin::IntDiv | LogicBuiltin::IntMod) = &head.symbol else {
        return None;
    };
    if head.sig != logic_sig() {
        return None;
    }
    let [Some(dividend), Some(Term::Integer(divisor))] = arguments.as_slice() else {
        return None;
    };
    if *divisor == 0 || *divisor == i128::MIN {
        return None;
    }
    Some(dividend)
}

/// `listSlice(list, start, stop)` の適用なら、三つの引数の項を返す。
fn as_list_slice(term: &Term) -> Option<(&Term, &Term, &Term)> {
    let Term::App { head, arguments } = term else {
        return None;
    };
    if head.symbol != SymbolRef::Builtin(LogicBuiltin::ListSlice) || head.sig != list_slice_sig() {
        return None;
    }
    let [Some(list), Some(start), Some(stop)] = arguments.as_slice() else {
        return None;
    };
    Some((list, start, stop))
}

/// `listSlice(x, 0, List.length(x))` の形なら `x` を返す。
fn whole_slice_argument(term: &Term) -> Option<&Term> {
    let (x, start, stop) = as_list_slice(term)?;
    if !matches!(start, Term::Integer(0)) {
        return None;
    }
    let Term::Measure(Measure::ListLength, length_of) = stop else {
        return None;
    };
    (length_of.as_ref() == x).then_some(x)
}

/// 候補の引数の `stableInteger`（`t + 0`）のラップを一つ剥がす。
///
/// 候補の述語は引数に `t + 0` を置くので、候補自身の項から契機を集めるときに
/// ラップを剥がしておかないと、同じ葉を無限に作ってしまう。
fn unwrap_stable_integer(term: &Term) -> &Term {
    if let Term::Add(inner, zero) = term
        && matches!(zero.as_ref(), Term::Integer(0))
    {
        return inner.as_ref();
    }
    term
}

/// `listAt(sort, listSlice(x, a, b), i)` の形なら sort と四つの引数を返す。
fn as_list_at_slice(term: &Term) -> Option<(&Sort, &ResultData, &Term, &Term, &Term, &Term)> {
    let Term::App { head, arguments } = term else {
        return None;
    };
    if head.symbol != SymbolRef::Builtin(LogicBuiltin::ListAt) {
        return None;
    }
    let [Some(list), Some(index)] = arguments.as_slice() else {
        return None;
    };
    let Term::App {
        head: slice_head, ..
    } = list
    else {
        return None;
    };
    if slice_head.symbol != SymbolRef::Builtin(LogicBuiltin::ListSlice) {
        return None;
    }
    let (x, a, b) = as_list_slice(list)?;
    let SortSlot::Fixed(sort) = &head.sig.result else {
        return None;
    };
    let expected = list_at_sig(sort, None);
    if head.sig.arguments != expected.arguments || head.sig.result != expected.result {
        return None;
    }
    Some((sort, &head.sig.result_data, x, a, b, index))
}

/// 項の中の `listAt`・`listSlice` の適用から、対応する葉の契機を集める。
///
/// 走査は数えない判定であり、契機を作るときだけ項を複製し、契機を一つ積む。
fn scan_builtin_terms<S: ActionSink>(
    root: &Term,
    triggers: &mut Vec<Trigger>,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let mut pending = vec![root];
    while let Some(term) = pending.pop() {
        match term {
            Term::App { arguments, .. } => {
                if let Some((x, a, b)) = as_list_slice(term) {
                    if let Some(x) = whole_slice_argument(term) {
                        let x = clone_term(x, PHASE, meter)?;
                        push_trigger(
                            triggers,
                            Trigger::ListSliceWhole { arguments: vec![x] },
                            meter,
                        )?;
                    }
                    let x = clone_term(x, PHASE, meter)?;
                    let a = clone_term(unwrap_stable_integer(a), PHASE, meter)?;
                    let b = clone_term(unwrap_stable_integer(b), PHASE, meter)?;
                    push_trigger(
                        triggers,
                        Trigger::ListSliceLength {
                            arguments: vec![x, a, b],
                        },
                        meter,
                    )?;
                }
                if let Some((sort, result_data, x, a, b, index)) = as_list_at_slice(term) {
                    let x = clone_term(x, PHASE, meter)?;
                    let a = clone_term(unwrap_stable_integer(a), PHASE, meter)?;
                    let b = clone_term(unwrap_stable_integer(b), PHASE, meter)?;
                    let index = clone_term(unwrap_stable_integer(index), PHASE, meter)?;
                    push_trigger(
                        triggers,
                        Trigger::ListAtSlice {
                            sort: copy_sort(sort),
                            result_data: result_data.clone(),
                            arguments: vec![x, a, b, index],
                        },
                        meter,
                    )?;
                }
                for term in arguments.iter().rev().flatten() {
                    pending.push(term);
                }
            }
            Term::ListValue(slots) | Term::SetValue(slots) => {
                for term in slots.iter().rev().flatten() {
                    pending.push(term);
                }
            }
            Term::MapValue { keys, values } => {
                for term in values.iter().rev().chain(keys.iter().rev()).flatten() {
                    pending.push(term);
                }
            }
            Term::DataValue { fields, .. } => {
                for term in fields.iter().rev().flatten() {
                    pending.push(term);
                }
            }
            Term::Field(_, inner)
            | Term::Measure(_, inner)
            | Term::Neg(inner)
            | Term::Scale(_, inner) => pending.push(inner),
            Term::Add(left, right) => {
                pending.push(right);
                pending.push(left);
            }
            Term::Var(_)
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
        }
    }
    Ok(())
}

/// 原子述語の中の項から新しい記号の契機を集める。負の `obsEq list` の目標が
/// 全体の部分リストと元のリストの等しさなら、その契機も足す。
fn scan_atom_builtin_terms<S: ActionSink>(
    atom: &Pred,
    negative: bool,
    triggers: &mut Vec<Trigger>,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let mut pending = vec![atom];
    while let Some(pred) = pending.pop() {
        match pred {
            Pred::And(left, right) | Pred::Or(left, right) => {
                pending.push(right);
                pending.push(left);
            }
            Pred::Not(argument) => pending.push(argument),
            Pred::Eq(left, right)
            | Pred::Le(left, right)
            | Pred::Lt(left, right)
            | Pred::ObsEq(_, left, right)
            | Pred::Compare { left, right, .. } => {
                scan_builtin_terms(left, triggers, meter)?;
                scan_builtin_terms(right, triggers, meter)?;
            }
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => {
                scan_builtin_terms(value, triggers, meter)?;
            }
            Pred::True | Pred::False => {}
        }
    }
    if negative && let Pred::ObsEq(Sort::List, left, right) = atom {
        let whole = whole_slice_argument(left)
            .filter(|x| *x == right)
            .or_else(|| whole_slice_argument(right).filter(|x| *x == left));
        if let Some(x) = whole {
            let x = clone_term(x, PHASE, meter)?;
            let trigger = Trigger::ListSliceWhole { arguments: vec![x] };
            if !triggers.contains(&trigger) {
                push_trigger(triggers, trigger, meter)?;
            }
        }
    }
    if let Pred::ObsEq(Sort::List, left, right) = atom
        && (schema::list_slice_shape_data(left, right)
            || schema::list_obs_eq_closed_data(left, right, PHASE, meter)?)
    {
        let left = clone_term(left, PHASE, meter)?;
        let right = clone_term(right, PHASE, meter)?;
        push_trigger(
            triggers,
            Trigger::ListObsEqClosed {
                arguments: vec![left, right],
            },
            meter,
        )?;
    }
    Ok(())
}

/// 鍵の表に、その文字列の項の文字数の鍵があるか。
fn has_character_count_key<S: ActionSink>(
    keys: &SearchKeys,
    text: &Term,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    let width = keys.table().len();
    for index in 0..width {
        let Some(key) = keys.table().get(index) else {
            continue;
        };
        if let Term::Measure(Measure::StringCharacters, argument) = key
            && term_eq(argument, text, PHASE, meter)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// 鍵の表に、その文字列の項のバイト数の鍵があるか。
fn has_byte_count_key<S: ActionSink>(
    keys: &SearchKeys,
    text: &Term,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    let width = keys.table().len();
    for index in 0..width {
        let Some(key) = keys.table().get(index) else {
            continue;
        };
        if let Term::Measure(Measure::StringBytes, argument) = key
            && term_eq(argument, text, PHASE, meter)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// その文字列の項の文字数だけを含む線形式の事実があるか。
fn has_character_length_fact<S: ActionSink>(
    branch: &Branch<'_>,
    arena: &NnfArena,
    keys: &SearchKeys,
    text: &Term,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    let count = u32::try_from(branch.fact_len()).map_err(|_| ProofStop::Malformed)?;
    for position in 0..count {
        let fact = branch.fact(position).ok_or(ProofStop::Malformed)?;
        let Some(NnfNode::Linear(linear)) = arena.get(fact) else {
            continue;
        };
        let mut has = false;
        let mut only = true;
        for (index, coefficient) in linear.coefficients.iter().enumerate() {
            if *coefficient == 0 {
                continue;
            }
            has = true;
            let Ok(index) = u32::try_from(index) else {
                only = false;
                break;
            };
            let Some(key) = keys.table().get(index) else {
                only = false;
                break;
            };
            let matches = matches!(
                key,
                Term::Measure(Measure::StringCharacters, argument)
                    if term_eq(argument, text, PHASE, meter)?
            );
            if !matches {
                only = false;
                break;
            }
        }
        if has && only {
            return Ok(true);
        }
    }
    Ok(false)
}

/// 正規表現と文字列の事実から、正規表現・文字の範囲・移送の契機を集める。
///
/// 正規表現の事実を含む枝でだけ呼び、他の照会の数えを変えない。
fn collect_regex_triggers<S: ActionSink>(
    branch: &Branch<'_>,
    arena: &NnfArena,
    keys: &SearchKeys,
    literals: &[u32],
    decided: &[bool],
    triggers: &mut Vec<Trigger>,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let mut entries: Vec<(u32, &Pred, bool)> = Vec::new();
    for (index, &fact) in literals.iter().enumerate() {
        if is_decided(decided, index) {
            continue;
        }
        let (atom, negative) = literal_at(branch, arena, fact, meter)?;
        entries.push((fact, atom, negative));
    }
    let mut match_entries: Vec<(u32, &Pred, bool)> = Vec::new();
    let mut pattern_entries: Vec<(u32, &Pred, bool)> = Vec::new();
    let mut characters_entries: Vec<(u32, &Pred, bool)> = Vec::new();
    let mut string_equalities: Vec<(u32, &Term, &Term)> = Vec::new();
    for &(fact, atom, negative) in &entries {
        if regex_match_atom_signed(atom).is_some() {
            match_entries.push((fact, atom, negative));
        } else if regex_pattern_atom_signed(atom).is_some() {
            pattern_entries.push((fact, atom, negative));
        } else if matches!(atom, Pred::CharactersIn { .. }) {
            characters_entries.push((fact, atom, negative));
        }
        if !negative
            && let Pred::Compare {
                sort: Sort::String,
                op: Comparison::Eq,
                left,
                right,
            } = atom
        {
            string_equalities.push((fact, left, right));
        }
    }
    for &(fact, atom, negative) in &match_entries {
        if !negative
            && let Some((text, _, internal, form)) = regex_match_atom_signed_form(atom)
            && internal
            && form == RegexCompareForm::EqTrue
            && (has_byte_count_key(keys, text, meter)?
                || (has_character_count_key(keys, text, meter)?
                    && has_character_length_fact(branch, arena, keys, text, meter)?))
        {
            push_trigger(triggers, Trigger::RegexMatch { fact }, meter)?;
        }
    }
    for &(fact, atom, negative) in &match_entries {
        if negative {
            continue;
        }
        let Some((text, pattern_term, _, form)) = regex_match_atom_signed_form(atom) else {
            continue;
        };
        if form != RegexCompareForm::EqTrue || !matches!(pattern_term, Term::String(_)) {
            continue;
        }
        if !has_byte_count_key(keys, text, meter)? {
            continue;
        }
        let mut has_positive = false;
        for &(_, chars_atom, chars_negative) in &characters_entries {
            if chars_negative {
                continue;
            }
            let Pred::CharactersIn {
                text: chars_text, ..
            } = chars_atom
            else {
                continue;
            };
            if term_eq(text, chars_text, PHASE, meter)? {
                has_positive = true;
                break;
            }
        }
        if !has_positive {
            push_trigger(
                triggers,
                Trigger::RegexCharsForBytes { match_fact: fact },
                meter,
            )?;
        }
    }
    // 否定の原子の三つの形を正準の形へ移す。
    for &(fact, atom, negative) in match_entries.iter().chain(pattern_entries.iter()) {
        let form = regex_match_atom_signed_form(atom)
            .map(|(_, _, _, form)| form)
            .or_else(|| regex_pattern_atom_signed_form(atom).map(|(_, _, form)| form));
        let swapped_equality = !negative
            && matches!(
                atom,
                Pred::Compare {
                    left: Term::Boolean(_),
                    right: Term::App { .. },
                    op: Comparison::Eq,
                    ..
                }
            );
        if swapped_equality {
            push_trigger(triggers, Trigger::ScalarEqSymm { fact }, meter)?;
        }
        match form {
            Some(RegexCompareForm::EqFalse) => {
                if negative {
                    push_trigger(triggers, Trigger::BooleanExhaust { fact }, meter)?;
                } else {
                    push_trigger(triggers, Trigger::BooleanApart { fact }, meter)?;
                }
            }
            Some(RegexCompareForm::NeTrue) => {
                push_trigger(triggers, Trigger::CompareComplement { fact }, meter)?;
            }
            Some(RegexCompareForm::EqTrue) | None => {}
        }
    }
    // 正の一致の原子と負の正しさの原子の対。
    for &(match_fact, match_atom, match_negative) in &match_entries {
        if match_negative {
            continue;
        }
        let Some((_, pattern_term, internal, form)) = regex_match_atom_signed_form(match_atom)
        else {
            continue;
        };
        if !internal || form != RegexCompareForm::EqTrue {
            continue;
        }
        for &(pattern_fact, pattern_atom, pattern_negative) in &pattern_entries {
            let Some((pattern_term2, internal2, _)) = regex_pattern_atom_signed_form(pattern_atom)
            else {
                continue;
            };
            if effective_positive(internal2, pattern_negative) {
                continue;
            }
            if term_eq(pattern_term, pattern_term2, PHASE, meter)? {
                push_trigger(
                    triggers,
                    Trigger::RegexPatternOfMatch {
                        match_fact,
                        pattern_fact,
                    },
                    meter,
                )?;
            }
        }
    }
    let literal_matches: Vec<(u32, &Pred, bool)> = match_entries
        .iter()
        .copied()
        .filter(|(_, atom, _)| {
            regex_match_atom_signed(atom)
                .is_some_and(|(_, pattern, _)| matches!(pattern, Term::String(_)))
        })
        .collect();
    let mut used = vec![false; literal_matches.len()];
    for index in 0..literal_matches.len() {
        if *used.get(index).ok_or(ProofStop::Malformed)? {
            continue;
        }
        let Some((_, first_atom, _)) = literal_matches.get(index).copied() else {
            return Err(ProofStop::Malformed);
        };
        let Some((first_text, _, _)) = regex_match_atom_signed(first_atom) else {
            continue;
        };
        let mut positive = Vec::new();
        let mut negative = Vec::new();
        for (other_index, &(fact, atom, negative_sign)) in literal_matches.iter().enumerate() {
            if *used.get(other_index).ok_or(ProofStop::Malformed)? {
                continue;
            }
            let Some((text, _, internal)) = regex_match_atom_signed(atom) else {
                continue;
            };
            if !term_eq(first_text, text, PHASE, meter)? {
                continue;
            }
            *used.get_mut(other_index).ok_or(ProofStop::Malformed)? = true;
            if effective_positive(internal, negative_sign) {
                positive.push(fact);
            } else {
                negative.push(fact);
            }
        }
        if !negative.is_empty() || positive.len() >= 2 {
            push_trigger(triggers, Trigger::RegexUnsat { positive, negative }, meter)?;
        }
    }
    for &(match_fact, match_atom, match_negative) in &match_entries {
        if match_negative {
            continue;
        }
        let Some((text, pattern_term, internal, form)) = regex_match_atom_signed_form(match_atom)
        else {
            continue;
        };
        if !internal || form != RegexCompareForm::EqTrue || !matches!(pattern_term, Term::String(_))
        {
            continue;
        }
        for &(chars_fact, chars_atom, chars_negative) in &characters_entries {
            if !chars_negative {
                continue;
            }
            let Pred::CharactersIn {
                text: chars_text, ..
            } = chars_atom
            else {
                continue;
            };
            if term_eq(text, chars_text, PHASE, meter)? {
                push_trigger(
                    triggers,
                    Trigger::RegexChars {
                        match_fact,
                        chars_fact,
                    },
                    meter,
                )?;
            }
        }
    }
    for &(equality_fact, left, right) in &string_equalities {
        // 移送の節は byte 数と文字数の等号も前提に持つ。枝に無ければ、節を足しても
        // 前提の否定の枝が閉じないので契機にしない。
        if !string_measures_equal(branch, arena, keys, left, right, meter)? {
            continue;
        }
        for &(regex_fact, atom, negative) in match_entries.iter().chain(pattern_entries.iter()) {
            if let Some((text, pattern, _, form)) = regex_match_atom_signed_form(atom) {
                if form != RegexCompareForm::EqTrue {
                    continue;
                }
                let text_left = term_eq(text, left, PHASE, meter)?;
                let text_right = if text_left {
                    false
                } else {
                    term_eq(text, right, PHASE, meter)?
                };
                if text_left || text_right {
                    let y = if text_left { right } else { left };
                    if !match_fact_at(&match_entries, y, pattern, negative, meter)? {
                        push_trigger(
                            triggers,
                            Trigger::RegexFieldTransfer {
                                equality: equality_fact,
                                regex: regex_fact,
                                position: TransferPosition::Subject,
                            },
                            meter,
                        )?;
                    }
                }
                let pattern_left = term_eq(pattern, left, PHASE, meter)?;
                let pattern_right = if pattern_left {
                    false
                } else {
                    term_eq(pattern, right, PHASE, meter)?
                };
                if pattern_left || pattern_right {
                    let y = if pattern_left { right } else { left };
                    if !match_fact_at(&match_entries, text, y, negative, meter)? {
                        push_trigger(
                            triggers,
                            Trigger::RegexFieldTransfer {
                                equality: equality_fact,
                                regex: regex_fact,
                                position: TransferPosition::Pattern,
                            },
                            meter,
                        )?;
                    }
                }
            } else if let Some((pattern, _, form)) = regex_pattern_atom_signed_form(atom) {
                if form != RegexCompareForm::EqTrue {
                    continue;
                }
                let pattern_left = term_eq(pattern, left, PHASE, meter)?;
                let pattern_right = if pattern_left {
                    false
                } else {
                    term_eq(pattern, right, PHASE, meter)?
                };
                if pattern_left || pattern_right {
                    let y = if pattern_left { right } else { left };
                    if !pattern_fact_at(&pattern_entries, y, negative, meter)? {
                        push_trigger(
                            triggers,
                            Trigger::RegexFieldTransfer {
                                equality: equality_fact,
                                regex: regex_fact,
                                position: TransferPosition::Pattern,
                            },
                            meter,
                        )?;
                    }
                }
            }
        }
    }
    Ok(())
}

/// 二つの文字列の byte 数の等号と文字数の等号が、両向きの線形式の事実として
/// 枝にあるか。
fn string_measures_equal<S: ActionSink>(
    branch: &Branch<'_>,
    arena: &NnfArena,
    keys: &SearchKeys,
    left: &Term,
    right: &Term,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    for measure in [Measure::StringBytes, Measure::StringCharacters] {
        let left = clone_term(left, PHASE, meter)?;
        let right = clone_term(right, PHASE, meter)?;
        let difference = Term::Add(
            Box::new(Term::Measure(measure.clone(), Box::new(left))),
            Box::new(Term::Neg(Box::new(Term::Measure(measure, Box::new(right))))),
        );
        let Some((coefficients, constant)) = linearize(keys.table(), &difference, PHASE, meter)?
        else {
            return Ok(false);
        };
        if !has_linear_equality(branch, arena, &coefficients, constant, meter)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `coefficients・鍵 + constant = 0` の両向きの不等式が枝の事実にあるか。
///
/// 事実の係数の列は、その事実を作った時点の鍵の数で終わる。後の鍵の係数は 0 と読む。
fn has_linear_equality<S: ActionSink>(
    branch: &Branch<'_>,
    arena: &NnfArena,
    coefficients: &[i128],
    constant: i128,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    let (mut upper, mut lower) = (false, false);
    let count = u32::try_from(branch.fact_len()).map_err(|_| ProofStop::Malformed)?;
    for position in 0..count {
        meter.work(PHASE, Operation::Node)?;
        let fact = branch.fact(position).ok_or(ProofStop::Malformed)?;
        let Some(NnfNode::Linear(linear)) = arena.get(fact) else {
            continue;
        };
        let (mut same, mut opposite) = (
            constant.checked_neg() == Some(linear.bound),
            constant == linear.bound,
        );
        for (index, &expected) in coefficients.iter().enumerate() {
            if !same && !opposite {
                break;
            }
            meter.work(PHASE, Operation::CompareWord)?;
            let actual = linear.coefficients.get(index).copied().unwrap_or(0);
            same = same && actual == expected;
            opposite = opposite && expected.checked_neg() == Some(actual);
        }
        upper = upper || same;
        lower = lower || opposite;
        if upper && lower {
            return Ok(true);
        }
    }
    Ok(false)
}

/// 枝の `regexMatch` の原子に、対象 `text`・パターン `pattern`・符号 `negative` の
/// 正準の形の事実があるか。
fn match_fact_at<S: ActionSink>(
    entries: &[(u32, &Pred, bool)],
    text: &Term,
    pattern: &Term,
    negative: bool,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    for &(_, atom, other_negative) in entries {
        if other_negative != negative {
            continue;
        }
        let Some((other_text, other_pattern, _, form)) = regex_match_atom_signed_form(atom) else {
            continue;
        };
        if form != RegexCompareForm::EqTrue {
            continue;
        }
        if term_eq(other_text, text, PHASE, meter)?
            && term_eq(other_pattern, pattern, PHASE, meter)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// 枝の `regexPattern` の原子に、パターン `pattern`・符号 `negative` の
/// 正準の形の事実があるか。
fn pattern_fact_at<S: ActionSink>(
    entries: &[(u32, &Pred, bool)],
    pattern: &Term,
    negative: bool,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    for &(_, atom, other_negative) in entries {
        if other_negative != negative {
            continue;
        }
        let Some((other_pattern, _, form)) = regex_pattern_atom_signed_form(atom) else {
            continue;
        };
        if form != RegexCompareForm::EqTrue {
            continue;
        }
        if term_eq(other_pattern, pattern, PHASE, meter)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn collect_triggers_base<S: ActionSink>(
    branch: &Branch<'_>,
    arena: &NnfArena,
    keys: &SearchKeys,
    applied: &[Wrapper],
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Trigger>, ProofStop> {
    let mut literals = Vec::new();
    let mut linear_triggers = Vec::new();
    let count = u32::try_from(branch.fact_len()).map_err(|_| ProofStop::Malformed)?;
    let mut position: u32 = 0;
    while position < count {
        let fact = branch.fact(position).ok_or(ProofStop::Malformed)?;
        meter.work(PHASE, Operation::Node)?;
        match arena.get(fact) {
            Some(NnfNode::Linear(linear)) => {
                for (index, coefficient) in linear.coefficients.iter().enumerate() {
                    meter.work(PHASE, Operation::CompareWord)?;
                    if *coefficient == 0 {
                        continue;
                    }
                    let key = u32::try_from(index).map_err(|_| ProofStop::Malformed)?;
                    let Some(key_term) = keys.table().get(key) else {
                        continue;
                    };
                    if div_mod_key(key_term).is_some() {
                        push_trigger(&mut linear_triggers, Trigger::DivMod { key }, meter)?;
                    }
                    scan_builtin_terms(key_term, &mut linear_triggers, meter)?;
                    let Some(Term::Measure(measure, argument)) = keys.table().get(key) else {
                        continue;
                    };
                    // 空のリストの値は従来どおり閉じた葉で長さ 0 を足す。空でないリストの値は
                    // 要素の値によらない位置の数を `listValueLength` の葉で足す。非負性より
                    // 強い事実なので、非負性の契機より先に試す。
                    match (measure, argument.as_ref()) {
                        (Measure::ListLength, Term::ListValue(items)) if items.is_empty() => {
                            push_trigger(
                                &mut linear_triggers,
                                Trigger::EmptyListLength { key },
                                meter,
                            )?;
                        }
                        (Measure::ListLength, Term::ListValue(_)) => {
                            push_trigger(
                                &mut linear_triggers,
                                Trigger::ListValueLength { key },
                                meter,
                            )?;
                        }
                        _ => {}
                    }
                    push_trigger(
                        &mut linear_triggers,
                        Trigger::MeasureNonnegative { key },
                        meter,
                    )?;
                    if matches!(measure, Measure::CharacterCode) {
                        push_trigger(
                            &mut linear_triggers,
                            Trigger::CharacterCodeRange { key },
                            meter,
                        )?;
                    }
                }
            }
            Some(NnfNode::Literal { .. }) => {
                meter.work(PHASE, Operation::Element)?;
                literals.push(position);
            }
            Some(NnfNode::Truth)
            | Some(NnfNode::Falsity)
            | Some(NnfNode::And(..))
            | Some(NnfNode::Or(..))
            | None => return Err(ProofStop::Malformed),
        }
        position = position.checked_add(1).ok_or(ProofStop::Malformed)?;
    }

    let mut triggers = Vec::new();
    // 値が決まった literal。閉じて真の正の literal と閉じて偽の負の literal は
    // 既に決まった事実であり、他の補題の契機や項に使っても新しいことを言わない。
    // これらは `Closed` の契機だけに使い、他の契機からは外す
    // （設計書 01-12「Core calculus formalization with refinements」）。
    let mut decided = vec![false; literals.len()];
    let mut has_regex_facts = false;
    let mut positive_characters: Vec<(usize, &Pred)> = Vec::new();
    // 閉じた述語。負の原子が閉じて真なら `atom` を葉にして `closeAtom` の対に
    // する。正の原子が閉じて偽なら `Not(atom)` を葉にする。真の literal の葉は
    // 枝を閉じないので足さない。
    for (index, &fact) in literals.iter().enumerate() {
        let (atom, negative) = literal_at(branch, arena, fact, meter)?;
        if regex_match_atom_signed(atom).is_some() || regex_pattern_atom_signed(atom).is_some() {
            has_regex_facts = true;
        }
        if !negative && matches!(atom, Pred::CharactersIn { .. }) {
            positive_characters.push((index, atom));
        }
        scan_atom_builtin_terms(atom, negative, &mut linear_triggers, meter)?;
        if closed_true(atom, PHASE, meter)? {
            if let Some(slot) = decided.get_mut(index) {
                *slot = true;
            }
            if negative {
                push_trigger(
                    &mut triggers,
                    Trigger::Closed {
                        fact,
                        negated: false,
                    },
                    meter,
                )?;
            }
        } else {
            let negated = Pred::Not(Box::new(clone_pred(atom, PHASE, meter)?));
            meter.work(PHASE, Operation::Element)?;
            if closed_true(&negated, PHASE, meter)? {
                if let Some(slot) = decided.get_mut(index) {
                    *slot = true;
                }
                if !negative {
                    push_trigger(
                        &mut triggers,
                        Trigger::Closed {
                            fact,
                            negated: true,
                        },
                        meter,
                    )?;
                }
            }
        }
    }
    if has_regex_facts {
        collect_regex_triggers(
            branch,
            arena,
            keys,
            &literals,
            &decided,
            &mut triggers,
            meter,
        )?;
    }
    for &(index, atom) in &positive_characters {
        if is_decided(&decided, index) {
            continue;
        }
        let Pred::CharactersIn { text, .. } = atom else {
            continue;
        };
        if !has_byte_count_key(keys, text, meter)? {
            continue;
        }
        let Some(&fact) = literals.get(index) else {
            return Err(ProofStop::Malformed);
        };
        push_trigger(&mut triggers, Trigger::CharactersBytes { fact }, meter)?;
    }
    // 線形式の鍵。measure の鍵ごとに、非負性と符号位置の範囲の葉を足す。
    triggers.extend(linear_triggers);

    // Character の比較。`characterCompare` の前件は正の比較の原子なので、否定の literal は
    // 契機にしない（否定の literal は `compareComplement` の契機になる）。
    for (index, &fact) in literals.iter().enumerate() {
        if is_decided(&decided, index) {
            continue;
        }
        let (atom, negative) = literal_at(branch, arena, fact, meter)?;
        if !negative
            && matches!(
                atom,
                Pred::Compare {
                    sort: Sort::Character,
                    ..
                }
            )
        {
            push_trigger(&mut triggers, Trigger::CharacterCompare { fact }, meter)?;
        }
    }
    // Boolean の等号。`booleanApart` の前件は正の等号の原子なので、否定の literal は
    // 契機にしない。
    for (index, &fact) in literals.iter().enumerate() {
        if is_decided(&decided, index) {
            continue;
        }
        let (atom, negative) = literal_at(branch, arena, fact, meter)?;
        if !negative
            && !is_regex_atom(atom)
            && matches!(
                atom,
                Pred::Compare {
                    sort: Sort::Boolean,
                    op: Comparison::Eq,
                    ..
                }
            )
        {
            push_trigger(&mut triggers, Trigger::BooleanApart { fact }, meter)?;
        }
    }
    // 比較の否定。
    for (index, &fact) in literals.iter().enumerate() {
        if is_decided(&decided, index) {
            continue;
        }
        let (atom, negative) = literal_at(branch, arena, fact, meter)?;
        if negative && !is_regex_atom(atom) && matches!(atom, Pred::Compare { .. }) {
            push_trigger(&mut triggers, Trigger::CompareComplement { fact }, meter)?;
        }
    }
    // 同じ項の charactersIn の対。`charactersSubset` の候補は前件の原子が正で、後件の原子が
    // 否定の literal として事実にあるときだけ枝を閉じる。両方が正の対は、後件が
    // 既に事実にあり、葉が新しい事実を増やさないので契機にしない。
    for (first_index, &first) in literals.iter().enumerate() {
        if is_decided(&decided, first_index) {
            continue;
        }
        for (second_index, &second) in literals.iter().enumerate() {
            if first_index == second_index || is_decided(&decided, second_index) {
                continue;
            }
            let (first_atom, first_negative) = literal_at(branch, arena, first, meter)?;
            let (second_atom, second_negative) = literal_at(branch, arena, second, meter)?;
            if first_negative || !second_negative {
                continue;
            }
            let (
                Pred::CharactersIn {
                    text: first_text, ..
                },
                Pred::CharactersIn {
                    text: second_text, ..
                },
            ) = (first_atom, second_atom)
            else {
                continue;
            };
            if term_eq(first_text, second_text, PHASE, meter)? {
                push_trigger(
                    &mut triggers,
                    Trigger::CharactersSubset { first, second },
                    meter,
                )?;
            }
        }
    }
    // 同じ項の constructorIs の対。`constructorApart` の前件は正の原子なので、否定の literal は
    // 契機にしない。
    for (first_index, &first) in literals.iter().enumerate() {
        if is_decided(&decided, first_index) {
            continue;
        }
        for (second_index, &second) in literals.iter().enumerate() {
            if second_index <= first_index || is_decided(&decided, second_index) {
                continue;
            }
            let (first_atom, first_negative) = literal_at(branch, arena, first, meter)?;
            let (second_atom, second_negative) = literal_at(branch, arena, second, meter)?;
            if first_negative || second_negative {
                continue;
            }
            let (
                Pred::ConstructorIs {
                    value: first_value, ..
                },
                Pred::ConstructorIs {
                    value: second_value,
                    ..
                },
            ) = (first_atom, second_atom)
            else {
                continue;
            };
            if term_eq(first_value, second_value, PHASE, meter)? {
                push_trigger(
                    &mut triggers,
                    Trigger::ConstructorApart { first, second },
                    meter,
                )?;
            }
        }
    }
    // つながる二つの compare の対。値の決まった literal だけを全ての対から外すと、
    // その literal を前件にする推移の葉が作れない（`x < 1 ∧ 1 < 2 ⊢ x < 2`）。
    // 片方だけが値の決まった literal の対は推移の前件になりうるので許し、両方が
    // 値の決まった対は外す。
    for (first_index, &first) in literals.iter().enumerate() {
        for (second_index, &second) in literals.iter().enumerate() {
            if first_index == second_index
                || (is_decided(&decided, first_index) && is_decided(&decided, second_index))
            {
                continue;
            }
            let (first_atom, first_negative) = literal_at(branch, arena, first, meter)?;
            let (second_atom, second_negative) = literal_at(branch, arena, second, meter)?;
            if first_negative || second_negative {
                continue;
            }
            let (
                Pred::Compare {
                    sort: first_sort,
                    right: middle,
                    ..
                },
                Pred::Compare {
                    sort: second_sort,
                    left: second_left,
                    ..
                },
            ) = (first_atom, second_atom)
            else {
                continue;
            };
            if first_sort == second_sort && term_eq(middle, second_left, PHASE, meter)? {
                push_trigger(&mut triggers, Trigger::ScalarOrder { first, second }, meter)?;
            }
        }
    }
    // 一つの正の compare eq の原子。`scalarOrder` の対称の葉は、次のどれかのときに足す。
    //
    // - 枝に `b == a` の原子（どちらの符号でも）が現れる。対称の葉は、その原子の
    //   否定が事実にあるときか、それを前件にする別の葉があるときに閉じる。
    // - 対称の結論 `b == a` が別の正の等号と推移の対になる（左辺が `a` の正の
    //   等号か、右辺が `b` の正の等号がある）。前件の向きが揃わない推移は、
    //   対称を先に足して初めて推移の対になる。
    // - `¬(a == a)` か `¬(b == b)` が事実にある。対称と推移で反射的な結論を作り、
    //   その否定と `closeAtom` の対で枝を閉じる。
    for (index, &fact) in literals.iter().enumerate() {
        if is_decided(&decided, index) {
            continue;
        }
        let (atom, negative) = literal_at(branch, arena, fact, meter)?;
        let Pred::Compare {
            sort,
            op: Comparison::Eq,
            ..
        } = atom
        else {
            continue;
        };
        if !negative
            && scalar_equality_sort(sort)
            && symmetry_trigger_is_useful(branch, arena, &literals, fact, atom, meter)?
        {
            push_trigger(&mut triggers, Trigger::ScalarEqSymm { fact }, meter)?;
        }
    }
    // Float の分類と比較。分類ごとに、同じ幅で値が左辺にある比較を一つ選ぶ。
    // 否定の分類は、その分類の候補（`floatPartition` を含む）を足す契機にする。
    // 同じ値と幅の `floatCompareClass` の葉が既にこの枝にあるときは、分割の選言を重ねない。
    let mut float_compares = Vec::new();
    for (index, &fact) in literals.iter().enumerate() {
        if is_decided(&decided, index) {
            continue;
        }
        let (atom, _) = literal_at(branch, arena, fact, meter)?;
        if matches!(
            atom,
            Pred::Compare {
                sort: Sort::Float64 | Sort::Float32,
                ..
            }
        ) {
            meter.work(PHASE, Operation::Element)?;
            float_compares.push(fact);
        }
    }
    for (index, &class_fact) in literals.iter().enumerate() {
        if is_decided(&decided, index) {
            continue;
        }
        let (class_atom, class_negative) = literal_at(branch, arena, class_fact, meter)?;
        let Pred::FloatClass { width, value, .. } = class_atom else {
            continue;
        };
        if class_negative && float_leaf_applied(applied, width, value, meter)? {
            continue;
        }
        let mut paired = None;
        for &compare_fact in &float_compares {
            let (compare_atom, _) = literal_at(branch, arena, compare_fact, meter)?;
            let Pred::Compare { sort, left, .. } = compare_atom else {
                continue;
            };
            let same_width = match width {
                FloatWidth::Binary32 => matches!(sort, Sort::Float32),
                FloatWidth::Binary64 => matches!(sort, Sort::Float64),
            };
            if !same_width {
                continue;
            }
            // 値が右辺にある比較は、候補の原子 `compare(値, …)` と一致しないので
            // 対にしない。
            if term_eq(left, value, PHASE, meter)? {
                paired = Some(compare_fact);
                break;
            }
        }
        match paired {
            Some(compare_fact) => {
                push_trigger(
                    &mut triggers,
                    Trigger::FloatCompareClass {
                        class: class_fact,
                        compare: Some(compare_fact),
                    },
                    meter,
                )?;
            }
            None => {
                push_trigger(
                    &mut triggers,
                    Trigger::FloatCompareClass {
                        class: class_fact,
                        compare: None,
                    },
                    meter,
                )?;
            }
        }
    }
    // 比較だけの契機は作らない。`floatCompareClass` の候補の前件は分類の原子であり、分類の原子が
    // 事実に無い枝では、足した葉の含意の前件が満たされない。
    Ok(triggers)
}

/// 項のどこかに、受け手が構成子の値の射影（射影を重ねた形を含む）があるか。
/// 数えない判定であり、見つければ直ちに終わる。
fn term_has_constructed_field(term: &Term) -> bool {
    fn receiver_is_constructed(term: &Term) -> bool {
        match term {
            Term::DataValue { .. } => true,
            Term::Field(_, inner) => receiver_is_constructed(inner),
            Term::Var(_)
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_)
            | Term::ListValue(_)
            | Term::SetValue(_)
            | Term::MapValue { .. }
            | Term::Measure(..)
            | Term::Add(..)
            | Term::Neg(_)
            | Term::Scale(..)
            | Term::App { .. } => false,
        }
    }
    match term {
        Term::Field(_, receiver) => {
            receiver_is_constructed(receiver) || term_has_constructed_field(receiver)
        }
        Term::Var(_)
        | Term::Integer(_)
        | Term::Character(_)
        | Term::Float64(_)
        | Term::Float32(_)
        | Term::Decimal { .. }
        | Term::Boolean(_)
        | Term::Unit
        | Term::String(_)
        | Term::BytesValue(_)
        | Term::TargetValue(_) => false,
        Term::DataValue { fields, .. } => fields.iter().flatten().any(term_has_constructed_field),
        Term::ListValue(slots)
        | Term::SetValue(slots)
        | Term::App {
            arguments: slots, ..
        } => slots.iter().flatten().any(term_has_constructed_field),
        Term::MapValue { keys, values } => keys
            .iter()
            .flatten()
            .chain(values.iter().flatten())
            .any(term_has_constructed_field),
        Term::Measure(_, argument) | Term::Neg(argument) | Term::Scale(_, argument) => {
            term_has_constructed_field(argument)
        }
        Term::Add(left, right) => {
            term_has_constructed_field(left) || term_has_constructed_field(right)
        }
    }
}

/// 述語のどこかに `dataEq` の原子か構成子への射影があるか。数えない判定である。
fn pred_opens_improved_collection(pred: &Pred) -> bool {
    match pred {
        Pred::ObsEq(Sort::Data, ..) => true,
        Pred::True | Pred::False => false,
        Pred::Eq(left, right)
        | Pred::Le(left, right)
        | Pred::Lt(left, right)
        | Pred::ObsEq(_, left, right)
        | Pred::Compare { left, right, .. } => {
            term_has_constructed_field(left) || term_has_constructed_field(right)
        }
        Pred::FloatClass { value, .. }
        | Pred::DecimalRepresented(value)
        | Pred::CharactersIn { text: value, .. }
        | Pred::Member { value, .. }
        | Pred::ConstructorIs { value, .. } => term_has_constructed_field(value),
        Pred::And(left, right) | Pred::Or(left, right) => {
            pred_opens_improved_collection(left) || pred_opens_improved_collection(right)
        }
        Pred::Not(argument) => pred_opens_improved_collection(argument),
    }
}

/// 枝が改善した収集の入口を開くか。枝の事実に `dataEq` の原子（正負を問わない）が
/// あるか、受け手が構成子の値の射影があるか（線形の鍵を含む）。数えない判定であり、
/// 見つければ直ちに終わる。直後の数える収集と同じ枝を走査するだけであり、
/// 新しい数えは足さない。
fn branch_opens_improved_collection(
    branch: &Branch<'_>,
    arena: &NnfArena,
    keys: &SearchKeys,
) -> bool {
    let count = branch.fact_len();
    for position in 0..count {
        let Ok(position_u32) = u32::try_from(position) else {
            continue;
        };
        let Some(fact) = branch.fact(position_u32) else {
            continue;
        };
        match arena.get(fact) {
            Some(NnfNode::Literal { atom, .. }) => {
                if pred_opens_improved_collection(atom) {
                    return true;
                }
            }
            Some(NnfNode::Linear(linear)) => {
                for (index, coefficient) in linear.coefficients.iter().enumerate() {
                    if *coefficient == 0 {
                        continue;
                    }
                    let Ok(key) = u32::try_from(index) else {
                        continue;
                    };
                    let Some(key_term) = keys.table().get(key) else {
                        continue;
                    };
                    if term_has_constructed_field(key_term) {
                        return true;
                    }
                }
            }
            _ => {}
        }
    }
    false
}

/// 枝の事実から、葉の契機を集める。`dataEq` のある照会は改善した形で集め、それ以外は
/// 基準の形で集める（設計書 02-05「Implication decision procedure」）。
/// 照会に `dataEq` があるかは、照会の組み立てで数えた走査の結果を鍵の表の
/// `optimized` の印に持つ（前提の連言の葉に `dataEq` があるか）が、欄の関係の
/// 前提では `dataEq` が選言の内側にあり、その枝で初めて事実になる。また
/// 受け手が構成子の値の射影は、`dataEq` の事実が無くても構成値の射影の葉で
/// 閉じる。このため入口は印に加えて、枝のこれらの判定でも開く。受け手が
/// 変数などの欄の射影だけを含む照会は改善の対象にせず、基準の順序と数えを保つ。
fn collect_triggers_dispatch<S: ActionSink>(
    branch: &Branch<'_>,
    arena: &NnfArena,
    keys: &SearchKeys,
    applied: &[Wrapper],
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Trigger>, ProofStop> {
    if keys.optimized() || branch_opens_improved_collection(branch, arena, keys) {
        collect_triggers_optimized(branch, arena, keys, applied, meter)
    } else {
        collect_triggers_base(branch, arena, keys, applied, meter)
    }
}

fn collect_triggers_optimized<S: ActionSink>(
    branch: &Branch<'_>,
    arena: &NnfArena,
    keys: &SearchKeys,
    applied: &[Wrapper],
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Trigger>, ProofStop> {
    let mut literals = Vec::new();
    let mut linear_triggers = Vec::new();
    let mut field_keys = Vec::new();
    let count = u32::try_from(branch.fact_len()).map_err(|_| ProofStop::Malformed)?;
    let mut position: u32 = 0;
    while position < count {
        let fact = branch.fact(position).ok_or(ProofStop::Malformed)?;
        meter.work(PHASE, Operation::Node)?;
        match arena.get(fact) {
            Some(NnfNode::Linear(linear)) => {
                for (index, coefficient) in linear.coefficients.iter().enumerate() {
                    meter.work(PHASE, Operation::CompareWord)?;
                    if *coefficient == 0 {
                        continue;
                    }
                    let key = u32::try_from(index).map_err(|_| ProofStop::Malformed)?;
                    let Some(key_term) = keys.table().get(key) else {
                        continue;
                    };
                    if div_mod_key(key_term).is_some() {
                        push_trigger(&mut linear_triggers, Trigger::DivMod { key }, meter)?;
                    }
                    scan_builtin_terms(key_term, &mut linear_triggers, meter)?;
                    if matches!(key_term, Term::Field(..) | Term::DataValue { .. })
                        || matches!(
                            key_term,
                            Term::Measure(_, argument)
                                if matches!(
                                    argument.as_ref(),
                                    Term::Field(..) | Term::DataValue { .. }
                                )
                        )
                    {
                        field_keys.push(key);
                    }
                    let Some(Term::Measure(measure, argument)) = Some(key_term) else {
                        continue;
                    };
                    // 空のリストの値は従来どおり閉じた葉で長さ 0 を足す。空でないリストの値は
                    // 要素の値によらない位置の数を `listValueLength` の葉で足す。非負性より
                    // 強い事実なので、非負性の契機より先に試す。
                    match (measure, argument.as_ref()) {
                        (Measure::ListLength, Term::ListValue(items)) if items.is_empty() => {
                            push_trigger(
                                &mut linear_triggers,
                                Trigger::EmptyListLength { key },
                                meter,
                            )?;
                        }
                        (Measure::ListLength, Term::ListValue(_)) => {
                            push_trigger(
                                &mut linear_triggers,
                                Trigger::ListValueLength { key },
                                meter,
                            )?;
                        }
                        _ => {}
                    }
                    push_trigger(
                        &mut linear_triggers,
                        Trigger::MeasureNonnegative { key },
                        meter,
                    )?;
                    if matches!(measure, Measure::CharacterCode) {
                        push_trigger(
                            &mut linear_triggers,
                            Trigger::CharacterCodeRange { key },
                            meter,
                        )?;
                    }
                }
            }
            Some(NnfNode::Literal { .. }) => {
                meter.work(PHASE, Operation::Element)?;
                literals.push(position);
            }
            Some(NnfNode::Truth)
            | Some(NnfNode::Falsity)
            | Some(NnfNode::And(..))
            | Some(NnfNode::Or(..))
            | None => return Err(ProofStop::Malformed),
        }
        position = position.checked_add(1).ok_or(ProofStop::Malformed)?;
    }

    let mut triggers = Vec::new();
    // 値が決まった literal。閉じて真の正の literal と閉じて偽の負の literal は
    // 既に決まった事実であり、他の補題の契機や項に使っても新しいことを言わない。
    // これらは `Closed` の契機だけに使い、他の契機からは外す
    // （設計書 01-12「Core calculus formalization with refinements」）。
    let mut decided = vec![false; literals.len()];
    let mut has_regex_facts = false;
    // 原子の写しを一度だけ作り、後の契機の走査で使い回す。原子の種類ごとの
    // 桶（bucket）もここで作り、対の走査は同じ種類の組だけに限る。
    let mut literal_atoms: Vec<(&Pred, bool)> = Vec::new();
    let mut characters_facts: Vec<usize> = Vec::new();
    let mut constructor_facts: Vec<usize> = Vec::new();
    let mut compare_facts: Vec<usize> = Vec::new();
    let mut float_class_facts: Vec<usize> = Vec::new();
    // 閉じた述語。負の原子が閉じて真なら `atom` を葉にして `closeAtom` の対に
    // する。正の原子が閉じて偽なら `Not(atom)` を葉にする。真の literal の葉は
    // 枝を閉じないので足さない。
    for (index, &fact) in literals.iter().enumerate() {
        let (atom, negative) = literal_at(branch, arena, fact, meter)?;
        if regex_match_atom_signed(atom).is_some() || regex_pattern_atom_signed(atom).is_some() {
            has_regex_facts = true;
        }
        literal_atoms.push((atom, negative));
        scan_atom_builtin_terms(atom, negative, &mut linear_triggers, meter)?;
        match atom {
            Pred::CharactersIn { .. } => characters_facts.push(index),
            Pred::ConstructorIs { .. } => constructor_facts.push(index),
            Pred::Compare { .. } => compare_facts.push(index),
            Pred::FloatClass { .. } => float_class_facts.push(index),
            Pred::True
            | Pred::False
            | Pred::Eq(..)
            | Pred::Le(..)
            | Pred::Lt(..)
            | Pred::DecimalRepresented(_)
            | Pred::Member { .. }
            | Pred::ObsEq(..)
            | Pred::And(..)
            | Pred::Or(..)
            | Pred::Not(_) => {}
        }
        if closed_true(atom, PHASE, meter)? {
            if let Some(slot) = decided.get_mut(index) {
                *slot = true;
            }
            if negative {
                push_trigger(
                    &mut triggers,
                    Trigger::Closed {
                        fact,
                        negated: false,
                    },
                    meter,
                )?;
            }
        } else {
            let negated = Pred::Not(Box::new(clone_pred(atom, PHASE, meter)?));
            meter.work(PHASE, Operation::Element)?;
            if closed_true(&negated, PHASE, meter)? {
                if let Some(slot) = decided.get_mut(index) {
                    *slot = true;
                }
                if !negative {
                    push_trigger(
                        &mut triggers,
                        Trigger::Closed {
                            fact,
                            negated: true,
                        },
                        meter,
                    )?;
                }
            }
        }
    }
    if has_regex_facts {
        collect_regex_triggers(
            branch,
            arena,
            keys,
            &literals,
            &decided,
            &mut triggers,
            meter,
        )?;
    }
    for &index in &characters_facts {
        if is_decided(&decided, index) {
            continue;
        }
        let Some(&(atom, negative)) = literal_atoms.get(index) else {
            return Err(ProofStop::Malformed);
        };
        if negative {
            continue;
        }
        let Pred::CharactersIn { text, .. } = atom else {
            continue;
        };
        if !has_byte_count_key(keys, text, meter)? {
            continue;
        }
        let Some(&fact) = literals.get(index) else {
            return Err(ProofStop::Malformed);
        };
        push_trigger(&mut triggers, Trigger::CharactersBytes { fact }, meter)?;
    }
    // 線形式の鍵。measure の鍵ごとに、非負性と符号位置の範囲の葉を足す。
    triggers.extend(linear_triggers);

    // Character の比較。`characterCompare` の前件は正の比較の原子なので、否定の literal は
    // 契機にしない（否定の literal は `compareComplement` の契機になる）。
    for &index in &compare_facts {
        if is_decided(&decided, index) {
            continue;
        }
        let Some(&(atom, negative)) = literal_atoms.get(index) else {
            return Err(ProofStop::Malformed);
        };
        let Some(&fact) = literals.get(index) else {
            return Err(ProofStop::Malformed);
        };
        if !negative
            && matches!(
                atom,
                Pred::Compare {
                    sort: Sort::Character,
                    ..
                }
            )
        {
            push_trigger(&mut triggers, Trigger::CharacterCompare { fact }, meter)?;
        }
    }
    // Boolean の等号。`booleanApart` の前件は正の等号の原子なので、否定の literal は
    // 契機にしない。
    for &index in &compare_facts {
        if is_decided(&decided, index) {
            continue;
        }
        let Some(&(atom, negative)) = literal_atoms.get(index) else {
            return Err(ProofStop::Malformed);
        };
        let Some(&fact) = literals.get(index) else {
            return Err(ProofStop::Malformed);
        };
        if !negative
            && !is_regex_atom(atom)
            && matches!(
                atom,
                Pred::Compare {
                    sort: Sort::Boolean,
                    op: Comparison::Eq,
                    ..
                }
            )
        {
            push_trigger(&mut triggers, Trigger::BooleanApart { fact }, meter)?;
        }
    }
    // 比較の否定。
    for &index in &compare_facts {
        if is_decided(&decided, index) {
            continue;
        }
        let Some(&(atom, negative)) = literal_atoms.get(index) else {
            return Err(ProofStop::Malformed);
        };
        let Some(&fact) = literals.get(index) else {
            return Err(ProofStop::Malformed);
        };
        if negative && !is_regex_atom(atom) && matches!(atom, Pred::Compare { .. }) {
            push_trigger(&mut triggers, Trigger::CompareComplement { fact }, meter)?;
        }
    }
    // 同じ項の charactersIn の対。`charactersSubset` の候補は前件の原子が正で、後件の原子が
    // 否定の literal として事実にあるときだけ枝を閉じる。両方が正の対は、後件が
    // 既に事実にあり、葉が新しい事実を増やさないので契機にしない。
    for &first_index in &characters_facts {
        if is_decided(&decided, first_index) {
            continue;
        }
        let Some(&first) = literals.get(first_index) else {
            return Err(ProofStop::Malformed);
        };
        for &second_index in &characters_facts {
            if first_index == second_index || is_decided(&decided, second_index) {
                continue;
            }
            let Some(&second) = literals.get(second_index) else {
                return Err(ProofStop::Malformed);
            };
            let Some(&(first_atom, first_negative)) = literal_atoms.get(first_index) else {
                return Err(ProofStop::Malformed);
            };
            let Some(&(second_atom, second_negative)) = literal_atoms.get(second_index) else {
                return Err(ProofStop::Malformed);
            };
            if first_negative || !second_negative {
                continue;
            }
            let (
                Pred::CharactersIn {
                    text: first_text, ..
                },
                Pred::CharactersIn {
                    text: second_text, ..
                },
            ) = (first_atom, second_atom)
            else {
                continue;
            };
            if term_eq(first_text, second_text, PHASE, meter)? {
                push_trigger(
                    &mut triggers,
                    Trigger::CharactersSubset { first, second },
                    meter,
                )?;
            }
        }
    }
    // 同じ項の constructorIs の対。`constructorApart` の前件は正の原子なので、否定の literal は
    // 契機にしない。
    for &first_index in &constructor_facts {
        if is_decided(&decided, first_index) {
            continue;
        }
        let Some(&first) = literals.get(first_index) else {
            return Err(ProofStop::Malformed);
        };
        for &second_index in &constructor_facts {
            if second_index <= first_index || is_decided(&decided, second_index) {
                continue;
            }
            let Some(&second) = literals.get(second_index) else {
                return Err(ProofStop::Malformed);
            };
            let Some(&(first_atom, first_negative)) = literal_atoms.get(first_index) else {
                return Err(ProofStop::Malformed);
            };
            let Some(&(second_atom, second_negative)) = literal_atoms.get(second_index) else {
                return Err(ProofStop::Malformed);
            };
            if first_negative || second_negative {
                continue;
            }
            let (
                Pred::ConstructorIs {
                    value: first_value, ..
                },
                Pred::ConstructorIs {
                    value: second_value,
                    ..
                },
            ) = (first_atom, second_atom)
            else {
                continue;
            };
            if term_eq(first_value, second_value, PHASE, meter)? {
                push_trigger(
                    &mut triggers,
                    Trigger::ConstructorApart { first, second },
                    meter,
                )?;
            }
        }
    }
    // つながる二つの compare の対。値の決まった literal だけを全ての対から外すと、
    // その literal を前件にする推移の葉が作れない（`x < 1 ∧ 1 < 2 ⊢ x < 2`）。
    // 片方だけが値の決まった literal の対は推移の前件になりうるので許し、両方が
    // 値の決まった対は外す。
    for &first_index in &compare_facts {
        let Some(&first) = literals.get(first_index) else {
            return Err(ProofStop::Malformed);
        };
        for &second_index in &compare_facts {
            if first_index == second_index
                || (is_decided(&decided, first_index) && is_decided(&decided, second_index))
            {
                continue;
            }
            let Some(&second) = literals.get(second_index) else {
                return Err(ProofStop::Malformed);
            };
            let Some(&(first_atom, first_negative)) = literal_atoms.get(first_index) else {
                return Err(ProofStop::Malformed);
            };
            let Some(&(second_atom, second_negative)) = literal_atoms.get(second_index) else {
                return Err(ProofStop::Malformed);
            };
            if first_negative || second_negative {
                continue;
            }
            let (
                Pred::Compare {
                    sort: first_sort,
                    right: middle,
                    ..
                },
                Pred::Compare {
                    sort: second_sort,
                    left: second_left,
                    ..
                },
            ) = (first_atom, second_atom)
            else {
                continue;
            };
            if first_sort == second_sort && term_eq(middle, second_left, PHASE, meter)? {
                push_trigger(&mut triggers, Trigger::ScalarOrder { first, second }, meter)?;
            }
        }
    }
    // 一つの正の compare eq の原子。`scalarOrder` の対称の葉は、次のどれかのときに足す。
    //
    // - 枝に `b == a` の原子（どちらの符号でも）が現れる。対称の葉は、その原子の
    //   否定が事実にあるときか、それを前件にする別の葉があるときに閉じる。
    // - 対称の結論 `b == a` が別の正の等号と推移の対になる（左辺が `a` の正の
    //   等号か、右辺が `b` の正の等号がある）。前件の向きが揃わない推移は、
    //   対称を先に足して初めて推移の対になる。
    // - `¬(a == a)` か `¬(b == b)` が事実にある。対称と推移で反射的な結論を作り、
    //   その否定と `closeAtom` の対で枝を閉じる。
    for &index in &compare_facts {
        if is_decided(&decided, index) {
            continue;
        }
        let Some(&fact) = literals.get(index) else {
            return Err(ProofStop::Malformed);
        };
        let Some(&(atom, negative)) = literal_atoms.get(index) else {
            return Err(ProofStop::Malformed);
        };
        let Pred::Compare {
            sort,
            op: Comparison::Eq,
            ..
        } = atom
        else {
            continue;
        };
        if !negative
            && scalar_equality_sort(sort)
            && symmetry_trigger_is_useful(branch, arena, &literals, fact, atom, meter)?
        {
            push_trigger(&mut triggers, Trigger::ScalarEqSymm { fact }, meter)?;
        }
    }
    // Float の分類と比較。分類ごとに、同じ幅で値が左辺にある比較を一つ選ぶ。
    // 否定の分類は、その分類の候補（`floatPartition` を含む）を足す契機にする。
    // 同じ値と幅の `floatCompareClass` の葉が既にこの枝にあるときは、分割の選言を重ねない。
    let mut float_compares = Vec::new();
    for &index in &compare_facts {
        if is_decided(&decided, index) {
            continue;
        }
        let Some(&(atom, _)) = literal_atoms.get(index) else {
            return Err(ProofStop::Malformed);
        };
        if matches!(
            atom,
            Pred::Compare {
                sort: Sort::Float64 | Sort::Float32,
                ..
            }
        ) {
            meter.work(PHASE, Operation::Element)?;
            float_compares.push(index);
        }
    }
    for &index in &float_class_facts {
        if is_decided(&decided, index) {
            continue;
        }
        let Some(&class_fact) = literals.get(index) else {
            return Err(ProofStop::Malformed);
        };
        let Some(&(class_atom, class_negative)) = literal_atoms.get(index) else {
            return Err(ProofStop::Malformed);
        };
        let Pred::FloatClass { width, value, .. } = class_atom else {
            continue;
        };
        if class_negative && float_leaf_applied(applied, width, value, meter)? {
            continue;
        }
        let mut paired = None;
        for &compare_index in &float_compares {
            let Some(&compare_fact) = literals.get(compare_index) else {
                return Err(ProofStop::Malformed);
            };
            let Some(&(compare_atom, _)) = literal_atoms.get(compare_index) else {
                return Err(ProofStop::Malformed);
            };
            let Pred::Compare { sort, left, .. } = compare_atom else {
                continue;
            };
            let same_width = match width {
                FloatWidth::Binary32 => matches!(sort, Sort::Float32),
                FloatWidth::Binary64 => matches!(sort, Sort::Float64),
            };
            if !same_width {
                continue;
            }
            // 値が右辺にある比較は、候補の原子 `compare(値, …)` と一致しないので
            // 対にしない。
            if term_eq(left, value, PHASE, meter)? {
                paired = Some(compare_fact);
                break;
            }
        }
        match paired {
            Some(compare_fact) => {
                push_trigger(
                    &mut triggers,
                    Trigger::FloatCompareClass {
                        class: class_fact,
                        compare: Some(compare_fact),
                    },
                    meter,
                )?;
            }
            None => {
                push_trigger(
                    &mut triggers,
                    Trigger::FloatCompareClass {
                        class: class_fact,
                        compare: None,
                    },
                    meter,
                )?;
            }
        }
    }
    // `dataEq` の原子は合同閉包で扱う（設計書 02-05「Implication decision
    // procedure」）。正の原子の族から同値類を作り、要る対だけを鎖の葉で結ぶ。
    // 無条件に対の数だけ葉を足すと、別名の連鎖で事実が指数的に増える。
    // 構成子の列は宣言表を探索が持たないため空にし、結論の等号の原子だけを得る
    // （候補の健全性は列によらない）。鎖・欄の合同と構成値の射影の契機を先に試す。
    let mut field_triggers: Vec<Trigger> = Vec::new();
    let mut data_eq_facts: Vec<(u32, Term, Term)> = Vec::new();
    let mut data_eq_negatives: Vec<(u32, Term, Term)> = Vec::new();
    for (index, &fact) in literals.iter().enumerate() {
        if is_decided(&decided, index) {
            continue;
        }
        let Some(&(atom, negative)) = literal_atoms.get(index) else {
            return Err(ProofStop::Malformed);
        };
        let Pred::ObsEq(Sort::Data, left, right) = atom else {
            continue;
        };
        let left = clone_term(left, PHASE, meter)?;
        let right = clone_term(right, PHASE, meter)?;
        if negative {
            data_eq_negatives.push((fact, left, right));
        } else {
            data_eq_facts.push((fact, left, right));
        }
    }
    // `dataEq` の原子も構成子への射影も無い枝では、欄の項の収集を数えない
    // （基準の照会はこの段を持たないため、数えと順序を保つ）。
    let data_eq_relevant = !data_eq_facts.is_empty()
        || !data_eq_negatives.is_empty()
        || literal_atoms
            .iter()
            .any(|(atom, _)| pred_opens_improved_collection(atom))
        || field_keys.iter().any(|&key| {
            keys.table()
                .get(key)
                .is_some_and(term_has_constructed_field)
        });
    let mut field_terms: Vec<(FieldRef, Term)> = Vec::new();
    let mut data_values: Vec<Term> = Vec::new();
    if data_eq_relevant {
        for &(atom, _) in &literal_atoms {
            if pred_has_field_or_value(atom) {
                collect_field_and_data_terms(atom, &mut field_terms, &mut data_values, meter)?;
            }
        }
        // Eq の原子は線形制約になり literal には残らないため、欄の項が Eq の内側に
        // ある場合は鍵の表からも集める。集めるのは線形制約に現れた欄・構成子の鍵だけである。
        for &key in &field_keys {
            meter.work(PHASE, Operation::Element)?;
            if let Some(term) = keys.table().get(key) {
                collect_field_and_data_terms_from_term(
                    term,
                    &mut field_terms,
                    &mut data_values,
                    meter,
                )?;
            }
        }
    }
    // 合同閉包の項の集合を作る。正の事実にだけ辺を張り、否定の原子・欄の受け手・
    // 構成子の値は項として登録するだけである。登録は項の hash の索引で行い、
    // 構造の一致は同じ hash の候補だけに確かめる。
    let mut nodes: Vec<Term> = Vec::new();
    let mut node_index: std::collections::HashMap<u64, Vec<usize>> =
        std::collections::HashMap::new();
    let mut fact_edges: Vec<(u32, usize, usize)> = Vec::new();
    for (fact, left, right) in &data_eq_facts {
        let left_node = data_eq_node_index_hashed(&mut nodes, &mut node_index, left, meter)?;
        let right_node = data_eq_node_index_hashed(&mut nodes, &mut node_index, right, meter)?;
        fact_edges.push((*fact, left_node, right_node));
    }
    let mut negative_nodes: Vec<(u32, usize, usize)> = Vec::new();
    for (fact, left, right) in &data_eq_negatives {
        let left_node = data_eq_node_index_hashed(&mut nodes, &mut node_index, left, meter)?;
        let right_node = data_eq_node_index_hashed(&mut nodes, &mut node_index, right, meter)?;
        negative_nodes.push((*fact, left_node, right_node));
    }
    let mut receiver_nodes: Vec<usize> = Vec::new();
    for (_, receiver) in &field_terms {
        receiver_nodes.push(data_eq_node_index_hashed(
            &mut nodes,
            &mut node_index,
            receiver,
            meter,
        )?);
    }
    let mut value_nodes: Vec<usize> = Vec::new();
    for value in &data_values {
        value_nodes.push(data_eq_node_index_hashed(
            &mut nodes,
            &mut node_index,
            value,
            meter,
        )?);
    }
    // 反射と閉じた場合の契機。正の事実に加えて、否定の原子にも当てる。否定の原子が
    // 同じ項どうしなら反射の葉で、両辺が閉じ深い見方が等しければ閉じた場合の葉で
    // 正の原子を導いて枝を閉じる（正の事実が無くても示せる）。
    for (fact, left, right) in data_eq_facts.iter().chain(data_eq_negatives.iter()) {
        if term_eq(left, right, PHASE, meter)? {
            push_trigger(&mut triggers, Trigger::DataEqRefl { fact: *fact }, meter)?;
        } else if !term_contains_var(left)
            && !term_contains_var(right)
            && !left.has_app()
            && !right.has_app()
            && term_is_closed(left, PHASE, meter)?
            && term_is_closed(right, PHASE, meter)?
            && matches!(
                (data_see_in(left, None, PHASE, meter)?, data_see_in(right, None, PHASE, meter)?),
                (Some(left_seen), Some(right_seen)) if left_seen == right_seen
            )
        {
            push_trigger(&mut triggers, Trigger::DataEqClosed { fact: *fact }, meter)?;
        }
    }
    // 正の辺の隣接表と連結成分を作る。成分が同値類であり、成分の代表は、
    // 構成子の値があればそれを、無ければ最も小さい位置の項とする。
    let mut adjacency: Vec<Vec<(usize, u32)>> = Vec::new();
    for _ in 0..nodes.len() {
        meter.work(PHASE, Operation::Element)?;
        adjacency.push(Vec::new());
    }
    for &(edge_fact, edge_left, edge_right) in &fact_edges {
        meter.work(PHASE, Operation::Node)?;
        if let Some(neighbours) = adjacency.get_mut(edge_left) {
            neighbours.push((edge_right, edge_fact));
        }
        meter.work(PHASE, Operation::Node)?;
        if let Some(neighbours) = adjacency.get_mut(edge_right) {
            neighbours.push((edge_left, edge_fact));
        }
    }
    let mut component: Vec<Option<usize>> = vec![None; nodes.len()];
    let mut bfs_parent: Vec<Option<(usize, u32)>> = Vec::new();
    for _ in 0..nodes.len() {
        meter.work(PHASE, Operation::Element)?;
        bfs_parent.push(None);
    }
    for start in 0..nodes.len() {
        meter.work(PHASE, Operation::Node)?;
        if component.get(start).is_some_and(Option::is_some) {
            continue;
        }
        // 成分を幅優先に辿り、親と親への辺の事実を記録する。代表はこの走査の後に決め、
        // 代表が始点でなければ代表から辿り直す。
        let mut members: Vec<usize> = Vec::new();
        let mut queue: Vec<usize> = vec![start];
        let mut visited: Vec<bool> = vec![false; nodes.len()];
        if let Some(slot) = visited.get_mut(start) {
            *slot = true;
        }
        let mut head = 0usize;
        while head < queue.len() {
            let Some(&current) = queue.get(head) else {
                return Err(ProofStop::Malformed);
            };
            head = head.saturating_add(1);
            members.push(current);
            if let Some(neighbours) = adjacency.get(current) {
                for &(neighbour, edge_fact) in neighbours {
                    meter.work(PHASE, Operation::Node)?;
                    if visited.get(neighbour).copied().unwrap_or(false) {
                        continue;
                    }
                    if let Some(slot) = visited.get_mut(neighbour) {
                        *slot = true;
                    }
                    meter.work(PHASE, Operation::Element)?;
                    if let Some(slot) = bfs_parent.get_mut(neighbour) {
                        *slot = Some((current, edge_fact));
                    }
                    queue.push(neighbour);
                }
            }
        }
        // 代表を選ぶ。構成子の値があれば最も小さい位置のそれを、無ければ最小の項を。
        let mut rep = start;
        for &member in &members {
            meter.work(PHASE, Operation::Node)?;
            if member < rep {
                rep = member;
            }
        }
        for &value_node in &value_nodes {
            meter.work(PHASE, Operation::Node)?;
            if members.contains(&value_node) {
                rep = value_node;
                break;
            }
        }
        for &member in &members {
            meter.work(PHASE, Operation::Element)?;
            if let Some(slot) = component.get_mut(member) {
                *slot = Some(rep);
            }
        }
        if rep != start {
            // 代表から辿り直し、親の向きを代表根に合わせる。
            meter.work(PHASE, Operation::Element)?;
            if let Some(slot) = bfs_parent.get_mut(rep) {
                *slot = None;
            }
            let mut queue: Vec<usize> = vec![rep];
            let mut visited: Vec<bool> = vec![false; nodes.len()];
            if let Some(slot) = visited.get_mut(rep) {
                *slot = true;
            }
            let mut head = 0usize;
            while head < queue.len() {
                let Some(&current) = queue.get(head) else {
                    return Err(ProofStop::Malformed);
                };
                head = head.saturating_add(1);
                if let Some(neighbours) = adjacency.get(current) {
                    for &(neighbour, edge_fact) in neighbours {
                        meter.work(PHASE, Operation::Node)?;
                        if visited.get(neighbour).copied().unwrap_or(false) {
                            continue;
                        }
                        if let Some(slot) = visited.get_mut(neighbour) {
                            *slot = true;
                        }
                        meter.work(PHASE, Operation::Element)?;
                        if let Some(slot) = bfs_parent.get_mut(neighbour) {
                            *slot = Some((current, edge_fact));
                        }
                        queue.push(neighbour);
                    }
                }
            }
        }
    }
    // 鎖の葉を重複なく足すための記録。同じ向きの対は一度だけ足す。
    let mut chain_seen: Vec<(usize, usize)> = Vec::new();
    // 負の `dataEq` の原子が同じ類にあれば、両端をつなぐ鎖を足す。直接の事実が
    // 同じ向きで一段なら `closeAtom` で閉じるため、鎖は足さない。
    for (_, left_node, right_node) in &negative_nodes {
        if left_node == right_node {
            continue;
        }
        meter.work(PHASE, Operation::Node)?;
        if component.get(*left_node).copied().flatten()
            != component.get(*right_node).copied().flatten()
        {
            continue;
        }
        let mut direct = false;
        for (_, edge_left, edge_right) in &fact_edges {
            meter.work(PHASE, Operation::Node)?;
            if *edge_left == *left_node && *edge_right == *right_node {
                direct = true;
                break;
            }
        }
        if direct {
            continue;
        }
        let mut duplicate = false;
        for existing in &chain_seen {
            meter.work(PHASE, Operation::Node)?;
            if *existing == (*left_node, *right_node) {
                duplicate = true;
                break;
            }
        }
        if duplicate {
            continue;
        }
        let Some(references) = data_eq_chain_path(&bfs_parent, *left_node, *right_node, meter)?
        else {
            continue;
        };
        if references.is_empty() {
            continue;
        }
        meter.work(PHASE, Operation::Element)?;
        chain_seen.push((*left_node, *right_node));
        let left = nodes.get(*left_node).ok_or(ProofStop::Malformed)?;
        let right = nodes.get(*right_node).ok_or(ProofStop::Malformed)?;
        let left = clone_term(left, PHASE, meter)?;
        let right = clone_term(right, PHASE, meter)?;
        push_trigger(
            &mut field_triggers,
            Trigger::DataEqChain {
                left,
                right,
                references,
            },
            meter,
        )?;
    }
    // 欄の合同は需要で決める。射影の項を（受け手の類、欄の参照）の組にまとめ、
    // 組に受け手が二つ以上あるときか、類に合う構成子の値があるときだけ、代表への
    // 鎖と欄の合同を足す。代表は、合う構成子の値があればそれ、無ければ最も小さい
    // 受け手とする。代表が構成子の値なら、射影の葉も足す。
    struct FieldGroup {
        root: usize,
        reference: FieldRef,
        receivers: Vec<usize>,
        seen_receivers: std::collections::HashSet<usize>,
    }
    let mut groups: Vec<FieldGroup> = Vec::new();
    for (index, (reference, _)) in field_terms.iter().enumerate() {
        let Some(&receiver_node) = receiver_nodes.get(index) else {
            return Err(ProofStop::Malformed);
        };
        meter.work(PHASE, Operation::Node)?;
        let Some(root) = component.get(receiver_node).copied().flatten() else {
            return Err(ProofStop::Malformed);
        };
        let mut found: Option<usize> = None;
        for (slot, group) in groups.iter().enumerate() {
            meter.work(PHASE, Operation::Node)?;
            if group.root == root && group.reference == *reference {
                found = Some(slot);
                break;
            }
        }
        let slot = match found {
            Some(slot) => slot,
            None => {
                meter.work(PHASE, Operation::Element)?;
                groups.push(FieldGroup {
                    root,
                    reference: reference.clone(),
                    receivers: Vec::new(),
                    seen_receivers: std::collections::HashSet::new(),
                });
                groups.len().checked_sub(1).ok_or(ProofStop::Malformed)?
            }
        };
        let Some(group) = groups.get_mut(slot) else {
            return Err(ProofStop::Malformed);
        };
        meter.work(PHASE, Operation::Node)?;
        if group.seen_receivers.insert(receiver_node) {
            meter.work(PHASE, Operation::Element)?;
            group.receivers.push(receiver_node);
        }
    }
    for group in &groups {
        // 類に合う構成子の値（この欄の構成子で、この位置に値があるもの）。
        let mut matching_value: Option<usize> = None;
        for &value_node in &value_nodes {
            meter.work(PHASE, Operation::Node)?;
            if component.get(value_node).copied().flatten() != Some(group.root) {
                continue;
            }
            let Some(value_term) = nodes.get(value_node) else {
                return Err(ProofStop::Malformed);
            };
            let Term::DataValue {
                constructor: dv_constructor,
                fields,
            } = value_term
            else {
                continue;
            };
            if !constructors_equal(
                dv_constructor,
                &ConName::declared(group.reference.constructor),
                PHASE,
                meter,
            )? {
                continue;
            }
            let slot = usize::try_from(group.reference.position)
                .ok()
                .and_then(|position| fields.get(position));
            if matches!(slot, Some(Some(_))) {
                matching_value = Some(value_node);
                break;
            }
        }
        if group.receivers.len() < 2 && matching_value.is_none() {
            continue;
        }
        let rep_node = match matching_value {
            Some(value_node) => value_node,
            None => match group.receivers.iter().min().copied() {
                Some(node) => node,
                None => continue,
            },
        };
        let Some(rep_term) = nodes.get(rep_node) else {
            return Err(ProofStop::Malformed);
        };
        let rep_term = clone_term(rep_term, PHASE, meter)?;
        for &receiver_node in &group.receivers {
            if receiver_node != rep_node {
                let mut duplicate = false;
                for existing in &chain_seen {
                    meter.work(PHASE, Operation::Node)?;
                    if *existing == (receiver_node, rep_node) {
                        duplicate = true;
                        break;
                    }
                }
                if !duplicate {
                    let references =
                        data_eq_chain_path(&bfs_parent, receiver_node, rep_node, meter)?;
                    if let Some(references) = references
                        && !references.is_empty()
                    {
                        meter.work(PHASE, Operation::Element)?;
                        chain_seen.push((receiver_node, rep_node));
                        let receiver_term = nodes.get(receiver_node).ok_or(ProofStop::Malformed)?;
                        let receiver_term = clone_term(receiver_term, PHASE, meter)?;
                        push_trigger(
                            &mut field_triggers,
                            Trigger::DataEqChain {
                                left: receiver_term,
                                right: rep_term.clone(),
                                references,
                            },
                            meter,
                        )?;
                    }
                }
                let receiver_term = nodes.get(receiver_node).ok_or(ProofStop::Malformed)?;
                let receiver_term = clone_term(receiver_term, PHASE, meter)?;
                push_trigger(
                    &mut field_triggers,
                    Trigger::DataEqFieldCongr {
                        left: receiver_term,
                        right: rep_term.clone(),
                        reference: group.reference.clone(),
                    },
                    meter,
                )?;
            }
            if let Some(value_node) = matching_value {
                let Some(value_term) = nodes.get(value_node) else {
                    return Err(ProofStop::Malformed);
                };
                let Term::DataValue { fields, .. } = value_term else {
                    return Err(ProofStop::Malformed);
                };
                let slot = usize::try_from(group.reference.position)
                    .ok()
                    .and_then(|position| fields.get(position));
                let Some(Some(slot_term)) = slot else {
                    continue;
                };
                let slot_term = clone_term(slot_term, PHASE, meter)?;
                push_trigger(
                    &mut field_triggers,
                    Trigger::DataEqConstructed {
                        fact: 0,
                        reference: group.reference.clone(),
                        value: rep_term.clone(),
                        slot: slot_term,
                    },
                    meter,
                )?;
            }
        }
    }
    // 鎖・欄の合同・構成値の射影を先に試す。鎖の葉は選言を作らないので枝を
    // 増やさず、欄の合同の結論の sort が data なら次の葉の段で類が併合される。
    triggers.splice(0..0, field_triggers);
    // 比較だけの契機は作らない。`floatCompareClass` の候補の前件は分類の原子であり、分類の原子が
    // 事実に無い枝では、足した葉の含意の前件が満たされない。
    Ok(triggers)
}

/// 一つの正の `a == b` から対称の葉を足すか。
///
/// 枝に `b == a` の原子が現れるかに加えて、`b == a` が別の正の等号と推移の対に
/// なるときに、推移の結論が枝を閉じうる場合と、`¬(a == a)` か `¬(b == b)` が
/// 事実にある場合に足す。対称の葉だけでは枝を閉じない形に葉を増やさないため、
/// 条件をこの三つに限る。
fn symmetry_trigger_is_useful<S: ActionSink>(
    branch: &Branch<'_>,
    arena: &NnfArena,
    literals: &[u32],
    fact: u32,
    atom: &Pred,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    let Pred::Compare {
        sort,
        op: Comparison::Eq,
        left,
        right,
    } = atom
    else {
        return Ok(false);
    };
    for &other in literals {
        let (atom, negative) = literal_at(branch, arena, other, meter)?;
        let Pred::Compare {
            sort: other_sort,
            op: Comparison::Eq,
            left: other_left,
            right: other_right,
        } = atom
        else {
            continue;
        };
        if other_sort != sort {
            continue;
        }
        // `b == a` の原子（符号は問わない）。
        if term_eq(other_left, right, PHASE, meter)? && term_eq(other_right, left, PHASE, meter)? {
            return Ok(true);
        }
        // 別の正の等号との推移の対。推移の葉が導いた等号も事実になるので、
        // 結論が枝を閉じうるときだけ対称の葉を足す。閉じうるかは、結論の二つの端を
        // 持つ負の等号の原子があるか、結論の否定が閉じて真であるかで決める。
        if !negative && other != fact {
            let forward = term_eq(other_left, left, PHASE, meter)?;
            let backward = term_eq(other_right, right, PHASE, meter)?;
            if forward
                && transitivity_conclusion_is_useful(
                    branch,
                    arena,
                    literals,
                    sort,
                    right,
                    other_right,
                    meter,
                )?
            {
                return Ok(true);
            }
            if backward
                && transitivity_conclusion_is_useful(
                    branch, arena, literals, sort, other_left, left, meter,
                )?
            {
                return Ok(true);
            }
        }
        // 反射的な結論の否定。対称と推移で `a == a` か `b == b` を作れる。
        if negative
            && term_eq(other_left, other_right, PHASE, meter)?
            && (term_eq(other_left, left, PHASE, meter)?
                || term_eq(other_left, right, PHASE, meter)?)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// 推移の結論 `first == second` が枝を閉じうるか。
///
/// 同じ sort の負の等号の原子が、二つの端を向きを問わず持つか、結論の否定が
/// 閉じて真であれば閉じうる。走査は事実を一つ読むごとに数え、結論の述語の複製も
/// 数える。閉じない結論のために、対称と推移の閉包まで葉を増やさないための条件で
/// ある（設計書 01-12「Core calculus formalization with refinements」の `scalarOrder`）。
fn transitivity_conclusion_is_useful<S: ActionSink>(
    branch: &Branch<'_>,
    arena: &NnfArena,
    literals: &[u32],
    sort: &Sort,
    first: &Term,
    second: &Term,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    for &other in literals {
        let (atom, negative) = literal_at(branch, arena, other, meter)?;
        if !negative {
            continue;
        }
        let Pred::Compare {
            sort: other_sort,
            op: Comparison::Eq,
            left: other_left,
            right: other_right,
        } = atom
        else {
            continue;
        };
        if other_sort != sort {
            continue;
        }
        let same_direction = term_eq(other_left, first, PHASE, meter)?
            && term_eq(other_right, second, PHASE, meter)?;
        let reverse_direction = term_eq(other_left, second, PHASE, meter)?
            && term_eq(other_right, first, PHASE, meter)?;
        if same_direction || reverse_direction {
            return Ok(true);
        }
    }
    let left = clone_term(first, PHASE, meter)?;
    let right = clone_term(second, PHASE, meter)?;
    meter.work(PHASE, Operation::Element)?;
    let conclusion = Pred::Compare {
        sort: copy_sort(sort),
        op: Comparison::Eq,
        left,
        right,
    };
    meter.work(PHASE, Operation::Element)?;
    closed_true(&Pred::Not(Box::new(conclusion)), PHASE, meter)
}

/// `Sort` を写す。`Sort` は種類と番号だけの enum なので、写しは定数時間である。
fn copy_sort(sort: &Sort) -> Sort {
    match sort {
        Sort::Integer => Sort::Integer,
        Sort::Character => Sort::Character,
        Sort::Float64 => Sort::Float64,
        Sort::Float32 => Sort::Float32,
        Sort::Decimal => Sort::Decimal,
        Sort::Boolean => Sort::Boolean,
        Sort::Unit => Sort::Unit,
        Sort::String => Sort::String,
        Sort::List => Sort::List,
        Sort::Bytes => Sort::Bytes,
        Sort::Map => Sort::Map,
        Sort::Set => Sort::Set,
        Sort::Data => Sort::Data,
        Sort::Target(kind) => Sort::Target(*kind),
    }
}

/// 同じ値と幅の `floatCompareClass` の葉が、この枝の遷移に既にあるか。
///
/// 否定の分類の literal の契機を、分割の値と幅ごとに一度だけにする。`floatCompareClass` の葉の
/// 述語は、分割する値の分類に加えて、比較の相手の分類（`finite(b)` など）も
/// 前件に含む。述語のどこかに同じ幅の分類があれば適用済みとすると、別の値を
/// 対象にした葉でも適用済みになる。そこで葉の第一引数（分割の値）が `value` と
/// 構造で等しい葉だけを照らす。`applied` を一歩ずつ読み、第一引数の比較ごとに
/// `Operation::Node` を数える（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
fn float_leaf_applied<S: ActionSink>(
    applied: &[Wrapper],
    width: &FloatWidth,
    value: &Term,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    for wrapper in applied {
        meter.work(PHASE, Operation::Node)?;
        let Wrapper::Builtin(leaf) = wrapper else {
            continue;
        };
        if lemma_tag(&leaf.lemma) != LemmaKind::FloatCompareClass.tag() {
            continue;
        }
        let Some(first) = leaf.arguments.first() else {
            continue;
        };
        meter.work(PHASE, Operation::Node)?;
        if !term_eq(first, value, PHASE, meter)? {
            continue;
        }
        if predicate_has_float_class(&leaf.predicate, width, value, meter)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// 述語のどこかに、同じ幅と値の `FloatClass` の原子があるか。
///
/// 連なりと `Not` は明示の積み重ねで下りる。一歩ごとに `Operation::Node` を数える。
fn predicate_has_float_class<S: ActionSink>(
    pred: &Pred,
    width: &FloatWidth,
    value: &Term,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    let mut pending = vec![pred];
    while let Some(current) = pending.pop() {
        meter.work(PHASE, Operation::Node)?;
        match current {
            Pred::And(left, right) | Pred::Or(left, right) => {
                pending.push(right);
                pending.push(left);
            }
            Pred::Not(inner) => pending.push(inner),
            Pred::FloatClass {
                width: atom_width,
                value: atom_value,
                ..
            } => {
                if atom_width == width && term_eq(atom_value, value, PHASE, meter)? {
                    return Ok(true);
                }
            }
            Pred::True
            | Pred::False
            | Pred::Eq(..)
            | Pred::Le(..)
            | Pred::Lt(..)
            | Pred::Compare { .. }
            | Pred::DecimalRepresented(..)
            | Pred::CharactersIn { .. }
            | Pred::Member { .. }
            | Pred::ConstructorIs { .. }
            | Pred::ObsEq(..) => {}
        }
    }
    Ok(false)
}

/// 合同閉包の項の列へ項を登録する。同じ項が既にあればその位置を返し、無ければ
/// 末尾へ足す。候補は項の hash で絞り、構造の一致は `term_eq` で確かめる。
fn data_eq_node_index_hashed<S: ActionSink>(
    nodes: &mut Vec<Term>,
    index: &mut std::collections::HashMap<u64, Vec<usize>>,
    term: &Term,
    meter: &mut StepMeter<'_, S>,
) -> Result<usize, ProofStop> {
    let hash = term_hash(term, PHASE, meter)?;
    if let Some(candidates) = index.get(&hash) {
        for &candidate in candidates {
            meter.work(PHASE, Operation::Node)?;
            let Some(node) = nodes.get(candidate) else {
                return Err(ProofStop::Malformed);
            };
            if term_eq(node, term, PHASE, meter)? {
                return Ok(candidate);
            }
        }
    }
    let term = clone_term(term, PHASE, meter)?;
    meter.work(PHASE, Operation::Element)?;
    nodes.push(term);
    let position = nodes.len().checked_sub(1).ok_or(ProofStop::Malformed)?;
    index.entry(hash).or_default().push(position);
    Ok(position)
}

/// 幅優先の木で、始点から終点への経路の辺の事実の位置を順に返す。
/// 経路は、始点から共通の祖先までの辺（この順）と、祖先から終点への辺（この順）からなる。
fn data_eq_chain_path<S: ActionSink>(
    parent: &[Option<(usize, u32)>],
    start: usize,
    goal: usize,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<Vec<u32>>, ProofStop> {
    if start == goal {
        return Ok(Some(Vec::new()));
    }
    // 始点から根までの辺を、始点の順に集める。
    let mut start_edges: Vec<(usize, u32)> = Vec::new();
    let mut at = start;
    loop {
        meter.work(PHASE, Operation::Node)?;
        match parent.get(at) {
            Some(Some((above, edge))) => {
                start_edges.push((at, *edge));
                at = *above;
            }
            Some(None) => break,
            None => return Err(ProofStop::Malformed),
        }
        if at == start && start_edges.is_empty() {
            break;
        }
    }
    let root = at;
    // 終点から根までの辺を集め、共通の祖先で切る。
    let mut goal_edges: Vec<(usize, u32)> = Vec::new();
    let mut at = goal;
    loop {
        meter.work(PHASE, Operation::Node)?;
        if at == root || start_edges.iter().any(|(node, _)| *node == at) || at == start {
            break;
        }
        match parent.get(at) {
            Some(Some((above, edge))) => {
                goal_edges.push((at, *edge));
                at = *above;
            }
            Some(None) => break,
            None => return Err(ProofStop::Malformed),
        }
    }
    // 共通の祖先は、始点側に現れる終点側の現在の位置である（根を含む）。
    let ancestor = at;
    let mut references: Vec<u32> = Vec::new();
    for (node, edge) in &start_edges {
        if *node == ancestor {
            break;
        }
        references.push(*edge);
    }
    if ancestor != root
        && !start_edges.iter().any(|(node, _)| *node == ancestor)
        && ancestor != start
    {
        return Ok(None);
    }
    // 終点側の辺は下向きの順に並べ直す。辺は辿るときに数えてある。
    for (_, edge) in goal_edges.iter().rev() {
        references.push(*edge);
    }
    Ok(Some(references))
}

/// 契機を一つ足す。
fn push_trigger<S: ActionSink>(
    triggers: &mut Vec<Trigger>,
    trigger: Trigger,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    meter.work(PHASE, Operation::Element)?;
    triggers.push(trigger);
    Ok(())
}
