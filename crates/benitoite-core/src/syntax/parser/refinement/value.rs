//! `const` の型と値を分ける `=` を、型を読む前に探す（設計書 01-02「Refinement types」）。
//!
//! 等しさの比べも `=` なので、篩型の述語の中の `=` は型の終わりではない。括弧・角括弧・文字列の
//! 中と、`end refinement` で閉じた述語・`uses` で終わった述語の中の `=` を飛ばし、その外の最初の
//! `=` を型の終わりとする。
//!
//! 閉じていない短い形の述語の中の `=` は、型の終わりとも述語の比べとも読める。この形は
//! `check_const_value` が E0265 で断るので、ここでは回復の位置だけを選ぶ。比べは連ねられない
//! （`a < b = c` は E0202）ので、同じ項の中の二つ目の比べの `=` を型の終わりとする。そうした `=` が
//! 無ければ、述語の中の最後の `=` を型の終わりとする（`where true = 5`）。

use super::Parser;
use crate::syntax::token::{Token, TokenKind, is_where};

/// `const` の型の始まり（今の字句）から、型と値を分ける `=` の位置を探す。行をまたぐ長い形の中は
/// 改行の判定が行の終わりを消しているので、同じ字句の列として数える。
pub(in crate::syntax::parser) fn const_value_at(p: &Parser) -> Option<usize> {
    let tokens = p.tokens.get(p.pos..)?;
    let mut scan = Scan::default();
    for (offset, token) in tokens.iter().enumerate() {
        if scan.skip > 0 {
            scan.skip = scan.skip.saturating_sub(1);
            continue;
        }
        let next = tokens.get(offset.saturating_add(1));
        match scan.step(offset, token, next) {
            Step::Go => {}
            Step::Value => return Some(p.pos.saturating_add(offset)),
            Step::Stop => return scan.last.map(|at| p.pos.saturating_add(at)),
        }
    }
    None
}

#[derive(Default)]
struct Scan {
    /// 開いた括弧・角括弧・文字列の深さ。
    nesting: usize,
    /// `refinement(` を開いた深さ。閉じの `)` の後の `where` が述語を始める。
    heads: Vec<usize>,
    /// 述語を始めた深さ。`end refinement`・`uses`・その深さの閉じで終わる。
    preds: Vec<usize>,
    /// 今の述語の項に比べが既にあるか。
    compared: bool,
    /// 閉じていない述語の中の最後の `=`（字句の列の中の位置）。
    last: Option<usize>,
    /// 読み飛ばす字句の数。
    skip: usize,
}

enum Step {
    Go,
    Value,
    Stop,
}

impl Scan {
    fn in_pred(&self) -> bool {
        self.preds.last() == Some(&self.nesting)
    }

    fn step(&mut self, offset: usize, token: &Token, next: Option<&Token>) -> Step {
        let kind = token.kind;
        if kind == TokenKind::KwRefinement && next.is_some_and(|t| t.kind == TokenKind::LParen) {
            self.heads.push(self.nesting);
            return Step::Go;
        }
        if matches!(
            kind,
            TokenKind::LParen | TokenKind::LBracket | TokenKind::StrStart
        ) {
            self.nesting = self.nesting.saturating_add(1);
            return Step::Go;
        }
        if matches!(
            kind,
            TokenKind::RParen | TokenKind::RBracket | TokenKind::StrEnd
        ) {
            if self.nesting == 0 {
                return Step::Stop;
            }
            self.nesting = self.nesting.saturating_sub(1);
            self.close_deeper();
            if self.heads.last() == Some(&self.nesting) {
                self.heads.pop();
                if next.is_some_and(is_where) {
                    self.open_pred();
                }
            }
            return Step::Go;
        }
        if self.nesting > 0 {
            return Step::Go;
        }
        if matches!(kind, TokenKind::Newline | TokenKind::Eof) {
            return Step::Stop;
        }
        if kind == TokenKind::KwEnd && next.is_some_and(|t| t.kind == TokenKind::KwRefinement) {
            self.skip = 1;
            if self.in_pred() {
                self.end_pred();
            }
            return Step::Go;
        }
        if !self.in_pred() {
            return if kind == TokenKind::Eq {
                Step::Value
            } else {
                Step::Go
            };
        }
        self.in_predicate(offset, kind)
    }

    // 閉じていない述語の中の字句。
    fn in_predicate(&mut self, offset: usize, kind: TokenKind) -> Step {
        if kind == TokenKind::KwUses {
            self.end_pred();
            return Step::Go;
        }
        if is_comparison(kind) {
            if kind == TokenKind::Eq {
                if self.compared {
                    return Step::Value;
                }
                self.last = Some(offset);
            }
            self.compared = true;
        } else if separates_terms(kind) {
            self.compared = false;
        }
        Step::Go
    }

    fn open_pred(&mut self) {
        self.preds.push(self.nesting);
        self.skip = 1;
        self.compared = false;
        self.last = None;
    }

    fn end_pred(&mut self) {
        self.preds.pop();
        self.compared = false;
        self.last = None;
    }

    fn close_deeper(&mut self) {
        while self.preds.last().is_some_and(|level| *level > self.nesting) {
            self.end_pred();
        }
        while self.heads.last().is_some_and(|level| *level > self.nesting) {
            self.heads.pop();
        }
    }
}

fn is_comparison(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Eq
            | TokenKind::NotEq
            | TokenKind::Lt
            | TokenKind::Le
            | TokenKind::Gt
            | TokenKind::Ge
    )
}

// 比べより弱く結ぶ字句。この後は新しい項である。
fn separates_terms(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::KwAnd
            | TokenKind::KwOr
            | TokenKind::KwNot
            | TokenKind::KwIf
            | TokenKind::KwThen
            | TokenKind::KwElse
            | TokenKind::KwMatch
            | TokenKind::KwWith
            | TokenKind::KwCase
            | TokenKind::KwLambda
            | TokenKind::KwReturn
            | TokenKind::Arrow
            | TokenKind::Comma
    )
}
