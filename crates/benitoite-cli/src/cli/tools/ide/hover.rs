//! `benitoite ide hover <target>`: 位置の名前か式の、種類・型・エフェクト・篩の述語・ドキュメントコメント。
//!
//! 名前の位置と名前の形の対象では記号を示す。名前でない式の位置（演算子・リテラル・呼び出しの括弧の中）
//! では、位置を覆う一番内側の式を示し、記号を null にする。型が誤りを含むか決まらなかった式は
//! `unknown` と示す。

use benitoite_core::diag::render::escape_terminal_controls as escape;
use benitoite_core::ide::builder::builder_hover;
use benitoite_core::ide::hover::{
    Hover, HoverExpression, HoverType, expression_hover, file_program, name_site, symbol_hover,
};
use benitoite_core::ide::query::{Symbol, symbol};
use benitoite_core::ide::target::{self, TargetSpec};
use benitoite_core::ide::{Message, MessageKind, Status};
use benitoite_core::resolve::LocalKind;
use serde_json::{Value, json};

use crate::cli::CliEnv;

use super::args::{Format, IdeArgs, Operation};
use super::query::{self, Checked};
use super::report::{self, Report};
use super::text;
use super::workspace::Plan;

/// `hover` を実行し、終了状態を返す。
pub fn run(args: &IdeArgs, env: &CliEnv) -> u8 {
    let kind = Operation::Hover.format_name();
    let written = args.arguments.first().cloned().unwrap_or_default();
    let checked = match query::check(args, env, kind) {
        Ok(checked) => checked,
        Err(code) => return code,
    };
    // 構築器の型と専用の操作は束縛を持たないので、名前から記号を作り、`doc` と同じシグネチャを示す
    if let Some(found) = super::definition::builder_position(&checked, env, &written) {
        let hover = builder_hover(found.clone());
        return write(args, env, kind, &checked, &written, Some(&found), &hover);
    }
    // 列を書いた位置の形で、位置が名前に当たらなければ、位置を覆う一番内側の式を示す
    let mut use_site = None;
    let mut position = None;
    if let TargetSpec::Position { path, line, column } = target::parse(&written)
        && let Some((key, module_file)) = position_file(&checked, env, &path, line, column)
    {
        if let Some(column) = column {
            use_site = name_site(&checked.snapshots, &key, module_file, line, column);
            if use_site.is_none()
                && let Some(hover) =
                    expression_hover(&checked.snapshots, &key, module_file, line, column)
            {
                return write(args, env, kind, &checked, &written, None, &hover);
            }
        }
        position = Some((key, module_file));
    }
    let target = match checked.target(&env.working_directory, &written) {
        Ok(target) => target,
        Err(failure) => {
            if let Some(found) = super::definition::builder_by_name(&checked, &written, &failure) {
                let hover = builder_hover(found.clone());
                return write(args, env, kind, &checked, &written, Some(&found), &hover);
            }
            return query::write_failure(args, env, kind, &checked, &written, *failure);
        }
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
    let mut hover = symbol_hover(
        &checked.snapshots,
        &target.candidate,
        found.clone(),
        use_site,
    );
    // 位置の形の対象では、宣言の型を別のプログラムから引いても、答えに使うプログラムは対象のファイルの
    // 正のプログラムとする（`stage`・`complete`・`diagnostics`）
    if let Some((key, module_file)) = &position
        && let Some(number) = file_program(&checked.snapshots, key, *module_file)
    {
        hover.snapshot = number;
    }
    write(args, env, kind, &checked, &written, Some(&found), &hover)
}

/// 位置の形の対象のファイルの鍵と、モジュールのファイルか。ファイルがワークスペースに無いか、位置が
/// ファイルの外なら `None`（誤りは対象の引き当てが報告する）。
pub(super) fn position_file(
    checked: &Checked,
    env: &CliEnv,
    path: &str,
    line: u32,
    column: Option<u32>,
) -> Option<(String, bool)> {
    let key = checked
        .plan
        .target_file(&env.working_directory, path)
        .ok()?;
    let snapshot = checked
        .snapshots
        .iter()
        .find(|snapshot| snapshot.reads(&key))?;
    let source = snapshot.source(&key)?;
    Plan::check_position(source, path, line, column).ok()?;
    let module_file = !checked
        .snapshots
        .iter()
        .any(|snapshot| snapshot.entry.as_deref() == Some(key.as_str()));
    Some((key, module_file))
}

fn write(
    args: &IdeArgs,
    env: &CliEnv,
    kind: &'static str,
    checked: &Checked,
    written: &str,
    found: Option<&Symbol>,
    hover: &Hover,
) -> u8 {
    let used = checked.snapshots.get(hover.snapshot);
    let (stage, complete) = benitoite_core::ide::snapshot::answer_stage(used);
    let diagnostics = checked.diagnostics_of(hover.snapshot);
    match args.format {
        Format::Json => {
            let symbol = found.map_or(Value::Null, |found| checked.symbol_value(found));
            let expression = hover
                .expression
                .as_ref()
                .map_or(Value::Null, |expression| {
                    let location = expression_position(checked, expression);
                    json!({
                        "position": location.as_ref().map(benitoite_core::ide::SourcePosition::position),
                        "location": location.as_ref().map(|location| report::location_value(location, "")),
                        "syntax": expression.site.syntax,
                    })
                });
            let (ty, known, unknown) = match &hover.ty {
                HoverType::Known(ty) => (Value::from(ty.as_str()), true, Value::Null),
                HoverType::Unknown(kind) => (Value::Null, false, Value::from(kind.as_str())),
                HoverType::Unchecked => (Value::Null, false, Value::Null),
                HoverType::None => (Value::Null, true, Value::Null),
            };
            let report = Report {
                kind,
                status: Status::Ok,
                complete,
                stage: Some(stage),
                workspace: Some(checked.workspace()),
                target: json!({"input": written, "symbol": symbol}),
                results: vec![json!({
                    "symbol": symbol,
                    "expression": expression,
                    "type": ty,
                    "typeKnown": known,
                    "unknownKind": unknown,
                    "typeArguments": hover.type_arguments.iter().map(|argument| json!({
                        "parameter": argument.parameter,
                        "type": argument.ty,
                    })).collect::<Vec<_>>(),
                    // エフェクトが決まらなかったときは null、無いと決まったときだけ空の配列にする
                    // （記号の `effects` と同じ区別）
                    "effects": hover.effects,
                    "predicate": hover.predicate,
                    "doc": hover.doc,
                })],
                summary: Value::Null,
                page: None,
                diagnostics,
                messages: checked.messages(),
            };
            report::write_json(env, &report, Status::Ok)
        }
        Format::Text => {
            let out = match (found, &hover.expression) {
                (Some(found), _) => symbol_text(checked, found, hover),
                (None, Some(expression)) => expression_text(checked, expression, hover),
                (None, None) => String::new(),
            };
            let _result = env.stdout.write_bytes(out.as_bytes());
            query::write_messages(env, &checked.messages());
            report::exit_code(Status::Ok)
        }
    }
}

fn expression_position(
    checked: &Checked,
    expression: &HoverExpression,
) -> Option<benitoite_core::ide::SourcePosition> {
    let snapshot = checked.snapshots.get(expression.snapshot)?;
    let key = snapshot.file_key(expression.site.span.file)?.clone();
    checked.position(expression.snapshot, &key, expression.site.span)
}

// 記号の位置の表示。ソースを持たない記号はファイルの表示のパスか `(no source)`。
fn symbol_position(checked: &Checked, found: &Symbol) -> String {
    found
        .span
        .and_then(|span| checked.position(found.snapshot, &found.file, span))
        .map(|position| position.position())
        .or_else(|| checked.symbol_file(found))
        .unwrap_or_else(|| text::NO_SOURCE.to_owned())
}

// 記号の答え。局所の束縛は一行（名前・型・束縛の種類・位置）、ほかは `doc` と同じ見出しの行に続けて、
// 公開の水準を除いた宣言の頭、型、型引数、エフェクト、篩の述語、ドキュメントコメントを字下げして示す。
fn symbol_text(checked: &Checked, found: &Symbol, hover: &Hover) -> String {
    let position = symbol_position(checked, found);
    if let Some(local) = hover.local {
        let mut out = text::HOVER_LOCAL
            .replace("{name}", &escape(&found.name))
            .replace("{type}", &escape(&type_text(&hover.ty)))
            .replace("{binding}", local_kind(local))
            .replace("{position}", &escape(&position));
        details(&mut out, hover, false);
        return out;
    }
    let mut visibility = found.visibility.written().to_owned();
    if found.opaque {
        visibility.push_str(text::DOC_OPAQUE);
    }
    let mut out = text::HOVER_HEADING
        .replace("{kind}", found.kind)
        .replace("{name}", &escape(&found.names.qualified))
        .replace("{visibility}", &visibility)
        .replace("{position}", &escape(&position));
    let signature = found.signature.as_deref().map(without_visibility);
    if let Some(signature) = &signature {
        out.push_str(&indent(signature));
    }
    // 宣言の頭が型を示すときは、型の行を、型引数を具体化したときと型の決まらないときだけ示す
    let show_type = match &hover.ty {
        HoverType::None => false,
        HoverType::Known(_) => signature.is_none() || !hover.type_arguments.is_empty(),
        HoverType::Unknown(_) | HoverType::Unchecked => true,
    };
    if show_type {
        out.push_str(&indent(
            &text::HOVER_TYPE.replace("{type}", &type_text(&hover.ty)),
        ));
    }
    details(&mut out, hover, found.effects.is_some());
    if let Some(doc) = &hover.doc {
        out.push_str(&indent(doc));
    }
    out
}

// 式の答え。見出しの行（式の種類と位置）に続けて、型、型引数、エフェクト、篩の述語を字下げして示す。
fn expression_text(checked: &Checked, expression: &HoverExpression, hover: &Hover) -> String {
    let position = expression_position(checked, expression)
        .map(|position| position.position())
        .unwrap_or_else(|| text::NO_SOURCE.to_owned());
    let mut out = text::HOVER_EXPRESSION
        .replace("{syntax}", expression.site.syntax)
        .replace("{position}", &escape(&position));
    out.push_str(&indent(
        &text::HOVER_TYPE.replace("{type}", &type_text(&hover.ty)),
    ));
    details(
        &mut out,
        hover,
        matches!(expression.site.syntax, "call" | "lambda"),
    );
    out
}

// 型引数、エフェクト、篩の述語の行。エフェクトの行は、エフェクトが決まったときだけ示し、`effects` が真
// （関数の類の記号、呼び出しとラムダの式）なら空でも `none` と示す。
fn details(out: &mut String, hover: &Hover, effects: bool) {
    if !hover.type_arguments.is_empty() {
        let arguments: Vec<String> = hover
            .type_arguments
            .iter()
            .map(|argument| {
                format!(
                    "{} = {}",
                    argument.parameter,
                    argument.ty.as_deref().unwrap_or(text::HOVER_UNKNOWN)
                )
            })
            .collect();
        out.push_str(&indent(
            &text::HOVER_TYPE_ARGUMENTS.replace("{arguments}", &arguments.join(", ")),
        ));
    }
    if let Some(found) = &hover.effects
        && (effects || !found.is_empty())
    {
        let names = if found.is_empty() {
            text::HOVER_NO_EFFECTS.to_owned()
        } else {
            found.join(", ")
        };
        out.push_str(&indent(&text::HOVER_EFFECTS.replace("{effects}", &names)));
    }
    if let Some(predicate) = &hover.predicate {
        out.push_str(&indent(
            &text::HOVER_PREDICATE.replace("{predicate}", predicate),
        ));
    }
}

fn type_text(ty: &HoverType) -> String {
    match ty {
        HoverType::Known(ty) => ty.clone(),
        HoverType::Unknown(_) | HoverType::Unchecked | HoverType::None => {
            text::HOVER_UNKNOWN.to_owned()
        }
    }
}

fn local_kind(kind: LocalKind) -> &'static str {
    match kind {
        LocalKind::Param => "parameter",
        LocalKind::LambdaParam => "lambda parameter",
        LocalKind::BindVar => "bind",
        LocalKind::PatternVar => "pattern",
        LocalKind::WithVar => "with",
        LocalKind::ClauseParam => "handler parameter",
    }
}

// 宣言の頭の始めの属性 `@opaque` と公開の水準の語（`public`・`public(package)`）を除く。見出しの行が示すため。
// 型の使用条件の `@extensible` は見出しの行に無いので一行目に残し、その後ろの公開の水準の語を除く。
pub(super) fn without_visibility(signature: &str) -> String {
    let mut kept = String::new();
    let mut rest = signature.trim_start();
    loop {
        let after_word = |word: &str| {
            rest.strip_prefix(word)
                .filter(|after| after.starts_with(char::is_whitespace))
        };
        if let Some(after) = after_word("@extensible") {
            kept.push_str("@extensible\n");
            rest = after.trim_start();
            continue;
        }
        let next = after_word("@opaque")
            .or_else(|| after_word("public(package)"))
            .or_else(|| after_word("public"));
        match next {
            Some(after) => rest = after.trim_start(),
            None => {
                kept.push_str(rest);
                return kept;
            }
        }
    }
}

// 各行を一段字下げし、改行で終える。空の行は字下げしない。行ごとに端末の制御文字を逃がす。
fn indent(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        if !line.is_empty() {
            out.push_str("  ");
            out.push_str(&escape(line));
        }
        out.push('\n');
    }
    out
}
