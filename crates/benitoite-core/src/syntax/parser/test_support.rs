//! 構文解析のテストの準備（設計書 07-03「Test design principles」の持ち主の境界）。
use super::{ParseOutput, parse};
#[cfg(test)]
use crate::base::BytePos;
use crate::base::{FileId, IdGen, SourceKind};
#[cfg(test)]
use crate::diag::DiagCode;
use crate::diag::Diagnostic;
use crate::syntax::{lexer::lex, newline::resolve_newlines};
/// 本物の字句解析・改行判定・構文解析をつなぎ、両段の診断を別に返す。
pub(crate) fn parse_source(src: &str, kind: SourceKind) -> (ParseOutput, Vec<Diagnostic>) {
    let lexed = lex(FileId(0), src.as_bytes());
    let tokens = resolve_newlines(lexed.tokens);
    (
        parse(
            FileId(0),
            kind,
            src.as_bytes(),
            tokens,
            lexed.comments,
            lexed.pending,
            &mut IdGen::new(),
        ),
        lexed.diagnostics,
    )
}
/// 構文解析の診断のコードを順に返す。
#[cfg(test)]
pub(crate) fn codes(output: &ParseOutput) -> Vec<DiagCode> {
    output.diagnostics.iter().filter_map(|d| d.code).collect()
}
/// ソースの中の最初の文字列のバイトの位置。
#[cfg(test)]
pub(crate) fn position(src: &str, needle: &str) -> Option<BytePos> {
    src.find(needle)
        .and_then(|n| u32::try_from(n).ok())
        .map(BytePos)
}

/// 宣言か完全な関数に続けた宣言が、誤りからの回復の後も AST に残ることを確かめる。
#[cfg(test)]
pub(crate) fn assert_recovers(src: &str, expected: &[DiagCode]) {
    let src = format!("{src}\nfunction after() -> Unit\n()\nend function");
    let (output, lexical) = parse_source(&src, SourceKind::User);
    assert!(lexical.is_empty(), "{src}: {lexical:?}");
    assert_eq!(codes(&output), expected, "{src}: {:?}", output.diagnostics);
    assert!(matches!(output.module.decls.last().map(|d| &d.item),
        Some(crate::syntax::ast::Item::Fn(f)) if f.name.text == "after"));
}

/// 名前付き引数の整形試験で使う、解析補助を通した構文木を作る。
#[allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
#[doc(hidden)]
pub fn prepare_named_arguments_module(source: &str) -> crate::syntax::ast::Module {
    use super::{CommaList, Parser, comma_list, exprs::parse_named_arg, text};
    use crate::syntax::ast::{Arg, Expr, Item, Stmt};
    use crate::syntax::token::TokenKind;
    let skeleton = source
        .replace("item :", "      ")
        .replace("hole :", "      ");
    let (mut out, lexical) = parse_source(&skeleton, SourceKind::User);
    assert!(lexical.is_empty());
    assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
    let lexed = lex(FileId(0), source.as_bytes());
    assert!(lexed.diagnostics.is_empty(), "{:?}", lexed.diagnostics);
    let mut p = Parser::new(
        FileId(0),
        SourceKind::User,
        source.as_bytes(),
        resolve_newlines(lexed.tokens),
        &[],
        IdGen::new(),
    );
    p.pos = p
        .tokens
        .iter()
        .position(|t| p.snippet(t.span) == "item")
        .unwrap();
    let args = comma_list(
        &mut p,
        0,
        CommaList {
            close: TokenKind::RParen,
            element: text::EXPRESSION,
            separator: text::COMMA_OR_RPAREN,
            allow_empty: true,
            indexed: true,
        },
        |p, d, args| {
            args.push(Arg::Named(parse_named_arg(p, d)?));
            Ok(())
        },
        |args, error| args.push(Arg::Expr(Expr::Error(error))),
    )
    .unwrap();
    assert!(p.diagnostics.is_empty(), "{:?}", p.diagnostics);
    let Item::Fn(f) = &mut out.module.decls[0].item else {
        panic!("function")
    };
    let Stmt::Expr(Expr::Call(c)) = &mut f.body.as_mut().unwrap().stmts[0] else {
        panic!("call")
    };
    c.args = args;
    out.module
}

/// 名前付き関数型の整形試験で使う、解析補助を通した構文木を作る。
#[allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
#[doc(hidden)]
pub fn prepare_named_function_type_module(source: &str) -> crate::syntax::ast::Module {
    use super::{Parser, types::parse_type_in};
    use crate::syntax::ast::Item;
    use crate::syntax::token::TokenKind;
    let (mut out, lexical) = parse_source(source, SourceKind::User);
    assert!(lexical.is_empty());
    assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
    let lexed = lex(FileId(0), source.as_bytes());
    let mut p = Parser::new(
        FileId(0),
        SourceKind::User,
        source.as_bytes(),
        resolve_newlines(lexed.tokens),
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
    out.module
}
