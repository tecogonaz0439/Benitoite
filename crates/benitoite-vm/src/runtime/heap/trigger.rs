//! 回収の要求と割当ての標本の閾値（設計書 02-09「Memory management」「Profiler measurements」）。二つの内部の層
//! （`safe/` と `core/`）が、回収の閾値の隣に置いて同じ規則で使う。`unsafe` を書かない。
//!
//! 確保ごとの比べは、回収の閾値と標本の閾値の小さい方（前もって計算した `next_at`）との一回だけである。越えたら
//! 冷たい枝で二つを別々に確かめ、両方を越えたら二つの知らせを立てる。回収を要求している間は、合わせた閾値を標本の
//! 閾値だけにする。測らないときは標本の閾値が最大の値で、合わせた閾値は回収の閾値と等しい。

use std::cell::Cell;

use super::stats::HeapConfig;
use crate::runtime::sampling::{Geometric, SplitMix64};

/// 回収の知らせの印。
pub(super) const COLLECT_SIGNAL: u8 = 1;
/// 割当ての標本の知らせの印。
pub(super) const SAMPLE_SIGNAL: u8 = 2;

// 割当ての標本の状態（測るときだけ）。
#[derive(Clone, Copy)]
struct AllocSampling {
    // 平均の間隔 `I`（バイト）
    interval: u64,
    // 標本の閾値 `T`（確保した量の数と同じ尺度）
    threshold: u64,
    // 平均が `I` の幾何分布（次の閾値までの距離）
    distance: Geometric,
    rng: SplitMix64,
}

/// 一つのヒープの回収と割当ての標本の閾値と知らせ。`&self` から確保を知らせる層もあるので、内部の可変性で持つ。
pub(super) struct Trigger {
    config: HeapConfig,
    /// 前の回収からの確保の量 A
    allocated: Cell<u64>,
    /// 前の回収で数えた生きている量 L
    live: Cell<u64>,
    // 回収の閾値 `max(下限, k × L)`。強制の構成と、計算が溢れたときは 0（回収を遅らせない）
    collect_at: Cell<u64>,
    // 回収の閾値と標本の閾値の小さい方。回収を要求している間は標本の閾値
    next_at: Cell<u64>,
    requested: Cell<bool>,
    // 立っている知らせ（`COLLECT_SIGNAL` と `SAMPLE_SIGNAL` の和）
    signal: Cell<u8>,
    // まだ VM が受け取っていない標本の重み（越えた標本の位置の数）
    weight: Cell<u64>,
    sampling: Cell<Option<AllocSampling>>,
}

impl Trigger {
    pub(super) fn new(config: HeapConfig) -> Trigger {
        let trigger = Trigger {
            config,
            allocated: Cell::new(0),
            live: Cell::new(0),
            collect_at: Cell::new(collect_threshold(config, 0)),
            next_at: Cell::new(0),
            requested: Cell::new(config.stress),
            signal: Cell::new(if config.stress { COLLECT_SIGNAL } else { 0 }),
            weight: Cell::new(0),
            sampling: Cell::new(None),
        };
        trigger.refresh();
        trigger
    }

    /// 確保の量 `bytes` を足す。合わせた閾値に届いたときだけ冷たい枝へ入る。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn allocated(&self, bytes: u64) {
        // 溢れたときは最大の値にする（回収を遅らせない）。
        let allocated = self.allocated.get().saturating_add(bytes);
        self.allocated.set(allocated);
        if allocated >= self.next_at.get() {
            self.crossed(allocated);
        }
    }

    // 合わせた閾値に届いた確保。二つの閾値を別々に確かめる。標本の閾値 `T` を越えたら、越えた量 `A − T` を間隔 `I` で
    // 割った商 `q` と余り `r` から、重み `1 + q` に確率 `r / I` で 1 を足した値を重みに足し、次の閾値を `A` に幾何分布の
    // 距離を足した値にする（一回の確保の大きさに依らず一定の手間。設計書 02-09「Profiler measurements」）。
    #[cold]
    #[inline(never)]
    fn crossed(&self, allocated: u64) {
        if !self.requested.get() && allocated >= self.collect_at.get() {
            self.requested.set(true);
            self.signal.set(self.signal.get() | COLLECT_SIGNAL);
        }
        if let Some(mut sampling) = self.sampling.get()
            && allocated >= sampling.threshold
        {
            let beyond = allocated.saturating_sub(sampling.threshold);
            let quotient = beyond.checked_div(sampling.interval).unwrap_or(0);
            let remainder = beyond.checked_rem(sampling.interval).unwrap_or(0);
            let mut points = quotient.saturating_add(1);
            // 確率 `r / I` の 1。一様な 64 ビットの値に `I` を掛けた上の 64 ビット（`0` 以上 `I` 未満の一様な整数）が
            // `r` より小さいかを整数で比べるので、機械に依らず同じになる。余りが 0 なら生成器を進めない。
            if remainder > 0 {
                let draw = u128::from(sampling.rng.next_u64())
                    .wrapping_mul(u128::from(sampling.interval))
                    >> 64;
                if draw < u128::from(remainder) {
                    points = points.saturating_add(1);
                }
            }
            self.weight.set(self.weight.get().saturating_add(points));
            self.signal.set(self.signal.get() | SAMPLE_SIGNAL);
            sampling.threshold =
                allocated.saturating_add(sampling.distance.draw(&mut sampling.rng));
            self.sampling.set(Some(sampling));
        }
        self.refresh();
    }

    // 合わせた閾値を計算し直す。
    fn refresh(&self) {
        let sample_at = self
            .sampling
            .get()
            .map_or(u64::MAX, |sampling| sampling.threshold);
        let next = if self.requested.get() {
            sample_at
        } else {
            self.collect_at.get().min(sample_at)
        };
        self.next_at.set(next);
    }

    /// 回収を終えた。確保の量を 0 に戻し、生きている量 `live` から回収の閾値を計算し直す。標本の閾値は戻す前の
    /// 確保の量だけ下げ、次の標本の位置までの距離を回収の後へ引き継ぐ。回収の知らせを下ろし、標本の知らせと重みは
    /// 残す（VM が次の確保の知らせで受け取る）。
    pub(super) fn collected(&self, live: u64) {
        let before = self.allocated.replace(0);
        self.live.set(live);
        self.requested.set(false);
        self.signal.set(self.signal.get() & !COLLECT_SIGNAL);
        self.collect_at.set(collect_threshold(self.config, live));
        if let Some(mut sampling) = self.sampling.get() {
            sampling.threshold = sampling.threshold.saturating_sub(before);
            self.sampling.set(Some(sampling));
        }
        self.refresh();
    }

    /// 割当ての標本を始める（測る実行だけ。最初の確保の前に呼ぶ）。最初の閾値は今の確保の量に距離を足した値である。
    pub(super) fn sample_allocations(&self, interval: u64, seed: u32) {
        // 間隔は 1 GiB 以下なので u32 に収まる（範囲は CLI が確かめる）。
        let interval = interval.clamp(1, u64::from(u32::MAX));
        let distance = Geometric::new(u32::try_from(interval).unwrap_or(u32::MAX));
        let mut rng = SplitMix64::new(seed);
        let threshold = self.allocated.get().saturating_add(distance.draw(&mut rng));
        self.sampling.set(Some(AllocSampling {
            interval,
            threshold,
            distance,
            rng,
        }));
        self.refresh();
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn collect_requested(&self) -> bool {
        self.config.stress || self.requested.get()
    }

    /// 立っている知らせを全て受け取り、下ろす。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn take_signals(&self) -> u8 {
        self.signal.replace(0)
    }

    /// 回収の知らせだけを受け取り、下ろす。標本の知らせは残す。
    pub(super) fn take_collect_signal(&self) -> bool {
        let signal = self.signal.get();
        self.signal.set(signal & !COLLECT_SIGNAL);
        signal & COLLECT_SIGNAL != 0
    }

    /// 標本の重みを受け取り、0 に戻す。
    pub(super) fn take_sample_weight(&self) -> u64 {
        self.weight.replace(0)
    }

    /// 試験だけが使う: 次の標本の閾値（測らなければ `None`）。
    #[cfg(test)]
    pub(super) fn sample_threshold(&self) -> Option<u64> {
        self.sampling.get().map(|sampling| sampling.threshold)
    }
}

// 回収の閾値 `max(下限, k × L)`（設計書 02-09「Memory management」）。強制の構成は 0（どの確保でも要求する）、
// 計算が溢れたときも 0（回収を遅らせない）。
fn collect_threshold(config: HeapConfig, live: u64) -> u64 {
    if config.stress {
        return 0;
    }
    live.checked_mul(u64::from(config.trigger_factor_percent))
        .and_then(|scaled| scaled.checked_div(100))
        .map_or(0, |scaled| scaled.max(config.trigger_min_bytes))
}
