//! 差分の速い経路（設計書 01-12「Core calculus formalization with refinements」）。
//!
//! `x − y ≤ c` の形の事実と、一変数の ±1 の事実を辺とするグラフを作り、負の
//! 閉路を探す。閉路の辺の事実を乗数 1 で結合すると、全ての係数が 0 で上端が
//! 負の式になる。導出した式を `Derive` の節で事実の末尾へ足し、`CloseLinear` が
//! その位置を読む。
//!
//! 節点は鍵の表の位置と、定数を表す一つの節点（位置は鍵の数）から成る。
//! 係数 `+1` を一つだけ持つ事実は「定数 ≤ 鍵」、係数 `−1` を一つだけ持つ事実は
//! 「鍵 ≤ 定数」の辺になる。二つの係数 `+1` と `−1` を持つ事実は「鍵 ≤ 鍵」の
//! 辺になる。閉じる根拠に使わなかった事実は証明書に書かない。
//!
//! 負の閉路は、全ての節点の距離を 0 から始める Bellman–Ford の緩和で探す。
//! 節点の数だけ緩和を繰り返し、最後の回でも距離が下がる辺があれば負の閉路が
//! ある。閉路は直前の緩和の辺を辿って取り出す。緩和の回数に上限は置かず、
//! 上限は計上器の steps だけが決める。
//!
//! 検査器は証明書全体の葉の鍵で線形式の幅を決める。この経路が導出の節を作る
//! ときの鍵の数は、後に調べる枝が葉の鍵を足すと最終の幅より短いことがある。
//! 探索は導出の期待する式を、そのときの探索の鍵の位置で記録し、全ての枝が
//! 閉じた後に最終の鍵の表で密な形へ組み立て直す（`search` の組み立ての段）。
//!
//! 事実を一つ読むごとに `Operation::Node`、係数を一つ読むごとと比較するごとに
//! `Operation::CompareWord`、辺を一つ作るごとと歩くごとに `Operation::Element` と
//! `Operation::Edge`、係数の列の要素を作るごとに `Operation::Element` を、その
//! 仕事の直前に数える。上端の和が保存幅の外に出るなら、飽和させずに
//! `ProofStop::CoefficientRepresentation` で止める。

use super::super::certificate::{CertificateTree, Linear, LinearStep, RefIx, RefutationNode};
use super::super::coefficient::{Binary, CoefficientFailure, binary};
use super::super::keys::KeyTable;
use super::super::outcome::ProofMeasures;
use super::super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};

/// 差分の速い経路の段。探索の葉の算術として数える。
const PHASE: Phase = Phase::Search;

/// グラフの一つの辺。`to − from ≤ weight` を表す。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Edge {
    /// 辺の始点の節点。
    from: u32,
    /// 辺の終点の節点。
    to: u32,
    /// 差の上端。
    weight: i128,
    /// 辺の出どころの事実の位置。
    fact: u32,
}

/// 最後に一つの節点を緩和した辺。閉路を取り出すときに辿る。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Step {
    /// 緩和した辺の始点。
    from: u32,
    /// 緩和した辺の上端。
    weight: i128,
    /// 辺の出どころの事実の位置。
    fact: u32,
}

/// 固定幅の演算の失敗を、証明の停止の理由へ写す。
///
/// 保存幅の外は `CoefficientRepresentation` とし、steps の超過と混ぜない。
/// 負号と加算に零除数は無いので、起きたなら内部の不具合である。
fn represented(result: Result<i128, CoefficientFailure>) -> Result<i128, ProofStop> {
    match result {
        Ok(value) => Ok(value),
        Err(CoefficientFailure::NotRepresented) => Err(ProofStop::CoefficientRepresentation),
        Err(CoefficientFailure::ZeroDivisor) => Err(ProofStop::Malformed),
    }
}

/// 差分の速い経路で枝を閉じる。閉じないときは `Ok(None)` を返す。
///
/// `facts` の位置は証明書の事実の番号であり、`next_fact` は導出した式を足す位置で
/// ある。閉じたときは `Derive` と `CloseLinear` の節を足し、その根を返す。
pub(super) fn close_difference<S: ActionSink>(
    keys: &KeyTable,
    facts: &[(u32, Linear)],
    next_fact: u32,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'_, S>,
    measures: &mut ProofMeasures,
) -> Result<Option<RefIx>, ProofStop> {
    let width = keys.len();
    // 定数を表す節点は鍵の列の後ろに置く。
    let nodes = width.checked_add(1).ok_or(ProofStop::Malformed)?;
    let Ok(nodes_usize) = usize::try_from(nodes) else {
        return Err(ProofStop::Malformed);
    };

    // 辺を集める。係数の列は、事実を作ったときの鍵の数より短いことがある。
    // 足りない位置は 0 として読む（差分の辺の形は変わらない）。
    let mut edges: Vec<Edge> = Vec::new();
    for (position, linear) in facts {
        // 事実を一つ読む仕事。
        meter.work(PHASE, Operation::Node)?;
        let mut positives: u32 = 0;
        let mut negatives: u32 = 0;
        let mut positive: Option<u32> = None;
        let mut negative: Option<u32> = None;
        let mut representable = true;
        let mut index: usize = 0;
        while let Some(coefficient) = linear.coefficients.get(index) {
            meter.work(PHASE, Operation::CompareWord)?;
            if *coefficient != 0 {
                // 係数は ±1 だけを辺に使う。保存幅の外の位置の非零も辺にしない。
                let Ok(key) = u32::try_from(index) else {
                    return Err(ProofStop::Malformed);
                };
                if key >= width {
                    representable = false;
                    break;
                }
                if *coefficient == 1 {
                    positives = positives.checked_add(1).ok_or(ProofStop::Malformed)?;
                    if positive.is_none() {
                        positive = Some(key);
                    }
                } else if *coefficient == -1 {
                    negatives = negatives.checked_add(1).ok_or(ProofStop::Malformed)?;
                    if negative.is_none() {
                        negative = Some(key);
                    }
                } else {
                    // ±1 以外の係数は二つの節点の差で表せない。
                    representable = false;
                    break;
                }
                if positives
                    .checked_add(negatives)
                    .ok_or(ProofStop::Malformed)?
                    > 2
                {
                    // 三つ以上の非零の係数も差で表せない。
                    representable = false;
                    break;
                }
            }
            index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
        }
        if !representable {
            continue;
        }
        let edge = match (positives, negatives) {
            // 定数 `0 ≤ bound`。負ならその場で閉じる辺になる。
            (0, 0) => Some(Edge {
                from: width,
                to: width,
                weight: linear.bound,
                fact: *position,
            }),
            // `鍵 ≤ 定数`。
            (0, 1) => Some(Edge {
                from: negative.ok_or(ProofStop::Malformed)?,
                to: width,
                weight: linear.bound,
                fact: *position,
            }),
            // `定数 ≤ 鍵`。
            (1, 0) => Some(Edge {
                from: width,
                to: positive.ok_or(ProofStop::Malformed)?,
                weight: linear.bound,
                fact: *position,
            }),
            // `正の鍵 − 負の鍵 ≤ bound`。
            (1, 1) => Some(Edge {
                from: negative.ok_or(ProofStop::Malformed)?,
                to: positive.ok_or(ProofStop::Malformed)?,
                weight: linear.bound,
                fact: *position,
            }),
            // 同じ符号の二つは差で表せない。
            _ => None,
        };
        if let Some(edge) = edge {
            meter.work(PHASE, Operation::Element)?;
            edges.push(edge);
        }
    }

    // 辺に出てこない節点を除き、節点の番号を詰める。鍵の表の重複した列は
    // ここで落ちるので、緩和の回数（節点の数）が必要以上に増えない。
    if edges.is_empty() {
        return Ok(None);
    }
    let mut used: Vec<bool> = Vec::new();
    for _ in 0..nodes_usize {
        meter.work(PHASE, Operation::Element)?;
        used.push(false);
    }
    for edge in &edges {
        for node in [edge.from, edge.to] {
            let Some(slot) = used.get_mut(usize::try_from(node).map_err(|_| ProofStop::Malformed)?)
            else {
                return Err(ProofStop::Malformed);
            };
            meter.work(PHASE, Operation::CompareWord)?;
            *slot = true;
        }
    }
    let mut dense: Vec<Option<u32>> = Vec::new();
    let mut dense_count: u32 = 0;
    for index in 0..nodes_usize {
        meter.work(PHASE, Operation::Element)?;
        let nonzero = *used.get(index).ok_or(ProofStop::Malformed)?;
        if nonzero {
            dense.push(Some(dense_count));
            dense_count = dense_count.checked_add(1).ok_or(ProofStop::Malformed)?;
        } else {
            dense.push(None);
        }
    }
    let Ok(dense_usize) = usize::try_from(dense_count) else {
        return Err(ProofStop::Malformed);
    };
    for edge in &mut edges {
        let Some(from) = dense
            .get(usize::try_from(edge.from).map_err(|_| ProofStop::Malformed)?)
            .copied()
            .flatten()
        else {
            return Err(ProofStop::Malformed);
        };
        let Some(to) = dense
            .get(usize::try_from(edge.to).map_err(|_| ProofStop::Malformed)?)
            .copied()
            .flatten()
        else {
            return Err(ProofStop::Malformed);
        };
        meter.work(PHASE, Operation::Element)?;
        edge.from = from;
        edge.to = to;
    }

    // 節点ごとの距離と、最後に緩和した辺。全て 0 から始める。
    let mut distances: Vec<i128> = Vec::new();
    let mut last: Vec<Option<Step>> = Vec::new();
    for _ in 0..dense_usize {
        meter.work(PHASE, Operation::Element)?;
        distances.push(0);
        meter.work(PHASE, Operation::Element)?;
        last.push(None);
    }

    // 節点の数だけ緩和を繰り返す。最後の回でも下がるなら負の閉路がある。
    let mut relaxed_final: Option<u32> = None;
    let mut pass: u32 = 0;
    while pass < dense_count {
        let mut relaxed = false;
        for edge in &edges {
            // 辺を一つ読み、二つの距離を比べる。
            meter.work(PHASE, Operation::Edge)?;
            let Some(from) =
                distances.get(usize::try_from(edge.from).map_err(|_| ProofStop::Malformed)?)
            else {
                return Err(ProofStop::Malformed);
            };
            let candidate = represented(binary(Binary::Add, *from, edge.weight, PHASE, meter)?)?;
            let Some(current) =
                distances.get(usize::try_from(edge.to).map_err(|_| ProofStop::Malformed)?)
            else {
                return Err(ProofStop::Malformed);
            };
            meter.work(PHASE, Operation::CompareWord)?;
            if candidate < *current {
                let Some(slot) =
                    distances.get_mut(usize::try_from(edge.to).map_err(|_| ProofStop::Malformed)?)
                else {
                    return Err(ProofStop::Malformed);
                };
                *slot = candidate;
                let Some(pred) =
                    last.get_mut(usize::try_from(edge.to).map_err(|_| ProofStop::Malformed)?)
                else {
                    return Err(ProofStop::Malformed);
                };
                *pred = Some(Step {
                    from: edge.from,
                    weight: edge.weight,
                    fact: edge.fact,
                });
                relaxed = true;
                relaxed_final = Some(edge.to);
            }
        }
        if !relaxed {
            return Ok(None);
        }
        pass = pass.checked_add(1).ok_or(ProofStop::Malformed)?;
    }

    // 最後の回に緩和された節点から、直前の辺を節点の数だけ辿ると閉路に入る。
    // 一歩ごとに辺を一つ読む仕事として数える。
    let mut cursor = relaxed_final.ok_or(ProofStop::Malformed)?;
    let mut walked: u32 = 0;
    while walked < dense_count {
        meter.work(PHASE, Operation::Edge)?;
        let Some(Some(step)) = last.get(usize::try_from(cursor).map_err(|_| ProofStop::Malformed)?)
        else {
            // 直前の辺が無い節点から負の閉路は辿れない。
            return Err(ProofStop::Malformed);
        };
        cursor = step.from;
        walked = walked.checked_add(1).ok_or(ProofStop::Malformed)?;
    }

    // 閉路の辺を、直前の辺を辿って集める。閉路の上端の和が負でなければ、
    // 証明書にする根拠が無いので閉じない。
    let start = cursor;
    let mut terms: Vec<(u32, i128)> = Vec::new();
    let mut bound: i128 = 0;
    loop {
        let Some(Some(step)) = last.get(usize::try_from(cursor).map_err(|_| ProofStop::Malformed)?)
        else {
            return Err(ProofStop::Malformed);
        };
        bound = represented(binary(Binary::Add, bound, step.weight, PHASE, meter)?)?;
        meter.work(PHASE, Operation::Element)?;
        terms.push((step.fact, 1));
        cursor = step.from;
        if cursor == start {
            break;
        }
        if terms.len() > dense_usize {
            // 節点の数より長い閉路は、直前の辺の辿り方が壊れている。
            return Err(ProofStop::Malformed);
        }
    }
    meter.work(PHASE, Operation::CompareWord)?;
    if bound >= 0 {
        return Ok(None);
    }

    // 中間の形の幅は、この枝で見つけた鍵の数にする。最終の幅への詰め直しは
    // 探索の組み立ての段が項を引き直して行う。
    let mut coefficients: Vec<i128> = Vec::new();
    for _ in 0..width {
        meter.work(PHASE, Operation::Element)?;
        coefficients.push(0);
    }
    let step = LinearStep::Combine {
        terms,
        expected: Linear {
            coefficients,
            bound,
        },
    };

    let close = match tree.push_refutation(RefutationNode::CloseLinear(next_fact), meter)? {
        Ok(index) => index,
        Err(_) => return Err(ProofStop::Malformed),
    };
    let root = match tree.push_refutation(RefutationNode::Derive(step, close), meter)? {
        Ok(index) => index,
        Err(_) => return Err(ProofStop::Malformed),
    };
    measures.appended_facts = measures.appended_facts.saturating_add(1);
    measures.generated_constraints = measures.generated_constraints.saturating_add(1);
    measures.certificate_nodes = tree.node_count();
    Ok(Some(root))
}
