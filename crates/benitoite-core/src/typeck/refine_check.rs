//! 構造の分解と判定の接続の型（設計書 01-12「Refinement normal forms and constraint interpretation」）。
//!
//! Lean の `S/CheckInferCertificates.lean` の `leFuel` と同じ順で、型の部分型を葉へ
//! 分ける（`decompose`）。この段は分解した葉の位置の型と、葉の問い合わせの判定の接続を
//! 宣言する。組み込みの型構成子の変性の表（`builtin_variances`）もここに置く。
//!
//! `check_outcome` は Lean の `S/CheckInfer.lean` の `coerceExpr` の二つの経路
//! （値の項の経路の `E_Sub` と `E_Refine`、型の経路の `E_Sub`）を写す。`Proved` だけを
//! 受理に使い、他の結果は拒否として返し、問い合わせの失敗は処理系の不具合として返す
//! （設計書 01-12「Surface checking and acceptance with refinements」）。
use super::limits::FIELD_RELATION_BUILD_STEPS;
use super::refine_query::{site_query, value_query};
use super::{
    ConditionAttempt, ConditionQuery, ConditionRoute, ConditionWork, OutCtxEntry, RefineOutcome,
};
use crate::base::{BindingId, BindingMap, NodeId};
use crate::proof::certificate::Malformation;
use crate::proof::decide::decide;
use crate::proof::outcome::{Decision, ProofMeasures, ProofOutcome, UnknownReason};
use crate::proof::query::{LogicQuery, QueryError, StepLimit};
use crate::proof::steps::StepUsage;
use crate::types::builtin::{BuiltinTypeId, RangeIndex};
use crate::types::refine::{FieldRef, Pred, Sort, SortError};
use crate::types::variance::Variance;
use crate::types::{AdtTable, EffectSet, FnTy, Ty, TyCon};
use std::collections::HashSet;

/// 欄を取り出す関数の結果に付ける観測の関係（Lean の `accessorPred`）。
///
/// `fieldRelation` の二つの値は、結果（番号 0）と欄の観測（番号 1 の値の欄）である。
/// 欄の宣言の篩と record 全体の篩は足さない（設計書 02-05「Generating refinement obligations」）。
pub(crate) fn accessor_predicate(
    record: BindingId,
    position: u32,
    sort: &crate::types::refine::Sort,
    constructors: &[crate::types::refine::ConName],
    measure: Option<crate::types::refine::Measure>,
) -> Option<crate::types::refine::Pred> {
    if matches!(sort, crate::types::refine::Sort::Target(_)) {
        return None;
    }
    if *sort == crate::types::refine::Sort::Data && constructors.is_empty() {
        return None;
    }
    let reference = crate::types::refine::FieldRef {
        owner: record,
        constructor: record,
        position,
        result: sort.clone(),
    };
    let left = crate::types::refine::Term::Var(crate::types::refine::TermVar::Bound(0));
    let right = crate::types::refine::Term::Field(
        reference,
        Box::new(crate::types::refine::Term::Var(
            crate::types::refine::TermVar::Bound(1),
        )),
    );
    // 宣言の関係を作るので、本体の葉の予算は使わない。作れなければ関係のない型を
    // 使い、葉の義務は別に検査する（設計書 02-05「Decision limits and steps accounting」）。
    crate::proof::steps::with_meter(
        FIELD_RELATION_BUILD_STEPS,
        crate::proof::steps::NoRecord,
        |meter| {
            crate::proof::builtin::field::field_relation(
                sort,
                constructors,
                measure,
                &left,
                &right,
                crate::proof::steps::Phase::Normalize,
                meter,
            )
        },
    )
    .0
    .ok()
}

/// 分解した葉の種類。Lean の `Ty.LeQ` の `introduce` と `refine` の二つの導入の規則に
/// 当たる。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LeafKind {
    /// 篩を持たない型から篩型への導入（Lean の `introduce`）。
    Introduce,
    /// 同じ芯の篩型どうしの含意（Lean の `refine`）。
    Refine,
}

/// 分解した葉の位置。
#[derive(Clone, PartialEq, Debug)]
pub struct SubtypeSite {
    /// 関数型の分解で文脈へ足した引数の型。外側が先。`binders[i]` の型は、その引数を
    /// 束縛する前の深さ i の文脈で読む（型の中の `Bound(o)`、`o ≧ 1` は `binders[i−o]`
    /// を指す）。最終の問い合わせの文脈では `binders[i]` の値が `Bound(n − i)` になる
    /// （n は `binders` の長さ。Lean の `Ctx.extend` と `telescopeFuel`）。
    pub binders: Vec<Ty>,
    /// 葉の種類。
    pub kind: LeafKind,
    /// 葉の値の側の型。深さ `binders.len()` の文脈で読む。
    pub from: Ty,
    /// 葉が求める篩型。深さ `binders.len()` の文脈で読む。
    pub to: Ty,
}

/// 分解が失敗した理由。Lean の `leFuel` が部分型の証明書を作れない形に対応する。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Mismatch {
    /// 型の形（構成子・引数の数）が合わない。
    Shape,
    /// 不変の位置の型が等しくない。
    Invariant,
    /// 契約名（関数型の引数の名前）が合わない。
    Names,
    /// 効果の被覆が成り立たない。
    Effect,
}

/// 分解の葉か不一致に至るまでに通った型の位置の一段。診断の注記だけが読み、判定には
/// 使わない（設計書 02-05「Diagnostic codes for refinement checking」）。
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum TypeStep {
    /// 関数型の引数。逆変であり、比べる向きが反対になる。
    Parameter { name: String },
    /// 関数型の結果。共変である。
    Result,
    /// 型引数。`container` はその時点の行き先の側の型、`index` は 0 から数える。
    /// `variance` は共変か反変である（不変の型引数は葉へ下りない）。
    TypeArgument {
        container: Ty,
        index: usize,
        variance: Variance,
    },
}

/// 分解が断った位置の比較の種類。
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum MismatchPoint {
    /// 型の形（構成子・引数の数）が合わない。
    Shape,
    /// 契約名（関数型の引数の名前）が合わない。
    Names,
    /// 不変の型引数が等しくない。`container` はその時点の行き先の側の型、`index` は
    /// 等しくない最初の型引数（0 から数える。引けなければ `None`）、`source` は
    /// 対応する元の側の部分の型である。
    Invariant {
        container: Ty,
        index: Option<usize>,
        source: Ty,
    },
    /// 関数型の効果の行が元の効果を覆わない。`missing` は覆われない元の効果である。
    Effects { missing: EffectSet },
    /// 関数型の効果の Fail の型が等しくない（Fail の型は不変）。`failure` は対応の無い
    /// 元の Fail の型である。
    Failure { failure: Ty },
    /// 範囲付きの値の型の添字を行き先が覆わない。`container` は行き先の側の型である。
    RangeIndex { container: Ty },
}

/// 分解を位置の記録とともにやり直した結果。葉ごとの位置と、断った位置を持つ。
#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct DecomposeTrace {
    /// `decompose` の葉と同じ順の、各葉の位置（外側が先）。
    pub leaf_paths: Vec<Vec<TypeStep>>,
    /// `decompose` の葉と同じ順の、各葉の依存列の引数の名前（`SubtypeSite.binders` と
    /// 同じ並びで外側が先）。葉の型の `Bound(k)`（`k ≧ 1`）は、長さ n の並びの
    /// `n − k` 番目の名前を指す。診断が依存する引数を名前で示すために使う。
    pub leaf_binders: Vec<Vec<String>>,
    /// 分解が断ったときの位置と比較の種類。
    pub mismatch: Option<(Vec<TypeStep>, MismatchPoint)>,
}

/// Lean の `leFuel`（`S/CheckInferCertificates.lean`）と同じ順で `from ≤ to` を葉へ
/// 分ける。
///
/// 順は refl（構造等号）・convert（正規化後の等号）・両側の篩・forget・introduce・
/// List と Lazy の共変・Map の値の共変（鍵は正規化後の等号）・範囲の添字の被覆
/// （scoped）・関数型の依存列（`TelLe`）・data の型引数の変性（`TypeArgsLe`）である
/// （設計書 01-12「Surface checking and acceptance with refinements」）。
///
/// data の型引数は `variances`（`typeck::variance` の推論の結果、Lean の
/// `Program.varianceFor`）の変性で分ける。表に無い data・表の長さが型引数の個数と
/// 合わない data は全て不変とする（Lean の `none` と長さの不一致の腕）。反変の位置は
/// from と to を入れ替える。
///
/// 関数型は `L/Le.lean` の `TelLe` と同じく、期待側の引数の型を文脈へ足しながら
/// 外側の引数から順に比べる。引数は逆変（期待側 ≤ 元の側）、結果は共変、効果は行き先が
/// 元を覆う。依存しない関数型で名前・引数・結果が同じなら、効果だけを比べる
/// （`Ty.LeQ.fn_effect`）。
///
/// 範囲の添字の被覆は `RangeIndex::covers`（通常の被覆）を使う。Top は節の範囲変数を
/// 覆わない（設計書 01-06「Effect subsumption」）。
pub fn decompose(
    from: &Ty,
    to: &Ty,
    variances: &BindingMap<Vec<Variance>>,
) -> Result<Vec<SubtypeSite>, Mismatch> {
    let mut decomposer = Decomposer {
        variances,
        binders: Vec::new(),
        binder_names: Vec::new(),
        leaves: Vec::new(),
        path: Vec::new(),
        trace: None,
    };
    decomposer.decompose(from, to)?;
    Ok(decomposer.leaves)
}

/// `decompose` と同じ分解を、葉と断った位置の型の位置を記録しながらやり直す。
///
/// 拒否の診断を作るときだけ呼ぶ。判定の経路は `decompose` と同じで、位置の記録の有無で
/// 葉の列と断る位置は変わらない（設計書 02-05「Diagnostic codes for refinement checking」）。
pub(crate) fn trace(from: &Ty, to: &Ty, variances: &BindingMap<Vec<Variance>>) -> DecomposeTrace {
    let mut decomposer = Decomposer {
        variances,
        binders: Vec::new(),
        binder_names: Vec::new(),
        leaves: Vec::new(),
        path: Vec::new(),
        trace: Some(DecomposeTrace::default()),
    };
    let result = decomposer.decompose(from, to);
    let mut traced = decomposer.trace.unwrap_or_default();
    // 断った分解は、位置を引けなくても不一致として残す（注記を黙って落とさない）。
    if result.is_err() && traced.mismatch.is_none() {
        traced.mismatch = Some((Vec::new(), MismatchPoint::Shape));
    }
    traced
}

/// 分解の途中の状態。`binders` は今いる関数型の依存列で、外側の引数から順に積む。
/// 葉はその時点の `binders` を写して持つ。
struct Decomposer<'a> {
    /// data の変性の表（`typeck::variance` の推論の結果。Lean の `Program.dataInfo`）。
    variances: &'a BindingMap<Vec<Variance>>,
    binders: Vec<Ty>,
    /// `binders` と同じ並びの引数の名前。`trace` が `Some` のときだけ積み、判定の経路
    /// では空のままにする。
    binder_names: Vec<String>,
    leaves: Vec<SubtypeSite>,
    /// 今いる型の位置（外側が先）。`trace` が `Some` のときだけ積む。
    path: Vec<TypeStep>,
    /// 診断のための位置の記録。判定の経路（`decompose`）では `None` で、型を写さない。
    trace: Option<DecomposeTrace>,
}

impl Decomposer<'_> {
    /// `from ≤ to` を一つの型の位置で分解し、葉を `self.leaves` へ Lean の順に足す。
    fn decompose(&mut self, from: &Ty, to: &Ty) -> Result<(), Mismatch> {
        // Lean の `leFuel` は最初に `rawTyEq`、次に `normTyEq` を試す。
        if from == to || from.norm() == to.norm() {
            return Ok(());
        }
        match (from, to) {
            // `Ty.LeQ.refine`: 基の型の分解の後に、同じ基の篩型どうしの葉を置く。
            (Ty::Refined(left), Ty::Refined(right)) => {
                self.decompose(left.base(), right.base())?;
                self.push_leaf(LeafKind::Refine, from, to);
                Ok(())
            }
            // `Ty.LeQ.forget`: 篩を落として基の型を比べる。葉は増えない。
            (Ty::Refined(left), _) => self.decompose(left.base(), to),
            // `Ty.LeQ.introduce`: 基の型を比べた後に、行き先の篩の葉を置く。
            (_, Ty::Refined(right)) => {
                self.decompose(from, right.base())?;
                self.push_leaf(LeafKind::Introduce, right.base(), to);
                Ok(())
            }
            (Ty::Con(from_con, from_args, from_ix), Ty::Con(to_con, to_args, to_ix)) => {
                self.decompose_con(from_con, from_args, from_ix, to_con, to_args, to_ix)
            }
            // Lean の `leFuel` は `.tapp` に規則を置かず、正規化後の等号（convert）だけに
            // 任せる。同じ頭で引数だけが違う形は、不変の位置の比較として断る。
            (Ty::App(from_head, from_args), Ty::App(to_head, to_args)) => {
                if from_head == to_head && from_args.len() == to_args.len() {
                    let index = first_unequal(from_args, to_args);
                    Err(self.fail(Mismatch::Invariant, || MismatchPoint::Invariant {
                        container: to.clone(),
                        index,
                        source: index
                            .and_then(|index| from_args.get(index).cloned())
                            .unwrap_or_else(|| from.clone()),
                    }))
                } else {
                    Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape))
                }
            }
            (Ty::Fn(from_fn), Ty::Fn(to_fn)) => self.decompose_fn(from_fn, to_fn),
            _ => Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape)),
        }
    }

    /// 葉を今の依存列とともに記録する。葉の型は今の深さの文脈で読んだままにする。
    /// `SubtypeSite` の番号の規約は設計書 02-05「Structural decomposition of refinement obligations」のとおりである。
    fn push_leaf(&mut self, kind: LeafKind, from: &Ty, to: &Ty) {
        if let Some(trace) = &mut self.trace {
            trace.leaf_paths.push(self.path.clone());
            trace.leaf_binders.push(self.binder_names.clone());
        }
        self.leaves.push(SubtypeSite {
            binders: self.binders.clone(),
            kind,
            from: from.clone(),
            to: to.clone(),
        });
    }

    /// 分解を断る。位置を記録しているときは、最初に断った位置と比較の種類を残す。
    #[cold]
    #[inline(never)]
    fn fail(&mut self, mismatch: Mismatch, point: impl FnOnce() -> MismatchPoint) -> Mismatch {
        if let Some(trace) = &mut self.trace
            && trace.mismatch.is_none()
        {
            trace.mismatch = Some((self.path.clone(), point()));
        }
        mismatch
    }

    /// 一段内側の型の位置で `from ≤ to` を分解する。位置を記録しているときだけ段を積む。
    fn decompose_within(
        &mut self,
        step: impl FnOnce() -> TypeStep,
        from: &Ty,
        to: &Ty,
    ) -> Result<(), Mismatch> {
        if self.trace.is_none() {
            return self.decompose(from, to);
        }
        self.path.push(step());
        let result = self.decompose(from, to);
        self.path.pop();
        result
    }

    /// `Ty::Con` どうしの分解。大きな分岐を `decompose` の再帰の本体から離す。
    #[inline(never)]
    fn decompose_con(
        &mut self,
        from_con: &TyCon,
        from_args: &[Ty],
        from_ix: &RangeIndex,
        to_con: &TyCon,
        to_args: &[Ty],
        to_ix: &RangeIndex,
    ) -> Result<(), Mismatch> {
        // 断った位置の注記に示す行き先の側の型。位置を記録するときだけ作る。
        let container = || Ty::Con(*to_con, to_args.to_vec(), to_ix.clone());
        match (from_con, to_con) {
            (TyCon::Builtin(from_id), TyCon::Builtin(to_id)) if from_id == to_id => {
                self.decompose_builtin(*from_id, from_args, from_ix, to_args, to_ix, &container)
            }
            // `Ty.LeQ.data`: 同じ data の型引数を `TypeArgsLe` の変性で分ける。
            (TyCon::Adt(from_id), TyCon::Adt(to_id)) if from_id == to_id => {
                self.decompose_data(*from_id, from_args, to_args, &container)
            }
            // 外部型の型引数は不変である。
            (TyCon::External(from_id), TyCon::External(to_id)) if from_id == to_id => {
                if from_args.len() == to_args.len() {
                    let index = first_unequal(from_args, to_args);
                    Err(self.fail(Mismatch::Invariant, || MismatchPoint::Invariant {
                        container: container(),
                        index,
                        source: index
                            .and_then(|index| from_args.get(index).cloned())
                            .unwrap_or_else(|| {
                                Ty::Con(*from_con, from_args.to_vec(), from_ix.clone())
                            }),
                    }))
                } else {
                    Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape))
                }
            }
            _ => Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape)),
        }
    }

    /// data の型引数を Lean の `TypeArgsLe` の規則で分ける。位置 `i` の変性は
    /// `data_variances`（Lean の `Program.varianceFor` が返す列）から読む。
    ///
    /// 表に無い data と、列の長さが型引数の個数と合わない data は全て不変とする
    /// （Lean の `varianceFor` の `none` の腕と `arity` の不一致の腕）。不変の位置は
    /// 正規化後の等号だけを通し、反変の位置は from と to を入れ替えて比べる
    /// （`argumentsFuel` の `contravariant` の腕）。
    #[inline(never)]
    fn decompose_data(
        &mut self,
        id: BindingId,
        from_args: &[Ty],
        to_args: &[Ty],
        container: &dyn Fn() -> Ty,
    ) -> Result<(), Mismatch> {
        // 型引数の個数が違う data は `argumentsFuel` の `.nil` の腕に落ちる。
        if from_args.len() != to_args.len() {
            return Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape));
        }
        let declared = self
            .variances
            .get(id)
            .filter(|declared| declared.len() == from_args.len());
        for index in 0..from_args.len() {
            let Some(from) = from_args.get(index) else {
                return Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape));
            };
            let Some(to) = to_args.get(index) else {
                return Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape));
            };
            let variance = declared
                .and_then(|declared| declared.get(index))
                .copied()
                .unwrap_or(Variance::Invariant);
            let step = || TypeStep::TypeArgument {
                container: container(),
                index,
                variance,
            };
            match variance {
                Variance::Covariant => self.decompose_within(step, from, to)?,
                Variance::Contravariant => self.decompose_within(step, to, from)?,
                // `TypeArgsLe.invariant_cons` は正規化後の等号だけを要求する。
                Variance::Invariant => {
                    if from.norm() != to.norm() {
                        return Err(self.fail(Mismatch::Invariant, || MismatchPoint::Invariant {
                            container: container(),
                            index: Some(index),
                            source: from.clone(),
                        }));
                    }
                }
            }
        }
        Ok(())
    }

    /// 組み込みの型構成子の `Ty::Con` どうしの分解。
    #[inline(never)]
    fn decompose_builtin(
        &mut self,
        id: BuiltinTypeId,
        from_args: &[Ty],
        from_ix: &RangeIndex,
        to_args: &[Ty],
        to_ix: &RangeIndex,
        container: &dyn Fn() -> Ty,
    ) -> Result<(), Mismatch> {
        if from_args.len() != to_args.len() {
            return Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape));
        }
        let covariant = |index| {
            move || TypeStep::TypeArgument {
                container: container(),
                index,
                variance: Variance::Covariant,
            }
        };
        let invariant = || {
            let index = first_unequal(from_args, to_args);
            MismatchPoint::Invariant {
                container: container(),
                index,
                source: index
                    .and_then(|index| from_args.get(index).cloned())
                    .unwrap_or_else(|| {
                        Ty::Con(TyCon::Builtin(id), from_args.to_vec(), from_ix.clone())
                    }),
            }
        };
        match id {
            // `Ty.LeQ.list`: 要素の位置は共変である。
            BuiltinTypeId::LIST | BuiltinTypeId::LAZY => match (from_args, to_args) {
                ([from], [to]) => self.decompose_within(covariant(0), from, to),
                _ => Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape)),
            },
            // `Ty.LeQ.map_value`: 鍵は正規化後の等号、値は共変である。鍵が違う形は
            // 不変の位置の比較として断る（Lean は `convert` も通せない）。
            BuiltinTypeId::MAP => match (from_args, to_args) {
                ([from_key, from_value], [to_key, to_value]) => {
                    if from_key.norm() != to_key.norm() {
                        return Err(self.fail(Mismatch::Invariant, invariant));
                    }
                    self.decompose_within(covariant(1), from_value, to_value)
                }
                _ => Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape)),
            },
            // Reference と Set の型引数は不変である。正規化後の等号が成り立たないので、
            // ここへ届いた同じ頭の型は受理しない。
            BuiltinTypeId::REFERENCE | BuiltinTypeId::SET => match (from_args, to_args) {
                ([_], [_]) => Err(self.fail(Mismatch::Invariant, invariant)),
                _ => Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape)),
            },
            // 範囲付きの値の型は、行き先の添字が元の添字を通常の被覆で覆うときだけ通す。
            // Top は節の範囲変数を覆わない（節の境界の被覆は使わない）。
            _ if id.value_kind().is_some() => {
                if !from_args.is_empty() || !to_args.is_empty() {
                    return Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape));
                }
                if to_ix.covers(from_ix) {
                    Ok(())
                } else {
                    Err(self.fail(Mismatch::Effect, || MismatchPoint::RangeIndex {
                        container: container(),
                    }))
                }
            }
            // 上の規則を持たない組み込みの型は、正規化後の等号だけを通す。
            _ => Err(self.fail(Mismatch::Invariant, invariant)),
        }
    }

    /// 関数型を `TelLe` と同じ順で分解する。非依存で名前・引数・結果が同じなら
    /// 効果だけを比べる（`Ty.LeQ.fn_effect`）。それ以外は依存列として、外側の引数から
    /// 逆変に比べ、期待側の引数の型を文脈へ足して後続と結果を比べる。
    #[inline(never)]
    fn decompose_fn(&mut self, from: &FnTy, to: &FnTy) -> Result<(), Mismatch> {
        if from.param_names.len() != from.params.len()
            || to.param_names.len() != to.params.len()
            || from.params.len() != to.params.len()
            || from.param_names.len() != to.param_names.len()
        {
            return Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape));
        }
        // Lean の `telescopeFuel` は引数の名前が一致しない依存列を `none` にする。
        if from.param_names != to.param_names {
            return Err(self.fail(Mismatch::Names, || MismatchPoint::Names));
        }
        // Lean の `.fn` の腕: 依存しない関数型で名前・引数・結果が同じなら、効果だけを
        // 比べればよい（`Ty.LeQ.fn_effect`）。依存する関数型は依存列の側で比べる。
        if !from.is_dependent()
            && !to.is_dependent()
            && from.params == to.params
            && from.ret == to.ret
        {
            return self.cover_effects(&from.effects, &to.effects);
        }
        let base = self.binders.len();
        let result = self.compare_telescope(from, to);
        // 途中で断っても、呼び出し側の依存列をこの関数型の前の深さへ戻す。
        self.binders.truncate(base);
        self.binder_names.truncate(base);
        result
    }

    /// 依存列を外側の引数から順に比べる。引数 i の比較は、まだ i 番目の束縛を足して
    /// いない文脈で行い、その後に期待側の引数の型を文脈へ足す（Lean の `TelLe.param`）。
    fn compare_telescope(&mut self, from: &FnTy, to: &FnTy) -> Result<(), Mismatch> {
        for index in 0..from.params.len() {
            let Some(actual) = from.params.get(index) else {
                return Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape));
            };
            let Some(expected) = to.params.get(index) else {
                return Err(self.fail(Mismatch::Shape, || MismatchPoint::Shape));
            };
            // 引数は逆変である。行き先の引数の型が元の引数の型に収まることを見る。
            let name = || TypeStep::Parameter {
                name: to.param_names.get(index).cloned().unwrap_or_default(),
            };
            self.decompose_within(name, expected, actual)?;
            // 後続の引数と結果は、期待側の引数の型を束縛した文脈で読む。
            self.binders.push(expected.clone());
            if self.trace.is_some() {
                self.binder_names
                    .push(to.param_names.get(index).cloned().unwrap_or_default());
            }
        }
        self.decompose_within(|| TypeStep::Result, &from.ret, &to.ret)?;
        self.cover_effects(&from.effects, &to.effects)
    }

    /// 効果の一原子の被覆。名前と行は行き先が元を覆い、Fail の型は不変である
    /// （Lean の `Eff.Covers` と `failSub`）。
    fn cover_effects(&mut self, from: &EffectSet, to: &EffectSet) -> Result<(), Mismatch> {
        if to.covers(from) {
            return Ok(());
        }
        // 名前と行の被覆が成り立たないときは、効果の拡大の失敗として返す。
        let names_covered = from
            .names
            .iter()
            .all(|inner| to.names.iter().any(|outer| outer.covers(inner)));
        let vars_contained = from.vars.iter().all(|var| to.vars.contains(var));
        if !names_covered || !vars_contained {
            return Err(self.fail(Mismatch::Effect, || MismatchPoint::Effects {
                missing: EffectSet {
                    failures: Vec::new(),
                    names: from
                        .names
                        .iter()
                        .filter(|inner| !to.names.iter().any(|outer| outer.covers(inner)))
                        .cloned()
                        .collect(),
                    vars: from
                        .vars
                        .iter()
                        .filter(|var| !to.vars.contains(var))
                        .copied()
                        .collect(),
                },
            }));
        }
        // Fail の型は不変である。Lean の `failSub` と同じく正規化後の等号で対応を探す。
        let failures_covered = from.failures.iter().all(|inner| {
            let normalized = inner.norm();
            to.failures.iter().any(|outer| outer.norm() == normalized)
        });
        if failures_covered {
            return Ok(());
        }
        // 行き先の Fail が元より少ない形は、効果の縮小（被覆の失敗）である。
        // 同じ個数以上あるのに正規化後の等号で対応しない形は、不変の位置の型の
        // 不一致として返す（`Mismatch::Invariant`）。
        let uncovered = || {
            from.failures
                .iter()
                .find(|inner| {
                    let normalized = inner.norm();
                    !to.failures.iter().any(|outer| outer.norm() == normalized)
                })
                .cloned()
        };
        if to.failures.len() < from.failures.len() {
            Err(self.fail(Mismatch::Effect, || MismatchPoint::Effects {
                missing: EffectSet {
                    failures: uncovered().into_iter().collect(),
                    names: Vec::new(),
                    vars: Vec::new(),
                },
            }))
        } else {
            Err(self.fail(Mismatch::Invariant, || match uncovered() {
                Some(failure) => MismatchPoint::Failure { failure },
                None => MismatchPoint::Shape,
            }))
        }
    }
}

/// 正規化後の等号が成り立たない最初の型引数の位置（不一致の注記が示す）。
fn first_unequal(from: &[Ty], to: &[Ty]) -> Option<usize> {
    from.iter()
        .zip(to)
        .position(|(from, to)| from.norm() != to.norm())
}

/// 組み込みの型構成子の型引数の変性（設計書 02-05「Structural decomposition of refinement obligations」）。`BuiltinTypeId` は列挙型でなく
/// `u16` の newtype なので、共変の位置を持つ構成子だけを名指しし、既定の腕を不変に
/// する。全ての定数を列挙する試験で網羅を確かめる。
///
/// List と Lazy の要素、Map の値は共変である。Map の鍵、Reference、Set、辞書、Fail、
/// 継続、外部型、表に無い構成子は不変である。Option・Result・Pair は標準の data なので、
/// この表ではなく、data の変性の推論（`data_variances`）が変性を決める。
pub fn builtin_variances(con: &TyCon, arity: usize) -> Vec<Variance> {
    let mut variances = vec![Variance::Invariant; arity];
    match con {
        // 引数の個数が構成子の表と合わない形は、既定の不変のままにする。
        TyCon::Builtin(BuiltinTypeId::LIST | BuiltinTypeId::LAZY) if arity == 1 => {
            if let Some(slot) = variances.first_mut() {
                *slot = Variance::Covariant;
            }
        }
        TyCon::Builtin(BuiltinTypeId::MAP) if arity == 2 => {
            if let Some(slot) = variances.get_mut(1) {
                *slot = Variance::Covariant;
            }
        }
        // data と外部型の変性は推論の表が持ち、この表は既定の不変を返す。
        TyCon::Builtin(_) | TyCon::Adt(_) | TyCon::External(_) => {}
    }
    variances
}

/// 元の問い合わせに現れる射影の宣言を、本体の型検査が使う表から確かめる。
fn prepare_projection(query: &mut LogicQuery, adts: &AdtTable) {
    query.check_integer_projection_declarations(|reference, count| {
        integer_projection_field(adts, reference, count)
    });
}

fn integer_projection_field(adts: &AdtTable, reference: &FieldRef, count: usize) -> bool {
    let Some(owner) = adts.adts.get(reference.owner) else {
        return false;
    };
    let Some(constructor) = owner
        .ctors
        .iter()
        .find(|ctor| ctor.binding == reference.constructor)
    else {
        return false;
    };
    let Ok(position) = usize::try_from(reference.position) else {
        return false;
    };
    if constructor.fields.len() != count {
        return false;
    }
    let Some(mut field) = constructor.fields.get(position) else {
        return false;
    };
    while let Ty::Refined(refined) = field {
        if refined.pred().has_free_value() {
            return false;
        }
        field = refined.base();
    }
    // Lean の inferFieldHint は選んだ欄の型変数に整数の代表型を当てる。
    if let Ty::Param(index) = field {
        usize::try_from(*index).is_ok_and(|index| index < owner.type_params.len())
    } else {
        super::decls::sort_of_ty(field) == Some(Sort::Integer)
    }
}

fn decide_leaf(
    mut query: LogicQuery,
    adts: Option<&AdtTable>,
    limit: StepLimit,
) -> Result<ProofOutcome, QueryError> {
    if let Some(adts) = adts {
        prepare_projection(&mut query, adts);
    }
    decide(&query, limit)
}

/// 事実を渡すかを決める照会（義務の記録に加えない照会）を判定し、`Proved` かを返す。
/// 検査器の推論が外の証明書の無いときに使う自前の探索（Lean の `CheckPropositional.automatic`）を
/// 先に試し、示せなければ照会の判定（Lean が書き出す照会への答え）に移る。推論の照会
/// （`logicProofAt`）の成否と手数を Lean と同じにする。
pub(super) fn inference_query_proved(query: LogicQuery, adts: &AdtTable, limit: StepLimit) -> bool {
    if let crate::proof::propositional::AutomaticOutcome::Proved { .. } =
        crate::proof::propositional::automatic(&query, limit.value)
    {
        return true;
    }
    let result = decide_leaf(query, Some(adts), limit);
    result.is_ok_and(|outcome| {
        matches!(
            outcome.decision,
            crate::proof::outcome::Decision::Proved { .. }
        )
    })
}

/// 一つの義務の判定。
#[derive(Clone, PartialEq, Debug)]
pub enum RefineVerdict {
    /// その義務の全ての葉が `Proved`。
    Accepted { usage: Vec<StepUsage> },
    /// 構造の分解が失敗した。既存の型の誤りの符号にし、同じ位置に型の流れの
    /// 検査が既に誤りを出していれば重ねない。
    Mismatch(Mismatch),
    /// 葉 `site` の判定が `Proved` でない。値の項の経路の頂上の述語の葉は
    /// `u32::MAX` を位置に使う。
    NotProved { site: u32, outcome: ProofOutcome },
    /// 問い合わせを作れない、又は判定の入口が問い合わせを断った。
    QueryFailed(QueryError),
}

/// 一つの義務の判定と、その義務の番号。
#[derive(Clone, PartialEq, Debug)]
pub struct RefineResult {
    /// `refine_obligations` の中の番号。
    pub obligation: u32,
    /// 判定。
    pub verdict: RefineVerdict,
}

/// 判定した葉の問い合わせ一つの結果の分類（検査報告の `proofSteps.conditions` の欄）。
///
/// 打ち切り（`Unknown`）を `Proved` に数えないよう、判定の結果から一対一に決める。
/// `Rejected`（処理系の不具合）は分類を持たない。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LeafClass {
    /// 検査器が受理した証明書。
    Proved,
    /// 反例を実現した。
    Refuted,
    /// 候補を実現できなかった。
    Unproved,
    /// steps の上限を使い切った。
    StepsExceeded,
    /// 固定幅の係数の表現の外に出た。
    Representation,
}

/// 判定した葉の問い合わせ一つの会計。
/// `TypeckOutput::refine_leaves` には義務の判定に使った経路の葉だけを残す
/// （設計書 02-05「Decision limits and steps accounting」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LeafRecord {
    /// 葉を持つ義務の `refine_obligations` の中の番号。
    pub obligation: u32,
    /// 結果の分類。
    pub class: LeafClass,
    /// 計上器の使用数と、計上器に渡した上限。
    pub usage: StepUsage,
    /// 判定に使った上限と出どころ。
    pub limit: StepLimit,
    /// 量ごとの数。
    pub measures: ProofMeasures,
}

impl LeafRecord {
    /// 判定の結果から記録を作る。番号は義務を記録するときに入れる。
    fn from_outcome(outcome: &ProofOutcome) -> Result<Self, Malformation> {
        let class = match &outcome.decision {
            Decision::Proved { .. } => LeafClass::Proved,
            Decision::Refuted(_) => LeafClass::Refuted,
            Decision::Unproved(_) => LeafClass::Unproved,
            Decision::Unknown(UnknownReason::StepsExhausted) => LeafClass::StepsExceeded,
            Decision::Unknown(UnknownReason::CoefficientRepresentation) => {
                LeafClass::Representation
            }
            Decision::Rejected(reason) => return Err(*reason),
        };
        Ok(Self {
            obligation: 0,
            class,
            usage: outcome.usage,
            limit: outcome.limit,
            measures: outcome.measures,
        })
    }
}

#[cfg(test)]
thread_local! {
    static REJECT_CANDIDATE_QUERY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 次の候補の照会の葉を独立検査の拒否として扱う（試験だけ）。
#[cfg(test)]
pub(crate) fn reject_next_candidate_query_for_test() {
    REJECT_CANDIDATE_QUERY.with(|flag| flag.set(true));
}

/// 選択とは別に、同じ義務で行った全ての問い合わせを数える。
pub(super) struct ConditionRecorder {
    work: Result<ConditionWork, WorkFailure>,
    /// 次の試行の文脈から数えた、開発用の計測の欄（根でない事実と照合する値のスロット）。
    branch_facts: u32,
    matched_slots: u32,
    candidate_query: bool,
}

#[derive(Debug)]
pub(super) enum WorkFailure {
    Overflow,
    Rejected(Malformation),
}

impl ConditionRecorder {
    pub(super) fn new(record_attempts: bool, candidate_query: bool) -> Self {
        Self {
            work: Ok(ConditionWork {
                obligation: 0,
                total_used: 0,
                queries: 0,
                attempts: record_attempts.then(Vec::new),
                candidate_binding: None,
                candidate_location: None,
            }),
            branch_facts: 0,
            matched_slots: 0,
            candidate_query,
        }
    }

    /// 次に記録する試行について、開発用の計測の欄を数える。根でない事実は
    /// 試行の文脈（絞った後）から、照合する値のスロットは義務の記録する
    /// 文脈（全節）から数える。スロットは絞りで落ちても、その腕の仮の事実の
    /// 節が残って使用数に影響するためである。試行を記録しないときは数えない
    /// （判定の費用を増やさない）。
    pub(super) fn begin_attempt(
        &mut self,
        outcome: &RefineOutcome,
        recorded_ctx: &[OutCtxEntry],
        match_slot_calls: &HashSet<NodeId>,
    ) {
        self.branch_facts = 0;
        self.matched_slots = 0;
        if !matches!(&self.work, Ok(work) if work.attempts.is_some()) {
            return;
        }
        for entry in &outcome.ctx {
            if let OutCtxEntry::Fact { pred, .. } = entry
                && *pred != Pred::True
            {
                self.branch_facts = self.branch_facts.saturating_add(1);
            }
        }
        for entry in recorded_ctx {
            if let OutCtxEntry::Arg { call, .. } = entry
                && match_slot_calls.contains(call)
            {
                self.matched_slots = self.matched_slots.saturating_add(1);
            }
        }
    }

    fn record(
        &mut self,
        attempt: ConditionAttempt,
        route: ConditionRoute,
        record: Result<LeafRecord, Malformation>,
    ) {
        #[cfg(test)]
        let record =
            if self.candidate_query && REJECT_CANDIDATE_QUERY.with(|flag| flag.replace(false)) {
                Err(Malformation::MissingRoot)
            } else {
                record
            };
        // 記録の不具合で別経路や再試行の選び方を変えず、最初の不具合を本体の診断へ渡す。
        let (branch_facts, matched_slots) = (self.branch_facts, self.matched_slots);
        if let Ok(work) = &mut self.work
            && let Err(error) = add_condition_query(
                work,
                attempt,
                route,
                record,
                branch_facts,
                matched_slots,
                self.candidate_query,
            )
        {
            self.work = Err(error);
        }
    }

    pub(super) fn record_outcome(
        &mut self,
        attempt: ConditionAttempt,
        route: ConditionRoute,
        result: &ProofOutcome,
    ) {
        self.record(attempt, route, LeafRecord::from_outcome(result));
    }

    /// いままでに記録した照会の手数の合計。試した経路の両方を含む。
    pub(super) fn total_used(&self) -> u64 {
        match &self.work {
            Ok(work) => work.total_used,
            Err(_) => 0,
        }
    }

    pub(super) fn finish(self, obligation: u32) -> Result<ConditionWork, WorkFailure> {
        self.work.map(|mut work| {
            work.obligation = obligation;
            if let Some(attempts) = &mut work.attempts {
                for query in attempts {
                    query.leaf.obligation = obligation;
                }
            }
            work
        })
    }
}

fn add_condition_query(
    work: &mut ConditionWork,
    attempt: ConditionAttempt,
    route: ConditionRoute,
    record: Result<LeafRecord, Malformation>,
    branch_facts: u32,
    matched_slots: u32,
    candidate_query: bool,
) -> Result<(), WorkFailure> {
    let leaf = record.map_err(WorkFailure::Rejected)?;
    // 別々の上限で実行した手数を足すため、一回の上限では切り詰めない
    // （設計書 02-05「Decision limits and steps accounting」）。
    work.total_used = work
        .total_used
        .checked_add(leaf.usage.used)
        .ok_or(WorkFailure::Overflow)?;
    work.queries = work.queries.checked_add(1).ok_or(WorkFailure::Overflow)?;
    if let Some(attempts) = &mut work.attempts {
        attempts.push(ConditionQuery {
            attempt,
            route,
            leaf,
            branch_facts,
            matched_slots,
            candidate_query,
        });
    }
    Ok(())
}

/// 一つの義務を判定する。次の二つの経路のどちらかで全ての葉が `Proved` なら受理する。
///
/// (1) 値の項の経路（Lean の `coerceExpr` の `E_Sub` と `E_Refine`）: `outcome.value` が
///     `Some` で行き先の頂上が篩型 `{b | q}` のとき、`decompose(from, b)` の全ての葉と
///     `value_query` の葉。
/// (2) 型の経路: `decompose(from, to)` の全ての葉。
///
/// 葉は `decompose` の順に判定し、最初の `Proved` でない葉で止める。steps の上限は
/// 葉ごとに与える（設計書 02-05「Decision limits and steps accounting」）。
/// 経路 (1) を先に試し、`Proved` でなければ (2) を試す。
/// どちらも駄目なら (2) の最初の `Proved` でない葉を返す（(2) が分解で失敗すれば
/// (1) の結果を返す）。
///
/// 問い合わせの失敗（処理系の不具合）は、他の経路の拒否に隠さずに返す。値の項の経路の
/// `NotProved` と型の経路の `QueryFailed` が同時に起きたとき、拒否の E0474 に
/// 処理系の不具合を写さないためである。
///
/// `variances` は `TypeckOutput::data_variances` をそのまま渡す。data の型引数の
/// 変性はこの表だけが決める。
pub fn check_outcome(
    outcome: &RefineOutcome,
    variances: &BindingMap<Vec<crate::types::variance::Variance>>,
    limit: StepLimit,
) -> RefineVerdict {
    check_outcome_inner(outcome, variances, None, limit, |_, _| {}).0
}

pub(super) fn check_outcome_with_declarations(
    outcome: &RefineOutcome,
    variances: &BindingMap<Vec<Variance>>,
    adts: &AdtTable,
    limit: StepLimit,
) -> RefineVerdict {
    check_outcome_inner(outcome, variances, Some(adts), limit, |_, _| {}).0
}

/// `check_outcome_with_declarations` と同じ判定に、判定に使った経路の葉の会計を添える。
///
/// 葉の会計は、`combine_routes` が選んだ経路の、判定した葉（最初の `Proved` でない葉まで）
/// の記録である。もう一方の経路の葉は、受理・拒否を決めた葉の件数に混ぜず、別の会計にだけ
/// 加える（設計書 02-05「Decision limits and steps accounting」）。
pub(super) fn check_outcome_recorded(
    outcome: &RefineOutcome,
    variances: &BindingMap<Vec<Variance>>,
    adts: &AdtTable,
    limit: StepLimit,
    attempt: ConditionAttempt,
    recorder: &mut ConditionRecorder,
) -> (RefineVerdict, Vec<LeafRecord>) {
    let (verdict, records, _) =
        check_outcome_routed(outcome, variances, adts, limit, attempt, recorder);
    (verdict, records)
}

/// `check_outcome_recorded` と同じ判定に、判定に使った経路（`combine_routes` が選んだ経路）を添える。
/// コードの探索の検査が、証明できた義務の事実をその経路と揃えて引き直すために使う。
pub(super) fn check_outcome_routed(
    outcome: &RefineOutcome,
    variances: &BindingMap<Vec<Variance>>,
    adts: &AdtTable,
    limit: StepLimit,
    attempt: ConditionAttempt,
    recorder: &mut ConditionRecorder,
) -> (RefineVerdict, Vec<LeafRecord>, ConditionRoute) {
    check_outcome_inner(outcome, variances, Some(adts), limit, |route, record| {
        recorder.record(attempt, route, record);
    })
}

fn check_outcome_inner(
    outcome: &RefineOutcome,
    variances: &BindingMap<Vec<Variance>>,
    adts: Option<&AdtTable>,
    limit: StepLimit,
    mut observe: impl FnMut(ConditionRoute, Result<LeafRecord, Malformation>),
) -> (RefineVerdict, Vec<LeafRecord>, ConditionRoute) {
    let mut value_records = Vec::new();
    let value_verdict = value_route(
        outcome,
        variances,
        adts,
        limit,
        &mut value_records,
        |record| {
            observe(ConditionRoute::Value, record);
        },
    );
    if let Some(verdict @ RefineVerdict::Accepted { .. }) = value_verdict {
        return (verdict, value_records, ConditionRoute::Value);
    }
    let mut type_records = Vec::new();
    let type_verdict = type_route(
        outcome,
        variances,
        adts,
        limit,
        &mut type_records,
        |record| {
            observe(ConditionRoute::Type, record);
        },
    );
    match chosen_route(value_verdict.as_ref(), &type_verdict) {
        Route::Value => (
            combine_routes(value_verdict, type_verdict),
            value_records,
            ConditionRoute::Value,
        ),
        Route::Type => (
            combine_routes(value_verdict, type_verdict),
            type_records,
            ConditionRoute::Type,
        ),
    }
}

/// 葉の判定の結果。大きな `RefineVerdict` を返す `Result` を作らないために、
/// 全葉の証明と最初の失敗をこの列挙で分ける。
enum LeafCheck {
    /// 全ての葉が `Proved`。
    Proved(Vec<StepUsage>),
    /// 最初の `Proved` でない葉か、問い合わせの失敗。
    Verdict(RefineVerdict),
}

/// 値の項の経路の判定。値の項があり、行き先の頂上が篩型のときだけ `Some` を返す。
fn value_route(
    outcome: &RefineOutcome,
    variances: &BindingMap<Vec<crate::types::variance::Variance>>,
    adts: Option<&AdtTable>,
    limit: StepLimit,
    records: &mut Vec<LeafRecord>,
    mut observe: impl FnMut(Result<LeafRecord, Malformation>),
) -> Option<RefineVerdict> {
    outcome.value.as_ref()?;
    let Ty::Refined(target) = &outcome.to else {
        return None;
    };
    let leaves = match decompose(&outcome.from, target.base(), variances) {
        Ok(leaves) => leaves,
        Err(mismatch) => return Some(RefineVerdict::Mismatch(mismatch)),
    };
    let mut usage = match check_leaves(outcome, &leaves, adts, limit, records, &mut observe) {
        LeafCheck::Proved(usage) => usage,
        LeafCheck::Verdict(verdict) => return Some(verdict),
    };
    match value_query(outcome) {
        Ok(Some(query)) => match decide_leaf(query, adts, limit) {
            Ok(result) => match leaf_verdict(u32::MAX, recorded(result, records, observe)) {
                RefineVerdict::Accepted { usage: mut leaf } => {
                    usage.append(&mut leaf);
                    Some(RefineVerdict::Accepted { usage })
                }
                verdict @ (RefineVerdict::Mismatch(_)
                | RefineVerdict::NotProved { .. }
                | RefineVerdict::QueryFailed(_)) => Some(verdict),
            },
            Err(error) => Some(failure_verdict(error)),
        },
        // 値の項と行き先の頂上の篩が揃っているので、`None` は作られない。
        // 述語を確かめずに受理しない側へ倒し、処理系の不具合として返す。
        Ok(None) => Some(RefineVerdict::QueryFailed(QueryError::IllSorted(
            SortError::NoSort,
        ))),
        Err(error) => Some(failure_verdict(error)),
    }
}

/// 型の経路の判定。`from ≤ to` を構造の分解だけで判定する。分解は常に結果を返す
/// （失敗は `Mismatch`）ので、この経路は必ず一つに決まる。
fn type_route(
    outcome: &RefineOutcome,
    variances: &BindingMap<Vec<crate::types::variance::Variance>>,
    adts: Option<&AdtTable>,
    limit: StepLimit,
    records: &mut Vec<LeafRecord>,
    observe: impl FnMut(Result<LeafRecord, Malformation>),
) -> RefineVerdict {
    let leaves = match decompose(&outcome.from, &outcome.to, variances) {
        Ok(leaves) => leaves,
        Err(mismatch) => return RefineVerdict::Mismatch(mismatch),
    };
    match check_leaves(outcome, &leaves, adts, limit, records, observe) {
        LeafCheck::Proved(usage) => RefineVerdict::Accepted { usage },
        LeafCheck::Verdict(verdict) => verdict,
    }
}

/// 分解した一つの葉の問い合わせを判定する。推論の候補の当てはめで、失敗した結論の
/// 連言を葉ごとに確かめるときに使う。
/// 葉の再照会を、候補の照会の記録器へ記録しながら判定する。
pub(super) fn decide_site_query_recorded(
    outcome: &RefineOutcome,
    site: &SubtypeSite,
    adts: &AdtTable,
    limit: StepLimit,
    recorder: &mut ConditionRecorder,
) -> Result<ProofOutcome, QueryError> {
    let query = site_query(outcome, site)?;
    let result = decide_leaf(query, Some(adts), limit)?;
    recorder.record_outcome(ConditionAttempt::Full, ConditionRoute::Type, &result);
    Ok(result)
}

/// 分解した葉を `decompose` の順に判定し、全て `Proved` なら steps の使用量を返す。
/// 最初の `Proved` でない葉で止める。
fn check_leaves(
    outcome: &RefineOutcome,
    leaves: &[SubtypeSite],
    adts: Option<&AdtTable>,
    limit: StepLimit,
    records: &mut Vec<LeafRecord>,
    mut observe: impl FnMut(Result<LeafRecord, Malformation>),
) -> LeafCheck {
    let mut usage = Vec::new();
    for (index, site) in leaves.iter().enumerate() {
        let site_index = match u32::try_from(index) {
            Ok(site_index) => site_index,
            Err(_) => {
                return LeafCheck::Verdict(RefineVerdict::QueryFailed(QueryError::IllSorted(
                    SortError::NoSort,
                )));
            }
        };
        let query = match site_query(outcome, site) {
            Ok(query) => query,
            Err(error) => return LeafCheck::Verdict(failure_verdict(error)),
        };
        match decide_leaf(query, adts, limit) {
            Ok(result) => match leaf_verdict(site_index, recorded(result, records, &mut observe)) {
                RefineVerdict::Accepted { usage: mut leaf } => usage.append(&mut leaf),
                verdict @ (RefineVerdict::Mismatch(_)
                | RefineVerdict::NotProved { .. }
                | RefineVerdict::QueryFailed(_)) => {
                    return LeafCheck::Verdict(verdict);
                }
            },
            Err(error) => return LeafCheck::Verdict(failure_verdict(error)),
        }
    }
    LeafCheck::Proved(usage)
}

/// 判定した葉の結果を会計に記録して返す。
fn recorded(
    result: ProofOutcome,
    records: &mut Vec<LeafRecord>,
    mut observe: impl FnMut(Result<LeafRecord, Malformation>),
) -> ProofOutcome {
    let record = LeafRecord::from_outcome(&result);
    if let Ok(record) = record {
        records.push(record);
    }
    observe(record);
    result
}

/// `combine_routes` が結果に選ぶ経路。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Route {
    Value,
    Type,
}

/// 経路の判定が、証明の手続きを打ち切った結果か（steps の超過又は係数の表現外）。
fn cut_off(verdict: &RefineVerdict) -> bool {
    matches!(
        verdict,
        RefineVerdict::NotProved { outcome, .. }
            if matches!(outcome.decision, Decision::Unknown(_))
    )
}

/// 経路の判定が、打ち切りでない篩の条件の失敗（反証又は候補不足）か。
fn refuted_or_unproved(verdict: &RefineVerdict) -> bool {
    matches!(
        verdict,
        RefineVerdict::NotProved { outcome, .. }
            if matches!(
                outcome.decision,
                Decision::Refuted(_) | Decision::Unproved(_)
            )
    )
}

/// 二つの経路の判定のうち、どちらを結果にするか。`combine_routes` と、葉の会計を
/// 選ぶ `check_outcome_inner` が同じ表を使う。
fn chosen_route(value: Option<&RefineVerdict>, ty: &RefineVerdict) -> Route {
    match (value, ty) {
        // 処理系の不具合は、他の経路の受理・拒否に写さない。
        (Some(RefineVerdict::QueryFailed(_)), _) => Route::Value,
        (_, RefineVerdict::QueryFailed(_)) => Route::Type,
        (Some(RefineVerdict::Accepted { .. }), _) => Route::Value,
        (_, RefineVerdict::Accepted { .. }) => Route::Type,
        // どちらかの経路が打ち切られ、どの経路も証明できなかったときは、
        // 打ち切りの経路の判定を選ぶ。反証又は候補不足の経路の結論を、照会全体の
        // 結論として示さない（設計書 02-05「Connecting refinement obligations to decision」）。
        // 両方の経路が打ち切りのときは、下の型の経路の優先を保つ。
        (Some(value), ty) if cut_off(value) && refuted_or_unproved(ty) => Route::Value,
        // 経路 (1) が `Proved` でないときは経路 (2) の最初の `Proved` でない葉が主である。
        (_, RefineVerdict::NotProved { .. }) => Route::Type,
        (Some(RefineVerdict::NotProved { .. }), _) => Route::Value,
        // 経路 (2) が分解で失敗したときは経路 (1) の結果を返す。
        (Some(RefineVerdict::Mismatch(_)), _) => Route::Value,
        (None, _) => Route::Type,
    }
}

/// 二つの経路の判定を一つにする。
///
/// 受理はどちらかの経路が全ての葉を `Proved` にしたときだけである。処理系の不具合
/// （`QueryFailed`）は拒否に隠さない。どちらかの経路が打ち切られ、どの経路も証明できなかった
/// ときは、打ち切られた経路の判定を返す。そうでなければ型の経路の最初の `Proved` でない葉を
/// 主にし、型の経路が分解で失敗したときは値の項の経路の結果を返す（設計書 02-05
/// 「Connecting refinement obligations to decision」）。
pub(super) fn combine_routes(value: Option<RefineVerdict>, ty: RefineVerdict) -> RefineVerdict {
    match (chosen_route(value.as_ref(), &ty), value) {
        (Route::Value, Some(value)) => value,
        (Route::Value | Route::Type, _) => ty,
    }
}

/// `RefineVerdict::NotProved` の型の葉を引き直す（設計書 02-05「Diagnostic codes for refinement checking」）。
///
/// `u32::MAX` は型の葉でなく値の項の問い合わせを表す。型の経路が分解できれば葉はその
/// 経路のもの、分解できなければ値の項の経路の基の型への分解のものである。引き直しは
/// 拒否の診断を作るときだけ行い、判定の steps の外にある。
pub(super) fn failing_site(
    outcome: &RefineOutcome,
    variances: &BindingMap<Vec<Variance>>,
    site: u32,
) -> Option<SubtypeSite> {
    let index = usize::try_from(site).ok()?;
    let leaves = match decompose(&outcome.from, &outcome.to, variances) {
        Ok(leaves) => leaves,
        Err(_) => {
            let Ty::Refined(target) = &outcome.to else {
                return None;
            };
            decompose(&outcome.from, target.base(), variances).ok()?
        }
    };
    leaves.into_iter().nth(index)
}

/// `RefineVerdict::NotProved` の葉 `site` の型の位置（外側が先）。
///
/// `failing_site` と同じ経路の選び方で葉を引き直す。値の項の経路の頂上の述語
/// （`u32::MAX`）は行き先の型そのものの位置なので空である。
///
/// 同じ葉の依存列の引数の名前（外側が先）も返す。
pub(super) fn failing_path(
    outcome: &RefineOutcome,
    variances: &BindingMap<Vec<Variance>>,
    site: u32,
) -> (Vec<TypeStep>, Vec<String>) {
    if site == u32::MAX {
        return (Vec::new(), Vec::new());
    }
    let Ok(index) = usize::try_from(site) else {
        return (Vec::new(), Vec::new());
    };
    let mut traced = trace(&outcome.from, &outcome.to, variances);
    if traced.mismatch.is_some()
        && let Ty::Refined(target) = &outcome.to
    {
        traced = trace(&outcome.from, target.base(), variances);
    }
    let path = traced.leaf_paths.get(index).cloned().unwrap_or_default();
    let binders = traced.leaf_binders.get(index).cloned().unwrap_or_default();
    (path, binders)
}

/// `RefineVerdict::Mismatch` を返した義務の、断った位置と比較の種類。
///
/// 判定の経路の選び方（`combine_routes`）と同じく、値の項の経路が使える義務では
/// その経路（基の型への分解）の不一致を、使えない義務では型の経路の不一致を返す。
pub(super) fn mismatch_point(
    outcome: &RefineOutcome,
    variances: &BindingMap<Vec<Variance>>,
) -> Option<(Vec<TypeStep>, MismatchPoint)> {
    if outcome.value.is_some()
        && let Ty::Refined(target) = &outcome.to
    {
        return trace(&outcome.from, target.base(), variances).mismatch;
    }
    trace(&outcome.from, &outcome.to, variances).mismatch
}

/// 一つの葉の判定の結果を義務の判定へ写す。`Proved` だけを受理に使う。
///
/// `site` は葉の位置である。`Proved` 以外の全ての結果（`Refuted`・`Unproved`・
/// `Unknown`・`Rejected`）を `NotProved` として返し、診断の符号は呼び出し側が結果の
/// 種類で決める（`Rejected` は処理系の不具合）。
pub(super) fn leaf_verdict(site: u32, outcome: ProofOutcome) -> RefineVerdict {
    if outcome.decision.is_proved() {
        RefineVerdict::Accepted {
            usage: vec![outcome.usage],
        }
    } else {
        RefineVerdict::NotProved { site, outcome }
    }
}

/// 問い合わせの誤りを義務の判定へ写す。`OpenContext` と sort の引けない
/// `IllSorted(UnboundVar)` も処理系の不具合として返す（受理にも捨てる側にも写さない）。
fn failure_verdict(error: QueryError) -> RefineVerdict {
    RefineVerdict::QueryFailed(error)
}
