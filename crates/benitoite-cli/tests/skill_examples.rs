//! 同梱の Agent Skill の手で書く文書に載せたコードの例の検査と、`SKILL.md` の形の確かめ
//! （設計書 06-06「Bundled Agent Skill layout」）。
//! 例の書き方と検査の仕組みは、`tests/reference_examples.rs` と共有する `doc_examples` に置く。
//! `benitoite ide` の例は、同じ入力と期待する出力を `testdata/ide/skill-*.files` の事例に置き、
//! 文書の例と事例の期待が一致することをここで照合する（事例の期待と実際の出力は `tests/ide_command.rs` が比べる）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod doc_examples;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use doc_examples::{check_documents, check_example, examples};

/// 例を検査する手で書く文書（`skill/` からの相対パス）。
const DOCUMENTS: &[&str] = &[
    "SKILL.md",
    "references/idioms.md",
    "references/common-mistakes.md",
    "references/language-comparison.md",
];

fn skill_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("skill")
}

#[test]
fn code_examples_in_hand_written_documents_behave_as_written() {
    let (count, failures) = check_documents(&skill_dir(), DOCUMENTS, "skill/");
    assert!(
        failures.is_empty(),
        "{} of {count} examples failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert!(count > 0);
}

// 関門: 警告を含むため通常の文書例検査が読まない本文を、診断のゴールデン入力と
// 結び付ける。例だけを変更して診断の期待が古いまま残る退行を検出する。
// コード・一次位置・区間と文言は golden の CLI 境界で一度だけ検査する。
#[test]
fn local_interval_warning_example_matches_the_golden_input() {
    let idioms = fs::read_to_string(skill_dir().join("references/idioms.md")).unwrap();
    let section = idioms
        .split_once("## Explaining local interval warnings\n")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    let blocks = benitoite_cli::cli::tools::doc_examples::blocks(section).unwrap();
    let source = &blocks
        .iter()
        .find(|block| block.info == "text")
        .unwrap()
        .body;
    assert_eq!(
        source,
        include_str!("../testdata/warnings/skill-local-intervals.bnt")
    );
}

/// `SKILL.md` に並べる参照の文書の一覧を取り出す（`` `references/....md` `` の形。型板の `<…>` を含むものは除く）。
fn listed_references(skill: &str) -> Vec<String> {
    skill
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|s| s.starts_with("references/") && s.ends_with(".md") && !s.contains('<'))
        .map(str::to_string)
        .collect()
}

#[test]
fn skill_md_is_short_and_lists_every_reference_document() {
    let skill = fs::read_to_string(skill_dir().join("SKILL.md")).unwrap();
    assert!(
        skill.lines().count() < 500,
        "SKILL.md must be shorter than 500 lines"
    );
    assert!(
        skill.starts_with("---\n"),
        "SKILL.md must start with its front matter"
    );
    let listed = listed_references(&skill);
    for path in &listed {
        assert!(
            skill_dir().join(path).is_file(),
            "SKILL.md lists {path}, which does not exist"
        );
    }
    let mut expected = vec!["references/stdlib/index.md".to_string()];
    for entry in fs::read_dir(skill_dir().join("references")).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type().unwrap().is_file() && !name.starts_with('.') {
            expected.push(format!("references/{name}"));
        }
    }
    for path in &expected {
        assert!(listed.contains(path), "SKILL.md does not list {path}");
    }
    assert!(
        skill.contains("references/stdlib/<Module>.md"),
        "SKILL.md states the per-module file name rule"
    );
    for needle in [
        "benitoite --version",
        "benitoite skill install",
        "benitoite check",
        "benitoite run",
        "benitoite test",
    ] {
        assert!(skill.contains(needle), "SKILL.md mentions `{needle}`");
    }
}

/// 文書の `benitoite ide` の例一つ。
struct IdeExample {
    /// 例の位置（`<文書>:<行>`）
    at: String,
    /// `benitoite ide` の後の引数
    args: Vec<String>,
    /// 例の出力の行。`...` の行は省いた行の並びを表す
    output: Vec<String>,
    /// 例の前に文書が示したワークスペースのファイル（パスと中身）
    workspace: BTreeMap<String, String>,
}

// 空白で区切り、一重引用符の中の空白は区切らない（文書の例が使う形だけ）。
fn shell_words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut started = false;
    for c in line.chars() {
        match c {
            '\'' => {
                quoted = !quoted;
                started = true;
            }
            ' ' if !quoted => {
                if started {
                    words.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            _ => {
                current.push(c);
                started = true;
            }
        }
    }
    assert!(!quoted, "unterminated quote in `{line}`");
    if started {
        words.push(current);
    }
    words
}

/// 文書の `text` のブロックから、ワークスペースのファイルと `$ benitoite ide` の例を取り出す。
/// ファイルは「`` `<path>.bnt`: ``」で終わる段落の直後のブロックである。`text` でないブロックに
/// `$ benitoite ide` の行があれば、照合から漏れるので、その位置を二つ目の値で返す。
fn ide_examples(label: &str, text: &str) -> (Vec<IdeExample>, Vec<String>) {
    let blocks = benitoite_cli::cli::tools::doc_examples::blocks(text).unwrap();
    let mut workspace = BTreeMap::new();
    let mut found = Vec::new();
    let mut misplaced = Vec::new();
    for block in &blocks {
        if block.info != "text" {
            for (offset, text_line) in block.body.lines().enumerate() {
                if text_line.trim_start().starts_with("$ benitoite ide") {
                    misplaced.push(format!(
                        "{label}:{}: an example of `benitoite ide` in a `{}` block; write it in a `text` block",
                        block.line + offset + 1,
                        block.info
                    ));
                }
            }
            continue;
        }
        let before = text[..block.range.start].trim_end();
        let last = before.lines().last().unwrap_or("");
        if let Some(file) = last
            .strip_suffix("`:")
            .and_then(|rest| rest.rsplit_once('`'))
            .map(|(_, file)| file)
            .filter(|file| file.ends_with(".bnt"))
        {
            workspace.insert(file.to_owned(), block.body.clone());
            continue;
        }
        let mut line = block.line;
        let mut current: Option<IdeExample> = None;
        for text_line in block.body.lines() {
            line += 1;
            if let Some(command) = text_line.trim_start().strip_prefix("$ ") {
                if let Some(example) = current.take() {
                    found.push(example);
                }
                let words = shell_words(command);
                if words.get(..2) == Some(&["benitoite".to_owned(), "ide".to_owned()][..]) {
                    current = Some(IdeExample {
                        at: format!("{label}:{line}"),
                        args: words[2..].to_vec(),
                        output: Vec::new(),
                        workspace: workspace.clone(),
                    });
                }
            } else if let Some(example) = current.as_mut() {
                example.output.push(text_line.to_owned());
            }
        }
        if let Some(example) = current.take() {
            found.push(example);
        }
    }
    (found, misplaced)
}

// ワークスペースのファイル（相対パスと中身）。
fn workspace_files(root: &Path) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let relative = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                files.insert(relative, fs::read_to_string(&path).unwrap());
            }
        }
    }
    files
}

/// 文書の例の出力が事例の期待する出力と一致するか。`...` の行は一つまで書け、前の行は期待の先頭と、後の行は
/// 期待の末尾と比べる。`...` の前か後に一行以上を書き、`...` は一行以上を省く。
fn output_matches(example: &[String], expected: &str) -> bool {
    let expected: Vec<&str> = expected.lines().collect();
    let gaps: Vec<usize> = example
        .iter()
        .enumerate()
        .filter(|(_, line)| *line == "...")
        .map(|(index, _)| index)
        .collect();
    match gaps.as_slice() {
        [] => example
            .iter()
            .map(String::as_str)
            .eq(expected.iter().copied()),
        [gap] => {
            let (head, tail) = (&example[..*gap], &example[*gap + 1..]);
            !(head.is_empty() && tail.is_empty())
                && head.len() + tail.len() < expected.len()
                && head
                    .iter()
                    .map(String::as_str)
                    .eq(expected[..head.len()].iter().copied())
                && tail
                    .iter()
                    .map(String::as_str)
                    .eq(expected[expected.len() - tail.len()..].iter().copied())
        }
        _ => false,
    }
}

/// 文書の例を事例と照合し、食い違いを返す。事例は `args` が例の引数と同じ `skill-*.files` である。
fn ide_example_problems(examples: &[IdeExample], cases: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    for example in examples {
        let mut matched = Vec::new();
        for (case, args) in skill_cases(cases) {
            if args == example.args {
                matched.push(case);
            }
        }
        let [case] = matched.as_slice() else {
            problems.push(format!(
                "{}: {} cases under testdata/ide/skill-*.files have the arguments {:?}",
                example.at,
                matched.len(),
                example.args
            ));
            continue;
        };
        let name = case.file_name().unwrap().to_string_lossy();
        if workspace_files(&case.join("ws")) != example.workspace {
            problems.push(format!(
                "{}: the workspace of {name} differs from the files the document shows",
                example.at
            ));
        }
        let expected = fs::read_to_string(case.join("stdout")).unwrap();
        if !output_matches(&example.output, &expected) {
            problems.push(format!(
                "{}: the output differs from {name}/stdout\n--- document\n{}\n--- case\n{expected}",
                example.at,
                example.output.join("\n")
            ));
        }
    }
    problems
}

/// 文書の例の事例（`testdata/ide/skill-*.files`）と、その引数。
fn skill_cases(cases: &Path) -> Vec<(PathBuf, Vec<String>)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(cases).unwrap() {
        let case = entry.unwrap().path();
        let name = case.file_name().unwrap().to_string_lossy().into_owned();
        if !(name.starts_with("skill-") && name.ends_with(".files")) {
            continue;
        }
        let args = fs::read_to_string(case.join("args"))
            .unwrap()
            .split_terminator('\n')
            .map(str::to_owned)
            .collect();
        found.push((case, args));
    }
    found
}

fn ide_cases() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata/ide")
}

/// 同梱の Skill の全ての文書（`skill/` の下の `.md`）の、`skill/` からの相対パスと中身。
fn skill_documents() -> Vec<(String, String)> {
    let root = skill_dir();
    let mut documents = Vec::new();
    let mut pending = vec![root.clone()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|extension| extension == "md") {
                let relative = path
                    .strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                documents.push((relative, fs::read_to_string(&path).unwrap()));
            }
        }
    }
    documents.sort();
    documents
}

#[test]
fn ide_examples_in_skill_documents_match_the_ide_cases() {
    let mut examples = Vec::new();
    let mut misplaced = Vec::new();
    for (document, text) in skill_documents() {
        let (found, wrong) = ide_examples(&format!("skill/{document}"), &text);
        examples.extend(found);
        misplaced.extend(wrong);
    }
    assert!(misplaced.is_empty(), "{}", misplaced.join("\n"));
    let problems = ide_example_problems(&examples, &ide_cases());
    assert!(
        problems.is_empty(),
        "{} of {} examples do not match:\n{}",
        problems.len(),
        examples.len(),
        problems.join("\n")
    );
    // 事例は全て文書の例から使う（例を消して事例だけが残らない）
    let cases = skill_cases(&ide_cases());
    for (case, args) in &cases {
        assert!(
            examples.iter().any(|example| &example.args == args),
            "{} is not an example of the Skill documents",
            case.display()
        );
    }
    assert!(!cases.is_empty());
}

fn navigation_examples() -> Vec<IdeExample> {
    let text = fs::read_to_string(skill_dir().join("references/navigation.md")).unwrap();
    let (examples, misplaced) = ide_examples("navigation.md", &text);
    assert!(misplaced.is_empty());
    assert!(ide_example_problems(&examples, &ide_cases()).is_empty());
    examples
}

#[test]
fn ide_example_check_reports_a_changed_output_line() {
    // 例の出力の一行を変えると、照合が文書と行つきで失敗を報告することを確かめる
    let count = navigation_examples().len();
    for index in 0..count {
        let mut changed = navigation_examples();
        let example = &mut changed[index];
        let line = example
            .output
            .iter()
            .position(|line| line != "..." && !line.is_empty())
            .unwrap();
        example.output[line].push('x');
        let at = example.at.clone();
        let problems = ide_example_problems(&changed, &ide_cases());
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with(&format!("{at}: the output differs")),
            "{problems:?}"
        );
    }
}

#[test]
fn ide_example_check_rejects_another_workspace_or_arguments() {
    // ワークスペースのファイルの一字を変えた例は、事例のワークスペースと食い違う
    let mut changed = navigation_examples();
    let first = &mut changed[0];
    first.workspace.get_mut("main.bnt").unwrap().push('\n');
    let at = first.at.clone();
    let problems = ide_example_problems(&changed[..1], &ide_cases());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].starts_with(&format!("{at}: the workspace of")),
        "{problems:?}"
    );
    // 引数を変えた例には、照合する事例が無い
    let mut changed = navigation_examples();
    changed[0].args.push("--format=json".to_owned());
    let problems = ide_example_problems(&changed[..1], &ide_cases());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains(": 0 cases under testdata/ide/skill-*.files"),
        "{problems:?}"
    );
}

#[test]
fn ide_example_check_bounds_the_omitted_lines() {
    let lines = |text: &[&str]| {
        text.iter()
            .map(|line| (*line).to_owned())
            .collect::<Vec<_>>()
    };
    let expected = "a\nb\nc\nd\n";
    assert!(output_matches(&lines(&["a", "...", "d"]), expected));
    assert!(output_matches(&lines(&["...", "c", "d"]), expected));
    assert!(output_matches(&lines(&["a", "b", "..."]), expected));
    assert!(!output_matches(&lines(&["a", "...", "c"]), expected));
    // `...` だけの出力は、どの出力とも比べたことにならない
    assert!(!output_matches(&lines(&["..."]), expected));
    // 一行も省かない `...` と、二つの `...` は断る
    assert!(!output_matches(
        &lines(&["a", "b", "...", "c", "d"]),
        expected
    ));
    assert!(!output_matches(&lines(&["a", "...", "c", "..."]), expected));
}

#[test]
fn ide_example_check_reports_examples_outside_text_blocks() {
    let text = "Run:\n\n```sh\n$ benitoite ide outline\n```\n";
    let (examples, misplaced) = ide_examples("doc.md", text);
    assert!(examples.is_empty());
    assert_eq!(misplaced.len(), 1, "{misplaced:?}");
    assert!(misplaced[0].starts_with("doc.md:4: "), "{misplaced:?}");
}

#[test]
fn ide_example_check_finds_indented_examples_in_text_blocks() {
    // 字下げした `$ benitoite ide` の行も、`text` のブロックの例として照合に入る。
    let text = "Run:

```text
  $ benitoite ide outline
  main.bnt
```
";
    let (examples, misplaced) = ide_examples("doc.md", text);
    assert!(misplaced.is_empty(), "{misplaced:?}");
    assert_eq!(examples.len(), 1);
    assert_eq!(examples[0].at, "doc.md:4");
    assert_eq!(examples[0].args, vec!["outline".to_owned()]);
    assert_eq!(examples[0].output, vec!["  main.bnt".to_owned()]);
}

#[test]
fn example_checker_reports_document_and_line_of_a_wrong_output() {
    // 出力を 1 文字変えた例が、文書と行番号つきで失敗として報告されることを確かめる。
    let text = "intro\n```benitoite\nimport Benitoite.Unofficial.IO.Console\n\nfunction main() -> Unit uses Console.Write\n  return Console.writeLine(\"hi\")\nend function\n```\n\n```output\nhj\n```\n";
    let examples = examples("doc.md", text).unwrap();
    assert_eq!(examples.len(), 1);
    assert_eq!(examples[0].line, 2);
    let problem = check_example(&examples[0]).unwrap();
    assert!(
        problem.contains("\"hj\\n\"") && problem.contains("\"hi\\n\""),
        "{problem}"
    );
}
