//! data と record の変性の材料を集め、推論し、Lean の条件で検証する
//! （設計書 01-12「Well-formedness of definitions and programs with refinements」）。
//!
//! Lean の `L/VarianceSyntax.lean` の `DataVarianceDecl` に、処理系の束縛が持つ `@opaque`
//! の印を加えたものを、標準ライブラリを含む全ての data・record から作る。欄は型の表の
//! 全構成子の欄、辞書制約は宣言の型パラメータの制約、公開境界は空にする。公開境界を空に
//! するのは、`@opaque` でない data では構成子の欄が利用者に見え、欄のほかに公開の境界と
//! して集めるものが無いためである。`@opaque` の data は材料の `opaque` を読み、推論が全ての
//! 型引数を不変に固定する。
//!
//! 推論は `S/CheckVariance.lean` の `Ty.VarianceOK` と同じ極性の合成で出現を足し、
//! 非出現・`@opaque`・閉路だけの出現を不変に固定する。検証は同じファイルの `metadata` と
//! `constructor` の条件を写す。`L/StandardVariance.lean` の `Test.Property.Shrinker`・
//! `A`・`B`・`Phantom` を試験で対照にする。
use super::decls::Decls;
use super::refine_check::builtin_variances;
use crate::base::{BindingId, BindingMap};
use crate::syntax::ast::Item;
use crate::types::variance::{Polarity, Variance};
use crate::types::{Ty, TyCon};
use std::collections::BTreeMap;

/// 一つの data・record の変性の材料（Lean の `DataVarianceDecl` に構成子の欄を加えたもの）。
#[derive(Clone, PartialEq, Debug)]
pub(super) struct DataVarianceDecl {
    pub arity: usize,
    /// 全ての構成子の全ての欄の型（宣言の型パラメータを `Ty::Param` で表す）。
    pub fields: Vec<Ty>,
    /// 辞書制約を持つ型パラメータ i ごとに `Ty::Param(i)`。極性は `Both`。
    pub requirements: Vec<Ty>,
    /// 公開境界。欄が公開の境界なので常に空である。
    pub public_boundary: Vec<(Polarity, Ty)>,
    /// 宣言に `@opaque` がある。
    pub opaque: bool,
}

/// 全ての data・record（標準ライブラリの宣言を含む）の材料を集める。
///
/// 欄は型の表の全構成子、辞書制約は宣言の AST の型パラメータの制約、`@opaque` は束縛の
/// 印から読む。型の表の項目は全て data・record の宣言から作られるので、AST の宣言を
/// 辿れば全件を集められる。
pub(super) fn collect_variance_decls(d: &Decls<'_>) -> BindingMap<DataVarianceDecl> {
    let mut out = BindingMap::default();
    for ast in d.asts {
        for top in &ast.decls {
            let type_params = match &top.item {
                Item::Data(data) => &data.type_params,
                Item::Record(record) => &record.type_params,
                Item::Fn(_)
                | Item::Const(_)
                | Item::Alias(_)
                | Item::ExternalType(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::Impl(_)
                | Item::Error(_) => continue,
            };
            let Some(binding) = d.resolved.decls.get(top.item.id()).copied() else {
                continue;
            };
            let Some(adt) = d.out.adts.get(binding) else {
                continue;
            };
            let mut fields = Vec::new();
            for ctor in &adt.ctors {
                fields.extend(ctor.fields.iter().cloned());
            }
            let mut requirements = Vec::new();
            for (index, param) in type_params.iter().enumerate() {
                if param.constraints.is_empty() {
                    continue;
                }
                // 型パラメータの数はソースの大きさで抑えられる。収まらない番号を黙って
                // 落とすと、辞書制約による不変の要求を落とす側に倒れるので、収まらない
                // 番号のまま残して検証の段で処理系の不具合として止める。
                requirements.push(Ty::Param(u32::try_from(index).unwrap_or(u32::MAX)));
            }
            let opaque = d
                .resolved
                .bindings
                .get(binding)
                .is_some_and(|binding| binding.opaque);
            out.insert(
                binding,
                DataVarianceDecl {
                    arity: adt.type_params.len(),
                    fields,
                    requirements,
                    public_boundary: Vec::new(),
                    opaque,
                },
            );
        }
    }
    out
}

/// 型引数の出現の極性の格子。順序は「なし < 正・負 < 両方」で、合流は上限である。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Occurrence {
    None,
    Positive,
    Negative,
    Both,
}

impl Occurrence {
    /// 出現の極性を格子の元へ写す。
    fn of(polarity: Polarity) -> Self {
        match polarity {
            Polarity::Positive => Occurrence::Positive,
            Polarity::Negative => Occurrence::Negative,
            Polarity::Both => Occurrence::Both,
        }
    }

    /// 二つの出現を合わせる。正と負の合流は両方になる。
    fn join(self, other: Self) -> Self {
        match (self, other) {
            (Occurrence::Both, _) | (_, Occurrence::Both) => Occurrence::Both,
            (Occurrence::None, other) => other,
            (this, Occurrence::None) => this,
            (Occurrence::Positive, Occurrence::Positive) => Occurrence::Positive,
            (Occurrence::Negative, Occurrence::Negative) => Occurrence::Negative,
            (Occurrence::Positive, Occurrence::Negative)
            | (Occurrence::Negative, Occurrence::Positive) => Occurrence::Both,
        }
    }

    /// 相手の data の型引数を辿るときの変性。`None` は規則 5 の「何も足さない」を表す。
    fn variance(self) -> Option<Variance> {
        match self {
            Occurrence::None => None,
            Occurrence::Positive => Some(Variance::Covariant),
            Occurrence::Negative => Some(Variance::Contravariant),
            Occurrence::Both => Some(Variance::Invariant),
        }
    }

    /// 収束した出現を変性へ写す。規則 2 で固定した型引数は `Both` なので不変になる。
    fn to_variance(self) -> Variance {
        self.variance().unwrap_or(Variance::Invariant)
    }
}

/// 推論の途中の、一つの data・record の型引数の状態。
#[derive(Clone, Debug)]
struct VarianceState {
    /// 規則 2 で不変に固定した型引数（非出現・`@opaque`・閉路だけの出現）。
    fixed: Vec<bool>,
    /// 型引数ごとの出現の極性。
    occurrences: Vec<Occurrence>,
}

/// 全ての data・record の型引数の初期状態を作る。規則 2 の固定をここで置く。
fn initial_states(decls: &BindingMap<DataVarianceDecl>) -> BTreeMap<BindingId, VarianceState> {
    let mut states = BTreeMap::new();
    for (binding, decl) in decls.iter() {
        let mut fixed = vec![decl.opaque; decl.arity];
        if !decl.opaque {
            for (index, slot) in fixed.iter_mut().enumerate() {
                *slot = !occurs_in_fields(decl, index);
            }
        }
        let occurrences = fixed
            .iter()
            .map(|fixed| {
                if *fixed {
                    Occurrence::Both
                } else {
                    Occurrence::None
                }
            })
            .collect();
        states.insert(binding, VarianceState { fixed, occurrences });
    }
    states
}

/// 変性を推論する（設計書 02-05「Variance inference for data and records」の規則）。
///
/// 欄と辞書制約の出現を、変化が無くなるまで足し込む。相手の data の型引数がまだ
/// 「なし」なら、その出現は何も足さない（規則 5）。収束した後も「なし」のままの型引数は
/// 閉路だけを通る出現なので不変に固定し、その固定の下でもう一度足し込む。
pub(super) fn infer_data_variances(
    decls: &BindingMap<DataVarianceDecl>,
) -> BindingMap<Vec<Variance>> {
    let mut states = initial_states(decls);
    loop {
        add_until_stable(decls, &mut states);
        if !fix_cycle_only(&mut states) {
            break;
        }
    }
    let mut out = BindingMap::default();
    for (binding, state) in &states {
        out.insert(
            *binding,
            state
                .occurrences
                .iter()
                .map(|occurrence| occurrence.to_variance())
                .collect(),
        );
    }
    out
}

/// 一つの data の欄・辞書制約・公開境界の出現を、極性を合成しながら足す。
///
/// 他の data の型引数の変性は、その data の現在の出現から読む。規則 5 のとおり、
/// 相手の型引数がまだ「なし」なら、その引数の中へは辿らない（Rust の bivariant と同じ扱い）。
#[inline(never)]
fn add_occurrences(
    ty: &Ty,
    polarity: Polarity,
    states: &BTreeMap<BindingId, VarianceState>,
    own: &mut [Occurrence],
) {
    match ty {
        Ty::Param(index) => {
            let Ok(index) = usize::try_from(*index) else {
                return;
            };
            if let Some(slot) = own.get_mut(index) {
                *slot = slot.join(Occurrence::of(polarity));
            }
        }
        Ty::Con(TyCon::Adt(binding), args, _) => {
            match states.get(binding) {
                Some(state) if state.occurrences.len() == args.len() => {
                    for (arg, occurrence) in args.iter().zip(&state.occurrences) {
                        if let Some(variance) = occurrence.variance() {
                            add_occurrences(arg, polarity.compose(variance), states, own);
                        }
                    }
                }
                // 表に無い data と個数の合わない適用は、Lean の `varianceFor` と同じく
                // 全て不変として辿る。受理を広げない側に倒す。
                _ => {
                    for arg in args {
                        add_occurrences(arg, Polarity::Both, states, own);
                    }
                }
            }
        }
        Ty::Con(con @ TyCon::Builtin(_), args, _) => {
            let variances = builtin_variances(con, args.len());
            for (arg, variance) in args.iter().zip(variances) {
                add_occurrences(arg, polarity.compose(variance), states, own);
            }
        }
        Ty::Con(TyCon::External(_), args, _) => {
            for arg in args {
                add_occurrences(arg, Polarity::Both, states, own);
            }
        }
        Ty::App(_, args) => {
            for arg in args {
                add_occurrences(arg, Polarity::Both, states, own);
            }
        }
        Ty::Fn(f) => {
            for param in &f.params {
                add_occurrences(param, polarity.flip(), states, own);
            }
            add_occurrences(&f.ret, polarity, states, own);
            add_failures(&f.effects.failures, states, own);
        }
        Ty::Refined(refined) => add_occurrences(refined.base(), polarity, states, own),
        Ty::Rigid { .. } => {}
    }
}

/// 型付きの失敗は、Lean の `eff` と同じく極性を問わず両方として辿る。
fn add_failures(
    failures: &[Ty],
    states: &BTreeMap<BindingId, VarianceState>,
    own: &mut [Occurrence],
) {
    for failure in failures {
        add_occurrences(failure, Polarity::Both, states, own);
    }
}

/// 現在の状態の下で全ての出現を足し、変化が無くなるまで繰り返す。
fn add_until_stable(
    decls: &BindingMap<DataVarianceDecl>,
    states: &mut BTreeMap<BindingId, VarianceState>,
) {
    loop {
        let mut changed = false;
        // 一巡の間は状態を固定して読み、足した結果は次の一巡で読む。同じ一巡の
        // 途中の変化を読むと、反復の順に依存する。状態は単調に増えるので必ず止まる。
        let snapshot = states.clone();
        for (binding, decl) in decls.iter() {
            let Some(state) = snapshot.get(&binding) else {
                continue;
            };
            let mut fresh = vec![Occurrence::None; decl.arity];
            for field in &decl.fields {
                add_occurrences(field, Polarity::Positive, &snapshot, &mut fresh);
            }
            for requirement in &decl.requirements {
                add_occurrences(requirement, Polarity::Both, &snapshot, &mut fresh);
            }
            for (polarity, ty) in &decl.public_boundary {
                add_occurrences(ty, *polarity, &snapshot, &mut fresh);
            }
            let Some(current) = states.get_mut(&binding) else {
                continue;
            };
            for (slot, fresh) in current.occurrences.iter_mut().zip(fresh) {
                let joined = slot.join(fresh);
                changed |= joined != *slot;
                *slot = joined;
            }
            for (slot, fixed) in current.occurrences.iter_mut().zip(&state.fixed) {
                if *fixed && *slot != Occurrence::Both {
                    *slot = Occurrence::Both;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

/// 収束した後も「なし」のままの型引数を不変に固定する（規則 5 の閉路だけの出現）。
/// 固定した型引数があれば真を返す。
fn fix_cycle_only(states: &mut BTreeMap<BindingId, VarianceState>) -> bool {
    let mut changed = false;
    for state in states.values_mut() {
        for index in 0..state.occurrences.len() {
            let Some(slot) = state.occurrences.get_mut(index) else {
                continue;
            };
            if *slot != Occurrence::None {
                continue;
            }
            *slot = Occurrence::Both;
            if let Some(fixed) = state.fixed.get_mut(index) {
                *fixed = true;
            }
            changed = true;
        }
    }
    changed
}

/// 構文上の出現（Lean の `ParamOccursInFields`）が欄にあるか。
/// 入れ子の data の型引数の中も辿る。述語の中の値の変数は型引数ではないので辿らない。
fn occurs_in_fields(decl: &DataVarianceDecl, index: usize) -> bool {
    decl.fields.iter().any(|field| mentions_param(field, index))
}

fn mentions_param(ty: &Ty, index: usize) -> bool {
    match ty {
        Ty::Param(other) => usize::try_from(*other).ok() == Some(index),
        Ty::Con(_, args, _) | Ty::App(_, args) => args.iter().any(|arg| mentions_param(arg, index)),
        Ty::Fn(f) => {
            f.params.iter().any(|param| mentions_param(param, index))
                || mentions_param(&f.ret, index)
                || f.effects
                    .failures
                    .iter()
                    .any(|failure| mentions_param(failure, index))
        }
        Ty::Refined(refined) => mentions_param(refined.base(), index),
        Ty::Rigid { .. } => false,
    }
}

/// 推論した列を Lean の `CheckVariance.metadata` と `constructor` の条件で検査し直す。
///
/// 失敗は処理系の不具合である（推論の結果を黙って不変へ直さない）。最初の失敗の
/// 宣言の束縛を返す。
pub(super) fn verify_data_variances(
    decls: &BindingMap<DataVarianceDecl>,
    variances: &BindingMap<Vec<Variance>>,
) -> Result<(), BindingId> {
    for (binding, decl) in decls.iter() {
        let Some(list) = variances.get(binding) else {
            return Err(binding);
        };
        if list.len() != decl.arity {
            return Err(binding);
        }
        // metadata の `unusedParameters`: 欄に出ない型引数は不変でなければならない。
        for (index, variance) in list.iter().enumerate() {
            if !occurs_in_fields(decl, index) && *variance != Variance::Invariant {
                return Err(binding);
            }
        }
        // metadata の `requirements`（両方）と `publicBoundary`（指定の極性）。
        if !decl
            .requirements
            .iter()
            .all(|ty| variance_ok(ty, list, Polarity::Both, variances))
        {
            return Err(binding);
        }
        if !decl
            .public_boundary
            .iter()
            .all(|(polarity, ty)| variance_ok(ty, list, *polarity, variances))
        {
            return Err(binding);
        }
        // `constructor`: 全ての構成子の欄を正の位置から辿る。
        if !decl
            .fields
            .iter()
            .all(|ty| variance_ok(ty, list, Polarity::Positive, variances))
        {
            return Err(binding);
        }
    }
    Ok(())
}

/// Lean の `ty`（`S/CheckVariance.lean`）を写す。`own` は検査している宣言の変性の列で、
/// 型の中の型引数は常にその宣言の引数を指す。入れ子の data の変性だけを `variances` から読む。
#[inline(never)]
fn variance_ok(
    ty: &Ty,
    own: &[Variance],
    polarity: Polarity,
    variances: &BindingMap<Vec<Variance>>,
) -> bool {
    match ty {
        Ty::Param(index) => usize::try_from(*index)
            .ok()
            .and_then(|index| own.get(index))
            .is_some_and(|variance| variance.accepts(polarity)),
        Ty::Con(TyCon::Adt(binding), args, _) => {
            match variances
                .get(*binding)
                .filter(|list| list.len() == args.len())
            {
                Some(list) => args.iter().zip(list).all(|(arg, variance)| {
                    variance_ok(arg, own, polarity.compose(*variance), variances)
                }),
                // 変性の無い data は Lean の `varianceFor` と同じく不変として辿る。
                None => args
                    .iter()
                    .all(|arg| variance_ok(arg, own, Polarity::Both, variances)),
            }
        }
        Ty::Con(con @ TyCon::Builtin(_), args, _) => {
            let list = builtin_variances(con, args.len());
            args.iter()
                .zip(list)
                .all(|(arg, variance)| variance_ok(arg, own, polarity.compose(variance), variances))
        }
        Ty::Con(TyCon::External(_), args, _) | Ty::App(_, args) => args
            .iter()
            .all(|arg| variance_ok(arg, own, Polarity::Both, variances)),
        Ty::Fn(f) => {
            f.params
                .iter()
                .all(|param| variance_ok(param, own, polarity.flip(), variances))
                && variance_ok(&f.ret, own, polarity, variances)
                && f.effects
                    .failures
                    .iter()
                    .all(|failure| variance_ok(failure, own, Polarity::Both, variances))
        }
        Ty::Refined(refined) => variance_ok(refined.base(), own, polarity, variances),
        Ty::Rigid { .. } => true,
    }
}
