//! 推論の自前の探索の判定と訪問の数（Lean の `Surface.CheckPropositional.automatic`）。
//!
//! 検査器の推論は、外の証明書の無い照会を、まずこの探索で示す。探索は前提と結論の否定の
//! 否定標準形を前から分解し、同じ原子の肯定と否定、真偽の相異、閉じた評価の矛盾、係数が全て
//! 零の線形の矛盾だけを探す。結論が連言なら、前提にそのまま在る項（直接の `use`）と閉じた項を
//! 訪問に数えずに示し、残りを項ごとに分ける。探索は一節点を訪ねるごとに一歩を数え、上限を
//! 超えると止まる。処理系は、事実を後ろへ渡すかを決める照会で Lean と同じ手数を数えるために、
//! この探索の成否だけを写す（証明書は作らない）。正規化と鍵の表の仕事は Lean と同じく数えない。

use super::certificate::Linear;
use super::closed::closed_true;
use super::keys::{KeyTable, conjuncts, of_conjuncts, pred_linear_keys};
use super::nnf::{NnfArena, NnfIx, NnfNode, normalize};
use super::query::LogicQuery;
use super::steps::{NoRecord, Phase, ProofStop, StepMeter, with_meter};
use super::term::{pred_eq, term_eq};
use crate::types::refine::{Comparison, Pred, Sort, Term};

const PHASE: Phase = Phase::Search;

/// 探索の結果。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AutomaticOutcome {
    /// 上限の中で示した。訪問の数を持つ。
    Proved { used: u64 },
    /// 示せなかった（上限の中で探索を終えた）。
    Rejected,
    /// 上限で止まった。
    Exhausted,
}

/// 訪問の計器（Lean の `StepAccounting.stepAction meter visit`）。
struct Visits {
    limit: u64,
    used: u64,
}

impl Visits {
    fn visit(&mut self) -> Result<(), Stop> {
        match self.used.checked_add(1) {
            Some(next) if next <= self.limit => {
                self.used = next;
                Ok(())
            }
            _ => Err(Stop::Exhausted),
        }
    }
}

enum Stop {
    Exhausted,
    /// 正規化や比較が処理系の表現で失敗した。Lean と同じ結果を保証できないので、示せない側に倒す。
    Unsupported,
}

impl From<ProofStop> for Stop {
    fn from(_: ProofStop) -> Self {
        Stop::Unsupported
    }
}

/// 照会を Lean の自前の探索と同じ手順で判定する。
pub fn automatic(query: &LogicQuery, limit: u64) -> AutomaticOutcome {
    let (result, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
        let mut visits = Visits { limit, used: 0 };
        let outcome = run(query, &mut visits, meter);
        (outcome, visits.used)
    });
    match result {
        (Ok(true), used) => AutomaticOutcome::Proved { used },
        (Ok(false), _) => AutomaticOutcome::Rejected,
        (Err(Stop::Exhausted), _) => AutomaticOutcome::Exhausted,
        (Err(Stop::Unsupported), _) => AutomaticOutcome::Rejected,
    }
}

fn run<S: super::steps::ActionSink>(
    query: &LogicQuery,
    visits: &mut Visits,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, Stop> {
    // Lean の `ps := (Pred.ofConjuncts premises).conjuncts`。
    let joined = of_conjuncts(query.premises.clone(), PHASE, meter)?;
    let ps = conjuncts(&joined, PHASE, meter)?;
    let premise = of_conjuncts(ps.clone(), PHASE, meter)?;
    let context = Context {
        premise: &premise,
        indexed: &ps,
    };
    if prefer_whole_goal(&context, &query.goal, meter)? {
        search_goal(&context, &query.goal, visits, meter)
    } else {
        prove_goal(&context, &query.goal, visits, meter)
    }
}

struct Context<'a> {
    premise: &'a Pred,
    indexed: &'a [Pred],
}

/// Lean の `directProof`。前提にそのまま在るか、閉じて真である結論。
fn direct_proof<S: super::steps::ActionSink>(
    context: &Context<'_>,
    goal: &Pred,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, Stop> {
    for premise in context.indexed {
        if pred_eq(premise, goal, PHASE, meter)? {
            return Ok(true);
        }
    }
    Ok(closed_true(goal, PHASE, meter)?)
}

/// Lean の `proveGoal`。連言の結論は一歩を数えて左右に分ける。
fn prove_goal<S: super::steps::ActionSink>(
    context: &Context<'_>,
    goal: &Pred,
    visits: &mut Visits,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, Stop> {
    if direct_proof(context, goal, meter)? {
        return Ok(true);
    }
    match goal {
        Pred::And(left, right) => {
            visits.visit()?;
            if !prove_goal(context, left, visits, meter)? {
                return Ok(false);
            }
            prove_goal(context, right, visits, meter)
        }
        Pred::True
        | Pred::False
        | Pred::Eq(..)
        | Pred::Le(..)
        | Pred::Lt(..)
        | Pred::Compare { .. }
        | Pred::FloatClass { .. }
        | Pred::DecimalRepresented(_)
        | Pred::CharactersIn { .. }
        | Pred::Member { .. }
        | Pred::ConstructorIs { .. }
        | Pred::DataEq(..)
        | Pred::Or(..)
        | Pred::Not(_) => search_goal(context, goal, visits, meter),
    }
}

fn has_disjunction(arena: &NnfArena, node: NnfIx) -> bool {
    let mut pending = vec![node];
    while let Some(ix) = pending.pop() {
        match arena.get(ix) {
            Some(NnfNode::Or(..)) => return true,
            Some(NnfNode::And(left, right)) => {
                pending.push(*left);
                pending.push(*right);
            }
            _ => {}
        }
    }
    false
}

/// Lean の `preferWholeGoal`。
fn prefer_whole_goal<S: super::steps::ActionSink>(
    context: &Context<'_>,
    goal: &Pred,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, Stop> {
    if !matches!(goal, Pred::And(..)) {
        return Ok(false);
    }
    let mut keys = Vec::new();
    pred_linear_keys(context.premise, &mut keys, PHASE, meter)?;
    let table = KeyTable::from_keys(keys, PHASE, meter)?;
    let mut arena = NnfArena::new();
    let Some(node) = normalize(&table, context.premise, false, &mut arena, PHASE, meter)? else {
        return Ok(false);
    };
    if has_disjunction(&arena, node) {
        return Ok(false);
    }
    if direct_proof(context, goal, meter)? {
        return Ok(false);
    }
    for part in conjuncts(goal, PHASE, meter)? {
        if direct_proof(context, &part, meter)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn nnf_weight(arena: &NnfArena, node: NnfIx) -> u64 {
    let mut total: u64 = 0;
    let mut pending = vec![node];
    while let Some(ix) = pending.pop() {
        total = total.saturating_add(1);
        if let Some(NnfNode::And(left, right) | NnfNode::Or(left, right)) = arena.get(ix) {
            pending.push(*left);
            pending.push(*right);
        }
    }
    total
}

/// Lean の `searchGoal`。前提と結論の否定の否定標準形を探す。
fn search_goal<S: super::steps::ActionSink>(
    context: &Context<'_>,
    goal: &Pred,
    visits: &mut Visits,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, Stop> {
    let mut keys = Vec::new();
    pred_linear_keys(context.premise, &mut keys, PHASE, meter)?;
    pred_linear_keys(goal, &mut keys, PHASE, meter)?;
    let table = KeyTable::from_keys(keys, PHASE, meter)?;
    let whole = Pred::And(
        Box::new(context.premise.clone()),
        Box::new(Pred::Not(Box::new(goal.clone()))),
    );
    let mut arena = NnfArena::new();
    let Some(node) = normalize(&table, &whole, false, &mut arena, PHASE, meter)? else {
        return Ok(false);
    };
    let fuel = nnf_weight(&arena, node).saturating_add(1);
    let mut facts = Facts::default();
    search(&arena, fuel, vec![node], &mut facts, None, visits, meter)
}

/// 枝の事実。線形の事実は数だけを持ち、符号付きの原子は後から対にする。
#[derive(Clone, Default)]
struct Facts {
    size: u64,
    literals: Vec<(Pred, bool)>,
}

enum Added {
    Linear(Linear),
    Literal(Pred, bool),
}

fn boolean_value(pred: &Pred) -> Option<(&Term, bool)> {
    match pred {
        Pred::Compare {
            sort: Sort::Boolean,
            op: Comparison::Eq,
            left,
            right: Term::Boolean(value),
        } => Some((left, *value)),
        Pred::True
        | Pred::False
        | Pred::Eq(..)
        | Pred::Le(..)
        | Pred::Lt(..)
        | Pred::Compare { .. }
        | Pred::FloatClass { .. }
        | Pred::DecimalRepresented(_)
        | Pred::CharactersIn { .. }
        | Pred::Member { .. }
        | Pred::ConstructorIs { .. }
        | Pred::DataEq(..)
        | Pred::And(..)
        | Pred::Or(..)
        | Pred::Not(_) => None,
    }
}

/// Lean の `appendFact`。足した事実が作る矛盾があるか。
fn append_fact<S: super::steps::ActionSink>(
    facts: &mut Facts,
    added: Added,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, Stop> {
    match added {
        Added::Linear(linear) => {
            facts.size = facts.size.saturating_add(1);
            Ok(linear.coefficients.iter().all(|c| *c == 0) && linear.bound < 0)
        }
        Added::Literal(atom, negative) => {
            let mut conflict = false;
            let mut boolean = false;
            for (old, old_negative) in &facts.literals {
                if negative != *old_negative && pred_eq(old, &atom, PHASE, meter)? {
                    conflict = true;
                    break;
                }
                if !negative
                    && !*old_negative
                    && !boolean
                    && let (Some((t, b)), Some((u, c))) = (boolean_value(old), boolean_value(&atom))
                    && b != c
                    && term_eq(t, u, PHASE, meter)?
                {
                    boolean = true;
                }
            }
            facts.size = facts.size.saturating_add(1);
            facts.literals.push((atom, negative));
            Ok(conflict || boolean)
        }
    }
}

/// Lean の `closedConflict`。
fn closed_conflict<S: super::steps::ActionSink>(
    facts: &Facts,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, Stop> {
    for (atom, negative) in &facts.literals {
        let goal = if *negative {
            atom.clone()
        } else {
            Pred::Not(Box::new(atom.clone()))
        };
        if closed_true(&goal, PHASE, meter)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Lean の `search`。一節点を訪ねるごとに一歩を数える。
fn search<S: super::steps::ActionSink>(
    arena: &NnfArena,
    fuel: u64,
    todo: Vec<NnfIx>,
    shared: &mut Facts,
    added: Option<Added>,
    visits: &mut Visits,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, Stop> {
    if fuel == 0 {
        return Ok(false);
    }
    visits.visit()?;
    let mut facts = shared.clone();
    if let Some(added) = added
        && append_fact(&mut facts, added, meter)?
    {
        return Ok(true);
    }
    let mut todo = todo;
    let Some(head) = todo.first().copied() else {
        return closed_conflict(&facts, meter);
    };
    let rest: Vec<NnfIx> = todo.drain(1..).collect();
    let next = fuel.saturating_sub(1);
    match arena.get(head) {
        Some(NnfNode::Falsity) => Ok(true),
        Some(NnfNode::Truth) => search(arena, next, rest, &mut facts, None, visits, meter),
        Some(NnfNode::And(left, right)) => {
            let mut items = vec![*left, *right];
            items.extend(rest);
            search(arena, next, items, &mut facts, None, visits, meter)
        }
        Some(NnfNode::Or(left, right)) => {
            let mut first = vec![*left];
            first.extend(rest.iter().copied());
            if !search(arena, next, first, &mut facts, None, visits, meter)? {
                return Ok(false);
            }
            let mut second = vec![*right];
            second.extend(rest);
            search(arena, next, second, &mut facts, None, visits, meter)
        }
        Some(NnfNode::Linear(linear)) => {
            let linear = linear.clone();
            search(
                arena,
                next,
                rest,
                &mut facts,
                Some(Added::Linear(linear)),
                visits,
                meter,
            )
        }
        Some(NnfNode::Literal { atom, negative }) => {
            let added = Added::Literal(atom.clone(), *negative);
            search(arena, next, rest, &mut facts, Some(added), visits, meter)
        }
        None => Err(Stop::Unsupported),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::refine::TermVar;

    fn atom(index: u32) -> Pred {
        Pred::Compare {
            sort: Sort::Boolean,
            op: Comparison::Eq,
            left: Term::Var(TermVar::Bound(index)),
            right: Term::Boolean(true),
        }
    }

    fn query(premises: Vec<Pred>, goal: Pred) -> LogicQuery {
        LogicQuery {
            premises,
            goal,
            sorts: Default::default(),
        }
    }

    #[test]
    fn direct_conjuncts_count_one_visit_per_split() {
        // Lean の `proveGoal`: 前提に在る項は訪問に数えず、連言を分けるごとに一歩を数える。
        let goal = Pred::And(Box::new(atom(0)), Box::new(atom(1)));
        let q = query(vec![atom(0), atom(1)], goal);
        assert_eq!(automatic(&q, 10), AutomaticOutcome::Proved { used: 1 });
        assert_eq!(automatic(&q, 0), AutomaticOutcome::Exhausted);
        assert_eq!(
            automatic(&query(vec![atom(0)], atom(0)), 0),
            AutomaticOutcome::Proved { used: 0 }
        );
    }

    #[test]
    fn refutation_search_closes_opposite_atoms() {
        // 前提 `a`、結論 `a or b` は直接に示せず、反証の探索（`searchGoal`）が節点を数える。
        let goal = Pred::Or(Box::new(atom(0)), Box::new(atom(1)));
        let q = query(vec![atom(0)], goal);
        assert!(matches!(
            automatic(&q, 100),
            AutomaticOutcome::Proved { .. }
        ));
        assert_eq!(
            automatic(&query(vec![atom(1)], atom(0)), 100),
            AutomaticOutcome::Rejected
        );
    }

    #[test]
    fn refutation_search_count_matches_lean() {
        // 抜ける `or` の q と同じく、選言の前提から連言を示す照会。連言を分けて各項を反証の
        // 探索で示す。訪問の数は、形式化の `ProofSearchExamples` が同じ前提と結論で
        // `CheckPropositional.automatic` の `actions.length` として確かめる数と同じである。
        let premises = vec![
            Pred::Or(
                Box::new(Pred::And(Box::new(atom(0)), Box::new(atom(1)))),
                Box::new(atom(2)),
            ),
            Pred::Not(Box::new(atom(2))),
        ];
        let goal = Pred::And(Box::new(atom(0)), Box::new(atom(1)));
        let q = query(premises.clone(), goal.clone());
        assert_eq!(automatic(&q, 100), AutomaticOutcome::Proved { used: 25 });
        // 一つの選言を結論にする照会は、結論全体を反証の探索に渡す。
        let whole = query(premises, Pred::Or(Box::new(atom(0)), Box::new(atom(2))));
        assert_eq!(
            automatic(&whole, 100),
            AutomaticOutcome::Proved { used: 13 }
        );
        assert_eq!(automatic(&whole, 12), AutomaticOutcome::Exhausted);
    }
}
