//! `benitoite ide doc <query>... [--brief]`: モジュールと宣言の API を、シグネチャとドキュメントコメントで示す。
//!
//! クエリは、空の文字列（モジュールの一覧）、モジュールの名前（`//!` の説明とトップレベルの宣言）、宣言の
//! 名前、`*` を含むグロブ（合う宣言）のどれかである。複数のクエリを一度に渡せ、結果はクエリの順に並べる。
//! 見つからないクエリは `notFound` の誤りとし、綴りの近い名前を添える。ほかのクエリの結果は示す。
//! `--brief` は一つの宣言を一行で示し、JSON では説明を最初の一文にする。

use benitoite_core::diag::render::escape_terminal_controls as escape;
use benitoite_core::ide::declaration::{builder_signatures, first_sentence};
use benitoite_core::ide::doc::{
    DocModule, SourceMember, find_module, glob, module_members, modules, source_declaration,
    source_members, unresolved_sources,
};
use benitoite_core::ide::query::{Symbol, Visibility, symbol};
use benitoite_core::ide::snapshot::FileKey;
use benitoite_core::ide::symbols::Candidate;
use benitoite_core::ide::target::{self, TargetSpec};
use benitoite_core::ide::{Message, MessageKind, Related, SourcePosition, Status};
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
        members: Option<Vec<Member>>,
    },
    /// 宣言
    Declaration { query: String, member: Member },
}

/// 宣言一つ。どのプログラムも読まなかった標準ライブラリのモジュールの宣言は、埋め込みのソースから作る。
enum Member {
    Checked(Box<Symbol>),
    Source(Box<SourceMember>),
}

/// テキストの形式で描く宣言の欄。
struct View {
    kind: &'static str,
    qualified: String,
    visibility: Visibility,
    opaque: bool,
    position: String,
    signature: Option<String>,
    effects: Option<Vec<String>>,
    doc: Option<String>,
}

/// `doc` を実行し、終了状態を返す。引数の無い `doc` は空のクエリ（モジュールの一覧）と同じ。
pub fn run(args: &IdeArgs, env: &CliEnv) -> u8 {
    let kind = Operation::Doc.format_name();
    let checked = match query::check(args, env, kind) {
        Ok(checked) => checked,
        Err(code) => return code,
    };
    let brief = args.flags.contains("--brief");
    let all = modules(&checked.snapshots);
    let queries: Vec<String> = if args.arguments.is_empty() {
        vec![String::new()]
    } else {
        args.arguments.clone()
    };
    let mut found: Vec<Found> = Vec::new();
    let mut failures: Vec<query::TargetFailure> = Vec::new();
    for written in &queries {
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
            // 要素の間は、`--brief` でなければ空の行で区切る
            let mut out = String::new();
            for (number, item) in items.iter().enumerate() {
                if number > 0 && !brief {
                    out.push('\n');
                }
                out.push_str(&found_text(&checked, item, brief));
            }
            let shown = items.len();
            let total = found.len();
            let next = usize::try_from(args.offset)
                .unwrap_or(usize::MAX)
                .saturating_add(shown);
            if next < total {
                if !brief && shown > 0 {
                    out.push('\n');
                }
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
                member: Member::Checked(Box::new(found)),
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
        // どのプログラムも読まなかった標準ライブラリのモジュールは、埋め込みのソースから宣言を作る
        let members = if module.snapshot.is_none() {
            source_members(&module)
                .into_iter()
                .map(|member| Member::Source(Box::new(member)))
                .collect()
        } else {
            module_members(&checked.snapshots, &module)
                .iter()
                .filter_map(|candidate: &Candidate| symbol(&checked.snapshots, candidate))
                .map(|found| Member::Checked(Box::new(found)))
                .collect()
        };
        return Ok(vec![Found::Module {
            query: written.to_owned(),
            module,
            members: Some(members),
        }]);
    }
    let target = match checked.target(&env.working_directory, written) {
        Ok(target) => target,
        Err(failure) => {
            // 読んだプログラムの表に無い名前は、どのプログラムも読まなかった標準ライブラリのモジュールの
            // 宣言から探す。名前解決の前で止まったワークスペースでも、標準ライブラリの宣言はソースから引ける
            if matches!(
                failure.message.kind,
                MessageKind::NotFound | MessageKind::CheckStopped
            ) && matches!(target::parse(written), TargetSpec::Name { .. })
            {
                let mut members =
                    source_declaration(&unresolved_sources(&checked.snapshots, all), written);
                if members.len() == 1
                    && let Some(member) = members.pop()
                {
                    return Ok(vec![Found::Declaration {
                        query: written.to_owned(),
                        member: Member::Source(Box::new(member)),
                    }]);
                }
                if !members.is_empty() {
                    let mut message = Message::new(
                        MessageKind::Ambiguous,
                        text::AMBIGUOUS.replace("{target}", written),
                    );
                    message.related = members
                        .iter()
                        .map(|member| Related {
                            location: member_position(checked, member),
                            label: format!("{} `{}`", member.kind, member.names.qualified),
                        })
                        .collect();
                    return Err(Box::new(query::TargetFailure {
                        status: Status::QueryError,
                        message,
                    }));
                }
            }
            return Err(failure);
        }
    };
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
        member: Member::Checked(Box::new(found)),
    }])
}

// 埋め込みのソースから作った宣言の位置。
fn member_position(checked: &Checked, member: &SourceMember) -> Option<SourcePosition> {
    let file = checked.display(0, &member.file, None)?;
    member.position(&file)
}

// 宣言の JSON（記号の欄）。`--brief` は説明を最初の一文にする。
fn member_value(checked: &Checked, member: &Member, brief: bool) -> Value {
    let (mut value, doc) = match member {
        Member::Checked(found) => (checked.symbol_value(found), found.doc.as_deref()),
        Member::Source(member) => {
            let location = member_position(checked, member);
            (
                json!({
                    "name": member.name,
                    "qualifiedName": member.names.qualified,
                    "kind": member.kind,
                    "module": member.names.module,
                    "file": checked.display(0, &member.file, None),
                    "visibility": member.visibility.as_str(),
                    "opaque": member.opaque,
                    "location": location.as_ref().map(|location| report::location_value(location, "")),
                    "derivedFrom": Value::Null,
                    "position": location.as_ref().map(SourcePosition::position),
                    "signature": member.signature,
                    "effects": Value::Null,
                    "doc": member.doc,
                }),
                member.doc.as_deref(),
            )
        }
    };
    if brief
        && let Some(object) = value.as_object_mut()
        && let Some(doc) = doc
    {
        object.insert("doc".to_owned(), Value::from(first_sentence(doc)));
    }
    value
}

// テキストの形式で描く欄。
fn view(checked: &Checked, member: &Member) -> View {
    match member {
        Member::Checked(found) => View {
            kind: found.kind,
            qualified: found.names.qualified.clone(),
            visibility: found.visibility,
            opaque: found.opaque,
            position: found
                .span
                .and_then(|span| checked.position(found.snapshot, &found.file, span))
                .map(|position| position.position())
                .or_else(|| checked.display(found.snapshot, &found.file, None))
                .unwrap_or_else(|| text::NO_SOURCE.to_owned()),
            signature: found.signature.clone(),
            effects: found.effects.clone(),
            doc: found.doc.clone(),
        },
        Member::Source(member) => View {
            kind: member.kind,
            qualified: member.names.qualified.clone(),
            visibility: member.visibility,
            opaque: member.opaque,
            position: member_position(checked, member)
                .map(|position| position.position())
                .or_else(|| checked.display(0, &member.file, None))
                .unwrap_or_else(|| text::NO_SOURCE.to_owned()),
            signature: member.signature.clone(),
            effects: None,
            doc: member.doc.clone(),
        },
    }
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
                .map(|member| member_value(checked, member, brief))
                .collect::<Vec<_>>()),
        }),
        Found::Declaration { query, member } => json!({
            "query": query,
            "symbol": member_value(checked, member, brief),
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
            let mut out = indent(
                &text::DOC_MODULE
                    .replace("{name}", &module.name)
                    .replace("{file}", &escape(&file)),
                0,
            );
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
                out.push_str(&declaration_text(&view(checked, member), brief, 1));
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
        Found::Declaration { member, .. } => declaration_text(&view(checked, member), brief, 0),
    }
}

// 宣言一つ。`--brief` は修飾名とシグネチャと説明の最初の一文を一行に、ほかは見出しの行・シグネチャ・説明を
// 字下げして示す。見出しは種類・修飾名・公開の水準（ソースに書く形）・`@opaque` の印・位置。
fn declaration_text(view: &View, brief: bool, depth: usize) -> String {
    let signature = view.signature.as_deref();
    if brief {
        let flat =
            signature.map(|signature| signature.split_whitespace().collect::<Vec<_>>().join(" "));
        let mut line = text::DOC_BRIEF_LINE
            .replace("{name}", &view.qualified)
            .replace("{signature}", flat.as_deref().unwrap_or(view.kind));
        if let Some(doc) = &view.doc {
            line.push_str(&text::DOC_BRIEF_DOC.replace("{doc}", &first_sentence(doc)));
        }
        return indent(&line, depth);
    }
    let mut visibility = view.visibility.written().to_owned();
    if view.opaque {
        visibility.push_str(text::DOC_OPAQUE);
    }
    let mut out = indent(
        &text::DOC_HEADING
            .replace("{kind}", view.kind)
            .replace("{name}", &view.qualified)
            .replace("{visibility}", &visibility)
            .replace("{position}", &escape(&view.position)),
        depth,
    );
    if let Some(signature) = signature {
        out.push_str(&indent(signature, depth.saturating_add(1)));
    }
    if let Some(effects) = &view.effects
        && !effects.is_empty()
    {
        out.push_str(&indent(
            &text::DOC_EFFECTS.replace("{effects}", &effects.join(", ")),
            depth.saturating_add(1),
        ));
    }
    if let Some(doc) = &view.doc {
        out.push_str(&indent(doc, depth.saturating_add(1)));
    }
    out
}

// 各行を `depth` 段字下げし、改行で終える。空の行は字下げしない。行ごとに端末の制御文字を逃がす（改行で
// 分けてから逃がすので、複数行の宣言の頭とドキュメントコメントの改行は残る）。
fn indent(text: &str, depth: usize) -> String {
    let prefix = "  ".repeat(depth);
    let mut out = String::new();
    for line in text.lines() {
        if !line.is_empty() {
            out.push_str(&prefix);
            out.push_str(&escape(line));
        }
        out.push('\n');
    }
    out
}
