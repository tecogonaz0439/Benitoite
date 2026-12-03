//! 保存幅を超える一時の正確な整数（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
//!
//! Lean の `CoefficientModel.temporaryProduct` と `decimalAligned` は、保存する
//! 係数の幅とは別に、数学の Int で一時の積と桁合わせを計算する。このモジュールは
//! その計算を、符号と 32 ビットの語の列で正確に行う。保存域に収まるかどうかは
//! `to_i128` の `Ok(None)` で表し、結果を切り詰めない（保存の検査は
//! `coefficient::store` が行う）。
//!
//! 語の読取りと生成は `Operation::Element`、語の加算・減算・乗算・比較は
//! `Operation::Add`・`Sub`・`Mul`・`CompareWord` を、その演算の直前に数える。
//! 積の結果の領域は、確保の前に長さの分の `Element` を数える。固定幅の語の加算は、
//! 桁上げを含む一回の加算として一つ数える。負号と複製も語ごとに読取りと生成を数える。
//! CPU 命令の時間と割り当ての時間は計上しない（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。

use std::cmp::Ordering;

use super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};

/// `i128::MAX` の大きさ。`as` の変換を避けるため十進の定数として置く。
const I128_MAX_MAGNITUDE: u128 = 170_141_183_460_469_231_731_687_303_715_884_105_727;

/// `2^127`。`i128::MIN` の大きさ。負の側だけがこの値まで表せる。
const I128_MIN_MAGNITUDE: u128 = 170_141_183_460_469_231_731_687_303_715_884_105_728;

/// `u32` の語の列で表す正確な整数。
///
/// 語は下位から並べ、上位の 0 の語を持たない。この正規形により、導出した等号が
/// 数の等号と一致する。0 は空の列で、符号は正である。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct WideInt {
    negative: bool,
    magnitude: Vec<u32>,
}

impl WideInt {
    /// 0。語を持たないので計上しない。
    pub fn zero() -> Self {
        Self {
            negative: false,
            magnitude: Vec::new(),
        }
    }

    /// `i128` の値を、語の生成を数えながら写す。`i128::MIN` も切り詰めない。
    pub fn from_i128<S: ActionSink>(
        value: i128,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Self, ProofStop> {
        let negative = value < 0;
        let mut remaining = value.unsigned_abs();
        let mut magnitude = Vec::new();
        while remaining != 0 {
            // 結果の語を一つ作る。作る前に数えるので、上限が尽きたら語を残さない。
            meter.work(phase, Operation::Element)?;
            let word = u32::try_from(remaining & u128::from(u32::MAX))
                .map_err(|_| ProofStop::Malformed)?;
            magnitude.push(word);
            remaining = remaining.wrapping_shr(32);
        }
        Ok(Self {
            negative,
            magnitude,
        })
    }

    /// `i128` に収まるなら `Some`、収まらなければ `Ok(None)` を返す。
    ///
    /// 4 語を超える大きさは `i128` に入らないので語を読まずに `None` を返す。
    /// 4 語以下では全ての語を読んでから符号を含めて範囲を検査する。
    pub fn to_i128<S: ActionSink>(
        &self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Option<i128>, ProofStop> {
        if self.magnitude.len() > 4 {
            return Ok(None);
        }
        let mut accumulator: u128 = 0;
        let mut shift: u32 = 0;
        for word in &self.magnitude {
            meter.work(phase, Operation::Element)?;
            accumulator |= u128::from(*word).wrapping_shl(shift);
            shift = shift.wrapping_add(32);
        }
        if self.negative {
            if accumulator > I128_MIN_MAGNITUDE {
                return Ok(None);
            }
            if accumulator == I128_MIN_MAGNITUDE {
                return Ok(Some(i128::MIN));
            }
            let value = i128::try_from(accumulator).map_err(|_| ProofStop::Malformed)?;
            Ok(Some(value.wrapping_neg()))
        } else {
            if accumulator > I128_MAX_MAGNITUDE {
                return Ok(None);
            }
            Ok(Some(
                i128::try_from(accumulator).map_err(|_| ProofStop::Malformed)?,
            ))
        }
    }

    /// 二つの和。符号が同じなら語の加算、違えば大きさの比較をはさんで減算する。
    pub fn add<S: ActionSink>(
        &self,
        other: &Self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Self, ProofStop> {
        if self.negative == other.negative {
            let magnitude = magnitude_add(&self.magnitude, &other.magnitude, phase, meter)?;
            Ok(Self {
                negative: self.negative,
                magnitude,
            })
        } else {
            match compare_magnitude(&self.magnitude, &other.magnitude, phase, meter)? {
                Ordering::Greater => Ok(Self {
                    negative: self.negative,
                    magnitude: magnitude_sub(&self.magnitude, &other.magnitude, phase, meter)?,
                }),
                Ordering::Less => Ok(Self {
                    negative: other.negative,
                    magnitude: magnitude_sub(&other.magnitude, &self.magnitude, phase, meter)?,
                }),
                Ordering::Equal => Ok(Self::zero()),
            }
        }
    }

    /// 二つの差。符号が違えば大きさの加算、同じなら大きさの比較をはさんで減算する。
    pub fn sub<S: ActionSink>(
        &self,
        other: &Self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Self, ProofStop> {
        if self.negative != other.negative {
            let magnitude = magnitude_add(&self.magnitude, &other.magnitude, phase, meter)?;
            Ok(Self {
                negative: self.negative,
                magnitude,
            })
        } else {
            match compare_magnitude(&self.magnitude, &other.magnitude, phase, meter)? {
                Ordering::Greater => Ok(Self {
                    negative: self.negative,
                    magnitude: magnitude_sub(&self.magnitude, &other.magnitude, phase, meter)?,
                }),
                Ordering::Less => Ok(Self {
                    negative: !self.negative,
                    magnitude: magnitude_sub(&other.magnitude, &self.magnitude, phase, meter)?,
                }),
                Ordering::Equal => Ok(Self::zero()),
            }
        }
    }

    /// 二つの積。各語の積と、その積を結果へ足す加算を数える。
    pub fn mul<S: ActionSink>(
        &self,
        other: &Self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Self, ProofStop> {
        if self.is_zero() || other.is_zero() {
            // 0 は語を持たないので、掛けても基本操作は起きない。
            return Ok(Self::zero());
        }
        let length = self
            .magnitude
            .len()
            .checked_add(other.magnitude.len())
            .ok_or(ProofStop::Malformed)?;
        // 結果の領域を、確保の前に長さの分だけ数える。上限が尽きたら確保しない
        // （設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
        let length_count = u64::try_from(length).map_err(|_| ProofStop::Malformed)?;
        meter.work_many(phase, Operation::Element, length_count)?;
        let mut result = vec![0u32; length];
        for (index, left_word) in self.magnitude.iter().enumerate() {
            meter.work(phase, Operation::Element)?;
            let left = *left_word;
            let mut carry: u64 = 0;
            for (offset, right_word) in other.magnitude.iter().enumerate() {
                let position = index.checked_add(offset).ok_or(ProofStop::Malformed)?;
                meter.work(phase, Operation::Element)?;
                let right = *right_word;
                meter.work(phase, Operation::Element)?;
                let current = match result.get(position) {
                    Some(&word) => word,
                    None => return Err(ProofStop::Malformed),
                };
                // 語どうしの積、積を現在の語へ足す加算、桁上げを足す加算を
                // それぞれ一回ずつ数える。
                meter.work(phase, Operation::Mul)?;
                let product = u64::from(left).wrapping_mul(u64::from(right));
                meter.work(phase, Operation::Add)?;
                let sum = product.wrapping_add(u64::from(current));
                meter.work(phase, Operation::Add)?;
                let total = sum.wrapping_add(carry);
                let word =
                    u32::try_from(total & u64::from(u32::MAX)).map_err(|_| ProofStop::Malformed)?;
                meter.work(phase, Operation::Element)?;
                match result.get_mut(position) {
                    Some(slot) => *slot = word,
                    None => return Err(ProofStop::Malformed),
                }
                carry = total.wrapping_shr(32);
            }
            let mut position = index
                .checked_add(other.magnitude.len())
                .ok_or(ProofStop::Malformed)?;
            while carry != 0 {
                meter.work(phase, Operation::Element)?;
                let existing = match result.get(position) {
                    Some(&word) => word,
                    None => return Err(ProofStop::Malformed),
                };
                meter.work(phase, Operation::Add)?;
                let total = u64::from(existing).wrapping_add(carry);
                let word =
                    u32::try_from(total & u64::from(u32::MAX)).map_err(|_| ProofStop::Malformed)?;
                meter.work(phase, Operation::Element)?;
                match result.get_mut(position) {
                    Some(slot) => *slot = word,
                    None => return Err(ProofStop::Malformed),
                }
                carry = total.wrapping_shr(32);
                position = position.checked_add(1).ok_or(ProofStop::Malformed)?;
            }
        }
        let magnitude = normalize(result, phase, meter)?;
        Ok(Self {
            negative: self.negative != other.negative,
            magnitude,
        })
    }

    /// 符号を反転した複製。語ごとの読取りと生成を数える。
    pub fn neg<S: ActionSink>(
        &self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Self, ProofStop> {
        let mut value = self.copy_counted(phase, meter)?;
        // 0 の符号は正に保つ。空の列に負の符号を与えると正規形が崩れる。
        value.negative = !value.negative && !value.magnitude.is_empty();
        Ok(value)
    }

    /// `10^exponent` を掛ける。桁合わせを保存域で切り詰めない。
    ///
    /// 10 の冪は 10 の語を繰り返し掛けて作る。指数の大きさだけ基本操作が増えるので、
    /// 上限が尽きたところで止まり、独立の指数の上限は置かない。
    pub fn mul_pow10<S: ActionSink>(
        &self,
        exponent: u32,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Self, ProofStop> {
        let mut value = self.copy_counted(phase, meter)?;
        if exponent == 0 || value.is_zero() {
            // 0 に何を掛けても 0 である。`mul` は 0 を掛けるとき基本操作を数えずに
            // 返すので、指数の回数だけその呼び出しを繰り返さない（設計書 01-12
            // 「Refinement coefficients and primitive-operation accounting」）。数学の値は 0 のままで、計上も増えない。
            return Ok(value);
        }
        let ten = Self::from_i128(10, phase, meter)?;
        for _ in 0..exponent {
            value = value.mul(&ten, phase, meter)?;
        }
        Ok(value)
    }

    /// 二つの大小。符号が違えば符号だけで決まり、同じなら語を上位から比べる。
    pub fn compare<S: ActionSink>(
        &self,
        other: &Self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Ordering, ProofStop> {
        if self.negative != other.negative {
            return Ok(if self.negative {
                Ordering::Less
            } else {
                Ordering::Greater
            });
        }
        let ordering = compare_magnitude(&self.magnitude, &other.magnitude, phase, meter)?;
        Ok(if self.negative {
            ordering.reverse()
        } else {
            ordering
        })
    }

    /// 0 か。語の有無の読み出しだけなので計上しない。
    pub fn is_zero(&self) -> bool {
        self.magnitude.is_empty()
    }

    /// 負か。正規形では 0 の符号は正なので、符号の読み出しだけで決まる。
    pub fn is_negative(&self) -> bool {
        self.negative
    }

    /// 大きさの複製。語ごとの読取りと生成を数える。
    fn copy_counted<S: ActionSink>(
        &self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Self, ProofStop> {
        let magnitude = self.copy_magnitude(phase, meter)?;
        Ok(Self {
            negative: self.negative,
            magnitude,
        })
    }

    /// 大きさの複製。語ごとの読取りと生成を数える。
    fn copy_magnitude<S: ActionSink>(
        &self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Vec<u32>, ProofStop> {
        let mut magnitude = Vec::new();
        for word in &self.magnitude {
            meter.work(phase, Operation::Element)?;
            let value = *word;
            meter.work(phase, Operation::Element)?;
            magnitude.push(value);
        }
        Ok(magnitude)
    }
}

/// 二つの大きさの和。上位の 0 の語が生じないので、結果はそのまま正規形になる。
fn magnitude_add<S: ActionSink>(
    left: &[u32],
    right: &[u32],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<u32>, ProofStop> {
    let length = left.len().max(right.len());
    if length == 0 {
        return Ok(Vec::new());
    }
    let mut result = Vec::new();
    let mut carry = false;
    for index in 0..length {
        // 予算を確かめてから語を読む。読めない長さは呼び出し側の誤りである。
        let left_word = if index < left.len() {
            meter.work(phase, Operation::Element)?;
            match left.get(index) {
                Some(&word) => word,
                None => return Err(ProofStop::Malformed),
            }
        } else {
            0
        };
        let right_word = if index < right.len() {
            meter.work(phase, Operation::Element)?;
            match right.get(index) {
                Some(&word) => word,
                None => return Err(ProofStop::Malformed),
            }
        } else {
            0
        };
        meter.work(phase, Operation::Add)?;
        let (word, next) = left_word.carrying_add(right_word, carry);
        meter.work(phase, Operation::Element)?;
        result.push(word);
        carry = next;
    }
    if carry {
        meter.work(phase, Operation::Element)?;
        result.push(1);
    }
    Ok(result)
}

/// 二つの大きさの差。`larger` が `smaller` 以上であることを呼び出し側が保証する。
fn magnitude_sub<S: ActionSink>(
    larger: &[u32],
    smaller: &[u32],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<u32>, ProofStop> {
    let mut result = Vec::new();
    let mut borrow = false;
    for (index, left_word) in larger.iter().enumerate() {
        meter.work(phase, Operation::Element)?;
        let left = *left_word;
        let right = if index < smaller.len() {
            meter.work(phase, Operation::Element)?;
            match smaller.get(index) {
                Some(&word) => word,
                None => return Err(ProofStop::Malformed),
            }
        } else {
            0
        };
        meter.work(phase, Operation::Sub)?;
        let (word, next) = left.borrowing_sub(right, borrow);
        meter.work(phase, Operation::Element)?;
        result.push(word);
        borrow = next;
    }
    if borrow {
        // 呼び出し側の大きさの比較が崩れている。切り詰めずに停止する。
        return Err(ProofStop::Malformed);
    }
    normalize(result, phase, meter)
}

/// 二つの大きさの大小。上位の語から比べ、最初に違う語で止まる。
fn compare_magnitude<S: ActionSink>(
    left: &[u32],
    right: &[u32],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Ordering, ProofStop> {
    let left_len = left.len();
    let right_len = right.len();
    if left_len != right_len {
        // 正規形では語の数が多い方が大きい。語を読まずに長さだけで決まる。
        return Ok(left_len.cmp(&right_len));
    }
    for index in (0..left_len).rev() {
        // 予算を確かめてから語を読む。両方の長さは等しいので `get` は失敗しない。
        meter.work(phase, Operation::Element)?;
        let left_word = match left.get(index) {
            Some(&word) => word,
            None => return Err(ProofStop::Malformed),
        };
        meter.work(phase, Operation::Element)?;
        let right_word = match right.get(index) {
            Some(&word) => word,
            None => return Err(ProofStop::Malformed),
        };
        meter.work(phase, Operation::CompareWord)?;
        match left_word.cmp(&right_word) {
            Ordering::Equal => {}
            Ordering::Less => return Ok(Ordering::Less),
            Ordering::Greater => return Ok(Ordering::Greater),
        }
    }
    Ok(Ordering::Equal)
}

/// 上位の 0 の語を取り除く。取り除くために読んだ語を数える。
fn normalize<S: ActionSink>(
    mut magnitude: Vec<u32>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<u32>, ProofStop> {
    loop {
        if magnitude.is_empty() {
            return Ok(magnitude);
        }
        meter.work(phase, Operation::Element)?;
        let Some(&last) = magnitude.last() else {
            return Ok(magnitude);
        };
        if last != 0 {
            return Ok(magnitude);
        }
        magnitude.pop();
    }
}

#[cfg(test)]
mod tests {
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::proof::steps::{Action, ActionLog, Cleanup, Operation, Ticket, with_meter};

    /// 算術の段。語の読み書きは入力の正規化の段として数える。
    const PHASE: Phase = Phase::Normalize;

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

    /// 一つの値の組で確かめた算術の結果。
    #[derive(Debug, PartialEq, Eq)]
    struct RowOutcome {
        round_trip: Option<i128>,
        negated: Option<i128>,
        sum: Option<i128>,
        difference: Option<i128>,
        product: Option<i128>,
        ordering: Ordering,
    }

    struct Row {
        name: &'static str,
        left: i128,
        right: i128,
    }

    /// 値の組ごとに、往復・負号・和・差・積・比較を `i128` の計算と比べる。
    /// `i128` に収まらない結果は `to_i128` の `Ok(None)` と一致しなければならない。
    #[test]
    fn matches_i128_where_it_fits() {
        let rows = [
            Row {
                name: "zero",
                left: 0,
                right: 0,
            },
            Row {
                name: "cancel",
                left: 1,
                right: -1,
            },
            Row {
                name: "word_carry",
                left: 0xffff_ffff,
                right: 1,
            },
            Row {
                name: "borrow_across_words",
                left: 0x1_0000_0000,
                right: -1,
            },
            Row {
                name: "add_overflows_the_storage",
                left: i128::MAX,
                right: 1,
            },
            Row {
                name: "negate_overflows_the_storage",
                left: i128::MIN,
                right: -1,
            },
            Row {
                name: "negative_product",
                left: -3_000_000_000,
                right: 4_000_000_007,
            },
            Row {
                name: "small_square",
                left: 0x7fff_ffff,
                right: 0x7fff_ffff,
            },
            Row {
                name: "u64_square_exceeds_the_storage",
                left: 0xffff_ffff_ffff_ffff,
                right: 0xffff_ffff_ffff_ffff,
            },
            // −2^100（4 語）と 2^50（2 語）。積は 2^150 で 4 語を超える。
            Row {
                name: "wide_negative",
                left: -1_267_650_600_228_229_401_496_703_205_376,
                right: 1_125_899_906_842_624,
            },
            Row {
                name: "zero_times_min",
                left: 0,
                right: i128::MIN,
            },
            // 2^64 と 1。差は 2 語にまたがり、符号は正のまま。
            Row {
                name: "subtract_across_words",
                left: 0x1_0000_0000_0000_0000,
                right: 1,
            },
            // 同じ符号で左が小さい差は、符号を反転する。
            Row {
                name: "negative_difference",
                left: 1,
                right: 0x1_0000_0000_0000_0000,
            },
            Row {
                name: "positive_difference_of_negatives",
                left: -1,
                right: -0x1_0000_0000_0000_0000,
            },
            // 符号が違う和で、右の符号が結果を決める。
            Row {
                name: "negative_sum",
                left: 3,
                right: -5,
            },
        ];

        for row in rows {
            let outcome = run_unlimited(|meter| {
                let left = WideInt::from_i128(row.left, PHASE, meter)?;
                let right = WideInt::from_i128(row.right, PHASE, meter)?;
                let round_trip = left.to_i128(PHASE, meter)?;
                let negated = left.neg(PHASE, meter)?.to_i128(PHASE, meter)?;
                let sum = left.add(&right, PHASE, meter)?.to_i128(PHASE, meter)?;
                let difference = left.sub(&right, PHASE, meter)?.to_i128(PHASE, meter)?;
                let product = left.mul(&right, PHASE, meter)?.to_i128(PHASE, meter)?;
                let ordering = left.compare(&right, PHASE, meter)?;
                Ok(RowOutcome {
                    round_trip,
                    negated,
                    sum,
                    difference,
                    product,
                    ordering,
                })
            });
            assert_eq!(outcome.round_trip, Some(row.left), "{}: 往復", row.name);
            assert_eq!(
                outcome.negated,
                row.left.checked_neg(),
                "{}: 負号",
                row.name
            );
            assert_eq!(
                outcome.sum,
                row.left.checked_add(row.right),
                "{}: 和",
                row.name
            );
            assert_eq!(
                outcome.difference,
                row.left.checked_sub(row.right),
                "{}: 差",
                row.name
            );
            assert_eq!(
                outcome.product,
                row.left.checked_mul(row.right),
                "{}: 積",
                row.name
            );
            assert_eq!(
                outcome.ordering,
                row.left.cmp(&row.right),
                "{}: 比較",
                row.name
            );
        }
    }

    /// `u64` の最大値どうしの積を正確に求め、符号付き 128 ビットの保存域に
    /// 収まらないことを確かめる。飽和や切り詰めがあれば語の列が変わる。
    ///
    /// Lean: `CoefficientModel.temporaryProduct (2^64−1) (2^64−1)` は数学の Int で
    /// `2^128 − 2^65 + 1` になる。保存の判定は `CoefficientModel.save 128` に当たる。
    /// 証明書の検査器ではなく `CoefficientModel.temporaryProduct` と比べる。
    #[test]
    fn u64_max_square_needs_more_than_128_bits() {
        let product = run_unlimited(|meter| {
            let max = WideInt::from_i128(i128::from(u64::MAX), PHASE, meter)?;
            max.mul(&max, PHASE, meter)
        });
        // 2^128 − 2^65 + 1 = 0xffff_ffff_ffff_fffe_0000_0000_0000_0001。
        // 下位の語から [1, 0, 0xffff_fffe, 0xffff_ffff] になる。
        assert_eq!(
            product.magnitude,
            vec![0x1, 0x0, 0xffff_fffe, 0xffff_ffff],
            "正確な積の語"
        );
        assert!(!product.is_negative(), "符号");
        assert!(!product.is_zero(), "0 ではない");
        assert_eq!(
            run_unlimited(|meter| product.to_i128(PHASE, meter)),
            None,
            "符号付き 128 ビットの保存域に収まらない"
        );
    }

    /// `ProofReplayExamples` の `decimal` の行（`Observation.decimal` の比較）を、
    /// 96 ビットの最大の係数と scale 28 の桁合わせで確かめる。
    ///
    /// Lean: `CoefficientModel.decimalAligned c s d t = (c*10^t, d*10^s)` と
    /// `decimal_compare`。この行は c = d = 2^96−1、s = 0、t = 28 で、左辺が大きい。
    /// 比べる入口は `CoefficientModel.decimalAligned` であり、証明書の検査器ではない。
    #[test]
    fn decimal_alignment_of_96_bit_coefficients() {
        // 2^96 − 1。Lean の `ProofReplayExamples` の `decimal` の行の係数。
        let coefficient: i128 = 79_228_162_514_264_337_593_543_950_335;
        let (aligned, ordering, reverse, fits) = run_unlimited(|meter| {
            let coefficient = WideInt::from_i128(coefficient, PHASE, meter)?;
            let aligned = coefficient.mul_pow10(28, PHASE, meter)?;
            let ordering = aligned.compare(&coefficient, PHASE, meter)?;
            let reverse = coefficient.compare(&aligned, PHASE, meter)?;
            let fits = aligned.to_i128(PHASE, meter)?;
            Ok((aligned, ordering, reverse, fits))
        });
        // (2^96 − 1) × 10^28 の正確な値。語は下位から。
        assert_eq!(
            aligned.magnitude,
            vec![
                0xf000_0000,
                0xc1da_fd9e,
                0xdfb0_31a1,
                0x0fff_ffff,
                0x3e25_0261,
                0x204f_ce5e,
            ],
            "桁合わせの正確な語"
        );
        assert_eq!(ordering, Ordering::Greater, "scale 0 の係数が大きい");
        assert_eq!(reverse, Ordering::Less, "逆の比較");
        assert_eq!(
            fits, None,
            "96 ビットの係数と scale 28 の桁合わせは保存幅を超える"
        );
    }

    /// 計上した操作の骨格。記録の接頭辞と期待の操作列を比べるために使う。
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Logged {
        Work(Operation),
        Create(Cleanup),
        Destroy(u64, Cleanup),
    }

    fn logged(action: &Action) -> Logged {
        match action {
            Action::Work { op, .. } => Logged::Work(*op),
            Action::Create(cleanup) => Logged::Create(*cleanup),
            Action::Destroy { id, cleanup } => Logged::Destroy(*id, *cleanup),
        }
    }

    /// 期待する操作の一つ。Create は Lean の `pending` に入れる番号も持つ。
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Expected {
        Work(Operation),
        Create(u64, Cleanup),
        Destroy(u64, Cleanup),
    }

    fn same_logged(recorded: Logged, expected: Expected) -> bool {
        match (recorded, expected) {
            (Logged::Work(op), Expected::Work(expected_op)) => op == expected_op,
            (Logged::Create(cleanup), Expected::Create(_, expected_cleanup)) => {
                cleanup == expected_cleanup
            }
            (Logged::Destroy(id, cleanup), Expected::Destroy(expected_id, expected_cleanup)) => {
                id == expected_id && cleanup == expected_cleanup
            }
            (Logged::Work(_), Expected::Create(..)) => false,
            (Logged::Work(_), Expected::Destroy(..)) => false,
            (Logged::Create(..), Expected::Work(_)) => false,
            (Logged::Create(..), Expected::Destroy(..)) => false,
            (Logged::Destroy(..), Expected::Work(_)) => false,
            (Logged::Destroy(..), Expected::Create(..)) => false,
        }
    }

    /// Lean の `StepAccounting.StepState` と `execute` の写し。
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct LeanState {
        limit: u64,
        used: u64,
        pending: Vec<(u64, Cleanup)>,
        next: u64,
    }

    impl LeanState {
        fn initial(limit: u64) -> Self {
            Self {
                limit,
                used: 0,
                pending: Vec::new(),
                next: 0,
            }
        }

        fn reserved(&self) -> u64 {
            u64::try_from(self.pending.len()).unwrap()
        }

        fn remaining(&self) -> u64 {
            self.limit - (self.used + self.reserved())
        }

        fn valid(&self) -> bool {
            if self.used + self.reserved() > self.limit {
                return false;
            }
            for (position, (id, _)) in self.pending.iter().enumerate() {
                if *id >= self.next {
                    return false;
                }
                let repeated = self
                    .pending
                    .iter()
                    .skip(position + 1)
                    .any(|(other, _)| other == id);
                if repeated {
                    return false;
                }
            }
            true
        }

        /// Lean の `stepAction` の写し。Create は使用数と予約を同時に確保する。
        fn step(&self, action: Expected) -> Result<Self, ProofStop> {
            match action {
                Expected::Work(_) => {
                    if self.used + self.reserved() < self.limit {
                        let mut next = self.clone();
                        next.used += 1;
                        Ok(next)
                    } else {
                        Err(ProofStop::StepsExhausted)
                    }
                }
                Expected::Create(id, cleanup) => {
                    if self.used + self.reserved() + 2 <= self.limit {
                        let mut next = self.clone();
                        next.used += 1;
                        next.pending.push((id, cleanup));
                        next.next = next.next.max(id + 1);
                        Ok(next)
                    } else {
                        Err(ProofStop::StepsExhausted)
                    }
                }
                Expected::Destroy(id, cleanup) => {
                    let found = self
                        .pending
                        .iter()
                        .position(|(ticket, kind)| *ticket == id && *kind == cleanup);
                    match found {
                        Some(position) => {
                            let mut next = self.clone();
                            next.pending.remove(position);
                            next.used += 1;
                            Ok(next)
                        }
                        None => Err(ProofStop::Malformed),
                    }
                }
            }
        }

        /// Lean の `execute` の写し。停止した接頭辞の状態と、停止した操作の位置を返す。
        fn execute(&self, actions: &[Expected]) -> (Self, usize, Option<ProofStop>) {
            let mut state = self.clone();
            for (index, action) in actions.iter().enumerate() {
                match state.step(*action) {
                    Ok(next) => state = next,
                    Err(reason) => return (state, index, Some(reason)),
                }
            }
            (state, actions.len(), None)
        }
    }

    /// 計上器を走らせる操作の列。値の番号は結果の並びの添字である。
    #[derive(Clone, Copy, Debug)]
    enum Op {
        Create,
        From(i128),
        Add(usize, usize),
        Sub(usize, usize),
        Mul(usize, usize),
        Neg(usize),
        MulPow10(usize, u32),
        Compare(usize, usize),
        Destroy,
    }

    const SCRIPT: [Op; 10] = [
        Op::Create,
        Op::From(3),
        Op::From(5),
        Op::Add(0, 1),
        Op::Mul(1, 2),
        Op::Neg(3),
        Op::Compare(2, 3),
        Op::MulPow10(0, 2),
        Op::Sub(2, 3),
        Op::Destroy,
    ];

    /// `SCRIPT` の各段が行う操作列。語の数え方はモジュールの説明のとおりに手で書く。
    ///
    /// 1. create: 予約付きの生成一つ。
    /// 2. from 3: 語の生成一つ。3. from 5: 同じ。
    /// 4. 3+5: 左の語の読取り、右の語の読取り、Add、結果の語の生成。
    /// 5. 5×8: 結果の領域の長さ（2 語）の生成を確保の前に数え、左の語の読取り、
    ///    （右の語の読取り、結果の語の読取り、Mul、Add、Add、語の生成）が 1 組、
    ///    上位の 0 を確かめる読取りが 2 回。
    /// 6. −40: 語の読取りと生成。
    /// 7. 8 と 40 の比較: 両方の語の読取りと CompareWord。
    /// 8. 3×10^2: 3 の複製（読取りと生成）、10 の生成、3×10 と 30×10 の積
    ///    （それぞれ、結果の領域の長さ（2 語）の生成と 5 の 9 操作と同じ形）。
    /// 9. 8−40: 大きさの比較（3）、40−8（4）、上位の 0 を確かめる読取り（1）。
    /// 10. destroy: 予約の破棄一つ。
    const EXPECTED: [&[Expected]; 10] = [
        &[Expected::Create(0, Cleanup::Handle)],
        &[Expected::Work(Operation::Element)],
        &[Expected::Work(Operation::Element)],
        &[
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Add),
            Expected::Work(Operation::Element),
        ],
        // 結果の領域の長さ（2 語）を確保の前に数え、左の語、右の語、結果の語の
        // 読取り、Mul、Add、Add、結果の語の生成、上位の 0 の読取り二回を数える。
        &[
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Mul),
            Expected::Work(Operation::Add),
            Expected::Work(Operation::Add),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
        ],
        &[
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
        ],
        &[
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::CompareWord),
        ],
        // 3 の複製（読取りと生成）、10 の生成、3×10 と 30×10 の積。
        // 各積は、結果の領域の長さ（2 語）を確保の前に数え、左の語、右の語、
        // 結果の語の読取り、Mul、Add、Add、結果の語の生成、上位の 0 の読取り二回を数える。
        &[
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Mul),
            Expected::Work(Operation::Add),
            Expected::Work(Operation::Add),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Mul),
            Expected::Work(Operation::Add),
            Expected::Work(Operation::Add),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
        ],
        // 8 と 40 の比較、40−8、上位の 0 の読取り。
        &[
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::CompareWord),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Sub),
            Expected::Work(Operation::Element),
            Expected::Work(Operation::Element),
        ],
        &[Expected::Destroy(0, Cleanup::Handle)],
    ];

    fn expected_actions() -> Vec<Expected> {
        EXPECTED
            .iter()
            .flat_map(|step| step.iter().copied())
            .collect()
    }

    /// 停止した操作を含む段の番号。
    fn step_of(consumed: usize) -> Option<usize> {
        let mut start = 0;
        for (index, step) in EXPECTED.iter().enumerate() {
            let end = start + step.len();
            if consumed < end {
                return Some(index);
            }
            start = end;
        }
        None
    }

    fn produces_value(op: Op) -> bool {
        matches!(
            op,
            Op::From(_)
                | Op::Add(_, _)
                | Op::Sub(_, _)
                | Op::Mul(_, _)
                | Op::Neg(_)
                | Op::MulPow10(_, _)
        )
    }

    /// 操作の列を順に走らせ、成功した結果と、停止した段と理由を返す。
    fn run_script<S: ActionSink>(
        meter: &mut StepMeter<'_, S>,
    ) -> (Vec<WideInt>, Option<(usize, ProofStop)>) {
        let mut values: Vec<WideInt> = Vec::new();
        let mut ticket: Option<Ticket<'_>> = None;
        for (index, op) in SCRIPT.iter().enumerate() {
            let step: Result<(), ProofStop> = match *op {
                Op::Create => meter.create(Cleanup::Handle).map(|created| {
                    ticket = Some(created);
                }),
                Op::From(value) => {
                    WideInt::from_i128(value, PHASE, meter).map(|value| values.push(value))
                }
                Op::Add(left, right) => {
                    let computed = match (values.get(left), values.get(right)) {
                        (Some(left), Some(right)) => WideInt::add(left, right, PHASE, meter),
                        (None, _) => Err(ProofStop::Malformed),
                        (_, None) => Err(ProofStop::Malformed),
                    };
                    computed.map(|value| values.push(value))
                }
                Op::Sub(left, right) => {
                    let computed = match (values.get(left), values.get(right)) {
                        (Some(left), Some(right)) => WideInt::sub(left, right, PHASE, meter),
                        (None, _) => Err(ProofStop::Malformed),
                        (_, None) => Err(ProofStop::Malformed),
                    };
                    computed.map(|value| values.push(value))
                }
                Op::Mul(left, right) => {
                    let computed = match (values.get(left), values.get(right)) {
                        (Some(left), Some(right)) => WideInt::mul(left, right, PHASE, meter),
                        (None, _) => Err(ProofStop::Malformed),
                        (_, None) => Err(ProofStop::Malformed),
                    };
                    computed.map(|value| values.push(value))
                }
                Op::Neg(value) => {
                    let computed = match values.get(value) {
                        Some(value) => WideInt::neg(value, PHASE, meter),
                        None => Err(ProofStop::Malformed),
                    };
                    computed.map(|value| values.push(value))
                }
                Op::MulPow10(value, exponent) => {
                    let computed = match values.get(value) {
                        Some(value) => WideInt::mul_pow10(value, exponent, PHASE, meter),
                        None => Err(ProofStop::Malformed),
                    };
                    computed.map(|value| values.push(value))
                }
                Op::Compare(left, right) => match (values.get(left), values.get(right)) {
                    (Some(left), Some(right)) => {
                        WideInt::compare(left, right, PHASE, meter).map(|_| ())
                    }
                    (None, _) => Err(ProofStop::Malformed),
                    (_, None) => Err(ProofStop::Malformed),
                },
                Op::Destroy => match ticket.take() {
                    Some(ticket) => meter.destroy(ticket),
                    None => Err(ProofStop::Malformed),
                },
            };
            if let Err(reason) = step {
                return (values, Some((index, reason)));
            }
        }
        (values, None)
    }

    /// 上限を一つずつ増やして同じ操作列を走らせ、各回の使用数・予約の状態・停止した
    /// 接頭辞が Lean の `execute` と同じであることを確かめる。
    #[test]
    fn stops_before_the_operation_when_steps_run_out() {
        let expected = expected_actions();
        let total = u64::try_from(expected.len()).unwrap();
        assert_eq!(total, 57, "手で決めた操作列の長さ");

        for limit in 0..=total {
            let ((values, stopped, inside), final_usage, log) =
                with_meter(limit, ActionLog::default(), |meter| {
                    let (values, stopped) = run_script(meter);
                    let inside = meter.usage();
                    (values, stopped, inside)
                });

            let (state, consumed, expected_stop) = LeanState::initial(limit).execute(&expected);
            assert!(state.valid(), "{limit}: Lean の状態の妥当性");
            assert_eq!(inside.limit, limit, "{limit}: 上限");
            assert!(
                inside.used + inside.reserved <= limit,
                "{limit}: 使用数＋予約数が上限以下"
            );
            assert_eq!(inside.used, state.used, "{limit}: 使用数");
            assert_eq!(inside.reserved, state.reserved(), "{limit}: 予約数");
            assert_eq!(
                inside.limit - inside.used - inside.reserved,
                state.remaining(),
                "{limit}: 残り"
            );
            assert_eq!(
                stopped.map(|(_, reason)| reason),
                expected_stop,
                "{limit}: 停止の理由"
            );

            // 停止した接頭辞の記録は、Lean の `execute` が消費した操作列の接頭辞と一致する。
            let mid_len = usize::try_from(inside.used).unwrap();
            assert_eq!(mid_len, consumed, "{limit}: 成功した操作の数");
            assert_eq!(
                log.actions.len(),
                mid_len + usize::try_from(inside.reserved).unwrap(),
                "{limit}: 記録と終わりの破棄"
            );
            let prefix = log.actions.get(..mid_len).unwrap();
            for (recorded, expected_action) in prefix.iter().zip(expected.iter()) {
                assert!(
                    same_logged(logged(recorded), *expected_action),
                    "{limit}: 操作列の接頭辞 {recorded:?} と {expected_action:?}"
                );
            }

            // 停止した演算の結果を返さない。値を作る段だけが結果を残す。
            match stopped {
                Some((index, reason)) => {
                    assert_eq!(Some(reason), expected_stop, "{limit}: 停止の理由");
                    assert_eq!(Some(index), step_of(consumed), "{limit}: 停止した段");
                    let produced = SCRIPT
                        .iter()
                        .take(index)
                        .filter(|op| produces_value(**op))
                        .count();
                    assert_eq!(
                        values.len(),
                        produced,
                        "{limit}: 停止した段の結果を返さない"
                    );
                }
                None => {
                    assert_eq!(expected_stop, None, "{limit}: 停止しない");
                    assert_eq!(consumed, expected.len(), "{limit}: 全ての操作");
                    let produced = SCRIPT.iter().filter(|op| produces_value(**op)).count();
                    assert_eq!(values.len(), produced, "{limit}: 全ての結果");
                }
            }

            // 終わりの破棄の後は予約が残らず、破棄の使用数が加わる。
            assert_eq!(final_usage.reserved, 0, "{limit}: 終わりの予約数");
            assert_eq!(
                final_usage.used,
                inside.used + inside.reserved,
                "{limit}: 終わりの使用数"
            );

            // create は使用数＋予約数＋2 を要する。上限 1 では残り 1 で止まり、
            // 使用数は上限より 1 小さい（予約は無いので残りは 1 のまま）。
            if limit == 1 {
                assert_eq!(stopped.map(|(index, _)| index), Some(0), "上限 1 の停止");
                assert_eq!(inside.used, limit - 1, "上限 1 で create は残り 2 を要する");
                assert_eq!(
                    inside.limit - inside.used - inside.reserved,
                    1,
                    "上限 1 の停止の時点の残り"
                );
            }
        }

        // 0 × 10^u32::MAX の行。0 は語を持たないので複製も数えず、指数の回数だけ
        // `mul` の呼び出しを繰り返さない。小さな上限でも終わり、使用数は指数に
        // 依らない（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
        for exponent in [0_u32, 1, 100, u32::MAX] {
            let (value, usage, _log) = with_meter(10, ActionLog::default(), |meter| {
                WideInt::zero().mul_pow10(exponent, PHASE, meter)
            });
            match value {
                Ok(value) => assert!(value.is_zero(), "{exponent}: 0 のまま"),
                Err(stop) => panic!("{exponent}: 小さな上限で止まった: {stop:?}"),
            }
            assert_eq!(usage.limit, 10, "{exponent}: 上限");
            assert_eq!(usage.used, 0, "{exponent}: 使用数が指数に依らない");
            assert_eq!(usage.reserved, 0, "{exponent}: 終わりの予約数");
        }
    }
}
