//! セルの更新の枠と回収の根の契約（設計書 02-08「Mutable cells」）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use super::prelude::*;
use benitoite_core::bytecode::asm::ProgramBuilder;
use benitoite_vm::runtime::heap::{Heap, HeapConfig};
use benitoite_vm::runtime::io::services::RunInput;
use benitoite_vm::vm::dispatch::test_support::TestIo;
use benitoite_vm::vm::unwind::{self, ReturnStage, ReturnWork, UnwindCause, UnwindStep};
use benitoite_vm::vm::{TaskId, Vm};

fn stress() -> HeapConfig {
    HeapConfig {
        stress: true,
        ..HeapConfig::default()
    }
}
fn services() -> TestIo {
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
fn cell_frame(state: &RunState) -> &CellUpdate {
    let Some(OtherKind::CellUpdate(frame)) =
        state.segment().unwrap().others.last().map(|o| &o.kind)
    else {
        panic!("cell update frame missing")
    };
    frame
}
fn at() -> InstrRef {
    InstrRef {
        proto: ProtoIdx(0),
        pc: 0,
    }
}

// 関門: 原因による書き込みの禁止、版の比較、戻り値の根を一つの表で確かめる。
// 一つのタスクのスクリプトは Retry や Cancel を作れず、ReturnWork だけに残る
// 値の回収の時点も選べない。公開の unwind_cell_update を使い、差し込み口を加えない。
#[test]
fn unwind_respects_version_and_cause_and_roots_the_returned_value() {
    for (cause, changed, writes) in [
        (UnwindCause::Return, false, true),
        (UnwindCause::Return, true, false),
        (UnwindCause::Cancel, false, false),
        (UnwindCause::DropRel, false, false),
        (UnwindCause::Stop, false, false),
    ] {
        let mut heap = Heap::new(stress());
        let mut state = RunState::new(
            VmConfig::default(),
            0,
            benitoite_std::builtins::funcs::PARTS,
            None,
        );
        heap.epoch(|ctx| {
            let cell = ctx.alloc_cell(Value::Int(7));
            let version = ctx.cell_version(cell).unwrap();
            if changed {
                ctx.cell_set(cell, Value::Int(8)).unwrap();
            }
            let result = ctx.alloc_str("updated", "test").unwrap();
            state.returning = Some(ReturnWork {
                value: ctx.new_slot(result),
                dest: ReturnDest::Pending,
                stage: ReturnStage::Wrapping,
                at: at(),
            });
            state.stack.segments.push(benitoite_vm::vm::frame::Segment {
                others: vec![OtherFrame {
                    depth: 0,
                    kind: OtherKind::CellUpdate(CellUpdate {
                        at: at(),
                        cell: ctx.new_slot(cell),
                        version,
                        func: Slot::default(),
                    }),
                }],
                ..benitoite_vm::vm::frame::Segment::default()
            });
        });
        // 関数の結果は ReturnWork::value 以外から辿れない状態で回収する。
        heap.collect(&state);
        heap.epoch(|ctx| {
            let other = state.segment_mut().unwrap().others.pop().unwrap();
            let OtherKind::CellUpdate(frame) = &other.kind else {
                panic!("cell update required")
            };
            let step = unwind::unwind_cell_update(
                ctx,
                &mut state,
                TaskId {
                    index: 0,
                    generation: 0,
                },
                frame,
                cause,
            )
            .unwrap();
            if cause == UnwindCause::Return && changed {
                assert!(matches!(step, UnwindStep::Retry));
            } else {
                assert!(matches!(step, UnwindStep::Popped));
            }
            let cell = ctx.load(&frame.cell);
            if writes {
                assert_eq!(ctx.str(ctx.cell_get(cell).unwrap()), Some("updated"));
                assert_eq!(ctx.cell_version(cell), Some(1));
                assert!(matches!(
                    ctx.load(&state.returning.as_ref().unwrap().value),
                    Value::Unit
                ));
            } else {
                assert_eq!(
                    ctx.cell_get(cell).unwrap().as_int(),
                    Some(if changed { 8 } else { 7 })
                );
                assert_eq!(ctx.cell_version(cell), Some(u64::from(changed)));
                assert_eq!(
                    ctx.str(ctx.load(&state.returning.as_ref().unwrap().value)),
                    Some("updated")
                );
            }
            ctx.discard(other);
            ctx.discard(state.returning.take().unwrap());
        });
        heap.collect(&state);
        assert!(heap.object_ids().is_empty());
        assert!(heap.take_fault().is_none());
    }
}

// 関門: 実際の UPDATE と末尾呼び出しを進め、被演算子の最後の使用の後の根を確かめる。
// 関数自身の呼び出しの枠も末尾呼び出しで置き換わるので、元の関数は更新枠だけに残る。
#[test]
fn update_frame_is_the_only_root_for_cell_and_original_function() {
    super::miri_helpers::check_cell_update_roots();
}

// 関門: タスクなしで版の不一致を作り、本物の戻りの経路から安全点・再開・呼び直しを通す。
// 枠の version、ret、ReturnWork の手放しを忘れた退行と、二重の tick を捕まえる。
#[test]
fn retry_reloads_version_and_argument_after_collecting_and_returns_to_same_destination() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 3).unwrap();
    let callback = b.proto("increment", 1, 2).unwrap();
    b.code(main).unwrap().op(Opcode::Update, 0, 1, 2);
    b.code(main).unwrap().ret(0);
    b.loadk(callback, 1, ConstDesc::Int(1)).unwrap();
    b.code(callback).unwrap().op(Opcode::AddI, 0, 0, 1);
    b.code(callback).unwrap().ret(0);
    let program = b.finish(main).unwrap();
    let config = VmConfig {
        call_budget: 7,
        ..VmConfig::default()
    };
    let mut vm = Vm::new(
        &program,
        config,
        stress(),
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
    vm.start_main().unwrap();
    vm.state.frame_mut().unwrap().pc = 1;
    let return_at = InstrRef {
        proto: callback,
        pc: 2,
    };
    vm.heap.epoch(|ctx| {
        let cell = ctx.alloc_cell(Value::Int(1));
        ctx.cell_set(cell, Value::Int(20)).unwrap();
        let func = ctx.alloc_fields(FieldsKind::Func, callback.0, &[]).unwrap();
        vm.state.segment_mut().unwrap().others.push(OtherFrame {
            depth: 1,
            kind: OtherKind::CellUpdate(CellUpdate {
                at: InstrRef { proto: main, pc: 0 },
                cell: ctx.new_slot(cell),
                version: 0,
                func: ctx.new_slot(func),
            }),
        });
        vm.state.meter.grow(1, 0);
        vm.state.returning = Some(ReturnWork {
            value: ctx.new_slot(Value::Int(2)),
            dest: ReturnDest::Reg { segment: 0, reg: 0 },
            stage: ReturnStage::Wrapping,
            at: return_at,
        });
        assert!(matches!(
            handlers::continue_return(&program, &mut vm.state, ctx, None).unwrap(),
            Control::Collect
        ));
        clear_dead_registers(&program, &mut vm.state, ctx).unwrap();
    });
    let budget = vm.state.budget;
    assert_eq!(vm.state.precall_done, Some(return_at));
    assert_eq!(cell_frame(&vm.state).version, 0);
    vm.heap.collect(&vm.state);
    vm.heap.epoch(|ctx| {
        assert!(matches!(
            handlers::continue_return(&program, &mut vm.state, ctx, None).unwrap(),
            Control::Reload
        ));
        assert_eq!(vm.state.budget, budget);
        assert!(vm.state.precall_done.is_none());
        assert!(vm.state.returning.is_none());
        assert_eq!(cell_frame(&vm.state).version, 1);
        assert_eq!(vm.state.frame().unwrap().ret, Some(0));
        let base = index(vm.state.frame().unwrap().base).unwrap();
        assert_eq!(
            ctx.load(&vm.state.segment().unwrap().regs[base]).as_int(),
            Some(20)
        );
        // 呼び直しの後は版が一致し、同じ枠が書き込みを行う。戻りの値は更新した引数に 1 を加える。
        let cell = ctx.load(&cell_frame(&vm.state).cell);
        vm.state.constants.push(Some(ctx.new_slot(cell)));
    });
    assert_eq!(
        vm.run(services().runtime(ExecMode::Direct)),
        VmStep::Finished(MainOutcome::Ok)
    );
    vm.heap.epoch(|ctx| {
        let cell = ctx.load(vm.state.constants.last().unwrap().as_ref().unwrap());
        assert_eq!(ctx.cell_get(cell).unwrap().as_int(), Some(21));
        assert_eq!(ctx.cell_version(cell), Some(2));
    });
    assert_eq!(vm.state.meter.bytes(), 0);
    assert!(vm.heap.take_fault().is_none());
}

// 関門: 実際のスクリプトを停止まで動かす。unwind の単体テストだけでは、停止の辿りが
// 誤って Return を原因にしてセルを書き換える退行を捕まえない。観察するセルだけを
// 定数の根にも残す（停止が積み重ねと RootStack を消すため）。本番の口は増やさない。
#[test]
fn division_by_zero_in_update_stops_without_writing_cell() {
    use benitoite_core::pipeline::{self, CheckOptions};
    let source = b"function main() -> Unit uses State\n bind r <- Reference.new(7)\n Reference.update(reference: r, f: lambda(value: Integer) return value div 0 end lambda)\n return ()\nend function\n";
    let checked = pipeline::check_text(
        "stopped-cell.bnt",
        source,
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let checked_program = checked.program.unwrap();
    let core = pipeline::desugar_checked(&checked_program).unwrap();
    let program =
        pipeline::compile(&core, checked.sources, &checked_program.types.narrowed).unwrap();
    let config = VmConfig::default();
    let mut vm = Vm::new(
        &program,
        config,
        stress(),
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
    vm.start_main().unwrap();
    let mut io = services();
    let exit = vm.heap.epoch(|ctx| {
        run_epoch(
            &program,
            config,
            &mut vm.state,
            ctx,
            io.runtime(ExecMode::Direct),
        )
    });
    assert_eq!(exit, LoopExit::Collect);
    vm.heap.epoch(|ctx| {
        let cell = vm
            .state
            .segment()
            .unwrap()
            .regs
            .iter()
            .map(|s| ctx.load(s))
            .find(|v| ctx.cell_version(*v).is_some())
            .unwrap();
        vm.state.constants.push(Some(ctx.new_slot(cell)));
    });
    vm.heap.collect(&vm.state);
    let VmStep::Stopped(end) = vm.run(io.runtime(ExecMode::Direct)) else {
        panic!("program did not stop")
    };
    let StopReason::Error(info) = end.reason else {
        panic!("expected runtime error")
    };
    assert_eq!(info.stop, Stop::Runtime(RuntimeError::DivisionByZero));
    vm.heap.epoch(|ctx| {
        let cell = ctx.load(vm.state.constants.last().unwrap().as_ref().unwrap());
        assert_eq!(ctx.cell_get(cell).unwrap().as_int(), Some(7));
        assert_eq!(ctx.cell_version(cell), Some(0));
    });
    assert_eq!(vm.state.meter.bytes(), 0);
    assert!(vm.state.returning.is_none());
    assert!(vm.heap.take_fault().is_none());
}

// 関門: 版の不一致による呼び直しの冷たい経路で標本を取ると、葉は親枠の `UPDATE` の命令になり、降りた更新関数の
// `RETURN` の命令にならない。回収からの再開の印は従来どおり働き、予算を二度数えない（設計書 02-08「Profiler
// sampling」「Mutable cells」）。
#[test]
fn a_sample_in_the_update_retry_is_placed_at_the_update_instruction() {
    use benitoite_vm::vm::profile::{ProfilerConfig, RawFrame, TimeSampling};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64};
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 3).unwrap();
    let callback = b.proto("increment", 1, 2).unwrap();
    b.code(main).unwrap().op(Opcode::Update, 0, 1, 2);
    b.code(main).unwrap().ret(0);
    b.loadk(callback, 1, ConstDesc::Int(1)).unwrap();
    b.code(callback).unwrap().op(Opcode::AddI, 0, 0, 1);
    b.code(callback).unwrap().ret(0);
    let program = b.finish(main).unwrap();
    let config = VmConfig {
        call_budget: 7,
        profiler: Some(ProfilerConfig::default()),
        ..VmConfig::default()
    };
    let mut vm = Vm::new(
        &program,
        config,
        stress(),
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
    let request = Arc::new(AtomicBool::new(true));
    vm.state.profiler.as_mut().unwrap().time = Some(TimeSampling {
        request: Arc::clone(&request),
        ticks: Arc::new(AtomicU64::new(2)),
        interrupt: Some(Arc::new(AtomicBool::new(false))),
    });
    vm.start_main().unwrap();
    vm.state.frame_mut().unwrap().pc = 1;
    let update_at = InstrRef { proto: main, pc: 0 };
    let return_at = InstrRef {
        proto: callback,
        pc: 2,
    };
    vm.heap.epoch(|ctx| {
        let cell = ctx.alloc_cell(Value::Int(1));
        ctx.cell_set(cell, Value::Int(20)).unwrap();
        let func = ctx.alloc_fields(FieldsKind::Func, callback.0, &[]).unwrap();
        vm.state.segment_mut().unwrap().others.push(OtherFrame {
            depth: 1,
            kind: OtherKind::CellUpdate(CellUpdate {
                at: update_at,
                cell: ctx.new_slot(cell),
                version: 0,
                func: ctx.new_slot(func),
            }),
        });
        vm.state.meter.grow(1, 0);
        vm.state.returning = Some(ReturnWork {
            value: ctx.new_slot(Value::Int(2)),
            dest: ReturnDest::Reg { segment: 0, reg: 0 },
            stage: ReturnStage::Wrapping,
            at: return_at,
        });
        // 一度目は印を読まずに回収を求めて戻る。
        assert!(matches!(
            handlers::continue_return(&program, &mut vm.state, ctx, None).unwrap(),
            Control::Collect
        ));
        clear_dead_registers(&program, &mut vm.state, ctx).unwrap();
    });
    let budget = vm.state.budget;
    assert_eq!(vm.state.precall_done, Some(return_at));
    vm.heap.collect(&vm.state);
    vm.heap.epoch(|ctx| {
        // 二度目は印を見て標本を取り、同じ呼び直しを続ける。
        assert!(matches!(
            handlers::continue_return(&program, &mut vm.state, ctx, Some(&request)).unwrap(),
            Control::Reload
        ));
    });
    assert_eq!(vm.state.budget, budget);
    assert!(vm.state.precall_done.is_none());
    assert!(vm.state.stopping.is_none());
    assert!(!request.load(std::sync::atomic::Ordering::Relaxed));
    let samples = vm.state.profiler.as_ref().unwrap().raw_samples();
    assert_eq!(
        samples,
        [(
            vec![RawFrame::Call {
                proto: main,
                at: Some(update_at),
            }],
            2
        )]
    );
}
