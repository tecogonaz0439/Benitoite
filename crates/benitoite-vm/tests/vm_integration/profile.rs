//! プロファイラの列の作り方を、実際の VM の枠の形で確かめる（設計書 02-08「Profiler sampling」、
//! 06-01「Run profile」、07-03「Profiler testing」）。試験の口は、実行時エラーで止める命令で重み 1 の標本を
//! 一つ取る（`ProfilerState::sample_at_errors`。機能 `test-hooks` の下だけにある）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use benitoite_core::bytecode::program::CompiledProgram;
use benitoite_vm::runtime::heap::HeapConfig;
use benitoite_vm::runtime::io::services::RunInput;
use benitoite_vm::vm::dispatch::test_support::TestIo;
use benitoite_vm::vm::profile::{ProfileFrameKind, ProfilerConfig, RunSamples};
use benitoite_vm::vm::{ExecMode, StopReason, Vm, VmConfig, VmStep};

fn compiled(source: &str) -> CompiledProgram {
    benitoite_core::pipeline::on_large_stack(|| {
        let checked = benitoite_core::pipeline::check_text(
            "main.bnt",
            source.as_bytes(),
            benitoite_core::pipeline::CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        );
        assert!(checked.program.is_some(), "{:?}", checked.diagnostics);
        let checked_program = checked.program.as_ref().unwrap();
        let core = benitoite_core::pipeline::desugar_checked(checked_program).unwrap();
        benitoite_core::pipeline::compile(&core, checked.sources, &checked_program.types.narrowed)
            .unwrap()
    })
    .unwrap()
}

fn io() -> TestIo {
    TestIo::new(RunInput {
        path_env: benitoite_core::types::scope::expr::PathEnv::new(
            benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
            benitoite_core::types::scope::Path::parse("/work").unwrap(),
            Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
            None,
            None,
            None,
        )
        .unwrap(),
        arguments: vec![],
        working_directory: "/".into(),
        script_directory: "/".into(),
    })
}

// 実行時エラーで止まるまで動かし、止めた命令の列を名前と行に写して返す。
fn sample_at_error(source: &str, max_frames: u32) -> RunSamples {
    let program = compiled(source);
    let config = VmConfig {
        profiler: Some(ProfilerConfig {
            max_frames,
            ..ProfilerConfig::default()
        }),
        ..VmConfig::default()
    };
    let mut vm = Vm::new(
        &program,
        config,
        HeapConfig::default(),
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
    vm.state.profiler.as_mut().unwrap().sample_at_errors = true;
    vm.start_main().unwrap();
    let mut services = io();
    let step = loop {
        match vm.run(services.runtime(ExecMode::Direct)) {
            VmStep::Requests(ids) => {
                for id in ids {
                    vm.serve_request(&mut services.rt, id);
                }
            }
            step @ (VmStep::Finished(_) | VmStep::Stopped(_)) => break step,
        }
    };
    assert!(
        matches!(&step, VmStep::Stopped(end) if matches!(end.reason, StopReason::Error(_))),
        "{step:?}"
    );
    let samples = vm
        .state
        .profiler
        .as_ref()
        .unwrap()
        .resolve(&program)
        .unwrap();
    assert_eq!(samples.taken, 1);
    assert_eq!(samples.count, 1);
    assert_eq!(samples.stacks.len(), 1);
    samples
}

fn names(samples: &RunSamples) -> Vec<String> {
    samples.stacks[0]
        .frames
        .iter()
        .map(|&i| samples.frames[i as usize].name.clone())
        .collect()
}

fn kinds(samples: &RunSamples) -> Vec<ProfileFrameKind> {
    samples.stacks[0]
        .frames
        .iter()
        .map(|&i| samples.frames[i as usize].kind)
        .collect()
}

fn descend(depth: u32) -> String {
    format!(
        "function descend(n: Integer) -> Integer
  return if n = 0 then
    1 div 0
  else
    bind value <- descend(n - 1)
    value + 1
  end if
end function

function main() -> Result[Unit, String]
  bind value <- descend({depth})
  return Result.Error(Integer.toString(value))
end function
"
    )
}

// 関門: 根の側と葉の側の数、`<truncated m>` の数、根の側の最後の行、読んだ枠の数を、上限の境 8 と 4,096 で守る。
// 深い再帰は gc-stress の構成で小さくする（AGENTS.md「テストの運用」）。
#[test]
fn deep_recursion_is_cut_at_the_frame_limit() {
    let large = if cfg!(feature = "gc-stress") {
        (256, 300)
    } else {
        (4096, 5000)
    };
    // (上限, 深さ)。枠は `main` と `descend` の深さ + 1 個。
    for (limit, depth) in [(8u32, 6u32), (8, 7), large] {
        let samples = sample_at_error(&descend(depth), limit);
        let total = depth + 2;
        let names = names(&samples);
        let lines = &samples.stacks[0].lines;
        assert_eq!(names[0], "main");
        if total <= limit {
            assert_eq!(names.len() as u32, total, "{limit} {depth}");
            assert_eq!(samples.frames_read, u64::from(total));
            assert_eq!(samples.truncated_stacks, 0);
            continue;
        }
        let root = (limit / 8) as usize;
        let leaf = (limit - limit / 8) as usize;
        assert_eq!(names.len(), root + 1 + leaf, "{limit} {depth}");
        assert_eq!(names[root], format!("<truncated {}>", total - limit));
        assert!(names[1..root].iter().all(|name| name == "descend"));
        assert!(names[root + 1..].iter().all(|name| name == "descend"));
        assert_eq!(samples.truncated_stacks, 1);
        assert_eq!(samples.frames_read, u64::from(limit));
        // 根の側の最後の枠の行は、その枠が次の枠を呼んだ命令の行。`main` だけなら 11 行目の呼出し、
        // `descend` なら 5 行目の再帰の呼出し。葉は 3 行目の割り算。
        let expected = if root == 1 { 11 } else { 5 };
        assert_eq!(lines[root - 1], Some(expected), "{limit} {depth}");
        assert_eq!(lines[root], None);
        assert_eq!(*lines.last().unwrap(), Some(3));
        let frame = &samples.frames[samples.stacks[0].frames[0] as usize];
        assert_eq!(frame.kind, ProfileFrameKind::Function);
        assert_eq!(frame.line, Some(10));
        assert!(frame.source.is_some());
    }
}

// 関門: 捕らえた継続に移した枠を読まず、節を `handle` を評価した枠の上に置く。
#[test]
fn a_clause_runs_above_the_frame_that_evaluated_handle() {
    let samples = sample_at_error(
        "effect Ask
  function ask(value: Integer) -> Integer
end effect

function compute(n: Integer) -> Integer uses Ask
  return ask(n) + 1
end function

function main() -> Result[Unit, String]
  bind value <- handle
    compute(1)
  with
    case ask(n) ->
      bind zero <- n - n
      n div zero
  end handle
  return Result.Error(Integer.toString(value))
end function
",
        256,
    );
    let names = names(&samples);
    assert_eq!(names.len(), 2, "{names:?}");
    assert_eq!(names[0], "main");
    assert!(names[1].starts_with("<case "), "{names:?}");
    assert_eq!(
        kinds(&samples),
        [ProfileFrameKind::Function, ProfileFrameKind::Clause]
    );
    let lines = &samples.stacks[0].lines;
    // `main` の位置は `main` の中の `handle` の命令（10 行目）で、継続に移した `compute` の中の操作の行ではない。
    // 葉は節の中の割り算（15 行目）。
    assert_eq!(lines[0], Some(10), "{lines:?}");
    assert_eq!(lines[1], Some(15), "{lines:?}");
    let clause = &samples.frames[samples.stacks[0].frames[1] as usize];
    assert!(clause.line.is_some());
}

// 関門: 起動したタスクの列の下に、起動したタスクの枠と `<task>` を置く。引き継いだハンドラの末尾で再開する節は、
// 呼んだ枠の上で走る。
#[test]
fn spawned_tasks_show_their_spawners_and_direct_clauses_run_above_the_caller() {
    let samples = sample_at_error(
        "effect Ask
  function ask(value: Integer) -> Integer
end effect

function main() -> Result[Unit, String]
  bind value <- handle
    List.length(Task.all([lambda() return ask(0) end lambda]))
  with
    case ask(n) -> resume(10 div n)
  end handle
  return Result.Error(Integer.toString(value))
end function
",
        256,
    );
    let names = names(&samples);
    let task = names.iter().position(|name| name == "<task>").unwrap();
    assert_eq!(names[0], "main");
    assert_eq!(&names[task + 1..task + 2], ["<lambda>"]);
    assert!(names[task + 2].starts_with("<case "), "{names:?}");
    assert_eq!(names.len(), task + 3, "{names:?}");
    assert!(
        names[1..task].iter().any(|name| name == "<handle>"),
        "{names:?}"
    );
    let kinds = kinds(&samples);
    assert_eq!(kinds[task], ProfileFrameKind::Task);
    assert_eq!(kinds[task + 1], ProfileFrameKind::Lambda);
    assert_eq!(kinds[task + 2], ProfileFrameKind::Clause);
    let lines = &samples.stacks[0].lines;
    assert_eq!(lines[task], None);
    // `<lambda>` の位置は節を呼んだ操作の命令（7 行目）、葉は節の中の割り算（9 行目）。
    assert_eq!(lines[task + 1], Some(7), "{lines:?}");
    assert_eq!(lines[task + 2], Some(9), "{lines:?}");
}

// 関門: 末尾呼出しで置き換わった枠は残らず、末尾再帰は一枠になる。
#[test]
fn tail_calls_leave_one_frame() {
    let samples = sample_at_error(
        "function countdown(n: Integer) -> Integer
  return if n = 0 then
    10 div n
  else
    countdown(n - 1)
  end if
end function

function main() -> Result[Unit, String]
  bind value <- countdown(5)
  return Result.Error(Integer.toString(value))
end function
",
        256,
    );
    assert_eq!(names(&samples), ["main", "countdown"]);
    let lines = &samples.stacks[0].lines;
    assert_eq!(lines[1], Some(3), "{lines:?}");
    // `main` の位置は `main` が `countdown` を呼んだ命令（10 行目。設計書 02-08「Profiler sampling」の手順 1）。
    // 末尾呼出しが上の枠を置き換えても、`countdown` の中の末尾呼出しの行にはならない。
    assert_eq!(lines[0], Some(10), "{lines:?}");
}

// 関門: 二つの関数をまたぐ末尾呼出しでも、呼んだ側の行はその枠の関数の中にある。
#[test]
fn a_tail_call_to_another_function_keeps_the_caller_line() {
    let samples = sample_at_error(
        "function b(n: Integer) -> Integer
  return 10 div n
end function

function a(n: Integer) -> Integer
  return b(n - 1)
end function

function main() -> Result[Unit, String]
  bind value <- a(1)
  return Result.Error(Integer.toString(value))
end function
",
        256,
    );
    assert_eq!(names(&samples), ["main", "b"]);
    assert_eq!(samples.stacks[0].lines, [Some(10), Some(2)]);
}

// 関門: 捕らえた継続を `resume` で再開した本体の中の標本は、節の上に継続の枠が並び、各枠の行はその枠の関数の
// 中にある（`main` は `handle`、節は `resume`）。`handle` の本体は `compute` を末尾で呼ぶので、`<handle>` の枠は
// `compute` に置き換わっている。
#[test]
fn a_sample_inside_a_resumed_continuation_shows_the_clause_below_it() {
    let samples = sample_at_error(
        "effect Ask
  function ask(value: Integer) -> Integer
end effect

function compute(n: Integer) -> Integer uses Ask
  bind got <- ask(n)
  return 10 div got
end function

function main() -> Result[Unit, String]
  bind value <- handle
    compute(1)
  with
    case ask(n) ->
      bind r <- resume(n - n)
      r + 1
  end handle
  return Result.Error(Integer.toString(value))
end function
",
        256,
    );
    let names = names(&samples);
    assert_eq!(names.len(), 3, "{names:?}");
    assert_eq!(names[0], "main");
    assert!(names[1].starts_with("<case "), "{names:?}");
    assert_eq!(names[2], "compute");
    assert_eq!(
        kinds(&samples),
        [
            ProfileFrameKind::Function,
            ProfileFrameKind::Clause,
            ProfileFrameKind::Function
        ]
    );
    assert_eq!(samples.stacks[0].lines, [Some(11), Some(15), Some(7)]);
}

// 関門: 標準ライブラリの補助の関数の枠は実際の VM の列でも除き、公開の関数の枠は残す。`List.map` は補助の
// 関数を末尾で呼ぶので置き換わって残らず、`NonEmptyList.map` は `List.map` を末尾でなく呼ぶので残る。
#[test]
fn standard_library_helpers_are_dropped_and_public_functions_remain() {
    let samples = sample_at_error(
        "function main() -> Result[Unit, String]
  bind zero <- String.characterCount(\"\")
  bind xs <- List.map(xs: [1, 2], f: lambda(value: Integer) -> Integer
    return value div zero
  end lambda)
  return Result.Error(Integer.toString(List.length(xs)))
end function
",
        256,
    );
    assert_eq!(names(&samples), ["main", "<lambda>"]);
    assert_eq!(samples.stacks[0].lines, [Some(3), Some(4)]);

    let samples = sample_at_error(
        "import Benitoite.Unofficial.NonEmptyList
function main() -> Result[Unit, String]
  bind zero <- String.characterCount(\"\")
  bind xs <- NonEmptyList.map(value: [1, 2], f: lambda(value: Integer) -> Integer
    return value div zero
  end lambda)
  return Result.Error(Integer.toString(List.length(xs)))
end function
",
        256,
    );
    assert_eq!(names(&samples), ["main", "NonEmptyList.map", "<lambda>"]);
    let public = &samples.frames[samples.stacks[0].frames[1] as usize];
    assert_eq!(public.kind, ProfileFrameKind::Function);
    assert!(public.source.is_some());
    assert!(public.line.is_some());
    let lines = &samples.stacks[0].lines;
    assert_eq!(lines[0], Some(4));
    assert!(lines[1].is_some());
    assert_eq!(lines[2], Some(5));
}

// 関門: `lazy` の本体は `<lazy>` の枠になり、`with` の解放の枠と `Reference.update` のセルの更新の枠は列に入らない。
#[test]
fn lazy_bodies_and_cell_updates_inside_with_show_only_call_frames() {
    let samples = sample_at_error(
        "function main() -> Result[Unit, String]
  bind zero <- String.characterCount(\"\")
  bind x <- lazy 10 div zero end lazy
  bind v <- Lazy.force(x)
  return Result.Error(Integer.toString(v))
end function
",
        256,
    );
    assert_eq!(names(&samples), ["main", "<lazy>"]);
    assert_eq!(
        kinds(&samples),
        [ProfileFrameKind::Function, ProfileFrameKind::Lazy]
    );
    assert_eq!(samples.stacks[0].lines, [Some(4), Some(3)]);

    let samples = sample_at_error(
        "function main() -> Unit uses State
 bind r <- Reference.new(0)
 with group = TaskGroup.open() do
  Reference.update(reference: r, f: lambda(value: Integer) -> Integer
   return 10 div value
  end lambda)
 end with
 return ()
end function
",
        256,
    );
    assert_eq!(names(&samples), ["main", "<lambda>"]);
    assert_eq!(samples.stacks[0].lines, [Some(4), Some(5)]);
}

// 標本の要求の印を振り分けのループに読ませる読み口（`time` の形でランタイムが差し替える読み口の代わり）。
#[derive(Debug)]
struct RequestFlag(std::sync::Arc<std::sync::atomic::AtomicBool>);

impl benitoite_vm::runtime::io::services::InterruptSource for RequestFlag {
    fn requested(&self) -> bool {
        false
    }
    fn flag(&self) -> Option<&std::sync::atomic::AtomicBool> {
        Some(&self.0)
    }
}

// 印と刻みを置いてから動かし、終わり方と記録を返す。標本のスレッドは使わない。
fn run_with_ticks(
    source: &str,
    ticks: u64,
    interrupt: bool,
) -> (VmStep, benitoite_vm::vm::profile::ProfilerState) {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64};
    let program = compiled(source);
    let config = VmConfig {
        profiler: Some(ProfilerConfig::default()),
        ..VmConfig::default()
    };
    let mut vm = Vm::new(
        &program,
        config,
        HeapConfig::default(),
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
    let request = Arc::new(AtomicBool::new(true));
    vm.state.profiler.as_mut().unwrap().time = Some(benitoite_vm::vm::profile::TimeSampling {
        request: Arc::clone(&request),
        ticks: Arc::new(AtomicU64::new(ticks)),
        interrupt: Some(Arc::new(AtomicBool::new(interrupt))),
    });
    vm.start_main().unwrap();
    let mut services = io();
    services.rt.interrupt = Box::new(RequestFlag(Arc::clone(&request)));
    let step = loop {
        match vm.run(services.runtime(ExecMode::Direct)) {
            VmStep::Requests(ids) => {
                for id in ids {
                    vm.serve_request(&mut services.rt, id);
                }
            }
            step @ (VmStep::Finished(_) | VmStep::Stopped(_)) => break step,
        }
    };
    let profiler = *vm.state.profiler.take().unwrap();
    (step, profiler)
}

// 関門: 切替えの位置の冷たい経路。印を見たら本当の中断の印を先に読み、無ければ印を消して刻みを取り、呼ぼうとする
// 命令を葉に記録して、同じ命令を続ける。刻みが 0 なら何も記録しない。重みが 1 を超えた読み取りは遅れに数える
// （設計書 02-08「Profiler sampling」）。
#[test]
fn a_switch_point_takes_pending_ticks_and_continues_the_same_call() {
    let source = "function f(n: Integer) -> Integer\n  return n + 1\nend function\nfunction main() -> Unit\n  bind _ <- f(1)\n  return ()\nend function\n";
    let (step, profiler) = run_with_ticks(source, 3, false);
    assert!(matches!(step, VmStep::Finished(_)), "{step:?}");
    let time = profiler.time.as_ref().unwrap();
    assert!(!time.request.load(std::sync::atomic::Ordering::Relaxed));
    assert_eq!(time.ticks.load(std::sync::atomic::Ordering::Relaxed), 0);
    let program = compiled(source);
    let samples = profiler.resolve(&program).unwrap();
    assert_eq!((samples.count, samples.taken, samples.late), (3, 1, 1));
    assert_eq!(names(&samples), ["main"]);
    assert_eq!(samples.stacks[0].lines, [Some(5)]);
    assert_eq!(samples.stacks[0].weight, 3);

    // 先の読み取りが刻みを取った後に印が残っていた形。何も記録せず、中断もしない。
    let (step, profiler) = run_with_ticks(source, 0, false);
    assert!(matches!(step, VmStep::Finished(_)), "{step:?}");
    let samples = profiler.resolve(&program).unwrap();
    assert_eq!((samples.count, samples.taken, samples.late), (0, 0, 0));
    assert!(samples.stacks.is_empty());

    // 重み 1 は遅れに数えない。
    let (_, profiler) = run_with_ticks(source, 1, false);
    let samples = profiler.resolve(&program).unwrap();
    assert_eq!((samples.count, samples.taken, samples.late), (1, 1, 0));
}

// 関門: 本当の中断の要求があれば、標本を取らずに中断の停止の手順に入る。停止の手順の始めには、走っているタスクの
// 止めた位置（呼ぼうとした命令）の列に、待っている刻みを付ける（設計書 02-08「Profiler sampling」）。
#[test]
fn an_interrupt_request_under_time_sampling_stops_and_samples_the_shutdown_start() {
    let source = "function f(n: Integer) -> Integer\n  return n + 1\nend function\nfunction main() -> Unit\n  bind _ <- f(1)\n  return ()\nend function\n";
    let (step, mut profiler) = run_with_ticks(source, 2, true);
    assert!(
        matches!(&step, VmStep::Stopped(end) if matches!(end.reason, StopReason::Interrupted)),
        "{step:?}"
    );
    profiler.finish_shutdown();
    let program = compiled(source);
    let samples = profiler.resolve(&program).unwrap();
    // 停止の手順の始めの読み取りは遅れに数えない。
    assert_eq!((samples.count, samples.taken, samples.late), (2, 1, 0));
    assert_eq!(names(&samples), ["main"]);
    assert_eq!(samples.stacks[0].lines, [Some(5)]);
}

// 関門: 停止の手順の始めの刻みが 0 でも、手順の間に刻みが届けば、始めに読んだ列の読み取りを一度だけ数える
// （`taken`・`framesRead`。設計書 02-08「Profiler sampling」の Shutdown）。
#[test]
fn a_shutdown_start_without_ticks_is_counted_once_when_ticks_arrive_later() {
    let source = "function f(n: Integer) -> Integer\n  return n + 1\nend function\nfunction main() -> Unit\n  bind _ <- f(1)\n  return ()\nend function\n";
    let (step, mut profiler) = run_with_ticks(source, 0, true);
    assert!(
        matches!(&step, VmStep::Stopped(end) if matches!(end.reason, StopReason::Interrupted)),
        "{step:?}"
    );
    profiler
        .time
        .as_ref()
        .unwrap()
        .ticks
        .store(3, std::sync::atomic::Ordering::Relaxed);
    profiler.finish_shutdown();
    let program = compiled(source);
    let samples = profiler.resolve(&program).unwrap();
    assert_eq!((samples.count, samples.taken, samples.late), (3, 1, 0));
    assert!(samples.frames_read > 0);
    assert_eq!(samples.truncated_stacks, 0);
    assert_eq!(names(&samples), ["main"]);
    assert_eq!(samples.stacks[0].lines, [Some(5)]);
}

// 印と刻みを置き、筋書きの口 `hook` を切り替えの境に付けて動かす。`mode` は IO の方式。
fn run_profiled(
    source: &str,
    heap: HeapConfig,
    request_flag: bool,
    ticks: u64,
    mode: ExecMode,
    hook: Option<Box<benitoite_vm::vm::state::TestBoundary>>,
) -> (VmStep, benitoite_vm::vm::profile::ProfilerState) {
    run_profiled_then(source, heap, request_flag, ticks, mode, hook, |_| {})
}

// `run_profiled` と同じに走らせ、停止の手順の終わりの刻みを付ける前に `before_finish` を呼ぶ。
fn run_profiled_then(
    source: &str,
    heap: HeapConfig,
    request_flag: bool,
    ticks: u64,
    mode: ExecMode,
    hook: Option<Box<benitoite_vm::vm::state::TestBoundary>>,
    before_finish: impl FnOnce(&benitoite_vm::vm::profile::ProfilerState),
) -> (VmStep, benitoite_vm::vm::profile::ProfilerState) {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64};
    let program = compiled(source);
    let config = VmConfig {
        profiler: Some(ProfilerConfig::default()),
        ..VmConfig::default()
    };
    let mut vm = Vm::new(
        &program,
        config,
        heap,
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
    let request = Arc::new(AtomicBool::new(request_flag));
    vm.state.profiler.as_mut().unwrap().time = Some(benitoite_vm::vm::profile::TimeSampling {
        request: Arc::clone(&request),
        ticks: Arc::new(AtomicU64::new(ticks)),
        interrupt: Some(Arc::new(AtomicBool::new(false))),
    });
    vm.state.scheduling.test_boundary = hook;
    vm.start_main().unwrap();
    let mut services = io();
    services.rt.interrupt = Box::new(RequestFlag(Arc::clone(&request)));
    let step = loop {
        match vm.run(services.runtime(mode)) {
            VmStep::Requests(ids) => {
                for id in ids {
                    vm.serve_request(&mut services.rt, id);
                }
            }
            step @ (VmStep::Finished(_) | VmStep::Stopped(_)) => break step,
        }
    };
    let mut profiler = *vm.state.profiler.take().unwrap();
    before_finish(&profiler);
    profiler.finish_shutdown();
    profiler.finish_waits(&mut vm.state.scheduler);
    (step, profiler)
}

// 関門: 直ちに終わった組込みの関数の後の読み込みは、組込みの関数を葉にした列に刻みを付ける。`late` は数えない
// （設計書 02-08「Profiler sampling」）。
#[test]
fn a_sample_after_a_builtin_has_the_builtin_as_its_leaf() {
    let source = "function main() -> Unit\n  bind n <- String.characterCount(\"abc\")\n  return ()\nend function\n";
    let (step, profiler) = run_profiled(
        source,
        HeapConfig::default(),
        true,
        3,
        ExecMode::Direct,
        None,
    );
    assert!(matches!(step, VmStep::Finished(_)), "{step:?}");
    let program = compiled(source);
    let samples = profiler.resolve(&program).unwrap();
    assert_eq!((samples.count, samples.taken, samples.late), (3, 1, 0));
    assert_eq!(
        kinds(&samples),
        [ProfileFrameKind::Function, ProfileFrameKind::Builtin]
    );
    assert_eq!(names(&samples)[0], "main");
    assert_eq!(samples.stacks[0].lines, [Some(2), None]);
}

// 関門: 回収の間に溜まった刻みは、回収を求めた位置の列に `<gc>` の葉を足して付ける（設計書 02-08
// 「Profiler sampling」の Collection）。標本の要求の印を立てないので、切替えの位置では刻みを取らない。
#[test]
fn ticks_during_a_collection_get_a_gc_leaf() {
    let source = "function build(n: Integer, xs: List[Integer]) -> List[Integer]\n  return if n = 0 then\n    xs\n  else\n    build(n: n - 1, xs: List.append(xs: xs, x: n))\n  end if\nend function\nfunction main() -> Unit\n  bind xs <- build(n: 20, xs: [])\n  return ()\nend function\n";
    let heap = HeapConfig {
        stress: true,
        ..HeapConfig::default()
    };
    let (step, profiler) = run_profiled(source, heap, false, 4, ExecMode::Direct, None);
    assert!(matches!(step, VmStep::Finished(_)), "{step:?}");
    let program = compiled(source);
    let samples = profiler.resolve(&program).unwrap();
    assert_eq!((samples.count, samples.taken, samples.late), (4, 1, 0));
    let kinds = kinds(&samples);
    assert_eq!(kinds.last(), Some(&ProfileFrameKind::Gc), "{kinds:?}");
    assert_eq!(names(&samples)[0], "main");
}

// 関門: idle の間に溜まった刻みは捨て、待ちは理由と待つ命令の列で数える（設計書 02-08「Profiler sampling」の
// Idle と Parking、02-09「Profiler measurements」）。どちらの IO の方式でも、時間を待つ待ちが一つ残る。要求と
// 応答の形では、応答の待ちも残る。
#[test]
fn ticks_during_idle_are_discarded_and_the_timer_wait_is_recorded() {
    use benitoite_vm::vm::profile::WaitKind;
    use std::sync::atomic::Ordering;
    let source = "import Benitoite.Unofficial.IO.Clock\nfunction main() -> Unit uses Clock.Time\n  Clock.sleep(1)\nend function\n";
    let program = compiled(source);
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let mut once = false;
        let hook: Box<benitoite_vm::vm::state::TestBoundary> = Box::new(move |state, _| {
            // 走れるタスクが無い境（この後で idle に入る）で、一度だけ刻みを置く。
            if !once && state.scheduler.ready.is_empty() {
                once = true;
                if let Some(time) = state
                    .profiler
                    .as_ref()
                    .and_then(|profiler| profiler.time.as_ref())
                {
                    time.ticks.store(50, Ordering::Relaxed);
                }
            }
            Ok(())
        });
        let (step, profiler) =
            run_profiled(source, HeapConfig::default(), false, 0, mode, Some(hook));
        assert!(matches!(step, VmStep::Finished(_)), "{mode:?}: {step:?}");
        let samples = profiler.resolve(&program).unwrap();
        assert_eq!((samples.count, samples.taken), (0, 0), "{mode:?}");
        let timers: Vec<_> = samples
            .waits
            .iter()
            .filter(|wait| wait.kind == WaitKind::Timer)
            .collect();
        assert_eq!(timers.len(), 1, "{mode:?}: {:?}", samples.waits);
        assert_eq!(timers[0].count, 1);
        let frames: Vec<(&str, ProfileFrameKind)> = timers[0]
            .frames
            .iter()
            .map(|&i| {
                let frame = &samples.frames[i as usize];
                (frame.name.as_str(), frame.kind)
            })
            .collect();
        assert_eq!(frames[0], ("main", ProfileFrameKind::Function), "{mode:?}");
        assert_eq!(
            frames.last().unwrap().1,
            ProfileFrameKind::Builtin,
            "{mode:?}"
        );
        assert_eq!(timers[0].lines[0], Some(3));
        let responses = samples
            .waits
            .iter()
            .filter(|wait| wait.kind == WaitKind::Response)
            .count();
        assert_eq!(
            responses,
            usize::from(mode == ExecMode::Request),
            "{mode:?}: {:?}",
            samples.waits
        );
    }
}

// 関門: 直接の呼出しの形で handler 表の関数が実行を止めたとき（`Process.exit`）、停止の手順の始めの列は要求元の
// タスクの保存した列で、組込みの関数を葉にする（設計書 02-08「Profiler sampling」の Shutdown）。
#[test]
fn a_stop_by_a_served_request_has_the_builtin_as_its_leaf() {
    // 強制の回収の構成では、ヒープの層が全てのヒープで強制の回収を有効にする（`HeapConfig` の `stress` を外しても
    // 上書きする）ので、始めに置いた刻みが停止の前の回収で `<gc>` に付き、停止の列まで残らない。この構成では
    // 下の `a_stop_by_a_served_request_keeps_its_stack_for_ticks_during_the_shutdown` が同じ列を確かめる。
    if cfg!(feature = "gc-stress") {
        return;
    }
    let source = "import Benitoite.Unofficial.IO.Process\nfunction main() -> Unit uses Process.Exit\n  return Process.exit(3)\nend function\n";
    let (step, profiler) = run_profiled(
        source,
        HeapConfig::default(),
        false,
        2,
        ExecMode::Direct,
        None,
    );
    assert!(matches!(&step, VmStep::Stopped(_)), "{step:?}");
    let program = compiled(source);
    let samples = profiler.resolve(&program).unwrap();
    assert_eq!((samples.count, samples.taken, samples.late), (2, 1, 0));
    // 組込みの関数の葉は、組込みの関数の参照の名前である。
    assert_eq!(names(&samples), ["main", "Process.exit"]);
    assert_eq!(
        kinds(&samples),
        [ProfileFrameKind::Function, ProfileFrameKind::Builtin]
    );
    assert_eq!(samples.stacks[0].lines, [Some(3), None]);
}

// 関門: 直接の呼出しの形で handler 表の関数が実行を止めたとき、停止の手順の始めに読んだ要求元のタスクの列（組込みの
// 関数が葉）を、手順の間の刻みのために残す。始めの刻みを 0 にし、停止の手順の後で刻みを置くので、強制の回収の
// 構成でも回収が刻みを取らない（設計書 02-08「Profiler sampling」の Shutdown）。
#[test]
fn a_stop_by_a_served_request_keeps_its_stack_for_ticks_during_the_shutdown() {
    use std::sync::atomic::Ordering;
    let source = "import Benitoite.Unofficial.IO.Process\nfunction main() -> Unit uses Process.Exit\n  return Process.exit(3)\nend function\n";
    let (step, profiler) = run_profiled_then(
        source,
        HeapConfig::default(),
        false,
        0,
        ExecMode::Direct,
        None,
        |profiler| {
            profiler
                .time
                .as_ref()
                .unwrap()
                .ticks
                .store(2, Ordering::Relaxed);
        },
    );
    assert!(matches!(&step, VmStep::Stopped(_)), "{step:?}");
    let program = compiled(source);
    let samples = profiler.resolve(&program).unwrap();
    assert_eq!((samples.count, samples.taken, samples.late), (2, 1, 0));
    assert_eq!(names(&samples), ["main", "Process.exit"]);
    assert_eq!(
        kinds(&samples),
        [ProfileFrameKind::Function, ProfileFrameKind::Builtin]
    );
    assert_eq!(samples.stacks[0].lines, [Some(3), None]);
}

// 関門: タスクを起動して待たずに終わる組込みの関数（空の列の `Task.all`）の後も、印を一度読み、その関数を葉にした
// 列に刻みを付ける（設計書 02-08「Profiler sampling」の組込みの関数の後の読み込み）。
#[test]
fn a_spawn_that_completes_without_waiting_reads_the_flag_after_it() {
    let source = "function main() -> Unit\n  bind empty: List[Integer] <- Task.all([])\n  return ()\nend function\n";
    let (step, profiler) = run_profiled(
        source,
        HeapConfig::default(),
        true,
        3,
        ExecMode::Direct,
        None,
    );
    assert!(matches!(step, VmStep::Finished(_)), "{step:?}");
    let program = compiled(source);
    let samples = profiler.resolve(&program).unwrap();
    assert_eq!((samples.count, samples.taken, samples.late), (3, 1, 0));
    assert_eq!(names(&samples), ["main", "Task.all"]);
    assert_eq!(samples.stacks[0].lines, [Some(2), None]);
}

// 測り方（測らない・時間の標本・呼出しの回数の標本）。
#[derive(Clone, Copy, Debug)]
enum Measure {
    Off,
    Time,
    Calls(u32),
}

// 切替えを記録する選び手で、予算 `budget` と回収の構成 `heap` で動かす。終わり方、切替えの記録、名前と行に写した
// 標本（測るときだけ）と、原型と命令の番号の形の標本を返す。時間の標本は、標本の要求の印と刻みを始めに置く。
type Measured = (
    VmStep,
    String,
    Option<RunSamples>,
    Vec<(Vec<benitoite_vm::vm::profile::RawFrame>, u64)>,
);

fn run_measured(source: &str, measure: Measure, budget: u32, heap: HeapConfig) -> Measured {
    use benitoite_vm::runtime::sched::testing::ScheduleHandle;
    use benitoite_vm::vm::profile::{SamplingMode, TimeSampling};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64};
    let program = compiled(source);
    let profiler = match measure {
        Measure::Off => None,
        Measure::Time => Some(ProfilerConfig::default()),
        Measure::Calls(interval) => Some(ProfilerConfig {
            sampling: SamplingMode::Calls,
            calls_interval: interval,
            ..ProfilerConfig::default()
        }),
    };
    let config = VmConfig {
        call_budget: budget,
        profiler,
        ..VmConfig::default()
    };
    let mut vm = Vm::new(
        &program,
        config,
        heap,
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
    let request = Arc::new(AtomicBool::new(true));
    if matches!(measure, Measure::Time) {
        vm.state.profiler.as_mut().unwrap().time = Some(TimeSampling {
            request: Arc::clone(&request),
            ticks: Arc::new(AtomicU64::new(5)),
            interrupt: Some(Arc::new(AtomicBool::new(false))),
        });
    }
    let script = ScheduleHandle::new(Vec::new(), false);
    vm.use_schedule(script.clone());
    vm.start_main().unwrap();
    let mut services = io();
    if matches!(measure, Measure::Time) {
        services.rt.interrupt = Box::new(RequestFlag(Arc::clone(&request)));
    }
    let step = loop {
        match vm.run(services.runtime(ExecMode::Direct)) {
            VmStep::Requests(ids) => {
                for id in ids {
                    vm.serve_request(&mut services.rt, id);
                }
            }
            step @ (VmStep::Finished(_) | VmStep::Stopped(_)) => break step,
        }
    };
    let record = format!("{:?}", script.record().events);
    let (samples, raw) = match vm.state.profiler.take() {
        Some(mut profiler) => {
            profiler.finish_shutdown();
            profiler.finish_waits(&mut vm.state.scheduler);
            let mut raw = profiler.raw_samples();
            raw.sort_by_key(|sample| format!("{sample:?}"));
            (Some(profiler.resolve(&program).unwrap()), raw)
        }
        None => (None, Vec::new()),
    };
    (step, record, samples, raw)
}

const COUNT: &str = "function count(n: Integer, total: Integer) -> Integer\n  return if n = 0 then total else count(n: n - 1, total: total + 1) end if\nend function\n";

// 関門: `--profiler-calls-interval=1` では数えた呼出しの全てが標本になり、重みの和は呼出しの数に等しい。初めの
// 予算（2,500）より多くの呼出しをする再帰（予算を使い切って譲り、再開する呼出し）、譲り合う二つのタスク、
// 回収で呼び直す呼出しを含む。回収で呼び直す呼出しも、譲った後に再開する呼出しも、一度だけ数える（設計書 02-08
// 「Profiler sampling」の呼出しの回数の標本、07-03「Profiler testing」）。
#[test]
fn with_a_calls_interval_of_one_every_counted_call_is_sampled_once() {
    let scale: i64 = if cfg!(feature = "gc-stress") {
        600
    } else {
        6000
    };
    let single = format!(
        "{COUNT}function main() -> Unit\n  bind _ <- count(n: {scale}, total: 0)\n  return ()\nend function\n"
    );
    let tasks = format!(
        "{COUNT}function main() -> Unit\n  bind _ <- Task.all([lambda() return count(n: {scale}, total: 0) end lambda, lambda() return count(n: {scale}, total: 1) end lambda])\n  return ()\nend function\n"
    );
    // 初めの予算より少ない呼出しで、割当てが回収を起こす例。
    let short: i64 = 400;
    let build = format!(
        "function build(n: Integer, xs: List[Integer]) -> List[Integer]\n  return if n = 0 then\n    xs\n  else\n    build(n: n - 1, xs: List.append(xs: xs, x: n))\n  end if\nend function\nfunction main() -> Unit\n  bind xs <- build(n: {short}, xs: [])\n  return ()\nend function\n"
    );
    let calls = u64::try_from(scale).unwrap() + 1;
    let built = u64::try_from(short).unwrap() + 1;
    for (source, expected) in [(&single, calls), (&tasks, 2 * calls), (&build, built)] {
        for heap in [
            HeapConfig::default(),
            HeapConfig {
                stress: true,
                ..HeapConfig::default()
            },
        ] {
            for budget in [2_500, 7] {
                let (step, _, samples, _) = run_measured(source, Measure::Calls(1), budget, heap);
                assert!(matches!(step, VmStep::Finished(_)), "{step:?}");
                let samples = samples.unwrap();
                let context = format!("{expected} {} {budget}", heap.stress);
                assert_eq!(samples.count, expected, "{context}");
                assert_eq!(samples.taken, expected, "{context}");
                assert_eq!(samples.late, 0, "{context}");
                assert_eq!(
                    samples.stacks.iter().map(|stack| stack.weight).sum::<u64>(),
                    expected,
                    "{context}"
                );
            }
        }
    }
}

// 関門: 回収の要求・予算の尽き・タスクの切替えで遅い経路に入るだけでは標本を取らない（数え下げが 0 にならない
// 限り）。同じ入力と間隔では、二度の実行の標本の列と重みが同じで、間隔を変えると件数が変わる（設計書 02-08
// 「Profiler sampling」、06-01「Run profile」）。
#[test]
fn call_samples_are_taken_only_when_the_countdown_ends_and_repeat_across_runs() {
    let scale: i64 = if cfg!(feature = "gc-stress") {
        600
    } else {
        6000
    };
    let source = format!(
        "{COUNT}function main() -> Unit\n  bind _ <- Task.all([lambda() return count(n: {scale}, total: 0) end lambda, lambda() return count(n: {scale}, total: 1) end lambda])\n  return ()\nend function\n"
    );
    let stress = HeapConfig {
        stress: true,
        ..HeapConfig::default()
    };
    let (_, _, samples, raw) = run_measured(&source, Measure::Calls(u32::MAX), 7, stress);
    let samples = samples.unwrap();
    assert_eq!((samples.count, samples.taken), (0, 0));
    assert!(raw.is_empty());
    let mut counts = Vec::new();
    for interval in [10, 100] {
        let (_, _, first, first_raw) = run_measured(&source, Measure::Calls(interval), 7, stress);
        let (_, _, second, second_raw) = run_measured(&source, Measure::Calls(interval), 7, stress);
        // 待ちの時間は実時間なので比べない。
        let (first, second) = (first.unwrap(), second.unwrap());
        let shape = |samples: &RunSamples| {
            (
                samples.frames.clone(),
                samples.count,
                samples.taken,
                samples.late,
                samples.stacks.clone(),
            )
        };
        assert_eq!(shape(&first), shape(&second), "{interval}");
        assert_eq!(first_raw, second_raw, "{interval}");
        assert!(first.count > 0, "{interval}");
        counts.push(first.count);
    }
    assert!(counts[0] > counts[1], "{counts:?}");
}

// 関門: 二つのタスクが同じセルを更新し、版の食い違いで更新の関数を呼び直すとき、呼び直しの標本の位置は更新の関数の
// `RETURN` でなく、セルの更新の枠の下の枠の `UPDATE` の命令である。回収の後の呼び直しと譲った後の再開でも同じ
// （設計書 02-08「Profiler sampling」）。全ての標本の葉の枠は、自分の原型の中の呼ぶ命令に位置を持つ。
#[test]
fn a_cell_update_retried_after_a_version_mismatch_is_sampled_at_the_update_instruction() {
    use benitoite_core::bytecode::instr::Opcode;
    use benitoite_vm::vm::profile::RawFrame;
    let source = format!(
        "{COUNT}function bump(cell: Reference[Integer]) -> Unit uses State\n  Reference.update(reference: cell, f: lambda(value) return count(n: 30, total: value) end lambda)\n  return ()\nend function\nfunction main() -> Result[Unit, String] uses State\n  bind cell <- Reference.new(0)\n  bind _ <- Task.all([lambda() return bump(cell) end lambda, lambda() return bump(cell) end lambda])\n  return if Reference.get(cell) = 60 then Result.Ok(()) else Result.Error(\"value\") end if\nend function\n"
    );
    let program = compiled(&source);
    let opcode = |at: benitoite_vm::vm::InstrRef| {
        program.proto(at.proto).unwrap().code[usize::try_from(at.pc).unwrap()]
            .opcode()
            .unwrap()
    };
    for heap in [
        HeapConfig::default(),
        HeapConfig {
            stress: true,
            ..HeapConfig::default()
        },
    ] {
        for budget in [7, 2_500] {
            let context = format!("{} {budget}", heap.stress);
            let (step, _, _, raw) = run_measured(&source, Measure::Calls(1), budget, heap);
            assert!(
                matches!(step, VmStep::Finished(benitoite_vm::vm::MainOutcome::Ok)),
                "{context}: {step:?}"
            );
            let mut updates = 0;
            for (frames, weight) in &raw {
                let Some(RawFrame::Call {
                    proto,
                    at: Some(at),
                }) = frames.last()
                else {
                    panic!("{context}: {frames:?}");
                };
                assert_eq!(at.proto, *proto, "{context}: {frames:?}");
                assert_ne!(opcode(*at), Opcode::Return, "{context}: {frames:?}");
                if opcode(*at) == Opcode::Update {
                    updates += weight;
                }
            }
            // 予算 7 では更新の関数が途中で譲り、後に終わる方の更新が呼び直す。予算 2,500 では呼び直さない。
            if budget == 7 {
                assert!(updates > 2, "{context}: {updates}");
            } else {
                assert_eq!(updates, 2, "{context}");
            }
        }
    }
}

// 関門: 切替えの順を記録する選び手のもとで、タスク・handler・`Lazy`・回収を含む例の切替えの記録と終わり方は、
// 測らない・時間の標本・呼出しの回数の標本の三つの形で同じである。呼出しの回数の標本は予算と退避への分け方だけを
// 変える（設計書 02-08「Profiler sampling」の Profiling preserves execution、07-03「Profiler testing」）。
#[test]
fn switch_records_and_results_are_the_same_with_and_without_profiling() {
    let source = format!(
        "effect Probe\n  function ask(n: Integer) -> Integer\nend effect\n{COUNT}function work(k: Integer) -> Integer\n  bind shared <- lazy count(n: 40, total: k) end lazy\n  bind got <- handle\n    bind a <- ask(k)\n    a + Lazy.force(shared)\n  with case ask(n) -> resume(count(n: 30, total: n)) end handle\n  return got + Lazy.force(shared)\nend function\nfunction main() -> Result[Unit, String]\n  bind values <- Task.all([lambda() return work(1) end lambda, lambda() return work(2) end lambda, lambda() return work(3) end lambda])\n  return if values = [113, 116, 119] then Result.Ok(()) else Result.Error(\"values\") end if\nend function\n"
    );
    for heap in [
        HeapConfig::default(),
        HeapConfig {
            stress: true,
            ..HeapConfig::default()
        },
    ] {
        for budget in [3, 11, 2_500] {
            let (step, record, _, _) = run_measured(&source, Measure::Off, budget, heap);
            assert!(
                matches!(step, VmStep::Finished(benitoite_vm::vm::MainOutcome::Ok)),
                "{step:?}"
            );
            for measure in [
                Measure::Time,
                Measure::Calls(1),
                Measure::Calls(3),
                Measure::Calls(50),
            ] {
                let (measured, measured_record, samples, _) =
                    run_measured(&source, measure, budget, heap);
                assert_eq!(measured, step, "{measure:?} {budget}");
                assert_eq!(measured_record, record, "{measure:?} {budget}");
                assert!(samples.unwrap().count > 0, "{measure:?} {budget}");
            }
        }
    }
}

// 割当ての標本の間隔 `interval`（バイト）・予算 `budget`・回収の構成 `heap` で動かす。終わり方、ヒープの確保の
// 合計、原型と命令の番号の形の割当ての標本、受け取った知らせの数、名前と行に写した標本（写せるときだけ）を返す。
// 時間の標本の刻みは置かない。
type AllocRun = (
    VmStep,
    u64,
    Vec<(Vec<benitoite_vm::vm::profile::RawFrame>, u64)>,
    u64,
    Option<RunSamples>,
);

fn run_allocations(
    program: &CompiledProgram,
    interval: u64,
    budget: u32,
    heap: HeapConfig,
    host: Option<Box<dyn benitoite_vm::vm::external_host::ExternalHost>>,
) -> AllocRun {
    let config = VmConfig {
        call_budget: budget,
        profiler: Some(ProfilerConfig {
            alloc_interval_bytes: interval,
            ..ProfilerConfig::default()
        }),
        ..VmConfig::default()
    };
    let mut vm = Vm::new(
        program,
        config,
        heap,
        benitoite_std::builtins::funcs::PARTS,
        host,
    );
    vm.start_main().unwrap();
    let mut services = io();
    let step = loop {
        match vm.run(services.runtime(ExecMode::Direct)) {
            VmStep::Requests(ids) => {
                for id in ids {
                    vm.serve_request(&mut services.rt, id);
                }
            }
            step @ (VmStep::Finished(_) | VmStep::Stopped(_)) => break step,
        }
    };
    let total = vm.heap.stats().allocated_bytes;
    let mut profiler = *vm.state.profiler.take().unwrap();
    profiler.finish_shutdown();
    profiler.finish_waits(&mut vm.state.scheduler);
    let mut raw = profiler.raw_allocations();
    raw.sort_by_key(|sample| format!("{sample:?}"));
    let resolved = profiler.resolve(program).ok();
    let samples = resolved.as_ref().map_or(0, |samples| samples.alloc_samples);
    (step, total, raw, samples, resolved)
}

// 割当ての標本の列の一番上の呼出しの枠の位置は、その枠の原型の命令である（積んだ枠の原型と、確保した命令の
// 原型が食い違わない）。一番上の呼出しの枠の後には、組込みか外部の関数の葉だけが続く。
fn assert_leaf_positions_match(raw: &[(Vec<benitoite_vm::vm::profile::RawFrame>, u64)]) {
    use benitoite_vm::vm::profile::RawFrame;
    for (frames, _) in raw {
        let top = frames
            .iter()
            .rposition(|frame| matches!(frame, RawFrame::Call { .. }))
            .unwrap();
        let RawFrame::Call {
            proto,
            at: Some(at),
        } = frames[top]
        else {
            panic!("{frames:?}");
        };
        assert_eq!(at.proto, proto, "{frames:?}");
        assert!(
            frames[top + 1..]
                .iter()
                .all(|frame| *frame == RawFrame::BuiltinAt(at)),
            "{frames:?}"
        );
    }
}

fn alloc_names(samples: &RunSamples, stack: usize) -> Vec<String> {
    samples.allocations[stack]
        .frames
        .iter()
        .map(|&index| samples.frames[index as usize].name.clone())
        .collect()
}

// 関門: 割当ての標本は確保した命令の位置の列に付き、組込みの関数が確保した値ではその関数を葉にする。間隔 1 では
// 重みの和が確保の量と等しい。種が固定なので二度の実行で同じで、回収が
// 確保の量を戻しても標本の位置を引き継ぐので、回収を毎回の確保で行う構成でも同じ列と重みになる。測らない
// ときと終わり方は変わらない（設計書 02-09「Profiler measurements」、06-01「Run profile」の `allocations`）。
#[test]
fn allocation_samples_are_taken_at_the_allocating_instruction() {
    let source = "function build(n: Integer, xs: List[Integer]) -> List[Integer]\n  return if n = 0 then\n    xs\n  else\n    build(n: n - 1, xs: List.append(xs: xs, x: n))\n  end if\nend function\nfunction main() -> Unit\n  bind xs <- build(n: 40, xs: [])\n  bind ys <- [List.length(xs), 1, 2]\n  return ()\nend function\n";
    let program = compiled(source);
    let (step, total, raw, samples, resolved) =
        run_allocations(&program, 1, 2_500, HeapConfig::default(), None);
    assert!(matches!(step, VmStep::Finished(_)), "{step:?}");
    assert!(!raw.is_empty());
    assert_leaf_positions_match(&raw);
    let weight: u64 = raw.iter().map(|(_, weight)| weight).sum();
    assert_eq!(weight, total);
    assert!(samples >= raw.len() as u64);
    let resolved = resolved.unwrap();
    let stacks: Vec<Vec<String>> = (0..resolved.allocations.len())
        .map(|stack| alloc_names(&resolved, stack))
        .collect();
    assert!(
        stacks
            .iter()
            .any(|names| names.first().map(String::as_str) == Some("main")
                && names.last().map(String::as_str) == Some("List.append")
                && names.iter().any(|name| name == "build")),
        "{stacks:?}"
    );
    assert!(stacks.contains(&vec!["main".to_owned()]), "{stacks:?}");
    // 時間の標本の刻みは置かないので、`samples` の欄は空のまま（割当ての読み取りを `taken` に数えない）。
    assert_eq!(
        (resolved.count, resolved.taken, resolved.frames_read),
        (0, 0, 0)
    );
    let again = run_allocations(&program, 1, 2_500, HeapConfig::default(), None);
    assert_eq!((again.1, &again.2, again.3), (total, &raw, samples));
    if !cfg!(feature = "gc-stress") {
        let stressed = run_allocations(
            &program,
            1,
            2_500,
            HeapConfig {
                stress: true,
                ..HeapConfig::default()
            },
            None,
        );
        assert!(
            matches!(stressed.0, VmStep::Finished(_)),
            "{:?}",
            stressed.0
        );
        assert_eq!((stressed.1, &stressed.2), (total, &raw));
    }
    // 既定の間隔（512 KiB）では、この小さな例は標本を取らない。
    let (_, _, plain, plain_samples, _) =
        run_allocations(&program, 524_288, 2_500, HeapConfig::default(), None);
    assert!(plain.len() <= 1 && plain_samples <= 1, "{plain:?}");
}

// 関門: 待っているタスクへ子の結果を渡すときの確保は、そのタスクの保存した列の待つ命令（`Task.all`）に付き、
// 子のタスクの列に付かない。セルの更新の関数・`handle` の本体・節を積む命令の確保は、積んだ
// 枠を読まずに積んだ命令の位置に付く（設計書 02-09「Profiler measurements」）。
#[test]
fn allocations_made_for_another_task_or_while_pushing_a_frame_use_the_right_stack() {
    use benitoite_vm::vm::profile::RawFrame;
    let delivered = format!(
        "{COUNT}function main() -> Unit\n  bind xs <- Task.all([lambda() return count(n: 20, total: 0) end lambda, lambda() return count(n: 30, total: 0) end lambda])\n  return ()\nend function\n"
    );
    let program = compiled(&delivered);
    for budget in [7, 2_500] {
        let (step, _, raw, _, resolved) =
            run_allocations(&program, 1, budget, HeapConfig::default(), None);
        assert!(matches!(step, VmStep::Finished(_)), "{step:?}");
        assert_leaf_positions_match(&raw);
        // 子のタスクの中の確保（関数の値の定数を初めて作るなど）は子の列に付き、その一番上の呼出しの枠は子の原型で
        // ある。子の結果を渡すときの確保は、`<task>` の境を持たない親の列の `Task.all` の命令に付く。
        let main = program.main.unwrap();
        for (frames, _) in &raw {
            if frames.contains(&RawFrame::Task) {
                let top = frames
                    .iter()
                    .rev()
                    .find_map(|frame| {
                        if let RawFrame::Call { proto, .. } = frame {
                            Some(*proto)
                        } else {
                            None
                        }
                    })
                    .unwrap();
                assert_ne!(top, main, "{frames:?}");
            }
        }
        let resolved = resolved.unwrap();
        let stacks: Vec<Vec<String>> = (0..resolved.allocations.len())
            .map(|stack| alloc_names(&resolved, stack))
            .collect();
        assert!(
            stacks.contains(&vec!["main".to_owned(), "Task.all".to_owned()]),
            "{stacks:?}"
        );
    }
    let pushed = format!(
        "{COUNT}effect Ask\n  function ask(value: Integer) -> Integer\nend effect\nfunction compute(n: Integer) -> Integer uses Ask\n  bind got <- ask(n)\n  return got + 1\nend function\nfunction bump(cell: Reference[Integer]) -> Unit uses State\n  Reference.update(reference: cell, f: lambda(value) return count(n: 30, total: value) end lambda)\n  return ()\nend function\nfunction main() -> Result[Unit, String] uses State\n  bind cell <- Reference.new(0)\n  bind _ <- Task.all([lambda() return bump(cell) end lambda, lambda() return bump(cell) end lambda])\n  bind value <- handle\n    compute(1)\n  with\n    case ask(n) -> resume(n + 1)\n  end handle\n  bind direct <- handle\n    List.length(Task.all([lambda() return ask(0) end lambda]))\n  with\n    case ask(n) -> resume(n)\n  end handle\n  return if Reference.get(cell) = 60 then Result.Ok(()) else Result.Error(Integer.toString(value + direct)) end if\nend function\n"
    );
    let program = compiled(&pushed);
    for heap in [
        HeapConfig::default(),
        HeapConfig {
            stress: true,
            ..HeapConfig::default()
        },
    ] {
        for budget in [7, 2_500] {
            let (step, _, raw, _, resolved) = run_allocations(&program, 1, budget, heap, None);
            assert!(
                matches!(step, VmStep::Finished(benitoite_vm::vm::MainOutcome::Ok)),
                "{step:?}"
            );
            assert_leaf_positions_match(&raw);
            assert!(resolved.is_some());
        }
    }
}

#[derive(Debug)]
struct AllocatingHost;

impl benitoite_vm::vm::external_host::ExternalHost for AllocatingHost {
    fn call<'e>(
        &mut self,
        _interrupt: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
        _table: &benitoite_core::bytecode::program::ExternalTable,
        _index: u32,
        ctx: &mut benitoite_vm::runtime::heap::NoGcCtx<'e>,
        _args: &[benitoite_vm::runtime::heap::Value<'e>],
    ) -> Result<
        benitoite_vm::runtime::heap::Value<'e>,
        benitoite_vm::vm::external_host::ExternalFailure,
    > {
        Ok(ctx.alloc_str(&"x".repeat(200), "external").unwrap())
    }
}

// 関門: 外部の関数の結果から作った値の確保は、`EXT` の命令の位置に、その外部の関数を葉にして付く（設計書 02-09
// 「Profiler measurements」）。
#[test]
fn allocations_from_an_external_result_have_the_external_function_as_leaf() {
    use benitoite_core::bytecode::asm::ProgramBuilder;
    use benitoite_core::bytecode::instr::Opcode;
    use benitoite_core::bytecode::program::ConstDesc;
    use benitoite_vm::vm::InstrRef;
    use benitoite_vm::vm::profile::RawFrame;
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    b.code(main).unwrap().op(Opcode::Ext, 1, 0, 0);
    b.loadk(main, 13, ConstDesc::Unit).unwrap();
    b.code(main).unwrap().ret(13);
    let program = &mut b.program;
    let source = std::sync::Arc::new(benitoite_core::external_decl::ComponentSource {
        display: "x.wasm".into(),
        bytes: std::sync::Arc::from([]),
    });
    program
        .externals
        .components
        .push(std::sync::Arc::clone(&source));
    program
        .externals
        .functions
        .push(benitoite_core::bytecode::program::ExternalRef {
            spec: std::sync::Arc::new(benitoite_core::external_decl::ExternalSpec {
                result_check: None,
                adapter: None,
                id: 0,
                function: "f".into(),
                component: source,
                instance: None,
                export: "f".into(),
                params: vec![benitoite_core::external_decl::WitPlan::S64],
                result: Some(benitoite_core::external_decl::WitPlan::S64),
                route: benitoite_core::external_decl::ExternalRoute::of(
                    &[benitoite_core::external_decl::WitPlan::S64],
                    Some(&benitoite_core::external_decl::WitPlan::S64),
                ),
            }),
            component: 0,
            arity: 1,
        });
    let program = b.finish(main).unwrap();
    let (step, total, raw, _, _) = run_allocations(
        &program,
        1,
        2_500,
        HeapConfig::default(),
        Some(Box::new(AllocatingHost)),
    );
    assert!(matches!(step, VmStep::Finished(_)), "{step:?}");
    let at = InstrRef { proto: main, pc: 0 };
    let weight: u64 = raw.iter().map(|(_, weight)| weight).sum();
    assert_eq!(weight, total);
    assert!(
        raw.iter().any(|(frames, _)| frames.as_slice()
            == [
                RawFrame::Call {
                    proto: main,
                    at: Some(at)
                },
                RawFrame::BuiltinAt(at)
            ]),
        "{raw:?}"
    );
}

// 原型の名前が `name` の原型の番号。
fn proto_named(
    program: &CompiledProgram,
    name: &str,
) -> benitoite_core::bytecode::program::ProtoIdx {
    let index = program
        .protos
        .iter()
        .position(|proto| proto.name == name)
        .unwrap();
    benitoite_core::bytecode::program::ProtoIdx(u32::try_from(index).unwrap())
}

// 原型 `proto` の中で、命令の種類が `opcode` の最初の命令の位置。
fn first_instr(
    program: &CompiledProgram,
    proto: benitoite_core::bytecode::program::ProtoIdx,
    opcode: benitoite_core::bytecode::instr::Opcode,
) -> benitoite_vm::vm::InstrRef {
    let code = &program.proto(proto).unwrap().code;
    let pc = code
        .iter()
        .position(|instr| instr.opcode() == Some(opcode))
        .unwrap();
    benitoite_vm::vm::InstrRef {
        proto,
        pc: u32::try_from(pc).unwrap(),
    }
}

// 関門: 割当ての標本の組込みの関数の葉は、その関数を呼んだ命令の位置にだけ付く。継続を捕えた節の確保は、節の
// 最初の命令が組込みの関数の呼出し（`PRIM`）でもその関数を葉にせず、`handle` を評価した枠の `HANDLE` の命令に
// 付く。言語のハンドラが受けた `IO` の命令（直接の再開）の確保も、呼ばなかった組込みの関数を葉にしない。間隔 1 では
// 重みの和が確保の量と等しい（設計書 02-09「Profiler measurements」）。
#[test]
fn allocation_leaves_name_only_the_builtins_that_ran() {
    use benitoite_core::bytecode::instr::Opcode;
    use benitoite_vm::vm::profile::RawFrame;
    let heap = HeapConfig {
        stress: false,
        ..HeapConfig::default()
    };
    // 同じ組込みの関数の一回の確保の量（節の中の確保と比べる）。
    let single = compiled(
        "function main() -> Unit\n  bind empty <- Bytes.empty()\n  return ()\nend function\n",
    );
    let main = single.main.unwrap();
    let prim = first_instr(&single, main, Opcode::Prim);
    let (_, total, raw, _, _) = run_allocations(&single, 1, 2_500, heap, None);
    let one = raw
        .iter()
        .find(|(frames, _)| frames.last() == Some(&RawFrame::BuiltinAt(prim)))
        .map(|(_, weight)| *weight)
        .unwrap();
    assert_eq!(raw.iter().map(|(_, weight)| weight).sum::<u64>(), total);
    let captured = compiled(
        "effect Ask\n  function ask(value: Integer) -> Bytes\nend effect\nfunction compute(n: Integer) -> Bytes uses Ask\n  return ask(n)\nend function\nfunction main() -> Unit\n  bind got <- handle\n    compute(1)\n  with\n    case ask(n) -> resume(Bytes.empty())\n  end handle\n  return ()\nend function\n",
    );
    let main = captured.main.unwrap();
    let clause = proto_named(&captured, "<case Ask.ask>");
    // 節の最初の命令が組込みの関数の呼出しであること（この試験の前提）。
    let start = benitoite_vm::vm::InstrRef {
        proto: clause,
        pc: 0,
    };
    assert_eq!(
        captured.proto(clause).unwrap().code[0].opcode(),
        Some(Opcode::Prim)
    );
    let handle = first_instr(&captured, main, Opcode::Handle);
    let (step, total, raw, _, _) = run_allocations(&captured, 1, 2_500, heap, None);
    assert!(matches!(step, VmStep::Finished(_)), "{step:?}");
    assert_eq!(raw.iter().map(|(_, weight)| weight).sum::<u64>(), total);
    assert_leaf_positions_match(&raw);
    // 節の位置 0 の組込みの関数の葉には、その関数の確保だけが付く。
    let at_start: u64 = raw
        .iter()
        .filter(|(frames, _)| frames.last() == Some(&RawFrame::BuiltinAt(start)))
        .map(|(_, weight)| weight)
        .sum();
    assert_eq!(at_start, one, "{raw:?}");
    // 継続の確保は、`handle` を評価した `main` の `HANDLE` の命令に、葉を付けずに付く。
    assert!(
        raw.iter().any(|(frames, weight)| *weight > 0
            && frames.as_slice()
                == [RawFrame::Call {
                    proto: main,
                    at: Some(handle)
                }]),
        "{raw:?}"
    );
    let direct = compiled(
        "import Benitoite.Unofficial.IO.Console\nfunction main() -> Unit uses Console.Write\n  bind _ <- handle\n    Task.all([lambda() return Console.writeLine(\"hi\") end lambda])\n  with\n    case Console.writeLine(text) -> resume(())\n  end handle\n  return ()\nend function\n",
    );
    let lambda = proto_named(&direct, "<lambda>");
    let io = first_instr(&direct, lambda, Opcode::Io);
    let (step, total, raw, _, _) = run_allocations(&direct, 1, 2_500, heap, None);
    assert!(matches!(step, VmStep::Finished(_)), "{step:?}");
    assert_eq!(raw.iter().map(|(_, weight)| weight).sum::<u64>(), total);
    // 言語のハンドラが受けた `Console.writeLine` は呼ばれていないので、その葉は無い。直接の再開の確保は、葉の無い
    // `IO` の命令の位置に付く。
    assert!(
        raw.iter()
            .all(|(frames, _)| !frames.contains(&RawFrame::BuiltinAt(io))),
        "{raw:?}"
    );
    assert!(
        raw.iter().any(|(frames, _)| frames.last()
            == Some(&RawFrame::Call {
                proto: lambda,
                at: Some(io)
            })),
        "{raw:?}"
    );
}

// 関門: 起動のときの確保（`main` の関数の値と最初のタスク）の割当ての標本は、`main` の枠の始めの位置に付き、
// `main` の最初の確保の命令に持ち越さない。一度も確保しない `main` でも、間隔 1 では重みの和が確保の量と等しい
// （設計書 02-09「Profiler measurements」）。
#[test]
fn allocations_at_the_start_are_sampled_at_the_start_of_main() {
    use benitoite_vm::vm::profile::RawFrame;
    let program = compiled("function main() -> Unit\n  return ()\nend function\n");
    let main = program.main.unwrap();
    for heap in [
        HeapConfig {
            stress: false,
            ..HeapConfig::default()
        },
        HeapConfig {
            stress: true,
            ..HeapConfig::default()
        },
    ] {
        let (step, total, raw, samples, resolved) = run_allocations(&program, 1, 2_500, heap, None);
        assert!(matches!(step, VmStep::Finished(_)), "{step:?}");
        assert!(total > 0);
        assert!(samples > 0);
        assert_eq!(
            raw,
            [(
                vec![RawFrame::Call {
                    proto: main,
                    at: Some(benitoite_vm::vm::InstrRef { proto: main, pc: 0 })
                }],
                total
            )]
        );
        let resolved = resolved.unwrap();
        assert_eq!(alloc_names(&resolved, 0), ["main"]);
    }
}

// 関門: タスクの取り消しで、捕えた継続が `resume` されずに捨てられると、`dropped` に数える（設計書 02-08「Profiler
// sampling」の操作の回数）。負けたタスクは継続を捕えた節の中で印を立ててから長く眠り、勝つタスクは印が立つまで
// 短く眠り直してから終わって取り消す。実時間の長さの競りに依らず、負けるタスクが節に入った後に勝つタスクが返る。
#[test]
fn a_continuation_dropped_by_task_cancellation_is_counted_as_dropped() {
    let source = "import Benitoite.Unofficial.IO.Clock\neffect Ask\n  function ask(value: Integer) -> Integer\nend effect\nfunction slow(entered: Reference[Boolean]) -> Integer uses Clock.Time, State\n  return handle\n    ask(1)\n  with\n    case ask(n) ->\n      Reference.set(reference: entered, value: true)\n      Clock.sleep(3600000)\n      resume(n)\n  end handle\nend function\nfunction quick(entered: Reference[Boolean]) -> Integer uses Clock.Time, State\n  Clock.sleep(1)\n  if Reference.get(entered) then return 2 end if\n  return quick(entered)\nend function\nfunction main() -> Unit uses Clock.Time, State\n  bind entered <- Reference.new(false)\n  bind winner <- Task.race([lambda() return slow(entered) end lambda, lambda() return quick(entered) end lambda])\n  return ()\nend function\n";
    let program = compiled(source);
    let (step, _, _, _, resolved) =
        run_allocations(&program, 1 << 30, 2_500, HeapConfig::default(), None);
    assert!(matches!(step, VmStep::Finished(_)), "{step:?}");
    let operations = resolved.unwrap().operations;
    assert_eq!(operations.len(), 1, "{operations:?}");
    let c = operations[0].counts;
    assert_eq!(
        (
            operations[0].name.as_str(),
            operations[0].line,
            [c.clauses, c.captured, c.resumed, c.dropped, c.direct]
        ),
        ("Ask.ask", Some(7), [1, 1, 0, 1, 0])
    );
}

// 関門: 言語の節が受けた操作の回数を、操作の命令の位置ごとに数える。継続を捕えた節（`captured`）と直接の再開の
// 継続を受けた節（`direct`）の和が `clauses`、捕えた継続の再開と再開せずに捨てた継続（E-DropRel）は継続の一番上の
// 操作の命令に付く。同じ行の二つの呼出しは一行に合わせる。停止の手順が捨てた継続は数えない。二度の実行で同じで、
// 測る形に依らない（設計書 02-08「Profiler sampling」、06-01「Run profile」の `operations`）。
#[test]
fn effect_operations_are_counted_per_operation_and_site() {
    let source = "effect Ask\n  function ask(value: Integer) -> Integer\nend effect\nfunction twice(n: Integer) -> Integer uses Ask\n  return ask(n) + ask(n + 1)\nend function\nfunction main() -> Unit\n  bind resumed <- handle\n    twice(1)\n  with\n    case ask(n) -> resume(n * 2)\n  end handle\n  bind dropped <- handle\n    ask(5)\n  with\n    case ask(n) -> n\n  end handle\n  bind direct <- handle\n    List.length(Task.all([lambda() return ask(0) end lambda, lambda() return ask(1) end lambda]))\n  with\n    case ask(n) -> resume(n)\n  end handle\n  return ()\nend function\n";
    let program = compiled(source);
    let rows = |budget: u32, heap: HeapConfig| {
        let (step, _, _, _, resolved) = run_allocations(&program, 1 << 30, budget, heap, None);
        assert!(matches!(step, VmStep::Finished(_)), "{step:?}");
        let mut rows: Vec<(String, Option<u32>, [u64; 5])> = resolved
            .unwrap()
            .operations
            .iter()
            .map(|operation| {
                assert!(operation.source.is_some());
                let c = operation.counts;
                (
                    operation.name.clone(),
                    operation.line,
                    [c.clauses, c.captured, c.resumed, c.dropped, c.direct],
                )
            })
            .collect();
        rows.sort();
        rows
    };
    let expected = vec![
        ("Ask.ask".to_owned(), Some(5), [2, 2, 2, 0, 0]),
        ("Ask.ask".to_owned(), Some(14), [1, 1, 0, 1, 0]),
        ("Ask.ask".to_owned(), Some(19), [2, 0, 0, 0, 2]),
    ];
    for heap in [
        HeapConfig::default(),
        HeapConfig {
            stress: true,
            ..HeapConfig::default()
        },
    ] {
        for budget in [7, 2_500] {
            assert_eq!(rows(budget, heap), expected, "{budget}");
        }
    }
    // 継続を捕えた節の中で止まると、停止の手順が継続を捨てるが、`dropped` に数えない。
    let stopped = compiled(
        "effect Ask\n  function ask(value: Integer) -> Integer\nend effect\nfunction main() -> Unit\n  bind v <- handle\n    ask(1)\n  with\n    case ask(n) ->\n      bind zero <- n - n\n      n div zero\n  end handle\n  return ()\nend function\n",
    );
    let (step, _, _, _, resolved) =
        run_allocations(&stopped, 1 << 30, 2_500, HeapConfig::default(), None);
    assert!(matches!(step, VmStep::Stopped(_)), "{step:?}");
    let operations = resolved.unwrap().operations;
    assert_eq!(operations.len(), 1);
    let c = operations[0].counts;
    assert_eq!(
        (
            operations[0].line,
            [c.clauses, c.captured, c.resumed, c.dropped, c.direct]
        ),
        (Some(6), [1, 1, 0, 0, 0])
    );
    // 測らない実行と回数の標本でも、終わり方は同じ（操作の回数は速い経路の外で数える）。
    let plain = {
        let mut vm = Vm::new(
            &program,
            VmConfig::default(),
            HeapConfig::default(),
            benitoite_std::builtins::funcs::PARTS,
            None,
        );
        vm.start_main().unwrap();
        let mut services = io();
        loop {
            match vm.run(services.runtime(ExecMode::Direct)) {
                VmStep::Requests(ids) => {
                    for id in ids {
                        vm.serve_request(&mut services.rt, id);
                    }
                }
                step @ (VmStep::Finished(_) | VmStep::Stopped(_)) => break step,
            }
        }
    };
    assert!(matches!(plain, VmStep::Finished(_)), "{plain:?}");
}
