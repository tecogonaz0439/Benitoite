//! 関門: `run` の実行のプロファイルと折り畳んだ列を、実際の CLI で確かめる。全ての終わり方で一度だけ書き、
//! 終了状態を変えないこと、欄の形と配列の順の不変条件、折り畳んだ列の合算と空のファイル、書けないときの一行
//! （設計書 06-01「Profiler options」「Run profile」「Folded stacks」、07-03「Profiler testing」）。
//! 時間に依る数は大きさを確かめず、形と不変条件だけを確かめる。

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

use super::{TestDirectory, command, exit_code};

const MAIN: &str = "function main() -> Unit\nend function\n";
const FIB: &str = "\
function fib(n: Integer) -> Integer
  return if n < 2 then
    n
  else
    fib(n - 1) + fib(n - 2)
  end if
end function

function main() -> Unit
  bind _ <- fib(22)
  return ()
end function
";

fn profiled(directory: &Path, options: &[&str], script: &str) -> Output {
    command()
        .current_dir(directory)
        .arg("run")
        .args(options)
        .arg(script)
        .output()
        .unwrap()
}

fn read_profile(directory: &Path) -> Value {
    let bytes = fs::read(directory.join("p.json")).unwrap();
    assert_eq!(bytes.last(), Some(&b'\n'), "a run profile ends with LF");
    serde_json::from_slice(&bytes).unwrap()
}

// 06-01 の枠の種類の順
const KINDS: [&str; 12] = [
    "function",
    "lambda",
    "method",
    "handle",
    "clause",
    "lazy",
    "builtin",
    "external",
    "gc",
    "task",
    "test",
    "truncated",
];

fn kind_rank(kind: &Value) -> usize {
    KINDS
        .iter()
        .position(|name| kind == name)
        .unwrap_or_else(|| panic!("unknown frame kind {kind}"))
}

// 無いものを後にする値の順。`sources` の位置と行に使う。
fn rank(value: Option<u64>) -> (bool, u64) {
    (value.is_none(), value.unwrap_or(0))
}

// 列の順の比べ。`frames` を添字ごと（真の接頭辞が先）、続けて `lines`（null が先）。
fn stack_key(stack: &Value) -> (Vec<u64>, Vec<Option<u64>>) {
    (
        stack["frames"]
            .as_array()
            .unwrap()
            .iter()
            .map(|frame| frame.as_u64().unwrap())
            .collect(),
        stack["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(Value::as_u64)
            .collect(),
    )
}

// 欄の形と、配列の順・合計の不変条件を確かめる。
fn assert_profile_shape(profile: &Value, context: &str) {
    assert_eq!(profile["schemaVersion"], 1, "{context}");
    assert_eq!(profile["kind"], "runProfile", "{context}");
    assert_eq!(profile["command"], "run", "{context}");
    assert_eq!(profile["tests"], Value::Null, "{context}");
    assert!(profile["producer"].is_object(), "{context}");
    for field in ["waits", "operations", "externals"] {
        assert_eq!(profile[field], json!([]), "{context}: {field}");
    }
    let totals = &profile["totals"];
    for field in ["wall", "running", "idle", "gc", "external", "collections"] {
        assert!(totals[field].is_u64(), "{context}: totals.{field}");
    }
    assert!(
        totals["running"].as_u64().unwrap() <= totals["wall"].as_u64().unwrap(),
        "{context}"
    );
    let allocations = &profile["allocations"];
    assert_eq!(allocations["interval"]["unit"], "bytes", "{context}");
    assert!(allocations["seed"].is_u64(), "{context}");
    assert!(allocations["totalBytes"].is_u64(), "{context}");
    let sources: Vec<&str> = profile["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|source| {
            assert!(source["displayName"].is_string(), "{context}");
            assert!(
                source["kind"] == "user" || source["kind"] == "prelude",
                "{context}"
            );
            source["id"].as_str().unwrap()
        })
        .collect();
    let frames = profile["frames"].as_array().unwrap();
    let frame_key = |frame: &Value| {
        let source = frame["source"].as_str().map(|id| {
            u64::try_from(sources.iter().position(|known| *known == id).unwrap()).unwrap()
        });
        (
            rank(source),
            rank(frame["line"].as_u64()),
            frame["name"].as_str().unwrap().to_owned(),
            kind_rank(&frame["kind"]),
            frame["omitted"].as_u64(),
        )
    };
    for frame in frames {
        // ソースと行は両方あるか、両方とも無い。
        assert_eq!(
            frame["source"].is_null(),
            frame["line"].is_null(),
            "{context}: {frame}"
        );
        assert_eq!(
            frame.get("omitted").is_some(),
            frame["kind"] == "truncated",
            "{context}: {frame}"
        );
    }
    for pair in frames.windows(2) {
        assert!(
            frame_key(&pair[0]) < frame_key(&pair[1]),
            "{context}: frames out of order: {} {}",
            pair[0],
            pair[1]
        );
    }
    let samples = &profile["samples"];
    let stacks = samples["stacks"].as_array().unwrap();
    let mut total = 0;
    let mut seen = HashSet::new();
    for stack in stacks {
        let (indices, lines) = stack_key(stack);
        assert_eq!(indices.len(), lines.len(), "{context}: {stack}");
        assert!(
            indices
                .iter()
                .all(|&index| usize::try_from(index).unwrap() < frames.len()),
            "{context}"
        );
        let weight = stack["weight"].as_u64().unwrap();
        assert!(weight > 0, "{context}");
        total += weight;
        assert!(seen.insert((indices, lines)), "{context}: duplicate stack");
    }
    for pair in stacks.windows(2) {
        let (a, b) = (pair[0]["weight"].as_u64(), pair[1]["weight"].as_u64());
        assert!(
            a > b || (a == b && stack_key(&pair[0]) < stack_key(&pair[1])),
            "{context}: stacks out of order"
        );
    }
    assert_eq!(samples["count"].as_u64().unwrap(), total, "{context}");
    assert!(
        samples["taken"].as_u64().unwrap() <= total,
        "{context}: each read has a positive weight"
    );
    assert!(
        samples["late"].as_u64().unwrap() <= samples["taken"].as_u64().unwrap(),
        "{context}"
    );
    // `summary` は葉の重みと、列ごとに一度数えた重みを、決まった順で示す。
    let mut own = vec![0u64; frames.len()];
    let mut containing = vec![0u64; frames.len()];
    for stack in stacks {
        let (indices, _) = stack_key(stack);
        let weight = stack["weight"].as_u64().unwrap();
        own[usize::try_from(*indices.last().unwrap()).unwrap()] += weight;
        let distinct: HashSet<u64> = indices.into_iter().collect();
        for index in distinct {
            containing[usize::try_from(index).unwrap()] += weight;
        }
    }
    let mut expected: Vec<(usize, u64, u64)> = own
        .iter()
        .zip(&containing)
        .enumerate()
        .filter(|(_, (own, _))| **own > 0)
        .map(|(frame, (own, total))| (frame, *own, *total))
        .collect();
    expected.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.cmp(&a.2)).then(a.0.cmp(&b.0)));
    expected.truncate(30);
    let expected: Vec<Value> = expected
        .into_iter()
        .map(|(frame, own, total)| json!({"frame": frame, "self": own, "total": total}))
        .collect();
    assert_eq!(profile["summary"], Value::Array(expected), "{context}");
    assert!(profile["truncatedStacks"].is_u64(), "{context}");
}

fn stage_names(profile: &Value) -> Vec<&str> {
    profile["stages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|stage| {
            assert!(stage["time"].is_u64());
            stage["name"].as_str().unwrap()
        })
        .collect()
}

#[test]
fn every_way_a_run_ends_writes_one_profile_with_the_unchanged_exit_status() {
    let directory = TestDirectory::new();
    directory.write("completed.bnt", MAIN);
    directory.write(
        "main_error.bnt",
        "function main() -> Result[Unit, String]\n  return Result.Error(\"failed\")\nend function\n",
    );
    directory.write(
        "runtime_error.bnt",
        "import Benitoite.Unofficial.IO.Console\nfunction main() -> Unit uses Console.Write\n  return Console.writeLine(Integer.toString(-9223372036854775808 div -1))\nend function\n",
    );
    directory.write(
        "resource.bnt",
        "function recurse(n: Integer) -> Integer\n  return if n = 0 then\n    0\n  else\n    bind result <- recurse(n - 1)\n    result + 1\n  end if\nend function\nfunction main() -> Unit\n  bind _ <- recurse(10000)\n  return ()\nend function\n",
    );
    directory.write(
        "exit.bnt",
        "import Benitoite.Unofficial.IO.Process\nfunction main() -> Unit uses Process.Exit\n  Process.exit(7)\nend function\n",
    );
    directory.write(
        "die.bnt",
        "import Benitoite.Unofficial.IO.Process\nfunction main() -> Unit uses Process.Exit\n  bind _ <- try Option.None or die\n  return ()\nend function\n",
    );
    directory.write(
        "check_error.bnt",
        "function main() -> Unit\n  missing()\nend function\n",
    );
    directory.write(
        "write.bnt",
        "import Benitoite.Unofficial.IO.Console\nfunction main() -> Unit uses Console.Write\n  Console.writeLine(\"one\")\n  Console.writeLine(\"two\")\nend function\n",
    );
    let cases: &[(&str, &[&str], i32, &str)] = &[
        ("completed.bnt", &[], 0, "completed"),
        ("main_error.bnt", &[], 1, "mainError"),
        ("runtime_error.bnt", &[], 1, "runtimeError"),
        (
            "resource.bnt",
            &["--max-call-stack=64KiB"],
            1,
            "resourceExhausted",
        ),
        ("exit.bnt", &[], 7, "exit"),
        ("die.bnt", &[], 1, "exit"),
        ("check_error.bnt", &[], 2, "checkError"),
    ];
    for (script, extra, status, kind) in cases {
        for sampling in [
            &["--profiler-sampling=time", "--profiler-time-interval=100us"][..],
            &["--profiler-sampling=calls"][..],
        ] {
            let context = format!("{script} {sampling:?}");
            let mut options = vec!["--profiler-output=p.json"];
            options.extend_from_slice(sampling);
            options.extend_from_slice(extra);
            let output = profiled(directory.path(), &options, script);
            assert_eq!(exit_code(&output), *status, "{context}: {output:?}");
            let profile = read_profile(directory.path());
            assert_profile_shape(&profile, &context);
            assert_eq!(
                profile["end"],
                json!({"kind": kind, "exitStatus": status}),
                "{context}"
            );
            assert!(
                !profile["sources"].as_array().unwrap().is_empty(),
                "{context}"
            );
            if *kind == "checkError" {
                // 実行の前に終わった起動は `execute` の段を持たず、標本も無い（検査の段の時間はまだ書かない）。
                assert_eq!(stage_names(&profile), Vec::<&str>::new(), "{context}");
                assert_eq!(profile["totals"]["wall"], 0, "{context}");
                assert_eq!(profile["frames"], json!([]), "{context}");
            } else {
                assert_eq!(stage_names(&profile), ["execute"], "{context}");
            }
            if sampling.contains(&"--profiler-sampling=calls") {
                assert_eq!(profile["sampling"]["mode"], "calls", "{context}");
                assert!(profile["sampling"]["seed"].is_u64(), "{context}");
                assert_eq!(
                    profile["sampling"]["interval"],
                    json!({"value": 10000, "unit": "calls"}),
                    "{context}"
                );
            } else {
                assert_eq!(profile["sampling"]["mode"], "time", "{context}");
                assert_eq!(profile["sampling"]["seed"], Value::Null, "{context}");
                assert_eq!(
                    profile["sampling"]["interval"],
                    json!({"value": 100, "unit": "microseconds"}),
                    "{context}"
                );
            }
            assert_eq!(
                profile["sampling"]["maxFrames"],
                json!({"total": 256, "root": 32, "leaf": 224}),
                "{context}"
            );
        }
    }
    // 処理系の不具合: 実行の途中（最初の書き込みの後）と、実行の前（検査の途中）。開発用の panic はデバッグの
    // ビルドでだけ読む。
    if cfg!(debug_assertions) {
        for (script, panic, stages) in [
            ("write.bnt", "run", &["execute"][..]),
            ("completed.bnt", "check", &[][..]),
        ] {
            let output = command()
                .current_dir(directory.path())
                .args(["run", "--profiler-output=p.json", script])
                .env("BENITOITE_DEV_PANIC", panic)
                .output()
                .unwrap();
            assert_eq!(exit_code(&output), 3, "{panic}: {output:?}");
            let profile = read_profile(directory.path());
            assert_profile_shape(&profile, panic);
            assert_eq!(
                profile["end"],
                json!({"kind": "internalError", "exitStatus": 3}),
                "{panic}"
            );
            assert_eq!(stage_names(&profile), stages, "{panic}");
        }
    }
}

#[test]
fn a_sampled_run_writes_consistent_stacks_and_folded_lines() {
    let directory = TestDirectory::new();
    directory.write("fib.bnt", FIB);
    for frames in ["8", "256", "4096"] {
        let max_frames = format!("--profiler-max-frames={frames}");
        let output = profiled(
            directory.path(),
            &[
                "--profiler-output=p.json",
                "--profiler-time-interval=100us",
                &max_frames,
            ],
            "fib.bnt",
        );
        assert_eq!(exit_code(&output), 0, "{output:?}");
        let profile = read_profile(directory.path());
        assert_profile_shape(&profile, &max_frames);
        let names: Vec<&str> = profile["frames"]
            .as_array()
            .unwrap()
            .iter()
            .map(|frame| frame["name"].as_str().unwrap())
            .collect();
        // 標本の全ての列は `main` から始まる。
        for stack in profile["samples"]["stacks"].as_array().unwrap() {
            let first = stack["frames"][0].as_u64().unwrap();
            assert_eq!(names[usize::try_from(first).unwrap()], "main", "{stack}");
        }
        let output = profiled(
            directory.path(),
            &[
                "--profiler-output=p.json",
                "--profiler-format=folded",
                "--profiler-time-interval=100us",
                &max_frames,
            ],
            "fib.bnt",
        );
        assert_eq!(exit_code(&output), 0, "{output:?}");
        let text = fs::read_to_string(directory.path().join("p.json")).unwrap();
        let mut previous: Option<&str> = None;
        let mut sequences = HashSet::new();
        for line in text.split_terminator('\n') {
            let (sequence, weight) = line.rsplit_once(' ').unwrap();
            assert!(weight.parse::<u64>().unwrap() > 0, "{line}");
            assert!(sequence.starts_with("main"), "{line}");
            assert!(
                sequence
                    .split(';')
                    .all(|name| name == "main" || name == "fib" || name.starts_with("<truncated ")),
                "{line}"
            );
            // 名前の並びが同じ列は一行に合わさり、行は辞書順に並ぶ。
            assert!(sequences.insert(sequence.to_owned()), "{line}");
            assert!(previous.is_none_or(|previous| previous < line), "{line}");
            previous = Some(line);
        }
        assert!(text.is_empty() || text.ends_with('\n'));
    }
}

#[test]
fn folded_stacks_without_samples_are_an_empty_file() {
    let directory = TestDirectory::new();
    directory.write("main.bnt", MAIN);
    fs::write(directory.path().join("p.json"), "previous\n").unwrap();
    // `calls` の形は、まだ呼出しの回数の標本を取らないので、標本は無い。
    let output = profiled(
        directory.path(),
        &[
            "--profiler-output=p.json",
            "--profiler-format=folded",
            "--profiler-sampling=calls",
        ],
        "main.bnt",
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert_eq!(fs::read(directory.path().join("p.json")).unwrap(), b"");
}

// 開けたが書けない出力（読み手の閉じた管）。標準エラー出力にパスを示す一行を書き、終了状態は変えない。
#[cfg(unix)]
#[test]
fn a_profile_that_cannot_be_written_leaves_the_exit_status_unchanged() {
    let directory = TestDirectory::new();
    directory.write("main.bnt", MAIN);
    directory.write(
        "exit.bnt",
        "import Benitoite.Unofficial.IO.Process\nfunction main() -> Unit uses Process.Exit\n  Process.exit(5)\nend function\n",
    );
    // JSON は常に中身があるので、書く誤りが必ず起きる。
    for (script, status) in [("main.bnt", 0), ("exit.bnt", 5)] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let output = Command::new(env!("CARGO_BIN_EXE_benitoite"))
            .current_dir(directory.path())
            .env_remove("BENITOITE_DEV_PANIC")
            .args(["run", "--profiler-output=/dev/stdout", script])
            .stdout(Stdio::from(writer))
            .stderr(Stdio::piped())
            .output()
            .unwrap();
        assert_eq!(exit_code(&output), status, "{script}: {output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.starts_with("cannot write the profile file `/dev/stdout`: "),
            "{script}: {stderr}"
        );
        assert!(stderr.ends_with('\n'), "{script}: {stderr}");
        assert_eq!(stderr.lines().count(), 1, "{script}: {stderr}");
    }
}
