//! 名前の形の対象の解決と、宣言の位置の鍵による結果の合わせ方。
//!
//! 入口ごとのプログラムは同じモジュールのファイルを別々に検査するので、同じ宣言が複数のプログラムの
//! 束縛の表に別の番号で載る。宣言は「ファイルの鍵と名前の位置」で一つに数え、答えには、そのファイルに
//! ついて `program_for_file` が選んだプログラムの束縛を使う。
//!
//! 名前の形は次のとおりに引く。
//!
//! - 修飾名: モジュールの名前（根からのパス）と宣言の名前をつないだ完全な名前
//!   （`Lib.Price.total`、`Lib.Shapes.Shape.Circle`）。入口のファイルのモジュールは名前を持たないので、
//!   入口のファイルの宣言は宣言の名前だけ（`Shape.Circle`）で引く。標準ライブラリは処理系の
//!   名前の索引（`Benitoite.List.map`）で引き、`Benitoite.` を省いた字面（`List.map`）も受け付ける。
//!   非公式のモジュールの宣言は、`import` に書く名前（`Benitoite.Unofficial.Failure.raise`）で引く。
//!   prelude でない非公式のモジュールは、`Unofficial` を付けない名前（`Benitoite.Failure.raise`）では
//!   引かない（言語は `import Benitoite.Failure` を断る）。prelude の非公式のモジュール（`Log`）は、
//!   どちらの名前でも引ける。標準ライブラリのモジュールと同じ名前の型は、言語が型の位置で読むのと同じく、
//!   モジュールの名前（`Benitoite.String`）でも引ける。完全な名前に当たるものが無いときだけ、
//!   モジュールの名前を最後の段だけにした字面（`Price.total`、`Failure.raise`、`Console.writeLine`）を探す。
//! - 修飾しない名前: ワークスペースのファイルのトップレベルの宣言だけから探す。構成子・フィールド・
//!   メソッド・操作・判定の関数、局所の束縛、標準ライブラリと依存のパッケージの宣言は探さない。

use std::collections::{BTreeMap, BTreeSet};

use crate::base::{BindingId, FileId, Span};
use crate::modules::{ModuleKind, ModuleTable};
use crate::resolve::{BindingKind, ResolveOutput};

use super::snapshot::{
    DEPENDENCY_KEY_PREFIX, FileKey, STDLIB_KEY_PREFIX, Snapshot, program_for_file,
};

/// 名前の形の対象に当たった宣言一つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Candidate {
    /// 答えに使うプログラムの添字（`snapshots` の中の位置）
    pub snapshot: usize,
    pub binding: BindingId,
    /// 宣言したモジュールのファイルの鍵。標準ライブラリは `stdlib:` で始まり、根の直下の名前
    /// （`Benitoite`・`Unit`・`State`）はソースのファイルを持たない `stdlib:Benitoite` である
    pub key: String,
    /// 宣言の名前の位置。組み込みの表の宣言と判定の関数（`Shape.isCircle`）は名前の位置を持たないので
    /// `None`（記号の `location: null`）
    pub span: Option<Span>,
    /// 名前をほかの宣言から作った束縛（判定の関数）の、元の宣言（構成子）の名前の位置
    /// （記号の `derivedFrom`）。ほかの束縛では `None`
    pub derived_from: Option<Span>,
}

/// 宣言を一つに数える鍵。同じファイルを読む二つのプログラムは、同じ宣言に違う束縛の番号を振るので、
/// 番号でなく宣言の場所で数える。
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum DeclKey {
    /// 名前の位置を持つ宣言: ファイルの鍵と名前の始まりのバイトの位置
    Node { key: String, start: u32 },
    /// 名前をほかの宣言から作った束縛（判定の関数）: 元の宣言（構成子）のファイルの鍵と名前の位置。
    /// 入口のファイルはモジュールの名前を持たないので、二つの入口のファイルの同じ名前の判定の関数を
    /// モジュールの名前で分けられない
    Derived { key: String, start: u32 },
    /// 名前の位置を持たない宣言（組み込みの型・エフェクト・`Failure.raise`）:
    /// モジュールの名前、モジュールの中の宣言の名前の段、束縛の種類
    Table {
        module: String,
        name: String,
        kind: &'static str,
    },
}

/// 名前の形の対象を引いた結果。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NameResolution {
    Found(Candidate),
    /// 当たる宣言が無い（誤り `notFound`）
    NotFound,
    /// 当たる宣言が複数ある（誤り `ambiguous`）。宣言の鍵の順に並べる
    Ambiguous(Vec<Candidate>),
}

/// 名前の形の対象（`segments` は `.` で分けた段）を、全てのプログラムから引く。
pub fn resolve_name(snapshots: &[Snapshot], segments: &[String]) -> NameResolution {
    let entries: Vec<&str> = snapshots
        .iter()
        .filter_map(|snapshot| snapshot.entry.as_deref())
        .collect();
    let mut exact: BTreeMap<DeclKey, Candidate> = BTreeMap::new();
    let mut short: BTreeMap<DeclKey, Candidate> = BTreeMap::new();
    for (index, snapshot) in snapshots.iter().enumerate() {
        let Some((modules, resolved)) = tables(snapshot) else {
            continue;
        };
        let keys: BTreeMap<FileId, &str> = snapshot
            .files
            .iter()
            .map(|(key, file)| (*file, key.as_str()))
            .collect();
        for (binding, name) in qualified_names(modules, resolved) {
            let table = match name.matches(segments) {
                Match::Exact => &mut exact,
                Match::Short => &mut short,
                Match::No => continue,
            };
            let Some(found) = resolved.bindings.get(binding) else {
                continue;
            };
            // 束縛を置いたモジュールのファイル
            let Some(file_key) = keys.get(&found.module.file()) else {
                continue;
            };
            let candidate = Candidate {
                snapshot: index,
                binding,
                key: declaration_file_key(found.kind, file_key),
                span: found.span,
                derived_from: derived_from(resolved, binding),
            };
            let Some(place) = key_of(modules, resolved, binding, &candidate.key) else {
                continue;
            };
            // 同じ宣言は、そのファイルについて答えに使うプログラムの束縛で一つに数える。根の直下の名前は
            // 束縛を置いたファイルで選ぶ（全てのプログラムが読むので、最も進んだ段のプログラム、同じ段なら
            // 仮の入口になる）
            let module_file = !entries.contains(file_key);
            let preferred = program_for_file(snapshots, file_key, module_file)
                .is_some_and(|program| std::ptr::eq(program, snapshot));
            if preferred || !table.contains_key(&place) {
                table.insert(place, candidate);
            }
        }
    }
    let found = if exact.is_empty() { short } else { exact };
    let mut candidates: Vec<Candidate> = found.into_values().collect();
    match candidates.len() {
        0 => NameResolution::NotFound,
        1 => candidates
            .pop()
            .map_or(NameResolution::NotFound, NameResolution::Found),
        _ => NameResolution::Ambiguous(candidates),
    }
}

/// 名前の形の対象が見つからなかったとき、型検査の前どころか名前解決の前で止まったために引けなかったのかを
/// 調べ、そうなら答えに使うプログラムの番号を返す。名前解決まで進んだプログラムが一つも無いときは最初の
/// プログラム、名前解決の前で止まったプログラムの構文の木（回復した AST）に名前の当たる宣言があるときは、
/// そのプログラムである。名前の解決の表は使わず（作られていない）、構文の木の宣言の名前で引く。
pub fn unresolved_program(snapshots: &[Snapshot], segments: &[String]) -> Option<usize> {
    if !snapshots.is_empty() && snapshots.iter().all(|snapshot| tables(snapshot).is_none()) {
        return Some(0);
    }
    snapshots.iter().enumerate().find_map(|(index, snapshot)| {
        if tables(snapshot).is_some() {
            return None;
        }
        let partial = snapshot.result.ide.as_ref()?.partial.as_ref()?;
        syntax_names(&partial.modules, &partial.asts)
            .iter()
            .any(|name| name.matches(segments) != Match::No)
            .then_some(index)
    })
}

/// 実装の中の関数の形の対象（`<型クラス>[<型>].<関数>`）が見つからなかったとき、[`unresolved_program`] と
/// 同じく検査が止まったために引けなかったのかを調べる。型クラスの宣言は標準ライブラリか、名前解決まで進んだ
/// モジュールにあってもよいので、名前解決の前で止まったプログラムの構文の木の実装（`implement`）のうち、
/// 書いた型クラスの名前の末尾の段と関数の名前の当たるものも探す。
pub fn unresolved_impl_program(
    snapshots: &[Snapshot],
    class: &[String],
    function: &str,
) -> Option<usize> {
    use crate::syntax::ast::Item;
    if let Some(index) = unresolved_program(snapshots, class) {
        return Some(index);
    }
    let last = class.last()?;
    snapshots.iter().enumerate().find_map(|(index, snapshot)| {
        if tables(snapshot).is_some() {
            return None;
        }
        let partial = snapshot.result.ide.as_ref()?.partial.as_ref()?;
        workspace_asts(&partial.modules, &partial.asts)
            .flat_map(|(_, ast)| &ast.decls)
            .any(|top| {
                let Item::Impl(decl) = &top.item else {
                    return false;
                };
                decl.class
                    .path
                    .last()
                    .is_some_and(|name| name.text == *last)
                    && decl.fns.iter().any(|f| f.decl.name.text == function)
            })
            .then_some(index)
    })
}

// ワークスペースのファイル（入口と利用者のモジュール）の構文の木と、そのモジュール。
fn workspace_asts<'a>(
    modules: &'a ModuleTable,
    asts: &'a [crate::syntax::ast::Module],
) -> impl Iterator<
    Item = (
        &'a crate::modules::ModuleInfo,
        &'a crate::syntax::ast::Module,
    ),
> {
    modules.iter().filter_map(move |module| {
        match module.kind {
            ModuleKind::Entry | ModuleKind::User => {}
            ModuleKind::Prelude
            | ModuleKind::Stdlib
            | ModuleKind::Config
            | ModuleKind::PackageConfig
            | ModuleKind::Package => return None,
        }
        let ast = asts.iter().find(|ast| ast.file == module.id.file())?;
        Some((module, ast))
    })
}

// 構文の木の宣言の名前（ワークスペースのファイルのトップレベルの宣言と、構成子・欄・メソッド・操作）。
fn syntax_names(modules: &ModuleTable, asts: &[crate::syntax::ast::Module]) -> Vec<QualifiedName> {
    use crate::syntax::ast::Item;
    let mut names = Vec::new();
    for (module, ast) in workspace_asts(modules, asts) {
        let mut push = |decl: Vec<String>, top_level: bool| {
            names.push(QualifiedName {
                module: module.name.0.clone(),
                decl,
                stdlib: false,
                unofficial: false,
                prelude: false,
                top_level,
                type_like: false,
                prelude_type: false,
                module_only: false,
            });
        };
        for top in &ast.decls {
            let (owner, members): (&str, Vec<&str>) = match &top.item {
                Item::Fn(decl) => (&decl.name.text, Vec::new()),
                Item::Const(decl) => (&decl.name.text, Vec::new()),
                Item::Alias(decl) => (&decl.name.text, Vec::new()),
                Item::ExternalType(decl) => (&decl.name.text, Vec::new()),
                Item::Data(decl) => (
                    &decl.name.text,
                    decl.variants.iter().map(|v| v.name.text.as_str()).collect(),
                ),
                Item::Record(decl) => (
                    &decl.name.text,
                    decl.fields.iter().map(|f| f.name.text.as_str()).collect(),
                ),
                Item::Trait(decl) => (
                    &decl.name.text,
                    decl.methods.iter().map(|m| m.name.text.as_str()).collect(),
                ),
                Item::Effect(decl) => (
                    &decl.name.text,
                    decl.ops.iter().map(|op| op.name.text.as_str()).collect(),
                ),
                Item::Impl(_) | Item::Error(_) => continue,
            };
            push(vec![owner.to_owned()], true);
            for member in members {
                push(vec![owner.to_owned(), member.to_owned()], false);
            }
        }
    }
    names
}

/// プログラム `snapshots[index]` の束縛 `binding` の宣言（位置の形の対象の名前から記号を作るときに使う）。
/// 束縛を置いたモジュールのファイルをこのプログラムが読んでいなければ `None`。
pub fn binding_candidate(
    snapshots: &[Snapshot],
    index: usize,
    binding: BindingId,
) -> Option<Candidate> {
    let snapshot = snapshots.get(index)?;
    binding_candidate_in(snapshots, index, binding, |file| {
        snapshot
            .files
            .iter()
            .find(|(_, other)| **other == file)
            .map(|(key, _)| key.as_str())
    })
}

/// プログラム一つのファイルの番号から鍵を引く表。[`binding_candidate_in`] に渡し、束縛ごとに
/// ファイルの一覧をたどらないようにする。
pub(super) fn file_keys(snapshot: &Snapshot) -> BTreeMap<FileId, &str> {
    snapshot
        .files
        .iter()
        .map(|(key, file)| (*file, key.as_str()))
        .collect()
}

/// [`binding_candidate`] と同じ候補を、ファイルの鍵の引き方 `key_of_file` を使って作る。
pub(super) fn binding_candidate_in<'k>(
    snapshots: &[Snapshot],
    index: usize,
    binding: BindingId,
    key_of_file: impl Fn(FileId) -> Option<&'k str>,
) -> Option<Candidate> {
    let snapshot = snapshots.get(index)?;
    let (_, resolved) = tables(snapshot)?;
    let found = resolved.bindings.get(binding)?;
    let file = found.module.file();
    let file_key = match key_of_file(file) {
        Some(key) => key.to_owned(),
        // 依存のパッケージのファイルは名前と位置の対象を引く表に無いので、読んだファイルの鍵から作る。
        // 鍵は宣言を一つに数えるためだけに使い、表示しない（依存の根の絶対のパスを含む）
        None => match snapshot.keys.get(&file)? {
            FileKey::Dependency(dependency) => dependency_declaration_key(dependency),
            FileKey::Plain(_) => return None,
        },
    };
    Some(Candidate {
        snapshot: index,
        binding,
        key: declaration_file_key(found.kind, &file_key),
        span: found.span,
        derived_from: derived_from(resolved, binding),
    })
}

/// 依存のパッケージのファイルの、宣言の候補の鍵（[`Candidate::key`]）。宣言を一つに数えるためだけに使い、
/// 表示しない（依存の根の絶対のパスを含む）。
pub fn dependency_declaration_key(dependency: &super::snapshot::DependencyFile) -> String {
    format!(
        "{DEPENDENCY_KEY_PREFIX}{}@{}/{}",
        dependency.package,
        dependency.root.display(),
        dependency.path
    )
}

// 宣言のファイルの鍵。根の直下の名前は、名前の解決の表が最初の prelude のモジュールに置くが、
// 標準ライブラリの根にする。
fn declaration_file_key(kind: BindingKind, file_key: &str) -> String {
    if is_stdlib_root(kind) {
        stdlib_root_key()
    } else {
        file_key.to_owned()
    }
}

/// 名前の形の対象に当たった宣言の、宣言を一つに数える鍵。
pub fn declaration_key(snapshots: &[Snapshot], candidate: &Candidate) -> Option<DeclKey> {
    let (modules, resolved) = tables(snapshots.get(candidate.snapshot)?)?;
    key_of(modules, resolved, candidate.binding, &candidate.key)
}

/// 見つからなかった名前の形の対象 `segments` に綴りの近い宣言（最大 3 つ）。最後の段が編集距離 2 以下で、
/// その前の段が宣言の修飾名の最後の段の前と後ろから一致する宣言を、名前解決の候補と同じ決まり
/// （`resolve/suggest.rs`）で選ぶ。同じ宣言は一つに数える。
pub fn similar_names(snapshots: &[Snapshot], segments: &[String]) -> Vec<Candidate> {
    let Some((last, prefix)) = segments.split_last() else {
        return Vec::new();
    };
    let mut found: BTreeMap<String, Vec<Candidate>> = BTreeMap::new();
    let mut keys = BTreeSet::new();
    for (index, snapshot) in snapshots.iter().enumerate() {
        let Some((modules, resolved)) = tables(snapshot) else {
            continue;
        };
        let prefix: Vec<&str> = prefix.iter().map(String::as_str).collect();
        for (id, name) in qualified_names(modules, resolved) {
            // 前の段は、名前の形として受ける字面（非公式のモジュールは `Benitoite.Unofficial.` の形）の
            // どれかの後ろと比べる
            let forms = name.exact_forms();
            let Some(name_last) = forms
                .iter()
                .find(|form| {
                    form.split_last()
                        .is_some_and(|(_, form_prefix)| form_prefix.ends_with(&prefix))
                })
                .and_then(|form| form.last())
                .map(|last| (*last).to_owned())
            else {
                continue;
            };
            let Some(candidate) = binding_candidate(snapshots, index, id) else {
                continue;
            };
            let Some(key) = declaration_key(snapshots, &candidate) else {
                continue;
            };
            if keys.insert(key) {
                found.entry(name_last).or_default().push(candidate);
            }
        }
    }
    crate::resolve::suggest::candidates(last, found.keys().map(String::as_str))
        .iter()
        .flat_map(|name| found.get(name).cloned().unwrap_or_default())
        .take(3)
        .collect()
}

/// 記号の名前（答えの記号の `module` と `qualifiedName` の欄）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SymbolName {
    /// 宣言したモジュールの名前。入口のファイルの宣言は `None`（ファイルで示す）。非公式のモジュールは
    /// `Benitoite.Unofficial.<段>`、標準ライブラリの根の直下の名前は `Benitoite`
    pub module: Option<String>,
    /// 名前の形の対象として書ける修飾名。入口のファイルの宣言は宣言の名前だけ
    pub qualified: String,
}

/// 宣言の正準の名前。名前の形の対象を引く表（[`resolve_name`] が使う表）から作るので、出した
/// `qualified` を [`resolve_name`] に戻すと同じ宣言に当たる。束縛の表のモジュールの名前と宣言の名前の段を
/// つないで作らないのは、標準ライブラリの名前の索引が、モジュールと同じ名前の型の中の名前を型の名前を
/// 畳んだ名前（`Benitoite.Option.Some`）で持ち、モジュールの公開の名前に直に載せた操作
/// （`Benitoite.Failure.raise`）を持つためである。非公式のモジュールは、prelude のもの（`Log`）を含めて
/// `Benitoite.Unofficial.` に続けて書く。名前の形で引けない束縛（局所の束縛・実装の中の関数・モジュール）は
/// `None`。
pub fn symbol_name(snapshots: &[Snapshot], candidate: &Candidate) -> Option<SymbolName> {
    let (modules, resolved) = tables(snapshots.get(candidate.snapshot)?)?;
    let binding = resolved.bindings.get(candidate.binding)?;
    let root = is_stdlib_root(binding.kind);
    let info = if root {
        None
    } else {
        modules.get(binding.module)
    };
    // ワークスペースと依存のパッケージのファイル: モジュールの名前に宣言の名前の段を続ける
    if let Some(info) = info
        && matches!(
            info.kind,
            ModuleKind::Entry | ModuleKind::User | ModuleKind::Package
        )
    {
        let (decl, _) = decl_path(resolved, candidate.binding, 0)?;
        let module = (!info.name.0.is_empty()).then(|| info.name.0.join("."));
        let qualified = info.name.0.iter().chain(&decl).cloned().collect::<Vec<_>>();
        return Some(SymbolName {
            module,
            qualified: qualified.join("."),
        });
    }
    // 標準ライブラリ: 名前の索引の名前（モジュールと同じ名前の型はモジュールの名前だけの形）のうち、
    // 一番短いもの。同じ長さなら辞書の順で先のもの。名前の索引は、この束縛の項目だけを引く
    // （宣言ごとに全ての束縛の名前を作らない）
    let forms = stdlib_forms(modules, resolved, candidate.binding);
    let module_path: Vec<String> = match info {
        Some(info) => info.name.0.clone(),
        None => vec![STDLIB_ROOT.to_owned()],
    };
    let mut best: Option<Vec<String>> = None;
    for form in &forms {
        let path: Vec<String> = if form.module_only {
            form.module.clone()
        } else {
            form.module.iter().chain(&form.decl).cloned().collect()
        };
        if best
            .as_ref()
            .is_none_or(|current| (path.len(), &path) < (current.len(), current))
        {
            best = Some(path);
        }
    }
    let path = best?;
    let unofficial =
        is_unofficial(&module_path) && !path.get(1).is_some_and(|second| second == UNOFFICIAL);
    let with_unofficial = |segments: &[String]| -> String {
        if unofficial {
            std::iter::once(STDLIB_ROOT)
                .chain(std::iter::once(UNOFFICIAL))
                .chain(segments.iter().skip(1).map(String::as_str))
                .collect::<Vec<_>>()
                .join(".")
        } else {
            segments.join(".")
        }
    };
    Some(SymbolName {
        module: Some(with_unofficial(&module_path)),
        qualified: with_unofficial(&path),
    })
}

/// 標準ライブラリの根の直下の束縛（根の名前 `Benitoite` と、組み込みの表でモジュールを持たない型と
/// エフェクト `Unit`・`State`）か。名前の解決の表は、これらを最初の prelude のモジュールに置く。
pub fn is_stdlib_root(kind: BindingKind) -> bool {
    match kind {
        BindingKind::NamespaceRoot => true,
        BindingKind::BuiltinType(id) => id.def().is_some_and(|def| def.module.is_empty()),
        BindingKind::BuiltinEffect(id) => id.def().is_some_and(|def| def.module.is_empty()),
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Const
        | BindingKind::Data
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
        | BindingKind::Field { .. }
        | BindingKind::Ctor { .. }
        | BindingKind::Tester { .. }
        | BindingKind::Trait
        | BindingKind::Method { .. }
        | BindingKind::Effect
        | BindingKind::Op { .. }
        | BindingKind::Module(_)
        | BindingKind::TypeParam { .. }
        | BindingKind::EffectVar { .. }
        | BindingKind::RangeParam { .. }
        | BindingKind::Local(_)
        | BindingKind::RefinementBinder => false,
    }
}

/// 標準ライブラリの根のファイルの鍵（`stdlib:Benitoite`）。ソースのファイルを持たない。
pub fn stdlib_root_key() -> String {
    format!("{STDLIB_KEY_PREFIX}{STDLIB_ROOT}")
}

/// 標準ライブラリの根の名前。
const STDLIB_ROOT: &str = "Benitoite";

/// 非公式のモジュールを `import` に書くときに根の後に置く段。
const UNOFFICIAL: &str = "Unofficial";

// 名前の位置を持つ宣言はファイルの鍵と位置で、判定の関数は構成子のファイルの鍵と位置で、名前の位置を
// 持たない宣言はモジュールの名前・宣言の名前の段・種類で数える。宣言の名前の段は、引き方によらず
// 束縛の表から作る（同じ束縛を二つの名前で引いても同じ鍵になる）。
fn key_of(
    modules: &ModuleTable,
    resolved: &ResolveOutput,
    id: BindingId,
    file_key: &str,
) -> Option<DeclKey> {
    let binding = resolved.bindings.get(id)?;
    if let Some(span) = binding.span {
        return Some(DeclKey::Node {
            key: file_key.to_owned(),
            start: span.start.0,
        });
    }
    if let Some(from) = derived_from(resolved, id) {
        return Some(DeclKey::Derived {
            key: file_key.to_owned(),
            start: from.start.0,
        });
    }
    let module = if is_stdlib_root(binding.kind) {
        STDLIB_ROOT.to_owned()
    } else {
        modules.get(binding.module)?.name.dotted()
    };
    let name = match decl_path(resolved, id, 0) {
        Some((decl, _)) => decl.join("."),
        None => binding.name.clone(),
    };
    Some(DeclKey::Table {
        module,
        name,
        kind: kind_name(binding.kind),
    })
}

// 判定の関数は、ソースに自分の名前を持たない。名前を作った元の構成子の名前の位置を返す。
fn derived_from(resolved: &ResolveOutput, id: BindingId) -> Option<Span> {
    match resolved.bindings.get(id)?.kind {
        BindingKind::Tester { constructor } => resolved.bindings.get(constructor)?.span,
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Const
        | BindingKind::Data
        | BindingKind::BuiltinType(_)
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
        | BindingKind::Field { .. }
        | BindingKind::Ctor { .. }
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

/// 束縛の種類の名前（答えの記号の `kind` の欄）。
pub fn kind_name(kind: BindingKind) -> &'static str {
    match kind {
        BindingKind::Fn => "function",
        BindingKind::BuiltinFn(_) => "builtinFunction",
        BindingKind::ImplFn { .. } => "implFunction",
        BindingKind::Const => "constant",
        BindingKind::Data => "data",
        BindingKind::BuiltinType(_) => "builtinType",
        BindingKind::Alias => "alias",
        BindingKind::ExternalType => "externalType",
        BindingKind::Record => "record",
        BindingKind::Field { .. } => "field",
        BindingKind::Ctor { .. } => "constructor",
        BindingKind::Tester { .. } => "tester",
        BindingKind::Trait => "trait",
        BindingKind::Method { .. } => "method",
        BindingKind::Effect => "effect",
        BindingKind::BuiltinEffect(_) => "builtinEffect",
        BindingKind::Op { .. } => "operation",
        BindingKind::Module(_) => "module",
        BindingKind::NamespaceRoot => "namespaceRoot",
        BindingKind::TypeParam { .. } => "typeParameter",
        BindingKind::EffectVar { .. } => "effectVariable",
        BindingKind::RangeParam { .. } => "rangeParameter",
        BindingKind::Local(_) => "local",
        BindingKind::RefinementBinder => "refinementBinder",
    }
}

// 誤りの有無によらず、モジュールの表と名前解決の出力を引く。
fn tables(snapshot: &Snapshot) -> Option<(&ModuleTable, &ResolveOutput)> {
    if let Some(program) = &snapshot.result.program {
        return Some((&program.modules, &program.resolved));
    }
    let partial = snapshot.result.ide.as_ref()?.partial.as_ref()?;
    Some((&partial.modules, partial.resolved.as_ref()?))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Match {
    Exact,
    Short,
    No,
}

/// 宣言の名前の引き方。
struct QualifiedName {
    /// モジュールの名前の段（入口のファイルは空。標準ライブラリは `Benitoite` から始まる）
    module: Vec<String>,
    /// モジュールの中の宣言の名前の段（`Shape.Circle` なら二つ）
    decl: Vec<String>,
    /// 標準ライブラリの宣言か（`Benitoite.` を省ける）
    stdlib: bool,
    /// 非公式のモジュールの宣言か（`Benitoite.Unofficial.` に続けて書く）
    unofficial: bool,
    /// prelude のモジュールの宣言か（非公式のモジュールでも、`Unofficial` を付けない名前で引ける）
    prelude: bool,
    /// ワークスペースのファイルのトップレベルの宣言か（修飾しない名前で引ける）
    top_level: bool,
    /// 型・型クラス・エフェクトの束縛か（標準ライブラリのモジュールと同じ名前の型をモジュールの名前で引く）
    type_like: bool,
    /// 修飾しない名前で型の位置から見える標準ライブラリの型か（根の直下の型と、標準ライブラリの
    /// モジュールと同じ名前の型。`Integer`・`Unit`、読み込んだ `NonEmptyList`）
    prelude_type: bool,
    /// モジュールの名前（`Benitoite.Pair`）でだけ引くか。標準ライブラリの名前の索引で、完全な名前
    /// （`Benitoite.Pair.Pair`）を同じ名前の構成子が占める型に使う
    module_only: bool,
}

impl QualifiedName {
    fn matches(&self, segments: &[String]) -> Match {
        let written: Vec<&str> = segments.iter().map(String::as_str).collect();
        if written.len() == 1 {
            return if self.top_level && self.decl == segments {
                Match::Exact
            } else {
                Match::No
            };
        }
        if self.exact_forms().contains(&written) {
            return Match::Exact;
        }
        // モジュールの名前を最後の段だけにした字面（`Price.total`、`Console.writeLine`）
        if self.module.len() > 1 && !self.module_only {
            let short: Vec<&str> = self
                .module
                .last()
                .into_iter()
                .chain(&self.decl)
                .map(String::as_str)
                .collect();
            if short == written {
                return Match::Short;
            }
        }
        Match::No
    }

    // 完全な名前として受ける字面。
    fn exact_forms(&self) -> Vec<Vec<&str>> {
        let module: Vec<&str> = self.module.iter().map(String::as_str).collect();
        let decl: Vec<&str> = self.decl.iter().map(String::as_str).collect();
        let full: Vec<&str> = module.iter().chain(&decl).copied().collect();
        if !self.stdlib || module.first() != Some(&STDLIB_ROOT) {
            return vec![full];
        }
        let mut bases = if self.module_only {
            Vec::new()
        } else {
            vec![full]
        };
        // 標準ライブラリのモジュールと同じ名前の型は、モジュールの名前でも引ける（言語が型の位置で
        // `Benitoite.String` を型 `String` と読む形。`resolve/lookup.rs` の `type_in_module`）
        if self.type_like && module.len() > 1 && decl.len() == 1 && module.last() == decl.first() {
            bases.push(module);
        }
        let mut forms = Vec::new();
        for base in bases {
            let rest: Vec<&str> = base.get(1..).unwrap_or_default().to_vec();
            // 非公式のモジュールの `import` の名前
            if self.unofficial {
                forms.push(
                    [STDLIB_ROOT, UNOFFICIAL]
                        .into_iter()
                        .chain(rest.iter().copied())
                        .collect(),
                );
                // prelude でない非公式のモジュールは、`Unofficial` を付けない名前で `import` できない
                // （E0321）ので、その名前と、その名前から `Benitoite.` を省いた字面を受けない。
                // モジュールの名前を最後の段だけにした字面（`Failure.raise`）は `matches` が受ける
                if !self.prelude {
                    continue;
                }
            }
            // `Benitoite.` を省いた字面
            forms.push(rest);
            forms.push(base);
        }
        forms
    }
}

/// 実装の頭の型と比べるための、型の名前の引き方の表。プログラム一つの束縛について作る。
pub(super) struct TypeNames {
    names: BTreeMap<BindingId, Vec<QualifiedName>>,
}

impl TypeNames {
    pub(super) fn new(modules: &ModuleTable, resolved: &ResolveOutput) -> Self {
        let mut names: BTreeMap<BindingId, Vec<QualifiedName>> = BTreeMap::new();
        for (id, name) in qualified_names(modules, resolved) {
            names.entry(id).or_default().push(name);
        }
        Self { names }
    }

    /// [`TypeNames::new`] に、依存のパッケージの公開の宣言（`public(package)` でないもの）を
    /// モジュールの名前で引ける形で加えた表。`search-type` の問い合わせの型とエフェクトの名前に使う
    /// （依存の型も探す範囲に入るため）。
    pub(super) fn with_packages(modules: &ModuleTable, resolved: &ResolveOutput) -> Self {
        let mut table = Self::new(modules, resolved);
        for (id, binding) in resolved.bindings.iter() {
            let Some(module) = modules.get(binding.module) else {
                continue;
            };
            if module.kind != ModuleKind::Package || !binding.public || binding.package {
                continue;
            }
            let Some((decl, _)) = decl_path(resolved, id, 0) else {
                continue;
            };
            table.names.entry(id).or_default().push(QualifiedName {
                module: module.name.0.clone(),
                decl,
                stdlib: false,
                unofficial: false,
                prelude: false,
                top_level: false,
                type_like: false,
                prelude_type: false,
                module_only: false,
            });
        }
        table
    }

    /// 書いた型の名前の段 `written` が束縛 `id` をどう指すか。完全な名前（修飾しない標準ライブラリの型を
    /// 含む）なら `Some(true)`、モジュールの名前を最後の段だけにした字面なら `Some(false)`、指さなければ
    /// `None`。名前の形の対象と同じく、完全な名前の当たりがあれば短い字面の当たりを捨てるために使う。
    pub(super) fn matched(&self, id: BindingId, written: &[String]) -> Option<bool> {
        let forms = self.names.get(&id)?;
        let mut short = false;
        for form in forms {
            match form.matches(written) {
                Match::Exact => return Some(true),
                Match::Short => short = true,
                Match::No => {}
            }
            if form.prelude_type && form.decl == written {
                return Some(true);
            }
        }
        short.then_some(false)
    }

    /// 書いた型の名前の段 `written` が束縛 `id` を指すか。名前の形の決まりに加えて、型の位置で修飾せずに
    /// 書ける標準ライブラリの型（`Integer`・`Unit`）を受ける。
    pub(super) fn names(&self, id: BindingId, written: &[String]) -> bool {
        self.names.get(&id).is_some_and(|forms| {
            forms.iter().any(|form| {
                form.matches(written) != Match::No || (form.prelude_type && form.decl == written)
            })
        })
    }
}

// 名前の形で引ける束縛と、その名前。ワークスペースのファイルの宣言は束縛の表から、
// 標準ライブラリの宣言は処理系の名前の索引から作る。
fn qualified_names(
    modules: &ModuleTable,
    resolved: &ResolveOutput,
) -> Vec<(BindingId, QualifiedName)> {
    let mut names = Vec::new();
    for (id, binding) in resolved.bindings.iter() {
        let Some(module) = modules.get(binding.module) else {
            continue;
        };
        match module.kind {
            ModuleKind::Entry | ModuleKind::User => {}
            ModuleKind::Prelude
            | ModuleKind::Stdlib
            | ModuleKind::Config
            | ModuleKind::PackageConfig
            | ModuleKind::Package => continue,
        }
        let Some((decl, top_level)) = decl_path(resolved, id, 0) else {
            continue;
        };
        names.push((
            id,
            QualifiedName {
                module: module.name.0.clone(),
                decl,
                stdlib: false,
                unofficial: false,
                prelude: false,
                top_level,
                type_like: false,
                prelude_type: false,
                module_only: false,
            },
        ));
    }
    for (name, id) in &resolved.stdlib_names {
        names.push((*id, stdlib_name(modules, resolved, name, *id)));
    }
    names.extend(types_named_after_their_module(modules, resolved));
    names
}

// 標準ライブラリの束縛 `id` の名前の引き方（[`qualified_names`] のうち `id` の項目）。
fn stdlib_forms(
    modules: &ModuleTable,
    resolved: &ResolveOutput,
    id: BindingId,
) -> Vec<QualifiedName> {
    let mut forms: Vec<QualifiedName> = resolved
        .stdlib_names
        .iter()
        .filter(|(_, found)| **found == id)
        .map(|(name, _)| stdlib_name(modules, resolved, name, id))
        .collect();
    // 名前の索引に無い束縛だけが、モジュールと同じ名前の型の項目を持ちうる（[`types_named_after_their_module`]
    // と同じ判定を、この束縛についてだけ行う。宣言ごとに全てのモジュールの項目を作らない）
    if forms.is_empty() {
        forms.extend(type_named_after_its_module(modules, resolved, id));
    }
    forms
}

// 束縛 `id` が、名前の索引に無いモジュールと同じ名前の型なら、その引き方。`forms` が空のとき（`id` が
// 名前の索引に無いとき）だけ呼ぶ。
fn type_named_after_its_module(
    modules: &ModuleTable,
    resolved: &ResolveOutput,
    id: BindingId,
) -> Option<QualifiedName> {
    let binding = resolved.bindings.get(id)?;
    if !is_type_like(binding.kind) {
        return None;
    }
    let info = modules.iter().find(|info| {
        is_stdlib_module(info.kind)
            && info.name.0.last() == Some(&binding.name)
            && resolved
                .exports
                .get(&info.id)
                .and_then(|exports| exports.get(&binding.name))
                == Some(&id)
    })?;
    Some(module_type_name(info))
}

// モジュール `info` と同じ名前の型の、モジュールの名前でだけ引く形。
fn module_type_name(info: &crate::modules::ModuleInfo) -> QualifiedName {
    QualifiedName {
        module: info.name.0.clone(),
        decl: info.name.0.last().cloned().into_iter().collect(),
        stdlib: true,
        unofficial: is_unofficial(&info.name.0),
        prelude: info.kind == ModuleKind::Prelude,
        top_level: false,
        type_like: true,
        prelude_type: true,
        module_only: true,
    }
}

// 標準ライブラリの名前の索引の項目一つ（名前 `name` の束縛 `id`）の引き方。
fn stdlib_name(
    modules: &ModuleTable,
    resolved: &ResolveOutput,
    name: &str,
    id: BindingId,
) -> QualifiedName {
    let segments: Vec<String> = name.split('.').map(str::to_owned).collect();
    let (module, decl, unofficial) = stdlib_parts(modules, resolved, id, segments);
    let binding = resolved.bindings.get(id);
    let type_like = binding.is_some_and(|binding| is_type_like(binding.kind));
    let prelude = binding.is_some_and(|binding| {
        modules
            .get(binding.module)
            .is_some_and(|info| info.kind == ModuleKind::Prelude)
    });
    let prelude_type = type_like
        && binding.is_some_and(|binding| {
            is_stdlib_root(binding.kind)
                || modules.get(binding.module).is_some_and(|info| {
                    is_stdlib_module(info.kind) && info.name.0.last() == decl.first()
                })
        })
        && decl.len() == 1;
    QualifiedName {
        module,
        decl,
        stdlib: true,
        unofficial,
        prelude,
        top_level: false,
        type_like,
        prelude_type,
        module_only: false,
    }
}

// 標準ライブラリの名前の索引に無い、モジュールと同じ名前の型（`Benitoite.Pair` の `data Pair`）。
// 名前の解決の表は、型の中の名前（構成子）を、型がモジュールと同じ名前ならモジュールの名前に続けて
// 索引に入れる（`Benitoite.Pair.Pair`）。型の名前も同じ鍵なので、同じ名前の構成子に上書きされる。
// 名前の解決の表は変えず、上書きされた型を、モジュールの名前でだけ引く形で補う（構成子と衝突させない）。
fn types_named_after_their_module(
    modules: &ModuleTable,
    resolved: &ResolveOutput,
) -> Vec<(BindingId, QualifiedName)> {
    let indexed: BTreeSet<BindingId> = resolved.stdlib_names.values().copied().collect();
    let mut names = Vec::new();
    for info in modules.iter().filter(|info| is_stdlib_module(info.kind)) {
        let Some(last) = info.name.0.last() else {
            continue;
        };
        let Some(id) = resolved
            .exports
            .get(&info.id)
            .and_then(|exports| exports.get(last))
        else {
            continue;
        };
        if indexed.contains(id)
            || !resolved
                .bindings
                .get(*id)
                .is_some_and(|binding| is_type_like(binding.kind))
        {
            continue;
        }
        names.push((*id, module_type_name(info)));
    }
    names
}

// 標準ライブラリのモジュール（prelude と、`import` で読むもの）か。
fn is_stdlib_module(kind: ModuleKind) -> bool {
    match kind {
        ModuleKind::Prelude | ModuleKind::Stdlib => true,
        ModuleKind::Entry
        | ModuleKind::User
        | ModuleKind::Config
        | ModuleKind::PackageConfig
        | ModuleKind::Package => false,
    }
}

// 標準ライブラリの名前の索引の名前を、モジュールの名前とモジュールの中の名前に分ける。束縛を置いた
// モジュールの名前で始まらない名前は、根の後の全てをモジュールの中の名前とする。
fn stdlib_parts(
    modules: &ModuleTable,
    resolved: &ResolveOutput,
    id: BindingId,
    segments: Vec<String>,
) -> (Vec<String>, Vec<String>, bool) {
    let info = resolved.bindings.get(id).and_then(|binding| {
        if is_stdlib_root(binding.kind) {
            None
        } else {
            modules.get(binding.module)
        }
    });
    let (module, unofficial) = match info {
        Some(info) => (info.name.0.clone(), is_unofficial(&info.name.0)),
        None => (vec![STDLIB_ROOT.to_owned()], false),
    };
    match segments.strip_prefix(module.as_slice()) {
        Some(decl) if !decl.is_empty() => {
            let decl = decl.to_vec();
            (module, decl, unofficial)
        }
        Some(_) | None => {
            let decl = segments.get(1..).unwrap_or_default().to_vec();
            (vec![STDLIB_ROOT.to_owned()], decl, false)
        }
    }
}

// 型・型クラス・エフェクトの束縛か。
fn is_type_like(kind: BindingKind) -> bool {
    match kind {
        BindingKind::Data
        | BindingKind::BuiltinType(_)
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
        | BindingKind::Trait
        | BindingKind::Effect
        | BindingKind::BuiltinEffect(_) => true,
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Const
        | BindingKind::Field { .. }
        | BindingKind::Ctor { .. }
        | BindingKind::Tester { .. }
        | BindingKind::Method { .. }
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

// 非公式のモジュール（`import Benitoite.Unofficial.<段>` で読む）の名前か。
fn is_unofficial(module: &[String]) -> bool {
    let Some(path) = module.strip_prefix(&[STDLIB_ROOT.to_owned()]) else {
        return false;
    };
    crate::prelude::STDLIB.iter().any(|source| {
        source.unofficial
            && source
                .path
                .iter()
                .copied()
                .eq(path.iter().map(String::as_str))
    })
}

// モジュールの中の宣言の名前の段と、トップレベルの宣言か。名前の形で引けない束縛は `None`。
// 構成子などの中の名前は、包む宣言の名前に続ける（入れ子は一段だけだが、表の誤りで巡らないよう深さを限る）。
fn decl_path(resolved: &ResolveOutput, id: BindingId, depth: u8) -> Option<(Vec<String>, bool)> {
    if depth > 2 {
        return None;
    }
    let binding = resolved.bindings.get(id)?;
    let parent = match binding.kind {
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::Const
        | BindingKind::Data
        | BindingKind::BuiltinType(_)
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
        | BindingKind::Trait
        | BindingKind::Effect
        | BindingKind::BuiltinEffect(_) => None,
        BindingKind::Field { record: parent, .. }
        | BindingKind::Ctor { data: parent, .. }
        | BindingKind::Method { trait_: parent, .. }
        | BindingKind::Op { effect: parent, .. } => Some(parent),
        // 判定の関数は data の名前で修飾する（`Shape.isCircle`）
        BindingKind::Tester { constructor } => match resolved.bindings.get(constructor)?.kind {
            BindingKind::Ctor { data, .. } => Some(data),
            BindingKind::Fn
            | BindingKind::BuiltinFn(_)
            | BindingKind::ImplFn { .. }
            | BindingKind::Const
            | BindingKind::Data
            | BindingKind::BuiltinType(_)
            | BindingKind::Alias
            | BindingKind::ExternalType
            | BindingKind::Record
            | BindingKind::Field { .. }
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
            | BindingKind::RefinementBinder => return None,
        },
        // 実装の中の関数は `<型クラス>[<型>].<関数>` の形で引く。局所の束縛は位置の形でだけ指す
        BindingKind::ImplFn { .. }
        | BindingKind::Module(_)
        | BindingKind::NamespaceRoot
        | BindingKind::TypeParam { .. }
        | BindingKind::EffectVar { .. }
        | BindingKind::RangeParam { .. }
        | BindingKind::Local(_)
        | BindingKind::RefinementBinder => return None,
    };
    match parent {
        None => Some((vec![binding.name.clone()], true)),
        Some(parent) => {
            let (mut path, _) = decl_path(resolved, parent, depth.saturating_add(1))?;
            path.push(binding.name.clone());
            Some((path, false))
        }
    }
}
