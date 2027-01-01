//! 宣言と属性、説明の結び付け（設計書 01-02、02-03「Context restrictions」）。
use super::{PResult, Parser, Recovery, child, decls, exprs, foreign, refinement, text, types};
use crate::base::{BytePos, SourceKind, Span};
use crate::diag::{DiagBuilder, DiagCode, Diagnostic, Edit};
use crate::syntax::{
    ast::*,
    token::{Comment, CommentKind, Token, TokenKind, TokenValue},
};

pub(super) struct DocStore<'a> {
    pub(super) text: &'a [u8],
    pub(super) comments: &'a [Comment],
    used: Vec<bool>,
}
impl<'a> DocStore<'a> {
    pub(super) fn new(text: &'a [u8], comments: &'a [Comment]) -> Self {
        Self {
            text,
            comments,
            used: vec![false; comments.len()],
        }
    }
    fn bytes(&self, start: BytePos, end: BytePos) -> &[u8] {
        usize::try_from(start.0)
            .ok()
            .zip(usize::try_from(end.0).ok())
            .and_then(|(start, end)| self.text.get(start..end))
            .unwrap_or_default()
    }
    fn adjacent(&self, end: BytePos, start: BytePos) -> bool {
        let gap = self.bytes(end, start);
        gap.iter().all(u8::is_ascii_whitespace) && gap.iter().filter(|b| **b == b'\n').count() == 1
    }
    fn own_line(&self, start: BytePos) -> bool {
        // 先頭の BOM は字句解析で読み飛ばすため、説明の前のコードとは数えない
        // （設計書 01-01「Source files and character set」）。
        let offset = if self.text.starts_with(&[0xef, 0xbb, 0xbf]) {
            BytePos(3)
        } else {
            BytePos(0)
        };
        self.bytes(offset, start)
            .iter()
            .rev()
            .take_while(|b| **b != b'\n')
            .all(|b| matches!(b, b' ' | b'\t' | b'\r'))
    }
    fn collect(&mut self, first: usize, end: usize) -> Option<DocComment> {
        let lines = self.comments.get(first..end)?;
        let span = lines.first()?.span.to(lines.last()?.span);
        let mut text = String::new();
        let mut mapping = Vec::with_capacity(lines.len());
        for (index, comment) in lines.iter().enumerate() {
            if index != 0 {
                text.push('\n');
            }
            let start = text.len();
            text.push_str(&comment.text);
            let mut raw = comment.span;
            let end = usize::try_from(raw.end.0).ok()?;
            let newline = match self.text.get(end..) {
                Some(rest) if rest.starts_with(b"\r\n") => 2,
                Some(rest) if rest.starts_with(b"\n") => 1,
                _ => 0,
            };
            raw.end = BytePos(raw.end.0.saturating_add(newline));
            mapping.push(DocLine {
                text: start..text.len(),
                span: raw,
                content: Span {
                    start: BytePos(comment.span.start.0.saturating_add(3)),
                    ..comment.span
                },
            });
        }
        if let Some(used) = self.used.get_mut(first..end) {
            used.fill(true);
        }
        Some(DocComment {
            span,
            text,
            lines: mapping,
        })
    }
    pub(super) fn take_for(
        &mut self,
        start: Span,
        _diagnostics: &mut Vec<Diagnostic>,
    ) -> Option<DocComment> {
        let end = self.comments.partition_point(|c| c.span.end <= start.start);
        let mut first = end;
        let mut next = start.start;
        while let Some(index) = first.checked_sub(1) {
            let comment = self.comments.get(index)?;
            if comment.kind != CommentKind::Doc
                || self.used.get(index).copied().unwrap_or(true)
                || !self.adjacent(comment.span.end, next)
                || !self.own_line(comment.span.start)
            {
                break;
            }
            first = index;
            next = comment.span.start;
        }
        if first == end {
            None
        } else {
            self.collect(first, end)
        }
    }
    pub(super) fn module_doc(&mut self, _diagnostics: &mut Vec<Diagnostic>) -> Option<DocComment> {
        let mut offset = if self.text.starts_with(&[0xef, 0xbb, 0xbf]) {
            3
        } else {
            0
        };
        if self
            .text
            .get(offset..)
            .is_some_and(|s| s.starts_with(b"#!"))
        {
            offset = self
                .text
                .iter()
                .enumerate()
                .skip(offset)
                .find(|(_, b)| **b == b'\n')
                .map_or(self.text.len(), |(i, _)| i.saturating_add(1));
        }
        let first = self.comments.first()?;
        let prefix = self
            .text
            .get(offset..usize::try_from(first.span.start.0).ok()?)?;
        if first.kind != CommentKind::ModuleDoc || !prefix.iter().all(|b| matches!(b, b' ' | b'\t'))
        {
            return None;
        }
        let mut end = 1_usize;
        let mut previous = first.span.end;
        for c in self.comments.iter().skip(1) {
            if c.kind != CommentKind::ModuleDoc || !self.adjacent(previous, c.span.start) {
                break;
            }
            end = end.saturating_add(1);
            previous = c.span.end;
        }
        self.collect(0, end)
    }
    pub(super) fn finish(&mut self, diagnostics: &mut Vec<Diagnostic>) {
        for (i, comment) in self.comments.iter().enumerate() {
            if self.used.get(i).copied().unwrap_or(false) || comment.kind == CommentKind::Plain {
                continue;
            }
            let code = if comment.kind == CommentKind::Doc {
                DiagCode::E0228
            } else {
                DiagCode::E0229
            };
            let prefix = Span {
                end: BytePos(comment.span.start.0.saturating_add(3)),
                ..comment.span
            };
            diagnostics.push(
                DiagBuilder::new(code)
                    .primary(comment.span)
                    .help_edits(
                        "plain",
                        vec![Edit {
                            span: prefix,
                            replacement: "//".to_owned(),
                        }],
                    )
                    .build(),
            );
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum BodyRule {
    Required,
    Omitted,
}

/// 本体を読む関数の宣言の位置。型クラスのメソッドの宣言は署名だけを読み（`traits::push_method`）、
/// 本体を持たないので、この経路を通らない。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FunctionSite {
    TopLevel,
    /// `implement` の中のメソッド。属性で本体を省略できない（01-02「Type classes (first release)」）。
    Implementation,
}

#[derive(Clone, Copy)]
pub(super) enum MethodAttributeTarget {
    Implementation,
    Declaration,
}

pub(super) fn body_rule(attrs: &[Attribute], _kind: SourceKind) -> BodyRule {
    if attrs
        .iter()
        .any(|a| matches!(a.name.text.as_str(), "builtin" | "external"))
    {
        BodyRule::Omitted
    } else {
        BodyRule::Required
    }
}
pub(super) fn check_decl_header(p: &mut Parser, decl: &TopDecl) {
    let (function, allowed, what) = match &decl.item {
        Item::Fn(_) => (true, true, text::FUNCTION),
        Item::Const(_) => (false, true, text::CONSTANT),
        Item::Data(_) => (false, true, text::DATA),
        Item::Alias(_) => (false, true, text::ALIAS),
        Item::ExternalType(_) => (false, true, text::EXTERNAL_TYPE_DECL),
        Item::Record(_) => (false, true, text::RECORD),
        Item::Trait(_) => (false, true, text::TRAIT),
        Item::Effect(_) => (false, true, text::EFFECT),
        Item::Impl(_) => (false, false, text::IMPLEMENT),
        // 実装の頭に付けた属性も検査する。
        Item::Error(e) => {
            if p.tokens
                .iter()
                .any(|t| t.span.start == e.span.start && t.kind == TokenKind::KwImplement)
            {
                (false, false, text::IMPLEMENT)
            } else {
                return;
            }
        }
    };
    for attr in &decl.attrs {
        if attribute_reported(p, attr.span) {
            continue;
        }
        let accepted = match attr.name.text.as_str() {
            "test" | "builtin" => function,
            "proofSteps" => function,
            "external" => function || matches!(decl.item, Item::ExternalType(_)),
            "extensible" | "opaque" => matches!(decl.item, Item::Data(_) | Item::Record(_)),
            "deprecated" => allowed,
            _ => true,
        };
        if !accepted {
            reject_attribute_position(p, attr, what);
        }
    }
    if let Some(opaque) = decl.attrs.iter().find(|attr| attr.name.text == "opaque") {
        if !attribute_reported(p, opaque.span)
            && matches!(decl.item, Item::Data(_) | Item::Record(_))
            && decl.public.is_none()
        {
            p.suppressed = false;
            p.report(
                DiagBuilder::new(DiagCode::E0820)
                    .primary(opaque.span)
                    .build(),
            );
        }
        for other in decl
            .attrs
            .iter()
            .filter(|attr| matches!(attr.name.text.as_str(), "extensible" | "external"))
        {
            p.suppressed = false;
            p.report(
                DiagBuilder::new(DiagCode::E0819)
                    .arg("other", &other.name.text)
                    .primary(if other.span.start > opaque.span.start {
                        other.span
                    } else {
                        opaque.span
                    })
                    .build(),
            );
        }
    }
    if let Item::ExternalType(d) = &decl.item
        && let (Some(first), Some(last)) = (d.type_params.first(), d.type_params.last())
    {
        p.suppressed = false;
        p.report(
            DiagBuilder::new(DiagCode::E0811)
                .arg("what", "type")
                .primary(first.span.to(last.span))
                .help("resource")
                .build(),
        );
    }
    if let Item::Fn(f) = &decl.item
        && let Some(external) = decl.attrs.iter().find(|attr| attr.name.text == "external")
    {
        if let Some(first) = f.type_params.first()
            && let Some(last) = f.type_params.last()
        {
            p.suppressed = false;
            p.report(
                DiagBuilder::new(DiagCode::E0811)
                    .arg("what", "function")
                    .primary(first.span.to(last.span))
                    .help("fixed")
                    .build(),
            );
        }
        for other in decl
            .attrs
            .iter()
            .filter(|attr| conflicts_with_external(attr))
        {
            p.suppressed = false;
            p.report(
                DiagBuilder::new(DiagCode::E0813)
                    .arg("other", &other.name.text)
                    .primary(if other.span.start > external.span.start {
                        other.span
                    } else {
                        external.span
                    })
                    .build(),
            );
        }
    }
}
fn attribute_reported(p: &Parser, span: Span) -> bool {
    p.diagnostics.iter().any(|d| {
        d.primary
            .as_ref()
            .is_some_and(|s| s.span.start >= span.start && s.span.end <= span.end)
    })
}

fn reject_attribute_position(p: &mut Parser, attr: &Attribute, what: &str) {
    p.suppressed = false;
    p.report(
        DiagBuilder::new(DiagCode::E0802)
            .arg("name", &attr.name.text)
            .arg("what", what)
            .primary(attr.span)
            .build(),
    );
}

pub(super) fn parse_method_attributes(
    p: &mut Parser,
    target: MethodAttributeTarget,
) -> Vec<Attribute> {
    // メソッドの属性として読むのは `@` で始まるものだけとし、ほかの字句の回復点を変えない
    // （設計書 02-03「Error recovery」）。
    if !p.at(TokenKind::At) {
        return Vec::new();
    }
    parse_attributes_at(p, Some(target))
}

pub(super) fn reject_public(p: &mut Parser, span: Span) {
    let what = if p.at(TokenKind::KwImplement) {
        text::IMPLEMENT
    } else {
        text::FUNCTION
    };
    let removal = Span {
        end: p.peek().span.start,
        ..span
    };
    p.report(
        DiagBuilder::new(DiagCode::E0221)
            .arg("what", what)
            .primary(span)
            .help_edits(
                "remove",
                vec![Edit {
                    span: removal,
                    replacement: String::new(),
                }],
            )
            .help("implement")
            .build(),
    );
}
pub(super) fn parse_public(p: &mut Parser) -> (Option<Span>, Option<Span>) {
    if !p.at(TokenKind::KwPublic) {
        return (None, None);
    }
    let span = p.bump().span;
    let package = if p.at(TokenKind::LParen) {
        let open = p.bump().span;
        let start = p.peek().span.start;
        let valid = p.word("package");
        if valid {
            p.bump();
        } else {
            let mut nested = 0_u32;
            while !matches!(p.peek_kind(), TokenKind::Newline | TokenKind::Eof)
                && !(super::is_decl_start(p.peek_kind()) && p.peek_nth_kind(1) != TokenKind::RParen)
                && !p.aborted
            {
                if p.at(TokenKind::RParen) {
                    if nested == 0 {
                        break;
                    }
                    nested = nested.saturating_sub(1);
                } else if p.at(TokenKind::LParen) {
                    nested = nested.saturating_add(1);
                }
                p.advance();
            }
            // 入れ子の引数の `)` を修飾の終わりと取り違え、宣言を修正案で消さない。
            // 対応する `)` がなければ、欠けた字句の診断に任せる（設計書 02-10「Suggestions」）。
            if p.at(TokenKind::RParen) {
                let inside = Span {
                    start,
                    end: p.peek().span.start,
                    ..open
                };
                p.report(
                    DiagBuilder::new(DiagCode::E0253)
                        .primary(inside)
                        .help_edits(
                            "package",
                            vec![Edit {
                                span: inside,
                                replacement: "package".into(),
                            }],
                        )
                        .build(),
                );
            }
        }
        p.expect(TokenKind::RParen)
            .ok()
            .map(|close| open.to(close.span))
    } else {
        None
    };
    if p.at(TokenKind::KwImplement) {
        reject_public(p, span.to(package.unwrap_or(span)));
    }
    (Some(span), package)
}
/// `@external` と並べると E0813 になる属性（01-02「Attributes (first release)」）。
fn conflicts_with_external(attr: &Attribute) -> bool {
    matches!(attr.name.text.as_str(), "test" | "builtin")
}
/// 本体の欠けた関数を報告する。`@external` の案は、案内に従って書くと別の誤りになる関数には
/// 示さず、本体を書く案だけにする。実装のメソッドはその位置に書けない属性として E0802、
/// `@external` と並べられない属性の付いた関数は E0813、型の引数を持つ関数は E0811 になる
/// （01-02「Attributes (first release)」「External function declarations」）。トップレベルの
/// `@external` と `@builtin` の付いた関数は本体を省略する規則で読まれ、ここへ来ない
/// （`body_rule`）。実装のメソッドは属性によらず本体を要する規則で読まれるので、`@builtin` の
/// 付いたメソッドはここへ来るが、位置で `@external` の案を外す。
pub(super) fn report_missing_body(
    p: &mut Parser,
    signature: &super::decls::Signature,
    attrs: &[Attribute],
    site: FunctionSite,
) {
    let mut diagnostic = DiagBuilder::new(DiagCode::E0808)
        .arg("name", &signature.name.text)
        .primary(signature.name.span)
        .help("body");
    // `check_decl_header` の E0813 と同じ属性の集合で判定する。今ここへ来るトップレベルの関数で
    // 当たるのは `@test` だけで、`@builtin` は上のとおり来ない。集合を一つにして、本体を省略する
    // 規則か E0813 の集合を変えたときに、案内と E0813 が食い違わないようにする。
    let combined = attrs.iter().any(conflicts_with_external);
    if site == FunctionSite::TopLevel && !combined && signature.type_params.is_empty() {
        diagnostic = diagnostic.help("external");
    }
    p.report(diagnostic.build());
}
pub(super) fn parse_import(
    p: &mut Parser,
    first_decl: Option<Span>,
    depth: u32,
) -> PResult<ImportDecl> {
    p.enter(depth)?;
    let start = p.pos;
    let keyword = p.expect(TokenKind::KwImport)?.span;
    if let Some(first) = first_decl {
        p.report(
            DiagBuilder::new(DiagCode::E0219)
                .primary(keyword)
                .secondary(first, "first")
                .build(),
        );
    }
    if p.at(TokenKind::StringLit) {
        return path_import(p, start, String::new());
    }
    let path = p.qual_name(true)?;
    if p.word("from") {
        let module = path
            .iter()
            .map(|n| n.text.as_str())
            .collect::<Vec<_>>()
            .join(".");
        return path_import(p, start, module);
    }
    let alias = if p.word("as") {
        p.bump();
        Some(p.expect_name(TokenKind::UpperIdent, text::UPPER_NAME)?)
    } else {
        None
    };
    Ok(ImportDecl {
        id: p.node_id(),
        span: p.span_from(start),
        path,
        alias,
    })
}
fn path_import(p: &mut Parser, _start: usize, mut module: String) -> PResult<ImportDecl> {
    let at = p.peek().span;
    while !matches!(p.peek_kind(), TokenKind::Newline | TokenKind::Eof) && !p.aborted {
        if let TokenValue::Str(path) = &p.peek().value {
            let path = path.strip_prefix("./").unwrap_or(path);
            let path = path.strip_suffix(".bnt").unwrap_or(path);
            module = path
                .split('/')
                .map(|part| {
                    let mut chars = part.chars();
                    chars
                        .next()
                        .map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
                })
                .collect::<Vec<_>>()
                .join(".");
        }
        p.advance();
    }
    p.suppressed = false;
    p.report(
        DiagBuilder::new(DiagCode::E0244)
            .arg("module", module)
            .primary(at)
            .help("by_name")
            .build(),
    );
    Err(super::Fail)
}

pub(super) fn parse_attributes(p: &mut Parser) -> Vec<Attribute> {
    parse_attributes_at(p, None)
}

fn method_attribute_position(
    target: MethodAttributeTarget,
    attr: &Attribute,
) -> Option<&'static str> {
    match target {
        MethodAttributeTarget::Implementation if attr.name.text == "proofSteps" => None,
        MethodAttributeTarget::Implementation => Some(text::IMPLEMENTATION_METHOD),
        MethodAttributeTarget::Declaration => Some(text::TYPE_CLASS_METHOD_DECLARATION),
    }
}

fn parse_attributes_at(p: &mut Parser, method: Option<MethodAttributeTarget>) -> Vec<Attribute> {
    let mut attrs: Vec<Attribute> = Vec::new();
    loop {
        if method.is_none() && foreign_attribute(p) {
            p.skip_newlines();
            continue;
        }
        if !p.at(TokenKind::At) || p.aborted {
            break;
        }
        let start = p.pos;
        p.bump();
        if p.at(TokenKind::KwDie) {
            drop(p.expect_name(TokenKind::LowerIdent, text::LOWER_NAME));
            // 属性名の誤りで同じ行の宣言まで失わないよう、宣言の頭は残す
            // （設計書 02-03「Error recovery」）。
            if !super::is_decl_start(p.peek_kind()) {
                p.recover(p.pos, Recovery::Line);
            }
            p.skip_newlines();
            continue;
        }
        let name = if matches!(p.peek_kind(), TokenKind::LowerIdent | TokenKind::UpperIdent) {
            super::name_of(&p.bump())
        } else {
            p.unexpected(text::ATTRIBUTE);
            p.recover(p.pos, Recovery::Line);
            p.skip_newlines();
            continue;
        };
        let name_error = attribute_name_error(p, &name);
        let duplicate = attrs
            .iter()
            .find(|a| a.name.text == name.text)
            .map(|a| a.span);
        // `@proofSteps` だけは、属性の引数に文字列ではなく整数リテラルを取る
        // （設計書 01-02「Attributes (first release)」）。
        let proof_steps = name.text == "proofSteps";
        let mut args = Vec::new();
        let mut integer = None;
        let mut invalid = None;
        let mut too_large = false;
        let missing_close = if p.eat(TokenKind::LParen) {
            while !matches!(
                p.peek_kind(),
                TokenKind::RParen | TokenKind::Eof | TokenKind::Newline
            ) && !p.aborted
            {
                let from = p.pos;
                if proof_steps {
                    let read = if integer.is_none() {
                        proof_steps_integer(p)
                    } else {
                        Err(StepsArgError::Form)
                    };
                    match read {
                        Ok(arg) => integer = Some(arg),
                        Err(error) => {
                            // 二つ目以降の引数と、整数にならない引数は同じように誤りにする。
                            // 読めない引数を捨てて受理する経路は作らない。
                            skip_attribute_arg(p);
                            if invalid.is_none() {
                                too_large = error == StepsArgError::TooLarge;
                            }
                            invalid.get_or_insert(p.span_from(from));
                        }
                    }
                } else if p.at(TokenKind::StringLit) {
                    let token = p.bump();
                    if let TokenValue::Str(value) = token.value {
                        args.push(StrArg {
                            span: token.span,
                            value,
                        });
                    }
                } else {
                    invalid.get_or_insert(p.peek().span);
                    skip_attribute_arg(p);
                }
                if !p.eat(TokenKind::Comma) {
                    break;
                }
            }
            !p.eat(TokenKind::RParen)
        } else {
            false
        };
        if missing_close && name_error.is_none() && duplicate.is_none() && invalid.is_none() {
            p.unexpected(text::RPAREN);
        }
        let attr = Attribute {
            id: p.node_id(),
            span: p.span_from(start),
            name,
            args,
            integer,
        };
        let diagnostic = if let Some(d) = name_error {
            Some(d)
        } else if let Some(first) = duplicate {
            Some(
                DiagBuilder::new(DiagCode::E0803)
                    .arg("name", &attr.name.text)
                    .primary(attr.span)
                    .secondary(first, "first")
                    .help_edits(
                        "remove",
                        vec![Edit {
                            span: attr.span,
                            replacement: String::new(),
                        }],
                    )
                    .build(),
            )
        } else if let Some(at) = invalid {
            Some(if attr.name.text == "proofSteps" {
                // `@proofSteps(0)`・十進以外の基数・文字列・負の数は、
                // 正の十進の整数リテラルではないので構文の誤りにする。手数を数える
                // 型に収まらない値も同じ誤りにし、上限を示す（設計書 01-02「Attributes (first release)」）。
                let expected = if too_large {
                    text::proof_steps_too_large()
                } else {
                    text::PROOF_STEPS_VALUE.to_owned()
                };
                DiagBuilder::new(DiagCode::E0201)
                    .arg("expected", expected)
                    .arg("found", format!("`{}`", p.snippet(at)))
                    .primary(at)
                    .build()
            } else {
                DiagBuilder::new(DiagCode::E0220)
                    .primary(at)
                    .help("plain")
                    .build()
            })
        } else {
            attribute_args_error(p, &attr)
        };
        if let Some(d) = diagnostic {
            p.suppressed = false;
            p.report(d);
        } else if !missing_close
            && let Some(what) = method.and_then(|target| method_attribute_position(target, &attr))
            && !attribute_reported(p, attr.span)
        {
            // 閉じ括弧の誤りは属性の外を指すこともあるため、位置の誤りを重ねない
            // （設計書 02-03「Error recovery」）。
            reject_attribute_position(p, &attr, what);
        }
        attrs.push(attr);
        p.skip_newlines();
    }
    attrs
}
fn attribute_name_error(p: &Parser, name: &Name) -> Option<Diagnostic> {
    if name.text.chars().next().is_some_and(char::is_uppercase) {
        let d = DiagBuilder::new(DiagCode::E0247).primary(name.span);
        return Some(
            if name.text == "Test" {
                d.help_edits(
                    "test",
                    vec![Edit {
                        span: name.span,
                        replacement: name.text.to_lowercase(),
                    }],
                )
            } else {
                d.help("other")
            }
            .build(),
        );
    }
    match name.text.as_str() {
        "doc" => Some(
            DiagBuilder::new(DiagCode::E0249)
                .primary(name.span)
                .help("doc")
                .build(),
        ),
        "builtin" if p.kind != SourceKind::Prelude => Some(
            DiagBuilder::new(DiagCode::E0807)
                .primary(name.span)
                .help("remove")
                .build(),
        ),
        "test" | "deprecated" | "builtin" | "external" | "extensible" | "opaque" | "proofSteps" => {
            None
        }
        _ => Some(
            DiagBuilder::new(DiagCode::E0801)
                .arg("name", &name.text)
                .primary(name.span)
                .help("allowed")
                .build(),
        ),
    }
}
fn attribute_args_error(p: &Parser, attr: &Attribute) -> Option<Diagnostic> {
    let d = match attr.name.text.as_str() {
        "opaque" if !attr.args.is_empty() => DiagBuilder::new(DiagCode::E0818).help("remove"),
        "extensible" if !attr.args.is_empty() => DiagBuilder::new(DiagCode::E0817).help("remove"),
        "external" if attr.args.len() != 3 => DiagBuilder::new(DiagCode::E0809).help("form"),
        "external" if attr.args.first().is_some_and(|arg| arg.value != "wasm") => {
            let arg = attr.args.first()?;
            return Some(
                DiagBuilder::new(DiagCode::E0810)
                    .arg("kind", &arg.value)
                    .primary(arg.span)
                    .help("wasm")
                    .build(),
            );
        }
        "external" => {
            let arg = attr.args.get(2)?;
            if let Some((instance, function)) = arg.value.rsplit_once('#')
                && (instance.is_empty() || function.is_empty())
            {
                return Some(
                    DiagBuilder::new(DiagCode::E0815)
                        .primary(arg.span)
                        .help("form")
                        .build(),
                );
            }
            return None;
        }
        "test" if attr.args.len() > 1 => DiagBuilder::new(DiagCode::E0805),
        "deprecated"
            if attr.args.len() != 1 || attr.args.first().is_some_and(|a| a.value.is_empty()) =>
        {
            DiagBuilder::new(DiagCode::E0804).help("message")
        }
        "builtin" if attr.args.len() != 1 => DiagBuilder::new(DiagCode::E0201)
            .arg("expected", text::token_name(TokenKind::StringLit))
            .arg("found", text::describe(p.peek())),
        // `@proofSteps` は値を一つだけ取る。丸括弧を書かなかった形と `()` は
        // 整数の引数を欠く構文の誤りになる。読めない値を値なしで受理しない。
        "proofSteps" if attr.integer.is_none() => DiagBuilder::new(DiagCode::E0201)
            .arg("expected", text::PROOF_STEPS_VALUE)
            .arg("found", text::NO_ARGUMENT),
        _ => return None,
    };
    Some(d.primary(attr.span).build())
}
/// `@proofSteps(n)` の引数を読めなかった理由。
#[derive(Clone, Copy, PartialEq, Eq)]
enum StepsArgError {
    /// 正の十進の整数リテラルではない
    Form,
    /// 正の十進の整数リテラルだが、手数を数える `u64` に収まらない
    TooLarge,
}

/// `@proofSteps(n)` の `n` を読む。正の十進の整数リテラルだけを受け、数字の部分の字面を返す。
/// `_` は桁の区切りとして受け、幅の接尾辞（`s8`〜`u64`）は無視する。接尾辞の型の範囲は
/// 確かめない。0・負の数・十進以外の基数は `Form`、`u64` に収まらない値は `TooLarge` にして
/// 構文の誤りへ回す。読めなかったときは字句を読み進めない（設計書 01-01「Integer literals」）。
fn proof_steps_integer(p: &mut Parser) -> Result<IntArg, StepsArgError> {
    let arg = proof_steps_literal(p).ok_or(StepsArgError::Form)?;
    // 型検査は数字の部分を同じ読み方で `u64` にする。ここで収まらない値を断り、
    // 型検査へ処理系の不具合として届かないようにする。
    if arg.digits.replace('_', "").parse::<u64>().is_err() {
        return Err(StepsArgError::TooLarge);
    }
    p.bump();
    Ok(arg)
}

/// 正の十進の整数リテラルの数字の部分を、字句を読み進めずに取り出す。
fn proof_steps_literal(p: &Parser) -> Option<IntArg> {
    if p.peek_kind() != TokenKind::IntLit {
        return None;
    }
    let token = p.peek().clone();
    let (radix, digits, suffixed) = match &token.value {
        TokenValue::Int { radix, digits } => (*radix, digits, false),
        TokenValue::WidthInt { radix, digits, .. } => (*radix, digits, true),
        TokenValue::None
        | TokenValue::Ident(_)
        | TokenValue::Float(_)
        | TokenValue::WidthFloat { .. }
        | TokenValue::Decimal(_)
        | TokenValue::Str(_)
        | TokenValue::Char(_)
        | TokenValue::Symbol(_) => return None,
    };
    if radix != 10 || digits.is_empty() || digits.starts_with('0') {
        return None;
    }
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // 字句解析は `_` と幅の接尾辞を落とす。接尾辞を除いた数字の部分を字面から取り、
    // 区切りを含む字面をそのまま持つ。接尾辞は steps の数に影響しないので無視する。
    let literal = p.snippet(token.span);
    let body_len = literal
        .bytes()
        .take_while(|b| b.is_ascii_digit() || *b == b'_')
        .count();
    let (body, suffix) = literal.split_at(body_len);
    let suffix_ok = if suffixed {
        matches!(
            suffix,
            "s8" | "s16" | "s32" | "s64" | "u8" | "u16" | "u32" | "u64"
        )
    } else {
        suffix.is_empty()
    };
    if !suffix_ok {
        return None;
    }
    if body.chars().filter(|c| *c != '_').collect::<String>() != *digits {
        return None;
    }
    let span = token.span;
    Some(IntArg {
        span,
        digits: body.to_string(),
    })
}
fn skip_attribute_arg(p: &mut Parser) {
    // 補間を式として解析すると文脈の診断が重なる。属性では引数全体を読み飛ばす
    // （設計書 02-03「Context restrictions」）。
    let mut nesting = Vec::new();
    let mut interpolation = 0_u32;
    loop {
        if p.at(TokenKind::Eof) || p.aborted {
            break;
        }
        if nesting.is_empty()
            && interpolation == 0
            && matches!(
                p.peek_kind(),
                TokenKind::Comma | TokenKind::RParen | TokenKind::Newline
            )
        {
            break;
        }
        let kind = p.peek_kind();
        if kind == TokenKind::StrStart {
            interpolation = interpolation.saturating_add(1);
        }
        if kind == TokenKind::StrEnd {
            interpolation = interpolation.saturating_sub(1);
        }
        if matches!(kind, TokenKind::LParen | TokenKind::LBracket) {
            nesting.push(kind);
        } else if matches!(kind, TokenKind::RParen | TokenKind::RBracket) {
            nesting.pop();
        }
        p.advance();
    }
}

pub(super) fn try_foreign_decl_start(p: &mut Parser, depth: u32) -> Option<PResult<Item>> {
    if p.word("typealias") {
        return Some(parse_alias_decl(p, depth));
    }
    let close = if p.at(TokenKind::Slash)
        && p.peek_nth_kind(1) == TokenKind::Star
        && p.peek_nth_kind(2) == TokenKind::Star
    {
        "*/"
    } else if p.symbol("{")
        && p.peek_nth_kind(1) == TokenKind::Minus
        && p.tokens
            .get(p.pos.saturating_add(2))
            .is_some_and(|t| matches!(&t.value, TokenValue::Symbol(s) if s == "|"))
    {
        "-}"
    } else if p.at(TokenKind::LParen)
        && p.peek_nth_kind(1) == TokenKind::Star
        && p.peek_nth_kind(2) == TokenKind::Star
    {
        "*)"
    } else {
        if foreign_attribute(p) {
            return Some(Ok(Item::Error(p.error_node_from(p.pos))));
        }
        return None;
    };
    let start = p.pos;
    let at = p.peek().span;
    // 外国語のコメントの中は Benitoite の記号として報告しない（設計書 02-03）。
    for _ in 0..3 {
        claim_advance(p);
    }
    while !p.at(TokenKind::Eof) && !p.aborted {
        if (p.at_line_start() || line_gap(p).is_some()) && super::is_decl_start(p.peek_kind()) {
            break;
        }
        let first = p.snippet(p.peek().span);
        let next = p
            .tokens
            .get(p.pos.saturating_add(1))
            .map(|t| p.snippet(t.span))
            .unwrap_or_default();
        let joined = format!("{first}{next}");
        if joined == close {
            claim_advance(p);
            claim_advance(p);
            break;
        }
        claim_advance(p);
    }
    p.suppressed = false;
    p.report(
        DiagBuilder::new(DiagCode::E0249)
            .primary(at)
            .help("doc")
            .build(),
    );
    restore_newline(p);
    Some(Ok(Item::Error(p.error_node_from(start))))
}
fn claim_advance(p: &mut Parser) {
    if p.at(TokenKind::BadSymbol) {
        p.reported_symbols.insert(p.pos);
    }
    p.advance();
}
fn foreign_attribute(p: &mut Parser) -> bool {
    let rust = p.symbol("#") && p.peek_nth_kind(1) == TokenKind::LBracket;
    let fsharp = p.at(TokenKind::LBracket) && p.peek_nth_kind(1) == TokenKind::Lt;
    if !rust && !fsharp {
        return false;
    }
    let start = p.pos;
    claim_advance(p);
    while !p.at(TokenKind::Eof) && !p.aborted {
        if (p.at_line_start() || line_gap(p).is_some()) && super::is_decl_start(p.peek_kind()) {
            break;
        }
        let closing = p.at(TokenKind::RBracket);
        claim_advance(p);
        if closing {
            break;
        }
    }
    p.suppressed = false;
    p.report(
        DiagBuilder::new(DiagCode::E0247)
            .primary(p.span_from(start))
            .help_edits(
                "test",
                vec![Edit {
                    span: p.span_from(start),
                    replacement: "@test".to_owned(),
                }],
            )
            .build(),
    );
    true
}

fn line_gap(p: &Parser) -> Option<Span> {
    let previous = p.pos.checked_sub(1).and_then(|i| p.tokens.get(i))?;
    let start = usize::try_from(previous.span.end.0).ok()?;
    let end = usize::try_from(p.peek().span.start.0).ok()?;
    let offset = p.text.get(start..end)?.iter().position(|b| *b == b'\n')?;
    let at = BytePos(u32::try_from(start.checked_add(offset)?).ok()?);
    Some(Span {
        file: p.file,
        start: at,
        end: BytePos(at.0.saturating_add(1)),
    })
}
fn restore_newline(p: &mut Parser) {
    // 外国語の `*/` の末尾の `/` と閉じていない括弧のために、改行判定が区切りを消すことがある。
    // 読み飛ばした形式の直後の物理的な改行を戻し、次の宣言を回復点として残す（設計書 02-03）。
    if p.at(TokenKind::Newline) || p.at(TokenKind::Eof) {
        return;
    }
    if let Some(span) = line_gap(p) {
        p.tokens.insert(
            p.pos,
            Token {
                kind: TokenKind::Newline,
                span,
                start_line: super::physical_line(p.text, span.start),
                end_line: super::physical_line(p.text, span.end),
                value: TokenValue::None,
            },
        );
    }
}

pub(super) fn parse_record_decl(p: &mut Parser, depth: u32) -> PResult<Item> {
    p.enter(depth)?;
    let start = p.pos;
    let keyword = p.expect(TokenKind::KwRecord)?.span;
    p.skip_newlines();
    let name = p.expect_name(TokenKind::UpperIdent, text::UPPER_NAME)?;
    let type_params = types::parse_type_params(p, depth, false)?;
    p.open_block(TokenKind::KwRecord, keyword);
    let mut fields = Vec::new();
    let mut attempted = false;
    p.skip_newlines();
    while !matches!(p.peek_kind(), TokenKind::KwEnd | TokenKind::Eof)
        && !p.aborted
        && !p.symbol("}")
    {
        if p.at(TokenKind::KwRecord) && p.peek_nth_kind(1) == TokenKind::Colon {
            attempted = true;
            p.unexpected(text::FIELD);
            let from = p.pos;
            p.advance();
            p.recover(from, Recovery::Line);
            p.skip_newlines();
            continue;
        }
        if super::is_decl_start(p.peek_kind()) {
            break;
        }
        attempted = true;
        let from = p.pos;
        if push_field(p, child(depth), &mut fields).is_err() {
            p.recover(from, Recovery::Line);
        }
        if p.pos == from {
            p.advance();
        }
        if !matches!(
            p.peek_kind(),
            TokenKind::Newline | TokenKind::KwEnd | TokenKind::Eof
        ) {
            p.unexpected(text::NEWLINE_OR_END);
            p.recover(p.pos, Recovery::Line);
        }
        p.skip_newlines();
    }
    if fields.is_empty() && !attempted && !p.aborted {
        p.unexpected(text::FIELD);
    }
    p.close_block(TokenKind::KwRecord);
    Ok(Item::Record(RecordDecl {
        id: p.node_id(),
        span: p.span_from(start),
        name,
        type_params,
        fields,
    }))
}
fn push_field(p: &mut Parser, depth: u32, out: &mut Vec<FieldDecl>) -> PResult<()> {
    p.enter(depth)?;
    let start = p.pos;
    let doc = p.docs.take_for(p.peek().span, &mut p.diagnostics);
    let name = p.expect_name(TokenKind::LowerIdent, text::LOWER_NAME)?;
    p.expect(TokenKind::Colon)?;
    let ty = *types::parse_type(p, child(depth))?;
    out.push(FieldDecl {
        id: p.node_id(),
        span: p.span_from(start),
        doc,
        name,
        ty,
    });
    Ok(())
}
pub(super) fn parse_alias_decl(p: &mut Parser, depth: u32) -> PResult<Item> {
    p.enter(depth)?;
    let start = p.pos;
    let foreign = if p.word("typealias") {
        Some(p.bump().span)
    } else {
        p.expect(TokenKind::KwType)?;
        if p.word("alias") {
            Some(p.bump().span)
        } else {
            None
        }
    };
    let name = p.expect_name(TokenKind::UpperIdent, text::UPPER_NAME)?;
    if let Some(at) = foreign {
        p.report(
            DiagBuilder::new(DiagCode::E0248)
                .arg("name", &name.text)
                .primary(at)
                .help("alias")
                .build(),
        );
    }
    let type_params = types::parse_alias_type_params(p, depth)?;
    // 型引数の後の丸括弧は値引数の宣言である。仮引数と同じ形（`名前: 型`）なので、
    // 関数の仮引数の読み方をそのまま使う。型引数の後だけを受け付け、逆の順
    // （値引数が先）はここで `=` を待つことで構文の誤りにする。
    let value_params = if p.at(TokenKind::LParen) {
        decls::parse_params(p, depth, false)?
    } else {
        Vec::new()
    };
    p.expect(TokenKind::Eq)?;
    let ty = *types::parse_type(p, child(depth))?;
    if p.symbol("|") {
        foreign::report_symbol(
            p,
            DiagBuilder::new(DiagCode::E0237)
                .primary(p.peek().span)
                .help("data")
                .build(),
        );
        while !matches!(p.peek_kind(), TokenKind::Newline | TokenKind::Eof) && !p.aborted {
            // 一つの構成子の並びについて一つだけ報告する。
            if p.symbol("|") {
                p.reported_symbols.insert(p.pos);
            }
            p.advance();
        }
    }
    Ok(Item::Alias(AliasDecl {
        id: p.node_id(),
        span: p.span_from(start),
        name,
        type_params,
        value_params,
        ty,
    }))
}
pub(super) fn parse_const_decl(p: &mut Parser, depth: u32) -> PResult<Item> {
    p.enter(depth)?;
    let start = p.pos;
    p.expect(TokenKind::KwConst)?;
    let name = p.expect_name(TokenKind::LowerIdent, text::LOWER_NAME)?;
    p.expect(TokenKind::Colon)?;
    let value_at = refinement::const_value_at(p);
    let outer = std::mem::replace(&mut p.const_value, value_at);
    let ty = types::parse_type(p, child(depth));
    p.const_value = outer;
    let ty = *ty?;
    refinement::check_const_value(p, &ty);
    p.expect(TokenKind::Eq)?;
    let value = exprs::parse_expr(p, child(depth))?;
    Ok(finish_const(p, start, name, ty, *value))
}
// 再帰の入口の枠を小さく保ち、展開で分岐が戻るのを防ぐ（設計書 02-01「Function calls and the language implementation stack」）。
#[inline(never)]
fn finish_const(p: &mut Parser, start: usize, name: Name, ty: TypeExpr, value: Expr) -> Item {
    Item::Const(ConstDecl {
        id: p.node_id(),
        span: p.span_from(start),
        name,
        ty,
        value,
    })
}

/// 開き括弧の位置から、対応する閉じ括弧も含めて飛ばす。フックの回復で共有する。
pub(super) fn skip_delimited(p: &mut Parser) {
    let mut nested = Vec::new();
    let mut previous = TokenKind::Eof;
    loop {
        if p.at(TokenKind::Eof) {
            return;
        }
        let kind = p.peek_kind();
        super::recovery_nesting(&mut nested, kind, previous);
        previous = kind;
        p.advance();
        if nested.is_empty() {
            return;
        }
    }
}

#[cfg(test)]
// 公開の parse の AST・診断・回復を契約として確かめ、
// 各規則の境界の場合を表にまとめる。内部のフックを直接呼ばず、本物の字句解析と改行判定を使う
// （test-audit の作成時の関門、設計書 07-03「Test design principles」）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::syntax::parser::{
        ParseOutput,
        test_support::{assert_recovers, codes, parse_source, position},
    };
    fn user(src: &str) -> ParseOutput {
        let (out, lex) = parse_source(src, SourceKind::User);
        assert!(lex.is_empty(), "{src}: {lex:?}");
        out
    }
    const FUNCTION: &str = "function f() -> Unit\n()\nend function";

    #[test]
    fn imports_preserve_names_aliases_and_report_order_and_paths() {
        let src =
            format!("import Lib.Text\nimport Benitoite.IO.Console as C\n{FUNCTION}\nimport Lib.A");
        let out = user(&src);
        assert_eq!(codes(&out), [DiagCode::E0219]);
        assert_eq!(out.module.imports.len(), 3);
        assert_eq!(
            out.module.imports[0]
                .path
                .iter()
                .map(|n| n.text.as_str())
                .collect::<Vec<_>>(),
            ["Lib", "Text"]
        );
        assert_eq!(out.module.imports[1].path.len(), 3);
        assert_eq!(out.module.imports[1].alias.as_ref().unwrap().text, "C");
        let d = &out.diagnostics[0];
        assert_eq!(
            d.primary.as_ref().unwrap().span.start,
            position(&src, "import Lib.A").unwrap()
        );
        assert_eq!(
            d.secondary[0].span.start,
            position(&src, "function f").unwrap()
        );
        for (src, name) in [
            ("import \"./lib/text.bnt\"", "Lib.Text"),
            ("import Text from \"./text.bnt\"", "Text"),
            ("import Lib.Text from", "Lib.Text"),
        ] {
            let full = format!("{src}\n{FUNCTION}");
            let out = user(&full);
            assert_eq!(codes(&out), [DiagCode::E0244]);
            assert!(
                out.diagnostics[0].helps[0]
                    .message
                    .contains(&format!("import {name}"))
            );
            assert!(matches!(&out.module.decls[0].item, Item::Fn(f) if f.name.text == "f"));
        }
    }

    #[test]
    fn public_and_attributes_are_attached_to_the_declaration() {
        let src = format!(
            "@test\npublic {FUNCTION}\n@test(\"adds\") {FUNCTION}\n@deprecated(\"use g\") {FUNCTION}"
        );
        let out = user(&src);
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        assert!(out.module.decls[0].public.is_some());
        let attrs: Vec<_> = out
            .module
            .decls
            .iter()
            .map(|d| {
                (
                    &d.attrs[0].name.text,
                    d.attrs[0]
                        .args
                        .iter()
                        .map(|a| a.value.as_str())
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        assert_eq!(
            attrs,
            [
                (&"test".to_owned(), vec![]),
                (&"test".to_owned(), vec!["adds"]),
                (&"deprecated".to_owned(), vec!["use g"])
            ]
        );
        let src =
            "public implement Show[T]\nend implement\nfunction after() -> Unit\n()\nend function";
        let out = user(src);
        assert_eq!(codes(&out), [DiagCode::E0221]);
        let edit = &out.diagnostics[0].helps[0].edits[0];
        assert_eq!(edit.span.start, BytePos(0));
        assert_eq!(edit.span.end, position(src, "implement").unwrap());
        assert!(edit.replacement.is_empty());
        assert!(
            matches!(out.module.decls.last().map(|d| &d.item), Some(Item::Fn(f)) if f.name.text == "after")
        );
    }

    // 公開の修飾は字句間の空白と改行によらず、宣言に同じ範囲で付く。
    // spec: 01-02 Modules and imports (first release)
    #[test]
    fn package_visibility_preserves_spans() {
        for modifier in ["public(package)", "public (package)", "public\n(package)"] {
            for decl in [
                FUNCTION,
                "const x: Integer = 1",
                "data D\n C\nend data",
                "record R\n x: Integer\nend record",
                "trait C[T]\n function f(x: T) -> T\nend trait",
                "effect E\n function op() -> Unit\nend effect",
                "type A = Integer",
            ] {
                let src = format!("{modifier} {decl}");
                let out = user(&src);
                assert!(out.diagnostics.is_empty(), "{src}: {:?}", out.diagnostics);
                let top = &out.module.decls[0];
                let public = top.public.unwrap();
                let package = top.package.unwrap();
                assert_eq!(
                    &src[public.start.0 as usize..public.end.0 as usize],
                    "public"
                );
                assert_eq!(
                    &src[package.start.0 as usize..package.end.0 as usize],
                    "(package)"
                );
            }
        }
        for src in [
            "public(package) implement Show[Integer]\nend implement",
            "implement Show[Integer]\npublic(package) function show(x: Integer) -> String\n return \"x\"\nend function\nend implement",
        ] {
            let out = user(src);
            assert_eq!(codes(&out), [DiagCode::E0221]);
            let edit = &out.diagnostics[0].helps[0].edits[0];
            assert!(
                src[edit.span.start.0 as usize..edit.span.end.0 as usize].contains("(package)")
            );
            let mut fixed = src.to_owned();
            fixed.replace_range(
                edit.span.start.0 as usize..edit.span.end.0 as usize,
                &edit.replacement,
            );
            assert!(user(&fixed).diagnostics.is_empty(), "{fixed}");
        }
    }

    // 閉じ括弧がないときに、後続の宣言を消す置き換えを示す退行を捕まえる。
    // spec: 01-02 Modules and imports (first release)
    #[test]
    fn package_visibility_repairs_only_closed_arguments() {
        for argument in [
            "crate",
            "internal",
            "",
            "other words",
            "crate(other)",
            "function",
            "type",
        ] {
            let src = format!("public({argument}) {FUNCTION}");
            let out = user(&src);
            assert_eq!(codes(&out), [DiagCode::E0253], "{src}");
            let edit = &out.diagnostics[0].helps[0].edits[0];
            assert_eq!(edit.replacement, "package");
            let mut fixed = src.clone();
            fixed.replace_range(
                edit.span.start.0 as usize..edit.span.end.0 as usize,
                &edit.replacement,
            );
            assert!(user(&fixed).diagnostics.is_empty(), "{fixed}");
        }
        for src in [
            format!("public(package {FUNCTION}"),
            "public(crate function f() -> Integer\nreturn 1\nend function".into(),
            "public(crate".into(),
        ] {
            let out = user(&src);
            assert!(
                codes(&out).contains(&DiagCode::E0201),
                "{src}: {:?}",
                out.diagnostics
            );
            assert!(
                !codes(&out).contains(&DiagCode::E0253),
                "{src}: {:?}",
                out.diagnostics
            );
        }
        for declaration in [
            "function f() -> Integer\nreturn 1\nend function",
            "record R\na: Integer\nend record",
            "data D\nA\nend data",
            "type T = Integer",
            "trait T[A]\nend trait",
            "effect E\nfunction f() -> Unit\nend effect",
            "const x: Integer = 1",
            "import A.B",
        ] {
            let src = format!("public(crate {declaration}");
            let out = user(&src);
            assert!(
                codes(&out).contains(&DiagCode::E0201),
                "{src}: {:?}",
                out.diagnostics
            );
            let diagnostic = out
                .diagnostics
                .iter()
                .find(|d| d.code == Some(DiagCode::E0201))
                .unwrap();
            let span = diagnostic.primary.as_ref().unwrap().span;
            assert_eq!(
                &src[span.start.0 as usize..span.end.0 as usize],
                declaration.split_whitespace().next().unwrap()
            );
        }
        let out = user("public(crate function Bad() -> Integer\nreturn 1\nend function");
        assert_eq!(codes(&out), [DiagCode::E0201, DiagCode::E0201]);
        let span = out.diagnostics[1].primary.as_ref().unwrap().span;
        assert_eq!(
            &"public(crate function Bad() -> Integer\nreturn 1\nend function"
                [span.start.0 as usize..span.end.0 as usize],
            "Bad"
        );
        let out = user(&format!("public(package)\n{FUNCTION}"));
        assert!(!out.diagnostics.is_empty());
    }

    #[test]
    fn invalid_attributes_report_one_diagnostic_per_attribute() {
        for (attr, code) in [
            ("@Test", DiagCode::E0247),
            ("@Other(1)", DiagCode::E0247),
            ("@doc", DiagCode::E0249),
            ("@inline(x)", DiagCode::E0801),
            ("@test(\"a\", \"b\")", DiagCode::E0805),
            ("@deprecated", DiagCode::E0804),
            ("@deprecated(\"\")", DiagCode::E0804),
            ("@deprecated(\"a\", \"b\")", DiagCode::E0804),
            ("@test @test", DiagCode::E0803),
            ("@deprecated(x)", DiagCode::E0220),
            ("@deprecated(\"a${x}\")", DiagCode::E0220),
            ("@Test(\"a${x}\")", DiagCode::E0247),
            ("@extensible(\"reason\")", DiagCode::E0817),
            ("@extensible(\"a${x}\")", DiagCode::E0220),
            ("@extensible", DiagCode::E0802),
        ] {
            let src = format!("{attr}\n{FUNCTION}");
            let out = user(&src);
            assert_eq!(codes(&out), [code], "{src}: {:?}", out.diagnostics);
            let d = &out.diagnostics[0];
            if attr == "@Test" {
                let edit = &d.helps[0].edits[0];
                assert_eq!(edit.span.start, BytePos(1));
                assert_eq!(edit.span.end, BytePos(5));
                assert_eq!(edit.replacement, "test");
            }
            if code == DiagCode::E0803 {
                assert_eq!(d.secondary[0].span.start, BytePos(0));
                assert_eq!(d.primary.as_ref().unwrap().span.start, BytePos(6));
                assert_eq!(d.helps[0].edits[0].span.start, BytePos(6));
                assert!(d.helps[0].edits[0].replacement.is_empty());
            }
            if code == DiagCode::E0220 {
                let needle = if attr.contains("${") {
                    "\"a${x}\""
                } else {
                    "x"
                };
                assert_eq!(
                    d.primary.as_ref().unwrap().span.start,
                    position(&src, needle).unwrap()
                );
            }
        }
        assert_recovers("@test\ndata D\nC\nend data", &[DiagCode::E0802]);
        // 構文の E0201 を除き、属性の位置の E0802 を確かめる。
        let out = user("@deprecated(\"x\")\nimplement Show[T]\nend implement");
        assert_eq!(
            codes(&out)
                .into_iter()
                .filter(|c| *c != DiagCode::E0201)
                .collect::<Vec<_>>(),
            [DiagCode::E0802]
        );
        for decl in [
            "const n: Integer = 1",
            "type N = Integer",
            "record R\nx: Integer\nend record",
            "data D\nC\nend data",
        ] {
            let out = user(&format!("@deprecated(\"use another\")\n{decl}"));
            assert!(out.diagnostics.is_empty(), "{decl}: {:?}", out.diagnostics);
        }
    }

    // 属性の適用条件は構文解析の公開結果で確かめる。他の段ではこの拒否に到達しない。
    #[test]
    fn opaque_attribute_contract() {
        for declaration in [
            "record R\n raw: Integer\nend record",
            "data D\n C(Integer)\nend data",
        ] {
            for visibility in ["public", "public(package)"] {
                for attribute in ["@opaque", "@opaque()", "@opaque @deprecated(\"old\")"] {
                    let out = user(&format!("{attribute}\n{visibility} {declaration}"));
                    assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
                    assert_eq!(out.module.decls[0].attrs[0].name.text, "opaque");
                }
            }
        }
        for (source, expected) in [
            (
                "@opaque\nrecord R\n raw: Integer\nend record",
                vec![DiagCode::E0820],
            ),
            (
                "@opaque(\"x\")\npublic data D\n C\nend data",
                vec![DiagCode::E0818],
            ),
            (
                "@opaque(x)\npublic data D\n C\nend data",
                vec![DiagCode::E0220],
            ),
            (
                "@opaque @opaque\npublic data D\n C\nend data",
                vec![DiagCode::E0803],
            ),
            (
                "@opaque @extensible\npublic data D\n C\nend data",
                vec![DiagCode::E0819],
            ),
            (
                "@extensible @opaque\npublic record R\n raw: Integer\nend record",
                vec![DiagCode::E0819],
            ),
            (
                "@opaque\npublic type Alias = Integer",
                vec![DiagCode::E0802],
            ),
            (
                "@opaque\nfunction f() -> Unit\n ()\nend function",
                vec![DiagCode::E0802],
            ),
            (
                "@opaque @external(\"wasm\", \"x.wasm\", \"t\")\npublic type X",
                vec![DiagCode::E0802, DiagCode::E0819],
            ),
        ] {
            assert_eq!(codes(&user(source)), expected, "{source}");
        }
    }

    // 関門: 公開の解析結果で属性の受理と適用先を守る。既存の属性では型限定の
    // 位置規則を確かめられず、型表の直接設定では解析からの欠落を捕まえられない。
    #[test]
    fn extensible_attributes_accept_only_data_and_records() {
        for visibility in ["", "public ", "public(package) "] {
            for decl in ["data D\nC\nend data", "record R\nx: Integer\nend record"] {
                for attr in [
                    "@extensible",
                    "@extensible()",
                    "@extensible @deprecated(\"use another\")",
                ] {
                    let src = format!("{attr}\n{visibility}{decl}");
                    let out = user(&src);
                    assert!(out.diagnostics.is_empty(), "{src}: {:?}", out.diagnostics);
                    assert_eq!(out.module.decls[0].attrs[0].name.text, "extensible");
                    assert!(out.module.decls[0].attrs[0].args.is_empty());
                    if attr.contains("@deprecated") {
                        assert_eq!(out.module.decls[0].attrs.len(), 2);
                        assert_eq!(out.module.decls[0].attrs[1].name.text, "deprecated");
                        assert_eq!(out.module.decls[0].attrs[1].args[0].value, "use another");
                    }
                }
            }
        }
        for decl in [
            "type N = Integer",
            "@external(\"wasm\", \"x.wasm\", \"t\")\ntype Opaque",
            "const n: Integer = 1",
        ] {
            assert_recovers(&format!("@extensible\n{decl}"), &[DiagCode::E0802]);
        }
        assert_eq!(codes(&user("@extensible")), [DiagCode::E0201]);
        let out = user("@extensible(x)\ndata D\nC\nend data");
        assert_eq!(codes(&out), [DiagCode::E0220]);
        assert_eq!(
            out.diagnostics[0].primary.as_ref().unwrap().span.start,
            BytePos(12)
        );
        assert_recovers("data D\n@extensible C\nend data", &[DiagCode::E0201]);
        let out = user("@extensible @extensible\ndata D\nC\nend data");
        assert_eq!(codes(&out), [DiagCode::E0803]);
        assert_eq!(out.diagnostics[0].secondary[0].span.start, BytePos(0));
        assert_eq!(
            out.diagnostics[0].primary.as_ref().unwrap().span.start,
            BytePos(12)
        );
    }

    #[test]
    fn builtin_signatures_and_missing_bodies_preserve_the_next_function() {
        let src = format!(
            "@builtin(\"Integer.add\")\nfunction add(a: Integer, b: Integer) -> Integer\n{FUNCTION}"
        );
        for (kind, expected) in [
            (SourceKind::Prelude, vec![]),
            (SourceKind::User, vec![DiagCode::E0807]),
        ] {
            let (out, lex) = parse_source(&src, kind);
            assert!(lex.is_empty());
            assert_eq!(codes(&out), expected);
            assert!(matches!(&out.module.decls[0].item, Item::Fn(f) if f.body.is_none()));
            assert!(matches!(&out.module.decls[1].item, Item::Fn(f) if f.body.is_some()));
        }
        let out = user(&format!("function missing() -> Unit\n{FUNCTION}"));
        assert_eq!(codes(&out), [DiagCode::E0808]);
        assert!(out.diagnostics[0].message.contains("missing"));
        assert!(matches!(&out.module.decls[0].item, Item::Fn(f) if f.body.is_none()));
        assert!(matches!(&out.module.decls[1].item, Item::Fn(f) if f.name.text == "f"));
        for attr in ["@builtin", "@builtin(\"a\", \"b\")"] {
            let (out, _) = parse_source(
                &format!("{attr}\nfunction native() -> Unit"),
                SourceKind::Prelude,
            );
            assert_eq!(codes(&out), [DiagCode::E0201]);
        }
    }

    #[test]
    fn missing_method_bodies_suggest_only_writing_the_body() {
        // 実装のメソッドに `@external` は書けない（E0802）ので、E0808 の案内に含めない。
        // トップレベルの関数には今までどおり両方を示す。
        let helps = |out: &ParseOutput| -> Vec<String> {
            out.diagnostics
                .iter()
                .flat_map(|d| d.helps.iter().map(|h| h.message.clone()))
                .collect()
        };
        let trait_decl = "trait Describe[T]\nfunction describe(value: T) -> String\nend trait\n";
        let method = format!(
            "{trait_decl}implement Describe[Integer]\nfunction describe(value: Integer) -> String\nfunction other(value: Integer) -> String\nreturn \"other\"\nend function\nend implement\n{FUNCTION}"
        );
        let attributed = format!(
            "{trait_decl}implement Describe[Integer]\n@proofSteps(100)\nfunction describe(value: Integer) -> String\nfunction other(value: Integer) -> String\nreturn \"other\"\nend function\nend implement\n{FUNCTION}"
        );
        for src in [method, attributed] {
            let out = user(&src);
            // 欠けた本体の後のメソッドも読み、続く `end function` と `end implement` に誤りを出さない。
            assert_eq!(
                codes(&out),
                [DiagCode::E0808],
                "{src}: {:?}",
                out.diagnostics
            );
            let messages = helps(&out);
            assert_eq!(messages.len(), 1, "{src}: {messages:?}");
            assert!(!messages[0].contains("@external"), "{src}: {messages:?}");
            let Item::Impl(implementation) = &out.module.decls[1].item else {
                panic!("expected the implementation: {src}");
            };
            let methods: Vec<_> = implementation
                .fns
                .iter()
                .map(|f| (f.decl.name.text.as_str(), f.decl.body.is_some()))
                .collect();
            assert_eq!(methods, [("describe", false), ("other", true)], "{src}");
        }
        let out = user(&format!("function missing() -> Unit\n{FUNCTION}"));
        let messages = helps(&out);
        assert_eq!(messages.len(), 2, "{messages:?}");
        assert!(messages[1].contains("@external"), "{messages:?}");
        // `@test` の付いた関数（`@external` と並べると E0813）と型の引数を持つ関数
        // （`@external` の関数は型の引数を持てず E0811）にも、本体を書く案だけを示す。
        for src in [
            format!("@test\nfunction missing() -> Unit\n{FUNCTION}"),
            format!("function missing[T](value: T) -> T\n{FUNCTION}"),
        ] {
            let out = user(&src);
            assert_eq!(
                codes(&out),
                [DiagCode::E0808],
                "{src}: {:?}",
                out.diagnostics
            );
            let messages = helps(&out);
            assert_eq!(messages.len(), 1, "{src}: {messages:?}");
            assert!(!messages[0].contains("@external"), "{src}: {messages:?}");
        }
        // 型クラスのメソッドの宣言は本体を持たないので、E0808 の経路を通らない。
        assert_eq!(
            codes(&user(&format!(
                "trait Describe[T]\nfunction describe(value: T) -> String\nfunction other(value: T) -> String\nend trait\n{FUNCTION}"
            ))),
            Vec::<DiagCode>::new()
        );
    }

    #[test]
    fn record_field_refinement_is_parsed() {
        // record の欄の型でも、前に宣言した欄を参照する篩を型として読む。
        // 欄どうしの依存と順序の検査は後の段に任せ、ここでは構文として読めることを確かめる。
        let src =
            "record Span\nlow: Integer\nhigh: refinement(h: Integer) where low <= h\nend record\n";
        let out = user(src);
        assert!(out.diagnostics.is_empty(), "{src}: {:?}", out.diagnostics);
        let Item::Record(record) = &out.module.decls[0].item else {
            panic!("expected a record: {src}");
        };
        assert_eq!(
            record
                .fields
                .iter()
                .map(|field| field.name.text.as_str())
                .collect::<Vec<_>>(),
            ["low", "high"]
        );
        let TypeExpr::Refined(refined) = &record.fields[1].ty else {
            panic!("expected a refined field type: {src}");
        };
        assert_eq!(refined.binder.text, "h");
        assert!(matches!(
            refined.base.as_ref(),
            TypeExpr::Named(named)
                if named.path.last().is_some_and(|name| name.text == "Integer")
        ));
        let Expr::Binary(comparison) = refined.pred.as_ref() else {
            panic!("expected a comparison: {src}");
        };
        assert_eq!(comparison.op, BinOp::Le);
        assert!(matches!(
            comparison.lhs.as_ref(),
            Expr::Name(name) if name.path.last().is_some_and(|part| part.text == "low")
        ));
    }

    #[test]
    fn aliases_constants_and_record_declarations_build_their_ast() {
        let src = "type UserId = Integer\ntype Validator[T] = function(value: T) -> Result[T, String]\nrecord Person\nname: String\nage: Integer\nend record";
        let out = user(src);
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        assert!(
            matches!(&out.module.decls[0].item, Item::Alias(a) if a.name.text == "UserId" && matches!(a.ty, TypeExpr::Named(_)))
        );
        assert!(
            matches!(&out.module.decls[1].item, Item::Alias(a) if a.type_params.len() == 1 && matches!(a.ty, TypeExpr::Fn(_)))
        );
        let Item::Record(r) = &out.module.decls[2].item else {
            panic!()
        };
        assert_eq!(
            r.fields
                .iter()
                .map(|f| f.name.text.as_str())
                .collect::<Vec<_>>(),
            ["name", "age"]
        );
        for (src, code) in [
            ("type T = A | B | C", DiagCode::E0237),
            ("type alias X = Integer", DiagCode::E0248),
            ("typealias X = Integer", DiagCode::E0248),
            ("const x = 1", DiagCode::E0201),
            ("record Empty\nend record", DiagCode::E0201),
        ] {
            assert_recovers(src, &[code]);
            if code != DiagCode::E0201 {
                let out = user(src);
                assert!(matches!(&out.module.decls[0].item, Item::Alias(_)));
            }
        }
        let src = "const maxRetries: Integer = 3\npublic const defaultPort: Integer = 8000 + 80\nconst greeting: String = \"hello, ${defaultPort}\"\nconst primaryColors: List[Color] = [Color.Red, Color.Green, Color.Blue]\nconst statusNames: Map[Integer, String] = Map.fromList([Pair(200, \"OK\"), Pair(404, \"Not Found\")])";
        let out = user(src);
        // 誤りがあっても構文の E0201 だけで、宣言が 5 個とも残ることを確かめる。
        assert!(codes(&out).iter().all(|c| *c == DiagCode::E0201));
        assert_eq!(out.module.decls.len(), 5);
        assert!(
            out.module
                .decls
                .iter()
                .all(|d| matches!(d.item, Item::Const(_)))
        );
        assert!(
            matches!(&out.module.decls[4].item, Item::Const(c) if matches!(c.value, Expr::Call(_)))
        );
    }

    #[test]
    fn documentation_is_attached_and_also_preserved_as_comments() {
        let src = "\u{feff}#!/usr/bin/env benitoite\r\n//! Module.\r\n//! More.\r\n\r\nimport Lib.Text\r\n/// First.\r\n/// Second.\r\n@test\r\npublic function f() -> Unit\r\n()\r\nend function\r\nrecord R\r\n  /// Field.\r\n  value: Integer\r\nend record\r\ndata D\r\n  /// Constructor.\r\n  C\r\nend data";
        let out = user(src);
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        assert_eq!(out.module.doc.as_ref().unwrap().text, " Module.\n More.");
        assert_eq!(
            out.module.decls[0].doc.as_ref().unwrap().text,
            " First.\n Second."
        );
        let doc = out.module.decls[0].doc.as_ref().unwrap();
        assert_eq!(doc.span.start, position(src, "/// First.").unwrap());
        assert_eq!(doc.span.end.0, position(src, "/// Second.").unwrap().0 + 11);
        assert!(
            matches!(&out.module.decls[1].item, Item::Record(r) if r.fields[0].doc.as_ref().unwrap().text == " Field.")
        );
        assert!(
            matches!(&out.module.decls[2].item, Item::Data(d) if d.variants[0].doc.as_ref().unwrap().text == " Constructor.")
        );
        assert_eq!(out.comments.len(), 6);
        let out = user("//! Only docs.");
        assert!(out.diagnostics.is_empty());
        assert!(out.module.decls.is_empty());
        assert_eq!(out.module.doc.unwrap().text, " Only docs.");
        // 字句解析が先頭の BOM を読み飛ばしても、宣言の説明は先頭の行に書ける。
        for prefix in ["", "\u{feff}"] {
            let src = format!("{prefix}/// First declaration.\n{FUNCTION}");
            let out = user(&src);
            assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
            assert_eq!(
                out.module.decls[0].doc.as_ref().unwrap().text,
                " First declaration."
            );
        }
    }

    #[test]
    fn misplaced_docs_and_foreign_forms_report_repairs_and_recover() {
        for (src, code, marker) in [
            (
                "function f() -> Unit\n/// inner\n()\nend function",
                DiagCode::E0228,
                "///",
            ),
            (
                "/// detached\n\nfunction f() -> Unit\n()\nend function",
                DiagCode::E0228,
                "///",
            ),
            (
                "/// detached\n// normal\nfunction f() -> Unit\n()\nend function",
                DiagCode::E0228,
                "///",
            ),
            ("import Lib.A\n//! misplaced", DiagCode::E0229, "//!"),
            ("\n//! misplaced", DiagCode::E0229, "//!"),
            ("const x: Integer = 0 /// inline", DiagCode::E0228, "///"),
            ("/** doc */", DiagCode::E0249, "/**"),
            ("{-| doc -}", DiagCode::E0249, "{-|"),
            ("(** doc *)", DiagCode::E0249, "(**"),
        ] {
            let full = format!("{src}\n{FUNCTION}");
            let out = user(&full);
            assert_eq!(codes(&out), [code], "{full}: {:?}", out.diagnostics);
            assert_eq!(
                out.diagnostics[0].primary.as_ref().unwrap().span.start,
                position(&full, marker).unwrap()
            );
            if matches!(code, DiagCode::E0228 | DiagCode::E0229) {
                let edit = &out.diagnostics[0].helps[0].edits[0];
                assert_eq!(edit.replacement, "//");
                assert_eq!(edit.span.end.0 - edit.span.start.0, 3);
            }
            assert!(
                matches!(out.module.decls.last().map(|d| &d.item), Some(Item::Fn(_))),
                "{full}: {:?}",
                out.module.decls
            );
        }
        for src in ["#[test]", "[<Test>]"] {
            assert_recovers(src, &[DiagCode::E0247]);
            let out = user(&format!("{src}\n{FUNCTION}"));
            assert_eq!(out.diagnostics[0].helps[0].edits[0].replacement, "@test");
        }
        let trailing = user("/// trailing");
        assert_eq!(codes(&trailing), [DiagCode::E0228]);
        let out = user(&format!("/// detached\n\n/// attached\n{FUNCTION}"));
        assert_eq!(codes(&out), [DiagCode::E0228]);
        assert_eq!(out.module.decls[0].doc.as_ref().unwrap().text, " attached");
    }

    #[test]
    fn standard_library_sources_parse_as_prelude() {
        for module in crate::prelude::STDLIB {
            let name = module.path.join("/");
            let (out, lex) = parse_source(module.text, SourceKind::Prelude);
            assert!(lex.is_empty(), "{name}: {lex:?}");
            assert!(out.diagnostics.is_empty(), "{name}: {:?}", out.diagnostics);
            assert!(out.module.doc.is_some(), "{name}");
            // 署名を原文から切り出す生成器が効果を落とさないよう、標準ソースは個別宣言で契約を書く
            // （設計書 06-06「Bundled Agent Skill layout」）。
            assert!(out.module.file_uses.is_none(), "{name}: file-level effects");
        }
    }

    #[test]
    fn proof_steps_takes_one_positive_decimal_integer() {
        // 属性の引数に、この属性だけ整数リテラルを取る。`_` は桁の区切りとして受け、
        // 幅の接尾辞は無視する（接尾辞の型の範囲は確かめない）。
        for (argument, digits) in [
            ("200000", "200000"),
            ("1", "1"),
            ("1_000", "1_000"),
            ("200000u64", "200000"),
            ("1_000s32", "1_000"),
            ("300u8", "300"),
            // 手数を数える `u64` の上限ちょうどは読める。
            ("18446744073709551615", "18446744073709551615"),
        ] {
            let source = format!("@proofSteps({argument})\n{FUNCTION}");
            let out = user(&source);
            assert!(
                out.diagnostics.is_empty(),
                "{source}: {:?}",
                out.diagnostics
            );
            let attr = &out.module.decls[0].attrs[0];
            assert_eq!(attr.name.text, "proofSteps");
            assert!(attr.args.is_empty(), "{attr:?}");
            let Some(integer) = &attr.integer else {
                panic!("expected the integer argument: {attr:?}")
            };
            // 数字の部分の字面をそのまま持ち、位置は接尾辞を含むリテラル全体を指す。
            assert_eq!(integer.digits, digits, "{source}");
            let start = usize::try_from(integer.span.start.0).unwrap();
            let end = usize::try_from(integer.span.end.0).unwrap();
            assert_eq!(source.get(start..end), Some(argument), "{source}");
        }

        // 0（`0u64` を含む）・負の数・十進以外の基数（`0xffu8` を含む）・文字列・
        // 引数の欠落と二つ目の引数は、正の十進の整数リテラルではない。
        for argument in [
            "0",
            "0u64",
            "-1",
            "0x10",
            "0xffu8",
            "0b1010u16",
            "\"200000\"",
            "",
            "1, 2",
            // `u64` に収まらない値は、型検査へ届く前に構文の誤りにする。
            "18446744073709551616",
            "18_446_744_073_709_551_616u64",
        ] {
            let source = format!("@proofSteps({argument})\n{FUNCTION}");
            let out = user(&source);
            assert_eq!(
                codes(&out),
                [DiagCode::E0201],
                "{source}: {:?}",
                out.diagnostics
            );
            assert!(
                out.module
                    .decls
                    .iter()
                    .any(|d| matches!(&d.item, Item::Fn(f) if f.name.text == "f")),
                "{source}: the declaration after the error was lost"
            );
        }
        let source = format!("@proofSteps\n{FUNCTION}");
        let out = user(&source);
        assert_eq!(
            codes(&out),
            [DiagCode::E0201],
            "{source}: {:?}",
            out.diagnostics
        );

        // 付けられるのはトップレベルの関数だけである。data・record・型の別名・定数は
        // トップレベルでも関数ではないので、E0802 にする。
        for decl in [
            "const x: Integer = 1",
            "type Cell = Integer",
            "data D\n C\nend data",
            "record R\n x: Integer\nend record",
        ] {
            let source = format!("@proofSteps(1)\n{decl}\n");
            let out = user(&source);
            assert_eq!(
                codes(&out),
                [DiagCode::E0802],
                "{source}: {:?}",
                out.diagnostics
            );
        }
    }
}

#[cfg(test)]
// テストの失敗は panic で表す（AGENTS.md「`#[allow]` を書いてよい箇所」）。
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod external_tests {
    use super::*;
    use crate::syntax::parser::test_support::{assert_recovers, codes, parse_source};

    #[test]
    fn external_header_rules_and_body_recovery() {
        // spec: 01-02 Attributes (first release)
        let attr = "@external(\"wasm\", \"wasm/x.wasm\", \"f\")";
        for (source, expected) in [
            (
                "@external(\"wasm\")\nfunction f() -> Unit".into(),
                DiagCode::E0809,
            ),
            (
                "@external(\"native\", \"x.wasm\", \"f\")\nfunction f() -> Unit".into(),
                DiagCode::E0810,
            ),
            (
                format!("{attr}\nfunction f[T: equality]() -> T"),
                DiagCode::E0811,
            ),
            (
                format!("{attr}\nfunction f[effect E]() -> Unit"),
                DiagCode::E0811,
            ),
            (
                format!("{attr}\n@test\nfunction f() -> Unit"),
                DiagCode::E0813,
            ),
            (
                format!("@test\n{attr}\nfunction f() -> Unit"),
                DiagCode::E0813,
            ),
            (
                format!("{attr}\nfunction f() -> Unit\n()\nend function"),
                DiagCode::E0814,
            ),
            (format!("{attr}\nconst x: Integer = 1"), DiagCode::E0802),
            (format!("{attr}\ntype Cell[T]"), DiagCode::E0811),
            (format!("@test\n{attr}\ntype Cell"), DiagCode::E0802),
            (format!("{attr}\ntype Cell = Integer"), DiagCode::E0802),
        ] {
            assert_recovers(&source, &[expected]);
        }
        for prefix in ["", "@deprecated(\"use g\")\n"] {
            for public in ["", "public "] {
                let source = format!("{prefix}{attr}\n{public}function f() -> Unit\n");
                let (output, lexical) = parse_source(&source, SourceKind::User);
                assert!(lexical.is_empty());
                assert!(
                    codes(&output).is_empty(),
                    "{source}: {:?}",
                    output.diagnostics
                );
                assert!(matches!(&output.module.decls[0].item, Item::Fn(f) if f.body.is_none()));
            }
        }
        // 右辺のない通常の type は、既存の data の書き方の診断を保つ。
        let (out, _) = parse_source("type Cell", SourceKind::User);
        assert!(codes(&out).contains(&DiagCode::E0233));
        // spec: 01-02 External function declarations
        for public in ["", "public ", "public(package) "] {
            let (out, lexical) =
                parse_source(&format!("{attr}\n{public}type Cell"), SourceKind::User);
            assert!(lexical.is_empty());
            assert!(codes(&out).is_empty(), "{:?}", out.diagnostics);
            assert!(matches!(out.module.decls[0].item, Item::ExternalType(_)));
        }
        let source = format!("{attr}\n@builtin(\"x\")\nfunction f() -> Unit");
        let (output, _) = parse_source(&source, SourceKind::Prelude);
        assert_eq!(codes(&output), vec![DiagCode::E0813]);
    }
}
