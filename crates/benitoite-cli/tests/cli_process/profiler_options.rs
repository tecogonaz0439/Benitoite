//! 関門: プロファイラの七つのオプションの値の形・範囲・組み合わせ、受け付けるサブコマンド、
//! 報告の形の中への取り込み、使い方の確かめが全て通った後にだけファイルを開くことを、
//! 実際の CLI で確かめる（設計書 06-01「Profiler options」、07-03「Profiler testing」）。
//! 使い方の誤りで既存のプロファイルのファイルが変わらないことも、全ての誤りの形で確かめる。

use std::fs;
use std::path::Path;
use std::process::Output;

use serde_json::{Value, json};

use super::{TestDirectory, command, exit_code};

const MAIN: &str = "function main() -> Unit\nend function\n";
const TESTS: &str =
    "function main() -> Unit\nend function\n@test\nfunction passes() -> Unit\nend function\n";
/// 誤りの前から置いておくファイルの中身。使い方の誤りの後も同じでなければならない
const KEPT: &str = "previous profile\n";

const TIME_RANGE: &str = "expected an integer with us, ms or s in 100us-1s";
const CALLS_RANGE: &str = "expected an integer in 1-4294967295";
const ALLOC_RANGE: &str = "expected a byte count or an integer with KiB, MiB or GiB in 1-1GiB";
const FRAMES_RANGE: &str = "expected an integer in 8-4096";
const TIME_UNIT: &str = "--profiler-time-interval needs a unit: us, ms or s (for example 250us)";

fn usage_text(detail: &str) -> String {
    format!("error: {detail}\nrun `benitoite --help` for usage\n")
}

fn bad(name: &str, value: &str, range: &str) -> String {
    format!("invalid value `{value}` for `{name}`; {range}")
}

fn requires_output(name: &str) -> String {
    format!("option `{name}` requires `--profiler-output`")
}

fn run_in(directory: &Path, args: &[&str]) -> Output {
    command()
        .current_dir(directory)
        .args(args)
        .output()
        .unwrap()
}

fn assert_usage(output: &Output, detail: &str, context: &str) {
    assert_eq!(exit_code(output), 2, "{context}: {output:?}");
    assert!(output.stdout.is_empty(), "{context}: {output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        usage_text(detail),
        "{context}"
    );
}

fn keep(path: &Path) {
    fs::write(path, KEPT).unwrap();
}

fn assert_kept(path: &Path, context: &str) {
    assert_eq!(
        fs::read_to_string(path).unwrap(),
        KEPT,
        "{context}: an existing profile file must stay unchanged"
    );
}

// 受け付ける形では、検査も実行も今のとおりに終わり、ファイルを作るか空にする。
// `run` と `test` は実行のプロファイル（JSON か折り畳んだ列）を書く。`check` はまだ中身を書かないので、空のファイルが
// 残る。
#[test]
fn accepted_profiler_options_create_or_truncate_the_profile_file() {
    let directory = TestDirectory::new();
    directory.write("main.bnt", MAIN);
    directory.write("tests.bnt", TESTS);
    let profile = directory.path().join("p.json");
    let cases: &[&[&str]] = &[
        &["run", "--profiler-output=p.json", "main.bnt"],
        &["--profiler-output=p.json", "main.bnt"],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-sampling=time",
            "--profiler-format=json",
            "--profiler-time-interval=1ms",
            "--profiler-alloc-interval=512KiB",
            "--profiler-max-frames=256",
            "main.bnt",
        ],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-sampling=calls",
            "--profiler-calls-interval=1",
            "main.bnt",
        ],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-sampling=calls",
            "--profiler-calls-interval=4294967295",
            "main.bnt",
        ],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-time-interval=100us",
            "main.bnt",
        ],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-time-interval=250ms",
            "main.bnt",
        ],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-time-interval=1s",
            "main.bnt",
        ],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-time-interval=1000000us",
            "main.bnt",
        ],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-alloc-interval=1",
            "main.bnt",
        ],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-alloc-interval=64KiB",
            "main.bnt",
        ],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-alloc-interval=1GiB",
            "main.bnt",
        ],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-alloc-interval=1024MiB",
            "main.bnt",
        ],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-alloc-interval=1073741824",
            "main.bnt",
        ],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-max-frames=8",
            "main.bnt",
        ],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-max-frames=4096",
            "main.bnt",
        ],
        &[
            "run",
            "--profiler-output=p.json",
            "--profiler-format=folded",
            "main.bnt",
        ],
        &["check", "--profiler-output=p.json", "main.bnt"],
        &[
            "check",
            "--profiler-output=p.json",
            "--profiler-format=json",
            "main.bnt",
        ],
        &["test", "--profiler-output=p.json", "tests.bnt"],
        &["test", "--doc", "--profiler-output=p.json", "tests.bnt"],
        &[
            "test",
            "--profiler-output=p.json",
            "--profiler-sampling=calls",
            "--profiler-calls-interval=3",
            "--profiler-alloc-interval=1GiB",
            "--profiler-max-frames=1024",
            "--profiler-format=folded",
            "tests.bnt",
        ],
        &[
            "test",
            "--profiler-output=p.json",
            "--profiler-time-interval=250us",
            "--profiler-alloc-interval=64KiB",
            "--profiler-max-frames=8",
            "tests.bnt",
        ],
    ];
    for args in cases {
        keep(&profile);
        let output = run_in(directory.path(), args);
        assert_eq!(exit_code(&output), 0, "{args:?}: {output:?}");
        assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
        if args.first() == Some(&"test") {
            assert!(
                String::from_utf8_lossy(&output.stdout)
                    .ends_with("test result: ok. 1 passed; 0 failed\n"),
                "{args:?}: {output:?}"
            );
        } else {
            assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
        }
        let written = fs::read(&profile).unwrap();
        if args.first() == Some(&"check") {
            let written: Value = serde_json::from_slice(&written).unwrap();
            assert_eq!(written["kind"], "checkProfile", "{args:?}");
        } else if args.contains(&"--profiler-format=folded") {
            // 何もしない `main` の標本は無いか、`main` の一行だけになる。`test` の列は試験の枠から始まる。
            let text = String::from_utf8(written).unwrap();
            let root = if args.first() == Some(&"test") {
                "<test "
            } else {
                "main "
            };
            assert!(
                text.lines().all(|line| line.starts_with(root)),
                "{args:?}: {text}"
            );
            if args.first() != Some(&"test") {
                assert!(text.lines().count() <= 1, "{args:?}: {text}");
            }
        } else {
            let profile: Value = serde_json::from_slice(&written).unwrap();
            assert_eq!(profile["kind"], "runProfile", "{args:?}");
            let command = if args.first() == Some(&"test") {
                "test"
            } else {
                "run"
            };
            assert_eq!(profile["command"], command, "{args:?}");
            assert_eq!(
                profile["end"],
                json!({"kind": "completed", "exitStatus": 0})
            );
        }
    }
    // 無いファイルは作る。検査の報告と一緒でも、報告は今のとおり標準出力に書く。
    fs::remove_file(&profile).unwrap();
    let output = run_in(
        directory.path(),
        &[
            "check",
            "--report=json",
            "--profiler-output=p.json",
            "main.bnt",
        ],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["kind"], "checkReport");
    assert_eq!(report["status"], "ok", "{report}");
    let written: Value = serde_json::from_slice(&fs::read(&profile).unwrap()).unwrap();
    assert_eq!(written["kind"], "checkProfile");
    // 測らない実行は、プロファイルのファイルに触れない。
    fs::remove_file(&profile).unwrap();
    let output = run_in(directory.path(), &["run", "main.bnt"]);
    assert_eq!(exit_code(&output), 0, "{output:?}");
    assert!(!profile.exists());
}

// 値の形と範囲の誤り。全て使い方の誤り（終了状態 2）で、既存のファイルを空にしない。
#[test]
fn malformed_profiler_values_are_usage_errors() {
    let directory = TestDirectory::new();
    directory.write("main.bnt", MAIN);
    let profile = directory.path().join("p.json");
    let time = "--profiler-time-interval";
    let calls = "--profiler-calls-interval";
    let alloc = "--profiler-alloc-interval";
    let frames = "--profiler-max-frames";
    let mut cases: Vec<(Vec<&str>, String)> = Vec::new();
    cases.push((vec!["--profiler-time-interval=250"], TIME_UNIT.to_owned()));
    cases.push((vec!["--profiler-time-interval=1"], TIME_UNIT.to_owned()));
    for value in [
        "99us",
        "1001ms",
        "2s",
        "0ms",
        "0us",
        "-1ms",
        "+1ms",
        "1.5ms",
        " 1ms",
        "1ms ",
        "1MS",
        "1 ms",
        "1min",
        "1m",
        "1ns",
        "us",
        "18446744073709551616us",
        "1msx",
    ] {
        cases.push((
            vec![leak(format!("{time}={value}"))],
            bad(time, value, TIME_RANGE),
        ));
    }
    cases.push((
        vec!["--profiler-time-interval="],
        format!("missing value for `{time}`; {TIME_RANGE}"),
    ));
    for value in [
        "0",
        "4294967296",
        "-1",
        "+1",
        "1.0",
        "1e3",
        " 1",
        "10k",
        "00",
    ] {
        cases.push((
            vec![
                "--profiler-sampling=calls",
                leak(format!("{calls}={value}")),
            ],
            bad(calls, value, CALLS_RANGE),
        ));
    }
    for value in [
        "0",
        "0KiB",
        "1025MiB",
        "2GiB",
        "1073741825",
        "1k",
        "1K",
        "1KB",
        "1kib",
        "1KIB",
        "1.5KiB",
        "-1",
        "+1",
        "KiB",
        "1 KiB",
        "1TiB",
        "1B",
    ] {
        cases.push((
            vec![leak(format!("{alloc}={value}"))],
            bad(alloc, value, ALLOC_RANGE),
        ));
    }
    for value in ["7", "4097", "0", "-8", "8.0", "256 "] {
        cases.push((
            vec![leak(format!("{frames}={value}"))],
            bad(frames, value, FRAMES_RANGE),
        ));
    }
    cases.push((
        vec!["--profiler-max-frames="],
        format!("missing value for `{frames}`; {FRAMES_RANGE}"),
    ));
    for (option, name, value) in [
        ("--profiler-sampling=fast", "--profiler-sampling", "fast"),
        ("--profiler-sampling=Time", "--profiler-sampling", "Time"),
        ("--profiler-format=xml", "--profiler-format", "xml"),
        ("--profiler-format=JSON", "--profiler-format", "JSON"),
    ] {
        cases.push((
            vec![option],
            format!("invalid value `{value}` for `{name}`"),
        ));
    }
    cases.push((
        vec!["--profiler-sampling"],
        "missing value for `--profiler-sampling`".to_owned(),
    ));
    cases.push((
        vec!["--profiler-output=p.json"],
        "option `--profiler-output` may only be specified once".to_owned(),
    ));
    cases.push((
        vec!["--profiler-max-frames=8", "--profiler-max-frames=9"],
        "option `--profiler-max-frames` may only be specified once".to_owned(),
    ));
    for (extra, detail) in cases {
        keep(&profile);
        let mut args = vec!["run", "--profiler-output=p.json"];
        args.extend(extra.iter().copied());
        args.push("main.bnt");
        let output = run_in(directory.path(), &args);
        assert_usage(&output, &detail, &format!("{args:?}"));
        assert_kept(&profile, &format!("{args:?}"));
    }
    // `test` でも同じ値の誤りを断る（ほかのオプションが受け付けられる値でも）。
    directory.write("tests.bnt", TESTS);
    keep(&profile);
    let args = [
        "test",
        "--profiler-output=p.json",
        "--profiler-sampling=calls",
        "--profiler-calls-interval=3",
        "--profiler-alloc-interval=2GiB",
        "tests.bnt",
    ];
    let output = run_in(directory.path(), &args);
    assert_usage(&output, &bad(alloc, "2GiB", ALLOC_RANGE), "test 2GiB");
    assert_kept(&profile, "test 2GiB");
    // `=` の無い形は次の引数を値として読み、受け付けない。
    keep(&profile);
    let output = run_in(
        directory.path(),
        &["run", "--profiler-output", "p.json", "main.bnt"],
    );
    assert_usage(
        &output,
        "missing value for `--profiler-output`",
        "separated",
    );
    assert_kept(&profile, "separated");
    keep(&profile);
    let output = run_in(directory.path(), &["run", "--profiler-output=", "main.bnt"]);
    assert_usage(&output, "missing value for `--profiler-output`", "empty");
    assert_kept(&profile, "empty");
}

// `--profiler-output` が無いときは、既定の値の明示も含めて全てのオプションを断る。
// 標本の形に合わない間隔も断る（`--profiler-sampling` を省いた既定の `time` も含む）。
#[test]
fn profiler_option_combinations_are_checked_after_all_options() {
    let directory = TestDirectory::new();
    directory.write("main.bnt", MAIN);
    directory.write("tests.bnt", TESTS);
    let profile = directory.path().join("p.json");
    keep(&profile);
    for (option, name) in [
        ("--profiler-sampling=time", "--profiler-sampling"),
        ("--profiler-sampling=calls", "--profiler-sampling"),
        ("--profiler-format=json", "--profiler-format"),
        ("--profiler-format=folded", "--profiler-format"),
        ("--profiler-time-interval=1ms", "--profiler-time-interval"),
        (
            "--profiler-calls-interval=10000",
            "--profiler-calls-interval",
        ),
        (
            "--profiler-alloc-interval=512KiB",
            "--profiler-alloc-interval",
        ),
        ("--profiler-max-frames=256", "--profiler-max-frames"),
    ] {
        for (command_word, target) in [("run", "main.bnt"), ("test", "tests.bnt")] {
            let output = run_in(directory.path(), &[command_word, option, target]);
            assert_usage(&output, &requires_output(name), option);
        }
    }
    // 名指すのは表の順で最初のオプション（書いた順ではない）。
    let output = run_in(
        directory.path(),
        &[
            "run",
            "--profiler-max-frames=64",
            "--profiler-sampling=calls",
            "main.bnt",
        ],
    );
    assert_usage(&output, &requires_output("--profiler-sampling"), "order");
    for (extra, detail) in [
        (
            vec!["--profiler-calls-interval=5"],
            "option `--profiler-calls-interval` requires `--profiler-sampling=calls`",
        ),
        (
            vec!["--profiler-sampling=time", "--profiler-calls-interval=5"],
            "option `--profiler-calls-interval` requires `--profiler-sampling=calls`",
        ),
        (
            vec!["--profiler-time-interval=1ms", "--profiler-sampling=calls"],
            "option `--profiler-time-interval` requires `--profiler-sampling=time`",
        ),
    ] {
        for (command_word, target) in [("run", "main.bnt"), ("test", "tests.bnt")] {
            let mut args = vec![command_word, "--profiler-output=p.json"];
            args.extend(extra.iter().copied());
            args.push(target);
            let output = run_in(directory.path(), &args);
            assert_usage(&output, detail, &format!("{args:?}"));
        }
    }
    assert_kept(&profile, "combinations");
}

// `check` は `--profiler-output` と `--profiler-format=json` だけを受け付ける。
// `--report=json` を認めたときは、誤りを `checkReport` の `usageError` に収める。
#[test]
fn check_accepts_only_the_output_and_json_format() {
    let directory = TestDirectory::new();
    directory.write("main.bnt", MAIN);
    let profile = directory.path().join("c.json");
    let mut cases = Vec::new();
    for (option, name) in [
        ("--profiler-sampling=time", "--profiler-sampling"),
        ("--profiler-time-interval=1ms", "--profiler-time-interval"),
        ("--profiler-calls-interval=1", "--profiler-calls-interval"),
        (
            "--profiler-alloc-interval=64KiB",
            "--profiler-alloc-interval",
        ),
        ("--profiler-max-frames=256", "--profiler-max-frames"),
    ] {
        cases.push((
            vec!["--profiler-output=c.json", option],
            format!("option `{name}` is not accepted by `check`"),
        ));
    }
    cases.push((
        vec!["--profiler-output=c.json", "--profiler-format=folded"],
        "`--profiler-format=folded` is not accepted by `check`".to_owned(),
    ));
    cases.push((
        vec!["--profiler-format=json"],
        requires_output("--profiler-format"),
    ));
    for (extra, detail) in &cases {
        keep(&profile);
        let mut args = vec!["check"];
        args.extend(extra.iter().copied());
        args.push("main.bnt");
        let output = run_in(directory.path(), &args);
        assert_usage(&output, detail, &format!("{args:?}"));
        assert_kept(&profile, &format!("{args:?}"));

        // 報告の形の選択は、オプションの位置に依らない。
        for report_first in [true, false] {
            let mut args = vec!["check"];
            if report_first {
                args.push("--report=json");
            }
            args.extend(extra.iter().copied());
            if !report_first {
                args.push("--report=json");
            }
            args.push("main.bnt");
            let output = run_in(directory.path(), &args);
            assert_eq!(exit_code(&output), 2, "{args:?}: {output:?}");
            assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
            let report: Value = serde_json::from_slice(&output.stdout).unwrap();
            assert_eq!(report["kind"], "checkReport", "{args:?}");
            assert_eq!(report["status"], "usageError", "{args:?}");
            assert_eq!(
                report["diagnostics"][0]["message"],
                json!(detail),
                "{args:?}"
            );
            assert_kept(&profile, &format!("{args:?}"));
        }
    }
}

// `test --check`・`fmt`・`package`・`skill` は、全ての `--profiler-` のオプションを、既定の値でも断る。
#[test]
fn subcommands_without_profiles_reject_every_profiler_option() {
    let directory = TestDirectory::new();
    directory.write("main.bnt", MAIN);
    directory.write("tests.bnt", TESTS);
    let profile = directory.path().join("p.json");
    keep(&profile);
    let options = [
        ("--profiler-output=p.json", "--profiler-output"),
        ("--profiler-sampling=time", "--profiler-sampling"),
        ("--profiler-format=json", "--profiler-format"),
        ("--profiler-time-interval=1ms", "--profiler-time-interval"),
        (
            "--profiler-calls-interval=10000",
            "--profiler-calls-interval",
        ),
        (
            "--profiler-alloc-interval=512KiB",
            "--profiler-alloc-interval",
        ),
        ("--profiler-max-frames=256", "--profiler-max-frames"),
    ];
    for (option, name) in options {
        let output = run_in(directory.path(), &["test", "--check", option, "tests.bnt"]);
        assert_usage(
            &output,
            &format!("option `{name}` is not accepted with `test --check`"),
            option,
        );
        let output = run_in(
            directory.path(),
            &["test", "--check", "--report=json", option, "tests.bnt"],
        );
        assert_eq!(exit_code(&output), 2, "{option}: {output:?}");
        assert!(output.stderr.is_empty(), "{option}: {output:?}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["kind"], "testCheckReport", "{option}");
        assert_eq!(report["status"], "usageError", "{option}");
        assert_eq!(report["targets"], json!([]), "{option}");
        assert_eq!(
            report["diagnostics"][0]["message"],
            format!("option `{name}` is not accepted with `test --check`"),
            "{option}"
        );
        for (args, command_word) in [
            (vec!["fmt", option, "main.bnt"], "fmt"),
            (vec!["fmt", "--check", option, "main.bnt"], "fmt"),
            (vec!["package", "update", option], "package"),
            (vec!["skill", "list", option], "skill"),
            (vec![option, "skill", "list"], "skill"),
        ] {
            let output = run_in(directory.path(), &args);
            assert_usage(
                &output,
                &format!("option `{name}` is not accepted by `{command_word}`"),
                &format!("{args:?}"),
            );
        }
    }
    assert_kept(&profile, "rejecting subcommands");
    assert_eq!(
        fs::read_to_string(directory.path().join("main.bnt")).unwrap(),
        MAIN
    );
}

// ほかの使い方の誤り（入口の特定、根の確かめ、登録の解決を含む）でも、既存のファイルを空にしない。
// ファイルを開けないときは使い方の誤りで、検査も実行もしない。
#[test]
fn the_profile_file_is_opened_only_after_every_usage_check() {
    let directory = TestDirectory::new();
    directory.write("main.bnt", MAIN);
    directory.write("tests.bnt", TESTS);
    // 検査で誤りになるソース。開けない場合に検査まで進まないことを、診断が無いことで確かめる。
    directory.write(
        "broken.bnt",
        "function main() -> Unit\n  missing()\nend function\n",
    );
    fs::create_dir(directory.path().join("empty")).unwrap();
    let profile = directory.path().join("p.json");
    let missing = directory.path().join("missing");
    let missing_text = missing.display().to_string();
    // 秘密の範囲の登録を解けないパス（既存の通常のファイルの下の、無い要素）。
    let inside_file = directory
        .path()
        .join("main.bnt")
        .join("inner")
        .display()
        .to_string();
    let cases: Vec<Vec<&str>> = vec![
        vec!["run", "--profiler-output=p.json", "--bogus", "main.bnt"],
        vec!["run", "--profiler-output=p.json", "empty"],
        vec![
            "run",
            "--profiler-output=p.json",
            "--root=missing",
            "main.bnt",
        ],
        vec![
            "run",
            "--profiler-output=p.json",
            leak(format!("--work={missing_text}")),
            "main.bnt",
        ],
        vec!["run", "--profiler-output=p.json"],
        vec!["check", "--profiler-output=p.json", "main.bnt", "extra"],
        vec![
            "check",
            "--profiler-output=p.json",
            "--root=missing",
            "main.bnt",
        ],
        vec!["check", "--profiler-output=p.json", "empty"],
        vec![
            "test",
            "--profiler-output=p.json",
            "--root=missing",
            "tests.bnt",
        ],
        vec!["test", "--profiler-output=p.json", "--root=.", "empty"],
        vec![
            "test",
            "--profiler-output=p.json",
            leak(format!("--tmp={missing_text}")),
            "tests.bnt",
        ],
        vec!["test", "--profiler-output=p.json"],
        vec![
            "run",
            "--profiler-output=p.json",
            leak(format!("--secrets={inside_file}")),
            "main.bnt",
        ],
        vec![
            "test",
            "--profiler-output=p.json",
            leak(format!("--secrets={inside_file}")),
            "tests.bnt",
        ],
    ];
    for args in &cases {
        keep(&profile);
        let output = run_in(directory.path(), args);
        assert_eq!(exit_code(&output), 2, "{args:?}: {output:?}");
        let expected = if args.iter().any(|arg| arg.starts_with("--secrets=")) {
            "error: cannot resolve path for `--secrets`"
        } else {
            "error: "
        };
        assert!(
            String::from_utf8_lossy(&output.stderr).starts_with(expected),
            "{args:?}: {output:?}"
        );
        assert_kept(&profile, &format!("{args:?}"));
    }
    keep(&profile);
    let output = run_in(
        directory.path(),
        &[
            "check",
            "--report=json",
            "--profiler-output=p.json",
            "--root=missing",
            "main.bnt",
        ],
    );
    assert_eq!(exit_code(&output), 2, "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["status"], "usageError");
    assert_kept(&profile, "check report root");

    // 開けないパス: ディレクトリと、無いディレクトリの下。
    for (path, reason_path) in [("empty", "empty"), ("missing/p.json", "missing/p.json")] {
        let option = format!("--profiler-output={path}");
        let prefix = format!("error: cannot open the profile file `{reason_path}`: ");
        for args in [
            vec!["run", option.as_str(), "broken.bnt"],
            vec!["check", option.as_str(), "broken.bnt"],
            vec!["test", option.as_str(), "broken.bnt"],
            vec!["test", "--doc", option.as_str(), "broken.bnt"],
        ] {
            let output = run_in(directory.path(), &args);
            assert_eq!(exit_code(&output), 2, "{args:?}: {output:?}");
            assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(stderr.starts_with(&prefix), "{args:?}: {stderr}");
            assert!(
                stderr.ends_with("\nrun `benitoite --help` for usage\n"),
                "{args:?}: {stderr}"
            );
            assert_eq!(stderr.lines().count(), 2, "{args:?}: {stderr}");
        }
        let output = run_in(
            directory.path(),
            &["check", "--report=json", option.as_str(), "broken.bnt"],
        );
        assert_eq!(exit_code(&output), 2, "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["kind"], "checkReport");
        assert_eq!(report["status"], "usageError");
        assert_eq!(report["targets"], json!([]));
        let message = report["diagnostics"][0]["message"].as_str().unwrap();
        assert!(
            message.starts_with(&format!("cannot open the profile file `{reason_path}`: ")),
            "{message}"
        );
    }
    assert!(!directory.path().join("missing").exists());
}

// 探索が読めないディレクトリで終わっても、測るときは登録の確かめを済ませてから開く。
// 測らないときの報告と終了状態は今のとおり。
#[cfg(unix)]
#[test]
fn test_discovery_failures_open_the_profile_only_after_registration_checks() {
    use std::os::unix::fs::PermissionsExt;
    let directory = TestDirectory::new();
    let locked = directory.path().join("locked");
    fs::create_dir(&locked).unwrap();
    fs::write(locked.join("a.bnt"), TESTS).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    // 権限を無視できる利用者（root）では読めてしまうので確かめない。
    if fs::read_dir(&locked).is_ok() {
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        return;
    }
    let profile = directory.path().join("p.json");
    let missing = directory.path().join("missing").display().to_string();
    let plain = run_in(directory.path(), &["test", "locked"]);
    keep(&profile);
    let profiled = run_in(
        directory.path(),
        &["test", "--profiler-output=p.json", "locked"],
    );
    assert_eq!(exit_code(&plain), 2, "{plain:?}");
    assert_eq!(exit_code(&profiled), 2, "{profiled:?}");
    assert_eq!(plain.stderr, profiled.stderr);
    // 探索の失敗でも、試験もソースも無い `checkError` のプロファイルを書く（06-01「Run profile」の `end`）。
    let written: Value = serde_json::from_slice(&fs::read(&profile).unwrap()).unwrap();
    assert_eq!(written["command"], "test");
    assert_eq!(
        written["end"],
        json!({"kind": "checkError", "exitStatus": 2})
    );
    assert_eq!(written["tests"], json!([]));
    assert_eq!(written["sources"], json!([]));
    keep(&profile);
    let work = format!("--work={missing}");
    let output = run_in(
        directory.path(),
        &["test", "--profiler-output=p.json", work.as_str(), "locked"],
    );
    assert_eq!(exit_code(&output), 2, "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .starts_with("error: cannot resolve path for `--work`"),
        "{output:?}"
    );
    assert_kept(&profile, "registration before discovery failure");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
}

// 引数の走査の決まり: 値を分けて書いたオプションは次の引数を値として取る（`--report=json` でも
// 報告の形を選ばない）。サブコマンドの名前の前のオプションも、そのサブコマンドのオプションとして扱う。
// `run` のスクリプトのパスの後の引数はスクリプトの引数で、プロファイラのオプションとして読まない
// （設計書 06-01「Options」「Profiler options」）。
#[test]
fn profiler_options_follow_the_argument_scanning_rules() {
    let directory = TestDirectory::new();
    directory.write("main.bnt", MAIN);
    directory.write("tests.bnt", TESTS);
    let profile = directory.path().join("p.json");
    let missing = usage_text("missing value for `--profiler-output`");

    // 分けた値として取られた `--report=json` は報告の形を選ばず、文字の形の使い方の誤りになる。
    let separated: [&[&str]; 2] = [
        &["check", "--profiler-output", "--report=json", "main.bnt"],
        &[
            "test",
            "--check",
            "--profiler-output",
            "--report=json",
            "tests.bnt",
        ],
    ];
    for args in separated {
        let output = run_in(directory.path(), args);
        assert_eq!(exit_code(&output), 2, "{args:?}: {output:?}");
        assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
        assert_eq!(String::from_utf8_lossy(&output.stderr), missing, "{args:?}");
        assert!(!directory.path().join("--report=json").exists(), "{args:?}");
    }

    // サブコマンドの名前の前に置いたオプション。
    let before: [(&[&str], bool); 4] = [
        (&["--profiler-output=p.json", "check", "main.bnt"], true),
        (&["--profiler-output=p.json", "test", "tests.bnt"], true),
        (&["--profiler-output=p.json", "fmt", "main.bnt"], false),
        (&["--profiler-output=p.json", "package", "update"], false),
    ];
    for (args, accepted) in before {
        keep(&profile);
        let output = run_in(directory.path(), args);
        if accepted {
            assert_eq!(exit_code(&output), 0, "{args:?}: {output:?}");
            assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
            // `check` は検査のプロファイルを書き、`test` は実行のプロファイルを書く。
            let written: Value = serde_json::from_slice(&fs::read(&profile).unwrap()).unwrap();
            if args.get(1) == Some(&"test") {
                assert_eq!(written["command"], "test", "{args:?}");
            } else {
                assert_eq!(written["kind"], "checkProfile", "{args:?}");
            }
        } else {
            let command_word = args.get(1).copied().unwrap();
            assert_usage(
                &output,
                &format!("option `--profiler-output` is not accepted by `{command_word}`"),
                &format!("{args:?}"),
            );
            assert_kept(&profile, &format!("{args:?}"));
        }
    }

    // `run` のスクリプトのパスの後はスクリプトの引数で、誤りにもならずファイルも作らない。
    let other = directory.path().join("other.json");
    let script_args: [&[&str]; 3] = [
        &["run", "main.bnt", "--profiler-sampling=bad"],
        &["main.bnt", "--profiler-output=other.json"],
        &[
            "run",
            "--profiler-output=p.json",
            "main.bnt",
            "--profiler-output=other.json",
            "--profiler-max-frames=1",
        ],
    ];
    for args in script_args {
        keep(&profile);
        let output = run_in(directory.path(), args);
        assert_eq!(exit_code(&output), 0, "{args:?}: {output:?}");
        assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
        assert!(!other.exists(), "{args:?}");
        if args.contains(&"--profiler-output=p.json") {
            // スクリプトの引数の `--profiler-max-frames=1` は読まず、既定の上限で書く。
            let written: Value = serde_json::from_slice(&fs::read(&profile).unwrap()).unwrap();
            assert_eq!(written["kind"], "runProfile", "{args:?}");
            assert_eq!(written["sampling"]["maxFrames"]["total"], 256, "{args:?}");
        } else {
            assert_kept(&profile, &format!("{args:?}"));
        }
    }

    // `test` の `--check` はオプションの後ろに置いても、プロファイラのオプションを断る。
    keep(&profile);
    let output = run_in(
        directory.path(),
        &["test", "--profiler-output=p.json", "--check", "tests.bnt"],
    );
    assert_usage(
        &output,
        "option `--profiler-output` is not accepted with `test --check`",
        "check after",
    );
    assert_kept(&profile, "check after");
    let output = run_in(
        directory.path(),
        &[
            "test",
            "--doc",
            "--check",
            "--report=json",
            "--profiler-output=p.json",
            "tests.bnt",
        ],
    );
    assert_eq!(exit_code(&output), 2, "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["schemaVersion"], 2, "{report}");
    assert_eq!(report["kind"], "testCheckReport", "{report}");
    assert_eq!(report["status"], "usageError", "{report}");
    assert_eq!(
        report["diagnostics"][0]["message"],
        "option `--profiler-output` is not accepted with `test --check`",
        "{report}"
    );
    assert_kept(&profile, "doc check report");
}

// `--help` は七つのオプションを示す。
#[test]
fn help_lists_the_profiler_options() {
    let output = command().arg("--help").output().unwrap();
    assert_eq!(exit_code(&output), 0);
    let help = String::from_utf8_lossy(&output.stdout);
    for name in [
        "--profiler-output=",
        "--profiler-sampling=",
        "--profiler-format=",
        "--profiler-time-interval=",
        "--profiler-calls-interval=",
        "--profiler-alloc-interval=",
        "--profiler-max-frames=",
    ] {
        assert!(help.contains(name), "{name}");
    }
}

// 試験の表に一時の文字列を並べるため、試験の間だけ生きる文字列を作る。
fn leak(value: String) -> &'static str {
    Box::leak(value.into_boxed_str())
}
