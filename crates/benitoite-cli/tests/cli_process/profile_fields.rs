//! 関門: 二つのプロファイル（`runProfile`・`checkProfile`）の欄の網羅と、`--version=json` の `formats`、実行の前に
//! 終わる起動と書けないプロファイルの終わり方を、実際の CLI で確かめる。欄の網羅の試験は、設計書の欄の表の全ての欄が
//! 出力にあり、型が合い、表に無い欄が無いことを確かめる（設計書 06-01「Version and supported format queries」
//! 「Run profile」「Check profile」「Profiler options」、07-03「Profiler testing」）。時間の大きさは確かめない。

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Output;

use serde_json::{Value, json};

use super::run_profile::{CHECK_STAGES, assert_profile_shape};
use super::{TestDirectory, command, exit_code};

/// 値が JSON の対象で、欄の名前の集まりが `fields` と等しい（表に無い欄も、欠けた欄も無い）ことを確かめる。
pub(super) fn assert_fields(value: &Value, fields: &[&str], context: &str) {
    let object = value
        .as_object()
        .unwrap_or_else(|| panic!("{context}: not an object: {value}"));
    let actual: BTreeSet<&str> = object.keys().map(String::as_str).collect();
    let expected: BTreeSet<&str> = fields.iter().copied().collect();
    assert_eq!(actual, expected, "{context}: {value}");
}

fn assert_u64(value: &Value, context: &str) {
    assert!(value.is_u64(), "{context}: {value}");
}

fn assert_u64_or_null(value: &Value, context: &str) {
    assert!(value.is_u64() || value.is_null(), "{context}: {value}");
}

fn assert_string_or_null(value: &Value, context: &str) {
    assert!(value.is_string() || value.is_null(), "{context}: {value}");
}

fn array<'a>(value: &'a Value, context: &str) -> &'a Vec<Value> {
    value
        .as_array()
        .unwrap_or_else(|| panic!("{context}: not an array: {value}"))
}

fn read(directory: &Path, name: &str) -> Value {
    let bytes = fs::read(directory.join(name)).unwrap();
    assert_eq!(bytes.last(), Some(&b'\n'), "a profile ends with LF");
    serde_json::from_slice(&bytes).unwrap()
}

fn run_in(directory: &Path, args: &[&str]) -> Output {
    command()
        .current_dir(directory)
        .args(args)
        .output()
        .unwrap()
}

// 検査の報告の `producer`（プロファイルの `producer` は検査の報告と同じ）。
fn report_producer(directory: &Path, script: &str) -> Value {
    let output = run_in(directory, &["check", "--report=json", script]);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    report["producer"].clone()
}

// 06-01「Run profile」の `end.kind` の値。`run` は八つ、`test` は四つ。
const RUN_END_KINDS: [&str; 8] = [
    "completed",
    "mainError",
    "runtimeError",
    "resourceExhausted",
    "exit",
    "interrupted",
    "checkError",
    "internalError",
];
const TEST_END_KINDS: [&str; 4] = ["completed", "interrupted", "checkError", "internalError"];

// 06-01「Run profile」の段の名前を段の順に並べたもの。検査のプロファイルの段は `externalVerification` までである。
const STAGE_NAMES: [&str; 10] = [
    "load",
    "resolve",
    "typecheckDeclarations",
    "typecheckBodies",
    "scopeAcceptance",
    "intervalAnalysis",
    "externalVerification",
    "desugar",
    "codegen",
    "execute",
];

// 段の行の欄と型を確かめ、名前が `names` の値で、段の順に並び、同じ名前が二度無いことを確かめる。
fn assert_stage_rows(stages: &Value, names: &[&str], context: &str) {
    let mut previous = None;
    for stage in array(stages, context) {
        assert_fields(stage, &["name", "time"], context);
        let position = stage["name"]
            .as_str()
            .and_then(|name| names.iter().position(|known| *known == name));
        assert!(position.is_some(), "{context}: {stage}");
        assert!(previous < position, "{context}: {stages}");
        previous = position;
        assert_u64(&stage["time"], context);
    }
}

// ソースの行の欄と型を確かめ、`kind` が `user` か `prelude` であることを確かめる（02-02「Source identification in
// inspection reports」）。
fn assert_source_rows(sources: &Value, context: &str) {
    for source in array(sources, context) {
        assert_fields(source, &["id", "displayName", "kind"], context);
        for field in ["id", "displayName", "kind"] {
            assert!(source[field].is_string(), "{context}: {source}");
        }
        assert!(
            ["user", "prelude"].contains(&source["kind"].as_str().unwrap()),
            "{context}: {source}"
        );
    }
}

// 列（`{frames, lines}`）の欄と型。
fn assert_stack_fields(stack: &Value, with_weight: bool, context: &str) {
    if with_weight {
        assert_fields(stack, &["frames", "lines", "weight"], context);
        assert_u64(&stack["weight"], context);
    } else {
        assert_fields(stack, &["frames", "lines"], context);
    }
    for frame in array(&stack["frames"], context) {
        assert_u64(frame, context);
    }
    for line in array(&stack["lines"], context) {
        assert_u64_or_null(line, context);
    }
}

// 実行のプロファイルの全ての欄と型を、06-01「Run profile」の表と照らす。空でないことを求める配列は `nonempty` に
// 名前で書く（空の配列では要素の欄を確かめられないため）。
fn assert_run_profile_fields(profile: &Value, producer: &Value, nonempty: &[&str], context: &str) {
    assert_fields(
        profile,
        &[
            "schemaVersion",
            "kind",
            "producer",
            "command",
            "end",
            "tests",
            "sampling",
            "totals",
            "stages",
            "sources",
            "frames",
            "samples",
            "summary",
            "waits",
            "allocations",
            "operations",
            "externals",
            "truncatedStacks",
        ],
        context,
    );
    assert_eq!(profile["schemaVersion"], 1, "{context}");
    assert_eq!(profile["kind"], "runProfile", "{context}");
    assert_eq!(&profile["producer"], producer, "{context}");
    assert_fields(&profile["end"], &["kind", "exitStatus"], context);
    assert_u64(&profile["end"]["exitStatus"], context);
    let end_kind = profile["end"]["kind"].as_str().unwrap_or_default();
    match profile["command"].as_str() {
        Some("run") => {
            assert!(
                RUN_END_KINDS.contains(&end_kind),
                "{context}: {}",
                profile["end"]
            );
            assert_eq!(profile["tests"], Value::Null, "{context}");
        }
        Some("test") => {
            assert!(
                TEST_END_KINDS.contains(&end_kind),
                "{context}: {}",
                profile["end"]
            );
            for row in array(&profile["tests"], context) {
                assert_fields(row, &["frame", "outcome"], context);
                assert_u64(&row["frame"], context);
                assert!(row["outcome"].is_string(), "{context}");
            }
        }
        other => panic!("{context}: command {other:?}"),
    }
    let sampling = &profile["sampling"];
    assert_fields(
        sampling,
        &["mode", "interval", "seed", "maxFrames"],
        context,
    );
    assert_fields(&sampling["interval"], &["value", "unit"], context);
    assert_u64(&sampling["interval"]["value"], context);
    match sampling["mode"].as_str() {
        Some("time") => {
            assert_eq!(sampling["interval"]["unit"], "microseconds", "{context}");
            assert_eq!(sampling["seed"], Value::Null, "{context}");
        }
        Some("calls") => {
            assert_eq!(sampling["interval"]["unit"], "calls", "{context}");
            assert!(
                sampling["seed"]
                    .as_u64()
                    .is_some_and(|seed| seed <= u64::from(u32::MAX)),
                "{context}"
            );
        }
        other => panic!("{context}: mode {other:?}"),
    }
    assert_fields(&sampling["maxFrames"], &["total", "root", "leaf"], context);
    for field in ["total", "root", "leaf"] {
        assert_u64(&sampling["maxFrames"][field], context);
    }
    assert_fields(
        &profile["totals"],
        &["wall", "running", "idle", "gc", "external", "collections"],
        context,
    );
    for field in ["wall", "running", "idle", "gc", "external", "collections"] {
        assert_u64(&profile["totals"][field], context);
    }
    assert_stage_rows(&profile["stages"], &STAGE_NAMES, context);
    assert_source_rows(&profile["sources"], context);
    for frame in array(&profile["frames"], context) {
        if frame["kind"] == "truncated" {
            assert_fields(
                frame,
                &["name", "kind", "source", "line", "omitted"],
                context,
            );
            assert_u64(&frame["omitted"], context);
        } else {
            assert_fields(frame, &["name", "kind", "source", "line"], context);
        }
        assert!(frame["name"].is_string(), "{context}");
        assert!(frame["kind"].is_string(), "{context}");
        assert_string_or_null(&frame["source"], context);
        assert_u64_or_null(&frame["line"], context);
    }
    let samples = &profile["samples"];
    assert_fields(
        samples,
        &["count", "taken", "late", "framesRead", "stacks"],
        context,
    );
    for field in ["count", "taken", "late", "framesRead"] {
        assert_u64(&samples[field], context);
    }
    for stack in array(&samples["stacks"], context) {
        assert_stack_fields(stack, true, context);
    }
    for row in array(&profile["summary"], context) {
        assert_fields(row, &["frame", "self", "total"], context);
        for field in ["frame", "self", "total"] {
            assert_u64(&row[field], context);
        }
    }
    for wait in array(&profile["waits"], context) {
        assert_fields(wait, &["reason", "stack", "count", "time"], context);
        assert!(wait["reason"].is_string(), "{context}");
        assert_stack_fields(&wait["stack"], false, context);
        assert_u64(&wait["count"], context);
        assert_u64(&wait["time"], context);
    }
    let allocations = &profile["allocations"];
    assert_fields(
        allocations,
        &["interval", "seed", "totalBytes", "samples", "stacks"],
        context,
    );
    assert_fields(&allocations["interval"], &["value", "unit"], context);
    assert_u64(&allocations["interval"]["value"], context);
    assert_eq!(allocations["interval"]["unit"], "bytes", "{context}");
    assert!(
        allocations["seed"]
            .as_u64()
            .is_some_and(|seed| seed <= u64::from(u32::MAX)),
        "{context}"
    );
    assert_u64(&allocations["totalBytes"], context);
    assert_u64(&allocations["samples"], context);
    for stack in array(&allocations["stacks"], context) {
        assert_stack_fields(stack, true, context);
    }
    for row in array(&profile["operations"], context) {
        assert_fields(
            row,
            &[
                "operation",
                "site",
                "clauses",
                "captured",
                "resumed",
                "dropped",
                "direct",
            ],
            context,
        );
        assert!(row["operation"].is_string(), "{context}");
        assert_fields(&row["site"], &["source", "line"], context);
        assert_string_or_null(&row["site"]["source"], context);
        assert_u64_or_null(&row["site"]["line"], context);
        for field in ["clauses", "captured", "resumed", "dropped", "direct"] {
            assert_u64(&row[field], context);
        }
    }
    for row in array(&profile["externals"], context) {
        assert_fields(row, &["name", "calls", "time", "guestTime"], context);
        assert!(row["name"].is_string(), "{context}");
        for field in ["calls", "time", "guestTime"] {
            assert_u64(&row[field], context);
        }
    }
    assert_u64(&profile["truncatedStacks"], context);
    for path in nonempty {
        let value = path.split('.').fold(profile, |value, field| &value[field]);
        assert!(
            !array(value, context).is_empty(),
            "{context}: {path} is empty"
        );
    }
}

/// 検査のプロファイルの全ての欄と型を、06-01「Check profile」の表と照らす。
pub(super) fn assert_check_profile_fields(profile: &Value, producer: &Value, context: &str) {
    assert_fields(
        profile,
        &[
            "schemaVersion",
            "kind",
            "producer",
            "end",
            "totals",
            "stages",
            "sources",
            "bodies",
            "topLeaves",
        ],
        context,
    );
    assert_eq!(profile["schemaVersion"], 1, "{context}");
    assert_eq!(profile["kind"], "checkProfile", "{context}");
    assert_eq!(&profile["producer"], producer, "{context}");
    assert_fields(&profile["end"], &["kind", "exitStatus"], context);
    assert!(
        ["completed", "checkError", "internalError"]
            .contains(&profile["end"]["kind"].as_str().unwrap()),
        "{context}"
    );
    assert_u64(&profile["end"]["exitStatus"], context);
    assert_fields(&profile["totals"], &["wall"], context);
    assert_u64(&profile["totals"]["wall"], context);
    assert_stage_rows(&profile["stages"], &STAGE_NAMES[..7], context);
    assert_source_rows(&profile["sources"], context);
    for body in array(&profile["bodies"], context) {
        assert_fields(
            body,
            &[
                "symbol", "kind", "source", "line", "library", "time", "steps", "leaves",
            ],
            context,
        );
        assert!(body["symbol"].is_string(), "{context}");
        assert!(
            ["function", "method", "constant"].contains(&body["kind"].as_str().unwrap()),
            "{context}: {body}"
        );
        assert_string_or_null(&body["source"], context);
        assert_u64_or_null(&body["line"], context);
        assert!(body["library"].is_boolean(), "{context}");
        assert_u64(&body["time"], context);
        assert_u64(&body["leaves"], context);
        let steps = &body["steps"];
        assert_fields(
            steps,
            &["counting", "adopted", "maxPerLeaf", "work"],
            context,
        );
        assert_eq!(steps["counting"], "proof-steps-v1", "{context}");
        for field in ["adopted", "maxPerLeaf", "work"] {
            assert_u64(&steps[field], context);
        }
    }
    for leaf in array(&profile["topLeaves"], context) {
        assert_fields(
            leaf,
            &["symbol", "source", "line", "steps", "class", "limit"],
            context,
        );
        assert!(leaf["symbol"].is_string(), "{context}");
        assert_string_or_null(&leaf["source"], context);
        assert_u64_or_null(&leaf["line"], context);
        assert_u64(&leaf["steps"], context);
        assert!(
            [
                "proved",
                "refuted",
                "unproved",
                "stepsExceeded",
                "representation"
            ]
            .contains(&leaf["class"].as_str().unwrap()),
            "{context}: {leaf}"
        );
        assert_u64(&leaf["limit"], context);
    }
}

// 待ち・効果の操作・外部の関数・割当て・列の切り詰めを一度の実行で起こす例。`depth` の再帰は
// `--profiler-max-frames=8` を越え、葉の外部の関数を呼ぶ。
const EVERYTHING: &str = "\
import Benitoite.Unofficial.IO.Clock
effect Ask
  function ask(value: Integer) -> Integer
end effect
@external(\"wasm\", \"spin.wasm\", \"work\")
function work(n: Integer) -> Integer
function depth(n: Integer) -> Integer
  return if n = 0 then
    work(1000)
  else
    bind result <- depth(n - 1)
    result + 1
  end if
end function
function main() -> Unit uses Clock.Time
  bind value <- handle
    ask(1)
  with
    case ask(n) -> resume(n + 1)
  end handle
  Clock.sleep(1)
  bind _ <- String.repeat(s: \"profile\", n: 64)
  bind _ <- depth(20)
  return ()
end function
";

fn spin_wasm(directory: &Path) {
    let spin = wat::parse_str(
        r#"(component
        (core module $m
          (func (export "work") (param i64) (result i64)
            (local $i i64)
            (loop $l
              (local.set $i (i64.add (local.get $i) (i64.const 1)))
              (br_if $l (i64.lt_s (local.get $i) (local.get 0))))
            (local.get $i)))
        (core instance $i (instantiate $m))
        (func (export "work") (param "n" s64) (result s64) (canon lift (core func $i "work"))))"#,
    )
    .unwrap();
    fs::write(directory.join("spin.wasm"), spin).unwrap();
}

// 関門: `--version=json` の `formats` は、プロファイラが書く二つの形式 `runProfile`・`checkProfile` を版 1 で示し、
// 書いたプロファイルの `kind` と `schemaVersion` はその鍵と版である（06-01「Version and supported format queries」）。
#[test]
fn version_json_advertises_the_run_and_check_profile_formats() {
    let output = command().arg("--version=json").output().unwrap();
    assert_eq!(exit_code(&output), 0, "{output:?}");
    let version: Value = serde_json::from_slice(&output.stdout).unwrap();
    let formats = &version["formats"];
    assert_eq!(formats["runProfile"], json!([1]), "{version}");
    assert_eq!(formats["checkProfile"], json!([1]), "{version}");
    let directory = TestDirectory::new();
    directory.write("main.bnt", "function main() -> Unit\nend function\n");
    for (subcommand, kind) in [("run", "runProfile"), ("check", "checkProfile")] {
        let output = run_in(
            directory.path(),
            &[subcommand, "--profiler-output=p.json", "main.bnt"],
        );
        assert_eq!(exit_code(&output), 0, "{subcommand}: {output:?}");
        let profile = read(directory.path(), "p.json");
        assert_eq!(profile["kind"], kind, "{subcommand}");
        assert!(
            array(&formats[kind], kind).contains(&profile["schemaVersion"]),
            "{subcommand}: {profile}"
        );
    }
}

// 関門: 実行のプロファイルは 06-01「Run profile」の表の全ての欄を、決まった型で、表に無い欄を持たずに書く。回数の
// 標本の形（間隔 1）で、標本・要約・待ち・割当て・効果の操作・外部の関数・切り詰めた枠の配列が空でない例を使い、
// 時間の形の起動と `test` の起動の欄も確かめる。
#[test]
fn run_profiles_have_every_field_of_their_table_and_no_other() {
    let directory = TestDirectory::new();
    spin_wasm(directory.path());
    directory.write("everything.bnt", EVERYTHING);
    let producer = report_producer(directory.path(), "everything.bnt");
    assert!(producer.is_object(), "{producer}");
    assert_fields(&producer, &["name", "version", "build"], "producer");
    let output = run_in(
        directory.path(),
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-sampling=calls",
            "--profiler-calls-interval=1",
            "--profiler-alloc-interval=1",
            "--profiler-max-frames=8",
            "everything.bnt",
        ],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    let profile = read(directory.path(), "p.json");
    assert_profile_shape(&profile, "calls");
    assert_run_profile_fields(
        &profile,
        &producer,
        &[
            "stages",
            "sources",
            "frames",
            "samples.stacks",
            "summary",
            "waits",
            "allocations.stacks",
            "operations",
            "externals",
        ],
        "calls",
    );
    assert_eq!(profile["command"], "run");
    assert_eq!(
        profile["sampling"]["maxFrames"],
        json!({"total": 8, "root": 1, "leaf": 7})
    );
    assert!(
        array(&profile["frames"], "calls")
            .iter()
            .any(|frame| frame["kind"] == "truncated"),
        "{profile}"
    );
    assert!(profile["truncatedStacks"].as_u64().unwrap() > 0);
    // 時間の形の起動。標本の数は時間に依るので、空でない配列は求めない。
    let output = run_in(
        directory.path(),
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-time-interval=100us",
            "everything.bnt",
        ],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    let profile = read(directory.path(), "p.json");
    assert_profile_shape(&profile, "time");
    assert_run_profile_fields(
        &profile,
        &producer,
        &["waits", "operations", "externals"],
        "time",
    );
    // `test` の起動は `tests` の行を持つ。
    directory.write(
        "tested.bnt",
        "@test\nfunction adds() -> Unit uses Assert.Check\n  Assert.equal(actual: 1 + 1, expected: 2)\nend function\n",
    );
    let output = run_in(
        directory.path(),
        &[
            "test",
            "--profiler-output=p.json",
            "--profiler-sampling=calls",
            "--profiler-calls-interval=1",
            "tested.bnt",
        ],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    let profile = read(directory.path(), "p.json");
    assert_profile_shape(&profile, "test");
    assert_run_profile_fields(&profile, &producer, &["tests", "frames"], "test");
    assert_eq!(profile["command"], "test");
}

// 篩型の定数と関数を持つ入口。
const REFINED: &str = "const base: refinement(v: Integer) where 10 < v end refinement = 20\nfunction shift(x: refinement(v: Integer) where v > 0) -> refinement(v: Integer) where v > 1\n  return x + 1\nend function\nfunction main() -> Unit\n  bind _ <- shift(base)\nend function\n";

// 関門: 検査のプロファイルは 06-01「Check profile」の表の全ての欄を、決まった型で、表に無い欄を持たずに書く。通る
// 検査、篩の義務が証明できない検査、解析できない検査のそれぞれで、`--report=json` と一緒のときも同じ。
#[test]
fn check_profiles_have_every_field_of_their_table_and_no_other() {
    let directory = TestDirectory::new();
    directory.write("refined.bnt", REFINED);
    directory.write(
        "broken.bnt",
        "function shrink(x: refinement(v: Integer) where v > 0) -> refinement(v: Integer) where v > 1\n  return x\nend function\nfunction main() -> Unit\n  bind _ <- shrink(3)\nend function\n",
    );
    directory.write("parse.bnt", "function main( -> Unit\nend function\n");
    let producer = report_producer(directory.path(), "refined.bnt");
    for (script, status, kind) in [
        ("refined.bnt", 0, "completed"),
        ("broken.bnt", 2, "checkError"),
        ("parse.bnt", 2, "checkError"),
    ] {
        for report in [false, true] {
            let context = format!("{script} {report}");
            let mut args = vec!["check", "--profiler-output=c.json"];
            if report {
                args.push("--report=json");
            }
            args.push(script);
            let output = run_in(directory.path(), &args);
            assert_eq!(exit_code(&output), status, "{context}: {output:?}");
            let profile = read(directory.path(), "c.json");
            assert_check_profile_fields(&profile, &producer, &context);
            assert_eq!(
                profile["end"],
                json!({"kind": kind, "exitStatus": status}),
                "{context}"
            );
            assert!(!array(&profile["stages"], &context).is_empty(), "{context}");
            assert!(
                !array(&profile["sources"], &context).is_empty(),
                "{context}"
            );
            if script != "parse.bnt" {
                // 本体の行と採った葉がある例で、要素の欄を確かめる。定数の行も一つある。
                let bodies = array(&profile["bodies"], &context);
                assert!(
                    bodies.iter().any(|body| body["kind"] == "constant") || script == "broken.bnt",
                    "{context}: {profile}"
                );
                assert!(!bodies.is_empty(), "{context}");
                assert!(
                    !array(&profile["topLeaves"], &context).is_empty(),
                    "{context}"
                );
            }
        }
    }
}

// 関門: 実行の前に終わる `run` の起動も、プロファイルを書き、終了状態は付けないときと同じである。読めないスクリプト・
// 解析の誤りは `load` の段だけの `checkError`、効果の上限の誤り（E0512）は検査の段の `checkError`、UTF-8 でない
// 引数は脱糖とコード生成まで走った `runtimeError` である（06-01「Profiler options」の終わり方、「Run profile」の
// `end` と `stages`）。
#[test]
fn runs_that_end_before_execution_write_a_profile_with_the_unchanged_exit_status() {
    let directory = TestDirectory::new();
    directory.write(
        "parse.bnt",
        "function main() -> Unit\n  bind x <- 1 +\nend function\n",
    );
    directory.write(
        "writes.bnt",
        "import Benitoite.Unofficial.IO.Console\nfunction main() -> Unit uses Console.Write\n  Console.writeLine(\"x\")\nend function\n",
    );
    let check_stages = CHECK_STAGES.to_vec();
    let mut compiled = CHECK_STAGES.to_vec();
    compiled.extend(["desugar", "codegen"]);
    let cases: Vec<(Vec<&str>, i32, &str, Vec<&str>)> = vec![
        (vec!["missing.bnt"], 2, "checkError", vec!["load"]),
        (vec!["parse.bnt"], 2, "checkError", vec!["load"]),
        (
            vec!["--allow-effects=Clock.Time", "writes.bnt"],
            2,
            "checkError",
            check_stages,
        ),
    ];
    for (args, status, kind, stages) in cases {
        let context = format!("{args:?}");
        let mut plain = vec!["run"];
        plain.extend(&args);
        let plain = run_in(directory.path(), &plain);
        let mut profiled = vec!["run", "--profiler-output=p.json"];
        profiled.extend(&args);
        let output = run_in(directory.path(), &profiled);
        assert_eq!(exit_code(&plain), status, "{context}: {plain:?}");
        assert_eq!(exit_code(&output), status, "{context}: {output:?}");
        assert_eq!(plain.stdout, output.stdout, "{context}");
        assert_eq!(plain.stderr, output.stderr, "{context}");
        let profile = read(directory.path(), "p.json");
        assert_profile_shape(&profile, &context);
        assert_eq!(
            profile["end"],
            json!({"kind": kind, "exitStatus": status}),
            "{context}"
        );
        let names: Vec<&str> = array(&profile["stages"], &context)
            .iter()
            .map(|stage| stage["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, stages, "{context}");
        assert_eq!(profile["frames"], json!([]), "{context}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let argument = std::ffi::OsStr::from_bytes(b"\xff");
        let output = command()
            .current_dir(directory.path())
            .args(["run", "--profiler-output=p.json", "writes.bnt"])
            .arg(argument)
            .output()
            .unwrap();
        assert_eq!(exit_code(&output), 1, "{output:?}");
        let profile = read(directory.path(), "p.json");
        assert_profile_shape(&profile, "argument");
        assert_eq!(
            profile["end"],
            json!({"kind": "runtimeError", "exitStatus": 1})
        );
        let names: Vec<&str> = array(&profile["stages"], "argument")
            .iter()
            .map(|stage| stage["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, compiled);
    }
}

// 関門: `test` と `check` でも、開けたが書けないプロファイル（読み手の閉じた管）は、標準エラー出力の最後にパスを
// 示す一行を書くだけで、終了状態を変えない（06-01「Profiler options」）。
#[cfg(unix)]
#[test]
fn test_and_check_profiles_that_cannot_be_written_leave_the_exit_status_unchanged() {
    use std::process::Stdio;
    let directory = TestDirectory::new();
    directory.write(
        "passes.bnt",
        "@test\nfunction passes() -> Unit uses Assert.Check\n  Assert.equal(actual: 1, expected: 1)\nend function\n",
    );
    directory.write(
        "fails.bnt",
        "@test\nfunction fails() -> Unit uses Assert.Check\n  Assert.equal(actual: 1, expected: 2)\nend function\n",
    );
    directory.write("main.bnt", "function main() -> Unit\nend function\n");
    directory.write(
        "broken.bnt",
        "function main() -> Unit\n  missing()\nend function\n",
    );
    for (subcommand, script, status) in [
        ("test", "passes.bnt", 0),
        ("test", "fails.bnt", 1),
        ("check", "main.bnt", 0),
        ("check", "broken.bnt", 2),
    ] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let output = command()
            .current_dir(directory.path())
            .args([subcommand, "--profiler-output=/dev/stdout", script])
            .stdout(Stdio::from(writer))
            .stderr(Stdio::piped())
            .output()
            .unwrap();
        let context = format!("{subcommand} {script}");
        assert_eq!(exit_code(&output), status, "{context}: {output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        let last = stderr.lines().last().unwrap_or_default();
        assert!(
            last.starts_with("cannot write the profile file `/dev/stdout`: "),
            "{context}: {stderr}"
        );
        assert!(stderr.ends_with('\n'), "{context}: {stderr}");
        assert_eq!(
            stderr.matches("cannot write the profile file").count(),
            1,
            "{context}: {stderr}"
        );
    }
}

// 関門: 検査の途中の処理系の不具合で終わった `check` も、`internalError` と終了状態 3 のプロファイルを書く。段の時計の
// 記録は段のスレッドと一緒に捨てられるので、段と本体の行は空である（06-01「Check profile」の `end`）。開発用の
// panic はデバッグのビルドでだけ読む。
#[test]
fn an_internal_error_during_check_writes_the_check_profile() {
    if !cfg!(debug_assertions) {
        return;
    }
    let directory = TestDirectory::new();
    directory.write("main.bnt", "function main() -> Unit\nend function\n");
    let producer = report_producer(directory.path(), "main.bnt");
    let output = command()
        .current_dir(directory.path())
        .env("BENITOITE_DEV_PANIC", "check")
        .args(["check", "--profiler-output=p.json", "main.bnt"])
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 3, "{output:?}");
    let profile = read(directory.path(), "p.json");
    assert_check_profile_fields(&profile, &producer, "internal");
    assert_eq!(
        profile["end"],
        json!({"kind": "internalError", "exitStatus": 3})
    );
    assert_eq!(profile["stages"], json!([]));
    assert_eq!(profile["bodies"], json!([]));
}

// 関門: `check --report=json` で検査の後の報告の組み立ても、その後の代わりの報告の組み立ても処理系の不具合で失敗した
// とき、報告は標準出力に書かず、処理系の不具合を標準エラー出力に書いて終了状態 3 で終わり、その後もプロファイルを
// `internalError` と終了状態 3 で書く（06-01「Profiler options」「Check profile」）。検査は終えているので、段と本体の
// 行は残る。二度の失敗は開発用の指定 `check-report` で起こし、デバッグのビルドでだけ読む。
#[test]
fn a_check_report_that_cannot_be_assembled_twice_still_writes_the_check_profile() {
    if !cfg!(debug_assertions) {
        return;
    }
    let directory = TestDirectory::new();
    directory.write("main.bnt", "function main() -> Unit\nend function\n");
    let producer = report_producer(directory.path(), "main.bnt");
    let output = command()
        .current_dir(directory.path())
        .env("BENITOITE_DEV_PANIC", "check-report")
        .args([
            "check",
            "--report=json",
            "--profiler-output=p.json",
            "main.bnt",
        ])
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 3, "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr.matches("BENITOITE_DEV_PANIC=check-report").count(),
        1,
        "{stderr}"
    );
    let profile = read(directory.path(), "p.json");
    assert_check_profile_fields(&profile, &producer, "report assembly");
    assert_eq!(
        profile["end"],
        json!({"kind": "internalError", "exitStatus": 3})
    );
    assert!(
        !array(&profile["stages"], "report assembly").is_empty(),
        "{profile}"
    );
    assert!(
        array(&profile["bodies"], "report assembly")
            .iter()
            .any(|body| body["symbol"] == "main" && body["library"] == false),
        "{profile}"
    );
}
