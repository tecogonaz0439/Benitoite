//! 展開・推論した型の資源の上限（設計書 02-03「Nesting depth」、02-05「Post-body checks」）。

use crate::base::Span;
use crate::diag::{DiagBuilder, DiagCode, Diagnostic};
use crate::proof::query::{LimitSource, StepLimit};
use crate::types::Ty;

pub(super) const MAX_TYPE_DEPTH: usize = 1000;
pub(super) const MAX_TYPE_NODES: usize = 16_384;
pub(super) const MAX_COVERAGE_WORK: usize = 1 << 20;
pub(super) const MAX_COVERAGE_ENUM_WORK: usize = 1 << 24;
pub(super) const MAX_COVERAGE_MEMO_CELLS: usize = 1 << 20;
pub(super) const MAX_COVERAGE_KEY_BYTES: usize = 16 << 20;

/// 欄の関係を作る前処理の上限。葉の判定に使う既定値や本体の指定を変えても、
/// 前処理で得られる事実は変えない（設計書 02-05「Branch and matching facts」「Decision limits and steps accounting」）。
pub(super) const FIELD_RELATION_BUILD_STEPS: u64 = 100_000;

/// 値・スロットの関係も、射影と照合の欄と同じ関係の構築として数える。
/// 出どころの欄は前処理では読まず、証明の診断や報告にも渡さない。
pub(super) const FIELD_RELATION_BUILD_LIMIT: StepLimit = StepLimit {
    value: FIELD_RELATION_BUILD_STEPS,
    source: LimitSource::Default,
};

/// 条件の型を開いて得た原子を、枝の事実にできるか閉じた評価で確かめる上限。
/// 関係の構築とは別の操作であり、証明の問い合わせにも計上しない。
pub(super) const BRANCH_FACT_BUILD_LIMIT: StepLimit = StepLimit {
    value: 100_000,
    source: LimitSource::Default,
};

#[derive(Clone, Copy)]
pub(super) enum TypeLimit {
    Depth,
    Nodes,
}
impl TypeLimit {
    pub fn diagnostic(self, span: Span) -> Diagnostic {
        let limit = match self {
            Self::Depth => format!("{MAX_TYPE_DEPTH}{}", super::text::TYPE_DEPTH),
            Self::Nodes => format!("{MAX_TYPE_NODES}{}", super::text::TYPE_NODES),
        };
        DiagBuilder::new(DiagCode::E0208)
            .arg("limit", limit)
            .primary(span)
            .build()
    }
    pub fn diagnostic_limits(span: Span) -> Diagnostic {
        // 単一化で組み立てた一時的な関数型が超えた場合は、元の二つの型から
        // 超えた上限を復元できない。両方の上限を示して、失敗の診断を失わない。
        DiagBuilder::new(DiagCode::E0208)
            .arg(
                "limit",
                format!(
                    "{MAX_TYPE_DEPTH}{} / {MAX_TYPE_NODES}{}",
                    super::text::TYPE_DEPTH,
                    super::text::TYPE_NODES
                ),
            )
            .primary(span)
            .build()
    }
}

#[derive(Default)]
pub(super) struct TypeBudget {
    nodes: usize,
}
impl TypeBudget {
    pub fn enter(&mut self, depth: usize) -> Result<(), TypeLimit> {
        if depth > MAX_TYPE_DEPTH {
            return Err(TypeLimit::Depth);
        }
        if self.nodes == MAX_TYPE_NODES {
            return Err(TypeLimit::Nodes);
        }
        self.nodes = self.nodes.saturating_add(1);
        Ok(())
    }

    // 同時置換の結果を、複製する前に数える。置換先のパラメータは再置換しない。
    // 明示の積み重ねなので、拒否する型の深さにも Rust のスタックを使わない。
    pub fn substituted(&mut self, ty: &Ty, args: &[Ty], depth: usize) -> Result<(), TypeLimit> {
        let mut pending = vec![(ty, depth, true)];
        while let Some((ty, depth, substitute)) = pending.pop() {
            if substitute
                && let Ty::Param(i) = ty
                && let Some(arg) = usize::try_from(*i).ok().and_then(|i| args.get(i))
            {
                pending.push((arg, depth, false));
                continue;
            }
            self.enter(depth)?;
            let next = depth.saturating_add(1);
            match ty {
                Ty::Con(_, ts, _) | Ty::App(_, ts) => {
                    pending.extend(ts.iter().map(|t| (t, next, substitute)));
                }
                Ty::Fn(f) => {
                    pending.extend(f.effects.failures.iter().map(|t| (t, next, substitute)));
                    pending.push((&f.ret, next, substitute));
                    pending.extend(f.params.iter().map(|t| (t, next, substitute)));
                }
                // 型の大きさは基で測る。述語は構文の上限で抑える。
                Ty::Refined(r) => pending.push((r.base(), next, substitute)),
                Ty::Param(_) | Ty::Rigid { .. } => {}
            }
        }
        Ok(())
    }
}

/// 辞書の節と、その節で写す型の節の合計の上限（設計書 02-05「Resolving type class constraints」）。
pub(super) const MAX_DICT_WORK: usize = 32_768;
