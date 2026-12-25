//! 実装の中の関数の名前の形（`<型クラス>[<型>].<関数>`）の解決。
//!
//! 型クラスは修飾名の決まりで引き、`<型>` は `implement` の頭に書いた型と次のどちらかで合わせる。
//!
//! - 型の構成子の名前だけ（`Show[List].show`）。型引数を持つ実装の型の構成子と合わせる。
//! - 型の全体（`Show[List[T]].show`）。書いた名前が、その `implement` の型引数の名前と同じなら型の変数
//!   として一対一に当てる。そうでなければ、型の名前として実装の頭の型の束縛と比べる（修飾した名前は
//!   修飾の段まで比べる）。型の変数を持つ実装を、具体の型で具体化して合わせることはしない。範囲の引数と
//!   値の引数は字面で、関数型は引数の名前と型、戻り値の型、エフェクトで合わせる。
//!
//! 書いた型は処理系の構文解析器で型の別名の右辺として読む。

use std::collections::BTreeMap;

use crate::base::{FileId, IdGen, SourceKind};
use crate::modules::ModuleTable;
use crate::resolve::ResolveOutput;
use crate::syntax::ast::{
    Arg, EffectRef, Item, Module, NamedType, ScopeArgKind, ScopeArgs, TypeExpr, UsesList,
};
use crate::syntax::token::TokenKind;
use crate::syntax::{lexer, newline, parser};

use super::snapshot::{Snapshot, program_for_file};
use super::symbols::{
    Candidate, DeclKey, NameResolution, TypeNames, binding_candidate, declaration_key, resolve_name,
};

/// 書いた型を読むときのファイルの番号。どのプログラムのファイルとも混ぜない。
const QUERY_FILE: FileId = FileId(u32::MAX);

/// 書いた型を、型の別名の右辺として読むときの前置き。
const QUERY_PREFIX: &str = "type Target = ";

/// 実装の中の関数の名前の形を、全てのプログラムから引く。型クラスが見つからないか一つに決まらなければ、
/// その結果を返す。書いた型が型として読めなければ `NotFound` とする。
pub fn resolve_impl_function(
    snapshots: &[Snapshot],
    class: &[String],
    ty: &str,
    function: &str,
) -> NameResolution {
    let class = match resolve_name(snapshots, class) {
        NameResolution::Found(class) => class,
        other @ (NameResolution::NotFound | NameResolution::Ambiguous(_)) => return other,
    };
    let Some(class_key) = declaration_key(snapshots, &class) else {
        return NameResolution::NotFound;
    };
    let Some((query, written)) = parse_type(ty) else {
        return NameResolution::NotFound;
    };
    let entries: Vec<&str> = snapshots
        .iter()
        .filter_map(|snapshot| snapshot.entry.as_deref())
        .collect();
    let mut found: BTreeMap<DeclKey, Candidate> = BTreeMap::new();
    for (index, snapshot) in snapshots.iter().enumerate() {
        let Some((modules, asts, resolved)) = tables(snapshot) else {
            continue;
        };
        let keys: BTreeMap<FileId, &str> = snapshot
            .files
            .iter()
            .map(|(key, file)| (*file, key.as_str()))
            .collect();
        let types = TypeNames::new(modules, resolved);
        for module in asts {
            let Some(key) = keys.get(&module.file) else {
                continue;
            };
            let target_text = snapshot.source(key).map(crate::base::Source::text);
            for decl in &module.decls {
                let Item::Impl(implementation) = &decl.item else {
                    continue;
                };
                // 型クラスは宣言の鍵で比べる（プログラムごとに番号が違う）
                let same_class = resolved
                    .refs
                    .get(implementation.class.id)
                    .and_then(|id| binding_candidate(snapshots, index, *id))
                    .is_some_and(|candidate| {
                        declaration_key(snapshots, &candidate).as_ref() == Some(&class_key)
                    });
                if !same_class {
                    continue;
                }
                let params: Vec<&str> = implementation
                    .type_params
                    .iter()
                    .map(|param| param.name.text.as_str())
                    .collect();
                let mut matcher = Matcher {
                    params: &params,
                    types: &types,
                    resolved,
                    written_text: query.as_bytes(),
                    target_text: target_text.unwrap_or_default(),
                    forward: BTreeMap::new(),
                    backward: BTreeMap::new(),
                };
                if !matcher.target_matches(&written, &implementation.target) {
                    continue;
                }
                for method in &implementation.fns {
                    if method.decl.name.text != function {
                        continue;
                    }
                    let Some(binding) = resolved.decls.get(method.decl.id).copied() else {
                        continue;
                    };
                    let span = method.decl.name.span;
                    let place = DeclKey::Node {
                        key: (*key).to_owned(),
                        start: span.start.0,
                    };
                    // 同じ宣言は、そのファイルについて答えに使うプログラムの束縛で一つに数える
                    let module_file = !entries.contains(key);
                    let preferred = program_for_file(snapshots, key, module_file)
                        .is_some_and(|program| std::ptr::eq(program, snapshot));
                    if preferred || !found.contains_key(&place) {
                        found.insert(
                            place,
                            Candidate {
                                snapshot: index,
                                binding,
                                key: (*key).to_owned(),
                                span: Some(span),
                                derived_from: None,
                            },
                        );
                    }
                }
            }
        }
    }
    let mut candidates: Vec<Candidate> = found.into_values().collect();
    match candidates.len() {
        0 => NameResolution::NotFound,
        1 => candidates
            .pop()
            .map_or(NameResolution::NotFound, NameResolution::Found),
        _ => NameResolution::Ambiguous(candidates),
    }
}

// 書いた型を、型の別名の右辺として読む。読んだ本文と型を返す。構文の誤りがあれば `None`。
fn parse_type(ty: &str) -> Option<(String, TypeExpr)> {
    let text = format!("{QUERY_PREFIX}{ty}\n");
    let lexed = lexer::lex(QUERY_FILE, text.as_bytes());
    if !lexed.diagnostics.is_empty() {
        return None;
    }
    let mut ids = IdGen::new();
    let parsed = parser::parse(
        QUERY_FILE,
        SourceKind::User,
        text.as_bytes(),
        newline::resolve_newlines(lexed.tokens),
        lexed.comments,
        lexed.pending,
        &mut ids,
    );
    if !parsed.diagnostics.is_empty() {
        return None;
    }
    let mut decls = parsed.module.decls.into_iter();
    match (decls.next().map(|decl| decl.item), decls.next()) {
        (Some(Item::Alias(alias)), None) => Some((text, alias.ty)),
        _ => None,
    }
}

// 誤りの有無によらず、モジュールの表・AST・名前解決の出力を引く。止まった段の AST は展開の前のものである。
fn tables(snapshot: &Snapshot) -> Option<(&ModuleTable, &[Module], &ResolveOutput)> {
    if let Some(program) = &snapshot.result.program {
        return Some((&program.modules, &program.asts, &program.resolved));
    }
    let partial = snapshot.result.ide.as_ref()?.partial.as_ref()?;
    Some((&partial.modules, &partial.asts, partial.resolved.as_ref()?))
}

fn unparen(ty: &TypeExpr) -> &TypeExpr {
    let mut current = ty;
    while let TypeExpr::Paren(paren) = current {
        current = &paren.inner;
    }
    current
}

fn segments(path: &[crate::syntax::ast::Name]) -> Vec<String> {
    path.iter().map(|name| name.text.clone()).collect()
}

/// 書いた型と実装の頭の型を、型の変数の一対一の対応を持ちながら比べる。
#[derive(Clone)]
struct Matcher<'a> {
    /// 実装の型引数の名前
    params: &'a [&'a str],
    /// 実装のあるプログラムの型の名前の引き方
    types: &'a TypeNames,
    /// 実装のあるプログラムの名前解決の出力（実装の頭の型の名前の束縛を引く）
    resolved: &'a ResolveOutput,
    /// 書いた型を読んだ本文
    written_text: &'a [u8],
    /// 実装のあるファイルの本文
    target_text: &'a [u8],
    /// 書いた型の変数 → 実装の型の変数
    forward: BTreeMap<String, String>,
    /// 実装の型の変数 → 書いた型の変数
    backward: BTreeMap<String, String>,
}

impl Matcher<'_> {
    /// 書いた型 `written` が実装の型 `target` に当たるか。
    fn target_matches(&mut self, written: &TypeExpr, target: &TypeExpr) -> bool {
        // 型の構成子の名前だけを書いたとき: 型引数を持つ実装の型の構成子と合わせる
        if let (TypeExpr::Named(written), TypeExpr::Named(target)) =
            (unparen(written), unparen(target))
            && written.args.is_empty()
            && written.value_args.is_none()
            && written.scope.is_none()
            && (!target.args.is_empty() || target.value_args.is_some() || target.scope.is_some())
        {
            return self.variable(written).is_none() && self.same_constructor(written, target);
        }
        self.same(written, target)
    }

    // 書いた名前が実装の型引数の名前なら、その名前。
    fn variable(&self, ty: &NamedType) -> Option<String> {
        match ty.path.as_slice() {
            [name]
                if ty.args.is_empty()
                    && ty.value_args.is_none()
                    && ty.scope.is_none()
                    && self.params.contains(&name.text.as_str()) =>
            {
                Some(name.text.clone())
            }
            _ => None,
        }
    }

    // 書いた型の名前が、実装の頭の型の名前の束縛を指すか。名前解決が束縛を持たない（誤りで止まった）
    // ときは、名前の字面で比べる。
    fn same_constructor(&self, written: &NamedType, target: &NamedType) -> bool {
        let written = segments(&written.path);
        match self.resolved.refs.get(target.id) {
            Some(binding) => self.types.names(*binding, &written),
            None => written == segments(&target.path),
        }
    }

    fn same(&mut self, written: &TypeExpr, target: &TypeExpr) -> bool {
        match (unparen(written), unparen(target)) {
            (TypeExpr::Named(written), TypeExpr::Named(target)) => {
                match (self.variable(written), self.variable(target)) {
                    (Some(written), Some(target)) => self.bind(&written, &target),
                    // 型の変数を持つ実装を具体化して合わせない。型の変数と具体の型も合わせない
                    (Some(_), None) | (None, Some(_)) => false,
                    (None, None) => {
                        self.same_constructor(written, target)
                            && written.args.len() == target.args.len()
                            && self.same_value_args(
                                written.value_args.as_deref(),
                                target.value_args.as_deref(),
                            )
                            && same_scope(written.scope.as_deref(), target.scope.as_deref())
                            && written
                                .args
                                .iter()
                                .zip(&target.args)
                                .all(|(w, t)| self.same(w, t))
                    }
                }
            }
            (TypeExpr::Fn(written), TypeExpr::Fn(target)) => {
                written.params.len() == target.params.len()
                    && written
                        .param_names
                        .iter()
                        .map(|name| &name.text)
                        .eq(target.param_names.iter().map(|name| &name.text))
                    && written
                        .params
                        .iter()
                        .zip(&target.params)
                        .all(|(w, t)| self.same(w, t))
                    && self.same(&written.ret, &target.ret)
                    && self.same_uses(written.uses.as_ref(), target.uses.as_ref())
            }
            (TypeExpr::Refined(written), TypeExpr::Refined(target)) => {
                self.same(&written.base, &target.base)
            }
            _ => false,
        }
    }

    // 値の引数は字句の並びで比べる（空白と改行の違いを問わない）。
    fn same_value_args(&self, written: Option<&[Arg]>, target: Option<&[Arg]>) -> bool {
        match (written, target) {
            (None, None) => true,
            (Some(written), Some(target)) => {
                written.len() == target.len()
                    && written.iter().zip(target).all(|(w, t)| {
                        let (Some(w), Some(t)) = (arg_span(w), arg_span(t)) else {
                            return false;
                        };
                        let (Some(w), Some(t)) =
                            (tokens(self.written_text, w), tokens(self.target_text, t))
                        else {
                            return false;
                        };
                        w == t
                    })
            }
            (Some(_), None) | (None, Some(_)) => false,
        }
    }

    // エフェクトの並びは、順を問わず一対一に比べる。書かないのと空の並びは同じとする。
    fn same_uses(&mut self, written: Option<&UsesList>, target: Option<&UsesList>) -> bool {
        let written: &[EffectRef] = written.map_or(&[], |uses| uses.effects.as_slice());
        let target: &[EffectRef] = target.map_or(&[], |uses| uses.effects.as_slice());
        if written.len() != target.len() {
            return false;
        }
        let mut used = vec![false; target.len()];
        self.match_effects(written, target, &mut used)
    }

    // 書いたエフェクトを先頭から一つずつ、まだ当てていない実装の側のエフェクトに当て、残りが当たらなければ
    // 別の組を試す。一つの書いた名前が二つのエフェクトに当たりうる（修飾しない `Audit` は、二つの
    // モジュールの `Audit` のどちらも指す）ので、最初に当たった組で決めると、残りが当たらないことがある。
    // 型の変数の対応は組ごとに写しで持ち、全てが当たった組の対応だけを残す。再帰の深さはエフェクトの数で
    // 限られる。
    fn match_effects(
        &mut self,
        written: &[EffectRef],
        target: &[EffectRef],
        used: &mut [bool],
    ) -> bool {
        let Some((effect, rest)) = written.split_first() else {
            return true;
        };
        for (index, candidate) in target.iter().enumerate() {
            if used.get(index).copied().unwrap_or(true) {
                continue;
            }
            let mut trial = self.clone();
            if !trial.same_effect(effect, candidate) {
                continue;
            }
            if let Some(slot) = used.get_mut(index) {
                *slot = true;
            }
            if trial.match_effects(rest, target, used) {
                *self = trial;
                return true;
            }
            if let Some(slot) = used.get_mut(index) {
                *slot = false;
            }
        }
        false
    }

    fn same_effect(&mut self, written: &EffectRef, target: &EffectRef) -> bool {
        let names = segments(&written.path);
        let same_name = match self.resolved.refs.get(target.id) {
            Some(binding) => self.types.names(*binding, &names),
            None => names == segments(&target.path),
        };
        same_name
            && same_scope(written.scope.as_deref(), target.scope.as_deref())
            && match (&written.args, &target.args) {
                (None, None) => true,
                (Some(written), Some(target)) => {
                    written.len() == target.len()
                        && written.iter().zip(target).all(|(w, t)| self.same(w, t))
                }
                (Some(_), None) | (None, Some(_)) => false,
            }
    }

    fn bind(&mut self, written: &str, target: &str) -> bool {
        match (self.forward.get(written), self.backward.get(target)) {
            (Some(known_target), Some(known_written)) => {
                known_target == target && known_written == written
            }
            (None, None) => {
                self.forward.insert(written.to_owned(), target.to_owned());
                self.backward.insert(target.to_owned(), written.to_owned());
                true
            }
            (Some(_), None) | (None, Some(_)) => false,
        }
    }
}

// 引数一つの範囲（ラベルを含む）。
fn arg_span(arg: &Arg) -> Option<crate::base::Span> {
    let value = arg.expr().map(crate::syntax::ast::Expr::span);
    match arg {
        Arg::Named(named) => Some(crate::base::Span {
            file: named.name.span.file,
            start: named.name.span.start,
            end: value.map_or(named.name.span.end, |span| span.end),
        }),
        Arg::Expr(_) | Arg::Placeholder(_) => value,
    }
}

// 本文 `text` の範囲 `span` の字句の綴りの並び。字句に分けられなければ `None`。字句解析は改行ごとに
// 改行の印（`LineBreak`）を、最後に終わりの印（`Eof`）を出すので、どちらも除く（空白と改行の違いを
// 問わない）。
fn tokens(text: &[u8], span: crate::base::Span) -> Option<Vec<String>> {
    let start = usize::try_from(span.start.0).ok()?;
    let end = usize::try_from(span.end.0).ok()?;
    let slice = text.get(start..end)?;
    let lexed = lexer::lex(QUERY_FILE, slice);
    if !lexed.diagnostics.is_empty() {
        return None;
    }
    lexed
        .tokens
        .iter()
        .filter(|token| !matches!(token.kind, TokenKind::LineBreak | TokenKind::Eof))
        .map(|token| {
            let start = usize::try_from(token.span.start.0).ok()?;
            let end = usize::try_from(token.span.end.0).ok()?;
            slice
                .get(start..end)
                .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
        })
        .collect()
}

// 範囲の引数は字面で合わせる（文字列・ポート・名前の綴り）。
fn same_scope(written: Option<&ScopeArgs>, target: Option<&ScopeArgs>) -> bool {
    match (written, target) {
        (None, None) => true,
        (Some(written), Some(target)) => {
            let text = |args: &ScopeArgs| -> Vec<String> {
                args.selected()
                    .iter()
                    .map(|arg| match &arg.kind {
                        ScopeArgKind::String(text) => format!("s:{text}"),
                        ScopeArgKind::Port(host, port) => {
                            format!("p:{host}:{}", port.as_deref().unwrap_or(""))
                        }
                        ScopeArgKind::Name { name, .. } => format!("n:{name}"),
                        ScopeArgKind::Invalid => "?".to_owned(),
                    })
                    .collect()
            };
            text(written) == text(target)
        }
        (Some(_), None) | (None, Some(_)) => false,
    }
}
