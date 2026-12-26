//! `benitoite ide rename <target> <new-name>`: 名前を変える編集の一覧を作り、検証して差分を示す。
//!
//! 全ての入口のプログラムを外部の関数の照合まで検査し（`ModuleFs` を通して読んだファイルを記録する）、
//! 対象と新しい名前を確かめ、編集を当てたソースをメモリの上で同じ手順で検査し直し、二つの検査の参照を
//! 宣言の位置の鍵で突き合わせる。この版はファイルを書かない（JSON の `applied` は常に偽）。

use std::collections::BTreeMap;
use std::path::PathBuf;

use benitoite_core::diag::Diagnostic;
use benitoite_core::diag::internal::{FaultThread, internal_diagnostic};
use benitoite_core::diag::render::{self, escape_terminal_controls};
use benitoite_core::ide::query::{Symbol, symbol};
use benitoite_core::ide::rename::{self, Changed, FileEdits, Reason, Refusal, RenamePlan, Site};
use benitoite_core::ide::snapshot::FileKey;
use benitoite_core::ide::symbols::{DeclKey, kind_name};
use benitoite_core::ide::{Message, MessageKind, Related, SourcePosition, Status};
use benitoite_core::syntax::lexer::{NamePlace, NameProblem};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::cli::CliEnv;

use super::args::{Format, IdeArgs, Operation, UsageError};
use super::query::{self, Checked};
use super::report::{self, Report};
use super::text;
use super::workspace::{self, CheckFailure, Overlay};

/// 中身の SHA-256 の小文字の十六進。
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// 検証の結果の三つの欄の値。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Verdict {
    Ok,
    Error,
    Skipped,
}

impl Verdict {
    fn as_str(self) -> &'static str {
        match self {
            Verdict::Ok => "ok",
            Verdict::Error => "error",
            Verdict::Skipped => "skipped",
        }
    }
}

/// `rename` を実行し、終了状態を返す。
pub fn run(args: &IdeArgs, env: &CliEnv) -> u8 {
    let kind = Operation::Rename.format_name();
    // 書き込み（設計の手順 7・8）はこの版では答えない
    for option in ["--apply", "--expect"] {
        if args.flags.contains(option) || args.values.contains_key(option) {
            return super::usage_error(
                env,
                &UsageError {
                    detail: text::RENAME_APPLY_UNAVAILABLE.replace("{name}", option),
                    format: args.format,
                    operation: Some(Operation::Rename),
                    bad_format: false,
                },
            );
        }
    }
    let written = args.arguments.first().cloned().unwrap_or_default();
    let new_name = args.arguments.get(1).cloned().unwrap_or_default();
    // 手順 1: 外部の関数の照合まで検査し、読んだファイルを記録する
    let (checked, reads) = match query::check_recorded(args, env, kind, true) {
        Ok(found) => found,
        Err(code) => return code,
    };
    let target = match checked.target(&env.working_directory, &written) {
        Ok(target) => target,
        Err(failure) => return query::write_failure(args, env, kind, &checked, &written, *failure),
    };
    let Some(found) = symbol(&checked.snapshots, &target.candidate) else {
        return query::write_query_error(
            args,
            env,
            kind,
            &checked,
            &written,
            Message::new(
                MessageKind::NotFound,
                text::NOT_FOUND.replace("{target}", &written),
            ),
        );
    };
    // 手順 2・3: 拒む束縛、新しい名前、編集の一覧
    let plan = match rename::plan(&checked.snapshots, &target, &new_name) {
        Ok(plan) => plan,
        Err(Refusal::Internal(detail)) => return write_internal(args, env, kind, &detail),
        Err(refusal) => {
            let message = refusal_message(&checked, &found, &new_name, &refusal);
            return query::write_query_error(args, env, kind, &checked, &written, message);
        }
    };
    let pre_errors = checked
        .snapshots
        .iter()
        .any(|snapshot| snapshot.result.diagnostics.iter().any(Diagnostic::is_error));
    let mut verification = (Verdict::Ok, Verdict::Skipped, Verdict::Skipped);
    let mut messages = checked.messages();
    if pre_errors {
        // 誤りのあるワークスペースは書き換えた後の検査をせず、差分だけを示す（`--apply` は拒む）
        verification.0 = Verdict::Error;
        let mut message = Message::new(
            MessageKind::CheckStopped,
            text::RENAME_PRE_CHECK_ERRORS.to_owned(),
        );
        message.help.push(text::RENAME_PRE_CHECK_HELP.to_owned());
        messages.push(message);
    } else {
        // 手順 4: 編集を当てたソースをメモリの上で検査し直す
        let overlay = overlay(&checked, &plan.files);
        let after = match workspace::check_all_recorded(&checked.plan, true, false, Some(&overlay))
        {
            Ok((snapshots, _)) => Checked {
                plan: checked.plan.clone(),
                snapshots,
            },
            Err(failure) => {
                let detail = match failure {
                    CheckFailure::Thread(error) => {
                        format!("failed to start the check thread: {error}")
                    }
                    CheckFailure::Panic(report) => report.message,
                };
                return write_internal(args, env, kind, &detail);
            }
        };
        if let Some(code) = post_check(
            args, env, kind, &checked, &after, &written, &found, &new_name,
        ) {
            return code;
        }
        verification.1 = Verdict::Ok;
        // 手順 5: 参照の突き合わせ
        let changed = rename::compare(&checked.snapshots, &after.snapshots, &plan.files);
        if !changed.is_empty() {
            let message = changed_message(&checked, &found, &new_name, &changed);
            return query::write_query_error(args, env, kind, &checked, &written, message);
        }
        verification.2 = Verdict::Ok;
    }
    if plan.public_renamed {
        let mut message = Message::new(
            MessageKind::PublicRenamed,
            match plan
                .owner
                .as_ref()
                .and_then(|owner| symbol(&checked.snapshots, owner))
            {
                Some(owner) => {
                    text::RENAME_PUBLIC_PARAMETER.replace("{function}", &owner.names.qualified)
                }
                None => text::RENAME_PUBLIC_DECLARATION.replace("{name}", &found.names.qualified),
            },
        );
        message.location = found
            .span
            .and_then(|span| checked.position(found.snapshot, &found.file, span));
        messages.push(message);
    }
    // 手順 6: 差分を示す
    let id = preview_id(&checked, &plan);
    let mentions: Vec<SourcePosition> = plan
        .mentions
        .iter()
        .filter_map(|mention| checked.position(mention.snapshot, &mention.file, mention.span))
        .collect();
    let (stage, complete) = checked.stage();
    match args.format {
        Format::Json => {
            let results = plan
                .files
                .iter()
                .map(|file| {
                    json!({
                        "file": checked.plan.display(&file.key),
                        "sourceSha256": sha256_hex(&file.source),
                        "newSourceSha256": sha256_hex(&file.rewritten()),
                        "edits": file.edits.iter().map(|edit| json!({
                            "start": edit.start, "end": edit.end,
                            "before": edit.before, "after": edit.after,
                        })).collect::<Vec<_>>(),
                    })
                })
                .collect();
            let summary = json!({
                "verification": {
                    "preCheck": verification.0.as_str(),
                    "postCheck": verification.1.as_str(),
                    "referencesPreserved": verification.2.as_str(),
                },
                "previewId": id,
                "applied": false,
                "untouchedMentions": mentions.iter().map(|position| json!({
                    "position": position.position(),
                    "location": report::location_value(position, ""),
                })).collect::<Vec<_>>(),
                "publicRenamed": plan.public_renamed,
            });
            let _ = reads;
            let report = Report {
                kind,
                status: Status::Ok,
                complete,
                stage: Some(stage),
                workspace: Some(checked.workspace()),
                target: json!({"input": written, "symbol": checked.symbol_value(&found)}),
                results,
                summary,
                page: None,
                diagnostics: checked.diagnostics(),
                messages,
            };
            report::write_json(env, &report, Status::Ok)
        }
        Format::Text => {
            let mut out = String::new();
            for file in &plan.files {
                out.push_str(&unified_diff(&checked.plan.display(&file.key), file));
            }
            let edits: usize = plan.files.iter().map(|file| file.edits.len()).sum();
            let count = |one: &str, many: &str, count: usize| {
                if count == 1 {
                    one.to_owned()
                } else {
                    many.replace("{count}", &count.to_string())
                }
            };
            out.push_str(
                &text::RENAME_SUMMARY
                    .replace(
                        "{edits}",
                        &count(text::RENAME_EDITS_ONE, text::RENAME_EDITS_MANY, edits),
                    )
                    .replace(
                        "{files}",
                        &count(
                            text::RENAME_FILES_ONE,
                            text::RENAME_FILES_MANY,
                            plan.files.len(),
                        ),
                    )
                    .replace("{post}", verification.1.as_str())
                    .replace("{refs}", verification.2.as_str()),
            );
            if !mentions.is_empty() {
                let positions = mentions
                    .iter()
                    .map(|position| escape_terminal_controls(&position.position()))
                    .collect::<Vec<_>>()
                    .join(", ");
                out.push_str(
                    &if mentions.len() == 1 {
                        text::RENAME_MENTIONS_ONE.to_owned()
                    } else {
                        text::RENAME_MENTIONS_MANY.replace("{count}", &mentions.len().to_string())
                    }
                    .replace("{positions}", &positions),
                );
            }
            // 警告と誤りは見出しの行だけを要約の行にする（位置は差分が示す）
            for message in &messages {
                if let Some(line) = report::message_text(message).lines().next() {
                    out.push_str("= ");
                    out.push_str(line);
                    out.push('\n');
                }
            }
            out.push_str(&text::RENAME_NOT_APPLIED.replace("{id}", &id));
            crate::cli::write_plain(&env.stdout, &out)
        }
    }
}

// 書き換えるファイルの、正規化した絶対のパス → 編集を当てたソース。
fn overlay(checked: &Checked, files: &[FileEdits]) -> Overlay {
    let mut overlay = BTreeMap::new();
    for file in files {
        let path: PathBuf = checked.plan.root.join(&file.key);
        let canonical = std::fs::canonicalize(&path).unwrap_or(path);
        overlay.insert(canonical, file.rewritten());
    }
    overlay
}

// 手順 4 の判定: 書き換えた後に誤りが出るか警告の符号の数が増えれば、誤り `postCheckFailed` を書いて
// 終了状態を返す。
#[allow(clippy::too_many_arguments)]
fn post_check(
    args: &IdeArgs,
    env: &CliEnv,
    kind: &'static str,
    before: &Checked,
    after: &Checked,
    written: &str,
    found: &Symbol,
    new_name: &str,
) -> Option<u8> {
    let errors = after
        .snapshots
        .iter()
        .any(|snapshot| snapshot.result.diagnostics.iter().any(Diagnostic::is_error));
    let warnings = |checked: &Checked| {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for snapshot in &checked.snapshots {
            for diagnostic in snapshot
                .result
                .diagnostics
                .iter()
                .filter(|d| d.is_warning())
            {
                let code = diagnostic
                    .code
                    .map(|code| format!("{code:?}"))
                    .unwrap_or_default();
                let count = counts.entry(code).or_default();
                *count = count.saturating_add(1);
            }
        }
        counts
    };
    let (old, new) = (warnings(before), warnings(after));
    let increased: Vec<&String> = new
        .iter()
        .filter(|(code, count)| old.get(*code).copied().unwrap_or(0) < **count)
        .map(|(code, _)| code)
        .collect();
    if !errors && increased.is_empty() {
        return None;
    }
    let detail = if errors {
        text::RENAME_POST_CHECK_FAILED
    } else {
        text::RENAME_WARNINGS_INCREASED
    }
    .replace("{name}", &found.name)
    .replace("{new}", new_name);
    let mut message = Message::new(MessageKind::PostCheckFailed, detail);
    message.location = found
        .span
        .and_then(|span| before.position(found.snapshot, &found.file, span));
    message.help.push(text::RENAME_POST_CHECK_HELP.to_owned());
    // 書き換えた後の診断（位置は書き換えた後のソース）。警告が増えたときは、増えた符号の警告を入れる
    let mut diagnostics = after.diagnostics();
    let mut shown: Vec<(&Diagnostic, &benitoite_core::base::SourceTable)> = Vec::new();
    for snapshot in &after.snapshots {
        for diagnostic in &snapshot.result.diagnostics {
            let code = diagnostic
                .code
                .map(|code| format!("{code:?}"))
                .unwrap_or_default();
            let wanted = if errors {
                diagnostic.is_error()
            } else {
                diagnostic.is_warning() && increased.contains(&&code)
            };
            if wanted {
                shown.push((diagnostic, &snapshot.result.sources));
            }
        }
    }
    if !errors {
        for (diagnostic, sources) in &shown {
            let value =
                serde_json::from_str::<Value>(&render::render_json_line(diagnostic, sources))
                    .unwrap_or(Value::Null);
            if !diagnostics.contains(&value) {
                diagnostics.push(value);
            }
        }
    }
    let (stage, complete) = before.stage();
    let mut messages = before.messages();
    messages.push(message);
    let status = Status::QueryError;
    Some(match args.format {
        Format::Json => {
            let report = Report {
                kind,
                status,
                complete,
                stage: Some(stage),
                workspace: Some(before.workspace()),
                target: json!({"input": written, "symbol": before.symbol_value(found)}),
                results: Vec::new(),
                summary: Value::Null,
                page: None,
                diagnostics,
                messages,
            };
            report::write_json(env, &report, status)
        }
        Format::Text => {
            query::write_messages(env, &messages);
            let options = render::TextOptions { color: env.color };
            let mut out = String::new();
            let mut seen: Vec<String> = Vec::new();
            for (diagnostic, sources) in shown {
                let one = render::render_one_text(diagnostic, sources, options);
                if !seen.contains(&one) {
                    out.push_str(&one);
                    out.push('\n');
                    seen.push(one);
                }
            }
            let _result = env.stderr.write_bytes(out.as_bytes());
            report::exit_code(status)
        }
    })
}

// 拒んだ理由の誤り。
fn refusal_message(
    checked: &Checked,
    found: &Symbol,
    new_name: &str,
    refusal: &Refusal,
) -> Message {
    let fill = |template: &str| {
        template
            .replace("{name}", &found.name)
            .replace("{new}", new_name)
    };
    let site = |site: &Site, label: &str| Related {
        location: checked.position(site.snapshot, &site.file, site.span),
        label: label.to_owned(),
    };
    let mut message = match refusal {
        Refusal::Unrenamable { reason, related } => {
            let (detail, help, label): (String, Vec<String>, &str) = match reason {
                Reason::OutsideWorkspace => (fill(text::RENAME_OUTSIDE_WORKSPACE), Vec::new(), ""),
                Reason::ImportWithoutAlias(path) => (
                    fill(text::RENAME_IMPORT_WITHOUT_ALIAS),
                    vec![fill(text::RENAME_IMPORT_WITHOUT_ALIAS_HELP).replace("{module}", path)],
                    "",
                ),
                Reason::Tester => (
                    fill(text::RENAME_TESTER),
                    vec![text::RENAME_TESTER_HELP.to_owned()],
                    text::RENAME_TESTER_RELATED,
                ),
                Reason::LambdaParameter => (
                    fill(text::RENAME_CONTRACT),
                    vec![fill(text::RENAME_LAMBDA_HELP)],
                    "",
                ),
                Reason::FunctionContract => (
                    fill(text::RENAME_CONTRACT),
                    vec![text::RENAME_FUNCTION_CONTRACT_HELP.to_owned()],
                    "",
                ),
                Reason::FunctionValue => (
                    fill(text::RENAME_CONTRACT),
                    vec![fill(text::RENAME_KEEP_HELP)],
                    text::RENAME_FUNCTION_VALUE_RELATED,
                ),
                Reason::PartialApplicationHole => (
                    fill(text::RENAME_CONTRACT),
                    vec![
                        text::RENAME_HOLE_HELP.to_owned(),
                        fill(text::RENAME_KEEP_HELP),
                    ],
                    text::RENAME_HOLE_RELATED,
                ),
                Reason::TraitParameter => (
                    fill(text::RENAME_TRAIT_PARAMETER),
                    vec![fill(text::RENAME_KEEP_HELP)],
                    "",
                ),
                Reason::ImplFunction => (
                    fill(text::RENAME_IMPL_FUNCTION),
                    vec![text::RENAME_IMPL_FUNCTION_HELP.to_owned()],
                    text::RENAME_IMPL_FUNCTION_RELATED,
                ),
                Reason::OperationParameter => {
                    (fill(text::RENAME_OPERATION_PARAMETER), Vec::new(), "")
                }
                Reason::ConstructorValue => (
                    fill(text::RENAME_CONSTRUCTOR_VALUE),
                    Vec::new(),
                    text::RENAME_CONSTRUCTOR_VALUE_RELATED,
                ),
                Reason::ExternalType => (
                    fill(text::RENAME_EXTERNAL_TYPE),
                    Vec::new(),
                    text::RENAME_EXTERNAL_TYPE_RELATED,
                ),
                Reason::EntryMain => (text::RENAME_ENTRY_MAIN.to_owned(), Vec::new(), ""),
            };
            let mut message = Message::new(MessageKind::Unrenamable, detail);
            message.reason = Some(reason.as_str());
            message.help = help;
            message.related = related.iter().map(|found| site(found, label)).collect();
            message
        }
        Refusal::InvalidName { place, problem } => {
            let detail = match problem {
                NameProblem::NotIdentifier => fill(text::RENAME_NOT_IDENTIFIER),
                NameProblem::Keyword("record") if *place == NamePlace::Field => {
                    text::RENAME_RECORD_FIELD.to_owned()
                }
                NameProblem::Keyword(_) => fill(text::RENAME_KEYWORD),
                NameProblem::WrongCase => match place {
                    NamePlace::Upper => fill(text::RENAME_WRONG_CASE_UPPER),
                    NamePlace::Lower | NamePlace::Field => fill(text::RENAME_WRONG_CASE_LOWER),
                }
                .replace("{kind}", found.kind),
            };
            Message::new(MessageKind::InvalidName, detail)
        }
        Refusal::SameName => Message::new(MessageKind::InvalidName, fill(text::RENAME_SAME_NAME)),
        Refusal::Internal(detail) => Message::new(MessageKind::InvalidName, detail.clone()),
    };
    message.location = found
        .span
        .and_then(|span| checked.position(found.snapshot, &found.file, span));
    message
}

// 参照の先が変わる所の誤り `referencesChanged`。
fn changed_message(
    checked: &Checked,
    found: &Symbol,
    new_name: &str,
    changed: &[Changed],
) -> Message {
    let mut message = Message::new(
        MessageKind::ReferencesChanged,
        text::RENAME_REFERENCES_CHANGED
            .replace("{name}", &found.name)
            .replace("{new}", new_name),
    );
    message.location = found
        .span
        .and_then(|span| checked.position(found.snapshot, &found.file, span));
    let describe = |number: usize, keys: &[DeclKey]| {
        if keys.is_empty() {
            return text::RENAME_NOTHING.to_owned();
        }
        keys.iter()
            .map(|key| describe_key(checked, number, key))
            .collect::<Vec<_>>()
            .join(", ")
    };
    for change in changed {
        let (file, start, end, _) = &change.place;
        let location = checked
            .snapshots
            .get(change.snapshot)
            .and_then(|snapshot| match file {
                FileKey::Plain(key) => snapshot.files.get(key).copied(),
                FileKey::Dependency(_) => None,
            })
            .and_then(|id| {
                checked.position(
                    change.snapshot,
                    file,
                    benitoite_core::base::Span {
                        file: id,
                        start: benitoite_core::base::BytePos(*start),
                        end: benitoite_core::base::BytePos(*end),
                    },
                )
            });
        let related = Related {
            location,
            label: text::RENAME_CHANGED_RELATED
                .replace("{before}", &describe(change.snapshot, &change.before))
                .replace("{after}", &describe(change.snapshot, &change.after)),
        };
        if !message.related.contains(&related) {
            message.related.push(related);
        }
    }
    message.help.push(text::RENAME_CHANGED_HELP.to_owned());
    message
}

// 宣言の鍵の表示（種類と修飾名、位置）。
fn describe_key(checked: &Checked, number: usize, key: &DeclKey) -> String {
    match key {
        DeclKey::Table { module, name, kind } => format!("{kind} `{module}.{name}`"),
        DeclKey::Node { .. } | DeclKey::Derived { .. } => {
            let site = rename::key_site(&checked.snapshots, number, key);
            let named = site.as_ref().and_then(|site| {
                let snapshot = checked.snapshots.get(site.snapshot)?;
                let binding = benitoite_core::ide::symbols::binding_candidate(
                    &checked.snapshots,
                    site.snapshot,
                    snapshot_binding(snapshot, site)?,
                )?;
                symbol(&checked.snapshots, &binding)
            });
            match named {
                Some(named) => format!("{} `{}`", named.kind, named.names.qualified),
                None => format!("{key:?}"),
            }
        }
    }
}

// 宣言の名前の位置の束縛。
fn snapshot_binding(
    snapshot: &benitoite_core::ide::snapshot::Snapshot,
    site: &Site,
) -> Option<benitoite_core::base::BindingId> {
    let resolved = match (&snapshot.result.program, snapshot.result.ide.as_ref()) {
        (Some(program), _) => &program.resolved,
        (None, Some(stages)) => stages.partial.as_ref()?.resolved.as_ref()?,
        (None, None) => return None,
    };
    resolved
        .bindings
        .iter()
        .find(|(_, found)| found.span == Some(site.span))
        .map(|(binding, _)| binding)
        .filter(|binding| {
            kind_name(resolved.bindings.get(*binding).map_or(
                benitoite_core::resolve::BindingKind::NamespaceRoot,
                |found| found.kind,
            )) != "namespaceRoot"
        })
}

// 正規化した編集の一覧の JSON の SHA-256（`previewId`）。
fn preview_id(checked: &Checked, plan: &RenamePlan) -> String {
    let value = json!(plan.files.iter().map(|file| json!({
        "file": checked.plan.display(&file.key),
        "sourceSha256": sha256_hex(&file.source),
        "edits": file.edits.iter().map(|edit| json!([edit.start, edit.end, edit.before, edit.after])).collect::<Vec<_>>(),
    })).collect::<Vec<_>>());
    format!("sha256:{}", sha256_hex(value.to_string().as_bytes()))
}

// 一つのファイルの unified diff（前後 3 行の文脈）。名前は改行を含まないので、行の数は書き換えの前後で同じ。
fn unified_diff(display: &str, file: &FileEdits) -> String {
    const CONTEXT: usize = 3;
    let old = file.source.as_slice();
    let new = file.rewritten();
    let old_lines = split_lines(old);
    let new_lines = split_lines(&new);
    let mut changed: Vec<usize> = Vec::new();
    for (number, (start, _)) in line_starts(old).into_iter().enumerate() {
        let end = old_lines
            .get(number)
            .map_or(start, |line| start.saturating_add(line.len()));
        if file.edits.iter().any(|edit| {
            let at = usize::try_from(edit.start).unwrap_or(usize::MAX);
            start <= at && at < end.max(start.saturating_add(1))
        }) {
            changed.push(number);
        }
    }
    let mut hunks: Vec<(usize, usize)> = Vec::new();
    for line in changed.iter().copied() {
        let from = line.saturating_sub(CONTEXT);
        let to = line
            .saturating_add(CONTEXT)
            .saturating_add(1)
            .min(old_lines.len());
        match hunks.last_mut() {
            Some(last) if from <= last.1 => last.1 = to,
            _ => hunks.push((from, to)),
        }
    }
    let shown = |line: &[u8]| -> String {
        let text = String::from_utf8_lossy(line);
        let text = text.strip_suffix('\n').unwrap_or(&text);
        let text = text.strip_suffix('\r').unwrap_or(text);
        escape_terminal_controls(text)
    };
    let display = escape_terminal_controls(display);
    let mut out = format!("--- a/{display}\n+++ b/{display}\n");
    for (from, to) in hunks {
        let length = to.saturating_sub(from);
        out.push_str(&format!(
            "@@ -{},{length} +{},{length} @@\n",
            from.saturating_add(1),
            from.saturating_add(1)
        ));
        let mut line = from;
        while line < to {
            if changed.contains(&line) {
                let mut run = line;
                while run < to && changed.contains(&run) {
                    run = run.saturating_add(1);
                }
                for number in line..run {
                    out.push_str(&format!(
                        "-{}\n",
                        shown(old_lines.get(number).copied().unwrap_or_default())
                    ));
                }
                for number in line..run {
                    out.push_str(&format!(
                        "+{}\n",
                        shown(new_lines.get(number).copied().unwrap_or_default())
                    ));
                }
                line = run;
            } else {
                out.push_str(&format!(
                    " {}\n",
                    shown(old_lines.get(line).copied().unwrap_or_default())
                ));
                line = line.saturating_add(1);
            }
        }
    }
    out
}

// 行に分ける（改行を含めたまま）。
fn split_lines(text: &[u8]) -> Vec<&[u8]> {
    let mut lines = Vec::new();
    let mut start = 0usize;
    for (at, byte) in text.iter().enumerate() {
        if *byte == b'\n' {
            lines.push(text.get(start..=at).unwrap_or_default());
            start = at.saturating_add(1);
        }
    }
    if start < text.len() {
        lines.push(text.get(start..).unwrap_or_default());
    }
    lines
}

// 行ごとの始まりのバイトの位置。
fn line_starts(text: &[u8]) -> Vec<(usize, ())> {
    split_lines(text)
        .iter()
        .scan(0usize, |at, line| {
            let start = *at;
            *at = at.saturating_add(line.len());
            Some((start, ()))
        })
        .collect()
}

// 処理系の不具合の報告。
fn write_internal(args: &IdeArgs, env: &CliEnv, kind: &'static str, detail: &str) -> u8 {
    let diagnostic = internal_diagnostic(text::STAGE_IDE, detail, None, FaultThread::Main);
    query::write_unchecked(args, env, kind, Status::InternalError, &diagnostic)
}
