//! 操作の対象（`<target>`）を宣言に引き当て、記号の欄を作る。
//!
//! 名前の形は全てのプログラムから引き、位置の形は対象のファイルを読んだプログラムのうち正とする
//! プログラム（[`program_for_file`]）で引く。修飾名の途中の段と呼び出しの引数のラベルは、段ごとの
//! 参照の表と呼び出しの計画から束縛を決める（[`site_binding`]）。

use crate::base::{BindingId, Span};
use crate::resolve::{BindingKind, ResolveOutput};

use super::impls::resolve_impl_function;
use super::position::{PositionResolution, resolve_position};
use super::references::site_binding;
use super::snapshot::{
    DEPENDENCY_KEY_PREFIX, FileKey, STDLIB_KEY_PREFIX, Snapshot, program_for_file,
};
use super::symbols::{
    Candidate, DeclKey, NameResolution, SymbolName, binding_candidate, declaration_key,
    dependency_declaration_key, kind_name, resolve_name, stdlib_root_key, symbol_name,
    unresolved_impl_program, unresolved_program,
};
use super::target::TargetSpec;

/// 対象が当たった宣言。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Target {
    pub candidate: Candidate,
    pub key: DeclKey,
}

/// 対象を引けなかった理由。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TargetError {
    /// 名前が見つからない（`notFound`）
    NotFound,
    /// 一つに決まらない（`ambiguous`）。名前の形は宣言の候補、行の形は行の名前の候補の宣言
    Ambiguous(Vec<Candidate>),
    /// 位置に名前が無い（`noNameAtPosition`）
    NoName,
    /// 行か列がファイルの外（`noNameAtPosition`）
    OutsideFile,
    /// 位置の形の対象のファイルを読んだプログラムが名前解決まで進まなかった。名前の形の対象では、名前解決まで
    /// 進んだプログラムが無いか、名前解決の前で止まったプログラムの構文の木に当たる宣言（実装の中の関数の形では
    /// 実装の関数）がある（`checkError`。誤りの種類は `checkStopped`）
    Unresolved,
    /// 位置に名前はあるが、宣言の束縛を持たない（`import` のモジュールのパスの段など。`notFound`）
    NoBinding,
    /// 名前の形として読めない字面、またはファイルだけの位置の形（`notFound`）
    Malformed,
}

/// 対象を宣言に引き当てる。位置の形の対象は、呼び出し側がワークスペースのファイルの鍵 `file_key` に
/// 引き当て、そのファイルがモジュールのファイルか（`module_file`）を渡す。
pub fn resolve_target(
    snapshots: &[Snapshot],
    spec: &TargetSpec,
    file_key: Option<&str>,
    module_file: bool,
) -> Result<Target, TargetError> {
    let candidate = match spec {
        TargetSpec::Name { segments } => found_name(resolve_name(snapshots, segments), || {
            unresolved_program(snapshots, segments).is_some()
        })?,
        TargetSpec::ImplFunction {
            class,
            ty,
            function,
        } => found_name(
            resolve_impl_function(snapshots, class, ty, function),
            || unresolved_impl_program(snapshots, class, function).is_some(),
        )?,
        TargetSpec::Position { line, column, .. } => {
            let key = file_key.ok_or(TargetError::Unresolved)?;
            let snapshot =
                program_for_file(snapshots, key, module_file).ok_or(TargetError::Unresolved)?;
            let number = snapshots
                .iter()
                .position(|other| std::ptr::eq(other, snapshot))
                .ok_or(TargetError::Unresolved)?;
            match resolve_position(snapshot, key, *line, *column) {
                PositionResolution::Name { site, binding } => {
                    let (index, resolved, types) =
                        tables(snapshot).ok_or(TargetError::Unresolved)?;
                    let binding = site_binding(index, resolved, types, &site, binding)
                        .ok_or(TargetError::NoBinding)?;
                    binding_candidate(snapshots, number, binding).ok_or(TargetError::NoBinding)?
                }
                PositionResolution::NoName => return Err(TargetError::NoName),
                PositionResolution::OutsideFile => return Err(TargetError::OutsideFile),
                PositionResolution::Unavailable => return Err(TargetError::Unresolved),
                PositionResolution::Ambiguous(sites) => {
                    let (index, resolved, types) =
                        tables(snapshot).ok_or(TargetError::Unresolved)?;
                    let candidates = sites
                        .iter()
                        .filter_map(|site| {
                            let binding = site_binding(index, resolved, types, site, None)
                                .or_else(|| {
                                    site.node.and_then(|node| resolved.decls.get(node).copied())
                                })?;
                            binding_candidate(snapshots, number, binding)
                        })
                        .collect();
                    return Err(TargetError::Ambiguous(candidates));
                }
            }
        }
        TargetSpec::File { .. } | TargetSpec::Malformed => return Err(TargetError::Malformed),
    };
    let key = declaration_key(snapshots, &candidate).ok_or(TargetError::NotFound)?;
    Ok(Target { candidate, key })
}

// 名前の形の対象の引き当て。名前の解決の前で止まったプログラムの宣言は名前の表に無いので、見つからないときは、
// 見つからないことと検査が止まったこと（`stopped`。`unresolved_program`・`unresolved_impl_program`）を区別する。
fn found_name(
    resolution: NameResolution,
    stopped: impl FnOnce() -> bool,
) -> Result<Candidate, TargetError> {
    match resolution {
        NameResolution::NotFound if stopped() => Err(TargetError::Unresolved),
        NameResolution::Found(_) | NameResolution::NotFound | NameResolution::Ambiguous(_) => {
            found(resolution)
        }
    }
}

fn found(resolution: NameResolution) -> Result<Candidate, TargetError> {
    match resolution {
        NameResolution::Found(candidate) => Ok(candidate),
        NameResolution::NotFound => Err(TargetError::NotFound),
        NameResolution::Ambiguous(candidates) => Err(TargetError::Ambiguous(candidates)),
    }
}

// プログラムの展開の前の索引・名前解決の出力・型検査の出力（型検査まで進んだときだけ）。
pub(super) fn tables(
    snapshot: &Snapshot,
) -> Option<(
    &super::index::PreExpansionIndex,
    &ResolveOutput,
    Option<&crate::typeck::TypeckOutput>,
)> {
    let stages = snapshot.result.ide.as_ref()?;
    let index = stages.index.as_ref()?;
    match (&snapshot.result.program, &stages.partial) {
        (Some(program), _) => Some((index, &program.resolved, Some(&program.types))),
        (None, Some(partial)) => Some((index, partial.resolved.as_ref()?, partial.types.as_ref())),
        (None, None) => None,
    }
}

/// 記号の公開の水準（`visibility` の欄）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Visibility {
    Private,
    Package,
    Public,
}

impl Visibility {
    pub fn as_str(self) -> &'static str {
        match self {
            Visibility::Private => "private",
            Visibility::Package => "package",
            Visibility::Public => "public",
        }
    }

    /// ソースに書く形（`private` は書かない水準の名前）。テキストの形式の見出しに使う。
    pub fn written(self) -> &'static str {
        match self {
            Visibility::Private => "private",
            Visibility::Package => "public(package)",
            Visibility::Public => "public",
        }
    }
}

/// 記号の欄のうち、位置の表示を除くもの。位置は CLI が表示のパスで描く。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Symbol {
    pub name: String,
    /// 名前の形の対象として書ける修飾名と、そのモジュールの名前。名前の形で引けない束縛（局所の束縛・
    /// 実装の中の関数）は束縛の名前だけで、モジュールは `None`
    pub names: SymbolName,
    pub kind: &'static str,
    /// 宣言のファイルの鍵。標準ライブラリの根の直下の名前は `stdlib:Benitoite`
    pub file: FileKey,
    pub visibility: Visibility,
    pub opaque: bool,
    /// 名前の範囲。ソースの位置を持たない束縛は `None`
    pub span: Option<Span>,
    /// 判定の関数の元の構成子の名前の範囲
    pub derived_from: Option<Span>,
    /// 宣言を読んだプログラムの番号（位置を描くソースを持つ）
    pub snapshot: usize,
    /// 宣言のファイルを書き換えられないか（標準ライブラリと依存のパッケージ）
    pub read_only: bool,
    /// ドキュメントコメント
    pub doc: Option<String>,
    /// 宣言の頭（[`super::declaration::signature_at`]）。宣言の構文を持たない束縛は `None`
    pub signature: Option<String>,
    /// 宣言したエフェクトの正規の名前（[`super::declaration::declared_effects`]）。関数でない束縛と、
    /// 型検査の表の無いプログラムは `None`
    pub effects: Option<Vec<String>>,
}

/// 宣言の候補から記号の欄を作る。束縛は、宣言のファイルを正とするプログラムで引き直す
/// （候補を作ったプログラムが宣言のファイルの途中で止まっていても、先へ進んだプログラムの表で答える）。
pub fn symbol(snapshots: &[Snapshot], candidate: &Candidate) -> Option<Symbol> {
    let candidate = best_candidate(snapshots, candidate);
    let snapshot = snapshots.get(candidate.snapshot)?;
    let resolved = resolved_of(snapshot)?;
    let binding = resolved.bindings.get(candidate.binding)?;
    let file = if candidate.key == stdlib_root_key() {
        FileKey::Plain(candidate.key.clone())
    } else {
        snapshot
            .file_key(binding.module.file())
            .cloned()
            .unwrap_or_else(|| FileKey::Plain(candidate.key.clone()))
    };
    let read_only = match &file {
        FileKey::Plain(key) => key.starts_with(STDLIB_KEY_PREFIX),
        FileKey::Dependency(_) => true,
    };
    let names = symbol_name(snapshots, &candidate).unwrap_or_else(|| SymbolName {
        module: None,
        qualified: binding.name.clone(),
    });
    let visibility = if binding.public {
        Visibility::Public
    } else if binding.package {
        Visibility::Package
    } else {
        Visibility::Private
    };
    let mut found = Symbol {
        name: binding.name.clone(),
        names,
        kind: kind_name(binding.kind),
        file,
        visibility,
        opaque: opaque(resolved, candidate.binding),
        span: candidate.span,
        derived_from: candidate.derived_from,
        snapshot: candidate.snapshot,
        read_only,
        doc: None,
        signature: None,
        effects: None,
    };
    found.doc = documentation(snapshots, &found).or_else(|| number_type_doc(binding, &found));
    // ソースの宣言の頭。ソースに宣言の無い組み込みの関数と操作（構築器の操作と `Failure.raise`）は、
    // 同梱の Skill の文書と同じ表示
    found.signature = found
        .span
        .and_then(|span| {
            let source = snapshot.result.sources.get(span.file)?;
            let text = std::str::from_utf8(source.text()).ok()?;
            super::declaration::signature_at(asts_of(snapshot)?, text, span)
        })
        .or_else(|| {
            let builtin = matches!(
                binding.kind,
                BindingKind::BuiltinFn(_) | BindingKind::Op { .. }
            );
            if !builtin || found.span.is_some() {
                return None;
            }
            found
                .names
                .module
                .as_deref()
                .and_then(|module| super::declaration::builtin_signature(module, &binding.name))
        });
    found.effects = if declares_effects(binding.kind) {
        types_of(snapshot).and_then(|types| {
            super::declaration::declared_effects(types, resolved, candidate.binding, |effect| {
                let effect = binding_candidate(snapshots, candidate.snapshot, effect)?;
                Some(symbol_name(snapshots, &effect)?.qualified)
            })
        })
    } else {
        None
    };
    Some(found)
}

// ソースに宣言の無い数値型（`Benitoite.Integer` の `Integer`）の説明: 同梱の Skill の文書の「Type」の節と
// 同じ段落を、空の行で区切って並べる。ほかの束縛は `None`。
fn number_type_doc(binding: &crate::resolve::Binding, found: &Symbol) -> Option<String> {
    if !matches!(binding.kind, BindingKind::BuiltinType(_)) {
        return None;
    }
    let module = found.names.module.as_deref()?.strip_prefix("Benitoite.")?;
    let path: Vec<&str> = module.split('.').collect();
    let names = super::declaration::number_type_names(&path)?;
    Some(super::declaration::number_type_paragraphs(module, names).join("\n\n"))
}

// 記号の `effects` を埋める束縛の種類（関数・組み込みの関数・実装の中の関数・型クラスのメソッド・
// エフェクトの操作）。操作の宣言の型は、所属するエフェクト（`Failure.raise` は `Failure.Fail[E]`）を持つ。
fn declares_effects(kind: BindingKind) -> bool {
    match kind {
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Method { .. }
        | BindingKind::Op { .. } => true,
        BindingKind::Const
        | BindingKind::Data
        | BindingKind::BuiltinType(_)
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
        | BindingKind::Field { .. }
        | BindingKind::Ctor { .. }
        | BindingKind::Tester { .. }
        | BindingKind::Trait
        | BindingKind::Effect
        | BindingKind::BuiltinEffect(_)
        | BindingKind::Module(_)
        | BindingKind::NamespaceRoot
        | BindingKind::TypeParam { .. }
        | BindingKind::EffectVar { .. }
        | BindingKind::RangeParam { .. }
        | BindingKind::Local(_)
        | BindingKind::RefinementBinder => false,
    }
}

pub(super) fn types_of(snapshot: &Snapshot) -> Option<&crate::typeck::TypeckOutput> {
    if let Some(program) = &snapshot.result.program {
        return Some(&program.types);
    }
    snapshot
        .result
        .ide
        .as_ref()?
        .partial
        .as_ref()?
        .types
        .as_ref()
}

// 宣言のファイルを正とするプログラムの、同じ宣言の候補。見つからなければ元の候補。
pub(super) fn best_candidate(snapshots: &[Snapshot], candidate: &Candidate) -> Candidate {
    let Some(key) = declaration_key(snapshots, candidate) else {
        return candidate.clone();
    };
    let Some(best) = program_for_declaration(snapshots, &candidate.key) else {
        return candidate.clone();
    };
    let Some(number) = snapshots.iter().position(|other| std::ptr::eq(other, best)) else {
        return candidate.clone();
    };
    if number == candidate.snapshot {
        return candidate.clone();
    }
    let Some(resolved) = resolved_of(best) else {
        return candidate.clone();
    };
    resolved
        .bindings
        .iter()
        .filter(|(_, found)| {
            found.span.is_none()
                || found.span.map(|span| span.start.0) == candidate.span.map(|span| span.start.0)
        })
        .find_map(|(binding, _)| {
            let other = binding_candidate(snapshots, number, binding)?;
            (declaration_key(snapshots, &other).as_ref() == Some(&key)).then_some(other)
        })
        .unwrap_or_else(|| candidate.clone())
}

/// 宣言のファイルの鍵 `key`（[`Candidate::key`]）についての答えに使うプログラム。ワークスペースと標準ライブラリの
/// モジュールのファイルは [`program_for_file`] で選ぶ。標準ライブラリの根の直下の名前（`stdlib:Benitoite`）は
/// 全てのプログラムが読むので全てのプログラムから、依存のパッケージのファイル（`dep:` の鍵）はそのファイルを
/// 読んだプログラムから、検査が一番先の段まで進んだプログラムを選ぶ。同じ段なら仮の入口を選ぶ。
pub fn program_for_declaration<'a>(snapshots: &'a [Snapshot], key: &str) -> Option<&'a Snapshot> {
    let best = |readers: Vec<&'a Snapshot>| {
        readers
            .into_iter()
            .fold(None, |best: Option<&'a Snapshot>, snapshot| match best {
                None => Some(snapshot),
                Some(current) => {
                    let better = snapshot.stage() > current.stage()
                        || (snapshot.stage() == current.stage()
                            && snapshot.entry.is_none()
                            && current.entry.is_some());
                    Some(if better { snapshot } else { current })
                }
            })
    };
    if key == stdlib_root_key() {
        return best(
            snapshots
                .iter()
                .filter(|snapshot| resolved_of(snapshot).is_some())
                .collect(),
        );
    }
    if key.starts_with(DEPENDENCY_KEY_PREFIX) {
        return best(
            snapshots
                .iter()
                .filter(|snapshot| {
                    snapshot.keys.values().any(|file| match file {
                        FileKey::Dependency(dependency) => {
                            dependency_declaration_key(dependency) == key
                        }
                        FileKey::Plain(_) => false,
                    })
                })
                .collect(),
        );
    }
    let module_file = !snapshots
        .iter()
        .any(|snapshot| snapshot.entry.as_deref() == Some(key));
    program_for_file(snapshots, key, module_file)
}

pub(super) fn resolved_of(snapshot: &Snapshot) -> Option<&ResolveOutput> {
    if let Some(program) = &snapshot.result.program {
        return Some(&program.resolved);
    }
    snapshot
        .result
        .ide
        .as_ref()?
        .partial
        .as_ref()?
        .resolved
        .as_ref()
}

// `@opaque` を付けた型か。印を持つのは data と record の宣言だけで、構成子・欄を含むほかの束縛は偽にする
// （`@opaque` は型の中身を隠す印で、構成子と欄の公開の範囲を変えない）。
fn opaque(resolved: &ResolveOutput, id: BindingId) -> bool {
    let Some(binding) = resolved.bindings.get(id) else {
        return false;
    };
    match binding.kind {
        BindingKind::Data | BindingKind::Record => binding.opaque,
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Const
        | BindingKind::BuiltinType(_)
        | BindingKind::Alias
        | BindingKind::ExternalType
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

/// 宣言の範囲: ドキュメントコメント（あれば）の始めから宣言の終わりまで。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DeclarationRange {
    pub start: crate::base::BytePos,
    pub end: crate::base::BytePos,
}

/// 記号の宣言の範囲。トップレベルの宣言と、構成子・欄・メソッド・操作・実装の中の関数は、ドキュメント
/// コメントを含む宣言の全体、ほかの束縛（局所の束縛、引数）は名前の範囲とする。ソースの位置を持たない
/// 束縛は `None`。
pub fn declaration_range(snapshots: &[Snapshot], symbol: &Symbol) -> Option<DeclarationRange> {
    let span = symbol.span?;
    let snapshot = snapshots.get(symbol.snapshot)?;
    Some(match find_declaration(asts_of(snapshot)?, span) {
        Some((doc, whole)) => DeclarationRange {
            start: doc.map_or(whole.start, |doc| doc.span.start.min(whole.start)),
            end: whole.end,
        },
        None => DeclarationRange {
            start: span.start,
            end: span.end,
        },
    })
}

/// 記号のドキュメントコメント（`///` の本文を結合し、[`doc_text`] で整えたもの）。宣言のノードを持たない束縛と、説明の無い
/// 宣言は `None`。
pub fn documentation(snapshots: &[Snapshot], symbol: &Symbol) -> Option<String> {
    let span = symbol.span?;
    let snapshot = snapshots.get(symbol.snapshot)?;
    let (doc, _) = find_declaration(asts_of(snapshot)?, span)?;
    doc.map(|doc| doc_text(&doc.text))
}

/// ドキュメントコメントの本文の表示。接頭辞直後の一空白だけを除き、例や期待出力の字下げを保つ
/// （設計書 02-02「Position mapping for doc comments」）。同梱の Skill の標準ライブラリの文書の生成も使う。
pub fn doc_text(text: &str) -> String {
    text.lines()
        .map(|line| line.strip_prefix(' ').unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

pub(super) fn asts_of(snapshot: &Snapshot) -> Option<&[crate::syntax::ast::Module]> {
    match (&snapshot.result.program, snapshot.result.ide.as_ref()) {
        (Some(program), _) => Some(&program.asts),
        (None, Some(stages)) => Some(&stages.partial.as_ref()?.asts),
        (None, None) => None,
    }
}

/// 名前の範囲が `span` の宣言（トップレベルの宣言と、構成子・欄・メソッド・操作・実装の中の関数）の
/// ドキュメントコメントと全体の範囲。
pub(super) fn find_declaration(
    asts: &[crate::syntax::ast::Module],
    span: Span,
) -> Option<(Option<&crate::syntax::ast::DocComment>, Span)> {
    use crate::syntax::ast::Item;
    let contains =
        |whole: Span| whole.file == span.file && whole.start <= span.start && span.end <= whole.end;
    let top = asts
        .iter()
        .filter(|module| module.file == span.file)
        .flat_map(|module| &module.decls)
        .find(|top| contains(top.span))?;
    let member = match &top.item {
        Item::Data(decl) => decl
            .variants
            .iter()
            .find(|variant| variant.name.span == span)
            .map(|variant| (variant.doc.as_ref(), variant.span)),
        Item::Record(decl) => decl
            .fields
            .iter()
            .find(|field| field.name.span == span)
            .map(|field| (field.doc.as_ref(), field.span)),
        Item::Trait(decl) => decl
            .methods
            .iter()
            .find(|method| method.name.span == span)
            .map(|method| (method.doc.as_ref(), method.span)),
        Item::Effect(decl) => decl
            .ops
            .iter()
            .find(|op| op.name.span == span)
            .map(|op| (op.doc.as_ref(), op.span)),
        Item::Impl(decl) => decl
            .fns
            .iter()
            .find(|function| function.decl.name.span == span)
            .map(|function| (function.doc.as_ref(), function.decl.span)),
        Item::Fn(_) | Item::Const(_) | Item::Alias(_) | Item::ExternalType(_) | Item::Error(_) => {
            None
        }
    };
    member.or_else(|| (top_name(&top.item) == Some(span)).then_some((top.doc.as_ref(), top.span)))
}

// トップレベルの宣言の名前の範囲。
fn top_name(item: &crate::syntax::ast::Item) -> Option<Span> {
    use crate::syntax::ast::Item;
    match item {
        Item::Fn(decl) => Some(decl.name.span),
        Item::Const(decl) => Some(decl.name.span),
        Item::Data(decl) => Some(decl.name.span),
        Item::Alias(decl) => Some(decl.name.span),
        Item::ExternalType(decl) => Some(decl.name.span),
        Item::Record(decl) => Some(decl.name.span),
        Item::Trait(decl) => Some(decl.name.span),
        Item::Effect(decl) => Some(decl.name.span),
        Item::Impl(_) | Item::Error(_) => None,
    }
}
