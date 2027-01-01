//! 診断に埋める字句と構文の呼び名（設計書 02-03「Diagnostics from syntax rules」）。
use crate::syntax::token::{Token, TokenKind, TokenValue};

pub(super) fn token_name(kind: TokenKind) -> &'static str {
    match kind {
        TokenKind::LowerIdent => "a lowercase name",
        TokenKind::UpperIdent => "an uppercase name",
        TokenKind::IntLit => "an integer literal",
        TokenKind::FloatLit => "a floating-point literal",
        TokenKind::DecimalLit => "a Decimal literal",
        TokenKind::StringLit => "a string literal",
        TokenKind::StrStart => "an interpolated string",
        TokenKind::StrMid => "an interpolation segment",
        TokenKind::StrEnd => "the end of an interpolated string",
        TokenKind::CharLit => "a character literal",
        TokenKind::KwAnd => "`and`",
        TokenKind::KwBind => "`bind`",
        TokenKind::KwCase => "`case`",
        TokenKind::KwConst => "`const`",
        TokenKind::KwData => "`data`",
        TokenKind::KwDie => "`die`",
        TokenKind::KwDiv => "`div`",
        TokenKind::KwDo => "`do`",
        TokenKind::KwEffect => "`effect`",
        TokenKind::KwElse => "`else`",
        TokenKind::KwEnd => "`end`",
        TokenKind::KwFalse => "`false`",
        TokenKind::KwFunction => "`function`",
        TokenKind::KwHandle => "`handle`",
        TokenKind::KwIf => "`if`",
        TokenKind::KwImplement => "`implement`",
        TokenKind::KwImport => "`import`",
        TokenKind::KwLambda => "`lambda`",
        TokenKind::KwBlock => "`block`",
        TokenKind::KwLazy => "`lazy`",
        TokenKind::KwMatch => "`match`",
        TokenKind::KwMod => "`mod`",
        TokenKind::KwNot => "`not`",
        TokenKind::KwOr => "`or`",
        TokenKind::KwPublic => "`public`",
        TokenKind::KwRecord => "`record`",
        TokenKind::KwRefinement => "`refinement`",
        TokenKind::KwResume => "`resume`",
        TokenKind::KwReturn => "`return`",
        TokenKind::KwShadow => "`shadow`",
        TokenKind::KwThen => "`then`",
        TokenKind::KwTrait => "`trait`",
        TokenKind::KwTrue => "`true`",
        TokenKind::KwTry => "`try`",
        TokenKind::KwType => "`type`",
        TokenKind::KwUses => "`uses`",
        TokenKind::KwWith => "`with`",
        TokenKind::Plus => "`+`",
        TokenKind::Minus => "`-`",
        TokenKind::Star => "`*`",
        TokenKind::Slash => "`/`",
        TokenKind::Eq => "`=`",
        TokenKind::NotEq => "`<>`",
        TokenKind::Lt => "`<`",
        TokenKind::Le => "`<=`",
        TokenKind::Gt => "`>`",
        TokenKind::Ge => "`>=`",
        TokenKind::PipeGt => "`|>`",
        TokenKind::Arrow => "`->`",
        TokenKind::LeftArrow => "`<-`",
        TokenKind::Colon => "`:`",
        TokenKind::Comma => "`,`",
        TokenKind::Dot => "`.`",
        TokenKind::DotDot => "`..`",
        TokenKind::Amp => "`&`",
        TokenKind::At => "`@`",
        TokenKind::LParen => "`(`",
        TokenKind::RParen => "`)`",
        TokenKind::LBracket => "`[`",
        TokenKind::RBracket => "`]`",
        TokenKind::Underscore => "`_`",
        TokenKind::LineBreak => "a line break",
        TokenKind::Newline => "a newline",
        TokenKind::Error => "an invalid token",
        TokenKind::BadSymbol => "an invalid symbol",
        TokenKind::Eof => "the end of the file",
    }
}

pub(super) fn keyword(kind: TokenKind) -> Option<&'static str> {
    match kind {
        TokenKind::LowerIdent => None,
        TokenKind::UpperIdent => None,
        TokenKind::IntLit => None,
        TokenKind::FloatLit => None,
        TokenKind::DecimalLit => None,
        TokenKind::StringLit => None,
        TokenKind::StrStart => None,
        TokenKind::StrMid => None,
        TokenKind::StrEnd => None,
        TokenKind::CharLit => None,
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
        TokenKind::Plus => None,
        TokenKind::Minus => None,
        TokenKind::Star => None,
        TokenKind::Slash => None,
        TokenKind::Eq => None,
        TokenKind::NotEq => None,
        TokenKind::Lt => None,
        TokenKind::Le => None,
        TokenKind::Gt => None,
        TokenKind::Ge => None,
        TokenKind::PipeGt => None,
        TokenKind::Arrow => None,
        TokenKind::LeftArrow => None,
        TokenKind::Colon => None,
        TokenKind::Comma => None,
        TokenKind::Dot => None,
        TokenKind::DotDot => None,
        TokenKind::Amp => None,
        TokenKind::At => None,
        TokenKind::LParen => None,
        TokenKind::RParen => None,
        TokenKind::LBracket => None,
        TokenKind::RBracket => None,
        TokenKind::Underscore => None,
        TokenKind::LineBreak => None,
        TokenKind::Newline => None,
        TokenKind::Error => None,
        TokenKind::BadSymbol => None,
        TokenKind::Eof => None,
    }
}

pub(super) fn describe(token: &Token) -> String {
    if let TokenValue::Ident(name) | TokenValue::Symbol(name) = &token.value {
        return format!("`{name}`");
    }
    token_name(token.kind).to_owned()
}
pub(super) const NAME: &str = "a name";
pub(super) const LOWER_NAME: &str = "a lowercase name";
pub(super) const UPPER_NAME: &str = "an uppercase name";
pub(super) const EXPRESSION: &str = "an expression";
pub(super) const PATTERN: &str = "a pattern";
pub(super) const TYPE: &str = "a type";
pub(super) const DECLARATION: &str = "a declaration";
pub(super) const FUNCTION: &str = "a function declaration";
pub(super) const ATTRIBUTE: &str = "an attribute";
pub(super) const RECORD: &str = "a record declaration";
pub(super) const ALIAS: &str = "a type alias";
pub(super) const CONSTANT: &str = "a constant declaration";
pub(super) const TRAIT: &str = "a trait declaration";
pub(super) const IMPLEMENT: &str = "an implementation declaration";
pub(super) const IMPLEMENTATION_METHOD: &str = "an implementation method";
pub(super) const TYPE_CLASS_METHOD_DECLARATION: &str = "a type-class method declaration";
pub(super) const EFFECT: &str = "an effect declaration";
pub(super) const LAZY_BODY: &str = "a lazy body";
pub(super) const GUARD: &str = "a match guard";
pub(super) const RANGE: &str = "a range pattern";
pub(super) const LIST_PATTERN: &str = "a list pattern";
pub(super) const CONSTRAINT: &str = "a builtin constraint";
// `range` は予約語ではなく、型パラメータの並びの先頭でだけ意味を持つ語である
// （設計書 01-02「Full first-release grammar」の `FnTypeParam`）。
pub(super) const RANGE_WORD: &str = "range";
pub(super) const RANGE_KIND: &str = "`path`, `host`, or `endpoint`";
// 属性の整数の引数の期待と、引数を書かなかったときの「見つけたもの」
// （設計書 01-02「Attributes (first release)」）。
pub(super) const PROOF_STEPS_VALUE: &str = "a positive decimal integer literal, such as `200000`";
/// 手数を数える型の上限を超えた `@proofSteps(n)` への期待（設計書 01-02「Attributes (first release)」）。
pub(super) fn proof_steps_too_large() -> String {
    format!(
        "a positive decimal integer literal no larger than {}",
        u64::MAX
    )
}
pub(super) const NO_ARGUMENT: &str = "no argument";
pub(super) const FIELD: &str = "a record field";
pub(super) const FIELD_ARG: &str = "a field argument";
pub(super) const FIELD_PAT: &str = "a field pattern";
pub(super) const OPERATION: &str = "an effect operation";
pub(super) const HANDLE_CLAUSE: &str = "a handler clause";
pub(super) const PARAMETER: &str = "a parameter";
pub(super) const TYPE_PARAMETER: &str = "a type parameter";
pub(super) const ARM: &str = "a match branch";
pub(super) const STATEMENT: &str = "a statement";
pub(super) const COMMA_OR_RPAREN: &str = "`,` or `)`";
pub(super) const COMMA_OR_RBRACKET: &str = "`,` or `]`";
pub(super) const NEWLINE_OR_END: &str = "a newline or the end of the block";
pub(super) const DATA: &str = "a data declaration";
pub(super) const RPAREN: &str = "`)`";
// 篩の区切りは字句として受け付けない記号なので、期待する字句の呼び名を定数にする
// （設計書 02-03「Diagnostics from syntax rules」「Type parsing」）。
pub(super) const VERTICAL_BAR: &str = "`|`";
pub(super) const RBRACE: &str = "`}`";
// 篩型の述語を始める語。予約語でないので、字面で見分ける（設計書 01-02「Refinement types」）。
pub(super) const WHERE_WORD: &str = "where";
pub(super) const WHERE: &str = "`where`";

// 先頭の部分の呼び名は予約語の表とは分ける（設計書 01-01「Keywords」）。
pub(super) use crate::syntax::header::{
    BENITOITE, DEPENDENCY, DEPENDENCY_FIELDS, HASH, LANGUAGE, PACKAGE, PACKAGE_FIELDS, PATH,
    UNAVAILABLE_FIELDS,
};
pub(super) const VERSION_STRING: &str = "a version string";
pub(super) const FIELD_STRING: &str = "a string without interpolation";
pub(super) const LIMIT_KEY: &str = "a limit key with lowercase ASCII letters and hyphens";

pub(super) const EXTERNAL_TYPE_DECL: &str = "an external type declaration";

pub(super) const DIE_MESSAGE: &str = "the message of `or die`";

// 値引数の並びの、先に書いた引数を指す副次診断の印。
pub(super) const FIRST_ARGUMENT: &str = "first";
