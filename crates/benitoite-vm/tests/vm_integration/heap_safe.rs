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

// 左の型を先に調べて右の読み出しを省くと、古い参照より先に型の誤りで止まってしまう。
#[test]
fn add_i_reads_the_stale_right_operand_before_rejecting_the_left_type() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    b.code(main).unwrap().op(Opcode::AddI, 2, 0, 1);
    finish_unit(&mut b, main);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, false);
    plant_stale(&mut vm, 1, None);
    vm.heap.epoch(|ctx| {
        ctx.store(
            &mut vm.state.segment_mut().unwrap().regs[0],
            Value::Bool(false),
        );
    });
    let info = stop_info(run(&mut vm, &mut io()));
    assert_stale(&info);
    assert_eq!(info.at, Some(InstrRef { proto: main, pc: 0 }), "{info:?}");
    assert!(vm.heap.take_fault().is_none());
}

// 整数の LOADK は成功しても、上書きで古い値の参照を終えるときに別のヒープの Slot が見つかる。
#[test]
fn integer_load_stops_at_the_overwrite_of_a_foreign_slot() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    b.loadk(main, 0, ConstDesc::Int(1)).unwrap();
    b.loadk(main, 1, ConstDesc::Int(2)).unwrap();
    b.loadk(main, 2, ConstDesc::Str("must not be written".into()))
        .unwrap();
    output(&mut b, main, 2);
    finish_unit(&mut b, main);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, false);
    let mut other = Heap::new(HeapConfig::default());
    // move_slot では移す時点で番号を調べるので、空のレジスタに直接置く。
    vm.state.segment_mut().unwrap().regs[1] = other.epoch(|ctx| {
        let value = ctx.alloc_str("foreign", "test").unwrap();
        ctx.new_slot(value)
    });
    let mut services = io();
    let info = stop_info(run(&mut vm, &mut services));
    assert!(
        matches!(&info.stop, Stop::Internal(s) if s.contains("(ForeignHeap)")),
        "{info:?}"
    );
    assert_eq!(info.at, Some(InstrRef { proto: main, pc: 1 }), "{info:?}");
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
    assert_eq!(info.at, Some(InstrRef { proto: main, pc: 0 }), "{info:?}");
    assert!(services.take_output().is_empty());
    assert!(vm.heap.take_fault().is_none());
}

// 成功した MOVE の直後で止まる。次の命令は確保をしない MOVE なので、回収や後の IO の確かめに頼らずに、
// 停止の位置が古い値を読んだ MOVE であることを照らす。
#[test]
fn stale_move_stops_at_the_move_before_a_non_allocating_instruction() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    b.code(main).unwrap().op(Opcode::Move, 1, 0, 0);
    b.code(main).unwrap().op(Opcode::Move, 3, 1, 0);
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
    assert_eq!(info.at, Some(InstrRef { proto: main, pc: 0 }), "{info:?}");
    assert_eq!(
        info.frames.iter().map(|f| f.proto).collect::<Vec<_>>(),
        vec![main]
    );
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

    // 戻り: 呼ばれた関数が IO を待つ間に、戻り値のレジスタを古くする。RETURN が戻り値を読んだ直後に止まり、
    // 枠を降ろさないので、停止の記録は leaf の RETURN を指し、leaf の枠を含む。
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
    assert_eq!(info.at, Some(InstrRef { proto: leaf, pc: 2 }), "{info:?}");
    assert_eq!(
        info.frames.iter().map(|f| f.proto).collect::<Vec<_>>(),
        vec![leaf, main],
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

/// 根に入れない `Slot` に対象を置き、回収して古くした `Slot` を返す。
fn stale_slot(vm: &mut Vm<'_>) -> Slot {
    let hidden = vm.heap.epoch(|ctx| {
        let value = ctx.alloc_str("collected while unrooted", "test").unwrap();
        ctx.new_slot(value)
    });
    vm.heap.collect(&vm.state);
    let fault = vm.heap.take_fault();
    assert!(fault.is_none(), "{fault:?}");
    hidden
}

fn run_mode(vm: &mut Vm<'_>, services: &mut TestIo, mode: ExecMode) -> VmStep {
    loop {
        match vm.run(services.runtime(mode)) {
            VmStep::Requests(ids) => {
                for id in ids {
                    vm.serve_request(&mut services.rt, id);
                }
            }
            step @ (VmStep::Finished(_) | VmStep::Stopped(_)) => return step,
        }
    }
}

fn assert_late_stale(vm: &Vm<'_>) {
    let late = &vm.state.scheduling.late_heap_faults;
    assert!(
        late.iter()
            .any(|stop| matches!(stop, Stop::Internal(detail) if detail.starts_with(STALE))),
        "{late:?}"
    );
}

fn assert_first_reason(info: &StopInfo, expected: &str) {
    match &info.stop {
        Stop::Internal(detail) => assert_eq!(detail, expected),
        other @ (Stop::Runtime(_) | Stop::Resource(_)) => {
            panic!("expected the first internal stop: {other:?}")
        }
    }
}

/// 外部の関数の呼出しの回数を数える差し替え。
#[derive(Debug)]
struct CountingHost(std::rc::Rc<std::cell::Cell<u32>>);
impl benitoite_vm::vm::external_host::ExternalHost for CountingHost {
    fn call<'e>(
        &mut self,
        _interrupt: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
        _table: &benitoite_core::bytecode::program::ExternalTable,
        _index: u32,
        _ctx: &mut NoGcCtx<'e>,
        _args: &[Value<'e>],
    ) -> Result<Value<'e>, benitoite_vm::vm::external_host::ExternalFailure> {
        self.0.set(self.0.get() + 1);
        Ok(Value::Unit)
    }
}

// 古い引数を持つ EXT は外部の関数を呼ばない（呼出しの回数 0）。停止の位置は EXT の命令である。
#[test]
fn stale_external_argument_never_reaches_the_external_host() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    b.code(main).unwrap().op(Opcode::Ext, 1, 0, 0);
    finish_unit(&mut b, main);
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
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let mut vm = Vm::new(
        &program,
        VmConfig::default(),
        HeapConfig::default(),
        benitoite_std::builtins::funcs::PARTS,
        Some(Box::new(CountingHost(std::rc::Rc::clone(&calls)))),
    );
    vm.start_main().unwrap();
    plant_stale(&mut vm, 0, None);
    let mut services = io();
    let info = stop_info(run(&mut vm, &mut services));
    assert_stale(&info);
    assert_eq!(info.at, Some(InstrRef { proto: main, pc: 0 }), "{info:?}");
    assert_eq!(calls.get(), 0);
    assert!(vm.heap.take_fault().is_none());
}

thread_local! {
    static RAW_CALLS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static COMPLETIONS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

benitoite_vm::builtin! {
    /// 引数を調べる前に呼出しを数える、出力の組み込みの差し替え。
    name = "Benitoite.IO.Console.writeLine",
    io fn counting_line(ctx, _text: Value<'e>) -> benitoite_vm::vm::builtin_iface::IoReply<'e> {
        let _ = ctx;
        RAW_CALLS.with(|calls| calls.set(calls.get() + 1));
        Ok(benitoite_vm::vm::builtin_iface::IoReply::Done(Value::Unit))
    }
}

benitoite_vm::builtin! {
    /// 作業用のスレッドで仕事をし、完了の処理を数える出力の組み込みの差し替え。
    name = "Benitoite.IO.Console.writeLine",
    io fn worker_line(ctx, _text: Value<'e>) -> benitoite_vm::vm::builtin_iface::IoReply<'e> {
        let _ = ctx;
        RAW_CALLS.with(|calls| calls.set(calls.get() + 1));
        Ok(benitoite_vm::vm::builtin_iface::IoReply::Wait(
            benitoite_vm::vm::builtin_iface::IoWait::Worker(
                benitoite_vm::vm::builtin_iface::WorkerWait::new(
                    benitoite_vm::vm::builtin_iface::Lend::Nothing,
                    |_lent| "job".to_owned(),
                    worker_done,
                ),
            ),
        ))
    }
}

fn worker_done<'e>(
    ctx: &mut benitoite_vm::vm::builtin_iface::IoCtx<'_, 'e>,
    output: String,
    args: &[Value<'e>],
) -> Result<Value<'e>, Stop> {
    let _ = (ctx, output, args);
    COMPLETIONS.with(|calls| calls.set(calls.get() + 1));
    Ok(Value::Unit)
}

fn reset_counts() {
    RAW_CALLS.with(|calls| calls.set(0));
    COMPLETIONS.with(|calls| calls.set(0));
}

fn write_line_id(program: &CompiledProgram) -> benitoite_core::builtin_catalog::BuiltinId {
    let _ = program;
    benitoite_core::builtin_catalog::lookup_builtin("Benitoite.IO.Console.writeLine").unwrap()
}

/// 走らせる前に置いた古いレジスタで止まる位置。`gc-stress` では、最初の命令の前の回収が印付けでその
/// レジスタを先に読み、区間の外の確かめ（`Vm::run_io`）が止めるので、位置と枠は記録されない。
fn at_unless_stressed(at: InstrRef) -> Option<InstrRef> {
    if cfg!(feature = "gc-stress") {
        None
    } else {
        Some(at)
    }
}

// IO の操作を、引数を調べる前に数える組み込みに差し替える。古い引数では、直接呼び出しと要求の
// どちらの方式でも操作を一度も呼ばない。
#[test]
fn stale_io_argument_never_calls_the_operation_in_both_modes() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    output(&mut b, main, 0);
    finish_unit(&mut b, main);
    let program = b.finish(main).unwrap();
    for mode in [ExecMode::Direct, ExecMode::Request] {
        reset_counts();
        let mut vm = start(&program, false);
        plant_stale(&mut vm, 0, None);
        let mut services = io();
        services
            .rt
            .builtin_overrides
            .insert(write_line_id(&program), &counting_line::DECL);
        let info = stop_info(run_mode(&mut vm, &mut services, mode));
        assert_stale(&info);
        assert_eq!(
            info.at,
            at_unless_stressed(InstrRef { proto: main, pc: 0 }),
            "{mode:?} {info:?}"
        );
        assert_eq!(RAW_CALLS.with(std::cell::Cell::get), 0, "{mode:?}");
        assert!(vm.heap.take_fault().is_none());
    }
}

/// 終了の報告の原因のレジスタを持つ `Process.exit(1)` の IO。報告を読む処理は、IO の操作を始める前の
/// 確かめより先に、通常の誤り（文字列が要る）を返す。
fn exit_report_program() -> (CompiledProgram, ProtoIdx) {
    use benitoite_core::base::{BytePos, FileId, Span};
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 4).unwrap();
    let exit = b
        .named_builtin("Benitoite.IO.Process.exit", 1, Capability::Io, None)
        .unwrap();
    b.loadk(main, 0, ConstDesc::Int(1)).unwrap();
    let code = b.code(main).unwrap();
    let pc = code.proto.code.len();
    code.op(Opcode::Io, 3, u16::try_from(exit.0).unwrap(), 0);
    code.proto.exit_reports[pc] = Some(benitoite_core::bytecode::program::ExitReportSite {
        cause_reg: 1,
        message_reg: None,
        span: Span {
            file: FileId(0),
            start: BytePos(1),
            end: BytePos(2),
        },
    });
    code.ret(3);
    (b.finish(main).unwrap(), main)
}

// IO の通常の誤りとの順: 終了の報告の原因のレジスタが古いと、報告を読む処理が「文字列が要る」を先に返す。
// 停止の理由は古い参照で、位置は IO の命令、枠は main である（直接呼び出しと要求の両方の方式）。
#[test]
fn stale_exit_report_register_stops_with_the_stale_reference_at_the_io() {
    let (program, main) = exit_report_program();
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let mut vm = start(&program, false);
        // LOADK の後、IO の前に原因のレジスタを古くする: 先に LOADK だけを進める手段が無いので、
        // 原因のレジスタ 1 は LOADK が書かない。
        plant_stale(&mut vm, 1, None);
        let mut services = io();
        let info = stop_info(run_mode(&mut vm, &mut services, mode));
        assert_stale(&info);
        assert_eq!(
            info.at,
            at_unless_stressed(InstrRef { proto: main, pc: 1 }),
            "{mode:?} {info:?}"
        );
        let frames = if cfg!(feature = "gc-stress") {
            vec![]
        } else {
            vec![main]
        };
        assert_eq!(
            info.frames.iter().map(|f| f.proto).collect::<Vec<_>>(),
            frames,
            "{mode:?}"
        );
        assert!(vm.heap.take_fault().is_none());
    }
}

/// 呼ばれた関数が要求の方式の IO を待つ main と leaf。leaf の IO は pc 1、戻りは pc 2。
fn waiting_leaf_program() -> (CompiledProgram, ProtoIdx, ProtoIdx) {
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
    (b.finish(main).unwrap(), main, leaf)
}

/// 最初の要求に答えた後、待っているタスクに `edit` を当てる。
fn run_editing_waiting_task(
    vm: &mut Vm<'_>,
    services: &mut TestIo,
    mut edit: impl FnMut(&mut Vm<'_>),
) -> VmStep {
    let mut edited = false;
    let step = loop {
        match vm.run(services.runtime(ExecMode::Request)) {
            VmStep::Requests(ids) => {
                for id in ids {
                    vm.serve_request(&mut services.rt, id);
                }
                if !edited {
                    edit(vm);
                    edited = true;
                }
            }
            step @ (VmStep::Finished(_) | VmStep::Stopped(_)) => break step,
        }
    };
    assert!(edited);
    step
}

/// 待っているタスクに、leaf の戻り（pc 2）を始めた状態の `ReturnWork` を置く。leaf の最上の区画には
/// `other` の枠を積める。
fn plant_return_work(vm: &mut Vm<'_>, leaf: ProtoIdx, value: Slot, other: Option<OtherKind>) {
    let mut value = Some(value);
    let mut other = other;
    vm.heap.epoch(|ctx| {
        let task = vm.state.tasks.get(ctx, vm.state.current_task).unwrap();
        ctx.host_mut::<TaskObj, _>(task, |task, _| {
            let segment = task.stack.segments.last_mut().unwrap();
            assert_eq!(segment.calls.last().unwrap().proto, leaf);
            if let Some(kind) = other.take() {
                // leaf の枠を降ろした後、main の呼び出しを包む枠になる。
                segment.others.push(OtherFrame { depth: 1, kind });
            }
            task.returning = Some(ReturnWork {
                value: value.take().unwrap(),
                dest: ReturnDest::Pending,
                stage: ReturnStage::OwnReleases,
                at: InstrRef { proto: leaf, pc: 2 },
            });
        })
        .unwrap();
    });
}

// 戻りの再開の成功: 保存した戻り値だけが古く、戻り先は呼び出し元のレジスタ。回収の要求の無いまま
// 再開しても、呼び出し元の次の命令（MOVE と後の出力）へ進まず、戻りを始めた命令で止まる。
#[test]
fn stale_saved_return_value_stops_at_the_return_without_running_the_caller() {
    let (program, main, leaf) = waiting_leaf_program();
    let mut vm = start(&program, false);
    let mut services = io();
    let step = run_editing_waiting_task(&mut vm, &mut services, |vm| {
        let value = stale_slot(vm);
        plant_return_work(vm, leaf, value, None);
    });
    let info = stop_info(step);
    assert_stale(&info);
    assert_eq!(info.at, Some(InstrRef { proto: leaf, pc: 2 }), "{info:?}");
    assert_eq!(
        info.frames.iter().map(|f| f.proto).collect::<Vec<_>>(),
        vec![main],
        "{info:?}"
    );
    assert_eq!(
        services.take_output(),
        vec![(Stream::Stdout, b"in leaf\n".to_vec())]
    );
    assert!(vm.heap.take_fault().is_none());
}

// 戻りの再開の失敗: 戻りの途中で降ろす drop の枠の継続が古く、再開は「継続が要る」の誤りを返す。
// 停止の理由はその誤りでなく古い参照で、位置は戻りを始めた命令である。
#[test]
fn stale_wrapping_frame_on_resumed_return_stops_at_the_return() {
    let (program, _main, leaf) = waiting_leaf_program();
    let mut vm = start(&program, false);
    let mut services = io();
    let step = run_editing_waiting_task(&mut vm, &mut services, |vm| {
        let cont = stale_slot(vm);
        let value = vm.heap.epoch(|ctx| ctx.new_slot(Value::Unit));
        plant_return_work(vm, leaf, value, Some(OtherKind::Drop { cont }));
    });
    let info = stop_info(step);
    assert_stale(&info);
    assert_eq!(info.at, Some(InstrRef { proto: leaf, pc: 2 }), "{info:?}");
    assert_eq!(
        services.take_output(),
        vec![(Stream::Stdout, b"in leaf\n".to_vec())]
    );
    assert!(vm.heap.take_fault().is_none());
}

// 戻りの途中の Cell の更新: 戻り値が古いと、更新の枠は代わりの Unit を Cell へ書かずに止まる。
// Cell の中身は元の値のままで、停止の理由は古い参照、位置は戻りを始めた命令である。
#[test]
fn stale_return_value_through_a_cell_update_never_writes_the_cell() {
    let (program, _main, leaf) = waiting_leaf_program();
    let mut vm = start(&program, false);
    let mut services = io();
    let mut kept = None;
    let step = run_editing_waiting_task(&mut vm, &mut services, |vm| {
        let value = stale_slot(vm);
        let (cell, keep, func, version) = vm.heap.epoch(|ctx| {
            let cell = ctx.alloc_cell(Value::Int(7));
            let version = ctx.cell_version(cell).unwrap();
            (
                ctx.new_slot(cell),
                ctx.new_slot(cell),
                ctx.new_slot(Value::Unit),
                version,
            )
        });
        kept = Some(keep);
        let update = CellUpdate {
            at: InstrRef { proto: leaf, pc: 2 },
            cell,
            version,
            func,
        };
        plant_return_work(vm, leaf, value, Some(OtherKind::CellUpdate(update)));
    });
    let info = stop_info(step);
    assert_stale(&info);
    assert_eq!(info.at, Some(InstrRef { proto: leaf, pc: 2 }), "{info:?}");
    let keep = kept.unwrap();
    let content = vm.heap.epoch(|ctx| {
        let cell = ctx.load(&keep);
        let content = ctx.cell_get(cell).map(|v| format!("{v:?}"));
        ctx.discard(keep);
        content
    });
    let late = vm.heap.take_fault();
    if cfg!(feature = "gc-stress") {
        // 試験が持つ Slot は回収の根でないので、停止の後の回収で Cell が解放されうる。その場合は読めないので、
        // Unit が書かれていないことだけを確かめる。
        assert_ne!(content.as_deref(), Some("Unit"), "{info:?}");
    } else {
        assert_eq!(content.as_deref(), Some("Int(7)"), "{info:?}");
        assert!(late.is_none());
    }
}

// 戻りの再開でタスクを終える前: main の戻り値が古いと、タスクを終えて main の結果を作る前に止まる。
#[test]
fn stale_task_result_stops_before_the_task_finishes() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    b.loadk(main, 1, ConstDesc::Str("in main".into())).unwrap();
    output(&mut b, main, 1);
    finish_unit(&mut b, main);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, false);
    let mut services = io();
    let step = run_editing_waiting_task(&mut vm, &mut services, |vm| {
        let mut value = Some(stale_slot(vm));
        vm.heap.epoch(|ctx| {
            let task = vm.state.tasks.get(ctx, vm.state.current_task).unwrap();
            ctx.host_mut::<TaskObj, _>(task, |task, _| {
                task.returning = Some(ReturnWork {
                    value: value.take().unwrap(),
                    dest: ReturnDest::Pending,
                    stage: ReturnStage::OwnReleases,
                    at: InstrRef { proto: main, pc: 3 },
                });
            })
            .unwrap();
        });
    });
    let info = stop_info(step);
    assert_stale(&info);
    assert_eq!(info.at, Some(InstrRef { proto: main, pc: 3 }), "{info:?}");
    assert!(vm.heap.take_fault().is_none());
}

/// 待ちに入ったら数えて失敗を返す待ちの部品。進める事象が無いのに待ちに入ったことを試験で見つける
/// （時刻の打切りに頼らない）。
#[derive(Debug)]
struct NoIdle {
    inner: Box<dyn benitoite_vm::runtime::sched::parts::WorkerExec>,
    idles: std::rc::Rc<std::cell::Cell<u32>>,
}
impl benitoite_vm::runtime::sched::parts::WorkerExec for NoIdle {
    fn submit(&mut self, job: benitoite_vm::runtime::io::ops::WorkerJob) {
        self.inner.submit(job);
    }
    fn try_recv(&mut self) -> Option<benitoite_vm::runtime::io::ops::Completion> {
        self.inner.try_recv()
    }
    fn idle(&mut self, _deadline: Option<u64>) -> benitoite_vm::runtime::sched::parts::IdleWake {
        self.idles.set(self.idles.get() + 1);
        benitoite_vm::runtime::sched::parts::IdleWake::Failed("idle without progress".into())
    }
}

fn no_idle(services: &mut TestIo) -> std::rc::Rc<std::cell::Cell<u32>> {
    let idles = std::rc::Rc::new(std::cell::Cell::new(0));
    let inner = std::mem::replace(&mut services.rt.parts.workers, Box::new(Unused));
    services.rt.parts.workers = Box::new(NoIdle {
        inner,
        idles: std::rc::Rc::clone(&idles),
    });
    idles
}

#[derive(Debug)]
struct Unused;
impl benitoite_vm::runtime::sched::parts::WorkerExec for Unused {
    fn submit(&mut self, _job: benitoite_vm::runtime::io::ops::WorkerJob) {}
    fn try_recv(&mut self) -> Option<benitoite_vm::runtime::io::ops::Completion> {
        None
    }
    fn idle(&mut self, _deadline: Option<u64>) -> benitoite_vm::runtime::sched::parts::IdleWake {
        benitoite_vm::runtime::sched::parts::IdleWake::Failed("unused".into())
    }
}

/// main のタスクの表の項目を、古い `Slot` に置き換える（元の対象は根から外れる）。
fn stale_task_entry(vm: &mut Vm<'_>) {
    let stale = stale_slot(vm);
    vm.heap.epoch(|ctx| {
        let entry = &mut vm.state.tasks.entries[0];
        if let Some(old) = entry.task.replace(stale) {
            ctx.discard(old);
        }
    });
}

fn assert_tasks_released(vm: &Vm<'_>) {
    assert_eq!(vm.state.tasks.live_count(), 0);
    assert!(vm.state.scheduler.ready.is_empty());
    assert!(vm.state.scheduler.waiting.is_empty());
}

// タスクの保存: 切り替えで保存する今のタスクの対象が古い。保存は「タスクの対象が無い」を返すが、停止の
// 理由は古い参照で、停止の対象を数えられないので待ちに入らずに終える。
#[test]
fn stale_current_task_on_save_stops_without_idling() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    finish_unit(&mut b, main);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, false);
    stale_task_entry(&mut vm);
    vm.state.scheduling.switch = Some(Switch::Yield);
    let mut services = io();
    let idles = no_idle(&mut services);
    let info = stop_info(run(&mut vm, &mut services));
    assert_stale(&info);
    assert_eq!(idles.get(), 0);
    assert_tasks_released(&vm);
    assert!(vm.heap.take_fault().is_none());
}

// タスクの復元: 実行可能な列にある唯一のタスクの対象が、保存の後に古くなる。復元は「タスクの対象が無い」を
// 返し、停止の手順は古い項目を停止の対象に数えられない。待ちに入らずに古い参照で止まる。
#[test]
fn stale_ready_task_on_restore_stops_without_idling() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    finish_unit(&mut b, main);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, false);
    let mut stale = Some(stale_slot(&mut vm));
    vm.state.scheduling.switch = Some(Switch::Yield);
    vm.state.scheduling.test_boundary = Some(Box::new(move |state, ctx| {
        if let Some(stale) = stale.take()
            && let Some(old) = state.tasks.entries[0].task.replace(stale)
        {
            ctx.discard(old);
        }
        Ok(())
    }));
    let mut services = io();
    let idles = no_idle(&mut services);
    let info = stop_info(run(&mut vm, &mut services));
    assert_stale(&info);
    assert_eq!(idles.get(), 0);
    assert_tasks_released(&vm);
    assert!(vm.heap.take_fault().is_none());
}

// 死んだレジスタの整理: 呼び出しの安全点の回収の前に、枠を得るために読むタスクの対象が古い。整理は
// 「回収のタスクが無い」を返すが、停止の理由は古い参照で、待ちに入らずに終える。
#[test]
fn stale_task_entry_on_dead_register_clearing_stops_without_idling() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    let leaf = b.proto("leaf", 0, 1).unwrap();
    b.loadk(main, 0, ConstDesc::Func(leaf)).unwrap();
    b.code(main).unwrap().op(Opcode::Call, 1, 0, 0);
    finish_unit(&mut b, main);
    b.loadk(leaf, 0, ConstDesc::Unit).unwrap();
    b.code(leaf).unwrap().ret(0);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, true);
    stale_task_entry(&mut vm);
    let mut services = io();
    let idles = no_idle(&mut services);
    let info = stop_info(run(&mut vm, &mut services));
    assert_stale(&info);
    assert_eq!(idles.get(), 0);
    assert_tasks_released(&vm);
    assert!(vm.heap.take_fault().is_none());
}

// Worker の完了: 待ちに入った後に保存した引数が古くなると、完了の処理を呼ばず（回数 0）、結果を書き戻さず、
// 後の IO の操作も呼ばない。停止の位置は待っていた IO の命令である。
#[test]
fn stale_argument_after_worker_wait_never_runs_the_completion() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    b.loadk(main, 0, ConstDesc::Str("argument".into())).unwrap();
    output(&mut b, main, 0);
    output(&mut b, main, 0);
    finish_unit(&mut b, main);
    let program = b.finish(main).unwrap();
    reset_counts();
    let mut vm = start(&program, false);
    let mut services = io();
    services
        .rt
        .builtin_overrides
        .insert(write_line_id(&program), &worker_line::DECL);
    let step = run_editing_waiting_task(&mut vm, &mut services, |vm| {
        plant_stale_in_waiting_top_frame(vm, 0);
    });
    let info = stop_info(step);
    assert_stale(&info);
    assert_eq!(info.at, Some(InstrRef { proto: main, pc: 1 }), "{info:?}");
    assert_eq!(RAW_CALLS.with(std::cell::Cell::get), 1);
    assert_eq!(COMPLETIONS.with(std::cell::Cell::get), 0);
    assert!(vm.heap.take_fault().is_none());
}

/// main の区画の main の枠の上に、包む枠 `kind` を積む。
fn push_wrapping_frame(vm: &mut Vm<'_>, kind: OtherKind) {
    vm.state
        .segment_mut()
        .unwrap()
        .others
        .push(OtherFrame { depth: 1, kind });
}

/// 先頭の命令で Unit のレジスタを呼び、普通の誤りで止める main。
fn failing_call_program() -> (CompiledProgram, ProtoIdx) {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    b.code(main).unwrap().op(Opcode::Call, 1, 0, 0);
    finish_unit(&mut b, main);
    (b.finish(main).unwrap(), main)
}

// 後始末が読む枠の値: 普通の誤りで先に止まった後、後始末が降ろす drop の枠の継続と handle の枠の記録が古い。
// 回収の要求の無い場合も、安全点ごとに回収する場合も、最初の理由・位置・枠を保ち、古い参照は記録に残る。
#[test]
fn stale_drop_and_handle_frames_read_by_cleanup_keep_the_first_reason() {
    for stress in [false, true] {
        for handle in [false, true] {
            let (program, main) = failing_call_program();
            let mut vm = start(&program, stress);
            let stale = stale_slot(&mut vm);
            let kind = if handle {
                OtherKind::Handle(benitoite_vm::vm::frame::HandleFrame {
                    record: stale,
                    ret: 0,
                    at: InstrRef { proto: main, pc: 0 },
                })
            } else {
                OtherKind::Drop { cont: stale }
            };
            push_wrapping_frame(&mut vm, kind);
            let mut services = io();
            let info = stop_info(run(&mut vm, &mut services));
            assert_first_reason(&info, "function value required");
            assert_eq!(info.at, Some(InstrRef { proto: main, pc: 0 }), "{info:?}");
            assert_eq!(
                info.frames.iter().map(|f| f.proto).collect::<Vec<_>>(),
                vec![main]
            );
            assert_late_stale(&vm);
            assert!(
                vm.heap.take_fault().is_none(),
                "stress {stress} handle {handle}"
            );
        }
    }
}

// 後始末の回収: 呼出しの枠を二段にし、先に降ろさない外側の main の枠に古い参照を置く。leaf が普通の誤りで
// 止まった後、leaf の枠を降ろした後の回収が main の古いレジスタに当たっても、最初の理由・位置・枠を保つ。
#[test]
fn stress_cleanup_collection_over_an_outer_stale_frame_keeps_the_first_reason() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    let leaf = b.proto("leaf", 0, 16).unwrap();
    b.loadk(main, 0, ConstDesc::Func(leaf)).unwrap();
    b.code(main).unwrap().op(Opcode::Call, 1, 0, 0);
    b.code(main).unwrap().op(Opcode::Move, 5, 2, 0);
    finish_unit(&mut b, main);
    b.loadk(leaf, 1, ConstDesc::Str("in leaf".into())).unwrap();
    output(&mut b, leaf, 1);
    b.code(leaf).unwrap().op(Opcode::Call, 3, 2, 0);
    b.code(leaf).unwrap().ret(0);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, true);
    let mut services = io();
    let step = run_editing_waiting_task(&mut vm, &mut services, |vm| {
        let mut stale = Some(stale_slot(vm));
        vm.heap.epoch(|ctx| {
            let task = vm.state.tasks.get(ctx, vm.state.current_task).unwrap();
            ctx.host_mut::<TaskObj, _>(task, |task, slots| {
                let segment = task.stack.segments.last_mut().unwrap();
                assert_eq!(segment.calls.len(), 2);
                let base = segment.calls[0].base;
                let at = usize::try_from(base + 2).unwrap();
                let mut stale = stale.take().unwrap();
                slots.move_slot(&mut segment.regs[at], &mut stale);
                slots.discard(stale);
            })
            .unwrap();
        });
    });
    let info = stop_info(step);
    assert_first_reason(&info, "function value required");
    assert_eq!(info.at, Some(InstrRef { proto: leaf, pc: 2 }), "{info:?}");
    assert_eq!(
        info.frames.iter().map(|f| f.proto).collect::<Vec<_>>(),
        vec![leaf, main]
    );
    assert_late_stale(&vm);
    assert!(vm.heap.take_fault().is_none());
}

/// 解放のたびに名前を記録し、失敗を返す OS の資源。
#[derive(Debug)]
struct FailingResource {
    name: &'static str,
    events: std::sync::Arc<std::sync::Mutex<Vec<&'static str>>>,
}
impl benitoite_vm::vm::builtin_iface::OsResource for FailingResource {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn release(self: Box<Self>) -> Result<(), String> {
        self.events.lock().unwrap().push(self.name);
        Err(self.name.into())
    }
}

/// 解放で失敗する資源を表に入れ、main のレジスタ `reg` に置く。開いた位置は proto 100 の pc `reg`。
fn install_failing(
    vm: &mut Vm<'_>,
    reg: usize,
    kind: ResourceKind,
    name: &'static str,
    events: &std::sync::Arc<std::sync::Mutex<Vec<&'static str>>>,
) -> benitoite_vm::runtime::heap::ResourceId {
    let id = vm.state.resources.insert(
        kind,
        benitoite_vm::runtime::io::resources::ResourceContent::Os(Some(Box::new(
            FailingResource {
                name,
                events: std::sync::Arc::clone(events),
            },
        ))),
        Some(InstrRef {
            proto: ProtoIdx(100),
            pc: u32::try_from(reg).unwrap(),
        }),
    );
    vm.heap.epoch(|ctx| {
        ctx.store(
            &mut vm.state.segment_mut().unwrap().regs[reg],
            Value::Resource(id),
        );
    });
    id
}

fn stop_end(step: VmStep) -> StopEnd {
    match step {
        VmStep::Stopped(end) => end,
        other @ (VmStep::Requests(_) | VmStep::Finished(_)) => panic!("expected a stop: {other:?}"),
    }
}

fn failure_reasons(end: &StopEnd) -> Vec<&str> {
    end.release_failures
        .iter()
        .map(|f| f.reason.as_str())
        .collect()
}

// 解放の枠を持つ RETURN の戻り値が古い: 戻りの作業を始めず、この RETURN で止める。解放の枠は停止の手順が
// 停止の原因で降ろすので、失敗する二つの資源は B、A の順に一度ずつ解放し、両方の失敗が停止の結果に残る。
// 待ちの無い解放（FileReader）と、作業用のスレッドの完了を待つ解放（FileWriter）の両方で確かめる。
#[test]
fn stale_return_value_with_release_frames_keeps_both_release_failures() {
    for kind in [ResourceKind::FileReader, ResourceKind::FileWriter] {
        let mut b = ProgramBuilder::new();
        let main = b.proto("main", 0, 16).unwrap();
        b.code(main).unwrap().op(Opcode::Use, 0, 0, 0);
        b.code(main).unwrap().op(Opcode::Use, 1, 0, 0);
        b.code(main).unwrap().ret(2);
        let program = b.finish(main).unwrap();
        let mut vm = start(&program, false);
        let events = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
        install_failing(&mut vm, 0, kind, "A", &events);
        install_failing(&mut vm, 1, kind, "B", &events);
        plant_stale(&mut vm, 2, None);
        let mut services = io();
        let end = stop_end(run(&mut vm, &mut services));
        assert_eq!(failure_reasons(&end), vec!["B", "A"], "{kind:?} {end:?}");
        let info = stop_info(VmStep::Stopped(end));
        assert_stale(&info);
        assert_eq!(
            info.at,
            Some(InstrRef { proto: main, pc: 2 }),
            "{kind:?} {info:?}"
        );
        assert_eq!(
            info.frames.iter().map(|f| f.proto).collect::<Vec<_>>(),
            vec![main]
        );
        assert_eq!(*events.lock().unwrap(), vec!["B", "A"], "{kind:?}");
        assert!(vm.heap.take_fault().is_none());
    }
}

// 包む枠の無い RETURN の戻り値が古い: 枠を降ろさず、タスクも終えずに、この RETURN で止める（枠が残る）。
#[test]
fn stale_plain_return_value_stops_before_the_frame_is_popped() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    b.code(main).unwrap().ret(2);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, false);
    plant_stale(&mut vm, 2, None);
    let mut services = io();
    let info = stop_info(run(&mut vm, &mut services));
    assert_stale(&info);
    assert_eq!(info.at, Some(InstrRef { proto: main, pc: 0 }), "{info:?}");
    assert_eq!(
        info.frames.iter().map(|f| f.proto).collect::<Vec<_>>(),
        vec![main],
        "{info:?}"
    );
    assert!(vm.heap.take_fault().is_none());
}

/// 節を持たないハンドラを `proto` に置き、局所の番号を返す。
fn empty_handler(b: &mut ProgramBuilder, proto: ProtoIdx) -> u16 {
    let idx = benitoite_core::bytecode::program::HandlerIdx(
        u32::try_from(b.program.handlers.len()).unwrap(),
    );
    b.program
        .handlers
        .push(benitoite_core::bytecode::program::HandlerDesc { clauses: vec![] });
    let p = &mut b.code(proto).unwrap().proto;
    let local = u16::try_from(p.handlers.len()).unwrap();
    p.handlers.push(idx);
    local
}

// ESCAPE の値が古い: 脱出の作業を始めず（ハンドラの枠を降ろさず、呼び出し元へ書かず）、この ESCAPE で止める。
// 本体は IO を待つ間に値のレジスタを古くする。
#[test]
fn stale_escape_value_stops_before_the_escape_starts() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 4).unwrap();
    let body = b.proto("body", 0, 16).unwrap();
    b.code(body).unwrap().proto.boundary = false;
    b.loadk(body, 1, ConstDesc::Str("in body".into())).unwrap();
    output(&mut b, body, 1);
    b.code(body).unwrap().op(Opcode::Escape, 0, 0, 0);
    let h = empty_handler(&mut b, main);
    b.code(main).unwrap().abx(Opcode::Closure, 0, body.0);
    b.code(main).unwrap().op(Opcode::Handle, 1, 0, h);
    b.code(main).unwrap().ret(1);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, false);
    let mut services = io();
    let step = run_editing_waiting_task(&mut vm, &mut services, |vm| {
        plant_stale_in_waiting_top_frame(vm, 0);
    });
    let info = stop_info(step);
    assert_stale(&info);
    assert_eq!(info.at, Some(InstrRef { proto: body, pc: 2 }), "{info:?}");
    assert_eq!(
        info.frames.iter().map(|f| f.proto).collect::<Vec<_>>(),
        vec![body, main],
        "{info:?}"
    );
    assert_eq!(
        services.take_output(),
        vec![(Stream::Stdout, b"in body\n".to_vec())]
    );
    assert!(vm.heap.take_fault().is_none());
}

// Lazy の更新の枠を戻りで降ろすとき、保存した戻り値が古い: Lazy を評価済みにせず（評価の途中のまま）、
// 待ち手も起こさずに誤りを返す（更新の枠の処理を直接呼ぶ）。
#[test]
fn stale_return_value_never_completes_an_evaluating_lazy() {
    let (program, main) = failing_call_program();
    let mut vm = start(&program, false);
    let stale = stale_slot(&mut vm);
    let me = vm.state.current_task;
    let waiter = benitoite_vm::vm::TaskId {
        index: 9,
        generation: 0,
    };
    vm.state.scheduler.park(waiter, WaitReason::Lazy);
    let (result, evaluating) = vm.heap.epoch(|ctx| {
        let body = ctx.new_slot(Value::Unit);
        let lazy = ctx.alloc_host(LazyState::Evaluating {
            body,
            by: me,
            waiters: vec![waiter],
        });
        let lazy = ctx.new_slot(lazy);
        vm.state.returning = Some(ReturnWork {
            value: stale,
            dest: ReturnDest::Pending,
            stage: ReturnStage::Wrapping,
            at: InstrRef { proto: main, pc: 0 },
        });
        let result = benitoite_vm::vm::unwind::unwind_update(
            ctx,
            &mut vm.state,
            me,
            &lazy,
            UnwindCause::Return,
        );
        let evaluating = matches!(
            ctx.host::<LazyState>(ctx.load(&lazy)),
            Some(LazyState::Evaluating { waiters, .. }) if waiters == &vec![waiter]
        );
        ctx.discard(lazy);
        (result.map(|_| ()), evaluating)
    });
    match result {
        Err(Stop::Internal(detail)) => assert!(detail.starts_with(STALE), "{detail}"),
        other => panic!("expected a stale reference: {other:?}"),
    }
    assert!(evaluating);
    assert!(vm.state.scheduler.waiting.contains_key(&waiter));
    assert!(!vm.state.scheduler.ready.contains(&waiter));
    assert!(vm.heap.take_fault().is_none());
}

// 戻りの途中の Lazy の更新: 戻り値が古いと、Lazy を評価済みにせず止める。停止の手順が同じ更新の枠を停止の
// 原因で降ろすので、停止の後の Lazy は評価の前に戻る。位置は戻りを始めた命令である。
#[test]
fn stale_return_value_through_a_lazy_update_returns_it_to_before() {
    let (program, _main, leaf) = waiting_leaf_program();
    let mut vm = start(&program, false);
    let mut services = io();
    let mut kept = None;
    let step = run_editing_waiting_task(&mut vm, &mut services, |vm| {
        let value = stale_slot(vm);
        let me = vm.state.current_task;
        let (lazy, keep) = vm.heap.epoch(|ctx| {
            let body = ctx.new_slot(Value::Unit);
            let lazy = ctx.alloc_host(LazyState::Evaluating {
                body,
                by: me,
                waiters: vec![],
            });
            (ctx.new_slot(lazy), ctx.new_slot(lazy))
        });
        kept = Some(keep);
        plant_return_work(
            vm,
            leaf,
            value,
            Some(OtherKind::Update {
                lazy,
                at: InstrRef { proto: leaf, pc: 2 },
            }),
        );
    });
    let info = stop_info(step);
    assert_stale(&info);
    assert_eq!(info.at, Some(InstrRef { proto: leaf, pc: 2 }), "{info:?}");
    let keep = kept.unwrap();
    let state = vm.heap.epoch(|ctx| {
        let lazy = ctx.load(&keep);
        let state = ctx.host::<LazyState>(lazy).map(|s| match s {
            LazyState::Before { .. } => "before",
            LazyState::Evaluating { .. } => "evaluating",
            LazyState::Done { .. } => "done",
        });
        ctx.discard(keep);
        state
    });
    let late = vm.heap.take_fault();
    if cfg!(feature = "gc-stress") {
        // 試験が持つ Slot は回収の根でないので、停止の後の回収で Lazy が解放されうる。残っていれば評価の前に戻り、
        // 解放されていれば、試験の Slot の読み出しが古い参照の不具合を一つだけ記録する。
        match state {
            Some("before") => assert!(late.is_none(), "{late:?}"),
            None => assert!(
                late.as_ref().is_some_and(|f| f.detail.starts_with(STALE)),
                "{late:?}"
            ),
            other => panic!("expected the Lazy before evaluation or collected: {other:?} {info:?}"),
        }
        assert!(vm.heap.take_fault().is_none());
    } else {
        assert_eq!(state, Some("before"), "{info:?}");
        assert!(late.is_none());
    }
}

// 停止の対象を列挙した後に、実行中のタスクの表の Slot が古くなる: 枠を辿り終えた後のタスクの終了が失敗し、
// 辿る区画も枠も無い。`cleanup` を一度だけ呼び、同じ手順をやり直さずに `Stopped` を作ること、最初の理由と
// 解放の失敗を保つこと、終了の失敗を停止の手順の不具合として残すことを確かめる。
#[test]
fn cleanup_that_cannot_finish_the_current_task_stops_once_with_the_first_reason() {
    let (program, main) = failing_call_program();
    let mut vm = start(&program, false);
    let events = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
    let id = install_failing(&mut vm, 0, ResourceKind::FileReader, "A", &events);
    push_wrapping_frame(
        &mut vm,
        OtherKind::Release {
            resource: id,
            at: InstrRef { proto: main, pc: 0 },
        },
    );
    stale_task_entry(&mut vm);
    vm.heap.epoch(|_ctx| {
        let state = &mut vm.state;
        let info = state.stop_info(
            Stop::Internal("first failure".into()),
            Some(InstrRef { proto: main, pc: 0 }),
        );
        state.stopping = Some(StopReason::Error(info));
        state.scheduling.stopping = true;
        let stack = std::mem::take(&mut state.stack);
        state.unwinding = Some(UnwindWork {
            cause: UnwindCause::Stop,
            segments: stack
                .segments
                .into_iter()
                .map(|s| (s, UnwindCause::Stop))
                .collect(),
            waiting: None,
            log: ReleaseLog::default(),
        });
    });
    // 回収の要求があれば（`gc-stress`）、`Vm::run_io` と同じく回収して続ける。要求が無ければ一度で終わる。
    let mut calls = 0;
    loop {
        calls += 1;
        assert!(calls <= 64, "cleanup did not finish");
        let exit = vm.heap.epoch(|ctx| cleanup(&mut vm.state, ctx));
        if exit == LoopExit::Return {
            break;
        }
        assert_eq!(exit, LoopExit::Collect);
        assert!(vm.state.step.is_none());
        vm.heap.collect(&vm.state);
        if let Some(fault) = vm.heap.take_fault() {
            vm.state.heap_fault(Stop::Internal(fault.detail), None);
        }
    }
    if !cfg!(feature = "gc-stress") {
        assert_eq!(calls, 1);
    }
    let end = stop_end(vm.state.step.clone().expect("cleanup must decide the stop"));
    assert_eq!(failure_reasons(&end), vec!["A"]);
    assert_first_reason(&stop_info(VmStep::Stopped(end)), "first failure");
    assert_eq!(
        vm.state.scheduling.stop_error,
        Some(Stop::Internal("finishing task missing".into()))
    );
    assert!(vm.state.stopping.is_none());
    assert_eq!(*events.lock().unwrap(), vec!["A"]);
    assert_tasks_released(&vm);
    assert_late_stale(&vm);
    assert!(vm.heap.take_fault().is_none());
}

// 停止の手順が結果も切り替えも無いまま戻る: 外側は同じ手順をやり直すだけなので、手順の不具合として止める。
#[test]
fn stop_procedure_returning_without_a_result_or_a_switch_stops_instead_of_restarting() {
    let (program, _main) = failing_call_program();
    let mut vm = start(&program, false);
    vm.state.scheduling.main = None;
    let exit = vm.heap.epoch(|ctx| {
        vm.state.unwinding = Some(UnwindWork {
            cause: UnwindCause::Stop,
            segments: vec![],
            waiting: None,
            log: ReleaseLog::default(),
        });
        cleanup(&mut vm.state, ctx)
    });
    assert_eq!(exit, LoopExit::Return);
    let info = stop_info(vm.state.step.clone().expect("the stop must be decided"));
    assert_first_reason(&info, "stop procedure returned without progress");
    assert!(vm.state.scheduling.switch.is_none());
    assert_tasks_released(&vm);
}

/// 作業用のスレッドの完了の受け取りを、`hold` の回数だけ空で返す待ちの部品。その後は、出した仕事の完了が
/// 届くまで待って返す（完了の届く境界を試験で決める）。
#[derive(Debug)]
struct GatedWorkers {
    inner: Box<dyn benitoite_vm::runtime::sched::parts::WorkerExec>,
    hold: std::rc::Rc<std::cell::Cell<u32>>,
    pending: u32,
}
impl benitoite_vm::runtime::sched::parts::WorkerExec for GatedWorkers {
    fn submit(&mut self, job: benitoite_vm::runtime::io::ops::WorkerJob) {
        self.pending += 1;
        self.inner.submit(job);
    }
    fn try_recv(&mut self) -> Option<benitoite_vm::runtime::io::ops::Completion> {
        if self.hold.get() > 0 {
            self.hold.set(self.hold.get() - 1);
            return None;
        }
        if self.pending == 0 {
            return self.inner.try_recv();
        }
        loop {
            if let Some(completion) = self.inner.try_recv() {
                self.pending -= 1;
                return Some(completion);
            }
            match self.inner.idle(None) {
                benitoite_vm::runtime::sched::parts::IdleWake::Failed(_)
                | benitoite_vm::runtime::sched::parts::IdleWake::ScriptExhausted => return None,
                benitoite_vm::runtime::sched::parts::IdleWake::Progress
                | benitoite_vm::runtime::sched::parts::IdleWake::Interrupted => {}
            }
        }
    }
    fn idle(&mut self, deadline: Option<u64>) -> benitoite_vm::runtime::sched::parts::IdleWake {
        self.inner.idle(deadline)
    }
}

/// 実行中のタスクの最上の枠の IO の命令の、最初の引数のレジスタ。
fn first_io_argument(vm: &mut Vm<'_>, program: &CompiledProgram) -> u32 {
    let proto = vm.heap.epoch(|ctx| {
        let stack = benitoite_vm::vm::dispatch::test_support::stack(&vm.state, ctx);
        stack.segments.last().unwrap().calls.last().unwrap().proto
    });
    let code = &program.proto(proto).unwrap().code;
    let instr = code
        .iter()
        .find(|i| i.opcode() == Some(Opcode::Io))
        .unwrap();
    u32::from(instr.c())
}

// 同じ境界に、タスク A のまだ返していない IO の要求と、タスク B の古い引数を持つ Worker の完了がそろう。
// 完了の確かめで停止を始めたら、A の要求を外へ返さない（その境界から返る最初の結果が `Requests` でない）。
#[test]
fn stop_begun_in_the_same_boundary_never_returns_the_pending_requests() {
    let program = super::dispatch_tasks::compile(&format!(
        "{}\nfunction main() -> Unit uses Console.Write\n bind _ <- Task.all([lambda() return Console.writeLine(\"first\") end lambda,lambda() return Console.writeLine(\"second\") end lambda])\n return ()\nend function\n",
        super::dispatch_tasks_io::IMPORTS
    ));
    reset_counts();
    let mut vm = start(&program, false);
    let mut services = io();
    services
        .rt
        .builtin_overrides
        .insert(write_line_id(&program), &worker_line::DECL);
    let hold = std::rc::Rc::new(std::cell::Cell::new(0));
    let inner = std::mem::replace(&mut services.rt.parts.workers, Box::new(Unused));
    services.rt.parts.workers = Box::new(GatedWorkers {
        inner,
        hold: std::rc::Rc::clone(&hold),
        pending: 0,
    });
    // 一つ目の子（B）の要求を受け取り、答える。B は作業用のスレッドの完了を待つ。
    let VmStep::Requests(ids) = vm.run(services.runtime(ExecMode::Request)) else {
        panic!("expected the first request")
    };
    assert_eq!(ids.len(), 1);
    vm.serve_request(&mut services.rt, ids[0]);
    assert_eq!(RAW_CALLS.with(std::cell::Cell::get), 1);
    // B の引数を古くし、次の境界では完了を渡さない。二つ目の子（A）が要求を出した後の境界で完了が届く。
    let reg = first_io_argument(&mut vm, &program);
    plant_stale_in_waiting_top_frame(&mut vm, reg);
    hold.set(1);
    let step = vm.run(services.runtime(ExecMode::Request));
    assert!(!matches!(step, VmStep::Requests(_)), "{step:?}");
    let info = stop_info(step);
    assert_stale(&info);
    assert_eq!(RAW_CALLS.with(std::cell::Cell::get), 1);
    assert_eq!(COMPLETIONS.with(std::cell::Cell::get), 0);
    assert!(vm.heap.take_fault().is_none());
}

// 停止の結果を作った後の `fail` は、停止の手順を始め直さない（二つ目の理由を置かない）。
#[test]
fn fail_after_stopped_does_not_restart_shutdown() {
    let (program, _) = failing_call_program();
    let mut vm = start(&program, false);
    let mut services = io();
    let first = run(&mut vm, &mut services);
    assert!(matches!(&first, VmStep::Stopped(_)));
    assert!(vm.state.stopping.is_none());
    vm.state.fail(Stop::Internal("later failure".into()), None);
    assert!(vm.state.stopping.is_none());
    assert_eq!(vm.state.step, Some(first.clone()));
    assert_eq!(run(&mut vm, &mut services), first);
}

/// 表に、古い `Slot` を持つ別のタスクの項目を足す。
fn push_stale_task_entry(vm: &mut Vm<'_>) {
    let stale = stale_slot(vm);
    vm.state
        .tasks
        .entries
        .push(benitoite_vm::vm::task::TaskEntry {
            generation: 0,
            task: Some(stale),
        });
}

fn release_failure(reason: &str) -> ReleaseFailure {
    ReleaseFailure {
        kind: ResourceKind::FileReader,
        opened_at: None,
        reason: reason.into(),
    }
}

// 要求の方式の `Process.exit`: 要求に答えると終了の理由が決まり、停止の対象の列挙が別のタスクの古い項目を
// 見つけて停止の結果を作る。その後に `Vm::serve_io` が通常の誤りを渡しても、終了の理由を置き換えず、
// 停止の手順を始め直さない。先に集めた解放の失敗も結果に残る。
#[test]
fn exit_request_with_a_stale_task_entry_keeps_the_exit_stop() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 4).unwrap();
    let exit = b
        .named_builtin("Benitoite.IO.Process.exit", 1, Capability::Io, None)
        .unwrap();
    b.loadk(main, 0, ConstDesc::Int(1)).unwrap();
    b.code(main)
        .unwrap()
        .op(Opcode::Io, 3, u16::try_from(exit.0).unwrap(), 0);
    b.code(main).unwrap().ret(3);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, false);
    let mut services = io();
    let VmStep::Requests(ids) = vm.run(services.runtime(ExecMode::Request)) else {
        panic!("expected the exit request")
    };
    push_stale_task_entry(&mut vm);
    vm.state
        .scheduling
        .failures
        .push(release_failure("earlier failure"));
    vm.serve_request(&mut services.rt, ids[0]);
    let Some(VmStep::Stopped(end)) = vm.state.step.clone() else {
        panic!("expected a stop: {:?}", vm.state.step)
    };
    assert!(matches!(end.reason, StopReason::Exit { .. }), "{end:?}");
    assert_eq!(failure_reasons(&end), vec!["earlier failure"]);
    assert!(vm.state.stopping.is_none());
    assert_late_stale(&vm);
    assert!(vm.heap.take_fault().is_none());
    assert_eq!(
        vm.run(services.runtime(ExecMode::Request)),
        VmStep::Stopped(end)
    );
}

// 戻り値を読んだ後の確かめ: 区間の中で戻りの続きを直接呼ぶ。保存した戻り値が古いと、呼び出し元のレジスタへ
// 書かず、タスクも終えず、戻りの作業を残して誤りを返す（戻り先がレジスタの場合とタスクの結果の場合）。
#[test]
fn continue_return_with_a_stale_value_keeps_the_caller_and_the_task() {
    for to_task in [false, true] {
        let (program, main) = failing_call_program();
        let mut vm = start(&program, false);
        let stale = stale_slot(&mut vm);
        let (result, reg) = vm.heap.epoch(|ctx| {
            ctx.store(
                &mut vm.state.segment_mut().unwrap().regs[3],
                Value::Int(123),
            );
            vm.state.returning = Some(ReturnWork {
                value: stale,
                dest: if to_task {
                    ReturnDest::TaskResult
                } else {
                    ReturnDest::Reg { segment: 0, reg: 3 }
                },
                stage: ReturnStage::Wrapping,
                at: InstrRef { proto: main, pc: 0 },
            });
            let result = handlers::continue_return(&program, &mut vm.state, ctx, None);
            let reg = format!("{:?}", ctx.load(&vm.state.segment().unwrap().regs[3]));
            (result.map(|_| ()), reg)
        });
        match result {
            Err(Stop::Internal(detail)) => assert!(detail.starts_with(STALE), "{detail}"),
            other => panic!("expected a stale reference: {other:?}"),
        }
        assert_eq!(reg, "Int(123)", "to_task {to_task}");
        assert!(vm.state.returning.is_some());
        assert!(vm.state.scheduling.switch.is_none());
        assert_eq!(vm.state.tasks.live_count(), 1);
        assert!(vm.heap.take_fault().is_none());
    }
}

// 待ちに入る前の照合: 正常に戻せるタスクが、実行可能な列からも待ちの表からも外れる（タスクの Slot は壊さない）。
// 待ちに入らず、不整合で止める。
#[test]
fn live_task_outside_ready_and_waiting_stops_without_idling() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    finish_unit(&mut b, main);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, false);
    vm.state.scheduling.switch = Some(Switch::Yield);
    let mut cleared = false;
    vm.state.scheduling.test_boundary = Some(Box::new(move |state, _ctx| {
        if !cleared {
            cleared = true;
            assert_eq!(state.tasks.live_count(), 1);
            state.scheduler.ready.clear();
        }
        Ok(())
    }));
    let mut services = io();
    let idles = no_idle(&mut services);
    let info = stop_info(run(&mut vm, &mut services));
    assert_first_reason(&info, "live task is neither ready nor waiting");
    assert_eq!(idles.get(), 0);
    assert_tasks_released(&vm);
    assert!(vm.heap.take_fault().is_none());
}

// 最後のタスクが終わった後の切り替え: 同じ区間で読んだ古い参照は、`Stopped`・`Finished` を選ぶ前に取り出す。
// 停止の理由があれば保ち（不具合は記録に残す）、無ければ成功として返さずに不具合で止める。
#[test]
fn switch_after_the_last_task_takes_the_fault_before_choosing_the_result() {
    for reason in [Some(StopReason::Interrupted), None] {
        let (program, _main) = failing_call_program();
        let mut vm = start(&program, false);
        let stale = stale_slot(&mut vm);
        let mut services = io();
        let rt = services.runtime(ExecMode::Direct);
        let result = vm.heap.epoch(|ctx| {
            if let Some(old) = vm.state.tasks.entries[0].task.take() {
                ctx.discard(old);
            }
            vm.state.stopping.clone_from(&reason);
            let _ = ctx.load(&stale);
            ctx.discard(stale);
            switch(&program, &mut vm.state, ctx, rt)
        });
        assert!(result.is_ok(), "{result:?}");
        match &reason {
            Some(reason) => {
                assert_eq!(
                    vm.state.step,
                    Some(VmStep::Stopped(StopEnd {
                        reason: reason.clone(),
                        release_failures: vec![],
                    }))
                );
                assert_late_stale(&vm);
            }
            None => assert_stale(&stop_info(vm.state.step.clone().unwrap())),
        }
        assert!(vm.heap.take_fault().is_none());
    }
}

fn known_stop_end(main: ProtoIdx) -> VmStep {
    VmStep::Stopped(StopEnd {
        reason: StopReason::Error(StopInfo {
            stop: Stop::Internal("first failure".into()),
            at: Some(InstrRef { proto: main, pc: 0 }),
            frames: vec![benitoite_vm::vm::FrameRecord {
                proto: main,
                call_site: None,
                pc: 0,
            }],
            spawns: vec![],
            deadlock: vec![],
        }),
        release_failures: vec![release_failure("A")],
    })
}

// Vm::run は Stopped をそのまま返すので、命令ループの入口で確定済みの結果を与える。
// 古い参照は記録にだけ残し、MOVE の成功に従って次の CALL の回収点まで進む。
#[test]
fn stale_move_after_a_determined_stop_keeps_the_stop_and_continues_to_collection() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    let callee = b.proto("callee", 0, 1).unwrap();
    b.code(main).unwrap().op(Opcode::Move, 1, 0, 0);
    b.code(main).unwrap().abx(Opcode::Closure, 2, callee.0);
    b.code(main).unwrap().op(Opcode::Call, 3, 2, 0);
    finish_unit(&mut b, main);
    b.loadk(callee, 0, ConstDesc::Unit).unwrap();
    b.code(callee).unwrap().ret(0);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, true);
    plant_stale(&mut vm, 0, None);
    let known = known_stop_end(main);
    vm.state.step = Some(known.clone());
    let mut services = io();
    let exit = vm.heap.epoch(|ctx| {
        benitoite_vm::vm::dispatch::run_until_exit(
            &program,
            vm.config,
            &mut vm.state,
            ctx,
            services.runtime(ExecMode::Direct),
            None,
        )
    });
    assert_eq!(exit, LoopExit::Collect);
    assert_eq!(vm.state.frame().unwrap().pc, 2);
    assert_eq!(vm.state.step, Some(known));
    assert!(vm.state.stopping.is_none());
    assert_late_stale(&vm);
    assert!(vm.heap.take_fault().is_none());
}

// 停止の理由が確定したかは、理由が残っている間と、停止の結果を作った後だけ真である。
#[test]
fn stop_determined_holds_for_a_pending_reason_and_a_stopped_result_only() {
    let (program, main) = failing_call_program();
    let mut vm = start(&program, false);
    assert!(!vm.state.stop_determined());
    vm.state.stopping = Some(StopReason::Interrupted);
    assert!(vm.state.stop_determined());
    vm.state.stopping = None;
    vm.state.step = Some(known_stop_end(main));
    assert!(vm.state.stop_determined());
    vm.state.step = Some(VmStep::Finished(MainOutcome::Ok));
    assert!(!vm.state.stop_determined());
    vm.state.step = Some(VmStep::Requests(vec![]));
    assert!(!vm.state.stop_determined());
}

// 停止の結果を作った後の不具合: 理由・位置・枠・解放の失敗を含む結果の全体を保ち、不具合は記録に残す。
// 記録は最初の 16 件だけで、17 件目以降もヒープの不具合は取り出す。
#[test]
fn heap_faults_after_a_stopped_result_keep_the_whole_result_and_the_first_sixteen() {
    let (program, main) = failing_call_program();
    let mut vm = start(&program, false);
    let known = known_stop_end(main);
    vm.state.step = Some(known.clone());
    for i in 0..20 {
        vm.state.heap_fault(
            Stop::Internal(format!("{STALE}: synthetic {i}")),
            Some(InstrRef { proto: main, pc: i }),
        );
    }
    assert_eq!(vm.state.step, Some(known.clone()));
    assert!(vm.state.stopping.is_none());
    let late: Vec<_> = vm
        .state
        .scheduling
        .late_heap_faults
        .iter()
        .map(|stop| format!("{stop:?}"))
        .collect();
    let expected: Vec<_> = (0..16)
        .map(|i| format!("{:?}", Stop::Internal(format!("{STALE}: synthetic {i}"))))
        .collect();
    assert_eq!(late, expected);
    // 本物の古い参照の読み出しを、上限を越えた後も取り出す。
    let stale = stale_slot(&mut vm);
    for _ in 0..4 {
        vm.heap.epoch(|ctx| {
            let _ = ctx.load(&stale);
        });
        let fault = vm.heap.take_fault().expect("the read records a fault");
        assert!(
            !vm.state
                .heap_fault_after_epoch(Stop::Internal(fault.detail))
        );
        assert!(vm.heap.take_fault().is_none());
    }
    // 上限の後の不具合は、残した最初の 16 件のどれも置き換えない。
    let after: Vec<_> = vm
        .state
        .scheduling
        .late_heap_faults
        .iter()
        .map(|stop| format!("{stop:?}"))
        .collect();
    assert_eq!(after, expected);
    assert_eq!(vm.state.step, Some(known));
}

// 区間を閉じた直後の不具合: 確定した `Stopped` だけを保ち、`Requests`・`Finished`・結果なしは消して、不具合を
// 最初の理由にする。
#[test]
fn heap_fault_after_epoch_keeps_only_a_stopped_result() {
    let (program, main) = failing_call_program();
    for step in [
        Some(known_stop_end(main)),
        Some(VmStep::Requests(vec![])),
        Some(VmStep::Finished(MainOutcome::Ok)),
        None,
    ] {
        let mut vm = start(&program, false);
        vm.state.step.clone_from(&step);
        let stopped = matches!(step, Some(VmStep::Stopped(_)));
        let redo = vm
            .state
            .heap_fault_after_epoch(Stop::Internal(format!("{STALE}: after epoch")));
        assert_eq!(redo, !stopped, "{step:?}");
        if stopped {
            assert_eq!(vm.state.step, step);
            assert!(vm.state.stopping.is_none());
            assert_late_stale(&vm);
        } else {
            assert!(vm.state.step.is_none(), "{step:?}");
            match &vm.state.stopping {
                Some(StopReason::Error(info)) => assert_stale(info),
                other => panic!("expected the fault as the first reason: {other:?}"),
            }
        }
    }
}

// 要求の方式で要求を受けた後、要求を出したタスクの表の Slot が古くなる: 答える処理は引数を読めず、タスクを
// 失敗にする処理もタスクを読み直して二度目の古い参照を記録する。停止の理由は古い参照で、操作は一度も呼ばず、
// 待ち続けずに止まる。
#[test]
fn stale_requesting_task_entry_on_serve_stops_with_the_stale_reference() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    b.loadk(main, 0, ConstDesc::Str("text".into())).unwrap();
    output(&mut b, main, 0);
    finish_unit(&mut b, main);
    let program = b.finish(main).unwrap();
    reset_counts();
    let mut vm = start(&program, false);
    let mut services = io();
    services
        .rt
        .builtin_overrides
        .insert(write_line_id(&program), &counting_line::DECL);
    let VmStep::Requests(ids) = vm.run(services.runtime(ExecMode::Request)) else {
        panic!("expected the request")
    };
    stale_task_entry(&mut vm);
    let idles = no_idle(&mut services);
    vm.serve_request(&mut services.rt, ids[0]);
    // 答えた直後の最初の理由。`state.step` には、外へ返した要求の写しが次の実行まで残る。
    match (&vm.state.step, &vm.state.stopping) {
        (
            Some(VmStep::Stopped(StopEnd {
                reason: StopReason::Error(info),
                ..
            })),
            _,
        )
        | (None | Some(VmStep::Requests(_)), Some(StopReason::Error(info))) => assert_stale(info),
        other => panic!("expected the stale reference: {other:?}"),
    }
    let info = stop_info(run_mode(&mut vm, &mut services, ExecMode::Request));
    assert_stale(&info);
    assert_eq!(RAW_CALLS.with(std::cell::Cell::get), 0);
    assert_eq!(idles.get(), 0);
    assert!(vm.heap.take_fault().is_none());
}

const ASSERT_UNIT: &str = "@test\nfunction unitCase() -> Unit uses Assert.Check\n  Assert.notEqual(actual: (), expected: ())\nend function\n";

/// 検査の関数を始め、`Assert.notEqual` の IO の命令の位置へ進め、二つ目の引数を Unit、一つ目を古くする。
fn start_stale_assert<'p>(
    prepared: &'p super::runtime_assert::Prepared,
    stress: bool,
) -> (Vm<'p>, InstrRef) {
    let target = prepared.target("unitCase", MainKind::Unit);
    let mut vm = Vm::new(
        &prepared.program,
        VmConfig::default(),
        HeapConfig {
            stress,
            ..HeapConfig::default()
        },
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
    vm.start_test(target.proto, target.kind, target.assert)
        .unwrap();
    let code = &prepared.program.proto(target.proto).unwrap().code;
    let notequal =
        benitoite_core::builtin_catalog::lookup_builtin("Benitoite.Assert.notEqual").unwrap();
    let (pc, instr) = code
        .iter()
        .enumerate()
        .find(|(_, i)| {
            i.opcode() == Some(Opcode::Io)
                && prepared
                    .program
                    .builtin(BuiltinRefIdx(u32::from(i.b())))
                    .is_some_and(|r| r.id == notequal)
        })
        .unwrap();
    vm.state.frame_mut().unwrap().pc = u32::try_from(pc).unwrap();
    let first = usize::from(instr.c());
    vm.heap.epoch(|ctx| {
        ctx.store(
            &mut vm.state.segment_mut().unwrap().regs[first + 1],
            Value::Unit,
        );
    });
    plant_stale(&mut vm, first, None);
    (
        vm,
        InstrRef {
            proto: target.proto,
            pc: u32::try_from(pc).unwrap(),
        },
    )
}

// 検査の命令を古い値で通す: 古い値と Unit を比べる `Assert.notEqual` は検査の失敗になりうるが、検査の失敗の記録も
// 検査の失敗の理由も置かず、古い参照で、その命令の位置と枠で止まる。
#[test]
fn stale_assert_argument_stops_without_a_check_failure() {
    let prepared = super::runtime_assert::prepare(ASSERT_UNIT);
    let (mut vm, at) = start_stale_assert(&prepared, false);
    let mut services = io();
    let info = stop_info(run(&mut vm, &mut services));
    assert_stale(&info);
    // 検査の命令が最初に走る命令なので、`gc-stress` でも、その前の回収は無く、命令の中で古い値を読む。
    assert_eq!(info.at, Some(at), "{info:?}");
    assert_eq!(
        info.frames.iter().map(|f| f.proto).collect::<Vec<_>>(),
        vec![at.proto]
    );
    assert!(vm.take_check_failure().is_none());
    assert!(vm.heap.take_fault().is_none());
}

// 検査の命令の中の確かめ: 命令の後の確かめを通る前（遅い命令の振り分けを直接呼ぶ）に、古い参照の誤りを返し、
// 停止の理由も検査の失敗の記録も置かない。
#[test]
fn stale_assert_dispatch_returns_the_fault_before_setting_a_reason() {
    let prepared = super::runtime_assert::prepare(ASSERT_UNIT);
    let (mut vm, at) = start_stale_assert(&prepared, false);
    let mut services = io();
    let rt = services.runtime(ExecMode::Direct);
    let result = vm.heap.epoch(|ctx| {
        let mut cursor = Cursor::load(&prepared.program, vm.state.frame().unwrap(), None).unwrap();
        let instr = cursor.locals.code[usize::try_from(at.pc).unwrap()];
        handlers::dispatch(
            &prepared.program,
            vm.config,
            &mut vm.state,
            ctx,
            &mut cursor,
            instr,
            BuiltinServices { rt },
        )
        .map(|_| ())
    });
    match result {
        Err(Stop::Internal(detail)) => assert!(detail.starts_with(STALE), "{detail}"),
        other => panic!("expected a stale reference: {other:?}"),
    }
    assert!(vm.state.stopping.is_none());
    assert!(vm.take_check_failure().is_none());
    assert!(vm.heap.take_fault().is_none());
}

/// 外部の関数の中で、持たせた古い `Slot` を読んでから中断を返す差し替え。
#[derive(Debug)]
struct InterruptingHost(std::rc::Rc<std::cell::RefCell<Option<Slot>>>);
impl benitoite_vm::vm::external_host::ExternalHost for InterruptingHost {
    fn call<'e>(
        &mut self,
        _interrupt: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
        _table: &benitoite_core::bytecode::program::ExternalTable,
        _index: u32,
        ctx: &mut NoGcCtx<'e>,
        _args: &[Value<'e>],
    ) -> Result<Value<'e>, benitoite_vm::vm::external_host::ExternalFailure> {
        if let Some(stale) = self.0.borrow().as_ref() {
            let _ = ctx.load(stale);
        }
        Err(benitoite_vm::vm::external_host::ExternalFailure::Interrupted)
    }
}

// 外の関数の中で古い参照を読み、同時に中断を返す: 中断を停止の理由にする前に不具合を確かめるので、停止の理由は
// 古い参照で、位置は EXT の命令である。
#[test]
fn external_host_reading_a_stale_value_before_interrupting_stops_with_the_stale_reference() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    b.code(main).unwrap().op(Opcode::Ext, 1, 0, 0);
    finish_unit(&mut b, main);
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
    let held = std::rc::Rc::new(std::cell::RefCell::new(None));
    let mut vm = Vm::new(
        &program,
        VmConfig::default(),
        HeapConfig::default(),
        benitoite_std::builtins::funcs::PARTS,
        Some(Box::new(InterruptingHost(std::rc::Rc::clone(&held)))),
    );
    vm.start_main().unwrap();
    *held.borrow_mut() = Some(stale_slot(&mut vm));
    let mut services = io();
    let info = stop_info(run(&mut vm, &mut services));
    assert_stale(&info);
    assert_eq!(info.at, Some(InstrRef { proto: main, pc: 0 }), "{info:?}");
    assert!(vm.heap.take_fault().is_none());
    if let Some(stale) = held.borrow_mut().take() {
        vm.heap.epoch(|ctx| ctx.discard(stale));
    }
}

/// 引数を一つ取る操作を足す。
fn test_operation(b: &mut ProgramBuilder) -> OpIdx {
    let op = OpIdx(u32::try_from(b.program.ops.len()).unwrap());
    b.program
        .ops
        .push(benitoite_core::bytecode::program::OpInfo {
            name: "Test.ask".into(),
            effect: "Test".into(),
            arity: 1,
            builtin: None,
        });
    op
}

/// 操作 `op` の節を一つ持つハンドラを `owner` に置き、局所の番号を返す（節は継続を捕まえる）。
fn clause_handler(b: &mut ProgramBuilder, owner: ProtoIdx, op: OpIdx) -> u16 {
    let idx = benitoite_core::bytecode::program::HandlerIdx(
        u32::try_from(b.program.handlers.len()).unwrap(),
    );
    b.program
        .handlers
        .push(benitoite_core::bytecode::program::HandlerDesc {
            clauses: vec![benitoite_core::bytecode::program::ClauseDesc {
                op,
                tail_resumptive: false,
            }],
        });
    let p = &mut b.code(owner).unwrap().proto;
    let local = u16::try_from(p.handlers.len()).unwrap();
    p.handlers.push(idx);
    local
}

/// main は資源をレジスタ 5 から USE し、body を節 clause のハンドラの下で呼ぶ。body は IO を待ってから操作を
/// 呼ぶ（pc 2。引数はレジスタ 2）。clause は IO を待ってから継続を再開する（pc 2。値はレジスタ 2）。
fn handled_program() -> (CompiledProgram, ProtoIdx, ProtoIdx, ProtoIdx) {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    let body = b.proto("body", 0, 16).unwrap();
    let clause = b.proto("clause", 2, 16).unwrap();
    let op = test_operation(&mut b);
    b.loadk(body, 1, ConstDesc::Str("in body".into())).unwrap();
    output(&mut b, body, 1);
    b.code(body)
        .unwrap()
        .op(Opcode::Perform, 0, u16::try_from(op.0).unwrap(), 2);
    b.code(body).unwrap().ret(0);
    b.loadk(clause, 4, ConstDesc::Str("in clause".into()))
        .unwrap();
    output(&mut b, clause, 4);
    b.code(clause).unwrap().op(Opcode::Resume, 3, 1, 2);
    b.code(clause).unwrap().ret(3);
    let h = clause_handler(&mut b, main, op);
    b.code(main).unwrap().op(Opcode::Use, 5, 0, 0);
    b.code(main).unwrap().abx(Opcode::Closure, 0, body.0);
    b.code(main).unwrap().abx(Opcode::Closure, 1, clause.0);
    b.code(main).unwrap().op(Opcode::Handle, 2, 0, h);
    b.code(main).unwrap().ret(2);
    (b.finish(main).unwrap(), main, body, clause)
}

/// 要求の方式で走らせ、`n` 番目の要求に答えた後、待っているタスクの最上の枠（`top` であること）のレジスタ
/// `reg` を古くする。
fn run_staling_after_request(
    vm: &mut Vm<'_>,
    services: &mut TestIo,
    n: u32,
    top: ProtoIdx,
    reg: u32,
) -> VmStep {
    let mut served = 0;
    let step = loop {
        match vm.run(services.runtime(ExecMode::Request)) {
            VmStep::Requests(ids) => {
                for id in ids {
                    vm.serve_request(&mut services.rt, id);
                    served += 1;
                }
                if served == n {
                    let proto = vm.heap.epoch(|ctx| {
                        let stack = benitoite_vm::vm::dispatch::test_support::stack(&vm.state, ctx);
                        stack.segments.last().unwrap().calls.last().unwrap().proto
                    });
                    assert_eq!(proto, top);
                    plant_stale_in_waiting_top_frame(vm, reg);
                }
            }
            step @ (VmStep::Finished(_) | VmStep::Stopped(_)) => break step,
        }
    };
    assert!(served >= n);
    step
}

// 操作の引数が古い: 節の呼び出しを始めず（呼び出し元の区画を継続に移さず、節の枠を積まず）、この PERFORM で
// 止める。停止の記録は body の枠を含み、節の枠を含まない。main の資源は停止の手順が一度だけ解放する。
#[test]
fn stale_operation_argument_stops_before_the_clause_is_invoked() {
    let (program, main, body, _clause) = handled_program();
    let mut vm = start(&program, false);
    let events = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
    install_failing(&mut vm, 5, ResourceKind::FileReader, "A", &events);
    let mut services = io();
    let end = stop_end(run_staling_after_request(
        &mut vm,
        &mut services,
        1,
        body,
        2,
    ));
    assert_eq!(failure_reasons(&end), vec!["A"], "{end:?}");
    let info = stop_info(VmStep::Stopped(end));
    assert_stale(&info);
    assert_eq!(info.at, Some(InstrRef { proto: body, pc: 2 }), "{info:?}");
    assert_eq!(
        info.frames.iter().map(|f| f.proto).collect::<Vec<_>>(),
        vec![body, main],
        "{info:?}"
    );
    assert_eq!(
        services.take_output(),
        vec![(Stream::Stdout, b"in body\n".to_vec())]
    );
    assert_eq!(*events.lock().unwrap(), vec!["A"]);
    assert!(vm.heap.take_fault().is_none());
}

// 捕まえた継続を再開する値が古い: 継続を使用済みにせず、区画を戻さずに、この RESUME で止める。停止の記録は
// 節の枠と main だけを含み、継続の中の body を含まない（再開は継続を使用済みにする所と区画を戻す所の間で失敗
// しないので、body が無ければ継続は再開されていない）。main の資源は停止の手順が一度だけ解放する。
#[test]
fn stale_resume_value_of_a_captured_continuation_stops_before_resuming() {
    let (program, main, _body, clause) = handled_program();
    let mut vm = start(&program, false);
    let events = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
    install_failing(&mut vm, 5, ResourceKind::FileReader, "A", &events);
    let mut services = io();
    let end = stop_end(run_staling_after_request(
        &mut vm,
        &mut services,
        2,
        clause,
        2,
    ));
    assert_eq!(failure_reasons(&end), vec!["A"], "{end:?}");
    let info = stop_info(VmStep::Stopped(end));
    assert_stale(&info);
    assert_eq!(
        info.at,
        Some(InstrRef {
            proto: clause,
            pc: 2
        }),
        "{info:?}"
    );
    assert_eq!(
        info.frames.iter().map(|f| f.proto).collect::<Vec<_>>(),
        vec![clause, main],
        "{info:?}"
    );
    assert_eq!(
        services.take_output(),
        vec![
            (Stream::Stdout, b"in body\n".to_vec()),
            (Stream::Stdout, b"in clause\n".to_vec())
        ]
    );
    assert_eq!(*events.lock().unwrap(), vec!["A"]);
    assert!(vm.heap.take_fault().is_none());
}

// 直接の継続（引き継いだハンドラの節）を再開する値が古い: 遅い命令の振り分けを直接呼ぶ。結果のレジスタに書かず、
// 継続も直接のまま、古い参照の誤りを返す。
#[test]
fn stale_resume_value_of_a_direct_continuation_writes_nothing() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    b.code(main).unwrap().op(Opcode::Resume, 3, 1, 2);
    finish_unit(&mut b, main);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, false);
    let cont = vm.heap.epoch(|ctx| {
        let cont = ctx.alloc_host(benitoite_vm::vm::handler::ContState::Direct);
        let regs = &mut vm.state.segment_mut().unwrap().regs;
        ctx.store(&mut regs[1], cont);
        ctx.store(&mut regs[3], Value::Int(123));
        ctx.new_slot(cont)
    });
    plant_stale(&mut vm, 2, None);
    let mut services = io();
    let rt = services.runtime(ExecMode::Direct);
    let (result, reg, direct) = vm.heap.epoch(|ctx| {
        let mut cursor = Cursor::load(&program, vm.state.frame().unwrap(), None).unwrap();
        let instr = cursor.locals.code[0];
        let result = handlers::dispatch(
            &program,
            vm.config,
            &mut vm.state,
            ctx,
            &mut cursor,
            instr,
            BuiltinServices { rt },
        )
        .map(|_| ());
        let reg = format!("{:?}", ctx.load(&vm.state.segment().unwrap().regs[3]));
        let direct = matches!(
            ctx.host::<benitoite_vm::vm::handler::ContState>(ctx.load(&cont)),
            Some(benitoite_vm::vm::handler::ContState::Direct)
        );
        ctx.discard(cont);
        (result, reg, direct)
    });
    match result {
        Err(Stop::Internal(detail)) => assert!(detail.starts_with(STALE), "{detail}"),
        other => panic!("expected a stale reference: {other:?}"),
    }
    assert_eq!(reg, "Int(123)");
    assert!(direct);
    assert!(vm.state.stopping.is_none());
    assert!(vm.heap.take_fault().is_none());
}

// 停止の手順から戻るとき、`Stopped` 以外の結果（`Requests`・`Finished`）が残り、切り替えも無い: 進んだとは
// 見ず、最初の理由を保って止める。`Stopped` はそのまま返す。
#[test]
fn stop_return_with_a_result_other_than_stopped_stops_with_the_first_reason() {
    let (program, main) = failing_call_program();
    for step in [
        VmStep::Requests(vec![]),
        VmStep::Finished(MainOutcome::Ok),
        known_stop_end(main),
    ] {
        let mut vm = start(&program, false);
        let stopped = matches!(step, VmStep::Stopped(_));
        vm.state.step = Some(step.clone());
        if !stopped {
            let info = vm.state.stop_info(
                Stop::Internal("first failure".into()),
                Some(InstrRef { proto: main, pc: 0 }),
            );
            vm.state.stopping = Some(StopReason::Error(info));
        }
        let exit = vm
            .heap
            .epoch(|ctx| benitoite_vm::vm::dispatch::unwinding::stop_return(&mut vm.state, ctx));
        assert_eq!(exit, LoopExit::Return);
        if stopped {
            assert_eq!(vm.state.step, Some(step));
            assert!(vm.state.scheduling.stop_error.is_none());
            continue;
        }
        let info = stop_info(vm.state.step.clone().expect("the stop must be decided"));
        assert_first_reason(&info, "first failure");
        assert_eq!(
            vm.state.scheduling.stop_error,
            Some(Stop::Internal(
                "stop procedure returned without progress".into()
            )),
            "{step:?}"
        );
        assert!(vm.state.stopping.is_none());
        assert_tasks_released(&vm);
    }
}

/// 外へ返す要求が無くても、待たせる位置ごとに空の一覧を返す差し替えの部品。`limit` 回を越えると何もしない
/// （試験が終わらなくならないための限り）。
#[derive(Debug)]
struct EmptyReturns {
    calls: std::rc::Rc<std::cell::Cell<u32>>,
    limit: u32,
}
impl benitoite_vm::runtime::io::Dispatcher for EmptyReturns {
    fn on_wait_point(
        &mut self,
        _queue: &mut benitoite_vm::runtime::io::DispatchQueue,
        _at: WaitPoint,
    ) -> DispatchAction {
        self.calls.set(self.calls.get() + 1);
        if self.calls.get() <= self.limit {
            DispatchAction::ReturnToExecutor(vec![])
        } else {
            DispatchAction::Nothing
        }
    }
}

// 差し替えた部品が、停止の手順の間も空の要求の一覧を返し続ける: 停止の手順は要求を作らず、同じ境界を繰り返さずに
// 止まる（部品を尋ねる回数は限りに届かない）。
#[test]
fn stop_with_a_dispatcher_returning_empty_lists_ends_without_new_requests() {
    const LIMIT: u32 = 64;
    let (program, main) = failing_call_program();
    let mut vm = start(&program, false);
    let mut services = io();
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    services.rt.dispatcher = Box::new(EmptyReturns {
        calls: std::rc::Rc::clone(&calls),
        limit: LIMIT,
    });
    let mut runs = 0;
    let step = loop {
        runs += 1;
        assert!(runs <= 8, "the executor kept receiving requests");
        match vm.run(&mut services.rt) {
            VmStep::Requests(ids) => assert!(ids.is_empty(), "{ids:?}"),
            step @ (VmStep::Finished(_) | VmStep::Stopped(_)) => break step,
        }
    };
    let info = stop_info(step);
    assert_eq!(info.at, Some(InstrRef { proto: main, pc: 0 }), "{info:?}");
    assert!(calls.get() < LIMIT, "{}", calls.get());
    assert_tasks_released(&vm);
}

// 要求の方式の `Process.exit` に答えると停止を始める。始めた時点で、前に外へ返した要求の写し（`state.step`）を
// 消し、要求の列にも答えを待つ要求を残さない（次の実行を待たずに確かめる）。
#[test]
fn serving_an_exit_request_clears_the_returned_requests_when_the_stop_begins() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 4).unwrap();
    let exit = b
        .named_builtin("Benitoite.IO.Process.exit", 1, Capability::Io, None)
        .unwrap();
    b.loadk(main, 0, ConstDesc::Int(1)).unwrap();
    b.code(main)
        .unwrap()
        .op(Opcode::Io, 3, u16::try_from(exit.0).unwrap(), 0);
    b.code(main).unwrap().ret(3);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, false);
    let mut services = io();
    let VmStep::Requests(ids) = vm.run(services.runtime(ExecMode::Request)) else {
        panic!("expected the exit request")
    };
    assert!(matches!(vm.state.step, Some(VmStep::Requests(_))));
    vm.serve_request(&mut services.rt, ids[0]);
    assert!(
        matches!(vm.state.stopping, Some(StopReason::Exit { .. })),
        "{:?}",
        vm.state.stopping
    );
    assert!(vm.state.scheduling.stopping);
    assert!(vm.state.step.is_none(), "{:?}", vm.state.step);
    assert!(!services.rt.queue.has_outstanding());
    let step = vm.run(services.runtime(ExecMode::Request));
    assert!(
        matches!(
            step,
            VmStep::Stopped(StopEnd {
                reason: StopReason::Exit { .. },
                ..
            })
        ),
        "{step:?}"
    );
}

// 停止の理由が確定した後に、外へ返す前の要求が残る（停止の始めを通らない経路を、境界の差し込みで作る）:
// `run_epoch` は要求を返さず、停止の手順を続けて、その理由で止まる。
#[test]
fn requests_left_after_the_stop_is_determined_are_never_returned() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 16).unwrap();
    finish_unit(&mut b, main);
    let program = b.finish(main).unwrap();
    let mut vm = start(&program, false);
    vm.state.scheduling.switch = Some(Switch::Yield);
    let mut planted = false;
    vm.state.scheduling.test_boundary = Some(Box::new(move |state, _ctx| {
        if !planted {
            planted = true;
            state.stopping = Some(StopReason::Interrupted);
            state.step = Some(VmStep::Requests(vec![]));
        }
        Ok(())
    }));
    let mut services = io();
    let step = run(&mut vm, &mut services);
    assert!(
        matches!(
            step,
            VmStep::Stopped(StopEnd {
                reason: StopReason::Interrupted,
                ..
            })
        ),
        "{step:?}"
    );
    assert_tasks_released(&vm);
    assert!(vm.heap.take_fault().is_none());
}
