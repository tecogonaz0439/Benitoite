//! 関門: `test`（`--doc` を含む）の実行のプロファイルを、実際の CLI で確かめる。試験ごとの `<test …>` の枠の名前と
//! 位置、入口をまたぐ合わせ、`tests` の結果、`operations`、中断と処理系の不具合での書き出し
//! （設計書 06-01「Run profile」「Folded stacks」、02-11「Test execution」、07-03「Profiler testing」）。
//! 時間に依る数は大きさを確かめず、回数の標本の形（間隔 1）で決まる数を確かめる。

use std::fs;
use std::path::Path;
use std::process::{Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::run_profile::assert_profile_shape;
use super::{TestDirectory, command, exit_code};

const CALLS: [&str; 3] = [
    "--profiler-output=p.json",
    "--profiler-sampling=calls",
    "--profiler-calls-interval=1",
];

const HANDLED: &str = "\
effect Ask
  function ask(value: Integer) -> Integer
end effect

function twice(n: Integer) -> Integer uses Ask
  return ask(n) + ask(n + 1)
end function

@test(\"adds with a handler\")
function adds() -> Unit uses Assert.Check
  bind value <- handle
    twice(1)
  with
    case ask(n) -> resume(n * 2)
  end handle
  Assert.equal(actual: value, expected: 6)
end function

@test
function fails() -> Unit uses Assert.Check
  Assert.equal(actual: one(), expected: 2)
end function

function one() -> Integer
  return 1
end function
";

const PLAIN: &str = "\
@test
function plain() -> Unit uses Assert.Check
  Assert.equal(actual: three(), expected: 3)
end function

function three() -> Integer
  return List.length([1, 2, 3])
end function
";

fn test_in(directory: &Path, options: &[&str], paths: &[&str]) -> Output {
    command()
        .current_dir(directory)
        .arg("test")
        .args(options)
        .args(paths)
        .output()
        .unwrap()
}

fn read(directory: &Path) -> Value {
    let bytes = fs::read(directory.join("p.json")).unwrap();
    assert_eq!(bytes.last(), Some(&b'\n'));
    serde_json::from_slice(&bytes).unwrap()
}

fn frame_name(profile: &Value, index: &Value) -> String {
    profile["frames"][usize::try_from(index.as_u64().unwrap()).unwrap()]["name"]
        .as_str()
        .unwrap()
        .to_owned()
}

// `tests` の行の（枠の名前, 結果）。
fn test_rows(profile: &Value) -> Vec<(String, String)> {
    profile["tests"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                frame_name(profile, &row["frame"]),
                row["outcome"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

// 全ての列（標本・割当て・待ち）は `<test …>` の枠から始まり、その枠の行は null である。
fn assert_test_roots(profile: &Value, context: &str) {
    let stacks = profile["samples"]["stacks"]
        .as_array()
        .unwrap()
        .iter()
        .chain(profile["allocations"]["stacks"].as_array().unwrap())
        .chain(
            profile["waits"]
                .as_array()
                .unwrap()
                .iter()
                .map(|wait| &wait["stack"]),
        );
    for stack in stacks {
        let root =
            &profile["frames"][usize::try_from(stack["frames"][0].as_u64().unwrap()).unwrap()];
        assert_eq!(root["kind"], "test", "{context}: {stack}");
        assert_eq!(stack["lines"][0], Value::Null, "{context}: {stack}");
    }
}

// 文字の結果の行 `test <file>: <name> ... <outcome>` の `<file>: <name>`。
fn result_names(stdout: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(stdout)
        .lines()
        .filter_map(|line| line.strip_prefix("test "))
        .filter_map(|line| line.rsplit_once(" ... ").map(|(name, _)| name.to_owned()))
        .collect()
}

// 関門: 試験ごとに `<test <file>: <name>>` の枠を根に置き、二つの入口を一つのプロファイルに合わせる。枠の名前は
// 結果の行と同じ文字で、源と行は試験の関数を書いた位置である。`tests` は走った順に結果を持ち、`operations` は
// 試験の中の言語の節の数を持つ。回数の標本の形では二度の実行で同じ（設計書 06-01「Run profile」）。
#[test]
fn a_test_profile_names_each_test_and_merges_the_entry_points() {
    let directory = TestDirectory::new();
    fs::create_dir(directory.path().join("tests")).unwrap();
    directory.write("tests/a.bnt", HANDLED);
    directory.write("tests/b.bnt", PLAIN);
    let mut previous: Option<Value> = None;
    for _ in 0..2 {
        let output = test_in(directory.path(), &CALLS, &["tests"]);
        assert_eq!(exit_code(&output), 1, "{output:?}");
        let profile = read(directory.path());
        assert_profile_shape(&profile, "test");
        assert_test_roots(&profile, "test");
        assert_eq!(profile["command"], "test");
        assert_eq!(
            profile["end"],
            json!({"kind": "completed", "exitStatus": 1})
        );
        let names = result_names(&output.stdout);
        assert_eq!(names.len(), 3, "{output:?}");
        let expected: Vec<(String, String)> = names
            .iter()
            .zip(["passed", "failed", "passed"])
            .map(|(name, outcome)| (format!("<test {name}>"), outcome.to_owned()))
            .collect();
        assert_eq!(test_rows(&profile), expected);
        assert_eq!(expected[0].0, "<test tests/a.bnt: \"adds with a handler\">");
        assert_eq!(expected[1].0, "<test tests/a.bnt: fails>");
        // 試験の枠の源と行は、試験の関数を書いた位置（`function` の行）。
        let lines: Vec<(Value, Value)> = profile["tests"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                let frame =
                    &profile["frames"][usize::try_from(row["frame"].as_u64().unwrap()).unwrap()];
                (frame["source"].clone(), frame["line"].clone())
            })
            .collect();
        assert_eq!(lines[0].1, json!(10));
        assert_eq!(lines[1].1, json!(20));
        assert_eq!(lines[2].1, json!(2));
        let source = |value: &Value| {
            value
                .as_str()
                .unwrap()
                .split(':')
                .next()
                .unwrap()
                .to_owned()
        };
        assert_eq!(source(&lines[0].0), "t0");
        assert_eq!(source(&lines[2].0), "t1");
        // 二つの入口のソースが、入口の順に並ぶ。
        let ids: Vec<String> = profile["sources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|source| source["id"].as_str().unwrap().to_owned())
            .collect();
        let first_t1 = ids.iter().position(|id| id.starts_with("t1:")).unwrap();
        assert!(ids[..first_t1].iter().all(|id| id.starts_with("t0:")));
        assert!(ids[first_t1..].iter().all(|id| id.starts_with("t1:")));
        // `twice` の二つの `ask` は同じ行の一つの行に合わさり、どちらも継続を捕えて再開する。
        let operations = profile["operations"].as_array().unwrap();
        assert_eq!(operations.len(), 1, "{operations:?}");
        assert_eq!(operations[0]["operation"], "Ask.ask");
        assert_eq!(operations[0]["site"]["line"], 6);
        assert_eq!(source(&operations[0]["site"]["source"]), "t0");
        let counts: Vec<u64> = ["clauses", "captured", "resumed", "dropped", "direct"]
            .iter()
            .map(|field| operations[0][field].as_u64().unwrap())
            .collect();
        assert_eq!(counts, [2, 2, 2, 0, 0]);
        let stages: Vec<&str> = profile["stages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|stage| stage["name"].as_str().unwrap())
            .collect();
        // 二つの入口の準備の段の時間を同じ名前で足し、試験の実行の `execute` を最後に置く。
        let mut expected = super::run_profile::CHECK_STAGES.to_vec();
        expected.extend(["desugar", "codegen", "execute"]);
        assert_eq!(stages, expected);
        // 間隔 1 の回数の標本には、三つの試験のどれの列もある（どの試験も利用者の関数を呼ぶ）。
        let roots: std::collections::BTreeSet<String> = profile["samples"]["stacks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|stack| frame_name(&profile, &stack["frames"][0]))
            .collect();
        assert_eq!(roots.len(), 3, "{roots:?}");
        let deterministic = json!({
            "frames": profile["frames"],
            "tests": profile["tests"],
            "samples": profile["samples"],
            "operations": profile["operations"],
            "allocations": profile["allocations"],
        });
        if let Some(previous) = &previous {
            assert_eq!(previous, &deterministic);
        }
        previous = Some(deterministic);
    }
    // 折り畳んだ列の行も試験の枠から始まる。
    let mut options = CALLS.to_vec();
    options.push("--profiler-format=folded");
    let output = test_in(directory.path(), &options, &["tests"]);
    assert_eq!(exit_code(&output), 1, "{output:?}");
    let text = fs::read_to_string(directory.path().join("p.json")).unwrap();
    assert!(!text.is_empty());
    assert!(
        text.lines()
            .all(|line| line.starts_with("<test tests/a.bnt: ")
                || line.starts_with("<test tests/b.bnt: plain>;")),
        "{text}"
    );
}

const DOCS: &str = "\
//! ```benitoite test
//! @test(\"doc adds\")
//! function docAdds() -> Unit uses Assert.Check
//!   Assert.equal(actual: 1 + 1, expected: 2)
//! end function
//! ```
//!
//! ```benitoite
//! import Benitoite.Unofficial.IO.Console
//! function main() -> Unit uses Console.Write
//!   Console.writeLine(\"doc output\")
//! end function
//! ```
//! ```output
//! doc output
//! ```
//!
//! ```benitoite check
//! function checked() -> Integer
//!   return 1
//! end function
//! ```
@test
function ordinary() -> Unit uses Assert.Check
  Assert.equal(actual: 1, expected: 1)
end function
";

// 関門: `test --doc` では、`test` の例の中の試験が `<test path:line:doc:index: <name>>`、`run` の例が
// `<test path:line:doc:index>` の枠を持ち、`check` の例は行を持たない。例の枠の源は例のソースである
// （設計書 06-01「Run profile」の枠の名前と `tests`）。
#[test]
fn doc_examples_have_frames_named_after_their_identifiers() {
    let directory = TestDirectory::new();
    directory.write("lib.bnt", DOCS);
    let mut options = vec!["--doc", "--diagnostics=json"];
    options.extend(CALLS);
    let output = test_in(directory.path(), &options, &["lib.bnt"]);
    assert_eq!(exit_code(&output), 0, "{output:?}");
    let rows: Vec<Value> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let ids: Vec<String> = rows
        .iter()
        .filter(|row| row["kind"] == "docExample")
        .map(|row| row["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(ids.len(), 3, "{rows:?}");
    let profile = read(directory.path());
    assert_profile_shape(&profile, "doc");
    assert_test_roots(&profile, "doc");
    assert_eq!(
        profile["end"],
        json!({"kind": "completed", "exitStatus": 0})
    );
    assert_eq!(
        test_rows(&profile),
        [
            ("<test lib.bnt: ordinary>".to_owned(), "passed".to_owned()),
            (
                format!("<test {}: \"doc adds\">", ids[0]),
                "passed".to_owned()
            ),
            (format!("<test {}>", ids[1]), "passed".to_owned()),
        ]
    );
    let source = |row: usize| {
        let frame = &profile["frames"]
            [usize::try_from(profile["tests"][row]["frame"].as_u64().unwrap()).unwrap()];
        let id = frame["source"].as_str().unwrap();
        id.rsplit_once(':').unwrap().0.to_owned()
    };
    assert_eq!(source(0), "t0");
    assert_eq!(source(1), "t0:d0");
    assert_eq!(source(2), "t0:d1");
    // 例のソースも `sources` に並ぶ（実行しない `check` の例を含む）。
    let ids: Vec<&str> = profile["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|source| source["id"].as_str().unwrap())
        .collect();
    for prefix in ["t0:s", "t0:d0:s", "t0:d1:s", "t0:d2:s"] {
        assert!(
            ids.iter().any(|id| id.starts_with(prefix)),
            "{prefix}: {ids:?}"
        );
    }
}

// 入口の関数に検査の誤りがあり、通る `run` の doc の例を持つファイル。
const DOC_WITH_BROKEN_ENTRY: &str = "\
//! ```benitoite
//! import Benitoite.Unofficial.IO.Console
//! function main() -> Unit uses Console.Write
//!   Console.writeLine(\"doc output\")
//! end function
//! ```
//! ```output
//! doc output
//! ```
function broken() -> Integer
  return \"text\"
end function
@test
function ordinary() -> Unit uses Assert.Check
  Assert.equal(actual: 1, expected: 1)
end function
";

// 関門: `test --doc` の doc の例の準備（例の検査、脱糖とコード生成）の段の時間も、入口の準備の段に同じ名前で足す
// （設計書 02-11「Test execution」、06-01「Run profile」の `stages`）。入口の検査が誤りで入口のコンパイルが走らない
// ファイルでは、`--doc` を付けたときだけ、例の準備の `desugar`・`codegen` の段がある。`--doc` の起動は入口の誤りで
// 全体を断るので `checkError`、付けない起動は誤りの入口を除いて終わるので `completed` である。
#[test]
fn doc_example_preparation_adds_its_stage_times() {
    let directory = TestDirectory::new();
    directory.write("lib.bnt", DOC_WITH_BROKEN_ENTRY);
    let mut compiled = super::run_profile::CHECK_STAGES.to_vec();
    compiled.extend(["desugar", "codegen"]);
    for (doc, kind, stages) in [
        (
            false,
            "completed",
            super::run_profile::CHECK_STAGES.to_vec(),
        ),
        (true, "checkError", compiled),
    ] {
        let mut options = CALLS.to_vec();
        if doc {
            options.push("--doc");
        }
        let output = test_in(directory.path(), &options, &["lib.bnt"]);
        assert_eq!(exit_code(&output), 2, "{doc}: {output:?}");
        let profile = read(directory.path());
        assert_profile_shape(&profile, "doc stages");
        assert_eq!(
            profile["end"],
            json!({"kind": kind, "exitStatus": 2}),
            "{doc}"
        );
        assert_eq!(profile["tests"], json!([]), "{doc}");
        let names: Vec<&str> = profile["stages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|stage| {
                assert!(stage["time"].is_u64(), "{stage}");
                stage["name"].as_str().unwrap()
            })
            .collect();
        assert_eq!(names, stages, "{doc}");
    }
}

const SPINS: &str = "\
import Benitoite.Unofficial.IO.File

function spin() -> Unit
  return spin()
end function

@test
function first() -> Unit uses Assert.Check
  Assert.equal(actual: 1, expected: 1)
end function

@test
function spins() -> Unit uses File.Read, File.Write
  bind _ <- File.copy(from: \"input.txt\", to: \"ready.txt\")
  spin()
end function

@test
function later() -> Unit uses Assert.Check
  Assert.equal(actual: 1, expected: 1)
end function
";

// 関門: 試験を走らせている間の中断の要求で `test` が終わると、走っていた試験の結果は `interrupted` で、後の試験は
// 行を持たず、プロファイルは `interrupted` と終了状態 130 で一度だけ書く（設計書 06-01「Run profile」の
// `tests`・`end`）。
#[cfg(unix)]
#[test]
fn an_interrupt_during_a_test_writes_the_profile_with_the_running_test() {
    let directory = TestDirectory::new();
    directory.write("input.txt", "ready\n");
    directory.write("spins.bnt", SPINS);
    let mut child = command()
        .current_dir(directory.path())
        .arg("test")
        .args(CALLS)
        .arg("spins.bnt")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let ready = directory.path().join("ready.txt");
    let started = Instant::now();
    while !ready.exists() {
        if started.elapsed() > Duration::from_secs(120) {
            let _killed = child.kill();
            panic!("the spinning test did not start");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let sent = std::process::Command::new("kill")
        .arg("-INT")
        .arg(child.id().to_string())
        .status()
        .unwrap();
    assert!(sent.success());
    let output = child.wait_with_output().unwrap();
    assert_eq!(exit_code(&output), 130, "{output:?}");
    let profile = read(directory.path());
    assert_profile_shape(&profile, "interrupt");
    assert_test_roots(&profile, "interrupt");
    assert_eq!(
        profile["end"],
        json!({"kind": "interrupted", "exitStatus": 130})
    );
    assert_eq!(
        test_rows(&profile),
        [
            ("<test spins.bnt: first>".to_owned(), "passed".to_owned()),
            (
                "<test spins.bnt: spins>".to_owned(),
                "interrupted".to_owned()
            ),
        ]
    );
    assert!(profile["samples"]["count"].as_u64().unwrap() > 0);
}

// 関門: 試験の実行の途中の処理系の不具合で `test` が終わっても、プロファイルを `internalError` と終了状態 3 で
// 書き、走っていた試験の結果を `internalError` にする（設計書 06-01「Run profile」の `tests`・`end`）。
// 不具合は開発用の差し込み口（最初の出力の後の panic）で起こすので、デバッグのビルドでだけ確かめる。
#[test]
fn an_internal_error_during_a_test_writes_the_profile() {
    if !cfg!(debug_assertions) {
        return;
    }
    let directory = TestDirectory::new();
    directory.write(
        "writes.bnt",
        "import Benitoite.Unofficial.IO.Console\n@test\nfunction quiet() -> Unit uses Assert.Check\n  Assert.equal(actual: 1, expected: 1)\nend function\n@test\nfunction writes() -> Unit uses Console.Write\n  Console.writeLine(\"out\")\nend function\n",
    );
    let output = command()
        .current_dir(directory.path())
        .env("BENITOITE_DEV_PANIC", "run")
        .arg("test")
        .args(CALLS)
        .arg("writes.bnt")
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 3, "{output:?}");
    let profile = read(directory.path());
    assert_profile_shape(&profile, "internal");
    assert_eq!(
        profile["end"],
        json!({"kind": "internalError", "exitStatus": 3})
    );
    assert_eq!(
        test_rows(&profile),
        [
            ("<test writes.bnt: quiet>".to_owned(), "passed".to_owned()),
            (
                "<test writes.bnt: writes>".to_owned(),
                "internalError".to_owned()
            ),
        ]
    );
}

// 関門: 効果の上限で実行の前に全体を断った `test` も、試験の行の無い `checkError` のプロファイルを書く。検査の誤りの
// ある入口を除いて試験を走らせた場合は `completed` である（設計書 06-01「Run profile」の `end`）。入口の探索の失敗は
// `profiler_options` の試験で確かめる。
#[test]
fn a_test_that_ends_before_running_tests_still_writes_the_profile() {
    let directory = TestDirectory::new();
    directory.write("plain.bnt", PLAIN);
    directory.write(
        "broken.bnt",
        "@test\nfunction broken() -> Unit\n  return 1\nend function\n",
    );
    // 検査の誤りのある入口があっても、他の入口の試験は走る。
    let output = test_in(directory.path(), &CALLS, &["broken.bnt", "plain.bnt"]);
    assert_eq!(exit_code(&output), 2, "{output:?}");
    let profile = read(directory.path());
    assert_profile_shape(&profile, "check error entry");
    assert_eq!(
        profile["end"],
        json!({"kind": "completed", "exitStatus": 2})
    );
    assert_eq!(
        test_rows(&profile),
        [("<test plain.bnt: plain>".to_owned(), "passed".to_owned())]
    );
    assert!(
        profile["sources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|source| source["id"].as_str().unwrap().starts_with("t0:"))
    );
    // 効果の上限で全体を断ると、試験は一つも走らない。
    let mut options = CALLS.to_vec();
    options.push("--allow-effects=Assert.Check");
    let output = test_in(directory.path(), &options, &["broken.bnt", "plain.bnt"]);
    assert_eq!(exit_code(&output), 2, "{output:?}");
    let profile = read(directory.path());
    assert_profile_shape(&profile, "rejected");
    assert_eq!(
        profile["end"],
        json!({"kind": "checkError", "exitStatus": 2})
    );
    assert_eq!(profile["tests"], json!([]));
    // 準備の段の時間はあり、試験を走らせていないので `execute` は無い。
    let stages: Vec<&str> = profile["stages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|stage| stage["name"].as_str().unwrap())
        .collect();
    let mut expected = super::run_profile::CHECK_STAGES.to_vec();
    expected.extend(["desugar", "codegen"]);
    assert_eq!(stages, expected);
}

// 関門: 試験の無いファイルと無いパスの `test` も、プロファイルを書く（設計書 06-01「Run profile」の `end`・`stages`）。
// 試験の無いファイルは準備（検査とコンパイル）だけが走り、走らせる試験が無いので `execute` の段も `tests` の行も
// 無い `completed` で、終了状態は 0 である。無いパスは一つのファイルの入口として読み込みで誤りになり、検査の誤りの
// 入口を除いて終わるので `load` の段だけの `completed` で、終了状態は 2 である（読めないディレクトリの探索の失敗は
// `checkError` で、`profiler_options` の試験で確かめる）。標準出力・標準エラー・終了状態はプロファイルを付けない
// ときと同じである。
#[test]
fn a_file_without_tests_and_a_missing_path_still_write_the_profile() {
    let directory = TestDirectory::new();
    directory.write(
        "plain.bnt",
        "function one() -> Integer\n  return 1\nend function\n",
    );
    let mut compiled = super::run_profile::CHECK_STAGES.to_vec();
    compiled.extend(["desugar", "codegen"]);
    for (path, status, stages) in [("plain.bnt", 0, compiled), ("missing.bnt", 2, vec!["load"])] {
        let plain = test_in(directory.path(), &[], &[path]);
        let output = test_in(directory.path(), &CALLS, &[path]);
        assert_eq!(exit_code(&plain), status, "{path}: {plain:?}");
        assert_eq!(exit_code(&output), status, "{path}: {output:?}");
        assert_eq!(plain.stdout, output.stdout, "{path}");
        assert_eq!(plain.stderr, output.stderr, "{path}");
        let profile = read(directory.path());
        assert_profile_shape(&profile, path);
        assert_eq!(
            profile["end"],
            json!({"kind": "completed", "exitStatus": status}),
            "{path}"
        );
        assert_eq!(profile["tests"], json!([]), "{path}");
        assert_eq!(profile["frames"], json!([]), "{path}");
        let names: Vec<&str> = profile["stages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|stage| stage["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, stages, "{path}");
    }
}
