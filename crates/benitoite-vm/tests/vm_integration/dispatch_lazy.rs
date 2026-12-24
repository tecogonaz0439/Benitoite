//! Lazy の状態遷移、枠の根、深い連鎖の検査（設計書 02-08「Explicit laziness」）。

use super::prelude::*;
use benitoite_core::bytecode::asm::ProgramBuilder;
use benitoite_vm::runtime::heap::{HeapConfig, RootIdx};
use benitoite_vm::runtime::io::services::RunInput;
use benitoite_vm::vm::dispatch::test_support::TestIo;
use benitoite_vm::vm::unwind::{self, ReturnDest, ReturnStage, ReturnWork};
use benitoite_vm::vm::{FRAME_COST, REG_COST, Vm};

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

fn vm(program: &CompiledProgram, config: VmConfig) -> Vm<'_> {
    let mut vm = Vm::new(
        program,
        config,
        HeapConfig {
            stress: true,
            ..HeapConfig::default()
        },
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
    vm.start_main().unwrap();
    vm
}

fn lazy_at<'e>(ctx: &NoGcCtx<'e>, vm: &RunState, root: RootIdx) -> Value<'e> {
    vm.roots.get(ctx, root).unwrap()
}

// 関門: LAZY の捕捉と update の枠は VM の根の契約であり、結果だけでは保持の
// 漏れを捕まえられない。生存解析と VM の実物を使い、本番の差し込み口は加えない。
#[test]
fn lazy_captures_and_update_frame_survive_collection_and_cache_the_result() {
    super::miri_helpers::check_lazy_capture_and_result();
}

// 関門: 停止時の Before への復元は VM の停止の契約。正常な結果のテストでは
// update の枠の Stop 分岐を通らない。
#[test]
fn stopping_a_lazy_body_restores_before_and_preserves_its_captures() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 1).unwrap();
    let body = b.proto("divide by zero", 0, 2).unwrap();
    b.code(main).unwrap().op(Opcode::Force, 0, 0, 0);
    b.code(main).unwrap().ret(0);
    b.loadk_int(body, 0, 1).unwrap();
    b.loadk_int(body, 1, 0).unwrap();
    b.code(body).unwrap().op(Opcode::DivI, 0, 0, 1);
    b.code(body).unwrap().ret(0);
    let program = b.finish(main).unwrap();
    let mut vm = vm(&program, VmConfig::default());
    let observed = vm.heap.epoch(|ctx| {
        let capture = ctx.alloc_str("kept after stop", "lazy test").unwrap();
        let func = ctx
            .alloc_fields(FieldsKind::Func, body.0, &[capture])
            .unwrap();
        let lazy = {
            let held = LazyState::Before {
                body: ctx.new_slot(func),
            };
            ctx.alloc_host(held)
        };
        ctx.store(&mut vm.state.segment_mut().unwrap().regs[0], lazy);
        notify_collect(&mut vm.state, ctx);
        ctx.new_slot(lazy)
    });
    // 停止の手順は VM の根の保存領域も空にする。停止後を観察する対象だけは
    // テストの根として残し、実際の停止と回収を最後まで通す。
    struct Observed<'a>(&'a RunState, &'a Slot);
    impl benitoite_vm::runtime::heap::Trace for Observed<'_> {
        fn trace(&self, t: &mut benitoite_vm::runtime::heap::Tracer<'_>) {
            benitoite_vm::runtime::heap::Trace::trace(self.0, t);
            t.slot(self.1);
        }
    }
    let mut services = io();
    while vm.heap.epoch(|ctx| {
        run_epoch(
            &program,
            VmConfig::default(),
            &mut vm.state,
            ctx,
            services.runtime(ExecMode::Direct),
        )
    }) == LoopExit::Collect
    {
        vm.heap.collect(&Observed(&vm.state, &observed));
        assert!(vm.heap.take_fault().is_none());
        if vm.state.precall_done.is_some() {
            benitoite_vm::vm::dispatch::tasks::slow_path_end(
                &mut vm.state,
                VmConfig::default().call_budget,
            )
            .unwrap();
        }
    }
    let Some(VmStep::Stopped(end)) = vm.state.step.as_ref() else {
        panic!()
    };
    let StopReason::Error(info) = &end.reason else {
        panic!()
    };
    assert_eq!(info.stop, Stop::Runtime(RuntimeError::DivisionByZero));
    assert_eq!(info.at, Some(InstrRef { proto: body, pc: 2 }));
    assert!(vm.state.stack.segments.is_empty());
    assert_eq!(vm.state.meter.frames(), 0);
    vm.heap.collect(&Observed(&vm.state, &observed));
    vm.heap.epoch(|ctx| {
        let LazyState::Before { body } = ctx.host::<LazyState>(ctx.load(&observed)).unwrap() else {
            panic!()
        };
        assert_eq!(
            ctx.str(ctx.field(ctx.load(body), 0).unwrap()),
            Some("kept after stop")
        );
    });
    assert!(vm.heap.take_fault().is_none());
    vm.heap.epoch(|ctx| ctx.discard(observed));
    vm.heap.collect(&vm.state);
    assert!(vm.heap.object_ids().is_empty());
}

// 関門: 原因ごとの復元は公開の unwind_update の契約。DropRel は純粋な lazy の
// プログラムからは到達できないため、直接呼ぶ。
#[test]
fn update_unwind_obeys_every_cause_and_rejects_non_evaluating_states() {
    for cause in [
        UnwindCause::Return,
        UnwindCause::Cancel,
        UnwindCause::DropRel,
        UnwindCause::Stop,
    ] {
        let mut heap = benitoite_vm::runtime::heap::Heap::new(HeapConfig {
            stress: true,
            ..HeapConfig::default()
        });
        let mut rt = RunState::new(
            VmConfig::default(),
            0,
            benitoite_std::builtins::funcs::PARTS,
            None,
        );
        let root = heap.epoch(|ctx| {
            let body = ctx.alloc_str("body to restore", "lazy test").unwrap();
            let returned = ctx.alloc_str("cached result", "lazy test").unwrap();
            rt.returning = Some(ReturnWork {
                value: ctx.new_slot(returned),
                dest: ReturnDest::Pending,
                stage: ReturnStage::Wrapping,
                at: InstrRef {
                    proto: ProtoIdx(0),
                    pc: 0,
                },
            });
            let waiters = if cause == UnwindCause::Stop {
                vec![TaskId {
                    index: 7,
                    generation: 3,
                }]
            } else {
                vec![]
            };
            let lazy = {
                let held = LazyState::Evaluating {
                    body: ctx.new_slot(body),
                    by: rt.current_task,
                    waiters,
                };
                ctx.alloc_host(held)
            };
            let slot = ctx.new_slot(lazy);
            assert!(matches!(
                unwind::unwind_update(
                    ctx,
                    &mut rt,
                    TaskId {
                        index: 0,
                        generation: 0
                    },
                    &slot,
                    cause
                ),
                Ok(UnwindStep::Popped)
            ));
            ctx.discard(slot);
            rt.roots.push(ctx, lazy)
        });
        heap.collect(&rt);
        heap.epoch(|ctx| {
            let lazy = lazy_at(ctx, &rt, root);
            match (cause, ctx.host::<LazyState>(lazy).unwrap()) {
                (UnwindCause::Return, LazyState::Done { value }) => {
                    assert_eq!(ctx.str(ctx.load(value)), Some("cached result"))
                }
                (
                    UnwindCause::Cancel | UnwindCause::DropRel | UnwindCause::Stop,
                    LazyState::Before { body },
                ) => assert_eq!(ctx.str(ctx.load(body)), Some("body to restore")),
                _ => panic!(),
            }
            let slot = ctx.new_slot(lazy);
            assert!(matches!(
                unwind::unwind_update(
                    ctx,
                    &mut rt,
                    TaskId {
                        index: 0,
                        generation: 0
                    },
                    &slot,
                    cause
                ),
                Err(Stop::Internal(_))
            ));
            ctx.discard(slot);
        });
        assert!(rt.scheduler.ready.is_empty());
        assert!(heap.take_fault().is_none());
    }
}

// 関門: 10 万段の値を実行しても Rust のスタックが深くならず、言語の上限で
// 止まる契約。小さな入れ子やヒープだけの深い値のテストでは捕まえられない。
#[test]
#[ignore = "long: 大きさで確かめるテスト。全体の検査（scripts/check.sh --full）で走らせる"]
fn a_hundred_thousand_lazies_stop_at_the_vm_stack_limit() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 1).unwrap();
    let body = b.proto("force previous", 0, 1).unwrap();
    b.code(main).unwrap().op(Opcode::Force, 0, 0, 0);
    b.code(main).unwrap().ret(0);
    b.code(body).unwrap().proto.captures = vec![CaptureSource::Reg(0)];
    b.code(body).unwrap().op(Opcode::GetCap, 0, 0, 0);
    b.code(body).unwrap().op(Opcode::Force, 0, 0, 0);
    b.code(body).unwrap().ret(0);
    let program = b.finish(main).unwrap();
    let config = VmConfig {
        max_call_stack_bytes: (FRAME_COST * 2 + REG_COST) * 8,
        ..VmConfig::default()
    };
    let mut vm = vm(&program, config);
    vm.heap.epoch(|ctx| {
        let mut lazy = {
            let held = LazyState::Done {
                value: ctx.new_slot(Value::Unit),
            };
            ctx.alloc_host(held)
        };
        for _ in 0..100_000 {
            let func = ctx.alloc_fields(FieldsKind::Func, body.0, &[lazy]).unwrap();
            lazy = {
                let held = LazyState::Before {
                    body: ctx.new_slot(func),
                };
                ctx.alloc_host(held)
            };
        }
        ctx.store(&mut vm.state.segment_mut().unwrap().regs[0], lazy);
        notify_collect(&mut vm.state, ctx);
    });
    let VmStep::Stopped(end) = vm.run(io().runtime(ExecMode::Direct)) else {
        panic!()
    };
    let StopReason::Error(info) = end.reason else {
        panic!()
    };
    assert_eq!(
        info.stop,
        Stop::Resource(ResourceError::CallStackTooDeep { frames: 15 })
    );
    assert_eq!(vm.state.meter.frames(), 0);
    assert!(vm.state.stack.segments.is_empty());
    vm.heap.collect(&vm.state);
    assert!(vm.heap.object_ids().is_empty());
    assert!(vm.heap.take_fault().is_none());
}

// 関門: FORCE の誤った値と自己評価は VM の不具合として止める契約。
// 正常なコード生成では作れず、型検査や正常な結果のテストではこの境界に届かない。
#[test]
fn force_rejects_invalid_values_and_checks_limits_before_starting_evaluation() {
    for case in [
        "not lazy",
        "self evaluation",
        "body arguments",
        "stack limit",
    ] {
        let mut b = ProgramBuilder::new();
        let main = b.proto("main", 0, 1).unwrap();
        let body = b
            .proto("body", u16::from(case == "body arguments"), 1)
            .unwrap();
        b.code(main).unwrap().op(Opcode::Force, 0, 0, 0);
        b.code(main).unwrap().ret(0);
        b.loadk(body, 0, ConstDesc::Unit).unwrap();
        b.code(body).unwrap().ret(0);
        let program = b.finish(main).unwrap();
        let config = VmConfig {
            max_call_stack_bytes: if case == "stack limit" {
                FRAME_COST * 3 + REG_COST * 2 - 1
            } else {
                benitoite_core::base::limits::DEFAULT_MAX_CALL_STACK
            },
            ..VmConfig::default()
        };
        let mut vm = vm(&program, config);
        vm.heap.epoch(|ctx| {
            let func = ctx.alloc_fields(FieldsKind::Func, body.0, &[]).unwrap();
            let value = match case {
                "not lazy" => Value::Unit,
                "self evaluation" => {
                    let held = LazyState::Evaluating {
                        body: ctx.new_slot(func),
                        by: vm.state.current_task,
                        waiters: vec![],
                    };
                    ctx.alloc_host(held)
                }
                _ => {
                    let held = LazyState::Before {
                        body: ctx.new_slot(func),
                    };
                    ctx.alloc_host(held)
                }
            };
            ctx.store(&mut vm.state.segment_mut().unwrap().regs[0], value);
        });
        let VmStep::Stopped(end) = vm.run(io().runtime(ExecMode::Direct)) else {
            panic!()
        };
        let StopReason::Error(info) = end.reason else {
            panic!()
        };
        if case == "stack limit" {
            assert_eq!(
                info.stop,
                Stop::Resource(ResourceError::CallStackTooDeep { frames: 1 })
            );
        } else {
            assert!(matches!(info.stop, Stop::Internal(_)), "{case}: {info:?}");
        }
        assert_eq!(info.at, Some(InstrRef { proto: main, pc: 0 }));
        assert_eq!(vm.state.meter.frames(), 0);
        assert!(vm.state.precall_done.is_none());
        assert!(vm.heap.take_fault().is_none());
    }
}
