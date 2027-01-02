//! `ide` の報告の共通の欄と、`ide` 自身の誤りと警告の描画。
//!
//! JSON は、LF で終わる一つのオブジェクトを標準出力に書く（`skill list --format=json` と同じく
//! JSON Lines にしない）。欄の順は約束に含めない。`ide` 自身の誤りと警告は処理系の診断の表に載せず、
//! `messages` の欄に機械で読める `kind` で入れる。

use benitoite_core::diag::render::escape_terminal_controls;
use benitoite_core::ide::{Message, Severity, SourcePosition, Stage, Status};
use benitoite_vm::runtime::run::{EXIT_CHECK, EXIT_INTERNAL, EXIT_OK};
use serde_json::{Value, json};

use crate::cli::{CliEnv, build_info};

use super::text;

/// 報告の状態ごとの終了状態。書き込みの失敗は書く側が 1 にする。
pub fn exit_code(status: Status) -> u8 {
    match status {
        Status::Ok => EXIT_OK,
        Status::QueryError | Status::CheckError | Status::UsageError => EXIT_CHECK,
        Status::InternalError => EXIT_INTERNAL,
    }
}

/// 入口のプログラム一つの要約（`workspace.entries` の要素）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EntrySummary {
    /// 入口のファイルの表示のパス。仮の入口は `None`
    pub path: Option<String>,
    pub stage: Stage,
}

/// 読み飛ばしたファイル（`workspace.skipped` の要素）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Skipped {
    pub path: String,
    pub reason: &'static str,
}

/// `workspace` の欄。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct WorkspaceSummary {
    pub root: String,
    pub files: usize,
    pub entries: Vec<EntrySummary>,
    pub skipped: Vec<Skipped>,
}

/// 一覧の操作の `page` の欄。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Page {
    pub offset: u64,
    pub limit: u64,
    pub total: u64,
}

/// 全ての操作に共通の報告。操作ごとの形は `results`・`target`・`summary` の値で持つ。
#[derive(Clone, PartialEq, Debug)]
pub struct Report {
    pub kind: &'static str,
    pub status: Status,
    pub complete: bool,
    pub stage: Option<Stage>,
    pub workspace: Option<WorkspaceSummary>,
    pub target: Value,
    pub results: Vec<Value>,
    pub summary: Value,
    pub page: Option<Page>,
    pub diagnostics: Vec<Value>,
    pub messages: Vec<Message>,
}

impl Report {
    /// 共通の欄を持つ JSON のオブジェクト。
    pub fn to_json(&self) -> Value {
        json!({
            "schemaVersion": 1,
            "kind": self.kind,
            "producer": build_info::producer(),
            "status": self.status.as_str(),
            "complete": self.complete,
            "stage": self.stage.map(Stage::as_str),
            "workspace": self.workspace.as_ref().map(workspace_value),
            "target": self.target,
            "results": self.results,
            "summary": self.summary,
            "page": self.page.map(page_value),
            "diagnostics": self.diagnostics,
            "messages": self.messages.iter().map(message_value).collect::<Vec<_>>(),
        })
    }
}

/// 使い方の誤りの報告。診断は位置と符号を持たず、`message` に説明を置く
/// （`check --report=json` の使い方の誤りと同じ形）。
pub fn usage_report(kind: &'static str, detail: &str) -> Report {
    Report {
        kind,
        status: Status::UsageError,
        complete: false,
        stage: None,
        workspace: None,
        target: Value::Null,
        results: Vec::new(),
        summary: Value::Null,
        page: None,
        diagnostics: vec![json!({
            "kind": "check", "severity": "error", "code": null,
            "message": detail, "primary": null, "secondary": [], "notes": [], "helps": []
        })],
        messages: Vec::new(),
    }
}

/// 報告を JSON の一行として標準出力に書き、終了状態を返す。
pub fn write_json(env: &CliEnv, report: &Report, status: Status) -> u8 {
    let line = format!("{}\n", report.to_json());
    let written = crate::cli::write_plain(&env.stdout, &line);
    if written == EXIT_OK {
        exit_code(status)
    } else {
        written
    }
}

fn workspace_value(workspace: &WorkspaceSummary) -> Value {
    json!({
        "root": workspace.root,
        "files": workspace.files,
        "entries": workspace.entries.iter().map(|entry| json!({
            "path": entry.path, "stage": entry.stage.as_str()
        })).collect::<Vec<_>>(),
        "skipped": workspace.skipped.iter().map(|skipped| json!({
            "path": skipped.path, "reason": skipped.reason
        })).collect::<Vec<_>>(),
    })
}

fn page_value(page: Page) -> Value {
    json!({
        "offset": page.offset,
        "limit": page.limit,
        "total": page.total,
        "truncated": page.offset.saturating_add(page.limit) < page.total,
    })
}

/// 診断の JSON と同じ位置の形（設計書 02-10「JSON format」）。
pub fn location_value(location: &SourcePosition, label: &str) -> Value {
    json!({
        "file": location.file,
        "start": {"line": location.start.line, "column": location.start.column, "offset": location.start.offset},
        "end": {"line": location.end.line, "column": location.end.column, "offset": location.end.offset},
        "label": label,
    })
}

/// `messages` の要素。
pub fn message_value(message: &Message) -> Value {
    let mut value = json!({
        "severity": message.severity().as_str(),
        "kind": message.kind.as_str(),
        "message": message.message,
        "location": message.location.as_ref().map(|location| location_value(location, "")),
        "position": message.location.as_ref().map(SourcePosition::position),
        "related": message.related.iter().map(|related| json!({
            "position": related.location.as_ref().map(SourcePosition::position),
            "location": related.location.as_ref().map(|location| location_value(location, &related.label)),
            "label": related.label,
        })).collect::<Vec<_>>(),
        "help": message.help,
    });
    if let (Some(reason), Some(object)) = (message.reason, value.as_object_mut()) {
        object.insert("reason".to_owned(), Value::from(reason));
    }
    value
}

/// テキストの形式の誤りと警告。見出しの符号の所に `kind` を括弧で書く（`error(notFound): ...`）。
/// 文と位置には利用者の書いた名前やパスが入るので、既存の診断の描画と同じく端末の制御文字を逃がす
/// （設計書 02-10「Text format」）。
pub fn message_text(message: &Message) -> String {
    let severity = match message.severity() {
        Severity::Error => "error",
        Severity::Warning => "warning",
    };
    let mut out = text::MESSAGE_HEADING
        .replace("{severity}", severity)
        .replace("{kind}", message.kind.as_str())
        .replace("{message}", &escape_terminal_controls(&message.message));
    if let Some(location) = &message.location {
        out.push_str(&text::MESSAGE_LOCATION.replace(
            "{position}",
            &escape_terminal_controls(&location.position()),
        ));
    }
    for related in &message.related {
        let label = escape_terminal_controls(&related.label);
        match &related.location {
            Some(location) => {
                out.push_str(&text::MESSAGE_NOTE_AT.replace("{label}", &label).replace(
                    "{position}",
                    &escape_terminal_controls(&location.position()),
                ))
            }
            None => out.push_str(&text::MESSAGE_NOTE.replace("{label}", &label)),
        }
    }
    for help in &message.help {
        out.push_str(&text::MESSAGE_HELP.replace("{help}", &escape_terminal_controls(help)));
    }
    out
}
