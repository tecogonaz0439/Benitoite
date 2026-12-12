//! 枝の葉の線形式に対する算術（設計書 01-12「Core calculus formalization with refinements」）。
//!
//! 探索が枝の葉で集めた線形式を受け取り、矛盾を導けるなら証明書の節を足して
//! 閉じる。算術は探索の内部（枝や否定標準形の配列）を読まず、鍵の表と事実の
//! 線形式だけを根拠にする。導いた式は証明書の `Derive` の節として書き、閉じる
//! ときは `CloseLinear` でその導出した事実を読む。
//!
//! 最初に区間の速い経路を試す（`interval`）。一つの鍵だけを持つ係数 ±1 の事実
//! から鍵ごとの上下端を求め、下の端が上の端を越える鍵があれば、その二つの事実を
//! 乗数 1 で結合した式が全ての係数 0 で上端が負になる。次に差分の速い経路を試す
//! （`difference`）。`x − y ≤ c` と一変数の ±1 の事実を辺とするグラフの負の
//! 閉路があれば、閉路の辺の事実を乗数 1 で結合した式が全ての係数 0 で上端が
//! 負になる。どちらも閉じないときは Fourier–Motzkin の消去を試す（`fm`）。鍵を
//! 一つずつ消し、正と負の係数の式の組ごとに正の整数の乗数で結合した式を作る。
//! 全ての係数が 0 で上端が負の式が得られたら、その式を作った組の連鎖だけを
//! 証明書に書き、閉じる。矛盾が無ければ有理数の解があるので、その解の鍵の値を
//! 後ろ向きの代入で選び、整数の分枝へ渡す。
//!
//! 消去が矛盾を見つけなかったときは、係数の最大公約数が 1 より大きい事実を
//! `round` の節で引き締め、引き締めた式でもう一度消去を試す（`integer`）。
//! 整数の鍵では `g·x ≤ b` から `x ≤ ⌊b/g⌋` が従うので、有理数の解だけを持つ系
//! （`2·x ≤ 1 ∧ 1 ≤ 2·x`）も閉じる。丸めた式は必ず `Round` の導出として証明書に
//! 書いてから使う。
//!
//! 閉じる根拠に使わなかった事実は証明書に書かない。証明書の節の生成は
//! `CertificateTree::push_refutation` が数え、区間・差分・消去の走査・比較・係数の
//! 生成はこのモジュールが計上器へ数える直前に確かめる。
//!
//! 三つの経路がどれも閉じなかった枝には、整数の分枝を試す（`integer`）。消去が
//! 見つけなかった有理数の解を後ろ向きの代入で選び、全て整数で全ての事実を満たす
//! ならその割当を返す。小数の鍵があれば、その切り下げで枝を二つに分け、両方の
//! 枝で同じ算術をやり直す。両方の枝が閉じたときだけ `split` の節を足して閉じる。
//! 分枝の深さに上限は置かず、止まるのは steps の上限と係数の表現外だけである。

mod difference;
mod fm;
mod integer;
mod interval;
mod rational;

pub(super) use interval::close_interval;

use super::certificate::{CertificateTree, Linear, RefIx};
use super::keys::KeyTable;
use super::outcome::ProofMeasures;
use super::steps::{ActionSink, ProofStop, StepMeter};

/// 枝の葉の線形式（facts の番号と線形式）に対する算術の結果。
#[derive(PartialEq, Debug)]
pub enum ArithOutcome {
    /// 証明書の節を足して閉じた（足した節の根）。
    Closed(RefIx),
    /// 全ての事実を満たす整数の割当（鍵の番号ごとの値）。
    ///
    /// 整数の割当を作れなかったとき（有理数の解が無い、または作った割当が事実を
    /// 満たさない）は空の割当を返す。呼ぶ側は空の割当を「閉じなかった」として
    /// 扱い、証明書の受理には使わない。保存幅の外で割当を確かめられない場合は、
    /// 空の割当にせず `Stopped(CoefficientRepresentation)` を返す。
    Model(Vec<(u32, i128)>),
    Stopped(ProofStop),
}

/// 一つの枝に算術を試した結果。分枝は呼ぶ側が左右の枝でやり直す。
pub(super) enum Attempt {
    /// 証明書の節を足して閉じた（足した節の根）。
    Closed(RefIx),
    /// 全ての事実を満たす整数の割当（空なら作れなかった）。
    Model(Vec<(u32, i128)>),
    /// 小数の鍵を切断点で分ける。
    Split {
        /// 分枝する鍵の番号。
        key: u32,
        /// 分枝の切断点。
        cut: i128,
    },
}

/// 一つの枝に区間・差分・消去と整数の判断を一度ずつ試す。
///
/// 三つの経路が閉じなければ、整数の分枝の判断を `integer::analyse` に委ねる。
/// この関数は分枝をたどらない（`close_branch` が左右の枝で呼び直す）。
pub(super) fn attempt_branch<S: ActionSink>(
    keys: &KeyTable,
    facts: &[(u32, Linear)],
    next_fact: u32,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'_, S>,
    measures: &mut ProofMeasures,
    optimized: bool,
) -> Result<Attempt, ProofStop> {
    // 区間の速い経路と差分の速い経路で算術の矛盾を探す。
    if let Some(index) = interval::close_interval(keys, facts, next_fact, tree, meter, measures)? {
        return Ok(Attempt::Closed(index));
    }
    if let Some(index) =
        difference::close_difference(keys, facts, next_fact, tree, meter, measures)?
    {
        return Ok(Attempt::Closed(index));
    }
    // 有理数の解が無ければ FM が閉じる。閉じなければ、その消去の記録を整数の
    // 判断へ渡し、同じ消去をやり直さずに有理数の解を選ぶ。
    let elimination = match fm::close_fourier_motzkin(
        keys, facts, next_fact, tree, meter, measures, optimized,
    )? {
        fm::FourierMotzkin::Closed(index) => return Ok(Attempt::Closed(index)),
        fm::FourierMotzkin::Feasible(elimination) => elimination,
    };
    // 線形の鍵が無い枝の整数の割当は空であり、分枝する鍵も無い。後ろ向きの
    // 代入を走らせずに空の割当を返す（空は「作れなかった」と同じ扱いである）。
    if keys.is_empty() {
        return Ok(Attempt::Model(Vec::new()));
    }
    match integer::analyse(keys, facts, &elimination, meter)? {
        integer::IntegerDecision::Model(values) => Ok(Attempt::Model(values)),
        integer::IntegerDecision::Split { key, cut } => Ok(Attempt::Split { key, cut }),
        integer::IntegerDecision::NoCandidate => Ok(Attempt::Model(Vec::new())),
    }
}

/// 区間と差分の速い経路だけを試す。
///
/// 探索の途中では、葉を足す前に速い経路で閉じるかだけを見る。前提に `dataEq` の
/// ある照会では、消去と整数の判断を合同閉包の葉の後に回す。それ以外の照会では
/// 全ての算術を先に試す（設計書 02-05「Implication decision procedure」）。
pub fn close_branch_fast<S: ActionSink>(
    keys: &KeyTable,
    facts: &[(u32, Linear)],
    next_fact: u32,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'_, S>,
    measures: &mut ProofMeasures,
) -> Result<Option<RefIx>, ProofStop> {
    if let Some(index) = interval::close_interval(keys, facts, next_fact, tree, meter, measures)? {
        return Ok(Some(index));
    }
    difference::close_difference(keys, facts, next_fact, tree, meter, measures)
}

/// 枝の葉の線形式に算術を試す。
///
/// `facts` は枝の事実の位置と線形式の並びで、位置は証明書の事実の番号に対応する。
/// `next_fact` は検査器が同じ枝で次に足す事実の番号であり、導出した式はその位置に
/// 足される。閉じたときは `Derive`（`Round` の段を含む）・`Split`・`CloseLinear` の
/// 節を足し、その根を返す。整数の割当が見つかったときは `Model` を返す。
pub fn close_branch<S: ActionSink>(
    keys: &KeyTable,
    facts: &[(u32, Linear)],
    next_fact: u32,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'_, S>,
    measures: &mut ProofMeasures,
) -> ArithOutcome {
    close_branch_mode(keys, facts, next_fact, tree, meter, measures, false)
}

/// 改善した消去順と式の再利用を使うか指定して、枝の葉の線形式に算術を試す。
///
/// `dataEq` のある照会だけを改善の対象にし、それ以外は基準の順序と数えを保つ
/// （設計書 02-05「Implication decision procedure」）。
pub fn close_branch_mode<S: ActionSink>(
    keys: &KeyTable,
    facts: &[(u32, Linear)],
    next_fact: u32,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'_, S>,
    measures: &mut ProofMeasures,
    optimized: bool,
) -> ArithOutcome {
    match attempt_branch(keys, facts, next_fact, tree, meter, measures, optimized) {
        Ok(Attempt::Closed(index)) => ArithOutcome::Closed(index),
        Ok(Attempt::Model(values)) => ArithOutcome::Model(values),
        Ok(Attempt::Split { key, cut }) => {
            match integer::branch_and_bound(
                keys,
                facts,
                next_fact,
                tree,
                meter,
                measures,
                (key, cut, optimized),
            ) {
                Ok(outcome) => outcome,
                Err(stop) => ArithOutcome::Stopped(stop),
            }
        }
        Err(stop) => ArithOutcome::Stopped(stop),
    }
}

#[cfg(test)]
mod tests {
    // 区間の速い経路が、閉じる根拠に使った二つの事実だけを証明書に書き、
    // 検査器が受理することを確かめる。テストの失敗は panic で表す
    // （AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::proof::certificate::{CertIx, CertificateNode, LinearStep, RefutationNode};
    use crate::proof::kernel::check_certificate;
    use crate::proof::keys::pred_linear_keys;
    use crate::proof::outcome::ProofMeasures;
    use crate::proof::steps::{Action, ActionLog, NoRecord, Operation, Phase, with_meter};
    use crate::types::refine::{Pred, Term, TermVar};

    /// 束縛の番号の変数。
    fn var(index: u32) -> Term {
        Term::Var(TermVar::Bound(index))
    }

    /// 整数の項。
    fn int(value: i128) -> Term {
        Term::Integer(value)
    }

    /// 比較 `le`。
    fn le(left: Term, right: Term) -> Pred {
        Pred::Le(left, right)
    }

    /// 連言。
    fn and(left: Pred, right: Pred) -> Pred {
        Pred::And(Box::new(left), Box::new(right))
    }

    /// 線形式。
    fn linear(coefficients: Vec<i128>, bound: i128) -> Linear {
        Linear {
            coefficients,
            bound,
        }
    }

    /// 前提と結論から、検査器が作るのと同じ順の鍵の表を作る。
    fn keys_for(premise: &Pred, goal: &Pred) -> KeyTable {
        let (keys, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut terms = Vec::new();
            pred_linear_keys(premise, &mut terms, Phase::Normalize, meter).expect("前提の鍵");
            pred_linear_keys(goal, &mut terms, Phase::Normalize, meter).expect("結論の鍵");
            KeyTable::from_keys(terms, Phase::Normalize, meter).expect("鍵の表")
        });
        keys
    }

    /// 本体の中の局所の束縛の変数 `Local`。
    fn local(id: u32) -> Term {
        Term::Var(TermVar::Local(crate::base::BindingId(id)))
    }

    /// 呼び出しの評価済みの引数の位置 `ArgSlot`。
    fn arg_slot(call: u32, index: u32) -> Term {
        Term::Var(TermVar::ArgSlot {
            call: crate::base::NodeId(call),
            index,
        })
    }

    /// 整数倍。
    fn scale(coefficient: i128, term: Term) -> Term {
        Term::Scale(coefficient, Box::new(term))
    }

    /// 和。
    fn add(left: Term, right: Term) -> Term {
        Term::Add(Box::new(left), Box::new(right))
    }

    /// 区間と差分の速い経路が閉じないことを確かめる。
    ///
    /// Fourier–Motzkin の消去のテストが、速い経路ではなく消去を通ることを
    /// 確かめるために使う。どちらの経路も、閉じないときは証明書の節を足さない。
    fn assert_fast_paths_do_not_close(
        premise: &Pred,
        goal: &Pred,
        facts: &[(u32, Linear)],
        next_fact: u32,
    ) {
        let keys = keys_for(premise, goal);
        with_meter(u64::MAX, NoRecord, |meter| {
            let mut tree = CertificateTree::new();
            let mut measures = ProofMeasures::default();
            match interval::close_interval(&keys, facts, next_fact, &mut tree, meter, &mut measures)
            {
                Ok(None) => {}
                Ok(Some(_)) => panic!("区間の経路が閉じた"),
                Err(stop) => panic!("区間の経路が止まった: {stop:?}"),
            }
        });
        with_meter(u64::MAX, NoRecord, |meter| {
            let mut tree = CertificateTree::new();
            let mut measures = ProofMeasures::default();
            match difference::close_difference(
                &keys,
                facts,
                next_fact,
                &mut tree,
                meter,
                &mut measures,
            ) {
                Ok(None) => {}
                Ok(Some(_)) => panic!("差分の経路が閉じた"),
                Err(stop) => panic!("差分の経路が止まった: {stop:?}"),
            }
        });
    }

    /// 区間の経路が作った反証の根を、葉までの `consume` の節で包み、
    /// 証明書の根を決めて検査器に通す。
    fn check_closed(
        premise: &Pred,
        goal: &Pred,
        facts: &[(u32, Linear)],
        next_fact: u32,
        consumes: u32,
    ) -> CertificateTree {
        let keys = keys_for(premise, goal);
        let mut tree = CertificateTree::new();
        with_meter(u64::MAX, NoRecord, |meter| {
            let mut measures = ProofMeasures::default();
            let root = match close_branch(&keys, facts, next_fact, &mut tree, meter, &mut measures)
            {
                ArithOutcome::Closed(root) => root,
                other @ (ArithOutcome::Model(_) | ArithOutcome::Stopped(_)) => {
                    panic!("算術の経路が閉じなかった: {other:?}")
                }
            };
            let mut current = root;
            for _ in 0..consumes {
                current = match tree
                    .push_refutation(RefutationNode::Consume(current), meter)
                    .expect("反証の節の計上")
                {
                    Ok(index) => index,
                    Err(failure) => panic!("反証の節を足せない: {failure:?}"),
                };
            }
            let certificate = match tree
                .push_certificate(CertificateNode::Refute(current), meter)
                .expect("証明書の節の計上")
            {
                Ok(index) => index,
                Err(failure) => panic!("証明書の節を足せない: {failure:?}"),
            };
            match tree.set_root(certificate, meter).expect("根の計上") {
                Ok(()) => {}
                Err(failure) => panic!("根を決められない: {failure:?}"),
            }
        });

        let (result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            check_certificate(std::slice::from_ref(premise), goal, &tree, meter)
        });
        assert_eq!(result, Ok(()), "検査器が受理しなかった: {result:?}");
        assert_eq!(usage.reserved, 0, "検査の終わりの予約数");
        tree
    }

    /// 反証の木の `Derive` の節の数を返す。
    fn derive_nodes(tree: &CertificateTree) -> Vec<(Vec<(u32, i128)>, Linear)> {
        let Some(CertIx(0)) = tree.root() else {
            panic!("証明書の根が無い");
        };
        let Some(CertificateNode::Refute(root)) = tree.certificate(CertIx(0)) else {
            panic!("証明書の根が refute でない");
        };
        let mut pending = vec![*root];
        let mut found = Vec::new();
        while let Some(index) = pending.pop() {
            match tree.refutation(index).expect("反証の節") {
                RefutationNode::Derive(step, next) => {
                    if let LinearStep::Combine { terms, expected } = step {
                        found.push((terms.clone(), expected.clone()));
                    }
                    pending.push(*next);
                }
                RefutationNode::Consume(next)
                | RefutationNode::DiscardTodo(next)
                | RefutationNode::DiscardFact(_, next)
                | RefutationNode::Builtin(_, next) => pending.push(*next),
                RefutationNode::Cases(left, right) | RefutationNode::Split { left, right, .. } => {
                    pending.push(*left);
                    pending.push(*right);
                }
                RefutationNode::CloseLinear(_) | RefutationNode::CloseAtom { .. } => {}
            }
        }
        found
    }

    /// 反証の木の `Derive` の段を、根から辿った順に返す。
    fn derive_steps(tree: &CertificateTree) -> Vec<LinearStep> {
        let Some(CertIx(0)) = tree.root() else {
            panic!("証明書の根が無い");
        };
        let Some(CertificateNode::Refute(root)) = tree.certificate(CertIx(0)) else {
            panic!("証明書の根が refute でない");
        };
        let mut pending = vec![*root];
        let mut found = Vec::new();
        while let Some(index) = pending.pop() {
            match tree.refutation(index).expect("反証の節") {
                RefutationNode::Derive(step, next) => {
                    found.push(step.clone());
                    pending.push(*next);
                }
                RefutationNode::Consume(next)
                | RefutationNode::DiscardTodo(next)
                | RefutationNode::DiscardFact(_, next)
                | RefutationNode::Builtin(_, next) => pending.push(*next),
                RefutationNode::Cases(left, right) | RefutationNode::Split { left, right, .. } => {
                    pending.push(*left);
                    pending.push(*right);
                }
                RefutationNode::CloseLinear(_) | RefutationNode::CloseAtom { .. } => {}
            }
        }
        found
    }

    /// 差 `left − right`。
    fn sub(left: Term, right: Term) -> Term {
        Term::Add(Box::new(left), Box::new(Term::Neg(Box::new(right))))
    }

    /// 一変数の上下端の衝突 `x ≤ 0 ∧ 1 ≤ x` を、区間の経路が二つの事実の
    /// 結合と `closeLinear` で閉じる。
    ///
    /// 事実の位置は前提の連言の葉の順（`x ≤ 0` が 0、`1 ≤ x` が 1）である。
    /// 導出した式は全ての係数 0・上端 −1 になり、検査器が受理する。
    #[test]
    fn interval_conflict_is_closed() {
        let premise = and(le(var(0), int(0)), le(int(1), var(0)));
        let goal = Pred::False;
        // 鍵は前提の二つの葉から `x` が二つ（重複を残す）できる。二つ目の位置は
        // 常に零であり、区間の経路は一つ目の鍵だけを見る。
        let facts = vec![(0, linear(vec![1, 0], 0)), (1, linear(vec![-1, 0], -1))];
        let tree = check_closed(&premise, &goal, &facts, 2, 5);
        let derives = derive_nodes(&tree);
        assert_eq!(derives.len(), 1, "Derive の数");
        let (terms, expected) = derives.first().expect("Derive がある");
        assert_eq!(terms, &vec![(0, 1), (1, 1)], "結合する事実と乗数");
        assert_eq!(expected.coefficients, vec![0, 0], "導出した式の係数");
        assert_eq!(expected.bound, -1, "導出した式の上端");
    }

    /// 区間の経路は、閉じる根拠に使わなかった事実を証明書に書かない。
    ///
    /// 四つの事実のうち、衝突するのは `x` の上下端の二つだけである。`y` の二つの
    /// 上端は衝突しないので、`Derive` の結合の項にも証明書の節にも現れない。
    /// 閉じた証明書は `Derive` 一つと `closeLinear` 一つだけを持つ。
    #[test]
    fn interval_path_writes_only_used_facts() {
        let premise = and(
            and(le(var(0), int(0)), le(int(1), var(0))),
            and(le(var(1), int(5)), le(var(1), int(6))),
        );
        let goal = Pred::False;
        let facts = vec![
            (0, linear(vec![1, 0, 0, 0], 0)),
            (1, linear(vec![-1, 0, 0, 0], -1)),
            (2, linear(vec![0, 0, 1, 0], 5)),
            (3, linear(vec![0, 0, 1, 0], 6)),
        ];
        let tree = check_closed(&premise, &goal, &facts, 4, 9);

        let derives = derive_nodes(&tree);
        assert_eq!(derives.len(), 1, "Derive の数");
        let (terms, expected) = derives.first().expect("Derive がある");
        assert_eq!(terms, &vec![(0, 1), (1, 1)], "使った事実は衝突する二つだけ");
        assert!(
            !terms.iter().any(|(position, _)| *position >= 2),
            "衝突しない事実を使っていない: {terms:?}"
        );
        assert_eq!(expected.coefficients, vec![0, 0, 0, 0], "導出した式の係数");
        assert_eq!(expected.bound, -1, "導出した式の上端");
    }

    /// 上下端が衝突しない枝は、区間の経路が閉じたとしない。
    ///
    /// `x ≤ 5` と `0 ≤ x` は下端 0 が上端 5 を越えないので矛盾ではない。区間の
    /// 経路は閉じず、整数の解 `x = 0` が全ての事実を満たすので `Model` を返す。
    /// 証明書の節は一つも足さない。閉じる根拠が無いのに `Closed` を返す実装は、
    /// 探索に偽の証明書を渡す。
    #[test]
    fn interval_without_conflict_is_not_closed() {
        let premise = and(le(var(0), int(5)), le(int(0), var(0)));
        let goal = Pred::False;
        let keys = keys_for(&premise, &goal);
        let facts = vec![(0, linear(vec![1, 0], 5)), (1, linear(vec![-1, 0], 0))];
        let mut tree = CertificateTree::new();
        with_meter(u64::MAX, NoRecord, |meter| {
            let mut measures = ProofMeasures::default();
            match close_branch(&keys, &facts, 2, &mut tree, meter, &mut measures) {
                ArithOutcome::Model(model) => {
                    assert!(!model.is_empty(), "整数の割当を返す");
                    assert_model_satisfies(&facts, &model);
                }
                other @ (ArithOutcome::Closed(_) | ArithOutcome::Stopped(_)) => {
                    panic!("衝突しないのに閉じた: {other:?}")
                }
            }
        });
        assert_eq!(tree.node_count(), 0, "証明書の節の数");
    }

    /// 三つの鍵の差の負の閉路 `x − y ≤ 0 ∧ y − z ≤ 0 ∧ z − x ≤ −1` を、
    /// 差分の経路が三つの事実の結合と `closeLinear` で閉じる。
    ///
    /// 各区間の経路は二つの非零の係数を持つ事実を辺にしないので閉じない。差分の
    /// 経路は三つの事実を辺とするグラフの負の閉路を見つけ、乗数 1 の結合で全ての
    /// 係数 0・上端 −1 の式を `Derive` で足す。検査器が受理する。
    #[test]
    fn negative_cycle_is_closed() {
        let premise = and(
            and(
                le(sub(var(0), var(1)), int(0)),
                le(sub(var(1), var(2)), int(0)),
            ),
            le(sub(var(2), var(0)), int(-1)),
        );
        let goal = Pred::False;
        // 鍵は葉の順に `x`・`y`・`y`・`z`・`z`・`x` と重複を残す。線形化は
        // 同じ鍵の最初の位置を引くので、三つの事実の係数は次の六つの位置になる。
        let facts = vec![
            (0, linear(vec![1, -1, 0, 0, 0, 0], 0)),
            (1, linear(vec![0, 1, 0, -1, 0, 0], 0)),
            (2, linear(vec![-1, 0, 0, 1, 0, 0], -1)),
        ];
        let tree = check_closed(&premise, &goal, &facts, 3, 7);
        let derives = derive_nodes(&tree);
        assert_eq!(derives.len(), 1, "Derive の数");
        let (terms, expected) = derives.first().expect("Derive がある");
        assert_eq!(terms.len(), 3, "結合する事実の数");
        for (position, multiplier) in terms {
            assert!(*position <= 2, "閉路の外の事実を使っている: {position}");
            assert_eq!(*multiplier, 1, "乗数");
        }
        assert_eq!(
            expected.coefficients,
            vec![0, 0, 0, 0, 0, 0],
            "導出した式の係数"
        );
        assert_eq!(expected.bound, -1, "導出した式の上端");
    }

    /// 一変数の ±1 の事実を辺に混ぜた負の閉路
    /// `x − y ≤ −1 ∧ y ≤ 0 ∧ −x ≤ 0` を、差分の経路が閉じる。
    ///
    /// 区間の経路は `y` の上端 0 と `x` の下端 0 を見るだけで、二つの鍵の間の
    /// 差の辺を読まないので閉じない。差分の経路は `定数 → y → x → 定数` の閉路を
    /// 見つけ、三つの事実を乗数 1 で結合した全ての係数 0・上端 −1 の式で閉じる。
    /// 一変数の ±1 の事実を「定数との差」の辺にすることを確かめる。
    #[test]
    fn negative_cycle_with_single_variable_edges_is_closed() {
        let premise = and(
            and(le(sub(var(0), var(1)), int(-1)), le(var(1), int(0))),
            le(Term::Neg(Box::new(var(0))), int(0)),
        );
        let goal = Pred::False;
        // 鍵は `x`・`y`・`y`・`x` の順に重複を残す。`x` の位置は 0、`y` の位置は 1。
        let facts = vec![
            (0, linear(vec![1, -1, 0, 0], -1)),
            (1, linear(vec![0, 1, 0, 0], 0)),
            (2, linear(vec![-1, 0, 0, 0], 0)),
        ];
        let tree = check_closed(&premise, &goal, &facts, 3, 7);
        let derives = derive_nodes(&tree);
        assert_eq!(derives.len(), 1, "Derive の数");
        let (terms, expected) = derives.first().expect("Derive がある");
        assert_eq!(terms.len(), 3, "結合する事実の数");
        for (position, multiplier) in terms {
            assert!(*position <= 2, "閉路の外の事実を使っている: {position}");
            assert_eq!(*multiplier, 1, "乗数");
        }
        assert_eq!(expected.coefficients, vec![0, 0, 0, 0], "導出した式の係数");
        assert_eq!(expected.bound, -1, "導出した式の上端");
    }

    /// 閉路の上端の和が 0 の差のグラフは閉じない。
    ///
    /// `x − y ≤ 0 ∧ y − z ≤ 0 ∧ z − x ≤ 0` は閉路の上端の和が 0 であり、
    /// 矛盾ではない。整数の解 `x = y = z = 0` が全ての事実を満たすので `Model` を
    /// 返し、証明書の節を一つも足さない。0 の閉路を負の閉路として閉じる実装は、
    /// 探索に偽の証明書を渡す。
    #[test]
    fn non_negative_cycle_is_not_closed() {
        let premise = and(
            and(
                le(sub(var(0), var(1)), int(0)),
                le(sub(var(1), var(2)), int(0)),
            ),
            le(sub(var(2), var(0)), int(0)),
        );
        let goal = Pred::False;
        let keys = keys_for(&premise, &goal);
        let facts = vec![
            (0, linear(vec![1, -1, 0, 0, 0, 0], 0)),
            (1, linear(vec![0, 1, 0, -1, 0, 0], 0)),
            (2, linear(vec![-1, 0, 0, 1, 0, 0], 0)),
        ];
        let mut tree = CertificateTree::new();
        with_meter(u64::MAX, NoRecord, |meter| {
            let mut measures = ProofMeasures::default();
            match close_branch(&keys, &facts, 3, &mut tree, meter, &mut measures) {
                ArithOutcome::Model(model) => {
                    assert!(!model.is_empty(), "整数の割当を返す");
                    assert_model_satisfies(&facts, &model);
                }
                other @ (ArithOutcome::Closed(_) | ArithOutcome::Stopped(_)) => {
                    panic!("閉路の上端の和が 0 なのに閉じた: {other:?}")
                }
            }
        });
        assert_eq!(tree.node_count(), 0, "証明書の節の数");
    }

    /// 線形の矛盾 `2·x + 2·y ≤ 0 ∧ −x − y ≤ −1` を FM が一つの `Combine` で閉じる。
    ///
    /// 消す鍵の係数が 2 と −1 で大きさが違うので、正の式の乗数は 1（相手の負の
    /// 係数の絶対値）、負の式の乗数は 2（相手の正の係数）になる。乗数を入れ替える
    /// 実装は係数が 0 にならず、この矛盾を閉じない。区間の経路は二つ以上の非零の
    /// 係数を持つ事実を使わず、差分の経路も同じ符号の係数だけの式を辺にしないので、
    /// どちらも閉じない。FM は x を消して全ての係数が 0・上端 −2 の式を作り、使った
    /// 二つの事実だけを `Derive` に書く。比べる入口は Lean の `LinearStep.check`
    /// （`linearCombination`）であり、証明書は `Certificate.check`
    /// （`check_certificate`）が受理することを確かめる。
    #[test]
    fn fourier_motzkin_closes_linear_contradiction() {
        let premise = and(
            le(scale(2, add(var(0), var(1))), int(0)),
            le(Term::Neg(Box::new(add(var(0), var(1)))), int(-1)),
        );
        let goal = Pred::False;
        // 鍵は `x`・`y`・`x`・`y` の順に重複を残す。
        let facts = vec![
            (0, linear(vec![2, 2, 0, 0], 0)),
            (1, linear(vec![-1, -1, 0, 0], -1)),
        ];
        assert_fast_paths_do_not_close(&premise, &goal, &facts, 2);
        let tree = check_closed(&premise, &goal, &facts, 2, 5);
        let derives = derive_nodes(&tree);
        assert_eq!(derives.len(), 1, "Derive の数");
        let (terms, expected) = derives.first().expect("Derive がある");
        assert_eq!(
            terms,
            &vec![(0, 1), (1, 2)],
            "正の式は 1 倍、負の式は 2 倍（乗数を入れ替えない）"
        );
        assert_eq!(expected.coefficients, vec![0, 0, 0, 0], "導出した式の係数");
        assert_eq!(expected.bound, -2, "導出した式の上端");
    }

    /// 有理数の解だけを持つ系を、消去と丸めの段が閉じない。
    ///
    /// `x + y ≤ 1 ∧ 1 ≤ x + y ∧ x ≤ y ∧ y ≤ x` は x = y = 1/2 という有理数の解
    /// だけを持ち、整数の解を持たない。しかし四つの事実の係数の最大公約数はどれも
    /// 1 なので、丸めの段は何も引き締めず、消去は閉じない。有理数の解がある系を
    /// 閉じたり、公約数 1 の事実を勝手に変えたりしてはならない。比べる入口は
    /// FM の `close_fourier_motzkin` であり、証明書の節を一つも足さないことを
    /// 確かめる。
    ///
    /// 整数の分枝（`integer`）は、この系を切断点 0 で分けて閉じる。
    /// 分枝の側は `branch_and_bound_closes_integer_gap` が確かめる。ここでは
    /// 消去と丸めだけが閉じないことを見る。
    #[test]
    fn fourier_motzkin_reports_rational_feasibility() {
        let premise = and(
            and(
                le(add(var(0), var(1)), int(1)),
                le(Term::Neg(Box::new(add(var(0), var(1)))), int(-1)),
            ),
            and(
                le(sub(var(0), var(1)), int(0)),
                le(sub(var(1), var(0)), int(0)),
            ),
        );
        let goal = Pred::False;
        // 鍵は葉の順に `x`・`y` を重複を残して足す。線形化は同じ鍵の最初の位置を
        // 引くので、四つの事実は先頭の二つの位置だけに係数を持つ。
        let facts = vec![
            (0, linear(vec![1, 1, 0, 0, 0, 0, 0, 0], 1)),
            (1, linear(vec![-1, -1, 0, 0, 0, 0, 0, 0], -1)),
            (2, linear(vec![1, -1, 0, 0, 0, 0, 0, 0], 0)),
            (3, linear(vec![-1, 1, 0, 0, 0, 0, 0, 0], 0)),
        ];
        assert_fast_paths_do_not_close(&premise, &goal, &facts, 4);
        let keys = keys_for(&premise, &goal);
        let mut tree = CertificateTree::new();
        with_meter(u64::MAX, NoRecord, |meter| {
            let mut measures = ProofMeasures::default();
            let closed =
                fm::close_fourier_motzkin(&keys, &facts, 4, &mut tree, meter, &mut measures, false);
            assert!(
                matches!(closed, Ok(fm::FourierMotzkin::Feasible(_))),
                "有理数の解があるのに消去と丸めが閉じた"
            );
        });
        assert_eq!(tree.node_count(), 0, "証明書の節の数");
    }

    /// 奇数 `2·x = 1` を、二つの事実の丸めと結合で閉じる。
    ///
    /// 整数の解は無い。FM はまず丸めずに消去し、0 ≤ 0 の恒真の式だけを作って
    /// 閉じない。次に `2·x ≤ 1` を `x ≤ ⌊1/2⌋ = 0` に、`−2·x ≤ −1` を
    /// `−x ≤ ⌊−1/2⌋ = −1` に丸め、二つの丸めた事実を乗数 1 で結合して 0 ≤ −1 を
    /// 導く。証明書は丸めの二つの `Round` と一つの `Combine` を持ち、丸めた式を
    /// 書かずに使わない。比べる入口は Lean の `LinearStep.check` と
    /// `Certificate.check`（`check_certificate`）である。
    #[test]
    fn odd_equation_is_closed_by_rounding() {
        let premise = and(le(scale(2, var(0)), int(1)), le(int(1), scale(2, var(0))));
        let goal = Pred::False;
        // 鍵は `x`・`x` の順に重複を残す。二つ目の位置は常に零である。
        let facts = vec![(0, linear(vec![2, 0], 1)), (1, linear(vec![-2, 0], -1))];
        assert_fast_paths_do_not_close(&premise, &goal, &facts, 2);
        let tree = check_closed(&premise, &goal, &facts, 2, 5);
        let steps = derive_steps(&tree);
        assert_eq!(steps.len(), 3, "Round 二つと Combine 一つ");
        match &steps[0] {
            LinearStep::Round {
                source,
                divisor,
                expected,
            } => {
                assert_eq!(*source, 0, "一つ目の丸めの元の事実");
                assert_eq!(*divisor, 2, "一つ目の除数");
                assert_eq!(expected.coefficients, vec![1, 0], "x ≤ 0");
                assert_eq!(expected.bound, 0, "2·x ≤ 1 の上端の床");
            }
            other => panic!("一つ目が Round でない: {other:?}"),
        }
        match &steps[1] {
            LinearStep::Round {
                source,
                divisor,
                expected,
            } => {
                assert_eq!(*source, 1, "二つ目の丸めの元の事実");
                assert_eq!(*divisor, 2, "二つ目の除数");
                assert_eq!(expected.coefficients, vec![-1, 0], "−x ≤ −1");
                assert_eq!(expected.bound, -1, "−2·x ≤ −1 の上端の床");
            }
            other => panic!("二つ目が Round でない: {other:?}"),
        }
        match &steps[2] {
            LinearStep::Combine { terms, expected } => {
                assert_eq!(
                    terms,
                    &vec![(2, 1), (3, 1)],
                    "丸めた二つの事実を乗数 1 で結合する"
                );
                assert_eq!(expected.coefficients, vec![0, 0], "導出した式の係数");
                assert_eq!(expected.bound, -1, "導出した式の上端");
            }
            other => panic!("三つ目が Combine でない: {other:?}"),
        }
    }

    /// 負の上端を零方向でなく、負の無限大の向きへ丸める。
    ///
    /// `2·x = −3`（`2·x ≤ −3 ∧ −3 ≤ 2·x`）は x = −3/2 という有理数の解だけを
    /// 持ち、整数の解を持たない。丸めは `−3/2` を `−2`、`3/2` を `1` にし、
    /// 二つの事実を `x ≤ −2` と `−x ≤ 1` にする。二つを結合すると `0 ≤ −1` で
    /// 閉じる。零方向に丸める実装は `−1` と `1` を作り、結合の上端が `0` に
    /// なって閉じないので、このテストは落ちる。丸めた式は `Round` の導出として
    /// 書いてから使う。比べる入口は Lean の `LinearStep.check`
    /// （`Linear.round_sound` の `−3/2 = −2`）と `Certificate.check`
    /// （`check_certificate`）である。
    #[test]
    fn negative_bound_rounds_down() {
        let premise = and(le(scale(2, var(0)), int(-3)), le(int(-3), scale(2, var(0))));
        let goal = Pred::False;
        // 鍵は `x`・`x` の順に重複を残す。二つ目の位置は常に零である。
        let facts = vec![(0, linear(vec![2, 0], -3)), (1, linear(vec![-2, 0], 3))];
        assert_fast_paths_do_not_close(&premise, &goal, &facts, 2);
        let tree = check_closed(&premise, &goal, &facts, 2, 5);
        let steps = derive_steps(&tree);
        assert_eq!(steps.len(), 3, "Round 二つと Combine 一つ");
        match &steps[0] {
            LinearStep::Round {
                divisor, expected, ..
            } => {
                assert_eq!(*divisor, 2, "一つ目の除数");
                assert_eq!(expected.coefficients, vec![1, 0], "x ≤ −2");
                assert_eq!(expected.bound, -2, "⌊−3/2⌋ は −2（零方向なら −1）");
            }
            other => panic!("一つ目が Round でない: {other:?}"),
        }
        match &steps[1] {
            LinearStep::Round {
                divisor, expected, ..
            } => {
                assert_eq!(*divisor, 2, "二つ目の除数");
                assert_eq!(expected.coefficients, vec![-1, 0], "−x ≤ 1");
                assert_eq!(expected.bound, 1, "⌊3/2⌋ は 1（零方向でも 1）");
            }
            other => panic!("二つ目が Round でない: {other:?}"),
        }
        match &steps[2] {
            LinearStep::Combine { terms, expected } => {
                assert_eq!(terms, &vec![(2, 1), (3, 1)], "丸めた二つの事実の結合");
                assert_eq!(expected.coefficients, vec![0, 0], "導出した式の係数");
                assert_eq!(expected.bound, -1, "上端は −2 + 1");
            }
            other => panic!("三つ目が Combine でない: {other:?}"),
        }
    }

    /// 値依存の鍵（`Local` と `ArgSlot`）でも FM が消去で閉じる。
    ///
    /// `local + arg ≤ 1 ∧ 1 ≤ local ∧ 1 ≤ arg` を local・arg の順に消す。区間と差分の
    /// 経路は閉じない。証明書には二つの `Combine` があり、`Local` と `ArgSlot` の
    /// 項がそのまま鍵の表の位置になる。比べる入口は Lean の `LinearStep.check` で
    /// あり、証明書は `Certificate.check` が受理することを確かめる。
    #[test]
    fn value_dependent_bounds_are_closed() {
        let local_term = local(9);
        let slot_term = arg_slot(3, 0);
        let premise = and(
            and(
                le(add(local_term.clone(), slot_term.clone()), int(1)),
                le(int(1), local_term.clone()),
            ),
            le(int(1), slot_term.clone()),
        );
        let goal = Pred::False;
        // 鍵は `local`・`arg`・`local`・`arg` の順に重複を残す。
        let facts = vec![
            (0, linear(vec![1, 1, 0, 0], 1)),
            (1, linear(vec![-1, 0, 0, 0], -1)),
            (2, linear(vec![0, -1, 0, 0], -1)),
        ];
        let keys = keys_for(&premise, &goal);
        assert_eq!(keys.get(0), Some(&local_term), "一つ目の鍵は Local");
        assert_eq!(keys.get(1), Some(&slot_term), "二つ目の鍵は ArgSlot");
        assert_fast_paths_do_not_close(&premise, &goal, &facts, 3);
        let tree = check_closed(&premise, &goal, &facts, 3, 7);
        let derives = derive_nodes(&tree);
        assert_eq!(derives.len(), 2, "Derive の数");
        let (first_terms, first_expected) = derives.first().expect("一つ目の Derive");
        assert_eq!(
            first_terms,
            &vec![(0, 1), (1, 1)],
            "一つ目の結合の事実と乗数"
        );
        assert_eq!(first_expected.coefficients, vec![0, 1, 0, 0], "arg ≤ 0");
        assert_eq!(first_expected.bound, 0, "一つ目の上端");
        let (second_terms, second_expected) = derives.get(1).expect("二つ目の Derive");
        assert_eq!(
            second_terms,
            &vec![(3, 1), (2, 1)],
            "二つ目の結合の事実と乗数"
        );
        assert_eq!(
            second_expected.coefficients,
            vec![0, 0, 0, 0],
            "二つ目の係数"
        );
        assert_eq!(second_expected.bound, -1, "二つ目の上端");
    }

    /// 三変数の和の矛盾 `x + y ≤ 1 ∧ 1 ≤ x ∧ 1 ≤ y` は区間と差分の経路では閉じず、
    /// FM の二回の消去で閉じる。
    ///
    /// 区間の経路は二つ以上の非零の係数を持つ `x + y ≤ 1` を使わず、差分の経路も
    /// 同じ符号の係数だけの式を辺にしない。FM は x を消して `y ≤ 0` を作り、次に y を
    /// 消して全ての係数が 0・上端 −1 の式を作る。証明書には二つの `Combine` があり、
    /// 検査器が受理する。
    #[test]
    fn three_variable_sum_needs_elimination() {
        let premise = and(
            and(le(add(var(0), var(1)), int(1)), le(int(1), var(0))),
            le(int(1), var(1)),
        );
        let goal = Pred::False;
        // 鍵は `x`・`y`・`x`・`y` の順に重複を残す。
        let facts = vec![
            (0, linear(vec![1, 1, 0, 0], 1)),
            (1, linear(vec![-1, 0, 0, 0], -1)),
            (2, linear(vec![0, -1, 0, 0], -1)),
        ];
        assert_fast_paths_do_not_close(&premise, &goal, &facts, 3);
        let tree = check_closed(&premise, &goal, &facts, 3, 7);
        let derives = derive_nodes(&tree);
        assert_eq!(derives.len(), 2, "Combine の数");
        let (first_terms, first_expected) = derives.first().expect("一つ目の Derive");
        assert_eq!(first_terms, &vec![(0, 1), (1, 1)], "x を消す結合");
        assert_eq!(first_expected.coefficients, vec![0, 1, 0, 0], "y ≤ 0");
        assert_eq!(first_expected.bound, 0, "一つ目の上端");
        let (second_terms, second_expected) = derives.get(1).expect("二つ目の Derive");
        assert_eq!(second_terms, &vec![(3, 1), (2, 1)], "y を消す結合");
        assert_eq!(
            second_expected.coefficients,
            vec![0, 0, 0, 0],
            "二つ目の係数"
        );
        assert_eq!(second_expected.bound, -1, "二つ目の上端");
    }

    /// FM は、閉じる根拠に使わなかった組を証明書に書かない。
    ///
    /// `x + y ≤ 1` と `−x − y ≤ −1` の組は消去の段で作られるが、恒真の式
    /// `0 ≤ 0` になるので捨てる。矛盾は `3·y ≤ 0` と `2 ≤ 2·y` の組から導かれ、
    /// 証明書の `Derive` はその一組だけを持つ。ここの乗数は 2 と 3 で大きさが違い、
    /// 使わなかった組を書き足す実装と、乗数を入れ替える実装の両方を捕まえる。
    /// 比べる入口は Lean の `LinearStep.check` であり、証明書は
    /// `Certificate.check` が受理することを確かめる。
    #[test]
    fn fourier_motzkin_writes_only_used_pairs() {
        let premise = and(
            and(
                and(
                    le(add(var(0), var(1)), int(1)),
                    le(Term::Neg(Box::new(add(var(0), var(1)))), int(-1)),
                ),
                le(scale(3, var(1)), int(0)),
            ),
            le(int(2), scale(2, var(1))),
        );
        let goal = Pred::False;
        // 鍵は `x`・`y`・`x`・`y`・`y`・`y` の順に重複を残す。
        let facts = vec![
            (0, linear(vec![1, 1, 0, 0, 0, 0], 1)),
            (1, linear(vec![-1, -1, 0, 0, 0, 0], -1)),
            (2, linear(vec![0, 3, 0, 0, 0, 0], 0)),
            (3, linear(vec![0, -2, 0, 0, 0, 0], -2)),
        ];
        assert_fast_paths_do_not_close(&premise, &goal, &facts, 4);
        let tree = check_closed(&premise, &goal, &facts, 4, 9);
        let derives = derive_nodes(&tree);
        assert_eq!(derives.len(), 1, "Derive の数");
        let (terms, expected) = derives.first().expect("Derive がある");
        assert_eq!(
            terms,
            &vec![(2, 2), (3, 3)],
            "使わなかった組 (0, 1) を書かず、乗数も入れ替えない"
        );
        assert_eq!(
            expected.coefficients,
            vec![0, 0, 0, 0, 0, 0],
            "導出した式の係数"
        );
        assert_eq!(expected.bound, -6, "導出した式の上端");
    }

    /// FM の結合で保存幅を超える問い。
    ///
    /// `(2^70+1)·x + y ≤ 0` と `−(2^70−1)·x + y ≤ −1` の `x` を消すと、正の式の
    /// 乗数は `2^70−1`、負の式の乗数は `2^70+1` になる。二つの最大公約数は 1 なので、
    /// 割っても小さくならない。y の係数は両方 1 で、積 `(2^70+1)·(2^70−1) = 2^140−1`
    /// は `i128` の上端（`2^127 − 1`）を超える。それぞれの事実の係数の最大公約数も
    /// 1 なので、丸めでも小さくならない。係数の大きさは利用者の項の係数から作れるので、
    /// 表現外は steps の超過とは別の停止として扱う
    /// （設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
    /// `y` にも負の式 `−y ≤ 0` を足し、`x`（正1・負1）から先に消す順でも結合が
    /// 必ず溢れる形にする（`y` を先に消すと溢れずに解けてしまうため）。
    fn huge_coefficient_query() -> (Pred, Pred, Vec<(u32, Linear)>) {
        let huge = (1_i128 << 70) + 1;
        let other = -((1_i128 << 70) - 1);
        let premise = and(
            le(add(scale(huge, var(0)), var(1)), int(0)),
            le(add(scale(other, var(0)), var(1)), int(-1)),
        );
        // 鍵は `x`・`y`・`x`・`y` の順に重複を残す。
        let facts = vec![
            (0, linear(vec![huge, 1, 0, 0], 0)),
            (1, linear(vec![other, 1, 0, 0], -1)),
            (2, linear(vec![0, -1, 0, 0], 0)),
        ];
        (premise, Pred::False, facts)
    }

    /// 結合の積が保存幅を超えたら、`CoefficientRepresentation` で止める。
    ///
    /// 同じ問いを十分な上限で走らせ、区間と差分の速い経路が閉じないこと、FM が
    /// 結合の乗算で止まること、証明書の節を一つも足さないことを確かめる。
    /// 表現外の組を捨てて消去を続ける実装や、表現外を steps の超過へ写す実装は
    /// 落ちる。比べる入口は `ArithOutcome`（`close_branch`）である。
    #[test]
    fn large_coefficients_stop_as_representation() {
        let (premise, goal, facts) = huge_coefficient_query();
        assert_fast_paths_do_not_close(&premise, &goal, &facts, 3);
        let keys = keys_for(&premise, &goal);
        let mut tree = CertificateTree::new();
        let (result, usage, log) = with_meter(u64::MAX, ActionLog::default(), |meter| {
            let mut measures = ProofMeasures::default();
            close_branch(&keys, &facts, 3, &mut tree, meter, &mut measures)
        });
        assert_eq!(
            result,
            ArithOutcome::Stopped(ProofStop::CoefficientRepresentation),
            "保存幅の外の係数は表現外で止まる"
        );
        assert_eq!(tree.node_count(), 0, "止まった枝に証明書の節を足さない");
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        // 表現外の停止の後に丸めを試すので、最後の操作は Mul とは限らない。
        // 保存幅を超えた結合の乗算が記録にあり、そこで止まることを見る。
        assert!(
            log.actions.iter().any(|action| matches!(
                action,
                Action::Work {
                    phase: Phase::Search,
                    op: Operation::Mul,
                }
            )),
            "保存幅を超えたのは結合の乗算である"
        );
    }

    /// 同じ問いを結合の乗算の直前で切る上限で走らせると、steps の超過で止まる。
    ///
    /// 上限を外した実行では表現外で止まる。上限を、その実行で保存幅を超えた
    /// 結合の乗算の直前の操作の数にすると、止まる操作がその `Mul` であり、
    /// 記録した操作が成功した操作の接頭辞と一致することを確かめる。表現外と
    /// steps の超過を同じ理由にまとめる実装は落ちる。比べる入口は `ArithOutcome`
    /// （`close_branch`）である。
    #[test]
    fn same_query_with_small_limit_stops_as_steps() {
        let (premise, goal, facts) = huge_coefficient_query();
        assert_fast_paths_do_not_close(&premise, &goal, &facts, 3);
        let keys = keys_for(&premise, &goal);

        let mut tree = CertificateTree::new();
        let (result, usage, unlimited) = with_meter(u64::MAX, ActionLog::default(), |meter| {
            let mut measures = ProofMeasures::default();
            close_branch(&keys, &facts, 3, &mut tree, meter, &mut measures)
        });
        assert_eq!(
            result,
            ArithOutcome::Stopped(ProofStop::CoefficientRepresentation),
            "上限を外すと同じ問いは表現外で止まる"
        );
        assert_eq!(usage.reserved, 0, "上限を外した実行の予約数");
        let Some(boundary) = unlimited.actions.iter().rposition(|action| {
            matches!(
                action,
                Action::Work {
                    phase: Phase::Search,
                    op: Operation::Mul,
                }
            )
        }) else {
            panic!("保存幅を超えた結合の乗算が記録に無い");
        };
        assert_eq!(
            unlimited.actions.get(boundary),
            Some(&Action::Work {
                phase: Phase::Search,
                op: Operation::Mul,
            }),
            "表現外で止まる操作は結合の乗算である"
        );

        let Some(limit) = u64::try_from(boundary).ok() else {
            panic!("操作の数が u64 に収まらない");
        };
        let mut tree = CertificateTree::new();
        let (result, usage, log) = with_meter(limit, ActionLog::default(), |meter| {
            let mut measures = ProofMeasures::default();
            close_branch(&keys, &facts, 3, &mut tree, meter, &mut measures)
        });
        assert_eq!(
            result,
            ArithOutcome::Stopped(ProofStop::StepsExhausted),
            "結合の乗算の直前で切ると steps の超過になる"
        );
        assert_eq!(tree.node_count(), 0, "止まった枝に証明書の節を足さない");
        assert_eq!(usage.used, limit, "上限まで数えた");
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert_eq!(
            log.actions.as_slice(),
            &unlimited.actions[..boundary],
            "止まった実行の操作は、成功した操作の接頭辞である"
        );
    }

    /// 整数の割当が全ての事実を満たすことを確かめる。
    fn assert_model_satisfies(facts: &[(u32, Linear)], model: &[(u32, i128)]) {
        let mut values = vec![0i128; model.len()];
        for (index, value) in model {
            let position = usize::try_from(*index).expect("鍵の番号が usize に収まらない");
            match values.get_mut(position) {
                Some(slot) => *slot = *value,
                None => panic!("鍵の番号 {position} が割当の外にある"),
            }
        }
        for (position, linear) in facts {
            let mut total = 0i128;
            for (index, coefficient) in linear.coefficients.iter().enumerate() {
                let value = values.get(index).copied().unwrap_or(0);
                total += coefficient * value;
            }
            assert!(
                total <= linear.bound,
                "事実 {position} を満たさない: {total} > {}",
                linear.bound
            );
        }
    }

    /// 反証の木の `Split` の節を、根から辿った順に返す。
    fn split_nodes(tree: &CertificateTree) -> Vec<(u32, i128)> {
        let Some(CertIx(0)) = tree.root() else {
            panic!("証明書の根が無い");
        };
        let Some(CertificateNode::Refute(root)) = tree.certificate(CertIx(0)) else {
            panic!("証明書の根が refute でない");
        };
        let mut pending = vec![*root];
        let mut found = Vec::new();
        while let Some(index) = pending.pop() {
            match tree.refutation(index).expect("反証の節") {
                RefutationNode::Split {
                    key,
                    cut,
                    left,
                    right,
                } => {
                    found.push((*key, *cut));
                    pending.push(*left);
                    pending.push(*right);
                }
                RefutationNode::Derive(_, next)
                | RefutationNode::Consume(next)
                | RefutationNode::DiscardTodo(next)
                | RefutationNode::DiscardFact(_, next)
                | RefutationNode::Builtin(_, next) => pending.push(*next),
                RefutationNode::Cases(left, right) => {
                    pending.push(*left);
                    pending.push(*right);
                }
                RefutationNode::CloseLinear(_) | RefutationNode::CloseAtom { .. } => {}
            }
        }
        found
    }

    /// steps で止まった実行の記録が、上限を外した実行の成功した接頭辞と、
    /// その時点の予約の取り消しに一致することを確かめる。
    ///
    /// 記録の先頭から一致する長さが、止まるまでに成功した操作の数である。
    /// その後に続く記録は、残った予約の破棄（`Destroy`）だけでなければならない。
    /// 破棄の数は、上限を外した実行の同じ位置の未消費の予約の数と一致する。
    /// 予約の生成は残り 2 を要するので、上限は成功した状態と次の操作の間にある。
    fn assert_stopped_prefix(
        stopped: &[Action],
        stopped_used: u64,
        unlimited: &[Action],
        unlimited_used: u64,
        limit: u64,
    ) {
        let recorded = u64::try_from(stopped.len()).expect("操作の数が u64 に収まらない");
        assert_eq!(stopped_used, recorded, "記録した操作と使用数の一致");
        let total = u64::try_from(unlimited.len()).expect("操作の数が u64 に収まらない");
        assert_eq!(unlimited_used, total, "上限を外した実行の使用数");

        let mut common = 0usize;
        while common < stopped.len()
            && common < unlimited.len()
            && stopped[common] == unlimited[common]
        {
            common += 1;
        }
        assert!(common < unlimited.len(), "止まった実行が最後まで進んだ");
        for action in &stopped[common..] {
            assert!(
                matches!(action, Action::Destroy { .. }),
                "停止の後の操作は残った予約の破棄だけ: {action:?}"
            );
        }
        let mut pending: i64 = 0;
        for action in &unlimited[..common] {
            match action {
                Action::Create(_) => pending += 1,
                Action::Destroy { .. } => pending -= 1,
                Action::Work { .. } => {}
            }
        }
        assert!(pending >= 0, "予約の数が負になった");
        let pending = u64::try_from(pending).expect("予約の数が u64 に収まらない");
        let rollback = u64::try_from(stopped.len() - common).expect("破棄の数が u64 に収まらない");
        assert_eq!(rollback, pending, "停止した時点の予約の数");
        let successful = u64::try_from(common).expect("操作の数が u64 に収まらない");
        assert!(
            limit >= successful.saturating_add(pending),
            "上限 {limit} が成功した状態 {} より小さい",
            successful.saturating_add(pending)
        );
        assert!(
            limit < successful.saturating_add(pending).saturating_add(2),
            "上限 {limit} では次の操作（残り 1 または 2）を行えた"
        );
    }

    /// 有理数の解だけを持つ「整数の隙間」の系。
    ///
    /// `x + y ≤ 1 ∧ 1 ≤ x + y ∧ x ≤ y ∧ y ≤ x` は x = y = 1/2 という有理数の解
    /// だけを持ち、四つの事実の係数の最大公約数はどれも 1 なので丸めも働かない。
    fn integer_gap_query() -> (Pred, Pred, Vec<(u32, Linear)>) {
        let premise = and(
            and(
                le(add(var(0), var(1)), int(1)),
                le(Term::Neg(Box::new(add(var(0), var(1)))), int(-1)),
            ),
            and(
                le(sub(var(0), var(1)), int(0)),
                le(sub(var(1), var(0)), int(0)),
            ),
        );
        // 鍵は `x`・`y` を葉ごとに足す。線形化は同じ鍵の最初の位置を引くので、
        // 四つの事実は先頭の二つの位置だけに係数を持つ。
        let facts = vec![
            (0, linear(vec![1, 1, 0, 0, 0, 0, 0, 0], 1)),
            (1, linear(vec![-1, -1, 0, 0, 0, 0, 0, 0], -1)),
            (2, linear(vec![1, -1, 0, 0, 0, 0, 0, 0], 0)),
            (3, linear(vec![-1, 1, 0, 0, 0, 0, 0, 0], 0)),
        ];
        (premise, Pred::False, facts)
    }

    /// 二段の分枝が要る系。
    ///
    /// `x + y + z = 1` と `x − y + z = 0` は y = 1/2 を強制し、x と z は
    /// 1/2 の和を保ちながら自由に動ける。根の枝は x を 0 で分け、どちらの枝でも
    /// 次に y を 0 で分けて閉じる。深さの上限 1 を置く実装は根の枝で止まる。
    fn nested_branch_query() -> (Pred, Pred, Vec<(u32, Linear)>) {
        let sum = add(add(var(0), var(1)), var(2));
        let difference = add(sub(var(0), var(1)), var(2));
        let premise = and(
            and(
                le(sum.clone(), int(1)),
                le(Term::Neg(Box::new(sum)), int(-1)),
            ),
            and(
                le(difference.clone(), int(0)),
                le(Term::Neg(Box::new(difference)), int(0)),
            ),
        );
        // 鍵は葉ごとに `x`・`y`・`z` を足す。線形化は同じ鍵の最初の位置を引く。
        let facts = vec![
            (0, linear(vec![1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1)),
            (1, linear(vec![-1, -1, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0], -1)),
            (2, linear(vec![1, -1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 0)),
            (3, linear(vec![-1, 1, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 0)),
        ];
        (premise, Pred::False, facts)
    }

    /// 整数の隙間を分枝で閉じる。
    ///
    /// 四つの事実は有理数の解 x = y = 1/2 だけを持ち、消去も丸めも閉じない。
    /// 分枝は小数の鍵（この実装では x）を切り下げ 0 で分ける。左の枝は x ≤ 0 を
    /// 足して y ≥ 1 と y ≤ 0 を導いて閉じ、右の枝は x ≥ 1 を足して同じく閉じる。
    /// 証明書は `split` の節を一つ持ち、左右の枝の `Derive` を指す。両方の枝を調べない実装は片方の
    /// 枝の根を持たず、検査器が `ForwardChild` などで断る。比べる入口は
    /// Lean の `CertificateKernel.split`（`R/RefutationSyntax.lean`）と
    /// `Certificate.check`（`check_certificate`）である。
    #[test]
    fn branch_and_bound_closes_integer_gap() {
        let (premise, goal, facts) = integer_gap_query();
        assert_fast_paths_do_not_close(&premise, &goal, &facts, 4);
        let keys = keys_for(&premise, &goal);
        let mut tree = CertificateTree::new();
        with_meter(u64::MAX, NoRecord, |meter| {
            let mut measures = ProofMeasures::default();
            let closed =
                fm::close_fourier_motzkin(&keys, &facts, 4, &mut tree, meter, &mut measures, false);
            assert!(
                matches!(closed, Ok(fm::FourierMotzkin::Feasible(_))),
                "消去と丸めが整数の隙間を閉じた"
            );
        });
        assert_eq!(tree.node_count(), 0, "消去の段の証明書の節の数");

        let tree = check_closed(&premise, &goal, &facts, 4, 9);
        let splits = split_nodes(&tree);
        assert_eq!(splits.len(), 1, "分枝の節の数");
        let (key, cut) = splits.first().expect("分枝の節がある");
        assert!(*key < 2, "小数の鍵 x か y で分ける: {key}");
        assert_eq!(*cut, 0, "切り下げ 0 で分ける");
        let derives = derive_nodes(&tree);
        assert!(
            derives.len() >= 2,
            "左右の枝の導出が証明書に無い: {}",
            derives.len()
        );
    }

    /// 整数の解がある系は、その割当を全ての事実を確かめてから返す。
    ///
    /// `x + y ≤ 2 ∧ 1 ≤ x ∧ 1 ≤ y` は x = y = 1 という整数の解を持つ。後ろ向きの
    /// 代入は x = y = 1 を選び、四つの鍵の位置（重複を含む）に同じ値を写す。
    /// 証明書の節は一つも足さない。小数を丸めて候補にする実装や、事実を確かめずに
    /// 候補を返す実装を捕まえる。
    #[test]
    fn integer_model_is_returned() {
        let premise = and(
            and(le(add(var(0), var(1)), int(2)), le(int(1), var(0))),
            le(int(1), var(1)),
        );
        let goal = Pred::False;
        let keys = keys_for(&premise, &goal);
        // 鍵は葉の順に `x`・`y`・`x`・`y` である。
        let facts = vec![
            (0, linear(vec![1, 1, 0, 0], 2)),
            (1, linear(vec![-1, 0, 0, 0], -1)),
            (2, linear(vec![0, -1, 0, 0], -1)),
        ];
        let mut tree = CertificateTree::new();
        let (result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut measures = ProofMeasures::default();
            close_branch(&keys, &facts, 3, &mut tree, meter, &mut measures)
        });
        match result {
            ArithOutcome::Model(model) => {
                assert_eq!(
                    model,
                    vec![(0, 1), (1, 1), (2, 1), (3, 1)],
                    "重複した鍵にも同じ値を割り当てる"
                );
                assert_model_satisfies(&facts, &model);
            }
            other @ (ArithOutcome::Closed(_) | ArithOutcome::Stopped(_)) => {
                panic!("整数の解があるのに候補を返さない: {other:?}")
            }
        }
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert_eq!(tree.node_count(), 0, "証明書の節の数");
    }

    /// 重複した鍵へ値を写す直前に上限が尽きたら、その位置を書き換えない。
    ///
    /// 鍵 `x` が二度現れる表で、二つ目の位置を最初の位置の値へ写す操作の直前に
    /// 予算を尽くす。書き換えてから数える実装は、止まった位置に値を写してしまう。
    #[test]
    fn unify_stops_before_writing_a_duplicate() {
        let x = var(0);
        let (keys, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            KeyTable::from_keys(vec![x.clone(), x.clone()], Phase::Normalize, meter)
                .expect("鍵の表")
        });
        let mut written = [
            rational::Rational::integer(7),
            rational::Rational::integer(0),
        ];
        let (result, _, log) = with_meter(u64::MAX, ActionLog::default(), |meter| {
            integer::unify(&keys, &mut written, meter)
        });
        result.expect("写す操作が計上で止まった");
        assert_eq!(
            written,
            [
                rational::Rational::integer(7),
                rational::Rational::integer(7)
            ],
            "重複した鍵にも同じ値を写す"
        );
        // 上限を外した実行の最後の操作が、二つ目の位置を写す `Element` である。
        let Some(Action::Work {
            op: Operation::Element,
            ..
        }) = log.actions.last()
        else {
            panic!("最後の操作が写す Element でない: {:?}", log.actions.last());
        };
        let limit = u64::try_from(log.actions.len() - 1).expect("操作の数が u64 に収まらない");
        let mut stopped = [
            rational::Rational::integer(7),
            rational::Rational::integer(0),
        ];
        let (result, _, _) = with_meter(limit, NoRecord, |meter| {
            integer::unify(&keys, &mut stopped, meter)
        });
        assert_eq!(result, Err(ProofStop::StepsExhausted));
        assert_eq!(
            stopped,
            [
                rational::Rational::integer(7),
                rational::Rational::integer(0)
            ],
            "止まった位置を書き換えていない"
        );
    }

    /// 消した鍵の値を写す直前に上限が尽きたら、その位置を書き換えない。
    ///
    /// `x = y = 1/2` だけを解に持つ系の消去の記録を使う。後ろ向きの代入は鍵を
    /// 後ろから選ぶので、最後に写す鍵 `x` の位置が止まる位置になる。書き換えて
    /// から数える実装は、止まった位置に `1/2` を写してしまう。
    #[test]
    fn back_substitute_stops_before_writing_a_key() {
        let (premise, goal, facts) = integer_gap_query();
        let keys = keys_for(&premise, &goal);
        let mut tree = CertificateTree::new();
        let (elimination, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut measures = ProofMeasures::default();
            match fm::close_fourier_motzkin(
                &keys,
                &facts,
                4,
                &mut tree,
                meter,
                &mut measures,
                false,
            ) {
                Ok(fm::FourierMotzkin::Feasible(elimination)) => elimination,
                _ => panic!("消去が有理数の解を返さない"),
            }
        });
        let width = usize::try_from(keys.len()).expect("鍵の数が usize に収まらない");
        let mut written: Vec<rational::Rational> = Vec::new();
        let (result, _, log) = with_meter(u64::MAX, ActionLog::default(), |meter| {
            rational::back_substitute(&mut written, width, &elimination, Phase::Search, meter)
        });
        result.expect("写す操作が計上で止まった");
        assert!(
            written
                .first()
                .is_some_and(|value| *value != rational::Rational::integer(0)),
            "最後に写す鍵 x の値が 0 でない: {written:?}"
        );
        let Some(Action::Work {
            op: Operation::Element,
            ..
        }) = log.actions.last()
        else {
            panic!("最後の操作が写す Element でない: {:?}", log.actions.last());
        };
        let limit = u64::try_from(log.actions.len() - 1).expect("操作の数が u64 に収まらない");
        let mut stopped: Vec<rational::Rational> = Vec::new();
        let (result, _, _) = with_meter(limit, NoRecord, |meter| {
            rational::back_substitute(&mut stopped, width, &elimination, Phase::Search, meter)
        });
        assert_eq!(result, Err(ProofStop::StepsExhausted));
        assert_eq!(
            stopped.first(),
            Some(&rational::Rational::integer(0)),
            "止まった位置を書き換えていない"
        );
        assert_eq!(stopped.get(1..), written.get(1..), "先に決めた鍵の値は残る");
    }

    /// 分枝の両方の枝の消去をやり直す仕事を数える。
    ///
    /// 整数の隙間の系を上限を外して解き、左右の枝をそれぞれ単独で解いた使用数と
    /// 比べる。全体の使用数は左右の枝の使用数の和より大きい。片方の枝の消去を
    /// やり直さずに親の結果を使い回す実装は、和より小さくなる。左右の枝の証明書は、
    /// その枝の事実だけを持つ検査器の枝で受理される（左の枝の事実が右の枝に
    /// 残っていれば、右の枝の `CloseLinear` は矛盾でなくなり、検査器が断る）。
    #[test]
    fn each_split_branch_is_counted() {
        let (premise, goal, facts) = integer_gap_query();
        let keys = keys_for(&premise, &goal);
        let mut tree = CertificateTree::new();
        let (result, usage, log) = with_meter(u64::MAX, ActionLog::default(), |meter| {
            let mut measures = ProofMeasures::default();
            close_branch(&keys, &facts, 4, &mut tree, meter, &mut measures)
        });
        assert!(
            matches!(result, ArithOutcome::Closed(_)),
            "整数の隙間が閉じない: {result:?}"
        );
        assert_eq!(usage.reserved, 0, "全体の終わりの予約数");
        assert_eq!(
            usage.used,
            u64::try_from(log.actions.len()).expect("操作の数が u64 に収まらない"),
            "全体の使用数と記録した操作の一致"
        );

        let mut left_facts = facts.clone();
        left_facts.push((4, linear(vec![1, 0, 0, 0, 0, 0, 0, 0], 0)));
        let mut left_tree = CertificateTree::new();
        let (left_result, left_usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut measures = ProofMeasures::default();
            close_branch(&keys, &left_facts, 5, &mut left_tree, meter, &mut measures)
        });
        assert!(
            matches!(left_result, ArithOutcome::Closed(_)),
            "左の枝が閉じない: {left_result:?}"
        );

        let mut right_facts = facts.clone();
        right_facts.push((4, linear(vec![-1, 0, 0, 0, 0, 0, 0, 0], -1)));
        let mut right_tree = CertificateTree::new();
        let (right_result, right_usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut measures = ProofMeasures::default();
            close_branch(
                &keys,
                &right_facts,
                5,
                &mut right_tree,
                meter,
                &mut measures,
            )
        });
        assert!(
            matches!(right_result, ArithOutcome::Closed(_)),
            "右の枝が閉じない: {right_result:?}"
        );

        assert!(
            usage.used >= left_usage.used.saturating_add(right_usage.used),
            "全体 {} が左右の枝の和 {} より小さい",
            usage.used,
            left_usage.used.saturating_add(right_usage.used)
        );
        assert!(
            usage.used > left_usage.used && usage.used > right_usage.used,
            "分枝の節と取り消しの仕事が数えられていない: 全体 {}、左 {}、右 {}",
            usage.used,
            left_usage.used,
            right_usage.used
        );
    }

    /// 分枝は深さの上限を置かず、steps の上限だけで止まる。
    ///
    /// 二段の分枝が要る系を上限を外して解くと閉じ、証明書には三つの `Split` が
    /// 入る（深さは 2 以上）。同じ実行を途中の上限で切ると
    /// `StepsExhausted` で止まり、記録は上限を外した実行の成功した接頭辞と、
    /// その時点の予約の取り消しに一致する。深さの定数で止める実装は、上限を
    /// 外した実行でも根の枝より先へ進まない。
    #[test]
    fn unbounded_branching_stops_by_steps_only() {
        let (premise, goal, facts) = nested_branch_query();
        let keys = keys_for(&premise, &goal);
        let mut tree = CertificateTree::new();
        let (result, usage, log) = with_meter(u64::MAX, ActionLog::default(), |meter| {
            let mut measures = ProofMeasures::default();
            close_branch(&keys, &facts, 4, &mut tree, meter, &mut measures)
        });
        assert!(
            matches!(result, ArithOutcome::Closed(_)),
            "二段の分枝が閉じない: {result:?}"
        );
        assert_eq!(usage.reserved, 0, "終わりの予約数");

        let tree = check_closed(&premise, &goal, &facts, 4, 9);
        let splits = split_nodes(&tree);
        assert_eq!(splits.len(), 3, "根と左右の枝の分枝の節");
        assert!(
            splits.iter().all(|(key, _)| *key < 3),
            "小数の鍵 x・y・z のどれかで分ける: {splits:?}"
        );
        assert!(
            splits.iter().all(|(_, cut)| *cut == 0),
            "切断点はどれも 0: {splits:?}"
        );

        // 上限を半分にすると、分枝の途中で steps が尽きる。
        let boundary = u64::try_from(log.actions.len()).expect("操作の数が u64 に収まらない");
        let limit = boundary / 2;
        let mut tree = CertificateTree::new();
        let (stopped, stopped_usage, stopped_log) =
            with_meter(limit, ActionLog::default(), |meter| {
                let mut measures = ProofMeasures::default();
                close_branch(&keys, &facts, 4, &mut tree, meter, &mut measures)
            });
        assert_eq!(
            stopped,
            ArithOutcome::Stopped(ProofStop::StepsExhausted),
            "途中の上限で止まらない"
        );
        assert_eq!(tree.node_count(), 0, "止まった枝に証明書の節を足さない");
        assert_eq!(stopped_usage.reserved, 0, "止まった実行の終わりの予約数");
        assert_stopped_prefix(
            &stopped_log.actions,
            stopped_usage.used,
            &log.actions,
            usage.used,
            limit,
        );
    }

    /// 深い分枝を、Rust の関数の再帰を積まずに steps の上限まで進める。
    ///
    /// `2x + w = 1` と `2y + w = 0` は x = 1/2、y = 0、w = 0 という有理数の解を
    /// 持ち、整数の解を持たない。四つの行の係数の最大公約数はどれも 1 なので
    /// 丸めも働かず、消去は矛盾を見つけない。分枝は x の切り下げ 0 で左の枝へ
    /// 進み、左の枝はさらに x を 0.5 ずつ下げる。整数の点が無いので、この降下は
    /// steps の上限まで続く（深さの定数を置く実装は、この入力で根の枝より先へ
    /// 進まない）。
    ///
    /// 段数は `measures.appended_facts` で見る。再帰で書いた実装はこの深さで
    /// Rust のスタックをあふれさせる。上限を `u64::MAX` にしないのは、整数の点が
    /// 無い入力を最後まで走らせないためである（止まるのは steps の上限だけ）。
    /// 深さは gc-stress では小さくする（07-03「Long-running targets and policy self-tests」）。
    #[test]
    #[ignore = "long: 2,000 段以上の分枝の停止"]
    fn deep_branching_stops_by_steps_without_recursion() {
        let (limit, minimum_depth): (u64, u64) = if cfg!(feature = "gc-stress") {
            (60_000_000, 700)
        } else {
            (500_000_000, 2_000)
        };
        let (keys, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            KeyTable::from_keys(vec![var(0), var(1), var(2)], Phase::Normalize, meter)
                .expect("鍵の表")
        });
        // 鍵は x・y・w の三つである。二つの等式を、それぞれ二つの不等式で書く。
        let facts = vec![
            (0, linear(vec![2, 0, 1], 1)),
            (1, linear(vec![-2, 0, -1], -1)),
            (2, linear(vec![0, 2, 1], 0)),
            (3, linear(vec![0, -2, -1], 0)),
        ];
        let mut tree = CertificateTree::new();
        let ((result, measures), usage, _) = with_meter(limit, NoRecord, |meter| {
            let mut measures = ProofMeasures::default();
            let result = close_branch(&keys, &facts, 4, &mut tree, meter, &mut measures);
            (result, measures)
        });
        assert_eq!(
            result,
            ArithOutcome::Stopped(ProofStop::StepsExhausted),
            "深い分枝が steps の上限で止まらない"
        );
        assert_eq!(usage.used, limit, "上限まで数えた");
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert_eq!(tree.node_count(), 0, "止まった枝に証明書の節を足さない");
        assert!(
            measures.appended_facts >= minimum_depth,
            "分枝が {} 段より浅い: {}",
            minimum_depth,
            measures.appended_facts
        );
        assert_eq!(
            measures.appended_facts, measures.generated_constraints,
            "分枝ごとに事実と制約を一つずつ足す"
        );
    }
}
