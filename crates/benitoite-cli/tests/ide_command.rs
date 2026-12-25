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

/// 一つの事例を走らせ、食い違いを文で返す。
fn run_case(case: &Path) -> Vec<String> {
    let name = case.file_name().unwrap().to_string_lossy().into_owned();
    let args: Vec<String> = fs::read_to_string(case.join("args"))
        .unwrap()
        .split_terminator('\n')
        .map(str::to_owned)
        .collect();
    let dir = TestDirectory::new(name.trim_end_matches(".files"));
    let workspace = case.join("ws");
    if workspace.is_dir() {
        copy_tree(&workspace, &dir.0);
    }
    let output = Command::new(env!("CARGO_BIN_EXE_benitoite"))
        .env_remove("BENITOITE_DEV_PANIC")
        .env_remove("BENITOITE_DEV_IO_MODE")
        .env("NO_COLOR", "1")
        .current_dir(&dir.0)
        .arg("ide")
        .args(&args)
        .output()
        .unwrap();
    let mut failures = Vec::new();
    let status: i32 = fs::read_to_string(case.join("status"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    if output.status.code() != Some(status) {
        failures.push(format!(
            "{name}: status {:?}, expected {status}",
            output.status.code()
        ));
    }
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    if let Some(expected) = optional_text(&case.join("stdout.json")) {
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
        let expected = optional_text(&case.join("stdout")).unwrap_or_default();
        if stdout != expected {
            failures.push(format!("{name}: stdout\n{stdout}\nexpected\n{expected}"));
        }
    }
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let expected = optional_text(&case.join("stderr")).unwrap_or_default();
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
