//! `benitoite ide` のプロセスの試験。期待する出力を保存した事例を `testdata/ide/` から読む。
//!
//! 事例は `testdata/ide/<名前>.files/` のディレクトリ一つである（名前が `.files` で終わるディレクトリは
//! ゴールデンテストの走査が読まないので、事例のワークスペースの `.bnt` をゴールデンテストと取り違えない）。
//! 中身は次のとおり。
//!
//! - `args`: `ide` の後の引数。一行に一つ。空の行は空の引数
//! - `ws/`（任意）: ワークスペース。一時ディレクトリへ写し、そこを作業ディレクトリにして起動する
//! - `status`: 期待する終了状態
//! - `stdout.json`（任意）: 期待する標準出力の JSON。`producer` の欄は版とビルドで変わるので比べない
//! - `stdout`（任意）: 期待する標準出力の文字列。`stdout.json` と `stdout` のどちらも無ければ空
//! - `stderr`（任意）: 期待する標準エラー出力の文字列。無ければ空
//! - `stdout` と `stdout.json` の両方があるときは二度走らせる。一度目は `args` のままテキストの形式で
//!   `stdout`・`stderr`・`status` と比べ、二度目は `args` に `--format=json` を足して `stdout.json`・
//!   `stderr.json`（無ければ空）・`status.json`（無ければ `status`）と比べる。このとき `args` に
//!   `--format=` があれば事例の誤りとする
//! - `links`（任意）: ワークスペースに作るシンボリックリンク。一行に `<リンクのパス>\t<指す先>`。
//!   Unix でだけ作り、ほかの OS では事例を飛ばす
//! - `sparse`（任意）: ワークスペースに作る中身の無いファイル。一行に `<パス>\t<バイト数>`
//!   （大きさの上限を超えるファイルを、ディスクを使わずに作る）
//!
//! 出力の中の一時ディレクトリのパスは `<ws>` に置き換えてから比べる。標準出力を文字列として比べるときに
//! 出力が `producer` を持つ JSON なら、事例の誤りとする（版とビルドで変わる欄を比べないため）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[path = "random_programs/generator.rs"]
pub mod generator;

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new(tag: &str) -> TestDirectory {
        // 同じプロセスの中で続けて作っても名前が重ならないよう、時刻に連番を足す
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let serial = NEXT.fetch_add(1, Ordering::Relaxed);
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let path = std::env::temp_dir().join(format!(
            "benitoite-ide-command-{tag}-{}-{timestamp}-{serial}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        TestDirectory(path)
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _result = fs::remove_dir_all(&self.0);
    }
}

// 深いディレクトリでも Rust のスタックを増やさない（AGENTS.md「再帰の深さ」）。
fn copy_tree(from: &Path, to: &Path) {
    let mut pending = vec![(from.to_path_buf(), to.to_path_buf())];
    while let Some((source, target)) = pending.pop() {
        fs::create_dir_all(&target).unwrap();
        for entry in fs::read_dir(&source).unwrap() {
            let entry = entry.unwrap();
            let destination = target.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                pending.push((entry.path(), destination));
            } else {
                fs::copy(entry.path(), destination).unwrap();
            }
        }
    }
}

fn cases() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/ide");
    let mut cases: Vec<PathBuf> = fs::read_dir(&root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir() && path.extension().is_some_and(|ext| ext == "files"))
        .collect();
    cases.sort();
    cases
}

fn optional_text(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

fn lines(path: &Path) -> Vec<(String, String)> {
    optional_text(path)
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (left, right) = line.split_once('\t').unwrap();
            (left.to_owned(), right.to_owned())
        })
        .collect()
}

// 事例のワークスペースを作る。シンボリックリンクを作れない OS では `false` を返す。
fn prepare(case: &Path, dir: &Path) -> bool {
    let workspace = case.join("ws");
    if workspace.is_dir() {
        copy_tree(&workspace, dir);
    }
    for (path, size) in lines(&case.join("sparse")) {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let file = fs::File::create(&path).unwrap();
        file.set_len(size.parse().unwrap()).unwrap();
    }
    let links = lines(&case.join("links"));
    #[cfg(unix)]
    for (path, target) in &links {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(target, &path).unwrap();
    }
    cfg!(unix) || links.is_empty()
}

fn status_of(path: &Path) -> Option<i32> {
    optional_text(path).map(|text| text.trim().parse().unwrap())
}

/// 一つの事例を走らせ、食い違いを文で返す。
fn run_case(case: &Path) -> Vec<String> {
    let name = case.file_name().unwrap().to_string_lossy().into_owned();
    let args: Vec<String> = fs::read_to_string(case.join("args"))
        .unwrap()
        .split_terminator('\n')
        .map(str::to_owned)
        .collect();
    let status = status_of(&case.join("status")).unwrap();
    let both = case.join("stdout").is_file() && case.join("stdout.json").is_file();
    let mut failures = Vec::new();
    if both {
        if args.iter().any(|arg| arg.starts_with("--format=")) {
            failures.push(format!(
                "{name}: args has --format= though both stdout and stdout.json are saved"
            ));
        }
        let mut json_args = args.clone();
        json_args.push("--format=json".to_owned());
        failures.extend(run_once(
            case,
            &format!("{name} (text)"),
            &args,
            Expected {
                status,
                stdout_json: None,
                stdout: optional_text(&case.join("stdout")),
                stderr: optional_text(&case.join("stderr")),
            },
        ));
        failures.extend(run_once(
            case,
            &format!("{name} (json)"),
            &json_args,
            Expected {
                status: status_of(&case.join("status.json")).unwrap_or(status),
                stdout_json: optional_text(&case.join("stdout.json")),
                stdout: None,
                stderr: optional_text(&case.join("stderr.json")),
            },
        ));
    } else {
        failures.extend(run_once(
            case,
            &name,
            &args,
            Expected {
                status,
                stdout_json: optional_text(&case.join("stdout.json")),
                stdout: optional_text(&case.join("stdout")),
                stderr: optional_text(&case.join("stderr")),
            },
        ));
    }
    failures
}

struct Expected {
    status: i32,
    stdout_json: Option<String>,
    stdout: Option<String>,
    stderr: Option<String>,
}

fn run_once(case: &Path, name: &str, args: &[String], expected: Expected) -> Vec<String> {
    let dir = TestDirectory::new(
        case.file_name()
            .unwrap()
            .to_string_lossy()
            .trim_end_matches(".files"),
    );
    if !prepare(case, &dir.0) {
        return Vec::new();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_benitoite"))
        .env_remove("BENITOITE_DEV_PANIC")
        .env_remove("BENITOITE_DEV_IO_MODE")
        .env("NO_COLOR", "1")
        .current_dir(&dir.0)
        .arg("ide")
        .args(args)
        .output()
        .unwrap();
    let mut failures = Vec::new();
    let status = expected.status;
    if output.status.code() != Some(status) {
        failures.push(format!(
            "{name}: status {:?}, expected {status}",
            output.status.code()
        ));
    }
    // 一時ディレクトリのパス（シンボリックリンクを解いた形を先に）を置き換える
    let canonical = fs::canonicalize(&dir.0).unwrap();
    let normalize = |text: &[u8]| {
        String::from_utf8_lossy(text)
            .replace(&canonical.display().to_string(), "<ws>")
            .replace(&dir.0.display().to_string(), "<ws>")
    };
    let stdout = normalize(&output.stdout);
    if let Some(expected) = expected.stdout_json {
        let expected: serde_json::Value = serde_json::from_str(&expected).unwrap();
        match serde_json::from_str::<serde_json::Value>(&stdout) {
            Ok(mut actual) => {
                if !stdout.ends_with('\n') || stdout.trim_end().contains('\n') {
                    failures.push(format!("{name}: stdout is not one JSON line"));
                }
                let producer = actual.as_object_mut().and_then(|o| o.remove("producer"));
                if producer.is_none_or(|p| p["name"] != "benitoite") {
                    failures.push(format!("{name}: missing producer"));
                }
                if actual != expected {
                    failures.push(format!(
                        "{name}: stdout JSON\n{actual}\nexpected\n{expected}"
                    ));
                }
            }
            Err(error) => failures.push(format!("{name}: stdout is not JSON ({error}): {stdout}")),
        }
    } else {
        if serde_json::from_str::<serde_json::Value>(&stdout)
            .is_ok_and(|value| value.get("producer").is_some())
        {
            failures.push(format!(
                "{name}: stdout is a JSON report; save it as stdout.json to leave out producer"
            ));
        }
        let expected = expected.stdout.unwrap_or_default();
        if stdout != expected {
            failures.push(format!("{name}: stdout\n{stdout}\nexpected\n{expected}"));
        }
    }
    let stderr = normalize(&output.stderr);
    let expected = expected.stderr.unwrap_or_default();
    if stderr != expected {
        failures.push(format!("{name}: stderr\n{stderr}\nexpected\n{expected}"));
    }
    failures
}

#[test]
fn saved_cases_match() {
    let cases = cases();
    assert!(!cases.is_empty());
    let failures: Vec<String> = cases.iter().flat_map(|case| run_case(case)).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

// 検査の中の panic（開発用の設定 `BENITOITE_DEV_PANIC=check`）は、処理を終わらせずに内部の誤りの報告にする。
// JSON は、使い方の誤りと同じく `results` を空、`page` を null にし、誤りを `diagnostics` に入れる。
#[test]
fn a_panic_in_the_checks_is_an_internal_error() {
    let dir = TestDirectory::new("panic");
    fs::write(
        dir.0.join("main.bnt"),
        "function main() -> Unit\n  ()\nend function\n",
    )
    .unwrap();
    let run = |format: Option<&str>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_benitoite"));
        command
            .env("BENITOITE_DEV_PANIC", "check")
            .env_remove("BENITOITE_DEV_IO_MODE")
            .env("NO_COLOR", "1")
            .current_dir(&dir.0)
            .args(["ide", "diagnostics"]);
        if let Some(format) = format {
            command.arg(format);
        }
        command.output().unwrap()
    };
    let output = run(Some("--format=json"));
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["kind"], "ideDiagnostics", "{report}");
    assert_eq!(report["status"], "internalError", "{report}");
    assert_eq!(report["complete"], false, "{report}");
    assert_eq!(report["results"], serde_json::json!([]), "{report}");
    assert!(report["page"].is_null(), "{report}");
    assert!(report["workspace"].is_null(), "{report}");
    let diagnostics = report["diagnostics"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 1, "{report}");
    assert_eq!(diagnostics[0]["kind"], "internal", "{report}");
    assert!(
        diagnostics[0]["notes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|note| note.as_str().unwrap().contains("BENITOITE_DEV_PANIC=check")),
        "{report}"
    );
    let output = run(None);
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.starts_with("internal error"), "{stderr}");
    assert!(stderr.contains("BENITOITE_DEV_PANIC=check"), "{stderr}");
}

// 読めない根（`--root=missing`）は検査の誤り（終了状態 2）で、JSON は使い方の誤りと同じく `results` を空、
// `page` と `workspace` を null にし、誤りを `diagnostics` に入れる。注記の OS の誤りの文は OS と言語の
// 設定で変わるので、比べない。
#[test]
fn a_root_that_cannot_be_read_is_a_check_error() {
    let dir = TestDirectory::new("root-missing");
    let run = |format: Option<&str>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_benitoite"));
        command
            .env_remove("BENITOITE_DEV_PANIC")
            .env_remove("BENITOITE_DEV_IO_MODE")
            .env("NO_COLOR", "1")
            .current_dir(&dir.0)
            .args(["ide", "diagnostics", "--root=missing"]);
        if let Some(format) = format {
            command.arg(format);
        }
        command.output().unwrap()
    };
    let output = run(Some("--format=json"));
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["kind"], "ideDiagnostics", "{report}");
    assert_eq!(report["status"], "checkError", "{report}");
    assert_eq!(report["complete"], false, "{report}");
    assert_eq!(report["results"], serde_json::json!([]), "{report}");
    assert!(report["page"].is_null(), "{report}");
    assert!(report["workspace"].is_null(), "{report}");
    let diagnostics = report["diagnostics"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 1, "{report}");
    assert_eq!(diagnostics[0]["code"], "E0101", "{report}");
    assert_eq!(diagnostics[0]["severity"], "error", "{report}");
    assert!(
        diagnostics[0]["message"]
            .as_str()
            .unwrap()
            .starts_with("cannot read file `missing`"),
        "{report}"
    );
    assert!(diagnostics[0]["primary"].is_null(), "{report}");
    let output = run(None);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.starts_with("error[E0101]: cannot read file `missing`"),
        "{stderr}"
    );
}

// 書き込みの試験のワークスペース。`SourceLocation.here()` は、名前を変える局所の束縛の使用より後ろにある。
const APPLY_MAIN: &str = "import Benitoite.Unofficial.IO.Console
import Lib.Show

function main() -> Unit uses Console.Write
  bind n <- 7
  Console.writeLine(Show.show(value: n, at: SourceLocation.here()))
end function
";
const APPLY_SHOW: &str = "/// Shows `value` and the column of `at`.
public function show(value: Integer, at: SourceLocation.Location) -> String
  return \"${value}@${SourceLocation.Location.column(at)}\"
end function
";

fn apply_workspace() -> TestDirectory {
    let dir = TestDirectory::new("apply");
    fs::write(dir.0.join("main.bnt"), APPLY_MAIN).unwrap();
    fs::create_dir(dir.0.join("Lib")).unwrap();
    fs::write(dir.0.join("Lib/Show.bnt"), APPLY_SHOW).unwrap();
    dir
}

fn benitoite(dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_benitoite"))
        .env_remove("BENITOITE_DEV_PANIC")
        .env_remove("BENITOITE_DEV_IO_MODE")
        .env("NO_COLOR", "1")
        .current_dir(dir)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
    )
}

// 書き込みの前の JSON の `results` の編集を元のソースに当てた、ファイルの鍵 → 書き換えた後のソース。
fn previewed(dir: &Path, report: &serde_json::Value) -> Vec<(String, Vec<u8>)> {
    report["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| {
            let key = file["file"].as_str().unwrap().to_owned();
            let mut bytes = fs::read(dir.join(&key)).unwrap();
            let mut edits: Vec<&serde_json::Value> =
                file["edits"].as_array().unwrap().iter().collect();
            edits.sort_by_key(|edit| std::cmp::Reverse(edit["start"].as_u64().unwrap()));
            for edit in edits {
                let start = usize::try_from(edit["start"].as_u64().unwrap()).unwrap();
                let end = usize::try_from(edit["end"].as_u64().unwrap()).unwrap();
                bytes.splice(start..end, edit["after"].as_str().unwrap().bytes());
            }
            (key, bytes)
        })
        .collect()
}

#[test]
fn rename_apply_writes_the_previewed_edits() {
    use std::os::unix::fs::PermissionsExt;
    let dir = apply_workspace();
    // 書き換えるのは main.bnt だけ（局所の束縛 `n`）。その許可が残ることを確かめる
    let main = dir.0.join("main.bnt");
    fs::set_permissions(&main, fs::Permissions::from_mode(0o640)).unwrap();
    let (status, before) = benitoite(&dir.0, &["run", "main.bnt"]);
    assert_eq!(status, Some(0), "{before}");
    // 差分を示す実行と、示した `previewId` を渡す書き込み
    let (status, out) = benitoite(
        &dir.0,
        &["ide", "rename", "main.bnt:5:8", "count", "--format=json"],
    );
    assert_eq!(status, Some(0), "{out}");
    let preview: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(preview["summary"]["applied"], false);
    let id = preview["summary"]["previewId"].as_str().unwrap().to_owned();
    let expected = previewed(&dir.0, &preview);
    assert_eq!(
        expected
            .iter()
            .map(|(key, _)| key.as_str())
            .collect::<Vec<_>>(),
        vec!["main.bnt"]
    );
    let expect = format!("--expect={id}");
    let (status, out) = benitoite(
        &dir.0,
        &[
            "ide",
            "rename",
            "main.bnt:5:8",
            "count",
            "--apply",
            &expect,
            "--format=json",
        ],
    );
    assert_eq!(status, Some(0), "{out}");
    let applied: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(applied["summary"]["applied"], true);
    assert_eq!(applied["summary"]["previewId"].as_str(), Some(id.as_str()));
    // 書いた中身は書き込まない実行の差分と同じで、許可は元のまま
    for (key, bytes) in &expected {
        assert_eq!(&fs::read(dir.0.join(key)).unwrap(), bytes, "{key}");
    }
    assert_eq!(
        fs::metadata(&main).unwrap().permissions().mode() & 0o777,
        0o640
    );
    // 書いた後のワークスペースは検査を通り、`SourceLocation.here()` は書き換えた後の列を示す
    let (status, out) = benitoite(&dir.0, &["check", "main.bnt"]);
    assert_eq!(status, Some(0), "{out}");
    let written = fs::read_to_string(dir.0.join("main.bnt")).unwrap();
    let line = written
        .lines()
        .find(|line| line.contains("SourceLocation.here()"))
        .unwrap();
    let column = line.find("SourceLocation.here()").unwrap() + 1;
    let (status, after) = benitoite(&dir.0, &["run", "main.bnt"]);
    assert_eq!(status, Some(0), "{after}");
    assert_eq!(after.trim(), format!("7@{column}"));
    assert_ne!(before.trim(), after.trim());
    // 二度目は名前が変わった後なので、同じ位置に `n` は無い
    let (status, _) = benitoite(
        &dir.0,
        &["ide", "rename", "main.bnt:5:8", "count", "--apply"],
    );
    assert_eq!(status, Some(2));
}

#[test]
fn rename_apply_refuses_a_different_preview() {
    let dir = apply_workspace();
    let (status, out) = benitoite(
        &dir.0,
        &[
            "ide",
            "rename",
            "main.bnt:5:8",
            "count",
            "--apply",
            "--expect=sha256:0",
            "--format=json",
        ],
    );
    assert_eq!(status, Some(2), "{out}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["status"], "queryError");
    assert_eq!(report["messages"][0]["kind"], "workspaceChanged");
    assert_eq!(
        fs::read_to_string(dir.0.join("main.bnt")).unwrap(),
        APPLY_MAIN
    );
}

#[test]
fn rename_expect_without_apply_refuses_a_different_preview() {
    let dir = apply_workspace();
    let (status, out) = benitoite(
        &dir.0,
        &[
            "ide",
            "rename",
            "main.bnt:5:8",
            "count",
            "--expect=sha256:0",
            "--format=json",
        ],
    );
    assert_eq!(status, Some(2), "{out}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["status"], "queryError");
    assert_eq!(report["messages"][0]["kind"], "workspaceChanged");
    assert_eq!(report["target"]["symbol"]["name"], "n");
    assert_eq!(
        fs::read_to_string(dir.0.join("main.bnt")).unwrap(),
        APPLY_MAIN
    );
}

#[test]
fn rename_apply_refuses_an_erroneous_workspace() {
    let dir = apply_workspace();
    fs::write(
        dir.0.join("tools.bnt"),
        "function main() -> Unit\n  bind x: Integer <- \"no\"\nend function\n",
    )
    .unwrap();
    let (status, out) = benitoite(
        &dir.0,
        &[
            "ide",
            "rename",
            "main.bnt:5:8",
            "count",
            "--apply",
            "--format=json",
        ],
    );
    assert_eq!(status, Some(2), "{out}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["status"], "checkError");
    assert_eq!(report["messages"][0]["kind"], "checkStopped");
    assert_eq!(report["messages"][0]["severity"], "error");
    assert_eq!(
        fs::read_to_string(dir.0.join("main.bnt")).unwrap(),
        APPLY_MAIN
    );
    // 書き込まない実行は差分を示し、`checkStopped` を警告にする
    let (status, out) = benitoite(
        &dir.0,
        &["ide", "rename", "main.bnt:5:8", "count", "--format=json"],
    );
    assert_eq!(status, Some(0), "{out}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["messages"][0]["severity"], "warning");
}

#[test]
fn rename_apply_reports_a_file_it_cannot_write() {
    use std::os::unix::fs::PermissionsExt;
    let dir = apply_workspace();
    // `n` の名前は main.bnt だけにある。main.bnt を読み取り専用にする
    let main = dir.0.join("main.bnt");
    fs::set_permissions(&main, fs::Permissions::from_mode(0o444)).unwrap();
    let (status, out) = benitoite(
        &dir.0,
        &[
            "ide",
            "rename",
            "main.bnt:5:8",
            "count",
            "--apply",
            "--format=json",
        ],
    );
    fs::set_permissions(&main, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(status, Some(2), "{out}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["messages"][0]["kind"], "writeFailed");
    assert!(
        report["messages"][0]["related"][0]["label"]
            .as_str()
            .unwrap()
            .contains("no write permission"),
        "{out}"
    );
    assert_eq!(fs::read_to_string(&main).unwrap(), APPLY_MAIN);
    let left: Vec<_> = fs::read_dir(&dir.0)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().contains(".rename-"))
        .collect();
    assert!(left.is_empty());
}

// 名前の変更の性質: 無作為に生成したプログラムの局所の束縛の名前を変えて書くと、書いた後の検査が通り、
// 新しい名前の参照の数が前の名前と同じで、走らせた出力と終了状態が書き換えの前と同じになる。
// 時間の予算は、止まった実行を見つけるためだけに置く（性能の退行は見ない）。
#[test]
fn rename_keeps_random_programs_working() {
    const PROGRAMS: u64 = 12;
    const BUDGET: Duration = Duration::from_secs(900);
    let start = Instant::now();
    let mut renamed = 0;
    for seed in 0..PROGRAMS {
        let source = generator::generate(seed, 6).source;
        let names: Vec<(usize, usize, String)> = source
            .lines()
            .enumerate()
            .filter_map(|(number, line)| {
                let rest = line.trim_start().strip_prefix("bind v")?;
                let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
                if digits.is_empty() {
                    return None;
                }
                let column = line.len() - line.trim_start().len() + "bind ".len() + 1;
                Some((number + 1, column, format!("v{digits}")))
            })
            .collect();
        let Some((line, column, name)) = names
            .get(usize::try_from(seed).unwrap() % names.len().max(1))
            .cloned()
        else {
            continue;
        };
        let dir = TestDirectory::new("random-rename");
        fs::write(dir.0.join("main.bnt"), &source).unwrap();
        let target = format!("main.bnt:{line}:{column}");
        let new_name = format!("{name}renamed");
        let count = |dir: &Path, target: &str| {
            let (_, out) = benitoite(dir, &["ide", "references", target, "--format=json"]);
            let report: serde_json::Value = serde_json::from_str(&out).unwrap();
            report["results"].as_array().map_or(0, Vec::len)
        };
        let before_refs = count(&dir.0, &target);
        let before = benitoite(&dir.0, &["run", "main.bnt"]);
        let (status, out) = benitoite(
            &dir.0,
            &["ide", "rename", &target, &new_name, "--format=json"],
        );
        let report: serde_json::Value = serde_json::from_str(&out).unwrap();
        if status != Some(0) {
            // 拒むときは、書き換えを拒む理由の表の理由で拒む
            assert_eq!(
                report["messages"][0]["kind"], "unrenamable",
                "seed {seed}: {out}"
            );
            continue;
        }
        let expect = format!(
            "--expect={}",
            report["summary"]["previewId"].as_str().unwrap()
        );
        let (status, out) = benitoite(
            &dir.0,
            &["ide", "rename", &target, &new_name, "--apply", &expect],
        );
        assert_eq!(status, Some(0), "seed {seed}: {out}");
        let (status, out) = benitoite(&dir.0, &["check", "main.bnt"]);
        assert_eq!(status, Some(0), "seed {seed}: {out}");
        assert_eq!(count(&dir.0, &target), before_refs, "seed {seed}");
        assert_eq!(
            benitoite(&dir.0, &["run", "main.bnt"]),
            before,
            "seed {seed}"
        );
        renamed += 1;
        assert!(
            start.elapsed() < BUDGET,
            "the rename of random programs stopped making progress: {:?}",
            start.elapsed()
        );
    }
    assert!(
        renamed > 0,
        "no random program had a local binding to rename"
    );
}
