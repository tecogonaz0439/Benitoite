// 保持経路の試験で、本物の検査・コード生成・GC・実行の準備を共有する。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」）。
#![allow(clippy::unwrap_used)]

use benitoite_core::pipeline::{self, CheckOptions};
use benitoite_core::types::scope::{Path, PathPattern, expr::PathEnv};
use benitoite_vm::runtime::heap::HeapConfig;
use benitoite_vm::runtime::io::services::RunInput;
use benitoite_vm::runtime::run::{self, EndKind, NoInterrupt, OutputTarget, RunEnv, StdinSource};
use benitoite_vm::vm::{ExecMode, VmConfig};

pub(super) fn run(extra: &str, body: &str, expected: &str, effects: &str) {
    // 安全点ごとの回収を有効にするため、小さい入力でも保持経路を確かめられる。
    let rounds = if cfg!(feature = "gc-stress") { 2 } else { 8 };
    let source = format!(
        r#"import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.Process
import Benitoite.Unofficial.IO.File
function allocate(n: Integer) -> Integer
 if n = 0 then return 0 end if
 bind pad <- String.repeat(s: "allocation", n: 8)
 return String.characterCount(pad) + allocate(n - 1)
end function
function project(bases: Scope.PathBases, pattern: String, path: String) -> String
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: pattern, path: path)
 return match checked with
 case Result.Ok(value) -> Scope.pathInValue(path: value)
 case Result.Error(_) -> "check failed"
 end match
end function
{extra}
function main() -> Result[Unit, String] uses Process.Environment, State{effects}
 bind bases <- Process.pathBases()
 bind rounds <- {rounds}
 {body}
end function"#
    );
    let checked = pipeline::check_text(
        "retained.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(
        checked.error_count(),
        0,
        "{source}\n{:?}",
        checked.diagnostics
    );
    let program = checked.program.unwrap();
    let core = pipeline::desugar_checked(&program).unwrap();
    assert!(benitoite_core::ir::check::check_program(&core).is_empty());
    let compiled = pipeline::compile(&core, checked.sources, &program.types.narrowed).unwrap();
    benitoite_core::bytecode::verify::verify(&compiled).unwrap();
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let end = run::run_program(
            &compiled,
            RunEnv {
                builtins: benitoite_std::builtins::funcs::PARTS,
                externals: None,
                input: RunInput {
                    path_env: PathEnv::new(
                        Path::parse("/project").unwrap(),
                        Path::parse("/project/data").unwrap(),
                        Some(Path::parse("/fixed-home").unwrap()),
                        Some(Path::parse("/fixed-work").unwrap()),
                        Some(Path::parse("/fixed-tmp").unwrap()),
                        Some(vec![
                            PathPattern::parse("/project/data/**").unwrap(),
                            PathPattern::parse("/project/logs/**").unwrap(),
                        ]),
                    )
                    .unwrap(),
                    arguments: vec![],
                    working_directory: "/decoy-cwd".into(),
                    script_directory: "/decoy-root".into(),
                },
                stdin: StdinSource::Empty,
                stdout: OutputTarget::Capture(Default::default()),
                stderr: OutputTarget::Capture(Default::default()),
                interrupt: Box::new(NoInterrupt),
                parts: None,
                http_proxy: None,
                mode,
                vm: VmConfig::default(),
                heap: HeapConfig {
                    stress: true,
                    ..HeapConfig::default()
                },
                dev_panic_after_first_write: false,
                profiler: None,
            },
        );
        assert_eq!(end.end, EndKind::MainError, "{mode:?}: {end:?}");
        assert_eq!(
            end.main_error.as_deref(),
            Some(expected),
            "{mode:?}: {end:?}"
        );
        assert!(end.reports.is_empty(), "{mode:?}: {end:?}");
        assert!(end.heap.collections > 0, "{mode:?}: {end:?}");
    }
}
