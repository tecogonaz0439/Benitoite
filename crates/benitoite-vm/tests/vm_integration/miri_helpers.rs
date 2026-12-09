//! `miri` と `vm_integration` で共有する小さな VM 検査の補助。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use benitoite_core::builtin_catalog::Capability;
use benitoite_core::builtin_catalog::table::tags;
use benitoite_core::bytecode::asm::ProgramBuilder;
use benitoite_core::bytecode::instr::Opcode;
use benitoite_core::bytecode::program::{
    CaptureSource, ClauseDesc, CompiledProgram, ConstDesc, HandlerDesc, HandlerIdx, MainKind,
    OpIdx, OpInfo, ProtoIdx,
};
use benitoite_vm::runtime::Stream;
use benitoite_vm::runtime::heap::{FieldsKind, HeapConfig, NoGcCtx, RootIdx, Value};
use benitoite_vm::runtime::io::services::RunInput;
use benitoite_vm::vm::dispatch::test_support::{TestIo, reachable_object_ids};
use benitoite_vm::vm::dispatch::{LoopExit, notify_collect, run_epoch};
use benitoite_vm::vm::frame::{CellUpdate, OtherKind};
use benitoite_vm::vm::handler::LazyState;
use benitoite_vm::vm::state::RunState;
use benitoite_vm::vm::{ExecMode, InstrRef, MainOutcome, RequestId, Vm, VmConfig, VmStep};

pub(crate) fn io() -> TestIo {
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

pub(crate) fn stress() -> HeapConfig {
    HeapConfig {
        stress: true,
        ..HeapConfig::default()
    }
}

fn vm(program: &CompiledProgram, config: VmConfig) -> Vm<'_> {
    let mut vm = Vm::new(
        program,
        config,
        stress(),
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
    vm.start_main().unwrap();
    vm
}

fn lazy_at<'e>(ctx: &NoGcCtx<'e>, vm: &RunState, root: RootIdx) -> Value<'e> {
    vm.roots.get(ctx, root).unwrap()
}

fn cell_frame(state: &RunState) -> &CellUpdate {
    let Some(OtherKind::CellUpdate(frame)) =
        state.segment().unwrap().others.last().map(|o| &o.kind)
    else {
        panic!("cell update frame missing")
    };
    frame
}

pub(crate) fn operation(b: &mut ProgramBuilder, name: &str, arity: u16) -> OpIdx {
    let op = OpIdx(b.program.ops.len().try_into().unwrap());
    b.program.ops.push(OpInfo {
        name: name.into(),
        effect: "Test".into(),
        arity,
        builtin: None,
    });
    op
}

pub(crate) fn handler(b: &mut ProgramBuilder, owner: ProtoIdx, clauses: &[(OpIdx, bool)]) -> u16 {
    let idx = HandlerIdx(b.program.handlers.len().try_into().unwrap());
    b.program.handlers.push(HandlerDesc {
        clauses: clauses
            .iter()
            .map(|&(op, tail_resumptive)| ClauseDesc {
                op,
                tail_resumptive,
            })
            .collect(),
    });
    let p = &mut b.code(owner).unwrap().proto;
    let local = p.handlers.len().try_into().unwrap();
    p.handlers.push(idx);
    local
}

pub(crate) fn closure(b: &mut ProgramBuilder, p: ProtoIdx, reg: u16, called: ProtoIdx) {
    b.code(p).unwrap().abx(Opcode::Closure, reg, called.0);
}

pub(crate) fn finish(b: &mut ProgramBuilder, main: ProtoIdx, reg: u16, conversion: Option<&str>) {
    b.program.main_kind = MainKind::Result;
    if let Some(name) = conversion {
        let f = b.named_builtin(name, 1, Capability::Pure, None).unwrap();
        b.code(main)
            .unwrap()
            .op(Opcode::Prim, reg, f.0.try_into().unwrap(), reg);
    }
    let ctor = b.ctor("Result", "Error", tags::RESULT_ERROR, 1).unwrap();
    b.code(main)
        .unwrap()
        .op(Opcode::Con, 15, ctor.0.try_into().unwrap(), reg);
    b.code(main).unwrap().ret(15);
}

pub(crate) fn request(vm: &mut Vm<'_>, services: &mut TestIo) -> RequestId {
    let VmStep::Requests(ids) = vm.run(services.runtime(ExecMode::Request)) else {
        panic!("expected IO request")
    };
    assert_eq!(ids.len(), 1);
    ids[0]
}

fn run(vm: &mut Vm<'_>, io: &mut TestIo, mode: ExecMode) -> VmStep {
    loop {
        match vm.run(io.runtime(mode)) {
            VmStep::Requests(ids) => {
                assert!(!ids.is_empty());
                for id in ids {
                    vm.serve_request(&mut io.rt, id);
                }
            }
            step @ (VmStep::Finished(_) | VmStep::Stopped(_)) => {
                assert!(vm.heap.take_fault().is_none());
                return step;
            }
        }
    }
}

pub(crate) fn value(program: &CompiledProgram, config: VmConfig, answer: &str) {
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let mut vm = Vm::new(
            program,
            config,
            stress(),
            benitoite_std::builtins::funcs::PARTS,
            None,
        );
        vm.start_main().unwrap();
        assert_eq!(
            run(&mut vm, &mut io(), mode),
            VmStep::Finished(MainOutcome::Error(answer.into()))
        );
        assert_eq!(vm.state.meter.bytes(), 0);
    }
}

/// 代表の形を小さく再利用し、通常の大きなリストの検査も残す（設計書 07-03「Verifying the heap and runtime (first release)」）。
pub(crate) fn check_dead_list_at_safepoints(count: u16) {
    for stress in [false, true] {
        let mut b = ProgramBuilder::new();
        let main = b.proto("main", 0, 16).unwrap();
        let leaf = b.proto("leaf", 0, 2).unwrap();
        let write = b
            .named_builtin("Benitoite.IO.Console.writeLine", 1, Capability::Io, None)
            .unwrap();
        let length = b
            .named_builtin("List.length", 1, Capability::Pure, None)
            .unwrap();
        let range = b
            .named_builtin("List.range", 2, Capability::Pure, None)
            .unwrap();
        // リストの要素数だけを大きくする。レジスタ数まで増やすと、ここで調べない
        // 生存解析の費用が増える。
        b.loadk_int(main, 0, 0).unwrap();
        b.loadk_int(main, 1, i64::from(count)).unwrap();
        b.code(main)
            .unwrap()
            .op(Opcode::Prim, 2, u16::try_from(range.0).unwrap(), 0);
        b.loadk(main, 3, ConstDesc::Str("before".into())).unwrap();
        b.code(main)
            .unwrap()
            .op(Opcode::Io, 4, u16::try_from(write.0).unwrap(), 3);
        b.code(main)
            .unwrap()
            .op(Opcode::Prim, 5, u16::try_from(length.0).unwrap(), 2);
        b.loadk(main, 3, ConstDesc::Func(leaf)).unwrap();
        b.code(main).unwrap().op(Opcode::Call, 4, 3, 0);
        finish(&mut b, main, 5, Some("Integer.toString"));
        b.loadk(leaf, 0, ConstDesc::Str("after".into())).unwrap();
        b.code(leaf)
            .unwrap()
            .op(Opcode::Io, 1, u16::try_from(write.0).unwrap(), 0);
        b.code(leaf).unwrap().ret(1);
        let p = b.finish(main).unwrap();
        let mut vm = Vm::new(
            &p,
            VmConfig::default(),
            HeapConfig {
                stress,
                trigger_min_bytes: 1,
                // 観察では確保しない。再開後の小さな確保（関数の定数と "after"）でも
                // 次の安全点で回収するよう、生存量に比例する閾値を 0 にする（設計書 02-09「Memory management」）。
                trigger_factor_percent: 0,
                ..HeapConfig::default()
            },
            benitoite_std::builtins::funcs::PARTS,
            None,
        );
        vm.start_main().unwrap();
        let mut services = io();
        let id = request(&mut vm, &mut services);
        let objects = vm.heap.epoch(|ctx| {
            let regs =
                &benitoite_vm::vm::dispatch::test_support::stack(&vm.state, ctx).segments[0].regs;
            reachable_object_ids(ctx, ctx.load(&regs[2]))
        });
        // 頭と全葉を含める下限で、元のリスト全体を辿ったことを確かめる
        // （設計書 03-06「Internal representation of List」）。
        assert!(objects.len() > usize::from(count).div_ceil(32));
        let collections = vm.heap_stats().collections;
        vm.serve_request(&mut services.rt, id);
        // 再開後に run が安全点で回収し、次の IO 要求を返した時点で確かめる。枠をすべて
        // 降ろした後の直接の collect だけでは、安全点の整理漏れを捕まえない。
        let after = request(&mut vm, &mut services);
        assert!(vm.heap_stats().collections > collections);
        let remaining = vm.heap.object_ids();
        for object in &objects {
            assert!(!remaining.contains(object));
        }
        assert_eq!(vm.heap.verify(&vm.state), Ok(()));
        vm.serve_request(&mut services.rt, after);
        assert_eq!(
            vm.run(services.runtime(ExecMode::Request)),
            VmStep::Finished(MainOutcome::Error(count.to_string()))
        );
        assert_eq!(
            services.take_output(),
            vec![
                (Stream::Stdout, b"before\n".to_vec()),
                (Stream::Stdout, b"after\n".to_vec())
            ]
        );
        if stress || cfg!(feature = "gc-stress") {
            assert!(vm.heap_stats().collections >= 2);
        }
        assert_eq!(vm.heap.verify(&vm.state), Ok(()));
        assert!(vm.heap.take_fault().is_none());
    }
}

pub(crate) fn check_call_results_at_handle_and_resume() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    let body = b.proto("body", 0, 2).unwrap();
    let clause = b.proto("clause", 2, 5).unwrap();
    let leaf = b.proto("leaf", 0, 1).unwrap();
    b.code(leaf).unwrap().proto.captures = vec![CaptureSource::Reg(0)];
    b.code(leaf).unwrap().op(Opcode::GetCap, 0, 0, 0);
    b.code(leaf).unwrap().ret(0);
    let op = operation(&mut b, "Test.ask", 1);
    b.code(body).unwrap().proto.captures = vec![CaptureSource::Reg(0)];
    b.code(body).unwrap().op(Opcode::GetCap, 0, 0, 0);
    b.code(body).unwrap().op(Opcode::Perform, 1, 0, 0);
    b.code(body).unwrap().op(Opcode::Concat, 1, 0, 1);
    b.code(body).unwrap().ret(1);
    closure(&mut b, clause, 3, leaf);
    b.code(clause).unwrap().op(Opcode::Call, 0, 3, 0);
    b.code(clause).unwrap().op(Opcode::Resume, 2, 1, 0);
    b.code(clause).unwrap().op(Opcode::Concat, 4, 0, 2);
    b.code(clause).unwrap().ret(4);
    b.loadk(main, 0, ConstDesc::Str("hello".into())).unwrap();
    b.loadk(main, 2, ConstDesc::Str("!".into())).unwrap();
    b.code(main).unwrap().op(Opcode::Concat, 0, 0, 2);
    closure(&mut b, main, 1, leaf);
    b.code(main).unwrap().op(Opcode::Call, 0, 1, 0);
    closure(&mut b, main, 3, body);
    closure(&mut b, main, 4, clause);
    let h = handler(&mut b, main, &[(op, false)]);
    b.code(main).unwrap().op(Opcode::Handle, 2, 3, h);
    b.code(main).unwrap().op(Opcode::Concat, 2, 0, 2);
    finish(&mut b, main, 2, None);
    value(
        &b.finish(main).unwrap(),
        VmConfig::default(),
        "hello!hello!hello!hello!",
    );
}

/// 回収と結果の書き込みを同じ小さなケースで Miri からも通す（設計書 07-03「Verifying the heap and runtime (first release)」）。
pub(crate) fn check_lazy_capture_and_result() {
    let mut b = ProgramBuilder::new();
    b.program.main_kind = MainKind::Result;
    let main = b.proto("main", 0, 4).unwrap();
    let body = b.proto("lazy body", 0, 1).unwrap();
    let checkpoint = b.proto("checkpoint", 0, 1).unwrap();
    let error = b.ctor("Result", "Error", tags::RESULT_ERROR, 1).unwrap();
    b.loadk(checkpoint, 0, ConstDesc::Unit).unwrap();
    b.code(checkpoint).unwrap().ret(0);
    b.code(main).unwrap().abx(Opcode::Lazy, 0, body.0);
    b.loadk(main, 2, ConstDesc::Func(checkpoint)).unwrap();
    b.code(main).unwrap().op(Opcode::Call, 2, 2, 0);
    b.code(main).unwrap().op(Opcode::Force, 1, 0, 0);
    b.code(main)
        .unwrap()
        .op(Opcode::Con, 2, u16::try_from(error.0).unwrap(), 1);
    b.code(main).unwrap().ret(2);
    b.code(body).unwrap().proto.captures = vec![CaptureSource::Reg(3)];
    b.loadk(body, 0, ConstDesc::Func(checkpoint)).unwrap();
    b.code(body).unwrap().op(Opcode::Call, 0, 0, 0);
    b.code(body).unwrap().op(Opcode::GetCap, 0, 0, 0);
    b.code(body).unwrap().ret(0);
    let program = b.finish(main).unwrap();
    let config = VmConfig::default();
    let mut vm = vm(&program, config);
    vm.heap.epoch(|ctx| {
        let captured = ctx
            .alloc_str("only in the lazy capture", "lazy test")
            .unwrap();
        let stale = ctx
            .alloc_str("stale result must be cleared", "lazy test")
            .unwrap();
        ctx.store(&mut vm.state.segment_mut().unwrap().regs[3], captured);
        ctx.store(&mut vm.state.segment_mut().unwrap().regs[1], stale);
        notify_collect(&mut vm.state, ctx);
    });
    let mut before_collected = false;
    let mut update_collected = false;
    let mut retained = None;
    let mut services = io();
    loop {
        let exit = vm.heap.epoch(|ctx| {
            run_epoch(
                &program,
                config,
                &mut vm.state,
                ctx,
                services.runtime(ExecMode::Direct),
            )
        });
        if exit == LoopExit::Return {
            break;
        }
        vm.heap.epoch(|ctx| {
            if vm.state.tasks.live_count() == 0 {
                return;
            }
            let segment = benitoite_vm::vm::dispatch::test_support::stack(&vm.state, ctx)
                .segments
                .last()
                .unwrap();
            if vm.state.precall_done == Some(InstrRef { proto: main, pc: 2 }) {
                let lazy = ctx.load(&segment.regs[0]);
                let LazyState::Before { body } = ctx.host::<LazyState>(lazy).unwrap() else {
                    panic!()
                };
                assert_eq!(
                    ctx.str(ctx.field(ctx.load(body), 0).unwrap()),
                    Some("only in the lazy capture")
                );
                assert!(matches!(ctx.load(&segment.regs[3]), Value::Unit));
                before_collected = true;
            }
            if !update_collected && vm.state.precall_done == Some(InstrRef { proto: body, pc: 1 }) {
                let OtherKind::Update { lazy, at } = &segment.others.last().unwrap().kind else {
                    panic!()
                };
                assert_eq!(*at, InstrRef { proto: main, pc: 3 });
                assert_eq!(segment.calls[0].pc, 4);
                assert_eq!(program.proto(main).unwrap().live.call_write(3), Some(1));
                // FORCE の被演算子は最後の使用。結果の古い値も取り除かれている。
                assert!(matches!(ctx.load(&segment.regs[0]), Value::Unit));
                assert!(matches!(ctx.load(&segment.regs[1]), Value::Unit));
                assert!(vm.state.roots.is_empty());
                assert!(matches!(
                    ctx.host::<LazyState>(ctx.load(lazy)),
                    Some(LazyState::Evaluating { .. })
                ));
                update_collected = true;
            }
        });
        vm.heap.collect(&vm.state);
        assert!(vm.heap.take_fault().is_none());
        if update_collected && retained.is_none() {
            // update だけを根にした回収が終わった後、状態と二度目の force を調べる根を置く。
            vm.heap.epoch(|ctx| {
                let OtherKind::Update { lazy, .. } =
                    &benitoite_vm::vm::dispatch::test_support::stack(&vm.state, ctx)
                        .segments
                        .last()
                        .unwrap()
                        .others
                        .last()
                        .unwrap()
                        .kind
                else {
                    panic!()
                };
                let lazy = ctx.load(lazy);
                let LazyState::Evaluating { body, .. } = ctx.host::<LazyState>(lazy).unwrap()
                else {
                    panic!()
                };
                assert_eq!(
                    ctx.str(ctx.field(ctx.load(body), 0).unwrap()),
                    Some("only in the lazy capture")
                );
                retained = Some(vm.state.roots.push(ctx, lazy));
            });
        }
        if vm.state.precall_done.is_some() {
            benitoite_vm::vm::dispatch::tasks::slow_path_end(&mut vm.state, config.call_budget)
                .unwrap();
        }
    }
    assert!(before_collected && update_collected);
    assert_eq!(
        vm.state.step,
        Some(VmStep::Finished(MainOutcome::Error(
            "only in the lazy capture".into()
        )))
    );
    let retained = retained.unwrap();
    vm.heap.epoch(|ctx| {
        let LazyState::Done { value } = ctx
            .host::<LazyState>(lazy_at(ctx, &vm.state, retained))
            .unwrap()
        else {
            panic!()
        };
        assert_eq!(ctx.str(ctx.load(value)), Some("only in the lazy capture"));
    });
    // 同じヒープと対象で FORCE を実行し直す。Done の経路は呼び出しの印も消す。
    let roots = std::mem::take(&mut vm.state.roots);
    vm.state = RunState::new(
        config,
        program.consts.len(),
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
    vm.state.roots = roots;
    vm.start_main().unwrap();
    vm.heap.epoch(|ctx| {
        let lazy = lazy_at(ctx, &vm.state, retained);
        ctx.store(&mut vm.state.segment_mut().unwrap().regs[0], lazy);
        vm.state.frame_mut().unwrap().pc = 3;
        vm.state.precall_done = Some(InstrRef { proto: main, pc: 3 });
    });
    assert_eq!(
        vm.run(services.runtime(ExecMode::Direct)),
        VmStep::Finished(MainOutcome::Error("only in the lazy capture".into()))
    );
    assert!(vm.state.precall_done.is_none());
    assert_eq!(vm.state.meter.frames(), 0);
    vm.heap.epoch(|ctx| {
        let LazyState::Done { value } = ctx
            .host::<LazyState>(lazy_at(ctx, &vm.state, retained))
            .unwrap()
        else {
            panic!()
        };
        assert_eq!(ctx.str(ctx.load(value)), Some("only in the lazy capture"));
        vm.state.roots.truncate(ctx, 0);
    });
    vm.heap.collect(&vm.state);
    assert!(vm.heap.object_ids().is_empty());
}

/// 更新枠だけを根にした書き込みを Miri からも通す（設計書 07-03「Verifying the heap and runtime (first release)」）。
pub(crate) fn check_cell_update_roots() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 3).unwrap();
    let outer = b.proto("update function", 1, 4).unwrap();
    let inner = b.proto("allocate", 1, 4).unwrap();
    let identity = b.proto("identity", 1, 1).unwrap();
    b.code(main).unwrap().op(Opcode::Update, 0, 1, 2);
    b.code(main).unwrap().ret(0);
    b.code(outer)
        .unwrap()
        .proto
        .captures
        .push(CaptureSource::Reg(0));
    b.code(outer).unwrap().abx(Opcode::Closure, 2, inner.0);
    b.code(outer).unwrap().op(Opcode::Move, 3, 0, 0);
    b.code(outer).unwrap().op(Opcode::TailCall, 0, 2, 1);
    b.code(inner).unwrap().op(Opcode::List, 1, 0, 1);
    b.code(inner).unwrap().abx(Opcode::Closure, 2, identity.0);
    b.code(inner).unwrap().op(Opcode::Move, 3, 1, 0);
    b.code(inner).unwrap().op(Opcode::Call, 1, 2, 1);
    b.code(inner).unwrap().ret(1);
    b.code(identity).unwrap().ret(0);
    let program = b.finish(main).unwrap();
    let config = VmConfig::default();
    let mut vm = Vm::new(
        &program,
        config,
        stress(),
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
    vm.start_main().unwrap();
    vm.heap.epoch(|ctx| {
        let marker = ctx.alloc_str("function capture", "test").unwrap();
        let func = ctx
            .alloc_fields(FieldsKind::Func, outer.0, &[marker])
            .unwrap();
        let cell = ctx.alloc_cell(Value::Int(17));
        let window = &mut vm.state.segment_mut().unwrap().regs;
        ctx.store(&mut window[1], cell);
        ctx.store(&mut window[2], func);
    });
    let mut io = io();
    loop {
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
        if vm.state.frame().unwrap().proto == inner {
            break;
        }
        vm.heap.collect(&vm.state);
    }
    assert_eq!(vm.state.segment().unwrap().calls[0].pc, 1);
    vm.heap.epoch(|ctx| {
        let segment = vm.state.segment().unwrap();
        assert!(matches!(ctx.load(&segment.regs[1]), Value::Unit));
        assert!(matches!(ctx.load(&segment.regs[2]), Value::Unit));
    });
    vm.heap.collect(&vm.state);
    vm.heap.epoch(|ctx| {
        let frame = cell_frame(&vm.state);
        assert_eq!(
            ctx.cell_get(ctx.load(&frame.cell)).unwrap().as_int(),
            Some(17)
        );
        assert_eq!(
            ctx.str(ctx.field(ctx.load(&frame.func), 0).unwrap()),
            Some("function capture")
        );
        // 更新枠だけから辿れる状態での回収を確かめた後、完了時の値を観察する根を残す。
        let cell = ctx.load(&frame.cell);
        vm.state.constants.push(Some(ctx.new_slot(cell)));
    });
    assert_eq!(
        vm.run(io.runtime(ExecMode::Direct)),
        VmStep::Finished(MainOutcome::Ok)
    );
    vm.heap.epoch(|ctx| {
        let cell = ctx.load(vm.state.constants.last().unwrap().as_ref().unwrap());
        let value = ctx.cell_get(cell).unwrap();
        assert_eq!(benitoite_vm::runtime::list::len(ctx, value).unwrap(), 1);
        assert_eq!(
            benitoite_vm::runtime::list::get(ctx, value, 0)
                .unwrap()
                .unwrap()
                .as_int(),
            Some(17)
        );
        assert_eq!(ctx.cell_version(cell), Some(1));
    });
    assert_eq!(vm.state.meter.bytes(), 0);
    assert!(vm.heap.take_fault().is_none());
}
