//! 単一化、流れ込む制約、エフェクトの最小解（設計書 02-05「Constraint solving」）。
use super::context::{Body, fixed};
use super::infer::*;
use super::limits::{TypeBudget, TypeLimit};
use super::traits::Bound;
use crate::base::{NodeId, Span};
use crate::diag::data::{DiagData, ScopeData, ScopeReason, ScopeRole, ScopeSource};
use crate::diag::{DiagBuilder, DiagCode, Diagnostic, Edit};
use crate::resolve::ResolveOutput;
use crate::syntax::ast::BinOp;
use crate::types::builtin::{BuiltinEffectId, BuiltinTypeClass, BuiltinTypeId as B};
use crate::types::refine::{Pred, Term, TermVar};
use crate::types::*;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};

mod effect_key;
pub(super) mod layers;
mod provenance;
#[cfg(test)]
mod zonk_tests;
use effect_key::EffectConstraintKey;

// 子を左から順に展開し、親の型は子をすべて作ってから組み立てる。
// 作業の枠はヒープに置き、型の深さに比例する Rust の再帰を使わない（02-03）。
enum ZonkHead<'a> {
    Con(TyCon, &'a crate::types::builtin::RangeIndex),
    App(IHead),
    Fn(&'a IFnTy),
    /// 篩型。基を zonk した後に束縛名と述語をそのまま付け直す。
    Refined(
        crate::types::refine::BinderName,
        &'a crate::types::refine::SharedPred,
    ),
}
enum ZonkStep<'a> {
    Visit(&'a ITy, usize),
    Count(&'a ITy, usize),
    Args {
        head: ZonkHead<'a>,
        remaining: std::slice::Iter<'a, ITy>,
        built: Vec<ITy>,
        depth: usize,
        has_child: bool,
    },
    Return(&'a IFnTy, Vec<ITy>),
}

// 篩の有無だけを調べる走査。`Check` は篩を探し、`Count` は zonk の予算に
// 数えるだけで篩を探さない（関数型の潜在エフェクトの失敗の型に使う）。
enum RefinementStep<'a> {
    Check(&'a ITy, usize),
    Count(&'a ITy, usize),
}
// 束縛を辿った先。`Error` は診断済みの変数であり、zonk では誤りの型になる。
enum TypeLink<'a> {
    Type(&'a ITy),
    Error,
}

#[derive(Default)]
struct Var {
    parent: u32,
    fixed: bool,
    binding: Option<ITy>,
    // この変数の型に現れてよい剛な型の節。結合と複合型への代入で範囲を狭める
    // （設計書 01-12「Built-in constraints on type parameters」の Δ）。
    clauses: Vec<NodeId>,
    // この変数がクラス・境界などの型の制約に現れるか（篩の義務と無関係な未確定の局所を文脈から除く判定）。
    constrained: bool,
}
#[derive(Default)]
struct ContractState {
    parent: u32,
    binding: Option<IContract>,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Elem {
    Name(EffectName),
    Var(EffVar),
}
#[derive(Default)]
struct EffectState {
    set: EffectSet,
    failures: Vec<ITy>,
    origins: BTreeMap<Elem, Span>,
    // この効果の変数に現れてよい剛な型の節。型の変数の `clauses` と同じく、
    // 関数型を外の文脈の型変数へ結ぶときに共通部分へ狭める（設計書 01-06
    // 「Typing effect declarations and handlers (first release)」）。
    clauses: Vec<NodeId>,
}
type SuperPaths =
    BTreeMap<(crate::base::BindingId, crate::base::BindingId), Option<Vec<crate::base::BindingId>>>;
/// 単一化の失敗の出どころ。節が束縛した剛な型（型パラメータ）と範囲変数で、
/// 診断の注記の説明を変える。
#[derive(Clone, Copy)]
enum Escape {
    Type { clause: NodeId, index: u32 },
    Range { clause: NodeId, index: u32 },
}
impl Escape {
    fn clause(self) -> NodeId {
        match self {
            Escape::Type { clause, .. } | Escape::Range { clause, .. } => clause,
        }
    }
}
type LateFailure = (DiagCode, ITy, ITy, Reason, Option<Escape>);
pub(super) type EffectConstraint = (IEffect, IEffect, Reason, Option<(ITy, ITy)>, EffectRelation);

/// 合流が無い本体では表の本体を確保しない。層の状態へのポインタを加えても、
/// 本体の枠を増やさず、定数の列の確保と測定済みのスタックを保つ（設計書 02-05「Checking unit and procedure」）。
#[derive(Default)]
// 層の状態を足しても再帰の枠を増やさず、合流の無い本体では確保しない。
#[expect(
    clippy::box_collection,
    reason = "再帰の枠を増やさず必要時にだけ確保する"
)]
struct JoinLinks(Option<Box<BTreeMap<u32, u32>>>);
impl JoinLinks {
    fn get(&self, key: &u32) -> Option<&u32> {
        self.0.as_ref()?.get(key)
    }
    fn iter(&self) -> impl Iterator<Item = (&u32, &u32)> {
        self.0.iter().flat_map(|map| map.iter())
    }
    fn insert(&mut self, key: u32, value: u32) {
        self.0.get_or_insert_with(Box::default).insert(key, value);
    }
    fn remove(&mut self, key: &u32) {
        if let Some(map) = &mut self.0 {
            map.remove(key);
        }
    }
}

/// 一つの本体でだけ有効な型変数とエフェクト変数の状態。
#[derive(Default)]
pub(super) struct Solver {
    layers: Option<Box<layers::LayerState>>,
    layers_finished: bool,
    layers_solving: bool,
    pub(super) interval_input: bool,
    vars: Vec<Var>,
    contracts: Vec<ContractState>,
    clauses: Vec<NodeId>,
    // 遅延した制約も節の rigid 型から辞書を選べるよう、所属ごとの宣言を保持する。
    pub(super) clause_constraints: BTreeMap<NodeId, Vec<crate::types::ClassConstraint>>,
    // 現在の単一化の失敗の出どころ。報告を保留するときは失敗とともに保存する。
    escaped: Option<Escape>,
    heads: BTreeMap<u32, TyHead>,
    effs: Vec<EffectState>,
    // 節の剛な範囲の変数を含む原子を外の効果の変数へ流すときに、Top へ丸める元の
    // 効果の変数（番号で引く）と、そのハンドラの節（設計書 01-06「Typing effect
    // declarations and handlers (first release)」）。
    widen: Vec<Option<Vec<NodeId>>>,
    no_fail: Vec<(IEffect, Span)>,
    failure_reported: std::collections::HashSet<(Span, DiagCode)>,
    effects: Vec<EffectConstraint>,
    effect_index: HashSet<EffectConstraintKey>,
    // コードの探索の検査だけ: エフェクトの検査が消費した制約の写し（出どころの表を作るため）。
    // ほかの検査では `None` のままで、写しを作らない。
    kept_effects: Option<Vec<EffectConstraint>>,
    // 宣言集合が固定した本体の検査の間だけ使う。推論結果は記憶しない。
    pub(super) superclass_paths: RefCell<SuperPaths>,
    required: Vec<(ITy, Reason)>,
    // 宣言の型への流れ込む制約（`return` など）が先に結び付けた型変数と、その理由。
    // 呼び出しの戻り値の食い違い、パターンの失敗の移し替え、宣言どうしの食い違いの判定に使う
    // （設計書 02-05「Error reporting and continuing checking」）。
    declared: BTreeMap<u32, Reason>,
    // 篩を持ちうる呼び出しの結果を待つ期待型の位置の流れ（`solve` の `awaiting_calls`）の
    // うち、行き先が篩・関数型・範囲を持たない確定した型のもの。結果の変数の根から、
    // 行き先の型と理由を引く。呼び出しを解くとき、引数の流れより先に結果型の芯を
    // 行き先へ合わせ、宣言の側の型を先に決める（設計書 02-05「Constraint solving」の手順 1）。
    awaiting_destinations: BTreeMap<u32, (ITy, Reason)>,
    // 宣言の側の理由で後へ回した失敗の報告。どちらの段で積んだものも、solve の終わりで報告する。
    late: Vec<LateFailure>,
    // 束縛の失敗を宣言へ移した根だけを記録し、通常の使う側の誤りはすぐ報告する。
    // 記録のある根は型変数以外の型に結び付いているので、その後の変数どうしの結合で移らない
    // パターンの制約は `Equal` で遅らせず、変数を使う式の制約より先に生成されるので、使う側の制約を
    // 解く時点で記録は済んでいる（設計書 02-05「Error reporting and continuing checking」）。
    redirected: BTreeSet<u32>,
    // 宣言どうしと変数を使う側の食い違いは、束縛との食い違いを先に示してから報告の要否を決める
    // （設計書 02-05「Error reporting and continuing checking」）。
    dependent_late: Vec<LateFailure>,
    #[cfg(not(test))]
    provenance: provenance::Provenance,
    // 観測用のポインタを足しても、深い呼び出しが積む Solver の枠を増やさない。
    // 既存の由来の記録も試験の構成だけ箱へ置く（02-01 の段のスタック）。
    #[cfg(test)]
    provenance: Box<provenance::Provenance>,
    // 合流の変数と等しいと保留した変数（番号 → 合流の変数）。合流の型が決まるまで、
    // これらの変数へ流れる制約も同じ後戻りまで待たせる。
    join_links: JoinLinks,
    /// 由来の記録と三段に分けた解き方を省くか。篩の義務を作り判定しない種類の
    /// モジュール（本体を持たない設定ファイル）の本体で真になる。標準ライブラリと
    /// prelude の本体は、利用者の本体と同じく偽である（設計書 02-05「Constraint solving」）。
    /// `Solver` は本体ごとに作るので、ほかの本体の記録には及ばない。
    pub(super) skip_provenance: bool,
    /// 層を推論の位置から除く型変数（既定化の印・固定の層・行き先の規則）。
    pub(super) layer_excluded_vars: std::collections::HashSet<u32>,
}

/// 境界の制約の種類。集合の境界だけが集合を持つことを型で表す。
///
/// 集合を持たない `Bound::Set` という組を作れないようにし、届かない腕で
/// 境界の検査を黙って捨てる経路を無くす（`Constraint::OneOf` だけが集合を持つ）。
#[derive(Clone, Copy)]
enum BoundKind {
    Set(TySet),
    Equality,
    Key,
}

impl BoundKind {
    fn mode(self) -> Bound {
        match self {
            Self::Set(_) => Bound::Set,
            Self::Equality => Bound::Equality,
            Self::Key => Bound::Key,
        }
    }

    fn set(self) -> Option<TySet> {
        match self {
            Self::Set(set) => Some(set),
            Self::Equality | Self::Key => None,
        }
    }
}

/// Flow の芯の比較で、関数型の潜在エフェクトの失敗の型だけは篩を残す。
/// 失敗の型の篩は義務ではなく効果の不変な成分として比べるためである。
/// 引数・結果・型引数の篩は、対応する義務が扱うので従来どおり消す。
fn erase_flow_refinements(ty: &ITy) -> ITy {
    match ty {
        ITy::Refined(refined) => erase_flow_refinements(&refined.base),
        ITy::Con(con, args, index) => ITy::Con(
            *con,
            args.iter().map(erase_flow_refinements).collect(),
            index.clone(),
        ),
        ITy::App(head, args) => ITy::App(*head, args.iter().map(erase_flow_refinements).collect()),
        ITy::Fn(function) => ITy::Fn(Box::new(IFnTy {
            contract: function.contract.clone(),
            params: function.params.iter().map(erase_flow_refinements).collect(),
            ret: erase_flow_refinements(&function.ret),
            effect: function.effect.clone(),
        })),
        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => ty.clone(),
    }
}

impl Solver {
    pub(super) fn source_signature(&self, ty: &ITy) -> ITy {
        let mut current = ty;
        for _ in 0..=self.vars.len() {
            let ITy::Var(v) = current else {
                return current.clone();
            };
            if let Some(layers) = &self.layers
                && let Some((_, declared)) = layers.known.iter().find(|(known, _)| known == current)
            {
                current = declared;
                continue;
            }
            let shape = self.value_shape(current);
            if shape != *current && !matches!(shape, ITy::Var(_)) {
                return shape;
            }
            if let Some(node) = self.node(*v) {
                if let Some(binding) = &node.binding {
                    current = binding;
                    continue;
                }
                if node.parent != v.0
                    && let Some(original) = self
                        .layers
                        .as_ref()
                        .and_then(|layers| {
                            layers.known.iter().find(
                                |(known, _)| matches!(known, ITy::Var(k) if k.0 == node.parent),
                            )
                        })
                        .map(|(_, t)| t)
                {
                    current = original;
                    continue;
                }
            }
            return self.zonk(current);
        }
        self.zonk(ty)
    }
    pub(super) fn return_value_source<'a>(&mut self, source: &'a ITy, erased: &'a ITy) -> &'a ITy {
        if self.contains_error(source)
            || self.diagnosed_cause(source).is_some()
            || self.depends_on_pending_result(source)
        {
            source
        } else {
            erased
        }
    }
    pub(super) fn records_layers(&self) -> bool {
        !self.skip_provenance && (!self.layers_solving || self.layers.is_some())
    }
    pub(super) fn has_layer_seed(&self) -> bool {
        self.layers.as_ref().is_some_and(|layers| layers.has_seed())
    }
    pub(super) fn layer_state(&mut self) -> &mut layers::LayerState {
        self.layers.get_or_insert_with(Box::default)
    }
    fn retain_pair(
        &mut self,
        ctx: &Body<'_, '_>,
        kind: layers::PairKind,
        a: ITy,
        b: ITy,
        reason: Reason,
    ) {
        if let Some(state) = &mut self.layers {
            state.retain(ctx, kind, a, b, reason);
        }
    }
    /// 解き終わった組を層の表へ移す。診断の由来だけは従来の独立した寿命を保つ。
    fn finish_pair(
        &mut self,
        ctx: &Body<'_, '_>,
        kind: layers::PairKind,
        a: ITy,
        b: ITy,
        reason: Reason,
    ) {
        if self.layers.is_some() {
            if kind == layers::PairKind::Flow {
                self.record_use(b.clone(), a.clone(), reason.clone());
            } else {
                self.record_use(a.clone(), b.clone(), reason.clone());
            }
            self.retain_pair(ctx, kind, a, b, reason);
        } else if kind == layers::PairKind::Flow {
            self.record_use(b, a, reason);
        } else {
            self.record_use(a, b, reason);
        }
    }
    pub(super) fn layer_destination(&mut self, target: ITy, destination: ITy) {
        if self.records_layers()
            && (self.layers.is_some() || target.has_refinement() || destination.has_refinement())
        {
            self.layer_state().destination(target, destination);
        }
    }
    pub(super) fn layer_operator(&mut self, result: ITy, pending: layers::PendingOperator) {
        if self.records_layers() {
            self.layer_state().operator(result, pending);
        }
    }

    pub(super) fn layer_scope(&mut self, ty: &ITy, context: Option<ValueCtxId>) {
        // 篩の材料の無い本体では、範囲の検査のためだけの記録を作らない（設計書 02-05「Determining refinement layers」）。
        if let Some(layers) = &mut self.layers {
            layers.scopes.push((ty.clone(), context));
        }
    }
    /// handle の失敗の型の範囲を登録する。範囲の外の局所を読む層は基の型に落ちる
    /// （設計書 02-05「Determining refinement layers」）。
    pub(super) fn layer_failure_scope(&mut self, ty: &ITy, context: Option<ValueCtxId>) {
        if let Some(layers) = &mut self.layers {
            layers.failure_scopes.insert(layers.scopes.len());
            layers.scopes.push((ty.clone(), context));
        }
    }
    pub(super) fn layer_try(&mut self, source: ITy, target: ITy) {
        if let Some(layers) = &mut self.layers {
            layers.tries.push((source, target));
        }
    }

    pub(super) fn layer_try_return(
        &mut self,
        source: ITy,
        ret: ITy,
        result: ITy,
        node: NodeId,
        reason: Reason,
    ) -> bool {
        if let Some(layers) = &mut self.layers {
            layers.try_returns.push(layers::TryReturn {
                target: source,
                ret,
                result,
                node,
                reason,
                core_failed: false,
            });
            true
        } else {
            false
        }
    }

    pub(super) fn call_signature_projection(
        &mut self,
        source: &ITy,
        core: &ITy,
        call: (NodeId, Span),
        parameter: Option<usize>,
        arity: usize,
        owner: &ITy,
    ) -> ITy {
        let target = if let ITy::Var(v) = owner {
            self.fresh_ty_like(*v)
        } else if let ITy::Var(v) = source {
            self.fresh_ty_like(*v)
        } else {
            self.fresh_ty()
        };
        let (call, span) = call;
        let r = super::context::reason(span, ReasonKind::Call);
        let _matched = self.core_equal(&target, core, &r).is_ok();
        self.layer_state()
            .call_signature(target.clone(), source.clone(), call, parameter, arity);
        target
    }
    pub fn fresh_contract(&mut self) -> IContract {
        let id = u32::try_from(self.contracts.len()).unwrap_or(u32::MAX);
        self.contracts.push(ContractState {
            parent: id,
            binding: None,
        });
        IContract::Var(ContractId(id))
    }
    fn contract_root(&self, id: ContractId) -> ContractId {
        let mut id = id;
        while let Some(state) = usize::try_from(id.0)
            .ok()
            .and_then(|i| self.contracts.get(i))
        {
            if state.parent == id.0 {
                break;
            }
            id = ContractId(state.parent);
        }
        id
    }
    pub(super) fn resolve_contract(&self, contract: &IContract) -> IContract {
        match contract {
            IContract::Var(id) => {
                let id = self.contract_root(*id);
                usize::try_from(id.0)
                    .ok()
                    .and_then(|i| self.contracts.get(i))
                    .and_then(|s| s.binding.clone())
                    .unwrap_or(IContract::Var(id))
            }
            IContract::Known(_) => contract.clone(),
        }
    }
    pub(super) fn contract_names(&self, contract: &IContract) -> Option<Vec<String>> {
        match self.resolve_contract(contract) {
            IContract::Known(names) => Some(names),
            IContract::Var(_) => None,
        }
    }
    fn equal_contracts(
        &mut self,
        a: &IContract,
        b: &IContract,
        arity: usize,
    ) -> Result<(), DiagCode> {
        let a = self.resolve_contract(a);
        let b = self.resolve_contract(b);
        for contract in [&a, &b] {
            if let IContract::Known(names) = contract
                && (names.len() != arity || names.iter().collect::<BTreeSet<_>>().len() != arity)
            {
                return Err(DiagCode::E0455);
            }
        }
        match (&a, &b) {
            (IContract::Var(a), IContract::Var(b)) => {
                if a != b
                    && let Some(s) = usize::try_from(a.0)
                        .ok()
                        .and_then(|i| self.contracts.get_mut(i))
                {
                    s.parent = b.0;
                }
                Ok(())
            }
            (IContract::Var(id), contract) | (contract, IContract::Var(id)) => {
                if let Some(s) = usize::try_from(id.0)
                    .ok()
                    .and_then(|i| self.contracts.get_mut(i))
                {
                    s.binding = Some(contract.clone());
                    Ok(())
                } else {
                    Err(DiagCode::E0455)
                }
            }
            (IContract::Known(a), IContract::Known(b)) if a != b => Err(DiagCode::E0454),
            _ => Ok(()),
        }
    }
    fn mark_ty_vars(&mut self, ty: &ITy) {
        let mut pending = vec![self.zonk(ty)];
        if let ITy::Var(v) = ty {
            let root = self.root(*v);
            let binding = self
                .vars
                .get_mut(usize::try_from(root.0).unwrap_or(usize::MAX))
                .and_then(|node| {
                    node.constrained = true;
                    node.binding.clone()
                });
            if let Some(binding) = binding {
                pending.push(binding);
            }
        }
        let mut seen = BTreeSet::new();
        while let Some(ty) = pending.pop() {
            let ty = self.zonk(&ty);
            match ty {
                ITy::Var(v) => {
                    let root = self.root(v);
                    if !seen.insert(root.0) {
                        continue;
                    }
                    let binding = self
                        .vars
                        .get_mut(usize::try_from(root.0).unwrap_or(usize::MAX))
                        .and_then(|node| {
                            node.constrained = true;
                            node.binding.clone()
                        });
                    if let Some(binding) = binding {
                        pending.push(binding);
                    }
                }
                ITy::Con(_, args, _) | ITy::App(_, args) => pending.extend(args),
                ITy::Refined(refined) => pending.push(refined.base),
                ITy::Fn(function) => {
                    pending.extend(function.params);
                    pending.push(function.ret);
                    pending.extend(function.effect.failures);
                }
                ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
            }
        }
    }
    /// 型の形を制限する制約に現れる型変数を記録する。篩の義務と無関係な未確定の局所を文脈から除く判定で、
    /// 制約の無い変数だけからなる型を見分けるために使う。
    pub(super) fn note_constraint(&mut self, constraint: &Constraint) {
        match constraint {
            Constraint::OneOf { ty, .. }
            | Constraint::Equality { ty, .. }
            | Constraint::Key { ty, .. }
            | Constraint::Resource { ty, .. } => self.mark_ty_vars(ty),
            Constraint::Class {
                arg: IClassArg::Ty(ty),
                ..
            } => self.mark_ty_vars(ty),
            Constraint::Class { .. } => {}
            Constraint::Try {
                target,
                action,
                result,
                ..
            } => {
                self.mark_ty_vars(target);
                self.mark_ty_vars(result);
                match action {
                    TryConstraintAction::Return { ret } => self.mark_ty_vars(ret),
                    TryConstraintAction::Die { .. } => {}
                }
            }
            // Equal・Flow・Base・EffSub・Refine は型の形を制限しない。
            Constraint::Equal { .. }
            | Constraint::Flow { .. }
            | Constraint::Base { .. }
            | Constraint::EffSub { .. }
            | Constraint::Refine(_) => {}
        }
    }
    pub fn fresh_ty(&mut self) -> ITy {
        let n = u32::try_from(self.vars.len()).unwrap_or(u32::MAX);
        self.vars.push(Var {
            parent: n,
            fixed: false,
            binding: None,
            clauses: self.clauses.clone(),
            constrained: false,
        });
        ITy::Var(TyVar(n))
    }
    pub fn clause_context(&self) -> &[NodeId] {
        &self.clauses
    }
    pub fn set_clause_context(&mut self, clauses: Vec<NodeId>) {
        self.clauses = clauses;
    }
    pub fn enter_clause(&mut self, clause: NodeId) {
        self.clauses.push(clause);
    }
    pub fn leave_clause(&mut self) {
        self.clauses.pop();
    }
    /// 制約の解決中に作る変数には、走査中の節でなく、元の変数の範囲を引き継ぐ。
    pub fn fresh_ty_like(&mut self, source: TyVar) -> ITy {
        let clauses = self
            .node(source)
            .map_or_else(Vec::new, |n| n.clauses.clone());
        let ty = self.fresh_ty();
        if let ITy::Var(v) = ty
            && let Some(n) = self.node_mut(v)
        {
            n.clauses = clauses;
        }
        ty
    }
    /// 制約の解決中に作る効果の変数には、走査中の節でなく、流入先の型変数の
    /// 許す節の集合を引き継ぐ。関数型を外の文脈の型変数へ結ぶときに作る効果の
    /// 変数が、節の中で作った関数値をその節の外として扱わないようにする
    /// （設計書 01-06「Typing effect declarations and handlers (first release)」）。
    fn fresh_effect_like(&mut self, source: TyVar) -> IEffect {
        let clauses = self
            .node(source)
            .map_or_else(Vec::new, |n| n.clauses.clone());
        let effect = self.fresh_effect();
        if let Some(v) = effect.var
            && let Ok(index) = usize::try_from(v.0)
            && let Some(state) = self.effs.get_mut(index)
        {
            state.clauses = clauses;
        }
        effect
    }
    /// 型注釈の型を参照の共有先に置き、誤りの印も局所の使い先へ伝える（02-05「Error reporting and continuing checking」）。
    pub fn known(&mut self, t: ITy) -> ITy {
        debug_assert!(!self.layers_finished, "L5: 書き戻し後の注釈の束縛");
        let variable = self.fresh_ty();
        if matches!(t, ITy::Var(_))
            && let Some(state) = &mut self.layers
        {
            state.known.push((variable.clone(), t.clone()));
        }
        if !self.skip_provenance && t.has_refinement() {
            self.layer_state().known.push((variable.clone(), t.clone()));
        }
        let core = if !self.skip_provenance && t.has_refinement() {
            super::generate::erase_refinements(&t).unwrap_or(t)
        } else {
            t
        };
        if let ITy::Var(v) = variable
            && let Some(n) = self.node_mut(v)
        {
            n.fixed = true;
            n.binding = Some(core);
        }
        variable
    }
    pub fn fresh_head(&mut self) -> IHead {
        match self.fresh_ty() {
            ITy::Var(v) => IHead::Var(v),
            ITy::Con(..)
            | ITy::Fn(_)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Refined(_)
            | ITy::Error => IHead::Param(0),
        }
    }
    pub fn require_no_fail(&mut self, effect: IEffect, span: Span) {
        self.no_fail.push((effect, span));
    }
    pub fn failure_types(&self, e: &IEffect) -> Vec<ITy> {
        let mut ts = e.failures.clone();
        ts.extend(e.fixed.failures.iter().map(super::context::lift));
        if let Some(state) = e
            .var
            .and_then(|v| usize::try_from(v.0).ok().and_then(|i| self.effs.get(i)))
        {
            ts.extend(state.failures.clone());
        }
        ts
    }
    pub fn fresh_effect(&mut self) -> IEffect {
        let n = u32::try_from(self.effs.len()).unwrap_or(u32::MAX);
        self.effs.push(EffectState {
            clauses: self.clauses.clone(),
            ..EffectState::default()
        });
        IEffect {
            failures: vec![],
            fixed: EffectSet::empty(),
            var: Some(EffInfer(n)),
        }
    }
    /// 節の本体の効果を集める変数に、その節が束縛した範囲の変数を許す。この変数は
    /// 節の外で作られるので、節の変数だけを足す（設計書 01-06「Typing effect
    /// declarations and handlers (first release)」）。
    pub(in crate::typeck) fn allow_effect_clause(&mut self, effect: &IEffect, clause: NodeId) {
        if let Some(v) = effect.var
            && let Ok(index) = usize::try_from(v.0)
            && let Some(state) = self.effs.get_mut(index)
            && !state.clauses.contains(&clause)
        {
            state.clauses.push(clause);
        }
    }
    /// 節の本体の効果をハンドラの外の効果の変数へ流すとき、節が束縛した剛な範囲の
    /// 変数の原子を同名の Top の原子に置き換える。Top は全ての閉じた範囲を覆うので、
    /// 外側の宣言が覆うことを求める検査は変えず、節の変数を外の文脈の型に残さない
    /// （設計書 01-06「Typing effect declarations and handlers (first release)」）。
    pub(in crate::typeck) fn widen_clause_effects(
        &mut self,
        effect: &IEffect,
        clauses: Vec<NodeId>,
    ) {
        if let Some(v) = effect.var
            && let Ok(index) = usize::try_from(v.0)
            && let Some(end) = index.checked_add(1)
        {
            if self.widen.len() < end {
                self.widen.resize_with(end, || None);
            }
            if let Some(slot) = self.widen.get_mut(index) {
                *slot = Some(clauses);
            }
        }
    }
    /// 試行・リソースなどのフックが、決まらなければならない型を登録する。
    pub fn require_type(&mut self, ty: ITy, r: Reason) {
        self.required.push((ty, r));
    }
    /// 由来の連結成分の根を読む。
    pub(in crate::typeck) fn provenance_root(&self, v: u32) -> u32 {
        self.provenance.component_root(v)
    }

    fn root(&self, v: TyVar) -> TyVar {
        let mut v = v;
        while let Some(n) = usize::try_from(v.0).ok().and_then(|i| self.vars.get(i)) {
            if n.parent == v.0 {
                break;
            }
            v = TyVar(n.parent);
        }
        v
    }
    /// 型変数の代表の番号。代表が替わっても同じ鍵になるよう、表の鍵に使う。
    pub(super) fn representative(&self, v: TyVar) -> TyVar {
        self.root(v)
    }
    fn node(&self, v: TyVar) -> Option<&Var> {
        self.vars.get(usize::try_from(self.root(v).0).ok()?)
    }
    fn node_mut(&mut self, v: TyVar) -> Option<&mut Var> {
        let v = self.root(v);
        self.vars.get_mut(usize::try_from(v.0).ok()?)
    }
    /// 型の頭だけを解決する。篩を持つ型かを判断するだけの位置で、子を
    /// 展開する zonk を使わない。
    pub fn head_type(&self, t: &ITy) -> ITy {
        let mut current = t.clone();
        let mut links = 0usize;
        while let ITy::Var(v) = &current {
            links = links.saturating_add(1);
            if links > self.vars.len().saturating_add(1) {
                return ITy::Error;
            }
            match self
                .provenance_shape(*v, false)
                .or_else(|| self.node(*v).and_then(|n| n.binding.as_ref()))
            {
                Some(bound) => current = bound.clone(),
                None => break,
            }
        }
        current
    }

    pub fn zonk(&self, t: &ITy) -> ITy {
        self.zonk_checked(t).unwrap_or(ITy::Error)
    }
    pub fn zonk_checked(&self, t: &ITy) -> Result<ITy, TypeLimit> {
        let tracking = !self.provenance.diagnosed_roots.is_empty();
        let t = match self.follow_type_links(t, tracking) {
            Some(TypeLink::Type(t)) => t,
            Some(TypeLink::Error) => return Ok(ITy::Error),
            None => return Err(TypeLimit::Depth),
        };
        let mut budget = TypeBudget::default();
        // 子の無い型と、その型を基に持つ篩は展開を要しない。第二相でも、
        // 同じ結果のために走査用の列を確保しない（02-05「Representation of types and effects」）。
        match t {
            ITy::Refined(r) if matches!(&r.base, ITy::Con(_, args, _) if args.is_empty()) => {
                budget.enter(1)?;
                budget.enter(2)?;
                return Ok(t.clone());
            }
            ITy::Con(_, args, _) if args.is_empty() => {
                budget.enter(1)?;
                return Ok(t.clone());
            }
            ITy::Var(v) => {
                budget.enter(1)?;
                return Ok(ITy::Var(self.root(*v)));
            }
            ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {
                budget.enter(1)?;
                return Ok(t.clone());
            }
            ITy::Con(..) | ITy::Fn(_) | ITy::App(..) | ITy::Refined(_) => {}
        }
        let mut pending = vec![ZonkStep::Visit(t, 1)];
        let mut result = ITy::Error;
        while let Some(step) = pending.pop() {
            match step {
                ZonkStep::Visit(mut t, depth) => {
                    // 共有する変数の連鎖自体はノードに数えず、展開した出現ごとに
                    // 予算を消費する。子を作る前に拒否する意味は変えない（02-03「Nesting depth」）。
                    let mut links = 0usize;
                    while let ITy::Var(v) = t {
                        if tracking {
                            links = links.saturating_add(1);
                        }
                        if tracking && links > self.vars.len().saturating_add(1) {
                            return Err(TypeLimit::Depth);
                        }
                        if tracking && self.diagnosed_whole(*v) {
                            t = &ITy::Error;
                            break;
                        }
                        match self
                            .provenance_shape(*v, tracking)
                            .or_else(|| self.node(*v).and_then(|n| n.binding.as_ref()))
                        {
                            Some(bound) => t = bound,
                            None => break,
                        }
                    }
                    budget.enter(depth)?;
                    let children = match t {
                        ITy::Con(c, args, ix) => Some((ZonkHead::Con(*c, ix), args.as_slice())),
                        ITy::App(h, args) => Some((ZonkHead::App(*h), args.as_slice())),
                        ITy::Fn(f) => {
                            for t in &f.effect.failures {
                                pending.push(ZonkStep::Count(t, depth.saturating_add(1)));
                            }
                            if let Some(st) = f.effect.var.and_then(|v| {
                                usize::try_from(v.0).ok().and_then(|i| self.effs.get(i))
                            }) {
                                for t in &st.failures {
                                    pending.push(ZonkStep::Count(t, depth.saturating_add(1)));
                                }
                            }
                            Some((ZonkHead::Fn(f), f.params.as_slice()))
                        }
                        // 篩型の子は基だけである。基を zonk してから包み直す。
                        ITy::Refined(r) => Some((
                            ZonkHead::Refined(r.binder.clone(), &r.pred),
                            std::slice::from_ref(&r.base),
                        )),
                        ITy::Var(v) => {
                            result = ITy::Var(self.root(*v));
                            None
                        }
                        ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {
                            result = t.clone();
                            None
                        }
                    };
                    if let Some((head, args)) = children {
                        pending.push(ZonkStep::Args {
                            head,
                            remaining: args.iter(),
                            // 短い型引数列で Vec の最小伸長分を繰り返し確保しない。
                            // 初期確保は四要素以下とし、型の予算より先に大きく確保しない。
                            built: Vec::with_capacity(args.len().min(4)),
                            depth: depth.saturating_add(1),
                            has_child: false,
                        });
                    }
                }
                ZonkStep::Count(mut t, depth) => {
                    let mut links = 0usize;
                    while let ITy::Var(v) = t {
                        if tracking {
                            links = links.saturating_add(1);
                        }
                        if tracking && links > self.vars.len().saturating_add(1) {
                            return Err(TypeLimit::Depth);
                        }
                        if tracking && self.diagnosed_whole(*v) {
                            t = &ITy::Error;
                            break;
                        }
                        match self
                            .provenance_shape(*v, tracking)
                            .or_else(|| self.node(*v).and_then(|n| n.binding.as_ref()))
                        {
                            Some(bound) => t = bound,
                            None => break,
                        }
                    }
                    budget.enter(depth)?;
                    let next = depth.saturating_add(1);
                    match t {
                        ITy::Con(_, ts, _) | ITy::App(_, ts) => {
                            pending.extend(ts.iter().map(|t| ZonkStep::Count(t, next)))
                        }
                        ITy::Fn(f) => {
                            pending.push(ZonkStep::Count(&f.ret, next));
                            pending.extend(
                                f.params
                                    .iter()
                                    .chain(&f.effect.failures)
                                    .map(|t| ZonkStep::Count(t, next)),
                            );
                            if let Some(st) = f.effect.var.and_then(|v| {
                                usize::try_from(v.0).ok().and_then(|i| self.effs.get(i))
                            }) {
                                pending
                                    .extend(st.failures.iter().map(|t| ZonkStep::Count(t, next)));
                            }
                        }
                        ITy::Refined(r) => {
                            pending.push(ZonkStep::Count(&r.base, next));
                        }
                        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
                    }
                }
                ZonkStep::Args {
                    head,
                    mut remaining,
                    mut built,
                    depth,
                    has_child,
                } => {
                    if has_child {
                        built.push(std::mem::replace(&mut result, ITy::Error));
                    }
                    if let Some(child) = remaining.next() {
                        pending.push(ZonkStep::Args {
                            head,
                            remaining,
                            built,
                            depth,
                            has_child: true,
                        });
                        pending.push(ZonkStep::Visit(child, depth));
                    } else {
                        match head {
                            ZonkHead::Con(c, ix) => result = ITy::Con(c, built, ix.clone()),
                            ZonkHead::App(h) => {
                                result = match self.head(h) {
                                    Some(TyHead::Con(c)) => {
                                        ITy::Con(c, built, crate::types::builtin::RangeIndex::TOP)
                                    }
                                    Some(TyHead::Param(i)) => ITy::App(IHead::Param(i), built),
                                    None => ITy::App(h, built),
                                };
                            }
                            ZonkHead::Fn(f) => {
                                pending.push(ZonkStep::Return(f, built));
                                pending.push(ZonkStep::Visit(&f.ret, depth));
                            }
                            ZonkHead::Refined(binder, pred) => {
                                // 子は基の一つだけである。組み立ての経路が欠けた場合は
                                // 篩を黙って落とさず、誤りの型として残す。
                                if let Some(base) = built.into_iter().next() {
                                    result = ITy::Refined(Box::new(IRefinedTy {
                                        base,
                                        binder,
                                        pred: crate::types::refine::SharedPred::clone(pred),
                                    }));
                                } else {
                                    result = ITy::Error;
                                }
                            }
                        }
                    }
                }
                ZonkStep::Return(f, params) => {
                    result = ITy::Fn(Box::new(IFnTy {
                        contract: self.resolve_contract(&f.contract),
                        params,
                        ret: result,
                        effect: f.effect.clone(),
                    }));
                }
            }
        }
        Ok(result)
    }
    /// `self.zonk(t).has_refinement()` と同じ答えを、型を組み立てずに束縛と
    /// 子の位置を辿って返す。篩型は基を問わず真なので、篩の位置だけを覚える。
    /// zonk と同じ深さ・節の予算を使う。上限を超えた場合と束縛を辿れない場合は、
    /// 篩が無いと確かめられないので真を返す。偽は篩の義務を捨てる側の答えなので、
    /// 確かめられないときに偽を返すと、篩の位置への流れを義務なしに受ける経路が
    /// 開く。上限を超える型は流れの検査が別に断るので、真を返しても受理は広げない。
    pub(super) fn has_refinement_reachable(&self, t: &ITy) -> bool {
        let tracking = !self.provenance.diagnosed_roots.is_empty();
        let mut budget = TypeBudget::default();
        let mut pending = vec![RefinementStep::Check(t, 1)];
        let mut found = false;
        while let Some(step) = pending.pop() {
            match step {
                RefinementStep::Check(t, depth) => {
                    let linked = self.follow_type_links(t, tracking);
                    if budget.enter(depth).is_err() {
                        return true;
                    }
                    let next = depth.saturating_add(1);
                    match linked {
                        None => return true,
                        // 診断済みの変数は zonk で誤りの型になる。篩も子も持たない。
                        Some(TypeLink::Error) => {}
                        Some(TypeLink::Type(t)) => match t {
                            ITy::Refined(refined) => {
                                found = true;
                                pending.push(RefinementStep::Check(&refined.base, next));
                            }
                            ITy::Con(_, args, _) | ITy::App(_, args) => {
                                pending.extend(
                                    args.iter().map(|child| RefinementStep::Check(child, next)),
                                );
                            }
                            ITy::Fn(function) => {
                                // zonk は関数型の潜在エフェクトを展開せずに保持する。
                                // そのため、失敗の型は束縛を辿らずに現れた形だけで見る。
                                if function.effect.failures.iter().any(ITy::has_refinement) {
                                    found = true;
                                }
                                for failure in &function.effect.failures {
                                    pending.push(RefinementStep::Count(failure, next));
                                }
                                if let Some(state) = function.effect.var.and_then(|v| {
                                    usize::try_from(v.0).ok().and_then(|i| self.effs.get(i))
                                }) {
                                    for failure in &state.failures {
                                        pending.push(RefinementStep::Count(failure, next));
                                    }
                                }
                                pending.push(RefinementStep::Check(&function.ret, next));
                                pending.extend(
                                    function
                                        .params
                                        .iter()
                                        .map(|child| RefinementStep::Check(child, next)),
                                );
                            }
                            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
                        },
                    }
                }
                // zonk は潜在エフェクトの失敗の型を組み立てないが、予算には数える。
                // 数える範囲を揃えないと、上限に達する型で答えが変わる。
                RefinementStep::Count(t, depth) => {
                    let linked = self.follow_type_links(t, tracking);
                    if budget.enter(depth).is_err() {
                        return true;
                    }
                    let next = depth.saturating_add(1);
                    match linked {
                        None => return true,
                        Some(TypeLink::Error) => {}
                        Some(TypeLink::Type(t)) => match t {
                            ITy::Con(_, args, _) | ITy::App(_, args) => {
                                pending.extend(
                                    args.iter().map(|child| RefinementStep::Count(child, next)),
                                );
                            }
                            ITy::Fn(function) => {
                                for failure in &function.effect.failures {
                                    pending.push(RefinementStep::Count(failure, next));
                                }
                                if let Some(state) = function.effect.var.and_then(|v| {
                                    usize::try_from(v.0).ok().and_then(|i| self.effs.get(i))
                                }) {
                                    for failure in &state.failures {
                                        pending.push(RefinementStep::Count(failure, next));
                                    }
                                }
                                pending.push(RefinementStep::Count(&function.ret, next));
                                pending.extend(
                                    function
                                        .params
                                        .iter()
                                        .map(|child| RefinementStep::Count(child, next)),
                                );
                            }
                            ITy::Refined(refined) => {
                                pending.push(RefinementStep::Count(&refined.base, next));
                            }
                            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
                        },
                    }
                }
            }
        }
        found
    }
    /// 義務を省けるのは、第二相でも層が現れないと確定する型だけである。
    /// 通常の束縛は芯しか持たないため、固定した注釈の控えと、出どころから
    /// 層を得る変数も調べる（設計書 02-05「Determining refinement layers」）。
    pub(super) fn may_gain_refinement(&self, ty: &ITy) -> bool {
        let mut pending = vec![(ty, 1)];
        let mut budget = TypeBudget::default();
        while let Some((ty, depth)) = pending.pop() {
            if budget.enter(depth).is_err() {
                return true;
            }
            let next = depth.saturating_add(1);
            match ty {
                ITy::Var(v) => {
                    let Some(node) = self.node(*v) else {
                        return true;
                    };
                    if !node.fixed
                        || self.layers.as_ref().is_some_and(|state| {
                            state.known.iter().any(|(variable, _)| {
                                matches!(variable, ITy::Var(w) if self.root(*v) == self.root(*w))
                            })
                        })
                    {
                        return true;
                    }
                    let Some(bound) = &node.binding else {
                        return true;
                    };
                    pending.push((bound, next));
                }
                ITy::Refined(_) => return true,
                ITy::Con(_, args, _) | ITy::App(_, args) => {
                    pending.extend(args.iter().map(|child| (child, next)));
                }
                ITy::Fn(function) => {
                    pending.extend(function.params.iter().map(|child| (child, next)));
                    pending.push((&function.ret, next));
                    pending.extend(function.effect.failures.iter().map(|child| (child, next)));
                    if let Some(state) = function
                        .effect
                        .var
                        .and_then(|v| usize::try_from(v.0).ok().and_then(|i| self.effs.get(i)))
                    {
                        pending.extend(state.failures.iter().map(|child| (child, next)));
                    }
                }
                ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
            }
        }
        false
    }
    /// zonk と同じ規則で型変数の束縛を辿る。深さの上限を超えたら `None` を返し、
    /// 診断済みの変数は誤りの型として返す。
    fn follow_type_links<'a>(&'a self, mut t: &'a ITy, tracking: bool) -> Option<TypeLink<'a>> {
        let mut links = 0usize;
        while let ITy::Var(v) = t {
            if tracking {
                links = links.saturating_add(1);
                if links > self.vars.len().saturating_add(1) {
                    return None;
                }
                if self.diagnosed_whole(*v) {
                    return Some(TypeLink::Error);
                }
            }
            match self
                .provenance_shape(*v, tracking)
                .or_else(|| self.node(*v).and_then(|n| n.binding.as_ref()))
            {
                Some(bound) => t = bound,
                None => break,
            }
        }
        Some(TypeLink::Type(t))
    }
    pub(super) fn head(&self, h: IHead) -> Option<TyHead> {
        match h {
            IHead::Param(i) => Some(TyHead::Param(i)),
            IHead::Var(v) => self.heads.get(&self.root(v).0).cloned(),
        }
    }
    pub fn finalize_head(&self, h: IHead, r: &ResolveOutput) -> TyHead {
        self.head(h).unwrap_or_else(|| {
            TyHead::Con(TyCon::Adt(
                r.stdlib("Benitoite.Option.Option")
                    .unwrap_or(crate::base::BindingId(u32::MAX)),
            ))
        })
    }
    pub(super) fn invalid_contract(&self, ty: &ITy) -> bool {
        let mut pending = vec![self.zonk(ty)];
        while let Some(ty) = pending.pop() {
            match ty {
                ITy::Fn(f) => {
                    if self.contract_names(&f.contract).is_none_or(|names| {
                        names.len() != f.params.len()
                            || names.iter().collect::<BTreeSet<_>>().len() != names.len()
                    }) {
                        return true;
                    }
                    pending.extend(self.failure_types(&f.effect));
                    pending.extend(f.params);
                    pending.push(f.ret);
                }
                ITy::Con(_, args, _) | ITy::App(_, args) => pending.extend(args),
                // 契約の検査は基の型で決まる。篩の述語は値の義務が扱う。
                ITy::Refined(r) => pending.push(r.base),
                ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
            }
        }
        false
    }
    pub fn finalize(&self, t: &ITy, r: &ResolveOutput) -> Ty {
        let ty = self.zonk(t);
        let ty = if self.interval_input && ty.has_refinement() {
            super::generate::erase_refinements(&ty).unwrap_or(ty)
        } else {
            ty
        };
        self.finalize_zonked(ty, r)
    }

    /// 回復用の誤りを断る読み取りでは、誤りの確認と具体化の展開を共有する。
    pub fn finalize_valid(&self, t: &ITy, r: &ResolveOutput) -> Option<Ty> {
        let normalized = self.zonk(t);
        let normalized = if self.interval_input && normalized.has_refinement() {
            super::generate::erase_refinements(&normalized).unwrap_or(normalized)
        } else {
            normalized
        };
        (!has_error(&normalized)).then(|| self.finalize_zonked(normalized, r))
    }

    fn finalize_zonked(&self, t: ITy, r: &ResolveOutput) -> Ty {
        match t {
            ITy::Var(_) | ITy::Error => super::decls::unit(),
            ITy::Con(c, a, ix) => Ty::Con(c, a.iter().map(|t| self.finalize(t, r)).collect(), ix),
            ITy::Fn(f)
                if self.contract_names(&f.contract).is_none_or(|names| {
                    names.len() != f.params.len()
                        || names.iter().collect::<BTreeSet<_>>().len() != names.len()
                }) =>
            {
                super::decls::unit()
            }
            ITy::Fn(f) => Ty::Fn(Box::new(FnTy {
                param_names: self.contract_names(&f.contract).unwrap_or_default(),
                params: f.params.iter().map(|t| self.finalize(t, r)).collect(),
                ret: self.finalize(&f.ret, r),
                effects: self.finalize_effect(&f.effect),
            })),
            ITy::Param(i) => Ty::Param(i),
            ITy::Rigid { clause, index } => Ty::Rigid { clause, index },
            // 基を確定し、束縛名と述語はそのまま保って `Ty::refined` で作り直す。
            ITy::Refined(rf) => {
                let IRefinedTy { base, binder, pred } = *rf;
                Ty::refined_shared(self.finalize_zonked(base, r), binder, pred)
            }
            ITy::App(h, a) => {
                let args = a.iter().map(|t| self.finalize(t, r)).collect();
                match self.finalize_head(h, r) {
                    TyHead::Con(c) => Ty::Con(c, args, crate::types::builtin::RangeIndex::TOP),
                    TyHead::Param(i) => Ty::App(i, args),
                }
            }
        }
    }
    /// 解いた全てのエフェクトの包含の制約（登録の順）。コードの探索の検査がエフェクトの出どころの表を
    /// 作るために読む（[`super::ide_effects`]）。[`Solver::keep_effect_constraints`] を呼んだ本体で、
    /// エフェクトの検査（`solve_effects`）が制約の一覧を消費した後にだけ呼ぶ。消費の前に呼ぶと写しが
    /// 空なので、その誤りを判定で止める。
    pub(super) fn effect_constraints(&self) -> &[EffectConstraint] {
        debug_assert!(
            self.kept_effects.is_some() && self.effects.is_empty(),
            "the effect constraints are read before the effect check consumed them, or without keeping them"
        );
        self.kept_effects.as_deref().unwrap_or(&[])
    }
    /// 試験だけ: エフェクトの行の解いた状態が控えた、名前のエフェクトの要素ごとの由来の位置。
    #[cfg(test)]
    pub(super) fn effect_state_origins(&self, effect: &IEffect) -> Vec<(EffectName, Span)> {
        effect
            .var
            .and_then(|var| usize::try_from(var.0).ok())
            .and_then(|index| self.effs.get(index))
            .map(|state| {
                state
                    .origins
                    .iter()
                    .filter_map(|(elem, span)| match elem {
                        Elem::Name(name) => Some((name.clone(), *span)),
                        Elem::Var(_) => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
    /// コードの探索の検査だけ: エフェクトの検査が制約の一覧を消費するときに、写しを残す。
    pub(super) fn keep_effect_constraints(&mut self) {
        self.kept_effects = Some(Vec::new());
    }
    /// 保護本体の最小効果へ流れ込む推論用の行だけをたどる。
    /// 呼ばない lambda の潜在効果など、構文上だけ内側にある行は含めない。
    pub fn effect_inputs(&self, effect: &IEffect) -> BTreeSet<u32> {
        let mut predecessors: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for (sub, sup, _, _, _) in &self.effects {
            if let (Some(source), Some(target)) = (sub.var, sup.var) {
                predecessors.entry(target.0).or_default().push(source.0);
            }
        }
        let mut found = BTreeSet::new();
        let mut pending: Vec<_> = effect.var.into_iter().map(|row| row.0).collect();
        while let Some(row) = pending.pop() {
            if found.insert(row)
                && let Some(sources) = predecessors.get(&row)
            {
                pending.extend(sources);
            }
        }
        found
    }
    pub fn finalize_effect(&self, e: &IEffect) -> EffectSet {
        let mut out = e
            .var
            .and_then(|v| usize::try_from(v.0).ok().and_then(|i| self.effs.get(i)))
            .map_or_else(|| e.fixed.clone(), |s| e.fixed.union(&s.set));
        out.failures.clear();
        for ty in self.failure_types(e) {
            out.insert_failure(self.finalize_failure_type(&ty));
        }
        out
    }
    fn finalize_failure_type(&self, t: &ITy) -> Ty {
        self.finalize_failure_type_normalized(&self.zonk(t))
    }
    // 子は入口の zonk で正規化済みなので、部分木を改めて展開しない。
    // 潜在効果は zonk が未正規化のまま保持するため、finalize_effect の各 Fail の入口で
    // 正規化する（設計書 02-05「Constraint solving」）。
    #[inline(never)]
    fn finalize_failure_type_normalized(&self, t: &ITy) -> Ty {
        match t {
            ITy::Var(_) | ITy::Error => super::decls::unit(),
            ITy::Con(c, ts, ix) => Ty::Con(
                *c,
                ts.iter()
                    .map(|t| self.finalize_failure_type_normalized(t))
                    .collect(),
                ix.clone(),
            ),
            ITy::Fn(f) => Ty::Fn(Box::new(FnTy {
                param_names: self.contract_names(&f.contract).unwrap_or_default(),
                params: f
                    .params
                    .iter()
                    .map(|t| self.finalize_failure_type_normalized(t))
                    .collect(),
                ret: self.finalize_failure_type_normalized(&f.ret),
                effects: self.finalize_effect(&f.effect),
            })),
            ITy::Param(i) => Ty::Param(*i),
            ITy::Rigid { clause, index } => Ty::Rigid {
                clause: *clause,
                index: *index,
            },
            // 基を確定し、束縛名と述語はそのまま保って `Ty::refined` で作り直す。
            ITy::Refined(rf) => Ty::refined_shared(
                self.finalize_failure_type_normalized(&rf.base),
                rf.binder.clone(),
                crate::types::refine::SharedPred::clone(&rf.pred),
            ),
            ITy::App(h, ts) => {
                let ts = ts
                    .iter()
                    .map(|t| self.finalize_failure_type_normalized(t))
                    .collect();
                match self.head(*h) {
                    Some(TyHead::Con(c)) => Ty::Con(c, ts, crate::types::builtin::RangeIndex::TOP),
                    Some(TyHead::Param(i)) => Ty::App(i, ts),
                    None => super::decls::unit(),
                }
            }
        }
    }
    pub fn unresolved_type(&self, t: &ITy) -> bool {
        let mut pending = vec![self.zonk(t)];
        while let Some(t) = pending.pop() {
            match t {
                ITy::Var(_) => return true,
                ITy::App(IHead::Var(v), ts) => {
                    if self.head(IHead::Var(v)).is_none() {
                        return true;
                    }
                    pending.extend(ts);
                }
                ITy::Fn(f) => {
                    pending.extend(self.failure_types(&f.effect));
                    pending.extend(f.params);
                    pending.push(f.ret);
                }
                ITy::Con(_, ts, _) | ITy::App(_, ts) => pending.extend(ts),
                // 篩は値の型の形を変えず、基の変数だけを見れば足りる。
                ITy::Refined(r) => pending.push(r.base),
                ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
            }
        }
        false
    }
    /// 未確定の型が、制約の無い値の型変数だけからなるか。`IHead::Var`・未確定の契約・
    /// 制約の付いた型変数・関数型を含むときは偽にする（文脈から除く候補にしない）。
    pub(super) fn only_unconstrained_vars(&self, t: &ITy) -> bool {
        let mut pending = vec![self.zonk(t)];
        while let Some(t) = pending.pop() {
            match t {
                ITy::Var(v) => {
                    let Some(node) = self.node(v) else {
                        return false;
                    };
                    if node.binding.is_some() || node.constrained {
                        return false;
                    }
                }
                ITy::Con(_, args, _) => pending.extend(args),
                ITy::Refined(refined) => pending.push(refined.base),
                ITy::Param(_) | ITy::Rigid { .. } => {}
                ITy::Fn(_) | ITy::App(..) | ITy::Error => return false,
            }
        }
        true
    }

    pub fn contains_error(&self, t: &ITy) -> bool {
        has_error(&self.zonk(t))
    }
    fn occurs(&self, v: TyVar, t: &ITy) -> bool {
        let mut todo = vec![self.zonk(t)];
        while let Some(t) = todo.pop() {
            match t {
                ITy::Var(w) => {
                    if self.root(v) == self.root(w) {
                        return true;
                    }
                }
                ITy::Con(_, a, _) | ITy::App(_, a) => todo.extend(a),
                // 篩型の中の変数も基の中にある。
                ITy::Refined(r) => todo.push(r.base),
                ITy::Fn(f) => {
                    todo.extend(self.failure_types(&f.effect));
                    todo.extend(f.params);
                    todo.push(f.ret);
                }
                ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
            }
        }
        false
    }
    fn bind(&mut self, v: TyVar, t: &ITy) -> Result<(), DiagCode> {
        // 型変数は本体の値の文脈で作られ、値は `Local`・`ArgSlot` で指す。呼び出し先の
        // 関数型の引数を指す `Bound(o)` を型変数へ結ぶと、別の深さの位置で読んだときに
        // 別の引数を指す型になる。型引数は呼び出しの文脈で形成するので、内側で束縛
        // されない番号を持つ篩は結ぶ前に落とす（Lean の `Ty.Annotation` と `Tel`。
        // 設計書 01-12「Refinement normal forms and constraint interpretation」）。落とした篩は、その流れの義務が
        // 元の型との間で検査する（設計書 02-05「Determining refinement layers」）。
        debug_assert!(
            !self.layers_finished || matches!(t, ITy::Error),
            "L5: 第二相の後の束縛"
        );
        let erased;
        let t = if !self.skip_provenance && t.has_refinement() {
            erased = super::generate::erase_refinements(t).unwrap_or_else(|| t.clone());
            &erased
        } else {
            t
        };
        let t = &sanitize_value_scope(t, 0);
        if !matches!(t, ITy::Var(_)) && self.occurs(v, t) {
            return Err(DiagCode::E0404);
        }
        let clauses = self.node(v).map_or_else(Vec::new, |n| n.clauses.clone());
        self.restrict_clauses(t, &clauses)?;
        if let ITy::Var(w) = t {
            let (v, w) = (self.root(v), self.root(*w));
            if v != w {
                let constrained = self.node(v).is_some_and(|n| n.constrained)
                    || self.node(w).is_some_and(|n| n.constrained);
                if let Some(n) = self.node_mut(v) {
                    n.parent = w.0;
                }
                if constrained && let Some(n) = self.node_mut(w) {
                    n.constrained = true;
                }
                self.provenance.connect(v.0, w.0);
            }
            return Ok(());
        }
        let constrained = self.node(v).is_some_and(|n| n.constrained);
        if let Some(n) = self.node_mut(v) {
            n.binding = Some(t.clone());
        }
        if constrained {
            self.mark_ty_vars(t);
        }
        Ok(())
    }
    fn restrict_clauses(&mut self, t: &ITy, clauses: &[NodeId]) -> Result<(), DiagCode> {
        let mut pending = vec![self.zonk(t)];
        let mut vars = BTreeSet::new();
        let mut effects = BTreeSet::new();
        while let Some(t) = pending.pop() {
            self.clause_scope_node(t, clauses, &mut pending, &mut vars, &mut effects)?;
        }
        // 失敗した単一化で範囲を変えない。型がまだ未定の子の変数も狭め、後から剛な型が
        // 入る逃げを防ぐ。変数どうしの結合では両者の範囲の共通部分になる（01-12 の Δ）。
        for v in vars {
            if let Some(n) = self.node_mut(TyVar(v)) {
                n.clauses.retain(|clause| clauses.contains(clause));
            }
        }
        // 関数型の潜在効果の変数も同じ文脈に限る。狭めた後に、その変数へ原子や失敗の
        // 型が流入する経路は、`restrict_effect_clauses` と `propagate_effects` の
        // 流入の検査が断る（設計書 01-06「Typing effect declarations and handlers
        // (first release)」）。
        for v in effects {
            self.restrict_effect_clauses(EffInfer(v), clauses)?;
        }
        Ok(())
    }
    /// 一つの型の節のスコープを調べ、子と未定の型変数・効果の変数を集める。
    fn clause_scope_node(
        &mut self,
        t: ITy,
        clauses: &[NodeId],
        pending: &mut Vec<ITy>,
        vars: &mut BTreeSet<u32>,
        effects: &mut BTreeSet<u32>,
    ) -> Result<(), DiagCode> {
        match t {
            ITy::Rigid { clause, index } if !clauses.contains(&clause) => {
                self.escaped = Some(Escape::Type { clause, index });
                Err(DiagCode::E0401)
            }
            ITy::Con(_, args, index) => {
                // 節の剛な範囲の変数は、その変数を束縛する節の内側の型でだけ使える。
                // 型パラメータの剛な型と同じく、束縛の外の変数へは逃がさない
                // （設計書 01-06「Typing effect declarations and handlers (first release)」）。
                if let Some((clause, index, _)) = index
                    .clause_variable()
                    .filter(|(clause, _, _)| !clauses.contains(clause))
                {
                    self.escaped = Some(Escape::Range { clause, index });
                    return Err(DiagCode::E0401);
                }
                pending.extend(args);
                Ok(())
            }
            ITy::App(_, args) => {
                pending.extend(args);
                Ok(())
            }
            // 剛な型の範囲は基の型で決まる。
            ITy::Refined(r) => {
                pending.push(r.base);
                Ok(())
            }
            ITy::Fn(f) => {
                // 関数型の潜在効果の原子も、その節の内側でだけ使える。
                if let Some((clause, index, _)) = f.effect.fixed.names.iter().find_map(|atom| {
                    atom.index()
                        .clause_variable()
                        .filter(|(clause, _, _)| !clauses.contains(clause))
                }) {
                    self.escaped = Some(Escape::Range { clause, index });
                    return Err(DiagCode::E0401);
                }
                if let Some(v) = f.effect.var {
                    effects.insert(v.0);
                    // 効果の変数へ既に流れ込んだ原子も、許される節の集合の外へは
                    // 出せない。後から流入する原子は `propagate_effects` の流入の
                    // 検査が断る（設計書 01-06「Typing effect declarations and handlers
                    // (first release)」）。
                    if let Ok(index) = usize::try_from(v.0)
                        && let Some(state) = self.effs.get(index)
                        && let Some((clause, position, _)) =
                            state.set.names.iter().find_map(|atom| {
                                atom.index()
                                    .clause_variable()
                                    .filter(|(clause, _, _)| !clauses.contains(clause))
                            })
                    {
                        self.escaped = Some(Escape::Range {
                            clause,
                            index: position,
                        });
                        return Err(DiagCode::E0401);
                    }
                }
                pending.extend(self.failure_types(&f.effect));
                pending.extend(f.params);
                pending.push(f.ret);
                Ok(())
            }
            ITy::Var(v) => {
                vars.insert(v.0);
                Ok(())
            }
            ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => Ok(()),
        }
    }
    /// 効果の変数に許される節を狭め、既に流れ込んだ原子と失敗の型も確かめる。
    /// 関数型の潜在効果を外の文脈の型変数へ結ぶときに呼ぶ（設計書 01-06
    /// 「Typing effect declarations and handlers (first release)」）。
    fn restrict_effect_clauses(
        &mut self,
        effect: EffInfer,
        clauses: &[NodeId],
    ) -> Result<(), DiagCode> {
        let Some(index) = usize::try_from(effect.0).ok() else {
            return Ok(());
        };
        let Some(state) = self.effs.get(index) else {
            return Ok(());
        };
        let narrowed: Vec<NodeId> = state
            .clauses
            .iter()
            .copied()
            .filter(|clause| clauses.contains(clause))
            .collect();
        let names = state.set.names.clone();
        let failures = state.failures.clone();
        // 狭めた後の集合で、既に解けた原子と失敗の型を確かめる。名前付きの原子は
        // 節の境界で Top に広げる経路があり、その外へ残るものだけを断る。
        for name in &names {
            if let Some((clause, position, _)) = name.index().clause_variable()
                && !narrowed.contains(&clause)
            {
                self.escaped = Some(Escape::Range {
                    clause,
                    index: position,
                });
                return Err(DiagCode::E0401);
            }
        }
        for failure in &failures {
            self.restrict_scope(failure, &narrowed)?;
        }
        if let Some(state) = self.effs.get_mut(index) {
            state.clauses = narrowed;
        }
        Ok(())
    }
    /// 型に現れる節の剛な型と範囲の変数が、許される節の内側だけにあることを確かめる。
    /// 型変数と関数型の潜在効果の変数も、その集合へ狭める。失敗の型の最初の流入で、
    /// 関数型の中の効果の変数に後から原子や失敗の型が入る逃げを防ぐためである
    /// （設計書 01-06「Typing effect declarations and handlers (first release)」）。
    fn restrict_scope(&mut self, t: &ITy, clauses: &[NodeId]) -> Result<(), DiagCode> {
        self.restrict_clauses(t, clauses)
    }
    fn bind_head(&mut self, h: IHead, to: TyHead) -> Result<(), DiagCode> {
        match self.head(h) {
            Some(old) if old != to => Err(DiagCode::E0401),
            Some(_) => Ok(()),
            None => {
                if let IHead::Var(v) = h {
                    self.heads.insert(self.root(v).0, to);
                }
                Ok(())
            }
        }
    }
    pub fn equal(&mut self, a: &ITy, b: &ITy, reason: &Reason) -> Result<(), DiagCode> {
        let result = self.core_equal(a, b, reason);
        if result.is_ok()
            && !self.skip_provenance
            && reason.kind != ReasonKind::Try
            && (self.layers.is_some() || a.has_refinement() || b.has_refinement())
        {
            self.layer_state()
                .equal_pair(a.clone(), b.clone(), reason.clone());
        }
        result
    }
    fn core_equal(&mut self, a: &ITy, b: &ITy, reason: &Reason) -> Result<(), DiagCode> {
        self.clear_escape();
        let result = self.equal_with_outer(a, b, reason, a, b);
        if result.is_ok() && !self.contains_error(a) && !self.contains_error(b) {
            self.record_provenance(a, b, reason);
        }
        result
    }
    /// 右側が zonk 済みと分かっている単一化。左側だけを展開し、右側を展開し直さない。
    /// 由来の記録は、右側が zonk 済みでも元の呼び出しと同じ組になる。
    fn equal_zonked_right(&mut self, a: &ITy, b: &ITy, reason: &Reason) -> Result<(), DiagCode> {
        self.clear_escape();
        let a_zonked = self.zonk_checked(a).map_err(|_| DiagCode::E0208)?;
        let result = self.equal_after_zonk(&a_zonked, b, reason, a, b);
        // 単一化が変数へ誤りの型を入れた場合に備え、記録の可否は元の型を
        // 展開し直して確かめる。右側を zonk し直さないのは、展開の重なりを
        // 避けるための近道であり、確かめる条件は変えない。
        if result.is_ok() && !self.contains_error(a) && !self.contains_error(b) {
            self.record_provenance(a, b, reason);
        }
        result
    }
    /// 基の型 `base`（zonk 済み）を `to` に結ぶ。`to` が束縛の無い新しい変数で、
    /// `base` が型変数も誤りも含まないなら、`equal` の中の zonk と誤りの走査を
    /// 重ねず、束縛と由来の記録だけを行う。結果と記録する組は `equal` と同じである。
    fn equal_base(&mut self, to: &ITy, base: &ITy, reason: &Reason) -> Result<(), DiagCode> {
        if let ITy::Var(v) = to
            && self.is_free_variable(*v)
            && !contains_var_or_error(base)
        {
            self.clear_escape();
            let result = self.bind(*v, base);
            if result.is_ok() {
                self.record_provenance(to, base, reason);
            }
            return result;
        }
        self.equal_zonked_right(to, base, reason)
    }
    /// `zonk` がそのまま変数を返すか。診断済みの変数は誤りの型になるので含めない。
    fn is_free_variable(&self, v: TyVar) -> bool {
        let tracking = !self.provenance.diagnosed_roots.is_empty();
        self.root(v) == v
            && self.provenance_shape(v, tracking).is_none()
            && !(tracking && self.diagnosed_whole(v))
            && self.node(v).is_none_or(|n| n.binding.is_none())
    }
    /// 独自の診断で扱った単一化の脱出情報を、後の報告へ残さない。
    pub(super) fn clear_escape(&mut self) {
        self.escaped = None;
    }
    // 関数の入れ子のエフェクトが一致しない場合も、制約の外側の期待と実際を示す。
    // solve_effects は (実際, 期待) の対を受け取る（設計書 02-05「Error reporting and continuing checking」）。
    #[inline(never)]
    fn equal_with_outer(
        &mut self,
        a: &ITy,
        b: &ITy,
        reason: &Reason,
        expected: &ITy,
        found: &ITy,
    ) -> Result<(), DiagCode> {
        let a = self.zonk_checked(a).map_err(|_| DiagCode::E0208)?;
        let b = self.zonk_checked(b).map_err(|_| DiagCode::E0208)?;
        let result = self.equal_after_zonk(&a, &b, reason, expected, found);
        debug_assert!(
            self.skip_provenance
                || self.layers_finished
                || result != Err(DiagCode::E0401)
                || (!a.has_refinement() && !b.has_refinement())
                || super::generate::erase_refinements(&a).unwrap_or(a.clone())
                    != super::generate::erase_refinements(&b).unwrap_or(b.clone()),
            "L2: 層だけの不一致を芯で拒否"
        );
        result
    }
    /// 両側を zonk した後の単一化。呼び出し側が zonk 済みの型を渡す経路でも
    /// 同じ手順を通すため、zonk の位置を分けている。
    #[inline(never)]
    fn equal_after_zonk(
        &mut self,
        a: &ITy,
        b: &ITy,
        reason: &Reason,
        expected: &ITy,
        found: &ITy,
    ) -> Result<(), DiagCode> {
        if matches!(a, ITy::Error) || matches!(b, ITy::Error) {
            // 未知なのはこの部分だけであり、相手の複合型の別の部分を無効にしない。
            self.build_values();
            for ty in [&a, &b] {
                if let ITy::Var(v) = ty
                    && !self.known_value_part(v.0, &[])
                {
                    self.bind(*v, &ITy::Error)?;
                }
            }
            return Ok(());
        }
        match (&a, &b) {
            (ITy::Var(v), t) | (t, ITy::Var(v)) => self.bind(*v, t),
            (ITy::Con(c, x, ix), ITy::Con(d, y, iy))
                if c == d && ix == iy && x.len() == y.len() =>
            {
                for (a, b) in x.iter().zip(y) {
                    self.equal_with_outer(a, b, reason, expected, found)?;
                }
                Ok(())
            }
            (ITy::Param(i), ITy::Param(j)) if i == j => Ok(()),
            (
                ITy::Rigid {
                    clause: a,
                    index: i,
                },
                ITy::Rigid {
                    clause: b,
                    index: j,
                },
            ) if a == b && i == j => Ok(()),
            (ITy::Fn(x), ITy::Fn(y)) => {
                if x.params.len() != y.params.len() {
                    return Err(DiagCode::E0402);
                }
                self.equal_contracts(&x.contract, &y.contract, x.params.len())?;
                for (a, b) in x.params.iter().zip(&y.params) {
                    self.equal_with_outer(a, b, reason, expected, found)?;
                }
                self.equal_with_outer(&x.ret, &y.ret, reason, expected, found)?;
                self.equal_function_effects(&x.effect, &y.effect, reason, expected, found);
                Ok(())
            }
            (ITy::Refined(x), ITy::Refined(y)) if !self.skip_provenance => {
                self.equal_with_outer(&x.base, &y.base, reason, expected, found)
            }
            (ITy::Refined(x), y) if !self.skip_provenance => {
                self.equal_with_outer(&x.base, y, reason, expected, found)
            }
            (x, ITy::Refined(y)) if !self.skip_provenance => {
                self.equal_with_outer(x, &y.base, reason, expected, found)
            }
            (ITy::Refined(x), ITy::Refined(y)) => {
                self.equal_with_outer(&x.base, &y.base, reason, expected, found)?;
                if refined_norm(&x.pred, &x.binder) == refined_norm(&y.pred, &y.binder) {
                    Ok(())
                } else {
                    Err(DiagCode::E0401)
                }
            }
            (ITy::App(h, x), ITy::Con(c, y, ix)) | (ITy::Con(c, y, ix), ITy::App(h, x))
                if ix == &crate::types::builtin::RangeIndex::TOP && x.len() == y.len() =>
            {
                self.bind_head(*h, TyHead::Con(*c))?;
                for (a, b) in x.iter().zip(y) {
                    self.equal_with_outer(a, b, reason, expected, found)?;
                }
                Ok(())
            }
            (ITy::App(h, x), ITy::App(k, y)) if x.len() == y.len() => {
                match (self.head(*h), self.head(*k)) {
                    (Some(a), _) => self.bind_head(*k, a)?,
                    (_, Some(b)) => self.bind_head(*h, b)?,
                    _ => {
                        if let (IHead::Var(a), IHead::Var(b)) = (h, k) {
                            self.bind(*a, &ITy::Var(*b))?;
                        }
                    }
                }
                for (a, b) in x.iter().zip(y) {
                    self.equal_with_outer(a, b, reason, expected, found)?;
                }
                Ok(())
            }
            _ => Err(
                // E0403 は呼び出す値の型（外側の実際の型）が関数でないときだけ出す（設計書 02-05「Error reporting and continuing checking」）。
                if matches!(reason.kind, ReasonKind::Call)
                    && !matches!(self.zonk(found), ITy::Fn(_))
                {
                    DiagCode::E0403
                } else {
                    DiagCode::E0401
                },
            ),
        }
    }
    // EffectConstraint の構築だけに必要な大きい一時値を、型引数を辿る各段に
    // 積まない（設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn equal_function_effects(
        &mut self,
        x: &IEffect,
        y: &IEffect,
        reason: &Reason,
        expected: &ITy,
        found: &ITy,
    ) {
        for (sub, sup) in [(x, y), (y, x)] {
            let constraint = (
                sub.clone(),
                sup.clone(),
                reason.clone(),
                Some((found.clone(), expected.clone())),
                EffectRelation::Structural,
            );
            self.register_effect(constraint, true);
        }
    }
    // 通常の包含制約は重複も登録順に保持する。関数型の不変な一致だけが
    // 既存の全登録制約との重複を省く（設計書 02-05「Constraint solving」）。
    fn register_effect(&mut self, constraint: EffectConstraint, unique: bool) {
        let inserted = self
            .effect_index
            .insert(EffectConstraintKey::new(&constraint));
        if !unique || inserted {
            self.effects.push(constraint);
        }
    }
    fn flow(&mut self, a: &ITy, b: &ITy, r: &Reason) -> Result<bool, DiagCode> {
        let result = self.flow_inner(a, b, r);
        if matches!(result, Ok(true)) && !self.contains_error(a) && !self.contains_error(b) {
            self.record_provenance(a, b, r);
        }
        result
    }
    /// 流れの型の組。行き先に篩が届くか、出どころに篩が届き行き先が束縛の無い
    /// 変数でないときは、両側の篩を消して型の形だけを比べられるようにする。
    /// 篩は生成の時点で作った義務が扱い、消した形の検査が省く条件（不変の位置・
    /// 引数の逆変・効果）は `decompose` が検査する（設計書 02-05「Structural decomposition of refinement obligations」）。
    ///
    /// 行き先が束縛の無い変数なら、変数へ出どころの型を結ぶ。ここで篩を消すと
    /// 出どころの篩が変数へ伝わらず、値の流れの検査が型を失うためである。
    /// 出どころが束縛の無い変数のときも同じ理由で行き先の篩を消さない。
    /// 行き先が未束縛の型変数を含むときも、出どころの篩を消さない。消すと型変数が
    /// 基の型に決まり、呼び出しの後続の引数の推論から篩が失われる。
    /// ただし、出どころの篩が内側で束縛されない値の番号を持つときは消す。その篩は
    /// `bind` が型変数へ結ぶ前に落とすので、型変数を通って別の深さの位置へ逃げない
    /// （設計書 01-12「Refinement normal forms and constraint interpretation」）。
    fn flow_pair(&self, from: &ITy, to: &ITy) -> (ITy, ITy) {
        // 篩が無いことを型の組み立てなしで確かめ、両側に無ければ元の組を返す。
        if !self.has_refinement_reachable(to) && !self.has_refinement_reachable(from) {
            return (from.clone(), to.clone());
        }
        let target = self.zonk(to);
        let source = self.zonk(from);
        (
            erase_flow_refinements(&source),
            erase_flow_refinements(&target),
        )
    }
    fn flow_inner(&mut self, a: &ITy, b: &ITy, r: &Reason) -> Result<bool, DiagCode> {
        self.clear_escape();
        let a = self.zonk_checked(a).map_err(|_| DiagCode::E0208)?;
        let b = self.zonk_checked(b).map_err(|_| DiagCode::E0208)?;
        if matches!(a, ITy::Error) || matches!(b, ITy::Error) {
            // 未知なのはこの部分だけであり、相手の複合型の別の部分を無効にしない。
            self.build_values();
            for ty in [&a, &b] {
                if let ITy::Var(v) = ty
                    && !self.known_value_part(v.0, &[])
                {
                    self.bind(*v, &ITy::Error)?;
                }
            }
            return Ok(true);
        }
        match (&a, &b) {
            (ITy::Var(_), ITy::Var(_)) => Ok(false),
            (ITy::Fn(x), ITy::Var(v)) | (ITy::Var(v), ITy::Fn(x)) => {
                let e = self.fresh_effect_like(*v);
                let shape = ITy::Fn(Box::new(IFnTy {
                    contract: x.contract.clone(),
                    params: x.params.clone(),
                    ret: x.ret.clone(),
                    effect: e.clone(),
                }));
                self.bind(*v, &shape)?;
                let (sub, sup) = if matches!(a, ITy::Fn(_)) {
                    (x.effect.clone(), e)
                } else {
                    (e, x.effect.clone())
                };
                self.register_effect(
                    (sub, sup, r.clone(), Some((a, b)), EffectRelation::Cover),
                    false,
                );
                Ok(true)
            }
            (ITy::Fn(x), ITy::Fn(y)) => {
                if x.params.len() != y.params.len() {
                    return Err(DiagCode::E0402);
                }
                self.equal_contracts(&x.contract, &y.contract, x.params.len())?;
                for (a, b) in x.params.iter().zip(&y.params) {
                    self.core_equal(a, b, r)?;
                }
                self.core_equal(&x.ret, &y.ret, r)?;
                self.register_effect(
                    (
                        x.effect.clone(),
                        y.effect.clone(),
                        r.clone(),
                        Some((a, b)),
                        EffectRelation::Cover,
                    ),
                    false,
                );
                Ok(true)
            }
            // 篩を忘れる向きは、基の型への Flow として受ける。値を新しく
            // 作らず、行き先に篩が無いので義務も作らない。
            (ITy::Refined(x), y) if !matches!(y, ITy::Refined(_) | ITy::Var(_)) => {
                self.core_equal(y, &x.base, r)?;
                Ok(true)
            }
            _ => {
                if r.priority == Priority::Declared
                    && let ITy::Var(v) = a
                {
                    self.declared.insert(self.root(v).0, r.clone());
                    self.provenance.declare(self.root(v).0, r);
                }
                self.core_equal(&b, &a, r)?;
                Ok(true)
            }
        }
    }
    /// 待たせた期待型の位置の流れの行き先を、結果の変数の根に記録する。宣言の側の
    /// 理由で、行き先が篩・関数型・範囲・未確定の変数を持たない型に限る。その型への流れの
    /// 第一相は、篩を消した芯どうしの等しさと同じになるので、先に芯を合わせても
    /// 待たせた流れが課す条件を越えない。
    fn note_awaiting_destination(&mut self, from: &ITy, to: &ITy, reason: &Reason) {
        if reason.priority != Priority::Declared {
            return;
        }
        let ITy::Var(v) = from else {
            return;
        };
        let to = self.zonk(to);
        if self.has_refinement_reachable(&to) || !plain_destination(&to) {
            return;
        }
        let root = self.root(*v).0;
        self.awaiting_destinations
            .insert(root, (to, reason.clone()));
    }

    /// 呼び出しを解くとき、引数の流れより先に、宣言の結果型の芯を待たせた流れの行き先へ
    /// 合わせる。期待型の位置の流れを手順 1 で解く順を保ち、引数の誤りを引数の位置で
    /// 報告するためである（設計書 02-05「Constraint solving」「Error reporting and continuing checking」）。結果の
    /// 変数そのものは結ばない（篩を持つ結果を後で結ぶ）。食い違いはここで報告せず、
    /// 待たせた流れが後で同じ両側を比べて報告する。
    pub(super) fn hint_awaiting_destination(&mut self, result: &ITy, declared: &ITy) {
        let ITy::Var(v) = result else {
            return;
        };
        let root = self.root(*v).0;
        let Some((destination, reason)) = self.awaiting_destinations.get(&root).cloned() else {
            return;
        };
        let declared = self.zonk(declared);
        let core = super::generate::erase_refinements(&declared).unwrap_or(declared);
        if self.core_equal(&destination, &core, &reason).is_err() {
            self.clear_escape();
        }
    }

    // 呼び出しの戻り値の型の変数が宣言の側の制約で先に決まっていれば、戻り値の型どうしを
    // その理由で比べる。食い違いを関数でない値の呼び出しと誤って報告しないためである
    // （設計書 02-05「Error reporting and continuing checking」）。比べる順序は 02-05「Constraint solving」の手順 1 のまま
    // その場で比べ、失敗の報告だけを、引数の流れ込む制約を解いた後へ回す。実際の型の表示に、
    // 引数から決まる型を含めるためである。比べたときは true を返す。
    //
    // ここの単一化は第一相（芯）だけで行い、層の表へは、両方が成り立ったときに元の
    // 呼び出しの組を通常の等しさと同じく一度だけ渡す。展開した後の戻り値の型は篩を
    // 持たない芯なので、それを宣言の側の理由で層の表へ積むと、注釈の側の層が呼び出しの
    // 署名の篩より先に決まり、結果の篩が落ちる（設計書 02-05「Constraint solving」
    // 「Determining refinement layers」）。
    fn call_return(
        &mut self,
        ctx: &mut Body<'_, '_>,
        expected: &ITy,
        found: &ITy,
        reason: &Reason,
    ) -> bool {
        if reason.kind != ReasonKind::Call {
            return false;
        }
        let (ITy::Fn(x), ITy::Fn(y)) = (expected, self.zonk(found)) else {
            return false;
        };
        if x.params.len() != y.params.len() {
            return false;
        }
        let ITy::Var(v) = x.ret else {
            return false;
        };
        let Some(r) = self.declared.get(&self.root(v).0).cloned() else {
            return false;
        };
        let shape = ITy::Fn(Box::new(IFnTy {
            contract: x.contract.clone(),
            params: x.params.clone(),
            ret: y.ret.clone(),
            effect: x.effect.clone(),
        }));
        if let Err(code) = self.core_equal(&shape, found, reason) {
            self.failure(ctx, code, expected, found, reason);
            return true;
        }
        if let Err(code) = self.core_equal(&x.ret, &y.ret, &r) {
            let expected = self.zonk(&x.ret);
            self.record_redirected(&x.ret, &y.ret);
            self.late
                .push((code, expected, y.ret.clone(), r, self.escaped.take()));
            return true;
        }
        self.finish_pair(
            ctx,
            layers::PairKind::Equal,
            expected.clone(),
            found.clone(),
            reason.clone(),
        );
        true
    }
    pub(in crate::typeck) fn poison(&mut self, types: &[ITy]) {
        let mut todo = types.to_vec();
        let mut seen = BTreeSet::new();
        while let Some(t) = todo.pop() {
            match t {
                ITy::Var(v) => {
                    if !seen.insert(v.0) {
                        continue;
                    }
                    todo.extend(self.origin_neighbors(v.0).map(|v| ITy::Var(TyVar(v))));
                    let bound = self.node(v).and_then(|n| n.binding.clone());
                    if let Some(t) = bound {
                        todo.push(t);
                    }
                    if let Some(n) = self.node_mut(v) {
                        n.binding = Some(ITy::Error);
                    }
                }
                ITy::Con(_, a, _) | ITy::App(_, a) => todo.extend(a),
                // 誤りの印は基の型の側だけに付ける。篩の述語は値の義務が保つ。
                ITy::Refined(r) => todo.push(r.base),
                ITy::Fn(f) => {
                    todo.extend(f.effect.failures);
                    todo.extend(f.params);
                    todo.push(f.ret);
                }
                ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
            }
        }
    }
    fn show(&self, ctx: &Body<'_, '_>, t: &ITy) -> String {
        ctx.show_type_with(self, t)
    }
    /// 出力用の finalize の既定値を診断へ持ち込まない。未確定の変数には
    /// 名前の表にない番号を用い、Ty::show の `_` の表示を使う（設計書 02-05「Error reporting and continuing checking」）。
    pub(super) fn diagnostic_type(&self, t: &ITy) -> Ty {
        match self.zonk(t) {
            ITy::Var(_) | ITy::Error => Ty::Param(u32::MAX),
            ITy::Con(c, a, ix) => {
                Ty::Con(c, a.iter().map(|t| self.diagnostic_type(t)).collect(), ix)
            }
            ITy::Fn(f) => Ty::Fn(Box::new(FnTy {
                param_names: self.contract_names(&f.contract).unwrap_or_default(),
                params: f.params.iter().map(|t| self.diagnostic_type(t)).collect(),
                ret: self.diagnostic_type(&f.ret),
                effects: self.finalize_effect(&f.effect),
            })),
            ITy::Param(i) => Ty::Param(i),
            ITy::Rigid { clause, index } => Ty::Rigid { clause, index },
            // 定数の警告では基の数値型を表示する。通常の診断は篩を保つ。
            ITy::Refined(rf) if self.interval_input => self.diagnostic_type(&rf.base),
            ITy::Refined(rf) => Ty::refined_shared(
                self.diagnostic_type(&rf.base),
                rf.binder.clone(),
                crate::types::refine::SharedPred::clone(&rf.pred),
            ),
            ITy::App(h, a) => {
                let args = a.iter().map(|t| self.diagnostic_type(t)).collect();
                match self.head(h) {
                    Some(TyHead::Con(c)) => {
                        Ty::Con(c, args, crate::types::builtin::RangeIndex::TOP)
                    }
                    Some(TyHead::Param(i)) => Ty::App(i, args),
                    None => Ty::App(u32::MAX, args),
                }
            }
        }
    }
    pub fn failure(
        &mut self,
        ctx: &mut Body<'_, '_>,
        code: DiagCode,
        expected: &ITy,
        found: &ITy,
        r: &Reason,
    ) {
        let escaped = self.escaped.take();
        self.failure_with_escape(ctx, code, expected, found, r, escaped);
    }
    fn contract_difference(&self, expected: &ITy, found: &ITy) -> Option<(usize, String, String)> {
        let expected = self.zonk(expected);
        let found = self.zonk(found);
        let mut pending = vec![(&expected, &found)];
        while let Some((expected, found)) = pending.pop() {
            match (expected, found) {
                (ITy::Fn(e), ITy::Fn(f)) => {
                    let e_contract = self.resolve_contract(&e.contract);
                    let f_contract = self.resolve_contract(&f.contract);
                    if let (Some(es), Some(fs)) = (
                        self.contract_names(&e_contract),
                        self.contract_names(&f_contract),
                    ) && let Some((index, (e, f))) =
                        es.iter().zip(&fs).enumerate().find(|(_, (e, f))| e != f)
                    {
                        return Some((index.saturating_add(1), e.clone(), f.clone()));
                    }
                    pending.push((&e.ret, &f.ret));
                    pending.extend(e.params.iter().zip(&f.params).rev());
                }
                (ITy::Con(_, es, _), ITy::Con(_, fs, _)) | (ITy::App(_, es), ITy::App(_, fs)) => {
                    pending.extend(es.iter().zip(fs).rev())
                }
                _ => {}
            }
        }
        None
    }
    #[cold]
    #[inline(never)]
    fn failure_with_escape(
        &mut self,
        ctx: &mut Body<'_, '_>,
        code: DiagCode,
        expected: &ITy,
        found: &ITy,
        r: &Reason,
        escaped: Option<Escape>,
    ) {
        self.render_failure(ctx, code, (expected, found), r, escaped, false);
    }
    #[cold]
    #[inline(never)]
    fn render_failure(
        &mut self,
        ctx: &mut Body<'_, '_>,
        code: DiagCode,
        types: (&ITy, &ITy),
        r: &Reason,
        escaped: Option<Escape>,
        effect_mismatch: bool,
    ) {
        // ScopeResult の補助制約は (生成した成功型, 注釈で決まった型) の順である。
        // 型の解決順は保ち、E0401 の表示だけを通常の (注釈, 値) にそろえる。
        let (expected, found) = if code == DiagCode::E0401 && r.kind == ReasonKind::ScopeResult {
            (types.1, types.0)
        } else {
            types
        };
        if r.kind == ReasonKind::LambdaReturn
            && ctx
                .lambda_body_ends
                .get(&r.span)
                .is_some_and(|end| ctx.reported_body_values.contains(end))
        {
            return;
        }
        if code == DiagCode::E0208 {
            let limit = self
                .zonk_checked(expected)
                .err()
                .or_else(|| self.zonk_checked(found).err());
            ctx.diagnostic(limit.map_or_else(
                || TypeLimit::diagnostic_limits(r.span),
                |limit| limit.diagnostic(r.span),
            ));
            self.poison(&[expected.clone(), found.clone()]);
            return;
        }
        if !effect_mismatch
            && escaped.is_none()
            && (self.contains_error(expected) || self.contains_error(found))
            && !self.known_mismatch(expected, found)
        {
            return;
        }
        let mut code = code;
        if code == DiagCode::E0401 && matches!(r.kind, ReasonKind::ExprStmt | ReasonKind::FnBody) {
            code = DiagCode::E0416;
            if r.kind == ReasonKind::FnBody {
                ctx.reported_body_values.insert(r.span);
            }
        }
        // 呼び出しの引数のスロット（`ArgSlot`）は利用者の書いた型ではなく、番号を
        // そのまま出しても読めない。スロットを参照する型は、診断には篩を落とした
        // 芯の型を出す（closed の義務は `Body::slot_bases` が同じ扱いをする）。
        // スロットは未確定の変数が後で得る型の中にも現れるので、解いた後の型で判定する。
        let zonked_expected = self.zonk(expected);
        let zonked_found = self.zonk(found);
        let display_expected = if super::context::arg_slot_calls_in_ty(&zonked_expected).is_empty()
        {
            expected.clone()
        } else {
            super::generate::erase_refinements(&zonked_expected).unwrap_or_else(|| expected.clone())
        };
        let display_found = if super::context::arg_slot_calls_in_ty(&zonked_found).is_empty() {
            found.clone()
        } else {
            super::generate::erase_refinements(&zonked_found).unwrap_or_else(|| found.clone())
        };
        let mut names = ctx.type_param_names();
        let mut indices = BTreeMap::new();
        let qualified = ctx.qualified_type_names(self, &[&display_expected, &display_found]);
        let mut exp = ctx.show_type_qualified(
            self,
            &display_expected,
            &mut names,
            &mut indices,
            &qualified,
        );
        let shown = exp.clone();
        if let Some(span) = r.related
            && ctx
                .decls
                .alias_spans
                .iter()
                .any(|s| s.file == span.file && s.start >= span.start && s.end <= span.end)
            && let Some(text) = source(ctx.decls.sources, span)
        {
            exp = text.into();
        }
        let mut f =
            ctx.show_type_qualified(self, &display_found, &mut names, &mut indices, &qualified);
        if code == DiagCode::E0402
            && let (ITy::Fn(e), ITy::Fn(actual)) = (self.zonk(expected), self.zonk(found))
        {
            let (expected, found) = if r.kind == ReasonKind::Call {
                (actual.params.len(), e.params.len())
            } else {
                (e.params.len(), actual.params.len())
            };
            exp = expected.to_string();
            f = found.to_string();
        }
        let op = op_text(&r.kind);
        let hidden_refinement =
            code == DiagCode::E0401 && exp == f && zonked_expected != zonked_found;
        let mut d = DiagBuilder::new(code)
            .arg("expected", &exp)
            .arg("found", &f)
            .arg("ty", &f)
            .arg("op", op)
            .primary(r.span);
        if hidden_refinement {
            // 両側が同じ形に見えても、内側の篩が違う（スロットを参照する側の
            // 篩は表示しない）。違いが読めない診断にしない。
            d = d.note("hidden_refinement");
        }
        if code == DiagCode::E0514
            && zonked_expected != zonked_found
            && (zonked_expected.has_refinement() || zonked_found.has_refinement())
            && super::generate::erase_refinements(&zonked_expected)
                == super::generate::erase_refinements(&zonked_found)
        {
            // 基の型が同じで篩だけが違う合流は、篩を表示できない場合でも
            // 何が食い違うかを注記で示す。
            d = d.note("same_base");
        }
        if code == DiagCode::E0454 {
            d = d.note("contracts");
            if let Some((index, expected_name, found_name)) =
                self.contract_difference(expected, found)
            {
                d = d
                    .arg("index", index.to_string())
                    .arg("expected_name", expected_name)
                    .arg("found_name", found_name)
                    .note("first_name");
            }
            if let Some(span) = r.related {
                d = d.secondary(span, "");
            }
        }
        if code == DiagCode::E0455 {
            d = d.help("annotation");
        }
        if code == DiagCode::E0402
            && let Some(span) = r.related
        {
            d = d.secondary(span, "declared");
        }
        // 節が束縛した型パラメータ・範囲パラメータの逃げ出しは、値の型（E0401）でも
        // 失敗の型（E0514）でも、同じ名前の表と注記で示す（設計書 01-06「Typing effect
        // declarations and handlers (first release)」）。
        let mut escape_shown = false;
        if matches!(code, DiagCode::E0401 | DiagCode::E0514)
            && let Some(escaped) = escaped
            && let Some((op, span)) = ctx.clause_ops.get(escaped.clause())
        {
            escape_shown = true;
            match escaped {
                Escape::Type { clause, index } => {
                    // 期待・実際に表示した名前の表を注記でも使う。
                    let mut ty = Ty::Rigid { clause, index };
                    ctx.name_rigid_types(&mut ty, &mut names, &mut indices);
                    let param = indices
                        .get(&(clause, index))
                        .and_then(|n| usize::try_from(*n).ok().and_then(|i| names.get(i)))
                        .map_or("_", String::as_str);
                    d = d
                        .arg("param", param)
                        .arg("operation", op)
                        .note("escaped")
                        .secondary(*span, "clause");
                }
                Escape::Range { clause, index } => {
                    // 範囲の変数は型の名前の表ではなく、節が束縛した範囲パラメータの
                    // 宣言の名前で示す（設計書 01-06「Typing effect declarations and
                    // handlers (first release)」）。
                    let param = ctx
                        .clause_range_params
                        .get(clause)
                        .and_then(|params| usize::try_from(index).ok().and_then(|i| params.get(i)))
                        .map_or("_", String::as_str);
                    d = d
                        .arg("param", param)
                        .arg("operation", op)
                        .note("escaped_range")
                        .secondary(*span, "clause");
                }
            }
        }
        if code == DiagCode::E0401 {
            if exp != shown {
                d = d.arg("expanded", shown).note("expanded");
            }
            if let Some(span) = r.related {
                d = d.secondary(span, "declared");
            }
            let note = match r.kind {
                ReasonKind::CallArg { index } => {
                    d = d.arg("index", index.to_string());
                    Some("because_call_arg")
                }
                ReasonKind::ScopeResult => Some("because_scope_result"),
                ReasonKind::IfCondition | ReasonKind::MatchGuard => Some("because_condition"),
                ReasonKind::IfBranches => Some("because_if_branches"),
                ReasonKind::IfNoElse => Some("because_if_no_else"),
                ReasonKind::MatchArms => Some("because_match_arms"),
                ReasonKind::Pattern => Some("because_pattern"),
                ReasonKind::Alternatives => Some("because_alternatives"),
                ReasonKind::ListElement => Some("because_list"),
                ReasonKind::ListSpread => Some("because_spread"),
                ReasonKind::BindAnnotation => Some("because_bind_annotation"),
                ReasonKind::ConstValue => Some("because_const_annotation"),
                ReasonKind::Return => Some("because_return"),
                ReasonKind::LambdaReturn => Some("because_lambda_return"),
                ReasonKind::RecordBase => Some("because_update"),
                ReasonKind::RecordField { field } => {
                    d = d.arg(
                        "field",
                        ctx.decls
                            .resolved
                            .bindings
                            .get(field)
                            .map_or("_", |b| b.name.as_str()),
                    );
                    Some("because_field")
                }
                ReasonKind::Operands { .. } => Some("because_operands"),
                ReasonKind::Logic { .. } => Some("because_logic"),
                ReasonKind::Operator { .. } => Some("because_int_operands"),
                ReasonKind::Call
                | ReasonKind::LambdaUses
                | ReasonKind::FnBody
                | ReasonKind::FnUses
                | ReasonKind::ExprStmt
                | ReasonKind::Interp
                | ReasonKind::InterpFormat
                | ReasonKind::CallEffect
                | ReasonKind::BuiltinParam { .. }
                | ReasonKind::ParamBound { .. }
                | ReasonKind::ClassUse { .. }
                | ReasonKind::ImplSuper { .. }
                | ReasonKind::Try
                | ReasonKind::WithResource
                | ReasonKind::WithState
                | ReasonKind::DieMessage
                | ReasonKind::LazyBody
                | ReasonKind::HandleBody
                | ReasonKind::HandleClause
                | ReasonKind::Resume
                | ReasonKind::FailureType => None,
            };
            if let Some(note) = note {
                d = d.note(note);
            }
            if let (ITy::Con(TyCon::Builtin(a), _, _), ITy::Con(TyCon::Builtin(b), _, _)) =
                (self.zonk(expected), self.zonk(found))
                && [a, b].iter().any(|ty| {
                    super::text::numeric_suffix(*ty).is_some()
                        && !matches!(*ty, B::INTEGER | B::FLOAT | B::BYTE)
                })
                && super::text::numeric_suffix(b).is_some()
                && let Some(suffix) = super::text::numeric_suffix(a)
            {
                d = d.arg("suffix", suffix).help("numeric_width");
            }
            if let Some(literal) = &r.int_literal
                && self.zonk(expected)
                    == ITy::Con(
                        TyCon::Builtin(B::FLOAT),
                        vec![],
                        crate::types::builtin::RangeIndex::TOP,
                    )
            {
                d = d.arg("literal", literal).help_edits(
                    "float_literal",
                    vec![Edit {
                        span: r.span,
                        replacement: format!("{literal}.0"),
                    }],
                );
            }
            if matches!(
                r.kind,
                ReasonKind::Operands {
                    op: OpName::Bin(BinOp::Add)
                }
            ) && (exp == "String" || f == "String")
            {
                let other = if exp == "String" { &f } else { &exp };
                let function = match other.as_str() {
                    "Integer" => Some(super::text::INTEGER_TO_STRING),
                    "Float" => Some(super::text::FLOAT_TO_STRING),
                    "Character" => Some(super::text::CHARACTER_TO_STRING),
                    _ => None,
                };
                d = if let Some(f) = function {
                    d.arg("function", f).help("to_string")
                } else {
                    d.help("to_string_any")
                };
            }
            let expected_type = self.diagnostic_type(expected);
            let found_type = self.diagnostic_type(found);
            if let Some(shadowed) = ctx
                .decls
                .prelude_type_in(&[&expected_type, &found_type], r.span)
            {
                d = d
                    .arg("shadowed", shadowed)
                    .note("shadowed")
                    .help("prelude_type");
            }
        }
        if code == DiagCode::E0416 {
            let body = ctx
                .body_returns
                .get(&r.span)
                .filter(|_| r.kind == ReasonKind::FnBody);
            let returns =
                body.is_some_and(|body| self.zonk(&body.ty) != super::generate::basic(B::UNIT));
            if returns && let Some(body) = body {
                let what = match body.owner {
                    super::context::ReturnOwner::Function => super::text::FUNCTION,
                    super::context::ReturnOwner::Lambda
                    | super::context::ReturnOwner::Placeholder(_) => super::text::LAMBDA,
                };
                d = d.arg("what", what);
                let returned = self.zonk(&body.ty);
                d = if matches!(returned, ITy::Var(_)) || returned == self.zonk(found) {
                    d.help_edits(
                        "return_value",
                        vec![Edit {
                            span: Span {
                                end: r.span.start,
                                ..r.span
                            },
                            replacement: "return ".into(),
                        }],
                    )
                } else {
                    d.help("return_value")
                };
            }
            if !returns || body.is_some_and(|body| !body.annotated) {
                d = d.help_edits(
                    "discard",
                    vec![Edit {
                        span: Span {
                            end: r.span.start,
                            ..r.span
                        },
                        replacement: "bind _ <- ".into(),
                    }],
                );
            }
            if let Some(ExprStmtInfo { name, value }) = reassign(ctx, r.span) {
                d = d.arg("name", &name).help_edits(
                    "reassign",
                    vec![Edit {
                        span: r.span,
                        replacement: format!("shadow {name} <- {value}"),
                    }],
                );
            }
        }
        // 逃げ出しは失敗の型どうしの食い違いではないので、主文と修正案を節の中で
        // 捕える形に替える。期待側は節の変数を Top に広げた型か同じ型であり、
        // 二つを並べても何が食い違うかを示さない。
        let mut diagnostic = if code == DiagCode::E0514 && escape_shown {
            d.help("escape").build_variant("escape_message")
        } else if code == DiagCode::E0514 {
            d.help(if r.call_value_help {
                "call_value"
            } else {
                "convert"
            })
            .build()
        } else {
            d.build()
        };
        ctx.type_declaration_notes(&mut diagnostic, &qualified);
        // 由来の未知や予算の超過で Top を要求した射影・拡大の元の型の食い違いは、型の
        // 不一致でなく必須の判定の拒否である。E0401 を保留し、受理と同じ E0519 を後で出す。
        // E0519 にできなければ、保留した E0401 を出す（設計書 02-10「Internal representation of diagnostics」、
        // 02-05「Inputs for mandatory Scope checking」）。
        if code == DiagCode::E0401
            && let Some((call, narrow)) = ctx.scope_top_failure(self, expected, found, r)
        {
            ctx.defer_scope_rejection(call, narrow, diagnostic);
        } else {
            ctx.diagnostic(diagnostic);
        }
        if !self.contains_error(expected) && !self.contains_error(found) {
            self.poison(&[expected.clone(), found.clone()]);
        }
    }
    pub fn solve(&mut self, ctx: &mut Body<'_, '_>, constraints: Vec<Constraint>) {
        for constraint in &constraints {
            self.note_constraint(constraint);
        }
        for constraint in &ctx.constraints {
            self.note_constraint(constraint);
        }
        self.layers_solving = true;
        let seeds = constraints.iter().any(layers::constraint_has_layers)
            || ctx
                .named_calls
                .iter()
                .any(super::calls::PendingCall::has_layer_seed)
            || !ctx.pending_handlers.is_empty()
            || ctx
                .call_results
                .iter()
                .any(|(_, result)| result.open.has_refinement());
        // パイプの印は呼び出しの規則より先に置く。印だけなら層の材料ではなく、
        // 下の既存の has_seed の判定で第二相の前に状態を片付ける。
        debug_assert!(
            seeds
                || self
                    .layers
                    .as_ref()
                    .is_none_or(|layers| { layers.has_seed() || layers.has_immediate_pipes() }),
            "L6: 層の材料もパイプの印も無い生成で保持を確保"
        );
        // 演算子の関係を読む後段（照合・分解する束縛・型クラス）が生じえない本体では、
        // 解く前に演算子の規則を捨て、第一相でも組を保持しない。解く途中で足される
        // 型クラスの制約は、既存の型クラスの制約か `try` の制約（`or die` の `Show`）から
        // 生じるので、それらがあれば第二相の直前の判断に回す（設計書 02-05「Determining refinement layers」）。
        if !seeds && let Some(layers) = self.layers.as_mut() {
            let class_source =
                |c: &Constraint| matches!(c, Constraint::Class { .. } | Constraint::Try { .. });
            let readers = !ctx.matches.is_empty()
                || !ctx.bindings.is_empty()
                || constraints.iter().any(class_source)
                || ctx.constraints.iter().any(class_source);
            layers.drop_unread_operators(readers);
        }
        if !seeds
            && self
                .layers
                .as_ref()
                .is_some_and(|layers| !layers.has_seed())
        {
            self.layers = None;
        }
        let needs_layers = !self.skip_provenance && (self.layers.is_some() || seeds);
        if needs_layers {
            self.layer_state();
        }
        debug_assert_eq!(
            self.layers.is_some(),
            needs_layers,
            "L6: 層のない本体の保持"
        );
        self.refresh_diagnosed();
        let mut declared = vec![];
        let mut normal = vec![];
        let mut bounds = vec![];
        let mut call_statements = vec![];
        // 期待型の位置の流れのうち、後で解く呼び出しの結果に依存するもの。呼び出しの
        // 解決より先に解くと、注釈の基の型が結果の変数を先に結び、結果型の篩が基の型
        // との流れで食い違う（Lean の `.call` の腕の `exprAs` は全引数の文脈の下で
        // 閉じる前の結果型を期待型へ比べる）。
        let mut awaiting_calls = vec![];
        let mut call_results: BTreeSet<_> = ctx
            .named_calls
            .iter()
            .filter_map(super::calls::PendingCall::result_var)
            .map(|v| v.0)
            .collect();
        // 合流の出どころの核を先に単一化する。範囲の変数を `scoped_calls` の
        // 既定値の選択より先に共有させ、範囲の合流を基準の版と同じにする。
        self.unify_join_cores(ctx);
        // 合流の変数と束縛の変数を結ぶ等しさは、宣言の流れより先に控える。
        // 宣言の流れ（`return` など）が先に束縛の変数を返り値の型へ結ぶと、
        // 合流の変数がその型を通って決まってしまう（設計書 02-05「Joining types with refinements」）。
        for c in &constraints {
            if let Constraint::Equal {
                expected, found, ..
            } = c
            {
                self.link_join(ctx, expected, found);
            }
        }
        // 篩を持ちうる結果を返す呼び出しの結果の変数。生成の時点で解決した
        // 位置引数の呼び出しと、後で解く名前付きの呼び出しの両方を含む。結果型に
        // 篩の無い呼び出しは、解決の前に注釈の型を結ぶ必要がある（範囲の拡大など）。
        let refined_results: BTreeSet<u32> = ctx
            .named_calls
            .iter()
            .filter(|call| call.result_may_be_refined())
            .filter_map(super::calls::PendingCall::result_var)
            .map(|v| v.0)
            .chain(std::mem::take(&mut ctx.eager_refined_results))
            .collect();
        for c in constraints {
            match c {
                Constraint::EffSub {
                    sub,
                    sup,
                    reason,
                    relation,
                } => self.register_effect((sub, sup, reason, None, relation), false),
                Constraint::Equal {
                    ref found,
                    ref reason,
                    ..
                } if matches!(reason.kind, ReasonKind::ExprStmt | ReasonKind::FnBody)
                    && matches!(found, ITy::Var(v) if call_results.contains(&v.0)) =>
                {
                    call_statements.push(c)
                }
                Constraint::Flow {
                    ref from,
                    ref to,
                    ref reason,
                } if (super::context::direct_refinement_position(&reason.kind)
                    && (self.depends_on_pending_result(from)
                        || matches!(from, ITy::Var(v) if refined_results.contains(&v.0)))
                    && (self.has_refinement_reachable(to)
                        || matches!(from, ITy::Var(v) if refined_results.contains(&v.0)))) =>
                {
                    self.note_awaiting_destination(from, to, reason);
                    awaiting_calls.push(c)
                }
                Constraint::Equal {
                    ref expected,
                    ref found,
                    ref reason,
                } if (super::context::direct_refinement_position(&reason.kind)
                    && (self.depends_on_pending_result(found)
                        || matches!(found, ITy::Var(v) if refined_results.contains(&v.0)))
                    && (self.has_refinement_reachable(expected)
                        || matches!(found, ITy::Var(v) if refined_results.contains(&v.0)))) =>
                {
                    self.note_awaiting_destination(found, expected, reason);
                    awaiting_calls.push(c)
                }
                Constraint::Equal { ref reason, .. }
                | Constraint::Flow { ref reason, .. }
                | Constraint::Base { ref reason, .. }
                    if reason.priority == Priority::Declared =>
                {
                    declared.push(c)
                }
                Constraint::Equal { .. } | Constraint::Flow { .. } | Constraint::Base { .. } => {
                    normal.push(c)
                }
                Constraint::Class { .. } | Constraint::Try { .. } | Constraint::Resource { .. } => {
                    ctx.add(c)
                }
                // 値の義務はこの段では判定しない。捨てずに保留の列へ残す。
                Constraint::Refine(o) => ctx.add(Constraint::Refine(o)),
                Constraint::OneOf { .. } | Constraint::Equality { .. } | Constraint::Key { .. } => {
                    normal.push(c)
                }
            }
        }
        let mut deferred = vec![];
        for c in declared.into_iter().chain(normal) {
            match c {
                Constraint::OneOf { .. } | Constraint::Equality { .. } | Constraint::Key { .. } => {
                    bounds.push(c)
                }
                Constraint::Equal { .. }
                | Constraint::Flow { .. }
                | Constraint::Base { .. }
                | Constraint::Class { .. }
                | Constraint::Try { .. }
                | Constraint::Resource { .. }
                | Constraint::EffSub { .. } => self.solve_pair(ctx, c, &mut deferred),
                // 分類の時点で保留の列へ回している。届いた場合も捨てずに残す。
                Constraint::Refine(o) => ctx.add(Constraint::Refine(o)),
            }
            bounds = self.bounds(ctx, bounds, false);
        }
        let mut calls = std::mem::take(&mut ctx.named_calls);
        for call in &calls {
            if let Some(constraints) = super::calls::prepare(ctx, self, call) {
                for c in constraints {
                    self.solve_pair(ctx, c, &mut deferred);
                }
            }
        }
        // 呼び出しの Flow と試行がほかの呼び出しの契約を定める場合も再訪する。
        // 未確定の位置の等しさへの切り替えは、既知の情報を使い切ってから行う
        // （設計書 02-05「Constraint solving」）。
        let mut clauses_generated = false;
        loop {
            // 呼び出しの結果が決まってから、合流の出どころの核を範囲の既定値の
            // 選択より先に単一化する。節を後から生成して増えた合流も同じである。
            self.unify_join_cores(ctx);
            let added_calls = std::mem::take(&mut ctx.named_calls);
            for call in &added_calls {
                if let Some(variable) = call.result_var() {
                    call_results.insert(variable.0);
                }
            }
            if clauses_generated {
                self.generated_constraints(
                    ctx,
                    &call_results,
                    &mut deferred,
                    &mut bounds,
                    &mut call_statements,
                );
                clauses_generated = false;
            }
            for call in &added_calls {
                if let Some(constraints) = super::calls::prepare(ctx, self, call) {
                    for constraint in constraints {
                        self.solve_pair(ctx, constraint, &mut deferred);
                    }
                }
            }
            calls.extend(added_calls);
            let before = (
                calls.len(),
                deferred.len(),
                ctx.scoped_calls.pending_count(),
            );
            let mut waiting = vec![];
            for call in calls {
                if super::calls::ready(self, &call) {
                    for c in super::calls::resolve(ctx, self, call) {
                        self.solve_pair(ctx, c, &mut deferred);
                    }
                } else {
                    waiting.push(call);
                }
            }
            calls = waiting;
            let mut remaining = vec![];
            for c in deferred {
                self.solve_pair(ctx, c, &mut remaining);
            }
            deferred = remaining;
            bounds = self.bounds(ctx, bounds, false);
            let special_before = ctx
                .constraints
                .iter()
                .filter(|c| matches!(c, Constraint::Try { .. } | Constraint::Resource { .. }))
                .count();
            ctx.solver = std::mem::take(self);
            super::effects::solve_ready(ctx);
            *self = std::mem::take(&mut ctx.solver);
            let mut special_after = 0usize;
            for c in std::mem::take(&mut ctx.constraints) {
                self.note_constraint(&c);
                match c {
                    Constraint::EffSub {
                        sub,
                        sup,
                        reason,
                        relation,
                    } => {
                        self.register_effect((sub, sup, reason, None, relation), false);
                    }
                    Constraint::Equal {
                        ref found,
                        ref reason,
                        ..
                    } if matches!(reason.kind, ReasonKind::ExprStmt | ReasonKind::FnBody)
                        && matches!(found, ITy::Var(v) if call_results.contains(&v.0)) =>
                    {
                        call_statements.push(c);
                    }
                    Constraint::Equal { .. }
                    | Constraint::Flow { .. }
                    | Constraint::Base { .. } => {
                        self.solve_pair(ctx, c, &mut deferred);
                    }
                    Constraint::OneOf { .. }
                    | Constraint::Equality { .. }
                    | Constraint::Key { .. } => {
                        bounds.push(c);
                    }
                    Constraint::Try { .. } | Constraint::Resource { .. } => {
                        special_after = special_after.saturating_add(1);
                        ctx.add(c);
                    }
                    Constraint::Class { .. } => ctx.add(c),
                    // 値の義務は後の判定まで保留の列に残す。
                    Constraint::Refine(o) => ctx.add(Constraint::Refine(o)),
                }
            }
            // Fail の E が関数型なら、その固定が節の内部の呼び出し契約を定める。
            // NoFail の判定は最後に行い、ここでは型と行の情報だけを伝える。
            if ctx
                .decls
                .resolved
                .stdlib("Benitoite.Failure.raise")
                .is_some()
            {
                self.propagate_effects(ctx);
            }
            // 後から生成した節の束縛も、この巡で呼び出し契約を確定する。
            // Fail を使わない本体でも、確定した呼び出しを次の巡で解く。
            if calls.iter().any(|call| super::calls::ready(self, call)) {
                continue;
            }
            for c in super::scoped_calls::resolve(ctx, self, false) {
                self.solve_pair(ctx, c, &mut deferred);
            }
            if before
                == (
                    calls.len(),
                    deferred.len(),
                    ctx.scoped_calls.pending_count(),
                )
                && special_before == special_after
            {
                // 節の結果との接続を加える前に、囲む本体に既にある Flow を使い切る。
                // 関数値の入力と潜在効果の対応も、この等しさで初めて決まる場合がある。
                if !ctx.pending_handlers.is_empty() && !deferred.is_empty() {
                    // 合流の変数を、保留したハンドラの前の後戻りで合流の型へ
                    // 結ぶ（設計書 02-05「Joining types with refinements」）。
                    self.decide_joins(ctx);
                    for constraint in std::mem::take(&mut deferred) {
                        match constraint {
                            Constraint::Flow { from, to, reason } => {
                                let (source, target) = self.flow_pair(&from, &to);
                                if let Err(code) = self.core_equal(&source, &target, &reason) {
                                    self.pair_failure(ctx, code, &to, &from, &reason);
                                } else {
                                    self.finish_pair(ctx, layers::PairKind::Flow, from, to, reason);
                                }
                            }
                            Constraint::Base { from, to, reason } => {
                                let source = self.zonk(&from);
                                let base = match &source {
                                    ITy::Refined(refined) => refined.base.clone(),
                                    other @ (ITy::Var(_)
                                    | ITy::Con(..)
                                    | ITy::Fn(_)
                                    | ITy::Param(_)
                                    | ITy::App(..)
                                    | ITy::Rigid { .. }
                                    | ITy::Error) => other.clone(),
                                };
                                if let Err(code) = self.equal_base(&to, &base, &reason) {
                                    self.pair_failure(ctx, code, &to, &base, &reason);
                                }
                                self.retain_pair(ctx, layers::PairKind::Base, from, to, reason);
                            }
                            // 合流を待って保留した等しさは、ここで解く。`solve_pair`
                            // に戻すと、合流の型を決めない選択のときに同じ制約を
                            // 保留し続けて解く段が進まない。
                            Constraint::Equal {
                                expected,
                                found,
                                reason,
                            } => {
                                if let Err(code) = self.core_equal(&expected, &found, &reason) {
                                    self.pair_failure(ctx, code, &expected, &found, &reason);
                                } else {
                                    self.finish_pair(
                                        ctx,
                                        layers::PairKind::Equal,
                                        expected,
                                        found,
                                        reason,
                                    );
                                }
                            }
                            Constraint::OneOf { .. }
                            | Constraint::Equality { .. }
                            | Constraint::Key { .. }
                            | Constraint::Class { .. }
                            | Constraint::Try { .. }
                            | Constraint::Resource { .. }
                            | Constraint::EffSub { .. }
                            | Constraint::Refine(_) => {}
                        }
                    }
                    continue;
                }
                let scoped = if ctx.pending_handlers.is_empty() {
                    super::scoped_calls::resolve(ctx, self, true)
                } else {
                    super::scoped_calls::resolve_handler_body(ctx, self)
                };
                if !scoped.is_empty() {
                    for c in scoped {
                        self.solve_pair(ctx, c, &mut deferred);
                    }
                    continue;
                }
                if !ctx.pending_handlers.is_empty() {
                    self.propagate_effects(ctx);
                    ctx.solver = std::mem::take(self);
                    super::effects::finish_next_handler(ctx);
                    *self = std::mem::take(&mut ctx.solver);
                    clauses_generated = true;
                    continue;
                }
                if deferred.is_empty() {
                    if !awaiting_calls.is_empty() {
                        // 解ける呼び出しを全て解いた後に、期待型の位置の流れを解く。
                        // ここで解いた流れが更に待つ場合は、次の巡で従来どおりに
                        // 保留の列を解く。
                        for c in std::mem::take(&mut awaiting_calls) {
                            self.solve_pair(ctx, c, &mut deferred);
                        }
                        continue;
                    }
                    let mut remaining = Vec::new();
                    let mut forced = Vec::new();
                    for call in std::mem::take(&mut calls) {
                        if call.user_ranges.is_some() {
                            forced.push(call);
                        } else {
                            remaining.push(call);
                        }
                    }
                    calls = remaining;
                    if !forced.is_empty() {
                        for call in forced {
                            for constraint in super::calls::resolve(ctx, self, call) {
                                self.solve_pair(ctx, constraint, &mut deferred);
                            }
                        }
                        continue;
                    }
                    break;
                }
                // 最後の後戻りでも、合流の変数を合流の型へ結んでから
                // 保留の列を解く（設計書 02-05「Joining types with refinements」）。
                self.decide_joins(ctx);
                // 出どころの無い合流などで合流の型が決まらないときは、結び付けた
                // 変数の待ちを解いて、保留の列を必ず前へ進める（同じ制約を
                // 保留し続けて解く段が止まらないようにする）。
                let unresolved: Vec<u32> = self
                    .join_links
                    .iter()
                    .filter(|(_, anchor)| self.is_free_variable(TyVar(**anchor)))
                    .map(|(linked, _)| *linked)
                    .collect();
                for linked in unresolved {
                    self.join_links.remove(&linked);
                }
                for c in std::mem::take(&mut deferred) {
                    match c {
                        Constraint::Flow { from, to, reason } => {
                            let (source, target) = self.flow_pair(&from, &to);
                            if let Err(code) = self.core_equal(&source, &target, &reason) {
                                self.pair_failure(ctx, code, &to, &from, &reason);
                            } else {
                                self.finish_pair(ctx, layers::PairKind::Flow, from, to, reason);
                            }
                        }
                        Constraint::Base { from, to, reason } => {
                            let source = self.zonk(&from);
                            let base = match &source {
                                ITy::Refined(refined) => refined.base.clone(),
                                other @ (ITy::Var(_)
                                | ITy::Con(..)
                                | ITy::Fn(_)
                                | ITy::Param(_)
                                | ITy::App(..)
                                | ITy::Rigid { .. }
                                | ITy::Error) => other.clone(),
                            };
                            if let Err(code) = self.equal_base(&to, &base, &reason) {
                                self.pair_failure(ctx, code, &to, &base, &reason);
                            }
                            self.retain_pair(ctx, layers::PairKind::Base, from, to, reason);
                        }
                        // 合流を待って保留した等しさは、ここで解く（上の後戻りと同じ）。
                        Constraint::Equal {
                            expected,
                            found,
                            reason,
                        } => {
                            if let Err(code) = self.core_equal(&expected, &found, &reason) {
                                self.pair_failure(ctx, code, &expected, &found, &reason);
                            } else {
                                self.finish_pair(
                                    ctx,
                                    layers::PairKind::Equal,
                                    expected,
                                    found,
                                    reason,
                                );
                            }
                        }
                        Constraint::OneOf { .. }
                        | Constraint::Equality { .. }
                        | Constraint::Key { .. }
                        | Constraint::Class { .. }
                        | Constraint::Try { .. }
                        | Constraint::Resource { .. }
                        | Constraint::EffSub { .. }
                        | Constraint::Refine(_) => {}
                    }
                }
            }
        }
        // 保留した呼び出しの結果が決まってから Unit との一致を調べる。
        // 捨てた値を関数型全体の不一致へ付け替えない（設計書 02-05「Error reporting and continuing checking」）。
        for c in call_statements {
            self.solve_pair(ctx, c, &mut deferred);
        }
        ctx.solver = std::mem::take(self);
        super::effects::solve_special(ctx);
        *self = std::mem::take(&mut ctx.solver);
        for (code, expected, found, reason, escaped) in std::mem::take(&mut self.late) {
            self.failure_with_escape(ctx, code, &expected, &found, &reason, escaped);
        }
        let diagnosed_uses = self.diagnosed_uses();
        if !diagnosed_uses.is_empty() {
            let mut reported: HashSet<_> = ctx
                .diagnostics
                .iter()
                .filter(|d| d.code == Some(DiagCode::E0401))
                .filter_map(|d| d.primary.as_ref().map(|p| p.span))
                .collect();
            for (a, b, reason) in diagnosed_uses {
                // 宣言へ移した失敗と、同じ要求の再確認を二重に報告しない。
                if reported.insert(reason.span) {
                    self.failure(ctx, DiagCode::E0401, &a, &b, &reason);
                }
            }
        }
        let recovered_uses = self.recovered_uses();
        let dependent = std::mem::take(&mut self.dependent_late)
            .into_iter()
            .map(|failure| {
                let (_, expected, found, reason, _) = &failure;
                let corrected = (reason.priority != Priority::Declared
                    && (self.has_recovery(expected) || self.has_recovery(found)))
                .then(|| (self.recovered_type(expected), self.recovered_type(found)));
                (failure, corrected)
            })
            .collect::<Vec<_>>();
        self.poison_redirected();
        for (a, b, reason) in recovered_uses {
            self.failure(ctx, DiagCode::E0401, &a, &b, &reason);
        }
        for ((code, expected, found, reason, escaped), corrected) in dependent {
            if let Some((a, b)) = corrected {
                if escaped.is_some()
                    || (a != b && (!has_error(&a) && !has_error(&b) || self.known_mismatch(&a, &b)))
                {
                    self.failure_with_escape(ctx, code, &a, &b, &reason, escaped);
                }
            } else if code != DiagCode::E0401
                || escaped.is_some()
                || (self.zonk(&expected) != self.zonk(&found)
                    && (!(self.contains_error(&expected) || self.contains_error(&found))
                        || self.known_mismatch(&expected, &found)))
            {
                self.failure_with_escape(ctx, code, &expected, &found, &reason, escaped);
            }
        }
        super::refinement_check::infer_inputs(ctx, self);
        if let Some(mut layers) = self.layers.take() {
            layers.solve_try_cores(self);
            self.layers = Some(layers);
        }
        // 最後の境界検査が行っていた整数幅の既定値は、芯を閉じる前に選ぶ。
        // 型クラスの解決はその後なので、辞書も既定の Integer を読む（設計書 02-05「Determining refinement layers」）。
        for constraint in &bounds {
            if let Constraint::OneOf { ty, set, reason } = constraint
                && *set == TySet::INT_DIV
                && matches!(self.zonk(ty), ITy::Var(_))
            {
                let integer = super::generate::basic(B::INTEGER);
                if let Err(code) = self.equal(&integer, ty, reason) {
                    self.pair_failure(ctx, code, &integer, ty, reason);
                }
            }
        }
        bounds = self.bounds(ctx, bounds, false);
        self.solve_effects(ctx);

        debug_assert!(
            self.skip_provenance
                || self
                    .vars
                    .iter()
                    .all(|v| v.binding.as_ref().is_none_or(|ty| !ty.has_refinement())),
            "L1: 芯への層の混入"
        );
        // 第二相の直前に、演算子の関係を読む後段の有無を判断する。型クラスの制約は
        // 解く途中（`try ... or die` の `Show` など）にも足されるので、全ての制約が
        // そろったこの時点で数える（設計書 02-05「Determining refinement layers」）。
        if !seeds && let Some(layers) = self.layers.as_mut() {
            let readers = !ctx.matches.is_empty()
                || !ctx.bindings.is_empty()
                || ctx
                    .constraints
                    .iter()
                    .any(|c| matches!(c, Constraint::Class { .. }));
            layers.drop_unread_operators(readers);
        }
        if self
            .layers
            .as_ref()
            .is_some_and(|layers| !layers.has_seed())
            && let Some(layers) = self.layers.take()
        {
            for record in &layers.try_returns {
                super::effects::check_try_layers(ctx, self, record);
            }
        }
        if let Some(mut layers) = self.layers.take() {
            layers.finish(self, ctx);
        }
        self.layers_finished = !self.skip_provenance;

        // 型クラスの失敗による誤りの伝播も済ませてから、未確定の契約を報告する。
        // 辞書の解決は型を推測せず、確定した型を検査する（設計書 02-05「Resolving type class constraints」）。
        ctx.solver = std::mem::take(self);
        super::traits::solve_ready_classes(ctx);
        *self = std::mem::take(&mut ctx.solver);
        for call in calls {
            super::calls::unresolved(ctx, self, call);
        }
        for (callee, span, call_span) in std::mem::take(&mut ctx.call_contracts) {
            if let ITy::Fn(f) = self.zonk(&callee)
                && !self.contains_error(&callee)
                && matches!(self.resolve_contract(&f.contract), IContract::Var(_))
            {
                if !super::calls::has_child_error(ctx, call_span) {
                    ctx.diagnostic(
                        DiagBuilder::new(DiagCode::E0455)
                            .primary(span)
                            .help("annotation")
                            .build(),
                    );
                }
                self.poison(std::slice::from_ref(&callee));
            }
        }
        // 未確定の契約から派生した型変数を誤りとして回復した後でだけ、
        // 型の曖昧さを報告する（設計書 02-05「Error reporting and continuing checking」）。
        self.bounds(ctx, bounds, true);
        ctx.solver = std::mem::take(self);
        super::traits::solve_classes(ctx);
        *self = std::mem::take(&mut ctx.solver);
    }
    /// 節を後から生成しても、宣言・通常の制約を呼び出しの対応より先に解く。
    /// 特に節内の構築子を外側の型へ結ぶ前に、その引数の剛体型を確定する。
    fn generated_constraints(
        &mut self,
        ctx: &mut Body<'_, '_>,
        call_results: &BTreeSet<u32>,
        deferred: &mut Vec<Constraint>,
        bounds: &mut Vec<Constraint>,
        call_statements: &mut Vec<Constraint>,
    ) {
        let mut declared = Vec::new();
        let mut normal = Vec::new();
        let mut inferred_returns = Vec::new();
        for constraint in std::mem::take(&mut ctx.constraints) {
            self.note_constraint(&constraint);
            match constraint {
                Constraint::EffSub {
                    sub,
                    sup,
                    reason,
                    relation,
                } => {
                    self.register_effect((sub, sup, reason, None, relation), false);
                }
                Constraint::Equal {
                    ref found,
                    ref reason,
                    ..
                } if matches!(reason.kind, ReasonKind::ExprStmt | ReasonKind::FnBody)
                    && matches!(found, ITy::Var(variable) if call_results.contains(&variable.0)) =>
                {
                    call_statements.push(constraint);
                }
                Constraint::Flow {
                    ref to, ref reason, ..
                } if reason.kind == ReasonKind::Return
                    && reason.related.is_none()
                    && !matches!(self.zonk(to), ITy::Var(_)) =>
                {
                    // 未注釈の戻り値が先の巡で既に推論されていても、節内の値を
                    // その外の型へ結ぶ前に構築する。明示した契約の優先は変えない。
                    inferred_returns.push(constraint);
                }
                Constraint::Equal { ref reason, .. }
                | Constraint::Flow { ref reason, .. }
                | Constraint::Base { ref reason, .. }
                    if reason.priority == Priority::Declared =>
                {
                    declared.push(constraint)
                }
                Constraint::Class { .. } | Constraint::Try { .. } | Constraint::Resource { .. } => {
                    ctx.add(constraint)
                }
                // 値の義務は後の判定まで保留の列に残す。
                Constraint::Refine(o) => ctx.add(Constraint::Refine(o)),
                Constraint::Equal { .. }
                | Constraint::Flow { .. }
                | Constraint::Base { .. }
                | Constraint::OneOf { .. }
                | Constraint::Equality { .. }
                | Constraint::Key { .. } => normal.push(constraint),
            }
        }
        for constraint in declared.into_iter().chain(normal).chain(inferred_returns) {
            match constraint {
                Constraint::OneOf { .. } | Constraint::Equality { .. } | Constraint::Key { .. } => {
                    bounds.push(constraint)
                }
                Constraint::Equal { .. }
                | Constraint::Flow { .. }
                | Constraint::Base { .. }
                | Constraint::Class { .. }
                | Constraint::Try { .. }
                | Constraint::Resource { .. }
                | Constraint::EffSub { .. } => self.solve_pair(ctx, constraint, deferred),
                // 分類の時点で保留の列へ回している。届いた場合も捨てずに残す。
                Constraint::Refine(o) => ctx.add(Constraint::Refine(o)),
            }
            *bounds = self.bounds(ctx, std::mem::take(bounds), false);
        }
    }
    /// 合流の出どころの範囲の位置をつなぎ、範囲の既定値の選択より先に型の決まる合流を
    /// 結ぶ（設計書 02-05「Inputs for mandatory Scope checking」「Joining types with refinements」）。
    ///
    /// 結果が合流の並び・枝の順・同じ値を返す合流の挟み方に依らないよう、次の三つの段を
    /// この順に一度ずつ行う。
    /// 1. 集める段: 外側の合流ごとに、入れ子の合流と合流の結果の別名を出どころへ展開した
    ///    葉を、根からの位置（辿った構成子と子の番号の列）ごとに分ける。同じ位置にある
    ///    既定値の対象の範囲の変数と、閉じた範囲の型の候補を集める。この段は型を変えない
    ///    ので、集まる組は葉と枝の順に依らない。
    /// 2. 決める段: 同じ位置の範囲の変数を結んで同値類を閉じ、閉じた同値類ごとに、同じ
    ///    位置で出会った閉じた範囲の型が一つで、その種類が合うときだけ、その型へ結ぶ。
    ///    食い違う型があれば結ばず、後戻りの比較に任せる。範囲を自分で決める変数
    ///    （リテラルの `At` など）を含む同値類も結ばない。
    /// 3. 結ぶ段: 出どころがすべて同じ型になった合流を、内側から順にその型へ結ぶ。
    ///    入れ子の合流は 1. で展開済みなので、ここで結んでも 1.・2. の判定は変わらない。
    ///
    /// 篩が届く型や、範囲の変数でない未確定の型を含む合流は、合流の三つの腕と従来の流れに
    /// 任せ、3. で結ばない。
    fn unify_join_cores(&mut self, ctx: &Body<'_, '_>) {
        if ctx.joins.is_empty() {
            return;
        }
        let pending: BTreeSet<u32> = ctx
            .scoped_calls
            .pending_source_vars(self)
            .into_iter()
            .collect();
        if pending.is_empty() {
            return;
        }
        let ranges = ctx.scoped_calls.pending_range_vars(self);
        let roots = self.join_roots(ctx);
        let mut state = JoinAlignment {
            pending: &pending,
            leaves: BTreeMap::new(),
            budget: JOIN_ALIGN_LIMIT,
        };
        let mut groups: Vec<(Vec<TyVar>, Vec<ITy>, Reason)> = Vec::new();
        for record in roots {
            // 理由は、出どころの理由のうち位置の最も前のもの（枝の順に依らない）。
            let Some(reason) = record
                .sources
                .iter()
                .map(|source| &source.reason)
                .min_by_key(|reason| (reason.span.start, reason.span.end))
                .cloned()
            else {
                continue;
            };
            let Some(positions) = self.collect_join_positions(ctx, record.var.0, &mut state) else {
                // 上限を超えたら、どの合流の範囲も早めに決めない（順に依る途中の結果を残さない）。
                // 3. の結ぶ段は走るが、型だけを見て合流を結び、範囲を選ばない。
                groups.clear();
                break;
            };
            groups.extend(
                positions
                    .into_values()
                    .map(|(vars, closed)| (vars, closed, reason.clone())),
            );
        }
        for (vars, _, reason) in &groups {
            let Some((first, rest)) = vars.split_first() else {
                continue;
            };
            for other in rest {
                if self
                    .equal(&ITy::Var(*first), &ITy::Var(*other), reason)
                    .is_err()
                {
                    self.clear_escape();
                }
            }
        }
        // 閉じた同値類ごとに、同じ位置で出会った閉じた範囲の型を集める。
        let mut classes: BTreeMap<u32, (TyVar, Vec<ITy>, Reason)> = BTreeMap::new();
        for (vars, closed, reason) in groups {
            let Some(first) = vars.first() else {
                continue;
            };
            if let ITy::Var(root) = self.zonk(&ITy::Var(*first)) {
                let entry = classes
                    .entry(root.0)
                    .or_insert_with(|| (root, Vec::new(), reason.clone()));
                // 同値類の理由も、出会った理由のうち位置の最も前のものにする。
                if (reason.span.start, reason.span.end) < (entry.2.span.start, entry.2.span.end) {
                    entry.2 = reason;
                }
                for ty in closed {
                    if !entry.1.contains(&ty) {
                        entry.1.push(ty);
                    }
                }
            }
        }
        // 範囲を自分で決める変数（`ranges` に無い既定値の対象）を含む同値類は結ばない。
        // 結ぶ型の種類は、同値類の範囲の変数の種類と合わなければならない。種類の混じる
        // 同値類は結ばない（どちらの種類で結ぶかを変数の番号で選ばない）。
        let mut kinds: BTreeMap<u32, BTreeSet<B>> = BTreeMap::new();
        for variable in &pending {
            if let ITy::Var(root) = self.zonk(&ITy::Var(TyVar(*variable))) {
                match ranges.get(variable) {
                    Some(kind) => {
                        kinds.entry(root.0).or_default().insert(*kind);
                    }
                    None => {
                        classes.remove(&root.0);
                    }
                }
            }
        }
        for (key, (root, closed, reason)) in classes {
            let kind = kinds
                .get(&key)
                .filter(|kinds| kinds.len() == 1)
                .and_then(|kinds| kinds.first().copied());
            if let [only] = closed.as_slice()
                && kind.is_some_and(|kind| closed_range_of_kind(only, kind))
                && self.equal(&ITy::Var(root), only, &reason).is_err()
            {
                self.clear_escape();
            }
        }
        for record in &ctx.joins {
            self.bind_identical_join(record, &pending);
        }
    }

    /// 集める段の根にする合流。
    ///
    /// 他の合流の出どころ（根の位置）に現れない合流を根にする。出どころが互いを含む合流
    /// （有向の閉路）は、どれも他の合流の出どころに現れるので、根から辿れない合流が残る。
    /// 残った合流は `ctx.joins` の順に一つずつ根にし、そこから辿れる合流を除く。閉路の
    /// どの合流を根にしても、`join_leaves` は閉路の全ての合流の出どころを展開するので、
    /// 集まる組は根の選び方に依らない。
    fn join_roots<'c>(&self, ctx: &'c Body<'_, '_>) -> Vec<&'c super::context::JoinRecord> {
        let mut edges: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        let mut nested = BTreeSet::new();
        for record in &ctx.joins {
            for source in &record.sources {
                if let Some(anchor) = self.free_join_anchor(ctx, &source.ty)
                    && anchor != record.var.0
                {
                    nested.insert(anchor);
                    edges.entry(record.var.0).or_default().push(anchor);
                }
            }
        }
        let mut reached = BTreeSet::new();
        let reach = |start: u32, reached: &mut BTreeSet<u32>| {
            let mut stack = vec![start];
            while let Some(current) = stack.pop() {
                if reached.insert(current)
                    && let Some(next) = edges.get(&current)
                {
                    stack.extend(next.iter().copied());
                }
            }
        };
        let mut roots = Vec::new();
        for record in &ctx.joins {
            if !nested.contains(&record.var.0) {
                reach(record.var.0, &mut reached);
                roots.push(record);
            }
        }
        for record in &ctx.joins {
            if !reached.contains(&record.var.0) {
                reach(record.var.0, &mut reached);
                roots.push(record);
            }
        }
        roots
    }

    /// 型が、まだ型の決まらない合流の変数か、それと等しいと控えた変数なら、その合流の
    /// 変数の番号を返す。
    fn free_join_anchor(&self, ctx: &Body<'_, '_>, ty: &ITy) -> Option<u32> {
        let ITy::Var(var) = self.zonk(ty) else {
            return None;
        };
        if !self.is_free_variable(var) {
            return None;
        }
        self.join_anchor(ctx, var)
            .filter(|anchor| self.is_free_variable(TyVar(*anchor)))
    }

    /// 合流の葉: 出どころを zonk した型の並びで、まだ型の決まらない入れ子の合流
    /// （とその別名）を、その合流の出どころへ展開したもの。合流の変数自身は含めない。
    /// 一度求めた葉は `memo` に置く。
    fn join_leaves(
        &self,
        ctx: &Body<'_, '_>,
        anchor: u32,
        memo: &mut BTreeMap<u32, Vec<ITy>>,
    ) -> Vec<ITy> {
        if let Some(found) = memo.get(&anchor) {
            return found.clone();
        }
        let mut out = Vec::new();
        let mut visited = BTreeSet::from([anchor]);
        let mut stack = vec![anchor];
        while let Some(current) = stack.pop() {
            let Some(record) = ctx
                .join_index
                .get(&current)
                .and_then(|index| ctx.joins.get(*index))
            else {
                continue;
            };
            for source in &record.sources {
                match self.free_join_anchor(ctx, &source.ty) {
                    Some(inner) if inner == current || inner == anchor => {}
                    Some(inner) => {
                        if visited.insert(inner) {
                            stack.push(inner);
                        }
                    }
                    None => out.push(self.zonk(&source.ty)),
                }
            }
        }
        memo.insert(anchor, out.clone());
        out
    }

    /// 合流の葉を根からの位置ごとに分け、各位置の既定値の対象の範囲の変数と、引数の無い
    /// 構成子の型（閉じた範囲の型の候補）を集める。まだ型の決まらない合流の変数は、その
    /// 葉を同じ位置に置いて辿る。構成子・適用・関数型の位置と篩型の基を辿り、篩の述語と
    /// 効果は見ない。型を変えないので、集まる組は葉と枝の順に依らない。比べる組の数が
    /// 上限を超えたら `None` を返す。
    fn collect_join_positions(
        &self,
        ctx: &Body<'_, '_>,
        anchor: u32,
        state: &mut JoinAlignment<'_>,
    ) -> Option<JoinPositions> {
        let mut positions = JoinPositions::new();
        // 各項目は、根からの位置の列と、その位置までに展開した合流の変数の列を持つ。
        // 同じ合流の変数を自分の葉の内側で展開し直さない。
        let mut work: Vec<(ITy, Vec<JoinStep>, Vec<u32>)> = self
            .join_leaves(ctx, anchor, &mut state.leaves)
            .into_iter()
            .map(|leaf| (leaf, Vec::new(), vec![anchor]))
            .collect();
        while let Some((ty, path, expanded)) = work.pop() {
            // 項目ごとの手間（位置の列と展開の列の複製）も上限で数える。
            let cost = path.len().saturating_add(expanded.len()).saturating_add(1);
            state.budget = state.budget.checked_sub(cost)?;
            if let Some(inner) = self.free_join_anchor(ctx, &ty) {
                if !expanded.contains(&inner) {
                    let mut expanded = expanded;
                    expanded.push(inner);
                    for leaf in self.join_leaves(ctx, inner, &mut state.leaves) {
                        work.push((leaf, path.clone(), expanded.clone()));
                    }
                }
                continue;
            }
            let step = |path: &Vec<JoinStep>, next: JoinStep| {
                let mut path = path.clone();
                path.push(next);
                path
            };
            match self.zonk(&ty) {
                ITy::Var(var) => {
                    if state.pending.contains(&var.0) {
                        let entry = positions.entry(path).or_default();
                        if !entry.0.contains(&var) {
                            entry.0.push(var);
                        }
                    }
                }
                closed @ ITy::Con(_, _, _) if matches!(&closed, ITy::Con(_, args, _) if args.is_empty()) =>
                {
                    let entry = positions.entry(path).or_default();
                    if !entry.1.contains(&closed) {
                        entry.1.push(closed);
                    }
                }
                ITy::Con(head, args, index) => {
                    let arity = args.len();
                    for (child, arg) in args.into_iter().enumerate() {
                        work.push((
                            arg,
                            step(&path, JoinStep::Con(head, index.clone(), arity, child)),
                            expanded.clone(),
                        ));
                    }
                }
                ITy::App(head, args) => {
                    let head = match head {
                        IHead::Param(index) => (false, index),
                        IHead::Var(var) => (true, var.0),
                    };
                    let arity = args.len();
                    for (child, arg) in args.into_iter().enumerate() {
                        work.push((
                            arg,
                            step(&path, JoinStep::App(head, arity, child)),
                            expanded.clone(),
                        ));
                    }
                }
                ITy::Fn(function) => {
                    let arity = function.params.len();
                    for (child, param) in function.params.into_iter().enumerate() {
                        work.push((
                            param,
                            step(&path, JoinStep::Param(arity, child)),
                            expanded.clone(),
                        ));
                    }
                    work.push((function.ret, step(&path, JoinStep::Ret(arity)), expanded));
                }
                ITy::Refined(refined) => {
                    work.push((refined.base, step(&path, JoinStep::Base), expanded));
                }
                ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
            }
        }
        // 範囲の変数の無い位置は、同値類にも候補にも関わらない。
        positions.retain(|_, (vars, _)| !vars.is_empty());
        Some(positions)
    }

    /// 出どころがすべて同じ型で、その型が既定値の対象の範囲の変数を含み、それ以外の
    /// 未確定の型を含まず、篩が届かない合流を、範囲の既定値の選択より先にその型へ結ぶ。
    ///
    /// 同じ型どうしの合流はその型である（`join_type` の最初の腕、Lean の `joinType`）。
    /// 合流の変数を後戻りまで保留したままにすると、合流の結果が受ける射影の `Top` の要求や
    /// 注釈が、出どころの検査の範囲の変数へ届かず、検査が規則の既定値に決まって食い違う
    /// （設計書 02-05「Inputs for mandatory Scope checking」の、制約を使い切ってから既定値を
    /// 選ぶ決まり）。出どころが違う型の合流（狭い範囲を注釈した値との合流など）は結ばず、
    /// 合流の三つの腕と後戻りの比較に任せる。
    fn bind_identical_join(
        &mut self,
        record: &super::context::JoinRecord,
        pending: &BTreeSet<u32>,
    ) {
        if !self.is_free_variable(record.var) {
            return;
        }
        let mut common: Option<ITy> = None;
        for source in &record.sources {
            // 合流の変数自身（ハンドラの節の末尾）は、出どころの型を比べる対象に含めない。
            if let ITy::Var(var) = &source.ty
                && *var == record.var
            {
                continue;
            }
            let ty = self.zonk(&source.ty);
            match &common {
                None => common = Some(ty),
                Some(seen) if *seen == ty => {}
                Some(_) => return,
            }
        }
        let Some(joined) = common else {
            return;
        };
        let mut mentioned = false;
        let mut work = vec![joined.clone()];
        while let Some(ty) = work.pop() {
            match ty {
                ITy::Var(var) => {
                    if !pending.contains(&var.0) {
                        return;
                    }
                    mentioned = true;
                }
                ITy::Con(_, args, _) | ITy::App(_, args) => work.extend(args),
                ITy::Fn(function) => {
                    work.extend(function.params);
                    work.push(function.ret);
                }
                ITy::Refined(refined) => work.push(refined.base),
                ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
            }
        }
        if !mentioned || self.has_refinement_reachable(&joined) || self.occurs(record.var, &joined)
        {
            return;
        }
        let Some(reason) = record.sources.first().map(|source| source.reason.clone()) else {
            return;
        };
        if self
            .core_equal(&ITy::Var(record.var), &joined, &reason)
            .is_err()
        {
            self.clear_escape();
            return;
        }
        // 合流の変数と等しいと控えた束縛の変数も、`bind_join` と同じく同じ型へ結ぶ。
        let linked: Vec<TyVar> = self
            .join_links
            .iter()
            .filter(|(_, anchor)| **anchor == record.var.0)
            .map(|(linked, _)| TyVar(*linked))
            .collect();
        for linked in linked {
            if self.is_free_variable(linked)
                && self
                    .core_equal(&ITy::Var(linked), &joined, &reason)
                    .is_err()
            {
                self.clear_escape();
            }
        }
    }

    /// 篩の三つの腕で合流の型を決める必要があるか。
    ///
    /// どちらの出どころにも篩が届かず、型も確定している合流は、基準の版の後戻りの
    /// 比較（範囲の `Top` への拡大を含む）に任せる。型が未確定の出どころは、後で
    /// 篩が届く場合があるので、三つの腕で決める。
    fn join_needs_decision(&self, record: &super::context::JoinRecord) -> bool {
        // リストの要素型は、篩を持たない要素でも決める（`List[_]` を残さない）。
        if record.list {
            return true;
        }
        let mut refined = false;
        let mut unresolved = false;
        for source in &record.sources {
            let ty = self.zonk(&source.ty);
            refined |= self.has_refinement_reachable(&ty);
            unresolved |= self.unresolved_type(&ty);
        }
        refined || unresolved
    }

    /// 変数が属する合流の変数（`JoinRecord` の結果）。合流の変数でなければ None。
    fn join_anchor(&self, ctx: &Body<'_, '_>, var: TyVar) -> Option<u32> {
        if ctx.join_index.contains_key(&var.0) {
            return Some(var.0);
        }
        self.join_links.get(&var.0).copied()
    }

    /// リストの要素の義務が全て同じ型なら、その型を要素型にする。要素の型が
    /// 同じ篩を持つとき、証明の失敗で基の型へ戻さない（rv-d2 の g14）。
    fn list_join_type(
        &self,
        ctx: &Body<'_, '_>,
        record: &super::context::JoinRecord,
    ) -> Option<ITy> {
        let node = record.list_node?;
        let elements = ctx.list_elements.get(&node)?;
        let mut common: Option<ITy> = None;
        for index in elements.iter().flatten() {
            let obligation = ctx.refine_obligations.get(*index)?;
            let from = self.zonk(&obligation.from);
            match &common {
                None => common = Some(from),
                Some(existing) if *existing == from => {}
                Some(_) => return None,
            }
        }
        common
    }

    /// まだ型を決めていない合流を、内側から一巡で決める。
    ///
    /// `ctx.joins` は内側の合流から順に積まれる。`join_cursor` は決まっていない
    /// 最も内側の合流を指し、決まったものを後戻りのたびに回さない。内側の合流が
    /// 決まらないうちは、それを出どころに持つ外側の合流も決まらないので、一巡で
    /// 足りる。
    fn decide_joins(&mut self, ctx: &mut Body<'_, '_>) {
        if ctx.join_cursor >= ctx.joins.len() {
            return;
        }
        let limit = self.join_limit(ctx);
        let mut index = ctx.join_cursor;
        let mut first_undecided = None;
        while index < ctx.joins.len() {
            let Some(record) = ctx.joins.get(index).cloned() else {
                break;
            };
            let decided = if !self.is_free_variable(record.var) {
                true
            } else if !self.join_needs_decision(&record) {
                // 篩も未確定の型も無い合流は、従来の後戻りの比較に任せる。
                true
            } else if let Some(joined) = self
                .list_join_type(ctx, &record)
                .or_else(|| super::refine_ctx::join_type(self, ctx, &record, limit))
            {
                self.bind_join(ctx, &record, joined);
                !self.is_free_variable(record.var)
            } else {
                false
            };
            if decided {
                if index == ctx.join_cursor {
                    ctx.join_cursor = ctx.join_cursor.saturating_add(1);
                }
            } else if first_undecided.is_none() {
                first_undecided = Some(index);
            }
            index = index.saturating_add(1);
        }
        if let Some(first) = first_undecided {
            ctx.join_cursor = first;
        }
    }

    /// 型が合流の変数（`JoinRecord` の結果）か、その変数と等しいと保留した変数で、
    /// まだ結んでいないか。
    fn pending_join(&self, ctx: &Body<'_, '_>, ty: &ITy) -> bool {
        match self.zonk(ty) {
            ITy::Var(var) => {
                self.is_free_variable(var)
                    && self
                        .join_anchor(ctx, var)
                        .is_some_and(|anchor| self.is_free_variable(TyVar(anchor)))
            }
            ITy::Con(..)
            | ITy::Fn(_)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Refined(_)
            | ITy::Error => false,
        }
    }

    /// 合流を待つ等しさの、合流でない側の変数を合流へ結び付ける。
    fn link_join(&mut self, ctx: &Body<'_, '_>, expected: &ITy, found: &ITy) {
        let anchor = self
            .join_anchor_of_type(ctx, expected)
            .or_else(|| self.join_anchor_of_type(ctx, found));
        let Some(anchor) = anchor else {
            return;
        };
        for ty in [expected, found] {
            if let ITy::Var(var) = self.zonk(ty)
                && self.is_free_variable(var)
                && self.join_anchor(ctx, var).is_none()
            {
                self.join_links.insert(var.0, anchor);
            }
        }
    }

    /// 型が合流を待つ変数なら、その合流の変数を返す。
    fn join_anchor_of_type(&self, ctx: &Body<'_, '_>, ty: &ITy) -> Option<u32> {
        let ITy::Var(var) = self.zonk(ty) else {
            return None;
        };
        self.is_free_variable(var)
            .then(|| self.join_anchor(ctx, var))
            .flatten()
    }

    /// 合流の解決を待つ流れか。出どころ（枝の型）と行き先（合流の結果を期待型へ
    /// 流す位置）のどちらかが合流の変数なら、後戻りの箇所まで保留する。
    fn waits_for_join(&self, ctx: &Body<'_, '_>, from: &ITy, to: &ITy) -> bool {
        self.pending_join(ctx, from) || self.pending_join(ctx, to)
    }

    /// 義務と同じ上限を使う。本体を持たない制約検査に含意の予算はない
    /// （設計書 02-05「Joining types with refinements」「Decision limits and steps accounting」）。
    pub(super) fn join_limit(&self, ctx: &Body<'_, '_>) -> Option<crate::proof::query::StepLimit> {
        ctx.proof_limit()
    }

    /// 合流の変数を、決まった合流の型へ結ぶ。
    ///
    /// 合流の変数と等しいと控えた束縛の変数も同じ型へ結ぶ。保留の列では宣言の
    /// 流れ（`return` など）が先に来るので、ここで結ばないと束縛の変数が
    /// 返り値の型へ先に決まり、合流の型との食い違いになる。
    fn bind_join(
        &mut self,
        ctx: &mut Body<'_, '_>,
        record: &super::context::JoinRecord,
        joined: ITy,
    ) {
        let Some(reason) = record.sources.first().map(|source| source.reason.clone()) else {
            return;
        };
        let var = ITy::Var(record.var);
        if let Err(code) = self.core_equal(&var, &joined, &reason) {
            self.pair_failure(ctx, code, &joined, &var, &reason);
            // 合流の型が自分の変数を含むなどの食い違いでは、変数を誤りの型にして
            // 回復し、同じ制約を保留し続けない（設計書 02-05「Error reporting and continuing checking」）。
            self.poison(std::slice::from_ref(&var));
        }
        let linked: Vec<TyVar> = self
            .join_links
            .iter()
            .filter(|(_, anchor)| **anchor == record.var.0)
            .map(|(linked, _)| TyVar(*linked))
            .collect();
        for linked in linked {
            if !self.is_free_variable(linked) {
                continue;
            }
            let ty = ITy::Var(linked);
            if let Err(code) = self.core_equal(&ty, &joined, &reason) {
                self.pair_failure(ctx, code, &joined, &ty, &reason);
                self.poison(std::slice::from_ref(&ty));
            }
        }
    }

    fn solve_pair(
        &mut self,
        ctx: &mut Body<'_, '_>,
        c: Constraint,
        deferred: &mut Vec<Constraint>,
    ) {
        self.note_constraint(&c);
        match c {
            Constraint::Equal {
                expected,
                found,
                reason,
            } => {
                // 合流の変数を出どころか行き先に持つ等しさも、合流の型を決めるまで
                // 保留する。ここで結ぶと、束縛の変数などほかの変数を通って合流の
                // 変数が先に行き先の型へ決まってしまう。
                if self.waits_for_join(ctx, &expected, &found) {
                    self.link_join(ctx, &expected, &found);
                    deferred.push(Constraint::Equal {
                        expected,
                        found,
                        reason,
                    });
                    return;
                }
                if reason.kind == ReasonKind::LambdaReturn
                    && ctx
                        .lambda_body_ends
                        .get(&reason.span)
                        .is_some_and(|end| ctx.reported_body_values.contains(end))
                {
                    return;
                }
                if self.call_return(ctx, &expected, &found, &reason) {
                    return;
                }
                if let Err(code) = self.core_equal(&expected, &found, &reason) {
                    self.pair_failure(ctx, code, &expected, &found, &reason);
                } else {
                    self.finish_pair(ctx, layers::PairKind::Equal, expected, found, reason);
                }
            }
            Constraint::Flow { from, to, reason } => {
                // 合流の変数を出どころか行き先に持つ流れは、後戻りの箇所で
                // 合流の型へ結んでから解く。ここで解くと最初の出どころが
                // 合流の結果になり、ほかの枝をその篩へ合わせてしまう
                // （設計書 02-05「Joining types with refinements」）。
                if self.waits_for_join(ctx, &from, &to) {
                    deferred.push(Constraint::Flow { from, to, reason });
                    return;
                }
                let (source, target) = self.flow_pair(&from, &to);
                match self.flow(&source, &target, &reason) {
                    Ok(false) => deferred.push(Constraint::Flow { from, to, reason }),
                    Err(code) => self.pair_failure(ctx, code, &to, &from, &reason),
                    Ok(true) => {
                        self.finish_pair(ctx, layers::PairKind::Flow, from, to, reason);
                    }
                }
            }
            Constraint::Base { from, to, reason } => {
                if !self.skip_provenance
                    && matches!(reason.kind, ReasonKind::Pattern | ReasonKind::Return)
                {
                    // 芯の照合では従来のパターンの等号と同じ向き・由来を保つ。
                    // 頂上を除く層の共有だけを第二相の Base に任せる。
                    if self.waits_for_join(ctx, &from, &to) {
                        self.link_join(ctx, &from, &to);
                        deferred.push(Constraint::Base { from, to, reason });
                    } else {
                        let (expected, found) = if reason.kind == ReasonKind::Return {
                            (&to, &from)
                        } else {
                            (&from, &to)
                        };
                        if let Err(code) = self.core_equal(expected, found, &reason) {
                            self.pair_failure(ctx, code, expected, found, &reason);
                        } else {
                            self.finish_pair(ctx, layers::PairKind::Base, from, to, reason);
                        }
                    }
                    return;
                }
                let source = self.zonk(&from);
                if matches!(source, ITy::Var(_)) {
                    deferred.push(Constraint::Base { from, to, reason });
                    return;
                }
                match source {
                    ITy::Var(_) => {}
                    ITy::Refined(refined) => {
                        if let Err(code) = self.equal_base(&to, &refined.base, &reason) {
                            self.pair_failure(ctx, code, &to, &refined.base, &reason);
                        } else {
                            // 出どころの型変数との由来を保ち、宣言の型に由来する
                            // 食い違いを、派生した別の誤りとして重ねない。
                            self.record_provenance(&to, &from, &reason);
                        }
                    }
                    other @ (ITy::Con(..)
                    | ITy::Fn(_)
                    | ITy::Param(_)
                    | ITy::App(..)
                    | ITy::Rigid { .. }
                    | ITy::Error) => {
                        // `equal_base` は `to` と基の型の組をすでに記録する。基の型が
                        // `from` そのもので、型変数も含まないなら、続けて記録する組は
                        // 同じであり、由来の状態は変わらない。両方の型に誤りが無いことも
                        // 確かめ、`equal` が記録を行わない場合には省かない。
                        let repeated = other == from
                            && !contains_var_or_error(&other)
                            && !self.contains_error(&to);
                        if let Err(code) = self.equal_base(&to, &other, &reason) {
                            self.pair_failure(ctx, code, &to, &other, &reason);
                        } else if !repeated {
                            self.record_provenance(&to, &from, &reason);
                        }
                    }
                }
                self.retain_pair(ctx, layers::PairKind::Base, from, to, reason);
            }
            Constraint::OneOf { .. }
            | Constraint::Equality { .. }
            | Constraint::Key { .. }
            | Constraint::Class { .. }
            | Constraint::Try { .. }
            | Constraint::Resource { .. }
            | Constraint::EffSub { .. } => {
                // 型以外の制約も、解く段で黙って捨てずに次の分類へ戻す。
                ctx.add(c);
            }
            // 篩の層が確定した型で判定するため、第一相では解かずに保留する。
            Constraint::Refine(o) => ctx.add(Constraint::Refine(o)),
        }
    }
    // 宣言が先に決めた変数を定めるパターンとの食い違いは、その宣言への流れ込む位置で示す。
    // 型の表示は、ほかの制約で引数の型が決まった後まで待つ（設計書 02-05「Error reporting and continuing checking」）。
    #[cold]
    #[inline(never)]
    pub(super) fn pair_failure(
        &mut self,
        ctx: &mut Body<'_, '_>,
        code: DiagCode,
        expected: &ITy,
        found: &ITy,
        reason: &Reason,
    ) {
        if code == DiagCode::E0401
            && (self.depends_on_pending_result(expected) || self.depends_on_pending_result(found))
        {
            // 束縛を定める比較は、保留する前に宣言側の要求へ位置を移す。
            // 原因が即時か遅延かで、同じ独立した誤りの一次位置を変えない。
            if matches!(reason.kind, ReasonKind::Pattern | ReasonKind::Try)
                && self.escaped.is_none()
                && self.provenance_failure(ctx, expected, found, reason)
            {
                return;
            }
            // 呼び出しを解いてから原因の有無を判定する。ここで根を無効にすると、
            // 呼び出し自体の E0403 まで失う（設計書 02-05「Error reporting and continuing checking」）。
            self.dependent_late.push((
                code,
                expected.clone(),
                found.clone(),
                reason.clone(),
                self.escaped.take(),
            ));
            return;
        }
        if code == DiagCode::E0401 && self.provenance_failure(ctx, expected, found, reason) {
            return;
        }
        if code == DiagCode::E0401 && reason.kind == ReasonKind::FnBody {
            // ラムダを渡す引数の制約も解いてから、戻り値の編集が可能か判定する。
            // 既に報告対象となった本体では、既定の Unit との比較を重ねない。
            ctx.reported_body_values.insert(reason.span);
            self.late.push((
                code,
                expected.clone(),
                found.clone(),
                reason.clone(),
                self.escaped.take(),
            ));
            return;
        }
        if reason.priority == Priority::Declared
            && code == DiagCode::E0401
            && matches!(reason.kind, ReasonKind::Return | ReasonKind::BindAnnotation)
            && let ITy::Var(v) = found
            && self
                .declared
                .get(&self.root(*v).0)
                .is_some_and(|r| r != reason)
        {
            // ここで誤りの型にすると、手順 2 の束縛との食い違いを報告できなくなる。
            // 移し替えた報告が変数を誤りの型にした後で、宣言どうしの報告の要否を決める。
            self.dependent_late.push((
                code,
                expected.clone(),
                found.clone(),
                reason.clone(),
                self.escaped.take(),
            ));
            return;
        }
        if reason.priority != Priority::Declared
            && code == DiagCode::E0401
            && reason.kind == ReasonKind::Pattern
            // パターンの等しい型の制約は、expected が値の側、found がパターンの側である。
            && let ITy::Var(v) = found
            && let Some(r) = self.declared.get(&self.root(*v).0).cloned()
            && !(reason.span.file == r.span.file
                && reason.span.start >= r.span.start
                && reason.span.end <= r.span.end)
        {
            self.redirected.insert(self.root(*v).0);
            let escaped = self.escaped.take();
            self.late
                .push((code, found.clone(), expected.clone(), r, escaped));
            return;
        }
        if reason.priority != Priority::Declared
            && code == DiagCode::E0401
            && [expected, found]
                .iter()
                .any(|ty| matches!(ty, ITy::Var(v) if self.redirected.contains(&self.root(*v).0)))
        {
            // 宣言の型との比較だけで生じた使う側の誤りは、束縛の報告から誤りの型が伝わるまで待つ。
            // パターンの失敗と違い、理由と位置は変えない（設計書 02-05「Error reporting and continuing checking」）。
            self.dependent_late.push((
                code,
                expected.clone(),
                found.clone(),
                reason.clone(),
                self.escaped.take(),
            ));
            return;
        }
        self.failure(ctx, code, expected, found, reason);
    }
    fn bounds(
        &mut self,
        ctx: &mut Body<'_, '_>,
        bounds: Vec<Constraint>,
        final_pass: bool,
    ) -> Vec<Constraint> {
        // 部分の比較可能性を検査しても、E0406 は元の式の外側の型を示す。
        // 診断用の型を別に保持し、誤りの伝播は従来どおり部分の型へ行う。
        for constraint in &bounds {
            self.note_constraint(constraint);
        }
        let mut pending: Vec<_> = bounds.into_iter().rev().map(|c| (c, None)).collect();
        let mut unknown = BTreeMap::new();
        let mut waiting = vec![];
        while let Some((c, outer)) = pending.pop() {
            let original = c.clone();
            let (ty, r, kind) = match c {
                Constraint::OneOf { ty, reason, set } => (ty, reason, BoundKind::Set(set)),
                Constraint::Equality { ty, reason } => (ty, reason, BoundKind::Equality),
                Constraint::Key { ty, reason } => (ty, reason, BoundKind::Key),
                Constraint::Equal { .. }
                | Constraint::Flow { .. }
                | Constraint::Base { .. }
                | Constraint::Class { .. }
                | Constraint::Try { .. }
                | Constraint::Resource { .. }
                | Constraint::EffSub { .. } => continue,
                // 境界の制約ではない。捨てずに保留の列へ戻す。
                Constraint::Refine(o) => {
                    ctx.add(Constraint::Refine(o));
                    continue;
                }
            };
            let mode = kind.mode();
            let set = kind.set();
            let t = self.zonk(&ty);
            // 空集合の書式は値の型に依存せず不適合なので、回復中も報告する
            // （設計書 02-05「Constraint solving」）。
            let independent_format =
                r.kind == ReasonKind::InterpFormat && set.is_some_and(|s| s.0.is_empty());
            if matches!(t, ITy::Error) && !independent_format {
                continue;
            }
            if !final_pass && !self.has_recovery(&ty) && self.provisional_dependency(&ty, &r) {
                waiting.push(original);
                continue;
            }
            if let Some(set) = set
                && self.has_recovery(&ty)
            {
                let actual = self.recovered_type(&ty);
                if (independent_format
                    || !has_error(&actual)
                    || r.kind == ReasonKind::InterpFormat && !matches!(&actual, ITy::Error))
                    && !matches!(&actual, ITy::Con(TyCon::Builtin(b), args, _) if args.is_empty() && set.contains(*b))
                {
                    self.bound_failure(ctx, &actual, outer.as_ref(), &r, mode, Some(set));
                    self.poison(&[ty]);
                }
                continue;
            }
            // 型変数は呼び出し側の制約を待ち、最後まで幅が決まらなければ Integer にする。
            // 既知の不適合な型への診断は保つ（設計書 02-05「Constraint solving」）。
            if set == Some(TySet::INT_DIV)
                && (!matches!(&t, ITy::Var(_)) || final_pass)
                && !matches!(&t, ITy::Con(TyCon::Builtin(b), args, _)
                    if args.is_empty() && TySet::INT_DIV.contains(*b))
            {
                let integer = super::generate::basic(B::INTEGER);
                if let Err(code) = self.equal(&integer, &ty, &r) {
                    self.pair_failure(ctx, code, &integer, &ty, &r);
                }
                continue;
            }
            match t {
                ITy::Var(v) => {
                    unknown.entry(self.root(v).0).or_insert(r);
                    waiting.push(original);
                }
                ITy::Param(i) => {
                    ctx.solver = std::mem::take(self);
                    super::traits::check_bound(ctx, i, mode, set, &r);
                    *self = std::mem::take(&mut ctx.solver);
                }
                ITy::Rigid { clause, index } => {
                    ctx.solver = std::mem::take(self);
                    super::traits::check_rigid_bound(ctx, clause, index, mode, set, &r);
                    *self = std::mem::take(&mut ctx.solver);
                }
                // 境界は基の型で決まる。篩の述語は値の義務が扱うので、基で同じ検査を
                // 通すために制約を基の型で積み直す。
                ITy::Refined(rf) => {
                    let base = rf.base;
                    let constraint = match kind {
                        BoundKind::Set(set) => Constraint::OneOf {
                            ty: base,
                            reason: r,
                            set,
                        },
                        BoundKind::Equality => Constraint::Equality {
                            ty: base,
                            reason: r,
                        },
                        BoundKind::Key => Constraint::Key {
                            ty: base,
                            reason: r,
                        },
                    };
                    self.note_constraint(&constraint);
                    pending.push((constraint, outer));
                }
                ITy::Con(con, args, _) => {
                    let mut valid = true;
                    let mut indices = vec![];
                    if mode == Bound::Set {
                        valid =
                            matches!(con,TyCon::Builtin(b) if set.is_some_and(|s|s.contains(b)));
                    } else {
                        match con {
                            TyCon::External(_) => valid = false,
                            TyCon::Builtin(b) => {
                                valid = b.def().is_some_and(|d| {
                                    !matches!(
                                        d.class,
                                        BuiltinTypeClass::Opaque | BuiltinTypeClass::Resource
                                    )
                                }) && (mode != Bound::Key
                                    || !matches!(b, B::FLOAT | B::FLOAT32));
                                if b.def()
                                    .is_some_and(|d| d.class == BuiltinTypeClass::Collection)
                                {
                                    indices.extend(0..args.len());
                                }
                            }
                            TyCon::Adt(id) => {
                                if let Some(a) = ctx.decls.out.adts.get(id) {
                                    valid = !a.eq_summary.always
                                        && (mode != Bound::Key || !a.key_summary.always);
                                    indices.extend(
                                        a.eq_summary
                                            .depends_on
                                            .iter()
                                            .filter_map(|i| usize::try_from(*i).ok()),
                                    );
                                    if mode == Bound::Key {
                                        indices.extend(
                                            a.key_summary
                                                .depends_on
                                                .iter()
                                                .filter_map(|i| usize::try_from(*i).ok()),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    if valid {
                        indices.sort_unstable();
                        indices.dedup();
                        for i in indices.into_iter().rev() {
                            if let Some(t) = args.get(i) {
                                let constraint = if mode == Bound::Key {
                                    Constraint::Key {
                                        ty: t.clone(),
                                        reason: r.clone(),
                                    }
                                } else {
                                    Constraint::Equality {
                                        ty: t.clone(),
                                        reason: r.clone(),
                                    }
                                };
                                self.note_constraint(&constraint);
                                let outer = (mode == Bound::Equality)
                                    .then(|| outer.clone().unwrap_or_else(|| ty.clone()));
                                pending.push((constraint, outer));
                            }
                        }
                    } else {
                        self.bound_failure(ctx, &ty, outer.as_ref(), &r, mode, set);
                    }
                }
                ITy::Fn(_) | ITy::App(..) | ITy::Error => {
                    self.bound_failure(ctx, &ty, outer.as_ref(), &r, mode, set)
                }
            }
        }
        if final_pass {
            for (ty, r) in &self.required {
                if let ITy::Var(v) = self.zonk(ty) {
                    unknown.entry(self.root(v).0).or_insert(r.clone());
                }
            }
            for (_, r) in unknown {
                ctx.diagnostic(
                    DiagBuilder::new(DiagCode::E0407)
                        .primary(r.span)
                        .help("annotate")
                        .build(),
                );
            }
        }
        waiting
    }
    fn contains_float(&self, ctx: &Body<'_, '_>, ty: &ITy) -> bool {
        let mut pending = vec![self.zonk(ty)];
        while let Some(ty) = pending.pop() {
            match ty {
                ITy::Con(TyCon::Builtin(B::FLOAT | B::FLOAT32), _, _) => return true,
                ITy::Con(TyCon::Adt(id), args, _) => {
                    if let Some(adt) = ctx.decls.out.adts.get(id) {
                        if adt.key_summary.always {
                            return true;
                        }
                        for i in &adt.key_summary.depends_on {
                            if let Some(t) = usize::try_from(*i).ok().and_then(|i| args.get(i)) {
                                pending.push(t.clone());
                            }
                        }
                    }
                }
                ITy::Con(_, args, _) => pending.extend(args),
                // 浮動小数点数の有無は基の型で決まる。
                ITy::Refined(r) => pending.push(r.base),
                ITy::Fn(_)
                | ITy::App(..)
                | ITy::Var(_)
                | ITy::Param(_)
                | ITy::Rigid { .. }
                | ITy::Error => {}
            }
        }
        false
    }
    fn bound_failure(
        &mut self,
        ctx: &mut Body<'_, '_>,
        ty: &ITy,
        outer: Option<&ITy>,
        r: &Reason,
        mode: Bound,
        set: Option<TySet>,
    ) {
        if r.kind == ReasonKind::InterpFormat {
            ctx.diagnostic(self.format_diagnostic(ctx, ty, r, set));
            if !self.contains_error(ty) {
                self.poison(std::slice::from_ref(ty));
            }
            return;
        }
        let code = if mode == Bound::Key {
            DiagCode::E0423
        } else if mode == Bound::Equality {
            DiagCode::E0406
        } else if r.kind == ReasonKind::Interp {
            DiagCode::E0422
        } else {
            DiagCode::E0405
        };
        let mut d = DiagBuilder::new(code)
            .primary(r.span)
            .arg("ty", self.show(ctx, outer.unwrap_or(ty)))
            .arg("op", op_text(&r.kind));
        if code == DiagCode::E0423 && self.contains_float(ctx, ty) {
            d = d.help("float");
        }
        if code == DiagCode::E0422 {
            d = self.interpolation_help(ctx, ty, r.span, d);
        }
        if code == DiagCode::E0406 {
            d = d.note("why");
        }
        if let Some(set) = set
            && code == DiagCode::E0405
        {
            let allowed =
                crate::diag::code_list(set.0.iter().filter_map(|b| b.def()).map(|d| d.name));
            d = d.arg("allowed", allowed).note("allowed");
        }
        if code == DiagCode::E0405
            && matches!(
                r.kind,
                ReasonKind::Operator {
                    op: OpName::Bin(BinOp::Div)
                }
            )
            && matches!(self.zonk(ty), ITy::Con(TyCon::Builtin(b), _, _) if TySet::INT_DIV.contains(b))
        {
            d = d.help_edits(
                "div",
                vec![Edit {
                    span: r.related.unwrap_or(r.span),
                    replacement: "div".into(),
                }],
            );
        }
        ctx.diagnostic(d.build());
        if !self.contains_error(ty) {
            self.poison(std::slice::from_ref(ty));
        }
    }

    /// 書式の位置を主位置、値の元位置を関連位置にする。変換を自動挿入しない。
    pub(super) fn format_diagnostic(
        &self,
        ctx: &Body<'_, '_>,
        ty: &ITy,
        r: &Reason,
        set: Option<TySet>,
    ) -> crate::diag::Diagnostic {
        let allowed = set.map_or_else(String::new, |set| {
            if set.0.is_empty() {
                super::text::FORMAT_EMPTY_TYPES.into()
            } else {
                crate::diag::code_list(set.0.iter().filter_map(|b| b.def()).map(|d| d.name))
            }
        });
        let help = if set == Some(TySet::FORMAT_FIXED)
            && matches!(self.zonk(ty), ITy::Con(TyCon::Builtin(b), _, _) if TySet::FORMAT_INT.contains(b))
        {
            "integer_fixed"
        } else {
            "change"
        };
        DiagBuilder::new(DiagCode::E0468)
            .primary(r.related.unwrap_or(r.span))
            .secondary(r.span, "value")
            .arg("ty", self.show(ctx, ty))
            .arg("allowed", allowed)
            .note("allowed")
            .help(help)
            .build()
    }

    /// `Show` の実装とこのモジュールの import に合う、文字列への変換の案内を作る。
    pub(super) fn interpolation_help(
        &self,
        ctx: &Body<'_, '_>,
        ty: &ITy,
        span: Span,
        d: DiagBuilder,
    ) -> DiagBuilder {
        let Some(alias) = super::traits::trait_import_alias(ctx, span) else {
            return d.help("import_show");
        };
        let Some(class) = ctx.decls.resolved.stdlib("Benitoite.Trait.Show") else {
            return d.help("convert");
        };
        if !super::traits::implements(ctx, self, class, ty) {
            return d.help("convert");
        }
        let function = format!("{alias}.Show.show");
        let edits = source(ctx.decls.sources, span)
            .map(|expr| Edit {
                span,
                replacement: format!("{function}({expr})"),
            })
            .into_iter()
            .collect();
        d.arg("function", function).help_edits("show", edits)
    }
    fn failure_mentions_row(&self, ty: &ITy, row: EffInfer) -> bool {
        let mut pending = vec![self.zonk(ty)];
        let mut seen = BTreeSet::new();
        while let Some(t) = pending.pop() {
            match t {
                ITy::Fn(f) => {
                    if f.effect.var == Some(row) {
                        return true;
                    }
                    if let Some(v) = f.effect.var
                        && seen.insert(v.0)
                    {
                        pending.extend(self.failure_types(&f.effect));
                    } else {
                        pending.extend(f.effect.failures);
                    }
                    pending.extend(f.params);
                    pending.push(f.ret);
                }
                ITy::Con(_, ts, _) | ITy::App(_, ts) => pending.extend(ts),
                // 行は篩の中に無く、基の関数型にだけ現れる。
                ITy::Refined(r) => pending.push(r.base),
                ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
            }
        }
        false
    }
    fn propagate_effects(&mut self, ctx: &mut Body<'_, '_>) {
        let has_failures = self
            .effects
            .iter()
            .any(|(sub, _, _, _, _)| !sub.failures.is_empty() || !sub.fixed.failures.is_empty());
        let mut pending: Vec<_> = (0..self.effects.len()).collect();
        loop {
            let mut changed = false;
            // 型を先に結び、Fail 以外の残りだけを行へ伝える。節の出力の Fail を
            // 本体の上限に混ぜない（設計書 02-05「Constraint solving」）。
            for index in pending.iter().copied().filter(|_| has_failures) {
                let Some((sub, sup, r, pair, _)) = self.effects.get(index).cloned() else {
                    continue;
                };
                if pair.as_ref().is_some_and(|(a, b)| {
                    matches!(self.zonk(a), ITy::Error) || matches!(self.zonk(b), ITy::Error)
                }) {
                    continue;
                }
                let source = self.failure_types(&sub);
                let target = sup
                    .failures
                    .iter()
                    .cloned()
                    .chain(sup.fixed.failures.iter().map(super::context::lift))
                    .collect::<Vec<_>>();
                for ty in source {
                    if let Some(expected) = target.first() {
                        let mut failure_reason = r.clone();
                        failure_reason.kind = ReasonKind::FailureType;
                        failure_reason.call_value_help = r.call_value_help
                            || !super::context::arg_slot_calls_in_ty(expected).is_empty()
                            || !super::context::arg_slot_calls_in_ty(&ty).is_empty();
                        if let Err(code) = self.equal(expected, &ty, &failure_reason) {
                            let code = if matches!(
                                code,
                                DiagCode::E0401
                                    | DiagCode::E0402
                                    | DiagCode::E0403
                                    | DiagCode::E0454
                            ) {
                                DiagCode::E0514
                            } else {
                                code
                            };
                            if self.failure_reported.insert((r.span, code)) {
                                let mut report_reason = r.clone();
                                report_reason.call_value_help = r.call_value_help
                                    || !super::context::arg_slot_calls_in_ty(expected).is_empty()
                                    || !super::context::arg_slot_calls_in_ty(&ty).is_empty();
                                self.failure(ctx, code, expected, &ty, &report_reason);
                            }
                        }
                    } else if let Some(v) = sup.var {
                        let existing = usize::try_from(v.0)
                            .ok()
                            .and_then(|i| self.effs.get(i))
                            .and_then(|st| st.failures.first())
                            .cloned();
                        if let Some(expected) = existing {
                            let mut failure_reason = r.clone();
                            failure_reason.kind = ReasonKind::FailureType;
                            failure_reason.call_value_help = r.call_value_help
                                || !super::context::arg_slot_calls_in_ty(&expected).is_empty()
                                || !super::context::arg_slot_calls_in_ty(&ty).is_empty();
                            if let Err(code) = self.equal(&expected, &ty, &failure_reason) {
                                let code = if matches!(
                                    code,
                                    DiagCode::E0401
                                        | DiagCode::E0402
                                        | DiagCode::E0403
                                        | DiagCode::E0454
                                ) {
                                    DiagCode::E0514
                                } else {
                                    code
                                };
                                if self.failure_reported.insert((r.span, code)) {
                                    let mut report_reason = r.clone();
                                    report_reason.call_value_help = r.call_value_help
                                        || !super::context::arg_slot_calls_in_ty(&expected)
                                            .is_empty()
                                        || !super::context::arg_slot_calls_in_ty(&ty).is_empty();
                                    self.failure(ctx, code, &expected, &ty, &report_reason);
                                }
                            }
                        } else if self.failure_mentions_row(&ty, v) {
                            if self.failure_reported.insert((r.span, DiagCode::E0404)) {
                                self.failure(ctx, DiagCode::E0404, &ty, &ty, &r);
                            }
                        } else {
                            let allowed = usize::try_from(v.0)
                                .ok()
                                .and_then(|i| self.effs.get(i))
                                .map(|st| st.clauses.clone())
                                .unwrap_or_default();
                            // 節の剛な範囲の変数を含む失敗の型を、その節の外の効果の
                            // 変数へ最初に流す経路も断る。型の変数の `clauses` と同じく、
                            // 効果の変数に許された節の内側でだけ使える（設計書 01-06
                            // 「Typing effect declarations and handlers (first release)」）。
                            if let Err(code) = self.restrict_scope(&ty, &allowed) {
                                let code = if code == DiagCode::E0401 {
                                    DiagCode::E0514
                                } else {
                                    code
                                };
                                if self.failure_reported.insert((r.span, code)) {
                                    // 期待側は節の変数を Top に広げ、漏れた失敗の型を
                                    // 「同じ効果の集合に入れられない」形で示す。
                                    let found = self.finalize(&ty, ctx.decls.resolved);
                                    let expected = super::context::lift(
                                        &super::effects::widen_clause_ranges(&found),
                                    );
                                    self.failure(ctx, code, &expected, &ty, &r);
                                }
                            } else if let Some(st) =
                                usize::try_from(v.0).ok().and_then(|i| self.effs.get_mut(i))
                            {
                                st.failures.push(ty);
                                changed = true;
                            }
                        }
                    } else if self.failure_reported.insert((r.span, DiagCode::E0501)) {
                        let effect = self.diagnostic_type(&ty);
                        let range_params = ctx.range_param_names();
                        let clause_ranges = ctx.clause_range_names();
                        let name = format!(
                            "Failure.Fail[{}]",
                            effect.show(&TyNames {
                                bindings: &ctx.decls.resolved.bindings,
                                adts: &ctx.decls.out.adts,
                                effects: &ctx.decls.out.effects,
                                type_params: &ctx.type_param_names(),
                                effect_params: &ctx.scheme.effect_params,
                                range_params: &range_params,
                                clause_ranges: &clause_ranges,
                            })
                        );
                        let d = missing_effect(ctx, &r, &name, r.span);
                        ctx.diagnostic(d);
                    }
                }
            }
            let mut escaped_atoms = Vec::new();
            for (sub, sup, r, pair, relation) in &self.effects {
                if pair.as_ref().is_some_and(|(a, b)| {
                    matches!(self.zonk(a), ITy::Error) || matches!(self.zonk(b), ITy::Error)
                }) {
                    continue;
                }
                let Some(v) = sup.var else {
                    continue;
                };
                // 節の本体の効果は、ハンドラの外の効果の変数へ流すときに節の剛な範囲の
                // 変数の原子を同名の Top の原子へ丸める。外の文脈の効果の変数に節の
                // 変数を残さない（設計書 01-06「Typing effect declarations and handlers
                // (first release)」）。
                let widen_clauses = sub
                    .var
                    .and_then(|source| usize::try_from(source.0).ok())
                    .and_then(|index| self.widen.get(index))
                    .and_then(|clauses| clauses.as_ref());
                let current = self.finalize_effect(sub);
                let origins = sub
                    .var
                    .and_then(|v| usize::try_from(v.0).ok().and_then(|i| self.effs.get(i)))
                    .map(|s| s.origins.clone())
                    .unwrap_or_default();
                // 流入先の効果の変数に許される節。原子は、その集合の外の節の
                // 範囲の変数を持てない。持っていれば、型の変数の逃げ出しと
                // 同じく既存の符号で断る（設計書 01-06「Typing effect
                // declarations and handlers (first release)」）。
                let allowed = usize::try_from(v.0)
                    .ok()
                    .and_then(|i| self.effs.get(i))
                    .map(|state| state.clauses.clone())
                    .unwrap_or_default();
                if let Some(state) = usize::try_from(v.0).ok().and_then(|i| self.effs.get_mut(i)) {
                    for elem in elements(&current) {
                        if !effect_accepts(
                            *relation,
                            &sup.fixed,
                            &elem,
                            widen_clauses.map(Vec::as_slice),
                        ) {
                            let target = match (&elem, &widen_clauses) {
                                (Elem::Name(atom), Some(clauses))
                                    if atom.index().clause_variable().is_some_and(
                                        |(clause, _, _)| clauses.contains(&clause),
                                    ) =>
                                {
                                    Elem::Name(widen_clause_atom(atom))
                                }
                                _ => elem.clone(),
                            };
                            if let Elem::Name(atom) = &target
                                && let Some((clause, _, _)) = atom.index().clause_variable()
                                && !allowed.contains(&clause)
                            {
                                escaped_atoms.push((r.clone(), atom.clone()));
                                continue;
                            }
                            if !includes(&state.set, &target) {
                                insert(&mut state.set, target);
                                changed = true;
                            }
                            // 節の遅延による登録順にかかわらず、同じソースで最初の
                            // 操作を指す。由来だけの更新も上の行へ伝播する。
                            let origin = origins.get(&elem).copied().unwrap_or(r.span);
                            if state.origins.get(&elem).is_none_or(|previous| {
                                previous.file == origin.file && origin.start < previous.start
                            }) {
                                state.origins.insert(elem, origin);
                                changed = true;
                            }
                        }
                    }
                }
            }
            for (reason, atom) in escaped_atoms {
                let Some((clause, position, _)) = atom.index().clause_variable() else {
                    continue;
                };
                if self.failure_reported.insert((reason.span, DiagCode::E0401)) {
                    self.escaped = Some(Escape::Range {
                        clause,
                        index: position,
                    });
                    let expected = atom_function_type(&widen_clause_atom(&atom));
                    let found = atom_function_type(&atom);
                    self.failure(ctx, DiagCode::E0401, &expected, &found, &reason);
                }
            }
            if !changed {
                break;
            }
            // equal は型・契約名・行を同時に結ぶ。依存を取りこぼして診断を
            // 早く確定しないよう、次の巡も全番号を登録順に一度ずつ処理する。
            // 巡の途中で加わった制約はここから Fail の処理へ参加する。
            pending.clear();
            pending.extend(0..self.effects.len());
        }
    }
    fn solve_effects(&mut self, ctx: &mut Body<'_, '_>) {
        self.propagate_effects(ctx);
        for (effect, span) in self.no_fail.clone() {
            let actual = self.finalize_effect(&effect);
            if !actual.failures.is_empty()
                || actual.vars.iter().any(|v| !ctx.scheme.no_fail.contains(v))
            {
                ctx.diagnostic(
                    DiagBuilder::new(DiagCode::E0515)
                        .primary(span)
                        .help("signature")
                        .build(),
                );
            }
        }
        let mut reported = BTreeSet::new();
        self.effect_index.clear();
        let items = std::mem::take(&mut self.effects);
        if let Some(kept) = &mut self.kept_effects {
            kept.extend(items.iter().cloned());
        }
        for (sub, sup, r, pair, relation) in items {
            if pair.as_ref().is_some_and(|(a, b)| {
                matches!(self.zonk(a), ITy::Error) || matches!(self.zonk(b), ITy::Error)
            }) {
                continue;
            }
            if sup.var.is_some() {
                continue;
            }
            // 節の本体の効果が流入先の固定の効果に覆われるかも、今閉じる節が束縛した
            // 範囲変数だけを Top が覆う境界の比較で見る。`widen` に項目の無い比較
            // （ハンドラの節の外への流れでない比較）は通常の被覆のままである
            // （設計書 01-06「Typing effect declarations and handlers (first release)」）。
            for elem in elements(&self.finalize_effect(&sub)) {
                let closing = sub
                    .var
                    .and_then(|source| usize::try_from(source.0).ok())
                    .and_then(|index| self.widen.get(index))
                    .and_then(|clauses| clauses.as_ref());
                if effect_accepts(relation, &sup.fixed, &elem, closing.map(Vec::as_slice)) {
                    continue;
                }
                let origin = sub
                    .var
                    .and_then(|v| usize::try_from(v.0).ok().and_then(|i| self.effs.get(i)))
                    .and_then(|s| s.origins.get(&elem))
                    .copied()
                    .unwrap_or(r.span);
                let same_named = match &elem {
                    Elem::Name(atom) if relation == EffectRelation::Cover => sup
                        .fixed
                        .names
                        .iter()
                        .filter(|candidate| match (atom, *candidate) {
                            (EffectName::Builtin(a, _), EffectName::Builtin(b, _)) => a == b,
                            (EffectName::User(a, _), EffectName::User(b, _)) => a == b,
                            _ => false,
                        })
                        .collect::<Vec<_>>(),
                    Elem::Name(_) | Elem::Var(_) => Vec::new(),
                };
                if let Elem::Name(atom) = &elem
                    && !same_named.is_empty()
                {
                    if pair.is_none()
                        || reported.insert((r.span.file.0, r.span.start.0, r.span.end.0))
                    {
                        // Top は由来を認定しない。閉じた原子では和の被覆を判定せず、
                        // 同名の閉じた上限が複数あることを理由に示す（設計書 01-07「Closed scope arguments」）。
                        let (reason, note, help) = if atom.index()
                            == &crate::types::builtin::RangeIndex::TOP
                        {
                            let help = match atom {
                                EffectName::Builtin(BuiltinEffectId::HTTP_CONNECT, _) => {
                                    "top_endpoint"
                                }
                                EffectName::Builtin(BuiltinEffectId::FILE_WRITE, _) => "top_write",
                                EffectName::Builtin(..) | EffectName::User(..) => "top",
                            };
                            (ScopeReason::UnknownSource, "unknown", help)
                        } else if atom.index().range().is_some()
                            && same_named
                                .iter()
                                .filter(|candidate| {
                                    candidate.index().range().is_some_and(|range| {
                                        range != &crate::types::scope::expr::RangeExpr::TOP
                                    })
                                })
                                .count()
                                >= 2
                        {
                            (ScopeReason::AtomicCoverOnly, "atomic", "scopes")
                        } else {
                            (ScopeReason::NotCovered, "uncovered", "scopes")
                        };
                        // 絶対形の範囲が、起点付きか secrets の同名の上限に覆われない形は、
                        // 同じ起点で At を使えば上限の起点を保てる。符号は変えず案内だけを足す
                        // （設計書 03-06「Scope」）。
                        let at_help = matches!(
                            atom.index().range(),
                            Some(crate::types::scope::expr::RangeExpr::Absolute(_))
                        ) && same_named.iter().any(|candidate| {
                            matches!(
                                candidate.index().range(),
                                Some(
                                    crate::types::scope::expr::RangeExpr::Based(..)
                                        | crate::types::scope::expr::RangeExpr::Secrets
                                )
                            )
                        });
                        let name = super::effects::effect_name(ctx, atom, Some(ctx.module));
                        let mut declared_spans = Vec::new();
                        if r.kind == ReasonKind::FnUses
                            && let Some(effective) = ctx
                                .owner
                                .and_then(|owner| ctx.decls.binding(owner))
                                .and_then(|binding| ctx.decls.out.effective_effects.get(binding))
                        {
                            for origin in &effective.origins {
                                if origin
                                    .effects
                                    .names
                                    .iter()
                                    .any(|name| same_named.contains(&name))
                                    && !declared_spans.contains(&origin.span)
                                {
                                    declared_spans.push(origin.span);
                                }
                            }
                        }
                        if declared_spans.is_empty() {
                            declared_spans.push(r.related.unwrap_or(r.span));
                        }
                        // 範囲だけを機械の読み手へ渡す。同じ名前の原子なので名前は要らない。
                        let range = |n: &EffectName| {
                            super::text::diagnostic_scope_range(n.index(), || {
                                ctx.diagnostic_scope_variable(n.index())
                            })
                        };
                        let required = same_named.iter().copied().map(range).collect();
                        let known = vec![range(atom)];
                        let expected = same_named
                            .into_iter()
                            .map(|n| super::effects::effect_name(ctx, n, Some(ctx.module)))
                            .collect::<Vec<_>>()
                            .join(", ");
                        let mut builder = DiagBuilder::new(DiagCode::E0519)
                            .arg("effect", &name)
                            .arg("expected", &expected)
                            .arg("atom", &name)
                            .primary(origin)
                            .note(note);
                        // 関数型の効果の行の中の被覆なら、篩の判定の拒否の位置の注記
                        // （E0474 の `position`）と同じ語で位置を示す（設計書 02-10「Diagnostic codes」）。
                        if pair.is_some() {
                            builder = builder.note("effect_row");
                        }
                        builder = builder.note("uncovered_atom").help(help);
                        if at_help {
                            builder = builder.help("at");
                        }
                        for span in declared_spans {
                            builder = builder.secondary(span, "declared");
                        }
                        let mut diagnostic = builder.build();
                        diagnostic.data = Some(Box::new(DiagData::Scope(ScopeData {
                            role: ScopeRole::Effect,
                            reason,
                            definition: None,
                            surface_preorder: None,
                            required: Some(required),
                            known: Some(known),
                            uncovered_atom: Some(name),
                            source: Some(ScopeSource::EffectFlow),
                            budget: Vec::new(),
                        })));
                        ctx.diagnostic(diagnostic);
                    }
                    if pair.is_some() {
                        break;
                    }
                    continue;
                }
                if let Some((a, b)) = &pair {
                    if reported.insert((r.span.file.0, r.span.start.0, r.span.end.0)) {
                        self.render_failure(
                            ctx,
                            if r.kind == ReasonKind::FailureType {
                                DiagCode::E0514
                            } else {
                                DiagCode::E0401
                            },
                            (b, a),
                            &r,
                            None,
                            true,
                        );
                    }
                    break;
                }
                let mut set = EffectSet::empty();
                insert(&mut set, elem.clone());
                let shown = self.show(
                    ctx,
                    &ITy::Fn(Box::new(IFnTy {
                        contract: IContract::Known(Vec::new()),
                        params: vec![],
                        ret: super::context::lift(&super::decls::unit()),
                        effect: fixed(set),
                    })),
                );
                let name = if let Elem::Name(name @ EffectName::Builtin(b, _)) = &elem
                    && b.def()
                        .is_some_and(|d| d.module.last().copied() == Some(d.name))
                {
                    super::effects::effect_name(ctx, name, Some(ctx.module))
                } else {
                    shown
                        .split_once(" uses ")
                        .map_or("_", |(_, s)| s)
                        .to_owned()
                };
                let d = missing_effect(ctx, &r, &name, origin);
                ctx.diagnostic(d);
            }
        }
    }
}

fn missing_effect(ctx: &mut Body<'_, '_>, r: &Reason, name: &str, origin: Span) -> Diagnostic {
    let d = match r.kind {
        ReasonKind::LazyBody => super::effects::effect_failure(ctx, r, name, origin),
        ReasonKind::DieMessage => {
            let mut d = DiagBuilder::new(DiagCode::E0511)
                .arg("effect", name)
                .primary(origin)
                .help("pure");
            if let Some(span) = r.related {
                d = d.secondary(span, "message");
            }
            d.build()
        }
        ReasonKind::MatchGuard => super::pattern_ext::effect_failure(ctx, r, name, origin),
        ReasonKind::CallArg { .. }
        | ReasonKind::ScopeResult
        | ReasonKind::Call
        | ReasonKind::IfCondition
        | ReasonKind::IfBranches
        | ReasonKind::IfNoElse
        | ReasonKind::MatchArms
        | ReasonKind::Pattern
        | ReasonKind::Alternatives
        | ReasonKind::ListElement
        | ReasonKind::ListSpread
        | ReasonKind::BindAnnotation
        | ReasonKind::LambdaReturn
        | ReasonKind::LambdaUses
        | ReasonKind::Return
        | ReasonKind::FnBody
        | ReasonKind::FnUses
        | ReasonKind::ExprStmt
        | ReasonKind::Operands { .. }
        | ReasonKind::Logic { .. }
        | ReasonKind::Operator { .. }
        | ReasonKind::Interp
        | ReasonKind::InterpFormat
        | ReasonKind::CallEffect
        | ReasonKind::BuiltinParam { .. }
        | ReasonKind::ParamBound { .. }
        | ReasonKind::RecordField { .. }
        | ReasonKind::RecordBase
        | ReasonKind::ClassUse { .. }
        | ReasonKind::ImplSuper { .. }
        | ReasonKind::Try
        | ReasonKind::WithResource
        | ReasonKind::WithState
        | ReasonKind::HandleBody
        | ReasonKind::HandleClause
        | ReasonKind::Resume
        | ReasonKind::FailureType
        | ReasonKind::ConstValue => super::context::effect_diagnostic(
            if r.kind == ReasonKind::LambdaUses {
                DiagCode::E0502
            } else {
                DiagCode::E0501
            },
            r,
            name,
            origin,
        ),
    };
    let mut d = d;
    // 同じ Exit でも通常の呼び出しの案内は保ち、処置の発生位置だけを補う
    // （設計書 01-09「Termination action on failure」）。
    if d.code == Some(DiagCode::E0501)
                    && ctx.try_kinds.iter().any(|(_, (_, action))| {
                        matches!(action, TryConstraintAction::Die { span, .. } if *span == origin)
                    })
                {
                    add_die_effect_help(ctx, origin.file, &mut d);
                }

    d
}

#[cold]
fn add_die_effect_help(ctx: &Body<'_, '_>, file: crate::base::FileId, diagnostic: &mut Diagnostic) {
    let imported = ctx
        .decls
        .asts
        .iter()
        .find(|ast| ast.file == file)
        .and_then(|ast| {
            ast.imports.iter().find(|import| {
                import.path.iter().map(|n| n.text.as_str()).eq([
                    "Benitoite",
                    "Unofficial",
                    "IO",
                    "Process",
                ])
            })
        });
    let help = if imported.is_some() {
        DiagBuilder::new(DiagCode::E0501).help("die_uses")
    } else {
        DiagBuilder::new(DiagCode::E0501).help("die_import")
    };
    diagnostic.helps = help.build().helps;
}

pub(super) fn has_error(t: &ITy) -> bool {
    match t {
        ITy::Error => true,
        ITy::Con(_, a, _) | ITy::App(_, a) => a.iter().any(has_error),
        ITy::Fn(f) => {
            f.params.iter().any(has_error)
                || has_error(&f.ret)
                || f.effect.failures.iter().any(has_error)
        }
        // 誤りの型は基にだけ現れる。篩の述語は値の義務が保つ。
        ITy::Refined(r) => has_error(&r.base),
        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } => false,
    }
}
/// 合流の出どころの範囲の位置を集める間の状態（`Solver::unify_join_cores`）。
struct JoinAlignment<'a> {
    /// 範囲の既定値を決める対象の範囲の変数。
    pending: &'a BTreeSet<u32>,
    /// 合流の葉（`Solver::join_leaves`）。
    leaves: BTreeMap<u32, Vec<ITy>>,
    /// 残りの辿る型の数。
    budget: usize,
}

/// 合流の葉の根からの位置ごとの、既定値の対象の範囲の変数と、引数の無い構成子の型。
type JoinPositions = BTreeMap<Vec<JoinStep>, (Vec<TyVar>, Vec<ITy>)>;

/// 合流の葉の根からの位置の一歩（`Solver::collect_join_positions`）。同じ構成子・
/// 頭・引数の数の同じ子の番号を辿った位置だけを同じ位置とする。
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum JoinStep {
    /// 構成子と範囲の添字と引数の数と子の番号。
    Con(TyCon, crate::types::builtin::RangeIndex, usize, usize),
    /// 適用の頭（型パラメータか変数か、その番号）と引数の数と子の番号。
    App((bool, u32), usize, usize),
    /// 関数型の引数の数と引数の番号。
    Param(usize, usize),
    /// 関数型の引数の数と結果。
    Ret(usize),
    /// 篩型の基。
    Base,
}

/// 合流の出どころの範囲の位置を集めるときに辿る型の数の、`unify_join_cores` 一回あたりの上限。
/// 超えたら、その回は範囲を早めに決めず、従来の後戻りの比較に任せる（受理を広げない側に倒す）。
const JOIN_ALIGN_LIMIT: usize = 1_000_000;

/// 型が、種類 `kind` の範囲付きの型で、添字が閉じた範囲（`Top` を含む）か。
/// 範囲の変数と節の剛な範囲の変数を添字に持つ型は含めない。
fn closed_range_of_kind(ty: &ITy, kind: B) -> bool {
    matches!(ty, ITy::Con(TyCon::Builtin(id), args, ix)
        if *id == kind && args.is_empty() && ix.range().is_some())
}

/// 型変数か誤りの型を一つでも含むか。由来の記録を省いてよいかは、基の型が
/// それ自身で確定しているかで決まる。
fn contains_var_or_error(t: &ITy) -> bool {
    match t {
        ITy::Var(_) | ITy::Error => true,
        ITy::Con(_, a, _) | ITy::App(_, a) => a.iter().any(contains_var_or_error),
        ITy::Fn(f) => {
            f.params.iter().any(contains_var_or_error)
                || contains_var_or_error(&f.ret)
                || f.effect.failures.iter().any(contains_var_or_error)
        }
        ITy::Refined(r) => contains_var_or_error(&r.base),
        ITy::Param(_) | ITy::Rigid { .. } => false,
    }
}

/// 型の中に、その型の内側で束縛されない値の番号を持つ篩があるか。
/// `sanitize_value_scope` と同じ数え方で深さを辿る。`flow_pair` が、行き先の
/// 型変数へ結ぶ前に篩を消すかを決めるために使う（設計書 01-12「Refinement normal forms and
/// constraint interpretation」）。
fn sanitize_value_scope(t: &ITy, depth: u32) -> ITy {
    match t {
        ITy::Refined(r) => {
            let base = sanitize_value_scope(&r.base, depth);
            // 述語は篩の自己を一つ越えるので、番号 0 はその値自身を指す。外側の
            // 束縛を指す番号（`depth` を超える番号）を持つ篩は落とし、基の型だけを結ぶ。
            if pred_has_bound_at_or_above(&r.pred, depth.saturating_add(1)) {
                base
            } else {
                ITy::Refined(Box::new(IRefinedTy {
                    base,
                    binder: r.binder.clone(),
                    pred: crate::types::refine::SharedPred::clone(&r.pred),
                }))
            }
        }
        ITy::Fn(f) => {
            let mut params = Vec::with_capacity(f.params.len());
            for (index, param) in f.params.iter().enumerate() {
                let offset = u32::try_from(index).unwrap_or(u32::MAX);
                params.push(sanitize_value_scope(param, depth.saturating_add(offset)));
            }
            let count = u32::try_from(f.params.len()).unwrap_or(u32::MAX);
            let after = depth.saturating_add(count);
            let ret = sanitize_value_scope(&f.ret, after);
            let failures = f
                .effect
                .failures
                .iter()
                .map(|failure| sanitize_value_scope(failure, after))
                .collect();
            ITy::Fn(Box::new(IFnTy {
                contract: f.contract.clone(),
                params,
                ret,
                effect: IEffect {
                    failures,
                    fixed: f.effect.fixed.clone(),
                    var: f.effect.var,
                },
            }))
        }
        ITy::Con(con, args, index) => ITy::Con(
            *con,
            args.iter()
                .map(|arg| sanitize_value_scope(arg, depth))
                .collect(),
            index.clone(),
        ),
        ITy::App(head, args) => ITy::App(
            *head,
            args.iter()
                .map(|arg| sanitize_value_scope(arg, depth))
                .collect(),
        ),
        ITy::Var(v) => ITy::Var(*v),
        ITy::Param(i) => ITy::Param(*i),
        ITy::Rigid { clause, index } => ITy::Rigid {
            clause: *clause,
            index: *index,
        },
        ITy::Error => ITy::Error,
    }
}

/// 述語が `limit` 以上の値の番号（`Bound`）を持つか。
///
/// 篩の内側でその値自身は番号 0、そこから外へ数えた束縛が 1 以上である。
/// 値の項を明示の積み重ねで辿り、深い項の鎖で Rust の再帰を積まない
/// （設計書 02-01「Function calls and the language implementation stack」）。
fn pred_has_bound_at_or_above(pred: &Pred, limit: u32) -> bool {
    let mut preds = vec![pred];
    let mut terms = Vec::new();
    while let Some(pred) = preds.pop() {
        match pred {
            Pred::True | Pred::False => {}
            Pred::Eq(left, right)
            | Pred::Le(left, right)
            | Pred::Lt(left, right)
            | Pred::ObsEq(_, left, right) => {
                terms.push(left);
                terms.push(right);
            }
            Pred::Compare { left, right, .. } => {
                terms.push(left);
                terms.push(right);
            }
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => terms.push(value),
            Pred::And(left, right) | Pred::Or(left, right) => {
                preds.push(left);
                preds.push(right);
            }
            Pred::Not(argument) => preds.push(argument),
        }
    }
    while let Some(term) = terms.pop() {
        match term {
            Term::Var(TermVar::Bound(index)) => {
                if *index >= limit {
                    return true;
                }
            }
            Term::Var(TermVar::Local(_) | TermVar::ArgSlot { .. })
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
            Term::ListValue(items) => terms.extend(items.iter().flatten()),
            Term::MapValue { keys, values } => {
                terms.extend(keys.iter().flatten());
                terms.extend(values.iter().flatten());
            }
            Term::SetValue(items) => terms.extend(items.iter().flatten()),
            Term::App {
                arguments: items, ..
            } => terms.extend(items.iter().flatten()),
            Term::DataValue { fields, .. } => terms.extend(fields.iter().flatten()),
            Term::Field(_, inner)
            | Term::Measure(_, inner)
            | Term::Neg(inner)
            | Term::Scale(_, inner) => terms.push(inner),
            Term::Add(left, right) => {
                terms.push(left);
                terms.push(right);
            }
        }
    }
    false
}

fn elements(set: &EffectSet) -> Vec<Elem> {
    set.names
        .iter()
        .map(|e| Elem::Name(e.clone()))
        .chain(set.vars.iter().map(|v| Elem::Var(*v)))
        .collect()
}
/// 節の剛な範囲の変数を持つ原子を、同名の Top の原子にする。
fn widen_clause_atom(atom: &EffectName) -> EffectName {
    match atom {
        EffectName::Builtin(id, _) => {
            EffectName::Builtin(*id, crate::types::builtin::RangeIndex::TOP)
        }
        EffectName::User(id, _) => EffectName::User(*id, crate::types::builtin::RangeIndex::TOP),
    }
}
/// エフェクトの原子を、一つの関数型の潜在効果として組み立てる。効果の変数へ
/// 原子を入れるときの節の範囲の変数の逃げ出しを、型の食い違いとして示すためである
/// （設計書 01-06「Typing effect declarations and handlers (first release)」）。
fn atom_function_type(atom: &EffectName) -> ITy {
    let mut fixed = EffectSet::empty();
    fixed.insert_name(atom.clone());
    ITy::Fn(Box::new(IFnTy {
        contract: IContract::Known(Vec::new()),
        params: Vec::new(),
        ret: super::context::lift(&super::decls::unit()),
        effect: IEffect {
            failures: Vec::new(),
            fixed,
            var: None,
        },
    }))
}
/// 効果の原子が `set` の一原子に受け入れられるか。`Cover` の比較で `closing` が
/// `Some` なら節の境界の被覆（今閉じる節が束縛した範囲変数だけを Top が覆う）を使い、
/// `None` なら通常の被覆を使う（設計書 01-06「Effect subsumption」。Lean の
/// `ClauseCoverage.AtomCovers`）。
fn effect_accepts(
    relation: EffectRelation,
    set: &EffectSet,
    elem: &Elem,
    closing: Option<&[NodeId]>,
) -> bool {
    match (relation, elem) {
        (EffectRelation::Cover, Elem::Name(atom)) => set.names.iter().any(|n| match closing {
            Some(closing) => n.covers_at_clause_boundary(atom, closing),
            None => n.covers(atom),
        }),
        _ => includes(set, elem),
    }
}
fn includes(set: &EffectSet, e: &Elem) -> bool {
    match e {
        Elem::Name(e) => set.names.contains(e),
        Elem::Var(v) => set.vars.contains(v),
    }
}
fn insert(set: &mut EffectSet, e: Elem) {
    match e {
        Elem::Name(e) => set.insert_name(e),
        Elem::Var(v) => set.insert_var(v),
    }
}
pub(super) fn source(sources: &crate::base::SourceTable, span: Span) -> Option<&str> {
    let text = sources.get(span.file)?.text();
    let start = usize::try_from(span.start.0).ok()?;
    let end = usize::try_from(span.end.0).ok()?;
    std::str::from_utf8(text.get(start..end)?).ok()
}
fn op_text(r: &ReasonKind) -> String {
    match r {
        ReasonKind::Operator { op } | ReasonKind::Operands { op } | ReasonKind::Logic { op } => {
            super::text::operator_spelling(*op).into()
        }
        ReasonKind::BuiltinParam { name } | ReasonKind::ParamBound { name } => name.clone(),
        ReasonKind::CallArg { .. }
        | ReasonKind::ScopeResult
        | ReasonKind::Call
        | ReasonKind::IfCondition
        | ReasonKind::IfBranches
        | ReasonKind::IfNoElse
        | ReasonKind::MatchArms
        | ReasonKind::MatchGuard
        | ReasonKind::Pattern
        | ReasonKind::Alternatives
        | ReasonKind::ListElement
        | ReasonKind::ListSpread
        | ReasonKind::BindAnnotation
        | ReasonKind::LambdaReturn
        | ReasonKind::LambdaUses
        | ReasonKind::Return
        | ReasonKind::FnBody
        | ReasonKind::FnUses
        | ReasonKind::ExprStmt
        | ReasonKind::Interp
        | ReasonKind::InterpFormat
        | ReasonKind::CallEffect
        | ReasonKind::RecordField { .. }
        | ReasonKind::RecordBase
        | ReasonKind::ClassUse { .. }
        | ReasonKind::ImplSuper { .. }
        | ReasonKind::Try
        | ReasonKind::WithResource
        | ReasonKind::WithState
        | ReasonKind::DieMessage
        | ReasonKind::LazyBody
        | ReasonKind::HandleBody
        | ReasonKind::HandleClause
        | ReasonKind::Resume
        | ReasonKind::FailureType
        | ReasonKind::ConstValue => super::text::operator_spelling(OpName::Bin(BinOp::Eq)).into(),
    }
}
struct ExprStmtInfo {
    name: String,
    value: String,
}
fn reassign(ctx: &Body<'_, '_>, span: Span) -> Option<ExprStmtInfo> {
    let (lhs, rhs) = ctx.expr_stmts.get(&span)?;
    let name = source(ctx.decls.sources, *lhs)?.to_owned();
    let value = source(ctx.decls.sources, *rhs)?.to_owned();
    Some(ExprStmtInfo { name, value })
}

fn refined_norm(
    pred: &crate::types::refine::Pred,
    binder: &crate::types::refine::BinderName,
) -> Ty {
    Ty::refined(
        Ty::Con(
            TyCon::Builtin(B::UNIT),
            Vec::new(),
            crate::types::builtin::RangeIndex::TOP,
        ),
        binder.clone(),
        pred.clone(),
    )
}

/// 待たせた流れの行き先として芯を先に合わせてよい型か。型構成子（範囲は Top）と
/// 型パラメータだけでできた型に限る。関数型の効果、範囲、型構成子の変数の適用は、
/// 流れの第一相が等しさより広い関係で比べうるので除く。
fn plain_destination(ty: &ITy) -> bool {
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            ITy::Con(_, args, range) => {
                if *range != crate::types::builtin::RangeIndex::TOP {
                    return false;
                }
                pending.extend(args);
            }
            ITy::Param(_) | ITy::Rigid { .. } => {}
            ITy::Var(_) | ITy::Fn(_) | ITy::App(..) | ITy::Refined(_) | ITy::Error => {
                return false;
            }
        }
    }
    true
}
