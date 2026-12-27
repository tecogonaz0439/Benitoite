//! 全てのモジュールのファイルを読む仮の入口のプログラムで、仮の入口を指す診断の扱い。
//!
//! 仮の入口は `ide` が作る文（`import <モジュール> as M<n>` を 1 行に一つ）なので、その位置を主の位置にする
//! 診断を次の三つに分ける。
//!
//! - `ide` が作った文の誤り（仮の入口の構文の誤りと、別名の位置の E0323・E0325・E0339）は `ide` の不具合
//! - 仮の入口を指す警告（使わない `import` など）は捨てる
//! - それ以外の誤りは、その行の `import` が読もうとしたモジュールのファイルの先頭に移す（符号と文言は
//!   変えない）
//!
//! 仮の入口の位置を指さない診断は、そのまま示す。

use crate::diag::{DiagCode, Diagnostic, ReportKind, Severity};

use super::snapshot::Snapshot;

/// 仮の入口の `import` の行の、別名の前に置く字面。
const ALIAS_SEPARATOR: &str = " as ";

/// 仮の入口のプログラムの診断一つの扱い。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorkspaceDiagnostic {
    /// 仮の入口を指さないので、そのまま示す
    Kept,
    /// `ide` が作った文の誤り（`internalError`）
    Internal,
    /// 仮の入口を指す警告なので捨てる
    Dropped,
    /// 仮の入口の `import` の行（0 から数える）の誤り。その `import` が読もうとしたモジュールの
    /// ファイルの先頭に移す
    Relocated { import: usize },
}

/// 仮の入口のプログラム `snapshot` の診断 `diagnostic` を分ける。仮の入口の本文の行は、仮の入口を
/// 作ったときの `import` の順に並ぶ。
/// 入口のファイルのプログラムの診断は、全て `Kept` とする。
pub fn classify(snapshot: &Snapshot, diagnostic: &Diagnostic) -> WorkspaceDiagnostic {
    // 入口のファイルのプログラムの入口は利用者のファイルなので、そのまま示す
    if snapshot.entry.is_some() {
        return WorkspaceDiagnostic::Kept;
    }
    let (Some(entry), Some(primary)) = (snapshot.entry_file(), diagnostic.primary.as_ref()) else {
        return WorkspaceDiagnostic::Kept;
    };
    if primary.span.file != entry {
        return WorkspaceDiagnostic::Kept;
    }
    // 処理系の不具合は、符号によらず `ide` の不具合として示す
    if diagnostic.kind == ReportKind::Internal {
        return WorkspaceDiagnostic::Internal;
    }
    if diagnostic.severity != Severity::Error {
        return WorkspaceDiagnostic::Dropped;
    }
    if diagnostic.code.is_some_and(is_syntax) {
        return WorkspaceDiagnostic::Internal;
    }
    let Some(source) = snapshot.result.sources.get(entry) else {
        return WorkspaceDiagnostic::Internal;
    };
    let place = source.line_col(primary.span.start);
    let Some(line) = source.line_text(place.line) else {
        return WorkspaceDiagnostic::Internal;
    };
    let line = String::from_utf8_lossy(line);
    // 別名の位置か（列は 1 から数え、仮の入口は ASCII だけなので字数とバイト数が同じ）
    let on_alias = line.rfind(ALIAS_SEPARATOR).is_some_and(|at| {
        let alias_column = at.saturating_add(ALIAS_SEPARATOR.len()).saturating_add(1);
        usize::try_from(place.column).is_ok_and(|column| column >= alias_column)
    });
    if on_alias && diagnostic.code.is_some_and(is_alias_error) {
        return WorkspaceDiagnostic::Internal;
    }
    match usize::try_from(place.line)
        .ok()
        .and_then(|line| line.checked_sub(1))
    {
        Some(import) => WorkspaceDiagnostic::Relocated { import },
        None => WorkspaceDiagnostic::Internal,
    }
}

// 字句と構文の誤り（E0102〜E0299。E0101 はファイルを読めない誤りで、`import` の先のファイルが原因）。
fn is_syntax(code: DiagCode) -> bool {
    let id = code.info().id;
    id.strip_prefix('E')
        .and_then(|number| number.parse::<u32>().ok())
        .is_some_and(|number| (102..300).contains(&number))
}

// 別名の位置に付く名前解決の誤り。`ide` が選んだ別名の誤りなので `ide` の不具合である。
fn is_alias_error(code: DiagCode) -> bool {
    matches!(code, DiagCode::E0323 | DiagCode::E0325 | DiagCode::E0339)
}
