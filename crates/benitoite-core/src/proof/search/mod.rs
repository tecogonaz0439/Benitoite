//! 反証の探索の骨格（設計書 01-12「Core calculus formalization with refinements」）。
//!
//! 前提を `Pred.ofConjuncts (Φ.flatMap Pred.conjuncts)` に組み直し、結論の否定と
//! 連ねた述語を否定標準形へ正規化してから、検査器の `CertificateKernel.refute` と
//! 同じ遷移（`consume` と `cases`）で枝を進める。枝の葉では、事実の並びにある
//! 定数の矛盾（係数が全て零で上端が負の線形式）、原子の矛盾、区間と差分の速い
//! 経路の算術の矛盾の順に閉じる根拠を探し、閉じられなければ登録済みの補題の葉を足す。
//! それも足せなければ開いた枝として止める。閉じたときは、規則を適用した順の
//! 後置で証明書の節を作る。
//!
//! 待ちの先頭が選言のときは、`cases` で両枝へ分ける前に二つの試行を行う。第一に、
//! 今の事実だけで閉じられるかを `closeLinear` と `closeAtom` の候補で試す。第二に、
//! 選言を `discardTodo` で捨て、残りの待ちを事実へ移しながら定数の矛盾と原子の
//! 矛盾を探す。前提の否定標準形にある選言で、両側が線形式なら、待ちを読み終えた
//! 時点で上下端の矛盾も同じ計上器で探す。
//! 第二の試行が閉じたときは、捨てた選言と進めた遷移を後置の順の
//! 証明書の節にする。閉じないときは枝を印へ戻し、`cases` で展開する。試行の仕事は
//! 戻す前も戻した後も計上器に残る（設計書 01-12「Core calculus formalization with refinements」の
//! `discardTodo`）。
//!
//! 探索は証明書を組み立てるだけで、受理を決めない。受理は探索の後に検査器が
//! 同じ計上器で証明書を検査して決める（設計書 01-12「Surface checking and acceptance with refinements」）。
//! 探索の中から検査器を呼んで「閉じたか」を決めることはしない。
//!
//! 枝ごとに待ちと事実の並びを複製せず、`search::branch` の一本の配列と取り消しの
//! 記録で持つ。二つの子を持つ `cases` は、左の枝を調べ終えたところで記録を印へ
//! 戻してから右の枝を用意する。規則を一つ適用するたびに `Operation::Node` を、
//! 事実と待ちの変更は枝の状態が `Cleanup::RollbackEntry` の予約として数え、
//! 証明書の節は `CertificateTree::push_refutation` が数える。可変長の仕事は
//! 一つずつ数え、上限が尽きたときはその操作を行わずに
//! `SearchResult::Stopped(ProofStop::StepsExhausted)` を返す。

use super::arith::{ArithOutcome, close_branch_fast, close_branch_mode, close_interval};
use super::certificate::{
    BuiltinLemma, CertIx, CertificateNode, CertificateTree, CheckFailure, EqIx, EqNode, Linear,
    LinearStep, PreparedLeaf, RefIx, RefutationNode,
};
use super::keys::{KeyTable, certificate_keys, conjuncts, of_conjuncts, pred_linear_keys};
use super::nnf::{NnfArena, NnfNode, normalize};
use super::outcome::{Candidate, ProofMeasures, UnrealizedReason};
use super::query::VarSorts;
use super::realize::candidate_from_model;
use super::regex::pred_mentions_regex;
use super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::term::{clone_pred, clone_term, pred_hash, pred_size, term_eq};
use crate::types::refine::{Pred, Sort, Term};

mod atoms;
mod branch;

use atoms::{SearchKeys, Wrapper, apply_leaf_trigger, close_atom_at, collect_leaf_triggers};
use branch::{Branch, Mark};

/// 探索の段。探索の仕事はこの段で数える。
const PHASE: Phase = Phase::Search;

/// 探索の結果。
#[derive(Clone, PartialEq, Debug)]
pub enum SearchResult {
    /// 全ての枝を閉じた証明書。
    Closed(CertificateTree),
    /// 開いた枝の候補。
    Open(Candidate),
    /// steps の超過か係数の表現外。
    Stopped(ProofStop),
}

/// 探索の内部の結果。証明書は探索の外で作るので、ここでは閉じたかだけを返す。
enum Outcome {
    /// 全ての枝を閉じた。証明書は呼び出し側が持つ。
    Closed,
    /// 閉じられない枝があった。
    Open(Candidate),
}

/// 候補なしの開いた枝。算術の段が枝の全ての鍵に整数の値を割り当てたときは、
/// その割当を `realize::candidate_from_model` で鍵の項と値の組の候補にする。
///
/// この関数が返す空の候補は、割当を作れなかった枝のためのものである。値の無い
/// 鍵を 0 で埋めない。空の候補を実現できたとは扱わず、理由は「鍵に現れる原子が
/// 制約されていない」である。実現できるかは反例の実現の段が閉じた評価で確かめる。
fn open_candidate() -> Candidate {
    Candidate {
        keys: Vec::new(),
        reason: UnrealizedReason::UnconstrainedAtom,
    }
}

/// 反証の節を足し、節の番号を返す。
///
/// 番号の変換と木の規則の失敗は、探索の側の不変条件が破れたことを表すので
/// `ProofStop::Malformed` にする（言語の規則の失敗ではない）。
fn push_refutation<S: ActionSink>(
    tree: &mut CertificateTree,
    node: RefutationNode,
    meter: &mut StepMeter<'_, S>,
) -> Result<RefIx, ProofStop> {
    match tree.push_refutation(node, meter)? {
        Ok(index) => Ok(index),
        Err(_) => Err(ProofStop::Malformed),
    }
}

/// 証明書の節を足し、節の番号を返す。
fn push_certificate<S: ActionSink>(
    tree: &mut CertificateTree,
    node: CertificateNode,
    meter: &mut StepMeter<'_, S>,
) -> Result<CertIx, ProofStop> {
    match tree.push_certificate(node, meter)? {
        Ok(index) => Ok(index),
        Err(_) => Err(ProofStop::Malformed),
    }
}

/// 事実の `position` 番目が定数の矛盾なら、その位置の `CloseLinear` を足して閉じる。
///
/// 線形式の係数を一つずつ零と比べ、全て零で上端が負のときだけ閉じる。事実を
/// 一つ読む仕事は `Operation::Node`、係数と上端の比較は `Operation::CompareWord`
/// で数える。原子の矛盾（`closeAtom`）はこの段の対象ではない。
fn close_constant_fact_at<'id, S: ActionSink>(
    branch: &Branch<'id>,
    position: u32,
    arena: &NnfArena,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'id, S>,
) -> Result<Option<RefIx>, ProofStop> {
    // 事実の一つを読む仕事。
    meter.work(PHASE, Operation::Node)?;
    let Some(fact) = branch.fact(position) else {
        return Err(ProofStop::Malformed);
    };
    let Some(node) = arena.get(fact) else {
        return Err(ProofStop::Malformed);
    };
    let NnfNode::Linear(linear) = node else {
        return Ok(None);
    };
    let mut all_zero = true;
    for coefficient in &linear.coefficients {
        meter.work(PHASE, Operation::CompareWord)?;
        if *coefficient != 0 {
            all_zero = false;
            break;
        }
    }
    // 係数が全て零のときだけ上端を見る（Lean の
    // `l.coefficients = List.replicate l.coefficients.length 0 ∧ l.bound < 0`）。
    if all_zero {
        meter.work(PHASE, Operation::CompareWord)?;
        if linear.bound < 0 {
            return Ok(Some(push_refutation(
                tree,
                RefutationNode::CloseLinear(position),
                meter,
            )?));
        }
    }
    Ok(None)
}

/// 一つの葉で、事実の並びの定数の矛盾を探す。
///
/// 事実を先頭から一つずつ読み、位置を一つずつ数えて進める。中身の無い位置は無いが、
/// あったとしても数えて進める。見つからなければ `Ok(None)` を返す。
/// `checked` は前回までに矛盾なく読み終えた事実の数で、変わっていない接頭辞は
/// 読み直さない。枝を戻すときは呼び手が `checked` を 0 へ戻す。
fn close_constant_fact<'id, S: ActionSink>(
    branch: &Branch<'id>,
    arena: &NnfArena,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'id, S>,
    checked: &mut usize,
) -> Result<Option<RefIx>, ProofStop> {
    let mut position = u32::try_from(*checked).map_err(|_| ProofStop::Malformed)?;
    while branch.fact(position).is_some() {
        if let Some(index) = close_constant_fact_at(branch, position, arena, tree, meter)? {
            return Ok(Some(index));
        }
        position = position.checked_add(1).ok_or(ProofStop::Malformed)?;
    }
    *checked = usize::try_from(position).map_err(|_| ProofStop::Malformed)?;
    Ok(None)
}

/// 枝の線形式の事実を、位置と係数の列の並びにする。
///
/// 算術の段は事実の線形式だけを読み、原子の事実は読まない。線形式の係数を写す
/// 仕事は、一要素ごとに `Operation::Element` を数える。位置は枝の事実の位置その
/// ままなので、証明書の `Derive` の参照と対応する。
fn linear_facts<'id, S: ActionSink>(
    branch: &Branch<'id>,
    arena: &NnfArena,
    meter: &mut StepMeter<'id, S>,
) -> Result<Vec<(u32, Linear)>, ProofStop> {
    let count = u32::try_from(branch.fact_len()).map_err(|_| ProofStop::Malformed)?;
    let mut facts: Vec<(u32, Linear)> = Vec::new();
    let mut position: u32 = 0;
    while position < count {
        let fact = branch.fact(position).ok_or(ProofStop::Malformed)?;
        // 事実を一つ読む仕事。
        meter.work(PHASE, Operation::Node)?;
        match arena.get(fact) {
            Some(NnfNode::Linear(linear)) => {
                let mut coefficients = Vec::new();
                for coefficient in &linear.coefficients {
                    meter.work(PHASE, Operation::Element)?;
                    coefficients.push(*coefficient);
                }
                facts.push((
                    position,
                    Linear {
                        coefficients,
                        bound: linear.bound,
                    },
                ));
            }
            Some(_) => {}
            None => return Err(ProofStop::Malformed),
        }
        position = position.checked_add(1).ok_or(ProofStop::Malformed)?;
    }
    Ok(facts)
}

/// 算術の結果の写し一件。鍵の数、保存した時点の鍵の表の写し、線形式の
/// 事実の並び、整数の割当。鍵の表は失敗した候補の取り消しで位置が再利用
/// されるため、係数だけでなく鍵の項の一致も照合に要る。
type ArithCacheEntry = (u32, Vec<Term>, Vec<(u32, Linear)>, Vec<(u32, i128)>);

/// 速い経路で閉じなかった線形式の事実の写し一件。鍵の数、鍵の表の写しと
/// 事実の並び。
type CheapCacheEntry = (u32, Vec<Term>, Vec<(u32, Linear)>);

/// 鍵の表の先頭 `width` 件を写す。複製は項の節ごとに数える。
fn keys_snapshot<S: ActionSink>(
    table: &KeyTable,
    width: u32,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Term>, ProofStop> {
    let mut snapshot = Vec::new();
    let mut index: u32 = 0;
    while index < width {
        let term = table.get(index).ok_or(ProofStop::Malformed)?;
        snapshot.push(clone_term(term, PHASE, meter)?);
        index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
    }
    Ok(snapshot)
}

/// 保存した鍵の表の写しと、現在の鍵の表の同じ位置が一致するか。
/// 節の組を比べる仕事は `term_eq` が数える。
fn keys_snapshot_match<S: ActionSink>(
    snapshot: &[Term],
    table: &KeyTable,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    for (position, term) in snapshot.iter().enumerate() {
        let index = u32::try_from(position).map_err(|_| ProofStop::Malformed)?;
        let Some(current) = table.get(index) else {
            return Ok(false);
        };
        if !term_eq(term, current, PHASE, meter)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// 算術の結果の写しから、鍵の数と線形式の事実が一致する割当を引く。
///
/// 事実を一つ読むごとに `Operation::Node` を、係数と上端を比べるごとに
/// `Operation::CompareWord` を数える。写しの複製は要素ごとに数える。
fn arith_cache_lookup<S: ActionSink>(
    cache: &[ArithCacheEntry],
    table: &KeyTable,
    width: u32,
    facts: &[(u32, Linear)],
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<Vec<(u32, i128)>>, ProofStop> {
    for (cached_width, cached_keys, cached_facts, cached_model) in cache {
        meter.work(PHASE, Operation::Node)?;
        if cached_facts.len() != facts.len() {
            continue;
        }
        if !keys_snapshot_match(cached_keys, table, meter)? {
            continue;
        }
        // 鍵の表は枝をまたいで伸びるため、係数の列の長さが違っても、不足分を
        // 0 と読んで比べる（算術の段と同じ扱い）。一致した写しの割当は、増えた
        // 鍵の位置に 0 を足して現在の幅に合わせる（増えた位置の係数は 0 のため、
        // その割当は現在の事実も満たす）。
        if linear_facts_match(cached_facts, facts, meter)? {
            let mut values = Vec::new();
            for value in cached_model {
                meter.work(PHASE, Operation::Element)?;
                values.push(*value);
            }
            for index in *cached_width..width {
                meter.work(PHASE, Operation::Element)?;
                values.push((index, 0));
            }
            return Ok(Some(values));
        }
    }
    Ok(None)
}

/// 算術の結果を写しへ足す。事実と割当の複製を要素ごとに数える。
fn arith_cache_store<S: ActionSink>(
    cache: &mut Vec<ArithCacheEntry>,
    width: u32,
    table: &KeyTable,
    facts: &[(u32, Linear)],
    model: &[(u32, i128)],
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let stored_keys = keys_snapshot(table, width, meter)?;
    let mut stored_facts = Vec::new();
    for (position, linear) in facts {
        meter.work(PHASE, Operation::Element)?;
        let mut coefficients = Vec::new();
        for coefficient in &linear.coefficients {
            meter.work(PHASE, Operation::Element)?;
            coefficients.push(*coefficient);
        }
        stored_facts.push((
            *position,
            Linear {
                coefficients,
                bound: linear.bound,
            },
        ));
    }
    let mut stored_model = Vec::new();
    for value in model {
        meter.work(PHASE, Operation::Element)?;
        stored_model.push(*value);
    }
    meter.work(PHASE, Operation::Element)?;
    cache.push((width, stored_keys, stored_facts, stored_model));
    Ok(())
}

/// 線形式の事実の並びが一致するか。鍵の表の伸びに合わせて、不足分の係数を
/// 0 と読む。事実を一つ読むごとに `Operation::Node` を、係数と上端を比べる
/// ごとに `Operation::CompareWord` を数える。
fn linear_facts_match<S: ActionSink>(
    cached: &[(u32, Linear)],
    facts: &[(u32, Linear)],
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    if cached.len() != facts.len() {
        return Ok(false);
    }
    for ((cached_position, cached_linear), (position, linear)) in cached.iter().zip(facts.iter()) {
        meter.work(PHASE, Operation::Node)?;
        if cached_position != position {
            return Ok(false);
        }
        let width_max = cached_linear
            .coefficients
            .len()
            .max(linear.coefficients.len());
        for index in 0..width_max {
            meter.work(PHASE, Operation::CompareWord)?;
            let cached_coefficient = cached_linear.coefficients.get(index).copied().unwrap_or(0);
            let coefficient = linear.coefficients.get(index).copied().unwrap_or(0);
            if cached_coefficient != coefficient {
                return Ok(false);
            }
        }
        meter.work(PHASE, Operation::CompareWord)?;
        if cached_linear.bound != linear.bound {
            return Ok(false);
        }
    }
    Ok(true)
}

/// 速い経路で閉じなかった事実の写しに、一致するものがあるか。
fn cheap_cache_contains<S: ActionSink>(
    cache: &[CheapCacheEntry],
    table: &KeyTable,
    facts: &[(u32, Linear)],
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    for (_, cached_keys, cached_facts) in cache {
        meter.work(PHASE, Operation::Node)?;
        if !keys_snapshot_match(cached_keys, table, meter)? {
            continue;
        }
        if linear_facts_match(cached_facts, facts, meter)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// 速い経路で閉じなかった事実を写しへ足す。事実の複製を要素ごとに数える。
fn cheap_cache_store<S: ActionSink>(
    cache: &mut Vec<CheapCacheEntry>,
    width: u32,
    table: &KeyTable,
    facts: &[(u32, Linear)],
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let stored_keys = keys_snapshot(table, width, meter)?;
    let mut stored_facts = Vec::new();
    for (position, linear) in facts {
        meter.work(PHASE, Operation::Element)?;
        let mut coefficients = Vec::new();
        for coefficient in &linear.coefficients {
            meter.work(PHASE, Operation::Element)?;
            coefficients.push(*coefficient);
        }
        stored_facts.push((
            *position,
            Linear {
                coefficients,
                bound: linear.bound,
            },
        ));
    }
    meter.work(PHASE, Operation::Element)?;
    cache.push((width, stored_keys, stored_facts));
    Ok(())
}

/// 全ての算術の結果。証明書の節を足して閉じたか、整数の割当かである。
enum FullArith {
    /// 証明書の節を足して閉じた（節の根）。
    Closed(RefIx),
    /// 全ての事実を満たす整数の割当。
    Model(Vec<(u32, i128)>),
}

/// 全ての算術を一度試す。同じ線形式の事実の写しがあれば、閉じなかった割当を
/// 使い回す（小さい事実集合では照合と保存を省く）。
fn run_full_arith<S: ActionSink>(
    keys: &SearchKeys,
    facts: &[(u32, Linear)],
    next_fact: u32,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'_, S>,
    measures: &mut ProofMeasures,
    cache: &mut Vec<ArithCacheEntry>,
) -> Result<FullArith, ProofStop> {
    let optimized = keys.optimized();
    let width = keys.table().len();
    // 写しの照合と保存は、`dataEq` のある照会でのみ使う（基準の数えを保つ）。
    let use_cache = optimized && facts.len() >= 16;
    if use_cache && let Some(values) = arith_cache_lookup(cache, keys.table(), width, facts, meter)?
    {
        return Ok(FullArith::Model(values));
    }
    match close_branch_mode(
        keys.table(),
        facts,
        next_fact,
        tree,
        meter,
        measures,
        optimized,
    ) {
        ArithOutcome::Closed(index) => Ok(FullArith::Closed(index)),
        ArithOutcome::Stopped(stop) => Err(stop),
        ArithOutcome::Model(values) => {
            if use_cache {
                arith_cache_store(cache, width, keys.table(), facts, &values, meter)?;
            }
            Ok(FullArith::Model(values))
        }
    }
}

/// 選言を捨てて待ちを進めた結果。
enum TrialResult {
    /// 残りの待ちだけで枝が閉じた。証明書の反証の節の根を返す。
    Closed(RefIx),
    /// 待ちが空になった。呼ぶ側は鍵の表を使って上下端の矛盾を探せる。
    TryArithmetic {
        /// 閉じたときに証明書へ書く遷移。
        steps: Vec<TrialStep>,
        /// 算術で導出した事実を足す位置。
        next_fact: u32,
    },
}

/// 試行の中で待ちの先頭に適用した遷移。後置の証明書の節を組み立てるときに、
/// 逆順で `consume`・`discardTodo` の節にする。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TrialStep {
    /// `consume` で先頭を読んだ。
    Consume,
    /// `discardTodo` で先頭を捨てた。
    DiscardTodo,
}

/// 適用した遷移の列を、後置の証明書の節にする。
///
/// 列は適用した順に持つので、末尾から逆順に節を作る。各節の子は、その遷移の後に
/// 進んだ枝の節（最初は `current`）である。節の生成は `push_refutation` が数える。
fn wrap_trial_steps<'id, S: ActionSink>(
    tree: &mut CertificateTree,
    steps: &[TrialStep],
    mut current: RefIx,
    meter: &mut StepMeter<'id, S>,
) -> Result<RefIx, ProofStop> {
    for step in steps.iter().rev() {
        let node = match step {
            TrialStep::Consume => RefutationNode::Consume(current),
            TrialStep::DiscardTodo => RefutationNode::DiscardTodo(current),
        };
        current = push_refutation(tree, node, meter)?;
    }
    Ok(current)
}

/// 待ちの先頭の選言を捨て、残りの待ちを事実へ移しながら定数の矛盾と原子の
/// 矛盾を探す試行。
///
/// 選言を `discardTodo` で捨て、残りを検査器の `consume`・`discardTodo` と同じ
/// 遷移で進める。残りの選言も捨てるのは、捨てた条件を除いた弱い前提で矛盾する
/// ことを示せば、元の枝も矛盾するからである（Lean の `discardTodo` の健全性）。
/// 偽を読むとその場で枝が閉じる。定数の矛盾は、事実へ足した位置だけを
/// `close_constant_fact_at` で読む（既に読んだ事実は変わらない）。足した事実が
/// 原子なら、`close_atom_at` でその位置と既にある反対の符号の原子だけを比べる。
///
/// 閉じたときは、適用した遷移を後置の節にして根を返す。待ちを読み終えたときは
/// 呼ぶ側で線形算術を試せるよう、適用した遷移と次の事実の位置を返す。
fn discard_trial<'id, S: ActionSink>(
    branch: &mut Branch<'id>,
    arena: &NnfArena,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'id, S>,
    measures: &mut ProofMeasures,
    hashes: &mut Vec<Option<(u64, bool)>>,
    optimized: bool,
) -> Result<TrialResult, ProofStop> {
    let mut steps: Vec<TrialStep> = Vec::new();

    // 先頭の選言を捨てる。`run` が先頭を選言と確かめているので、空なら
    // 探索の側の不変条件が破れている。
    if branch.pop_todo(meter)?.is_none() {
        return Err(ProofStop::Malformed);
    }
    meter.work(PHASE, Operation::Element)?;
    steps.push(TrialStep::DiscardTodo);

    // 次に事実へ足す位置。事実の並びの長さは O(1) で読める。
    let mut next_fact = u32::try_from(branch.fact_len()).map_err(|_| ProofStop::Malformed)?;

    loop {
        let Some(head) = branch.todo_head() else {
            return Ok(TrialResult::TryArithmetic { steps, next_fact });
        };
        // 待ちの先頭を読む仕事。
        meter.work(PHASE, Operation::Node)?;
        let Some(node) = arena.get(head) else {
            return Err(ProofStop::Malformed);
        };
        match node {
            NnfNode::Truth => {
                branch.pop_todo(meter)?;
                meter.work(PHASE, Operation::Element)?;
                steps.push(TrialStep::Consume);
            }
            NnfNode::Falsity => {
                // 偽はその場で枝を閉じ、子の節は読まれない（Lean の
                // `.falsity :: _ => true`）。木の規則を満たす子を置いてから
                // 偽を読む `consume` の節で包む。
                let placeholder = push_refutation(tree, RefutationNode::CloseLinear(0), meter)?;
                let current = push_refutation(tree, RefutationNode::Consume(placeholder), meter)?;
                return Ok(TrialResult::Closed(wrap_trial_steps(
                    tree, &steps, current, meter,
                )?));
            }
            NnfNode::Linear(_) | NnfNode::Literal { .. } => {
                let linear = matches!(node, NnfNode::Linear(_));
                branch.pop_todo(meter)?;
                branch.push_fact(head, linear, meter)?;
                measures.appended_facts = measures.appended_facts.saturating_add(1);
                measures.generated_constraints = measures.generated_constraints.saturating_add(1);
                meter.work(PHASE, Operation::Element)?;
                steps.push(TrialStep::Consume);
                if let Some(index) = close_constant_fact_at(branch, next_fact, arena, tree, meter)?
                {
                    return Ok(TrialResult::Closed(wrap_trial_steps(
                        tree, &steps, index, meter,
                    )?));
                }
                if let Some(index) =
                    close_atom_at(branch, arena, next_fact, tree, meter, hashes, optimized)?
                {
                    return Ok(TrialResult::Closed(wrap_trial_steps(
                        tree, &steps, index, meter,
                    )?));
                }
                next_fact = next_fact.checked_add(1).ok_or(ProofStop::Malformed)?;
            }
            NnfNode::And(left, right) => {
                branch.pop_todo(meter)?;
                branch.push_todo(*right, meter)?;
                branch.push_todo(*left, meter)?;
                meter.work(PHASE, Operation::Element)?;
                steps.push(TrialStep::Consume);
            }
            NnfNode::Or(..) => {
                branch.pop_todo(meter)?;
                meter.work(PHASE, Operation::Element)?;
                steps.push(TrialStep::DiscardTodo);
            }
        }
    }
}

/// 枝の状態と否定標準形の配列を、入口の状態へ戻す。
///
/// 枝の取り消しの記録は予約を破棄し、否定標準形の配列は長さを零へ戻す。後始末の
/// 仕事も計上器で数えるので、上限が尽きたときはその停止を返す。
fn cleanup<'id, S: ActionSink>(
    branch: &mut Branch<'id>,
    arena: &mut NnfArena,
    base: Mark,
    meter: &mut StepMeter<'id, S>,
) -> Result<(), ProofStop> {
    branch.leave(base, meter)?;
    arena.truncate(0, PHASE, meter)?;
    Ok(())
}

/// 組み立ての段。探索が記録した中間の証明書を、最終の鍵の表で番号を引いた
/// 密な証明書へ組み直す仕事をこの段で数える。
const ASSEMBLE_PHASE: Phase = Phase::WriteCertificate;

/// 鍵の表の検査の停止を、探索の停止の理由へ写す。
///
/// 検査の失敗は証明書の不変条件が破れたことを表すので `Malformed` にする。
/// 計上の停止はその理由のまま返す。`ProofStop::Malformed` は検査の失敗には
/// 入らない（署名の第7節）ので、来たら処理系の不具合として `Malformed` にする。
fn assemble_stop(failure: CheckFailure) -> ProofStop {
    match failure {
        CheckFailure::Stopped(ProofStop::StepsExhausted) => ProofStop::StepsExhausted,
        CheckFailure::Stopped(ProofStop::CoefficientRepresentation) => {
            ProofStop::CoefficientRepresentation
        }
        CheckFailure::Stopped(ProofStop::Malformed) | CheckFailure::Malformed(_) => {
            ProofStop::Malformed
        }
    }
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

/// 登録済みの論理補題を写す。構成子の名前の列だけを一要素ずつ数えて写す。
fn copy_lemma<S: ActionSink>(
    lemma: &BuiltinLemma,
    meter: &mut StepMeter<'_, S>,
) -> Result<BuiltinLemma, ProofStop> {
    Ok(match lemma {
        BuiltinLemma::Closed => BuiltinLemma::Closed,
        BuiltinLemma::LengthNonnegative => BuiltinLemma::LengthNonnegative,
        BuiltinLemma::MeasureNonnegative => BuiltinLemma::MeasureNonnegative,
        BuiltinLemma::BooleanApart => BuiltinLemma::BooleanApart,
        BuiltinLemma::CompareComplement => BuiltinLemma::CompareComplement,
        BuiltinLemma::CharactersSubset => BuiltinLemma::CharactersSubset,
        BuiltinLemma::ConstructorApart => BuiltinLemma::ConstructorApart,
        BuiltinLemma::SameObservation => BuiltinLemma::SameObservation,
        BuiltinLemma::ScalarOrder => BuiltinLemma::ScalarOrder,
        BuiltinLemma::CharacterCodeRange => BuiltinLemma::CharacterCodeRange,
        BuiltinLemma::CharacterCompare => BuiltinLemma::CharacterCompare,
        BuiltinLemma::FloatCompareClass => BuiltinLemma::FloatCompareClass,
        BuiltinLemma::FieldAtom { sort, constructors } => {
            let mut copied = Vec::new();
            for constructor in constructors {
                meter.work(ASSEMBLE_PHASE, Operation::Element)?;
                copied.push(constructor.clone());
            }
            BuiltinLemma::FieldAtom {
                sort: copy_sort(sort),
                constructors: copied,
            }
        }
        BuiltinLemma::Measured => BuiltinLemma::Measured,
        BuiltinLemma::ListValueLength => BuiltinLemma::ListValueLength,
        BuiltinLemma::DataEqRefl => BuiltinLemma::DataEqRefl,
        BuiltinLemma::DataEqChain => BuiltinLemma::DataEqChain,
        BuiltinLemma::DataEqClosed => BuiltinLemma::DataEqClosed,
        BuiltinLemma::DataEqFieldCongr {
            reference,
            constructors,
        } => {
            let mut copied = Vec::new();
            for constructor in constructors {
                meter.work(ASSEMBLE_PHASE, Operation::Element)?;
                copied.push(constructor.clone());
            }
            BuiltinLemma::DataEqFieldCongr {
                reference: reference.clone(),
                constructors: copied,
            }
        }
        BuiltinLemma::DataEqConstructedField {
            reference,
            constructors,
        } => {
            let mut copied = Vec::new();
            for constructor in constructors {
                meter.work(ASSEMBLE_PHASE, Operation::Element)?;
                copied.push(constructor.clone());
            }
            BuiltinLemma::DataEqConstructedField {
                reference: reference.clone(),
                constructors: copied,
            }
        }
        BuiltinLemma::DivMod => BuiltinLemma::DivMod,
        BuiltinLemma::ListSliceLength => BuiltinLemma::ListSliceLength,
        BuiltinLemma::ListAtSlice {
            sort,
            constructors,
            result_data,
        } => {
            let mut copied = Vec::new();
            for constructor in constructors {
                meter.work(ASSEMBLE_PHASE, Operation::Element)?;
                copied.push(constructor.clone());
            }
            BuiltinLemma::ListAtSlice {
                sort: copy_sort(sort),
                constructors: copied,
                result_data: result_data.clone(),
            }
        }
        BuiltinLemma::ListSliceWhole => BuiltinLemma::ListSliceWhole,
        BuiltinLemma::RegexUnsat { pos, neg, witness } => {
            let mut copied_pos = Vec::new();
            for pattern in pos {
                meter.work(ASSEMBLE_PHASE, Operation::Element)?;
                copied_pos.push(pattern.clone());
            }
            let mut copied_neg = Vec::new();
            for pattern in neg {
                meter.work(ASSEMBLE_PHASE, Operation::Element)?;
                copied_neg.push(pattern.clone());
            }
            let mut copied_witness = Vec::new();
            for state in witness {
                meter.work(ASSEMBLE_PHASE, Operation::Element)?;
                copied_witness.push(state.clone());
            }
            BuiltinLemma::RegexUnsat {
                pos: copied_pos,
                neg: copied_neg,
                witness: copied_witness,
            }
        }
        BuiltinLemma::RegexLength { pattern } => {
            meter.work(ASSEMBLE_PHASE, Operation::Element)?;
            BuiltinLemma::RegexLength {
                pattern: pattern.clone(),
            }
        }
        BuiltinLemma::RegexChars { pattern, lo, hi } => {
            meter.work(ASSEMBLE_PHASE, Operation::Element)?;
            BuiltinLemma::RegexChars {
                pattern: pattern.clone(),
                lo: *lo,
                hi: *hi,
            }
        }
        BuiltinLemma::CharactersBytes { lo, hi } => {
            BuiltinLemma::CharactersBytes { lo: *lo, hi: *hi }
        }
        BuiltinLemma::RegexPatternOfMatch => BuiltinLemma::RegexPatternOfMatch,
    })
}

/// 検査に渡す葉を写す。述語・引数・参照を一要素ずつ数えて写す。
fn copy_leaf<S: ActionSink>(
    leaf: &PreparedLeaf,
    meter: &mut StepMeter<'_, S>,
) -> Result<PreparedLeaf, ProofStop> {
    let predicate = clone_pred(&leaf.predicate, ASSEMBLE_PHASE, meter)?;
    let lemma = copy_lemma(&leaf.lemma, meter)?;
    let mut arguments = Vec::new();
    for argument in &leaf.arguments {
        let argument = clone_term(argument, ASSEMBLE_PHASE, meter)?;
        meter.work(ASSEMBLE_PHASE, Operation::Element)?;
        arguments.push(argument);
    }
    let mut references = Vec::new();
    for reference in &leaf.references {
        meter.work(ASSEMBLE_PHASE, Operation::Element)?;
        references.push(*reference);
    }
    Ok(PreparedLeaf {
        predicate,
        lemma,
        arguments,
        references,
    })
}

/// 中間の線形式を、最終の鍵の表の幅の密な線形式へ写す。
///
/// 中間の係数の位置は、探索が導出の節を作ったときの探索の鍵の表の位置である。
/// その位置の項を探索の鍵の表から引き、最終の鍵の表の最初の構造一致の位置へ
/// 係数を足す。引けない項は処理系の不具合として止める。幅の分の零の生成と、
/// 係数を一要素ずつ読む仕事を数える。
fn dense_linear<S: ActionSink>(
    linear: &Linear,
    keys: &KeyTable,
    final_keys: &KeyTable,
    meter: &mut StepMeter<'_, S>,
) -> Result<Linear, ProofStop> {
    let width = final_keys.len();
    let width_usize = usize::try_from(width).map_err(|_| ProofStop::Malformed)?;
    let mut coefficients: Vec<i128> = Vec::new();
    for _ in 0..width_usize {
        meter.work(ASSEMBLE_PHASE, Operation::Element)?;
        coefficients.push(0);
    }
    for (position, coefficient) in linear.coefficients.iter().enumerate() {
        meter.work(ASSEMBLE_PHASE, Operation::CompareWord)?;
        if *coefficient == 0 {
            continue;
        }
        let position = u32::try_from(position).map_err(|_| ProofStop::Malformed)?;
        let term = keys.get(position).ok_or(ProofStop::Malformed)?;
        let key = final_keys
            .lookup(term, ASSEMBLE_PHASE, meter)?
            .ok_or(ProofStop::Malformed)?;
        let index = usize::try_from(key).map_err(|_| ProofStop::Malformed)?;
        let slot = coefficients.get_mut(index).ok_or(ProofStop::Malformed)?;
        *slot = (*slot)
            .checked_add(*coefficient)
            .ok_or(ProofStop::Malformed)?;
    }
    Ok(Linear {
        coefficients,
        bound: linear.bound,
    })
}

/// 線形の導出の一段を、最終の鍵の表の番号を持つ密な段へ写す。
fn dense_step<S: ActionSink>(
    step: &LinearStep,
    keys: &KeyTable,
    final_keys: &KeyTable,
    meter: &mut StepMeter<'_, S>,
) -> Result<LinearStep, ProofStop> {
    match step {
        LinearStep::Combine { terms, expected } => {
            let expected = dense_linear(expected, keys, final_keys, meter)?;
            let mut copied = Vec::new();
            for (position, multiplier) in terms {
                meter.work(ASSEMBLE_PHASE, Operation::Element)?;
                copied.push((*position, *multiplier));
            }
            Ok(LinearStep::Combine {
                terms: copied,
                expected,
            })
        }
        LinearStep::Round {
            source,
            divisor,
            expected,
        } => {
            let expected = dense_linear(expected, keys, final_keys, meter)?;
            Ok(LinearStep::Round {
                source: *source,
                divisor: *divisor,
                expected,
            })
        }
    }
}

/// 中間の鍵の位置を、最終の鍵の表の最初の構造一致の位置へ写す。
///
/// 探索の鍵の表から項を引き、最終の鍵の表を引く。引けない項は処理系の不具合として
/// 止める（先頭の鍵や 0 番で埋めない）。
fn dense_key<S: ActionSink>(
    key: u32,
    keys: &KeyTable,
    final_keys: &KeyTable,
    meter: &mut StepMeter<'_, S>,
) -> Result<u32, ProofStop> {
    let term = keys.get(key).ok_or(ProofStop::Malformed)?;
    final_keys
        .lookup(term, ASSEMBLE_PHASE, meter)?
        .ok_or(ProofStop::Malformed)
}

/// 反証の節を、最終の鍵の表の番号を持つ節へ写す。
fn dense_refutation<S: ActionSink>(
    node: &RefutationNode,
    keys: &KeyTable,
    final_keys: &KeyTable,
    meter: &mut StepMeter<'_, S>,
) -> Result<RefutationNode, ProofStop> {
    Ok(match node {
        RefutationNode::Consume(next) => RefutationNode::Consume(*next),
        RefutationNode::Cases(left, right) => RefutationNode::Cases(*left, *right),
        RefutationNode::Derive(step, next) => {
            RefutationNode::Derive(dense_step(step, keys, final_keys, meter)?, *next)
        }
        RefutationNode::CloseLinear(position) => RefutationNode::CloseLinear(*position),
        RefutationNode::CloseAtom { positive, negative } => RefutationNode::CloseAtom {
            positive: *positive,
            negative: *negative,
        },
        RefutationNode::Split {
            key,
            cut,
            left,
            right,
        } => RefutationNode::Split {
            key: dense_key(*key, keys, final_keys, meter)?,
            cut: *cut,
            left: *left,
            right: *right,
        },
        RefutationNode::DiscardTodo(next) => RefutationNode::DiscardTodo(*next),
        RefutationNode::DiscardFact(position, next) => {
            RefutationNode::DiscardFact(*position, *next)
        }
        RefutationNode::Builtin(leaf, next) => {
            let leaf = copy_leaf(leaf, meter)?;
            RefutationNode::Builtin(Box::new(leaf), *next)
        }
    })
}

/// 証明書の節を、最終の鍵の表の番号を持つ節へ写す。
fn dense_certificate<S: ActionSink>(
    node: &CertificateNode,
    meter: &mut StepMeter<'_, S>,
) -> Result<CertificateNode, ProofStop> {
    Ok(match node {
        CertificateNode::Use(index) => CertificateNode::Use(*index),
        CertificateNode::Leaf(leaf) => CertificateNode::Leaf(Box::new(copy_leaf(leaf, meter)?)),
        CertificateNode::Substitute {
            predicate,
            left,
            right,
            eq,
            proof,
            mode,
        } => CertificateNode::Substitute {
            predicate: Box::new(clone_pred(predicate, ASSEMBLE_PHASE, meter)?),
            left: Box::new(clone_term(left, ASSEMBLE_PHASE, meter)?),
            right: Box::new(clone_term(right, ASSEMBLE_PHASE, meter)?),
            eq: *eq,
            proof: *proof,
            mode: *mode,
        },
        CertificateNode::Consume(next) => CertificateNode::Consume(*next),
        CertificateNode::Cases(left, right) => CertificateNode::Cases(*left, *right),
        CertificateNode::Discard(next) => CertificateNode::Discard(*next),
        CertificateNode::Refute(reference) => CertificateNode::Refute(*reference),
    })
}

/// 等号の証拠の節を写す。中央の項だけを数えて写す。
fn dense_equality<S: ActionSink>(
    node: &EqNode,
    meter: &mut StepMeter<'_, S>,
) -> Result<EqNode, ProofStop> {
    Ok(match node {
        EqNode::Refl => EqNode::Refl,
        EqNode::Symm(inner) => EqNode::Symm(*inner),
        EqNode::Trans {
            middle,
            left,
            right,
        } => EqNode::Trans {
            middle: clone_term(middle, ASSEMBLE_PHASE, meter)?,
            left: *left,
            right: *right,
        },
        EqNode::Add(left, right) => EqNode::Add(*left, *right),
        EqNode::Neg(inner) => EqNode::Neg(*inner),
        EqNode::Scale(coefficient, inner) => EqNode::Scale(*coefficient, *inner),
        EqNode::Hyp(index) => EqNode::Hyp(*index),
        EqNode::Field(inner) => EqNode::Field(*inner),
        EqNode::Measure(inner) => EqNode::Measure(*inner),
    })
}

/// 探索が記録した中間の証明書を、葉の揃った木から作った最終の鍵の表で組み直す。
///
/// 中間の証明書は、導出の期待する式を探索の鍵の位置で、`Split` の鍵を探索の
/// 鍵の位置で持つ。最終の鍵の表は `Certificate.keys`（前提の鍵・結論の鍵・
/// 証明書の木の順の追加の鍵）であり、探索の鍵の順と違うことがある。そこで、
/// 中間の位置を項に直し、最終の鍵の表の最初の構造一致の位置へ引いて、密な
/// `Linear` と `Split` の鍵の番号を持つ証明書の節を作る。引けない項は処理系の
/// 不具合として止める（0 番や先頭の鍵で埋めない）。
///
/// 中間の木の節と最終の木の節は一対一で、番号も同じである。両方の段の仕事
/// （中間の節の読取り、項の引き当て、密な式の作成、最終の節の生成）を数える。
fn assemble<'id, S: ActionSink>(
    premise: &Pred,
    goal: &Pred,
    intermediate: &CertificateTree,
    keys: &KeyTable,
    meter: &mut StepMeter<'id, S>,
) -> Result<CertificateTree, ProofStop> {
    let final_keys = certificate_keys(premise, goal, intermediate, ASSEMBLE_PHASE, meter)
        .map_err(assemble_stop)?;
    let mut tree = CertificateTree::new();

    let mut refutation: u32 = 0;
    while let Some(node) = intermediate.refutation(RefIx(refutation)) {
        meter.work(ASSEMBLE_PHASE, Operation::Node)?;
        let node = dense_refutation(node, keys, &final_keys, meter)?;
        let index = push_refutation(&mut tree, node, meter)?;
        if index != RefIx(refutation) {
            return Err(ProofStop::Malformed);
        }
        refutation = refutation.checked_add(1).ok_or(ProofStop::Malformed)?;
    }

    let mut equality: u32 = 0;
    while let Some(node) = intermediate.equality(EqIx(equality)) {
        meter.work(ASSEMBLE_PHASE, Operation::Node)?;
        let node = dense_equality(node, meter)?;
        let index = match tree.push_equality(node, meter)? {
            Ok(index) => index,
            Err(_) => return Err(ProofStop::Malformed),
        };
        if index != EqIx(equality) {
            return Err(ProofStop::Malformed);
        }
        equality = equality.checked_add(1).ok_or(ProofStop::Malformed)?;
    }

    let mut certificate: u32 = 0;
    while let Some(node) = intermediate.certificate(CertIx(certificate)) {
        meter.work(ASSEMBLE_PHASE, Operation::Node)?;
        let node = dense_certificate(node, meter)?;
        let index = push_certificate(&mut tree, node, meter)?;
        if index != CertIx(certificate) {
            return Err(ProofStop::Malformed);
        }
        certificate = certificate.checked_add(1).ok_or(ProofStop::Malformed)?;
    }

    let root = intermediate.root().ok_or(ProofStop::Malformed)?;
    match tree.set_root(root, meter)? {
        Ok(()) => {}
        Err(_) => return Err(ProofStop::Malformed),
    }
    Ok(tree)
}

/// 探索の本体。証明書の配列は呼び出し側が持ち、閉じたときは根まで組み立ててある。
fn run<'id, S: ActionSink>(
    premises: &[Pred],
    goal: &Pred,
    branch: &mut Branch<'id>,
    arena: &mut NnfArena,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'id, S>,
    measures: &mut ProofMeasures,
) -> Result<Outcome, ProofStop> {
    // 入力の述語と項の節の数を、明示の積み重ねで数える。
    let mut input_nodes: u64 = 0;
    for premise in premises {
        let size = pred_size(premise, PHASE, meter)?;
        input_nodes = input_nodes.checked_add(size).ok_or(ProofStop::Malformed)?;
    }
    let goal_size = pred_size(goal, PHASE, meter)?;
    input_nodes = input_nodes
        .checked_add(goal_size)
        .ok_or(ProofStop::Malformed)?;
    measures.input_nodes = measures.input_nodes.saturating_add(input_nodes);

    // 前提を、各前提の連言の葉を左から並べた列へほどき、一つの連言へ組み直す。
    // 葉は一つずつ数えて積む（長さに比例する移しを一回の操作として数えない）。
    let mut flat: Vec<Pred> = Vec::new();
    // 前提の連言の葉に `dataEq` があるか。葉の段で算術を後回しにするかの安い検査に使う
    // （既に数えている葉の走査で見るので、新しい計上は増やさない）。
    let mut query_has_data_eq = false;
    for premise in premises {
        let leaves = conjuncts(premise, PHASE, meter)?;
        for leaf in leaves {
            meter.work(PHASE, Operation::Element)?;
            if matches!(leaf, Pred::ObsEq(Sort::Data, ..)) {
                query_has_data_eq = true;
            }
            flat.push(leaf);
        }
    }
    let premise = of_conjuncts(flat, PHASE, meter)?;

    // 鍵は検査器の `Certificate.keys` と同じ順（前提の鍵、結論の鍵、証明書の
    // 追加の鍵）で作る。追加の鍵は、補題の葉を足すたびにその述語の線形の鍵を
    // 末尾へ足して作り直す（検査器は葉の述語の鍵を木の前置の順に足す）。
    let mut key_terms = Vec::new();
    pred_linear_keys(&premise, &mut key_terms, PHASE, meter)?;
    pred_linear_keys(goal, &mut key_terms, PHASE, meter)?;
    // 正規表現の原子を含む照会でも、重複を省く鍵の追加と既適用の葉の索引を使う。
    // 一致の葉は長さと byte 数の鍵を重ねて足すので、重複を残すと算術の仕事が
    // 鍵の数に従って膨らむ。どちらも含まない照会は基準の順序と数えを保つ。
    let deduplicate =
        query_has_data_eq || pred_mentions_regex(&premise) || pred_mentions_regex(goal);
    let mut keys = SearchKeys::from_terms_mode(key_terms, meter, deduplicate)?;

    // `and premise (not goal)` を作り、正の極性で否定標準形へ正規化する。
    // 節の生成は `normalize` が数える。`not goal` と `and` の二節も数える。
    // 組み立ての段が前提の鍵を作り直すので、前提そのものは残し、複製を式へ入れる。
    let premise_copy = clone_pred(&premise, PHASE, meter)?;
    let goal_copy = clone_pred(goal, PHASE, meter)?;
    meter.work(PHASE, Operation::Element)?;
    meter.work(PHASE, Operation::Element)?;
    let formula = Pred::And(
        Box::new(premise_copy),
        Box::new(Pred::Not(Box::new(goal_copy))),
    );
    let Some(start) = normalize(keys.table(), &formula, false, arena, PHASE, meter)? else {
        // 線形化できない述語は、この段では閉じる根拠を作れない。閉じたとは言わない。
        return Ok(Outcome::Open(open_candidate()));
    };
    // 正規化は根の連言の左（前提）をすべて書いてから右（結論の否定）を書く。
    // 後から加える補題と同じく、結論の否定の選言では追加の算術を試さない。
    let Some(NnfNode::And(premise_root, _)) = arena.get(start) else {
        return Err(ProofStop::Malformed);
    };
    let premise_root = *premise_root;

    // 待ちを `[start]`、事実を空から始める（Lean の `refute keys [start] []`）。
    branch.push_todo(start, meter)?;
    measures.branches = measures.branches.saturating_add(1);

    // 二つの子を持つ `cases` の、左の枝を調べ終えた後の続き。
    //
    // `base` はこの `cases` の外側の積み重ねの長さ、`outer` は `cases` を
    // 適用する前の積み重ねの長さである。左の枝を調べ終えたら `outer` まで戻し、
    // 右の枝を調べ終えたら `base` まで戻して `cases` の節を外側の遷移へ渡す。
    enum Frame {
        /// 左の枝が閉じた。印へ戻して右の枝を用意する。
        CasesLeft {
            /// この `cases` の外側の遷移の数。
            base: usize,
            /// `cases` を適用する前の遷移の数。
            outer: usize,
            /// 規則を適用する前の枝の印。
            mark: Mark,
            /// 規則を適用する前の否定標準形の配列の長さ。
            arena: u32,
            /// 右の枝の節。
            right_todo: super::nnf::NnfIx,
        },
        /// 右の枝が閉じた。両方の枝をまとめる `cases` の節を作る。
        CasesRight {
            /// この `cases` の外側の遷移の数。
            base: usize,
            /// 規則を適用する前の枝の印。
            mark: Mark,
            /// 規則を適用する前の否定標準形の配列の長さ。
            arena: u32,
            /// 左の枝の節。
            left: RefIx,
        },
    }

    let mut frames: Vec<Frame> = Vec::new();
    // 現在の枝で、閉じた葉の上に重ねる遷移。外側から内側の順に積む。
    let mut pending: Vec<Wrapper> = Vec::new();
    // `pending` と並ぶ、補題の種類の番号と述語の hash。`Consume` は `None`。
    let mut pending_hashes: Vec<Option<(u8, u64)>> = Vec::new();
    // 既に足した補題の索引。`pending_hashes` は取り出すときの対応付けに使う。
    let mut pending_index: std::collections::HashSet<(u8, u64)> = std::collections::HashSet::new();
    // 現在の枝が属する `cases` の、外側の遷移の数。
    let mut boundary: usize = 0;
    // 葉が閉じたときの節。閉じていなければ `None`。
    let mut closed: Option<RefIx> = None;
    // 前回の算術を試したときの線形式の事実の数。枝の事実は末尾に足すだけなので、
    // 数が変わらなければ同じ事実に対する算術をやり直さない。`None` はやり直す印で、
    // 枝を出たときに戻す。
    let mut arithmetic_at: Option<usize> = None;
    // 定数の矛盾の走査で矛盾なく読み終えた事実の数。枝を戻すときに 0 へ戻す。
    let mut constant_checked: usize = 0;
    // 事実ごとの原子の hash と符号。枝を戻すときは事実の数へ切り詰める。
    let mut literal_hashes: Vec<Option<(u64, bool)>> = Vec::new();
    // 前回の全ての算術（速い経路を含む段とは別に、消去と整数の判断）を試したときの
    // 線形式の事実の数。後回しの段で同じ事実に対して二度試さないために使う。
    let mut full_arith_at: Option<usize> = None;
    // 前回の算術が見た線形式の事実と、返した整数の割当。算術を飛ばした葉でも、
    // 開いた枝の候補を作るために使う。
    let mut last_facts: Vec<(u32, Linear)> = Vec::new();
    let mut last_model: Option<Vec<(u32, i128)>> = None;
    // 枝をまたいで使い回す算術の結果。鍵の数と線形式の事実（位置・係数・上端）が
    // 同じ枝では、算術が閉じないことと整数の割当は同じであるため、閉じなかった
    // 結果だけを写しておく。証明書の節を足す結果は枝ごとに違うため写さない。
    let mut arith_cache: Vec<ArithCacheEntry> = Vec::new();
    // 速い経路で閉じなかった線形式の事実の写し。同じ事実の枝では速い経路も
    // 閉じないため、枝をまたいで速い経路を省ける。
    let mut cheap_cache: Vec<CheapCacheEntry> = Vec::new();

    loop {
        if let Some(mut index) = closed.take() {
            // いま閉じた枝の遷移を、内側から順に重ねる。
            while pending.len() > boundary {
                let wrapper = pending.pop().ok_or(ProofStop::Malformed)?;
                if deduplicate {
                    meter.work(PHASE, Operation::Node)?;
                    if let Some(Some(entry)) = pending_hashes.pop() {
                        pending_index.remove(&entry);
                    }
                } else {
                    let _ = pending_hashes.pop();
                }
                index = match wrapper {
                    Wrapper::Consume => {
                        push_refutation(tree, RefutationNode::Consume(index), meter)?
                    }
                    Wrapper::Builtin(leaf) => {
                        push_refutation(tree, RefutationNode::Builtin(leaf, index), meter)?
                    }
                };
            }
            let Some(frame) = frames.pop() else {
                // 根の反証が閉じた。証明書の根を決め、届かない節が無いことを確かめる。
                let root = push_certificate(tree, CertificateNode::Refute(index), meter)?;
                match tree.set_root(root, meter)? {
                    Ok(()) => {}
                    Err(_) => return Err(ProofStop::Malformed),
                }
                // 全ての枝が閉じたので、葉の述語の揃った木から最終の鍵の表を作り、
                // 中間の形の証明書を密な形へ組み立てる。導出の期待する式と `Split`
                // の鍵は、探索の途中の鍵の位置ではなく、最終の鍵の表の番号になる。
                let assembled = assemble(&premise, goal, tree, keys.table(), meter)?;
                // 中間の木は結果として残らない。節ごとの予約をここで破棄してから、
                // 組み立てた木へ入れ替える（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
                let intermediate = std::mem::take(tree);
                intermediate.discard_reservations(meter)?;
                *tree = assembled;
                measures.certificate_nodes = tree.node_count();
                return Ok(Outcome::Closed);
            };
            match frame {
                Frame::CasesLeft {
                    base,
                    outer,
                    mark,
                    arena: arena_mark,
                    right_todo,
                } => {
                    // 左の枝の変更を印へ戻し、選言の右の節を待ちの先頭へ足す。
                    branch.leave(mark, meter)?;
                    arena.truncate(arena_mark, PHASE, meter)?;
                    arithmetic_at = None;
                    full_arith_at = None;
                    constant_checked = 0;
                    literal_hashes.truncate(branch.fact_len());
                    if branch.pop_todo(meter)?.is_none() {
                        return Err(ProofStop::Malformed);
                    }
                    branch.push_todo(right_todo, meter)?;
                    // 選言の右の枝をここから探索する。探索した枝の数が一つ増える。
                    measures.branches = measures.branches.saturating_add(1);
                    frames.push(Frame::CasesRight {
                        base,
                        mark,
                        arena: arena_mark,
                        left: index,
                    });
                    boundary = outer;
                }
                Frame::CasesRight {
                    base,
                    mark,
                    arena: arena_mark,
                    left,
                } => {
                    // 右の枝の変更を印へ戻し、両方の枝を `cases` の節にまとめる。
                    branch.leave(mark, meter)?;
                    arena.truncate(arena_mark, PHASE, meter)?;
                    arithmetic_at = None;
                    full_arith_at = None;
                    constant_checked = 0;
                    literal_hashes.truncate(branch.fact_len());
                    let cases = push_refutation(tree, RefutationNode::Cases(left, index), meter)?;
                    boundary = base;
                    closed = Some(cases);
                }
            }
            continue;
        }

        // 待ちが空なら枝の葉である。定数の矛盾と区間・差分の算術の矛盾の順に
        // 閉じる根拠を探す。原子の矛盾は、原子を事実へ移したときに閉じている。
        if branch.todo_head().is_none() {
            if !query_has_data_eq {
                constant_checked = 0;
            }
            if let Some(index) =
                close_constant_fact(branch, arena, tree, meter, &mut constant_checked)?
            {
                closed = Some(index);
                continue;
            }
            // 区間の速い経路と差分の速い経路で算術の矛盾を探す。閉じなければ、
            // 葉を足して続ける。
            //
            // 導出の期待する式は、ここで閉じた枝の時点の探索の鍵の位置で記録する。
            // 後に調べる枝が葉の鍵を足しても、全ての枝が閉じた後に最終の鍵の表で
            // 組み立て直すので、幅や番号の食い違いは起きない。
            // 葉を足しても線形式の事実が増えていなければ、同じ事実に対する速い
            // 経路をやり直さない。前回の事実の数をそのまま使う。
            let linear_count = branch.linear_fact_count();
            // 前提に `dataEq` がある照会だけ、消去と整数の判断を `dataEq` の葉の
            // 後に試す。合同閉包で導いた欄の等号を算術に渡すためで、葉を足す前に
            // 消去を繰り返さない。`dataEq` の無い照会は従来どおり全ての算術を
            // 先に試し、契機の収集は算術の後にだけ行う。
            let deferred = query_has_data_eq;
            if arithmetic_at != Some(linear_count) {
                last_facts = linear_facts(branch, arena, meter)?;
                let next_fact =
                    u32::try_from(branch.fact_len()).map_err(|_| ProofStop::Malformed)?;
                if deferred {
                    // 途中では区間と差分の速い経路だけを試す。速い経路で閉じなかった
                    // 事実は写しに残し、同じ事実の枝では速い経路を省く。
                    let width = keys.table().len();
                    // 小さい事実集合では照合と保存の方が速い経路より高くつくため、
                    // 写しは事実の多い枝でのみ使う。
                    let use_cheap_cache = last_facts.len() >= 16;
                    if !use_cheap_cache
                        || !cheap_cache_contains(&cheap_cache, keys.table(), &last_facts, meter)?
                    {
                        if let Some(index) = close_branch_fast(
                            keys.table(),
                            &last_facts,
                            next_fact,
                            tree,
                            meter,
                            measures,
                        )? {
                            closed = Some(index);
                            continue;
                        }
                        if use_cheap_cache {
                            cheap_cache_store(
                                &mut cheap_cache,
                                width,
                                keys.table(),
                                &last_facts,
                                meter,
                            )?;
                        }
                    }
                } else {
                    match run_full_arith(
                        &keys,
                        &last_facts,
                        next_fact,
                        tree,
                        meter,
                        measures,
                        &mut arith_cache,
                    )? {
                        FullArith::Closed(index) => {
                            closed = Some(index);
                            continue;
                        }
                        FullArith::Model(values) => last_model = Some(values),
                    }
                    full_arith_at = Some(linear_count);
                }
                arithmetic_at = Some(linear_count);
            }
            if deferred {
                // 合同閉包の段: 契機を一度集め、`dataEq` の族の葉をまとめて足す。
                // 足した葉の結論は待ちへ積まれ、通常の遷移で事実になる。新しい
                // `dataEq` の事実で類が併合されれば、次の葉の段で閉包を作り直す。
                let triggers = collect_leaf_triggers(branch, arena, &keys, &pending, meter)?;
                let mut applied_any = false;
                for trigger in &triggers {
                    // まとめて足すのは鎖・欄の合同と構成値の射影だけにする。反射・
                    // 閉じた場合の葉は、算術で閉じないときに一つずつ足す
                    // （下の残りの契機の段）。欄の合同の結論が算術の事実になるため、
                    // 合同の段の後に算術を一度試せば閉じる形が多い。
                    if !matches!(
                        trigger,
                        atoms::Trigger::DataEqChain { .. }
                            | atoms::Trigger::DataEqFieldCongr { .. }
                            | atoms::Trigger::DataEqConstructed { .. }
                    ) {
                        continue;
                    }
                    if let Some(leaf) = apply_leaf_trigger(
                        branch,
                        arena,
                        &mut keys,
                        &pending,
                        meter,
                        &pending_index,
                        trigger,
                    )? {
                        measures.generated_constraints =
                            measures.generated_constraints.saturating_add(1);
                        pending_hashes.push(Some((
                            atoms::lemma_tag(&leaf.lemma),
                            pred_hash(&leaf.predicate, PHASE, meter)?,
                        )));
                        pending.push(Wrapper::Builtin(Box::new(leaf)));
                        meter.work(PHASE, Operation::Node)?;
                        if let Some(Some(entry)) = pending_hashes.last().copied() {
                            pending_index.insert(entry);
                        }
                        applied_any = true;
                    }
                }
                if applied_any {
                    continue;
                }
                if full_arith_at != Some(linear_count) {
                    let next_fact =
                        u32::try_from(branch.fact_len()).map_err(|_| ProofStop::Malformed)?;
                    match run_full_arith(
                        &keys,
                        &last_facts,
                        next_fact,
                        tree,
                        meter,
                        measures,
                        &mut arith_cache,
                    )? {
                        FullArith::Closed(index) => {
                            closed = Some(index);
                            continue;
                        }
                        FullArith::Model(values) => last_model = Some(values),
                    }
                    full_arith_at = Some(linear_count);
                }
                // 残りの契機（測度・反射など）は一つずつ足す。
                let mut applied_leaf = None;
                for trigger in &triggers {
                    if matches!(
                        trigger,
                        atoms::Trigger::DataEqChain { .. }
                            | atoms::Trigger::DataEqFieldCongr { .. }
                            | atoms::Trigger::DataEqConstructed { .. }
                    ) {
                        continue;
                    }
                    if let Some(leaf) = apply_leaf_trigger(
                        branch,
                        arena,
                        &mut keys,
                        &pending,
                        meter,
                        &pending_index,
                        trigger,
                    )? {
                        applied_leaf = Some(leaf);
                        break;
                    }
                }
                if let Some(leaf) = applied_leaf {
                    measures.generated_constraints =
                        measures.generated_constraints.saturating_add(1);
                    if deduplicate {
                        pending_hashes.push(Some((
                            atoms::lemma_tag(&leaf.lemma),
                            pred_hash(&leaf.predicate, PHASE, meter)?,
                        )));
                    } else {
                        pending_hashes.push(None);
                    }
                    pending.push(Wrapper::Builtin(Box::new(leaf)));
                    if deduplicate {
                        meter.work(PHASE, Operation::Node)?;
                        if let Some(Some(entry)) = pending_hashes.last().copied() {
                            pending_index.insert(entry);
                        }
                    }
                    continue;
                }
            } else {
                let triggers = collect_leaf_triggers(branch, arena, &keys, &pending, meter)?;
                let mut applied_leaf = None;
                for trigger in &triggers {
                    if let Some(leaf) = apply_leaf_trigger(
                        branch,
                        arena,
                        &mut keys,
                        &pending,
                        meter,
                        &pending_index,
                        trigger,
                    )? {
                        applied_leaf = Some(leaf);
                        break;
                    }
                }
                if let Some(leaf) = applied_leaf {
                    measures.generated_constraints =
                        measures.generated_constraints.saturating_add(1);
                    if deduplicate {
                        pending_hashes.push(Some((
                            atoms::lemma_tag(&leaf.lemma),
                            pred_hash(&leaf.predicate, PHASE, meter)?,
                        )));
                    } else {
                        pending_hashes.push(None);
                    }
                    pending.push(Wrapper::Builtin(Box::new(leaf)));
                    if deduplicate {
                        meter.work(PHASE, Operation::Node)?;
                        if let Some(Some(entry)) = pending_hashes.last().copied() {
                            pending_index.insert(entry);
                        }
                    }
                    continue;
                }
            }
            // 枝の全ての鍵に値があるときだけ、鍵の項と値の組の候補を作る。
            // 値の無い鍵は 0 で埋めず、空の候補と理由を返す。
            let candidate = candidate_from_model(
                keys.table(),
                &last_facts,
                last_model.as_deref().unwrap_or(&[]),
                UnrealizedReason::UnconstrainedAtom,
                meter,
            )?;
            return Ok(Outcome::Open(match candidate {
                Some(candidate) => candidate,
                None => open_candidate(),
            }));
        }

        let Some(head) = branch.todo_head() else {
            return Err(ProofStop::Malformed);
        };
        // 待ちの先頭を読み、規則を一つ適用する仕事を、適用する直前に数える。
        meter.work(PHASE, Operation::Node)?;
        let Some(node) = arena.get(head) else {
            return Err(ProofStop::Malformed);
        };
        match node {
            // 真は待ちから捨てる。
            NnfNode::Truth => {
                branch.pop_todo(meter)?;
                pending.push(Wrapper::Consume);
                pending_hashes.push(None);
            }
            // 偽を読むと枝はその場で閉じる（Lean の `.falsity :: _ => true`）。
            // 証明書の `consume` の子は読まれないので、木の規則を満たす節を置く。
            NnfNode::Falsity => {
                let placeholder = push_refutation(tree, RefutationNode::CloseLinear(0), meter)?;
                pending.push(Wrapper::Consume);
                pending_hashes.push(None);
                closed = Some(placeholder);
            }
            // 線形は事実の末尾へ移す。
            NnfNode::Linear(_) => {
                branch.pop_todo(meter)?;
                branch.push_fact(head, true, meter)?;
                measures.appended_facts = measures.appended_facts.saturating_add(1);
                measures.generated_constraints = measures.generated_constraints.saturating_add(1);
                pending.push(Wrapper::Consume);
                pending_hashes.push(None);
            }
            // 原子は事実の末尾へ移し、その時点で既にある反対の符号の原子と対に
            // なるかを調べる。`closeAtom` は待ちを読まないので、選言を展開する前に
            // 閉じてよい（設計書 01-12「Core calculus formalization with refinements」）。
            NnfNode::Literal { .. } => {
                branch.pop_todo(meter)?;
                branch.push_fact(head, false, meter)?;
                measures.appended_facts = measures.appended_facts.saturating_add(1);
                measures.generated_constraints = measures.generated_constraints.saturating_add(1);
                pending.push(Wrapper::Consume);
                pending_hashes.push(None);
                let last = branch
                    .fact_len()
                    .checked_sub(1)
                    .ok_or(ProofStop::Malformed)?;
                let position = u32::try_from(last).map_err(|_| ProofStop::Malformed)?;
                if let Some(index) = close_atom_at(
                    branch,
                    arena,
                    position,
                    tree,
                    meter,
                    &mut literal_hashes,
                    query_has_data_eq,
                )? {
                    closed = Some(index);
                }
            }
            // 連言は待ちの先頭で二つに分ける。
            NnfNode::And(left, right) => {
                branch.pop_todo(meter)?;
                branch.push_todo(*right, meter)?;
                branch.push_todo(*left, meter)?;
                pending.push(Wrapper::Consume);
                pending_hashes.push(None);
            }
            // 選言は二つの試行の後、どちらも閉じないときだけ `cases` で左右の枝に
            // 分ける。
            NnfNode::Or(left_todo, right_todo) => {
                // 第一の試行: 今の事実だけで閉じられるか。`CloseLinear` は待ちを
                // 読まないので、選言を展開せずに枝を閉じられる（設計書 01-12
                // 「Core calculus formalization with refinements」）。原子の矛盾は、原子を事実へ移した
                // ときに調べてあるので、ここでは定数の矛盾だけを読む。
                if !query_has_data_eq {
                    constant_checked = 0;
                }
                if let Some(index) =
                    close_constant_fact(branch, arena, tree, meter, &mut constant_checked)?
                {
                    closed = Some(index);
                    continue;
                }

                // 第二の試行: 選言を捨て、残りの待ちで閉じられるか。閉じない
                // ときは試行の変更を印へ戻してから `cases` で展開する。
                // `dataEq` のある照会ではこの試行を省く。残りの待ちの走査が
                // 選言の数に対して二乗に増え、束縛の関係の選言では閉じないためである。
                let mark = branch.enter();
                let arena_mark = arena.len();
                let trial_root = if query_has_data_eq {
                    None
                } else {
                    match discard_trial(
                        branch,
                        arena,
                        tree,
                        meter,
                        measures,
                        &mut literal_hashes,
                        query_has_data_eq,
                    )? {
                        TrialResult::Closed(root) => Some(root),
                        TrialResult::TryArithmetic { steps, next_fact } => {
                            let mut linear_disjunction = head <= premise_root;
                            for child in [left_todo, right_todo] {
                                if !linear_disjunction {
                                    break;
                                }
                                meter.work(PHASE, Operation::Node)?;
                                linear_disjunction =
                                    matches!(arena.get(*child), Some(NnfNode::Linear(_)));
                            }
                            if linear_disjunction {
                                // 場合分けが必要かもしれないので、差分・消去・割当の探索は
                                // 後回しにし、上下端の矛盾だけを先に調べる。
                                let facts = linear_facts(branch, arena, meter)?;
                                match close_interval(
                                    keys.table(),
                                    &facts,
                                    next_fact,
                                    tree,
                                    meter,
                                    measures,
                                ) {
                                    Ok(Some(root)) => {
                                        Some(wrap_trial_steps(tree, &steps, root, meter)?)
                                    }
                                    // 矛盾が見つからないか、端の演算を表現できない場合は
                                    // 試行を採らず、元の枝に戻って場合分けする。
                                    Ok(None) | Err(ProofStop::CoefficientRepresentation) => None,
                                    Err(stop) => return Err(stop),
                                }
                            } else {
                                None
                            }
                        }
                    }
                };
                if let Some(root) = trial_root {
                    closed = Some(root);
                    continue;
                }
                branch.leave(mark, meter)?;
                arithmetic_at = None;
                full_arith_at = None;
                constant_checked = 0;
                literal_hashes.truncate(branch.fact_len());

                // 第三: どちらも閉じないので、検査器と同じ `cases` で両枝へ分ける。
                let outer = pending.len();
                let base = boundary;
                branch.pop_todo(meter)?;
                branch.push_todo(*left_todo, meter)?;
                frames.push(Frame::CasesLeft {
                    base,
                    outer,
                    mark,
                    arena: arena_mark,
                    right_todo: *right_todo,
                });
                boundary = outer;
            }
        }
    }
}

/// 葉の問い合わせ一つを探索する。
///
/// 前提を `Pred.ofConjuncts (Φ.flatMap Pred.conjuncts)` に組み直し、結論の否定と
/// 連ねた述語を否定標準形へ正規化してから、検査器と同じ `consume`・`cases` の
/// 遷移で枝を進める。選言は、今の事実だけで閉じられるかと、捨てて残りを進めた
/// ときに閉じられるかを試してから、どちらも閉じないときだけ `cases` で展開する。
/// 全ての枝を定数の矛盾か原子の矛盾だけで閉じられたときは `SearchResult::Closed`、
/// 閉じられない枝があれば `SearchResult::Open`、計上が尽きたときは
/// `SearchResult::Stopped` を返す。
///
/// 探索は証明書を組み立てるだけで、受理を決めない。受理は探索の後に検査器が
/// 同じ計上器で証明書を検査して決める。`sorts` は判定の入口が問い合わせの条件と
/// して確かめるものであり、この関数は読まない。
pub fn search<S: ActionSink>(
    premises: &[Pred],
    goal: &Pred,
    sorts: &VarSorts,
    meter: &mut StepMeter<'_, S>,
    measures: &mut ProofMeasures,
) -> SearchResult {
    // 問い合わせの sort は判定の入口が確かめる。探索は入力の述語だけを読む。
    let _ = sorts;

    let mut arena = NnfArena::new();
    let mut branch = Branch::new();
    let base = branch.enter();
    let mut tree = CertificateTree::new();

    let outcome = run(
        premises,
        goal,
        &mut branch,
        &mut arena,
        &mut tree,
        meter,
        measures,
    );

    match outcome {
        // 失敗の理由を残すため、後始末の停止は捨てる（受理へは進まない）。
        Err(stop) => {
            let _branch_cleanup = cleanup(&mut branch, &mut arena, base, meter);
            SearchResult::Stopped(stop)
        }
        Ok(kind) => match cleanup(&mut branch, &mut arena, base, meter) {
            Ok(()) => match kind {
                Outcome::Closed => SearchResult::Closed(tree),
                Outcome::Open(candidate) => {
                    // 開いた枝で終わった探索の中間の木は結果に残らない。節ごとの
                    // 予約をここで破棄してから返す。残すと、続く実現の段の予算を
                    // 使わない予約が占める（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
                    let intermediate = std::mem::take(&mut tree);
                    match intermediate.discard_reservations(meter) {
                        Ok(()) => SearchResult::Open(candidate),
                        Err(stop) => SearchResult::Stopped(stop),
                    }
                }
            },
            Err(stop) => SearchResult::Stopped(stop),
        },
    }
}

#[cfg(test)]
mod tests {
    // 探索の骨格が検査器と同じ遷移で枝を閉じ、開いた枝を閉じたとしないことを
    // 確かめる。テストの失敗は panic で表す（AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::atoms::{SearchKeys, Wrapper, apply_leaf};
    use super::*;
    use crate::proof::certificate::{
        BuiltinLemma, CertIx, CertificateNode, CertificateTree, LinearStep, RefutationNode,
    };
    use crate::proof::kernel::check_certificate;
    use crate::proof::outcome::ProofMeasures;
    use crate::proof::query::DEFAULT_PROOF_STEPS;
    use crate::proof::steps::{Action, ActionLog, NoRecord, Operation, StepUsage, with_meter};
    use crate::types::refine::{Comparison, FloatClass, FloatWidth, Measure, Sort, Term, TermVar};
    use crate::types::scope;

    /// 束縛の番号の変数。
    fn var(index: u32) -> Term {
        Term::Var(TermVar::Bound(index))
    }

    /// 整数の項。
    fn int(value: i128) -> Term {
        Term::Integer(value)
    }

    /// 比較 `le`。
    fn le(left: Term, right: Term) -> Pred {
        Pred::Le(left, right)
    }

    /// 連言。
    fn and(left: Pred, right: Pred) -> Pred {
        Pred::And(Box::new(left), Box::new(right))
    }

    /// 選言。
    fn or(left: Pred, right: Pred) -> Pred {
        Pred::Or(Box::new(left), Box::new(right))
    }

    /// 否定。
    fn not(pred: Pred) -> Pred {
        Pred::Not(Box::new(pred))
    }

    /// 比較の原子。
    fn compare(sort: Sort, op: Comparison, left: Term, right: Term) -> Pred {
        Pred::Compare {
            sort,
            op,
            left,
            right,
        }
    }

    /// 文字列の文字の範囲の原子。
    fn characters_in(text: Term, lo: char, hi: char) -> Pred {
        Pred::CharactersIn { text, lo, hi }
    }

    /// Float の分類の原子。
    fn float_class(width: FloatWidth, class: FloatClass, value: Term) -> Pred {
        Pred::FloatClass {
            width,
            class,
            value,
        }
    }

    /// path の sort の変数の所属の原子。
    fn member(index: u32) -> Pred {
        Pred::Member {
            kind: scope::Kind::Path,
            value: var(index),
            range: scope::Range::Top,
        }
    }

    /// 無関係な `≠` の連言 `x0 ≠ 0 ∧ … ∧ x_{count−1} ≠ count−1`。
    fn disequality_conjunction(count: u32) -> Pred {
        let mut conjunction = not(Pred::Eq(var(0), int(0)));
        for index in 1..count {
            conjunction = and(
                conjunction,
                not(Pred::Eq(var(index), int(i128::from(index)))),
            );
        }
        conjunction
    }

    /// 前提と結論を探索し、結果・会計・量を返す。上限は `u64::MAX` にする。
    fn run_search(premises: &[Pred], goal: &Pred) -> (SearchResult, StepUsage, ProofMeasures) {
        let ((result, measures), usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut measures = ProofMeasures::default();
            let result = search(premises, goal, &VarSorts::new(), meter, &mut measures);
            (result, measures)
        });
        (result, usage, measures)
    }

    /// 閉じた証明書を取り出す。閉じなかったときは失敗させる。
    fn closed_tree(result: SearchResult) -> CertificateTree {
        match result {
            SearchResult::Closed(tree) => tree,
            other @ (SearchResult::Open(_) | SearchResult::Stopped(_)) => {
                panic!("探索が閉じなかった: {other:?}")
            }
        }
    }

    /// 探索が作った証明書を検査器に通し、受理されることを確かめる。
    ///
    /// 探索は受理を決めないので、閉じた証明書は必ずこの入口で検査する。検査器は
    /// 探索の後にもう一度鍵と否定標準形を作り直し、証明書の節だけを根拠にする。
    fn assert_checked(premises: &[Pred], goal: &Pred, tree: &CertificateTree) {
        let (result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            check_certificate(premises, goal, tree, meter)
        });
        assert!(result.is_ok(), "検査器が受理しなかった: {result:?}");
        assert_eq!(usage.reserved, 0, "検査の終わりの予約数");
    }

    /// 証明書の根から反証の節を辿り、`(Cases, CloseLinear, DiscardTodo)` の数を返す。
    ///
    /// 根の証明書の節は `Refute` だけであり、反証の木は平らな配列にある。節の
    /// 番号は明示の積み重ねで辿る（証明書の検査と同じ形）。
    fn refutation_counts(tree: &CertificateTree) -> (u32, u32, u32) {
        let certificate = tree.certificate(CertIx(0)).expect("証明書の根の節が無い");
        let CertificateNode::Refute(root) = certificate else {
            panic!("証明書の根の節が refute でない");
        };
        let mut pending = vec![*root];
        let mut cases: u32 = 0;
        let mut closes: u32 = 0;
        let mut discards: u32 = 0;
        while let Some(index) = pending.pop() {
            match tree.refutation(index).expect("反証の節が無い") {
                RefutationNode::Consume(next) => pending.push(*next),
                RefutationNode::DiscardTodo(next) => {
                    discards = discards.saturating_add(1);
                    pending.push(*next);
                }
                RefutationNode::Cases(left, right) => {
                    cases = cases.saturating_add(1);
                    pending.push(*left);
                    pending.push(*right);
                }
                RefutationNode::CloseLinear(_) | RefutationNode::CloseAtom { .. } => {
                    closes = closes.saturating_add(1);
                }
                RefutationNode::Derive(_, next) => pending.push(*next),
                RefutationNode::Builtin(_, next) => pending.push(*next),
                other @ (RefutationNode::Split { .. } | RefutationNode::DiscardFact(..)) => {
                    panic!("探索の木に想定外の節がある: {other:?}")
                }
            }
        }
        (cases, closes, discards)
    }

    /// 証明書の根から反証の節を辿り、`Combine` の導出を集める。
    ///
    /// 根の証明書の節は `Refute` だけであり、反証の木は平らな配列にある。節の
    /// 番号は明示の積み重ねで辿る（探索の検査と同じ形）。
    fn derive_steps(tree: &CertificateTree) -> Vec<(Vec<(u32, i128)>, Linear)> {
        let certificate = tree.certificate(CertIx(0)).expect("証明書の根の節が無い");
        let CertificateNode::Refute(root) = certificate else {
            panic!("証明書の根が refute でない");
        };
        let mut pending = vec![*root];
        let mut found = Vec::new();
        while let Some(index) = pending.pop() {
            match tree.refutation(index).expect("反証の節が無い") {
                RefutationNode::Derive(step, next) => {
                    if let LinearStep::Combine { terms, expected } = step {
                        found.push((terms.clone(), expected.clone()));
                    }
                    pending.push(*next);
                }
                RefutationNode::Consume(next)
                | RefutationNode::DiscardTodo(next)
                | RefutationNode::DiscardFact(_, next)
                | RefutationNode::Builtin(_, next) => pending.push(*next),
                RefutationNode::Cases(left, right) | RefutationNode::Split { left, right, .. } => {
                    pending.push(*left);
                    pending.push(*right);
                }
                RefutationNode::CloseLinear(_) | RefutationNode::CloseAtom { .. } => {}
            }
        }
        found
    }

    /// 定数の矛盾 `0 ≤ −1` の枝を、定数の閉鎖だけで閉じる。
    ///
    /// 前提を `0 ≤ −1`、結論を `false` にすると、正規化の後の待ちは
    /// `and (0 ≤ −1) true` になる。探索は連言を分け、線形式を事実へ移し、真を
    /// 捨てた葉で事実の係数が全て零で上端が負であることを見て `CloseLinear` を
    /// 置く。証明書の根は三つの `Consume` と一つの `CloseLinear` になる。
    #[test]
    fn constant_contradiction_is_closed() {
        let premises = vec![le(int(0), int(-1))];
        let goal = Pred::False;
        let (result, usage, measures) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert!(usage.used > 0, "使用数");
        assert_eq!(
            measures.certificate_nodes,
            tree.node_count(),
            "最終の証明書の節の数"
        );
        assert_eq!(
            refutation_counts(&tree),
            (0, 1, 0),
            "Cases・CloseLinear・DiscardTodo の数"
        );
        assert_eq!(tree.root(), Some(CertIx(0)), "証明書の根");
    }

    /// 偽の待ちを読む枝は、子の節を読まずに閉じる。
    ///
    /// 前提を `false`、結論を `false` にすると、正規化の後の待ちは
    /// `and false true` になる。検査器の `consume` は偽を読むとその場で枝を
    /// 閉じ、子の節を読まない。探索も同じ遷移で閉じ、証明書の根は二つの
    /// `Consume` と一つの節になる。偽を真として捨てる実装は、事実が無いので
    /// この枝を閉じられず、`Open` になる。
    #[test]
    fn false_todo_closes_the_branch() {
        let premises = vec![Pred::False];
        let goal = Pred::False;
        let (result, usage, _) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert_eq!(refutation_counts(&tree), (0, 1, 0), "Cases と閉鎖の数");
    }

    /// 選言の両方の枝を展開し、両方を定数の閉鎖で閉じる。
    ///
    /// 前提を `(0 ≤ −1) ∨ (0 ≤ −2)`、結論を `false` にすると、探索は選言を
    /// `Cases` で左右に分ける。左右の枝はそれぞれ自分の定数の矛盾で閉じるので、
    /// `Cases` の節は一つ、`CloseLinear` の節は二つになる。左の枝だけを調べて
    /// 止まる実装は、この数にならない。
    #[test]
    fn disjunction_opens_both_branches() {
        let premises = vec![or(le(int(0), int(-1)), le(int(0), int(-2)))];
        let goal = Pred::False;
        let (result, usage, _) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert_eq!(
            refutation_counts(&tree),
            (1, 2, 0),
            "Cases は一つ、CloseLinear は左右の枝で二つ"
        );
    }

    /// 無関係な十個の `≠` と矛盾の連言は、選言を展開せずに閉じる。
    ///
    /// 前提は `x0 ≠ 0 ∧ … ∧ x9 ≠ 9` と定数の矛盾 `0 ≤ −1` の連言。各 `≠` は否定
    /// 標準形で `x_i < i ∨ i < x_i` になる。矛盾が末尾にある行は、最初の選言を
    /// 読んだ時点の事実だけでは閉じないので、選言を捨てて残りを進める試行が後ろの
    /// 矛盾を事実に移して閉じる。矛盾が先頭にある行は、選言を読む前の第一の試行が
    /// 定数の矛盾を見つけて閉じる。二つの線形式を合わせないと分からない矛盾も、
    /// 前後どちらにあっても選言を展開せずに閉じる。
    #[test]
    fn unrelated_disequalities_are_not_expanded() {
        let disequalities = disequality_conjunction(10);
        let linear = and(le(var(10), int(10)), le(int(12), var(10)));
        for (name, premise) in [
            (
                "定数の矛盾が後",
                and(disequalities.clone(), le(int(0), int(-1))),
            ),
            (
                "定数の矛盾が前",
                and(le(int(0), int(-1)), disequalities.clone()),
            ),
            (
                "線形算術の矛盾が後",
                and(disequalities.clone(), linear.clone()),
            ),
            ("線形算術の矛盾が前", and(linear, disequalities)),
        ] {
            let premises = vec![premise];
            let goal = Pred::False;
            let (result, usage, _) = run_search(&premises, &goal);
            let tree = closed_tree(result);
            assert_checked(&premises, &goal, &tree);
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
            assert_eq!(
                refutation_counts(&tree).0,
                0,
                "{name}: 選言を展開した Cases の数"
            );
        }
    }

    /// `x ≠ 0` の左右を使わないと `x ≤ 0 ∧ 0 ≤ x` を否定できない。
    #[test]
    fn necessary_disequality_is_expanded() {
        let premises = [not(Pred::Eq(var(0), int(0)))];
        let goal = not(and(le(var(0), int(0)), le(int(0), var(0))));

        let (with_disequality, _, _) = run_search(&premises, &goal);
        let (without_disequality, _, _) = run_search(&[], &goal);

        let tree = closed_tree(with_disequality);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(refutation_counts(&tree).0, 1, "必要な選言の両枝を調べる");
        assert!(matches!(without_disequality, SearchResult::Open(_)));
    }

    /// 無関係な十個の `≠` と原子の矛盾の連言は、選言を展開せずに閉じる。
    ///
    /// 矛盾を選言の前に置いても後に置いても、最初の選言を読む前の試行が
    /// `closeAtom` で枝を閉じる。矛盾が後ろにある行は、選言を捨てて残りを進める
    /// 試行が、足した原子の位置で `close_atom_at` を読む。`Cases` の節が一つでも
    /// あれば、原子の矛盾を選言の展開の後に見つけている。
    #[test]
    fn unrelated_disequalities_with_atom_contradiction_are_not_expanded() {
        let contradiction = and(member(7), not(member(7)));
        let disequalities = disequality_conjunction(10);
        for (name, premise) in [
            (
                "矛盾が選言の前",
                and(contradiction.clone(), disequalities.clone()),
            ),
            ("矛盾が選言の後", and(disequalities, contradiction)),
        ] {
            let premises = vec![premise];
            let goal = Pred::False;
            let (result, usage, _) = run_search(&premises, &goal);
            let tree = closed_tree(result);
            assert_checked(&premises, &goal, &tree);
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
            assert_eq!(
                refutation_counts(&tree).0,
                0,
                "{name}: 選言を展開した Cases の数"
            );
        }
    }

    /// 捨てる試行が閉じない選言は、枝を戻して `cases` で展開する。
    ///
    /// 前提は `(0 ≤ −1 ∨ 0 ≤ −2) ∧ 0 ≤ 0 ∧ 0 ≤ 0`。選言を捨てて残りの二つの
    /// 事実を進めても定数の矛盾は無いので、試行は閉じない。探索は捨てた選言を
    /// 戻し、左右の枝を `cases` で別々に閉じる。試行が足した二つの事実も累計に
    /// 残る（`ProofMeasures::appended_facts` は取り消したものを含む）。
    #[test]
    fn needed_disjunction_is_still_expanded() {
        let premises = vec![
            or(le(int(0), int(-1)), le(int(0), int(-2))),
            le(int(0), int(0)),
            le(int(0), int(0)),
        ];
        let goal = Pred::False;
        let (result, usage, measures) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert_eq!(
            refutation_counts(&tree),
            (1, 2, 0),
            "捨てる試行の後も、選言を両枝に展開して閉じる"
        );
        assert!(
            measures.appended_facts >= 8,
            "試行の取り消した事実も累計に残る: {}",
            measures.appended_facts
        );
    }

    /// 閉じなかった試行の仕事も、計上器に数えたまま残す。
    ///
    /// 前提は `false ∨ false` と 64 個の `0 ≤ 0`。試行は選言を捨て、64 個の事実を
    /// 一つずつ読んで係数と上端を比べるが、定数の矛盾が無いので閉じない。戻した後、
    /// `cases` の両枝は先頭の偽で閉じるので、残りの事実を読まない。したがって、
    /// 探索全体で `CompareWord` を数えるのは試行の 64 回だけである。試行の仕事を
    /// 数えずに捨てる実装は、この数を 0 にする。
    #[test]
    fn failed_trial_is_counted() {
        let rest_count: u32 = 64;
        let mut premises = vec![or(Pred::False, Pred::False)];
        for _ in 0..rest_count {
            premises.push(le(int(0), int(0)));
        }
        let goal = Pred::False;
        let (result, usage, log) = with_meter(u64::MAX, ActionLog::default(), |meter| {
            let mut measures = ProofMeasures::default();
            search(&premises, &goal, &VarSorts::new(), meter, &mut measures)
        });
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert_eq!(
            refutation_counts(&tree),
            (1, 2, 0),
            "試行が閉じないので cases で両枝を閉じる"
        );
        let comparisons = log
            .actions
            .iter()
            .filter(|action| {
                matches!(
                    action,
                    Action::Work {
                        op: Operation::CompareWord,
                        ..
                    }
                )
            })
            .count();
        assert_eq!(
            comparisons,
            usize::try_from(rest_count).expect("事実の数が usize に収まらない"),
            "閉じなかった試行が読んだ事実の数"
        );
        assert_eq!(
            usage.used,
            u64::try_from(log.actions.len()).expect("操作の数が u64 に収まらない"),
            "記録した操作と使用数の一致"
        );
    }

    /// 選言を捨てた後の待ちの先頭が偽なら、その場で枝を閉じる。
    ///
    /// 前提は `(0 ≤ −1 ∨ 0 ≤ −2) ∧ false`。選言を捨てた試行は偽の待ちを読み、
    /// 残りの選言を展開せずに閉じる。偽を普通の `consume` として捨てて先へ進む
    /// 実装は、残りの待ちが空になって `Open` を返し、外側の選言を `cases` で
    /// 展開する（`Cases` が一つ増える）。
    #[test]
    fn discarded_disjunction_then_falsity_closes() {
        let premises = vec![or(le(int(0), int(-1)), le(int(0), int(-2))), Pred::False];
        let goal = Pred::False;
        let (result, usage, _) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert_eq!(
            refutation_counts(&tree),
            (0, 1, 1),
            "偽の待ちで閉じ、選言を展開せずに捨てる"
        );
    }

    /// 選言を捨てる試行は、既にある事実の次の位置に足した事実で閉じる。
    ///
    /// 前提は `x ≤ 0 ∧ (0 ≤ −1 ∨ 0 ≤ −2) ∧ 0 ≤ −1`。選言の前に `x ≤ 0` を事実へ
    /// 移してあるので、定数の矛盾は事実の 1 番目である。試行が足した位置を 0 と
    /// 数える実装は、矛盾でない `x ≤ 0` を閉じる節を作り、検査器に断られる。
    #[test]
    fn discarded_disjunction_closes_at_the_appended_fact() {
        let premises = vec![and(
            le(var(0), int(0)),
            and(
                or(le(int(0), int(-1)), le(int(0), int(-2))),
                le(int(0), int(-1)),
            ),
        )];
        let goal = Pred::False;
        let (result, usage, _) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert_eq!(
            refutation_counts(&tree),
            (0, 1, 1),
            "選言を展開せず、足した事実の位置で閉じる"
        );
    }

    /// 選言の右の枝は、左の枝が足した事実を見ない。
    ///
    /// 前提を `(0 ≤ −1) ∨ (0 ≤ 0)`、結論を `false` にすると、左の枝は
    /// `0 ≤ −1` で閉じるが、右の枝の `0 ≤ 0` は定数の矛盾ではない。右の枝を
    /// 調べる前に左の枝の変更を印へ戻さない実装は、左の事実を見て右の枝も
    /// 閉じ、`Closed` を返す。この行は `Open` を期待する。
    #[test]
    fn disjunction_right_branch_does_not_see_the_left_facts() {
        let premises = vec![or(le(int(0), int(-1)), le(int(0), int(0)))];
        let (result, usage, _) = run_search(&premises, &Pred::False);
        assert!(
            matches!(result, SearchResult::Open(_)),
            "右の枝は左の枝の事実を見ず、開いた枝として止める: {result:?}"
        );
        assert_eq!(usage.reserved, 0, "終わりの予約数");
    }

    /// 一変数の上下端の衝突 `x ≤ 0 ∧ 1 ≤ x` を、区間の速い経路で閉じる。
    ///
    /// 期待のコメント: 二つの事実の係数は +1 と −1 で、どちらも一つの鍵だけを持つ。
    /// 区間の経路は上端 0 と下端 1 の衝突を見つけ、二つの事実を乗数 1 で結合した
    /// 全ての係数 0・上端 −1 の式を `Derive` で足して `CloseLinear` で閉じる。
    /// 探索が作った証明書を検査器が受理することを確かめる。
    #[test]
    fn arithmetic_contradiction_is_closed() {
        let premises = vec![and(le(var(0), int(0)), le(int(1), var(0)))];
        let goal = Pred::False;
        let (result, usage, _) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert_eq!(
            refutation_counts(&tree),
            (0, 1, 0),
            "Cases・CloseLinear・DiscardTodo の数"
        );
    }

    /// 場合分けの枝の中でも、区間の経路と差分の経路が閉じる。
    ///
    /// 一行目は `(x ≤ 0 ∧ 1 ≤ x) ∨ (y − z ≤ 0 ∧ z − y ≤ −1)` で、左の枝を区間の
    /// 経路が、右の枝を差分の経路が閉じる。二行目は
    /// `¬(a <char b) ∧ code(a) < code(b)` で、`compareComplement` の葉の後の `characterCompare` の選言の左の枝を
    /// 差分の経路が閉じる。三行目は Character の等号の推移
    /// `x == y ∧ y == z ⊢ x == z` である。
    ///
    /// 三行目は既定の上限 100,000 を超える 189,444 を要する（処置の前は 267,858）。
    /// この表は上限 `u64::MAX` で閉じることを確かめ、三行目だけは使用数が
    /// 210,000 未満であることも確かめる。以前の 267,858 のような増え方を
    /// 捕まえるためである。どれも検査器が受理する。
    ///
    /// 比べる入口は Lean の `Certificate.check`（`proof::kernel::check_certificate`）。
    #[test]
    fn arithmetic_inside_cases_is_closed() {
        let interval = and(le(var(0), int(0)), le(int(1), var(0)));
        let difference = and(
            le(
                Term::Add(Box::new(var(1)), Box::new(Term::Neg(Box::new(var(2))))),
                int(0),
            ),
            le(
                Term::Add(Box::new(var(2)), Box::new(Term::Neg(Box::new(var(1))))),
                int(-1),
            ),
        );
        let close_left = compare(Sort::Character, Comparison::Lt, var(0), var(1));
        let code = Term::Measure(Measure::CharacterCode, Box::new(var(0)));
        let code_other = Term::Measure(Measure::CharacterCode, Box::new(var(1)));
        let rows = [
            (
                "場合分けの両方の枝",
                vec![or(interval, difference)],
                Pred::False,
                2usize,
                None,
            ),
            (
                "Character の否定と符号位置",
                vec![and(not(close_left), Pred::Lt(code, code_other))],
                Pred::False,
                1usize,
                None,
            ),
            (
                "Character の等号の推移",
                vec![and(
                    compare(Sort::Character, Comparison::Eq, var(0), var(1)),
                    compare(Sort::Character, Comparison::Eq, var(1), var(2)),
                )],
                compare(Sort::Character, Comparison::Eq, var(0), var(2)),
                1usize,
                Some(210_000u64),
            ),
        ];
        for (name, premises, goal, minimum_derives, usage_bound) in rows {
            let (result, usage, _) = run_search(&premises, &goal);
            let tree = closed_tree(result);
            assert_checked(&premises, &goal, &tree);
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
            assert!(
                derive_steps(&tree).len() >= minimum_derives,
                "{name}: 算術の導出の数 {} が {} より少ない",
                derive_steps(&tree).len(),
                minimum_derives
            );
            if let Some(bound) = usage_bound {
                assert!(
                    usage.used < bound,
                    "{name}: 使用数 {} が {bound} 以上",
                    usage.used
                );
            }
        }
    }

    /// 左の枝が補題の葉の後に閉じたとき、右の枝の算術をやり直す。
    ///
    /// 左の枝は `len(s) ≤ −1 ∧ len(t) ≤ 0` で、最初の算術は整数の解を返す（算術を
    /// 試した印を立てる）。次に `measureNonnegative` の葉が `0 ≤ len(s)` を足し、三つの
    /// 事実で区間の矛盾として閉じる。右の枝は `x ≤ 0 ∧ 1 ≤ x` で、線形式の事実の数が
    /// 左の枝で最後に算術を試した数（2）と同じである。左の枝を出るときに印を
    /// `None` へ戻さない実装は、右の枝の算術を飛ばして、左の枝の割当のまま開いた枝を
    /// 返す。この行はその変異で落ちる。
    #[test]
    fn cases_left_restores_arithmetic_marker() {
        let first_length = Term::Measure(Measure::ListLength, Box::new(var(0)));
        let second_length = Term::Measure(Measure::ListLength, Box::new(var(1)));
        let left = and(le(first_length, int(-1)), le(second_length, int(0)));
        let right = and(le(var(2), int(0)), le(int(1), var(2)));
        let premises = vec![or(left, right)];
        let goal = Pred::False;
        let (result, usage, _) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert_eq!(
            refutation_counts(&tree),
            (1, 2, 0),
            "Cases は一つ、閉鎖は左右で二つ"
        );
    }

    /// 後に調べる枝が葉の鍵を増やしても、区間の速い経路で閉じた証明書を組み立てる。
    ///
    /// 前提は `(x ≤ 0 ∧ 1 ≤ x) ∨ len(s) ≤ −1`。左の枝は区間の経路だけで閉じられ、
    /// 右の枝は `measureNonnegative` の葉を足して鍵を増やす。左の枝を閉じた時点の導出の期待する式は
    /// 短い幅で記録し、全ての枝が閉じた後に最終の鍵の表で組み立て直す。検査器は
    /// 証明書全体の葉の鍵で幅を決めるので、組み立てをしないと拒否される。
    #[test]
    fn interval_close_does_not_ignore_later_leaf_keys() {
        let left = and(le(var(0), int(0)), le(int(1), var(0)));
        let length = Term::Measure(Measure::ListLength, Box::new(var(1)));
        let right = le(length, int(-1));
        let premises = vec![or(left, right)];
        let goal = Pred::False;
        let (result, usage, _) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
    }

    /// 長いテストの前提の数。gc-stress では小さくする
    /// （07-03「Long-running targets and policy self-tests」）。
    fn long_premise_count() -> u32 {
        if cfg!(feature = "gc-stress") {
            10_000
        } else {
            1_000_000
        }
    }

    /// 1,000,000 個（gc-stress では 10,000 個）の前提を、Rust のスタックを
    /// 積まずに探索する。
    ///
    /// 最後の前提だけを `0 ≤ −1` にし、残りを `0 ≤ 0` にする。定数の矛盾は事実の
    /// 末尾に現れるので、葉は全ての事実を先頭から読んでから閉じる。上限は
    /// `u64::MAX` にし、使用数が入力の節の数以上であることを確かめる（入口で
    /// 止まった実行を成功としない）。
    #[test]
    #[ignore = "long: 1,000,000 個の前提を再帰なしで探索する"]
    fn long_premise_list_is_searched_without_recursion() {
        let count = long_premise_count();
        let capacity = usize::try_from(count).expect("前提の数が usize に収まらない");
        let mut premises = Vec::with_capacity(capacity);
        for index in 0..count {
            if index.saturating_add(1) == count {
                premises.push(le(int(0), int(-1)));
            } else {
                premises.push(le(int(0), int(0)));
            }
        }
        let goal = Pred::False;
        let (result, usage, measures) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        let count = u64::from(count);
        assert!(
            measures.input_nodes >= count,
            "入力の節の数 {} が前提の数 {} より少ない",
            measures.input_nodes,
            count
        );
        assert!(
            usage.used >= measures.input_nodes,
            "使用数 {} が入力の節の数 {} より少ない",
            usage.used,
            measures.input_nodes
        );
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert!(
            measures.appended_facts >= count,
            "事実へ足した数 {} が前提の数 {} より少ない",
            measures.appended_facts,
            count
        );
        assert!(
            tree.node_count() >= count.saturating_mul(2),
            "証明書の節の数 {} が前提の数の二倍 {} より少ない",
            tree.node_count(),
            count.saturating_mul(2)
        );
        // 閉じた葉は最後の一つだけである。途中で閉じていれば、この数は増える。
        assert_eq!(refutation_counts(&tree).1, 1, "CloseLinear の数");
    }

    /// 前提を否定標準形へ直し、待ちを空になるまで事実の末尾へ移す。
    ///
    /// 選言を含む前提は扱わない（枝の途中の事実を観察するための補助である）。
    /// 原子と線形式の事実だけを持つ枝を作り、枝の状態と鍵の表を返す。
    fn drive_to_leaf<'id, S: ActionSink>(
        premises: &[Pred],
        goal: &Pred,
        branch: &mut Branch<'id>,
        arena: &mut NnfArena,
        meter: &mut StepMeter<'id, S>,
    ) -> SearchKeys {
        let mut flat = Vec::new();
        for premise in premises {
            for leaf in conjuncts(premise, PHASE, meter).expect("連言の分解") {
                flat.push(leaf);
            }
        }
        let premise = of_conjuncts(flat, PHASE, meter).expect("連言の組み直し");
        let mut key_terms = Vec::new();
        pred_linear_keys(&premise, &mut key_terms, PHASE, meter).expect("前提の鍵");
        pred_linear_keys(goal, &mut key_terms, PHASE, meter).expect("結論の鍵");
        let keys = SearchKeys::from_terms(key_terms, meter).expect("鍵の表");
        let goal_copy = clone_pred(goal, PHASE, meter).expect("結論の複製");
        let formula = Pred::And(Box::new(premise), Box::new(Pred::Not(Box::new(goal_copy))));
        let start = normalize(keys.table(), &formula, false, arena, PHASE, meter)
            .expect("正規化の計上")
            .expect("正規化");
        branch.push_todo(start, meter).expect("待ちの初期化");
        while let Some(head) = branch.todo_head() {
            meter.work(PHASE, Operation::Node).expect("節の読み出し");
            match arena.get(head).expect("節") {
                NnfNode::Truth => {
                    branch.pop_todo(meter).expect("真の取り出し");
                }
                NnfNode::Falsity => panic!("前提が偽で閉じた"),
                NnfNode::Linear(_) | NnfNode::Literal { .. } => {
                    let linear = matches!(arena.get(head).expect("節"), NnfNode::Linear(_));
                    branch.pop_todo(meter).expect("事実の取り出し");
                    branch.push_fact(head, linear, meter).expect("事実の追加");
                }
                NnfNode::And(left, right) => {
                    branch.pop_todo(meter).expect("連言の取り出し");
                    branch.push_todo(*right, meter).expect("連言の右");
                    branch.push_todo(*left, meter).expect("連言の左");
                }
                NnfNode::Or(..) => panic!("選言を含む前提はこの補助で扱わない"),
            }
        }
        keys
    }

    /// 鍵の表の位置から、構造が等しい鍵の最初の位置を返す。
    fn key_position(keys: &SearchKeys, term: &Term) -> u32 {
        let mut position = 0u32;
        while position < keys.table().len() {
            if let Some(key) = keys.table().get(position)
                && key == term
            {
                return position;
            }
            position = position.saturating_add(1);
        }
        panic!("鍵が表に無い");
    }

    /// 反証の木の `Builtin` の節のうち、指定の補題を使うものの数を返す。
    fn builtin_count(tree: &CertificateTree, expected: &BuiltinLemma) -> u32 {
        let certificate = tree.certificate(CertIx(0)).expect("証明書の根の節が無い");
        let CertificateNode::Refute(root) = certificate else {
            panic!("証明書の根の節が refute でない");
        };
        let mut pending = vec![*root];
        let mut count: u32 = 0;
        while let Some(index) = pending.pop() {
            match tree.refutation(index).expect("反証の節が無い") {
                RefutationNode::Builtin(leaf, next) => {
                    if &leaf.lemma == expected {
                        count = count.saturating_add(1);
                    }
                    pending.push(*next);
                }
                RefutationNode::Consume(next)
                | RefutationNode::DiscardTodo(next)
                | RefutationNode::DiscardFact(_, next)
                | RefutationNode::Derive(_, next) => pending.push(*next),
                RefutationNode::Cases(left, right) => {
                    pending.push(*left);
                    pending.push(*right);
                }
                RefutationNode::Split { left, right, .. } => {
                    pending.push(*left);
                    pending.push(*right);
                }
                RefutationNode::CloseLinear(_) | RefutationNode::CloseAtom { .. } => {}
            }
        }
        count
    }

    /// path の sort の変数の `Member` の正負は、原子の矛盾として閉じる。
    ///
    /// 期待するのは対象の所属を表す原子である。`member(pa, A)` と
    /// `¬member(pa, A)` を事実へ移した位置で、`CloseAtom` が正負の位置を読む。
    /// 正・負の順と負・正の順の両方を通し、`CloseAtom` の二つの腕を確かめる。
    #[test]
    fn atom_contradiction_closes() {
        let member = Pred::Member {
            kind: scope::Kind::Path,
            value: var(0),
            range: scope::Range::Top,
        };
        for (name, premise) in [
            ("正・負", and(member.clone(), not(member.clone()))),
            ("負・正", and(not(member.clone()), member.clone())),
        ] {
            let premises = vec![premise];
            let goal = Pred::False;
            let (result, usage, _) = run_search(&premises, &goal);
            let tree = closed_tree(result);
            assert_checked(&premises, &goal, &tree);
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
            assert_eq!(
                refutation_counts(&tree),
                (0, 1, 0),
                "{name}: Cases・閉鎖・捨てる節"
            );
        }
    }

    /// `len(s) ≤ −1` の事実から `measureNonnegative` の葉を足し、`0 ≤ len(s)` を枝へ入れる。
    ///
    /// 期待のコメント: 閉鎖は一変数の上下端の衝突である。この行では葉が足され、
    /// 枝に `0 ≤ len(s)` の線形式が入るところまでを確かめる。閉鎖は同じ前提を使う
    /// `length_contradiction_is_closed` で確かめる。
    #[test]
    fn length_fact_is_added() {
        let length = Term::Measure(Measure::ListLength, Box::new(var(0)));
        let premise = le(length.clone(), int(-1));
        let goal = Pred::False;
        with_meter(u64::MAX, NoRecord, |meter| {
            let mut arena = NnfArena::new();
            let mut branch = Branch::new();
            let base = branch.enter();
            let mut keys = drive_to_leaf(&[premise], &goal, &mut branch, &mut arena, meter);
            let leaf = apply_leaf(&mut branch, &mut arena, &mut keys, &[], meter)
                .expect("葉の計上")
                .expect("measureNonnegative の葉が足されない");
            assert!(
                matches!(leaf.lemma, BuiltinLemma::MeasureNonnegative),
                "補題"
            );
            assert_eq!(leaf.arguments.len(), 1, "引数の数");
            assert_eq!(leaf.arguments[0], var(0), "引数");
            let key = key_position(&keys, &length);
            let index = usize::try_from(key).expect("鍵の位置");
            let head = branch.todo_head().expect("非負性の正規化が待ちに無い");
            let NnfNode::Linear(linear) = arena.get(head).expect("節") else {
                panic!("measureNonnegative の正規化が線形式でない");
            };
            assert_eq!(linear.coefficients[index], -1, "0 ≤ len(s) の係数");
            assert_eq!(linear.bound, 0, "0 ≤ len(s) の上端");
            branch.pop_todo(meter).expect("非負性の取り出し");
            branch.push_fact(head, true, meter).expect("非負性の事実");
            let mut original = false;
            let mut nonnegative = false;
            let count = u32::try_from(branch.fact_len()).expect("事実の数");
            let mut position = 0u32;
            while position < count {
                let fact = branch.fact(position).expect("事実");
                if let Some(NnfNode::Linear(linear)) = arena.get(fact) {
                    if linear.coefficients[index] == 1 && linear.bound == -1 {
                        original = true;
                    }
                    if linear.coefficients[index] == -1 && linear.bound == 0 {
                        nonnegative = true;
                    }
                }
                position = position.saturating_add(1);
            }
            assert!(original, "len(s) ≤ −1 の事実が無い");
            assert!(nonnegative, "0 ≤ len(s) の事実が入っていない");
            branch.leave(base, meter).expect("枝の後始末");
        });
    }

    // 作成時の関門: 要素を並べたリストの値の長さを、問い合わせの前提に事実を足さずに
    // 探索が `listValueLength` の葉で示し、検査器が受理する。型検査と応答器はこの探索を
    // 共有するので、葉が足されない退行は Lean の実入口との受理の食い違いになる
    // （設計書 02-05「Implication decision procedure」）。束縛の変数と観測の無い位置を
    // 含む値、和の中の長さ、偽の主張の三つを確かめる。
    #[test]
    fn list_value_length_leaf_closes_literal_lengths() {
        let open = Term::ListValue(vec![Some(var(0)), None]);
        let length = Term::Measure(Measure::ListLength, Box::new(open));
        for (name, premises, goal) in [
            ("正の長さ", vec![], Pred::Lt(int(0), length.clone())),
            ("上限", vec![], le(length.clone(), int(2))),
            (
                "和の中の長さ",
                vec![],
                Pred::Lt(
                    var(1),
                    Term::Add(Box::new(length.clone()), Box::new(var(1))),
                ),
            ),
        ] {
            let (result, _, _) = run_search(&premises, &goal);
            let tree = closed_tree(result);
            assert_checked(&premises, &goal, &tree);
            assert!(
                builtin_count(&tree, &BuiltinLemma::ListValueLength) >= 1,
                "{name}: listValueLength の葉が証明書に無い"
            );
        }
        let (result, _, _) = run_search(&[], &Pred::Lt(int(2), length));
        assert!(
            !matches!(result, SearchResult::Closed(_)),
            "長さ 2 を超えるという偽の主張を閉じた"
        );
    }

    /// リストの要素・部分の葉が、新しい記号の項を含む問い合わせを閉じる。
    #[test]
    fn list_symbol_leaves_close_like_lean() {
        use crate::types::refine::{list_at_app, list_slice_app};
        let x = var(0);
        let a = var(1);
        let b = var(2);
        let i = var(3);
        let stable = |term: Term| Term::Add(Box::new(term), Box::new(int(0)));
        let length_x = Term::Measure(Measure::ListLength, Box::new(x.clone()));
        let width = Term::Add(
            Box::new(b.clone()),
            Box::new(Term::Neg(Box::new(a.clone()))),
        );

        // listSliceLength
        let slice_length_problem = list_slice_app(x.clone(), stable(a.clone()), stable(b.clone()));
        let goal = Pred::Eq(
            Term::Measure(Measure::ListLength, Box::new(slice_length_problem)),
            width.clone(),
        );
        let premises = vec![and(
            le(int(0), a.clone()),
            and(le(a.clone(), b.clone()), le(b.clone(), length_x.clone())),
        )];
        let (result, _, _) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert!(
            builtin_count(&tree, &BuiltinLemma::ListSliceLength) >= 1,
            "listSliceLength の葉が証明書に無い"
        );

        // listAtSlice（要素が整数）
        let inner = list_slice_app(x.clone(), stable(a.clone()), stable(b.clone()));
        let conclusion = Pred::Eq(
            list_at_app(&Sort::Integer, inner, stable(i.clone()), None),
            list_at_app(
                &Sort::Integer,
                x.clone(),
                Term::Add(Box::new(a.clone()), Box::new(i.clone())),
                None,
            ),
        );
        let premises = vec![and(
            le(int(0), a.clone()),
            and(
                le(a.clone(), b.clone()),
                and(
                    le(b.clone(), length_x.clone()),
                    and(le(int(0), i.clone()), Pred::Lt(i.clone(), width)),
                ),
            ),
        )];
        let (result, _, _) = run_search(&premises, &conclusion);
        let tree = closed_tree(result);
        assert_checked(&premises, &conclusion, &tree);
        assert!(
            builtin_count(
                &tree,
                &BuiltinLemma::ListAtSlice {
                    sort: Sort::Integer,
                    constructors: Vec::new(),
                    result_data: None,
                },
            ) >= 1,
            "listAtSlice の葉が証明書に無い"
        );

        // listSliceWhole
        let whole_goal = Pred::ObsEq(
            Sort::List,
            list_slice_app(
                x.clone(),
                int(0),
                Term::Measure(Measure::ListLength, Box::new(x.clone())),
            ),
            x.clone(),
        );
        let (result, _, _) = run_search(&[], &whole_goal);
        let tree = closed_tree(result);
        assert_checked(&[], &whole_goal, &tree);
        assert!(
            builtin_count(&tree, &BuiltinLemma::ListSliceWhole) >= 1,
            "listSliceWhole の葉が証明書に無い"
        );

        // dataEqClosed の閉じた obsEq list 候補
        let root = Term::ListValue(vec![Some(int(1)), Some(int(2)), Some(int(3))]);
        let mid = Term::ListValue(vec![Some(int(2)), Some(int(3))]);
        let stop = Term::Add(
            Box::new(Term::Measure(Measure::ListLength, Box::new(root.clone()))),
            Box::new(Term::Neg(Box::new(int(0)))),
        );
        let list_goal = Pred::ObsEq(Sort::List, mid, list_slice_app(root, int(1), stop));
        let (result, _, _) = run_search(&[], &list_goal);
        let tree = closed_tree(result);
        assert_checked(&[], &list_goal, &tree);
        assert!(
            builtin_count(&tree, &BuiltinLemma::DataEqClosed) >= 1,
            "dataEqClosed の葉が証明書に無い"
        );
    }

    /// `len(s) ≤ −1` は、`measureNonnegative` の葉が足す `0 ≤ len(s)` と区間の速い経路で閉じる。
    ///
    /// 期待のコメント: 最初の葉では `len(s) ≤ −1` だけなので区間の経路は閉じない。
    /// `measureNonnegative` の葉が `0 ≤ len(s)` を枝へ足した後の葉で、上端 −1 と下端 0 の衝突を
    /// 二つの事実の結合と `CloseLinear` で閉じる。探索が作った証明書を検査器が
    /// 受理することを確かめる。
    #[test]
    fn length_contradiction_is_closed() {
        let length = Term::Measure(Measure::ListLength, Box::new(var(0)));
        let premises = vec![le(length, int(-1))];
        let goal = Pred::False;
        let (result, usage, _) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert!(
            builtin_count(&tree, &BuiltinLemma::MeasureNonnegative) >= 1,
            "measureNonnegative の葉が証明書に無い"
        );
        assert_eq!(
            refutation_counts(&tree),
            (0, 1, 0),
            "Cases・CloseLinear・DiscardTodo の数"
        );
    }

    /// Character の `a < b ∧ b < a` から `characterCompare` の葉を足し、符号の線形式を枝へ入れる。
    ///
    /// 期待のコメント: 閉鎖は差の負の閉路である。この行は `characterCompare` の葉が足され、
    /// 文字の比較が符号位置の線形式になって枝へ入るところまでを確かめる。閉鎖は
    /// 同じ前提を使う `character_order_contradiction_is_closed` で確かめる。
    #[test]
    fn character_order_moves_to_codes() {
        let a = var(0);
        let b = var(1);
        let first = Pred::Compare {
            sort: Sort::Character,
            op: Comparison::Lt,
            left: a.clone(),
            right: b.clone(),
        };
        let second = Pred::Compare {
            sort: Sort::Character,
            op: Comparison::Lt,
            left: b.clone(),
            right: a.clone(),
        };
        let premise = and(first, second);
        let goal = Pred::False;
        with_meter(u64::MAX, NoRecord, |meter| {
            let mut arena = NnfArena::new();
            let mut branch = Branch::new();
            let base = branch.enter();
            let mut keys = drive_to_leaf(&[premise], &goal, &mut branch, &mut arena, meter);
            let leaf = apply_leaf(&mut branch, &mut arena, &mut keys, &[], meter)
                .expect("葉の計上")
                .expect("characterCompare の葉が足されない");
            assert!(matches!(leaf.lemma, BuiltinLemma::CharacterCompare), "補題");
            assert_eq!(leaf.arguments, vec![a.clone(), b.clone()], "引数");
            let code_a = Term::Measure(Measure::CharacterCode, Box::new(a.clone()));
            let code_b = Term::Measure(Measure::CharacterCode, Box::new(b.clone()));
            let first_key = usize::try_from(key_position(&keys, &code_a)).expect("鍵の位置");
            let second_key = usize::try_from(key_position(&keys, &code_b)).expect("鍵の位置");
            let root = branch.todo_head().expect("文字比較の正規化が待ちに無い");
            let Some(NnfNode::And(left, _right)) = arena.get(root) else {
                panic!("characterCompare の正規化が連言でない");
            };
            let Some(NnfNode::Or(_, comparison)) = arena.get(*left) else {
                panic!("characterCompare の最初の含意が選言でない");
            };
            branch.pop_todo(meter).expect("連言の取り出し");
            branch.push_todo(*comparison, meter).expect("右の枝");
            let fact = branch
                .pop_todo(meter)
                .expect("比較の取り出し")
                .expect("比較の節");
            let NnfNode::Linear(linear) = arena.get(fact).expect("節") else {
                panic!("符号位置の比較が線形式でない");
            };
            assert_eq!(linear.coefficients[first_key], 1, "符号の係数");
            assert_eq!(linear.coefficients[second_key], -1, "符号の係数");
            assert_eq!(linear.bound, -1, "符号の上端");
            branch.push_fact(fact, true, meter).expect("符号の事実");
            branch.leave(base, meter).expect("枝の後始末");
        });
    }

    /// Character の `a < b ∧ b < a` は、符号位置の差の負の閉路で閉じる。
    ///
    /// 期待のコメント: `characterCompare` の葉が `a < b → code(a) < code(b)` と
    /// `b < a → code(b) < code(a)` を足し、枝に `code(a) − code(b) ≤ −1` と
    /// `code(b) − code(a) ≤ −1` の二つの事実が入る。差分の経路が二つの事実を
    /// 乗数 1 で結合し、全ての係数 0・上端 −2 の式を `Derive` で足して
    /// `CloseLinear` で閉じる。探索が作った証明書を検査器が受理することを確かめる。
    #[test]
    fn character_order_contradiction_is_closed() {
        let a = var(0);
        let b = var(1);
        let first = Pred::Compare {
            sort: Sort::Character,
            op: Comparison::Lt,
            left: a.clone(),
            right: b.clone(),
        };
        let second = Pred::Compare {
            sort: Sort::Character,
            op: Comparison::Lt,
            left: b,
            right: a,
        };
        let premises = vec![and(first, second)];
        let goal = Pred::False;
        let (result, usage, _) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert!(
            builtin_count(&tree, &BuiltinLemma::CharacterCompare) >= 1,
            "characterCompare の葉が証明書に無い"
        );
        let derives = derive_steps(&tree);
        assert!(
            derives.iter().any(|(terms, expected)| {
                terms.len() == 2
                    && terms.iter().all(|(_, multiplier)| *multiplier == 1)
                    && expected.bound < 0
                    && expected
                        .coefficients
                        .iter()
                        .all(|coefficient| *coefficient == 0)
            }),
            "二つの差の事実を乗数 1 で結合した節が無い: {derives:?}"
        );
    }

    /// NaN の分類と比較の矛盾は、`floatCompareClass` の葉と `closeAtom` だけで閉じる。
    ///
    /// 期待のコメント: `floatClass(binary64, nan, x)` と `x < y` から、`floatCompareClass` の
    /// NaN の節が `¬(x < y)` を足し、`closeAtom` が `x < y` と対にする。
    /// 探索が作った証明書を検査器が受理することを確かめる。
    #[test]
    fn float_nan_is_not_less() {
        let x = var(0);
        let y = var(1);
        let nan = Pred::FloatClass {
            width: FloatWidth::Binary64,
            class: FloatClass::Nan,
            value: x.clone(),
        };
        let less = Pred::Compare {
            sort: Sort::Float64,
            op: Comparison::Lt,
            left: x,
            right: y,
        };
        let premises = vec![and(nan, less)];
        let goal = Pred::False;
        let (result, usage, _) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert!(
            builtin_count(&tree, &BuiltinLemma::FloatCompareClass) >= 1,
            "floatCompareClass の葉が証明書に無い"
        );
        assert!(refutation_counts(&tree).1 >= 1, "closeAtom の節が無い");
    }

    /// 既に足した葉の走査も、走査の一歩ごとに数える。
    ///
    /// 同じ `measureNonnegative` の葉を `applied` の末尾に置き、その前に `Consume` を 1024 個置く。
    /// 走査が `Consume` の反復を数えれば、数えない場合より `Operation::Node` が
    /// 1024 回多くなる。走査の要らない表で引く形に変えるときは、表の引き方に
    /// 合わせてこの契約を置き換える。
    #[test]
    fn applied_leaf_scan_is_counted() {
        fn node_count(actions: &[Action]) -> usize {
            actions
                .iter()
                .filter(|action| {
                    matches!(
                        action,
                        Action::Work {
                            op: Operation::Node,
                            ..
                        }
                    )
                })
                .count()
        }

        fn second_apply_actions(repeats: usize) -> Vec<Action> {
            let length = Term::Measure(Measure::ListLength, Box::new(var(0)));
            let premise = le(length, int(-1));
            let (_, _, log) = with_meter(u64::MAX, ActionLog::default(), |meter| {
                let mut arena = NnfArena::new();
                let mut branch = Branch::new();
                let base = branch.enter();
                let mut keys =
                    drive_to_leaf(&[premise], &Pred::False, &mut branch, &mut arena, meter);
                let leaf = apply_leaf(&mut branch, &mut arena, &mut keys, &[], meter)
                    .expect("葉の計上")
                    .expect("measureNonnegative の葉が足されない");
                let mut applied = Vec::new();
                for _ in 0..repeats {
                    applied.push(Wrapper::Consume);
                }
                applied.push(Wrapper::Builtin(Box::new(leaf)));
                let next = apply_leaf(&mut branch, &mut arena, &mut keys, &applied, meter)
                    .expect("葉の計上");
                assert!(next.is_none(), "同じ葉を二度足した");
                branch.leave(base, meter).expect("枝の後始末");
            });
            log.actions
        }

        let without = node_count(&second_apply_actions(0));
        let with = node_count(&second_apply_actions(1024));
        assert!(
            with >= without.saturating_add(1024),
            "走査の Node が足りない: Consume 0 個のとき {without}、1024 個のとき {with}"
        );
    }

    /// 一つの等号の literal から `scalarOrder` の対称を使い、等号の向きを入れ替える。
    ///
    /// 期待のコメント: `x == y ⊢ y == x` と `x == y ∧ ¬(y == x) ⊢ false` の
    /// 二行を、検査器の `CertificateKernel.check` の入口で受理する。
    #[test]
    fn string_equality_is_symmetric() {
        let x = var(0);
        let y = var(1);
        let forward = compare(Sort::String, Comparison::Eq, x.clone(), y.clone());
        let backward = compare(Sort::String, Comparison::Eq, y, x);
        let queries = [
            (vec![forward.clone()], backward.clone()),
            (vec![and(forward, not(backward))], Pred::False),
        ];
        for (premises, goal) in queries {
            let (result, usage, _) = run_search(&premises, &goal);
            let tree = closed_tree(result);
            assert_checked(&premises, &goal, &tree);
            assert_eq!(usage.reserved, 0, "終わりの予約数");
            assert!(
                builtin_count(&tree, &BuiltinLemma::ScalarOrder) >= 1,
                "scalarOrder の葉が証明書に無い"
            );
        }
    }

    /// 前件が枝の事実に無い含意の葉は足さない。
    ///
    /// 一行目は Character の `¬(a == b) ∧ ¬(a != b)`。`compareComplement` の葉と `closeAtom` だけで
    /// 閉じ、`characterCompare` の前件 `a == b` は事実に無いので足さない。二行目は Float64 の
    /// `x < y` だけ。`floatCompareClass` の前件の分類の原子が事実に無いので葉を足さず、開いた枝
    /// として止まる。どちらも使用数は既定の上限 `DEFAULT_PROOF_STEPS` より少ない。
    #[test]
    fn implication_leaves_require_their_antecedents() {
        let a = var(0);
        let b = var(1);
        let not_eq = not(compare(
            Sort::Character,
            Comparison::Eq,
            a.clone(),
            b.clone(),
        ));
        let not_ne = not(compare(Sort::Character, Comparison::Ne, a, b));
        let character = vec![and(not_eq, not_ne)];
        let (character_result, character_usage, _) = run_search(&character, &Pred::False);
        let character_tree = closed_tree(character_result);
        assert_checked(&character, &Pred::False, &character_tree);
        assert_eq!(character_usage.reserved, 0, "Character: 終わりの予約数");

        let x = var(2);
        let y = var(3);
        let less = compare(Sort::Float64, Comparison::Lt, x, y);
        let float = vec![less];
        let (float_result, float_usage, _) = run_search(&float, &Pred::False);
        let float_open = matches!(float_result, SearchResult::Open(_));
        assert_eq!(float_usage.reserved, 0, "Float64: 終わりの予約数");
        assert!(
            character_usage.used < DEFAULT_PROOF_STEPS
                && float_open
                && float_usage.used < DEFAULT_PROOF_STEPS,
            "Character: 結果は閉じた・使用数 {}（上限 {}）、Float64: 結果 {:?}・使用数 {}（上限 {}）",
            character_usage.used,
            DEFAULT_PROOF_STEPS,
            float_result,
            float_usage.used,
            DEFAULT_PROOF_STEPS
        );
    }

    /// 左の枝が原子の矛盾、右の枝が定数の矛盾で閉じる選言を、両方の枝で閉じる。
    ///
    /// 左の枝の矛盾は選言の中にあり、捨てる試行は選言を捨てて残りの待ちだけを
    /// 進めるので見つからない。探索は `cases` で左右に分かれ、左は `closeAtom`、
    /// 右は `closeLinear` で閉じる。左右を入れ替える実装は、この二つの閉じ方を
    /// 取り違えて証明書を検査器に断られる。
    #[test]
    fn disjunction_branches_close_by_different_rules() {
        let member = Pred::Member {
            kind: scope::Kind::Path,
            value: var(0),
            range: scope::Range::Top,
        };
        let contradiction = and(member.clone(), not(member));
        let constant = le(int(0), int(-1));
        let premises = vec![or(contradiction, constant)];
        let goal = Pred::False;
        let (result, usage, _) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert_eq!(
            refutation_counts(&tree),
            (1, 2, 0),
            "Cases は一つ、閉鎖は左右で二つ"
        );
    }

    /// 開いた枝で終わった探索は、閉じた枝の中間の木の予約を残さない。
    ///
    /// 左の枝が区間の矛盾で閉じ、右の枝が開く選言を使う。`with_meter` の終わりの
    /// 一括の破棄の前（探索が返った時点）に予約が残っていないことを見る。中間の
    /// 木を捨てない実装は、開いた枝の後の実現の段の予算を使わない予約が残る。
    #[test]
    fn open_branch_discards_intermediate_reservations() {
        let interval = and(le(var(0), int(0)), le(int(1), var(0)));
        let open = le(var(0), int(5));
        let premises = vec![or(interval, open)];
        let goal = Pred::False;
        let ((result, in_flight), usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut measures = ProofMeasures::default();
            let result = search(&premises, &goal, &VarSorts::new(), meter, &mut measures);
            (result, meter.usage())
        });
        assert!(
            matches!(result, SearchResult::Open(_)),
            "右の枝は開く: {result:?}"
        );
        assert_eq!(in_flight.reserved, 0, "開いた枝で中間の木の予約が残った");
        assert_eq!(usage.reserved, 0, "終わりの予約数");
    }

    /// `charactersSubset` と `floatCompareClass` の葉が、閉じる場面で足される。
    ///
    /// 一行目と二行目は `charactersIn(s, 'b', 'c')` から
    /// `charactersIn(s, 'a', 'z')` を導く。`charactersSubset` の前件は正の literal、後件は
    /// 否定の literal として枝にある。三行目は分類の分割 `finite ∨ nan ∨ +∞ ∨ −∞`、
    /// 四行目は三つの分類の否定と `x == y` である。どちらも `floatCompareClass` の分類の候補が
    /// `floatPartition` を足して閉じる。否定の分類の契機は同じ値と幅の `floatCompareClass` の葉が
    /// まだ無い枝に限るので、四行目も既定の上限の内で閉じる。全て検査器が受理する。
    /// 比べる入口は Lean の `Certificate.check`（`proof::kernel::check_certificate`）。
    #[test]
    fn characters_subset_and_float_partition_close() {
        let text = var(0);
        let narrow = characters_in(text.clone(), 'b', 'c');
        let wide = characters_in(text, 'a', 'z');
        let x = var(1);
        let y = var(2);
        let finite = float_class(FloatWidth::Binary64, FloatClass::Finite, x.clone());
        let nan = float_class(FloatWidth::Binary64, FloatClass::Nan, x.clone());
        let positive = float_class(
            FloatWidth::Binary64,
            FloatClass::PositiveInfinity,
            x.clone(),
        );
        let negative = float_class(
            FloatWidth::Binary64,
            FloatClass::NegativeInfinity,
            x.clone(),
        );
        let equal = compare(Sort::Float64, Comparison::Eq, x, y);
        let positive_y = float_class(FloatWidth::Binary64, FloatClass::PositiveInfinity, var(2));
        let negative_y = float_class(FloatWidth::Binary64, FloatClass::NegativeInfinity, var(2));
        let comparison = compare(Sort::Float64, Comparison::Lt, var(2), var(1));
        let not_finite = float_class(FloatWidth::Binary64, FloatClass::Finite, var(1));
        let not_nan = float_class(FloatWidth::Binary64, FloatClass::Nan, var(1));
        let not_positive = float_class(FloatWidth::Binary64, FloatClass::PositiveInfinity, var(1));
        let not_negative = float_class(FloatWidth::Binary64, FloatClass::NegativeInfinity, var(1));
        let rows = [
            (
                "charactersSubset 結論",
                vec![narrow.clone()],
                wide.clone(),
                BuiltinLemma::CharactersSubset,
                DEFAULT_PROOF_STEPS,
            ),
            (
                "charactersSubset 否定の後件",
                vec![and(narrow.clone(), not(wide.clone()))],
                Pred::False,
                BuiltinLemma::CharactersSubset,
                DEFAULT_PROOF_STEPS,
            ),
            (
                "floatCompareClass 分類の分割",
                Vec::new(),
                or(
                    or(finite.clone(), nan.clone()),
                    or(positive.clone(), negative.clone()),
                ),
                BuiltinLemma::FloatCompareClass,
                DEFAULT_PROOF_STEPS,
            ),
            (
                "floatCompareClass 分類の否定と等号",
                vec![and(
                    and(not(finite), not(positive)),
                    and(not(negative), equal),
                )],
                Pred::False,
                BuiltinLemma::FloatCompareClass,
                DEFAULT_PROOF_STEPS,
            ),
            (
                "floatCompareClass 別の値の +∞ と四つの否定",
                vec![and(
                    and(positive_y, comparison.clone()),
                    and(
                        and(not_finite.clone(), not_nan.clone()),
                        and(not_positive.clone(), not_negative.clone()),
                    ),
                )],
                Pred::False,
                BuiltinLemma::FloatCompareClass,
                DEFAULT_PROOF_STEPS,
            ),
            (
                "floatCompareClass 別の値の −∞ と四つの否定",
                vec![and(
                    and(negative_y, comparison),
                    and(and(not_finite, not_nan), and(not_positive, not_negative)),
                )],
                Pred::False,
                BuiltinLemma::FloatCompareClass,
                DEFAULT_PROOF_STEPS,
            ),
        ];
        for (name, premises, goal, lemma, bound) in rows {
            let (result, usage, _) = run_search(&premises, &goal);
            let tree = closed_tree(result);
            assert_checked(&premises, &goal, &tree);
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
            assert!(
                builtin_count(&tree, &lemma) >= 1,
                "{name}: 葉が証明書に無い"
            );
            assert!(
                usage.used < bound,
                "{name}: 使用数 {}（上限 {}）",
                usage.used,
                bound
            );
        }
    }

    /// 閉じた偽の正の literal と閉じた真の負の literal を、他の葉より先に閉じる。
    ///
    /// 一行目は `'b' <char 'a'`（閉じて偽の正の literal）で、`Not(atom)` の葉が
    /// 枝の原子と `closeAtom` の対になる。二行目は `¬('c' == 'c')`（閉じて真の
    /// 負の literal）である。三行目は `¬('c' == 'c')` と
    /// `¬(x <char 'b') ∧ 'c' == 'c'` で、閉じた述語の葉を最後に回すと既定の上限を
    /// 超える形である。どれも既定の上限より少ない使用数で閉じる。
    #[test]
    fn closed_false_literals_close_before_other_leaves() {
        let closed_false = compare(
            Sort::Character,
            Comparison::Lt,
            Term::Character('b'),
            Term::Character('a'),
        );
        let closed_true = compare(
            Sort::Character,
            Comparison::Eq,
            Term::Character('c'),
            Term::Character('c'),
        );
        let less = compare(
            Sort::Character,
            Comparison::Lt,
            var(0),
            Term::Character('b'),
        );
        let rows = [
            ("閉じて偽の正の literal", vec![closed_false], Pred::False),
            (
                "閉じて真の負の literal",
                vec![not(closed_true.clone())],
                Pred::False,
            ),
            (
                "閉じた述語の速い閉鎖",
                vec![not(closed_true.clone())],
                and(not(less), closed_true),
            ),
        ];
        for (name, premises, goal) in rows {
            let (result, usage, _) = run_search(&premises, &goal);
            let tree = closed_tree(result);
            assert_checked(&premises, &goal, &tree);
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
            assert!(
                builtin_count(&tree, &BuiltinLemma::Closed) >= 1,
                "{name}: closed の葉が証明書に無い"
            );
            assert!(
                usage.used < DEFAULT_PROOF_STEPS,
                "{name}: 使用数 {}（上限 {}）",
                usage.used,
                DEFAULT_PROOF_STEPS
            );
        }
    }

    /// 等号を含む開いた問い合わせは、既定の上限の下で `Open` になる。
    ///
    /// `scalarOrder` の対称は、逆向きの等号があるとき、推移の結論が枝を閉じうるとき、
    /// 反射的な結論の否定が事実にあるときだけ足す。結論が既に正の事実にある葉と、
    /// 閉じない推移の結論の葉は足さない。一つの等号から葉を足し続けないので、
    /// 開いた枝は既定の上限の内で止まる。鎖と星の k = 3 の使用数は、対称の条件を
    /// 推移の結論が閉じうる場合に限る前の版の +74% 以内に戻る。
    /// 比べる入口は Lean の `CertificateKernel.refute` の `cases` の規則である。
    #[test]
    fn equality_does_not_expand_open_branches() {
        let string_equality = compare(Sort::String, Comparison::Eq, var(0), var(1));
        let string_chain = and(
            compare(Sort::String, Comparison::Eq, var(0), var(1)),
            compare(Sort::String, Comparison::Eq, var(1), var(2)),
        );
        let string_chain_three = and(
            string_chain.clone(),
            compare(Sort::String, Comparison::Eq, var(2), var(3)),
        );
        let string_star_two = and(
            compare(Sort::String, Comparison::Eq, var(1), var(0)),
            compare(Sort::String, Comparison::Eq, var(2), var(0)),
        );
        let string_star_three = and(
            string_star_two.clone(),
            compare(Sort::String, Comparison::Eq, var(3), var(0)),
        );
        let character_equality = compare(Sort::Character, Comparison::Eq, var(0), var(1));
        let rows = [
            ("String の x == y", vec![string_equality], 10_000u64),
            ("String の x == y ∧ y == z", vec![string_chain], 10_000u64),
            ("String の鎖 k = 3", vec![string_chain_three], 20_036u64),
            ("String の星 k = 2", vec![string_star_two], 500u64),
            ("String の星 k = 3", vec![string_star_three], 477u64),
            ("Character の x == y", vec![character_equality], 10_000u64),
        ];
        for (name, premises, bound) in rows {
            let (result, usage, _) = run_search(&premises, &Pred::False);
            assert!(
                matches!(result, SearchResult::Open(_)),
                "{name}: 開いた枝として止まらない: {result:?}"
            );
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
            assert!(
                usage.used < bound,
                "{name}: 使用数 {} が {bound} 以上",
                usage.used
            );
        }
    }

    /// Character の等号だけの前提と、別の鍵を結論にした問いが、既定の上限の内で
    /// 開いた枝として止まる。
    ///
    /// 前提は `x == y`、結論は `x == u` である。u は前提に出ない鍵なので、
    /// 枝は閉じない。処置の前は使用数が 100,013 で、既定の上限 100,000 では
    /// `Stopped(StepsExhausted)` になった。葉の算術のやり直しと有理数の解の
    /// 再消去を除いた後は、75,173 で `Open` になる。上限を外した実行でも同じ
    /// 結果で、使用数が既定の上限未満であることを確かめる。
    #[test]
    fn character_equality_with_another_key_stays_open_within_default_budget() {
        let premises = vec![compare(Sort::Character, Comparison::Eq, var(0), var(1))];
        let goal = compare(Sort::Character, Comparison::Eq, var(0), var(2));
        let ((result, _measures), usage, _) = with_meter(DEFAULT_PROOF_STEPS, NoRecord, |meter| {
            let mut measures = ProofMeasures::default();
            let result = search(&premises, &goal, &VarSorts::new(), meter, &mut measures);
            (result, measures)
        });
        assert!(
            matches!(result, SearchResult::Open(_)),
            "既定の上限で開いた枝として止まらない: {result:?}"
        );
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert!(
            usage.used < DEFAULT_PROOF_STEPS,
            "既定の上限の内の使用数 {} が {} 以上",
            usage.used,
            DEFAULT_PROOF_STEPS
        );

        let (result, usage, _) = run_search(&premises, &goal);
        assert!(
            matches!(result, SearchResult::Open(_)),
            "上限を外しても開いた枝として止まらない: {result:?}"
        );
        assert!(
            usage.used < DEFAULT_PROOF_STEPS,
            "上限を外した使用数 {} が既定の上限 {} 以上",
            usage.used,
            DEFAULT_PROOF_STEPS
        );
    }

    /// 向きの合わない等号の組が、対称と推移で `x == z` を導いて閉じる。
    ///
    /// 一行目は `x == y ∧ z == y`（`z == y` の対称 `y == z` を先に足す）、二行目は
    /// `y == x ∧ y == z`（`y == x` の対称 `x == y` を先に足す）である。対称の契機は、
    /// 対称の結論が別の正の等号と推移の対になるときにも作る。どれも既定の上限の
    /// 内で閉じ、検査器が受理し、`scalarOrder` の葉を含む（Lean の `BuiltinSchema.scalarOrder`
    /// の `eqSymm`・`eqTrans` と、`Certificate.check`）。
    #[test]
    fn equality_orientation_closes_through_symmetry() {
        let sorts = [
            ("String", Sort::String),
            ("Decimal", Sort::Decimal),
            ("Unit", Sort::Unit),
            ("Boolean", Sort::Boolean),
            ("Float64", Sort::Float64),
        ];
        for (name, sort) in sorts {
            let x = var(0);
            let y = var(1);
            let z = var(2);
            let xy = compare(sort.clone(), Comparison::Eq, x.clone(), y.clone());
            let zy = compare(sort.clone(), Comparison::Eq, z.clone(), y.clone());
            let yx = compare(sort.clone(), Comparison::Eq, y.clone(), x.clone());
            let yz = compare(sort.clone(), Comparison::Eq, y.clone(), z.clone());
            let xz = compare(sort.clone(), Comparison::Eq, x.clone(), z.clone());
            let rows = [
                ("x == y ∧ z == y", vec![and(xy, zy)]),
                ("y == x ∧ y == z", vec![and(yx, yz)]),
            ];
            for (shape, premises) in rows {
                let (result, usage, _) = run_search(&premises, &xz);
                let tree = closed_tree(result);
                assert_checked(&premises, &xz, &tree);
                assert_eq!(usage.reserved, 0, "{name} {shape}: 終わりの予約数");
                assert!(
                    builtin_count(&tree, &BuiltinLemma::ScalarOrder) >= 1,
                    "{name} {shape}: scalarOrder の葉が証明書に無い"
                );
                assert!(
                    usage.used < DEFAULT_PROOF_STEPS,
                    "{name} {shape}: 使用数 {}（上限 {}）",
                    usage.used,
                    DEFAULT_PROOF_STEPS
                );
            }
        }
    }

    /// 三つ以上の等号の鎖を、対称と推移の葉で閉じる。
    ///
    /// 前提は `x0 == x1 ∧ x1 == x2 ∧ x2 == x3`、結論は `x3 == x0` である。推移の
    /// 結論が負の等号の原子と対になるときだけ対称の葉を足すので、対称と推移の
    /// 閉包まで葉を増やさず、使用数は条件を外す前の版の +74% 以内に止まる。
    /// 検査器が受理する（Lean の `BuiltinSchema.scalarOrder` の `eqSymm`・`eqTrans`
    /// と、`Certificate.check`）。
    #[test]
    fn equality_chain_closes_within_budget() {
        let chain = and(
            and(
                compare(Sort::String, Comparison::Eq, var(0), var(1)),
                compare(Sort::String, Comparison::Eq, var(1), var(2)),
            ),
            compare(Sort::String, Comparison::Eq, var(2), var(3)),
        );
        let premises = vec![chain];
        let goal = compare(Sort::String, Comparison::Eq, var(3), var(0));
        let (result, usage, _) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert!(
            usage.used < 48_760,
            "鎖 k = 3 の使用数 {} が 48,760 以上",
            usage.used
        );
    }

    /// 鍵を戻す直前に上限が尽きたら、その要素を取り除かない。
    ///
    /// 二つの鍵を持つ表を印 0 まで戻す。最初の `pop` を数えた後で上限が尽きる
    /// ので、二つ目の要素は残る。取り除いてから数える実装は、止まった要素まで
    /// 消してしまう。
    #[test]
    fn rollback_stops_before_removing_a_key() {
        let x = var(0);
        let (mut keys, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            SearchKeys::from_terms(vec![x.clone(), x], meter).expect("鍵の表")
        });
        let (result, _, _) = with_meter(1, NoRecord, |meter| keys.rollback_to(0, meter));
        assert_eq!(result, Err(ProofStop::StepsExhausted));
        assert_eq!(keys.mark(), 1, "止まった要素を取り除いていない");
    }

    /// 探索が鍵を見つけた順と証明書の木の順が違っても、組み立てた証明書を
    /// 検査器が受理する。
    ///
    /// 前提は `x ≤ 0 ∧ −x ≤ −1 ∧ y ≤ 5`、結論は `false` である。中間の証明書は、
    /// 探索の鍵の順を `[y, x, x]`、最終の鍵の順を `Certificate.keys` の
    /// `[x, x, y]` にした。`y ≤ 5` を導出する節の期待する式は、探索の順では
    /// `[1, 0, 0]` である。組み立ての段が項で引き直さないと、最終の `[0, 0, 1]`
    /// にならず検査器が拒否する。比べる入口は Lean の `Certificate.check`
    /// （`proof::kernel::check_certificate`）。
    #[test]
    fn search_key_order_differs_from_tree_order() {
        let x = var(0);
        let y = var(1);
        let premise = and(
            and(
                le(x.clone(), int(0)),
                le(Term::Neg(Box::new(x.clone())), int(-1)),
            ),
            le(y.clone(), int(5)),
        );
        let goal = Pred::False;
        // 探索が y の鍵を先に見つけた、という中間の鍵の順。
        let search_keys = with_meter(u64::MAX, NoRecord, |meter| {
            KeyTable::from_keys(vec![y, x.clone(), x], PHASE, meter).expect("中間の鍵の表")
        })
        .0;
        let intermediate = with_meter(u64::MAX, NoRecord, |meter| {
            let mut tree = CertificateTree::new();
            // 事実の位置は 0 が `x ≤ 0`、1 が `−x ≤ −1`、2 が `y ≤ 5`。
            let close = tree
                .push_refutation(RefutationNode::CloseLinear(4), meter)
                .expect("閉鎖の計上")
                .expect("閉鎖の節");
            let contradiction = tree
                .push_refutation(
                    RefutationNode::Derive(
                        LinearStep::Combine {
                            terms: vec![(0, 1), (1, 1)],
                            expected: Linear {
                                coefficients: vec![0, 0, 0],
                                bound: -1,
                            },
                        },
                        close,
                    ),
                    meter,
                )
                .expect("導出の計上")
                .expect("導出の節");
            let upper = tree
                .push_refutation(
                    RefutationNode::Derive(
                        LinearStep::Combine {
                            terms: vec![(2, 1)],
                            // 探索の鍵の順 `[y, x, x]` で y は位置 0。
                            expected: Linear {
                                coefficients: vec![1, 0, 0],
                                bound: 5,
                            },
                        },
                        contradiction,
                    ),
                    meter,
                )
                .expect("導出の計上")
                .expect("導出の節");
            // 正規化した `and (and (and a b) c) true` を、`c`・`b`・`a` の順に
            // 事実へ移す。連言を読む節は根から外側の順に並ぶ。
            let mut current = upper;
            for _ in 0..6 {
                current = tree
                    .push_refutation(RefutationNode::Consume(current), meter)
                    .expect("遷移の計上")
                    .expect("遷移の節");
            }
            let certificate = tree
                .push_certificate(CertificateNode::Refute(current), meter)
                .expect("証明書の計上")
                .expect("証明書の節");
            tree.set_root(certificate, meter)
                .expect("根の計上")
                .expect("根の決定");
            tree
        })
        .0;
        let assembled = with_meter(u64::MAX, NoRecord, |meter| {
            assemble(&premise, &goal, &intermediate, &search_keys, meter).expect("組み立て")
        })
        .0;
        assert_checked(std::slice::from_ref(&premise), &goal, &assembled);
    }

    /// 探索の鍵の順と証明書の鍵の順が違っても、`Split` の鍵を項で引き直す。
    ///
    /// 中間の木の `Split` は探索の鍵の順で `y` を指す（位置 0）。最終の
    /// `Certificate.keys` は `x`・`x`・`y`・`y` の順なので、`y` は位置 2 である。
    /// 引き直さない実装は `x` で分けた枝を作り、枝の事実と期待する式が食い違って
    /// 検査器に断られる。比べる入口は Lean の `Certificate.check`
    /// （`proof::kernel::check_certificate`）である。
    #[test]
    fn split_key_is_rebuilt_in_tree_order() {
        let x = var(0);
        let y = var(1);
        let premise = and(
            and(
                and(
                    le(x.clone(), int(0)),
                    le(Term::Neg(Box::new(x.clone())), int(-1)),
                ),
                le(y.clone(), int(1)),
            ),
            le(Term::Neg(Box::new(y.clone())), int(-2)),
        );
        let goal = Pred::False;
        // 探索の鍵の順。`Split` の鍵 0 は `y` であり、最終の順では位置 2 になる。
        let search_keys = with_meter(u64::MAX, NoRecord, |meter| {
            KeyTable::from_keys(vec![y.clone(), x.clone(), x.clone(), y], PHASE, meter)
                .expect("中間の鍵の表")
        })
        .0;
        let intermediate = with_meter(u64::MAX, NoRecord, |meter| {
            let mut tree = CertificateTree::new();
            // 事実は 0 が `x ≤ 0`、1 が `−x ≤ −1`、2 が `y ≤ 1`、3 が `−y ≤ −2`。
            // 左の枝は枝の事実 4（`y ≤ 1`）と事実 3 で 0 ≤ −1 を作る。
            let left_close = tree
                .push_refutation(RefutationNode::CloseLinear(5), meter)
                .expect("閉鎖の計上")
                .expect("閉鎖の節");
            let left = tree
                .push_refutation(
                    RefutationNode::Derive(
                        LinearStep::Combine {
                            terms: vec![(3, 1), (4, 1)],
                            expected: Linear {
                                coefficients: vec![0, 0, 0, 0],
                                bound: -1,
                            },
                        },
                        left_close,
                    ),
                    meter,
                )
                .expect("導出の計上")
                .expect("導出の節");
            // 右の枝は枝の事実 4（`−y ≤ −2`）と事実 2 で 0 ≤ −1 を作る。
            let right_close = tree
                .push_refutation(RefutationNode::CloseLinear(5), meter)
                .expect("閉鎖の計上")
                .expect("閉鎖の節");
            let right = tree
                .push_refutation(
                    RefutationNode::Derive(
                        LinearStep::Combine {
                            terms: vec![(2, 1), (4, 1)],
                            expected: Linear {
                                coefficients: vec![0, 0, 0, 0],
                                bound: -1,
                            },
                        },
                        right_close,
                    ),
                    meter,
                )
                .expect("導出の計上")
                .expect("導出の節");
            let split = tree
                .push_refutation(
                    RefutationNode::Split {
                        key: 0,
                        cut: 1,
                        left,
                        right,
                    },
                    meter,
                )
                .expect("分枝の計上")
                .expect("分枝の節");
            // 正規化した `and premise (not false)` を、連言の節の順に消費する。
            let mut current = split;
            for _ in 0..8 {
                current = tree
                    .push_refutation(RefutationNode::Consume(current), meter)
                    .expect("遷移の計上")
                    .expect("遷移の節");
            }
            let certificate = tree
                .push_certificate(CertificateNode::Refute(current), meter)
                .expect("証明書の計上")
                .expect("証明書の節");
            tree.set_root(certificate, meter)
                .expect("根の計上")
                .expect("根の決定");
            tree
        })
        .0;
        let assembled = with_meter(u64::MAX, NoRecord, |meter| {
            assemble(&premise, &goal, &intermediate, &search_keys, meter).expect("組み立て")
        })
        .0;
        assert_checked(std::slice::from_ref(&premise), &goal, &assembled);
    }

    /// 反射的な結論は、その否定が事実にあるときだけ葉にして枝を閉じる。
    ///
    /// 一行目から五行目は `x == y ⊢ x == x` である。結論を否定した `¬(x == x)` が
    /// 事実にあるので、対称と推移で `x == x` を作り、`closeAtom` で閉じる。六行目は
    /// 種 2948 の形（Unit の `x == y` と `¬(y == y)`）で、対称と推移で `y == y` を
    /// 作り、その否定と `closeAtom` で閉じる。どれも既定の上限の内で閉じ、検査器が
    /// 受理する（Lean の `BuiltinSchema.scalarOrder` の `eqSymm`・`eqTrans` と
    /// `Certificate.check`）。
    #[test]
    fn negated_reflexive_equality_closes() {
        let sorts = [
            ("String", Sort::String),
            ("Decimal", Sort::Decimal),
            ("Unit", Sort::Unit),
            ("Boolean", Sort::Boolean),
            ("Float64", Sort::Float64),
        ];
        for (name, sort) in sorts {
            let x = var(0);
            let y = var(1);
            let premises = vec![compare(sort.clone(), Comparison::Eq, x.clone(), y)];
            let goal = compare(sort, Comparison::Eq, x.clone(), x);
            let (result, usage, _) = run_search(&premises, &goal);
            let tree = closed_tree(result);
            assert_checked(&premises, &goal, &tree);
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
            assert!(
                usage.used < DEFAULT_PROOF_STEPS,
                "{name}: 使用数 {}（上限 {}）",
                usage.used,
                DEFAULT_PROOF_STEPS
            );
        }
        let x = var(0);
        let y = var(1);
        let premises = vec![and(
            compare(Sort::Unit, Comparison::Eq, x, y.clone()),
            not(compare(Sort::Unit, Comparison::Eq, y.clone(), y)),
        )];
        let (result, usage, _) = run_search(&premises, &Pred::False);
        let tree = closed_tree(result);
        assert_checked(&premises, &Pred::False, &tree);
        assert_eq!(usage.reserved, 0, "種 2948: 終わりの予約数");
        assert!(
            usage.used < DEFAULT_PROOF_STEPS,
            "種 2948: 使用数 {}（上限 {}）",
            usage.used,
            DEFAULT_PROOF_STEPS
        );
    }

    /// 否定の分類の literal は、同じ値と幅の `floatCompareClass` の葉がまだ無い枝でだけ契機にする。
    ///
    /// どちらも開いた枝として止まる問い合わせである。分類の分割を値と幅ごとに
    /// 一度に限らないと、否定の分類ごとに分割の選言が重なり、既定の上限を超える。
    /// ここでは既定の上限の内で `Open` になることを確かめる（Lean の
    /// `BuiltinSchema.floatCompareClass` の `floatPartition` と `Certificate.check`）。
    #[test]
    fn negative_float_classes_do_not_repeat_partitions() {
        let x = var(0);
        let y = var(1);
        let less = compare(Sort::Float64, Comparison::Lt, x.clone(), y);
        let finite = float_class(FloatWidth::Binary64, FloatClass::Finite, x.clone());
        let nan = float_class(FloatWidth::Binary64, FloatClass::Nan, x.clone());
        let rows = [
            (
                "否定の分類と比較",
                vec![and(not(finite.clone()), less.clone())],
            ),
            (
                "二つの否定の分類と比較",
                vec![and(not(finite), and(not(nan), less))],
            ),
        ];
        for (name, premises) in rows {
            let (result, usage, _) = run_search(&premises, &Pred::False);
            assert!(
                matches!(result, SearchResult::Open(_)),
                "{name}: 開いた枝として止まらない: {result:?}"
            );
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
            assert!(
                usage.used < DEFAULT_PROOF_STEPS,
                "{name}: 使用数 {}（上限 {}）",
                usage.used,
                DEFAULT_PROOF_STEPS
            );
        }
    }

    /// 値が決まった literal を他の補題の契機にしない。
    ///
    /// 一行目は種 2226 の形（`¬(x ≤char x)` と閉じて真の `'c' != 'd'`）、二行目は
    /// `dataEq c b` と `n = Field r c` から欄の合同の葉で `n = Field r b` が閉じる。
    ///
    /// Eq の原子は線形制約になるため、欄の項は鍵の表からも集める。閉じた証明書は
    /// 検査器（`proof::kernel::check_certificate`）で受理されることを確かめる。
    #[test]
    fn data_eq_field_congr_closes_alias_obligation() {
        use crate::base::BindingId;
        use crate::types::refine::FieldRef;
        let reference = FieldRef {
            owner: BindingId(0),
            constructor: BindingId(1),
            position: 0,
            result: Sort::Integer,
        };
        let c = var(0);
        let b = var(1);
        let n = var(2);
        let field_c = Term::Field(reference.clone(), Box::new(c.clone()));
        let field_b = Term::Field(reference.clone(), Box::new(b.clone()));
        let premises = vec![Pred::Eq(n.clone(), field_c), Pred::ObsEq(Sort::Data, c, b)];
        let goal = Pred::Eq(n, field_b);
        let (result, usage, _) = run_search(&premises, &goal);
        let tree = closed_tree(result);
        assert_checked(&premises, &goal, &tree);
        assert_eq!(usage.reserved, 0);
        assert!(
            usage.used < DEFAULT_PROOF_STEPS,
            "steps {} over default {}",
            usage.used,
            DEFAULT_PROOF_STEPS
        );

        // 構成値を直接返す形: 前提なしで射影の葉だけで閉じる。
        let seed = var(0);
        let dv = Term::DataValue {
            constructor: crate::types::refine::ConName::declared(BindingId(1)),
            fields: vec![Some(seed.clone())],
        };
        let goal2 = Pred::Eq(Term::Field(reference.clone(), Box::new(dv)), seed.clone());
        let (result2, usage2, _) = run_search(&[], &goal2);
        let tree2 = closed_tree(result2);
        assert_checked(&[], &goal2, &tree2);
        assert_eq!(usage2.reserved, 0);
        assert!(
            usage2.used < DEFAULT_PROOF_STEPS,
            "steps2 {} over default {}",
            usage2.used,
            DEFAULT_PROOF_STEPS
        );
    }

    /// 別名の連鎖の `dataEq` の事実から、欄の合同で閉じる（合同閉包の形）。
    ///
    /// `n = Field r v0` と `dataEq v0 v1 ∧ … ∧ dataEq v4 v5` から
    /// `n = Field r v5` を導く。前提の向きが逆の行も、対称の葉を経て閉じる。
    /// どちらも既定の上限の内で閉じ、閉じた証明書は検査器で受理される。
    #[test]
    fn data_eq_alias_chain_closes_with_field_congr() {
        use crate::base::BindingId;
        use crate::types::refine::FieldRef;
        let reference = FieldRef {
            owner: BindingId(0),
            constructor: BindingId(1),
            position: 0,
            result: Sort::Integer,
        };
        let field = |index: u32| Term::Field(reference.clone(), Box::new(var(index)));
        let rows: [Vec<Pred>; 2] = [
            (0..5)
                .map(|index| Pred::ObsEq(Sort::Data, var(index), var(index + 1)))
                .collect(),
            (0..5)
                .map(|index| Pred::ObsEq(Sort::Data, var(index + 1), var(index)))
                .collect(),
        ];
        for (row, chain) in rows.into_iter().enumerate() {
            let name = ["順向き", "逆向き"][row];
            let mut premises = vec![Pred::Eq(var(9), field(0))];
            premises.extend(chain);
            let goal = Pred::Eq(var(9), field(5));
            let (result, usage, _) = run_search(&premises, &goal);
            let tree = closed_tree(result);
            assert_checked(&premises, &goal, &tree);
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
            assert!(
                usage.used < DEFAULT_PROOF_STEPS,
                "{name}: steps {} over default {}",
                usage.used,
                DEFAULT_PROOF_STEPS
            );
        }
    }

    /// 正の事実が無くても、同じ項どうしの `dataEq` と閉じた等号は示せる。
    ///
    /// ゴール `dataEq x x` は反射の葉で、閉じた二つの構成値の等号は
    /// `dataEqClosed` の葉で示す。欄の整数が `i128` を超える（`2^127`）異なる
    /// 二つの構成値の等号は示せない（大きな整数を既定値に潰さない）。
    #[test]
    fn data_eq_refl_and_closed_close_without_positive_facts() {
        let x = var(0);
        let goal = Pred::ObsEq(Sort::Data, x.clone(), x);
        let (result, usage, _) = run_search(&[], &goal);
        let tree = closed_tree(result);
        assert_checked(&[], &goal, &tree);
        assert_eq!(usage.reserved, 0);
        assert!(
            usage.used < DEFAULT_PROOF_STEPS,
            "steps {} over default {}",
            usage.used,
            DEFAULT_PROOF_STEPS
        );

        let half: i128 = 85_070_591_730_234_615_865_843_651_857_942_052_864;
        let boxed = |slot: Term| Term::DataValue {
            constructor: crate::types::refine::ConName::from_text("Box"),
            fields: vec![Some(slot)],
        };
        let equal = boxed(Term::Add(
            Box::new(Term::Integer(half)),
            Box::new(Term::Integer(half)),
        ));
        let bigger = boxed(Term::Add(
            Box::new(Term::Add(
                Box::new(Term::Integer(half)),
                Box::new(Term::Integer(half)),
            )),
            Box::new(Term::Integer(1)),
        ));
        let rows: [(Pred, bool); 3] = [
            (Pred::ObsEq(Sort::Data, equal.clone(), equal.clone()), true),
            (
                Pred::ObsEq(Sort::Data, boxed(Term::Integer(1)), boxed(Term::Integer(1))),
                true,
            ),
            (Pred::ObsEq(Sort::Data, equal, bigger), false),
        ];
        for (goal, proved) in rows {
            let (result, usage, _) = run_search(&[], &goal);
            if proved {
                let tree = closed_tree(result);
                assert_checked(&[], &goal, &tree);
            } else {
                assert!(
                    matches!(result, SearchResult::Open(_)),
                    "異なる大きな整数の等号が証明されてしまう: {goal:?}"
                );
            }
            assert_eq!(usage.reserved, 0);
            assert!(
                usage.used < DEFAULT_PROOF_STEPS,
                "steps {} over default {}",
                usage.used,
                DEFAULT_PROOF_STEPS
            );
        }
    }

    /// 種 11966 の形（`¬(x ≤char x)` と閉じて真の `'a' ≤char 'b'`）である。閉じて
    /// 真の正の literal を `Closed` 以外の契機に使うと、閉じるのに要る反射的な比較の
    /// 葉が後回しになり、既定の上限を超える。どちらも既定の上限の内で閉じる（Lean の
    /// `BuiltinSchema.compareComplement`・`characterCompare` と `Certificate.check`）。
    #[test]
    fn decided_literals_do_not_seed_other_lemmas() {
        let x = var(0);
        let reflected = not(compare(
            Sort::Character,
            Comparison::Le,
            x.clone(),
            x.clone(),
        ));
        let rows = [
            (
                "種 2226",
                vec![and(
                    reflected.clone(),
                    compare(
                        Sort::Character,
                        Comparison::Ne,
                        Term::Character('c'),
                        Term::Character('d'),
                    ),
                )],
            ),
            (
                "種 11966",
                vec![and(
                    reflected,
                    compare(
                        Sort::Character,
                        Comparison::Le,
                        Term::Character('a'),
                        Term::Character('b'),
                    ),
                )],
            ),
        ];
        for (name, premises) in rows {
            let (result, usage, _) = run_search(&premises, &Pred::False);
            let tree = closed_tree(result);
            assert_checked(&premises, &Pred::False, &tree);
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
            assert!(
                usage.used < DEFAULT_PROOF_STEPS,
                "{name}: 使用数 {}（上限 {}）",
                usage.used,
                DEFAULT_PROOF_STEPS
            );
        }
    }

    /// 値の決まった literal を前件にする推移の葉が、枝を閉じる。
    ///
    /// 値の決まった literal を全ての対の契機から外すと、`x < 1 ∧ 1 < 2 ⊢ x < 2` の
    /// ような推移の前件が作れない。`scalarOrder` の対の契機だけは、片方だけが値の決まった
    /// literal の対を許す。Decimal と Float64 の行が閉じ、検査器が受理する。
    /// 比べる入口は Lean の `Certificate.check`（`proof::kernel::check_certificate`）。
    #[test]
    fn decided_literals_can_seed_transitivity() {
        let decimal_one = Term::Decimal {
            coefficient: 1,
            scale: 0,
        };
        let decimal_two = Term::Decimal {
            coefficient: 2,
            scale: 0,
        };
        let float_one = Term::Float64(1.0f64.to_bits());
        let float_two = Term::Float64(2.0f64.to_bits());
        let rows = [
            (
                "Decimal",
                Sort::Decimal,
                decimal_one.clone(),
                decimal_two.clone(),
            ),
            (
                "Float64",
                Sort::Float64,
                float_one.clone(),
                float_two.clone(),
            ),
        ];
        for (name, sort, one, two) in rows {
            let premises = vec![and(
                compare(sort.clone(), Comparison::Lt, var(0), one.clone()),
                compare(sort.clone(), Comparison::Lt, one, two.clone()),
            )];
            let goal = compare(sort, Comparison::Lt, var(0), two);
            let (result, usage, _) = run_search(&premises, &goal);
            let tree = closed_tree(result);
            assert_checked(&premises, &goal, &tree);
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
            assert!(
                usage.used < DEFAULT_PROOF_STEPS,
                "{name}: 使用数 {}（上限 {}）",
                usage.used,
                DEFAULT_PROOF_STEPS
            );
        }
    }

    /// 選言を捨てる試行が、原子の対を選言ごとに読み直さない。
    ///
    /// 一致しない正の `member` n 個と負の `member` n 個を事実に置き、選言
    /// `(0 ≤ −1) ∨ (member(p_i) ∧ 次の選言)` を k 個、右の枝に nested に並べる。
    /// 各選言の左の枝は定数の矛盾で閉じ、右の枝は `member(p_i)` を事実へ足して
    /// 次の選言へ進む。最後の `member` はどの負の事実とも対にならないので、探索は
    /// k 個の選言を全て通り過ぎて開いた枝として止まる。原子を事実へ移すときに
    /// `closeAtom` を調べる実装は、選言ごとに事実の正負の全ての対を読み直さない。
    #[test]
    fn disjunction_trials_do_not_rescan_atom_pairs() {
        let count: u32 = 80;
        let mut premises = Vec::new();
        for index in 0..count {
            premises.push(member(index));
        }
        for index in 0..count {
            premises.push(not(member(count.saturating_add(index))));
        }
        let open = member(count.saturating_mul(3));
        let mut nested = open;
        for index in (0..count).rev() {
            nested = or(
                le(int(0), int(-1)),
                and(
                    member(count.saturating_mul(2).saturating_add(index)),
                    nested,
                ),
            );
        }
        premises.push(nested);
        let goal = Pred::False;
        let (result, usage, _) = run_search(&premises, &goal);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert!(
            matches!(result, SearchResult::Open(_)),
            "開いた枝として止まらない: {result:?}"
        );
        assert!(
            usage.used < 1_000_000,
            "使用数 {} が 1,000,000 以上",
            usage.used
        );
    }
}
