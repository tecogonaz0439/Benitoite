//! `benitoite ide diagnostics [<path>...]`: ワークスペースの全体を `check` と同じ段（外部の関数の照合を
//! 含む）まで検査し、全ての入口のプログラムの診断を一つの一覧にして示す。
//!
//! `check` と違い `main` を求めず、入口から辿れないモジュールのファイルと試験のファイルも検査する。
//! 診断の形は既存の診断の文章の形式と JSON の形式（置き換えの付いた直しの案を含む）をそのまま使い、
//! JSON では、診断を出した入口の表示のパスの一覧 `entries`、主の位置のファイルの鍵 `fileKey`、仮の入口の
//! `import` の行から移したかの `relocatedFrom` を足す。処理系は直しの案を当てない（設計書 02-10「Suggestions」）。

use std::collections::BTreeSet;

use benitoite_core::base::{BytePos, FileId, Source, SourceKind, SourceTable, Span};
use benitoite_core::diag::internal::{FaultThread, internal_diagnostic};
use benitoite_core::diag::render::{self, TextOptions};
use benitoite_core::diag::{DiagBuilder, DiagCode, Diagnostic, Label, Severity};
use benitoite_core::ide::diagnostics::{Handling, MergedDiagnostic, merge};
use benitoite_core::ide::snapshot::{Snapshot, answer_stage};
use benitoite_core::ide::{Message, SourcePosition, Stage, Status};
use serde_json::{Value, json};

use crate::cli::{CliEnv, DevPanic};

use super::args::{Format, IdeArgs, Operation};
use super::report::{self, EntrySummary, Page, Report, WorkspaceSummary};
use super::text;
use super::workspace::{self, CheckFailure, Plan, Relocation};

/// JSON の `relocatedFrom` の値: 仮の入口の `import` の行から移した診断。
const RELOCATED_FROM: &str = "workspaceEntry";

/// 一つの診断と、それを描くソースの表。
struct Shown<'a> {
    merged: MergedDiagnostic,
    /// 移した診断の主の位置（移した先のファイルの先頭）と、その位置を JSON に描く表（移した先の
    /// ファイルだけを空の本文で持つ）。移さなかった診断は、元のプログラムの表で描く
    moved: Option<(SourcePosition, SourceTable)>,
    program_table: &'a SourceTable,
}

impl Shown<'_> {
    fn table(&self) -> &SourceTable {
        self.moved
            .as_ref()
            .map_or(self.program_table, |(_, table)| table)
    }

    // 移した診断は、移した先のファイルの中身を読まないので、抜粋を描かずに位置だけを示す。
    fn text(&self, options: TextOptions) -> String {
        match &self.moved {
            Some((position, _)) => render::render_one_text_location_only(
                &self.merged.diagnostic,
                (&position.file, position.start.line, position.start.column),
                options,
            ),
            None => render::render_one_text(&self.merged.diagnostic, self.table(), options),
        }
    }

    // 入口の一覧 `entries` は `workspace.entries[].path` と同じ表示のパス（仮の入口は `null`）で示す。
    // ファイルの鍵は `fileKey` に別に置く
    fn json(&self, plan: &Plan) -> Value {
        let mut value = serde_json::from_str::<Value>(&render::render_json_line(
            &self.merged.diagnostic,
            self.table(),
        ))
        .unwrap_or(Value::Null);
        if let Some(object) = value.as_object_mut() {
            let entries: Vec<Option<String>> = self
                .merged
                .entries
                .iter()
                .map(|entry| entry.as_deref().map(|key| plan.display(key)))
                .collect();
            object.insert("entries".to_owned(), json!(entries));
            object.insert("fileKey".to_owned(), json!(self.merged.file_key));
            object.insert(
                "relocatedFrom".to_owned(),
                if self.merged.relocated {
                    Value::from(RELOCATED_FROM)
                } else {
                    Value::Null
                },
            );
        }
        value
    }
}

/// `diagnostics` を実行し、終了状態を返す。
pub fn run(args: &IdeArgs, env: &CliEnv) -> u8 {
    let kind = Operation::Diagnostics.format_name();
    let plan = match workspace::plan_from(&env.working_directory, args.root.as_deref()) {
        Ok(plan) => plan,
        Err((path, error)) => {
            // 読めないディレクトリがあれば、検査をせずに読めない誤りを示す（`test <dir>` と同じ）。
            let diagnostic = DiagBuilder::new(DiagCode::E0101)
                .arg("path", path.display().to_string())
                .arg("reason", error.to_string())
                .note("reason")
                .build();
            return write_unchecked(args, env, kind, Status::CheckError, &diagnostic);
        }
    };
    // 絞るファイルは、検査の前にワークスペースのファイルの鍵に引き当てる。
    let mut filter = BTreeSet::new();
    let mut misses = Vec::new();
    for path in &args.arguments {
        match plan.target_file(&env.working_directory, path) {
            Ok(key) => {
                filter.insert(key);
            }
            Err(message) => misses.push(*message),
        }
    }
    if !misses.is_empty() {
        return write_query_error(args, env, kind, misses);
    }
    let dev_panic = env.dev_panic == DevPanic::Check;
    let mut snapshots = match workspace::check_all_with(&plan, true, dev_panic) {
        Ok(snapshots) => snapshots,
        Err(failure) => {
            let diagnostic = match &failure {
                CheckFailure::Thread(error) => internal_diagnostic(
                    text::STAGE_IDE,
                    &format!("failed to start the check thread: {error}"),
                    None,
                    FaultThread::Main,
                ),
                CheckFailure::Panic(report) => internal_diagnostic(
                    text::STAGE_IDE,
                    &report.message,
                    Some(report),
                    FaultThread::Stage,
                ),
            };
            return write_unchecked(args, env, kind, Status::InternalError, &diagnostic);
        }
    };
    let skips = plan.skipped_after_check(&snapshots);
    // 依存のハッシュが合わず仮の入口がモジュールのファイルを読まなかったときは、ハッシュの誤りに
    // 読まなかったファイルの数を添える。
    if let Some(note) = &skips.hash_note {
        for snapshot in snapshots
            .iter_mut()
            .filter(|snapshot| snapshot.entry.is_none())
        {
            for diagnostic in &mut snapshot.result.diagnostics {
                if matches!(diagnostic.code, Some(DiagCode::E0919 | DiagCode::E0920)) {
                    diagnostic.add_note(note.clone());
                }
            }
        }
    }
    let merged = merge(&snapshots, |program, diagnostic| {
        let Some(snapshot) = snapshots.get(program) else {
            return Handling::Keep;
        };
        match plan.relocation(snapshot, diagnostic) {
            Relocation::Kept => Handling::Keep,
            Relocation::Dropped => Handling::Drop,
            Relocation::Internal => Handling::Internal,
            Relocation::Moved { key, note } => Handling::Move {
                key,
                note: note.to_owned(),
            },
        }
    });
    let empty = SourceTable::new();
    let shown: Vec<Shown<'_>> = merged
        .diagnostics
        .into_iter()
        .filter(|diagnostic| {
            filter.is_empty()
                || diagnostic
                    .file_key
                    .as_ref()
                    .is_some_and(|key| filter.contains(key))
        })
        .map(|merged| {
            let program_table = snapshots
                .get(merged.program)
                .map_or(&empty, |snapshot| &*snapshot.result.sources);
            let moved = merged
                .relocated
                .then(|| moved_place(&plan, &merged))
                .flatten();
            let mut merged = merged;
            if moved.is_some() {
                merged.diagnostic.primary = Some(Label {
                    span: Span {
                        file: FileId(0),
                        start: BytePos(0),
                        end: BytePos(0),
                    },
                    text: String::new(),
                });
            }
            Shown {
                merged,
                moved,
                program_table,
            }
        })
        .collect();
    let mut messages: Vec<Message> = plan
        .messages
        .iter()
        .chain(&skips.messages)
        .filter(|message| {
            filter.is_empty()
                || message.location.as_ref().is_none_or(|location| {
                    filter.iter().any(|key| plan.display(key) == location.file)
                })
        })
        .cloned()
        .collect();
    // 並びは（ファイル、種類、文）で決める。
    messages.sort_by_cached_key(|message| {
        (
            message
                .location
                .as_ref()
                .map(|location| location.file.clone()),
            message.kind.as_str(),
            message.message.clone(),
        )
    });
    let mut skipped = plan.skipped.clone();
    skipped.extend(skips.skipped);
    skipped.sort_by(|a, b| a.path.cmp(&b.path));
    let (stage, complete) = answer_stage(&snapshots);
    let status = if merged.internal {
        Status::InternalError
    } else {
        Status::Ok
    };
    let total = u64::try_from(shown.len()).unwrap_or(u64::MAX);
    let page: Vec<&Shown<'_>> = shown
        .iter()
        .skip(usize::try_from(args.offset).unwrap_or(usize::MAX))
        .take(usize::try_from(args.limit).unwrap_or(usize::MAX))
        .collect();
    let workspace = WorkspaceSummary {
        root: plan.root_text(),
        files: plan.files,
        entries: entry_summaries(&plan, &snapshots),
        skipped,
    };
    match args.format {
        Format::Json => {
            let report = Report {
                kind,
                status,
                complete,
                stage: Some(stage),
                workspace: Some(workspace),
                target: Value::Null,
                results: page.iter().map(|shown| shown.json(&plan)).collect(),
                summary: Value::Null,
                page: Some(Page {
                    offset: args.offset,
                    limit: args.limit,
                    total,
                }),
                diagnostics: Vec::new(),
                messages,
            };
            report::write_json(env, &report, status)
        }
        Format::Text => {
            let options = TextOptions {
                color: env.color && env.stdout.is_terminal(),
            };
            let mut out = String::new();
            for shown in &page {
                out.push_str(&shown.text(options));
                out.push('\n');
            }
            let shown_count = u64::try_from(page.len()).unwrap_or(u64::MAX);
            let next = args.offset.saturating_add(shown_count);
            if next < total {
                out.push_str(
                    &text::DIAGNOSTICS_PAGE
                        .replace("{shown}", &shown_count.to_string())
                        .replace("{total}", &total.to_string())
                        .replace("{next}", &next.to_string()),
                );
            }
            if !complete {
                let stopped = snapshots
                    .iter()
                    .filter(|snapshot| snapshot.stage() != Stage::Checked)
                    .count();
                out.push_str(&incomplete_note(stopped, snapshots.len(), stage));
            }
            let errors = shown
                .iter()
                .filter(|shown| shown.merged.diagnostic.severity == Severity::Error)
                .count();
            let warnings = shown.len().saturating_sub(errors);
            out.push_str(
                &text::DIAGNOSTICS_SUMMARY
                    .replace(
                        "{errors}",
                        &counted(errors, text::ERRORS_ONE, text::ERRORS_MANY),
                    )
                    .replace(
                        "{warnings}",
                        &counted(warnings, text::WARNINGS_ONE, text::WARNINGS_MANY),
                    ),
            );
            write_messages(env, &messages);
            let written = crate::cli::write_plain(&env.stdout, &out);
            if written == benitoite_vm::runtime::run::EXIT_OK {
                report::exit_code(status)
            } else {
                written
            }
        }
    }
}

/// 最後の段まで検査しなかったプログラムの注記の行。検査したプログラムが一つなら `1 program stopped`、
/// 二つ以上なら `2 of 3 programs stopped` の形にする。
pub(super) fn incomplete_note(stopped: usize, programs: usize, stage: Stage) -> String {
    if programs == 1 {
        text::DIAGNOSTICS_INCOMPLETE_ONE
    } else {
        text::DIAGNOSTICS_INCOMPLETE_MANY
    }
    .replace("{count}", &stopped.to_string())
    .replace("{programs}", &programs.to_string())
    .replace("{stage}", stage.as_str())
}

/// 数と単数・複数の語（`1 error`・`2 errors`）。
pub(super) fn counted(count: usize, one: &str, many: &str) -> String {
    if count == 1 { one } else { many }.replace("{count}", &count.to_string())
}

// 移した診断の主の位置と、その位置を JSON に描く表。移した先のファイルの本文は読まない（読めない
// ファイルや大きすぎるファイルの誤りも移すため）ので、表は空の本文の表示の名前だけを持つ。
fn moved_place(plan: &Plan, merged: &MergedDiagnostic) -> Option<(SourcePosition, SourceTable)> {
    let position = plan.moved_position(merged.file_key.as_deref()?);
    let mut table = SourceTable::new();
    table.add(Source::new(
        position.file.clone(),
        SourceKind::User,
        Vec::new(),
    ));
    Some((position, table))
}

/// 仮の入口の `import` の行からモジュールのファイル `key` の先頭へ移した診断を描く表（移した先のファイルだけを
/// 空の本文で持つ）と、主の位置のラベル（そのファイルの 1 行 1 列）。共通の欄の `diagnostics` に移した診断を
/// 入れる操作が使う。
pub(super) fn moved_to(plan: &Plan, key: &str) -> (SourceTable, Label) {
    let position = plan.moved_position(key);
    let mut table = SourceTable::new();
    let file = table.add(Source::new(position.file, SourceKind::User, Vec::new()));
    (
        table,
        Label {
            span: Span {
                file,
                start: BytePos(0),
                end: BytePos(0),
            },
            text: String::new(),
        },
    )
}

fn entry_summaries(plan: &Plan, snapshots: &[Snapshot]) -> Vec<EntrySummary> {
    snapshots
        .iter()
        .map(|snapshot| EntrySummary {
            path: snapshot.entry.as_deref().map(|key| plan.display(key)),
            stage: snapshot.stage(),
        })
        .collect()
}

// テキストの形式の `ide` 自身の誤りと警告は、標準エラー出力に書く。
fn write_messages(env: &CliEnv, messages: &[Message]) {
    let mut out = String::new();
    for message in messages {
        out.push_str(&report::message_text(message));
    }
    if !out.is_empty() {
        let _result = env.stderr.write_bytes(out.as_bytes());
    }
}

// 絞るファイルがワークスペースに無いときの報告。検査はしない。
fn write_query_error(
    args: &IdeArgs,
    env: &CliEnv,
    kind: &'static str,
    messages: Vec<Message>,
) -> u8 {
    match args.format {
        Format::Json => {
            let report = Report {
                kind,
                status: Status::QueryError,
                complete: false,
                stage: None,
                workspace: None,
                target: Value::Null,
                results: Vec::new(),
                summary: Value::Null,
                page: None,
                diagnostics: Vec::new(),
                messages,
            };
            report::write_json(env, &report, Status::QueryError)
        }
        Format::Text => {
            write_messages(env, &messages);
            report::exit_code(Status::QueryError)
        }
    }
}

// 検査に進めなかったときの報告（読めないディレクトリ、検査の失敗）。答えの一覧が無いので、使い方の
// 誤りと同じく `results` を空、`page` を null にし、誤りを共通の欄の `diagnostics` に入れる。
fn write_unchecked(
    args: &IdeArgs,
    env: &CliEnv,
    kind: &'static str,
    status: Status,
    diagnostic: &Diagnostic,
) -> u8 {
    let table = SourceTable::new();
    match args.format {
        Format::Json => {
            let value =
                serde_json::from_str::<Value>(&render::render_json_line(diagnostic, &table))
                    .unwrap_or(Value::Null);
            let report = Report {
                kind,
                status,
                complete: false,
                stage: None,
                workspace: None,
                target: Value::Null,
                results: Vec::new(),
                summary: Value::Null,
                page: None,
                diagnostics: vec![value],
                messages: Vec::new(),
            };
            report::write_json(env, &report, status)
        }
        Format::Text => {
            let options = TextOptions { color: env.color };
            let out = format!("{}\n", render::render_one_text(diagnostic, &table, options));
            let _result = env.stderr.write_bytes(out.as_bytes());
            report::exit_code(status)
        }
    }
}
