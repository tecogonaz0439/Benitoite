//! AST を作らずラムダの見出しと終端候補を調べる（設計書 02-03「Lambda boundary scan」）。
//! 生の改行と NEWLINE を同じように除いて読み、キーには開始位置を使う。

use super::token::{Token, TokenKind as K, TokenValue, brace_after_result, brace_refinement_ahead};
use crate::base::BytePos;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
pub(super) struct Bound {
    pub(super) explicit: bool,
    pub(super) line: u32,
    end: usize,
    pub(super) boundary: BytePos,
}

mod refinement;
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct Bounds {
    by_start: BTreeMap<BytePos, Bound>,
    short_boundaries: BTreeSet<BytePos>,
    /// 結果型の短い形の篩の `where` の位置と、その述語の後に続く字句の位置（`refinement`）。
    cuts: BTreeMap<BytePos, BytePos>,
}
impl Bounds {
    pub(super) fn get(&self, token: &Token) -> Option<Bound> {
        self.by_start.get(&token.span.start).copied()
    }
    pub(super) fn short_body_ends_at(&self, boundary: BytePos) -> bool {
        self.short_boundaries.contains(&boundary)
    }
    pub(super) fn refinement_cut(&self, where_start: BytePos) -> Option<BytePos> {
        self.cuts.get(&where_start).copied()
    }
    pub(super) fn new(tokens: &[Token]) -> Self {
        // どちらの表にもラムダの見出しからしか書き込まない。
        if !tokens.iter().any(|token| token.kind == K::KwLambda) {
            return Self::default();
        }
        let ts: Vec<_> = tokens
            .iter()
            .filter(|t| !matches!(t.kind, K::LineBreak | K::Newline))
            .collect();
        let pairs = delimiter_pairs(&ts);
        let mut bounds = BTreeMap::new();
        let mut short_boundaries = BTreeSet::new();
        let mut cuts = BTreeMap::new();
        // 内側の分類を再利用し、不正入力の探索量も入力長に比例させる。
        let mut budget = ts.len().saturating_mul(8);
        for (i, token) in ts.iter().enumerate().rev() {
            if token.kind != K::KwLambda
                || i.checked_sub(1)
                    .and_then(|j| ts.get(j))
                    .is_some_and(|t| t.kind == K::KwEnd)
            {
                continue;
            }
            let mut cursor = Cursor {
                ts: &ts,
                pairs: &pairs,
                pos: i.saturating_add(1),
                cut: None,
            };
            if !cursor.group(K::LParen) {
                continue;
            }
            if cursor.eat(K::Arrow) && !cursor.ty() {
                continue;
            }
            if !cursor.uses() {
                continue;
            }
            // 見出しの行の終わりの `{` は、他の言語のブロックの開きである。見出しの一部として
            // 読み、次の行から始まる本体を `end lambda` で閉じる明示の形に分ける（設計書 02-03
            // 「Lambda boundary scan」「Error recovery」）。
            if cursor.brace_ends_line() {
                cursor.pos = cursor.pos.saturating_add(1);
            }
            let Some(header) = cursor.pos.checked_sub(1).and_then(|j| ts.get(j)) else {
                continue;
            };
            let Some(body) = ts.get(cursor.pos) else {
                continue;
            };
            let multiline = body.start_line > header.end_line;
            let line = body.start_line;
            let mut j = cursor.pos;
            let mut explicit = multiline;
            // 本体の中で開いた篩型の数。`end refinement` はその閉じであり、ラムダを閉じない。開いて
            // いない `end refinement` は、このラムダを述語に含む外側の篩の閉じである。
            let mut opened = 0_usize;
            while let Some(t) = ts.get(j) {
                if budget == 0 {
                    break;
                }
                budget = budget.saturating_sub(1);
                if t.kind == K::KwEnd
                    && ts
                        .get(j.saturating_add(1))
                        .is_some_and(|next| next.kind == K::KwRefinement)
                {
                    if opened == 0 {
                        break;
                    }
                    opened = opened.saturating_sub(1);
                    j = j.saturating_add(2);
                    continue;
                }
                if t.kind == K::KwRefinement {
                    opened = opened.saturating_add(1);
                } else if matches!(t.kind, K::LeftArrow | K::KwUses | K::KwReturn) {
                    // 短い形の述語はここで終わる。
                    opened = 0;
                }
                if t.kind == K::KwEnd {
                    if ts
                        .get(j.saturating_add(1))
                        .is_some_and(|t| t.kind == K::KwLambda && (multiline || t.end_line == line))
                        && (multiline || t.start_line == line)
                    {
                        explicit = true;
                        j = j.saturating_add(2);
                    }
                    break;
                }
                if matches!(
                    t.kind,
                    K::Eof
                        | K::RParen
                        | K::RBracket
                        | K::Comma
                        | K::KwCase
                        | K::KwElse
                        | K::KwDo
                        | K::KwThen
                        | K::StrMid
                        | K::StrEnd
                ) {
                    break;
                }
                if !multiline && t.end_line > line {
                    break;
                }
                let jump = if t.kind == K::KwLambda {
                    bounds.get(&t.span.start).map(|b: &Bound| b.end)
                } else {
                    pairs.get(&j).copied()
                };
                if let Some(end) = jump {
                    if !multiline
                        && ts
                            .get(end.saturating_sub(1))
                            .is_some_and(|t| t.end_line > line)
                    {
                        break;
                    }
                    j = end;
                } else {
                    j = j.saturating_add(1);
                }
            }
            let boundary = ts.get(j).map_or(token.span.end, |t| t.span.start);
            if !explicit {
                short_boundaries.insert(boundary);
            }
            cuts.extend(cursor.cut);
            bounds.insert(
                token.span.start,
                Bound {
                    explicit,
                    line,
                    end: j,
                    boundary,
                },
            );
        }
        Self {
            by_start: bounds,
            short_boundaries,
            cuts,
        }
    }
}

// 括弧・補間と通常のブロックの対応は一度作る。ラムダは後ろから独立に分類する。
fn delimiter_pairs(ts: &[&Token]) -> BTreeMap<usize, usize> {
    let mut pairs = BTreeMap::new();
    let mut stack: Vec<(K, usize, Option<usize>)> = Vec::new();
    let mut strings = Vec::new();
    for (i, t) in ts.iter().enumerate() {
        // 各文字列の対応だけを外側へ渡す。補間の未対応の括弧や end が
        // 外側のラムダの対応を変えないようにする（02-03「Nested interpolation」）。
        if t.kind == K::StrStart {
            strings.push(std::mem::take(&mut stack));
            stack.push((K::StrStart, i, None));
            continue;
        }
        if t.kind == K::StrMid {
            if let Some(open) = stack.first().copied().filter(|o| o.0 == K::StrStart) {
                stack.clear();
                stack.push(open);
            }
            continue;
        }
        if t.kind == K::StrEnd {
            if let Some(open) = stack.first().filter(|o| o.0 == K::StrStart) {
                pairs.insert(open.1, i.saturating_add(1));
            }
            if let Some(saved) = strings.pop() {
                stack = saved;
            }
            continue;
        }
        let previous = i.checked_sub(1).and_then(|j| ts.get(j)).map(|t| t.kind);
        if previous == Some(K::KwEnd) {
            close(&mut stack, &mut pairs, t.kind, i.saturating_add(1));
            continue;
        }
        match t.kind {
            K::RParen => close(&mut stack, &mut pairs, K::LParen, i.saturating_add(1)),
            K::RBracket => close(&mut stack, &mut pairs, K::LBracket, i.saturating_add(1)),
            K::StrEnd => close(&mut stack, &mut pairs, K::StrStart, i.saturating_add(1)),
            K::KwCase => {
                // 分類前のラムダ候補には短い形もある。分岐境界で降ろし、次のガードの
                // if を通常のブロックと誤認しない（設計書 02-03「Lambda boundary scan」）。
                while stack.last().is_some_and(|o| o.0 == K::KwLambda) {
                    stack.pop();
                }
                let depth = stack.len();
                if let Some(top) = stack
                    .last_mut()
                    .filter(|o| matches!(o.0, K::KwMatch | K::KwHandle))
                {
                    top.2 = Some(depth);
                }
            }
            K::Arrow => {
                let depth = stack.len();
                if let Some(top) = stack.last_mut().filter(|o| o.2 == Some(depth)) {
                    top.2 = None;
                }
            }
            K::KwIf
                if previous == Some(K::KwElse)
                    || stack.last().is_some_and(|o| o.2 == Some(stack.len())) => {}
            K::KwWith
                if ts
                    .get(i.saturating_add(1))
                    .is_some_and(|t| t.kind == K::KwCase) => {}
            K::LParen
            | K::LBracket
            | K::StrStart
            | K::KwLambda
            | K::KwIf
            | K::KwMatch
            | K::KwHandle
            | K::KwBlock
            | K::KwLazy
            | K::KwWith => stack.push((t.kind, i, None)),
            K::LowerIdent
            | K::UpperIdent
            | K::IntLit
            | K::FloatLit
            | K::DecimalLit
            | K::StringLit
            | K::StrMid
            | K::CharLit
            | K::KwAnd
            | K::KwBind
            | K::KwConst
            | K::KwData
            | K::KwDie
            | K::KwDiv
            | K::KwDo
            | K::KwEffect
            | K::KwElse
            | K::KwEnd
            | K::KwFalse
            | K::KwFunction
            | K::KwImplement
            | K::KwImport
            | K::KwMod
            | K::KwNot
            | K::KwOr
            | K::KwPublic
            | K::KwRecord
            | K::KwRefinement
            | K::KwResume
            | K::KwReturn
            | K::KwShadow
            | K::KwThen
            | K::KwTrait
            | K::KwTrue
            | K::KwTry
            | K::KwType
            | K::KwUses
            | K::Plus
            | K::Minus
            | K::Star
            | K::Slash
            | K::Eq
            | K::NotEq
            | K::Lt
            | K::Le
            | K::Gt
            | K::Ge
            | K::PipeGt
            | K::LeftArrow
            | K::Colon
            | K::Comma
            | K::Dot
            | K::DotDot
            | K::Amp
            | K::At
            | K::Underscore
            | K::LineBreak
            | K::Newline
            | K::Error
            | K::BadSymbol
            | K::Eof => {}
        }
    }
    pairs
}
fn close(
    stack: &mut Vec<(K, usize, Option<usize>)>,
    pairs: &mut BTreeMap<usize, usize>,
    kind: K,
    end: usize,
) {
    if let Some(i) = stack.iter().rposition(|o| o.0 == kind) {
        if let Some(open) = stack.get(i) {
            pairs.insert(open.1, end);
        }
        stack.truncate(i);
    }
}

struct Cursor<'a> {
    ts: &'a [&'a Token],
    pairs: &'a BTreeMap<usize, usize>,
    pos: usize,
    /// 短い形の篩の述語を式の形の終わりで切った所（`where` の位置と、続く字句の位置）
    cut: Option<(BytePos, BytePos)>,
}
impl Cursor<'_> {
    fn kind(&self) -> Option<K> {
        self.ts.get(self.pos).map(|t| t.kind)
    }
    fn symbol(&self, symbol: &str) -> bool {
        self.ts.get(self.pos).is_some_and(|token| {
            token.kind == K::BadSymbol
                && matches!(&token.value, TokenValue::Symbol(found) if found == symbol)
        })
    }
    // 行の終わりの `{`。篩の束縛名は `{` と同じ行に書くので、篩の開きではなくブロックの
    // 開きの書き方である（改行の判定の篩の開きと同じ区別。設計書 02-03「Type parsing」）。
    fn brace_ends_line(&self) -> bool {
        self.symbol("{")
            && self.ts.get(self.pos).is_some_and(|brace| {
                self.ts
                    .get(self.pos.saturating_add(1))
                    .is_none_or(|next| next.start_line > brace.end_line)
            })
    }
    // 型の直後の `{` が古い形の篩か。構文解析器と同じ判定を使う（`token::brace_refinement_ahead`）。
    fn brace_refinement(&self) -> bool {
        self.symbol("{")
            && self.ts.get(self.pos).is_some_and(|open| {
                let before = self.ts.get(..self.pos).unwrap_or_default();
                brace_refinement_ahead(
                    open,
                    self.ts.iter().skip(self.pos.saturating_add(1)).copied(),
                    brace_after_result(open, before.iter().rev().copied()),
                )
            })
    }
    // 型の直後の篩 `{ 束縛 | 述語 }` を、入れ子の波括弧を数えて読み飛ばす。
    // 補間を含む文字列は全体を飛ばし、文字列の中の波括弧を数えない
    // （設計書 01-02「Lambdas」、02-03「Type parsing」）。
    fn refinement(&mut self) -> bool {
        if !self.symbol("{") {
            return false;
        }
        let mut depth = 0_usize;
        while let Some(token) = self.ts.get(self.pos) {
            if token.kind == K::StrStart
                && let Some(end) = self.pairs.get(&self.pos)
            {
                self.pos = *end;
                continue;
            }
            self.pos = self.pos.saturating_add(1);
            let TokenValue::Symbol(symbol) = &token.value else {
                continue;
            };
            let symbol = symbol.as_str();
            if symbol == "{" {
                depth = depth.saturating_add(1);
            } else if symbol == "}" {
                let Some(remaining) = depth.checked_sub(1) else {
                    return false;
                };
                depth = remaining;
                if depth == 0 {
                    return true;
                }
            }
        }
        false
    }
    fn eat(&mut self, kind: K) -> bool {
        if self.kind() != Some(kind) {
            return false;
        }
        self.pos = self.pos.saturating_add(1);
        true
    }
    fn group(&mut self, kind: K) -> bool {
        if self.kind() != Some(kind) {
            return false;
        }
        let Some(end) = self.pairs.get(&self.pos) else {
            return false;
        };
        self.pos = *end;
        true
    }
    fn name(&mut self) -> bool {
        if !self.eat(K::UpperIdent) {
            return false;
        }
        while self.eat(K::Dot) {
            if !self.eat(K::UpperIdent) {
                return false;
            }
        }
        true
    }
    // 関数型の戻り値は右へ連なるためループで読み、Rust のスタックを増やさない。
    fn ty(&mut self) -> bool {
        let mut functions = 0usize;
        loop {
            if self.eat(K::KwFunction) {
                if !self.group(K::LParen) || !self.eat(K::Arrow) {
                    return false;
                }
                functions = functions.saturating_add(1);
                if functions > usize::try_from(super::parser::MAX_DEPTH).unwrap_or(usize::MAX) {
                    return false;
                }
            } else {
                if self.kind() == Some(K::KwRefinement) {
                    if !self.refinement_type() {
                        return false;
                    }
                    // `end refinement` で閉じた篩型の後は、名前の型の後と同じく読む
                    // （構文解析器の `parser::types` と同じ）。
                    let closed = self
                        .pos
                        .checked_sub(1)
                        .and_then(|i| self.ts.get(i))
                        .is_some_and(|t| t.kind == K::KwRefinement);
                    if closed {
                        if self.brace_refinement() && !self.refinement() {
                            return false;
                        }
                        self.where_condition();
                    }
                    break;
                }
                if self.kind() == Some(K::LParen) {
                    if !self.group(K::LParen) {
                        return false;
                    }
                } else {
                    if !self.name() {
                        return false;
                    }
                    if self.kind() == Some(K::LBracket) && !self.group(K::LBracket) {
                        return false;
                    }
                }
                // 型の直後の篩を読み飛ばさないと、本体が次の行にある明示の
                // ラムダを短い本体と誤認する（設計書 01-02「Lambdas」、
                // 02-03「Lambda boundary scan」）。
                if self.brace_refinement() && !self.refinement() {
                    return false;
                }
                self.where_condition();
                break;
            }
        }
        for _ in 0..functions {
            if !self.uses() {
                return false;
            }
        }
        true
    }
    fn uses(&mut self) -> bool {
        if !self.eat(K::KwUses) {
            return true;
        }
        if !self.name() {
            return false;
        }
        while self.kind() == Some(K::Comma)
            && self
                .ts
                .get(self.pos.saturating_add(1))
                .is_some_and(|t| t.kind == K::UpperIdent)
        {
            self.pos = self.pos.saturating_add(1);
            if !self.name() {
                return false;
            }
        }
        // 型引数を含む uses は正常な見出しにしない。通常の型解析が E0209 と回復を担う。
        self.kind() != Some(K::LBracket)
    }
}
