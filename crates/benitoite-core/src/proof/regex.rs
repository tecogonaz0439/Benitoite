//! 証明の葉と証人で使う、共有の番号に依らない正規表現の構文木。
//!
//! 探索と証明書の交換では、正規表現を共有の表の番号ではなく木として持つ。
//! 検証のたびに木を表へ組み直し、`string_pattern` の検査器へ渡す。

use crate::proof::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use crate::string_pattern::{RegexArena, RegexId, RegexNode, RegexState};
use crate::types::refine::{
    Comparison, LogicBuiltin, Pred, Sort, SymbolRef, Term, regex_match_sig, regex_pattern_sig,
};

/// 述語のどこかに正規表現の組込み記号の適用があるか。
pub fn pred_mentions_regex(pred: &Pred) -> bool {
    fn term_mentions(term: &Term) -> bool {
        let mut stack = vec![term];
        while let Some(term) = stack.pop() {
            match term {
                Term::App { head, arguments } => {
                    if matches!(
                        head.symbol,
                        SymbolRef::Builtin(LogicBuiltin::RegexMatch | LogicBuiltin::RegexPattern)
                    ) {
                        return true;
                    }
                    for argument in arguments.iter().flatten() {
                        stack.push(argument);
                    }
                }
                Term::Field(_, inner)
                | Term::Measure(_, inner)
                | Term::Neg(inner)
                | Term::Scale(_, inner) => stack.push(inner),
                Term::Add(left, right) => {
                    stack.push(left);
                    stack.push(right);
                }
                Term::ListValue(items)
                | Term::SetValue(items)
                | Term::DataValue { fields: items, .. } => {
                    for item in items.iter().flatten() {
                        stack.push(item);
                    }
                }
                Term::MapValue { keys, values } => {
                    for item in keys.iter().chain(values.iter()).flatten() {
                        stack.push(item);
                    }
                }
                Term::Var(_)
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
            }
        }
        false
    }
    fn go(pred: &Pred) -> bool {
        match pred {
            Pred::True | Pred::False => false,
            Pred::And(left, right) | Pred::Or(left, right) => go(left) || go(right),
            Pred::Not(argument) => go(argument),
            Pred::Eq(left, right)
            | Pred::Le(left, right)
            | Pred::Lt(left, right)
            | Pred::ObsEq(_, left, right)
            | Pred::Compare { left, right, .. } => term_mentions(left) || term_mentions(right),
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => term_mentions(value),
        }
    }
    go(pred)
}

/// 正規表現の原子の比較の三つの形。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RegexCompareForm {
    /// `eq ... true`（左右は問わない）。
    EqTrue,
    /// `eq ... false`。
    EqFalse,
    /// `ne ... true`。
    NeTrue,
}

fn signed_compare<'a>(
    op: &Comparison,
    left: &'a Term,
    right: &'a Term,
) -> Option<(&'a Term, RegexCompareForm)> {
    let (app, constant) = match (left, right) {
        (app @ Term::App { .. }, Term::Boolean(value)) => (app, *value),
        (Term::Boolean(value), app @ Term::App { .. }) => (app, *value),
        _ => return None,
    };
    let form = match (op, constant) {
        (Comparison::Eq, true) => RegexCompareForm::EqTrue,
        (Comparison::Eq, false) => RegexCompareForm::EqFalse,
        (Comparison::Ne, true) => RegexCompareForm::NeTrue,
        _ => return None,
    };
    Some((app, form))
}

fn regex_app_arguments<'a>(
    app: &'a Term,
    builtin: LogicBuiltin,
    sig: &crate::types::refine::SymbolSig,
) -> Option<&'a [Option<Term>]> {
    let Term::App { head, arguments } = app else {
        return None;
    };
    (head.symbol == SymbolRef::Builtin(builtin) && head.sig == *sig).then_some(arguments.as_slice())
}

/// `regexMatch` の三つの比較の形を読み、内部の向きと形を返す。
pub fn regex_match_atom_signed_form(pred: &Pred) -> Option<(&Term, &Term, bool, RegexCompareForm)> {
    let Pred::Compare {
        sort: Sort::Boolean,
        op,
        left,
        right,
    } = pred
    else {
        return None;
    };
    let (app, form) = signed_compare(op, left, right)?;
    let arguments = regex_app_arguments(app, LogicBuiltin::RegexMatch, &regex_match_sig())?;
    let [Some(text), Some(pattern)] = arguments else {
        return None;
    };
    let positive = matches!(form, RegexCompareForm::EqTrue);
    Some((text, pattern, positive, form))
}

/// `regexMatch(text, pattern) = true` などの三つの形を読み、内部の向きを返す。
pub fn regex_match_atom_signed(pred: &Pred) -> Option<(&Term, &Term, bool)> {
    let (text, pattern, positive, _) = regex_match_atom_signed_form(pred)?;
    Some((text, pattern, positive))
}

/// `regexMatch(text, pattern) = true` の原子なら、二つの項を返す。
pub fn regex_match_atom_parts(pred: &Pred) -> Option<(&Term, &Term)> {
    let (text, pattern, positive) = regex_match_atom_signed(pred)?;
    if positive {
        Some((text, pattern))
    } else {
        None
    }
}

/// `regexPattern` の三つの比較の形を読み、内部の向きと形を返す。
pub fn regex_pattern_atom_signed_form(pred: &Pred) -> Option<(&Term, bool, RegexCompareForm)> {
    let Pred::Compare {
        sort: Sort::Boolean,
        op,
        left,
        right,
    } = pred
    else {
        return None;
    };
    let (app, form) = signed_compare(op, left, right)?;
    let arguments = regex_app_arguments(app, LogicBuiltin::RegexPattern, &regex_pattern_sig())?;
    let [Some(pattern)] = arguments else {
        return None;
    };
    let positive = matches!(form, RegexCompareForm::EqTrue);
    Some((pattern, positive, form))
}

/// `regexPattern(pattern) = true` などの三つの形を読み、内部の向きを返す。
pub fn regex_pattern_atom_signed(pred: &Pred) -> Option<(&Term, bool)> {
    let (pattern, positive, _) = regex_pattern_atom_signed_form(pred)?;
    Some((pattern, positive))
}

/// `regexPattern(pattern) = true` の原子なら、その項を返す。
pub fn regex_pattern_atom_parts(pred: &Pred) -> Option<&Term> {
    let (pattern, positive) = regex_pattern_atom_signed(pred)?;
    if positive { Some(pattern) } else { None }
}

/// `regexMatch` の原子が、閉じた文字列のパターンを持つならその文字列を返す。
pub fn regex_match_literal_pattern(pred: &Pred) -> Option<&str> {
    let (_, pattern, positive) = regex_match_atom_signed(pred)?;
    if !positive {
        return None;
    }
    match pattern {
        Term::String(pattern) => Some(pattern.as_ref()),
        Term::Var(_)
        | Term::Integer(_)
        | Term::Character(_)
        | Term::Float64(_)
        | Term::Float32(_)
        | Term::Decimal { .. }
        | Term::Boolean(_)
        | Term::Unit
        | Term::ListValue(_)
        | Term::BytesValue(_)
        | Term::MapValue { .. }
        | Term::SetValue(_)
        | Term::DataValue { .. }
        | Term::TargetValue(_)
        | Term::Field(..)
        | Term::Measure(..)
        | Term::Add(..)
        | Term::Neg(_)
        | Term::Scale(..)
        | Term::App { .. } => None,
    }
}

/// 原子の内部の向きと否定の literal の符号から、その事実が一致を主張するかを返す。
pub fn effective_positive(internal_positive: bool, literal_negative: bool) -> bool {
    if literal_negative {
        !internal_positive
    } else {
        internal_positive
    }
}

/// 三つの形の正規表現の原子（正しさの原子を含む）か。
pub fn is_regex_atom(pred: &Pred) -> bool {
    regex_match_atom_signed(pred).is_some() || regex_pattern_atom_signed(pred).is_some()
}

/// 正規表現の枝の原子の正準の比較に使う、文字列の符号の順。
///
/// Lean の `code : String → Nat`（文字の列を小さい桁から `base` の位取りで並べた数）と
/// 同じ順にする。長さが先、同じ長さなら後ろの文字から比べる。
pub fn pattern_code_cmp(left: &str, right: &str) -> std::cmp::Ordering {
    let left_len = left.chars().count();
    let right_len = right.chars().count();
    left_len
        .cmp(&right_len)
        .then_with(|| left.chars().rev().cmp(right.chars().rev()))
}

/// パターンの列を正準の順に並べ、重複を除く。
pub fn canonical_patterns(patterns: &[String]) -> Vec<String> {
    let mut sorted = patterns.to_vec();
    sorted.sort_by(|a, b| pattern_code_cmp(a, b));
    sorted.dedup();
    sorted
}

/// 正規表現の構文木。Lean の `Regex` と同じ形を持つ。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum RegexTree {
    /// 空の言語。
    Empty,
    /// 空の文字列。
    Epsilon,
    /// 文字の集まり。
    CharClass(Vec<(u32, u32)>),
    /// 連結。
    Concat(Vec<RegexTree>),
    /// 選択。
    Alt(Vec<RegexTree>),
    /// 有界の繰り返し。
    Repeat {
        /// 繰り返す本体。
        body: Box<RegexTree>,
        /// 下限。
        lo: u32,
        /// 上限。無ければ無制限。
        hi: Option<u32>,
    },
}

impl RegexTree {
    /// 木を表へ入れて節の番号を返す。
    pub fn intern(&self, arena: &mut RegexArena) -> RegexId {
        match self {
            Self::Empty => arena.empty(),
            Self::Epsilon => arena.epsilon(),
            Self::CharClass(ranges) => arena.intern_char_class(ranges.clone()),
            Self::Concat(parts) => {
                let ids = parts.iter().map(|part| part.intern(arena)).collect();
                arena.intern_concat(ids)
            }
            Self::Alt(parts) => {
                let ids = parts.iter().map(|part| part.intern(arena)).collect();
                arena.intern_alt(ids)
            }
            Self::Repeat { body, lo, hi } => {
                let body = body.intern(arena);
                arena.intern_repeat(body, *lo, *hi)
            }
        }
    }

    /// 表の節の番号から木を作る。共有の表の木は深さが入力の上限で抑えられる。
    pub fn from_arena(arena: &RegexArena, id: RegexId) -> Option<Self> {
        match arena.node(id)? {
            RegexNode::Empty => Some(Self::Empty),
            RegexNode::Epsilon => Some(Self::Epsilon),
            RegexNode::CharClass(ranges) => Some(Self::CharClass(ranges.clone())),
            RegexNode::Concat(parts) => {
                let parts = parts
                    .iter()
                    .map(|&part| Self::from_arena(arena, part))
                    .collect::<Option<Vec<_>>>()?;
                Some(Self::Concat(parts))
            }
            RegexNode::Alt(parts) => {
                let parts = parts
                    .iter()
                    .map(|&part| Self::from_arena(arena, part))
                    .collect::<Option<Vec<_>>>()?;
                Some(Self::Alt(parts))
            }
            RegexNode::Repeat { body, lo, hi } => {
                let body = Self::from_arena(arena, *body)?;
                Some(Self::Repeat {
                    body: Box::new(body),
                    lo: *lo,
                    hi: *hi,
                })
            }
        }
    }
}

/// 正負の正規表現の状態。Lean の `RegexState` と同じ形を持つ。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct RegexStateTree {
    /// 正のパターン。
    pub pos: Vec<RegexTree>,
    /// 負のパターン。
    pub neg: Vec<RegexTree>,
}

impl RegexStateTree {
    /// 木の状態を表の番号の状態へ組み直す。
    pub fn intern(&self, arena: &mut RegexArena) -> RegexState {
        RegexState {
            pos: self.pos.iter().map(|tree| tree.intern(arena)).collect(),
            neg: self.neg.iter().map(|tree| tree.intern(arena)).collect(),
        }
    }

    /// 表の番号の状態から木の状態を作る。
    pub fn from_arena(arena: &RegexArena, state: &RegexState) -> Option<Self> {
        let pos = state
            .pos
            .iter()
            .map(|&id| RegexTree::from_arena(arena, id))
            .collect::<Option<Vec<_>>>()?;
        let neg = state
            .neg
            .iter()
            .map(|&id| RegexTree::from_arena(arena, id))
            .collect::<Option<Vec<_>>>()?;
        Some(Self { pos, neg })
    }
}

/// 残りの歩数を節の仕事で数え切り、`StepsExhausted` を返す。
fn exhaust_regex_nodes<S: ActionSink>(
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
    remaining: u64,
) -> ProofStop {
    match meter.work_many(phase, Operation::Node, remaining.saturating_add(1)) {
        Ok(()) | Err(_) => ProofStop::StepsExhausted,
    }
}

/// 状態を一つ作ったときの仕事を数える。
///
/// 状態の正規表現の木を展開した節の数と、状態の文字の類の区間の数から、
/// 導関数・正規化・受理の検査の仕事を見積もる。展開の上限は、残りの歩数から
/// 決める。上限を超える加算・乗算は `StepsExhausted` にする。
pub fn meter_regex_state<S: ActionSink>(
    phase: Phase,
    arena: &RegexArena,
    state: &RegexState,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let remaining = meter.remaining();
    if remaining == 0 {
        return Err(ProofStop::StepsExhausted);
    }
    let Some(nodes) = arena.state_expanded_nodes(&state.pos, &state.neg, remaining) else {
        return Err(exhaust_regex_nodes(phase, meter, remaining));
    };
    let intervals =
        u64::try_from(crate::string_pattern::state::state_partition(arena, state).len())
            .map_err(|_| ProofStop::StepsExhausted)?;
    let node_intervals = nodes
        .checked_mul(intervals)
        .ok_or(ProofStop::StepsExhausted)?;
    let node_work = nodes
        .checked_add(node_intervals)
        .ok_or(ProofStop::StepsExhausted)?;
    let element_work = nodes
        .checked_div(2)
        .and_then(|value| {
            node_intervals
                .checked_div(2)
                .and_then(|half| value.checked_add(half))
        })
        .ok_or(ProofStop::StepsExhausted)?;
    let compare_work = 2u64
        .checked_add(intervals.checked_mul(2).ok_or(ProofStop::StepsExhausted)?)
        .and_then(|value| value.checked_add(nodes.checked_div(2)?))
        .ok_or(ProofStop::StepsExhausted)?;
    meter.work_many(phase, Operation::Node, node_work)?;
    meter.work_many(phase, Operation::Element, element_work)?;
    meter.work_many(phase, Operation::CompareWord, compare_work)?;
    meter.work_many(phase, Operation::Add, intervals)?;
    Ok(())
}

/// 証人の状態の組の探索・検査で、木の節を共有せずにたどる仕事を数える。
///
/// 状態の正規表現の木を展開した節の数と、状態の文字の類の区間の数から、
/// 導関数・正規化・受理の検査の仕事を見積もる。上限を超える加算・乗算は
/// `StepsExhausted` にする。
pub fn meter_regex_witness<S: ActionSink>(
    phase: Phase,
    arena: &RegexArena,
    states: &[RegexState],
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let limit = meter.remaining();
    let mut total_nodes: u64 = 0;
    let mut total_intervals: u64 = 0;
    let mut node_intervals: u64 = 0;
    let mut state_count: u64 = 0;
    for state in states {
        let Some(nodes) = arena.state_expanded_nodes(&state.pos, &state.neg, limit) else {
            return Err(exhaust_regex_nodes(phase, meter, limit));
        };
        let intervals =
            u64::try_from(crate::string_pattern::state::state_partition(arena, state).len())
                .map_err(|_| ProofStop::StepsExhausted)?;
        total_nodes = total_nodes
            .checked_add(nodes)
            .ok_or(ProofStop::StepsExhausted)?;
        total_intervals = total_intervals
            .checked_add(intervals)
            .ok_or(ProofStop::StepsExhausted)?;
        node_intervals = node_intervals
            .checked_add(
                nodes
                    .checked_mul(intervals)
                    .ok_or(ProofStop::StepsExhausted)?,
            )
            .ok_or(ProofStop::StepsExhausted)?;
        state_count = state_count
            .checked_add(1)
            .ok_or(ProofStop::StepsExhausted)?;
    }
    let node_work = total_nodes
        .checked_add(node_intervals)
        .ok_or(ProofStop::StepsExhausted)?;
    let element_work = total_nodes
        .checked_div(2)
        .and_then(|value| {
            node_intervals
                .checked_div(2)
                .and_then(|half| value.checked_add(half))
        })
        .ok_or(ProofStop::StepsExhausted)?;
    let compare_work = state_count
        .checked_mul(2)
        .and_then(|value| value.checked_add(total_intervals.checked_mul(2)?))
        .and_then(|value| value.checked_add(total_nodes.checked_div(2)?))
        .ok_or(ProofStop::StepsExhausted)?;
    meter.work_many(phase, Operation::Node, node_work)?;
    meter.work_many(phase, Operation::Element, element_work)?;
    meter.work_many(phase, Operation::CompareWord, compare_work)?;
    meter.work_many(phase, Operation::Add, total_intervals)?;
    Ok(())
}

/// 証人の状態の正規表現を葉へ写す仕事を数える。
pub fn meter_regex_witness_copy<S: ActionSink>(
    phase: Phase,
    arena: &RegexArena,
    states: &[RegexState],
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let limit = meter.remaining();
    let mut nodes: u64 = 0;
    for state in states {
        let Some(count) = arena.state_expanded_nodes(&state.pos, &state.neg, limit) else {
            return Err(exhaust_regex_nodes(phase, meter, limit));
        };
        nodes = nodes
            .checked_add(count)
            .ok_or(ProofStop::StepsExhausted)?
            .checked_add(1)
            .ok_or(ProofStop::StepsExhausted)?;
    }
    meter.work_many(phase, Operation::Node, nodes)?;
    meter.work_many(phase, Operation::Element, nodes)?;
    Ok(())
}
