//! `benitoite ide`: エージェント向けのコードの探索と操作の CLI の口。
//!
//! 引数の解釈、ワークスペースのファイルの集め方、テキストと JSON の描画を受け持つ。
//! 問い合わせの本体は `benitoite_core::ide` にあり、ここはその結果を描くアダプタである。
//! `ide` は利用者のコードを実行せず、VM を起動しない。

use std::ffi::OsString;

use benitoite_core::ide::Status;

use crate::cli::CliEnv;

pub mod args;
pub mod diagnostics;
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
    /// 仮の入口だけから出た重複の `implement`（E0702）に添える注記。入口のファイルのどれもが
    /// 二つの実装を同時に読まないので、`run` と `check` では出ない誤りである
    pub const WORKSPACE_ENTRY_ONLY: &str =
        "reported only when `ide` read every module of the workspace";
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
    /// `diagnostics` のテキストの形式の、最後の段まで検査しなかったプログラムがあるときの行
    pub const DIAGNOSTICS_INCOMPLETE: &str = "note: {count} of {programs} programs stopped before the last stage (earliest: `{stage}`), so diagnostics of later stages are missing\n";
    /// `diagnostics` のテキストの形式の、最後の件数の行
    pub const DIAGNOSTICS_SUMMARY: &str = "diagnostics: {errors}, {warnings}\n";
    pub const ERRORS_ONE: &str = "{count} error";
    pub const ERRORS_MANY: &str = "{count} errors";
    pub const WARNINGS_ONE: &str = "{count} warning";
    pub const WARNINGS_MANY: &str = "{count} warnings";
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
        args::Operation::Outline
        | args::Operation::Definition
        | args::Operation::References
        | args::Operation::Hover
        | args::Operation::Doc
        | args::Operation::Effects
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
