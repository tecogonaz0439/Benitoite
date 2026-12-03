//! 型と型パラメータの解析（設計書 02-03「Type parsing」、01-02「Full first-release grammar」）。
use super::{
    CommaList, Fail, PResult, Parser, child, comma_list, exprs, patterns_ext, text, traits,
};
use crate::base::Span;
use crate::diag::{DiagBuilder, DiagCode, Edit};
use crate::syntax::{ast::*, token::TokenKind};
use crate::types::scope;

pub(super) fn parse_type(p: &mut Parser, depth: u32) -> PResult<Box<TypeExpr>> {
    parse_type_in(p, depth, false, true)
}
// ラムダの結果型は、短い本体が同じ行の `(` で始まりうる（`lambda() -> Integer (x)`）。
// 値引数の適用と取り違えると本体を失うので、この位置では値引数を読まない。
// 括弧で囲んだ結果型（`lambda() -> (Bounded(n))`）は括弧の中の型が値引数を読む。
pub(super) fn parse_lambda_return_type(p: &mut Parser, depth: u32) -> PResult<Box<TypeExpr>> {
    parse_type_in(p, depth, false, false)
}
// 型の並びの要素だけに、括弧で囲めば並びを分けられるという情報を渡す。
// `read_value_args` は、名前の型の直後の丸括弧を値引数の適用として読むかを示す。
fn parse_type_in(
    p: &mut Parser,
    depth: u32,
    in_list: bool,
    read_value_args: bool,
) -> PResult<Box<TypeExpr>> {
    p.enter(depth)?;
    if p.at(TokenKind::Error) {
        return Ok(Box::new(TypeExpr::Error(p.error_token_node())));
    }
    let start = p.pos;
    let base = match p.peek_kind() {
        TokenKind::LParen => parse_paren(p, depth)?,
        TokenKind::KwFunction => parse_fn(p, depth, in_list)?,
        TokenKind::UpperIdent | TokenKind::KwDie => parse_named(p, depth, read_value_args)?,
        TokenKind::LowerIdent
        | TokenKind::IntLit
        | TokenKind::FloatLit
        | TokenKind::DecimalLit
        | TokenKind::StringLit
        | TokenKind::StrStart
        | TokenKind::StrMid
        | TokenKind::StrEnd
        | TokenKind::CharLit
        | TokenKind::KwAnd
        | TokenKind::KwBind
        | TokenKind::KwCase
        | TokenKind::KwConst
        | TokenKind::KwData
        | TokenKind::KwDiv
        | TokenKind::KwDo
        | TokenKind::KwEffect
        | TokenKind::KwElse
        | TokenKind::KwEnd
        | TokenKind::KwFalse
        | TokenKind::KwHandle
        | TokenKind::KwIf
        | TokenKind::KwImplement
        | TokenKind::KwImport
        | TokenKind::KwLambda
        | TokenKind::KwBlock
        | TokenKind::KwLazy
        | TokenKind::KwMatch
        | TokenKind::KwMod
        | TokenKind::KwNot
        | TokenKind::KwOr
        | TokenKind::KwPublic
        | TokenKind::KwRecord
        | TokenKind::KwResume
        | TokenKind::KwReturn
        | TokenKind::KwShadow
        | TokenKind::KwThen
        | TokenKind::KwTrait
        | TokenKind::KwTrue
        | TokenKind::KwTry
        | TokenKind::KwType
        | TokenKind::KwUses
        | TokenKind::KwWith
        | TokenKind::Plus
        | TokenKind::Minus
        | TokenKind::Star
        | TokenKind::Slash
        | TokenKind::Eq
        | TokenKind::NotEq
        | TokenKind::Lt
        | TokenKind::Le
        | TokenKind::Gt
        | TokenKind::Ge
        | TokenKind::PipeGt
        | TokenKind::Arrow
        | TokenKind::LeftArrow
        | TokenKind::Colon
        | TokenKind::Comma
        | TokenKind::Dot
        | TokenKind::DotDot
        | TokenKind::Amp
        | TokenKind::At
        | TokenKind::RParen
        | TokenKind::LBracket
        | TokenKind::RBracket
        | TokenKind::Underscore
        | TokenKind::LineBreak
        | TokenKind::Newline
        | TokenKind::Error
        | TokenKind::BadSymbol
        | TokenKind::Eof => return Err(p.unexpected(text::TYPE)),
    };
    with_refinement(p, start, depth, base)
}

// 型の直後の `{` を篩として読む（設計書 01-06「Types」、02-03「Type parsing」）。
// 篩の形をしていない `{` は読まずに残し、型注釈の後のブロックを書いた誤りとして
// 既存の E0212 の診断と修正案へ渡す（設計書 02-03「Diagnostics for other-language syntax」）。
fn with_refinement(
    p: &mut Parser,
    start: usize,
    depth: u32,
    base: Box<TypeExpr>,
) -> PResult<Box<TypeExpr>> {
    if !refinement_ahead(p) {
        return Ok(base);
    }
    parse_refinement(p, start, depth, base)
}

// 篩の始まりかを字句を読まずに見る。`{` の直後が改行・ファイルの終わり・`}` なら、
// ブロックを開こうとした `{` であり篩ではない。ほかは束縛名の欠落を含めて篩の形として読む。
fn refinement_ahead(p: &Parser) -> bool {
    p.symbol("{")
        && !matches!(
            p.peek_nth_kind(1),
            TokenKind::Newline | TokenKind::Eof | TokenKind::Error
        )
        && !p.symbol_at(1, "}")
}

// 再帰の入口の枠を小さく保つ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn parse_refinement(
    p: &mut Parser,
    start: usize,
    depth: u32,
    base: Box<TypeExpr>,
) -> PResult<Box<TypeExpr>> {
    // 篩を付けると基の型は篩の子になる。基は外側の深さで読み終えているので、
    // ここで子の一段を数え、述語の式も篩の子として読む（設計書 02-03「Nesting depth」）。
    p.enter(child(depth))?;
    // `{`・`|`・`}` は字句として受け付けない記号なので、篩として読むことを
    // 記号の汎用の診断に知らせる（設計書 02-03「Lexical errors」）。
    p.reported_symbols.insert(p.pos);
    p.bump();
    // 束縛名と `|` の位置では、篩の書き誤りと、型の後に波括弧のブロックを書いた誤りを
    // 字句だけでは区別できないので、両方の書き方を示す（設計書 02-03「Diagnostics for other-language syntax」）。
    let Ok(binder) = p.expect_name_with(
        TokenKind::LowerIdent,
        text::LOWER_NAME,
        &ambiguous_brace_help,
    ) else {
        recover_refinement(p);
        return Err(Fail);
    };
    if !p.symbol("|") {
        let _: Fail = missing_bar(p, &binder);
        recover_refinement(p);
        return Err(Fail);
    }
    p.reported_symbols.insert(p.pos);
    p.bump();
    let Ok(pred) = exprs::parse_expr(p, child(depth)) else {
        recover_refinement(p);
        return Err(Fail);
    };
    if !p.symbol("}") {
        // 区間の略記（`x in 0..10`）は書けない。比較を `and` でつなぐ形を示す
        // （設計書 01-02「Grammar」の篩の述語）。
        let _: Fail = if p.at(TokenKind::LowerIdent) && p.snippet(p.peek().span) == "in" {
            p.unexpected_with(text::RBRACE, &|d| d.help("interval"))
        } else {
            p.unexpected(text::RBRACE)
        };
        recover_refinement(p);
        return Err(Fail);
    }
    p.reported_symbols.insert(p.pos);
    p.bump();
    Ok(Box::new(TypeExpr::Refined(RefinedType {
        id: p.node_id(),
        span: p.span_from(start),
        base,
        binder,
        pred,
    })))
}

fn ambiguous_brace_help(diagnostic: DiagBuilder) -> DiagBuilder {
    diagnostic.help("refinement_form").help("brace_block")
}

// 束縛名の直後に比較の演算子が来る形（`Integer{x > 0}`）は、束縛名を書き落とした述語と
// 読める。束縛名と `|` を補う置き換えを示す。ほかの字句では二通りの書き方を示す。
#[cold]
#[inline(never)]
fn missing_bar(p: &mut Parser, binder: &Name) -> Fail {
    let comparison = matches!(
        p.peek_kind(),
        TokenKind::Lt
            | TokenKind::Le
            | TokenKind::Gt
            | TokenKind::Ge
            | TokenKind::Eq
            | TokenKind::NotEq
    );
    if !comparison || binder.text.is_empty() {
        return p.unexpected_with(text::VERTICAL_BAR, &ambiguous_brace_help);
    }
    let edit = Edit {
        span: Span {
            end: binder.span.start,
            ..binder.span
        },
        replacement: format!("{} | ", binder.text),
    };
    p.unexpected_with(text::VERTICAL_BAR, &|d| {
        d.arg("name", binder.text.clone())
            .help_edits("binder", vec![edit.clone()])
    })
}

// 篩として読み始めた後の誤りでは、閉じの `}` までの残りを読み飛ばす。篩の記号は
// 字句として受け付けないので、読み飛ばすままにすると一つの誤りから記号の診断が重なる
// （設計書 02-03「Lexical errors」「Error recovery」）。
fn recover_refinement(p: &mut Parser) {
    while !p.aborted && !p.at(TokenKind::Eof) && !p.at(TokenKind::Newline) && !p.symbol("}") {
        if p.at(TokenKind::BadSymbol) {
            p.reported_symbols.insert(p.pos);
        }
        p.advance();
    }
    if !p.aborted && p.symbol("}") {
        p.reported_symbols.insert(p.pos);
        p.advance();
    }
}
// 角括弧の中に範囲パラメータの名前と閉じた原子が混ざるかを、対応する `]` まで見る。
// 名前だけの角括弧は型引数として読む（名前解決が範囲パラメータと型を区別する）。
// 閉じた原子が混ざる形は型引数の並びとしては読めないので、範囲の角括弧として読む。
fn scope_name_mixes_with_closed_atom(p: &Parser, open: usize) -> bool {
    let mut depth = 0_usize;
    let mut name = false;
    let mut closed = false;
    let mut element_start = false;
    let mut index = open;
    while let Some(token) = p.tokens.get(index) {
        let kind = token.kind;
        if kind == TokenKind::LBracket {
            depth = depth.saturating_add(1);
            if depth == 1 {
                element_start = true;
            }
        } else if kind == TokenKind::RBracket {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                break;
            }
        } else if kind == TokenKind::Comma && depth == 1 {
            element_start = true;
        } else if depth == 1 && element_start {
            if matches!(
                kind,
                TokenKind::StringLit | TokenKind::StrStart | TokenKind::IntLit
            ) {
                closed = true;
            } else if kind == TokenKind::UpperIdent
                && p.tokens
                    .get(index.saturating_add(1))
                    .is_some_and(|next| matches!(next.kind, TokenKind::Comma | TokenKind::RBracket))
            {
                name = true;
            }
            element_start = false;
        }
        index = index.saturating_add(1);
    }
    name && closed
}
fn parse_named(p: &mut Parser, depth: u32, read_value_args: bool) -> PResult<Box<TypeExpr>> {
    let start = p.pos;
    let path = p.qual_name(true)?;
    let open = p.pos;
    if p.at(TokenKind::LBracket)
        && (matches!(
            p.peek_nth_kind(1),
            TokenKind::StringLit | TokenKind::StrStart | TokenKind::IntLit
        ) || scope_name_mixes_with_closed_atom(p, open))
    {
        return parse_scope_named(p, start, path);
    }
    let args = if p.eat(TokenKind::LBracket) {
        read_type_arguments(p, depth)?
    } else {
        Vec::new()
    };
    // 型引数の後の丸括弧は値引数の適用である。型を書ける位置では、名前の型の直後の
    // `(` をほかの構文が使わないので、呼び出しと同じ形で読める。
    // 宣言の頭（`type W[T](n: Integer)`）と data の構成子の頭は別の入口で読み、
    // 括弧の型・関数型・ラムダの結果型はここへ来ないので、値引数として読まない。
    let parsed = if read_value_args && p.at(TokenKind::LParen) {
        Some(read_value_arguments(p, depth)?)
    } else {
        None
    };
    Ok(finish_named(p, start, path, args, parsed, None))
}

// 名前の型は型の入れ子の一段ごとに通るので、型引数の列の読み取りを別の枠に置き、
// 呼び出し元の枠を大きくしない（AGENTS.md「再帰の深さ」。stack_probe の list-type）。
#[inline(never)]
fn read_type_arguments(p: &mut Parser, depth: u32) -> PResult<Vec<TypeExpr>> {
    comma_list(
        p,
        depth,
        CommaList {
            close: TokenKind::RBracket,
            element: text::TYPE,
            separator: text::COMMA_OR_RBRACKET,
            allow_empty: false,
            indexed: false,
        },
        push_type,
        |out, error| out.push(TypeExpr::Error(error)),
    )
}

// 型の位置の値引数はまれなので、読み取りと検査を冷たい枠へ出す（同上）。
#[cold]
#[inline(never)]
fn read_value_arguments(p: &mut Parser, depth: u32) -> PResult<Vec<Arg>> {
    let value_args = exprs::parse_args(p, depth)?;
    check_value_args(p, &value_args);
    Ok(value_args)
}
// 値引数は関数の呼び出しと同じ規則で受け付ける（設計書 01-02「Named arguments and function types」）。
// 適用の位置では別名の値引数の個数が分からないため、名前の対応付けは別名の展開の段に任せ、
// ここでは呼び出しと同じ二つの形の誤りだけを同じ符号で報告する。
fn check_value_args(p: &mut Parser, args: &[Arg]) {
    // `_` は呼び出しの直接の引数にだけ書ける。値引数は呼び出しではないので、
    // 部分適用の穴として受け付けずに構文の誤りにする
    // （設計書 01-02「Placeholders for partial application」）。
    let mut placeholder = false;
    for arg in args {
        if let Some(hole) = arg.placeholder() {
            p.report(DiagBuilder::new(DiagCode::E0204).primary(hole.span).build());
            placeholder = true;
        }
    }
    if placeholder {
        return;
    }
    let Some(first) = args.first() else {
        return;
    };
    let named = matches!(first, Arg::Named(_));
    // 位置指定と名前指定の混在は、呼び出しと同じく E0450 とする。
    if let Some(changed) = args
        .iter()
        .find(|arg| matches!(arg, Arg::Named(_)) != named)
    {
        p.report(
            DiagBuilder::new(DiagCode::E0450)
                .primary(arg_head_span(changed))
                .secondary(arg_head_span(first), text::FIRST_ARGUMENT)
                .build(),
        );
        return;
    }
    // 二つ以上の値引数を位置指定で並べる形は、呼び出しと同じく E0449 とする。
    if !named && args.len() > 1 {
        p.report(
            DiagBuilder::new(DiagCode::E0449)
                .primary(arg_head_span(first))
                .build(),
        );
    }
}
// 呼び出しの引数の位置と合わせて、誤りの位置を引数の頭にする。
fn arg_head_span(arg: &Arg) -> Span {
    match arg {
        Arg::Named(named) => named.name.span,
        Arg::Placeholder(hole) => hole.span,
        Arg::Expr(expr) => expr.span(),
    }
}
// 範囲の分岐を再帰する型引数の枠から外す。
#[inline(never)]
fn parse_scope_named(p: &mut Parser, start: usize, path: Vec<Name>) -> PResult<Box<TypeExpr>> {
    let from = p.pos;
    p.bump();
    let scope = super::scope::parse(p, from)?;
    Ok(finish_named(
        p,
        start,
        path,
        Vec::new(),
        None,
        Some(Box::new(scope)),
    ))
}
fn type_start(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::UpperIdent | TokenKind::KwDie | TokenKind::KwFunction | TokenKind::LParen
    )
}
// 再帰中の枠に AST の構築領域を置かない（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn finish_named(
    p: &mut Parser,
    start: usize,
    path: Vec<Name>,
    args: Vec<TypeExpr>,
    value_args: Option<Vec<Arg>>,
    scope: Option<Box<ScopeArgs>>,
) -> Box<TypeExpr> {
    Box::new(TypeExpr::Named(NamedType {
        id: p.node_id(),
        span: p.span_from(start),
        path,
        args,
        value_args,
        scope,
    }))
}
// 型を始める字句と範囲の字句を分ける。名前の種類は解決後に検査する。
type ParsedArguments = (Option<Vec<TypeExpr>>, Option<Box<ScopeArgs>>);

fn parse_arguments(p: &mut Parser, depth: u32) -> PResult<ParsedArguments> {
    if !p.at(TokenKind::LBracket) {
        return Ok((None, None));
    }
    let start = p.pos;
    p.bump();
    if type_start(p.peek_kind()) && !scope_name_mixes_with_closed_atom(p, start) {
        let args = comma_list(
            p,
            depth,
            CommaList {
                close: TokenKind::RBracket,
                element: text::TYPE,
                separator: text::COMMA_OR_RBRACKET,
                allow_empty: true,
                indexed: false,
            },
            push_type,
            |out, error| out.push(TypeExpr::Error(error)),
        )?;
        Ok((Some(args), None))
    } else {
        Ok((None, Some(Box::new(super::scope::parse(p, start)?))))
    }
}

// 角括弧の群を原子ごとの効果へ分ける。範囲パラメータの名前は一つずつ、閉じた原子は
// path なら文字列一つ、endpoint ならホストとポートの組ごとに分ける。名前と閉じた原子が
// 混ざる群も、要素を落とさずに全ての原子を残す。どの種類の効果かは名前解決が決めるので、
// ここでは文字列の直後がポートなら endpoint の組、それ以外は一要素として扱う。
// 範囲引数として読めない要素を含む群は、誤りの位置と件数を要素ごとに増やさないよう、
// 以前どおり一つの効果として残す。
fn expand_effect(p: &mut Parser, effect: EffectRef, out: &mut Vec<EffectRef>) {
    let Some(scope) = &effect.scope else {
        out.push(effect);
        return;
    };
    if scope.items.is_empty()
        || scope
            .items
            .iter()
            .any(|item| matches!(item.kind, ScopeArgKind::Invalid))
    {
        out.push(effect);
        return;
    }
    let mut start = 0_usize;
    while let Some(item) = scope.items.get(start) {
        let width = if matches!(item.kind, ScopeArgKind::String(_))
            && matches!(
                scope
                    .items
                    .get(start.saturating_add(1))
                    .map(|next| &next.kind),
                Some(ScopeArgKind::Port(..))
            ) {
            2
        } else {
            1
        };
        let mut atom = effect.clone();
        atom.id = p.node_id();
        if let Some(scope) = &mut atom.scope {
            scope.element = start..start.saturating_add(width);
        }
        out.push(atom);
        start = start.saturating_add(width);
    }
}

fn push_type(p: &mut Parser, depth: u32, out: &mut Vec<TypeExpr>) -> PResult<()> {
    let Ok(ty) = parse_type_in(p, depth, true, true) else {
        return Err(Fail);
    };
    out.push(*ty);
    Ok(())
}
// 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn parse_paren(p: &mut Parser, depth: u32) -> PResult<Box<TypeExpr>> {
    let start = p.pos;
    p.bump();
    let Ok(inner) = parse_type_in(p, child(depth), false, true) else {
        return Err(Fail);
    };
    let mut count = 1_usize;
    let tuple = p.peek().span;
    let has_comma = p.at(TokenKind::Comma);
    while p.eat(TokenKind::Comma) {
        if p.at(TokenKind::RParen) {
            break;
        }
        drop(parse_type_in(p, child(depth), false, true)?);
        count = count.saturating_add(1);
    }
    if has_comma {
        patterns_ext::report_tuple(p, count, tuple);
    }
    p.expect(TokenKind::RParen)?;
    Ok(finish_paren(p, start, inner))
}
// 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn finish_paren(p: &mut Parser, start: usize, inner: Box<TypeExpr>) -> Box<TypeExpr> {
    Box::new(TypeExpr::Paren(ParenType {
        id: p.node_id(),
        span: p.span_from(start),
        inner,
    }))
}
fn parse_fn(p: &mut Parser, depth: u32, in_list: bool) -> PResult<Box<TypeExpr>> {
    let start = p.pos;
    p.bump();
    p.expect(TokenKind::LParen)?;
    let entries = comma_list(
        p,
        depth,
        CommaList {
            close: TokenKind::RParen,
            element: text::TYPE,
            separator: text::COMMA_OR_RPAREN,
            allow_empty: true,
            indexed: false,
        },
        push_fn_param,
        |out, error| {
            out.push((None, TypeExpr::Error(error)));
        },
    )?;
    p.expect(TokenKind::Arrow)?;
    let Ok(ret) = parse_type_in(p, child(depth), false, true) else {
        return Err(Fail);
    };
    let uses = parse_uses(p, depth, in_list.then_some(start))?;
    Ok(finish_fn(p, start, entries, ret, uses))
}
fn push_fn_param(
    p: &mut Parser,
    depth: u32,
    out: &mut Vec<(Option<Name>, TypeExpr)>,
) -> PResult<()> {
    let name = if matches!(
        p.peek_kind(),
        TokenKind::LowerIdent | TokenKind::KwDie | TokenKind::KwRecord
    ) {
        let name = p.expect_name(TokenKind::LowerIdent, text::LOWER_NAME)?;
        p.expect(TokenKind::Colon)?;
        Some(name)
    } else {
        // 同じ関数型では最初の無名パラメータだけを報告する。入れ子の型は別の並びを持つ。
        if !out.iter().any(|(name, _)| name.is_none()) {
            p.diagnostics.push(
                DiagBuilder::new(DiagCode::E0257)
                    .primary(p.peek().span)
                    .help("named")
                    .build(),
            );
        }
        None
    };
    let ty = parse_type_in(p, depth, true, true)?;
    out.push((name, *ty));
    Ok(())
}

// 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn finish_fn(
    p: &mut Parser,
    start: usize,
    entries: Vec<(Option<Name>, TypeExpr)>,
    ret: Box<TypeExpr>,
    uses: Option<UsesList>,
) -> Box<TypeExpr> {
    let mut params = Vec::with_capacity(entries.len());
    let mut param_names = Vec::with_capacity(entries.len());
    for (name, ty) in entries {
        let Some(name) = name else {
            return Box::new(TypeExpr::Error(p.error_node_from(start)));
        };
        param_names.push(name);
        params.push(ty);
    }
    Box::new(TypeExpr::Fn(FnType {
        id: p.node_id(),
        span: p.span_from(start),
        params,
        param_names,
        ret,
        uses,
    }))
}

pub(super) fn parse_uses(
    p: &mut Parser,
    depth: u32,
    fn_start: Option<usize>,
) -> PResult<Option<UsesList>> {
    if !p.at(TokenKind::KwUses) {
        return Ok(None);
    }
    let start = p.pos;
    p.bump();
    let mut effects = Vec::new();
    loop {
        p.enter(child(depth))?;
        let from = p.pos;
        let path = p.qual_name(true)?;
        let ambiguous = !effects.is_empty() && path.len() == 1;
        let (args, scope) = if ambiguous {
            (None, None)
        } else {
            parse_arguments(p, depth)?
        };
        let effect = EffectRef {
            id: p.node_id(),
            span: p.span_from(from),
            path,
            args,
            scope,
        };
        expand_effect(p, effect, &mut effects);
        if effects.len() > 1
            && effects.last().is_some_and(|e| e.path.len() == 1)
            && p.at(TokenKind::LBracket)
        {
            let end = matching_bracket(p);
            let span = end
                .and_then(|end| effects.last().map(|e| e.span.to(end)))
                .unwrap_or(p.peek().span);
            let mut d = DiagBuilder::new(DiagCode::E0209).primary(span);
            if end.is_some()
                && let Some(start) = fn_start.and_then(|i| p.tokens.get(i))
                && let Some(prev) = effects.len().checked_sub(2).and_then(|i| effects.get(i))
            {
                d = d.help_edits(
                    "paren",
                    vec![
                        Edit {
                            span: Span {
                                end: start.span.start,
                                ..start.span
                            },
                            replacement: "(".into(),
                        },
                        Edit {
                            span: Span {
                                start: prev.span.end,
                                ..prev.span
                            },
                            replacement: ")".into(),
                        },
                    ],
                );
            } else {
                d = d.help("paren");
            }
            p.report(d.build());
            p.bump();
            p.recover(p.pos, super::Recovery::Comma);
            while !p.at(TokenKind::RBracket) && !p.at(TokenKind::Eof) {
                p.advance();
            }
            if p.at(TokenKind::RBracket) {
                p.advance();
            }
        }
        if !p.at(TokenKind::Comma) || p.peek_nth_kind(1) != TokenKind::UpperIdent {
            break;
        }
        p.bump();
    }
    Ok(Some(UsesList {
        span: p.span_from(start),
        effects,
    }))
}

// ファイル位置には外側の型引数リストがないため、入れ子の uses の
// E0209 の回復を使わない（設計書 02-03「Type parsing」）。
pub(super) fn parse_file_uses(p: &mut Parser) -> Option<UsesList> {
    let start = p.pos;
    p.bump();
    let mut effects = Vec::new();
    loop {
        if !p.at(TokenKind::UpperIdent) {
            if effects.is_empty() {
                p.report(
                    DiagBuilder::new(DiagCode::E0261)
                        .primary(p.span_from(start))
                        .note("empty")
                        .build(),
                );
            } else {
                p.unexpected(text::UPPER_NAME);
            }
            recover_file_uses(p);
            return None;
        }
        let from = p.pos;
        let parsed = (|| {
            p.enter(1)?;
            let path = p.qual_name(true)?;
            let (args, scope) = parse_arguments(p, 1)?;
            Ok::<_, Fail>(EffectRef {
                id: p.node_id(),
                span: p.span_from(from),
                path,
                args,
                scope,
            })
        })();
        match parsed {
            Ok(effect) => expand_effect(p, effect, &mut effects),
            Err(_) => {
                recover_file_uses(p);
                return None;
            }
        }
        if !p.eat(TokenKind::Comma) {
            break;
        }
        // コンマ直後の改行は字句段で継続済み。次の宣言・EOFなら末尾コンマである。
        if p.at(TokenKind::Eof) || p.after_physical_newline() && !p.at(TokenKind::UpperIdent) {
            break;
        }
    }
    Some(UsesList {
        span: p.span_from(start),
        effects,
    })
}

fn recover_file_uses(p: &mut Parser) {
    while !p.at(TokenKind::Eof) && !p.at(TokenKind::Newline) && !p.aborted {
        if p.after_physical_newline()
            && (super::is_decl_start(p.peek_kind()) || p.at(TokenKind::KwUses))
        {
            break;
        }
        p.advance();
    }
}

// 回復で字句を読み飛ばす前に、入れ子の型引数も含めた位置を求める。
// 閉じ括弧がなければ、誤りが消えると決められないので置き換えは付けない（設計書 02-03「Type parsing」）。
fn matching_bracket(p: &Parser) -> Option<Span> {
    let mut depth = 0_usize;
    let mut parens = 0_usize;
    for token in p.tokens.iter().skip(p.pos) {
        if token.kind == TokenKind::LBracket {
            depth = depth.saturating_add(1);
        } else if token.kind == TokenKind::RBracket {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(token.span);
            }
        } else if token.kind == TokenKind::LParen {
            parens = parens.saturating_add(1);
        } else if token.kind == TokenKind::RParen {
            parens = parens.checked_sub(1)?;
        } else if matches!(
            token.kind,
            TokenKind::Newline | TokenKind::KwEnd | TokenKind::Eof
        ) {
            break;
        }
    }
    None
}

/// `full` は関数・実装・メソッド・操作の型パラメータかを示す。
pub(super) fn parse_type_params(
    p: &mut Parser,
    depth: u32,
    full: bool,
) -> PResult<Vec<TypeParamDecl>> {
    parse_type_params_in(p, depth, full, false, false)
}
/// 実装の頭の型パラメータを読む。関数と同じ並びで読むが、実装の頭は範囲パラメータを
/// 持てない（名前解決が E0345 で断る）ので、`[R: path]` に `range` を足す修正案を
/// 付けない。足すと E0345 になる（設計書 02-10「Suggestions」）。
pub(super) fn parse_impl_type_params(p: &mut Parser, depth: u32) -> PResult<Vec<TypeParamDecl>> {
    parse_type_params_in(p, depth, true, false, true)
}
/// 型の別名の型パラメータを読む。範囲パラメータを書けるので、`[R: path]` の
/// `range` の書き忘れにも範囲パラメータの修正案を添える。
pub(super) fn parse_alias_type_params(p: &mut Parser, depth: u32) -> PResult<Vec<TypeParamDecl>> {
    parse_type_params_in(p, depth, false, true, false)
}
fn parse_type_params_in(
    p: &mut Parser,
    depth: u32,
    full: bool,
    alias: bool,
    impl_head: bool,
) -> PResult<Vec<TypeParamDecl>> {
    if !p.eat(TokenKind::LBracket) {
        return Ok(Vec::new());
    }
    comma_list(
        p,
        depth,
        CommaList {
            close: TokenKind::RBracket,
            element: text::TYPE_PARAMETER,
            separator: text::COMMA_OR_RBRACKET,
            allow_empty: false,
            indexed: false,
        },
        |p, depth, out| push_type_param(p, depth, full, alias, impl_head, out),
        |_, _| {},
    )
}
/// 範囲パラメータの種類の語を読む。種類の語は予約語にせず、この位置でだけ意味を持つ。
fn range_parameter_kind(name: &str) -> Option<scope::Kind> {
    match name {
        "path" => Some(scope::Kind::Path),
        "host" => Some(scope::Kind::Host),
        "endpoint" => Some(scope::Kind::Endpoint),
        _ => None,
    }
}
/// `[R: path]` は `range` を書き忘れた形である。既存の E0222 に、範囲パラメータの
/// 書き方の修正案を添える（設計書 02-10「Suggestions」）。
fn report_missing_range_keyword(p: &mut Parser, name: &Name, kind: &Name) {
    p.report(
        DiagBuilder::new(DiagCode::E0222)
            .arg("name", &kind.text)
            .arg("param", &name.text)
            .arg("kind", &kind.text)
            .primary(kind.span)
            .help_edits(
                "range",
                vec![Edit {
                    span: name.span,
                    replacement: format!("range {}", name.text),
                }],
            )
            .build(),
    );
}
/// 実装の頭の `[R: path]`。関数の頭と同じ E0222 にするが、`range` を足す置き換えは
/// 付けず、実装の頭が範囲パラメータを持てないことを注記で示す（data・record の E0425 の
/// `range_kind` と同じ趣旨。設計書 02-10「Suggestions」）。
fn report_range_kind_in_impl_head(p: &mut Parser, name: &Name, kind: &Name) {
    p.report(
        DiagBuilder::new(DiagCode::E0222)
            .arg("name", &kind.text)
            .arg("param", &name.text)
            .arg("kind", &kind.text)
            .primary(kind.span)
            .note("range_impl_head")
            .build(),
    );
}
/// 範囲パラメータを持てない宣言（data・record・外部の型）の `[R: path]`。制約の誤りの
/// E0425 に、範囲パラメータの種類の語であることと、書ける宣言を添える。
fn report_range_kind_not_allowed(p: &mut Parser, name: &Name, kind: &Name) {
    p.report(
        DiagBuilder::new(DiagCode::E0425)
            .arg("constraint", &kind.text)
            .arg("param", &name.text)
            .primary(kind.span)
            .note("range_kind")
            .help("range_declaration")
            .build(),
    );
}
fn report_constraint_not_allowed(p: &mut Parser, span: Span, text: &str) {
    p.report(
        DiagBuilder::new(DiagCode::E0425)
            .arg("constraint", text)
            .primary(span)
            .build(),
    );
}
fn push_type_param(
    p: &mut Parser,
    depth: u32,
    full: bool,
    alias: bool,
    impl_head: bool,
    out: &mut Vec<TypeParamDecl>,
) -> PResult<()> {
    p.enter(depth)?;
    let start = p.pos;
    let effect = full && p.eat(TokenKind::KwEffect);
    // `range` は予約語ではなく、型パラメータの並びの先頭でだけ意味を持つ
    // （`equality`・`key` と同じ扱い。設計書 01-02「Full first-release grammar」）。
    // 型の別名の型パラメータにも範囲パラメータを書けるので、関数の型パラメータでない
    // 並びでも `range` を読む。読まないと、別名の本文が参照する範囲を宣言できない。
    // data・record・外部の型に書けるかは、名前解決が宣言の種類で断る。
    let range = !effect && p.word(text::RANGE_WORD);
    if range {
        p.bump();
    }
    let name = p.expect_name(TokenKind::UpperIdent, text::UPPER_NAME)?;
    let mut kind = if effect {
        TypeParamKind::Effect
    } else {
        TypeParamKind::Value
    };
    if range {
        // `: 種類` は制約ではない。範囲パラメータの種類はこの一箇所でだけ決める。
        p.expect(TokenKind::Colon)?;
        let range_kind = p.expect_name(TokenKind::LowerIdent, text::RANGE_KIND)?;
        let Some(kind) = range_parameter_kind(&range_kind.text) else {
            // 種類の語が三つのどれでもなければ、範囲パラメータとして読めない。
            // 読めないものを値の型パラメータとして残さず、構文の誤りにする。
            p.report(
                DiagBuilder::new(DiagCode::E0201)
                    .arg("expected", text::RANGE_KIND)
                    .arg("found", format!("`{}`", range_kind.text))
                    .primary(range_kind.span)
                    .build(),
            );
            return Ok(());
        };
        out.push(TypeParamDecl {
            id: p.node_id(),
            span: p.span_from(start),
            name,
            kind: TypeParamKind::Range(kind),
            constraints: Vec::new(),
        });
        return Ok(());
    }
    if full && !effect && p.eat(TokenKind::LBracket) {
        let mut arity = 0_u32;
        loop {
            p.expect(TokenKind::Underscore)?;
            arity = arity.saturating_add(1);
            if !p.eat(TokenKind::Comma) {
                break;
            }
        }
        p.expect(TokenKind::RBracket)?;
        kind = TypeParamKind::Ctor { arity };
    }
    let mut constraints = Vec::new();
    if !effect && p.eat(TokenKind::Colon) {
        loop {
            let from = p.pos;
            if !full {
                // 型の宣言の制約は読み捨て、後続の型パラメータと本体を保つ。
                // 範囲パラメータを書ける型の別名では、`[R: path]` を `range` の
                // 書き忘れとして扱い、関数と同じ修正案を添える。data・record・
                // 外部の型には範囲パラメータを書けないので、制約の誤りのままにし、
                // 範囲パラメータを書ける宣言を注記で示す。`range` を足す修正案は、
                // 適用すると E0345 になるので付けない（設計書 02-10「Suggestions」）。
                if p.at(TokenKind::LowerIdent) {
                    let constraint = p.expect_name(TokenKind::LowerIdent, text::CONSTRAINT)?;
                    if range_parameter_kind(&constraint.text).is_none() {
                        report_constraint_not_allowed(p, constraint.span, &constraint.text);
                    } else if alias {
                        report_missing_range_keyword(p, &name, &constraint);
                    } else {
                        report_range_kind_not_allowed(p, &name, &constraint);
                    }
                } else {
                    drop(p.qual_name(true)?);
                    let span = p.span_from(from);
                    let text = p.snippet(span);
                    report_constraint_not_allowed(p, span, &text);
                }
            } else if p.at(TokenKind::LowerIdent) {
                let constraint = p.expect_name(TokenKind::LowerIdent, text::CONSTRAINT)?;
                if matches!(kind, TypeParamKind::Value)
                    && range_parameter_kind(&constraint.text).is_some()
                {
                    if impl_head {
                        report_range_kind_in_impl_head(p, &name, &constraint);
                    } else {
                        report_missing_range_keyword(p, &name, &constraint);
                    }
                } else if let Some(kind) = traits::builtin_constraint(p, &constraint) {
                    constraints.push(ConstraintRef::Builtin {
                        span: constraint.span,
                        kind,
                    });
                }
            } else {
                let path = p.qual_name(true)?;
                constraints.push(ConstraintRef::Class(ClassRef {
                    id: p.node_id(),
                    span: p.span_from(from),
                    path,
                }));
            }
            if !p.eat(TokenKind::Amp) {
                break;
            }
        }
    }
    out.push(TypeParamDecl {
        id: p.node_id(),
        span: p.span_from(start),
        name,
        kind,
        constraints,
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    // 診断の位置と回復後の AST という構文解析の契約を、公開の入口で確かめる。
    // 制約を読めず後続を失う退行は型検査のテストだけでは判別できない（設計書 07-03）。
    // テストの失敗と期待値の比較にだけ panic と添字を使う。
    #![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
    use crate::base::SourceKind;
    use crate::diag::DiagCode;
    use crate::syntax::{
        ast::{
            AliasDecl, Arg, ArgValue, BinOp, Expr, FnDecl, Item, LambdaExpr, RefinedType, ScopeArg,
            ScopeArgKind, Stmt, TypeExpr, TypeParamKind,
        },
        parser::test_support::{codes, parse_source},
    };
    use crate::types::scope;

    /// 別名の右辺の型を、診断のない解析から取り出す。
    fn alias_type(source: &str) -> TypeExpr {
        let (out, lexical) = parse_source(source, SourceKind::User);
        assert!(lexical.is_empty(), "{source}: {lexical:?}");
        assert!(
            out.diagnostics.is_empty(),
            "{source}: {:?}",
            out.diagnostics
        );
        let Item::Alias(alias) = &out.module.decls[0].item else {
            panic!("expected a type alias: {source}")
        };
        alias.ty.clone()
    }

    /// 値引数の宣言を持つ別名を、診断のない解析から取り出す。
    fn alias_decl(source: &str) -> AliasDecl {
        let (out, lexical) = parse_source(source, SourceKind::User);
        assert!(lexical.is_empty(), "{source}: {lexical:?}");
        assert!(
            out.diagnostics.is_empty(),
            "{source}: {:?}",
            out.diagnostics
        );
        let Some(decl) = out.module.decls.first() else {
            panic!("expected a type alias: {source}")
        };
        let Item::Alias(alias) = &decl.item else {
            panic!("expected a type alias: {source}")
        };
        alias.clone()
    }

    /// 名前の型の値引数を取り出す。丸括弧が無い形はここへ来ない。
    fn value_args(ty: &TypeExpr) -> Vec<Arg> {
        let TypeExpr::Named(named) = ty else {
            panic!("expected a named type: {ty:?}")
        };
        let Some(args) = &named.value_args else {
            panic!("expected value arguments: {ty:?}")
        };
        args.clone()
    }

    /// 先頭の関数の宣言を、診断のない解析から取り出す。
    fn function_decl(source: &str) -> FnDecl {
        let (out, lexical) = parse_source(source, SourceKind::User);
        assert!(lexical.is_empty(), "{source}: {lexical:?}");
        assert!(
            out.diagnostics.is_empty(),
            "{source}: {:?}",
            out.diagnostics
        );
        let Some(decl) = out.module.decls.first() else {
            panic!("expected a function: {source}")
        };
        let Item::Fn(function) = &decl.item else {
            panic!("expected a function: {source}")
        };
        function.as_ref().clone()
    }

    /// 先頭の関数の本体の最初の `bind` のラムダを、診断のない解析から取り出す。
    fn first_lambda(source: &str) -> LambdaExpr {
        let function = function_decl(source);
        let Some(body) = &function.body else {
            panic!("expected a function body: {source}")
        };
        let Some(Stmt::Bind(bind)) = body.stmts.first() else {
            panic!("expected a bind statement: {source}")
        };
        let Expr::Lambda(lambda) = &bind.value else {
            panic!("expected a lambda: {source}")
        };
        lambda.as_ref().clone()
    }

    fn refined(ty: &TypeExpr, source: &str) -> RefinedType {
        let TypeExpr::Refined(refined) = ty else {
            panic!("expected a refined type: {source}: {ty:?}")
        };
        refined.clone()
    }

    fn named_path(ty: &TypeExpr) -> Vec<String> {
        let TypeExpr::Named(named) = ty else {
            panic!("expected a named type: {ty:?}")
        };
        named.path.iter().map(|name| name.text.clone()).collect()
    }

    fn expr_name_path(expr: &Expr) -> Vec<String> {
        let Expr::Name(name) = expr else {
            panic!("expected a name: {expr:?}")
        };
        name.path.iter().map(|part| part.text.clone()).collect()
    }

    #[test]
    fn refinement_after_named_type_is_parsed() {
        // 基・束縛名・述語・範囲を、名前の型と型引数を持つ型の両方で確かめる。
        let source = "type Port = Integer{x | 0 < x}\n";
        let ty = alias_type(source);
        let refined_ty = refined(&ty, source);
        assert_eq!(named_path(&refined_ty.base), ["Integer"]);
        assert_eq!(refined_ty.binder.text, "x");
        let Expr::Binary(comparison) = refined_ty.pred.as_ref() else {
            panic!("expected the predicate to be a comparison: {source}")
        };
        assert_eq!(comparison.op, BinOp::Lt);
        assert!(matches!(comparison.lhs.as_ref(), Expr::Lit(_)));
        assert!(matches!(
            comparison.rhs.as_ref(),
            Expr::Name(name) if name.path.last().is_some_and(|n| n.text == "x")
        ));
        let Ok(start) = usize::try_from(refined_ty.span.start.0) else {
            panic!("span start out of range")
        };
        let Ok(end) = usize::try_from(refined_ty.span.end.0) else {
            panic!("span end out of range")
        };
        assert_eq!(source.get(start..end), Some("Integer{x | 0 < x}"));

        let source = "type Length = List[T]{xs | 0 < List.length(xs)}\n";
        let ty = alias_type(source);
        let refined_ty = refined(&ty, source);
        let base = named_path(&refined_ty.base);
        assert_eq!(base, ["List"]);
        let TypeExpr::Named(list) = refined_ty.base.as_ref() else {
            panic!("expected the list type")
        };
        assert_eq!(named_path(&list.args[0]), ["T"]);
        assert_eq!(refined_ty.binder.text, "xs");
        let Expr::Binary(comparison) = refined_ty.pred.as_ref() else {
            panic!("expected the predicate to be a comparison: {source}")
        };
        assert_eq!(comparison.op, BinOp::Lt);
        let Expr::Call(call) = comparison.rhs.as_ref() else {
            panic!("expected a measure call: {source}")
        };
        assert_eq!(expr_name_path(&call.callee), ["List", "length"]);
        let [Arg::Expr(argument)] = call.args.as_slice() else {
            panic!("expected one measure argument: {source}")
        };
        assert!(matches!(
            argument,
            Expr::Name(name) if name.path.last().is_some_and(|n| n.text == "xs")
        ));

        // 述語は `or` を含む式の水準で読み、比較の連なりとして切り落とさない。
        let source = "type Flag = Boolean{b | b = true or b = false}\n";
        let ty = alias_type(source);
        let refined_ty = refined(&ty, source);
        let Expr::Binary(disjunction) = refined_ty.pred.as_ref() else {
            panic!("expected the predicate to be a disjunction: {source}")
        };
        assert_eq!(disjunction.op, BinOp::Or);
    }

    #[test]
    fn refinement_inside_list_and_function_types_is_parsed() {
        // 型引数の中と関数型の引数・結果の位置でも、篩を型として読む。
        let source = "type L = List[Integer{x | 0 <= x}]\n";
        let ty = alias_type(source);
        let TypeExpr::Named(list) = &ty else {
            panic!("expected a list type: {source}")
        };
        let inner = refined(&list.args[0], source);
        assert_eq!(named_path(&inner.base), ["Integer"]);
        assert_eq!(inner.binder.text, "x");

        let source = "type F = function(arg: Integer{x | 0 < x}) -> Integer{y | y < 10}\n";
        let ty = alias_type(source);
        let TypeExpr::Fn(function) = &ty else {
            panic!("expected a function type: {source}")
        };
        assert_eq!(
            function
                .param_names
                .iter()
                .map(|name| name.text.as_str())
                .collect::<Vec<_>>(),
            ["arg"]
        );
        let parameter = refined(&function.params[0], source);
        assert_eq!(named_path(&parameter.base), ["Integer"]);
        assert_eq!(parameter.binder.text, "x");
        let result = refined(&function.ret, source);
        assert_eq!(named_path(&result.base), ["Integer"]);
        assert_eq!(result.binder.text, "y");

        // 括弧で囲んだ型と値引数の後でも、型の終わりは `)` なので篩を読む。
        // 篩の中の改行も読み飛ばされることを、述語を次の行に置いて確かめる。
        let source = "type P = (Integer){x |\n  0 < x\n}\n";
        let ty = alias_type(source);
        let inner = refined(&ty, source);
        assert!(
            matches!(inner.base.as_ref(), TypeExpr::Paren(_)),
            "{source}"
        );
        assert_eq!(inner.binder.text, "x");

        let source = "type B = Bounded(1){i |\n  0 < i\n}\n";
        let ty = alias_type(source);
        let inner = refined(&ty, source);
        let TypeExpr::Named(named) = inner.base.as_ref() else {
            panic!("expected a value-argument type: {source}")
        };
        assert!(named.value_args.is_some(), "{source}");
        assert_eq!(inner.binder.text, "i");
    }

    #[test]
    fn multiline_refinement_is_parsed() {
        // 型の直後の `{` から閉じの `}` までを、括弧の中と同じく改行を読み飛ばす範囲に
        // する。束縛名の直後と述語の途中の改行が式を切り落とさないことを、基・束縛名・
        // 述語の形で確かめる（01-01「Line breaks as separators」、01-06「Types」）。
        let source = "type Window[T](n: Integer) =\n  List[T]{xs |\n    List.length(xs) = n\n    and 0 < n\n  }\n";
        let alias = alias_decl(source);
        assert_eq!(
            alias
                .value_params
                .iter()
                .map(|param| param.name.text.as_str())
                .collect::<Vec<_>>(),
            ["n"],
            "{source}"
        );
        let refined_ty = refined(&alias.ty, source);
        assert_eq!(named_path(&refined_ty.base), ["List"]);
        let TypeExpr::Named(list) = refined_ty.base.as_ref() else {
            panic!("expected the list type: {source}")
        };
        assert_eq!(named_path(&list.args[0]), ["T"]);
        assert_eq!(refined_ty.binder.text, "xs");
        let Expr::Binary(conjunction) = refined_ty.pred.as_ref() else {
            panic!("expected the predicate to be a conjunction: {source}")
        };
        assert_eq!(conjunction.op, BinOp::And);
        let Expr::Binary(left) = conjunction.lhs.as_ref() else {
            panic!("expected the length comparison: {source}")
        };
        assert_eq!(left.op, BinOp::Eq);
        let Expr::Binary(right) = conjunction.rhs.as_ref() else {
            panic!("expected the bound comparison: {source}")
        };
        assert_eq!(right.op, BinOp::Lt);
        // 篩の後ろの宣言は、改行を読み飛ばした範囲の外で今までどおり読める。
        let with_next = format!("{source}function after() -> Unit\n ()\nend function\n");
        let (out, lexical) = parse_source(&with_next, SourceKind::User);
        assert!(lexical.is_empty(), "{with_next}: {lexical:?}");
        assert!(
            out.diagnostics.is_empty(),
            "{with_next}: {:?}",
            out.diagnostics
        );
        assert!(
            out.module
                .decls
                .iter()
                .any(|decl| matches!(&decl.item, Item::Fn(f) if f.name.text == "after")),
            "{with_next}"
        );
    }

    #[test]
    fn brace_after_bind_annotation_keeps_e0212_hint() {
        // 型の直後の `{` でも、ブロックを開こうとした形は篩として読まず、
        // 今の E0212 と「ブロックは end で閉じる」修正案に残す。関数の結果型の直後の形は
        // ゴールデン `c11-braces` が同じ契約を CLI の入口から確かめるので、ここでは
        // bind の型注釈の直後だけを見る。
        let source = "function f() -> Unit\n bind x: Integer {\n ()\nend function\n";
        let (out, lexical) = parse_source(source, SourceKind::User);
        assert!(lexical.is_empty(), "{source}: {lexical:?}");
        let diag = out
            .diagnostics
            .iter()
            .find(|d| d.code == Some(DiagCode::E0212))
            .unwrap_or_else(|| panic!("expected E0212: {source}: {:?}", out.diagnostics));
        let Some(primary) = diag.primary.as_ref() else {
            panic!("E0212 without a position: {source}")
        };
        let span = primary.span;
        let Ok(start) = usize::try_from(span.start.0) else {
            panic!("span start out of range")
        };
        let Ok(end) = usize::try_from(span.end.0) else {
            panic!("span end out of range")
        };
        assert_eq!(source.get(start..end), Some("{"), "{source}");
        assert!(
            diag.helps.iter().any(|help| {
                help.message
                    == "start the block with the keyword of the construct; it ends with `end` and the construct name, such as `end function` or `end if`"
                    && help.edits.is_empty()
            }),
            "{source}: {diag:#?}"
        );
    }

    #[test]
    fn refinement_without_binder_is_a_syntax_error() {
        // 束縛名と区切りの `|` は必ず書く。欠けた形は基の型として捨てず、構文の誤りにする。
        for (ty, message) in [
            (
                "Integer{0 < x}",
                "expected a lowercase name, found an integer literal",
            ),
            ("Integer{x > 0}", "expected `|`, found `>`"),
        ] {
            let source = format!("type Bad = {ty}\nfunction after() -> Unit\n ()\nend function\n");
            let (out, lexical) = parse_source(&source, SourceKind::User);
            assert!(lexical.is_empty(), "{source}: {lexical:?}");
            assert_eq!(
                out.diagnostics
                    .iter()
                    .map(|diag| diag.code)
                    .collect::<Vec<_>>(),
                [Some(DiagCode::E0201)],
                "{source}: {:?}",
                out.diagnostics
            );
            assert_eq!(out.diagnostics[0].message, message, "{source}");
            // 誤りの後の宣言は読み続け、誤った型を基の型として AST に残さない。
            assert!(
                out.module
                    .decls
                    .iter()
                    .any(|decl| matches!(&decl.item, Item::Fn(f) if f.name.text == "after")),
                "{source}"
            );
        }
    }

    #[test]
    fn uses_bracket_repairs_require_a_type_list_and_a_local_closing_bracket() {
        // 型の並びなら括弧が修正になる。宣言の型や閉じ忘れでは編集を付けない。
        for source in [
            "function f(cb: function() -> Unit uses A, List[Integer]) -> Unit\nend function",
            "function f() -> function() -> Unit uses A, List[Integer]\nend function",
            "record R\n cb: function() -> Unit uses A, List[Integer]\nend record",
            "function f() -> Unit\n bind cb: function() -> Unit uses A, List[Integer] <- g\nend function",
            "type F = function(function() -> Unit uses A, List[Integer) -> Unit\ntype G = List[Integer]]",
        ] {
            let (out, _) = parse_source(source, SourceKind::User);
            let diag = out
                .diagnostics
                .iter()
                .find(|d| d.code == Some(DiagCode::E0209))
                .unwrap();
            assert!(
                diag.helps.iter().all(|h| h.edits.is_empty()),
                "{source}: {diag:#?}"
            );
            let span = diag.primary.as_ref().unwrap().span;
            assert!(!source[span.start.0 as usize..span.end.0 as usize].contains('\n'));
        }
    }

    #[test]
    fn declaration_constraints_are_reported_and_left_out_of_the_ast() {
        for source in [
            "data Box[T: equality & Trait.Show, U: key]\n Box(T, U)\nend data\n",
            "record Box[T: equality & Trait.Show, U: key]\n x: T\n y: U\nend record\n",
            "type Box[T: equality & Trait.Show, U: key] = Pair[T, U]\n",
        ] {
            let source = format!("{source}function after() -> Unit\nend function\n");
            let (out, lex) = parse_source(&source, SourceKind::User);
            assert!(lex.is_empty());
            assert_eq!(out.diagnostics.len(), 3, "{:?}", out.diagnostics);
            for (diag, name) in out
                .diagnostics
                .iter()
                .zip(["equality", "Trait.Show", "key"])
            {
                assert_eq!(diag.code, Some(DiagCode::E0425));
                assert_eq!(
                    diag.message,
                    format!("the constraint `{name}` cannot be written here")
                );
                let span = diag.primary.as_ref().unwrap().span;
                assert_eq!(
                    source.get(span.start.0 as usize..span.end.0 as usize),
                    Some(name)
                );
            }
            let params = match &out.module.decls[0].item {
                Item::Data(d) => &d.type_params,
                Item::Record(d) => &d.type_params,
                Item::Alias(d) => &d.type_params,
                Item::Fn(_)
                | Item::Const(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::Impl(_)
                | Item::ExternalType(_)
                | Item::Error(_) => panic!("declaration lost during recovery"),
            };
            assert_eq!(
                params
                    .iter()
                    .map(|p| p.name.text.as_str())
                    .collect::<Vec<_>>(),
                ["T", "U"]
            );
            assert!(params.iter().all(|p| p.constraints.is_empty()));
            assert!(matches!(&out.module.decls[1].item, Item::Fn(f) if f.name.text == "after"));
        }
    }

    #[test]
    fn alias_value_parameters_follow_type_parameters() {
        // 型引数の角括弧の後に値引数の丸括弧を置き、仮引数と同じ形で名前と型を持つ。
        let source = "type Window[T](n: Integer) = List[T]{xs | List.length(xs) = n}\n";
        let alias = alias_decl(source);
        assert_eq!(
            alias
                .type_params
                .iter()
                .map(|param| param.name.text.as_str())
                .collect::<Vec<_>>(),
            ["T"],
            "{source}"
        );
        let [param] = alias.value_params.as_slice() else {
            panic!(
                "expected one value parameter: {source}: {:?}",
                alias.value_params
            )
        };
        assert_eq!(param.name.text, "n", "{source}");
        let Some(ty) = &param.ty else {
            panic!("the value parameter lost its type: {source}")
        };
        assert_eq!(named_path(ty), ["Integer"], "{source}");
        assert!(matches!(alias.ty, TypeExpr::Refined(_)), "{source}");

        // 型引数の無い別名でも、値引数の丸括弧を読む。
        let source = "type Bounded(m: Integer) = Integer{i | 0 <= i and i < m}\n";
        let alias = alias_decl(source);
        assert!(alias.type_params.is_empty(), "{source}");
        let [param] = alias.value_params.as_slice() else {
            panic!(
                "expected one value parameter: {source}: {:?}",
                alias.value_params
            )
        };
        assert_eq!(param.name.text, "m", "{source}");
        let Some(ty) = &param.ty else {
            panic!("the value parameter lost its type: {source}")
        };
        assert_eq!(named_path(ty), ["Integer"], "{source}");

        // 値引数の丸括弧が型引数の角括弧より前の形は、別名として読まず構文の誤りにする。
        let source = "type Reversed(n: Integer)[T] = List[T]\n";
        let (out, lexical) = parse_source(source, SourceKind::User);
        assert!(lexical.is_empty(), "{source}: {lexical:?}");
        assert_eq!(
            codes(&out),
            [DiagCode::E0201],
            "{source}: {:?}",
            out.diagnostics
        );
        assert!(
            !out.module.decls.iter().any(
                |decl| matches!(&decl.item, Item::Alias(alias) if alias.name.text == "Reversed")
            ),
            "{source}: the wrong order was accepted"
        );
    }

    #[test]
    fn value_arguments_use_call_rules() {
        // 一引数の位置指定。
        let source = "type A = Bounded(List.length(xs))\n";
        let args = value_args(&alias_type(source));
        let [Arg::Expr(argument)] = args.as_slice() else {
            panic!("expected one positional value argument: {source}: {args:?}")
        };
        let Expr::Call(call) = argument else {
            panic!("expected a call in the value argument: {source}")
        };
        assert_eq!(expr_name_path(&call.callee), ["List", "length"], "{source}");

        // 一引数の名前付き。
        let source = "type A = Bounded(n: 3)\n";
        let args = value_args(&alias_type(source));
        let [Arg::Named(named)] = args.as_slice() else {
            panic!("expected one named value argument: {source}: {args:?}")
        };
        assert_eq!(named.name.text, "n", "{source}");
        assert!(matches!(named.value, ArgValue::Expr(_)), "{source}");

        // 二引数の名前付き。
        let source = "type A = Between(low: 0, high: n)\n";
        let args = value_args(&alias_type(source));
        let [Arg::Named(low), Arg::Named(high)] = args.as_slice() else {
            panic!("expected two named value arguments: {source}: {args:?}")
        };
        assert_eq!(
            (low.name.text.as_str(), high.name.text.as_str()),
            ("low", "high")
        );

        // 丸括弧が無ければ値引数の適用は無い。
        for source in ["type A = List[Integer]\n", "type A = Bounded\n"] {
            let ty = alias_type(source);
            let TypeExpr::Named(named) = &ty else {
                panic!("expected a named type: {source}")
            };
            assert!(named.value_args.is_none(), "{source}: {named:?}");
        }

        // 二引数の位置指定・位置指定と名前指定の混在・`_` は、呼び出しと同じ符号の誤りにする。
        for (source, code) in [
            ("type A = Between(0, n)\n", DiagCode::E0449),
            ("type A = Between(0, high: n)\n", DiagCode::E0450),
            ("type A = Bounded(_)\n", DiagCode::E0204),
            ("type A = Between(low: _, high: n)\n", DiagCode::E0204),
        ] {
            let (out, lexical) = parse_source(source, SourceKind::User);
            assert!(lexical.is_empty(), "{source}: {lexical:?}");
            assert_eq!(codes(&out), [code], "{source}: {:?}", out.diagnostics);
        }

        // 値引数を型の中の位置で読んでも、関数型の引数の並びと括弧の型を取らない。
        let source = "type F = function(value: Bounded(3)) -> Window[Integer](3)\n";
        let ty = alias_type(source);
        let TypeExpr::Fn(function) = &ty else {
            panic!("expected a function type: {source}")
        };
        let parameter_args = value_args(&function.params[0]);
        let [Arg::Expr(three)] = parameter_args.as_slice() else {
            panic!("expected one value argument in the parameter: {source}")
        };
        assert!(matches!(three, Expr::Lit(_)), "{source}");
        let result_args = value_args(&function.ret);
        let [Arg::Expr(three)] = result_args.as_slice() else {
            panic!("expected one value argument in the result: {source}")
        };
        assert!(matches!(three, Expr::Lit(_)), "{source}");
        let source = "type P = (Bounded(3))\n";
        let ty = alias_type(source);
        let TypeExpr::Paren(paren) = &ty else {
            panic!("expected a parenthesized type: {source}")
        };
        assert_eq!(value_args(&paren.inner).len(), 1, "{source}");

        // 括弧で囲んだ型の直後の丸括弧は、値引数の適用として読まない（値引数の適用は型名の直後に限る）。
        let source = "type Bad = (Bounded)(3)\n";
        let (out, lexical) = parse_source(source, SourceKind::User);
        assert!(lexical.is_empty(), "{source}: {lexical:?}");
        assert!(!out.diagnostics.is_empty(), "{source}: {out:?}");

        // 関数の宣言の結果型は、本体が次の行から始まるので、直後の `(` を値引数の適用として読む。
        let source = "function f(n: Integer) -> Bounded(n)\n  return 0\nend function\n";
        let function = function_decl(source);
        let args = value_args(&function.ret);
        let [Arg::Expr(Expr::Name(name))] = args.as_slice() else {
            panic!("expected one positional value argument in the result: {source}: {args:?}")
        };
        assert_eq!(
            name.path.last().map(|part| part.text.as_str()),
            Some("n"),
            "{source}"
        );

        // 外部の関数の宣言も本体を持たないので、結果型の値引数を同じく読む。
        let source =
            "@external(\"wasm\", \"x.wasm\", \"f\")\nfunction f(n: Integer) -> Bounded(n)\n";
        let function = function_decl(source);
        assert!(function.body.is_none(), "{source}: expected no body");
        assert_eq!(value_args(&function.ret).len(), 1, "{source}");

        // ラムダの結果型は、短い本体の `(` と衝突するので値引数を読まない。
        let source = "function g(x: Integer) -> Unit\n  bind f <- lambda() -> Integer (x)\n  f()\nend function\n";
        let lambda = first_lambda(source);
        let Some(ret) = &lambda.ret else {
            panic!("expected a lambda result type: {source}")
        };
        let TypeExpr::Named(integer) = ret else {
            panic!("expected the lambda result type `Integer`: {source}")
        };
        assert!(integer.value_args.is_none(), "{source}: {integer:?}");
        assert!(!lambda.body.stmts.is_empty(), "{source}: the body was lost");

        // ラムダの結果型でも、括弧で囲めば中の型が値引数を読む。
        let source = "function g(n: Integer) -> Unit\n  bind f <- lambda() -> (Bounded(n)) return 0\n  f()\nend function\n";
        let lambda = first_lambda(source);
        let Some(ret) = &lambda.ret else {
            panic!("expected a lambda result type: {source}")
        };
        let TypeExpr::Paren(paren) = ret else {
            panic!("expected a parenthesized lambda result type: {source}")
        };
        assert_eq!(value_args(&paren.inner).len(), 1, "{source}");

        // ラムダの結果型の後の `()` は、今までどおり短い本体として読む。
        let source = "function g() -> Unit\n  bind f <- lambda() -> Unit ()\n  f()\nend function\n";
        let lambda = first_lambda(source);
        let Some(ret) = &lambda.ret else {
            panic!("expected a lambda result type: {source}")
        };
        let TypeExpr::Named(unit) = ret else {
            panic!("expected the lambda result type `Unit`: {source}")
        };
        assert!(unit.value_args.is_none(), "{source}: {unit:?}");
        assert!(!lambda.body.stmts.is_empty(), "{source}: the body was lost");
    }

    #[test]
    fn range_parameter_mixes_with_closed_atom_in_brackets() {
        // 範囲パラメータの名前と閉じた原子を一つの角括弧に並べた形を、範囲の角括弧として読む。
        // 型引数の並びとして読むと、2 番目の文字列で構文の誤りになる。
        let source = "function read[range R: path]() -> Unit uses File.Read[R, \"/tmp/**\"]\n  ()\nend function\n";
        let function = function_decl(source);
        let Some(uses) = function.uses.as_ref() else {
            panic!("expected uses: {source}")
        };
        // 効果は原子ごとに展開する。名前だけの効果と、閉じた原子だけの効果に分かれ、
        // どちらも元の群の要素を `items` に持つ。
        let [name_effect, closed_effect] = uses.effects.as_slice() else {
            panic!("expected two effects: {source}")
        };
        let Some(name_scope) = name_effect.scope.as_deref() else {
            panic!("expected scope arguments: {source}")
        };
        assert_eq!(name_scope.items.len(), 2, "{source}");
        assert!(
            matches!(
                name_scope.selected(),
                [ScopeArg {
                    kind: ScopeArgKind::Name { name, .. },
                    ..
                }] if name == "R"
            ),
            "{source}: {:?}",
            name_scope.items
        );
        let Some(closed_scope) = closed_effect.scope.as_deref() else {
            panic!("expected scope arguments: {source}")
        };
        assert_eq!(closed_scope.items.len(), 2, "{source}");
        assert!(
            matches!(
                closed_scope.selected(),
                [ScopeArg {
                    kind: ScopeArgKind::String(value),
                    ..
                }] if value == "/tmp/**"
            ),
            "{source}: {:?}",
            closed_scope.items
        );

        // 範囲付きの値型の添字でも、名前と閉じた原子の混在を同じように読む。
        let source = "function read[range R: path](path: Scope.PathIn[R, \"/data/**\"]) -> Unit\n  ()\nend function\n";
        let function = function_decl(source);
        let Some(ty) = &function.params[0].ty else {
            panic!("expected a parameter type: {source}")
        };
        let TypeExpr::Named(path_in) = ty else {
            panic!("expected Scope.PathIn: {source}: {ty:?}")
        };
        let Some(scope) = path_in.scope.as_deref() else {
            panic!("expected scope arguments: {source}")
        };
        let [name, closed] = scope.items.as_ref() else {
            panic!("expected two scope arguments: {source}: {:?}", scope.items)
        };
        assert!(
            matches!(
                &name.kind,
                ScopeArgKind::Name { name, .. } if name == "R"
            ),
            "{source}: {:?}",
            name.kind
        );
        assert!(
            matches!(
                &closed.kind,
                ScopeArgKind::String(value) if value == "/data/**"
            ),
            "{source}: {:?}",
            closed.kind
        );
    }

    #[test]
    fn range_parameter_declares_its_kind() {
        // `range R: 種類` を関数の型パラメータの並びで読み、種類を型に持つ。種類は path・host・endpoint の三つである。
        for (word, kind) in [
            ("path", scope::Kind::Path),
            ("host", scope::Kind::Host),
            ("endpoint", scope::Kind::Endpoint),
        ] {
            let source = format!(
                "function read[range R: {word}](value: Scope.PathIn[R]) -> Unit\n()\nend function\n"
            );
            let function = function_decl(&source);
            let [param] = function.type_params.as_slice() else {
                panic!(
                    "expected one range parameter: {source}: {:?}",
                    function.type_params
                )
            };
            assert_eq!(param.name.text, "R", "{source}");
            assert_eq!(param.kind, TypeParamKind::Range(kind), "{source}");
            assert!(param.constraints.is_empty(), "{source}");
        }

        // 型の別名の型パラメータにも範囲パラメータを書ける。
        for (word, kind) in [
            ("path", scope::Kind::Path),
            ("host", scope::Kind::Host),
            ("endpoint", scope::Kind::Endpoint),
        ] {
            let source = format!("type MyRange[range R: {word}] = Scope.PathIn[R]\n");
            let alias = alias_decl(&source);
            let [param] = alias.type_params.as_slice() else {
                panic!(
                    "expected one range parameter: {source}: {:?}",
                    alias.type_params
                )
            };
            assert_eq!(param.name.text, "R", "{source}");
            assert_eq!(param.kind, TypeParamKind::Range(kind), "{source}");
        }

        // 種類の語が三つのどれでもなければ、範囲パラメータとして読めない。
        // 値の型パラメータとして残して受理する経路は作らない。
        let source = "function bad[range R: integer]() -> Unit\n()\nend function\n";
        let (out, lexical) = parse_source(source, SourceKind::User);
        assert!(lexical.is_empty(), "{source}: {lexical:?}");
        assert_eq!(
            codes(&out),
            [DiagCode::E0201],
            "{source}: {:?}",
            out.diagnostics
        );
        assert_eq!(
            out.diagnostics[0].message, "expected `path`, `host`, or `endpoint`, found `integer`",
            "{source}"
        );
        let Item::Fn(function) = &out.module.decls[0].item else {
            panic!("expected the function after the wrong kind: {source}")
        };
        assert!(function.type_params.is_empty(), "{source}");
    }

    #[test]
    fn missing_range_keyword_gets_a_fix() {
        // `range` を書き忘れた `[R: path]` は未知の制約として読まれる。関数と、範囲
        // パラメータを書ける型の別名の両方で、既存の E0222 に範囲パラメータの書き方の
        // 修正案を添える。
        for word in ["path", "host", "endpoint"] {
            for source in [
                format!("function read[R: {word}]() -> Unit\n()\nend function\n"),
                format!("type Read[R: {word}] = List[Integer]\n"),
            ] {
                let (out, lexical) = parse_source(&source, SourceKind::User);
                assert!(lexical.is_empty(), "{source}: {lexical:?}");
                assert_eq!(
                    codes(&out),
                    [DiagCode::E0222],
                    "{source}: {:?}",
                    out.diagnostics
                );
                let diagnostic = &out.diagnostics[0];
                assert_eq!(
                    diagnostic.message,
                    format!("`{word}` is not a built-in constraint"),
                    "{source}"
                );
                let help = diagnostic
                    .helps
                    .iter()
                    .find(|help| help.message.starts_with("write `range R: "))
                    .unwrap_or_else(|| {
                        panic!("expected the range hint: {source}: {diagnostic:#?}")
                    });
                assert_eq!(
                    help.message,
                    format!("write `range R: {word}`; a range parameter is declared with `range`"),
                    "{source}"
                );
                let [edit] = help.edits.as_slice() else {
                    panic!("expected one edit: {source}: {help:#?}")
                };
                assert_eq!(edit.replacement, "range R", "{source}");
                let start = usize::try_from(edit.span.start.0).unwrap();
                let end = usize::try_from(edit.span.end.0).unwrap();
                assert_eq!(source.get(start..end), Some("R"), "{source}");
                // 修正を当てた形は、範囲パラメータとして診断なく読める。
                let mut fixed = source.clone();
                fixed.replace_range(start..end, &edit.replacement);
                let (fixed_out, fixed_lexical) = parse_source(&fixed, SourceKind::User);
                assert!(fixed_lexical.is_empty(), "{fixed}: {fixed_lexical:?}");
                assert!(
                    fixed_out.diagnostics.is_empty(),
                    "{fixed}: {:?}",
                    fixed_out.diagnostics
                );
            }
        }
    }

    #[test]
    fn missing_range_keyword_on_a_type_declaration_points_to_range_declarations() {
        // data・record は範囲パラメータを持てない。`range` を足す修正案は E0345 に
        // なるので付けず、範囲パラメータの種類の語であることと、書ける宣言を示す。
        for source in [
            "data Box[R: path]\n  Box(Integer)\nend data\n",
            "record Box[R: path]\n  value: Integer\nend record\n",
        ] {
            let (out, lexical) = parse_source(source, SourceKind::User);
            assert!(lexical.is_empty(), "{source}: {lexical:?}");
            assert_eq!(
                codes(&out),
                [DiagCode::E0425],
                "{source}: {:?}",
                out.diagnostics
            );
            let diagnostic = &out.diagnostics[0];
            assert_eq!(
                diagnostic.message, "the constraint `path` cannot be written here",
                "{source}"
            );
            assert_eq!(
                diagnostic.notes,
                [
                    "`path` is a range parameter kind, but this declaration cannot take range parameters; only functions, type aliases, methods, and effect operations take them"
                ],
                "{source}"
            );
            let [help] = diagnostic.helps.as_slice() else {
                panic!("expected one help: {source}: {diagnostic:#?}")
            };
            assert_eq!(
                help.message,
                "declare `range R: path` on a function or type alias that uses this type",
                "{source}"
            );
            assert!(help.edits.is_empty(), "{source}: {help:#?}");
        }
    }

    #[test]
    fn invalid_effect_group_stays_one_effect() {
        // 範囲引数として読めない要素を含む群は、原子に分けず一つの効果として残す。
        // 分けると、形の誤った群の診断が誤った要素の数だけ増える。
        let source = "import Benitoite.Unofficial.Network.Http\nfunction request() -> Unit uses Http.Connect[\"a.example\", 443, foo, 123, bar]\n  ()\nend function\n";
        let function = function_decl(source);
        let uses = function.uses.as_ref().unwrap();
        let [effect] = uses.effects.as_slice() else {
            panic!("expected one effect: {:?}", uses.effects);
        };
        let scope = effect.scope.as_deref().unwrap();
        assert_eq!(scope.items.len(), 5, "{:?}", scope.items);
        assert_eq!(scope.selected().len(), 5, "{:?}", scope.items);

        // 文字列とポートだけの群は、今までどおり原子に分ける。endpoint の組の後に
        // 文字列だけが残る形は、二つ目の原子が名前解決で一つの誤りになる。
        let source = "import Benitoite.Unofficial.Network.Http\nfunction request() -> Unit uses Http.Connect[\"a.example\", 443, \"b.example\"]\n  ()\nend function\n";
        let function = function_decl(source);
        let uses = function.uses.as_ref().unwrap();
        let [first, second] = uses.effects.as_slice() else {
            panic!("expected two effects: {:?}", uses.effects);
        };
        for (effect, expected) in [(first, 0..2), (second, 2..3)] {
            let scope = effect.scope.as_deref().unwrap();
            assert_eq!(scope.element, expected, "{:?}", scope.items);
            assert_eq!(scope.items.len(), 3, "{:?}", scope.items);
        }
    }
}

#[cfg(test)]
mod named_type_tests {
    // テストの失敗は panic で表す（AGENTS.md「`#[allow]` を書いてよい箇所」）。
    #![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
    use super::*;
    use crate::base::{FileId, IdGen, SourceKind};
    use crate::syntax::{lexer::lex, newline::resolve_newlines};

    fn prepared_type(source: &str) -> (Box<TypeExpr>, Vec<crate::diag::Diagnostic>) {
        let lexed = lex(FileId(0), source.as_bytes());
        assert!(lexed.diagnostics.is_empty());
        let mut p = Parser::new(
            FileId(0),
            SourceKind::User,
            source.as_bytes(),
            resolve_newlines(lexed.tokens),
            &[],
            IdGen::new(),
        );
        let ty = parse_type_in(&mut p, 0, false, true).unwrap();
        assert!(p.at(TokenKind::Eof), "{source}: {:?}", p.diagnostics);
        (ty, p.diagnostics)
    }

    fn check_names(ty: &TypeExpr, expected: &[&str], source: &str) {
        let TypeExpr::Fn(f) = ty else {
            panic!("function type")
        };
        assert_eq!(
            f.param_names
                .iter()
                .map(|n| &n.text)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            f.params.len()
        );
        assert_eq!(f.param_names.len(), f.params.len());
        assert_eq!(
            f.param_names
                .iter()
                .map(|n| n.text.as_str())
                .collect::<Vec<_>>(),
            expected
        );
        for (name, ty) in f.param_names.iter().zip(&f.params) {
            assert_eq!(
                &source[name.span.start.0 as usize..name.span.end.0 as usize],
                name.text
            );
            assert!(name.span.end.0 <= ty.span().start.0);
        }
    }

    #[test]
    fn function_types_keep_names_and_nested_types() {
        for (source, expected) in [
            ("function() -> Unit", vec![]),
            (
                "function(arg1: Integer, arg2: String) -> Unit",
                vec!["arg1", "arg2"],
            ),
            ("function() -> Unit", vec![]),
            ("function(value: Integer) -> Unit", vec!["value"]),
            (
                "function(left: Integer, right: String) -> Unit",
                vec!["left", "right"],
            ),
            (
                "function(cb: List[(function(item: Integer) -> Integer uses E)]) -> function(result: String) -> Unit",
                vec!["cb"],
            ),
        ] {
            let (ty, diagnostics) = prepared_type(source);
            assert!(diagnostics.is_empty(), "{source}: {diagnostics:?}");
            check_names(&ty, &expected, source);
            if source.contains("cb:") {
                let TypeExpr::Fn(f) = ty.as_ref() else {
                    panic!("function")
                };
                let TypeExpr::Named(list) = &f.params[0] else {
                    panic!("list")
                };
                let TypeExpr::Paren(paren) = &list.args[0] else {
                    panic!("paren")
                };
                check_names(&paren.inner, &["item"], source);
                check_names(&f.ret, &["result"], source);
            }
        }
    }

    #[test]
    fn prepared_named_function_type_formats_from_each_label() {
        use crate::cli::tools::formatter::{print, roles};
        let source = "type F = function(\n cb : function(\n item : Integer\n ) -> Integer,\n value : String\n) -> Unit\n";
        let skeleton = source;
        let (mut out, lexical) =
            super::super::test_support::parse_source(skeleton, SourceKind::User);
        assert!(lexical.is_empty());
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        let lexed = lex(FileId(0), source.as_bytes());
        let mut p = Parser::new(
            FileId(0),
            SourceKind::User,
            source.as_bytes(),
            resolve_newlines(lexed.tokens.clone()),
            &[],
            IdGen::new(),
        );
        p.pos = p
            .tokens
            .iter()
            .position(|t| t.kind == TokenKind::KwFunction)
            .unwrap();
        let ty = parse_type_in(&mut p, 0, false, true).unwrap();
        assert!(p.diagnostics.is_empty(), "{:?}", p.diagnostics);
        let Item::Alias(a) = &mut out.module.decls[0].item else {
            panic!("alias")
        };
        a.ty = *ty;
        let roles = roles::build_roles(&out.module, &lexed.tokens, source.as_bytes());
        let bytes = print::print(&print::PrintInput {
            text: source.as_bytes(),
            tokens: &lexed.tokens,
            comments: &lexed.comments,
            roles: &roles,
        });
        assert_eq!(
            String::from_utf8(bytes).unwrap(),
            "type F = function(\n  cb: function(\n    item: Integer\n  ) -> Integer,\n  value: String\n) -> Unit\n"
        );
    }

    #[test]
    fn ordinary_input_accepts_named_function_types() {
        let (out, lexical) = super::super::test_support::parse_source(
            "type F = function(value: Integer) -> Unit",
            SourceKind::User,
        );
        assert!(lexical.is_empty());
        assert_eq!(super::super::test_support::codes(&out), []);
        let Item::Alias(alias) = &out.module.decls[0].item else {
            panic!("expected alias")
        };
        check_names(
            &alias.ty,
            &["value"],
            "type F = function(value: Integer) -> Unit",
        );
    }
}

#[cfg(test)]
mod final_type_tests {
    // テストの失敗は panic で表す（AGENTS.md「`#[allow]` を書いてよい箇所」）。
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::base::SourceKind;
    use crate::syntax::parser::test_support::parse_source;

    #[test]
    fn unnamed_function_types_report_the_parameter_without_inventing_names() {
        for (ty, parameter) in [
            ("function(Integer) -> Unit", "Integer"),
            ("function(Integer, Integer) -> Unit", "Integer"),
            (
                "function(value: Integer, String, Integer) -> Unit",
                "String",
            ),
            ("function(value: Integer, String) -> Unit", "String"),
            (
                "function(callback: function(Integer) -> Unit) -> Unit",
                "Integer",
            ),
        ] {
            let source = format!("type Bad = {ty}\nfunction after() -> Unit\nend function");
            let (out, lexical) = parse_source(&source, SourceKind::User);
            assert!(lexical.is_empty());
            let diagnostics = &out.diagnostics;
            assert_eq!(
                diagnostics.iter().map(|d| d.code).collect::<Vec<_>>(),
                [Some(DiagCode::E0257)],
                "{source}: {diagnostics:?}"
            );
            let span = diagnostics.first().unwrap().primary.as_ref().unwrap().span;
            assert_eq!(
                source.get(span.start.0 as usize..span.end.0 as usize),
                Some(parameter)
            );
            assert_eq!(
                diagnostics.first().unwrap().helps.first().unwrap().message,
                "write `function(name: Type) -> Result`"
            );
            assert!(
                diagnostics
                    .first()
                    .unwrap()
                    .helps
                    .iter()
                    .all(|h| h.edits.is_empty())
            );
            assert!(
                out.module
                    .decls
                    .iter()
                    .any(|d| matches!(&d.item, Item::Fn(f) if f.name.text == "after"))
            );
        }
    }
}
