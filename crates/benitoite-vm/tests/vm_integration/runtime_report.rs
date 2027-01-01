use std::sync::Arc;

// 関門: 外部の篩の失敗から、終了状態・文章と JSON の報告までを確かめる。
// 外部呼び出しの停止だけの試験では、報告の分類と引数の取り違えを捕まえない。
#[test]
fn external_refinement_report() {
    use benitoite_core::diag::render::{TextOptions, render_json_line, render_one_text};
    use benitoite_core::pipeline::{self, CheckOptions};
    use benitoite_core::types::scope::{Path, expr::PathEnv};
    use benitoite_vm::runtime::heap::HeapConfig;
    use benitoite_vm::runtime::io::services::RunInput;
    use benitoite_vm::runtime::run::{
        self, EndKind, NoInterrupt, OutputTarget, RunEnv, StdinSource,
    };
    use benitoite_vm::vm::{ExecMode, VmConfig};

    let checked = pipeline::check_files_with_externals(
        &[
            (
                "main.bnt",
                include_bytes!(
                    "../../../benitoite-cli/testdata/external/refinement-outer-failure/main.bnt"
                ),
            ),
            (
                "x.wasm",
                include_bytes!(
                    "../../../benitoite-cli/testdata/external/refinement-outer-failure/x.wasm"
                ),
            ),
        ],
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
        &benitoite_wasmhost::external::WasmChecker,
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let typed = checked.program.unwrap();
    let core = pipeline::desugar_checked(&typed).unwrap();
    let program =
        pipeline::compile(&core, Arc::clone(&checked.sources), &typed.types.narrowed).unwrap();
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let end = run::run_program(
            &program,
            RunEnv {
                builtins: benitoite_std::builtins::funcs::PARTS,
                externals: Some(Box::new(benitoite_wasmhost::external::WasmHost::default())),
                input: RunInput {
                    arguments: vec![],
                    working_directory: "/work".into(),
                    script_directory: "/scripts".into(),
                    path_env: PathEnv::new(
                        Path::parse("/scripts").unwrap(),
                        Path::parse("/work").unwrap(),
                        None,
                        None,
                        None,
                        None,
                    )
                    .unwrap(),
                },
                stdin: StdinSource::Empty,
                stdout: OutputTarget::Capture(Arc::default()),
                stderr: OutputTarget::Capture(Arc::default()),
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
        assert_eq!(end.exit_code, 1, "{mode:?}: {end:?}");
        assert_eq!(end.end, EndKind::Stopped, "{mode:?}: {end:?}");
        assert_eq!(end.main_error, None);
        assert_eq!(end.die_failure, None);
        let [diagnostic] = end.reports.as_slice() else {
            panic!("{mode:?}: {end:?}");
        };
        let text = render_one_text(diagnostic, &checked.sources, TextOptions { color: false });
        assert_eq!(
            text.lines().next(),
            Some(
                "runtime error[R0602]: the result of external function `add` does not satisfy `refinement(x: Integer) where 0 < x`"
            )
        );
        let json: serde_json::Value =
            serde_json::from_str(&render_json_line(diagnostic, &checked.sources)).unwrap();
        assert_eq!(json["kind"], "runtime");
        assert_eq!(json["severity"], "error");
        assert_eq!(json["code"], "R0602");
        assert_eq!(
            json["message"],
            "the result of external function `add` does not satisfy `refinement(x: Integer) where 0 < x`"
        );
        assert_eq!(json["primary"]["file"], "main.bnt");
        assert_eq!(json["primary"]["start"]["line"], 3);
    }
}
