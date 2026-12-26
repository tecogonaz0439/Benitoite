//! `hover`: 位置の名前か式の、種類・型・エフェクト・篩の述語・ドキュメントコメント。
//!
//! 名前の位置では記号を示す。型は、名前を使う所（名前の式）なら使う所の具体化した型、局所の束縛なら
//! 束縛した型（関係を加えた束縛の型があればそれ）、ほかは宣言の型とする。名前でない式の位置では、
//! 展開の前の索引から位置を覆う一番内側の式を引き、その式の型を示す。型が誤りを含むか決まらなかった式は、
//! 型検査が控えた表（`TypeckOutput::ide_unknown_types`）で見分け、置き換えた型（`Unit`・`Option`）を示さない。
//! `SourceLocation.here()` の `here` の名前は展開で AST から消えて式の型を持たないので、宣言の型を示す。

use crate::base::{BindingId, NodeId};
use crate::resolve::{BindingKind, DeclSite, LocalKind, ResolveOutput};
use crate::typeck::{TypeckOutput, UnknownKind};
use crate::types::{Scheme, Ty, TyNames, TypeArg, TypeArgs};

use super::index::{Enclosing, ExprSite, NamePart, NameSite, Role};
use super::position::{PositionResolution, resolve_position};
use super::query::{Symbol, best_candidate, resolved_of, tables, types_of};
use super::snapshot::{Snapshot, program_for_file};
use super::symbols::{Candidate, binding_candidate, symbol_name};
use super::target::locate;

/// 型の表示。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum HoverType {
    /// 決まった型の表示
    Known(String),
    /// 型が誤りを含むか決まらなかった（`type: null`、`typeKnown: false`、`unknownKind`）
    Unknown(UnknownKind),
    /// 型検査の表が無い（型検査まで進まなかったプログラム）。`typeKnown: false`、`unknownKind: null`
    Unchecked,
    /// 値の型を持たない名前（型・型クラス・エフェクト・モジュール・型の引数など）。`type: null`、
    /// `typeKnown: true`
    None,
}

/// 名前でない式の位置の式。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HoverExpression {
    /// 式を引いたプログラムの番号
    pub snapshot: usize,
    pub site: ExprSite,
}

/// 型引数の具体化一つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HoverTypeArgument {
    /// 呼ぶ宣言の型引数の名前
    pub parameter: String,
    /// 具体化した型。決まらなかった型引数は `None`
    pub ty: Option<String>,
}

/// `hover` の答え。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Hover {
    /// 名前の位置と名前の形の対象では記号、名前でない式の位置では `None`
    pub symbol: Option<Symbol>,
    pub expression: Option<HoverExpression>,
    pub ty: HoverType,
    pub type_arguments: Vec<HoverTypeArgument>,
    /// 宣言か式のエフェクトの正規の名前。関数の型の値と呼び出しとラムダで、エフェクトが決まったときだけ
    /// `Some`（空ならエフェクトが無い）。型が決まらないか型検査まで進まなかったとき、呼び出し先の関数の型を
    /// 引けないときは `None`（テキストは `effects:` の行を出さない）
    pub effects: Option<Vec<String>>,
    /// 型の一番外の篩の述語（`v | 0 <= v`）
    pub predicate: Option<String>,
    pub doc: Option<String>,
    /// 局所の束縛の種類
    pub local: Option<LocalKind>,
    /// 答えに使うプログラムの番号（`stage`・`complete`・`diagnostics` に使う）。位置の形の対象では
    /// 対象のファイルの正のプログラム、名前の形の対象では宣言を読んだ正のプログラム
    pub snapshot: usize,
}

/// 記号を対象にした `hover`。`use_site` は位置の形の対象で名前に当たったとき、そのプログラムの番号と名前の位置。
pub fn symbol_hover(
    snapshots: &[Snapshot],
    candidate: &Candidate,
    symbol: Symbol,
    use_site: Option<(usize, NameSite)>,
) -> Hover {
    let best = best_candidate(snapshots, candidate);
    let mut hover = Hover {
        symbol: None,
        expression: None,
        ty: HoverType::Unchecked,
        type_arguments: Vec::new(),
        effects: None,
        predicate: None,
        doc: symbol.doc.clone(),
        local: None,
        snapshot: best.snapshot,
    };
    let kind = snapshots
        .get(best.snapshot)
        .and_then(resolved_of)
        .and_then(|resolved| resolved.bindings.get(best.binding))
        .map(|binding| binding.kind);
    if let Some(BindingKind::Local(local)) = kind {
        hover.local = Some(local);
        local_type(snapshots, &best, &mut hover);
    } else if let Some((number, site)) = use_site
        && use_site_type(snapshots, number, &site, &mut hover)
    {
        hover.snapshot = number;
    } else {
        declared_type(snapshots, &best, kind, &mut hover);
    }
    hover.symbol = Some(symbol);
    hover
}

/// ファイル `key` を読んだプログラムのうち正とするプログラム（[`program_for_file`]）の番号。位置の形の対象の
/// 答えに使うプログラムである（設計書の「答えに使うプログラム」。宣言の型を別のプログラムから引いたときも、
/// `stage`・`complete`・`diagnostics` はこのプログラムから取る）。
pub fn file_program(snapshots: &[Snapshot], key: &str, module_file: bool) -> Option<usize> {
    let snapshot = program_for_file(snapshots, key, module_file)?;
    snapshots
        .iter()
        .position(|other| std::ptr::eq(other, snapshot))
}

/// 位置の形の対象（列あり）が名前に当たったときの、プログラムの番号と名前の位置。名前に当たらなければ `None`。
pub fn name_site(
    snapshots: &[Snapshot],
    key: &str,
    module_file: bool,
    line: u32,
    column: u32,
) -> Option<(usize, NameSite)> {
    let number = file_program(snapshots, key, module_file)?;
    let snapshot = snapshots.get(number)?;
    match resolve_position(snapshot, key, line, Some(column)) {
        PositionResolution::Name { site, .. } => Some((number, site)),
        PositionResolution::NoName
        | PositionResolution::Ambiguous(_)
        | PositionResolution::OutsideFile
        | PositionResolution::Unavailable => None,
    }
}

/// 名前でない位置を覆う一番内側の式の `hover`。位置がファイルの外か、式に覆われなければ `None`。
pub fn expression_hover(
    snapshots: &[Snapshot],
    key: &str,
    module_file: bool,
    line: u32,
    column: u32,
) -> Option<Hover> {
    let number = file_program(snapshots, key, module_file)?;
    let snapshot = snapshots.get(number)?;
    let source = snapshot.source(key)?;
    let file = snapshot.files.get(key).copied()?;
    let (index, resolved, types) = tables(snapshot)?;
    let pos = locate(source, line, Some(column))?;
    let site = *index.expr_at(file, pos)?;
    let mut hover = Hover {
        symbol: None,
        expression: Some(HoverExpression {
            snapshot: number,
            site,
        }),
        ty: HoverType::Unchecked,
        type_arguments: Vec::new(),
        effects: None,
        predicate: None,
        doc: None,
        local: None,
        snapshot: number,
    };
    let Some(types) = types else {
        return Some(hover);
    };
    let context = Context::of(resolved, types, site.enclosing);
    let names = context.names(resolved, types);
    hover.ty = match types.ide_unknown_types.get(site.node) {
        Some(kind) => HoverType::Unknown(*kind),
        None => match types.expr_types.get(site.node) {
            Some(ty) => {
                hover.predicate = predicate(ty, &names);
                HoverType::Known(ty.show(&names))
            }
            None => HoverType::Unknown(UnknownKind::Unresolved),
        },
    };
    let qualified = |effect: BindingId| qualified_name(snapshots, number, effect);
    match site.syntax {
        "call" => {
            // 呼び出し先の式（括弧を剥がした式）が名前なら、その名前の具体化（型引数）を示す
            if let Some(callee) = index
                .calls()
                .find(|call| call.call == site.node)
                .map(|call| call.callee)
            {
                hover.type_arguments = type_arguments(resolved, types, callee, &names);
            }
            // エフェクトは、呼び出しの型が決まり、呼び出し先の式（名前でない高階の呼び出し `make()(1)` の
            // `make()` も含む）の型が決まった関数の型のときだけ、その関数の型から示す
            if matches!(hover.ty, HoverType::Known(_))
                && let Some(callee) = index.callee(site.node)
                && types.ide_unknown_types.get(callee).is_none()
                && let Some(Ty::Fn(function)) = types.expr_types.get(callee)
            {
                hover.effects = Some(super::declaration::effect_set_names(
                    &function.effects,
                    &names,
                    qualified,
                ));
            }
        }
        "lambda" => {
            if matches!(hover.ty, HoverType::Known(_))
                && let Some(effects) = types.lambda_effects.get(site.node)
            {
                hover.effects = Some(super::declaration::effect_set_names(
                    effects, &names, qualified,
                ));
            }
        }
        _ => {}
    }
    Some(hover)
}

// 名前を使う所の型（名前の式の具体化した型）。使う所の型が表に無ければ（展開で消えた `here` の名前、
// 型を持たない名前の位置）偽を返し、宣言の型に任せる。
fn use_site_type(
    snapshots: &[Snapshot],
    number: usize,
    site: &NameSite,
    hover: &mut Hover,
) -> bool {
    let (Some(node), NamePart::Segment { last: true, .. }) = (site.node, site.part) else {
        return false;
    };
    let Some((index, resolved, Some(types))) = snapshots.get(number).and_then(tables) else {
        return false;
    };
    if !matches!(
        index.role(node),
        Some(Role::Call | Role::Value | Role::Predicate)
    ) {
        return false;
    }
    let context = Context::of(resolved, types, index.enclosing(node));
    let names = context.names(resolved, types);
    let ty = match types.ide_unknown_types.get(node) {
        Some(kind) => HoverType::Unknown(*kind),
        None => match types.expr_types.get(node) {
            Some(ty) => {
                hover.predicate = predicate(ty, &names);
                if let Ty::Fn(function) = ty {
                    hover.effects = Some(super::declaration::effect_set_names(
                        &function.effects,
                        &names,
                        |effect| qualified_name(snapshots, number, effect),
                    ));
                }
                HoverType::Known(ty.show(&names))
            }
            None => return false,
        },
    };
    hover.ty = ty;
    hover.type_arguments = type_arguments(resolved, types, node, &names);
    true
}

// 局所の束縛の型: 宣言のノード（引数・パターンの変数・`with` の束縛など）の型。`bind` の文の変数で
// 関係を加えた束縛の型があればそれを示す。本体を検査しなかった標準ライブラリの関数の引数は、
// 宣言の型の引数の型を示す。
fn local_type(snapshots: &[Snapshot], best: &Candidate, hover: &mut Hover) {
    let Some((index, resolved, types)) = snapshots.get(best.snapshot).and_then(tables) else {
        return;
    };
    let Some(types) = types else {
        return;
    };
    let Some(DeclSite::Node(decl)) = resolved.bindings.get(best.binding).map(|b| b.decl) else {
        hover.ty = HoverType::Unknown(UnknownKind::Unresolved);
        return;
    };
    let context = Context::of(resolved, types, index.enclosing(decl));
    let names = context.names(resolved, types);
    let statement = index.bind_statement(decl);
    let related = statement.and_then(|statement| {
        types
            .related_binding_type(statement)
            .map(|ty| (statement, ty))
    });
    let (node, ty) = match related {
        Some((statement, ty)) => (statement, Some(ty)),
        None => (decl, types.expr_types.get(decl)),
    };
    let set = |hover: &mut Hover, ty: &Ty, names: &TyNames<'_>| {
        hover.predicate = predicate(ty, names);
        if let Ty::Fn(function) = ty {
            hover.effects = Some(super::declaration::effect_set_names(
                &function.effects,
                names,
                |effect| qualified_name(snapshots, best.snapshot, effect),
            ));
        }
        hover.ty = HoverType::Known(ty.show(names));
    };
    if let Some(kind) = types.ide_unknown_types.get(node) {
        hover.ty = HoverType::Unknown(*kind);
        return;
    }
    if let Some(ty) = ty {
        set(hover, ty, &names);
        return;
    }
    // 本体を検査しなかった関数の引数: 宣言の型から引く
    if let Some((owner, position)) = index.param_owner(decl)
        && let Some(binding) = resolved.decls.get(owner).copied()
        && let Some(scheme) = types.decl_types.get(binding)
        && let Some(ty) = scheme.params.get(position)
    {
        let context = Context::scheme(resolved, scheme, Some(owner));
        let names = context.names(resolved, types);
        set(hover, ty, &names);
        return;
    }
    hover.ty = HoverType::Unknown(UnknownKind::Unresolved);
}

// 宣言の型: 関数・組み込みの関数・メソッド・操作・実装の中の関数は関数の型、ほかの値（定数・構成子）は
// 宣言の型の結果の型（引数を持つ構成子は関数の型）。宣言の型を持たない名前は値の型を持たない。
fn declared_type(
    snapshots: &[Snapshot],
    best: &Candidate,
    kind: Option<BindingKind>,
    hover: &mut Hover,
) {
    let Some(snapshot) = snapshots.get(best.snapshot) else {
        return;
    };
    let (Some(resolved), Some(types)) = (resolved_of(snapshot), types_of(snapshot)) else {
        return;
    };
    let Some(scheme) = types.decl_types.get(best.binding) else {
        hover.ty = HoverType::None;
        return;
    };
    let function = matches!(
        kind,
        Some(
            BindingKind::Fn
                | BindingKind::BuiltinFn(_)
                | BindingKind::ImplFn { .. }
                | BindingKind::Method { .. }
                | BindingKind::Op { .. }
                | BindingKind::Tester { .. }
        )
    );
    let decl = match resolved.bindings.get(best.binding).map(|b| b.decl) {
        Some(DeclSite::Node(node)) => Some(node),
        Some(DeclSite::Table) | None => None,
    };
    let context = Context::scheme(resolved, scheme, decl);
    let names = context.names(resolved, types);
    let ty = if function || !scheme.params.is_empty() {
        scheme.fn_ty()
    } else {
        scheme.ret.clone()
    };
    hover.predicate = predicate(&ty, &names);
    if let Ty::Fn(function) = &ty {
        hover.effects = Some(super::declaration::effect_set_names(
            &function.effects,
            &names,
            |effect| qualified_name(snapshots, best.snapshot, effect),
        ));
    }
    hover.ty = HoverType::Known(ty.show(&names));
}

// 名前を使う所のノード `node` の型引数の具体化。呼ぶ宣言の型引数の名前と組にする。
fn type_arguments(
    resolved: &ResolveOutput,
    types: &TypeckOutput,
    node: NodeId,
    names: &TyNames<'_>,
) -> Vec<HoverTypeArgument> {
    let Some(TypeArgs { tys, .. }) = types.type_args.get(node) else {
        return Vec::new();
    };
    let parameters: Vec<String> = resolved
        .refs
        .get(node)
        .and_then(|callee| types.decl_types.get(*callee))
        .map(|scheme| scheme.type_params.iter().map(|p| p.name.clone()).collect())
        .unwrap_or_default();
    let unknown = types.ide_unknown_type_args.get(node);
    tys.iter()
        .enumerate()
        .map(|(position, arg)| {
            let known = !unknown.is_some_and(|unknown| {
                u32::try_from(position).is_ok_and(|position| unknown.contains(&position))
            });
            HoverTypeArgument {
                parameter: parameters
                    .get(position)
                    .cloned()
                    .unwrap_or_else(|| "_".to_owned()),
                ty: known.then(|| match arg {
                    TypeArg::Ty(ty) => ty.show(names),
                    TypeArg::Head(crate::types::TyHead::Con(con)) => {
                        Ty::Con(*con, Vec::new(), crate::types::builtin::RangeIndex::TOP)
                            .show(names)
                    }
                    TypeArg::Head(crate::types::TyHead::Param(param)) => names
                        .type_params
                        .get(usize::try_from(*param).unwrap_or(usize::MAX))
                        .cloned()
                        .unwrap_or_else(|| "_".to_owned()),
                }),
            }
        })
        .collect()
}

// 型の一番外の篩の述語の表示（`v | 0 <= v`）。篩でないか、述語を利用者の読める形にできない型は `None`。
fn predicate(ty: &Ty, names: &TyNames<'_>) -> Option<String> {
    let Ty::Refined(refined) = ty else {
        return None;
    };
    let whole = ty.show(names);
    let base = refined.base().show(names);
    whole
        .strip_prefix(base.as_str())?
        .strip_prefix('{')?
        .strip_suffix('}')
        .map(str::to_owned)
}

fn qualified_name(snapshots: &[Snapshot], snapshot: usize, effect: BindingId) -> Option<String> {
    let effect = binding_candidate(snapshots, snapshot, effect)?;
    Some(symbol_name(snapshots, &effect)?.qualified)
}

/// 型を描く文脈の名前（型の引数・エフェクト変数・範囲の引数）。
struct Context {
    type_params: Vec<String>,
    effect_params: Vec<String>,
    range_params: Vec<String>,
}

impl Context {
    // 式を囲む宣言の型の名前。囲む宣言の無い式と、宣言の型の無い宣言は名前を持たない。
    fn of(resolved: &ResolveOutput, types: &TypeckOutput, enclosing: Option<Enclosing>) -> Self {
        let decl = match enclosing {
            Some(Enclosing::Decl { node, .. }) => Some(node),
            Some(Enclosing::Impl {
                function: Some(function),
                ..
            }) => Some(function),
            Some(Enclosing::Impl { function: None, .. }) | None => None,
        };
        match decl
            .and_then(|node| resolved.decls.get(node))
            .and_then(|binding| types.decl_types.get(*binding))
        {
            Some(scheme) => Self::scheme(resolved, scheme, decl),
            None => Self {
                type_params: Vec::new(),
                effect_params: Vec::new(),
                range_params: Vec::new(),
            },
        }
    }

    fn scheme(resolved: &ResolveOutput, scheme: &Scheme, decl: Option<NodeId>) -> Self {
        Self {
            type_params: scheme.type_params.iter().map(|p| p.name.clone()).collect(),
            effect_params: scheme.effect_params.clone(),
            range_params: decl.map_or_else(Vec::new, |node| resolved.range_param_names(node)),
        }
    }

    fn names<'a>(&'a self, resolved: &'a ResolveOutput, types: &'a TypeckOutput) -> TyNames<'a> {
        TyNames {
            bindings: &resolved.bindings,
            adts: &types.adts,
            effects: &types.effects,
            type_params: &self.type_params,
            effect_params: &self.effect_params,
            range_params: &self.range_params,
            clause_ranges: &[],
        }
    }
}
