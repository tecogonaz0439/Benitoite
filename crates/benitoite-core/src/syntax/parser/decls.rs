//! プログラムと基本の宣言（設計書 01-02「Programs and declarations」、02-03「Parsing strategy」）。
use super::{
    CommaList, PResult, Parser, Recovery, child, comma_list, effects, exprs, foreign, header,
    is_decl_start, items, text, traits, types,
};
use crate::base::Span;
use crate::diag::{DiagBuilder, DiagCode, Edit};
use crate::syntax::{ast::*, token::TokenKind};

pub(super) fn parse_module(p: &mut Parser) -> Module {
    let start = p.pos;
    let mut imports = Vec::new();
    let mut decls = Vec::new();
    let mut file_uses = None;
    let mut first_file_uses = None;
    let mut first_decl = None;
    let doc = p.docs.module_doc(&mut p.diagnostics);
    p.skip_newlines();
    let header = header::parse_header(p);
    let mut first_item = None;
    while !p.at(TokenKind::Eof) && !p.aborted {
        let from = p.pos;
        let mut read_file_uses = false;
        let saved = p.ctx;
        let open = p.blocks.len();
        if header::header_ahead(p) {
            header::report_late(p, first_item);
            header::parse_one_recover(p);
        } else if p.at(TokenKind::KwImport) {
            first_item.get_or_insert(p.peek().span);
            if let Ok(import) = items::parse_import(p, first_decl.or(first_file_uses), 1) {
                imports.push(import);
            }
        } else if p.at(TokenKind::KwUses) {
            read_file_uses = true;
            first_item.get_or_insert(p.peek().span);
            let misplaced = first_file_uses.is_some() || first_decl.is_some();
            if misplaced {
                let mut diagnostic = DiagBuilder::new(DiagCode::E0261)
                    .primary(p.peek().span)
                    .note("position");
                if decls.last().is_some_and(
                    |decl: &TopDecl| matches!(&decl.item, Item::Fn(f) if f.body.is_none()),
                ) {
                    diagnostic = diagnostic.note("function_line");
                }
                p.report(diagnostic.build());
            }
            first_file_uses.get_or_insert(p.peek().span);
            let uses = types::parse_file_uses(p);
            if !misplaced {
                file_uses = uses;
            }
        } else {
            first_item.get_or_insert(p.peek().span);
            first_decl.get_or_insert(p.peek().span);
            let doc = p.docs.take_for(p.peek().span, &mut p.diagnostics);
            let attrs = items::parse_attributes(p);
            let (public, package) = items::parse_public(p);
            let result = parse_item(p, &attrs, 1);
            let item = match result {
                Ok(item) => item,
                Err(_) => {
                    p.recover(from, Recovery::TopLevel);
                    p.blocks.truncate(open);
                    Item::Error(p.error_node_from(from))
                }
            };
            let decl = TopDecl {
                span: p.span_from(from),
                doc,
                attrs,
                public,
                package,
                item,
            };
            items::check_decl_header(p, &decl);
            decls.push(decl);
        }
        p.ctx = saved;
        if p.aborted {
            break;
        }
        if p.pos == from {
            p.advance();
        }
        if !p.at(TokenKind::Newline)
            && !p.symbol(";")
            && !p.at(TokenKind::Eof)
            && !p.at_line_start()
            && !(read_file_uses && p.after_physical_newline())
        {
            p.unexpected(text::NEWLINE_OR_END);
            p.recover(p.pos, Recovery::TopLevel);
        }
        p.skip_newlines();
    }
    Module {
        id: p.node_id(),
        span: p.span_from(start),
        file: p.file,
        doc,
        header,
        imports,
        file_uses,
        decls,
    }
}
fn parse_item(p: &mut Parser, attrs: &[Attribute], depth: u32) -> PResult<Item> {
    match p.peek_kind() {
        TokenKind::KwFunction => Ok(Item::Fn(Box::new(parse_function(
            p,
            depth,
            items::body_rule(attrs, p.kind),
            attrs,
            items::FunctionSite::TopLevel,
        )?))),
        TokenKind::KwData => parse_data(p, depth, false),
        TokenKind::KwType
            if attrs.iter().any(|a| a.name.text == "external") && external_type_ahead(p) =>
        {
            parse_external_type(p, depth)
        }
        TokenKind::KwType if !alias_ahead(p) => parse_data(p, depth, true),
        TokenKind::KwType => items::parse_alias_decl(p, depth),
        TokenKind::KwRecord => items::parse_record_decl(p, depth),
        TokenKind::KwConst => items::parse_const_decl(p, depth),
        TokenKind::KwTrait => traits::parse_trait_decl(p, depth),
        TokenKind::KwImplement => traits::parse_impl_decl(p, depth),
        TokenKind::KwEffect => effects::parse_effect_decl(p, depth),
        TokenKind::LowerIdent
        | TokenKind::UpperIdent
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
        | TokenKind::KwDie
        | TokenKind::KwDiv
        | TokenKind::KwDo
        | TokenKind::KwElse
        | TokenKind::KwEnd
        | TokenKind::KwFalse
        | TokenKind::KwHandle
        | TokenKind::KwIf
        | TokenKind::KwImport
        | TokenKind::KwLambda
        | TokenKind::KwBlock
        | TokenKind::KwLazy
        | TokenKind::KwMatch
        | TokenKind::KwMod
        | TokenKind::KwNot
        | TokenKind::KwOr
        | TokenKind::KwPublic
        | TokenKind::KwRefinement
        | TokenKind::KwResume
        | TokenKind::KwReturn
        | TokenKind::KwShadow
        | TokenKind::KwThen
        | TokenKind::KwTrue
        | TokenKind::KwTry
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
        | TokenKind::LParen
        | TokenKind::RParen
        | TokenKind::LBracket
        | TokenKind::RBracket
        | TokenKind::Underscore
        | TokenKind::LineBreak
        | TokenKind::Newline
        | TokenKind::Error
        | TokenKind::BadSymbol
        | TokenKind::Eof => {
            if let Some(result) = items::try_foreign_decl_start(p, depth) {
                return result;
            }
            if p.word("fn") {
                let start = p.pos;
                let key = if p.peek_nth_kind(1) == TokenKind::LParen {
                    "lambda"
                } else {
                    "function"
                };
                foreign::fn_form(p, key);
                return Ok(Item::Error(p.error_node_from(start)));
            }
            Err(p.unexpected(text::DECLARATION))
        }
    }
}
fn parse_external_type(p: &mut Parser, depth: u32) -> PResult<Item> {
    p.enter(depth)?;
    let start = p.pos;
    p.expect(TokenKind::KwType)?;
    let name = p.expect_name(TokenKind::UpperIdent, text::UPPER_NAME)?;
    let type_params = types::parse_type_params(p, depth, false)?;
    Ok(Item::ExternalType(ExternalTypeDecl {
        id: p.node_id(),
        span: p.span_from(start),
        name,
        type_params,
    }))
}
fn external_type_ahead(p: &Parser) -> bool {
    if p.peek_nth_kind(1) != TokenKind::UpperIdent {
        return false;
    }
    let mut index = p.pos.saturating_add(2);
    if p.tokens
        .get(index)
        .is_some_and(|t| t.kind == TokenKind::LBracket)
    {
        let mut nested = 0_u32;
        while let Some(t) = p.tokens.get(index) {
            if t.kind == TokenKind::LBracket {
                nested = nested.saturating_add(1);
            }
            if t.kind == TokenKind::RBracket {
                nested = nested.saturating_sub(1);
            }
            index = index.saturating_add(1);
            if nested == 0 {
                break;
            }
        }
    }
    p.tokens.get(index).is_some_and(|t| {
        matches!(t.kind, TokenKind::Newline | TokenKind::Eof)
            || matches!(&t.value, crate::syntax::token::TokenValue::Symbol(s) if s == ";")
    })
}
fn alias_ahead(p: &Parser) -> bool {
    if p.tokens.get(p.pos.saturating_add(1)).is_some_and(
        |t| matches!(&t.value, crate::syntax::token::TokenValue::Ident(s) if s == "alias"),
    ) {
        return true;
    }
    let mut index = p.pos.saturating_add(2);
    // 型引数の `[...]` と値引数の `(...)` を、順序を問わず一つずつ飛ばす。
    // 値引数が先の誤った順序も別名の宣言として選び、`=` を待つ位置で構文の誤りにする。
    for _ in 0..2 {
        let Some(kind) = p.tokens.get(index).map(|t| t.kind) else {
            break;
        };
        let close = if kind == TokenKind::LBracket {
            TokenKind::RBracket
        } else if kind == TokenKind::LParen {
            TokenKind::RParen
        } else {
            break;
        };
        index = skip_header_group(p, index, kind, close);
    }
    p.tokens.get(index).is_some_and(|t| t.kind == TokenKind::Eq)
}
// 宣言の頭の括弧を、中の種類を問わず対応する閉じ括弧まで飛ばす。同じ種類の入れ子だけを数え、
// 値引数の型の中の別の括弧（`List[T]` の角括弧など）は外側の閉じ括弧の判定に影響しない。
fn skip_header_group(p: &Parser, mut index: usize, open: TokenKind, close: TokenKind) -> usize {
    let mut nested = 0_u32;
    while let Some(token) = p.tokens.get(index) {
        if token.kind == open {
            nested = nested.saturating_add(1);
        }
        if token.kind == close {
            nested = nested.saturating_sub(1);
        }
        index = index.saturating_add(1);
        if nested == 0 {
            break;
        }
    }
    index
}

/// メソッドと操作もこのシグネチャの読み方を共有する。必要な欄を各ノードへ移す。
pub(super) struct Signature {
    pub(super) name: Name,
    pub(super) type_params: Vec<TypeParamDecl>,
    pub(super) params: Vec<Param>,
    pub(super) ret: TypeExpr,
    pub(super) uses: Option<UsesList>,
}
pub(super) fn parse_signature(p: &mut Parser, depth: u32) -> PResult<Signature> {
    p.expect(TokenKind::KwFunction)?;
    let from = p.pos;
    let path = p.qual_name(false)?;
    let name = path.last().cloned().ok_or(super::Fail)?;
    if path.len() == 1
        && p.tokens
            .get(from)
            .is_some_and(|t| t.kind == TokenKind::UpperIdent)
    {
        p.report(
            DiagBuilder::new(DiagCode::E0201)
                .arg("expected", text::LOWER_NAME)
                .arg("found", text::UPPER_NAME)
                .primary(name.span)
                .build(),
        );
    }
    if path.len() > 1 {
        let start = path.first().map_or(name.span, |n| n.span);
        let prefix = Span {
            end: name.span.start,
            ..start
        };
        let module = p.snippet(prefix).trim_end_matches('.').to_owned();
        p.report(
            DiagBuilder::new(DiagCode::E0207)
                .arg("module", module)
                .primary(p.span_from(from))
                .help_edits(
                    "remove",
                    vec![Edit {
                        span: prefix,
                        replacement: String::new(),
                    }],
                )
                .build(),
        );
    }
    let type_params = types::parse_type_params(p, depth, true)?;
    let params = parse_params(p, depth, false)?;
    foreign::return_arrow(p)?;
    // 関数・メソッド・操作の宣言の本体は次の行から始まるので、結果型の直後の `(` は
    // 値引数の適用である。ラムダの短い本体だけが同じ行の `(` と衝突する
    // （types::parse_lambda_return_type）。
    let ret = types::parse_type(p, child(depth))?;
    let uses = types::parse_uses(p, depth, None)?;
    Ok(Signature {
        name,
        type_params,
        params,
        ret: *ret,
        uses,
    })
}
pub(super) fn parse_function(
    p: &mut Parser,
    depth: u32,
    rule: items::BodyRule,
    attrs: &[Attribute],
    site: items::FunctionSite,
) -> PResult<FnDecl> {
    p.enter(depth)?;
    let start = p.pos;
    let opened = p.peek().span;
    let signature = parse_signature(p, depth)?;
    let body = if rule == items::BodyRule::Omitted {
        if !p.at(TokenKind::Newline) && !p.at(TokenKind::Eof) {
            p.unexpected(text::token_name(TokenKind::Newline));
        }
        if attrs.iter().any(|attr| attr.name.text == "external") {
            p.skip_newlines();
            if !is_decl_start(p.peek_kind()) && !p.at(TokenKind::KwUses) && !p.at(TokenKind::Eof) {
                p.open_block(TokenKind::KwFunction, opened);
                let block = exprs::parse_block(p, child(depth), exprs::BlockEnd::End)?;
                p.close_block(TokenKind::KwFunction);
                p.suppressed = false;
                p.report(
                    DiagBuilder::new(DiagCode::E0814)
                        .primary(block.span)
                        .help("remove")
                        .build(),
                );
            }
        }
        None
    } else {
        p.skip_newlines();
        if is_decl_start(p.peek_kind()) || p.at(TokenKind::Eof) {
            items::report_missing_body(p, &signature, attrs, site);
            None
        } else {
            p.open_block(TokenKind::KwFunction, opened);
            if p.symbol("{") {
                p.claim_brace();
                p.bump();
            }
            let block = exprs::parse_block(p, child(depth), exprs::BlockEnd::End)?;
            p.close_block(TokenKind::KwFunction);
            Some(*block)
        }
    };
    Ok(FnDecl {
        id: p.node_id(),
        span: p.span_from(start),
        name: signature.name,
        type_params: signature.type_params,
        params: signature.params,
        ret: signature.ret,
        uses: signature.uses,
        body,
    })
}

pub(super) fn parse_params(p: &mut Parser, depth: u32, lambda: bool) -> PResult<Vec<Param>> {
    p.expect(TokenKind::LParen)?;
    comma_list(
        p,
        depth,
        CommaList {
            close: TokenKind::RParen,
            element: text::PARAMETER,
            separator: text::COMMA_OR_RPAREN,
            allow_empty: true,
            indexed: false,
        },
        |p, depth, out| push_param(p, depth, lambda, out),
        |_, _| {},
    )
}
fn push_param(p: &mut Parser, depth: u32, lambda: bool, out: &mut Vec<Param>) -> PResult<()> {
    p.enter(depth)?;
    let start = p.pos;
    let name = if lambda && p.at(TokenKind::Underscore) {
        let span = p.bump().span;
        p.report(
            DiagBuilder::new(DiagCode::E0210)
                .primary(span)
                .help_edits(
                    "name",
                    vec![Edit {
                        span,
                        replacement: "_unused".to_owned(),
                    }],
                )
                .build(),
        );
        Name {
            text: "_unused".to_owned(),
            span,
        }
    } else {
        p.expect_name(TokenKind::LowerIdent, text::LOWER_NAME)?
    };
    let ty = if !lambda || p.at(TokenKind::Colon) {
        p.expect(TokenKind::Colon)?;
        Some(*types::parse_type(p, child(depth))?)
    } else {
        None
    };
    out.push(Param {
        id: p.node_id(),
        span: p.span_from(start),
        name,
        ty,
    });
    Ok(())
}
fn parse_data(p: &mut Parser, depth: u32, foreign_type: bool) -> PResult<Item> {
    p.enter(depth)?;
    let start = p.pos;
    let keyword = p.bump().span;
    let name = p.expect_name(TokenKind::UpperIdent, text::UPPER_NAME)?;
    let type_params = types::parse_type_params(p, depth, false)?;
    let kind = if foreign_type {
        TokenKind::KwType
    } else {
        TokenKind::KwData
    };
    p.open_block(kind, keyword);
    let mut variants = Vec::new();
    p.skip_newlines();
    while !p.at(TokenKind::KwEnd) && !p.at(TokenKind::Eof) && !p.aborted && !p.symbol("}") {
        let from = p.pos;
        if push_variant(p, child(depth), &mut variants).is_err() {
            p.recover(from, Recovery::Line);
        }
        if p.pos == from {
            p.advance();
        }
        if !p.at(TokenKind::Newline) && !p.at(TokenKind::KwEnd) && !p.at(TokenKind::Eof) {
            p.unexpected(text::NEWLINE_OR_END);
            p.recover(p.pos, Recovery::Line);
        }
        p.skip_newlines();
    }
    // 構成子のない宣言は文法では読める（01-02 の LineList）。誤りは型検査が E0411 で報告する（01-05）。
    let close_start = p.pos;
    p.close_block(kind);
    if foreign_type && !p.aborted {
        let mut edits = vec![Edit {
            span: keyword,
            replacement: "data".to_owned(),
        }];
        if let Some(token) = p.tokens.get(close_start.saturating_add(1))
            && token.kind == TokenKind::KwType
        {
            edits.push(Edit {
                span: token.span,
                replacement: "data".to_owned(),
            });
        }
        p.suppressed = false;
        p.report(
            DiagBuilder::new(DiagCode::E0233)
                .arg("name", &name.text)
                .primary(keyword)
                .help_edits("data", edits)
                .build(),
        );
    }
    Ok(Item::Data(DataDecl {
        id: p.node_id(),
        span: p.span_from(start),
        name,
        type_params,
        variants,
    }))
}
fn push_variant(p: &mut Parser, depth: u32, out: &mut Vec<Variant>) -> PResult<()> {
    p.enter(depth)?;
    let start = p.pos;
    let doc = p.docs.take_for(p.peek().span, &mut p.diagnostics);
    let name = p.expect_name(TokenKind::UpperIdent, text::UPPER_NAME)?;
    let fields = if p.eat(TokenKind::LParen) {
        let opening = p.span_from(p.pos.saturating_sub(1));
        if p.at(TokenKind::RParen) {
            let closing = p.bump().span;
            p.report(
                DiagBuilder::new(DiagCode::E0206)
                    .arg("name", &name.text)
                    .primary(opening.to(closing))
                    .help_edits(
                        "remove",
                        vec![Edit {
                            span: opening.to(closing),
                            replacement: String::new(),
                        }],
                    )
                    .build(),
            );
            Vec::new()
        } else {
            comma_list(
                p,
                depth,
                CommaList {
                    close: TokenKind::RParen,
                    element: text::TYPE,
                    separator: text::COMMA_OR_RPAREN,
                    allow_empty: true,
                    indexed: false,
                },
                |p, depth, out| {
                    out.push(*types::parse_type(p, depth)?);
                    Ok(())
                },
                |out, e| out.push(TypeExpr::Error(e)),
            )?
        }
    } else {
        Vec::new()
    };
    out.push(Variant {
        id: p.node_id(),
        span: p.span_from(start),
        doc,
        name,
        fields,
    });
    Ok(())
}
