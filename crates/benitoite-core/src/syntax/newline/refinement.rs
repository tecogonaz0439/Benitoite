//! 篩型の長い形の区切りの判定（設計書 01-01「Line breaks as separators」、02-03「Processing flow」の工程 2）。
//! `refinement(x: T) where` で行を終えた長い形は、述語を `end refinement` まで括弧の中と同じく読み、
//! 述語の中の改行を文の区切りにしない。短い形は区切りを変えない（その物理行の終わりで閉じる）。

use super::super::token::{Token, TokenKind, is_where};

/// `refinement` の直後の `(`（篩の束縛名と基の型を囲む括弧）か。
pub(super) fn opens_head(kind: TokenKind, previous: Option<TokenKind>) -> bool {
    kind == TokenKind::LParen && previous == Some(TokenKind::KwRefinement)
}

/// 篩の頭の `)` の直後の `where` が、行の終わりで長い形の述語を始めるか。`where` は `)` と同じ
/// 物理行に置く（`previous` は出力の最後の字句）。呼び出し側が、その `)` が篩の頭を閉じたことを確かめる。
pub(super) fn long_form_where(
    previous: Option<&Token>,
    token: &Token,
    next: Option<&Token>,
) -> bool {
    is_where(token)
        && previous.is_some_and(|t| t.kind == TokenKind::RParen && t.end_line == token.start_line)
        && next.is_some_and(|t| t.kind == TokenKind::LineBreak)
}

/// `end` の後の語 `kind` が、最も内側の開き（その種類が `innermost`）を閉じるか。長い形の開きの
/// 種類は `refinement` である。短い形の同じ行の `end refinement` は開きを積まないので、最も内側が
/// 長い形でなければ何も閉じない（外側の長い形や括弧を降ろさない）。ほかの語は種類で閉じる。
pub(super) fn closes(kind: TokenKind, innermost: Option<TokenKind>) -> bool {
    kind != TokenKind::KwRefinement || innermost == Some(TokenKind::KwRefinement)
}

/// `}` が閉じうる篩の開きのうち、開きの積み（種類と篩の開きの印の組）の一番内側の位置。閉じうるのは
/// 古い形の `{` の開きだけであり、長い形の開き（種類が `refinement`）は `end refinement` でだけ閉じる。
pub(super) fn brace(
    mut openings: impl ExactSizeIterator<Item = (TokenKind, bool)> + DoubleEndedIterator,
) -> Option<usize> {
    openings
        .rposition(|(kind, refinement_brace)| refinement_brace && kind != TokenKind::KwRefinement)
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
