//! 関門: `test --check --report=json` の版 1 の任意欄（テストごとの `contracts` と Target の
//! `proofSteps`・`limits`）と、版 2（`--doc`）がそれらを置かないことを、実 CLI の出力で守る。
//! main の報告の試験は check の経路だけを通るので、入口ごとの観測の取り違え、誤りのある入口や
//! 着手しなかった入口の集計、doc の例や版 2 の項目へ欄が漏れる退行を捕まえない
//! （設計書 06-01「Non-executing inspection report for tests」、06-04「Non-executing test inspection」）。

use super::limit_reports::{SHIFT, STEPS, assert_measures, conditions};
use super::scoped_reports::location;
use super::{TestDirectory, command, exit_code};
use serde_json::{Value, json};

const TESTS: &str = "import Benitoite.Unofficial.IO.Console\nimport Benitoite.Unofficial.IO.File\nuses Console.Write\n@proofSteps(50000)\nfunction shift(x: refinement(v: Integer) where v > 0) -> refinement(v: Integer) where v > 1\n  return x + 1\nend function\n@test(\"reads\")\nfunction reads() -> Unit uses File.Read[\"data/**\"], Assert.Check\nend function\n@test\nfunction plain() -> Unit\nend function\n";

fn default_limits() -> Value {
    json!({
        "maxCallStack": {"value": "1GiB", "bytes": 1073741824, "source": "default"},
        "wasmMemory": {"value": "64MiB", "bytes": 67108864, "source": "default"},
        "wasmFuel": {"value": 10000000000_u64, "source": "default"},
        "wasmTransfer": {"value": "256MiB", "bytes": 268435456, "source": "default"}
    })
}

fn test_report(paths: &[&std::path::Path], doc: bool) -> (Value, i32) {
    let mut invocation = command();
    invocation.arg("test");
    if doc {
        invocation.arg("--doc");
    }
    let output = invocation
        .args(["--check", "--report=json"])
        .args(paths)
        .output()
        .unwrap();
    assert!(output.stderr.is_empty(), "{output:?}");
    // from_slice は二つ目の JSON や診断の混入も拒否する。
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    (value, exit_code(&output))
}

// 同じ実ファイルでも選んだ入口によって設定と根が変わる。失敗後の Target も独立に報告する
// （設計書 06-01「Non-executing inspection report for tests」）。
#[test]
fn test_check_limits_are_per_target() {
    let directory = TestDirectory::new();
    for name in ["low/nested", "high", "no-config", "unreadable/package.bnt"] {
        std::fs::create_dir_all(directory.path().join(name)).unwrap();
    }
    let low = directory.path().join("low");
    let high = directory.path().join("high");
    let no_config = directory.path().join("no-config");
    let unreadable = directory.path().join("unreadable");
    let low_main = directory.write("low/main.bnt", SHIFT);
    let nested = directory.write("low/nested/Copy.bnt", SHIFT);
    let high_main = directory.write("high/main.bnt", SHIFT);
    let no_config_main = directory.write("no-config/main.bnt", SHIFT);
    let unreadable_main = directory.write("unreadable/main.bnt", SHIFT);
    directory.write(
        "low/package.bnt",
        "limits\nproof-steps \"1\"\nmax-call-stack \"08MiB\"\nwasm-memory \"2MiB\"\nwasm-fuel \"7\"\nwasm-transfer \"3MiB\"\nend limits\n",
    );
    directory.write(
        "high/package.bnt",
        "limits\nproof-steps \"3000\"\nwasm-fuel \"11\"\nend limits\n",
    );
    let low_limits = json!({
        "maxCallStack": {"value": "08MiB", "bytes": 8388608, "source": "entryPackage"},
        "wasmMemory": {"value": "2MiB", "bytes": 2097152, "source": "entryPackage"},
        "wasmFuel": {"value": 7, "source": "entryPackage"},
        "wasmTransfer": {"value": "3MiB", "bytes": 3145728, "source": "entryPackage"}
    });
    let mut high_limits = default_limits();
    high_limits["wasmFuel"] = json!({"value": 11, "source": "entryPackage"});
    let low_proof = json!({"value": 1, "source": "entryPackage"});
    let high_proof = json!({"value": 3000, "source": "entryPackage"});
    let default_proof = json!({"value": 100000, "source": "default"});
    let paths = [&low, &unreadable, &nested, &high, &no_config];
    let requested = paths.map(|p| p.as_path());
    let (report, exit) = test_report(&requested, false);
    assert_eq!(exit, 2);
    assert_eq!(report["schemaVersion"], 1);
    assert_eq!(report["status"], "checkError");
    assert_eq!(report["targetsComplete"], true);
    assert_eq!(report["executed"], false);
    for field in ["limits", "proofSteps"] {
        assert!(report.get(field).is_none(), "{field}");
    }
    assert_eq!(
        report["requestedTargets"],
        json!(
            paths
                .iter()
                .enumerate()
                .map(|(index, path)| json!({"requestIndex": index, "path": path}))
                .collect::<Vec<_>>()
        )
    );
    let targets = report["targets"].as_array().unwrap();
    let defaults = default_limits();
    let rows = [
        (
            0,
            &low_main,
            low.as_path(),
            "checkError",
            &low_limits,
            &low_proof,
        ),
        (
            0,
            &nested,
            low.as_path(),
            "checkError",
            &low_limits,
            &low_proof,
        ),
        (
            1,
            &unreadable_main,
            unreadable.as_path(),
            "checkError",
            &Value::Null,
            &Value::Null,
        ),
        (
            2,
            &nested,
            nested.parent().unwrap(),
            "ok",
            &defaults,
            &default_proof,
        ),
        (
            3,
            &high_main,
            high.as_path(),
            "ok",
            &high_limits,
            &high_proof,
        ),
        (
            4,
            &no_config_main,
            no_config.as_path(),
            "ok",
            &defaults,
            &default_proof,
        ),
    ];
    assert_eq!(targets.len(), rows.len());
    for (index, (target, (request, entry, root, status, limits, proof))) in
        targets.iter().zip(rows).enumerate()
    {
        assert_eq!(target["targetId"], format!("t{index}"));
        assert_eq!(target["requestIndex"], request);
        assert_eq!(target["entry"], json!(entry));
        assert_eq!(target["root"], json!(root));
        assert_eq!(target["status"], status);
        assert_eq!(target.get("limits"), Some(limits), "{entry:?}");
        assert_eq!(&target["proofSteps"]["limit"], proof, "{entry:?}");
        if proof.is_null() {
            assert_eq!(target.get("proofSteps"), Some(&Value::Null));
        }
        let (form, source) = if request == 2 {
            ("singleFile", "entryParent")
        } else {
            ("project", "projectRoot")
        };
        assert_eq!(target["entryForm"], form, "{entry:?}");
        assert_eq!(target["rootSource"], source, "{entry:?}");
    }
    let diagnostics = report["diagnostics"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 3);
    for (diag, path) in diagnostics.iter().take(2).zip([&low_main, &nested]) {
        assert_eq!(diag["code"], "E0475");
        assert_eq!(diag["primary"]["file"], json!(path));
        assert_eq!(
            diag["primary"]["start"]["offset"],
            SHIFT.find("x + 1").unwrap()
        );
    }
    assert_eq!(diagnostics[2]["code"], "E0101");
    assert_eq!(
        report["diagnosticTargets"],
        json!([
            {"diagnosticIndex": 0, "targetId": "t0"},
            {"diagnosticIndex": 1, "targetId": "t1"},
            {"diagnosticIndex": 2, "targetId": "t2"}
        ])
    );

    // run の実行四上限はこの段では適用前なので、共通の証明上限を受理・診断で照合する。
    for (path, test_target, expected) in [
        (&low, &targets[0], 2),
        (&nested, &targets[3], 0),
        (&high, &targets[4], 0),
    ] {
        let checked = command()
            .args(["check", "--report=json"])
            .arg(path)
            .output()
            .unwrap();
        assert_eq!(exit_code(&checked), expected, "{checked:?}");
        assert!(checked.stderr.is_empty(), "{checked:?}");
        let checked: Value = serde_json::from_slice(&checked.stdout).unwrap();
        let check_target = &checked["targets"][0];
        for field in [
            "entry",
            "root",
            "entryForm",
            "rootSource",
            "limits",
            "proofSteps",
        ] {
            assert_eq!(
                check_target.get(field),
                test_target.get(field),
                "{path:?}: {field}"
            );
        }
        let ran = command()
            .args(["run", "--diagnostics=json"])
            .arg(path)
            .output()
            .unwrap();
        assert_eq!(exit_code(&ran), expected, "{ran:?}");
        assert!(ran.stdout.is_empty(), "{ran:?}");
        if expected == 2 {
            let diagnostic: Value = serde_json::from_slice(&ran.stderr).unwrap();
            for field in ["code", "primary", "notes"] {
                assert_eq!(diagnostic[field], diagnostics[0][field], "{field}");
            }
        } else {
            assert!(ran.stderr.is_empty(), "{ran:?}");
        }
    }

    // 既定値を明示した場合も実行専用の指定を許さず、Target は未選択のままにする。
    for (name, option) in [
        ("--max-call-stack", "--max-call-stack=1GiB"),
        ("--wasm-memory", "--wasm-memory=64MiB"),
        ("--wasm-fuel", "--wasm-fuel=10000000000"),
        ("--wasm-transfer", "--wasm-transfer=256MiB"),
        ("--wasm-stats", "--wasm-stats"),
    ] {
        let out = command()
            .args(["test", "--check", "--report=json", option])
            .arg(&high)
            .output()
            .unwrap();
        assert_eq!(exit_code(&out), 2, "{out:?}");
        assert!(out.stderr.is_empty(), "{out:?}");
        let usage: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(usage["status"], "usageError");
        assert_eq!(usage["targets"], json!([]));
        assert_eq!(
            usage["diagnostics"][0]["message"],
            format!("option `{name}` is not accepted with `test --check`")
        );
    }
}

// 関門: 入口ごとに、その入口のルートディレクトリで起点を観測し、テストごとの契約の詳細を置く。
// 型検査に進んだ入口は誤りがあっても集計を残し、構文で止まった入口は null にする。実行の上限は読み込みを
// 完了した入口にだけ置く。版 2 は同じ入口でも三つの欄を
// どこにも置かず、旧来の欄の値は版 1 から契約の詳細を除いたものと一致する。
#[test]
fn test_check_reports_carry_contracts_and_limits_only_in_version_one() {
    let directory = TestDirectory::new();
    for name in ["one", "two", "three", "syntax", "doc"] {
        std::fs::create_dir(directory.path().join(name)).unwrap();
    }
    let one = directory.write("one/tests.bnt", TESTS);
    let two = directory.write("two/tests.bnt", TESTS);
    let three = directory.write("three/tests.bnt", STEPS);
    let syntax = directory.write("syntax/tests.bnt", "function broken(");
    let (value, exit) = test_report(&[&one, &two, &three, &syntax], false);
    assert_eq!(exit, 2, "{value}");
    assert_eq!(value["schemaVersion"], 1);
    assert_eq!(value["status"], "checkError", "{value}");
    let targets = value["targets"].as_array().unwrap();
    assert_eq!(targets.len(), 4);
    let unstarted = &targets[3];
    assert_eq!(unstarted["status"], "checkError");
    assert_eq!(
        unstarted.get("proofSteps"),
        Some(&Value::Null),
        "{unstarted}"
    );
    assert_eq!(unstarted.get("limits"), Some(&Value::Null), "{unstarted}");
    for (index, script) in [&one, &two].into_iter().enumerate() {
        let target = &targets[index];
        assert_eq!(target["status"], "ok", "{target}");
        let root_seen = std::fs::canonicalize(script.parent().unwrap()).unwrap();
        let at = |needle: &str| location(script, TESTS, needle);
        let console = json!({"name": "Console.Write", "written": null, "scope": {"kind": "all"},
            "observed": null, "origins": [{"kind": "file", "location": at("Console.Write")}]});
        let expected = [
            (
                "reads",
                json!([
                    {"name": "Assert.Check", "written": null, "scope": {"kind": "all"},
                        "observed": null, "origins": [{"kind": "uses", "location": at("Assert.Check")}]},
                    console.clone(),
                    {"name": "File.Read", "written": "data/**",
                        "scope": {"kind": "basedPathTree", "base": "root", "path": "data"},
                        "observed": {"at": "check", "path": format!("{}/data", root_seen.display())},
                        "origins": [{"kind": "uses", "location": at("File.Read[\"data/**\"]")}]}
                ]),
            ),
            ("plain", json!([console])),
        ];
        let tests = target["tests"].as_array().unwrap();
        assert_eq!(tests.len(), expected.len());
        for (test, (function, atoms)) in tests.iter().zip(expected) {
            assert_eq!(test["function"], function);
            assert_eq!(
                test["contracts"],
                json!({"version": 1, "basis": "declaredUpperBound", "atoms": atoms}),
                "{function}"
            );
        }
        let steps = &target["proofSteps"];
        assert_eq!(steps["counting"], "proof-steps-v1");
        assert_eq!(
            steps["limit"],
            json!({"value": 100000, "source": "default"})
        );
        assert_eq!(steps["packages"], json!([]));
        assert_eq!(
            steps["functions"],
            json!([{"symbol": "shift", "location": at("shift"), "limit": {"value": 50000, "source": "function"}}])
        );
        assert_eq!(steps["conditions"], conditions(1, 0, 0), "{steps}");
        assert!((1..50000).contains(&steps["maxUsed"].as_u64().unwrap()));
        assert_measures(&steps["measures"], true);
        assert_eq!(target["limits"], default_limits());
    }
    // 誤りのある入口はテストの一覧を確定しないが、打ち切った葉の集計を残す。
    let failed = &targets[2];
    assert_eq!(failed["status"], "checkError");
    assert_eq!(failed["tests"], Value::Null);
    let steps = &failed["proofSteps"];
    assert_eq!(steps["conditions"], conditions(0, 2, 0), "{steps}");
    assert_eq!(
        steps["functions"],
        json!([{"symbol": "limited", "location": location(&three, STEPS, "limited"), "limit": {"value": 1000, "source": "function"}}])
    );
    assert_eq!(failed["limits"], default_limits());
    // 集約は Effects の和のままとし、契約の詳細を置かない。
    assert_eq!(value["aggregateEffects"], Value::Null);

    // 版 2: doc の例の項目にも、入口の項目にも、Target にも置かない。
    let fence = "\x60\x60\x60";
    let doc_source = format!(
        "//! {fence}benitoite test\n//! import Benitoite.Unofficial.IO.File\n//! @test\n//! function inner() -> Unit uses File.Read[\"data/**\"]\n//! end function\n//! {fence}\n{TESTS}"
    );
    let documented = directory.write("doc/tests.bnt", &doc_source);
    let (doc, exit) = test_report(&[&one, &documented], true);
    assert_eq!(exit, 0, "{doc}");
    assert_eq!(doc["schemaVersion"], 2);
    assert_eq!(doc["status"], "ok", "{doc}");
    for target in doc["targets"].as_array().unwrap() {
        for field in ["proofSteps", "limits"] {
            assert!(target.get(field).is_none(), "{field}: {target}");
        }
        for test in target["tests"].as_array().unwrap() {
            assert!(test.get("contracts").is_none(), "{test}");
        }
    }
    let examples = doc["targets"][1]["docExamples"].as_array().unwrap();
    assert_eq!(examples.len(), 1, "{doc}");
    let inner = &examples[0]["tests"][0];
    assert_eq!(inner["function"], "inner");
    assert!(inner.get("contracts").is_none(), "{inner}");
    assert_eq!(
        inner["effects"]["expanded"],
        json!(["File.Read"]),
        "{inner}"
    );
    // 版 2 の項目は、版 1 の同じ入口の項目から契約の詳細を除いたものと同じである。
    let mut legacy = targets[0]["tests"].clone();
    for test in legacy.as_array_mut().unwrap() {
        assert!(test.as_object_mut().unwrap().remove("contracts").is_some());
    }
    assert_eq!(doc["targets"][0]["tests"], legacy);
}
