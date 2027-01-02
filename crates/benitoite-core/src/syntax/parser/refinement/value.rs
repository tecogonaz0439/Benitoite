//! `const` の型と値を分ける `=` を、型を読む前に探す（設計書 01-02「Refinement types」）。
//!
//! 等しさの比べも `=` なので、篩型の述語の中の `=` は型の終わりではない。括弧・角括弧・文字列の
//! 中と、`end refinement` で閉じた述語・`uses` で終わった述語の中の `=` を飛ばし、その外の最初の
//! `=` を型の終わりとする。述語の中のラムダの見出しの `uses` は、述語を終えない。述語の中の
//! ラムダの結果の型や束縛の型の短い形の述語は、`return`・`<-` で終わる。`end` で閉じる構文
//! （`block`・`lazy`・`handle`・`with`・`match`・`if`・ラムダなど）の中の比べは、その外の `=` と
//! 同じ項にしない。
//!
//! 長い形の述語は `end refinement` まで行をまたいで読む。短い形の述語が行の終わりで閉じないまま
//! 次の行の始めに `end refinement` があれば、構文解析器はそれをこの篩の閉じとして読み、E0264 で
//! 報告する（`short_predicate`）。ここでもその閉じまで読み、その後の `=` を型の終わりとする。
//!
//! 閉じていない短い形の述語の中の `=` は、型の終わりとも述語の比べとも読める。この形は
//! `check_const_value` が E0265 で断るので、ここでは回復の位置だけを選ぶ。述語が閉じるかは行の
//! 終わりまで見ないと分からないので、候補を控えて読み進める。閉じたときは候補を捨てる（閉じた述語の
//! 中の `a < b = c` は、述語を読む側が E0202 で報告する）。閉じないまま行が終わったときは、比べは
//! 連ねられないので、同じ項の中の二つ目の比べの `=` を型の終わりとする。そうした `=` が無ければ、
//! 述語の中の最後の `=` を型の終わりとする（`where true = 5`）。`end` で閉じる構文とラムダの中の
//! `=` は、その構文の一部なので候補にしない（`where true = if 1 = 1 then …`）。

use super::Parser;
use crate::syntax::lexer::keyword_text;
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
        let rest = tokens.get(offset.saturating_add(1)..).unwrap_or_default();
        match scan.step(offset, token, rest) {
            Step::Go => {}
            Step::Value => return Some(p.pos.saturating_add(offset)),
            Step::Stop => return scan.candidate().map(|at| p.pos.saturating_add(at)),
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
    /// 閉じていない述語。`end refinement`・`uses`・その深さの閉じで終わる。
    preds: Vec<Pred>,
    /// 読み飛ばす字句の数。
    skip: usize,
}

/// 閉じていない述語の状態。
struct Pred {
    /// 述語を始めた深さ。
    level: usize,
    /// 今の項に比べが既にあるか。
    compared: bool,
    /// 同じ項の中の二つ目の比べの `=` のうち最初のもの（字句の列の中の位置）。
    chained: Option<usize>,
    /// 最後の `=`。
    last: Option<usize>,
    /// 述語の中のラムダを、`return` か `end lambda` の前まで読んでいるか。その間の `uses` は
    /// 述語を終えない。
    lambda_header: bool,
    /// 長い形（`where` で行を終える形）か。長い形の述語は行の終わりで終わらない。
    long: bool,
    /// 述語の中で開いたまま閉じていない構文（`if`・`match`・`block`・`lazy`・`handle`・`with`・
    /// ラムダ）。`match`・`handle` は、見出しの `with` をまだ読んでいなければ `true` を持つ。
    /// この中の比べは候補にしない。
    open: Vec<(TokenKind, bool)>,
    /// 直前の字句が `else` か（`else if` の `if` は新しい構文を開かない）。
    after_else: bool,
}

enum Step {
    Go,
    Value,
    Stop,
}

impl Scan {
    fn in_pred(&self) -> bool {
        self.preds.last().map(|pred| pred.level) == Some(self.nesting)
    }

    /// 閉じないまま終わった述語の中で、型の終わりとする `=`。外側の述語の候補を先に選ぶ。
    fn candidate(&self) -> Option<usize> {
        self.preds
            .iter()
            .find_map(|pred| pred.chained)
            .or_else(|| self.preds.iter().rev().find_map(|pred| pred.last))
    }

    fn step(&mut self, offset: usize, token: &Token, rest: &[Token]) -> Step {
        let kind = token.kind;
        let next = rest.first();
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
                    self.open_pred(next, rest.get(1));
                }
            }
            return Step::Go;
        }
        if self.nesting > 0 {
            return Step::Go;
        }
        if kind == TokenKind::Newline && self.line_continues(rest) {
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
        self.in_predicate(offset, kind, next)
    }

    // 閉じていない述語の中の字句。
    fn in_predicate(&mut self, offset: usize, kind: TokenKind, next: Option<&Token>) -> Step {
        if kind == TokenKind::KwReturn {
            self.leave_inner();
        } else if kind == TokenKind::LeftArrow {
            self.leave_bound();
        }
        let Some(pred) = self.preds.last_mut() else {
            return Step::Go;
        };
        if kind == TokenKind::KwUses {
            if !pred.lambda_header {
                self.end_pred();
            }
            return Step::Go;
        }
        let after_else = std::mem::replace(&mut pred.after_else, kind == TokenKind::KwElse);
        if kind == TokenKind::KwLambda {
            pred.lambda_header = true;
        } else if kind == TokenKind::KwReturn {
            pred.lambda_header = false;
        } else if kind == TokenKind::KwEnd {
            // `end` の後の語（`end lambda` の `lambda` など）は、新しい構文を始めない。語の無い
            // `end` の後の字句（`end = 5` の `=`）は飛ばさない。
            if let Some(word) = next.filter(|t| keyword_text(t.kind).is_some()) {
                self.skip = 1;
                if word.kind == TokenKind::KwLambda {
                    pred.lambda_header = false;
                }
                pred.close(word.kind);
            }
        }
        if !(kind == TokenKind::KwIf && after_else) {
            pred.open_construct(kind);
        }
        if is_comparison(kind) {
            if !pred.open.is_empty() {
                return Step::Go;
            }
            if kind == TokenKind::Eq {
                if pred.compared && pred.chained.is_none() {
                    pred.chained = Some(offset);
                }
                pred.last = Some(offset);
            }
            pred.compared = true;
        } else if separates_terms(kind) {
            pred.compared = false;
        }
        Step::Go
    }

    /// 改行の後も述語を読み続けるか。長い形の述語の中では、その上に積んだ短い形の述語を終えて
    /// 読み続ける。短い形の述語だけが開いていて、次の行が `end refinement` で始まるときは、
    /// 構文解析器と同じくその閉じまで読む（`end_after_break`）。
    fn line_continues(&mut self, rest: &[Token]) -> bool {
        if let Some(at) = self.preds.iter().rposition(|pred| pred.long) {
            self.preds.truncate(at.saturating_add(1));
            return true;
        }
        let closes = matches!(
            rest,
            [end, word, ..] if end.kind == TokenKind::KwEnd && word.kind == TokenKind::KwRefinement
        );
        if closes && !self.preds.is_empty() {
            self.preds.clear();
            return true;
        }
        false
    }

    // `where`（`word`）から述語を始める。`where` の後が次の行なら長い形である。
    fn open_pred(&mut self, word: Option<&Token>, after: Option<&Token>) {
        let long = after.is_none_or(|t| {
            t.kind == TokenKind::Newline || word.is_some_and(|w| t.start_line > w.end_line)
        });
        self.preds.push(Pred {
            level: self.nesting,
            compared: false,
            chained: None,
            last: None,
            lambda_header: false,
            long,
            open: Vec::new(),
            after_else: false,
        });
        self.skip = 1;
    }

    fn end_pred(&mut self) {
        self.preds.pop();
    }

    /// 外側の述語の中のラムダの結果の型や、その本体の束縛の型の短い形の述語を、`return`・`<-` で
    /// 終える。内側の述語の中に読みかけのラムダがあるときは、その `return`・`<-` は内側のものである。
    fn leave_inner(&mut self) {
        let [.., outer, inner] = self.preds.as_slice() else {
            return;
        };
        if outer.lambda_header && !inner.lambda_header && outer.level == inner.level {
            self.end_pred();
        }
    }

    /// 外側の述語の中の束縛（`block` の中の `bind` など）の型の短い形の述語を、`<-` で終える。
    /// 束縛の値を始める `<-` は、内側の述語の式に続かない（`lambda_bounds` の先読みと同じ）。
    fn leave_bound(&mut self) {
        let [.., outer, inner] = self.preds.as_slice() else {
            return;
        };
        if !inner.long && !inner.lambda_header && outer.level == inner.level {
            self.end_pred();
        }
    }

    fn close_deeper(&mut self) {
        while self
            .preds
            .last()
            .is_some_and(|pred| pred.level > self.nesting)
        {
            self.end_pred();
        }
        while self.heads.last().is_some_and(|level| *level > self.nesting) {
            self.heads.pop();
        }
    }
}

impl Pred {
    // `end` で閉じる構文を開く字句なら積む。`match`・`handle` の見出しの `with` は新しい構文を
    // 開かない。
    fn open_construct(&mut self, kind: TokenKind) {
        if kind == TokenKind::KwWith {
            if let Some(top) = self.open.last_mut().filter(|top| top.1) {
                top.1 = false;
            } else {
                self.open.push((kind, false));
            }
        } else if matches!(kind, TokenKind::KwMatch | TokenKind::KwHandle) {
            self.open.push((kind, true));
        } else if matches!(
            kind,
            TokenKind::KwIf | TokenKind::KwBlock | TokenKind::KwLazy | TokenKind::KwLambda
        ) {
            self.open.push((kind, false));
        }
    }

    // `end` と語（`word`）で、その語の構文を閉じる。間の短いラムダも閉じる。
    fn close(&mut self, word: TokenKind) {
        if let Some(at) = self.open.iter().rposition(|(kind, _)| *kind == word) {
            self.open.truncate(at);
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
            | TokenKind::KwDo
            | TokenKind::KwCase
            | TokenKind::KwLambda
            | TokenKind::KwReturn
            | TokenKind::KwEnd
            | TokenKind::KwBlock
            | TokenKind::KwLazy
            | TokenKind::KwHandle
            | TokenKind::Arrow
            | TokenKind::Comma
    )
}
