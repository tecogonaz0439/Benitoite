//! ハンドラのコード生成と VM の組み合わせ（設計書 02-08「Handlers and continuations」）。

// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

#[path = "operation_dictionaries/mod.rs"]
mod operation_dictionaries;

#[path = "typed_failure/mod.rs"]
mod typed_failure;

#[path = "vm_handlers/blocks.rs"]
mod blocks;
#[path = "golden/differential.rs"]
mod differential;
#[path = "vm_handlers/local_builders.rs"]
mod local_builders;

use benitoite_vm::runtime::heap::HeapConfig;
use benitoite_vm::runtime::io::services::RunInput;
use benitoite_vm::vm::{ExecMode, VmConfig};

// 関門: 実際の型検査・コード生成・VM をつなぐ契約。asm の検査は、コード生成が
// 節の引数や HANDLE の記述を取り違えた場合を捕まえない。
#[test]
fn scripts_connect_real_codegen_to_handlers_and_runtime() {
    use benitoite_core::pipeline::{self, CheckOptions};
    use benitoite_vm::runtime::run::{self, NoInterrupt, OutputTarget, RunEnv, StdinSource};
    use std::sync::{Arc, Mutex};
    let declarations = "import Benitoite.Unofficial.Failure\neffect Test\n function ask(n: Integer) -> Integer\nend effect\n";
    let cases = [
        (
            "constrained operation dictionaries",
            "effect Render\n function render[T: Trait.Show](value: T) -> String\nend effect\n",
            "handle\n String.characterCount(render(42)) + String.characterCount(render(\"abc\"))\nwith\n case render(value) -> resume(Trait.Show.show(value))\nend handle",
            7,
            None,
        ),
        (
            "constrained operation value",
            "effect Render\n function render[T: Trait.Show](value: T) -> String\nend effect\n",
            "handle\n bind show: function(value: Integer) -> String uses Render <- render\n String.characterCount(show(42))\nwith\n case render(value) -> resume(Trait.Show.show(value))\nend handle",
            2,
            None,
        ),
        (
            "multiple operation classes",
            "effect Render\n function render[T: Trait.Show & Trait.Order](value: T) -> String\nend effect\n",
            "handle\n String.characterCount(render(42)) + String.characterCount(render(\"abc\"))\nwith\n case render(value) ->\n if Trait.Order.compare(x: value, y: value) = Trait.Ordering.Equal then resume(Trait.Show.show(value)) else resume(\"bad\") end if\nend handle",
            7,
            None,
        ),
        (
            "operation superclass dictionary",
            "effect Combine\n function combine[T: Trait.Monoid](left: T, right: T) -> T\nend effect\n",
            "String.characterCount(handle\n combine(left: \"ab\", right: \"c\")\nwith\n case combine(left, right) -> resume(Trait.Semigroup.combine(x: left, y: right))\nend handle)",
            3,
            None,
        ),
        (
            "operation dictionary with heap captures",
            "effect Render\n function render[T: Trait.Show](value: T) -> String\nend effect\n",
            "handle\n String.characterCount(render([42, 7])) + String.characterCount(render([8]))\nwith\n case render(value) ->\n bind show <- lambda() return Trait.Show.show(value) end lambda\n bind pad <- String.repeat(s: \"x\", n: 100)\n bind rest <- resume(show())\n rest + String.characterCount(show()) + String.characterCount(pad)\nend handle",
            220,
            None,
        ),
        (
            "call result across handle",
            "function word() -> String\n return \"hello\" + \"!\"\nend function\nfunction across() -> Integer\n bind text <- word()\n bind n <- handle\n ask(1)\n with\n case ask(i) -> resume(i)\n end handle\n return String.characterCount(text) + n\nend function\n",
            "across()",
            7,
            None,
        ),
        (
            "repeated",
            "",
            "handle\n ask(1) + ask(2) + ask(3)\nwith\n case ask(n) -> resume(n + 10)\nend handle",
            36,
            None,
        ),
        (
            "around resume",
            "",
            "handle\n ask(1) * 2\nwith\n case ask(n) ->\n bind x <- resume(n + 10)\n x + 100\nend handle",
            122,
            None,
        ),
        (
            "nested",
            "effect Inner\n function inside(n: Integer) -> Integer\nend effect\n",
            "handle\n handle\n ask(1) + inside(2)\n with\n case inside(n) -> resume(n + 10)\n end handle\nwith\n case ask(n) -> resume(n + 100)\nend handle",
            113,
            None,
        ),
        (
            "same operation in clause",
            "",
            "handle\n handle\n ask(1)\n with\n case ask(n) -> resume(ask(n))\n end handle\nwith\n case ask(n) -> resume(n + 100)\nend handle",
            101,
            None,
        ),
        (
            "twice",
            "",
            "handle\n ask(1)\nwith\n case ask(n) ->\n bind x <- resume(n)\n resume(x)\nend handle",
            0,
            Some(benitoite_core::diag::codes::DiagCode::R0501),
        ),
        (
            "completed iterations",
            "function iterate(n: Integer) -> Integer\n if n = 0 then return 0 end if\n bind x <- handle\n ask(n)\n with\n case ask(i) -> resume(i)\n end handle\n return iterate(n - x div x)\nend function\n",
            if cfg!(feature = "gc-stress") {
                "iterate(16)"
            } else {
                "iterate(100)"
            },
            0,
            None,
        ),
        (
            "pending computation",
            "function repeat(n: Integer) -> Integer uses Test\n return if n = 0 then 0 else repeat(n - ask(1)) end if\nend function\n",
            "handle\n repeat(100)\nwith\n case ask(n) ->\n bind x <- resume(n)\n x + 1\nend handle",
            100,
            None,
        ),
        (
            "call before handle",
            "function word() -> String\n return \"hello\" + \"!\"\nend function\n",
            "handle\n bind text <- word()\n bind n <- ask(1)\n String.characterCount(text) + n\nwith\n case ask(n) ->\n bind text <- word()\n bind x <- resume(n)\n x + String.characterCount(text)\nend handle",
            13,
            None,
        ),
        (
            "discard body continuation",
            "",
            "handle\n ask(1) + (1 div 0)\nwith\n case ask(n) -> n + 41\nend handle",
            42,
            None,
        ),
        (
            "discard nested continuation",
            "effect Inner\n function inside(n: Integer) -> Integer\nend effect\n",
            "handle\n handle\n inside(1)\n with\n case inside(n) -> ask(n)\n end handle\nwith\n case ask(n) -> n + 41\nend handle",
            42,
            None,
        ),
        (
            "escape from body",
            "function early() -> Integer\n bind x <- handle\n return 42\n with\n case ask(n) -> resume(n)\n end handle\n return x + 1\nend function\n",
            "early()",
            42,
            None,
        ),
        (
            "escape from clause",
            "function early() -> Integer\n bind x <- handle\n ask(1) + (1 div 0)\n with\n case ask(n) ->\n return 42\n end handle\n return x + 1\nend function\n",
            "early()",
            42,
            None,
        ),
        (
            "try from body",
            "function early() -> Option[Integer]\n bind x <- handle\n try Integer.parse(\"bad\")\n with\n case ask(n) -> resume(n)\n end handle\n return Option.Some(x + 1)\nend function\n",
            "match early() with\n case Option.None -> 42\n case Option.Some(n) -> n\n end match",
            42,
            None,
        ),
        (
            "try from clause",
            "function early() -> Option[Integer]\n bind x <- handle\n ask(1)\n with\n case ask(n) -> try Integer.parse(\"bad\")\n end handle\n return Option.Some(x + 1)\nend function\n",
            "match early() with\n case Option.None -> 42\n case Option.Some(n) -> n\n end match",
            42,
            None,
        ),
        (
            "stop in body",
            "",
            "handle\n ask(1) div 0\nwith\n case ask(n) -> resume(n)\nend handle",
            0,
            Some(benitoite_core::diag::codes::DiagCode::R0101),
        ),
        (
            "stop in clause with captured continuation",
            "",
            "handle\n ask(1)\nwith\n case ask(n) -> n div 0\nend handle",
            0,
            Some(benitoite_core::diag::codes::DiagCode::R0101),
        ),
        (
            "stop with nested captured continuation",
            "effect Inner\n function inside(n: Integer) -> Integer\nend effect\n",
            "handle\n handle\n inside(1)\n with\n case inside(n) -> ask(n)\n end handle\nwith\n case ask(n) -> n div 0\nend handle",
            0,
            Some(benitoite_core::diag::codes::DiagCode::R0101),
        ),
        (
            "discarded iterations",
            "function iterate(n: Integer) -> Integer\n if n = 0 then return 0 end if\n bind x <- handle\n ask(n)\n with\n case ask(i) -> i\n end handle\n return iterate(n - x div x)\nend function\n",
            if cfg!(feature = "gc-stress") {
                "iterate(16)"
            } else {
                "iterate(100000)"
            },
            0,
            None,
        ),
    ];
    for (name, extra, expression, expected, failure, wrap) in
        cases
            .into_iter()
            .map(|(name, extra, expression, expected, failure)| {
                (name, extra, expression, expected, failure, false)
            })
            .chain(operation_dictionaries::CASES.iter().map(
                |&(name, extra, expression, expected)| {
                    (name, extra, expression, expected, None, true)
                },
            ))
            .chain(typed_failure::CASES.iter().map(
                |&(name, extra, expression, expected, failure)| {
                    (name, extra, expression, expected, failure, true)
                },
            ))
    {
        let expression = if wrap {
            format!("if true then\n{expression}\nelse 0 end if")
        } else {
            expression.to_owned()
        };
        let source = operation_dictionaries::source(
            &format!("{declarations}\n{extra}"),
            &expression,
            expected,
        );
        let checked = pipeline::check_text(
            "handlers.bnt",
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
        let errors = benitoite_core::ir::check::check_program(&core);
        assert!(errors.is_empty(), "{name}: {errors:?}");
        let p = pipeline::compile(&core, checked.sources, &checked_program.types.narrowed).unwrap();
        assert!(
            benitoite_core::bytecode::verify::verify(&p).is_ok(),
            "{name}"
        );
        for mode in [ExecMode::Direct, ExecMode::Request] {
            let env = RunEnv {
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
                vm: VmConfig {
                    max_call_stack_bytes: 1024 * 1024,
                    ..VmConfig::default()
                },
                heap: HeapConfig {
                    stress: true,
                    ..HeapConfig::default()
                },
                dev_panic_after_first_write: false,
                profiler: None,
            };
            let end = run::run_program(&p, env);
            if let Some(failure) = failure {
                assert_eq!(end.exit_code, 1, "{name}: {end:?}");
                assert_eq!(end.reports[0].code, Some(failure));
            } else {
                assert_eq!(end.exit_code, 0, "{name}: {end:?}");
                assert!(end.main_error.is_none(), "{name}: {end:?}");
            }
        }
    }
}

// 関門: 解放を待つ安全点を越えて元のエラーを保ち、内側から一度ずつ転送する。
// IO の順序のテストとは別に、局所の heap-verify/gc-stress でもこの経路を検査する。
#[test]
fn typed_failure_retains_error_across_nested_writer_release() {
    use benitoite_core::pipeline::{self, CheckOptions};
    use benitoite_vm::runtime::run::{self, NoInterrupt, OutputTarget, RunEnv, StdinSource};
    use std::sync::{Arc, Mutex};
    for (action, expected) in [
        (
            "bind _ <- Failure.raise(error)\n Console.writeLine(\"unreachable\")\n Result.Ok(1 div 0)",
            "Result.Error(String.repeat(s: \"original\", n: 20))",
        ),
        ("return Result.Ok(7)", "Result.Ok(Result.Ok(7))"),
        (
            "bind _ <- try Result.Error(\"early\") or return\n Result.Ok(1 div 0)",
            "Result.Ok(Result.Error(\"early\"))",
        ),
    ] {
        let source = r#"
import Benitoite.Unofficial.Failure
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.IO.Process
import Benitoite.Unofficial.IO.Console
function main() -> Result[Unit, String] uses File.Write, State, Process.Exit, Console.Write
 bind caught: Result[Result[Integer, String], String] <- Failure.toResult(body: lambda()
  return with outer = try File.openWriter(path: "release.txt", mode: File.WriteMode.Append) or die do
   bind _ <- try File.write(writer: outer, text: "outer") or die
   with inner = try File.openWriter(path: "release.txt", mode: File.WriteMode.Append) or die do
    bind _ <- try File.write(writer: inner, text: "inner") or die
    bind error <- String.repeat(s: "original", n: 20)
    ACTION
   end with
  end with
 end lambda)
 return if caught = EXPECTED then Result.Ok(()) else Result.Error("wrong error") end if
end function
"#.replace("ACTION", action).replace("EXPECTED", expected);
        let checked = pipeline::check_text(
            "release.bnt",
            source.as_bytes(),
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        );
        assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
        let core = pipeline::desugar_checked(checked.program.as_ref().unwrap()).unwrap();
        assert!(benitoite_core::ir::check::check_program(&core).is_empty());
        let program = pipeline::compile(
            &core,
            checked.sources,
            &checked.program.as_ref().unwrap().types.narrowed,
        )
        .unwrap();
        let directory = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../target/f2-release-{}", std::process::id()));
        std::fs::create_dir(&directory).unwrap();
        for mode in [ExecMode::Direct, ExecMode::Request] {
            let stdout = Arc::new(Mutex::new(Vec::new()));
            let stderr = Arc::new(Mutex::new(Vec::new()));
            let end = run::run_program(
                &program,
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
                        working_directory: directory.clone(),
                        script_directory: directory.clone(),
                    },
                    stdin: StdinSource::Empty,
                    stdout: OutputTarget::Capture(Arc::clone(&stdout)),
                    stderr: OutputTarget::Capture(Arc::clone(&stderr)),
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
            assert_eq!(end.exit_code, 0, "{mode:?}: {end:?}");
            assert!(end.main_error.is_none(), "{end:?}");
            assert!(end.reports.is_empty(), "{end:?}");
            assert!(stdout.lock().unwrap().is_empty());
            assert!(stderr.lock().unwrap().is_empty());
            assert_eq!(
                std::fs::read(directory.join("release.txt")).unwrap(),
                b"innerouter"
            );
            std::fs::remove_file(directory.join("release.txt")).unwrap();
        }
        std::fs::remove_dir(directory).unwrap();
    }
}

// 関門: ファイルから追加したFailを、通常の呼出し・脱糖・VMの非再開ハンドラまで通す。
#[test]
fn file_uses_failure_contract_connects_to_vm_handlers() {
    use benitoite_core::pipeline::{self, CheckOptions};
    use benitoite_vm::runtime::run::{self, NoInterrupt, OutputTarget, RunEnv, StdinSource};
    use std::sync::{Arc, Mutex};
    let checked = pipeline::check_files(&[
        ("main.bnt", b"import Load\nimport Benitoite.Unofficial.Failure\nfunction main() -> Result[Unit, String]\n bind result: Result[Integer, String] <- Failure.toResult(body: lambda() return Load.fail() end lambda)\n return if result = Result.Error(\"original\") then Result.Ok(()) else Result.Error(\"wrong\") end if\nend function\n"),
        ("Load.bnt", b"import Benitoite.Unofficial.Failure\nuses Failure.Fail[String]\npublic function fail() -> Integer\n return Failure.raise(error: \"original\")\nend function\n"),
    ], CheckOptions { require_main: true, deny_warnings: false });
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let core = pipeline::desugar_checked(checked.program.as_ref().unwrap()).unwrap();
    let program = pipeline::compile(
        &core,
        checked.sources,
        &checked.program.as_ref().unwrap().types.narrowed,
    )
    .unwrap();
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let result = run::run_program(
            &program,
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
                heap: HeapConfig::default(),
                dev_panic_after_first_write: false,
                profiler: None,
            },
        );
        assert_eq!(result.exit_code, 0, "{mode:?}: {result:?}");
        assert!(
            result.main_error.is_none() && result.reports.is_empty(),
            "{result:?}"
        );
    }
}

#[path = "scoped_calls/range_runtime.rs"]
mod range_runtime;

#[test]
fn clause_range_parameter_reaches_open_io() {
    range_runtime::run_range_parameter_file_case(
        "clause",
        r#"
effect Source
 function fetch[range R: path](path: Scope.PathIn[R]) -> Result[String, IOError]
end effect
"#,
        r#"bind result <- handle
 fetch(path: path)
 with
 case fetch(selected) -> resume(File.readTextIn(path: selected))
 end handle"#,
    );
}

#[path = "scoped_calls/at_instantiation_vm.rs"]
mod at_instantiation_vm;

// 関門: 節の範囲の復元とメソッドの辞書を、差し替えのない At の成功・失敗で区別する。
#[test]
fn at_static_index_across_resume() {
    at_instantiation_vm::check("resume");
}

#[test]
fn at_static_index_in_method() {
    at_instantiation_vm::check("method");
}

// 節の引数と継続の両方に保持値を置き、安全点を越えて同じ絶対パスを読む。
// 型検査だけでは、節への引数の受け渡しと再開後の根の欠落を検出できない
// （設計書 03-06「Scope」）。
#[test]
fn at_value_through_handler_clause_is_same() {
    use benitoite_core::pipeline::{self, CheckOptions};
    use benitoite_core::types::scope::{Path, expr::PathEnv};
    use benitoite_vm::runtime::run::{
        self, EndKind, NoInterrupt, OutputTarget, RunEnv, StdinSource,
    };

    let rows = [
        // Lean: ScopeAccept.acceptRange_top。節では明示的に Top へ拡大して観測する。
        (
            "bind projection after explicit Top widening",
            "",
            "bind wide: Scope.PathIn <- Scope.widenPathIn(path: captured)\n bind text <- Scope.pathInValue(path: wide)\n bind rest <- resume(Result.Ok(text))\n rest",
            None,
        ),
        // Lean: ScopeAccept.acceptRange_top。二度拡大しても保持した絶対パスは同じである。
        (
            "widen to Top",
            "",
            "bind wide: Scope.PathIn <- Scope.widenPathIn(path: captured)\n bind again: Scope.PathIn <- Scope.widenPathIn(path: wide)\n bind text <- Scope.pathInValue(path: again)\n bind rest <- resume(Result.Ok(text))\n rest",
            None,
        ),
        // Lean: ScopeLower.analyzeClauses / ScopeState.Run.enter / ScopeAccept.acceptRange。
        (
            "Top cannot acquire a narrow index",
            "",
            "bind narrow: Scope.PathIn[\"{root}/data/a\"] <- Scope.widenPathIn(path: captured)\n resume(Result.Ok(\"unreachable\"))",
            Some("E0519"),
        ),
        // Lean: ScopeAccept.acceptRange_top。resume の引数の中でも同じ値を読む。
        (
            "expression projection after explicit Top widening",
            "",
            "bind wide: Scope.PathIn <- Scope.widenPathIn(path: captured)\n bind rest <- resume(Result.Ok(Scope.pathInValue(path: wide)))\n rest",
            None,
        ),
        // Lean: HasTypeCQ.C_Resume。操作の戻り値の型を保つ必要がある。
        (
            "resume must keep the operation result type",
            "[\"{root}/data/a\"]",
            "resume(Result.Ok(123))",
            Some("E0401"),
        ),
        // Lean の実入口も非 Top の節引数の由来を認定しない。
        // OpenScopeAccept.contextsExpr は handleE を辿らず、ScopeLower.analyzeClauses は
        // ScopeState.Run.enter で空の状態から始める。ScopeAccept.acceptRange は unknownSource。
        (
            "non-Top bind projection is unknownSource",
            "[\"{root}/data/a\"]",
            "bind text <- Scope.pathInValue(path: captured)\n resume(Result.Ok(text))",
            Some("E0519"),
        ),
        // Lean: ScopeLower.analyzeClauses / ScopeState.Run.enter / ScopeAccept.acceptRange。
        (
            "non-Top widening is unknownSource",
            "[\"{root}/data/a\"]",
            "bind wide: Scope.PathIn[\"{root}/data/**\"] <- Scope.widenPathIn(path: captured)\n resume(Result.Ok(\"unreachable\"))",
            Some("E0519"),
        ),
        // Lean: ScopeLower.analyzeClauses / ScopeState.Run.enter / ScopeAccept.acceptRange。
        (
            "non-Top expression projection is unknownSource",
            "[\"{root}/data/a\"]",
            "resume(Result.Ok(Scope.pathInValue(path: captured)))",
            Some("E0519"),
        ),
    ];
    let mut rejected = Vec::new();
    for (name, index, clause, expected_error) in rows {
        // 受理行では、操作の後にも path を使って継続の区画に生存させる。
        // 非 Top の拒否行には、検査したい節とは別の射影を混ぜない。
        let retained = if index.is_empty() {
            "Scope.pathInValue(path: path)"
        } else {
            "\"/project/data/a\""
        };
        let source = format!(
            r#"import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.Process
import Benitoite.Unofficial.IO.File
function sample(path: Scope.PathIn{index}) -> Result[String, IOError] uses File.Read{index}
 return handle
  bind answer <- File.readTextIn(path: path)
  bind pad <- String.repeat(s: "allocation", n: 8)
  bind retained <- {retained}
  if String.characterCount(pad) = 80 and retained = "/project/data/a" then answer else Result.Ok("wrong retained path") end if
 with
 case File.readTextIn(captured) ->
  bind pad <- String.repeat(s: "clause", n: 8)
  if String.characterCount(pad) = 48 then
   {clause}
  else Result.Ok("wrong clause padding") end if
 end handle
end function
function main() -> Result[Unit, String] uses Process.Environment, File.Read{index}
 bind bases <- Process.pathBases()
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{{root}}/data/a", path: "a")
 return match checked with
 case Result.Error(_) -> Result.Error("At failed")
 case Result.Ok(path) ->
  bind input: Scope.PathIn{index} <- Scope.widenPathIn(path: path)
  match sample(path: input) with
  case Result.Ok(text) -> Result.Error(text)
  case Result.Error(_) -> Result.Error("handler failed")
  end match
 end match
end function"#
        );
        let checked = pipeline::check_text(
            "retained-handler.bnt",
            source.as_bytes(),
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        );
        if let Some(expected) = expected_error {
            let actual: Vec<_> = checked
                .diagnostics
                .iter()
                .filter(|d| d.is_error())
                .map(|d| d.code.unwrap().info().id)
                .collect();
            if actual != [expected] {
                rejected.push(format!(
                    "{name}: expected {expected}, got {:?}",
                    checked.diagnostics
                ));
            }
            if expected == "E0519" {
                assert!(
                    checked.diagnostics.iter().filter(|d| d.is_error()).all(
                        |d| matches!(d.data.as_deref(), Some(benitoite_core::diag::data::DiagData::Scope(data))
                            if data.reason == benitoite_core::diag::data::ScopeReason::UnknownSource)
                    ),
                    "{name}: {:?}",
                    checked.diagnostics
                );
            }
            continue;
        }
        if checked.error_count() != 0 {
            rejected.push(format!("{name}: {:?}", checked.diagnostics));
            continue;
        }
        let program = checked.program.unwrap();
        let core = pipeline::desugar_checked(&program).unwrap();
        assert!(
            benitoite_core::ir::check::check_program(&core).is_empty(),
            "{name}"
        );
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
                            Some(Path::parse("/home").unwrap()),
                            None,
                            None,
                            None,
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
            assert_eq!(end.end, EndKind::MainError, "{name}, {mode:?}: {end:?}");
            assert_eq!(
                end.main_error.as_deref(),
                Some("/project/data/a"),
                "{name}, {mode:?}: {end:?}"
            );
            assert!(end.reports.is_empty(), "{name}, {mode:?}: {end:?}");
            assert!(end.heap.collections > 0, "{name}, {mode:?}: {end:?}");
        }
    }
    assert!(rejected.is_empty(), "{}", rejected.join("\n"));
}
