//! 応答器が照会の前提を目標から辿れるものに絞って解き、できた証明書を元の前提に対する
//! 証明書へ持ち上げる処理。
//!
//! Lean の照会は、範囲にある束縛の事実を全て前提に持つ。証明器は前提の連言を全て読み、
//! 鍵の表（前提の鍵を重複を含めて並べた列）の幅の係数の列を事実ごとに読むので、手数が
//! 前提の数の二乗程度で増える。応答器は、目標の変数から変数を共有する前提を深さ
//! [`DEPTH`] まで辿って絞った照会を先に解き、証明できたら証明書を持ち上げる。証明できな
//! ければ、呼ぶ側が全ての前提で解き直す。持ち上げた証明書は元の前提と目標に対する
//! 証明書であり、Lean の検査器は元の前提で検査する。計上の規範は実際に行った基本操作を
//! 数えることであり、探索の仕方は定めない（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
//! 絞った試行と持ち上げの仕事は、呼ぶ側が操作列に足す。持ち上げた証明書を元の前提で
//! 検査器に通す確かめは、応答器の中の安全の確かめとして数えない計上器で走らせ、操作列に
//! 入れない。比較の応答器の操作列は、この確かめの仕事を含まない。Lean は操作列の計上の
//! 整合と上限の内であることを照合し（BenitoiteFormal の `Benitoite/Release/Refinement/ProofContract.lean`
//! の `checkAccounted`）、同じ証明書を元の前提で検査するので、判定と P1 は変わらない。
//! 変わりうるのは、使った手数が本番の上限を超える照会の数（`aboveProductionLimit`）だけである。
use benitoite_core::proof::certificate::{
    CertIx, CertificateNode, CertificateTree, CheckFailure, EqIx, EqNode, Linear, LinearStep,
    RefIx, RefutationNode,
};
use benitoite_core::proof::keys::{KeyTable, certificate_keys, of_conjuncts};
use benitoite_core::proof::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use benitoite_core::types::refine::{Pred, Term, TermVar};
use std::collections::BTreeSet;

/// 目標の変数から前提を辿る深さ。
///
/// 束縛の連なりでは、目標の変数の右辺の関係（深さ 1）と、その右辺の変数の篩
/// （深さ 2）があれば証明できる。深さ 1 では証明できない。
pub(super) const DEPTH: usize = 2;

/// 書き出しの段の仕事として数える。
const PHASE: Phase = Phase::WriteCertificate;

/// 絞り込みの計画。
pub(super) struct Plan {
    /// 残す前提の番号（昇順）。
    pub(super) kept: Vec<usize>,
    /// 前提ごとの、否定標準形の連言を読み切る節の数（`eq` は不等式二つの連言で 3、
    /// `le`・`lt` は 1）。
    sizes: Vec<usize>,
}

/// 絞り込みを試すかを決める。前提と目標が全て整数の線形の原子（`eq`・`le`・`lt` で、
/// 項が変数・整数・和・符号の反転・定数倍だけ）であり、絞ると前提が減るときだけ計画を
/// 返す。その他の形は、証明書の節の形を確かめていないので絞らない。
pub(super) fn plan(premises: &[Pred], goal: &Pred) -> Option<Plan> {
    let mut sizes = Vec::with_capacity(premises.len());
    let mut variables = Vec::with_capacity(premises.len());
    for premise in premises {
        let (size, vars) = linear_atom(premise)?;
        sizes.push(size);
        variables.push(vars);
    }
    let (_, mut reached) = linear_atom(goal)?;
    let mut keep = vec![false; premises.len()];
    for _ in 0..DEPTH {
        let mut next = reached.clone();
        for (slot, vars) in keep.iter_mut().zip(&variables) {
            if !*slot && (vars.is_empty() || !vars.is_disjoint(&reached)) {
                *slot = true;
                next.extend(vars.iter().cloned());
            }
        }
        reached = next;
    }
    let kept: Vec<usize> = keep
        .iter()
        .enumerate()
        .filter_map(|(index, keep)| keep.then_some(index))
        .collect();
    (kept.len() < premises.len()).then_some(Plan { kept, sizes })
}

/// 線形の原子なら、連言を読み切る節の数と変数の集合を返す。
fn linear_atom(pred: &Pred) -> Option<(usize, BTreeSet<TermVar>)> {
    let mut vars = BTreeSet::new();
    if let Pred::Eq(left, right) = pred {
        linear_term(left, &mut vars)?;
        linear_term(right, &mut vars)?;
        return Some((3, vars));
    }
    if let Pred::Le(left, right) | Pred::Lt(left, right) = pred {
        linear_term(left, &mut vars)?;
        linear_term(right, &mut vars)?;
        return Some((1, vars));
    }
    None
}

fn linear_term(term: &Term, vars: &mut BTreeSet<TermVar>) -> Option<()> {
    let mut pending = vec![term];
    while let Some(term) = pending.pop() {
        if let Term::Var(var) = term {
            vars.insert(var.clone());
        } else if let Term::Add(left, right) = term {
            pending.push(left);
            pending.push(right);
        } else if let Term::Neg(argument) | Term::Scale(_, argument) = term {
            pending.push(argument);
        } else if !matches!(term, Term::Integer(_)) {
            return None;
        }
    }
    Some(())
}

/// 絞った前提で作った証明書を、元の前提と目標に対する証明書に持ち上げる。
///
/// 証明書の先頭は、前提と否定した目標の連言を読む `consume`、前提の右に入れ子の連言の
/// 節と各前提の原子を読む `consume` の連なりである。この連なりを元の前提の連言の形に
/// 組み直し、捨てた前提を `discardTodo` で飛ばす。捨てた前提は事実にならないので、
/// 事実の番号は変わらない。線形式の係数の列は、元の前提の鍵の表の位置へ移す。形が
/// 合わないときは `None` を返し、呼ぶ側が全ての前提で解き直す。
pub(super) fn lift<S: ActionSink>(
    sliced: &CertificateTree,
    plan: &Plan,
    premises: &[Pred],
    goal: &Pred,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<CertificateTree>, ProofStop> {
    let Some(parts) = Parts::read(sliced, meter)? else {
        return Ok(None);
    };
    let Some(&CertificateNode::Refute(top)) = parts.certificates.first() else {
        return Ok(None);
    };
    if parts.certificates.len() != 1 || !parts.equalities.is_empty() {
        return Ok(None);
    }
    // 絞った証明書の先頭の連なりの長さ。前提が無ければ真を読む一つ。
    let mut lead: usize = 1;
    match plan.kept.len().checked_sub(1) {
        None => lead = lead.saturating_add(1),
        Some(spine) => {
            lead = lead.saturating_add(spine);
            for index in &plan.kept {
                lead = lead.saturating_add(*plan.sizes.get(*index).ok_or(ProofStop::Malformed)?);
            }
        }
    }
    let mut tail = top;
    for _ in 0..lead {
        match parts.refutation(tail) {
            Some(RefutationNode::Consume(next)) => tail = *next,
            Some(_) | None => return Ok(None),
        }
    }
    // 先頭の連なりの節は全て tail の祖先なので tail より後ろにあり、tail 以前の節は
    // tail の部分木である。節の数がその和に合わなければ形が違う。
    let tail_end = usize::try_from(tail.0).map_err(|_| ProofStop::Malformed)?;
    if tail_end
        .checked_add(1)
        .and_then(|count| count.checked_add(lead))
        != Some(parts.refutations.len())
    {
        return Ok(None);
    }

    let Some(map) = key_map(sliced, plan, premises, goal, meter)? else {
        return Ok(None);
    };
    let mut refutations = Vec::with_capacity(parts.refutations.len());
    for node in parts.refutations.iter().take(tail_end.saturating_add(1)) {
        meter.work(PHASE, Operation::Node)?;
        let Some(node) = map.node(node, meter)? else {
            return Ok(None);
        };
        refutations.push(node);
    }
    let kept: BTreeSet<usize> = plan.kept.iter().copied().collect();
    let mut next = tail;
    for index in (0..premises.len()).rev() {
        if kept.contains(&index) {
            for _ in 0..*plan.sizes.get(index).ok_or(ProofStop::Malformed)? {
                next = push(RefutationNode::Consume(next), &mut refutations, meter)?;
            }
        } else {
            next = push(RefutationNode::DiscardTodo(next), &mut refutations, meter)?;
        }
        if index
            .checked_add(1)
            .is_some_and(|after| after < premises.len())
        {
            next = push(RefutationNode::Consume(next), &mut refutations, meter)?;
        }
    }
    let top = push(RefutationNode::Consume(next), &mut refutations, meter)?;
    let tree = CertificateTree::from_parts(
        refutations,
        vec![CertificateNode::Refute(top)],
        Vec::new(),
        CertIx(0),
        meter,
    )?;
    Ok(tree.ok())
}

/// 反証の節を末尾に足し、その番号を返す。
fn push<S: ActionSink>(
    node: RefutationNode,
    refutations: &mut Vec<RefutationNode>,
    meter: &mut StepMeter<'_, S>,
) -> Result<RefIx, ProofStop> {
    meter.work(PHASE, Operation::Node)?;
    let index = u32::try_from(refutations.len()).map_err(|_| ProofStop::Malformed)?;
    refutations.push(node);
    Ok(RefIx(index))
}

/// 証明書の木の三つの配列の写し。
struct Parts {
    refutations: Vec<RefutationNode>,
    certificates: Vec<CertificateNode>,
    equalities: Vec<EqNode>,
}

impl Parts {
    fn read<S: ActionSink>(
        tree: &CertificateTree,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Option<Self>, ProofStop> {
        // 根が唯一の証明書の節でない木は持ち上げない（呼ぶ側が節の数も確かめる）。
        if tree.root() != Some(CertIx(0)) {
            return Ok(None);
        }
        let mut parts = Self {
            refutations: Vec::new(),
            certificates: Vec::new(),
            equalities: Vec::new(),
        };
        let mut index: u32 = 0;
        while let Some(node) = tree.refutation(RefIx(index)) {
            meter.work(PHASE, Operation::Node)?;
            parts.refutations.push(node.clone());
            index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
        }
        index = 0;
        while let Some(node) = tree.certificate(CertIx(index)) {
            meter.work(PHASE, Operation::Node)?;
            parts.certificates.push(node.clone());
            index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
        }
        index = 0;
        while let Some(node) = tree.equality(EqIx(index)) {
            meter.work(PHASE, Operation::Node)?;
            parts.equalities.push(node.clone());
            index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
        }
        Ok(Some(parts))
    }

    fn refutation(&self, index: RefIx) -> Option<&RefutationNode> {
        self.refutations.get(usize::try_from(index.0).ok()?)
    }
}

/// 絞った前提の鍵の表の位置から、元の前提の鍵の表の位置への対応。
struct KeyMap {
    /// 絞った表の位置ごとの、元の表の位置。最初に現れる位置でない鍵は `None`。
    targets: Vec<Option<u32>>,
    /// 元の表の幅。
    width: usize,
}

fn key_map<S: ActionSink>(
    sliced: &CertificateTree,
    plan: &Plan,
    premises: &[Pred],
    goal: &Pred,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<KeyMap>, ProofStop> {
    let mut kept = Vec::with_capacity(plan.kept.len());
    for index in &plan.kept {
        kept.push(premises.get(*index).ok_or(ProofStop::Malformed)?.clone());
    }
    let sub = of_conjuncts(kept, PHASE, meter)?;
    let full = of_conjuncts(premises.to_vec(), PHASE, meter)?;
    let Some(sub_keys) = keys(&sub, goal, sliced, meter)? else {
        return Ok(None);
    };
    let Some(full_keys) = keys(&full, goal, sliced, meter)? else {
        return Ok(None);
    };
    let mut targets = Vec::with_capacity(usize::try_from(sub_keys.len()).unwrap_or(0));
    for position in 0..sub_keys.len() {
        let Some(term) = sub_keys.get(position) else {
            return Ok(None);
        };
        if sub_keys.lookup(term, PHASE, meter)? != Some(position) {
            targets.push(None);
            continue;
        }
        let Some(target) = full_keys.lookup(term, PHASE, meter)? else {
            return Ok(None);
        };
        targets.push(Some(target));
    }
    let width = usize::try_from(full_keys.len()).map_err(|_| ProofStop::Malformed)?;
    Ok(Some(KeyMap { targets, width }))
}

/// 証明書の鍵の表（前提の鍵・目標の鍵・葉の鍵の順）。証明書の形の誤りは `None`。
fn keys<S: ActionSink>(
    premise: &Pred,
    goal: &Pred,
    tree: &CertificateTree,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<KeyTable>, ProofStop> {
    match certificate_keys(premise, goal, tree, PHASE, meter) {
        Ok(table) => Ok(Some(table)),
        Err(CheckFailure::Stopped(stop)) => Err(stop),
        Err(CheckFailure::Malformed(_)) => Ok(None),
    }
}

impl KeyMap {
    /// 反証の節の線形式と鍵の番号を元の表へ移す。補題の葉を持つ節は持ち上げない。
    fn node<S: ActionSink>(
        &self,
        node: &RefutationNode,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Option<RefutationNode>, ProofStop> {
        Ok(match node {
            RefutationNode::Derive(step, next) => {
                let step = match step {
                    LinearStep::Combine { terms, expected } => {
                        let Some(expected) = self.linear(expected, meter)? else {
                            return Ok(None);
                        };
                        LinearStep::Combine {
                            terms: terms.clone(),
                            expected,
                        }
                    }
                    LinearStep::Round {
                        source,
                        divisor,
                        expected,
                    } => {
                        let Some(expected) = self.linear(expected, meter)? else {
                            return Ok(None);
                        };
                        LinearStep::Round {
                            source: *source,
                            divisor: *divisor,
                            expected,
                        }
                    }
                };
                Some(RefutationNode::Derive(step, *next))
            }
            RefutationNode::Split {
                key,
                cut,
                left,
                right,
            } => {
                let target = usize::try_from(*key)
                    .ok()
                    .and_then(|key| self.targets.get(key).copied().flatten());
                target.map(|key| RefutationNode::Split {
                    key,
                    cut: *cut,
                    left: *left,
                    right: *right,
                })
            }
            RefutationNode::Consume(_)
            | RefutationNode::Cases(..)
            | RefutationNode::CloseLinear(_)
            | RefutationNode::CloseAtom { .. }
            | RefutationNode::DiscardTodo(_)
            | RefutationNode::DiscardFact(..) => Some(node.clone()),
            RefutationNode::Builtin(..) => None,
        })
    }

    fn linear<S: ActionSink>(
        &self,
        linear: &Linear,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<Option<Linear>, ProofStop> {
        if linear.coefficients.len() != self.targets.len() {
            return Ok(None);
        }
        let width = u64::try_from(self.width).map_err(|_| ProofStop::Malformed)?;
        meter.work_many(PHASE, Operation::Element, width)?;
        let mut coefficients = vec![0_i128; self.width];
        for (coefficient, target) in linear.coefficients.iter().zip(&self.targets) {
            if *coefficient == 0 {
                continue;
            }
            let Some(target) = target else {
                return Ok(None);
            };
            let Some(slot) = usize::try_from(*target)
                .ok()
                .and_then(|target| coefficients.get_mut(target))
            else {
                return Ok(None);
            };
            let Some(sum) = slot.checked_add(*coefficient) else {
                return Ok(None);
            };
            *slot = sum;
        }
        Ok(Some(Linear {
            coefficients,
            bound: linear.bound,
        }))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::indexing_slicing, clippy::panic)]

    use super::*;
    use benitoite_core::proof::certificate::{BuiltinLemma, PreparedLeaf};
    use benitoite_core::proof::decide::decide_recorded;
    use benitoite_core::proof::kernel::check_certificate;
    use benitoite_core::proof::outcome::Decision;
    use benitoite_core::proof::query::{LogicQuery, StepLimit, VarSorts};
    use benitoite_core::proof::steps::{NoRecord, with_meter};
    use benitoite_core::types::refine::Sort;

    fn var(index: u32) -> Term {
        Term::Var(TermVar::Bound(index))
    }

    fn plus_one(index: u32) -> Term {
        Term::Add(Box::new(var(index)), Box::new(Term::Integer(1)))
    }

    /// 前提を絞って解き、持ち上げた証明書が元の前提と目標で検査器を通ることを確かめる。
    fn lift_and_check(premises: &[Pred], goal: &Pred, kept: &[usize]) {
        let plan = plan(premises, goal).expect("the premises are sliced");
        assert_eq!(plan.kept, kept);
        let mut sorts = VarSorts::new();
        for index in 0..4 {
            sorts
                .insert(TermVar::Bound(index), Sort::Integer)
                .expect("sort");
        }
        let sub = LogicQuery {
            premises: kept.iter().map(|index| premises[*index].clone()).collect(),
            goal: goal.clone(),
            sorts,
        };
        let (outcome, _) = decide_recorded(&sub, StepLimit::default_limit(), NoRecord)
            .expect("valid sliced query");
        let Decision::Proved { certificate } = outcome.decision else {
            panic!("the sliced query is provable");
        };
        let (lifted, _, _) = with_meter(1_000_000, NoRecord, |meter| {
            lift(&certificate, &plan, premises, goal, meter)
        });
        let lifted = lifted
            .expect("lifting work")
            .expect("a liftable certificate");
        let (checked, _, _) = with_meter(1_000_000, NoRecord, |meter| {
            check_certificate(premises, goal, &lifted, meter)
        });
        assert!(checked.is_ok(), "{checked:?}");
    }

    #[test]
    fn no_kept_premise_lifts_to_discarding_every_premise() {
        // 目標 x0 < x0 + 1 は前提なしで示せ、x1・x2 の前提は目標から辿れない。
        let premises = [
            Pred::Le(var(1), Term::Integer(5)),
            Pred::Eq(var(2), plus_one(1)),
        ];
        lift_and_check(&premises, &Pred::Lt(var(0), plus_one(0)), &[]);
    }

    #[test]
    fn first_and_last_premises_are_discarded() {
        let premises = [
            Pred::Le(var(2), Term::Integer(5)),
            Pred::Eq(var(0), plus_one(1)),
            Pred::Lt(Term::Integer(0), var(1)),
            Pred::Eq(var(3), plus_one(2)),
        ];
        lift_and_check(&premises, &Pred::Lt(Term::Integer(0), var(0)), &[1, 2]);
    }

    #[test]
    fn split_keys_and_coefficients_move_to_the_full_key_table() {
        let map = KeyMap {
            targets: vec![Some(2), None, Some(0)],
            width: 3,
        };
        let (moved, _, _) = with_meter(100, NoRecord, |meter| {
            let split = map.node(
                &RefutationNode::Split {
                    key: 0,
                    cut: 4,
                    left: RefIx(0),
                    right: RefIx(1),
                },
                meter,
            )?;
            let unmapped = map.node(
                &RefutationNode::Split {
                    key: 1,
                    cut: 4,
                    left: RefIx(0),
                    right: RefIx(1),
                },
                meter,
            )?;
            let derive = map.node(
                &RefutationNode::Derive(
                    LinearStep::Combine {
                        terms: vec![(0, 1)],
                        expected: Linear {
                            coefficients: vec![5, 0, 7],
                            bound: -1,
                        },
                    },
                    RefIx(0),
                ),
                meter,
            )?;
            Ok::<_, ProofStop>((split, unmapped, derive))
        });
        let (split, unmapped, derive) = moved.expect("mapping work");
        assert_eq!(
            split,
            Some(RefutationNode::Split {
                key: 2,
                cut: 4,
                left: RefIx(0),
                right: RefIx(1),
            })
        );
        assert_eq!(unmapped, None);
        assert_eq!(
            derive,
            Some(RefutationNode::Derive(
                LinearStep::Combine {
                    terms: vec![(0, 1)],
                    expected: Linear {
                        coefficients: vec![7, 0, 5],
                        bound: -1,
                    },
                },
                RefIx(0),
            ))
        );
    }

    #[test]
    fn lemma_leaves_are_not_lifted() {
        let map = KeyMap {
            targets: Vec::new(),
            width: 0,
        };
        let leaf = PreparedLeaf {
            predicate: Pred::True,
            lemma: BuiltinLemma::Closed,
            arguments: Vec::new(),
            references: Vec::new(),
        };
        let (moved, _, _) = with_meter(100, NoRecord, |meter| {
            map.node(&RefutationNode::Builtin(Box::new(leaf), RefIx(0)), meter)
        });
        assert_eq!(moved.expect("mapping work"), None);
    }
}
