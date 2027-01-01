//! 篩型 `refinement(x: T) where p` の解析（設計書 01-02「Refinement types」、02-03「Type parsing」）。
//!
//! 長い形は `where` で行を終え、次の行から述語を書いて `end refinement` で閉じる。短い形は述語を
//! `where` の行で始め、その物理行の終わりで閉じる（同じ行の `end refinement` も許す）。短い形の述語は、
//! 式を続けない字句（`,`・`)`・`]`・`<-`・`uses`・`return` など）の前でも終わる。短いラムダの規則と
//! 同じく、`where` の行で始めた述語を次の行へ続ける形は E0264 で断る。
//!
//! 構文木は古い形と同じ `RefinedType`（基・束縛名・述語）であり、ノードの番号は基・述語・篩の順に
//! 振る。交換の形式と形式化が読む形は変わらない。
//!
//! 短い形の述語の終わりは、二つの位置で先に決める。ラムダの結果型では、見出しの先読み
//! （`lambda_bounds::refinement`）が述語の式の形の終わりを記し、構文解析器はその位置で述語を切る。
//! 両者が同じ位置で切るので、短い本体と明示の本体の分け方が食い違わない。`const` の型では、型と
//! 値を分ける `=`（`value`）の前で切り、値を述語に読み込まない（どちらも E0265 で括弧か
//! `end refinement` を求める）。

use super::{Fail, PResult, Parser, child, exprs, text, types};
use crate::base::{BytePos, Span};
use crate::diag::{DiagBuilder, DiagCode};
use crate::syntax::ast::{Expr, RefinedType, TypeExpr};
use crate::syntax::token::{TokenKind, TokenValue, is_where};

mod value;
pub(super) use value::const_value_at;

/// `refinement` で始まる篩型を読む。今の字句は `refinement` である。
// 再帰の入口の枠を小さく保つ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
pub(super) fn parse_refinement(p: &mut Parser, depth: u32) -> PResult<Box<TypeExpr>> {
    let start = p.pos;
    // 基の型と述語は篩の子である。古い形と同じく篩で一段を数える（設計書 02-03「Nesting depth」）。
    p.enter(child(depth))?;
    let keyword = p.bump().span;
    p.expect(TokenKind::LParen)?;
    let binder = p.expect_name(TokenKind::LowerIdent, text::LOWER_NAME)?;
    p.expect(TokenKind::Colon)?;
    let base = types::parse_type(p, child(depth))?;
    p.expect(TokenKind::RParen)?;
    if !p.word(text::WHERE_WORD) {
        return Err(p.unexpected(text::WHERE));
    }
    let word = p.bump();
    let pred = if p.at(TokenKind::Newline) || p.peek().start_line > word.end_line {
        long_predicate(p, depth, keyword)?
    } else {
        let limit = predicate_limit(p, word.span.start, word.end_line);
        short_predicate(p, depth, keyword, word.end_line, limit)?
    };
    Ok(finish(p, start, base, binder, pred))
}

// 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn finish(
    p: &mut Parser,
    start: usize,
    base: Box<TypeExpr>,
    binder: crate::syntax::ast::Name,
    pred: Box<Expr>,
) -> Box<TypeExpr> {
    Box::new(TypeExpr::Refined(RefinedType {
        id: p.node_id(),
        span: p.span_from(start),
        base,
        binder,
        pred,
    }))
}

// 長い形。述語の行の改行は、改行の判定が括弧の中と同じく読み飛ばす（`newline::refinement`）。
// 閉じの `end refinement` はブロックの閉じと同じ決まりで読み、欠けたときは E0214 にする。
fn long_predicate(p: &mut Parser, depth: u32, keyword: Span) -> PResult<Box<Expr>> {
    p.open_block(TokenKind::KwRefinement, keyword);
    p.skip_newlines();
    let Ok(pred) = exprs::parse_expr(p, child(depth)) else {
        p.blocks.pop();
        return Err(Fail);
    };
    interval(p);
    p.skip_newlines();
    p.close_block(TokenKind::KwRefinement);
    Ok(pred)
}

// 短い形。述語は `where` の物理行で終わる。同じ行の `end refinement` は、この篩の閉じとして読む。
fn short_predicate(
    p: &mut Parser,
    depth: u32,
    keyword: Span,
    line: u32,
    limit: Option<usize>,
) -> PResult<Box<Expr>> {
    let first = p.pos;
    let pred = with_limit(p, limit, |p| exprs::parse_expr(p, child(depth)))?;
    interval(p);
    let crossed = p
        .tokens
        .get(first..p.pos)
        .unwrap_or_default()
        .iter()
        .find(|t| t.end_line > line)
        .map(|t| t.span);
    if let Some(crossed) = crossed {
        report_multiline(p, keyword, crossed);
        // 続きの行の後の `end refinement` は、書き手がこの篩を閉じるつもりで書いたものとして読む。
        if let Some(end) = end_after_break(p) {
            skip_end(p, end);
        }
        return Ok(pred);
    }
    if p.at(TokenKind::KwEnd)
        && p.tokens
            .get(p.pos.saturating_add(1))
            .is_some_and(|t| t.kind == TokenKind::KwRefinement && t.end_line == line)
        && p.peek().start_line == line
    {
        p.bump();
        p.bump();
        return Ok(pred);
    }
    if let Some(end) = end_after_break(p) {
        let span = p.tokens.get(end).map_or(keyword, |t| t.span);
        report_multiline(p, keyword, span);
        skip_end(p, end);
    }
    Ok(pred)
}

// 短い形の後の行の始めの `end refinement` の位置。外側に長い形の篩が開いていれば、その閉じなので
// 読まない。
fn end_after_break(p: &Parser) -> Option<usize> {
    if p.blocks
        .last()
        .is_some_and(|block| block.kind == TokenKind::KwRefinement)
    {
        return None;
    }
    let index = if p.at(TokenKind::Newline) {
        p.pos.saturating_add(1)
    } else {
        p.pos
    };
    let end = p.tokens.get(index)?;
    let word = p.tokens.get(index.saturating_add(1))?;
    (end.kind == TokenKind::KwEnd && word.kind == TokenKind::KwRefinement).then_some(index)
}

fn skip_end(p: &mut Parser, end: usize) {
    while p.pos <= end.saturating_add(1) && !p.at(TokenKind::Eof) {
        p.advance();
    }
}

/// 短い形の述語を読む前に決める終わり（その字句の位置）。ラムダの結果型では見出しの先読みが記した
/// 位置、`const` の型では型と値を分ける `=`（`const_value_at`）。どちらも `where` と同じ物理行にある。
fn predicate_limit(p: &Parser, where_start: BytePos, line: u32) -> Option<usize> {
    let tokens = p.tokens.get(p.pos..).unwrap_or_default();
    let mut on_line = tokens.iter().take_while(|t| t.start_line == line);
    if let Some(cut) = p.lambda_bounds.refinement_cut(where_start) {
        return on_line
            .position(|t| t.span.start == cut)
            .map(|i| i.saturating_add(p.pos));
    }
    p.const_value
        .filter(|at| *at >= p.pos && p.tokens.get(*at).is_some_and(|t| t.start_line == line))
}

// `limit` の字句を一時的に行の終わりに替えて読む。述語の式はその前で終わる。
fn with_limit<T>(p: &mut Parser, limit: Option<usize>, read: impl FnOnce(&mut Parser) -> T) -> T {
    let Some(token) = limit.and_then(|i| p.tokens.get_mut(i)) else {
        return read(p);
    };
    let kind = std::mem::replace(&mut token.kind, TokenKind::Newline);
    let result = read(p);
    if let Some(token) = limit.and_then(|i| p.tokens.get_mut(i)) {
        token.kind = kind;
    }
    result
}

/// 述語の後の区間の略記（`x in 0..10`）を E0201 で報告し、比べを `and` でつなぐ形を示す（設計書
/// 01-02「Grammar」の篩の述語）。`in` から述語の残りを読み飛ばす。
fn interval(p: &mut Parser) {
    let same_line = p
        .pos
        .checked_sub(1)
        .and_then(|i| p.tokens.get(i))
        .is_some_and(|previous| previous.end_line == p.peek().start_line);
    if !same_line || !p.at(TokenKind::LowerIdent) || p.snippet(p.peek().span) != "in" {
        return;
    }
    let _: Fail = p.unexpected_with(text::NEWLINE_OR_END, &|d| d.help("interval"));
    skip_condition(p);
}

#[cold]
#[inline(never)]
fn report_multiline(p: &mut Parser, keyword: Span, crossed: Span) {
    p.report(
        DiagBuilder::new(DiagCode::E0264)
            .primary(keyword)
            .secondary(crossed, "crossed")
            .help("end")
            .build(),
    );
}

/// 名前の型などの後に、`refinement` を書かずに `where` を続けた形（`Integer where 0 < x`・
/// `T where T: Ord`）を E0266 で報告し、その述語を読み飛ばして基の型を返す。`where` が続かなければ
/// `None`。`where` は予約語でないので、ラムダの結果型の後の `where` は短い本体の式の始まりでもありうる。
/// 式の始まりとして読めるとき（`where` の後が演算子・`.`・`(`・行の終わりなど）は報告しない。
pub(super) fn where_without_keyword(
    p: &mut Parser,
    base: Box<TypeExpr>,
    lambda_result: bool,
) -> Result<PResult<Box<TypeExpr>>, Box<TypeExpr>> {
    let token = p.peek();
    let same_line = p
        .pos
        .checked_sub(1)
        .and_then(|i| p.tokens.get(i))
        .is_some_and(|previous| previous.end_line == token.start_line);
    if !is_where(token) || !same_line {
        return Err(base);
    }
    let where_span = token.span;
    let line = token.end_line;
    let next = p.tokens.get(p.pos.saturating_add(1));
    if lambda_result && !next.is_some_and(|t| t.start_line == line && starts_operand(t.kind)) {
        return Err(base);
    }
    let constraint = next.is_some_and(|t| t.kind == TokenKind::UpperIdent)
        && p.tokens
            .get(p.pos.saturating_add(2))
            .is_some_and(|t| t.kind == TokenKind::Colon);
    let written = p.snippet(base.span());
    let diagnostic = DiagBuilder::new(DiagCode::E0266)
        .primary(where_span)
        .arg("base", written);
    let diagnostic = if constraint {
        diagnostic.help("constraint")
    } else {
        diagnostic.help("form")
    };
    p.report(diagnostic.build());
    skip_condition(p);
    Ok(Ok(base))
}

// 式の値を始める字句か。`where` の直後にこれがあれば、`where` を式の値として読めない（二つの値を
// 演算子なしに並べた形になる）。
fn starts_operand(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::LowerIdent
            | TokenKind::UpperIdent
            | TokenKind::IntLit
            | TokenKind::FloatLit
            | TokenKind::DecimalLit
            | TokenKind::StringLit
            | TokenKind::StrStart
            | TokenKind::CharLit
            | TokenKind::KwTrue
            | TokenKind::KwFalse
            | TokenKind::KwNot
            | TokenKind::KwIf
            | TokenKind::KwMatch
            | TokenKind::KwReturn
            | TokenKind::LBracket
            | TokenKind::Underscore
    )
}

// `where` から、同じ行で括弧・文字列の外の `,`・`)`・`]`・`<-`・`uses`・`return`・`end` の前までを、
// 報告を重ねずに読み飛ばす。`const` の型では `=` の前でも止め、値を読めるようにする。
fn skip_condition(p: &mut Parser) {
    let line = p.peek().start_line;
    let mut nesting = 0_usize;
    while !p.aborted && !p.at(TokenKind::Eof) && !p.at(TokenKind::Newline) {
        let token = p.peek();
        if token.start_line > line {
            break;
        }
        let kind = token.kind;
        let closes = matches!(
            kind,
            TokenKind::RParen | TokenKind::RBracket | TokenKind::StrEnd
        );
        if matches!(
            kind,
            TokenKind::LParen | TokenKind::LBracket | TokenKind::StrStart
        ) {
            nesting = nesting.saturating_add(1);
        } else if nesting > 0 {
            if closes {
                nesting = nesting.saturating_sub(1);
            }
        } else if closes
            || matches!(
                kind,
                TokenKind::Comma
                    | TokenKind::LeftArrow
                    | TokenKind::KwUses
                    | TokenKind::KwReturn
                    | TokenKind::KwEnd
            )
            || p.const_value == Some(p.pos)
        {
            break;
        }
        p.advance();
    }
}

/// 型の末尾の短い形の篩型（`end refinement` も括弧も無い篩型）。関数の型では、`uses` の無い戻り値の
/// 型の末尾を見る。述語の終わりが型の終わりである。
fn trailing_short(ty: &TypeExpr) -> Option<&RefinedType> {
    let mut ty = ty;
    loop {
        if let TypeExpr::Fn(function) = ty
            && function.uses.is_none()
        {
            ty = &function.ret;
            continue;
        }
        let TypeExpr::Refined(refined) = ty else {
            return None;
        };
        return (refined.span.end == refined.pred.span().end).then_some(refined);
    }
}

/// `const` の型の末尾の短い形の篩型の後に `=` が続く形を E0265 で報告する。述語は `=` の前で切って
/// あり（`predicate_limit`）、呼び出し側は続けて `=` と値を読む。
pub(super) fn check_const_value(p: &mut Parser, ty: &TypeExpr) {
    let Some(refined) = trailing_short(ty) else {
        return;
    };
    if !p.at(TokenKind::Eq) {
        return;
    }
    p.report(
        DiagBuilder::new(DiagCode::E0265)
            .primary(refined.span)
            .secondary(p.peek().span, "value")
            .help("end")
            .build(),
    );
}

/// ラムダの結果型の末尾の短い形の篩型の後に、同じ行で `uses`・`return` 以外の字句が続く形を E0265 で
/// 報告する（設計書 01-02「Lambdas」）。見出しの先読みが述語をその字句の前で切り、ラムダを短い形に
/// 分けたとき（`short`）は、その字句から短い本体を読む。そうでなければ行の残りを読み飛ばす。
pub(super) fn check_lambda_result(p: &mut Parser, ty: &TypeExpr, short: bool) {
    let Some(refined) = trailing_short(ty) else {
        return;
    };
    let token = p.peek();
    let same_line = p
        .pos
        .checked_sub(1)
        .and_then(|i| p.tokens.get(i))
        .is_some_and(|previous| previous.end_line == token.start_line);
    if !same_line || ends_short_result(token.kind) {
        return;
    }
    let line = token.start_line;
    p.report(
        DiagBuilder::new(DiagCode::E0265)
            .primary(refined.span)
            .help("lambda")
            .build(),
    );
    if short {
        return;
    }
    while !p.aborted && !ends_short_result(p.peek_kind()) && p.peek().start_line == line {
        p.advance();
    }
}

fn ends_short_result(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::KwUses
            | TokenKind::KwReturn
            | TokenKind::KwEnd
            | TokenKind::Newline
            | TokenKind::Eof
            | TokenKind::RParen
            | TokenKind::RBracket
            | TokenKind::Comma
            | TokenKind::StrMid
            | TokenKind::StrEnd
    )
}

/// 型の後の `{` が古い形の篩を書こうとしたものか。`{` と同じ行の閉じの `}` までに、括弧の外の `|` か
/// 比べの演算子があれば篩と読む。`{` の直後が改行・`}`・キーワード・`(` なら、他の言語の波括弧の
/// ブロック（`function main() -> Unit { () }`）であり、篩ではない。
pub(super) fn brace_intent(p: &Parser) -> bool {
    if !p.symbol("{") {
        return false;
    }
    let Some(open) = p.tokens.get(p.pos) else {
        return false;
    };
    let line = open.end_line;
    let Some(first) = p.tokens.get(p.pos.saturating_add(1)) else {
        return false;
    };
    if first.start_line > line
        || !matches!(
            first.kind,
            TokenKind::LowerIdent
                | TokenKind::UpperIdent
                | TokenKind::Underscore
                | TokenKind::IntLit
                | TokenKind::FloatLit
                | TokenKind::DecimalLit
                | TokenKind::KwTrue
                | TokenKind::KwFalse
                | TokenKind::KwNot
                | TokenKind::Minus
        )
    {
        return false;
    }
    let mut braces = 0_usize;
    let mut nesting = 0_usize;
    for t in p.tokens.iter().skip(p.pos.saturating_add(1)) {
        if t.start_line > line || t.kind == TokenKind::Eof {
            return false;
        }
        let symbol = if let (TokenKind::BadSymbol, TokenValue::Symbol(s)) = (&t.kind, &t.value) {
            s.as_str()
        } else {
            ""
        };
        let outside = nesting == 0 && braces == 0;
        if matches!(
            t.kind,
            TokenKind::LParen | TokenKind::LBracket | TokenKind::StrStart
        ) {
            nesting = nesting.saturating_add(1);
        } else if matches!(
            t.kind,
            TokenKind::RParen | TokenKind::RBracket | TokenKind::StrEnd
        ) {
            nesting = nesting.saturating_sub(1);
        } else if outside
            && (symbol == "|"
                || matches!(
                    t.kind,
                    TokenKind::Eq
                        | TokenKind::NotEq
                        | TokenKind::Lt
                        | TokenKind::Le
                        | TokenKind::Gt
                        | TokenKind::Ge
                ))
        {
            return true;
        } else if symbol == "{" {
            braces = braces.saturating_add(1);
        } else if symbol == "}" {
            let Some(inner) = braces.checked_sub(1) else {
                return false;
            };
            braces = inner;
        }
    }
    false
}

/// 古い形 `基{束縛名 | 述語}` を E0263 で報告する。古い形の読み方（`read`）で閉じの `}` まで読み、
/// その途中の診断を一つの E0263 に置き換える。古い形の記号の報告は、読み方が記した位置で重ねない。
pub(super) fn brace_form(
    p: &mut Parser,
    start: usize,
    read: impl FnOnce(&mut Parser) -> PResult<Box<TypeExpr>>,
) -> PResult<Box<TypeExpr>> {
    let before = p.diagnostics.len();
    let result = read(p);
    if p.aborted {
        return result;
    }
    p.diagnostics.truncate(before);
    p.suppressed = false;
    p.report(
        DiagBuilder::new(DiagCode::E0263)
            .primary(p.span_from(start))
            .help("brace_block")
            .build(),
    );
    result
}

#[cfg(test)]
mod tests;
