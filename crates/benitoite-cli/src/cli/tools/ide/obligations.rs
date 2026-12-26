//! `benitoite ide obligations <target> [--failed]`: 篩の義務の位置・求める条件・分かっている事実・判定。
//!
//! 対象は関数（本体の全ての義務）、位置（`path:line:column` はその位置を覆う義務、`path:line` はその行に
//! 掛かる義務）、ファイル（そのファイルの全ての義務）である。判定の名前は `check --report=json` の
//! `proofSteps.conditions` の名前を使い、求める条件・事実・反例は E0474 の注記と同じ書き方で示す。
//! 型検査まで進まなかったプログラムでは答えず `checkError` とする。

use benitoite_core::base::Span;
use benitoite_core::diag::render::escape_terminal_controls as escape;
use benitoite_core::ide::effects::{UnknownOrigins, is_function};
use benitoite_core::ide::obligations::{
    ObligationEntry, Obligations, ObligationsTarget, obligations,
};
use benitoite_core::ide::query::{Symbol, symbol};
use benitoite_core::ide::symbols::{unresolved_impl_program, unresolved_program};
use benitoite_core::ide::target::{self, TargetSpec};
use benitoite_core::ide::{Message, MessageKind, SourcePosition, Status};
use serde_json::{Value, json};

use crate::cli::CliEnv;

use super::args::{Format, IdeArgs, Operation};
use super::query::{self, Checked};
use super::report::{self, Report};
use super::text;

/// `obligations` を実行し、終了状態を返す。
pub fn run(args: &IdeArgs, env: &CliEnv) -> u8 {
    let kind = Operation::Obligations.format_name();
    let written = args.arguments.first().cloned().unwrap_or_default();
    let checked = match query::check(args, env, kind) {
        Ok(checked) => checked,
        Err(code) => return code,
    };
    let failed = args.flags.contains("--failed");
    let spec = target::parse(&written);
    let target = match &spec {
        TargetSpec::File { path } => {
            let key = match checked.plan.target_file(&env.working_directory, path) {
                Ok(key) => key,
                Err(message) => {
                    return query::write_query_error(args, env, kind, &checked, &written, *message);
                }
            };
            let module_file = module_file(&checked, &key);
            ObligationsTarget::File { key, module_file }
        }
        TargetSpec::Position { path, line, column } => {
            match super::hover::position_file(&checked, env, path, *line, *column) {
                Some((key, module_file)) => ObligationsTarget::Position {
                    key,
                    module_file,
                    line: *line,
                    column: *column,
                },
                // ファイルが無いか位置がファイルの外: 誤りは対象の引き当てが報告する
                None => match checked.target(&env.working_directory, &written) {
                    Ok(_) => {
                        return write_unchecked(args, env, kind, &checked, &written, None, None);
                    }
                    Err(failure) => {
                        return query::write_failure(args, env, kind, &checked, &written, *failure);
                    }
                },
            }
        }
        TargetSpec::Name { .. } | TargetSpec::ImplFunction { .. } | TargetSpec::Malformed => {
            let found = match checked.target(&env.working_directory, &written) {
                Ok(found) => found,
                // 名前解決の前で止まった: ファイルと位置の対象と同じく、型検査の前で止まったと答える
                Err(failure) if failure.status == Status::CheckError => {
                    let used = match &spec {
                        TargetSpec::Name { segments } => {
                            unresolved_program(&checked.snapshots, segments)
                        }
                        TargetSpec::ImplFunction {
                            class, function, ..
                        } => unresolved_impl_program(&checked.snapshots, class, function),
                        TargetSpec::File { .. }
                        | TargetSpec::Position { .. }
                        | TargetSpec::Malformed => None,
                    };
                    return write_unchecked(args, env, kind, &checked, &written, used, None);
                }
                Err(failure) => {
                    return query::write_failure(args, env, kind, &checked, &written, *failure);
                }
            };
            if !is_function(&checked.snapshots, &found.candidate) {
                return query::write_query_error(
                    args,
                    env,
                    kind,
                    &checked,
                    &written,
                    Message::new(
                        MessageKind::NotFound,
                        text::OBLIGATIONS_NOT_FUNCTION.replace("{target}", &written),
                    ),
                );
            }
            ObligationsTarget::Function(found.candidate)
        }
    };
    let found = match &target {
        ObligationsTarget::Function(candidate) => symbol(&checked.snapshots, candidate),
        ObligationsTarget::File { .. } | ObligationsTarget::Position { .. } => None,
    };
    let Some(answer) = obligations(&checked.snapshots, &target, failed) else {
        let used = match &target {
            ObligationsTarget::Function(_) => found.as_ref().map(|found| found.snapshot),
            ObligationsTarget::File { key, module_file }
            | ObligationsTarget::Position {
                key, module_file, ..
            } => benitoite_core::ide::hover::file_program(&checked.snapshots, key, *module_file),
        };
        return write_unchecked(args, env, kind, &checked, &written, used, found.as_ref());
    };
    let (stage, complete) =
        benitoite_core::ide::snapshot::answer_stage(checked.snapshots.get(answer.snapshot));
    let diagnostics = checked.diagnostics_of(answer.snapshot);
    let (page, shown) = query::page(args, &answer.entries);
    match args.format {
        Format::Json => {
            let symbol = found
                .as_ref()
                .map_or(Value::Null, |found| checked.symbol_value(found));
            let report = Report {
                kind,
                status: Status::Ok,
                complete,
                stage: Some(stage),
                workspace: Some(checked.workspace()),
                target: json!({"input": written, "symbol": symbol}),
                results: shown
                    .iter()
                    .map(|entry| entry_value(&checked, &answer, entry))
                    .collect(),
                summary: summary_value(&checked, &answer),
                page: Some(page),
                diagnostics,
                messages: checked.messages(),
            };
            report::write_json(env, &report, Status::Ok)
        }
        Format::Text => {
            let mut out = String::new();
            unknown_text(&checked, &target, &answer, &mut out);
            if answer.unknown.is_empty() && answer.entries.is_empty() {
                out.push_str(if failed {
                    text::OBLIGATIONS_NONE_FAILED
                } else {
                    text::OBLIGATIONS_NONE
                });
            }
            for entry in &shown {
                entry_text(&checked, &answer, entry, &mut out);
            }
            let total = answer.entries.len();
            let next = usize::try_from(args.offset)
                .unwrap_or(usize::MAX)
                .saturating_add(shown.len());
            if next < total {
                out.push_str(
                    &text::OBLIGATIONS_PAGE
                        .replace("{shown}", &shown.len().to_string())
                        .replace("{total}", &total.to_string())
                        .replace("{next}", &next.to_string()),
                );
            }
            let _result = env.stdout.write_bytes(out.as_bytes());
            query::write_messages(env, &checked.messages());
            report::exit_code(Status::Ok)
        }
    }
}

// ファイルの鍵がモジュールのファイル（どの入口のプログラムの入口でもない）か。
fn module_file(checked: &Checked, key: &str) -> bool {
    !checked
        .snapshots
        .iter()
        .any(|snapshot| snapshot.entry.as_deref() == Some(key))
}

// 答えに使うプログラムが型検査まで進まなかったときの報告（`checkError`）。
fn write_unchecked(
    args: &IdeArgs,
    env: &CliEnv,
    kind: &'static str,
    checked: &Checked,
    written: &str,
    used: Option<usize>,
    found: Option<&Symbol>,
) -> u8 {
    let used = used.or(found.map(|found| found.snapshot)).unwrap_or(0);
    let (stage, complete) =
        benitoite_core::ide::snapshot::answer_stage(checked.snapshots.get(used));
    let mut message = Message::new(
        MessageKind::CheckStopped,
        text::OBLIGATIONS_UNCHECKED.replace("{target}", written),
    );
    message.help.push(text::UNRESOLVED_HELP.to_owned());
    let mut messages = checked.messages();
    messages.push(message);
    match args.format {
        Format::Json => {
            let report = Report {
                kind,
                status: Status::CheckError,
                complete,
                stage: Some(stage),
                workspace: Some(checked.workspace()),
                target: json!({
                    "input": written,
                    "symbol": found.map_or(Value::Null, |found| checked.symbol_value(found)),
                }),
                results: Vec::new(),
                summary: Value::Null,
                page: None,
                diagnostics: checked.diagnostics_of(used),
                messages,
            };
            report::write_json(env, &report, Status::CheckError)
        }
        Format::Text => {
            query::write_messages(env, &messages);
            report::exit_code(Status::CheckError)
        }
    }
}

// 分からないわけの JSON の名前。
fn unknown_reason(reason: UnknownOrigins) -> &'static str {
    match reason {
        UnknownOrigins::Unfinished => "unfinishedBody",
        UnknownOrigins::NoCheckedBody => "noCheckedBody",
    }
}

// 封筒の `summary`: 答えに含む定義のうち義務が分からないもの（`{unknownBodies: [{symbol, reason}]}`）。
// 分からないものが無ければ null。
fn summary_value(checked: &Checked, answer: &Obligations) -> Value {
    if answer.unknown.is_empty() {
        return Value::Null;
    }
    let bodies: Vec<Value> = answer
        .unknown
        .iter()
        .map(|body| {
            json!({
                "symbol": symbol(&checked.snapshots, &body.candidate)
                    .map_or(Value::Null, |found| checked.symbol_value(&found)),
                "reason": unknown_reason(body.reason),
            })
        })
        .collect();
    json!({ "unknownBodies": bodies })
}

// テキストの形式の、義務が分からない定義の注記。関数の対象はその関数の文、ファイルと位置の対象は定義ごとに
// 名前を添えた文（`effects` の「分からない」の文と同じ書き方）。
fn unknown_text(
    checked: &Checked,
    target: &ObligationsTarget,
    answer: &Obligations,
    out: &mut String,
) {
    for body in &answer.unknown {
        let line = match (target, body.reason) {
            (ObligationsTarget::Function(_), UnknownOrigins::Unfinished) => {
                text::OBLIGATIONS_UNFINISHED.to_owned()
            }
            (ObligationsTarget::Function(_), UnknownOrigins::NoCheckedBody) => {
                text::OBLIGATIONS_NO_CHECKED_BODY.to_owned()
            }
            (ObligationsTarget::File { .. } | ObligationsTarget::Position { .. }, reason) => {
                let name = symbol(&checked.snapshots, &body.candidate)
                    .map(|found| found.names.qualified)
                    .unwrap_or_default();
                match reason {
                    UnknownOrigins::Unfinished => text::OBLIGATIONS_UNFINISHED_OF,
                    UnknownOrigins::NoCheckedBody => text::OBLIGATIONS_NO_CHECKED_BODY_OF,
                }
                .replace("{name}", &escape(&name))
            }
        };
        out.push_str(&line);
    }
}

fn position(checked: &Checked, snapshot: usize, span: Span) -> Option<SourcePosition> {
    let file = checked
        .snapshots
        .get(snapshot)?
        .file_key(span.file)?
        .clone();
    checked.position(snapshot, &file, span)
}

fn enclosing(checked: &Checked, entry: &ObligationEntry) -> Option<String> {
    entry
        .enclosing
        .as_ref()
        .and_then(|candidate| symbol(&checked.snapshots, candidate))
        .map(|found| found.names.qualified)
}

// 分かっている事実の表示の並び。描けなかった事実は、E0474 の注記と同じ句で数を最後に置く。
fn known_list(entry: &ObligationEntry) -> Option<Vec<String>> {
    entry.obligation.known.as_ref().map(|facts| {
        let mut shown = facts.shown.clone();
        if facts.hidden != 0 {
            shown
                .push(text::OBLIGATIONS_HIDDEN_FACTS.replace("{count}", &facts.hidden.to_string()));
        }
        shown
    })
}

fn entry_value(checked: &Checked, answer: &Obligations, entry: &ObligationEntry) -> Value {
    let shown = &entry.obligation;
    let (at, place) = match position(checked, answer.snapshot, shown.span) {
        Some(found) => (
            Value::from(found.position()),
            report::location_value(&found, ""),
        ),
        None => (Value::Null, Value::Null),
    };
    json!({
        "position": at,
        "location": place,
        "enclosing": enclosing(checked, entry),
        "kind": shown.kind,
        "verdict": shown.verdict.map(|verdict| verdict.as_str()),
        "requires": shown.requires,
        "known": known_list(entry),
        "counterexample": shown.counterexample.as_ref().map(|pairs| pairs
            .iter()
            .map(|(name, value)| json!({"name": name, "value": value}))
            .collect::<Vec<_>>()),
        "variants": entry.variants.iter().map(|variant| json!({
            // 入口は `workspace.entries[].path` と同じ表示のパス（仮の入口は `null`）
            "entry": variant.entry.as_deref().map(|key| checked.plan.display(key)),
            "verdict": variant.verdict.map(|verdict| verdict.as_str()),
        })).collect::<Vec<_>>(),
    })
}

// テキストの形式: 義務ごとに、位置・判定・位置の文の行と、求める条件・事実・反例・入口ごとの判定の行。
fn entry_text(checked: &Checked, answer: &Obligations, entry: &ObligationEntry, out: &mut String) {
    let shown = &entry.obligation;
    let at = position(checked, answer.snapshot, shown.span)
        .map_or_else(|| text::NO_SOURCE.to_owned(), |found| found.position());
    let verdict = shown
        .verdict
        .map_or(text::HOVER_UNKNOWN, |verdict| verdict.as_str());
    out.push_str(
        &text::OBLIGATIONS_HEADING
            .replace("{position}", &escape(&at))
            .replace("{verdict}", verdict)
            .replace("{site}", &escape(&shown.site)),
    );
    out.push_str(
        &text::OBLIGATIONS_REQUIRES.replace(
            "{requires}",
            &escape(
                shown
                    .requires
                    .as_deref()
                    .unwrap_or(text::OBLIGATIONS_HIDDEN),
            ),
        ),
    );
    let known = match known_list(entry) {
        None => text::HOVER_UNKNOWN.to_owned(),
        Some(list) if list.is_empty() => text::EFFECTS_NONE.to_owned(),
        Some(list) => escape(&list.join(", ")),
    };
    out.push_str(&text::OBLIGATIONS_KNOWN.replace("{known}", &known));
    if let Some(pairs) = &shown.counterexample {
        let assignments: Vec<String> = pairs
            .iter()
            .map(|(name, value)| format!("{name} = {value}"))
            .collect();
        out.push_str(
            &text::OBLIGATIONS_COUNTEREXAMPLE
                .replace("{assignments}", &escape(&assignments.join(", "))),
        );
    }
    if !entry.variants.is_empty() {
        let parts: Vec<String> = entry
            .variants
            .iter()
            .map(|variant| {
                format!(
                    "{}: {}",
                    variant.entry.as_deref().map_or_else(
                        || text::OBLIGATIONS_WORKSPACE_ENTRY.to_owned(),
                        |key| checked.plan.display(key)
                    ),
                    variant
                        .verdict
                        .map_or(text::HOVER_UNKNOWN, |verdict| verdict.as_str())
                )
            })
            .collect();
        out.push_str(&text::OBLIGATIONS_VARIANTS.replace("{variants}", &escape(&parts.join(", "))));
    }
}
