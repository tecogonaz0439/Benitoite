//! プロファイラの標本の間隔を引く生成器と分布（設計書 02-08「Profiler sampling」の呼出しの回数の標本、
//! 02-09「Profiler measurements」の割当ての標本）。
//!
//! 呼出しの回数の標本（VM）と割当ての標本（ヒープ）は、同じ生成器（SplitMix64）を別々の種から使い、引き方の関数を
//! 分ける。前者は平均が間隔の、正の整数の幾何分布、後者は平均が間隔の指数分布から 1 以上の距離を引く。
//!
//! 対数は OS の数学ライブラリを使わず、IEEE 754 の四則演算（正しく丸める）だけで計算する（`ln`・`ln_1p_neg`）。
//! Rust は浮動小数点の乗算と加算を一つの命令に融合しないので、同じ入力から同じビットの結果が出て、機械と OS が
//! 違っても引いた間隔と標本が同じになる。Go の実行時の `fastexprand`（`runtime/rand.go`）と HotSpot の
//! `ThreadHeapSampler`（`fast_log2`）も、ヒープの標本の間隔を同じ理由で数学ライブラリを使わずに引く。

/// SplitMix64（式の出典: <https://prng.di.unimi.it/splitmix64.c>）。隠れた乱数の生成器とは別である。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub(crate) fn new(seed: u32) -> SplitMix64 {
        SplitMix64 {
            state: u64::from(seed),
        }
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// (0, 1] の一様な値。上の 53 ビットは f64 の仮数にそのまま収まる。
    fn uniform(&mut self) -> f64 {
        let bits = (self.next_u64() >> 11) as f64;
        (bits + 1.0) / 9_007_199_254_740_992.0
    }
}

/// 平均が `mean` の、正の整数の幾何分布（呼出しの回数の標本の数え下げ）。`floor(ln U / ln(1 − 1/mean)) + 1`。
/// 係数 `1 / ln(1 − 1/mean)` は作るときに一度だけ計算する。平均が 1 なら常に 1 である。
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Geometric {
    // `1 / ln(1 − 1/mean)`（負の値）。平均が 1 なら `None`
    scale: Option<f64>,
}

impl Geometric {
    pub(crate) fn new(mean: u32) -> Geometric {
        let scale = (mean > 1).then(|| 1.0 / ln_1p_neg(1.0 / f64::from(mean)));
        Geometric { scale }
    }

    pub(crate) fn draw(&self, rng: &mut SplitMix64) -> u64 {
        let Some(scale) = self.scale else {
            return 1;
        };
        whole_plus_one(ln(rng.uniform()) * scale)
    }
}

/// 平均が `mean` バイトの指数分布から引く、1 以上の距離（割当ての標本の次の閾値までの距離）。
/// `floor(−ln U × mean) + 1`（Go の `fastexprand` と同じ形）。平均は `1 / (1 − e^(−1/mean))` で、`mean + 1/2` に近い。
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Exponential {
    mean: f64,
}

impl Exponential {
    pub(crate) fn new(mean: u64) -> Exponential {
        // 間隔は 1 GiB 以下なので f64 にそのまま収まる。
        Exponential { mean: mean as f64 }
    }

    pub(crate) fn draw(&self, rng: &mut SplitMix64) -> u64 {
        whole_plus_one(-ln(rng.uniform()) * self.mean)
    }
}

// 0 以上の値の整数の部分に 1 を足す。範囲の外（大きな間隔で溢れるとき）は `u64::MAX`。
fn whole_plus_one(value: f64) -> u64 {
    let whole = value.floor();
    if (0.0..1.0e19).contains(&whole) {
        // 範囲を確かめたので、整数の部分がそのまま u64 に収まる。
        let whole = whole as u64;
        whole.saturating_add(1)
    } else if whole < 0.0 {
        1
    } else {
        u64::MAX
    }
}

const LN_2: f64 = std::f64::consts::LN_2;
const SQRT_2: f64 = std::f64::consts::SQRT_2;

// `atanh(s) / s` の級数 `1 + z/3 + z²/5 + …`（`z = s²`）の係数。`ln` の `|s| ≤ 0.1716` では 12 項で 1e-17 より小さい。
const ATANH_TERMS: [f64; 12] = [
    1.0,
    1.0 / 3.0,
    1.0 / 5.0,
    1.0 / 7.0,
    1.0 / 9.0,
    1.0 / 11.0,
    1.0 / 13.0,
    1.0 / 15.0,
    1.0 / 17.0,
    1.0 / 19.0,
    1.0 / 21.0,
    1.0 / 23.0,
];

/// 正の正規化数 `x` の自然対数。`x = m × 2^e`（`m` は √½ 以上 √2 未満）に分け、`ln m = 2 atanh((m − 1)/(m + 1))` の
/// 級数で計算する。正規化数でない値（0、負、非正規化数、無限大、NaN）では NaN を返す。
pub(crate) fn ln(x: f64) -> f64 {
    if !x.is_normal() || x < 0.0 {
        return f64::NAN;
    }
    let bits = x.to_bits();
    // 正規化数の指数の欄は 1 から 2046 なので、偏りを引いた値は i32 に収まる。
    let biased = i32::try_from((bits >> 52) & 0x7FF).unwrap_or(1023);
    let mut exponent = biased.saturating_sub(1023);
    let mut mantissa = f64::from_bits((bits & 0x000F_FFFF_FFFF_FFFF) | 0x3FF0_0000_0000_0000);
    if mantissa > SQRT_2 {
        // 2 で割るのは丸めの無い演算である。
        mantissa *= 0.5;
        exponent = exponent.saturating_add(1);
    }
    let s = (mantissa - 1.0) / (mantissa + 1.0);
    let z = s * s;
    let series = ATANH_TERMS
        .iter()
        .rev()
        .fold(0.0, |sum, term| sum * z + term);
    2.0 * s * series + f64::from(exponent) * LN_2
}

/// `ln(1 − p)`（`p` は 0 より大きく 1/2 以下）。`ln(1 + x) = 2 atanh(x / (2 + x))` の級数で、`1 − p` を作らずに
/// 計算するので、小さな `p`（大きな間隔）でも桁を落とさない。実行ごとに一度だけ呼ぶ。
pub(crate) fn ln_1p_neg(p: f64) -> f64 {
    let s = -p / (2.0 - p);
    let z = s * s;
    // `|s| ≤ 1/3` では 40 項で 1e-18 より小さい。
    let mut series = 0.0;
    for k in (0..40u32).rev() {
        let denominator = f64::from(k.saturating_mul(2).saturating_add(1));
        series = series * z + 1.0 / denominator;
    }
    2.0 * s * series
}

#[cfg(test)]
mod tests;
