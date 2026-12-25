//! プロファイラの設定と、実行ごとのプロファイラの状態（設計書 06-01「Profiler options」「Run profile」、
//! 02-08「Profiler sampling」、02-09「Profiler measurements」）。
//!
//! 設定は、起動する側（CLI）が使い方の確かめを全て通した値だけを入れる。測らない実行は `None` を渡し、
//! プロファイラの状態を作らない（設計書 06-01「Profiler」）。
//!
//! 状態は、標本の列を原型と命令の番号の組の並びとして持つ。言語の値を持たず、ヒープに確保せず、根にならない
//! （設計書 02-08「Profiler sampling」）。名前と行への写しは、実行の終わりにコンパイル済みの
//! プログラムがまだある間に一度だけ行い、プログラムを参照しない中間の形にする（設計書 02-09「Profiler measurements」）。

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering, fence};
use std::time::Instant;

use benitoite_core::base::FileId;
use benitoite_core::bytecode::program::{
    BuiltinRefIdx, CompiledProgram, OpIdx, ProtoIdx, ProtoOrigin,
};
use benitoite_core::diag::FrameName;

use super::budget::SlowPathEnd;
use super::frame::{CallFrame, FrameAt, OtherKind, Segment, TaskStack};
use super::state::{RunState, SpawnHistory};
use super::task::{TaskObj, WaitReason};
use super::unwind::UnwindCause;
use super::{InstrRef, SpawnRecord, StopReason, TaskId};
use crate::runtime::heap::NoGcCtx;
use crate::runtime::report;
use crate::runtime::sampling::{Geometric, SplitMix64};
use crate::runtime::sched::Scheduler;
use benitoite_core::bytecode::instr::Opcode;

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

    /// 根の側に残す枠の数（`floor(n / 8)`。設計書 06-01「Profiler options」）
    pub fn root_frames(&self) -> u32 {
        self.max_frames / 8
    }

    /// 葉の側に残す枠の数（`n − floor(n / 8)`）
    pub fn leaf_frames(&self) -> u32 {
        self.max_frames.saturating_sub(self.root_frames())
    }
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

/// 呼出しの回数の標本の間隔を引く生成器の種（設計書 06-01「Run profile」の `sampling.seed`、02-08
/// 「Profiler sampling」）。隠れた乱数の生成器とは別で、実行ごとに同じ値から始めるので、決定的な実行の標本は
/// 二度の実行で同じになる。値はプロファイルに書く。
pub const CALLS_SEED: u32 = 0x9E37_79B9;

/// 割当ての標本の距離を引く生成器の種（設計書 06-01「Run profile」の `allocations.seed`、02-09
/// 「Profiler measurements」）。ヒープの割当ての標本が使い、値はプロファイルに書く。
pub const ALLOC_SEED: u32 = 0x85EB_CA6B;

// 呼出しの回数の標本の状態（`calls` の形だけ。設計書 02-08「Profiler sampling」の呼出しの回数の標本）。
struct CallSampling {
    // 平均が間隔の幾何分布
    distribution: Geometric,
    // 数え下げ `c`: 次に標本にする呼出しまでに数える呼出しの数（その呼出しを含む）
    countdown: u64,
    // 区切りの位置で記録した、走っているタスクの割り当て `a`。区切りの後に数え終えたら `None`
    armed: Option<u64>,
    // 生成器の状態
    rng: SplitMix64,
}

impl CallSampling {
    fn new(interval: u32) -> CallSampling {
        let mut sampling = CallSampling {
            distribution: Geometric::new(interval),
            countdown: 1,
            armed: None,
            rng: SplitMix64::new(CALLS_SEED),
        };
        sampling.countdown = sampling.draw();
        sampling
    }

    // 平均が間隔の、正の整数の幾何分布から次の数え下げを引く。間隔が 1 なら常に 1 である。
    fn draw(&mut self) -> u64 {
        self.distribution.draw(&mut self.rng)
    }
}

/// 読み取った列の一枠（原型と命令の番号の形。設計書 02-08「Profiler sampling」の列の作り方）。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RawFrame {
    /// 呼出しの枠。`at` はこの枠の位置で、葉では標本の命令、ほかはこの枠が保存した次の命令の一つ前の命令
    /// （次の枠を呼んだ命令。起動の履歴の最も内側の枠では起動した命令）。位置が無ければ `None`
    Call {
        proto: ProtoIdx,
        at: Option<InstrRef>,
    },
    /// 起動の境（`<task>`）
    Task,
    /// 読まなかった呼出しの枠の数（`<truncated m>`）
    Truncated(u32),
    /// 組込みの関数の葉
    Builtin(BuiltinRefIdx),
    /// 外部の関数の葉（外部の関数の表の番号）
    External(u32),
    /// 回収の葉（`<gc>`）
    Gc,
    /// 命令が組込みの関数を呼ぶ（`PRIM`・`IO`）なら、その関数の葉。外部の関数を呼ぶ（`EXT`）なら、その外部の関数の
    /// 葉。ほかの命令なら葉を足さない。待ちの位置と割当ての標本の位置の列に使う（待つ命令は組込みの関数のことも
    /// `FORCE` などのこともある。設計書 02-08「Profiler sampling」の Parking、02-09「Profiler measurements」）
    BuiltinAt(InstrRef),
}

/// 列の葉に足す、呼出しの枠でない葉（設計書 02-08「Profiler sampling」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SampleLeaf {
    Builtin(BuiltinRefIdx),
    External(u32),
    Gc,
    BuiltinAt(InstrRef),
}

/// 割当ての標本の位置（設計書 02-09「Profiler measurements」）。確保した命令の知らせの口が渡し、知らせが
/// 立ったときだけ読む。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AllocSite {
    /// 走っているタスクの、確保した命令（呼出しの枠の一番上の枠の命令）
    At(InstrRef),
    /// 走っているタスクの、確保した命令。その命令が積んだ一番上の呼出しの枠（セルの更新の関数、`handle` の本体、
    /// 直接の再開の節）は読まない
    Pushed(InstrRef),
    /// 走っているタスクの一番上の呼出しの枠の、保存した位置（命令の位置を渡さない口）
    Top,
    /// 走っているタスクの、一番上の呼出しの枠の一つ下の枠が保存した位置の一つ前の命令（その枠が一番上の枠を積んだ
    /// 命令）。一番上の枠は読まない。継続を捕えた節の確保に使い、位置は知らせが立ったときだけ求める。下の枠が
    /// 無ければ `Top` と同じにする
    BelowTop,
    /// 待っているタスク `task` へ完了を渡す。列はそのタスクの保存した列で、`at` はその待つ命令（無ければ、
    /// 渡した後の一番上の枠の保存した位置の一つ前）
    Parked { task: TaskId, at: Option<InstrRef> },
}

/// 待つ理由の種類（設計書 06-01「Run profile」の `waits.reason`）。並びは同節の順。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum WaitKind {
    Worker,
    Timer,
    Readiness,
    Output,
    Lend,
    Release,
    TaskEnd,
    Lazy,
    Response,
}

impl WaitKind {
    /// スケジューラの待つ理由の種類
    pub fn of(reason: WaitReason) -> WaitKind {
        match reason {
            WaitReason::Worker(_) => WaitKind::Worker,
            WaitReason::Timer(_) => WaitKind::Timer,
            WaitReason::Readiness(_) => WaitKind::Readiness,
            WaitReason::Output(..) => WaitKind::Output,
            WaitReason::Lend(_) => WaitKind::Lend,
            WaitReason::Release(_) => WaitKind::Release,
            WaitReason::TaskEnd(_) => WaitKind::TaskEnd,
            WaitReason::Lazy => WaitKind::Lazy,
            WaitReason::Response => WaitKind::Response,
        }
    }

    /// JSON の `reason` の文字列
    pub fn as_str(self) -> &'static str {
        match self {
            WaitKind::Worker => "worker",
            WaitKind::Timer => "timer",
            WaitKind::Readiness => "readiness",
            WaitKind::Output => "output",
            WaitKind::Lend => "lend",
            WaitKind::Release => "release",
            WaitKind::TaskEnd => "taskEnd",
            WaitKind::Lazy => "lazy",
            WaitKind::Response => "response",
        }
    }
}

// 停止の手順の始めに読んだ列。手順の間の刻みをこの列に付ける。始めの刻みが 0 だった読み取りは、まだ
// `taken`・`framesRead`・`truncatedStacks` に数えていないので、初めて重みを付けるときに一度だけ数える。
struct ShutdownStack {
    frames: Box<[RawFrame]>,
    uncounted: Option<StackRead>,
}

// 始まった待ち。終わったときに時間を足す（設計書 02-09「Profiler measurements」）。
struct OpenWait {
    kind: WaitKind,
    frames: Box<[RawFrame]>,
    start: Instant,
}

#[derive(Clone, Copy, Default)]
struct WaitTotals {
    count: u64,
    nanos: u64,
}

/// 一つの外部の関数の呼出しの数と時間（設計書 06-01「Run profile」の `externals`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ExternalTimes {
    pub calls: u64,
    /// 外部の関数の呼出しの時間（ナノ秒）
    pub nanos: u64,
    /// そのうち Wasm のゲストの中の時間（ナノ秒）
    pub guest_nanos: u64,
}

/// 効果の操作の命令一つの回数（設計書 06-01「Run profile」の `operations`）。`clauses = captured + direct` である。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct OperationCounts {
    /// 節を呼んだ回数
    pub clauses: u64,
    /// 継続を捕えた節の呼出し
    pub captured: u64,
    /// 捕えた継続の `resume`
    pub resumed: u64,
    /// 再開せずに捨てた捕えた継続
    pub dropped: u64,
    /// 捕えずに直接の再開の継続を受けた節の呼出し
    pub direct: u64,
}

impl OperationCounts {
    fn add(&mut self, other: OperationCounts) {
        self.clauses = self.clauses.saturating_add(other.clauses);
        self.captured = self.captured.saturating_add(other.captured);
        self.resumed = self.resumed.saturating_add(other.resumed);
        self.dropped = self.dropped.saturating_add(other.dropped);
        self.direct = self.direct.saturating_add(other.direct);
    }
}

/// 一回の列の読み取りの数。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct StackRead {
    /// 読んだ呼出しの枠の数
    pub frames_read: u32,
    /// `--profiler-max-frames` で切ったか
    pub truncated: bool,
}

/// 時間の標本の、標本のスレッドと分け合う印と刻みの数（`time` の形だけ。設計書 02-08「Profiler sampling」、
/// 02-09「Profiler measurements」）。言語の値を持たない。
#[doc(hidden)]
#[derive(Debug)]
pub struct TimeSampling {
    /// 標本の要求の印。振り分けのループは中断の印の代わりにこれを `Relaxed` で読む
    pub request: Arc<AtomicBool>,
    /// 間隔ごとに標本のスレッドが一つ足す刻みの数
    pub ticks: Arc<AtomicU64>,
    /// 本当の中断の印（プロセスの印）。読み口が印を分け合わなければ `None` で、要求は切替えの境の
    /// `InterruptSource::requested` だけが見る
    pub interrupt: Option<Arc<AtomicBool>>,
}

impl TimeSampling {
    fn interrupt_requested(&self) -> bool {
        self.interrupt
            .as_deref()
            .is_some_and(|flag| flag.load(Ordering::Relaxed))
    }

    // 刻みを取る。印を見た読みが標本のスレッドの刻みも見るよう `Acquire` の fence を置き、印を消してから
    // 刻みを 0 と取り替える。取り替えの後に足された刻みの印は、消した後に立つので失われない
    // （設計書 02-08「Profiler sampling」の記憶の順序の段落）。
    fn take(&self) -> u64 {
        fence(Ordering::Acquire);
        self.request.store(false, Ordering::Relaxed);
        self.ticks.swap(0, Ordering::AcqRel)
    }

    // 切替えの位置でない点（回収・外部の関数・待ち・idle）で刻みを取る。停止の手順の外で本当の中断の要求が
    // あれば、標本の要求の印を消さずに刻みだけを取り、次の切替えの位置の冷たい関数に中断を扱わせる。停止の手順の
    // 間は中断の印を読まない（設計書 02-08「Profiler sampling」）。
    fn take_at_point(&self, stopping: bool) -> u64 {
        if !stopping && self.interrupt_requested() {
            fence(Ordering::Acquire);
            return self.ticks.swap(0, Ordering::AcqRel);
        }
        self.take()
    }

    // 標本の要求の印が立っているか（直接の呼出しの形の `IO` の完了の後の読み込み）。
    fn requested(&self) -> bool {
        self.request.load(Ordering::Relaxed)
    }
}

/// 実行ごとのプロファイラの状態（設計書 02-09「Profiler measurements」）。
#[doc(hidden)]
pub struct ProfilerState {
    #[doc(hidden)]
    pub config: ProfilerConfig,
    /// `time` の形で標本のスレッドを起動したときだけ `Some`。ランタイムが VM の実行を始める前に置く
    #[doc(hidden)]
    pub time: Option<TimeSampling>,
    // 呼出しの回数の標本の状態。`calls` の形でだけ `Some`
    calls: Option<CallSampling>,
    // 停止の手順の始めに読んだ列。手順の終わりの刻みと手順の間の回収の刻みをこの列に付ける
    // （設計書 02-08「Profiler sampling」）。
    shutdown: Option<ShutdownStack>,
    // 中断の停止の位置。冷たい経路が、呼ぼうとした命令を残す（枠の保存した位置は先へ進んでいることがある）。
    stop_at: Option<InstrRef>,
    // 直接の呼出しの形で handler 表の関数が止めた要求の、要求元のタスクと `IO` の命令。そのタスクの保存した列を
    // 停止の手順の始めの列にする。
    stop_task: Option<(TaskId, InstrRef)>,
    // 直接の呼出しの形か（`IO` の一瞬の応答の待ちを数えない。設計書 02-09「Profiler measurements」）。
    #[doc(hidden)]
    pub direct_io: bool,
    open_waits: HashMap<TaskId, OpenWait>,
    waits: HashMap<(WaitKind, Box<[RawFrame]>), WaitTotals>,
    externals: HashMap<u32, ExternalTimes>,
    external_nanos: u64,
    idle_nanos: u64,
    idle_since: Option<Instant>,
    // 要求と応答の形で、VM の実行の関数が外の実行器へ戻った時刻。戻っている間は idle である。
    returned_at: Option<Instant>,
    // 標本の列（原型と命令の番号の並び）ごとの重み。同じ列は一つにまとめる。
    samples: HashMap<Box<[RawFrame]>, u64>,
    // 割当ての標本の列ごとの重み（越えた標本の位置の数）と、受け取った知らせの数（設計書 06-01「Run profile」の
    // `allocations`）。
    allocations: HashMap<Box<[RawFrame]>, u64>,
    alloc_samples: u64,
    // 言語の節が受けた操作の命令ごとの回数（設計書 02-08「Profiler sampling」、06-01「Run profile」の `operations`）。
    operations: HashMap<InstrRef, OperationCounts>,
    count: u64,
    taken: u64,
    late: u64,
    frames_read: u64,
    truncated_stacks: u64,
    // 一回の読み取りの作業の場所。読み取りのたびに確保しないよう使い回す。
    scratch: Vec<RawFrame>,
    /// 試験だけが使う: 実行時エラーで止める命令で、重み 1 の標本を一つ取る（設計書 07-03「Profiler testing」）。
    #[cfg(any(test, feature = "test-hooks"))]
    #[doc(hidden)]
    pub sample_at_errors: bool,
}

impl ProfilerState {
    #[doc(hidden)]
    pub fn new(config: ProfilerConfig) -> ProfilerState {
        ProfilerState {
            config,
            time: None,
            calls: (config.sampling == SamplingMode::Calls)
                .then(|| CallSampling::new(config.calls_interval)),
            shutdown: None,
            stop_at: None,
            stop_task: None,
            direct_io: true,
            open_waits: HashMap::new(),
            waits: HashMap::new(),
            externals: HashMap::new(),
            external_nanos: 0,
            idle_nanos: 0,
            idle_since: None,
            returned_at: None,
            samples: HashMap::new(),
            allocations: HashMap::new(),
            alloc_samples: 0,
            operations: HashMap::new(),
            count: 0,
            taken: 0,
            late: 0,
            frames_read: 0,
            truncated_stacks: 0,
            scratch: Vec::new(),
            #[cfg(any(test, feature = "test-hooks"))]
            sample_at_errors: false,
        }
    }

    /// 試験だけが使う: 原型と命令の番号の形の標本の列と重み。
    #[cfg(any(test, feature = "test-hooks"))]
    #[doc(hidden)]
    pub fn raw_samples(&self) -> Vec<(Vec<RawFrame>, u64)> {
        self.samples
            .iter()
            .map(|(frames, &weight)| (frames.to_vec(), weight))
            .collect()
    }

    /// 試験だけが使う: 原型と命令の番号の形の割当ての標本の列と重み。
    #[cfg(any(test, feature = "test-hooks"))]
    #[doc(hidden)]
    pub fn raw_allocations(&self) -> Vec<(Vec<RawFrame>, u64)> {
        self.allocations
            .iter()
            .map(|(frames, &weight)| (frames.to_vec(), weight))
            .collect()
    }

    /// 試験だけが使う: 操作の命令ごとの回数。
    #[cfg(any(test, feature = "test-hooks"))]
    #[doc(hidden)]
    pub fn raw_operations(&self) -> Vec<(InstrRef, OperationCounts)> {
        self.operations
            .iter()
            .map(|(site, counts)| (*site, *counts))
            .collect()
    }

    /// 走っているタスクの列を読む（設計書 02-08「Profiler sampling」の列の作り方の 1〜4）。結果は `scratch` に置く。
    /// 補助の関数の枠は、ここでは除かない（名前と行への写しで除く。読む数は変わらない）。
    fn read(
        &mut self,
        stack: &TaskStack,
        history: Option<&SpawnHistory>,
        leaf: InstrRef,
        extra: Option<SampleLeaf>,
    ) -> StackRead {
        self.read_with(stack, &[], history, leaf, extra)
    }

    /// 列を読む。枠を降ろしている間（取り消し・停止の手順・E-DropRel の辿り）は、辿る区画 `unwinding` を
    /// タスクの積み重ね `stack` の上に続けて読む（設計書 02-08「Profiler sampling」の Parking）。
    fn read_with(
        &mut self,
        stack: &TaskStack,
        unwinding: &[(Segment, UnwindCause)],
        history: Option<&SpawnHistory>,
        leaf: InstrRef,
        extra: Option<SampleLeaf>,
    ) -> StackRead {
        self.read_frames(stack, unwinding, history, leaf, extra, false)
    }

    // 列を読む。`skip_top` なら、一番上の呼出しの枠を読まない（その枠を積んだ命令の割当ての標本）。
    fn read_frames(
        &mut self,
        stack: &TaskStack,
        unwinding: &[(Segment, UnwindCause)],
        history: Option<&SpawnHistory>,
        leaf: InstrRef,
        extra: Option<SampleLeaf>,
        skip_top: bool,
    ) -> StackRead {
        self.scratch.clear();
        // 起動の履歴は、走っているタスクから最初のタスクへ向かう鎖である。根の側から並べるため、鎖の長さ
        // （タスクの入れ子の深さ）だけの参照を集める。
        let mut records: Vec<&SpawnRecord> = Vec::new();
        let mut next = history.and_then(|history| history.chain.as_deref());
        while let Some(node) = next {
            records.push(&node.record);
            next = node.parent.as_deref();
        }
        records.reverse();
        let history_total = records.iter().fold(0usize, |n, record| {
            n.saturating_add(record.spawner_frames.len())
        });
        let segment_at = |index: usize| -> Option<&Segment> {
            match index.checked_sub(stack.segments.len()) {
                None => stack.segments.get(index),
                Some(index) => unwinding.get(index).map(|(segment, _)| segment),
            }
        };
        let segment_count = stack.segments.len().saturating_add(unwinding.len());
        // 読まない一番上の枠を持つ区画（`skip_top` のときだけ）。
        let skipped = if skip_top {
            (0..segment_count)
                .rev()
                .find(|&index| segment_at(index).is_some_and(|segment| !segment.calls.is_empty()))
        } else {
            None
        };
        // 区画の読む呼出しの枠の数。
        let calls_in = |index: usize| -> usize {
            segment_at(index).map_or(0, |segment| {
                let len = segment.calls.len();
                if skipped == Some(index) {
                    len.saturating_sub(1)
                } else {
                    len
                }
            })
        };
        let running_total =
            (0..segment_count).fold(0usize, |n, index| n.saturating_add(calls_in(index)));
        // 呼出しの枠を持つ一番上の区画。その一番上の枠の位置が標本の命令である。
        let top_segment = (0..segment_count).rev().find(|&index| calls_in(index) > 0);
        let total = history_total.saturating_add(running_total);
        let limit = usize::try_from(self.config.max_frames).unwrap_or(usize::MAX);
        let truncated = total > limit;
        let (root_keep, leaf_start) = if truncated {
            let root = usize::try_from(self.config.root_frames()).unwrap_or(0);
            let leaf = usize::try_from(self.config.leaf_frames()).unwrap_or(0);
            (root, total.saturating_sub(leaf))
        } else {
            (total, total)
        };
        let omitted = u32::try_from(leaf_start.saturating_sub(root_keep)).unwrap_or(u32::MAX);
        let mut reader = Reader {
            out: &mut self.scratch,
            root_keep,
            leaf_start,
            truncated,
            omitted,
            gap_written: false,
            frames_read: 0,
        };
        // 全体の中の枠の番号。履歴の記録を根の側から、続けて走っているタスクの区画を下から数える。
        let mut first = 0usize;
        for record in &records {
            let frames = &record.spawner_frames;
            let len = frames.len();
            // 記録の枠は内側から外側の順なので、根の側からの `i` 番目は `len − 1 − i` にある。
            reader.block(first, len, |i| {
                let inner = len.checked_sub(1)?.checked_sub(i)?;
                let frame = frames.get(inner)?;
                // 最も内側の枠の位置は起動した命令で、ほかはその枠が保存した位置の一つ前の命令である。
                // 最も内側の枠の保存した位置は、起動のときにまだ書き戻していないことがあるので読まない。
                let at = if inner == 0 {
                    Some(record.spawned_at)
                } else {
                    called_at(frame.proto, frame.pc)
                };
                Some((frame.proto, at))
            });
            let last = first.saturating_add(len);
            reader.task_marker(last, total);
            first = last;
        }
        for index in 0..segment_count {
            let Some(segment) = segment_at(index) else {
                continue;
            };
            let len = calls_in(index);
            reader.block(first, len, |i| {
                let frame = segment.calls.get(i)?;
                let above = i.checked_add(1).is_some_and(|next| next < len)
                    || top_segment.is_some_and(|top| index < top);
                // 一番上の枠の位置は標本の命令で、ほかはその枠が保存した位置の一つ前の命令である。一番上の枠の
                // 保存した位置は、振り分けのループが局所に持つ間は古い。
                let at = if above {
                    called_at(frame.proto, frame.pc)
                } else {
                    Some(leaf)
                };
                Some((frame.proto, at))
            });
            first = first.saturating_add(len);
        }
        let frames_read = reader.frames_read;
        match extra {
            Some(SampleLeaf::Builtin(builtin)) => self.scratch.push(RawFrame::Builtin(builtin)),
            Some(SampleLeaf::External(external)) => {
                self.scratch.push(RawFrame::External(external));
            }
            Some(SampleLeaf::Gc) => self.scratch.push(RawFrame::Gc),
            Some(SampleLeaf::BuiltinAt(at)) => self.scratch.push(RawFrame::BuiltinAt(at)),
            None => {}
        }
        StackRead {
            frames_read,
            truncated,
        }
    }

    /// 読み取った列に重みを足す（`samples` の `count`・`taken`・`framesRead`、`truncatedStacks`）。
    fn add_sample(&mut self, read: StackRead, weight: u64) {
        self.count = self.count.saturating_add(weight);
        self.taken = self.taken.saturating_add(1);
        self.frames_read = self.frames_read.saturating_add(u64::from(read.frames_read));
        if read.truncated {
            self.truncated_stacks = self.truncated_stacks.saturating_add(1);
        }
        if let Some(existing) = self.samples.get_mut(self.scratch.as_slice()) {
            *existing = existing.saturating_add(weight);
        } else {
            self.samples
                .insert(self.scratch.clone().into_boxed_slice(), weight);
        }
    }

    // 停止の手順の始めに読んだ列に重みを足す。`gc` なら `<gc>` の葉を足した列に付ける。始めの刻みが 0 で数えて
    // いない読み取りは、ここで一度だけ数える。始めに列を読まなかった（走っているタスクが無かった）なら捨てる。
    fn add_to_shutdown(&mut self, weight: u64, gc: bool) {
        if weight == 0 {
            return;
        }
        let Some(shutdown) = self.shutdown.as_mut() else {
            return;
        };
        let uncounted = shutdown.uncounted.take();
        let mut key = shutdown.frames.to_vec();
        if gc {
            key.push(RawFrame::Gc);
        }
        if let Some(read) = uncounted {
            self.taken = self.taken.saturating_add(1);
            self.frames_read = self.frames_read.saturating_add(u64::from(read.frames_read));
            if read.truncated {
                self.truncated_stacks = self.truncated_stacks.saturating_add(1);
            }
        }
        self.count = self.count.saturating_add(weight);
        let entry = self.samples.entry(key.into_boxed_slice()).or_insert(0);
        *entry = entry.saturating_add(weight);
    }

    // 停止の手順の始めの列を残す。始めの刻みが正なら標本として数え、0 なら数えずに残す。
    fn keep_shutdown(&mut self, read: StackRead, weight: u64) {
        let frames = self.scratch.clone().into_boxed_slice();
        let uncounted = if weight > 0 {
            self.add_sample(read, weight);
            None
        } else {
            Some(read)
        };
        self.shutdown = Some(ShutdownStack { frames, uncounted });
    }

    /// 停止の手順の終わりに、手順の間の刻みを始めに読んだ列に付ける（設計書 02-08「Profiler sampling」）。
    /// 列を読み直さない。始めの読み取りをまだ数えていなければ、ここで一度だけ数える。始めに読んだ列が無い
    /// （止めたときに走っているタスクが無かった）か停止の手順が無かったなら、刻みを捨てる。終わりに残る刻みも捨てる。
    #[doc(hidden)]
    pub fn finish_shutdown(&mut self) {
        let Some(time) = self.time.as_ref() else {
            self.shutdown = None;
            return;
        };
        let weight = time.take();
        self.add_to_shutdown(weight, false);
        self.shutdown = None;
    }

    // スケジューラが記録した待ちの終わりで、始まった待ちを閉じる。待ちを始める前に必ず呼ぶので、同じタスクの
    // 古い終わりが新しい待ちを閉じることは無い。
    fn drain_waits(&mut self, scheduler: &mut Scheduler) {
        let Some(ended) = scheduler.ended.as_mut() else {
            return;
        };
        for (task, end) in std::mem::take(ended) {
            if let Some(open) = self.open_waits.remove(&task) {
                self.close_wait(open, end);
            }
        }
    }

    fn close_wait(&mut self, open: OpenWait, end: Instant) {
        let nanos = nanos(end.saturating_duration_since(open.start));
        let entry = self.waits.entry((open.kind, open.frames)).or_default();
        entry.count = entry.count.saturating_add(1);
        entry.nanos = entry.nanos.saturating_add(nanos);
    }

    // 待ちの列の読み取りを `truncatedStacks` に数え、待ちを始める。標本としても数えた読み取りは二度数えない。
    fn open_wait(&mut self, task: TaskId, kind: WaitKind, read: StackRead, sampled: bool) {
        if read.truncated && !sampled {
            self.truncated_stacks = self.truncated_stacks.saturating_add(1);
        }
        self.open_waits.insert(
            task,
            OpenWait {
                kind,
                frames: self.scratch.clone().into_boxed_slice(),
                start: Instant::now(),
            },
        );
    }

    /// 実行の終わりに、測った待ち・外部の関数・idle を締める。まだ閉じていない待ちは今の時刻で閉じる。
    #[doc(hidden)]
    pub fn finish_waits(&mut self, scheduler: &mut Scheduler) {
        self.drain_waits(scheduler);
        let now = Instant::now();
        for (_, open) in std::mem::take(&mut self.open_waits) {
            self.close_wait(open, now);
        }
        if let Some(since) = self.idle_since.take() {
            self.idle_nanos = self
                .idle_nanos
                .saturating_add(nanos(now.saturating_duration_since(since)));
        }
        // 要求と応答の形で外の実行器へ戻ったまま実行が終わった（呼び直されずに止まった）間も idle である。
        if let Some(returned) = self.returned_at.take() {
            self.idle_nanos = self
                .idle_nanos
                .saturating_add(nanos(now.saturating_duration_since(returned)));
        }
    }

    /// 名前と行に写した中間の形を作る（設計書 06-01「Run profile」の `frames`・`samples`・`truncatedStacks`）。
    /// 補助の関数の枠を除き、除いた後に同じになる列の重みを足す。欄の並びの順は書き出すときに決める。
    /// 原型・命令・組込みの関数・外部の関数が表に無ければ、処理系の不具合の説明を返す。
    #[doc(hidden)]
    pub fn resolve(&self, program: &CompiledProgram) -> Result<RunSamples, String> {
        let mut frames: Vec<ProfileFrame> = Vec::new();
        let mut frame_index: HashMap<ProfileFrame, u32> = HashMap::new();
        let mut stacks: HashMap<(Vec<u32>, Vec<Option<u32>>), u64> = HashMap::new();
        for (raw, weight) in &self.samples {
            let mut indices = Vec::with_capacity(raw.len());
            let mut lines = Vec::with_capacity(raw.len());
            for frame in raw.iter() {
                let Some((resolved, line)) = resolve_frame(program, *frame)? else {
                    continue;
                };
                let index = match frame_index.get(&resolved) {
                    Some(index) => *index,
                    None => {
                        let index = u32::try_from(frames.len())
                            .map_err(|_| "profile frame count exceeds u32")?;
                        frames.push(resolved.clone());
                        frame_index.insert(resolved, index);
                        index
                    }
                };
                indices.push(index);
                lines.push(line);
            }
            let entry = stacks.entry((indices, lines)).or_insert(0);
            *entry = entry.saturating_add(*weight);
        }
        // 割当ての標本の列も同じ枠の表を使う。
        let mut allocations: HashMap<(Vec<u32>, Vec<Option<u32>>), u64> = HashMap::new();
        for (raw, weight) in &self.allocations {
            let mut indices = Vec::with_capacity(raw.len());
            let mut lines = Vec::with_capacity(raw.len());
            for frame in raw.iter() {
                let Some((resolved, line)) = resolve_frame(program, *frame)? else {
                    continue;
                };
                let index = match frame_index.get(&resolved) {
                    Some(index) => *index,
                    None => {
                        let index = u32::try_from(frames.len())
                            .map_err(|_| "profile frame count exceeds u32")?;
                        frames.push(resolved.clone());
                        frame_index.insert(resolved, index);
                        index
                    }
                };
                indices.push(index);
                lines.push(line);
            }
            let entry = allocations.entry((indices, lines)).or_insert(0);
            *entry = entry.saturating_add(*weight);
        }
        let mut waits: HashMap<ResolvedWait, WaitTotals> = HashMap::new();
        for ((kind, raw), totals) in &self.waits {
            let mut indices = Vec::with_capacity(raw.len());
            let mut lines = Vec::with_capacity(raw.len());
            for frame in raw.iter() {
                let Some((resolved, line)) = resolve_frame(program, *frame)? else {
                    continue;
                };
                let index = match frame_index.get(&resolved) {
                    Some(index) => *index,
                    None => {
                        let index = u32::try_from(frames.len())
                            .map_err(|_| "profile frame count exceeds u32")?;
                        frames.push(resolved.clone());
                        frame_index.insert(resolved, index);
                        index
                    }
                };
                indices.push(index);
                lines.push(line);
            }
            let entry = waits.entry((*kind, indices, lines)).or_default();
            entry.count = entry.count.saturating_add(totals.count);
            entry.nanos = entry.nanos.saturating_add(totals.nanos);
        }
        // 操作の名前と、命令のソースと行が同じ行を合わせる（同じ行の二つの呼出し）。
        let mut operations: HashMap<(String, Option<FileId>, Option<u32>), OperationCounts> =
            HashMap::new();
        for (site, counts) in &self.operations {
            let (name, source, line) = resolve_operation(program, *site)?;
            operations
                .entry((name, source, line))
                .or_default()
                .add(*counts);
        }
        let mut externals = Vec::with_capacity(self.externals.len());
        for (index, times) in &self.externals {
            let external = usize::try_from(*index)
                .ok()
                .and_then(|index| program.externals.functions.get(index))
                .ok_or("profile external function is missing")?;
            externals.push(ProfileExternal {
                name: external.spec.function.clone(),
                times: *times,
            });
        }
        Ok(RunSamples {
            frames,
            count: self.count,
            taken: self.taken,
            late: self.late,
            frames_read: self.frames_read,
            stacks: stacks
                .into_iter()
                .map(|((frames, lines), weight)| ProfileStack {
                    frames,
                    lines,
                    weight,
                })
                .collect(),
            truncated_stacks: self.truncated_stacks,
            allocations: allocations
                .into_iter()
                .map(|((frames, lines), weight)| ProfileStack {
                    frames,
                    lines,
                    weight,
                })
                .collect(),
            alloc_samples: self.alloc_samples,
            waits: waits
                .into_iter()
                .map(|((kind, frames, lines), totals)| ProfileWait {
                    kind,
                    frames,
                    lines,
                    count: totals.count,
                    nanos: totals.nanos,
                })
                .collect(),
            externals,
            operations: operations
                .into_iter()
                .map(|((name, source, line), counts)| ProfileOperation {
                    name,
                    source,
                    line,
                    counts,
                })
                .collect(),
            idle_nanos: self.idle_nanos,
            external_nanos: self.external_nanos,
        })
    }
}

// 操作の命令の、操作の名前（`OpInfo.name`）とソースと行。命令に由来の位置が無ければ、ソースと行は両方とも無い。
fn resolve_operation(
    program: &CompiledProgram,
    site: InstrRef,
) -> Result<(String, Option<FileId>, Option<u32>), String> {
    let instr = program
        .proto(site.proto)
        .and_then(|proto| proto.code.get(usize::try_from(site.pc).ok()?))
        .copied()
        .ok_or("profile operation instruction is missing")?;
    let op = match instr.opcode() {
        Some(Opcode::Perform) => OpIdx(u32::from(instr.b())),
        Some(Opcode::Io) => program
            .builtin(BuiltinRefIdx(u32::from(instr.b())))
            .and_then(|builtin| builtin.op)
            .ok_or("profile IO operation is missing")?,
        _ => return Err("profile operation site is not an operation".to_owned()),
    };
    let name = program
        .op(op)
        .ok_or("profile operation is missing")?
        .name
        .clone();
    let (source, line) = report::instr_span(program, site)
        .and_then(|span| Some((Some(span.file), Some(span_line(program, span)?))))
        .unwrap_or((None, None));
    Ok((name, source, line))
}

fn nanos(duration: std::time::Duration) -> u64 {
    u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
}

/// 切替えの位置（呼出しの前の 4 か所と外部の関数の前）で印を見たときの冷たい経路（設計書 02-08「Profiler sampling」）。
/// `time` の形で本当の中断の要求が無ければ、印を消して刻みを取り、0 でなければ呼ぼうとする命令 `at` を葉の位置に
/// 列を記録して、真を返す。呼び出し側は予算を読まず変えずに同じ命令を続ける。重みが 1 を超えた読み取りは遅れとして
/// 数える。測っていない・`calls` の形・本当の中断の要求があるときは何もせず偽を返し、呼び出し側は中断の停止の手順に入る。
#[doc(hidden)]
pub fn sample_at_switch_point(state: &mut RunState, at: InstrRef) -> bool {
    let Some(time) = state
        .profiler
        .as_deref()
        .and_then(|profiler| profiler.time.as_ref())
    else {
        return false;
    };
    if time.interrupt_requested() {
        return false;
    }
    let weight = time.take();
    if weight > 0
        && record_sample(state, at, None, weight).is_some()
        && weight > 1
        && let Some(profiler) = state.profiler.as_deref_mut()
    {
        profiler.late = profiler.late.saturating_add(1);
    }
    true
}

/// 停止の手順の始めに、止めた位置の列を読み、待っている刻みを付ける（設計書 02-08「Profiler sampling」）。
/// 中断の印は読まない。直接の呼出しの形で handler 表の関数が止めた要求（`Process.exit` や `IO` の誤り）では、
/// 要求元のタスクの保存した列を要求の `IO` の命令の位置で読む。そのほかで走っているタスクが無い（行き詰まり、
/// 待っている間の中断、待っていたタスクへ完了を渡すときの誤り）なら刻みを捨てる。読んだ列は手順の間の刻みのために
/// 残す。始めの刻みが 0 なら、読み取りは手順の間に初めて重みが付くときに数える。
pub(crate) fn sample_at_shutdown_start(state: &mut RunState, ctx: &NoGcCtx<'_>) {
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    let stop_task = profiler.stop_task.take();
    let stop_at = profiler.stop_at.take();
    let Some(time) = profiler.time.as_ref() else {
        return;
    };
    let weight = time.take();
    if let Some((task, site)) = stop_task {
        let Some(obj) = crate::vm::dispatch::tasks::object(state, ctx, task)
            .ok()
            .and_then(|value| ctx.host::<TaskObj>(value))
        else {
            return;
        };
        let history = state.scheduling.spawns.get(&task);
        let Some(profiler) = state.profiler.as_deref_mut() else {
            return;
        };
        let read = profiler.read(&obj.stack, history, site, Some(SampleLeaf::BuiltinAt(site)));
        profiler.keep_shutdown(read, weight);
        return;
    }
    if !state.scheduling.active {
        return;
    }
    // 止めた命令。中断の要求では冷たい経路が残した呼ぼうとした命令（無ければ枠に書き戻した位置）。
    let stopped_at = match &state.stopping {
        Some(StopReason::Error(info)) => info.at,
        Some(StopReason::Interrupted) => stop_at,
        _ => None,
    };
    let Some(leaf) = stopped_at.or_else(|| {
        state.frame().ok().map(|frame| InstrRef {
            proto: frame.proto,
            pc: frame.pc,
        })
    }) else {
        return;
    };
    let history = state.scheduling.spawns.get(&state.current_task);
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    let read = profiler.read(&state.stack, history, leaf, None);
    profiler.keep_shutdown(read, weight);
}

/// 冷たい経路が中断の停止の手順に入る前に、呼ぼうとした命令を停止の位置として残す。測っていなければ何もしない。
pub(crate) fn note_stop_at(state: &mut RunState, at: InstrRef) {
    if state.stopping.is_none()
        && let Some(profiler) = state.profiler.as_deref_mut()
    {
        profiler.stop_at = Some(at);
    }
}

/// 直接の呼出しの形で handler 表の関数を呼んだ要求が実行を止めたとき、要求元のタスクと `IO` の命令を停止の手順の
/// 始めの列のために残す。要求と応答の形では、外の実行器へ戻っている間なので残さない（idle の間の停止）。
/// 停止の手順に入った後の要求の処理では残さない。手順の始めの列は手順に入ったときに一度だけ読むためである。
pub(crate) fn note_stop_task(state: &mut RunState, task: TaskId, site: InstrRef) {
    if !state.scheduling.stopping
        && let Some(profiler) = state.profiler.as_deref_mut()
        && profiler.direct_io
    {
        profiler.stop_task = Some((task, site));
    }
}

/// 直ちに終わった組込みの関数の後の冷たい関数（設計書 02-08「Profiler sampling」の組込みの関数の後の読み込み）。
/// 測っていない・`calls` の形では何もしない。本当の中断の要求があれば、標本を取らず標本の要求の印も消さずに戻る。
/// そのほかは刻みを取り、正なら組込みの関数 `builtin` を葉に、命令 `at` の位置で列を記録する。停止の手順に入らない。
/// 印を見たときだけ呼ぶ冷たい経路なので、呼び出し側の組込みの関数の経路に畳み込ませない（`dispatch.rs` の
/// `builtin_flag_raised` と同じ）。
#[cold]
#[inline(never)]
pub(crate) fn sample_after_builtin(state: &mut RunState, at: InstrRef, leaf: SampleLeaf) {
    let Some(time) = state
        .profiler
        .as_deref()
        .and_then(|profiler| profiler.time.as_ref())
    else {
        return;
    };
    if time.interrupt_requested() {
        return;
    }
    let weight = time.take();
    if weight > 0 {
        record_sample(state, at, Some(leaf), weight);
    }
}

// 待っているタスク `task` の保存した列を、命令 `leaf` の位置で読む。結果は `scratch` に置く。
fn read_parked(
    state: &mut RunState,
    ctx: &NoGcCtx<'_>,
    task: TaskId,
    leaf: Option<InstrRef>,
) -> Option<(StackRead, InstrRef)> {
    let obj = crate::vm::dispatch::tasks::object(state, ctx, task)
        .ok()
        .and_then(|value| ctx.host::<TaskObj>(value))?;
    let leaf = match leaf {
        Some(leaf) => leaf,
        None => {
            let top = top_frame(&obj.stack)?;
            InstrRef {
                proto: top.proto,
                pc: top.pc,
            }
        }
    };
    let history = state.scheduling.spawns.get(&task);
    let profiler = state.profiler.as_deref_mut()?;
    let read = profiler.read(&obj.stack, history, leaf, Some(SampleLeaf::BuiltinAt(leaf)));
    Some((read, leaf))
}

// 走っているタスクの一番上の呼出しの枠の、保存した位置の列（`AllocSite::Top`）。
fn read_top(state: &mut RunState) -> Option<StackRead> {
    let at = state.frame().ok().map(|frame| InstrRef {
        proto: frame.proto,
        pc: frame.pc,
    });
    at.and_then(|at| read_running(state, at, false, false))
}

/// 確保が割当ての標本の位置を越えた（設計書 02-09「Profiler measurements」）。重み `weight`（越えた位置の数）を
/// 位置 `site` の列に付ける。命令が組込みか外部の関数を呼ぶなら、その関数を葉にする。走っているタスクの列は、枠を
/// 降ろしている間は辿る区画も読む。待っているタスクへ完了を渡すときは、そのタスクの保存した列を読む。列を読めない
/// （走っているタスクが無い）ときは、知らせを数えて重みを捨てる。読み取りは `truncatedStacks` に一度数え、
/// `samples` の `taken`・`framesRead` には数えない。測っていなければ何もしない。
pub(crate) fn sample_allocation(
    state: &mut RunState,
    ctx: &NoGcCtx<'_>,
    site: AllocSite,
    weight: u64,
) {
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    profiler.alloc_samples = profiler.alloc_samples.saturating_add(1);
    // 組込みか外部の関数の葉は、その関数を呼んだ命令の位置（`At` と、待つ命令の `Parked`）にだけ付ける。`Pushed` と
    // `Top` は関数を実行した位置ではない（積んだ枠を読まない命令の位置か、まだ実行していない枠の始めの位置）ので、
    // その位置の命令が `PRIM`・`IO`・`EXT` でも葉を付けない。
    let read = match site {
        AllocSite::Parked { task, at } => read_parked_at(state, ctx, task, at),
        AllocSite::At(at) => read_running(state, at, false, true),
        AllocSite::Pushed(at) => read_running(state, at, true, false),
        AllocSite::Top => read_top(state),
        AllocSite::BelowTop => {
            let below = state.segment().ok().and_then(|segment| {
                let below = segment.calls.get(segment.calls.len().checked_sub(2)?)?;
                called_at(below.proto, below.pc)
            });
            match below {
                Some(at) => read_running(state, at, true, false),
                None => read_top(state),
            }
        }
    };
    let Some(read) = read else {
        return;
    };
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    if read.truncated {
        profiler.truncated_stacks = profiler.truncated_stacks.saturating_add(1);
    }
    if let Some(existing) = profiler.allocations.get_mut(profiler.scratch.as_slice()) {
        *existing = existing.saturating_add(weight);
    } else {
        profiler
            .allocations
            .insert(profiler.scratch.clone().into_boxed_slice(), weight);
    }
}

// 走っているタスクの列を命令 `at` の位置で読む。走っているタスクが無ければ読まない。`builtin_leaf` なら、その命令が
// 呼ぶ組込みか外部の関数を葉にする。
fn read_running(
    state: &mut RunState,
    at: InstrRef,
    skip_top: bool,
    builtin_leaf: bool,
) -> Option<StackRead> {
    if !state.scheduling.active {
        return None;
    }
    let history = state.scheduling.spawns.get(&state.current_task);
    let unwinding = state
        .unwinding
        .as_ref()
        .map_or(&[][..], |work| work.segments.as_slice());
    let profiler = state.profiler.as_deref_mut()?;
    Some(profiler.read_frames(
        &state.stack,
        unwinding,
        history,
        at,
        builtin_leaf.then_some(SampleLeaf::BuiltinAt(at)),
        skip_top,
    ))
}

// 待っているタスク `task` の保存した列を、待つ命令 `at`（無ければ一番上の枠の保存した位置の一つ前）で読む。
// 保存した列が空なら（渡す相手が走っているタスク）、走っている列を読む。
fn read_parked_at(
    state: &mut RunState,
    ctx: &NoGcCtx<'_>,
    task: TaskId,
    at: Option<InstrRef>,
) -> Option<StackRead> {
    let obj = crate::vm::dispatch::tasks::object(state, ctx, task)
        .ok()
        .and_then(|value| ctx.host::<TaskObj>(value))?;
    let Some(top) = top_frame(&obj.stack) else {
        if task != state.current_task {
            return None;
        }
        let at = match at {
            Some(at) => at,
            None => {
                let frame = state.frame().ok()?;
                called_at(frame.proto, frame.pc)?
            }
        };
        return read_running(state, at, false, true);
    };
    let leaf = match at {
        Some(at) => at,
        None => called_at(top.proto, top.pc)?,
    };
    let history = state.scheduling.spawns.get(&task);
    let profiler = state.profiler.as_deref_mut()?;
    Some(profiler.read(&obj.stack, history, leaf, Some(SampleLeaf::BuiltinAt(leaf))))
}

fn top_frame(stack: &TaskStack) -> Option<&CallFrame> {
    stack
        .segments
        .iter()
        .rev()
        .find_map(|segment| segment.calls.last())
}

/// 直接の呼出しの形で、handler 表の関数が Complete を返した要求の後の読み込み（設計書 02-08「Profiler sampling」）。
/// 列は要求元のタスクの、待っている `IO` の命令 `site` の位置の列で、組込みの関数を葉にする。
pub(crate) fn sample_after_served(
    state: &mut RunState,
    ctx: &NoGcCtx<'_>,
    task: TaskId,
    site: InstrRef,
) {
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    // 直接の呼出しの形の応答の一瞬の待ちは記録しないが、スケジューラはその終わりも残す。待ちに入らずに `IO` を
    // 続ける実行で終わりの記録が溜まらないよう、ここでも締める。
    profiler.drain_waits(&mut state.scheduler);
    let Some(time) = profiler.time.as_ref() else {
        return;
    };
    if !profiler.direct_io || !time.requested() || time.interrupt_requested() {
        return;
    }
    let weight = time.take();
    if weight == 0 {
        return;
    }
    if let Some((read, _)) = read_parked(state, ctx, task, Some(site))
        && let Some(profiler) = state.profiler.as_deref_mut()
    {
        profiler.add_sample(read, weight);
    }
}

/// 走っているタスクが待ちに入る（設計書 02-08「Profiler sampling」の Parking、02-09「Profiler measurements」）。
/// 待つタスクの列を、待つ命令の位置で一度だけ読み、待ちの記録を始め、停止の手順の外なら待っている刻みをその列に
/// 付ける。直接の呼出しの形の `IO` の応答の一瞬の待ちは、記録せず刻みも取らない。枠を降ろしている間は、辿る区画も
/// 列に読む。
pub(crate) fn on_park(state: &mut RunState, reason: WaitReason) {
    let stopping = state.scheduling.stopping;
    let position = park_position(state);
    let task = state.current_task;
    let history = state.scheduling.spawns.get(&task);
    let unwinding = state
        .unwinding
        .as_ref()
        .map_or(&[][..], |work| work.segments.as_slice());
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    if reason == WaitReason::Response && profiler.direct_io {
        return;
    }
    profiler.drain_waits(&mut state.scheduler);
    let Some((leaf, instruction)) = position else {
        return;
    };
    let read = profiler.read_with(
        &state.stack,
        unwinding,
        history,
        leaf,
        instruction.then_some(SampleLeaf::BuiltinAt(leaf)),
    );
    let weight = match profiler.time.as_ref() {
        Some(time) if !stopping => time.take_at_point(false),
        _ => 0,
    };
    if weight > 0 {
        profiler.add_sample(read, weight);
    }
    profiler.open_wait(task, WaitKind::of(reason), read, weight > 0);
}

// 待つ位置と、それが命令の位置か（命令なら、組込みの関数の待ちでその関数を葉にする）。枠を降ろしている間
// （取り消し・停止の手順・E-DropRel の辿り）は辿っている枠、戻りの処理の間（`RETURN`・`ESCAPE` の解放、`handle` の
// 終わりの子タスクの待ち）は処理している枠の位置にする。解放の枠は `with` を開いた命令、`update` とセルの更新の枠は
// 積んだ命令である。`handle` の枠では、その下の呼出しの枠が `handle` を評価したか継続を再開した命令（保存した位置の
// 一つ前）にする（節の中で再開した継続の `handle` の終わりでは、下の枠は節である）。そのほかは走っている枠の待つ
// 命令である。
fn park_position(state: &RunState) -> Option<(InstrRef, bool)> {
    let processed = match &state.unwinding {
        Some(work) => work.segments.last().map(|(segment, _)| segment),
        None if state.returning.is_some() => state.stack.segments.last(),
        None => None,
    };
    let other = processed.and_then(|segment| match segment.top_frame() {
        Some(FrameAt::Other(index)) => segment.others.get(index),
        Some(FrameAt::Call(_)) | None => None,
    });
    if other.is_none() && state.unwinding.is_none() {
        return state.frame().ok().map(|frame| {
            (
                InstrRef {
                    proto: frame.proto,
                    pc: frame.pc,
                },
                true,
            )
        });
    }
    let at = other.and_then(|other| match &other.kind {
        OtherKind::Release { at, .. } | OtherKind::Update { at, .. } => Some(*at),
        OtherKind::CellUpdate(update) => Some(update.at),
        OtherKind::Handle(_) | OtherKind::Drop { .. } => None,
    });
    if let Some(at) = at {
        return Some((at, false));
    }
    // 辿る区画とタスクの積み重ねの一番上の呼出しの枠。
    let top = state
        .unwinding
        .iter()
        .flat_map(|work| work.segments.iter().rev().map(|(segment, _)| segment))
        .chain(state.stack.segments.iter().rev())
        .find_map(|segment| segment.calls.last())?;
    let at = if other.is_some_and(|other| matches!(other.kind, OtherKind::Handle(_))) {
        called_at(top.proto, top.pc)?
    } else {
        InstrRef {
            proto: top.proto,
            pc: top.pc,
        }
    };
    Some((at, false))
}

/// 待っているタスクの待つ理由が変わる（応答の待ちから、handler 表の関数が返した待ちへ）。始まった待ちがあれば、
/// そこまでを前の理由で閉じ、同じ列で新しい理由の待ちを始める。無ければ（直接の呼出しの形で、応答の一瞬の待ちを
/// 記録していない）、これが記録する待ちの始まりなので、保存した列を読み、停止の手順の外なら刻みを付ける。
pub(crate) fn on_repark(state: &mut RunState, ctx: &NoGcCtx<'_>, task: TaskId, to: WaitReason) {
    let stopping = state.scheduling.stopping;
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    profiler.drain_waits(&mut state.scheduler);
    // 直接の呼出しの形で、準備の待ちから要求をやり直す（応答の待ちへ移る）ときは、前の待ちを閉じるだけにする。
    // 応答の一瞬の待ちは数えず、handler 表の関数が待ちを返したら、その待ちを新しく始める（設計書 02-09
    // 「Profiler measurements」）。
    if to == WaitReason::Response && profiler.direct_io {
        if let Some(open) = profiler.open_waits.remove(&task) {
            profiler.close_wait(open, Instant::now());
        }
        return;
    }
    if let Some(open) = profiler.open_waits.remove(&task) {
        let now = Instant::now();
        let frames = open.frames.clone();
        profiler.close_wait(open, now);
        profiler.open_waits.insert(
            task,
            OpenWait {
                kind: WaitKind::of(to),
                frames,
                start: now,
            },
        );
        return;
    }
    let Some((read, _)) = read_parked(state, ctx, task, None) else {
        return;
    };
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    let weight = match profiler.time.as_ref() {
        Some(time) if !stopping => time.take_at_point(false),
        _ => 0,
    };
    if weight > 0 {
        profiler.add_sample(read, weight);
    }
    profiler.open_wait(task, WaitKind::of(to), read, weight > 0);
}

/// VM が外部の完了を待って idle に入る（設計書 02-08「Profiler sampling」の Idle）。待っている刻みは捨てる。
/// 停止の手順の間は、待っている刻みは手順の作業の刻みなので、手順の始めの列に付ける（idle の間の刻みだけを
/// `idle_end` で捨てる。同節の Shutdown）。
pub(crate) fn idle_begin(state: &mut RunState) {
    let stopping = state.scheduling.stopping;
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    if let Some(time) = profiler.time.as_ref() {
        let weight = time.take_at_point(stopping);
        if stopping {
            profiler.add_to_shutdown(weight, false);
        }
    }
    profiler.idle_since = Some(Instant::now());
}

/// idle を終える。idle の時間を足し、idle の間の刻みを捨てる。
pub(crate) fn idle_end(state: &mut RunState) {
    let stopping = state.scheduling.stopping;
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    if let Some(since) = profiler.idle_since.take() {
        profiler.idle_nanos = profiler.idle_nanos.saturating_add(nanos(since.elapsed()));
    }
    if let Some(time) = profiler.time.as_ref() {
        let _discarded = time.take_at_point(stopping);
    }
}

/// 要求と応答の形で、VM の実行の関数が要求を外の実行器へ返す。戻っている間は idle である（設計書 02-08
/// 「Profiler sampling」の Idle）。`idle_begin` と同じく、待っている刻みは捨てる。停止の手順の間は、待っている
/// 刻みは手順の作業の刻みなので、手順の始めの列に付ける（戻っている間の刻みだけを `resume_from_executor` で
/// 捨てる。同節の Shutdown）。
pub(crate) fn return_to_executor(state: &mut RunState) {
    let stopping = state.scheduling.stopping;
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    if let Some(time) = profiler.time.as_ref() {
        let weight = time.take_at_point(stopping);
        if stopping {
            profiler.add_to_shutdown(weight, false);
        }
    }
    profiler.returned_at = Some(Instant::now());
}

/// VM の実行の関数が呼び直された。外の実行器へ戻っていた間を idle に足し、その間の刻みを捨てる。直接の呼出しの
/// 形かどうかを記録する。
pub(crate) fn resume_from_executor(state: &mut RunState, direct: bool) {
    let stopping = state.scheduling.stopping;
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    profiler.direct_io = direct;
    if let Some(returned) = profiler.returned_at.take() {
        profiler.idle_nanos = profiler
            .idle_nanos
            .saturating_add(nanos(returned.elapsed()));
        if let Some(time) = profiler.time.as_ref() {
            let _discarded = time.take_at_point(stopping);
        }
    }
}

/// 回収を終えた安全点（設計書 02-08「Profiler sampling」の Collection）。待っている刻みを `<gc>` の葉で記録する。
/// 停止の手順の間は、手順の始めの列の上に `<gc>` を足して記録する（始めの列が無ければ捨てる）。走っている
/// タスクの無い境界の回収では、`<gc>` の一枠の列にする。
#[doc(hidden)]
pub fn after_collection(state: &mut RunState) {
    let stopping = state.scheduling.stopping;
    let active = state.scheduling.active;
    let leaf = state.frame().ok().map(|frame| InstrRef {
        proto: frame.proto,
        pc: frame.pc,
    });
    let history = state.scheduling.spawns.get(&state.current_task);
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    let Some(time) = profiler.time.as_ref() else {
        return;
    };
    let weight = time.take_at_point(stopping);
    if weight == 0 {
        return;
    }
    if stopping {
        profiler.add_to_shutdown(weight, true);
        return;
    }
    match leaf {
        Some(leaf) if active => {
            let read = profiler.read(&state.stack, history, leaf, Some(SampleLeaf::Gc));
            profiler.add_sample(read, weight);
        }
        _ => {
            profiler.scratch.clear();
            profiler.scratch.push(RawFrame::Gc);
            profiler.add_sample(StackRead::default(), weight);
        }
    }
}

/// 外部の関数の呼出しが返った（値でも、トラップ・燃料切れ・中断でも。設計書 02-08「Profiler sampling」の
/// External call、02-09「Profiler measurements」）。呼出しの数と時間を足し、待っている刻みを外部の関数の葉で
/// 呼んだ命令 `at` の位置の列に付ける。
pub(crate) fn after_external(
    state: &mut RunState,
    at: InstrRef,
    external: u32,
    elapsed: std::time::Duration,
    guest_nanos: u64,
) {
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    let elapsed = nanos(elapsed);
    let entry = profiler.externals.entry(external).or_default();
    entry.calls = entry.calls.saturating_add(1);
    entry.nanos = entry.nanos.saturating_add(elapsed);
    entry.guest_nanos = entry.guest_nanos.saturating_add(guest_nanos.min(elapsed));
    profiler.external_nanos = profiler.external_nanos.saturating_add(elapsed);
    let Some(time) = profiler.time.as_ref() else {
        return;
    };
    let weight = time.take_at_point(false);
    if weight > 0 {
        record_sample(state, at, Some(SampleLeaf::External(external)), weight);
    }
}

// 呼出しの回数の標本（設計書 02-08「Profiler sampling」の呼出しの回数の標本の手順 1〜4）。以下の口は全て
// 遅い経路・切替え・最初のタスクの始まりにあり、振り分けのループの速い経路には無い。測らない実行と時間の標本では
// 何もしない。

// 区切りの位置（手順 2）。数え下げが走っているタスクの予算以下なら、予算を切り分ける。その後の割り当てを記録する。
fn arm(state: &mut RunState) {
    let budget = &mut state.budget;
    let Some(calls) = state
        .profiler
        .as_deref_mut()
        .and_then(|profiler| profiler.calls.as_mut())
    else {
        return;
    };
    budget.carve(calls.countdown);
    calls.armed = Some(budget.allowance());
}

// 区切りから後に速い経路が数えた呼出しの数（区切りで記録した割り当てと今の割り当ての差）だけ数え下げを減らし、
// 区切りを外す（手順 3）。
fn count_fast(state: &mut RunState) {
    let allowance = state.budget.allowance();
    let Some(calls) = state
        .profiler
        .as_deref_mut()
        .and_then(|profiler| profiler.calls.as_mut())
    else {
        return;
    };
    if let Some(armed) = calls.armed.take() {
        calls.countdown = calls
            .countdown
            .saturating_sub(armed.saturating_sub(allowance));
    }
}

// 呼出し一つを数える（退避から一つ使った呼出しか、譲った後に再開した呼出し。手順 3）。数え下げが 0 になったら、
// 呼ぶ命令 `site` の列を重み 1 の標本として記録し、次の数え下げを引く（手順 4）。
fn count_one(state: &mut RunState, site: InstrRef) {
    let Some(calls) = state
        .profiler
        .as_deref_mut()
        .and_then(|profiler| profiler.calls.as_mut())
    else {
        return;
    };
    calls.countdown = calls.countdown.saturating_sub(1);
    if calls.countdown > 0 {
        return;
    }
    calls.countdown = calls.draw();
    record_sample(state, site, None, 1);
}

/// 最初のタスク（`main` か試験の関数）の始まり。区切りの位置である。
pub(crate) fn calls_at_start(state: &mut RunState) {
    arm(state);
}

/// 遅い経路の終わり（設計書 02-08「Task switching」の手順 3.2）を、呼出しの回数を数えながら行う。区切りから後に
/// 速い経路が数えた呼出しを数え、退避を戻して続けるなら、その呼出し（`site` の命令）を一つ数えてから区切る。
/// 予算を使い切って譲るなら、呼出しは再開するときに数える。`calls` の形でなければ予算の手順だけを行う。
pub(crate) fn finish_slow_path(state: &mut RunState, initial: u32, site: InstrRef) -> SlowPathEnd {
    if !state
        .profiler
        .as_deref()
        .is_some_and(|profiler| profiler.calls.is_some())
    {
        return state.budget.finish_slow(initial);
    }
    count_fast(state);
    let end = state.budget.finish_slow(initial);
    if end == SlowPathEnd::Continue {
        count_one(state, site);
        arm(state);
    }
    end
}

/// 走っているタスクが待ちに入るか終わって切り替わる。区切りから後に速い経路が数えた呼出しを数える。譲るときは
/// 遅い経路の終わりで数え終えている。
pub(crate) fn calls_at_switch_out(state: &mut RunState) {
    count_fast(state);
}

/// タスクへ切り替えた（回収の知らせと取り消しの手順の始まりの後）。譲って飛ばした呼出しを再開するタスク
/// （`precall_done` がその命令を指す）なら、その呼出しを一つ数えてから区切る。取り消しの手順に入ったタスクは
/// 呼出しを再開しないので数えない（`precall_done` は空である）。
pub(crate) fn calls_at_switch_in(state: &mut RunState) {
    if !state
        .profiler
        .as_deref()
        .is_some_and(|profiler| profiler.calls.is_some())
    {
        return;
    }
    if let Some(site) = resumed_site(state) {
        count_one(state, site);
    }
    arm(state);
}

/// 回収のやり直しの印 `precall_done` が指す呼出しの、標本の位置。版の不一致で呼び直すセルの更新では、印は
/// 更新の関数の `RETURN` の命令なので、セルの更新の枠の `UPDATE` の命令にする（設計書 02-08「Profiler sampling」）。
pub(crate) fn resumed_site(state: &RunState) -> Option<InstrRef> {
    let marker = state.precall_done?;
    if state
        .returning
        .as_ref()
        .is_some_and(|work| work.at == marker)
        && let Some(OtherKind::CellUpdate(update)) = state
            .stack
            .segments
            .last()
            .and_then(|segment| segment.others.last())
            .map(|other| &other.kind)
    {
        return Some(update.at);
    }
    Some(marker)
}

/// 言語の節を呼んだ（設計書 02-08「Profiler sampling」の操作の回数）。`at` は操作の命令で、`captured` なら継続を
/// 捕えた節、そうでなければ直接の再開の継続を受けた節である。振り分けのループの速い経路の外にある。
#[cold]
#[inline(never)]
pub(crate) fn count_clause(state: &mut RunState, at: InstrRef, captured: bool) {
    let Some(profiler) = state.profiler.as_deref_mut() else {
        return;
    };
    let counts = profiler.operations.entry(at).or_default();
    counts.clauses = counts.clauses.saturating_add(1);
    if captured {
        counts.captured = counts.captured.saturating_add(1);
    } else {
        counts.direct = counts.direct.saturating_add(1);
    }
}

/// 捕えた継続の区画の一番上の操作の命令（一番上の区画の一番上の呼出しの枠が保存した位置の一つ前）。継続の再開と
/// 捨てた継続を、この命令に付ける（設計書 02-08「Profiler sampling」）。
pub(crate) fn captured_operation(segments: &[Segment]) -> Option<InstrRef> {
    let top = segments.last()?.calls.last()?;
    called_at(top.proto, top.pc)
}

/// 捕えた継続を `resume` で再開した。`site` は継続の一番上の操作の命令である。
#[cold]
#[inline(never)]
pub(crate) fn count_resume(state: &mut RunState, site: InstrRef) {
    if let Some(profiler) = state.profiler.as_deref_mut() {
        let counts = profiler.operations.entry(site).or_default();
        counts.resumed = counts.resumed.saturating_add(1);
    }
}

/// 捕えた継続を再開せずに捨てた（節が `resume` を呼ばずに終わった E-DropRel、その辿りの中の継続、取り消し）。
/// 停止の手順が捨てた継続は数えない（呼び出し側が原因で分ける）。
#[cold]
#[inline(never)]
pub(crate) fn count_drop(state: &mut RunState, site: Option<InstrRef>) {
    if let Some(profiler) = state.profiler.as_deref_mut()
        && let Some(site) = site
    {
        let counts = profiler.operations.entry(site).or_default();
        counts.dropped = counts.dropped.saturating_add(1);
    }
}

// 一番上でない枠の位置。枠は呼んだ命令の次の命令を保存しているので、その一つ前が呼んだ命令（`CALL`・`HANDLE`・
// `PERFORM`・`FORCE`・`UPDATE`・`RESUME` など）である。末尾呼出しが上の枠を置き換えても、この枠の保存した位置は
// 変わらない（設計書 02-08「Profiler sampling」）。
fn called_at(proto: ProtoIdx, pc: u32) -> Option<InstrRef> {
    pc.checked_sub(1).map(|pc| InstrRef { proto, pc })
}

/// 走っているタスクの、命令 `leaf` の位置の列を読み、重み `weight` の標本として記録する
/// （設計書 02-08「Profiler sampling」）。測っていなければ何もしない。
#[doc(hidden)]
pub fn record_sample(
    state: &mut RunState,
    leaf: InstrRef,
    extra: Option<SampleLeaf>,
    weight: u64,
) -> Option<StackRead> {
    let history = state.scheduling.spawns.get(&state.current_task);
    let profiler = state.profiler.as_deref_mut()?;
    let read = profiler.read(&state.stack, history, leaf, extra);
    profiler.add_sample(read, weight);
    Some(read)
}

// 一つの読み取りで、枠の番号の範囲ごとに読む枠を書き出す。
struct Reader<'a> {
    out: &'a mut Vec<RawFrame>,
    // 根の側に残す枠の数。切らないときは全体の数
    root_keep: usize,
    // 葉の側の始まりの番号。切らないときは全体の数
    leaf_start: usize,
    truncated: bool,
    omitted: u32,
    gap_written: bool,
    frames_read: u32,
}

impl Reader<'_> {
    fn gap_before_leaf_side(&mut self) {
        if self.truncated && !self.gap_written {
            self.out.push(RawFrame::Truncated(self.omitted));
            self.gap_written = true;
        }
    }

    // 番号 `first` から始まる `len` 枠の並びのうち、読む枠だけを添字で引いて書き出す。
    // `frame(i)` は並びの中の `i` 番目の原型と位置を返す。各枠は自分の位置を持つので、読む枠のほかは読まない。
    fn block(
        &mut self,
        first: usize,
        len: usize,
        frame: impl Fn(usize) -> Option<(ProtoIdx, Option<InstrRef>)>,
    ) {
        let end = first.saturating_add(len);
        // 根の側の範囲
        let root_end = end.min(self.root_keep);
        for index in first..root_end {
            let Some((proto, at)) = index.checked_sub(first).and_then(&frame) else {
                continue;
            };
            self.frames_read = self.frames_read.saturating_add(1);
            self.out.push(RawFrame::Call { proto, at });
        }
        // 葉の側の範囲
        let leaf_first = first.max(self.leaf_start).max(root_end);
        for index in leaf_first..end {
            let Some((proto, at)) = index.checked_sub(first).and_then(&frame) else {
                continue;
            };
            self.gap_before_leaf_side();
            self.frames_read = self.frames_read.saturating_add(1);
            self.out.push(RawFrame::Call { proto, at });
        }
    }

    // 番号 `boundary` の前（起動したタスクの記録の最後の枠の後）に `<task>` を置く。両隣の枠のどちらかを読むときだけ置く
    // （設計書 02-08「Profiler sampling」の手順 4）。前の枠が根の側なら `<truncated m>` の前、後の枠が葉の側なら
    // `<truncated m>` の後に置く。記録の後には走っているタスクの枠が必ずあるので、`boundary` は全体の数より小さい。
    // 両方とも読まないときは示さず、`m` にも数えない。
    fn task_marker(&mut self, boundary: usize, total: usize) {
        if boundary >= total {
            return;
        }
        if boundary > 0 && boundary <= self.root_keep {
            self.out.push(RawFrame::Task);
        } else if boundary >= self.leaf_start {
            self.gap_before_leaf_side();
            self.out.push(RawFrame::Task);
        }
    }
}

/// プロファイルの枠の種類（設計書 06-01「Run profile」の `frames` の `kind`）。並びは同節の順。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ProfileFrameKind {
    Function,
    Lambda,
    Method,
    Handle,
    Clause,
    Lazy,
    Builtin,
    External,
    Gc,
    Task,
    Test,
    Truncated,
}

impl ProfileFrameKind {
    /// JSON の `kind` の文字列
    pub fn as_str(self) -> &'static str {
        match self {
            ProfileFrameKind::Function => "function",
            ProfileFrameKind::Lambda => "lambda",
            ProfileFrameKind::Method => "method",
            ProfileFrameKind::Handle => "handle",
            ProfileFrameKind::Clause => "clause",
            ProfileFrameKind::Lazy => "lazy",
            ProfileFrameKind::Builtin => "builtin",
            ProfileFrameKind::External => "external",
            ProfileFrameKind::Gc => "gc",
            ProfileFrameKind::Task => "task",
            ProfileFrameKind::Test => "test",
            ProfileFrameKind::Truncated => "truncated",
        }
    }
}

/// 名前と行に写した枠（設計書 06-01「Run profile」の `frames` の一要素）。欄が全て等しい枠は一つにする。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct ProfileFrame {
    pub name: String,
    pub kind: ProfileFrameKind,
    /// 枠の関数・ラムダ・`handle`・`lazy` を書いたソース。その実行のソースの表のファイルの番号で、
    /// 書き出すときに `sources` の識別子にする。原文の無い枠では `None`
    pub source: Option<FileId>,
    /// 枠の関数などを書いた行。原文の無い枠では `None`
    pub line: Option<u32>,
    /// `truncated` の枠の、読まなかった呼出しの枠の数
    pub omitted: Option<u32>,
}

/// 名前と行に写した列（`frames` の添字の並びと、各枠の命令の行）と重み。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ProfileStack {
    pub frames: Vec<u32>,
    pub lines: Vec<Option<u32>>,
    pub weight: u64,
}

/// 一つの実行の標本を、名前と行に写した中間の形（設計書 06-01「Run profile」の `frames`・`samples`・
/// `truncatedStacks`）。コンパイル済みのプログラムを参照しないので、プログラムを捨てた後も合わせられる。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RunSamples {
    pub frames: Vec<ProfileFrame>,
    pub count: u64,
    pub taken: u64,
    pub late: u64,
    pub frames_read: u64,
    pub stacks: Vec<ProfileStack>,
    pub truncated_stacks: u64,
    /// 割当ての標本の列（`allocations.stacks`。重みは越えた標本の位置の数）
    pub allocations: Vec<ProfileStack>,
    /// 受け取った割当ての標本の知らせの数（`allocations.samples`）
    pub alloc_samples: u64,
    /// 待つ理由と列ごとの待ち（`waits`）
    pub waits: Vec<ProfileWait>,
    /// 外部の関数ごとの呼出し（`externals`）
    pub externals: Vec<ProfileExternal>,
    /// 操作の名前と命令の位置ごとの回数。並びは書き出すときに決める
    pub operations: Vec<ProfileOperation>,
    /// idle の時間（ナノ秒。`totals.idle`）
    pub idle_nanos: u64,
    /// 外部の関数の呼出しの時間（ナノ秒。`totals.external`）
    pub external_nanos: u64,
}

// 名前と行に写した待ちの理由と列（枠の添字と行）。
type ResolvedWait = (WaitKind, Vec<u32>, Vec<Option<u32>>);

/// 名前と行に写した待ちの列と、その数と時間（設計書 06-01「Run profile」の `waits` の一行）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ProfileWait {
    pub kind: WaitKind,
    pub frames: Vec<u32>,
    pub lines: Vec<Option<u32>>,
    pub count: u64,
    /// 待った時間の和（ナノ秒）
    pub nanos: u64,
}

/// 効果の操作の名前と命令の位置ごとの回数（設計書 06-01「Run profile」の `operations`）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ProfileOperation {
    /// 操作の名前（`OpInfo.name`）
    pub name: String,
    /// 命令のソース。由来の位置が無ければ `None`
    pub source: Option<FileId>,
    /// 命令の行
    pub line: Option<u32>,
    pub counts: OperationCounts,
}

/// 外部の関数の名前と呼出しの数と時間（設計書 06-01「Run profile」の `externals` の一行）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ProfileExternal {
    pub name: String,
    pub times: ExternalTimes,
}

/// 一つの実行の測った結果。名前と行に写した標本と、時間・回収・確保の合計を持ち、コンパイル済みのプログラムを
/// 参照しない（設計書 02-09「Profiler measurements」）。CLI がこれらを合わせてプロファイルを書く。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RunProfile {
    pub config: ProfilerConfig,
    pub samples: RunSamples,
    /// VM の実行の時間（ナノ秒。`totals.wall`）
    pub wall_nanos: u64,
    /// 回収の停止の時間の合計（ナノ秒。`totals.gc`）
    pub gc_nanos: u64,
    /// 回収の回数（`totals.collections`）
    pub collections: u64,
    /// ヒープが確保した量の合計（`allocations.totalBytes`）
    pub allocated_bytes: u64,
    /// 資源の不足で止まったか（`end.kind` の `resourceExhausted` と `runtimeError` を分ける）
    pub resource_exhausted: bool,
}

/// 枠の名前の文字列（設計書 06-01「Run profile」の枠の名前の規則）。
pub mod text {
    pub const LAMBDA: &str = "<lambda>";
    pub const HANDLE: &str = "<handle>";
    pub const CASE: &str = "<case {operation}>";
    pub const LAZY: &str = "<lazy>";
    pub const TASK: &str = "<task>";
    pub const GC: &str = "<gc>";
    pub const TRUNCATED: &str = "<truncated {omitted}>";
}

// 一枠を名前と行に写す。補助の関数の枠は `None`（示さない）。
fn resolve_frame(
    program: &CompiledProgram,
    frame: RawFrame,
) -> Result<Option<(ProfileFrame, Option<u32>)>, String> {
    let synthesized = |name: String, kind: ProfileFrameKind, omitted: Option<u32>| {
        Ok(Some((
            ProfileFrame {
                name,
                kind,
                source: None,
                line: None,
                omitted,
            },
            None,
        )))
    };
    match frame {
        RawFrame::Call { proto, at } => {
            let prototype = program.proto(proto).ok_or("profile prototype is missing")?;
            // 名前は呼出しの履歴と同じ規則で作る（設計書 02-07「Prototype names and origin kinds」）。
            let Some(name) = report::frame_name(program, proto) else {
                if prototype.origin == ProtoOrigin::StdlibHelper {
                    return Ok(None);
                }
                return Err("profile prototype has no source span".to_owned());
            };
            let name = match name {
                FrameName::Named(name) => name,
                FrameName::Lambda(_) => text::LAMBDA.to_owned(),
                FrameName::Handle(_) => text::HANDLE.to_owned(),
                FrameName::Case { operation, .. } => text::CASE.replace("{operation}", &operation),
                FrameName::Lazy(_) => text::LAZY.to_owned(),
            };
            let kind = match prototype.origin {
                ProtoOrigin::UserFn | ProtoOrigin::BuiltinValue => ProfileFrameKind::Function,
                ProtoOrigin::UserMethod => ProfileFrameKind::Method,
                // 標準ライブラリの実装のメソッドは、利用者のメソッドと同じ `型クラス[型].メソッド` の名前を持ち、
                // 関数の名前は `[` を含まない（設計書 02-07「Prototype names and origin kinds」）。
                ProtoOrigin::StdlibPublic if prototype.name.contains('[') => {
                    ProfileFrameKind::Method
                }
                ProtoOrigin::StdlibPublic => ProfileFrameKind::Function,
                ProtoOrigin::UserLambda => ProfileFrameKind::Lambda,
                ProtoOrigin::UserHandleBody => ProfileFrameKind::Handle,
                ProtoOrigin::UserHandleClause => ProfileFrameKind::Clause,
                ProtoOrigin::UserLazy => ProfileFrameKind::Lazy,
                ProtoOrigin::StdlibHelper => return Ok(None),
            };
            // 関数とメソッドは定義の位置、ラムダ・`handle`・節・`lazy` は書いた位置を使う。
            // ソースと行は両方あるか両方とも無い。
            let (source, line) = prototype
                .span
                .or(prototype.definition)
                .and_then(|span| Some((Some(span.file), Some(span_line(program, span)?))))
                .unwrap_or((None, None));
            let position = at
                .and_then(|at| report::instr_span(program, at))
                .and_then(|span| span_line(program, span));
            Ok(Some((
                ProfileFrame {
                    name,
                    kind,
                    source,
                    line,
                    omitted: None,
                },
                position,
            )))
        }
        RawFrame::Task => synthesized(text::TASK.to_owned(), ProfileFrameKind::Task, None),
        RawFrame::Truncated(omitted) => synthesized(
            text::TRUNCATED.replace("{omitted}", &omitted.to_string()),
            ProfileFrameKind::Truncated,
            Some(omitted),
        ),
        RawFrame::Gc => synthesized(text::GC.to_owned(), ProfileFrameKind::Gc, None),
        RawFrame::Builtin(builtin) => {
            let name =
                report::builtin_name(program, builtin).ok_or("profile builtin is missing")?;
            synthesized(name.to_owned(), ProfileFrameKind::Builtin, None)
        }
        RawFrame::BuiltinAt(at) => {
            let instr = program
                .proto(at.proto)
                .and_then(|proto| proto.code.get(usize::try_from(at.pc).ok()?))
                .copied()
                .ok_or("profile wait instruction is missing")?;
            if instr.opcode() == Some(Opcode::Ext) {
                let operands = program
                    .external_call_operands(instr)
                    .ok_or("profile external reference is missing")?;
                return resolve_frame(program, RawFrame::External(operands.external));
            }
            if !matches!(instr.opcode(), Some(Opcode::Prim | Opcode::Io)) {
                return Ok(None);
            }
            let builtin = BuiltinRefIdx(u32::from(instr.b()));
            let name =
                report::builtin_name(program, builtin).ok_or("profile builtin is missing")?;
            synthesized(name.to_owned(), ProfileFrameKind::Builtin, None)
        }
        RawFrame::External(external) => {
            let external = usize::try_from(external)
                .ok()
                .and_then(|index| program.externals.functions.get(index))
                .ok_or("profile external function is missing")?;
            synthesized(
                external.spec.function.clone(),
                ProfileFrameKind::External,
                None,
            )
        }
    }
}

fn span_line(program: &CompiledProgram, span: benitoite_core::base::Span) -> Option<u32> {
    Some(program.sources.get(span.file)?.line_of(span.start))
}

#[cfg(test)]
mod tests;
