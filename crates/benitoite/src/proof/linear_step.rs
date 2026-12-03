//! 線形の導出の一段の検査（設計書 01-12「Core calculus formalization with refinements」）。
//!
//! Lean の `linearCombination`・`LinearStep.check`・`LinearStep.result`
//! （`R/LinearCombination.lean`）を写す。`Combine` は枝の事実の非負結合の和を
//! 一時の正確な整数 `WideInt` で求め、期待する線形式と比べる。`Round` は正の
//! 除数で一つの事実を丸め、各係数の整除と、負の上端も下方へ丸めた上端を確かめる。
//! どちらも、確かめた後の結果は Lean の `LinearStep.result` と同じく `expected` の
//! 内容である。
//!
//! 事実の参照は枝の事実の NNF の番号に対する位置である。番号の範囲外は
//! `FactOutOfRange`、線形でない節は `WrongFactKind` で断る。結合の乗数の負、
//! 係数の列の幅の不一致、期待との食い違いは、それぞれ `NegativeMultiplier`・
//! `LengthMismatch`・`ExpectedMismatch` で断つ。丸めの除数が正でないこと、
//! 整除しない係数、下方へ丸めていない上端は、`NonPositiveDivisor`・
//! `BadRounding` で断つ（`checker-cases.md` 第4節の行）。
//!
//! 結合の和は Lean の `Int` の和と同じ値を `WideInt` で求め、保存幅に収まらない
//! 途中の値も切り詰めない。事実を一つ結合するごとに `Operation::Node`、係数と上端の
//! 一要素を作るごとに `Operation::Element` を、その仕事の直前に数える。積・和・比較は
//! `WideInt` が語ごとの基本操作として数える。

use std::cmp::Ordering;

use super::certificate::{CheckFailure, Linear, LinearStep, Malformation};
use super::nnf::{NnfArena, NnfIx, NnfNode};
use super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::wide::WideInt;

/// `LinearStep.check n facts step`。成功なら結果の線形式を返す。
///
/// `facts` は枝の事実の NNF の番号の並びで、参照はこの並びの位置に対する番号である。
/// `n` は鍵の表の幅で、結合と丸めの結果の係数の列はこの幅を持たなければならない。
/// 拒否は `Malformation`、計上の停止は `CheckFailure::Stopped` で返す。
pub fn check_linear_step<S: ActionSink>(
    n: u32,
    facts: &[NnfIx],
    arena: &NnfArena,
    step: &LinearStep,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Linear, CheckFailure> {
    let view = FactView { facts, arena };
    match step {
        LinearStep::Combine { terms, expected } => {
            check_combine(n, view, terms, expected, phase, meter)
        }
        LinearStep::Round {
            source,
            divisor,
            expected,
        } => check_round(n, view, *source, *divisor, expected, phase, meter),
    }
}

/// 枝の事実の並びと、その番号が指す NNF の配列。
#[derive(Clone, Copy)]
struct FactView<'a> {
    /// 枝の事実の NNF の番号の並び。
    facts: &'a [NnfIx],
    /// 番号が指す NNF の配列。
    arena: &'a NnfArena,
}

/// 先行する線形の事実の非負結合を確かめる（Lean の `linearCombination`）。
fn check_combine<S: ActionSink>(
    n: u32,
    view: FactView<'_>,
    terms: &[(u32, i128)],
    expected: &Linear,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Linear, CheckFailure> {
    let width = width_of(n)?;
    if expected.coefficients.len() != width {
        return Err(malformed(Malformation::LengthMismatch));
    }
    // Lean の空和は鍵の数だけ零係数を持つ。係数を一つ作るごとに数える。
    let mut coefficients: Vec<WideInt> = Vec::new();
    for _ in 0..width {
        meter
            .work(phase, Operation::Element)
            .map_err(checked_stop)?;
        coefficients.push(WideInt::zero());
    }
    let mut bound = WideInt::zero();
    for (index, multiplier) in terms {
        // 事実を一つ読んで結合する仕事を、読む直前に数える。
        meter.work(phase, Operation::Node).map_err(checked_stop)?;
        let source = linear_fact(*index, view)?;
        if *multiplier < 0 {
            return Err(malformed(Malformation::NegativeMultiplier));
        }
        if source.coefficients.len() != width {
            return Err(malformed(Malformation::LengthMismatch));
        }
        let multiplier = WideInt::from_i128(*multiplier, phase, meter).map_err(checked_stop)?;
        for (slot, coefficient) in coefficients.iter_mut().zip(source.coefficients.iter()) {
            let value = WideInt::from_i128(*coefficient, phase, meter).map_err(checked_stop)?;
            let product = multiplier.mul(&value, phase, meter).map_err(checked_stop)?;
            *slot = slot.add(&product, phase, meter).map_err(checked_stop)?;
        }
        let source_bound = WideInt::from_i128(source.bound, phase, meter).map_err(checked_stop)?;
        let product = multiplier
            .mul(&source_bound, phase, meter)
            .map_err(checked_stop)?;
        bound = bound.add(&product, phase, meter).map_err(checked_stop)?;
    }
    // 係数と上端の和を、一時の正確な整数のまま期待と比べる。保存幅に収まらない
    // 途中の値も切り詰めないので、期待と等しいときにだけ受理する。
    for (slot, expected_coefficient) in coefficients.iter().zip(expected.coefficients.iter()) {
        let value =
            WideInt::from_i128(*expected_coefficient, phase, meter).map_err(checked_stop)?;
        if slot.compare(&value, phase, meter).map_err(checked_stop)? != Ordering::Equal {
            return Err(malformed(Malformation::ExpectedMismatch));
        }
    }
    let expected_bound = WideInt::from_i128(expected.bound, phase, meter).map_err(checked_stop)?;
    if bound
        .compare(&expected_bound, phase, meter)
        .map_err(checked_stop)?
        != Ordering::Equal
    {
        return Err(malformed(Malformation::ExpectedMismatch));
    }
    // Lean の `LinearStep.result` は `expected` を返す。確かめた後に写す。
    copy_linear(expected, phase, meter)
}

/// 一つの事実を正の除数で丸めた結果を確かめる（Lean の `LinearStep.check` の
/// `.round` の腕）。
fn check_round<S: ActionSink>(
    n: u32,
    view: FactView<'_>,
    source_index: u32,
    divisor: i128,
    expected: &Linear,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Linear, CheckFailure> {
    let width = width_of(n)?;
    meter.work(phase, Operation::Node).map_err(checked_stop)?;
    let source = linear_fact(source_index, view)?;
    if divisor <= 0 {
        return Err(malformed(Malformation::NonPositiveDivisor));
    }
    if expected.coefficients.len() != width {
        return Err(malformed(Malformation::LengthMismatch));
    }
    if source.coefficients.len() != expected.coefficients.len() {
        return Err(malformed(Malformation::BadRounding));
    }
    // Lean の条件 `source.coefficients = expected.coefficients.map (d * ·)` を、
    // 保存幅を超える途中の積も切り詰めずに確かめる。
    let divisor_value = WideInt::from_i128(divisor, phase, meter).map_err(checked_stop)?;
    for (source_coefficient, expected_coefficient) in
        source.coefficients.iter().zip(expected.coefficients.iter())
    {
        let expected_value =
            WideInt::from_i128(*expected_coefficient, phase, meter).map_err(checked_stop)?;
        let scaled = divisor_value
            .mul(&expected_value, phase, meter)
            .map_err(checked_stop)?;
        let source_value =
            WideInt::from_i128(*source_coefficient, phase, meter).map_err(checked_stop)?;
        if scaled
            .compare(&source_value, phase, meter)
            .map_err(checked_stop)?
            != Ordering::Equal
        {
            return Err(malformed(Malformation::BadRounding));
        }
    }
    // Lean の `Int./` は正の除数で下方へ丸める（−3/2 は −2）。言語の整数除算の
    // 零方向の切捨てとは別なので、ユークリッド除算を使う
    // （設計書 01-12「Closed predicate evaluation and capture」）。
    meter.work(phase, Operation::Divide).map_err(checked_stop)?;
    let Some(rounded_bound) = source.bound.checked_div_euclid(divisor) else {
        // 正の除数ではあふれない。起きたなら固定幅の不変条件が破れている。
        return Err(malformed(Malformation::BadRounding));
    };
    if rounded_bound != expected.bound {
        return Err(malformed(Malformation::BadRounding));
    }
    // Lean の `LinearStep.result` は `expected` を返す。確かめた後に写す。
    copy_linear(expected, phase, meter)
}

/// 事実の番号から線形式を引く。範囲外の番号は `FactOutOfRange`、線形でない節は
/// `WrongFactKind` で断る。
fn linear_fact<'a>(index: u32, view: FactView<'a>) -> Result<&'a Linear, CheckFailure> {
    let Ok(position) = usize::try_from(index) else {
        return Err(malformed(Malformation::FactOutOfRange));
    };
    let Some(node) = view.facts.get(position) else {
        return Err(malformed(Malformation::FactOutOfRange));
    };
    match view.arena.get(*node) {
        Some(NnfNode::Linear(linear)) => Ok(linear),
        Some(_) => Err(malformed(Malformation::WrongFactKind)),
        None => Err(malformed(Malformation::FactOutOfRange)),
    }
}

/// 確かめた期待の線形式を、一要素の生成を数えながら写す。
fn copy_linear<S: ActionSink>(
    linear: &Linear,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Linear, CheckFailure> {
    let mut coefficients = Vec::new();
    for coefficient in &linear.coefficients {
        meter
            .work(phase, Operation::Element)
            .map_err(checked_stop)?;
        coefficients.push(*coefficient);
    }
    Ok(Linear {
        coefficients,
        bound: linear.bound,
    })
}

/// 鍵の表の幅を添字の型へ写す。`u32` の幅が添字に収まらない環境では、
/// 幅を数えられないので長さの不一致として断る（64 ビットの環境では起こらない）。
fn width_of(n: u32) -> Result<usize, CheckFailure> {
    match usize::try_from(n) {
        Ok(width) => Ok(width),
        Err(_) => Err(malformed(Malformation::LengthMismatch)),
    }
}

/// 証明書の不正を返す。
fn malformed(reason: Malformation) -> CheckFailure {
    CheckFailure::Malformed(reason)
}

/// 計上の停止を検査の失敗へ写す。`CheckFailure::Stopped` には
/// `ProofStop::Malformed` を入れない。固定幅の不変条件が破れた場合（この関数の
/// 入力では起こらない）は、期待との不一致として断る。
fn checked_stop(stop: ProofStop) -> CheckFailure {
    match stop {
        ProofStop::StepsExhausted | ProofStop::CoefficientRepresentation => {
            CheckFailure::Stopped(stop)
        }
        ProofStop::Malformed => CheckFailure::Malformed(Malformation::ExpectedMismatch),
    }
}

#[cfg(test)]
mod tests {
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::proof::steps::{ActionLog, with_meter};
    use crate::types::refine::Pred;

    /// 線形の導出の検査の段。証明書の検査として数える。
    const PHASE: Phase = Phase::CheckCertificate;

    /// 期待の線形式と、事実の配列を作る。
    fn linear(coefficients: Vec<i128>, bound: i128) -> Linear {
        Linear {
            coefficients,
            bound,
        }
    }

    /// 十分な上限で事実の配列を作る。配列の構築の計上はこの単位の対象ではない。
    fn arena(nodes: Vec<NnfNode>) -> NnfArena {
        let (result, usage, _log) = with_meter(u64::MAX, ActionLog::default(), |meter| {
            let mut arena = NnfArena::new();
            for node in nodes {
                arena.push(node, PHASE, meter)?;
            }
            Ok::<NnfArena, ProofStop>(arena)
        });
        assert_eq!(usage.reserved, 0, "事実の配列の予約");
        match result {
            Ok(arena) => arena,
            Err(stop) => panic!("事実の配列を作れなかった: {stop:?}"),
        }
    }

    /// 一つの行。Lean の `LinearStep.check` の受理・拒否と、検査の入口を並べる。
    struct LinearStepRow {
        /// 行の名前。
        name: &'static str,
        /// 比べる Lean の例（`RefutationExamples.lean` の行と、`LinearStep.check` の腕）。
        lean: &'static str,
        /// 鍵の表の幅。
        n: u32,
        /// 枝の事実の NNF の節。
        facts: Vec<NnfNode>,
        /// 検査する段。
        step: LinearStep,
        /// 期待する結果。
        expected: Result<Linear, CheckFailure>,
    }

    /// Lean の `linearCombination` と `LinearStep.check` の例を、表の形で一件ずつ
    /// 比べる。
    ///
    /// 比べる入口は Lean の `LinearStep.check`（`linearCombination` を呼ぶ）であり、
    /// 証明書の検査器（`Certificate.check`・`CertificateKernel.check`）は通さない。
    /// 行は `R/RefutationExamples.lean` の 13〜32 行目の `example`（宣言名は無い。受理の
    /// 対照は `combine_refutes_at`・`odd_refutes_at` が同じ段を使う）と、
    /// `R/LinearCombination.lean` の `linearCombination`・`LinearStep.check` の腕を写す。
    /// 空和・一項・零乗数・複数項・負の乗数・事実の範囲外・長さの不一致・期待式の
    /// 改竄・除数 0 と負・整除しない係数・−3/2=−2・上端の改竄を、行ごとに分ける。
    #[test]
    fn combine_and_round_match_lean() {
        let pair = vec![
            NnfNode::Linear(linear(vec![1], 0)),
            NnfNode::Linear(linear(vec![-1], -1)),
        ];
        let rows = vec![
            LinearStepRow {
                name: "combine_empty_sum",
                lean: "RefutationExamples.lean 14 行目、LinearCombination.linearCombination の [] の腕",
                n: 1,
                facts: pair.clone(),
                step: LinearStep::Combine {
                    terms: Vec::new(),
                    expected: linear(vec![0], 0),
                },
                expected: Ok(linear(vec![0], 0)),
            },
            LinearStepRow {
                name: "combine_one_term",
                lean: "RefutationExamples.lean 15 行目",
                n: 1,
                facts: pair.clone(),
                step: LinearStep::Combine {
                    terms: vec![(0, 1)],
                    expected: linear(vec![1], 0),
                },
                expected: Ok(linear(vec![1], 0)),
            },
            LinearStepRow {
                name: "combine_zero_multiplier_then_one_term",
                lean: "RefutationExamples.lean 16 行目",
                n: 1,
                facts: pair.clone(),
                step: LinearStep::Combine {
                    terms: vec![(0, 0), (1, 1)],
                    expected: linear(vec![-1], -1),
                },
                expected: Ok(linear(vec![-1], -1)),
            },
            LinearStepRow {
                name: "combine_multiple_terms",
                lean: "RefutationExamples.lean 17 行目、combine_refutes_at（82 行目）の addBoth",
                n: 1,
                facts: pair.clone(),
                step: LinearStep::Combine {
                    terms: vec![(0, 1), (1, 1)],
                    expected: linear(vec![0], -1),
                },
                expected: Ok(linear(vec![0], -1)),
            },
            LinearStepRow {
                name: "combine_negative_multiplier",
                lean: "RefutationExamples.lean 18 行目、linearCombination の 0 ≤ k（checker-cases 行 26）",
                n: 1,
                facts: pair.clone(),
                step: LinearStep::Combine {
                    terms: vec![(0, -1)],
                    expected: linear(vec![-1], 0),
                },
                expected: Err(malformed(Malformation::NegativeMultiplier)),
            },
            LinearStepRow {
                name: "combine_fact_out_of_range",
                lean: "RefutationExamples.lean 19 行目（facts[2]? が none）",
                n: 1,
                facts: pair.clone(),
                step: LinearStep::Combine {
                    terms: vec![(2, 1)],
                    expected: linear(vec![0], -1),
                },
                expected: Err(malformed(Malformation::FactOutOfRange)),
            },
            LinearStepRow {
                name: "combine_expected_width",
                lean: "RefutationExamples.lean 20 行目、linearCombination の長さの条件（checker-cases 行 28）",
                n: 1,
                facts: pair.clone(),
                step: LinearStep::Combine {
                    terms: vec![(0, 1)],
                    expected: linear(Vec::new(), 0),
                },
                expected: Err(malformed(Malformation::LengthMismatch)),
            },
            LinearStepRow {
                name: "combine_expected_coefficient",
                lean: "LinearCombination.check の decide（期待式の係数の改竄）",
                n: 1,
                facts: pair.clone(),
                step: LinearStep::Combine {
                    terms: vec![(0, 1)],
                    expected: linear(vec![2], 0),
                },
                expected: Err(malformed(Malformation::ExpectedMismatch)),
            },
            LinearStepRow {
                name: "combine_expected_bound",
                lean: "RefutationExamples.lean 21 行目（checker-cases 行 27）",
                n: 1,
                facts: pair.clone(),
                step: LinearStep::Combine {
                    terms: vec![(0, 1)],
                    expected: linear(vec![1], 1),
                },
                expected: Err(malformed(Malformation::ExpectedMismatch)),
            },
            LinearStepRow {
                name: "combine_key_width",
                lean: "RefutationExamples.lean 22 行目（n = 2、事実の幅 1）",
                n: 2,
                facts: pair.clone(),
                step: LinearStep::Combine {
                    terms: vec![(0, 1)],
                    expected: linear(vec![1], 0),
                },
                expected: Err(malformed(Malformation::LengthMismatch)),
            },
            LinearStepRow {
                name: "combine_wrong_fact_kind",
                lean: "RefutationExamples.lean の NNF.linear? が none の腕（checker-cases 行 29）",
                n: 1,
                facts: vec![
                    NnfNode::Linear(linear(vec![1], 0)),
                    NnfNode::Literal {
                        atom: Pred::True,
                        negative: false,
                    },
                ],
                step: LinearStep::Combine {
                    terms: vec![(1, 1)],
                    expected: linear(vec![1], 0),
                },
                expected: Err(malformed(Malformation::WrongFactKind)),
            },
            LinearStepRow {
                name: "round_negative_bound_floors",
                lean: "RefutationExamples.lean 26 行目、odd_refutes_at（87 行目）の .round 0 2（−3/2 = −2）",
                n: 1,
                facts: vec![NnfNode::Linear(linear(vec![2], -3))],
                step: LinearStep::Round {
                    source: 0,
                    divisor: 2,
                    expected: linear(vec![1], -2),
                },
                expected: Ok(linear(vec![1], -2)),
            },
            LinearStepRow {
                name: "round_bound_toward_zero",
                lean: "RefutationExamples.lean 27 行目（零方向の丸めは拒否。checker-cases 行 33）",
                n: 1,
                facts: vec![NnfNode::Linear(linear(vec![2], -3))],
                step: LinearStep::Round {
                    source: 0,
                    divisor: 2,
                    expected: linear(vec![1], -1),
                },
                expected: Err(malformed(Malformation::BadRounding)),
            },
            LinearStepRow {
                name: "round_coefficient_not_divisible",
                lean: "RefutationExamples.lean 28 行目（checker-cases 行 32）",
                n: 1,
                facts: vec![NnfNode::Linear(linear(vec![3], 1))],
                step: LinearStep::Round {
                    source: 0,
                    divisor: 2,
                    expected: linear(vec![1], 0),
                },
                expected: Err(malformed(Malformation::BadRounding)),
            },
            LinearStepRow {
                name: "round_zero_divisor",
                lean: "RefutationExamples.lean 29 行目（checker-cases 行 30）",
                n: 1,
                facts: vec![NnfNode::Linear(linear(vec![0], 1))],
                step: LinearStep::Round {
                    source: 0,
                    divisor: 0,
                    expected: linear(vec![1], 0),
                },
                expected: Err(malformed(Malformation::NonPositiveDivisor)),
            },
            LinearStepRow {
                name: "round_negative_divisor",
                lean: "RefutationExamples.lean 30 行目（checker-cases 行 31）",
                n: 1,
                facts: vec![NnfNode::Linear(linear(vec![-2], 1))],
                step: LinearStep::Round {
                    source: 0,
                    divisor: -2,
                    expected: linear(vec![1], 0),
                },
                expected: Err(malformed(Malformation::NonPositiveDivisor)),
            },
            LinearStepRow {
                name: "round_fact_out_of_range",
                lean: "RefutationExamples.lean 31 行目（facts[1]? が none）",
                n: 1,
                facts: vec![NnfNode::Linear(linear(vec![2], 1))],
                step: LinearStep::Round {
                    source: 1,
                    divisor: 2,
                    expected: linear(vec![1], 0),
                },
                expected: Err(malformed(Malformation::FactOutOfRange)),
            },
            LinearStepRow {
                name: "round_expected_width",
                lean: "LinearStep.check の expected.coefficients.length = n の条件",
                n: 1,
                facts: vec![NnfNode::Linear(linear(vec![2], 1))],
                step: LinearStep::Round {
                    source: 0,
                    divisor: 2,
                    expected: linear(Vec::new(), 0),
                },
                expected: Err(malformed(Malformation::LengthMismatch)),
            },
        ];
        for row in &rows {
            let arena = arena(row.facts.clone());
            let indexes = (0..row.facts.len())
                .map(|index| NnfIx(u32::try_from(index).unwrap()))
                .collect::<Vec<_>>();
            let (result, usage, _log) = with_meter(u64::MAX, ActionLog::default(), |meter| {
                check_linear_step(row.n, &indexes, &arena, &row.step, PHASE, meter)
            });
            assert_eq!(usage.reserved, 0, "{}: 終わりの予約数", row.name);
            assert_eq!(result, row.expected, "{}（Lean: {}）", row.name, row.lean);
        }
    }

    /// 可変長の仕事を各操作の直前に数え、上限が尽きたときは成功した操作の接頭辞で
    /// 止まることを確かめる。
    ///
    /// 十分な上限の記録を取り、上限を 0 から成功に要する数まで一つずつ増やした実行の
    /// 記録が、その接頭辞と一致することを見る。使用数と上限の単純な等号だけを条件に
    /// しない（共通の指示の第7節）。
    #[test]
    fn combine_counts_work_before_combining() {
        let arena = arena(vec![
            NnfNode::Linear(linear(vec![1], 0)),
            NnfNode::Linear(linear(vec![-1], -1)),
        ]);
        let indexes = vec![NnfIx(0), NnfIx(1)];
        let step = LinearStep::Combine {
            terms: vec![(0, 1), (1, 1)],
            expected: linear(vec![0], -1),
        };
        let (full_result, full_usage, full_log) =
            with_meter(u64::MAX, ActionLog::default(), |meter| {
                check_linear_step(1, &indexes, &arena, &step, PHASE, meter)
            });
        assert!(
            matches!(full_result, Ok(ref result) if result.bound == -1),
            "十分な上限で成功する"
        );
        assert_eq!(full_usage.reserved, 0, "十分な上限の予約数");
        let full_used = u64::try_from(full_log.actions.len()).unwrap();
        assert_eq!(full_usage.used, full_used, "使用数と操作の記録の一致");
        assert!(full_used > 1, "可変長の仕事を数える");
        for limit in 0..full_used {
            let (result, usage, log) = with_meter(limit, ActionLog::default(), |meter| {
                check_linear_step(1, &indexes, &arena, &step, PHASE, meter)
            });
            let prefix = usize::try_from(limit).unwrap();
            assert_eq!(
                log.actions,
                full_log.actions[..prefix],
                "上限 {limit}: 成功した操作の接頭辞"
            );
            assert!(
                matches!(
                    result,
                    Err(CheckFailure::Stopped(ProofStop::StepsExhausted))
                ),
                "上限 {limit}: 計上の停止"
            );
            assert_eq!(usage.used, limit, "上限 {limit}: 使用数");
            assert_eq!(usage.reserved, 0, "上限 {limit}: 予約数");
        }
        let (_, usage, log) = with_meter(full_used, ActionLog::default(), |meter| {
            check_linear_step(1, &indexes, &arena, &step, PHASE, meter)
        });
        assert_eq!(
            log.actions, full_log.actions,
            "成功に要する上限で全部を行う"
        );
        assert_eq!(usage.used, full_used, "成功に要する上限の使用数");
        assert_eq!(usage.reserved, 0, "成功に要する上限の予約数");
    }
}
