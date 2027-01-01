//! 利用者のソースから評価する受け入れテスト（設計書 07-03「Test design principles」）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
use super::eval::Machine;
use super::*;
use benitoite_core::ir::desugar::test_support::desugar_files;
use benitoite_std::builtins::funcs::fixed_io::FixedIo;
use benitoite_vm::runtime::io::services::RunInput;
use benitoite_vm::runtime::{RuntimeError, Stream};
use std::path::PathBuf;

// 作成時の関門: run の結果・出力・由来位置を、言語仕様から決めた期待値で確かめる。
// 値の変換のテストだけでは、継続・ストア・ガード・辞書の退行を捕まえない。
// 入力には本物の脱糖までの各段を使い、公開の範囲は増やさない。
// 最大の継続長と Lazy の更新数だけは cfg(test) の内部の記録で確かめる。
fn compile(source: &str) -> CoreProgram {
    desugar_files(&[("main.bnt", source)], true).3
}
fn io() -> FixedIo {
    FixedIo::new(RunInput {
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
        script_directory: PathBuf::from("."),
        working_directory: PathBuf::from("."),
    })
}
fn execute(source: &str) -> (RefOutcome, String) {
    let p = compile(source);
    let mut io = io();
    let out = run(&p, &mut io);
    assert_eq!(io.take_internal_error(), None);
    let text = io
        .take_output()
        .into_iter()
        .map(|(stream, bytes)| {
            assert_eq!(stream, Stream::Stdout);
            String::from_utf8(bytes).unwrap()
        })
        .collect();
    (out, text)
}
fn ok(source: &str, expected: &str) {
    let (out, text) = execute(source);
    assert_eq!(out, RefOutcome::Finished(MainOutcome::Ok));
    assert_eq!(text, expected);
}
const CONSOLE: &str = "import Benitoite.Unofficial.IO.Console\n";
#[test]
fn main_results_and_missing_main() {
    for (body, expected) in [
        ("()", MainOutcome::Ok),
        ("Result.Ok(())", MainOutcome::Ok),
        ("Result.Error(\"bad\")", MainOutcome::Error("bad".into())),
    ] {
        let ty = if body == "()" {
            "Unit"
        } else {
            "Result[Unit, String]"
        };
        assert_eq!(
            execute(&format!(
                "function main() -> {ty}\n return {body}\nend function\n"
            ))
            .0,
            RefOutcome::Finished(expected)
        );
    }
    let p = desugar_files(
        &[("main.bnt", "function helper() -> Unit\n ()\nend function\n")],
        false,
    )
    .3;
    assert!(matches!(
        run(&p, &mut io()),
        RefOutcome::Stopped {
            stop: Stop::Internal(_),
            origin: None,
            ..
        }
    ));
}
#[test]
fn io_order_closure_capture_and_constant_references() {
    ok(
        &format!(
            "{CONSOLE}{}",
            r#"
const answer: Integer = 40 + 2
function first() -> Integer
 return answer
end function
function second() -> Integer
 return answer
end function
function apply(f: function(x: Integer) -> Integer, x: Integer) -> Integer
 return f(x)
end function
function main() -> Unit uses Console.Write
 Console.writeLine("a")
 Console.writeLine("b")
 bind n <- first()
 bind f <- lambda(x) return n + x end lambda
 Console.writeLine("${apply(f: f, x: second())}")
end function
"#
        ),
        "a\nb\n84\n",
    );
}
#[test]
fn deep_calls_use_the_explicit_continuation() {
    for (expression, expected, bound) in [
        ("count(n - 1)", "0\n", Some(16)),
        ("1 + count(n - 1)", "100000\n", None),
    ] {
        let source = format!(
            "{CONSOLE}function count(n: Integer) -> Integer\n return if n = 0 then 0 else {expression} end if\nend function\nfunction main() -> Unit uses Console.Write\n Console.writeLine(\"${{count(100000)}}\")\nend function\n"
        );
        let p = compile(&source);
        let mut io = io();
        let mut machine = Machine::new(&p).unwrap();
        assert_eq!(machine.run(&mut io), RefOutcome::Finished(MainOutcome::Ok));
        assert_eq!(
            io.take_output(),
            vec![(Stream::Stdout, expected.as_bytes().to_vec())]
        );
        if let Some(bound) = bound {
            assert!(machine.max_frames <= bound, "{}", machine.max_frames);
        } else {
            assert!(machine.max_frames >= 100000);
        }
    }
}
#[test]
fn runtime_error_reports_the_operator_origin() {
    let source = "function main() -> Unit\n bind _ <- 1 div 0\n ()\nend function\n";
    let RefOutcome::Stopped {
        stop,
        origin: Some(at),
        release_failures,
    } = execute(source).0
    else {
        panic!("expected division failure");
    };
    assert_eq!(stop, Stop::Runtime(RuntimeError::DivisionByZero));
    assert!(release_failures.is_empty());
    assert_eq!(
        &source[usize::try_from(at.start.0).unwrap()..usize::try_from(at.end.0).unwrap()],
        "1 div 0"
    );
}
#[test]
fn escape_and_try_stop_at_the_called_function_boundary() {
    ok(
        &format!(
            "{CONSOLE}{}",
            r#"
function recurse(n: Integer) -> Integer
 return if n = 0 then 7 else recurse(n - 1) end if
end function
function early(n: Integer) -> Integer
 bind value <- recurse(n)
 if value = 7 then return 11 end if
 return 99
end function
function failed() -> Result[Integer, String]
 return Result.Error("bad")
end function
function propagate() -> Result[Unit, String]
 bind _ <- try failed()
 return Result.Ok(())
end function
function main() -> Unit uses Console.Write
 Console.writeLine("${early(20) + 1}")
 match propagate() with
 case Result.Error(message) -> Console.writeLine(message)
 case Result.Ok(_) -> Console.writeLine("wrong")
 end match
end function
"#
        ),
        "12\nbad\n",
    );
}
#[test]
fn lazy_memoizes_and_reference_operations_use_the_store() {
    let source = format!(
        "{CONSOLE}{}",
        r#"
function main() -> Unit uses State, Console.Write
 bind base <- 20
 bind delayed <- lazy [base, base + 1] end lazy
 bind a <- Lazy.force(delayed)
 bind b <- Lazy.force(delayed)
 Console.writeLine("${a = b}")
 bind cell <- Reference.new(1)
 Reference.set(reference: cell, value: 10)
 Reference.update(reference: cell, f: lambda(value) return value + 3 end lambda)
 Console.writeLine("${Reference.get(cell)}")
end function
"#
    );
    let p = compile(&source);
    let mut io = io();
    let mut m = Machine::new(&p).unwrap();
    assert_eq!(m.run(&mut io), RefOutcome::Finished(MainOutcome::Ok));
    assert_eq!(m.updates, 1);
    assert_eq!(
        io.take_output(),
        vec![
            (Stream::Stdout, b"true\n".to_vec()),
            (Stream::Stdout, b"13\n".to_vec())
        ]
    );
}
#[test]
fn deep_handlers_resume_or_discard_and_replace_builtin_operations() {
    ok(
        &format!(
            "{CONSOLE}{}",
            r#"
effect Log
 function write(message: String) -> Unit
end effect
function log() -> Integer uses Log
 write("one")
 write("two")
 return 5
end function
function main() -> Unit uses Console.Write
 bind value <- handle log() with
 case write(message) ->
  Console.writeLine(message)
  resume(())
 end handle
 Console.writeLine("${value}")
 bind other <- handle log() with case write(_) -> 9 end handle
 Console.writeLine("${other}")
 handle Console.writeLine("hidden") with
 case Console.writeLine(message) ->
  Console.writeLine("handled ${message}")
  resume(())
 end handle
 Console.writeLine("visible")
end function
"#
        ),
        "one\ntwo\n5\n9\nhandled hidden\nvisible\n",
    );
}
#[test]
fn continuation_cannot_be_resumed_twice() {
    let source = r#"
effect Ping
 function ping() -> Unit
end effect
function main() -> Unit
 handle ping() with
 case ping() ->
  bind _ <- if true then resume(()) else () end if
  if true then resume(()) else () end if
 end handle
end function
"#;
    assert!(matches!(
        execute(source).0,
        RefOutcome::Stopped {
            stop: Stop::Runtime(RuntimeError::ContinuationResumedTwice),
            origin: Some(_),
            ..
        }
    ));
}
#[test]
fn match_skips_guarded_arm_alternatives_and_checks_ranges_and_lists() {
    ok(
        &format!(
            "{CONSOLE}{}",
            r#"
function choose(xs: List[Integer]) -> Integer
 return match xs with
 case [x, 0, ..], [.., 0, x] if x > 0 -> x
 case [0, ..rest] -> List.length(rest)
 case [.., last] -> last
 case [] -> -1
 end match
end function
function letter(c: Character) -> String
 return match c with
 case 'a'..'z' -> "lower"
 case _ -> "other"
 end match
end function
function main() -> Unit uses Console.Write
 Console.writeLine("${choose([0, 0, 7])}")
 Console.writeLine("${choose([-1, 7])}")
 Console.writeLine("${choose([3, 0, 4])}")
 Console.writeLine("${choose([0, 5])}")
 Console.writeLine("${choose([])}")
 Console.writeLine(letter('a'))
 Console.writeLine(letter('z'))
 Console.writeLine(letter('A'))
end function
"#
        ),
        "2\n7\n3\n5\n-1\nlower\nlower\nother\n",
    );
}
#[test]
fn record_updates_and_methods_select_each_implementation() {
    ok(
        &format!(
            "{CONSOLE}{}",
            r#"
record Person
 name: String
 age: Integer
end record
trait Base[T]
 function label(x: T) -> String
end trait
trait Derived[T: Base]
 function extra(x: T) -> String
end trait
implement Base[Integer]
 function label(x: Integer) -> String
  return "integer ${x}"
 end function
end implement
implement Derived[Integer]
 function extra(x: Integer) -> String
  return "int"
 end function
end implement
implement Base[String]
 function label(x: String) -> String
  return "string ${x}"
 end function
end implement
implement Derived[String]
 function extra(x: String) -> String
  return "str"
 end function
end implement
trait BoxLabel[T]
 function label(x: T) -> String
end trait
implement[T: Base] BoxLabel[Option[T]]
 function label(x: Option[T]) -> String
  bind f <- Base.label
  return match x with
  case Option.Some(value) -> f(value)
  case Option.None -> "none"
  end match
 end function
end implement
function describe[T: Derived](x: T) -> String
 return Base.label(x) + ":" + Derived.extra(x)
end function
function main() -> Unit uses Console.Write
 bind p <- Person(age: 2, name: "Ada")
 bind q <- Person(..p, age: 3)
 Console.writeLine(Person.name(q))
 Console.writeLine("${Person.age(q)}")
 Console.writeLine("${Person.age(p)}")
 Console.writeLine(describe(5))
 Console.writeLine(describe("s"))
 Console.writeLine(BoxLabel.label(Option.Some(8)))
 Console.writeLine(BoxLabel.label(Option.Some("captured")))
end function
"#
        ),
        "Ada\n3\n2\ninteger 5:int\nstring s:str\ninteger 8\nstring captured\n",
    );
}
#[test]
fn task_calls_are_explicitly_unsupported() {
    assert_eq!(execute("function main() -> Unit uses State\n bind _ <- Task.all([lambda() return 1 end lambda])\n ()\nend function\n").0,RefOutcome::Unsupported("Task.all".into()));
}

use benitoite_vm::runtime::{ResourceKind, heap::Value as HeapValue};
use benitoite_vm::vm::builtin_iface::{ExitStatus, IoReply, OsResource, StateReply, builtin};
use std::any::Any;
use std::io::Write;

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target");
        std::fs::create_dir_all(&base).unwrap();
        for n in 0..1000 {
            let path = base.join(format!("f14-resources-{}-{n}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => panic!("{e}"),
            }
        }
        panic!("no temporary directory")
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        // 巻き戻しの途中で二度目の panic を起こさない。
        let _removed = std::fs::remove_dir_all(&self.0);
    }
}
#[derive(Debug)]
struct Resource {
    path: PathBuf,
    name: String,
}
impl OsResource for Resource {
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    fn release(self: Box<Self>) -> Result<(), String> {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|e| e.to_string())?;
        writeln!(file, "{}", self.name).map_err(|e| e.to_string())?;
        if self.name.ends_with('!') {
            Err(self.name.clone())
        } else {
            Ok(())
        }
    }
}
builtin! {
    /// 終了の遷移を本物の型付きの包みで確かめる。
    name = "Benitoite.IO.Process.exit",
    io fn exit(ctx, status:i64) -> IoReply<'e> {
        let _=ctx;
        Ok(IoReply::Exit(ExitStatus(u8::try_from(status).unwrap())))
    }
}
builtin! {
    /// リソースの OS の依存だけを差し替える。
    name = "Benitoite.IO.File.openReader",
    io fn open_reader(ctx, name: &'c str) -> IoReply<'e> {
        let mut ctx = ctx;
        let resource=Resource {path:ctx.services().script_directory().join("released"),name:name.into()};
        let id=ctx.services().register_resource(ResourceKind::FileReader,Box::new(resource),None);
        Ok(IoReply::Done(ctx.alloc_fields(benitoite_vm::runtime::heap::FieldsKind::Ctor,benitoite_core::builtin_catalog::table::tags::RESULT_OK,&[HeapValue::Resource(id)])?))
    }
}
builtin! {
    /// 明示した解放と with の解放が重ならないことを確かめる（設計書 01-10）。
    name = "IO.File.closeReader",
    state fn close_reader(ctx, id:benitoite_vm::runtime::heap::ResourceId) -> StateReply<'e> {
        let mut ctx = ctx;
        ctx.services().begin_release(id)?;
        Ok(StateReply::Done(ctx.alloc_fields(benitoite_vm::runtime::heap::FieldsKind::Ctor,benitoite_core::builtin_catalog::table::tags::RESULT_OK,&[HeapValue::Unit])?))
    }
}
fn with_overrides(p: &CoreProgram) -> Machine<'_> {
    let mut m = Machine::new(p).unwrap();
    for decl in [&exit::DECL, &open_reader::DECL, &close_reader::DECL] {
        m.bridge.overrides.insert(
            benitoite_core::builtin_catalog::lookup_builtin(decl.name).unwrap(),
            decl,
        );
    }
    m
}
const RESOURCE_IMPORTS: &str = r#"
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.IO.Process
function open(name: String) -> Result[File.Reader, String] uses File.Read
 return match File.openReader(name) with
 case Result.Ok(r) -> Result.Ok(r)
 case Result.Error(_) -> Result.Error("open failed")
 end match
end function
"#;
fn resource_run(source: &str) -> (RefOutcome, String, String) {
    let dir = Directory::new();
    let p = compile(source);
    let mut io = FixedIo::new(RunInput {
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
        script_directory: dir.0.clone(),
        working_directory: dir.0.clone(),
    });
    let result = with_overrides(&p).run(&mut io);
    assert_eq!(io.take_internal_error(), None);
    let output = io
        .take_output()
        .into_iter()
        .map(|(_, bytes)| String::from_utf8(bytes).unwrap())
        .collect();
    let releases = std::fs::read_to_string(dir.0.join("released")).unwrap_or_default();
    (result, output, releases)
}
// 作成時の関門: 終了・解放は外部の操作の順と停止の理由として観察する。
// 外部操作の差し替えの表だけを用い、継続や解放の順をテストダブルには実装しない。
#[test]
fn process_exit_keeps_output_and_requested_status() {
    let (out, output, _) = resource_run(&format!(
        "{RESOURCE_IMPORTS}function main() -> Unit uses Console.Write, Process.Exit\n Console.writeLine(\"before\")\n Process.exit(3)\n Console.writeLine(\"after\")\nend function\n"
    ));
    assert_eq!(output, "before\n");
    assert_eq!(
        out,
        RefOutcome::Exited {
            status: 3,
            die_failure: None,
            release_failures: vec![]
        }
    );
}
#[test]
fn releases_run_once_inside_out_on_each_kind_of_unwinding() {
    for (body, kind) in [
        ("Result.Ok(())", "return"),
        (
            "if true then return Result.Ok(()) end if\nResult.Ok(())",
            "escape",
        ),
        ("bind _ <- 1 div 0\nResult.Ok(())", "error"),
        ("Process.exit(3)", "exit"),
        ("bind _ <- File.closeReader(inner)\nResult.Ok(())", "close"),
    ] {
        let source = format!(
            "{RESOURCE_IMPORTS}function main() -> Result[Unit, String] uses File.Read, State, Process.Exit\n return with outer = try open(\"outer\"), inner = try open(\"inner\") do\n {body}\n end with\nend function\n"
        );
        let (out, _, releases) = resource_run(&source);
        assert_eq!(releases, "inner\nouter\n", "{kind}");
        match kind {
            "error" => assert!(
                matches!(out, RefOutcome::Stopped { stop: Stop::Runtime(RuntimeError::DivisionByZero), release_failures, .. } if release_failures.is_empty())
            ),
            "exit" => assert_eq!(
                out,
                RefOutcome::Exited {
                    status: 3,
                    die_failure: None,
                    release_failures: vec![]
                }
            ),
            _ => assert_eq!(out, RefOutcome::Finished(MainOutcome::Ok)),
        }
    }
}
#[test]
fn discarded_nested_continuations_release_their_resources() {
    // 外側が内側の節を捕まえる版は、drop の枠の中にも未使用の継続を含む。
    // 正常な終わりだけでは、escape・停止・終了が drop の枠を通るときの解放漏れを捕まえない。
    for (body, kind) in [
        ("abort()\nresume(())", "return"),
        (
            "if true then return Result.Ok(()) end if\nresume(())",
            "escape",
        ),
        ("bind _ <- 1 div 0\nresume(())", "error"),
        ("Process.exit(3)\nresume(())", "exit"),
    ] {
        let source = format!(
            "{RESOURCE_IMPORTS}{}",
            r#"
effect Outer
 function abort() -> Unit
end effect
effect Inner
 function pause() -> Unit
end effect
function main() -> Result[Unit, String] uses File.Read, State, Process.Exit
 return handle
  with outer = try open("outer") do
   handle
    with inner = try open("inner") do
     pause()
     Result.Ok(())
    end with
   with
    case pause() ->
     BODY
   end handle
  end with
 with
 case abort() -> Result.Ok(())
 end handle
end function
"#
            .replace("BODY", body)
        );
        let (out, _, releases) = resource_run(&source);
        assert_eq!(releases, "inner\nouter\n", "{kind}");
        match kind {
            "error" => assert!(
                matches!(out, RefOutcome::Stopped { stop: Stop::Runtime(RuntimeError::DivisionByZero), release_failures, .. } if release_failures.is_empty()),
                "{kind}"
            ),
            "exit" => assert_eq!(
                out,
                RefOutcome::Exited {
                    status: 3,
                    die_failure: None,
                    release_failures: vec![]
                },
                "{kind}"
            ),
            _ => assert_eq!(out, RefOutcome::Finished(MainOutcome::Ok), "{kind}"),
        }
    }
}
#[test]
fn release_failures_preserve_primary_stop_exit_and_order() {
    for (body, kind) in [
        ("Result.Ok(())", "release"),
        ("return Result.Ok(())", "escape"),
        ("bind _ <- 1 div 0\nResult.Ok(())", "error"),
        ("Process.exit(3)", "exit"),
    ] {
        let source = format!(
            "{RESOURCE_IMPORTS}function main() -> Result[Unit, String] uses File.Read, State, Process.Exit\n return with outer = try open(\"outer!\"), inner = try open(\"inner!\") do\n {body}\n end with\nend function\n"
        );
        let (out, _, releases) = resource_run(&source);
        assert_eq!(releases, "inner!\nouter!\n");
        let failures = match out {
            RefOutcome::Stopped {
                stop,
                origin,
                mut release_failures,
            } => {
                assert!(origin.is_some());
                if kind == "error" {
                    assert_eq!(stop, Stop::Runtime(RuntimeError::DivisionByZero));
                } else {
                    let Stop::Runtime(RuntimeError::ReleaseFailed(mut first)) = stop else {
                        panic!("{stop:?}")
                    };
                    first.append(&mut release_failures);
                    release_failures = first;
                }
                release_failures
            }
            RefOutcome::Exited {
                status,
                die_failure,
                release_failures,
            } => {
                assert_eq!(die_failure, None);
                assert_eq!(kind, "exit");
                assert_eq!(status, 3);
                release_failures
            }
            out @ (RefOutcome::Finished(_) | RefOutcome::Unsupported(_)) => panic!("{out:?}"),
        };
        let expected = vec!["inner!", "outer!"];
        assert_eq!(
            failures
                .iter()
                .map(|f| f.reason.as_str())
                .collect::<Vec<_>>(),
            expected
        );
        assert!(
            failures
                .iter()
                .all(|f| f.kind == ResourceKind::FileReader && f.opened_at.is_none())
        );
    }
}

// 関門: 言語の深い呼び出しの末端でも、通常のテストのスタックで Wasm を呼べる。
// ゴールデンの差分の段は大きなスタックを持つので、この不足を捕まえられない。
#[test]
fn external_call_after_deep_language_calls_fits_the_test_stack() {
    let bytes = wat::parse_str(r#"(component
        (core module $m (func (export "add") (param i64 i64) (result i64) local.get 0 local.get 1 i64.add))
        (core instance $i (instantiate $m))
        (func (export "add") (param "a" s64) (param "b" s64) (result s64)
            (canon lift (core func $i "add"))))"#).unwrap();
    let source = r#"@external("wasm", "add.wasm", "add")
function add(a: Integer, b: Integer) -> Integer
function count(n: Integer) -> Integer
  if n = 0 then return add(a: 20, b: 22) end if
  return 1 + count(n - 1)
end function
function main() -> Result[Unit, String]
  if count(10000) = 10042 then return Result.Ok(()) end if
  return Result.Error("incorrect result")
end function
"#;
    let checked = benitoite_core::pipeline::check_files_with_externals(
        &[("main.bnt", source.as_bytes()), ("add.wasm", &bytes)],
        benitoite_core::pipeline::CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
        &benitoite_wasmhost::external::WasmChecker,
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let core = benitoite_core::pipeline::desugar_checked(&checked.program.unwrap()).unwrap();
    assert_eq!(run(&core, &mut io()), RefOutcome::Finished(MainOutcome::Ok));
}

// 作成時の関門: const の読み込みから複合値の組み込み呼び出しまでを参照実行で通す。
// コード生成と VM の試験は、参照実行器の定数の分岐漏れを検出できない。
#[test]
fn width_constant_collections_reach_reference_builtin_calls() {
    ok(
        include_str!("../../../benitoite-cli/testdata/eval/width-constants.bnt"),
        "3\n3\n3\n3\n3\n3\n6\n",
    );
}

#[path = "exit_report_tests.rs"]
mod exit_report_tests;

#[test]
fn operation_dictionaries_are_passed_and_captured_by_clause_lambdas() {
    ok(
        &format!(
            "{CONSOLE}{}",
            r#"
import Benitoite.Trait
effect Render
 function render[T: Trait.Show](value: T) -> String
end effect
function main() -> Unit uses Console.Write
 bind text <- handle
  render([42, 7]) + render("ok")
 with
 case render(value) ->
  bind show <- lambda() return Trait.Show.show(value) end lambda
  bind suffix <- String.repeat(s: "!", n: 3)
  bind rest <- resume(show())
  rest + suffix
 end handle
 Console.writeLine(text)
end function
"#
        ),
        "[42, 7]\"ok\"!!!!!!\n",
    );
}

// 関門: 開いた範囲の拒否を外した後も、未束縛の番号と列の個数の不一致は実行の入口で止める。
#[test]
fn range_bindings_are_checked_at_execution() {
    use benitoite_core::ir::core_ir::{CompKind, ValKind};
    use benitoite_core::types::builtin::RangeIndex;
    let source = "import Benitoite.Unofficial.Scope\nfunction size[range R: path](p: Scope.PathIn[R]) -> Integer\n  return 1\nend function\nfunction caller[range R: path](p: Scope.PathIn[R]) -> Integer\n  return size(p: p)\nend function\nfunction main() -> Unit\n  match Scope.checkPathIn(pattern: \"/tmp/**\", path: \"/tmp/x\") with\n    case Result.Ok(p) -> bind _ <- caller(p: p)\n    case Result.Error(_) -> ()\n  end match\nend function";
    for (row, replacement, expected) in [
        ("valid open argument", vec![RangeIndex::var(0)], ""),
        (
            "unbound parameter",
            vec![RangeIndex::var(u32::MAX)],
            "unbound reference range variable",
        ),
        (
            "unbound clause",
            vec![RangeIndex::clause_var(
                benitoite_core::base::NodeId(u32::MAX),
                0,
                benitoite_core::types::scope::Kind::Path,
            )],
            "unbound reference range variable",
        ),
        (
            "missing argument",
            vec![],
            "function range argument count mismatch",
        ),
        (
            "excess arguments",
            vec![RangeIndex::TOP, RangeIndex::TOP],
            "function range argument count mismatch",
        ),
    ] {
        let mut p = compile(source);
        let def = p.defs.iter_mut().find(|def| def.name == "caller").unwrap();
        fn replace_ranges(
            comp: &mut benitoite_core::ir::core_ir::Comp,
            replacement: &[RangeIndex],
        ) -> bool {
            match &mut comp.kind {
                CompKind::Let { bound, body, .. } => {
                    replace_ranges(bound, replacement) || replace_ranges(body, replacement)
                }
                CompKind::App { func, .. } => {
                    let ValKind::TopFn { ranges, .. } = &mut func.kind else {
                        return false;
                    };
                    *ranges = replacement.to_vec();
                    true
                }
                CompKind::BuilderLet { .. }
                | CompKind::BuilderOp { .. }
                | CompKind::Return(_)
                | CompKind::Method(_)
                | CompKind::If { .. }
                | CompKind::Match { .. }
                | CompKind::Escape(_)
                | CompKind::Use { .. }
                | CompKind::Lazy { .. }
                | CompKind::Handle(_)
                | CompKind::Resume { .. } => false,
            }
        }
        assert!(replace_ranges(&mut def.body, &replacement));
        let out = run(&p, &mut io());
        if expected.is_empty() {
            assert_eq!(out, RefOutcome::Finished(MainOutcome::Ok), "{row}");
        } else {
            assert!(
                matches!(out, RefOutcome::Stopped { stop: Stop::Internal(ref message), .. } if message == expected),
                "{row}: {out:?}"
            );
        }
    }
}

// 関門: 閉じた範囲だけを渡す呼び出しは、これまでどおり実行できる。
#[test]
fn closed_range_call_still_runs_in_the_reference_interpreter() {
    let source = "import Benitoite.Unofficial.Scope\nfunction size[range R: path](p: Scope.PathIn[R]) -> Integer\n  return 1\nend function\nfunction main() -> Unit\n  match Scope.checkPathIn(pattern: \"/tmp/**\", path: \"/tmp/x\") with\n    case Result.Ok(p) -> bind _ <- size(p: p)\n    case Result.Error(_) -> ()\n  end match\nend function";
    let p = compile(source);
    assert!(
        matches!(run(&p, &mut io()), RefOutcome::Finished(MainOutcome::Ok)),
        "closed range call must run"
    );
}

// 関門: 外部 IO だけを置き換え、範囲の列・出力の全体・終了状態を VM の両実行方式と比較する。
fn range_observation_source(body: &str) -> String {
    format!(
        r#"
import Benitoite.Trait
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File
function readUnder[range R: path](path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]
 return File.readTextIn(path: path)
end function
function forward[range R: path](path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]
 return readUnder(path: path)
end function
function both[range R: path, range S: path](a: Scope.PathIn[R], b: Scope.PathIn[S]) -> Result[String, IOError] uses File.Read[R], File.Write[S]
 bind first <- try readUnder(path: a)
 bind _ <- try File.writeTextIn(path: b, text: first)
 return Result.Ok(first)
end function
function reader[range R: path](path: Scope.PathIn[R]) -> (function(path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R])
 bind select <- lambda(f: function(path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]) -> (function(path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R])
  return f
 end lambda
 return select(f: readUnder)
end function
function builtinReader[range R: path](witness: Scope.PathIn[R]) -> (function(path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R])
 return File.readTextIn(path: _)
end function
function capturedReader[range R: path](path: Scope.PathIn[R]) -> (function() -> Result[String, IOError] uses File.Read[R])
 return lambda() -> Result[String, IOError] uses File.Read[R]
 return File.readTextIn(path: path)
 end lambda
end function
function main() -> Result[Unit, String] uses File.Read, File.Write
 bind a: Scope.PathIn["/a/**"] <- try Scope.checkPathIn(pattern: "/a/**", path: "/a/x") |> Result.mapError(r: _, f: lambda(error) return "scope a" end lambda)
 bind b: Scope.PathIn["/b/**"] <- try Scope.checkPathIn(pattern: "/b/**", path: "/b/x") |> Result.mapError(r: _, f: lambda(error) return "scope b" end lambda)
 {body}
end function
"#
    )
}

fn observed_ranges(ctx: &mut benitoite_vm::vm::builtin_iface::IoCtx<'_, '_>) -> String {
    ctx.ranges().iter().map(|r| r.suffix()).collect()
}

fn observed_range_result<'e>(
    ctx: &mut benitoite_vm::vm::builtin_iface::IoCtx<'_, 'e>,
    text: &str,
) -> Result<HeapValue<'e>, Stop> {
    let text = ctx.alloc_str(text, "range observation")?;
    ctx.alloc_fields(
        benitoite_vm::runtime::heap::FieldsKind::Ctor,
        benitoite_core::builtin_catalog::table::tags::RESULT_OK,
        &[text],
    )
}

benitoite_vm::vm::builtin_iface::builtin! {
    /// 書き込みの範囲は出力に残し、署名どおり Ok(Unit) を返す。
    name = "Benitoite.IO.File.writeTextIn",
    io fn observe_write_ranges(ctx, _path: HeapValue<'e>, _text: &'c str) -> benitoite_vm::vm::builtin_iface::IoReply<'e> {
        let mut ctx = ctx;
        let text = observed_ranges(&mut ctx);
        assert!(ctx.services().write_output(Stream::Stdout, &text)?.is_none());
        let result = ctx.alloc_fields(
            benitoite_vm::runtime::heap::FieldsKind::Ctor, benitoite_core::builtin_catalog::table::tags::RESULT_OK, &[HeapValue::Unit],
        )?;
        Ok(benitoite_vm::vm::builtin_iface::IoReply::Done(result))
    }
}

benitoite_vm::vm::builtin_iface::builtin! {
    /// 外部の読み取りを範囲の列の観測へ置き換える。
    name = "Benitoite.IO.File.readTextIn",
    io fn observe_read_ranges(ctx, _path: HeapValue<'e>) -> benitoite_vm::vm::builtin_iface::IoReply<'e> {
        let mut ctx = ctx;
        let text = observed_ranges(&mut ctx);
        Ok(benitoite_vm::vm::builtin_iface::IoReply::Done(observed_range_result(&mut ctx, &text)?))
    }
}

benitoite_vm::vm::builtin_iface::builtin! {
    /// 開始時と完了時に、枠から解決した列をそれぞれ観測する。
    name = "Benitoite.IO.File.readTextIn",
    io fn wait_read_ranges(ctx, _path: HeapValue<'e>) -> benitoite_vm::vm::builtin_iface::IoReply<'e> {
        use benitoite_vm::vm::builtin_iface::{IoReply, IoWait, Lend, WorkerWait};
        let mut ctx = ctx;
        let before = observed_ranges(&mut ctx);
        Ok(IoReply::Wait(IoWait::Worker(WorkerWait::new(
            Lend::Nothing, move |_| before, complete_range_observation,
        ))))
    }
}

fn complete_range_observation<'e>(
    ctx: &mut benitoite_vm::vm::builtin_iface::IoCtx<'_, 'e>,
    before: String,
    args: &[HeapValue<'e>],
) -> Result<HeapValue<'e>, Stop> {
    assert_eq!(args.len(), 1);
    // 開始時の列から完了時の列を作らず、両方を独立に結果へ含める。
    let after = observed_ranges(ctx);
    observed_range_result(ctx, &(before + "/" + &after))
}

fn run_range_observation(
    source: &str,
    decl: &'static benitoite_vm::vm::builtin_iface::BuiltinDecl,
) -> Vec<(benitoite_vm::vm::VmStep, String)> {
    run_range_comparison(source, Some(decl))
}

fn run_range_comparison(
    source: &str,
    decl: Option<&'static benitoite_vm::vm::builtin_iface::BuiltinDecl>,
) -> Vec<(benitoite_vm::vm::VmStep, String)> {
    use benitoite_vm::runtime::heap::HeapConfig;
    use benitoite_vm::vm::{ExecMode, Vm, VmConfig, VmStep};
    let overrides: Vec<_> = decl
        .into_iter()
        .chain(decl.map(|_| &observe_write_ranges::DECL))
        .collect();
    let (load, _, types, core) = desugar_files(&[("main.bnt", source)], true);
    let program = benitoite_core::pipeline::compile(
        &core,
        std::sync::Arc::new(load.sources),
        &types.narrowed,
    )
    .unwrap();
    let mut machine = Machine::new(&core).unwrap();
    for &decl in &overrides {
        machine.bridge.overrides.insert(
            benitoite_core::builtin_catalog::lookup_builtin(decl.name).unwrap(),
            decl,
        );
    }
    let mut ref_io = io();
    let ref_outcome = machine.run(&mut ref_io);
    assert_eq!(ref_io.take_internal_error(), None);
    let ref_output = ref_io.take_output();
    benitoite_core::bytecode::verify::verify(&program).unwrap();
    [ExecMode::Direct, ExecMode::Request]
        .into_iter()
        .map(|mode| {
            let mut vm = Vm::new(
                &program,
                VmConfig::default(),
                HeapConfig::default(),
                benitoite_std::builtins::funcs::PARTS,
                None,
            );
            vm.start_main().unwrap();
            let mut services = benitoite_vm::vm::dispatch::test_support::TestIo::new(RunInput {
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
                script_directory: PathBuf::from("."),
                working_directory: PathBuf::from("."),
            });
            for &decl in &overrides {
                services.rt.builtin_overrides.insert(
                    benitoite_core::builtin_catalog::lookup_builtin(decl.name).unwrap(),
                    decl,
                );
            }
            loop {
                match vm.run(services.runtime(mode)) {
                    VmStep::Requests(ids) => {
                        for id in ids {
                            vm.serve_request(&mut services.rt, id);
                        }
                    }
                    step @ (VmStep::Finished(_) | VmStep::Stopped(_)) => {
                        let output = services.take_output();
                        assert_eq!(ref_output, output, "complete output, mode={mode:?}");
                        let VmStep::Finished(outcome) = &step else {
                            panic!("unexpected VM stop: {step:?}");
                        };
                        assert_eq!(
                            ref_outcome,
                            RefOutcome::Finished(outcome.clone()),
                            "mode={mode:?}"
                        );
                        let text = output
                            .into_iter()
                            .flat_map(|(stream, bytes)| {
                                assert_eq!(stream, Stream::Stdout);
                                bytes
                            })
                            .collect();
                        break (step, String::from_utf8(text).unwrap());
                    }
                }
            }
        })
        .collect()
}
fn hidden_ranges_reach_builtin_in_order() {
    for (row, body, expected, output) in [
        (
            "same call site",
            r#"bind first <- try forward(path: a) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 bind second <- try forward(path: b) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 return Result.Error(first + second)"#,
            "[\"/a/**\"][\"/b/**\"]",
            "",
        ),
        (
            "two parameters",
            r#"bind first <- try both(a: a, b: b) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 bind second <- try both(a: b, b: a) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 return Result.Error(first + second)"#,
            "[\"/a/**\"][\"/b/**\"]",
            "[\"/b/**\"][\"/a/**\"]",
        ),
        (
            "function values reversed",
            r#"bind first <- reader(path: a)
 bind second <- reader(path: b)
 bind x <- try second(path: b) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 bind y <- try first(path: a) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 return Result.Error(x + y)"#,
            "[\"/b/**\"][\"/a/**\"]",
            "",
        ),
        (
            "builtin values reversed",
            r#"bind first <- builtinReader(witness: a)
 bind second <- builtinReader(witness: b)
 bind x <- try second(path: b) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 bind y <- try first(path: a) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 return Result.Error(x + y)"#,
            "[\"/b/**\"][\"/a/**\"]",
            "",
        ),
        (
            "lambda captures",
            r#"bind first <- capturedReader(path: a)
 bind second <- capturedReader(path: b)
 bind x <- try second() |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 bind y <- try first() |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 return Result.Error(x + y)"#,
            "[\"/b/**\"][\"/a/**\"]",
            "",
        ),
    ] {
        for (step, observed_output) in
            run_range_observation(&range_observation_source(body), &observe_read_ranges::DECL)
        {
            assert_eq!(
                step,
                benitoite_vm::vm::VmStep::Finished(MainOutcome::Error(expected.into())),
                "{row}"
            );
            assert_eq!(observed_output, output, "{row}");
        }
    }
}

fn hidden_ranges_survive_io_wait() {
    let body = r#"bind first <- try forward(path: a) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 bind second <- try forward(path: b) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 return Result.Error(first + second)"#;
    for (step, output) in
        run_range_observation(&range_observation_source(body), &wait_read_ranges::DECL)
    {
        assert_eq!(
            step,
            benitoite_vm::vm::VmStep::Finished(MainOutcome::Error(
                "[\"/a/**\"]/[\"/a/**\"][\"/b/**\"]/[\"/b/**\"]".into()
            ))
        );
        assert!(output.is_empty());
    }
}

fn assert_range_observation(source: &str, expected: &str, output: &str) {
    for (step, observed_output) in run_range_observation(source, &observe_read_ranges::DECL) {
        assert_eq!(
            step,
            benitoite_vm::vm::VmStep::Finished(MainOutcome::Error(expected.into()))
        );
        assert_eq!(observed_output, output);
    }
}

fn clause_ranges_reach_builtin_in_order() {
    let source = range_observation_source(r#"
 bind text <- handle
  bind x <- try fetch(label: 1, path: a, other: b) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
  bind y <- try fetch(label: 2, path: b, other: a) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
  Result.Error(x + y)
 with
 case fetch(label, path, other) ->
  bind _ <- Trait.Show.show(label)
  bind read <- lambda() return File.readTextIn(path: path) end lambda
  bind result <- read()
  bind _ <- File.writeTextIn(path: other, text: "")
  resume(result)
 end handle
 return text
"#).replace("function main()", r#"
effect Source
 function fetch[range R: path, range S: path](label: Integer, path: Scope.PathIn[R], other: Scope.PathIn[S]) -> Result[String, IOError]
end effect
function main()"#);
    assert_range_observation(&source, "[\"/a/**\"][\"/b/**\"]", "[\"/b/**\"][\"/a/**\"]");
}

fn method_ranges_reach_builtin_in_order() {
    let source = range_observation_source(r#"
 bind x <- try Store.load(target: 1, path: a, other: b) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 bind y <- try loadUnder(target: 1, path: b, other: a) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 return Result.Error(x + y)
"#).replace("function main()", r#"
trait Store[T]
 function load[range R: path, range S: path](target: T, path: Scope.PathIn[R], other: Scope.PathIn[S]) -> Result[String, IOError] uses File.Read[R], File.Write[S]
end trait
implement Store[Integer]
 function load[range R: path, range S: path](target: Integer, path: Scope.PathIn[R], other: Scope.PathIn[S]) -> Result[String, IOError] uses File.Read[R], File.Write[S]
  bind result <- File.readTextIn(path: path)
  bind _ <- File.writeTextIn(path: other, text: "")
  return result
 end function
end implement
function loadUnder[range R: path, range S: path](target: Integer, path: Scope.PathIn[R], other: Scope.PathIn[S]) -> Result[String, IOError] uses File.Read[R], File.Write[S]
 return Store.load(target: target, path: path, other: other)
end function
function main()"#);
    assert_range_observation(&source, "[\"/a/**\"][\"/b/**\"]", "[\"/b/**\"][\"/a/**\"]");
}

fn closure_ranges_survive_reverse_calls() {
    let source = range_observation_source(r#"
 bind first <- capturedOperation(path: a)
 bind second <- capturedOperation(path: b)
 bind result <- handle
  bind x <- try second() |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
  bind y <- try first() |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
  bind z <- try readTop(pattern: "/a/**")
  Result.Error(x + y + "<" + z + ">")
 with
 case fetch(path) -> resume(File.readTextIn(path: path))
 end handle
 return result
"#).replace("function main()", r#"
effect Source
 function fetch[range R: path](path: Scope.PathIn[R]) -> Result[String, IOError]
end effect
function capturedOperation[range R: path](path: Scope.PathIn[R]) -> (function() -> Result[String, IOError] uses Source)
 return lambda() -> Result[String, IOError] uses Source
  return fetch(path: path)
 end lambda
end function
function readTop(pattern: String) -> Result[String, String] uses Source
 bind path <- try Scope.checkPathIn(pattern: pattern, path: "/a/x") |> Result.mapError(r: _, f: lambda(error) return "scope" end lambda)
 bind operation <- fetch
 bind text <- try operation(path: path) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 return Result.Ok(text)
end function
function main()"#);
    assert_range_observation(&source, "[\"/b/**\"][\"/a/**\"]<>", "");
}

fn ranges_survive_resume() {
    let source = range_observation_source(
        r#"
 bind result <- handle
  bind x <- try fetch(path: a) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
  bind y <- try fetch(path: b) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
  Result.Error(x + y)
 with
 case fetch(path) ->
  bind result <- resume(File.readTextIn(path: path))
  bind _ <- File.writeTextIn(path: path, text: "")
  result
 end handle
 return result
"#,
    )
    .replace(
        "function main()",
        r#"
effect Source
 function fetch[range R: path](path: Scope.PathIn[R]) -> Result[String, IOError]
end effect
function main()"#,
    );
    assert_range_observation(&source, "[\"/a/**\"][\"/b/**\"]", "[\"/b/**\"][\"/a/**\"]");
}

fn lazy_ranges_and_scope_rejection_match_vm() {
    let source = range_observation_source(r#"
 bind first <- builtinReader(witness: a)
 bind second <- builtinReader(witness: b)
 bind x <- try second(path: b) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 bind y <- try first(path: a) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 return Result.Error(x + y)
"#).replace("return File.readTextIn(path: _)\nend function", "bind delayed <- lazy File.readTextIn(path: _) end lazy\n return Lazy.force(delayed)\nend function");
    assert_range_observation(&source, "[\"/b/**\"][\"/a/**\"]", "");
    // 範囲に含まれない対象は、呼び出しへ進む前に既存の所属検査で拒否する。
    let rejected = range_observation_source("return Result.Ok(())")
        .replace(
            "function main()",
            "function rejectedTarget() -> String\n return \"/b/x\"\nend function\nfunction main()",
        )
        .replace("path: \"/a/x\"", "path: rejectedTarget()");
    assert_range_observation(&rejected, "scope a", "");
}

fn outer_and_clause_ranges_match_vm() {
    let source = range_observation_source(r#"
 bind x <- try withClause(a: a, b: b) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 bind y <- try withClause(a: b, b: a) |> Result.mapError(r: _, f: lambda(error) return "io" end lambda)
 return Result.Error(x + y)
"#).replace("function main()", r#"
effect Source
 function fetch[range R: path](path: Scope.PathIn[R]) -> Result[String, IOError]
end effect
function withClause[range R: path, range S: path](a: Scope.PathIn[R], b: Scope.PathIn[S]) -> Result[String, IOError] uses File.Read[R], File.Write
 return handle
  fetch(path: b)
 with
 case fetch(selected) ->
  bind result <- File.readTextIn(path: a)
  bind _ <- File.writeTextIn(path: selected, text: "")
  resume(result)
 end handle
end function
function main()"#);
    assert_range_observation(&source, "[\"/a/**\"][\"/b/**\"]", "[\"/b/**\"][\"/a/**\"]");
}

#[test]
fn open_ranges_match_vm() {
    hidden_ranges_reach_builtin_in_order();
    hidden_ranges_survive_io_wait();
    clause_ranges_reach_builtin_in_order();
    method_ranges_reach_builtin_in_order();
    closure_ranges_survive_reverse_calls();
    ranges_survive_resume();
    lazy_ranges_and_scope_rejection_match_vm();
    outer_and_clause_ranges_match_vm();
}

// 関門: 前単位と同じ実ファイルの入力で、保持対象・内容・出力・終了状態を比較する。
#[test]
fn range_parameter_execution_matches_vm() {
    let directory =
        std::env::temp_dir().join(format!("benitoite-refinterp-ranges-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let file = directory.join("input.txt");
    std::fs::write(&file, "range parameter content").unwrap();
    let path = std::fs::canonicalize(&file).unwrap();
    let path = path.to_str().unwrap();
    for (row, extra, call) in [
        ("direct", "", "bind result <- readUnder(path: path)"),
        (
            "value",
            r#"
function apply[range R: path](path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]
 bind invoke <- lambda(reader: function(path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]) -> Result[String, IOError] uses File.Read[R]
  return reader(path: path)
 end lambda
 return invoke(reader: readUnder)
end function
"#,
            "bind result <- apply(path: path)",
        ),
        (
            "nested",
            r#"
function nested[range R: path](path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]
 return readUnder(path: path)
end function
"#,
            "bind result <- nested(path: path)",
        ),
        (
            "method",
            r#"
trait Store[T]
 function load[range R: path](target: T, path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]
end trait
implement Store[Integer]
 function load[range R: path](target: Integer, path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]
  return File.readTextIn(path: path)
 end function
end implement
"#,
            "bind result <- Store.load(target: 1, path: path)",
        ),
        (
            "lambda",
            r#"
function reader[range R: path](path: Scope.PathIn[R]) -> (function() -> Result[String, IOError] uses File.Read[R])
 return lambda() -> Result[String, IOError] uses File.Read[R]
  return File.readTextIn(path: path)
 end lambda
end function
"#,
            "bind read <- reader(path: path)\n bind result <- read()",
        ),
        (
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
        ),
    ] {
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
        for (outcome, output) in run_range_comparison(&source, None) {
            assert_eq!(
                outcome,
                benitoite_vm::vm::VmStep::Finished(MainOutcome::Error(
                    "range parameter content".into()
                )),
                "{row}"
            );
            assert_eq!(output, "", "{row}");
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

#[path = "../../../benitoite-cli/tests/scoped_calls/at_instantiation.rs"]
mod at_instantiation_inputs;

// 関門: 同じ五入力で、参照側だけが範囲の具体化・捕捉・復帰を取り違える退行を捕まえる。
#[test]
fn at_static_index_matches_vm() {
    for (row, source, expected) in at_instantiation_inputs::cases() {
        for (step, output) in run_range_comparison(&source, None) {
            assert_eq!(
                step,
                benitoite_vm::vm::VmStep::Finished(MainOutcome::Error(expected.into())),
                "{row}"
            );
            assert!(output.is_empty(), "{row}: {output}");
        }
    }
}

// 関門: IR の同じ計画を独自の値で読み、結果・expected・出力を両 VM 方式と照合する。
// 組込みの単体試験だけでは、参照側の観測・捕捉・隠れた引数の接続を検査できない。
#[test]
fn refinement_check_matches_vm() {
    for (row, declarations, body, output) in [
        // Lean: RefinementCheck.run・ok・errorValue。各行は成功と拒否を含む。
        (
            "scalar",
            "type Pos = refinement(x: Integer) where 0 < x",
            r#"
  bind yes: Result[Pos, Refinement.CheckError] <- Refinement.check(value: 443)
  bind no: Result[Pos, Refinement.CheckError] <- Refinement.check(value: 0)
  bind positive <- match yes with
    case Result.Ok(x) -> x = 443
    case Result.Error(_) -> false
  end match
  bind rejected <- match no with
    case Result.Ok(_) -> false
    case Result.Error(e) -> Refinement.CheckError.expected(e) = "refinement(x: Integer) where 0 < x"
  end match
  return if positive and rejected then Result.Ok(()) else Result.Error("scalar") end if
"#,
            "",
        ),
        // Lean: RefinementCheck.accepts・Observation.measure.listLength。各行は成功と拒否を含む。
        (
            "list length",
            "type NonEmpty = refinement(xs: List[Integer]) where 0 < List.length(xs)",
            r#"
  bind yes: Result[NonEmpty, Refinement.CheckError] <- Refinement.check(value: [1])
  bind no: Result[NonEmpty, Refinement.CheckError] <- Refinement.check(value: [])
  return if isOk(yes) and not isOk(no) then Result.Ok(()) else Result.Error("list") end if
"#,
            "",
        ),
        // Lean: RefinementCheck.accepts・Pred.evalClosed の regexMatch の原子。
        (
            "string pattern",
            r#"type Lower = refinement(s: String) where String.matches(text: s, pattern: "[a-z]+")"#,
            r#"
  bind yes: Result[Lower, Refinement.CheckError] <- Refinement.check(value: "abc")
  bind no: Result[Lower, Refinement.CheckError] <- Refinement.check(value: "ab1")
  return if isOk(yes) and not isOk(no) then Result.Ok(()) else Result.Error("string pattern") end if
"#,
            "",
        ),
        // Lean: RefinementCheck.accepts・RecordDecl.refinement。各行は成功と拒否を含む。
        (
            "record",
            r#"record Span
  low: Integer
  high: Integer
end record
type Ordered = refinement(s: Span) where Span.low(s) <= Span.high(s)"#,
            r#"
  bind yes: Result[Ordered, Refinement.CheckError] <- Refinement.check(value: Span(low: 1, high: 2))
  bind no: Result[Ordered, Refinement.CheckError] <- Refinement.check(value: Span(low: 2, high: 1))
  return if isOk(yes) and not isOk(no) then Result.Ok(()) else Result.Error("record") end if
"#,
            "",
        ),
        // Lean: RefinementCheck.delta（値の評価は一度）。各行は成功と拒否を含む。
        (
            "evaluated once",
            r#"function value(n: Integer) -> Integer uses Console.Write
  Console.writeLine("value")
  return n
end function"#,
            r#"
  bind yes: Result[refinement(x: Integer) where 0 < x, Refinement.CheckError] <- Refinement.check(value: value(n: 443))
  bind no: Result[refinement(x: Integer) where 0 < x, Refinement.CheckError] <- Refinement.check(value: value(n: 0))
  return if isOk(yes) and not isOk(no) then Result.Ok(()) else Result.Error("once") end if
"#,
            "value\nvalue\n",
        ),
        // Lean: RefinementCheck.accepts（呼び出しごとの代入）。各行は成功と拒否を含む。
        (
            "runtime environment",
            r#"function bounded(n: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError]
  return Refinement.check(value: 4)
end function"#,
            r#"
  bind checked0 <- bounded(n: 5)
  bind checked1 <- bounded(n: 3)
  return if isOk(checked0) and not isOk(checked1) then Result.Ok(()) else Result.Error("environment") end if
"#,
            "",
        ),
        // Lean: RefinementCheck.delta（検査関数値が環境を捕捉）。各行は成功と拒否を含む。
        (
            "captured environment",
            r#"function make(n: Integer) -> function(value: Integer) -> Boolean
  bind f: function(value: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError] <- Refinement.check
  return lambda(value: Integer) -> Boolean
    bind result <- f(value: value)
    return isOk(result)
  end lambda
end function"#,
            r#"
  bind yes <- make(n: 5)
  bind no <- make(n: 3)
  return if yes(value: 4) and not no(value: 4) then Result.Ok(()) else Result.Error("capture") end if
"#,
            "",
        ),
        // Lean: RefinementCheck.accepts（sort? = none）・Ty.refineNorm。各行は成功と拒否を含む。
        (
            "none sort target",
            r#"type Pos = refinement(x: Integer) where 0 < x
function sized[T](xs: List[T], value: T) -> Result[refinement(x: T) where 0 < List.length(xs), Refinement.CheckError]
  return Refinement.check(value: value)
end function
function functionSized(n: Integer, value: function(x: Integer) -> Integer) -> Result[refinement(g: (function(x: Integer) -> Integer)) where 0 < n, Refinement.CheckError]
  return Refinement.check(value: value)
end function
function identity(x: Integer) -> Integer
  return x
end function"#,
            r#"
  bind integerYes <- sized(xs: [1], value: 4)
  bind integerNo <- sized(xs: [], value: 4)
  bind functionYes <- sized(xs: [identity], value: identity)
  bind functionNo <- sized(xs: [], value: identity)
  bind positive: Pos <- 4
  bind refinedYes <- sized(xs: [positive], value: positive)
  bind emptyPositive: List[Pos] <- []
  bind refinedNo <- sized(xs: emptyPositive, value: positive)
  bind checked0 <- functionSized(n: 1, value: identity)
  bind checked1 <- functionSized(n: 0, value: identity)
  return if isOk(integerYes) and not isOk(integerNo) and isOk(functionYes) and not isOk(functionNo) and isOk(refinedYes) and not isOk(refinedNo) and isOk(checked0) and not isOk(checked1) then Result.Ok(()) else Result.Error("none sort") end if
"#,
            "",
        ),
        // Lean: RefinementCheck.accepts・Observation.measure.setSize/mapSize。各行は成功と拒否を含む。
        (
            "polymorphic set and map",
            r#"data Shape
  Point(Integer)
end data
function sized[K: key, V](s: Set[K], m: Map[K, V], n: Integer) -> Pair[Boolean, Boolean]
  bind a: Result[refinement(x: Integer) where x <= Set.size(s), Refinement.CheckError] <- Refinement.check(value: n)
  bind b: Result[refinement(x: Integer) where x <= Map.size(m), Refinement.CheckError] <- Refinement.check(value: n)
  return Pair(isOk(a), isOk(b))
end function"#,
            r#"
  bind ints <- Set.fromList([1, 2, 1])
  bind intMap <- Map.fromList([Pair(1, "a"), Pair(1, "b"), Pair(1, "c")])
  bind shapes <- Set.fromList([Shape.Point(1), Shape.Point(2), Shape.Point(1)])
  bind shapeMap <- Map.fromList([Pair(Shape.Point(1), true), Pair(Shape.Point(1), true), Pair(Shape.Point(1), false)])
  return if sized(s: ints, m: intMap, n: 1) = Pair(true, true) and sized(s: ints, m: intMap, n: 2) = Pair(true, false) and sized(s: ints, m: intMap, n: 3) = Pair(false, false) and sized(s: shapes, m: shapeMap, n: 1) = Pair(true, true) and sized(s: shapes, m: shapeMap, n: 2) = Pair(true, false) and sized(s: shapes, m: shapeMap, n: 3) = Pair(false, false) then Result.Ok(()) else Result.Error("set map") end if
"#,
            "",
        ),
        // Lean: RefinementCheck.delta・Val.toTerm?（多相関数中の三変種）。各行は成功と拒否を含む。
        (
            "polymorphic function values",
            r#"data Shape
  Point(Integer)
end data
function applyCheck[U](f: function(value: Integer) -> Result[U, Refinement.CheckError], value: Integer) -> Result[U, Refinement.CheckError]
  return f(value: value)
end function
function boundedBy[T](xs: List[T], n: Integer) -> Pair[Boolean, Boolean]
  bind f: function(value: Integer) -> Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError] <- Refinement.check
  bind a <- f(value: n)
  bind b: Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError] <- applyCheck(f: Refinement.check, value: n)
  return Pair(isOk(a), isOk(b))
end function
function captured[T](xs: List[T]) -> function(n: Integer) -> Boolean
  return lambda(n: Integer) -> Boolean
    bind r: Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError] <- Refinement.check(value: n)
    return isOk(r)
  end lambda
end function"#,
            r#"
  bind xs <- [Shape.Point(1), Shape.Point(2)]
  bind f <- captured(xs: xs)
  return if boundedBy(xs: xs, n: 1) = Pair(true, true) and boundedBy(xs: xs, n: 2) = Pair(false, false) and f(n: 1) and not f(n: 2) then Result.Ok(()) else Result.Error("polymorphic function value") end if
"#,
            "",
        ),
        // Lean: RefinementCheck.accepts・Val.toTerm?（二つのdata型）。各行は成功と拒否を含む。
        (
            "two data types",
            r#"data Shape
  Point(Integer)
end data
data Color
  Red
end data
function boundedBy[T](xs: List[T], n: Integer) -> Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError]
  return Refinement.check(value: n)
end function
function capture[T](xs: List[T]) -> function(n: Integer) -> Result[Integer, Refinement.CheckError]
  return lambda(n: Integer) -> Result[Integer, Refinement.CheckError]
    return boundedBy(xs: xs, n: n)
  end lambda
end function"#,
            r#"
  bind shapes <- [Shape.Point(1), Shape.Point(2)]
  bind colors <- [Color.Red]
  bind f <- capture(xs: shapes)
  bind g <- capture(xs: colors)
  bind checked0 <- boundedBy(xs: shapes, n: 1)
  bind checked1 <- boundedBy(xs: shapes, n: 2)
  bind checked2 <- boundedBy(xs: colors, n: 0)
  bind checked3 <- boundedBy(xs: colors, n: 1)
  bind checked4 <- f(n: 1)
  bind checked5 <- f(n: 2)
  bind checked6 <- g(n: 0)
  bind checked7 <- g(n: 1)
  return if isOk(checked0) and not isOk(checked1) and isOk(checked2) and not isOk(checked3) and isOk(checked4) and not isOk(checked5) and isOk(checked6) and not isOk(checked7) then Result.Ok(()) else Result.Error("two data") end if
"#,
            "",
        ),
        // Lean: RefinementCheck.accepts・Val.toTerm?（具体的なdataの環境）。各行は成功と拒否を含む。
        (
            "data collection environment",
            r#"data Shape
  Point(Integer)
end data
function boundedBy(xs: List[Shape], n: Integer) -> Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError]
  return Refinement.check(value: n)
end function
function capture(xs: List[Shape]) -> function(value: Integer) -> Result[Integer, Refinement.CheckError]
  bind f: function(value: Integer) -> Result[refinement(x: Integer) where x < List.length(xs), Refinement.CheckError] <- Refinement.check
  return f
end function"#,
            r#"
  bind xs <- [Shape.Point(1), Shape.Point(2)]
  bind f <- capture(xs: xs)
  bind checked0 <- boundedBy(xs: xs, n: 1)
  bind checked1 <- boundedBy(xs: xs, n: 2)
  bind checked2 <- f(value: 1)
  bind checked3 <- f(value: 2)
  return if isOk(checked0) and not isOk(checked1) and isOk(checked2) and not isOk(checked3) then Result.Ok(()) else Result.Error("data environment") end if
"#,
            "",
        ),
        // Lean: RefinementCheck.accepts・Val.toTerm?（再帰するdata）。各行は成功と拒否を含む。
        (
            "recursive data",
            r#"data Tree
  Leaf(Integer)
  Branch(Tree, Tree)
end data
record Forest
  tree: Tree
  size: Integer
end record
type HasBranch = refinement(f: Forest) where Tree.isBranch(Forest.tree(f)) and 0 < Forest.size(f)"#,
            r#"
  bind yes: Result[HasBranch, Refinement.CheckError] <- Refinement.check(value: Forest(tree: Tree.Branch(Tree.Leaf(1), Tree.Branch(Tree.Leaf(2), Tree.Leaf(3))), size: 3))
  bind wrongTree: Result[HasBranch, Refinement.CheckError] <- Refinement.check(value: Forest(tree: Tree.Leaf(1), size: 1))
  bind wrongSize: Result[HasBranch, Refinement.CheckError] <- Refinement.check(value: Forest(tree: Tree.Branch(Tree.Leaf(1), Tree.Leaf(2)), size: 0))
  return if isOk(yes) and not isOk(wrongTree) and not isOk(wrongSize) then Result.Ok(()) else Result.Error("recursive data") end if
"#,
            "",
        ),
        // Lean: RefinementCheck.accepts・RecordDecl.refinement（再帰するrecord）。各行は成功と拒否を含む。
        (
            "recursive record",
            r#"record Tree
  value: Integer
  children: List[Tree]
end record
type Branch = refinement(t: Tree) where 0 < Tree.value(t) and 0 < List.length(Tree.children(t))"#,
            r#"
  bind leaf <- Tree(value: 1, children: [])
  bind child <- Tree(value: 2, children: [leaf])
  bind yes: Result[Branch, Refinement.CheckError] <- Refinement.check(value: Tree(value: 3, children: [child, leaf]))
  bind noValue: Result[Branch, Refinement.CheckError] <- Refinement.check(value: Tree(value: 0, children: [child]))
  bind noChildren: Result[Branch, Refinement.CheckError] <- Refinement.check(value: leaf)
  return if isOk(yes) and not isOk(noValue) and not isOk(noChildren) then Result.Ok(()) else Result.Error("recursive record") end if
"#,
            "",
        ),
    ] {
        let source = format!(
            r#"import Benitoite.Unofficial.Refinement
import Benitoite.Unofficial.IO.Console
{declarations}
function isOk[T](r: Result[T, Refinement.CheckError]) -> Boolean
  return match r with
    case Result.Ok(_) -> true
    case Result.Error(_) -> false
  end match
end function
function main() -> Result[Unit, String] uses Console.Write
{body}
end function"#
        );
        for (outcome, text) in run_range_comparison(&source, None) {
            assert_eq!(
                outcome,
                benitoite_vm::vm::VmStep::Finished(MainOutcome::Ok),
                "{row}"
            );
            assert_eq!(text, output, "{row}");
        }
    }
}

// 関門: 拒否の CheckError.expected とその Show が、同じ期待型を示す型検査の診断の表示と同じ
// 文字列であることを、参照インタプリタと VM の両方式で確かめる（設計書 03-06「Refinement」）。
// 脱糖が型検査と違う名前の表で期待型を表示する退行（範囲変数が `[_]` になる、局所の
// 名前や判定の関数の名前が内部の表記になる）と、表示の関数を読者ごとに分ける退行を捕まえる。
// 期待の文字列は手で書き、診断の表示はそれと照らす対照として別の入口（全検査）から得る。
#[test]
fn refinement_check_expected_matches_diagnostic_display() {
    // (行, 宣言, 範囲パラメータ, 先の引数, 基の型, 期待型, 検査する値, main の本体, 表示)
    for (row, declarations, ranges, params, base, ty, value, call, expected) in [
        // Lean: RefinementCheck.run_rejected・errorValue（リストの期待型をそのまま返す）。
        (
            "list measure",
            "",
            "",
            "",
            "List[Integer]",
            "refinement(xs: List[Integer]) where 0 < List.length(xs)",
            "[]",
            "probe()",
            "refinement(xs: List[Integer]) where 0 < List.length(xs)",
        ),
        // Lean: RefinementCheck.run_rejected・errorValue（レコードの射影を含む期待型）。
        (
            "record projection",
            "record Span\n  low: Integer\n  high: Integer\nend record",
            "",
            "",
            "Span",
            "refinement(s: Span) where Span.low(s) <= Span.high(s)",
            "Span(low: 2, high: 1)",
            "probe()",
            "refinement(s: Span) where Span.low(s) <= Span.high(s)",
        ),
        // 構成子の判定は名前解決が付けた判定の関数の名前で示す。
        (
            "tester",
            "data Shape\n  Circle(Integer)\n  Square(Integer)\nend data",
            "",
            "",
            "Shape",
            "refinement(v: Shape) where Shape.isCircle(v)",
            "Shape.Square(1)",
            "probe()",
            "refinement(v: Shape) where Shape.isCircle(v)",
        ),
        // 捕捉した局所は束縛の名前で、論理は中置と前置で示す。
        (
            "local and logic",
            "",
            "",
            "limit: Integer, ",
            "Integer",
            "refinement(v: Integer) where v < limit and not (v = 3)",
            "5",
            "probe(limit: 2)",
            "refinement(v: Integer) where v < limit and v <> 3",
        ),
        // measure は標準ライブラリの関数の名前で、否定した等号は利用者の書く <> で示す。
        (
            "measures and disjunction",
            "",
            "",
            "",
            "String",
            "refinement(s: String) where 2 <= String.characterCount(s) or String.byteLength(s) <> 1",
            "\"x\"",
            "probe()",
            "refinement(s: String) where 2 <= String.characterCount(s) or String.byteLength(s) <> 1",
        ),
        // 述語のリテラルは利用者が書ける形で示す。浮動小数点数は最短の十進表記に幅の
        // 接尾辞、十進の小数は Decimal リテラル、文字列は Show と同じ逃がし（`$` を含む）。
        (
            "float literal",
            "",
            "",
            "",
            "Float",
            "refinement(v: Float) where v < 1.5",
            "2.0",
            "probe()",
            "refinement(v: Float) where v < 1.5",
        ),
        (
            "float32 literal",
            "",
            "",
            "",
            "Float32",
            "refinement(v: Float32) where v < -0.25f32",
            "1.0f32",
            "probe()",
            "refinement(v: Float32) where v < -0.25f32",
        ),
        (
            "decimal literal",
            "",
            "",
            "",
            "Decimal",
            "refinement(v: Decimal) where v < 1.50m",
            "2.00m",
            "probe()",
            "refinement(v: Decimal) where v < 1.50m",
        ),
        (
            "escaped string literal",
            "",
            "",
            "",
            "String",
            r#"refinement(s: String) where s <> "\$a\t""#,
            r#""\$a\t""#,
            "probe()",
            r#"refinement(s: String) where s <> "\$a\t""#,
        ),
        // 浮動小数点数の分類と文字の範囲は判定の関数の呼び出しで示す。
        (
            "float class",
            "",
            "",
            "",
            "Float",
            "refinement(f: Float) where Float.isFinite(f)",
            "Float.squareRoot(-1.0)",
            "probe()",
            "refinement(f: Float) where Float.isFinite(f)",
        ),
        (
            "character range",
            "",
            "",
            "",
            "String",
            "refinement(s: String) where String.charactersIn(text: s, minimum: 'a', maximum: 'z')",
            "\"A\"",
            "probe()",
            "refinement(s: String) where String.charactersIn(text: s, minimum: 'a', maximum: 'z')",
        ),
        // 減算は負の項との和でなく減算で示す。
        (
            "subtraction",
            "",
            "",
            "",
            "Integer",
            "refinement(x: Integer) where x - 1 < 0",
            "5",
            "probe()",
            "refinement(x: Integer) where x - 1 < 0",
        ),
        // 範囲変数は関数の宣言の名前で示す。
        (
            "range variable",
            "",
            "[range R: path]",
            "paths: List[Scope.PathIn[R]], ",
            "List[Scope.PathIn[R]]",
            "refinement(xs: List[Scope.PathIn[R]]) where 0 < List.length(xs)",
            "paths",
            r#"match Scope.checkPathIn(pattern: "/tmp/**", path: "/tmp/x") with
    case Result.Ok(p) -> probe(paths: List.drop(xs: [p], n: 1))
    case Result.Error(_) -> Console.writeLine("unchecked")
  end match"#,
            "refinement(xs: List[Scope.PathIn[R]]) where 0 < List.length(xs)",
        ),
    ] {
        let prelude = format!(
            "import Benitoite.Unofficial.Refinement\nimport Benitoite.Unofficial.Scope\nimport Benitoite.Unofficial.IO.Console\nimport Benitoite.Trait\n{declarations}"
        );
        let parameters = params.trim_end_matches(", ");
        let source = format!(
            r#"{prelude}
function probe{ranges}({parameters}) -> Unit uses Console.Write
  bind r: Result[{ty}, Refinement.CheckError] <- Refinement.check(value: {value})
  match r with
    case Result.Ok(_) -> Console.writeLine("accepted")
    case Result.Error(e) ->
      Console.writeLine(Refinement.CheckError.expected(e))
      Console.writeLine(Trait.Show.show(e))
  end match
end function
function main() -> Unit uses Console.Write
  {call}
end function"#
        );
        for (outcome, output) in run_range_comparison(&source, None) {
            assert_eq!(
                outcome,
                benitoite_vm::vm::VmStep::Finished(MainOutcome::Ok),
                "{row}"
            );
            assert_eq!(
                output,
                format!("{expected}\nRefinement.CheckError({expected})\n"),
                "{row}"
            );
        }
        // 同じ文脈で期待型を不変の位置に置き、型の不一致の診断が示す表示を得る。
        let mismatch = format!(
            r#"{prelude}
function probe{ranges}({params}r: Reference[{base}]) -> Unit
  bind wrong: Reference[{ty}] <- r
  ()
end function"#
        );
        let checked = benitoite_core::pipeline::check_text(
            "main.bnt",
            mismatch.as_bytes(),
            benitoite_core::pipeline::CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        let shown = format!("`Reference[{expected}]`");
        assert!(
            checked.diagnostics.iter().any(|d| {
                d.code == Some(benitoite_core::diag::DiagCode::E0401)
                    && d.primary.as_ref().is_some_and(|l| l.text.contains(&shown))
            }),
            "{row}: {:?}",
            checked.diagnostics
        );
    }
}

// 関門: 壊れた IR は停止し、閉じた評価の欠落は成功しない。参照実行の入口で確かめる。
#[test]
fn refinement_check_invalid_ir_and_unevaluable_predicate() {
    use benitoite_core::ir::core_ir::{Comp, CompKind, CoreVal, ValKind};
    use benitoite_core::types::check_plan::{
        CheckId, CheckNode, EnvSlot, EnvSource, Layer, RefineCheckPlan,
    };
    use benitoite_core::types::refine::{Pred, Sort, Term, TermVar};
    use std::sync::Arc;

    fn plan() -> RefineCheckPlan {
        RefineCheckPlan {
            expected: "refinement(x: Integer) where 0 < x".into(),
            root: CheckId(1),
            nodes: vec![
                CheckNode::Scalar(Sort::Integer),
                CheckNode::Refined {
                    inner: CheckId(0),
                    layer: Layer {
                        pred: Pred::Lt(Term::Integer(0), Term::Var(TermVar::Bound(0))),
                        self_var: TermVar::Bound(0),
                        sort: Some(Sort::Integer),
                    },
                },
            ],
            decls: vec![],
            env: vec![],
            outer_only: true,
        }
    }
    fn call(comp: &mut Comp) -> (&mut CoreVal, &mut Vec<CoreVal>) {
        let mut pending = vec![comp];
        while let Some(comp) = pending.pop() {
            match &mut comp.kind {
                CompKind::Let { bound, body, .. } => {
                    pending.extend([body.as_mut(), bound.as_mut()])
                }
                CompKind::App { func, args, .. }
                    if matches!(func.kind, ValKind::RefineCheck { .. }) =>
                {
                    return (func, args);
                }
                CompKind::BuilderLet { .. }
                | CompKind::BuilderOp { .. }
                | CompKind::Return(_)
                | CompKind::App { .. }
                | CompKind::Method(_)
                | CompKind::If { .. }
                | CompKind::Match { .. }
                | CompKind::Escape(_)
                | CompKind::Use { .. }
                | CompKind::Lazy { .. }
                | CompKind::Handle(_)
                | CompKind::Resume { .. } => {}
            }
        }
        panic!("check call missing");
    }
    let base = compile(
        r#"import Benitoite.Unofficial.Refinement
function main() -> Result[Unit, String]
  bind r: Result[refinement(x: Integer) where 0 < x, Refinement.CheckError] <- Refinement.check(value: 443)
  return match r with
    case Result.Ok(x) -> if x = 443 then Result.Ok(()) else Result.Error("changed value") end if
    case Result.Error(e) -> Result.Error(Refinement.CheckError.expected(e))
  end match
end function"#,
    );
    for row in [
        // Lean: RefinementCheck.run_ok・ok。
        "accepted",
        // Lean: RefinementCheck.run_rejected・errorValue。
        "false",
        // Lean: RefinementCheck.run_refined_rejected（evalClosed = none）。
        "unevaluable",
        // Lean: RefinementCheck.delta の型付き入力に対応しない IR は内部の誤り。
        "wrong value",
        // Lean: RefinementCheck.delta の型付き入力に対応しない IR は内部の誤り。
        "missing value",
        // Lean: RefinementCheck.delta の型付き入力に対応しない IR は内部の誤り。
        "extra value",
        // Lean: RefinementCheck.delta の型付き入力に対応しない IR は内部の誤り。
        "missing node",
        // Lean: RefinementCheck.delta の型付き入力に対応しない IR は内部の誤り。
        "bare root",
        // Lean: RefinementCheck.delta の型付き入力に対応しない IR は内部の誤り。
        "all layers",
        // Lean: RefinementCheck.delta の型付き入力に対応しない IR は内部の誤り。
        "missing environment",
        // Lean: RefinementCheck.delta の型付き入力に対応しない IR は内部の誤り。
        "wrong source",
        // Lean: RefinementCheck.delta の型付き入力に対応しない IR は内部の誤り。
        "wrong hidden index",
        // Lean: RefinementCheck.delta の型付き入力に対応しない IR は内部の誤り。
        "unobserved environment",
        // Lean: RefinementCheck.delta の型付き入力に対応しない IR は内部の誤り。
        "wrong data tag",
        // Lean: RefinementCheck.delta の型付き入力に対応しない IR は内部の誤り。
        "wrong data arity",
        // Lean: RefinementCheck.delta の型付き入力に対応しない IR は内部の誤り。
        "cyclic layers",
    ] {
        let mut core = base.clone();
        let def = core.defs.iter_mut().find(|def| def.name == "main").unwrap();
        let (func, args) = call(&mut def.body);
        let mut p = plan();
        match row {
            "accepted" => {}
            "false" => {
                let CheckNode::Refined { layer, .. } = &mut p.nodes[1] else {
                    panic!()
                };
                layer.pred = Pred::False;
            }
            "unevaluable" => {
                let CheckNode::Refined { layer, .. } = &mut p.nodes[1] else {
                    panic!()
                };
                layer.pred = Pred::Eq(Term::Var(TermVar::Bound(3)), Term::Integer(0));
            }
            "wrong value" => {
                args[0].kind = ValKind::Const(benitoite_core::ir::core_ir::Const::Bool(true))
            }
            "missing value" => args.clear(),
            "extra value" => args.push(args[0].clone()),
            "missing node" => p.root = CheckId(u32::MAX),
            "bare root" => p.root = CheckId(0),
            "all layers" => p.outer_only = false,
            "missing environment"
            | "wrong source"
            | "wrong hidden index"
            | "unobserved environment" => {
                p.env.push(EnvSlot {
                    var: TermVar::Bound(2),
                    source: match row {
                        "wrong source" => EnvSource::ExternalArgument(0),
                        "wrong hidden index" => EnvSource::Hidden(1),
                        _ => EnvSource::Hidden(0),
                    },
                    shape: CheckId(0),
                });
                if row != "missing environment" {
                    args.push(args[0].clone());
                }
                if row == "unobserved environment" {
                    p.nodes[0] = CheckNode::Unobserved;
                }
            }
            "wrong data tag" | "wrong data arity" => {
                use benitoite_core::types::check_plan::{CtorShape, DataDecl, DeclId};
                p.nodes[0] = CheckNode::Data {
                    decl: DeclId(0),
                    args: vec![],
                };
                p.decls.push(DataDecl {
                    adt: def.binding,
                    ctors: vec![CtorShape {
                        tag: 0,
                        name: benitoite_core::types::refine::ConName::declared(def.binding),
                        fields: vec![CheckId(2)],
                    }],
                });
                p.nodes.push(CheckNode::Scalar(Sort::Integer));
                args[0].kind = ValKind::Ctor {
                    adt: def.binding,
                    tag: if row == "wrong data tag" { 1 } else { 0 },
                    tys: vec![],
                    args: vec![],
                };
            }
            "cyclic layers" => {
                let CheckNode::Refined { inner, .. } = &mut p.nodes[1] else {
                    panic!()
                };
                *inner = CheckId(1);
            }
            _ => panic!("unknown row"),
        }
        func.kind = ValKind::RefineCheck { plan: Arc::new(p) };
        let out = run(&core, &mut io());
        match row {
            "accepted" => assert_eq!(out, RefOutcome::Finished(MainOutcome::Ok), "{row}"),
            "false" | "unevaluable" => assert_eq!(
                out,
                RefOutcome::Finished(MainOutcome::Error(
                    "refinement(x: Integer) where 0 < x".into()
                )),
                "{row}"
            ),
            _ => assert!(
                matches!(
                    out,
                    RefOutcome::Stopped {
                        stop: Stop::Internal(_),
                        ..
                    }
                ),
                "{row}: {out:?}"
            ),
        }
    }
}

// 関門: 値の観測と解放が Rust の再帰を使う退行を、参照側と VM の入口で捕まえる。
#[test]
fn refinement_check_deep_and_long_values_match_vm() {
    // 通常構成でも小さい規模に留め、回収の強制では生成する値をさらに抑える。
    let (depth, length) = if cfg!(feature = "gc-stress") {
        (32, 64)
    } else {
        (256, 1024)
    };
    let source = format!(
        r#"import Benitoite.Unofficial.Refinement
data Tree
  Leaf
  Branch(Tree)
end data
function tree(n: Integer) -> Tree
  return if n <= 0 then Tree.Leaf else Tree.Branch(tree(n - 1)) end if
end function
function values(n: Integer, xs: List[Integer]) -> List[Integer]
  return if n <= 0 then xs else values(n: n - 1, xs: List.prepend(xs: xs, x: n)) end if
end function
function isOk[T](r: Result[T, Refinement.CheckError]) -> Boolean
  return match r with
    case Result.Ok(_) -> true
    case Result.Error(_) -> false
  end match
end function
function main() -> Result[Unit, String]
  // Lean: RefinementCheck.accepts・Val.toTerm?。深いdataの受理と拒否。
  bind yes: Result[refinement(t: Tree) where Tree.isBranch(t), Refinement.CheckError] <- Refinement.check(value: tree({depth}))
  bind no: Result[refinement(t: Tree) where Tree.isBranch(t), Refinement.CheckError] <- Refinement.check(value: Tree.Leaf)
  // Lean: RefinementCheck.accepts・Observation.measure.listLength。長いリストの受理と拒否。
  bind long: Result[refinement(xs: List[Integer]) where 0 < List.length(xs), Refinement.CheckError] <- Refinement.check(value: values(n: {length}, xs: []))
  bind empty: Result[refinement(xs: List[Integer]) where 0 < List.length(xs), Refinement.CheckError] <- Refinement.check(value: [])
  return if isOk(yes) and not isOk(no) and isOk(long) and not isOk(empty) then Result.Ok(()) else Result.Error("deep or long") end if
end function"#
    );
    for (outcome, output) in run_range_comparison(&source, None) {
        assert_eq!(outcome, benitoite_vm::vm::VmStep::Finished(MainOutcome::Ok));
        assert_eq!(output, "");
    }
}

#[test]
fn external_refinement_matches_vm() {
    // 関門: 共有の ExternalSpec の計画を参照実行の表へ写し、VM と同じ停止にする。
    // ABI の試験は、IR から参照実行へ渡す途中で計画を捨てる退行を捕まえない。
    use benitoite_core::pipeline::{self, CheckOptions};
    use benitoite_vm::runtime::heap::HeapConfig;
    use benitoite_vm::vm::{ExecMode, StopReason, Vm, VmConfig, VmStep};
    use std::sync::Arc;

    for (name, source, bytes, expected_function) in [
        // Lean: externalCheckedOutcome.val。引数に依存する篩が成立する。
        (
            "accepted",
            include_str!("../../../benitoite-cli/testdata/external/refinement-ok/main.bnt"),
            include_bytes!("../../../benitoite-cli/testdata/external/refinement-ok/x.wasm")
                .as_slice(),
            None,
        ),
        // Lean: externalCheckedOutcome_reject / externalCheck.refined。
        (
            "outer",
            include_str!(
                "../../../benitoite-cli/testdata/external/refinement-outer-failure/main.bnt"
            ),
            include_bytes!(
                "../../../benitoite-cli/testdata/external/refinement-outer-failure/x.wasm"
            )
            .as_slice(),
            Some("add"),
        ),
        // Lean: externalCheckedOutcome_reject / externalCheckFields。
        (
            "data-field",
            include_str!(
                "../../../benitoite-cli/testdata/external/refinement-field-failure/main.bnt"
            ),
            include_bytes!(
                "../../../benitoite-cli/testdata/external/refinement-field-failure/x.wasm"
            )
            .as_slice(),
            Some("receive"),
        ),
    ] {
        let checked = pipeline::check_files_with_externals(
            &[("main.bnt", source.as_bytes()), ("x.wasm", bytes)],
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
            &benitoite_wasmhost::external::WasmChecker,
        );
        assert_eq!(
            checked.error_count(),
            0,
            "{name}: {:?}",
            checked.diagnostics
        );
        let program = checked.program.unwrap();
        let core = pipeline::desugar_checked(&program).unwrap();
        let compiled =
            pipeline::compile(&core, Arc::clone(&checked.sources), &program.types.narrowed)
                .unwrap();
        let mut reference_io = io();
        let outcome = run(&core, &mut reference_io);
        assert_eq!(reference_io.take_internal_error(), None);
        let ref_stop = match outcome {
            RefOutcome::Finished(MainOutcome::Ok) => None,
            RefOutcome::Stopped { stop, .. } => Some(stop),
            other @ (RefOutcome::Finished(_)
            | RefOutcome::Exited { .. }
            | RefOutcome::Unsupported(_)) => panic!("{name}: {other:?}"),
        };
        match (expected_function, &ref_stop) {
            (None, None) => {}
            (
                Some(expected),
                Some(Stop::Runtime(RuntimeError::ExternalRefinement {
                    function,
                    expected: ty,
                })),
            ) => {
                assert_eq!(function, expected);
                assert!(!ty.is_empty());
            }
            _ => panic!("{name}: {ref_stop:?}"),
        }
        let mut vm = Vm::new(
            &compiled,
            VmConfig::default(),
            HeapConfig::default(),
            benitoite_std::builtins::funcs::PARTS,
            Some(Box::new(benitoite_wasmhost::external::WasmHost::default())),
        );
        vm.start_main().unwrap();
        let mut services = benitoite_vm::vm::dispatch::test_support::TestIo::new(RunInput {
            path_env: benitoite_vm::vm::builtin_iface::IoServices::path_env(&reference_io).clone(),
            arguments: vec![],
            script_directory: PathBuf::from("."),
            working_directory: PathBuf::from("."),
        });
        let vm_stop = match vm.run(services.runtime(ExecMode::Direct)) {
            VmStep::Finished(MainOutcome::Ok) => None,
            VmStep::Stopped(end) => match end.reason {
                StopReason::Error(info) => Some(info.stop),
                reason @ (StopReason::Exit { .. }
                | StopReason::Interrupted
                | StopReason::CheckFailed(_)) => panic!("{name}: {reason:?}"),
            },
            step @ (VmStep::Requests(_) | VmStep::Finished(_)) => panic!("{name}: {step:?}"),
        };
        assert_eq!(ref_stop, vm_stop, "{name}");
        assert_eq!(reference_io.take_output(), services.take_output(), "{name}");
    }
}

// 関門: ArgSlot の環境を参照側の値で具体化し、VM の二方式と比較する。
#[test]
fn refinement_check_in_dependent_arguments_matches_vm() {
    for (label, declaration, body) in [
        // Lean: Tel.instantiate / PublicNames.checkAdmits / RefinementCheck.run。
        (
            "value",
            r#"function g(n: Integer, r: Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
  return isOk(r)
end function"#,
            "bind yes <- g(n: 5, r: Refinement.check(value: 4))\n bind no <- g(n: 5, r: Refinement.check(value: 6))\n return if yes and not no then Result.Ok(()) else Result.Error(\"dependent value\") end if",
        ),
        // Lean: Tel.instantiate / RefinementCheck.signature / RefinementCheck.run。
        (
            "function",
            r#"function g(n: Integer, f: function(value: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
  bind yes <- isOk(f(value: 4))
  bind no <- isOk(f(value: 6))
  return yes and not no
end function"#,
            "bind correct <- g(n: 5, f: Refinement.check)\n return if correct then Result.Ok(()) else Result.Error(\"dependent function\") end if",
        ),
        // Lean: Tel.instantiate / PublicNames.checkAdmits / RefinementCheck.run。
        (
            "reversed value",
            r#"function g(n: Integer, r: Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
  return isOk(r)
end function"#,
            "bind yes <- g(r: Refinement.check(value: 4), n: 5)\n bind no <- g(r: Refinement.check(value: 6), n: 5)\n return if yes and not no then Result.Ok(()) else Result.Error(\"reversed value\") end if",
        ),
        // Lean: Tel.instantiate / RefinementCheck.signature / RefinementCheck.run。
        (
            "reversed function",
            r#"function g(n: Integer, f: function(value: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
  return isOk(f(value: 4)) and not isOk(f(value: 6))
end function"#,
            "return if g(f: Refinement.check, n: 5) then Result.Ok(()) else Result.Error(\"reversed function\") end if",
        ),
        // Lean: CheckArguments.head / signatureInstance / bindValueTel / RefinementCheck.run。入力の評価順も比較する。
        (
            "reversed expression",
            r#"function g(n: Integer, r: Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
  return isOk(r)
end function
function observed(value: Integer) -> Integer uses Console.Write
  Console.writeLine("${value}")
  return value
end function"#,
            "bind yes <- g(r: Refinement.check(value: observed(value: 4)), n: 5)\n bind no <- g(r: Refinement.check(value: observed(value: 6)), n: 5)\n return if yes and not no then Result.Ok(()) else Result.Error(\"reversed expression\") end if",
        ),
        // Lean: CheckArguments.head / signatureInstance / inferValsTel / bindValueTel / RefinementCheck.run。
        (
            "nested check declared",
            r#"function g(n: Integer, r: Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
 return isOk(r)
end function
function same[T](r: T) -> T
 return r
end function"#,
            r#"bind yes <- g(n: 5, r: same(r: Refinement.check(value: 4)))
 bind no <- g(n: 5, r: same(r: Refinement.check(value: 6)))
 return if yes and not no then Result.Ok(()) else Result.Error("nested check") end if"#,
        ),
        // Lean: CheckArguments.head / signatureInstance / inferValsTel / bindValueTel / RefinementCheck.run。
        (
            "nested check reversed",
            r#"function g(n: Integer, r: Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
 return isOk(r)
end function
function same[T](r: T) -> T
 return r
end function"#,
            r#"bind yes <- g(r: same(r: Refinement.check(value: 4)), n: 5)
 bind no <- g(r: same(r: Refinement.check(value: 6)), n: 5)
 return if yes and not no then Result.Ok(()) else Result.Error("nested check") end if"#,
        ),
        // Lean: CheckArguments.head / signatureInstance / inferValsTel / bindValueTel / RefinementCheck.run。
        (
            "pipe check declared",
            r#"function g(n: Integer, r: Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
 return isOk(r)
end function
function same[T](r: T) -> T
 return r
end function"#,
            r#"bind yes <- g(n: 5, r: 4 |> Refinement.check)
 bind no <- g(n: 5, r: 6 |> Refinement.check)
 return if yes and not no then Result.Ok(()) else Result.Error("pipe check") end if"#,
        ),
        // Lean: CheckArguments.head / signatureInstance / inferValsTel / bindValueTel / RefinementCheck.run。
        (
            "pipe check reversed",
            r#"function g(n: Integer, r: Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
 return isOk(r)
end function
function same[T](r: T) -> T
 return r
end function"#,
            r#"bind yes <- g(r: 4 |> Refinement.check, n: 5)
 bind no <- g(r: 6 |> Refinement.check, n: 5)
 return if yes and not no then Result.Ok(()) else Result.Error("pipe check") end if"#,
        ),
        // Lean: CheckArguments.head / signatureInstance / inferValsTel / bindValueTel / RefinementCheck.run。
        (
            "partial check declared",
            r#"function h(n: Integer, f: function(value: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
 return isOk(f(value: 4)) and not isOk(f(value: 6))
end function
function same[T](r: T) -> T
 return r
end function"#,
            r#"return if h(n: 5, f: Refinement.check(value: _)) then Result.Ok(()) else Result.Error("partial check") end if"#,
        ),
        // Lean: CheckArguments.head / signatureInstance / inferValsTel / bindValueTel / RefinementCheck.run。
        (
            "partial check reversed",
            r#"function h(n: Integer, f: function(value: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
 return isOk(f(value: 4)) and not isOk(f(value: 6))
end function
function same[T](r: T) -> T
 return r
end function"#,
            r#"return if h(f: Refinement.check(value: _), n: 5) then Result.Ok(()) else Result.Error("partial check") end if"#,
        ),
        // Lean: CheckArguments.head / signatureInstance / inferValsTel / bindValueTel / RefinementCheck.run。
        (
            "nested function declared",
            r#"function h(n: Integer, f: function(value: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
 return isOk(f(value: 4)) and not isOk(f(value: 6))
end function
function same[T](r: T) -> T
 return r
end function"#,
            r#"return if h(n: 5, f: same(r: Refinement.check)) then Result.Ok(()) else Result.Error("nested function") end if"#,
        ),
        // Lean: CheckArguments.head / signatureInstance / inferValsTel / bindValueTel / RefinementCheck.run。
        (
            "nested function reversed",
            r#"function h(n: Integer, f: function(value: Integer) -> Result[refinement(x: Integer) where x < n, Refinement.CheckError]) -> Boolean
 return isOk(f(value: 4)) and not isOk(f(value: 6))
end function
function same[T](r: T) -> T
 return r
end function"#,
            r#"return if h(f: same(r: Refinement.check), n: 5) then Result.Ok(()) else Result.Error("nested function") end if"#,
        ),
        // Lean: Expr.valueOf? (.local) / signatureInstance / RefinementCheck.run。
        (
            "local and order",
            r#"function g(n: Integer, r: Result[refinement(x: Integer) where x < n, Refinement.CheckError], stamp: Integer) -> Boolean
 return isOk(r)
end function
function same[T](r: T) -> T
 return r
end function
function observed(value: Integer) -> Integer uses Console.Write
 Console.writeLine("${value}")
 return value
end function"#,
            r#"bind n <- observed(value: 5)
bind yes <- g(r: same(r: Refinement.check(value: observed(value: 4))), stamp: observed(value: 9), n: n)
bind no <- g(n: n, stamp: observed(value: 8), r: observed(value: 6) |> Refinement.check)
return if yes and not no then Result.Ok(()) else Result.Error("local and order") end if"#,
        ),
        // Lean: PublicNames.checkAdmits（p = truth、T = Integer）/ RefinementCheck.run。
        (
            "bare and widened",
            "type Pos = refinement(x: Integer) where 0 < x\nfunction positive() -> Pos\n return 12\nend function",
            "bind bare: Result[Integer, Refinement.CheckError] <- Refinement.check(value: positive())\n bind yes: Result[refinement(x: Integer) where x < 10, Refinement.CheckError] <- Refinement.check(value: 4)\n bind no: Result[refinement(x: Integer) where x < 10, Refinement.CheckError] <- Refinement.check(value: positive())\n return if isOk(bare) and isOk(yes) and not isOk(no) then Result.Ok(()) else Result.Error(\"target inference\") end if",
        ),
    ] {
        let source = format!(
            "import Benitoite.Unofficial.Refinement\nimport Benitoite.Unofficial.IO.Console\n{declaration}\nfunction isOk[T](r: Result[T, Refinement.CheckError]) -> Boolean\n return match r with\n case Result.Ok(_) -> true\n case Result.Error(_) -> false\n end match\nend function\nfunction main() -> Result[Unit, String] uses Console.Write\n {body}\nend function"
        );
        for (outcome, output) in run_range_comparison(&source, None) {
            assert_eq!(
                outcome,
                benitoite_vm::vm::VmStep::Finished(MainOutcome::Ok),
                "{label}"
            );
            let expected = if label == "reversed expression" {
                "4\n6\n"
            } else if label == "local and order" {
                "5\n4\n9\n8\n6\n"
            } else {
                ""
            };
            assert_eq!(output, expected, "{label}");
        }
    }
}
