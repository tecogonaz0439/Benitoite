//! 元指定に対する W0405 の組み立て（設計書 02-10「Handling warnings」）。

use crate::base::Span;
use crate::diag::{DiagBuilder, DiagCode, Diagnostic};

/// 元指定の位置に置く W0405 を組み立てる。自動修正は付けない。IPv4 の形へ書き換えると
/// 許す宛先が変わり、書き手の意図を推測することになるためである（02-10「Suggestions」）。
pub(crate) fn mapped_host_warning(span: Span) -> DiagBuilder {
    DiagBuilder::new(DiagCode::W0405)
        .primary(span)
        .note("rejected")
        .help("ipv4")
}

/// 同じ元指定の W0405 を一度だけ加える。型の展開や群の展開で同じ要素を何度訪ねても、
/// 元指定の位置で一件にする（02-10「Handling warnings」）。
pub(crate) fn push_mapped_host_warning(diagnostics: &mut Vec<Diagnostic>, diagnostic: Diagnostic) {
    let span = diagnostic.primary.as_ref().map(|label| label.span);
    let reported = diagnostics.iter().any(|existing| {
        existing.code == Some(DiagCode::W0405)
            && existing.primary.as_ref().map(|label| label.span) == span
    });
    if !reported {
        diagnostics.push(diagnostic);
    }
}
