//! ラムダの見出しの篩型 `refinement(x: T) where p` を読み飛ばす（設計書 02-03「Lambda boundary scan」、
//! 01-02「Lambdas」「Refinement types」）。短い形の述語は `uses`・`return`・行の終わり・同じ行の
//! `end refinement` で切る。長い形（`where` で行を終える形）は `end refinement` まで読む。
//!
//! 一番外の短い形の述語は、値と演算子が交互に並ぶ式の形も追う。値の後に演算子でない字句が同じ行に
//! 続けば、述語はその前で終わり、その字句から短い本体が始まる（`where 0 < r x`、`where true ()`）。
//! 終わりの位置は `Cursor::cut` に記し、構文解析器も同じ位置で述語を切る（`parser::refinement`）。
//! 呼び出しの `(` は値に空白を置かずに続くものだけとする。ただし、同じ行の後ろに `uses`・`return`・
//! `end refinement` があれば、述語はそこで終わるので、式の形では切らない（空白を置いた呼び出し
//! `f (r)` も述語の一部として読む）。式の形を追えない字句（`lambda` など）に出会えば、行の終わり
//! まで述語として読む。

use super::Cursor;
use crate::syntax::token::{Token, TokenKind as K, TokenValue, is_where};

/// 一番外の短い形の述語の式の形。
#[derive(Clone, Copy, PartialEq)]
enum Shape {
    /// 値を待つ（述語の始まりと演算子の後）
    Operand,
    /// 演算子か、値に続く呼び出し・`.` を待つ
    Operator,
    /// 形を追えない
    Lost,
}

impl Cursor<'_> {
    /// 篩型を一つ読み飛ばす。形を成さなければ `false` を返し、見出しを短い形と分類しない。
    pub(super) fn refinement_type(&mut self) -> bool {
        // 述語の中の篩型も同じ読み方で飛ばす。入れ子はループの積みで数え、Rust のスタックを増やさない。
        let mut open: Vec<(u32, bool)> = Vec::new();
        let mut shape = Shape::Operand;
        let mut word = None;
        loop {
            if !self.refinement_head() {
                return false;
            }
            let Some(token) = self.ts.get(self.pos) else {
                return false;
            };
            let line = token.end_line;
            word = word.or(Some(token.span.start));
            self.pos = self.pos.saturating_add(1);
            let long = self.ts.get(self.pos).is_some_and(|t| t.start_line > line);
            if !open.is_empty() || long {
                shape = Shape::Lost;
            }
            open.push((line, long));
            if open.len() > usize::try_from(super::super::parser::MAX_DEPTH).unwrap_or(usize::MAX) {
                return false;
            }
            // 最も内側の述語の終わりまで進める。内側の篩型に出会えば、積んで読み直す。
            loop {
                let Some(&(line, long)) = open.last() else {
                    return true;
                };
                let Some(t) = self.ts.get(self.pos) else {
                    return !long && open.len() == 1;
                };
                if t.kind == K::KwEnd
                    && self.ts.get(self.pos.saturating_add(1)).is_some_and(|next| {
                        next.kind == K::KwRefinement && (long || next.end_line == line)
                    })
                {
                    self.pos = self.pos.saturating_add(2);
                    open.pop();
                    continue;
                }
                if long {
                    if matches!(t.kind, K::Eof | K::StrMid | K::StrEnd) {
                        return false;
                    }
                } else if t.start_line > line
                    || matches!(
                        t.kind,
                        K::KwUses
                            | K::KwReturn
                            | K::KwEnd
                            | K::RParen
                            | K::RBracket
                            | K::Comma
                            | K::Eof
                            | K::StrMid
                            | K::StrEnd
                    )
                {
                    open.pop();
                    continue;
                }
                if t.kind == K::KwRefinement {
                    shape = Shape::Lost;
                    break;
                }
                if open.len() == 1 && shape != Shape::Lost {
                    let previous = self.pos.checked_sub(1).and_then(|i| self.ts.get(i));
                    match step(shape, previous, t) {
                        Some(next) => shape = next,
                        None if self.ends_later(line) => shape = Shape::Lost,
                        None => {
                            self.cut = word.map(|word| (word, t.span.start));
                            open.pop();
                            continue;
                        }
                    }
                }
                self.pos = self
                    .pairs
                    .get(&self.pos)
                    .copied()
                    .unwrap_or(self.pos.saturating_add(1));
            }
        }
    }

    // 今の字句から同じ行の後ろ（括弧の外）に、短い形の述語を終える `uses`・`return`・
    // `end refinement` があるか。
    fn ends_later(&self, line: u32) -> bool {
        let mut at = self.pos;
        while let Some(t) = self.ts.get(at) {
            if t.start_line > line
                || matches!(
                    t.kind,
                    K::RParen | K::RBracket | K::Comma | K::Eof | K::StrMid | K::StrEnd
                )
            {
                return false;
            }
            if matches!(t.kind, K::KwUses | K::KwReturn) {
                return true;
            }
            if t.kind == K::KwEnd {
                return self
                    .ts
                    .get(at.saturating_add(1))
                    .is_some_and(|next| next.kind == K::KwRefinement && next.start_line == line);
            }
            at = self.pairs.get(&at).copied().unwrap_or(at.saturating_add(1));
        }
        false
    }

    /// `refinement` を書かずに型の後に続けた `where` の条件（`Integer where 0 < x`）を読み飛ばす。
    /// 構文解析器は E0266 で報告し、同じ範囲を読み飛ばす（`parser::refinement::where_without_keyword`）。
    /// `where` の後が値の始まりでなければ、`where` は短い本体の式の始まりであり、読まない。
    pub(super) fn where_condition(&mut self) {
        let Some(word) = self.ts.get(self.pos).filter(|t| is_where(t)) else {
            return;
        };
        let line = word.end_line;
        let same_line = self
            .pos
            .checked_sub(1)
            .and_then(|i| self.ts.get(i))
            .is_some_and(|previous| previous.end_line == word.start_line);
        let operand = self
            .ts
            .get(self.pos.saturating_add(1))
            .is_some_and(|t| t.start_line == line && starts_operand(t.kind));
        if !same_line || !operand {
            return;
        }
        self.pos = self.pos.saturating_add(1);
        while let Some(t) = self.ts.get(self.pos) {
            if t.start_line > line
                || matches!(
                    t.kind,
                    K::RParen
                        | K::RBracket
                        | K::Comma
                        | K::LeftArrow
                        | K::KwUses
                        | K::KwReturn
                        | K::KwEnd
                        | K::Eof
                        | K::StrMid
                        | K::StrEnd
                )
            {
                return;
            }
            self.pos = self
                .pairs
                .get(&self.pos)
                .copied()
                .unwrap_or(self.pos.saturating_add(1));
        }
    }

    // `refinement(…)` と、その後の `where` の手前まで。
    fn refinement_head(&mut self) -> bool {
        self.eat(K::KwRefinement)
            && self.group(K::LParen)
            && self.ts.get(self.pos).is_some_and(|t| is_where(t))
    }
}

/// 字句 `t` を読んだ後の式の形。述語が `t` の前で終わるなら `None`。括弧・角括弧・文字列・
/// `if`・`match` は対応する閉じまでを一つの値として飛ぶ（呼び出し側が `pairs` で進める）。
fn step(shape: Shape, previous: Option<&&Token>, t: &Token) -> Option<Shape> {
    match shape {
        Shape::Operand => Some(if matches!(t.kind, K::KwNot | K::Minus) {
            Shape::Operand
        } else if matches!(
            t.kind,
            K::LowerIdent
                | K::KwRecord
                | K::UpperIdent
                | K::IntLit
                | K::FloatLit
                | K::DecimalLit
                | K::StringLit
                | K::StrStart
                | K::CharLit
                | K::KwTrue
                | K::KwFalse
                | K::LParen
                | K::LBracket
                | K::KwIf
                | K::KwMatch
        ) {
            Shape::Operator
        } else {
            Shape::Lost
        }),
        Shape::Operator => {
            if matches!(
                t.kind,
                K::Plus
                    | K::Minus
                    | K::Star
                    | K::Slash
                    | K::KwDiv
                    | K::KwMod
                    | K::Eq
                    | K::NotEq
                    | K::Lt
                    | K::Le
                    | K::Gt
                    | K::Ge
                    | K::KwAnd
                    | K::KwOr
                    | K::PipeGt
                    | K::Dot
            ) {
                Some(Shape::Operand)
            } else if t.kind == K::LParen
                && previous.is_some_and(|previous| previous.span.end == t.span.start)
            {
                Some(Shape::Operator)
            } else if t.kind == K::BadSymbol && !is_open_brace(t) {
                Some(Shape::Lost)
            } else {
                None
            }
        }
        Shape::Lost => Some(Shape::Lost),
    }
}

// 波括弧の開き `{` か。値の後の `{` は式を続けないので、述語はその前で終わる（他の言語の波括弧の
// ブロック `where true { () }`）。ほかの受け付けない記号（`&&` など）は式の形を追えなくする。
fn is_open_brace(t: &Token) -> bool {
    matches!(&t.value, TokenValue::Symbol(symbol) if symbol == "{")
}

// 式の値を始める字句か（`parser::refinement::starts_operand` と同じ）。
fn starts_operand(kind: K) -> bool {
    matches!(
        kind,
        K::LowerIdent
            | K::UpperIdent
            | K::IntLit
            | K::FloatLit
            | K::DecimalLit
            | K::StringLit
            | K::StrStart
            | K::CharLit
            | K::KwTrue
            | K::KwFalse
            | K::KwNot
            | K::KwIf
            | K::KwMatch
            | K::KwReturn
            | K::KwRecord
            | K::LBracket
            | K::Underscore
    )
}
