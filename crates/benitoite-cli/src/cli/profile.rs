//! 実行のプロファイルの組み立てと書き出し（設計書 06-01「Run profile」「Folded stacks」「Profiler options」、
//! 02-09「Profiler measurements」）。
//!
//! 二段で作る。一段目は、一回の実行の測った結果（VM が名前と行に写した形）を、ソースの識別子まで解いた中間の形
//! （`ProfilePart`）にする。中間の形はコンパイル済みのプログラムもソースの表も参照しないので、`test` は入口ごとに
//! プログラムを捨てた後で合わせられる。二段目は、中間の形を合わせ、06-01 の順に並べて書く。

use std::collections::HashMap;
use std::io::Write;

use benitoite_core::base::{FileId, SourceKind, SourceTable};
use benitoite_core::diag::render::escape_terminal_controls;
use benitoite_core::pipeline::check_profile::{CheckClock, CheckProfile};
use benitoite_core::typeck::refine_check::LeafClass;
use benitoite_vm::vm::profile::{
    ExternalTimes, OperationCounts, ProfileFrameKind, ProfilerConfig, RunProfile, SamplingMode,
    WaitKind,
};
use serde_json::{Value, json};

use super::profiler::{ProfileFile, ProfileFormat};
use super::text;

/// 呼出しの回数の標本の生成器の種（`sampling.seed`。`calls` の形だけ書く）。VM の生成器が使う種と同じ値である
pub const CALLS_SEED: u32 = benitoite_vm::vm::profile::CALLS_SEED;
/// 割当ての標本の生成器の種（`allocations.seed`）。VM がヒープの割当ての標本に渡す種と同じ値である
pub const ALLOC_SEED: u32 = benitoite_vm::vm::profile::ALLOC_SEED;
/// `summary` の行の上限
const SUMMARY_ROWS: usize = 30;

/// `run` の終わり方（06-01「Run profile」の `end.kind`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EndKind {
    Completed,
    MainError,
    RuntimeError,
    ResourceExhausted,
    Exit,
    Interrupted,
    CheckError,
    InternalError,
}

impl EndKind {
    fn as_str(self) -> &'static str {
        match self {
            EndKind::Completed => "completed",
            EndKind::MainError => "mainError",
            EndKind::RuntimeError => "runtimeError",
            EndKind::ResourceExhausted => "resourceExhausted",
            EndKind::Exit => "exit",
            EndKind::Interrupted => "interrupted",
            EndKind::CheckError => "checkError",
            EndKind::InternalError => "internalError",
        }
    }

    /// 実行の前に終わった起動の終わり方を、終了状態から決める。2 は検査の誤り（実装の上限を含む）、3 は処理系の
    /// 不具合、ほかは実行の前の実行時の誤り（引数の符号化や出力の失敗）とする。
    pub fn before_execution(exit_code: u8) -> EndKind {
        match exit_code {
            benitoite_vm::runtime::run::EXIT_CHECK => EndKind::CheckError,
            benitoite_vm::runtime::run::EXIT_INTERNAL => EndKind::InternalError,
            _ => EndKind::RuntimeError,
        }
    }

    /// `check` の終わり方を終了状態から決める（06-01「Check profile」の `end.kind`）。0 は `completed`、3 は
    /// `internalError`、ほかは `checkError` とする。
    pub fn of_check(exit_code: u8) -> EndKind {
        match exit_code {
            benitoite_vm::runtime::run::EXIT_OK => EndKind::Completed,
            benitoite_vm::runtime::run::EXIT_INTERNAL => EndKind::InternalError,
            _ => EndKind::CheckError,
        }
    }

    /// 実行の終わり方から決める。
    pub fn of_run(end: &benitoite_vm::runtime::run::RunEnd) -> EndKind {
        use benitoite_vm::runtime::run::EndKind as Run;
        match end.end {
            // `main` が返った後の最後の出力の転送が失敗した（終了状態 1）は、実行時の誤りである
            // （06-01「Exit status」）。`Result.Error` の後の失敗は `mainError` のまま。
            Run::Returned if end.exit_code != benitoite_vm::runtime::run::EXIT_OK => {
                EndKind::RuntimeError
            }
            Run::Returned => EndKind::Completed,
            Run::MainError => EndKind::MainError,
            Run::Stopped
                if end
                    .profile
                    .as_ref()
                    .is_some_and(|profile| profile.resource_exhausted) =>
            {
                EndKind::ResourceExhausted
            }
            Run::Stopped => EndKind::RuntimeError,
            Run::Exited(_) => EndKind::Exit,
            Run::Interrupted => EndKind::Interrupted,
            Run::CheckFailed | Run::Internal => EndKind::InternalError,
        }
    }
}

// 中間の形の枠。ソースは `sources` の中の位置と識別子に解いてある。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct PartFrame {
    name: String,
    kind: ProfileFrameKind,
    // (`sources` の中の位置, 識別子)
    source: Option<(usize, String)>,
    line: Option<u32>,
    omitted: Option<u32>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct PartStack {
    frames: Vec<u32>,
    lines: Vec<Option<u32>>,
    weight: u64,
}

// 中間の形の待ち。列の添字はその中間の形の `frames` を指す。
#[derive(Clone, PartialEq, Eq, Debug)]
struct PartWait {
    kind: WaitKind,
    frames: Vec<u32>,
    lines: Vec<Option<u32>>,
    count: u64,
    nanos: u64,
}

// 中間の形の操作の行。ソースは枠と同じく `sources` の中の位置と識別子に解いてある。
#[derive(Clone, PartialEq, Eq, Debug)]
struct PartOperation {
    name: String,
    source: Option<(usize, String)>,
    line: Option<u32>,
    counts: OperationCounts,
}

/// 一回の実行の、ソースの識別子まで解いた中間の形。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ProfilePart {
    frames: Vec<PartFrame>,
    // `test` の一つの試験の `<test …>` の枠の `frames` の中の添字（`run` では無い）
    test: Option<u32>,
    stacks: Vec<PartStack>,
    // 割当ての標本の列と、受け取った知らせの数
    alloc_stacks: Vec<PartStack>,
    alloc_samples: u64,
    count: u64,
    taken: u64,
    late: u64,
    frames_read: u64,
    truncated_stacks: u64,
    waits: Vec<PartWait>,
    externals: Vec<(String, ExternalTimes)>,
    operations: Vec<PartOperation>,
    wall_nanos: u64,
    gc_nanos: u64,
    idle_nanos: u64,
    external_nanos: u64,
    collections: u64,
    allocated_bytes: u64,
}

/// 一段目: 一回の実行の結果を中間の形にする。`target_id` は `sources` の識別子の接頭辞（`run` は `t0`）。
pub fn part(profile: &RunProfile, sources: &SourceTable, target_id: &str) -> ProfilePart {
    part_at(profile, sources, target_id, 0)
}

/// `test` の一つの試験の `<test …>` の枠（06-01「Run profile」の枠の名前）。`source` と `line` は試験を書いた位置。
pub struct TestFrame {
    pub name: String,
    pub source: Option<FileId>,
    pub line: Option<u32>,
}

/// `test` の一段目: 一つの試験の実行の結果を中間の形にし、全ての列（標本・割当て・待ち）の根の前に、行の無い
/// `<test …>` の枠を置く（06-01「Run profile」の枠の名前）。根の枠は末尾呼出しで試験の関数の枠を置き換えた枠の
/// こともあるので、根の枠を替えずに前に足す。`offset` は、この入口のソースの表の前に `sources` に並んだソースの
/// 数である。実行が測った結果を返さなかった試験（`profile` が無い）は、枠だけを持つ。
pub fn test_part(
    profile: Option<&RunProfile>,
    sources: &SourceTable,
    target_id: &str,
    offset: usize,
    test: &TestFrame,
) -> ProfilePart {
    let mut part = profile.map_or_else(ProfilePart::default, |profile| {
        part_at(profile, sources, target_id, offset)
    });
    let source = test.source.and_then(|file| {
        Some((
            sources
                .iter()
                .position(|(id, _)| id == file)?
                .saturating_add(offset),
            super::check_report::source_id(target_id, file),
        ))
    });
    let index = u32::try_from(part.frames.len()).unwrap_or(u32::MAX);
    part.frames.push(PartFrame {
        name: test.name.clone(),
        kind: ProfileFrameKind::Test,
        line: source.as_ref().and(test.line),
        source,
        omitted: None,
    });
    part.test = Some(index);
    for stack in part.stacks.iter_mut().chain(part.alloc_stacks.iter_mut()) {
        stack.frames.insert(0, index);
        stack.lines.insert(0, None);
    }
    for wait in &mut part.waits {
        wait.frames.insert(0, index);
        wait.lines.insert(0, None);
    }
    part
}

// 一段目の本体。`offset` は `sources` の中の位置に足す数（`run` は 0）。
fn part_at(
    profile: &RunProfile,
    sources: &SourceTable,
    target_id: &str,
    offset: usize,
) -> ProfilePart {
    let positions: HashMap<_, _> = sources
        .iter()
        .enumerate()
        .map(|(position, (file, _))| (file, position.saturating_add(offset)))
        .collect();
    let frames = profile
        .samples
        .frames
        .iter()
        .map(|frame| {
            // ソースと行は両方あるか両方とも無い。ソースが表に無ければ行も書かない。
            let source = frame.source.and_then(|file| {
                Some((
                    *positions.get(&file)?,
                    super::check_report::source_id(target_id, file),
                ))
            });
            let line = source.as_ref().and(frame.line);
            PartFrame {
                name: frame.name.clone(),
                kind: frame.kind,
                source,
                line,
                omitted: frame.omitted,
            }
        })
        .collect();
    ProfilePart {
        frames,
        test: None,
        stacks: profile
            .samples
            .stacks
            .iter()
            .map(|stack| PartStack {
                frames: stack.frames.clone(),
                lines: stack.lines.clone(),
                weight: stack.weight,
            })
            .collect(),
        alloc_stacks: profile
            .samples
            .allocations
            .iter()
            .map(|stack| PartStack {
                frames: stack.frames.clone(),
                lines: stack.lines.clone(),
                weight: stack.weight,
            })
            .collect(),
        alloc_samples: profile.samples.alloc_samples,
        count: profile.samples.count,
        taken: profile.samples.taken,
        late: profile.samples.late,
        frames_read: profile.samples.frames_read,
        truncated_stacks: profile.samples.truncated_stacks,
        waits: profile
            .samples
            .waits
            .iter()
            .map(|wait| PartWait {
                kind: wait.kind,
                frames: wait.frames.clone(),
                lines: wait.lines.clone(),
                count: wait.count,
                nanos: wait.nanos,
            })
            .collect(),
        externals: profile
            .samples
            .externals
            .iter()
            .map(|external| (external.name.clone(), external.times))
            .collect(),
        operations: profile
            .samples
            .operations
            .iter()
            .map(|operation| {
                let source = operation.source.and_then(|file| {
                    Some((
                        *positions.get(&file)?,
                        super::check_report::source_id(target_id, file),
                    ))
                });
                PartOperation {
                    name: operation.name.clone(),
                    line: source.as_ref().and(operation.line),
                    source,
                    counts: operation.counts,
                }
            })
            .collect(),
        wall_nanos: profile.wall_nanos,
        gc_nanos: profile.gc_nanos,
        idle_nanos: profile.samples.idle_nanos,
        external_nanos: profile.samples.external_nanos,
        collections: profile.collections,
        allocated_bytes: profile.allocated_bytes,
    }
}

/// `sources` の配列（識別子・表示の名前・種類。02-02「Source identification in inspection reports」の順）。
pub fn sources_value(sources: &SourceTable, target_id: &str) -> Vec<Value> {
    sources
        .iter()
        .map(|(file, source)| {
            json!({
                "id": super::check_report::source_id(target_id, file),
                "displayName": source.name(),
                "kind": match source.kind() {
                    SourceKind::User => "user",
                    SourceKind::Prelude => "prelude",
                },
            })
        })
        .collect()
}

/// 一つの起動の途中で集める材料。終わり方は実行の終わりにだけ決め、実行の前の戻りは終了状態から決める。
#[derive(Default)]
pub struct Record {
    pub end: Option<EndKind>,
    pub sources: Vec<Value>,
    pub stages: Vec<(&'static str, u64)>,
    pub parts: Vec<ProfilePart>,
    /// `check` の、検査で測った時間と歩数と、歩数の数え方の名前
    pub check: Option<(Option<CheckProfile>, &'static str)>,
    /// `check` の、検査が読み込んだソースの表
    pub check_sources: Option<std::sync::Arc<SourceTable>>,
}

/// 実行のプロファイルを書くための材料。
pub struct RunProfileInput {
    pub end: EndKind,
    pub exit_status: u8,
    pub config: ProfilerConfig,
    pub sources: Vec<Value>,
    /// 走った段の名前と時間（ナノ秒）。段の順に並べる
    pub stages: Vec<(&'static str, u64)>,
    pub parts: Vec<ProfilePart>,
    /// `test` では、始まった試験ごとの（`parts` の中の添字, 結果）を走った順に並べる。`run` では無い
    pub tests: Option<Vec<(usize, TestOutcome)>>,
}

/// `test` の一つの試験の結果（06-01「Run profile」の `tests` の `outcome`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TestOutcome {
    Passed,
    Failed,
    /// 中断の要求が `test` を終えたときに走っていた
    Interrupted,
    /// 処理系の不具合が `test` を終えたときに走っていた
    InternalError,
}

impl TestOutcome {
    fn as_str(self) -> &'static str {
        match self {
            TestOutcome::Passed => "passed",
            TestOutcome::Failed => "failed",
            TestOutcome::Interrupted => "interrupted",
            TestOutcome::InternalError => "internalError",
        }
    }
}

// 待ちを合わせる鍵（理由、合わせた表の枠の添字、行）。
type WaitKey<'a> = (WaitKind, Vec<u32>, &'a [Option<u32>]);

// 合わせた枠と列と待ち。
struct Merged {
    frames: Vec<PartFrame>,
    stacks: Vec<PartStack>,
    alloc_stacks: Vec<PartStack>,
    waits: Vec<PartWait>,
    // 中間の形ごとの `<test …>` の枠の、合わせた表の添字
    tests: Vec<Option<u32>>,
}

// 二段目の始め: 中間の形の枠を一つの表にまとめ、06-01 の順に並べ、列の添字を付け替えて同じ列を合わせる。
fn merge(parts: &[ProfilePart]) -> Merged {
    let mut frames: Vec<PartFrame> = Vec::new();
    let mut index: HashMap<PartFrame, usize> = HashMap::new();
    let mut raw_stacks: Vec<(Vec<usize>, Vec<Option<u32>>, u64)> = Vec::new();
    let mut raw_alloc_stacks: Vec<(Vec<usize>, Vec<Option<u32>>, u64)> = Vec::new();
    // 待ちは、枠の添字だけを合わせた表の添字に替えた中間の形の待ち。
    let mut raw_waits: Vec<(Vec<usize>, &PartWait)> = Vec::new();
    let mut raw_tests: Vec<Option<usize>> = Vec::new();
    for part in parts {
        let local: Vec<usize> = part
            .frames
            .iter()
            .map(|frame| {
                *index.entry(frame.clone()).or_insert_with(|| {
                    frames.push(frame.clone());
                    frames.len().saturating_sub(1)
                })
            })
            .collect();
        raw_tests.push(
            part.test
                .and_then(|test| usize::try_from(test).ok())
                .and_then(|test| local.get(test).copied()),
        );
        for stack in &part.stacks {
            let mapped = stack
                .frames
                .iter()
                .filter_map(|&i| usize::try_from(i).ok().and_then(|i| local.get(i).copied()))
                .collect();
            raw_stacks.push((mapped, stack.lines.clone(), stack.weight));
        }
        for stack in &part.alloc_stacks {
            let mapped = stack
                .frames
                .iter()
                .filter_map(|&i| usize::try_from(i).ok().and_then(|i| local.get(i).copied()))
                .collect();
            raw_alloc_stacks.push((mapped, stack.lines.clone(), stack.weight));
        }
        for wait in &part.waits {
            let mapped = wait
                .frames
                .iter()
                .filter_map(|&i| usize::try_from(i).ok().and_then(|i| local.get(i).copied()))
                .collect();
            raw_waits.push((mapped, wait));
        }
    }
    // 枠の順: ソース（`sources` の順、無いものは後）、行（無いものは後）、名前の符号位置、種類、読まなかった数。
    let mut order: Vec<usize> = (0..frames.len()).collect();
    order.sort_by(|&a, &b| {
        let (Some(a), Some(b)) = (frames.get(a), frames.get(b)) else {
            return std::cmp::Ordering::Equal;
        };
        let source = |f: &PartFrame| f.source.as_ref().map(|(position, _)| *position);
        null_last(source(a), source(b))
            .then_with(|| null_last(a.line, b.line))
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.kind.cmp(&b.kind))
            .then_with(|| a.omitted.cmp(&b.omitted))
    });
    let mut renumber = vec![0u32; frames.len()];
    for (new, &old) in order.iter().enumerate() {
        if let Some(slot) = renumber.get_mut(old) {
            *slot = u32::try_from(new).unwrap_or(u32::MAX);
        }
    }
    let sorted: Vec<PartFrame> = order
        .iter()
        .filter_map(|&old| frames.get(old).cloned())
        .collect();
    // 列は枠の添字を付け替え、同じ列（枠と行）の重みを足し、重みの降順、同じなら列の順に並べる。
    let merge_stacks = |raw: Vec<(Vec<usize>, Vec<Option<u32>>, u64)>| {
        let mut merged: HashMap<(Vec<u32>, Vec<Option<u32>>), u64> = HashMap::new();
        for (stack, lines, weight) in raw {
            let stack: Vec<u32> = stack
                .iter()
                .filter_map(|&old| renumber.get(old).copied())
                .collect();
            let entry = merged.entry((stack, lines)).or_insert(0);
            *entry = entry.saturating_add(weight);
        }
        let mut stacks: Vec<PartStack> = merged
            .into_iter()
            .map(|((frames, lines), weight)| PartStack {
                frames,
                lines,
                weight,
            })
            .collect();
        stacks.sort_by(|a, b| b.weight.cmp(&a.weight).then_with(|| stack_order(a, b)));
        stacks
    };
    let stacks = merge_stacks(raw_stacks);
    let alloc_stacks = merge_stacks(raw_alloc_stacks);
    // 待ちは理由と列（枠と行）が等しいものを合わせ、時間の降順、同じなら理由の順、列の順に並べる。
    let mut waits: Vec<PartWait> = Vec::new();
    let mut wait_index: HashMap<WaitKey<'_>, usize> = HashMap::new();
    for (frames, wait) in raw_waits {
        let frames: Vec<u32> = frames
            .iter()
            .filter_map(|&old| renumber.get(old).copied())
            .collect();
        match wait_index.entry((wait.kind, frames.clone(), wait.lines.as_slice())) {
            std::collections::hash_map::Entry::Occupied(entry) => {
                if let Some(merged) = waits.get_mut(*entry.get()) {
                    merged.count = merged.count.saturating_add(wait.count);
                    merged.nanos = merged.nanos.saturating_add(wait.nanos);
                }
            }
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(waits.len());
                waits.push(PartWait {
                    kind: wait.kind,
                    frames,
                    lines: wait.lines.clone(),
                    count: wait.count,
                    nanos: wait.nanos,
                });
            }
        }
    }
    waits.sort_by(|a, b| {
        micros(b.nanos)
            .cmp(&micros(a.nanos))
            .then_with(|| a.kind.cmp(&b.kind))
            .then_with(|| a.frames.cmp(&b.frames).then_with(|| a.lines.cmp(&b.lines)))
    });
    let tests = raw_tests
        .into_iter()
        .map(|test| test.and_then(|old| renumber.get(old).copied()))
        .collect();
    Merged {
        frames: sorted,
        stacks,
        alloc_stacks,
        waits,
        tests,
    }
}

// 無いものを後にする比べ。
fn null_last<T: Ord>(a: Option<T>, b: Option<T>) -> std::cmp::Ordering {
    match (a, b) {
        (Some(a), Some(b)) => a.cmp(&b),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

// 列の順（06-01「Run profile」）: `frames` を添字ごと（真の接頭辞が先）、続けて `lines` を同じく（null が先）。
// `Option` の順は `None` が先で、`Vec` の順は接頭辞が先なので、そのまま比べられる。
fn stack_order(a: &PartStack, b: &PartStack) -> std::cmp::Ordering {
    a.frames.cmp(&b.frames).then_with(|| a.lines.cmp(&b.lines))
}

fn micros(nanos: u64) -> u64 {
    nanos / 1_000
}

fn frame_value(frame: &PartFrame) -> Value {
    let mut value = json!({
        "name": frame.name,
        "kind": frame.kind.as_str(),
        "source": frame.source.as_ref().map(|(_, id)| id.clone()),
        "line": frame.line,
    });
    if frame.kind == ProfileFrameKind::Truncated
        && let Some(object) = value.as_object_mut()
    {
        object.insert("omitted".into(), json!(frame.omitted.unwrap_or(0)));
    }
    value
}

// 葉ごとの `self` と、列ごとに一度数えた `total`（06-01「Run profile」の `summary`）。
fn summary(merged: &Merged) -> Vec<Value> {
    let mut own = vec![0u64; merged.frames.len()];
    let mut total = vec![0u64; merged.frames.len()];
    for stack in &merged.stacks {
        if let Some(leaf) = stack
            .frames
            .last()
            .and_then(|&leaf| own.get_mut(leaf as usize))
        {
            *leaf = leaf.saturating_add(stack.weight);
        }
        let mut seen: Vec<u32> = stack.frames.clone();
        seen.sort_unstable();
        seen.dedup();
        for frame in seen {
            if let Some(slot) = total.get_mut(frame as usize) {
                *slot = slot.saturating_add(stack.weight);
            }
        }
    }
    let mut rows: Vec<(usize, u64, u64)> = own
        .iter()
        .zip(&total)
        .enumerate()
        .filter(|(_, (own, _))| **own > 0)
        .map(|(frame, (own, total))| (frame, *own, *total))
        .collect();
    rows.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| b.2.cmp(&a.2))
            .then_with(|| a.0.cmp(&b.0))
    });
    rows.truncate(SUMMARY_ROWS);
    rows.into_iter()
        .map(|(frame, own, total)| json!({"frame": frame, "self": own, "total": total}))
        .collect()
}

/// 二段目: 中間の形を合わせて、実行のプロファイルの JSON を作る（06-01「Run profile」）。
pub fn run_profile_value(input: &RunProfileInput) -> Value {
    let merged = merge(&input.parts);
    let sum = |field: fn(&ProfilePart) -> u64| {
        input
            .parts
            .iter()
            .fold(0u64, |n, part| n.saturating_add(field(part)))
    };
    let wall = sum(|part| part.wall_nanos);
    let gc = sum(|part| part.gc_nanos);
    let idle = sum(|part| part.idle_nanos);
    let external = sum(|part| part.external_nanos);
    // `running` は和のナノ秒で引き、負なら 0 にする。
    let running = wall
        .saturating_sub(idle)
        .saturating_sub(gc)
        .saturating_sub(external);
    let config = &input.config;
    let (mode, interval, seed) = match config.sampling {
        SamplingMode::Time => (
            "time",
            json!({"value": config.time_interval_us, "unit": "microseconds"}),
            Value::Null,
        ),
        SamplingMode::Calls => (
            "calls",
            json!({"value": config.calls_interval, "unit": "calls"}),
            json!(CALLS_SEED),
        ),
    };
    json!({
        "schemaVersion": 1,
        "kind": "runProfile",
        "producer": super::build_info::producer(),
        "command": if input.tests.is_some() { "test" } else { "run" },
        "end": {"kind": input.end.as_str(), "exitStatus": input.exit_status},
        "tests": input.tests.as_ref().map(|tests| {
            tests
                .iter()
                .map(|(part, outcome)| {
                    json!({
                        "frame": merged.tests.get(*part).copied().flatten(),
                        "outcome": outcome.as_str(),
                    })
                })
                .collect::<Vec<_>>()
        }),
        "sampling": {
            "mode": mode,
            "interval": interval,
            "seed": seed,
            "maxFrames": {
                "total": config.max_frames,
                "root": config.root_frames(),
                "leaf": config.leaf_frames(),
            },
        },
        "totals": {
            "wall": micros(wall),
            "running": micros(running),
            "idle": micros(idle),
            "gc": micros(gc),
            "external": micros(external),
            "collections": sum(|part| part.collections),
        },
        "stages": input
            .stages
            .iter()
            .map(|(name, nanos)| json!({"name": name, "time": micros(*nanos)}))
            .collect::<Vec<_>>(),
        "sources": input.sources,
        "frames": merged.frames.iter().map(frame_value).collect::<Vec<_>>(),
        "samples": {
            "count": sum(|part| part.count),
            "taken": sum(|part| part.taken),
            "late": sum(|part| part.late),
            "framesRead": sum(|part| part.frames_read),
            "stacks": merged
                .stacks
                .iter()
                .map(|stack| json!({"frames": stack.frames, "lines": stack.lines, "weight": stack.weight}))
                .collect::<Vec<_>>(),
        },
        "summary": summary(&merged),
        "waits": merged
            .waits
            .iter()
            .map(|wait| json!({
                "reason": wait.kind.as_str(),
                "stack": {"frames": wait.frames, "lines": wait.lines},
                "count": wait.count,
                "time": micros(wait.nanos),
            }))
            .collect::<Vec<_>>(),
        "allocations": {
            "interval": {"value": config.alloc_interval_bytes, "unit": "bytes"},
            "seed": ALLOC_SEED,
            "totalBytes": sum(|part| part.allocated_bytes),
            "samples": sum(|part| part.alloc_samples),
            "stacks": merged
                .alloc_stacks
                .iter()
                .map(|stack| json!({"frames": stack.frames, "lines": stack.lines, "weight": stack.weight}))
                .collect::<Vec<_>>(),
        },
        "operations": operations_value(&input.parts),
        "externals": externals_value(&input.parts),
        "truncatedStacks": sum(|part| part.truncated_stacks),
    })
}

// 操作の名前と位置（ソースと行）が同じ行を合わせ、`clauses` の降順、同じなら操作の名前の符号位置の順、位置の順
// （ソースは `sources` の順、続けて行。無いものは後）に並べる（06-01「Run profile」の `operations`）。
fn operations_value(parts: &[ProfilePart]) -> Vec<Value> {
    type Key<'a> = (&'a str, Option<&'a (usize, String)>, Option<u32>);
    let mut merged: HashMap<Key<'_>, OperationCounts> = HashMap::new();
    for part in parts {
        for operation in &part.operations {
            let entry = merged
                .entry((
                    operation.name.as_str(),
                    operation.source.as_ref(),
                    operation.line,
                ))
                .or_default();
            let counts = operation.counts;
            entry.clauses = entry.clauses.saturating_add(counts.clauses);
            entry.captured = entry.captured.saturating_add(counts.captured);
            entry.resumed = entry.resumed.saturating_add(counts.resumed);
            entry.dropped = entry.dropped.saturating_add(counts.dropped);
            entry.direct = entry.direct.saturating_add(counts.direct);
        }
    }
    let mut rows: Vec<(Key<'_>, OperationCounts)> = merged.into_iter().collect();
    rows.sort_by(|(a, a_counts), (b, b_counts)| {
        b_counts
            .clauses
            .cmp(&a_counts.clauses)
            .then_with(|| a.0.cmp(b.0))
            .then_with(|| null_last(a.1.map(|source| source.0), b.1.map(|source| source.0)))
            .then_with(|| null_last(a.2, b.2))
    });
    rows.into_iter()
        .map(|((name, source, line), counts)| {
            json!({
                "operation": name,
                "site": {"source": source.map(|(_, id)| id.clone()), "line": line},
                "clauses": counts.clauses,
                "captured": counts.captured,
                "resumed": counts.resumed,
                "dropped": counts.dropped,
                "direct": counts.direct,
            })
        })
        .collect()
}

// 外部の関数ごとに合わせ、時間の降順、同じなら名前の符号位置の順に並べる（06-01「Run profile」の `externals`）。
fn externals_value(parts: &[ProfilePart]) -> Vec<Value> {
    let mut merged: HashMap<&str, ExternalTimes> = HashMap::new();
    for part in parts {
        for (name, times) in &part.externals {
            let entry = merged.entry(name.as_str()).or_default();
            entry.calls = entry.calls.saturating_add(times.calls);
            entry.nanos = entry.nanos.saturating_add(times.nanos);
            entry.guest_nanos = entry.guest_nanos.saturating_add(times.guest_nanos);
        }
    }
    let mut rows: Vec<(&str, ExternalTimes)> = merged.into_iter().collect();
    rows.sort_by(|a, b| {
        micros(b.1.nanos)
            .cmp(&micros(a.1.nanos))
            .then_with(|| a.0.cmp(b.0))
    });
    rows.into_iter()
        .map(|(name, times)| {
            json!({
                "name": name,
                "calls": times.calls,
                "time": micros(times.nanos),
                "guestTime": micros(times.guest_nanos),
            })
        })
        .collect()
}

// 折り畳んだ列の枠の名前。`;` を `\u{3B}` にし、制御文字を診断の表示の名前と同じく逃がす。
fn folded_name(name: &str) -> String {
    escape_terminal_controls(name).replace(';', "\\u{3B}")
}

/// 折り畳んだ列（06-01「Folded stacks」）。名前の並びが同じ列は重みを足して一行にし、行の文字列の辞書順に並べる。
/// 示す枠が一つも無い列は書かない。標本が無いか、全ての列に示す枠が無ければ空。
pub fn folded_text(parts: &[ProfilePart]) -> String {
    let merged = merge(parts);
    let mut lines: HashMap<String, u64> = HashMap::new();
    for stack in &merged.stacks {
        let names: Vec<String> = stack
            .frames
            .iter()
            .filter_map(|&i| merged.frames.get(i as usize))
            .map(|frame| folded_name(&frame.name))
            .collect();
        // 補助の関数の枠だけの列（末尾呼出しで公開の関数の枠が置き換わった後の補助の関数の中の標本）は、名前と行へ
        // 写すと枠が無くなる。名前の無い行は先頭が空白になり、折り畳んだ列の形に合わないので書かない
        // （06-01「Folded stacks」）。
        if names.is_empty() {
            continue;
        }
        let entry = lines.entry(names.join(";")).or_insert(0);
        *entry = entry.saturating_add(stack.weight);
    }
    let mut lines: Vec<String> = lines
        .into_iter()
        .map(|(names, weight)| format!("{names} {weight}\n"))
        .collect();
    lines.sort();
    lines.concat()
}

/// プロファイルを書く。書けないか吐き出せなければ、パスを示す一行を標準エラー出力に書く。終了状態は変えない
/// （06-01「Profiler options」）。
pub fn write(
    file: ProfileFile,
    format: ProfileFormat,
    input: &RunProfileInput,
    stderr: &benitoite_vm::runtime::run::OutputTarget,
) {
    let bytes = match format {
        ProfileFormat::Json => {
            let mut bytes = serde_json::to_vec(&run_profile_value(input)).unwrap_or_default();
            bytes.push(b'\n');
            bytes
        }
        ProfileFormat::Folded => folded_text(&input.parts).into_bytes(),
    };
    write_bytes(file, &bytes, stderr);
}

/// 検査の時計の口の、単調な時計による実装（設計書 02-05「Check profiling」）。起点は作った時刻である。
pub struct MonotonicClock(std::time::Instant);

impl Default for MonotonicClock {
    fn default() -> Self {
        Self(std::time::Instant::now())
    }
}

impl CheckClock for MonotonicClock {
    fn now_nanos(&self) -> u64 {
        u64::try_from(self.0.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }
}

/// 検査の段の時間（段の名前、ナノ秒）。段の順に並ぶ。
pub fn check_stages(profile: Option<&CheckProfile>) -> Vec<(&'static str, u64)> {
    profile
        .map(|profile| {
            profile
                .stages
                .iter()
                .map(|(stage, nanos)| (stage.name(), *nanos))
                .collect()
        })
        .unwrap_or_default()
}

/// 段の時間の列に、同じ名前の段の時間を段の順で足す（06-01「Run profile」の `stages`。`test` では入口ごとの
/// 段を足し合わせる）。
pub fn add_stages(stages: &mut Vec<(&'static str, u64)>, more: &[(&'static str, u64)]) {
    for (name, nanos) in more {
        match stages.iter_mut().find(|(existing, _)| existing == name) {
            Some((_, total)) => *total = total.saturating_add(*nanos),
            None => stages.push((name, *nanos)),
        }
    }
    stages.sort_by_key(|(name, _)| stage_order(name));
}

// 06-01「Run profile」の段の名前の順。
fn stage_order(name: &str) -> usize {
    const ORDER: [&str; 10] = [
        "load",
        "resolve",
        "typecheckDeclarations",
        "typecheckBodies",
        "scopeAcceptance",
        "intervalAnalysis",
        "externalVerification",
        "desugar",
        "codegen",
        "execute",
    ];
    ORDER
        .iter()
        .position(|stage| *stage == name)
        .unwrap_or(ORDER.len())
}

/// 検査のプロファイルを書くための材料（06-01「Check profile」）。
pub struct CheckProfileInput<'a> {
    pub end: EndKind,
    pub exit_status: u8,
    pub sources: &'a SourceTable,
    /// 歩数の数え方の名前（検査の報告の `proofSteps.counting`）
    pub counting: &'a str,
    /// 段のスレッドが検査を終えられなかったときは `None`（段も本体も空にする）
    pub profile: Option<&'a CheckProfile>,
}

fn leaf_class(class: LeafClass) -> &'static str {
    match class {
        LeafClass::Proved => "proved",
        LeafClass::Refuted => "refuted",
        LeafClass::Unproved => "unproved",
        LeafClass::StepsExceeded => "stepsExceeded",
        LeafClass::Representation => "representation",
    }
}

/// 検査のプロファイルの JSON を作る（06-01「Check profile」）。`bodies` は時間の降順、同じ時間はソースの順
/// （`sources` の順、行、名前の符号位置）、`topLeaves` は核が並べた歩数の降順のまま。
pub fn check_profile_value(input: &CheckProfileInput<'_>) -> Value {
    let sources = input.sources;
    let place = |span: Option<benitoite_core::base::Span>| {
        span.map(|span| {
            (
                span.file,
                sources
                    .get(span.file)
                    .map(|source| source.line_of(span.start)),
            )
        })
    };
    // 位置は行ごとに一度だけ求め、並べ替えの比べでは読み直さない（本体の数が多い検査で比べの回数だけ行を
    // 数えないため）。
    let mut bodies: Vec<_> = input
        .profile
        .map(|profile| {
            profile
                .bodies
                .iter()
                .map(|body| (place(body.location), body))
                .collect()
        })
        .unwrap_or_default();
    // 同じ時間の行はソースの `sources` の中の位置で比べる（実行のプロファイルの枠と同じ決め手）。
    let positions: HashMap<FileId, usize> = sources
        .iter()
        .enumerate()
        .map(|(position, (file, _))| (file, position))
        .collect();
    let position = |at: Option<(FileId, Option<u32>)>| at.and_then(|p| positions.get(&p.0));
    bodies.sort_by(|(pa, a), (pb, b)| {
        micros(b.nanos)
            .cmp(&micros(a.nanos))
            .then_with(|| null_last(position(*pa), position(*pb)))
            .then_with(|| null_last(pa.and_then(|p| p.1), pb.and_then(|p| p.1)))
            .then_with(|| a.symbol.cmp(&b.symbol))
    });
    let source_value =
        |file: Option<FileId>| file.map(|file| super::check_report::source_id("t0", file));
    json!({
        "schemaVersion": 1,
        "kind": "checkProfile",
        "producer": super::build_info::producer(),
        "end": {"kind": input.end.as_str(), "exitStatus": input.exit_status},
        "totals": {"wall": micros(input.profile.map_or(0, |profile| profile.wall_nanos))},
        "stages": check_stages(input.profile)
            .iter()
            .map(|(name, nanos)| json!({"name": name, "time": micros(*nanos)}))
            .collect::<Vec<_>>(),
        "sources": sources_value(sources, "t0"),
        "bodies": bodies
            .iter()
            .map(|&(at, body)| {
                json!({
                    "symbol": body.symbol,
                    "kind": body.kind.as_str(),
                    "source": source_value(at.map(|p| p.0)),
                    "line": at.and_then(|p| p.1),
                    "library": body.library,
                    "time": micros(body.nanos),
                    "steps": {
                        "counting": input.counting,
                        "adopted": body.adopted,
                        "maxPerLeaf": body.max_per_leaf,
                        "work": body.work,
                    },
                    "leaves": body.leaves,
                })
            })
            .collect::<Vec<_>>(),
        "topLeaves": input
            .profile
            .map(|profile| profile.top_leaves.as_slice())
            .unwrap_or_default()
            .iter()
            .map(|leaf| {
                let at = place(Some(leaf.location));
                json!({
                    "symbol": leaf.symbol,
                    "source": source_value(at.map(|p| p.0)),
                    "line": at.and_then(|p| p.1),
                    "steps": leaf.steps,
                    "class": leaf_class(leaf.class),
                    "limit": leaf.limit,
                })
            })
            .collect::<Vec<_>>(),
    })
}

/// 検査のプロファイルを書く（JSON だけ。`check` は折り畳んだ列を断る）。
pub fn write_check(
    file: ProfileFile,
    input: &CheckProfileInput<'_>,
    stderr: &benitoite_vm::runtime::run::OutputTarget,
) {
    let mut bytes = serde_json::to_vec(&check_profile_value(input)).unwrap_or_default();
    bytes.push(b'\n');
    write_bytes(file, &bytes, stderr);
}

fn write_bytes(file: ProfileFile, bytes: &[u8], stderr: &benitoite_vm::runtime::run::OutputTarget) {
    let ProfileFile { path, mut file } = file;
    let written = file.write_all(bytes).and_then(|()| file.flush());
    if let Err(error) = written {
        let message = text::PROFILE_WRITE_FAILED
            .replace(
                "{path}",
                &escape_terminal_controls(&path.display().to_string()),
            )
            .replace("{reason}", &error.to_string());
        let _result = stderr.write_bytes(format!("{message}\n").as_bytes());
    }
}

#[cfg(test)]
mod tests;
