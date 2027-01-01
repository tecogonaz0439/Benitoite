//! 字句の切り出し（設計書 01-01、02-03「Processing flow」の工程 1）。
//! 文字列の文脈は局所の積み重ねで扱い、改行の判定は次の工程に委ねる。

mod string;
pub(crate) use string::literal_char_span;

use super::token::{
    Comment, CommentKind, FloatSuffix, IntegerSuffix, Token, TokenKind, TokenValue,
};
use crate::base::{BytePos, FileId, Span};
use crate::diag::{DiagBuilder, DiagCode, Diagnostic, Edit};

/// 字句の切り出しの結果。
#[derive(Debug)]
pub struct LexOutput {
    /// 字句と改行の印（`LineBreak`）の列。最後は必ず `Eof`。
    /// フォーマッタは、この列を改行の位置を知るために使う（02-03「Uses」）
    pub tokens: Vec<Token>,
    /// ドキュメントコメントを含むすべてのコメント。ソースの順
    pub comments: Vec<Comment>,
    pub diagnostics: Vec<Diagnostic>,
    /// 補間の所有者と元の範囲を保ち、構文解析の入口へ必ず渡す診断。
    pub pending: Vec<PendingDiagnostic>,
}

/// 一つの `${` の識別子。元のバイト位置は改行判定でも変わらない（02-03「Nested interpolation」）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct InterpolationId {
    pub file: FileId,
    pub start: BytePos,
}

/// 補間に属する診断。記号の文脈付きの文言は構文解析器が選ぶ。
#[derive(Clone, Debug)]
pub enum PendingKind {
    /// 数リテラルを読む分岐が作った元の診断。
    Number(Box<Diagnostic>),
    /// 元の範囲にある `BadSymbol`。文脈付きの報告と重複させない。
    BadSymbol,
}

/// 書式の範囲の確定まで保留する診断（02-03「Nested interpolation」）。
#[derive(Clone, Debug)]
pub struct PendingDiagnostic {
    pub interpolation: InterpolationId,
    pub span: Span,
    pub kind: PendingKind,
}

/// ソースのバイト列（`Source::text()`）を先頭から読み、字句と改行の印の列を作る（02-03「Processing flow」の 1）。
/// span のファイル ID には `file` を使う。誤りを報告した後も続ける（02-03「Lexical errors」）。
/// ファイルの先頭（先頭の U+FEFF があればその直後）の `#!` から改行の直前までは、シェバンの行として
/// 読み飛ばし、改行の印は残す。
pub fn lex(file: FileId, text: &[u8]) -> LexOutput {
    let mut lexer = Lexer {
        file,
        text,
        tokens: Vec::new(),
        comments: Vec::new(),
        diagnostics: Vec::new(),
        pending: Vec::new(),
        interpolation: None,
        line_limit: None,
        line_starts: std::iter::once(0)
            .chain(
                text.iter()
                    .enumerate()
                    .filter(|(_, byte)| **byte == b'\n')
                    .map(|(i, _)| add(i, 1)),
            )
            .collect(),
    };
    lexer.run();
    lexer
        .diagnostics
        .sort_by_key(|d| d.primary.as_ref().map(|label| label.span.start));
    LexOutput {
        tokens: lexer.tokens,
        comments: lexer.comments,
        diagnostics: lexer.diagnostics,
        pending: lexer.pending,
    }
}

/// ファイルの先頭のバイト順マーク（U+FEFF の UTF-8 の符号化）。
const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

/// リテラルの種類。エスケープの規則と、誤りの注記の鍵が変わる（01-01「Character literals」）。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Quote {
    /// 文字列リテラル `"..."`
    Double,
    /// 文字リテラル `'...'`
    Single,
}

impl Quote {
    /// 正しくないエスケープ（E0110）に付ける注記の鍵（`diag::codes` の E0110 の extras）。
    fn valid_escapes_key(self) -> &'static str {
        match self {
            Quote::Double => "valid_string",
            Quote::Single => "valid_char",
        }
    }
}

/// 字句を切り出す途中の状態。検査ごとに作り、大域の状態を持たない（02-01「Compiled program and per-run state」）。
struct Lexer<'a> {
    file: FileId,
    text: &'a [u8],
    tokens: Vec<Token>,
    comments: Vec<Comment>,
    diagnostics: Vec<Diagnostic>,
    pending: Vec<PendingDiagnostic>,
    interpolation: Option<InterpolationId>,
    line_limit: Option<(usize, usize)>,
    /// 文字列の切り出しが改行を字句にしない場合も、物理行を保持するための表
    /// （設計書 02-03「Tokens」）。LF の直後を行の先頭とし、CRLF は一改行とする。
    line_starts: Vec<usize>,
}

impl Lexer<'_> {
    fn run(&mut self) {
        // 先頭の BOM は字句にも誤りにもしない。位置は BOM を含めて数える（01-01、02-02「span」）。
        let mut i = if self.text.starts_with(BOM) {
            BOM.len()
        } else {
            0
        };
        if self.slice(i, add(i, 2)) == b"#!" {
            let end = self.line_end(i);
            self.scan_raw(i, end);
            i = end;
        }
        while self.byte(i).is_some() {
            i = self.step(i);
        }
        let end = self.text.len();
        self.push(TokenKind::Eof, end, end, TokenValue::None);
    }

    /// 通常の字句を一つ読む。補間の式も同じ規則を使う（設計書 02-03「Lexing string interpolation and multiline strings」）。
    fn step(&mut self, i: usize) -> usize {
        match self.byte(i) {
            Some(b' ' | b'\t') => add(i, 1),
            Some(b'\n') => {
                self.push(TokenKind::LineBreak, i, add(i, 1), TokenValue::None);
                add(i, 1)
            }
            Some(b'\r') => {
                if self.byte(add(i, 1)) == Some(b'\n') {
                    self.push(TokenKind::LineBreak, i, add(i, 2), TokenValue::None);
                    add(i, 2)
                } else {
                    self.report(DiagBuilder::new(DiagCode::E0107).primary(self.span(i, add(i, 1))));
                    add(i, 1)
                }
            }
            Some(b'r') if self.byte(add(i, 1)) == Some(b'"') => self.string(i, true),
            Some(b'a'..=b'z' | b'A'..=b'Z' | b'_') => self.ident(i),
            Some(b'0'..=b'9') => self.number(i),
            Some(b'"') => self.string(i, false),
            Some(b'\'') => self.char_lit(i),
            Some(b'/') if self.byte(add(i, 1)) == Some(b'/') => self.comment(i),
            Some(b @ 0x21..=0x7E) => self.symbol(i, b),
            Some(b @ 0x00..=0x7F) => {
                self.report_not_allowed(i, 1, char::from(b));
                add(i, 1)
            }
            Some(_) => self.non_ascii_outside(i),
            None => i,
        }
    }

    // ---- 補助 ----

    fn byte(&self, i: usize) -> Option<u8> {
        self.text.get(i).copied()
    }

    fn slice(&self, start: usize, end: usize) -> &[u8] {
        self.text.get(start..end).unwrap_or(&[])
    }

    fn lossy(&self, start: usize, end: usize) -> String {
        String::from_utf8_lossy(self.slice(start, end)).into_owned()
    }

    fn span(&self, start: usize, end: usize) -> Span {
        Span {
            file: self.file,
            start: byte_pos(start),
            end: byte_pos(end),
        }
    }

    fn push(&mut self, kind: TokenKind, start: usize, end: usize, value: TokenValue) {
        let span = self.span(start, end);
        self.tokens.push(Token {
            kind,
            span,
            start_line: self.line_at(start),
            end_line: self.line_at(end),
            value,
        });
        if kind == TokenKind::BadSymbol
            && let Some(interpolation) = self.interpolation
        {
            self.pending.push(PendingDiagnostic {
                interpolation,
                span,
                kind: PendingKind::BadSymbol,
            });
        }
    }

    fn line_at(&self, pos: usize) -> u32 {
        u32::try_from(self.line_starts.partition_point(|start| *start <= pos)).unwrap_or(u32::MAX)
    }

    fn report(&mut self, builder: DiagBuilder) {
        self.diagnostics.push(builder.build());
    }

    /// リテラル全体に付く診断を、そのリテラルの中の誤りより前に置く。
    /// 診断の列をソースの位置の順に保つため（リテラルの開始はその中の誤りより前にある）。
    fn report_at(&mut self, index: usize, builder: DiagBuilder) {
        let index = index.min(self.diagnostics.len());
        self.diagnostics.insert(index, builder.build());
    }

    /// `from` を含む行の終わりの位置。改行（LF、または CR LF の CR）の位置か、ソースの終わり。
    /// 文字列リテラル・文字リテラル・コメントは、この位置を越えない（01-01）。
    fn line_end(&mut self, from: usize) -> usize {
        // 読み進める同じ行で終端を探し直さず、長いリテラルでも一度だけ走査する。
        if let Some((begin, end)) = self.line_limit
            && begin <= from
            && from <= end
        {
            return end;
        }
        let rest = self.text.get(from..).unwrap_or(&[]);
        let end = match rest.iter().position(|b| *b == b'\n') {
            Some(offset) => {
                let lf = add(from, offset);
                let before = lf.saturating_sub(1);
                if lf > from && self.byte(before) == Some(b'\r') {
                    before
                } else {
                    lf
                }
            }
            None => self.text.len(),
        };
        self.line_limit = Some((from, end));
        end
    }

    // ---- 文字集合の誤り（01-01「Source files and character set」） ----

    /// 正しい UTF-8 の並びの先頭にならないバイトから、次に正しく読めるバイトの手前までを
    /// 一つの誤り（E0102）にする。連続する正しくないバイトごとに診断を出すと数が膨らむため。
    /// 戻り値は読み飛ばした後の位置で、必ず `start` より後ろになる。
    fn invalid_utf8(&mut self, start: usize, limit: usize) -> usize {
        let mut j = add(start, 1);
        while j < limit && decode(self.text, j).is_none() {
            j = add(j, 1);
        }
        self.report(DiagBuilder::new(DiagCode::E0102).primary(self.span(start, j)));
        j
    }

    /// 双方向の制御文字と先頭以外の U+FEFF（E0104）。場所によらず誤りにする（01-01「Source files and character set」）。
    /// `escape_help` が真なら、値に含めるときのエスケープを修正案として示す。修正案を示すのは
    /// 文字列リテラルと文字リテラルの中だけで、コメントの中と字句の間では示さない（02-03「Tokens」）。
    fn report_invisible(&mut self, start: usize, len: usize, c: char, escape_help: bool) {
        let span = self.span(start, add(start, len));
        let builder = DiagBuilder::new(DiagCode::E0104)
            .arg("char", code_point(c))
            .arg("escape", unicode_escape_text(c))
            .primary(span);
        let builder = if escape_help {
            builder.help("escape")
        } else {
            builder
        };
        self.report(builder);
    }

    /// リテラルとコメントの外の許されない文字（E0103）。
    fn report_not_allowed(&mut self, start: usize, len: usize, c: char) {
        let span = self.span(start, add(start, len));
        self.report(
            DiagBuilder::new(DiagCode::E0103)
                .arg("char", code_point(c))
                .primary(span)
                .note("allowed"),
        );
    }

    /// リテラルとコメントの外の、ASCII でない文字。どれも字句にならないので、誤りを報告して読み飛ばす。
    fn non_ascii_outside(&mut self, i: usize) -> usize {
        match decode(self.text, i) {
            None => self.invalid_utf8(i, self.text.len()),
            Some((c, len)) => {
                if is_invisible(c) {
                    self.report_invisible(i, len, c, false);
                } else {
                    self.report_not_allowed(i, len, c);
                }
                add(i, len)
            }
        }
    }

    /// 字句を作らずに読み進める範囲（コメントとシェバンの行）で、
    /// 場所によらない誤りだけを報告する: 正しくない UTF-8（E0102）、双方向の制御文字と
    /// U+FEFF（E0104）、LF を伴わない CR（E0107）。
    fn scan_raw(&mut self, from: usize, limit: usize) {
        let mut j = from;
        while j < limit {
            let Some(b) = self.byte(j) else {
                break;
            };
            j = if b == b'\r' {
                // `limit` は CR LF の CR の位置なので、ここに来る CR は LF を伴わない
                self.report(DiagBuilder::new(DiagCode::E0107).primary(self.span(j, add(j, 1))));
                add(j, 1)
            } else if b.is_ascii() {
                add(j, 1)
            } else {
                match decode(self.text, j) {
                    None => self.invalid_utf8(j, limit),
                    Some((c, len)) => {
                        if is_invisible(c) {
                            self.report_invisible(j, len, c, false);
                        }
                        add(j, len)
                    }
                }
            };
        }
    }

    // ---- コメント（01-01「Comments」、02-03「Comments and documentation comments」） ----

    /// `//` から行末までを一つのコメントにする。本文は `//` の後から行末まで（CR LF の CR を含めない）。
    /// コメントは字句の列に入れず、別の一覧に集める（02-03「Comments and documentation comments」）。
    fn comment(&mut self, start: usize) -> usize {
        let limit = self.line_end(start);
        let (kind, width) = match (self.byte(add(start, 2)), self.byte(add(start, 3))) {
            (Some(b'!'), _) => (CommentKind::ModuleDoc, 3),
            (Some(b'/'), next) if next != Some(b'/') => (CommentKind::Doc, 3),
            _ => (CommentKind::Plain, 2),
        };
        let body = add(start, width);
        self.scan_raw(body, limit);
        let comment = Comment {
            kind,
            span: self.span(start, limit),
            text: self.lossy(body, limit),
        };
        self.comments.push(comment);
        limit
    }

    // ---- 識別子とキーワード（01-01「Identifiers」「Keywords」） ----

    fn ident(&mut self, start: usize) -> usize {
        let mut end = start;
        while self.byte(end).is_some_and(is_ident_byte) {
            end = add(end, 1);
        }
        let word = self.lossy(start, end);
        if word == "_" {
            self.push(TokenKind::Underscore, start, end, TokenValue::None);
        } else if let Some(kind) = keyword(&word) {
            self.push(kind, start, end, TokenValue::None);
        } else {
            let kind = if word.starts_with(|c: char| c.is_ascii_uppercase()) {
                TokenKind::UpperIdent
            } else {
                TokenKind::LowerIdent
            };
            self.push(kind, start, end, TokenValue::Ident(word));
        }
        end
    }

    // ---- 数値リテラル（01-01「Integer literals」「Floating-point literals」「Characters immediately following numeric literals」） ----

    /// 数字で始まる「数値の塊」を切り出し、一つの字句にする。
    /// 塊を先に切り出してから形を調べるのは、`12abc` や `1.5.2` を二つの字句に分けず、
    /// 一つの誤りとして報告するためである（01-01「Characters immediately following numeric literals」）。
    fn number(&mut self, start: usize) -> usize {
        let end = self.number_chunk_end(start);
        let chunk = self.slice(start, end);
        match classify_number(chunk) {
            Ok((kind, value)) => self.push(kind, start, end, value),
            Err((code, key)) => {
                let text = self.lossy(start, end);
                let span = self.span(start, end);
                let mut builder = DiagBuilder::new(code)
                    .arg("text", text)
                    .primary_label(span, key);
                if code == DiagCode::E0124 && key == "suffix_case" {
                    builder = builder.help_edits(
                        "suffix_case",
                        vec![Edit {
                            span: self.span(end.saturating_sub(1), end),
                            replacement: String::from("m"),
                        }],
                    );
                }
                if let Some(interpolation) = self.interpolation {
                    self.pending.push(PendingDiagnostic {
                        interpolation,
                        span,
                        kind: PendingKind::Number(Box::new(builder.build())),
                    });
                } else {
                    self.report(builder);
                }
                self.push(TokenKind::Error, start, end, TokenValue::None);
            }
        }
        end
    }

    /// 数値の塊の終わり。塊は、英字・数字・`_` と、`.` の直後に数字が続く部分と、
    /// 10 進の指数部の符号（`e`・`E` の直後の `+`・`-`）を、続く限り含める。
    fn number_chunk_end(&self, start: usize) -> usize {
        // 接頭辞付き（`0x` など）の塊では、`e` は 16 進の数字であり指数部ではない。
        // `0x1e+2` を `0x1e` と `+` と `2` に分けるため、符号を含めない。
        let prefixed = self.byte(start) == Some(b'0')
            && matches!(
                self.byte(add(start, 1)),
                Some(b'x' | b'X' | b'o' | b'O' | b'b' | b'B')
            );
        let mut j = start;
        while let Some(b) = self.byte(j) {
            if is_ident_byte(b) {
                j = add(j, 1);
                if !prefixed
                    && matches!(b, b'e' | b'E')
                    && matches!(self.byte(j), Some(b'+' | b'-'))
                {
                    j = add(j, 1);
                }
            } else if b == b'.' {
                match self.byte(add(j, 1)) {
                    Some(b'.') => break,
                    Some(b'm') if !self.byte(add(j, 2)).is_some_and(is_ident_byte) => {
                        j = add(j, 2);
                        break;
                    }
                    Some(n) if n.is_ascii_digit() => j = add(j, 2),
                    // `1.foo` は `1` と `.` と `foo`。構文解析器がドット記法の誤りを報告する
                    Some(n) if is_ident_byte(n) => break,
                    // `1.` の後が空白・括弧・行の終わりなら `.` を含め、E0116 として報告する（本プランの決定）
                    Some(_) | None => {
                        j = add(j, 1);
                        break;
                    }
                }
            } else {
                break;
            }
        }
        j
    }

    // ---- 文字リテラル（01-01「Character literals」） ----

    fn char_lit(&mut self, start: usize) -> usize {
        let limit = self.line_end(start);
        let body = add(start, 1);
        let Some(close) = self.find_char_close(body, limit) else {
            // 閉じの `'` が同じ行にない。行の終わりまでを誤りの字句にする。
            // 中身の誤り（正しくないエスケープ、制御文字など）も、閉じたリテラルと同じ規則で報告する。
            // 一度の検査で見つけられる誤りをできるだけ多く報告するため（02-03「Tokens」の最後の段落）
            let mark = self.diagnostics.len();
            let mut j = body;
            while j < limit {
                let (next, _) = self.literal_unit(j, limit, Quote::Single);
                j = next;
            }
            let span = self.span(start, limit);
            self.report_at(mark, DiagBuilder::new(DiagCode::E0109).primary(span));
            self.push(TokenKind::Error, start, limit, TokenValue::None);
            return limit;
        };
        let mark = self.diagnostics.len();
        let mut units = 0usize;
        let mut value = None;
        let mut ok = true;
        let mut j = body;
        while j < close {
            let (next, unit) = self.literal_unit(j, close, Quote::Single);
            units = add(units, 1);
            match unit {
                Some(c) => {
                    if value.is_none() {
                        value = Some(c);
                    }
                }
                None => ok = false,
            }
            j = next;
        }
        let end = add(close, 1);
        let span = self.span(start, end);
        if units == 0 {
            self.report_at(mark, DiagBuilder::new(DiagCode::E0112).primary(span));
            ok = false;
        } else if units >= 2 {
            // 結合文字を含む文字など、見た目の 1 文字が複数のスカラー値からなる場合もここに当たる
            self.report_at(
                mark,
                DiagBuilder::new(DiagCode::E0113).primary(span).help_edits(
                    "use_string",
                    vec![Edit {
                        span,
                        replacement: char_to_string(&self.lossy(body, close)),
                    }],
                ),
            );
            ok = false;
        }
        match value {
            Some(c) if ok => self.push(TokenKind::CharLit, start, end, TokenValue::Char(c)),
            Some(_) | None => self.push(TokenKind::Error, start, end, TokenValue::None),
        }
        end
    }

    /// 文字リテラルの閉じの `'` の位置。`\` の次の 1 バイトは読み飛ばす（`'\''` の中の `'` で閉じないため）。
    fn find_char_close(&self, from: usize, limit: usize) -> Option<usize> {
        let mut k = from;
        while k < limit {
            match self.byte(k) {
                Some(b'\'') => return Some(k),
                Some(b'\\') => k = add(k, 2),
                Some(_) | None => k = add(k, 1),
            }
        }
        None
    }

    // ---- リテラルの中身 ----

    /// リテラルの中身を 1 単位（文字一つかエスケープ一つ）読む。戻り値は次の位置と、
    /// 読めた文字（誤りのときは `None`。誤りは報告済み）。`limit` を越えて読まない。
    fn literal_unit(&mut self, j: usize, limit: usize, quote: Quote) -> (usize, Option<char>) {
        let Some(b) = self.byte(j) else {
            return (limit, None);
        };
        match b {
            b'\\' => self.escape(j, limit, quote),
            b'\t' => (add(j, 1), Some('\t')),
            0x00..=0x1F | 0x7F => {
                // タブ以外の制御文字は直接書けない（01-01「String literals」）
                let c = char::from(b);
                let span = self.span(j, add(j, 1));
                self.report(
                    DiagBuilder::new(DiagCode::E0114)
                        .arg("char", code_point(c))
                        .arg("escape", control_escape_text(c))
                        .primary(span)
                        .help("escape"),
                );
                (add(j, 1), None)
            }
            0x20..=0x7E => (add(j, 1), Some(char::from(b))),
            _ => match decode(self.text, j) {
                None => (self.invalid_utf8(j, limit), None),
                Some((c, len)) if is_invisible(c) => {
                    self.report_invisible(j, len, c, true);
                    (add(j, len), None)
                }
                Some((c, len)) => (add(j, len), Some(c)),
            },
        }
    }

    /// `\` で始まるエスケープを読む（01-01「String literals」「Character literals」のエスケープの表）。
    fn escape(&mut self, j: usize, limit: usize, quote: Quote) -> (usize, Option<char>) {
        match read_escape(self.text, j, limit, quote) {
            EscapeRead::Valid(end, c) => (end, Some(c)),
            EscapeRead::Truncated => (add(j, 1), None),
            EscapeRead::Unknown(end) => {
                // 表にない後続。後続が印字できる文字なら、`\` と合わせて誤りのエスケープの字面にする。
                // 制御文字・見えない文字・正しくない UTF-8 は字面に入れず、`\` だけを誤りとして、
                // 後続はその文字自身の規則で報告させる
                let next = add(j, 1);
                let text = if end == next {
                    "\\".to_string()
                } else {
                    self.lossy(j, end)
                };
                let span = self.span(j, end);
                self.report(
                    DiagBuilder::new(DiagCode::E0110)
                        .arg("escape", text)
                        .primary(span)
                        .note(quote.valid_escapes_key()),
                );
                (end, None)
            }
            EscapeRead::InvalidUnicode(end) => {
                let text = self.lossy(j, end);
                let span = self.span(j, end);
                self.report(
                    DiagBuilder::new(DiagCode::E0110)
                        .arg("escape", text)
                        .primary(span)
                        .note("unicode"),
                );
                (end, None)
            }
        }
    }

    // ---- 演算子と区切り記号（01-01「Operators and delimiters」） ----

    /// ASCII の印字可能文字のうち、識別子・数値・リテラル・コメントの始まりでないもの。
    /// 2 文字の記号を 1 文字の記号より先に調べ、最も長く一致するものを取る。
    fn symbol(&mut self, i: usize, b: u8) -> usize {
        let next = self.byte(add(i, 1));
        let (kind, len) = match (b, next) {
            (b'|', Some(b'>')) => (TokenKind::PipeGt, 2),
            (b'-', Some(b'>')) => (TokenKind::Arrow, 2),
            (b'<', Some(b'-')) => (TokenKind::LeftArrow, 2),
            (b'<', Some(b'>')) => (TokenKind::NotEq, 2),
            (b'<', Some(b'=')) => (TokenKind::Le, 2),
            (b'>', Some(b'=')) => (TokenKind::Ge, 2),
            (b'.', Some(b'.')) => (TokenKind::DotDot, 2),
            (b'=' | b'!', Some(b'='))
            | (b'=', Some(b'>'))
            | (b'&', Some(b'&'))
            | (b'|', Some(b'|')) => (TokenKind::BadSymbol, 2),
            (b'+', _) => (TokenKind::Plus, 1),
            (b'-', _) => (TokenKind::Minus, 1),
            (b'*', _) => (TokenKind::Star, 1),
            (b'/', _) => (TokenKind::Slash, 1),
            (b'<', _) => (TokenKind::Lt, 1),
            (b'>', _) => (TokenKind::Gt, 1),
            (b'=', _) => (TokenKind::Eq, 1),
            (b':', _) => (TokenKind::Colon, 1),
            (b',', _) => (TokenKind::Comma, 1),
            (b'.', _) => (TokenKind::Dot, 1),
            (b'&', _) => (TokenKind::Amp, 1),
            (b'@', _) => (TokenKind::At, 1),
            (b'(', _) => (TokenKind::LParen, 1),
            (b')', _) => (TokenKind::RParen, 1),
            (b'[', _) => (TokenKind::LBracket, 1),
            (b']', _) => (TokenKind::RBracket, 1),
            _ => (TokenKind::BadSymbol, 1),
        };
        let end = add(i, len);
        let value = if kind == TokenKind::BadSymbol {
            TokenValue::Symbol(self.lossy(i, end))
        } else {
            TokenValue::None
        };
        self.push(kind, i, end, value);
        end
    }
}

/// エスケープ 1 単位の読み取り結果。字句解析の診断と、位置の写しの両方が同じ読み取りを使う。
enum EscapeRead {
    /// 読めた終わりの位置と文字。
    Valid(usize, char),
    /// 終わりに次の文字が無い（リテラルが閉じていない）。
    Truncated,
    /// 表にないエスケープ。値は読み飛ばす終わりの位置。
    Unknown(usize),
    /// `\u{...}` の形・値が正しくない。値は読み飛ばす終わりの位置。
    InvalidUnicode(usize),
}

/// `j` の `\` から始まるエスケープを、診断なしで読む。
fn read_escape(text: &[u8], j: usize, limit: usize, quote: Quote) -> EscapeRead {
    let next = add(j, 1);
    let Some(n) = text.get(next).copied().filter(|_| next < limit) else {
        return EscapeRead::Truncated;
    };
    match n {
        b'n' => return EscapeRead::Valid(add(j, 2), '\n'),
        b'r' => return EscapeRead::Valid(add(j, 2), '\r'),
        b't' => return EscapeRead::Valid(add(j, 2), '\t'),
        b'\\' => return EscapeRead::Valid(add(j, 2), '\\'),
        b'"' => return EscapeRead::Valid(add(j, 2), '"'),
        b'$' => return EscapeRead::Valid(add(j, 2), '$'),
        // `\'` は文字リテラルでだけ使える。文字列リテラルでは誤り（01-01「Character literals」）
        b'\'' if quote == Quote::Single => return EscapeRead::Valid(add(j, 2), '\''),
        _ => {}
    }
    if n == b'u' {
        return read_unicode_escape(text, j, limit, quote);
    }
    match decode(text, next) {
        Some((c, len)) if !c.is_control() && !is_invisible(c) => {
            EscapeRead::Unknown(add(next, len))
        }
        Some(_) | None => EscapeRead::Unknown(next),
    }
}

/// `\u{H}` を診断なしで読む。H は 1〜6 桁の 16 進数で、Unicode のスカラー値
/// （サロゲートと U+10FFFF を超える値を除く）でなければならない。`j` は `\` の位置。
fn read_unicode_escape(text: &[u8], j: usize, limit: usize, quote: Quote) -> EscapeRead {
    let mut k = add(j, 2);
    if k < limit && text.get(k) == Some(&b'{') {
        k = add(k, 1);
        let digits_start = k;
        // 閉じの `}` かリテラルの終わりまでを一つのエスケープとし、誤りの字面と span に全体を含める
        // （`\u{1_2}` を `\u{1` で切らない）。閉じの引用符と次のエスケープの `\` では止める。
        // 印字できない文字でも止め、その文字はそれ自身の規則（E0114・E0104・E0102）で報告させる
        while k < limit && text.get(k).is_some_and(|b| is_escape_body_byte(*b, quote)) {
            k = add(k, 1);
        }
        let digits_end = k;
        if k < limit && text.get(k) == Some(&b'}') {
            k = add(k, 1);
            if let Some(c) = text.get(digits_start..digits_end).and_then(scalar_from_hex) {
                return EscapeRead::Valid(k, c);
            }
        }
    }
    EscapeRead::InvalidUnicode(k)
}

// ---- 位置と文字の補助 ----

fn byte_at(text: &[u8], i: usize) -> Option<u8> {
    text.get(i).copied()
}

fn slice_at(text: &[u8], start: usize, end: usize) -> &[u8] {
    text.get(start..end).unwrap_or(&[])
}

fn is_newline_at(text: &[u8], i: usize) -> bool {
    byte_at(text, i) == Some(b'\n')
        || (byte_at(text, i) == Some(b'\r') && byte_at(text, add(i, 1)) == Some(b'\n'))
}

fn after_newline_at(text: &[u8], i: usize) -> usize {
    add(
        i,
        if byte_at(text, i) == Some(b'\r') {
            2
        } else {
            1
        },
    )
}

/// `from` を含む行の終わりの位置。改行（LF、または CR LF の CR）の位置か、ソースの終わり。
fn lexical_line_end(text: &[u8], from: usize) -> usize {
    let rest = text.get(from..).unwrap_or(&[]);
    match rest.iter().position(|b| *b == b'\n') {
        Some(offset) => {
            let lf = add(from, offset);
            if lf > from && byte_at(text, lf.saturating_sub(1)) == Some(b'\r') {
                lf.saturating_sub(1)
            } else {
                lf
            }
        }
        None => text.len(),
    }
}

/// 複数行リテラルの閉じの行頭と、閉じの `"""` の位置を探す。補間の中の引用符を
/// 外側の閉じと取り違えないよう、文脈を積む。
fn find_multiline_close_in(text: &[u8], begin: usize, raw: bool) -> Option<(usize, usize)> {
    #[derive(Clone, Copy)]
    enum Scan {
        Content { raw: bool, multi: bool },
        Expr,
        Char,
    }
    let mut stack = vec![Scan::Content { raw, multi: true }];
    let mut i = begin;
    let mut line = begin;
    while let Some(mode) = stack.last().copied() {
        let b = byte_at(text, i)?;
        match mode {
            Scan::Content { raw, multi } => {
                if multi
                    && slice_at(text, line, i)
                        .iter()
                        .all(|b| matches!(b, b' ' | b'\t'))
                    && slice_at(text, i, add(i, 3)) == b"\"\"\""
                {
                    if stack.len() == 1 {
                        return Some((line, i));
                    }
                    stack.pop();
                    i = add(i, 3);
                } else if !multi && b == b'"' {
                    stack.pop();
                    i = add(i, 1);
                } else if !raw && b == b'\\' {
                    i = add(i, 1);
                    if !is_newline_at(text, i) {
                        i = add(i, 1);
                    }
                } else if !raw && b == b'$' && byte_at(text, add(i, 1)) == Some(b'{') {
                    stack.push(Scan::Expr);
                    i = add(i, 2);
                } else if is_newline_at(text, i) {
                    if !multi {
                        stack.pop();
                    }
                    i = after_newline_at(text, i);
                    line = i;
                } else {
                    i = add(i, 1);
                }
            }
            Scan::Expr => {
                if b == b'}' {
                    stack.pop();
                    i = add(i, 1);
                } else if b == b'"' || (b == b'r' && byte_at(text, add(i, 1)) == Some(b'"')) {
                    let raw = b == b'r';
                    let q = add(i, usize::from(raw));
                    let multi = slice_at(text, q, add(q, 3)) == b"\"\"\"";
                    stack.push(Scan::Content { raw, multi });
                    i = add(q, if multi { 3 } else { 1 });
                } else if b == b'\'' {
                    stack.push(Scan::Char);
                    i = add(i, 1);
                } else if is_newline_at(text, i) {
                    stack.pop();
                } else {
                    i = add(i, 1);
                }
            }
            Scan::Char => {
                if b == b'\'' {
                    stack.pop();
                    i = add(i, 1);
                } else if b == b'\\' {
                    i = add(i, 2);
                } else if is_newline_at(text, i) {
                    stack.pop();
                } else {
                    i = add(i, 1);
                }
            }
        }
    }
    None
}

/// 位置の足し算。ソースの大きさには上限（`MAX_SOURCE_BYTES`）があり溢れないが、
/// lint（arithmetic_side_effects）に従い、溢れる計算を書かない。
fn add(a: usize, b: usize) -> usize {
    a.saturating_add(b)
}

/// バイトの位置を span の位置にする。ソースの大きさの上限（256 MiB）により u32 に収まる。
/// 上限を超える入力はパイプラインが読み込みの段で拒む（02-02）ので、ここでは飽和させるだけにする。
fn byte_pos(i: usize) -> BytePos {
    BytePos(u32::try_from(i).unwrap_or(u32::MAX))
}

/// 位置 `i` から UTF-8 の文字を一つ読み、文字とバイト数を返す。正しい並びの先頭でなければ `None`。
/// 過長の符号化とサロゲートは `str::from_utf8` が拒む。
fn decode(text: &[u8], i: usize) -> Option<(char, usize)> {
    let b = *text.get(i)?;
    let len = match b {
        0x00..=0x7F => 1,
        0xC2..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF4 => 4,
        _ => return None,
    };
    let bytes = text.get(i..i.checked_add(len)?)?;
    let c = std::str::from_utf8(bytes).ok()?.chars().next()?;
    Some((c, len))
}

/// 双方向の制御文字と U+FEFF（01-01「Source files and character set」）。
/// 先頭の BOM は `run` が先に読み飛ばすので、ここに来る U+FEFF は先頭以外にある。
fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{061C}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{FEFF}'
    )
}

/// `\u{...}` の中身として読み進めるバイト。ASCII の印字可能文字のうち、閉じの `}`、
/// そのリテラルの閉じの引用符、`\` を除いたもの。
fn is_escape_body_byte(b: u8, quote: Quote) -> bool {
    let closing_quote = match quote {
        Quote::Double => b'"',
        Quote::Single => b'\'',
    };
    (0x20..=0x7E).contains(&b) && b != b'}' && b != b'\\' && b != closing_quote
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// 診断の `char` の値。`U+` と 4 桁以上の大文字の 16 進数にする。
/// 文字そのものを表示しないのは、見えない文字や端末で崩れる文字があるからである。
fn code_point(c: char) -> String {
    format!("U+{:04X}", u32::from(c))
}

/// その文字を値に含めるときに書くエスケープ `\u{H}`（H は大文字の 16 進数）。
fn unicode_escape_text(c: char) -> String {
    format!("\\u{{{:X}}}", u32::from(c))
}

/// 制御文字を書くためのエスケープ。短いエスケープがある文字はその形にする。
fn control_escape_text(c: char) -> String {
    match c {
        '\n' => "\\n".to_string(),
        '\r' => "\\r".to_string(),
        '\t' => "\\t".to_string(),
        _ => unicode_escape_text(c),
    }
}

/// `\u{...}` の中身をスカラー値にする。1〜6 桁の 16 進数で、サロゲートと U+10FFFF を超える値でないこと。
fn scalar_from_hex(digits: &[u8]) -> Option<char> {
    if digits.is_empty() || digits.len() > 6 || !digits.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let text = std::str::from_utf8(digits).ok()?;
    let value = u32::from_str_radix(text, 16).ok()?;
    // char::from_u32 はサロゲートと U+10FFFF を超える値を拒む
    char::from_u32(value)
}

// ---- キーワード（01-01「Keywords」） ----

/// 診断の宣言でも字句解析と同じ予約語を避ける（設計書 03-10「Matching」）。
pub fn keyword(word: &str) -> Option<TokenKind> {
    Some(match word {
        "and" => TokenKind::KwAnd,
        "bind" => TokenKind::KwBind,
        "case" => TokenKind::KwCase,
        "const" => TokenKind::KwConst,
        "data" => TokenKind::KwData,
        "die" => TokenKind::KwDie,
        "div" => TokenKind::KwDiv,
        "do" => TokenKind::KwDo,
        "effect" => TokenKind::KwEffect,
        "else" => TokenKind::KwElse,
        "end" => TokenKind::KwEnd,
        "false" => TokenKind::KwFalse,
        "function" => TokenKind::KwFunction,
        "handle" => TokenKind::KwHandle,
        "if" => TokenKind::KwIf,
        "implement" => TokenKind::KwImplement,
        "import" => TokenKind::KwImport,
        "lambda" => TokenKind::KwLambda,
        "block" => TokenKind::KwBlock,
        "lazy" => TokenKind::KwLazy,
        "match" => TokenKind::KwMatch,
        "mod" => TokenKind::KwMod,
        "not" => TokenKind::KwNot,
        "or" => TokenKind::KwOr,
        "public" => TokenKind::KwPublic,
        "record" => TokenKind::KwRecord,
        "refinement" => TokenKind::KwRefinement,
        "resume" => TokenKind::KwResume,
        "return" => TokenKind::KwReturn,
        "shadow" => TokenKind::KwShadow,
        "then" => TokenKind::KwThen,
        "trait" => TokenKind::KwTrait,
        "true" => TokenKind::KwTrue,
        "try" => TokenKind::KwTry,
        "type" => TokenKind::KwType,
        "uses" => TokenKind::KwUses,
        "with" => TokenKind::KwWith,
        _ => return None,
    })
}

/// 予約語の字句 `keyword` を、`expected` の種類の名前を求める位置で名前として受け付けるか。
/// `record` だけが小文字の名前を求める位置で名前になる（設計書 01-01「Keywords」）。構文解析器と
/// 名前の変更の新しい名前の判定（[`check_name`]）が同じ決まりを使う。
pub fn keyword_is_name(keyword: TokenKind, expected: TokenKind) -> bool {
    keyword == TokenKind::KwRecord && expected == TokenKind::LowerIdent
}

/// 名前を書く位置の種類（新しい名前の判定に使う）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NamePlace {
    /// 小文字の名前（引数・ラベル・束縛・関数・定数・メソッド・操作）
    Lower,
    /// レコードの欄の名前。引数のラベルの並びの位置で `(record: ...)` を欄の並びとして読むので、
    /// `record` を使えない
    Field,
    /// 大文字の名前（型・構成子・型クラス・エフェクト・モジュールの別名・型パラメータ）
    Upper,
}

/// 名前として使えない理由。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NameProblem {
    /// 識別子の字句でない（空、ASCII の英字・数字・`_` の外の文字、数字で始まる、`_` だけ）
    NotIdentifier,
    /// 大文字と小文字の決まりに合わない
    WrongCase,
    /// 予約語
    Keyword(&'static str),
}

/// `word` を `place` の名前として書けるかを、字句解析と構文解析器の決まりで判定する
/// （設計書 01-01「Identifiers」「Keywords」）。
pub fn check_name(word: &str, place: NamePlace) -> Result<(), NameProblem> {
    let bytes = word.as_bytes();
    let Some(first) = bytes.first() else {
        return Err(NameProblem::NotIdentifier);
    };
    if !matches!(first, b'a'..=b'z' | b'A'..=b'Z' | b'_')
        || !bytes.iter().copied().all(is_ident_byte)
        || word == "_"
    {
        return Err(NameProblem::NotIdentifier);
    }
    if let Some(kind) = keyword(word) {
        let expected = match place {
            NamePlace::Lower => TokenKind::LowerIdent,
            NamePlace::Field | NamePlace::Upper => TokenKind::UpperIdent,
        };
        if !keyword_is_name(kind, expected) {
            return Err(NameProblem::Keyword(keyword_text(kind).unwrap_or_default()));
        }
        return Ok(());
    }
    let upper = first.is_ascii_uppercase();
    match (place, upper) {
        (NamePlace::Upper, true) | (NamePlace::Lower | NamePlace::Field, false) => Ok(()),
        (NamePlace::Upper, false) | (NamePlace::Lower | NamePlace::Field, true) => {
            Err(NameProblem::WrongCase)
        }
    }
}

/// 予約語の字句の字面。予約語でない字句は `None`（[`keyword`] の逆）。
pub fn keyword_text(kind: TokenKind) -> Option<&'static str> {
    match kind {
        TokenKind::KwAnd => Some("and"),
        TokenKind::KwBind => Some("bind"),
        TokenKind::KwCase => Some("case"),
        TokenKind::KwConst => Some("const"),
        TokenKind::KwData => Some("data"),
        TokenKind::KwDie => Some("die"),
        TokenKind::KwDiv => Some("div"),
        TokenKind::KwDo => Some("do"),
        TokenKind::KwEffect => Some("effect"),
        TokenKind::KwElse => Some("else"),
        TokenKind::KwEnd => Some("end"),
        TokenKind::KwFalse => Some("false"),
        TokenKind::KwFunction => Some("function"),
        TokenKind::KwHandle => Some("handle"),
        TokenKind::KwIf => Some("if"),
        TokenKind::KwImplement => Some("implement"),
        TokenKind::KwImport => Some("import"),
        TokenKind::KwLambda => Some("lambda"),
        TokenKind::KwBlock => Some("block"),
        TokenKind::KwLazy => Some("lazy"),
        TokenKind::KwMatch => Some("match"),
        TokenKind::KwMod => Some("mod"),
        TokenKind::KwNot => Some("not"),
        TokenKind::KwOr => Some("or"),
        TokenKind::KwPublic => Some("public"),
        TokenKind::KwRecord => Some("record"),
        TokenKind::KwRefinement => Some("refinement"),
        TokenKind::KwResume => Some("resume"),
        TokenKind::KwReturn => Some("return"),
        TokenKind::KwShadow => Some("shadow"),
        TokenKind::KwThen => Some("then"),
        TokenKind::KwTrait => Some("trait"),
        TokenKind::KwTrue => Some("true"),
        TokenKind::KwTry => Some("try"),
        TokenKind::KwType => Some("type"),
        TokenKind::KwUses => Some("uses"),
        TokenKind::KwWith => Some("with"),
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
        | TokenKind::Eof => None,
    }
}

// ---- 数値の塊の分類 ----

/// 数値の誤り: 診断コード（E0115・E0116・E0124）と、ラベルの鍵。
type NumberError = (DiagCode, &'static str);

/// 数値の塊を、整数リテラルか浮動小数リテラルとして読む。読めなければ誤りの種類を返す。
/// 一つの塊に複数の誤りがあるときは、形の誤りの優先順で最初に当たったものだけを返す。
fn classify_number(chunk: &[u8]) -> Result<(TokenKind, TokenValue), NumberError> {
    if let Some(result) = classify_decimal_literal(chunk) {
        return result;
    }
    if let Some(result) = classify_width_literal(chunk) {
        return result;
    }
    classify_unsuffixed_number(chunk)
}

fn classify_unsuffixed_number(chunk: &[u8]) -> Result<(TokenKind, TokenValue), NumberError> {
    match chunk {
        [
            b'0',
            p @ (b'x' | b'X' | b'o' | b'O' | b'b' | b'B'),
            body @ ..,
        ] => classify_prefixed(*p, body),
        _ => classify_decimal(chunk),
    }
}

/// 接尾辞を完全一致で読み、数の本体には既存の基数と下線の検査を適用する。
fn classify_width_literal(chunk: &[u8]) -> Option<Result<(TokenKind, TokenValue), NumberError>> {
    const INTEGERS: &[(&[u8], IntegerSuffix)] = &[
        (b"s8", IntegerSuffix::S8),
        (b"s16", IntegerSuffix::S16),
        (b"s32", IntegerSuffix::S32),
        (b"s64", IntegerSuffix::S64),
        (b"u8", IntegerSuffix::U8),
        (b"u16", IntegerSuffix::U16),
        (b"u32", IntegerSuffix::U32),
        (b"u64", IntegerSuffix::U64),
    ];
    if let Some((tail, suffix)) = INTEGERS.iter().find(|(tail, _)| chunk.ends_with(tail)) {
        let body = chunk
            .get(..chunk.len().saturating_sub(tail.len()))
            .unwrap_or(&[]);
        return Some(match classify_unsuffixed_number(body) {
            Ok((TokenKind::IntLit, TokenValue::Int { radix, digits })) => Ok((
                TokenKind::IntLit,
                TokenValue::WidthInt {
                    radix,
                    digits,
                    suffix: *suffix,
                },
            )),
            Ok(_) => Err((DiagCode::E0127, "integer_form")),
            Err(error) => Err(error),
        });
    }
    // 十六進の f32/f64 は数字なので、浮動小数の接尾辞として切り出さない。
    if matches!(
        chunk.get(..2),
        Some([b'0', b'x' | b'X' | b'o' | b'O' | b'b' | b'B'])
    ) {
        return None;
    }
    for (tail, suffix) in [
        (b"f32".as_slice(), FloatSuffix::F32),
        (b"f64".as_slice(), FloatSuffix::F64),
    ] {
        if let Some(body) = chunk.strip_suffix(tail) {
            return Some(match classify_unsuffixed_number(body) {
                Ok((TokenKind::FloatLit, TokenValue::Float(text))) => {
                    Ok((TokenKind::FloatLit, TokenValue::WidthFloat { text, suffix }))
                }
                Ok(_) => Err((DiagCode::E0127, "float_form")),
                Err(error) => Err(error),
            });
        }
    }
    None
}

/// 接頭辞（`0x`・`0o`・`0b`。大文字の誤りを含む）を持つ整数リテラル。
fn classify_prefixed(prefix: u8, body: &[u8]) -> Result<(TokenKind, TokenValue), NumberError> {
    const CODE: DiagCode = DiagCode::E0115;
    let radix: u32 = match prefix.to_ascii_lowercase() {
        b'x' => 16,
        b'o' => 8,
        _ => 2,
    };
    // 数字の並びとみなす部分: 10 進の数字（基数に合わないものを含む）、16 進では英字の数字、`_`。
    // `0b102` の `2` を「基数に合わない数字」、`0xfg` の `g` を「直後の文字」と分けるため
    let digit_like =
        |b: u8| b == b'_' || b.is_ascii_digit() || (radix == 16 && b.is_ascii_hexdigit());
    let main_len = body.iter().take_while(|b| digit_like(**b)).count();
    let (main, rest) = body.split_at_checked(main_len).unwrap_or((body, &[]));
    // `_` の規則は塊全体に当てる。表の優先順では `suffix` より先なので、接尾辞の側の `_`（`0xff_g`）も
    // `underscore` として報告する。接頭辞の直後の `_`（`0x_ff`）は前に数字がないので誤り
    let is_digit = |b: u8| b.is_ascii_digit() || (radix == 16 && b.is_ascii_hexdigit());
    if !underscores_between_digits(body, is_digit) {
        return Err((CODE, "underscore"));
    }
    if main
        .iter()
        .any(|b| *b != b'_' && char::from(*b).to_digit(radix).is_none())
    {
        return Err((CODE, "digit"));
    }
    if !has_digit(main) {
        return Err((CODE, "no_digits"));
    }
    if prefix.is_ascii_uppercase() {
        return Err((CODE, "prefix"));
    }
    if !rest.is_empty() {
        return Err((CODE, "suffix"));
    }
    Ok((
        TokenKind::IntLit,
        TokenValue::Int {
            radix,
            digits: without_underscores(main),
        },
    ))
}

/// 10 進の整数リテラルと浮動小数リテラル。
fn classify_decimal(chunk: &[u8]) -> Result<(TokenKind, TokenValue), NumberError> {
    // 整数部、小数部、指数部に分け、残りを「直後の文字」とする
    let int_part = digit_run(chunk, 0);
    let mut k = int_part.len();
    let mut frac = None;
    if chunk.get(k) == Some(&b'.') {
        let f = digit_run(chunk, add(k, 1));
        k = add(k, add(1, f.len()));
        frac = Some(f);
    }
    let mut exp = None;
    if matches!(chunk.get(k), Some(b'e' | b'E')) {
        k = add(k, 1);
        if matches!(chunk.get(k), Some(b'+' | b'-')) {
            k = add(k, 1);
        }
        let x = digit_run(chunk, k);
        k = add(k, x.len());
        exp = Some(x);
    }
    let rest = chunk.get(k..).unwrap_or(&[]);

    // 直後の識別子の `e` は指数部ではないため、数値部分で読んだ小数点と指数部だけで分類する
    // （設計書 01-01「Characters immediately following numeric literals」）。
    let float_form = frac.is_some() || exp.is_some();
    let code = if float_form {
        DiagCode::E0116
    } else {
        DiagCode::E0115
    };

    let int_digits = without_underscores(int_part);
    // 8 進数と誤読されることを避けるため、`0` 以外は `0` で始めない（01-01「Integer literals」）
    if int_digits.len() > 1 && int_digits.starts_with('0') {
        return Err((code, "leading_zero"));
    }
    // `_` の規則は、整数部・小数部・指数部に限らず塊全体に当てる（`12abc_`、`1_e5` も `underscore`）
    if !underscores_between_digits(chunk, |b| b.is_ascii_digit()) {
        return Err((code, "underscore"));
    }
    if frac.is_some_and(|f| !has_digit(f)) {
        return Err((code, "missing_digits"));
    }
    if exp.is_some_and(|x| !has_digit(x)) {
        return Err((code, "exponent"));
    }
    if rest.contains(&b'.') {
        return Err((code, "second_dot"));
    }
    if !rest.is_empty() {
        return Err((code, "suffix"));
    }
    if float_form {
        Ok((
            TokenKind::FloatLit,
            TokenValue::Float(without_underscores(chunk)),
        ))
    } else {
        Ok((
            TokenKind::IntLit,
            TokenValue::Int {
                radix: 10,
                digits: int_digits,
            },
        ))
    }
}

/// `from` から続く、10 進の数字と `_` の並び。
fn digit_run(chunk: &[u8], from: usize) -> &[u8] {
    let tail = chunk.get(from..).unwrap_or(&[]);
    let len = tail
        .iter()
        .take_while(|b| b.is_ascii_digit() || **b == b'_')
        .count();
    tail.get(..len).unwrap_or(&[])
}

fn has_digit(group: &[u8]) -> bool {
    group.iter().any(|b| *b != b'_')
}

/// すべての `_` が二つの数字のあいだにあるか（01-01「Integer literals」）。
/// 先頭・末尾・連続の `_` と、数字でない文字（接頭辞、`.`、`e`、接尾辞の英字）に隣る `_` を拒む。
fn underscores_between_digits(bytes: &[u8], is_digit: impl Fn(u8) -> bool) -> bool {
    bytes.iter().enumerate().all(|(i, b)| {
        *b != b'_'
            || (i
                .checked_sub(1)
                .and_then(|p| bytes.get(p))
                .is_some_and(|p| is_digit(*p))
                && i.checked_add(1)
                    .and_then(|n| bytes.get(n))
                    .is_some_and(|n| is_digit(*n)))
    })
}

fn without_underscores(bytes: &[u8]) -> String {
    bytes
        .iter()
        .filter(|b| **b != b'_')
        .map(|b| char::from(*b))
        .collect()
}

/// 接尾辞の位置までを数値の形として調べる。形の優先順は設計書 02-03「Lexical errors」に従う。
fn classify_decimal_literal(chunk: &[u8]) -> Option<Result<(TokenKind, TokenValue), NumberError>> {
    let prefixed = matches!(
        chunk.get(..2),
        Some([b'0', b'x' | b'X' | b'o' | b'O' | b'b' | b'B'])
    );
    let suffix = if prefixed {
        chunk
            .last()
            .filter(|b| matches!(b, b'm' | b'M'))
            .map(|_| chunk.len().saturating_sub(1))
    } else {
        // 数値部分の直後だけを接尾辞とみなし、識別子の途中の `m` は拾わない
        // （設計書 01-01「Characters immediately following numeric literals」）。
        let mut end = digit_run(chunk, 0).len();
        if chunk.get(end) == Some(&b'.') {
            end = add(end, 1);
            end = add(end, digit_run(chunk, end).len());
        }
        if matches!(chunk.get(end), Some(b'e' | b'E')) {
            end = add(end, 1);
            if matches!(chunk.get(end), Some(b'+' | b'-')) {
                end = add(end, 1);
            }
            end = add(end, digit_run(chunk, end).len());
        }
        chunk
            .get(end)
            .filter(|b| matches!(b, b'm' | b'M'))
            .map(|_| end)
    }?;
    let body = chunk.get(..suffix).unwrap_or(&[]);
    let code = DiagCode::E0124;
    let err = |key| Some(Err((code, key)));
    if prefixed {
        return err("base");
    }
    if body.iter().any(|b| matches!(b, b'e' | b'E')) {
        return err("exponent");
    }
    let parsed = classify_decimal(body);
    if chunk.get(suffix) == Some(&b'M') && add(suffix, 1) == chunk.len() && parsed.is_ok() {
        return err("suffix_case");
    }
    if matches!(parsed, Err((_, "leading_zero"))) {
        return err("leading_zero");
    }
    if !underscores_between_digits(chunk, |b| b.is_ascii_digit()) {
        return err("underscore");
    }
    if matches!(parsed, Err((_, "missing_digits"))) {
        return err("missing_digits");
    }
    if parsed.is_err() || add(suffix, 1) != chunk.len() || chunk.get(suffix) != Some(&b'm') {
        return err("suffix");
    }
    Some(Ok((
        TokenKind::DecimalLit,
        TokenValue::Decimal(without_underscores(body)),
    )))
}

/// 元のエスケープを保って引用符を変える。補間の開始もエスケープし、同じ文字の並びを保つ。
fn char_to_string(body: &str) -> String {
    let mut result = String::from("\"");
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('\'') => result.push('\''),
                Some(c) => {
                    result.push('\\');
                    result.push(c);
                }
                None => result.push_str("\\\\"),
            },
            '"' => result.push_str("\\\""),
            '$' if chars.peek() == Some(&'{') => result.push_str("\\$"),
            c => result.push(c),
        }
    }
    result.push('"');
    result
}

#[cfg(test)]
mod tests;
