//! Lean の `CertificateKernel.refute` の反証の検査（設計書 01-12「Core calculus
//! formalization with refinements」）。
//!
//! 反証の九規則は、枝の状態（`super::branch`）の上に置く。規則が読む待ちと
//! 事実の並びは枝の状態が持ち、規則ごとの遷移はこのモジュールが持つ。
//!
//! Lean の `refute` は証明書の木を再帰で辿り、子の枝へ同じ待ちと事実の並びを
//! 渡す。このモジュールは節の番号を明示の積み重ねで辿り、二つの子を持つ規則
//! （`cases`・`split`）の左の枝を調べ終えたところで枝の状態を印へ戻してから
//! 右の枝を調べる。子が一つだけの規則には後処理が無いので、節ごとの枠を積まず、
//! 結果をそのまま親の規則へ返す（設計書 02-01「Function calls and the language implementation
//! stack」）。
//!
//! 枝の状態は枝ごとに複製せず、一本の配列と取り消しの記録で持つ。二つの子を持つ
//! 規則は左の枝へ入る前の印を続きに積み、左の枝が閉じたら印へ戻してから右の枝を
//! 準備するので、枝の数だけ待ちと事実を写さない。
//! 規則の仕事は一節を読むごとに `Operation::Node`、事実と待ちの変更は枝の状態が
//! `Cleanup::RollbackEntry` の予約として数え、線形の導出・葉の検査・正規化は
//! それぞれの関数が数える。計上が尽きたときは、その操作を行わずに
//! `CheckFailure::Stopped(ProofStop::StepsExhausted)` を返す。

use super::super::builtin::check_raw;
use super::super::certificate::{
    CertificateTree, CheckFailure, Linear, Malformation, RefIx, RefutationNode,
};
use super::super::coefficient::{Binary, CoefficientFailure, binary, neg};
use super::super::keys::KeyTable;
use super::super::linear_step::check_linear_step;
use super::super::nnf::{NnfArena, NnfIx, NnfNode, key_coefficients, nnf_to_pred, normalize};
use super::super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::super::term::pred_eq;
use super::branch::{Branch, Mark};
use crate::types::refine::Pred;

/// 反証の検査の段。証明書の検査はこの段で数える。
const PHASE: Phase = Phase::CheckCertificate;

/// 証明書の不正を返す。
fn malformed(reason: Malformation) -> CheckFailure {
    CheckFailure::Malformed(reason)
}

/// 計上の停止を証明書の検査の失敗へ写す。
///
/// `ProofStop::Malformed` は枝の状態か配列の不変条件が破れたことを表し、通常の
/// 入力では届かない。停止の理由は steps の超過・係数の表現外・不正の三つを区別
/// するので（設計書 01-12「Refinement coefficients and primitive-operation accounting」）、証明書の不正として返す。
fn stopped(reason: Malformation, stop: ProofStop) -> CheckFailure {
    match stop {
        ProofStop::Malformed => malformed(reason),
        ProofStop::StepsExhausted | ProofStop::CoefficientRepresentation => {
            CheckFailure::Stopped(stop)
        }
    }
}

/// 二つの子を持つ規則の、左の枝を調べ終えた後の続き。
///
/// 左の枝の変更を印へ戻した後、規則の右の枝の準備をして右の子を調べる。
/// 右の枝を調べ終えたときの後始末は、親の規則の印（又は入口の印）が行う。
enum Continuation {
    /// `cases` の右の枝。待ちの先頭の選言を読み直し、右の節を先頭へ足す。
    CasesRight {
        /// 規則を適用する前の枝の印。
        mark: Mark,
        /// 規則を適用する前の NNF の配列の長さ。
        arena: u32,
        /// 右の枝の節。
        right: RefIx,
        /// 選言の右の節。
        right_todo: NnfIx,
    },
    /// `split` の右の枝。右の切断の線形式を事実へ足す。
    SplitRight {
        /// 規則を適用する前の枝の印。
        mark: Mark,
        /// 規則を適用する前の NNF の配列の長さ。
        arena: u32,
        /// 右の枝の節。
        right: RefIx,
        /// 分枝する鍵の番号。
        key: u32,
        /// 分枝の切断点。
        cut: i128,
    },
}

/// `CertificateKernel.refute keys [start] [] r`。
///
/// 待ちを `[start]`、事実を空から始め、反証の節を根から辿る。全ての枝が閉じれば
/// `Ok(())`、規則に合わない節は `Malformed`、計上の停止は `Stopped` で返す。
/// 入口の NNF の配列の長さを覚え、終わりにそこへ戻す。枝の状態も入口へ戻す。
pub fn refute<'id, S: ActionSink>(
    keys: &KeyTable,
    start: NnfIx,
    arena: &mut NnfArena,
    tree: &CertificateTree,
    root: RefIx,
    meter: &mut StepMeter<'id, S>,
) -> Result<(), CheckFailure> {
    let arena_base = arena.len();
    let mut branch: Branch<'id> = Branch::new();
    let base = branch.enter();
    // 待ちの初期の並び `[start]` を作る。生成と後始末は枝の状態が予約で数える。
    branch
        .push_todo(start, meter)
        .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;

    let result = walk(keys, arena, tree, root, &mut branch, meter);

    // 成功しても失敗しても、枝の状態を入口へ戻す。失敗の理由を残すため、失敗の
    // 経路では後始末の停止を捨てる（受理へは進まない）。
    match result {
        Ok(()) => {
            branch
                .leave(base, meter)
                .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
            arena
                .truncate(arena_base, PHASE, meter)
                .map_err(|stop| stopped(Malformation::FactOutOfRange, stop))?;
            Ok(())
        }
        Err(failure) => {
            // 失敗の理由を残すため、後始末の停止は捨てる（受理へは進まない）。
            let _branch_cleanup = branch.leave(base, meter);
            let _arena_cleanup = arena.truncate(arena_base, PHASE, meter);
            Err(failure)
        }
    }
}

/// 反証の節を、明示の積み重ねで辿る。
///
/// 一つの子を持つ規則は、子を調べた結果をそのまま返す。二つの子を持つ規則は、
/// 左の枝を調べる前に続きを積み、左の枝が閉じたら印へ戻して右の枝を調べる。
/// 枝が閉じたときは、積んだ続きを新しい順に読む。続きが無ければ根の反証が
/// 閉じたことを表す。
fn walk<'id, S: ActionSink>(
    keys: &KeyTable,
    arena: &mut NnfArena,
    tree: &CertificateTree,
    root: RefIx,
    branch: &mut Branch<'id>,
    meter: &mut StepMeter<'id, S>,
) -> Result<(), CheckFailure> {
    let mut continuations: Vec<Continuation> = Vec::new();
    let mut current = root;
    loop {
        // 反証の節を一つ読む仕事を、読む直前に数える。
        meter
            .work(PHASE, Operation::Node)
            .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
        let Some(node) = tree.refutation(current) else {
            return Err(malformed(Malformation::CrossReferenceOutOfRange));
        };
        match node {
            RefutationNode::Consume(next) => {
                let Some(head) = branch.todo_head() else {
                    return Err(malformed(Malformation::EmptyTodo));
                };
                let Some(head_node) = arena.get(head) else {
                    return Err(malformed(Malformation::WrongTodoShape));
                };
                match head_node {
                    // 真は待ちから捨てて続ける。
                    NnfNode::Truth => {
                        branch
                            .pop_todo(meter)
                            .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                        current = *next;
                    }
                    // 偽は待ちに残したまま枝を閉じる（Lean の `.falsity :: _ => true`）。
                    NnfNode::Falsity => {
                        match proceed(keys, arena, &mut continuations, branch, meter)? {
                            Some(next) => current = next,
                            None => return Ok(()),
                        }
                    }
                    // 線形と原子は事実の末尾へ移す。
                    NnfNode::Linear(_) | NnfNode::Literal { .. } => {
                        branch
                            .pop_todo(meter)
                            .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                        branch
                            .push_fact(head, meter)
                            .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                        current = *next;
                    }
                    // 連言は待ちの先頭で二つに分ける。
                    NnfNode::And(left, right) => {
                        branch
                            .pop_todo(meter)
                            .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                        branch
                            .push_todo(*right, meter)
                            .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                        branch
                            .push_todo(*left, meter)
                            .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                        current = *next;
                    }
                    // 選言は consume では読めない。
                    NnfNode::Or(..) => return Err(malformed(Malformation::WrongTodoShape)),
                }
            }
            RefutationNode::Cases(left, right) => {
                let Some(head) = branch.todo_head() else {
                    return Err(malformed(Malformation::EmptyTodo));
                };
                let Some(NnfNode::Or(left_todo, right_todo)) = arena.get(head) else {
                    return Err(malformed(Malformation::WrongTodoShape));
                };
                let mark = branch.enter();
                let arena_mark = arena.len();
                branch
                    .pop_todo(meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                branch
                    .push_todo(*left_todo, meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                continuations.push(Continuation::CasesRight {
                    mark,
                    arena: arena_mark,
                    right: *right,
                    right_todo: *right_todo,
                });
                current = *left;
            }
            RefutationNode::Derive(step, next) => {
                let linear =
                    check_linear_step(keys.len(), branch.facts(), arena, step, PHASE, meter)?;
                let added = arena
                    .push(NnfNode::Linear(linear), PHASE, meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                branch
                    .push_fact(added, meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                current = *next;
            }
            RefutationNode::CloseLinear(index) => {
                let Some(fact) = branch.fact(*index) else {
                    return Err(malformed(Malformation::FactOutOfRange));
                };
                let Some(fact_node) = arena.get(fact) else {
                    return Err(malformed(Malformation::FactOutOfRange));
                };
                let NnfNode::Linear(linear) = fact_node else {
                    return Err(malformed(Malformation::WrongFactKind));
                };
                // 係数が全て零であることを、一要素ずつ確かめる。Lean の
                // `l.coefficients = List.replicate l.coefficients.length 0` に当たる。
                for coefficient in &linear.coefficients {
                    meter
                        .work(PHASE, Operation::CompareWord)
                        .map_err(|stop| stopped(Malformation::NotContradiction, stop))?;
                    if *coefficient != 0 {
                        return Err(malformed(Malformation::NotContradiction));
                    }
                }
                if linear.bound >= 0 {
                    return Err(malformed(Malformation::NotContradiction));
                }
                match proceed(keys, arena, &mut continuations, branch, meter)? {
                    Some(next) => current = next,
                    None => return Ok(()),
                }
            }
            RefutationNode::CloseAtom { positive, negative } => {
                let Some(positive_fact) = branch.fact(*positive) else {
                    return Err(malformed(Malformation::FactOutOfRange));
                };
                let Some(negative_fact) = branch.fact(*negative) else {
                    return Err(malformed(Malformation::FactOutOfRange));
                };
                let (Some(positive_node), Some(negative_node)) =
                    (arena.get(positive_fact), arena.get(negative_fact))
                else {
                    return Err(malformed(Malformation::FactOutOfRange));
                };
                let (
                    NnfNode::Literal {
                        atom: positive_atom,
                        negative: false,
                    },
                    NnfNode::Literal {
                        atom: negative_atom,
                        negative: true,
                    },
                ) = (positive_node, negative_node)
                else {
                    return Err(malformed(Malformation::WrongFactKind));
                };
                if !pred_eq(positive_atom, negative_atom, PHASE, meter)
                    .map_err(|stop| stopped(Malformation::AtomMismatch, stop))?
                {
                    return Err(malformed(Malformation::AtomMismatch));
                }
                match proceed(keys, arena, &mut continuations, branch, meter)? {
                    Some(next) => current = next,
                    None => return Ok(()),
                }
            }
            RefutationNode::Split {
                key,
                cut,
                left,
                right,
            } => {
                // 鍵の表に無い番号は、分枝を作らずに断る（Lean の `keys[key]?`）。
                if keys.get(*key).is_none() {
                    return Err(malformed(Malformation::KeyOutOfRange));
                }
                let mark = branch.enter();
                let arena_mark = arena.len();
                let left_fact = split_left(keys, *key, *cut, arena, meter)?;
                branch
                    .push_fact(left_fact, meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                continuations.push(Continuation::SplitRight {
                    mark,
                    arena: arena_mark,
                    right: *right,
                    key: *key,
                    cut: *cut,
                });
                current = *left;
            }
            RefutationNode::DiscardTodo(next) => {
                match branch
                    .pop_todo(meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?
                {
                    Some(_) => current = *next,
                    None => return Err(malformed(Malformation::EmptyTodo)),
                }
            }
            RefutationNode::DiscardFact(index, next) => {
                match branch
                    .remove_fact(*index, meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?
                {
                    // 番号は削除の前の並びに対する位置であり、削除の後は詰まる。
                    Some(_) => current = *next,
                    None => return Err(malformed(Malformation::FactOutOfRange)),
                }
            }
            RefutationNode::Builtin(leaf, next) => {
                // 葉は参照された事実だけを写す。事実の i 番目は、枝の事実の i 番目を
                // `nnf_to_pred` で述語へ写したものである（Lean の
                // `facts.map (NNF.toPred keys)` の i 番目）。範囲外は `Ok(None)`。
                let accepted = {
                    // 事実の並びだけを借り、枝の状態の寿命の印を閉包へ持ち込まない。
                    // 閉包を計上器の寿命について全域にするためである。
                    let facts = branch.facts();
                    let mut read =
                        |index: u32, m: &mut StepMeter<'_, S>| -> Result<Option<Pred>, ProofStop> {
                            let Ok(position) = usize::try_from(index) else {
                                return Ok(None);
                            };
                            let Some(fact) = facts.get(position) else {
                                return Ok(None);
                            };
                            nnf_to_pred(keys, arena, *fact, PHASE, m).map(Some)
                        };
                    check_raw(leaf, &mut read, PHASE, meter)
                        .map_err(|stop| stopped(Malformation::LeafRejected, stop))?
                };
                if !accepted {
                    return Err(malformed(Malformation::LeafRejected));
                }
                // 葉の述語を正の極性で正規化し、待ちの先頭へ足す（Lean の
                // `.builtin` の腕）。正規化できないときは断る。
                let normalized = normalize(keys, &leaf.predicate, false, arena, PHASE, meter)
                    .map_err(|stop| stopped(Malformation::NormalizeFailed, stop))?;
                let Some(added) = normalized else {
                    return Err(malformed(Malformation::NormalizeFailed));
                };
                branch
                    .push_todo(added, meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                current = *next;
            }
        }
    }
}

/// 一つの枝が閉じた後に、積んだ続きを新しい順に読む。
///
/// 続きがあれば、規則を適用する前の印へ枝を戻し、その規則の右の枝を準備して
/// 続ける節を返す。続きが無ければ `None` を返し、根の反証が閉じたことを表す。
fn proceed<'id, S: ActionSink>(
    keys: &KeyTable,
    arena: &mut NnfArena,
    continuations: &mut Vec<Continuation>,
    branch: &mut Branch<'id>,
    meter: &mut StepMeter<'id, S>,
) -> Result<Option<RefIx>, CheckFailure> {
    if let Some(continuation) = continuations.pop() {
        match continuation {
            Continuation::CasesRight {
                mark,
                arena: arena_mark,
                right,
                right_todo,
            } => {
                branch
                    .leave(mark, meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                arena
                    .truncate(arena_mark, PHASE, meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                // 印の状態では選言が待ちの先頭にある。右の枝のために読み直す。
                branch
                    .pop_todo(meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                branch
                    .push_todo(right_todo, meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                return Ok(Some(right));
            }
            Continuation::SplitRight {
                mark,
                arena: arena_mark,
                right,
                key,
                cut,
            } => {
                branch
                    .leave(mark, meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                arena
                    .truncate(arena_mark, PHASE, meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                let added = split_right(keys, key, cut, arena, meter)?;
                branch
                    .push_fact(added, meter)
                    .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
                return Ok(Some(right));
            }
        }
    }
    Ok(None)
}

/// `split` の左の枝に足す線形式 `Σ 1·鍵[key] ≤ cut`（Lean の `splitLeft`）。
fn split_left<S: ActionSink>(
    keys: &KeyTable,
    key: u32,
    cut: i128,
    arena: &mut NnfArena,
    meter: &mut StepMeter<'_, S>,
) -> Result<NnfIx, CheckFailure> {
    let coefficients = key_coefficients(keys.len(), key, PHASE, meter)
        .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
    arena
        .push(
            NnfNode::Linear(Linear {
                coefficients,
                bound: cut,
            }),
            PHASE,
            meter,
        )
        .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))
}

/// `split` の右の枝に足す線形式 `Σ (−1)·鍵[key] ≤ −(cut+1)`（Lean の `splitRight`）。
///
/// 係数の負号と `cut+1` は保存幅 `i128` の演算として数え、あふれたら
/// `ProofStop::CoefficientRepresentation` で止める（steps の超過と混ぜない）。
fn split_right<S: ActionSink>(
    keys: &KeyTable,
    key: u32,
    cut: i128,
    arena: &mut NnfArena,
    meter: &mut StepMeter<'_, S>,
) -> Result<NnfIx, CheckFailure> {
    let coefficients = key_coefficients(keys.len(), key, PHASE, meter)
        .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?;
    let mut negated = Vec::new();
    for coefficient in coefficients {
        match neg(coefficient, PHASE, meter)
            .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?
        {
            Ok(value) => negated.push(value),
            Err(CoefficientFailure::NotRepresented | CoefficientFailure::ZeroDivisor) => {
                return Err(CheckFailure::Stopped(ProofStop::CoefficientRepresentation));
            }
        }
    }
    let incremented = match binary(Binary::Add, cut, 1, PHASE, meter)
        .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?
    {
        Ok(value) => value,
        Err(CoefficientFailure::NotRepresented | CoefficientFailure::ZeroDivisor) => {
            return Err(CheckFailure::Stopped(ProofStop::CoefficientRepresentation));
        }
    };
    let bound = match neg(incremented, PHASE, meter)
        .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))?
    {
        Ok(value) => value,
        Err(CoefficientFailure::NotRepresented | CoefficientFailure::ZeroDivisor) => {
            return Err(CheckFailure::Stopped(ProofStop::CoefficientRepresentation));
        }
    };
    arena
        .push(
            NnfNode::Linear(Linear {
                coefficients: negated,
                bound,
            }),
            PHASE,
            meter,
        )
        .map_err(|stop| stopped(Malformation::WrongTodoShape, stop))
}

#[cfg(test)]
mod tests {
    // 反証の九規則を Lean の例と比べる。テストの失敗は panic で表す
    // （AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::proof::certificate::{
        BuiltinLemma, CertIx, CertificateNode, LinearStep, PreparedLeaf,
    };
    use crate::proof::keys::certificate_keys;
    use crate::proof::steps::{NoRecord, StepUsage, with_meter};
    use crate::types::refine::{Measure, Term, TermVar};
    use crate::types::scope;

    /// 反証の検査の段。
    const CHECK: Phase = Phase::CheckCertificate;

    fn var(index: u32) -> Term {
        Term::Var(TermVar::Bound(index))
    }

    fn int(value: i128) -> Term {
        Term::Integer(value)
    }

    fn le(left: Term, right: Term) -> Pred {
        Pred::Le(left, right)
    }

    fn lt(left: Term, right: Term) -> Pred {
        Pred::Lt(left, right)
    }

    fn scale(coefficient: i128, term: Term) -> Term {
        Term::Scale(coefficient, Box::new(term))
    }

    fn add(left: Term, right: Term) -> Term {
        Term::Add(Box::new(left), Box::new(right))
    }

    fn measure(term: Term) -> Term {
        Term::Measure(Measure::ListLength, Box::new(term))
    }

    fn and(left: Pred, right: Pred) -> Pred {
        Pred::And(Box::new(left), Box::new(right))
    }

    fn or(left: Pred, right: Pred) -> Pred {
        Pred::Or(Box::new(left), Box::new(right))
    }

    fn not(pred: Pred) -> Pred {
        Pred::Not(Box::new(pred))
    }

    fn member(value: Term) -> Pred {
        Pred::Member {
            kind: scope::Kind::Path,
            value,
            range: scope::Range::Top,
        }
    }

    fn linear(coefficients: Vec<i128>, bound: i128) -> Linear {
        Linear {
            coefficients,
            bound,
        }
    }

    /// 反証の節の列から、証明書の根だけが反証を参照する木を作る。
    fn build_tree(refutations: Vec<RefutationNode>, root: RefIx) -> CertificateTree {
        let (result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            CertificateTree::from_parts(
                refutations,
                vec![CertificateNode::Refute(root)],
                Vec::new(),
                CertIx(0),
                meter,
            )
        });
        assert_eq!(usage.reserved, 0, "木の予約数");
        result.unwrap().unwrap()
    }

    /// Lean の `Certificate.keys` と同じ順の鍵の表を作る。
    fn build_keys(premise: &Pred, goal: &Pred, tree: &CertificateTree) -> KeyTable {
        let (result, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            certificate_keys(premise, goal, tree, CHECK, meter)
        });
        result.unwrap()
    }

    /// `Certificate.check [premise] goal` の `.refute` の腕を、同じ手順で走らせる。
    ///
    /// 前提と結論を `and premise (not goal)` へ組み、`Certificate.keys` の順の鍵の
    /// 表で正規化してから `refute` へ渡す。比べる入口は Lean の
    /// `CertificateKernel.refute`（`CertificateKernel.check` の内側の節）である。
    fn run_refutation(
        premise: &Pred,
        goal: &Pred,
        refutations: Vec<RefutationNode>,
        root: RefIx,
    ) -> (Result<(), CheckFailure>, StepUsage) {
        let tree = build_tree(refutations, root);
        let keys = build_keys(premise, goal, &tree);
        let (result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut arena = NnfArena::new();
            let formula = and(premise.clone(), not(goal.clone()));
            let start = normalize(&keys, &formula, false, &mut arena, CHECK, meter)
                .unwrap()
                .unwrap();
            refute(&keys, start, &mut arena, &tree, root, meter)
        });
        (result, usage)
    }

    /// 反証の表の一行。`lean` は比べる Lean の宣言名と入口を書いた文字列である。
    struct Row {
        name: &'static str,
        lean: &'static str,
        premise: Pred,
        goal: Pred,
        refutations: Vec<RefutationNode>,
        root: RefIx,
        expected: Result<(), Malformation>,
    }

    /// `twice` の形の、三回の `consume` と一つの `derive`、一つの `closeLinear`。
    fn combine_refutations(
        close_index: u32,
        terms: Vec<(u32, i128)>,
        expected: Linear,
    ) -> (Vec<RefutationNode>, RefIx) {
        let step = LinearStep::Combine { terms, expected };
        let refutations = vec![
            RefutationNode::CloseLinear(close_index),
            RefutationNode::Derive(step, RefIx(0)),
            RefutationNode::Consume(RefIx(1)),
            RefutationNode::Consume(RefIx(2)),
            RefutationNode::Consume(RefIx(3)),
        ];
        (refutations, RefIx(4))
    }

    /// `R/CertificateKernelExamples.lean` の `negativeLength` の反証。
    ///
    /// `.consume (.consume (.discardTodo (.builtin leaf (.consume (.derive step
    /// (.closeLinear 2))))))` を、子が先の平らな配列にする。
    fn negative_length_refutations() -> (Vec<RefutationNode>, RefIx) {
        let leaf = PreparedLeaf {
            predicate: le(int(0), measure(var(0))),
            lemma: BuiltinLemma::MeasureNonnegative,
            arguments: vec![var(0)],
            references: Vec::new(),
        };
        let step = LinearStep::Combine {
            terms: vec![(0, 1), (1, 1)],
            expected: linear(vec![0, 0], -1),
        };
        let refutations = vec![
            RefutationNode::CloseLinear(2),
            RefutationNode::Derive(step, RefIx(0)),
            RefutationNode::Consume(RefIx(1)),
            RefutationNode::Builtin(Box::new(leaf), RefIx(2)),
            RefutationNode::DiscardTodo(RefIx(3)),
            RefutationNode::Consume(RefIx(4)),
            RefutationNode::Consume(RefIx(5)),
        ];
        (refutations, RefIx(6))
    }

    /// 反証の九規則を、Lean の例と表の形で比べる。
    ///
    /// 各行は `CertificateKernelExamples.lean`・`LogicKernelExamples.lean`・
    /// `RefutationExamples.lean` の宣言（又はその規則）と同じ受理・拒否を、
    /// `CertificateKernel.refute` の入口で確かめる。行の Lean の欄に、比べる
    /// 宣言名と入口を書く。`builtin_fact_reader_*` の二行は、`check_raw` へ渡す
    /// 事実が枝の i 番目を `nnf_to_pred` で写したものであることと、範囲外で
    /// `Ok(None)` を返すことを確かめる。
    #[test]
    fn rules_match_lean_examples() {
        let twice_terms = vec![(0, 2), (1, 1)];
        let (twice_refutations, twice_root) =
            combine_refutations(2, twice_terms.clone(), linear(vec![0, 0], -1));
        let (bad_twice_refutations, bad_twice_root) =
            combine_refutations(2, vec![(0, 1), (1, 1)], linear(vec![0, 0], -1));
        let (negative_length_refutations, negative_length_root) = negative_length_refutations();

        // LogicKernelExamples.combination（x ≤ 3、y ≤ −2 から 2x+3y ≤ 0）の反証。
        let combination_premise = and(le(var(0), int(3)), le(var(1), int(-2)));
        let combination_goal = le(add(scale(2, var(0)), scale(3, var(1))), int(0));
        let combination_refutations = vec![
            RefutationNode::CloseLinear(3),
            RefutationNode::Derive(
                LinearStep::Combine {
                    terms: vec![(0, 2), (1, 3), (2, 1)],
                    expected: linear(vec![0, 0, 0, 0], -1),
                },
                RefIx(0),
            ),
            RefutationNode::Consume(RefIx(1)),
            RefutationNode::Consume(RefIx(2)),
            RefutationNode::Consume(RefIx(3)),
            RefutationNode::Consume(RefIx(4)),
            RefutationNode::Consume(RefIx(5)),
        ];
        let combination_root = RefIx(6);

        // RefutationExamples.lean の `cases` の二行。左右とも閉じる対照と、
        // 右の枝だけが矛盾でない行。
        let cases_goal = Pred::False;
        let cases_premise = or(le(int(0), int(-1)), le(int(0), int(-1)));
        // `cases` は選言の節を待ちの先頭へ足すので、各枝はそれを `consume` で
        // 事実へ移してから `closeLinear` で閉じる。
        let cases_both_refutations = vec![
            RefutationNode::CloseLinear(0),
            RefutationNode::Consume(RefIx(0)),
            RefutationNode::CloseLinear(0),
            RefutationNode::Consume(RefIx(2)),
            RefutationNode::Cases(RefIx(1), RefIx(3)),
            RefutationNode::Consume(RefIx(4)),
        ];
        let cases_both_root = RefIx(5);
        let cases_one_premise = or(le(int(0), int(-1)), le(int(0), int(0)));
        let cases_one_refutations = vec![
            RefutationNode::CloseLinear(0),
            RefutationNode::Consume(RefIx(0)),
            RefutationNode::CloseLinear(0),
            RefutationNode::Consume(RefIx(2)),
            RefutationNode::Cases(RefIx(1), RefIx(3)),
            RefutationNode::Consume(RefIx(4)),
        ];
        let cases_one_root = RefIx(5);

        // LogicKernelExamples.split_both と split_second_needed の反証。
        let split_premise = and(le(scale(2, var(0)), int(1)), le(int(1), scale(2, var(0))));
        let split_goal = Pred::False;
        let split_left_step = LinearStep::Combine {
            terms: vec![(2, 2), (1, 1)],
            expected: linear(vec![0, 0], -1),
        };
        let split_right_step = LinearStep::Combine {
            terms: vec![(2, 2), (0, 1)],
            expected: linear(vec![0, 0], -1),
        };
        let split_both_refutations = vec![
            RefutationNode::CloseLinear(3),
            RefutationNode::Derive(split_left_step.clone(), RefIx(0)),
            RefutationNode::CloseLinear(3),
            RefutationNode::Derive(split_right_step, RefIx(2)),
            RefutationNode::Split {
                key: 0,
                cut: 0,
                left: RefIx(1),
                right: RefIx(3),
            },
            RefutationNode::Consume(RefIx(4)),
            RefutationNode::Consume(RefIx(5)),
            RefutationNode::Consume(RefIx(6)),
            RefutationNode::Consume(RefIx(7)),
        ];
        let split_both_root = RefIx(8);
        let split_one_refutations = vec![
            RefutationNode::CloseLinear(3),
            RefutationNode::Derive(split_left_step, RefIx(0)),
            RefutationNode::CloseLinear(0),
            RefutationNode::Split {
                key: 0,
                cut: 0,
                left: RefIx(1),
                right: RefIx(2),
            },
            RefutationNode::Consume(RefIx(3)),
            RefutationNode::Consume(RefIx(4)),
            RefutationNode::Consume(RefIx(5)),
            RefutationNode::Consume(RefIx(6)),
        ];
        let split_one_root = RefIx(7);
        let split_bad_key_refutations = vec![
            RefutationNode::CloseLinear(0),
            RefutationNode::CloseLinear(0),
            RefutationNode::Split {
                key: 7,
                cut: 0,
                left: RefIx(0),
                right: RefIx(1),
            },
            RefutationNode::Consume(RefIx(2)),
            RefutationNode::Consume(RefIx(3)),
            RefutationNode::Consume(RefIx(4)),
            RefutationNode::Consume(RefIx(5)),
        ];
        let split_bad_key_root = RefIx(6);

        // RefutationExamples.lean の `closeAtom` の行。
        let atom_goal = Pred::False;
        let atom_accept_premise = and(member(var(0)), not(member(var(0))));
        let atom_same_sign_premise = and(member(var(0)), member(var(0)));
        let atom_mismatch_premise = and(member(var(0)), not(member(var(1))));
        let atom_refutations = vec![
            RefutationNode::CloseAtom {
                positive: 0,
                negative: 1,
            },
            RefutationNode::Consume(RefIx(0)),
            RefutationNode::Consume(RefIx(1)),
            RefutationNode::Consume(RefIx(2)),
            RefutationNode::Consume(RefIx(3)),
        ];
        let atom_root = RefIx(4);

        // RefutationExamples.lean の `discardFact` の行。削除の後の番号だけが
        // 矛盾を指し、削除の前の番号は範囲外になる。
        let discard_premise = and(le(var(0), int(0)), le(int(0), int(-1)));
        let discard_goal = Pred::False;
        let (discard_accept_refutations, discard_accept_root) = discard_fact_refutations(0);
        let (discard_reject_refutations, discard_reject_root) = discard_fact_refutations(1);

        // BuiltinLogicExamples.checkRaw の参照付きの腕。事実の i 番目を写す入口と、
        // 範囲外の番号で `Ok(None)` を返す入口を確かめる。
        let builtin_premise = and(member(var(0)), le(int(0), int(-1)));
        let builtin_goal = Pred::False;
        let (builtin_accept_refutations, builtin_accept_root) = builtin_fact_refutations(0);
        let (builtin_reject_refutations, builtin_reject_root) = builtin_fact_refutations(9);

        // LogicKernelExamples.negative_floor と odd_equality_rejected の丸めの行。
        let round_premise = and(le(scale(2, var(0)), int(1)), le(int(1), scale(2, var(0))));
        let round_goal = Pred::False;
        let round_odd_refutations = vec![
            RefutationNode::CloseLinear(4),
            RefutationNode::Derive(
                LinearStep::Combine {
                    terms: vec![(2, 1), (3, 1)],
                    expected: linear(vec![0, 0], -1),
                },
                RefIx(0),
            ),
            RefutationNode::Derive(
                LinearStep::Round {
                    source: 1,
                    divisor: 2,
                    expected: linear(vec![-1, 0], -1),
                },
                RefIx(1),
            ),
            RefutationNode::Derive(
                LinearStep::Round {
                    source: 0,
                    divisor: 2,
                    expected: linear(vec![1, 0], 0),
                },
                RefIx(2),
            ),
            RefutationNode::Consume(RefIx(3)),
            RefutationNode::Consume(RefIx(4)),
            RefutationNode::Consume(RefIx(5)),
            RefutationNode::Consume(RefIx(6)),
        ];
        let round_odd_root = RefIx(7);
        let round_wrong_premise = le(scale(2, var(0)), int(-3));
        let round_wrong_refutations = vec![
            RefutationNode::CloseLinear(0),
            RefutationNode::Derive(
                LinearStep::Round {
                    source: 0,
                    divisor: 2,
                    expected: linear(vec![1], -1),
                },
                RefIx(0),
            ),
            RefutationNode::Consume(RefIx(1)),
            RefutationNode::Consume(RefIx(2)),
        ];
        let round_wrong_root = RefIx(3);

        // CertificateKernel.consume・discardTodo・closeLinear の拒否の行。
        let consume_or_premise = or(le(var(0), int(0)), le(var(0), int(1)));
        let consume_or_refutations = vec![
            RefutationNode::CloseLinear(0),
            RefutationNode::Consume(RefIx(0)),
            RefutationNode::Consume(RefIx(1)),
        ];
        let consume_or_root = RefIx(2);
        let discard_todo_refutations = vec![
            RefutationNode::CloseLinear(0),
            RefutationNode::DiscardTodo(RefIx(0)),
            RefutationNode::DiscardTodo(RefIx(1)),
            RefutationNode::DiscardTodo(RefIx(2)),
            RefutationNode::Consume(RefIx(3)),
        ];
        let discard_todo_root = RefIx(4);
        let nonzero_premise = le(var(0), int(-1));
        let nonzero_refutations = vec![
            RefutationNode::CloseLinear(0),
            RefutationNode::Consume(RefIx(0)),
            RefutationNode::Consume(RefIx(1)),
        ];
        let nonzero_root = RefIx(2);
        let nonnegative_premise = le(int(0), int(3));
        let nonnegative_refutations = vec![
            RefutationNode::CloseLinear(0),
            RefutationNode::Consume(RefIx(0)),
            RefutationNode::Consume(RefIx(1)),
        ];
        let nonnegative_root = RefIx(2);

        // CertificateKernel.consume の偽の腕。偽を読むと枝はその場で閉じる。
        let consume_falsity_refutations = vec![
            RefutationNode::CloseLinear(0),
            RefutationNode::Consume(RefIx(0)),
            RefutationNode::Consume(RefIx(1)),
        ];
        let consume_falsity_root = RefIx(2);
        // CertificateKernel.cases の形の条件。先頭が選言でないと断る。
        let cases_wrong_premise = le(var(0), int(0));
        let cases_wrong_refutations = vec![
            RefutationNode::CloseLinear(0),
            RefutationNode::CloseLinear(0),
            RefutationNode::Cases(RefIx(0), RefIx(1)),
            RefutationNode::Consume(RefIx(2)),
        ];
        let cases_wrong_root = RefIx(3);
        // 兄弟の枝の参照。左の枝が足した事実を右の枝から参照できないこと
        // （checker-cases 第3節の行 20）。
        let sibling_premise = or(le(int(0), int(-1)), le(var(0), int(0)));
        let sibling_refutations = vec![
            RefutationNode::CloseLinear(0),
            RefutationNode::Consume(RefIx(0)),
            RefutationNode::CloseLinear(0),
            RefutationNode::Cases(RefIx(1), RefIx(2)),
            RefutationNode::Consume(RefIx(3)),
        ];
        let sibling_root = RefIx(4);
        // CertificateKernel.closeLinear の事実の番号の範囲。
        let close_out_of_range_premise = le(var(0), int(-1));
        let close_out_of_range_refutations = vec![
            RefutationNode::CloseLinear(5),
            RefutationNode::Consume(RefIx(0)),
            RefutationNode::Consume(RefIx(1)),
        ];
        let close_out_of_range_root = RefIx(2);
        // CertificateKernel.closeAtom の事実の番号の範囲。
        let atom_out_of_range_premise = and(member(var(0)), not(member(var(0))));
        let atom_out_of_range_refutations = vec![
            RefutationNode::CloseAtom {
                positive: 0,
                negative: 9,
            },
            RefutationNode::Consume(RefIx(0)),
            RefutationNode::Consume(RefIx(1)),
            RefutationNode::Consume(RefIx(2)),
            RefutationNode::Consume(RefIx(3)),
        ];
        let atom_out_of_range_root = RefIx(4);

        let rows = vec![
            Row {
                name: "twice",
                // Lean の `CertificateKernelExamples.twice`（宣言名）。比べる入口は
                // `CertificateKernel.check` の内側の `CertificateKernel.refute`。
                lean: "CertificateKernelExamples.twice / CertificateKernel.refute",
                premise: le(var(0), int(5)),
                goal: le(scale(2, var(0)), int(10)),
                refutations: twice_refutations,
                root: twice_root,
                expected: Ok(()),
            },
            Row {
                name: "bad_twice",
                // Lean の `CertificateKernelExamples.badTwice`。係数を 1 に変えた
                // 結合は検査器が拒否する（`bad_twice_rejected`）。
                lean: "CertificateKernelExamples.bad_twice_rejected / CertificateKernel.refute",
                premise: le(var(0), int(5)),
                goal: le(scale(2, var(0)), int(10)),
                refutations: bad_twice_refutations,
                root: bad_twice_root,
                expected: Err(Malformation::ExpectedMismatch),
            },
            Row {
                name: "negative_length",
                // Lean の `CertificateKernelExamples.negativeLength`。
                lean: "CertificateKernelExamples.negative_length_checked / CertificateKernel.refute",
                premise: lt(measure(var(0)), int(0)),
                goal: Pred::False,
                refutations: negative_length_refutations,
                root: negative_length_root,
                expected: Ok(()),
            },
            Row {
                name: "combination",
                // Lean の `LogicKernelExamples.combination`。
                lean: "LogicKernelExamples.combination / CertificateKernel.refute",
                premise: combination_premise,
                goal: combination_goal,
                refutations: combination_refutations,
                root: combination_root,
                expected: Ok(()),
            },
            Row {
                name: "cases_both",
                // Lean の `CertificateKernel.cases`。RefutationExamples の
                // `or .falsity .falsity` の受理に対応する。
                lean: "RefutationExamples の cases の受理 / CertificateKernel.refute",
                premise: cases_premise,
                goal: cases_goal.clone(),
                refutations: cases_both_refutations,
                root: cases_both_root,
                expected: Ok(()),
            },
            Row {
                name: "cases_second_needed",
                // Lean の `CertificateKernel.cases` の `left && right`。右の枝だけが
                // 矛盾でない（checker-cases 第3節の行 19 と同じ形）。
                lean: "RefutationExamples の cases の拒否 / CertificateKernel.refute",
                premise: cases_one_premise,
                goal: cases_goal,
                refutations: cases_one_refutations,
                root: cases_one_root,
                expected: Err(Malformation::NotContradiction),
            },
            Row {
                name: "split_both",
                // Lean の `LogicKernelExamples.split_both` と RefutationExamples の
                // `splitOddLeft`・`splitOddRight`。
                lean: "LogicKernelExamples.split_both / CertificateKernel.refute",
                premise: split_premise.clone(),
                goal: split_goal.clone(),
                refutations: split_both_refutations,
                root: split_both_root,
                expected: Ok(()),
            },
            Row {
                name: "split_second_needed",
                // Lean の `LogicKernelExamples.split_second_needed`。右の枝を
                // 検査しない実装はこの行を通らない。
                lean: "LogicKernelExamples.split_second_needed / CertificateKernel.refute",
                premise: split_premise,
                goal: split_goal,
                refutations: split_one_refutations,
                root: split_one_root,
                expected: Err(Malformation::NotContradiction),
            },
            Row {
                name: "split_key_out_of_range",
                // Lean の `CertificateKernel.split` の `keys[key]? = none`。
                lean: "CertificateKernel.split / CertificateKernel.refute",
                premise: and(le(scale(2, var(0)), int(1)), le(int(1), scale(2, var(0)))),
                goal: Pred::False,
                refutations: split_bad_key_refutations,
                root: split_bad_key_root,
                expected: Err(Malformation::KeyOutOfRange),
            },
            Row {
                name: "close_atom_opposite",
                // Lean の `CertificateKernel.closeAtom`（RefutationExamples の受理）。
                lean: "RefutationExamples の closeAtom の受理 / CertificateKernel.refute",
                premise: atom_accept_premise,
                goal: atom_goal.clone(),
                refutations: atom_refutations.clone(),
                root: atom_root,
                expected: Ok(()),
            },
            Row {
                name: "close_atom_same_sign",
                // Lean の `CertificateKernel.closeAtom` の符号の条件。
                lean: "RefutationExamples の closeAtom の拒否 / CertificateKernel.refute",
                premise: atom_same_sign_premise,
                goal: atom_goal.clone(),
                refutations: atom_refutations.clone(),
                root: atom_root,
                expected: Err(Malformation::WrongFactKind),
            },
            Row {
                name: "close_atom_mismatch",
                // Lean の `CertificateKernel.closeAtom` の `predEq p q`。
                lean: "RefutationExamples の closeAtom の拒否 / CertificateKernel.refute",
                premise: atom_mismatch_premise,
                goal: atom_goal,
                refutations: atom_refutations,
                root: atom_root,
                expected: Err(Malformation::AtomMismatch),
            },
            Row {
                name: "discard_fact_shifts",
                // Lean の `CertificateKernel.discardFact` の `eraseIdx`。
                lean: "RefutationExamples の discardFact の受理 / CertificateKernel.refute",
                premise: discard_premise.clone(),
                goal: discard_goal.clone(),
                refutations: discard_accept_refutations,
                root: discard_accept_root,
                expected: Ok(()),
            },
            Row {
                name: "discard_fact_old_index",
                // Lean の `CertificateKernel.discardFact` の削除の後の番号。
                lean: "RefutationExamples の discardFact の拒否 / CertificateKernel.refute",
                premise: discard_premise,
                goal: discard_goal,
                refutations: discard_reject_refutations,
                root: discard_reject_root,
                expected: Err(Malformation::FactOutOfRange),
            },
            Row {
                name: "builtin_fact_reader_maps_position",
                // Lean の `PreparedLeaf.checkRaw` の `sameObservation` の `[i]` の腕。
                // 事実の 0 番目を `nnf_to_pred` で写し、葉の述語と比べる。
                lean: "BuiltinLogicExamples.checkRaw (sameObservation [i]) / CertificateKernel.refute",
                premise: builtin_premise.clone(),
                goal: builtin_goal.clone(),
                refutations: builtin_accept_refutations,
                root: builtin_accept_root,
                expected: Ok(()),
            },
            Row {
                name: "builtin_fact_reader_out_of_range",
                // 範囲外の番号は `Ok(None)` を返し、葉は受理しない。
                lean: "BuiltinLogicExamples.checkRaw (sameObservation [i]) / CertificateKernel.refute",
                premise: builtin_premise,
                goal: builtin_goal,
                refutations: builtin_reject_refutations,
                root: builtin_reject_root,
                expected: Err(Malformation::LeafRejected),
            },
            Row {
                name: "round_odd",
                // Lean の `LogicKernelExamples.odd_equality_rejected` の二つの丸めと
                // `combination` の結合。
                lean: "LogicKernelExamples.odd_equality_rejected / CertificateKernel.refute",
                premise: round_premise,
                goal: round_goal,
                refutations: round_odd_refutations,
                root: round_odd_root,
                expected: Ok(()),
            },
            Row {
                name: "round_wrong_floor",
                // Lean の `LogicKernelExamples.negative_floor`（正しい丸めは −2）。
                // 零方向へ丸めた −1 は拒否する（checker-cases 第4節の行 33）。
                lean: "LogicKernelExamples.negative_floor / CertificateKernel.refute",
                premise: round_wrong_premise,
                goal: Pred::False,
                refutations: round_wrong_refutations,
                root: round_wrong_root,
                expected: Err(Malformation::BadRounding),
            },
            Row {
                name: "consume_on_or",
                // Lean の `CertificateKernel.consume` の `_ => false`。
                lean: "CertificateKernel.consume / CertificateKernel.refute",
                premise: consume_or_premise,
                goal: Pred::False,
                refutations: consume_or_refutations,
                root: consume_or_root,
                expected: Err(Malformation::WrongTodoShape),
            },
            Row {
                name: "discard_todo_empty",
                // Lean の `CertificateKernel.discardTodo` の `[] => false`。
                lean: "CertificateKernel.discardTodo / CertificateKernel.refute",
                premise: Pred::True,
                goal: Pred::False,
                refutations: discard_todo_refutations,
                root: discard_todo_root,
                expected: Err(Malformation::EmptyTodo),
            },
            Row {
                name: "close_linear_nonzero",
                // Lean の `CertificateKernel.closeLinear` の係数の条件。
                lean: "CertificateKernel.closeLinear / CertificateKernel.refute",
                premise: nonzero_premise,
                goal: Pred::False,
                refutations: nonzero_refutations,
                root: nonzero_root,
                expected: Err(Malformation::NotContradiction),
            },
            Row {
                name: "close_linear_nonnegative",
                // Lean の `CertificateKernel.closeLinear` の `bound < 0` の条件。
                lean: "CertificateKernel.closeLinear / CertificateKernel.refute",
                premise: nonnegative_premise,
                goal: Pred::False,
                refutations: nonnegative_refutations,
                root: nonnegative_root,
                expected: Err(Malformation::NotContradiction),
            },
            Row {
                name: "consume_falsity_closes",
                // Lean の `CertificateKernel.consume` の `.falsity :: _ => true`。
                lean: "CertificateKernel.consume / CertificateKernel.refute",
                premise: Pred::False,
                goal: Pred::False,
                refutations: consume_falsity_refutations,
                root: consume_falsity_root,
                expected: Ok(()),
            },
            Row {
                name: "cases_wrong_shape",
                // Lean の `CertificateKernel.cases` の `_ => false`。
                lean: "CertificateKernel.cases / CertificateKernel.refute",
                premise: cases_wrong_premise,
                goal: Pred::False,
                refutations: cases_wrong_refutations,
                root: cases_wrong_root,
                expected: Err(Malformation::WrongTodoShape),
            },
            Row {
                name: "cases_sibling_reference",
                // 兄弟の枝は元の事実から始まる（`cases` の左右は独立である）。
                lean: "CertificateKernel.cases / CertificateKernel.refute",
                premise: sibling_premise,
                goal: Pred::False,
                refutations: sibling_refutations,
                root: sibling_root,
                expected: Err(Malformation::FactOutOfRange),
            },
            Row {
                name: "close_linear_out_of_range",
                // Lean の `CertificateKernel.closeLinear` の `facts[i]?` が none。
                lean: "CertificateKernel.closeLinear / CertificateKernel.refute",
                premise: close_out_of_range_premise,
                goal: Pred::False,
                refutations: close_out_of_range_refutations,
                root: close_out_of_range_root,
                expected: Err(Malformation::FactOutOfRange),
            },
            Row {
                name: "close_atom_out_of_range",
                // Lean の `CertificateKernel.closeAtom` の `facts[i]?` が none。
                lean: "CertificateKernel.closeAtom / CertificateKernel.refute",
                premise: atom_out_of_range_premise,
                goal: Pred::False,
                refutations: atom_out_of_range_refutations,
                root: atom_out_of_range_root,
                expected: Err(Malformation::FactOutOfRange),
            },
        ];

        for row in rows {
            let (result, usage) =
                run_refutation(&row.premise, &row.goal, row.refutations, row.root);
            assert_eq!(usage.reserved, 0, "{}: 終わりの予約数", row.name);
            match row.expected {
                Ok(()) => assert_eq!(result, Ok(()), "{}: {}", row.name, row.lean),
                Err(expected) => assert_eq!(
                    result,
                    Err(CheckFailure::Malformed(expected)),
                    "{}: {}",
                    row.name,
                    row.lean
                ),
            }
        }
    }

    /// `discardFact` の受理と拒否の反証。`close_index` は削除の後の並びの位置。
    fn discard_fact_refutations(close_index: u32) -> (Vec<RefutationNode>, RefIx) {
        let refutations = vec![
            RefutationNode::CloseLinear(close_index),
            RefutationNode::DiscardFact(0, RefIx(0)),
            RefutationNode::Consume(RefIx(1)),
            RefutationNode::Consume(RefIx(2)),
            RefutationNode::Consume(RefIx(3)),
            RefutationNode::Consume(RefIx(4)),
        ];
        (refutations, RefIx(5))
    }

    /// `builtin` の葉が参照する事実の番号を変えた反証。`reference` は葉の参照。
    fn builtin_fact_refutations(reference: u32) -> (Vec<RefutationNode>, RefIx) {
        let leaf = PreparedLeaf {
            predicate: member(var(0)),
            lemma: BuiltinLemma::SameObservation,
            arguments: vec![var(0), var(0)],
            references: vec![reference],
        };
        let refutations = vec![
            RefutationNode::CloseLinear(1),
            RefutationNode::Consume(RefIx(0)),
            RefutationNode::Builtin(Box::new(leaf), RefIx(1)),
            RefutationNode::Consume(RefIx(2)),
            RefutationNode::Consume(RefIx(3)),
            RefutationNode::Consume(RefIx(4)),
            RefutationNode::Consume(RefIx(5)),
        ];
        (refutations, RefIx(6))
    }

    /// 事実の数を増やしても、枝を一つ増やす費用が事実の数に比例しないことを確かめる。
    ///
    /// 同じ消費の前置きの後に、`cases` で二つの枝を閉じる反証と、`discardTodo` で
    /// 選言を捨てて一つの枝を閉じる反証を比べる。枝の状態を枝ごとに複製すれば、
    /// 事実の数に比例して `cases` の側だけが高くなる。差が事実の数によらず同じなら、
    /// 枝は事実の並びを複製していない。
    #[test]
    fn extra_facts_cost_does_not_grow_with_branches() {
        let (one_cases, one_cases_usage) = run_extra_facts(1, true);
        let (one_discard, one_discard_usage) = run_extra_facts(1, false);
        assert_eq!(one_cases, Ok(()));
        assert_eq!(one_discard, Ok(()));

        let (many_cases, many_cases_usage) = run_extra_facts(65, true);
        let (many_discard, many_discard_usage) = run_extra_facts(65, false);
        assert_eq!(many_cases, Ok(()));
        assert_eq!(many_discard, Ok(()));

        let one_delta = one_cases_usage
            .used
            .checked_sub(one_discard_usage.used)
            .unwrap();
        let many_delta = many_cases_usage
            .used
            .checked_sub(many_discard_usage.used)
            .unwrap();
        assert_eq!(
            one_delta, many_delta,
            "枝を一つ増やす費用が事実の数に比例して増えている"
        );
        assert!(
            many_delta < 100,
            "枝を一つ増やす費用が定数でない: {many_delta}"
        );
    }

    /// 事実 `facts` 個を持つ前置きの後に、`cases` か `discardTodo` で閉じる反証。
    fn run_extra_facts(facts: u32, with_cases: bool) -> (Result<(), CheckFailure>, StepUsage) {
        let (arena, start) = extra_facts_arena(facts);
        let (refutations, root) = extra_facts_refutations(facts, with_cases);
        let tree = build_tree(refutations, root);
        let keys = KeyTable::default();
        let (result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut arena = arena;
            refute(&keys, start, &mut arena, &tree, root, meter)
        });
        (result, usage)
    }

    /// 矛盾した線形式 `facts` 個と、末尾の選言を持つ NNF の配列。開始の節を返す。
    fn extra_facts_arena(facts: u32) -> (NnfArena, NnfIx) {
        let (result, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut arena = NnfArena::new();
            let left = arena.push(NnfNode::Falsity, CHECK, meter).unwrap();
            let right = arena.push(NnfNode::Falsity, CHECK, meter).unwrap();
            let mut start = arena.push(NnfNode::Or(left, right), CHECK, meter).unwrap();
            for _ in 0..facts {
                let contradiction = arena
                    .push(NnfNode::Linear(linear(Vec::new(), -1)), CHECK, meter)
                    .unwrap();
                start = arena
                    .push(NnfNode::And(contradiction, start), CHECK, meter)
                    .unwrap();
            }
            (arena, start)
        });
        result
    }

    /// 前置きの消費の後に、`cases` か `discardTodo` で閉じる反証の節。
    fn extra_facts_refutations(facts: u32, with_cases: bool) -> (Vec<RefutationNode>, RefIx) {
        let mut refutations = if with_cases {
            vec![
                RefutationNode::CloseLinear(0),
                RefutationNode::CloseLinear(0),
                RefutationNode::Cases(RefIx(0), RefIx(1)),
            ]
        } else {
            vec![
                RefutationNode::CloseLinear(0),
                RefutationNode::DiscardTodo(RefIx(0)),
            ]
        };
        let mut previous = u32::try_from(refutations.len()).unwrap() - 1;
        for _ in 0..facts.saturating_mul(2) {
            refutations.push(RefutationNode::Consume(RefIx(previous)));
            previous = u32::try_from(refutations.len()).unwrap() - 1;
        }
        (refutations, RefIx(previous))
    }

    /// 深い証明書を再帰なしで検査する。`consume` を 1,000,000 段つなぐ
    /// （gc-stress では 10,000 段）。
    ///
    /// 待ちは `truth` と次の連言の対を積んだ鎖で、最後に矛盾の線形式を持つ。
    /// 各段の連言と `truth` を一回ずつ `consume` するので、二段で一つの連言を
    /// 消費する。上限は `u64::MAX` で、受理と、使用数が証明書の節の数以上である
    /// ことを確かめる。
    #[test]
    #[ignore = "long: consume を 1,000,000 段つないだ反証を再帰なしで検査する"]
    fn deep_certificate_is_checked_without_recursion() {
        let consumes: u32 = if cfg!(feature = "gc-stress") {
            10_000
        } else {
            1_000_000
        };
        // 一段の連言は `truth` と次の連言の対で、`consume` 二回で次の段へ進む。
        // 最も内側は `falsity ∧ falsity` で、その連言と偽を消費して枝を閉じる。
        let layers = (consumes - 2) / 2;
        let ((result, node_count), usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut arena = NnfArena::new();
            let left = arena.push(NnfNode::Falsity, CHECK, meter).unwrap();
            let right = arena.push(NnfNode::Falsity, CHECK, meter).unwrap();
            let truth = arena.push(NnfNode::Truth, CHECK, meter).unwrap();
            let mut start = arena.push(NnfNode::And(left, right), CHECK, meter).unwrap();
            for _ in 0..layers {
                start = arena
                    .push(NnfNode::And(truth, start), CHECK, meter)
                    .unwrap();
            }

            let mut refutations = Vec::with_capacity(usize::try_from(consumes).unwrap() + 1);
            refutations.push(RefutationNode::CloseLinear(0));
            let mut previous = 0u32;
            for index in 1..=consumes {
                refutations.push(RefutationNode::Consume(RefIx(previous)));
                previous = index;
            }
            let root = RefIx(previous);
            let tree = CertificateTree::from_parts(
                refutations,
                vec![CertificateNode::Refute(root)],
                Vec::new(),
                CertIx(0),
                meter,
            )
            .unwrap()
            .unwrap();
            let keys = KeyTable::default();
            let result = refute(&keys, start, &mut arena, &tree, root, meter);
            let node_count = tree.node_count();
            (result, node_count)
        });
        assert_eq!(result, Ok(()), "深い証明書が受理されない");
        assert_eq!(usage.limit, u64::MAX, "上限");
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert!(
            usage.used >= node_count,
            "使用数 {} が節の数 {} より少ない",
            usage.used,
            node_count
        );
        assert_eq!(node_count, u64::from(consumes) + 2);
    }
}
