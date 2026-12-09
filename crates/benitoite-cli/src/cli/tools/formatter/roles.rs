//! 字句の位置ごとの役割の表（設計書 06-03「Input representation」「Inter-token spacing」「Indentation」「Blank lines」）。
//! 字下げと空白の規則に要る構文の情報（開き・区切り・閉じの字句、並びの要素、呼び出しの括弧、単項の `-`）は
//! 字句の列だけでは決まらないので、AST を辿って字句ごとに決める。

/// 行の最初の字句の前の空の行を除く二つの理由。中身が空の構文の閉じでは両方が当てはまる
/// （設計書 06-03「Blank lines」）。どちらも当てはまらなければ、書き手の空の行を一つまで保つ。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct BlankBefore {
    /// 構文の中身の最初の行・属性と宣言の間。前のコードの行との間の空の行を、
    /// コメントだけの行の前でも除く
    pub leading: bool,
    /// 閉じの字句・`else`・節の並びを始める `with`。その行の直前の空の行だけを除く
    pub direct: bool,
}

/// 字句一つの役割。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct TokenRole {
    /// 行の最初の字句のときの段（字下げの空白は `level * INDENT_WIDTH`）
    pub level: u32,
    /// 同じ行の直前の字句との間に空白を一つ置くか。行の最初の字句では使わない
    pub space_before: bool,
    /// 行の最初の字句のときの、その前の空の行の扱い
    pub blank_before: BlankBefore,
    /// 閉じの字句か、中身が空の分岐・本体の後の区切りの字句のとき、構文の中の行の段。ほかの字句では `None`
    pub inner_level: Option<u32>,
}

/// トップレベルの宣言の種類（06-03「Blank lines」の、宣言の間の空の行の規則）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TopKind {
    Import,
    Const,
    Other,
}

/// トップレベルの宣言一つの範囲。`first`・`last` は字句の列の添字である。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TopRange {
    /// 属性を含めた最初の字句
    pub first: usize,
    /// 最後の字句（`end` のある宣言は `end` の後の語）
    pub last: usize,
    pub kind: TopKind,
}

/// 役割の表。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct RoleTable {
    /// `lex` の字句の列と同じ添字。`LineBreak` と `Eof` の項目は既定の値のまま使わない
    pub roles: Vec<TokenRole>,
    /// トップレベルの宣言（import の宣言を含む）の範囲。ソースの順
    pub top: Vec<TopRange>,
    /// 内部の空白も元のまま写す、不正な範囲引数の要素。ソース順で重複を含まない。
    pub verbatim: Vec<Span>,
}

use benitoite_core::base::Span;
use benitoite_core::syntax::ast::LambdaEnding;
use benitoite_core::syntax::ast::Module;
use benitoite_core::syntax::token::Token;

/// 検証で字句番号に直す前のラムダの範囲（06-03「Post-format verification」）。
#[derive(Clone, Copy)]
pub(super) struct LambdaSpans {
    pub span: Span,
    pub body: Span,
    pub ending: LambdaEnding,
}

/// 役割と同じ AST の走査で、入れ子を含むすべてのラムダを集める。
pub(super) fn lambda_spans(module: &Module, tokens: &[Token]) -> Vec<LambdaSpans> {
    let mut walker = walk::Walker::new(tokens);
    walker.module(module);
    walker.lambda_spans()
}

/// AST と `lex` の字句の列から役割の表を作る（本章「役割の表」）。`module` は誤りのノードを含まない。
/// `text` はソースのバイト列で、複数行の文字列の字句の行を数えるために読む。
pub fn build_roles(module: &Module, tokens: &[Token], text: &[u8]) -> RoleTable {
    // 複数行の文字列の字句は、字句の span がそのまま行をまたぐので、行の最初の字句は改行の印の
    // 直後の字句として決まる（設計書 06-03「Input representation」）。`text` は行を数え直すためには読まない。
    let _ = text;
    let mut walker = walk::Walker::new(tokens);
    walker.module(module);
    walker.finish()
}

mod walk;

#[cfg(test)]
pub(super) mod tests;
