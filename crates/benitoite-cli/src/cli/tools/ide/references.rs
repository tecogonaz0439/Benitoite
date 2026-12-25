//! `benitoite ide references <target> [--include-declaration] [--group-by=declaration]`: 対象の束縛を
//! 使う全ての所を、全ての入口のプログラムから集めて示す。
//!
//! 二つ以上のプログラムが同じファイルを読めば、同じ所を一つにまとめ、読んだ入口の一覧 `entries` を添える。
//! 使い方の種類 `role`、囲むトップレベルの宣言 `enclosing`、`@test` の関数の中か `inTest` を持つ。

use benitoite_core::ide::SourcePosition;
use benitoite_core::ide::Status;
use benitoite_core::ide::query::{Symbol, symbol};
use benitoite_core::ide::references::{MergedUse, merged_uses};
use serde_json::{Value, json};

use crate::cli::CliEnv;

use super::args::{Format, IdeArgs, Operation};
use super::query::{self, Checked};
use super::report::{self, Report};
use super::text;

/// 描く使う所一つ。
struct Shown {
    position: SourcePosition,
    role: &'static str,
    enclosing: Option<String>,
    in_test: bool,
    entries: Vec<Option<String>>,
    /// テキストの形式の抜粋の行
    line_text: Option<String>,
}

/// `references` を実行し、終了状態を返す。
pub fn run(args: &IdeArgs, env: &CliEnv) -> u8 {
    let kind = Operation::References.format_name();
    let written = args.arguments.first().cloned().unwrap_or_default();
    let checked = match query::check(args, env, kind) {
        Ok(checked) => checked,
        Err(code) => return code,
    };
    let target = match checked.target(&env.working_directory, &written) {
        Ok(target) => target,
        Err(message) => {
            return query::write_query_error(args, env, kind, &checked, &written, *message);
        }
    };
    let Some(found) = symbol(&checked.snapshots, &target.candidate) else {
        return query::write_query_error(
            args,
            env,
            kind,
            &checked,
            &written,
            benitoite_core::ide::Message::new(
                benitoite_core::ide::MessageKind::NotFound,
                text::NOT_FOUND.replace("{target}", &written),
            ),
        );
    };
    let mut shown: Vec<Shown> = merged_uses(&checked.snapshots, &target.key)
        .iter()
        .filter_map(|merged| shown_use(&checked, merged))
        .collect();
    if args.flags.contains("--include-declaration")
        && let Some(declaration) = declaration(&checked, &found)
    {
        shown.insert(0, declaration);
    }
    let (stage, complete) = checked.stage();
    let messages = checked.messages();
    let grouped = args.values.contains_key("--group-by");
    let groups = grouped.then(|| groups(&shown));
    match args.format {
        Format::Json => {
            let (page, results): (_, Vec<Value>) = match &groups {
                Some(groups) => {
                    let (page, items) = query::page(args, groups);
                    (page, items.iter().map(|group| group_value(group)).collect())
                }
                None => {
                    let (page, items) = query::page(args, &shown);
                    (page, items.iter().map(|item| use_value(item)).collect())
                }
            };
            let report = Report {
                kind,
                status: Status::Ok,
                complete,
                stage: Some(stage),
                workspace: Some(checked.workspace()),
                target: target_value(&checked, &written, &found),
                results,
                summary: Value::Null,
                page: Some(page),
                diagnostics: checked.diagnostics(),
                messages,
            };
            report::write_json(env, &report, Status::Ok)
        }
        Format::Text => {
            let declared = found
                .span
                .and_then(|span| checked.position(found.snapshot, &found.file, span))
                .map_or_else(String::new, |position| {
                    text::DECLARED_AT.replace("{position}", &position.position())
                });
            let count = shown.len();
            let mut out = if count == 1 {
                text::REFERENCES_ONE
            } else {
                text::REFERENCES_MANY
            }
            .replace("{count}", &count.to_string())
            .replace("{kind}", found.kind)
            .replace("{name}", &found.names.qualified)
            .replace("{declared}", &declared);
            match &groups {
                Some(groups) => {
                    let (_, items) = query::page(args, groups);
                    for group in items {
                        out.push_str(
                            &text::REFERENCES_GROUP
                                .replace(
                                    "{enclosing}",
                                    group.enclosing.as_deref().unwrap_or(text::MODULE_HEADER),
                                )
                                .replace("{count}", &group.uses.len().to_string()),
                        );
                    }
                }
                None => {
                    let (_, items) = query::page(args, &shown);
                    for item in items {
                        out.push('\n');
                        out.push_str(&use_text(item));
                    }
                }
            }
            query::write_messages(env, &messages);
            let written = crate::cli::write_plain(&env.stdout, &out);
            if written == benitoite_vm::runtime::run::EXIT_OK {
                report::exit_code(Status::Ok)
            } else {
                written
            }
        }
    }
}

fn shown_use(checked: &Checked, merged: &MergedUse) -> Option<Shown> {
    let span = benitoite_core::base::Span {
        file: checked
            .snapshots
            .get(merged.snapshot)?
            .keys
            .iter()
            .find(|(_, key)| **key == merged.file)
            .map(|(file, _)| *file)?,
        start: benitoite_core::base::BytePos(merged.start),
        end: benitoite_core::base::BytePos(merged.end),
    };
    let position = checked.position(merged.snapshot, &merged.file, span)?;
    let line_text = checked
        .snapshots
        .get(merged.snapshot)?
        .result
        .sources
        .get(span.file)?
        .line_text(position.start.line)
        .map(|bytes| String::from_utf8_lossy(bytes).trim_end().to_owned());
    Some(Shown {
        position,
        role: merged.role.as_str(),
        enclosing: merged.enclosing.clone(),
        in_test: merged.in_test,
        entries: merged
            .entries
            .iter()
            .filter_map(|number| checked.snapshots.get(*number))
            .map(|snapshot| {
                snapshot
                    .entry
                    .as_deref()
                    .map(|key| checked.plan.display(key))
            })
            .collect(),
        line_text,
    })
}

// `--include-declaration` の宣言の所。使い方の種類は `declaration` とする。
fn declaration(checked: &Checked, found: &Symbol) -> Option<Shown> {
    let span = found.span?;
    let position = checked.position(found.snapshot, &found.file, span)?;
    let line_text = checked
        .snapshots
        .get(found.snapshot)?
        .result
        .sources
        .get(span.file)?
        .line_text(position.start.line)
        .map(|bytes| String::from_utf8_lossy(bytes).trim_end().to_owned());
    Some(Shown {
        position,
        role: text::DECLARATION_ROLE,
        enclosing: None,
        in_test: false,
        entries: Vec::new(),
        line_text,
    })
}

fn target_value(checked: &Checked, written: &str, found: &Symbol) -> Value {
    json!({"input": written, "symbol": checked.symbol_value(found)})
}

fn use_value(item: &Shown) -> Value {
    json!({
        "position": item.position.position(),
        "location": report::location_value(&item.position, ""),
        "role": item.role,
        "enclosing": item.enclosing,
        "inTest": item.in_test,
        "entries": item.entries,
    })
}

/// 囲む宣言ごとにまとめた使う所。
struct Group<'a> {
    enclosing: Option<String>,
    in_test: bool,
    uses: Vec<&'a Shown>,
}

// 囲む宣言ごとにまとめる。並びは、囲む宣言の最初の使う所の順。
fn groups(shown: &[Shown]) -> Vec<Group<'_>> {
    let mut groups: Vec<Group<'_>> = Vec::new();
    for item in shown {
        match groups
            .iter_mut()
            .find(|group| group.enclosing == item.enclosing && group.in_test == item.in_test)
        {
            Some(group) => group.uses.push(item),
            None => groups.push(Group {
                enclosing: item.enclosing.clone(),
                in_test: item.in_test,
                uses: vec![item],
            }),
        }
    }
    groups
}

fn group_value(group: &Group<'_>) -> Value {
    json!({
        "enclosing": group.enclosing,
        "inTest": group.in_test,
        "count": group.uses.len(),
        "references": group.uses.iter().map(|item| use_value(item)).collect::<Vec<_>>(),
    })
}

// テキストの形式の使う所一つ: 位置、囲む宣言、使い方、抜粋の行とキャレット。
fn use_text(item: &Shown) -> String {
    let mut out = text::REFERENCE_LINE
        .replace("{position}", &item.position.position())
        .replace(
            "{enclosing}",
            item.enclosing.as_deref().unwrap_or(text::MODULE_HEADER),
        )
        .replace("{role}", item.role);
    if let Some(line) = &item.line_text {
        out.push_str(&excerpt(item.position.start.line, line, &item.position));
    }
    out
}

/// 抜粋の行と、名前の下のキャレットの行。列はコードポイントで数える。
pub(super) fn excerpt(line: u32, text: &str, position: &SourcePosition) -> String {
    let number = line.to_string();
    let width = number.len().max(4);
    let column = usize::try_from(position.start.column.saturating_sub(1)).unwrap_or(0);
    let length = if position.end.line == position.start.line {
        usize::try_from(position.end.column.saturating_sub(position.start.column)).unwrap_or(1)
    } else {
        1
    }
    .max(1);
    let lead: String = text
        .chars()
        .take(column)
        .map(|c| if c == '\t' { '\t' } else { ' ' })
        .collect();
    format!(
        "{number:>width$} | {text}\n{blank:>width$} | {lead}{carets}\n",
        blank = "",
        carets = "^".repeat(length),
        text = benitoite_core::diag::render::escape_terminal_controls(text),
    )
}
