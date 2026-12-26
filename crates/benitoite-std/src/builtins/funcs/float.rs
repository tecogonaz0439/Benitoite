//! 浮動小数の変換と演算（設計書 01-04「Float」「Type conversions」、03-06「Float」）。
//! 名前・権限・引数の数は標準ライブラリのソースの宣言と一致させる
//! （設計書 02-04「Storing standard library source」）。番号は表の中の位置で決まるので、DECLS の中の位置は変えない。

use benitoite_vm::runtime::heap::Value;
use benitoite_vm::vm::builtin_iface::{BuiltinDecl, builtin};

builtin! {
    /// `Float.toString` の本体。
    name = "Float.toString",
    pure fn to_string(ctx, n: f64) -> Value<'e> {
        ctx.alloc_str(&benitoite_core::base::prim::float_to_text(n), "Float.toString")
    }
}

builtin! {
    /// `Float.parse` の本体。
    name = "Float.parse",
    pure fn parse(ctx, s: &'c str) -> Value<'e> {
        let parsed = super::decimal_float(s)
            .then(|| s.parse::<f64>().ok())
            .flatten()
            .filter(|v| v.is_finite());
        super::option(&mut ctx, parsed.map(Value::Float))
    }
}

builtin! {
    /// `Float.truncate` の本体。
    name = "Float.truncate",
    pure fn truncate(ctx, n: f64) -> Value<'e> {
        let n = n.trunc();
        let value = if n.is_finite()
            && (-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&n)
        {
            // 上の検査によって切り捨てた整数が i64 に収まる（設計書 01-04「Type conversions」）。
            Some(Value::Int(n as i64))
        } else {
            None
        };
        super::option(&mut ctx, value)
    }
}

builtin! {
    /// `Float.isNaN` の本体。
    name = "Float.isNaN",
    pure fn is_na_n(ctx, n: f64) -> bool {
        let _ = ctx;
        Ok(n.is_nan())
    }
}

builtin! {
    /// `Float.absolute` の本体。
    name = "Float.absolute",
    pure fn absolute(ctx, n: f64) -> f64 {
        let _ = ctx;
        Ok(n.abs())
    }
}

builtin! {
    /// `Float.floor` の本体。
    name = "Float.floor",
    pure fn floor(ctx, n: f64) -> f64 {
        let _ = ctx;
        Ok(n.floor())
    }
}

builtin! {
    /// `Float.ceiling` の本体。
    name = "Float.ceiling",
    pure fn ceiling(ctx, n: f64) -> f64 {
        let _ = ctx;
        Ok(n.ceil())
    }
}

builtin! {
    /// `Float.round` の本体。
    name = "Float.round",
    pure fn round(ctx, n: f64) -> f64 {
        let _ = ctx;
        Ok(n.round())
    }
}

builtin! {
    /// `Float.squareRoot` の本体。
    name = "Float.squareRoot",
    pure fn square_root(ctx, n: f64) -> f64 {
        let _ = ctx;
        Ok(n.sqrt())
    }
}

builtin! {
    /// `Float.isFinite` の本体。
    name = "Float.isFinite",
    pure fn is_finite(ctx, n: f64) -> bool {
        let _ = ctx;
        Ok(n.is_finite())
    }
}

builtin! {
    /// `Float.isInfinite` の本体。
    name = "Float.isInfinite",
    pure fn is_infinite(ctx, n: f64) -> bool {
        let _ = ctx;
        Ok(n.is_infinite())
    }
}

builtin! {
    /// `Float.isPositiveInfinity` の本体。
    name = "Float.isPositiveInfinity",
    pure fn is_positive_infinity(ctx, n: f64) -> bool {
        let _ = ctx;
        Ok(n == f64::INFINITY)
    }
}

builtin! {
    /// `Float.isNegativeInfinity` の本体。
    name = "Float.isNegativeInfinity",
    pure fn is_negative_infinity(ctx, n: f64) -> bool {
        let _ = ctx;
        Ok(n == f64::NEG_INFINITY)
    }
}

builtin! {
    /// `Float.isPositiveZero` の本体。
    name = "Float.isPositiveZero",
    pure fn is_positive_zero(ctx, n: f64) -> bool {
        let _ = ctx;
        Ok(n.to_bits() == 0)
    }
}

builtin! {
    /// `Float.isNegativeZero` の本体。
    name = "Float.isNegativeZero",
    pure fn is_negative_zero(ctx, n: f64) -> bool {
        let _ = ctx;
        Ok(n.to_bits() == (-0.0f64).to_bits())
    }
}

/// 部分の項目。番号は表の中の位置で決まるので、末尾以外には加えない。
pub const DECLS: &[BuiltinDecl] = &[
    to_string::DECL,
    parse::DECL,
    truncate::DECL,
    is_na_n::DECL,
    absolute::DECL,
    floor::DECL,
    ceiling::DECL,
    round::DECL,
    square_root::DECL,
    is_finite::DECL,
    is_infinite::DECL,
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
                (f64::INFINITY, [false, true, true, false, false, false]),
                // Lean: PredicateResponse.FloatTest.test / ieeeClass。
                (f64::NEG_INFINITY, [false, true, false, true, false, false]),
                // Lean: PredicateResponse.FloatTest.test / ieeeClass。
                (f64::NAN, [false, false, false, false, false, false]),
                // Lean: PredicateResponse.FloatTest.test / ieeeClass。
                (
                    f64::from_bits(0xfff0_0000_0000_0001),
                    [false, false, false, false, false, false],
                ),
                // Lean: PredicateResponse.FloatTest.test / ieeeClass。
                (f64::from_bits(1), [true, false, false, false, false, false]),
                // Lean: PredicateResponse.FloatTest.test / ieeeClass。
                (f64::MAX, [true, false, false, false, false, false]),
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
