//! 関門: 検査のプロファイル（設計書 06-01「Check profile」、02-05「Check profiling」）。入口と依存の本体（篩型の
//! 定数を含む）の歩数の和が同じ検査の報告の `proofSteps` と等しいこと、段の名前と順、付けても付けなくても検査の
//! 報告と診断が同じであることを、実 CLI で確かめる。時間の値は確かめない。

use super::run_profile::CHECK_STAGES;
use super::{TestDirectory, command, exit_code};
use serde_json::{Value, json};
use std::path::Path;

// 入口は篩型の定数二つと篩型の関数を持ち、依存のパッケージの篩型の関数を呼ぶ。
const MAIN: &str = "import Kit.Helper\nconst base: refinement(v: Integer) where 10 < v end refinement = 20\nconst positive: refinement(v: Integer) where 0 < v and 1 < v and 2 < v end refinement = base\nfunction shift(x: refinement(v: Integer) where v > 0) -> refinement(v: Integer) where v > 1\n  return x + 1\nend function\nfunction main() -> Unit\n  bind _ <- Helper.bump(positive)\n  bind _ <- shift(base)\nend function\n";
// 篩の義務が証明できない入口（E0474）。
const BROKEN: &str = "function shrink(x: refinement(v: Integer) where v > 0) -> refinement(v: Integer) where v > 1\n  return x\nend function\nfunction main() -> Unit\n  bind _ <- shrink(3)\nend function\n";

fn project() -> TestDirectory {
    let directory = TestDirectory::new();
    directory.write(
        "package.bnt",
        "dependency Kit\npath \"kit\"\nend dependency\n",
    );
    std::fs::create_dir(directory.path().join("kit")).unwrap();
    directory.write(
        "kit/package.bnt",
        "language \"0.0.15\"\npackage Library\nend package\n",
    );
    directory.write(
        "kit/Helper.bnt",
        "public function bump(x: refinement(v: Integer) where v > 0) -> refinement(v: Integer) where v > 1\n return x + 1\nend function\n",
    );
    directory.write("main.bnt", MAIN);
    directory
}

// パッケージの外の一つのファイルの入口。
fn script(name: &str, text: &str) -> TestDirectory {
    let directory = TestDirectory::new();
    directory.write(name, text);
    directory
}

fn check_in(directory: &Path, args: &[&str]) -> std::process::Output {
    command()
        .current_dir(directory)
        .arg("check")
        .args(args)
        .output()
        .unwrap()
}

fn read(directory: &Path, name: &str) -> Value {
    let bytes = std::fs::read(directory.join(name)).unwrap();
    assert_eq!(bytes.last(), Some(&b'\n'));
    serde_json::from_slice(&bytes).unwrap()
}

fn names<'a>(rows: &'a Value, field: &str) -> Vec<&'a str> {
    rows.as_array()
        .unwrap()
        .iter()
        .map(|row| row[field].as_str().unwrap())
        .collect()
}

// 欄と型と並びを確かめ、利用者と依存の本体（`library` が偽）の採った歩数と全ての問い合わせの歩数の和を返す。
fn assert_shape(profile: &Value, context: &str) -> (u64, u64) {
    assert_eq!(profile["schemaVersion"], 1, "{context}");
    assert_eq!(profile["kind"], "checkProfile", "{context}");
    assert!(profile["producer"].is_object(), "{context}");
    assert!(profile["totals"]["wall"].is_u64(), "{context}");
    let source_ids: Vec<&str> = names(&profile["sources"], "id");
    let bodies = profile["bodies"].as_array().unwrap();
    let mut adopted = 0;
    let mut work = 0;
    let mut previous: Option<u64> = None;
    for body in bodies {
        assert!(body["symbol"].is_string(), "{context}: {body}");
        assert!(
            ["function", "method", "constant"].contains(&body["kind"].as_str().unwrap()),
            "{context}: {body}"
        );
        assert!(
            body["source"].is_null() || source_ids.contains(&body["source"].as_str().unwrap()),
            "{context}: {body}"
        );
        assert_eq!(body["source"].is_null(), body["line"].is_null(), "{body}");
        let time = body["time"].as_u64().unwrap();
        // 時間の降順。
        assert!(previous.is_none_or(|p| p >= time), "{context}: {body}");
        previous = Some(time);
        let steps = &body["steps"];
        assert_eq!(steps["counting"], "proof-steps-v1", "{context}: {body}");
        let leaves = body["leaves"].as_u64().unwrap();
        let used = steps["adopted"].as_u64().unwrap();
        let max = steps["maxPerLeaf"].as_u64().unwrap();
        assert!(
            max <= used && (leaves > 0 || used == 0),
            "{context}: {body}"
        );
        if !body["library"].as_bool().unwrap() {
            adopted += used;
            work += steps["work"].as_u64().unwrap();
        }
    }
    let leaves = profile["topLeaves"].as_array().unwrap();
    assert!(leaves.len() <= 20, "{context}");
    for pair in leaves.windows(2) {
        assert!(pair[0]["steps"].as_u64() >= pair[1]["steps"].as_u64());
    }
    for leaf in leaves {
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
        assert!(leaf["limit"].is_u64() && leaf["line"].is_u64(), "{leaf}");
    }
    (adopted, work)
}

fn row<'a>(profile: &'a Value, symbol: &str) -> &'a Value {
    profile["bodies"]
        .as_array()
        .unwrap()
        .iter()
        .find(|body| body["symbol"] == symbol)
        .unwrap_or_else(|| panic!("{symbol}: {profile}"))
}

#[test]
fn check_profile_steps_sum_to_the_inspection_report_and_stages_are_in_order() {
    let directory = project();
    let output = check_in(
        directory.path(),
        &["--report=json", "--profiler-output=c.json", "."],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["status"], "ok", "{report}");
    let profile = read(directory.path(), "c.json");
    let (adopted, work) = assert_shape(&profile, "main");
    assert_eq!(
        profile["end"],
        json!({"kind": "completed", "exitStatus": 0})
    );
    let steps = &report["proofSteps"];
    assert!(steps["totalUsed"].as_u64().unwrap() > 0, "{steps}");
    assert_eq!(json!(adopted), steps["totalUsed"], "{profile}");
    assert_eq!(json!(work), steps["work"]["totalUsed"], "{profile}");
    assert_eq!(names(&profile["stages"], "name"), CHECK_STAGES);
    // ソースは検査の報告と同じ識別子と順。
    assert_eq!(
        names(&profile["sources"], "id"),
        names(&report["sources"], "sourceId")
    );
    // 篩型の定数は `constant` の行で、その初期化式の歩数を持つ。依存の本体は `library` が偽。
    for constant in ["base", "positive"] {
        let body = row(&profile, constant);
        assert_eq!(body["kind"], "constant", "{body}");
        assert_eq!(body["library"], false, "{body}");
    }
    assert!(row(&profile, "positive")["leaves"].as_u64().unwrap() > 0);
    let bump = row(&profile, "bump");
    assert_eq!(
        (&bump["kind"], &bump["library"]),
        (&json!("function"), &json!(false))
    );
    assert!(bump["steps"]["adopted"].as_u64().unwrap() > 0, "{bump}");
    assert_eq!(row(&profile, "shift")["line"], 4);
    // 採った葉の一番上は、本体の行の歩数の最大のどれかである。
    let top = &profile["topLeaves"][0];
    let max = profile["bodies"]
        .as_array()
        .unwrap()
        .iter()
        .map(|body| body["steps"]["maxPerLeaf"].as_u64().unwrap())
        .max();
    assert_eq!(top["steps"].as_u64(), max, "{profile}");
}

#[test]
fn profiling_changes_neither_check_reports_nor_diagnostics() {
    for (directory, script, status, exit) in [
        (project(), ".", "completed", 0),
        (
            self::script("broken.bnt", BROKEN),
            "broken.bnt",
            "checkError",
            2,
        ),
    ] {
        // 検査の報告は、付けても付けなくても同じ。
        let plain = check_in(directory.path(), &["--report=json", script]);
        let profiled = check_in(
            directory.path(),
            &["--report=json", "--profiler-output=r.json", script],
        );
        assert_eq!(exit_code(&plain), exit, "{plain:?}");
        assert_eq!(exit_code(&profiled), exit, "{profiled:?}");
        assert_eq!(plain.stdout, profiled.stdout, "{script}");
        assert_eq!(plain.stderr, profiled.stderr, "{script}");
        let report: Value = serde_json::from_slice(&plain.stdout).unwrap();
        let profile = read(directory.path(), "r.json");
        let (adopted, work) = assert_shape(&profile, script);
        assert_eq!(
            profile["end"],
            json!({"kind": status, "exitStatus": exit}),
            "{script}"
        );
        // 誤りのある検査でも、型検査まで進めば歩数は報告と同じ。
        assert_eq!(
            json!(adopted),
            report["proofSteps"]["totalUsed"],
            "{script}"
        );
        assert_eq!(
            json!(work),
            report["proofSteps"]["work"]["totalUsed"],
            "{script}"
        );
        // 文字の診断も同じ。
        let plain = check_in(directory.path(), &[script]);
        let profiled = check_in(directory.path(), &["--profiler-output=t.json", script]);
        assert_eq!(exit_code(&plain), exit, "{plain:?}");
        assert_eq!(
            (exit_code(&profiled), &plain.stdout, &plain.stderr),
            (exit, &profiled.stdout, &profiled.stderr),
            "{script}"
        );
        let profile = read(directory.path(), "t.json");
        assert_shape(&profile, script);
        assert_eq!(names(&profile["stages"], "name"), CHECK_STAGES, "{script}");
        assert_eq!(profile["end"]["kind"], status, "{script}");
    }
    // 読み込みで止まった検査は、走った段だけを持ち、本体の行は無い。
    let directory = script("unparsable.bnt", "function main( -> Unit\nend function\n");
    let output = check_in(
        directory.path(),
        &["--profiler-output=u.json", "unparsable.bnt"],
    );
    assert_eq!(exit_code(&output), 2, "{output:?}");
    let profile = read(directory.path(), "u.json");
    assert_shape(&profile, "unparsable");
    assert_eq!(names(&profile["stages"], "name"), ["load"]);
    assert_eq!(profile["bodies"], json!([]));
    assert_eq!(
        profile["end"],
        json!({"kind": "checkError", "exitStatus": 2})
    );
}

#[test]
fn a_run_profile_has_the_check_and_compile_stages_before_execute() {
    let directory = project();
    let output = command()
        .current_dir(directory.path())
        .args(["run", "--profiler-output=p.json", "."])
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 0, "{output:?}");
    let profile = read(directory.path(), "p.json");
    let mut expected = CHECK_STAGES.to_vec();
    expected.extend(["desugar", "codegen", "execute"]);
    assert_eq!(names(&profile["stages"], "name"), expected);
    assert!(
        profile["stages"]
            .as_array()
            .unwrap()
            .iter()
            .all(|stage| stage["time"].is_u64())
    );
}

// 篩型を持つ標準ライブラリの関数（`List.map`・`List.filter`）と、篩型の利用者の関数を呼ぶ入口。
const STANDARD: &str = "\
function main() -> Unit
  bind xs <- List.map(xs: [1, 2, 3], f: lambda(value: Integer) -> Integer
    return value + 1
  end lambda)
  bind ys <- List.filter(xs: xs, p: lambda(value: Integer) -> Boolean
    return value > 2
  end lambda)
  bind _ <- shift(3)
  return ()
end function
function shift(x: refinement(v: Integer) where v > 0) -> refinement(v: Integer) where v > 1
  return x + 1
end function
";

// 関門: 利用者の本体から届く標準ライブラリの本体は検査され、`library` が真の行を持つ。行の源は `sources` の
// `kind` が `prelude` のソースで、`library` が偽の行の歩数の和だけが検査の報告の `proofSteps` と等しい。標準
// ライブラリの本体も篩の義務を判定する（設計書 02-05「Constraint solving」）ので、`library` が真の行は実際の
// 葉と歩数を持ち、`topLeaves` は利用者の本体の葉だけを持つ（設計書 06-01「Check profile」）。
#[test]
fn reached_standard_library_bodies_have_library_rows_with_their_leaves() {
    let directory = script("main.bnt", STANDARD);
    let output = check_in(
        directory.path(),
        &["--report=json", "--profiler-output=c.json", "main.bnt"],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let profile = read(directory.path(), "c.json");
    let (adopted, work) = assert_shape(&profile, "standard");
    assert_eq!(json!(adopted), report["proofSteps"]["totalUsed"]);
    assert_eq!(json!(work), report["proofSteps"]["work"]["totalUsed"]);
    assert!(adopted > 0, "{profile}");
    let kinds: std::collections::HashMap<&str, &str> = profile["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|source| {
            (
                source["id"].as_str().unwrap(),
                source["kind"].as_str().unwrap(),
            )
        })
        .collect();
    let mut library: Vec<&str> = Vec::new();
    let mut library_leaves = 0;
    let mut library_adopted = 0;
    let mut library_work = 0;
    for body in profile["bodies"].as_array().unwrap() {
        let kind = kinds[body["source"].as_str().unwrap()];
        assert_eq!(
            body["library"].as_bool().unwrap(),
            kind == "prelude",
            "{body}"
        );
        if body["library"] == true {
            library.push(body["symbol"].as_str().unwrap());
            assert_eq!(body["kind"], "function", "{body}");
            library_leaves += body["leaves"].as_u64().unwrap();
            library_adopted += body["steps"]["adopted"].as_u64().unwrap();
            library_work += body["steps"]["work"].as_u64().unwrap();
        }
    }
    library.sort_unstable();
    assert_eq!(library, ["filter", "filterFrom", "map", "mapFrom"]);
    // `mapFrom`・`filterFrom` は結果の長さの篩の義務を持ち、その判定の仕事も行に数える。
    assert!(
        library_leaves > 0 && library_adopted > 0 && library_work > 0,
        "{profile}"
    );
    assert!(row(&profile, "shift")["steps"]["adopted"].as_u64().unwrap() > 0);
    let leaves = profile["topLeaves"].as_array().unwrap();
    assert!(!leaves.is_empty(), "{profile}");
    for leaf in leaves {
        assert_eq!(kinds[leaf["source"].as_str().unwrap()], "user", "{leaf}");
    }
}

// 実装の中の関数（メソッド）が篩型の関数を呼ぶ入口。
const METHOD: &str = "\
function positive(x: refinement(v: Integer) where v > 0) -> Integer
  return x
end function
trait Probe[T]
  function probe(tag: T) -> Integer
end trait
implement Probe[Unit]
  function probe(tag: Unit) -> Integer
    return positive(3)
  end function
end implement
function main() -> Unit
  bind _ <- Probe.probe(tag: ())
end function
";

// 関門: 実装の中の関数の本体は `kind` が `method` の行で、その行の位置は実装の中の関数の定義の行であり、その本体の
// 義務の歩数を持つ。その歩数も検査の報告の `proofSteps` の和に入る（設計書 06-01「Check profile」の `bodies`、
// 02-05「Check profiling」）。
#[test]
fn implementation_methods_have_method_rows_with_their_steps() {
    let directory = script("main.bnt", METHOD);
    let output = check_in(
        directory.path(),
        &["--report=json", "--profiler-output=c.json", "main.bnt"],
    );
    assert_eq!(exit_code(&output), 0, "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let profile = read(directory.path(), "c.json");
    super::profile_fields::assert_check_profile_fields(&profile, &report["producer"], "method");
    let (adopted, work) = assert_shape(&profile, "method");
    assert_eq!(json!(adopted), report["proofSteps"]["totalUsed"]);
    assert_eq!(json!(work), report["proofSteps"]["work"]["totalUsed"]);
    let methods: Vec<&Value> = profile["bodies"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|body| body["kind"] == "method")
        .collect();
    assert_eq!(methods.len(), 1, "{profile}");
    let method = methods[0];
    assert_eq!(
        (&method["symbol"], &method["library"], &method["line"]),
        (&json!("probe"), &json!(false), &json!(8)),
        "{method}"
    );
    assert!(method["leaves"].as_u64().unwrap() > 0, "{method}");
    assert!(method["steps"]["adopted"].as_u64().unwrap() > 0, "{method}");
    assert_eq!(row(&profile, "positive")["kind"], "function");
    assert!(
        profile["topLeaves"]
            .as_array()
            .unwrap()
            .iter()
            .any(|leaf| leaf["symbol"] == "probe" && leaf["line"] == 9),
        "{profile}"
    );
}

// 関門: 合流の候補の述語で型検査を繰り返す本体（`y` の合流が最初の検査で `needPos` の義務を満たさず、候補の
// 述語 `0 < v` で検査し直す）も、一つの本体の行を持ち、段の名前は一度ずつ現れる。捨てた最初の検査の問い合わせ
// は `work` にだけ数え、採った歩数には数えない。同じ本体に型の注釈を付けて繰り返しを無くすと、二つは等しい
// （設計書 06-01「Check profile」の `bodies` と段の名前、02-05「Candidate predicate inference for type arguments
// and lambda parameters」）。
#[test]
fn bodies_checked_again_with_candidate_predicates_keep_one_row() {
    let text = "function needPos(n: refinement(v: Integer) where 0 < v) -> Unit\n  return ()\nend function\nfunction pick(c: Boolean) -> Integer\n  bind y <- if c then 1 else 2 end if\n  needPos(n: y)\n  return y\nend function\nfunction main() -> Unit\n  bind _ <- pick(true)\nend function\n";
    let annotated = text.replace(
        "bind y <- ",
        "bind y: refinement(v: Integer) where 0 < v <- ",
    );
    for (source, retried) in [(text.to_string(), true), (annotated, false)] {
        let directory = script("main.bnt", &source);
        let output = check_in(
            directory.path(),
            &["--report=json", "--profiler-output=c.json", "main.bnt"],
        );
        assert_eq!(exit_code(&output), 0, "{output:?}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["status"], "ok", "{report}");
        let profile = read(directory.path(), "c.json");
        let (adopted, work) = assert_shape(&profile, "pick");
        assert_eq!(json!(adopted), report["proofSteps"]["totalUsed"]);
        assert_eq!(json!(work), report["proofSteps"]["work"]["totalUsed"]);
        let stages = names(&profile["stages"], "name");
        let mut unique = stages.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), stages.len(), "{profile}");
        let mut symbols: Vec<&str> = profile["bodies"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|body| body["library"] == false)
            .map(|body| body["symbol"].as_str().unwrap())
            .collect();
        symbols.sort_unstable();
        assert_eq!(symbols, ["main", "needPos", "pick"], "{profile}");
        let steps = &row(&profile, "pick")["steps"];
        let (used, all) = (
            steps["adopted"].as_u64().unwrap(),
            steps["work"].as_u64().unwrap(),
        );
        assert!(used > 0, "{profile}");
        if retried {
            assert!(all > used, "{profile}");
        } else {
            assert_eq!(all, used, "{profile}");
        }
    }
}
