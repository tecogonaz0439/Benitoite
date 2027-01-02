//! `benitoite ide definition <target> [--context=<n>] [--full]`: 対象の宣言を、ドキュメントコメントと
//! 周りの行と一緒に示す。
//!
//! 既定は宣言の全体で、40 行を超える宣言は始めの 20 行と終わりの行を示して間を省く。標準ライブラリと
//! 依存のパッケージの宣言は `readOnly: true` とし、ソースに宣言の無い名前は `source: null` とする
//! （テキストの形式は、`doc` と同じくシグネチャと説明を示す）。構築器の型と専用の操作は
//! 束縛を持たないので、名前の段と組み込みの契約から記号を作る。

use benitoite_core::base::Source;
use benitoite_core::ide::builder::{builder_at, builder_named, builder_program, builder_symbol};
use benitoite_core::ide::hover::file_program;
use benitoite_core::ide::query::{Symbol, declaration_range, symbol};
use benitoite_core::ide::target::{self, TargetSpec};
use benitoite_core::ide::{MessageKind, Status};
use serde_json::{Value, json};

use crate::cli::CliEnv;

use super::args::{Format, IdeArgs, Operation};
use super::query::{self, Checked, TargetFailure};
use super::report::{self, Report};
use super::text;

/// 省かずに示す宣言の行の数の上限。
const FULL_LINES: u32 = 40;
/// 省くときに始めから示す行の数。
const HEAD_LINES: u32 = 20;

/// 示すソースの行。
struct Excerpt {
    start_line: u32,
    end_line: u32,
    lines: Vec<(u32, String)>,
    /// 省いた行の範囲（両端を含む）
    elided: Vec<(u32, u32)>,
}

/// `definition` を実行し、終了状態を返す。
pub fn run(args: &IdeArgs, env: &CliEnv) -> u8 {
    let kind = Operation::Definition.format_name();
    let written = args.arguments.first().cloned().unwrap_or_default();
    let checked = match query::check(args, env, kind) {
        Ok(checked) => checked,
        Err(code) => return code,
    };
    // 構築器の型と専用の操作は束縛を持たないので、宣言の引き当ての前（位置の形）か、見つからなかった後
    // （名前の形）に見分ける
    let found = match builder_position(&checked, env, &written) {
        Some(found) => found,
        None => match checked.target(&env.working_directory, &written) {
            Ok(target) => {
                let Some(found) = symbol(&checked.snapshots, &target.candidate) else {
                    return query::write_query_error(
                        args,
                        env,
                        kind,
                        &checked,
                        &written,
                        benitoite_core::ide::Message::new(
                            MessageKind::NotFound,
                            text::NOT_FOUND.replace("{target}", &written),
                        ),
                    );
                };
                found
            }
            Err(failure) => match builder_by_name(&checked, &written, &failure) {
                Some(found) => found,
                None => {
                    return query::write_failure(args, env, kind, &checked, &written, *failure);
                }
            },
        },
    };
    let context = args
        .values
        .get("--context")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(0);
    let full = args.flags.contains("--full");
    let excerpt = declaration_range(&checked.snapshots, &found).and_then(|range| {
        let span = found.span?;
        let source = checked
            .snapshots
            .get(found.snapshot)?
            .result
            .sources
            .get(span.file)?;
        Some(excerpt(
            source,
            source.line_of(range.start),
            source.line_of(range.end),
            context,
            full,
        ))
    });
    // 答えに使うのは、位置の形の対象では対象のファイルの正のプログラム、名前の形の対象では宣言の
    // ファイルを読んだ正のプログラムである（宣言のソースは宣言を読んだプログラムから示す）
    let mut answered = found.snapshot;
    if let TargetSpec::Position { path, line, column } = target::parse(&written)
        && let Some((key, module_file)) =
            super::hover::position_file(&checked, env, &path, line, column)
        && let Some(number) = file_program(&checked.snapshots, &key, module_file)
    {
        answered = number;
    }
    let used = checked.snapshots.get(answered);
    let (stage, complete) = benitoite_core::ide::snapshot::answer_stage(used);
    let diagnostics = checked.diagnostics_of(answered);
    match args.format {
        Format::Json => {
            let source = excerpt.as_ref().map_or(Value::Null, |excerpt| {
                json!({
                    "startLine": excerpt.start_line,
                    "endLine": excerpt.end_line,
                    "lines": excerpt.lines.iter().map(|(line, text)| json!({"line": line, "text": text})).collect::<Vec<_>>(),
                    "elided": excerpt.elided.iter().map(|(from, to)| json!({"fromLine": from, "toLine": to})).collect::<Vec<_>>(),
                })
            });
            let report = Report {
                kind,
                status: Status::Ok,
                complete,
                stage: Some(stage),
                workspace: Some(checked.workspace()),
                target: json!({"input": written, "symbol": checked.symbol_value(&found)}),
                results: vec![json!({
                    "symbol": checked.symbol_value(&found),
                    "readOnly": found.read_only,
                    "source": source,
                })],
                summary: Value::Null,
                page: None,
                diagnostics,
                messages: checked.messages(),
            };
            report::write_json(env, &report, Status::Ok)
        }
        Format::Text => {
            let position = found
                .span
                .and_then(|span| checked.position(found.snapshot, &found.file, span))
                .map(|position| position.position());
            let mut out = text::DEFINITION_HEADING
                .replace("{kind}", found.kind)
                .replace("{name}", &found.names.qualified)
                .replace(
                    "{position}",
                    &position.as_deref().map_or_else(
                        || text::NO_SOURCE.to_owned(),
                        benitoite_core::diag::render::escape_terminal_controls,
                    ),
                );
            if let Some(excerpt) = &excerpt {
                let width = excerpt.end_line.to_string().len().max(5);
                let mut elided = excerpt.elided.iter().peekable();
                for (line, text) in &excerpt.lines {
                    if let Some((from, _)) = elided.peek()
                        && *from <= *line
                    {
                        out.push_str(&format!("{:>width$} | ...\n", ""));
                        elided.next();
                    }
                    out.push_str(&format!(
                        "{line:>width$} | {}\n",
                        benitoite_core::diag::render::escape_terminal_controls(text)
                    ));
                }
            } else {
                // ソースに宣言の無い名前（数値型・構築器の型と操作・`Failure.raise`）は、`doc` と同じく
                // シグネチャと説明を示す（シグネチャがエフェクトを含むので、エフェクトの行は出さない）
                let lines = found
                    .signature
                    .iter()
                    .chain(&found.doc)
                    .flat_map(|text| text.lines());
                for line in lines {
                    if line.is_empty() {
                        out.push('\n');
                    } else {
                        out.push_str(&format!(
                            "  {}\n",
                            benitoite_core::diag::render::escape_terminal_controls(line)
                        ));
                    }
                }
            }
            query::write_messages(env, &checked.messages());
            let written = crate::cli::write_plain(&env.stdout, &out);
            if written == benitoite_vm::runtime::run::EXIT_OK {
                report::exit_code(Status::Ok)
            } else {
                written
            }
        }
    }
}

/// 位置の形の対象（列あり）が構築器の型か専用の操作に当たれば、その記号（`definition` と `hover`）。
pub(super) fn builder_position(checked: &Checked, env: &CliEnv, written: &str) -> Option<Symbol> {
    let TargetSpec::Position {
        path,
        line,
        column: Some(column),
    } = target::parse(written)
    else {
        return None;
    };
    let (key, module_file) = super::hover::position_file(checked, env, &path, line, Some(column))?;
    let (number, found) = builder_at(&checked.snapshots, &key, module_file, line, column)?;
    Some(builder_symbol(number, found))
}

/// 名前の形の対象がワークスペースと標準ライブラリの宣言に見つからず、構築器の型か専用の操作の名前なら、
/// その記号（`definition` と `hover`）。
pub(super) fn builder_by_name(
    checked: &Checked,
    written: &str,
    failure: &TargetFailure,
) -> Option<Symbol> {
    if failure.message.kind != MessageKind::NotFound {
        return None;
    }
    let TargetSpec::Name { segments } = target::parse(written) else {
        return None;
    };
    let found = builder_named(&segments)?;
    let number = builder_program(&checked.snapshots, found)?;
    Some(builder_symbol(number, found))
}

// 宣言の行 `first`〜`last` に前後の `context` 行を加え、`full` でなければ長い宣言の間を省く。
fn excerpt(source: &Source, first: u32, last: u32, context: u32, full: bool) -> Excerpt {
    let start_line = first.saturating_sub(context).max(1);
    let end_line = last.saturating_add(context).min(source.line_count().max(1));
    let declared = last.saturating_sub(first).saturating_add(1);
    let elided = if !full && declared > FULL_LINES {
        let from = first.saturating_add(HEAD_LINES);
        let to = last.saturating_sub(1);
        if from <= to {
            vec![(from, to)]
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };
    let lines = (start_line..=end_line)
        .filter(|line| !elided.iter().any(|(from, to)| from <= line && line <= to))
        .filter_map(|line| {
            source.line_text(line).map(|bytes| {
                (
                    line,
                    String::from_utf8_lossy(bytes)
                        .trim_end_matches(['\n', '\r'])
                        .to_owned(),
                )
            })
        })
        .collect();
    Excerpt {
        start_line,
        end_line,
        lines,
        elided,
    }
}
