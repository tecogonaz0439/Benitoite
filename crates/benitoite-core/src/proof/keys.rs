//! 連言の分解・組み直し、線形の鍵、鍵の表と証明書の鍵
//! （設計書 01-12「Core calculus formalization with refinements」「Refinement coefficients and primitive-operation accounting」）。
//!
//! Lean の `Pred.conjuncts`・`Pred.ofConjuncts`・`Term.linearKeys`・`Pred.linearKeys`
//! （`R/Conjunction.lean`・`R/CertificateData.lean`）、`KeyTable`・`keyIndex`
//! （`R/CertificateSyntax.lean`）、`Refutation.keys`・`Certificate.extraKeys`・
//! `Certificate.keys`（`R/CertificateData.lean`）を、節の訪問と生成を数えながら行う。
//! 型検査が使う `types::refine` の数えない版は変えず、証明の段はこのモジュールを使う。
//! 数えない版を呼んでから使用数を後で足すと、実際の仕事の前に残りを確かめる契約
//! （設計書 01-12「Refinement coefficients and primitive-operation accounting」）に反するためである。
//!
//! 数の数え方は `proof::term` に合わせる。入力の節を一つ訪ねるごとに
//! `Operation::Node`、結果の節やその位置を一つ作るごとに `Operation::Element` を、
//! その仕事の直前に数える。葉の写しは `proof::term` の数える複製を使うので、写した
//! 節の訪問と生成も同じように数えられる。hash は `proof::term::term_hash` で数え、
//! 鍵の同一性は hash ではなく構造の一致（`term_eq`）で決める。可変長の連なりは
//! 再帰せず、明示の積み重ねで辿る。

use std::collections::HashMap;

use super::certificate::{
    CertIx, CertificateNode, CertificateTree, CheckFailure, Malformation, RefIx, RefutationNode,
};
use super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::term::{clone_pred, clone_term, open as open_pred, term_eq, term_hash};
use crate::types::refine::{Pred, Term};

/// 線形の鍵を求める途中の待ち。述語の連なりと項の連なりを一つの積み重ねで辿る。
enum KeyTask<'a> {
    Pred(&'a Pred),
    Term(&'a Term),
}

/// 連言の葉を、左から順に返す（Lean の `Pred.conjuncts`）。
///
/// `True` は葉にせず、`And` は左右とも葉までほどく（`Or`・`Not` は葉として残す）。
/// 葉は複製して返すので、その複製の訪問と生成も数える。`And` の右の部分木は
/// 積み重ねへ回し、連なりの長さだけ Rust のスタックを使わない。
pub fn conjuncts<S: ActionSink>(
    pred: &Pred,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let mut out = Vec::new();
    let mut pending: Vec<&Pred> = vec![pred];
    while let Some(pred) = pending.pop() {
        meter.work(phase, Operation::Node)?;
        match pred {
            Pred::True => {}
            Pred::And(left, right) => {
                pending.push(right);
                pending.push(left);
            }
            // 葉は `And`・`True` 以外の全ての構成子である。葉をそのまま返さずに
            // 複製するのは、呼び出し側が入力と結果を別に持てるようにするためである。
            Pred::False
            | Pred::Eq(..)
            | Pred::Le(..)
            | Pred::Lt(..)
            | Pred::Compare { .. }
            | Pred::FloatClass { .. }
            | Pred::DecimalRepresented(..)
            | Pred::CharactersIn { .. }
            | Pred::Member { .. }
            | Pred::ConstructorIs { .. }
            | Pred::ObsEq(..)
            | Pred::Or(..)
            | Pred::Not(..) => {
                out.push(clone_pred(pred, phase, meter)?);
            }
        }
    }
    Ok(out)
}

/// 連言の葉の並びを、右へ入れ子にした `And` へ組み直す（Lean の `Pred.ofConjuncts`）。
///
/// 空の並びは `True`、一つの葉はその葉になる。`True` もそのまま葉として扱い、
/// 落とさない（Lean の `Pred.ofConjuncts` は `True` を特別扱いしない）。組み直しは
/// 葉の並びの後ろから行い、作った `And` の節ごとに `Operation::Element` を数える。
/// 入力の `Vec` は所有権を受け取るので、葉の複製は要らない。
pub fn of_conjuncts<S: ActionSink>(
    mut preds: Vec<Pred>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let Some(mut right) = preds.pop() else {
        return Ok(Pred::True);
    };
    while let Some(left) = preds.pop() {
        meter.work(phase, Operation::Element)?;
        right = Pred::And(Box::new(left), Box::new(right));
    }
    Ok(right)
}

/// 項の線形の鍵を、左から順に `out` の末尾へ足す（Lean の `Term.linearKeys`）。
///
/// 整数は鍵を持たず、`Add`・`Neg`・`Scale` は子の鍵を並べ、他の項は項そのものを
/// 一つの鍵にする。鍵にする項は複製して足すので、その複製の訪問と生成も数える。
pub fn term_linear_keys<S: ActionSink>(
    term: &Term,
    out: &mut Vec<Term>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let mut pending = vec![KeyTask::Term(term)];
    linear_keys(&mut pending, out, phase, meter)
}

/// 述語の線形の鍵を、左から順に `out` の末尾へ足す（Lean の `Pred.linearKeys`）。
///
/// `Eq`・`Le`・`Lt` は左右の項の鍵を、`And`・`Or` は左右の述語の鍵を、`Not` は
/// 子の鍵を並べる。他の述語は鍵を持たない（`Compare` などの項も鍵にしない）。
pub fn pred_linear_keys<S: ActionSink>(
    pred: &Pred,
    out: &mut Vec<Term>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let mut pending = vec![KeyTask::Pred(pred)];
    linear_keys(&mut pending, out, phase, meter)
}

/// 線形の鍵の待ちを、左から順に処理する。
///
/// 積み重ねなので、待ちへは右の子を先に、左の子を後に積む。こうすると取り出す順が
/// Lean の `++` と同じ左から右の順になる。
fn linear_keys<S: ActionSink>(
    pending: &mut Vec<KeyTask<'_>>,
    out: &mut Vec<Term>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    while let Some(task) = pending.pop() {
        meter.work(phase, Operation::Node)?;
        match task {
            KeyTask::Pred(pred) => match pred {
                Pred::Eq(left, right) | Pred::Le(left, right) | Pred::Lt(left, right) => {
                    pending.push(KeyTask::Term(right));
                    pending.push(KeyTask::Term(left));
                }
                Pred::And(left, right) | Pred::Or(left, right) => {
                    pending.push(KeyTask::Pred(right));
                    pending.push(KeyTask::Pred(left));
                }
                Pred::Not(argument) => {
                    pending.push(KeyTask::Pred(argument));
                }
                // 残りの構成子は Lean の `Pred.linearKeys` の `_ => []` と同じく
                // 鍵を持たない。`Compare` などの項も鍵にしない。
                Pred::True
                | Pred::False
                | Pred::Compare { .. }
                | Pred::FloatClass { .. }
                | Pred::DecimalRepresented(..)
                | Pred::CharactersIn { .. }
                | Pred::Member { .. }
                | Pred::ConstructorIs { .. }
                | Pred::ObsEq(..) => {}
            },
            KeyTask::Term(term) => match term {
                Term::Integer(_) => {}
                Term::Add(left, right) => {
                    pending.push(KeyTask::Term(right));
                    pending.push(KeyTask::Term(left));
                }
                Term::Neg(argument) | Term::Scale(_, argument) => {
                    pending.push(KeyTask::Term(argument));
                }
                // 残りの構成子は項そのものを一つの鍵にする（Lean の `t => [t]`）。
                // `Field`・`Measure` の子は鍵にせず、項全体を鍵にする。
                Term::Var(..)
                | Term::Character(..)
                | Term::Float64(..)
                | Term::Float32(..)
                | Term::Decimal { .. }
                | Term::Boolean(..)
                | Term::Unit
                | Term::String(..)
                | Term::ListValue(..)
                | Term::BytesValue(..)
                | Term::MapValue { .. }
                | Term::SetValue(..)
                | Term::DataValue { .. }
                | Term::TargetValue(..)
                | Term::Field(..)
                | Term::Measure(..)
                | Term::App { .. } => {
                    out.push(clone_term(term, phase, meter)?);
                }
            },
        }
    }
    Ok(())
}

/// 線形の鍵の列。Lean の `KeyTable` は項の列そのものだが、処理系では hash で
/// 候補を絞る表として持つ。`index` は hash から `keys` の位置への対応であり、
/// 同じ hash の位置は足した順に並ぶ。同一性は hash ではなく構造の一致で決める。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct KeyTable {
    keys: Vec<Term>,
    index: HashMap<u64, Vec<u32>>,
}

impl KeyTable {
    /// 鍵の列から表を作る（Lean の `KeyTable` の値そのものに当たる）。
    ///
    /// 鍵を一つ取るごとに、その hash を `term_hash` で数え、`keys` の位置と
    /// `index` の候補の位置を `Operation::Element` としてその仕事の直前に数える。
    /// 表は結果として残るので、鍵の予約は持たない。
    pub fn from_keys<S: ActionSink>(
        keys: Vec<Term>,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Self, ProofStop> {
        if u32::try_from(keys.len()).is_err() {
            return Err(ProofStop::Malformed);
        }
        let mut table = Self::default();
        for key in keys {
            let hash = term_hash(&key, phase, meter)?;
            let Ok(position) = u32::try_from(table.keys.len()) else {
                return Err(ProofStop::Malformed);
            };
            // 鍵そのものの位置と、hash から引く候補の位置を一つずつ作る。
            meter.work(phase, Operation::Element)?;
            meter.work(phase, Operation::Element)?;
            table.keys.push(key);
            table.index.entry(hash).or_default().push(position);
        }
        Ok(table)
    }

    /// 鍵を一つ末尾へ足す。`from_keys` の一要素分の仕事（hash と二つの生成）を数える。
    pub fn push_key<S: ActionSink>(
        &mut self,
        key: Term,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<(), ProofStop> {
        let hash = term_hash(&key, phase, meter)?;
        let position = u32::try_from(self.keys.len()).map_err(|_| ProofStop::Malformed)?;
        meter.work(phase, Operation::Element)?;
        meter.work(phase, Operation::Element)?;
        self.keys.push(key);
        self.index.entry(hash).or_default().push(position);
        Ok(())
    }

    /// 末尾の鍵を取り除く。hash の候補の列からその位置を外す。
    pub fn pop_last<S: ActionSink>(
        &mut self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<(), ProofStop> {
        let Some(key) = self.keys.pop() else {
            return Err(ProofStop::Malformed);
        };
        let position = u32::try_from(self.keys.len()).map_err(|_| ProofStop::Malformed)?;
        let hash = term_hash(&key, phase, meter)?;
        meter.work(phase, Operation::Element)?;
        let mut empty = false;
        if let Some(list) = self.index.get_mut(&hash) {
            let mut index = 0;
            while index < list.len() {
                meter.work(phase, Operation::CompareWord)?;
                match list.get(index) {
                    Some(&candidate) if candidate == position => {
                        list.remove(index);
                    }
                    Some(_) => {
                        index = index.saturating_add(1);
                    }
                    None => break,
                }
            }
            empty = list.is_empty();
        }
        if empty {
            self.index.remove(&hash);
        }
        Ok(())
    }

    /// 鍵の数。O(1) の読み出しなので計上しない。
    pub fn len(&self) -> u32 {
        // `from_keys` が `u32` に収まることを確かめてから作るので、普段は失敗しない。
        // 万一のときは、読み出しの契約を破らずに上限を返す。
        u32::try_from(self.keys.len()).unwrap_or(u32::MAX)
    }

    /// 鍵が無いか。O(1) の読み出しなので計上しない（`len` の対）。
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// 位置から鍵を引く。O(1) の読み出しなので計上しない。
    pub fn get(&self, index: u32) -> Option<&Term> {
        usize::try_from(index)
            .ok()
            .and_then(|index| self.keys.get(index))
    }

    /// `keyIndex`: 構造が一致する最初の位置を返す。未登録の項は `None`。
    ///
    /// 問い合わせの hash を数え、同じ hash の候補だけを構造の一致で確かめる。
    /// 候補は `from_keys` が足した順（位置の昇順）に並ぶので、最初に一致した候補が
    /// Lean の `keyIndex` の最初の一致になる。hash の一致だけで位置を返さない。
    pub fn lookup<S: ActionSink>(
        &self,
        term: &Term,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Option<u32>, ProofStop> {
        let hash = term_hash(term, phase, meter)?;
        let Some(candidates) = self.index.get(&hash) else {
            return Ok(None);
        };
        for &candidate in candidates {
            // 候補を一つ読む仕事。構造の一致の仕事は `term_eq` が数える。
            meter.work(phase, Operation::Node)?;
            let Some(key) = self.get(candidate) else {
                // 表の位置が範囲外なら、表が壊れている。言語の規則の失敗ではない。
                return Err(ProofStop::Malformed);
            };
            if term_eq(key, term, phase, meter)? {
                return Ok(Some(candidate));
            }
        }
        Ok(None)
    }

    /// 同じ項を持つ、より前の位置への写像を作る。
    ///
    /// 位置 `i` について、`i` より前で構造が一致する最初の位置を返す。無ければ
    /// `None`。hash で候補を絞り、同じ hash の候補だけを構造の一致で確かめる。
    /// 位置の対を全て比べる代わりに、この写像を一度作って写す。
    pub(crate) fn earlier_duplicates<S: ActionSink>(
        &self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Vec<Option<u32>>, ProofStop> {
        let mut duplicates: Vec<Option<u32>> = Vec::new();
        for _ in &self.keys {
            meter.work(phase, Operation::Element)?;
            duplicates.push(None);
        }
        let mut position: usize = 1;
        while position < self.keys.len() {
            let key = self.keys.get(position).ok_or(ProofStop::Malformed)?;
            let hash = term_hash(key, phase, meter)?;
            let Some(candidates) = self.index.get(&hash) else {
                position = position.checked_add(1).ok_or(ProofStop::Malformed)?;
                continue;
            };
            for &candidate in candidates {
                let Ok(candidate_position) = usize::try_from(candidate) else {
                    return Err(ProofStop::Malformed);
                };
                if candidate_position >= position {
                    break;
                }
                // 候補を一つ読む仕事。構造の一致の仕事は `term_eq` が数える。
                meter.work(phase, Operation::Node)?;
                let Some(other) = self.get(candidate) else {
                    return Err(ProofStop::Malformed);
                };
                if term_eq(other, key, phase, meter)? {
                    let slot = duplicates.get_mut(position).ok_or(ProofStop::Malformed)?;
                    *slot = Some(candidate);
                    break;
                }
            }
            position = position.checked_add(1).ok_or(ProofStop::Malformed)?;
        }
        Ok(duplicates)
    }
}

/// 計上の停止を検査の失敗へ写す。`CheckFailure::Stopped` には
/// `ProofStop::Malformed` を入れない（署名の第7節）。鍵の数を `u32` で持てない
/// など、計上器と表の不変条件が破れた場合は、鍵の番号が範囲外として断る。
fn checked_stop(stop: ProofStop) -> CheckFailure {
    match stop {
        ProofStop::StepsExhausted | ProofStop::CoefficientRepresentation => {
            CheckFailure::Stopped(stop)
        }
        ProofStop::Malformed => CheckFailure::Malformed(Malformation::KeyOutOfRange),
    }
}

/// 鍵の列を作る途中の待ち。証明書・反証の節を左から順に訪ねる。
enum CertificateKeyTask<'a> {
    Certificate(CertIx),
    Refutation(RefIx),
    /// 述語そのものの線形の鍵（`Leaf`・`Builtin` の葉）。
    PredicateKeys(&'a Pred),
    /// `Pred.open` の像の線形の鍵。`Substitute` の左の項、右の項の順に使う。
    OpenedKeys {
        predicate: &'a Pred,
        term: &'a Term,
    },
}

/// `Certificate.keys premise goal c`。前提の鍵、結論の鍵、証明書の追加の鍵を
/// この順につなぐ（Lean の `Certificate.keys` と同じく重複を残す）。
///
/// 証明書の根が無ければ `MissingRoot`、配列をまたぐ参照が範囲外なら
/// `CrossReferenceOutOfRange` で断る。計上の停止は `Stopped` で返す。
pub fn certificate_keys<S: ActionSink>(
    premise: &Pred,
    goal: &Pred,
    certificate: &CertificateTree,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<KeyTable, CheckFailure> {
    let Some(root) = certificate.root() else {
        return Err(CheckFailure::Malformed(Malformation::MissingRoot));
    };
    let mut keys = Vec::new();
    pred_linear_keys(premise, &mut keys, phase, meter).map_err(checked_stop)?;
    pred_linear_keys(goal, &mut keys, phase, meter).map_err(checked_stop)?;
    walk_keys(
        certificate,
        CertificateKeyTask::Certificate(root),
        &mut keys,
        phase,
        meter,
    )?;
    KeyTable::from_keys(keys, phase, meter).map_err(checked_stop)
}

/// `Refutation.keys`。反証の根から枝を左から順に辿り、鍵を `out` の末尾へ足す。
///
/// 根が範囲外なら `CrossReferenceOutOfRange` で断る。計上の停止は `Stopped` で返す。
pub fn refutation_keys<S: ActionSink>(
    tree: &CertificateTree,
    root: RefIx,
    out: &mut Vec<Term>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), CheckFailure> {
    walk_keys(
        tree,
        CertificateKeyTask::Refutation(root),
        out,
        phase,
        meter,
    )
}

/// 証明書と反証の節を、左から順に明示の積み重ねで訪ねる。
///
/// `Certificate.extraKeys`・`Refutation.keys` の `++` の順を保つため、右の子を先に、
/// 左の子を後に積む。節を一つ訪ねるごとに `Operation::Node` を数え、鍵の節は
/// `pred_linear_keys` が、`Substitute` の `Pred.open` の像は `proof::term::open` と
/// `pred_linear_keys` が数える。
fn walk_keys<'a, S: ActionSink>(
    tree: &'a CertificateTree,
    start: CertificateKeyTask<'a>,
    out: &mut Vec<Term>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), CheckFailure> {
    let mut pending = vec![start];
    while let Some(task) = pending.pop() {
        match task {
            CertificateKeyTask::PredicateKeys(predicate) => {
                pred_linear_keys(predicate, out, phase, meter).map_err(checked_stop)?;
            }
            CertificateKeyTask::OpenedKeys { predicate, term } => {
                let opened = open_pred(predicate, term, phase, meter).map_err(checked_stop)?;
                pred_linear_keys(&opened, out, phase, meter).map_err(checked_stop)?;
            }
            CertificateKeyTask::Certificate(index) => {
                meter.work(phase, Operation::Node).map_err(checked_stop)?;
                let Some(node) = tree.certificate(index) else {
                    return Err(CheckFailure::Malformed(
                        Malformation::CrossReferenceOutOfRange,
                    ));
                };
                match node {
                    CertificateNode::Use(_) => {}
                    CertificateNode::Leaf(leaf) => {
                        pending.push(CertificateKeyTask::PredicateKeys(&leaf.predicate));
                    }
                    CertificateNode::Substitute {
                        predicate,
                        left,
                        right,
                        proof,
                        ..
                    } => {
                        pending.push(CertificateKeyTask::Certificate(*proof));
                        pending.push(CertificateKeyTask::OpenedKeys {
                            predicate,
                            term: right,
                        });
                        pending.push(CertificateKeyTask::OpenedKeys {
                            predicate,
                            term: left,
                        });
                    }
                    CertificateNode::Consume(next) | CertificateNode::Discard(next) => {
                        pending.push(CertificateKeyTask::Certificate(*next));
                    }
                    CertificateNode::Cases(left, right) => {
                        pending.push(CertificateKeyTask::Certificate(*right));
                        pending.push(CertificateKeyTask::Certificate(*left));
                    }
                    CertificateNode::Refute(reference) => {
                        pending.push(CertificateKeyTask::Refutation(*reference));
                    }
                }
            }
            CertificateKeyTask::Refutation(index) => {
                meter.work(phase, Operation::Node).map_err(checked_stop)?;
                let Some(node) = tree.refutation(index) else {
                    return Err(CheckFailure::Malformed(
                        Malformation::CrossReferenceOutOfRange,
                    ));
                };
                match node {
                    RefutationNode::Consume(next)
                    | RefutationNode::Derive(_, next)
                    | RefutationNode::DiscardTodo(next)
                    | RefutationNode::DiscardFact(_, next) => {
                        pending.push(CertificateKeyTask::Refutation(*next));
                    }
                    RefutationNode::Cases(left, right)
                    | RefutationNode::Split { left, right, .. } => {
                        pending.push(CertificateKeyTask::Refutation(*right));
                        pending.push(CertificateKeyTask::Refutation(*left));
                    }
                    RefutationNode::Builtin(leaf, next) => {
                        // `l.predicate.linearKeys ++ c.keys` の順にする。
                        pending.push(CertificateKeyTask::Refutation(*next));
                        pending.push(CertificateKeyTask::PredicateKeys(&leaf.predicate));
                    }
                    RefutationNode::CloseLinear(_) | RefutationNode::CloseAtom { .. } => {}
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    // 連言の分解・組み直しと線形の鍵が Lean の定義と同じ並びになることを確かめる。
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::base::BindingId;
    use crate::proof::certificate::{
        BuiltinLemma, CertificateNode, CertificateTree, EqIx, EqNode, EqualityMode, Linear,
        LinearStep, PreparedLeaf,
    };
    use crate::proof::nnf::{NnfArena, nnf_to_pred, normalize};
    use crate::proof::steps::{NoRecord, StepUsage, with_meter};
    use crate::types::refine::{FieldRef, Measure, TermVar};

    const PHASE: Phase = Phase::CheckCertificate;

    fn var(index: u32) -> Term {
        Term::Var(TermVar::Bound(index))
    }

    fn int(value: i128) -> Term {
        Term::Integer(value)
    }

    fn add(left: Term, right: Term) -> Term {
        Term::Add(Box::new(left), Box::new(right))
    }

    fn neg(term: Term) -> Term {
        Term::Neg(Box::new(term))
    }

    fn scale(coefficient: i128, term: Term) -> Term {
        Term::Scale(coefficient, Box::new(term))
    }

    fn field(receiver: Term) -> Term {
        Term::Field(
            FieldRef {
                owner: BindingId(1),
                constructor: BindingId(2),
                position: 0,
                result: crate::types::refine::Sort::Integer,
            },
            Box::new(receiver),
        )
    }

    fn measure(receiver: Term) -> Term {
        Term::Measure(Measure::ListLength, Box::new(receiver))
    }

    fn eq(left: Term, right: Term) -> Pred {
        Pred::Eq(left, right)
    }

    fn le(left: Term, right: Term) -> Pred {
        Pred::Le(left, right)
    }

    fn lt(left: Term, right: Term) -> Pred {
        Pred::Lt(left, right)
    }

    fn and(left: Pred, right: Pred) -> Pred {
        Pred::And(Box::new(left), Box::new(right))
    }

    fn or(left: Pred, right: Pred) -> Pred {
        Pred::Or(Box::new(left), Box::new(right))
    }

    fn not(argument: Pred) -> Pred {
        Pred::Not(Box::new(argument))
    }

    /// 上限を尽くさずに連言を分解し、結果と使用数を返す。
    fn run_conjuncts(pred: &Pred) -> (Vec<Pred>, StepUsage) {
        let (result, usage, _) =
            with_meter(u64::MAX, NoRecord, |meter| conjuncts(pred, PHASE, meter));
        (result.unwrap(), usage)
    }

    /// 上限を尽くさずに連言を組み直し、結果と使用数を返す。
    fn run_of_conjuncts(preds: Vec<Pred>) -> (Pred, StepUsage) {
        let (result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            of_conjuncts(preds, PHASE, meter)
        });
        (result.unwrap(), usage)
    }

    /// 上限を尽くさずに項の鍵を求め、結果と使用数を返す。
    fn run_term_keys(term: &Term) -> (Vec<Term>, StepUsage) {
        let (result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut out = Vec::new();
            term_linear_keys(term, &mut out, PHASE, meter).map(|()| out)
        });
        (result.unwrap(), usage)
    }

    /// 上限を尽くさずに述語の鍵を求め、結果と使用数を返す。
    fn run_pred_keys(pred: &Pred) -> (Vec<Term>, StepUsage) {
        let (result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut out = Vec::new();
            pred_linear_keys(pred, &mut out, PHASE, meter).map(|()| out)
        });
        (result.unwrap(), usage)
    }

    /// 上限を尽くさずに鍵の表を作り、結果と使用数を返す。
    fn run_table(keys: Vec<Term>) -> (KeyTable, StepUsage) {
        let (result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            KeyTable::from_keys(keys, PHASE, meter)
        });
        (result.unwrap(), usage)
    }

    /// 上限を尽くさずに鍵を引き、結果と使用数を返す。
    fn run_lookup(table: &KeyTable, term: &Term) -> (Option<u32>, StepUsage) {
        let (result, usage, _) =
            with_meter(u64::MAX, NoRecord, |meter| table.lookup(term, PHASE, meter));
        (result.unwrap(), usage)
    }

    /// 三つの配列から木を作り、根を決める。検査は `CertificateTree::from_parts` が行う。
    fn build_tree(
        refutations: Vec<RefutationNode>,
        certificates: Vec<CertificateNode>,
        equalities: Vec<EqNode>,
        root: CertIx,
    ) -> CertificateTree {
        let (result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            CertificateTree::from_parts(refutations, certificates, equalities, root, meter)
        });
        assert_eq!(usage.reserved, 0, "木の予約数");
        result.unwrap().unwrap()
    }

    /// 検査に渡す葉を作る。木の形だけを比べる行なので、補題の欄は固定にする。
    fn prepared_leaf(predicate: Pred) -> Box<PreparedLeaf> {
        Box::new(PreparedLeaf {
            predicate,
            lemma: BuiltinLemma::Closed,
            arguments: Vec::new(),
            references: Vec::new(),
        })
    }

    /// 証明書の `Cases(Leaf(p), Leaf(q))` を `Consume`・`Discard` で包んだ木。
    ///
    /// Lean の `Certificate.extraKeys` の `.cases l r => l.extraKeys ++ r.extraKeys`
    /// を、左の葉の鍵が先に並ぶ形で比べる。`Certificate.keys` の入口は
    /// `CertificateKernel.check` である。
    fn certificate_cases_tree() -> CertificateTree {
        let left = eq(var(0), var(1));
        let right = le(var(2), var(3));
        build_tree(
            Vec::new(),
            vec![
                CertificateNode::Leaf(prepared_leaf(left)),
                CertificateNode::Leaf(prepared_leaf(right)),
                CertificateNode::Cases(CertIx(0), CertIx(1)),
                CertificateNode::Consume(CertIx(2)),
                CertificateNode::Discard(CertIx(3)),
            ],
            Vec::new(),
            CertIx(4),
        )
    }

    /// 反証の `Cases` の左右に、鍵の違う `Builtin` の葉を置いた木。
    ///
    /// Lean の `Refutation.keys` の `.cases l r => l.keys ++ r.keys` を、
    /// `Certificate.extraKeys` の `.refute c => c.keys` と合わせて比べる。
    fn refutation_cases_tree() -> CertificateTree {
        let left = eq(var(0), var(1));
        let right = le(var(2), var(3));
        build_tree(
            vec![
                RefutationNode::CloseLinear(0),
                RefutationNode::Builtin(prepared_leaf(left), RefIx(0)),
                RefutationNode::CloseLinear(0),
                RefutationNode::Builtin(prepared_leaf(right), RefIx(2)),
                RefutationNode::Cases(RefIx(1), RefIx(3)),
            ],
            vec![CertificateNode::Refute(RefIx(4))],
            Vec::new(),
            CertIx(0),
        )
    }

    /// 反証の `Split` の左右に、鍵の違う `Builtin` の葉を置いた木。
    ///
    /// Lean の `Refutation.keys` の `.split _ _ l r => l.keys ++ r.keys` を比べる。
    fn refutation_split_tree() -> CertificateTree {
        let left = eq(var(0), var(1));
        let right = le(var(2), var(3));
        build_tree(
            vec![
                RefutationNode::CloseLinear(0),
                RefutationNode::Builtin(prepared_leaf(left), RefIx(0)),
                RefutationNode::CloseLinear(0),
                RefutationNode::Builtin(prepared_leaf(right), RefIx(2)),
                RefutationNode::Split {
                    key: 0,
                    cut: 0,
                    left: RefIx(1),
                    right: RefIx(3),
                },
            ],
            vec![CertificateNode::Refute(RefIx(4))],
            Vec::new(),
            CertIx(0),
        )
    }

    /// `Builtin` の葉の下に `DiscardFact` を挟み、鍵を持つ `Builtin` の葉を
    /// 通って `CloseAtom` で閉じる木。
    ///
    /// Lean の `Refutation.keys` の `.builtin l c => l.predicate.linearKeys ++ c.keys`、
    /// `.discardFact _ c => c.keys` と `.closeAtom _ _ => []` を比べる。`DiscardFact`
    /// の子を辿らない退行では、内側の `Builtin` の鍵が落ちる。
    fn discard_fact_tree() -> CertificateTree {
        let outer = eq(var(0), var(1));
        let inner = le(var(2), var(3));
        build_tree(
            vec![
                RefutationNode::CloseAtom {
                    positive: 0,
                    negative: 1,
                },
                RefutationNode::Builtin(prepared_leaf(inner), RefIx(0)),
                RefutationNode::DiscardFact(0, RefIx(1)),
                RefutationNode::Builtin(prepared_leaf(outer), RefIx(2)),
            ],
            vec![CertificateNode::Refute(RefIx(3))],
            Vec::new(),
            CertIx(0),
        )
    }

    /// `R/CertificateKernelExamples.lean` の `twice` の木。
    ///
    /// Lean の `.refute (.consume (.consume (.consume (.derive … (.closeLinear 2)))))`
    /// を、子が先の平らな三つの配列にする。
    fn twice_tree() -> CertificateTree {
        let step = LinearStep::Combine {
            terms: vec![(0, 2), (1, 1)],
            expected: Linear {
                coefficients: vec![0, 0],
                bound: -1,
            },
        };
        build_tree(
            vec![
                RefutationNode::CloseLinear(2),
                RefutationNode::Derive(step, RefIx(0)),
                RefutationNode::Consume(RefIx(1)),
                RefutationNode::Consume(RefIx(2)),
                RefutationNode::Consume(RefIx(3)),
            ],
            vec![CertificateNode::Refute(RefIx(4))],
            Vec::new(),
            CertIx(0),
        )
    }

    /// `R/CertificateKernelExamples.lean` の `negativeLength` の木。
    ///
    /// `nonnegative` の葉の述語は `le (integer 0) (measure .listLength (.var 0))` である。
    fn negative_length_tree() -> CertificateTree {
        let step = LinearStep::Combine {
            terms: vec![(0, 1), (1, 1)],
            expected: Linear {
                coefficients: vec![0, 0],
                bound: -1,
            },
        };
        let leaf = PreparedLeaf {
            predicate: le(int(0), measure(var(0))),
            lemma: BuiltinLemma::MeasureNonnegative,
            arguments: vec![var(0)],
            references: Vec::new(),
        };
        build_tree(
            vec![
                RefutationNode::CloseLinear(2),
                RefutationNode::Derive(step, RefIx(0)),
                RefutationNode::Consume(RefIx(1)),
                RefutationNode::Builtin(Box::new(leaf), RefIx(2)),
                RefutationNode::DiscardTodo(RefIx(3)),
                RefutationNode::Consume(RefIx(4)),
                RefutationNode::Consume(RefIx(5)),
            ],
            vec![CertificateNode::Refute(RefIx(6))],
            Vec::new(),
            CertIx(0),
        )
    }

    /// `R/CertificateKernelExamples.lean` の `replacing` の木。
    ///
    /// Lean の `.substitute source (.var 0) (.var 1) (.hyp 0) (.use 1) .integer` を、
    /// 等号の証拠の節と証明書の節に分ける。`Certificate.keys` は等号の証拠を読まない。
    fn replacing_tree() -> CertificateTree {
        let source = and(le(var(0), int(7)), lt(int(0), var(0)));
        build_tree(
            Vec::new(),
            vec![
                CertificateNode::Use(1),
                CertificateNode::Substitute {
                    predicate: Box::new(source),
                    left: Box::new(var(0)),
                    right: Box::new(var(1)),
                    eq: EqIx(0),
                    proof: CertIx(0),
                    mode: EqualityMode::Integer,
                },
            ],
            vec![EqNode::Hyp(0)],
            CertIx(1),
        )
    }

    /// 連言の分解の一行。Lean の `Pred.conjuncts`（`R/Conjunction.lean`）と
    /// `proof::keys::conjuncts` を比べる。
    struct ConjunctRow {
        name: &'static str,
        input: Pred,
        expected: Vec<Pred>,
    }

    #[test]
    fn conjuncts_match_lean() {
        // 行は Lean の `Pred.conjuncts` の定義（`R/Conjunction.lean`）を場合ごとに
        // 写したものである。`True` は分解で落ち、`Or`・`Not` は葉として残る。
        let rows = vec![
            ConjunctRow {
                name: "truth_is_no_leaf",
                input: Pred::True,
                expected: Vec::new(),
            },
            ConjunctRow {
                name: "falsity_is_a_leaf",
                input: Pred::False,
                expected: vec![Pred::False],
            },
            ConjunctRow {
                name: "eq_is_a_leaf",
                input: eq(int(1), int(2)),
                expected: vec![eq(int(1), int(2))],
            },
            ConjunctRow {
                name: "or_is_a_leaf",
                input: or(eq(int(1), int(2)), Pred::False),
                expected: vec![or(eq(int(1), int(2)), Pred::False)],
            },
            ConjunctRow {
                name: "not_is_a_leaf",
                input: not(eq(int(1), int(2))),
                expected: vec![not(eq(int(1), int(2)))],
            },
            ConjunctRow {
                name: "true_inside_or_is_not_dropped",
                input: or(Pred::True, eq(int(1), int(2))),
                expected: vec![or(Pred::True, eq(int(1), int(2)))],
            },
            ConjunctRow {
                name: "true_inside_not_is_not_dropped",
                input: not(Pred::True),
                expected: vec![not(Pred::True)],
            },
            ConjunctRow {
                name: "leading_true_is_dropped",
                input: and(Pred::True, eq(int(1), int(2))),
                expected: vec![eq(int(1), int(2))],
            },
            ConjunctRow {
                name: "trailing_true_is_dropped",
                input: and(eq(int(1), int(2)), Pred::True),
                expected: vec![eq(int(1), int(2))],
            },
            ConjunctRow {
                name: "all_true_has_no_leaf",
                input: and(Pred::True, Pred::True),
                expected: Vec::new(),
            },
            ConjunctRow {
                name: "right_nested_chain_keeps_order",
                input: and(
                    eq(int(1), int(2)),
                    and(le(int(3), int(4)), lt(int(5), int(6))),
                ),
                expected: vec![eq(int(1), int(2)), le(int(3), int(4)), lt(int(5), int(6))],
            },
            ConjunctRow {
                name: "left_nested_chain_keeps_order",
                input: and(
                    and(eq(int(1), int(2)), le(int(3), int(4))),
                    lt(int(5), int(6)),
                ),
                expected: vec![eq(int(1), int(2)), le(int(3), int(4)), lt(int(5), int(6))],
            },
            ConjunctRow {
                name: "or_and_not_stay_leaves_in_place",
                input: and(
                    or(eq(int(1), int(2)), Pred::False),
                    and(not(le(int(3), int(4))), Pred::False),
                ),
                expected: vec![
                    or(eq(int(1), int(2)), Pred::False),
                    not(le(int(3), int(4))),
                    Pred::False,
                ],
            },
        ];

        for row in &rows {
            let (leaves, usage) = run_conjuncts(&row.input);
            assert_eq!(leaves, row.expected, "row {}", row.name);
            // 入力の `And` と `True` の節を少なくとも一度は訪ねている。
            assert!(usage.used >= 1, "row {} counted no visit", row.name);

            // Lean の `Pred.conjuncts_ofConjuncts` と同じ往復を、全ての行で確かめる。
            // 行の期待は `And`・`True` を含まない葉だけなので、組み直してから
            // 分解すると元の並びに戻る。
            let (rebuilt, _) = run_of_conjuncts(row.expected.clone());
            let (round_trip, _) = run_conjuncts(&rebuilt);
            assert_eq!(round_trip, row.expected, "row {} round trip", row.name);
        }

        // Lean の `Pred.ofConjuncts` の三つの場合（空・一つ・二つ以上）を、
        // 組み直した形の側からも確かめる。`True` は落とさない。
        let p = eq(int(1), int(2));
        let q = le(int(3), int(4));
        let r = lt(int(5), int(6));
        assert_eq!(run_of_conjuncts(Vec::new()).0, Pred::True);
        assert_eq!(run_of_conjuncts(vec![p.clone()]).0, p);
        assert_eq!(
            run_of_conjuncts(vec![p.clone(), q.clone()]).0,
            and(p.clone(), q.clone())
        );
        assert_eq!(
            run_of_conjuncts(vec![p.clone(), q.clone(), r.clone()]).0,
            and(p.clone(), and(q, r))
        );
        assert_eq!(
            run_of_conjuncts(vec![Pred::True, p.clone()]).0,
            and(Pred::True, p)
        );
    }

    /// 線形の鍵の一行。Lean の `Term.linearKeys`・`Pred.linearKeys`
    /// （`R/CertificateData.lean`）と `proof::keys` の同じ名前の関数を比べる。
    struct KeyRow<T> {
        name: &'static str,
        input: T,
        expected: Vec<Term>,
    }

    #[test]
    fn linear_keys_keep_duplicates_in_lean_order() {
        // 項の鍵。整数は鍵を持たず、`Add`・`Neg`・`Scale` は子の鍵を左から並べ、
        // 他の項は項全体を一つの鍵にする。
        let term_rows = vec![
            KeyRow {
                name: "integer_has_no_key",
                input: int(7),
                expected: Vec::new(),
            },
            KeyRow {
                name: "variable_is_a_key",
                input: var(0),
                expected: vec![var(0)],
            },
            KeyRow {
                name: "add_lists_left_then_right",
                input: add(var(0), var(1)),
                expected: vec![var(0), var(1)],
            },
            KeyRow {
                name: "add_keeps_duplicate_keys",
                input: add(var(0), var(0)),
                expected: vec![var(0), var(0)],
            },
            KeyRow {
                name: "nested_add_keeps_lean_order",
                input: add(add(var(2), var(0)), add(var(1), var(2))),
                expected: vec![var(2), var(0), var(1), var(2)],
            },
            KeyRow {
                name: "integer_child_is_skipped",
                input: add(int(1), var(3)),
                expected: vec![var(3)],
            },
            KeyRow {
                name: "neg_passes_through_to_child",
                input: neg(var(0)),
                expected: vec![var(0)],
            },
            KeyRow {
                name: "scale_passes_through_to_child",
                input: scale(3, add(var(0), var(1))),
                expected: vec![var(0), var(1)],
            },
            KeyRow {
                name: "field_is_one_whole_key",
                input: field(var(4)),
                expected: vec![field(var(4))],
            },
            KeyRow {
                name: "measure_is_one_whole_key",
                input: measure(var(5)),
                expected: vec![measure(var(5))],
            },
        ];

        for row in &term_rows {
            let (keys, usage) = run_term_keys(&row.input);
            assert_eq!(keys, row.expected, "row {}", row.name);
            assert!(usage.used >= 1, "row {} counted no visit", row.name);
        }

        // 述語の鍵。`Eq`・`Le`・`Lt` は左右の項、`And`・`Or` は左右の述語、
        // `Not` は子の鍵を並べる。残りの述語は鍵を持たない。
        let pred_rows = vec![
            KeyRow {
                name: "truth_has_no_key",
                input: Pred::True,
                expected: Vec::new(),
            },
            KeyRow {
                name: "falsity_has_no_key",
                input: Pred::False,
                expected: Vec::new(),
            },
            KeyRow {
                name: "compare_has_no_key",
                input: Pred::Compare {
                    sort: crate::types::refine::Sort::Integer,
                    op: crate::types::refine::Comparison::Eq,
                    left: var(0),
                    right: var(1),
                },
                expected: Vec::new(),
            },
            KeyRow {
                name: "eq_keeps_duplicate_terms",
                input: eq(var(0), var(0)),
                expected: vec![var(0), var(0)],
            },
            KeyRow {
                name: "le_lists_left_then_right",
                input: le(var(0), var(1)),
                expected: vec![var(0), var(1)],
            },
            KeyRow {
                name: "lt_lists_left_then_right",
                input: lt(var(2), var(1)),
                expected: vec![var(2), var(1)],
            },
            KeyRow {
                name: "and_lists_left_then_right",
                input: and(eq(var(0), var(1)), eq(var(0), var(2))),
                expected: vec![var(0), var(1), var(0), var(2)],
            },
            KeyRow {
                name: "or_lists_left_then_right",
                input: or(le(var(0), var(1)), lt(var(2), var(3))),
                expected: vec![var(0), var(1), var(2), var(3)],
            },
            KeyRow {
                name: "not_passes_through_to_child",
                input: not(eq(var(0), var(1))),
                expected: vec![var(0), var(1)],
            },
            KeyRow {
                name: "true_inside_and_contributes_nothing",
                input: and(Pred::True, eq(var(0), var(1))),
                expected: vec![var(0), var(1)],
            },
            KeyRow {
                name: "nested_chain_keeps_lean_order",
                input: and(
                    eq(var(0), var(1)),
                    or(le(var(0), var(2)), not(lt(var(3), var(0)))),
                ),
                expected: vec![var(0), var(1), var(0), var(2), var(3), var(0)],
            },
        ];

        for row in &pred_rows {
            let (keys, usage) = run_pred_keys(&row.input);
            assert_eq!(keys, row.expected, "row {}", row.name);
            assert!(usage.used >= 1, "row {} counted no visit", row.name);
        }

        // 鍵は `out` の末尾へ足す（前の内容を消さない）。証明書の鍵は前提・結論・
        // 追加の鍵を同じ並びへ続けて足すので、この契約が要る。
        let mut out = vec![int(9)];
        let (result, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            term_linear_keys(&add(var(0), var(1)), &mut out, PHASE, meter)
        });
        result.unwrap();
        assert_eq!(out, vec![int(9), var(0), var(1)]);

        let mut out = vec![int(9)];
        let (result, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            pred_linear_keys(&eq(var(0), var(1)), &mut out, PHASE, meter)
        });
        result.unwrap();
        assert_eq!(out, vec![int(9), var(0), var(1)]);
    }

    /// 鍵の引きが、同じ hash の束の並びではなく構造の一致で最初の位置を返すことを
    /// 確かめる（Lean の `keyIndex`、`R/CertificateSyntax.lean`）。
    #[test]
    fn key_index_is_first_structural_match() {
        // 同じ hash の束に複数の項がある場合（構造が等しい重複）でも、最初の位置を返す。
        let (table, usage) = run_table(vec![int(1), var(0), int(1), var(0), var(1)]);
        assert_eq!(table.len(), 5);
        assert!(usage.used > 0, "表の構築が仕事を数えていない");
        assert_eq!(usage.reserved, 0);

        for (index, key) in [int(1), var(0), int(1), var(0), var(1)].iter().enumerate() {
            assert_eq!(table.get(u32::try_from(index).unwrap()), Some(key));
        }
        assert_eq!(table.get(5), None);

        // 重複した `var(0)` は位置 1 と 3 にあり、最初の 1 を返す。
        let (found, lookup_usage) = run_lookup(&table, &var(0));
        assert_eq!(found, Some(1));
        assert!(lookup_usage.used > 0, "引きが仕事を数えていない");
        assert_eq!(run_lookup(&table, &int(1)).0, Some(0));
        assert_eq!(run_lookup(&table, &var(1)).0, Some(4));

        // 未登録の項は `None`。
        assert_eq!(run_lookup(&table, &int(2)).0, None);
        assert_eq!(run_lookup(&table, &var(2)).0, None);
        assert_eq!(run_lookup(&table, &add(var(0), var(1))).0, None);

        // 等しいが別に作った項も、構造の一致で同じ最初の位置を返す（同一性ではない）。
        let same_shape = Term::Var(TermVar::Bound(0));
        assert_eq!(run_lookup(&table, &same_shape).0, Some(1));

        // 重複だけの束でも最初の位置を返す（最後の一致を返さない）。
        let (duplicates, _) = run_table(vec![var(0), var(0), var(1)]);
        assert_eq!(run_lookup(&duplicates, &var(0)).0, Some(0));
        assert_eq!(run_lookup(&duplicates, &var(1)).0, Some(2));
    }

    /// 鍵の同一性が hash ではなく構造の一致であることを確かめる。
    ///
    /// 64 ビットの FNV-1a の実際の衝突は試験の中の探索では見つからないので、
    /// 衝突した場合に `lookup` が見る束（同じ hash の下に、等しくない項が先、
    /// 等しい項が後ろ）を、このモジュールの非公開の欄で直接作る。本番に試験の
    /// ための差し込み口は足さない。hash の値は試験の中で比べ、等しくないことを
    /// 確かめてから使う。
    #[test]
    fn hash_collision_is_not_identity() {
        let a = var(0);
        let b = int(7);

        // 構造が等しい鍵は同じ hash の束に複数入る。二番目の位置を返さず、最初の
        // 構造一致を返す。
        let (duplicates, _) = run_table(vec![a.clone(), a.clone()]);
        let (hash_a, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            crate::proof::term::term_hash(&a, PHASE, meter)
        });
        let hash_a = hash_a.unwrap();
        assert_eq!(duplicates.index.get(&hash_a), Some(&vec![0, 1]));
        assert_eq!(run_lookup(&duplicates, &a).0, Some(0));

        // 別の hash の項 `b` を同じ表に入れ、hash の値を比べる。
        let (table, _) = run_table(vec![b.clone(), a.clone()]);
        let (hash_b, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            crate::proof::term::term_hash(&b, PHASE, meter)
        });
        assert_ne!(hash_a, hash_b.unwrap(), "この二つの項の hash は違う");
        assert_eq!(run_lookup(&table, &a).0, Some(1));
        assert_eq!(run_lookup(&table, &b).0, Some(0));

        // 衝突した場合の束を作る。hash だけで位置を返す実装なら 0 を返すが、
        // 構造の一致で確かめる実装は、等しくない 0 を飛ばして 1 を返す。
        let mut collided = table;
        collided.index.clear();
        collided.index.insert(hash_a, vec![0, 1]);
        assert_eq!(run_lookup(&collided, &a).0, Some(1));
        assert_eq!(run_lookup(&collided, &b).0, None);
        assert_eq!(run_lookup(&collided, &int(9)).0, None);
    }

    /// `Certificate.keys` の鍵の一行。Lean の `Certificate.keys`（`R/CertificateData.lean`）の
    /// 三つの `++` の順を、`R/CertificateKernelExamples.lean` の証明書で比べる。
    struct CertificateKeyRow {
        name: &'static str,
        /// 比べる Lean の宣言と、その宣言を使う検査の入口。
        lean: &'static str,
        premise: Pred,
        goal: Pred,
        tree: CertificateTree,
        expected: Vec<Term>,
        /// 反証の根と、`Refutation.keys` の期待（`extraKeys` のうち反証の部分）。
        refutation: Option<(RefIx, Vec<Term>)>,
    }

    /// `Refutation.keys` の一行。反証の木の根から鍵を左から順に並べる。
    struct RefutationKeyRow {
        name: &'static str,
        /// 比べる Lean の宣言と、その宣言を使う検査の入口。
        lean: &'static str,
        tree: CertificateTree,
        root: RefIx,
        expected: Vec<Term>,
    }

    #[test]
    fn certificate_keys_match_lean_concatenation_order() {
        let source = and(le(var(0), int(7)), lt(int(0), var(0)));
        let target = and(le(var(1), int(7)), lt(int(0), var(1)));
        let length = measure(var(0));

        let rows = vec![
            CertificateKeyRow {
                name: "twice",
                // Lean の `CertificateKernelExamples.twice`（宣言名）。比べる入口は
                // `Certificate.keys` であり、`CertificateKernel.check` の上層が使う。
                lean: "CertificateKernelExamples.twice / Certificate.keys（CertificateKernel.check）",
                premise: le(var(0), int(5)),
                goal: le(scale(2, var(0)), int(10)),
                tree: twice_tree(),
                // 前提の `[var 0]`、結論の `[var 0]`、追加の鍵は `Refutation.keys` の
                // `[]` である。
                expected: vec![var(0), var(0)],
                refutation: Some((RefIx(4), Vec::new())),
            },
            CertificateKeyRow {
                name: "negativeLength",
                // Lean の `CertificateKernelExamples.negativeLength`（宣言名）。比べる
                // 入口は `Certificate.keys` であり、`CertificateKernel.check` の上層が使う。
                lean: "CertificateKernelExamples.negativeLength / Certificate.keys（CertificateKernel.check）",
                premise: lt(length.clone(), int(0)),
                goal: Pred::False,
                tree: negative_length_tree(),
                // 前提の `[len]`、結論の `[]`、`Builtin` の葉の `[len]` である。
                expected: vec![length.clone(), length.clone()],
                refutation: Some((RefIx(6), vec![length.clone()])),
            },
            CertificateKeyRow {
                name: "replacing",
                // Lean の `CertificateKernelExamples.replacing`（宣言名）。比べる入口は
                // `Certificate.keys` であり、`Certificate.check` の上層が使う。
                lean: "CertificateKernelExamples.replacing / Certificate.keys（Certificate.check）",
                premise: and(eq(var(0), var(1)), source),
                goal: target,
                tree: replacing_tree(),
                // 前提の `[v0, v1, v0, v0]`、結論の `[v1, v1]`、置換の
                // `(p.open v0)` の `[v0, v0]` と `(p.open v1)` の `[v1, v1]`、
                // 子の `Use` の `[]` である。
                expected: vec![
                    var(0),
                    var(1),
                    var(0),
                    var(0),
                    var(1),
                    var(1),
                    var(0),
                    var(0),
                    var(1),
                    var(1),
                ],
                refutation: None,
            },
            CertificateKeyRow {
                name: "certificate_cases_orders_leaves",
                // Lean の `Certificate.extraKeys`（`cases` の腕）と `Certificate.keys`。
                // 比べる入口は `CertificateKernel.check`。
                lean: "Certificate.extraKeys（cases） / Certificate.keys（CertificateKernel.check）",
                premise: Pred::True,
                goal: Pred::True,
                tree: certificate_cases_tree(),
                // `Cases(Leaf(eq v0 v1), Leaf(le v2 v3))` の左、右の順。
                expected: vec![var(0), var(1), var(2), var(3)],
                refutation: None,
            },
            CertificateKeyRow {
                name: "refutation_cases_orders_builtin_leaves",
                // Lean の `Refutation.keys`（`cases` の腕）と、
                // `Certificate.extraKeys`（`refute` の腕）。比べる入口は
                // `CertificateKernel.check`。
                lean: "Refutation.keys（cases） / Certificate.extraKeys（refute）（CertificateKernel.check）",
                premise: Pred::True,
                goal: Pred::True,
                tree: refutation_cases_tree(),
                // 左右の `Builtin` の葉の鍵を、左、右の順。
                expected: vec![var(0), var(1), var(2), var(3)],
                refutation: None,
            },
            CertificateKeyRow {
                name: "refutation_split_orders_builtin_leaves",
                // Lean の `Refutation.keys`（`split` の腕）と、
                // `Certificate.extraKeys`（`refute` の腕）。比べる入口は
                // `CertificateKernel.check`。
                lean: "Refutation.keys（split） / Certificate.extraKeys（refute）（CertificateKernel.check）",
                premise: Pred::True,
                goal: Pred::True,
                tree: refutation_split_tree(),
                // 左右の `Builtin` の葉の鍵を、左、右の順。
                expected: vec![var(0), var(1), var(2), var(3)],
                refutation: None,
            },
            CertificateKeyRow {
                name: "discard_fact_is_transparent",
                // Lean の `Refutation.keys`（`builtin`・`discardFact`・`closeAtom` の腕）。
                // 比べる入口は `CertificateKernel.check`。
                lean: "Refutation.keys（builtin・discardFact・closeAtom）（CertificateKernel.check）",
                premise: Pred::True,
                goal: Pred::True,
                tree: discard_fact_tree(),
                // 外側と内側の `Builtin` の葉の鍵が順に残り、`DiscardFact` と
                // `CloseAtom` は足さない。
                expected: vec![var(0), var(1), var(2), var(3)],
                refutation: None,
            },
        ];

        for row in rows {
            let (table, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
                certificate_keys(&row.premise, &row.goal, &row.tree, PHASE, meter)
            });
            let table = table.unwrap();
            assert_eq!(usage.reserved, 0, "{}: 終わりの予約数", row.name);
            assert_eq!(
                table.len(),
                u32::try_from(row.expected.len()).unwrap(),
                "{}: 鍵の数（Lean の ++ の順）",
                row.name
            );
            for (index, key) in row.expected.iter().enumerate() {
                let position = u32::try_from(index).unwrap();
                assert_eq!(
                    table.get(position),
                    Some(key),
                    "{}: 位置 {}（{}）",
                    row.name,
                    position,
                    row.lean
                );
            }

            // 引きは最初の構造一致を返す（重複した鍵の後ろの位置を返さない）。
            for key in &row.expected {
                let first = row.expected.iter().position(|other| other == key).unwrap();
                assert_eq!(
                    run_lookup(&table, key).0,
                    Some(u32::try_from(first).unwrap()),
                    "{}: 最初の一致（{}）",
                    row.name,
                    row.lean
                );
            }
            assert_eq!(
                run_lookup(&table, &int(12_345)).0,
                None,
                "{}: 未登録の項",
                row.name
            );

            if let Some((root, expected)) = row.refutation {
                let (keys, refutation_usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
                    let mut out = Vec::new();
                    refutation_keys(&row.tree, root, &mut out, PHASE, meter).map(|()| out)
                });
                assert_eq!(refutation_usage.reserved, 0, "{}: 反証の予約数", row.name);
                assert_eq!(keys.unwrap(), expected, "{}: Refutation.keys", row.name);
            }
        }

        // 反証の `Cases`・`Split` の左右の順と、`DiscardFact` を挟んで
        // `CloseAtom` で閉じる形を、`refutation_keys` の入口でも確かめる。
        let refutation_rows = vec![
            RefutationKeyRow {
                name: "refutation_cases_orders_builtin_leaves",
                // Lean の `Refutation.keys` の `cases` の腕。
                lean: "Refutation.keys（cases） / CertificateKernel.check の入口が使う",
                tree: refutation_cases_tree(),
                root: RefIx(4),
                expected: vec![var(0), var(1), var(2), var(3)],
            },
            RefutationKeyRow {
                name: "refutation_split_orders_builtin_leaves",
                // Lean の `Refutation.keys` の `split` の腕。
                lean: "Refutation.keys（split） / CertificateKernel.check の入口が使う",
                tree: refutation_split_tree(),
                root: RefIx(4),
                expected: vec![var(0), var(1), var(2), var(3)],
            },
            RefutationKeyRow {
                name: "refutation_discard_fact_then_close_atom",
                // Lean の `Refutation.keys` の `builtin`・`discardFact`・`closeAtom` の腕。
                lean: "Refutation.keys（builtin・discardFact・closeAtom）/ CertificateKernel.check の入口が使う",
                tree: discard_fact_tree(),
                root: RefIx(3),
                expected: vec![var(0), var(1), var(2), var(3)],
            },
        ];
        for row in refutation_rows {
            let (keys, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
                let mut out = Vec::new();
                refutation_keys(&row.tree, row.root, &mut out, PHASE, meter).map(|()| out)
            });
            assert_eq!(usage.reserved, 0, "{}: 反証の予約数", row.name);
            assert_eq!(keys.unwrap(), row.expected, "{}（{}）", row.name, row.lean);
        }
    }

    /// 長い連言の段数。gc-stress では小さくする（07-03「Long-running targets and policy self-tests」）。
    fn long_conjunct_count() -> u32 {
        if cfg!(feature = "gc-stress") {
            10_000
        } else {
            1_000_000
        }
    }

    /// 左へ入れ子にした連言を作る。葉は小さな等号にする。
    fn left_nested_conjunction(count: u32) -> Pred {
        let mut pred = eq(int(0), int(0));
        for index in 1..count {
            pred = and(pred, eq(int(0), int(i128::from(index))));
        }
        pred
    }

    /// 左へ入れ子にした連言を作る。葉は `var(0)` を左に持つ比較にし、
    /// 線形の鍵と線形化の対象になるようにする。
    fn left_nested_keyed_conjunction(count: u32) -> Pred {
        let mut pred = le(var(0), int(0));
        for index in 1..count {
            pred = and(pred, le(var(0), int(i128::from(index))));
        }
        pred
    }

    #[test]
    #[ignore = "long: 1,000,000 個の連言の分解と組み直し"]
    fn long_conjunction_is_walked_without_recursion() {
        let count = long_conjunct_count();
        let count_u64 = u64::from(count);
        let pred = left_nested_conjunction(count);

        // 分解は上限 `u64::MAX` で走らせ、入口で止まった実行を成功としない。
        let (leaves, usage) = run_conjuncts(&pred);
        assert_eq!(u64::try_from(leaves.len()).unwrap(), count_u64);
        assert_eq!(leaves.first(), Some(&eq(int(0), int(0))));
        assert_eq!(leaves.last(), Some(&eq(int(0), int(i128::from(count - 1)))));
        // 左へ入れ子にした連言は、葉の数に加えて `And` の節を一つずつ訪ねる。
        // 使用数が入力の節の数以上であることを確かめる。
        assert!(usage.used >= u64::from(count));
        assert!(usage.reserved == 0);

        // 組み直しも上限 `u64::MAX` で走らせ、右へ入れ子にした連言を作る。
        let (rebuilt, rebuild_usage) = run_of_conjuncts(leaves);
        assert!(rebuild_usage.used >= count_u64.saturating_sub(1));
        assert!(rebuild_usage.reserved == 0);

        // 組み直した連言を分解し直し、葉の並びが元に戻ることを確かめる。
        let (again, _) = run_conjuncts(&rebuilt);
        assert_eq!(u64::try_from(again.len()).unwrap(), count_u64);
        assert_eq!(again.first(), Some(&eq(int(0), int(0))));
        assert_eq!(again.last(), Some(&eq(int(0), int(i128::from(count - 1)))));

        // 鍵を持つ長い連言の線形の鍵は、葉ごとに `var(0)` を一つ返す。
        let keyed = left_nested_keyed_conjunction(count);
        let (keys, key_usage) = run_pred_keys(&keyed);
        assert_eq!(u64::try_from(keys.len()).unwrap(), count_u64);
        assert_eq!(keys.first(), Some(&var(0)));
        assert!(key_usage.used >= count_u64, "長い連言の鍵の使用数");

        // 同じ連言を正規化し、否定標準形から述語へ戻す。鍵の表に `var(0)` を
        // 入れて線形化を通す。使用数が入力の節の数以上であることを確かめる。
        let (table, _) = run_table(vec![var(0)]);
        let mut arena = NnfArena::new();
        let (normalized, normalize_usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            normalize(&table, &keyed, false, &mut arena, PHASE, meter)
        });
        let root = normalized.unwrap().expect("長い連言を正規化できなかった");
        assert!(
            normalize_usage.used >= count_u64,
            "長い連言の正規化の使用数"
        );
        let (back, back_usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            nnf_to_pred(&table, &arena, root, PHASE, meter)
        });
        let back = back.unwrap();
        assert!(
            back_usage.used >= count_u64,
            "長い連言の述語への写しの使用数"
        );
        let mut and_depth = 0_u64;
        let mut node = &back;
        while let Pred::And(left, _) = node {
            and_depth += 1;
            node = left.as_ref();
        }
        assert_eq!(
            and_depth,
            count_u64.saturating_sub(1),
            "長い連言の述語の And の段数"
        );
        drop(back);
        drop(arena);
        drop(keyed);

        // 長い `Consume` の鎖を証明書の鍵で辿る。葉の鍵は鎖の長さに依らず、
        // 使用数が鎖の節の数以上であることを確かめる。
        let chain = count;
        let certs = {
            let mut certs = Vec::with_capacity(usize::try_from(chain).unwrap() + 1);
            certs.push(CertificateNode::Leaf(prepared_leaf(eq(var(0), var(1)))));
            for index in 0..chain {
                certs.push(CertificateNode::Consume(CertIx(index)));
            }
            certs
        };
        let tree = build_tree(Vec::new(), certs, Vec::new(), CertIx(chain));
        let (table, chain_usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            certificate_keys(&Pred::True, &Pred::True, &tree, PHASE, meter)
        });
        let table = table.unwrap();
        assert_eq!(table.len(), 2, "長い Consume の鎖の鍵の数");
        assert_eq!(table.get(0), Some(&var(0)));
        assert_eq!(table.get(1), Some(&var(1)));
        assert!(chain_usage.used >= count_u64, "長い Consume の鎖の使用数");
    }
}
