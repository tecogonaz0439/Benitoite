//! 区間の速い経路（設計書 01-12「Core calculus formalization with refinements」）。
//!
//! 一つの鍵だけを持つ係数 ±1 の線形式から、鍵ごとの上端と下端を求める。係数 +1 の
//! 事実 `x ≤ b` は `x` の上端 `b` を、係数 −1 の事実 `−x ≤ b` は下端 `−b` を
//! 与える。同じ鍵の下端が上端を越えるなら、その二つの事実を乗数 1 で結合した式は
//! 全ての係数が 0 で上端が負になる。導出した式を `Derive` の節で事実の末尾へ足し、
//! `CloseLinear` がその位置を読む。
//!
//! 上端は最小の事実、下端は最大の事実を選ぶ。閉じる根拠に使った二つの事実だけを
//! 結合の項に書き、他の事実は証明書に書かない。上端と下端の差は保存幅の `i128` で
//! 求め、収まらなければ `ProofStop::CoefficientRepresentation` で止める。飽和した
//! 値で閉じることはしない。
//!
//! 事実を一つ読むごとに `Operation::Node`、係数を一つ読むごとと比較するごとに
//! `Operation::CompareWord`、係数の列の要素を作るごとに `Operation::Element` を、
//! その仕事の直前に数える。

use super::super::certificate::{CertificateTree, Linear, LinearStep, RefIx, RefutationNode};
use super::super::coefficient::{Binary, CoefficientFailure, binary, neg};
use super::super::keys::KeyTable;
use super::super::outcome::ProofMeasures;
use super::super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};

/// 区間の速い経路の段。探索の葉の算術として数える。
const PHASE: Phase = Phase::Search;

/// 一つの鍵の上端か下端。値と、その端を与えた事実の位置を持つ。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Bound {
    /// 端の値。上端は `x ≤ value`、下端は `value ≤ x` の `value`。
    value: i128,
    /// 端を与えた事実の位置。
    fact: u32,
}

/// 固定幅の演算の失敗を、証明の停止の理由へ写す。
///
/// 保存幅の外は `CoefficientRepresentation` とし、steps の超過と混ぜない。
/// 負号と減算に零除数は無いので、起きたなら内部の不具合である。
fn represented(result: Result<i128, CoefficientFailure>) -> Result<i128, ProofStop> {
    match result {
        Ok(value) => Ok(value),
        Err(CoefficientFailure::NotRepresented) => Err(ProofStop::CoefficientRepresentation),
        Err(CoefficientFailure::ZeroDivisor) => Err(ProofStop::Malformed),
    }
}

/// 区間の速い経路で枝を閉じる。閉じないときは `Ok(None)` を返す。
///
/// `facts` の位置は証明書の事実の番号であり、`next_fact` は導出した式を足す位置で
/// ある。閉じたときは `Derive` と `CloseLinear` の節を足し、その根を返す。
pub(in crate::proof) fn close_interval<S: ActionSink>(
    keys: &KeyTable,
    facts: &[(u32, Linear)],
    next_fact: u32,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'_, S>,
    measures: &mut ProofMeasures,
) -> Result<Option<RefIx>, ProofStop> {
    let width = keys.len();
    let Ok(width_usize) = usize::try_from(width) else {
        return Err(ProofStop::Malformed);
    };

    // 鍵ごとの上端と下端。位置は鍵の表の位置そのものである。
    let mut uppers: Vec<Option<Bound>> = Vec::new();
    let mut lowers: Vec<Option<Bound>> = Vec::new();
    for _ in 0..width {
        meter.work(PHASE, Operation::Element)?;
        uppers.push(None);
        meter.work(PHASE, Operation::Element)?;
        lowers.push(None);
    }

    for (position, linear) in facts {
        // 事実を一つ読む仕事。
        meter.work(PHASE, Operation::Node)?;
        let mut only: Option<(u32, i128)> = None;
        let mut representable = true;
        let mut index: usize = 0;
        while let Some(coefficient) = linear.coefficients.get(index) {
            meter.work(PHASE, Operation::CompareWord)?;
            if *coefficient != 0 {
                // 二つ以上の非零の係数、又は鍵の幅の外の非零の係数を持つ事実は、
                // 一つの鍵の ±1 の式ではない。閉じる根拠には使わない。
                if index >= width_usize || only.is_some() {
                    representable = false;
                    break;
                }
                let Ok(key) = u32::try_from(index) else {
                    return Err(ProofStop::Malformed);
                };
                only = Some((key, *coefficient));
            }
            index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
        }
        if !representable {
            continue;
        }
        let Some((key, coefficient)) = only else {
            continue;
        };
        // 係数が +1 か −1 かを、比較ごとに数える。どちらでもなければ端を読まない。
        meter.work(PHASE, Operation::CompareWord)?;
        if coefficient == 1 {
            let Ok(key_index) = usize::try_from(key) else {
                return Err(ProofStop::Malformed);
            };
            let Some(slot) = uppers.get_mut(key_index) else {
                return Err(ProofStop::Malformed);
            };
            match slot {
                None => {
                    *slot = Some(Bound {
                        value: linear.bound,
                        fact: *position,
                    })
                }
                Some(current) => {
                    // 上端は小さい方が強い。
                    meter.work(PHASE, Operation::CompareWord)?;
                    if linear.bound < current.value {
                        *current = Bound {
                            value: linear.bound,
                            fact: *position,
                        };
                    }
                }
            }
            continue;
        }
        meter.work(PHASE, Operation::CompareWord)?;
        if coefficient != -1 {
            continue;
        }
        // `−x ≤ b` は `−b ≤ x` である。負号は保存幅の外に出るなら止める。
        let lower = represented(neg(linear.bound, PHASE, meter)?)?;
        let Ok(key_index) = usize::try_from(key) else {
            return Err(ProofStop::Malformed);
        };
        let Some(slot) = lowers.get_mut(key_index) else {
            return Err(ProofStop::Malformed);
        };
        match slot {
            None => {
                *slot = Some(Bound {
                    value: lower,
                    fact: *position,
                })
            }
            Some(current) => {
                // 下端は大きい方が強い。
                meter.work(PHASE, Operation::CompareWord)?;
                if lower > current.value {
                    *current = Bound {
                        value: lower,
                        fact: *position,
                    };
                }
            }
        }
    }

    let mut key: u32 = 0;
    while key < width {
        // 鍵を一つ読む仕事。上下端の片方しか無い鍵の反復も数える。
        meter.work(PHASE, Operation::Node)?;
        let Ok(key_index) = usize::try_from(key) else {
            return Err(ProofStop::Malformed);
        };
        let upper = uppers.get(key_index).and_then(|bound| *bound);
        let lower = lowers.get(key_index).and_then(|bound| *bound);
        if let (Some(upper), Some(lower)) = (upper, lower) {
            meter.work(PHASE, Operation::CompareWord)?;
            if lower.value > upper.value {
                return close_with(upper, lower, next_fact, width, tree, meter, measures).map(Some);
            }
        }
        key = key.checked_add(1).ok_or(ProofStop::Malformed)?;
    }
    Ok(None)
}

/// 衝突した二つの端から、結合の節と閉鎖の節を足す。
///
/// 上端の事実は係数 +1、下端の事実は係数 −1 なので、どちらも乗数 1 で足すと
/// 全ての係数が 0 になる。上端と下端の差が負であることを確かめてから、導出した
/// 式を `next_fact` の位置に足し、その位置を `CloseLinear` で読む。
fn close_with<S: ActionSink>(
    upper: Bound,
    lower: Bound,
    next_fact: u32,
    width: u32,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'_, S>,
    measures: &mut ProofMeasures,
) -> Result<RefIx, ProofStop> {
    // 上端 `u` と下端 `l` の差 `u − l` が結合の上端になる。下端が上端を越えて
    // いるので負になる。保存幅の外に出るなら、飽和させずに表現外で止める。
    let bound = represented(binary(Binary::Sub, upper.value, lower.value, PHASE, meter)?)?;
    meter.work(PHASE, Operation::CompareWord)?;
    if bound >= 0 {
        // 衝突を確かめた後なので、ここには来ない。来たなら枝の読み方が壊れている。
        return Err(ProofStop::Malformed);
    }

    let mut coefficients: Vec<i128> = Vec::new();
    for _ in 0..width {
        meter.work(PHASE, Operation::Element)?;
        coefficients.push(0);
    }

    // 事実の位置の順に結合する。乗数はどちらも 1 である。
    let (first, second) = if upper.fact <= lower.fact {
        (upper.fact, lower.fact)
    } else {
        (lower.fact, upper.fact)
    };
    meter.work(PHASE, Operation::Element)?;
    meter.work(PHASE, Operation::Element)?;
    let terms = vec![(first, 1), (second, 1)];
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
    Ok(root)
}
