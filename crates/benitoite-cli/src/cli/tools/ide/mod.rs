//! `benitoite ide`: エージェント向けのコードの探索と操作の CLI の口。
//!
//! 引数の解釈、ワークスペースのファイルの集め方、テキストと JSON の描画を受け持つ。
//! 問い合わせの本体は `benitoite_core::ide` にあり、ここはその結果を描くアダプタである。
//! `ide` は利用者のコードを実行せず、VM を起動しない。

use std::ffi::OsString;

use benitoite_core::ide::Status;

use crate::cli::CliEnv;

pub mod args;
pub mod definition;
pub mod diagnostics;
pub mod doc;
pub mod hover;
pub mod outline;
pub mod query;
pub mod references;
pub mod report;
pub mod workspace;

/// 報告の文言（設計書 02-10「Message language」）。
pub mod text {
    /// 処理系の不具合の報告の段の名前
    pub const STAGE_IDE: &str = "ide";
    pub const MISSING_OPERATION: &str = "missing `ide` operation";
    pub const UNKNOWN_OPERATION: &str = "unknown `ide` operation `{name}`";
    pub const MISSING_ARGUMENT: &str = "missing argument for `ide {operation}`";
    pub const MISSING_OPTION_VALUE: &str = "`{name}` takes a value; write `{name}=<value>`";
    /// 使い方の誤りの JSON の `kind`（操作が分からないとき）
    pub const USAGE_KIND: &str = "ideUsage";
    pub const FILE_NOT_IN_WORKSPACE: &str = "file `{path}` is not in the workspace";
    pub const WORKSPACE_FILES_HELP: &str = "the workspace is the `.bnt` files under `{root}`, collected as `benitoite test` collects a directory";
    pub const POSITION_OUTSIDE_FILE: &str = "line {line}, column {column} is outside `{path}`";
    pub const LINE_OUTSIDE_FILE: &str = "line {line} is outside `{path}`";
    pub const RELOCATED_FROM_WORKSPACE_ENTRY: &str =
        "reported when `ide` read every module of the workspace";
    pub const HASH_MISMATCH_NOTE_ONE: &str =
        "`ide` did not read the module files of the workspace ({count} file)";
    pub const HASH_MISMATCH_NOTE_MANY: &str =
        "`ide` did not read the module files of the workspace ({count} files)";
    pub const DEPENDENCY_ALIAS_FAILED: &str =
        "dependency `{alias}` could not be loaded, so this file was not read";
    pub const STDLIB_PREFIXED_FILE: &str = "module names starting with `Benitoite` refer to the standard library, so this file cannot be imported";
    /// テキストの形式の誤りと警告の見出し。`{severity}` は `error` か `warning`
    pub const MESSAGE_HEADING: &str = "{severity}({kind}): {message}\n";
    pub const MESSAGE_LOCATION: &str = "  --> {position}\n";
    pub const MESSAGE_NOTE_AT: &str = "  = note: {label} at {position}\n";
    pub const MESSAGE_NOTE: &str = "  = note: {label}\n";
    pub const MESSAGE_HELP: &str = "  = help: {help}\n";
    /// `diagnostics` のテキストの形式の、一覧の範囲の行
    pub const DIAGNOSTICS_PAGE: &str =
        "showing {shown} of {total} diagnostics; write `--offset={next}` for the rest\n";
    /// `diagnostics` のテキストの形式の、最後の段まで検査しなかったプログラムがあるときの行。
    /// 検査したプログラムが一つだけのとき
    pub const DIAGNOSTICS_INCOMPLETE_ONE: &str = "note: 1 program stopped before the last stage (earliest: `{stage}`), so diagnostics of later stages are missing\n";
    /// 検査したプログラムが二つ以上のとき
    pub const DIAGNOSTICS_INCOMPLETE_MANY: &str = "note: {count} of {programs} programs stopped before the last stage (earliest: `{stage}`), so diagnostics of later stages are missing\n";
    /// `diagnostics` のテキストの形式の、最後の件数の行
    pub const DIAGNOSTICS_SUMMARY: &str = "diagnostics: {errors}, {warnings}\n";
    pub const ERRORS_ONE: &str = "{count} error";
    pub const ERRORS_MANY: &str = "{count} errors";
    pub const WARNINGS_ONE: &str = "{count} warning";
    pub const WARNINGS_MANY: &str = "{count} warnings";
    pub const NOT_FOUND: &str = "cannot find `{target}` in the workspace";
    pub const SIMILAR_NAME_AT: &str = "a similar name exists: `{name}` at {position}";
    pub const SIMILAR_NAME: &str = "a similar name exists: `{name}`";
    pub const AMBIGUOUS: &str = "`{target}` names more than one declaration";
    pub const NO_NAME_AT_POSITION: &str = "there is no name at `{target}`";
    pub const NOT_RESOLVED: &str =
        "cannot tell what `{target}` names, because the check stopped before name resolution";
    pub const UNRESOLVED_HELP: &str =
        "`benitoite ide diagnostics` shows the errors that stopped the check";
    pub const NO_DECLARATION_AT_POSITION: &str =
        "the name at `{target}` does not name a declaration";
    /// 位置に名前が無いときに添える、その行の名前
    pub const NAME_ON_LINE: &str = "name `{name}` on this line";
    /// `references` のテキストの形式の見出し。`{declared}` は [`DECLARED_AT`] か空
    pub const REFERENCES_ONE: &str = "{count} reference to {kind} `{name}`{declared}\n";
    pub const REFERENCES_MANY: &str = "{count} references to {kind} `{name}`{declared}\n";
    pub const DECLARED_AT: &str = " (declared at {position})";
    pub const REFERENCE_LINE: &str = "{position}  in {enclosing}  ({role})\n";
    /// `--include-declaration` の、囲む宣言の無い宣言の所（トップレベルの宣言）
    pub const DECLARATION_LINE: &str = "{position}  ({role})\n";
    pub const REFERENCES_GROUP: &str = "{enclosing}: {count}\n";
    /// `--include-declaration` と `--group-by=declaration` の、トップレベルの宣言の所のまとまり
    pub const REFERENCES_GROUP_DECLARATION: &str = "declaration at {position}: {count}\n";
    /// 同じ名前の囲む宣言が二つ以上のファイルにあるときの、ファイルを添えた行
    pub const REFERENCES_GROUP_IN_FILE: &str = "{enclosing} ({file}): {count}\n";
    /// 名前解決の誤りで止まったプログラムがあるときの `references` のテキストの形式の行
    pub const REFERENCES_NAME_ERRORS_ONE: &str =
        "note: 1 name resolution error in the workspace, so the references may be incomplete\n";
    pub const REFERENCES_NAME_ERRORS_MANY: &str = "note: {count} name resolution errors in the workspace, so the references may be incomplete\n";
    /// 囲む宣言の無い所（モジュールの頭）
    pub const MODULE_HEADER: &str = "module header";
    /// `--include-declaration` の宣言の所の使い方の種類
    pub const DECLARATION_ROLE: &str = "declaration";
    /// `definition` のテキストの形式の見出し
    pub const DEFINITION_HEADING: &str = "{kind} {name}  {position}\n";
    /// ソースに宣言の無い名前の位置の代わり
    pub const NO_SOURCE: &str = "(no source)";
    /// `doc` のテキストの形式のモジュールの見出し
    pub const DOC_MODULE: &str = "module {name}  ({file})\n";
    /// `doc` のテキストの形式の宣言の見出し
    pub const DOC_HEADING: &str = "{kind} {name}  ({visibility}, {position})\n";
    /// `doc` のテキストの形式の宣言したエフェクト
    pub const DOC_EFFECTS: &str = "uses: {effects}\n";
    /// `doc --brief` の宣言の一行と、それに続ける説明の最初の一文
    pub const DOC_BRIEF_LINE: &str = "{name}: {signature}";
    pub const DOC_BRIEF_DOC: &str = "  // {doc}";
    /// `doc` のグロブに合う宣言が無いとき
    pub const DOC_NO_MATCH: &str = "no declaration in the workspace matches `{query}`";
    /// `doc` のテキストの形式の宣言の見出しの、`@opaque` を付けた型の印（公開の水準に続ける）
    pub const DOC_OPAQUE: &str = ", @opaque";
    /// `doc` のテキストの形式の、範囲の外の結果があるときの行
    pub const DOC_PAGE: &str =
        "showing {shown} of {total} results; write `--offset={next}` for the rest\n";
    /// `outline` のテキストの形式のファイルの見出し
    pub const OUTLINE_MODULE_FILE: &str = "{file} (module {module})\n";
    pub const OUTLINE_ENTRY_FILE: &str = "{file}\n";
    /// `outline --references` の宣言ごとの参照の数
    pub const OUTLINE_REFERENCES_ONE: &str = "  [{count} reference]";
    pub const OUTLINE_REFERENCES_MANY: &str = "  [{count} references]";
    /// `outline` の引数がモジュールとディレクトリの両方に当たったとき
    pub const MODULE_AND_DIRECTORY: &str =
        "`{name}` names both a module and a directory; showing the module";
    pub const MODULE_AND_DIRECTORY_HELP: &str = "write `{directory}` to show the directory";
    /// `hover` のテキストの形式の宣言の見出し（`doc` の見出しと同じ形）
    pub const HOVER_HEADING: &str = "{kind} {name}  ({visibility}, {position})\n";
    /// `hover` のテキストの形式の局所の束縛の一行。`{binding}` は束縛の種類（`parameter`・`bind` など）
    pub const HOVER_LOCAL: &str = "local {name}: {type}  ({binding}, {position})\n";
    /// `hover` のテキストの形式の名前でない式の見出し。`{syntax}` は JSON の `expression.syntax`
    pub const HOVER_EXPRESSION: &str = "{syntax} expression  {position}\n";
    pub const HOVER_TYPE: &str = "type: {type}";
    pub const HOVER_TYPE_ARGUMENTS: &str = "type arguments: {arguments}";
    pub const HOVER_EFFECTS: &str = "effects: {effects}";
    pub const HOVER_NO_EFFECTS: &str = "none";
    pub const HOVER_PREDICATE: &str = "predicate: {predicate}";
    /// 型が誤りを含むか決まらなかった式と型引数
    pub const HOVER_UNKNOWN: &str = "unknown";
}

/// `benitoite ide` の後の引数を解釈して実行し、終了状態を返す。
pub fn run_ide_cli(args: Vec<OsString>, env: CliEnv) -> u8 {
    let parsed = match args::parse(args) {
        Ok(parsed) => parsed,
        Err(error) => return usage_error(&env, &error),
    };
    // 解釈に成功するのは答えられる操作だけである（`Operation::implemented`）。
    // 操作を足す変更が、ここで操作ごとの本体を呼ぶ。
    match parsed.operation {
        args::Operation::Diagnostics => diagnostics::run(&parsed, &env),
        args::Operation::Definition => definition::run(&parsed, &env),
        args::Operation::References => references::run(&parsed, &env),
        args::Operation::Outline => outline::run(&parsed, &env),
        args::Operation::Doc => doc::run(&parsed, &env),
        args::Operation::Hover => hover::run(&parsed, &env),
        args::Operation::Effects
        | args::Operation::Obligations
        | args::Operation::SearchType
        | args::Operation::Rename => usage_error(
            &env,
            &args::UsageError {
                detail: text::UNKNOWN_OPERATION.replace("{name}", parsed.operation.name()),
                format: parsed.format,
                operation: None,
                bad_format: false,
            },
        ),
    }
}

fn usage_error(env: &CliEnv, error: &args::UsageError) -> u8 {
    match error.format {
        args::Format::Json if !error.bad_format => {
            let kind = error
                .operation
                .map_or(text::USAGE_KIND, args::Operation::format_name);
            report::write_json(
                env,
                &report::usage_report(kind, &error.detail),
                Status::UsageError,
            )
        }
        args::Format::Json | args::Format::Text => crate::cli::usage_error(env, &error.detail),
    }
}

#[cfg(test)]
mod tests;
