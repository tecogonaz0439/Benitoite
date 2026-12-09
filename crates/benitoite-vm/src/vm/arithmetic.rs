//! VM 命令と組み込み関数が共有する算術の失敗条件（設計書 01-04「Integer」「Decimal (first release)」）。

use crate::runtime::{RuntimeError, Stop};

/// 整数の商。VM の DIVI と参照インタプリタで規則を揃える（設計書 01-04「Integer」）。
#[inline]
pub fn int_divide(a: i64, b: i64) -> Result<i64, Stop> {
    if b == 0 {
        return Err(Stop::Runtime(RuntimeError::DivisionByZero));
    }
    a.checked_div(b)
        .ok_or(Stop::Runtime(RuntimeError::IntegerOverflow))
}

/// 商が表せない MIN mod -1 も剰余は 0 になる（設計書 01-04「Integer」）。
#[inline]
pub fn int_modulo(a: i64, b: i64) -> Result<i64, Stop> {
    if b == 0 {
        return Err(Stop::Runtime(RuntimeError::DivisionByZero));
    }
    Ok(a.checked_rem(b).unwrap_or(0))
}

/// Decimal の命令と組み込みの関数で、停止理由を揃える（設計書 01-04「Decimal (first release)」）。
#[inline]
pub fn decimal_error(error: benitoite_core::base::decimal::DecimalError) -> Stop {
    match error {
        benitoite_core::base::decimal::DecimalError::Overflow => {
            Stop::Runtime(RuntimeError::DecimalOverflow)
        }
        benitoite_core::base::decimal::DecimalError::DivisionByZero => {
            Stop::Runtime(RuntimeError::DivisionByZero)
        }
        benitoite_core::base::decimal::DecimalError::InvalidPlaces => {
            Stop::Internal("unexpected Decimal rounding places".into())
        }
    }
}
