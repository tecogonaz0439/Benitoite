//! `benitoite ide search-type`: 関数の型で、呼べる宣言を探す。
//!
//! 問い合わせは Benitoite の関数の型の形（`function[T](List[T]) -> Option[T]`）で書き、引数の名前を省ける。
//! 処理系の構文に無い形（引数の名前の省略、`function[T]` の型の変数、どの型にも合う穴 `_`）を受けるので、
//! 問い合わせだけの小さな構文解析器で読む（言語の構文は変えない）。
//!
//! 照合の規則（設計の問い 4 の決定）:
//!
//! 1. 引数の順を問わない。問い合わせの引数と候補の引数を型で一対一に当てる。入れ替えて合えば `reordered`。
//! 2. 引数の名前は、書いたときだけ順位に使う。名前が違っても候補から外さない。
//! 3. 候補の型の変数の付け替えだけで合えば `exact`、候補の型の変数に問い合わせの型を当てて合えば
//!    `instantiated`。問い合わせの型の変数に候補の具体の型は当てない。
//! 4. 篩の述語は見ない（問い合わせに書いた述語は読み飛ばす）。
//! 5. エフェクトは、問い合わせに `uses` を書いたときだけ絞る。`--pure` はエフェクトの無い候補だけにする。
//! 6. 型クラスの制約は照合に使わない。
//! 7. 型の別名は展開してから照合する（宣言の型は型検査が展開した型である）。
//! 8. `_` はどの型にも合う。合った型は代入に `_` として示す。
//! 9. 探すのは呼べる宣言（トップレベルの関数・外部の関数・型クラスのメソッド・エフェクトの操作・構成子）。
//!
//! 照合の再帰は問い合わせの木の深さで止まる（問い合わせの入れ子は [`MAX_DEPTH`] までに限る）。

use std::collections::{BTreeMap, BTreeSet};

use crate::base::BindingId;
use crate::modules::{ModuleKind, ModuleTable};
use crate::resolve::{BindingKind, ResolveOutput};
use crate::typeck::TypeckOutput;
use crate::types::builtin::{BuiltinEffectId, BuiltinTypeId, find_builtin_effect};
use crate::types::{EffectName, Scheme, Ty, TyCon, TyNames};

use super::snapshot::{Snapshot, program_for_file};
use super::symbols::{Candidate, DeclKey, TypeNames, binding_candidate, declaration_key};

/// 問い合わせの入れ子の深さの上限。照合の再帰をこの深さで止める。
pub const MAX_DEPTH: u32 = 64;

/// 引数の並べ替えを全て試す引数の数の上限。これより多い引数は、書いた順だけで合わせる。
pub const MAX_PERMUTED: usize = 6;

/// 問い合わせの構文の誤り。`column` は問い合わせの文字列の中の列（1 から数え、コードポイントで数える）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct QueryError {
    pub column: u32,
    pub detail: String,
}

/// 構文の誤りの文（設計書 02-10「Message language」に従い英語で書く）。
pub mod text {
    pub const EXPECTED: &str = "expected {expected}, found {found}";
    pub const END: &str = "the end of the query";
    pub const UNEXPECTED_CHARACTER: &str = "unexpected character `{character}`";
    pub const UNTERMINATED_STRING: &str = "the string is not closed";
    pub const UNTERMINATED_PREDICATE: &str = "the refinement predicate is not closed with `}`";
    pub const TOO_DEEP: &str = "the query nests types more than {limit} levels deep";
    pub const DUPLICATE_VARIABLE: &str = "the type variable `{name}` is declared twice";
    pub const VARIABLE_ARGUMENTS: &str = "the type variable `{name}` takes no type arguments";
    pub const VALUE_ARGUMENTS: &str =
        "value arguments of a type are not compared; write the type without them";
    pub const EFFECT_VARIABLE: &str =
        "effect variables are not supported in a query; write the effects after `uses`";
}

/// 読んだ問い合わせ。
#[derive(Clone, PartialEq, Debug)]
pub struct Query {
    /// `function[T, U]` で宣言した型の変数の名前
    pub variables: Vec<String>,
    pub params: Vec<QueryParam>,
    pub ret: QueryType,
    /// `uses` に書いたエフェクト。書かなければ `None`（絞らない）
    pub uses: Option<Vec<QueryEffect>>,
}

/// 問い合わせの引数一つ。
#[derive(Clone, PartialEq, Debug)]
pub struct QueryParam {
    pub name: Option<String>,
    pub ty: QueryType,
}

/// 問い合わせの型一つ。`text` は問い合わせに書いた字面、`column` はその始まりの列。
#[derive(Clone, PartialEq, Debug)]
pub struct QueryType {
    pub text: String,
    pub column: u32,
    pub kind: QueryTypeKind,
}

#[derive(Clone, PartialEq, Debug)]
pub enum QueryTypeKind {
    /// `_`
    Hole,
    /// 名前の型（`List[Integer]`、`Lib.Price.Prices`、宣言した型の変数 `T`）。範囲の引数は読み飛ばす
    Named {
        path: Vec<String>,
        args: Vec<QueryType>,
    },
    /// 関数の型。入れ子の関数の型の `uses` は照合に使わない
    Function {
        params: Vec<QueryParam>,
        ret: Box<QueryType>,
    },
}

/// `uses` に書いたエフェクト一つ（`Console.Write`、`Fail[String]`）。範囲の引数は読み飛ばす。
#[derive(Clone, PartialEq, Debug)]
pub struct QueryEffect {
    pub path: Vec<String>,
    pub args: Vec<QueryType>,
    pub text: String,
    pub column: u32,
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum Tok {
    Ident(String),
    /// 数字の並び（型の値引数に書く。問い合わせでは受けないが、誤りの位置を正しく示すために字句にする）
    Number,
    Str,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Dot,
    Arrow,
    Underscore,
    /// 読み飛ばした篩の述語 `{...}`
    Predicate,
    End,
}

#[derive(Clone, Debug)]
struct Token {
    tok: Tok,
    /// 始まりの列（1 から）
    column: u32,
    /// 字面の始まりと終わりのバイトの位置
    start: usize,
    end: usize,
}

fn describe(tok: &Tok) -> String {
    match tok {
        Tok::Ident(name) => format!("`{name}`"),
        Tok::Number => "a number".to_owned(),
        Tok::Str => "a string".to_owned(),
        Tok::LParen => "`(`".to_owned(),
        Tok::RParen => "`)`".to_owned(),
        Tok::LBracket => "`[`".to_owned(),
        Tok::RBracket => "`]`".to_owned(),
        Tok::Comma => "`,`".to_owned(),
        Tok::Colon => "`:`".to_owned(),
        Tok::Dot => "`.`".to_owned(),
        Tok::Arrow => "`->`".to_owned(),
        Tok::Underscore => "`_`".to_owned(),
        Tok::Predicate => "a refinement predicate".to_owned(),
        Tok::End => text::END.to_owned(),
    }
}

// 問い合わせを字句に分ける。空白は読み飛ばし、篩の述語 `{...}` は、入れ子の括弧と文字列を数えて一つの字句にする。
fn lex(query: &str) -> Result<Vec<Token>, QueryError> {
    let chars: Vec<(usize, char)> = query.char_indices().collect();
    let mut tokens = Vec::new();
    let mut index = 0usize;
    let column_of = |index: usize| u32::try_from(index.saturating_add(1)).unwrap_or(u32::MAX);
    let byte_of = |index: usize| chars.get(index).map_or(query.len(), |(byte, _)| *byte);
    while let Some(&(start, c)) = chars.get(index) {
        let column = column_of(index);
        let single = |tok: Tok| Token {
            tok,
            column,
            start,
            end: start.saturating_add(c.len_utf8()),
        };
        if c.is_whitespace() {
            index = index.saturating_add(1);
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let mut end = index;
            while chars
                .get(end)
                .is_some_and(|(_, c)| c.is_ascii_alphanumeric() || *c == '_')
            {
                end = end.saturating_add(1);
            }
            let word: String = chars
                .get(index..end)
                .unwrap_or_default()
                .iter()
                .map(|(_, c)| *c)
                .collect();
            let tok = if word == "_" {
                Tok::Underscore
            } else {
                Tok::Ident(word)
            };
            tokens.push(Token {
                tok,
                column,
                start,
                end: byte_of(end),
            });
            index = end;
            continue;
        }
        if c.is_ascii_digit() {
            let mut end = index;
            while chars
                .get(end)
                .is_some_and(|(_, c)| c.is_ascii_alphanumeric() || *c == '_')
            {
                end = end.saturating_add(1);
            }
            tokens.push(Token {
                tok: Tok::Number,
                column,
                start,
                end: byte_of(end),
            });
            index = end;
            continue;
        }
        let tok = match c {
            '(' => Some(Tok::LParen),
            ')' => Some(Tok::RParen),
            '[' => Some(Tok::LBracket),
            ']' => Some(Tok::RBracket),
            ',' => Some(Tok::Comma),
            ':' => Some(Tok::Colon),
            '.' => Some(Tok::Dot),
            _ => None,
        };
        if let Some(tok) = tok {
            tokens.push(single(tok));
            index = index.saturating_add(1);
            continue;
        }
        if c == '-' && chars.get(index.saturating_add(1)).map(|(_, c)| *c) == Some('>') {
            tokens.push(Token {
                tok: Tok::Arrow,
                column,
                start,
                end: start.saturating_add(2),
            });
            index = index.saturating_add(2);
            continue;
        }
        if c == '"' {
            let end = skip_string(&chars, index).ok_or_else(|| QueryError {
                column,
                detail: text::UNTERMINATED_STRING.to_owned(),
            })?;
            tokens.push(Token {
                tok: Tok::Str,
                column,
                start,
                end: byte_of(end),
            });
            index = end;
            continue;
        }
        if c == '{' {
            let end = skip_predicate(&chars, index).ok_or_else(|| QueryError {
                column,
                detail: text::UNTERMINATED_PREDICATE.to_owned(),
            })?;
            tokens.push(Token {
                tok: Tok::Predicate,
                column,
                start,
                end: byte_of(end),
            });
            index = end;
            continue;
        }
        return Err(QueryError {
            column,
            detail: text::UNEXPECTED_CHARACTER.replace("{character}", &c.to_string()),
        });
    }
    tokens.push(Token {
        tok: Tok::End,
        column: column_of(chars.len()),
        start: query.len(),
        end: query.len(),
    });
    Ok(tokens)
}

// `"` で始まる文字列の終わりの次の添字。`\` は次の一文字を逃がす。
fn skip_string(chars: &[(usize, char)], start: usize) -> Option<usize> {
    let mut index = start.saturating_add(1);
    loop {
        match chars.get(index)?.1 {
            '"' => return Some(index.saturating_add(1)),
            '\\' => index = index.saturating_add(2),
            _ => index = index.saturating_add(1),
        }
    }
}

// `{` で始まる篩の述語の終わりの次の添字。入れ子の `{}` と文字列を数える。
fn skip_predicate(chars: &[(usize, char)], start: usize) -> Option<usize> {
    let mut depth = 0u32;
    let mut index = start;
    loop {
        match chars.get(index)?.1 {
            '{' => {
                depth = depth.saturating_add(1);
                index = index.saturating_add(1);
            }
            '}' => {
                depth = depth.saturating_sub(1);
                index = index.saturating_add(1);
                if depth == 0 {
                    return Some(index);
                }
            }
            '"' => index = skip_string(chars, index)?,
            _ => index = index.saturating_add(1),
        }
    }
}

struct Parser<'a> {
    query: &'a str,
    tokens: Vec<Token>,
    at: usize,
    variables: Vec<String>,
}

impl Parser<'_> {
    fn peek(&self) -> &Token {
        self.tokens
            .get(self.at)
            .or_else(|| self.tokens.last())
            .unwrap_or(&END_TOKEN)
    }

    fn peek_second(&self) -> &Tok {
        self.tokens
            .get(self.at.saturating_add(1))
            .map_or(&Tok::End, |token| &token.tok)
    }

    fn bump(&mut self) -> Token {
        let token = self.peek().clone();
        if token.tok != Tok::End {
            self.at = self.at.saturating_add(1);
        }
        token
    }

    fn error(&self, expected: &str) -> QueryError {
        let token = self.peek();
        QueryError {
            column: token.column,
            detail: text::EXPECTED
                .replace("{expected}", expected)
                .replace("{found}", &describe(&token.tok)),
        }
    }

    fn expect(&mut self, tok: &Tok, expected: &str) -> Result<Token, QueryError> {
        if &self.peek().tok == tok {
            Ok(self.bump())
        } else {
            Err(self.error(expected))
        }
    }

    fn keyword(&self, word: &str) -> bool {
        matches!(&self.peek().tok, Tok::Ident(name) if name == word)
    }

    fn slice(&self, start: usize, end: usize) -> String {
        self.query
            .get(start..end)
            .unwrap_or_default()
            .trim()
            .to_owned()
    }

    // 直前に読んだ字句の終わりのバイトの位置。
    fn last_end(&self) -> usize {
        self.at
            .checked_sub(1)
            .and_then(|index| self.tokens.get(index))
            .map_or(0, |token| token.end)
    }

    fn query(&mut self) -> Result<Query, QueryError> {
        if !self.keyword("function") {
            return Err(self.error("`function`"));
        }
        self.bump();
        if self.peek().tok == Tok::LBracket {
            self.bump();
            loop {
                if self.keyword("effect") {
                    return Err(QueryError {
                        column: self.peek().column,
                        detail: text::EFFECT_VARIABLE.to_owned(),
                    });
                }
                let token = self.peek().clone();
                let Tok::Ident(name) = token.tok else {
                    return Err(self.error("a type variable"));
                };
                if self.variables.contains(&name) {
                    return Err(QueryError {
                        column: token.column,
                        detail: text::DUPLICATE_VARIABLE.replace("{name}", &name),
                    });
                }
                self.bump();
                self.variables.push(name);
                if self.peek().tok == Tok::Comma {
                    self.bump();
                    continue;
                }
                self.expect(&Tok::RBracket, "`,` or `]`")?;
                break;
            }
        }
        let params = self.params(1)?;
        self.expect(&Tok::Arrow, "`->`")?;
        let ret = self.ty(1)?;
        let uses = if self.keyword("uses") {
            self.bump();
            Some(self.effects(1)?)
        } else {
            None
        };
        if self.peek().tok != Tok::End {
            return Err(self.error(text::END));
        }
        Ok(Query {
            variables: std::mem::take(&mut self.variables),
            params,
            ret,
            uses,
        })
    }

    fn depth(&self, depth: u32) -> Result<(), QueryError> {
        if depth > MAX_DEPTH {
            return Err(QueryError {
                column: self.peek().column,
                detail: text::TOO_DEEP.replace("{limit}", &MAX_DEPTH.to_string()),
            });
        }
        Ok(())
    }

    // `(` 引数, ... `)`
    fn params(&mut self, depth: u32) -> Result<Vec<QueryParam>, QueryError> {
        self.expect(&Tok::LParen, "`(`")?;
        let mut params = Vec::new();
        if self.peek().tok == Tok::RParen {
            self.bump();
            return Ok(params);
        }
        loop {
            let name = if let Tok::Ident(name) = &self.peek().tok
                && self.peek_second() == &Tok::Colon
            {
                let name = name.clone();
                self.bump();
                self.bump();
                Some(name)
            } else {
                None
            };
            let ty = self.ty(depth)?;
            params.push(QueryParam { name, ty });
            if self.peek().tok == Tok::Comma {
                self.bump();
                continue;
            }
            self.expect(&Tok::RParen, "`,` or `)`")?;
            return Ok(params);
        }
    }

    fn ty(&mut self, depth: u32) -> Result<QueryType, QueryError> {
        self.depth(depth)?;
        let first = self.peek().clone();
        let kind = match &first.tok {
            Tok::Underscore => {
                self.bump();
                QueryTypeKind::Hole
            }
            Tok::Ident(word) if word == "function" => {
                self.bump();
                let params = self.params(depth.saturating_add(1))?;
                self.expect(&Tok::Arrow, "`->`")?;
                let ret = self.ty(depth.saturating_add(1))?;
                // 入れ子の関数の型のエフェクトは照合に使わないが、構文としては受ける
                if self.keyword("uses") {
                    self.bump();
                    self.effects(depth.saturating_add(1))?;
                }
                QueryTypeKind::Function {
                    params,
                    ret: Box::new(ret),
                }
            }
            Tok::Ident(_) => {
                let path = self.path()?;
                let args = self.type_args(depth)?;
                if self.peek().tok == Tok::LParen {
                    return Err(QueryError {
                        column: self.peek().column,
                        detail: text::VALUE_ARGUMENTS.to_owned(),
                    });
                }
                if let [name] = path.as_slice()
                    && self.variables.contains(name)
                    && !args.is_empty()
                {
                    return Err(QueryError {
                        column: first.column,
                        detail: text::VARIABLE_ARGUMENTS.replace("{name}", name),
                    });
                }
                QueryTypeKind::Named { path, args }
            }
            Tok::Number
            | Tok::Str
            | Tok::LParen
            | Tok::RParen
            | Tok::LBracket
            | Tok::RBracket
            | Tok::Comma
            | Tok::Colon
            | Tok::Dot
            | Tok::Arrow
            | Tok::Predicate
            | Tok::End => return Err(self.error("a type")),
        };
        let end = self.last_end();
        // 篩の述語は読み飛ばす（照合に使わない）
        while self.peek().tok == Tok::Predicate {
            self.bump();
        }
        Ok(QueryType {
            text: self.slice(first.start, end),
            column: first.column,
            kind,
        })
    }

    fn path(&mut self) -> Result<Vec<String>, QueryError> {
        let mut path = Vec::new();
        loop {
            let token = self.peek().clone();
            let Tok::Ident(name) = token.tok else {
                return Err(self.error("a name"));
            };
            self.bump();
            path.push(name);
            if self.peek().tok == Tok::Dot {
                self.bump();
                continue;
            }
            return Ok(path);
        }
    }

    // `[` 型か範囲の文字列, ... `]`。範囲の文字列は読み飛ばす。
    fn type_args(&mut self, depth: u32) -> Result<Vec<QueryType>, QueryError> {
        let mut args = Vec::new();
        if self.peek().tok != Tok::LBracket {
            return Ok(args);
        }
        self.bump();
        loop {
            if self.peek().tok == Tok::Str {
                self.bump();
            } else {
                args.push(self.ty(depth.saturating_add(1))?);
            }
            if self.peek().tok == Tok::Comma {
                self.bump();
                continue;
            }
            self.expect(&Tok::RBracket, "`,` or `]`")?;
            return Ok(args);
        }
    }

    fn effects(&mut self, depth: u32) -> Result<Vec<QueryEffect>, QueryError> {
        let mut effects = Vec::new();
        loop {
            let first = self.peek().clone();
            let path = self.path().map_err(|_| self.error("an effect"))?;
            let args = self.type_args(depth)?;
            let end = self.last_end();
            effects.push(QueryEffect {
                path,
                args,
                text: self.slice(first.start, end),
                column: first.column,
            });
            if self.peek().tok == Tok::Comma {
                self.bump();
                continue;
            }
            return Ok(effects);
        }
    }
}

static END_TOKEN: Token = Token {
    tok: Tok::End,
    column: 1,
    start: 0,
    end: 0,
};

/// 問い合わせを読む。
pub fn parse_query(query: &str) -> Result<Query, QueryError> {
    let tokens = lex(query)?;
    Parser {
        query,
        tokens,
        at: 0,
        variables: Vec::new(),
    }
    .query()
}

/// 宣言の型の構成子を、プログラムによらず一つに数える鍵。
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum TypeKey {
    Builtin(BuiltinTypeId),
    Decl(DeclKey),
}

/// エフェクトの名前を、プログラムによらず一つに数える鍵。
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum EffectKey {
    Builtin(BuiltinEffectId),
    Decl(DeclKey),
}

/// 名前を引いた問い合わせの型。`text` は表示に使う字面。
#[derive(Clone, PartialEq, Debug)]
enum Resolved {
    Hole,
    Variable(u32),
    Con {
        key: TypeKey,
        /// 型の構成子の字面（型の変数に型の構成子を当てたときの表示）
        head: String,
        args: Vec<ResolvedType>,
    },
    Function {
        params: Vec<(Option<String>, ResolvedType)>,
        ret: Box<ResolvedType>,
    },
}

#[derive(Clone, PartialEq, Debug)]
struct ResolvedType {
    text: String,
    ty: Resolved,
}

/// 名前を引いた問い合わせ。
#[derive(Debug)]
pub struct ResolvedQuery {
    params: Vec<(Option<String>, ResolvedType)>,
    ret: ResolvedType,
    uses: Option<(BTreeSet<EffectKey>, Vec<ResolvedType>)>,
}

/// 問い合わせの名前を引けなかったとき。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NameError {
    /// 型かエフェクトの名前が見つからない。`written` は書いた名前、`column` はその列
    NotFound {
        written: String,
        column: u32,
        effect: bool,
    },
    /// 名前が複数の宣言に当たる
    Ambiguous {
        written: String,
        column: u32,
        candidates: Vec<Candidate>,
    },
}

// 誤りの有無によらず、モジュールの表・名前解決の出力・型検査の出力を引く。
fn tables(snapshot: &Snapshot) -> Option<(&ModuleTable, &ResolveOutput, &TypeckOutput)> {
    if let Some(program) = &snapshot.result.program {
        return Some((&program.modules, &program.resolved, &program.types));
    }
    let partial = snapshot.result.ide.as_ref()?.partial.as_ref()?;
    Some((
        &partial.modules,
        partial.resolved.as_ref()?,
        partial.types.as_ref()?,
    ))
}

/// 型検査まで進んだプログラムがあるか（無ければ宣言の型が無いので探せない）。
pub fn any_typechecked(snapshots: &[Snapshot]) -> bool {
    snapshots.iter().any(|snapshot| tables(snapshot).is_some())
}

/// 宣言の鍵の表。プログラムと束縛の番号ごとに一度だけ作る。
struct Keys<'a> {
    snapshots: &'a [Snapshot],
    cache: BTreeMap<(usize, BindingId), Option<DeclKey>>,
}

impl Keys<'_> {
    fn decl(&mut self, snapshot: usize, id: BindingId) -> Option<DeclKey> {
        let snapshots = self.snapshots;
        self.cache
            .entry((snapshot, id))
            .or_insert_with(|| {
                let candidate = binding_candidate(snapshots, snapshot, id)?;
                declaration_key(snapshots, &candidate)
            })
            .clone()
    }

    fn con(&mut self, snapshot: usize, con: TyCon) -> Option<TypeKey> {
        match con {
            TyCon::Builtin(id) => Some(TypeKey::Builtin(id)),
            TyCon::Adt(id) | TyCon::External(id) => self.decl(snapshot, id).map(TypeKey::Decl),
        }
    }

    fn effect(&mut self, snapshot: usize, name: &EffectName) -> Option<EffectKey> {
        match name {
            EffectName::Builtin(id, _) => Some(EffectKey::Builtin(*id)),
            EffectName::User(id, _) => self.decl(snapshot, *id).map(EffectKey::Decl),
        }
    }
}

/// 名前で当たった型の宣言（全てのプログラムで一つに数えたもの）。
enum TypeDecl {
    Con(TypeKey),
    /// 型の別名: 別名を宣言したプログラムと束縛
    Alias(usize, BindingId),
}

// 書いた名前 `written` に当たる、種類が `wanted` の束縛を全てのプログラムから集める。宣言の鍵で一つに数える。
// `names` はプログラムごとの名前の引き方の表（初めて使うときに作る）。
fn named_bindings(
    snapshots: &[Snapshot],
    names: &mut [Option<TypeNames>],
    written: &[String],
    wanted: impl Fn(BindingKind) -> bool,
) -> BTreeMap<DeclKey, Candidate> {
    let mut found = BTreeMap::new();
    let Some(last) = written.last() else {
        return found;
    };
    for (index, snapshot) in snapshots.iter().enumerate() {
        let Some((modules, resolved, _)) = tables(snapshot) else {
            continue;
        };
        let Some(slot) = names.get_mut(index) else {
            continue;
        };
        let names = slot.get_or_insert_with(|| TypeNames::new(modules, resolved));
        for (id, binding) in resolved.bindings.iter() {
            // 書ける名前の最後の段は、どの形でも束縛の名前である
            if &binding.name != last || !wanted(binding.kind) || !names.names(id, written) {
                continue;
            }
            let Some(candidate) = binding_candidate(snapshots, index, id) else {
                continue;
            };
            let Some(key) = declaration_key(snapshots, &candidate) else {
                continue;
            };
            found.entry(key).or_insert(candidate);
        }
    }
    found
}

fn is_type_binding(kind: BindingKind) -> bool {
    matches!(
        kind,
        BindingKind::Data
            | BindingKind::Record
            | BindingKind::BuiltinType(_)
            | BindingKind::Alias
            | BindingKind::ExternalType
    )
}

fn is_effect_binding(kind: BindingKind) -> bool {
    matches!(kind, BindingKind::Effect | BindingKind::BuiltinEffect(_))
}

struct Resolver<'a> {
    snapshots: &'a [Snapshot],
    keys: Keys<'a>,
    variables: &'a [String],
    names: Vec<Option<TypeNames>>,
}

impl Resolver<'_> {
    fn one(&mut self, path: &[String], column: u32, effect: bool) -> Result<Candidate, NameError> {
        let wanted = if effect {
            is_effect_binding
        } else {
            is_type_binding
        };
        let mut found = named_bindings(self.snapshots, &mut self.names, path, wanted);
        let written = path.join(".");
        if found.len() > 1 {
            return Err(NameError::Ambiguous {
                written,
                column,
                candidates: found.into_values().collect(),
            });
        }
        found
            .pop_first()
            .map(|(_, candidate)| candidate)
            .ok_or(NameError::NotFound {
                written,
                column,
                effect,
            })
    }

    fn ty(&mut self, ty: &QueryType) -> Result<ResolvedType, NameError> {
        let resolved = match &ty.kind {
            QueryTypeKind::Hole => Resolved::Hole,
            QueryTypeKind::Function { params, ret } => Resolved::Function {
                params: self.params(params)?,
                ret: Box::new(self.ty(ret)?),
            },
            QueryTypeKind::Named { path, args } => {
                if let [name] = path.as_slice()
                    && let Some(index) = self.variables.iter().position(|v| v == name)
                {
                    Resolved::Variable(u32::try_from(index).unwrap_or(u32::MAX))
                } else {
                    let args = args
                        .iter()
                        .map(|arg| self.ty(arg))
                        .collect::<Result<Vec<_>, _>>()?;
                    let candidate = self.one(path, ty.column, false)?;
                    match self.declaration(&candidate) {
                        Some(TypeDecl::Con(key)) => Resolved::Con {
                            key,
                            head: path.join("."),
                            args,
                        },
                        Some(TypeDecl::Alias(snapshot, id)) => {
                            return Ok(self.expand_alias(snapshot, id, &args, &ty.text));
                        }
                        None => {
                            return Err(NameError::NotFound {
                                written: path.join("."),
                                column: ty.column,
                                effect: false,
                            });
                        }
                    }
                }
            }
        };
        Ok(ResolvedType {
            text: ty.text.clone(),
            ty: resolved,
        })
    }

    fn params(
        &mut self,
        params: &[QueryParam],
    ) -> Result<Vec<(Option<String>, ResolvedType)>, NameError> {
        params
            .iter()
            .map(|param| Ok((param.name.clone(), self.ty(&param.ty)?)))
            .collect()
    }

    fn declaration(&mut self, candidate: &Candidate) -> Option<TypeDecl> {
        let snapshot = self.snapshots.get(candidate.snapshot)?;
        let (_, resolved, _) = tables(snapshot)?;
        let binding = resolved.bindings.get(candidate.binding)?;
        match binding.kind {
            BindingKind::BuiltinType(id) => Some(TypeDecl::Con(TypeKey::Builtin(id))),
            BindingKind::Alias => Some(TypeDecl::Alias(candidate.snapshot, candidate.binding)),
            BindingKind::Data | BindingKind::Record | BindingKind::ExternalType => self
                .keys
                .decl(candidate.snapshot, candidate.binding)
                .map(|key| TypeDecl::Con(TypeKey::Decl(key))),
            BindingKind::Fn
            | BindingKind::BuiltinFn(_)
            | BindingKind::ImplFn { .. }
            | BindingKind::Const
            | BindingKind::Field { .. }
            | BindingKind::Ctor { .. }
            | BindingKind::Tester { .. }
            | BindingKind::Trait
            | BindingKind::Method { .. }
            | BindingKind::Effect
            | BindingKind::BuiltinEffect(_)
            | BindingKind::Op { .. }
            | BindingKind::Module(_)
            | BindingKind::NamespaceRoot
            | BindingKind::TypeParam { .. }
            | BindingKind::EffectVar { .. }
            | BindingKind::RangeParam { .. }
            | BindingKind::Local(_)
            | BindingKind::RefinementBinder => None,
        }
    }

    // 型の別名を、書いた型引数で展開する。別名の展開した型は型検査が残したものを使う（別名の右辺の別名も
    // 展開してある）。展開した型の中の字面は、別名を使った字面 `text` で示す。
    fn expand_alias(
        &mut self,
        snapshot: usize,
        id: BindingId,
        args: &[ResolvedType],
        text: &str,
    ) -> ResolvedType {
        let body = self
            .snapshots
            .get(snapshot)
            .and_then(tables)
            .and_then(|(_, _, types)| {
                types
                    .alias_declarations
                    .get(id)
                    .map(|declaration| &declaration.body)
                    .or_else(|| types.alias_types.get(id))
            })
            .cloned();
        match body {
            Some(body) => self.convert_ty(snapshot, &body, args, text, 0),
            // 型検査が展開できなかった別名（誤りのある別名）は、どの型とも合わない構成子にする
            None => ResolvedType {
                text: text.to_owned(),
                ty: Resolved::Con {
                    key: TypeKey::Decl(DeclKey::Table {
                        module: String::new(),
                        name: text.to_owned(),
                        kind: "alias",
                    }),
                    head: text.to_owned(),
                    args: Vec::new(),
                },
            },
        }
    }

    // 別名の展開した型を問い合わせの型にする。別名の型引数 `Ty::Param(i)` は `args[i]` に置き換える。
    // 型検査の型の大きさの上限があるので深さは有限だが、念のため問い合わせと同じ上限で止める。
    fn convert_ty(
        &mut self,
        snapshot: usize,
        ty: &Ty,
        args: &[ResolvedType],
        text: &str,
        depth: u32,
    ) -> ResolvedType {
        let opaque = || ResolvedType {
            text: text.to_owned(),
            ty: Resolved::Con {
                key: TypeKey::Decl(DeclKey::Table {
                    module: String::new(),
                    name: text.to_owned(),
                    kind: "unknown",
                }),
                head: text.to_owned(),
                args: Vec::new(),
            },
        };
        if depth > MAX_DEPTH {
            return opaque();
        }
        let next = depth.saturating_add(1);
        match ty {
            Ty::Refined(refined) => self.convert_ty(snapshot, refined.base(), args, text, next),
            Ty::Param(index) => usize::try_from(*index)
                .ok()
                .and_then(|index| args.get(index))
                .cloned()
                .unwrap_or_else(opaque),
            Ty::Con(con, inner, _) => {
                let Some(key) = self.keys.con(snapshot, *con) else {
                    return opaque();
                };
                let inner = inner
                    .iter()
                    .map(|arg| self.convert_ty(snapshot, arg, args, text, next))
                    .collect();
                ResolvedType {
                    text: text.to_owned(),
                    ty: Resolved::Con {
                        key,
                        head: text.to_owned(),
                        args: inner,
                    },
                }
            }
            Ty::Fn(function) => {
                let params = function
                    .param_names
                    .iter()
                    .zip(&function.params)
                    .map(|(name, param)| {
                        (
                            Some(name.clone()),
                            self.convert_ty(snapshot, param, args, text, next),
                        )
                    })
                    .collect();
                let ret = self.convert_ty(snapshot, &function.ret, args, text, next);
                ResolvedType {
                    text: text.to_owned(),
                    ty: Resolved::Function {
                        params,
                        ret: Box::new(ret),
                    },
                }
            }
            // 型構成子の型引数を取る別名と剛な型は、問い合わせでは比べない
            Ty::App(..) | Ty::Rigid { .. } => opaque(),
        }
    }

    fn effects(
        &mut self,
        effects: &[QueryEffect],
    ) -> Result<(BTreeSet<EffectKey>, Vec<ResolvedType>), NameError> {
        let mut names = BTreeSet::new();
        let mut failures = Vec::new();
        for effect in effects {
            let candidate = self.one(&effect.path, effect.column, true)?;
            let snapshot = self
                .snapshots
                .get(candidate.snapshot)
                .and_then(tables)
                .ok_or_else(|| NameError::NotFound {
                    written: effect.text.clone(),
                    column: effect.column,
                    effect: true,
                })?;
            let (modules, resolved, _) = snapshot;
            if resolved.stdlib("Benitoite.Failure.Fail") == Some(candidate.binding) {
                for arg in &effect.args {
                    failures.push(self.ty(arg)?);
                }
                continue;
            }
            let key = match effect_name(modules, resolved, candidate.binding) {
                Some(EffectName::Builtin(id, _)) => Some(EffectKey::Builtin(id)),
                Some(EffectName::User(id, _)) => {
                    self.keys.decl(candidate.snapshot, id).map(EffectKey::Decl)
                }
                None => None,
            };
            let Some(key) = key else {
                return Err(NameError::NotFound {
                    written: effect.text.clone(),
                    column: effect.column,
                    effect: true,
                });
            };
            names.insert(key);
        }
        Ok((names, failures))
    }
}

// エフェクトの束縛のエフェクトの名前（型検査の `effect_name` と同じ決まり）。標準ライブラリのソースで
// 宣言した組み込みのエフェクトは組み込みの番号にする。
fn effect_name(
    modules: &ModuleTable,
    resolved: &ResolveOutput,
    id: BindingId,
) -> Option<EffectName> {
    let binding = resolved.bindings.get(id)?;
    if let BindingKind::BuiltinEffect(effect) = binding.kind {
        return Some(EffectName::Builtin(
            effect,
            crate::types::builtin::RangeIndex::TOP,
        ));
    }
    let module = modules.get(binding.module)?;
    if matches!(module.kind, ModuleKind::Prelude | ModuleKind::Stdlib) {
        let path: Vec<&str> = module.name.0.iter().skip(1).map(String::as_str).collect();
        if let Some(effect) = find_builtin_effect(&path, &binding.name) {
            return Some(EffectName::Builtin(
                effect,
                crate::types::builtin::RangeIndex::TOP,
            ));
        }
    }
    Some(EffectName::User(id, crate::types::builtin::RangeIndex::TOP))
}

/// 問い合わせの名前を引く。型の名前は型の宣言（別名を含む）、エフェクトの名前はエフェクトの宣言だけから引く。
pub fn resolve_query(snapshots: &[Snapshot], query: &Query) -> Result<ResolvedQuery, NameError> {
    let mut resolver = Resolver {
        snapshots,
        keys: Keys {
            snapshots,
            cache: BTreeMap::new(),
        },
        variables: &query.variables,
        names: snapshots.iter().map(|_| None).collect(),
    };
    let params = resolver.params(&query.params)?;
    let ret = resolver.ty(&query.ret)?;
    let uses = match &query.uses {
        Some(effects) => Some(resolver.effects(effects)?),
        None => None,
    };
    Ok(ResolvedQuery { params, ret, uses })
}

/// 探す範囲（`--scope`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
    /// ワークスペースのファイルの宣言だけ
    Workspace,
    /// ワークスペース、依存のパッケージの公開の宣言、標準ライブラリの公開の宣言
    All,
}

/// 合い方の種類。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum MatchKind {
    Exact,
    Instantiated,
}

impl MatchKind {
    pub fn as_str(self) -> &'static str {
        match self {
            MatchKind::Exact => "exact",
            MatchKind::Instantiated => "instantiated",
        }
    }
}

/// 代入一つ。`variable` は候補の型の変数の名前か `_`、`ty` は当てた型の表示。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Substitution {
    pub variable: String,
    pub ty: String,
}

/// 候補一つの合い方。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Found {
    pub candidate: Candidate,
    pub kind: MatchKind,
    pub reordered: bool,
    pub substitution: Vec<Substitution>,
    /// 問い合わせに書いた引数の名前のうち、当てた候補の引数の名前と同じものの数
    pub names: u32,
    pub score: u64,
}

/// 型の変数に当てたもの。
#[derive(Clone, Debug)]
enum Bound<'q> {
    Ty(&'q ResolvedType),
    /// 型構成子を表す型の変数に当てた型の構成子
    Head(TypeKey, &'q str),
}

#[derive(Clone, Default)]
struct State<'q, 'c> {
    bound: BTreeMap<u32, Bound<'q>>,
    /// 穴に合った候補の型
    holes: Vec<&'c Ty>,
    names: u32,
}

struct Matcher<'k, 'a> {
    keys: &'k mut Keys<'a>,
    snapshot: usize,
}

// 篩を外した型。
fn base(ty: &Ty) -> &Ty {
    let mut current = ty;
    while let Ty::Refined(refined) = current {
        current = refined.base();
    }
    current
}

// 二つの問い合わせの型が同じか（穴はどの型とも同じ）。
fn same(a: &ResolvedType, b: &ResolvedType) -> bool {
    match (&a.ty, &b.ty) {
        (Resolved::Hole, _) | (_, Resolved::Hole) => true,
        (Resolved::Variable(x), Resolved::Variable(y)) => x == y,
        (
            Resolved::Con {
                key: k1, args: a1, ..
            },
            Resolved::Con {
                key: k2, args: a2, ..
            },
        ) => k1 == k2 && a1.len() == a2.len() && a1.iter().zip(a2).all(|(x, y)| same(x, y)),
        (
            Resolved::Function {
                params: p1,
                ret: r1,
            },
            Resolved::Function {
                params: p2,
                ret: r2,
            },
        ) => {
            p1.len() == p2.len()
                && p1.iter().zip(p2).all(|((_, x), (_, y))| same(x, y))
                && same(r1, r2)
        }
        (Resolved::Variable(_) | Resolved::Con { .. } | Resolved::Function { .. }, _) => false,
    }
}

impl Matcher<'_, '_> {
    // 候補の型 `c` に問い合わせの型 `q` を合わせる。再帰は `q` の深さで止まる。
    fn unify<'q, 'c>(&mut self, c: &'c Ty, q: &'q ResolvedType, state: &mut State<'q, 'c>) -> bool {
        let c = base(c);
        if matches!(q.ty, Resolved::Hole) {
            state.holes.push(c);
            return true;
        }
        match c {
            Ty::Param(index) => match state.bound.get(index) {
                Some(Bound::Ty(bound)) => same(bound, q),
                Some(Bound::Head(..)) => false,
                None => {
                    state.bound.insert(*index, Bound::Ty(q));
                    true
                }
            },
            Ty::App(index, cargs) => {
                let Resolved::Con { key, head, args } = &q.ty else {
                    return false;
                };
                if args.len() != cargs.len() {
                    return false;
                }
                match state.bound.get(index) {
                    Some(Bound::Head(bound, _)) if bound == key => {}
                    Some(Bound::Head(..) | Bound::Ty(_)) => return false,
                    None => {
                        state
                            .bound
                            .insert(*index, Bound::Head(key.clone(), head.as_str()));
                    }
                }
                cargs.iter().zip(args).all(|(c, q)| self.unify(c, q, state))
            }
            Ty::Con(con, cargs, _) => {
                let Resolved::Con { key, args, .. } = &q.ty else {
                    return false;
                };
                if args.len() != cargs.len()
                    || self.keys.con(self.snapshot, *con).as_ref() != Some(key)
                {
                    return false;
                }
                cargs.iter().zip(args).all(|(c, q)| self.unify(c, q, state))
            }
            Ty::Fn(function) => {
                let Resolved::Function { params, ret } = &q.ty else {
                    return false;
                };
                if params.len() != function.params.len() {
                    return false;
                }
                for ((name, q), (cname, c)) in params
                    .iter()
                    .zip(function.param_names.iter().zip(&function.params))
                {
                    if name.as_ref() == Some(cname) {
                        state.names = state.names.saturating_add(1);
                    }
                    if !self.unify(c, q, state) {
                        return false;
                    }
                }
                self.unify(&function.ret, ret, state)
            }
            Ty::Rigid { .. } | Ty::Refined(_) => false,
        }
    }

    // 候補の宣言の型に問い合わせを合わせ、一番よい合い方を返す。
    fn best<'q, 'c>(
        &mut self,
        scheme: &'c Scheme,
        query: &'q ResolvedQuery,
        pure: bool,
    ) -> Option<(State<'q, 'c>, bool)> {
        if scheme.params.len() != query.params.len() {
            return None;
        }
        if pure && (!scheme.effects.names.is_empty() || !scheme.effects.failures.is_empty()) {
            return None;
        }
        let count = scheme.params.len();
        let orders: Vec<Vec<usize>> = if count <= MAX_PERMUTED {
            permutations(count)
        } else {
            vec![(0..count).collect()]
        };
        let mut best: Option<(State<'q, 'c>, bool, (MatchKind, bool, u32))> = None;
        for order in orders {
            let mut state = State::default();
            let mut ok = true;
            for ((name, q), index) in query.params.iter().zip(&order) {
                let (Some(c), Some(cname)) =
                    (scheme.params.get(*index), scheme.param_names.get(*index))
                else {
                    ok = false;
                    break;
                };
                if name.as_ref() == Some(cname) {
                    state.names = state.names.saturating_add(1);
                }
                if !self.unify(c, q, &mut state) {
                    ok = false;
                    break;
                }
            }
            if !ok || !self.unify(&scheme.ret, &query.ret, &mut state) {
                continue;
            }
            if let Some((names, failures)) = &query.uses
                && !self.effects_fit(scheme, names, failures, &mut state)
            {
                continue;
            }
            let reordered = order.iter().enumerate().any(|(at, index)| at != *index);
            let rank = (kind_of(&state), reordered, state.names);
            let better = best.as_ref().is_none_or(|(_, _, current)| {
                (rank.0, rank.1, std::cmp::Reverse(rank.2))
                    < (current.0, current.1, std::cmp::Reverse(current.2))
            });
            if better {
                best = Some((state, reordered, rank));
            }
        }
        best.map(|(state, reordered, _)| (state, reordered))
    }

    // 候補のエフェクトが、問い合わせの `uses` に収まるか。候補のエフェクトの変数は空にできるので合う。
    fn effects_fit<'q, 'c>(
        &mut self,
        scheme: &'c Scheme,
        names: &BTreeSet<EffectKey>,
        failures: &'q [ResolvedType],
        state: &mut State<'q, 'c>,
    ) -> bool {
        for name in &scheme.effects.names {
            if !self
                .keys
                .effect(self.snapshot, name)
                .is_some_and(|key| names.contains(&key))
            {
                return false;
            }
        }
        for failure in &scheme.effects.failures {
            let mut fitted = false;
            for q in failures {
                let mut trial = state.clone();
                if self.unify(failure, q, &mut trial) {
                    *state = trial;
                    fitted = true;
                    break;
                }
            }
            if !fitted {
                return false;
            }
        }
        true
    }
}

// 候補の型の変数の全てに、問い合わせの型の変数を一対一に当てたときだけ `exact`。
fn kind_of(state: &State<'_, '_>) -> MatchKind {
    let mut seen = BTreeSet::new();
    for bound in state.bound.values() {
        match bound {
            Bound::Ty(ResolvedType {
                ty: Resolved::Variable(index),
                ..
            }) if seen.insert(*index) => {}
            Bound::Ty(_) | Bound::Head(..) => return MatchKind::Instantiated,
        }
    }
    MatchKind::Exact
}

// 0..count の全ての並べ替え。書いた順（恒等の並び）を最初にする。
fn permutations(count: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut current: Vec<usize> = (0..count).collect();
    let mut stack = vec![0usize; count];
    out.push(current.clone());
    let mut index = 0usize;
    // Heap の方法（再帰を使わない形）
    while index < count {
        let Some(&counter) = stack.get(index) else {
            break;
        };
        if counter < index {
            if index.is_multiple_of(2) {
                current.swap(0, index);
            } else {
                current.swap(counter, index);
            }
            out.push(current.clone());
            if let Some(slot) = stack.get_mut(index) {
                *slot = counter.saturating_add(1);
            }
            index = 0;
        } else {
            if let Some(slot) = stack.get_mut(index) {
                *slot = 0;
            }
            index = index.saturating_add(1);
        }
    }
    out
}

// 探す対象の束縛の種類か（設計の問い 4 の規則 9）。
fn searched(kind: BindingKind) -> bool {
    matches!(
        kind,
        BindingKind::Fn
            | BindingKind::BuiltinFn(_)
            | BindingKind::Method { .. }
            | BindingKind::Op { .. }
            | BindingKind::Ctor { .. }
    )
}

/// 問い合わせに合う候補を、順位の順に返す。
pub fn search(
    snapshots: &[Snapshot],
    query: &ResolvedQuery,
    scope: Scope,
    pure: bool,
) -> Vec<Found> {
    let entries: Vec<&str> = snapshots
        .iter()
        .filter_map(|snapshot| snapshot.entry.as_deref())
        .collect();
    let mut keys = Keys {
        snapshots,
        cache: BTreeMap::new(),
    };
    // 宣言ごとに、そのファイルについて答えに使うプログラムの束縛を選ぶ
    let mut chosen: BTreeMap<DeclKey, Candidate> = BTreeMap::new();
    for (index, snapshot) in snapshots.iter().enumerate() {
        let Some((modules, resolved, types)) = tables(snapshot) else {
            continue;
        };
        for (id, binding) in resolved.bindings.iter() {
            if !searched(binding.kind) || types.decl_types.get(id).is_none() {
                continue;
            }
            let Some(module) = modules.get(binding.module) else {
                continue;
            };
            let workspace = match module.kind {
                ModuleKind::Entry | ModuleKind::User => true,
                ModuleKind::Prelude | ModuleKind::Stdlib | ModuleKind::Package => false,
                ModuleKind::Config | ModuleKind::PackageConfig => continue,
            };
            if !workspace && (scope == Scope::Workspace || !binding.public || binding.package) {
                continue;
            }
            let Some(candidate) = binding_candidate(snapshots, index, id) else {
                continue;
            };
            let Some(place) = keys.decl(index, id) else {
                continue;
            };
            let module_file = !entries.contains(&candidate.key.as_str());
            let preferred = program_for_file(snapshots, &candidate.key, module_file)
                .is_some_and(|program| std::ptr::eq(program, snapshot));
            if preferred || !chosen.contains_key(&place) {
                chosen.insert(place, candidate);
            }
        }
    }
    let mut found = Vec::new();
    for candidate in chosen.into_values() {
        let Some((_, resolved, types)) = snapshots.get(candidate.snapshot).and_then(tables) else {
            continue;
        };
        let Some(scheme) = types.decl_types.get(candidate.binding) else {
            continue;
        };
        let mut matcher = Matcher {
            keys: &mut keys,
            snapshot: candidate.snapshot,
        };
        let Some((state, reordered)) = matcher.best(scheme, query, pure) else {
            continue;
        };
        let kind = kind_of(&state);
        let names = TyNames {
            bindings: &resolved.bindings,
            adts: &types.adts,
            effects: &types.effects,
            type_params: &scheme
                .type_params
                .iter()
                .map(|param| param.name.clone())
                .collect::<Vec<_>>(),
            effect_params: &scheme.effect_params,
            range_params: &[],
            clause_ranges: &[],
        };
        // 型の変数への代入は `instantiated` のときだけ示す（`exact` は名前の付け替えだけである）
        let mut substitution: Vec<Substitution> = state
            .bound
            .iter()
            .filter(|_| kind == MatchKind::Instantiated)
            .map(|(index, bound)| Substitution {
                variable: usize::try_from(*index)
                    .ok()
                    .and_then(|index| scheme.type_params.get(index))
                    .map_or_else(|| format!("T{index}"), |param| param.name.clone()),
                ty: match bound {
                    Bound::Ty(ty) => ty.text.clone(),
                    Bound::Head(_, head) => (*head).to_owned(),
                },
            })
            .collect();
        substitution.extend(state.holes.iter().map(|ty| Substitution {
            variable: "_".to_owned(),
            ty: ty.show(&names),
        }));
        let score = score(kind, reordered, state.names);
        found.push(Found {
            candidate,
            kind,
            reordered,
            substitution,
            names: state.names,
            score,
        });
    }
    // 順位の高い順。同じ順位は宣言の鍵の順（並べる前の順）を保つ
    found.sort_by_key(|found| std::cmp::Reverse(found.score));
    found
}

/// 並べた順の数。`exact` が `instantiated` より上、同じ種類では並べ替えていないものが上、その次に引数の
/// 名前の一致の数の多い順。値の意味は約束に含めない（大きいほど上だけを約束する）。
fn score(kind: MatchKind, reordered: bool, names: u32) -> u64 {
    let kind = match kind {
        MatchKind::Exact => 2u64,
        MatchKind::Instantiated => 1,
    };
    let order = if reordered { 0u64 } else { 1 };
    kind.saturating_mul(1 << 40)
        .saturating_add(order.saturating_mul(1 << 32))
        .saturating_add(u64::from(names))
}

#[cfg(test)]
mod tests;
