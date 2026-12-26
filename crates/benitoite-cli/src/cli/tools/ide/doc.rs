//! `benitoite ide doc <query>... [--brief]`: モジュールと宣言の API を、シグネチャとドキュメントコメントで示す。
//!
//! クエリは、空の文字列（モジュールの一覧）、モジュールの名前（`//!` の説明とトップレベルの宣言）、宣言の
//! 名前、`*` を含むグロブ（合う宣言）のどれかである。複数のクエリを一度に渡せ、結果はクエリの順に並べる。
//! 見つからないクエリは `notFound` の誤りとし、綴りの近い名前を添える。ほかのクエリの結果は示す。
//! `--brief` は一つの宣言を一行で示し、JSON では説明を最初の一文にする。

use benitoite_core::ide::declaration::{builder_signatures, first_sentence};
use benitoite_core::ide::doc::{DocModule, find_module, glob, module_members, modules};
use benitoite_core::ide::query::{Symbol, symbol};
use benitoite_core::ide::snapshot::FileKey;
use benitoite_core::ide::symbols::Candidate;
use benitoite_core::ide::{Message, MessageKind, Status};
use serde_json::{Value, json};

use crate::cli::CliEnv;

use super::args::{Format, IdeArgs, Operation};
use super::query::{self, Checked};
use super::report::{self, Report};
use super::text;

/// 結果の要素一つ。
enum Found {
    /// 一覧のモジュール（空のクエリ）か、名前で引いたモジュールとその宣言
    Module {
        query: String,
        module: DocModule,
        members: Option<Vec<Symbol>>,
    },
    /// 宣言
    Declaration { query: String, symbol: Box<Symbol> },
}

/// `doc` を実行し、終了状態を返す。
pub fn run(args: &IdeArgs, env: &CliEnv) -> u8 {
    let kind = Operation::Doc.format_name();
    let checked = match query::check(args, env, kind) {
        Ok(checked) => checked,
        Err(code) => return code,
    };
    let brief = args.flags.contains("--brief");
    let all = modules(&checked.snapshots);
    let mut found: Vec<Found> = Vec::new();
    let mut failures: Vec<query::TargetFailure> = Vec::new();
    for written in &args.arguments {
        match answer(&checked, env, &all, written) {
            Ok(mut answers) => found.append(&mut answers),
            Err(failure) => failures.push(*failure),
        }
    }
    let status = failures
        .first()
        .map_or(Status::Ok, |failure| failure.status);
    let mut messages = checked.messages();
    messages.extend(failures.into_iter().map(|failure| failure.message));
    let (stage, complete) = checked.stage();
    let (page, items) = query::page(args, &found);
    match args.format {
        Format::Json => {
            let results = items
                .iter()
                .map(|item| found_value(&checked, item, brief))
                .collect();
            let report = Report {
                kind,
                status,
                complete,
                stage: Some(stage),
                workspace: Some(checked.workspace()),
                target: Value::Null,
                results,
                summary: Value::Null,
                page: Some(page),
                diagnostics: checked.diagnostics(),
                messages,
            };
            report::write_json(env, &report, status)
        }
        Format::Text => {
            let mut out = String::new();
            for item in &items {
                out.push_str(&found_text(&checked, item, brief));
            }
            let shown = items.len();
            let total = found.len();
            let next = usize::try_from(args.offset)
                .unwrap_or(usize::MAX)
                .saturating_add(shown);
            if next < total {
                out.push_str(
                    &text::DOC_PAGE
                        .replace("{shown}", &shown.to_string())
                        .replace("{total}", &total.to_string())
                        .replace("{next}", &next.to_string()),
                );
            }
            query::write_messages(env, &messages);
            let written = crate::cli::write_plain(&env.stdout, &out);
            if written == benitoite_vm::runtime::run::EXIT_OK {
                report::exit_code(status)
            } else {
                written
            }
        }
    }
}

// クエリ一つの答え。
fn answer(
    checked: &Checked,
    env: &CliEnv,
    all: &[DocModule],
    written: &str,
) -> Result<Vec<Found>, Box<query::TargetFailure>> {
    if written.is_empty() {
        return Ok(all
            .iter()
            .map(|module| Found::Module {
                query: String::new(),
                module: module.clone(),
                members: None,
            })
            .collect());
    }
    if written.contains('*') {
        let symbols: Vec<Found> = glob(&checked.snapshots, written)
            .iter()
            .filter_map(|candidate| symbol(&checked.snapshots, candidate))
            .map(|found| Found::Declaration {
                query: written.to_owned(),
                symbol: Box::new(found),
            })
            .collect();
        if symbols.is_empty() {
            return Err(Box::new(query::TargetFailure {
                status: Status::QueryError,
                message: Message::new(
                    MessageKind::NotFound,
                    text::DOC_NO_MATCH.replace("{query}", written),
                ),
            }));
        }
        return Ok(symbols);
    }
    if let Some(module) = find_module(all, written) {
        if module.snapshot.is_none() {
            // どのプログラムも読まなかった標準ライブラリのモジュールの宣言は、名前解決の表が無いので示せない
            let mut message = Message::new(
                MessageKind::NotFound,
                text::DOC_MODULE_NOT_READ.replace("{module}", &module.name),
            );
            message
                .help
                .push(text::DOC_MODULE_NOT_READ_HELP.replace("{module}", &module.name));
            return Err(Box::new(query::TargetFailure {
                status: Status::QueryError,
                message,
            }));
        }
        let members = module_members(&checked.snapshots, &module)
            .iter()
            .filter_map(|candidate: &Candidate| symbol(&checked.snapshots, candidate))
            .collect();
        return Ok(vec![Found::Module {
            query: written.to_owned(),
            module,
            members: Some(members),
        }]);
    }
    let target = checked.target(&env.working_directory, written)?;
    let Some(found) = symbol(&checked.snapshots, &target.candidate) else {
        return Err(Box::new(query::TargetFailure {
            status: Status::QueryError,
            message: Message::new(
                MessageKind::NotFound,
                text::NOT_FOUND.replace("{target}", written),
            ),
        }));
    };
    Ok(vec![Found::Declaration {
        query: written.to_owned(),
        symbol: Box::new(found),
    }])
}

// `--brief` の記号の JSON: 説明を最初の一文にする。
fn symbol_value(checked: &Checked, found: &Symbol, brief: bool) -> Value {
    let mut value = checked.symbol_value(found);
    if brief
        && let Some(object) = value.as_object_mut()
        && let Some(doc) = &found.doc
    {
        object.insert("doc".to_owned(), Value::from(first_sentence(doc)));
    }
    value
}

// モジュールのファイルの表示のパス。依存のパッケージのファイルは、読んだプログラムのソースの名前。
fn module_file(checked: &Checked, module: &DocModule) -> Option<String> {
    match &module.key {
        FileKey::Dependency(_) => {
            let snapshot = checked.snapshots.get(module.snapshot?)?;
            let (file, _) = snapshot.keys.iter().find(|(_, key)| **key == module.key)?;
            Some(snapshot.result.sources.get(*file)?.name().to_owned())
        }
        FileKey::Plain(_) => checked.display(module.snapshot.unwrap_or(0), &module.key, None),
    }
}

// ソースに宣言も束縛も無い構築器の操作のシグネチャ（同梱の Skill の文書と同じ表示）。ほかのモジュールは空。
fn builtin_signatures(module: &DocModule) -> Vec<String> {
    if !module.read_only {
        return Vec::new();
    }
    let Some(rest) = module.name.strip_prefix("Benitoite.") else {
        return Vec::new();
    };
    let rest = rest.strip_prefix("Unofficial.").unwrap_or(rest);
    let path: Vec<&str> = rest.split('.').collect();
    builder_signatures(&path)
}

fn found_value(checked: &Checked, found: &Found, brief: bool) -> Value {
    match found {
        Found::Module {
            query,
            module,
            members,
        } => json!({
            "query": query,
            "symbol": Value::Null,
            "module": {
                "name": module.name,
                "file": module_file(checked, module),
                "doc": module.doc.as_deref().map(|doc| if brief { first_sentence(doc) } else { doc.to_owned() }),
                "readOnly": module.read_only,
                "builtinSignatures": builtin_signatures(module),
            },
            "members": members.as_ref().map(|members| members
                .iter()
                .map(|member| symbol_value(checked, member, brief))
                .collect::<Vec<_>>()),
        }),
        Found::Declaration { query, symbol } => json!({
            "query": query,
            "symbol": symbol_value(checked, symbol, brief),
            "module": Value::Null,
            "members": Value::Null,
        }),
    }
}

fn found_text(checked: &Checked, found: &Found, brief: bool) -> String {
    match found {
        Found::Module {
            module, members, ..
        } => {
            let file = module_file(checked, module).unwrap_or_default();
            let mut out = text::DOC_MODULE
                .replace("{name}", &module.name)
                .replace("{file}", &file);
            let Some(members) = members else {
                // 一覧のモジュールは説明の最初の一文だけ
                if let Some(doc) = &module.doc {
                    out.push_str(&indent(&first_sentence(doc), 1));
                }
                return out;
            };
            if let Some(doc) = &module.doc {
                out.push_str(&indent(
                    &if brief {
                        first_sentence(doc)
                    } else {
                        doc.clone()
                    },
                    1,
                ));
            }
            for member in members {
                if !brief {
                    out.push('\n');
                }
                out.push_str(&declaration_text(checked, member, brief, 1));
            }
            let signatures = builtin_signatures(module);
            if !signatures.is_empty() && !brief {
                out.push('\n');
            }
            for signature in signatures {
                out.push_str(&indent(&signature, 1));
            }
            out
        }
        Found::Declaration { symbol, .. } => {
            let mut out = declaration_text(checked, symbol, brief, 0);
            if !brief {
                out.push('\n');
            }
            out
        }
    }
}

// 宣言一つ。`--brief` は修飾名とシグネチャと説明の最初の一文を一行に、ほかは見出しの行・シグネチャ・説明を
// 字下げして示す。
fn declaration_text(checked: &Checked, found: &Symbol, brief: bool, depth: usize) -> String {
    let signature = found.signature.as_deref();
    let escape = benitoite_core::diag::render::escape_terminal_controls;
    if brief {
        let flat =
            signature.map(|signature| signature.split_whitespace().collect::<Vec<_>>().join(" "));
        let mut line = text::DOC_BRIEF_LINE
            .replace("{name}", &found.names.qualified)
            .replace("{signature}", flat.as_deref().unwrap_or(found.kind));
        if let Some(doc) = &found.doc {
            line.push_str(&text::DOC_BRIEF_DOC.replace("{doc}", &first_sentence(doc)));
        }
        return format!("{}{}\n", "  ".repeat(depth), escape(&line));
    }
    let position = found
        .span
        .and_then(|span| checked.position(found.snapshot, &found.file, span))
        .map(|position| position.position())
        .or_else(|| checked.display(found.snapshot, &found.file, None))
        .unwrap_or_else(|| text::NO_SOURCE.to_owned());
    let mut out = indent(
        &text::DOC_HEADING
            .replace("{kind}", found.kind)
            .replace("{name}", &found.names.qualified)
            .replace("{visibility}", found.visibility.as_str())
            .replace("{position}", &position),
        depth,
    );
    if let Some(signature) = signature {
        out.push_str(&indent(&escape(signature), depth.saturating_add(1)));
    }
    if let Some(effects) = &found.effects
        && !effects.is_empty()
    {
        out.push_str(&indent(
            &text::DOC_EFFECTS.replace("{effects}", &effects.join(", ")),
            depth.saturating_add(1),
        ));
    }
    if let Some(doc) = &found.doc {
        out.push_str(&indent(&escape(doc), depth.saturating_add(1)));
    }
    out
}

// 各行を `depth` 段字下げし、改行で終える。空の行は字下げしない。
fn indent(text: &str, depth: usize) -> String {
    let prefix = "  ".repeat(depth);
    let mut out = String::new();
    for line in text.lines() {
        if !line.is_empty() {
            out.push_str(&prefix);
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}
