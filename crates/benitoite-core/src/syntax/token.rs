//! 字句（設計書 02-03「Tokens」、01-01）。

use crate::base::Span;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TokenKind {
    LowerIdent,
    UpperIdent,
    IntLit,
    FloatLit,
    /// `Decimal` のリテラル（`1.25m`）
    DecimalLit,
    /// 文字列補間を含まない文字列リテラル（複数行の文字列と raw 文字列を含む）
    StringLit,
    /// 補間の開始: 開きの引用符から最初の `${` まで
    StrStart,
    /// 補間の中間: 式の後の `}` から次の `${` まで
    StrMid,
    /// 補間の終わり: 最後の式の後の `}` から閉じの引用符まで
    StrEnd,
    CharLit,
    // キーワード（02-03「Tokens」のキーワードの表）
    KwAnd,
    KwBind,
    KwCase,
    KwConst,
    KwData,
    KwDie,
    KwDiv,
    KwDo,
    KwEffect,
    KwElse,
    KwEnd,
    KwFalse,
    KwFunction,
    KwHandle,
    KwIf,
    KwImplement,
    KwImport,
    KwLambda,
    KwBlock,
    KwLazy,
    KwMatch,
    KwMod,
    KwNot,
    KwOr,
    KwPublic,
    KwRecord,
    KwRefinement,
    KwResume,
    KwReturn,
    KwShadow,
    KwThen,
    KwTrait,
    KwTrue,
    KwTry,
    KwType,
    KwUses,
    KwWith,
    // 演算子と区切り記号（01-01「Operators and delimiters」）
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `=`
    Eq,
    /// `<>`
    NotEq,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
    /// `|>`
    PipeGt,
    /// `->`
    Arrow,
    /// `<-`
    LeftArrow,
    /// `:`
    Colon,
    /// `,`
    Comma,
    /// `.`
    Dot,
    /// `..`
    DotDot,
    /// `&`
    Amp,
    /// `@`
    At,
    LParen,
    RParen,
    LBracket,
    RBracket,
    /// `_` 一文字
    Underscore,
    /// 改行の印。字句の切り出しの工程だけが作る
    LineBreak,
    /// 改行の判定で残った改行字句（NEWLINE）
    Newline,
    /// 字句を切り出す工程が誤りを報告済みの字句（許されない文字、誤りを含むリテラルなど）。
    /// 構文解析器は、期待していた構文の誤りのノードにし、新たな構文エラーを報告しない
    Error,
    /// 字句に使えない記号（`;`・`{`・`}`・`==`・`!=`・`&&`・`||`・`!`・`=>`・`%`・`?`・`#`・`|` など）。
    /// 値は `TokenValue::Symbol`。構文解析器が文脈で修正案を選んで報告する（02-03「Lexical errors」）
    BadSymbol,
    /// ファイルの終わり。span の長さは 0
    Eof,
}

/// 整数リテラルの符号と幅を指定する接尾辞。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IntegerSuffix {
    S8,
    S16,
    S32,
    S64,
    U8,
    U16,
    U32,
    U64,
}

/// 浮動小数リテラルの幅を指定する接尾辞。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FloatSuffix {
    F32,
    F64,
}

/// 字句が持つ値（02-03「Tokens」の表）。
#[derive(Clone, PartialEq, Debug)]
pub enum TokenValue {
    None,
    /// 識別子の綴り
    Ident(String),
    /// 基数（2・8・10・16）と、接頭辞と `_` を除いた数字列
    Int {
        radix: u32,
        digits: String,
    },
    /// `_` を除いた字面
    Float(String),
    /// 接尾辞付きの整数。数字列は接頭辞・下線・接尾辞を含まない。
    WidthInt {
        radix: u32,
        digits: String,
        suffix: IntegerSuffix,
    },
    /// 接尾辞付きの浮動小数。字面は下線・接尾辞を含まない。
    WidthFloat {
        text: String,
        suffix: FloatSuffix,
    },
    /// `_` と接尾辞 `m` を除いた字面
    Decimal(String),
    /// エスケープを解いた後の文字列。複数行の文字列は字下げを除き行末の `\` を処理した後、
    /// raw 文字列は書いた文字の並びそのもの。`StrStart`・`StrMid`・`StrEnd` はその部分の文字列
    Str(String),
    /// エスケープを解いた後のスカラー値
    Char(char),
    /// `BadSymbol` の記号の字面
    Symbol(String),
}

/// 字句の種類・範囲・物理行・値（設計書 02-03「Tokens」）。
#[derive(Clone, PartialEq, Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    /// `span.start` が属する物理行。1 起点。
    pub start_line: u32,
    /// 排他的な `span.end` が属する物理行。1 起点。
    pub end_line: u32,
    pub value: TokenValue,
}

/// 外側の先読みでは文字列全体を飛ばし、現在の補間の閉じで止まる。
/// 字句列を一度辿り、補間の入れ子の中の記号を外側へ見せない（02-03「Nested interpolation」）。
pub(crate) fn outside_strings(tokens: &[Token]) -> impl Iterator<Item = &Token> {
    let mut nesting = 0_usize;
    tokens
        .iter()
        .scan((), move |(), token| {
            if token.kind == TokenKind::StrStart {
                nesting = nesting.saturating_add(1);
            } else if matches!(token.kind, TokenKind::StrMid | TokenKind::StrEnd) && nesting == 0 {
                return None;
            } else if token.kind == TokenKind::StrEnd {
                nesting = nesting.saturating_sub(1);
            } else if nesting == 0 {
                return Some(Some(token));
            }
            Some(None)
        })
        .flatten()
}

/// `tokens` の先頭の `with` が `handle` の節を始めるか。生の改行を読み飛ばした次が `case`・
/// NEWLINE・旧式の `when …:` なら節の始まりとし、資源の束縛（`with r = … do`）や `when` の
/// 呼び出しと区別する。`with` の後の生の改行は改行の判定で捨てられるので、構文解析器の見る
/// 字句と同じ所を見る。改行の判定と構文解析器が同じ区別を使う（設計書 02-03「Error recovery」）。
pub(crate) fn with_starts_clause(tokens: &[Token]) -> bool {
    if tokens.first().is_none_or(|t| t.kind != TokenKind::KwWith) {
        return false;
    }
    let rest = tokens.get(1..).unwrap_or_default();
    let skipped = rest
        .iter()
        .position(|t| t.kind != TokenKind::LineBreak)
        .unwrap_or(rest.len());
    let rest = rest.get(skipped..).unwrap_or_default();
    let Some(next) = rest.first() else {
        return false;
    };
    matches!(next.kind, TokenKind::KwCase | TokenKind::Newline)
        || matches!(&next.value, TokenValue::Ident(s) if s == "when")
            && legacy_clause_head(rest.get(1..).unwrap_or_default())
}

/// 篩型の述語を始める語 `where` か。予約語でないので、小文字の名前の字句として来る
/// （設計書 01-01「Keywords」、01-02「Refinement types」）。
pub(crate) fn is_where(token: &Token) -> bool {
    token.kind == TokenKind::LowerIdent
        && matches!(&token.value, TokenValue::Ident(word) if word == "where")
}

/// 旧式の節の頭 `when …:` か。括弧の外の `:` まで確かめる（foreign::when_ahead と同じ）。
fn legacy_clause_head(tokens: &[Token]) -> bool {
    let mut nesting = 0_u32;
    for token in outside_strings(tokens) {
        if nesting == 0 && token.kind == TokenKind::Colon {
            return true;
        }
        if nesting == 0
            && matches!(
                token.kind,
                TokenKind::Newline
                    | TokenKind::LineBreak
                    | TokenKind::KwEnd
                    | TokenKind::Eof
                    | TokenKind::Arrow
                    | TokenKind::Eq
            )
        {
            return false;
        }
        if matches!(token.kind, TokenKind::LParen | TokenKind::LBracket) {
            nesting = nesting.saturating_add(1);
        } else if matches!(token.kind, TokenKind::RParen | TokenKind::RBracket) {
            nesting = nesting.saturating_sub(1);
        }
    }
    false
}

/// 型の後の `{`（`open`）が古い形の篩 `基{束縛名 | 述語}` を書こうとしたものか。`{` の直後が同じ行の
/// 値の字句で、同じ行の閉じの `}` までの括弧の外に `|` か比べの演算子があれば篩と読む。それ以外
/// （直後が改行・`}`・キーワード・`(` など）は、他の言語の波括弧のブロック
/// （`function main() -> Unit { () }`）である（設計書 01-02「Refinement types」）。`rest` は `{` の後の
/// 字句の並びであり、改行の判定の前と後のどちらの列でもよい（行の番号で同じ行かを見る）。
/// `result` は、`{` が結果の型の後に空白を置いて書いたものか（`brace_after_result`）。その `{` は
/// 他の言語の本体の波括弧でもあるので（`-> Boolean { x > 0 }`）、比べでなく `|` だけで篩と読む。
/// 構文解析器・改行の判定・ラムダの境目の先読みが、この一つの判定を共に使う。
pub(crate) fn brace_refinement_ahead<'a>(
    open: &Token,
    rest: impl IntoIterator<Item = &'a Token>,
    result: bool,
) -> bool {
    let line = open.end_line;
    let mut rest = rest.into_iter().peekable();
    let Some(first) = rest.peek() else {
        return false;
    };
    if first.start_line > line
        || !matches!(
            first.kind,
            TokenKind::LowerIdent
                | TokenKind::KwRecord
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
    for t in rest {
        if t.start_line > line || t.kind == TokenKind::Eof {
            return false;
        }
        let symbol = if let (TokenKind::BadSymbol, TokenValue::Symbol(s)) = (&t.kind, &t.value) {
            s.as_str()
        } else {
            ""
        };
        let outside = nesting == 0 && braces == 0;
        // 補間の中の `{` では、補間の終わり（`}${` と `}"`）が波括弧の区間も終える。
        if nesting == 0 && matches!(t.kind, TokenKind::StrMid | TokenKind::StrEnd) {
            return false;
        }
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
                || !result
                    && matches!(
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

/// `{`（`open`）が、関数やラムダの結果の型（`->` の後の型）の後に空白を置いて書いたものか。`before` は
/// `{` の前の字句を近い方から並べたもの。型の名前・`.`・角括弧と丸括弧の組を遡り、`->` に届けば
/// 結果の型である。型に付けて書いた `{`（`-> Integer{x > 0}`）は古い形の篩の書き方なので含めない。
pub(crate) fn brace_after_result<'a>(
    open: &Token,
    before: impl IntoIterator<Item = &'a Token>,
) -> bool {
    let mut before = before.into_iter().peekable();
    if before
        .peek()
        .is_none_or(|last| last.span.end >= open.span.start)
    {
        return false;
    }
    let mut depth = 0_usize;
    for t in before {
        if matches!(t.kind, TokenKind::RBracket | TokenKind::RParen) {
            depth = depth.saturating_add(1);
        } else if matches!(t.kind, TokenKind::LBracket | TokenKind::LParen) {
            let Some(outer) = depth.checked_sub(1) else {
                return false;
            };
            depth = outer;
        } else if depth == 0 && t.kind == TokenKind::Arrow {
            return true;
        } else if depth == 0
            && !matches!(
                t.kind,
                TokenKind::UpperIdent | TokenKind::Dot | TokenKind::KwDie
            )
        {
            return false;
        }
    }
    false
}

/// コメントの種類（02-03「Comments and documentation comments」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommentKind {
    /// `//`（`////` 以上を含む）
    Plain,
    /// `///`: 直後の宣言の説明
    Doc,
    /// `//!`: ファイルのモジュールの説明
    ModuleDoc,
}

/// コメント一つ。本文は `//`・`///`・`//!` の後から行末まで（改行を含まない）。
#[derive(Clone, PartialEq, Debug)]
pub struct Comment {
    pub span: Span,
    pub kind: CommentKind,
    pub text: String,
}
