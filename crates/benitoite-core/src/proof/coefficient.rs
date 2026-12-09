//! 保存する係数と固定幅の部分演算（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
//!
//! Lean の `CoefficientModel.save`・`binary`・`neg` と `ProofContract.storeCoefficient`
//! に当たる。保存幅 `STORAGE_BITS` は 128 で、`i128` の値域は
//! `CoefficientRepresented 128` と一致する。したがって、保存済みの係数を受ける
//! 二項演算と負号では入力の範囲比較を課さず、結果の表現可能性は固定幅の演算の
//! あふれとして検査する（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
//!
//! 一つの固定幅演算は、その演算の直前に `Operation::Add`・`Sub`・`Mul`・`Divide`・
//! `Negate` を一回だけ数える。零除数と最小値/−1 は演算の失敗であり、失敗を
//! 分類するための比較は停止の後に読むだけなので数えない。除算はユークリッド除算で、
//! 零除数は `CoefficientFailure::ZeroDivisor`、あふれは
//! `CoefficientFailure::NotRepresented` に分ける。`store` は `WideInt::to_i128` の
//! 語の読取りを数え、収まらなければ `ProofStop::CoefficientRepresentation` を返す。
//! これは steps の超過 (`ProofStop::StepsExhausted`) と区別する。

use super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::wide::WideInt;

/// 保存する係数の幅。Lean の `CoefficientModel.storageBits` と
/// `ProofContract.coefficientBits` と同じ 128。
pub const STORAGE_BITS: u32 = 128;

/// 固定幅の二項演算。Lean の `CoefficientModel.Binary` と同じ四つ。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Binary {
    Add,
    Sub,
    Mul,
    Divide,
}

/// 固定幅の部分演算の失敗。Lean の `Option` の `none` を二つの理由に分ける。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CoefficientFailure {
    /// 入力または結果が保存幅に収まらない。
    NotRepresented,
    /// 除算の除数が 0。
    ZeroDivisor,
}

/// `op` を一度だけ数えてから、`a` と `b` の固定幅の演算を行う。
///
/// 入力は `i128` なので常に `CoefficientRepresented STORAGE_BITS` を満たす。
/// 結果が収まらないことをあふれとして返し、`NotRepresented` にする。
/// 除算はユークリッド除算で、零除数は `ZeroDivisor` にする。
pub fn binary<S: ActionSink>(
    op: Binary,
    a: i128,
    b: i128,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Result<i128, CoefficientFailure>, ProofStop> {
    let operation = match op {
        Binary::Add => Operation::Add,
        Binary::Sub => Operation::Sub,
        Binary::Mul => Operation::Mul,
        Binary::Divide => Operation::Divide,
    };
    // 固定幅の演算一回を、行う直前に数える。あふれの検査もこの一回に含める。
    meter.work(phase, operation)?;
    let outcome = match op {
        Binary::Add => a.checked_add(b),
        Binary::Sub => a.checked_sub(b),
        Binary::Mul => a.checked_mul(b),
        Binary::Divide => a.checked_div_euclid(b),
    };
    match outcome {
        Some(value) => Ok(Ok(value)),
        None => {
            // 停止した後の比較は数えない（設計書 01-12）。除算の零除数だけを
            // あふれと分ける。
            let failure = if matches!(op, Binary::Divide) && b == 0 {
                CoefficientFailure::ZeroDivisor
            } else {
                CoefficientFailure::NotRepresented
            };
            Ok(Err(failure))
        }
    }
}

/// `a` の負号を一度だけ数えてから行う。最小値の負号は保存幅の外にある。
pub fn neg<S: ActionSink>(
    a: i128,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Result<i128, CoefficientFailure>, ProofStop> {
    meter.work(phase, Operation::Negate)?;
    match a.checked_neg() {
        Some(value) => Ok(Ok(value)),
        None => Ok(Err(CoefficientFailure::NotRepresented)),
    }
}

/// `value` を保存幅に収まる係数として返す。Lean の `ProofContract.storeCoefficient`。
///
/// 語の読取りは `WideInt::to_i128` が数える。収まらない値は
/// `ProofStop::CoefficientRepresentation` で止め、steps の超過と混ぜない。
pub fn store<S: ActionSink>(
    value: &WideInt,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<i128, ProofStop> {
    match value.to_i128(phase, meter)? {
        Some(value) => Ok(value),
        None => Err(ProofStop::CoefficientRepresentation),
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
    use crate::proof::steps::{Action, ActionLog, StepUsage, with_meter};

    /// 係数の段。保存と部分演算は入力の正規化の段として数える。
    const PHASE: Phase = Phase::Normalize;

    /// `u64` の最大値。Lean の `ProofReplayExamples` の `representation` の行と同じ値。
    const U64_MAX: i128 = 18_446_744_073_709_551_615;

    /// 十分な上限で `f` を走らせ、停止しないことを確かめて結果を返す。
    fn run_unlimited<R>(
        f: impl for<'id> FnOnce(&mut StepMeter<'id, ActionLog>) -> Result<R, ProofStop>,
    ) -> R {
        let (result, usage, _log) = with_meter(u64::MAX, ActionLog::default(), f);
        assert_eq!(usage.limit, u64::MAX, "上限");
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        match result {
            Ok(value) => value,
            Err(stop) => panic!("十分な上限でも止まった: {stop:?}"),
        }
    }

    /// 表の行が呼ぶ固定幅の部分演算。`Neg` は `CoefficientModel.neg` に当たる。
    #[derive(Clone, Copy, Debug)]
    enum Case {
        Binary(Binary, i128, i128),
        Neg(i128),
    }

    /// 一つの境界の行。`lean` は比べる Lean の宣言又は `ProofReplayExamples` の行。
    struct Row {
        name: &'static str,
        case: Case,
        expected: Result<i128, CoefficientFailure>,
        operation: Operation,
        lean: &'static str,
    }

    /// `CoefficientModel.binary` と `CoefficientModel.neg` の成功・失敗を、
    /// `ProofReplayExamples` の三行と各演算の境界で比べる。
    ///
    /// 証明書の検査器は呼ばない。比べる入口は `CoefficientModel.binary`・`neg` と
    /// `ProofContract.storeCoefficient`（`store` の試験）である。各行は固定幅の演算を
    /// 一回だけ数え、停止の後の比較を数えないことも確かめる。
    #[test]
    fn binary_matches_lean_coefficient_model() {
        let rows = [
            // `ProofReplayExamples` の coefficient の行。保存幅の上端はそのまま保存できる。
            Row {
                name: "coefficient_max",
                case: Case::Binary(Binary::Add, i128::MAX, 0),
                expected: Ok(i128::MAX),
                operation: Operation::Add,
                lean: "CoefficientModel.save 128 (2^127−1)（ProofReplayExamples の coefficient）",
            },
            // 加算の境界。
            Row {
                name: "add_min_plus_one",
                case: Case::Binary(Binary::Add, i128::MIN, 1),
                expected: Ok(i128::MIN + 1),
                operation: Operation::Add,
                lean: "CoefficientModel.binary 128 .add",
            },
            Row {
                name: "add_max_plus_one",
                case: Case::Binary(Binary::Add, i128::MAX, 1),
                expected: Err(CoefficientFailure::NotRepresented),
                operation: Operation::Add,
                lean: "CoefficientModel.binary 128 .add",
            },
            Row {
                name: "add_min_minus_one",
                case: Case::Binary(Binary::Add, i128::MIN, -1),
                expected: Err(CoefficientFailure::NotRepresented),
                operation: Operation::Add,
                lean: "CoefficientModel.binary 128 .add",
            },
            Row {
                name: "add_word_carry",
                case: Case::Binary(Binary::Add, 0x7fff_ffff_ffff_ffff, 1),
                expected: Ok(0x8000_0000_0000_0000),
                operation: Operation::Add,
                lean: "CoefficientModel.binary 128 .add",
            },
            // 減算の境界。
            Row {
                name: "sub_max_minus_max",
                case: Case::Binary(Binary::Sub, i128::MAX, i128::MAX),
                expected: Ok(0),
                operation: Operation::Sub,
                lean: "CoefficientModel.binary 128 .sub",
            },
            Row {
                name: "sub_max_minus_minus_one",
                case: Case::Binary(Binary::Sub, i128::MAX, -1),
                expected: Err(CoefficientFailure::NotRepresented),
                operation: Operation::Sub,
                lean: "CoefficientModel.binary 128 .sub",
            },
            Row {
                name: "sub_min_minus_one",
                case: Case::Binary(Binary::Sub, i128::MIN, 1),
                expected: Err(CoefficientFailure::NotRepresented),
                operation: Operation::Sub,
                lean: "CoefficientModel.binary 128 .sub",
            },
            Row {
                name: "sub_borrow",
                case: Case::Binary(Binary::Sub, 0x1_0000_0000, 1),
                expected: Ok(0xffff_ffff),
                operation: Operation::Sub,
                lean: "CoefficientModel.binary 128 .sub",
            },
            // 乗算の境界。
            Row {
                name: "mul_max_times_one",
                case: Case::Binary(Binary::Mul, i128::MAX, 1),
                expected: Ok(i128::MAX),
                operation: Operation::Mul,
                lean: "CoefficientModel.binary 128 .mul",
            },
            Row {
                name: "mul_min_times_one",
                case: Case::Binary(Binary::Mul, i128::MIN, 1),
                expected: Ok(i128::MIN),
                operation: Operation::Mul,
                lean: "CoefficientModel.binary 128 .mul",
            },
            Row {
                name: "mul_minus_one_times_min",
                case: Case::Binary(Binary::Mul, -1, i128::MIN),
                expected: Err(CoefficientFailure::NotRepresented),
                operation: Operation::Mul,
                lean: "CoefficientModel.binary 128 .mul",
            },
            Row {
                name: "mul_zero_times_min",
                case: Case::Binary(Binary::Mul, 0, i128::MIN),
                expected: Ok(0),
                operation: Operation::Mul,
                lean: "CoefficientModel.binary 128 .mul",
            },
            Row {
                name: "mul_minus_one_times_minus_one",
                case: Case::Binary(Binary::Mul, -1, -1),
                expected: Ok(1),
                operation: Operation::Mul,
                lean: "CoefficientModel.binary 128 .mul",
            },
            // `ProofReplayExamples` の representation の行。u64 の最大値どうしの正確な積は
            // 128 ビットの保存域に入らない。
            Row {
                name: "representation_u64_square",
                case: Case::Binary(Binary::Mul, U64_MAX, U64_MAX),
                expected: Err(CoefficientFailure::NotRepresented),
                operation: Operation::Mul,
                lean: "CoefficientModel.save 128 (temporaryProduct u64max u64max) = none",
            },
            // 除算の境界。ユークリッド除算なので、負の除数でも 3/(−2)=−1・(−3)/(−2)=2。
            Row {
                name: "negative_divisor",
                case: Case::Binary(Binary::Divide, -3, -2),
                expected: Ok(2),
                operation: Operation::Divide,
                lean: "CoefficientModel.binary 128 .divide (−3) (−2)（negativeDivisor）",
            },
            Row {
                name: "divide_positive_by_negative",
                case: Case::Binary(Binary::Divide, 3, -2),
                expected: Ok(-1),
                operation: Operation::Divide,
                lean: "CoefficientModel.binary 128 .divide",
            },
            Row {
                name: "divide_negative_by_positive",
                case: Case::Binary(Binary::Divide, -3, 2),
                expected: Ok(-2),
                operation: Operation::Divide,
                lean: "CoefficientModel.binary 128 .divide",
            },
            Row {
                name: "divide_positive_by_positive",
                case: Case::Binary(Binary::Divide, 3, 2),
                expected: Ok(1),
                operation: Operation::Divide,
                lean: "CoefficientModel.binary 128 .divide",
            },
            Row {
                name: "divide_by_zero",
                case: Case::Binary(Binary::Divide, 5, 0),
                expected: Err(CoefficientFailure::ZeroDivisor),
                operation: Operation::Divide,
                lean: "CoefficientModel.binary 128 .divide",
            },
            Row {
                name: "divide_zero_by_zero",
                case: Case::Binary(Binary::Divide, 0, 0),
                expected: Err(CoefficientFailure::ZeroDivisor),
                operation: Operation::Divide,
                lean: "CoefficientModel.binary 128 .divide",
            },
            Row {
                name: "divide_min_by_minus_one",
                case: Case::Binary(Binary::Divide, i128::MIN, -1),
                expected: Err(CoefficientFailure::NotRepresented),
                operation: Operation::Divide,
                lean: "CoefficientModel.binary 128 .divide",
            },
            Row {
                name: "divide_min_by_one",
                case: Case::Binary(Binary::Divide, i128::MIN, 1),
                expected: Ok(i128::MIN),
                operation: Operation::Divide,
                lean: "CoefficientModel.binary 128 .divide",
            },
            Row {
                name: "divide_zero_by_minus_one",
                case: Case::Binary(Binary::Divide, 0, -1),
                expected: Ok(0),
                operation: Operation::Divide,
                lean: "CoefficientModel.binary 128 .divide",
            },
            Row {
                name: "divide_max_by_minus_one",
                case: Case::Binary(Binary::Divide, i128::MAX, -1),
                expected: Ok(-i128::MAX),
                operation: Operation::Divide,
                lean: "CoefficientModel.binary 128 .divide",
            },
            // 負号の境界。`CoefficientModel.neg` は入力と結果の両方を検査する。
            Row {
                name: "neg_max",
                case: Case::Neg(i128::MAX),
                expected: Ok(-i128::MAX),
                operation: Operation::Negate,
                lean: "CoefficientModel.neg 128 (2^127−1)",
            },
            Row {
                name: "neg_min_plus_one",
                case: Case::Neg(i128::MIN + 1),
                expected: Ok(i128::MAX),
                operation: Operation::Negate,
                lean: "CoefficientModel.neg 128",
            },
            Row {
                name: "neg_zero",
                case: Case::Neg(0),
                expected: Ok(0),
                operation: Operation::Negate,
                lean: "CoefficientModel.neg 128",
            },
            Row {
                name: "neg_min",
                case: Case::Neg(i128::MIN),
                expected: Err(CoefficientFailure::NotRepresented),
                operation: Operation::Negate,
                lean: "CoefficientModel.neg 128 (2^127)",
            },
        ];

        for row in rows {
            let (result, usage, log) =
                with_meter(u64::MAX, ActionLog::default(), |meter| match row.case {
                    Case::Binary(op, a, b) => binary(op, a, b, PHASE, meter),
                    Case::Neg(a) => neg(a, PHASE, meter),
                });
            assert_eq!(
                result,
                Ok(row.expected),
                "{}（Lean: {}）: 結果",
                row.name,
                row.lean
            );
            assert_eq!(usage.used, 1, "{}: 一演算を一回数える", row.name);
            assert_eq!(usage.reserved, 0, "{}: 予約", row.name);
            assert_eq!(
                log.actions,
                vec![Action::Work {
                    phase: PHASE,
                    op: row.operation,
                }],
                "{}: 数えた演算",
                row.name
            );
        }

        // 上限 0 では演算を行わず、外側の steps の停止を返す。計上器の失敗を
        // 捨てて結果を返す実装は、ここで結果が `Ok` になって現れる。
        let (result, usage, log) = with_meter(0, ActionLog::default(), |meter| {
            binary(Binary::Add, i128::MAX, 1, PHASE, meter)
        });
        assert_eq!(result, Err(ProofStop::StepsExhausted), "上限 0 の二項演算");
        assert_eq!(usage.used, 0, "上限 0 では数えない");
        assert_eq!(usage.reserved, 0, "上限 0 の予約");
        assert!(log.actions.is_empty(), "上限 0 では記録しない");

        let (result, usage, log) = with_meter(0, ActionLog::default(), |meter| {
            neg(i128::MAX, PHASE, meter)
        });
        assert_eq!(result, Err(ProofStop::StepsExhausted), "上限 0 の負号");
        assert_eq!(usage.used, 0, "上限 0 では数えない");
        assert_eq!(usage.reserved, 0, "上限 0 の予約");
        assert!(log.actions.is_empty(), "上限 0 では記録しない");
    }

    /// 十分な上限で一つの `WideInt` を作る。
    fn wide(value: i128) -> WideInt {
        run_unlimited(|meter| WideInt::from_i128(value, PHASE, meter))
    }

    /// 上限 `limit` で `store` を走らせ、結果と使用数を返す。
    fn store_at(value: &WideInt, limit: u64) -> (Result<i128, ProofStop>, StepUsage) {
        let (result, usage, _log) = with_meter(limit, ActionLog::default(), |meter| {
            store(value, PHASE, meter)
        });
        (result, usage)
    }

    /// `store` が表現外を `CoefficientRepresentation` で返し、steps の超過と
    /// 混ぜないことを、上限の境界で確かめる。
    #[test]
    fn store_reports_representation_not_steps() {
        assert_eq!(STORAGE_BITS, 128, "保存幅");

        let max = wide(i128::MAX);
        let min = wide(i128::MIN);
        let zero = WideInt::zero();
        let u64_max = wide(U64_MAX);
        let over = run_unlimited(|meter| u64_max.mul(&u64_max, PHASE, meter));
        let sixteen = wide(16);
        let wider = run_unlimited(|meter| max.mul(&sixteen, PHASE, meter));
        let one = wide(1);
        let below = run_unlimited(|meter| min.sub(&one, PHASE, meter));

        let (result, usage) = store_at(&max, 4);
        assert_eq!(result, Ok(i128::MAX), "上端の保存");
        assert_eq!(usage.used, 4, "4 語を読む");
        assert_eq!(usage.reserved, 0, "予約");

        let (result, usage) = store_at(&min, 4);
        assert_eq!(result, Ok(i128::MIN), "下端の保存");
        assert_eq!(usage.used, 4, "4 語を読む");

        let (result, usage) = store_at(&zero, 0);
        assert_eq!(result, Ok(0), "0 の保存");
        assert_eq!(usage.used, 0, "0 は語を持たない");

        // 4 語で i128 の上端を超える値。読取りに必要な 4 steps では表現の理由、
        // 3 steps では steps の理由になり、二つが混ざらない。
        let (result, usage) = store_at(&over, 4);
        assert_eq!(result, Err(ProofStop::CoefficientRepresentation), "表現外");
        assert_eq!(usage.used, 4, "4 語を読んでから判定する");

        let (result, usage) = store_at(&over, 3);
        assert_eq!(result, Err(ProofStop::StepsExhausted), "steps の不足");
        assert_eq!(usage.used, 3, "読めた接頭辞");

        // 負の側の表現外（−(2^127+1)）。符号を読み違えて受理しないことを確かめる。
        let (result, usage) = store_at(&below, 4);
        assert_eq!(
            result,
            Err(ProofStop::CoefficientRepresentation),
            "負の表現外"
        );
        assert_eq!(usage.used, 4, "4 語を読んでから判定する");

        // 5 語の値は語を読まずに長さだけで表現外と決まる（O(1) の読み）。
        // 上限 0 でも `StepsExhausted` ではなく `CoefficientRepresentation` になる。
        let (result, usage) = store_at(&wider, 0);
        assert_eq!(
            result,
            Err(ProofStop::CoefficientRepresentation),
            "長さだけで表現外"
        );
        assert_eq!(usage.used, 0, "語を読まない");
    }
}
