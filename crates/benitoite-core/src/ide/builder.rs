//! ソースに通常の宣言の無い構築器の型と専用の操作（`StringBuilder`・`StringBuilder.append`）の記号。
//!
//! 構築器の型と専用の操作は束縛を持たない（名前解決は修飾名の先頭の段だけを `import` の束縛に解決し、専用の
//! 呼び出しを構築器の表に書く）。`definition` と `hover` は、名前の段と組み込みの契約から記号を作り、
//! `doc` と同じシグネチャ（[`super::declaration::builder_signatures`]）と説明を示す。

use crate::modules::ModuleKind;
use crate::prelude::STDLIB;
use crate::resolve::BindingKind;
use crate::resolve::builders::BuilderClass;

use super::hover::{Hover, HoverType, file_program};
use super::index::{NamePart, NameSite, Role};
use super::position::{PositionResolution, resolve_position};
use super::query::{Symbol, Visibility, tables};
use super::snapshot::{FileKey, STDLIB_KEY_PREFIX, Snapshot, module_table};
use super::symbols::SymbolName;

/// 構築器の名前の当たり。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuilderName {
    /// 構築器の型（`bind b: StringBuilder <- ...` の注釈の `StringBuilder`）
    Type(BuilderClass),
    /// 専用の操作（`StringBuilder.append`）。名前は契約の名前
    Operation(BuilderClass, &'static str),
}

/// 位置の形の対象（列あり）が構築器の型か専用の操作の名前に当たれば、答えに使うプログラムの番号と当たりを
/// 返す。注釈の型の名前は、名前解決が先頭の段として `import` の束縛に結ぶので、ここで先に見分ける。
/// 修飾名の先頭の段（`SB.append` の `SB`）は `import` の名前のままとし、`None` を返す。
pub fn builder_at(
    snapshots: &[Snapshot],
    key: &str,
    module_file: bool,
    line: u32,
    column: u32,
) -> Option<(usize, BuilderName)> {
    let number = file_program(snapshots, key, module_file)?;
    let snapshot = snapshots.get(number)?;
    let PositionResolution::Name { site, .. } = resolve_position(snapshot, key, line, Some(column))
    else {
        return None;
    };
    builder_at_site(snapshot, &site).map(|found| (number, found))
}

fn builder_at_site(snapshot: &Snapshot, site: &NameSite) -> Option<BuilderName> {
    let node = site.node?;
    let NamePart::Segment { index, last: true } = site.part else {
        return None;
    };
    let (names, resolved, _) = tables(snapshot)?;
    // 先頭の段の束縛。名前解決は構築器の名前の先頭の段を、一段の名前（注釈の `SB`）でも段ごとの参照の表に
    // 書く（`record_builder_head`）
    let head = names.segments().get(&(node, 0)).copied()?;
    let BindingKind::Module(module) = resolved.bindings.get(head)?.kind else {
        return None;
    };
    // 構築器のモジュールの見分け方は、名前解決（`builder_special`）と同じにする
    // （ほかに、モジュールの名前が二段であることも確かめる）
    let info = module_table(&snapshot.result)?.get(module)?;
    let [root, name] = info.name.0.as_slice() else {
        return None;
    };
    if info.kind != ModuleKind::Stdlib || root != "Benitoite" {
        return None;
    }
    let class = BuilderClass::named(name)?;
    // 型は型の注釈の名前、操作は呼び出しか値の名前だけとする（型の注釈やパターンに誤って書いた
    // `StringBuilder.append` は操作として答えない）
    let role = names.role(node);
    match index {
        0 => (role == Some(Role::Type)).then_some(BuilderName::Type(class)),
        1 if matches!(role, Some(Role::Call | Role::Value)) => {
            let source = snapshot.result.sources.get(site.span.file)?;
            let start = usize::try_from(site.span.start.0).ok()?;
            let end = usize::try_from(site.span.end.0).ok()?;
            let text = std::str::from_utf8(source.text().get(start..end)?).ok()?;
            operation(class, text)
        }
        _ => None,
    }
}

/// 名前の形の対象の段（`StringBuilder.append`・`Benitoite.StringBuilder.append`、型は `StringBuilder`・
/// `Benitoite.StringBuilder`・`Benitoite.StringBuilder.StringBuilder`）が構築器の名前なら、その当たり。
/// ワークスペースの宣言を先に引き、見つからなかったときだけ使う。
pub fn builder_named(segments: &[String]) -> Option<BuilderName> {
    let rest = match segments.split_first() {
        Some((first, rest)) if first == "Benitoite" => rest,
        _ => segments,
    };
    match rest {
        [name] => BuilderClass::named(name).map(BuilderName::Type),
        [module, name] => {
            let class = BuilderClass::named(module)?;
            if name == class.module() {
                Some(BuilderName::Type(class))
            } else {
                operation(class, name)
            }
        }
        _ => None,
    }
}

fn operation(class: BuilderClass, name: &str) -> Option<BuilderName> {
    class
        .operations()
        .iter()
        .find(|contract| contract.name == name)
        .map(|contract| BuilderName::Operation(class, contract.name))
}

/// 構築器の名前を読んだプログラムの番号。構築器のモジュールを読んだ最初のプログラムで、どのプログラムも
/// 読まなければ `None`（ほかの宣言と同じく、名前の形の対象はプログラムが読んだモジュールだけを見る）。
pub fn builder_program(snapshots: &[Snapshot], found: BuilderName) -> Option<usize> {
    let key = module_key(class_of(found));
    snapshots.iter().position(|snapshot| snapshot.reads(&key))
}

fn class_of(found: BuilderName) -> BuilderClass {
    match found {
        BuilderName::Type(class) | BuilderName::Operation(class, _) => class,
    }
}

fn module_key(class: BuilderClass) -> String {
    format!("{STDLIB_KEY_PREFIX}Benitoite.{}", class.module())
}

/// 構築器の名前の記号。ソースの位置を持たない（`location: null`）。型は `builtinType` で、説明に構築器の
/// モジュールの `//!` の説明を持つ。専用の操作は `builtinFunction` で、`doc` と同じシグネチャと、空のエフェクト
/// を持つ（専用の操作はエフェクトを足さない）。`snapshot` は答えに使うプログラムの番号。
pub fn builder_symbol(snapshot: usize, found: BuilderName) -> Symbol {
    let class = class_of(found);
    let module = format!("Benitoite.{}", class.module());
    let (name, kind, doc, signature, effects) = match found {
        BuilderName::Type(class) => (
            class.module(),
            "builtinType",
            STDLIB
                .iter()
                .find(|source| !source.unofficial && source.path == [class.module()])
                .and_then(|source| super::declaration::module_doc(source.text)),
            None,
            None,
        ),
        BuilderName::Operation(class, name) => (
            name,
            "builtinFunction",
            None,
            super::declaration::builder_operations(&[class.module()])
                .into_iter()
                .zip(super::declaration::builder_signatures(&[class.module()]))
                .find(|(operation, _)| *operation == name)
                .map(|(_, signature)| signature),
            // 専用の操作はエフェクトを足さない（設計書 01-06）
            Some(Vec::new()),
        ),
    };
    Symbol {
        name: name.to_owned(),
        names: SymbolName {
            module: Some(module.clone()),
            qualified: format!("{module}.{name}"),
        },
        kind,
        file: FileKey::Plain(module_key(class)),
        visibility: Visibility::Public,
        opaque: false,
        span: None,
        derived_from: None,
        snapshot,
        read_only: true,
        doc,
        signature,
        effects,
    }
}

/// 構築器の名前の `hover`。値の型を持たない名前として示し（型の行を出さない）、専用の操作はシグネチャと
/// エフェクトを示す。
pub fn builder_hover(symbol: Symbol) -> Hover {
    Hover {
        expression: None,
        ty: HoverType::None,
        type_arguments: Vec::new(),
        effects: symbol.effects.clone(),
        predicate: None,
        doc: symbol.doc.clone(),
        local: None,
        snapshot: symbol.snapshot,
        symbol: Some(symbol),
    }
}
