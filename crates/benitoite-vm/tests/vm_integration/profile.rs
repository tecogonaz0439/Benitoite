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
    assert_eq!(names(&samples), ["main", "Benitoite.IO.Process.exit"]);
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
