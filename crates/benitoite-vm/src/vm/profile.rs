//! プロファイラの設定（設計書 06-01「Profiler options」、02-08「Profiler sampling」、
//! 02-09「Profiler measurements」）。
//!
//! 起動する側（CLI）が使い方の確かめを全て通した値だけを入れる。測らない実行は `None` を渡し、
//! プロファイラの状態を作らない（設計書 06-01「Profiler」）。

/// 呼出しの列の標本の取り方（`--profiler-sampling`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SamplingMode {
    /// 経った時間ごとに取る（既定）
    Time,
    /// 数えた呼出しの回数ごとに取る
    Calls,
}

/// 一つの実行を測る設定。値は全て範囲を確かめ済みで、単位をそろえてある。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ProfilerConfig {
    pub sampling: SamplingMode,
    /// 時間の標本の間隔（マイクロ秒。100〜1,000,000）。`time` の形でだけ使う
    pub time_interval_us: u32,
    /// 呼出しの回数の標本の平均の間隔（1〜4,294,967,295）。`calls` の形でだけ使う
    pub calls_interval: u32,
    /// 割当ての標本の平均の間隔（バイト。1〜1 GiB）。両方の形で使う
    pub alloc_interval_bytes: u64,
    /// 一つの列で読む呼出しの枠の上限（8〜4,096）
    pub max_frames: u32,
}

impl ProfilerConfig {
    /// 時間の標本の既定の間隔（1 ms）
    pub const DEFAULT_TIME_INTERVAL_US: u32 = 1_000;
    /// 呼出しの回数の標本の既定の間隔
    pub const DEFAULT_CALLS_INTERVAL: u32 = 10_000;
    /// 割当ての標本の既定の間隔（512 KiB）
    pub const DEFAULT_ALLOC_INTERVAL_BYTES: u64 = 524_288;
    /// 列の枠の既定の上限
    pub const DEFAULT_MAX_FRAMES: u32 = 256;
}

impl Default for ProfilerConfig {
    fn default() -> ProfilerConfig {
        ProfilerConfig {
            sampling: SamplingMode::Time,
            time_interval_us: ProfilerConfig::DEFAULT_TIME_INTERVAL_US,
            calls_interval: ProfilerConfig::DEFAULT_CALLS_INTERVAL,
            alloc_interval_bytes: ProfilerConfig::DEFAULT_ALLOC_INTERVAL_BYTES,
            max_frames: ProfilerConfig::DEFAULT_MAX_FRAMES,
        }
    }
}
