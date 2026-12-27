//! `benitoite ide search-type '<query>' [--scope=workspace|all] [--pure]`: 関数の型で、呼べる宣言を探す。
//!
//! 問い合わせの構文と照合の規則は `benitoite_core::ide::search_type` にある。ここは結果を描く。
//! 問い合わせの構文の誤りは `invalidTypeQuery`、名前の見つからない型とエフェクトは `notFound`、
//! 複数の宣言に当たる名前は `ambiguous` とする（いずれも `queryError`）。

use benitoite_core::diag::render::escape_terminal_controls as escape;
use benitoite_core::ide::query::symbol;
use benitoite_core::ide::search_type::{
    self as search, Found, NameError, Scope, any_typechecked, parse_query, resolve_query,
};
use benitoite_core::ide::symbols::symbol_name;
use benitoite_core::ide::{Message, MessageKind, Related, Stage, Status};
use serde_json::{Value, json};

use crate::cli::CliEnv;

use super::args::{Format, IdeArgs, Operation};
use super::query::{self, Checked, TargetFailure};
use super::report::{self, Report};

/// 文言（設計書 02-10「Message language」）。
pub mod text {
    pub const INVALID_QUERY: &str = "{detail} at column {column} of the type query";
    pub const QUERY_HELP: &str = "write a function type such as `function(List[Integer]) -> Integer` or `function[T](List[T]) -> Option[T]`; parameter names may be left out, and `_` matches any type";
    pub const TYPE_NOT_FOUND: &str =
        "cannot find the type `{name}` at column {column} of the type query";
    pub const EFFECT_NOT_FOUND: &str =
        "cannot find the effect `{name}` at column {column} of the type query";
    pub const AMBIGUOUS: &str =
        "`{name}` at column {column} of the type query names more than one declaration";
    pub const UNCHECKED: &str =
        "cannot search by type, because the check stopped before type checking";
    pub const PURE_WITH_USES: &str = "`--pure` cannot be used with `uses` in the type query";
    pub const NO_MATCH: &str = "no declaration matches `{query}`\n";
    pub const LINE: &str = "{name}: {signature}    {match}\n";
    pub const REORDERED: &str = "reordered";
    pub const PAGE: &str =
        "showing {shown} of {total} results; write `--offset={next}` for the rest\n";
    pub const NONE: &str = "(none)";
    pub const ARGUMENTS: &str =
        "`{name}` at column {column} of the type query takes {expected}, but {found} written";
    pub const NO_ARGUMENTS: &str = "no type arguments";
    pub const ONE_ARGUMENT: &str = "1 type argument";
    pub const MANY_ARGUMENTS: &str = "{count} type arguments";
    pub const ONE_WRITTEN: &str = "1 is";
    pub const MANY_WRITTEN: &str = "{count} are";
    /// 型検査まで進まなかったか、誤りで止まったプログラムがあるときの行
    pub const INCOMPLETE_ONE: &str = "note: 1 program stopped before the last stage (earliest: `{stage}`), so the results may be incomplete\n";
    pub const INCOMPLETE_MANY: &str = "note: {count} of {programs} programs stopped before the last stage (earliest: `{stage}`), so the results may be incomplete\n";
    /// 上限のために、全ての合わせ方を試さなかった候補があったときの行
    pub const LIMITED: &str = "note: some declarations were compared without trying every parameter order or `Failure.Fail` pairing (every order is tried only up to 6 parameters, or 4 in a nested function type, and at most 4,096 extra orders and pairings per declaration), so the results may be incomplete\n";
}

/// `search-type` を実行し、終了状態を返す。
pub fn run(args: &IdeArgs, env: &CliEnv) -> u8 {
    let kind = Operation::SearchType.format_name();
    let checked = match query::check(args, env, kind) {
        Ok(checked) => checked,
        Err(code) => return code,
    };
    let written = args.arguments.first().map_or("", String::as_str);
    let target = json!({"input": written, "symbol": Value::Null});
    let failure = |status: Status, message: Message| {
        query::write_failure_with(
            args,
            env,
            kind,
            &checked,
            target.clone(),
            TargetFailure { status, message },
        )
    };
    let parsed = match parse_query(written) {
        Ok(parsed) => parsed,
        Err(error) => {
            let mut message = Message::new(
                MessageKind::InvalidTypeQuery,
                text::INVALID_QUERY
                    .replace("{detail}", &error.detail)
                    .replace("{column}", &error.column.to_string()),
            );
            message.help.push(text::QUERY_HELP.to_owned());
            return failure(Status::QueryError, message);
        }
    };
    let pure = args.flags.contains("--pure");
    if pure && parsed.uses.is_some() {
        return failure(
            Status::QueryError,
            Message::new(
                MessageKind::InvalidTypeQuery,
                text::PURE_WITH_USES.to_owned(),
            ),
        );
    }
    // `.bnt` のファイルも `package.bnt` も無いワークスペースは、探す宣言が無いので空の答えにする
    // （ほかの操作と同じく `stage: "checked"`・`complete: true`）
    if !checked.snapshots.is_empty() && !any_typechecked(&checked.snapshots) {
        let mut message = Message::new(MessageKind::CheckStopped, text::UNCHECKED.to_owned());
        message.help.push(super::text::UNRESOLVED_HELP.to_owned());
        return failure(Status::CheckError, message);
    }
    let searched = if checked.snapshots.is_empty() {
        search::Searched::default()
    } else {
        let resolved = match resolve_query(&checked.snapshots, &parsed) {
            Ok(resolved) => resolved,
            Err(error) => return failure(Status::QueryError, name_message(&checked, &error)),
        };
        let scope = if args
            .values
            .get("--scope")
            .is_some_and(|scope| scope == "workspace")
        {
            Scope::Workspace
        } else {
            Scope::All
        };
        search::search(&checked.snapshots, &resolved, scope, pure)
    };
    let found = searched.found;
    let (stage, complete) = checked.stage();
    let messages = checked.messages();
    let (page, items) = query::page(args, &found);
    match args.format {
        Format::Json => {
            let results = items
                .iter()
                .filter_map(|found| found_value(&checked, found))
                .collect();
            let report = Report {
                kind,
                status: Status::Ok,
                complete,
                stage: Some(stage),
                workspace: Some(checked.workspace()),
                target,
                results,
                summary: Value::Null,
                page: Some(page),
                diagnostics: checked.diagnostics(),
                messages,
            };
            report::write_json(env, &report, Status::Ok)
        }
        Format::Text => {
            let mut out = String::new();
            for found in &items {
                out.push_str(&found_text(&checked, found));
            }
            if found.is_empty() {
                out.push_str(&text::NO_MATCH.replace("{query}", &escape(written)));
            }
            let shown = items.len();
            let next = usize::try_from(args.offset)
                .unwrap_or(usize::MAX)
                .saturating_add(shown);
            if next < found.len() {
                out.push_str(
                    &text::PAGE
                        .replace("{shown}", &shown.to_string())
                        .replace("{total}", &found.len().to_string())
                        .replace("{next}", &next.to_string()),
                );
            }
            // 上限のために見落としたかもしれないことを示す（JSON の `complete` と `messages` は変えない）
            if searched.limited {
                out.push_str(text::LIMITED);
            }
            // 結果が空でも、宣言が無いとは限らないことを示す（`diagnostics` の注記と同じ形）
            if !complete {
                let stopped = checked
                    .snapshots
                    .iter()
                    .filter(|snapshot| snapshot.stage() != Stage::Checked)
                    .count();
                out.push_str(
                    &if checked.snapshots.len() == 1 {
                        text::INCOMPLETE_ONE
                    } else {
                        text::INCOMPLETE_MANY
                    }
                    .replace("{count}", &stopped.to_string())
                    .replace("{programs}", &checked.snapshots.len().to_string())
                    .replace("{stage}", stage.as_str()),
                );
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

fn name_message(checked: &Checked, error: &NameError) -> Message {
    match error {
        NameError::NotFound {
            written,
            column,
            effect,
        } => Message::new(
            MessageKind::NotFound,
            if *effect {
                text::EFFECT_NOT_FOUND
            } else {
                text::TYPE_NOT_FOUND
            }
            .replace("{name}", written)
            .replace("{column}", &column.to_string()),
        ),
        NameError::Ambiguous {
            written,
            column,
            candidates,
        } => {
            let mut message = Message::new(
                MessageKind::Ambiguous,
                text::AMBIGUOUS
                    .replace("{name}", written)
                    .replace("{column}", &column.to_string()),
            );
            message.related = candidates
                .iter()
                .filter_map(|candidate| {
                    let found = symbol(&checked.snapshots, candidate)?;
                    let location = found
                        .span
                        .and_then(|span| checked.position(found.snapshot, &found.file, span));
                    Some(Related {
                        location,
                        label: format!("{} `{}`", found.kind, found.names.qualified),
                    })
                })
                .collect();
            message
        }
        NameError::Arguments {
            written,
            column,
            expected,
            found,
        } => {
            let count = |count: usize, one: &str, many: &str| {
                if count == 1 { one } else { many }.replace("{count}", &count.to_string())
            };
            let expected = if *expected == 0 {
                text::NO_ARGUMENTS.to_owned()
            } else {
                count(*expected, text::ONE_ARGUMENT, text::MANY_ARGUMENTS)
            };
            let mut message = Message::new(
                MessageKind::InvalidTypeQuery,
                text::ARGUMENTS
                    .replace("{name}", written)
                    .replace("{column}", &column.to_string())
                    .replace("{expected}", &expected)
                    .replace(
                        "{found}",
                        &count(*found, text::ONE_WRITTEN, text::MANY_WRITTEN),
                    ),
            );
            message.help.push(text::QUERY_HELP.to_owned());
            message
        }
    }
}

// 代入を `T = Integer, _ = String` の形にする。
fn substitution_text(found: &Found) -> String {
    found
        .substitution
        .iter()
        .map(|entry| format!("{} = {}", entry.variable, entry.ty))
        .collect::<Vec<_>>()
        .join(", ")
}

fn match_text(found: &Found) -> String {
    let mut out = found.kind.as_str().to_owned();
    if found.reordered {
        out.push_str(", ");
        out.push_str(text::REORDERED);
    }
    if !found.substitution.is_empty() {
        out.push_str(": ");
        out.push_str(&substitution_text(found));
    }
    out
}

fn found_text(checked: &Checked, found: &Found) -> String {
    let name = symbol_name(&checked.snapshots, &found.candidate)
        .map_or_else(String::new, |name| name.qualified);
    // レコードの署名は欄を並べた宣言の全体なので、テキストの一行には頭の行だけを示す（JSON は全体）。
    // `@opaque` などの属性の行は、頭の行と合わせる
    let signature = symbol(&checked.snapshots, &found.candidate)
        .and_then(|found| {
            let signature = found.signature?;
            Some(if found.kind == "record" {
                let mut head = Vec::new();
                for line in signature.lines() {
                    head.push(line);
                    if !line.trim_start().starts_with('@') {
                        break;
                    }
                }
                head.join(" ")
            } else {
                signature
            })
        })
        .map_or_else(
            || text::NONE.to_owned(),
            |signature| signature.split_whitespace().collect::<Vec<_>>().join(" "),
        );
    text::LINE
        .replace("{name}", &escape(&name))
        .replace("{signature}", &escape(&signature))
        .replace("{match}", &escape(&match_text(found)))
}

fn found_value(checked: &Checked, found: &Found) -> Option<Value> {
    let symbol = symbol(&checked.snapshots, &found.candidate)?;
    Some(json!({
        "symbol": checked.symbol_value(&symbol),
        "signature": symbol.signature,
        "match": {
            "kind": found.kind.as_str(),
            "reordered": found.reordered,
            "substitution": found.substitution.iter().map(|entry| json!({
                "variable": entry.variable,
                "type": entry.ty,
            })).collect::<Vec<_>>(),
        },
        "score": found.score,
    }))
}
