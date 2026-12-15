//! 等号の証拠と、整数の等号で書き換えてよい位置の検査（設計書
//! 01-12「Core calculus formalization with refinements」）。
//!
//! Lean の `EqProof.checkRaw` の 9 構成子と二つの `EqualityMode`、`RewritePosition`
//! を写す。等号の証拠は、二つの項が等しいことの有限な導出である。`Refl` は構造の
//! 一致を、`Hyp` は現在の前提の整数の等号を読み、`Field`・`Measure` は同じ観測の
//! 構造の一致だけを子に要求する。整数の射影の等号は `Neg`・`Scale`・`Hyp` だけで
//! 読み、`Add` は両方の mode で読む（Lean の `EqProof.checkRaw`）。
//!
//! 書き換えの位置は、整数の等号を使える場所を述語の形から決める。構造の一致は
//! どの位置にも使えるが、整数の射影の等値は `Eq`・`Le`・`Lt` の両辺と、その
//! `Add`・`Neg`・`Scale` の下に限る。`Set` の snapshot や列の要素のように、
//! 穴を観測の鍵として読む位置は整数の等号で変えてはならない
//! （Lean の `RewritePosition`）。
//!
//! 証明の木は平らな配列なので、等号の節は番号を明示の積み重ねで辿り、Rust の
//! 再帰を使わない。節を一つ読むごとと、位置の項を一つ訪ねるごとに
//! `Operation::Node` を、その仕事の直前に数える。整数の比較は `Operation::CompareWord`
//! を比べる直前に数える。項の構造の一致は `proof::term` の数える関数を使う。
//! `Pred.open` を使う置換の組み立ては証明書の入口が同じ数える関数で行う
//! （設計書 01-12「Refinement coefficients and primitive-operation accounting」）。

use super::super::certificate::{
    CertificateTree, CheckFailure, EqIx, EqNode, EqualityMode, Malformation,
};
use super::super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::super::term::term_eq;
use crate::types::refine::{FieldRef, Pred, Term, TermVar};

/// 検査の段。証明書の検査はこの段で数える。
const PHASE: Phase = Phase::CheckCertificate;

/// 等号の証拠の不正を返す。
fn rejected() -> CheckFailure {
    CheckFailure::Malformed(Malformation::EqProofRejected)
}

/// 計上の停止を証明書の検査の失敗へ写す。
///
/// `ProofStop::Malformed` は計上器の不変条件が破れたことを表し、通常の入力では
/// 届かない。停止の理由に `ProofStop::Malformed` を入れず、証明書の不正として
/// 返す（設計書 01-12「Core calculus formalization with refinements」）。
fn stopped(stop: ProofStop) -> CheckFailure {
    match stop {
        ProofStop::Malformed => rejected(),
        ProofStop::StepsExhausted | ProofStop::CoefficientRepresentation => {
            CheckFailure::Stopped(stop)
        }
    }
}

/// 等号の証拠の節を、項の対と mode とともに読む一つの仕事。
type EqTask<'a> = (&'a Term, &'a Term, EqIx, EqualityMode);

/// `EqProof.checkRaw Φ mode t u c`。
///
/// 等号の節を子から順に辿り、`Refl` は項の構造の一致を、`Hyp` は前提の整数の
/// 等号を読む。`Field`・`Measure` の子は常に `Structural` で読む（Lean と同じ）。
/// 規則に合わない節は `EqProofRejected`、配列に無い節の番号は
/// `CrossReferenceOutOfRange`、計上の停止は `Stopped` で返す。
pub fn check_eq<S: ActionSink>(
    premises: &[Pred],
    mode: EqualityMode,
    left: &Term,
    right: &Term,
    tree: &CertificateTree,
    proof: EqIx,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), CheckFailure> {
    let mut read =
        |position: u32, _meter: &mut StepMeter<'_, S>| -> Result<Option<&Pred>, CheckFailure> {
            Ok(usize::try_from(position)
                .ok()
                .and_then(|position| premises.get(position)))
        };
    check_eq_with(&mut read, mode, left, right, tree, proof, meter)
}

/// 前提を番号で引く入口を受け取る `check_eq` の中身。
///
/// 証明書の入口は前提を鎖で持つので、番号を引く関数を渡し、`Hyp` が読む位置を
/// その関数で引く。前提の列の持ち方と、辿る仕事の数え方は入口の側が決める
/// （設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
pub(super) fn check_eq_with<'a, S: ActionSink, F>(
    read: &mut F,
    mode: EqualityMode,
    left: &Term,
    right: &Term,
    tree: &CertificateTree,
    proof: EqIx,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), CheckFailure>
where
    F: for<'id> FnMut(u32, &mut StepMeter<'id, S>) -> Result<Option<&'a Pred>, CheckFailure>,
{
    let mut pending: Vec<EqTask<'_>> = vec![(left, right, proof, mode)];
    while let Some((left, right, index, mode)) = pending.pop() {
        // 節を一つ読む仕事を、読む直前に数える。
        meter.work(PHASE, Operation::Node).map_err(stopped)?;
        let Some(node) = tree.equality(index) else {
            return Err(CheckFailure::Malformed(
                Malformation::CrossReferenceOutOfRange,
            ));
        };
        match node {
            EqNode::Refl => {
                if !term_eq(left, right, PHASE, meter).map_err(stopped)? {
                    return Err(rejected());
                }
            }
            EqNode::Symm(child) => pending.push((right, left, *child, mode)),
            EqNode::Trans {
                middle,
                left: left_child,
                right: right_child,
            } => {
                // Lean と同じく左の証拠を先に読み、右の証拠を後に読む。
                pending.push((middle, right, *right_child, mode));
                pending.push((left, middle, *left_child, mode));
            }
            EqNode::Add(left_child, right_child) => match (left, right) {
                (Term::Add(left_left, left_right), Term::Add(right_left, right_right)) => {
                    pending.push((left_right, right_right, *right_child, mode));
                    pending.push((left_left, right_left, *left_child, mode));
                }
                _ => return Err(rejected()),
            },
            EqNode::Neg(child) => {
                if mode != EqualityMode::Integer {
                    return Err(rejected());
                }
                match (left, right) {
                    (Term::Neg(left), Term::Neg(right)) => {
                        pending.push((left, right, *child, EqualityMode::Integer));
                    }
                    _ => return Err(rejected()),
                }
            }
            EqNode::Scale(coefficient, child) => {
                if mode != EqualityMode::Integer {
                    return Err(rejected());
                }
                match (left, right) {
                    (Term::Scale(left, left_argument), Term::Scale(right, right_argument)) => {
                        // Lean の `decide (k = m ∧ k = n)` と同じく、証拠の係数が
                        // 両辺の係数と一致することを、係数ごとに数えて確かめる。
                        meter.work(PHASE, Operation::CompareWord).map_err(stopped)?;
                        if coefficient != left {
                            return Err(rejected());
                        }
                        meter.work(PHASE, Operation::CompareWord).map_err(stopped)?;
                        if coefficient != right {
                            return Err(rejected());
                        }
                        pending.push((
                            left_argument,
                            right_argument,
                            *child,
                            EqualityMode::Integer,
                        ));
                    }
                    _ => return Err(rejected()),
                }
            }
            EqNode::Hyp(position) => {
                if mode != EqualityMode::Integer {
                    return Err(rejected());
                }
                // 範囲外の番号は Lean の `Φ[i]?` が none と同じく拒否する。
                let premise = read(*position, meter)?;
                let Some(Pred::Eq(expected_left, expected_right)) = premise else {
                    return Err(rejected());
                };
                if !term_eq(left, expected_left, PHASE, meter).map_err(stopped)?
                    || !term_eq(right, expected_right, PHASE, meter).map_err(stopped)?
                {
                    return Err(rejected());
                }
            }
            EqNode::Field(child) => match (left, right) {
                (Term::Field(left_reference, left), Term::Field(right_reference, right)) => {
                    if !field_references_equal(left_reference, right_reference, meter)
                        .map_err(stopped)?
                    {
                        return Err(rejected());
                    }
                    pending.push((left, right, *child, EqualityMode::Structural));
                }
                _ => return Err(rejected()),
            },
            EqNode::Measure(child) => match (left, right) {
                (Term::Measure(left, left_argument), Term::Measure(right, right_argument)) => {
                    meter.work(PHASE, Operation::CompareWord).map_err(stopped)?;
                    if left != right {
                        return Err(rejected());
                    }
                    pending.push((
                        left_argument,
                        right_argument,
                        *child,
                        EqualityMode::Structural,
                    ));
                }
                _ => return Err(rejected()),
            },
        }
    }
    Ok(())
}

/// 二つの欄の参照が同じ宣言の同じ欄を指すことを、欄ごとに数えて確かめる。
///
/// `FieldRef` は固定幅の四つの欄だけを持つ。Lean の `decide (r = s)` と同じ
/// 受理になるよう、全ての欄を比べる。
fn field_references_equal<S: ActionSink>(
    left: &FieldRef,
    right: &FieldRef,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    meter.work(PHASE, Operation::CompareWord)?;
    if left.owner != right.owner {
        return Ok(false);
    }
    meter.work(PHASE, Operation::CompareWord)?;
    if left.constructor != right.constructor {
        return Ok(false);
    }
    meter.work(PHASE, Operation::CompareWord)?;
    if left.position != right.position {
        return Ok(false);
    }
    meter.work(PHASE, Operation::CompareWord)?;
    Ok(left.result == right.result)
}

/// 書き換えの位置を調べる途中の仕事。
///
/// 述語は整数の mode の位置、項は `IntegerRewritePosition`、`VarsIn` は
/// `Bound` の番号だけを見る `VarsIn` として読む。位置の並びは `Slots` で
/// 一つずつ進め、中身の無い位置も数える。
enum PositionTask<'a> {
    Pred(&'a Pred),
    IntegerTerm(&'a Term),
    VarsIn(&'a Term),
    Slots {
        slots: &'a [Option<Term>],
        next: usize,
    },
}

/// `rewritePosition p mode`。
///
/// 構造の mode は全ての位置を許す。整数の mode は、`Eq`・`Le`・`Lt` の両辺と、
/// その `Add`・`Neg`・`Scale` の下だけを許し、それ以外の述語は穴の番号 0 を
/// 含まないことを要求する。位置の項を一つ訪ねるごとに `Operation::Node` を、
/// その仕事の直前に数える。
pub fn rewrite_position<S: ActionSink>(
    pred: &Pred,
    mode: EqualityMode,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    // 構造の mode は述語の形を見ずに真である（Lean の `RewritePosition`）。
    if mode == EqualityMode::Structural {
        return Ok(true);
    }
    let mut pending: Vec<PositionTask<'_>> = vec![PositionTask::Pred(pred)];
    while let Some(task) = pending.pop() {
        match task {
            PositionTask::Pred(pred) => {
                meter.work(PHASE, Operation::Node)?;
                match pred {
                    Pred::True | Pred::False => {}
                    Pred::Eq(left, right) | Pred::Le(left, right) | Pred::Lt(left, right) => {
                        pending.push(PositionTask::IntegerTerm(right));
                        pending.push(PositionTask::IntegerTerm(left));
                    }
                    Pred::And(left, right) | Pred::Or(left, right) => {
                        pending.push(PositionTask::Pred(right));
                        pending.push(PositionTask::Pred(left));
                    }
                    Pred::Not(argument) => pending.push(PositionTask::Pred(argument)),
                    Pred::ObsEq(_, left, right) => {
                        pending.push(PositionTask::VarsIn(right));
                        pending.push(PositionTask::VarsIn(left));
                    }
                    Pred::Compare { left, right, .. } => {
                        pending.push(PositionTask::VarsIn(right));
                        pending.push(PositionTask::VarsIn(left));
                    }
                    Pred::FloatClass { value, .. }
                    | Pred::DecimalRepresented(value)
                    | Pred::CharactersIn { text: value, .. }
                    | Pred::Member { value, .. }
                    | Pred::ConstructorIs { value, .. } => {
                        pending.push(PositionTask::VarsIn(value));
                    }
                }
            }
            PositionTask::IntegerTerm(term) => {
                meter.work(PHASE, Operation::Node)?;
                match term {
                    Term::Var(_) | Term::Integer(_) => {}
                    Term::Add(left, right) => {
                        pending.push(PositionTask::IntegerTerm(right));
                        pending.push(PositionTask::IntegerTerm(left));
                    }
                    Term::Neg(argument) | Term::Scale(_, argument) => {
                        pending.push(PositionTask::IntegerTerm(argument));
                    }
                    Term::Field(..)
                    | Term::Measure(..)
                    | Term::Character(..)
                    | Term::Float64(..)
                    | Term::Float32(..)
                    | Term::Decimal { .. }
                    | Term::Boolean(..)
                    | Term::Unit
                    | Term::String(..)
                    | Term::ListValue(..)
                    | Term::BytesValue(..)
                    | Term::MapValue { .. }
                    | Term::SetValue(..)
                    | Term::DataValue { .. }
                    | Term::TargetValue(..)
                    | Term::App { .. } => pending.push(PositionTask::VarsIn(term)),
                }
            }
            PositionTask::VarsIn(term) => {
                meter.work(PHASE, Operation::Node)?;
                match term {
                    // 穴の番号 0 が、観測の鍵や要素の位置に現れてはならない。
                    Term::Var(TermVar::Bound(0)) => return Ok(false),
                    Term::Var(_) => {}
                    Term::Field(_, argument)
                    | Term::Measure(_, argument)
                    | Term::Neg(argument)
                    | Term::Scale(_, argument) => pending.push(PositionTask::VarsIn(argument)),
                    Term::Add(left, right) => {
                        pending.push(PositionTask::VarsIn(right));
                        pending.push(PositionTask::VarsIn(left));
                    }
                    Term::ListValue(items)
                    | Term::SetValue(items)
                    | Term::App {
                        arguments: items, ..
                    } => {
                        push_position_slots(&mut pending, items);
                    }
                    Term::MapValue { keys, values } => {
                        push_position_slots(&mut pending, values);
                        push_position_slots(&mut pending, keys);
                    }
                    Term::DataValue { fields, .. } => {
                        push_position_slots(&mut pending, fields);
                    }
                    Term::Integer(..)
                    | Term::Character(..)
                    | Term::Float64(..)
                    | Term::Float32(..)
                    | Term::Decimal { .. }
                    | Term::Boolean(..)
                    | Term::Unit
                    | Term::String(..)
                    | Term::BytesValue(..)
                    | Term::TargetValue(..) => {}
                }
            }
            PositionTask::Slots { slots, next } => {
                // 位置を一つ進めるごとに一節点として数える。中身の無い位置だけの
                // 列でも、幅に比例する仕事を数えずに辿らない。
                meter.work(PHASE, Operation::Node)?;
                let Some(slot) = slots.get(next) else {
                    // 位置の数は積むときに確かめてある。届かない腕である。
                    return Err(ProofStop::Malformed);
                };
                let following = next.saturating_add(1);
                if following < slots.len() {
                    pending.push(PositionTask::Slots {
                        slots,
                        next: following,
                    });
                }
                if let Some(term) = slot {
                    pending.push(PositionTask::VarsIn(term));
                }
            }
        }
    }
    Ok(true)
}

/// 位置の並びを一つの仕事として積む。取り出すたびに一つだけ進める。
fn push_position_slots<'a>(pending: &mut Vec<PositionTask<'a>>, slots: &'a [Option<Term>]) {
    if !slots.is_empty() {
        pending.push(PositionTask::Slots { slots, next: 0 });
    }
}

#[cfg(test)]
mod tests {
    // 等号の九構成子と置換の位置を、Lean の例と表の形で比べる。テストの失敗は
    // panic で表す（AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::base::BindingId;
    use crate::proof::certificate::{
        CertificateTree, CheckFailure, EqIx, EqNode, EqualityMode, Malformation,
    };
    use crate::proof::steps::{NoRecord, Phase, StepUsage, with_meter};
    use crate::proof::term::open as open_pred;
    use crate::types::refine::{
        Comparison, ConName, FieldRef, FloatClass, FloatWidth, Measure, Pred, Sort, Term, TermVar,
    };
    use crate::types::scope;

    fn var(index: u32) -> Term {
        Term::Var(TermVar::Bound(index))
    }

    fn int(value: i128) -> Term {
        Term::Integer(value)
    }

    fn add(left: Term, right: Term) -> Term {
        Term::Add(Box::new(left), Box::new(right))
    }

    fn neg(argument: Term) -> Term {
        Term::Neg(Box::new(argument))
    }

    fn scale(coefficient: i128, argument: Term) -> Term {
        Term::Scale(coefficient, Box::new(argument))
    }

    fn field(reference: FieldRef, receiver: Term) -> Term {
        Term::Field(reference, Box::new(receiver))
    }

    fn measure(operation: Measure, argument: Term) -> Term {
        Term::Measure(operation, Box::new(argument))
    }

    fn list(items: Vec<Option<Term>>) -> Term {
        Term::ListValue(items)
    }

    fn set(items: Vec<Option<Term>>) -> Term {
        Term::SetValue(items)
    }

    fn sample_field() -> FieldRef {
        FieldRef {
            owner: BindingId(1),
            constructor: BindingId(2),
            position: 0,
            result: Sort::Integer,
        }
    }

    fn other_field() -> FieldRef {
        FieldRef {
            owner: BindingId(1),
            constructor: BindingId(3),
            position: 0,
            result: Sort::Integer,
        }
    }

    fn field_ref_with(owner: u32, constructor: u32, position: u32, result: Sort) -> FieldRef {
        FieldRef {
            owner: BindingId(owner),
            constructor: BindingId(constructor),
            position,
            result,
        }
    }

    fn rejected() -> Result<(), Malformation> {
        Err(Malformation::EqProofRejected)
    }

    /// 等号の節を子から順に積んだ木を作り、入口の `check_eq` を走らせる。
    ///
    /// 節の列は子が先に来る形で書く。根は最後に積んだ節の番号である。
    fn run(
        nodes: Vec<EqNode>,
        premises: &[Pred],
        mode: EqualityMode,
        left: &Term,
        right: &Term,
    ) -> (Result<(), CheckFailure>, StepUsage) {
        let (result, usage, _) = with_meter(4_000_000, NoRecord, |meter| {
            let mut tree = CertificateTree::new();
            let mut root = EqIx(0);
            for node in nodes {
                match tree.push_equality(node, meter) {
                    Ok(Ok(index)) => root = index,
                    Ok(Err(malformation)) => return Err(CheckFailure::Malformed(malformation)),
                    Err(stop) => return Err(CheckFailure::Stopped(stop)),
                }
            }
            check_eq(premises, mode, left, right, &tree, root, meter)
        });
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        (result, usage)
    }

    /// 表の一行。Lean の宣言名と比べる入口を `lean` に書く。
    struct Row {
        name: &'static str,
        lean: &'static str,
        premises: Vec<Pred>,
        mode: EqualityMode,
        left: Term,
        right: Term,
        nodes: Vec<EqNode>,
        expected: Result<(), Malformation>,
    }

    /// `R/EqCertificateExamples.lean` と `R/EqProofSyntax.lean` の等号の例を、
    /// 九構成子と二つの mode について表の形で比べる。行は 53 行である。
    ///
    /// 各行の `lean` は比べる Lean の宣言名と入口（`EqProof.check` 又は
    /// `EqProof.checkRaw`）である。`EqProof.check` は空の前提と `Structural` の
    /// 行に、`EqProof.checkRaw` は前提と mode を持つ行に対応する。
    #[test]
    fn eq_proof_matches_lean_examples() {
        // Lean の最初の三例。別名を展開した端点の `refl` は受理し、違う変数と
        // 中身の無い snapshot の `refl` は拒否する。
        let mut rows: Vec<Row> = vec![Row {
            name: "refl_alias_expanded",
            lean: "EqCertificateExamples の EqProof.check（aliases の var 0 と var 1）/ EqProof.check",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: field(sample_field(), var(2)),
            right: field(sample_field(), var(2)),
            nodes: vec![EqNode::Refl],
            expected: Ok(()),
        }];
        rows.push(Row {
            name: "refl_different_vars",
            lean: "EqCertificateExamples の EqProof.check（.var 0 と .var 1）/ EqProof.check",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: var(0),
            right: var(1),
            nodes: vec![EqNode::Refl],
            expected: rejected(),
        });
        rows.push(Row {
            name: "refl_set_snapshot_difference",
            lean: "EqCertificateExamples の EqProof.check（setValue [none] と [some 0]）/ EqProof.check",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: set(vec![None]),
            right: set(vec![Some(int(0))]),
            nodes: vec![EqNode::Refl],
            expected: rejected(),
        });

        // 二例目。`symm` と、`add` を挟んだ `trans`。
        rows.push(Row {
            name: "symm_refl",
            lean: "EqCertificateExamples の EqProof.check（.symm .refl）/ EqProof.check",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: int(3),
            right: int(3),
            nodes: vec![EqNode::Refl, EqNode::Symm(EqIx(0))],
            expected: Ok(()),
        });
        let middle = add(int(3), int(4));
        rows.push(Row {
            name: "trans_add_refl",
            lean: "EqCertificateExamples の EqProof.check（.trans middle (.add .refl .refl) .refl）/ EqProof.check",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: add(int(3), int(4)),
            right: add(int(3), int(4)),
            nodes: vec![
                EqNode::Refl,
                EqNode::Refl,
                EqNode::Add(EqIx(0), EqIx(1)),
                EqNode::Refl,
                EqNode::Trans {
                    middle: middle.clone(),
                    left: EqIx(2),
                    right: EqIx(3),
                },
            ],
            expected: Ok(()),
        });
        // 右の子が成り立たない `trans`。両方の子を読まない実装はこの行を通る。
        rows.push(Row {
            name: "trans_right_child_needed",
            lean: "EqProofSyntax の EqProof.checkRaw の .trans の両方の子 / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: add(int(3), int(4)),
            right: add(int(3), int(5)),
            nodes: vec![
                EqNode::Refl,
                EqNode::Refl,
                EqNode::Trans {
                    middle,
                    left: EqIx(0),
                    right: EqIx(1),
                },
            ],
            expected: rejected(),
        });

        // `add` は二つの mode で読み、両辺が `Add` でなければ拒否する。
        rows.push(Row {
            name: "add_structural",
            lean: "EqProofSyntax の EqProof.checkRaw の .add（structural）/ EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: add(var(0), int(1)),
            right: add(var(0), int(1)),
            nodes: vec![EqNode::Refl, EqNode::Refl, EqNode::Add(EqIx(0), EqIx(1))],
            expected: Ok(()),
        });
        rows.push(Row {
            name: "add_integer_projection",
            lean: "EqProofSyntax の EqProof.checkRaw の .add（integer）/ EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: add(var(0), int(1)),
            right: add(var(1), int(1)),
            nodes: vec![EqNode::Hyp(0), EqNode::Refl, EqNode::Add(EqIx(0), EqIx(1))],
            expected: Ok(()),
        });
        rows.push(Row {
            name: "add_not_add",
            lean: "EqProofSyntax の EqProof.checkRaw の .add の _ => false / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: var(0),
            right: var(0),
            nodes: vec![EqNode::Refl, EqNode::Refl, EqNode::Add(EqIx(0), EqIx(1))],
            expected: rejected(),
        });

        // `neg` は整数の mode だけで読む。
        rows.push(Row {
            name: "neg_integer",
            lean: "EqProofSyntax の EqProof.checkRaw の .neg（integer）/ EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: neg(var(0)),
            right: neg(var(1)),
            nodes: vec![EqNode::Hyp(0), EqNode::Neg(EqIx(0))],
            expected: Ok(()),
        });
        rows.push(Row {
            name: "neg_structural_rejected",
            lean: "EqProofSyntax の EqProof.checkRaw の .neg の mode の条件 / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: neg(var(0)),
            right: neg(var(0)),
            nodes: vec![EqNode::Refl, EqNode::Neg(EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "neg_not_neg",
            lean: "EqProofSyntax の EqProof.checkRaw の .neg の t と u の形 / EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: var(0),
            right: var(1),
            nodes: vec![EqNode::Hyp(0), EqNode::Neg(EqIx(0))],
            expected: rejected(),
        });

        // `scale` は整数の mode で、証拠の係数が両辺の係数と一致することを要る。
        rows.push(Row {
            name: "scale_integer",
            lean: "EqCertificateExamples の scaled（.scale (-3) (.neg (.hyp 0))）/ EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: scale(-3, neg(var(0))),
            right: scale(-3, neg(var(1))),
            nodes: vec![
                EqNode::Hyp(0),
                EqNode::Neg(EqIx(0)),
                EqNode::Scale(-3, EqIx(1)),
            ],
            expected: Ok(()),
        });
        rows.push(Row {
            name: "scale_coefficient_mismatch",
            lean: "EqProofSyntax の EqProof.checkRaw の .scale の decide (k = m ∧ k = n) / EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: scale(-3, var(0)),
            right: scale(2, var(1)),
            nodes: vec![EqNode::Hyp(0), EqNode::Scale(-3, EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "scale_structural_rejected",
            lean: "EqProofSyntax の EqProof.checkRaw の .scale の mode の条件 / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: scale(-3, var(0)),
            right: scale(-3, var(0)),
            nodes: vec![EqNode::Refl, EqNode::Scale(-3, EqIx(0))],
            expected: rejected(),
        });

        // `hyp` は整数の mode で、前提が `Eq` のときだけ読む。
        rows.push(Row {
            name: "hyp_integer",
            lean: "EqProofSyntax の EqProof.checkRaw の .hyp（integer と .eq）/ EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: var(0),
            right: var(1),
            nodes: vec![EqNode::Hyp(0)],
            expected: Ok(()),
        });
        rows.push(Row {
            name: "hyp_out_of_range",
            lean: "EqCertificateExamples の (EqProof.hyp 1).checkRaw facts .integer / EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: var(0),
            right: var(1),
            nodes: vec![EqNode::Hyp(1)],
            expected: rejected(),
        });
        rows.push(Row {
            name: "hyp_wrong_premise",
            lean: "EqCertificateExamples の (EqProof.hyp 0).checkRaw [compare Boolean ..] / EqProof.checkRaw",
            premises: vec![Pred::Compare {
                sort: Sort::Boolean,
                op: Comparison::Eq,
                left: Term::Boolean(true),
                right: Term::Boolean(true),
            }],
            mode: EqualityMode::Integer,
            left: Term::Boolean(true),
            right: Term::Boolean(true),
            nodes: vec![EqNode::Hyp(0)],
            expected: rejected(),
        });
        rows.push(Row {
            name: "hyp_le_not_equality",
            lean: "checker-cases 第7節の行 46（le を等号として読まない）/ EqProof.checkRaw",
            premises: vec![Pred::Le(var(0), var(1)), Pred::Le(int(0), var(0))],
            mode: EqualityMode::Integer,
            left: var(0),
            right: var(1),
            nodes: vec![EqNode::Hyp(0)],
            expected: rejected(),
        });
        rows.push(Row {
            name: "hyp_swapped_endpoints",
            lean: "EqProofSyntax の EqProof.checkRaw の .hyp の termEq t a ∧ termEq u b / EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: var(1),
            right: var(0),
            nodes: vec![EqNode::Hyp(0)],
            expected: rejected(),
        });
        rows.push(Row {
            name: "hyp_structural_rejected",
            lean: "EqProofSyntax の EqProof.checkRaw の .hyp の mode の条件 / EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Structural,
            left: var(0),
            right: var(1),
            nodes: vec![EqNode::Hyp(0)],
            expected: rejected(),
        });
        // checker-cases 第7節の行 51。`refl` は整数の mode でも構造の一致で読む。
        rows.push(Row {
            name: "refl_integer_structural_value",
            lean: "checker-cases 第7節の行 51（.refl は mode を見ない）/ EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Integer,
            left: Term::Boolean(true),
            right: Term::Boolean(true),
            nodes: vec![EqNode::Refl],
            expected: Ok(()),
        });

        // `field` は同じ欄の参照を要り、子は常に構造の mode で読む。
        rows.push(Row {
            name: "field_refl_structural",
            lean: "EqCertificateExamples の (EqProof.field .refl).checkRaw / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: field(sample_field(), var(0)),
            right: field(sample_field(), var(0)),
            nodes: vec![EqNode::Refl, EqNode::Field(EqIx(0))],
            expected: Ok(()),
        });
        rows.push(Row {
            name: "field_integer_structural_child",
            lean: "EqCertificateExamples の (EqProof.field (.hyp 0)).checkRaw facts .integer / EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: field(sample_field(), var(0)),
            right: field(sample_field(), var(1)),
            nodes: vec![EqNode::Hyp(0), EqNode::Field(EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "field_reference_mismatch",
            lean: "EqCertificateExamples の (EqProof.field .refl).checkRaw（別の構成子）/ EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: field(sample_field(), var(0)),
            right: field(other_field(), var(0)),
            nodes: vec![EqNode::Refl, EqNode::Field(EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "field_integer_refl_same_receiver",
            lean: "EqProofSyntax の EqProof.checkRaw の .field は mode を見ない / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Integer,
            left: field(sample_field(), var(0)),
            right: field(sample_field(), var(0)),
            nodes: vec![EqNode::Refl, EqNode::Field(EqIx(0))],
            expected: Ok(()),
        });

        // `measure` は 7 種すべてで同じ測度の構造の一致を要る。
        for operation in [
            Measure::StringBytes,
            Measure::StringCharacters,
            Measure::ListLength,
            Measure::BytesLength,
            Measure::MapSize,
            Measure::SetSize,
            Measure::CharacterCode,
        ] {
            let name = match operation {
                Measure::StringBytes => "measure_string_bytes",
                Measure::StringCharacters => "measure_string_characters",
                Measure::ListLength => "measure_list_length",
                Measure::BytesLength => "measure_bytes_length",
                Measure::MapSize => "measure_map_size",
                Measure::SetSize => "measure_set_size",
                Measure::CharacterCode => "measure_character_code",
            };
            rows.push(Row {
                name,
                lean: "EqCertificateExamples の measures.map (fun m => (EqProof.measure .refl).checkRaw ...) / EqProof.checkRaw",
                premises: Vec::new(),
                mode: EqualityMode::Structural,
                left: measure(operation.clone(), var(0)),
                right: measure(operation, var(0)),
                nodes: vec![EqNode::Refl, EqNode::Measure(EqIx(0))],
                expected: Ok(()),
            });
        }
        rows.push(Row {
            name: "measure_mismatch",
            lean: "EqCertificateExamples の (EqProof.measure .refl).checkRaw ... stringBytes と stringCharacters / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: measure(Measure::StringBytes, var(0)),
            right: measure(Measure::StringCharacters, var(0)),
            nodes: vec![EqNode::Refl, EqNode::Measure(EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "measure_integer_structural_child",
            lean: "EqCertificateExamples の (EqProof.measure (.hyp 0)).checkRaw facts .integer / EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: measure(Measure::SetSize, var(0)),
            right: measure(Measure::SetSize, var(1)),
            nodes: vec![EqNode::Hyp(0), EqNode::Measure(EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "measure_integer_refl_same_receiver",
            lean: "EqProofSyntax の EqProof.checkRaw の .measure は mode を見ない / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Integer,
            left: measure(Measure::SetSize, var(0)),
            right: measure(Measure::SetSize, var(0)),
            nodes: vec![EqNode::Refl, EqNode::Measure(EqIx(0))],
            expected: Ok(()),
        });

        // 以下は、上の受理の行だけでは区別できない受理の条件を一つずつ落とす
        // ための対照の行である。子を読まない・入れ替えない・比べない変異は、
        // それぞれの行で期待と食い違う。
        rows.push(Row {
            name: "symm_hyp",
            lean: "EqProofSyntax の EqProof.checkRaw の .symm（左右を入れ替える）/ EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: var(1),
            right: var(0),
            nodes: vec![EqNode::Hyp(0), EqNode::Symm(EqIx(0))],
            expected: Ok(()),
        });
        rows.push(Row {
            name: "trans_left_child_needed",
            lean: "EqProofSyntax の EqProof.checkRaw の .trans の左の子 / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: add(int(3), int(4)),
            right: add(int(3), int(5)),
            nodes: vec![
                EqNode::Refl,
                EqNode::Refl,
                EqNode::Trans {
                    middle: add(int(3), int(5)),
                    left: EqIx(0),
                    right: EqIx(1),
                },
            ],
            expected: rejected(),
        });
        rows.push(Row {
            name: "add_left_child_needed",
            lean: "EqProofSyntax の EqProof.checkRaw の .add の左の子 / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: add(var(0), int(1)),
            right: add(var(1), int(1)),
            nodes: vec![EqNode::Refl, EqNode::Refl, EqNode::Add(EqIx(0), EqIx(1))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "add_right_child_needed",
            lean: "EqProofSyntax の EqProof.checkRaw の .add の右の子 / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: add(var(0), int(1)),
            right: add(var(0), int(2)),
            nodes: vec![EqNode::Refl, EqNode::Refl, EqNode::Add(EqIx(0), EqIx(1))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "neg_child_needed",
            lean: "EqProofSyntax の EqProof.checkRaw の .neg の子 / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Integer,
            left: neg(var(0)),
            right: neg(var(1)),
            nodes: vec![EqNode::Refl, EqNode::Neg(EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "scale_not_scale",
            lean: "EqProofSyntax の EqProof.checkRaw の .scale の t と u の形 / EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: var(0),
            right: var(1),
            nodes: vec![EqNode::Hyp(0), EqNode::Scale(-3, EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "scale_left_coefficient_mismatch",
            lean: "EqProofSyntax の EqProof.checkRaw の .scale の decide (k = m) / EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: scale(2, var(0)),
            right: scale(-3, var(1)),
            nodes: vec![EqNode::Hyp(0), EqNode::Scale(-3, EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "scale_child_needed",
            lean: "EqProofSyntax の EqProof.checkRaw の .scale の子 / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Integer,
            left: scale(-3, var(0)),
            right: scale(-3, var(1)),
            nodes: vec![EqNode::Refl, EqNode::Scale(-3, EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "hyp_right_endpoint_mismatch",
            lean: "EqProofSyntax の EqProof.checkRaw の .hyp の termEq u b / EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: var(0),
            right: var(0),
            nodes: vec![EqNode::Hyp(0)],
            expected: rejected(),
        });
        rows.push(Row {
            name: "field_not_field",
            lean: "EqProofSyntax の EqProof.checkRaw の .field の t と u の形 / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: var(0),
            right: var(0),
            nodes: vec![EqNode::Refl, EqNode::Field(EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "field_child_needed",
            lean: "EqProofSyntax の EqProof.checkRaw の .field の子 / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: field(sample_field(), var(0)),
            right: field(sample_field(), var(1)),
            nodes: vec![EqNode::Refl, EqNode::Field(EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "measure_not_measure",
            lean: "EqProofSyntax の EqProof.checkRaw の .measure の t と u の形 / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: var(0),
            right: var(0),
            nodes: vec![EqNode::Refl, EqNode::Measure(EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "measure_child_needed",
            lean: "EqProofSyntax の EqProof.checkRaw の .measure の子 / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: measure(Measure::SetSize, var(0)),
            right: measure(Measure::SetSize, var(1)),
            nodes: vec![EqNode::Refl, EqNode::Measure(EqIx(0))],
            expected: rejected(),
        });

        // `FieldRef` の等号は四つの欄すべてを比べる。構成子の違いは 25 行で、
        // 残る三つの欄の違いをここで確かめる。
        rows.push(Row {
            name: "field_owner_mismatch",
            lean: "EqProofSyntax の EqProof.checkRaw の .field の decide (r = s) の owner / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: field(sample_field(), var(0)),
            right: field(field_ref_with(9, 2, 0, Sort::Integer), var(0)),
            nodes: vec![EqNode::Refl, EqNode::Field(EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "field_position_mismatch",
            lean: "EqProofSyntax の EqProof.checkRaw の .field の decide (r = s) の position / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: field(sample_field(), var(0)),
            right: field(field_ref_with(1, 2, 1, Sort::Integer), var(0)),
            nodes: vec![EqNode::Refl, EqNode::Field(EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "field_result_mismatch",
            lean: "EqProofSyntax の EqProof.checkRaw の .field の decide (r = s) の result / EqProof.checkRaw",
            premises: Vec::new(),
            mode: EqualityMode::Structural,
            left: field(sample_field(), var(0)),
            right: field(field_ref_with(1, 2, 0, Sort::String), var(0)),
            nodes: vec![EqNode::Refl, EqNode::Field(EqIx(0))],
            expected: rejected(),
        });
        rows.push(Row {
            name: "hyp_left_endpoint_mismatch",
            lean: "EqProofSyntax の EqProof.checkRaw の .hyp の termEq t a / EqProof.checkRaw",
            premises: vec![Pred::Eq(var(0), var(1))],
            mode: EqualityMode::Integer,
            left: var(1),
            right: var(1),
            nodes: vec![EqNode::Hyp(0)],
            expected: rejected(),
        });

        for row in rows {
            let (result, usage) = run(row.nodes, &row.premises, row.mode, &row.left, &row.right);
            assert!(usage.used > 0, "{}: 仕事を数える", row.name);
            match row.expected {
                Ok(()) => assert_eq!(result, Ok(()), "{}: {}", row.name, row.lean),
                Err(malformation) => assert_eq!(
                    result,
                    Err(CheckFailure::Malformed(malformation)),
                    "{}: {}",
                    row.name,
                    row.lean
                ),
            }
        }
    }

    /// 整数の等号は `Set` の snapshot の鍵の位置を書き換えられない
    /// （checker-cases 第7節の行 48。Lean の `EqCertificateExamples` の
    /// `dangerous` と `rewritePosition dangerous .integer = false`）。
    #[test]
    fn integer_equality_cannot_rewrite_set_snapshot() {
        let dangerous = Pred::Le(measure(Measure::SetSize, set(vec![Some(var(0))])), int(7));
        let (integer, usage, _) = with_meter(10_000, NoRecord, |meter| {
            rewrite_position(&dangerous, EqualityMode::Integer, meter)
        });
        assert_eq!(integer, Ok(false), "整数の mode の Set の snapshot");
        assert!(usage.used > 0, "位置を数える");

        let (structural, _, _) = with_meter(10_000, NoRecord, |meter| {
            rewrite_position(&dangerous, EqualityMode::Structural, meter)
        });
        assert_eq!(structural, Ok(true), "構造の mode は全ての位置を許す");

        // 等号の証拠自体は `x = y` で成功する。拒否は位置の規則による。
        let (equality, _) = run(
            vec![EqNode::Hyp(0)],
            &[Pred::Eq(var(0), var(1))],
            EqualityMode::Integer,
            &var(0),
            &var(1),
        );
        assert_eq!(equality, Ok(()), "hyp の等号");

        // 位置を開くと観測の鍵が変わる。受理すれば意味が変わる反例である。
        let (left, _, _) = with_meter(10_000, NoRecord, |meter| {
            open_pred(&dangerous, &var(0), Phase::CheckCertificate, meter)
        });
        let (right, _, _) = with_meter(10_000, NoRecord, |meter| {
            open_pred(&dangerous, &int(0), Phase::CheckCertificate, meter)
        });
        assert_ne!(
            left.unwrap(),
            right.unwrap(),
            "snapshot の鍵の位置を開くと述語が変わる"
        );
    }

    /// 整数の等号は列の要素の位置を書き換えられない
    /// （checker-cases 第7節の行 47。`0 ≤ len([□])` の穴）。
    #[test]
    fn integer_equality_cannot_rewrite_list_element() {
        let hole = Pred::Le(
            int(0),
            measure(Measure::ListLength, list(vec![Some(var(0))])),
        );
        let (integer, usage, _) = with_meter(10_000, NoRecord, |meter| {
            rewrite_position(&hole, EqualityMode::Integer, meter)
        });
        assert_eq!(integer, Ok(false), "列の要素の位置");
        // 述語・二項・measure・位置・要素を数える。位置をまとめて積む形への
        // 退行を捕まえるため、仕事の数が入力の節の数以上であることを確かめる。
        assert!(usage.used >= 6, "位置を一つずつ数える（{}）", usage.used);

        let (structural, _, _) = with_meter(10_000, NoRecord, |meter| {
            rewrite_position(&hole, EqualityMode::Structural, meter)
        });
        assert_eq!(structural, Ok(true), "構造の mode は列の要素も許す");

        let (equality, _) = run(
            vec![EqNode::Hyp(0)],
            &[Pred::Eq(var(0), var(1))],
            EqualityMode::Integer,
            &var(0),
            &var(1),
        );
        assert_eq!(equality, Ok(()), "hyp の等号");

        let (left, _, _) = with_meter(10_000, NoRecord, |meter| {
            open_pred(&hole, &var(0), Phase::CheckCertificate, meter)
        });
        let (right, _, _) = with_meter(10_000, NoRecord, |meter| {
            open_pred(&hole, &var(1), Phase::CheckCertificate, meter)
        });
        assert_ne!(
            left.unwrap(),
            right.unwrap(),
            "列の要素を開くと述語が変わる"
        );
    }

    /// 整数の位置の `Add`・`Neg`・`Scale` と、中身の無い位置の数え方を確かめる。
    #[test]
    fn rewrite_position_counts_each_position() {
        // 整数の位置の `Scale(Neg(Add(Var 0, Integer 1)))` は受理する。
        let arithmetic = Pred::Le(scale(-2, neg(add(var(0), int(1)))), int(7));
        let (accepted, usage, _) = with_meter(10_000, NoRecord, |meter| {
            rewrite_position(&arithmetic, EqualityMode::Integer, meter)
        });
        assert_eq!(accepted, Ok(true), "add・neg・scale の下の穴");
        assert!(usage.used >= 6, "節を一つずつ数える（{}）", usage.used);

        // `And`・`Or`・`Not` は整数の位置を再帰して読む。`Compare` など他の
        // 述語は、穴の番号 0 を含まないことだけを要求する。
        let nested = Pred::And(
            Box::new(Pred::Le(var(0), int(7))),
            Box::new(Pred::Not(Box::new(Pred::Or(
                Box::new(Pred::Le(var(0), int(7))),
                Box::new(Pred::Lt(var(0), int(7))),
            )))),
        );
        let (accepted, _, _) = with_meter(10_000, NoRecord, |meter| {
            rewrite_position(&nested, EqualityMode::Integer, meter)
        });
        assert_eq!(accepted, Ok(true), "and・or・not の下の整数の位置");

        let nested_bad = Pred::And(
            Box::new(Pred::Le(var(0), int(7))),
            Box::new(Pred::Not(Box::new(Pred::Le(
                measure(Measure::ListLength, list(vec![Some(var(0))])),
                int(7),
            )))),
        );
        let (rejected_nested, _, _) = with_meter(10_000, NoRecord, |meter| {
            rewrite_position(&nested_bad, EqualityMode::Integer, meter)
        });
        assert_eq!(rejected_nested, Ok(false), "not の下の列の要素");

        let compare = Pred::Compare {
            sort: Sort::Float64,
            op: Comparison::Eq,
            left: var(1),
            right: Term::Float64(0),
        };
        let (accepted, _, _) = with_meter(10_000, NoRecord, |meter| {
            rewrite_position(&compare, EqualityMode::Integer, meter)
        });
        assert_eq!(accepted, Ok(true), "穴を含まない比較");
        let compare_bad = Pred::Compare {
            sort: Sort::Float64,
            op: Comparison::Eq,
            left: var(0),
            right: Term::Float64(0),
        };
        let (rejected_compare, _, _) = with_meter(10_000, NoRecord, |meter| {
            rewrite_position(&compare_bad, EqualityMode::Integer, meter)
        });
        assert_eq!(rejected_compare, Ok(false), "比較の穴");

        for pred in [Pred::True, Pred::False] {
            let (accepted, _, _) = with_meter(10_000, NoRecord, |meter| {
                rewrite_position(&pred, EqualityMode::Integer, meter)
            });
            assert_eq!(accepted, Ok(true), "項を持たない述語");
        }

        // 一つの項を読む原子の述語も、穴の番号 0 を拒否する。
        let atomic_rows: Vec<(&'static str, Pred)> = vec![
            (
                "float_class",
                Pred::FloatClass {
                    width: FloatWidth::Binary64,
                    class: FloatClass::Finite,
                    value: var(0),
                },
            ),
            ("decimal_represented", Pred::DecimalRepresented(var(0))),
            (
                "characters_in",
                Pred::CharactersIn {
                    text: var(0),
                    lo: 'a',
                    hi: 'z',
                },
            ),
            (
                "member",
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: var(0),
                    range: scope::Range::Top,
                },
            ),
            (
                "constructor_is",
                Pred::ConstructorIs {
                    value: var(0),
                    constructor: ConName::empty(),
                },
            ),
        ];
        for (name, pred) in atomic_rows {
            let (rejected_atom, _, _) = with_meter(10_000, NoRecord, |meter| {
                rewrite_position(&pred, EqualityMode::Integer, meter)
            });
            assert_eq!(rejected_atom, Ok(false), "{name}: 原子の穴");
        }

        // 中身の無い位置だけの長い列も、位置ごとに数える。全部 `None` なら
        // 穴は無いので受理する。
        let slots = usize::try_from(if cfg!(feature = "gc-stress") {
            1_000
        } else {
            100_000
        })
        .unwrap();
        let long = Pred::Le(
            measure(Measure::ListLength, list(vec![None; slots])),
            int(7),
        );
        let (accepted, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            rewrite_position(&long, EqualityMode::Integer, meter)
        });
        assert_eq!(accepted, Ok(true), "中身の無い位置の長い列");
        assert!(
            usage.used >= u64::try_from(slots).unwrap(),
            "位置の数だけ数える（{} 個の位置で {} 操作）",
            slots,
            usage.used
        );

        // 最後の位置に穴があれば拒否する。早く返して残りを捨てる形でも結果は
        // 同じだが、上の使用数の確かめが位置の数え方を守る。
        let mut items = vec![None; slots];
        if let Some(last) = items.last_mut() {
            *last = Some(var(0));
        }
        let trailing = Pred::Le(measure(Measure::ListLength, list(items)), int(7));
        let (rejected_position, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            rewrite_position(&trailing, EqualityMode::Integer, meter)
        });
        assert_eq!(rejected_position, Ok(false), "最後の位置の穴");
    }
}
