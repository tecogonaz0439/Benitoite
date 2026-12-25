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
//!   完全な名前に当たるものが無いときだけ、モジュールの名前を最後の段だけにした字面（`Price.total`）を探す。
//! - 修飾しない名前: ワークスペースのファイルのトップレベルの宣言だけから探す。構成子・フィールド・
//!   メソッド・操作・判定の関数、局所の束縛、標準ライブラリと依存のパッケージの宣言は探さない。

use std::collections::BTreeMap;

use crate::base::{BindingId, FileId, Span};
use crate::modules::{ModuleKind, ModuleTable};
use crate::resolve::{BindingKind, ResolveOutput};

use super::snapshot::{Snapshot, program_for_file};

/// 名前の形の対象に当たった宣言一つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Candidate {
    /// 答えに使うプログラムの添字（`snapshots` の中の位置）
    pub snapshot: usize,
    pub binding: BindingId,
    /// 宣言したモジュールのファイルの鍵。標準ライブラリは `stdlib:` で始まる
    pub key: String,
    /// 宣言の名前の位置。組み込みの表の宣言と判定の関数（`Shape.isCircle`）は名前の位置を持たないので
    /// `None`（記号の `location: null`）
    pub span: Option<Span>,
    /// 名前をほかの宣言から作った束縛（判定の関数）の、元の宣言（構成子）の名前の位置
    /// （記号の `derivedFrom`）。ほかの束縛では `None`
    pub derived_from: Option<Span>,
}

/// 宣言を一つに数える鍵。プログラムごとに違う番号は使わない（設計の 3.1 節の束縛の鍵）。
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum DeclKey {
    /// 名前の位置を持つ宣言: ファイルの鍵と名前の始まりのバイトの位置
    Node { key: String, start: u32 },
    /// 名前の位置を持たない宣言（組み込みの型・エフェクト・`Failure.raise`、判定の関数）:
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
            let Some(key) = keys.get(&found.module.file()) else {
                continue;
            };
            let candidate = Candidate {
                snapshot: index,
                binding,
                key: (*key).to_owned(),
                span: found.span,
                derived_from: derived_from(resolved, binding),
            };
            let Some(place) = key_of(modules, resolved, binding, &candidate.key, &name.decl) else {
                continue;
            };
            // 同じ宣言は、そのファイルについて答えに使うプログラムの束縛で一つに数える
            let module_file = !entries.contains(&candidate.key.as_str());
            let preferred = program_for_file(snapshots, &candidate.key, module_file)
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

/// 名前の形の対象に当たった宣言の、宣言を一つに数える鍵。
pub fn declaration_key(snapshots: &[Snapshot], candidate: &Candidate) -> Option<DeclKey> {
    let (modules, resolved) = tables(snapshots.get(candidate.snapshot)?)?;
    let binding = resolved.bindings.get(candidate.binding)?;
    let decl = match decl_path(resolved, candidate.binding, 0) {
        Some((decl, _)) => decl,
        None => vec![binding.name.clone()],
    };
    key_of(modules, resolved, candidate.binding, &candidate.key, &decl)
}

// 名前の位置を持つ宣言はファイルの鍵と位置で、持たない宣言はモジュールの名前・宣言の名前の段・種類で数える。
fn key_of(
    modules: &ModuleTable,
    resolved: &ResolveOutput,
    id: BindingId,
    file_key: &str,
    decl: &[String],
) -> Option<DeclKey> {
    let binding = resolved.bindings.get(id)?;
    Some(match binding.span {
        Some(span) => DeclKey::Node {
            key: file_key.to_owned(),
            start: span.start.0,
        },
        None => DeclKey::Table {
            module: modules.get(binding.module)?.name.dotted(),
            name: decl.join("."),
            kind: kind_name(binding.kind),
        },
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

/// 束縛の種類の名前（記号の `kind` の欄。設計の 1.1 節の「記号」）。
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

enum Match {
    Exact,
    Short,
    No,
}

/// 宣言の名前の引き方。
struct QualifiedName {
    /// モジュールの名前の段（入口のファイルは空）
    module: Vec<String>,
    /// モジュールの中の宣言の名前の段（`Shape.Circle` なら二つ）
    decl: Vec<String>,
    /// 標準ライブラリの宣言か（`Benitoite.` を省ける）
    stdlib: bool,
    /// ワークスペースのファイルのトップレベルの宣言か（修飾しない名前で引ける）
    top_level: bool,
}

impl QualifiedName {
    fn matches(&self, segments: &[String]) -> Match {
        if segments.len() == 1 {
            return if self.top_level && self.decl == segments {
                Match::Exact
            } else {
                Match::No
            };
        }
        let full: Vec<&str> = self
            .module
            .iter()
            .chain(&self.decl)
            .map(String::as_str)
            .collect();
        let written: Vec<&str> = segments.iter().map(String::as_str).collect();
        if full == written || (self.stdlib && full.get(1..) == Some(written.as_slice())) {
            return Match::Exact;
        }
        // モジュールの名前を最後の段だけにした字面（`Price.total`）
        if !self.stdlib && self.module.len() > 1 {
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
                top_level,
            },
        ));
    }
    for (name, id) in &resolved.stdlib_names {
        let segments: Vec<String> = name.split('.').map(str::to_owned).collect();
        names.push((
            *id,
            QualifiedName {
                module: Vec::new(),
                decl: segments,
                stdlib: true,
                top_level: false,
            },
        ));
    }
    names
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
