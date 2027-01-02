//! 関門: 検査報告の篩の判定の上限と会計（`proofSteps`）と処理系の上限（`limits`）の任意欄を、
//! 実 CLI の check の出力で守る。型検査の試験は葉の会計だけを見るので、入口と依存のパッケージの
//! 振り分け、出どころの名前、誤りのある検査での集計の保持、CLI の値の字面と出どころを捕まえない
//! （設計書 06-01「Non-executing inspection report for main」「Options」、02-05「Decision limits and steps accounting」）。

use super::scoped_reports::location;
use super::{TestDirectory, alias_chain, command, doubled_aliases, exit_code};
use serde_json::{Value, json};

fn check_report(directory: &TestDirectory, script: &std::path::Path, options: &[&str]) -> Value {
    check_report_with_attempts(directory, script, options, false)
}

fn check_report_with_attempts(
    directory: &TestDirectory,
    script: &std::path::Path,
    options: &[&str],
    attempts: bool,
) -> Value {
    let mut invocation = command();
    if attempts {
        invocation.env("BENITOITE_DEV_PROOF_ATTEMPTS", "1");
    }
    let output = invocation
        .current_dir(directory.path())
        .arg("check")
        .arg("--report=json")
        .args(options)
        .arg(script)
        .output()
        .unwrap();
    assert!(output.stderr.is_empty(), "{output:?}");
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    let expected_exit = if value["status"] == "ok" { 0 } else { 2 };
    assert_eq!(exit_code(&output), expected_exit, "{value}");
    // 報告全体と Target は同じ集計を示す。
    assert_eq!(
        value["proofSteps"], value["targets"][0]["proofSteps"],
        "{value}"
    );
    assert_eq!(value["limits"], value["targets"][0]["limits"], "{value}");
    value
}

// 関門: 上端の保証に無関係な選言があっても、実 CLI が既定の上限で検査を通す。
// 証明書の形を調べる探索の試験では、表層で組み立てた問い合わせや既定値は通らない。
#[test]
fn unrelated_disequalities_fit_default_proof_steps() {
    let directory = TestDirectory::new();
    let noise_parameters = (0..10)
        .map(|i| format!("noise{i}: Integer, "))
        .collect::<String>();
    let noise_conditions = (0..10)
        .map(|i| format!(" and noise{i} <> {i}"))
        .collect::<String>();
    let source = format!(
        "function narrow({noise_parameters}x: refinement(v: Integer) where 0 <= v and v <= 10{noise_conditions}) -> refinement(v: Integer) where v <= 11\n  return x\nend function\n\nfunction main() -> Unit\n  ()\nend function\n"
    );
    let script = directory.write("noise.bnt", &source);

    let report = check_report(&directory, &script, &[]);

    assert_eq!(report["status"], "ok", "{report}");
    let proof = &report["proofSteps"];
    assert_eq!(proof["conditions"], conditions(1, 0, 0));
    let limit = proof["limit"]["value"].as_u64().unwrap();
    let used = proof["maxUsed"].as_u64().unwrap();
    assert_eq!(proof["limit"]["source"], "default");
    assert!(used > 0 && used <= limit, "{proof}");
}

// 関門: 構文解析では分からないファイルの役割による拒否を、CLI の終了と元位置で守る。
#[test]
fn limits_headers_are_rejected_outside_their_config_block() {
    let directory = TestDirectory::new();
    std::fs::create_dir(directory.path().join("dep")).unwrap();
    let language = format!("language \"{}\"\n", env!("CARGO_PKG_VERSION"));
    let dep_config = format!("{language}package Dep\nend package\n");
    let dep_path = "dep/package.bnt";
    let dep_reference = "dependency Dep\npath \"dep\"\nend dependency\n";
    for (file, prefix, field, suffix, code, label, note, suggests_limits) in [
        (
            "package.bnt",
            "limits\n",
            "allow-effects",
            " \"\"\nend limits\n",
            "E0901",
            "",
            "the fields of `limits` are `proof-steps`, `max-call-stack`, `wasm-memory`, `wasm-fuel`, `wasm-transfer`",
            false,
        ),
        (
            dep_path,
            &format!("{dep_config}limits\n"),
            "allow-effects",
            " \"\"\nend limits\n",
            "E0901",
            "",
            "the fields of `limits` are `proof-steps`",
            false,
        ),
        (
            "package.bnt",
            "limits\n",
            "proof-step",
            " \"1\"\nend limits\n",
            "E0901",
            "",
            "the fields of `limits` are `proof-steps`, `max-call-stack`, `wasm-memory`, `wasm-fuel`, `wasm-transfer`",
            false,
        ),
        (
            "package.bnt",
            "dependency Dep\npath \"dep\"\n",
            "proof-steps",
            " \"1\"\nend dependency\n",
            "E0931",
            "invalid placement",
            "",
            true,
        ),
        (
            "package.bnt",
            &format!("{language}package Sample\n"),
            "wasm-memory",
            " \"1MiB\"\nend package\n",
            "E0931",
            "invalid placement",
            "",
            true,
        ),
        (
            dep_path,
            &format!("{language}package Dep\n"),
            "wasm-memory",
            " \"1MiB\"\nend package\n",
            "E0931",
            "invalid placement",
            "",
            false,
        ),
        (
            dep_path,
            &format!("{language}package Dep\n"),
            "proof-steps",
            " \"1\"\nend package\n",
            "E0931",
            "invalid placement",
            "",
            true,
        ),
        (
            "main.bnt",
            "dependency Dep\npath \"dep\"\n",
            "proof-steps",
            " \"1\"\nend dependency\nimport Lib\nfunction main() -> Unit\nend function\n",
            "E0931",
            "invalid placement",
            "",
            false,
        ),
        (
            "Lib.bnt",
            "//! 日本語\n",
            "limits",
            "\nend limits\n",
            "E0931",
            "invalid placement",
            "",
            false,
        ),
        (
            "main.bnt",
            "//! 日本語\n",
            "limits",
            "\nend limits\nimport Lib\nfunction main() -> Unit\nend function\n",
            "E0931",
            "invalid placement",
            "",
            false,
        ),
    ] {
        directory.write(
            "main.bnt",
            "import Lib\nfunction main() -> Unit\nend function\n",
        );
        directory.write("Lib.bnt", "public function f() -> Unit\nend function\n");
        directory.write(
            "package.bnt",
            if file == dep_path { dep_reference } else { "" },
        );
        directory.write(dep_path, &dep_config);
        directory.write(file, &format!("{prefix}{field}{suffix}"));
        let output = command()
            .current_dir(directory.path())
            .args(["check", "--diagnostics=json", "."])
            .output()
            .unwrap();
        assert_eq!(exit_code(&output), 2, "{output:?}");
        assert!(output.stdout.is_empty());
        let stderr = std::str::from_utf8(&output.stderr).unwrap();
        let rows: Vec<Value> = stderr
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(rows.len(), 1, "{stderr}");
        let diagnostic = &rows[0];
        assert_eq!(diagnostic["code"], code, "{stderr}");
        let primary = &diagnostic["primary"];
        assert!(std::path::Path::new(primary["file"].as_str().unwrap()).ends_with(file));
        assert_eq!(primary["start"]["offset"], prefix.len());
        assert_eq!(primary["end"]["offset"], prefix.len() + field.len());
        assert_eq!(primary["label"], label);
        assert_eq!(diagnostic["secondary"], json!([]));
        assert_eq!(
            diagnostic["helps"],
            if suggests_limits {
                json!([{"message": "write this field in a `limits` block", "edits": []}])
            } else {
                json!([])
            },
            "{stderr}"
        );
        assert_eq!(
            diagnostic["notes"],
            if note.is_empty() {
                json!([])
            } else {
                json!([note])
            }
        );
    }
}

// CLI の有効な指定を渡しても、読み込みでの拒否と設定ファイルの元位置は変わらない。
#[test]
fn command_line_limit_does_not_mask_invalid_project_settings() {
    let directory = TestDirectory::new();
    std::fs::create_dir(directory.path().join("dep")).unwrap();
    directory.write("main.bnt", "function main() -> Unit\nend function\n");
    let dep_config = format!(
        "language \"{}\"\npackage Dep\nend package\n",
        env!("CARGO_PKG_VERSION")
    );
    for (file, before, token, after, code, message) in [
        (
            "package.bnt",
            "limits\nmax-call-stack ",
            "\"1\"",
            "\nend limits\n",
            "E0930",
            "invalid value for limit `max-call-stack`: write a positive ASCII decimal integer followed by KiB, MiB, or GiB, with a byte count no greater than 18446744073709551615",
        ),
        (
            "dep/package.bnt",
            &format!("{dep_config}limits\n"),
            "max-call-stack",
            " \"1MiB\"\nend limits\n",
            "E0931",
            "`max-call-stack` is not allowed in a dependency package",
        ),
    ] {
        directory.write(
            "package.bnt",
            if file == "package.bnt" {
                ""
            } else {
                "dependency Dep\npath \"dep\"\nend dependency\n"
            },
        );
        directory.write(file, &format!("{before}{token}{after}"));
        let output = command()
            .current_dir(directory.path())
            .args(["check", "--diagnostics=json", "--max-call-stack=1MiB", "."])
            .output()
            .unwrap();
        assert_eq!(exit_code(&output), 2, "{file}: {output:?}");
        assert!(output.stdout.is_empty());
        let diagnostic: Value = serde_json::from_slice(&output.stderr).unwrap();
        assert_eq!(diagnostic["code"], code);
        assert_eq!(diagnostic["message"], message);
        let primary = &diagnostic["primary"];
        assert!(std::path::Path::new(primary["file"].as_str().unwrap()).ends_with(file));
        assert_eq!(primary["start"]["offset"], before.len());
        assert_eq!(primary["end"]["offset"], before.len() + token.len());
        assert_eq!(diagnostic["secondary"], json!([]));
        assert_eq!(diagnostic["helps"], json!([]));

        let report = check_report(
            &directory,
            std::path::Path::new("."),
            &["--max-call-stack=1MiB"],
        );
        assert_eq!(report["status"], "checkError", "{file}");
        assert_eq!(report["diagnostics"], json!([diagnostic]), "{file}");
        for field in ["limits", "proofSteps"] {
            assert_eq!(report.get(field), Some(&Value::Null), "{file}: {field}");
            assert_eq!(
                report["targets"][0].get(field),
                Some(&Value::Null),
                "{file}: {field}"
            );
        }
    }
}

pub(super) fn conditions(proved: u64, steps_exceeded: u64, representation: u64) -> Value {
    leaf_counts(proved, 0, 0, steps_exceeded, representation)
}

fn leaf_counts(
    proved: u64,
    refuted: u64,
    unproved: u64,
    steps_exceeded: u64,
    representation: u64,
) -> Value {
    json!({
        "total": proved + refuted + unproved + steps_exceeded + representation,
        "proved": proved, "refuted": refuted, "unproved": unproved,
        "stepsExceeded": steps_exceeded, "representation": representation
    })
}

// 量の欄は量ごとの単位を持ち、累計は一つの問い合わせの最大を下回らない。値そのものは
// 判定の手続きの探索の順に依るので、同じ入力の行どうしの一致で確かめる。
pub(super) fn assert_measures(measures: &Value, queried: bool) {
    let units = [
        ("inputNodes", "node"),
        ("generatedConstraints", "constraint"),
        ("appendedFacts", "fact"),
        ("certificateNodes", "node"),
        ("branches", "branch"),
    ];
    assert_eq!(
        measures.as_object().unwrap().len(),
        units.len(),
        "{measures}"
    );
    for (name, unit) in units {
        let measure = &measures[name];
        assert_eq!(measure["unit"], unit, "{name}: {measures}");
        let total = measure["total"].as_u64().unwrap();
        let max = measure["maxPerQuery"].as_u64().unwrap();
        assert!(max <= total, "{name}: {measures}");
        if name == "inputNodes" {
            assert_eq!(total > 0, queried, "{name}: {measures}");
        }
    }
}

pub(super) const SHIFT: &str = "function shift(x: refinement(v: Integer) where v > 0) -> refinement(v: Integer) where v > 1\n  return x + 1\nend function\nfunction main() -> Unit\n  ()\nend function\n";
pub(super) const STEPS: &str = "@proofSteps(1000)\nfunction limited(x1: refinement(v: Integer) where v = 0 or v = 1, x2: refinement(v: Integer) where v = 0 or v = 2, x3: refinement(v: Integer) where v = 0 or v = 3, x4: refinement(v: Integer) where v = 0 or v = 4, s: refinement(v: Integer) where v = x1 + x2 + x3 + x4) -> refinement(v: Integer) where v <= 10\n  return s\nend function\nfunction inherited(x1: refinement(v: Integer) where v = 0 or v = 1, x2: refinement(v: Integer) where v = 0 or v = 2, x3: refinement(v: Integer) where v = 0 or v = 3, x4: refinement(v: Integer) where v = 0 or v = 4, s: refinement(v: Integer) where v = x1 + x2 + x3 + x4) -> refinement(v: Integer) where v <= 10\n  return s\nend function\nfunction main() -> Unit\n  ()\nend function\n";
// 大きな係数を含む入力。結合が保存幅を超え、E0481 で拒否する。
const REPRESENTATION: &str = "function inherited(x: Integer, y: refinement(v: Integer) where 1152921504606846977 * x + v <= 0 and v - 1152921504606846975 * x <= -1) -> refinement(v: Integer) where v = 0\n  return y\nend function\n@proofSteps(50000)\nfunction limited(x: Integer, y: refinement(v: Integer) where 1152921504606846977 * x + v <= 0 and v - 1152921504606846975 * x <= -1) -> refinement(v: Integer) where v = 0\n  return y\nend function\nfunction main() -> Unit\n  ()\nend function\n";

// 関門: 実 CLI の入口選択と CLI の優先順を、診断の位置・終了状態で確かめる。
#[test]
fn project_proof_budget_is_applied_and_command_line_can_raise_it() {
    let directory = TestDirectory::new();
    directory.write("package.bnt", "limits\nproof-steps \"1\"\nend limits\n");
    let script = directory.write("main.bnt", SHIFT);
    let configured = check_report(&directory, std::path::Path::new("."), &[]);
    assert_eq!(configured["status"], "checkError", "{configured}");
    assert_eq!(
        configured["diagnostics"][0]["code"], "E0475",
        "{configured}"
    );
    assert_eq!(
        configured["diagnostics"][0]["primary"]["start"]["offset"],
        SHIFT.find("x + 1").unwrap()
    );
    assert_eq!(
        configured["diagnostics"][0]["primary"]["end"]["offset"],
        SHIFT.find("x + 1").unwrap() + "x + 1".len()
    );
    assert!(
        configured["diagnostics"][0]["notes"][0]
            .as_str()
            .unwrap()
            .contains("of 1 proof steps for this proof query (limit: the entry package;")
    );
    let raised = check_report(
        &directory,
        std::path::Path::new("."),
        &["--proof-steps=3000"],
    );
    assert_eq!(raised["status"], "ok", "{raised}");
    assert_eq!(raised["proofSteps"]["conditions"], conditions(1, 0, 0));
    let single = check_report(&directory, &script, &[]);
    assert_eq!(single["status"], "ok", "{single}");
    assert_eq!(single["proofSteps"]["conditions"], conditions(1, 0, 0));
    for (report, requested, entry, root, limit) in [
        (
            &configured,
            ".".into(),
            "./main.bnt".into(),
            ".".into(),
            json!({"value":1,"source":"entryPackage"}),
        ),
        (
            &single,
            script.display().to_string(),
            script.display().to_string(),
            directory.path().display().to_string(),
            json!({"value":100000,"source":"default"}),
        ),
    ] {
        assert_eq!(report["schemaVersion"], 1);
        assert_eq!(
            report["requestedTargets"],
            json!([{"requestIndex": 0, "path": requested}])
        );
        let target = &report["targets"][0];
        assert_eq!(target["requestIndex"], 0);
        assert_eq!(target["entry"], entry);
        assert_eq!(target["root"], root);
        assert_eq!(target["kind"], "main");
        assert_eq!(target["proofSteps"]["limit"], limit);
    }
}

// 関門: 証明の上限は引数の関係を作る前処理に使わない。関係が必要な葉の
// 予算不足を、関係を失った型の E0474 として報告しない。
#[test]
fn proof_budget_exhausts_the_query_without_losing_the_argument_relation() {
    let directory = TestDirectory::new();
    let elements = vec!["1"; 250].join(", ");
    let source = format!(
        "function need(xs: refinement(v: List[Integer]) where 0 < List.length(v)) -> Unit
  ()
end function
function main() -> Unit
  need([{elements}])
end function
"
    );
    let script = directory.write("main.bnt", &source);
    let low = check_report(&directory, &script, &["--proof-steps=750"]);
    assert_eq!(low["status"], "checkError", "{low}");
    let diagnostics = low["diagnostics"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 1, "{low}");
    assert_eq!(diagnostics[0]["code"], "E0475", "{low}");
    let argument_start = source.find("  need([").unwrap() + "  need(".len();
    assert_eq!(
        diagnostics[0]["primary"]["start"]["offset"], argument_start,
        "{low}"
    );
    assert_eq!(
        diagnostics[0]["primary"]["end"]["offset"],
        argument_start + elements.len() + 2,
        "{low}"
    );

    let high = check_report(&directory, &script, &["--proof-steps=100000"]);
    assert_eq!(high["status"], "ok", "{high}");
    assert_eq!(high["proofSteps"]["conditions"], conditions(1, 0, 0));
}

// 関門: 証明の上限を変えても、他の検査の停止は成功にならず、符号と主位置を保つ。
// 予算を使い切る既存の入力に、証拠が揃う場合か別の拒否まで判定できる場合を対に置く。
#[test]
fn fixed_budgets_do_not_accept_when_evidence_is_missing() {
    let directory = TestDirectory::new();
    let scope = include_str!("../desugar_export/range-sources/report-inputs/budget-exceeded.bnt");
    let scope_literal = scope.replace(
        "pattern: path, path: path",
        "pattern: \"/data/**\", path: path",
    );
    let constants = include_str!("../../testdata/types/todo178-const-budget.bnt");
    let (constants_fit, _) = constants.split_once("const c18:").unwrap();
    let constants_over = format!("{constants_fit}const c18: String = c17 + c17\n");
    let constants_fit = format!("{constants_fit}function main() -> Unit\nend function\n");
    let constants_over = format!("{constants_over}function main() -> Unit\nend function\n");
    let coverage = include_str!("../../testdata/patterns/todo195-coverage-budget.bnt");
    let (first_arm, _) = coverage.split_once(" case Flags(f192: false, ..)").unwrap();
    let uncovered =
        format!("{first_arm} end match\nend function\nfunction main() -> Unit\nend function\n");
    let nodes = doubled_aliases(13);
    let nodes_fit = format!("{nodes}type Last = List[T13]\n");
    let nodes_over = format!("{nodes}type Last = List[List[T13]]\n");
    let depth_fit = alias_chain(2, 499);
    let depth_over = alias_chain(2, 500);
    let depth_primary = format!("{}A1{}", "List[".repeat(499), "]".repeat(499));
    for (name, source, expected) in [
        ("scope", scope, Some(("E0519", "Scope.checkPathIn"))),
        ("scope-literal", &scope_literal, None),
        ("constant", &constants_over, Some(("E0435", "c17 + c17"))),
        ("constant-fits", &constants_fit, None),
        ("coverage", coverage, Some(("E0609", "flags"))),
        ("uncovered", &uncovered, Some(("E0601", "flags"))),
        ("nodes", &nodes_over, Some(("E0208", "List[T13]"))),
        ("nodes-fit", &nodes_fit, None),
        ("depth", &depth_over, Some(("E0208", &depth_primary))),
        ("depth-fit", &depth_fit, None),
    ] {
        let script = directory.write(&format!("{name}.bnt"), source);
        for steps in ["--proof-steps=1", "--proof-steps=400000"] {
            let report = check_report(&directory, &script, &[steps]);
            let diagnostics = report["diagnostics"].as_array().unwrap();
            if let Some((code, primary)) = expected {
                assert_eq!(report["status"], "checkError", "{name}: {report}");
                let [diagnostic] = diagnostics.as_slice() else {
                    panic!("{name}: {diagnostics:?}");
                };
                assert_eq!(diagnostic["code"], code, "{name}: {diagnostic}");
                let start = source.rfind(primary).unwrap();
                assert_eq!(
                    diagnostic["primary"]["start"]["offset"], start,
                    "{name}: {diagnostic}"
                );
                assert_eq!(
                    diagnostic["primary"]["end"]["offset"],
                    start + primary.len(),
                    "{name}: {diagnostic}"
                );
                if code == "E0519" {
                    let scope = &diagnostic["data"]["scope"];
                    assert_eq!(scope["reason"], "budgetExceeded", "{diagnostic}");
                    assert_eq!(scope["known"], json!([{"kind": "all"}]), "{diagnostic}");
                    assert!(
                        !scope["budget"].as_array().unwrap().is_empty(),
                        "{diagnostic}"
                    );
                }
            } else {
                assert_eq!(report["status"], "ok", "{name}: {report}");
                assert!(diagnostics.is_empty(), "{name}: {report}");
            }
        }
    }

    // 大きい本体で解析が止まっても、同じ除算の実行時検査は残る。
    for (count, items, stopped) in [(1, 1, false), (200, 600, true)] {
        let params = (0..count)
            .map(|i| format!("p{i}: Integer"))
            .collect::<Vec<_>>()
            .join(", ");
        let arguments = (0..count)
            .map(|i| format!("p{i}: 0"))
            .collect::<Vec<_>>()
            .join(", ");
        let list = std::iter::repeat_n("1", items)
            .collect::<Vec<_>>()
            .join(", ");
        let source = format!(
            "function divide({params}) -> Integer\n bind _ <- [{list}]\n return 10 div p0\nend function\nfunction main() -> Unit\n bind _ <- divide({arguments})\nend function\n"
        );
        let script = directory.write("interval.bnt", &source);
        for steps in ["--proof-steps=1", "--proof-steps=400000"] {
            let report = check_report(&directory, &script, &[steps]);
            assert_eq!(report["status"], "ok", "{report}");
            let interval = &report["intervalAnalysis"];
            assert_eq!(
                interval["bodyBudgetExceeded"],
                u64::from(stopped),
                "{interval}"
            );
            if stopped {
                assert_eq!(interval["coverage"], "some", "{interval}");
            }
            let output = command()
                .args(["run", "--diagnostics=json", steps])
                .arg(&script)
                .output()
                .unwrap();
            assert_eq!(exit_code(&output), 1, "{output:?}");
            let diagnostic: Value = serde_json::from_slice(&output.stderr).unwrap();
            assert_eq!(diagnostic["code"], "R0101", "{diagnostic}");
            let expression = "10 div p0";
            let start = source.find(expression).unwrap();
            assert_eq!(
                diagnostic["primary"]["start"]["offset"], start,
                "{diagnostic}"
            );
            assert_eq!(
                diagnostic["primary"]["end"]["offset"],
                start + expression.len(),
                "{diagnostic}"
            );
        }
    }
}

// 関門: 関数の `@proofSteps` の有無と、打ち切りで止まった葉の件数を、入口の上限と並べて示す。
// 同じ入力に指定を足しても条件の件数と量は変わらず、指定は `functions` にだけ現れる。打ち切った
// 葉は `proved` に数えず、誤りのある検査でも集計を残す。`maxUsed` は問い合わせ一つあたりの最大で
// あり、二つの問い合わせが別々の上限を使い切っても和にならない。
#[test]
fn proof_steps_report_function_limits_and_leaf_outcomes() {
    let directory = TestDirectory::new();
    let annotated = format!("@proofSteps(200000)\n{SHIFT}");
    let default_limit = json!({"value": 100000, "source": "default"});
    let mut plain_counts = None;
    for (name, source, status, counted, functions) in [
        ("plain.bnt", SHIFT, "ok", conditions(1, 0, 0), vec![]),
        (
            "annotated.bnt",
            annotated.as_str(),
            "ok",
            conditions(1, 0, 0),
            vec![("shift", 200000)],
        ),
        (
            "steps.bnt",
            STEPS,
            "checkError",
            conditions(0, 2, 0),
            vec![("limited", 1000)],
        ),
        (
            "representation.bnt",
            REPRESENTATION,
            "checkError",
            conditions(0, 0, 2),
            vec![("limited", 50000)],
        ),
        (
            "refuted.bnt",
            include_str!("../../testdata/types/refinement-e0474-known-facts-limit.bnt"),
            "checkError",
            leaf_counts(2, 1, 0, 0, 0),
            vec![],
        ),
        (
            "unproved.bnt",
            include_str!("../../testdata/types/refinement-e0474-unproved-goal.bnt"),
            "checkError",
            leaf_counts(0, 0, 1, 0, 0),
            vec![],
        ),
    ] {
        let script = directory.write(name, source);
        let value = check_report(&directory, &script, &[]);
        assert_eq!(value["status"], status, "{name}: {value}");
        let steps = &value["proofSteps"];
        assert_eq!(steps["counting"], "proof-steps-v1", "{name}");
        assert_eq!(steps["limit"], default_limit, "{name}");
        assert_eq!(steps["packages"], json!([]), "{name}");
        assert_eq!(steps["conditions"], counted, "{name}: {steps}");
        // 名前の最初の出現は宣言の名前の位置である。
        let expected_functions = functions
            .iter()
            .map(|(symbol, limit)| {
                json!({
                    "symbol": symbol,
                    "location": location(&script, source, symbol),
                    "limit": {"value": limit, "source": "function"}
                })
            })
            .collect::<Vec<_>>();
        assert_eq!(
            steps["functions"],
            json!(expected_functions),
            "{name}: {steps}"
        );
        assert_measures(&steps["measures"], true);
        let max_used = steps["maxUsed"].as_u64().unwrap();
        let work = &steps["work"];
        assert!(work.get("conditionDetails").is_none(), "{name}: {work}");
        assert!(work["queries"].as_u64().unwrap() >= counted["total"].as_u64().unwrap());
        assert!(work["maxPerCondition"].as_u64().unwrap() >= max_used);
        let selected = steps["totalUsed"].as_u64().unwrap();
        assert!(max_used <= selected && selected <= work["totalUsed"].as_u64().unwrap());
        if let Some(outcome) = match name {
            "steps.bnt" => Some("stepsExceeded"),
            "representation.bnt" => Some("representation"),
            _ => None,
        } {
            let measured = check_report_with_attempts(&directory, &script, &[], true);
            assert_eq!(measured["status"], "checkError", "{measured}");
            assert_eq!(measured["diagnostics"], value["diagnostics"]);
            let rows = measured["proofSteps"]["work"]["conditionDetails"]
                .as_array()
                .unwrap();
            for symbol in ["limited", "inherited"] {
                assert!(
                    rows.iter().any(|row| row["symbol"] == symbol
                        && row["attempts"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|query| query["outcome"] == outcome)),
                    "{symbol}: {rows:?}"
                );
            }
        }
        match name {
            // 既定の上限を使い切った葉が最大であり、関数の上限の 1000 と足し合わせない。
            "steps.bnt" => assert_eq!(max_used, 100000, "{steps}"),
            "representation.bnt" => {
                assert!((1..100000).contains(&max_used), "{name}: {steps}");
                let diagnostics = value["diagnostics"].as_array().unwrap();
                let returned = source
                    .match_indices("return y")
                    .map(|(pos, _)| pos + "return ".len());
                assert_eq!(diagnostics.len(), 2, "{value}");
                for (diagnostic, offset) in diagnostics.iter().zip(returned) {
                    assert_eq!(diagnostic["code"], "E0481", "{diagnostic}");
                    assert_eq!(
                        diagnostic["primary"]["start"]["offset"], offset,
                        "{diagnostic}"
                    );
                    assert_eq!(
                        diagnostic["primary"]["end"]["offset"],
                        offset + 1,
                        "{diagnostic}"
                    );
                }
            }
            _ => assert!((1..100000).contains(&max_used), "{name}: {steps}"),
        }
        let counts = (
            steps["conditions"].clone(),
            steps["maxUsed"].clone(),
            steps["measures"].clone(),
        );
        match name {
            "plain.bnt" => plain_counts = Some(counts),
            "annotated.bnt" => assert_eq!(Some(counts), plain_counts, "{steps}"),
            _ => {}
        }
    }

    // 使わない引数の選言と、入れ子の積に含まれる篩を分ける。同じ葉の不足と受理を
    // 対照にして、選言の数や型の深さを理由に別の打ち切りへ変えていないことを調べる。
    let alternatives = (0..=10)
        .map(|value| format!("v = {value}"))
        .collect::<Vec<_>>()
        .join(" or ");
    let source = format!(
        "function wide(unused: refinement(v: Integer) where {alternatives}, x: refinement(v: Integer) where v > 0) -> Pair[Unit, Pair[Unit, refinement(v: Integer) where v > 1]]\n  return Pair((), Pair((), x + 1))\nend function\nfunction main() -> Unit\nend function\n"
    );
    let script = directory.write("wide.bnt", &source);
    for (option, expected) in [
        ("--proof-steps=1", conditions(0, 1, 0)),
        ("--proof-steps=400000", conditions(1, 0, 0)),
    ] {
        let report = check_report(&directory, &script, &[option]);
        assert_eq!(report["proofSteps"]["conditions"], expected, "{report}");
        let expected_limit = if option == "--proof-steps=1" {
            1
        } else {
            400000
        };
        assert_eq!(
            report["proofSteps"]["limit"],
            json!({"value": expected_limit, "source": "commandLine"}),
            "{report}"
        );
        let diagnostics = report["diagnostics"].as_array().unwrap();
        if option == "--proof-steps=1" {
            let [diagnostic] = diagnostics.as_slice() else {
                panic!("{diagnostics:?}");
            };
            assert_eq!(diagnostic["code"], "E0475", "{diagnostic}");
            let start = source.find("x + 1").unwrap();
            assert_eq!(
                diagnostic["primary"]["start"]["offset"], start,
                "{diagnostic}"
            );
            assert_eq!(
                diagnostic["primary"]["end"]["offset"],
                start + "x + 1".len(),
                "{diagnostic}"
            );
        } else {
            assert!(diagnostics.is_empty(), "{diagnostics:?}");
        }
    }

    // 完成した積を流すと、拒否したのは値全体でなく入れ子の型引数になる。
    let nested = "function nested(pair: Pair[Unit, Pair[Unit, refinement(v: Integer) where 0 < v]]) -> Pair[Unit, Pair[Unit, refinement(v: Integer) where 1 < v]]\n return pair\nend function\nfunction main() -> Unit\nend function\n";
    let script = directory.write("nested.bnt", nested);
    let report = check_report(&directory, &script, &[]);
    assert_eq!(report["status"], "checkError", "{report}");
    let [diagnostic] = report["diagnostics"].as_array().unwrap().as_slice() else {
        panic!("{report}");
    };
    assert_eq!(diagnostic["code"], "E0474", "{diagnostic}");
    let start = nested.find("return pair").unwrap() + "return ".len();
    assert_eq!(diagnostic["primary"]["start"]["offset"], start);
    assert_eq!(diagnostic["primary"]["end"]["offset"], start + "pair".len());
    assert_eq!(diagnostic["helps"], json!([]), "{diagnostic}");
    assert_eq!(
        diagnostic["notes"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|note| note.as_str().unwrap().starts_with("in type argument"))
            .count(),
        2,
        "{diagnostic}"
    );

    directory.write("main.bnt", SHIFT);
    directory.write(
        "package.bnt",
        "limits\nproof-steps \"30000\"\nend limits\ndependency Kit\npath \"kit\"\nend dependency\n",
    );
    std::fs::create_dir(directory.path().join("kit")).unwrap();
    directory.write(
        "kit/package.bnt",
        "language \"0.0.15\"\npackage Library\nend package\nlimits\nproof-steps \"40000\"\nend limits\n",
    );
    directory.write(
        "kit/Helper.bnt",
        "public function bump(x: refinement(v: Integer) where v > 0) -> refinement(v: Integer) where v > 1\n return x + 1\nend function\n",
    );
    let uses_dependency =
        "import Kit.Helper\nfunction main() -> Unit\n bind _ <- Helper.bump(3)\nend function\n";
    // 同じ問い合わせで上限を書き換えて見かけだけを変えず、欄に対応する入力を分ける。
    for (label, input, option, alias, expected_limit) in [
        ("default", SHIFT, None, None, default_limit),
        (
            "function",
            "@proofSteps(200000)\nfunction fixed() -> refinement(v: Integer) where 2 < v\n return 4\nend function\nfunction main() -> Unit\nend function\n",
            None,
            None,
            json!({"value": 200000, "source": "function"}),
        ),
        (
            "commandLine",
            &source,
            Some("--proof-steps=400000"),
            None,
            json!({"value": 400000, "source": "commandLine"}),
        ),
        (
            "entryPackage",
            "function inc(x: refinement(v: Integer) where v > 1) -> refinement(v: Integer) where v > 2\n return x + 1\nend function\nfunction main() -> Unit\nend function\n",
            None,
            None,
            json!({"value": 30000, "source": "entryPackage"}),
        ),
        (
            "dependencyPackage",
            uses_dependency,
            None,
            Some("Kit"),
            json!({"value": 40000, "source": "dependencyPackage"}),
        ),
    ] {
        let path = if matches!(label, "entryPackage" | "dependencyPackage") {
            directory.write("main.bnt", input);
            std::path::PathBuf::from(".")
        } else {
            directory.write(&format!("{label}.bnt"), input)
        };
        let options = option.into_iter().collect::<Vec<_>>();
        let report = check_report_with_attempts(&directory, &path, &options, true);
        assert_eq!(report["status"], "ok", "{label}: {report}");
        let steps = &report["proofSteps"];
        let reported = match label {
            "function" => &steps["functions"][0]["limit"],
            "dependencyPackage" => &steps["packages"][0]["limit"],
            _ => &steps["limit"],
        };
        assert_eq!(reported, &expected_limit, "{label}: {steps}");
        let details = steps["work"]["conditionDetails"].as_array().unwrap();
        let queried = details
            .iter()
            .filter(|detail| {
                detail["alias"] == json!(alias)
                    && detail["attempts"]
                        .as_array()
                        .is_some_and(|row| !row.is_empty())
            })
            .collect::<Vec<_>>();
        let [detail] = queried.as_slice() else {
            panic!("{label}: {steps}");
        };
        for query in detail["attempts"].as_array().unwrap() {
            assert_eq!(query["limit"], expected_limit, "{label}: {query}");
        }
    }
}

// 関門: 報告の契約では、採った葉と捨てた問い合わせの使用数を別々に読める。
// 型検査の記録が正しくても、報告が再試行を落とす、順を入れ替える、位置を無指定時にも
// 出す、という退行は実 CLI の JSON でなければ検出できない。
#[test]
fn proof_steps_report_attempts_only_when_requested() {
    let directory = TestDirectory::new();
    let padding = (0..16)
        .map(|index| format!("unused{index}: Integer"))
        .collect::<Vec<_>>()
        .join(", ");
    let source = format!(
        "function need(n: refinement(v: Integer) where 0 < v) -> Unit
 ()
end function
function retry(b: refinement(x: Boolean) where x = true, {padding}) -> Unit
 match b with
 case true -> ()
 case false -> need(n: 0)
 end match
end function
{SHIFT}"
    );
    let script = directory.write("retry.bnt", &source);
    let plain = check_report(&directory, &script, &[]);
    let measured = check_report_with_attempts(&directory, &script, &[], true);
    let invalid = command()
        .args(["check", "--report=json"])
        .arg(&script)
        .env("BENITOITE_DEV_PROOF_ATTEMPTS", "0")
        .output()
        .unwrap();
    assert_eq!(exit_code(&invalid), 2, "{invalid:?}");
    assert!(invalid.stdout.is_empty(), "{invalid:?}");
    assert!(
        String::from_utf8(invalid.stderr)
            .unwrap()
            .contains("invalid value `0` for `BENITOITE_DEV_PROOF_ATTEMPTS`")
    );
    assert_eq!(plain["status"], "ok", "{plain}");
    assert_eq!(measured["status"], "ok", "{measured}");
    let plain_steps = &plain["proofSteps"];
    assert_eq!(plain_steps["conditions"], conditions(2, 0, 0));
    let mut steps = measured["proofSteps"].clone();
    let rows = steps["work"]
        .as_object_mut()
        .unwrap()
        .remove("conditionDetails")
        .unwrap();
    assert_eq!(&steps, plain_steps);
    let rows = rows.as_array().unwrap();
    let queried = rows
        .iter()
        .filter(|row| !row["attempts"].as_array().unwrap().is_empty())
        .collect::<Vec<_>>();
    let [retry, shift] = queried.as_slice() else {
        panic!("{rows:?}");
    };
    // 元ソースの 0 を位置として残し、関数名の位置または呼び出し先の名前に置き換えない。
    let start = source.find("n: 0").unwrap() + "n: ".len();
    assert_eq!(retry["location"]["file"], script.display().to_string());
    assert_eq!(retry["location"]["start"]["offset"], start);
    assert_eq!(retry["location"]["end"]["offset"], start + 1);
    assert_eq!(retry["symbol"], "retry");
    assert_eq!(retry.get("alias"), Some(&Value::Null));
    assert_eq!(shift["symbol"], "shift");
    let [narrowed_value, narrowed_type, full] = retry["attempts"].as_array().unwrap().as_slice()
    else {
        panic!("{retry}");
    };
    for (query, context, route, outcome) in [
        (narrowed_value, "narrowed", "value", "refuted"),
        (narrowed_type, "narrowed", "type", "refuted"),
        (full, "full", "value", "proved"),
    ] {
        assert_eq!(query["context"], context, "{query}");
        assert_eq!(query["route"], route, "{query}");
        assert_eq!(query["outcome"], outcome, "{query}");
    }
    let [shift_query] = shift["attempts"].as_array().unwrap().as_slice() else {
        panic!("{shift}");
    };
    assert_eq!(shift_query["outcome"], "proved");
    let used = |query: &Value| query["used"].as_u64().unwrap();
    let selected_total = used(full) + used(shift_query);
    let retry_total = used(narrowed_type) + used(narrowed_value) + used(full);
    assert!(retry_total > used(full));
    assert_eq!(retry["totalUsed"], retry_total);
    assert_eq!(shift["totalUsed"], used(shift_query));
    assert_eq!(steps["totalUsed"], selected_total);
    assert_eq!(steps["maxUsed"], used(full).max(used(shift_query)));
    assert_eq!(
        steps["work"],
        json!({
            "queries": 4,
            "totalUsed": retry_total + used(shift_query),
            "maxPerCondition": retry_total.max(used(shift_query))
        })
    );
    assert_eq!(
        steps["measures"]["certificateNodes"]["total"],
        full["certificateNodes"].as_u64().unwrap()
            + shift_query["certificateNodes"].as_u64().unwrap()
    );
}

// 0 件で完了した検査と、構文・名前解決で止まり会計のない検査では報告を区別する
// （設計書 06-01「Non-executing inspection report for main」）。
#[test]
fn proof_steps_reports_null_only_before_typechecking() {
    let directory = TestDirectory::new();
    for (name, source, status, diagnostic, started) in [
        ("syntax.bnt", "function main(", "checkError", "E0201", false),
        (
            "name.bnt",
            "function main() -> Unit\n unknown()\nend function\n",
            "checkError",
            "E0301",
            false,
        ),
        (
            "empty.bnt",
            "function main() -> Unit\n ()\nend function\n",
            "ok",
            "",
            true,
        ),
    ] {
        let script = directory.write(name, source);
        let value = check_report(&directory, &script, &[]);
        assert_eq!(value["status"], status, "{name}: {value}");
        if started {
            let measured = check_report_with_attempts(&directory, &script, &[], true);
            assert_eq!(
                measured["proofSteps"]["work"]["conditionDetails"],
                json!([])
            );

            assert_eq!(
                value["proofSteps"]["work"],
                json!({"queries": 0, "totalUsed": 0, "maxPerCondition": 0}),
                "{name}: {value}"
            );
            assert_eq!(value["diagnostics"], json!([]), "{name}: {value}");
            assert_eq!(
                value["proofSteps"]["conditions"],
                conditions(0, 0, 0),
                "{name}: {value}"
            );
        } else {
            assert!(
                value["diagnostics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["code"] == diagnostic),
                "{name}: {value}"
            );
            assert_eq!(
                value.get("proofSteps"),
                Some(&Value::Null),
                "{name}: {value}"
            );
            assert_eq!(
                value["targets"][0].get("proofSteps"),
                Some(&Value::Null),
                "{name}: {value}"
            );
        }
    }
}

// 関門: CLI と設定で選んだ上限を元の字面・バイト数・出どころで示す。既定と同じ値でも
// 出どころを変えず、型検査の拒否で選択済みの値を捨てない（設計書 06-01「Non-executing inspection report for main」）。
#[test]
fn limits_report_command_line_values_and_defaults() {
    let directory = TestDirectory::new();
    let script = directory.write("main.bnt", "function main() -> Unit\n  ()\nend function\n");
    let wasm = json!({
        "wasmMemory": {"value": "64MiB", "bytes": 67108864, "source": "default"},
        "wasmFuel": {"value": 10000000000_u64, "source": "default"},
        "wasmTransfer": {"value": "256MiB", "bytes": 268435456, "source": "default"}
    });
    for (options, max_call_stack) in [
        (
            vec![],
            json!({"value": "1GiB", "bytes": 1073741824, "source": "default"}),
        ),
        (
            vec!["--max-call-stack=512MiB"],
            json!({"value": "512MiB", "bytes": 536870912, "source": "commandLine"}),
        ),
        (
            vec!["--max-call-stack=1GiB"],
            json!({"value": "1GiB", "bytes": 1073741824, "source": "commandLine"}),
        ),
        (
            vec!["--max-call-stack=1048576KiB"],
            json!({"value": "1048576KiB", "bytes": 1073741824, "source": "commandLine"}),
        ),
    ] {
        let value = check_report(&directory, &script, &options);
        assert_eq!(value["status"], "ok", "{options:?}: {value}");
        let mut expected = wasm.clone();
        expected["maxCallStack"] = max_call_stack;
        assert_eq!(value["limits"], expected, "{options:?}");
    }

    directory.write(
        "package.bnt",
        "limits\nproof-steps \"1\"\nmax-call-stack \"512MiB\"\nwasm-memory \"67108864\"\nwasm-fuel \"10000000\"\nwasm-transfer \"2MiB\"\nend limits\n",
    );
    let expected = json!({
        "maxCallStack": {"value": "1048576KiB", "bytes": 1073741824, "source": "commandLine"},
        "wasmMemory": {"value": "67108864", "bytes": 67108864, "source": "entryPackage"},
        "wasmFuel": {"value": 10000000, "source": "entryPackage"},
        "wasmTransfer": {"value": "2MiB", "bytes": 2097152, "source": "entryPackage"}
    });
    for (source, status) in [
        ("function main() -> Unit\n  ()\nend function\n", "ok"),
        (STEPS, "checkError"),
    ] {
        directory.write("main.bnt", source);
        let value = check_report(
            &directory,
            std::path::Path::new("."),
            &["--max-call-stack=1048576KiB"],
        );
        assert_eq!(value["schemaVersion"], 1);
        assert_eq!(value["status"], status, "{value}");
        assert_eq!(value["executed"], false);
        assert_eq!(value["limits"], expected, "{status}");
    }
}

// 関門: 依存のパッケージの関数の義務を、そのパッケージの件数に数えて入口の件数に混ぜず、
// 依存の関数の `@proofSteps` にパッケージの名前と別名を添える。設定の値は関数属性で
// 上書きされる前の上限として別に示す（設計書 02-05「Decision limits and steps accounting」）。
// パッケージと関数の名前が同じでも、宣言順によらず別名で関数と件数を結び付けられることを
// 実際の報告で確かめる（設計書 06-01「Non-executing inspection report for main」）。
#[test]
fn dependency_packages_report_their_conditions_and_function_limits() {
    let directory = TestDirectory::new();
    let helper = "@proofSteps(5000)\npublic function bump(x: refinement(v: Integer) where v > 0) -> refinement(v: Integer) where v > 1\n  return x + 1\nend function\n";
    let other = "@proofSteps(6000)\npublic function bump() -> Unit\nend function\n";
    for (path, source, limits) in [
        (
            "deps/first",
            helper,
            "limits\nproof-steps \"20000\"\nend limits\n",
        ),
        ("deps/second", other, ""),
    ] {
        std::fs::create_dir_all(directory.path().join(path)).unwrap();
        directory.write(
            &format!("{path}/package.bnt"),
            &format!("language \"0.0.15\"\npackage Kit\nend package\n{limits}"),
        );
        directory.write(&format!("{path}/Helper.bnt"), source);
    }
    directory.write(
        "main.bnt",
        "import First.Helper as FirstHelper\nimport Second.Helper as SecondHelper\nfunction main() -> Unit\n  bind _ <- FirstHelper.bump(3)\n  SecondHelper.bump()\nend function\n",
    );
    let first = "dependency First\n    path \"deps/first\"\nend dependency\n";
    let second = "dependency Second\n    path \"deps/second\"\nend dependency\n";
    for declarations in [[first, second], [second, first]] {
        directory.write("package.bnt", &declarations.concat());
        let value = check_report_with_attempts(&directory, directory.path(), &[], true);
        assert_eq!(value["status"], "ok", "{value}");
        assert_eq!(value["schemaVersion"], 1);
        let steps = &value["proofSteps"];
        let default_limit = json!({"value": 100000, "source": "default"});
        assert_eq!(steps["limit"], default_limit);
        // 入口の引数 3 の義務だけを入口に数える。
        assert_eq!(steps["conditions"], conditions(1, 0, 0), "{steps}");
        let packages = steps["packages"].as_array().unwrap();
        assert_eq!(packages.len(), 2, "{steps}");
        for (alias, proved, limit) in [
            (
                "First",
                1,
                json!({"value": 20000, "source": "dependencyPackage"}),
            ),
            ("Second", 0, default_limit.clone()),
        ] {
            let expected = json!({
                "package": "Kit", "alias": alias, "limit": limit,
                "conditions": conditions(proved, 0, 0)
            });
            let package = packages.iter().find(|package| package["alias"] == alias);
            assert_eq!(package, Some(&expected), "{steps}");
        }
        let functions = steps["functions"].as_array().unwrap();
        assert_eq!(functions.len(), 2, "{steps}");
        for (alias, path, source, limit) in [
            ("First", "deps/first/Helper.bnt", helper, 5000),
            ("Second", "deps/second/Helper.bnt", other, 6000),
        ] {
            let expected = json!({
                "symbol": "bump", "package": "Kit", "alias": alias,
                "location": location(&directory.path().join(path), source, "bump"),
                "limit": {"value": limit, "source": "function"}
            });
            let function = functions.iter().find(|function| function["alias"] == alias);
            assert_eq!(function, Some(&expected), "{steps}");
        }
        let query_rows = steps["work"]["conditionDetails"].as_array().unwrap();
        assert!(query_rows.iter().any(|row| {
            row["alias"] == "First"
                && row["symbol"] == "bump"
                && row["location"]["file"]
                    == directory
                        .path()
                        .join("deps/first/Helper.bnt")
                        .display()
                        .to_string()
                && row["attempts"][0]["limit"] == json!({"value":5000,"source":"function"})
        }));
        assert!(query_rows.iter().any(|row| row["alias"].is_null()
            && row["symbol"] == "main"
            && row["attempts"][0]["limit"] == default_limit));
        assert_measures(&steps["measures"], true);
    }
}

fn method_source(unit_attribute: &str, string_attribute: &str) -> String {
    let signature = |tag: &str| {
        format!(
            "function measure(x: refinement(v: Integer) where 0 < v, tag: {tag}) -> refinement(v: Integer) where 1 < v"
        )
    };
    format!(
        "trait Measure[T]\n  {}\nend trait\n\
         implement Measure[Unit]\n{unit_attribute}  {}\n    return x + 1\n  end function\nend implement\n\
         implement Measure[String]\n{string_attribute}  {}\n    return x + 1\n  end function\nend implement\n",
        signature("T"),
        signature("Unit"),
        signature("String")
    )
}

fn location_key(location: &Value) -> (&str, u64, u64) {
    (
        location["file"].as_str().unwrap(),
        location["start"]["offset"].as_u64().unwrap(),
        location["end"]["offset"].as_u64().unwrap(),
    )
}

fn rows_at<'a>(
    rows: &'a [Value],
    path: &std::path::Path,
    start: usize,
    len: usize,
) -> Vec<&'a Value> {
    let key = (
        path.to_str().unwrap(),
        start.try_into().unwrap(),
        (start + len).try_into().unwrap(),
    );
    rows.iter()
        .filter(|row| location_key(&row["location"]) == key)
        .collect()
}

fn sort_function_rows(rows: &mut Value) {
    rows.as_array_mut()
        .unwrap()
        .sort_unstable_by(|left, right| {
            location_key(&left["location"]).cmp(&location_key(&right["location"]))
        });
}

fn assert_same_proof_steps(actual: &Value, expected: &Value) {
    let mut actual = actual.clone();
    sort_function_rows(&mut actual["functions"]);
    assert_eq!(&actual, expected);
}

// 関門: 上限を使い切った実装メソッドを拒み、上限を変えられる位置として整数の
// リテラルを指す。継承した上限のゴールデンではこの副位置を検査できない
// （設計書 02-05「Diagnostic codes for refinement checking」）。
#[test]
fn implementation_method_limit_exhaustion_points_to_the_integer() {
    let directory = TestDirectory::new();
    let source =
        method_source("  @proofSteps(1u64)\n", "") + "function main() -> Unit\nend function\n";
    let path = directory.write("main.bnt", &source);
    let report = check_report(&directory, &path, &[]);
    assert_eq!(report["status"], "checkError", "{}", report["proofSteps"]);
    let [diagnostic] = report["diagnostics"].as_array().unwrap().as_slice() else {
        panic!("{report}");
    };
    assert_eq!(diagnostic["code"], "E0475");
    assert_eq!(diagnostic["primary"], location(&path, &source, "x + 1"));
    let mut integer = location(&path, &source, "1u64");
    integer["label"] = json!("the limit comes from `@proofSteps` here");
    assert_eq!(diagnostic["secondary"], json!([integer]));
    assert_eq!(report["proofSteps"]["conditions"], conditions(1, 1, 0));
    assert!(
        diagnostic["helps"].as_array().unwrap().contains(&json!({
            "message": "raise the limit with `@proofSteps(n)`", "edits": []
        })),
        "{diagnostic}"
    );
}

// 篩の同じ葉に上限ちょうどと一手超過を作り、上限の選択が表示だけで終わらないことを確かめる
// （設計書 02-05「Decision limits and steps accounting」）。
#[test]
fn method_proof_steps_accept_at_the_limit_and_stop_one_step_over() {
    let owned = include_str!("../fixtures/method-proof-steps/method-proof-steps-owned.bnt");
    let dep = include_str!("../fixtures/method-proof-steps/method-proof-steps-project/dep/Lib.bnt");
    for (original, in_dependency) in [(owned, false), (dep, true)] {
        let (high, _) = method_limit_attempt(original, in_dependency, Some(100_000));
        let [attempt] = high["attempts"].as_array().unwrap().as_slice() else {
            panic!("{high}");
        };
        assert_eq!(attempt["outcome"], "proved");
        let used = attempt["used"].as_u64().unwrap();
        let below = used.checked_sub(1).unwrap();
        assert!(below > 1_000 && used < 100_000, "{attempt}");
        for (attribute, value, source, accepted) in [
            (Some(used), used, "function", true),
            (Some(below), below, "function", false),
        ] {
            assert_method_limit(original, in_dependency, attribute, value, source, accepted);
        }
        if in_dependency {
            assert_method_limit(original, true, None, 1_000, "dependencyPackage", false);
        }
    }
}

fn method_limit_attempt(
    original: &str,
    in_dependency: bool,
    attribute: Option<u64>,
) -> (Value, (Value, String, usize)) {
    let attribute = attribute.map_or_else(String::new, |limit| format!("  @proofSteps({limit})\n"));
    let source_text = original.replacen("  @proofSteps(9000)\n", &attribute, 1);
    let directory = TestDirectory::new();
    let (entry, file) = if in_dependency {
        std::fs::create_dir(directory.path().join("dep")).unwrap();
        directory.write(
            "package.bnt",
            include_str!("../fixtures/method-proof-steps/method-proof-steps-project/package.bnt"),
        );
        directory.write(
            "main.bnt",
            include_str!("../fixtures/method-proof-steps/method-proof-steps-project/main.bnt"),
        );
        directory.write(
            "dep/package.bnt",
            include_str!(
                "../fixtures/method-proof-steps/method-proof-steps-project/dep/package.bnt"
            ),
        );
        (
            directory.path().to_owned(),
            directory.write("dep/Lib.bnt", &source_text),
        )
    } else {
        let file = directory.write("main.bnt", &source_text);
        (file.clone(), file)
    };
    let report = check_report_with_attempts(&directory, &entry, &[], true);
    let details = report["proofSteps"]["work"]["conditionDetails"]
        .as_array()
        .unwrap();
    let expression = source_text.find("x + 1").unwrap();
    let rows = rows_at(details, &file, expression, "x + 1".len());
    let [row] = rows.as_slice() else {
        panic!("{report}");
    };
    assert_eq!(row["symbol"], "measure");
    assert_eq!(
        row["alias"],
        if in_dependency {
            json!("Dep")
        } else {
            Value::Null
        }
    );
    (
        (*row).clone(),
        (report, file.to_str().unwrap().to_owned(), expression),
    )
}

fn assert_method_limit(
    original: &str,
    in_dependency: bool,
    attribute: Option<u64>,
    value: u64,
    source: &str,
    accepted: bool,
) {
    let (row, (report, file, expression)) =
        method_limit_attempt(original, in_dependency, attribute);
    let [attempt] = row["attempts"].as_array().unwrap().as_slice() else {
        panic!("{row}");
    };
    assert_eq!(attempt["limit"], json!({"value":value,"source":source}));
    assert_eq!(attempt["used"], value);
    let diagnostics = report["diagnostics"].as_array().unwrap();
    if accepted {
        assert_eq!(report["status"], "ok", "{report}");
        assert_eq!(attempt["outcome"], "proved");
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    } else {
        assert_eq!(report["status"], "checkError", "{report}");
        assert_eq!(attempt["outcome"], "stepsExceeded");
        let [diagnostic] = diagnostics.as_slice() else {
            panic!("{report}");
        };
        assert_eq!(diagnostic["code"], "E0475");
        assert_eq!(
            location_key(&diagnostic["primary"]),
            (
                file.as_str(),
                expression.try_into().unwrap(),
                (expression + "x + 1".len()).try_into().unwrap()
            )
        );
    }
}

// 関門: 同名の実装メソッドの報告を宣言名の位置で区別し、その本体の葉が表示と同じ上限を
// 使うことを確かめる。既存の関数の対照には実装メソッドの束縛と各 CLI 入口の接続がない
// （設計書 02-05「Decision limits and steps accounting」、06-01「Non-executing inspection report for main」）。
#[test]
fn implementation_method_limits_reach_queries_and_cli_reports() {
    let directory = TestDirectory::new();
    let entry = directory.path();
    let dependencies = "dependency Fixed\n  path \"fixed\"\nend dependency\n\
                        dependency Free\n  path \"free\"\nend dependency\n";
    let sample = "public function sample() -> Unit\n  bind _ <- Measure.measure(x: 1, tag: ())\n  bind _ <- Measure.measure(x: 1, tag: \"x\")\n  ()\nend function\n";
    let main = "function main() -> Unit\n  sample()\n  FixedLib.sample()\n  FreeLib.sample()\nend function\n";
    let mut sources = Vec::new();
    for (name, package, options, unit_attribute) in [
        (
            "fixed",
            "Kit",
            "limits\nproof-steps \"23000\"\nend limits\n",
            "  @proofSteps(10_000)\n",
        ),
        ("free", "Kit", "", ""),
    ] {
        std::fs::create_dir(entry.join(name)).unwrap();
        directory.write(
            &format!("{name}/package.bnt"),
            &format!(
                "language \"{}\"\npackage {package}\nend package\n{options}",
                env!("CARGO_PKG_VERSION")
            ),
        );
        let source = format!("{}{sample}", method_source(unit_attribute, ""));
        let path = directory.write(&format!("{name}/Lib.bnt"), &source);
        sources.push((path, source));
    }
    let [(fixed_path, fixed), (free_path, free)] = sources.as_slice() else {
        panic!("expected two dependency sources");
    };

    let selected = |value, source: &str| json!({"value": value, "source": source});
    let default = selected(100_000, "default");
    let cli = selected(31_000, "commandLine");
    let config = selected(17_000, "entryPackage");
    let dependency = selected(23_000, "dependencyPackage");
    let unit = selected(9_000, "function");
    let string = selected(12_000, "function");
    let fixed_unit = selected(10_000, "function");
    for (settings, options, string_attribute, entry_limit, free_limit) in [
        (
            true,
            &["--proof-steps=31000"][..],
            "  @proofSteps(12_000)\n",
            &cli,
            &cli,
        ),
        (true, &["--proof-steps=31000"][..], "", &cli, &cli),
        (true, &[][..], "", &config, &default),
        (false, &[][..], "", &default, &default),
    ] {
        let limits = if settings {
            "limits\nproof-steps \"17000\"\nend limits\n"
        } else {
            ""
        };
        directory.write("package.bnt", &format!("{dependencies}{limits}"));
        let source = format!(
            "import Fixed.Lib as FixedLib\nimport Free.Lib as FreeLib\n{}\n@proofSteps(11_000)\nfunction decorated() -> Unit\nend function\n{sample}{main}",
            method_source("  @proofSteps(9_000u64)\n", string_attribute)
        );
        let script = directory.write("main.bnt", &source);
        let measured = check_report_with_attempts(&directory, entry, options, true);
        assert_eq!(measured["schemaVersion"], 1);
        assert_eq!(measured["kind"], "checkReport");
        assert_eq!(measured["status"], "ok", "{}", measured["diagnostics"]);
        let mut proof = measured["proofSteps"].clone();
        assert_eq!(&proof["limit"], entry_limit);
        let packages = proof["packages"].as_array().unwrap();
        assert_eq!(packages.len(), 2, "{packages:?}");
        for (alias, limit) in [("Fixed", &dependency), ("Free", free_limit)] {
            let package = packages
                .iter()
                .find(|package| package["alias"] == alias)
                .unwrap();
            assert_eq!(package["package"], "Kit");
            assert_eq!(&package["limit"], limit);
        }
        let details = proof["work"]
            .as_object_mut()
            .unwrap()
            .remove("conditionDetails")
            .unwrap();
        let details = details.as_array().unwrap();
        let functions = proof["functions"].as_array().unwrap();
        let mut expected_rows = 1;
        for (path, body, alias, unit_limit, string_limit, caller_limit) in [
            (
                &script,
                &source,
                None,
                &unit,
                if string_attribute.is_empty() {
                    entry_limit
                } else {
                    &string
                },
                entry_limit,
            ),
            (
                fixed_path,
                fixed,
                Some("Fixed"),
                &fixed_unit,
                &dependency,
                &dependency,
            ),
            (
                free_path,
                free,
                Some("Free"),
                free_limit,
                free_limit,
                free_limit,
            ),
        ] {
            for (tag, limit) in [("Unit", unit_limit), ("String", string_limit)] {
                let implementation = body.find(&format!("implement Measure[{tag}]")).unwrap();
                let name = implementation
                    + body[implementation..].find("function measure(").unwrap()
                    + "function ".len();
                let obligation = name + body[name..].find("x + 1").unwrap();
                let rows = rows_at(details, path, obligation, "x + 1".len());
                let [row] = rows.as_slice() else {
                    panic!("{path:?} {tag}: {rows:?}");
                };
                assert_eq!(row["symbol"], "measure");
                assert_eq!(row["alias"], json!(alias));
                let attempts = row["attempts"].as_array().unwrap();
                assert!(!attempts.is_empty(), "{row}");
                for attempt in attempts {
                    assert_eq!(&attempt["limit"], limit, "{path:?} {tag}: {attempt}");
                }
                let rows = rows_at(functions, path, name, "measure".len());
                if limit["source"] == "function" {
                    expected_rows += 1;
                    let [row] = rows.as_slice() else {
                        panic!("{path:?} {tag}: {rows:?}");
                    };
                    assert_eq!(row["symbol"], "measure");
                    assert_eq!(&row["limit"], limit);
                    assert_eq!(row.get("alias"), alias.map(Value::from).as_ref());
                    assert_eq!(row.get("package"), alias.map(|_| json!("Kit")).as_ref());
                } else {
                    assert!(rows.is_empty(), "{path:?} {tag}: {rows:?}");
                }
            }
            let argument = body.find("measure(x: 1, tag: ()").unwrap() + "measure(x: ".len();
            let rows = rows_at(details, path, argument, "1".len());
            let [row] = rows.as_slice() else {
                panic!("{path:?} sample: {rows:?}");
            };
            assert_eq!(row["symbol"], "sample");
            let [attempt] = row["attempts"].as_array().unwrap().as_slice() else {
                panic!("{row}");
            };
            assert_eq!(&attempt["limit"], caller_limit, "{path:?} sample");
        }
        assert_eq!(functions.len(), expected_rows, "{functions:?}");
        let decorated = json!({
            "symbol": "decorated",
            "location": location(&script, &source, "decorated"),
            "limit": selected(11_000, "function")
        });
        assert!(functions.contains(&decorated), "{functions:?}");

        // `test --check` の対象と実行前の確認も、通常の報告と同じ位置・値を返す。
        sort_function_rows(&mut proof["functions"]);
        let output = command()
            .args(["test", "--check", "--report=json"])
            .args(options)
            .arg(entry)
            .output()
            .unwrap();
        assert_eq!(exit_code(&output), 0, "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        let test: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(test["schemaVersion"], 1);
        assert_eq!(test["kind"], "testCheckReport");
        let [target] = test["targets"].as_array().unwrap().as_slice() else {
            panic!("{test}");
        };
        assert_same_proof_steps(&target["proofSteps"], &proof);

        for format in ["json", "text"] {
            let output = command()
                .arg("run")
                .arg(format!("--preflight={format}"))
                .args(options)
                .arg(entry)
                .output()
                .unwrap();
            assert_eq!(exit_code(&output), 0, "{output:?}");
            assert!(output.stdout.is_empty(), "{output:?}");
            if format == "json" {
                let preflight: Value = serde_json::from_slice(&output.stderr).unwrap();
                assert_eq!(preflight["schemaVersion"], 1);
                assert_eq!(preflight["kind"], "runPreflight");
                assert_same_proof_steps(&preflight["proofSteps"], &proof);
            } else {
                let text = std::str::from_utf8(&output.stderr).unwrap();
                let functions = text
                    .split_once("\nProof steps:\n")
                    .unwrap()
                    .1
                    .lines()
                    .find_map(|line| line.strip_prefix("  functions: "))
                    .unwrap();
                let mut functions = serde_json::from_str::<Value>(functions).unwrap();
                sort_function_rows(&mut functions);
                assert_eq!(functions, proof["functions"]);
            }
        }
    }
}

// 関門: `dataEq` を含まない照会の使用数が、基準の版の値と一致する。
// 探索の改善は `dataEq` のある照会にだけ使い、無い照会は基準の順序と数えを保つ
// （設計書 02-05「Implication decision procedure」）。ここに固定する値は、
// 基準の版の実行ファイルで測った最大使用数である。
#[test]
fn data_eq_free_queries_keep_baseline_proof_steps() {
    let directory = TestDirectory::new();
    let cases: [(&str, &str, &[&str], u64); 7] = [
        (
            "known-facts-limit.bnt",
            include_str!("../../testdata/types/refinement-e0474-known-facts-limit.bnt"),
            &["E0474"],
            37581,
        ),
        (
            "literal-display.bnt",
            include_str!("../../testdata/types/refinement-e0474-literal-display.bnt"),
            &["E0474", "E0474", "E0474", "E0474", "E0474", "E0474"],
            47948,
        ),
        (
            "counterexample-show.bnt",
            include_str!("../../testdata/types/refinement-e0474-counterexample-show.bnt"),
            &[
                "E0474", "E0474", "E0474", "E0474", "E0474", "E0474", "E0474",
            ],
            68071,
        ),
        (
            "unproved-goal.bnt",
            include_str!("../../testdata/types/refinement-e0474-unproved-goal.bnt"),
            &["E0474"],
            9052,
        ),
        (
            "unproved-premise.bnt",
            include_str!("../../testdata/types/refinement-e0474-unproved-premise.bnt"),
            &["E0474"],
            13923,
        ),
        (
            "coefficient-representation.bnt",
            include_str!("../../testdata/types/refinement-e0481-coefficient-representation.bnt"),
            &["E0481", "E0481"],
            6203,
        ),
        // 署名に篩も依存も無い呼び出しへ構成子の値を渡す形。束縛の関係も義務も作らない。
        (
            "constructor-argument-free.bnt",
            "record Box\n  value: Integer\nend record\n\nfunction f(b: Box) -> Integer\n  return Box.value(b)\nend function\n\nfunction g(n: Integer) -> Integer\n  return f(b: Box(value: n))\nend function\n\nfunction main() -> Unit\n  bind _ <- g(n: 5)\n  return ()\nend function\n",
            &[],
            0,
        ),
    ];
    for (name, source, codes, expected_used) in cases {
        let script = directory.write(name, source);
        let value = check_report(&directory, &script, &[]);
        let actual_codes: Vec<&str> = value["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|diagnostic| diagnostic["code"].as_str().unwrap())
            .collect();
        assert_eq!(actual_codes, codes, "{name}: {value}");
        assert_eq!(
            value["proofSteps"]["maxUsed"].as_u64(),
            Some(expected_used),
            "{name}: {value}"
        );
    }
    // 欄の射影だけを含む照会（`dataEq` の原子を持たない）も、義務ごとの使用数を
    // 固定する。改善した契機の収集は `dataEq` のある照会にだけ使う
    // （設計書 02-05「Implication decision procedure」）。ただし list の欄の
    // 取り出しの関係に `obsEq list` の原子を強めたため、その関係を前提に持つ
    // `size` と `either` の二つの照会は基準の歩数から変わる。`either` は枝の
    // 事実も持つ（設計書 02-05「Decision limits and steps accounting」の範囲）。
    let field_projection_cases = [
        (
            "field-projection-list.bnt",
            "record R\n  items: List[Integer]\n  name: String\n  n: refinement(v: Integer) where 0 < v\nend record\nfunction size(r: R) -> refinement(v: Integer) where 0 <= v\n  return List.length(R.items(r))\nend function\nfunction size2(r: R, s: R) -> refinement(v: Integer) where 0 <= v\n  return List.length(R.items(r)) + List.length(R.items(s))\nend function\nfunction nameLen(r: R) -> refinement(v: Integer) where 0 <= v\n  return String.byteLength(R.name(r))\nend function\nfunction pos(r: R, s: R) -> refinement(v: Integer) where 1 < v\n  return R.n(r) + R.n(s)\nend function\nfunction either(r: R, k: refinement(v: Integer) where v < 0 or 5 < v) -> refinement(v: Integer) where 0 <= v\n  if k < 0 then\n    return List.length(R.items(r))\n  else\n    return k + List.length(R.items(r))\n  end if\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            vec![
                ("either", "type", "proved", 10470),
                ("either", "type", "proved", 31904),
                ("nameLen", "type", "proved", 6904),
                ("pos", "type", "unproved", 3491),
                ("size", "type", "proved", 5102),
                ("size2", "type", "stepsExceeded", 100000),
                // 候補の推論の照会。候補の集め先を四つ（囲む関数の署名、本体の注釈、
                // 呼ぶ関数の引数の型、構成子の引数の型）に絞ったため、`size2` の
                // `List.length` の呼出しの型引数に推論を試す候補の照会は、残りの候補を
                // 持たない二つの照会（各 5391 歩）だけになり、最後の通常の照会の歩数は
                // 変わらない。
                ("size2", "type", "unproved", 5391),
                ("size2", "type", "unproved", 5391),
            ],
        ),
        (
            "field-projection-window.bnt",
            "record Span\n  low: Integer\n  high: Integer\nend record\ntype Window = refinement(s: Span) where Span.low(s) <= Span.high(s)\nfunction widen(s: Window, d: refinement(v: Integer) where 0 <= v) -> Window\n  return Span(low: Span.low(s) - d, high: Span.high(s) + d)\nend function\nfunction shift(s: Window, d: Integer) -> refinement(v: Integer) where v <= 0\n  return Span.low(s) - Span.high(s)\nend function\nfunction bad(s: Window, d: Integer) -> refinement(v: Integer) where v < 0\n  return Span.low(s) - Span.high(s)\nend function\nfunction main() -> Unit\n  ()\nend function\n",
            vec![
                ("bad", "type", "unproved", 5154),
                ("shift", "type", "proved", 16257),
                ("widen", "type", "unproved", 1712),
            ],
        ),
    ];
    for (name, source, expected) in field_projection_cases {
        let script = directory.write(name, source);
        let value = check_report_with_attempts(&directory, &script, &[], true);
        let mut actual: Vec<(String, String, String, u64)> = Vec::new();
        for condition in value["proofSteps"]["work"]["conditionDetails"]
            .as_array()
            .unwrap()
        {
            for attempt in condition["attempts"].as_array().unwrap() {
                actual.push((
                    condition["symbol"].as_str().unwrap().to_owned(),
                    attempt["route"].as_str().unwrap().to_owned(),
                    attempt["outcome"].as_str().unwrap().to_owned(),
                    attempt["used"].as_u64().unwrap(),
                ));
            }
        }
        actual.sort();
        let mut expected: Vec<(String, String, String, u64)> = expected
            .into_iter()
            .map(|(symbol, route, outcome, used)| {
                (
                    symbol.to_owned(),
                    route.to_owned(),
                    outcome.to_owned(),
                    used,
                )
            })
            .collect();
        expected.sort();
        assert_eq!(actual, expected, "{name}: {value}");
    }
}

#[test]
fn exhausted_candidate_join_queries_stop_before_zero_limit_attempts() {
    let directory = TestDirectory::new();
    for limit in [50, 120] {
        let mut needs = String::new();
        for index in 0..6 {
            needs.push_str(&format!(
                "function need{index}(n: refinement(v: Integer) where {index} < v) -> Unit\n  ()\nend function\n"
            ));
        }
        let calls: String = (0..6).map(|i| format!("  need{i}(n: y)\n")).collect();
        let source = format!(
            "{needs}@proofSteps({limit})\nfunction f(c: Boolean, p: refinement(v: Integer) where 0 < v and v < 100, q: refinement(v: Integer) where 3 < v and v < 90) -> Unit\n  bind y <- if c then p + 0 else q + 0 end if\n{calls}end function\nfunction main() -> Unit\n  ()\nend function\n"
        );
        let script = directory.write(&format!("candidate-{limit}.bnt"), &source);
        let report = check_report_with_attempts(&directory, &script, &[], true);
        assert_eq!(report["status"], "checkError", "{report}");
        let zero = report["proofSteps"]["work"]["conditionDetails"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|row| row["attempts"].as_array().unwrap())
            .filter(|attempt| {
                attempt.get("candidateQuery") == Some(&json!(true))
                    && attempt["limit"]["value"] == json!(0)
            })
            .count();
        assert_eq!(zero, 0, "{limit}: {report}");
    }
}
