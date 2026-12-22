//! 機能 `heap-safe` の内部の層で、古い参照を読んだ VM が決まった誤りで止まることを確かめる
//! （設計書 02-09「Memory management」）。
// 関門: ヒープが古い参照を見つけて `Value::Unit` を返しても、命令がその値で別の誤りを返したり、成功して
// 外への作用まで進んだりすると、利用者に届く停止の理由が古い参照にならない。本物の命令・組み込み・ヒープで、
// 根に入れない `Slot` を回収して古くし、レジスタへ移してから実行する。
use super::prelude::*;
use benitoite_core::bytecode::asm::ProgramBuilder;
use benitoite_vm::runtime::heap::HeapConfig;
use benitoite_vm::vm::dispatch::test_support::TestIo;

/// ヒープの内部の層が古い参照の不具合の説明の頭に置く文字列。
const STALE: &str = "stale heap reference";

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

fn output(b: &mut ProgramBuilder, p: ProtoIdx, reg: u16) {
    let write = b
        .named_builtin("Benitoite.IO.Console.writeLine", 1, Capability::Io, None)
        .unwrap();
    b.code(p)
        .unwrap()
        .op(Opcode::Io, 14, u16::try_from(write.0).unwrap(), reg);
}

fn finish_unit(b: &mut ProgramBuilder, p: ProtoIdx) {
    b.loadk(p, 13, ConstDesc::Unit).unwrap();
    b.code(p).unwrap().ret(13);
}

fn start(program: &CompiledProgram, stress: bool) -> Vm<'_> {
    let mut vm = Vm::new(
        program,
        VmConfig::default(),
        HeapConfig {
            stress,
            ..HeapConfig::default()
        },
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
    vm.start_main().unwrap();
    vm
}

/// 根に入れない `Slot` に対象を置き、VM の根で回収して解放してから、main のレジスタ `reg` へ移す。
/// 移す操作は対象を読まないので、レジスタは解放した対象の古い添字を持つ。
fn plant_stale(vm: &mut Vm<'_>, reg: usize, func: Option<ProtoIdx>) {
    let mut hidden = vm.heap.epoch(|ctx| {
        let value = match func {
            Some(proto) => ctx.alloc_fields(FieldsKind::Func, proto.0, &[]).unwrap(),
            None => ctx.alloc_str("collected while unrooted", "test").unwrap(),
        };
        ctx.new_slot(value)
    });
    vm.heap.collect(&vm.state);
    let fault = vm.heap.take_fault();
    assert!(fault.is_none(), "{fault:?}");
    vm.heap.epoch(|ctx| {
        ctx.move_slot(&mut vm.state.segment_mut().unwrap().regs[reg], &mut hidden);
        ctx.discard(hidden);
    });
}

fn run(vm: &mut Vm<'_>, services: &mut TestIo) -> VmStep {
    vm.run(services.runtime(ExecMode::Direct))
}

fn stop_info(step: VmStep) -> StopInfo {
    match step {
        VmStep::Stopped(StopEnd {
            reason: StopReason::Error(info),
            ..
        }) => info,
        other @ (VmStep::Requests(_) | VmStep::Finished(_) | VmStep::Stopped(_)) => {
            panic!("expected an error stop: {other:?}")
        }
    }
}

fn assert_stale(info: &StopInfo) {
    match &info.stop {
        Stop::Internal(detail) => assert!(detail.starts_with(STALE), "{detail}"),
        other @ (Stop::Runtime(_) | Stop::Resource(_)) => {
            panic!("expected a stale reference stop: {other:?}")
        }
    }
}

// CALL が読む関数のレジスタが古いと、読み出しは Unit になり、命令は「関数が要る」の誤りを返す。
// 停止の理由はその誤りではなく、古い参照でなければならない。
#[test]
fn stale_function_register_stops_with_the_stale_reference() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    let callee = b.proto("callee", 0, 1).unwrap();
    b.code(main).unwrap().op(Opcode::Call, 1, 0, 0);
    b.loadk(main, 2, ConstDesc::Str("after call".into()))
        .unwrap();
    output(&mut b, main, 2);
    finish_unit(&mut b, main);
    b.loadk(callee, 0, ConstDesc::Unit).unwrap();
    b.code(callee).unwrap().ret(0);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, false);
    plant_stale(&mut vm, 0, Some(callee));
    let mut services = io();
    let info = stop_info(run(&mut vm, &mut services));
    assert_stale(&info);
    assert_eq!(info.at, Some(InstrRef { proto: main, pc: 0 }), "{info:?}");
    assert!(services.take_output().is_empty());
    assert!(vm.heap.take_fault().is_none());
}

// MOVE は Unit を受けて成功する。成功した命令の後でも次の命令へ進まず、後の出力（外への作用）を行わない。
#[test]
fn stale_value_accepted_as_unit_stops_before_later_effects() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    b.code(main).unwrap().op(Opcode::Move, 1, 0, 0);
    b.loadk(main, 2, ConstDesc::Str("must not be written".into()))
        .unwrap();
    output(&mut b, main, 2);
    finish_unit(&mut b, main);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, false);
    plant_stale(&mut vm, 0, None);
    let mut services = io();
    let info = stop_info(run(&mut vm, &mut services));
    assert_stale(&info);
    assert!(services.take_output().is_empty());
    assert!(vm.heap.take_fault().is_none());
}

// 外の作用へ渡す引数が古いと、IO の操作を始めずに止まる（出力の組み込みは Unit を受けない型でも、作用の前に止める）。
#[test]
fn stale_io_argument_stops_before_the_operation_starts() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    output(&mut b, main, 0);
    finish_unit(&mut b, main);
    let program = b.finish(main).unwrap();
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let mut vm = start(&program, false);
        plant_stale(&mut vm, 0, None);
        let mut services = io();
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
        let info = stop_info(step);
        assert_stale(&info);
        assert!(services.take_output().is_empty(), "{mode:?}");
    }
}

/// 待っているタスクの保存した枠で、最上の枠のレジスタ `reg` を古くする（`plant_stale` と同じ手順）。
fn plant_stale_in_waiting_top_frame(vm: &mut Vm<'_>, reg: u32) {
    let mut hidden = vm.heap.epoch(|ctx| {
        let value = ctx.alloc_str("collected while unrooted", "test").unwrap();
        ctx.new_slot(value)
    });
    vm.heap.collect(&vm.state);
    let fault = vm.heap.take_fault();
    assert!(fault.is_none(), "{fault:?}");
    vm.heap.epoch(|ctx| {
        let task = vm.state.tasks.get(ctx, vm.state.current_task).unwrap();
        ctx.host_mut::<TaskObj, _>(task, |task, slots| {
            let segment = task.stack.segments.last_mut().unwrap();
            let base = segment.calls.last().unwrap().base;
            let at = usize::try_from(base + reg).unwrap();
            slots.move_slot(&mut segment.regs[at], &mut hidden);
        })
        .unwrap();
        ctx.discard(hidden);
    });
}

// 安全点ごとに回収する（gc-stress の構成と同じ）。古いレジスタを根に持つ回収は不具合を記録して何も解放せず、
// VM は古い参照の理由で止まる。呼び出しと戻りの経路のどちらでも、回収の繰り返しで止まらなくならない。
#[test]
fn stress_collections_with_a_stale_register_stop_on_call_and_return_paths() {
    // 呼び出し: 関数を呼ぶ安全点の回収が、main の古いレジスタに当たる。回収の前に死んだレジスタを
    // 空にするので、古いレジスタは呼び出しの後に読む（生きている）ものにする。
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    let leaf = b.proto("leaf", 0, 1).unwrap();
    b.loadk(main, 0, ConstDesc::Func(leaf)).unwrap();
    b.code(main).unwrap().op(Opcode::Call, 1, 0, 0);
    b.code(main).unwrap().op(Opcode::Move, 5, 2, 0);
    b.loadk(main, 3, ConstDesc::Str("after call".into()))
        .unwrap();
    output(&mut b, main, 3);
    finish_unit(&mut b, main);
    b.loadk(leaf, 0, ConstDesc::Unit).unwrap();
    b.code(leaf).unwrap().ret(0);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, true);
    plant_stale(&mut vm, 2, None);
    let mut services = io();
    let collections = vm.heap_stats().collections;
    let info = stop_info(run(&mut vm, &mut services));
    assert_stale(&info);
    assert!(services.take_output().is_empty());
    assert!(vm.heap.take_fault().is_none());
    assert!(vm.heap_stats().collections > collections);

    // 戻り: 呼ばれた関数が IO を待つ間に、戻り値のレジスタを古くする。戻った後の安全点の回収か、
    // 戻り値を読む命令が古い参照に当たる。
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    let leaf = b.proto("leaf", 0, 16).unwrap();
    b.loadk(main, 0, ConstDesc::Func(leaf)).unwrap();
    b.code(main).unwrap().op(Opcode::Call, 1, 0, 0);
    b.code(main).unwrap().op(Opcode::Move, 3, 1, 0);
    b.loadk(main, 4, ConstDesc::Str("after return".into()))
        .unwrap();
    output(&mut b, main, 4);
    finish_unit(&mut b, main);
    b.loadk(leaf, 1, ConstDesc::Str("in leaf".into())).unwrap();
    output(&mut b, leaf, 1);
    b.code(leaf).unwrap().ret(0);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, true);
    let mut services = io();
    let mut planted = false;
    let step = loop {
        match vm.run(services.runtime(ExecMode::Request)) {
            VmStep::Requests(ids) => {
                for id in ids {
                    vm.serve_request(&mut services.rt, id);
                }
                if !planted {
                    let top = vm.heap.epoch(|ctx| {
                        let stack = benitoite_vm::vm::dispatch::test_support::stack(&vm.state, ctx);
                        stack.segments.last().unwrap().calls.last().unwrap().proto
                    });
                    assert_eq!(top, leaf);
                    plant_stale_in_waiting_top_frame(&mut vm, 0);
                    planted = true;
                }
            }
            step @ (VmStep::Finished(_) | VmStep::Stopped(_)) => break step,
        }
    };
    assert!(planted);
    let info = stop_info(step);
    assert_eq!(
        info.frames.iter().map(|f| f.proto).collect::<Vec<_>>(),
        vec![main],
        "{info:?}"
    );
    assert_stale(&info);
    assert_eq!(
        services.take_output(),
        vec![(Stream::Stdout, b"in leaf\n".to_vec())]
    );
    assert!(vm.heap.take_fault().is_none());
}

// 停止の手順: 別の誤りで先に止まった後の後始末の回収が古いレジスタに当たっても、最初の停止の理由を保ち、
// 後始末は終わる（設計書 02-08「Shutdown procedure」）。
#[test]
fn stress_cleanup_after_another_error_keeps_the_first_reason_and_ends() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    // 先頭の命令で Unit のレジスタを呼び、確保（安全点）の前に普通の誤りで止める。
    b.code(main).unwrap().op(Opcode::Call, 1, 0, 0);
    finish_unit(&mut b, main);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, true);
    plant_stale(&mut vm, 2, None);
    let mut services = io();
    let info = stop_info(run(&mut vm, &mut services));
    match &info.stop {
        Stop::Internal(detail) => {
            assert!(!detail.starts_with(STALE), "{detail}");
            assert_eq!(detail, "function value required");
        }
        other @ (Stop::Runtime(_) | Stop::Resource(_)) => {
            panic!("expected the first internal stop: {other:?}")
        }
    }
    assert!(vm.heap.take_fault().is_none());
    vm.heap.collect(&vm.state);
    assert!(vm.heap.take_fault().is_none());
}
