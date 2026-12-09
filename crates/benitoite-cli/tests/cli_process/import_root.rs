//! 関門: `--root=<dir>` を付けた `check`・`test --check`・`run`・実行する `test` が、一つのファイルを
//! 指定した根の下のプロジェクトの入口として扱い、根の `package.bnt` と根の下のモジュールを読む
//! （設計書 06-01「Specifying directories (first release)」「Options」、02-02「Sources and file IDs」）。
//! 入口の表示は根に書いた文字列から作り、取り込んだモジュールと同じ接頭辞にする。根の外のファイル、
//! 下位のパッケージの中のファイル、ディレクトリ、`package.bnt`、根でない値は使い方の誤りにする。

use std::fs;
use std::path::Path;

use serde_json::Value;

use benitoite_cli::cli::text as cli_text;

use super::{TestDirectory, command, exit_code};

const TYPE_ERROR_MODULE: &str =
    "public function value() -> Integer\n  return \"text\"\nend function\n";
const ROOT_MODULE: &str = "public function text() -> String\n  return \"root\"\nend function\n";
const IMPORTING_ENTRY: &str =
    "import Lib.M\nfunction main() -> Unit\n  bind _ <- M.value()\nend function\n";

fn create(directory: &TestDirectory, name: &str) {
    fs::create_dir_all(directory.path().join(name)).unwrap();
}

fn json_lines(text: &str) -> Vec<Value> {
    text.lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn usage_output(output: &std::process::Output, detail: &str) {
    assert_eq!(exit_code(output), 2, "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let expected = format!("error: {detail}\n{}\n", cli_text::SEE_HELP);
    assert_eq!(stderr, expected, "{output:?}");
}

fn type_error_project(directory: &TestDirectory) {
    create(directory, "proj/A");
    create(directory, "proj/Lib");
    directory.write("proj/A/X.bnt", IMPORTING_ENTRY);
    directory.write("proj/Lib/M.bnt", TYPE_ERROR_MODULE);
}

#[test]
fn root_makes_a_single_file_a_project_entry() {
    let directory = TestDirectory::new();
    type_error_project(&directory);
    let proj = directory.path().join("proj");

    let checked = command()
        .current_dir(&proj)
        .args([
            "test",
            "--check",
            "--diagnostics=json",
            "--root=.",
            "A/X.bnt",
        ])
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
    assert_eq!(type_errors.len(), 1, "{stderr}");
    assert_eq!(type_errors[0]["primary"]["file"], "./Lib/M.bnt", "{stderr}");
    assert_eq!(
        type_errors[0]["secondary"][0]["file"], "./Lib/M.bnt",
        "{stderr}"
    );
    assert_eq!(
        diagnostics
            .iter()
            .map(|diagnostic| diagnostic["primary"]["file"].as_str().unwrap_or(""))
            .collect::<Vec<_>>(),
        ["./Lib/M.bnt"],
        "{stderr}"
    );

    // 根を指定しない単一ファイルの入口は、今どおり親を根として `Lib.M` を見つけない。
    let single = command()
        .current_dir(&proj)
        .args(["check", "--diagnostics=json", "A/X.bnt"])
        .output()
        .unwrap();
    assert_eq!(exit_code(&single), 2, "{single:?}");
    assert!(single.stdout.is_empty(), "{single:?}");
    let diagnostics = json_lines(&String::from_utf8(single.stderr).unwrap());
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert_eq!(diagnostics[0]["code"], "E0318");
}

#[test]
fn root_target_reports_project_entry_form() {
    let directory = TestDirectory::new();
    type_error_project(&directory);
    let proj = directory.path().join("proj");

    for arguments in [
        vec!["test", "--check", "--report=json", "--root=.", "A/X.bnt"],
        vec!["check", "--report=json", "--root=.", "A/X.bnt"],
    ] {
        let mode = arguments[0];
        let output = command()
            .current_dir(&proj)
            .args(&arguments)
            .output()
            .unwrap();
        assert_eq!(exit_code(&output), 2, "{mode}: {output:?}");
        assert!(output.stderr.is_empty(), "{mode}: {output:?}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        let target = &report["targets"][0];
        assert_eq!(target["entry"], "./A/X.bnt", "{mode}: {report}");
        assert_eq!(target["root"], ".", "{mode}: {report}");
        assert_eq!(target["entryForm"], "project", "{mode}: {report}");
        assert_eq!(target["rootSource"], "projectRoot", "{mode}: {report}");
        let user_paths: Vec<_> = report["sources"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|source| source["kind"] == "user")
            .map(|source| source["displayPath"].as_str().unwrap())
            .collect();
        assert_eq!(user_paths, ["./A/X.bnt", "./Lib/M.bnt"], "{mode}: {report}");
    }
}

#[test]
fn root_run_and_test_load_modules_under_the_root() {
    let directory = TestDirectory::new();
    create(&directory, "proj/A");
    create(&directory, "proj/Lib");
    directory.write("proj/Lib/M.bnt", ROOT_MODULE);
    directory.write(
        "proj/A/X.bnt",
        "import Benitoite.Unofficial.IO.Console\nimport Lib.M\n\
         function main() -> Unit uses Console.Write\n  Console.writeLine(M.text())\nend function\n\n\
         @test(\"root module\")\nfunction checks_root() -> Unit uses Assert.Check\n  \
         Assert.equal(actual: M.text(), expected: \"root\")\nend function\n",
    );
    create(&directory, "proj/B");
    directory.write(
        "proj/B/Y.bnt",
        "import Lib.M\n@test(\"second root module\")\nfunction checks_root() -> Unit uses Assert.Check\n  \
         Assert.equal(actual: M.text(), expected: \"root\")\nend function\n",
    );
    let proj = directory.path().join("proj");

    let run = command()
        .current_dir(&proj)
        .args(["run", "--root=.", "A/X.bnt"])
        .output()
        .unwrap();
    assert_eq!(exit_code(&run), 0, "{run:?}");
    assert_eq!(run.stdout, b"root\n", "{run:?}");
    assert!(run.stderr.is_empty(), "{run:?}");

    let tested = command()
        .current_dir(&proj)
        .args(["test", "--root=.", "A/X.bnt"])
        .output()
        .unwrap();
    assert_eq!(exit_code(&tested), 0, "{tested:?}");
    assert!(
        tested
            .stdout
            .ends_with(b"test result: ok. 1 passed; 0 failed\n"),
        "{tested:?}"
    );
    assert!(tested.stderr.is_empty(), "{tested:?}");

    // `test` は複数のファイルを受けるので、どれも同じ根の入口にする。
    let both = command()
        .current_dir(&proj)
        .args(["test", "--root=.", "A/X.bnt", "B/Y.bnt"])
        .output()
        .unwrap();
    assert_eq!(exit_code(&both), 0, "{both:?}");
    assert!(
        both.stdout
            .ends_with(b"test result: ok. 2 passed; 0 failed\n"),
        "{both:?}"
    );
    assert!(both.stderr.is_empty(), "{both:?}");
}

#[test]
fn root_reads_the_project_settings_file() {
    let directory = TestDirectory::new();
    create(&directory, "proj/A");
    directory.write("proj/package.bnt", "language \"99.0.0\"\n");
    directory.write("proj/A/X.bnt", "function main() -> Unit\nend function\n");
    let proj = directory.path().join("proj");

    let checked = command()
        .current_dir(&proj)
        .args([
            "test",
            "--check",
            "--diagnostics=json",
            "--root=.",
            "A/X.bnt",
        ])
        .output()
        .unwrap();
    assert_eq!(exit_code(&checked), 2, "{checked:?}");
    assert!(checked.stdout.is_empty(), "{checked:?}");
    let diagnostics = json_lines(&String::from_utf8(checked.stderr).unwrap());
    let settings: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic["code"] == "E0907")
        .collect();
    assert_eq!(settings.len(), 1, "{diagnostics:?}");
    assert_eq!(settings[0]["primary"]["file"], "./package.bnt");

    // 根を指定しない単一ファイルの入口は、隣の設定ファイルを読まない。
    let single = command()
        .current_dir(&proj)
        .args(["check", "A/X.bnt"])
        .output()
        .unwrap();
    assert_eq!(exit_code(&single), 0, "{single:?}");
    assert!(single.stderr.is_empty(), "{single:?}");
}

#[test]
fn root_rejects_usage_errors() {
    let directory = TestDirectory::new();
    type_error_project(&directory);
    create(&directory, "proj/deps/textkit");
    directory.write("proj/deps/textkit/package.bnt", "language \"0.0.15\"\n");
    directory.write(
        "proj/deps/textkit/Slug.bnt",
        "function main() -> Unit\nend function\n",
    );
    create(&directory, "other");
    directory.write("other/X.bnt", "function main() -> Unit\nend function\n");
    directory.write("proj/package.bnt", "language \"0.0.15\"\n");
    let proj = directory.path().join("proj");

    let outside = command()
        .current_dir(directory.path())
        .args(["check", "--root=proj", "other/X.bnt"])
        .output()
        .unwrap();
    usage_output(
        &outside,
        &cli_text::ENTRY_OUTSIDE_ROOT
            .replace("{path}", "other/X.bnt")
            .replace("{root}", "proj"),
    );

    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("../other/X.bnt", proj.join("Link.bnt")).unwrap();
        let linked = command()
            .current_dir(&proj)
            .args(["check", "--root=.", "Link.bnt"])
            .output()
            .unwrap();
        usage_output(
            &linked,
            &cli_text::ENTRY_OUTSIDE_ROOT
                .replace("{path}", "Link.bnt")
                .replace("{root}", "."),
        );
    }

    let nested = command()
        .current_dir(&proj)
        .args(["check", "--root=.", "deps/textkit/Slug.bnt"])
        .output()
        .unwrap();
    usage_output(
        &nested,
        &cli_text::ENTRY_IN_PACKAGE
            .replace("{path}", "deps/textkit/Slug.bnt")
            .replace("{package}", "./deps/textkit/package.bnt"),
    );

    // 存在しないファイルでも、字面で根の外を指すものは読み込みの誤りでなく根の外の誤りにする。
    let missing_outside = command()
        .current_dir(&proj)
        .args(["check", "--root=.", "../missing.bnt"])
        .output()
        .unwrap();
    usage_output(
        &missing_outside,
        &cli_text::ENTRY_OUTSIDE_ROOT
            .replace("{path}", "../missing.bnt")
            .replace("{root}", "."),
    );

    // `run` も同じ入口の選択を通る。
    let run_outside = command()
        .current_dir(directory.path())
        .args(["run", "--root=proj", "other/X.bnt"])
        .output()
        .unwrap();
    usage_output(
        &run_outside,
        &cli_text::ENTRY_OUTSIDE_ROOT
            .replace("{path}", "other/X.bnt")
            .replace("{root}", "proj"),
    );

    let settings = command()
        .current_dir(&proj)
        .args(["check", "--root=.", "package.bnt"])
        .output()
        .unwrap();
    usage_output(
        &settings,
        &cli_text::CONFIG_ENTRY_WITH_ROOT.replace("{path}", "package.bnt"),
    );

    let with_directory = command()
        .current_dir(&proj)
        .args(["check", "--root=.", "A"])
        .output()
        .unwrap();
    usage_output(
        &with_directory,
        &cli_text::ROOT_WITH_DIRECTORY.replace("{path}", "A"),
    );

    let duplicate = command()
        .current_dir(&proj)
        .args(["check", "--root=.", "--root=.", "A/X.bnt"])
        .output()
        .unwrap();
    usage_output(
        &duplicate,
        &cli_text::DUPLICATE_OPTION.replace("{name}", "--root"),
    );

    let empty = command()
        .current_dir(&proj)
        .args(["check", "--root=", "A/X.bnt"])
        .output()
        .unwrap();
    usage_output(
        &empty,
        &cli_text::BAD_VALUE
            .replace("{name}", "--root")
            .replace("{value}", ""),
    );

    let not_directory = command()
        .current_dir(&proj)
        .args(["check", "--root=A/X.bnt", "A/X.bnt"])
        .output()
        .unwrap();
    usage_output(
        &not_directory,
        &cli_text::ROOT_NOT_DIRECTORY.replace("{value}", "A/X.bnt"),
    );

    // 報告モードでも、根の指定の使い方の誤りは usageError の報告に収める。
    let reported = command()
        .current_dir(directory.path())
        .args([
            "test",
            "--check",
            "--report=json",
            "--root=proj",
            "other/X.bnt",
        ])
        .output()
        .unwrap();
    assert_eq!(exit_code(&reported), 2, "{reported:?}");
    assert!(reported.stderr.is_empty(), "{reported:?}");
    let report: Value = serde_json::from_slice(&reported.stdout).unwrap();
    assert_eq!(report["kind"], "testCheckReport");
    assert_eq!(report["status"], "usageError");
    assert_eq!(
        report["diagnostics"][0]["message"],
        cli_text::ENTRY_OUTSIDE_ROOT
            .replace("{path}", "other/X.bnt")
            .replace("{root}", "proj")
    );
}

#[test]
fn root_and_entry_spellings_share_one_display_path() {
    let directory = TestDirectory::new();
    type_error_project(&directory);
    let proj = directory.path().join("proj");

    let absolute_proj = proj.display().to_string();
    let absolute_entry = proj.join("A/X.bnt").display().to_string();
    let absolute_expected = format!("{absolute_proj}/A/X.bnt");
    let cases: Vec<(&Path, &str, &str, &str)> = vec![
        (proj.as_path(), ".", "A/X.bnt", "./A/X.bnt"),
        (proj.as_path(), ".", "./A/X.bnt", "./A/X.bnt"),
        (proj.as_path(), "./", "A/X.bnt", "./A/X.bnt"),
        (proj.as_path(), "./", "./A/X.bnt", "./A/X.bnt"),
        (directory.path(), "proj", "proj/A/X.bnt", "proj/A/X.bnt"),
        (directory.path(), "proj", "./proj/A/X.bnt", "proj/A/X.bnt"),
        (directory.path(), "proj/", "proj/A/X.bnt", "proj/A/X.bnt"),
        (directory.path(), "proj/", "./proj/A/X.bnt", "proj/A/X.bnt"),
        // 根の字面の重なった区切りと途中の `.` は落とす。
        (proj.as_path(), "./.", "A/X.bnt", "./A/X.bnt"),
        (directory.path(), "proj//", "proj//A/X.bnt", "proj/A/X.bnt"),
        (directory.path(), "proj/.", "proj/./A/X.bnt", "proj/A/X.bnt"),
        // 根と入口の一方だけが絶対パスなら、リンクを解いたパスで根からのパスを求める。
        (proj.as_path(), ".", absolute_entry.as_str(), "./A/X.bnt"),
        (
            proj.as_path(),
            absolute_proj.as_str(),
            "A/X.bnt",
            absolute_expected.as_str(),
        ),
        (
            directory.path(),
            absolute_proj.as_str(),
            absolute_entry.as_str(),
            absolute_expected.as_str(),
        ),
    ];
    for (current, root, entry, expected) in cases {
        let output = command()
            .current_dir(current)
            .args([
                "test",
                "--check",
                "--report=json",
                &format!("--root={root}"),
                entry,
            ])
            .output()
            .unwrap();
        assert_eq!(exit_code(&output), 2, "{root} {entry}: {output:?}");
        assert!(output.stderr.is_empty(), "{root} {entry}: {output:?}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        let target = &report["targets"][0];
        assert_eq!(target["entry"], expected, "{root} {entry}: {report}");
        assert_eq!(target["root"], root, "{root} {entry}: {report}");
        let mut user_paths: Vec<_> = report["sources"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|source| source["kind"] == "user")
            .map(|source| source["displayPath"].as_str().unwrap())
            .collect();
        user_paths.sort_unstable();
        let module = Path::new(expected)
            .parent()
            .and_then(Path::parent)
            .map(|parent| parent.join("Lib/M.bnt").display().to_string())
            .unwrap();
        assert_eq!(
            user_paths,
            [expected, module.as_str()],
            "{root} {entry}: {report}"
        );
    }
}
