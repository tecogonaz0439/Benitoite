//! 篩型 `refinement(x: T) where p` の解析（設計書 01-02「Refinement types」、02-03「Type parsing」）。
//!
//! 長い形は `where` で行を終え、次の行から述語を書いて `end refinement` で閉じる。短い形は述語を
//! `where` の行で始め、その物理行の終わりで閉じる（同じ行の `end refinement` も許す）。短い形の述語は、
//! 式を続けない字句（`,`・`)`・`]`・`<-`・`uses`・`return` など）の前でも終わる。短いラムダの規則と
//! 同じく、`where` の行で始めた述語を次の行へ続ける形は E0264 で断る。
//!
//! 構文木は古い形と同じ `RefinedType`（基・束縛名・述語）であり、ノードの番号は基・述語・篩の順に
//! 振る。交換の形式と形式化が読む形は変わらない。

use super::{Fail, PResult, Parser, child, exprs, text, types};
use crate::base::Span;
use crate::diag::{DiagBuilder, DiagCode};
use crate::syntax::ast::{BinOp, Expr, RefinedType, TypeExpr};
use crate::syntax::token::{TokenKind, is_where};

/// 古い形 `基{束縛名 | 述語}` を診断なしで読むか。一回目の間は既存のソース（標準ライブラリを含む）を
/// 読めるように残し、二回目の一括の書き換えの後に外して E0263 にする。
pub(super) const LEGACY_BRACE_FORM: bool = true;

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
    let where_line = p.bump().end_line;
    let pred = if p.at(TokenKind::Newline) || p.peek().start_line > where_line {
        long_predicate(p, depth, keyword)?
    } else {
        short_predicate(p, depth, keyword, where_line)?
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
    p.skip_newlines();
    p.close_block(TokenKind::KwRefinement);
    Ok(pred)
}

// 短い形。述語は `where` の物理行で終わる。同じ行の `end refinement` は、この篩の閉じとして読む。
fn short_predicate(p: &mut Parser, depth: u32, keyword: Span, line: u32) -> PResult<Box<Expr>> {
    let first = p.pos;
    let pred = exprs::parse_expr(p, child(depth))?;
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
        && p.peek_nth_kind(1) == TokenKind::KwRefinement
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
/// `None`。ラムダの結果型の後の、空白を置かない `where(` は、短い本体の関数の呼び出しとして残す。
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
    let next = p.tokens.get(p.pos.saturating_add(1));
    if lambda_result
        && next.is_some_and(|t| t.kind == TokenKind::LParen && t.span.start == where_span.end)
    {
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

// `where` から、同じ行で括弧の外の `,`・`)`・`]` の前までを、報告を重ねずに読み飛ばす。
fn skip_condition(p: &mut Parser) {
    let line = p.peek().start_line;
    let mut nesting = 0_usize;
    while !p.aborted && !p.at(TokenKind::Eof) && !p.at(TokenKind::Newline) {
        let token = p.peek();
        if token.start_line > line {
            break;
        }
        let kind = token.kind;
        if matches!(kind, TokenKind::LParen | TokenKind::LBracket) {
            nesting = nesting.saturating_add(1);
        } else if matches!(
            kind,
            TokenKind::RParen | TokenKind::RBracket | TokenKind::Comma
        ) && nesting == 0
        {
            break;
        } else if matches!(kind, TokenKind::RParen | TokenKind::RBracket) {
            nesting = nesting.saturating_sub(1);
        }
        p.advance();
    }
}

/// 短い形で、`end refinement` も括弧も無い篩型か。述語の終わりが型の終わりである。
fn short_form(ty: &TypeExpr) -> Option<&RefinedType> {
    let TypeExpr::Refined(refined) = ty else {
        return None;
    };
    (refined.span.end == refined.pred.span().end).then_some(refined)
}

/// `const` の型の短い形の篩型が、`=` と値を述語に読み込んだ形を E0265 で報告する。報告したら
/// `true` を返す。呼び出し側は、型の後に `=` が無いことを確かめてから呼ぶ。
pub(super) fn report_const_value(p: &mut Parser, ty: &TypeExpr) -> bool {
    let Some(refined) = short_form(ty) else {
        return false;
    };
    let Expr::Binary(binary) = refined.pred.as_ref() else {
        return false;
    };
    if binary.op != BinOp::Eq {
        return false;
    }
    p.report(
        DiagBuilder::new(DiagCode::E0265)
            .primary(refined.span)
            .secondary(binary.op_span, "value")
            .help("end")
            .build(),
    );
    true
}

/// ラムダの結果型の短い形の篩型の後に、同じ行で `uses`・`return` 以外の字句が続く形を E0265 で
/// 報告し、その行の残りを読み飛ばす。見出しの先読み（`lambda_bounds::refinement`）も同じ範囲を
/// 篩の述語として読むので、本体の分類と合う（設計書 01-02「Lambdas」）。
pub(super) fn check_lambda_result(p: &mut Parser, ty: &TypeExpr) {
    let Some(refined) = short_form(ty) else {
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
