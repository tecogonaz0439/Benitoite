//! 本体ごとの候補の述語による型の推論（Houdini の手続き）の材料。

use super::infer::{ITy, TyVar};
use crate::base::{BindingId, NodeId};
use crate::proof::query::StepLimit;
use crate::types::Ty;
use crate::types::refine::{BinderName, Pred, and_of_conjuncts};
use std::collections::{BTreeMap, HashMap, HashSet};

/// 推論する位置。型引数の位置は呼び出しの名前の節点と型引数の番号、ラムダの引数は
/// ラムダの節点と引数の番号で指す。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum InferenceKey {
    TypeArg { node: NodeId, index: u32 },
    LambdaParam { lambda: NodeId, index: u32 },
}

/// 本体の生成へ渡す、推論で決めた型。鍵は推論の位置。
#[derive(Clone, Default, Debug)]
pub(crate) struct FixedInference {
    pub types: HashMap<InferenceKey, Ty>,
}

impl FixedInference {
    pub(crate) fn get(&self, key: &InferenceKey) -> Option<&Ty> {
        self.types.get(key)
    }
}

/// 推論を試した本体の診断に添える案内の材料。
#[derive(Clone, Default, Debug)]
pub(crate) struct InferenceGuidance {
    pub by_definition: BTreeMap<BindingId, InferenceAttemptInfo>,
}

#[derive(Clone, Default, Debug)]
pub(crate) struct InferenceAttemptInfo {
    /// 推論を試した候補の述語の表示（重複を除き、出た順）。
    pub candidates: Vec<String>,
    /// 推論を試した位置のすべての表示（重複を除き、出た順）。
    pub positions: Vec<String>,
    /// 候補を示せなかった位置の表示（重複を除き、出た順）。
    pub failed_positions: Vec<String>,
    /// 推論の反復が証明の歩数の上限で打ち切られたか。
    pub exhausted: bool,
    /// 本体の証明の歩数の上限。
    pub limit_value: u64,
}

/// ラムダの引数のうち、推論の位置になり得るものの記録。
#[derive(Clone)]
pub(super) struct LambdaParamRecord {
    pub lambda: NodeId,
    pub index: u32,
    pub binding: BindingId,
    pub ty: ITy,
    pub context: Option<super::infer::ValueCtxId>,
}

/// 推論の反復の一回の判定で使う状態。
#[derive(Clone)]
pub(super) struct InferenceCheckState {
    /// この本体の推論の位置を表す一意の束縛子の名前。
    pub binders: HashSet<String>,
    /// 本体の推論で分け合う残りの上限。
    pub remaining: StepLimit,
    /// 残りの上限を使い切った。
    pub exhausted: bool,
}

/// 本体の候補の探査の回でだけ集める、推論の位置と候補の記録。
#[derive(Default)]
pub(super) struct InferenceProbe {
    /// 型引数の位置の、生成した時点の値の文脈。
    pub type_arg_contexts: HashMap<NodeId, Option<super::infer::ValueCtxId>>,
    /// 呼び出しの頭の名前の式の節点。型引数の推論はここに在る型引数だけを対象にする。
    pub call_head_nodes: HashSet<NodeId>,
    /// 期待の型の無いラムダの、注釈の無い引数の記録。
    pub lambda_params: Vec<LambdaParamRecord>,
    /// 推論の位置に当てる候補の述語（自由な局所を含む）。
    pub candidates: Vec<ITy>,
}

/// 推論の位置の候補の項。一つの候補の述語を連言の葉に分け、一葉ずつ由来を持つ。
#[derive(Clone)]
pub(crate) struct InferenceTerm {
    pub predicate: crate::types::refine::Pred,
    pub binder: crate::types::refine::BinderName,
    pub display: String,
    pub active: bool,
}

/// 一つの推論の位置と、その候補の項。
#[derive(Clone)]
pub(crate) struct InferencePosition {
    pub key: InferenceKey,
    pub label: String,
    pub core_ty: Ty,
    pub probe_binder: crate::types::refine::BinderName,
    pub terms: Vec<InferenceTerm>,
}

impl InferencePosition {
    pub(crate) fn active_terms(&self) -> impl Iterator<Item = &InferenceTerm> {
        self.terms.iter().filter(|term| term.active)
    }
}

/// 型変数の番号。`ITy::Var` から取り出す。
pub(super) fn variable_of(ty: &ITy) -> Option<u32> {
    match ty {
        ITy::Var(TyVar(index)) => Some(*index),
        ITy::Con(..)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error
        | ITy::Refined(_) => None,
    }
}

/// 本体の推論の反復の状態。
#[derive(Clone)]
pub(crate) struct InferenceLoop {
    pub positions: Vec<InferencePosition>,
    /// 推論の位置ではないが、最初の解で既に篩型に決まっていた型引数。
    /// 本体を作り直すときもその型で固定し、ラムダが期待型を具体化できるようにする。
    pub presolved: Vec<(InferenceKey, Ty)>,
    /// 本体の通常の照会の上限。
    pub limit: StepLimit,
    pub remaining: StepLimit,
    pub failed_positions: Vec<String>,
    pub candidates: Vec<String>,
    pub exhausted: bool,
    pub stopped: bool,
}

impl InferenceLoop {
    pub(crate) fn new(
        positions: Vec<InferencePosition>,
        presolved: Vec<(InferenceKey, Ty)>,
        limit: StepLimit,
    ) -> Self {
        let mut candidates = Vec::new();
        for position in &positions {
            for term in &position.terms {
                if !candidates.contains(&term.display) {
                    candidates.push(term.display.clone());
                }
            }
        }
        Self {
            positions,
            presolved,
            limit,
            remaining: limit,
            failed_positions: Vec::new(),
            candidates,
            exhausted: false,
            stopped: false,
        }
    }

    pub(crate) fn probe_binders(&self) -> HashSet<String> {
        self.positions
            .iter()
            .map(|position| position.probe_binder.0.clone())
            .collect()
    }

    /// 現在の割り当てを、本体の生成へ渡す型にする。
    pub(crate) fn fixed(&self, probe: bool) -> FixedInference {
        let mut types: HashMap<_, _> = self.presolved.iter().cloned().collect();
        for position in &self.positions {
            let active: Vec<&InferenceTerm> = position.active_terms().collect();
            let ty = if active.is_empty() {
                position.core_ty.clone()
            } else {
                let leaves: Vec<Pred> = active.iter().map(|term| term.predicate.clone()).collect();
                let binder = if probe {
                    position.probe_binder.clone()
                } else {
                    active
                        .first()
                        .map_or_else(|| BinderName("v".to_owned()), |term| term.binder.clone())
                };
                Ty::refined(position.core_ty.clone(), binder, and_of_conjuncts(leaves))
            };
            types.insert(position.key, ty);
        }
        FixedInference { types }
    }

    /// 推論をやめるときに、全ての位置を篩の無い核心の型へ戻す。
    pub(crate) fn fixed_cores(&self) -> FixedInference {
        let mut types: HashMap<_, _> = self.presolved.iter().cloned().collect();
        for position in &self.positions {
            types.insert(position.key, position.core_ty.clone());
        }
        FixedInference { types }
    }

    /// 候補を示せなかった位置を記録する。
    pub(crate) fn mark_failed_position(&mut self, label: &str) {
        if !self.failed_positions.iter().any(|seen| seen == label) {
            self.failed_positions.push(label.to_owned());
        }
    }

    pub(crate) fn position_index_by_binder(&self, binder: &str) -> Option<usize> {
        self.positions
            .iter()
            .position(|position| position.probe_binder.0 == binder)
    }

    pub(crate) fn position_label_by_binder(&self, binder: &str) -> Option<String> {
        self.position_index_by_binder(binder)
            .and_then(|index| self.positions.get(index))
            .map(|position| position.label.clone())
    }

    pub(crate) fn guidance(&self) -> InferenceAttemptInfo {
        let mut positions = Vec::new();
        for position in &self.positions {
            if !positions.contains(&position.label) {
                positions.push(position.label.clone());
            }
        }
        let failed_positions = positions
            .iter()
            .filter(|label| self.failed_positions.contains(label))
            .cloned()
            .collect();
        InferenceAttemptInfo {
            candidates: self.candidates.clone(),
            positions,
            failed_positions,
            exhausted: self.exhausted,
            limit_value: self.limit.value,
        }
    }
}

/// 推論の反復の一回の結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InferenceStepResult {
    /// 候補を除いたので、新しい割り当てでやり直す。
    Continue,
    /// 除く候補も新しい失敗も無い。この割り当てで止める。
    Converged,
    /// 結論に候補の項の無い失敗があった。推論をやめる。
    Stopped,
    /// 残りの上限を使い切った。推論をやめて位置を基の型へ戻す。
    Exhausted,
}

/// 推論の失敗した義務の扱い。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InferenceFailureOutcome {
    Removed,
    Stop,
    Exhausted,
}
