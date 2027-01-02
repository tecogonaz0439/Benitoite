#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use benitoite_core::diag::DiagCode;
use benitoite_core::external_decl::ExternalRoute;
use benitoite_core::pipeline::{self, CheckOptions};
use benitoite_vm::vm::external_host::ExternalFailure;
use benitoite_wasmhost::external::WasmChecker;
use std::sync::Arc;

fn codes(result: &pipeline::CheckResult) -> Vec<DiagCode> {
    result.diagnostics.iter().filter_map(|d| d.code).collect()
}

const ADD: &str = r#"(component
  (core module $m
    (func (export "add") (param i64 i64) (result i64)
      local.get 0
      local.get 1
      i64.add))
  (core instance $i (instantiate $m))
  (func (export "add") (param "a" s64) (param "b" s64) (result s64)
    (canon lift (core func $i "add")))
)"#;

fn check(source: &str, bytes: &[u8]) -> pipeline::CheckResult {
    pipeline::check_files_with_externals(
        &[("main.bnt", source.as_bytes()), ("wasm/x.wasm", bytes)],
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
        &WasmChecker,
    )
}

fn map_program(source: &str, wat: &str) -> benitoite_core::bytecode::program::CompiledProgram {
    let bytes = wat::parse_str(wat).unwrap();
    let result = check(source, &bytes);
    assert_eq!(result.error_count(), 0, "{:?}", result.diagnostics);
    let checked = result.program.unwrap();
    let core = pipeline::desugar_checked(&checked).unwrap();
    pipeline::compile(&core, Arc::clone(&result.sources), &checked.types.narrowed).unwrap()
}

fn test_input() -> benitoite_vm::runtime::io::services::RunInput {
    benitoite_vm::runtime::io::services::RunInput {
        path_env: benitoite_core::types::scope::expr::PathEnv::new(
            benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
            benitoite_core::types::scope::Path::parse("/work").unwrap(),
            None,
            None,
            None,
            None,
        )
        .unwrap(),
        arguments: vec![],
        working_directory: "/work".into(),
        script_directory: "/scripts".into(),
    }
}

// 関門: Benitoite の名前から宣言位置へ写し、異なる WIT 名には位置で渡す。
// 宣言だけの照合や ABI の単体検査では、CallPlan・コード生成を通る並べ替えを捕まえない。
#[test]
fn named_external_calls_keep_positions_independent_of_wit_names() {
    use benitoite_vm::runtime::heap::HeapConfig;
    use benitoite_vm::runtime::io::services::RunInput;
    use benitoite_vm::runtime::run::{
        self, EndKind, NoInterrupt, OutputTarget, RunEnv, StdinSource,
    };
    use benitoite_vm::vm::{ExecMode, VmConfig};
    use std::sync::Mutex;

    let component = ADD.replace("i64.add", "i64.sub");
    let declaration = "@external(\"wasm\", \"wasm/x.wasm\", \"add\")\nfunction externalFn(left: Integer, right: Integer) -> Integer\n";
    let source = format!(
        r#"
import Benitoite.Unofficial.IO.Console
{declaration}
function main() -> Unit uses Console.Write
 bind direct <- externalFn(right: 2, left: 17)
 bind action: function(left: Integer, right: Integer) -> Integer <- externalFn
 bind viaValue <- action(right: 2, left: 17)
 bind partial <- externalFn(right: _, left: 17)
 bind viaPartial <- partial(right: 2)
 bind piped <- 17 |> externalFn(right: 2)
 Console.writeLine(text: Integer.toString(n: direct + viaValue + viaPartial + piped))
end function
"#
    );
    let program = map_program(&source, &component);
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let stdout = Arc::new(Mutex::new(Vec::new()));
        let stderr = Arc::new(Mutex::new(Vec::new()));
        let result = run::run_program(
            &program,
            RunEnv {
                builtins: benitoite_std::builtins::funcs::PARTS,
                externals: Some(Box::new(benitoite_wasmhost::external::WasmHost::default())),
                input: RunInput {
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
                },
                stdin: StdinSource::Bytes(vec![]),
                stdout: OutputTarget::Capture(Arc::clone(&stdout)),
                stderr: OutputTarget::Capture(Arc::clone(&stderr)),
                interrupt: Box::new(NoInterrupt),
                parts: None,
                http_proxy: None,
                mode,
                vm: VmConfig::default(),
                heap: HeapConfig::default(),
                dev_panic_after_first_write: false,
                profiler: None,
            },
        );
        assert_eq!(result.end, EndKind::Returned, "{result:?}");
        assert_eq!(result.exit_code, 0, "{result:?}");
        assert!(result.main_error.is_none(), "{result:?}");
        assert!(result.reports.is_empty(), "{result:?}");
        assert_eq!(*stdout.lock().unwrap(), b"60\n");
        assert!(stderr.lock().unwrap().is_empty());
    }
    let bad = format!(
        "{declaration}\nfunction main() -> Unit\n bind value <- externalFn(a: 17, right: 2)\n ()\nend function"
    );
    let result = check(&bad, &wat::parse_str(&component).unwrap());
    assert_eq!(codes(&result), [DiagCode::E0451]);
}

#[test]
fn refinement_is_checked_on_every_route() {
    // 関門: 成功の共有出口が、補助の早期 return と状態付きの受信も検査する。
    // 計画の保存の試験では、呼び出しの分岐が検査を迂回する退行を捕まえない。
    use benitoite_vm::runtime::heap::{Heap, HeapConfig, Value};
    use benitoite_vm::runtime::{RuntimeError, Stop};
    use benitoite_wasmhost::external::runtime::{ExternalRuntime, call};
    use benitoite_wasmhost::external::stats::{Collector, ExecutionOptions};
    let four = ADD
        .replace("(param i64 i64)", "(param i64 i64 i64 i64)")
        .replace(
            "(param \"b\" s64)",
            "(param \"b\" s64) (param \"c\" s64) (param \"d\" s64)",
        );
    for route in ["typed", "dynamic", "stateful", "adapter"] {
        // Lean: externalCheckedOutcome。全経路で同じ整数 -1 を受信し、真偽を両方確かめる。
        for succeeds in [true, false] {
            let predicate = if succeeds { "x < 0" } else { "0 < x" };
            let (source, bytes) = if route == "stateful" {
                (
                    format!(
                        r#"@external("wasm", "wasm/x.wasm", "bnt:test/counter@0.1.0#cell")
 type Cell
 @external("wasm", "wasm/x.wasm", "bnt:test/counter@0.1.0#[constructor]cell")
 function newCell(start: Integer) -> Cell uses State
 @external("wasm", "wasm/x.wasm", "bnt:test/counter@0.1.0#[method]cell.get")
 function receive(self: Cell) -> refinement(x: Integer) where {predicate} uses State
 function main() -> Unit uses State
   bind cell <- newCell(-1)
   bind _ <- receive(cell)
   ()
 end function
 "#
                    ),
                    include_bytes!("../../benitoite-cli/testdata/external/resource/x.wasm")
                        .to_vec(),
                )
            } else {
                let (params, args, wat) = if route == "typed" {
                    ("a: Integer, b: Integer", "a: -2, b: 1", ADD)
                } else {
                    (
                        "a: Integer, b: Integer, c: Integer, d: Integer",
                        "a: -2, b: 1, c: 0, d: 0",
                        four.as_str(),
                    )
                };
                (
                    format!(
                        "@external(\"wasm\", \"wasm/x.wasm\", \"add\")\nfunction receive({params}) -> refinement(x: Integer) where {predicate}\nfunction main() -> Unit\n bind _ <- receive({args})\n ()\nend function\n"
                    ),
                    wat::parse_str(wat).unwrap(),
                )
            };
            let result = check(&source, &bytes);
            assert_eq!(result.error_count(), 0, "{route}: {:?}", result.diagnostics);
            let mut checked = result.program.unwrap();
            if route == "dynamic" {
                let declarations: Vec<_> = checked
                    .resolved
                    .externals
                    .iter()
                    .map(|(id, d)| (id, d.clone()))
                    .collect();
                for (id, mut decl) in declarations {
                    Arc::make_mut(decl.spec.as_mut().unwrap()).adapter = None;
                    checked.resolved.externals.insert(id, decl);
                }
            }
            let core = pipeline::desugar_checked(&checked).unwrap();
            let program =
                pipeline::compile(&core, Arc::clone(&result.sources), &checked.types.narrowed)
                    .unwrap();
            let index = program
                .externals
                .functions
                .iter()
                .position(|r| r.spec.function == "receive")
                .unwrap();
            let spec = &program.externals.functions[index].spec;
            match route {
                "typed" => assert!(matches!(spec.route, ExternalRoute::Typed(_))),
                "stateful" => assert_eq!(spec.route, ExternalRoute::Stateful),
                "dynamic" => {
                    assert_eq!(spec.route, ExternalRoute::Dynamic);
                    assert!(spec.adapter.is_none());
                }
                "adapter" => {
                    assert_eq!(spec.route, ExternalRoute::Dynamic);
                    assert!(
                        benitoite_wasmhost::fallback_reason_for(spec)
                            .unwrap()
                            .unwrap()
                            .is_none()
                    );
                }
                _ => unreachable!(),
            }
            let stats = Collector::new();
            let mut runtime = ExternalRuntime::configured(
                None,
                ExecutionOptions {
                    stats: Some(stats.clone()),
                    ..Default::default()
                },
            )
            .unwrap();
            let mut heap = Heap::new(HeapConfig::default());
            heap.epoch(|ctx| {
                let args = if route == "stateful" {
                    let constructor = program.externals.functions.iter().position(|r| r.spec.export == "[constructor]cell").unwrap();
                    vec![call(&mut runtime, &program.externals, u32::try_from(constructor).unwrap(), ctx, &[Value::Int(-1)]).unwrap()]
                } else if route == "typed" { vec![Value::Int(-2), Value::Int(1)] }
                else { vec![Value::Int(-2), Value::Int(1), Value::Int(0), Value::Int(0)] };
                let received = call(&mut runtime, &program.externals, u32::try_from(index).unwrap(), ctx, &args);
                if succeeds {
                    assert_eq!(received.unwrap().as_int(), Some(-1), "{route}");
                } else {
                    assert!(matches!(received, Err(ExternalFailure::Stop(Stop::Runtime(RuntimeError::ExternalRefinement { function, .. }))) if function == "receive"), "{route}");
                }
            });
            assert_eq!(
                stats.json().unwrap()["routes"][route],
                if route == "stateful" { 2 } else { 1 }
            );
            // 同じ共有仕様を読む参照実行と VM の実行結果も、各経路で照合する。
            let mut ref_io = benitoite_std::builtins::funcs::fixed_io::FixedIo::new(test_input());
            let outcome = benitoite_refinterp::refinterp::run(&core, &mut ref_io);
            let expected = if succeeds {
                None
            } else {
                Some(Stop::Runtime(RuntimeError::ExternalRefinement {
                    function: "receive".into(),
                    expected: spec.result_check.as_ref().unwrap().expected.clone(),
                }))
            };
            match (&outcome, &expected) {
                (
                    benitoite_refinterp::refinterp::RefOutcome::Finished(
                        benitoite_vm::vm::MainOutcome::Ok,
                    ),
                    None,
                ) => {}
                (
                    benitoite_refinterp::refinterp::RefOutcome::Stopped { stop, .. },
                    Some(expected),
                ) => {
                    assert_eq!(stop, expected, "{route}")
                }
                _ => panic!("{route}: {outcome:?}"),
            }
            let mut vm = benitoite_vm::vm::Vm::new(
                &program,
                benitoite_vm::vm::VmConfig::default(),
                HeapConfig::default(),
                benitoite_std::builtins::funcs::PARTS,
                Some(Box::new(benitoite_wasmhost::external::WasmHost::default())),
            );
            vm.start_main().unwrap();
            let mut services = benitoite_vm::vm::dispatch::test_support::TestIo::new(test_input());
            match (
                vm.run(services.runtime(benitoite_vm::vm::ExecMode::Direct)),
                expected,
            ) {
                (benitoite_vm::vm::VmStep::Finished(benitoite_vm::vm::MainOutcome::Ok), None) => {}
                (benitoite_vm::vm::VmStep::Stopped(end), Some(expected)) => {
                    let benitoite_vm::vm::StopReason::Error(info) = end.reason else {
                        panic!("{end:?}")
                    };
                    assert_eq!(info.stop, expected, "{route}")
                }
                (step, expected) => panic!("{route}: {step:?}, {expected:?}"),
            }
        }
    }
}
