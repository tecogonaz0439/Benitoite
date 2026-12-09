//! Lean の `Certificate.check` と `CertificateKernel.check` の raw の入口
//! （設計書 01-12「Core calculus formalization with refinements」）。
//!
//! Lean の `Certificate.check`（7 場合）を、前提の列をそのまま受ける
//! [`check_certificate_list`] として置く。`CertificateKernel.check` は前提を
//! `Pred.ofConjuncts` で一つの連言に組み直してから `Pred.conjuncts` で分け、
//! 分解した列を [`check_certificate_list`] へ渡す（Lean の
//! `LogicCertificate.result` が使う入口）。どちらも raw の検査だけで、sort と欄の
//! 宣言は検査しない。上層の `Certificate.checkIn` の条件はどの段も検査しない
//! （設計の決定）。Lean では `LogicCertificate.result` が `checkAccounted` から
//! raw の検査だけを呼ぶためである（設計書 01-12「Surface checking and acceptance with refinements」）。
//!
//! 証明書は三つの平らな配列なので、節は明示の積み重ねで辿り、前提の列は先頭への
//! 追加を O(1) で行う参照の鎖にする。`consume`・`cases`・`discard` が子へ渡す列は
//! 親の列を複製せず、鎖の尾を共有する。`substitute` の等号の証拠には、`Hyp` が
//! 読む番号を鎖から引く入口を渡す。最初の `Hyp` でその位置の述語への参照の列を
//! 一度だけ作り、以後は番号で引くので、その位置の列を写さない。
//!
//! 計上は、証明書の節を一つ読むごとに `Operation::Node`、前提の鎖の節を一つ作る
//! ごとに `Operation::Element` を、その仕事の直前に数える。項と述語の比較・複製・
//! 正規化・反証の検査は、それぞれの関数が自分の仕事を数える。上限が尽きたときは
//! `CheckFailure::Stopped` を返し、`ProofStop::Malformed` を停止の理由にしない。
//! 停止の理由は steps の超過・係数の表現外・不正の三つを区別する（設計書
//! 01-12「Refinement coefficients and primitive-operation accounting」）。

use super::super::builtin::check_raw;
use super::super::certificate::{
    CertIx, CertificateNode, CertificateTree, CheckFailure, Malformation,
};
use super::super::keys::{KeyTable, conjuncts, of_conjuncts, pred_linear_keys, refutation_keys};
use super::super::nnf::{NnfArena, normalize};
use super::super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::super::term::{clone_pred, open as open_pred, pred_eq};
use super::eq::{check_eq_with, rewrite_position};
use super::refute::refute;
use crate::types::refine::Pred;

/// 証明書の検査の段。検査器はこの段で数える。
const PHASE: Phase = Phase::CheckCertificate;

/// 証明書の不正を返す。
fn malformed(reason: Malformation) -> CheckFailure {
    CheckFailure::Malformed(reason)
}

/// 計上の停止を証明書の検査の失敗へ写す。
///
/// `ProofStop::Malformed` は計上器と配列の不変条件が破れたことを表し、通常の入力では
/// 届かない。停止の理由は steps の超過・係数の表現外・不正の三つを区別するので
/// （設計書 01-12「Refinement coefficients and primitive-operation accounting」）、その位置の仕事の不正として返す。
fn stopped(reason: Malformation, stop: ProofStop) -> CheckFailure {
    match stop {
        ProofStop::Malformed => malformed(reason),
        ProofStop::StepsExhausted | ProofStop::CoefficientRepresentation => {
            CheckFailure::Stopped(stop)
        }
    }
}

/// 前提の列の一節。述語を入力から借用し、尾を鎖の番号で指す。
#[derive(Clone, Copy)]
struct PremiseNode<'a> {
    /// この位置の述語。
    predicate: &'a Pred,
    /// 尾の位置。空なら `None`。
    tail: Option<u32>,
}

/// 先頭への追加を O(1) で行う前提の列。
///
/// Lean の `List Pred` と同じく、`consume` と `cases` が子へ渡す列は親の尾を共有する。
/// 節はこの検査の間だけの配列に積み、証明書の節ごとに複製しない。
struct Premises<'a> {
    /// 積んだ節。番号は積んだ順に増える。
    nodes: Vec<PremiseNode<'a>>,
}

impl<'a> Premises<'a> {
    /// 入力のスライスから、同じ順の鎖を作る。
    ///
    /// 入力の述語を借りるだけなので述語は複製しない。鎖の節を一つ作るごとに
    /// `Operation::Element` を数える（長さに比例する確保を一回として数えない）。
    ///
    /// 先頭の番号も返す。番号の変換は鎖を作る途中で確かめるので、呼ぶ側が
    /// 「空の列」と取り違えることはない。
    fn from_slice<S: ActionSink>(
        premises: &'a [Pred],
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<(Self, Option<u32>), CheckFailure> {
        let mut nodes = Vec::new();
        let mut head = None;
        for predicate in premises.iter().rev() {
            meter
                .work(phase, Operation::Element)
                .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
            let index =
                u32::try_from(nodes.len()).map_err(|_| malformed(Malformation::WrongTodoShape))?;
            nodes.push(PremiseNode {
                predicate,
                tail: head,
            });
            head = Some(index);
        }
        Ok((Self { nodes }, head))
    }

    /// 節を一つ引く。番号が範囲外なら内部の不具合として `None`。
    fn node(&self, index: u32) -> Option<&PremiseNode<'a>> {
        let index = usize::try_from(index).ok()?;
        self.nodes.get(index)
    }

    /// 先頭の述語。空なら `None`。
    fn peek(&self, head: Option<u32>) -> Option<&'a Pred> {
        self.node(head?).map(|node| node.predicate)
    }

    /// 尾の番号。空なら `None`。
    fn tail(&self, head: Option<u32>) -> Option<u32> {
        self.node(head?).and_then(|node| node.tail)
    }

    /// 先頭へ述語を一つ足し、新しい先頭の番号を返す。
    fn cons<S: ActionSink>(
        &mut self,
        tail: Option<u32>,
        predicate: &'a Pred,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<u32, CheckFailure> {
        meter
            .work(phase, Operation::Element)
            .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
        let index =
            u32::try_from(self.nodes.len()).map_err(|_| malformed(Malformation::WrongTodoShape))?;
        self.nodes.push(PremiseNode { predicate, tail });
        Ok(index)
    }

    /// 先頭から `index` 番目の述語を返す（Lean の `Φ[i]?`）。
    ///
    /// 鎖は前から辿るので、辿る節を一つ数えるごとに `Operation::Node` を数える。
    /// 範囲外の番号では `Ok(None)` を返す。
    fn get<S: ActionSink>(
        &self,
        head: Option<u32>,
        index: u32,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Option<&'a Pred>, CheckFailure> {
        let mut cursor = head;
        let mut remaining = index;
        loop {
            let Some(position) = cursor else {
                return Ok(None);
            };
            meter
                .work(phase, Operation::Node)
                .map_err(|stop| stopped(Malformation::ReferenceOutOfRange, stop))?;
            let node = self
                .node(position)
                .ok_or_else(|| malformed(Malformation::ReferenceOutOfRange))?;
            if remaining == 0 {
                return Ok(Some(node.predicate));
            }
            remaining = remaining.saturating_sub(1);
            cursor = node.tail;
        }
    }

    /// 現在の列の述語への参照を、先頭から順に一度だけ並べる。
    ///
    /// 置換の節で `Hyp` を一つ読むごとに鎖を先頭から辿ると、使用数が `Hyp` の数と
    /// 番号の積になる。最初の `Hyp` でこの列を作り、以後は番号で引く。述語は写さず、
    /// 鎖の節を一つ辿るごとに `Operation::Node` を数える。
    fn column<S: ActionSink>(
        &self,
        head: Option<u32>,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Vec<&'a Pred>, CheckFailure> {
        let mut column = Vec::new();
        let mut cursor = head;
        while let Some(position) = cursor {
            meter
                .work(phase, Operation::Node)
                .map_err(|stop| stopped(Malformation::ReferenceOutOfRange, stop))?;
            let node = self
                .node(position)
                .ok_or_else(|| malformed(Malformation::ReferenceOutOfRange))?;
            column.push(node.predicate);
            cursor = node.tail;
        }
        Ok(column)
    }

    /// 現在の列を `Pred.ofConjuncts (Φ.flatMap Pred.conjuncts)` へ組み直す。
    ///
    /// Lean の `refute` の腕は、分解した前提を一つの連言へ戻してから鍵と開始の節を
    /// 作る。`conjuncts` と `of_conjuncts` が節の訪問と生成を数える。
    fn rebuild<S: ActionSink>(
        &self,
        head: Option<u32>,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Pred, CheckFailure> {
        let mut flat = Vec::new();
        let mut cursor = head;
        while let Some(position) = cursor {
            let node = self
                .node(position)
                .ok_or_else(|| malformed(Malformation::WrongTodoShape))?;
            let mut leaves = conjuncts(node.predicate, phase, meter)
                .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
            flat.append(&mut leaves);
            cursor = node.tail;
        }
        of_conjuncts(flat, phase, meter).map_err(|stop| stopped(Malformation::WrongTodoShape, stop))
    }
}

/// 証明書の一節を調べる仕事。
#[derive(Clone, Copy)]
struct Task {
    /// 調べる証明書の節。
    certificate: CertIx,
    /// その節に渡す前提の列の先頭。
    premises: Option<u32>,
    /// その節に渡す結論。`None` は入口の結論、`Some` は書き換えの結果の番号。
    goal: Option<u32>,
}

/// 一つの結論を残す配列。`substitute` が作った結論を子の仕事へ渡す。
struct Goals {
    /// 書き換えで作った結論。番号は `Task::goal` が指す。
    goals: Vec<Pred>,
}

impl Goals {
    /// 空の配列。
    fn new() -> Self {
        Self { goals: Vec::new() }
    }

    /// 結論を足し、その番号を返す。
    fn push<S: ActionSink>(
        &mut self,
        goal: Pred,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<u32, CheckFailure> {
        meter
            .work(phase, Operation::Element)
            .map_err(|stop| stopped(Malformation::GoalMismatch, stop))?;
        let index =
            u32::try_from(self.goals.len()).map_err(|_| malformed(Malformation::GoalMismatch))?;
        self.goals.push(goal);
        Ok(index)
    }

    /// 番号から結論を引く。範囲外なら内部の不具合として `None`。
    fn get(&self, index: u32) -> Option<&Pred> {
        let index = usize::try_from(index).ok()?;
        self.goals.get(index)
    }
}

/// `Certificate.check Φ goal c`。前提の列を分解せずに受ける。
///
/// Lean の 7 場合を、証明書の節を明示の積み重ねで辿って検査する。`consume`・
/// `cases`・`discard` は先頭の述語の形を確かめてから、Lean と同じ順の列を子へ渡す。
/// `substitute` は結論の一致、等号の証拠、書き換えの位置、子の結論の順に確かめる。
/// `refute` は現在の前提を組み直して鍵と開始の節を作り、反証の検査へ渡す。
///
/// 規則に合わない節は `CheckFailure::Malformed`、計上の停止は
/// `CheckFailure::Stopped` で返す。根が無ければ `MissingRoot` で断る。
pub fn check_certificate_list<S: ActionSink>(
    premises: &[Pred],
    goal: &Pred,
    certificate: &CertificateTree,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), CheckFailure> {
    let Some(root) = certificate.root() else {
        return Err(malformed(Malformation::MissingRoot));
    };
    let (mut chain, head) = Premises::from_slice(premises, PHASE, meter)?;
    let mut goals = Goals::new();
    let mut tasks = vec![Task {
        certificate: root,
        premises: head,
        goal: None,
    }];
    while let Some(task) = tasks.pop() {
        // 証明書の節を一つ読む仕事を、読む直前に数える。
        meter
            .work(PHASE, Operation::Node)
            .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
        let Some(node) = certificate.certificate(task.certificate) else {
            return Err(malformed(Malformation::CrossReferenceOutOfRange));
        };
        let current_goal = match task.goal {
            None => goal,
            Some(index) => goals
                .get(index)
                .ok_or_else(|| malformed(Malformation::GoalMismatch))?,
        };
        match node {
            CertificateNode::Use(index) => {
                // Lean の `Φ[i]?` が none なら拒否する。
                let some = chain.get(task.premises, *index, PHASE, meter)?;
                let Some(premise) = some else {
                    return Err(malformed(Malformation::ReferenceOutOfRange));
                };
                if !pred_eq(premise, current_goal, PHASE, meter)
                    .map_err(|stop| stopped(Malformation::UsePredicateMismatch, stop))?
                {
                    return Err(malformed(Malformation::UsePredicateMismatch));
                }
            }
            CertificateNode::Leaf(leaf) => {
                // Lean と同じく、結論の一致を先に、葉の raw の検査を後に読む。
                if !pred_eq(&leaf.predicate, current_goal, PHASE, meter)
                    .map_err(|stop| stopped(Malformation::GoalMismatch, stop))?
                {
                    return Err(malformed(Malformation::GoalMismatch));
                }
                let accepted = {
                    // 事実の i 番目は、その位置の前提を写したものである。参照された
                    // 番号だけを写し、範囲外は `Ok(None)` にする（Lean の `Φ[i]?`）。
                    let mut read =
                        |index: u32, m: &mut StepMeter<'_, S>| -> Result<Option<Pred>, ProofStop> {
                            match chain.get(task.premises, index, PHASE, m) {
                                Ok(Some(predicate)) => clone_pred(predicate, PHASE, m).map(Some),
                                Ok(None) => Ok(None),
                                Err(CheckFailure::Stopped(stop)) => Err(stop),
                                Err(CheckFailure::Malformed(_)) => Err(ProofStop::Malformed),
                            }
                        };
                    check_raw(leaf, &mut read, PHASE, meter)
                        .map_err(|stop| stopped(Malformation::LeafRejected, stop))?
                };
                if !accepted {
                    return Err(malformed(Malformation::LeafRejected));
                }
            }
            CertificateNode::Substitute {
                predicate,
                left,
                right,
                eq,
                proof,
                mode,
            } => {
                // Lean と同じ順に、結論の一致、等号の証拠、位置、子を確かめる。
                let opened_right = open_pred(predicate, right, PHASE, meter)
                    .map_err(|stop| stopped(Malformation::GoalMismatch, stop))?;
                if !pred_eq(current_goal, &opened_right, PHASE, meter)
                    .map_err(|stop| stopped(Malformation::GoalMismatch, stop))?
                {
                    return Err(malformed(Malformation::GoalMismatch));
                }
                // 等号の証拠には、`Hyp` が読む番号を引く入口を渡す。最初の `Hyp`
                // でその位置の述語への参照の列を一度だけ作り、以後は番号で引く。
                // 前提の列を写さないので、使用数は前提の数と `Hyp` の数の和に比例する。
                let mut column: Option<Vec<&Pred>> = None;
                let mut read =
                    |index: u32, m: &mut StepMeter<'_, S>| -> Result<Option<&Pred>, CheckFailure> {
                        if column.is_none() {
                            column = Some(chain.column(task.premises, PHASE, m)?);
                        }
                        Ok(column.as_ref().and_then(|column| {
                            usize::try_from(index)
                                .ok()
                                .and_then(|index| column.get(index).copied())
                        }))
                    };
                check_eq_with(&mut read, *mode, left, right, certificate, *eq, meter)?;
                let allowed = rewrite_position(predicate, *mode, meter)
                    .map_err(|stop| stopped(Malformation::RewritePosition, stop))?;
                if !allowed {
                    return Err(malformed(Malformation::RewritePosition));
                }
                // 子の結論は `p.open t` であり、前提の列は変えない。
                let opened_left = open_pred(predicate, left, PHASE, meter)
                    .map_err(|stop| stopped(Malformation::GoalMismatch, stop))?;
                let goal_index = goals.push(opened_left, PHASE, meter)?;
                tasks.push(Task {
                    certificate: *proof,
                    premises: task.premises,
                    goal: Some(goal_index),
                });
            }
            CertificateNode::Consume(next) => {
                // Lean の `p::q::rest` の順を保つ。右の子の節を先に作り、その先頭へ
                // 左の子の節を足す。
                let (left, right, rest) = match chain.peek(task.premises) {
                    Some(Pred::And(left, right)) => {
                        (left.as_ref(), right.as_ref(), chain.tail(task.premises))
                    }
                    _ => return Err(malformed(Malformation::WrongTodoShape)),
                };
                let right_node = chain.cons(rest, right, PHASE, meter)?;
                let left_node = chain.cons(Some(right_node), left, PHASE, meter)?;
                tasks.push(Task {
                    certificate: *next,
                    premises: Some(left_node),
                    goal: task.goal,
                });
            }
            CertificateNode::Cases(left, right) => {
                // 左の枝が先に読まれる（Lean の `&&`）。右の枝は同じ尾から始める。
                let (left_todo, right_todo, rest) = match chain.peek(task.premises) {
                    Some(Pred::Or(left, right)) => {
                        (left.as_ref(), right.as_ref(), chain.tail(task.premises))
                    }
                    _ => return Err(malformed(Malformation::WrongTodoShape)),
                };
                let left_node = chain.cons(rest, left_todo, PHASE, meter)?;
                let right_node = chain.cons(rest, right_todo, PHASE, meter)?;
                tasks.push(Task {
                    certificate: *right,
                    premises: Some(right_node),
                    goal: task.goal,
                });
                tasks.push(Task {
                    certificate: *left,
                    premises: Some(left_node),
                    goal: task.goal,
                });
            }
            CertificateNode::Discard(next) => {
                // Lean の `_::rest` の腕。空の列は拒否する。
                if chain.peek(task.premises).is_none() {
                    return Err(malformed(Malformation::WrongTodoShape));
                }
                let rest = chain.tail(task.premises);
                tasks.push(Task {
                    certificate: *next,
                    premises: rest,
                    goal: task.goal,
                });
            }
            CertificateNode::Refute(reference) => {
                // Lean の `.refute` の腕。分解した前提を一つの連言へ戻し、
                // `Certificate.keys`（前提の鍵 ++ 結論の鍵 ++ 反証の鍵）を作り、
                // `and premise (not goal)` を偽の極性で正規化してから反証を辿る。
                let premise = chain.rebuild(task.premises, PHASE, meter)?;
                let mut key_terms = Vec::new();
                pred_linear_keys(&premise, &mut key_terms, PHASE, meter)
                    .map_err(|stop| stopped(Malformation::KeyOutOfRange, stop))?;
                pred_linear_keys(current_goal, &mut key_terms, PHASE, meter)
                    .map_err(|stop| stopped(Malformation::KeyOutOfRange, stop))?;
                refutation_keys(certificate, *reference, &mut key_terms, PHASE, meter)?;
                let keys = KeyTable::from_keys(key_terms, PHASE, meter)
                    .map_err(|stop| stopped(Malformation::KeyOutOfRange, stop))?;
                let goal_copy = clone_pred(current_goal, PHASE, meter)
                    .map_err(|stop| stopped(Malformation::NormalizeFailed, stop))?;
                // `not goal` と `and premise (not goal)` の二節を作る。
                meter
                    .work(PHASE, Operation::Element)
                    .map_err(|stop| stopped(Malformation::NormalizeFailed, stop))?;
                meter
                    .work(PHASE, Operation::Element)
                    .map_err(|stop| stopped(Malformation::NormalizeFailed, stop))?;
                let formula =
                    Pred::And(Box::new(premise), Box::new(Pred::Not(Box::new(goal_copy))));
                let mut arena = NnfArena::new();
                let start = normalize(&keys, &formula, false, &mut arena, PHASE, meter)
                    .map_err(|stop| stopped(Malformation::NormalizeFailed, stop))?;
                let Some(start) = start else {
                    return Err(malformed(Malformation::NormalizeFailed));
                };
                refute(&keys, start, &mut arena, certificate, *reference, meter)?;
            }
        }
    }
    Ok(())
}

/// `CertificateKernel.check (ofConjuncts premises) goal c`。
///
/// 前提を `Pred.ofConjuncts` で一つの連言に組み直してから `Pred.conjuncts` で分け、
/// [`check_certificate_list`] へ渡す（Lean の `LogicCertificate.result` が使う入口）。
/// `ofConjuncts` の連言を経ずに各前提の連言の葉を左から並べた列は、組み直してから
/// 分けた列と同じである（`Pred.conjuncts (Pred.ofConjuncts ps) = ps.flatMap
/// Pred.conjuncts`）。組み直しの連言はその場では作らず、葉の列を直接作る。
pub fn check_certificate<S: ActionSink>(
    premises: &[Pred],
    goal: &Pred,
    certificate: &CertificateTree,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), CheckFailure> {
    let mut flat = Vec::new();
    for premise in premises {
        let mut leaves = conjuncts(premise, PHASE, meter)
            .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
        flat.append(&mut leaves);
    }
    check_certificate_list(&flat, goal, certificate, meter)
}
