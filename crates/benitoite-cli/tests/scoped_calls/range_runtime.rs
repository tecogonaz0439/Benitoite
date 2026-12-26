//! 範囲の値と実ファイルの保持対象を、本番の実行入口で確かめる共通の準備。

use benitoite_core::pipeline::{self, CheckOptions};

// 範囲の列そのものの観測は VM の lib 試験が担い、ここでは保持対象と内容を確かめる。
pub(super) fn run_range_parameter_file_case(name: &str, extra: &str, call: &str) {
    use benitoite_core::types::scope::{Path, expr::PathEnv};
    use benitoite_vm::runtime::heap::HeapConfig;
    use benitoite_vm::runtime::io::services::RunInput;
    use benitoite_vm::runtime::run::{
        self, EndKind, NoInterrupt, OutputTarget, RunEnv, StdinSource,
    };
    use benitoite_vm::vm::{ExecMode, VmConfig};
    let directory =
        std::env::temp_dir().join(format!("benitoite-range-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let file = directory.join("input.txt");
    std::fs::write(&file, "range parameter content").unwrap();
    let path = std::fs::canonicalize(&file).unwrap();
    let path = path.to_str().unwrap();
    let source = format!(
        r#"
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
function readUnder[range R: path](path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]
 return File.readTextIn(path: path)
end function
{extra}
function main() -> Result[Unit, String] uses File.Read
 bind path: Scope.PathIn["{path}"] <- try Scope.checkPathIn(pattern: "{path}", path: "{path}") |> Result.mapError(r: _, f: lambda(error) return "scope error" end lambda)
 {call}
 bind text <- try result |> Result.mapError(r: _, f: lambda(error) return "io error" end lambda)
 return Result.Error(text)
end function
"#
    );
    let checked = pipeline::check_text(
        "range-io.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let checked_program = checked.program.unwrap();
    let core = pipeline::desugar_checked(&checked_program).unwrap();
    let compiled =
        pipeline::compile(&core, checked.sources, &checked_program.types.narrowed).unwrap();
    benitoite_core::bytecode::verify::verify(&compiled).unwrap();
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let end = run::run_program(
            &compiled,
            RunEnv {
                builtins: benitoite_std::builtins::funcs::PARTS,
                externals: None,
                input: RunInput {
                    path_env: PathEnv::new(
                        Path::parse("/").unwrap(),
                        Path::parse("/").unwrap(),
                        None,
                        None,
                        None,
                        None,
                    )
                    .unwrap(),
                    arguments: vec![],
                    working_directory: "/".into(),
                    script_directory: "/".into(),
                },
                stdin: StdinSource::Empty,
                stdout: OutputTarget::Capture(Default::default()),
                stderr: OutputTarget::Capture(Default::default()),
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
        assert_eq!(end.end, EndKind::MainError, "{end:?}");
        assert_eq!(end.main_error.as_deref(), Some("range parameter content"));
        assert!(end.reports.is_empty(), "{end:?}");
    }
    std::fs::remove_dir_all(directory).unwrap();
}
