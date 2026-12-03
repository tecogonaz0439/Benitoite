//! 一入力の比較で、静的検査と子プロセスの判定の出どころを保つ
//! （設計書 07-04「Connecting to full comparison including interval analysis」）。

use super::{TestDirectory, command, exit_code};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Output;

fn comparison_cases() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/formal-check")
}

fn verdict(output: &Output, code: i32, rust: &str, lean: &str) -> Value {
    assert_eq!(exit_code(output), code, "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).expect("formal-check report");
    assert_eq!(report["rust"]["status"], rust, "{report}");
    assert_eq!(report["lean"]["status"], lean, "{report}");
    report
}

fn child(directory: &TestDirectory, name: &str, script: &str) -> std::path::PathBuf {
    let path = directory.write(name, script);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700))
        .expect("child must be executable");
    path
}

fn writer_capture(directory: &TestDirectory) -> std::path::PathBuf {
    child(
        directory,
        "capture",
        "#!/bin/sh\nset -eu\ncp \"$1\" \"$CAPTURE\"\nprintf 'surfaceCheck: capture only\\n' >&2\nexit 2\n",
    )
}

// 実入口が選んだ本体を、外部プロセスに渡す直前の交換で確かめる
// （設計書 07-04「Connecting to full comparison including interval analysis」）。
#[test]
fn formal_check_exports_related_binding_types() {
    let directory = TestDirectory::new();
    let capture = writer_capture(&directory);
    let corpus = directory.path().join("corpus.json");
    let inputs = comparison_cases().join("bindvar");
    let integer = json!({"base":{"name":"Integer"}});
    let v = json!({"var":{"index":0}});
    let lit = |n| json!({"integer":{"value":n}});
    let refined =
        |base: &Value, predicate: Value| json!({"refined":{"base":base,"predicate":predicate}});
    let eq = |right| refined(&integer, json!({"eq":{"left":v,"right":right}}));
    let cases = [
        ("v01-literal", vec![(false, eq(lit(1)))]),
        (
            "v02-annotated",
            vec![(
                false,
                refined(&integer, json!({"lt":{"left":lit(0),"right":v}})),
            )],
        ),
        (
            "v03-arith",
            vec![(false, eq(json!({"add":{"left":lit(1),"right":lit(1)}})))],
        ),
        (
            "v04-alias",
            vec![(false, eq(lit(1))), (false, eq(json!({"var":{"index":1}})))],
        ),
        ("v05-negative", vec![(false, eq(lit(-1)))]),
        (
            "v06-boolean",
            vec![(
                false,
                refined(
                    &json!({"base":{"name":"Boolean"}}),
                    json!({"compare":{"sort":"boolean","operation":"eq","left":v,"right":{"boolean":{"value":true}}}}),
                ),
            )],
        ),
        ("v07-shadow", vec![(false, eq(lit(0))), (true, eq(lit(1)))]),
        ("v08-direct", vec![]),
    ];
    for (name, bindings) in cases {
        let output = command()
            .arg("formal-check")
            .arg(inputs.join(format!("{name}.bnt")).canonicalize().unwrap())
            .arg("--lean-bin")
            .arg(&capture)
            .env("CAPTURE", &corpus)
            .output()
            .unwrap();
        let report = verdict(&output, 1, "accepted", "preparationFailed");
        assert!(
            report["lean"]["reason"]
                .as_str()
                .unwrap()
                .contains("capture only")
        );
        let captured: Value = serde_json::from_slice(&fs::read(&corpus).unwrap()).unwrap();
        let [item] = captured["inputs"].as_array().unwrap().as_slice() else {
            panic!("比較の入力が一件でない: {name}");
        };
        let probe = item["definitions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|definition| definition["name"].as_str().unwrap().starts_with("probe ("))
            .unwrap();
        let mut body = &probe["scope"]["inScope"]["surface"]["body"];
        for (shadow, ty) in bindings {
            let bind = &body["bind"];
            assert_eq!(bind["ty"], ty, "{name}: {bind}");
            assert_eq!(bind["shadow"], shadow, "{name}: {bind}");
            body = &bind["rest"];
        }
        let args = body["last"]["expr"]["call"]["args"].as_array().unwrap();
        if name == "v08-direct" {
            assert_eq!(*args, vec![json!({"literal":{"value":lit(1)}})]);
        } else {
            assert_eq!(*args, vec![json!({"local":{"index":0}})], "{name}");
        }
    }
}

// 通常の報告と比較の書き出しを別々に元資料と照らし合わせる。交換の数値だけを比較すると、
// 送り手と読み手が同じ既定値を選ぶ退行を見逃す（設計書 07-04「Connecting to full comparison including interval analysis」）。
#[test]
fn formal_check_exports_selected_body_limits() {
    let directory = TestDirectory::new();
    let capture = writer_capture(&directory);
    let root = comparison_cases();
    let cases: Value =
        serde_json::from_slice(&fs::read(root.join("expected.json")).unwrap()).unwrap();
    for case in cases.as_array().unwrap() {
        let entry = root
            .join(case["path"].as_str().unwrap())
            .canonicalize()
            .unwrap();
        let checked = command()
            .args(["check", "--report=json"])
            .arg(&entry)
            .output()
            .unwrap();
        assert_eq!(exit_code(&checked), 0, "{checked:?}");
        let checked: Value = serde_json::from_slice(&checked.stdout).unwrap();
        assert_eq!(checked["status"], "ok");
        assert_eq!(checked["diagnostics"], serde_json::json!([]));
        let proof = &checked["proofSteps"];
        let [package] = proof["packages"].as_array().unwrap().as_slice() else {
            panic!("依存の報告が一件でない: {proof}");
        };
        assert_eq!(package["alias"], "Dep");
        assert_eq!(package["package"], "ProofLimitDep");
        assert_eq!(package["limit"], case["dependency"]);
        assert_eq!(
            proof["limit"],
            serde_json::json!({"value":17000,"source":"entryPackage"})
        );
        let [fixed] = proof["functions"].as_array().unwrap().as_slice() else {
            panic!("属性の報告が一件でない: {proof}");
        };
        assert_eq!(
            fixed["limit"],
            serde_json::json!({"value":9000,"source":"function"})
        );
        assert_eq!(
            fixed["location"]["file"],
            entry.join("main.bnt").to_str().unwrap()
        );
        assert_eq!(
            fixed["location"]["start"],
            serde_json::json!({"line":4,"column":10,"offset":51})
        );
        assert_eq!(
            fixed["location"]["end"],
            serde_json::json!({"line":4,"column":15,"offset":56})
        );

        let corpus = directory.path().join(case["name"].as_str().unwrap());
        let compared = command()
            .arg("formal-check")
            .arg(&entry)
            .arg("--lean-bin")
            .arg(&capture)
            .env("CAPTURE", &corpus)
            .output()
            .unwrap();
        let report = verdict(&compared, 1, "accepted", "preparationFailed");
        assert!(
            report["lean"]["reason"]
                .as_str()
                .unwrap()
                .contains("capture only")
        );
        let corpus: Value = serde_json::from_slice(&fs::read(corpus).unwrap()).unwrap();
        let [item] = corpus["inputs"].as_array().unwrap().as_slice() else {
            panic!("比較の入力が一件でない");
        };
        let mut bodies = BTreeMap::new();
        for definition in item["definitions"].as_array().unwrap() {
            let surface = &definition["scope"]["inScope"]["surface"];
            let owner = surface["package"].as_str().unwrap();
            let (name, _) = definition["name"]
                .as_str()
                .unwrap()
                .rsplit_once(" (")
                .unwrap();
            let explicit = surface["header"].get("proofSteps").unwrap();
            let selected = surface.get("effectiveProofSteps").unwrap();
            if !surface["implementation"].is_null() && surface["method"].is_null() {
                assert!(explicit.is_null() && selected.is_null(), "{definition}");
            } else {
                assert!(
                    bodies.insert((owner, name), (selected, explicit)).is_none(),
                    "{definition}"
                );
            }
        }
        for row in case["bodies"].as_array().unwrap() {
            let key = (
                row["owner"].as_str().unwrap(),
                row["definition"].as_str().unwrap(),
            );
            let Some((selected, explicit)) = bodies.remove(&key) else {
                panic!("本体がない: {key:?}");
            };
            assert_eq!(*selected, row["value"], "{key:?}");
            assert_eq!(
                explicit,
                if row["source"] == "function" {
                    &row["value"]
                } else {
                    &Value::Null
                },
                "{key:?}"
            );
        }
        assert!(bodies.is_empty(), "予定にない本体: {bodies:?}");
    }
}

// 比較の入口でも、ゴールデンが確かめる Rust の拒否を子の起動や別の診断に変えない
// （設計書 07-04「Connecting to full comparison including interval analysis」）。
#[test]
fn formal_check_stops_at_rust_method_attribute_diagnostics() {
    let directory = TestDirectory::new();
    let bin = child(
        &directory,
        "record-launch",
        "#!/bin/sh\n: > \"$FORMAL_CHECK_LAUNCH\"\n",
    );
    let launch = directory.path().join("launched");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/method-proof-steps");
    for file in [
        "trait-proof-steps.bnt",
        "method-proof-steps-duplicate.bnt",
        "method-proof-steps-zero.bnt",
    ] {
        let path = root.join(file);
        let checked = command().arg("check").arg(&path).output().unwrap();
        let compared = command()
            .arg("formal-check")
            .arg(&path)
            .arg("--lean-bin")
            .arg(&bin)
            .env("FORMAL_CHECK_LAUNCH", &launch)
            .output()
            .unwrap();
        assert_eq!(exit_code(&checked), 2, "{file}: {checked:?}");
        let report = verdict(&compared, 2, "rejected", "notRun");
        assert_eq!(checked.stderr, compared.stderr, "{file}");
        assert_eq!(report["proof"]["rounds"], serde_json::json!([]));
        assert!(!launch.exists(), "{file}");
    }
}

// Rust の静的検査と子の終了は実 CLI で確かめる。外部の読み手だけを独立した子で置く。
#[test]
fn formal_check_reports_scope_host_and_reader_failures() {
    let directory = TestDirectory::new();
    let source = directory.write(
        "simple.bnt",
        "function main() -> Unit\n  return ()\nend function\n",
    );
    let no_report = child(&directory, "no-report", "#!/bin/sh\nexit 0\n");
    let run = |source: &Path, bin: &Path| {
        let mut process = command();
        process
            .arg("formal-check")
            .arg(source)
            .arg("--lean-bin")
            .arg(bin);
        process
    };
    let help = command().arg("--help").output().expect("formal-check help");
    assert_eq!(exit_code(&help), 0);
    assert_eq!(
        String::from_utf8_lossy(&help.stdout)
            .lines()
            .filter(|line| line.contains("formal-check <entry> [--lean-bin <path>]"))
            .count(),
        1
    );

    let empty = directory.path().join("empty");
    fs::create_dir(&empty).expect("empty entry directory");
    let checked = command().arg("check").arg(&empty).output().expect("check");
    let compared = run(&empty, &no_report).output().expect("formal-check");
    verdict(&compared, 2, "notRun", "notRun");
    assert_eq!(checked.stderr, compared.stderr);
    assert!(String::from_utf8_lossy(&compared.stderr).contains("has no `main.bnt`"));

    let outside = directory.write(
        "outside.bnt",
        include_str!("../../testdata/concurrency/c12-group-join-await.bnt"),
    );
    let must_not_run = child(
        &directory,
        "record-launch",
        "#!/bin/sh\n: > \"$FORMAL_CHECK_LAUNCH\"\n",
    );
    let launch = outside.with_extension("launch");
    let output = run(&outside, &must_not_run)
        .env("FORMAL_CHECK_LAUNCH", &launch)
        .output()
        .expect("formal-check outside");
    let report = verdict(&output, 1, "accepted", "notRun");
    assert_eq!(report["lean"]["detail"]["source"], "rust");
    assert_eq!(report["lean"]["detail"]["scope"], "outside");
    assert!(
        report["lean"]["detail"]["names"]
            .as_array()
            .expect("outside names")
            .iter()
            .any(|name| name == "TaskGroup.open")
    );
    assert!(
        !launch.exists(),
        "Lean was started for an input outside the scope"
    );

    let output = run(&source, &no_report)
        .env("TMPDIR", &launch)
        .output()
        .expect("formal-check host failure");
    let report = verdict(&output, 1, "accepted", "hostFailure");
    assert!(
        report["lean"]["reason"]
            .as_str()
            .expect("host reason")
            .starts_with("create temporary directory:")
    );

    let output = run(&source, &no_report)
        .output()
        .expect("formal-check absent report");
    let report = verdict(&output, 1, "accepted", "toolFailure");
    assert!(
        report["lean"]["reason"]
            .as_str()
            .expect("missing report reason")
            .contains("report-0.json")
    );

    // 同じ main.bnt でもディレクトリ指定だけが先頭の依存を使える。通常の check と同じ
    // 主位置を報告し、拒否なら Lean を起動しない（設計書 06-01「Specifying directories (first release)」）。
    let project = directory.path().join("project");
    fs::create_dir_all(project.join("dep")).unwrap();
    fs::write(
        project.join("dep/package.bnt"),
        format!(
            "language \"{}\"\npackage Dep\nend package\n",
            env!("CARGO_PKG_VERSION")
        ),
    )
    .unwrap();
    fs::write(
        project.join("dep/Values.bnt"),
        "public function sample() -> Unit\n return ()\nend function\n",
    )
    .unwrap();
    let main = project.join("main.bnt");
    fs::write(
        &main,
        "dependency Dep\n path \"dep\"\nend dependency\nimport Dep.Values\nfunction main() -> Unit\n return Values.sample()\nend function\n",
    )
    .unwrap();
    let output = run(&project, &no_report).output().unwrap();
    verdict(&output, 1, "accepted", "toolFailure");
    let output = run(&main, &must_not_run)
        .env("FORMAL_CHECK_LAUNCH", &launch)
        .output()
        .unwrap();
    verdict(&output, 2, "rejected", "notRun");
    let checked = command().arg("check").arg(&main).output().unwrap();
    assert_eq!(exit_code(&checked), 2);
    assert_eq!(output.stderr, checked.stderr);
    assert!(String::from_utf8_lossy(&output.stderr).contains("E0932"));
    assert!(!launch.exists());

    let reader = child(
        &directory,
        "reader",
        "#!/bin/sh\nprintf 'surfaceCheck: invalid input document\\n' >&2\nexit 2\n",
    );
    let output = run(&source, &reader)
        .output()
        .expect("formal-check reader failure");
    let report = verdict(&output, 1, "accepted", "preparationFailed");
    assert!(
        report["lean"]["reason"]
            .as_str()
            .expect("reader reason")
            .contains("invalid input document")
    );

    let missing_sha256sum = child(
        &directory,
        "missing-sha256sum",
        "#!/bin/sh\nprintf \"surfaceCheck: process 'sha256sum' exited with code 127\\n\" >&2\nexit 2\n",
    );
    let output = run(&source, &missing_sha256sum)
        .output()
        .expect("formal-check missing sha256sum");
    let report = verdict(&output, 1, "accepted", "environmentFailure");
    assert!(
        report["lean"]["reason"]
            .as_str()
            .expect("environment failure reason")
            .contains("process 'sha256sum' exited with code 127")
    );
    assert_eq!(report["lean"]["detail"], Value::Null);
    assert_eq!(report["proof"]["rounds"], serde_json::json!([]));
}
