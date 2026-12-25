//! 実装の中の関数の名前の形（`<型クラス>[<型>].<関数>`）の解決。
//!
//! 型クラスは修飾名の決まりで引き（設計の 1.1 節「位置と名前の指し方」）、`<型>` は `implement` の頭に
//! 書いた型と次のどちらかで合わせる。
//!
//! - 型の構成子の名前だけ（`Show[List].show`）。型引数を持つ実装の型の構成子の名前と合わせる。
//! - 型の全体（`Show[List[T]].show`）。型の変数は名前を問わず一対一に当てる。具体の型を書いたときは、
//!   型の変数を持つ実装を具体化して合わせない。範囲の引数は字面で合わせる。
//!
//! 書いた型は処理系の構文解析器で型の別名の右辺として読む。名前は最後の段の字面で比べる。

use std::collections::BTreeMap;

use crate::base::{FileId, IdGen, SourceKind};
use crate::resolve::{BindingKind, ResolveOutput};
use crate::syntax::ast::{Item, Module, ScopeArgKind, ScopeArgs, TypeExpr};
use crate::syntax::{lexer, newline, parser};

use super::snapshot::Snapshot;
use super::symbols::{Candidate, DeclKey, NameResolution, declaration_key, resolve_name};

/// 書いた型を読むときのファイルの番号。どのプログラムのファイルとも混ぜない。
const QUERY_FILE: FileId = FileId(u32::MAX);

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
    let Some(written) = parse_type(ty) else {
        return NameResolution::NotFound;
    };
    let known = known_type_names(snapshots);
    let mut found: BTreeMap<DeclKey, Candidate> = BTreeMap::new();
    for (index, snapshot) in snapshots.iter().enumerate() {
        let Some((asts, resolved)) = tables(snapshot) else {
            continue;
        };
        let keys: BTreeMap<FileId, &str> = snapshot
            .files
            .iter()
            .map(|(key, file)| (*file, key.as_str()))
            .collect();
        for module in asts {
            let Some(key) = keys.get(&module.file) else {
                continue;
            };
            for decl in &module.decls {
                let Item::Impl(implementation) = &decl.item else {
                    continue;
                };
                // 型クラスは宣言の鍵で比べる（プログラムごとに番号が違う）
                let same_class = resolved
                    .refs
                    .get(implementation.class.id)
                    .is_some_and(|id| {
                        let candidate = Candidate {
                            snapshot: index,
                            binding: *id,
                            key: module_key(snapshot, resolved, *id),
                            span: resolved.bindings.get(*id).and_then(|b| b.span),
                            derived_from: None,
                        };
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
                if !target_matches(&written, &implementation.target, &params, &known) {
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
                    found.entry(place).or_insert(Candidate {
                        snapshot: index,
                        binding,
                        key: (*key).to_owned(),
                        span: Some(span),
                        derived_from: None,
                    });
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

// 束縛を宣言したモジュールのファイルの鍵。読んだファイルに無ければ空にする（宣言の鍵が合わなくなる）。
fn module_key(snapshot: &Snapshot, resolved: &ResolveOutput, id: crate::base::BindingId) -> String {
    let Some(binding) = resolved.bindings.get(id) else {
        return String::new();
    };
    snapshot
        .files
        .iter()
        .find(|(_, file)| **file == binding.module.file())
        .map(|(key, _)| key.clone())
        .unwrap_or_default()
}

// 書いた型を、型の別名の右辺として読む。構文の誤りがあれば `None`。
fn parse_type(ty: &str) -> Option<TypeExpr> {
    let text = format!("type Target = {ty}\n");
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
        (Some(Item::Alias(alias)), None) => Some(alias.ty),
        _ => None,
    }
}

// 型として宣言された名前（具体の型を書いたか、型の変数を書いたかを分ける）。
fn known_type_names(snapshots: &[Snapshot]) -> std::collections::BTreeSet<String> {
    let mut names = std::collections::BTreeSet::new();
    for snapshot in snapshots {
        let Some((_, resolved)) = tables(snapshot) else {
            continue;
        };
        for (_, binding) in resolved.bindings.iter() {
            if is_type(binding.kind) {
                names.insert(binding.name.clone());
            }
        }
    }
    names
}

fn is_type(kind: BindingKind) -> bool {
    match kind {
        BindingKind::Data
        | BindingKind::Record
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::BuiltinType(_) => true,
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
        | BindingKind::RefinementBinder => false,
    }
}

// 誤りの有無によらず、AST と名前解決の出力を引く。止まった段の AST は展開の前のものである。
fn tables(snapshot: &Snapshot) -> Option<(&[Module], &ResolveOutput)> {
    if let Some(program) = &snapshot.result.program {
        return Some((&program.asts, &program.resolved));
    }
    let partial = snapshot.result.ide.as_ref()?.partial.as_ref()?;
    Some((&partial.asts, partial.resolved.as_ref()?))
}

/// 書いた型 `written` が実装の型 `target` に当たるか。`params` は実装の型の変数の名前。
fn target_matches(
    written: &TypeExpr,
    target: &TypeExpr,
    params: &[&str],
    known: &std::collections::BTreeSet<String>,
) -> bool {
    // 型の構成子の名前だけを書いたとき: 型引数を持つ実装の型の構成子の名前と合わせる
    if let (TypeExpr::Named(written), TypeExpr::Named(target)) = (unparen(written), unparen(target))
        && written.args.is_empty()
        && written.value_args.is_none()
        && written.scope.is_none()
        && (!target.args.is_empty() || target.value_args.is_some() || target.scope.is_some())
    {
        return last(&written.path) == last(&target.path);
    }
    let mut matcher = Matcher {
        params,
        known,
        forward: BTreeMap::new(),
        backward: BTreeMap::new(),
    };
    matcher.same(written, target)
}

fn unparen(ty: &TypeExpr) -> &TypeExpr {
    let mut current = ty;
    while let TypeExpr::Paren(paren) = current {
        current = &paren.inner;
    }
    current
}

fn last(path: &[crate::syntax::ast::Name]) -> Option<&str> {
    path.last().map(|name| name.text.as_str())
}

/// 型の変数の一対一の対応を持ちながら、二つの型の形を比べる。
struct Matcher<'a> {
    params: &'a [&'a str],
    known: &'a std::collections::BTreeSet<String>,
    /// 書いた型の変数 → 実装の型の変数
    forward: BTreeMap<String, String>,
    /// 実装の型の変数 → 書いた型の変数
    backward: BTreeMap<String, String>,
}

impl Matcher<'_> {
    fn same(&mut self, written: &TypeExpr, target: &TypeExpr) -> bool {
        match (unparen(written), unparen(target)) {
            (TypeExpr::Named(written), TypeExpr::Named(target)) => {
                let target_var = match target.path.as_slice() {
                    [name]
                        if target.args.is_empty() && self.params.contains(&name.text.as_str()) =>
                    {
                        Some(name.text.clone())
                    }
                    _ => None,
                };
                if let Some(target_var) = target_var {
                    // 具体の型を書いたときは、型の変数を持つ実装を具体化して合わせない
                    let [name] = written.path.as_slice() else {
                        return false;
                    };
                    if !written.args.is_empty() || self.known.contains(&name.text) {
                        return false;
                    }
                    return self.bind(&name.text, &target_var);
                }
                last(&written.path) == last(&target.path)
                    && written.args.len() == target.args.len()
                    && written.value_args.is_none() == target.value_args.is_none()
                    && same_scope(written.scope.as_deref(), target.scope.as_deref())
                    && written
                        .args
                        .iter()
                        .zip(&target.args)
                        .all(|(w, t)| self.same(w, t))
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
            }
            (TypeExpr::Refined(written), TypeExpr::Refined(target)) => {
                self.same(&written.base, &target.base)
            }
            _ => false,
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
