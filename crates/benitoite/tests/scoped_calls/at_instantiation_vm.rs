//! ソースの At の結果を、本番の VM の二つの IO 方式で観測する。

#[path = "at_instantiation.rs"]
mod inputs;

use benitoite::pipeline::{self, CheckOptions};
use benitoite::runtime::heap::HeapConfig;
use benitoite::runtime::io::services::RunInput;
use benitoite::runtime::run::{self, EndKind, NoInterrupt, OutputTarget, RunEnv, StdinSource};
use benitoite::types::scope::{Path, expr::PathEnv};
use benitoite::vm::{ExecMode, VmConfig};

pub(super) fn check(name: &str) {
    let (_, source, expected) = inputs::cases()
        .into_iter()
        .find(|(row, _, _)| *row == name)
        .unwrap();
    let checked = pipeline::check_text(
        "at-instantiation.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(
        checked.error_count(),
        0,
        "{name}: {source}\n{:?}",
        checked.diagnostics
    );
    let program = checked.program.unwrap();
    let core = pipeline::desugar_checked(&program).unwrap();
    assert!(benitoite::ir::check::check_program(&core).is_empty());
    let compiled = pipeline::compile(&core, checked.sources, &program.types.narrowed).unwrap();
    benitoite::bytecode::verify::verify(&compiled).unwrap();
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let stdout = Default::default();
        let stderr = Default::default();
        let end = run::run_program(
            &compiled,
            RunEnv {
                input: RunInput {
                    path_env: PathEnv::new(
                        Path::parse("/scripts").unwrap(),
                        Path::parse("/work").unwrap(),
                        Some(Path::parse("/home").unwrap()),
                        None,
                        None,
                        None,
                    )
                    .unwrap(),
                    arguments: vec![],
                    working_directory: ".".into(),
                    script_directory: ".".into(),
                },
                stdin: StdinSource::Empty,
                stdout: OutputTarget::Capture(std::sync::Arc::clone(&stdout)),
                stderr: OutputTarget::Capture(std::sync::Arc::clone(&stderr)),
                interrupt: Box::new(NoInterrupt),
                parts: None,
                mode,
                vm: VmConfig::default(),
                heap: HeapConfig::default(),
                dev_panic_after_first_write: false,
            },
        );
        assert_eq!(end.end, EndKind::MainError, "{name}, {mode:?}: {end:?}");
        assert_eq!(
            end.main_error.as_deref(),
            Some(expected),
            "{name}, {mode:?}: {end:?}"
        );
        assert!(end.reports.is_empty(), "{name}, {mode:?}: {end:?}");
        assert!(stdout.lock().unwrap().is_empty(), "{name}, {mode:?}");
        assert!(stderr.lock().unwrap().is_empty(), "{name}, {mode:?}");
    }
}
