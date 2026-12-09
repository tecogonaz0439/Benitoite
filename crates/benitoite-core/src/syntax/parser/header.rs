//! ファイルの先頭の部分を読む。ファイルの種類に依る制約は読み込みの段に任せる
//! （設計書 01-02「File header」、02-03「Diagnostics from syntax rules」）。

use std::collections::BTreeMap;

use super::{PResult, Parser, Recovery, is_decl_start, text};
use crate::base::Span;
use crate::diag::{DiagBuilder, DiagCode, code_list};
use crate::syntax::ast::{
    HeaderBlock, HeaderField, HeaderItem, LanguageDecl, LimitsBlock, Name, StrArg,
};
use crate::syntax::header::{LIMIT_FIELDS, LIMITS, keyword};
use crate::syntax::token::{Token, TokenKind, TokenValue};
use crate::syntax::version::parse_version;

pub(super) fn header_ahead(p: &Parser) -> bool {
    (p.word(text::LANGUAGE) && p.peek_nth_kind(1) == TokenKind::StringLit)
        || ((p.word(text::DEPENDENCY) || p.word(text::PACKAGE))
            && p.peek_nth_kind(1) == TokenKind::UpperIdent)
        || limits_ahead(p)
}

fn limits_ahead(p: &Parser) -> bool {
    p.word(LIMITS)
        && (p.at_line_start() || p.after_physical_newline())
        && ends_physical_line(p.peek(), p.tokens.get(p.pos.saturating_add(1)))
}

fn ends_physical_line(token: &Token, next: Option<&Token>) -> bool {
    next.is_none_or(|next| {
        matches!(next.kind, TokenKind::Newline | TokenKind::Eof) || token.end_line < next.start_line
    })
}

pub(super) fn parse_header(p: &mut Parser) -> Vec<HeaderItem> {
    let mut items = Vec::new();
    let mut seen = BTreeMap::new();
    while (p.word(text::LANGUAGE)
        || p.word(text::DEPENDENCY)
        || p.word(text::PACKAGE)
        || limits_ahead(p))
        && !p.aborted
    {
        if let Some(item) = parse_one_recover(p) {
            let (key, span) = match &item {
                HeaderItem::Language(_) | HeaderItem::Package(_) | HeaderItem::Limits(_) => {
                    let (word, span) = keyword(&item);
                    (word.to_owned(), span)
                }
                HeaderItem::Dependency(block) => (
                    format!("{} {}", text::DEPENDENCY, block.name.text),
                    block.name.span,
                ),
            };
            if let Some(first) = seen.get(&key) {
                p.report(duplicate(&format!("`{key}`"), span, *first));
            } else {
                seen.insert(key, span);
            }
            items.push(item);
        }
        p.skip_newlines();
    }
    items
}

pub(super) fn report_late(p: &mut Parser, first: Option<Span>) {
    let mut builder = DiagBuilder::new(DiagCode::E0252)
        .arg("item", p.snippet(p.peek().span))
        .primary(p.peek().span);
    if let Some(first) = first {
        builder = builder.secondary(first, "first");
    }
    p.report(builder.build());
}

pub(super) fn parse_one_recover(p: &mut Parser) -> Option<HeaderItem> {
    let start = p.pos;
    let result = parse_one(p);
    if result.is_err() {
        p.recover(start, Recovery::Line);
    }
    if p.pos == start && !p.at(TokenKind::Eof) {
        p.advance();
    }
    if !p.at(TokenKind::Newline) && !p.at(TokenKind::Eof) && !p.at_line_start() {
        p.unexpected(text::NEWLINE_OR_END);
        p.recover(p.pos, Recovery::Line);
    }
    result.ok()
}

fn parse_one(p: &mut Parser) -> PResult<HeaderItem> {
    let start = p.pos;
    let language = p.word(text::LANGUAGE);
    let dependency = p.word(text::DEPENDENCY);
    let limits = p.word(LIMITS);
    let opened = p.bump().span;
    if limits {
        return Ok(parse_limits(p, start, opened));
    }
    if language {
        let version = string(p, text::VERSION_STRING)?;
        if parse_version(&version.value).is_none() {
            p.report(
                DiagBuilder::new(DiagCode::E0905)
                    .arg("version", &version.value)
                    .primary(version.span)
                    .note("form")
                    .build(),
            );
        }
        return Ok(HeaderItem::Language(LanguageDecl {
            id: p.node_id(),
            span: p.span_from(start),
            version,
        }));
    }
    let construct = if dependency {
        text::DEPENDENCY
    } else {
        text::PACKAGE
    };
    let name = p.expect_name(TokenKind::UpperIdent, text::UPPER_NAME)?;
    if dependency && name.text == text::BENITOITE {
        p.report(
            DiagBuilder::new(DiagCode::E0325)
                .primary(name.span)
                .note("dependency")
                .build(),
        );
    }
    p.expect(TokenKind::Newline)?;
    p.skip_newlines();
    let mut fields = Vec::new();
    let mut seen = BTreeMap::new();
    while !p.at(TokenKind::KwEnd) && !p.at(TokenKind::Eof) && !p.aborted {
        // 次の宣言まで飲み込まない。閉じ忘れの後もトップレベルの解析を続ける。
        if is_decl_start(p.peek_kind()) || next_header_starts(p) {
            break;
        }
        let from = p.pos;
        match field(p) {
            Ok(field) => {
                if let Some(first) = seen.get(&field.name.text) {
                    p.report(duplicate(
                        &format!("`{}`", field.name.text),
                        field.name.span,
                        *first,
                    ));
                } else {
                    seen.insert(field.name.text.clone(), field.name.span);
                }
                check_field(p, &field, construct, dependency);
                fields.push(field);
            }
            Err(_) => p.recover(from, Recovery::Line),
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
    close(p, opened, construct);
    if dependency && !seen.contains_key(text::PATH) {
        p.report(
            DiagBuilder::new(DiagCode::E0904)
                .arg("alias", &name.text)
                .primary(name.span)
                .help("path")
                .build(),
        );
    }
    let block = HeaderBlock {
        id: p.node_id(),
        span: p.span_from(start),
        name,
        fields,
    };
    Ok(if dependency {
        HeaderItem::Dependency(block)
    } else {
        HeaderItem::Package(block)
    })
}

fn parse_limits(p: &mut Parser, start: usize, opened: Span) -> HeaderItem {
    while p.eat(TokenKind::Newline) {}
    let mut fields = Vec::new();
    let mut seen = BTreeMap::new();
    while !p.at(TokenKind::KwEnd) && !p.at(TokenKind::Eof) && !p.aborted {
        // 閉じ忘れても次のトップレベルの項目を残す（設計書 02-03「Error recovery」）。
        if is_decl_start(p.peek_kind()) || p.at(TokenKind::KwUses) || next_header_starts(p) {
            break;
        }
        let line = p.peek().start_line;
        match limit_field(p, line, &mut seen) {
            Ok(field) => fields.push(field),
            Err(_) => recover_limit_line(p, line),
        }
        while p.eat(TokenKind::Newline) {}
    }
    close(p, opened, LIMITS);
    HeaderItem::Limits(LimitsBlock {
        id: p.node_id(),
        span: p.span_from(start),
        fields,
    })
}

fn limit_field(
    p: &mut Parser,
    line: u32,
    seen: &mut BTreeMap<String, Span>,
) -> PResult<HeaderField> {
    let Some((key, span)) = limit_key_ahead(p) else {
        return Err(p.unexpected(text::LIMIT_KEY));
    };
    let name = take_limit_key(p, key.to_owned(), span);
    // 重複は行の回復を始める理由ではない。値や閉じの構文診断を抑制しない
    // （設計書 02-03「Error recovery」）。
    if let Some(first) = seen.get(&name.text) {
        p.diagnostics
            .push(duplicate(&format!("`{}`", name.text), name.span, *first));
    } else {
        seen.insert(name.text.clone(), name.span);
    }
    let value = limit_value(p, line)?;
    if !p.at(TokenKind::Newline)
        && !p.at(TokenKind::KwEnd)
        && !p.at(TokenKind::Eof)
        && !p.after_physical_newline()
    {
        return Err(p.unexpected(text::NEWLINE_OR_END));
    }
    Ok(HeaderField {
        span: name.span.to(value.span),
        name,
        value,
    })
}

fn limit_value(p: &mut Parser, line: u32) -> PResult<StrArg> {
    if p.peek().start_line != line || p.peek().end_line != line {
        return Err(p.unexpected(text::FIELD_STRING));
    }
    string(p, text::FIELD_STRING)
}

fn recover_limit_line(p: &mut Parser, mut line: u32) {
    // 式の継続規則が改行を消していても、次の鍵は別の欄である。補間の内側だけは
    // 欄の始まりや `end limits` と見なさない（設計書 02-03「Error recovery」「Nested interpolation」）。
    let mut interpolation = 0usize;
    while !p.at(TokenKind::Eof)
        && (interpolation > 0
            || (p.peek().start_line == line
                && !matches!(p.peek_kind(), TokenKind::Newline | TokenKind::KwEnd)))
    {
        let token = p.advance();
        if token.kind == TokenKind::StrStart {
            interpolation = interpolation.saturating_add(1);
        } else if token.kind == TokenKind::StrEnd {
            interpolation = interpolation.saturating_sub(1);
        }
        line = token.end_line;
    }
}

fn limit_key_ahead<'a>(p: &Parser<'a>) -> Option<(&'a str, Span)> {
    let mut tokens = p.tokens.iter().skip(p.pos);
    let first = tokens.next()?;
    if !limit_key_part(first) {
        return None;
    }
    let mut span = first.span;
    while let (Some(hyphen), Some(part)) = (tokens.next(), tokens.next()) {
        if hyphen.kind != TokenKind::Minus
            || hyphen.span.start != span.end
            || part.span.start != hyphen.span.end
            || !limit_key_part(part)
        {
            break;
        }
        span.end = part.span.end;
    }
    // つないだ字句の元の綴りを取り、範囲には空白を含めない（設計書 02-03「Tokens」「AST」）。
    let start = usize::try_from(span.start.0).ok()?;
    let end = usize::try_from(span.end.0).ok()?;
    let key = std::str::from_utf8(p.text.get(start..end)?).ok()?;
    Some((key, span))
}

fn limit_key_part(token: &Token) -> bool {
    token.kind == TokenKind::LowerIdent
        && matches!(&token.value, TokenValue::Ident(word) if !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase()))
}

fn take_limit_key(p: &mut Parser, text: String, span: Span) -> Name {
    while !p.at(TokenKind::Eof) && p.peek().span.start < span.end {
        p.bump();
    }
    Name { text, span }
}

fn next_header_starts(p: &Parser) -> bool {
    if !header_ahead(p) {
        return false;
    }
    if !p.word(text::LANGUAGE) {
        return true;
    }
    // ブロック内の language は未知の欄として扱う。閉じ忘れの場合だけ次の項目へ回復する
    // （設計書 02-03「Error recovery」）。先読みでは解析器の状態を変えない。
    let mut line_start = false;
    let mut tokens = p.tokens.iter().skip(p.pos.saturating_add(2)).peekable();
    while let Some(token) = tokens.next() {
        if token.kind == TokenKind::KwEnd {
            return false;
        }
        if token.kind == TokenKind::Eof || is_decl_start(token.kind) {
            return true;
        }
        if line_start && let TokenValue::Ident(name) = &token.value {
            let next = tokens.peek().copied();
            if ((name == text::DEPENDENCY || name == text::PACKAGE)
                && next.is_some_and(|next| next.kind == TokenKind::UpperIdent))
                || (name == LIMITS && ends_physical_line(token, next))
            {
                return true;
            }
        }
        line_start = token.kind == TokenKind::Newline;
    }
    true
}

fn string(p: &mut Parser, expected: &str) -> PResult<StrArg> {
    if !p.at(TokenKind::StringLit) {
        return Err(p.unexpected(expected));
    }
    let token = p.peek();
    let TokenValue::Str(value) = &token.value else {
        return Err(p.unexpected(expected));
    };
    let argument = StrArg {
        span: token.span,
        value: value.clone(),
    };
    p.bump();
    Ok(argument)
}

fn field(p: &mut Parser) -> PResult<HeaderField> {
    let start = p.pos;
    let (name, value) = if let Some((key, span)) = limit_key_ahead(p)
        && LIMIT_FIELDS.contains(&key)
    {
        // 既知の上限だけは鍵を丸ごと保持し、読み込みで置き場所を診断できるようにする
        // （設計書 01-02「File header」）。
        let line = p.peek().start_line;
        let name = take_limit_key(p, key.to_owned(), span);
        (name, limit_value(p, line)?)
    } else {
        let name = p.expect_name(TokenKind::LowerIdent, text::LOWER_NAME)?;
        (name, string(p, text::FIELD_STRING)?)
    };
    Ok(HeaderField {
        span: p.span_from(start),
        name,
        value,
    })
}

fn check_field(p: &mut Parser, field: &HeaderField, block: &str, dependency: bool) {
    let fields = if dependency {
        text::DEPENDENCY_FIELDS
    } else {
        text::PACKAGE_FIELDS
    };
    let name = field.name.text.as_str();
    if dependency && text::UNAVAILABLE_FIELDS.contains(&name) {
        p.report(
            DiagBuilder::new(DiagCode::E0903)
                .arg("field", name)
                .primary(field.name.span)
                .note("local")
                .build(),
        );
    } else if !fields.contains(&name) && !LIMIT_FIELDS.contains(&name) {
        p.report(
            DiagBuilder::new(DiagCode::E0901)
                .arg("field", name)
                .arg("block", block)
                .arg("fields", code_list(fields.iter().copied()))
                .primary(field.name.span)
                .note("fields")
                .build(),
        );
    } else if dependency
        && name == text::HASH
        && !crate::syntax::header::valid_hash(&field.value.value)
    {
        p.report(
            DiagBuilder::new(DiagCode::E0906)
                .arg("hash", &field.value.value)
                .primary(field.value.span)
                .note("form")
                .build(),
        );
    } else if dependency
        && name == crate::syntax::header::EFFECTS
        && !crate::syntax::header::valid_effects(&field.value.value)
    {
        p.report(
            DiagBuilder::new(DiagCode::E0929)
                .primary(field.value.span)
                .build(),
        );
    }
}

fn duplicate(what: &str, span: Span, first: Span) -> crate::diag::Diagnostic {
    DiagBuilder::new(DiagCode::E0902)
        .arg("what", what)
        .primary(span)
        .secondary(first, "first")
        .build()
}

fn close(p: &mut Parser, opened: Span, construct: &str) {
    if p.aborted {
        return;
    }
    let at = p.peek().span;
    if p.eat(TokenKind::KwEnd) {
        if p.word(construct) {
            p.bump();
        } else {
            let found = p.snippet(p.peek().span);
            let last = if !p.at(TokenKind::Eof) && !p.at(TokenKind::Newline) {
                p.bump().span
            } else {
                p.empty_span()
            };
            p.report(
                DiagBuilder::new(DiagCode::E0213)
                    .arg("found", found)
                    .arg("expected", construct)
                    .primary(at.to(last))
                    .secondary(opened, "opened")
                    .help_edits(
                        "replace",
                        vec![crate::diag::Edit {
                            span: last,
                            replacement: construct.to_owned(),
                        }],
                    )
                    .build(),
            );
        }
    } else {
        p.report(
            DiagBuilder::new(DiagCode::E0214)
                .arg("construct", construct)
                .primary(at)
                .secondary(opened, "opened")
                .build(),
        );
    }
}

#[cfg(test)]
// 先頭の部分の AST、診断の位置、回復を parse の境界で確かめる。読み込みの規則はここに重ねない。
// テストの失敗は panic で表す（AGENTS.md「`#[allow]` を書いてよい箇所」）。
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::base::SourceKind;
    use crate::syntax::parser::test_support::{assert_recovers, codes, parse_source};

    #[test]
    fn header_preserves_order_names_and_values() {
        let hash = format!("sha256:{}", "0123456789abcdef".repeat(4));
        let source = format!(
            "//! module\nlanguage \"0.0.5\"\ndependency Textkit\nhash \"{hash}\"\npath \"../textkit\"\nend dependency\npackage Textkit\nlicense \"\"\nend package\n"
        );
        let (out, lex) = parse_source(&source, SourceKind::User);
        assert!(lex.is_empty());
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        assert!(out.module.doc.is_some());
        assert_eq!(out.module.header.len(), 3);
        let HeaderItem::Language(language) = &out.module.header[0] else {
            panic!()
        };
        assert_eq!(language.version.value, "0.0.5");
        let HeaderItem::Dependency(block) = &out.module.header[1] else {
            panic!()
        };
        assert_eq!(block.name.text, "Textkit");
        assert_eq!(
            block
                .fields
                .iter()
                .map(|f| (&*f.name.text, &*f.value.value))
                .collect::<Vec<_>>(),
            vec![("hash", &*hash), ("path", "../textkit")]
        );
        let HeaderItem::Package(block) = &out.module.header[2] else {
            panic!()
        };
        assert_eq!(block.fields[0].value.value, "");
        let (out, _) = parse_source("package Empty\nend package", SourceKind::User);
        assert!(codes(&out).is_empty());
        assert!(
            matches!(&out.module.header[0], HeaderItem::Package(block) if block.fields.is_empty())
        );
    }

    // spec: 01-02 File header
    #[test]
    fn malformed_headers_report_and_recover() {
        for (source, expected) in [
            (
                "dependency A\nunknown \"x\"\npath \"a\"\nend dependency",
                vec![DiagCode::E0901],
            ),
            (
                "dependency A\npath \"a\"\npath \"b\"\nend dependency",
                vec![DiagCode::E0902],
            ),
            (
                "language \"0.0.5\"\nlanguage \"0.0.2\"",
                vec![DiagCode::E0902],
            ),
            (
                "package A\nend package\npackage B\nend package",
                vec![DiagCode::E0902],
            ),
            (
                "dependency A\npath \"a\"\nend dependency\ndependency A\npath \"b\"\nend dependency",
                vec![DiagCode::E0902],
            ),
            (
                "dependency A\nsource \"a\"\nversion \"1\"\ncommit \"x\"\nend dependency",
                vec![
                    DiagCode::E0903,
                    DiagCode::E0903,
                    DiagCode::E0903,
                    DiagCode::E0904,
                ],
            ),
            ("dependency A\nend dependency", vec![DiagCode::E0904]),
            ("language \"01.2.3\"", vec![DiagCode::E0905]),
            (
                "dependency A\npath \"a\"\nhash \"sha256:ABC\"\nend dependency",
                vec![DiagCode::E0906],
            ),
            (
                "dependency A\npath \"a\"\neffects \"File.Read,\"\nend dependency",
                vec![DiagCode::E0929],
            ),
            (
                "dependency Benitoite\npath \"a\"\nend dependency",
                vec![DiagCode::E0325],
            ),
            ("package A\nend dependency", vec![DiagCode::E0213]),
            ("package A", vec![DiagCode::E0214]),
            (
                "package A\nlanguage \"0.0.5\"\nend package",
                vec![DiagCode::E0901],
            ),
            (
                "dependency A\npath \"a\"\nlanguage \"0.0.5\"\nend dependency",
                vec![DiagCode::E0901],
            ),
            ("language 1", vec![DiagCode::E0201]),
            ("language \"${1}\"", vec![DiagCode::E0201]),
            (
                "dependency A\npath \"a\"\ndependency B\npath \"b\"\nend dependency",
                vec![DiagCode::E0214],
            ),
            (
                "dependency A\npath \"a\"\nlanguage \"0.0.5\"",
                vec![DiagCode::E0214],
            ),
        ] {
            assert_recovers(source, &expected);
        }
        for hash in [
            format!("SHA256:{}", "a".repeat(64)),
            format!("sha256:{}", "A".repeat(64)),
            format!("sha256:{}", "g".repeat(64)),
            format!("sha256:{}", "a".repeat(63)),
            format!("sha256:{}", "a".repeat(65)),
        ] {
            assert_recovers(
                &format!("dependency A\npath \"a\"\nhash \"{hash}\"\nend dependency"),
                &[DiagCode::E0906],
            );
        }
        let (out, lexical) = parse_source("package A\n", SourceKind::User);
        assert!(lexical.is_empty());
        assert_eq!(codes(&out), [DiagCode::E0214]);
    }

    // 関門: 閉じ忘れの後の項目を AST に残す契約を、parse の結果で確かめる。
    // 診断だけの検査では、次の項目を読み捨てる退行を捕まえられない。
    #[test]
    fn missing_header_end_preserves_the_next_item() {
        for (next, headers, declarations) in [
            ("dependency B\npath \"b\"\nend dependency", 2, 0),
            ("package B\nend package", 2, 0),
            ("language \"0.0.5\"", 2, 0),
            (
                "language \"0.0.5\"\nfunction after() -> Unit\n()\nend function",
                2,
                1,
            ),
            (
                "language \"0.0.5\"\ndependency B\npath \"b\"\nend dependency",
                3,
                0,
            ),
        ] {
            let source = format!("dependency A\npath \"a\"\n{next}");
            let (out, lex) = parse_source(&source, SourceKind::User);
            assert!(lex.is_empty());
            assert_eq!(codes(&out), [DiagCode::E0214], "{source}");
            assert_eq!(out.module.header.len(), headers);
            let item = &out.module.header[1];
            let actual = match item {
                HeaderItem::Dependency(block) => format!("dependency {}", block.name.text),
                HeaderItem::Package(block) => format!("package {}", block.name.text),
                HeaderItem::Language(decl) => format!("language \"{}\"", decl.version.value),
                HeaderItem::Limits(_) => LIMITS.to_owned(),
            };
            assert_eq!(actual, next.lines().next().unwrap());
            assert_eq!(out.module.decls.len(), declarations);
        }
    }

    #[test]
    fn unknown_header_fields_list_usable_fields() {
        for (source, note) in [
            (
                "dependency A\nunknown \"x\"\npath \"a\"\nend dependency",
                "the fields of `dependency` are `path`, `hash`, `effects`",
            ),
            (
                "package A\nlanguage \"0.0.5\"\nend package",
                "the fields of `package` are `license`",
            ),
        ] {
            let (out, _) = parse_source(source, SourceKind::User);
            assert_eq!(codes(&out), [DiagCode::E0901]);
            assert_eq!(out.diagnostics[0].notes, [note]);
        }
    }

    #[test]
    fn duplicate_header_items_point_at_the_keyword() {
        for (source, word) in [
            ("language \"0.0.5\"\nlanguage \"0.0.2\"", "language"),
            ("package A\nend package\npackage B\nend package", "package"),
        ] {
            let (out, _) = parse_source(source, SourceKind::User);
            assert_eq!(codes(&out), [DiagCode::E0902]);
            let span = out.diagnostics[0].primary.as_ref().unwrap().span;
            assert_eq!(&source[span.start.0 as usize..span.end.0 as usize], word);
        }
    }

    // 関門: 設定の検証が参照する元の鍵と値を、構文解析の出力で確かめる。
    #[test]
    fn limits_header_reports_exact_key_and_value_spans() {
        let source = "//! 日本語\r\nlimits\r\nproof-steps \"0001\"\r\nmax-call-stack \"1GiB\"\r\nwasm-memory \"1MiB\"\r\nwasm-fuel \"2\"\r\nwasm-transfer \"4GiB\"\r\nproof-step \"3\"\r\nend limits";
        let (out, lex) = parse_source(source, SourceKind::User);
        assert!(lex.is_empty());
        assert!(codes(&out).is_empty(), "{:?}", out.diagnostics);
        let [HeaderItem::Limits(block)] = out.module.header.as_slice() else {
            panic!("{:?}", out.module.header);
        };
        assert_eq!(block.span.start.0 as usize, source.find("limits").unwrap());
        assert_eq!(block.span.end.0 as usize, source.len());
        let fields = [
            ("proof-steps", "\"0001\"", "0001"),
            ("max-call-stack", "\"1GiB\"", "1GiB"),
            ("wasm-memory", "\"1MiB\"", "1MiB"),
            ("wasm-fuel", "\"2\"", "2"),
            ("wasm-transfer", "\"4GiB\"", "4GiB"),
            ("proof-step", "\"3\"", "3"),
        ];
        assert_eq!(block.fields.len(), fields.len());
        let fragment = |span: Span| &source[span.start.0 as usize..span.end.0 as usize];
        for (field, (key, literal, value)) in block.fields.iter().zip(fields) {
            assert_eq!(field.name.text, key);
            assert_eq!(field.value.value, value);
            assert_eq!(fragment(field.name.span), key);
            assert_eq!(fragment(field.value.span), literal);
            assert_eq!(field.span, field.name.span.to(field.value.span));
            assert_eq!(field.name.span.file, out.module.file);
        }

        for (source, expected, spans, first) in [
            (
                "limits\nmax-call-stack \"a\"\nmax-call-stack \"b\"\nend limits",
                DiagCode::E0902,
                vec!["max-call-stack"],
                Some("max-call-stack"),
            ),
            (
                "limits\nend limits\nlimits\nend limits",
                DiagCode::E0902,
                vec!["limits"],
                Some("limits"),
            ),
            (
                "limits\nproof-steps 50\nwasm-fuel \"1\"\nend limits",
                DiagCode::E0201,
                vec!["50"],
                None,
            ),
            (
                "limits\nproof-steps \"${1}\"\nwasm-fuel \"1\"\nend limits",
                DiagCode::E0201,
                vec!["\"${"],
                None,
            ),
            (
                "limits\nproof-steps\nwasm-fuel \"1\"\nend limits",
                DiagCode::E0201,
                vec!["\n"],
                None,
            ),
            (
                "limits\nproof -steps \"1\"\nwasm-fuel \"1\"\nend limits",
                DiagCode::E0201,
                vec!["-"],
                None,
            ),
            (
                "limits\nproof- steps \"1\"\nwasm-fuel \"1\"\nend limits",
                DiagCode::E0201,
                vec!["-"],
                None,
            ),
            (
                "limits\nproof-\nwasm-fuel \"1\"\nend limits",
                DiagCode::E0201,
                vec!["-"],
                None,
            ),
            (
                "limits\nproof-steps (\nwasm-fuel \"1\"\nend limits",
                DiagCode::E0201,
                vec!["("],
                None,
            ),
        ] {
            let (out, lex) = parse_source(source, SourceKind::User);
            assert!(lex.is_empty());
            assert_eq!(codes(&out), vec![expected; spans.len()], "{source}");
            for (diagnostic, primary) in out.diagnostics.iter().zip(spans) {
                let span = diagnostic.primary.as_ref().unwrap().span;
                let start = span.start.0 as usize;
                let end = span.end.0 as usize;
                assert_eq!(&source[start..end], primary, "{source}");
                if let Some(first) = first {
                    let other = diagnostic.secondary[0].span;
                    assert_eq!(other.start.0 as usize, source.find(first).unwrap());
                    assert_eq!(&source[other.start.0 as usize..other.end.0 as usize], first);
                    let second_key = source
                        .match_indices(primary)
                        .filter(|(offset, _)| *offset == 0 || source[..*offset].ends_with('\n'))
                        .nth(1)
                        .unwrap()
                        .0;
                    assert_eq!(start, second_key);
                    assert_eq!(
                        diagnostic.primary.as_ref().unwrap().text,
                        "written again here"
                    );
                    assert_eq!(diagnostic.secondary[0].text, "first written here");
                }
            }
            if expected == DiagCode::E0201 {
                let [HeaderItem::Limits(block)] = out.module.header.as_slice() else {
                    panic!("{:?}", out.module.header);
                };
                let [field] = block.fields.as_slice() else {
                    panic!("{:?}", block.fields);
                };
                assert_eq!(field.name.text, "wasm-fuel");
                assert_eq!(field.value.value, "1");
            }
        }
    }

    #[test]
    fn limits_header_does_not_change_function_names_or_swallow_later_items() {
        let (out, lex) = parse_source(
            "limits\nproof-steps \"1\"\nfunction limits(proof: Integer, steps: Integer) -> Integer\nproof-steps\nend function",
            SourceKind::User,
        );
        assert!(lex.is_empty());
        assert_eq!(codes(&out), [DiagCode::E0214]);
        assert_eq!(out.module.header.len(), 1);
        assert!(matches!(&out.module.decls[0].item, Item::Fn(f) if f.name.text == "limits"));

        let source = "function limits(proof: Integer, steps: Integer) -> Integer\nbind limits <- proof-steps\nlimits\nend function";
        let (out, lex) = parse_source(source, SourceKind::User);
        assert!(lex.is_empty());
        assert!(codes(&out).is_empty());
        assert!(out.module.header.is_empty());
        let Item::Fn(function) = &out.module.decls[0].item else {
            panic!()
        };
        assert_eq!(function.name.text, "limits");
    }

    #[test]
    fn misplaced_headers_are_discarded_and_do_not_hide_the_next_declaration() {
        for first in [
            "import Benitoite.String",
            "function before() -> Unit\n()\nend function",
        ] {
            for item in [
                "language \"0.0.5\"",
                "dependency A\npath \"a\"\nend dependency",
                "package A\nend package",
                "limits\nend limits",
            ] {
                let source = format!("{first}\n{item}\nfunction after() -> Unit\n()\nend function");
                let (out, _) = parse_source(&source, SourceKind::User);
                assert_eq!(codes(&out), vec![DiagCode::E0252]);
                assert!(out.module.header.is_empty());
                assert_eq!(
                    out.diagnostics[0].primary.as_ref().unwrap().span.start.0 as usize,
                    first.len() + 1
                );
                assert_eq!(out.diagnostics[0].secondary[0].span.start.0, 0);
                assert!(
                    matches!(&out.module.decls.last().unwrap().item, crate::syntax::ast::Item::Fn(f) if f.name.text == "after")
                );
            }
        }
    }

    use crate::syntax::ast::{Item, TypeExpr};

    // 関門: 元宣言とバイト位置の保存、個別契約の非変更は AST の公開契約である。
    // 従来の uses テストはファイル位置・二番目の型引数・CRLF を一緒に通さない。
    #[test]
    fn file_uses_preserves_source_and_individual_contracts() {
        for nl in ["\n", "\r\n"] {
            for list in ["Log, Fail[MyError]", "Log, // 日本語\n Fail[MyError],"] {
                let source = format!("//! 日本語\nlanguage \"0.0.10\"\nimport Benitoite.String\nuses {list} // end\nfunction f() -> Unit uses Log\n()\nend function\n").replace('\n', nl);
                let (out, lex) = parse_source(&source, SourceKind::User);
                assert!(lex.is_empty());
                assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
                let uses = out.module.file_uses.as_ref().unwrap();
                assert_eq!(uses.effects.len(), 2);
                assert_eq!(uses.effects[0].path[0].text, "Log");
                assert_eq!(uses.effects[1].path[0].text, "Fail");
                assert!(
                    matches!(&uses.effects[1].args.as_ref().unwrap()[0], TypeExpr::Named(t) if t.path[0].text == "MyError")
                );
                let start = uses.span.start.0 as usize;
                let end = uses.span.end.0 as usize;
                assert_eq!(
                    &source[start..end],
                    format!("uses {list}").replace('\n', nl)
                );
                let Item::Fn(f) = &out.module.decls[0].item else {
                    panic!()
                };
                assert_eq!(f.uses.as_ref().unwrap().effects.len(), 1);
                assert_ne!(f.uses.as_ref().unwrap().span, uses.span);
            }
        }
        for source in [
            "uses Log",
            "uses Log,",
            "uses Log,\r\n",
            "uses Log, // end\n",
        ] {
            let (out, lex) = parse_source(source, SourceKind::User);
            assert!(lex.is_empty());
            assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
            assert_eq!(out.module.file_uses.unwrap().effects.len(), 1);
        }
        let (out, _) = parse_source(
            "function f() -> Unit uses Log\n()\nend function",
            SourceKind::User,
        );
        assert!(out.diagnostics.is_empty());
        assert!(out.module.file_uses.is_none());
    }

    // 関門: ファイルの uses は関数の文書の結び付けを越えさせない。
    // 直後の宣言にだけ文書を付ける既存規則を、ファイル宣言が間にある場合にも守る。
    #[test]
    fn file_uses_does_not_forward_a_doc_comment_to_a_function() {
        let source = "/// file effects\nuses Log\n/// function docs\nfunction f() -> Unit\n()\nend function\n";
        let (out, lex) = parse_source(source, SourceKind::User);
        assert!(lex.is_empty());
        assert_eq!(codes(&out), [DiagCode::E0228]);
        assert_eq!(out.diagnostics[0].primary.as_ref().unwrap().span.start.0, 0);
        assert_eq!(
            out.module.decls[0].doc.as_ref().unwrap().text.trim(),
            "function docs"
        );
    }

    // 関門: 誤りの宣言を採用せず、回復で後の関数を消さない規則を守る。
    #[test]
    fn file_uses_rejects_empty_duplicate_and_misplaced_declarations() {
        for (prefix, expected) in [
            ("uses", vec![DiagCode::E0261]),
            ("uses []", vec![DiagCode::E0261]),
            ("uses Log\nuses Log", vec![DiagCode::E0261]),
            ("uses Log\nimport Benitoite.String", vec![DiagCode::E0219]),
            (
                "function before() -> Unit\n()\nend function\nuses Log",
                vec![DiagCode::E0261],
            ),
            ("uses Log\nlanguage \"0.0.10\"", vec![DiagCode::E0252]),
        ] {
            let source = format!("{prefix}\nfunction after() -> Unit\n()\nend function\n");
            let (out, lex) = parse_source(&source, SourceKind::User);
            assert!(lex.is_empty());
            assert_eq!(codes(&out), expected, "{prefix}: {:?}", out.diagnostics);
            if let Some(diagnostic) = out
                .diagnostics
                .iter()
                .find(|d| d.code == Some(DiagCode::E0261))
            {
                let span = diagnostic.primary.as_ref().unwrap().span;
                assert_eq!(&source[span.start.0 as usize..span.end.0 as usize], "uses");
            }
            assert!(
                matches!(&out.module.decls.last().unwrap().item, Item::Fn(f) if f.name.text == "after")
            );
        }
    }

    // 関門: 本体なしの関数の次行を関数契約へ吸収せず、後の宣言も残す。
    // 既存の先頭の項目のテストは uses の境界を通らない。公開の parse だけを使う。
    #[test]
    fn file_uses_after_bodyless_function_is_late() {
        for (prefix, kind) in [
            ("@builtin(\"test\")", SourceKind::Prelude),
            (
                "@external(\"wasm\", \"test.wasm\", \"test\")",
                SourceKind::User,
            ),
        ] {
            let source = format!(
                "{prefix}\nfunction before() -> Unit\nuses Log\nfunction after() -> Unit\n()\nend function\n"
            );
            let (out, lex) = parse_source(&source, kind);
            assert!(lex.is_empty());
            assert_eq!(
                codes(&out).iter().map(|c| c.info().id).collect::<Vec<_>>(),
                ["E0261"],
                "{:?}",
                out.diagnostics
            );
            assert_eq!(out.module.decls.len(), 2);
        }
    }
}
