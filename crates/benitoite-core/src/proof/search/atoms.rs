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

use super::super::builtin::schema;
use super::super::certificate::{
    BuiltinLemma, CertificateTree, PreparedLeaf, RefIx, RefutationNode,
};
use super::super::closed::closed_true;
use super::super::keys::{KeyTable, pred_linear_keys};
use super::super::nnf::{NnfArena, NnfNode, normalize};
use super::super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::super::term::{clone_pred, clone_term, pred_eq, term_eq};
use super::branch::Branch;
use crate::types::refine::{
    Comparison, ConName, FloatClass, FloatWidth, Measure, Pred, Sort, Term,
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
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
        }
    }

    /// 補題の種類の番号。葉の同一性の比較に使う（導出の等号を数えないため）。
    fn tag(self) -> u8 {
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
        }
    }
}

/// `BuiltinLemma` の種類の番号。`LemmaKind::tag` と同じ並びにする。
fn lemma_tag(lemma: &BuiltinLemma) -> u8 {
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
}

impl SearchKeys {
    /// 鍵の列から表を作る。
    pub(super) fn from_terms<S: ActionSink>(
        terms: Vec<Term>,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Self, ProofStop> {
        let table = build_table(&terms, meter)?;
        Ok(Self { terms, table })
    }

    /// 鍵の表。
    pub(super) fn table(&self) -> &KeyTable {
        &self.table
    }

    /// 鍵の列の長さ。葉を足す前の印に使う。
    pub(super) fn mark(&self) -> usize {
        self.terms.len()
    }

    /// 鍵を一つ末尾へ足す。追加の仕事を計上する。
    fn push_key<S: ActionSink>(
        &mut self,
        key: Term,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<(), ProofStop> {
        meter.work(PHASE, Operation::Element)?;
        self.terms.push(key);
        Ok(())
    }

    /// 足した鍵を戻しながら、表を作り直す。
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
        }
        self.rebuild(meter)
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
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Trigger {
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
) -> Result<Option<RefIx>, ProofStop> {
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
    Ok(None)
}

/// 枝の事実から、まだ足していない補題の葉を一つ足す。
///
/// 契機を事実の順に集め、候補を一つずつ試す。候補の正規化が通れば、その節を
/// 待ちの先頭へ足し、葉を返す。通らなければ鍵の表と配列を戻して次の候補へ進む。
/// どの候補も足せなければ `Ok(None)` を返し、呼ぶ側が開いた枝として止める。
pub(super) fn apply_leaf<'id, S: ActionSink>(
    branch: &mut Branch<'id>,
    arena: &mut NnfArena,
    keys: &mut SearchKeys,
    applied: &[Wrapper],
    meter: &mut StepMeter<'id, S>,
) -> Result<Option<PreparedLeaf>, ProofStop> {
    let triggers = collect_triggers(branch, arena, keys, applied, meter)?;
    let mut apply = Apply {
        branch,
        arena,
        keys,
        applied,
        meter,
    };
    for trigger in &triggers {
        if let Some(leaf) = apply.trigger(trigger)? {
            return Ok(Some(leaf));
        }
    }
    Ok(None)
}

/// 葉を一つ足すための、探索の状態への借用。
struct Apply<'a, 'id, S: ActionSink> {
    branch: &'a mut Branch<'id>,
    arena: &'a mut NnfArena,
    keys: &'a mut SearchKeys,
    applied: &'a [Wrapper],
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
        if self.is_applied(kind, &candidate)? {
            return Ok(None);
        }
        let key_mark = self.keys.mark();
        let arena_mark = self.arena.len();
        let mut extra = Vec::new();
        pred_linear_keys(&candidate, &mut extra, PHASE, self.meter)?;
        for key in extra {
            self.keys.push_key(key, self.meter)?;
        }
        self.keys.rebuild(self.meter)?;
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
                Ok(Some(PreparedLeaf {
                    predicate: candidate,
                    lemma: kind.into_lemma(),
                    arguments,
                    references: Vec::new(),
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
    fn is_applied(&mut self, kind: LemmaKind, candidate: &Pred) -> Result<bool, ProofStop> {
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
            | Pred::ConstructorIs { .. } => {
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

/// 枝の事実から、葉の契機を集める。
///
/// 閉じた述語を最初に置く。閉じて偽の正の literal には `Not(atom)` の葉を足すと、
/// 枝の正の原子と `closeAtom` の対になってすぐに閉じる。その後に、線形式の鍵と、
/// 補題の前件になる原子の契機を足す。
fn collect_triggers<S: ActionSink>(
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
    // 閉じた述語。負の原子が閉じて真なら `atom` を葉にして `closeAtom` の対に
    // する。正の原子が閉じて偽なら `Not(atom)` を葉にする。真の literal の葉は
    // 枝を閉じないので足さない。
    for (index, &fact) in literals.iter().enumerate() {
        let (atom, negative) = literal_at(branch, arena, fact, meter)?;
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
        if negative && matches!(atom, Pred::Compare { .. }) {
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
            | Pred::ConstructorIs { .. } => {}
        }
    }
    Ok(false)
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
