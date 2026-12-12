//! 整数の丸めと整数の分枝（設計書 01-12「Core calculus formalization with refinements」）。
//!
//! 丸めは Lean の `LinearStep.round`（`R/LinearCombination.lean`）を写す。線形式の
//! 係数の最大公約数 `g` が 1 より大きいとき、各係数を `g` で割り、上端を `⌊b / g⌋`
//! に丸めた式を作る。整数の鍵では `g·x ≤ b` から `x ≤ ⌊b/g⌋` が従う。
//!
//! 上端は負の無限大の向きへ丸める（`−3/2` は `−2`）。これは Lean の
//! `LinearStep.check`（`R/LinearCombination.lean`）と同じ向きであり、言語の整数
//! 除算の零方向の切捨てとは別である。零方向に丸めると元の式より弱い式を導いた
//! ことになり、`round_sound` の条件を満たさない
//! （設計書 01-12「Core calculus formalization with refinements」）。
//!
//! 丸めた式は、証明書に `round` の導出の節として書いてから使う。
//!
//! 分枝は Lean の `CertificateKernel.split`（`R/RefutationSyntax.lean`）を写す。
//! 消去が矛盾を見つけなかった枝の有理数の解を `rational` の後ろ向きの代入で選び、
//! 全て整数で全ての事実を満たすなら、その割当を `Model` として返す。小数の鍵が
//! あれば、その切り下げを切断点にして左の枝へ `鍵 ≤ cut`、右の枝へ
//! `−鍵 ≤ −(cut+1)` を足し、両方の枝で同じ算術をやり直す。両方の枝が閉じたとき
//! だけ `Refutation::split` の節を足す。枝は全ての整数の値を覆うので、片方の枝を
//! 調べない実装は証明を弱める。
//!
//! 分枝の深さに上限を置かない。止まるのは steps の上限と係数の表現外だけで
//! ある。枝ごとの事実の並びは複製してから消し、複製と取り消しの仕事も数える。
//! 閉じた枝の証明書は一時の木に積み、全ての枝が閉じたときに現れる木へ写す。
//! 途中の枝が整数の割当を返したら、一時の木は捨てて `Model` を返す。届かない
//! 節を木に残さないためである。
//!
//! 最大公約数の計算と各係数の割り算は、係数の数に比例する仕事として数える。
//! 剰余と割り算は `Operation::Divide`、零との比較は `Operation::CompareWord`、
//! 新しい係数を作るごとに `Operation::Element` を、その仕事の直前に数える。

use super::super::certificate::{CertificateTree, Linear, LinearStep, RefIx, RefutationNode};
use super::super::coefficient::{Binary, CoefficientFailure, binary, neg};
use super::super::keys::KeyTable;
use super::super::nnf::key_coefficients;
use super::super::outcome::ProofMeasures;
use super::super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::fm::Elimination;
use super::rational::Rational;
use super::{ArithOutcome, Attempt, rational};

/// 整数の分枝と丸めの段。探索の葉の算術として数える。
const PHASE: Phase = Phase::Search;

/// 丸めた線形式。
pub(super) struct Rounded {
    /// 係数の最大公約数。正の整数。
    pub divisor: i128,
    /// 丸めた係数。元の係数を除数で割った値である。
    pub coefficients: Vec<i128>,
    /// 丸めた上端。元の上端を除数で割り、負の無限大の向きへ丸めた値である。
    pub bound: i128,
}

/// 係数の最大公約数が 1 より大きいとき、丸めた線形式を作る。
///
/// 最大公約数が 1 のときと、除数が `i128` に収まらないときは `None` を返す。
/// 後者は丸めを諦めるだけで、元の式は呼ぶ側がそのまま使う。除数を表せない
/// ことを、受理の側の値で埋めたり、零方向の丸めに変えたりはしない。
pub(super) fn round_linear<S: ActionSink>(
    coefficients: &[i128],
    bound: i128,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<Rounded>, ProofStop> {
    // 係数の絶対値の最大公約数を求める。零は公約数を変えない。
    let mut gcd: u128 = 0;
    for coefficient in coefficients {
        meter.work(phase, Operation::CompareWord)?;
        let magnitude = coefficient.unsigned_abs();
        if magnitude == 0 {
            continue;
        }
        gcd = gcd_with(gcd, magnitude, phase, meter)?;
    }
    meter.work(phase, Operation::CompareWord)?;
    if gcd <= 1 {
        return Ok(None);
    }
    let Ok(divisor) = i128::try_from(gcd) else {
        return Ok(None);
    };

    let mut divided: Vec<i128> = Vec::new();
    for coefficient in coefficients {
        meter.work(phase, Operation::Divide)?;
        let Some(value) = coefficient.checked_div(divisor) else {
            return Err(ProofStop::Malformed);
        };
        meter.work(phase, Operation::Element)?;
        divided.push(value);
    }
    // 正の除数では `div_euclid` が負の無限大の向きの床になる。零方向の
    // 切捨て（`/`）にすると `round_sound` の条件を満たさない。
    meter.work(phase, Operation::Divide)?;
    let Some(rounded_bound) = bound.checked_div_euclid(divisor) else {
        return Err(ProofStop::Malformed);
    };
    Ok(Some(Rounded {
        divisor,
        coefficients: divided,
        bound: rounded_bound,
    }))
}

/// 二つの正の整数の最大公約数を、剰余を数えながらユークリッドの互除法で求める。
pub(super) fn gcd_with<S: ActionSink>(
    left: u128,
    right: u128,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<u128, ProofStop> {
    let mut a = left;
    let mut b = right;
    loop {
        meter.work(phase, Operation::CompareWord)?;
        if b == 0 {
            return Ok(a);
        }
        meter.work(phase, Operation::Divide)?;
        let Some(remainder) = a.checked_rem(b) else {
            return Err(ProofStop::Malformed);
        };
        a = b;
        b = remainder;
    }
}

/// 整数の候補の割当に関する判断。
pub(super) enum IntegerDecision {
    /// 全ての事実を満たす整数の割当。
    Model(Vec<(u32, i128)>),
    /// 小数の鍵を切断点で分ける。
    Split {
        /// 分枝する鍵の番号。
        key: u32,
        /// 分枝の切断点。左の枝は `鍵 ≤ cut`、右の枝は `鍵 ≥ cut+1` である。
        cut: i128,
    },
    /// 整数の割当を作れなかった（候補として返さない）。
    NoCandidate,
}

/// 消去が閉じなかった枝の有理数の解から、整数の割当か分枝かを決める。
///
/// 有理数の解の全ての鍵が整数で、全ての事実を満たすことを一つずつ確かめたとき
/// だけ割当を返す。満たさなければ候補として返さない。小数の鍵があれば、
/// 最初の小数の鍵の切り下げを切断点にする。`keys` に同じ項が重複して現れる
/// ときは、最初の位置の値を写して同じ値にする（同じ項に違う値を割り当てない）。
/// 有理数の解は、`fm` が返した消去の記録から選ぶ（同じ消去をやり直さない）。
pub(super) fn analyse<S: ActionSink>(
    keys: &KeyTable,
    facts: &[(u32, Linear)],
    elimination: &Elimination,
    meter: &mut StepMeter<'_, S>,
) -> Result<IntegerDecision, ProofStop> {
    let width = keys.len();
    // 全ての上端が非負なら、全ての鍵を 0 にした割当が全ての事実を満たす
    // （係数に 0 を掛けるので左辺は 0 になり、0 ≤ 上端）。消去をやり直さずに
    // その割当を返す。上端を一つずつ確かめることが、割当の確認そのものである。
    let mut zero_is_model = true;
    for (_, linear) in facts {
        meter.work(PHASE, Operation::Node)?;
        meter.work(PHASE, Operation::CompareWord)?;
        if linear.bound < 0 {
            zero_is_model = false;
            break;
        }
    }
    if zero_is_model {
        let Ok(width_usize) = usize::try_from(width) else {
            return Err(ProofStop::Malformed);
        };
        let mut values: Vec<(u32, i128)> = Vec::new();
        for index in 0..width_usize {
            let position = u32::try_from(index).map_err(|_| ProofStop::Malformed)?;
            meter.work(PHASE, Operation::Element)?;
            values.push((position, 0));
        }
        return Ok(IntegerDecision::Model(values));
    }
    let Some(mut values) = rational::solve(width, elimination, PHASE, meter)? else {
        return Ok(IntegerDecision::NoCandidate);
    };
    unify(keys, &mut values, meter)?;
    let Ok(width_usize) = usize::try_from(width) else {
        return Err(ProofStop::Malformed);
    };
    let mut integers: Vec<(u32, i128)> = Vec::new();
    let mut fractional: Option<(u32, i128)> = None;
    for index in 0..width_usize {
        // 小数の鍵の走査も、値を読む仕事として数える。二つ目以降の小数の鍵は
        // 切り下げを作らないが、反復そのものは同じ長さの仕事である。
        meter.work(PHASE, Operation::Node)?;
        let value = *values.get(index).ok_or(ProofStop::Malformed)?;
        match value.to_integer() {
            Some(integer) => {
                let position = u32::try_from(index).map_err(|_| ProofStop::Malformed)?;
                meter.work(PHASE, Operation::Element)?;
                integers.push((position, integer));
            }
            None => {
                // 最初の小数の鍵だけを分枝に使う。切り下げは負の無限大の向きで、
                // 右の枝の `cut+1` が覆う残りの整数と合わせて全ての整数を覆う。
                if fractional.is_none() {
                    let position = u32::try_from(index).map_err(|_| ProofStop::Malformed)?;
                    let cut = value.floor(PHASE, meter)?;
                    fractional = Some((position, cut));
                }
            }
        }
    }
    if let Some((key, cut)) = fractional {
        return Ok(IntegerDecision::Split { key, cut });
    }
    if satisfies(facts, &integers, meter)? {
        Ok(IntegerDecision::Model(integers))
    } else {
        Ok(IntegerDecision::NoCandidate)
    }
}

/// 同じ項を持つ鍵の位置へ、最初の位置の値を写す。
///
/// 線形化は同じ項の最初の位置に係数を置くので、重複した位置の列は全て零である。
/// 同じ項に違う値を割り当てないよう、最初の位置の値を写す。重複の写像は鍵の表の
/// hash から一度だけ作り、位置の対を全て比べない。
pub(super) fn unify<S: ActionSink>(
    keys: &KeyTable,
    values: &mut [Rational],
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let width = u32::try_from(values.len()).map_err(|_| ProofStop::Malformed)?;
    let duplicates = keys.earlier_duplicates(PHASE, meter)?;
    let mut index: u32 = 1;
    while index < width {
        // 写像の一項を読む仕事。
        meter.work(PHASE, Operation::Node)?;
        let index_usize = usize::try_from(index).map_err(|_| ProofStop::Malformed)?;
        let Some(earlier) = duplicates.get(index_usize).copied().flatten() else {
            index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
            continue;
        };
        let earlier_index = usize::try_from(earlier).map_err(|_| ProofStop::Malformed)?;
        let value = *values.get(earlier_index).ok_or(ProofStop::Malformed)?;
        let slot = values.get_mut(index_usize).ok_or(ProofStop::Malformed)?;
        // 写す操作を、書き換えの直前に数える。上限が尽きたら位置を変えない
        // （設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
        meter.work(PHASE, Operation::Element)?;
        *slot = value;
        index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
    }
    Ok(())
}

/// 整数の割当が全ての事実を満たすことを、一つずつ確かめる。
///
/// 係数と値の積と和は固定幅で求め、保存幅の外へ出たら
/// `ProofStop::CoefficientRepresentation` を返す（受理の側の値で埋めない）。
/// 満たさない事実が一つでもあれば `false` を返す。
fn satisfies<S: ActionSink>(
    facts: &[(u32, Linear)],
    values: &[(u32, i128)],
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    for (_, linear) in facts {
        meter.work(PHASE, Operation::Node)?;
        let mut total: i128 = 0;
        let mut index: usize = 0;
        while index < linear.coefficients.len() {
            let Some(coefficient) = linear.coefficients.get(index) else {
                return Err(ProofStop::Malformed);
            };
            meter.work(PHASE, Operation::CompareWord)?;
            if *coefficient != 0 {
                let Some((_, value)) = values.get(index) else {
                    return Err(ProofStop::Malformed);
                };
                let product =
                    represented(binary(Binary::Mul, *coefficient, *value, PHASE, meter)?)?;
                total = represented(binary(Binary::Add, total, product, PHASE, meter)?)?;
            }
            index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
        }
        meter.work(PHASE, Operation::CompareWord)?;
        if total > linear.bound {
            return Ok(false);
        }
    }
    Ok(true)
}

/// 整数の分枝を、深さの上限を置かずに進める。
///
/// 閉じた枝の証明書は一時の木に積み、全ての枝が閉じたときだけ現れる木へ写す。
/// 途中の枝が整数の割当を返したら、一時の木は捨ててその割当を返す。
///
/// 分枝の段数だけ Rust の関数を再帰しない。次に解く枝と、子の枝を解き終えた後に
/// する仕事を明示の積み重ね（`Vec`）に積み、上から順に取って進める
/// （AGENTS.md「実装の規約」の「再帰の深さ」）。積み重ねの要素の生成は
/// `Operation::Element` として数え、個別の予約は持たない
/// （設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
pub(super) fn branch_and_bound<S: ActionSink>(
    keys: &KeyTable,
    facts: &[(u32, Linear)],
    next_fact: u32,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'_, S>,
    measures: &mut ProofMeasures,
    split: (u32, i128, bool),
) -> Result<ArithOutcome, ProofStop> {
    let (split_key, split_cut, optimized) = split;
    let mut staging = CertificateTree::new();
    let mut extras: Vec<(u32, Linear)> = Vec::new();
    let mut tasks: Vec<BranchTask> = Vec::new();
    push_task(
        &mut tasks,
        BranchTask::Solve {
            next_fact,
            split: Some((split_key, split_cut)),
        },
        meter,
    )?;
    let mut completed: Option<Result<Solved, ProofStop>> = None;
    while let Some(task) = tasks.pop() {
        match task {
            BranchTask::Solve { next_fact, split } => match split {
                Some((key, cut)) => {
                    let width = keys.len();
                    // 左の枝は `鍵 ≤ cut` を足す。右の枝の事実を足す前に、左の枝の
                    // 事実を取り消してから右の枝を解く。
                    let left_fact = match split_left(width, key, cut, next_fact, meter) {
                        Ok(fact) => fact,
                        Err(stop) => {
                            completed = Some(Err(stop));
                            continue;
                        }
                    };
                    measures.appended_facts = measures.appended_facts.saturating_add(1);
                    measures.generated_constraints =
                        measures.generated_constraints.saturating_add(1);
                    if let Err(stop) = push_extra(&mut extras, left_fact, meter) {
                        completed = Some(Err(stop));
                        continue;
                    }
                    let Some(child_next) = next_fact.checked_add(1) else {
                        completed = Some(Err(ProofStop::Malformed));
                        continue;
                    };
                    // 左の枝を解いた後の取り消しと右の枝の用意を、子より先に積む。
                    // 継続を積めなかったときは、この場で左の事実を取り消す。
                    match push_task(
                        &mut tasks,
                        BranchTask::AfterLeft {
                            key,
                            cut,
                            next_fact,
                        },
                        meter,
                    ) {
                        Ok(()) => {
                            let child = BranchTask::Solve {
                                next_fact: child_next,
                                split: None,
                            };
                            if let Err(stop) = push_task(&mut tasks, child, meter) {
                                completed = Some(Err(stop));
                            }
                        }
                        Err(stop) => {
                            let Some(popped) = extras.pop() else {
                                completed = Some(Err(ProofStop::Malformed));
                                continue;
                            };
                            // 積み重ねを積めなかった停止を、取り消しの停止より先に返す。
                            match take_back_fact(popped, meter) {
                                Ok(()) => completed = Some(Err(stop)),
                                Err(cleanup_stop) => completed = Some(Err(cleanup_stop)),
                            }
                        }
                    }
                }
                None => {
                    let facts = match materialize(facts, &extras, meter) {
                        Ok(facts) => facts,
                        Err(stop) => {
                            completed = Some(Err(stop));
                            continue;
                        }
                    };
                    let attempt = super::attempt_branch(
                        keys,
                        &facts,
                        next_fact,
                        &mut staging,
                        meter,
                        measures,
                        optimized,
                    );
                    let discarded = discard_facts(facts, meter);
                    let attempt = match attempt {
                        Ok(attempt) => attempt,
                        Err(stop) => {
                            completed = Some(Err(stop));
                            continue;
                        }
                    };
                    if let Err(stop) = discarded {
                        completed = Some(Err(stop));
                        continue;
                    }
                    match attempt {
                        Attempt::Closed(root) => completed = Some(Ok(Solved::Closed(root))),
                        Attempt::Model(values) => completed = Some(Ok(Solved::Model(values))),
                        Attempt::Split { key, cut } => {
                            let child = BranchTask::Solve {
                                next_fact,
                                split: Some((key, cut)),
                            };
                            if let Err(stop) = push_task(&mut tasks, child, meter) {
                                completed = Some(Err(stop));
                            }
                        }
                    }
                }
            },
            BranchTask::AfterLeft {
                key,
                cut,
                next_fact,
            } => {
                let Some(child) = completed.take() else {
                    completed = Some(Err(ProofStop::Malformed));
                    continue;
                };
                let Some(popped) = extras.pop() else {
                    completed = Some(Err(ProofStop::Malformed));
                    continue;
                };
                let taken_back = take_back_fact(popped, meter);
                let left_root = match child {
                    Err(stop) => {
                        completed = Some(Err(stop));
                        continue;
                    }
                    Ok(Solved::Model(values)) => {
                        completed = Some(match taken_back {
                            Ok(()) => Ok(Solved::Model(values)),
                            Err(stop) => Err(stop),
                        });
                        continue;
                    }
                    Ok(Solved::Closed(root)) => {
                        if let Err(stop) = taken_back {
                            completed = Some(Err(stop));
                            continue;
                        }
                        root
                    }
                };
                let width = keys.len();
                let right_fact = match split_right(width, key, cut, next_fact, meter) {
                    Ok(fact) => fact,
                    Err(stop) => {
                        completed = Some(Err(stop));
                        continue;
                    }
                };
                measures.appended_facts = measures.appended_facts.saturating_add(1);
                measures.generated_constraints = measures.generated_constraints.saturating_add(1);
                if let Err(stop) = push_extra(&mut extras, right_fact, meter) {
                    completed = Some(Err(stop));
                    continue;
                }
                let Some(child_next) = next_fact.checked_add(1) else {
                    completed = Some(Err(ProofStop::Malformed));
                    continue;
                };
                match push_task(
                    &mut tasks,
                    BranchTask::AfterRight {
                        key,
                        cut,
                        left: left_root,
                    },
                    meter,
                ) {
                    Ok(()) => {
                        let child = BranchTask::Solve {
                            next_fact: child_next,
                            split: None,
                        };
                        if let Err(stop) = push_task(&mut tasks, child, meter) {
                            completed = Some(Err(stop));
                        }
                    }
                    Err(stop) => {
                        let Some(popped) = extras.pop() else {
                            completed = Some(Err(ProofStop::Malformed));
                            continue;
                        };
                        // 積み重ねを積めなかった停止を、取り消しの停止より先に返す。
                        match take_back_fact(popped, meter) {
                            Ok(()) => completed = Some(Err(stop)),
                            Err(cleanup_stop) => completed = Some(Err(cleanup_stop)),
                        }
                    }
                }
            }
            BranchTask::AfterRight {
                key,
                cut,
                left: left_root,
            } => {
                let Some(child) = completed.take() else {
                    completed = Some(Err(ProofStop::Malformed));
                    continue;
                };
                let Some(popped) = extras.pop() else {
                    completed = Some(Err(ProofStop::Malformed));
                    continue;
                };
                let taken_back = take_back_fact(popped, meter);
                let right_root = match child {
                    Err(stop) => {
                        completed = Some(Err(stop));
                        continue;
                    }
                    Ok(Solved::Model(values)) => {
                        completed = Some(match taken_back {
                            Ok(()) => Ok(Solved::Model(values)),
                            Err(stop) => Err(stop),
                        });
                        continue;
                    }
                    Ok(Solved::Closed(root)) => {
                        if let Err(stop) = taken_back {
                            completed = Some(Err(stop));
                            continue;
                        }
                        root
                    }
                };
                if let Err(stop) = meter.work(PHASE, Operation::Node) {
                    completed = Some(Err(stop));
                    continue;
                }
                let push = staging.push_refutation(
                    RefutationNode::Split {
                        key,
                        cut,
                        left: left_root,
                        right: right_root,
                    },
                    meter,
                );
                completed = Some(match push {
                    Err(stop) => Err(stop),
                    Ok(Ok(root)) => Ok(Solved::Closed(root)),
                    Ok(Err(_)) => Err(ProofStop::Malformed),
                });
            }
        }
    }
    let solved = completed.ok_or(ProofStop::Malformed)??;
    match solved {
        Solved::Model(values) => {
            // 一時の木は結果として残らないので、節ごとの予約をここで破棄する
            // （設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
            staging.discard_reservations(meter)?;
            Ok(ArithOutcome::Model(values))
        }
        Solved::Closed(root) => {
            let root = copy_staging(&staging, tree, root, meter)?;
            // 写した後の一時の木はもう使わない。予約を終わりまで残さない。
            staging.discard_reservations(meter)?;
            measures.certificate_nodes = tree.node_count();
            Ok(ArithOutcome::Closed(root))
        }
    }
}

/// 一つの枝の解の結果。
enum Solved {
    /// 枝が閉じた（一時の木の節の根）。
    Closed(RefIx),
    /// 枝に整数の割当がある。
    Model(Vec<(u32, i128)>),
}

/// 分枝の仕事の積み重ねの要素。
enum BranchTask {
    /// 一つの枝を解く。`split` があれば、その分枝の左右の枝を解いて節を作る。
    Solve {
        /// 次に導出した事実を足す位置。
        next_fact: u32,
        /// この枝を作った分枝（鍵と切断点）。根の枝なら `None`。
        split: Option<(u32, i128)>,
    },
    /// 左の枝を解き終えた。左の事実を取り消し、右の枝を用意する。
    AfterLeft {
        /// 分枝する鍵の番号。
        key: u32,
        /// 分枝の切断点。
        cut: i128,
        /// この分枝で導出した事実を足した位置。
        next_fact: u32,
    },
    /// 右の枝を解き終えた。右の事実を取り消し、`split` の節を作る。
    AfterRight {
        /// 分枝する鍵の番号。
        key: u32,
        /// 分枝の切断点。
        cut: i128,
        /// 左の枝の証明書の根。
        left: RefIx,
    },
}

/// 分枝の仕事を積み重ねへ積む。
///
/// 要素の生成は `Operation::Element` として数え、個別の予約は持たない
/// （設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
fn push_task<S: ActionSink>(
    tasks: &mut Vec<BranchTask>,
    task: BranchTask,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    meter.work(PHASE, Operation::Element)?;
    tasks.push(task);
    Ok(())
}

/// 左の分枝の事実 `鍵 ≤ cut` を作る。
fn split_left<S: ActionSink>(
    width: u32,
    key: u32,
    cut: i128,
    position: u32,
    meter: &mut StepMeter<'_, S>,
) -> Result<(u32, Linear), ProofStop> {
    let coefficients = key_coefficients(width, key, PHASE, meter)?;
    Ok((
        position,
        Linear {
            coefficients,
            bound: cut,
        },
    ))
}

/// 右の分枝の事実 `−鍵 ≤ −(cut+1)` を作る（Lean の `splitRight`）。
///
/// 係数の負号と `cut+1` は保存幅の演算として数え、あふれたら係数の表現外で
/// 止める（steps の超過と混ぜない）。
fn split_right<S: ActionSink>(
    width: u32,
    key: u32,
    cut: i128,
    position: u32,
    meter: &mut StepMeter<'_, S>,
) -> Result<(u32, Linear), ProofStop> {
    let coefficients = key_coefficients(width, key, PHASE, meter)?;
    let mut negated: Vec<i128> = Vec::new();
    for coefficient in coefficients {
        let value = represented(neg(coefficient, PHASE, meter)?)?;
        meter.work(PHASE, Operation::Element)?;
        negated.push(value);
    }
    let incremented = represented(binary(Binary::Add, cut, 1, PHASE, meter)?)?;
    let bound = represented(neg(incremented, PHASE, meter)?)?;
    Ok((
        position,
        Linear {
            coefficients: negated,
            bound,
        },
    ))
}

/// 枝の事実の並びに、祖先の分枝の事実を足した列を作る。
///
/// 元の事実と祖先の事実を一つずつ写す。位置はそのまま使う（分枝の事実の位置は
/// 検査器の枝が足す位置と同じである）。
fn materialize<S: ActionSink>(
    base: &[(u32, Linear)],
    extras: &[(u32, Linear)],
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<(u32, Linear)>, ProofStop> {
    let mut facts: Vec<(u32, Linear)> = Vec::new();
    for (position, linear) in base {
        copy_fact(*position, linear, &mut facts, meter)?;
    }
    for (position, linear) in extras {
        copy_fact(*position, linear, &mut facts, meter)?;
    }
    Ok(facts)
}

/// 一つの事実を写す。係数を一要素ずつ数える。
fn copy_fact<S: ActionSink>(
    position: u32,
    linear: &Linear,
    out: &mut Vec<(u32, Linear)>,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    meter.work(PHASE, Operation::Node)?;
    let mut coefficients: Vec<i128> = Vec::new();
    for coefficient in &linear.coefficients {
        meter.work(PHASE, Operation::Element)?;
        coefficients.push(*coefficient);
    }
    meter.work(PHASE, Operation::Element)?;
    out.push((
        position,
        Linear {
            coefficients,
            bound: linear.bound,
        },
    ));
    Ok(())
}

/// 枝の事実の並びを取り消し、位置と係数の数を数える。
fn discard_facts<S: ActionSink>(
    mut facts: Vec<(u32, Linear)>,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    while let Some((_, linear)) = facts.last() {
        // 取り除く操作と係数の破棄を、取り除きの直前に数える。上限が尽きたら
        // その要素を残す（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
        meter.work(PHASE, Operation::Element)?;
        for _ in &linear.coefficients {
            meter.work(PHASE, Operation::Element)?;
        }
        facts.pop();
    }
    Ok(())
}

/// 分枝の事実を枝の並びへ足す。
fn push_extra<S: ActionSink>(
    extras: &mut Vec<(u32, Linear)>,
    fact: (u32, Linear),
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    meter.work(PHASE, Operation::Element)?;
    extras.push(fact);
    Ok(())
}

/// 分枝の事実を枝の並びから取り消す。
fn take_back_fact<S: ActionSink>(
    fact: (u32, Linear),
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let (_, linear) = fact;
    meter.work(PHASE, Operation::Element)?;
    for _ in &linear.coefficients {
        meter.work(PHASE, Operation::Element)?;
    }
    Ok(())
}

/// 一時の木の節を、現れる木の末尾へ写す。
///
/// 子の番号は写した先の番号へ直す。節は子より後に足すので、番号の順は保たれる。
/// 一時の木の根を写した先の根として返す。
fn copy_staging<S: ActionSink>(
    staging: &CertificateTree,
    tree: &mut CertificateTree,
    root: RefIx,
    meter: &mut StepMeter<'_, S>,
) -> Result<RefIx, ProofStop> {
    let mut index: u32 = 0;
    let mut offset: Option<u32> = None;
    while let Some(node) = staging.refutation(RefIx(index)) {
        let copied = copy_refutation(node, offset, meter)?;
        let pushed = tree
            .push_refutation(copied, meter)?
            .map_err(|_| ProofStop::Malformed)?;
        match offset {
            None => offset = Some(pushed.0),
            Some(start) => {
                let expected = start.checked_add(index).ok_or(ProofStop::Malformed)?;
                if pushed.0 != expected {
                    return Err(ProofStop::Malformed);
                }
            }
        }
        index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
    }
    let start = offset.ok_or(ProofStop::Malformed)?;
    // 根は写した節の範囲に無ければならない。範囲外の根を、番号 0 などで
    // 埋めずに止める。
    if root.0 >= index {
        return Err(ProofStop::Malformed);
    }
    let mapped = start.checked_add(root.0).ok_or(ProofStop::Malformed)?;
    Ok(RefIx(mapped))
}

/// 一つの反証の節を写す。子の番号は写した先の番号へ直す。
fn copy_refutation<S: ActionSink>(
    node: &RefutationNode,
    offset: Option<u32>,
    meter: &mut StepMeter<'_, S>,
) -> Result<RefutationNode, ProofStop> {
    meter.work(PHASE, Operation::Node)?;
    Ok(match node {
        RefutationNode::Consume(next) => RefutationNode::Consume(remap(*next, offset)?),
        RefutationNode::Cases(left, right) => {
            RefutationNode::Cases(remap(*left, offset)?, remap(*right, offset)?)
        }
        RefutationNode::Derive(step, next) => {
            RefutationNode::Derive(copy_step(step, meter)?, remap(*next, offset)?)
        }
        RefutationNode::CloseLinear(position) => RefutationNode::CloseLinear(*position),
        RefutationNode::CloseAtom { positive, negative } => RefutationNode::CloseAtom {
            positive: *positive,
            negative: *negative,
        },
        RefutationNode::Split {
            key,
            cut,
            left,
            right,
        } => RefutationNode::Split {
            key: *key,
            cut: *cut,
            left: remap(*left, offset)?,
            right: remap(*right, offset)?,
        },
        RefutationNode::DiscardTodo(next) => RefutationNode::DiscardTodo(remap(*next, offset)?),
        RefutationNode::DiscardFact(position, next) => {
            RefutationNode::DiscardFact(*position, remap(*next, offset)?)
        }
        // 算術の段は登録済みの葉を足さない。現れたなら記録が壊れている。
        RefutationNode::Builtin(..) => return Err(ProofStop::Malformed),
    })
}

/// 写した先の番号へ子の番号を直す。
fn remap(child: RefIx, offset: Option<u32>) -> Result<RefIx, ProofStop> {
    match offset {
        None => Ok(child),
        Some(start) => {
            let mapped = start.checked_add(child.0).ok_or(ProofStop::Malformed)?;
            Ok(RefIx(mapped))
        }
    }
}

/// 線形の導出の一段を写す。期待する式の係数を一要素ずつ数える。
fn copy_step<S: ActionSink>(
    step: &LinearStep,
    meter: &mut StepMeter<'_, S>,
) -> Result<LinearStep, ProofStop> {
    match step {
        LinearStep::Combine { terms, expected } => {
            let mut copied: Vec<(u32, i128)> = Vec::new();
            for (position, multiplier) in terms {
                meter.work(PHASE, Operation::Element)?;
                copied.push((*position, *multiplier));
            }
            Ok(LinearStep::Combine {
                terms: copied,
                expected: copy_linear(expected, meter)?,
            })
        }
        LinearStep::Round {
            source,
            divisor,
            expected,
        } => Ok(LinearStep::Round {
            source: *source,
            divisor: *divisor,
            expected: copy_linear(expected, meter)?,
        }),
    }
}

/// 線形式を写す。係数を一要素ずつ数える。
fn copy_linear<S: ActionSink>(
    linear: &Linear,
    meter: &mut StepMeter<'_, S>,
) -> Result<Linear, ProofStop> {
    let mut coefficients: Vec<i128> = Vec::new();
    for coefficient in &linear.coefficients {
        meter.work(PHASE, Operation::Element)?;
        coefficients.push(*coefficient);
    }
    Ok(Linear {
        coefficients,
        bound: linear.bound,
    })
}

/// 固定幅の演算の失敗を、証明の停止の理由へ写す。
///
/// 保存幅の外は `CoefficientRepresentation` とし、steps の超過と混ぜない。
/// 負号と加算に零除数は無いので、起きたなら内部の不具合である。
fn represented(result: Result<i128, CoefficientFailure>) -> Result<i128, ProofStop> {
    match result {
        Ok(value) => Ok(value),
        Err(CoefficientFailure::NotRepresented) => Err(ProofStop::CoefficientRepresentation),
        Err(CoefficientFailure::ZeroDivisor) => Err(ProofStop::Malformed),
    }
}
