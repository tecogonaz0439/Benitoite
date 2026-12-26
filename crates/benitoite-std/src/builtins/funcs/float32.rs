//! 単精度の変換と標準関数を、型付きの呼び出しで実行する。
//! （設計書 01-04「Type conversions」、02-08「Calling built-in functions」）。

use benitoite_vm::runtime::heap::Value;
use benitoite_vm::vm::builtin_iface::{BuiltinDecl, builtin};

builtin! {
    /// 最近接偶数丸めで縮小し、有限値が無限大になった場合だけ None を返す。
    name = "Float32.fromFloat",
    pure fn from_float(ctx, n: f64) -> Value<'e> {
        // 縮小の丸めを行い、範囲を外れた有限値は結果の検査で拒否する。
        // 元からの特殊値と、零へ丸められた値の符号は保持する。
        // `as` は最近接偶数丸めのために使う（設計書 01-04「Type conversions」）。
        let narrowed = n as f32;
        let value = (!n.is_finite() || narrowed.is_finite()).then_some(Value::Float32(narrowed));
        super::option(&mut ctx, value)
    }
}

builtin! {
    /// 有限値と零の符号を正確に保って拡大する。
    name = "Float32.toFloat",
    pure fn to_float(ctx, n: f32) -> f64 {
        let _ = ctx;
        Ok(f64::from(n))
    }
}

builtin! {
    /// Float と同じ十進の字句を直接単精度で読み、有限値だけを返す。
    name = "Float32.parse",
    pure fn parse(ctx, s: &'c str) -> Value<'e> {
        let parsed = super::decimal_float(s)
            .then(|| s.parse::<f32>().ok())
            .flatten()
            .filter(|v| v.is_finite());
        super::option(&mut ctx, parsed.map(Value::Float32))
    }
}

builtin! {
    /// 零へ切り捨て、Integer の範囲外と特殊値には None を返す。
    name = "Float32.truncate",
    pure fn truncate(ctx, n: f32) -> Value<'e> {
        let n = n.trunc();
        let value = if n.is_finite()
            && (-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&n)
        {
            // 上限を含めない検査によって、切り捨てた整数が i64 に収まる。
            Some(Value::Int(n as i64))
        } else {
            None
        };
        super::option(&mut ctx, value)
    }
}

builtin! {
    /// NaN かを返す。
    name = "Float32.isNaN",
    pure fn is_na_n(ctx, n: f32) -> bool {
        let _ = ctx;
        Ok(n.is_nan())
    }
}

builtin! {
    /// 正負の無限大かを返す。
    name = "Float32.isInfinite",
    pure fn is_infinite(ctx, n: f32) -> bool {
        let _ = ctx;
        Ok(n.is_infinite())
    }
}

builtin! {
    /// 符号を正にする。
    name = "Float32.absolute",
    pure fn absolute(ctx, n: f32) -> f32 {
        let _ = ctx;
        Ok(n.abs())
    }
}

builtin! {
    /// 負の無限大へ切り捨てる。
    name = "Float32.floor",
    pure fn floor(ctx, n: f32) -> f32 {
        let _ = ctx;
        Ok(n.floor())
    }
}

builtin! {
    /// 正の無限大へ切り上げる。
    name = "Float32.ceiling",
    pure fn ceiling(ctx, n: f32) -> f32 {
        let _ = ctx;
        Ok(n.ceil())
    }
}

builtin! {
    /// 最近接の整数へ丸め、半分なら零から遠い側へ丸める。
    name = "Float32.round",
    pure fn round(ctx, n: f32) -> f32 {
        let _ = ctx;
        Ok(n.round())
    }
}

builtin! {
    /// 単精度の平方根を返し、負値なら NaN を返す。
    name = "Float32.squareRoot",
    pure fn square_root(ctx, n: f32) -> f32 {
        let _ = ctx;
        Ok(n.sqrt())
    }
}

builtin! {
    /// `Float32.isFinite` の本体。
    name = "Float32.isFinite",
    pure fn is_finite(ctx, n: f32) -> bool {
        let _ = ctx;
        Ok(n.is_finite())
    }
}

builtin! {
    /// `Float32.isPositiveInfinity` の本体。
    name = "Float32.isPositiveInfinity",
    pure fn is_positive_infinity(ctx, n: f32) -> bool {
        let _ = ctx;
        Ok(n == f32::INFINITY)
    }
}

builtin! {
    /// `Float32.isNegativeInfinity` の本体。
    name = "Float32.isNegativeInfinity",
    pure fn is_negative_infinity(ctx, n: f32) -> bool {
        let _ = ctx;
        Ok(n == f32::NEG_INFINITY)
    }
}

builtin! {
    /// `Float32.isPositiveZero` の本体。
    name = "Float32.isPositiveZero",
    pure fn is_positive_zero(ctx, n: f32) -> bool {
        let _ = ctx;
        Ok(n.to_bits() == 0)
    }
}

builtin! {
    /// `Float32.isNegativeZero` の本体。
    name = "Float32.isNegativeZero",
    pure fn is_negative_zero(ctx, n: f32) -> bool {
        let _ = ctx;
        Ok(n.to_bits() == (-0.0f32).to_bits())
    }
}

/// 既存の番号を保つため、全体の登録表の末尾へ置く。
pub(crate) const DECLS: &[BuiltinDecl] = &[
    from_float::DECL,
    to_float::DECL,
    parse::DECL,
    truncate::DECL,
    is_na_n::DECL,
    is_infinite::DECL,
    absolute::DECL,
    floor::DECL,
    ceiling::DECL,
    round::DECL,
    square_root::DECL,
    is_finite::DECL,
    is_positive_infinity::DECL,
    is_negative_infinity::DECL,
    is_positive_zero::DECL,
    is_negative_zero::DECL,
];

#[cfg(test)]
mod tests {
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」）。
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::builtins::funcs::operators::tests::direct;
    use benitoite_vm::runtime::heap::{Heap, HeapConfig};

    #[test]
    fn classification_follows_ieee_class() {
        Heap::new(HeapConfig::default()).epoch(|ctx| {
            let rows = [
                // Lean: PredicateResponse.FloatTest.test / ieeeClass。
                (0.0, [true, false, false, false, true, false]),
                // Lean: PredicateResponse.FloatTest.test / ieeeClass。
                (-0.0, [true, false, false, false, false, true]),
                // Lean: PredicateResponse.FloatTest.test / ieeeClass。
                (f32::INFINITY, [false, true, true, false, false, false]),
                // Lean: PredicateResponse.FloatTest.test / ieeeClass。
                (f32::NEG_INFINITY, [false, true, false, true, false, false]),
                // Lean: PredicateResponse.FloatTest.test / ieeeClass。
                (f32::NAN, [false, false, false, false, false, false]),
                // Lean: PredicateResponse.FloatTest.test / ieeeClass。
                (
                    f32::from_bits(0xff80_0001),
                    [false, false, false, false, false, false],
                ),
                // Lean: PredicateResponse.FloatTest.test / ieeeClass。
                (f32::from_bits(1), [true, false, false, false, false, false]),
                // Lean: PredicateResponse.FloatTest.test / ieeeClass。
                (f32::MAX, [true, false, false, false, false, false]),
            ];
            for (value, expected) in rows {
                let actual = [
                    direct!(ctx, is_finite, value).unwrap(),
                    direct!(ctx, is_infinite, value).unwrap(),
                    direct!(ctx, is_positive_infinity, value).unwrap(),
                    direct!(ctx, is_negative_infinity, value).unwrap(),
                    direct!(ctx, is_positive_zero, value).unwrap(),
                    direct!(ctx, is_negative_zero, value).unwrap(),
                ];
                assert_eq!(actual, expected, "bits: {:x}", value.to_bits());
            }
        });
    }
}
