//! 判定の入口（設計書 01-12「Surface checking and acceptance with refinements」）。
//!
//! 葉の問い合わせ一つを受け、入力の節を数えて前提と結論の sort を問い合わせの
//! sort で検査する。結論が `listValueLength` の候補そのものならその葉を、閉じて真なら
//! `closed` の葉を書き、他は探索する。探索が
//! 閉じた証明書は、探索と同じ計上器で検査器に通し、受理したときだけ `Proved` と
//! する。開いた枝の候補は反例の実現に渡し、実現できたときだけ `Refuted` とする。
//! 五つの結果（`Proved`・`Refuted`・`Unproved`・`Unknown`・`Rejected`）を区別し、
//! steps の超過はどの段でも `Unknown(StepsExhausted)` にする（設計書 01-12
//! 「Surface checking and acceptance with refinements」）。
//!
//! sort の検査は問い合わせの条件であり、判定の結果ではない。誤った問い合わせは
//! `QueryError::IllSorted` として返し、証明書の拒否（`Decision::Rejected`）と
//! 混ぜない。検査器は Lean の raw の `CertificateKernel.check` だけを行い、
//! 前提と結論の sort はこの入口で確かめる（設計書 01-12「Surface checking and acceptance with
//! refinements」）。
//!
//! 計上は `Phase::Input`（入力の節の数と sort の検査）、`Phase::WriteCertificate`
//! （閉じた結論の葉の生成）、`Phase::Search`（探索）、`Phase::Realize`（反例の
//! 実現）、`Phase::CheckCertificate`（検査器）で行う。後始末は `with_meter` の
//! 終わりに予約を破棄して数える。同じ問い合わせでも、閉じた結論なら探索を
//! 走らせない（設計書 01-12「Surface checking and acceptance with refinements」）。

use super::certificate::{
    BuiltinLemma, CertificateNode, CertificateTree, CheckFailure, Malformation, PreparedLeaf,
};
use super::closed::closed_true;
use super::kernel::check_certificate;
use super::outcome::{Decision, ProofMeasures, ProofOutcome, UnknownReason};
use super::projection;
use super::query::{LogicQuery, QueryError, StepLimit};
use super::realize::realize;
use super::search::{SearchResult, search};
use super::steps::{
    ActionSink, NoRecord, Operation, Phase, ProofStop, STEPS_VERSION, StepMeter, with_meter,
};
use super::term::{check_sorts, clone_pred, clone_term, pred_size};
use crate::types::refine::{Measure, Pred, Term};

/// 入力の検査の段。入力の節の数と sort の検査をこの段で数える。
const INPUT_PHASE: Phase = Phase::Input;

/// 閉じた結論の葉を書く段。
const CLOSED_PHASE: Phase = Phase::WriteCertificate;

/// 葉の問い合わせ一つを判定する。
///
/// 問い合わせの入力の節を数え、前提と結論の sort を問い合わせの sort で検査する。
/// 結論が `listValueLength` の候補そのものならその葉を、閉じて真なら `closed` の葉を
/// 書き、他は探索する。証明書が閉じたら、
/// 同じ計上器で検査器に通し、受理したときだけ `Proved` を返す。開いた枝の候補は
/// 反例の実現に渡す。sort の誤りだけを `QueryError` で返し、steps の超過は
/// `Unknown(StepsExhausted)` の結果にする。
pub fn decide(query: &LogicQuery, limit: StepLimit) -> Result<ProofOutcome, QueryError> {
    decide_with_sink(query, limit, NoRecord).map(|(outcome, _sink)| outcome)
}

/// 操作の記録を取る版（交換の書き出しとテスト）。判定は [`decide`] と同じで、
/// 操作の記録先 `sink` を返す。
pub fn decide_recorded<S: ActionSink>(
    query: &LogicQuery,
    limit: StepLimit,
    sink: S,
) -> Result<(ProofOutcome, S), QueryError> {
    decide_with_sink(query, limit, sink)
}

/// 計上器を作って判定し、後始末の後の使用数と記録先を結果へ添える。
fn decide_with_sink<S: ActionSink>(
    query: &LogicQuery,
    limit: StepLimit,
    sink: S,
) -> Result<(ProofOutcome, S), QueryError> {
    let (result, usage, sink) = with_meter(limit.value, sink, |meter| {
        let mut measures = ProofMeasures::default();
        let decision = run(query, meter, &mut measures);
        (decision, measures)
    });
    let (decision, measures) = result;
    let decision = match decision {
        Ok(decision) => decision,
        // 問い合わせの誤りは判定の結果ではない。計上の結果を捨てて返す。
        Err(RunFailure::Query(error)) => return Err(error),
        Err(RunFailure::Proof(stop)) => decision_from_stop(stop),
    };
    let outcome = ProofOutcome {
        decision,
        usage,
        limit,
        version: STEPS_VERSION,
        measures,
    };
    Ok((outcome, sink))
}

/// 判定の途中で止まった理由。問い合わせの誤りと計上の停止を区別する。
enum RunFailure {
    /// 問い合わせが条件を満たさない（入力の sort の誤り）。
    Query(QueryError),
    /// 計上が止まった（steps の超過か係数の表現外、又は内部の不具合）。
    Proof(ProofStop),
}

impl From<ProofStop> for RunFailure {
    fn from(stop: ProofStop) -> Self {
        RunFailure::Proof(stop)
    }
}

/// 判定の本体。計上器と、途中まで埋めた量を受け取る。
///
/// 停止したときも、それまでに数えた量を `measures` に残す。返す `Decision` は
/// 受理を決めず、検査器の結果だけが `Proved` を決める。
fn run(
    query: &LogicQuery,
    meter: &mut StepMeter<'_, impl ActionSink>,
    measures: &mut ProofMeasures,
) -> Result<Decision, RunFailure> {
    // (1) 入力の節を数え、前提と結論の sort を問い合わせの sort で検査する。
    let input_nodes = inspect(query, meter)?;
    measures.input_nodes = input_nodes;

    let projected = if query.sorts.has_integer_projections() {
        Some(projection::predicates(query, Phase::Normalize, meter)?)
    } else {
        None
    };
    let (premises, goal) = match &projected {
        Some((premises, goal)) => (premises.as_slice(), goal),
        None => (query.premises.as_slice(), &query.goal),
    };

    // (2) 結論が登録済みの補題 `listValueLength` の候補そのもの（要素を並べた
    // リストの値の長さが位置の数に等しい）なら、その葉一枚の証明書を書く。閉じた
    // 評価・前提の正規化・探索を走らせないので、前提に無関係な大きな定数があっても
    // 係数の表現で止まらず、閉じた評価で上限を使い切ることもない（設計書 02-05
    // 「Implication decision procedure」）。証明書は他の経路と同じく検査器に通す。
    if let Some(leaf) = list_value_length_goal(goal, meter)? {
        let tree = match single_leaf(leaf, meter)? {
            Ok(tree) => tree,
            Err(malformation) => return Ok(Decision::Rejected(malformation)),
        };
        measures.certificate_nodes = tree.node_count();
        return Ok(checked_decision(query, tree, meter));
    }

    // (3) 結論が閉じて真なら、`closed` の葉を書く。探索は走らせない。
    if closed_true(goal, CLOSED_PHASE, meter)? {
        let tree = match closed_leaf(goal, meter)? {
            Ok(tree) => tree,
            // 節の生成と根の決定は空の木で失敗しない。失敗したら、証明書の形の
            // 不変条件が破れたことを表すので、受理の側の値で埋めずに拒否する。
            Err(malformation) => return Ok(Decision::Rejected(malformation)),
        };
        measures.certificate_nodes = tree.node_count();
        return Ok(checked_decision(query, tree, meter));
    }

    // (4) 他は探索する。探索の量は入力の節の数と別の欄に写す。探索も入力の節を
    // 数えるが、それは同じ入力の二度目の走査であり、入力の制約の数は入口で
    // 数えた値のままにする（入力・生成・最終の量を混ぜない）。
    let mut search_measures = ProofMeasures::default();
    let result = search(premises, goal, &query.sorts, meter, &mut search_measures);
    measures.generated_constraints = search_measures.generated_constraints;
    measures.certificate_nodes = search_measures.certificate_nodes;
    measures.appended_facts = search_measures.appended_facts;
    measures.branches = search_measures.branches;

    match result {
        // (5) 閉じた証明書は、同じ計上器で検査器に通す。
        SearchResult::Closed(tree) => Ok(checked_decision(query, tree, meter)),
        // (6) 開いた枝の候補は反例の実現に渡す。実現できたときだけ反例と呼ぶ。
        SearchResult::Open(candidate) => match realize(query, candidate, meter)? {
            Ok(counterexample) => Ok(Decision::Refuted(counterexample)),
            Err(candidate) => Ok(Decision::Unproved(candidate)),
        },
        SearchResult::Stopped(stop) => Err(RunFailure::Proof(stop)),
    }
}

/// 入力の節の数を数え、前提と結論の sort を問い合わせの sort で検査する。
///
/// 節の数は入力の述語と項の節であり、位置（`None` を含む）も一つずつ数える。
/// sort の検査は `Pred::check_sorts` と同じ規則を同じ順に確かめる。誤りは最初の
/// 一つだけを返す（署名の `QueryError::IllSorted`）。
fn inspect(
    query: &LogicQuery,
    meter: &mut StepMeter<'_, impl ActionSink>,
) -> Result<u64, RunFailure> {
    let mut input_nodes: u64 = 0;
    for premise in &query.premises {
        let size = pred_size(premise, INPUT_PHASE, meter)?;
        input_nodes = input_nodes.checked_add(size).ok_or(ProofStop::Malformed)?;
    }
    let goal_size = pred_size(&query.goal, INPUT_PHASE, meter)?;
    input_nodes = input_nodes
        .checked_add(goal_size)
        .ok_or(ProofStop::Malformed)?;

    for premise in &query.premises {
        if let Err(error) = check_sorts(premise, &query.sorts, INPUT_PHASE, meter)? {
            return Err(RunFailure::Query(QueryError::IllSorted(error)));
        }
    }
    if let Err(error) = check_sorts(&query.goal, &query.sorts, INPUT_PHASE, meter)? {
        return Err(RunFailure::Query(QueryError::IllSorted(error)));
    }
    Ok(input_nodes)
}

/// 閉じた結論を `closed` の葉一つで閉じる証明書を作る。
///
/// 葉の述語は結論の写しであり、引数と参照を持たない。`closed` の葉は Lean と
/// 同じく未使用の引数と参照を許すが、この入口は空の引数と参照で書く
/// （設計書 01-12「Surface checking and acceptance with refinements」）。
fn closed_leaf(
    goal: &crate::types::refine::Pred,
    meter: &mut StepMeter<'_, impl ActionSink>,
) -> Result<Result<CertificateTree, Malformation>, ProofStop> {
    let predicate = clone_pred(goal, CLOSED_PHASE, meter)?;
    single_leaf(
        PreparedLeaf {
            predicate,
            lemma: BuiltinLemma::Closed,
            arguments: Vec::new(),
            references: Vec::new(),
        },
        meter,
    )
}

/// 結論が `List.length(listValue slots) = n`（n が位置の数）なら、その結論を述語とし、
/// リストの値を引数とする `listValueLength` の葉を作る。形を見る一歩と長さの比較を
/// 数え、葉を作るときは結論と引数の複製と、引数列への追加を数える。形が違うか長さが違えば `None` を返し、
/// 通常の経路へ進む。葉を受理するかは検査器が `builtin::check_raw` で決める。
fn list_value_length_goal(
    goal: &crate::types::refine::Pred,
    meter: &mut StepMeter<'_, impl ActionSink>,
) -> Result<Option<PreparedLeaf>, ProofStop> {
    meter.work(CLOSED_PHASE, Operation::Node)?;
    let Pred::Eq(Term::Measure(Measure::ListLength, list), Term::Integer(length)) = goal else {
        return Ok(None);
    };
    let Term::ListValue(slots) = list.as_ref() else {
        return Ok(None);
    };
    meter.work(CLOSED_PHASE, Operation::CompareWord)?;
    if i128::try_from(slots.len()).ok() != Some(*length) {
        return Ok(None);
    }
    let predicate = clone_pred(goal, CLOSED_PHASE, meter)?;
    let argument = clone_term(list, CLOSED_PHASE, meter)?;
    // 引数列に一要素を足す仕事を、項の複製とは別に数える（探索が葉を作るときと同じ粒度）。
    meter.work(CLOSED_PHASE, Operation::Element)?;
    Ok(Some(PreparedLeaf {
        predicate,
        lemma: BuiltinLemma::ListValueLength,
        arguments: vec![argument],
        references: Vec::new(),
    }))
}

/// 葉一枚を根とする証明書を作る。
fn single_leaf(
    leaf: PreparedLeaf,
    meter: &mut StepMeter<'_, impl ActionSink>,
) -> Result<Result<CertificateTree, Malformation>, ProofStop> {
    let mut tree = CertificateTree::new();
    let index = match tree.push_certificate(CertificateNode::Leaf(Box::new(leaf)), meter)? {
        Ok(index) => index,
        Err(malformation) => return Ok(Err(malformation)),
    };
    match tree.set_root(index, meter)? {
        Ok(()) => Ok(Ok(tree)),
        Err(malformation) => Ok(Err(malformation)),
    }
}

/// 検査器の結果を五つの結果へ写す。
///
/// 受理は `Proved`、拒否は `Rejected`、steps と係数の表現による停止は `Unknown`
/// とする。検査器の停止に `ProofStop::Malformed` は入らない（検査器の約束）。
/// 来たときは検査器と探索の不変条件が破れているので、`Unknown` に丸めず、
/// 内部の不具合を表す拒否の分類で返す。
fn checked_decision(
    query: &LogicQuery,
    tree: CertificateTree,
    meter: &mut StepMeter<'_, impl ActionSink>,
) -> Decision {
    let result = if query.sorts.has_integer_projections() {
        // 探索で作った項を再利用せず、元の前提と結論から検査用の項を作り直す。
        match projection::predicates(query, Phase::CheckCertificate, meter) {
            Ok((premises, goal)) => check_certificate(&premises, &goal, &tree, meter),
            Err(stop) => return decision_from_stop(stop),
        }
    } else {
        check_certificate(&query.premises, &query.goal, &tree, meter)
    };
    match result {
        Ok(()) => Decision::Proved { certificate: tree },
        Err(failure) => decision_from_check(failure),
    }
}

/// 検査器の失敗を五つの結果へ写す。
fn decision_from_check(failure: CheckFailure) -> Decision {
    match failure {
        CheckFailure::Malformed(malformation) => Decision::Rejected(malformation),
        CheckFailure::Stopped(stop) => decision_from_stop(stop),
    }
}

/// 計上の停止を五つの結果へ写す。
///
/// steps の超過と係数の表現外だけが `Unknown` の理由である。`Malformed` は
/// 探索・実現・入口の内部の不変条件が破れたことを表し、通常の入力では届かない。
/// これを `Unknown` に丸めず、`Malformation::Internal`（Lean に無い処理系の
/// 不具合の分類）で拒否として返す。
fn decision_from_stop(stop: ProofStop) -> Decision {
    match stop {
        ProofStop::StepsExhausted => Decision::Unknown(UnknownReason::StepsExhausted),
        ProofStop::CoefficientRepresentation => {
            Decision::Unknown(UnknownReason::CoefficientRepresentation)
        }
        ProofStop::Malformed => Decision::Rejected(Malformation::Internal),
    }
}

#[cfg(test)]
mod tests {
    // 判定の入口が、入力の sort を問い合わせの条件として確かめ、閉じた結論の葉を
    // 使い、探索の後に同じ計上器で検査器を走らせ、五つの結果と量を区別することを
    // 確かめる。テストの失敗は panic で表す（AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::base::{BindingId, NodeId};
    use crate::proof::certificate::{CertIx, Linear, LinearStep, RefIx, RefutationNode};
    use crate::proof::outcome::{Candidate, UnrealizedReason};
    use crate::proof::query::{DEFAULT_PROOF_STEPS, LimitSource, VarSorts};
    use crate::proof::steps::{Action, ActionLog, Operation};
    use crate::types::refine::{
        Comparison, Measure, Pred, Sort, SortError, Term, TermVar, regex_match_app,
        regex_pattern_app,
    };
    use crate::types::scope;

    /// 束縛の番号の変数。
    fn var(index: u32) -> Term {
        Term::Var(TermVar::Bound(index))
    }

    /// 整数の項。
    fn int(value: i128) -> Term {
        Term::Integer(value)
    }

    /// `left ≤ right`。
    fn le(left: Term, right: Term) -> Pred {
        Pred::Le(left, right)
    }

    fn compare(sort: Sort, op: Comparison, left: Term, right: Term) -> Pred {
        Pred::Compare {
            sort,
            op,
            left,
            right,
        }
    }

    /// `left ∨ right`。
    fn or(left: Pred, right: Pred) -> Pred {
        Pred::Or(Box::new(left), Box::new(right))
    }

    /// `TermVar::Bound(0)` を整数とする sort の表。
    fn integer_sorts() -> VarSorts {
        let mut sorts = VarSorts::new();
        sorts.insert(TermVar::Bound(0), Sort::Integer).unwrap();
        sorts
    }

    /// 上限を既定の出どころで作る。
    fn limit(value: u64) -> StepLimit {
        StepLimit {
            value,
            source: LimitSource::Default,
        }
    }

    /// 判定を実行し、問い合わせの誤りは失敗させる。
    fn run_query(query: &LogicQuery, limit: StepLimit) -> ProofOutcome {
        decide(query, limit).expect("問い合わせの検査が通らなかった")
    }

    /// 記録を取りながら判定を実行する。
    fn run_recorded(query: &LogicQuery, limit: StepLimit) -> (ProofOutcome, ActionLog) {
        decide_recorded(query, limit, ActionLog::default()).expect("問い合わせの検査が通らなかった")
    }

    /// `CertificateKernelExamples.twice` の問い合わせ（`x ≤ 5`・`2x ≤ 10`）。
    ///
    /// `ProofReplayExamples` の `accountedStop`・`accountedSuccess` の行が使う
    /// 前提と結論と同じ形である。
    fn twice_query() -> LogicQuery {
        LogicQuery {
            premises: vec![le(var(0), int(5))],
            goal: le(Term::Scale(2, Box::new(var(0))), int(10)),
            sorts: integer_sorts(),
        }
    }

    // 関門: 空の List の長さを使う開いた等式を、前提なしで本番の上限内に証明する。
    #[test]
    fn empty_list_length_proves_additive_identity() {
        let length = |term| Term::Measure(Measure::ListLength, Box::new(term));
        let xs_length = length(var(0));
        let empty_length = length(Term::ListValue(Vec::new()));
        let mut sorts = VarSorts::new();
        sorts.insert(TermVar::Bound(0), Sort::List).unwrap();
        let query = LogicQuery {
            premises: Vec::new(),
            goal: Pred::Eq(
                Term::Add(Box::new(empty_length), Box::new(xs_length.clone())),
                xs_length,
            ),
            sorts,
        };

        let (outcome, log) = run_recorded(&query, limit(DEFAULT_PROOF_STEPS));

        let Decision::Proved { certificate } = outcome.decision else {
            panic!("空リストの長さが証明されなかった: {:?}", outcome.decision);
        };
        let (replay, _, _) = with_meter(DEFAULT_PROOF_STEPS, NoRecord, |meter| {
            check_certificate(&query.premises, &query.goal, &certificate, meter)
        });
        assert_eq!(replay, Ok(()));
        assert_eq!(outcome.usage.reserved, 0);
        assert_eq!(
            outcome.usage.used,
            u64::try_from(log.actions.len()).unwrap()
        );

        // 各枝で、鍵の照合と項の二節の複製に続けて、0 と等式を作る二操作を計上する。
        // 末尾の Node は閉じた述語の検査の開始である。
        let lemma_actions = [
            Operation::CompareWord,
            Operation::Node,
            Operation::Node,
            Operation::Element,
            Operation::Element,
            Operation::Element,
            Operation::Element,
            Operation::Node,
        ]
        .map(|op| Action::Work {
            phase: Phase::Search,
            op,
        });
        assert_eq!(
            log.actions
                .windows(lemma_actions.len())
                .filter(|actions| *actions == lemma_actions)
                .count(),
            2,
            "二つの枝で空リストの長さの等式を作る操作を計上する"
        );
    }

    /// 探索が閉じ、検査器が同じ計上器で受理したときだけ `Proved` になることを
    /// 確かめる。
    ///
    /// 記録には探索の段と検査器の段の操作が同じ計上器の順に並ぶ。記録した操作の
    /// 数が使用数と一致するので、検査器が別の計上器で走ったなら、この一致か
    /// 検査器の操作の欠落で落ちる。
    #[test]
    fn checker_runs_after_search_with_same_meter() {
        let query = twice_query();
        let (outcome, log) = run_recorded(&query, limit(u64::MAX));

        let Decision::Proved { certificate } = &outcome.decision else {
            panic!("探索と検査が証明しなかった: {:?}", outcome.decision);
        };
        assert_eq!(certificate.node_count(), outcome.measures.certificate_nodes);
        assert_eq!(outcome.usage.reserved, 0, "後始末の後の予約数");
        assert_eq!(outcome.usage.limit, u64::MAX);
        assert_eq!(outcome.limit, limit(u64::MAX));

        let mut search_actions: u64 = 0;
        let mut checker_actions: u64 = 0;
        let mut first_search = None;
        let mut first_checker = None;
        for (index, action) in log.actions.iter().enumerate() {
            match action {
                Action::Work { phase, .. } => match phase {
                    Phase::Search => {
                        search_actions = search_actions.saturating_add(1);
                        first_search = first_search.or(Some(index));
                    }
                    Phase::CheckCertificate => {
                        checker_actions = checker_actions.saturating_add(1);
                        first_checker = first_checker.or(Some(index));
                    }
                    Phase::Input
                    | Phase::Normalize
                    | Phase::Realize
                    | Phase::WriteCertificate
                    | Phase::Cleanup => {}
                },
                Action::Create(_) | Action::Destroy { .. } => {}
            }
        }
        assert!(search_actions > 0, "探索の操作が記録に無い");
        assert!(checker_actions > 0, "検査器の操作が同じ計上器の記録に無い");
        assert!(
            first_search.expect("探索の操作") < first_checker.expect("検査器の操作"),
            "検査器は探索の後に走る"
        );
        // 一つの操作は使用数を一つ増やす（生成は使用数と予約数を一つずつ、
        // 破棄は使用数を一つ増やして予約数を一つ減らす）。記録の数と使用数が
        // 一致するので、記録と使用数は同じ計上器のものである。
        assert_eq!(
            outcome.usage.used,
            u64::try_from(log.actions.len()).expect("操作の数")
        );
    }

    /// 証明書の反証の木から `Combine` の段を集める。番号は明示の積み重ねで辿る。
    fn combine_steps(tree: &CertificateTree) -> Vec<(Vec<(u32, i128)>, Linear)> {
        let mut found = Vec::new();
        let Some(CertificateNode::Refute(root)) = tree.certificate(CertIx(0)) else {
            return found;
        };
        let mut pending = vec![*root];
        while let Some(index) = pending.pop() {
            match tree.refutation(index) {
                Some(RefutationNode::Derive(step, next)) => {
                    if let LinearStep::Combine { terms, expected } = step {
                        found.push((terms.clone(), expected.clone()));
                    }
                    pending.push(*next);
                }
                Some(
                    RefutationNode::Consume(next)
                    | RefutationNode::DiscardTodo(next)
                    | RefutationNode::DiscardFact(_, next)
                    | RefutationNode::Builtin(_, next),
                ) => pending.push(*next),
                Some(
                    RefutationNode::Cases(left, right) | RefutationNode::Split { left, right, .. },
                ) => {
                    pending.push(*left);
                    pending.push(*right);
                }
                Some(RefutationNode::CloseLinear(_) | RefutationNode::CloseAtom { .. }) | None => {}
            }
        }
        found
    }

    /// 探索が閉じた後に検査器の計上が尽きたら、証明書を `Proved` にせず
    /// `Unknown(StepsExhausted)` にすることを確かめる。
    ///
    /// 上限は、探索の操作が全て収まり、検査器の最初の操作が収まらない最小の値に
    /// する。その上限では、探索の記録が上限なしの実行の接頭辞と一致し、検査器の
    /// 操作は一つも記録されない。検査器を走らせない実装は `Proved` になり、
    /// 探索を最初から止める実装は接頭辞の一致で落ちる。
    #[test]
    fn steps_exhausted_in_checker_is_unknown() {
        let query = twice_query();
        let (full, log) = run_recorded(&query, limit(u64::MAX));
        assert!(full.decision.is_proved(), "上限なしで証明できなかった");

        let first_checker = log
            .actions
            .iter()
            .position(|action| {
                matches!(
                    action,
                    Action::Work {
                        phase: Phase::CheckCertificate,
                        ..
                    }
                )
            })
            .expect("検査器の操作が記録に無い");
        assert!(first_checker > 0, "検査器が探索より先に走った");

        // 検査器の直前での使用数と予約数の和。作業は一つ、生成は二つ増やす。
        let mut required: u64 = 0;
        for action in &log.actions[..first_checker] {
            match action {
                Action::Work { .. } => required = required.saturating_add(1),
                Action::Create(_) => required = required.saturating_add(2),
                Action::Destroy { .. } => {}
            }
        }

        let (limited, limited_log) = run_recorded(&query, limit(required));
        assert_eq!(
            limited.decision,
            Decision::Unknown(UnknownReason::StepsExhausted),
            "検査器の停止が Unknown(StepsExhausted) でない"
        );
        assert_eq!(limited.usage.reserved, 0);
        // 探索は上限なしの実行と同じ接頭辞を記録し、検査器の操作は記録しない。
        assert_eq!(
            &limited_log.actions[..first_checker],
            &log.actions[..first_checker],
            "上限で探索の接頭辞が変わった"
        );
        assert!(
            !limited_log.actions.iter().any(|action| matches!(
                action,
                Action::Work {
                    phase: Phase::CheckCertificate,
                    ..
                }
            )),
            "検査器の操作が記録された"
        );
    }

    /// 入力の制約・生成した制約・最終の証明書の節・事実への追記・枝の数を、
    /// 別の欄に数えることを確かめる。
    ///
    /// 前提 `(0 ≤ −1) ∨ (0 ≤ −2)`・結論 `false` の入力は、述語と項の節が 8、
    /// 探索の線形式が 2、最終の証明書の節が 9、事実への追記が 2、枝が 2 である。
    /// 入力の欄が探索の数え直しで二重になっていないこと（16 でないこと）も見る。
    #[test]
    fn measures_separate_input_generated_and_final() {
        let query = LogicQuery {
            premises: vec![or(le(int(0), int(-1)), le(int(0), int(-2)))],
            goal: Pred::False,
            sorts: VarSorts::new(),
        };
        let outcome = run_query(&query, limit(u64::MAX));
        let Decision::Proved { certificate } = &outcome.decision else {
            panic!("定数の矛盾が証明されなかった: {:?}", outcome.decision);
        };
        assert_eq!(
            outcome.measures,
            ProofMeasures {
                input_nodes: 8,
                generated_constraints: 2,
                certificate_nodes: 9,
                appended_facts: 2,
                branches: 2,
            },
            "入力・生成・最終の量が混ざっている"
        );
        assert_eq!(outcome.measures.certificate_nodes, certificate.node_count());
        assert!(
            outcome.usage.used >= outcome.measures.input_nodes,
            "使用数が入力の節の数より少ない"
        );
        assert_eq!(outcome.usage.limit, outcome.limit.value);
    }

    /// 結論が閉じて真なら、探索を走らせずに `closed` の葉だけで証明することを
    /// 確かめる。
    ///
    /// 証明書は `closed` の葉一つで、反証の節を持たない。記録には探索と正規化の
    /// 操作が無く、葉を書く段と検査器の段がある。
    #[test]
    fn closed_goal_uses_closed_leaf() {
        let query = LogicQuery {
            premises: Vec::new(),
            goal: le(int(1), int(2)),
            sorts: VarSorts::new(),
        };
        let (outcome, log) = run_recorded(&query, limit(u64::MAX));
        let Decision::Proved { certificate } = &outcome.decision else {
            panic!("閉じた結論が証明されなかった: {:?}", outcome.decision);
        };
        assert_eq!(certificate.node_count(), 1, "閉じた葉は一節である");
        assert_eq!(certificate.root(), Some(CertIx(0)));
        assert!(
            certificate.refutation(RefIx(0)).is_none(),
            "反証の節を作った"
        );
        let Some(CertificateNode::Leaf(leaf)) = certificate.certificate(CertIx(0)) else {
            panic!("根が葉でない");
        };
        assert_eq!(leaf.lemma, BuiltinLemma::Closed);
        assert_eq!(leaf.predicate, query.goal);
        assert!(leaf.arguments.is_empty());
        assert!(leaf.references.is_empty());

        assert_eq!(
            outcome.measures,
            ProofMeasures {
                input_nodes: 3,
                generated_constraints: 0,
                certificate_nodes: 1,
                appended_facts: 0,
                branches: 0,
            },
            "閉じた結論で探索の量が増えている"
        );
        assert!(
            !log.actions.iter().any(|action| matches!(
                action,
                Action::Work {
                    phase: Phase::Search,
                    ..
                } | Action::Work {
                    phase: Phase::Normalize,
                    ..
                }
            )),
            "閉じた結論で探索か正規化を走らせた"
        );
        assert!(log.actions.iter().any(|action| matches!(
            action,
            Action::Work {
                phase: Phase::WriteCertificate,
                ..
            }
        )));
        assert!(log.actions.iter().any(|action| matches!(
            action,
            Action::Work {
                phase: Phase::CheckCertificate,
                ..
            }
        )));
    }

    /// 検査器が証明書を断ったとき、`Unknown` に丸めず既存の拒否の分類で返すことを
    /// 確かめる。
    ///
    /// 根の無い証明書は `MissingRoot` で断られる。これを打ち切りに写すと、探索の
    /// 不具合が利用者には steps の不足として見えるので、拒否のまま返す。
    #[test]
    fn checker_refusal_is_rejected_not_unknown() {
        let query = LogicQuery {
            premises: Vec::new(),
            goal: Pred::False,
            sorts: VarSorts::new(),
        };
        let (decision, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            checked_decision(&query, CertificateTree::new(), meter)
        });
        assert_eq!(decision, Decision::Rejected(Malformation::MissingRoot));
        assert_eq!(usage.reserved, 0);
    }

    /// 入口・探索・実現の内部の不具合（`ProofStop::Malformed`）を、`Unknown` に
    /// 丸めず `Rejected(Malformation::Internal)` にする。
    ///
    /// `Malformed` を `Unknown` に写す変異は、この行で落ちる。検査器の停止と
    /// 拒否の両方の入口を通す。
    #[test]
    fn internal_stop_is_rejected_not_unknown() {
        assert_eq!(
            decision_from_stop(ProofStop::Malformed),
            Decision::Rejected(Malformation::Internal)
        );
        let rows = [
            (
                CheckFailure::Stopped(ProofStop::Malformed),
                Decision::Rejected(Malformation::Internal),
            ),
            (
                CheckFailure::Malformed(Malformation::MissingRoot),
                Decision::Rejected(Malformation::MissingRoot),
            ),
            (
                CheckFailure::Stopped(ProofStop::StepsExhausted),
                Decision::Unknown(UnknownReason::StepsExhausted),
            ),
        ];
        for (failure, expected) in rows {
            assert_eq!(decision_from_check(failure), expected);
        }
    }

    /// 前提と結論の sort が問い合わせの sort と合わないとき、判定の結果ではなく
    /// `QueryError::IllSorted` を返すことを確かめる。
    ///
    /// 表の行は、前提の左辺・結論の右辺・束縛の sort の三つの誤りである
    /// （checker-cases.md の行 58 は最初の行）。sort を直した同じ前提は誤りに
    /// ならず、入口が全ての問い合わせを断るのではないことも見る。
    #[test]
    fn ill_sorted_query_is_an_error() {
        let float_premise = Pred::Compare {
            sort: Sort::Float64,
            op: Comparison::Lt,
            left: var(0),
            right: Term::Float64(0.0f64.to_bits()),
        };
        let rows: Vec<(LogicQuery, SortError)> = vec![
            (
                LogicQuery {
                    premises: vec![float_premise.clone()],
                    goal: Pred::False,
                    sorts: integer_sorts(),
                },
                SortError::Mismatch {
                    expected: Sort::Float64,
                    found: Sort::Integer,
                },
            ),
            (
                LogicQuery {
                    premises: Vec::new(),
                    goal: le(var(0), Term::String(std::sync::Arc::from("x"))),
                    sorts: integer_sorts(),
                },
                SortError::Mismatch {
                    expected: Sort::Integer,
                    found: Sort::String,
                },
            ),
            (
                LogicQuery {
                    premises: Vec::new(),
                    goal: le(var(1), int(0)),
                    sorts: integer_sorts(),
                },
                SortError::UnboundVar(TermVar::Bound(1)),
            ),
        ];
        for (query, expected) in rows {
            assert_eq!(
                decide(&query, limit(DEFAULT_PROOF_STEPS)),
                Err(QueryError::IllSorted(expected)),
                "sort の誤りを問い合わせの条件として返さなかった"
            );
        }

        // sort を直せば、入口は問い合わせを受け付ける。
        let mut float_sorts = VarSorts::new();
        float_sorts
            .insert(TermVar::Bound(0), Sort::Float64)
            .unwrap();
        let sorted = LogicQuery {
            premises: vec![float_premise],
            goal: Pred::False,
            sorts: float_sorts,
        };
        assert!(decide(&sorted, limit(DEFAULT_PROOF_STEPS)).is_ok());
    }

    /// `ProofReplayExamples` の `accountedStop`・`accountedSuccess` に当たる行を
    /// 確かめる。行の入口は Lean の `checkAccounted` であり、その再生は raw の
    /// `CertificateKernel.check`（`Certificate.check` ではない）である。
    /// 計上が先に走り、上限 0 では何もできずに打ち切り、十分な上限では同じ
    /// 問い合わせを証明する。上限を十分にした行は、上限なしの実行の使用数を
    /// そのまま上限にして、使用数と上限の一致も見る。
    #[test]
    fn accounted_rows_match_lean() {
        let query = twice_query();

        // `accountedStop`: `checkAccounted 0 [.work .input .readByte] premise goal
        // twice` は `.stopped .stepsExhausted` であり、`Proved` ではない。
        let stopped = run_query(&query, limit(0));
        assert_eq!(
            stopped.decision,
            Decision::Unknown(UnknownReason::StepsExhausted)
        );
        assert_eq!(stopped.usage.limit, 0);
        assert_eq!(stopped.limit.value, 0);

        // `accountedSuccess`: 計上が通れば、同じ証明書の再生が成功する。判定の
        // 入口では探索が証明書を作るので、その使用数を「十分な上限」にする。
        let unlimited = run_query(&query, limit(u64::MAX));
        assert!(
            unlimited.decision.is_proved(),
            "十分な上限で証明できなかった: {:?}",
            unlimited.decision
        );
        // 探索の証明書は Lean の `twice` と同じ結合で閉じる。係数は前提と結論の
        // 否定の線形式を足して零にする。
        let Decision::Proved { certificate } = &unlimited.decision else {
            panic!("探索が証明書を返さなかった");
        };
        let derivations = combine_steps(certificate);
        assert!(
            derivations.iter().any(|(terms, expected)| {
                terms == &vec![(0, 2), (1, 1)]
                    && expected.coefficients == vec![0, 0]
                    && expected.bound == -1
            }),
            "Lean の twice と同じ結合が無い: {derivations:?}"
        );

        let sufficient = unlimited.usage.used;
        let outcome = run_query(&query, limit(sufficient));
        assert!(outcome.decision.is_proved(), "十分な上限で証明できなかった");
        assert_eq!(outcome.usage.limit, sufficient);
        assert_eq!(outcome.limit.value, sufficient);
        assert_eq!(outcome.usage.reserved, 0);
        assert_eq!(unlimited.measures, outcome.measures, "上限で量が変わった");
    }

    /// 判定の構成子と理由。証明書・反例・候補の中身は比べない。
    ///
    /// 表の期待をこの形にそろえることで、`Proved` と `Refuted`、`Unproved` と
    /// `Unknown`、二つの `Unknown` の理由を、それぞれ別の行として比べられる。
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum ObservedDecision {
        Proved,
        Refuted,
        Unproved(UnrealizedReason),
        Unknown(UnknownReason),
        Rejected(Malformation),
    }

    /// 結果から構成子と理由だけを取り出す。五つの構成子を全て列挙する。
    fn observe(decision: &Decision) -> ObservedDecision {
        match decision {
            Decision::Proved { .. } => ObservedDecision::Proved,
            Decision::Refuted(_) => ObservedDecision::Refuted,
            Decision::Unproved(candidate) => ObservedDecision::Unproved(candidate.reason),
            Decision::Unknown(reason) => ObservedDecision::Unknown(*reason),
            Decision::Rejected(malformation) => ObservedDecision::Rejected(*malformation),
        }
    }

    /// 表の行の入口。判定の入口と、反例の実現の入口を区別する。
    ///
    /// 負の長さの候補は、探索の measure の非負性が `0 ≤ len` を足すため、
    /// `decide` の探索からは `Unproved(NegativeMeasure)` に届かない（`len ≤ −1` は
    /// 閉じる）。その行だけは `realize` の入口で候補の実現の理由を確かめる。
    /// 判定の `Unproved` への写しは、同じ入口を通る空でない列の行で確かめる。
    /// この入口のずれは作業の記録に書く。
    enum Entry {
        Decide,
        Realize(Candidate),
    }

    /// 表の一行。名前・問い合わせ・上限・入口・期待・追加の確認を持つ。
    struct Row {
        name: &'static str,
        query: LogicQuery,
        limit: StepLimit,
        entry: Entry,
        expected: ObservedDecision,
        expected_cases: Option<u64>,
        check: Option<fn(&ProofOutcome)>,
    }

    impl Row {
        /// 判定の入口を通る行。
        fn decide(
            name: &'static str,
            query: LogicQuery,
            limit: StepLimit,
            expected: ObservedDecision,
        ) -> Self {
            Row {
                name,
                query,
                limit,
                entry: Entry::Decide,
                expected,
                expected_cases: None,
                check: None,
            }
        }

        /// 反例の実現の入口を通る行。上限は実現の確認に使う `u64::MAX` にする。
        fn realize(
            name: &'static str,
            query: LogicQuery,
            candidate: Candidate,
            expected: ObservedDecision,
        ) -> Self {
            Row {
                name,
                query,
                limit: limit(u64::MAX),
                entry: Entry::Realize(candidate),
                expected,
                expected_cases: None,
                check: None,
            }
        }

        /// 証明書の `Cases` の節の数の期待を添える。
        fn with_cases(mut self, cases: u64) -> Self {
            self.expected_cases = Some(cases);
            self
        }

        /// 結果の追加の確認を添える。
        fn with_check(mut self, check: fn(&ProofOutcome)) -> Self {
            self.check = Some(check);
            self
        }
    }

    /// 表の一行を実行し、構成子と理由、及び添えた確認を比べる。
    fn run_row(row: &Row) {
        match &row.entry {
            Entry::Decide => {
                let outcome = decide(&row.query, row.limit)
                    .expect("判定の入口の問い合わせの検査が通らなかった");
                assert_eq!(observe(&outcome.decision), row.expected, "{}", row.name);
                if let Some(expected_cases) = row.expected_cases {
                    let cases = match &outcome.decision {
                        Decision::Proved { certificate } => count_cases(certificate),
                        Decision::Refuted(_)
                        | Decision::Unproved(_)
                        | Decision::Unknown(_)
                        | Decision::Rejected(_) => {
                            panic!("{}: Proved でない結果に Cases の期待を置いた", row.name)
                        }
                    };
                    assert_eq!(cases, expected_cases, "{}: Cases の数", row.name);
                }
                if let Some(check) = row.check {
                    check(&outcome);
                }
            }
            Entry::Realize(candidate) => {
                assert!(
                    row.expected_cases.is_none(),
                    "{}: 実現の入口に Cases の期待を置いた",
                    row.name
                );
                let (result, usage, _) = with_meter(row.limit.value, NoRecord, |meter| {
                    realize(&row.query, candidate.clone(), meter)
                });
                assert_eq!(usage.reserved, 0, "{}: 終わりの予約数", row.name);
                let decision = match result.expect("反例の実現が steps で止まった") {
                    Ok(counterexample) => Decision::Refuted(counterexample),
                    Err(candidate) => Decision::Unproved(candidate),
                };
                assert_eq!(observe(&decision), row.expected, "{}", row.name);
            }
        }
    }

    /// 証明書の反証の木の `Cases` の節の数を数える。番号は明示の積み重ねで辿る。
    fn count_cases(tree: &CertificateTree) -> u64 {
        let Some(root) = tree.root() else {
            panic!("証明書の根が無い");
        };
        let Some(CertificateNode::Refute(index)) = tree.certificate(root) else {
            panic!("証明書の根が Refute でない");
        };
        let mut count: u64 = 0;
        let mut pending = vec![*index];
        while let Some(index) = pending.pop() {
            let Some(node) = tree.refutation(index) else {
                panic!("反証の節が無い");
            };
            match node {
                RefutationNode::Cases(left, right) => {
                    count = count.saturating_add(1);
                    pending.push(*left);
                    pending.push(*right);
                }
                RefutationNode::Split { left, right, .. } => {
                    pending.push(*left);
                    pending.push(*right);
                }
                RefutationNode::Consume(next)
                | RefutationNode::Derive(_, next)
                | RefutationNode::DiscardTodo(next)
                | RefutationNode::DiscardFact(_, next)
                | RefutationNode::Builtin(_, next) => pending.push(*next),
                RefutationNode::CloseLinear(_) | RefutationNode::CloseAtom { .. } => {}
            }
        }
        count
    }

    /// steps の停止が、計上器の上限まで数えて起きたことを確かめる。
    ///
    /// 長さの変換の失敗のように、上限に達する前に止まった `StepsExhausted` は、
    /// 上限を上げても結果が変わらない。使用数と上限の一致でその形を捕まえる。
    fn stopped_at_limit(outcome: &ProofOutcome) {
        assert_eq!(
            outcome.usage.used, outcome.usage.limit,
            "使用数が上限に達していない"
        );
        assert_eq!(outcome.usage.reserved, 0, "終わりの予約数");
    }

    /// 値依存の端点の反例が、`Local` と `ArgSlot` の鍵を持つことを確かめる。
    fn refuted_has_value_dependent_keys(outcome: &ProofOutcome) {
        let Decision::Refuted(counterexample) = &outcome.decision else {
            panic!("値依存の端点の反例が Refuted でない");
        };
        assert!(
            counterexample
                .assignment
                .iter()
                .any(|(variable, _)| matches!(variable, TermVar::Local(_))),
            "Local の鍵が反例に無い"
        );
        assert!(
            counterexample
                .assignment
                .iter()
                .any(|(variable, _)| matches!(variable, TermVar::ArgSlot { .. })),
            "ArgSlot の鍵が反例に無い"
        );
    }

    /// 上限 0 では、入口の仕事を一つも数えずに steps で止まることを確かめる。
    fn zero_limit_stops_before_work(outcome: &ProofOutcome) {
        assert_eq!(outcome.usage.limit, 0, "上限");
        assert_eq!(outcome.usage.used, 0, "使用数");
        assert_eq!(outcome.usage.reserved, 0, "予約数");
    }

    /// 上限の直前までの操作のうちに残っている予約の数を、操作の列から数える。
    fn reservations_before(log: &ActionLog, boundary: usize) -> u64 {
        let mut reserved: u64 = 0;
        for action in &log.actions[..boundary] {
            match action {
                Action::Work { .. } => {}
                Action::Create(_) => reserved = reserved.saturating_add(1),
                Action::Destroy { .. } => reserved = reserved.saturating_sub(1),
            }
        }
        reserved
    }

    /// 連言。
    fn and(left: Pred, right: Pred) -> Pred {
        Pred::And(Box::new(left), Box::new(right))
    }

    /// 否定。
    fn not(pred: Pred) -> Pred {
        Pred::Not(Box::new(pred))
    }

    /// 整数倍。
    fn scale(coefficient: i128, term: Term) -> Term {
        Term::Scale(coefficient, Box::new(term))
    }

    /// 和。
    fn add(left: Term, right: Term) -> Term {
        Term::Add(Box::new(left), Box::new(right))
    }

    /// measure の項。
    fn measure(measure: Measure, term: Term) -> Term {
        Term::Measure(measure, Box::new(term))
    }

    /// `Local` の変数。
    fn local(id: u32) -> Term {
        Term::Var(TermVar::Local(BindingId(id)))
    }

    /// 呼び出しの引数の位置の変数。
    fn arg_slot(call: u32, index: u32) -> Term {
        Term::Var(TermVar::ArgSlot {
            call: NodeId(call),
            index,
        })
    }

    /// `Local` と `ArgSlot` を整数とする sort の表。
    fn value_dependent_sorts() -> VarSorts {
        let mut sorts = VarSorts::new();
        sorts
            .insert(TermVar::Local(BindingId(9)), Sort::Integer)
            .expect("Local の sort");
        sorts
            .insert(
                TermVar::ArgSlot {
                    call: NodeId(3),
                    index: 0,
                },
                Sort::Integer,
            )
            .expect("ArgSlot の sort");
        sorts
    }

    /// 奇数 `2*x = 1` の問い合わせ。丸めで閉じる。
    fn odd_equation_query() -> LogicQuery {
        LogicQuery {
            premises: vec![and(
                le(scale(2, var(0)), int(1)),
                le(int(1), scale(2, var(0))),
            )],
            goal: Pred::False,
            sorts: integer_sorts(),
        }
    }

    /// 負の上端 `2*x = −3` の問い合わせ。負の無限大の向きの丸めで閉じる。
    fn negative_floor_query() -> LogicQuery {
        LogicQuery {
            premises: vec![and(
                le(scale(2, var(0)), int(-3)),
                le(int(-3), scale(2, var(0))),
            )],
            goal: Pred::False,
            sorts: integer_sorts(),
        }
    }

    /// `(0 ≤ −1 ∨ 0 ≤ −2)` の問い合わせ。左右の枝を閉じる。
    fn all_branches_query() -> LogicQuery {
        LogicQuery {
            premises: vec![or(le(int(0), int(-1)), le(int(0), int(-2)))],
            goal: Pred::False,
            sorts: VarSorts::new(),
        }
    }

    /// 値依存の端点の `Proved` の問い合わせ。
    ///
    /// `local + arg ≤ 1 ∧ 1 ≤ local ∧ 1 ≤ arg` は整数の解を持たない。
    fn value_dependent_proved_query() -> LogicQuery {
        LogicQuery {
            premises: vec![and(
                and(
                    le(add(local(9), arg_slot(3, 0)), int(1)),
                    le(int(1), local(9)),
                ),
                le(int(1), arg_slot(3, 0)),
            )],
            goal: Pred::False,
            sorts: value_dependent_sorts(),
        }
    }

    /// 値依存の端点の `Refuted` の問い合わせ。
    ///
    /// `local + arg ≤ 5` の下で `local + arg ≤ 2` は偽になりうる。
    fn value_dependent_refuted_query() -> LogicQuery {
        LogicQuery {
            premises: vec![le(add(local(9), arg_slot(3, 0)), int(5))],
            goal: le(add(local(9), arg_slot(3, 0)), int(2)),
            sorts: value_dependent_sorts(),
        }
    }

    /// path の対象の所属の原子。
    fn member(index: u32) -> Pred {
        Pred::Member {
            kind: scope::Kind::Path,
            value: var(index),
            range: scope::Range::Top,
        }
    }

    /// `member(pa)` と `¬member(pa)` の連言。原子の矛盾で閉じる。
    fn member_contradiction_query() -> LogicQuery {
        let mut sorts = VarSorts::new();
        sorts
            .insert(TermVar::Bound(0), Sort::Target(scope::Kind::Path))
            .expect("path の sort");
        LogicQuery {
            premises: vec![and(member(0), not(member(0)))],
            goal: Pred::False,
            sorts,
        }
    }

    /// 無関係な `≠` の連言 `x0 ≠ 0 ∧ … ∧ x_{count−1} ≠ count−1`。
    fn disequalities(count: u32) -> Pred {
        let mut conjunction = not(Pred::Eq(var(0), int(0)));
        for index in 1..count {
            conjunction = and(
                conjunction,
                not(Pred::Eq(var(index), int(i128::from(index)))),
            );
        }
        conjunction
    }

    /// 無関係な十個の `≠` と定数の矛盾の連言。選言を展開せずに閉じる。
    fn unrelated_disequalities_query() -> LogicQuery {
        let mut sorts = VarSorts::new();
        for index in 0..10 {
            sorts
                .insert(TermVar::Bound(index), Sort::Integer)
                .expect("整数の sort");
        }
        LogicQuery {
            premises: vec![and(disequalities(10), le(int(0), int(-1)))],
            goal: Pred::False,
            sorts,
        }
    }

    /// 結合の積が保存幅を超える問い合わせ。
    ///
    /// `(2^70+1)·x + y ≤ 0` と `−(2^70−1)·x + y ≤ −1` の `x` を消すと、y の係数の
    /// 積 `2^140−1` が `i128` の上端を超える。最大公約数は 1 なので、丸めでは
    /// 小さくならない。
    fn huge_query() -> LogicQuery {
        let huge = (1_i128 << 70) + 1;
        let other = -((1_i128 << 70) - 1);
        let mut sorts = VarSorts::new();
        sorts
            .insert(TermVar::Bound(0), Sort::Integer)
            .expect("x の sort");
        sorts
            .insert(TermVar::Bound(1), Sort::Integer)
            .expect("y の sort");
        // `y` にも負の式 `−y ≤ 0` を足す。`y` を先に消す順でも `x` の結合で
        // 必ず保存幅を超える形にする（`arith` の同名の問いと同じ）。
        LogicQuery {
            premises: vec![and(
                and(
                    le(add(scale(huge, var(0)), var(1)), int(0)),
                    le(add(scale(other, var(0)), var(1)), int(-1)),
                ),
                le(scale(-1, var(1)), int(0)),
            )],
            goal: Pred::False,
            sorts,
        }
    }

    /// `1 ≤ len(x)` の問い合わせ。整数の割当は空でない列の候補になる。
    fn non_empty_list_query() -> LogicQuery {
        let mut sorts = VarSorts::new();
        sorts
            .insert(TermVar::Bound(0), Sort::List)
            .expect("列の sort");
        LogicQuery {
            premises: vec![le(int(1), measure(Measure::ListLength, var(0)))],
            goal: Pred::False,
            sorts,
        }
    }

    /// `2^50 ≤ chars(x) ∧ bytes(x) == chars(x)` の問い合わせ。
    ///
    /// 文字数と byte 数の両方が 2^50 の候補を実現しようとすると、既定の上限
    /// 100,000 では文字列を作れない。実現の段が確保の前に仕事を数えていなければ、
    /// 2^50 byte の確保でプロセスが落ちる（設計書 01-12「Refinement coefficients and primitive-operation
    /// accounting」）。
    fn huge_string_query() -> LogicQuery {
        let mut sorts = VarSorts::new();
        sorts
            .insert(TermVar::Bound(0), Sort::String)
            .expect("文字列の sort");
        let characters = measure(Measure::StringCharacters, var(0));
        let bytes = measure(Measure::StringBytes, var(0));
        LogicQuery {
            premises: vec![
                le(int(1_i128 << 50), characters.clone()),
                Pred::Eq(bytes, characters),
            ],
            goal: Pred::False,
            sorts,
        }
    }

    /// `2^63 ≤ chars(x) ∧ bytes(x) == 4 * chars(x)` の問い合わせ。
    ///
    /// 文字数は `u64` に収まるが、byte 数は 2^65 で収まらない。実現の段は
    /// 文字列を作れないので、残りの予算を数え切って止まる。長さの変換に失敗した
    /// ときに予算を数えずに止まると、使用数が上限より小さいまま `StepsExhausted`
    /// になる。
    fn unrepresentable_string_query() -> LogicQuery {
        let mut sorts = VarSorts::new();
        sorts
            .insert(TermVar::Bound(0), Sort::String)
            .expect("文字列の sort");
        let characters = measure(Measure::StringCharacters, var(0));
        let bytes = measure(Measure::StringBytes, var(0));
        LogicQuery {
            premises: vec![
                le(int(1_i128 << 63), characters.clone()),
                Pred::Eq(bytes, scale(4, characters)),
            ],
            goal: Pred::False,
            sorts,
        }
    }

    /// `2^64 ≤ len(x)` の問い合わせ。
    ///
    /// bytes の長さが `u64` に収まらないので、実現の段は値を写せない。文字列の
    /// 経路と同じく、残りの予算を数え切って止まる。
    fn unrepresentable_bytes_query() -> LogicQuery {
        let mut sorts = VarSorts::new();
        sorts
            .insert(TermVar::Bound(0), Sort::Bytes)
            .expect("bytes の sort");
        LogicQuery {
            premises: vec![le(int(1_i128 << 64), measure(Measure::BytesLength, var(0)))],
            goal: Pred::False,
            sorts,
        }
    }

    /// 負の bytes の長さの候補を実現する入口の問い合わせと候補。
    ///
    /// 探索は `len ≤ −1` を measure の非負性で閉じるので、この候補は `realize` へ
    /// 直接渡す。`realize` は負の長さを 0 に直さず `NegativeMeasure` を返す。
    fn negative_length_entry() -> (LogicQuery, Candidate) {
        let mut sorts = VarSorts::new();
        sorts
            .insert(TermVar::Bound(0), Sort::Bytes)
            .expect("bytes の sort");
        let query = LogicQuery {
            premises: vec![le(measure(Measure::BytesLength, var(0)), int(-1))],
            goal: Pred::False,
            sorts,
        };
        let candidate = Candidate {
            keys: vec![(measure(Measure::BytesLength, var(0)), -1)],
            reason: UnrealizedReason::UnconstrainedAtom,
        };
        (query, candidate)
    }

    /// 判定の入口の結果の表を、構成子と理由で比べる。
    ///
    /// 行は、算術の閉鎖（奇数と負の床）、全枝の閉鎖、上限の不足と同じ入力の十分な
    /// 上限、値依存の端点の `Proved` と `Refuted`、`Member` の矛盾、表現外の
    /// `Unknown`、負の長さと空でない列の `Unproved`、文字列と bytes の長さが
    /// `u64` に収まらない `Unknown(StepsExhausted)`（使用数が上限に達する）、
    /// 無関係な `≠` 十個の `Proved`（`Cases` 0）である。比べる入口は
    /// `ProofContract.checkAccounted` と `CertificateKernel.check` を通る Rust の
    /// `decide` であり、負の長さの行だけは `realize` の入口である（`Entry` の
    /// コメント）。
    #[test]
    fn outcome_table() {
        let (negative_query, negative_candidate) = negative_length_entry();
        let rows = vec![
            Row::decide(
                "奇数 2*x = 1 は Proved",
                odd_equation_query(),
                limit(u64::MAX),
                ObservedDecision::Proved,
            ),
            Row::decide(
                "負の床は Proved",
                negative_floor_query(),
                limit(u64::MAX),
                ObservedDecision::Proved,
            ),
            Row::decide(
                "全枝の閉鎖は Proved",
                all_branches_query(),
                limit(u64::MAX),
                ObservedDecision::Proved,
            ),
            Row::decide(
                "上限の不足は Unknown(StepsExhausted)",
                twice_query(),
                limit(0),
                ObservedDecision::Unknown(UnknownReason::StepsExhausted),
            )
            .with_check(zero_limit_stops_before_work),
            Row::decide(
                "同じ入力で上限を十分にすると Proved",
                twice_query(),
                limit(u64::MAX),
                ObservedDecision::Proved,
            ),
            Row::decide(
                "値依存の端点は Proved",
                value_dependent_proved_query(),
                limit(u64::MAX),
                ObservedDecision::Proved,
            ),
            Row::decide(
                "値依存の端点は Refuted",
                value_dependent_refuted_query(),
                limit(u64::MAX),
                ObservedDecision::Refuted,
            )
            .with_check(refuted_has_value_dependent_keys),
            Row::decide(
                "Member の矛盾は Proved",
                member_contradiction_query(),
                limit(u64::MAX),
                ObservedDecision::Proved,
            ),
            Row::decide(
                "表現外は Unknown(CoefficientRepresentation)",
                huge_query(),
                limit(u64::MAX),
                ObservedDecision::Unknown(UnknownReason::CoefficientRepresentation),
            ),
            Row::realize(
                "負の長さの候補は Unproved(NegativeMeasure)",
                negative_query,
                negative_candidate,
                ObservedDecision::Unproved(UnrealizedReason::NegativeMeasure),
            ),
            Row::decide(
                "空でない列の候補は Unproved(NonEmptyCollection)",
                non_empty_list_query(),
                limit(u64::MAX),
                ObservedDecision::Unproved(UnrealizedReason::NonEmptyCollection),
            ),
            Row::decide(
                "2^50 文字の文字列の実現は Unknown(StepsExhausted)",
                huge_string_query(),
                limit(100_000),
                ObservedDecision::Unknown(UnknownReason::StepsExhausted),
            ),
            Row::decide(
                "2^63 文字・2^65 byte の文字列の実現は上限まで数えて Unknown(StepsExhausted)",
                unrepresentable_string_query(),
                limit(100_000),
                ObservedDecision::Unknown(UnknownReason::StepsExhausted),
            )
            .with_check(stopped_at_limit),
            Row::decide(
                "2^64 byte の bytes の実現は上限まで数えて Unknown(StepsExhausted)",
                unrepresentable_bytes_query(),
                limit(100_000),
                ObservedDecision::Unknown(UnknownReason::StepsExhausted),
            )
            .with_check(stopped_at_limit),
            Row::decide(
                "無関係な ≠ 十個は Proved で Cases 0",
                unrelated_disequalities_query(),
                limit(u64::MAX),
                ObservedDecision::Proved,
            )
            .with_cases(0),
        ];
        for row in &rows {
            run_row(row);
        }
    }

    /// 同じ問い合わせの表現外の停止と steps の停止を区別する。
    ///
    /// 上限を外すと、結合の乗算の積が保存幅を超えて
    /// `Unknown(CoefficientRepresentation)` になる。その乗算の直前までの操作の数と
    /// 予約の数から上限を作ると、その乗算を実行せずに `Unknown(StepsExhausted)`
    /// になる。成功した操作の接頭辞が上限なしの実行と一致し、残りの予約が全て
    /// 破棄されることを確かめる。二つの理由を入れ替える・まとめる実装は、結果の
    /// 比較で落ちる。どちらの停止でも、計上器の上限と結果の上限が一致し、報告が
    /// 同じ値を写すことも確かめる（診断はこの二つを一つの上限として示す）。
    #[test]
    fn representation_and_steps_are_distinct() {
        let query = huge_query();
        let (unlimited, log) = run_recorded(&query, limit(u64::MAX));
        assert_eq!(
            unlimited.decision,
            Decision::Unknown(UnknownReason::CoefficientRepresentation),
            "十分な上限で表現外の停止にならない"
        );
        let boundary_index = log
            .actions
            .iter()
            .rposition(|action| {
                matches!(
                    action,
                    Action::Work {
                        phase: Phase::Search,
                        op: Operation::Mul,
                    }
                )
            })
            .expect("保存幅を超える結合の乗算が記録に無い");
        assert_eq!(
            log.actions.get(boundary_index),
            Some(&Action::Work {
                phase: Phase::Search,
                op: Operation::Mul,
            }),
            "表現外の停止の近くの結合の乗算"
        );
        let reserved = reservations_before(&log, boundary_index);
        let boundary_steps = u64::try_from(boundary_index).expect("操作の数が u64 に収まる");
        let limit_value = boundary_steps.checked_add(reserved).expect("上限");
        assert!(
            limit_value < unlimited.usage.used,
            "上限が上限なしの使用数より小さくない"
        );

        let (limited, limited_log) = run_recorded(&query, limit(limit_value));
        assert_eq!(
            limited.decision,
            Decision::Unknown(UnknownReason::StepsExhausted),
            "結合の乗算の直前で切ると steps の超過にならない"
        );
        assert_eq!(limited.usage.limit, limit_value, "上限");
        assert_eq!(limited.usage.used, limit_value, "上限まで数えた使用数");
        // 打ち切りの診断は、計上器の上限（`usage.limit`）を値に、結果の上限
        // （`limit`）を出どころに使う。二つの理由のどちらでも同じ上限を指す。
        for stopped in [&unlimited, &limited] {
            assert_eq!(
                stopped.usage.limit, stopped.limit.value,
                "計上器の上限と結果の上限が違う"
            );
            let report = stopped.report();
            assert_eq!(report.limit, stopped.limit.value, "報告の上限");
            assert_eq!(report.used, stopped.usage.used, "報告の使用数");
        }
        assert_eq!(limited.usage.reserved, 0, "終わりの予約数");

        let prefix_len = limited_log
            .actions
            .iter()
            .rposition(|action| matches!(action, Action::Work { .. } | Action::Create(_)))
            .map_or(0, |index| index.saturating_add(1));
        assert_eq!(prefix_len, boundary_index, "成功した操作の接頭辞の長さ");
        assert_eq!(
            &limited_log.actions[..prefix_len],
            &log.actions[..prefix_len],
            "止まった実行の操作は、上限なしの実行の成功した操作の接頭辞である"
        );
        let cleanup = &limited_log.actions[prefix_len..];
        assert_eq!(
            u64::try_from(cleanup.len()).expect("破棄の数"),
            reserved,
            "後始末の破棄の数が予約の数と一致しない"
        );
        assert!(
            cleanup
                .iter()
                .all(|action| matches!(action, Action::Destroy { .. })),
            "接頭辞の後に仕事を続けた"
        );
    }
    fn string_sorts(indices: &[u32]) -> VarSorts {
        let mut sorts = VarSorts::new();
        for &index in indices {
            sorts.insert(TermVar::Bound(index), Sort::String).unwrap();
        }
        sorts
    }

    fn regex_atom(text: Term, pattern: Term) -> Pred {
        Pred::Compare {
            sort: Sort::Boolean,
            op: Comparison::Eq,
            left: regex_match_app(text, pattern),
            right: Term::Boolean(true),
        }
    }

    fn regex_pattern_atom(pattern: Term) -> Pred {
        Pred::Compare {
            sort: Sort::Boolean,
            op: Comparison::Eq,
            left: regex_pattern_app(pattern),
            right: Term::Boolean(true),
        }
    }

    fn string_term(value: &str) -> Term {
        Term::String(std::sync::Arc::from(value))
    }

    fn string_relation(left: Term, right: Term) -> Pred {
        Pred::And(
            Box::new(compare(
                Sort::String,
                Comparison::Eq,
                left.clone(),
                right.clone(),
            )),
            Box::new(Pred::And(
                Box::new(Pred::Eq(
                    Term::Measure(Measure::StringBytes, Box::new(left.clone())),
                    Term::Measure(Measure::StringBytes, Box::new(right.clone())),
                )),
                Box::new(Pred::Eq(
                    Term::Measure(Measure::StringCharacters, Box::new(left)),
                    Term::Measure(Measure::StringCharacters, Box::new(right)),
                )),
            )),
        )
    }

    fn has_builtin_leaf(
        certificate: &CertificateTree,
        predicate: impl Fn(&BuiltinLemma) -> bool,
    ) -> bool {
        (0..certificate.node_count()).any(|index| {
            let Ok(index) = u32::try_from(index) else {
                return false;
            };
            matches!(
                certificate.certificate(CertIx(index)),
                Some(CertificateNode::Leaf(leaf)) if predicate(&leaf.lemma)
            ) || matches!(
                certificate.refutation(RefIx(index)),
                Some(RefutationNode::Builtin(leaf, _)) if predicate(&leaf.lemma)
            )
        })
    }

    #[test]
    fn regex_leaves_prove_and_realize_builtin_queries() {
        // 一致の包含: 「a」に一致する文字列は「[a]」に一致する。
        let inclusion = LogicQuery {
            premises: vec![regex_atom(var(0), string_term("a"))],
            goal: regex_atom(var(0), string_term("[a]")),
            sorts: string_sorts(&[0]),
        };
        let outcome = run_query(&inclusion, limit(1_000_000));
        let Decision::Proved { certificate } = &outcome.decision else {
            panic!("正規表現の包含が証明されなかった: {:?}", outcome.decision);
        };
        assert!(has_builtin_leaf(certificate, |lemma| matches!(
            lemma,
            BuiltinLemma::RegexUnsat { .. }
        )));

        // 長さの界。
        let length = LogicQuery {
            premises: vec![regex_atom(var(0), string_term("a"))],
            goal: le(
                int(1),
                Term::Measure(Measure::StringCharacters, Box::new(var(0))),
            ),
            sorts: string_sorts(&[0]),
        };
        let outcome = run_query(&length, limit(1_000_000));
        let Decision::Proved { certificate } = &outcome.decision else {
            panic!("長さの界が証明されなかった: {:?}", outcome.decision);
        };
        assert!(has_builtin_leaf(certificate, |lemma| matches!(
            lemma,
            BuiltinLemma::RegexLength { .. }
        )));

        // 文字の範囲。
        let chars = LogicQuery {
            premises: vec![regex_atom(var(0), string_term("[a-z]"))],
            goal: Pred::CharactersIn {
                text: var(0),
                lo: 'a',
                hi: 'z',
            },
            sorts: string_sorts(&[0]),
        };
        let outcome = run_query(&chars, limit(1_000_000));
        let Decision::Proved { certificate } = &outcome.decision else {
            panic!("文字の範囲が証明されなかった: {:?}", outcome.decision);
        };
        assert!(has_builtin_leaf(certificate, |lemma| matches!(
            lemma,
            BuiltinLemma::RegexChars { .. }
        )));

        // 文字の範囲からバイト数の界。
        let bytes_goal = Pred::And(
            Box::new(le(
                Term::Scale(
                    1,
                    Box::new(Term::Measure(Measure::StringCharacters, Box::new(var(0)))),
                ),
                Term::Measure(Measure::StringBytes, Box::new(var(0))),
            )),
            Box::new(le(
                Term::Measure(Measure::StringBytes, Box::new(var(0))),
                Term::Scale(
                    1,
                    Box::new(Term::Measure(Measure::StringCharacters, Box::new(var(0)))),
                ),
            )),
        );
        let bytes = LogicQuery {
            premises: vec![
                regex_atom(var(0), string_term("[a-z]+")),
                Pred::CharactersIn {
                    text: var(0),
                    lo: 'a',
                    hi: 'z',
                },
            ],
            goal: bytes_goal,
            sorts: string_sorts(&[0]),
        };
        let outcome = run_query(&bytes, limit(1_000_000));
        let Decision::Proved { certificate } = &outcome.decision else {
            panic!("バイト数の界が証明されなかった: {:?}", outcome.decision);
        };
        assert!(has_builtin_leaf(certificate, |lemma| matches!(
            lemma,
            BuiltinLemma::CharactersBytes { .. }
        )));

        // 一致が真ならパターンは正しい。
        let pattern = LogicQuery {
            premises: vec![regex_atom(var(0), var(1))],
            goal: regex_pattern_atom(var(1)),
            sorts: string_sorts(&[0, 1]),
        };
        let outcome = run_query(&pattern, limit(1_000_000));
        assert!(
            matches!(outcome.decision, Decision::Proved { .. }),
            "正しいパターンの葉が証明されなかった: {:?}",
            outcome.decision
        );

        // 文字列の等号による対象側とパターン側の移送。
        let subject_transfer = LogicQuery {
            premises: vec![
                string_relation(var(0), var(1)),
                regex_atom(var(0), string_term("a")),
            ],
            goal: regex_atom(var(1), string_term("a")),
            sorts: string_sorts(&[0, 1]),
        };
        let outcome = run_query(&subject_transfer, limit(1_000_000));
        let Decision::Proved { certificate } = &outcome.decision else {
            panic!("対象側の移送が証明されなかった: {:?}", outcome.decision);
        };
        assert!(has_builtin_leaf(certificate, |lemma| matches!(
            lemma,
            BuiltinLemma::FieldAtom { .. }
        )));

        let pattern_transfer = LogicQuery {
            premises: vec![
                string_relation(var(0), string_term("[a-z]+")),
                regex_atom(var(1), var(0)),
            ],
            goal: regex_atom(var(1), string_term("[a-z]+")),
            sorts: string_sorts(&[0, 1]),
        };
        let outcome = run_query(&pattern_transfer, limit(1_000_000));
        assert!(
            matches!(outcome.decision, Decision::Proved { .. }),
            "パターン側の移送が証明されなかった: {:?}",
            outcome.decision
        );

        let pattern_atom_transfer = LogicQuery {
            premises: vec![string_relation(var(0), var(1)), regex_pattern_atom(var(0))],
            goal: regex_pattern_atom(var(1)),
            sorts: string_sorts(&[0, 1]),
        };
        let outcome = run_query(&pattern_atom_transfer, limit(1_000_000));
        assert!(
            matches!(outcome.decision, Decision::Proved { .. }),
            "正しさの原子の移送が証明されなかった: {:?}",
            outcome.decision
        );

        // 否定の原子の三つの形。どれでも同じ包含になる。
        let not_eq_true = regex_atom(var(0), string_term("a"));
        let goal_eq_true = regex_atom(var(0), string_term("[a]"));
        let forms = [
            (
                Pred::Not(Box::new(not_eq_true)),
                Pred::Not(Box::new(goal_eq_true.clone())),
            ),
            (
                Pred::Compare {
                    sort: Sort::Boolean,
                    op: Comparison::Eq,
                    left: regex_match_app(var(0), string_term("a")),
                    right: Term::Boolean(false),
                },
                Pred::Compare {
                    sort: Sort::Boolean,
                    op: Comparison::Eq,
                    left: regex_match_app(var(0), string_term("[a]")),
                    right: Term::Boolean(false),
                },
            ),
            (
                Pred::Compare {
                    sort: Sort::Boolean,
                    op: Comparison::Ne,
                    left: regex_match_app(var(0), string_term("a")),
                    right: Term::Boolean(true),
                },
                Pred::Compare {
                    sort: Sort::Boolean,
                    op: Comparison::Ne,
                    left: regex_match_app(var(0), string_term("[a]")),
                    right: Term::Boolean(true),
                },
            ),
        ];
        for (form_index, (premise, goal)) in forms.into_iter().enumerate() {
            let query = LogicQuery {
                premises: vec![premise],
                goal,
                sorts: string_sorts(&[0]),
            };
            let outcome = run_query(&query, limit(1_000_000));
            assert!(
                matches!(outcome.decision, Decision::Proved { .. }),
                "否定の原子の形 {form_index} が証明されなかった: {:?}",
                outcome.decision
            );
        }

        // 片側だけの組: 正の原子が二つ以上で負が無い矛盾と、負の原子だけの矛盾。
        let positive_only = LogicQuery {
            premises: vec![
                regex_atom(var(0), string_term("[0-9]+")),
                regex_atom(var(0), string_term("[a-z]+")),
            ],
            goal: Pred::False,
            sorts: string_sorts(&[0]),
        };
        let outcome = run_query(&positive_only, limit(1_000_000));
        assert!(
            matches!(outcome.decision, Decision::Proved { .. }),
            "正の原子だけの矛盾が証明されなかった: {:?}",
            outcome.decision
        );
        let negative_only = LogicQuery {
            premises: vec![Pred::Not(Box::new(regex_atom(
                var(0),
                string_term("(.|\\n)*"),
            )))],
            goal: Pred::False,
            sorts: string_sorts(&[0]),
        };
        let outcome = run_query(&negative_only, limit(1_000_000));
        assert!(
            matches!(outcome.decision, Decision::Proved { .. }),
            "負の原子だけの矛盾が証明されなかった: {:?}",
            outcome.decision
        );
        // 解析できない負のパターンはその原子だけを除き、残りの組で証明する。
        let invalid_negative = LogicQuery {
            premises: vec![
                regex_atom(var(0), string_term("[a-z]+")),
                Pred::Not(Box::new(regex_atom(var(0), string_term("[")))),
            ],
            goal: regex_atom(var(0), string_term("[a-z0-9]+")),
            sorts: string_sorts(&[0]),
        };
        let outcome = run_query(&invalid_negative, limit(1_000_000));
        assert!(
            matches!(outcome.decision, Decision::Proved { .. }),
            "解析できない負の原子を除いた包含が証明されなかった: {:?}",
            outcome.decision
        );

        // 反例の文字列は最短の一致しない文字列になる。
        let refuted = LogicQuery {
            premises: vec![regex_atom(var(0), string_term("[a-z]+"))],
            goal: regex_atom(var(0), string_term("a")),
            sorts: string_sorts(&[0]),
        };
        let outcome = run_query(&refuted, limit(1_000_000));
        let Decision::Refuted(counterexample) = &outcome.decision else {
            panic!("正規表現の反例が実現されなかった: {:?}", outcome.decision);
        };
        assert_eq!(
            counterexample.assignment,
            vec![(TermVar::Bound(0), string_term("b"))]
        );
    }

    #[test]
    fn regex_witness_state_growth_stops_at_step_limit() {
        let cases = [
            ("[ab]*", "(a|b)*a(a|b){12}"),
            ("[ab]*", "(a|b)*a(a|b){16}"),
            ("[ab]*", "(a|b)*a(a|b){24}"),
            ("(a|b)*b", "(a|b)*a(a|b){24}"),
        ];
        for (goal, premise) in cases {
            let query = LogicQuery {
                premises: vec![regex_atom(var(0), string_term(premise))],
                goal: regex_atom(var(0), string_term(goal)),
                sorts: string_sorts(&[0]),
            };
            let start = std::time::Instant::now();
            let outcome = run_query(&query, limit(100_000));
            assert!(
                matches!(
                    outcome.decision,
                    Decision::Unknown(UnknownReason::StepsExhausted)
                ),
                "{premise} ⊆ {goal}: {:?}",
                outcome.decision
            );
            assert!(
                start.elapsed() < std::time::Duration::from_secs(10),
                "{premise} ⊆ {goal} が上限で早く止まらなかった: {:?}",
                start.elapsed()
            );
        }
    }

    #[test]
    fn regex_transfer_unprovable_queries_stop_under_step_limit() {
        // 等号が重なっても、証明できない照会が上限を使い切らずに終わること。
        // `string_relation` は引数の位置の等号と同じく長さの等号を持ち、移送の
        // 節を足せる。`equality` は利用者が書いた等号で、長さの等号を持たない。
        let bytes = |index: u32| Term::Measure(Measure::StringBytes, Box::new(var(index)));
        let equality = |left, right| compare(Sort::String, Comparison::Eq, left, right);
        let cases = [
            (
                "isPattern under equality",
                LogicQuery {
                    premises: vec![equality(var(0), var(1))],
                    goal: regex_pattern_atom(var(1)),
                    sorts: string_sorts(&[0, 1]),
                },
            ),
            (
                "Hex under equality",
                LogicQuery {
                    premises: vec![equality(var(0), var(1))],
                    goal: regex_atom(var(1), string_term("[0-9a-f]+")),
                    sorts: string_sorts(&[0, 1]),
                },
            ),
            (
                "two equalities",
                LogicQuery {
                    premises: vec![equality(var(0), var(1)), equality(var(1), var(2))],
                    goal: regex_atom(var(2), string_term("[0-9a-f]+")),
                    sorts: string_sorts(&[0, 1, 2]),
                },
            ),
            (
                "subject and pattern equalities",
                LogicQuery {
                    premises: vec![equality(var(0), var(1))],
                    goal: regex_atom(var(0), var(1)),
                    sorts: string_sorts(&[0, 1]),
                },
            ),
            (
                "wrong literal",
                LogicQuery {
                    premises: vec![equality(var(0), string_term("xyz"))],
                    goal: regex_atom(var(0), string_term("[0-9a-f]+")),
                    sorts: string_sorts(&[0]),
                },
            ),
            (
                "matched text under a written equality",
                LogicQuery {
                    premises: vec![
                        regex_atom(var(0), string_term("[0-9a-f]+")),
                        equality(var(0), var(1)),
                        string_relation(var(1), var(2)),
                    ],
                    goal: regex_atom(var(2), string_term("[0-9a-f]+")),
                    sorts: string_sorts(&[0, 1, 2]),
                },
            ),
            (
                "two relations",
                LogicQuery {
                    premises: vec![
                        string_relation(var(0), var(1)),
                        string_relation(var(1), var(2)),
                    ],
                    goal: regex_atom(var(2), string_term("[0-9a-f]+")),
                    sorts: string_sorts(&[0, 1, 2]),
                },
            ),
            (
                "wrong byte length under a relation",
                LogicQuery {
                    premises: vec![
                        regex_atom(var(0), string_term("[0-9a-f]{64}")),
                        string_relation(var(0), var(1)),
                    ],
                    goal: Pred::Eq(bytes(1), int(63)),
                    sorts: string_sorts(&[0, 1]),
                },
            ),
        ];
        for (name, query) in cases {
            let outcome = run_query(&query, limit(100_000));
            assert!(
                matches!(
                    outcome.decision,
                    Decision::Refuted(_) | Decision::Unproved(_)
                ),
                "{name}: {:?}",
                outcome.decision
            );
        }
    }

    #[test]
    fn regex_bytes_leaves_prove_and_refute_byte_queries() {
        let bytes = |index: u32| Term::Measure(Measure::StringBytes, Box::new(var(index)));
        let characters =
            |index: u32| Term::Measure(Measure::StringCharacters, Box::new(var(index)));
        let query = |premises: Vec<Pred>, goal: Pred| LogicQuery {
            premises,
            goal,
            sorts: string_sorts(&[0]),
        };
        let regex_premise = |pattern: &str| regex_atom(var(0), string_term(pattern));
        let rows = [
            (
                "hex64 byteLength = 64",
                query(
                    vec![regex_premise("[0-9a-f]{64}")],
                    Pred::Eq(bytes(0), int(64)),
                ),
                true,
            ),
            (
                "hex64 byteLength <= 64",
                query(vec![regex_premise("[0-9a-f]{64}")], le(bytes(0), int(64))),
                true,
            ),
            (
                "hex64 characterCount = 64",
                query(
                    vec![regex_premise("[0-9a-f]{64}")],
                    Pred::Eq(characters(0), int(64)),
                ),
                true,
            ),
            (
                "hex64 byteLength >= 64",
                query(vec![regex_premise("[0-9a-f]{64}")], le(int(64), bytes(0))),
                true,
            ),
            (
                "charactersIn and characterCount give byteLength = 64",
                query(
                    vec![
                        Pred::CharactersIn {
                            text: var(0),
                            lo: '0',
                            hi: 'f',
                        },
                        Pred::Eq(characters(0), int(64)),
                    ],
                    Pred::Eq(bytes(0), int(64)),
                ),
                true,
            ),
            (
                "hex64 charactersIn",
                query(
                    vec![regex_premise("[0-9a-f]{64}")],
                    Pred::CharactersIn {
                        text: var(0),
                        lo: '0',
                        hi: 'f',
                    },
                ),
                true,
            ),
            (
                "hiragana 2 byteLength = 6",
                query(
                    vec![regex_premise("[あ-ん]{2}")],
                    Pred::Eq(bytes(0), int(6)),
                ),
                true,
            ),
            (
                "mixed width byteLength = 2",
                query(
                    vec![regex_premise("[a-zあ-ん]{2}")],
                    Pred::Eq(bytes(0), int(2)),
                ),
                false,
            ),
            (
                "mixed width byteLength <= 6",
                query(vec![regex_premise("[a-zあ-ん]{2}")], le(bytes(0), int(6))),
                true,
            ),
            (
                "hex plus byteLength = 64",
                query(
                    vec![regex_premise("[0-9a-f]+")],
                    Pred::Eq(bytes(0), int(64)),
                ),
                false,
            ),
        ];
        for (name, query, proved) in rows {
            let outcome = run_query(&query, limit(100_000));
            if proved {
                assert!(
                    outcome.decision.is_proved(),
                    "{name}: {:?}",
                    outcome.decision
                );
            } else {
                assert!(
                    matches!(
                        outcome.decision,
                        Decision::Refuted(_) | Decision::Unproved(_)
                    ),
                    "{name}: {:?}",
                    outcome.decision
                );
            }
        }
    }
}
