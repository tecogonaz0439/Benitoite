//! 文書に載せたコードの例の検査の共通の部分（設計書 06-06「Bundled Agent Skill layout」・
//! 「Language documentation and Japanese translations」）。
//! `tests/skill_examples.rs`（同梱の Skill の手で書く文書）と `tests/reference_examples.rs`
//! （英語の言語リファレンス）が、同じ規則で例を検査するために使う。
//!
//! 例の書き方（各文書の先頭のコメントにも書く）:
//! - 情報文字列が `benitoite` のブロックは、続く `output` のブロックの出力と比べて `run` する。
//!   `output` の最後の行に `exit N` を置けば終了状態も比べる（なければ 0）。
//! - `benitoite check` は `check` だけを行い、誤りも警告もないことを確かめる。
//! - `benitoite test` は `test` を行い、すべてのテストが成功することを確かめる。
//! - `benitoite error` は、`check` が誤りを報告し、続く `diagnostic` のブロックの各行が報告に含まれることを確かめる。
//! - 例の前の `files` のブロック（1 行目が `name: <名前>`、残りが内容）は、一時ディレクトリに置くファイルである。
//!   名前に `/` を含めば、途中のディレクトリも作る（モジュールの例のため）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use benitoite_cli::cli::{self, CliEnv, DevPanic};
use benitoite_core::base::{FileId, IdGen, SourceKind};
use benitoite_core::syntax::{ast::HeaderItem, lexer, newline, parser};
use benitoite_vm::runtime::heap::HeapConfig;
use benitoite_vm::runtime::run::{NoInterrupt, OutputTarget, StdinSource};
use benitoite_vm::vm::ExecMode;

use benitoite_cli::cli::tools::doc_examples::Expectation as Check;
use benitoite_cli::cli::tools::doc_examples::{self as shared, Format};

pub struct Example {
    pub document: &'static str,
    pub line: usize,
    source: String,
    files: Vec<(String, String)>,
    check: Check,
}

pub fn examples(document: &'static str, text: &str) -> Result<Vec<Example>, String> {
    let parsed_blocks = shared::blocks(text);
    assert!(parsed_blocks.is_ok(), "{document}: unclosed code block");
    let blocks = parsed_blocks.unwrap();
    let mut result = Vec::new();
    let mut files = Vec::new();
    let mut index = 0;
    while let Some(block) = blocks.get(index) {
        let at = format!("{document}:{}", block.line);
        if block.info == "files" {
            let (first, content) = block.body.split_once('\n').unwrap_or((&block.body, ""));
            let name = first
                .strip_prefix("name: ")
                .ok_or_else(|| format!("{at}: a files block starts with `name: <name>`"))?;
            files.push((name.to_string(), content.to_string()));
            index += 1;
            continue;
        }
        match shared::example(&blocks, index, Format::Markdown)
            .map_err(|error| format!("{at}: {}", error.reason))?
        {
            Some((example, next)) => {
                result.push(Example {
                    document,
                    line: example.line,
                    source: example.source,
                    files: std::mem::take(&mut files),
                    check: example.expectation,
                });
                index = next;
            }
            None => index += 1,
        }
    }
    if !files.is_empty() {
        return Err(format!(
            "{document}: a files block without an example after it"
        ));
    }
    Ok(result)
}

static NEXT_DIRECTORY: AtomicUsize = AtomicUsize::new(0);

/// 例一つの実行の上限。止まる例でテスト全体が止まらないようにする。
const TIME_LIMIT: Duration = Duration::from_secs(60);

/// 別のスレッドで実行し、上限を超えたら `None` を返す（スレッドは置き去りにする）。
fn execute(subcommand: &str, directory: &Path, project: bool) -> Option<(u8, String, String)> {
    let (sender, receiver) = mpsc::channel();
    let subcommand = subcommand.to_string();
    let directory = directory.to_path_buf();
    std::thread::spawn(move || {
        // 上限を超えて受け手が去った後の送信の失敗は無視してよい。
        sender
            .send(execute_now(&subcommand, &directory, project))
            .ok();
    });
    receiver.recv_timeout(TIME_LIMIT).ok()
}

fn execute_now(subcommand: &str, directory: &Path, project: bool) -> (u8, String, String) {
    let target = if project {
        directory.to_path_buf()
    } else {
        directory.join("main.bnt")
    };
    let args = vec![OsString::from(subcommand), target.into_os_string()];
    let command = cli::parse_args(args).unwrap();
    let stdout = Arc::new(Mutex::new(Vec::new()));
    let stderr = Arc::new(Mutex::new(Vec::new()));
    let exit = cli::execute(
        command,
        CliEnv {
            stdout: OutputTarget::Capture(Arc::clone(&stdout)),
            stderr: OutputTarget::Capture(Arc::clone(&stderr)),
            stdin: StdinSource::Empty,
            working_directory: directory.to_path_buf(),
            color: false,
            mode: ExecMode::Direct,
            interrupt: Some(Box::new(NoInterrupt)),
            parts: None,
            heap: HeapConfig::default(),
            dev_panic: DevPanic::None,
            dev_alloc_stats: false,
            dev_proof_attempts: false,
        },
    );
    let out = String::from_utf8_lossy(&stdout.lock().unwrap()).into_owned();
    let err = String::from_utf8_lossy(&stderr.lock().unwrap()).into_owned();
    (exit, out, err)
}

fn needs_project(example: &Example) -> bool {
    if example
        .files
        .iter()
        .any(|(name, _)| Path::new(name) == Path::new("package.bnt"))
    {
        return true;
    }
    // 先頭の項目だけで入口の形を選ぶ。構文の診断は同じ本文を読む CLI に任せる
    // （設計書 06-06「Language documentation and Japanese translations」）。
    let file = FileId(0);
    let source = example.source.as_bytes();
    let lexed = lexer::lex(file, source);
    parser::parse(
        file,
        SourceKind::User,
        source,
        newline::resolve_newlines(lexed.tokens),
        lexed.comments,
        lexed.pending,
        &mut IdGen::default(),
    )
    .module
    .header
    .iter()
    .any(|item| matches!(item, HeaderItem::Dependency(_)))
}

/// 例を一つ検査し、期待との差を返す。
pub fn check_example(example: &Example) -> Option<String> {
    let directory = std::env::temp_dir().join(format!(
        "benitoite-doc-example-{}-{}",
        std::process::id(),
        NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
    ));
    if directory.exists() {
        fs::remove_dir_all(&directory).unwrap();
    }
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("main.bnt"), &example.source).unwrap();
    for (name, content) in &example.files {
        let path = directory.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }
    let subcommand = match &example.check {
        Check::Run { .. } => "run",
        Check::Static | Check::Error { .. } => "check",
        Check::Test => "test",
    };
    let Some((code, out, err)) = execute(subcommand, &directory, needs_project(example)) else {
        // 置き去りにしたスレッドがまだ使うので、ディレクトリは消さない。
        return Some(format!(
            "{subcommand}: did not finish within {TIME_LIMIT:?}"
        ));
    };
    let problem = match &example.check {
        Check::Run {
            stdout,
            stderr,
            exit,
        } => {
            if (code, out.as_str(), err.as_str()) == (*exit, stdout.as_str(), stderr.as_str()) {
                None
            } else {
                Some(format!(
                    "run: expected exit {exit}, stdout {stdout:?}, stderr {stderr:?}; got exit {code}, stdout {out:?}, stderr {err:?}"
                ))
            }
        }
        Check::Static => (code != 0 || !err.is_empty())
            .then(|| format!("check: expected no diagnostics, got exit {code}, stderr {err:?}")),
        Check::Test => {
            // 成功が 1 件以上あり、失敗も診断もないこと。
            let passed = out.contains("test result: ok.") && !out.contains("ok. 0 passed");
            (code != 0 || !passed || !err.is_empty()).then(|| format!("test: expected all tests to pass, got exit {code}, stdout {out:?}, stderr {err:?}"))
        }
        Check::Error { lines } => {
            let missing: Vec<&String> =
                lines.iter().filter(|l| !err.contains(l.as_str())).collect();
            (code == 0 || !missing.is_empty()).then(|| {
                format!("check: expected an error containing {missing:?}, got exit {code}, stderr {err:?}")
            })
        }
    };
    fs::remove_dir_all(&directory).unwrap();
    problem
}

/// `directory` の下の文書の例をすべて検査し、例の数と失敗の一覧を返す。失敗は
/// `<prefix><文書>:<行>: <内容>` の形にする。
pub fn check_documents(
    directory: &Path,
    documents: &[&'static str],
    prefix: &str,
) -> (usize, Vec<String>) {
    let mut failures = Vec::new();
    let mut count = 0;
    for document in documents {
        let text = fs::read_to_string(directory.join(document)).unwrap();
        match examples(document, &text) {
            Ok(examples) => {
                for example in &examples {
                    count += 1;
                    if let Some(problem) = check_example(example) {
                        failures.push(format!(
                            "{prefix}{}:{}: {problem}",
                            example.document, example.line
                        ));
                    }
                }
            }
            Err(error) => failures.push(format!("{prefix}{error}")),
        }
    }
    (count, failures)
}
