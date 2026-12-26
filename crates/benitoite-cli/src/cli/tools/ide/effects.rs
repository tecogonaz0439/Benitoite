//! `benitoite ide effects [<target>] [--effect=<name>] [--depth=<n>]`: 関数かラムダのエフェクトが、本体の
//! どの呼び出しや構文から入るか。
//!
//! 対象はトップレベルの関数、実装の中の関数、位置で指すラムダで、省けば根の `main.bnt` の `main` とする。
//! 結果は、宣言したエフェクトの上限と、エフェクトごとの出どころの木である。型検査まで進まなかった
//! プログラムでは答えず `checkError` とする。

use benitoite_core::base::Span;
use benitoite_core::diag::render::escape_terminal_controls as escape;
use benitoite_core::ide::effects::{
    DictionarySource, EffectEntry, Effects, EffectsTarget, OriginKind, OriginNode, OriginSyntax,
    RootMain, UnknownOrigins, effects, is_function, lambda_at, root_main,
};
use benitoite_core::ide::hover::file_program;
use benitoite_core::ide::query::symbol;
use benitoite_core::ide::target::{self, TargetSpec};
use benitoite_core::ide::{Message, MessageKind, SourcePosition, Status};
use serde_json::{Value, json};

use crate::cli::CliEnv;

use super::args::{Format, IdeArgs, Operation};
use super::query::{self, Checked};
use super::report::{self, Report};
use super::text;

/// `--depth` を書かないときの深さ（直接の出どころだけ）。
const DEFAULT_DEPTH: u32 = 1;

/// `effects` を実行し、終了状態を返す。
pub fn run(args: &IdeArgs, env: &CliEnv) -> u8 {
    let kind = Operation::Effects.format_name();
    let written = args.arguments.first().cloned().unwrap_or_default();
    let checked = match query::check(args, env, kind) {
        Ok(checked) => checked,
        Err(code) => return code,
    };
    // 値は 1 以上の十進の数（引数の解釈が確かめた）。辿る段の数の上限を超える値は上限に丸める
    let depth = args
        .values
        .get("--depth")
        .and_then(|value| value.parse::<u64>().ok())
        .map_or(DEFAULT_DEPTH, |value| {
            u32::try_from(value).unwrap_or(u32::MAX)
        });
    let effect = args.values.get("--effect").map(String::as_str);
    // 位置の形の対象では、答えに使うプログラムを対象のファイルの正のプログラムとする
    let mut answered = None;
    let mut lambda = None;
    if let TargetSpec::Position { path, line, column } = target::parse(&written)
        && let Some((key, module_file)) =
            super::hover::position_file(&checked, env, &path, line, column)
        && let Some(number) = file_program(&checked.snapshots, &key, module_file)
    {
        answered = Some(number);
        if let Some(column) = column
            && benitoite_core::ide::hover::name_site(
                &checked.snapshots,
                &key,
                module_file,
                line,
                column,
            )
            .is_none()
        {
            lambda = lambda_at(&checked.snapshots, number, &key, line, column).map(|site| {
                EffectsTarget::Lambda {
                    snapshot: number,
                    site,
                }
            });
        }
    }
    let target = match lambda {
        Some(target) => target,
        None if args.arguments.is_empty() => match root_main(&checked.snapshots) {
            RootMain::Found(candidate) => EffectsTarget::Function(candidate),
            RootMain::Unresolved(number) => {
                return write_unchecked(args, env, kind, &checked, &written, None, Some(number));
            }
            RootMain::Missing => {
                return query::write_query_error(
                    args,
                    env,
                    kind,
                    &checked,
                    &written,
                    Message::new(MessageKind::NotFound, text::EFFECTS_NO_MAIN.to_owned()),
                );
            }
        },
        None => {
            let found = match checked.target(&env.working_directory, &written) {
                Ok(found) => found,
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
                        text::EFFECTS_NOT_FUNCTION.replace("{target}", &written),
                    ),
                );
            }
            EffectsTarget::Function(found.candidate)
        }
    };
    let found = match &target {
        EffectsTarget::Function(candidate) => symbol(&checked.snapshots, candidate),
        EffectsTarget::Lambda { .. } => None,
    };
    let Some(answer) = effects(&checked.snapshots, &target, depth, effect) else {
        return write_unchecked(
            args,
            env,
            kind,
            &checked,
            &written,
            found.as_ref(),
            answered,
        );
    };
    let used = answered.unwrap_or(answer.snapshot);
    let (stage, complete) =
        benitoite_core::ide::snapshot::answer_stage(checked.snapshots.get(used));
    let diagnostics = checked.diagnostics_of(used);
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
                results: vec![json!({
                    "symbol": symbol,
                    "declared": declared_value(&checked, &answer),
                    "effects": answer.effects.as_ref().map(|entries| entries
                        .iter()
                        .map(|entry| entry_value(&checked, answer.snapshot, entry))
                        .collect::<Vec<_>>()),
                })],
                summary: Value::Null,
                page: None,
                diagnostics,
                messages: checked.messages(),
            };
            report::write_json(env, &report, Status::Ok)
        }
        Format::Text => {
            let out = answer_text(&checked, &target, found.as_ref(), &answer, effect);
            let _result = env.stdout.write_bytes(out.as_bytes());
            query::write_messages(env, &checked.messages());
            report::exit_code(Status::Ok)
        }
    }
}

// 型検査まで進まなかったプログラムの報告（`checkError`）。
fn write_unchecked(
    args: &IdeArgs,
    env: &CliEnv,
    kind: &'static str,
    checked: &Checked,
    written: &str,
    found: Option<&benitoite_core::ide::query::Symbol>,
    answered: Option<usize>,
) -> u8 {
    let used = answered.or(found.map(|found| found.snapshot)).unwrap_or(0);
    let (stage, complete) =
        benitoite_core::ide::snapshot::answer_stage(checked.snapshots.get(used));
    let mut message = Message::new(
        MessageKind::CheckStopped,
        // 対象を省いたときは、対象にした根の `main` の名前で示す
        text::EFFECTS_UNCHECKED.replace(
            "{target}",
            if written.is_empty() { "main" } else { written },
        ),
    );
    message.help.push(text::UNRESOLVED_HELP.to_owned());
    let mut messages = checked.messages();
    messages.push(message);
    match args.format {
        Format::Json => {
            let symbol = found.map_or(Value::Null, |found| checked.symbol_value(found));
            let report = Report {
                kind,
                status: Status::CheckError,
                complete,
                stage: Some(stage),
                workspace: Some(checked.workspace()),
                target: json!({"input": written, "symbol": symbol}),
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

fn position(checked: &Checked, snapshot: usize, span: Span) -> Option<SourcePosition> {
    let file = checked
        .snapshots
        .get(snapshot)?
        .file_key(span.file)?
        .clone();
    checked.position(snapshot, &file, span)
}

fn location(checked: &Checked, snapshot: usize, span: Span) -> (Value, Value) {
    match position(checked, snapshot, span) {
        Some(found) => (
            Value::from(found.position()),
            report::location_value(&found, ""),
        ),
        None => (Value::Null, Value::Null),
    }
}

fn declared_value(checked: &Checked, answer: &Effects) -> Value {
    let declared = &answer.declared;
    json!({
        "expanded": declared.expanded,
        "bounds": declared.bounds.iter().map(|bound| json!({
            "name": bound.name,
            "scope": benitoite_core::diag::scope_json::range_value(
                &benitoite_core::types::scope::expr::RangeExpr::Absolute(bound.scope.clone()),
            ),
        })).collect::<Vec<_>>(),
        "fileUses": declared.file_uses.iter().map(|(effect, span)| {
            let (_, location) = location(checked, answer.snapshot, *span);
            json!({"effect": effect, "location": location})
        }).collect::<Vec<_>>(),
    })
}

fn entry_value(checked: &Checked, snapshot: usize, entry: &EffectEntry) -> Value {
    json!({
        "effect": entry.effect,
        "escapes": entry.escapes,
        "origins": entry.origins.iter().map(|node| node_value(checked, snapshot, node)).collect::<Vec<_>>(),
    })
}

fn node_value(checked: &Checked, snapshot: usize, node: &OriginNode) -> Value {
    let (at, place) = location(checked, snapshot, node.span);
    let callee = node
        .callee
        .as_ref()
        .and_then(|candidate| symbol(&checked.snapshots, candidate))
        .map_or(Value::Null, |found| checked.symbol_value(&found));
    let handled = node.handled_by.map_or(Value::Null, |span| {
        let (at, place) = location(checked, snapshot, span);
        json!({"position": at, "location": place})
    });
    let mut value = json!({
        "position": at,
        "location": place,
        "kind": node.kind.as_str(),
        "callee": callee,
        "handledBy": handled,
        "children": node.children.as_ref().map(|children| children
            .iter()
            .map(|child| node_value(checked, snapshot, child))
            .collect::<Vec<_>>()),
    });
    // 型クラスのメソッドを使う節だけに、辞書の出どころの欄を足す（無視しても節の意味が変わらない欄なので、
    // 形式の版は同じ）
    if let Some(dictionary) = &node.dictionary
        && let Value::Object(fields) = &mut value
    {
        fields.insert(
            "dictionary".to_owned(),
            dictionary_value(checked, snapshot, dictionary),
        );
    }
    value
}

// 辞書の出どころ。具体の実装は `{source: "implementation", implementation, function}`、制約は
// `{source: "constraint", constraint}`、型検査が辞書を控えなかったときは null。
fn dictionary_value(checked: &Checked, snapshot: usize, dictionary: &DictionarySource) -> Value {
    match dictionary {
        DictionarySource::Implementation {
            implementation,
            function,
        } => {
            let (at, place) = location(checked, snapshot, *implementation);
            let function = function
                .as_ref()
                .and_then(|candidate| symbol(&checked.snapshots, candidate))
                .map_or(Value::Null, |found| checked.symbol_value(&found));
            json!({
                "source": "implementation",
                "implementation": {"position": at, "location": place},
                "function": function,
            })
        }
        DictionarySource::Constraint { constraint } => {
            let (at, place) = location(checked, snapshot, *constraint);
            json!({
                "source": "constraint",
                "constraint": {"position": at, "location": place},
            })
        }
        DictionarySource::Unknown => Value::Null,
    }
}

// 辞書の出どころの行（テキストの形式）。型検査が辞書を控えなかったときは行を出さない。
fn dictionary_text(
    checked: &Checked,
    snapshot: usize,
    dictionary: &DictionarySource,
) -> Option<String> {
    let at = |span: Span| {
        escape(
            &position(checked, snapshot, span)
                .map_or_else(|| text::NO_SOURCE.to_owned(), |found| found.position()),
        )
    };
    match dictionary {
        DictionarySource::Implementation {
            implementation,
            function,
        } => {
            let function = function
                .as_ref()
                .and_then(|candidate| symbol(&checked.snapshots, candidate));
            match function {
                Some(found) => {
                    let place = found
                        .span
                        .and_then(|span| checked.position(found.snapshot, &found.file, span))
                        .map_or_else(|| text::NO_SOURCE.to_owned(), |found| found.position());
                    Some(
                        text::EFFECTS_IMPLEMENTATION_FUNCTION
                            .replace("{implementation}", &at(*implementation))
                            .replace("{function}", &escape(&found.names.qualified))
                            .replace("{position}", &escape(&place)),
                    )
                }
                None => Some(
                    text::EFFECTS_IMPLEMENTATION.replace("{implementation}", &at(*implementation)),
                ),
            }
        }
        DictionarySource::Constraint { constraint } => {
            Some(text::EFFECTS_CONSTRAINT.replace("{position}", &at(*constraint)))
        }
        DictionarySource::Unknown => None,
    }
}

// テキストの形式: 見出し、宣言した上限、エフェクトごとの出どころの木。
fn answer_text(
    checked: &Checked,
    target: &EffectsTarget,
    found: Option<&benitoite_core::ide::query::Symbol>,
    answer: &Effects,
    filter: Option<&str>,
) -> String {
    let heading_position = match (target, found) {
        (EffectsTarget::Lambda { snapshot, site }, _) => position(checked, *snapshot, site.span),
        (EffectsTarget::Function(_), Some(found)) => found
            .span
            .and_then(|span| checked.position(found.snapshot, &found.file, span)),
        (EffectsTarget::Function(_), None) => None,
    }
    .map_or_else(
        || text::NO_SOURCE.to_owned(),
        |found| escape(&found.position()),
    );
    let mut out = match (target, found) {
        (EffectsTarget::Function(_), Some(found)) => text::EFFECTS_HEADING
            .replace("{kind}", found.kind)
            .replace("{name}", &escape(&found.names.qualified)),
        (EffectsTarget::Lambda { .. }, _) | (EffectsTarget::Function(_), None) => {
            text::EFFECTS_LAMBDA_HEADING.to_owned()
        }
    }
    .replace("{position}", &heading_position);
    let declared = match &answer.declared.expanded {
        Some(names) if names.is_empty() => text::EFFECTS_NONE.to_owned(),
        Some(names) => escape(&names.join(", ")),
        None => text::HOVER_UNKNOWN.to_owned(),
    };
    out.push_str(&text::EFFECTS_DECLARED.replace("{effects}", &declared));
    // 範囲を書いた上限だけを、名前に範囲を続けて示す（`File.Read["/data/**"]`）
    let ranged: Vec<String> = answer
        .declared
        .bounds
        .iter()
        .filter(|bound| bound.scope != benitoite_core::types::scope::Range::Top)
        .map(|bound| format!("{}{}", bound.name, bound.scope.suffix()))
        .collect();
    if !ranged.is_empty() {
        out.push_str(&text::EFFECTS_BOUNDS.replace("{bounds}", &escape(&ranged.join(", "))));
    }
    for (effect, span) in &answer.declared.file_uses {
        let at = position(checked, answer.snapshot, *span)
            .map_or_else(|| text::NO_SOURCE.to_owned(), |found| found.position());
        out.push_str(
            &text::EFFECTS_FILE_USES
                .replace("{effect}", &escape(effect))
                .replace("{position}", &escape(&at)),
        );
    }
    match &answer.effects {
        None => out.push_str(match answer.unknown {
            Some(UnknownOrigins::NoCheckedBody) => text::EFFECTS_NO_CHECKED_BODY,
            Some(UnknownOrigins::Unfinished) | None => text::EFFECTS_UNFINISHED,
        }),
        Some(entries) if entries.is_empty() => match filter {
            Some(name) => {
                out.push_str(&text::EFFECTS_NO_ORIGINS_OF.replace("{effect}", &escape(name)))
            }
            None => out.push_str(text::EFFECTS_NO_ORIGINS),
        },
        Some(entries) => {
            for entry in entries {
                out.push('\n');
                let line = if entry.escapes {
                    text::EFFECTS_ENTRY
                } else {
                    text::EFFECTS_ENTRY_HANDLED
                };
                out.push_str(&line.replace("{effect}", &escape(&entry.effect)));
                for node in &entry.origins {
                    node_text(checked, answer.snapshot, &entry.effect, node, 4, &mut out);
                }
            }
        }
    }
    out
}

fn node_text(
    checked: &Checked,
    snapshot: usize,
    effect: &str,
    node: &OriginNode,
    indent: usize,
    out: &mut String,
) {
    let lead = " ".repeat(indent);
    let at = position(checked, snapshot, node.span);
    let label = match node.syntax {
        Some(OriginSyntax::With) => text::EFFECTS_SYNTAX_WITH.to_owned(),
        Some(OriginSyntax::Die) => text::EFFECTS_SYNTAX_DIE.to_owned(),
        None => node
            .callee
            .as_ref()
            .and_then(|candidate| symbol(&checked.snapshots, candidate))
            .map_or_else(
                || text::EFFECTS_NO_CALLEE.to_owned(),
                |found| found.names.qualified,
            ),
    };
    let mut line = text::EFFECTS_NODE
        .replace(
            "{position}",
            &escape(
                &at.as_ref()
                    .map_or_else(|| text::NO_SOURCE.to_owned(), SourcePosition::position),
            ),
        )
        .replace("{label}", &escape(&label))
        .replace("{kind}", &escape(&kind_text(effect, node)));
    if let Some(span) = node.handled_by {
        let handled = position(checked, snapshot, span)
            .map_or_else(|| text::NO_SOURCE.to_owned(), |found| found.position());
        line.push_str(&text::EFFECTS_HANDLED_BY.replace("{position}", &escape(&handled)));
    }
    out.push_str(&lead);
    out.push_str(&line);
    out.push('\n');
    if let Some(dictionary) = node
        .dictionary
        .as_ref()
        .and_then(|dictionary| dictionary_text(checked, snapshot, dictionary))
    {
        out.push_str(&lead);
        out.push_str("  ");
        out.push_str(&dictionary);
        out.push('\n');
    }
    if let Some(focus) = position(checked, snapshot, node.focus)
        && let Some(line_text) = checked
            .snapshots
            .get(snapshot)
            .and_then(|found| found.result.sources.get(node.focus.file))
            .and_then(|source| source.line_text(focus.start.line))
            .map(|bytes| String::from_utf8_lossy(bytes).trim_end().to_owned())
    {
        for excerpt_line in super::references::excerpt(focus.start.line, &line_text, &focus).lines()
        {
            out.push_str(&lead);
            out.push_str("  ");
            out.push_str(excerpt_line);
            out.push('\n');
        }
    }
    if let Some(children) = &node.children {
        for child in children {
            node_text(
                checked,
                snapshot,
                effect,
                child,
                indent.saturating_add(4),
                out,
            );
        }
    }
}

// 節の種類の表示。操作の呼び出しには、そのエフェクトの名前を添える（`operation of Console.Write`）。
fn kind_text(effect: &str, node: &OriginNode) -> String {
    match node.kind {
        OriginKind::Operation => {
            return text::EFFECTS_KIND_OPERATION_OF.replace("{effect}", effect);
        }
        OriginKind::Call
        | OriginKind::Instantiation
        | OriginKind::TraitConstraint
        | OriginKind::Syntax
        | OriginKind::Recursive => {}
    }
    match node.kind {
        OriginKind::Operation => text::EFFECTS_KIND_OPERATION,
        OriginKind::Call => text::EFFECTS_KIND_CALL,
        OriginKind::Instantiation => text::EFFECTS_KIND_INSTANTIATION,
        OriginKind::TraitConstraint => text::EFFECTS_KIND_TRAIT,
        OriginKind::Syntax => text::EFFECTS_KIND_SYNTAX,
        OriginKind::Recursive => text::EFFECTS_KIND_RECURSIVE,
    }
    .to_owned()
}
