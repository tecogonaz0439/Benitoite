// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use super::{Exponential, Geometric, SplitMix64, ln, ln_1p_neg};

fn relative(a: f64, b: f64) -> f64 {
    if a == b { 0.0 } else { ((a - b) / b).abs() }
}

// 関門: 数学ライブラリを使わない対数は、標準の `ln` と相対で 1e-15 以内で一致する。(0, 1] の一様な値（間隔の引き方の
// 入力）と、2 の冪・その近くの値（仮数を分ける境）を含める。`ln(1 − p)` は小さな `p`（大きな間隔）でも桁を落とさない
// （設計書 02-08「Profiler sampling」、02-09「Profiler measurements」）。
#[test]
fn the_portable_logarithms_agree_with_the_standard_ones() {
    let mut rng = SplitMix64::new(7);
    for _ in 0..200_000 {
        let u = rng.uniform();
        assert!(
            relative(ln(u), u.ln()) < 1e-15 || (ln(u) - u.ln()).abs() < 1e-16,
            "{u}"
        );
    }
    for x in [
        1.0,
        0.5,
        2.0,
        std::f64::consts::SQRT_2,
        std::f64::consts::FRAC_1_SQRT_2,
        1.0 / 9_007_199_254_740_992.0,
        1.0 - f64::EPSILON / 2.0,
        1.0 + f64::EPSILON,
        1.0e300,
        3.0,
    ] {
        assert!(
            relative(ln(x), x.ln()) < 1e-15 || (ln(x) - x.ln()).abs() < 1e-16,
            "{x}: {} {}",
            ln(x),
            x.ln()
        );
    }
    assert_eq!(ln(1.0), 0.0);
    assert!(ln(0.0).is_nan() && ln(-1.0).is_nan() && ln(f64::NAN).is_nan());
    for p in [0.5, 1.0 / 3.0, 1.0e-3, 1.0e-4, 1.0 / f64::from(u32::MAX)] {
        assert!(
            relative(ln_1p_neg(p), (-p).ln_1p()) < 1e-15,
            "{p}: {} {}",
            ln_1p_neg(p),
            (-p).ln_1p()
        );
    }
}

// 関門: 呼出しの回数の数え下げは、平均が間隔の正の整数で、同じ種の二つの生成器で同じ並びになる。間隔 1 では常に 1、
// 最大の間隔でも溢れない。割当ての距離は 1 以上で、平均が `1 / (1 − e^(−1/間隔))` に近い（設計書 02-09「Profiler
// measurements」）。
#[test]
fn draws_are_positive_deterministic_and_follow_their_means() {
    let one = Geometric::new(1);
    let mut rng = SplitMix64::new(1);
    assert!((0..1000).all(|_| one.draw(&mut rng) == 1));
    for interval in [2u32, 100, 10_000] {
        let geometric = Geometric::new(interval);
        let (mut first, mut second) = (SplitMix64::new(3), SplitMix64::new(3));
        let draws: Vec<u64> = (0..200_000).map(|_| geometric.draw(&mut first)).collect();
        assert!(draws.iter().all(|&c| c >= 1), "{interval}");
        assert_eq!(
            draws,
            (0..200_000)
                .map(|_| geometric.draw(&mut second))
                .collect::<Vec<_>>()
        );
        let mean = draws.iter().sum::<u64>() as f64 / draws.len() as f64;
        assert!(
            (0.97..1.03).contains(&(mean / f64::from(interval))),
            "{interval}: {mean}"
        );
    }
    let widest = Geometric::new(u32::MAX);
    assert!((0..1000).all(|_| widest.draw(&mut rng) >= 1));
    for interval in [1u64, 2, 100, 524_288, 1 << 30] {
        let exponential = Exponential::new(interval);
        let (mut first, mut second) = (SplitMix64::new(5), SplitMix64::new(5));
        let draws: Vec<u64> = (0..200_000).map(|_| exponential.draw(&mut first)).collect();
        assert!(draws.iter().all(|&d| d >= 1), "{interval}");
        assert_eq!(
            draws,
            (0..200_000)
                .map(|_| exponential.draw(&mut second))
                .collect::<Vec<_>>()
        );
        let mean = draws.iter().sum::<u64>() as f64 / draws.len() as f64;
        let expected = 1.0 / (1.0 - (-1.0 / interval as f64).exp());
        assert!(
            (0.97..1.03).contains(&(mean / expected)),
            "{interval}: {mean} {expected}"
        );
    }
}

// 関門: 生成器の並びは種で決まり、機械に依らない。最初の値を固定して、式を変えた退行を捕まえる（式の出典の
// splitmix64.c を種 0 で走らせた最初の値）。
#[test]
fn the_generator_follows_splitmix64() {
    let mut rng = SplitMix64::new(0);
    assert_eq!(rng.next_u64(), 0xE220_A839_7B1D_CDAF);
    assert_eq!(rng.next_u64(), 0x6E78_9E6A_A1B9_65F4);
}
