//! 閉じた項の観測と述語の評価（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
//!
//! Lean の `Term.observe`・`Observation.measure`・`Observation.compare` と
//! `Pred.evalWith`・`Pred.evalClosed` の項の側を写す。`eval_pred`・`closed_true` は
//! `evalClosed`、`eval_pred_with` は代入した後の `evalClosed`（評価は `evalWith`）に
//! 当たる。閉じた項の観測は値の種類ごとに
//! `ClosedValue` を返し、観測できない項は `None` にする。整数は `i128` に切り詰めず
//! `WideInt` で持つ。Decimal の比較は `c * 10^t` と `d * 10^s` を正確な整数で桁合わせし、
//! Float の比較と分類は元のビット列を読む（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
//!
//! 項の節を一つ訪ねるごとに `Operation::Node`、位置と値の生成ごとに
//! `Operation::Element`、文字列の文字とバイト列の byte の読取りごとに
//! `Operation::ReadByte`、固定幅の比較ごとに `Operation::CompareWord` を、
//! その仕事の直前に数える。項の `Add` の連なりは明示の積み重ね（`Vec`）で辿り、
//! Rust のスタックを項の深さだけ使わない（AGENTS.md「再帰の深さ」）。
//!
//! 強い Kleene の三値（設計書 01-12「Closed predicate evaluation and capture」）は、評価できない
//! 側を `None` のまま残し、偽との連言・真との選言だけで結果を決める。評価できない
//! 項を 0 や空の値に置き換えず、評価の失敗を真へ変えない。

use std::cmp::Ordering;
use std::sync::Arc;

use super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::term::{check_sorts, clone_term, term_eq};
use super::wide::WideInt;
use crate::base::{BindingId, NodeId};
use crate::string_pattern::{RegexArena, RegexId, matches_string_work_limited, parse};
use crate::types::refine::{
    Comparison, ConName, FieldRef, FloatClass, FloatWidth, LogicBuiltin, Measure, Pred, Sort,
    SortCtx, SortSlot, SymbolRef, Term, TermVar,
};
use crate::types::scope;

/// `2^96`。Lean の `Observation.decimalRepresented` の係数の上限。
const DECIMAL_COEFFICIENT_LIMIT: u128 = 79_228_162_514_264_337_593_543_950_336;

/// 浮動小数点数の符号のビット。ビット列の読み出しだけで、値へ変換しない。
const F64_SIGN: u64 = 0x8000_0000_0000_0000;
/// 倍精度の指数のビット。
const F64_EXPONENT: u64 = 0x7ff0_0000_0000_0000;
/// 倍精度の仮数のビット。
const F64_FRACTION: u64 = 0x000f_ffff_ffff_ffff;
/// 倍精度の 0 の判定に使う符号を除いたビット。
const F64_ZERO: u64 = 0x7fff_ffff_ffff_ffff;
/// 単精度の符号のビット。
const F32_SIGN: u32 = 0x8000_0000;
/// 単精度の指数のビット。
const F32_EXPONENT: u32 = 0x7f80_0000;
/// 単精度の仮数のビット。
const F32_FRACTION: u32 = 0x007f_ffff;
/// 単精度の 0 の判定に使う符号を除いたビット。
const F32_ZERO: u32 = 0x7fff_ffff;

/// 閉じた項の値。評価できなければ `None`。整数は数学の整数で持つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ClosedValue {
    /// 整数の観測。`i128` に収まらない和・積も切り詰めない。
    Integer(WideInt),
    /// 整数以外の観測。観測した値を表す閉じた項。
    Term(Term),
}

/// 閉じた項を観測する。変数を含む項は `None`。
pub fn eval_term<S: ActionSink>(
    term: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    eval_term_in(term, None, phase, meter)
}

/// 閉じた述語を強い Kleene の三値で評価する（Lean の `Pred.evalClosed`）。
///
/// Lean の `evalClosed` と同じく、値の変数が残る述語と `Pred.Sorted` を通らない
/// 述語は評価せずに `None` を返す。この入口は `eval_pred_with(pred, &[])` と同じ
/// 関門を通る（`evalWith` の評価そのものは `eval_pred_in` が行う）。
pub fn eval_pred<S: ActionSink>(
    pred: &Pred,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<bool>, ProofStop> {
    eval_pred_with(pred, &[], phase, meter)
}

/// `some true` だけを成功とする（Lean の `Pred.closedTrue`）。
///
/// Lean の `evalClosed` と同じく、値の変数が残る述語と、sort の検査を通らない述語は
/// 評価せずに偽とする。評価不能を真に変えない。
pub fn closed_true<S: ActionSink>(
    pred: &Pred,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    Ok(matches!(
        eval_pred_with(pred, &[], phase, meter)?,
        Some(true)
    ))
}

/// 閉じた二項の成功した観測を、欠けた位置も含めて構造で照合する
/// （Lean の `BuiltinSchema.sameClosedObservation`）。
///
/// Float はビット列、Decimal は係数と scale、列・対応・集合・データは位置の並び、
/// 対象は起点と対象の値で比べる。数値の等号へ読み替えない。値の欄に項があるのに
/// その観測が失敗した項は受けない（`eval_term_exact`）。
pub fn same_closed_observation<S: ActionSink>(
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    if !term_is_closed(left, phase, meter)? || !term_is_closed(right, phase, meter)? {
        return Ok(false);
    }
    let Some(left_value) = eval_term_exact(left, phase, meter)? else {
        return Ok(false);
    };
    let Some(right_value) = eval_term_exact(right, phase, meter)? else {
        return Ok(false);
    };
    match (left_value, right_value) {
        (ClosedValue::Integer(left), ClosedValue::Integer(right)) => {
            Ok(left.compare(&right, phase, meter)? == Ordering::Equal)
        }
        (ClosedValue::Term(left), ClosedValue::Term(right)) => term_eq(&left, &right, phase, meter),
        _ => Ok(false),
    }
}

/// 変数を閉じた項へ置き換えてから評価する（反例の確認）。
///
/// Lean の `(predBind ν pred).evalClosed` と同じく、置き換えた後の述語に値の変数が
/// 残らないことと、`Pred.Sorted` を通ることを確かめてから `evalWith` を評価する。
/// 置き換える項が閉じていなければ `None` とする。
pub fn eval_pred_with<S: ActionSink>(
    pred: &Pred,
    assignment: &[(TermVar, Term)],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<bool>, ProofStop> {
    eval_pred_with_mode(pred, assignment, false, phase, meter)
}

/// 反例の実現の確認用に、`obsEq list` も閉じた評価で判定する。
/// 閉じた真の判定（`closed_true`）とは分け、`obsEq data` は評価しない。
pub fn eval_pred_realized<S: ActionSink>(
    pred: &Pred,
    assignment: &[(TermVar, Term)],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<bool>, ProofStop> {
    eval_pred_with_mode(pred, assignment, true, phase, meter)
}

fn eval_pred_with_mode<S: ActionSink>(
    pred: &Pred,
    assignment: &[(TermVar, Term)],
    allow_obs_list: bool,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<bool>, ProofStop> {
    let Some(sorts) = assignment_sorts(pred, assignment, phase, meter)? else {
        return Ok(None);
    };
    match check_sorts(pred, &sorts, phase, meter)? {
        Ok(()) => {}
        Err(_) => return Ok(None),
    }
    eval_pred_in(pred, Some(assignment), allow_obs_list, phase, meter)
}

/// 述語の評価の待ち。連なりと `Not` の入れ子は明示の積み重ねで下りる。
enum PredTask<'a> {
    Visit(&'a Pred),
    And,
    Or,
    Not,
}

/// 述語を閉じた文脈で評価する。代入があるときは変数を置き換えた項を観測する。
fn eval_pred_in<S: ActionSink>(
    pred: &Pred,
    assignment: Option<&[(TermVar, Term)]>,
    allow_obs_list: bool,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<bool>, ProofStop> {
    let mut tasks: Vec<PredTask<'_>> = vec![PredTask::Visit(pred)];
    let mut values: Vec<Option<bool>> = Vec::new();
    while let Some(task) = tasks.pop() {
        match task {
            PredTask::Visit(pred) => {
                meter.work(phase, Operation::Node)?;
                match pred {
                    Pred::And(left, right) => {
                        tasks.push(PredTask::And);
                        tasks.push(PredTask::Visit(right));
                        tasks.push(PredTask::Visit(left));
                    }
                    Pred::Or(left, right) => {
                        tasks.push(PredTask::Or);
                        tasks.push(PredTask::Visit(right));
                        tasks.push(PredTask::Visit(left));
                    }
                    Pred::Not(argument) => {
                        tasks.push(PredTask::Not);
                        tasks.push(PredTask::Visit(argument));
                    }
                    atom @ (Pred::True
                    | Pred::False
                    | Pred::Eq(_, _)
                    | Pred::Le(_, _)
                    | Pred::Lt(_, _)
                    | Pred::Compare { .. }
                    | Pred::FloatClass { .. }
                    | Pred::DecimalRepresented(_)
                    | Pred::CharactersIn { .. }
                    | Pred::Member { .. }
                    | Pred::ConstructorIs { .. }
                    | Pred::ObsEq(..)) => {
                        values.push(eval_atom(atom, assignment, allow_obs_list, phase, meter)?);
                    }
                }
            }
            PredTask::And => {
                let right = values.pop().ok_or(ProofStop::Malformed)?;
                let left = values.pop().ok_or(ProofStop::Malformed)?;
                values.push(kleene_and(left, right));
            }
            PredTask::Or => {
                let right = values.pop().ok_or(ProofStop::Malformed)?;
                let left = values.pop().ok_or(ProofStop::Malformed)?;
                values.push(kleene_or(left, right));
            }
            PredTask::Not => {
                let value = values.pop().ok_or(ProofStop::Malformed)?;
                values.push(value.map(|value| !value));
            }
        }
    }
    values.pop().ok_or(ProofStop::Malformed)
}

/// 項の観測の待ち。子を先に評価し、親の組み立てを後に積む。
enum TermTask<'a> {
    Visit(&'a Term),
    Missing,
    Slots {
        items: &'a [Option<Term>],
        next: usize,
        set: bool,
    },
    MapSlots {
        keys: &'a [Option<Term>],
        values: &'a [Option<Term>],
        next: usize,
    },
    Data {
        constructor: &'a ConName,
        fields: &'a [Option<Term>],
        next: usize,
    },
    Field(&'a FieldRef),
    Measure(&'a Measure),
    Add,
    Neg,
    Scale(i128),
    LogicApp {
        builtin: LogicBuiltin,
        result: &'a SortSlot,
        arguments: &'a [Option<Term>],
        signature: &'a [SortSlot],
    },
}

/// 項を観測する。代入があるときは変数を代入の項へ置き換えて観測する。
fn eval_term_in<S: ActionSink>(
    term: &Term,
    assignment: Option<&[(TermVar, Term)]>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    let mut slot_failed = false;
    eval_term_flagged(term, assignment, phase, meter, &mut slot_failed)
}

/// 閉じた項を観測し、列・集合・対応・データの値の欄に項があるのにその観測が失敗した項を
/// 評価不能とする（Lean の `Term.observeExact`。`BuiltinSchema.sameClosedObservation` が使う。
/// 全域のモデルは欄の項を既定値で読むので、部分の観測と値が食い違う）。欄の失敗は、射影で
/// 読まない欄や測度の引数の中の欄でも、項のどこかにあれば評価不能とする（Lean は失敗を外側へ
/// 伝える）。観測そのものは `eval_term` と同じ仕事で行い、欄の失敗の記録は仕事に数えない。
///
/// `i128` に収まらない整数の欄は、`closed_to_term` が観測全体を評価不能にする（`eval_term` と
/// 同じ）。Lean の `Term.observeExact` は数学の整数で値を返すので、その項だけは処理系が断り
/// Lean が受ける。処理系が受けて Lean が断る形は作らない。
fn eval_term_exact<S: ActionSink>(
    term: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    // Lean の `Term.observeExact` は記号の適用を観測しない（`app` の腕は `none`）。
    if term.has_app() {
        return Ok(None);
    }
    let mut slot_failed = false;
    let value = eval_term_flagged(term, None, phase, meter, &mut slot_failed)?;
    Ok(if slot_failed { None } else { value })
}

/// `eval_term_in` の本体。値の欄に項があるのに観測が失敗したら `slot_failed` を立てる。
fn eval_term_flagged<S: ActionSink>(
    term: &Term,
    assignment: Option<&[(TermVar, Term)]>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
    slot_failed: &mut bool,
) -> Result<Option<ClosedValue>, ProofStop> {
    let mut tasks: Vec<TermTask<'_>> = vec![TermTask::Visit(term)];
    let mut values: Vec<Option<ClosedValue>> = Vec::new();
    while let Some(task) = tasks.pop() {
        match task {
            TermTask::Visit(term) => {
                meter.work(phase, Operation::Node)?;
                match term {
                    Term::Var(variable) => match assignment {
                        Some(assignment) => {
                            match lookup_assignment(assignment, variable, phase, meter)? {
                                Some(assigned) => {
                                    // 置き換える項は閉じた項でなければならない。位置の中に
                                    // 残る変数も Lean の `WF 0` が許さない。
                                    if term_is_closed(assigned, phase, meter)? {
                                        // 像の項の中の欄の失敗も記録する（仕事は同じ）。
                                        values.push(eval_term_flagged(
                                            assigned,
                                            None,
                                            phase,
                                            meter,
                                            slot_failed,
                                        )?);
                                    } else {
                                        values.push(None);
                                    }
                                }
                                None => values.push(None),
                            }
                        }
                        None => values.push(None),
                    },
                    Term::Integer(value) => {
                        let value = WideInt::from_i128(*value, phase, meter)?;
                        values.push(Some(ClosedValue::Integer(value)));
                    }
                    Term::Character(_)
                    | Term::Float64(_)
                    | Term::Float32(_)
                    | Term::Decimal { .. }
                    | Term::Boolean(_)
                    | Term::Unit
                    | Term::String(_)
                    | Term::BytesValue(_)
                    | Term::TargetValue(_) => {
                        let value = clone_term(term, phase, meter)?;
                        values.push(Some(ClosedValue::Term(value)));
                    }
                    Term::ListValue(items) => tasks.push(TermTask::Slots {
                        items,
                        next: 0,
                        set: false,
                    }),
                    Term::SetValue(items) => tasks.push(TermTask::Slots {
                        items,
                        next: 0,
                        set: true,
                    }),
                    Term::MapValue {
                        keys,
                        values: items,
                    } => tasks.push(TermTask::MapSlots {
                        keys,
                        values: items,
                        next: 0,
                    }),
                    Term::DataValue {
                        constructor,
                        fields,
                    } => tasks.push(TermTask::Data {
                        constructor,
                        fields,
                        next: 0,
                    }),
                    Term::Field(reference, receiver) => {
                        tasks.push(TermTask::Field(reference));
                        tasks.push(TermTask::Visit(receiver));
                    }
                    Term::Measure(measure, argument) => {
                        tasks.push(TermTask::Measure(measure));
                        tasks.push(TermTask::Visit(argument));
                    }
                    Term::Add(left, right) => {
                        tasks.push(TermTask::Add);
                        tasks.push(TermTask::Visit(right));
                        tasks.push(TermTask::Visit(left));
                    }
                    Term::Neg(argument) => {
                        tasks.push(TermTask::Neg);
                        tasks.push(TermTask::Visit(argument));
                    }
                    Term::Scale(coefficient, argument) => {
                        tasks.push(TermTask::Scale(*coefficient));
                        tasks.push(TermTask::Visit(argument));
                    }
                    Term::App { head, arguments } => match &head.symbol {
                        SymbolRef::Builtin(builtin)
                            if matches!(head.sig.result, SortSlot::Fixed(_))
                                && arguments.len() == builtin_arity(*builtin)
                                && arguments.iter().all(Option::is_some) =>
                        {
                            tasks.push(TermTask::LogicApp {
                                builtin: *builtin,
                                result: &head.sig.result,
                                arguments,
                                signature: &head.sig.arguments,
                            });
                            for term in arguments.iter().rev().flatten() {
                                tasks.push(TermTask::Visit(term));
                            }
                        }
                        SymbolRef::Defined(_) | SymbolRef::Param(_) | SymbolRef::Builtin(_) => {
                            values.push(None);
                        }
                    },
                }
            }
            TermTask::Missing => values.push(None),
            TermTask::Slots { items, next, set } => {
                let Some(slot) = items.get(next) else {
                    let mut observed = Vec::new();
                    for index in (0..items.len()).rev() {
                        let value = values.pop().ok_or(ProofStop::Malformed)?;
                        if value.is_none() && matches!(items.get(index), Some(Some(_))) {
                            *slot_failed = true;
                        }
                        let slot = match value {
                            None => None,
                            Some(value) => match closed_to_term(value, phase, meter)? {
                                Some(term) => Some(term),
                                None => return Ok(None),
                            },
                        };
                        observed.push(slot);
                    }
                    observed.reverse();
                    let value = if set {
                        Term::SetValue(observed)
                    } else {
                        Term::ListValue(observed)
                    };
                    values.push(Some(ClosedValue::Term(value)));
                    continue;
                };
                // 位置は一つずつ数えて訪ねる。表現外の整数は組み立ての時点で
                // 観測全体を評価不能にし、捨てるのは数えた後の仕事だけである。
                meter.work(phase, Operation::Element)?;
                tasks.push(TermTask::Slots {
                    items,
                    next: next.saturating_add(1),
                    set,
                });
                match slot {
                    Some(term) => tasks.push(TermTask::Visit(term)),
                    None => tasks.push(TermTask::Missing),
                }
            }
            TermTask::MapSlots {
                keys,
                values: items,
                next,
            } => {
                let key_count = keys.len();
                let total = key_count.saturating_add(items.len());
                if next < total {
                    meter.work(phase, Operation::Element)?;
                    tasks.push(TermTask::MapSlots {
                        keys,
                        values: items,
                        next: next.saturating_add(1),
                    });
                    let slot = if next < key_count {
                        keys.get(next)
                    } else {
                        items.get(next.saturating_sub(key_count))
                    };
                    match slot {
                        Some(Some(term)) => tasks.push(TermTask::Visit(term)),
                        Some(None) | None => tasks.push(TermTask::Missing),
                    }
                    continue;
                }
                let mut observed_values = Vec::new();
                for index in (0..items.len()).rev() {
                    let value = values.pop().ok_or(ProofStop::Malformed)?;
                    if value.is_none() && matches!(items.get(index), Some(Some(_))) {
                        *slot_failed = true;
                    }
                    let slot = match value {
                        None => None,
                        Some(value) => match closed_to_term(value, phase, meter)? {
                            Some(term) => Some(term),
                            None => return Ok(None),
                        },
                    };
                    observed_values.push(slot);
                }
                observed_values.reverse();
                let mut observed_keys = Vec::new();
                for index in (0..keys.len()).rev() {
                    let value = values.pop().ok_or(ProofStop::Malformed)?;
                    if value.is_none() && matches!(keys.get(index), Some(Some(_))) {
                        *slot_failed = true;
                    }
                    let slot = match value {
                        None => None,
                        Some(value) => match closed_to_term(value, phase, meter)? {
                            Some(term) => Some(term),
                            None => return Ok(None),
                        },
                    };
                    observed_keys.push(slot);
                }
                observed_keys.reverse();
                values.push(Some(ClosedValue::Term(Term::MapValue {
                    keys: observed_keys,
                    values: observed_values,
                })));
            }
            TermTask::Data {
                constructor,
                fields,
                next,
            } => {
                if let Some(slot) = fields.get(next) {
                    meter.work(phase, Operation::Element)?;
                    tasks.push(TermTask::Data {
                        constructor,
                        fields,
                        next: next.saturating_add(1),
                    });
                    match slot {
                        Some(term) => tasks.push(TermTask::Visit(term)),
                        None => tasks.push(TermTask::Missing),
                    }
                    continue;
                }
                let mut observed = Vec::new();
                for index in (0..fields.len()).rev() {
                    let value = values.pop().ok_or(ProofStop::Malformed)?;
                    if value.is_none() && matches!(fields.get(index), Some(Some(_))) {
                        *slot_failed = true;
                    }
                    let slot = match value {
                        None => None,
                        Some(value) => match closed_to_term(value, phase, meter)? {
                            Some(term) => Some(term),
                            None => return Ok(None),
                        },
                    };
                    observed.push(slot);
                }
                observed.reverse();
                let constructor = copy_constructor(constructor, phase, meter)?;
                values.push(Some(ClosedValue::Term(Term::DataValue {
                    constructor,
                    fields: observed,
                })));
            }
            TermTask::Field(reference) => {
                let value = values.pop().ok_or(ProofStop::Malformed)?;
                let Some(ClosedValue::Term(Term::DataValue {
                    ref constructor,
                    ref fields,
                })) = value
                else {
                    values.push(None);
                    continue;
                };
                meter.work(phase, Operation::CompareWord)?;
                if constructor.binding() != Some(reference.constructor) {
                    values.push(None);
                    continue;
                }
                let Ok(position) = usize::try_from(reference.position) else {
                    values.push(None);
                    continue;
                };
                let Some(Some(term)) = fields.get(position) else {
                    values.push(None);
                    continue;
                };
                let matches = match term_value_sort(term) {
                    Some(sort) => {
                        meter.work(phase, Operation::CompareWord)?;
                        sort == reference.result
                    }
                    None => false,
                };
                if !matches {
                    values.push(None);
                    continue;
                }
                let term = clone_term(term, phase, meter)?;
                values.push(Some(closed_from_term(term, phase, meter)?));
            }
            TermTask::Measure(measure) => {
                let value = values.pop().ok_or(ProofStop::Malformed)?;
                let Some(value) = value else {
                    values.push(None);
                    continue;
                };
                values.push(measure_value(measure, value, phase, meter)?);
            }
            TermTask::Add => {
                let right = values.pop().ok_or(ProofStop::Malformed)?;
                let left = values.pop().ok_or(ProofStop::Malformed)?;
                let (Some(ClosedValue::Integer(left)), Some(ClosedValue::Integer(right))) =
                    (left, right)
                else {
                    values.push(None);
                    continue;
                };
                values.push(Some(ClosedValue::Integer(left.add(&right, phase, meter)?)));
            }
            TermTask::Neg => {
                let value = values.pop().ok_or(ProofStop::Malformed)?;
                let Some(ClosedValue::Integer(value)) = value else {
                    values.push(None);
                    continue;
                };
                values.push(Some(ClosedValue::Integer(value.neg(phase, meter)?)));
            }
            TermTask::Scale(coefficient) => {
                let value = values.pop().ok_or(ProofStop::Malformed)?;
                let Some(ClosedValue::Integer(value)) = value else {
                    values.push(None);
                    continue;
                };
                let coefficient = WideInt::from_i128(coefficient, phase, meter)?;
                values.push(Some(ClosedValue::Integer(
                    coefficient.mul(&value, phase, meter)?,
                )));
            }
            TermTask::LogicApp {
                builtin,
                result: result_slot,
                arguments,
                signature,
            } => {
                let mut args = Vec::with_capacity(arguments.len());
                for _ in 0..arguments.len() {
                    let value = values.pop().ok_or(ProofStop::Malformed)?;
                    args.push(value);
                }
                args.reverse();
                // 引数の観測が無いとき、または署名の位置の sort と違うときは
                // 適用の観測を持たない（Lean の `observeAppArgs`）。
                let checked = args.iter().all(Option::is_some)
                    && args.iter().zip(signature).all(|(value, slot)| {
                        match (value.as_ref(), view_sort(slot)) {
                            (Some(value), Some(expected)) => value_sort(value) == Some(expected),
                            (Some(_), None) => true,
                            (None, _) => false,
                        }
                    });
                if !checked {
                    values.push(None);
                    continue;
                }
                let observed = match builtin {
                    LogicBuiltin::IntDiv | LogicBuiltin::IntMod => {
                        let [
                            Some(ClosedValue::Integer(left)),
                            Some(ClosedValue::Integer(right)),
                        ] = args.as_slice()
                        else {
                            values.push(None);
                            continue;
                        };
                        let Some(right_i128) = right.to_i128(phase, meter)? else {
                            values.push(None);
                            continue;
                        };
                        if right_i128 == 0 {
                            values.push(None);
                            continue;
                        }
                        let Some(left_i128) = left.to_i128(phase, meter)? else {
                            values.push(None);
                            continue;
                        };
                        let result = match builtin {
                            LogicBuiltin::IntDiv => left_i128.checked_div(right_i128),
                            LogicBuiltin::IntMod => left_i128.checked_rem(right_i128),
                            LogicBuiltin::ListAt
                            | LogicBuiltin::ListSlice
                            | LogicBuiltin::RegexMatch
                            | LogicBuiltin::RegexPattern => None,
                        };
                        match result {
                            Some(result) => Some(ClosedValue::Integer(WideInt::from_i128(
                                result, phase, meter,
                            )?)),
                            None => None,
                        }
                    }
                    LogicBuiltin::ListAt => {
                        let [
                            Some(ClosedValue::Term(Term::ListValue(slots))),
                            Some(ClosedValue::Integer(index)),
                        ] = args.as_slice()
                        else {
                            values.push(None);
                            continue;
                        };
                        let Some(index) = index.to_i128(phase, meter)? else {
                            values.push(None);
                            continue;
                        };
                        if index < 0 {
                            values.push(None);
                            continue;
                        }
                        let Ok(index) = usize::try_from(index) else {
                            values.push(None);
                            continue;
                        };
                        let Some(Some(term)) = slots.get(index) else {
                            values.push(None);
                            continue;
                        };
                        if let Term::TargetValue(target) = term
                            && !target_is_wf(target)
                        {
                            values.push(None);
                            continue;
                        }
                        Some(closed_from_term(term.clone(), phase, meter)?)
                    }
                    LogicBuiltin::ListSlice => {
                        let [
                            Some(ClosedValue::Term(Term::ListValue(slots))),
                            Some(ClosedValue::Integer(start)),
                            Some(ClosedValue::Integer(stop)),
                        ] = args.as_slice()
                        else {
                            values.push(None);
                            continue;
                        };
                        let start = start.to_i128(phase, meter)?;
                        let stop = stop.to_i128(phase, meter)?;
                        let (Some(start), Some(stop)) = (start, stop) else {
                            values.push(None);
                            continue;
                        };
                        let length = i128::try_from(slots.len()).ok();
                        if let Some(length) = length
                            && 0 <= start
                            && start <= stop
                            && stop <= length
                        {
                            let start = usize::try_from(start).unwrap_or(slots.len());
                            let stop = usize::try_from(stop).unwrap_or(slots.len());
                            let sliced = slots
                                .get(start..stop)
                                .map(ToOwned::to_owned)
                                .unwrap_or_default();
                            Some(ClosedValue::Term(Term::ListValue(sliced)))
                        } else {
                            None
                        }
                    }
                    LogicBuiltin::RegexMatch | LogicBuiltin::RegexPattern => {
                        regex_builtin_value(builtin, &args, phase, meter)?
                    }
                };
                let Some(observed) = observed else {
                    values.push(None);
                    continue;
                };
                // 結果の sort が署名の結果と違うときは既定値にそろえる
                // （Lean の `observeApp` の `alignTo`）。
                let SortSlot::Fixed(expected) = result_slot else {
                    values.push(None);
                    continue;
                };
                if value_sort(&observed) == Some(expected.clone()) {
                    values.push(Some(observed));
                } else {
                    values.push(Some(default_closed_value(expected, phase, meter)?));
                }
            }
        }
    }
    values.pop().ok_or(ProofStop::Malformed)
}

/// 正規表現のパターンを解析し、パターンの文字の読取りと解析した木の大きさを数える。
fn parse_regex_metered<S: ActionSink>(
    arena: &mut RegexArena,
    pattern: &str,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<RegexId>, ProofStop> {
    let Ok(id) = parse(arena, pattern) else {
        return Ok(None);
    };
    let remaining = meter.remaining();
    if remaining == 0 {
        return Err(ProofStop::StepsExhausted);
    }
    let Some(nodes) = arena.expanded_nodes(id, remaining) else {
        match meter.work_many(phase, Operation::Node, remaining.saturating_add(1)) {
            Ok(()) | Err(_) => return Err(ProofStop::StepsExhausted),
        }
    };
    meter.work_many(phase, Operation::Node, nodes)?;
    Ok(Some(id))
}

/// `regexMatch` と `regexPattern` の閉じた評価。解析したパターンの大きさと、
/// 一致の仕事（NFA を作る仕事と、作った命令の数と、全ての文字で訪れた状態の数の和）を数える。
/// 一致は残りの歩数を上限にして計算し、上限を超えた時点で止める。二か所の呼び出しはこの関数を通す。
fn regex_builtin_value<S: ActionSink>(
    builtin: LogicBuiltin,
    args: &[Option<ClosedValue>],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    match builtin {
        LogicBuiltin::RegexMatch => {
            let [
                Some(ClosedValue::Term(Term::String(text))),
                Some(ClosedValue::Term(Term::String(pattern))),
            ] = args
            else {
                return Ok(None);
            };
            let mut arena = RegexArena::new();
            let Some(id) = parse_regex_metered(&mut arena, pattern.as_ref(), phase, meter)? else {
                return Ok(Some(ClosedValue::Term(Term::Boolean(false))));
            };
            let remaining = meter.remaining();
            if remaining == 0 {
                return Err(ProofStop::StepsExhausted);
            }
            let Some(work) = matches_string_work_limited(&mut arena, id, text.as_ref(), remaining)
            else {
                match meter.work_many(phase, Operation::Node, remaining.saturating_add(1)) {
                    Ok(()) | Err(_) => return Err(ProofStop::StepsExhausted),
                }
            };
            meter.work_many(phase, Operation::Node, work.nodes)?;
            Ok(Some(ClosedValue::Term(Term::Boolean(work.matched))))
        }
        LogicBuiltin::RegexPattern => {
            let [Some(ClosedValue::Term(Term::String(pattern)))] = args else {
                return Ok(None);
            };
            let mut arena = RegexArena::new();
            let valid = parse_regex_metered(&mut arena, pattern.as_ref(), phase, meter)?.is_some();
            Ok(Some(ClosedValue::Term(Term::Boolean(valid))))
        }
        LogicBuiltin::IntDiv
        | LogicBuiltin::IntMod
        | LogicBuiltin::ListAt
        | LogicBuiltin::ListSlice => Ok(None),
    }
}

/// 組込みの論理関数の引数の数。
fn builtin_arity(builtin: LogicBuiltin) -> usize {
    match builtin {
        LogicBuiltin::IntDiv
        | LogicBuiltin::IntMod
        | LogicBuiltin::ListAt
        | LogicBuiltin::RegexMatch => 2,
        LogicBuiltin::ListSlice => 3,
        LogicBuiltin::RegexPattern => 1,
    }
}

/// 署名の位置の見方で値をそろえる sort（Lean の `SortSlot.viewSort`）。
fn view_sort(slot: &SortSlot) -> Option<Sort> {
    match slot {
        SortSlot::Fixed(Sort::Decimal)
        | SortSlot::Fixed(Sort::Float64)
        | SortSlot::Fixed(Sort::Float32)
        | SortSlot::Fixed(Sort::Bytes)
        | SortSlot::Fixed(Sort::Target(_))
        | SortSlot::TVar(_)
        | SortSlot::Unobserved => None,
        SortSlot::Fixed(sort) => Some(sort.clone()),
    }
}

/// 範囲の対象が整形式か（Lean の `Scope.Domain.Target.WF`）。
fn target_is_wf(target: &scope::Target) -> bool {
    fn name_wf(labels: &[String]) -> bool {
        !labels.is_empty()
            && labels.iter().all(|label| {
                !label.is_empty()
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            })
            && !(labels.len() == 4
                && labels
                    .iter()
                    .all(|label| label.bytes().all(|b| b.is_ascii_digit())))
    }
    match target {
        scope::Target::Path(path) => path.parts().iter().all(|part| {
            !matches!(part.as_str(), "" | "." | "..") && !part.contains(['/', '\\', '\0'])
        }),
        scope::Target::Host(scope::HostTarget::Name(name)) => name_wf(name.labels()),
        scope::Target::Host(scope::HostTarget::Ip(_)) => true,
        scope::Target::Endpoint(endpoint) => match &endpoint.host {
            scope::HostTarget::Name(name) => name_wf(name.labels()),
            scope::HostTarget::Ip(_) => true,
        },
    }
}

/// 観測した値を、位置の中へ置ける閉じた項にする。
///
/// `i128` に収まらない整数だけは `Term::Integer` で表せない。保存域へ切り詰めず、
/// その位置を含む観測全体を評価不能にする（Lean の数学の整数を近似しない）。
fn closed_to_term<S: ActionSink>(
    value: ClosedValue,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<Term>, ProofStop> {
    match value {
        ClosedValue::Integer(value) => match value.to_i128(phase, meter)? {
            Some(value) => Ok(Some(Term::Integer(value))),
            None => Ok(None),
        },
        ClosedValue::Term(term) => Ok(Some(term)),
    }
}

/// 項を観測した値に戻す。欄の射影が整数の位置を返すときに使う。
fn closed_from_term<S: ActionSink>(
    term: Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<ClosedValue, ProofStop> {
    match term {
        Term::Integer(value) => Ok(ClosedValue::Integer(WideInt::from_i128(
            value, phase, meter,
        )?)),
        term @ (Term::Var(_)
        | Term::Character(_)
        | Term::Float64(_)
        | Term::Float32(_)
        | Term::Decimal { .. }
        | Term::Boolean(_)
        | Term::Unit
        | Term::String(_)
        | Term::ListValue(_)
        | Term::BytesValue(_)
        | Term::MapValue { .. }
        | Term::SetValue(_)
        | Term::DataValue { .. }
        | Term::TargetValue(_)
        | Term::Field(_, _)
        | Term::Measure(_, _)
        | Term::Add(_, _)
        | Term::Neg(_)
        | Term::Scale(_, _)
        | Term::App { .. }) => Ok(ClosedValue::Term(term)),
    }
}

/// 観測した値の sort。整数以外は値の項の形から決まる。
fn value_sort(value: &ClosedValue) -> Option<Sort> {
    match value {
        ClosedValue::Integer(_) => Some(Sort::Integer),
        ClosedValue::Term(term) => term_value_sort(term),
    }
}

/// 閉じた値の項の sort。項の sort を引く文脈を必要としない形だけを扱う。
fn term_value_sort(term: &Term) -> Option<Sort> {
    match term {
        Term::Integer(_) => Some(Sort::Integer),
        Term::Character(_) => Some(Sort::Character),
        Term::Float64(_) => Some(Sort::Float64),
        Term::Float32(_) => Some(Sort::Float32),
        Term::Decimal { .. } => Some(Sort::Decimal),
        Term::Boolean(_) => Some(Sort::Boolean),
        Term::Unit => Some(Sort::Unit),
        Term::String(_) => Some(Sort::String),
        Term::ListValue(_) => Some(Sort::List),
        Term::BytesValue(_) => Some(Sort::Bytes),
        Term::MapValue { .. } => Some(Sort::Map),
        Term::SetValue(_) => Some(Sort::Set),
        Term::DataValue { .. } => Some(Sort::Data),
        Term::TargetValue(target) => Some(Sort::Target(target.kind())),
        Term::Var(_)
        | Term::Field(_, _)
        | Term::Measure(_, _)
        | Term::Add(_, _)
        | Term::Neg(_)
        | Term::Scale(_, _)
        | Term::App { .. } => None,
    }
}

/// 項を辿る待ち。位置の並びは一組ずつ進め、位置（`None` を含む）ごとに数える。
///
/// 位置の並びを一度に全て積むと、変数を見つけて早く返したときに、積んだだけで
/// 数えていない仕事を捨てることになる（AGENTS.md「実装の規約」の計上の省略）。
enum WalkTask<'a> {
    /// 一つの項を訪ねる。
    Term(&'a Term),
    /// 位置の並び。`next` の位置から一つずつ進める。
    Slots {
        /// 位置の並び。
        items: &'a [Option<Term>],
        /// 次に訪ねる位置。
        next: usize,
    },
}

/// 項が値の変数を含まないこと（Lean の `Term.Closed`）。位置の中も辿る。
///
/// 項の節を一つ訪ねるごとに `Operation::Node` を、位置を一つ（`None` を含む）
/// 訪ねるごとにも `Operation::Node` を、その仕事の直前に数える。
pub(crate) fn term_is_closed<S: ActionSink>(
    term: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    let mut pending = vec![WalkTask::Term(term)];
    while let Some(task) = pending.pop() {
        match task {
            WalkTask::Term(term) => {
                meter.work(phase, Operation::Node)?;
                match term {
                    Term::Var(_) => return Ok(false),
                    Term::ListValue(items)
                    | Term::SetValue(items)
                    | Term::App {
                        arguments: items, ..
                    } => {
                        push_walk_slots(&mut pending, items);
                    }
                    Term::MapValue { keys, values } => {
                        // 鍵を先に辿る。二つの並びはそれぞれ一つの待ちとして進める。
                        push_walk_slots(&mut pending, values);
                        push_walk_slots(&mut pending, keys);
                    }
                    Term::DataValue { fields, .. } => {
                        push_walk_slots(&mut pending, fields);
                    }
                    Term::Field(_, receiver)
                    | Term::Measure(_, receiver)
                    | Term::Neg(receiver)
                    | Term::Scale(_, receiver) => pending.push(WalkTask::Term(receiver)),
                    Term::Add(left, right) => {
                        pending.push(WalkTask::Term(right));
                        pending.push(WalkTask::Term(left));
                    }
                    Term::Integer(_)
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
            WalkTask::Slots { items, next } => {
                let Some(slot) = items.get(next) else {
                    // 続きは位置の数より小さいときだけ積む。届かない腕である。
                    return Err(ProofStop::Malformed);
                };
                meter.work(phase, Operation::Node)?;
                let following = next.saturating_add(1);
                if following < items.len() {
                    pending.push(WalkTask::Slots {
                        items,
                        next: following,
                    });
                }
                if let Some(term) = slot {
                    pending.push(WalkTask::Term(term));
                }
            }
        }
    }
    Ok(true)
}

/// 位置の並びを一つの待ちとして積む。取り出すたびに一つだけ進める。
fn push_walk_slots<'a>(tasks: &mut Vec<WalkTask<'a>>, items: &'a [Option<Term>]) {
    if !items.is_empty() {
        tasks.push(WalkTask::Slots { items, next: 0 });
    }
}

/// 構成子の名前を写す。宣言された名前は束縛の番号を写し、字面は byte を数える。
fn copy_constructor<S: ActionSink>(
    constructor: &ConName,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<ConName, ProofStop> {
    match constructor.binding() {
        Some(binding) => {
            meter.work(phase, Operation::Element)?;
            Ok(ConName::declared(binding))
        }
        None => {
            let text = constructor.text();
            let count = u64::try_from(text.len()).map_err(|_| ProofStop::Malformed)?;
            meter.work_many(phase, Operation::ReadByte, count)?;
            Ok(ConName::from_text(text.as_ref()))
        }
    }
}

/// 代入の並びから変数の像を引く。比較の回数を数える。
fn lookup_assignment<'a, S: ActionSink>(
    assignment: &'a [(TermVar, Term)],
    variable: &TermVar,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<&'a Term>, ProofStop> {
    for (key, term) in assignment {
        meter.work(phase, Operation::CompareWord)?;
        if key == variable {
            return Ok(Some(term));
        }
    }
    Ok(None)
}

/// 代入の項の sort を引く文脈。変数の番号は固定幅の鍵なので、番号ごとの表を持つ。
///
/// 出現ごとの線形の走査をしない。表の構築は、要素を一つ入れるごとに
/// `Operation::Element` で数え、引く仕事は固定幅の鍵の一つの照会として
/// `assignment_sorts` が `Operation::CompareWord` で数える。
struct AssignmentSorts {
    entries: std::collections::HashMap<TermVar, Sort>,
}

impl AssignmentSorts {
    /// 番号に対応する sort。
    fn find(&self, wanted: &TermVar) -> Option<Sort> {
        self.entries.get(wanted).map(copy_sort)
    }
}

impl SortCtx for AssignmentSorts {
    fn bound(&self, index: u32) -> Option<Sort> {
        self.find(&TermVar::Bound(index))
    }

    fn local(&self, id: BindingId) -> Option<Sort> {
        self.find(&TermVar::Local(id))
    }

    fn arg_slot(&self, call: NodeId, index: u32) -> Option<Sort> {
        self.find(&TermVar::ArgSlot { call, index })
    }
}

/// sort の写し。`Sort` は固定幅の欄だけを持つので、欄ごとに組み直す。
fn copy_sort(sort: &Sort) -> Sort {
    match sort {
        Sort::Integer => Sort::Integer,
        Sort::Character => Sort::Character,
        Sort::Float64 => Sort::Float64,
        Sort::Float32 => Sort::Float32,
        Sort::Decimal => Sort::Decimal,
        Sort::Boolean => Sort::Boolean,
        Sort::Unit => Sort::Unit,
        Sort::String => Sort::String,
        Sort::List => Sort::List,
        Sort::Bytes => Sort::Bytes,
        Sort::Map => Sort::Map,
        Sort::Set => Sort::Set,
        Sort::Data => Sort::Data,
        Sort::Target(kind) => Sort::Target(*kind),
    }
}

/// 代入で置き換えた後の述語の sort の文脈を作る。
///
/// 述語に残る変数が代入に無いとき、代入の項が閉じていないとき、代入の項の sort が
/// 引けないときは `None` を返す（Lean の `(predBind ν p).evalClosed` の `WF`・`Sorted`）。
fn assignment_sorts<'a, S: ActionSink>(
    pred: &'a Pred,
    assignment: &'a [(TermVar, Term)],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<AssignmentSorts>, ProofStop> {
    let mut sorts = AssignmentSorts {
        entries: std::collections::HashMap::new(),
    };
    let mut preds: Vec<&'a Pred> = vec![pred];
    let mut terms: Vec<WalkTask<'a>> = Vec::new();
    while let Some(pred) = preds.pop() {
        meter.work(phase, Operation::Node)?;
        match pred {
            Pred::True | Pred::False => {}
            Pred::And(left, right) | Pred::Or(left, right) => {
                preds.push(right);
                preds.push(left);
            }
            Pred::Not(argument) => preds.push(argument),
            Pred::Eq(left, right)
            | Pred::Le(left, right)
            | Pred::Lt(left, right)
            | Pred::ObsEq(_, left, right) => {
                terms.push(WalkTask::Term(right));
                terms.push(WalkTask::Term(left));
            }
            Pred::Compare { left, right, .. } => {
                terms.push(WalkTask::Term(right));
                terms.push(WalkTask::Term(left));
            }
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => terms.push(WalkTask::Term(value)),
        }
    }
    while let Some(task) = terms.pop() {
        match task {
            WalkTask::Term(term) => {
                meter.work(phase, Operation::Node)?;
                match term {
                    Term::Var(variable) => {
                        // 表の照会を二回数える。この走査の照会と、後の
                        // `check_sorts` が `SortCtx` を引くときの照会である。
                        // 表は固定幅の鍵の対応なので、照会の仕事は代入の大きさに
                        // 比例しない。
                        meter.work(phase, Operation::CompareWord)?;
                        meter.work(phase, Operation::CompareWord)?;
                        if sorts.find(variable).is_some() {
                            continue;
                        }
                        let Some(assigned) = lookup_assignment(assignment, variable, phase, meter)?
                        else {
                            return Ok(None);
                        };
                        if !term_is_closed(assigned, phase, meter)? {
                            return Ok(None);
                        }
                        let Some(value) = eval_term_in(assigned, None, phase, meter)? else {
                            return Ok(None);
                        };
                        let Some(sort) = value_sort(&value) else {
                            return Ok(None);
                        };
                        meter.work(phase, Operation::Element)?;
                        sorts.entries.insert(variable.clone(), sort);
                    }
                    Term::ListValue(items)
                    | Term::SetValue(items)
                    | Term::App {
                        arguments: items, ..
                    } => {
                        push_walk_slots(&mut terms, items);
                    }
                    Term::MapValue { keys, values } => {
                        // 鍵を先に辿る。二つの並びはそれぞれ一つの待ちとして進める。
                        push_walk_slots(&mut terms, values);
                        push_walk_slots(&mut terms, keys);
                    }
                    Term::DataValue { fields, .. } => {
                        push_walk_slots(&mut terms, fields);
                    }
                    Term::Field(_, receiver)
                    | Term::Measure(_, receiver)
                    | Term::Neg(receiver)
                    | Term::Scale(_, receiver) => terms.push(WalkTask::Term(receiver)),
                    Term::Add(left, right) => {
                        terms.push(WalkTask::Term(right));
                        terms.push(WalkTask::Term(left));
                    }
                    Term::Integer(_)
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
            WalkTask::Slots { items, next } => {
                let Some(slot) = items.get(next) else {
                    // 続きは位置の数より小さいときだけ積む。届かない腕である。
                    return Err(ProofStop::Malformed);
                };
                meter.work(phase, Operation::Node)?;
                let following = next.saturating_add(1);
                if following < items.len() {
                    terms.push(WalkTask::Slots {
                        items,
                        next: following,
                    });
                }
                if let Some(term) = slot {
                    terms.push(WalkTask::Term(term));
                }
            }
        }
    }
    Ok(Some(sorts))
}

/// 値の項（変数と演算を含まない項）か。深い値でもスタックを使わずに見る。
fn is_value_term(term: &Term) -> bool {
    let mut pending = vec![term];
    while let Some(term) = pending.pop() {
        match term {
            Term::Var(_)
            | Term::Field(..)
            | Term::Measure(..)
            | Term::Add(..)
            | Term::Neg(_)
            | Term::Scale(..)
            | Term::App { .. } => return false,
            Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
            Term::ListValue(slots) | Term::SetValue(slots) => {
                pending.extend(slots.iter().flatten());
            }
            Term::DataValue { fields, .. } => {
                pending.extend(fields.iter().flatten());
            }
            Term::MapValue { keys, values } => {
                pending.extend(keys.iter().flatten());
                pending.extend(values.iter().flatten());
            }
        }
    }
    true
}

fn default_host() -> scope::HostTarget {
    match scope::HostTarget::parse("localhost") {
        Ok(host) => host,
        Err(_) => match scope::HostTarget::parse("127.0.0.1") {
            Ok(host) => host,
            Err(_) => scope::HostTarget::Ip(scope::IpAddress::V4(2130706433)),
        },
    }
}

fn default_path() -> scope::Path {
    // `Path::parse` は "/" を無条件に受理する（types::scope の定義の最初の分岐）。
    match scope::Path::parse("/") {
        Ok(path) => path,
        Err(_) => match scope::Path::from_parts(Vec::new()) {
            Ok(path) => path,
            Err(_) => unreachable!("Path::parse は斜線だけの入力を受理する"),
        },
    }
}

fn default_target_value(kind: &scope::Kind) -> Term {
    let target = match kind {
        scope::Kind::Path => scope::Target::Path(default_path()),
        scope::Kind::Host => scope::Target::Host(default_host()),
        scope::Kind::Endpoint => scope::Target::Endpoint(scope::Endpoint {
            host: default_host(),
            port: scope::Port::new(0),
        }),
    };
    Term::TargetValue(target)
}

fn default_closed_value<S: ActionSink>(
    sort: &Sort,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<ClosedValue, ProofStop> {
    Ok(match sort {
        Sort::Integer => ClosedValue::Integer(WideInt::from_i128(0, phase, meter)?),
        Sort::Character => ClosedValue::Term(Term::Character('\0')),
        Sort::Float64 => ClosedValue::Term(Term::Float64(0)),
        Sort::Float32 => ClosedValue::Term(Term::Float32(0)),
        Sort::Decimal => ClosedValue::Term(Term::Decimal {
            coefficient: 0,
            scale: 0,
        }),
        Sort::Boolean => ClosedValue::Term(Term::Boolean(false)),
        Sort::Unit => ClosedValue::Term(Term::Unit),
        Sort::String => ClosedValue::Term(Term::String(std::sync::Arc::from(String::new()))),
        Sort::List => ClosedValue::Term(Term::ListValue(Vec::new())),
        Sort::Bytes => ClosedValue::Term(Term::BytesValue(std::sync::Arc::from(Vec::<u8>::new()))),
        Sort::Map => ClosedValue::Term(Term::MapValue {
            keys: Vec::new(),
            values: Vec::new(),
        }),
        Sort::Set => ClosedValue::Term(Term::SetValue(Vec::new())),
        Sort::Data => ClosedValue::Term(Term::DataValue {
            constructor: ConName::empty(),
            fields: Vec::new(),
        }),
        Sort::Target(kind) => ClosedValue::Term(default_target_value(kind)),
    })
}

fn normalize_data_value(value: Option<ClosedValue>) -> ClosedValue {
    match value {
        Some(value @ ClosedValue::Term(Term::DataValue { .. })) => value,
        _ => ClosedValue::Term(Term::DataValue {
            constructor: ConName::empty(),
            fields: Vec::new(),
        }),
    }
}

fn integer_d<S: ActionSink>(
    value: Option<ClosedValue>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<WideInt, ProofStop> {
    match value {
        Some(ClosedValue::Integer(wide)) => Ok(wide),
        _ => WideInt::from_i128(0, phase, meter),
    }
}

/// 射影の列を値へ適用する（Lean の `projectPath`）。
fn project_path_value<S: ActionSink>(
    refs: &[FieldRef],
    mut value: Option<ClosedValue>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    for reference in refs {
        meter.work(phase, Operation::Node)?;
        let equal = match &value {
            Some(ClosedValue::Term(Term::DataValue { constructor, .. })) => constructors_equal(
                constructor,
                &ConName::declared(reference.constructor),
                phase,
                meter,
            )?,
            _ => false,
        };
        value = Some(match &value {
            Some(ClosedValue::Term(Term::DataValue { fields, .. })) if equal => {
                let slot = usize::try_from(reference.position)
                    .ok()
                    .and_then(|index| fields.get(index));
                match slot {
                    Some(Some(slot_term)) => {
                        let slot_value = closed_from_term(slot_term.clone(), phase, meter)?;
                        match value_sort(&slot_value) {
                            Some(found) if found == reference.result => slot_value,
                            _ => default_closed_value(&reference.result, phase, meter)?,
                        }
                    }
                    _ => default_closed_value(&reference.result, phase, meter)?,
                }
            }
            _ => default_closed_value(&reference.result, phase, meter)?,
        });
    }
    Ok(value)
}

fn field_path_last_result(refs: &[FieldRef]) -> Sort {
    match refs.last() {
        Some(reference) => reference.result.clone(),
        None => Sort::Data,
    }
}

/// 射影の列を付けた項の全域の解釈（Lean の `interpretPath`）。
fn interpret_path_in<'a, S: ActionSink>(
    mut refs: Vec<FieldRef>,
    mut term: &'a Term,
    assignment: Option<&'a [(TermVar, Term)]>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    loop {
        meter.work(phase, Operation::Node)?;
        match term {
            Term::Field(reference, receiver) => {
                refs.insert(0, reference.clone());
                term = receiver;
            }
            Term::DataValue {
                constructor,
                fields,
            } if !refs.is_empty() => {
                let (head, tail) = match refs.split_first() {
                    Some(pair) => pair,
                    None => unreachable!("refs は空でない"),
                };
                let head = head.clone();
                if !constructors_equal(
                    constructor,
                    &ConName::declared(head.constructor),
                    phase,
                    meter,
                )? {
                    return Ok(Some(default_closed_value(
                        &field_path_last_result(&refs),
                        phase,
                        meter,
                    )?));
                }
                let slot = usize::try_from(head.position)
                    .ok()
                    .and_then(|index| fields.get(index));
                match slot {
                    Some(Some(slot_term)) => {
                        // 欄の項の解釈の sort が射影の結果の sort と違うときは既定値を返す
                        // （Lean の `interpretPath` の確かめ）。
                        if let Some(slot_value) = interpret_in(slot_term, assignment, phase, meter)?
                            && value_sort(&slot_value) != Some(head.result.clone())
                        {
                            return Ok(Some(default_closed_value(
                                &field_path_last_result(&refs),
                                phase,
                                meter,
                            )?));
                        }
                        term = slot_term;
                        refs = tail.to_vec();
                    }
                    _ => {
                        return Ok(Some(default_closed_value(
                            &field_path_last_result(&refs),
                            phase,
                            meter,
                        )?));
                    }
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
            | Term::ListValue(_)
            | Term::BytesValue(_)
            | Term::MapValue { .. }
            | Term::SetValue(_)
            | Term::TargetValue(_)
            | Term::Measure(..)
            | Term::Add(..)
            | Term::Neg(_)
            | Term::Scale(..)
            | Term::App { .. }
            | Term::DataValue { .. } => {
                let value = interpret_in(term, assignment, phase, meter)?;
                return project_path_value(&refs, value, phase, meter);
            }
        }
    }
}

/// 全域の解釈（Lean の `Term.interpret`）。`None` は未観測の変数だけである。
fn interpret_in<S: ActionSink>(
    term: &Term,
    assignment: Option<&[(TermVar, Term)]>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    meter.work(phase, Operation::Node)?;
    match term {
        Term::Var(variable) => match assignment {
            Some(assignment) => match lookup_assignment(assignment, variable, phase, meter)? {
                Some(assigned) => {
                    if term_is_closed(assigned, phase, meter)? {
                        interpret_in(assigned, None, phase, meter)
                    } else {
                        Ok(None)
                    }
                }
                None => Ok(None),
            },
            None => Ok(None),
        },
        Term::Field(reference, receiver) => {
            interpret_path_in(vec![reference.clone()], receiver, assignment, phase, meter)
        }
        Term::Add(left, right) => {
            let left = integer_d(interpret_in(left, assignment, phase, meter)?, phase, meter)?;
            let right = integer_d(interpret_in(right, assignment, phase, meter)?, phase, meter)?;
            Ok(Some(ClosedValue::Integer(left.add(&right, phase, meter)?)))
        }
        Term::Neg(argument) => {
            let value = integer_d(
                interpret_in(argument, assignment, phase, meter)?,
                phase,
                meter,
            )?;
            Ok(Some(ClosedValue::Integer(value.neg(phase, meter)?)))
        }
        Term::Scale(coefficient, argument) => {
            let value = integer_d(
                interpret_in(argument, assignment, phase, meter)?,
                phase,
                meter,
            )?;
            let coefficient = WideInt::from_i128(*coefficient, phase, meter)?;
            Ok(Some(ClosedValue::Integer(
                coefficient.mul(&value, phase, meter)?,
            )))
        }
        Term::Measure(measure, argument) => {
            let value = interpret_in(argument, assignment, phase, meter)?;
            match value {
                Some(value) => match measure_value(measure, value, phase, meter)? {
                    Some(measured) => Ok(Some(measured)),
                    None => Ok(Some(ClosedValue::Integer(WideInt::from_i128(
                        0, phase, meter,
                    )?))),
                },
                None => Ok(Some(ClosedValue::Integer(WideInt::from_i128(
                    0, phase, meter,
                )?))),
            }
        }
        // 記号の適用の全域の解釈。組込みの記号で結果の sort が固定のものだけを
        // 評価する（Lean の `Term.interpret` の `app`。定義済み・パラメータの記号は
        // モデルの意味を要するので値を返さない）。
        Term::App { head, arguments } => {
            if let (SymbolRef::Builtin(builtin), SortSlot::Fixed(expected)) =
                (&head.symbol, &head.sig.result)
            {
                interpret_builtin_app(
                    *builtin,
                    expected,
                    &head.sig.arguments,
                    arguments,
                    phase,
                    meter,
                )
            } else {
                Ok(None)
            }
        }
        // 列・集合・対応・データの値は、欄の項を全域の解釈で読む（Lean の `interpretSlots`）。
        Term::ListValue(_) | Term::MapValue { .. } | Term::SetValue(_) | Term::DataValue { .. } => {
            interpret_container_in(term, assignment, phase, meter)
        }
        // 残りの項は解釈と観測が一致する（Lean の `Term.interpret` の各腕）。
        Term::Integer(_)
        | Term::Character(_)
        | Term::Float64(_)
        | Term::Float32(_)
        | Term::Decimal { .. }
        | Term::Boolean(_)
        | Term::Unit
        | Term::String(_)
        | Term::BytesValue(_)
        | Term::TargetValue(_) => eval_term_in(term, assignment, phase, meter),
    }
}

/// 閉じた値の観測を sort へそろえる（Lean の `Observation.alignTo` の fixed の sort）。
fn align_closed_value<S: ActionSink>(
    expected: &Sort,
    value: ClosedValue,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<ClosedValue, ProofStop> {
    if value_sort(&value).as_ref() == Some(expected) {
        Ok(value)
    } else {
        default_closed_value(expected, phase, meter)
    }
}

/// 結果の sort が固定の組込みの適用を、全域の解釈で評価する
/// （Lean の `Term.interpret` の `app` と `LogicBuiltin.eval`）。
fn interpret_builtin_app<S: ActionSink>(
    builtin: LogicBuiltin,
    expected: &Sort,
    signature: &[SortSlot],
    arguments: &[Option<Term>],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    if arguments.len() != signature.len() || arguments.len() != builtin_arity(builtin) {
        return Ok(None);
    }
    let mut aligned = Vec::with_capacity(arguments.len());
    for (slot, signature_slot) in arguments.iter().zip(signature.iter()) {
        let Some(term) = slot else {
            if matches!(view_sort(signature_slot), Some(Sort::String)) {
                aligned.push(Some(ClosedValue::Term(Term::String(Arc::from("")))));
            } else {
                aligned.push(None);
            }
            continue;
        };
        let Some(value) = interpret_in(term, None, phase, meter)? else {
            return Ok(None);
        };
        let value = match view_sort(signature_slot) {
            Some(expected) => align_closed_value(&expected, value, phase, meter)?,
            None => value,
        };
        aligned.push(Some(value));
    }
    let observed = match builtin {
        LogicBuiltin::IntDiv | LogicBuiltin::IntMod => match aligned.as_slice() {
            [
                Some(ClosedValue::Integer(left)),
                Some(ClosedValue::Integer(right)),
            ] => {
                let Some(left) = left.to_i128(phase, meter)? else {
                    return Ok(None);
                };
                let Some(right) = right.to_i128(phase, meter)? else {
                    return Ok(None);
                };
                if right == 0 {
                    None
                } else {
                    let result = match builtin {
                        LogicBuiltin::IntDiv => left.checked_div(right),
                        LogicBuiltin::IntMod => left.checked_rem(right),
                        LogicBuiltin::ListAt
                        | LogicBuiltin::ListSlice
                        | LogicBuiltin::RegexMatch
                        | LogicBuiltin::RegexPattern => None,
                    };
                    match result {
                        Some(result) => Some(ClosedValue::Integer(WideInt::from_i128(
                            result, phase, meter,
                        )?)),
                        None => None,
                    }
                }
            }
            _ => None,
        },
        LogicBuiltin::ListAt => match aligned.as_slice() {
            [
                Some(ClosedValue::Term(Term::ListValue(slots))),
                Some(ClosedValue::Integer(index)),
            ] => {
                let Some(index) = index.to_i128(phase, meter)? else {
                    return Ok(Some(default_closed_value(expected, phase, meter)?));
                };
                if index < 0 {
                    return Ok(Some(default_closed_value(expected, phase, meter)?));
                }
                let Ok(index) = usize::try_from(index) else {
                    return Ok(Some(default_closed_value(expected, phase, meter)?));
                };
                match slots.get(index) {
                    Some(Some(term)) => {
                        if let Term::TargetValue(target) = term
                            && !target_is_wf(target)
                        {
                            return Ok(Some(default_closed_value(expected, phase, meter)?));
                        }
                        Some(closed_from_term(term.clone(), phase, meter)?)
                    }
                    _ => None,
                }
            }
            _ => None,
        },
        LogicBuiltin::ListSlice => match aligned.as_slice() {
            [
                Some(ClosedValue::Term(Term::ListValue(slots))),
                Some(ClosedValue::Integer(start)),
                Some(ClosedValue::Integer(stop)),
            ] => {
                let Some(start) = start.to_i128(phase, meter)? else {
                    return Ok(Some(default_closed_value(expected, phase, meter)?));
                };
                let Some(stop) = stop.to_i128(phase, meter)? else {
                    return Ok(Some(default_closed_value(expected, phase, meter)?));
                };
                let length = i128::try_from(slots.len()).ok();
                if let Some(length) = length
                    && 0 <= start
                    && start <= stop
                    && stop <= length
                {
                    let start = usize::try_from(start).unwrap_or(slots.len());
                    let stop = usize::try_from(stop).unwrap_or(slots.len());
                    let sliced = slots
                        .get(start..stop)
                        .map(ToOwned::to_owned)
                        .unwrap_or_default();
                    Some(ClosedValue::Term(Term::ListValue(sliced)))
                } else {
                    None
                }
            }
            _ => None,
        },
        LogicBuiltin::RegexMatch | LogicBuiltin::RegexPattern => {
            regex_builtin_value(builtin, &aligned, phase, meter)?
        }
    };
    let result = match observed {
        Some(value) => align_closed_value(expected, value, phase, meter)?,
        None => default_closed_value(expected, phase, meter)?,
    };
    Ok(Some(result))
}

/// 閉じた清い項のリストの観測（Lean の `observeAs SymbolModel.empty .. .list`）。
pub(crate) fn observe_as_list_closed<S: ActionSink>(
    term: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    let Some(value) = interpret_in(term, None, phase, meter)? else {
        return Ok(None);
    };
    if value_sort(&value) == Some(Sort::List) {
        Ok(Some(value))
    } else {
        Ok(None)
    }
}

/// 列・集合・対応・データの値の全域の解釈。Lean の `Term.interpret` は欄の項を
/// `Term.interpret` で読み、観測が失敗した欄の項も既定値などの値を持つ。
///
/// まず部分の観測と同じ仕事で観測する。欄の観測が一つも失敗しなければ、観測と全域の解釈は
/// 同じ値である（Lean の `Term.observeExact_sound`）。失敗したときだけ、欄を全域の解釈で
/// 読み直す（その分の仕事を足す）。`i128` に収まらない整数の欄は、観測と同じく値の全体を
/// 評価不能にする。
fn interpret_container_in<S: ActionSink>(
    term: &Term,
    assignment: Option<&[(TermVar, Term)]>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    let mut slot_failed = false;
    let value = eval_term_flagged(term, assignment, phase, meter, &mut slot_failed)?;
    if !slot_failed {
        return Ok(value);
    }
    let rebuilt = match term {
        Term::ListValue(items) => {
            interpret_slots_in(items, assignment, phase, meter)?.map(Term::ListValue)
        }
        Term::SetValue(items) => {
            interpret_slots_in(items, assignment, phase, meter)?.map(Term::SetValue)
        }
        Term::MapValue { keys, values } => {
            let Some(keys) = interpret_slots_in(keys, assignment, phase, meter)? else {
                return Ok(None);
            };
            interpret_slots_in(values, assignment, phase, meter)?
                .map(|values| Term::MapValue { keys, values })
        }
        Term::DataValue {
            constructor,
            fields,
        } => match interpret_slots_in(fields, assignment, phase, meter)? {
            Some(fields) => Some(Term::DataValue {
                constructor: copy_constructor(constructor, phase, meter)?,
                fields,
            }),
            None => None,
        },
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
        | Term::TargetValue(_)
        | Term::Field(..)
        | Term::Measure(..)
        | Term::Add(..)
        | Term::Neg(_)
        | Term::Scale(..)
        | Term::App { .. } => return Ok(value),
    };
    Ok(rebuilt.map(ClosedValue::Term))
}

/// 欄の列を全域の解釈で読む（Lean の `interpretSlots`）。構文に項の無い欄と、値の無い変数の欄は
/// `None` の欄にする。値を位置の項へ写せない（`i128` の外の整数）ときは `None` を返す。
fn interpret_slots_in<S: ActionSink>(
    items: &[Option<Term>],
    assignment: Option<&[(TermVar, Term)]>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<Vec<Option<Term>>>, ProofStop> {
    let mut out = Vec::new();
    for item in items {
        meter.work(phase, Operation::Element)?;
        match item {
            None => out.push(None),
            Some(item) => match interpret_in(item, assignment, phase, meter)? {
                None => out.push(None),
                Some(value) => match closed_to_term(value, phase, meter)? {
                    Some(term) => out.push(Some(term)),
                    None => return Ok(None),
                },
            },
        }
    }
    Ok(Some(out))
}

/// 深い見方の射影（Lean の `dataSeeView`）。代入は欄の項の解釈でのみ使う。
fn data_see_view_in<'a, S: ActionSink>(
    mut refs: Vec<FieldRef>,
    term: &'a Term,
    assignment: Option<&'a [(TermVar, Term)]>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    let mut cur = term;
    loop {
        meter.work(phase, Operation::Node)?;
        match cur {
            Term::Field(reference, receiver) => {
                refs.insert(0, reference.clone());
                cur = receiver;
            }
            Term::DataValue {
                constructor,
                fields,
            } => {
                if refs.is_empty() {
                    let mut out = Vec::new();
                    for slot in fields {
                        match slot {
                            None => out.push(None),
                            Some(slot_term) => {
                                let viewed = data_view_in(slot_term, assignment, phase, meter)?;
                                match viewed {
                                    None => out.push(None),
                                    Some(value) => match closed_to_term(value, phase, meter)? {
                                        Some(term) => out.push(Some(term)),
                                        // 欄の観測を項へ写せないときは観測全体を評価不能にする
                                        // （`eval_term_in` の Slots の腕と同じ扱い）。
                                        None => return Ok(None),
                                    },
                                }
                            }
                        }
                    }
                    return Ok(Some(ClosedValue::Term(Term::DataValue {
                        constructor: constructor.clone(),
                        fields: out,
                    })));
                }
                let (head, tail) = match refs.split_first() {
                    Some(pair) => pair,
                    None => unreachable!("refs は空でない"),
                };
                let head = head.clone();
                if !constructors_equal(
                    constructor,
                    &ConName::declared(head.constructor),
                    phase,
                    meter,
                )? {
                    return Ok(None);
                }
                // 深い見方の結果の sort は `data` であるため、結果の sort が `data` でない
                // 射影の段では深い見方は失敗する（Lean の `dataSeeView` の確かめ）。
                if head.result != Sort::Data {
                    return Ok(None);
                }
                let slot = usize::try_from(head.position)
                    .ok()
                    .and_then(|index| fields.get(index));
                match slot {
                    Some(Some(slot_term)) => {
                        cur = slot_term;
                        refs = tail.to_vec();
                    }
                    _ => return Ok(None),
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
            | Term::ListValue(_)
            | Term::BytesValue(_)
            | Term::MapValue { .. }
            | Term::SetValue(_)
            | Term::TargetValue(_)
            | Term::Measure(..)
            | Term::Add(..)
            | Term::Neg(_)
            | Term::Scale(..)
            | Term::App { .. } => return Ok(None),
        }
    }
}

/// 深い見方（Lean の `dataViewG`）。
fn data_view_in<S: ActionSink>(
    term: &Term,
    assignment: Option<&[(TermVar, Term)]>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    if is_value_term(term) {
        return eval_term_in(term, None, phase, meter);
    }
    meter.work(phase, Operation::Node)?;
    match data_see_view_in(Vec::new(), term, assignment, phase, meter)? {
        Some(value) => Ok(Some(value)),
        None => interpret_in(term, assignment, phase, meter),
    }
}

/// `data` の観測への深い見方（Lean の `dataSeeG`）。
///
/// 深い見方が得られない項は `None` とする。大きな整数の欄のように観測を項へ
/// 写せない項を既定の data の値に潰すと、異なる二つの値が等しく見えるためである
/// （評価不能を既定値に変えない。設計書 01-12「Closed predicate evaluation and
/// capture」）。観測できたが sort が `data` でない項は Lean と同じく既定値にする。
pub fn data_see_in<S: ActionSink>(
    term: &Term,
    assignment: Option<&[(TermVar, Term)]>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    let viewed = data_view_in(term, assignment, phase, meter)?;
    Ok(viewed.map(|value| normalize_data_value(Some(value))))
}

/// 一つの原子を評価する。観測できない項があれば `None`。
fn eval_atom<S: ActionSink>(
    atom: &Pred,
    assignment: Option<&[(TermVar, Term)]>,
    allow_obs_list: bool,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<bool>, ProofStop> {
    match atom {
        Pred::True => Ok(Some(true)),
        Pred::False => Ok(Some(false)),
        Pred::Eq(left, right) => {
            integer_relation(left, right, &Comparison::Eq, assignment, phase, meter)
        }
        Pred::ObsEq(sort, left, right) if allow_obs_list && *sort == Sort::List => {
            let Some(left_value) = eval_term_in(left, assignment, phase, meter)? else {
                return Ok(None);
            };
            let Some(right_value) = eval_term_in(right, assignment, phase, meter)? else {
                return Ok(None);
            };
            match (left_value, right_value) {
                (ClosedValue::Term(left), ClosedValue::Term(right))
                    if matches!(left, Term::ListValue(_))
                        && matches!(right, Term::ListValue(_)) =>
                {
                    Ok(Some(term_eq(&left, &right, phase, meter)?))
                }
                _ => Ok(None),
            }
        }
        Pred::ObsEq(..) => {
            // 代入の有無によらず `dataEq` を評価で決めない（Lean の
            // `Pred.atomReady` が `dataEq` で偽であり、`evalWith` は決めない）。
            // 両辺が閉じ深い見方が等しい場合の証明は、閉じた葉ではなく
            // `dataEqClosed` の葉（探索側）で行う（設計書 01-12「Closed predicate
            // evaluation and capture」）。`closed_true` は空の代入を `Some` で渡すため、
            // 代入の有無で分けてはならない。
            Ok(None)
        }
        Pred::Le(left, right) => {
            integer_relation(left, right, &Comparison::Le, assignment, phase, meter)
        }
        Pred::Lt(left, right) => {
            integer_relation(left, right, &Comparison::Lt, assignment, phase, meter)
        }
        Pred::Compare {
            sort,
            op,
            left,
            right,
        } => {
            if !comparison_allowed(sort, op) {
                return Ok(None);
            }
            let Some(left_value) = eval_term_in(left, assignment, phase, meter)? else {
                return Ok(None);
            };
            match value_sort(&left_value) {
                Some(found) if &found == sort => {}
                _ => return Ok(None),
            }
            let Some(right_value) = eval_term_in(right, assignment, phase, meter)? else {
                return Ok(None);
            };
            match value_sort(&right_value) {
                Some(found) if &found == sort => {}
                _ => return Ok(None),
            }
            Ok(Some(compare_values(
                sort,
                op,
                &left_value,
                &right_value,
                phase,
                meter,
            )?))
        }
        Pred::FloatClass {
            width,
            class,
            value,
        } => {
            meter.work(phase, Operation::CompareWord)?;
            let Some(value) = eval_term_in(value, assignment, phase, meter)? else {
                return Ok(None);
            };
            if let ClosedValue::Term(Term::Float64(bits)) = &value {
                return Ok(match width {
                    FloatWidth::Binary64 => Some(float_class_f64(*bits, class)),
                    FloatWidth::Binary32 => None,
                });
            }
            if let ClosedValue::Term(Term::Float32(bits)) = &value {
                return Ok(match width {
                    FloatWidth::Binary32 => Some(float_class_f32(*bits, class)),
                    FloatWidth::Binary64 => None,
                });
            }
            Ok(None)
        }
        Pred::DecimalRepresented(value) => {
            meter.work(phase, Operation::CompareWord)?;
            let Some(value) = eval_term_in(value, assignment, phase, meter)? else {
                return Ok(None);
            };
            if let ClosedValue::Term(Term::Decimal { coefficient, scale }) = &value {
                return Ok(Some(
                    coefficient.unsigned_abs() < DECIMAL_COEFFICIENT_LIMIT && *scale <= 28,
                ));
            }
            Ok(None)
        }
        Pred::CharactersIn { text, lo, hi } => {
            let Some(value) = eval_term_in(text, assignment, phase, meter)? else {
                return Ok(None);
            };
            let ClosedValue::Term(Term::String(ref text)) = value else {
                return Ok(None);
            };
            for character in text.chars() {
                meter.work(phase, Operation::ReadByte)?;
                if character < *lo || character > *hi {
                    return Ok(Some(false));
                }
            }
            Ok(Some(true))
        }
        Pred::Member { kind, value, range } => {
            meter.work(phase, Operation::CompareWord)?;
            let Some(value) = eval_term_in(value, assignment, phase, meter)? else {
                return Ok(None);
            };
            match &value {
                ClosedValue::Term(Term::TargetValue(target)) => {
                    if target.kind() != *kind || !range.fits_kind(*kind) {
                        return Ok(None);
                    }
                    Ok(Some(range.matches_kind(*kind, target)))
                }
                // 文字列の値は、対象の字面を `types::scope` の公開の解析で読む
                // （Lean の `stringMember` の `.string` の腕）。
                ClosedValue::Term(Term::String(text)) => {
                    string_member(*kind, range, text, phase, meter)
                }
                ClosedValue::Integer(_) | ClosedValue::Term(_) => Ok(None),
            }
        }
        Pred::ConstructorIs { value, constructor } => {
            let Some(value) = eval_term_in(value, assignment, phase, meter)? else {
                return Ok(None);
            };
            if let ClosedValue::Term(Term::DataValue {
                constructor: found, ..
            }) = &value
            {
                return Ok(Some(constructors_equal(found, constructor, phase, meter)?));
            }
            Ok(None)
        }
        Pred::And(_, _) | Pred::Or(_, _) | Pred::Not(_) => Ok(None),
    }
}

/// 文字列の値から対象を読み、範囲への所属を返す（Lean の `stringMember`）。
///
/// Lean の `memberReady` と同じく、文字列からの所属は path と host だけを評価し、
/// endpoint の字面は評価不能（`None`）とする。endpoint の字面は URL の authority の
/// 解析を要し、Lean も文字列からの所属を path と host に限るので、Rust は Lean より
/// 狭くない。下の `match` の `scope::Kind::Endpoint` の腕は、前の `matches!` が
/// endpoint を除くので届かない（Lean の `memberReady` の条件と同じ）。
///
/// 字面の解析は入力の長さに比例するので、読む byte をその前に数える。
fn string_member<S: ActionSink>(
    kind: scope::Kind,
    range: &scope::Range,
    text: &str,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<bool>, ProofStop> {
    if !matches!(kind, scope::Kind::Path | scope::Kind::Host) || !range.fits_kind(kind) {
        return Ok(None);
    }
    let count = u64::try_from(text.len()).map_err(|_| ProofStop::Malformed)?;
    meter.work_many(phase, Operation::ReadByte, count)?;
    let target = match kind {
        scope::Kind::Path => match scope::Path::parse(text) {
            Ok(path) => scope::Target::Path(path),
            // 相対形・home 形は Lean の `parseTargetInput` でも `stringMember` の
            // `.absolute` の腕に届かない。解析できない字面は所属しない。
            Err(_) => return Ok(Some(false)),
        },
        scope::Kind::Host => match scope::HostTarget::parse(text) {
            Ok(host) => scope::Target::Host(host),
            Err(_) => return Ok(Some(false)),
        },
        scope::Kind::Endpoint => return Ok(None),
    };
    Ok(Some(range.matches_kind(kind, &target)))
}

/// 整数の項の比較。両辺の観測が整数のときだけ結果を返す。
fn integer_relation<S: ActionSink>(
    left: &Term,
    right: &Term,
    op: &Comparison,
    assignment: Option<&[(TermVar, Term)]>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<bool>, ProofStop> {
    let Some(ClosedValue::Integer(left)) = eval_term_in(left, assignment, phase, meter)? else {
        return Ok(None);
    };
    let Some(ClosedValue::Integer(right)) = eval_term_in(right, assignment, phase, meter)? else {
        return Ok(None);
    };
    let ordering = left.compare(&right, phase, meter)?;
    let result = match op {
        Comparison::Eq => ordering == Ordering::Equal,
        Comparison::Ne => ordering != Ordering::Equal,
        Comparison::Lt => ordering == Ordering::Less,
        Comparison::Le => ordering != Ordering::Greater,
        Comparison::Gt => ordering == Ordering::Greater,
        Comparison::Ge => ordering != Ordering::Less,
    };
    Ok(Some(result))
}

/// 二つの観測を sort ごとの意味で比べる（Lean の `Observation.compare`）。
fn compare_values<S: ActionSink>(
    sort: &Sort,
    op: &Comparison,
    left: &ClosedValue,
    right: &ClosedValue,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    match (sort, left, right) {
        (
            Sort::Character,
            ClosedValue::Term(Term::Character(left)),
            ClosedValue::Term(Term::Character(right)),
        ) => {
            meter.work(phase, Operation::CompareWord)?;
            Ok(from_eq_lt(op, left == right, left < right, right < left))
        }
        (
            Sort::Decimal,
            ClosedValue::Term(Term::Decimal {
                coefficient: left,
                scale: left_scale,
            }),
            ClosedValue::Term(Term::Decimal {
                coefficient: right,
                scale: right_scale,
            }),
        ) => compare_decimal(*left, *left_scale, *right, *right_scale, op, phase, meter),
        (
            Sort::Float64,
            ClosedValue::Term(Term::Float64(left)),
            ClosedValue::Term(Term::Float64(right)),
        ) => {
            meter.work(phase, Operation::CompareWord)?;
            Ok(compare_float64(*left, *right, op))
        }
        (
            Sort::Float32,
            ClosedValue::Term(Term::Float32(left)),
            ClosedValue::Term(Term::Float32(right)),
        ) => {
            meter.work(phase, Operation::CompareWord)?;
            Ok(compare_float32(*left, *right, op))
        }
        (
            Sort::Boolean,
            ClosedValue::Term(Term::Boolean(left)),
            ClosedValue::Term(Term::Boolean(right)),
        ) => {
            meter.work(phase, Operation::CompareWord)?;
            Ok(from_eq_lt(op, left == right, false, false))
        }
        (Sort::String, ClosedValue::Term(left), ClosedValue::Term(right)) => {
            let equal = term_eq(left, right, phase, meter)?;
            Ok(from_eq_lt(op, equal, false, false))
        }
        (Sort::Unit, ClosedValue::Term(Term::Unit), ClosedValue::Term(Term::Unit)) => {
            meter.work(phase, Operation::CompareWord)?;
            Ok(from_eq_lt(op, true, false, false))
        }
        _ => Ok(false),
    }
}

/// Lean の `Comparison.fromEqLt`。
fn from_eq_lt(op: &Comparison, eq: bool, lt: bool, gt: bool) -> bool {
    match op {
        Comparison::Eq => eq,
        Comparison::Ne => !eq,
        Comparison::Lt => lt,
        Comparison::Le => lt || eq,
        Comparison::Gt => gt,
        Comparison::Ge => gt || eq,
    }
}

/// 比較の種類をその sort に許すか（Lean の `Comparison.Allowed`）。
fn comparison_allowed(sort: &Sort, op: &Comparison) -> bool {
    match sort {
        Sort::Character | Sort::Decimal | Sort::Float64 | Sort::Float32 => true,
        Sort::Boolean | Sort::String | Sort::Unit => {
            matches!(op, Comparison::Eq | Comparison::Ne)
        }
        Sort::Integer
        | Sort::List
        | Sort::Bytes
        | Sort::Map
        | Sort::Set
        | Sort::Data
        | Sort::Target(_) => false,
    }
}

/// Decimal の桁合わせと比較（Lean の `CoefficientModel.decimalAligned`・`decimal_compare`）。
fn compare_decimal<S: ActionSink>(
    left: i128,
    left_scale: u32,
    right: i128,
    right_scale: u32,
    op: &Comparison,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    let left = WideInt::from_i128(left, phase, meter)?.mul_pow10(right_scale, phase, meter)?;
    let right = WideInt::from_i128(right, phase, meter)?.mul_pow10(left_scale, phase, meter)?;
    let ordering = left.compare(&right, phase, meter)?;
    Ok(from_eq_lt(
        op,
        ordering == Ordering::Equal,
        ordering == Ordering::Less,
        ordering == Ordering::Greater,
    ))
}

/// 倍精度の NaN か。指数の全ビットが立ち、仮数が 0 でない。
fn f64_nan(bits: u64) -> bool {
    (bits & F64_EXPONENT) == F64_EXPONENT && (bits & F64_FRACTION) != 0
}

/// 単精度の NaN か。
fn f32_nan(bits: u32) -> bool {
    (bits & F32_EXPONENT) == F32_EXPONENT && (bits & F32_FRACTION) != 0
}

/// 符号を除いたビットが 0 か（正負の 0）。
fn f64_zero(bits: u64) -> bool {
    (bits & F64_ZERO) == 0
}

/// 符号を除いたビットが 0 か（正負の 0）。
fn f32_zero(bits: u32) -> bool {
    (bits & F32_ZERO) == 0
}

/// Lean の `ieeeCompare 52 11`。NaN は非等号だけを真にし、符号の違う 0 は等しい。
fn compare_float64(left: u64, right: u64, op: &Comparison) -> bool {
    if f64_nan(left) || f64_nan(right) {
        return matches!(op, Comparison::Ne);
    }
    let both_zero = f64_zero(left) && f64_zero(right);
    let left_sign = (left & F64_SIGN) != 0;
    let right_sign = (right & F64_SIGN) != 0;
    let equal = left == right || both_zero;
    let less = !both_zero
        && if left_sign != right_sign {
            left_sign
        } else if left_sign {
            right < left
        } else {
            left < right
        };
    let greater = !both_zero
        && if left_sign != right_sign {
            right_sign
        } else if left_sign {
            left < right
        } else {
            right < left
        };
    from_eq_lt(op, equal, less, greater)
}

/// Lean の `ieeeCompare 23 8`。
fn compare_float32(left: u32, right: u32, op: &Comparison) -> bool {
    if f32_nan(left) || f32_nan(right) {
        return matches!(op, Comparison::Ne);
    }
    let both_zero = f32_zero(left) && f32_zero(right);
    let left_sign = (left & F32_SIGN) != 0;
    let right_sign = (right & F32_SIGN) != 0;
    let equal = left == right || both_zero;
    let less = !both_zero
        && if left_sign != right_sign {
            left_sign
        } else if left_sign {
            right < left
        } else {
            left < right
        };
    let greater = !both_zero
        && if left_sign != right_sign {
            right_sign
        } else if left_sign {
            left < right
        } else {
            right < left
        };
    from_eq_lt(op, equal, less, greater)
}

/// Lean の `ieeeClass 52 11`。
fn float_class_f64(bits: u64, class: &FloatClass) -> bool {
    let exponent_full = (bits & F64_EXPONENT) == F64_EXPONENT;
    let fraction_zero = (bits & F64_FRACTION) == 0;
    let sign = (bits & F64_SIGN) != 0;
    match class {
        FloatClass::Finite => !exponent_full,
        FloatClass::Nan => exponent_full && !fraction_zero,
        FloatClass::PositiveInfinity => !sign && exponent_full && fraction_zero,
        FloatClass::NegativeInfinity => sign && exponent_full && fraction_zero,
        FloatClass::PositiveZero => !sign && f64_zero(bits),
        FloatClass::NegativeZero => sign && f64_zero(bits),
    }
}

/// Lean の `ieeeClass 23 8`。
fn float_class_f32(bits: u32, class: &FloatClass) -> bool {
    let exponent_full = (bits & F32_EXPONENT) == F32_EXPONENT;
    let fraction_zero = (bits & F32_FRACTION) == 0;
    let sign = (bits & F32_SIGN) != 0;
    match class {
        FloatClass::Finite => !exponent_full,
        FloatClass::Nan => exponent_full && !fraction_zero,
        FloatClass::PositiveInfinity => !sign && exponent_full && fraction_zero,
        FloatClass::NegativeInfinity => sign && exponent_full && fraction_zero,
        FloatClass::PositiveZero => !sign && f32_zero(bits),
        FloatClass::NegativeZero => sign && f32_zero(bits),
    }
}

/// 値の measure を一つ求める（Lean の `Observation.measure`）。
fn measure_value<S: ActionSink>(
    measure: &Measure,
    value: ClosedValue,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    let count = match (measure, &value) {
        (Measure::StringBytes, ClosedValue::Term(Term::String(text))) => Some(text.len()),
        (Measure::StringCharacters, ClosedValue::Term(Term::String(text))) => {
            let mut count: usize = 0;
            for _ in text.chars() {
                meter.work(phase, Operation::ReadByte)?;
                count = count.checked_add(1).ok_or(ProofStop::Malformed)?;
            }
            Some(count)
        }
        (Measure::ListLength, ClosedValue::Term(Term::ListValue(items))) => Some(items.len()),
        (Measure::BytesLength, ClosedValue::Term(Term::BytesValue(bytes))) => Some(bytes.len()),
        (Measure::MapSize, ClosedValue::Term(Term::MapValue { keys, values })) => {
            return map_size(keys, values, phase, meter);
        }
        (Measure::SetSize, ClosedValue::Term(Term::SetValue(items))) => {
            return set_size(items, phase, meter);
        }
        (Measure::CharacterCode, ClosedValue::Term(Term::Character(character))) => {
            Some(usize::try_from(u32::from(*character)).map_err(|_| ProofStop::Malformed)?)
        }
        _ => return Ok(None),
    };
    let Some(count) = count else {
        return Ok(None);
    };
    let value = i128::try_from(count).map_err(|_| ProofStop::Malformed)?;
    Ok(Some(ClosedValue::Integer(WideInt::from_i128(
        value, phase, meter,
    )?)))
}

/// 対応の大きさ。鍵の観測が全て鍵の符号化を持ち、重複する鍵を一度だけ数える。
fn map_size<S: ActionSink>(
    keys: &[Option<Term>],
    values: &[Option<Term>],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    if keys.len() != values.len() {
        return Ok(None);
    }
    let Some(count) = distinct_keys(keys, phase, meter)? else {
        return Ok(None);
    };
    let count = i128::try_from(count).map_err(|_| ProofStop::Malformed)?;
    Ok(Some(ClosedValue::Integer(WideInt::from_i128(
        count, phase, meter,
    )?)))
}

/// 集合の大きさ。重複する要素を一度だけ数える。
fn set_size<S: ActionSink>(
    items: &[Option<Term>],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ClosedValue>, ProofStop> {
    let Some(count) = distinct_keys(items, phase, meter)? else {
        return Ok(None);
    };
    let count = i128::try_from(count).map_err(|_| ProofStop::Malformed)?;
    Ok(Some(ClosedValue::Integer(WideInt::from_i128(
        count, phase, meter,
    )?)))
}

/// 鍵の符号化を持つ要素の、重複を除いた数を返す。
///
/// 鍵の比較は `key_cmp` が byte と要素ごとに数える。
fn distinct_keys<S: ActionSink>(
    items: &[Option<Term>],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<usize>, ProofStop> {
    let mut distinct: Vec<Key> = Vec::new();
    for slot in items {
        meter.work(phase, Operation::Element)?;
        let Some(term) = slot else {
            return Ok(None);
        };
        let Some(key) = key_of_term(term, phase, meter)? else {
            return Ok(None);
        };
        let mut found = false;
        for existing in &distinct {
            if key_eq(existing, &key, phase, meter)? {
                found = true;
                break;
            }
        }
        if !found {
            distinct.push(key);
        }
    }
    Ok(Some(distinct.len()))
}

/// Lean の `Observation.keyCode?` が持つ鍵の符号化。等しい観測が等しい鍵になる。
///
/// 導出の `PartialEq`・`Ord` は可変長の複製と比較を数えないので使わない。
/// 比較は `key_cmp` が byte と要素ごとに数える。
#[derive(Clone, Debug)]
enum Key {
    Integer(i128),
    Character(char),
    Decimal { coefficient: i128, scale: u32 },
    Boolean(bool),
    Unit,
    String(Arc<str>),
    Bytes(Arc<[u8]>),
    List(Vec<Key>),
    Map(Vec<(Key, Key)>),
    Set(Vec<Key>),
    Data(ConName, Vec<Key>),
}

/// 鍵の種類の順序。導出の `Ord` の構成子の順と同じにする。
fn key_rank(key: &Key) -> u8 {
    match key {
        Key::Integer(_) => 0,
        Key::Character(_) => 1,
        Key::Decimal { .. } => 2,
        Key::Boolean(_) => 3,
        Key::Unit => 4,
        Key::String(_) => 5,
        Key::Bytes(_) => 6,
        Key::List(_) => 7,
        Key::Map(_) => 8,
        Key::Set(_) => 9,
        Key::Data(_, _) => 10,
    }
}

/// 鍵の構築の待ち。位置の並びは一組ずつ進め、子の鍵を明示の積み重ねで組む。
enum KeyTask<'a> {
    /// 一つの項を訪ねる。
    Visit(&'a Term),
    /// 位置の並び。`next` の位置から一つずつ進める。
    Slots {
        /// 位置の並び。
        items: &'a [Option<Term>],
        /// 次に訪ねる位置。
        next: usize,
        /// 並びの使い方。
        kind: SlotKind<'a>,
    },
    /// 位置が欠けている。
    Missing,
    /// 子の鍵を集めて親の鍵を組む。
    Collect {
        /// 集める子の数。
        count: usize,
        /// 並びの使い方。
        kind: SlotKind<'a>,
    },
    /// 対応の値の並びを読み終えた。次に鍵の並びを読む。
    MapKeys { keys: &'a [Option<Term>] },
    /// 対応の鍵の並びを読み終えた。対応の鍵を組む。
    MapCollect { values: Vec<Key> },
}

/// 位置の並びの使い方。
#[derive(Clone, Copy)]
enum SlotKind<'a> {
    /// 列。
    List,
    /// 集合。
    Set,
    /// データの欄。
    Data(&'a ConName),
    /// 対応の値の並び。
    MapValues,
}

/// 閉じた値の項を鍵の符号化にする。符号化を持たない形は `None`。
///
/// 節を一つ訪ねるごとに `Operation::Node` を、位置を一つ訪ねるごとに
/// `Operation::Element` を、文字列とバイト列の byte ごとに `Operation::ReadByte`
/// を、その仕事の直前に数える。入れ子は明示の積み重ねで辿り、Rust のスタックを
/// 値の深さだけ使わない。
fn key_of_term<S: ActionSink>(
    term: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<Key>, ProofStop> {
    let mut tasks: Vec<KeyTask<'_>> = vec![KeyTask::Visit(term)];
    let mut results: Vec<Option<Key>> = Vec::new();
    let mut groups: Vec<Option<Vec<Key>>> = Vec::new();
    while let Some(task) = tasks.pop() {
        match task {
            KeyTask::Visit(term) => {
                meter.work(phase, Operation::Node)?;
                match term {
                    Term::Integer(value) => results.push(Some(Key::Integer(*value))),
                    Term::Character(value) => results.push(Some(Key::Character(*value))),
                    Term::Boolean(value) => results.push(Some(Key::Boolean(*value))),
                    Term::Unit => results.push(Some(Key::Unit)),
                    Term::Decimal { coefficient, scale } => {
                        let (coefficient, scale) =
                            normalize_decimal(*coefficient, *scale, phase, meter)?;
                        results.push(Some(Key::Decimal { coefficient, scale }));
                    }
                    Term::String(text) => {
                        count_bytes(text.len(), phase, meter)?;
                        results.push(Some(Key::String(Arc::clone(text))));
                    }
                    Term::BytesValue(bytes) => {
                        count_bytes(bytes.len(), phase, meter)?;
                        results.push(Some(Key::Bytes(Arc::clone(bytes))));
                    }
                    Term::ListValue(items) => tasks.push(KeyTask::Slots {
                        items,
                        next: 0,
                        kind: SlotKind::List,
                    }),
                    Term::SetValue(items) => tasks.push(KeyTask::Slots {
                        items,
                        next: 0,
                        kind: SlotKind::Set,
                    }),
                    Term::MapValue { keys, values } => {
                        tasks.push(KeyTask::MapKeys { keys });
                        tasks.push(KeyTask::Slots {
                            items: values,
                            next: 0,
                            kind: SlotKind::MapValues,
                        });
                    }
                    Term::DataValue {
                        constructor,
                        fields,
                    } => tasks.push(KeyTask::Slots {
                        items: fields,
                        next: 0,
                        kind: SlotKind::Data(constructor),
                    }),
                    Term::Float64(_)
                    | Term::Float32(_)
                    | Term::TargetValue(_)
                    | Term::Var(_)
                    | Term::Field(_, _)
                    | Term::Measure(_, _)
                    | Term::Add(_, _)
                    | Term::Neg(_)
                    | Term::Scale(_, _)
                    | Term::App { .. } => results.push(None),
                }
            }
            KeyTask::Slots { items, next, kind } => {
                if let Some(slot) = items.get(next) {
                    meter.work(phase, Operation::Element)?;
                    tasks.push(KeyTask::Slots {
                        items,
                        next: next.saturating_add(1),
                        kind,
                    });
                    match slot {
                        Some(term) => tasks.push(KeyTask::Visit(term)),
                        None => tasks.push(KeyTask::Missing),
                    }
                } else {
                    tasks.push(KeyTask::Collect {
                        count: items.len(),
                        kind,
                    });
                }
            }
            KeyTask::Missing => results.push(None),
            KeyTask::Collect { count, kind } => {
                let mut built: Vec<Key> = Vec::new();
                let mut missing = false;
                for _ in 0..count {
                    match results.pop() {
                        Some(Some(key)) => built.push(key),
                        Some(None) => missing = true,
                        None => return Err(ProofStop::Malformed),
                    }
                }
                built.reverse();
                match kind {
                    SlotKind::List if missing => results.push(None),
                    SlotKind::List => results.push(Some(Key::List(built))),
                    SlotKind::Set if missing => results.push(None),
                    SlotKind::Set => {
                        results.push(Some(Key::Set(canonical_set(built, phase, meter)?)))
                    }
                    SlotKind::Data(_) if missing => results.push(None),
                    SlotKind::Data(constructor) => {
                        let constructor = copy_constructor(constructor, phase, meter)?;
                        results.push(Some(Key::Data(constructor, built)));
                    }
                    SlotKind::MapValues => {
                        groups.push(if missing { None } else { Some(built) });
                    }
                }
            }
            KeyTask::MapKeys { keys } => match groups.pop() {
                Some(Some(values)) => {
                    tasks.push(KeyTask::MapCollect { values });
                    tasks.push(KeyTask::Slots {
                        items: keys,
                        next: 0,
                        kind: SlotKind::MapValues,
                    });
                }
                Some(None) => results.push(None),
                None => return Err(ProofStop::Malformed),
            },
            KeyTask::MapCollect { values } => match groups.pop() {
                Some(Some(keys)) if keys.len() == values.len() => {
                    let entries = canonical_map(keys, values, phase, meter)?;
                    results.push(Some(Key::Map(entries)));
                }
                _ => results.push(None),
            },
        }
    }
    results.pop().ok_or(ProofStop::Malformed)
}

/// 字面の byte の読取りを数える。
fn count_bytes<S: ActionSink>(
    length: usize,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let count = u64::try_from(length).map_err(|_| ProofStop::Malformed)?;
    meter.work_many(phase, Operation::ReadByte, count)
}

/// 集合の鍵を重複なく昇順に並べる。比較の回数を数える。
fn canonical_set<S: ActionSink>(
    keys: Vec<Key>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Key>, ProofStop> {
    let mut unique: Vec<Key> = Vec::new();
    for key in keys {
        insert_unique(&mut unique, key, phase, meter)?;
    }
    sort_keys(&mut unique, phase, meter)?;
    Ok(unique)
}

/// 対応の鍵を重複なく昇順に並べる。同じ鍵の後の値が前の値を置き換える。
fn canonical_map<S: ActionSink>(
    keys: Vec<Key>,
    values: Vec<Key>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<(Key, Key)>, ProofStop> {
    let mut unique: Vec<(Key, Key)> = Vec::new();
    for (key, value) in keys.into_iter().zip(values) {
        let mut remaining = Some(value);
        let mut found = false;
        for entry in &mut unique {
            if key_eq(&entry.0, &key, phase, meter)? {
                entry.1 = remaining.take().ok_or(ProofStop::Malformed)?;
                found = true;
                break;
            }
        }
        if !found {
            let value = remaining.take().ok_or(ProofStop::Malformed)?;
            unique.push((key, value));
        }
    }
    sort_pairs(&mut unique, phase, meter)?;
    Ok(unique)
}

/// 同じ鍵を一度だけ残す。
fn insert_unique<S: ActionSink>(
    unique: &mut Vec<Key>,
    key: Key,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    for existing in unique.iter() {
        if key_eq(existing, &key, phase, meter)? {
            return Ok(());
        }
    }
    unique.push(key);
    Ok(())
}

/// 鍵を昇順に並べる。挿入の比較を一つずつ数える。
fn sort_keys<S: ActionSink>(
    keys: &mut [Key],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let length = keys.len();
    for index in 1..length {
        let mut current = index;
        while current > 0 {
            let previous = current.checked_sub(1).ok_or(ProofStop::Malformed)?;
            let ordering = match (keys.get(previous), keys.get(current)) {
                (Some(left), Some(right)) => key_cmp(left, right, phase, meter)?,
                _ => return Err(ProofStop::Malformed),
            };
            if ordering != Ordering::Greater {
                break;
            }
            keys.swap(previous, current);
            current = previous;
        }
    }
    Ok(())
}

/// 対応の鍵を昇順に並べる。
fn sort_pairs<S: ActionSink>(
    entries: &mut [(Key, Key)],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let length = entries.len();
    for index in 1..length {
        let mut current = index;
        while current > 0 {
            let previous = current.checked_sub(1).ok_or(ProofStop::Malformed)?;
            let ordering = match (entries.get(previous), entries.get(current)) {
                (Some(left), Some(right)) => key_cmp(&left.0, &right.0, phase, meter)?,
                _ => return Err(ProofStop::Malformed),
            };
            if ordering != Ordering::Greater {
                break;
            }
            entries.swap(previous, current);
            current = previous;
        }
    }
    Ok(())
}

/// 二つの鍵が構造で等しいか。比較の仕事は `key_cmp` が数える。
fn key_eq<S: ActionSink>(
    left: &Key,
    right: &Key,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    Ok(key_cmp(left, right, phase, meter)? == Ordering::Equal)
}

/// 鍵の比較の待ち。入れ子は明示の積み重ねで辿る。
enum KeyCmpTask<'a> {
    /// 二つの鍵。
    Keys(&'a Key, &'a Key),
    /// 二つの構成子の名前。
    Constructors(&'a ConName, &'a ConName),
    /// 二つの鍵の並び。
    Slots(&'a [Key], &'a [Key]),
    /// 二つの対応の並び。
    Pairs(&'a [(Key, Key)], &'a [(Key, Key)]),
    /// 対応の一組。
    Pair(&'a (Key, Key), &'a (Key, Key)),
}

/// 二つの鍵を全順序で比べる。
///
/// 文字列・バイト列・構成子の字面は長さを先に比べるので、導出の `Ord` の
/// 辞書式の順とは違う。この順序は正規形の並べ替えと等号の判定にだけ使い、
/// 順序そのものは Lean の `sortCodes` と一致させない（等しい鍵が等しいと
/// 比べられることだけを保つ）。
/// 鍵を一つずつ比べるごとに `Operation::Element` を、固定幅の欄の比較ごとに
/// `Operation::CompareWord` を、文字列とバイト列の byte ごとに `Operation::ReadByte`
/// を二回と `Operation::CompareByte` を一回数える。入れ子は明示の積み重ねで辿る。
fn key_cmp<S: ActionSink>(
    left: &Key,
    right: &Key,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Ordering, ProofStop> {
    let mut tasks: Vec<KeyCmpTask<'_>> = vec![KeyCmpTask::Keys(left, right)];
    let mut decided: Option<Ordering> = None;
    while decided.is_none() {
        let Some(task) = tasks.pop() else {
            break;
        };
        match task {
            KeyCmpTask::Keys(left, right) => {
                meter.work(phase, Operation::Element)?;
                meter.work(phase, Operation::CompareWord)?;
                let (left_rank, right_rank) = (key_rank(left), key_rank(right));
                if left_rank != right_rank {
                    decided = Some(left_rank.cmp(&right_rank));
                    continue;
                }
                match (left, right) {
                    (Key::Integer(left), Key::Integer(right)) => {
                        if left != right {
                            decided = Some(left.cmp(right));
                        }
                    }
                    (Key::Character(left), Key::Character(right)) => {
                        if left != right {
                            decided = Some(left.cmp(right));
                        }
                    }
                    (
                        Key::Decimal {
                            coefficient: left,
                            scale: left_scale,
                        },
                        Key::Decimal {
                            coefficient: right,
                            scale: right_scale,
                        },
                    ) => {
                        meter.work(phase, Operation::CompareWord)?;
                        if left != right {
                            decided = Some(left.cmp(right));
                        } else {
                            meter.work(phase, Operation::CompareWord)?;
                            if left_scale != right_scale {
                                decided = Some(left_scale.cmp(right_scale));
                            }
                        }
                    }
                    (Key::Boolean(left), Key::Boolean(right)) => {
                        if left != right {
                            decided = Some(left.cmp(right));
                        }
                    }
                    (Key::Unit, Key::Unit) => {}
                    (Key::String(left), Key::String(right)) => {
                        if let Some(ordering) = compare_text(left, right, phase, meter)? {
                            decided = Some(ordering);
                        }
                    }
                    (Key::Bytes(left), Key::Bytes(right)) => {
                        if let Some(ordering) = compare_bytes(left, right, phase, meter)? {
                            decided = Some(ordering);
                        }
                    }
                    (Key::List(left), Key::List(right)) | (Key::Set(left), Key::Set(right)) => {
                        tasks.push(KeyCmpTask::Slots(left, right));
                    }
                    (Key::Map(left), Key::Map(right)) => {
                        tasks.push(KeyCmpTask::Pairs(left, right));
                    }
                    (Key::Data(left_name, left_fields), Key::Data(right_name, right_fields)) => {
                        tasks.push(KeyCmpTask::Slots(left_fields, right_fields));
                        tasks.push(KeyCmpTask::Constructors(left_name, right_name));
                    }
                    // 同じ種類の腕だけを上の振り分けで選ぶ。
                    _ => return Err(ProofStop::Malformed),
                }
            }
            KeyCmpTask::Constructors(left, right) => {
                match compare_constructors(left, right, phase, meter)? {
                    // 名前が等しければ、data の欄の比較へ進む。
                    None | Some(Ordering::Equal) => {}
                    Some(ordering) => decided = Some(ordering),
                }
            }
            KeyCmpTask::Slots(left, right) => match (left.split_first(), right.split_first()) {
                (Some((left, left_rest)), Some((right, right_rest))) => {
                    tasks.push(KeyCmpTask::Slots(left_rest, right_rest));
                    tasks.push(KeyCmpTask::Keys(left, right));
                }
                (None, None) => {}
                (None, Some(_)) => decided = Some(Ordering::Less),
                (Some(_), None) => decided = Some(Ordering::Greater),
            },
            KeyCmpTask::Pairs(left, right) => match (left.split_first(), right.split_first()) {
                (Some((left, left_rest)), Some((right, right_rest))) => {
                    tasks.push(KeyCmpTask::Pairs(left_rest, right_rest));
                    tasks.push(KeyCmpTask::Pair(left, right));
                }
                (None, None) => {}
                (None, Some(_)) => decided = Some(Ordering::Less),
                (Some(_), None) => decided = Some(Ordering::Greater),
            },
            KeyCmpTask::Pair(left, right) => {
                tasks.push(KeyCmpTask::Keys(&left.1, &right.1));
                tasks.push(KeyCmpTask::Keys(&left.0, &right.0));
            }
        }
    }
    Ok(decided.unwrap_or(Ordering::Equal))
}

/// 二つの文字列を byte の順で比べる。長さは O(1) で読み、違えば byte を読まない。
fn compare_text<S: ActionSink>(
    left: &str,
    right: &str,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<Ordering>, ProofStop> {
    compare_byte_slices(left.as_bytes(), right.as_bytes(), phase, meter)
}

/// 二つの byte 列を比べる。比べた byte ごとに読取りと比較を数える。
fn compare_bytes<S: ActionSink>(
    left: &[u8],
    right: &[u8],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<Ordering>, ProofStop> {
    compare_byte_slices(left, right, phase, meter)
}

/// 二つの byte 列を比べ、異なる最初の byte で順序を決める。全て等しければ `None`。
///
/// 長さは O(1) で読み、違えば byte を読まずに順序を決める（`proof::term` の
/// 比較と同じ）。比べる byte ごとに `ReadByte` を二回と `CompareByte` を一回数える。
fn compare_byte_slices<S: ActionSink>(
    left: &[u8],
    right: &[u8],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<Ordering>, ProofStop> {
    if left.len() != right.len() {
        return Ok(Some(left.len().cmp(&right.len())));
    }
    for (left, right) in left.iter().zip(right.iter()) {
        meter.work(phase, Operation::ReadByte)?;
        meter.work(phase, Operation::ReadByte)?;
        meter.work(phase, Operation::CompareByte)?;
        if left != right {
            return Ok(Some(left.cmp(right)));
        }
    }
    Ok(None)
}

/// 二つの構成子の名前を比べる。
///
/// 宣言された名前どうしは束縛の番号を `Operation::CompareWord` で比べ、字面を持つ
/// 名前どうしは byte ごとに比べる（長さを先に比べるので、辞書式の順とは違う）。
/// 内部の形が違えば宣言された名前が先である。
fn compare_constructors<S: ActionSink>(
    left: &ConName,
    right: &ConName,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<Ordering>, ProofStop> {
    match (left.binding(), right.binding()) {
        (Some(left), Some(right)) => {
            meter.work(phase, Operation::CompareWord)?;
            Ok(Some(left.cmp(&right)))
        }
        (Some(_), None) => Ok(Some(Ordering::Less)),
        (None, Some(_)) => Ok(Some(Ordering::Greater)),
        (None, None) => {
            let left = left.text();
            let right = right.text();
            compare_text(&left, &right, phase, meter)
        }
    }
}

/// 二つの構成子の名前が等しいか。比較の仕事は `compare_constructors` が数える。
pub(crate) fn constructors_equal<S: ActionSink>(
    left: &ConName,
    right: &ConName,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    Ok(matches!(
        compare_constructors(left, right, phase, meter)?,
        None | Some(Ordering::Equal)
    ))
}

/// Decimal の係数と scale を、10 で割れるだけ割って正規形にする
/// （Lean の `Observation.decimalNormal`）。
///
/// 割り算と剰余を一つ行うごとに `Operation::Divide` を数える。
fn normalize_decimal<S: ActionSink>(
    coefficient: i128,
    scale: u32,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<(i128, u32), ProofStop> {
    let mut coefficient = coefficient;
    let mut scale = scale;
    while scale != 0 {
        meter.work(phase, Operation::Divide)?;
        let remainder = coefficient.checked_rem(10).ok_or(ProofStop::Malformed)?;
        if remainder != 0 {
            break;
        }
        meter.work(phase, Operation::Divide)?;
        coefficient = coefficient.checked_div(10).ok_or(ProofStop::Malformed)?;
        scale = scale.checked_sub(1).ok_or(ProofStop::Malformed)?;
    }
    Ok((coefficient, scale))
}

/// 強い Kleene の連言（Lean の `Pred.evalWith` の `.and`）。
fn kleene_and(left: Option<bool>, right: Option<bool>) -> Option<bool> {
    if matches!(left, Some(false)) || matches!(right, Some(false)) {
        Some(false)
    } else if matches!(left, Some(true)) && matches!(right, Some(true)) {
        Some(true)
    } else {
        None
    }
}

/// 強い Kleene の選言（Lean の `Pred.evalWith` の `.or`）。
fn kleene_or(left: Option<bool>, right: Option<bool>) -> Option<bool> {
    if matches!(left, Some(true)) || matches!(right, Some(true)) {
        Some(true)
    } else if matches!(left, Some(false)) && matches!(right, Some(false)) {
        Some(false)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;

    /// このモジュールの試験が渡す段。
    const SEARCH: Phase = Phase::Search;
    use crate::proof::steps::{ActionLog, NoRecord, with_meter};

    /// 十分な上限で述語を閉じた評価にかける。Lean の `Pred.evalClosed` に当たる。
    fn run_closed(pred: &Pred) -> Option<bool> {
        with_meter(u64::MAX, NoRecord, |meter| {
            eval_pred_with(pred, &[], SEARCH, meter)
        })
        .0
        .unwrap()
    }

    /// 十分な上限で述語を `evalWith` にかける（閉性と sort の関門を通さない）。
    fn run_eval(pred: &Pred) -> Option<bool> {
        with_meter(u64::MAX, NoRecord, |meter| {
            eval_pred_in(pred, None, false, SEARCH, meter)
        })
        .0
        .unwrap()
    }

    /// 十分な上限で項を観測する。
    fn run_term(term: &Term) -> Option<ClosedValue> {
        with_meter(u64::MAX, NoRecord, |meter| eval_term(term, SEARCH, meter))
            .0
            .unwrap()
    }

    /// 整数の観測の値を `i128` で読む。
    fn integer_value(value: Option<ClosedValue>) -> Option<i128> {
        let Some(ClosedValue::Integer(value)) = value else {
            return None;
        };
        with_meter(u64::MAX, NoRecord, |meter| value.to_i128(SEARCH, meter))
            .0
            .unwrap()
    }

    fn integer(value: i128) -> Term {
        Term::Integer(value)
    }

    fn character(value: char) -> Term {
        Term::Character(value)
    }

    fn decimal(coefficient: i128, scale: u32) -> Term {
        Term::Decimal { coefficient, scale }
    }

    fn text(value: &str) -> Term {
        Term::String(Arc::from(value))
    }

    fn data(name: &str, fields: Vec<Option<Term>>) -> Term {
        Term::DataValue {
            constructor: ConName::from_text(name),
            fields,
        }
    }

    /// 範囲の表の行に置く、検査済みの閉じたパスの範囲。
    fn path_range(text: &str) -> scope::Range {
        match scope::PathPattern::parse(text) {
            Ok(pattern) => scope::Range::Path(pattern),
            Err(_) => panic!("path range {text:?}"),
        }
    }

    fn host_range(pattern: &str) -> scope::Range {
        match scope::HostPattern::parse(pattern) {
            Ok(parsed) => scope::Range::Host(parsed),
            Err(_) => panic!("host range {pattern:?}"),
        }
    }

    fn compare(sort: Sort, op: Comparison, left: Term, right: Term) -> Pred {
        Pred::Compare {
            sort,
            op,
            left,
            right,
        }
    }

    /// 比較の表の行。Lean の `Pred.evalClosed` と比べる入口も欄に持つ。
    struct ComparisonRow {
        name: &'static str,
        lean: &'static str,
        pred: Pred,
        expected: Option<bool>,
    }

    /// `R/BuiltinLogicExamples.lean` の `closedComparisons` の 30 行。
    fn closed_comparison_rows() -> Vec<ComparisonRow> {
        let comparisons = [
            Comparison::Eq,
            Comparison::Ne,
            Comparison::Lt,
            Comparison::Le,
            Comparison::Gt,
            Comparison::Ge,
        ];
        let names = ["eq", "ne", "lt", "le", "gt", "ge"];
        let expected = [false, true, true, true, false, false];
        let endpoints = [
            ("character", Sort::Character, character('a'), character('b')),
            ("decimal", Sort::Decimal, decimal(1, 0), decimal(20, 1)),
            (
                "float64",
                Sort::Float64,
                Term::Float64(4_607_182_418_800_017_408),
                Term::Float64(4_611_686_018_427_387_904),
            ),
            (
                "float32",
                Sort::Float32,
                Term::Float32(1_065_353_216),
                Term::Float32(1_073_741_824),
            ),
        ];
        let mut rows = Vec::new();
        for (kind, sort, left, right) in endpoints {
            for ((op, expected), name) in comparisons.iter().zip(expected.iter()).zip(names.iter())
            {
                let row_name: &'static str = match (kind, *name) {
                    ("character", "eq") => "closed_character_eq",
                    ("character", "ne") => "closed_character_ne",
                    ("character", "lt") => "closed_character_lt",
                    ("character", "le") => "closed_character_le",
                    ("character", "gt") => "closed_character_gt",
                    ("character", _) => "closed_character_ge",
                    ("decimal", "eq") => "closed_decimal_eq",
                    ("decimal", "ne") => "closed_decimal_ne",
                    ("decimal", "lt") => "closed_decimal_lt",
                    ("decimal", "le") => "closed_decimal_le",
                    ("decimal", "gt") => "closed_decimal_gt",
                    ("decimal", _) => "closed_decimal_ge",
                    ("float64", "eq") => "closed_float64_eq",
                    ("float64", "ne") => "closed_float64_ne",
                    ("float64", "lt") => "closed_float64_lt",
                    ("float64", "le") => "closed_float64_le",
                    ("float64", "gt") => "closed_float64_gt",
                    ("float64", _) => "closed_float64_ge",
                    ("float32", "eq") => "closed_float32_eq",
                    ("float32", "ne") => "closed_float32_ne",
                    ("float32", "lt") => "closed_float32_lt",
                    ("float32", "le") => "closed_float32_le",
                    ("float32", "gt") => "closed_float32_gt",
                    _ => "closed_float32_ge",
                };
                rows.push(ComparisonRow {
                    name: row_name,
                    lean: "BuiltinLogicExamples.closedComparisons / Pred.evalClosed",
                    pred: compare(sort.clone(), op.clone(), left.clone(), right.clone()),
                    expected: Some(*expected),
                });
            }
        }
        rows
    }

    /// `R/BuiltinLogicExamples.lean` の `closedComparisons` の残り 6 行。
    fn closed_non_numeric_rows() -> Vec<ComparisonRow> {
        vec![
            ComparisonRow {
                name: "closed_boolean_eq",
                lean: "BuiltinLogicExamples.closedComparisons / Pred.evalClosed",
                pred: compare(
                    Sort::Boolean,
                    Comparison::Eq,
                    Term::Boolean(false),
                    Term::Boolean(true),
                ),
                expected: Some(false),
            },
            ComparisonRow {
                name: "closed_boolean_ne",
                lean: "BuiltinLogicExamples.closedComparisons / Pred.evalClosed",
                pred: compare(
                    Sort::Boolean,
                    Comparison::Ne,
                    Term::Boolean(false),
                    Term::Boolean(true),
                ),
                expected: Some(true),
            },
            ComparisonRow {
                name: "closed_string_eq",
                lean: "BuiltinLogicExamples.closedComparisons / Pred.evalClosed",
                pred: compare(Sort::String, Comparison::Eq, text("a"), text("b")),
                expected: Some(false),
            },
            ComparisonRow {
                name: "closed_string_ne",
                lean: "BuiltinLogicExamples.closedComparisons / Pred.evalClosed",
                pred: compare(Sort::String, Comparison::Ne, text("a"), text("b")),
                expected: Some(true),
            },
            ComparisonRow {
                name: "closed_unit_eq",
                lean: "BuiltinLogicExamples.closedComparisons / Pred.evalClosed",
                pred: compare(Sort::Unit, Comparison::Eq, Term::Unit, Term::Unit),
                expected: Some(true),
            },
            ComparisonRow {
                name: "closed_unit_ne",
                lean: "BuiltinLogicExamples.closedComparisons / Pred.evalClosed",
                pred: compare(Sort::Unit, Comparison::Ne, Term::Unit, Term::Unit),
                expected: Some(false),
            },
        ]
    }

    /// `R/BuiltinLogicExamples.lean` の `closedComparisonBoundaries` の 48 行。
    fn comparison_boundary_rows() -> Vec<ComparisonRow> {
        let equal_expected = [true, false, false, true, false, true];
        let reverse_expected = [false, true, false, false, true, true];
        let comparisons = [
            Comparison::Eq,
            Comparison::Ne,
            Comparison::Lt,
            Comparison::Le,
            Comparison::Gt,
            Comparison::Ge,
        ];
        let endpoints = [
            (Sort::Character, character('a'), character('b')),
            (Sort::Decimal, decimal(1, 0), decimal(20, 1)),
            (
                Sort::Float64,
                Term::Float64(4_607_182_418_800_017_408),
                Term::Float64(4_611_686_018_427_387_904),
            ),
            (
                Sort::Float32,
                Term::Float32(1_065_353_216),
                Term::Float32(1_073_741_824),
            ),
        ];
        let mut rows = Vec::new();
        for (sort, left, right) in endpoints {
            for (op, expected) in comparisons.iter().zip(equal_expected.iter()) {
                rows.push(ComparisonRow {
                    name: "closed_boundary_equal",
                    lean: "BuiltinLogicExamples.closedComparisonBoundaries / Pred.evalClosed",
                    pred: compare(sort.clone(), op.clone(), left.clone(), left.clone()),
                    expected: Some(*expected),
                });
            }
            for (op, expected) in comparisons.iter().zip(reverse_expected.iter()) {
                rows.push(ComparisonRow {
                    name: "closed_boundary_reverse",
                    lean: "BuiltinLogicExamples.closedComparisonBoundaries / Pred.evalClosed",
                    pred: compare(sort.clone(), op.clone(), right.clone(), left.clone()),
                    expected: Some(*expected),
                });
            }
        }
        rows
    }

    // 関門: Lean の `Pred.evalClosed` と同じ比較の結果を返す。入口は `Pred.evalClosed`
    // であり、証明書の検査器（`Certificate.check`・`CertificateKernel.check`）は通さない。
    #[test]
    fn observations_match_lean_examples() {
        let mut rows = closed_comparison_rows();
        rows.extend(closed_non_numeric_rows());
        rows.extend(comparison_boundary_rows());
        // NaN は自分自身と等しくなく、符号の異なる 0 は等しい。ビット列の等号と
        // 混同しないよう、Lean の `BuiltinLogicExamples.lean` と同じ例を照合する
        // （設計書 01-12「Standard contracts and numeric normal responses」）。
        rows.push(ComparisonRow {
            name: "closed_float64_nan_eq_self",
            lean: "BuiltinLogicExamples.lean 116 行目 / Pred.evalClosed",
            pred: compare(
                Sort::Float64,
                Comparison::Eq,
                Term::Float64(9_221_120_237_041_090_560),
                Term::Float64(9_221_120_237_041_090_560),
            ),
            expected: Some(false),
        });
        rows.push(ComparisonRow {
            name: "closed_float64_positive_zero_eq_negative_zero",
            lean: "BuiltinLogicExamples.lean 117 行目 / Pred.evalClosed",
            pred: compare(
                Sort::Float64,
                Comparison::Eq,
                Term::Float64(0),
                Term::Float64(9_223_372_036_854_775_808),
            ),
            expected: Some(true),
        });
        // `ProofReplayExamples.lean` の decimal の行。
        rows.push(ComparisonRow {
            name: "closed_decimal_replay_example",
            lean: "ProofReplayExamples.rows の decimal / Pred.evalClosed",
            pred: compare(
                Sort::Decimal,
                Comparison::Gt,
                decimal(79_228_162_514_264_337_593_543_950_335, 0),
                decimal(79_228_162_514_264_337_593_543_950_335, 28),
            ),
            expected: Some(true),
        });

        assert_eq!(rows.len(), 30 + 48 + 3);
        for row in rows {
            let actual = run_closed(&row.pred);
            assert_eq!(actual, row.expected, "row {} ({})", row.name, row.lean);
        }

        same_closed_observation_exact_boundaries();
    }

    /// 閉じた観測の照合の境界。Lean の `BuiltinLogicExamples.lean` の `sameClosedObservation` と
    /// `candidates .dataEqClosed` の例と同じ項で真偽を固定する（構成子は `Box.Make`、
    /// 射影は `Box.Make` の位置 0 の整数の欄）。
    fn same_closed_observation_exact_boundaries() {
        let box_make = || ConName::declared(BindingId(3));
        let box_int = |result: Sort| FieldRef {
            owner: BindingId(0),
            constructor: BindingId(3),
            position: 0,
            result,
        };
        let data = |fields: Vec<Option<Term>>| Term::DataValue {
            constructor: box_make(),
            fields,
        };
        // 観測が失敗する項（整数でない加算）。全域のモデルは既定値で読む。
        let failing_add = || Term::Add(Box::new(Term::String("x".into())), Box::new(integer(1)));
        // 位置 0 は読めるが、位置 1 の項の観測が失敗する受け手。
        let unread_failing = || data(vec![Some(integer(1)), Some(failing_add())]);
        let same = |left: &Term, right: &Term| {
            with_meter(u64::MAX, NoRecord, |meter| {
                same_closed_observation(left, right, SEARCH, meter)
            })
            .0
            .unwrap()
        };

        // 射影で読まない欄の失敗: 部分の観測は成功するが、照合は受けない。
        let projected = Term::Field(box_int(Sort::Integer), Box::new(unread_failing()));
        assert_eq!(
            integer_value(run_term(&projected)),
            Some(1),
            "row exact_unread_slot_observe（Lean: Term.observe）"
        );
        assert!(
            !same(&projected, &integer(1)),
            "row exact_unread_slot（Lean: sameClosedObservation）"
        );
        // `listLength` の引数の中の欄の失敗。
        let length = Term::Measure(
            Measure::ListLength,
            Box::new(Term::ListValue(vec![Some(failing_add())])),
        );
        assert_eq!(
            integer_value(run_term(&length)),
            Some(1),
            "row exact_list_length_observe（Lean: Term.observe）"
        );
        assert!(
            !same(&length, &integer(1)),
            "row exact_list_length（Lean: sameClosedObservation）"
        );
        // 入れ子の構成子の深い欄の失敗。
        assert!(
            !same(
                &data(vec![Some(unread_failing())]),
                &data(vec![Some(data(vec![Some(integer(1)), None]))]),
            ),
            "row exact_nested_data（Lean: sameClosedObservation）"
        );
        // 失敗の仕方が違う二つの集合と、失敗する欄と欠けた欄の組は受けない。
        let mismatch = Term::SetValue(vec![Some(Term::Field(
            box_int(Sort::String),
            Box::new(data(vec![Some(integer(7))])),
        ))]);
        let failing_set = Term::SetValue(vec![Some(failing_add())]);
        let missing = Term::SetValue(vec![None]);
        assert!(
            !same(&mismatch, &failing_set),
            "row exact_two_failures（Lean: sameClosedObservation）"
        );
        assert!(
            !same(&failing_set, &missing),
            "row exact_failure_and_missing（Lean: sameClosedObservation）"
        );
        // 欠けた欄どうしは受ける。
        assert!(
            same(&missing, &missing),
            "row exact_missing_slots（Lean: sameClosedObservation）"
        );
        let partial = Term::ListValue(vec![None, Some(integer(1))]);
        assert!(
            same(&partial, &partial),
            "row exact_missing_and_present（Lean: sameClosedObservation）"
        );
        // 失敗の無い閉じた項は、構文が違っても観測が同じなら受ける。
        assert!(
            same(
                &Term::Field(
                    box_int(Sort::Integer),
                    Box::new(data(vec![Some(integer(1)), None])),
                ),
                &Term::Add(Box::new(integer(0)), Box::new(integer(1))),
            ),
            "row exact_projection_and_sum（Lean: sameClosedObservation）"
        );

        // 深い見方（`dataSeeG`）は、列の欄の観測が失敗する項を全域の解釈で読む。
        // `Box.Make([x + 1])`（`x` は文字列）は `Box.Make([1])` と同じに見え、
        // `Box.Make([欠けた欄])` とは違って見える（Lean: candidates .dataEqClosed）。
        let seen = |term: &Term| {
            with_meter(u64::MAX, NoRecord, |meter| {
                data_see_in(term, None, SEARCH, meter)
            })
            .0
            .unwrap()
        };
        let failing_list = data(vec![Some(Term::ListValue(vec![Some(failing_add())]))]);
        let one_list = data(vec![Some(Term::ListValue(vec![Some(integer(1))]))]);
        let missing_list = data(vec![Some(Term::ListValue(vec![None]))]);
        assert_eq!(
            seen(&failing_list),
            seen(&one_list),
            "row data_see_failing_list_slot（Lean: dataSeeG）"
        );
        assert_ne!(
            seen(&failing_list),
            seen(&missing_list),
            "row data_see_failing_list_slot_missing（Lean: dataSeeG）"
        );
    }

    // 関門: Float の比較がビット列を読み、NaN と符号の違う 0 を Lean の
    // `ieeeCompare` と同じに扱う。入口は `Pred.evalClosed`。
    #[test]
    fn float_comparison_reads_bits() {
        let nan64 = 9_221_120_237_041_090_560;
        let nan64_payload = 9_221_120_237_041_090_561;
        let negative_zero64 = 9_223_372_036_854_775_808;
        let positive_zero64 = 0;
        let nan32 = 2_143_289_344;
        let nan32_payload = 2_143_289_345;
        let negative_zero32 = 2_147_483_648;
        let positive_zero32 = 0;

        let rows = [
            (
                "f64_eq_same_bits",
                compare(
                    Sort::Float64,
                    Comparison::Eq,
                    Term::Float64(4_607_182_418_800_017_408),
                    Term::Float64(4_607_182_418_800_017_408),
                ),
                Some(true),
            ),
            (
                "f64_eq_zero_signs",
                compare(
                    Sort::Float64,
                    Comparison::Eq,
                    Term::Float64(positive_zero64),
                    Term::Float64(negative_zero64),
                ),
                Some(true),
            ),
            (
                "f64_lt_zero_signs",
                compare(
                    Sort::Float64,
                    Comparison::Lt,
                    Term::Float64(negative_zero64),
                    Term::Float64(positive_zero64),
                ),
                Some(false),
            ),
            (
                "f64_eq_nan_payloads",
                compare(
                    Sort::Float64,
                    Comparison::Eq,
                    Term::Float64(nan64),
                    Term::Float64(nan64_payload),
                ),
                Some(false),
            ),
            (
                "f64_ne_nan_payloads",
                compare(
                    Sort::Float64,
                    Comparison::Ne,
                    Term::Float64(nan64),
                    Term::Float64(nan64_payload),
                ),
                Some(true),
            ),
            (
                "f64_le_nan",
                compare(
                    Sort::Float64,
                    Comparison::Le,
                    Term::Float64(nan64),
                    Term::Float64(nan64),
                ),
                Some(false),
            ),
            (
                "f64_ge_nan",
                compare(
                    Sort::Float64,
                    Comparison::Ge,
                    Term::Float64(nan64),
                    Term::Float64(nan64),
                ),
                Some(false),
            ),
            (
                "f32_eq_zero_signs",
                compare(
                    Sort::Float32,
                    Comparison::Eq,
                    Term::Float32(positive_zero32),
                    Term::Float32(negative_zero32),
                ),
                Some(true),
            ),
            (
                "f32_lt_zero_signs",
                compare(
                    Sort::Float32,
                    Comparison::Lt,
                    Term::Float32(negative_zero32),
                    Term::Float32(positive_zero32),
                ),
                Some(false),
            ),
            (
                "f32_eq_nan_payloads",
                compare(
                    Sort::Float32,
                    Comparison::Eq,
                    Term::Float32(nan32),
                    Term::Float32(nan32_payload),
                ),
                Some(false),
            ),
            (
                "f32_ne_nan_payloads",
                compare(
                    Sort::Float32,
                    Comparison::Ne,
                    Term::Float32(nan32),
                    Term::Float32(nan32_payload),
                ),
                Some(true),
            ),
            (
                "f32_le_nan",
                compare(
                    Sort::Float32,
                    Comparison::Le,
                    Term::Float32(nan32),
                    Term::Float32(nan32),
                ),
                Some(false),
            ),
        ];
        for (name, pred, expected) in rows {
            assert_eq!(run_closed(&pred), expected, "row {name}");
        }
    }

    // 関門: 構成子の等号が Lean の字面の比較と同じになる。入口は `Pred.evalClosed`
    // （Lean の `Pred.atomValue` の `.constructorIs` の腕）。`ConName` は正規の
    // `#<n>` だけを宣言された名前として持ち、等号は字面の一致である。
    #[test]
    fn constructor_is_compares_text_like_lean() {
        let rows = [
            (
                "empty_empty",
                data("", Vec::new()),
                "",
                Some(true),
                "ClosedEvaluation.Pred.atomValue の .constructorIs（dataValue \"\" [] と \"\"）",
            ),
            (
                "declared_empty",
                data("#12", Vec::new()),
                "",
                Some(false),
                "ClosedEvaluation.Pred.atomValue の .constructorIs（dataValue \"#12\" [] と \"\"）",
            ),
            (
                "declared_declared",
                data("#12", Vec::new()),
                "#12",
                Some(true),
                "ClosedEvaluation.Pred.atomValue の .constructorIs（dataValue \"#12\" [] と \"#12\"）",
            ),
            (
                "noncanonical_declared",
                data("#012", Vec::new()),
                "#12",
                Some(false),
                "ClosedEvaluation.Pred.atomValue の .constructorIs（字面 \"#012\" と \"#12\" は違う）",
            ),
            (
                "noncanonical_noncanonical",
                data("#012", Vec::new()),
                "#012",
                Some(true),
                "ClosedEvaluation.Pred.atomValue の .constructorIs（字面 \"#012\" どうし）",
            ),
        ];
        for (name, value, constructor, expected, lean) in rows {
            let pred = Pred::ConstructorIs {
                value,
                constructor: ConName::from_text(constructor),
            };
            assert_eq!(run_closed(&pred), expected, "row {name}（Lean: {lean}）");
        }
    }

    // 関門: 強い Kleene の連言・選言・否定が Lean の `Pred.evalWith` と同じになる。
    // 評価できない側を偽や真へ倒さず、偽との連言と真との選言だけで結果を決める。
    // 入口は `Pred.evalWith`。
    #[test]
    fn kleene_and_or_match_lean() {
        let open = compare(
            Sort::Integer,
            Comparison::Eq,
            Term::Var(TermVar::Bound(0)),
            integer(0),
        );
        let operands = [
            ("true", Pred::True, Some(true)),
            ("false", Pred::False, Some(false)),
            ("unknown", open, None),
        ];
        for (left_name, left, left_value) in &operands {
            for (right_name, right, right_value) in &operands {
                let expected_and = if left_value == &Some(false) || right_value == &Some(false) {
                    Some(false)
                } else if left_value == &Some(true) && right_value == &Some(true) {
                    Some(true)
                } else {
                    None
                };
                let expected_or = if left_value == &Some(true) || right_value == &Some(true) {
                    Some(true)
                } else if left_value == &Some(false) && right_value == &Some(false) {
                    Some(false)
                } else {
                    None
                };
                let and = Pred::And(Box::new(left.clone()), Box::new(right.clone()));
                let or = Pred::Or(Box::new(left.clone()), Box::new(right.clone()));
                assert_eq!(
                    run_eval(&and),
                    expected_and,
                    "and {left_name} {right_name}（Lean: ClosedEvaluation.Pred.evalWith の .and）"
                );
                assert_eq!(
                    run_eval(&or),
                    expected_or,
                    "or {left_name} {right_name}（Lean: ClosedEvaluation.Pred.evalWith の .or）"
                );
            }
        }
        for (name, operand, value) in operands {
            let expected = value.map(|value| !value);
            assert_eq!(
                run_eval(&Pred::Not(Box::new(operand))),
                expected,
                "not {name}（Lean: ClosedEvaluation.Pred.evalWith の .not）"
            );
        }
    }

    // 関門: 浮動小数点数の分類が Lean の `ieeeClass` と同じになる。入口は
    // `Pred.evalClosed`（Lean の `Pred.atomValue` の `.floatClass` の腕）。
    // 幅と値の sort が合わない場合は評価不能であり、有限へ倒さない。
    #[test]
    fn float_classes_match_lean() {
        let finite64 = 0x3ff0_0000_0000_0000;
        let positive_infinity64 = 0x7ff0_0000_0000_0000;
        let negative_infinity64 = 0xfff0_0000_0000_0000;
        let nan64 = 0x7ff8_0000_0000_0000;
        let negative_zero64 = 0x8000_0000_0000_0000;
        let finite32 = 0x3f80_0000;
        let positive_infinity32 = 0x7f80_0000;
        let negative_infinity32 = 0xff80_0000;
        let nan32 = 0x7fc0_0000;
        let negative_zero32 = 0x8000_0000;
        let rows = [
            (
                "f64_finite",
                FloatWidth::Binary64,
                FloatClass::Finite,
                Term::Float64(finite64),
                Some(true),
            ),
            (
                "f64_finite_nan",
                FloatWidth::Binary64,
                FloatClass::Finite,
                Term::Float64(nan64),
                Some(false),
            ),
            (
                "f64_nan",
                FloatWidth::Binary64,
                FloatClass::Nan,
                Term::Float64(nan64),
                Some(true),
            ),
            (
                "f64_nan_finite",
                FloatWidth::Binary64,
                FloatClass::Nan,
                Term::Float64(finite64),
                Some(false),
            ),
            (
                "f64_positive_infinity",
                FloatWidth::Binary64,
                FloatClass::PositiveInfinity,
                Term::Float64(positive_infinity64),
                Some(true),
            ),
            (
                "f64_positive_infinity_negative",
                FloatWidth::Binary64,
                FloatClass::PositiveInfinity,
                Term::Float64(negative_infinity64),
                Some(false),
            ),
            (
                "f64_negative_infinity",
                FloatWidth::Binary64,
                FloatClass::NegativeInfinity,
                Term::Float64(negative_infinity64),
                Some(true),
            ),
            (
                "f64_positive_zero",
                FloatWidth::Binary64,
                FloatClass::PositiveZero,
                Term::Float64(0),
                Some(true),
            ),
            (
                "f64_positive_zero_negative",
                FloatWidth::Binary64,
                FloatClass::PositiveZero,
                Term::Float64(negative_zero64),
                Some(false),
            ),
            (
                "f64_negative_zero",
                FloatWidth::Binary64,
                FloatClass::NegativeZero,
                Term::Float64(negative_zero64),
                Some(true),
            ),
            (
                "f32_finite",
                FloatWidth::Binary32,
                FloatClass::Finite,
                Term::Float32(finite32),
                Some(true),
            ),
            (
                "f32_finite_nan",
                FloatWidth::Binary32,
                FloatClass::Finite,
                Term::Float32(nan32),
                Some(false),
            ),
            (
                "f32_nan",
                FloatWidth::Binary32,
                FloatClass::Nan,
                Term::Float32(nan32),
                Some(true),
            ),
            (
                "f32_positive_infinity",
                FloatWidth::Binary32,
                FloatClass::PositiveInfinity,
                Term::Float32(positive_infinity32),
                Some(true),
            ),
            (
                "f32_negative_infinity",
                FloatWidth::Binary32,
                FloatClass::NegativeInfinity,
                Term::Float32(negative_infinity32),
                Some(true),
            ),
            (
                "f32_positive_zero",
                FloatWidth::Binary32,
                FloatClass::PositiveZero,
                Term::Float32(0),
                Some(true),
            ),
            (
                "f32_negative_zero",
                FloatWidth::Binary32,
                FloatClass::NegativeZero,
                Term::Float32(negative_zero32),
                Some(true),
            ),
            (
                "width_mismatch_64_as_32",
                FloatWidth::Binary32,
                FloatClass::Finite,
                Term::Float64(finite64),
                None,
            ),
            (
                "width_mismatch_32_as_64",
                FloatWidth::Binary64,
                FloatClass::Finite,
                Term::Float32(finite32),
                None,
            ),
            (
                "non_float_value",
                FloatWidth::Binary64,
                FloatClass::Finite,
                integer(0),
                None,
            ),
        ];
        for (name, width, class, value, expected) in rows {
            let pred = Pred::FloatClass {
                width,
                class,
                value,
            };
            assert_eq!(
                run_closed(&pred),
                expected,
                "row {name}（Lean: ClosedEvaluation.Pred.atomValue の .floatClass、ieeeClass）"
            );
        }
    }

    // 関門: `closed_true` が Lean の `Pred.closedTrue` と同じく `evalClosed == some true`
    // だけを成功とすること。評価不能と偽をともに拒否し、値の変数が残る述語は
    // `evalWith` が真でも成功にしない。入口は `Pred.closedTrue`。
    #[test]
    fn closed_true_requires_some_true() {
        let open = compare(
            Sort::Integer,
            Comparison::Eq,
            Term::Var(TermVar::Bound(0)),
            integer(0),
        );
        let member = Pred::Member {
            kind: scope::Kind::Path,
            value: text("/a"),
            range: path_range("/a"),
        };
        let rows = [
            ("true", Pred::True, true),
            ("falsity", Pred::False, false),
            ("eq_true", Pred::Eq(integer(1), integer(1)), true),
            ("eq_false", Pred::Eq(integer(1), integer(2)), false),
            (
                "string_eq_true",
                compare(Sort::String, Comparison::Eq, text("a"), text("a")),
                true,
            ),
            (
                "string_eq_false",
                compare(Sort::String, Comparison::Eq, text("a"), text("b")),
                false,
            ),
            ("open_comparison", open.clone(), false),
            (
                "open_or_true",
                Pred::Or(Box::new(open.clone()), Box::new(Pred::True)),
                false,
            ),
            (
                "false_and_open",
                Pred::And(Box::new(Pred::False), Box::new(open)),
                false,
            ),
            ("member_string_path", member, true),
        ];
        for (name, pred, expected) in rows {
            let actual = with_meter(u64::MAX, NoRecord, |meter| {
                closed_true(&pred, SEARCH, meter)
            })
            .0
            .unwrap();
            assert_eq!(
                actual, expected,
                "row {name}（Lean: ClosedEvaluation.Pred.closedTrue）"
            );
        }
        // `evalWith` が真でも、閉性の検査を通らない述語を成功にしない。
        let open_or_true = Pred::Or(
            Box::new(compare(
                Sort::Integer,
                Comparison::Eq,
                Term::Var(TermVar::Bound(0)),
                integer(0),
            )),
            Box::new(Pred::True),
        );
        assert_eq!(run_eval(&open_or_true), Some(true));
        // 公開の `eval_pred` は `evalWith` の生の評価ではなく `evalClosed` である。
        assert_eq!(
            with_meter(u64::MAX, NoRecord, |meter| {
                eval_pred(&open_or_true, SEARCH, meter)
            })
            .0
            .unwrap(),
            None,
            "eval_pred は閉じていない述語を評価しない"
        );
        assert!(
            !with_meter(u64::MAX, NoRecord, |meter| {
                closed_true(&open_or_true, SEARCH, meter)
            })
            .0
            .unwrap(),
            "値の変数が残る述語は closedTrue の成功にしない"
        );
    }

    // 関門: `dataEq` は代入の有無によらず閉じた評価で決めない（Lean の
    // `Pred.atomReady` が `dataEq` で偽）。空の代入で評価する `closed_true` も
    // 決めず、大きな整数の欄を持つ異なる値も既定値に潰して等しくしない。
    #[test]
    fn data_eq_is_never_closed_evaluable() {
        let red = data("Red", vec![]);
        let blue = data("Blue", vec![]);
        let rows = [
            (
                "same_closed",
                Pred::ObsEq(Sort::Data, red.clone(), red.clone()),
            ),
            ("different_closed", Pred::ObsEq(Sort::Data, red, blue)),
            (
                "open_same",
                Pred::ObsEq(
                    Sort::Data,
                    Term::Var(TermVar::Bound(0)),
                    Term::Var(TermVar::Bound(0)),
                ),
            ),
        ];
        for (name, pred) in rows {
            assert_eq!(
                run_closed(&pred),
                None,
                "row {name}: dataEq は閉じた評価で決めない"
            );
            assert!(
                !with_meter(u64::MAX, NoRecord, |meter| closed_true(
                    &pred, SEARCH, meter
                ))
                .0
                .unwrap(),
                "row {name}: closed_true は dataEq を成功にしない"
            );
        }
        // 代入がある評価でも決めない。
        let assignment = [(TermVar::Bound(0), data("Red", vec![]))];
        assert_eq!(
            with_meter(u64::MAX, NoRecord, |meter| {
                eval_pred_with(
                    &Pred::ObsEq(
                        Sort::Data,
                        Term::Var(TermVar::Bound(0)),
                        data("Red", vec![]),
                    ),
                    &assignment,
                    SEARCH,
                    meter,
                )
            })
            .0
            .unwrap(),
            None,
            "代入があっても dataEq は評価で決めない"
        );
        // 大きな整数の欄を持つ異なる値は、深い見方で等しくならない。
        let half: i128 = 85_070_591_730_234_615_865_843_651_857_942_052_864;
        let boxed = |slot: Term| data("Box", vec![Some(slot)]);
        let left = Term::Add(Box::new(integer(half)), Box::new(integer(half)));
        let right = Term::Add(
            Box::new(Term::Add(Box::new(integer(half)), Box::new(integer(half)))),
            Box::new(integer(1)),
        );
        let left_seen = with_meter(u64::MAX, NoRecord, |meter| {
            data_see_in(&boxed(left), None, SEARCH, meter)
        })
        .0
        .unwrap();
        let right_seen = with_meter(u64::MAX, NoRecord, |meter| {
            data_see_in(&boxed(right), None, SEARCH, meter)
        })
        .0
        .unwrap();
        assert_eq!(
            left_seen, None,
            "i128 を超える欄の深い見方は既定値に潰さず評価不能にする"
        );
        assert_eq!(right_seen, None);
    }

    // 関門: 文字列の値からの所属が Lean の `stringMember` と同じになる。入口は
    // `Pred.evalClosed`。閉じた path と host の字面は `types::scope` の公開の解析で
    // 読み、endpoint の字面は URL の解析の入口が無いので評価不能のままにする。
    #[test]
    fn member_string_values_parse_like_lean() {
        let rows = [
            (
                "path_member",
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: text("/a"),
                    range: path_range("/a"),
                },
                Some(true),
                "MembershipInferenceBoundary.concatenation_member_contrast（stringMember .path (.path (.exact [\"a\"])) \"/a\" = true）",
            ),
            (
                "path_not_member",
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: text("/b"),
                    range: path_range("/a"),
                },
                Some(false),
                "MembershipInferenceBoundary.concatenation_member_contrast（stringMember .path (.path (.exact [\"a\"])) \"/b\" = false）",
            ),
            (
                "path_tree_member",
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: text("/a/b"),
                    range: path_range("/a/**"),
                },
                Some(true),
                "TargetText.parseTargetInput の .path の絶対形と PathPattern.tree の所属",
            ),
            (
                "path_relative",
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: text("a/b"),
                    range: path_range("/a/**"),
                },
                Some(false),
                "TargetText.parseTargetInput の .path の相対形（stringMember は .absolute だけを読む）",
            ),
            (
                "host_name_case",
                Pred::Member {
                    kind: scope::Kind::Host,
                    value: text("EXAMPLE.COM"),
                    range: host_range("example.com"),
                },
                Some(true),
                "TargetText.parseTargetInput の .host（parseHost は ASCII を小文字化する）",
            ),
            (
                "host_pattern",
                Pred::Member {
                    kind: scope::Kind::Host,
                    value: text("api.example.com"),
                    range: host_range("*.example.com"),
                },
                Some(true),
                "TargetText.parseTargetInput の .host と NamePattern.one の所属",
            ),
            (
                "host_ip",
                Pred::Member {
                    kind: scope::Kind::Host,
                    value: text("192.0.2.1"),
                    range: host_range("192.0.2.0/24"),
                },
                Some(true),
                "TargetText.parseTargetInput の .host（parseIPv4）と IpPattern.cidr の所属",
            ),
            (
                "host_invalid",
                Pred::Member {
                    kind: scope::Kind::Host,
                    value: text("999.1.1.1"),
                    range: host_range("0.0.0.0/0"),
                },
                Some(false),
                "TargetText.parseHost が none を返す字面（stringMember は偽）",
            ),
            (
                "host_range_kind_mismatch",
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: text("/a"),
                    range: host_range("example.com"),
                },
                None,
                "ClosedEvaluation.memberReady の FitsKind（範囲の種類が合わなければ評価不能）",
            ),
            (
                "endpoint_string",
                Pred::Member {
                    kind: scope::Kind::Endpoint,
                    value: text("https://example.com/"),
                    range: scope::Range::Top,
                },
                None,
                "ClosedEvaluation.memberReady（文字列からの所属は path と host だけ）",
            ),
        ];
        for (name, pred, expected, lean) in rows {
            assert_eq!(run_closed(&pred), expected, "row {name}（Lean: {lean}）");
        }
    }

    // 関門: 閉性の走査が位置の並びを一組ずつ進め、位置（None を含む）を数えること。
    // 先頭で早く返る長い列の使用数が位置の数に依らず、None だけの長い列では
    // 位置の数以上になる。入口は `term_is_closed` と、代入の sort を作る
    // `eval_pred_with` の走査。
    #[test]
    fn closed_walk_counts_slots_one_at_a_time() {
        let short: usize = 8;
        let long: usize = if cfg!(feature = "gc-stress") {
            10_000
        } else {
            1_000_000
        };

        // 先頭の位置が変数なら、位置の並びの残りを数えずに偽を返す。
        let early = |count: usize| {
            let mut items = vec![None; count];
            items[0] = Some(Term::Var(TermVar::Bound(0)));
            Term::ListValue(items)
        };
        let (short_result, short_usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            term_is_closed(&early(short), SEARCH, meter)
        });
        let (long_result, long_usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            term_is_closed(&early(long), SEARCH, meter)
        });
        assert_eq!(short_result, Ok(false), "短い列の先頭の変数");
        assert_eq!(long_result, Ok(false), "長い列の先頭の変数");
        assert_eq!(
            short_usage.used, long_usage.used,
            "先頭で返るときの使用数は位置の数に依らない"
        );

        // 中身の無い位置も一つの位置として数える。
        let (short_result, short_usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            term_is_closed(&Term::ListValue(vec![None; short]), SEARCH, meter)
        });
        let (long_result, long_usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            term_is_closed(&Term::ListValue(vec![None; long]), SEARCH, meter)
        });
        assert_eq!(short_result, Ok(true), "短い列は閉じている");
        assert_eq!(long_result, Ok(true), "長い列は閉じている");
        assert!(
            long_usage.used >= u64::try_from(long).unwrap(),
            "None だけの長い列の使用数は位置の数以上（{} 個の位置で {} 操作）",
            long,
            long_usage.used
        );
        assert!(short_usage.used >= u64::try_from(short).unwrap());

        // 代入の sort を作る走査も、位置の並びを一組ずつ進める。変数の像が無い
        // 述語は、残りの位置を数えずに評価不能を返す。
        let early_pred = |count: usize| {
            let mut items = vec![None; count];
            items[0] = Some(Term::Var(TermVar::Bound(0)));
            Pred::Eq(Term::ListValue(items), integer(0))
        };
        let (short_result, short_usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            eval_pred_with(&early_pred(short), &[], SEARCH, meter)
        });
        let (long_result, long_usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            eval_pred_with(&early_pred(long), &[], SEARCH, meter)
        });
        assert_eq!(short_result, Ok(None), "短い述語は評価不能");
        assert_eq!(long_result, Ok(None), "長い述語は評価不能");
        assert_eq!(
            short_usage.used, long_usage.used,
            "代入の像が無いときの使用数は位置の数に依らない"
        );

        let (short_result, short_usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            eval_pred_with(
                &Pred::Eq(Term::ListValue(vec![None; short]), integer(0)),
                &[],
                SEARCH,
                meter,
            )
        });
        let (long_result, long_usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            eval_pred_with(
                &Pred::Eq(Term::ListValue(vec![None; long]), integer(0)),
                &[],
                SEARCH,
                meter,
            )
        });
        assert_eq!(short_result, Ok(None), "短い述語は sort が合わない");
        assert_eq!(long_result, Ok(None), "長い述語は sort が合わない");
        assert!(
            long_usage.used >= u64::try_from(long).unwrap(),
            "None だけの長い列の使用数は位置の数以上（{} 個の位置で {} 操作）",
            long,
            long_usage.used
        );
        assert!(short_usage.used >= u64::try_from(short).unwrap());
    }

    // 関門: 評価できない項を 0・空・真に変えない。閉じた評価の入口は `eval_term`・
    // `eval_pred_with`・`closed_true`・`same_closed_observation` である。
    #[test]
    fn evaluation_failure_is_not_true() {
        let open = Term::Var(TermVar::Bound(0));
        assert_eq!(run_term(&open), None);
        assert_eq!(
            run_term(&Term::Add(Box::new(open.clone()), Box::new(integer(1)))),
            None
        );
        assert_eq!(
            run_term(&Term::Measure(Measure::StringBytes, Box::new(open.clone()))),
            None
        );
        assert_eq!(
            run_term(&Term::Measure(Measure::StringBytes, Box::new(integer(1)))),
            None
        );
        assert_eq!(
            run_term(&Term::Add(Box::new(character('a')), Box::new(integer(1)))),
            None
        );

        let open_compare = compare(Sort::Float64, Comparison::Eq, open.clone(), open.clone());
        assert_eq!(run_eval(&open_compare), None);
        assert_eq!(run_closed(&open_compare), None);
        assert!(
            !with_meter(u64::MAX, NoRecord, |meter| {
                closed_true(&open_compare, SEARCH, meter)
            })
            .0
            .unwrap()
        );

        // 強い Kleene の三値は、真との選言・偽との連言を決める。しかし閉性の検査を
        // 通らない述語を `closed_true` は真にしない（Lean の `evalClosed` の `WF 0`）。
        let open_or_true = Pred::Or(Box::new(open_compare.clone()), Box::new(Pred::True));
        let false_and_open = Pred::And(Box::new(Pred::False), Box::new(open_compare.clone()));
        assert_eq!(run_eval(&open_or_true), Some(true));
        assert_eq!(run_eval(&false_and_open), Some(false));
        assert_eq!(run_closed(&open_or_true), None);
        assert_eq!(run_closed(&false_and_open), None);
        assert!(
            !with_meter(u64::MAX, NoRecord, |meter| {
                closed_true(&open_or_true, SEARCH, meter)
            })
            .0
            .unwrap()
        );

        // sort の合わない比較は `Comparison.Allowed` で評価不能になる。
        assert_eq!(
            run_closed(&compare(
                Sort::Integer,
                Comparison::Eq,
                integer(1),
                integer(1)
            )),
            None
        );
        assert_eq!(
            run_closed(&compare(
                Sort::Float64,
                Comparison::Eq,
                integer(1),
                integer(1)
            )),
            None
        );

        // 開いた項の観測の一致は偽。数値の等号へ読み替えない。
        assert!(
            !with_meter(u64::MAX, NoRecord, |meter| {
                same_closed_observation(&open, &integer(0), SEARCH, meter)
            })
            .0
            .unwrap()
        );
        assert!(
            !with_meter(u64::MAX, NoRecord, |meter| {
                same_closed_observation(
                    &Term::Float64(0),
                    &Term::Float64(9_223_372_036_854_775_808),
                    SEARCH,
                    meter,
                )
            })
            .0
            .unwrap()
        );

        // 代入の像が閉じていない項なら、置き換えた後の述語も閉じない。
        let assignment = [(TermVar::Bound(0), open)];
        assert_eq!(
            with_meter(u64::MAX, NoRecord, |meter| {
                eval_pred_with(&open_compare, &assignment, SEARCH, meter)
            })
            .0
            .unwrap(),
            None
        );

        // 閉じた真だけを成功とする。
        assert!(
            with_meter(u64::MAX, NoRecord, |meter| {
                closed_true(&Pred::True, SEARCH, meter)
            })
            .0
            .unwrap()
        );
        assert!(
            !with_meter(u64::MAX, NoRecord, |meter| {
                closed_true(&Pred::False, SEARCH, meter)
            })
            .0
            .unwrap()
        );
        assert!(
            with_meter(u64::MAX, NoRecord, |meter| {
                closed_true(&Pred::Eq(integer(1), integer(1)), SEARCH, meter)
            })
            .0
            .unwrap()
        );
    }

    // 関門: 七つの measure が Lean の `Observation.measure` と同じ値を返す。
    // 入口は `Term.observe` の measure の腕と `Observation.measure`。
    #[test]
    fn measures_match_lean() {
        let string_term = text("é");
        assert_eq!(
            integer_value(run_term(&Term::Measure(
                Measure::StringBytes,
                Box::new(string_term.clone())
            ))),
            Some(2)
        );
        assert_eq!(
            integer_value(run_term(&Term::Measure(
                Measure::StringCharacters,
                Box::new(string_term)
            ))),
            Some(1)
        );
        assert_eq!(
            integer_value(run_term(&Term::Measure(
                Measure::ListLength,
                Box::new(Term::ListValue(vec![
                    Some(integer(1)),
                    None,
                    Some(integer(3))
                ]))
            ))),
            Some(3)
        );
        assert_eq!(
            integer_value(run_term(&Term::Measure(
                Measure::BytesLength,
                Box::new(Term::BytesValue(Arc::from([1u8, 2, 3].as_slice())))
            ))),
            Some(3)
        );
        assert_eq!(
            integer_value(run_term(&Term::Measure(
                Measure::CharacterCode,
                Box::new(character('A'))
            ))),
            Some(65)
        );

        // 対応と集合は、重複する鍵を一度だけ数える。Decimal の鍵は値として
        // 正規化する（`Observation.decimalNormal`）。
        let map = Term::MapValue {
            keys: vec![Some(decimal(10, 1)), Some(decimal(1, 0)), Some(integer(2))],
            values: vec![Some(integer(0)), Some(integer(1)), Some(integer(2))],
        };
        assert_eq!(
            integer_value(run_term(&Term::Measure(Measure::MapSize, Box::new(map)))),
            Some(2)
        );
        let set = Term::SetValue(vec![Some(integer(1)), Some(integer(1)), Some(integer(2))]);
        assert_eq!(
            integer_value(run_term(&Term::Measure(Measure::SetSize, Box::new(set)))),
            Some(2)
        );

        // 鍵の符号化を持たない Float の鍵は評価不能。sort の違う measure も
        // 評価不能であり、0 や空にしない。
        let float_key_map = Term::MapValue {
            keys: vec![Some(Term::Float64(0))],
            values: vec![Some(integer(0))],
        };
        assert_eq!(
            run_term(&Term::Measure(Measure::MapSize, Box::new(float_key_map))),
            None
        );
        assert_eq!(
            run_term(&Term::Measure(Measure::StringBytes, Box::new(integer(1)))),
            None
        );
        assert_eq!(
            run_term(&Term::Measure(
                Measure::MapSize,
                Box::new(Term::MapValue {
                    keys: vec![Some(integer(1))],
                    values: vec![],
                })
            )),
            None
        );
    }

    // 関門: `Term::Field` の四つの条件（構成子の一致・位置の範囲・欠けた位置・
    // 結果の sort）と、鍵の符号化（集合の集合・対応・データの名前・Decimal の
    // 正規化・欠けた値・`i128` の外の整数）が Lean と同じ結果になる。入口は
    // `Pred.evalClosed`（`eval_term` と `eval_pred_with` の閉じた形）。
    #[test]
    fn field_projection_and_key_rows_match_lean() {
        fn field_data(constructor: ConName, fields: Vec<Option<Term>>) -> Term {
            Term::DataValue {
                constructor,
                fields,
            }
        }

        fn reference(constructor: u32, position: u32, result: Sort) -> FieldRef {
            FieldRef {
                owner: BindingId(0),
                constructor: BindingId(constructor),
                position,
                result,
            }
        }

        struct FieldRow {
            name: &'static str,
            lean: &'static str,
            pred: Pred,
            expected: Option<bool>,
        }

        // Lean の `Observation.Term.observe` の `.field` の腕。
        let field_rows = vec![
            FieldRow {
                name: "field_matches",
                lean: "Term.observe の .field（構成子・位置・結果 sort の一致）",
                pred: Pred::Eq(
                    Term::Field(
                        reference(3, 0, Sort::Integer),
                        Box::new(field_data(
                            ConName::declared(BindingId(3)),
                            vec![Some(integer(7))],
                        )),
                    ),
                    integer(7),
                ),
                expected: Some(true),
            },
            FieldRow {
                name: "field_constructor_mismatch",
                lean: "Term.observe の .field（構成子の不一致は none）",
                pred: Pred::Eq(
                    Term::Field(
                        reference(3, 0, Sort::Integer),
                        Box::new(field_data(
                            ConName::declared(BindingId(4)),
                            vec![Some(integer(7))],
                        )),
                    ),
                    integer(7),
                ),
                expected: None,
            },
            FieldRow {
                name: "field_position_out_of_range",
                lean: "Term.observe の .field（位置が範囲外なら none）",
                pred: Pred::Eq(
                    Term::Field(
                        reference(3, 3, Sort::Integer),
                        Box::new(field_data(
                            ConName::declared(BindingId(3)),
                            vec![Some(integer(7))],
                        )),
                    ),
                    integer(7),
                ),
                expected: None,
            },
            FieldRow {
                name: "field_missing_position",
                lean: "Term.observe の .field（位置が欠けていれば none）",
                pred: Pred::Eq(
                    Term::Field(
                        reference(3, 0, Sort::Integer),
                        Box::new(field_data(ConName::declared(BindingId(3)), vec![None])),
                    ),
                    integer(7),
                ),
                expected: None,
            },
            FieldRow {
                name: "field_result_sort_mismatch",
                lean: "Term.observe の .field（結果の sort が違えば none）",
                pred: Pred::Eq(
                    Term::Field(
                        reference(3, 0, Sort::String),
                        Box::new(field_data(
                            ConName::declared(BindingId(3)),
                            vec![Some(integer(7))],
                        )),
                    ),
                    integer(7),
                ),
                expected: None,
            },
            FieldRow {
                name: "field_non_canonical_constructor",
                lean: "Term.observe の .field（#03 は #3 と一致しない）",
                pred: Pred::Eq(
                    Term::Field(
                        reference(3, 0, Sort::Integer),
                        Box::new(field_data(
                            ConName::from_text("#03"),
                            vec![Some(integer(7))],
                        )),
                    ),
                    integer(7),
                ),
                expected: None,
            },
            FieldRow {
                name: "field_integer_beyond_i128",
                lean: "Term.observe の .field（Lean は some true、Rust は i128 の外を表せず none）",
                pred: Pred::Eq(
                    Term::Field(
                        reference(3, 0, Sort::Integer),
                        Box::new(field_data(
                            ConName::declared(BindingId(3)),
                            vec![Some(Term::Add(
                                Box::new(integer(i128::MAX)),
                                Box::new(integer(1)),
                            ))],
                        )),
                    ),
                    Term::Add(Box::new(integer(i128::MAX)), Box::new(integer(1))),
                ),
                expected: None,
            },
        ];
        for row in field_rows {
            assert_eq!(
                run_closed(&row.pred),
                row.expected,
                "row {}（Lean: {}）",
                row.name,
                row.lean
            );
        }

        // 結果の sort の不一致は、`check_sorts` を通らない入口でも射影の腕が
        // 拒まなければならない。Lean の `Term.observe` の `.field` は
        // `x.sort = r.result` を要求し、`sameClosedObservation` は観測の失敗を偽にする。
        let projection_sort_mismatch = Term::Field(
            reference(3, 0, Sort::String),
            Box::new(field_data(
                ConName::declared(BindingId(3)),
                vec![Some(integer(7))],
            )),
        );
        assert_eq!(
            run_term(&projection_sort_mismatch),
            None,
            "row field_result_sort_mismatch_eval_term（Lean: Term.observe の .field）"
        );
        let same = with_meter(u64::MAX, NoRecord, |meter| {
            same_closed_observation(&projection_sort_mismatch, &integer(7), SEARCH, meter)
        })
        .0
        .unwrap();
        assert!(
            !same,
            "row field_result_sort_mismatch_same_closed_observation（Lean: BuiltinSchema.sameClosedObservation）"
        );

        // 値の欄に項があるのに観測が失敗した集合は、部分の観測が `[none]` で一致しても、
        // 全域のモデルが欄を既定値で読むので受けない（Lean: Term.observeExact）。
        // 構文の欄が `none` の集合どうしは受ける。
        let failing_slot = Term::SetValue(vec![Some(projection_sort_mismatch)]);
        let failing_add = Term::SetValue(vec![Some(Term::Add(
            Box::new(Term::String("x".into())),
            Box::new(integer(1)),
        ))]);
        let missing = Term::SetValue(vec![None]);
        let exact = with_meter(u64::MAX, NoRecord, |meter| {
            Ok::<_, ProofStop>((
                same_closed_observation(&failing_slot, &failing_add, SEARCH, meter)?,
                same_closed_observation(&failing_slot, &missing, SEARCH, meter)?,
                same_closed_observation(&missing, &missing, SEARCH, meter)?,
            ))
        })
        .0
        .unwrap();
        assert_eq!(
            exact,
            (false, false, true),
            "row failing_slot_same_closed_observation（Lean: Term.observeExact）"
        );

        struct KeyRow {
            name: &'static str,
            lean: &'static str,
            term: Term,
            measure: Measure,
            expected: Option<i128>,
        }

        let data_term = |constructor: &str, fields: Vec<Option<Term>>| Term::DataValue {
            constructor: ConName::from_text(constructor),
            fields,
        };
        let map_term =
            |keys: Vec<Option<Term>>, values: Vec<Option<Term>>| Term::MapValue { keys, values };
        let key_rows = vec![
            KeyRow {
                name: "set_of_sets",
                lean: "Observation.measure の setSize / keySetCodes",
                term: Term::SetValue(vec![
                    Some(Term::SetValue(vec![Some(integer(1)), Some(integer(1))])),
                    Some(Term::SetValue(vec![Some(integer(1))])),
                ]),
                measure: Measure::SetSize,
                expected: Some(1),
            },
            KeyRow {
                name: "map_key_keeps_later_value",
                lean: "Observation.keyCode? の keyMapCodes / insertKey（後の値）",
                term: Term::SetValue(vec![
                    Some(map_term(
                        vec![Some(integer(1)), Some(integer(1))],
                        vec![Some(integer(10)), Some(integer(20))],
                    )),
                    Some(map_term(vec![Some(integer(1))], vec![Some(integer(20))])),
                ]),
                measure: Measure::SetSize,
                expected: Some(1),
            },
            KeyRow {
                name: "data_key_declared_name",
                lean: "Observation.keyCode? の textCode（宣言された名前）",
                term: Term::SetValue(vec![
                    Some(Term::DataValue {
                        constructor: ConName::declared(BindingId(3)),
                        fields: vec![],
                    }),
                    Some(Term::DataValue {
                        constructor: ConName::declared(BindingId(3)),
                        fields: vec![],
                    }),
                ]),
                measure: Measure::SetSize,
                expected: Some(1),
            },
            KeyRow {
                name: "data_key_literal_name",
                lean: "Observation.keyCode? の textCode（#03 と #3 は別）",
                term: Term::SetValue(vec![
                    Some(data_term("#03", vec![])),
                    Some(Term::DataValue {
                        constructor: ConName::declared(BindingId(3)),
                        fields: vec![],
                    }),
                ]),
                measure: Measure::SetSize,
                expected: Some(2),
            },
            KeyRow {
                name: "data_same_constructor_different_fields",
                lean: "Observation.keyCode? の keySlotCodes（欄も鍵に入る）",
                term: Term::SetValue(vec![
                    Some(Term::DataValue {
                        constructor: ConName::declared(BindingId(3)),
                        fields: vec![Some(integer(1))],
                    }),
                    Some(Term::DataValue {
                        constructor: ConName::declared(BindingId(3)),
                        fields: vec![Some(integer(2))],
                    }),
                ]),
                measure: Measure::SetSize,
                expected: Some(2),
            },
            KeyRow {
                name: "decimal_negative_normal",
                lean: "Observation.decimalNormal（-10/10 = -1）",
                term: Term::SetValue(vec![Some(decimal(-10, 1)), Some(decimal(-1, 0))]),
                measure: Measure::SetSize,
                expected: Some(1),
            },
            KeyRow {
                name: "decimal_zero_normal",
                lean: "Observation.decimalNormal（0 の scale は 0 へ）",
                term: Term::SetValue(vec![Some(decimal(0, 2)), Some(decimal(0, 0))]),
                measure: Measure::SetSize,
                expected: Some(1),
            },
            KeyRow {
                name: "map_missing_value_size",
                lean: "Observation.mapKeys（値の観測を要求しない）",
                term: map_term(
                    vec![Some(integer(1)), Some(integer(2))],
                    vec![Some(integer(10)), None],
                ),
                measure: Measure::MapSize,
                expected: Some(2),
            },
            // 先頭のスカラーが等しく後ろが違う入れ子の鍵。比較は等しい先頭で
            // 打ち切らず、残りの要素（`keySlotCodes`・`keyMapCodes`）を比べる。
            KeyRow {
                name: "set_of_lists_equal_prefix",
                lean: "Observation.keyCode? の keySlotCodes（先頭が等しい列も後ろを比べる）",
                term: Term::SetValue(vec![
                    Some(Term::ListValue(vec![Some(integer(1)), Some(integer(2))])),
                    Some(Term::ListValue(vec![Some(integer(1)), Some(integer(3))])),
                ]),
                measure: Measure::SetSize,
                expected: Some(2),
            },
            KeyRow {
                name: "set_of_lists_equal_prefix_character",
                lean: "Observation.keyCode? の keySlotCodes（先頭の Character が等しくても後ろを比べる）",
                term: Term::SetValue(vec![
                    Some(Term::ListValue(vec![
                        Some(character('a')),
                        Some(integer(1)),
                    ])),
                    Some(Term::ListValue(vec![
                        Some(character('a')),
                        Some(integer(2)),
                    ])),
                ]),
                measure: Measure::SetSize,
                expected: Some(2),
            },
            KeyRow {
                name: "set_of_maps_equal_boolean_key",
                lean: "Observation.keyCode? の keyMapCodes（先頭の Boolean の鍵が等しくても値を比べる）",
                term: Term::SetValue(vec![
                    Some(map_term(
                        vec![Some(Term::Boolean(true))],
                        vec![Some(integer(1))],
                    )),
                    Some(map_term(
                        vec![Some(Term::Boolean(true))],
                        vec![Some(integer(2))],
                    )),
                ]),
                measure: Measure::SetSize,
                expected: Some(2),
            },
            KeyRow {
                name: "set_of_data_equal_prefix_fields",
                lean: "Observation.keyCode? の keySlotCodes（data の欄は先頭が等しくても後ろを比べる）",
                term: Term::SetValue(vec![
                    Some(Term::DataValue {
                        constructor: ConName::declared(BindingId(3)),
                        fields: vec![Some(integer(1)), Some(integer(2))],
                    }),
                    Some(Term::DataValue {
                        constructor: ConName::declared(BindingId(3)),
                        fields: vec![Some(integer(1)), Some(integer(3))],
                    }),
                ]),
                measure: Measure::SetSize,
                expected: Some(2),
            },
            KeyRow {
                name: "set_of_maps_equal_key_prefix_value",
                lean: "Observation.keyCode? の keyMapCodes（同じ鍵の後の値を比べる）",
                term: Term::SetValue(vec![
                    Some(map_term(vec![Some(integer(1))], vec![Some(integer(2))])),
                    Some(map_term(vec![Some(integer(1))], vec![Some(integer(3))])),
                ]),
                measure: Measure::SetSize,
                expected: Some(2),
            },
            KeyRow {
                name: "set_of_lists_equal_prefix_decimal",
                lean: "Observation.keyCode? の keySlotCodes（係数と scale が等しい Decimal の後ろを比べる）",
                term: Term::SetValue(vec![
                    Some(Term::ListValue(vec![Some(decimal(1, 0)), Some(integer(2))])),
                    Some(Term::ListValue(vec![Some(decimal(1, 0)), Some(integer(3))])),
                ]),
                measure: Measure::SetSize,
                expected: Some(2),
            },
            KeyRow {
                name: "set_of_lists_equal_prefix_decimal_scale",
                lean: "Observation.keyCode? の keySlotCodes（係数が等しく scale が違う Decimal を比べる）",
                term: Term::SetValue(vec![
                    Some(Term::ListValue(vec![Some(integer(0)), Some(decimal(1, 0))])),
                    Some(Term::ListValue(vec![Some(integer(0)), Some(decimal(1, 1))])),
                ]),
                measure: Measure::SetSize,
                expected: Some(2),
            },
        ];
        for row in key_rows {
            let measured = run_term(&Term::Measure(row.measure, Box::new(row.term)));
            assert_eq!(
                integer_value(measured),
                row.expected,
                "row {}（Lean: {}）",
                row.name,
                row.lean
            );
        }
    }

    // 関門: 可変長の仕事を各操作の直前に数え、上限が尽きたら成功した操作の
    // 接頭辞で止まる（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。入口は `eval_term`・`eval_pred`。
    #[test]
    fn evaluation_counts_work_before_work() {
        fn check<T>(run: impl Fn(&mut StepMeter<'_, ActionLog>) -> Result<T, ProofStop>) {
            let (full_result, full_usage, full_log) =
                with_meter(u64::MAX, ActionLog::default(), &run);
            assert!(full_result.is_ok());
            let full_used = full_usage.used;
            assert!(full_used > 1);
            for limit in 0..full_used {
                let (result, usage, log) = with_meter(limit, ActionLog::default(), &run);
                let stopped = match &result {
                    Ok(_) => false,
                    Err(stop) => matches!(stop, ProofStop::StepsExhausted),
                };
                assert!(stopped || result.is_ok(), "limit {limit}");
                // 停止した実行の記録は、成功した実行の接頭辞である。
                assert!(full_log.actions.starts_with(&log.actions), "limit {limit}");
                assert_eq!(usage.used, limit, "limit {limit}");
                assert_eq!(usage.reserved, 0, "limit {limit}");
            }
        }

        let term = Term::Add(
            Box::new(Term::Scale(2, Box::new(integer(3)))),
            Box::new(Term::Neg(Box::new(integer(4)))),
        );
        check(|meter| eval_term(&term, SEARCH, meter));

        let pred = Pred::And(
            Box::new(compare(
                Sort::Integer,
                Comparison::Eq,
                integer(1),
                integer(1),
            )),
            Box::new(Pred::Or(
                Box::new(compare(Sort::String, Comparison::Eq, text("a"), text("b"))),
                Box::new(Pred::Not(Box::new(Pred::False))),
            )),
        );
        check(|meter| eval_pred(&pred, SEARCH, meter));

        // 長い字面の集合は、鍵の構築の byte の読取りと、鍵の比較の byte ごとの
        // 読取り・比較で、使用数が字数に比例する。入口は `Observation.measure` の
        // `setSize`（`Observation.measure` の setSize）。
        let set_usage = |length: usize| {
            let item = text(&"x".repeat(length));
            let set = Term::SetValue(vec![Some(item.clone()), Some(item)]);
            let term = Term::Measure(Measure::SetSize, Box::new(set));
            with_meter(u64::MAX, NoRecord, |meter| eval_term(&term, SEARCH, meter))
                .1
                .used
        };
        let short_text = 16usize;
        let long_text = 4_096usize;
        let (short_used, long_used) = (set_usage(short_text), set_usage(long_text));
        let text_delta = u64::try_from(long_text - short_text).unwrap();
        assert!(
            long_used >= short_used.saturating_add(text_delta.saturating_mul(3)),
            "長い字面の集合の使用数が字数に比例しない（{short_used} → {long_used}）"
        );

        // 入れ子の集合の鍵は、内側の集合を重複除去して並べ替える。並べ替えの
        // 比較も byte ごとに数える（`Observation.keyCode?` の keySetCodes・
        // sortCodes）。内側の四つの字面は末尾だけが違う。
        let nested_set_usage = |length: usize| {
            let inner = || {
                (0..4u8)
                    .map(|index| {
                        let mut bytes = "x".repeat(length.saturating_sub(1));
                        bytes.push(char::from(b'a'.saturating_add(index)));
                        Some(text(&bytes))
                    })
                    .collect::<Vec<_>>()
            };
            let outer = Term::SetValue(vec![
                Some(Term::SetValue(inner())),
                Some(Term::SetValue(inner())),
            ]);
            let term = Term::Measure(Measure::SetSize, Box::new(outer));
            with_meter(u64::MAX, NoRecord, |meter| eval_term(&term, SEARCH, meter))
                .1
                .used
        };
        let (short_used, long_used) = (nested_set_usage(short_text), nested_set_usage(long_text));
        assert!(
            long_used >= short_used.saturating_add(text_delta.saturating_mul(3)),
            "入れ子の集合の並べ替えの使用数が字数に比例しない（{short_used} → {long_used}）"
        );

        // Decimal の正規化は、10 で割る回数（scale）に比例して `Divide` を数える。
        // 係数 0 は scale が 0 になるまで割れる（`Observation.decimalNormal`）。
        let decimal_usage = |scale: u32| {
            let set = Term::SetValue(vec![Some(decimal(0, scale))]);
            let term = Term::Measure(Measure::SetSize, Box::new(set));
            with_meter(u64::MAX, NoRecord, |meter| eval_term(&term, SEARCH, meter))
                .1
                .used
        };
        let short_scale = 128u32;
        let long_scale = 2_048u32;
        let (short_used, long_used) = (decimal_usage(short_scale), decimal_usage(long_scale));
        let scale_delta = u64::from(long_scale - short_scale);
        assert!(
            long_used >= short_used.saturating_add(scale_delta.saturating_mul(2)),
            "scale の大きい 0 の Decimal の使用数が scale に比例しない（{short_used} → {long_used}）"
        );
    }

    /// リストの要素・部分の記号の閉じた観測を Lean の `LogicBuiltin.eval` と
    /// `observeApp` に合わせる。
    #[test]
    fn list_builtins_observe_like_lean() {
        use crate::types::refine::{AppHead, list_at_app, list_slice_app, list_slice_sig};
        let list = || {
            Term::ListValue(vec![
                Some(integer(10)),
                Some(integer(20)),
                Some(integer(30)),
            ])
        };
        // listAt は範囲内の要素を返し、範囲外と欠けた位置は None。
        assert_eq!(
            integer_value(run_term(&list_at_app(
                &Sort::Integer,
                list(),
                integer(1),
                None
            ))),
            Some(20)
        );
        for index in [-1, 3] {
            assert_eq!(
                run_term(&list_at_app(&Sort::Integer, list(), integer(index), None)),
                None
            );
        }
        let missing = Term::ListValue(vec![Some(integer(10)), None]);
        assert_eq!(
            run_term(&list_at_app(&Sort::Integer, missing, integer(1), None)),
            None
        );
        // 署名の結果の sort と観測の sort が違えば既定値にそろえる（observeApp）。
        assert!(matches!(
            run_term(&list_at_app(&Sort::Character, list(), integer(0), None)),
            Some(ClosedValue::Term(Term::Character('\0')))
        ));
        // listAt の引数の sort が署名と違えば観測しない。
        assert_eq!(
            run_term(&list_at_app(&Sort::Integer, integer(1), integer(0), None)),
            None
        );
        // 範囲の対象の要素は、整形式ならそのまま値になる。
        let target = scope::Target::Path(scope::Path::parse("/a").unwrap());
        let targets = Term::ListValue(vec![Some(Term::TargetValue(target.clone()))]);
        assert_eq!(
            run_term(&list_at_app(
                &Sort::Target(scope::Kind::Path),
                targets,
                integer(0),
                None
            )),
            Some(ClosedValue::Term(Term::TargetValue(target)))
        );

        // listSlice は始め以上・終わりの手前未満の区間を返す。
        let slice = || list_slice_app(list(), integer(1), integer(3));
        assert_eq!(
            run_term(&slice()),
            Some(ClosedValue::Term(Term::ListValue(vec![
                Some(integer(20)),
                Some(integer(30)),
            ])))
        );
        for (start, stop) in [(-1, 2), (2, 1), (0, 4)] {
            assert_eq!(
                run_term(&list_slice_app(list(), integer(start), integer(stop))),
                None
            );
        }
        // 署名の結果が list でないと、観測したリストを既定値にそろえる。
        let mut sig = list_slice_sig();
        sig.result = SortSlot::Fixed(Sort::Integer);
        let wrong_result = Term::App {
            head: Box::new(AppHead {
                symbol: SymbolRef::Builtin(LogicBuiltin::ListSlice),
                sig,
            }),
            arguments: vec![Some(list()), Some(integer(1)), Some(integer(3))],
        };
        assert_eq!(integer_value(run_term(&wrong_result)), Some(0));
    }
    #[test]
    fn regex_builtin_closed_evaluation_forms() {
        use crate::types::refine::{Comparison, regex_match_app, regex_pattern_app};
        let run = |pred: &Pred| {
            with_meter(u64::MAX, NoRecord, |meter| {
                eval_pred(pred, Phase::Realize, meter)
            })
            .0
            .expect("closed regex evaluation stopped")
        };
        let text = Term::String(Arc::from("ab"));
        let pattern = Term::String(Arc::from("a."));
        let matched = regex_match_app(text.clone(), pattern);
        let positive = Pred::Compare {
            sort: Sort::Boolean,
            op: Comparison::Eq,
            left: matched.clone(),
            right: Term::Boolean(true),
        };
        let negative_eq = Pred::Compare {
            sort: Sort::Boolean,
            op: Comparison::Eq,
            left: matched.clone(),
            right: Term::Boolean(false),
        };
        let negative_ne = Pred::Compare {
            sort: Sort::Boolean,
            op: Comparison::Ne,
            left: matched,
            right: Term::Boolean(true),
        };
        assert_eq!(run(&positive), Some(true));
        assert_eq!(run(&negative_eq), Some(false));
        assert_eq!(run(&negative_ne), Some(false));

        let invalid = regex_match_app(text.clone(), Term::String(Arc::from("[")));
        let invalid_positive = Pred::Compare {
            sort: Sort::Boolean,
            op: Comparison::Eq,
            left: invalid.clone(),
            right: Term::Boolean(true),
        };
        let invalid_negative = Pred::Compare {
            sort: Sort::Boolean,
            op: Comparison::Eq,
            left: invalid,
            right: Term::Boolean(false),
        };
        assert_eq!(run(&invalid_positive), Some(false));
        assert_eq!(run(&invalid_negative), Some(true));

        let valid_pattern = regex_pattern_app(Term::String(Arc::from("a.")));
        let invalid_pattern = regex_pattern_app(Term::String(Arc::from("[")));
        assert_eq!(
            run(&Pred::Compare {
                sort: Sort::Boolean,
                op: Comparison::Eq,
                left: valid_pattern,
                right: Term::Boolean(true),
            }),
            Some(true)
        );
        assert_eq!(
            run(&Pred::Compare {
                sort: Sort::Boolean,
                op: Comparison::Eq,
                left: invalid_pattern,
                right: Term::Boolean(true),
            }),
            Some(false)
        );
    }
}
