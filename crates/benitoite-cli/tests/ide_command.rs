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
//!   `stderr.json`（無ければ空）・`status.json`（無ければ `status`）と比べる
//! - `links`（任意）: ワークスペースに作るシンボリックリンク。一行に `<リンクのパス>\t<指す先>`。
//!   Unix でだけ作り、ほかの OS では事例を飛ばす
//! - `sparse`（任意）: ワークスペースに作る中身の無いファイル。一行に `<パス>\t<バイト数>`
//!   （大きさの上限を超えるファイルを、ディスクを使わずに作る）
//!
//! 出力の中の一時ディレクトリのパスは `<ws>` に置き換えてから比べる。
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
use std::time::{SystemTime, UNIX_EPOCH};

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new(tag: &str) -> TestDirectory {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let path = std::env::temp_dir().join(format!(
            "benitoite-ide-command-{tag}-{}-{timestamp}",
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
