//! 関門: ディレクトリを指定した `test` の入口が根の下のモジュールを取り込んだとき、
//! 診断・検査報告・表明・修正案の表示のパスを、入口のディレクトリではなく根からの
//! 実際のパスにする（設計書 02-02「Sources and file IDs」、06-01「Specifying directories
//! (first release)」）。単一ファイルとプロジェクトの入口の表示は変えない。
//! 入口ごとの検査の重複（同じモジュールの診断が入口の数だけ出る）は除かない。

use std::fs;

use serde_json::Value;

use super::{TestDirectory, command, exit_code};

const TYPE_ERROR_MODULE: &str =
    "public function value() -> Integer\n  return \"text\"\nend function\n";
const IMPORTING_ENTRY: &str =
    "import Lib.M\nfunction main() -> Unit\n  bind _ <- M.value()\nend function\n";

fn json_lines(text: &str) -> Vec<Value> {
    text.lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn create(directory: &TestDirectory, name: &str) {
    fs::create_dir_all(directory.path().join(name)).unwrap();
}

fn assert_every_location_is(diagnostic: &Value, expected: &str) {
    let mut locations = vec![&diagnostic["primary"]];
    locations.extend(diagnostic["secondary"].as_array().unwrap().iter());
    for help in diagnostic["helps"].as_array().unwrap() {
        for edit in help["edits"].as_array().unwrap() {
            locations.push(edit);
        }
    }
    for location in locations {
        assert_eq!(location["file"], expected, "{diagnostic}");
    }
}

// 同じモジュールを入口自身と入口 A/X.bnt の import の両方が読み込む。診断と報告が
// 入口のディレクトリ `./A/` を接頭辞にすると、存在しない `./A/Lib/M.bnt` になる。
#[test]
fn directory_entries_display_root_modules_from_the_root() {
    let directory = TestDirectory::new();
    create(&directory, "proj/A");
    create(&directory, "proj/Lib");
    directory.write("proj/A/X.bnt", IMPORTING_ENTRY);
    directory.write("proj/Lib/M.bnt", TYPE_ERROR_MODULE);
    let proj = directory.path().join("proj");

    let checked = command()
        .current_dir(&proj)
        .args(["test", "--check", "--diagnostics=json", "."])
        .output()
        .unwrap();
    assert_eq!(exit_code(&checked), 2, "{checked:?}");
    assert!(checked.stdout.is_empty(), "{checked:?}");
    let stderr = String::from_utf8(checked.stderr).unwrap();
    assert!(!stderr.contains("./A/Lib/M.bnt"), "{stderr}");
    let diagnostics = json_lines(&stderr);
    let type_errors: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic["code"] == "E0401")
        .collect();
    // 入口 A/X.bnt と入口 Lib/M.bnt の二つが、同じモジュールの誤りを一度ずつ報告する。
    assert_eq!(type_errors.len(), 2, "{stderr}");
    for diagnostic in &type_errors {
        assert_every_location_is(diagnostic, "./Lib/M.bnt");
    }
    for diagnostic in &diagnostics {
        let file = diagnostic["primary"]["file"].as_str().unwrap_or("");
        assert!(matches!(file, "./A/X.bnt" | "./Lib/M.bnt"), "{diagnostic}");
    }

    let reported = command()
        .current_dir(&proj)
        .args(["test", "--check", "--report=json", "."])
        .output()
        .unwrap();
    assert_eq!(exit_code(&reported), 2, "{reported:?}");
    assert!(reported.stderr.is_empty(), "{reported:?}");
    let report: Value = serde_json::from_slice(&reported.stdout).unwrap();
    let sources = report["sources"].as_array().unwrap();
    let user_paths: Vec<_> = sources
        .iter()
        .filter(|source| source["kind"] == "user")
        .map(|source| source["displayPath"].as_str().unwrap())
        .collect();
    assert!(!user_paths.contains(&"./A/Lib/M.bnt"), "{report}");
    for path in &user_paths {
        assert!(matches!(*path, "./A/X.bnt" | "./Lib/M.bnt"), "{report}");
    }
    assert_eq!(
        user_paths
            .iter()
            .filter(|path| **path == "./Lib/M.bnt")
            .count(),
        2,
        "{report}"
    );
}

#[test]
fn test_run_reports_a_failure_in_a_root_module_at_its_real_path() {
    let directory = TestDirectory::new();
    create(&directory, "proj/A");
    create(&directory, "proj/Lib");
    directory.write(
        "proj/A/X.bnt",
        "import Lib.H\n@test(\"t\")\nfunction t() -> Unit uses Assert.Check\n  H.check()\nend function\n",
    );
    directory.write(
        "proj/Lib/H.bnt",
        "public function check() -> Unit uses Assert.Check\n  Assert.equal(actual: 1, expected: 2)\nend function\n",
    );
    let proj = directory.path().join("proj");

    let output = command()
        .current_dir(&proj)
        .args(["test", "--diagnostics=json", "."])
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 1, "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("./A/Lib/H.bnt"), "{stdout}");
    let results = json_lines(&stdout);
    let failed: Vec<_> = results
        .iter()
        .filter(|result| result["kind"] == "test" && result["outcome"] == "failed")
        .collect();
    assert_eq!(failed.len(), 1, "{stdout}");
    assert_eq!(failed[0]["file"], "./A/X.bnt", "{stdout}");
    assert_eq!(
        failed[0]["failure"]["primary"]["file"], "./Lib/H.bnt",
        "{stdout}"
    );
}

// E0329 の修正案は宣言のあるモジュールのファイルを指す。入口の下のモジュールでも
// `edits[].file` を根からの実際のパスにする（設計書 02-10「JSON format」）。
#[test]
fn suggested_edits_in_root_modules_use_the_real_path() {
    let directory = TestDirectory::new();
    create(&directory, "proj/A");
    create(&directory, "proj/Lib");
    directory.write(
        "proj/A/X.bnt",
        "import Lib.M\npublic function use() -> Unit\nend function\n",
    );
    directory.write(
        "proj/Lib/M.bnt",
        "data Hidden\n  H\nend data\npublic function f(value: Hidden) -> Unit\nend function\n",
    );
    let proj = directory.path().join("proj");

    let output = command()
        .current_dir(&proj)
        .args(["test", "--check", "--diagnostics=json", "."])
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 2, "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!stderr.contains("./A/Lib/M.bnt"), "{stderr}");
    let diagnostics = json_lines(&stderr);
    let visibility: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic["code"] == "E0329")
        .collect();
    assert_eq!(visibility.len(), 2, "{stderr}");
    for diagnostic in &visibility {
        assert_every_location_is(diagnostic, "./Lib/M.bnt");
        let edits = diagnostic["helps"][0]["edits"].as_array().unwrap();
        assert_eq!(edits.len(), 1, "{diagnostic}");
        assert_eq!(edits[0]["file"], "./Lib/M.bnt", "{diagnostic}");
    }
}

// 単一ファイルの入口は親を根とし、プロジェクトの入口は指定のディレクトリを根とする。
// どちらも表示の接頭辞は今までどおり根の表示名になる。
#[test]
fn single_file_and_project_entries_keep_their_display_paths() {
    let directory = TestDirectory::new();
    create(&directory, "single/A/Lib");
    directory.write("single/A/X.bnt", IMPORTING_ENTRY);
    directory.write("single/A/Lib/M.bnt", TYPE_ERROR_MODULE);
    let single = directory.path().join("single");

    let output = command()
        .current_dir(&single)
        .args(["check", "--diagnostics=json", "A/X.bnt"])
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 2, "{output:?}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    let diagnostics = json_lines(&stderr);
    let type_error = diagnostics
        .iter()
        .find(|diagnostic| diagnostic["code"] == "E0401")
        .unwrap();
    assert_eq!(type_error["primary"]["file"], "A/Lib/M.bnt", "{stderr}");

    create(&directory, "project/proj/Lib");
    directory.write(
        "project/proj/main.bnt",
        "import Lib.M\nfunction main() -> Unit\n  bind _ <- M.value()\nend function\n",
    );
    directory.write("project/proj/Lib/M.bnt", TYPE_ERROR_MODULE);
    let project = directory.path().join("project");

    let output = command()
        .current_dir(&project)
        .args(["check", "--diagnostics=json", "proj"])
        .output()
        .unwrap();
    assert_eq!(exit_code(&output), 2, "{output:?}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    let diagnostics = json_lines(&stderr);
    let type_error = diagnostics
        .iter()
        .find(|diagnostic| diagnostic["code"] == "E0401")
        .unwrap();
    assert_eq!(type_error["primary"]["file"], "proj/Lib/M.bnt", "{stderr}");
}
