use super::prelude::*;
use benitoite_core::bytecode::asm::ProgramBuilder;
use benitoite_vm::runtime::heap::HeapConfig;
use benitoite_vm::runtime::io::services::RunInput;
use benitoite_vm::vm::Vm;
use benitoite_vm::vm::dispatch::test_support::TestIo;

benitoite_vm::builtin! {
    /// 読み込んだ幅付き定数を、型付きの IO の入口で観察する。
    name = "Test.observeWidths",
    io fn observe_widths(ctx, values: Value<'e>) -> benitoite_vm::vm::builtin_iface::IoReply<'e> {
        assert_eq!(ctx.field(values, 0).and_then(Value::as_int8), Some(i8::MIN));
        assert_eq!(ctx.field(values, 1).and_then(Value::as_int16), Some(i16::MIN));
        assert_eq!(ctx.field(values, 2).and_then(Value::as_int32), Some(i32::MIN));
        assert_eq!(ctx.field(values, 3).and_then(Value::as_uint16), Some(u16::MAX));
        assert_eq!(ctx.field(values, 4).and_then(Value::as_uint32), Some(u32::MAX));
        assert_eq!(ctx.field(values, 5).and_then(Value::as_uint64), Some(u64::MAX));
        assert_eq!(ctx.field(values, 6).and_then(Value::as_float32).map(f32::to_bits), Some(0x8000_0000));
        Ok(benitoite_vm::vm::builtin_iface::IoReply::Done(Value::Unit))
    }
}

// 作成時の関門: 定数の読み込みからレジスタ・IO の型付きの引数まで、幅とビットを保つ。
// コード生成の定数表と引数の変換だけの試験は、VM が別の即値として読む退行を捕まえない。
// 外への IO の観察だけを置き換え、本番の命令と読み込みを使う。
#[test]
fn width_constants_preserve_fields_through_vm_io() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 8).unwrap();
    let reference = b
        .named_builtin("Benitoite.IO.Console.writeLine", 1, Capability::Io, None)
        .unwrap();
    for (i, desc) in [
        ConstDesc::Int8(i8::MIN),
        ConstDesc::Int16(i16::MIN),
        ConstDesc::Int32(i32::MIN),
        ConstDesc::UInt16(u16::MAX),
        ConstDesc::UInt32(u32::MAX),
        ConstDesc::UInt64(u64::MAX),
        ConstDesc::Float32(-0.0),
    ]
    .into_iter()
    .enumerate()
    {
        b.loadk(main, u16::try_from(i).unwrap(), desc).unwrap();
    }
    let ctor = b.ctor("Widths", "Widths", 0, 7).unwrap();
    b.code(main)
        .unwrap()
        .op(Opcode::Con, 0, u16::try_from(ctor.0).unwrap(), 0);
    b.code(main)
        .unwrap()
        .op(Opcode::Io, 7, u16::try_from(reference.0).unwrap(), 0);
    b.code(main).unwrap().ret(7);
    let p = b.finish(main).unwrap();
    assert_eq!(benitoite_core::bytecode::verify::verify(&p), Ok(()));
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let mut vm = Vm::new(
            &p,
            VmConfig::default(),
            HeapConfig {
                stress: true,
                ..HeapConfig::default()
            },
            benitoite_std::builtins::funcs::PARTS,
            None,
        );
        vm.start_main().unwrap();
        let mut io = TestIo::new(RunInput {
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
        });
        io.rt
            .builtin_overrides
            .insert(p.builtin(reference).unwrap().id, &observe_widths::DECL);
        loop {
            match vm.run(io.runtime(mode)) {
                VmStep::Requests(ids) => {
                    for id in ids {
                        vm.serve_request(&mut io.rt, id);
                    }
                }
                VmStep::Finished(MainOutcome::Ok) => break,
                other @ (VmStep::Finished(_) | VmStep::Stopped(_)) => panic!("{other:?}"),
            }
        }
        assert!(vm.heap.take_fault().is_none());
    }
}

// Process.exit と同じ終了の応答を返すテスト用の組み込み宣言。
benitoite_vm::vm::builtin_iface::builtin! {
    /// 止める手順へ終了状態を引き渡す受け入れテスト用の宣言。
    name = "R09.exit",
    io fn exit(ctx, _status: i64) -> benitoite_vm::vm::builtin_iface::IoReply<'e> {
        let _ = ctx;
        Ok(benitoite_vm::vm::builtin_iface::IoReply::Exit(benitoite_vm::vm::builtin_iface::ExitStatus(17)))
    }
}

// 関門: 宣言の引数がスタック上の保存領域に収まる契約を守る。
// 一覧の複写ではなく、本番の登録の表を上限に照らす。範囲を超えても VM は Vec に退避する。
#[test]
fn registered_builtin_arguments_fit_inline_operands() {
    for decl in benitoite_std::builtins::funcs::PARTS
        .iter()
        .flat_map(|part| part.iter())
    {
        assert!(usize::from(decl.arity) <= INLINE_OPERANDS, "{}", decl.name);
    }
}

#[test]
fn builtin_exit_finishes_the_stop_procedure_with_its_status() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 2).unwrap();
    let exit_ref = b
        .named_builtin("Benitoite.IO.Process.exit", 1, Capability::Io, None)
        .unwrap();
    b.loadk(main, 0, ConstDesc::Int(17)).unwrap();
    b.code(main)
        .unwrap()
        .op(Opcode::Io, 1, u16::try_from(exit_ref.0).unwrap(), 0);
    b.code(main).unwrap().ret(1);
    let p = b.finish(main).unwrap();
    let mut vm = Vm::new(
        &p,
        VmConfig::default(),
        HeapConfig {
            stress: true,
            ..HeapConfig::default()
        },
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
    vm.start_main().unwrap();
    let mut services = TestIo::new(RunInput {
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
    });
    services
        .rt
        .builtin_overrides
        .insert(p.builtin(exit_ref).unwrap().id, &exit::DECL);
    assert_eq!(
        vm.run(services.runtime(ExecMode::Direct)),
        VmStep::Stopped(StopEnd {
            reason: StopReason::Exit {
                code: 17,
                die_failure: None
            },
            release_failures: vec![]
        })
    );
    assert!(vm.state.stack.segments.is_empty());
    assert!(services.take_output().is_empty());
    vm.heap.collect(&vm.state);
    assert!(vm.heap.object_ids().is_empty());
    assert!(vm.heap.take_fault().is_none());
}
