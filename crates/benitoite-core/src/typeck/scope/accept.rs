//! 局所解析が選んだ範囲と、型付けで確定した列の受理
//! （設計書 02-05「Inputs for mandatory Scope checking」、01-12「Acceptance and rejection reasons of mandatory Scope checking」）。

use super::*;
use crate::types::builtin::RangeIndex;
use crate::types::scope::{PathPattern, Range, expr::RangeExpr};
use crate::types::signature::scope_value_covers;

mod text {
    pub(super) const AT_PATTERN: &str = "expected an absolute or based path pattern, or {secrets}";
    pub(super) const AT_TARGET: &str = "expected an absolute, relative, or home path without empty, dot, or dot-dot components, NUL, or backslash";
}

#[cold]
#[inline(never)]
pub(in crate::typeck) fn at_pattern_diagnostic(span: Span) -> crate::diag::Diagnostic {
    crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0459)
        .arg("reason", text::AT_PATTERN)
        .primary(span)
        .build()
}

/// At の既知の入力だけを検査し、起点の解決は実行時へ残す。
pub(in crate::typeck) fn check_at_path(
    pattern: Option<&str>,
    target: Option<&str>,
) -> Result<(), crate::builtin_catalog::checked_scope::Failure> {
    use crate::builtin_catalog::checked_scope::Failure;
    use crate::types::scope::{
        Kind,
        expr::TargetInput,
        text::{parse_pattern_text, parse_target_text},
    };

    // パターン、対象の順で既知の入力の形式を確かめる。未知の入力や起点を特定せずに
    // 決まる誤りだけを報告する（設計書 03-06「Scope」）。
    let pattern = pattern
        .map(|raw| {
            parse_pattern_text(Kind::Path, raw).ok_or(Failure::InvalidPattern(text::AT_PATTERN))
        })
        .transpose()?;
    let target = target
        .map(|raw| {
            parse_target_text(Kind::Path, raw).ok_or(Failure::InvalidTarget(text::AT_TARGET))
        })
        .transpose()?;
    // 全ての有効な σ で不所属と言える絶対形どうしだけを判定する。
    // Based・secrets・相対形は実行ごとの起点で解くので、検査時に絶対形へ置き換えない。
    if let (Some(RangeExpr::Absolute(pattern)), Some(TargetInput::Absolute(target))) =
        (pattern, target)
        && !pattern.matches(&target)
    {
        return Err(Failure::OutsideScope);
    }
    Ok(())
}

/// 規則の選択を診断のために分類した必須判定の結果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScopeRequired {
    /// 静的に認定した範囲。At の選択した添字は Top も含む。
    Known(RangeIndex),
    /// At かその明示拡大の型制約がまだ解けていない。受理では必ず解決を要求する。
    PendingIndex(NodeId),
    /// 由来を認定できなかった。
    Unknown,
    /// 最後の Run または番号付けが予算を超えた。
    Exceeded,
}

impl ScopeRequired {
    /// 型制約へ渡す添字。未知と予算の超過は Top となる。
    pub fn index(&self) -> Result<RangeIndex, ScopeInputStop> {
        match self {
            Self::Known(range) => Ok(range.clone()),
            Self::PendingIndex(node) => Err(ScopeInputStop::MissingInput(*node)),
            Self::Unknown | Self::Exceeded => Ok(RangeIndex::TOP),
        }
    }

    fn of_index(range: RangeExpr, exceeded: bool) -> Self {
        match range {
            RangeExpr::TOP if exceeded => Self::Exceeded,
            RangeExpr::TOP => Self::Unknown,
            range @ (RangeExpr::Absolute(_) | RangeExpr::Based(..) | RangeExpr::Secrets) => {
                Self::Known(RangeIndex::fixed_expr(range))
            }
        }
    }
}

/// 一つの範囲の被覆を拒否した理由。効果原子の和の拒否は別の判定が担う。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeCoverFailure {
    /// 既知の範囲を契約が覆わない、または必要な位置が列にない。
    NotCovered,
    /// 未知の由来から非 Top の契約を得ようとした。
    UnknownSource,
    /// 予算の超過で Top を要求する位置に非 Top の契約を付けた。
    BudgetExceeded,
}

/// 最初に拒否した呼び出し。番号付けの停止後は途中の番号を診断にも流用しない。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeRejection {
    /// 囲む定義名。
    pub definition: String,
    /// 完全な番号付けで得た先行順番号。番号付けが停止した本体では None。
    pub preorder: Option<u64>,
    /// 元ソースの呼び出し。
    pub node: NodeId,
    /// 被覆を拒否した理由。
    pub reason: ScopeCoverFailure,
}

/// 受理の失敗と、入力を完全に読めなかった停止を区別する。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScopeAcceptError {
    /// 型の列と規則の選ぶ範囲が適合しない。
    Rejected(ScopeRejection),
    /// 予算以外の入力の停止。規則なしとして受理してはならない。
    InputStopped(ScopeInputStop),
}

fn arg_index(analysis: &ScopeAnalysis, argument: &ScopeArgument, exceeded: bool) -> ScopeRequired {
    match argument {
        ScopeArgument::Local {
            id,
            fact: Some(ScopeFact::Checked { origin, success_id }),
        } if id == success_id => match &origin.bound {
            ScopeBound::Known(range) => ScopeRequired::of_index(range.clone(), exceeded),
            ScopeBound::Selected(node) => analysis
                .selected_indices
                .get(node)
                .map_or(ScopeRequired::PendingIndex(*node), |range| {
                    ScopeRequired::Known(range.clone())
                }),
            ScopeBound::Unknown => ScopeRequired::of_index(RangeExpr::TOP, exceeded),
        },
        ScopeArgument::String(_)
        | ScopeArgument::Integer(_)
        | ScopeArgument::Local { .. }
        | ScopeArgument::Unknown => ScopeRequired::of_index(RangeExpr::TOP, exceeded),
    }
}

fn rule_index(
    analysis: &ScopeAnalysis,
    declaration: ScopeDeclaration,
    arguments: &[ScopeArgument],
    exceeded: bool,
) -> Option<ScopeRequired> {
    let range = match declaration {
        ScopeDeclaration::CheckPath => match arguments {
            [ScopeArgument::String(pattern), _] => PathPattern::parse(pattern)
                .ok()
                .map_or(Range::Top, Range::Path),
            _ => Range::Top,
        },
        ScopeDeclaration::CheckRequest => match arguments {
            [
                ScopeArgument::String(pattern),
                ScopeArgument::Integer(lo),
                ScopeArgument::Integer(hi),
                _,
            ] => crate::builtin_catalog::checked_scope::endpoint_pattern(pattern, *lo, *hi)
                .ok()
                .map_or(Range::Top, Range::Endpoint),
            _ => Range::Top,
        },
        // At 自体の受理は AtCallAdmissible の入口で確かめる。
        ScopeDeclaration::CheckPathAt => return None,
        ScopeDeclaration::PathValue
        | ScopeDeclaration::RequestValue
        | ScopeDeclaration::WidenPath
        | ScopeDeclaration::WidenRequest => {
            return Some(match arguments {
                [argument] => arg_index(analysis, argument, exceeded),
                _ => ScopeRequired::of_index(RangeExpr::TOP, exceeded),
            });
        }
    };
    Some(ScopeRequired::of_index(
        RangeExpr::Absolute(range),
        exceeded,
    ))
}

impl ScopeAnalysis {
    /// 型制約で確定した At またはその明示拡大の添字を、由来の節点に接続する。
    pub(in crate::typeck) fn select_index(&mut self, node: NodeId, index: RangeIndex) {
        self.selected_indices.insert(node, index);
    }

    /// 呼び出し位置の全ての記録で規則が選ぶ列。無記録の位置も analyze が factFree で読む。
    /// widen の行き先には規則が制約を置かないため、元の範囲の一要素だけを返す。
    pub fn required_ranges(
        &self,
        call: &ScopeCall,
    ) -> Result<Vec<Vec<ScopeRequired>>, ScopeInputStop> {
        if let Some(stop) = self.input.stopped {
            return match stop {
                ScopeInputStop::NumberingLimit { .. } => Ok(vec![vec![ScopeRequired::Exceeded]]),
                ScopeInputStop::BudgetExceeded { .. } => Err(stop),
                ScopeInputStop::Depth
                | ScopeInputStop::NumberOverflow
                | ScopeInputStop::MissingInput(_)
                | ScopeInputStop::PendingInterpolation(_) => Err(stop),
            };
        }
        if let Some(stop) = self.stopped
            && !matches!(stop, ScopeInputStop::BudgetExceeded { .. })
        {
            return Err(stop);
        }
        let exceeded = self.stopped.is_some();
        // 旧検査のパイプは contractOrder が失敗する従来の形を保つ。
        // パスの射影・拡大は ReadAt が認定した成功値だけを通常の規則で読む。
        if call
            .contract_to_source
            .iter()
            .any(|source| matches!(source, ScopeArgumentSource::PipeLeft(_)))
            && !matches!(
                call.declaration,
                ScopeDeclaration::PathValue | ScopeDeclaration::WidenPath
            )
        {
            return Ok(vec![vec![ScopeRequired::of_index(
                RangeExpr::TOP,
                exceeded,
            )]]);
        }
        let required: Vec<_> = self
            .fact_indices
            .get(&call.preorder)
            .into_iter()
            .flatten()
            .filter_map(|index| self.calls.get(*index))
            .map(|facts| {
                Ok(vec![
                    rule_index(self, call.declaration, &facts.arguments, exceeded)
                        .ok_or(ScopeInputStop::MissingInput(call.node))?,
                ])
            })
            .collect::<Result<_, ScopeInputStop>>()?;
        if required.is_empty() {
            Err(ScopeInputStop::MissingInput(call.node))
        } else {
            Ok(required)
        }
    }

    /// 型制約の前に選ぶ範囲。全状態で同じ範囲を認定できたときだけ非 Top を選ぶ。
    pub fn selected_ranges(&self, call: &ScopeCall) -> Result<Vec<RangeIndex>, ScopeInputStop> {
        let required = self.required_ranges(call)?;
        let mut selected: Option<RangeIndex> = None;
        for state in required {
            let current = state
                .first()
                .map_or(Ok(RangeIndex::TOP), ScopeRequired::index)?;
            selected = Some(match selected {
                None => current,
                Some(previous) if previous == current => previous,
                Some(_) => RangeIndex::TOP,
            });
        }
        Ok(vec![selected.unwrap_or(RangeIndex::TOP)])
    }

    /// 確定した範囲の列を、呼び出し位置の全ての状態で確かめる。
    pub fn accept_call(
        &self,
        call: &ScopeCall,
        ranges: &[RangeIndex],
    ) -> Result<(), ScopeAcceptError> {
        let required = self
            .required_ranges(call)
            .map_err(ScopeAcceptError::InputStopped)?;
        for state in required {
            for (position, requirement) in state.iter().enumerate() {
                if let ScopeRequired::PendingIndex(node) = requirement {
                    return Err(ScopeAcceptError::InputStopped(
                        ScopeInputStop::MissingInput(*node),
                    ));
                }
                let failure = match ranges.get(position) {
                    None => Some(ScopeCoverFailure::NotCovered),
                    Some(contract) if contract == &RangeIndex::TOP => None,
                    Some(contract) => match requirement {
                        ScopeRequired::Known(range) => (!scope_value_covers(contract, range))
                            .then_some(ScopeCoverFailure::NotCovered),
                        ScopeRequired::PendingIndex(node) => {
                            return Err(ScopeAcceptError::InputStopped(
                                ScopeInputStop::MissingInput(*node),
                            ));
                        }
                        ScopeRequired::Unknown => Some(ScopeCoverFailure::UnknownSource),
                        ScopeRequired::Exceeded => Some(ScopeCoverFailure::BudgetExceeded),
                    },
                };
                if let Some(reason) = failure {
                    return Err(ScopeAcceptError::Rejected(ScopeRejection {
                        definition: self.input.body_key.definition.clone(),
                        preorder: self.input.stopped.is_none().then_some(call.preorder),
                        node: call.node,
                        reason,
                    }));
                }
            }
        }
        Ok(())
    }
}
