//! `benitoite ide` の引数の解釈、報告の共通の欄、ワークスペースの読み込みの試験。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::path::{Path, PathBuf};

use benitoite_core::ide::{
    LineColumn, Message, MessageKind, Related, SourcePosition, Stage, Status,
};

use super::args::{DEFAULT_LIMIT, Format, Operation, UsageError, parse_any};
use super::report::{self, Page, Report};
use super::workspace::{self, WORKSPACE_ENTRY_NAME};

fn usage(args: &[&str]) -> UsageError {
    parse_any(args).unwrap_err()
}

#[test]
fn common_options_may_come_before_or_after_the_operation() {
    let parsed = parse_any(&[
        "--format=json",
        "references",
        "Lib.Price.total",
        "--root=shop",
    ])
    .unwrap();
    assert_eq!(parsed.operation, Operation::References);
    assert_eq!(parsed.format, Format::Json);
    assert_eq!(parsed.root, Some(PathBuf::from("shop")));
    assert_eq!(parsed.arguments, ["Lib.Price.total"]);
    assert_eq!((parsed.limit, parsed.offset), (DEFAULT_LIMIT, 0));
    let parsed = parse_any(&["references", "--limit=5", "--offset=10", "x"]).unwrap();
    assert_eq!((parsed.limit, parsed.offset), (5, 10));
    assert_eq!(parsed.format, Format::Text);
}

#[test]
fn operation_options_are_checked_per_operation() {
    let parsed = parse_any(&["rename", "a.bnt:1:2", "n", "--apply", "--expect=sha256:00"]).unwrap();
    assert!(parsed.flags.contains("--apply"));
    assert_eq!(
        parsed.values.get("--expect").map(String::as_str),
        Some("sha256:00")
    );
    let parsed = parse_any(&["effects", "--depth=2", "--effect=Console.Write"]).unwrap();
    assert_eq!(parsed.arguments, Vec::<String>::new());
    assert_eq!(parsed.values.get("--depth").map(String::as_str), Some("2"));
    let parsed = parse_any(&["doc", "", "List.*"]).unwrap();
    assert_eq!(parsed.arguments, ["", "List.*"]);
    // 一覧でない操作は --limit を受け付けない
    assert_eq!(
        usage(&["hover", "a.bnt:1:1", "--limit=3"]).detail,
        "unknown option `--limit`"
    );
    assert_eq!(
        usage(&["hover", "a.bnt:1:1", "--apply"]).detail,
        "unknown option `--apply`"
    );
    assert_eq!(
        usage(&["references", "x", "--group-by=file"]).detail,
        "invalid value `file` for `--group-by`"
    );
    assert_eq!(
        usage(&["search-type", "q", "--scope=everything"]).detail,
        "invalid value `everything` for `--scope`"
    );
    assert_eq!(
        usage(&["definition", "x", "--context=a"]).detail,
        "invalid value `a` for `--context`"
    );
}

#[test]
fn values_are_written_only_with_an_equals_sign() {
    let error = usage(&["--root", "shop", "outline"]);
    assert_eq!(
        error.detail,
        "`--root` takes a value; write `--root=<value>`"
    );
    let error = usage(&["references", "x", "--group-by"]);
    assert_eq!(
        error.detail,
        "`--group-by` takes a value; write `--group-by=<value>`"
    );
    let error = usage(&["rename", "a", "b", "--apply=yes"]);
    assert_eq!(error.detail, "`--apply` does not take a value");
    assert_eq!(
        usage(&["references", "x", "--limit=0"]).detail,
        "invalid value `0` for `--limit`"
    );
    assert_eq!(
        usage(&["references", "x", "--offset=-1"]).detail,
        "invalid value `-1` for `--offset`"
    );
    assert_eq!(
        usage(&["outline", "--root="]).detail,
        "invalid value `` for `--root`"
    );
}

#[test]
fn argument_counts_follow_the_operation() {
    assert_eq!(
        usage(&["references"]).detail,
        "missing argument for `ide references`"
    );
    assert_eq!(
        usage(&["rename", "a.bnt:1:1"]).detail,
        "missing argument for `ide rename`"
    );
    assert_eq!(
        usage(&["hover", "a", "b"]).detail,
        "unexpected argument `b`"
    );
    assert_eq!(
        usage(&["effects", "a", "b"]).detail,
        "unexpected argument `b`"
    );
    assert!(parse_any(&["outline", "a", "b", "c"]).is_ok());
    assert!(parse_any(&["diagnostics"]).is_ok());
}

#[test]
fn the_first_error_is_kept_and_the_format_is_read_from_all_arguments() {
    let error = usage(&["--bogus", "frobnicate", "--format=json"]);
    assert_eq!(error.detail, "unknown option `--bogus`");
    assert_eq!(error.format, Format::Json);
    assert_eq!(error.operation, None);
    assert!(!error.bad_format);
    let error = usage(&["frobnicate", "--format=json"]);
    assert_eq!(error.detail, "unknown `ide` operation `frobnicate`");
    let error = usage(&["--format=json"]);
    assert_eq!(error.detail, "missing `ide` operation");
    let error = usage(&["hover", "--format=json"]);
    assert_eq!(error.operation, Some(Operation::Hover));
    let error = usage(&["hover", "--format=json", "--format=json"]);
    assert_eq!(error.detail, "option `--format` may only be specified once");
    // 書式を二度書いても、引数の順で先にある誤りを残す
    let error = usage(&["--bogus", "--format=json", "--format=json"]);
    assert_eq!(error.detail, "unknown option `--bogus`");
    assert_eq!(error.format, Format::Json);
    let error = usage(&["--format=json", "--format=text", "--bogus"]);
    assert_eq!(error.detail, "option `--format` may only be specified once");
    assert_eq!(error.format, Format::Json);
    // 書式の値そのものの誤りは、JSON にせず標準エラー出力に書く
    let error = usage(&["--format=yaml", "hover", "x", "--bogus"]);
    assert_eq!(error.detail, "invalid value `yaml` for `--format`");
    assert!(error.bad_format);
    assert_eq!(error.format, Format::Text);
}

#[test]
fn operations_have_names_and_format_names() {
    let names: Vec<_> = super::args::OPERATIONS
        .iter()
        .map(|operation| (operation.name(), operation.format_name()))
        .collect();
    assert_eq!(
        names,
        [
            ("outline", "ideOutline"),
            ("definition", "ideDefinition"),
            ("references", "ideReferences"),
            ("hover", "ideHover"),
            ("doc", "ideDoc"),
            ("diagnostics", "ideDiagnostics"),
            ("effects", "ideEffects"),
            ("obligations", "ideObligations"),
            ("search-type", "ideSearchType"),
            ("rename", "ideRename"),
        ]
    );
    // この版は全ての操作に答える
    let answered = [
        Operation::Outline,
        Operation::Definition,
        Operation::References,
        Operation::Hover,
        Operation::Doc,
        Operation::Diagnostics,
        Operation::Effects,
        Operation::Obligations,
        Operation::SearchType,
        Operation::Rename,
    ];
    assert!(
        super::args::OPERATIONS
            .iter()
            .all(|operation| operation.implemented() == answered.contains(operation))
    );
    assert_eq!(Operation::from_name("hover"), Some(Operation::Hover));
    assert_eq!(Operation::from_name("effects"), Some(Operation::Effects));
    assert_eq!(
        Operation::from_name("obligations"),
        Some(Operation::Obligations)
    );
    assert_eq!(
        Operation::from_name("search-type"),
        Some(Operation::SearchType)
    );
    assert_eq!(Operation::from_name("outline"), Some(Operation::Outline));
    assert_eq!(
        Operation::from_name("diagnostics"),
        Some(Operation::Diagnostics)
    );
}

fn location(file: &str, line: u32, column: u32, offset: u32, width: u32) -> SourcePosition {
    SourcePosition {
        file: file.to_owned(),
        start: LineColumn {
            line,
            column,
            offset,
        },
        end: LineColumn {
            line,
            column: column.saturating_add(width),
            offset: offset.saturating_add(width),
        },
    }
}

#[test]
fn reports_have_every_common_field() {
    let report = Report {
        kind: "ideReferences",
        status: Status::Ok,
        complete: true,
        stage: Some(Stage::Checked),
        workspace: Some(report::WorkspaceSummary {
            root: ".".to_owned(),
            files: 2,
            entries: vec![
                report::EntrySummary {
                    path: Some("main.bnt".to_owned()),
                    stage: Stage::Checked,
                },
                report::EntrySummary {
                    path: None,
                    stage: Stage::Resolve,
                },
            ],
            skipped: vec![report::Skipped {
                path: "Dep/Foo.bnt".to_owned(),
                reason: "dependencyAliasFailed",
            }],
        }),
        target: serde_json::Value::Null,
        results: Vec::new(),
        summary: serde_json::Value::Null,
        page: Some(Page {
            offset: 0,
            limit: 100,
            total: 101,
        }),
        diagnostics: Vec::new(),
        messages: Vec::new(),
    };
    let mut value = report.to_json();
    let object = value.as_object_mut().unwrap();
    assert!(
        object
            .remove("producer")
            .is_some_and(|p| p["name"] == "benitoite")
    );
    assert_eq!(
        value,
        serde_json::json!({
            "schemaVersion": 1, "kind": "ideReferences", "status": "ok", "complete": true,
            "stage": "checked",
            "workspace": {"root": ".", "files": 2,
                "entries": [{"path": "main.bnt", "stage": "checked"}, {"path": null, "stage": "resolve"}],
                "skipped": [{"path": "Dep/Foo.bnt", "reason": "dependencyAliasFailed"}]},
            "target": null, "results": [], "summary": null,
            "page": {"offset": 0, "limit": 100, "total": 101, "truncated": true},
            "diagnostics": [], "messages": []
        })
    );
}

#[test]
fn usage_reports_carry_one_positionless_diagnostic() {
    let mut value = report::usage_report("ideUsage", "missing `ide` operation").to_json();
    value.as_object_mut().unwrap().remove("producer");
    assert_eq!(
        value,
        serde_json::json!({
            "schemaVersion": 1, "kind": "ideUsage", "status": "usageError", "complete": false,
            "stage": null, "workspace": null, "target": null, "results": [], "summary": null,
            "page": null,
            "diagnostics": [{"kind": "check", "severity": "error", "code": null,
                "message": "missing `ide` operation", "primary": null, "secondary": [],
                "notes": [], "helps": []}],
            "messages": []
        })
    );
    assert_eq!(report::exit_code(Status::UsageError), 2);
    assert_eq!(report::exit_code(Status::QueryError), 2);
    assert_eq!(report::exit_code(Status::CheckError), 2);
    assert_eq!(report::exit_code(Status::InternalError), 3);
    assert_eq!(report::exit_code(Status::Ok), 0);
}

fn not_found() -> Message {
    let mut message = Message::new(
        MessageKind::NotFound,
        "cannot find `Price.totl` in the workspace".to_owned(),
    );
    message.related.push(Related {
        location: Some(location("Lib/Price.bnt", 9, 17, 200, 5)),
        label: "a similar name".to_owned(),
    });
    message
        .help
        .push("a similar name exists: `Lib.Price.total`".to_owned());
    message
}

#[test]
fn messages_have_a_kind_in_json_and_in_text() {
    let mut message = not_found();
    message.location = Some(location("main.bnt", 5, 23, 80, 5));
    assert_eq!(
        report::message_value(&message),
        serde_json::json!({
            "severity": "error", "kind": "notFound",
            "message": "cannot find `Price.totl` in the workspace",
            "location": {"file": "main.bnt", "start": {"line": 5, "column": 23, "offset": 80},
                "end": {"line": 5, "column": 28, "offset": 85}, "label": ""},
            "position": "main.bnt:5:23",
            "related": [{"position": "Lib/Price.bnt:9:17",
                "location": {"file": "Lib/Price.bnt", "start": {"line": 9, "column": 17, "offset": 200},
                    "end": {"line": 9, "column": 22, "offset": 205}, "label": "a similar name"},
                "label": "a similar name"}],
            "help": ["a similar name exists: `Lib.Price.total`"]
        })
    );
    assert_eq!(
        report::message_text(&message),
        "error(notFound): cannot find `Price.totl` in the workspace\n  --> main.bnt:5:23\n  = note: a similar name at Lib/Price.bnt:9:17\n  = help: a similar name exists: `Lib.Price.total`\n"
    );
    // 書き換えを拒む理由は `reason` の欄に入れる
    let mut refused = Message::new(MessageKind::Unrenamable, "cannot rename".to_owned());
    refused.reason = Some("functionContract");
    let value = report::message_value(&refused);
    assert_eq!(value["reason"], "functionContract");
    assert_eq!(value["location"], serde_json::Value::Null);
    assert!(not_found().location.is_none());
    assert!(report::message_value(&not_found()).get("reason").is_none());
    let warning = Message::new(MessageKind::StdlibPrefixedFile, "w".to_owned());
    assert_eq!(
        report::message_text(&warning),
        "warning(stdlibPrefixedFile): w\n"
    );
}

#[test]
fn message_text_escapes_terminal_controls() {
    // 利用者の書いた名前やパスが入る文に端末の制御文字があっても、端末に効かせない
    let mut message = Message::new(
        MessageKind::NotFound,
        "cannot find `a\u{1b}[31mb` in the workspace".to_owned(),
    );
    message.location = Some(location("x\u{7}.bnt", 1, 1, 0, 1));
    message.related.push(Related {
        location: None,
        label: "label\nnext".to_owned(),
    });
    message.help.push("help\u{202e}".to_owned());
    assert_eq!(
        report::message_text(&message),
        "error(notFound): cannot find `a\\u{1B}[31mb` in the workspace\n  --> x\\u{7}.bnt:1:1\n  = note: label\\u{A}next\n  = help: help\\u{202E}\n"
    );
}

struct Scratch(PathBuf);

// 並列に走る試験が同じ時刻に同じタグで作っても、ディレクトリの名前がぶつからないようにする。
static SCRATCH_SERIAL: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

impl Scratch {
    fn new(tag: &str) -> Scratch {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let serial = SCRATCH_SERIAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "benitoite-ide-{tag}-{}-{serial}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir(&path).unwrap();
        Scratch(path)
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.0.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _result = std::fs::remove_dir_all(&self.0);
    }
}

const PRICE: &str = "public function withTax(price: Integer) -> Integer
  return price
end function
";

fn shop() -> Scratch {
    let dir = Scratch::new("shop");
    dir.write(
        "main.bnt",
        "import Lib.Price\n\nfunction main() -> Unit\n  bind x <- Price.withTax(price: 1)\n  ()\nend function\n",
    );
    dir.write("Lib/Price.bnt", PRICE);
    dir.write(
        "Lib/Report.bnt",
        "public function report() -> Integer\n  return 1\nend function\n",
    );
    dir.write("Other/Price.bnt", PRICE);
    dir.write(
        "tests/price_test.bnt",
        "import Lib.Price\n\n@test\nfunction taxed() -> Unit\n  bind x <- Price.withTax(price: 2)\n  ()\nend function\n",
    );
    dir.write(
        "tools/report.bnt",
        "language \"0.0.15\"\n\nfunction main() -> Unit\n  ()\nend function\n",
    );
    dir.write(
        "Benitoite/Foo.bnt",
        "function foo() -> Integer\n  return 1\nend function\n",
    );
    // パッケージの中のファイルは集めない（`test <dir>` と同じ）
    dir.write(
        "vendor/package.bnt",
        "language \"0.0.15\"\npackage Vendor\nend package\n",
    );
    dir.write("vendor/Lib.bnt", PRICE);
    dir
}

#[test]
fn plans_split_module_files_from_entry_files() {
    let dir = shop();
    let plan = workspace::plan(Some(&dir.0)).unwrap();
    assert_eq!(plan.files, 7);
    let keys: Vec<_> = plan
        .entries
        .iter()
        .map(|entry| entry.key.as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "Benitoite/Foo.bnt",
            "main.bnt",
            "tests/price_test.bnt",
            "tools/report.bnt"
        ]
    );
    let workspace = plan.workspace.as_ref().unwrap();
    assert_eq!(
        String::from_utf8(workspace.source.clone()).unwrap(),
        "import Lib.Price as M1\nimport Lib.Report as M2\nimport Other.Price as M3\n"
    );
    assert_eq!(workspace.spec.path, dir.0.join(WORKSPACE_ENTRY_NAME));
    let modules: Vec<_> = workspace
        .imports
        .iter()
        .map(|import| {
            (
                import.alias.as_str(),
                import.module.as_str(),
                import.key.as_str(),
            )
        })
        .collect();
    assert_eq!(
        modules,
        [
            ("M1", "Lib.Price", "Lib/Price.bnt"),
            ("M2", "Lib.Report", "Lib/Report.bnt"),
            ("M3", "Other.Price", "Other/Price.bnt"),
        ]
    );
    // 先頭の段が `Benitoite` のファイルは単独の入口として読み、先頭に警告を付ける
    assert_eq!(plan.messages.len(), 1);
    let warning = plan.messages.first().unwrap();
    assert_eq!(warning.kind, MessageKind::StdlibPrefixedFile);
    let expected = Path::new(&root_text(&dir)).join("Benitoite/Foo.bnt");
    assert_eq!(
        warning.location.as_ref().map(SourcePosition::position),
        Some(format!("{}:1:1", expected.display()))
    );
}

fn root_text(dir: &Scratch) -> String {
    dir.0.display().to_string()
}

#[test]
fn display_paths_follow_the_root_option() {
    let dir = shop();
    let plan = workspace::plan(Some(&dir.0)).unwrap();
    assert_eq!(
        plan.display("Lib/Price.bnt"),
        dir.0.join("Lib/Price.bnt").display().to_string()
    );
    let main = plan
        .entries
        .iter()
        .find(|entry| entry.key == "main.bnt")
        .unwrap();
    assert_eq!(
        main.spec.display_name,
        dir.0.join("main.bnt").display().to_string()
    );
    assert_eq!(main.spec.root, dir.0);
    // `--root` を整えた字面に続ける（重なった `/` と途中の `.` を落とす）
    let written = PathBuf::from(format!("{}/./", dir.0.display()));
    let plan = workspace::plan(Some(&written)).unwrap();
    assert_eq!(
        plan.display("Lib/Price.bnt"),
        dir.0.join("Lib/Price.bnt").display().to_string()
    );
}

#[test]
fn empty_projects_check_the_settings_with_an_empty_workspace_entry() {
    let dir = Scratch::new("empty");
    assert!(workspace::plan(Some(&dir.0)).unwrap().workspace.is_none());
    dir.write(
        "package.bnt",
        "language \"0.0.15\"\npackage Shop\nend package\n",
    );
    let plan = workspace::plan(Some(&dir.0)).unwrap();
    assert_eq!(plan.files, 0);
    assert!(plan.entries.is_empty());
    let workspace = plan.workspace.as_ref().unwrap();
    assert!(workspace.source.is_empty());
    let snapshots = workspace::check_all(&plan).unwrap();
    assert_eq!(snapshots.len(), 1);
    let snapshot = snapshots.first().unwrap();
    assert_eq!(
        snapshot.stage(),
        Stage::Checked,
        "{:?}",
        snapshot.result.diagnostics
    );
}

#[test]
fn every_entry_program_is_checked_and_the_workspace_entry_is_last() {
    let dir = shop();
    let plan = workspace::plan(Some(&dir.0)).unwrap();
    let snapshots = workspace::check_all(&plan).unwrap();
    let entries: Vec<_> = snapshots.iter().map(|s| s.entry.as_deref()).collect();
    assert_eq!(
        entries,
        [
            Some("Benitoite/Foo.bnt"),
            Some("main.bnt"),
            Some("tests/price_test.bnt"),
            Some("tools/report.bnt"),
            None
        ]
    );
    for snapshot in &snapshots {
        // ヘッダを持つ別のスクリプトも入口なので E0909 にならない
        assert_eq!(
            snapshot.stage(),
            Stage::Checked,
            "{:?}",
            snapshot.result.diagnostics
        );
    }
    let workspace = snapshots.last().unwrap();
    assert!(workspace.reads("Lib/Price.bnt"));
    assert!(workspace.reads("Lib/Report.bnt"));
    assert!(workspace.reads("Other/Price.bnt"));
    assert!(!workspace.reads("main.bnt"));
    let test = snapshots.get(2).unwrap();
    assert!(test.reads("tests/price_test.bnt"));
    assert!(test.reads("Lib/Price.bnt"));
    assert!(!test.reads("Lib/Report.bnt"));
}

#[test]
fn one_broken_entry_does_not_stop_the_others() {
    let dir = shop();
    dir.write("tools/report.bnt", "function main( -> Unit\n");
    dir.write(
        "Lib/Report.bnt",
        "public function report() -> Integer\n  return missing\nend function\n",
    );
    let plan = workspace::plan(Some(&dir.0)).unwrap();
    let snapshots = workspace::check_all(&plan).unwrap();
    let stages: Vec<_> = snapshots.iter().map(|s| s.stage()).collect();
    assert_eq!(
        stages,
        [
            Stage::Checked,
            Stage::Checked,
            Stage::Checked,
            Stage::Parse,
            Stage::Resolve
        ]
    );
}

#[test]
fn position_targets_name_workspace_files_from_the_working_directory() {
    let dir = shop();
    let plan = workspace::plan(Some(&dir.0)).unwrap();
    let parent = dir.0.parent().unwrap();
    let base = dir.0.file_name().unwrap().to_string_lossy().into_owned();
    // `--root` を書いても、対象のパスは作業ディレクトリからの相対に読む
    assert_eq!(
        plan.target_file(parent, &format!("{base}/Lib/Price.bnt")),
        Ok("Lib/Price.bnt".to_owned())
    );
    assert_eq!(
        plan.target_file(parent, &format!("{base}/./tools/../main.bnt")),
        Ok("main.bnt".to_owned())
    );
    assert_eq!(
        plan.target_file(
            Path::new("/"),
            &dir.0.join("tests/price_test.bnt").display().to_string()
        ),
        Ok("tests/price_test.bnt".to_owned())
    );
    // 無いファイル、パッケージの中のファイル、根の外のファイル
    for missing in ["Lib/Missing.bnt", "vendor/Lib.bnt", "../outside.bnt"] {
        let path = format!("{base}/{missing}");
        let error = plan.target_file(parent, &path).unwrap_err();
        assert_eq!(error.kind, MessageKind::FileNotInWorkspace);
        assert_eq!(
            error.message,
            format!("file `{path}` is not in the workspace")
        );
        assert_eq!(
            error.help,
            [format!(
                "the workspace is the `.bnt` files under `{}`, collected as `benitoite test` collects a directory",
                dir.0.display()
            )]
        );
    }
}

#[test]
fn positions_outside_the_file_are_reported() {
    let dir = shop();
    let plan = workspace::plan(Some(&dir.0)).unwrap();
    let snapshots = workspace::check_all(&plan).unwrap();
    let snapshot =
        benitoite_core::ide::snapshot::program_for_file(&snapshots, "Lib/Price.bnt", true).unwrap();
    assert_eq!(snapshot.entry, None);
    let source = snapshot.source("Lib/Price.bnt").unwrap();
    // 2 行目の `return` の `r`
    assert_eq!(
        workspace::Plan::check_position(source, "Lib/Price.bnt", 2, Some(3)).map(|pos| pos.0),
        Ok(53)
    );
    let error = workspace::Plan::check_position(source, "Lib/Price.bnt", 2, Some(40)).unwrap_err();
    assert_eq!(error.kind, MessageKind::NoNameAtPosition);
    assert_eq!(
        error.message,
        "line 2, column 40 is outside `Lib/Price.bnt`"
    );
    let error = workspace::Plan::check_position(source, "Lib/Price.bnt", 9, None).unwrap_err();
    assert_eq!(error.message, "line 9 is outside `Lib/Price.bnt`");
}

// 作業ディレクトリ `base` から根を三つの書き方で指し、鍵と表示のパスと、検査の後のソースの名前を確かめる。
#[test]
fn relative_roots_keep_every_file_and_display_from_the_written_root() {
    let dir = Scratch::new("relative");
    let shop = shop();
    let base = dir.0.join("work");
    std::fs::create_dir(&base).unwrap();
    let link = dir.0.join("shop");
    std::fs::rename(&shop.0, &link).unwrap();
    // `shop` の Drop が消すディレクトリを、`dir` の下に移したので作り直しておく
    std::fs::create_dir(&shop.0).unwrap();
    let cases: [(&Path, Option<&str>, &str); 3] = [
        (&base, Some("../shop"), "../shop/Lib/Price.bnt"),
        (&dir.0, Some("./shop/"), "shop/Lib/Price.bnt"),
        (&link, None, "Lib/Price.bnt"),
    ];
    for (cwd, root, shown) in cases {
        let plan = workspace::plan_from(cwd, root.map(Path::new)).unwrap();
        assert_eq!(plan.files, 7, "{root:?}");
        let keys: Vec<_> = plan.entries.iter().map(|e| e.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "Benitoite/Foo.bnt",
                "main.bnt",
                "tests/price_test.bnt",
                "tools/report.bnt"
            ],
            "{root:?}"
        );
        let workspace = plan.workspace.as_ref().unwrap();
        let modules: Vec<_> = workspace.imports.iter().map(|i| i.key.as_str()).collect();
        assert_eq!(
            modules,
            ["Lib/Price.bnt", "Lib/Report.bnt", "Other/Price.bnt"],
            "{root:?}"
        );
        assert_eq!(plan.display("Lib/Price.bnt"), shown);
        // 表示のパスは、そのまま位置の形の対象に渡せる
        assert_eq!(
            plan.target_file(cwd, shown).unwrap(),
            "Lib/Price.bnt",
            "{root:?}"
        );
        let main = plan.entries.iter().find(|e| e.key == "main.bnt").unwrap();
        assert_eq!(
            main.spec.display_name,
            shown.replace("Lib/Price.bnt", "main.bnt")
        );
        let snapshots = workspace::check_all(&plan).unwrap();
        for snapshot in &snapshots {
            assert_eq!(
                snapshot.stage(),
                Stage::Checked,
                "{root:?}: {:?}",
                snapshot.result.diagnostics
            );
        }
        for snapshot in snapshots.iter().filter(|s| s.reads("Lib/Price.bnt")) {
            assert_eq!(
                snapshot.source("Lib/Price.bnt").unwrap().name(),
                shown,
                "{root:?} {:?}",
                snapshot.entry
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn symbolic_links_are_skipped_with_a_reason_and_test_and_fmt_collect_the_same_files() {
    let dir = shop();
    let outside = Scratch::new("outside");
    outside.write("Far.bnt", PRICE);
    std::os::unix::fs::symlink(dir.0.join("Lib/Price.bnt"), dir.0.join("Lib/Alias.bnt")).unwrap();
    std::os::unix::fs::symlink(&outside.0, dir.0.join("Linked")).unwrap();
    std::os::unix::fs::symlink(dir.0.join("missing.bnt"), dir.0.join("tests/broken.bnt")).unwrap();
    // `.bnt` で終わらず、ディレクトリを指さないリンクは、`ide` の対象でもないので示さない
    std::os::unix::fs::symlink(dir.0.join("main.bnt"), dir.0.join("notes.txt")).unwrap();
    let plan = workspace::plan(Some(&dir.0)).unwrap();
    assert_eq!(plan.files, 7);
    let shown = |relative: &str| dir.0.join(relative).display().to_string();
    assert_eq!(
        plan.skipped,
        [
            report::Skipped {
                path: shown("Lib/Alias.bnt"),
                reason: "symlink"
            },
            report::Skipped {
                path: shown("Linked"),
                reason: "symlink"
            },
            report::Skipped {
                path: shown("tests/broken.bnt"),
                reason: "symlink"
            },
        ]
    );
    // `test` と `fmt` の集めるファイルは、リンクを含まないまま変わらない
    let expected: Vec<PathBuf> = [
        "Benitoite/Foo.bnt",
        "Lib/Price.bnt",
        "Lib/Report.bnt",
        "Other/Price.bnt",
        "main.bnt",
        "tests/price_test.bnt",
        "tools/report.bnt",
    ]
    .iter()
    .map(|name| dir.0.join(name))
    .collect();
    let test =
        super::super::args::collect_bnt_files(&dir.0, super::super::args::PathTool::Test).unwrap();
    assert_eq!(test.paths, expected);
    let mut formatted = expected.clone();
    formatted.push(dir.0.join("vendor/Lib.bnt"));
    formatted.push(dir.0.join("vendor/package.bnt"));
    formatted.sort();
    assert_eq!(super::super::args::bnt_files(&dir.0).unwrap(), formatted);
}

// 依存を読めなかったときと、依存のハッシュが合わないときに、仮の入口が読まなかったモジュールの
// ファイルを理由ごとに示す。
#[test]
fn module_files_skipped_by_dependency_failures_have_reasons() {
    use benitoite_core::ide::MessageKind;

    // 依存 `Dep` のディレクトリが無いので読めず、`Dep/Foo.bnt` の `import` は黙って読まれない
    let dir = shop();
    dir.write(
        "package.bnt",
        "dependency Dep\npath \"missing\"\nend dependency\n",
    );
    dir.write(
        "Dep/Foo.bnt",
        "public function foo() -> Integer\n  return 1\nend function\n",
    );
    let plan = workspace::plan(Some(&dir.0)).unwrap();
    let snapshots = workspace::check_all(&plan).unwrap();
    let skips = plan.skipped_after_check(&snapshots);
    let foo = plan.display("Dep/Foo.bnt");
    assert_eq!(
        skips.skipped,
        [report::Skipped {
            path: foo.clone(),
            reason: workspace::SKIPPED_DEPENDENCY_ALIAS,
        }]
    );
    let [message] = skips.messages.as_slice() else {
        panic!("{:?}", skips.messages);
    };
    assert_eq!(message.kind, MessageKind::DependencyAliasFailed);
    assert!(message.message.contains("`Dep`"), "{}", message.message);
    assert_eq!(message.location, Some(workspace::file_start(&foo)));
    // 同じ根の、依存と関係の無いモジュールのファイルは読まれる
    let virtual_entry = snapshots.iter().find(|s| s.entry.is_none()).unwrap();
    assert!(virtual_entry.files.contains_key("Lib/Price.bnt"));
    assert_eq!(skips.hash_note, None);

    // 依存のハッシュが合わなければ、全てのモジュールのファイルを読まず、W1103 を付けない
    // （依存は `deps/dep` に置く。`dep` に置くと、名前の大文字と小文字を区別しないファイルシステムでは
    // `Dep` と同じディレクトリになる）
    let dir = shop();
    dir.write(
        "deps/dep/package.bnt",
        "language \"0.0.15\"\npackage Sample\nend package\n",
    );
    dir.write(
        "package.bnt",
        &format!(
            "dependency Dep\npath \"deps/dep\"\nhash \"sha256:{}\"\nend dependency\n",
            "0".repeat(64)
        ),
    );
    dir.write(
        "Dep/Foo.bnt",
        "public function foo() -> Integer\n  return 1\nend function\n",
    );
    let plan = workspace::plan(Some(&dir.0)).unwrap();
    let snapshots = workspace::check_all(&plan).unwrap();
    let skips = plan.skipped_after_check(&snapshots);
    assert!(skips.messages.is_empty(), "{:?}", skips.messages);
    let reasons: Vec<(String, &str)> = skips
        .skipped
        .iter()
        .map(|skipped| (skipped.path.clone(), skipped.reason))
        .collect();
    let keys = [
        "Dep/Foo.bnt",
        "Lib/Price.bnt",
        "Lib/Report.bnt",
        "Other/Price.bnt",
    ];
    let modules: Vec<&str> = plan
        .workspace
        .iter()
        .flat_map(|workspace| &workspace.imports)
        .map(|import| import.key.as_str())
        .collect();
    assert_eq!(modules, keys);
    let expected: Vec<(String, &str)> = keys
        .iter()
        .map(|key| (plan.display(key), workspace::SKIPPED_HASH_MISMATCH))
        .collect();
    assert_eq!(reasons, expected);
    assert_eq!(
        skips.hash_note.as_deref(),
        Some("`ide` did not read the module files of the workspace (4 files)")
    );

    // 依存を読めるときは何も読み飛ばさない
    let dir = shop();
    assert_eq!(
        workspace::plan(Some(&dir.0)).unwrap().skipped_after_check(
            &workspace::check_all(&workspace::plan(Some(&dir.0)).unwrap()).unwrap()
        ),
        workspace::CheckedSkips::default()
    );
}

#[test]
fn a_module_file_at_the_root_named_after_a_failed_dependency_is_skipped() {
    use benitoite_core::ide::MessageKind;

    // 根の直下の `Dep.bnt`（モジュール `Dep`）の `import` も、読めなかった依存の別名で始まるので読まれない
    let dir = shop();
    dir.write(
        "package.bnt",
        "dependency Dep\npath \"missing\"\nend dependency\n",
    );
    dir.write(
        "Dep.bnt",
        "public function foo() -> Integer\n  return 1\nend function\n",
    );
    let plan = workspace::plan(Some(&dir.0)).unwrap();
    let snapshots = workspace::check_all(&plan).unwrap();
    let skips = plan.skipped_after_check(&snapshots);
    let dep = plan.display("Dep.bnt");
    assert_eq!(
        skips.skipped,
        [report::Skipped {
            path: dep.clone(),
            reason: workspace::SKIPPED_DEPENDENCY_ALIAS,
        }]
    );
    let [message] = skips.messages.as_slice() else {
        panic!("{:?}", skips.messages);
    };
    assert_eq!(message.kind, MessageKind::DependencyAliasFailed);
    assert!(message.message.contains("`Dep`"), "{}", message.message);
    assert_eq!(message.location, Some(workspace::file_start(&dep)));
}

// 集めた後に消えたモジュールのファイルの E0318 は、仮の入口の `import` の行から、そのファイルの
// 先頭に移す。モジュールのファイルの中の誤りは、そのまま示す。
#[test]
fn errors_of_the_workspace_entry_move_to_the_module_file() {
    use benitoite_core::diag::DiagCode;
    use benitoite_core::ide::LineColumn;

    let dir = shop();
    dir.write("Lib/Report.bnt", "public const total: Integer = missing\n");
    let plan = workspace::plan(Some(&dir.0)).unwrap();
    std::fs::remove_file(dir.0.join("Lib/Price.bnt")).unwrap();
    let snapshots = workspace::check_all(&plan).unwrap();
    let virtual_entry = snapshots.iter().find(|s| s.entry.is_none()).unwrap();
    let handled: Vec<(Option<DiagCode>, workspace::Relocation)> = virtual_entry
        .result
        .diagnostics
        .iter()
        .map(|diagnostic| (diagnostic.code, plan.relocation(virtual_entry, diagnostic)))
        .collect();
    let start = LineColumn {
        line: 1,
        column: 1,
        offset: 0,
    };
    let moved = workspace::Relocation::Moved {
        key: "Lib/Price.bnt".to_owned(),
        note: super::text::RELOCATED_FROM_WORKSPACE_ENTRY,
    };
    assert!(
        handled.contains(&(Some(DiagCode::E0318), moved)),
        "{handled:?}"
    );
    // 移した先の位置は、そのファイルの先頭である
    assert_eq!(
        plan.moved_position("Lib/Price.bnt"),
        benitoite_core::ide::SourcePosition {
            file: plan.display("Lib/Price.bnt"),
            start,
            end: start,
        }
    );
    assert!(
        handled.iter().all(|(code, handling)| match code {
            Some(DiagCode::E0318) => matches!(handling, workspace::Relocation::Moved { .. }),
            _ => *handling == workspace::Relocation::Kept,
        }),
        "{handled:?}"
    );
}

// テキストの集計とハッシュの不一致の注記は、数が 1 のときだけ単数の語にする。
#[test]
fn counts_in_texts_are_singular_only_for_one() {
    use super::diagnostics::counted;
    use super::text::{ERRORS_MANY, ERRORS_ONE, WARNINGS_MANY, WARNINGS_ONE};
    assert_eq!(counted(0, ERRORS_ONE, ERRORS_MANY), "0 errors");
    assert_eq!(counted(1, ERRORS_ONE, ERRORS_MANY), "1 error");
    assert_eq!(counted(2, ERRORS_ONE, ERRORS_MANY), "2 errors");
    assert_eq!(counted(1, WARNINGS_ONE, WARNINGS_MANY), "1 warning");
    assert_eq!(counted(3, WARNINGS_ONE, WARNINGS_MANY), "3 warnings");
    let dir = Scratch::new("one-file");
    dir.write(
        "deps/dep/package.bnt",
        "language \"0.0.15\"\npackage Sample\nend package\n",
    );
    dir.write(
        "package.bnt",
        &format!(
            "dependency Dep\npath \"deps/dep\"\nhash \"sha256:{}\"\nend dependency\n",
            "0".repeat(64)
        ),
    );
    dir.write("Lib/Price.bnt", PRICE);
    let plan = workspace::plan(Some(&dir.0)).unwrap();
    let snapshots = workspace::check_all(&plan).unwrap();
    assert_eq!(
        plan.skipped_after_check(&snapshots).hash_note.as_deref(),
        Some("`ide` did not read the module files of the workspace (1 file)")
    );
}

// 途中で止まったプログラムの注記は、検査したプログラムが一つなら数を並べず単数にする。
#[test]
fn the_note_on_stopped_programs_is_singular_for_one_program() {
    use super::diagnostics::incomplete_note;
    let tail = "stopped before the last stage (earliest: `resolve`), so diagnostics of later stages are missing\n";
    assert_eq!(
        incomplete_note(1, 1, Stage::Resolve),
        format!("note: 1 program {tail}")
    );
    assert_eq!(
        incomplete_note(1, 3, Stage::Resolve),
        format!("note: 1 of 3 programs {tail}")
    );
    assert_eq!(
        incomplete_note(2, 3, Stage::Resolve),
        format!("note: 2 of 3 programs {tail}")
    );
}

#[test]
fn the_hover_head_drops_the_visibility_after_the_extensible_line() {
    use super::hover::without_visibility;
    assert_eq!(
        without_visibility("@extensible\npublic data Shape\n  Circle(Integer)\nend data"),
        "@extensible\ndata Shape\n  Circle(Integer)\nend data"
    );
    assert_eq!(
        without_visibility("@extensible\npublic(package) record Point\n  x: Integer\nend record"),
        "@extensible\nrecord Point\n  x: Integer\nend record"
    );
    assert_eq!(
        without_visibility("@opaque\npublic data Money\n  Money(Integer)\nend data"),
        "data Money\n  Money(Integer)\nend data"
    );
    assert_eq!(
        without_visibility("public function f() -> Integer"),
        "function f() -> Integer"
    );
    // 公開の水準の語で始まる名前は語として除かない
    assert_eq!(
        without_visibility("function publicName() -> Integer"),
        "function publicName() -> Integer"
    );
}

// 読むたびに中身が変わり、`..` を含むパスを正規化する読み込み。
struct ChangingFs {
    reads: std::sync::Mutex<u32>,
}

impl benitoite_core::modules::ModuleFs for ChangingFs {
    fn read_file(&self, _path: &Path) -> std::io::Result<Vec<u8>> {
        let mut count = self.reads.lock().unwrap();
        *count += 1;
        Ok(format!("function f() -> Integer\n  return {count}\nend function\n").into_bytes())
    }

    fn list_dir(&self, _dir: &Path) -> std::io::Result<Vec<benitoite_core::modules::DirEntryName>> {
        Ok(Vec::new())
    }

    fn canonicalize(&self, path: &Path) -> std::io::Result<PathBuf> {
        let mut out = PathBuf::new();
        for part in path.components() {
            match part {
                std::path::Component::ParentDir => {
                    out.pop();
                }
                other @ (std::path::Component::Prefix(_)
                | std::path::Component::RootDir
                | std::path::Component::CurDir
                | std::path::Component::Normal(_)) => out.push(other),
            }
        }
        Ok(out)
    }
}

#[test]
fn recorded_reads_use_canonical_paths_and_find_changed_files() {
    use benitoite_core::modules::ModuleFs;
    let inner = ChangingFs {
        reads: std::sync::Mutex::new(0),
    };
    let reads = std::sync::Mutex::new(workspace::ReadFiles::default());
    let fs = workspace::RecordingFs {
        inner: &inner,
        overlay: None,
        reads: &reads,
    };
    // 同じファイルを二つの書き方で読むと、正規化したパスの一つの記録になり、二度目の中身の違いが残る
    fs.read_file(Path::new("/w/Lib/Price.bnt")).unwrap();
    fs.read_file(Path::new("/w/Lib/../Lib/Price.bnt")).unwrap();
    let reads = reads.into_inner().unwrap();
    assert_eq!(
        reads.files.keys().cloned().collect::<Vec<_>>(),
        vec![PathBuf::from("/w/Lib/Price.bnt")]
    );
    assert_eq!(
        reads.changed.iter().cloned().collect::<Vec<_>>(),
        vec![PathBuf::from("/w/Lib/Price.bnt")]
    );
}

// 書き込みの試験の小さなワークスペース（入口一つとモジュール二つ）。
fn rename_workspace() -> Scratch {
    let dir = Scratch::new("rename");
    dir.write(
        "main.bnt",
        "import Lib.Alpha\nimport Lib.Beta\n\nfunction main() -> Unit\n  bind a <- Alpha.one() + Beta.two()\nend function\n",
    );
    dir.write(
        "Lib/Alpha.bnt",
        "public function one() -> Integer\n  return 1\nend function\n",
    );
    dir.write(
        "Lib/Beta.bnt",
        "public function two() -> Integer\n  return 2\nend function\n",
    );
    dir
}

fn edits_of(
    dir: &Scratch,
    key: &str,
    before: &str,
    after: &str,
) -> benitoite_core::ide::rename::FileEdits {
    let source = std::fs::read(dir.0.join(key)).unwrap();
    let text = String::from_utf8(source.clone()).unwrap();
    let start = u32::try_from(text.find(before).unwrap()).unwrap();
    benitoite_core::ide::rename::FileEdits {
        key: key.to_owned(),
        source,
        edits: vec![benitoite_core::ide::rename::Edit {
            start,
            end: start + u32::try_from(before.len()).unwrap(),
            before: before.to_owned(),
            after: after.to_owned(),
        }],
    }
}

fn checked_of(dir: &Scratch) -> super::query::Checked {
    super::query::Checked {
        plan: workspace::plan(Some(&dir.0)).unwrap(),
        snapshots: Vec::new(),
    }
}

// ディレクトリの中に、置き換えの一時ファイル（`.<名前>.rename-<番号>`）が残っていないか。
fn temps_in(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(temps_in(&path));
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with('.') && name.contains(".rename-"))
        {
            found.push(path);
        }
    }
    found
}

#[test]
fn rename_writes_all_files_and_keeps_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let dir = rename_workspace();
    let alpha = dir.0.join("Lib/Alpha.bnt");
    std::fs::set_permissions(&alpha, std::fs::Permissions::from_mode(0o640)).unwrap();
    let files = vec![
        edits_of(&dir, "Lib/Alpha.bnt", "one", "first"),
        edits_of(&dir, "main.bnt", "one", "first"),
    ];
    super::rename::write_files(&checked_of(&dir), &files)
        .ok()
        .unwrap();
    for file in &files {
        assert_eq!(
            std::fs::read(dir.0.join(&file.key)).unwrap(),
            file.rewritten()
        );
    }
    assert_eq!(
        std::fs::metadata(&alpha).unwrap().permissions().mode() & 0o777,
        0o640
    );
    assert!(temps_in(&dir.0).is_empty());
}

#[test]
fn rename_writes_nothing_when_a_file_cannot_be_replaced() {
    use std::os::unix::fs::PermissionsExt;
    let dir = rename_workspace();
    // 二つ目のファイルは持ち主の書き込みの許可が無い。一つ目を置き換える前に、全ての一時ファイルを書く段で止まる
    let beta = dir.0.join("Lib/Beta.bnt");
    std::fs::set_permissions(&beta, std::fs::Permissions::from_mode(0o444)).unwrap();
    let files = vec![
        edits_of(&dir, "Lib/Alpha.bnt", "one", "first"),
        edits_of(&dir, "Lib/Beta.bnt", "two", "second"),
    ];
    let failure = super::rename::write_files(&checked_of(&dir), &files)
        .err()
        .unwrap();
    assert!(failure.file.ends_with("Lib/Beta.bnt"), "{}", failure.file);
    assert!(
        failure.reason.contains("no write permission"),
        "{}",
        failure.reason
    );
    assert!(failure.temps_left.is_empty());
    assert!(!failure.replaced);
    for file in &files {
        assert_eq!(std::fs::read(dir.0.join(&file.key)).unwrap(), file.source);
    }
    assert!(temps_in(&dir.0).is_empty());
    std::fs::set_permissions(&beta, std::fs::Permissions::from_mode(0o644)).unwrap();
}

#[test]
fn rename_refuses_hard_links_and_links_outside_the_root() {
    let dir = rename_workspace();
    let outside = Scratch::new("rename-outside");
    outside.write(
        "Beta.bnt",
        "public function two() -> Integer\n  return 2\nend function\n",
    );
    std::fs::hard_link(
        dir.0.join("Lib/Alpha.bnt"),
        outside.0.join("Alpha-link.bnt"),
    )
    .unwrap();
    let files = vec![edits_of(&dir, "Lib/Alpha.bnt", "one", "first")];
    let failure = super::rename::write_files(&checked_of(&dir), &files)
        .err()
        .unwrap();
    assert!(failure.reason.contains("hard link"), "{}", failure.reason);
    std::fs::remove_file(dir.0.join("Lib/Beta.bnt")).unwrap();
    std::os::unix::fs::symlink(outside.0.join("Beta.bnt"), dir.0.join("Lib/Beta.bnt")).unwrap();
    let source = std::fs::read(outside.0.join("Beta.bnt")).unwrap();
    let files = vec![edits_of(&dir, "Lib/Beta.bnt", "two", "second")];
    let failure = super::rename::write_files(&checked_of(&dir), &files)
        .err()
        .unwrap();
    assert!(
        failure.reason.contains("outside the workspace"),
        "{}",
        failure.reason
    );
    assert_eq!(std::fs::read(outside.0.join("Beta.bnt")).unwrap(), source);
    assert!(temps_in(&dir.0).is_empty());
}

#[test]
fn rename_finds_files_added_removed_and_changed_after_the_check() {
    let dir = rename_workspace();
    dir.write(
        "tools/report.bnt",
        "function main() -> Unit\n  bind a <- 1\nend function\n",
    );
    dir.write(
        "vendor/money/package.bnt",
        "language \"0.0.15\"\npackage Money\nend package\n",
    );
    dir.write(
        "vendor/money/Calc.bnt",
        "public function five() -> Integer\n  return 5\nend function\n",
    );
    dir.write(
        "tools/money.bnt",
        "dependency Money\n  path \"vendor/money\"\nend dependency\n\nimport Money.Calc\n\nfunction main() -> Unit\n  bind a <- Calc.five()\nend function\n",
    );
    let plan = workspace::plan(Some(&dir.0)).unwrap();
    let (_, reads) = workspace::check_all_recorded(&plan, true, false, None).unwrap();
    let checked = super::query::Checked {
        plan,
        snapshots: Vec::new(),
    };
    let root = Some(dir.0.as_path());
    let base = Path::new("");
    assert_eq!(
        super::rename::workspace_changes(base, root, &checked, &reads),
        Vec::<String>::new()
    );
    // 書き換えないファイルの中身の変化（依存のパッケージのファイルを含む）、足したファイル、消したファイル
    dir.write(
        "Lib/Beta.bnt",
        "public function two() -> Integer\n  return 3\nend function\n",
    );
    dir.write(
        "vendor/money/Calc.bnt",
        "public function five() -> Integer\n  return 6\nend function\n",
    );
    dir.write(
        "Lib/Gamma.bnt",
        "public function three() -> Integer\n  return 3\nend function\n",
    );
    std::fs::remove_file(dir.0.join("tools/report.bnt")).unwrap();
    let changes = super::rename::workspace_changes(base, root, &checked, &reads);
    let has = |prefix: &str, file: &str| {
        changes
            .iter()
            .any(|change| change.starts_with(prefix) && change.contains(file))
    };
    assert!(has("file added", "Lib/Gamma.bnt"), "{changes:?}");
    assert!(has("file removed", "tools/report.bnt"), "{changes:?}");
    assert!(has("file changed", "Lib/Beta.bnt"), "{changes:?}");
    assert!(has("file changed", "vendor/money/Calc.bnt"), "{changes:?}");
    assert!(has("cannot read", "tools/report.bnt"), "{changes:?}");
}

#[test]
fn rename_finds_a_root_config_added_or_removed_after_the_check() {
    for added in [true, false] {
        let dir = rename_workspace();
        if !added {
            dir.write(
                "package.bnt",
                "language \"0.0.15\"\npackage Shop\nend package\n",
            );
        }
        let plan = workspace::plan(Some(&dir.0)).unwrap();
        let (_, reads) = workspace::check_all_recorded(&plan, true, false, None).unwrap();
        let checked = super::query::Checked {
            plan,
            snapshots: Vec::new(),
        };
        if added {
            dir.write(
                "package.bnt",
                "language \"0.0.15\"\npackage Shop\nend package\n",
            );
        } else {
            std::fs::remove_file(dir.0.join("package.bnt")).unwrap();
        }
        let changes = super::rename::workspace_changes(
            Path::new(""),
            Some(dir.0.as_path()),
            &checked,
            &reads,
        );
        let prefix = if added { "file added" } else { "file removed" };
        assert!(
            changes
                .iter()
                .any(|change| change.starts_with(prefix) && change.contains("package.bnt")),
            "{changes:?}"
        );
    }
}

// 三つのファイルの書き込みで、二つ目の置き換えを失敗させる。`restore` が成功するかを選ぶ。
fn failing_second_replacement(
    restore_works: bool,
) -> (
    Scratch,
    Vec<benitoite_core::ide::rename::FileEdits>,
    super::rename::WriteFailure,
) {
    use crate::cli::tools::formatter::{ReplaceFailure, Replacement, prepare_replacement};
    use std::os::unix::fs::PermissionsExt;
    let dir = rename_workspace();
    std::fs::set_permissions(
        dir.0.join("Lib/Alpha.bnt"),
        std::fs::Permissions::from_mode(0o640),
    )
    .unwrap();
    let files = vec![
        edits_of(&dir, "Lib/Alpha.bnt", "one", "first"),
        edits_of(&dir, "Lib/Beta.bnt", "two", "second"),
        edits_of(&dir, "main.bnt", "one", "first"),
    ];
    let commit = |replacement: Replacement| {
        if replacement.target().ends_with("Lib/Beta.bnt") {
            let temp_left = replacement.discard();
            return Err(ReplaceFailure {
                error: std::io::Error::other("injected replacement failure"),
                temp_left,
            });
        }
        replacement.commit()
    };
    let restore = move |path: &Path, content: &[u8]| {
        if restore_works {
            prepare_replacement(path, content, "rename").and_then(Replacement::commit)
        } else {
            Err(ReplaceFailure {
                error: std::io::Error::other("injected restore failure"),
                temp_left: Some(path.with_file_name(".Alpha.bnt.rename-left")),
            })
        }
    };
    let failure = super::rename::write_files_with(&checked_of(&dir), &files, &commit, &restore)
        .err()
        .unwrap();
    (dir, files, failure)
}

#[test]
fn rename_restores_replaced_files_when_a_later_replacement_fails() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, files, failure) = failing_second_replacement(true);
    assert!(failure.file.ends_with("Lib/Beta.bnt"), "{}", failure.file);
    assert_eq!(failure.reason, "injected replacement failure");
    assert!(failure.replaced);
    assert!(failure.not_restored.is_empty());
    assert!(failure.temps_left.is_empty(), "{:?}", failure.temps_left);
    // 一つ目は元の中身と許可に戻り、三つ目は置き換えず一時ファイルも消えた
    for file in &files {
        assert_eq!(
            std::fs::read(dir.0.join(&file.key)).unwrap(),
            file.source,
            "{}",
            file.key
        );
    }
    assert_eq!(
        std::fs::metadata(dir.0.join("Lib/Alpha.bnt"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o640
    );
    assert!(temps_in(&dir.0).is_empty());
    let message = super::rename::write_failed_message(failure);
    assert_eq!(
        message.help,
        vec![super::text::RENAME_RESTORED_HELP.to_owned()]
    );
}

#[test]
fn rename_reports_files_it_could_not_restore() {
    let (dir, files, failure) = failing_second_replacement(false);
    assert!(failure.replaced);
    assert_eq!(failure.not_restored.len(), 1);
    let (file, reason) = &failure.not_restored[0];
    assert!(file.ends_with("Lib/Alpha.bnt"), "{file}");
    assert_eq!(reason, "injected restore failure");
    assert_eq!(failure.temps_left.len(), 1);
    assert!(failure.temps_left[0].ends_with(".Alpha.bnt.rename-left"));
    // 戻せなかった一つ目は書き換えたまま、二つ目と三つ目は元のまま
    assert_eq!(
        std::fs::read(dir.0.join("Lib/Alpha.bnt")).unwrap(),
        files[0].rewritten()
    );
    assert_eq!(
        std::fs::read(dir.0.join("Lib/Beta.bnt")).unwrap(),
        files[1].source
    );
    assert_eq!(
        std::fs::read(dir.0.join("main.bnt")).unwrap(),
        files[2].source
    );
    assert!(temps_in(&dir.0).is_empty());
    let message = super::rename::write_failed_message(failure);
    assert!(message.help.is_empty());
    let labels: Vec<&str> = message.related.iter().map(|r| r.label.as_str()).collect();
    assert!(
        labels
            .iter()
            .any(|label| label.contains("could not restore")
                && label.contains("injected restore failure")),
        "{labels:?}"
    );
    assert!(
        labels
            .iter()
            .any(|label| label.contains("temporary file left")),
        "{labels:?}"
    );
}

#[test]
fn help_shows_every_operation_and_its_options() {
    let all = super::help::usage(None);
    assert!(all.starts_with("Usage:\n"), "{all}");
    for operation in super::args::OPERATIONS {
        let line = format!("  benitoite ide {} ", operation.name());
        assert!(all.contains(&line), "{line}");
        let one = super::help::usage(Some(operation));
        assert!(one.starts_with(&format!("Usage:\n{line}")), "{one}");
        assert_eq!(one.contains("--limit=<n>"), operation.lists(), "{one}");
        assert!(one.contains("--root=<dir>"), "{one}");
    }
}
