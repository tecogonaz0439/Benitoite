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
        assert_eq!(samples.frames_read, u64::from(limit) + 1);
        // 根の側の最後の枠の行は、読まない次の枠が記録した呼んだ命令の行。`main` だけなら 11 行目の呼出し、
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
    // 葉は節の中の割り算（15 行目）。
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
    // `main` の位置は次の枠が記録した呼んだ命令（設計書 02-08「Profiler sampling」の手順 1）。
    // 末尾呼出しで置き換わった後は、その記録は `countdown` の中の末尾呼出し（5 行目）である。
    assert_eq!(lines[0], Some(5), "{lines:?}");
}
