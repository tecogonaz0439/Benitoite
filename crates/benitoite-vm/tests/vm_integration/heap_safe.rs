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
        _ctx: &NoGcCtx<'e>,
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
