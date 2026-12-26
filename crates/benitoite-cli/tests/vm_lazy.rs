//! lazy の型検査・コード生成と VM の接続（設計書 02-08「Explicit laziness」）。

// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use benitoite_core::pipeline::{self, CheckOptions};
use benitoite_vm::runtime::heap::HeapConfig;
use benitoite_vm::runtime::io::services::RunInput;
use benitoite_vm::runtime::run::{self, NoInterrupt, OutputTarget, RunEnv, StdinSource};
use benitoite_vm::vm::{ExecMode, VmConfig};
use std::sync::{Arc, Mutex};

#[path = "scoped_calls/retained_support.rs"]
mod retained_support;

// PathBases が Before の捕捉と Done の結果の双方から辿られ、同じ六欄を保つ契約。
// 通常の文字列の Lazy 試験では、At による起点と secrets の再解釈まで届かない。
#[test]
fn path_bases_in_lazy_is_same_env() {
    retained_support::run(
        r#"function delayed(bases: Scope.PathBases) -> Lazy[Scope.PathBases]
 return lazy bases end lazy
end function
function observe(bases: Scope.PathBases) -> String
 return String.join(xs: [
  project(bases: bases, pattern: "{root}/**", path: "/project/root-file"),
  project(bases: bases, pattern: "{cwd}/**", path: "a"),
  project(bases: bases, pattern: "{home}/**", path: "~/b"),
  project(bases: bases, pattern: "{work}/**", path: "/fixed-work/c"),
  project(bases: bases, pattern: "{tmp}/**", path: "/fixed-tmp/d"),
  project(bases: bases, pattern: "{secrets}", path: "a"),
  project(bases: bases, pattern: "{secrets}", path: "/project/logs/e"),
  project(bases: bases, pattern: "{secrets}", path: "/outside/f")
 ], separator: "|")
end function"#,
        r#"bind pending <- delayed(bases: bases)
 if allocate(rounds) <> rounds * 80 then return Result.Error("allocation") end if
 bind first <- observe(bases: Lazy.force(pending))
 if allocate(rounds) <> rounds * 80 then return Result.Error("allocation") end if
 bind second <- observe(bases: Lazy.force(pending))
 return Result.Error(if first = second then second else "cached bases changed" end if)"#,
        "/project/root-file|/project/data/a|/fixed-home/b|/fixed-work/c|/fixed-tmp/d|/project/data/a|/project/logs/e|check failed",
        "",
    );
}

// 関門: 本物のコード生成が LAZY の捕捉と FORCE の戻り先を VM に渡す契約。
// 手組みの命令だけでは、脱糖・コード生成との接続の誤りを捕まえられない。
#[test]
fn scripts_execute_nested_captured_and_repeated_lazy_bodies() {
    let cases = [
        (
            "repeated",
            "bind x <- lazy 21 * 2 end lazy\nreturn Lazy.force(x) + Lazy.force(x)",
            84,
        ),
        (
            "nested",
            "bind x <- lazy 20 end lazy\nbind y <- lazy Lazy.force(x) + 22 end lazy\nreturn Lazy.force(y)",
            42,
        ),
        (
            "closure capture",
            "bind text <- \"hello\" + \"!\"\nbind make <- lambda() return lazy String.characterCount(text) end lazy end lambda\nreturn Lazy.force(make())",
            6,
        ),
        // 関門: 兄弟の束縛を混同した索引や、内側の捕捉を外へ伝え忘れる変更は、
        // 遅延値の生成・強制の間の確保を越えた具体的な結果で検出する。
        (
            "sibling scopes and transitive captures",
            r#"bind outside <- String.repeat(s: "ab", n: 3)
 bind make <- lambda(flag: Boolean)
  return if flag then
   bind local <- outside + "L"
   lazy (lambda() return local + outside end lambda)() end lazy
  else
   bind local <- outside + "R"
   lazy (lambda() return outside + local end lambda)() end lazy
  end if
 end lambda
 bind left <- make(true)
 bind right <- make(false)
 bind pad <- String.repeat(s: "allocation", n: 16)
 return if Lazy.force(left) = "abababLababab" and Lazy.force(right) = "ababababababR"
  and Lazy.force(left) = "abababLababab" and String.characterCount(pad) = 160
 then 42 else 0 end if"#,
            42,
        ),
        (
            "unevaluated failure",
            "bind _ <- lazy 1 div 0 end lazy\nreturn 42",
            42,
        ),
        (
            "failure converted inside lazy and forced twice",
            "bind text <- String.repeat(s: \"error\", n: 30)\nbind x: Lazy[Result[Integer, String]] <- lazy\n Failure.toResult(body: lambda() return Failure.raise(error: text) end lambda)\nend lazy\nbind first <- Lazy.force(x)\nbind pad <- String.repeat(s: \"allocation\", n: 100)\nbind second <- Lazy.force(x)\nreturn if first = Result.Error(text) and second = first then 42 else String.characterCount(pad) end if",
            42,
        ),
    ];
    for (name, expression, expected) in cases {
        let source = format!(
            "import Benitoite.Unofficial.Failure\nfunction value() -> Integer\n {expression}\nend function\nfunction main() -> Result[Unit, String]\n bind answer <- value()\n return if answer = {expected} then Result.Ok(()) else Result.Error(\"wrong value\") end if\nend function\n"
        );
        let checked = pipeline::check_text(
            "lazy.bnt",
            source.as_bytes(),
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        );
        assert_eq!(
            checked.error_count(),
            0,
            "{name}: {:?}",
            checked.diagnostics
        );
        let checked_program = checked.program.unwrap();
        let core = pipeline::desugar_checked(&checked_program).unwrap();
        let compiled =
            pipeline::compile(&core, checked.sources, &checked_program.types.narrowed).unwrap();
        for mode in [ExecMode::Direct, ExecMode::Request] {
            let end = run::run_program(
                &compiled,
                RunEnv {
                    builtins: benitoite_std::builtins::funcs::PARTS,
                    externals: None,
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
                    stdin: StdinSource::Empty,
                    stdout: OutputTarget::Capture(Arc::new(Mutex::new(Vec::new()))),
                    stderr: OutputTarget::Capture(Arc::new(Mutex::new(Vec::new()))),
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
            assert_eq!(end.exit_code, 0, "{name}: {end:?}");
            assert!(end.main_error.is_none(), "{name}: {end:?}");
            assert!(end.reports.is_empty(), "{name}: {end:?}");
        }
    }
}
