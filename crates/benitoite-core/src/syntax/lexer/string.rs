//! 文字列と補間の切り出し（設計書 01-01「String literals」「Multiline strings and raw strings (first release)」、02-03）。
//! 字下げを先に調べ、読み進める位置は元のソースのバイト位置のまま保つ。

use super::*;

struct Layout {
    begin: usize,
    closing_line: usize,
    close: usize,
    indent: Vec<u8>,
}

#[derive(Clone, Copy)]
enum Mode {
    Content,
    Expr { start: usize, mark: usize },
}

struct Frame {
    start: usize,
    part: usize,
    mark: usize,
    diag_mark: usize,
    pending_mark: usize,
    raw: bool,
    layout: Option<Layout>,
    interpolated: bool,
    ok: bool,
    mode: Mode,
    value: String,
}

impl Lexer<'_> {
    /// 文脈を積んで進める。入れ子の文字列からこの関数を呼ばない（設計書 02-03「Lexing string interpolation and multiline strings」）。
    pub(super) fn string(&mut self, start: usize, raw: bool) -> usize {
        let (frame, mut i) = self.open_string(start, raw);
        let mut stack = vec![frame];
        while let Some(mut frame) = stack.pop() {
            match frame.mode {
                Mode::Expr { start: expr, mark } => {
                    if self.byte(i).is_none() || self.is_newline(i) {
                        self.report(
                            DiagBuilder::new(DiagCode::E0119)
                                .primary(self.span(expr, add(expr, 2)))
                                .help("one_line"),
                        );
                        frame.ok = false;
                        self.finish_string(frame, i);
                        // 外側の式も同じ行で閉じられなかった。改行は通常の工程で印にする。
                        continue;
                    }
                    match self.byte(i) {
                        Some(b'}') => {
                            if self.tokens.len() == mark {
                                self.report(
                                    DiagBuilder::new(DiagCode::E0118)
                                        .primary(self.span(expr, add(i, 1)))
                                        .help("escape"),
                                );
                                frame.ok = false;
                            }
                            frame.part = i;
                            frame.mode = Mode::Content;
                            i = add(i, 1);
                            stack.push(frame);
                        }
                        Some(b'"') => {
                            i = self.open_nested_string(&mut stack, frame, i, false, expr);
                        }
                        Some(b'r') if self.byte(add(i, 1)) == Some(b'"') => {
                            i = self.open_nested_string(&mut stack, frame, i, true, expr);
                        }
                        Some(b'/') if self.byte(add(i, 1)) == Some(b'/') => {
                            self.report(
                                DiagBuilder::new(DiagCode::E0120)
                                    .primary(self.span(i, add(i, 2)))
                                    .help("move"),
                            );
                            frame.ok = false;
                            i = add(i, 2);
                            stack.push(frame);
                        }
                        Some(_) => {
                            self.interpolation = Some(InterpolationId {
                                file: self.file,
                                start: byte_pos(expr),
                            });
                            i = self.step(i);
                            self.interpolation = None;
                            stack.push(frame);
                        }
                        None => {}
                    }
                }
                Mode::Content => {
                    let multiline = frame.layout.is_some();
                    let close = frame.layout.as_ref().map(|layout| layout.close);
                    if (close == Some(i) && self.byte(i).is_some())
                        || (!multiline && self.byte(i) == Some(b'"'))
                    {
                        let end = add(i, if multiline { 3 } else { 1 });
                        self.finish_string(frame, end);
                        i = end;
                        continue;
                    }
                    if self.byte(i).is_none() || (!multiline && self.is_newline(i)) {
                        let code = if multiline {
                            DiagCode::E0123
                        } else {
                            DiagCode::E0108
                        };
                        let mut builder = DiagBuilder::new(code).primary(self.span(frame.start, i));
                        if multiline {
                            builder = builder
                                .primary(self.span(
                                    frame.start,
                                    add(frame.start, if frame.raw { 4 } else { 3 }),
                                ))
                                .help("close");
                        } else {
                            builder = builder.help("one_line").help("multi_line");
                        }
                        self.report_at(frame.diag_mark, builder);
                        frame.ok = false;
                        self.finish_string(frame, i);
                        continue;
                    }
                    if let Some(layout) = &frame.layout {
                        if i == layout.closing_line {
                            i = layout.close;
                            stack.push(frame);
                            continue;
                        }
                        if i == layout.begin || self.byte(i.saturating_sub(1)) == Some(b'\n') {
                            let line_end = self.line_end(i);
                            match line_indent(self.text, i, line_end, &layout.indent) {
                                LineIndent::Blank(end) => i = end,
                                LineIndent::Indented(next) => i = next,
                                LineIndent::Mismatch => {
                                    self.report(
                                        DiagBuilder::new(DiagCode::E0122)
                                            .primary(
                                                self.span(
                                                    i,
                                                    add(i, layout.indent.len()).min(line_end),
                                                ),
                                            )
                                            .secondary(
                                                self.span(layout.close, add(layout.close, 3)),
                                                "closing",
                                            )
                                            .note("same_chars"),
                                    );
                                    frame.ok = false;
                                }
                            }
                            // 字下げを除いた位置が行頭と等しい場合も、同じ行を再処理しない。
                        }
                    }
                    if multiline && self.is_newline(i) {
                        frame.value.push('\n');
                        i = self.after_newline(i);
                    } else if !frame.raw
                        && self.byte(i) == Some(b'$')
                        && self.byte(add(i, 1)) == Some(b'{')
                    {
                        let kind = if frame.interpolated {
                            TokenKind::StrMid
                        } else {
                            TokenKind::StrStart
                        };
                        self.push(
                            kind,
                            frame.part,
                            add(i, 2),
                            TokenValue::Str(std::mem::take(&mut frame.value)),
                        );
                        frame.interpolated = true;
                        frame.mode = Mode::Expr {
                            start: i,
                            mark: self.tokens.len(),
                        };
                        i = add(i, 2);
                    } else if !frame.raw
                        && multiline
                        && self.byte(i) == Some(b'\\')
                        && self.is_newline(add(i, 1))
                    {
                        i = self.after_newline(add(i, 1));
                    } else {
                        let limit = self.line_end(i).min(close.unwrap_or(self.text.len()));
                        let (next, unit) = if frame.raw && self.byte(i) == Some(b'\\') {
                            (add(i, 1), Some('\\'))
                        } else {
                            self.literal_unit(i, limit, Quote::Double)
                        };
                        match unit {
                            Some(c) => frame.value.push(c),
                            None => frame.ok = false,
                        }
                        i = next;
                    }
                    stack.push(frame);
                }
            }
        }
        i
    }

    /// 入れ子の開きが改行を含んでも、補間の式はその改行の手前で終える（設計書 01-01「String literals」）。
    fn open_nested_string(
        &mut self,
        stack: &mut Vec<Frame>,
        mut frame: Frame,
        i: usize,
        raw: bool,
        expr: usize,
    ) -> usize {
        let limit = self.line_end(i);
        let (nested, next) = self.open_string(i, raw);
        if next > limit {
            self.report(
                DiagBuilder::new(DiagCode::E0119)
                    .primary(self.span(expr, add(expr, 2)))
                    .help("one_line"),
            );
            frame.ok = false;
            self.finish_string(frame, limit);
            limit
        } else {
            stack.push(frame);
            stack.push(nested);
            next
        }
    }

    fn open_string(&mut self, start: usize, raw: bool) -> (Frame, usize) {
        let diag_mark = self.diagnostics.len();
        let quote = add(start, usize::from(raw));
        let multi = self.slice(quote, add(quote, 3)) == b"\"\"\"";
        let mut begin = add(quote, if multi { 3 } else { 1 });
        let mut ok = true;
        let layout = if multi {
            let end = self.line_end(begin);
            if begin != end {
                self.report(
                    DiagBuilder::new(DiagCode::E0121)
                        .primary(self.span(begin, end))
                        .help_edits(
                            "newline",
                            vec![Edit {
                                span: self.span(begin, begin),
                                replacement: String::from("\n"),
                            }],
                        ),
                );
                ok = false;
            }
            // 開きの行は内容に含めず、場所によらない文字集合の制限だけを検査する。
            self.scan_raw(begin, end);
            let content = if self.is_newline(end) {
                self.after_newline(end)
            } else {
                begin
            };
            let (closing_line, close) = self
                .find_multiline_close(content, raw)
                .unwrap_or((self.text.len(), self.text.len()));
            let indent = self.slice(closing_line, close).to_vec();
            begin = content;
            Some(Layout {
                begin,
                closing_line,
                close,
                indent,
            })
        } else {
            None
        };
        (
            Frame {
                start,
                part: start,
                mark: self.tokens.len(),
                diag_mark,
                pending_mark: self.pending.len(),
                raw,
                layout,
                interpolated: false,
                ok,
                mode: Mode::Content,
                value: String::new(),
            },
            begin,
        )
    }

    fn finish_string(&mut self, frame: Frame, end: usize) {
        if !frame.ok {
            // 消した記号の字句は parser に届かない。数の診断は、文字列全体が
            // 不正でも元の誤りなので保つ（設計書 02-03「Lexical errors」）。
            let removed = self.pending.split_off(frame.pending_mark);
            self.pending.extend(
                removed
                    .into_iter()
                    .filter(|pending| matches!(pending.kind, PendingKind::Number(_))),
            );
            self.tokens.truncate(frame.mark);
            self.push(TokenKind::Error, frame.start, end, TokenValue::None);
        } else {
            let kind = if frame.interpolated {
                TokenKind::StrEnd
            } else {
                TokenKind::StringLit
            };
            self.push(kind, frame.part, end, TokenValue::Str(frame.value));
        }
    }

    fn is_newline(&self, i: usize) -> bool {
        self.byte(i) == Some(b'\n')
            || (self.byte(i) == Some(b'\r') && self.byte(add(i, 1)) == Some(b'\n'))
    }

    fn after_newline(&self, i: usize) -> usize {
        add(i, if self.byte(i) == Some(b'\r') { 2 } else { 1 })
    }

    /// 閉じを探す間も文脈を積む。補間の中の引用符を外側の閉じと取り違えないため。
    fn find_multiline_close(&self, begin: usize, raw: bool) -> Option<(usize, usize)> {
        find_multiline_close_in(self.text, begin, raw)
    }
}

/// 複数行リテラルの行頭の字下げの読み取り結果。
enum LineIndent {
    /// 空白だけの行。行の終わりの位置を返す。
    Blank(usize),
    /// 字下げを取り除いた後の位置を返す。
    Indented(usize),
    /// 閉じの行の字下げと一致しない。
    Mismatch,
}

fn line_indent(text: &[u8], line_start: usize, line_end: usize, indent: &[u8]) -> LineIndent {
    let line = slice_at(text, line_start, line_end);
    if line.iter().all(|b| matches!(b, b' ' | b'\t')) {
        return LineIndent::Blank(line_end);
    }
    let end = add(line_start, indent.len());
    if slice_at(text, line_start, end) == indent {
        LineIndent::Indented(end)
    } else {
        LineIndent::Mismatch
    }
}

/// リテラルのソースの文字の位置へ、解いた後の文字の位置を写す。
///
/// `position` はエスケープと字下げの除去を解いた後の文字の番号である。`position` 番目の
/// 文字を作ったソースの範囲を返す。エスケープなら `\` から終わりまでの全体、複数行の
/// 改行なら改行全体とする。`position` が文字の数と等しいときは閉じる引用符の範囲を返す。
pub(crate) fn literal_char_span(source: &str, literal: Span, position: usize) -> Option<Span> {
    let text = source.as_bytes();
    let start = usize::try_from(literal.start.0).ok()?;
    let end = usize::try_from(literal.end.0).ok()?;
    if start > end || end > text.len() {
        return None;
    }
    let raw = byte_at(text, start) == Some(b'r') && byte_at(text, add(start, 1)) == Some(b'"');
    let quote = add(start, usize::from(raw));
    if byte_at(text, quote) != Some(b'"') {
        return None;
    }
    let multi = slice_at(text, quote, add(quote, 3)) == b"\"\"\"";
    let begin = add(quote, if multi { 3 } else { 1 });
    let (close, closing_line, indent) = if multi {
        let opening_end = lexical_line_end(text, begin);
        let content = if is_newline_at(text, opening_end) {
            after_newline_at(text, opening_end)
        } else {
            begin
        };
        let (closing_line, close) = find_multiline_close_in(text, content, raw)?;
        let indent = slice_at(text, closing_line, close).to_vec();
        (close, Some(closing_line), indent)
    } else {
        if end == 0 || byte_at(text, end.saturating_sub(1)) != Some(b'"') {
            return None;
        }
        (end.saturating_sub(1), None, Vec::new())
    };
    let mut i = if multi {
        let opening_end = lexical_line_end(text, begin);
        if is_newline_at(text, opening_end) {
            after_newline_at(text, opening_end)
        } else {
            begin
        }
    } else {
        begin
    };
    let mut count = 0usize;
    let limit = close;
    let closing_quote_end = add(close, if multi { 3 } else { 1 });
    let char_span = |from: usize, to: usize| -> Option<Span> {
        Some(Span {
            file: literal.file,
            start: crate::base::BytePos(u32::try_from(from).ok()?),
            end: crate::base::BytePos(u32::try_from(to).ok()?),
        })
    };
    let produced = |from: usize, to: usize, count: &mut usize| -> Option<Option<Span>> {
        if *count == position {
            return Some(Some(char_span(from, to)?));
        }
        *count = count.checked_add(1)?;
        Some(None)
    };
    while i < limit {
        if let Some(line) = closing_line
            && i == line
        {
            break;
        }
        if multi && (i == begin || byte_at(text, i.saturating_sub(1)) == Some(b'\n')) {
            let line_end = lexical_line_end(text, i);
            match line_indent(text, i, line_end, &indent) {
                LineIndent::Blank(next) | LineIndent::Indented(next) => {
                    i = next;
                }
                LineIndent::Mismatch => return None,
            }
        }
        if multi && is_newline_at(text, i) {
            let next = after_newline_at(text, i);
            if let Some(span) = produced(i, next, &mut count)? {
                return Some(span);
            }
            i = next;
            continue;
        }
        if !raw && multi && byte_at(text, i) == Some(b'\\') && is_newline_at(text, add(i, 1)) {
            i = after_newline_at(text, add(i, 1));
            continue;
        }
        if raw && byte_at(text, i) == Some(b'\\') {
            if let Some(span) = produced(i, add(i, 1), &mut count)? {
                return Some(span);
            }
            i = add(i, 1);
            continue;
        }
        if !raw && byte_at(text, i) == Some(b'\\') {
            match read_escape(text, i, limit, Quote::Double) {
                EscapeRead::Valid(next, _) => {
                    if let Some(span) = produced(i, next, &mut count)? {
                        return Some(span);
                    }
                    i = next;
                    continue;
                }
                EscapeRead::Truncated | EscapeRead::Unknown(_) | EscapeRead::InvalidUnicode(_) => {
                    return None;
                }
            }
        }
        let (_, len) = decode(text, i)?;
        let next = add(i, len);
        if let Some(span) = produced(i, next, &mut count)? {
            return Some(span);
        }
        i = next;
    }
    if count == position {
        return char_span(close, closing_quote_end);
    }
    None
}
