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
pub(super) fn assert_profile_shape(profile: &Value, context: &str) {
    assert_eq!(profile["schemaVersion"], 1, "{context}");
    assert_eq!(profile["kind"], "runProfile", "{context}");
    // `run` は `tests` が null、`test` は始まった試験ごとの行（`<test …>` の枠と結果）を持つ。
    match profile["command"].as_str() {
        Some("run") => assert_eq!(profile["tests"], Value::Null, "{context}"),
        Some("test") => {
            for row in profile["tests"].as_array().unwrap() {
                let frame =
                    &profile["frames"][usize::try_from(row["frame"].as_u64().unwrap()).unwrap()];
                assert_eq!(frame["kind"], "test", "{context}: {row}");
                assert!(
                    ["passed", "failed", "interrupted", "internalError"]
                        .contains(&row["outcome"].as_str().unwrap()),
                    "{context}: {row}"
                );
            }
        }
        _ => panic!("{context}: {}", profile["command"]),
    }
    assert!(profile["producer"].is_object(), "{context}");
    assert_operations_shape(profile, context);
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
    // `summary` は葉の重みと、列ごとに一度数えた重みを、決まった順で示す。枠の無い列（補助の関数の枠だけだった列）は
    // どの行にも数えない（06-01「Run profile」の枠の名前）。
    let mut own = vec![0u64; frames.len()];
    let mut containing = vec![0u64; frames.len()];
    for stack in stacks {
        let (indices, _) = stack_key(stack);
        let weight = stack["weight"].as_u64().unwrap();
        if let Some(&leaf) = indices.last() {
            own[usize::try_from(leaf).unwrap()] += weight;
        }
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
    assert_waits_shape(profile, frames.len(), context);
    assert_externals_shape(profile, context);
}

// `operations` の行は操作と位置ごとに一つで、`clauses = captured + direct`、`clauses` の降順、同じなら操作の名前、
// 位置の順に並ぶ（06-01「Run profile」の `operations`）。
fn assert_operations_shape(profile: &Value, context: &str) {
    let sources: Vec<&str> = profile["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|source| source["id"].as_str().unwrap())
        .collect();
    let rows = profile["operations"].as_array().unwrap();
    let key = |row: &Value| {
        let site = &row["site"];
        assert_eq!(
            site["source"].is_null(),
            site["line"].is_null(),
            "{context}: {row}"
        );
        (
            std::cmp::Reverse(row["clauses"].as_u64().unwrap()),
            row["operation"].as_str().unwrap().to_owned(),
            rank(site["source"].as_str().map(|id| {
                u64::try_from(sources.iter().position(|known| *known == id).unwrap()).unwrap()
            })),
            rank(site["line"].as_u64()),
        )
    };
    for row in rows {
        let count = |field: &str| row[field].as_u64().unwrap();
        assert_eq!(
            count("clauses"),
            count("captured") + count("direct"),
            "{context}: {row}"
        );
        assert!(
            count("resumed") + count("dropped") <= count("captured"),
            "{context}: {row}"
        );
    }
    for pair in rows.windows(2) {
        assert!(
            key(&pair[0]) < key(&pair[1]),
            "{context}: operations out of order"
        );
    }
}

// 06-01 の待つ理由の順
const REASONS: [&str; 9] = [
    "worker",
    "timer",
    "readiness",
    "output",
    "lend",
    "release",
    "taskEnd",
    "lazy",
    "response",
];

fn reason_rank(reason: &Value) -> usize {
    REASONS
        .iter()
        .position(|name| reason == name)
        .unwrap_or_else(|| panic!("unknown wait reason {reason}"))
}

// `waits` の欄の形と順。理由と列の組は一つずつで、数は正、時間の降順、同じなら理由の順、列の順。
fn assert_waits_shape(profile: &Value, frames: usize, context: &str) {
    let waits = profile["waits"].as_array().unwrap();
    let mut seen = HashSet::new();
    for wait in waits {
        let (indices, lines) = stack_key(&wait["stack"]);
        assert_eq!(indices.len(), lines.len(), "{context}: {wait}");
        assert!(
            indices
                .iter()
                .all(|&index| usize::try_from(index).unwrap() < frames),
            "{context}: {wait}"
        );
        assert!(wait["count"].as_u64().unwrap() > 0, "{context}: {wait}");
        assert!(wait["time"].is_u64(), "{context}: {wait}");
        assert!(
            seen.insert((reason_rank(&wait["reason"]), indices, lines)),
            "{context}: duplicate wait"
        );
    }
    for pair in waits.windows(2) {
        let (a, b) = (pair[0]["time"].as_u64(), pair[1]["time"].as_u64());
        let order = (
            reason_rank(&pair[0]["reason"]),
            stack_key(&pair[0]["stack"]),
        ) < (
            reason_rank(&pair[1]["reason"]),
            stack_key(&pair[1]["stack"]),
        );
        assert!(a > b || (a == b && order), "{context}: waits out of order");
    }
}

// `externals` の欄の形と順。時間の降順、同じなら名前の順。`guestTime` は `time` を超えない。
fn assert_externals_shape(profile: &Value, context: &str) {
    let externals = profile["externals"].as_array().unwrap();
    for external in externals {
        assert!(external["name"].is_string(), "{context}: {external}");
        assert!(external["calls"].as_u64().unwrap() > 0, "{context}");
        assert!(
            external["guestTime"].as_u64().unwrap() <= external["time"].as_u64().unwrap(),
            "{context}: {external}"
        );
        assert!(
            external["time"].as_u64().unwrap() <= profile["totals"]["external"].as_u64().unwrap(),
            "{context}: {external}"
        );
    }
    for pair in externals.windows(2) {
        let (a, b) = (pair[0]["time"].as_u64(), pair[1]["time"].as_u64());
        assert!(
            a > b || (a == b && pair[0]["name"].as_str() < pair[1]["name"].as_str()),
            "{context}: externals out of order"
        );
    }
}

fn frame_names(profile: &Value) -> Vec<String> {
    profile["frames"]
        .as_array()
        .unwrap()
        .iter()
        .map(|frame| frame["name"].as_str().unwrap().to_owned())
        .collect()
}

// 理由 `reason` の待ちの列の、枠の名前の並び。
fn wait_stacks(profile: &Value, reason: &str) -> Vec<(Vec<String>, u64)> {
    let names = frame_names(profile);
    profile["waits"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|wait| wait["reason"] == reason)
        .map(|wait| {
            (
                stack_key(&wait["stack"])
                    .0
                    .into_iter()
                    .map(|index| names[usize::try_from(index).unwrap()].clone())
                    .collect(),
                wait["count"].as_u64().unwrap(),
            )
        })
        .collect()
}

// 検査の段の名前と順（設計書 06-01「Check profile」）。
pub(super) const CHECK_STAGES: [&str; 6] = [
    "load",
    "resolve",
    "typecheckDeclarations",
    "typecheckBodies",
    "scopeAcceptance",
    "intervalAnalysis",
];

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
                // 実行の前に終わった起動は `execute` の段を持たず、標本も無い。段は走った検査の段だけで、
                // 読み込みと名前解決から始まる。
                let stages = stage_names(&profile);
                assert!(
                    stages.len() >= 2 && CHECK_STAGES.starts_with(&stages),
                    "{context}: {stages:?}"
                );
                assert_eq!(profile["totals"]["wall"], 0, "{context}");
                assert_eq!(profile["frames"], json!([]), "{context}");
            } else {
                let mut stages = CHECK_STAGES.to_vec();
                stages.extend(["desugar", "codegen", "execute"]);
                assert_eq!(stage_names(&profile), stages, "{context}");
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
        let mut ran = CHECK_STAGES.to_vec();
        ran.extend(["desugar", "codegen", "execute"]);
        // 検査の途中の不具合では、検査の段の時間は残らない。
        for (script, panic, stages) in [
            ("write.bnt", "run", &ran[..]),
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

// `FIB` の時間の標本の列の名前を確かめる。タスクの走っていない境の回収は `<gc>` の枠だけの列に記し
// （設計書 02-08「Profiler sampling」の「Collection outside a task」）、安全点の回収は列の葉に `<gc>` を一つ足す
// （同節の「Collection」）。ほかの枠は `main` から始まる呼出しの列で、`main`・`fib` と、切った所の `<truncated m>`
// だけである（06-01「Profiler options」）。どの構成でも回収は起こりうるので、構成で分けない。
fn check_fib_sample_stack(frames: &[&str]) -> Result<(), &'static str> {
    if frames == ["<gc>"] {
        return Ok(());
    }
    let body = frames.strip_suffix(&["<gc>"][..]).unwrap_or(frames);
    if body.first() != Some(&"main") {
        return Err("the stack neither starts at `main` nor is `<gc>` alone");
    }
    // 途中や二つ目の `<gc>` も、ここで知らない名前として断る。
    if body.iter().all(|name| {
        *name == "main"
            || *name == "fib"
            || (name.starts_with("<truncated ") && name.ends_with('>'))
    }) {
        Ok(())
    } else {
        Err("the stack has a frame other than `main`, `fib`, `<truncated m>`, and a `<gc>` leaf")
    }
}

fn assert_fib_sample_stack(frames: &[&str], context: &str) {
    if let Err(reason) = check_fib_sample_stack(frames) {
        panic!("{context}: {reason}: {frames:?}");
    }
}

#[test]
fn the_fib_sample_stack_check_accepts_only_the_collection_shapes() {
    for (frames, accepted) in [
        (&["<gc>"][..], true),
        (&["main"][..], true),
        (&["main", "fib", "fib"][..], true),
        (&["main", "fib", "<gc>"][..], true),
        (&["main", "<truncated 3>", "fib", "<gc>"][..], true),
        (&[][..], false),
        (&["<gc>", "<gc>"][..], false),
        (&["<gc>", "main"][..], false),
        (&["main", "<gc>", "fib"][..], false),
        (&["main", "fib", "<gc>", "<gc>"][..], false),
        (&["fib", "fib"][..], false),
        (&["fib", "<gc>"][..], false),
        (&["main", "List.map"][..], false),
        (&["main", "<truncated 3"][..], false),
        (&["main", "<task>"][..], false),
    ] {
        assert_eq!(
            check_fib_sample_stack(frames).is_ok(),
            accepted,
            "{frames:?}"
        );
    }
}

#[test]
fn a_sampled_run_writes_consistent_stacks_and_folded_lines() {
    // 列の名前は 02-08「Profiler sampling」の「Collection」と「Collection outside a task」に従う
    // （`check_fib_sample_stack`）。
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
        let frame_table = profile["frames"].as_array().unwrap();
        for stack in profile["samples"]["stacks"].as_array().unwrap() {
            let indices: Vec<usize> = stack["frames"]
                .as_array()
                .unwrap()
                .iter()
                .map(|index| usize::try_from(index.as_u64().unwrap()).unwrap())
                .collect();
            let names: Vec<&str> = indices
                .iter()
                .map(|&index| frame_table[index]["name"].as_str().unwrap())
                .collect();
            assert_fib_sample_stack(&names, &format!("{max_frames}: {stack}"));
            // `<gc>` の枠は種類が `gc` で、行を持たない。
            for (position, &index) in indices.iter().enumerate() {
                if names[position] == "<gc>" {
                    assert_eq!(frame_table[index]["kind"], "gc", "{max_frames}: {stack}");
                    assert!(stack["lines"][position].is_null(), "{max_frames}: {stack}");
                }
            }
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
            let names: Vec<&str> = sequence.split(';').collect();
            assert_fib_sample_stack(&names, &format!("{max_frames}: {line}"));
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
    // `calls` の形でも、数える呼出しの無い `main` は標本を持たない。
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

// 関門: `main` が `List.forEach` を末尾で呼び、`List.forEach` が補助の関数を末尾で呼ぶと、補助の関数の中の標本の
// 列は補助の関数の枠だけになり、名前と行へ写すと枠が無くなる。JSON では空の `frames` と `lines` の列として残し、
// `summary` には数えず、折り畳んだ列には書かない（先頭が空白の行を書く退行を捕まえる）。`calls` の形の間隔 1 は
// 決まった実行の全ての呼出しを数えるので、二つの形の重みを突き合わせられる（設計書 06-01「Run profile」の枠の
// 名前、「Folded stacks」）。
#[test]
fn stacks_left_with_only_helper_frames_are_kept_in_json_and_not_written_as_folded_lines() {
    let directory = TestDirectory::new();
    directory.write(
        "tail.bnt",
        "function main() -> Unit\n  return List.forEach(xs: List.range(start: 0, stop: 5), f: lambda(value: Integer) -> Unit\n    return ()\n  end lambda)\nend function\n",
    );
    let calls = ["--profiler-sampling=calls", "--profiler-calls-interval=1"];
    let output = profiled(
        directory.path(),
        &["--profiler-output=p.json", calls[0], calls[1]],
        "tail.bnt",
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    let profile = read_profile(directory.path());
    assert_profile_shape(&profile, "tail call");
    let stacks = profile["samples"]["stacks"].as_array().unwrap();
    let empty: Vec<&Value> = stacks
        .iter()
        .filter(|stack| stack["frames"].as_array().unwrap().is_empty())
        .collect();
    assert_eq!(empty.len(), 1, "{stacks:?}");
    assert_eq!(empty[0]["lines"], json!([]));
    let empty_weight = empty[0]["weight"].as_u64().unwrap();
    assert!(empty_weight > 0);
    // 枠のある列は `main` と `List.forEach` の一枠ずつで、`summary` もその二つだけ。
    let names = frame_names(&profile);
    let mut shown: Vec<(String, u64)> = stacks
        .iter()
        .filter(|stack| !stack["frames"].as_array().unwrap().is_empty())
        .map(|stack| {
            let frames: Vec<String> = stack["frames"]
                .as_array()
                .unwrap()
                .iter()
                .map(|index| names[usize::try_from(index.as_u64().unwrap()).unwrap()].clone())
                .collect();
            (frames.join(";"), stack["weight"].as_u64().unwrap())
        })
        .collect();
    shown.sort();
    assert_eq!(
        shown,
        [("List.forEach".to_owned(), 1), ("main".to_owned(), 1)],
        "{stacks:?}"
    );
    assert_eq!(profile["summary"].as_array().unwrap().len(), 2);
    assert_eq!(
        profile["samples"]["count"].as_u64().unwrap(),
        empty_weight + 2
    );

    let output = profiled(
        directory.path(),
        &[
            "--profiler-output=p.json",
            "--profiler-format=folded",
            calls[0],
            calls[1],
        ],
        "tail.bnt",
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert_eq!(
        fs::read_to_string(directory.path().join("p.json")).unwrap(),
        "List.forEach 1\nmain 1\n"
    );
}

// 関門: プロファイルのパスは通常のファイルに限らない。`run` を書かない起動から `/dev/null` へ書け、FIFO は読み手が
// 開くまで開くところで待ってから、一つのプロファイルを書く（設計書 06-01「Profiler options」）。
#[cfg(unix)]
#[test]
fn profiles_are_written_to_the_null_device_and_to_a_fifo() {
    use std::io::Read;
    use std::time::{Duration, Instant};
    let directory = TestDirectory::new();
    directory.write("main.bnt", MAIN);
    let output = command()
        .current_dir(directory.path())
        .args(["--profiler-output=/dev/null", "main.bnt"])
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");

    let fifo = directory.path().join("p.fifo");
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    let mut child = command()
        .current_dir(directory.path())
        .args(["run", "--profiler-output=p.fifo", "main.bnt"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(300));
    let ended_without_reader = child.try_wait().unwrap();
    let path = fifo.clone();
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        fs::File::open(path)
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        bytes
    });
    let started = Instant::now();
    let killed = loop {
        if child.try_wait().unwrap().is_some() {
            break false;
        }
        if started.elapsed() >= Duration::from_secs(60) {
            child.kill().unwrap();
            break true;
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    // 子が開かずに終わったときも読み手が待ち続けないよう、読み書きで開いて閉じる（FIFO を読み書きで開くのは
    // 待たない）。読み手が読み終えた後なら何も起きない。
    drop(
        fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&fifo)
            .unwrap(),
    );
    let bytes = reader.join().unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(!killed, "the run did not end within 60 s: {output:?}");
    assert!(
        ended_without_reader.is_none(),
        "the run ended before a reader opened the FIFO: {output:?}"
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(bytes.last(), Some(&b'\n'), "a run profile ends with LF");
    let profile: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(profile["kind"], "runProfile");
    assert_eq!(
        profile["end"],
        json!({"kind": "completed", "exitStatus": 0})
    );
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

// `main` が返った後の最後の出力の転送が失敗した実行（読み手の閉じた管）は、終了状態 1 の実行時の誤りである
// （06-01「Run profile」の `end`）。
#[cfg(unix)]
#[test]
fn a_final_flush_failure_after_main_returns_ends_as_a_runtime_error() {
    let directory = TestDirectory::new();
    directory.write(
        "write.bnt",
        "import Benitoite.Unofficial.IO.Console\nfunction main() -> Unit uses Console.Write\n  Console.writeLine(\"one\")\nend function\n",
    );
    for sampling in ["--profiler-sampling=time", "--profiler-sampling=calls"] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let output = Command::new(env!("CARGO_BIN_EXE_benitoite"))
            .current_dir(directory.path())
            .env_remove("BENITOITE_DEV_PANIC")
            .args(["run", "--profiler-output=p.json", sampling, "write.bnt"])
            .stdout(Stdio::from(writer))
            .stderr(Stdio::piped())
            .output()
            .unwrap();
        assert_eq!(exit_code(&output), 1, "{sampling}: {output:?}");
        let profile = read_profile(directory.path());
        assert_profile_shape(&profile, sampling);
        assert_eq!(
            profile["end"],
            json!({"kind": "runtimeError", "exitStatus": 1}),
            "{sampling}"
        );
    }
}

// 待ちは理由と待ち始めた列で数え、取り消しや停止の手順で終わった待ちも数える。どちらの IO の方式でも同じ理由の
// 待ちが残り、要求と応答の形だけが `response` の待ちを持つ（06-01「Run profile」の `waits`、02-09「Profiler
// measurements」）。時間の大きさは確かめない。
#[test]
fn waits_are_recorded_per_reason_and_stack_in_both_io_modes() {
    let directory = TestDirectory::new();
    directory.write("input.txt", "line\n");
    directory.write(
        "waits.bnt",
        "\
import Benitoite.Unofficial.IO.Clock
import Benitoite.Unofficial.IO.File
function nap() -> Unit uses Clock.Time
  Clock.sleep(2)
end function
function main() -> Unit uses Clock.Time, File.Read
  bind _ <- Task.all([lambda() return nap() end lambda, lambda() return nap() end lambda])
  bind _ <- File.readText(\"input.txt\")
  return ()
end function
",
    );
    directory.write(
        "cancelled.bnt",
        "\
import Benitoite.Unofficial.IO.Clock
function main() -> Result[Unit, String] uses Clock.Time
  bind _ <- Task.all([lambda()
    Clock.sleep(3600000)
    return 0
  end lambda, lambda()
    Clock.sleep(1)
    return 1 div 0
  end lambda])
  return Result.Ok(())
end function
",
    );
    directory.write(
        "exited.bnt",
        "\
import Benitoite.Unofficial.IO.Clock
import Benitoite.Unofficial.IO.Process
function main() -> Unit uses Clock.Time, Process.Exit
  bind _ <- Task.all([lambda() return Clock.sleep(3600000) end lambda, lambda()
    Clock.sleep(1)
    return Process.exit(4)
  end lambda])
  return ()
end function
",
    );
    for mode in ["direct", "request"] {
        let output = command()
            .current_dir(directory.path())
            .env("BENITOITE_DEV_IO_MODE", mode)
            .args([
                "run",
                "--profiler-output=p.json",
                "--profiler-time-interval=100us",
                "waits.bnt",
            ])
            .output()
            .unwrap();
        assert_eq!(exit_code(&output), 0, "{mode}: {output:?}");
        let profile = read_profile(directory.path());
        assert_profile_shape(&profile, mode);
        assert!(profile["totals"]["idle"].as_u64().unwrap() > 0, "{mode}");
        // 二つのタスクが `nap` の中で時間を待ち、`main` が二つの終わりを待つ。
        let timers = wait_stacks(&profile, "timer");
        assert_eq!(timers.len(), 1, "{mode}: {timers:?}");
        assert_eq!(timers[0].1, 2, "{mode}");
        assert_eq!(timers[0].0[0], "main", "{mode}");
        assert!(
            timers[0].0.contains(&"<task>".to_owned()),
            "{mode}: {timers:?}"
        );
        assert!(
            timers[0].0.contains(&"nap".to_owned()),
            "{mode}: {timers:?}"
        );
        let ends = wait_stacks(&profile, "taskEnd");
        assert_eq!(
            ends.iter().map(|(_, count)| count).sum::<u64>(),
            1,
            "{mode}"
        );
        assert_eq!(ends[0].0[0], "main", "{mode}");
        assert!(
            !wait_stacks(&profile, "worker").is_empty(),
            "{mode}: {}",
            profile["waits"]
        );
        let responses = wait_stacks(&profile, "response");
        assert_eq!(
            responses.is_empty(),
            mode == "direct",
            "{mode}: {responses:?}"
        );

        for (script, status, kind) in [
            ("cancelled.bnt", 1, "runtimeError"),
            ("exited.bnt", 4, "exit"),
        ] {
            let context = format!("{mode} {script}");
            let output = command()
                .current_dir(directory.path())
                .env("BENITOITE_DEV_IO_MODE", mode)
                .args(["run", "--profiler-output=p.json", script])
                .output()
                .unwrap();
            assert_eq!(exit_code(&output), status, "{context}: {output:?}");
            let profile = read_profile(directory.path());
            assert_profile_shape(&profile, &context);
            assert_eq!(profile["end"]["kind"], kind, "{context}");
            // 長く眠るタスクの待ちは、取り消しか停止の手順で終わったところまでを数える。
            let timers = wait_stacks(&profile, "timer");
            assert_eq!(
                timers.iter().map(|(_, count)| count).sum::<u64>(),
                2,
                "{context}: {timers:?}"
            );
        }
    }
}

// 外部の関数の呼出しは、値で返った呼出しもトラップで終わった呼出しも数え、標本の葉は外部の関数になる
// （06-01「Run profile」の `externals`、02-08「Profiler sampling」）。
#[test]
fn external_calls_are_counted_with_their_guest_time() {
    let directory = TestDirectory::new();
    let spin = wat::parse_str(
        r#"(component
        (core module $m
          (func (export "work") (param i64) (result i64)
            (local $i i64)
            (loop $l
              (local.set $i (i64.add (local.get $i) (i64.const 1)))
              (br_if $l (i64.lt_s (local.get $i) (local.get 0))))
            (local.get $i))
          (func (export "fail") unreachable))
        (core instance $i (instantiate $m))
        (func (export "work") (param "n" s64) (result s64) (canon lift (core func $i "work")))
        (func (export "fail") (canon lift (core func $i "fail"))))"#,
    )
    .unwrap();
    fs::write(directory.path().join("spin.wasm"), &spin).unwrap();
    directory.write(
        "externals.bnt",
        "\
@external(\"wasm\", \"spin.wasm\", \"work\")
function work(n: Integer) -> Integer
function main() -> Unit
  bind a <- work(200000)
  bind b <- work(200000)
  bind c <- work(200000)
  return ()
end function
",
    );
    directory.write(
        "trap.bnt",
        "\
@external(\"wasm\", \"spin.wasm\", \"fail\")
function fail() -> Unit
function main() -> Unit
  fail()
end function
",
    );
    for (script, status, name, calls) in
        [("externals.bnt", 0, "work", 3), ("trap.bnt", 1, "fail", 1)]
    {
        let output = profiled(
            directory.path(),
            &["--profiler-output=p.json", "--profiler-time-interval=100us"],
            script,
        );
        assert_eq!(exit_code(&output), status, "{script}: {output:?}");
        let profile = read_profile(directory.path());
        assert_profile_shape(&profile, script);
        let externals = profile["externals"].as_array().unwrap();
        assert_eq!(externals.len(), 1, "{script}: {externals:?}");
        assert_eq!(externals[0]["name"], name, "{script}");
        assert_eq!(externals[0]["calls"], calls, "{script}");
        // 外部の関数の枠は、標本の列の葉にだけ現れる。
        let frames = profile["frames"].as_array().unwrap();
        for stack in profile["samples"]["stacks"].as_array().unwrap() {
            let (indices, _) = stack_key(stack);
            for (position, index) in indices.iter().enumerate() {
                if frames[usize::try_from(*index).unwrap()]["kind"] == "external" {
                    assert_eq!(position + 1, indices.len(), "{script}: {stack}");
                    assert_eq!(frames[usize::try_from(*index).unwrap()]["name"], name);
                }
            }
        }
    }
}

const OPEN_WRITER: &str = "File.openWriter(path: \"out.txt\", mode: File.WriteMode.Replace) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error) end lambda)";

// 二つの IO の方式で、測る実行を一度ずつ走らせ、終了状態とプロファイルを返す。
fn profiled_in_modes(directory: &Path, script: &str) -> Vec<(&'static str, i32, Value)> {
    ["direct", "request"]
        .into_iter()
        .map(|mode| {
            let output = command()
                .current_dir(directory)
                .env("BENITOITE_DEV_IO_MODE", mode)
                .args([
                    "run",
                    "--profiler-output=p.json",
                    "--profiler-time-interval=100us",
                    script,
                ])
                .output()
                .unwrap();
            let profile = read_profile(directory);
            assert_profile_shape(&profile, &format!("{mode} {script}"));
            (mode, exit_code(&output), profile)
        })
        .collect()
}

fn wait_count(profile: &Value, reason: &str) -> u64 {
    wait_stacks(profile, reason)
        .iter()
        .map(|(_, count)| count)
        .sum()
}

// 関門: 組込みの関数でない待ち（二つのタスクが同じ `Lazy` を `force` する待ち、`with` の解放の完了の待ち、取り消しの
// 間の解放の待ち、`handle` の終わりの子タスクの待ち）は、待つ命令の列で記録し、組込みの関数の葉を足さない
// （設計書 02-08「Profiler sampling」の Parking、06-01「Run profile」の `waits`）。取り消しの間と `handle` の
// 終わりは、走っているタスクの一番上の区画に呼出しの枠が無い所で待つ。
#[test]
fn waits_without_a_builtin_end_at_the_waiting_instruction() {
    let directory = TestDirectory::new();
    directory.write(
        "lazy.bnt",
        "\
function count(n: Integer, total: Integer) -> Integer
  return if n = 0 then total else count(n: n - 1, total: total + 1) end if
end function
function main() -> Unit
  bind shared <- lazy count(n: 100000, total: 0) end lazy
  bind _ <- Task.all([lambda() return Lazy.force(shared) end lambda, lambda() return Lazy.force(shared) end lambda])
  return ()
end function
",
    );
    directory.write(
        "release.bnt",
        &format!(
            "\
import Benitoite.Unofficial.IO.File
function main() -> Result[Unit, String] uses File.Write, State
  with writer = try {OPEN_WRITER} or return do
    bind _ <- File.write(writer: writer, text: \"x\")
    return Result.Ok(())
  end with
end function
"
        ),
    );
    // 取り消しと停止の二つ。`hold` が `with` の本体に入ったことをセルで確かめてから、もう一つのタスクが
    // 取り消し（`Task.allOk` の前の要素の `Result.Error`）か全体の停止（実行時の誤り）を起こす。
    let hold = format!(
        "\
import Benitoite.Unofficial.IO.Clock
import Benitoite.Unofficial.IO.File
function hold(entered: Reference[Boolean]) -> Result[Unit, String] uses Clock.Time, File.Write, State
  with writer = try {OPEN_WRITER} or return do
    bind _ <- File.write(writer: writer, text: \"x\")
    Reference.set(reference: entered, value: true)
    Clock.sleep(3600000)
    return Result.Ok(())
  end with
end function
function waitFor(entered: Reference[Boolean]) -> Unit uses Clock.Time, State
  if Reference.get(entered) then return () end if
  Clock.sleep(1)
  return waitFor(entered)
end function
"
    );
    directory.write(
        "cancelled.bnt",
        &format!(
            "{hold}\
function main() -> Result[Unit, String] uses Clock.Time, File.Write, State
  bind entered <- Reference.new(false)
  bind _ <- try Task.allOk([lambda()
    waitFor(entered)
    return Result.Error(\"stop\")
  end lambda, lambda() return hold(entered) end lambda])
  return Result.Ok(())
end function
"
        ),
    );
    directory.write(
        "stopped.bnt",
        &format!(
            "{hold}\
function main() -> Unit uses Clock.Time, File.Write, State
  bind entered <- Reference.new(false)
  bind _ <- Task.all([lambda() return hold(entered) end lambda, lambda()
    waitFor(entered)
    bind _ <- 1 div 0
    return Result.Ok(())
  end lambda])
  return ()
end function
"
        ),
    );
    // `handle` の本体が子タスクを残して終わる。二つ目は、節が再開した継続の中で本体が終わる。
    for (script, body) in [("handle.bnt", "0"), ("resumed.bnt", "ask(0)")] {
        directory.write(
            script,
            &format!(
                "\
effect Probe
  function ask(n: Integer) -> Integer
end effect
function count(n: Integer, total: Integer) -> Integer
  return if n = 0 then total else count(n: n - 1, total: total + 1) end if
end function
function main() -> Unit uses State
  with group = TaskGroup.open() do
    bind _ <- handle
      bind _ <- TaskGroup.spawn(group: group, action: lambda()
        bind _ <- count(n: 100000, total: 0)
        return ()
      end lambda)
      {body}
    with case ask(n) -> resume(n) end handle
    return ()
  end with
end function
"
            ),
        );
    }
    for (mode, status, profile) in profiled_in_modes(directory.path(), "lazy.bnt") {
        assert_eq!(status, 0, "{mode}");
        let lazy = wait_stacks(&profile, "lazy");
        assert_eq!(lazy.len(), 1, "{mode}: {}", profile["waits"]);
        assert_eq!(lazy[0].1, 1, "{mode}");
        // `FORCE` は組込みの関数でないので、`force` したラムダの枠で終わる。
        assert_eq!(lazy[0].0, ["main", "<task>", "<lambda>"], "{mode}");
    }
    for (mode, status, profile) in profiled_in_modes(directory.path(), "release.bnt") {
        assert_eq!(status, 0, "{mode}");
        let release = wait_stacks(&profile, "release");
        assert_eq!(
            release,
            [(vec!["main".to_owned()], 1)],
            "{mode}: {}",
            profile["waits"]
        );
    }
    // 取り消された `hold` の `with` の解放の待ちと、全体の停止の手順で降ろす `hold` の解放の待ち。列は辿る区画から
    // 読む。
    for (script, kind) in [
        ("cancelled.bnt", "mainError"),
        ("stopped.bnt", "runtimeError"),
    ] {
        for (mode, status, profile) in profiled_in_modes(directory.path(), script) {
            let context = format!("{mode} {script}");
            assert_eq!(status, 1, "{context}");
            assert_eq!(profile["end"]["kind"], kind, "{context}");
            let release = wait_stacks(&profile, "release");
            assert_eq!(release.len(), 1, "{context}: {}", profile["waits"]);
            assert_eq!(release[0].1, 1, "{context}");
            let frames = &release[0].0;
            assert_eq!(
                frames.first().map(String::as_str),
                Some("main"),
                "{context}"
            );
            assert!(
                frames.contains(&"<task>".to_owned()),
                "{context}: {frames:?}"
            );
            assert_eq!(frames.last().map(String::as_str), Some("hold"), "{context}");
        }
    }
    for (script, frames, lines) in [
        ("handle.bnt", vec!["main"], json!([9])),
        // 再開した継続の下は節の枠で、その位置は `resume` の命令（15 行目）である。
        (
            "resumed.bnt",
            vec!["main", "<case Probe.ask>"],
            json!([9, 15]),
        ),
    ] {
        for (mode, status, profile) in profiled_in_modes(directory.path(), script) {
            assert_eq!(status, 0, "{mode} {script}");
            // `handle` の終わりで子タスクを待つ。`main` の位置は `HANDLE` の命令（9 行目）である。
            let ends: Vec<_> = profile["waits"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|wait| wait["reason"] == "taskEnd")
                .collect();
            assert_eq!(ends.len(), 1, "{mode} {script}: {}", profile["waits"]);
            assert_eq!(ends[0]["count"], 1, "{mode} {script}");
            assert_eq!(ends[0]["stack"]["lines"], lines, "{mode} {script}");
            assert_eq!(
                wait_stacks(&profile, "taskEnd")[0].0,
                frames,
                "{mode} {script}"
            );
        }
    }
}

// 関門: 組込みの関数の待ち（同じ出力先への二つのタスクの書き込みの貸し出しの待ち、読まれない標準出力の待ち）は、
// その組込みの関数を葉にした列で記録する（設計書 02-08「Profiler sampling」の Parking）。
#[test]
fn lend_and_output_waits_have_the_builtin_as_leaf() {
    let directory = TestDirectory::new();
    directory.write(
        "lend.bnt",
        &format!(
            "\
import Benitoite.Unofficial.IO.File
function put(writer: File.Writer, text: String) -> Unit uses File.Write
  bind _ <- File.write(writer: writer, text: text)
  return ()
end function
function main() -> Result[Unit, String] uses File.Write, State
  bind text <- String.repeat(s: \"x\", n: 4000000)
  with writer = try {OPEN_WRITER} or return do
    bind _ <- Task.all([lambda() return put(writer: writer, text: text) end lambda, lambda() return put(writer: writer, text: text) end lambda])
    return Result.Ok(())
  end with
end function
"
        ),
    );
    directory.write(
        "output.bnt",
        "\
import Benitoite.Unofficial.IO.Console
function main() -> Unit uses Console.Write
  bind text <- String.repeat(s: \"x\", n: 1000000)
  Console.writeLine(text)
  Console.writeLine(text)
  Console.writeLine(text)
  Console.writeLine(text)
end function
",
    );
    for (mode, status, profile) in profiled_in_modes(directory.path(), "lend.bnt") {
        assert_eq!(status, 0, "{mode}");
        let lend = wait_stacks(&profile, "lend");
        assert_eq!(lend.len(), 1, "{mode}: {}", profile["waits"]);
        let frames = &lend[0].0;
        assert_eq!(frames.first().map(String::as_str), Some("main"), "{mode}");
        assert!(frames.contains(&"<task>".to_owned()), "{mode}: {frames:?}");
        assert!(
            frames.ends_with(&["put".to_owned(), "File.write".to_owned()]),
            "{mode}: {frames:?}"
        );
    }
    for mode in ["direct", "request"] {
        // 標準出力のパイプを、書き手が待つ間は読まない。
        let mut child = command()
            .current_dir(directory.path())
            .env("BENITOITE_DEV_IO_MODE", mode)
            .args([
                "run",
                "--profiler-output=p.json",
                "--profiler-time-interval=100us",
                "output.bnt",
            ])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(300));
        let mut stdout = Vec::new();
        std::io::Read::read_to_end(child.stdout.as_mut().unwrap(), &mut stdout).unwrap();
        let status = child.wait().unwrap();
        assert_eq!(status.code(), Some(0), "{mode}");
        assert_eq!(stdout.len(), 4 * 1_000_001, "{mode}");
        let profile = read_profile(directory.path());
        assert_profile_shape(&profile, mode);
        let output = wait_stacks(&profile, "output");
        assert!(
            output
                .iter()
                .any(|(frames, _)| frames == &["main", "Console.writeLine"]),
            "{mode}: {}",
            profile["waits"]
        );
    }
}

// 関門: 準備の待ち（受け付けの待ち）を記録する。直接の呼出しの形では、準備ができて要求をやり直すときの応答の
// 一瞬の待ちを数えない（設計書 02-09「Profiler measurements」）。
#[test]
fn readiness_waits_are_recorded_without_a_momentary_response_wait() {
    use std::io::{BufRead, Read, Write};
    let directory = TestDirectory::new();
    directory.write(
        "accept.bnt",
        "\
import Benitoite.Unofficial.Network.Http
import Benitoite.Unofficial.IO.Console
function main() -> Result[Unit, String] uses Http.Listen, Console.Write, State
  with listener = try Http.listen(host: \"127.0.0.1\", port: 0) |> Result.mapError(r: _, f: lambda(error) return NetworkError.message(error) end lambda) or return do
    Console.writeLine(Integer.toString(Http.listenerPort(listener)))
    with current = try Http.accept(listener) |> Result.mapError(r: _, f: lambda(error) return NetworkError.message(error) end lambda) or return do
      bind _ <- Http.respond(exchange: current, response: Http.text(status: 200, s: \"ok\"))
      return Result.Ok(())
    end with
  end with
end function
",
    );
    for mode in ["direct", "request"] {
        let mut child = command()
            .current_dir(directory.path())
            .env("BENITOITE_DEV_IO_MODE", mode)
            .args([
                "run",
                "--profiler-output=p.json",
                "--profiler-time-interval=100us",
                "accept.bnt",
            ])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut reader = std::io::BufReader::new(child.stdout.take().unwrap());
        let mut port = String::new();
        reader.read_line(&mut port).unwrap();
        // 受け付けの準備を待たせてから接続する。
        std::thread::sleep(std::time::Duration::from_millis(100));
        let mut stream =
            std::net::TcpStream::connect(("127.0.0.1", port.trim().parse::<u16>().unwrap()))
                .unwrap();
        stream
            .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).unwrap();
        assert!(response.starts_with(b"HTTP/1.1 200"), "{mode}");
        let status = child.wait().unwrap();
        assert_eq!(status.code(), Some(0), "{mode}");
        let profile = read_profile(directory.path());
        assert_profile_shape(&profile, mode);
        let readiness = wait_stacks(&profile, "readiness");
        assert!(!readiness.is_empty(), "{mode}: {}", profile["waits"]);
        assert_eq!(readiness[0].0, ["main", "Http.accept"], "{mode}");
        assert_eq!(
            wait_count(&profile, "response") == 0,
            mode == "direct",
            "{mode}: {}",
            profile["waits"]
        );
    }
}

// 関門: 燃料切れで終わる外部の関数の呼出しも数え、資源の尽きで終わる。宣言の名前が書き出しの名前と違う外部の
// 関数は、`externals` と葉の枠に宣言の名前を使う（設計書 06-01「Run profile」の `externals`）。
#[test]
fn fuel_exhaustion_and_declared_names_of_external_functions() {
    let directory = TestDirectory::new();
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
    fs::write(directory.path().join("spin.wasm"), &spin).unwrap();
    directory.write(
        "renamed.bnt",
        "\
@external(\"wasm\", \"spin.wasm\", \"work\")
function compute(n: Integer) -> Integer
function main() -> Unit
  bind a <- compute(200000)
  bind b <- compute(200000)
  return ()
end function
",
    );
    for (script, options, status, end, calls) in [
        ("renamed.bnt", &[][..], 0, "completed", 2),
        (
            "renamed.bnt",
            &["--wasm-fuel=1000"][..],
            1,
            "resourceExhausted",
            1,
        ),
    ] {
        let mut arguments = vec!["--profiler-output=p.json", "--profiler-time-interval=100us"];
        arguments.extend_from_slice(options);
        let output = profiled(directory.path(), &arguments, script);
        assert_eq!(exit_code(&output), status, "{options:?}: {output:?}");
        let profile = read_profile(directory.path());
        assert_profile_shape(&profile, script);
        assert_eq!(profile["end"]["kind"], end, "{options:?}");
        let externals = profile["externals"].as_array().unwrap();
        assert_eq!(externals.len(), 1, "{externals:?}");
        assert_eq!(externals[0]["name"], "compute");
        assert_eq!(externals[0]["calls"], calls, "{options:?}");
        assert!(externals[0]["guestTime"].as_u64() <= externals[0]["time"].as_u64());
        for frame in profile["frames"].as_array().unwrap() {
            if frame["kind"] == "external" {
                assert_eq!(frame["name"], "compute");
            }
        }
    }
}

// 関門: `calls` の形の標本。`--profiler-calls-interval=1` では数えた呼出しの全て（`fib(22)` の 57,313 回）が
// 重み 1 の標本になり、遅れは無い。決定的な実行では、二度の実行の `sampling`・`samples`・`summary`・
// `allocations`・`operations` が配列の順まで同じで、間隔を長くすると件数が減る。`sampling` は正規化した間隔と
// 種を持つ（設計書 06-01「Run profile」、02-08「Profiler sampling」、07-03「Profiler testing」）。
#[test]
fn call_count_samples_repeat_across_runs_and_follow_the_interval() {
    let directory = TestDirectory::new();
    directory.write("fib.bnt", FIB);
    let run = |interval: &str| {
        let option = format!("--profiler-calls-interval={interval}");
        let output = profiled(
            directory.path(),
            &[
                "--profiler-output=p.json",
                "--profiler-sampling=calls",
                &option,
            ],
            "fib.bnt",
        );
        assert_eq!(exit_code(&output), 0, "{output:?}");
        let profile = read_profile(directory.path());
        assert_profile_shape(&profile, interval);
        profile
    };
    let every = run("1");
    assert_eq!(every["samples"]["count"], 57_313);
    assert_eq!(every["samples"]["taken"], 57_313);
    assert_eq!(every["samples"]["late"], 0);
    assert_eq!(
        every["sampling"]["interval"],
        json!({"value": 1, "unit": "calls"})
    );
    let parts = |profile: &Value| {
        [
            "sampling",
            "samples",
            "summary",
            "allocations",
            "operations",
        ]
        .map(|key| profile[key].clone())
    };
    let mut counts = Vec::new();
    for interval in ["7", "1000"] {
        let first = run(interval);
        let second = run(interval);
        assert_eq!(parts(&first), parts(&second), "{interval}");
        assert_eq!(first["sampling"]["mode"], "calls");
        assert_eq!(first["sampling"]["seed"], json!(2_654_435_769_u64));
        assert_eq!(
            first["sampling"]["interval"],
            json!({"value": interval.parse::<u64>().unwrap(), "unit": "calls"})
        );
        assert_eq!(first["samples"]["late"], 0, "{interval}");
        counts.push(first["samples"]["count"].as_u64().unwrap());
    }
    assert!(
        57_313 > counts[0] && counts[0] > counts[1] && counts[1] > 0,
        "{counts:?}"
    );
}

// 関門: 割当ての標本（`allocations`）。間隔 1 バイトでは、`List.append` を葉にした確保した命令の列が並び、重みの
// 和は確保の合計 `totalBytes` を超えず半分を下らない。列は重みの降順で、枠は `frames` を指す。種は VM の種で、
// 時間・呼出しの回数の形と二度の実行で、名前に写した列と `totalBytes`・`samples` が同じ。`totalBytes` は標本の
// 間隔に依らないヒープの確保の合計である（設計書 06-01「Run profile」、02-09「Profiler measurements」）。
#[test]
fn allocation_samples_follow_the_allocating_instructions_and_repeat_across_modes() {
    let directory = TestDirectory::new();
    directory.write(
        "alloc.bnt",
        "function build(n: Integer, xs: List[Integer]) -> List[Integer]\n  return if n = 0 then\n    xs\n  else\n    build(n: n - 1, xs: List.append(xs: xs, x: n))\n  end if\nend function\n\nfunction main() -> Unit\n  bind xs <- build(n: 300, xs: [])\n  return ()\nend function\n",
    );
    let run = |options: &[&str]| {
        let mut all = vec!["--profiler-output=p.json"];
        all.extend_from_slice(options);
        let output = profiled(directory.path(), &all, "alloc.bnt");
        assert_eq!(exit_code(&output), 0, "{output:?}");
        read_profile(directory.path())
    };
    // 名前と行に写した列（枠の添字は時間の標本の枠で変わりうる）。
    let resolved = |profile: &Value| {
        let frames = profile["frames"].as_array().unwrap();
        profile["allocations"]["stacks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|stack| {
                let names: Vec<String> = stack["frames"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|index| {
                        frames[index.as_u64().unwrap() as usize]["name"]
                            .as_str()
                            .unwrap()
                            .to_owned()
                    })
                    .collect();
                (
                    names,
                    stack["lines"].clone(),
                    stack["weight"].as_u64().unwrap(),
                )
            })
            .collect::<Vec<_>>()
    };
    let calls = run(&["--profiler-sampling=calls", "--profiler-alloc-interval=1"]);
    let allocations = &calls["allocations"];
    assert_eq!(
        allocations["interval"],
        json!({"value": 1, "unit": "bytes"})
    );
    assert_eq!(allocations["seed"], json!(0x85EB_CA6B_u64));
    let total = allocations["totalBytes"].as_u64().unwrap();
    let stacks = resolved(&calls);
    let weight: u64 = stacks.iter().map(|(_, _, weight)| weight).sum();
    assert!(weight <= total && weight * 2 > total, "{weight} {total}");
    assert!(allocations["samples"].as_u64().unwrap() >= stacks.len() as u64);
    assert!(
        stacks.windows(2).all(|pair| pair[0].2 >= pair[1].2),
        "{stacks:?}"
    );
    assert!(
        stacks.iter().any(
            |(names, _, _)| names.first().map(String::as_str) == Some("main")
                && names.contains(&"build".to_owned())
                && names.last().map(String::as_str) == Some("List.append")
        ),
        "{stacks:?}"
    );
    let again = run(&["--profiler-sampling=calls", "--profiler-alloc-interval=1"]);
    assert_eq!(again["allocations"], calls["allocations"]);
    let time = run(&["--profiler-alloc-interval=1"]);
    assert_eq!(resolved(&time), stacks);
    assert_eq!(time["allocations"]["totalBytes"], json!(total));
    assert_eq!(time["allocations"]["samples"], allocations["samples"]);
    let plain = run(&["--profiler-sampling=calls"]);
    assert_eq!(plain["allocations"]["totalBytes"], json!(total));
    assert_eq!(
        plain["allocations"]["interval"],
        json!({"value": 524_288, "unit": "bytes"})
    );
}
