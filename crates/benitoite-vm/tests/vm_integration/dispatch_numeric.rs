// 関門: 命令の振り分け、被演算子の読み出し、停止位置、回収後の結果と定数の共有を守る。
// base と組み込みの本体のテストは VM のレジスタや安全点を通らない。
// 本番の API を増やさず、バイトコードの組み立てから VM の結果まで確かめる。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
use super::prelude::*;
use benitoite_core::base::decimal::MAX_MANTISSA;
use benitoite_core::builtin_catalog::Capability;
use benitoite_core::builtin_catalog::table::tags;
use benitoite_core::bytecode::asm::ProgramBuilder;
use benitoite_core::bytecode::instr::Opcode;
use benitoite_core::bytecode::program::{CompiledProgram, ConstDesc, MainKind, ProtoIdx};
use benitoite_vm::runtime::RuntimeError;
use benitoite_vm::runtime::heap::HeapConfig;
use benitoite_vm::runtime::io::services::RunInput;
use benitoite_vm::vm::dispatch::test_support::{TestIo, constant};
use benitoite_vm::vm::{
    ExecMode, InstrRef, MainOutcome, StopEnd, StopReason, Vm, VmConfig, VmStep,
};

fn desc(text: &str) -> ConstDesc {
    let (text, negative) = text.strip_prefix('-').map_or((text, false), |s| (s, true));
    let d = Decimal::parse_literal(text).unwrap();
    ConstDesc::Decimal {
        mantissa: if negative {
            -d.mantissa()
        } else {
            d.mantissa()
        },
        scale: d.scale(),
    }
}

fn finish(b: &mut ProgramBuilder, main: ProtoIdx, reg: u16, conversion: &str) {
    let reference = b
        .named_builtin(conversion, 1, Capability::Pure, None)
        .unwrap();
    b.code(main)
        .unwrap()
        .op(Opcode::Prim, reg, u16::try_from(reference.0).unwrap(), reg);
    b.program.main_kind = MainKind::Result;
    let ctor = b.ctor("Result", "Error", tags::RESULT_ERROR, 1).unwrap();
    b.code(main)
        .unwrap()
        .op(Opcode::Con, reg, u16::try_from(ctor.0).unwrap(), reg);
    b.code(main).unwrap().ret(reg);
}

fn run(program: &CompiledProgram, stress: bool) -> VmStep {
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
    vm.start_main().unwrap();
    let step = vm.run(io.runtime(ExecMode::Direct));
    assert!(vm.heap.take_fault().is_none());
    step
}

fn operation(
    opcode: Opcode,
    a: ConstDesc,
    b: ConstDesc,
    conversion: &str,
    builtin: Option<&str>,
) -> CompiledProgram {
    let mut builder = ProgramBuilder::new();
    let main = builder.proto("main", 0, 4).unwrap();
    builder.loadk(main, 0, a).unwrap();
    builder.loadk(main, 1, b).unwrap();
    if let Some(name) = builtin {
        let reference = builder
            .named_builtin(name, 2, Capability::Pure, None)
            .unwrap();
        builder
            .code(main)
            .unwrap()
            .op(Opcode::Prim, 2, u16::try_from(reference.0).unwrap(), 0);
    } else {
        builder.code(main).unwrap().op(opcode, 2, 0, 1);
    }
    // 確保した結果の後に安全点を通し、回収後に変換へ渡す（設計書 02-09「Memory management」）。
    let target = builder.code(main).unwrap().label("after_numeric").unwrap();
    builder.code(main).unwrap().jmp(target);
    builder.code(main).unwrap().place(target).unwrap();
    finish(&mut builder, main, 2, conversion);
    builder.finish(main).unwrap()
}

#[test]
fn decimal_and_byte_instructions_produce_language_results_after_collection() {
    for (opcode, a, b, expected) in [
        (Opcode::AddD, "1.20", "2.0", "3.20"),
        (Opcode::SubD, "1.20", "2.0", "-0.80"),
        (Opcode::MulD, "1.20", "2.0", "2.400"),
        (Opcode::DivD, "1.20", "2.0", "0.6"),
        (Opcode::NegD, "1.20", "0", "-1.20"),
        (Opcode::EqD, "1.0", "1.00", "true"),
        (Opcode::EqD, "1", "2", "false"),
        (Opcode::LtD, "-1", "1", "true"),
        (Opcode::LtD, "1.0", "1.00", "false"),
        (Opcode::LtD, "2", "1", "false"),
        (Opcode::LeD, "-1", "1", "true"),
        (Opcode::LeD, "1.0", "1.00", "true"),
        (Opcode::LeD, "2", "1", "false"),
    ] {
        let comparison = matches!(opcode, Opcode::EqD | Opcode::LtD | Opcode::LeD);
        let program = operation(
            opcode,
            desc(a),
            desc(b),
            if comparison {
                "%Boolean.toString"
            } else {
                "Decimal.toString"
            },
            None,
        );
        for stress in [false, true] {
            assert_eq!(
                run(&program, stress),
                VmStep::Finished(MainOutcome::Error(expected.into())),
                "{opcode:?}"
            );
        }
    }
    for opcode in [Opcode::EqBt, Opcode::LtBt, Opcode::LeBt] {
        for (a, b) in [(0, 255), (255, 255), (255, 0)] {
            let expected = if opcode == Opcode::EqBt {
                a == b
            } else if opcode == Opcode::LtBt {
                a < b
            } else {
                a <= b
            };
            let p = operation(
                opcode,
                ConstDesc::Byte(a),
                ConstDesc::Byte(b),
                "%Boolean.toString",
                None,
            );
            assert_eq!(
                run(&p, true),
                VmStep::Finished(MainOutcome::Error(expected.to_string()))
            );
        }
    }
    // 同じレジスタを二度読む前に結果を書き、被演算子を壊す誤りを捕まえる。
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 2).unwrap();
    b.loadk(main, 0, desc("1.50")).unwrap();
    b.code(main).unwrap().op(Opcode::AddD, 0, 0, 0);
    b.code(main).unwrap().op(Opcode::NegD, 0, 0, 0);
    finish(&mut b, main, 0, "Decimal.toString");
    assert_eq!(
        run(&b.finish(main).unwrap(), true),
        VmStep::Finished(MainOutcome::Error("-3.00".into()))
    );
}

#[test]
fn numeric_errors_stop_at_the_faulting_instruction_and_match_builtins() {
    let max = MAX_MANTISSA.to_string();
    for (opcode, name, b, reason) in [
        (
            Opcode::AddD,
            "%Decimal.add",
            "1",
            RuntimeError::DecimalOverflow,
        ),
        (
            Opcode::SubD,
            "%Decimal.subtract",
            "-1",
            RuntimeError::DecimalOverflow,
        ),
        (
            Opcode::MulD,
            "%Decimal.multiply",
            "2",
            RuntimeError::DecimalOverflow,
        ),
        (
            Opcode::DivD,
            "%Decimal.divide",
            "0.1",
            RuntimeError::DecimalOverflow,
        ),
        (
            Opcode::DivD,
            "%Decimal.divide",
            "0.0",
            RuntimeError::DivisionByZero,
        ),
    ] {
        for builtin in [None, Some(name)] {
            let p = operation(opcode, desc(&max), desc(b), "Decimal.toString", builtin);
            for stress in [false, true] {
                let VmStep::Stopped(StopEnd {
                    reason: StopReason::Error(info),
                    release_failures,
                }) = run(&p, stress)
                else {
                    panic!("expected stop");
                };
                assert!(release_failures.is_empty());
                assert_eq!(info.stop, Stop::Runtime(reason.clone()));
                assert_eq!(
                    info.at,
                    Some(InstrRef {
                        proto: p.main.unwrap(),
                        pc: 2
                    })
                );
            }
        }
    }
    for builtin in [None, Some("%Decimal.add")] {
        let p = operation(
            Opcode::AddD,
            desc("1.20"),
            desc("2.0"),
            "Decimal.toString",
            builtin,
        );
        assert_eq!(
            run(&p, true),
            VmStep::Finished(MainOutcome::Error("3.20".into()))
        );
    }
    for opcode in [
        Opcode::AddD,
        Opcode::SubD,
        Opcode::MulD,
        Opcode::DivD,
        Opcode::NegD,
        Opcode::EqD,
        Opcode::LtD,
        Opcode::LeD,
        Opcode::EqBt,
        Opcode::LtBt,
        Opcode::LeBt,
    ] {
        let p = operation(
            opcode,
            ConstDesc::Int(1),
            ConstDesc::Int(1),
            "Decimal.toString",
            None,
        );
        let VmStep::Stopped(StopEnd {
            reason: StopReason::Error(info),
            ..
        }) = run(&p, true)
        else {
            panic!("expected internal stop");
        };
        assert!(matches!(info.stop, Stop::Internal(_)));
        assert_eq!(
            info.at,
            Some(InstrRef {
                proto: p.main.unwrap(),
                pc: 2
            })
        );
    }
}

#[test]
fn decimal_constant_is_cached_across_collection_and_invalid_descriptions_stop() {
    let mut b = ProgramBuilder::new();
    let main = b.proto("main", 0, 4).unwrap();
    let decimal = b.constant(desc("1.00")).unwrap();
    b.loadk_ref(main, 0, decimal).unwrap();
    let target = b.code(main).unwrap().label("second_load").unwrap();
    b.code(main).unwrap().jmp(target);
    b.code(main).unwrap().place(target).unwrap();
    b.loadk_ref(main, 1, decimal).unwrap();
    b.loadk(main, 2, ConstDesc::Str("waiting".into())).unwrap();
    let output = b
        .named_builtin("Benitoite.IO.Console.writeLine", 1, Capability::Io, None)
        .unwrap();
    b.code(main)
        .unwrap()
        .op(Opcode::Io, 3, u16::try_from(output.0).unwrap(), 2);
    b.code(main).unwrap().op(Opcode::EqD, 2, 0, 1);
    finish(&mut b, main, 2, "%Boolean.toString");
    let program = b.finish(main).unwrap();
    let mut vm = Vm::new(
        &program,
        VmConfig::default(),
        HeapConfig {
            stress: true,
            ..HeapConfig::default()
        },
        benitoite_std::builtins::funcs::PARTS,
        None,
    );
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
    vm.start_main().unwrap();
    let VmStep::Requests(ids) = vm.run(io.runtime(ExecMode::Request)) else {
        panic!("expected waiting IO");
    };
    let identity = vm
        .heap
        .epoch(|ctx| ctx.object_id(constant(&vm.state, ctx, decimal)).unwrap());
    // レジスタも根なので、ここでは回収後もキャッシュと同じ対象であることを確かめる。
    // キャッシュだけを根にした回収は heap_constants_keep_identity_when_only_the_cache_roots_them が確かめる。
    vm.heap.collect(&vm.state);
    assert!(vm.heap.object_ids().contains(&identity));
    vm.heap.epoch(|ctx| {
        let regs = &benitoite_vm::vm::dispatch::test_support::stack(&vm.state, ctx)
            .segments
            .last()
            .unwrap()
            .regs;
        assert!(ctx.same_object(ctx.load(&regs[0]), ctx.load(&regs[1])));
        assert!(ctx.same_object(ctx.load(&regs[0]), constant(&vm.state, ctx, decimal)));
        assert_eq!(ctx.decimal(ctx.load(&regs[0])).unwrap().to_text(), "1.00");
    });
    for id in ids {
        vm.serve_request(&mut io.rt, id);
    }
    assert_eq!(
        vm.run(io.runtime(ExecMode::Request)),
        VmStep::Finished(MainOutcome::Error("true".into()))
    );
    assert!(vm.heap.take_fault().is_none());
    for (mantissa, scale) in [(MAX_MANTISSA + 1, 0), (0, 29)] {
        let mut b = ProgramBuilder::new();
        let main = b.proto("main", 0, 2).unwrap();
        b.loadk(main, 0, ConstDesc::Decimal { mantissa, scale })
            .unwrap();
        finish(&mut b, main, 0, "Decimal.toString");
        let p = b.finish(main).unwrap();
        let VmStep::Stopped(StopEnd {
            reason: StopReason::Error(info),
            ..
        }) = run(&p, true)
        else {
            panic!("expected internal stop");
        };
        assert!(matches!(info.stop, Stop::Internal(_)));
        assert_eq!(
            info.at,
            Some(InstrRef {
                proto: p.main.unwrap(),
                pc: 0
            })
        );
    }
}
