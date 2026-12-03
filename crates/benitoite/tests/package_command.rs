//! パッケージの CLI の出力・終了状態・書き換えの結果（設計書 06-01「`package` command line」、06-09「`benitoite package`」）。
// 関門: 実際のファイルとプロセスで命令の契約を確かめる。既存の fmt の検査は依存の検証を扱わない。
// 固定のハッシュは sha256sum と同じ要約を Python の hashlib で独立して計算した。
// テストの失敗は panic で表す（AGENTS.md「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};
const CONFIG: &str = "language \"0.0.14\"\n\npackage Words\nend package\n";
const MAIN: &str = "function main() -> Unit\n  ()\nend function\n";
const READ: &str = "import Benitoite.Unofficial.IO.File\n\npublic function read() -> Unit uses File.Read\n  ()\nend function\n";
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"));
        fs::create_dir_all(root).unwrap();
        // 同時に始まったテストの時刻が同じでも、作成済みのディレクトリを共有しない。
        for attempt in 0..100 {
            let path = root.join(format!(
                "package-command-{}-{stamp}-{attempt}",
                std::process::id()
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create test directory: {error}"),
            }
        }
        panic!("cannot find an unused test directory")
    }
    fn write(&self, path: &str, source: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }
    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.join(path)).unwrap()
    }
    fn command(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_benitoite"))
            .current_dir(&self.0)
            .env_remove("BENITOITE_DEV_PANIC")
            .env_remove("BENITOITE_DEV_IO_MODE")
            .args(args)
            .output()
            .unwrap()
    }
    fn package(&self, args: &[&str]) -> Output {
        let mut full = vec!["package"];
        full.extend(args);
        self.command(&full)
    }
    fn fixture(&self) {
        self.write("main.bnt", MAIN);
        self.write("deps/words/package.bnt", CONFIG);
        self.write("deps/words/Value.bnt", READ);
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _result = fs::remove_dir_all(&self.0);
    }
}
fn success(output: &Output) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
fn error(output: &Output, code: &str) {
    assert_eq!(
        output.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(code),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty());
}
fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}
// spec: 06-09 `benitoite package`
#[test]
fn add_and_update_record_hashes_effect_deltas_and_unchanged_state() {
    let dir = Directory::new();
    dir.fixture();
    let add = dir.package(&["add", "Text", "--path", "deps/words"]);
    success(&add);
    let hash = "sha256:702f30a8da33b349cf8fae77fe34cbd5e645e6b786b3a3c37d301c8c3a4836bb";
    let old_hash = "sha256:4eefbd9e6069548683f4aad0bed473b5b76b734591264b65e49b51854d70ffb8";
    assert!(stdout(&add).starts_with("added dependency Text (package Words) to "));
    assert!(stdout(&add).ends_with(&format!(
        "  hash: {hash}\n  effects: File.Read\n  components: (none)\n"
    )));
    assert_eq!(
        dir.read("main.bnt"),
        format!(
            "dependency Text\n  path \"deps/words\"\n  hash \"{hash}\"\n  effects \"File.Read\"\nend dependency\n\n{MAIN}"
        )
    );
    // 関門: 版の変更だけでも古い内容ハッシュではロードできない。ローダの版の表では、
    // package update が移行後のハッシュを書き戻すか確かめられない。
    let current = dir.read("main.bnt");
    let old = current.replace(hash, old_hash);
    dir.write(
        "deps/words/package.bnt",
        &CONFIG.replace("0.0.14", "0.0.13"),
    );
    dir.write("main.bnt", &old);
    error(&dir.package(&["update", "Text"]), "E0908");
    assert_eq!(dir.read("main.bnt"), old);
    dir.write("deps/words/package.bnt", CONFIG);
    error(&dir.command(&["check", "."]), "E0919");
    let migrated = dir.package(&["update", "Text"]);
    success(&migrated);
    assert!(stdout(&migrated).contains(hash));
    assert_eq!(dir.read("main.bnt"), current);
    success(&dir.command(&["check", "."]));

    let modified_before = fs::metadata(dir.0.join("main.bnt"))
        .unwrap()
        .modified()
        .unwrap();
    let unchanged = dir.package(&["update"]);
    success(&unchanged);
    assert!(stdout(&unchanged).starts_with("unchanged dependency Text"));
    assert_eq!(
        fs::metadata(dir.0.join("main.bnt"))
            .unwrap()
            .modified()
            .unwrap(),
        modified_before
    );
    let modified = READ.replace("File.Read", "File.Write");
    dir.write("deps/words/Value.bnt", &modified);
    error(&dir.command(&["check", "."]), "E0919");
    let update = dir.package(&["update", "Text"]);
    success(&update);
    assert!(stdout(&update).contains("  effects: + File.Write\n           - File.Read\n"));
    let modified_hash = "sha256:65a23386ad890fb51b5d3523dbd3e7afacf2f00c17c7b19a3349fd4242a5a541";
    assert_eq!(
        dir.read("main.bnt"),
        current
            .replace(hash, modified_hash)
            .replace("effects \"File.Read\"", "effects \"File.Write\"")
    );
    success(&dir.command(&["check", "."]));
}

// 関門: 編集先と読み込みの形を取り違えると、依存の検査を飛ばすか別のファイルに書く。
// spec: 06-09 `benitoite package`
#[test]
fn add_update_project_targets_preserve_limits_and_reject_other_files() {
    let settings = "// settings\nlimits\n  proof-steps \"7\" // keep\nend limits\n";
    for (target, entry, absolute_path) in [
        (".", true, false),
        ("main.bnt", true, true),
        ("package.bnt", false, false),
        ("package.bnt", true, true),
    ] {
        let dir = Directory::new();
        dir.fixture();
        if !entry {
            fs::remove_file(dir.0.join("main.bnt")).unwrap();
        }
        dir.write("package.bnt", settings);
        let absolute = dir.0.join("deps/words");
        let path = if absolute_path {
            absolute.to_str().unwrap()
        } else {
            "deps/words"
        };
        success(&dir.package(&["add", "Text", "--path", path, target]));
        let added = dir.read("package.bnt");
        assert!(added.starts_with(settings), "{added}");
        assert!(added.contains("effects \"File.Read\""), "{added}");
        if entry {
            assert_eq!(dir.read("main.bnt"), MAIN);
        }

        dir.write(
            "deps/words/Value.bnt",
            &READ.replace("File.Read", "File.Write"),
        );
        success(&dir.package(&["update", "Text", target]));
        let updated = dir.read("package.bnt");
        assert!(updated.starts_with(settings), "{updated}");
        assert!(updated.contains("effects \"File.Write\""), "{updated}");
        if entry {
            assert_eq!(dir.read("main.bnt"), MAIN);
        } else {
            assert!(!dir.0.join("main.bnt").exists());
            let invalid = updated.replace("proof-steps \"7\"", "proof-steps \"0\"");
            dir.write("package.bnt", &invalid);
            error(&dir.package(&["update", "Text", target]), "E0930");
            assert_eq!(dir.read("package.bnt"), invalid);
            assert!(!dir.0.join("main.bnt").exists());
        }
    }

    let dir = Directory::new();
    dir.fixture();
    dir.write("other.bnt", MAIN);
    let config = format!("{settings}\ndependency Text\n  path \"deps/words\"\nend dependency\n");
    dir.write("package.bnt", &config);
    for args in [
        &["add", "Extra", "--path=deps/words", "other.bnt"][..],
        &["update", "Text", "other.bnt"][..],
    ] {
        let output = dir.package(args);
        error(&output, "E0927");
        assert!(
            String::from_utf8_lossy(&output.stderr)
                .contains("specify a project directory containing main.bnt, or create package.bnt")
        );
        assert_eq!(dir.read("package.bnt"), config);
        assert_eq!(dir.read("main.bnt"), MAIN);
        assert_eq!(dir.read("other.bnt"), MAIN);
    }
}

// spec: 06-09 `benitoite package`
#[test]
fn update_requires_an_alias_to_record_a_previously_unhashed_dependency() {
    let dir = Directory::new();
    dir.fixture();
    let source = format!("dependency Text\n  path \"deps/words\"\nend dependency\n\n{MAIN}");
    dir.write("main.bnt", &source);
    let output = dir.package(&["update"]);
    success(&output);
    assert_eq!(stdout(&output), "no dependencies with hash to update\n");
    assert_eq!(dir.read("main.bnt"), source);
    let output = dir.package(&["update", "Text"]);
    success(&output);
    assert!(stdout(&output).contains("(not recorded) -> File.Read"));
    assert!(dir.read("main.bnt").contains("  hash \"sha256:"));
}

// 関門: 更新対象がなければ既知のファイルを検査するだけで、根の列挙は必要ない。
#[test]
fn update_without_targets_checks_limits_without_listing_the_project() {
    use std::os::unix::fs::PermissionsExt;

    for (config, expected_error) in [
        ("// settings\n", None),
        ("limits\n  proof-steps \"0\"\nend limits\n", Some("E0930")),
    ] {
        let dir = Directory::new();
        dir.write("project/main.bnt", MAIN);
        dir.write("project/package.bnt", config);
        let root = dir.0.join("project");
        let permissions = fs::metadata(&root).unwrap().permissions();
        fs::set_permissions(&root, fs::Permissions::from_mode(0o111)).unwrap();
        let output = dir.package(&["update", "project"]);
        fs::set_permissions(&root, permissions).unwrap();
        if let Some(code) = expected_error {
            error(&output, code);
        } else {
            success(&output);
            assert_eq!(stdout(&output), "no dependencies with hash to update\n");
        }
        assert_eq!(dir.read("project/main.bnt"), MAIN);
        assert_eq!(dir.read("project/package.bnt"), config);
    }
}

// spec: 06-09 `benitoite package`
#[test]
fn move_preserves_check_results_and_rolls_back_when_entry_is_read_only() {
    use std::os::unix::fs::PermissionsExt;
    let dir = Directory::new();
    dir.fixture();
    let body = format!("import Text.Value\n\n{MAIN}");
    let source = format!(
        "//! main\n\n// version\nlanguage \"0.0.14\" // keep\n\ndependency Text\n  path \"deps/words\"\nend dependency\n\n{body}"
    );
    dir.write("main.bnt", &source);
    success(&dir.command(&["check", "."]));
    fs::set_permissions(dir.0.join("main.bnt"), fs::Permissions::from_mode(0o755)).unwrap();
    let output = dir.package(&["move", "main.bnt"]);
    success(&output);
    assert!(stdout(&output).contains("moved language, dependency Text from "));
    assert_eq!(
        fs::metadata(dir.0.join("package.bnt"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o644
    );
    assert_eq!(
        fs::metadata(dir.0.join("main.bnt"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o755
    );
    assert_eq!(dir.read("main.bnt"), format!("//! main\n\n{body}"));
    assert_eq!(
        dir.read("package.bnt"),
        "// version\nlanguage \"0.0.14\" // keep\n\ndependency Text\n  path \"deps/words\"\nend dependency\n"
    );
    success(&dir.command(&["check", "."]));
    for existing in [false, true] {
        dir.write("main.bnt", &source);
        fs::remove_file(dir.0.join("package.bnt")).unwrap();
        if existing {
            dir.write("package.bnt", "// existing\n");
        }
        fs::set_permissions(dir.0.join("main.bnt"), fs::Permissions::from_mode(0o444)).unwrap();
        error(&dir.package(&["move", "main.bnt"]), "E0126");
        assert_eq!(dir.read("main.bnt"), source);
        if existing {
            assert_eq!(dir.read("package.bnt"), "// existing\n");
        } else {
            assert!(!dir.0.join("package.bnt").exists());
            dir.write("package.bnt", "");
        }
        fs::set_permissions(dir.0.join("main.bnt"), fs::Permissions::from_mode(0o644)).unwrap();
    }
}

// 関門: 移動後の設定の検査で断れば、入口も移動先も書き換えない。
#[test]
fn move_rejects_invalid_limits_before_writing() {
    let empty_limits = "limits\nend limits\n";
    for (header, config, code, secondary) in [
        ("limits\nproof-steps \"0\"\nend limits\n", None, "E0930", 0),
        (
            "limits\nproof-steps \"1\"\nproof-steps \"2\"\nend limits\n",
            None,
            "E0902",
            1,
        ),
        (empty_limits, Some(empty_limits), "E0902", 1),
    ] {
        let dir = Directory::new();
        let entry = format!("{header}\n{MAIN}");
        dir.write("main.bnt", &entry);
        if let Some(config) = config {
            dir.write("package.bnt", config);
        }
        let output = dir.package(&["move", "main.bnt", "--diagnostics=json"]);
        error(&output, code);
        let diagnostic: serde_json::Value = serde_json::from_slice(&output.stderr).unwrap();
        assert_eq!(diagnostic["code"], code, "{diagnostic}");
        let primary = diagnostic["primary"]["file"].as_str().unwrap();
        assert!(Path::new(primary).ends_with("package.bnt"), "{diagnostic}");
        assert_eq!(diagnostic["secondary"].as_array().unwrap().len(), secondary);
        assert_eq!(dir.read("main.bnt"), entry);
        if let Some(config) = config {
            assert_eq!(dir.read("package.bnt"), config);
        } else {
            assert!(!dir.0.join("package.bnt").exists());
        }
    }
}

// spec: 06-09 `benitoite package`
#[test]
fn rejected_commands_do_not_write_files_and_support_json_diagnostics() {
    for (command, source, config, expected) in [
        (
            vec!["add", "Text", "--path=deps/words"],
            format!("dependency Text\npath \"deps/words\"\nend dependency\n{MAIN}"),
            None,
            "E0923",
        ),
        (
            vec!["add", "Text", "--path=missing"],
            MAIN.into(),
            None,
            "E0916",
        ),
        (
            vec!["add", "Text", "--path=empty"],
            MAIN.into(),
            None,
            "E0917",
        ),
        (vec!["add", "Text", "--path=."], MAIN.into(), None, "E0922"),
        (
            vec!["add", "Text", "--path=deps/words"],
            "function main( -> Unit\nend function\n".into(),
            None,
            "E0201",
        ),
        (
            vec!["add", "Text", "--path=deps/words", "main.bnt"],
            format!("language \"0.0.14\"\n{MAIN}"),
            Some("// settings\nlanguage \"0.0.14\"\n"),
            "E0911",
        ),
        (vec!["update", "Absent"], MAIN.into(), None, "E0924"),
        (vec!["move", "main.bnt"], MAIN.into(), None, "E0925"),
        (
            vec!["move", "main.bnt"],
            format!("language \"0.0.14\"\n{MAIN}"),
            Some("language \"0.0.14\"\n"),
            "E0926",
        ),
    ] {
        let dir = Directory::new();
        dir.fixture();
        fs::create_dir(dir.0.join("empty")).unwrap();
        dir.write("main.bnt", &source);
        if let Some(config) = config {
            dir.write("package.bnt", config);
        }
        let mut args = command;
        args.push("--diagnostics=json");
        let output = dir.package(&args);
        error(&output, expected);
        for line in String::from_utf8_lossy(&output.stderr).lines() {
            let diagnostic: serde_json::Value = serde_json::from_str(line).unwrap();
            if diagnostic["code"] == "E0911" {
                let primary = &diagnostic["primary"];
                let secondary = diagnostic["secondary"].as_array().unwrap();
                assert_eq!(secondary.len(), 1, "{diagnostic}");
                for (location, file, line) in
                    [(primary, "main.bnt", 1), (&secondary[0], "package.bnt", 2)]
                {
                    assert!(Path::new(location["file"].as_str().unwrap()).ends_with(file));
                    assert_eq!(location["start"]["line"], line);
                    assert_eq!(location["start"]["column"], 1);
                }
            }
        }
        assert_eq!(dir.read("main.bnt"), source);
        if let Some(config) = config {
            assert_eq!(dir.read("package.bnt"), config);
        }
    }
}

// 関門: 読み込みで診断した入口側の上限の誤りを、依存の編集が見落とさないことを実 CLI で確かめる。
#[test]
fn package_edits_validate_project_limits_outside_the_target_alias() {
    let existing = "dependency Existing\npath \"deps/words\"\nend dependency\n";
    let other = "dependency Other\npath \"deps/other\"\nproof-steps \"1\"\nend dependency\n";
    let range = "limits\nproof-steps \"0\"\nend limits\n";
    let valid_limits = "limits\n  proof-steps \"1\"\nend limits\n";
    for (entry, config, rejection) in [
        (
            format!("{other}{existing}{MAIN}"),
            None,
            Some(("main.bnt", "E0931")),
        ),
        (
            format!("limits\nend limits\n{existing}{MAIN}"),
            None,
            Some(("main.bnt", "E0931")),
        ),
        (
            MAIN.into(),
            Some(format!("{range}{existing}")),
            Some(("package.bnt", "E0930")),
        ),
        (
            format!("{existing}{MAIN}"),
            Some(range.into()),
            Some(("package.bnt", "E0930")),
        ),
        (
            MAIN.into(),
            Some(format!("limits\nproof-step \"1\"\nend limits\n{existing}")),
            Some(("package.bnt", "E0901")),
        ),
        (
            MAIN.into(),
            Some(format!(
                "limits\nproof-steps \"1\"\nproof-steps \"2\"\nend limits\n{existing}"
            )),
            Some(("package.bnt", "E0902")),
        ),
        (
            MAIN.into(),
            Some(format!("{valid_limits}\n{existing}")),
            None,
        ),
    ] {
        for (args, recorded_alias, dep_path) in [
            (
                &["add", "Fresh", "--path=deps/fresh", "--diagnostics=json"][..],
                Some("Fresh"),
                "deps/fresh",
            ),
            (
                &["update", "Existing", "--diagnostics=json"][..],
                Some("Existing"),
                "deps/words",
            ),
            (&["update", "--diagnostics=json"][..], None, ""),
        ] {
            let dir = Directory::new();
            dir.fixture();
            dir.write("deps/fresh/package.bnt", CONFIG);
            dir.write("deps/other/package.bnt", CONFIG);
            dir.write("main.bnt", &entry);
            if let Some(config) = &config {
                dir.write("package.bnt", config);
            }
            let output = dir.package(args);
            if let Some((file, code)) = rejection {
                assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
                assert!(output.stdout.is_empty());
                let diagnostic: serde_json::Value = serde_json::from_slice(&output.stderr).unwrap();
                assert_eq!(diagnostic["code"], code, "{args:?}: {diagnostic}");
                let primary = diagnostic["primary"]["file"].as_str().unwrap();
                assert!(Path::new(primary).ends_with(file), "{diagnostic}");
            } else {
                success(&output);
            }
            assert_eq!(dir.read("main.bnt"), entry);
            if let (None, Some(alias)) = (rejection, recorded_alias) {
                let after = dir.read("package.bnt");
                assert!(after.starts_with(valid_limits), "{after}");
                assert!(
                    after.contains(&format!(
                        "dependency {alias}\n  path \"{dep_path}\"\n  hash \"sha256:"
                    )),
                    "{after}"
                );
            } else if let Some(config) = &config {
                assert_eq!(&dir.read("package.bnt"), config);
            } else {
                assert!(!dir.0.join("package.bnt").exists());
            }
        }
    }
}

// spec: 06-09 `benitoite package`
#[test]
fn components_are_reported_and_invalid_components_do_not_prevent_add() {
    let dir = Directory::new();
    dir.fixture();
    dir.write("deps/words/Value.bnt", "@external(\"wasm\", \"wasm/fuzzy.wasm\", \"distance\")\npublic function distance(a: String, b: String) -> Integer\n");
    fs::create_dir_all(dir.0.join("deps/words/wasm")).unwrap();
    fs::write(
        dir.0.join("deps/words/wasm/fuzzy.wasm"),
        include_bytes!("../testdata/packages/libraries.files/fuzzy/wasm/fuzzy.wasm"),
    )
    .unwrap();
    let output = dir.package(&["add", "Text", "--path=deps/words"]);
    success(&output);
    assert!(
        stdout(&output).contains("  effects: (none)\n  components: wasm/fuzzy.wasm (no imports)\n")
    );
    dir.write("deps/words/wasm/fuzzy.wasm", "broken");
    let output = dir.package(&["update"]);
    success(&output);
    assert!(stdout(&output).contains("wasm/fuzzy.wasm: not a WebAssembly component"));
}

// spec: 06-09 `benitoite package`
#[test]
fn package_syntax_errors_and_hash_errors_abort_updates_atomically() {
    let dir = Directory::new();
    dir.fixture();
    success(&dir.package(&["add", "Text", "--path=deps/words"]));
    let before = dir.read("main.bnt");
    dir.write(
        "deps/words/Unimported.bnt",
        "function broken( -> Unit\nend function\n",
    );
    error(&dir.package(&["update"]), "E0201");
    assert_eq!(dir.read("main.bnt"), before);
    fs::remove_file(dir.0.join("deps/words/Unimported.bnt")).unwrap();
    std::os::unix::fs::symlink("Value.bnt", dir.0.join("deps/words/ignored.txt")).unwrap();
    error(&dir.package(&["update"]), "E0920");
    assert_eq!(dir.read("main.bnt"), before);
}

// spec: 06-09 `benitoite package`
#[test]
fn adding_to_existing_headers_ignores_unrelated_import_errors_and_bulk_updates_are_atomic() {
    let dir = Directory::new();
    dir.fixture();
    dir.write(
        "main.bnt",
        &format!("//! script\n\nimport Absent\n\n{MAIN}"),
    );
    success(&dir.package(&["add", "Text", "--path=deps/words"]));
    dir.write("deps/other/package.bnt", CONFIG);
    dir.write("deps/other/Value.bnt", READ);
    let output = dir.package(&["add", "Extra", "--path=deps/other", "./main.bnt"]);
    success(&output);
    let before = dir.read("main.bnt");
    assert!(before.ends_with(&format!("import Absent\n\n{MAIN}")));
    assert_eq!(before.matches("dependency Text").count(), 1);
    assert_eq!(before.matches("dependency Extra").count(), 1);
    error(
        &dir.package(&["add", "Overlap", "--path=deps/words"]),
        "E0922",
    );
    dir.write(
        "deps/words/Value.bnt",
        &READ.replace("File.Read", "File.Write"),
    );
    dir.write(
        "deps/other/Broken.bnt",
        "function broken( -> Unit\nend function\n",
    );
    error(&dir.package(&["update"]), "E0201");
    assert_eq!(dir.read("main.bnt"), before);
    fs::remove_file(dir.0.join("deps/other/Broken.bnt")).unwrap();
    success(&dir.package(&["update", "./main.bnt"]));
    assert!(dir.read("main.bnt").contains("effects \"File.Write\""));
}

// spec: 06-09 `benitoite package`
#[test]
fn command_preconditions_reject_unwritable_or_missing_destinations_and_package_dependencies() {
    use std::os::unix::fs::PermissionsExt;
    let dir = Directory::new();
    dir.fixture();
    fs::set_permissions(dir.0.join("main.bnt"), fs::Permissions::from_mode(0o444)).unwrap();
    error(&dir.package(&["add", "Text", "--path=deps/words"]), "E0126");
    assert_eq!(dir.read("main.bnt"), MAIN);
    fs::set_permissions(dir.0.join("main.bnt"), fs::Permissions::from_mode(0o644)).unwrap();
    fs::remove_file(dir.0.join("main.bnt")).unwrap();
    error(&dir.package(&["add", "Text", "--path=deps/words"]), "E0927");
    dir.write("package.bnt", CONFIG);
    dir.write("main.bnt", MAIN);
    error(&dir.package(&["add", "Text", "--path=deps/words"]), "E0915");
    assert_eq!(dir.read("package.bnt"), CONFIG);
    error(&dir.package(&["move", "package.bnt"]), "E0928");
    dir.write("package.bnt", "package Words\nend package\n");
    dir.write(
        "main.bnt",
        &format!(
            "language \"0.0.14\"\n\ndependency Text\n  path \"deps/words\"\nend dependency\n\n{MAIN}"
        ),
    );
    error(&dir.package(&["move", "main.bnt"]), "E0915");
    assert_eq!(dir.read("package.bnt"), "package Words\nend package\n");
    dir.write("main.bnt", &format!("language \"0.0.14\"\n\n{MAIN}"));
    success(&dir.package(&["move", "main.bnt"]));
    assert!(dir.read("package.bnt").contains("language \"0.0.14\""));
}

// spec: 06-01 `package` command line
#[test]
fn usage_errors_and_terminal_controls_do_not_change_other_files() {
    let dir = Directory::new();
    dir.fixture();
    for args in [
        vec!["add", "Text"],
        vec!["move"],
        vec!["update", "Text", "one", "two"],
        vec!["add", "Text", "--path"],
        vec!["update", "--unknown"],
    ] {
        let output = dir.package(&args);
        error(&output, "run `benitoite --help` for usage");
        assert_eq!(dir.read("main.bnt"), MAIN);
    }
    use std::os::unix::ffi::OsStringExt;
    let output = Command::new(env!("CARGO_BIN_EXE_benitoite"))
        .current_dir(&dir.0)
        .args(["package", "add", "Text", "--path"])
        .arg(std::ffi::OsString::from_vec(vec![255]))
        .output()
        .unwrap();
    error(&output, "valid UTF-8");
    assert_eq!(dir.read("main.bnt"), MAIN);
    dir.write("odd\n.bnt", MAIN);
    let output = dir.package(&["add", "Text", "--path=deps/words", "odd\n.bnt"]);
    error(&output, "E0927");
    assert_eq!(dir.read("odd\n.bnt"), MAIN);
    assert!(!dir.0.join("package.bnt").exists());

    let body = format!("import Local\n\n{MAIN}");
    dir.write(
        "Local.bnt",
        "public function value() -> Integer\n  return 7\nend function\n",
    );
    dir.write(
        "odd\n.bnt",
        &format!("// keep\nlanguage \"0.0.14\"\n\n{body}"),
    );
    success(&dir.command(&["check", "odd\n.bnt"]));
    let output = dir.package(&["move", "odd\n.bnt"]);
    success(&output);
    assert_eq!(stdout(&output).lines().count(), 1);
    assert!(stdout(&output).contains(r"odd\u{A}.bnt"));
    assert_eq!(dir.read("odd\n.bnt"), body);
    assert_eq!(dir.read("package.bnt"), "// keep\nlanguage \"0.0.14\"\n");
    assert_eq!(dir.read("main.bnt"), MAIN);
}

// 関門: コメントだけの設定への移動は既存の設定ありの経路と異なるため、バイト列を確かめる。
// spec: 06-09 `benitoite package`
#[test]
fn move_appends_to_comment_only_config_without_reformatting_comments() {
    for comments in [
        "\u{feff}  // first  \r\n\t// second\r\n",
        "// no final newline  ",
    ] {
        let dir = Directory::new();
        dir.fixture();
        dir.write("main.bnt", &format!("language \"0.0.14\"\n\n{MAIN}"));
        dir.write("package.bnt", comments);
        success(&dir.package(&["move", "main.bnt"]));
        let nl = if comments.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        assert_eq!(
            dir.read("package.bnt"),
            format!(
                "{}{nl}{nl}language \"0.0.14\"{nl}",
                comments.trim_end_matches(['\r', '\n'])
            )
        );
        assert_eq!(dir.read("main.bnt"), MAIN);
        success(&dir.command(&["check", "."]));
    }
}

// 関門: 欄の形を拒否する通常の検査を通しつつ、更新では修正して書ける契約を守る。
// spec: 06-09 `benitoite package`
#[test]
fn update_repairs_malformed_effects_and_reports_unknown_previous_contract() {
    let dir = Directory::new();
    dir.fixture();
    dir.write("main.bnt", &format!("dependency Text\n  path \"deps/words\"\n  effects \"file.read\"\nend dependency\n\n{MAIN}"));
    error(&dir.command(&["check", "."]), "E0929");
    let result = dir.package(&["update", "Text"]);
    success(&result);
    assert!(stdout(&result).contains("(not recorded) -> File.Read"));
    assert!(dir.read("main.bnt").contains("effects \"File.Read\""));
    success(&dir.command(&["check", "."]));
}

// 関門: 対象外の設定の失敗は追加を止めず、対象の設定の誤りは仮の編集として報告する。
// spec: 06-09 `benitoite package`
#[test]
fn add_validates_only_the_target_dependency_config_and_marks_proposed_locations() {
    let dir = Directory::new();
    dir.fixture();
    dir.write("deps/other/package.bnt", "package Other\nend package\n");
    dir.write(
        "main.bnt",
        &format!("dependency Other\n  path \"deps/other\"\nend dependency\n\n{MAIN}"),
    );
    success(&dir.package(&["add", "Text", "--path", "deps/words"]));
    let before = dir.read("main.bnt");
    let output = dir.package(&["add", "Missing", "--path", "missing"]);
    error(&output, "E0916");
    assert!(String::from_utf8_lossy(&output.stderr).contains("proposed edit, not written"));
    assert_eq!(dir.read("main.bnt"), before);

    // 同じ依存でもパスの綴りで設定の診断を見落とすため、追加と更新の両方を確かめる。
    let absolute = dir.0.join("deps/words");
    std::os::unix::fs::symlink("deps/words", dir.0.join("words-link")).unwrap();
    dir.write("deps/words/package.bnt", "package Words\nend package\n");
    for path in [
        "deps/words",
        "./deps/../deps/words",
        absolute.to_str().unwrap(),
        "words-link",
    ] {
        dir.write("main.bnt", MAIN);
        error(&dir.package(&["add", "Text", "--path", path]), "E0914");
        assert_eq!(dir.read("main.bnt"), MAIN);
        let source = format!("dependency Text\n  path \"{path}\"\nend dependency\n\n{MAIN}");
        dir.write("main.bnt", &source);
        error(&dir.package(&["update", "Text"]), "E0914");
        assert_eq!(dir.read("main.bnt"), source);
    }
}

// 関門: 明示した設定がない場合に別のファイルを書かず、ディレクトリの move は使い方を示す。
// spec: 06-01 `package` command line
#[test]
fn explicit_missing_config_and_directory_move_do_not_edit_the_entry() {
    let dir = Directory::new();
    dir.fixture();
    let missing = dir.package(&["add", "Text", "--path", "deps/words", "package.bnt"]);
    error(&missing, "E0101");
    let reason = fs::metadata(dir.0.join("package.bnt"))
        .unwrap_err()
        .to_string();
    assert!(String::from_utf8_lossy(&missing.stderr).contains(&format!("note: {reason}")));
    let output = dir.package(&["move", "."]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("a file, not a directory"));
    assert_eq!(dir.read("main.bnt"), MAIN);
    assert!(!dir.0.join("package.bnt").exists());
}

// 関門: 型検査済み契約を読まない package の入口で、ファイル宣言の追加と削除を記録・増減へ接続する。
// 既存の個別 uses の更新テストでは、ファイル宣言の拒否や合併漏れを捕まえられない。
// spec: 06-09 `benitoite package`
#[test]
fn file_uses_package_records_deltas_without_type_checking() {
    let dir = Directory::new();
    dir.fixture();
    let body = "public function first() -> Unit uses File.Read\n  42\nend function\npublic function second() -> Unit\n  ()\nend function\n";
    let source = format!("import Benitoite.Unofficial.IO.File\nuses Log, File.Read\n{body}");
    dir.write("deps/words/Value.bnt", &source);
    let add = dir.package(&["add", "Text", "--path", "deps/words"]);
    success(&add);
    assert!(stdout(&add).contains("  effects: File.Read, Log\n"));
    assert!(dir.read("main.bnt").contains("effects \"File.Read, Log\""));

    // 本体も個別の uses も変えず、ファイル宣言だけを替える。
    dir.write(
        "deps/words/Value.bnt",
        &source.replace("uses Log, File.Read\n", "uses File.Write\n"),
    );
    let update = dir.package(&["update", "Text"]);
    success(&update);
    assert!(stdout(&update).contains("  effects: + File.Write\n           - Log\n"));
    assert!(
        dir.read("main.bnt")
            .contains("effects \"File.Read, File.Write\"")
    );

    dir.write(
        "deps/words/Value.bnt",
        &source.replace("uses Log, File.Read\n", ""),
    );
    let remove = dir.package(&["update", "Text"]);
    success(&remove);
    assert!(stdout(&remove).contains("  effects: - File.Write\n"));
    assert!(dir.read("main.bnt").contains("effects \"File.Read\""));

    let before = dir.read("main.bnt");
    for broken in [
        "uses\n",
        "uses Log\npublic function broken( -> Unit\nend function\n",
        "uses Log\n\"unterminated",
    ] {
        dir.write("deps/words/Value.bnt", broken);
        let output = dir.package(&["update", "Text"]);
        assert_eq!(output.status.code(), Some(2));
        assert!(!output.stderr.is_empty());
        assert!(output.stdout.is_empty());
        assert_eq!(dir.read("main.bnt"), before);
    }
}

// 関門: ファイル宣言を加える条件と、既存の入れ子の明示契約の集計を同じ CLI 境界で対照する。
// spec: 06-09 `benitoite package`
#[test]
fn file_uses_package_counts_only_files_with_public_top_level_functions() {
    for (declarations, expected) in [
        (
            "public function value() -> Unit\n()\nend function\n",
            "IO.All, Log",
        ),
        (
            "public(package) function value() -> Unit\n()\nend function\n",
            "",
        ),
        ("function value() -> Unit\n()\nend function\n", ""),
        (
            "public trait Worker[T]\nfunction work(value: T) -> Unit uses State\nend trait\n",
            "State",
        ),
        (
            "public type Callback = function() -> Unit uses State\n",
            "State",
        ),
        (
            "public record Callback\ncall: function() -> Unit uses State\nend record\n",
            "State",
        ),
        (
            "public data Callback\nCall(function() -> Unit uses State)\nend data\n",
            "State",
        ),
        (
            "public function factory() -> (function() -> Unit uses State)\n42\nend function\npublic trait Worker[T]\nfunction work(value: T) -> Unit uses State\nend trait\n",
            "IO.All, Log, State",
        ),
    ] {
        let dir = Directory::new();
        dir.fixture();
        // 別ファイルに公開関数があっても、このファイルの宣言を加える条件にはならない。
        dir.write(
            "deps/words/Other.bnt",
            "public function other() -> Unit\n()\nend function\n",
        );
        dir.write(
            "deps/words/Value.bnt",
            &format!("uses Log, IO.All\n{declarations}"),
        );
        let output = dir.package(&["add", "Text", "--path", "deps/words"]);
        success(&output);
        assert!(
            dir.read("main.bnt")
                .contains(&format!("effects \"{expected}\"")),
            "{declarations}: {}",
            stdout(&output)
        );
    }
}

// 関門: prelude の Log とその隠蔽を実際の保存結果で確かめる。既存の IO import の検査にはない境界である。
// spec: 06-09 `benitoite package`
#[test]
fn package_identifies_log_consistently_in_individual_and_file_uses() {
    for (prefix, effects, expected) in [
        ("", "Log", "Log"),
        ("", "Benitoite.Log", "Log"),
        ("import Benitoite.Unofficial.Log\n", "Log", "Log"),
        (
            "import Benitoite.Unofficial.Log as Events\n",
            "Events.Log",
            "Log",
        ),
        ("import Other as Log\n", "Log", ""),
        ("import Other.Log\n", "Log", ""),
        ("import Other as Events\n", "Events.Log", ""),
        ("import Other as Log\n", "Benitoite.Log", "Log"),
        ("type Log = Unit\n", "Log", ""),
        (
            "effect Log\nfunction emit() -> Unit\nend effect\n",
            "Log",
            "",
        ),
        ("type Log = Unit\n", "Benitoite.Log", "Log"),
        ("import Other as Benitoite\n", "Benitoite.Log", ""),
        ("type Benitoite = Unit\n", "Benitoite.Log", ""),
    ] {
        for file_uses in [false, true] {
            let dir = Directory::new();
            dir.fixture();
            let (imports, declarations) = if prefix.starts_with("import ") {
                (prefix, "")
            } else {
                ("", prefix)
            };
            let common = if file_uses {
                format!("uses {effects}\n")
            } else {
                String::new()
            };
            let own = if file_uses {
                String::new()
            } else {
                format!(" uses {effects}")
            };
            dir.write("deps/words/Value.bnt", &format!("{imports}{common}{declarations}public function value() -> Unit{own}\n()\nend function\n"));
            let output = dir.package(&["add", "Text", "--path", "deps/words"]);
            success(&output);
            assert!(
                dir.read("main.bnt")
                    .contains(&format!("effects \"{expected}\"")),
                "{prefix} / {effects} / file={file_uses}: {}",
                stdout(&output)
            );
        }
    }
}
