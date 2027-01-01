//! 篩型の長い形の区切りの判定（設計書 01-01「Line breaks as separators」、02-03「Processing flow」の工程 2）。
//! `refinement(x: T) where` で行を終えた長い形は、述語を `end refinement` まで括弧の中と同じく読み、
//! 述語の中の改行を文の区切りにしない。短い形は区切りを変えない（その物理行の終わりで閉じる）。

use super::super::token::{Token, TokenKind, is_where};

/// `refinement` の直後の `(`（篩の束縛名と基の型を囲む括弧）か。
pub(super) fn opens_head(kind: TokenKind, previous: Option<TokenKind>) -> bool {
    kind == TokenKind::LParen && previous == Some(TokenKind::KwRefinement)
}

/// 篩の頭の `)` の直後の `where` が、行の終わりで長い形の述語を始めるか。
/// 呼び出し側が、直前の字句が篩の頭を閉じた `)` であることを確かめる。
pub(super) fn long_form_where(token: &Token, next: Option<&Token>) -> bool {
    is_where(token) && next.is_some_and(|t| t.kind == TokenKind::LineBreak)
}

/// 篩型の長い形の開き（`kind` が `refinement`）を、次の行の `end refinement` が閉じるか。
/// 閉じの無い篩の開きを文を始める語の前で降ろす回復を、この `end` では行わない。
pub(super) fn closes_long_form(
    kind: TokenKind,
    next: Option<&Token>,
    after: Option<&Token>,
) -> bool {
    kind == TokenKind::KwRefinement
        && next.is_some_and(|t| t.kind == TokenKind::KwEnd)
        && after.is_some_and(|t| t.kind == TokenKind::KwRefinement)
}
