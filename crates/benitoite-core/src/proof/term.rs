//! 項と述語を辿る計上する操作（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
//!
//! `Term`・`Pred` の導出の等号・複製・hash は、節の数に比例する仕事を数えない。
//! 判定の手続きと検査器はこのモジュールの関数を使い、節の訪問・位置の生成・
//! 文字列とバイト列の byte の読取りと比較を、その仕事の直前に計上する。
//!
//! 計上する操作の種類は、節の訪問を `Operation::Node`、位置と節の生成を
//! `Operation::Element`、文字列とバイト列の byte の読取りを `Operation::ReadByte`、
//! 二つの byte の比較を `Operation::CompareByte` とする。等号の結果は Lean の
//! `termEq`・`predEq` と同じく構成子と欄の宣言の順に比べ、`Pred.open` は Lean の
//! `predBind` に番号 0 の像を渡した形と同じ結果を作る。sort の検査は
//! `Pred::check_sorts` と同じ規則を、同じ順に確かめる。
//!
//! `scope::Target`・`scope::Range` は葉として扱う。これらの値の内部の可変長の
//! 仕事は `types::scope` の実装が行う。このモジュールから部品を組み直す公開の入口が
//! `types::scope` に無いので、値を一つとして数え、内部の要素と byte を数えない
//! （計上の外の仕事。設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
//! 構成子の名前は、宣言された名前は束縛の番号を O(1) で、字面を持つ名前は
//! byte ごとの `ReadByte` を数える。

use std::hash::{Hash, Hasher};

use super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use crate::types::refine::{
    AppHead, Comparison, ConName, FieldRef, FloatClass, FloatWidth, Measure, Pred, Sort, SortCtx,
    SortError, Term, TermVar,
};
use crate::types::scope;

/// 項の等号（Lean の `termEq`）。二つの項の節を、構成子と欄の宣言の順に比べる。
///
/// 節の組を一つ訪ねるごとに `Operation::Node` を、文字列とバイト列では比べる
/// byte ごとに `Operation::ReadByte` と `Operation::CompareByte` を数える。
/// 上限が尽きたら、その仕事を行わずに `Err(ProofStop::StepsExhausted)` を返す。
pub fn term_eq<S: ActionSink>(
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    run_eq(vec![EqTask::Term(left, right)], phase, meter)
}

/// 述語の等号（Lean の `predEq`）。連なりと `Not` の入れ子は明示の積み重ねで下りる。
///
/// 節の訪問と byte の比較を、`term_eq` と同じように数える。
pub fn pred_eq<S: ActionSink>(
    left: &Pred,
    right: &Pred,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    run_eq(vec![EqTask::Pred(left, right)], phase, meter)
}

/// 項の hash。等しい項が等しい値を返すことを保つ。値は鍵の表の区分けにだけ使い、
/// 項の同一性は構造の一致で決める（衝突してよい）。
///
/// 節を一つ訪ねるごとに `Operation::Node` を、文字列とバイト列の byte ごとに
/// `Operation::ReadByte` を数える。値は処理系の内部で決まる関数で計算し、外へ出さない。
pub fn term_hash<S: ActionSink>(
    term: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<u64, ProofStop> {
    run_hash(vec![HashTask::Term(term)], phase, meter)
}

/// 述語の hash。等しい述語が等しい値を返すことを保つ。値は探索で原子の
/// 対照を絞るためのもので、項の同一性は構造の一致で決める（衝突してよい）。
///
/// 節を一つ訪ねるごとに `Operation::Node` を、文字列とバイト列の byte ごとに
/// `Operation::ReadByte` を数える（`term_hash` と同じ）。
pub fn pred_hash<S: ActionSink>(
    pred: &Pred,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<u64, ProofStop> {
    run_hash(vec![HashTask::Pred(pred)], phase, meter)
}

fn run_hash<S: ActionSink>(
    mut tasks: Vec<HashTask<'_>>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<u64, ProofStop> {
    let mut hasher = FnvHasher::new();
    while let Some(task) = tasks.pop() {
        match task {
            HashTask::Term(term) => {
                meter.work(phase, Operation::Node)?;
                hasher.write_u8(term_tag(term));
                match term {
                    Term::Var(value) => value.hash(&mut hasher),
                    Term::Integer(value) => value.hash(&mut hasher),
                    Term::Character(value) => value.hash(&mut hasher),
                    Term::Float64(value) => value.hash(&mut hasher),
                    Term::Float32(value) => value.hash(&mut hasher),
                    Term::Decimal { coefficient, scale } => {
                        coefficient.hash(&mut hasher);
                        scale.hash(&mut hasher);
                    }
                    Term::Boolean(value) => value.hash(&mut hasher),
                    Term::Unit => {}
                    Term::String(value) => hash_bytes(value.as_bytes(), &mut hasher, phase, meter)?,
                    Term::ListValue(items) | Term::SetValue(items) => {
                        hasher.write_usize(items.len());
                        push_hash_slots(&mut tasks, items);
                    }
                    Term::BytesValue(value) => hash_bytes(value, &mut hasher, phase, meter)?,
                    Term::MapValue { keys, values } => {
                        hasher.write_usize(keys.len());
                        hasher.write_usize(values.len());
                        push_hash_slots(&mut tasks, values);
                        push_hash_slots(&mut tasks, keys);
                    }
                    Term::DataValue {
                        constructor,
                        fields,
                    } => {
                        hash_conname(constructor, &mut hasher, phase, meter)?;
                        hasher.write_usize(fields.len());
                        push_hash_slots(&mut tasks, fields);
                    }
                    Term::TargetValue(value) => value.hash(&mut hasher),
                    Term::Field(reference, receiver) => {
                        reference.hash(&mut hasher);
                        tasks.push(HashTask::Term(receiver));
                    }
                    Term::Measure(measure, argument) => {
                        measure.hash(&mut hasher);
                        tasks.push(HashTask::Term(argument));
                    }
                    Term::Add(left, right) => {
                        tasks.push(HashTask::Term(right));
                        tasks.push(HashTask::Term(left));
                    }
                    Term::Neg(argument) => tasks.push(HashTask::Term(argument)),
                    Term::Scale(coefficient, argument) => {
                        coefficient.hash(&mut hasher);
                        tasks.push(HashTask::Term(argument));
                    }
                    Term::App { head, arguments } => {
                        head.hash(&mut hasher);
                        hasher.write_usize(arguments.len());
                        push_hash_slots(&mut tasks, arguments);
                    }
                }
            }
            HashTask::Pred(pred) => {
                meter.work(phase, Operation::Node)?;
                hasher.write_u8(pred_tag(pred));
                match pred {
                    Pred::True | Pred::False => {}
                    Pred::Eq(left, right)
                    | Pred::Le(left, right)
                    | Pred::Lt(left, right)
                    | Pred::ObsEq(Sort::Data, left, right) => {
                        tasks.push(HashTask::Term(right));
                        tasks.push(HashTask::Term(left));
                    }
                    // data 以外の sort だけ、`Compare` の sort と同じく計上せずに sort を混ぜる。
                    // data の述語の hash の値は sort の欄を足す前と同じである。
                    Pred::ObsEq(sort, left, right) => {
                        sort.hash(&mut hasher);
                        tasks.push(HashTask::Term(right));
                        tasks.push(HashTask::Term(left));
                    }
                    Pred::Compare {
                        sort,
                        op,
                        left,
                        right,
                    } => {
                        sort.hash(&mut hasher);
                        op.hash(&mut hasher);
                        tasks.push(HashTask::Term(right));
                        tasks.push(HashTask::Term(left));
                    }
                    Pred::FloatClass {
                        width,
                        class,
                        value,
                    } => {
                        width.hash(&mut hasher);
                        class.hash(&mut hasher);
                        tasks.push(HashTask::Term(value));
                    }
                    Pred::DecimalRepresented(term) => tasks.push(HashTask::Term(term)),
                    Pred::CharactersIn { text, lo, hi } => {
                        lo.hash(&mut hasher);
                        hi.hash(&mut hasher);
                        tasks.push(HashTask::Term(text));
                    }
                    Pred::Member { kind, value, range } => {
                        kind.hash(&mut hasher);
                        range.hash(&mut hasher);
                        tasks.push(HashTask::Term(value));
                    }
                    Pred::ConstructorIs { value, constructor } => {
                        hash_conname(constructor, &mut hasher, phase, meter)?;
                        tasks.push(HashTask::Term(value));
                    }
                    Pred::And(left, right) | Pred::Or(left, right) => {
                        tasks.push(HashTask::Pred(right));
                        tasks.push(HashTask::Pred(left));
                    }
                    Pred::Not(argument) => tasks.push(HashTask::Pred(argument)),
                }
            }
            HashTask::Slots { slots, next } => {
                let Some(slot) = slots.get(next) else {
                    // 位置の数は積むときに確かめてある。届かない腕である。
                    return Err(ProofStop::Malformed);
                };
                meter.work(phase, Operation::Node)?;
                // 続きを先に積み、位置の中の項を後に積む。項の hash を先に済ませる。
                let following = next.saturating_add(1);
                if following < slots.len() {
                    tasks.push(HashTask::Slots {
                        slots,
                        next: following,
                    });
                }
                match slot {
                    None => hasher.write_u8(0),
                    Some(term) => {
                        hasher.write_u8(1);
                        tasks.push(HashTask::Term(term));
                    }
                }
            }
        }
    }
    Ok(hasher.finish())
}

/// 項の複製。導出の `Clone` を使わず、節を一つ作るごとに `Operation::Element` を、
/// 節を一つ訪ねるごとに `Operation::Node` を数える。
///
/// 位置（列・対応・集合・データの値）の並びも、確保の前に位置の数の分の
/// `Operation::Element` を数える。文字列とバイト列は不変の領域を共有するので、
/// byte を写さない（導出の `Clone` と同じ結果になる）。
pub fn clone_term<S: ActionSink>(
    term: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    rebuild_term(term, None, phase, meter)
}

/// 述語の複製。`clone_term` と同じように数え、連なりと `Not` の入れ子は
/// 明示の積み重ねで下りる。
pub fn clone_pred<S: ActionSink>(
    pred: &Pred,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    rebuild_pred(pred, None, None, phase, meter)
}

/// 述語の大きさ。述語の節と項の節、位置の数を返す。
///
/// 項の位置（`None` を含む）も一つの位置として数える。`scope::Target` と
/// `scope::Range` は葉として、その節だけを数える。節と位置を一つ数えるごとに
/// `Operation::Node` を数える。
pub fn pred_size<S: ActionSink>(
    pred: &Pred,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<u64, ProofStop> {
    let mut tasks = vec![SizeTask::Pred(pred)];
    let mut size: u64 = 0;
    while let Some(task) = tasks.pop() {
        meter.work(phase, Operation::Node)?;
        size = size.checked_add(1).ok_or(ProofStop::Malformed)?;
        match task {
            SizeTask::Pred(pred) => push_size_pred(&mut tasks, pred),
            SizeTask::Term(term) => push_size_term(&mut tasks, term),
            SizeTask::Slots { slots, next } => {
                let Some(slot) = slots.get(next) else {
                    // 位置の数は積むときに確かめてある。届かない腕である。
                    return Err(ProofStop::Malformed);
                };
                // 続きを先に積み、位置の中の項を後に積む。項の訪問を先に済ませる。
                let following = next.saturating_add(1);
                if following < slots.len() {
                    tasks.push(SizeTask::Slots {
                        slots,
                        next: following,
                    });
                }
                if let Some(term) = slot {
                    tasks.push(SizeTask::Term(term));
                }
            }
        }
    }
    Ok(size)
}

/// 述語の番号 0 を `term` へ、1 以上を一つ下げる（Lean の `Pred.open`）。
///
/// `Pred::bind` を呼ばず、`predBind` に番号 0 の像を渡した形と同じ結果を、
/// 節の生成を数えながら作る。番号 0 の位置には `term` の複製を置き、その複製の
/// 仕事も `clone_term` と同じように数える。
pub fn open<S: ActionSink>(
    pred: &Pred,
    term: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    rebuild_pred(pred, Some(term), None, phase, meter)
}

/// 述語の sort の検査（Lean の `Pred.Sorted`）。`Pred::check_sorts` と同じ規則を、
/// 同じ順に確かめる。最初の誤りを `Ok(Err(...))` で返し、計上の停止は
/// `Err(ProofStop)` で返す。
pub fn check_sorts<S: ActionSink>(
    pred: &Pred,
    ctx: &dyn SortCtx,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Result<(), SortError>, ProofStop> {
    let mut pending: Vec<&Pred> = vec![pred];
    while let Some(pred) = pending.pop() {
        meter.work(phase, Operation::Node)?;
        match pred {
            Pred::True | Pred::False => {}
            Pred::And(left, right) | Pred::Or(left, right) => {
                pending.push(right);
                pending.push(left);
            }
            Pred::Not(argument) => pending.push(argument),
            // 篩の整形式は data と list の sort を許す（Lean の `Pred.Sorted` の `obsEq`）。
            Pred::ObsEq(sort, left, right) => {
                if !matches!(*sort, Sort::Data | Sort::List) {
                    return Ok(Err(SortError::Mismatch {
                        expected: Sort::Data,
                        found: sort.clone(),
                    }));
                }
                if let Err(error) = expect_sort(left, sort.clone(), ctx, phase, meter)? {
                    return Ok(Err(error));
                }
                if let Err(error) = expect_sort(right, sort.clone(), ctx, phase, meter)? {
                    return Ok(Err(error));
                }
            }
            Pred::Eq(left, right) | Pred::Le(left, right) | Pred::Lt(left, right) => {
                if let Err(error) = expect_sort(left, Sort::Integer, ctx, phase, meter)? {
                    return Ok(Err(error));
                }
                if let Err(error) = expect_sort(right, Sort::Integer, ctx, phase, meter)? {
                    return Ok(Err(error));
                }
            }
            Pred::Compare {
                sort,
                op,
                left,
                right,
            } => {
                if !comparison_allowed(op, sort) {
                    return Ok(Err(SortError::ComparisonNotAllowed {
                        sort: copy_sort(sort),
                        op: copy_comparison(op),
                    }));
                }
                if let Err(error) = expect_sort(left, copy_sort(sort), ctx, phase, meter)? {
                    return Ok(Err(error));
                }
                if let Err(error) = expect_sort(right, copy_sort(sort), ctx, phase, meter)? {
                    return Ok(Err(error));
                }
            }
            Pred::FloatClass { width, value, .. } => {
                if let Err(error) = expect_sort(value, width_sort(width), ctx, phase, meter)? {
                    return Ok(Err(error));
                }
            }
            Pred::DecimalRepresented(value) => {
                if let Err(error) = expect_sort(value, Sort::Decimal, ctx, phase, meter)? {
                    return Ok(Err(error));
                }
            }
            Pred::CharactersIn { text, .. } => {
                if let Err(error) = expect_sort(text, Sort::String, ctx, phase, meter)? {
                    return Ok(Err(error));
                }
            }
            Pred::Member { kind, value, .. } => {
                let found = match term_sort(value, ctx, phase, meter)? {
                    Ok(sort) => sort,
                    Err(error) => return Ok(Err(error)),
                };
                // Lean の `Pred.Sorted` は、path と host の所属の値に文字列も許す。
                // `Sort` は固定幅の欄だけを持つので、導出の等号をそのまま使う。
                if found != Sort::Target(*kind)
                    && !(matches!(*kind, scope::Kind::Path | scope::Kind::Host)
                        && found == Sort::String)
                {
                    return Ok(Err(SortError::Mismatch {
                        expected: Sort::Target(*kind),
                        found,
                    }));
                }
            }
            Pred::ConstructorIs { value, .. } => {
                if let Err(error) = expect_sort(value, Sort::Data, ctx, phase, meter)? {
                    return Ok(Err(error));
                }
            }
        }
    }
    Ok(Ok(()))
}

// ---------------------------------------------------------------------------
// 等号

/// 等号の待ち。項・述語・位置の組と、項を辿った後に比べる欄を持つ。
enum EqTask<'a> {
    Term(&'a Term, &'a Term),
    Pred(&'a Pred, &'a Pred),
    /// 位置の並び。`next` の位置から一組ずつ進める。
    Slots {
        left: &'a [Option<Term>],
        right: &'a [Option<Term>],
        next: usize,
    },
    ConName(&'a ConName, &'a ConName),
    Range(&'a scope::Range, &'a scope::Range),
    Scalar(bool),
}

/// 等号の待ちを順に処理する。欄の比較を項の走査の後に置くため、`Scalar` は
/// 値を先に計算して待ちに積み、取り出したときに偽なら止める。
fn run_eq<S: ActionSink>(
    mut tasks: Vec<EqTask<'_>>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    while let Some(task) = tasks.pop() {
        match task {
            EqTask::Scalar(holds) => {
                if !holds {
                    return Ok(false);
                }
            }
            EqTask::Range(left, right) => {
                // `scope::Range` は葉として比べる。部品からの構築の入口が
                // `types::scope` に無いので、内部の要素と byte を数えない
                // （計上の外の仕事。設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
                if left != right {
                    return Ok(false);
                }
            }
            EqTask::ConName(left, right) => {
                if !conname_eq(left, right, phase, meter)? {
                    return Ok(false);
                }
            }
            EqTask::Slots { left, right, next } => {
                let (Some(left_slot), Some(right_slot)) = (left.get(next), right.get(next)) else {
                    // 位置の数は呼ぶ側の腕で確かめてある。届かない腕である。
                    return Ok(false);
                };
                meter.work(phase, Operation::Node)?;
                // 続きを先に積み、位置の中の項を後に積む。項の比較を先に済ませる。
                let following = next.saturating_add(1);
                if following < left.len() {
                    tasks.push(EqTask::Slots {
                        left,
                        right,
                        next: following,
                    });
                }
                match (left_slot, right_slot) {
                    (None, None) => {}
                    (Some(left), Some(right)) => tasks.push(EqTask::Term(left, right)),
                    (None, Some(_)) | (Some(_), None) => return Ok(false),
                }
            }
            EqTask::Term(left, right) => {
                meter.work(phase, Operation::Node)?;
                if std::mem::discriminant(left) != std::mem::discriminant(right) {
                    return Ok(false);
                }
                match (left, right) {
                    (Term::Var(left), Term::Var(right)) => {
                        if left != right {
                            return Ok(false);
                        }
                    }
                    (Term::Integer(left), Term::Integer(right)) => {
                        if left != right {
                            return Ok(false);
                        }
                    }
                    (Term::Character(left), Term::Character(right)) => {
                        if left != right {
                            return Ok(false);
                        }
                    }
                    (Term::Float64(left), Term::Float64(right)) => {
                        if left != right {
                            return Ok(false);
                        }
                    }
                    (Term::Float32(left), Term::Float32(right)) => {
                        if left != right {
                            return Ok(false);
                        }
                    }
                    (
                        Term::Decimal {
                            coefficient: left_coefficient,
                            scale: left_scale,
                        },
                        Term::Decimal {
                            coefficient: right_coefficient,
                            scale: right_scale,
                        },
                    ) => {
                        if left_coefficient != right_coefficient || left_scale != right_scale {
                            return Ok(false);
                        }
                    }
                    (Term::Boolean(left), Term::Boolean(right)) => {
                        if left != right {
                            return Ok(false);
                        }
                    }
                    (Term::Unit, Term::Unit) => {}
                    (Term::String(left), Term::String(right)) => {
                        if !compare_bytes(left.as_bytes(), right.as_bytes(), phase, meter)? {
                            return Ok(false);
                        }
                    }
                    (Term::ListValue(left), Term::ListValue(right))
                    | (Term::SetValue(left), Term::SetValue(right)) => {
                        if left.len() != right.len() {
                            return Ok(false);
                        }
                        push_eq_slots(&mut tasks, left, right);
                    }
                    (Term::BytesValue(left), Term::BytesValue(right)) => {
                        if !compare_bytes(left, right, phase, meter)? {
                            return Ok(false);
                        }
                    }
                    (
                        Term::MapValue {
                            keys: left_keys,
                            values: left_values,
                        },
                        Term::MapValue {
                            keys: right_keys,
                            values: right_values,
                        },
                    ) => {
                        if left_keys.len() != right_keys.len()
                            || left_values.len() != right_values.len()
                        {
                            return Ok(false);
                        }
                        push_eq_slots(&mut tasks, left_values, right_values);
                        push_eq_slots(&mut tasks, left_keys, right_keys);
                    }
                    (
                        Term::DataValue {
                            constructor: left_constructor,
                            fields: left_fields,
                        },
                        Term::DataValue {
                            constructor: right_constructor,
                            fields: right_fields,
                        },
                    ) => {
                        if !conname_eq(left_constructor, right_constructor, phase, meter)? {
                            return Ok(false);
                        }
                        if left_fields.len() != right_fields.len() {
                            return Ok(false);
                        }
                        push_eq_slots(&mut tasks, left_fields, right_fields);
                    }
                    (Term::TargetValue(left), Term::TargetValue(right)) => {
                        // 対象の値は葉として比べる。部品からの構築の入口が
                        // `types::scope` に無いので、内部の要素と byte を数えない
                        // （計上の外の仕事。設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
                        if left != right {
                            return Ok(false);
                        }
                    }
                    (
                        Term::Field(left_reference, left_receiver),
                        Term::Field(right_reference, right_receiver),
                    ) => {
                        if left_reference != right_reference {
                            return Ok(false);
                        }
                        tasks.push(EqTask::Term(left_receiver, right_receiver));
                    }
                    (
                        Term::Measure(left_measure, left_argument),
                        Term::Measure(right_measure, right_argument),
                    ) => {
                        if left_measure != right_measure {
                            return Ok(false);
                        }
                        tasks.push(EqTask::Term(left_argument, right_argument));
                    }
                    (Term::Add(left_left, left_right), Term::Add(right_left, right_right)) => {
                        tasks.push(EqTask::Term(left_right, right_right));
                        tasks.push(EqTask::Term(left_left, right_left));
                    }
                    (Term::Neg(left), Term::Neg(right)) => tasks.push(EqTask::Term(left, right)),
                    (
                        Term::Scale(left_coefficient, left),
                        Term::Scale(right_coefficient, right),
                    ) => {
                        if left_coefficient != right_coefficient {
                            return Ok(false);
                        }
                        tasks.push(EqTask::Term(left, right));
                    }
                    (
                        Term::App {
                            head: left_head,
                            arguments: left_arguments,
                        },
                        Term::App {
                            head: right_head,
                            arguments: right_arguments,
                        },
                    ) => {
                        if left_head != right_head || left_arguments.len() != right_arguments.len()
                        {
                            return Ok(false);
                        }
                        push_eq_slots(&mut tasks, left_arguments, right_arguments);
                    }
                    // 構成子が違えば偽である。上の判別で構成子が同じことを確かめて
                    // いるので、この腕へは来ない。
                    _ => return Ok(false),
                }
            }
            EqTask::Pred(left, right) => {
                meter.work(phase, Operation::Node)?;
                if std::mem::discriminant(left) != std::mem::discriminant(right) {
                    return Ok(false);
                }
                match (left, right) {
                    (Pred::True, Pred::True) | (Pred::False, Pred::False) => {}
                    (Pred::Eq(left_left, left_right), Pred::Eq(right_left, right_right))
                    | (Pred::Le(left_left, left_right), Pred::Le(right_left, right_right))
                    | (Pred::Lt(left_left, left_right), Pred::Lt(right_left, right_right)) => {
                        tasks.push(EqTask::Term(left_right, right_right));
                        tasks.push(EqTask::Term(left_left, right_left));
                    }
                    (
                        Pred::ObsEq(left_sort, left_left, left_right),
                        Pred::ObsEq(right_sort, right_left, right_right),
                    ) => {
                        // sort は計上の外で比べる（data どうしは常に等しい）。
                        if left_sort != right_sort {
                            return Ok(false);
                        }
                        tasks.push(EqTask::Term(left_right, right_right));
                        tasks.push(EqTask::Term(left_left, right_left));
                    }
                    (
                        Pred::Compare {
                            sort: left_sort,
                            op: left_op,
                            left: left_left,
                            right: left_right,
                        },
                        Pred::Compare {
                            sort: right_sort,
                            op: right_op,
                            left: right_left,
                            right: right_right,
                        },
                    ) => {
                        if left_sort != right_sort || left_op != right_op {
                            return Ok(false);
                        }
                        tasks.push(EqTask::Term(left_right, right_right));
                        tasks.push(EqTask::Term(left_left, right_left));
                    }
                    (
                        Pred::FloatClass {
                            width: left_width,
                            class: left_class,
                            value: left_value,
                        },
                        Pred::FloatClass {
                            width: right_width,
                            class: right_class,
                            value: right_value,
                        },
                    ) => {
                        if left_width != right_width || left_class != right_class {
                            return Ok(false);
                        }
                        tasks.push(EqTask::Term(left_value, right_value));
                    }
                    (
                        Pred::DecimalRepresented(left_value),
                        Pred::DecimalRepresented(right_value),
                    ) => tasks.push(EqTask::Term(left_value, right_value)),
                    (
                        Pred::CharactersIn {
                            text: left_text,
                            lo: left_lo,
                            hi: left_hi,
                        },
                        Pred::CharactersIn {
                            text: right_text,
                            lo: right_lo,
                            hi: right_hi,
                        },
                    ) => {
                        // 文字の下端と上端は固定幅の欄なので、O(1) の等号で比べる。
                        // その結果の確認だけを、項の走査の後に回す（Lean の順）。
                        tasks.push(EqTask::Scalar(left_lo == right_lo && left_hi == right_hi));
                        tasks.push(EqTask::Term(left_text, right_text));
                    }
                    (
                        Pred::Member {
                            kind: left_kind,
                            value: left_value,
                            range: left_range,
                        },
                        Pred::Member {
                            kind: right_kind,
                            value: right_value,
                            range: right_range,
                        },
                    ) => {
                        if left_kind != right_kind {
                            return Ok(false);
                        }
                        tasks.push(EqTask::Range(left_range, right_range));
                        tasks.push(EqTask::Term(left_value, right_value));
                    }
                    (
                        Pred::ConstructorIs {
                            value: left_value,
                            constructor: left_constructor,
                        },
                        Pred::ConstructorIs {
                            value: right_value,
                            constructor: right_constructor,
                        },
                    ) => {
                        tasks.push(EqTask::ConName(left_constructor, right_constructor));
                        tasks.push(EqTask::Term(left_value, right_value));
                    }
                    (Pred::And(left_left, left_right), Pred::And(right_left, right_right))
                    | (Pred::Or(left_left, left_right), Pred::Or(right_left, right_right)) => {
                        tasks.push(EqTask::Pred(left_right, right_right));
                        tasks.push(EqTask::Pred(left_left, right_left));
                    }
                    (Pred::Not(left), Pred::Not(right)) => tasks.push(EqTask::Pred(left, right)),
                    // 構成子が違えば偽である。上の判別で構成子が同じことを確かめて
                    // いるので、この腕へは来ない。
                    _ => return Ok(false),
                }
            }
        }
    }
    Ok(true)
}

/// 位置の並びを一つの待ちとして積む。取り出すたびに一組だけ進めるので、
/// 早く偽になったときに残りの位置の組を数えずに積む仕事が起きない。
fn push_eq_slots<'a>(
    tasks: &mut Vec<EqTask<'a>>,
    left: &'a [Option<Term>],
    right: &'a [Option<Term>],
) {
    if !left.is_empty() {
        tasks.push(EqTask::Slots {
            left,
            right,
            next: 0,
        });
    }
}

/// 二つの byte 列を比べる。byte を一つ読むごとに `ReadByte` を二回、比べるごとに
/// `CompareByte` を一回数える。長さは O(1) で読み、長さが違えば byte を読まない。
fn compare_bytes<S: ActionSink>(
    left: &[u8],
    right: &[u8],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    if left.len() != right.len() {
        return Ok(false);
    }
    for (left, right) in left.iter().zip(right.iter()) {
        meter.work(phase, Operation::ReadByte)?;
        meter.work(phase, Operation::ReadByte)?;
        meter.work(phase, Operation::CompareByte)?;
        if left != right {
            return Ok(false);
        }
    }
    Ok(true)
}

/// 構成子の名前を比べる。宣言された名前どうしは束縛の番号を O(1) で比べ
/// （`BindingId` は固定幅の番号）、字面を持つ名前どうしは byte ごとに比べる。
/// 宣言された名前と字面の名前は、内部の形が違うので等しくない
/// （`ConName` の導出の等号と同じ）。
fn conname_eq<S: ActionSink>(
    left: &ConName,
    right: &ConName,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    match (left.binding(), right.binding()) {
        (Some(left), Some(right)) => Ok(left == right),
        (None, None) => {
            let left = left.text();
            let right = right.text();
            compare_bytes(left.as_bytes(), right.as_bytes(), phase, meter)
        }
        (Some(_), None) | (None, Some(_)) => Ok(false),
    }
}

// ---------------------------------------------------------------------------
// hash

/// FNV-1a の 64 ビットの hash。値は鍵の表の区分けにだけ使う。
struct FnvHasher {
    state: u64,
}

/// FNV-1a の 64 ビットの初期値。
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

/// FNV-1a の 64 ビットの素数。
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

impl FnvHasher {
    fn new() -> Self {
        Self { state: FNV_OFFSET }
    }
}

impl Hasher for FnvHasher {
    fn finish(&self) -> u64 {
        self.state
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.state = (self.state ^ u64::from(*byte)).wrapping_mul(FNV_PRIME);
        }
    }
}

/// hash の待ち。
enum HashTask<'a> {
    Term(&'a Term),
    Pred(&'a Pred),
    /// 位置の並び。`next` の位置から一つずつ進める。
    Slots {
        slots: &'a [Option<Term>],
        next: usize,
    },
}

/// 項の構成子の印。hash の値の先頭に書く。
fn term_tag(term: &Term) -> u8 {
    match term {
        Term::Var(..) => 0,
        Term::Integer(..) => 1,
        Term::Character(..) => 2,
        Term::Float64(..) => 3,
        Term::Float32(..) => 4,
        Term::Decimal { .. } => 5,
        Term::Boolean(..) => 6,
        Term::Unit => 7,
        Term::String(..) => 8,
        Term::ListValue(..) => 9,
        Term::BytesValue(..) => 10,
        Term::MapValue { .. } => 11,
        Term::SetValue(..) => 12,
        Term::DataValue { .. } => 13,
        Term::TargetValue(..) => 14,
        Term::Field(..) => 15,
        Term::Measure(..) => 16,
        Term::Add(..) => 17,
        Term::Neg(..) => 18,
        Term::Scale(..) => 19,
        // 記号の適用は今の印の後ろに足す（印の番号と列挙の順を保つ）。
        Term::App { .. } => 20,
    }
}

/// 述語の構成子の印。hash の値の先頭に書く。
fn pred_tag(pred: &Pred) -> u8 {
    match pred {
        Pred::True => 0,
        Pred::False => 1,
        Pred::Eq(..) => 2,
        Pred::Le(..) => 3,
        Pred::Lt(..) => 4,
        Pred::Compare { .. } => 5,
        Pred::FloatClass { .. } => 6,
        Pred::DecimalRepresented(..) => 7,
        Pred::CharactersIn { .. } => 8,
        Pred::Member { .. } => 9,
        Pred::ConstructorIs { .. } => 10,
        Pred::ObsEq(..) => 11,
        Pred::And(..) => 12,
        Pred::Or(..) => 13,
        Pred::Not(..) => 14,
    }
}

/// 位置の並びを一つの hash の待ちとして積む。取り出すたびに一つだけ進める。
fn push_hash_slots<'a>(tasks: &mut Vec<HashTask<'a>>, slots: &'a [Option<Term>]) {
    if !slots.is_empty() {
        tasks.push(HashTask::Slots { slots, next: 0 });
    }
}

/// byte 列を、長さと byte ごとの `ReadByte` を数えながら hash へ書く。
fn hash_bytes<S: ActionSink>(
    bytes: &[u8],
    hasher: &mut FnvHasher,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    hasher.write_usize(bytes.len());
    for byte in bytes {
        meter.work(phase, Operation::ReadByte)?;
        hasher.write_u8(*byte);
    }
    Ok(())
}

/// 構成子の名前を hash へ書く。宣言された名前は束縛の番号を書き、字面を持つ
/// 名前は byte ごとの `ReadByte` を数えながら書く（`conname_eq` と同じ区別）。
fn hash_conname<S: ActionSink>(
    name: &ConName,
    hasher: &mut FnvHasher,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    match name.binding() {
        Some(binding) => {
            hasher.write_u8(1);
            hasher.write_u32(binding.0);
        }
        None => {
            hasher.write_u8(2);
            let text = name.text();
            hash_bytes(text.as_bytes(), hasher, phase, meter)?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 複製と open

/// 位置の並びを持つ項の種類。
enum SlotsTarget<'a> {
    List(&'a [Option<Term>]),
    Set(&'a [Option<Term>]),
    App {
        head: &'a AppHead,
        arguments: &'a [Option<Term>],
    },
    Data {
        constructor: &'a ConName,
        fields: &'a [Option<Term>],
    },
    Map {
        keys: &'a [Option<Term>],
        values: &'a [Option<Term>],
    },
}

/// 項の組み直しの途中の節。左を写し終えた相手を持つか、位置の並びの続きを持つ。
enum TermFrame<'a> {
    Field(&'a FieldRef),
    Measure(&'a Measure),
    Neg,
    Scale(i128),
    AddLeft(&'a Term),
    AddRight(Term),
    Slots {
        target: SlotsTarget<'a>,
        next: usize,
        done_keys: Vec<Option<Term>>,
        done_values: Vec<Option<Term>>,
    },
}

/// 組み直しの次の段。子を訪ねるか、組み上がった項を返すかを持つ。
enum TermRebuildStep<'a> {
    Deliver(Term),
    Visit(TermFrame<'a>, &'a Term),
}

/// 項の組み直しの次の段。
enum TermWork<'a> {
    Visit(&'a Term),
    Deliver(Term),
}

/// 組み直しの段を次の仕事へ写し、子を訪ねる段なら枠を積む。
fn apply_term_step<'a>(step: TermRebuildStep<'a>, frames: &mut Vec<TermFrame<'a>>) -> TermWork<'a> {
    match step {
        TermRebuildStep::Deliver(term) => TermWork::Deliver(term),
        TermRebuildStep::Visit(frame, child) => {
            frames.push(frame);
            TermWork::Visit(child)
        }
    }
}

/// 項を組み直す。`opening` が `Some(term)` のときは `open` の置換を行い、
/// 番号 0 を `term` の複製へ、1 以上を一つ下げる。`None` のときは複製する。
fn rebuild_term<'a, S: ActionSink>(
    root: &'a Term,
    opening: Option<&'a Term>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    let mut frames: Vec<TermFrame<'a>> = Vec::new();
    let mut work = TermWork::Visit(root);
    loop {
        match work {
            TermWork::Visit(term) => {
                meter.work(phase, Operation::Node)?;
                match term {
                    Term::Var(value) => {
                        work = TermWork::Deliver(rebuild_var(value, opening, phase, meter)?);
                    }
                    Term::Integer(value) => {
                        meter.work(phase, Operation::Element)?;
                        work = TermWork::Deliver(Term::Integer(*value));
                    }
                    Term::Character(value) => {
                        meter.work(phase, Operation::Element)?;
                        work = TermWork::Deliver(Term::Character(*value));
                    }
                    Term::Float64(value) => {
                        meter.work(phase, Operation::Element)?;
                        work = TermWork::Deliver(Term::Float64(*value));
                    }
                    Term::Float32(value) => {
                        meter.work(phase, Operation::Element)?;
                        work = TermWork::Deliver(Term::Float32(*value));
                    }
                    Term::Decimal { coefficient, scale } => {
                        meter.work(phase, Operation::Element)?;
                        work = TermWork::Deliver(Term::Decimal {
                            coefficient: *coefficient,
                            scale: *scale,
                        });
                    }
                    Term::Boolean(value) => {
                        meter.work(phase, Operation::Element)?;
                        work = TermWork::Deliver(Term::Boolean(*value));
                    }
                    Term::Unit => {
                        meter.work(phase, Operation::Element)?;
                        work = TermWork::Deliver(Term::Unit);
                    }
                    Term::String(value) => {
                        meter.work(phase, Operation::Element)?;
                        work = TermWork::Deliver(Term::String(std::sync::Arc::clone(value)));
                    }
                    Term::BytesValue(value) => {
                        meter.work(phase, Operation::Element)?;
                        work = TermWork::Deliver(Term::BytesValue(std::sync::Arc::clone(value)));
                    }
                    Term::TargetValue(value) => {
                        meter.work(phase, Operation::Element)?;
                        // 対象の値は葉として写す。部品からの構築の入口が
                        // `types::scope` に無いので、内部の要素を数えない
                        // （計上の外の仕事。設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
                        work = TermWork::Deliver(Term::TargetValue(value.clone()));
                    }
                    Term::ListValue(items) => {
                        work = apply_term_step(
                            start_slots(SlotsTarget::List(items), phase, meter)?,
                            &mut frames,
                        );
                    }
                    Term::SetValue(items) => {
                        work = apply_term_step(
                            start_slots(SlotsTarget::Set(items), phase, meter)?,
                            &mut frames,
                        );
                    }
                    Term::App { head, arguments } => {
                        work = apply_term_step(
                            start_slots(SlotsTarget::App { head, arguments }, phase, meter)?,
                            &mut frames,
                        );
                    }
                    Term::MapValue { keys, values } => {
                        work = apply_term_step(
                            start_slots(SlotsTarget::Map { keys, values }, phase, meter)?,
                            &mut frames,
                        );
                    }
                    Term::DataValue {
                        constructor,
                        fields,
                    } => {
                        work = apply_term_step(
                            start_slots(
                                SlotsTarget::Data {
                                    constructor,
                                    fields,
                                },
                                phase,
                                meter,
                            )?,
                            &mut frames,
                        );
                    }
                    Term::Field(reference, receiver) => {
                        frames.push(TermFrame::Field(reference));
                        work = TermWork::Visit(receiver);
                    }
                    Term::Measure(measure, argument) => {
                        frames.push(TermFrame::Measure(measure));
                        work = TermWork::Visit(argument);
                    }
                    Term::Add(left, right) => {
                        frames.push(TermFrame::AddLeft(right));
                        work = TermWork::Visit(left);
                    }
                    Term::Neg(argument) => {
                        frames.push(TermFrame::Neg);
                        work = TermWork::Visit(argument);
                    }
                    Term::Scale(coefficient, argument) => {
                        frames.push(TermFrame::Scale(*coefficient));
                        work = TermWork::Visit(argument);
                    }
                }
            }
            TermWork::Deliver(term) => match frames.pop() {
                None => return Ok(term),
                Some(frame) => {
                    work =
                        apply_term_step(accept_term_frame(frame, term, phase, meter)?, &mut frames)
                }
            },
        }
    }
}

/// 変数の節を組み直す。`open` では番号 0 を `opening` の複製にし、1 以上を下げる。
fn rebuild_var<'a, S: ActionSink>(
    value: &'a TermVar,
    opening: Option<&'a Term>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    match (opening, value) {
        (Some(opening), TermVar::Bound(0)) => rebuild_term(opening, None, phase, meter),
        (Some(_), TermVar::Bound(index)) => {
            let shifted = index.checked_sub(1).ok_or(ProofStop::Malformed)?;
            meter.work(phase, Operation::Element)?;
            Ok(Term::Var(TermVar::Bound(shifted)))
        }
        _ => {
            meter.work(phase, Operation::Element)?;
            Ok(Term::Var(copy_var(value)))
        }
    }
}

/// 子の結果を受け取り、次の段を返す。
fn accept_term_frame<'a, S: ActionSink>(
    frame: TermFrame<'a>,
    term: Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<TermRebuildStep<'a>, ProofStop> {
    match frame {
        TermFrame::Field(reference) => {
            meter.work(phase, Operation::Element)?;
            Ok(TermRebuildStep::Deliver(Term::Field(
                copy_field_ref(reference),
                Box::new(term),
            )))
        }
        TermFrame::Measure(measure) => {
            meter.work(phase, Operation::Element)?;
            Ok(TermRebuildStep::Deliver(Term::Measure(
                copy_measure(measure),
                Box::new(term),
            )))
        }
        TermFrame::Neg => {
            meter.work(phase, Operation::Element)?;
            Ok(TermRebuildStep::Deliver(Term::Neg(Box::new(term))))
        }
        TermFrame::Scale(coefficient) => {
            meter.work(phase, Operation::Element)?;
            Ok(TermRebuildStep::Deliver(Term::Scale(
                coefficient,
                Box::new(term),
            )))
        }
        TermFrame::AddLeft(right) => Ok(TermRebuildStep::Visit(TermFrame::AddRight(term), right)),
        TermFrame::AddRight(left) => {
            meter.work(phase, Operation::Element)?;
            Ok(TermRebuildStep::Deliver(Term::Add(
                Box::new(left),
                Box::new(term),
            )))
        }
        TermFrame::Slots {
            target,
            next,
            mut done_keys,
            mut done_values,
        } => {
            push_slot_some(&target, next, &mut done_keys, &mut done_values, term);
            let next = next.checked_add(1).ok_or(ProofStop::Malformed)?;
            continue_slots(target, next, done_keys, done_values, phase, meter)
        }
    }
}

/// 位置の並びの残りの大きさを返す。対応は鍵と値の二つの並びを持つ。
fn slots_total(target: &SlotsTarget<'_>) -> Result<usize, ProofStop> {
    let total = match target {
        SlotsTarget::List(items)
        | SlotsTarget::Set(items)
        | SlotsTarget::App {
            arguments: items, ..
        } => items.len(),
        SlotsTarget::Data { fields, .. } => fields.len(),
        SlotsTarget::Map { keys, values } => keys
            .len()
            .checked_add(values.len())
            .ok_or(ProofStop::Malformed)?,
    };
    Ok(total)
}

/// 位置の並びを持つ節の組み直しを始める。位置の数の分の `Element` を、確保の前に数える。
fn start_slots<'a, S: ActionSink>(
    target: SlotsTarget<'a>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<TermRebuildStep<'a>, ProofStop> {
    let total = slots_total(&target)?;
    let total = u64::try_from(total).map_err(|_| ProofStop::Malformed)?;
    meter.work_many(phase, Operation::Element, total)?;
    let (keys_capacity, values_capacity) = match &target {
        SlotsTarget::Map { keys, values } => (keys.len(), values.len()),
        SlotsTarget::List(items)
        | SlotsTarget::Set(items)
        | SlotsTarget::App {
            arguments: items, ..
        } => (0, items.len()),
        SlotsTarget::Data { fields, .. } => (0, fields.len()),
    };
    let done_keys = Vec::with_capacity(keys_capacity);
    let done_values = Vec::with_capacity(values_capacity);
    continue_slots(target, 0, done_keys, done_values, phase, meter)
}

/// 位置の並びの次の位置を調べる。`None` は位置が無いこと、`Some(None)` は
/// 値を項として表していない位置、`Some(Some(term))` は子を訪ねる位置である。
fn continue_slots<'a, S: ActionSink>(
    target: SlotsTarget<'a>,
    mut next: usize,
    mut done_keys: Vec<Option<Term>>,
    mut done_values: Vec<Option<Term>>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<TermRebuildStep<'a>, ProofStop> {
    loop {
        match slot_at(&target, next) {
            None => {
                meter.work(phase, Operation::Element)?;
                return Ok(TermRebuildStep::Deliver(finish_slots(
                    target,
                    done_keys,
                    done_values,
                )));
            }
            Some(None) => {
                push_slot_none(&target, next, &mut done_keys, &mut done_values);
                next = next.checked_add(1).ok_or(ProofStop::Malformed)?;
            }
            Some(Some(term)) => {
                return Ok(TermRebuildStep::Visit(
                    TermFrame::Slots {
                        target,
                        next,
                        done_keys,
                        done_values,
                    },
                    term,
                ));
            }
        }
    }
}

/// 位置の並びの `index` 番目を返す。対応は鍵の後ろに値が続く。
fn slot_at<'a>(target: &SlotsTarget<'a>, index: usize) -> Option<&'a Option<Term>> {
    match target {
        SlotsTarget::List(items)
        | SlotsTarget::Set(items)
        | SlotsTarget::App {
            arguments: items, ..
        } => items.get(index),
        SlotsTarget::Data { fields, .. } => fields.get(index),
        SlotsTarget::Map { keys, values } => match keys.get(index) {
            Some(slot) => Some(slot),
            None => {
                let offset = index.checked_sub(keys.len())?;
                values.get(offset)
            }
        },
    }
}

/// 表していない位置を、対応する並びの末尾へ足す。
fn push_slot_none(
    target: &SlotsTarget<'_>,
    index: usize,
    done_keys: &mut Vec<Option<Term>>,
    done_values: &mut Vec<Option<Term>>,
) {
    match target {
        SlotsTarget::Map { keys, .. } if index < keys.len() => done_keys.push(None),
        SlotsTarget::List(_)
        | SlotsTarget::Set(_)
        | SlotsTarget::App { .. }
        | SlotsTarget::Data { .. }
        | SlotsTarget::Map { .. } => done_values.push(None),
    }
}

/// 組み上がった子を、対応する並びの末尾へ足す。
fn push_slot_some(
    target: &SlotsTarget<'_>,
    index: usize,
    done_keys: &mut Vec<Option<Term>>,
    done_values: &mut Vec<Option<Term>>,
    term: Term,
) {
    match target {
        SlotsTarget::Map { keys, .. } if index < keys.len() => done_keys.push(Some(term)),
        SlotsTarget::List(_)
        | SlotsTarget::Set(_)
        | SlotsTarget::App { .. }
        | SlotsTarget::Data { .. }
        | SlotsTarget::Map { .. } => done_values.push(Some(term)),
    }
}

/// 位置の並びを、元の項の種類へ組み直す。
fn finish_slots(
    target: SlotsTarget<'_>,
    done_keys: Vec<Option<Term>>,
    done_values: Vec<Option<Term>>,
) -> Term {
    match target {
        SlotsTarget::List(_) => Term::ListValue(done_values),
        SlotsTarget::Set(_) => Term::SetValue(done_values),
        // 記号と署名は計上の外で写す（対象の値の葉と同じく、Lean の記号の表の写しである）。
        SlotsTarget::App { head, .. } => Term::App {
            head: Box::new(head.clone()),
            arguments: done_values,
        },
        SlotsTarget::Data { constructor, .. } => Term::DataValue {
            // 構成子の名前は不変の字面を共有するので、写しは O(1) である。
            constructor: constructor.clone(),
            fields: done_values,
        },
        SlotsTarget::Map { .. } => Term::MapValue {
            keys: done_keys,
            values: done_values,
        },
    }
}

/// 述語の組み直しの途中の節。
enum PredFrame<'a> {
    AndLeft(&'a Pred),
    OrLeft(&'a Pred),
    AndRight(Pred),
    OrRight(Pred),
    Not,
}

/// 述語を組み直す。`opening` の扱いは `rebuild_term` と同じである。
pub(super) fn rebuild_pred<'a, S: ActionSink>(
    root: &'a Pred,
    opening: Option<&'a Term>,
    projections: Option<&super::query::VarSorts>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    enum Work<'a> {
        Visit(&'a Pred),
        Deliver(Pred),
    }

    let integer_term = |term, meter: &mut StepMeter<'_, S>| match projections {
        Some(sorts) => super::projection::integer_term(term, sorts, phase, meter),
        None => rebuild_term(term, opening, phase, meter),
    };
    let mut frames: Vec<PredFrame<'a>> = Vec::new();
    let mut work = Work::Visit(root);
    loop {
        match work {
            Work::Visit(pred) => {
                meter.work(phase, Operation::Node)?;
                match pred {
                    Pred::True => {
                        meter.work(phase, Operation::Element)?;
                        work = Work::Deliver(Pred::True);
                    }
                    Pred::False => {
                        meter.work(phase, Operation::Element)?;
                        work = Work::Deliver(Pred::False);
                    }
                    Pred::Eq(left, right) => {
                        let left = integer_term(left, meter)?;
                        let right = integer_term(right, meter)?;
                        meter.work(phase, Operation::Element)?;
                        work = Work::Deliver(Pred::Eq(left, right));
                    }
                    Pred::Le(left, right) => {
                        let left = integer_term(left, meter)?;
                        let right = integer_term(right, meter)?;
                        meter.work(phase, Operation::Element)?;
                        work = Work::Deliver(Pred::Le(left, right));
                    }
                    Pred::Lt(left, right) => {
                        let left = integer_term(left, meter)?;
                        let right = integer_term(right, meter)?;
                        meter.work(phase, Operation::Element)?;
                        work = Work::Deliver(Pred::Lt(left, right));
                    }
                    Pred::Compare {
                        sort,
                        op,
                        left,
                        right,
                    } => {
                        let left = rebuild_term(left, opening, phase, meter)?;
                        let right = rebuild_term(right, opening, phase, meter)?;
                        meter.work(phase, Operation::Element)?;
                        work = Work::Deliver(Pred::Compare {
                            sort: copy_sort(sort),
                            op: copy_comparison(op),
                            left,
                            right,
                        });
                    }
                    Pred::FloatClass {
                        width,
                        class,
                        value,
                    } => {
                        let value = rebuild_term(value, opening, phase, meter)?;
                        meter.work(phase, Operation::Element)?;
                        work = Work::Deliver(Pred::FloatClass {
                            width: copy_width(width),
                            class: copy_class(class),
                            value,
                        });
                    }
                    Pred::DecimalRepresented(value) => {
                        let value = rebuild_term(value, opening, phase, meter)?;
                        meter.work(phase, Operation::Element)?;
                        work = Work::Deliver(Pred::DecimalRepresented(value));
                    }
                    Pred::CharactersIn { text, lo, hi } => {
                        let text = rebuild_term(text, opening, phase, meter)?;
                        meter.work(phase, Operation::Element)?;
                        work = Work::Deliver(Pred::CharactersIn {
                            text,
                            lo: *lo,
                            hi: *hi,
                        });
                    }
                    Pred::Member { kind, value, range } => {
                        let value = rebuild_term(value, opening, phase, meter)?;
                        meter.work(phase, Operation::Element)?;
                        work = Work::Deliver(Pred::Member {
                            kind: *kind,
                            value,
                            // 範囲は葉として写す。部品からの構築の入口が
                            // `types::scope` に無いので、内部の要素と byte を数えない
                            // （計上の外の仕事。設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
                            range: range.clone(),
                        });
                    }
                    Pred::ObsEq(sort, left, right) => {
                        let left = rebuild_term(left, opening, phase, meter)?;
                        let right = rebuild_term(right, opening, phase, meter)?;
                        meter.work(phase, Operation::Element)?;
                        // sort は計上の外で写す（`Compare` の sort と同じ）。
                        work = Work::Deliver(Pred::ObsEq(sort.clone(), left, right));
                    }
                    Pred::ConstructorIs { value, constructor } => {
                        let value = rebuild_term(value, opening, phase, meter)?;
                        meter.work(phase, Operation::Element)?;
                        work = Work::Deliver(Pred::ConstructorIs {
                            value,
                            // 構成子の名前は不変の字面を共有するので、写しは O(1) である。
                            constructor: constructor.clone(),
                        });
                    }
                    Pred::And(left, right) => {
                        frames.push(PredFrame::AndLeft(right));
                        work = Work::Visit(left);
                    }
                    Pred::Or(left, right) => {
                        frames.push(PredFrame::OrLeft(right));
                        work = Work::Visit(left);
                    }
                    Pred::Not(argument) => {
                        frames.push(PredFrame::Not);
                        work = Work::Visit(argument);
                    }
                }
            }
            Work::Deliver(pred) => match frames.pop() {
                None => return Ok(pred),
                Some(PredFrame::AndLeft(right)) => {
                    frames.push(PredFrame::AndRight(pred));
                    work = Work::Visit(right);
                }
                Some(PredFrame::OrLeft(right)) => {
                    frames.push(PredFrame::OrRight(pred));
                    work = Work::Visit(right);
                }
                Some(PredFrame::AndRight(left)) => {
                    meter.work(phase, Operation::Element)?;
                    work = Work::Deliver(Pred::And(Box::new(left), Box::new(pred)));
                }
                Some(PredFrame::OrRight(left)) => {
                    meter.work(phase, Operation::Element)?;
                    work = Work::Deliver(Pred::Or(Box::new(left), Box::new(pred)));
                }
                Some(PredFrame::Not) => {
                    meter.work(phase, Operation::Element)?;
                    work = Work::Deliver(Pred::Not(Box::new(pred)));
                }
            },
        }
    }
}

// ---------------------------------------------------------------------------
// 大きさ

/// 大きさの待ち。述語の節・項の節・位置を持つ。
enum SizeTask<'a> {
    Pred(&'a Pred),
    Term(&'a Term),
    /// 位置の並び。`next` の位置から一つずつ進める。
    Slots {
        slots: &'a [Option<Term>],
        next: usize,
    },
}

/// 述語の子を待ちへ積む。
fn push_size_pred<'a>(tasks: &mut Vec<SizeTask<'a>>, pred: &'a Pred) {
    match pred {
        Pred::True | Pred::False => {}
        Pred::Eq(left, right)
        | Pred::Le(left, right)
        | Pred::Lt(left, right)
        | Pred::ObsEq(_, left, right) => {
            tasks.push(SizeTask::Term(right));
            tasks.push(SizeTask::Term(left));
        }
        Pred::Compare { left, right, .. } => {
            tasks.push(SizeTask::Term(right));
            tasks.push(SizeTask::Term(left));
        }
        Pred::FloatClass { value, .. }
        | Pred::DecimalRepresented(value)
        | Pred::CharactersIn { text: value, .. }
        | Pred::Member { value, .. }
        | Pred::ConstructorIs { value, .. } => tasks.push(SizeTask::Term(value)),
        Pred::And(left, right) | Pred::Or(left, right) => {
            tasks.push(SizeTask::Pred(right));
            tasks.push(SizeTask::Pred(left));
        }
        Pred::Not(argument) => tasks.push(SizeTask::Pred(argument)),
    }
}

/// 項の子を待ちへ積む。位置は `None` も一つの位置として積む。
fn push_size_term<'a>(tasks: &mut Vec<SizeTask<'a>>, term: &'a Term) {
    match term {
        Term::ListValue(items)
        | Term::SetValue(items)
        | Term::App {
            arguments: items, ..
        } => push_size_slots(tasks, items),
        Term::MapValue { keys, values } => {
            push_size_slots(tasks, values);
            push_size_slots(tasks, keys);
        }
        Term::DataValue { fields, .. } => push_size_slots(tasks, fields),
        Term::Field(_, receiver) | Term::Measure(_, receiver) | Term::Neg(receiver) => {
            tasks.push(SizeTask::Term(receiver));
        }
        Term::Scale(_, receiver) => tasks.push(SizeTask::Term(receiver)),
        Term::Add(left, right) => {
            tasks.push(SizeTask::Term(right));
            tasks.push(SizeTask::Term(left));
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

/// 位置の並びを一つの大きさの待ちとして積む。取り出すたびに一つだけ進める。
fn push_size_slots<'a>(tasks: &mut Vec<SizeTask<'a>>, slots: &'a [Option<Term>]) {
    if !slots.is_empty() {
        tasks.push(SizeTask::Slots { slots, next: 0 });
    }
}

// ---------------------------------------------------------------------------
// sort の検査

/// sort の待ち。`Term::sort_checked` と同じ順に子を訪ねる。
enum SortTask<'a> {
    Visit(&'a Term),
    Expect(&'a Term, Sort),
    Check(Sort),
    Push(Sort),
    Field(&'a FieldRef),
}

/// 項の sort を、計上しながら引く。誤りは `Ok(Err(...))` で返す。
pub(super) fn term_sort<S: ActionSink>(
    term: &Term,
    ctx: &dyn SortCtx,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Result<Sort, SortError>, ProofStop> {
    let mut tasks = vec![SortTask::Visit(term)];
    let mut sorts: Vec<Sort> = Vec::new();
    while let Some(task) = tasks.pop() {
        match task {
            SortTask::Visit(term) => {
                meter.work(phase, Operation::Node)?;
                match term {
                    Term::Var(TermVar::Bound(index)) => match ctx.bound(*index) {
                        Some(sort) => sorts.push(sort),
                        None => return Ok(Err(SortError::UnboundVar(TermVar::Bound(*index)))),
                    },
                    Term::Var(TermVar::Local(id)) => match ctx.local(*id) {
                        Some(sort) => sorts.push(sort),
                        None => return Ok(Err(SortError::UnboundVar(TermVar::Local(*id)))),
                    },
                    Term::Var(TermVar::ArgSlot { call, index }) => {
                        match ctx.arg_slot(*call, *index) {
                            Some(sort) => sorts.push(sort),
                            None => {
                                return Ok(Err(SortError::UnboundVar(TermVar::ArgSlot {
                                    call: *call,
                                    index: *index,
                                })));
                            }
                        }
                    }
                    Term::Integer(_) => sorts.push(Sort::Integer),
                    Term::Character(_) => sorts.push(Sort::Character),
                    Term::Float64(_) => sorts.push(Sort::Float64),
                    Term::Float32(_) => sorts.push(Sort::Float32),
                    Term::Decimal { .. } => sorts.push(Sort::Decimal),
                    Term::Boolean(_) => sorts.push(Sort::Boolean),
                    Term::Unit => sorts.push(Sort::Unit),
                    Term::String(_) => sorts.push(Sort::String),
                    Term::ListValue(_) => {
                        if let Err(error) = check_references(term, ctx, phase, meter)? {
                            return Ok(Err(error));
                        }
                        sorts.push(Sort::List);
                    }
                    Term::BytesValue(_) => sorts.push(Sort::Bytes),
                    Term::MapValue { .. } => {
                        if let Err(error) = check_references(term, ctx, phase, meter)? {
                            return Ok(Err(error));
                        }
                        sorts.push(Sort::Map);
                    }
                    Term::SetValue(_) => {
                        if let Err(error) = check_references(term, ctx, phase, meter)? {
                            return Ok(Err(error));
                        }
                        sorts.push(Sort::Set);
                    }
                    Term::DataValue { .. } => {
                        if let Err(error) = check_references(term, ctx, phase, meter)? {
                            return Ok(Err(error));
                        }
                        sorts.push(Sort::Data);
                    }
                    Term::TargetValue(target) => sorts.push(Sort::Target(target.kind())),
                    Term::Field(reference, receiver) => {
                        tasks.push(SortTask::Field(reference));
                        tasks.push(SortTask::Expect(receiver, Sort::Data));
                    }
                    Term::Measure(measure, argument) => {
                        tasks.push(SortTask::Push(Sort::Integer));
                        tasks.push(SortTask::Expect(argument, measure_input(measure)));
                    }
                    Term::Add(left, right) => {
                        tasks.push(SortTask::Push(Sort::Integer));
                        tasks.push(SortTask::Expect(right, Sort::Integer));
                        tasks.push(SortTask::Expect(left, Sort::Integer));
                    }
                    Term::Neg(argument) | Term::Scale(_, argument) => {
                        tasks.push(SortTask::Push(Sort::Integer));
                        tasks.push(SortTask::Expect(argument, Sort::Integer));
                    }
                    Term::App { head, arguments } => {
                        if let Err(error) = check_references(term, ctx, phase, meter)? {
                            return Ok(Err(error));
                        }
                        if !crate::types::refine::symbol_sig_ok(&head.symbol, &head.sig)
                            || head.sig.arguments.len() != arguments.len()
                        {
                            return Ok(Err(SortError::NoSort));
                        }
                        let result = match &head.sig.result {
                            crate::types::refine::SortSlot::Fixed(sort) => sort.clone(),
                            crate::types::refine::SortSlot::TVar(_)
                            | crate::types::refine::SortSlot::Unobserved => {
                                return Ok(Err(SortError::NoSort));
                            }
                        };
                        // 引数の sort は、参照の検査で既に数えた項を二度数えないよう、
                        // 計上のない sort の検査で確かめる（数えの規則を変えない）。
                        for (slot, argument) in head.sig.arguments.iter().zip(arguments.iter()) {
                            match (slot, argument) {
                                (
                                    crate::types::refine::SortSlot::Fixed(expected),
                                    Some(argument),
                                ) => match argument.sort_result(ctx) {
                                    Ok(found) if found == *expected => {}
                                    Ok(found) => {
                                        return Ok(Err(SortError::Mismatch {
                                            expected: expected.clone(),
                                            found,
                                        }));
                                    }
                                    Err(error) => return Ok(Err(error)),
                                },
                                (_, Some(argument)) => {
                                    if let Err(error) = argument.sort_result(ctx) {
                                        return Ok(Err(error));
                                    }
                                }
                                (_, None) => {}
                            }
                        }
                        sorts.push(result);
                    }
                }
            }
            SortTask::Expect(term, expected) => {
                tasks.push(SortTask::Check(expected));
                tasks.push(SortTask::Visit(term));
            }
            SortTask::Check(expected) => {
                let found = match sorts.pop() {
                    Some(sort) => sort,
                    None => return Ok(Err(SortError::NoSort)),
                };
                if found != expected {
                    return Ok(Err(SortError::Mismatch { expected, found }));
                }
            }
            SortTask::Push(sort) => sorts.push(sort),
            SortTask::Field(reference) => sorts.push(copy_sort(&reference.result)),
        }
    }
    match sorts.pop() {
        Some(sort) => Ok(Ok(sort)),
        None => Ok(Err(SortError::NoSort)),
    }
}

/// 参照の検査の待ち。項と、位置の並びの続きを持つ。
enum ReferenceTask<'a> {
    Term(&'a Term),
    /// 位置の並び。`next` の位置から一つずつ進める。
    Slots {
        slots: &'a [Option<Term>],
        next: usize,
    },
}

/// 項が参照する変数が文脈にあることを、計上しながら確かめる。
fn check_references<S: ActionSink>(
    term: &Term,
    ctx: &dyn SortCtx,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Result<(), SortError>, ProofStop> {
    let mut pending: Vec<ReferenceTask<'_>> = vec![ReferenceTask::Term(term)];
    while let Some(task) = pending.pop() {
        let term = match task {
            ReferenceTask::Slots { slots, next } => {
                // 位置を一つ進めるごとに一節点として数える（`pred_size` と同じ数え方）。
                // 中身の無い位置だけの列でも、幅に比例する仕事を数えずに辿らない。
                meter.work(phase, Operation::Node)?;
                let Some(slot) = slots.get(next) else {
                    // 位置の数は積むときに確かめてある。届かない腕である。
                    return Ok(Err(SortError::NoSort));
                };
                // 続きを先に積み、位置の中の項を後に積む。項の訪問を先に済ませる。
                let following = next.saturating_add(1);
                if following < slots.len() {
                    pending.push(ReferenceTask::Slots {
                        slots,
                        next: following,
                    });
                }
                match slot {
                    None => continue,
                    Some(term) => term,
                }
            }
            ReferenceTask::Term(term) => term,
        };
        meter.work(phase, Operation::Node)?;
        match term {
            // 位置の中の変数には sort を求めず、参照できること（Lean の `Ctx.Readable`）
            // だけを確かめる。数える仕事は変数一つにつき一節点のままである。
            Term::Var(var) => {
                if !ctx.readable(var) {
                    return Ok(Err(SortError::UnboundVar(var.clone())));
                }
            }
            Term::Field(_, receiver)
            | Term::Measure(_, receiver)
            | Term::Neg(receiver)
            | Term::Scale(_, receiver) => pending.push(ReferenceTask::Term(receiver)),
            Term::Add(left, right) => {
                pending.push(ReferenceTask::Term(right));
                pending.push(ReferenceTask::Term(left));
            }
            Term::ListValue(items)
            | Term::SetValue(items)
            | Term::App {
                arguments: items, ..
            } => push_reference_slots(&mut pending, items),
            Term::DataValue { fields, .. } => push_reference_slots(&mut pending, fields),
            Term::MapValue { keys, values } => {
                push_reference_slots(&mut pending, values);
                push_reference_slots(&mut pending, keys);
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
    Ok(Ok(()))
}

/// 位置の並びを一つの参照の検査の待ちとして積む。取り出すたびに一つだけ進める。
fn push_reference_slots<'a>(pending: &mut Vec<ReferenceTask<'a>>, slots: &'a [Option<Term>]) {
    if !slots.is_empty() {
        pending.push(ReferenceTask::Slots { slots, next: 0 });
    }
}

/// 項が `expected` の sort を持つことを、計上しながら確かめる。
fn expect_sort<S: ActionSink>(
    term: &Term,
    expected: Sort,
    ctx: &dyn SortCtx,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Result<(), SortError>, ProofStop> {
    let found = match term_sort(term, ctx, phase, meter)? {
        Ok(found) => found,
        Err(error) => return Ok(Err(error)),
    };
    if found != expected {
        return Ok(Err(SortError::Mismatch { expected, found }));
    }
    Ok(Ok(()))
}

// ---------------------------------------------------------------------------
// 欄の写しと小さな規則

/// 変数の形を写す。
fn copy_var(value: &TermVar) -> TermVar {
    match value {
        TermVar::Bound(index) => TermVar::Bound(*index),
        TermVar::Local(id) => TermVar::Local(*id),
        TermVar::ArgSlot { call, index } => TermVar::ArgSlot {
            call: *call,
            index: *index,
        },
    }
}

/// sort を写す。`Sort` は固定幅の欄だけを持つ。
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

/// 比較の種類を写す。
fn copy_comparison(op: &Comparison) -> Comparison {
    match op {
        Comparison::Eq => Comparison::Eq,
        Comparison::Ne => Comparison::Ne,
        Comparison::Lt => Comparison::Lt,
        Comparison::Le => Comparison::Le,
        Comparison::Gt => Comparison::Gt,
        Comparison::Ge => Comparison::Ge,
    }
}

/// measure を写す。
fn copy_measure(measure: &Measure) -> Measure {
    match measure {
        Measure::StringBytes => Measure::StringBytes,
        Measure::StringCharacters => Measure::StringCharacters,
        Measure::ListLength => Measure::ListLength,
        Measure::BytesLength => Measure::BytesLength,
        Measure::MapSize => Measure::MapSize,
        Measure::SetSize => Measure::SetSize,
        Measure::CharacterCode => Measure::CharacterCode,
    }
}

/// 浮動小数点数の幅を写す。
fn copy_width(width: &FloatWidth) -> FloatWidth {
    match width {
        FloatWidth::Binary32 => FloatWidth::Binary32,
        FloatWidth::Binary64 => FloatWidth::Binary64,
    }
}

/// 浮動小数点数の分類を写す。
fn copy_class(class: &FloatClass) -> FloatClass {
    match class {
        FloatClass::Finite => FloatClass::Finite,
        FloatClass::Nan => FloatClass::Nan,
        FloatClass::PositiveInfinity => FloatClass::PositiveInfinity,
        FloatClass::NegativeInfinity => FloatClass::NegativeInfinity,
        FloatClass::PositiveZero => FloatClass::PositiveZero,
        FloatClass::NegativeZero => FloatClass::NegativeZero,
    }
}

/// 欄の参照を写す。`FieldRef` は固定幅の欄だけを持つ。
fn copy_field_ref(reference: &FieldRef) -> FieldRef {
    FieldRef {
        owner: reference.owner,
        constructor: reference.constructor,
        position: reference.position,
        result: copy_sort(&reference.result),
    }
}

/// measure が引数に取る sort（`Measure::input` と同じ規則）。
fn measure_input(measure: &Measure) -> Sort {
    match measure {
        Measure::StringBytes | Measure::StringCharacters => Sort::String,
        Measure::ListLength => Sort::List,
        Measure::BytesLength => Sort::Bytes,
        Measure::MapSize => Sort::Map,
        Measure::SetSize => Sort::Set,
        Measure::CharacterCode => Sort::Character,
    }
}

/// 浮動小数点数の幅に対応する sort（`FloatWidth::sort` と同じ規則）。
fn width_sort(width: &FloatWidth) -> Sort {
    match width {
        FloatWidth::Binary32 => Sort::Float32,
        FloatWidth::Binary64 => Sort::Float64,
    }
}

/// `Comparison.Allowed` と同じ規則。
fn comparison_allowed(op: &Comparison, sort: &Sort) -> bool {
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

#[cfg(test)]
mod tests {
    // 項と述語の計上する操作を確かめる。テストの失敗は panic で表す
    // （AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::base::{BindingId, NodeId};
    use crate::proof::steps::{Action, ActionLog, Cleanup, NoRecord, with_meter};
    use crate::types::refine::ValueEnv;
    use std::sync::Arc;

    const PHASE: Phase = Phase::CheckCertificate;

    fn var(index: u32) -> Term {
        Term::Var(TermVar::Bound(index))
    }

    fn int(value: i128) -> Term {
        Term::Integer(value)
    }

    fn add(left: Term, right: Term) -> Term {
        Term::Add(Box::new(left), Box::new(right))
    }

    fn text(value: &str) -> Term {
        Term::String(Arc::from(value))
    }

    fn bytes(value: &[u8]) -> Term {
        Term::BytesValue(Arc::from(value))
    }

    fn empty_name_data() -> Term {
        Term::DataValue {
            constructor: ConName::empty(),
            fields: vec![None],
        }
    }

    fn declared_data(binding: u32) -> Term {
        Term::DataValue {
            constructor: ConName::declared(BindingId(binding)),
            fields: vec![None, Some(int(2))],
        }
    }

    fn field(reference: &FieldRef, receiver: Term) -> Term {
        Term::Field(copy_field_ref(reference), Box::new(receiver))
    }

    fn sample_field(position: u32) -> FieldRef {
        FieldRef {
            owner: BindingId(1),
            constructor: BindingId(2),
            position,
            result: Sort::Integer,
        }
    }

    fn path_target(path: &str) -> Term {
        Term::TargetValue(scope::Target::Path(scope::Path::parse(path).unwrap()))
    }

    /// sort の検査の文脈。型の中の束縛・本体の局所・呼び出しの引数の三つを答える。
    struct TestCtx {
        bounds: Vec<Option<Sort>>,
        locals: Vec<(BindingId, Sort)>,
        args: Vec<(NodeId, u32, Sort)>,
    }

    impl TestCtx {
        fn empty() -> Self {
            Self {
                bounds: Vec::new(),
                locals: Vec::new(),
                args: Vec::new(),
            }
        }

        fn with_bounds(bounds: Vec<Option<Sort>>) -> Self {
            Self {
                bounds,
                locals: Vec::new(),
                args: Vec::new(),
            }
        }
    }

    impl SortCtx for TestCtx {
        fn bound(&self, index: u32) -> Option<Sort> {
            usize::try_from(index)
                .ok()
                .and_then(|slot| self.bounds.get(slot))
                .and_then(|sort| sort.clone())
        }

        fn local(&self, id: BindingId) -> Option<Sort> {
            self.locals
                .iter()
                .find(|(other, _)| *other == id)
                .map(|(_, sort)| sort.clone())
        }

        fn arg_slot(&self, call: NodeId, index: u32) -> Option<Sort> {
            self.args
                .iter()
                .find(|(other_call, other_index, _)| *other_call == call && *other_index == index)
                .map(|(_, _, sort)| sort.clone())
        }
    }

    /// 述語の節と位置の数を、実装と別の走査で数える。
    fn count_nodes(pred: &Pred) -> u64 {
        enum Task<'a> {
            Pred(&'a Pred),
            Term(&'a Term),
            Slot(&'a Option<Term>),
        }
        let mut tasks = vec![Task::Pred(pred)];
        let mut count = 0_u64;
        while let Some(task) = tasks.pop() {
            count += 1;
            match task {
                Task::Pred(pred) => match pred {
                    Pred::True | Pred::False => {}
                    Pred::Eq(left, right)
                    | Pred::Le(left, right)
                    | Pred::Lt(left, right)
                    | Pred::ObsEq(_, left, right) => {
                        tasks.push(Task::Term(right));
                        tasks.push(Task::Term(left));
                    }
                    Pred::Compare { left, right, .. } => {
                        tasks.push(Task::Term(right));
                        tasks.push(Task::Term(left));
                    }
                    Pred::FloatClass { value, .. }
                    | Pred::DecimalRepresented(value)
                    | Pred::CharactersIn { text: value, .. }
                    | Pred::Member { value, .. }
                    | Pred::ConstructorIs { value, .. } => tasks.push(Task::Term(value)),
                    Pred::And(left, right) | Pred::Or(left, right) => {
                        tasks.push(Task::Pred(right));
                        tasks.push(Task::Pred(left));
                    }
                    Pred::Not(argument) => tasks.push(Task::Pred(argument)),
                },
                Task::Term(term) => match term {
                    Term::ListValue(items)
                    | Term::SetValue(items)
                    | Term::App {
                        arguments: items, ..
                    } => {
                        for slot in items.iter().rev() {
                            tasks.push(Task::Slot(slot));
                        }
                    }
                    Term::MapValue { keys, values } => {
                        for slot in values.iter().rev() {
                            tasks.push(Task::Slot(slot));
                        }
                        for slot in keys.iter().rev() {
                            tasks.push(Task::Slot(slot));
                        }
                    }
                    Term::DataValue { fields, .. } => {
                        for slot in fields.iter().rev() {
                            tasks.push(Task::Slot(slot));
                        }
                    }
                    Term::Field(_, receiver)
                    | Term::Measure(_, receiver)
                    | Term::Neg(receiver)
                    | Term::Scale(_, receiver) => tasks.push(Task::Term(receiver)),
                    Term::Add(left, right) => {
                        tasks.push(Task::Term(right));
                        tasks.push(Task::Term(left));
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
                },
                Task::Slot(slot) => {
                    if let Some(term) = slot {
                        tasks.push(Task::Term(term));
                    }
                }
            }
        }
        count
    }

    /// sort の検査の表の行。名前・述語・文脈の束縛・期待する結果。
    type SortRow = (&'static str, Pred, Vec<Option<Sort>>, Result<(), SortError>);

    // 計上する等号・hash・複製・open・大きさ・sort の検査が、計上しない版
    // （`==`・`Term::bind`・`Pred::check_sorts`）と同じ結果を返す契約を守る。
    #[test]
    fn counted_ops_match_uncounted() {
        let term_rows = vec![
            ("equal_add", add(int(1), int(2)), add(int(1), int(2)), true),
            ("different_integer", int(1), int(2), false),
            ("different_constructor", int(1), var(0), false),
            ("equal_var", var(3), var(3), true),
            ("different_var", var(3), var(4), false),
            ("equal_string", text("abc"), text("abc"), true),
            ("different_string", text("abc"), text("abd"), false),
            ("string_prefix", text("ab"), text("abc"), false),
            ("equal_bytes", bytes(&[1, 2, 3]), bytes(&[1, 2, 3]), true),
            (
                "different_bytes",
                bytes(&[1, 2, 3]),
                bytes(&[1, 2, 4]),
                false,
            ),
            (
                "equal_list",
                Term::ListValue(vec![None, Some(int(1))]),
                Term::ListValue(vec![None, Some(int(1))]),
                true,
            ),
            (
                "different_list_none",
                Term::ListValue(vec![None]),
                Term::ListValue(vec![Some(int(0))]),
                false,
            ),
            (
                "different_list_length",
                Term::ListValue(Vec::new()),
                Term::ListValue(vec![None]),
                false,
            ),
            (
                "equal_map",
                Term::MapValue {
                    keys: vec![Some(text("k"))],
                    values: vec![None],
                },
                Term::MapValue {
                    keys: vec![Some(text("k"))],
                    values: vec![None],
                },
                true,
            ),
            (
                "equal_set",
                Term::SetValue(vec![Some(int(5))]),
                Term::SetValue(vec![Some(int(5))]),
                true,
            ),
            (
                "equal_declared_data",
                declared_data(3),
                declared_data(3),
                true,
            ),
            (
                "different_declared_data",
                declared_data(3),
                declared_data(4),
                false,
            ),
            (
                "equal_text_data",
                Term::DataValue {
                    constructor: ConName::from_text("x"),
                    fields: vec![Some(int(1))],
                },
                Term::DataValue {
                    constructor: ConName::from_text("x"),
                    fields: vec![Some(int(1))],
                },
                true,
            ),
            (
                "different_text_and_declared_data",
                Term::DataValue {
                    constructor: ConName::from_text("x"),
                    fields: vec![Some(int(1))],
                },
                declared_data(3),
                false,
            ),
            (
                "equal_empty_name_data",
                empty_name_data(),
                empty_name_data(),
                true,
            ),
            (
                "equal_float_bits",
                Term::Float64(0x7ff8_0000_0000_0000),
                Term::Float64(0x7ff8_0000_0000_0000),
                true,
            ),
            (
                "different_zero_signs",
                Term::Float64(0),
                Term::Float64(1_u64 << 63),
                false,
            ),
            (
                "equal_decimal",
                Term::Decimal {
                    coefficient: 12,
                    scale: 2,
                },
                Term::Decimal {
                    coefficient: 12,
                    scale: 2,
                },
                true,
            ),
            (
                "different_decimal_scale",
                Term::Decimal {
                    coefficient: 12,
                    scale: 2,
                },
                Term::Decimal {
                    coefficient: 12,
                    scale: 3,
                },
                false,
            ),
            (
                "equal_field",
                field(&sample_field(0), var(1)),
                field(&sample_field(0), var(1)),
                true,
            ),
            (
                "different_field",
                field(&sample_field(0), var(1)),
                field(&sample_field(1), var(1)),
                false,
            ),
            (
                "equal_measure",
                Term::Measure(Measure::ListLength, Box::new(var(0))),
                Term::Measure(Measure::ListLength, Box::new(var(0))),
                true,
            ),
            (
                "different_measure",
                Term::Measure(Measure::ListLength, Box::new(var(0))),
                Term::Measure(Measure::MapSize, Box::new(var(0))),
                false,
            ),
            (
                "equal_neg_scale",
                Term::Scale(3, Box::new(Term::Neg(Box::new(var(0))))),
                Term::Scale(3, Box::new(Term::Neg(Box::new(var(0))))),
                true,
            ),
            (
                "different_scale",
                Term::Scale(3, Box::new(var(0))),
                Term::Scale(4, Box::new(var(0))),
                false,
            ),
            ("equal_target", path_target("/a"), path_target("/a"), true),
            (
                "different_target",
                path_target("/a"),
                path_target("/b"),
                false,
            ),
        ];
        for (name, left, right, expected) in term_rows {
            let (result, usage, _) = with_meter(1_000_000, NoRecord, |meter| {
                term_eq(&left, &right, PHASE, meter)
            });
            assert_eq!(result, Ok(expected), "{name}: term_eq");
            assert_eq!(left == right, expected, "{name}: 計上しない等号");
            assert!(usage.used > 0, "{name}: 仕事を数える");
        }

        // 先頭の位置だけが違う長い列は、最初の位置の比較で偽を返す。位置を先に
        // まとめて数える形への退行を捕まえる。処置の前の、位置の組を全て積んで
        // から進める形は使用数を変えないので、数えない積みの有無はこの使用数では
        // 区別できない。
        let long_slot_count: usize = if cfg!(feature = "gc-stress") {
            10_000
        } else {
            1_000_000
        };
        let mut left_slots = vec![None; long_slot_count];
        let mut right_slots = vec![None; long_slot_count];
        left_slots[0] = Some(int(0));
        right_slots[0] = Some(int(1));
        let left = Term::ListValue(left_slots);
        let right = Term::ListValue(right_slots);
        let (result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            term_eq(&left, &right, PHASE, meter)
        });
        assert_eq!(result, Ok(false), "長い列の先頭の位置の違い");
        assert!(
            usage.used <= 3,
            "位置の数に依らない使用数（{} 個の位置で {} 操作）",
            long_slot_count,
            usage.used
        );

        let pred_rows = vec![
            ("equal_true", Pred::True, Pred::True, true),
            ("different_truth", Pred::True, Pred::False, false),
            (
                "equal_eq",
                Pred::Eq(var(0), int(1)),
                Pred::Eq(var(0), int(1)),
                true,
            ),
            (
                "different_eq",
                Pred::Eq(var(0), int(1)),
                Pred::Eq(var(0), int(2)),
                false,
            ),
            (
                "equal_le",
                Pred::Le(var(0), int(1)),
                Pred::Le(var(0), int(1)),
                true,
            ),
            (
                "equal_lt",
                Pred::Lt(var(0), int(1)),
                Pred::Lt(var(0), int(1)),
                true,
            ),
            (
                "equal_compare",
                Pred::Compare {
                    sort: Sort::Character,
                    op: Comparison::Lt,
                    left: Term::Character('a'),
                    right: Term::Character('b'),
                },
                Pred::Compare {
                    sort: Sort::Character,
                    op: Comparison::Lt,
                    left: Term::Character('a'),
                    right: Term::Character('b'),
                },
                true,
            ),
            (
                "different_compare_op",
                Pred::Compare {
                    sort: Sort::Character,
                    op: Comparison::Lt,
                    left: Term::Character('a'),
                    right: Term::Character('b'),
                },
                Pred::Compare {
                    sort: Sort::Character,
                    op: Comparison::Le,
                    left: Term::Character('a'),
                    right: Term::Character('b'),
                },
                false,
            ),
            (
                "different_compare_sort",
                Pred::Compare {
                    sort: Sort::Character,
                    op: Comparison::Lt,
                    left: Term::Character('a'),
                    right: Term::Character('b'),
                },
                Pred::Compare {
                    sort: Sort::Decimal,
                    op: Comparison::Lt,
                    left: Term::Character('a'),
                    right: Term::Character('b'),
                },
                false,
            ),
            (
                "equal_float_class",
                Pred::FloatClass {
                    width: FloatWidth::Binary64,
                    class: FloatClass::Finite,
                    value: int(1),
                },
                Pred::FloatClass {
                    width: FloatWidth::Binary64,
                    class: FloatClass::Finite,
                    value: int(1),
                },
                true,
            ),
            (
                "different_float_class",
                Pred::FloatClass {
                    width: FloatWidth::Binary64,
                    class: FloatClass::Finite,
                    value: int(1),
                },
                Pred::FloatClass {
                    width: FloatWidth::Binary64,
                    class: FloatClass::Nan,
                    value: int(1),
                },
                false,
            ),
            (
                "equal_decimal_represented",
                Pred::DecimalRepresented(int(1)),
                Pred::DecimalRepresented(int(1)),
                true,
            ),
            (
                "equal_characters_in",
                Pred::CharactersIn {
                    text: text("ab"),
                    lo: 'a',
                    hi: 'z',
                },
                Pred::CharactersIn {
                    text: text("ab"),
                    lo: 'a',
                    hi: 'z',
                },
                true,
            ),
            (
                "different_characters_in_bounds",
                Pred::CharactersIn {
                    text: text("ab"),
                    lo: 'a',
                    hi: 'z',
                },
                Pred::CharactersIn {
                    text: text("ab"),
                    lo: 'b',
                    hi: 'z',
                },
                false,
            ),
            (
                "equal_member",
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: text("/a"),
                    range: scope::Range::Top,
                },
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: text("/a"),
                    range: scope::Range::Top,
                },
                true,
            ),
            (
                "different_member_kind",
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: text("/a"),
                    range: scope::Range::Top,
                },
                Pred::Member {
                    kind: scope::Kind::Host,
                    value: text("/a"),
                    range: scope::Range::Top,
                },
                false,
            ),
            (
                "equal_constructor_is",
                Pred::ConstructorIs {
                    value: declared_data(3),
                    constructor: ConName::declared(BindingId(3)),
                },
                Pred::ConstructorIs {
                    value: declared_data(3),
                    constructor: ConName::declared(BindingId(3)),
                },
                true,
            ),
            (
                "different_constructor_is",
                Pred::ConstructorIs {
                    value: declared_data(3),
                    constructor: ConName::declared(BindingId(3)),
                },
                Pred::ConstructorIs {
                    value: declared_data(3),
                    constructor: ConName::declared(BindingId(4)),
                },
                false,
            ),
            (
                "equal_and",
                Pred::And(Box::new(Pred::Eq(var(0), int(1))), Box::new(Pred::True)),
                Pred::And(Box::new(Pred::Eq(var(0), int(1))), Box::new(Pred::True)),
                true,
            ),
            (
                "different_and",
                Pred::And(Box::new(Pred::Eq(var(0), int(1))), Box::new(Pred::True)),
                Pred::And(Box::new(Pred::Eq(var(0), int(1))), Box::new(Pred::False)),
                false,
            ),
            (
                "equal_or",
                Pred::Or(Box::new(Pred::Eq(var(0), int(1))), Box::new(Pred::False)),
                Pred::Or(Box::new(Pred::Eq(var(0), int(1))), Box::new(Pred::False)),
                true,
            ),
            (
                "equal_not",
                Pred::Not(Box::new(Pred::Eq(var(0), int(1)))),
                Pred::Not(Box::new(Pred::Eq(var(0), int(1)))),
                true,
            ),
            (
                "different_not",
                Pred::Not(Box::new(Pred::Eq(var(0), int(1)))),
                Pred::Not(Box::new(Pred::Le(var(0), int(1)))),
                false,
            ),
        ];
        for (name, left, right, expected) in pred_rows {
            let (result, usage, _) = with_meter(1_000_000, NoRecord, |meter| {
                pred_eq(&left, &right, PHASE, meter)
            });
            assert_eq!(result, Ok(expected), "{name}: pred_eq");
            assert_eq!(left == right, expected, "{name}: 計上しない等号");
            assert!(usage.used > 0, "{name}: 仕事を数える");
        }

        // hash は等しい項で一致し、複製でも変わらない。契約は「等しい項は等しい値」
        // だけであり、異なる項の値が違うことは確かめない（衝突してよい。同一性は
        // 構造の一致で決める）。
        let hash_terms = vec![
            ("add", add(int(1), int(2))),
            ("string", text("abc")),
            ("bytes", bytes(&[1, 2, 3])),
            ("list", Term::ListValue(vec![None, Some(int(1))])),
            (
                "map",
                Term::MapValue {
                    keys: vec![Some(text("k"))],
                    values: vec![Some(int(2))],
                },
            ),
            ("data", declared_data(3)),
            ("field", field(&sample_field(0), var(1))),
            ("target", path_target("/a")),
        ];
        for (name, term) in hash_terms {
            let (first, _, _) =
                with_meter(1_000_000, NoRecord, |meter| term_hash(&term, PHASE, meter));
            let (cloned, _, _) =
                with_meter(1_000_000, NoRecord, |meter| clone_term(&term, PHASE, meter));
            let cloned = cloned.unwrap();
            let (second, _, _) = with_meter(1_000_000, NoRecord, |meter| {
                term_hash(&cloned, PHASE, meter)
            });
            assert_eq!(first, second, "{name}: 複製の hash");
            assert_eq!(cloned, term, "{name}: 複製");
            let (again, _, _) =
                with_meter(1_000_000, NoRecord, |meter| term_hash(&term, PHASE, meter));
            assert_eq!(first, again, "{name}: 同じ項の hash");
        }

        // 述語の複製。
        for (name, pred) in [
            ("true", Pred::True),
            ("eq", Pred::Eq(var(0), int(1))),
            (
                "chain",
                Pred::And(
                    Box::new(Pred::Eq(var(0), int(1))),
                    Box::new(Pred::Not(Box::new(Pred::Le(var(1), int(2))))),
                ),
            ),
            (
                "member",
                Pred::Member {
                    kind: scope::Kind::Host,
                    value: text("h"),
                    range: scope::Range::Top,
                },
            ),
        ] {
            let (cloned, _, _) =
                with_meter(1_000_000, NoRecord, |meter| clone_pred(&pred, PHASE, meter));
            let cloned = cloned.unwrap();
            assert_eq!(cloned, pred, "{name}: pred の複製");
            let (left, _, _) = with_meter(1_000_000, NoRecord, |meter| {
                pred_eq(&cloned, &pred, PHASE, meter)
            });
            assert_eq!(left, Ok(true), "{name}: 複製の等号");
        }

        // open は `Pred::bind` に番号 0 の像を渡した形と同じ結果になる。
        let open_rows = vec![
            ("bound_zero", Pred::Eq(var(0), int(1)), int(7)),
            ("bound_two", Pred::Eq(var(2), var(0)), int(7)),
            (
                "list_slot",
                Pred::Eq(
                    Term::ListValue(vec![None, Some(var(0)), Some(var(1))]),
                    int(1),
                ),
                int(7),
            ),
            (
                "nested_not",
                Pred::Not(Box::new(Pred::And(
                    Box::new(Pred::Eq(var(0), int(1))),
                    Box::new(Pred::Eq(var(1), var(0))),
                ))),
                int(7),
            ),
            (
                "data_field",
                Pred::ConstructorIs {
                    value: Term::DataValue {
                        constructor: ConName::declared(BindingId(3)),
                        fields: vec![Some(var(0)), None],
                    },
                    constructor: ConName::declared(BindingId(3)),
                },
                int(7),
            ),
            (
                "string_bytes",
                Pred::CharactersIn {
                    text: text("abc"),
                    lo: 'a',
                    hi: 'z',
                },
                int(7),
            ),
            (
                "field",
                Pred::Eq(
                    Term::Field(copy_field_ref(&sample_field(0)), Box::new(var(0))),
                    int(1),
                ),
                int(7),
            ),
            (
                "measure",
                Pred::Eq(Term::Measure(Measure::ListLength, Box::new(var(0))), int(1)),
                int(7),
            ),
            (
                "add_neg_scale",
                Pred::Eq(
                    Term::Add(
                        Box::new(var(0)),
                        Box::new(Term::Scale(2, Box::new(Term::Neg(Box::new(var(1)))))),
                    ),
                    int(1),
                ),
                int(7),
            ),
            (
                "map",
                Pred::Eq(
                    Term::MapValue {
                        keys: vec![Some(var(0))],
                        values: vec![None, Some(var(1))],
                    },
                    int(1),
                ),
                int(7),
            ),
            (
                "set",
                Pred::Eq(Term::SetValue(vec![Some(var(0))]), int(1)),
                int(7),
            ),
            (
                "local_var",
                Pred::Eq(Term::Var(TermVar::Local(BindingId(9))), int(1)),
                int(7),
            ),
            (
                "opening_contains_bound_zero",
                Pred::Eq(var(0), var(0)),
                add(var(0), int(1)),
            ),
        ];
        for (name, pred, term) in open_rows {
            let expected = pred.bind(&ValueEnv {
                images: vec![Some(term.clone())],
                shift_rest: 0,
            });
            let (opened, usage, _) = with_meter(1_000_000, NoRecord, |meter| {
                open(&pred, &term, PHASE, meter)
            });
            assert_eq!(opened, Ok(expected), "{name}: open と bind");
            assert!(usage.used > 0, "{name}: 仕事を数える");
        }

        // sort の検査は `Pred::check_sorts` と同じ最初の誤りを返す。
        let integer = Some(Sort::Integer);
        let sort_rows: Vec<SortRow> = vec![
            (
                "eq_ok",
                Pred::Eq(var(0), int(1)),
                vec![integer.clone()],
                Ok(()),
            ),
            (
                "eq_unbound",
                Pred::Eq(var(5), int(1)),
                vec![integer.clone()],
                Err(SortError::UnboundVar(TermVar::Bound(5))),
            ),
            (
                "eq_bool_mismatch",
                Pred::Eq(Term::Boolean(true), int(1)),
                vec![integer.clone()],
                Err(SortError::Mismatch {
                    expected: Sort::Integer,
                    found: Sort::Boolean,
                }),
            ),
            (
                "le_ok",
                Pred::Le(var(0), int(1)),
                vec![integer.clone()],
                Ok(()),
            ),
            (
                "lt_ok",
                Pred::Lt(var(0), int(1)),
                vec![integer.clone()],
                Ok(()),
            ),
            (
                "compare_allowed",
                Pred::Compare {
                    sort: Sort::Character,
                    op: Comparison::Lt,
                    left: Term::Character('a'),
                    right: Term::Character('b'),
                },
                vec![integer.clone()],
                Ok(()),
            ),
            (
                "compare_not_allowed",
                Pred::Compare {
                    sort: Sort::Integer,
                    op: Comparison::Lt,
                    left: int(1),
                    right: int(2),
                },
                vec![integer.clone()],
                Err(SortError::ComparisonNotAllowed {
                    sort: Sort::Integer,
                    op: Comparison::Lt,
                }),
            ),
            (
                "float_class",
                Pred::FloatClass {
                    width: FloatWidth::Binary64,
                    class: FloatClass::Finite,
                    value: Term::Float64(0),
                },
                vec![integer.clone()],
                Ok(()),
            ),
            (
                "decimal_represented",
                Pred::DecimalRepresented(Term::Decimal {
                    coefficient: 12,
                    scale: 2,
                }),
                vec![integer.clone()],
                Ok(()),
            ),
            (
                "characters_in",
                Pred::CharactersIn {
                    text: text("ab"),
                    lo: 'a',
                    hi: 'z',
                },
                vec![integer.clone()],
                Ok(()),
            ),
            (
                "member_path_string",
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: text("/a"),
                    range: scope::Range::Top,
                },
                vec![integer.clone()],
                Ok(()),
            ),
            (
                "member_endpoint_string",
                Pred::Member {
                    kind: scope::Kind::Endpoint,
                    value: text("/a"),
                    range: scope::Range::Top,
                },
                vec![integer.clone()],
                Err(SortError::Mismatch {
                    expected: Sort::Target(scope::Kind::Endpoint),
                    found: Sort::String,
                }),
            ),
            (
                "constructor_is",
                Pred::ConstructorIs {
                    value: declared_data(3),
                    constructor: ConName::declared(BindingId(3)),
                },
                vec![integer.clone()],
                Ok(()),
            ),
            (
                "constructor_is_bool",
                Pred::ConstructorIs {
                    value: Term::Boolean(true),
                    constructor: ConName::declared(BindingId(3)),
                },
                vec![integer.clone()],
                Err(SortError::Mismatch {
                    expected: Sort::Data,
                    found: Sort::Boolean,
                }),
            ),
            (
                "nested_chain",
                Pred::Not(Box::new(Pred::And(
                    Box::new(Pred::Eq(var(0), int(1))),
                    Box::new(Pred::Or(
                        Box::new(Pred::Le(var(0), int(2))),
                        Box::new(Pred::True),
                    )),
                ))),
                vec![integer.clone()],
                Ok(()),
            ),
            (
                "list_reference_ok",
                Pred::Eq(Term::ListValue(vec![Some(var(0))]), int(1)),
                vec![integer.clone()],
                Err(SortError::Mismatch {
                    expected: Sort::Integer,
                    found: Sort::List,
                }),
            ),
            (
                "list_reference_unbound",
                Pred::Eq(Term::ListValue(vec![Some(var(3))]), int(1)),
                vec![integer.clone()],
                Err(SortError::UnboundVar(TermVar::Bound(3))),
            ),
        ];
        for (name, pred, bounds, expected) in sort_rows {
            let ctx = TestCtx::with_bounds(bounds);
            let (result, usage, _) = with_meter(1_000_000, NoRecord, |meter| {
                check_sorts(&pred, &ctx, PHASE, meter)
            });
            assert_eq!(result, Ok(expected.clone()), "{name}: check_sorts");
            assert_eq!(
                pred.check_sorts(&ctx),
                expected,
                "{name}: 計上しない sort の検査"
            );
            assert!(usage.used > 0, "{name}: 仕事を数える");
        }

        // 大きさは述語の節・項の節・位置の数である。
        for (name, pred) in [
            ("true", Pred::True),
            ("eq", Pred::Eq(var(0), int(1))),
            ("add", Pred::Le(add(int(1), int(2)), int(3))),
            (
                "list",
                Pred::Eq(
                    Term::ListValue(vec![None, Some(int(1)), Some(var(0))]),
                    int(1),
                ),
            ),
            (
                "map",
                Pred::Eq(
                    Term::MapValue {
                        keys: vec![Some(text("k")), None],
                        values: vec![Some(int(1))],
                    },
                    int(1),
                ),
            ),
            (
                "deep_not",
                Pred::Not(Box::new(Pred::Not(Box::new(Pred::Eq(var(0), int(1)))))),
            ),
        ] {
            let expected = count_nodes(&pred);
            let (size, usage, _) =
                with_meter(1_000_000, NoRecord, |meter| pred_size(&pred, PHASE, meter));
            assert_eq!(size, Ok(expected), "{name}: pred_size");
            assert_eq!(usage.used, expected, "{name}: 節と位置の数");
        }
    }

    /// 停止の試験の段。各段の仕事の数は下の `expected_plan` に手で書く。
    fn script_add() -> Term {
        add(int(1), int(2))
    }

    fn script_step(op: Operation) -> Action {
        Action::Work { phase: PHASE, op }
    }

    /// 停止の試験で走らせる操作列と、段ごとの終わりの位置（操作の数）を返す。
    fn expected_plan() -> (Vec<Action>, Vec<usize>) {
        let mut actions = vec![Action::Create(Cleanup::StackEntry)];
        let mut ends = Vec::new();

        // term_eq(Add(Int1, Int2), 同じ): Add・Int1・Int2 の三節。
        for _ in 0..3 {
            actions.push(script_step(Operation::Node));
        }
        ends.push(actions.len());

        // clone_term(Add): 節の訪問二つ、左の生成、右の訪問、右の生成、Add の生成。
        for op in [
            Operation::Node,
            Operation::Node,
            Operation::Element,
            Operation::Node,
            Operation::Element,
            Operation::Element,
        ] {
            actions.push(script_step(op));
        }
        ends.push(actions.len());

        // pred_size(Eq(Add(Int1, Int2), Int3)): Eq・Add・Int1・Int2・Int3 の五節。
        for _ in 0..5 {
            actions.push(script_step(Operation::Node));
        }
        ends.push(actions.len());

        // open(Eq(Var0, Int1), Int7): Eq の訪問、Var の訪問、Int7 の複製、Int1 の複製、
        // Eq の生成。
        for op in [
            Operation::Node,
            Operation::Node,
            Operation::Node,
            Operation::Element,
            Operation::Node,
            Operation::Element,
            Operation::Element,
        ] {
            actions.push(script_step(op));
        }
        ends.push(actions.len());

        // check_sorts(Le(Add(Int1, Int2), Int3)): Le・Add・Int1・Int2・Int3 の五節。
        for _ in 0..5 {
            actions.push(script_step(Operation::Node));
        }
        ends.push(actions.len());

        (actions, ends)
    }

    /// 停止の試験で走らせる操作。成功した関数の名前を順に返し、止まった理由も返す。
    fn run_script<S: ActionSink>(
        meter: &mut StepMeter<'_, S>,
    ) -> (Vec<&'static str>, Option<ProofStop>) {
        let mut done = Vec::new();
        if meter.create(Cleanup::StackEntry).is_err() {
            return (done, Some(ProofStop::StepsExhausted));
        }
        let term = script_add();
        match term_eq(&term, &term, PHASE, meter) {
            Ok(true) => {}
            Ok(_) => panic!("term_eq の結果が違う"),
            Err(stop) => return (done, Some(stop)),
        }
        done.push("term_eq");
        match clone_term(&term, PHASE, meter) {
            Ok(cloned) => assert_eq!(cloned, term),
            Err(stop) => return (done, Some(stop)),
        }
        done.push("clone_term");
        let sized = Pred::Eq(term.clone(), int(3));
        match pred_size(&sized, PHASE, meter) {
            Ok(size) => assert_eq!(size, 5),
            Err(stop) => return (done, Some(stop)),
        }
        done.push("pred_size");
        let opened = Pred::Eq(var(0), int(1));
        match open(&opened, &int(7), PHASE, meter) {
            Ok(pred) => assert_eq!(pred, Pred::Eq(int(7), int(1))),
            Err(stop) => return (done, Some(stop)),
        }
        done.push("open");
        let sorted = Pred::Le(term, int(3));
        match check_sorts(&sorted, &TestCtx::empty(), PHASE, meter) {
            Ok(Ok(())) => {}
            Ok(Err(error)) => panic!("check_sorts の結果が違う: {error:?}"),
            Err(stop) => return (done, Some(stop)),
        }
        done.push("check_sorts");
        (done, None)
    }

    /// Lean の `execute` の写し。停止した接頭辞の状態も返す。
    struct LeanCounter {
        limit: u64,
        used: u64,
        pending: Vec<(u64, Cleanup)>,
        next: u64,
    }

    impl LeanCounter {
        fn initial(limit: u64) -> Self {
            Self {
                limit,
                used: 0,
                pending: Vec::new(),
                next: 0,
            }
        }

        fn reserved(&self) -> u64 {
            u64::try_from(self.pending.len()).unwrap()
        }

        fn step(&self, action: Action) -> Result<Self, ProofStop> {
            match action {
                Action::Work { .. } => {
                    if self.used + self.reserved() < self.limit {
                        Ok(Self {
                            limit: self.limit,
                            used: self.used + 1,
                            pending: self.pending.clone(),
                            next: self.next,
                        })
                    } else {
                        Err(ProofStop::StepsExhausted)
                    }
                }
                Action::Create(cleanup) => {
                    if self.used + self.reserved() + 2 <= self.limit {
                        let mut pending = self.pending.clone();
                        pending.insert(0, (self.next, cleanup));
                        Ok(Self {
                            limit: self.limit,
                            used: self.used + 1,
                            pending,
                            next: self.next + 1,
                        })
                    } else {
                        Err(ProofStop::StepsExhausted)
                    }
                }
                Action::Destroy { id, cleanup } => {
                    let found = self.pending.iter().position(|(other_id, other_cleanup)| {
                        *other_id == id && *other_cleanup == cleanup
                    });
                    match found {
                        Some(position) => {
                            let mut pending = self.pending.clone();
                            pending.remove(position);
                            Ok(Self {
                                limit: self.limit,
                                used: self.used + 1,
                                pending,
                                next: self.next,
                            })
                        }
                        None => Err(ProofStop::Malformed),
                    }
                }
            }
        }

        fn execute(&self, actions: &[Action]) -> (Self, usize, Option<ProofStop>) {
            let mut state = Self::initial(self.limit);
            for (index, action) in actions.iter().enumerate() {
                match state.step(*action) {
                    Ok(next) => state = next,
                    Err(stop) => return (state, index, Some(stop)),
                }
            }
            (state, actions.len(), None)
        }

        fn valid(&self) -> bool {
            if self.used + self.reserved() > self.limit {
                return false;
            }
            for (position, (id, _)) in self.pending.iter().enumerate() {
                if *id >= self.next {
                    return false;
                }
                if self
                    .pending
                    .iter()
                    .skip(position + 1)
                    .any(|(other, _)| other == id)
                {
                    return false;
                }
            }
            true
        }
    }

    // 上限を一つずつ増やし、成功した操作の接頭辞と予約の状態が Lean の `execute` と
    // 一致する契約を守る。`create` は残り 2 を要し、予約は `work` の余地を減らす。
    #[test]
    fn counted_ops_stop_before_work() {
        let (expected, ends) = expected_plan();
        let total = expected.len();
        let names = ["term_eq", "clone_term", "pred_size", "open", "check_sorts"];
        for limit in 0..=u64::try_from(total).unwrap() {
            let (((done, observed_stop), inside), final_usage, log) =
                with_meter(limit, ActionLog::default(), |meter| {
                    let outcome = run_script(meter);
                    let inside = meter.usage();
                    (outcome, inside)
                });

            let (state, consumed, expected_stop) = LeanCounter::initial(limit).execute(&expected);
            assert!(state.valid(), "{limit}: Lean の状態の妥当性");
            assert_eq!(observed_stop, expected_stop, "{limit}: 停止の理由");
            assert_eq!(inside.used, state.used, "{limit}: 使用数");
            assert_eq!(inside.reserved, state.reserved(), "{limit}: 予約数");
            assert_eq!(
                inside.limit - inside.used - inside.reserved,
                state.limit - state.used - state.reserved(),
                "{limit}: 残り"
            );

            // 成功した操作の接頭辞は、Lean の `execute` が消費した操作列と一致する。
            let prefix = log.actions.get(..consumed).unwrap();
            assert_eq!(
                prefix,
                expected.get(..consumed).unwrap(),
                "{limit}: 操作列の接頭辞"
            );
            assert_eq!(
                log.actions.len(),
                consumed + usize::try_from(inside.reserved).unwrap(),
                "{limit}: 記録と終わりの破棄"
            );

            // 停止した演算の結果は返さない。成功した関数の数は、終わりの位置が
            // 消費した操作の数以下である段の数と一致する。
            let complete = ends.iter().filter(|end| **end <= consumed).count();
            assert_eq!(done.len(), complete, "{limit}: 成功した関数の数");
            assert_eq!(
                done.as_slice(),
                names.get(..complete).unwrap(),
                "{limit}: 成功した関数"
            );

            // 終わりの破棄の後は予約が残らず、破棄の使用数が加わる。
            assert_eq!(final_usage.reserved, 0, "{limit}: 終わりの予約数");
            assert_eq!(
                final_usage.used,
                inside.used + inside.reserved,
                "{limit}: 終わりの使用数"
            );

            // `create` は残り 2 を要する。上限 1 では一操作も数えず、残りは 1 のまま。
            if limit == 1 {
                assert_eq!(observed_stop, Some(ProofStop::StepsExhausted));
                assert_eq!(inside.used, 0);
                assert_eq!(inside.reserved, 0);
                assert_eq!(inside.limit - inside.used - inside.reserved, 1);
            }
            // 上限 2 では予約の一つが残りの余地を占め、最初の `work` が止まる。
            if limit == 2 {
                assert_eq!(inside.used, 1);
                assert_eq!(inside.reserved, 1);
                assert_eq!(inside.limit - inside.used - inside.reserved, 0);
            }
        }

        // 操作列の全てが成功する上限は、予約が上限を一つ占めるので操作列の数より 1 大きい。
        let full = u64::try_from(total).unwrap() + 1;
        let (result, usage, log) = with_meter(full, ActionLog::default(), run_script);
        assert_eq!(result.0.len(), names.len());
        assert_eq!(result.1, None);
        assert_eq!(log.actions.get(..total), Some(expected.as_slice()));
        assert_eq!(usage.used, full);
        assert_eq!(usage.reserved, 0);
    }

    /// `size` 段の `Add` を左へ入れ子にした項。
    fn deep_add(size: u32) -> Term {
        let mut term = int(0);
        for _ in 0..size {
            term = add(term, int(1));
        }
        term
    }

    /// `size` 段の `Not` で `Eq(Bound(0), 1)` を包んだ述語。
    fn deep_not(size: u32) -> Pred {
        let mut pred = Pred::Eq(var(0), int(1));
        for _ in 0..size {
            pred = Pred::Not(Box::new(pred));
        }
        pred
    }

    fn not_depth(pred: &Pred) -> usize {
        let mut depth = 0_usize;
        let mut node = pred;
        while let Pred::Not(inner) = node {
            depth += 1;
            node = inner;
        }
        depth
    }

    fn not_body(pred: &Pred) -> &Pred {
        let mut node = pred;
        while let Pred::Not(inner) = node {
            node = inner;
        }
        node
    }

    // 深い項と述語を、計上する等号・hash・複製・open・大きさ・sort の検査が
    // 再帰せずに辿る契約を守る。上限は `u64::MAX` にし、使用数が入力の節の数以上で
    // あることを確かめる（入口で止まった実行を成功としない）。
    #[test]
    #[ignore = "long: 1,000,000 段の計上する項の操作"]
    fn deep_terms_are_walked_without_recursion() {
        let size: u32 = if cfg!(feature = "gc-stress") {
            10_000
        } else {
            1_000_000
        };
        let depth = u64::from(size);

        let deep = deep_add(size);
        let (equality, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            term_eq(&deep, &deep, PHASE, meter)
        });
        assert_eq!(equality, Ok(true), "深い Add の等号");
        assert!(usage.used >= depth, "深い Add の等号の使用数");

        let (hash, usage, _) =
            with_meter(u64::MAX, NoRecord, |meter| term_hash(&deep, PHASE, meter));
        assert!(hash.is_ok(), "深い Add の hash");
        assert!(usage.used >= depth, "深い Add の hash の使用数");

        let (cloned, usage, _) =
            with_meter(u64::MAX, NoRecord, |meter| clone_term(&deep, PHASE, meter));
        let cloned = cloned.unwrap();
        assert!(cloned == deep, "深い Add の複製");
        assert!(usage.used >= depth, "深い Add の複製の使用数");
        drop(cloned);
        // 深い項を比較の左辺に置き、open と sort の検査が項の走査を明示の
        // 積み重ねで辿ることを確かめる。
        let deep_le = Pred::Le(deep, int(0));

        let (opened, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            open(&deep_le, &int(7), PHASE, meter)
        });
        let opened = opened.unwrap();
        let (same, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            pred_eq(&opened, &deep_le, PHASE, meter)
        });
        assert_eq!(same, Ok(true), "深い Add の open");
        assert!(usage.used >= depth, "深い Add の open の使用数");
        drop(opened);

        let add_ctx = TestCtx::with_bounds(vec![Some(Sort::Integer), Some(Sort::Integer)]);
        let (sorts, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            check_sorts(&deep_le, &add_ctx, PHASE, meter)
        });
        assert_eq!(sorts, Ok(Ok(())), "深い Add の sort の検査");
        assert!(usage.used >= depth, "深い Add の sort の検査の使用数");
        drop(deep_le);

        let deep_pred = deep_not(size);
        let (size_result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            pred_size(&deep_pred, PHASE, meter)
        });
        assert_eq!(
            size_result,
            Ok(depth + 3),
            "深い Not の大きさ（Not の段と Eq と二つの項）"
        );
        assert!(usage.used >= depth, "深い Not の大きさの使用数");

        let (pred_equality, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            pred_eq(&deep_pred, &deep_pred, PHASE, meter)
        });
        assert_eq!(pred_equality, Ok(true), "深い Not の等号");
        assert!(usage.used >= depth, "深い Not の等号の使用数");

        let (clone, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            clone_pred(&deep_pred, PHASE, meter)
        });
        let clone = clone.unwrap();
        assert!(clone == deep_pred, "深い Not の複製");
        assert!(usage.used >= depth, "深い Not の複製の使用数");
        drop(clone);

        let (opened, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            open(&deep_pred, &int(7), PHASE, meter)
        });
        let opened = opened.unwrap();
        assert_eq!(
            not_depth(&opened),
            usize::try_from(size).unwrap(),
            "深い open の段数"
        );
        assert_eq!(
            not_body(&opened),
            &Pred::Eq(int(7), int(1)),
            "深い open の本体"
        );
        assert!(usage.used >= depth, "深い open の使用数");
        drop(opened);

        let ctx = TestCtx::with_bounds(vec![Some(Sort::Integer), Some(Sort::Integer)]);
        let (sorts, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            check_sorts(&deep_pred, &ctx, PHASE, meter)
        });
        assert_eq!(sorts, Ok(Ok(())), "深い Not の sort の検査");
        assert!(usage.used >= depth, "深い Not の sort の検査の使用数");
        drop(deep_pred);

        // 中身の無い位置だけの長い列を両辺に持つ述語でも、sort の検査は位置を
        // 一つ進めるごとに `Node` を数え、幅に比例しない数え方に戻らない。
        let positions = usize::try_from(size).unwrap();
        let wide = Pred::Eq(
            Term::ListValue(vec![None; positions]),
            Term::ListValue(vec![None; positions]),
        );
        let (sorts, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            check_sorts(&wide, &TestCtx::empty(), PHASE, meter)
        });
        assert_eq!(
            sorts,
            Ok(Err(SortError::Mismatch {
                expected: Sort::Integer,
                found: Sort::List,
            })),
            "中身の無い位置の長い列の sort の検査"
        );
        assert!(
            usage.used >= u64::from(size),
            "中身の無い位置の長い列の使用数（{} 個の位置で {} 操作）",
            positions,
            usage.used
        );
        drop(wide);
    }
}
