//! 有理数の厳密な計算と、線形式の系からの後ろ向きの代入
//! （設計書 01-12「Core calculus formalization with refinements」）。
//!
//! Fourier–Motzkin の消去が矛盾を見つけなかった枝には、有理数の解が存在する。
//! 整数の分枝は、その解の小数の鍵を切断点で分ける。このモジュールは、消去の段で
//! 消した鍵を後ろから順に選び直し、解を一つ作る。値は `i128` の分子と正の分母を
//! 持つ既約の有理数で表し、浮動小数点を使わない。
//!
//! 消去は `fm` が一度だけ行い、その段の記録をここへ渡す。同じ消去を解の選択の
//! ためにもう一度行わない。記録の式と段の並びから、消した鍵を後ろから選ぶ。
//!
//! 後ろ向きの代入は、鍵 `k` より後ろの鍵の値を先に決め、鍵 `k` を含む消去の段の
//! 事実から `k` の下端と上端を有理数で求める。両側があれば下端の最大を選び、
//! 片側だけならその側の端から 1 だけ外へ取る。下端の最大が上端の最小を越える
//! ことは、消去が次の段の式を作っているので起きない。越えたなら内部の不具合で
//! ある。
//!
//! 分数の比較は分母を払う乗算で行い、乗算・加算・減算・除算・負号は
//! `proof::coefficient` の固定幅の演算として数える。保存幅 `i128` の外へ出た
//! 乗算は、受理の側の値で埋めずに `ProofStop::CoefficientRepresentation` で
//! 止める（設計書 01-12「Refinement coefficients and primitive-operation accounting」の係数の表現外。steps の
//! 超過と混ぜない）。
//! 最大公約数による約分も、剰余と割り算を一操作ずつ数える。

use std::cmp::Ordering;

use super::super::coefficient::{Binary, CoefficientFailure, binary, neg};
use super::super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::fm::Elimination;
use super::integer;

/// 既約の有理数。分母は 1 以上である。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Rational {
    /// 分子。負にもなる。
    numerator: i128,
    /// 分母。1 以上。
    denominator: i128,
}

impl Rational {
    /// 整数 `value` の有理数。
    pub(super) fn integer(value: i128) -> Self {
        Self {
            numerator: value,
            denominator: 1,
        }
    }

    /// 整数ならその値。小数なら `None`。
    pub(super) fn to_integer(self) -> Option<i128> {
        if self.denominator == 1 {
            Some(self.numerator)
        } else {
            None
        }
    }

    /// 足し算。分母を払う乗算と加算を数える。
    pub(super) fn add<S: ActionSink>(
        self,
        other: Self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Self, ProofStop> {
        let left = multiply(self.numerator, other.denominator, phase, meter)?;
        let right = multiply(other.numerator, self.denominator, phase, meter)?;
        let numerator = add_words(left, right, phase, meter)?;
        let denominator = multiply(self.denominator, other.denominator, phase, meter)?;
        normalized(numerator, denominator, phase, meter)
    }

    /// 引き算。分母を払う乗算と減算を数える。
    pub(super) fn sub<S: ActionSink>(
        self,
        other: Self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Self, ProofStop> {
        let left = multiply(self.numerator, other.denominator, phase, meter)?;
        let right = multiply(other.numerator, self.denominator, phase, meter)?;
        let numerator = subtract_words(left, right, phase, meter)?;
        let denominator = multiply(self.denominator, other.denominator, phase, meter)?;
        normalized(numerator, denominator, phase, meter)
    }

    /// 掛け算。
    pub(super) fn mul<S: ActionSink>(
        self,
        other: Self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Self, ProofStop> {
        let numerator = multiply(self.numerator, other.numerator, phase, meter)?;
        let denominator = multiply(self.denominator, other.denominator, phase, meter)?;
        normalized(numerator, denominator, phase, meter)
    }

    /// 割り算。割る数の分子が 0 なら内部の不具合として止める。
    pub(super) fn div<S: ActionSink>(
        self,
        other: Self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Self, ProofStop> {
        meter.work(phase, Operation::CompareWord)?;
        if other.numerator == 0 {
            return Err(ProofStop::Malformed);
        }
        let numerator = multiply(self.numerator, other.denominator, phase, meter)?;
        let denominator = multiply(self.denominator, other.numerator, phase, meter)?;
        normalized(numerator, denominator, phase, meter)
    }

    /// 順序。分母を払う乗算二回と語の比較で決める。
    pub(super) fn compare<S: ActionSink>(
        self,
        other: Self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Ordering, ProofStop> {
        let left = multiply(self.numerator, other.denominator, phase, meter)?;
        let right = multiply(other.numerator, self.denominator, phase, meter)?;
        meter.work(phase, Operation::CompareWord)?;
        Ok(left.cmp(&right))
    }

    /// 負の無限大の向きの床。分母が正なのでユークリッド除算の商と同じである。
    pub(super) fn floor<S: ActionSink>(
        self,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<i128, ProofStop> {
        meter.work(phase, Operation::Divide)?;
        self.numerator
            .checked_div_euclid(self.denominator)
            .ok_or(ProofStop::Malformed)
    }
}

/// 消去の記録から有理数の解を一つ選ぶ。
///
/// 記録の最後の式が全ての係数 0 で上端が非負であることを確かめてから、段の並びを
/// 後ろ向きに辿って値を決める。記録が壊れていれば `ProofStop::Malformed` で止める。
pub(super) fn solve<S: ActionSink>(
    width: u32,
    elimination: &Elimination,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<Vec<Rational>>, ProofStop> {
    let width_usize = usize::try_from(width).map_err(|_| ProofStop::Malformed)?;
    // 全ての鍵を消した後に残った式は、全ての係数が 0 で上端が非負であるはずだ。
    // 係数が残るか上端が負なら、消去の記録と食い違っている。
    for row_index in elimination.current() {
        meter.work(phase, Operation::Node)?;
        let Some((coefficients, bound)) = elimination.row(*row_index) else {
            return Err(ProofStop::Malformed);
        };
        for coefficient in coefficients {
            meter.work(phase, Operation::CompareWord)?;
            if *coefficient != 0 {
                return Err(ProofStop::Malformed);
            }
        }
        meter.work(phase, Operation::CompareWord)?;
        if bound < 0 {
            return Err(ProofStop::Malformed);
        }
    }
    let mut values: Vec<Rational> = Vec::new();
    back_substitute(&mut values, width_usize, elimination, phase, meter)?;
    Ok(Some(values))
}

/// 消した鍵の値を後ろから順に選び、`values` へ書き込む。
///
/// `values` は呼ぶ側が持ち、空で渡す。途中で止まった場合も、書き換えた範囲を
/// 呼ぶ側が観察できるようにするためである。
pub(super) fn back_substitute<S: ActionSink>(
    values: &mut Vec<Rational>,
    width_usize: usize,
    elimination: &Elimination,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    for _ in 0..width_usize {
        meter.work(phase, Operation::Element)?;
        values.push(Rational::integer(0));
    }
    let stages = elimination.stages();
    if !elimination.optimized() {
        // 改善を使わない照会は、基準どおり鍵の位置の逆順に選び、後に置いた
        // 全ての鍵の係数を数える。
        let mut key = width_usize;
        while key > 0 {
            key = key.checked_sub(1).ok_or(ProofStop::Malformed)?;
            let stage = stages.get(key).ok_or(ProofStop::Malformed)?;
            let mut lower: Option<Rational> = None;
            let mut upper: Option<Rational> = None;
            for row_index in stage {
                meter.work(phase, Operation::Node)?;
                let Some((coefficients, bound)) = elimination.row(*row_index) else {
                    return Err(ProofStop::Malformed);
                };
                let coefficient = *coefficients.get(key).ok_or(ProofStop::Malformed)?;
                meter.work(phase, Operation::CompareWord)?;
                if coefficient == 0 {
                    continue;
                }
                let mut rest = Rational::integer(0);
                let start = key.checked_add(1).ok_or(ProofStop::Malformed)?;
                for index in start..width_usize {
                    let later = *coefficients.get(index).ok_or(ProofStop::Malformed)?;
                    meter.work(phase, Operation::CompareWord)?;
                    if later == 0 {
                        continue;
                    }
                    let value = *values.get(index).ok_or(ProofStop::Malformed)?;
                    let scaled = value.mul(Rational::integer(later), phase, meter)?;
                    rest = rest.add(scaled, phase, meter)?;
                }
                let bound = Rational::integer(bound);
                let candidate = bound.sub(rest, phase, meter)?.div(
                    Rational::integer(coefficient),
                    phase,
                    meter,
                )?;
                if coefficient > 0 {
                    match upper {
                        None => upper = Some(candidate),
                        Some(current) => {
                            if candidate.compare(current, phase, meter)? == Ordering::Less {
                                upper = Some(candidate);
                            }
                        }
                    }
                } else {
                    match lower {
                        None => lower = Some(candidate),
                        Some(current) => {
                            if candidate.compare(current, phase, meter)? == Ordering::Greater {
                                lower = Some(candidate);
                            }
                        }
                    }
                }
            }
            let chosen = match (lower, upper) {
                (Some(low), Some(high)) => {
                    if low.compare(high, phase, meter)? == Ordering::Greater {
                        return Err(ProofStop::Malformed);
                    }
                    low
                }
                (Some(low), None) => low.add(Rational::integer(1), phase, meter)?,
                (None, Some(high)) => high.sub(Rational::integer(1), phase, meter)?,
                (None, None) => Rational::integer(0),
            };
            let slot = values.get_mut(key).ok_or(ProofStop::Malformed)?;
            meter.work(phase, Operation::Element)?;
            *slot = chosen;
        }
        return Ok(());
    }
    // 消去した順の逆順に値を選ぶ。式の中の、後に消した鍵の係数だけが
    // 既に選んだ値に掛かる（先に消した鍵の係数はその段の式で 0 である）。
    let order = elimination.order();
    for (position, &key_u32) in order.iter().enumerate().rev() {
        let key = usize::try_from(key_u32).map_err(|_| ProofStop::Malformed)?;
        let stage = stages.get(key).ok_or(ProofStop::Malformed)?;
        let mut lower: Option<Rational> = None;
        let mut upper: Option<Rational> = None;
        for row_index in stage {
            meter.work(phase, Operation::Node)?;
            let Some((coefficients, bound)) = elimination.row(*row_index) else {
                return Err(ProofStop::Malformed);
            };
            let coefficient = *coefficients.get(key).ok_or(ProofStop::Malformed)?;
            meter.work(phase, Operation::CompareWord)?;
            if coefficient == 0 {
                continue;
            }
            let mut rest = Rational::integer(0);
            let start = position.checked_add(1).ok_or(ProofStop::Malformed)?;
            let later_keys = order.get(start..).ok_or(ProofStop::Malformed)?;
            for &later_u32 in later_keys {
                let index = usize::try_from(later_u32).map_err(|_| ProofStop::Malformed)?;
                let later = *coefficients.get(index).ok_or(ProofStop::Malformed)?;
                meter.work(phase, Operation::CompareWord)?;
                if later == 0 {
                    continue;
                }
                let value = *values.get(index).ok_or(ProofStop::Malformed)?;
                let scaled = value.mul(Rational::integer(later), phase, meter)?;
                rest = rest.add(scaled, phase, meter)?;
            }
            let bound = Rational::integer(bound);
            let candidate =
                bound
                    .sub(rest, phase, meter)?
                    .div(Rational::integer(coefficient), phase, meter)?;
            if coefficient > 0 {
                match upper {
                    None => upper = Some(candidate),
                    Some(current) => {
                        if candidate.compare(current, phase, meter)? == Ordering::Less {
                            upper = Some(candidate);
                        }
                    }
                }
            } else {
                match lower {
                    None => lower = Some(candidate),
                    Some(current) => {
                        if candidate.compare(current, phase, meter)? == Ordering::Greater {
                            lower = Some(candidate);
                        }
                    }
                }
            }
        }
        let chosen = match (lower, upper) {
            (Some(low), Some(high)) => {
                if low.compare(high, phase, meter)? == Ordering::Greater {
                    return Err(ProofStop::Malformed);
                }
                low
            }
            (Some(low), None) => low.add(Rational::integer(1), phase, meter)?,
            (None, Some(high)) => high.sub(Rational::integer(1), phase, meter)?,
            (None, None) => Rational::integer(0),
        };
        let slot = values.get_mut(key).ok_or(ProofStop::Malformed)?;
        // 選んだ値を写す操作を、書き換えの直前に数える。上限が尽きたら値を
        // 変えない（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
        meter.work(phase, Operation::Element)?;
        *slot = chosen;
    }
    Ok(())
}

/// 分子と分母を既約にし、分母を正にそろえる。
fn normalized<S: ActionSink>(
    numerator: i128,
    denominator: i128,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Rational, ProofStop> {
    meter.work(phase, Operation::CompareWord)?;
    if denominator == 0 {
        return Err(ProofStop::Malformed);
    }
    meter.work(phase, Operation::CompareWord)?;
    if numerator == 0 {
        return Ok(Rational {
            numerator: 0,
            denominator: 1,
        });
    }
    let mut top = numerator;
    let mut bottom = denominator;
    meter.work(phase, Operation::CompareWord)?;
    if bottom < 0 {
        top = represented(neg(top, phase, meter)?)?;
        bottom = represented(neg(bottom, phase, meter)?)?;
    }
    let bottom_magnitude = u128::try_from(bottom).map_err(|_| ProofStop::Malformed)?;
    let divisor = integer::gcd_with(top.unsigned_abs(), bottom_magnitude, phase, meter)?;
    let divisor = i128::try_from(divisor).map_err(|_| ProofStop::Malformed)?;
    meter.work(phase, Operation::CompareWord)?;
    if divisor > 1 {
        top = divide_exact(top, divisor, phase, meter)?;
        bottom = divide_exact(bottom, divisor, phase, meter)?;
    }
    Ok(Rational {
        numerator: top,
        denominator: bottom,
    })
}

/// 保存幅の乗算。あふれは係数の表現外として止める。
fn multiply<S: ActionSink>(
    left: i128,
    right: i128,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<i128, ProofStop> {
    represented(binary(Binary::Mul, left, right, phase, meter)?)
}

/// 保存幅の加算。あふれは係数の表現外として止める。
fn add_words<S: ActionSink>(
    left: i128,
    right: i128,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<i128, ProofStop> {
    represented(binary(Binary::Add, left, right, phase, meter)?)
}

/// 保存幅の減算。あふれは係数の表現外として止める。
fn subtract_words<S: ActionSink>(
    left: i128,
    right: i128,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<i128, ProofStop> {
    represented(binary(Binary::Sub, left, right, phase, meter)?)
}

/// 固定幅の演算の失敗を、証明の停止の理由へ写す。
fn represented(result: Result<i128, CoefficientFailure>) -> Result<i128, ProofStop> {
    match result {
        Ok(value) => Ok(value),
        Err(CoefficientFailure::NotRepresented) => Err(ProofStop::CoefficientRepresentation),
        Err(CoefficientFailure::ZeroDivisor) => Err(ProofStop::Malformed),
    }
}

/// 割り切れることを確かめながら、固定幅で割る。
fn divide_exact<S: ActionSink>(
    value: i128,
    divisor: i128,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<i128, ProofStop> {
    meter.work(phase, Operation::Divide)?;
    let quotient = value.checked_div(divisor).ok_or(ProofStop::Malformed)?;
    meter.work(phase, Operation::Divide)?;
    let remainder = value.checked_rem(divisor).ok_or(ProofStop::Malformed)?;
    meter.work(phase, Operation::CompareWord)?;
    if remainder != 0 {
        return Err(ProofStop::Malformed);
    }
    Ok(quotient)
}
