//! 名前解決（設計書 02-04）。AST を変更せず、表を出力する（02-01「Data between stages」）。
//! プログラム全体を一つの単位として解決する（02-01「Data between stages」）。

use std::collections::BTreeMap;

use crate::base::{BindingId, BindingMap, ModuleId, NodeId, NodeMap, Span};
use crate::builtin_catalog::BuiltinId;
use crate::diag::Diagnostic;
use crate::types::builtin::{BuiltinEffectId, BuiltinTypeId};

/// 束縛の種類（02-04「Bindings and tables」の束縛の種類の表）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BindingKind {
    /// トップレベルの関数（外部の関数の宣言を含む）
    Fn,
    /// `@builtin` を付けた本体のない関数。組み込みの関数の表の項目
    BuiltinFn(BuiltinId),
    /// 実装の中の関数。`impl_decl` は実装の宣言のノード番号
    ImplFn {
        impl_decl: NodeId,
    },
    Const,
    /// `data` の型
    Data,
    /// 組み込みの型（ソースに宣言の構文がない型）
    BuiltinType(BuiltinTypeId),
    /// 型の別名
    Alias,
    /// コンポーネントの resource に対応する外部の型
    ExternalType,
    Record,
    /// レコードのフィールド（フィールドを取り出す関数を兼ねる）。`index` は宣言の順の位置
    Field {
        record: BindingId,
        index: u32,
    },
    /// データ構成子。`tag` は型の宣言の中で 0 から数えた番号
    Ctor {
        data: BindingId,
        tag: u32,
    },
    /// データの構成子ごとに生成する判定の関数。`constructor` は判定する構成子の束縛。
    /// 利用者の data の宣言から作り、名前は data の名前で修飾して引く（`Shape.isCircle`）。
    Tester {
        constructor: BindingId,
    },
    Trait,
    /// 型クラスのメソッド。`index` は宣言の順の位置
    Method {
        trait_: BindingId,
        index: u32,
    },
    /// ソースで宣言したエフェクト（標準ライブラリのソースの組み込みのエフェクトを含む）
    Effect,
    /// ソースに宣言のないエフェクト（`State`・`IO.All`）
    BuiltinEffect(BuiltinEffectId),
    /// エフェクトの操作。`index` は宣言の順の位置
    Op {
        effect: BindingId,
        index: u32,
    },
    /// モジュール（import で付けた名前、prelude のモジュール）
    Module(ModuleId),
    /// 名前空間の根 `Benitoite`
    NamespaceRoot,
    /// 型パラメータ（型構成子を表すものを含む）。`owner` はそれを並べた宣言のノード番号、
    /// `index` はその宣言の型パラメータの並び（エフェクト変数を除く）の中の位置
    TypeParam {
        owner: NodeId,
        index: u32,
    },
    /// エフェクト変数。`index` はその宣言のエフェクト変数の並びの中の位置
    EffectVar {
        owner: NodeId,
        index: u32,
    },
    /// 範囲パラメータ。`owner` はそれを並べた宣言のノード番号、`index` はその宣言の
    /// 範囲パラメータ（`range R: path`）の並びの中の位置。型パラメータとは別の束縛の
    /// 種類とし、範囲の位置でだけ引く（設計書 02-04「Resolving scope arguments」）。
    RangeParam {
        owner: NodeId,
        index: u32,
    },
    /// 局所の束縛
    Local(LocalKind),
    /// 篩 `refinement(x: T) where p` の束縛名。その篩の述語の中だけで見える値の名前
    RefinementBinder,
}

/// 局所の束縛の種類。シャドーイングの規則（01-03「Shadowing」）と診断の文言に使う。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LocalKind {
    /// 関数・メソッド・操作の引数
    Param,
    LambdaParam,
    /// 束縛の文の左辺の変数（`bind`・`shadow`）
    BindVar,
    /// `match` の分岐のパターンの変数（リストのパターンの残りの変数を含む）
    PatternVar,
    /// `with` の束縛
    WithVar,
    /// `handle` の節の引数
    ClauseParam,
}

/// 束縛を宣言した場所。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeclSite {
    /// AST のノード（設計書 02-03「AST」）
    Node(NodeId),
    /// ソースのノードを持たない束縛（組み込みの表の項目（組み込みの型、`State`・`IO.All`、
    /// prelude のモジュール、`Benitoite`）と、data の宣言から生成する構成子の判定の関数）
    Table,
}

/// 束縛の表の項目（02-04「Bindings and tables」）。
#[derive(Clone, PartialEq, Debug)]
pub struct Binding {
    pub kind: BindingKind,
    pub name: String,
    /// 宣言したモジュール。`Benitoite` は標準ライブラリの根として prelude の最初のモジュールの ID を持つ
    pub module: ModuleId,
    pub decl: DeclSite,
    /// 名前の位置。組み込みの表のものは `None`
    pub span: Option<Span>,
    /// `public` だけを付けたか。局所の束縛と型パラメータは `false`。構成子・フィールド・メソッド・操作は、
    /// それを含む宣言の `public` と同じ
    pub public: bool,
    /// `public(package)` を付けたか。構成子・欄・メソッド・操作は包む宣言の値を受け継ぐ
    pub package: bool,
    /// Data/Record自身だけが持つ `@opaque` の印。構成子・欄は親型から引く。
    pub opaque: bool,
    /// `@deprecated` の文字列
    pub deprecated: Option<String>,
}

/// 名前解決の出力（02-04「Bindings and tables」）。
#[derive(Debug, Default)]
pub struct ResolveOutput {
    /// 通常の型・値ではない局所宣言と直接操作（02-05「Output」）。
    pub builder_decls: BindingMap<builders::BuilderDecl>,
    pub builder_binds: NodeMap<BindingId>,
    pub builder_calls: NodeMap<builders::BuilderCall>,
    /// 束縛の表: 束縛の番号 → 束縛
    pub bindings: BindingMap<Binding>,
    /// 参照の表: 名前を使う箇所のノード番号 → 束縛の番号。解決できなかった名前は載せない
    pub refs: NodeMap<BindingId>,
    /// 名前の種類を確認し正規化した範囲の式。起点は保持し、非 Top の注釈だけを載せる。
    pub scopes: NodeMap<crate::types::scope::expr::RangeExpr>,
    /// 宣言したノードのノード番号 → 束縛の番号
    pub decls: NodeMap<BindingId>,
    /// 公開の表: モジュール → そのモジュールのトップレベルの名前 → 束縛の番号。
    /// `public` を付けたものだけを載せる。構成子・フィールド・メソッドは型・レコード・型クラスの中の名前なので
    /// 載せない（型検査と脱糖は AST と束縛の種類から引く）
    pub exports: BTreeMap<ModuleId, BTreeMap<String, BindingId>>,
    /// prelude を隠した参照の表: 利用者の名前が prelude の名前を隠した参照のノード番号 → 隠された prelude の束縛
    pub prelude_shadowed: NodeMap<BindingId>,
    /// 標準ライブラリの名前の索引: `Benitoite` から始まる完全な名前（`"Benitoite.Option.Some"`、
    /// `"Benitoite.Map.fromList"`、`"Benitoite.IO.Console.Write"`）→ 束縛の番号。読んだ標準ライブラリの
    /// モジュールの公開した名前と、その中の構成子・フィールド・メソッド・操作を載せる。処理系が組み込みの
    /// 型・関数・エフェクトを綴りでなく名前空間の名前で照合するために使う（02-04「Storing standard library source」）
    pub stdlib_names: BTreeMap<String, BindingId>,
    /// 組み込みのエフェクトの操作の束縛 → 組み込みの関数の表の項目（設計書 02-04「Bindings and tables」）。
    /// 利用者のエフェクトの操作は載せない
    pub builtin_ops: BindingMap<BuiltinId>,
    /// 外部の関数の束縛 → 属性と照合の結果（設計書 03-10「Matching」）。
    /// 名前解決が属性を入れ、外部の関数の照合が spec を埋める。
    pub externals: BindingMap<crate::external_decl::ExternalDecl>,
    /// プログラムの入口: 実行を始めるモジュールのトップレベルの関数 `main`。なければ `None`
    /// （02-04「Declaration checks」の `main` の位置）
    pub main: Option<BindingId>,
    /// 誤りと警告（`@deprecated` の参照）
    pub diagnostics: Vec<Diagnostic>,
    /// 段ごとの参照の表: （修飾名のノード, 段の番号） → その段の束縛。参照の表 `refs` は最後の段の束縛だけを
    /// 持つので、途中の段（`Shape.Circle` の `Shape`、`Price.total` の `Price`）と、構築器の修飾名の先頭の段
    /// （`SB.append` の `SB`）をここに書く。コードの探索の検査（[`resolve_for_ide`]）のときだけ `Some` で、
    /// 呼び出し側は取り出してから残りの表を使う（`check`・`run`・`test` の名前解決は作らない）
    pub segment_refs: Option<BTreeMap<(NodeId, u32), BindingId>>,
}

use crate::base::{IdGen, SourceTable};
use crate::modules::{ModuleKind, ModuleTable};
use crate::syntax::ast::Module;

/// 二つのモジュールが同じパッケージに属するか（02-04「Name lookup」）。
/// 根、標準、依存の範囲を区別し、設定ファイルと存在しない ID は同じパッケージとみなさない。
pub fn same_package(modules: &ModuleTable, a: ModuleId, b: ModuleId) -> bool {
    let (Some(a), Some(b)) = (modules.get(a), modules.get(b)) else {
        return false;
    };
    match (a.kind, b.kind) {
        // 依存の依存を許さないため、先頭の依存別名で識別できる。
        (ModuleKind::Package, ModuleKind::Package) => a
            .name
            .0
            .first()
            .is_some_and(|name| Some(name) == b.name.0.first()),
        (ModuleKind::Entry | ModuleKind::User, ModuleKind::Entry | ModuleKind::User)
        | (ModuleKind::Prelude | ModuleKind::Stdlib, ModuleKind::Prelude | ModuleKind::Stdlib) => {
            true
        }
        _ => false,
    }
}

/// プログラム全体の名前を解決する（02-04「Resolution procedure」の手順 1〜6）。`asts` の添字はモジュールの ID の値。
/// 束縛の番号は `ids` から、トップレベルの宣言にはモジュールの ID の順に、各モジュールの中では宣言の順に振る。
/// 組み込みの型とエフェクトの束縛は、組み込みの表（`types::builtin`）から作る。
/// `sources` は読み込みの段のソースの表（`LoadOutput::sources`）。修正案の位置（行の先頭、行末の改行）を
/// 字句の span から求めるために、ソースの本文を読む。
/// 誤りがあっても出力を返す。呼び出し側は、診断に誤りが一つでもあれば型検査に進まない（02-01「Stage progression when errors are found」）。
pub fn resolve(
    modules: &ModuleTable,
    asts: &[Module],
    sources: &SourceTable,
    ids: &mut IdGen,
) -> ResolveOutput {
    let mut resolver = collect::Resolver::new(modules, asts, sources, ids);
    resolver.declarations();
    resolver.bodies();
    resolver.check_constants();
    resolver.out
}

/// コードの探索の検査のための名前解決。[`resolve`] と同じ表を作り、加えて段ごとの参照の表
/// （`ResolveOutput::segment_refs`）を作る。ほかの表と診断は [`resolve`] と同じである。
pub fn resolve_for_ide(
    modules: &ModuleTable,
    asts: &[Module],
    sources: &SourceTable,
    ids: &mut IdGen,
) -> ResolveOutput {
    let mut resolver = collect::Resolver::new(modules, asts, sources, ids);
    resolver.out.segment_refs = Some(BTreeMap::new());
    resolver.declarations();
    resolver.bodies();
    resolver.check_constants();
    resolver.out
}

// 宣言を読む道具も通常の名前解決と同じ import・可視性・循環の検査を使う
// （設計書 02-01「Declaration-only collection」）。本体の参照と定数の依存は辿らない。
pub(crate) fn resolve_declarations(
    modules: &ModuleTable,
    asts: &[Module],
    sources: &SourceTable,
    ids: &mut IdGen,
) -> ResolveOutput {
    let mut resolver = collect::Resolver::new(modules, asts, sources, ids);
    resolver.declarations();
    resolver.out
}

impl collect::Resolver<'_> {
    fn declarations(&mut self) {
        self.collect();
        self.imports();
        self.signatures();
        self.check_declarations();
    }
}

impl ResolveOutput {
    /// 標準ライブラリの名前を完全な名前（`"Benitoite.Option.Some"`）で引く。読んでいないモジュールの名前は `None`。
    pub fn stdlib(&self, full_name: &str) -> Option<BindingId> {
        self.stdlib_names.get(full_name).copied()
    }
    /// 名前を使う箇所のノードが指す束縛。
    pub fn binding_of_ref(&self, node: NodeId) -> Option<&Binding> {
        self.bindings.get(*self.refs.get(node)?)
    }
    /// 宣言 `owner`（関数・操作などのノード）の範囲パラメータの名前を、宣言の順に並べる。
    ///
    /// 範囲変数の番号は宣言ごとに振るので、型を表示する本体の宣言から名前を引く。診断と
    /// 実行時の値 `CheckError.expected` が同じ名前の表で型を表示するために共有する
    /// （設計書 03-06「Refinement」）。範囲で量化した実装のメソッドでは、実装の範囲パラメータが
    /// 範囲の番号の先頭を占めるので、実装の名前をメソッド自身の名前の前に並べる
    /// （設計書 01-06「Type classes (first release)」）。
    pub fn range_param_names(&self, owner: NodeId) -> Vec<String> {
        let own = self.declared_range_param_names(owner);
        let implementation = self
            .decls
            .get(owner)
            .and_then(|id| self.bindings.get(*id))
            .and_then(|binding| {
                if let BindingKind::ImplFn { impl_decl } = binding.kind {
                    Some(impl_decl)
                } else {
                    None
                }
            });
        match implementation {
            Some(impl_decl) => {
                let mut names = self.declared_range_param_names(impl_decl);
                names.extend(own);
                names
            }
            None => own,
        }
    }
    /// 宣言 `owner` 自身が宣言した範囲パラメータの名前を、宣言の順に並べる。
    fn declared_range_param_names(&self, owner: NodeId) -> Vec<String> {
        let mut names = self
            .bindings
            .iter()
            .filter_map(|(_, binding)| match binding.kind {
                BindingKind::RangeParam {
                    owner: declared,
                    index,
                } if declared == owner => Some((index, binding.name.clone())),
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
            })
            .collect::<Vec<_>>();
        names.sort_by_key(|(index, _)| *index);
        names.into_iter().map(|(_, name)| name).collect()
    }
}

// 段階を一つの値で渡し、公開の印の組み合わせを取り違えない
// （設計書 02-04「Bindings and tables」）。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    Private,
    Package,
    Public,
}
impl Level {
    fn of(public: bool, package: bool) -> Self {
        if public {
            Self::Public
        } else if package {
            Self::Package
        } else {
            Self::Private
        }
    }
}

pub mod builders;
mod checks;
mod collect;
mod imports;
mod lookup;
pub(crate) mod renames;
mod shadow;
pub(crate) mod suggest;
mod text;
mod walk;

#[cfg(any(test, feature = "test-hooks"))]
#[doc(hidden)]
pub mod test_support;
#[cfg(test)]
mod tests;

mod scope;
pub(crate) use scope::effect_arguments_diagnostic;
