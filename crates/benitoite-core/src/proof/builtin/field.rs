//! 欄の関係と、関係の下で原子を移す有限の候補（Lean の `FieldRelationSyntax` と
//! `BuiltinSchema.fieldCandidates`・`measuredCandidates`）。
//!
//! 欄の関係は、二つの値の等号を sort ごとに観測できる形へ広げる。連言は Lean の
//! `foldr` と同じ右の入れ子にし、構成子の列は渡された葉の順に辿る。関係の下で
//! 二つの原子を双方向へ移す候補は、Lean の `fieldTransfer` と同じく
//! `implies (and R p) q` と `implies (and R q) p` の二節にする。
//!
//! 入力の複製と述語の節の生成は、その仕事の直前に計上する。上限が尽きたら、その
//! 節を作らずに `Err(ProofStop::StepsExhausted)` を返す（設計書 01-12「Refinement coefficients
//! and primitive-operation accounting」）。仕事は呼び出し側が渡した段 `phase` で数える（検査器は
//! `Phase::CheckCertificate`、探索は `Phase::Search` を渡す）。

use super::super::closed::same_closed_observation;
use super::super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::super::term::{clone_pred, clone_term};
use crate::proof::regex::RegexCompareForm;
use crate::types::refine::{
    Comparison, ConName, FloatClass, FloatWidth, Measure, Pred, Sort, Term, regex_match_app,
    regex_pattern_app,
};

/// `fieldCandidates` の比較の項を作る 7 sort（Lean の `FieldRelation.Scalar`）。
const SCALAR_SORTS: [Sort; 7] = [
    Sort::Character,
    Sort::Decimal,
    Sort::Float64,
    Sort::Float32,
    Sort::Boolean,
    Sort::String,
    Sort::Unit,
];

/// `fieldCandidates` の比較を並べる 6 比較（Lean の `comparisons`）。
const COMPARISONS: [Comparison; 6] = [
    Comparison::Eq,
    Comparison::Ne,
    Comparison::Lt,
    Comparison::Le,
    Comparison::Gt,
    Comparison::Ge,
];

/// `floatFieldRelation` の分類を並べる 6 類（Lean の `classes`）。
const FLOAT_CLASSES: [FloatClass; 6] = [
    FloatClass::Finite,
    FloatClass::Nan,
    FloatClass::PositiveInfinity,
    FloatClass::NegativeInfinity,
    FloatClass::PositiveZero,
    FloatClass::NegativeZero,
];

/// `measuredCandidates` が結ぶ 7 測度（Lean の `measures`）。
const MEASURES: [Measure; 7] = [
    Measure::StringBytes,
    Measure::StringCharacters,
    Measure::ListLength,
    Measure::BytesLength,
    Measure::MapSize,
    Measure::SetSize,
    Measure::CharacterCode,
];

/// 二つの値の関係を、sort ごとに観測できる述語にする（Lean の `fieldRelation`）。
///
/// `measure` があれば、その測度の等号だけを返す。なければ sort の観測の形を返す。
/// 連言は Lean の `foldr` と同じ右の入れ子にし、`data` の構成子は渡された順に
/// 葉へ並べる。`target` の関係は Lean と同じく常に真である。
pub fn field_relation<S: ActionSink>(
    sort: &Sort,
    constructors: &[ConName],
    measure: Option<Measure>,
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    if let Some(measure) = measure {
        let left = measure_term(&measure, left, phase, meter)?;
        let right = measure_term(&measure, right, phase, meter)?;
        return equal(left, right, phase, meter);
    }
    match sort {
        Sort::Integer => {
            let left = clone_term(left, phase, meter)?;
            let right = clone_term(right, phase, meter)?;
            equal(left, right, phase, meter)
        }
        Sort::Float64 => float_field_relation(&FloatWidth::Binary64, left, right, phase, meter),
        Sort::Float32 => float_field_relation(&FloatWidth::Binary32, left, right, phase, meter),
        Sort::Character => {
            let comparison = compare_pred(sort, &Comparison::Eq, left, right, phase, meter)?;
            let left_code = measure_term(&Measure::CharacterCode, left, phase, meter)?;
            let right_code = measure_term(&Measure::CharacterCode, right, phase, meter)?;
            let codes = equal(left_code, right_code, phase, meter)?;
            conjunction(comparison, codes, phase, meter)
        }
        Sort::String => {
            let comparison = compare_pred(sort, &Comparison::Eq, left, right, phase, meter)?;
            let left_bytes = measure_term(&Measure::StringBytes, left, phase, meter)?;
            let right_bytes = measure_term(&Measure::StringBytes, right, phase, meter)?;
            let bytes = equal(left_bytes, right_bytes, phase, meter)?;
            let left_characters = measure_term(&Measure::StringCharacters, left, phase, meter)?;
            let right_characters = measure_term(&Measure::StringCharacters, right, phase, meter)?;
            let characters = equal(left_characters, right_characters, phase, meter)?;
            let measures = conjunction(bytes, characters, phase, meter)?;
            conjunction(comparison, measures, phase, meter)
        }
        Sort::Decimal | Sort::Boolean | Sort::Unit => {
            compare_pred(sort, &Comparison::Eq, left, right, phase, meter)
        }
        Sort::List => {
            let measures = measure_equality(&Measure::ListLength, left, right, phase, meter)?;
            let left = clone_term(left, phase, meter)?;
            let right = clone_term(right, phase, meter)?;
            meter.work(phase, Operation::Element)?;
            let equal = Pred::ObsEq(Sort::List, left, right);
            conjunction(measures, equal, phase, meter)
        }
        Sort::Bytes => measure_equality(&Measure::BytesLength, left, right, phase, meter),
        Sort::Map => measure_equality(&Measure::MapSize, left, right, phase, meter),
        Sort::Set => measure_equality(&Measure::SetSize, left, right, phase, meter),
        Sort::Data => {
            let constructors = constructor_field_relation(constructors, left, right, phase, meter)?;
            let equal = data_eq_pred(left, right, phase, meter)?;
            conjunction(constructors, equal, phase, meter)
        }
        Sort::Target(_) => truth(phase, meter),
    }
}

/// 欄の関係の下で原子を移す候補を作る
/// （Lean の `BuiltinSchema.fieldCandidates`）。
///
/// 引数の形と sort が Lean の腕に合うときだけ、`fieldTransfer` の二節を
/// 比較・構成子・文字の範囲・分類の順に返す。合わないときは空の列を返す
/// （Lean の `_ => []`）。
pub fn field_candidates<S: ActionSink>(
    sort: &Sort,
    constructors: &[ConName],
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    match arguments {
        [left, right, third] => {
            let mut out = Vec::new();
            if SCALAR_SORTS.iter().any(|scalar| scalar == sort) {
                for comparison in &COMPARISONS {
                    let first = compare_pred(sort, comparison, left, third, phase, meter)?;
                    let second = compare_pred(sort, comparison, right, third, phase, meter)?;
                    out.extend(field_transfer(
                        sort,
                        constructors,
                        left,
                        right,
                        [first, second],
                        phase,
                        meter,
                    )?);
                    let first = compare_pred(sort, comparison, third, left, phase, meter)?;
                    let second = compare_pred(sort, comparison, third, right, phase, meter)?;
                    out.extend(field_transfer(
                        sort,
                        constructors,
                        left,
                        right,
                        [first, second],
                        phase,
                        meter,
                    )?);
                }
            }
            if let Some(name) = data_member_name(sort, constructors, third, phase, meter)? {
                let first = constructor_is(left, &name, phase, meter)?;
                let second = constructor_is(right, &name, phase, meter)?;
                out.extend(field_transfer(
                    sort,
                    constructors,
                    left,
                    right,
                    [first, second],
                    phase,
                    meter,
                )?);
            }
            if matches!(sort, Sort::String) {
                for form in [
                    RegexCompareForm::EqTrue,
                    RegexCompareForm::EqFalse,
                    RegexCompareForm::NeTrue,
                ] {
                    let first = regex_match_atom_form(left, third, form, phase, meter)?;
                    let second = regex_match_atom_form(right, third, form, phase, meter)?;
                    out.extend(field_transfer(
                        sort,
                        constructors,
                        left,
                        right,
                        [first, second],
                        phase,
                        meter,
                    )?);
                    let first = regex_match_atom_form(third, left, form, phase, meter)?;
                    let second = regex_match_atom_form(third, right, form, phase, meter)?;
                    out.extend(field_transfer(
                        sort,
                        constructors,
                        left,
                        right,
                        [first, second],
                        phase,
                        meter,
                    )?);
                }
            }
            Ok(out)
        }
        [left, right, Term::Character(lo), Term::Character(hi)] => {
            let mut out = Vec::new();
            if matches!(sort, Sort::String) {
                let first = characters_in(left, *lo, *hi, phase, meter)?;
                let second = characters_in(right, *lo, *hi, phase, meter)?;
                out.extend(field_transfer(
                    sort,
                    constructors,
                    left,
                    right,
                    [first, second],
                    phase,
                    meter,
                )?);
            }
            Ok(out)
        }
        [left, right] => {
            let width = match sort {
                Sort::Float32 => Some(FloatWidth::Binary32),
                Sort::Float64 => Some(FloatWidth::Binary64),
                Sort::Integer
                | Sort::Character
                | Sort::Decimal
                | Sort::Boolean
                | Sort::Unit
                | Sort::String
                | Sort::List
                | Sort::Bytes
                | Sort::Map
                | Sort::Set
                | Sort::Data
                | Sort::Target(_) => None,
            };
            let mut out = Vec::new();
            if let Some(width) = width {
                for class in &FLOAT_CLASSES {
                    let first = float_class_atom(&width, class, left, phase, meter)?;
                    let second = float_class_atom(&width, class, right, phase, meter)?;
                    out.extend(field_transfer(
                        sort,
                        constructors,
                        left,
                        right,
                        [first, second],
                        phase,
                        meter,
                    )?);
                }
            }
            if matches!(sort, Sort::String) {
                for form in [
                    RegexCompareForm::EqTrue,
                    RegexCompareForm::EqFalse,
                    RegexCompareForm::NeTrue,
                ] {
                    let first = regex_pattern_atom_form(left, form, phase, meter)?;
                    let second = regex_pattern_atom_form(right, form, phase, meter)?;
                    out.extend(field_transfer(
                        sort,
                        constructors,
                        left,
                        right,
                        [first, second],
                        phase,
                        meter,
                    )?);
                }
            }
            Ok(out)
        }
        _ => Ok(Vec::new()),
    }
}

/// 同じ閉じた観測を持つ二項について、7 測度の等号を順に返す
/// （Lean の `BuiltinSchema.measuredCandidates`）。
///
/// 閉性・観測の成功・観測の一致のどれかを欠く項では候補を作らない。
/// 測度の部分評価が不能でも、閉じた観測が同じなら候補を作る（Lean と同じ）。
pub fn measured_candidates<S: ActionSink>(
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    if !same_closed_observation(left, right, phase, meter)? {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for measure in &MEASURES {
        let left = measure_term(measure, left, phase, meter)?;
        let right = measure_term(measure, right, phase, meter)?;
        out.push(equal(left, right, phase, meter)?);
    }
    Ok(out)
}

/// `dataEq` の節を作る。両辺を複製し、複製と節の生成を数える。
fn data_eq_pred<S: ActionSink>(
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let left = clone_term(left, phase, meter)?;
    let right = clone_term(right, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Pred::ObsEq(Sort::Data, left, right))
}

/// 二つの値の関係を、その sort の観測の連言で表す（Lean の `floatFieldRelation`）。
///
/// 最初の節は IEEE の等号か両辺が NaN であること、残りの六節は分類ごとの同値で
/// ある。Lean の `foldr` と同じく、類の列を後ろから包んで右の入れ子にする。
fn float_field_relation<S: ActionSink>(
    width: &FloatWidth,
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let sort = float_sort(width);
    let equality = compare_pred(&sort, &Comparison::Eq, left, right, phase, meter)?;
    let left_nan = float_class_atom(width, &FloatClass::Nan, left, phase, meter)?;
    let right_nan = float_class_atom(width, &FloatClass::Nan, right, phase, meter)?;
    let both_nan = conjunction(left_nan, right_nan, phase, meter)?;
    let first = disjunction(equality, both_nan, phase, meter)?;

    let mut rest = truth(phase, meter)?;
    for class in FLOAT_CLASSES.iter().rev() {
        let left = float_class_atom(width, class, left, phase, meter)?;
        let right = float_class_atom(width, class, right, phase, meter)?;
        let same = predicate_iff(left, right, phase, meter)?;
        rest = conjunction(same, rest, phase, meter)?;
    }
    conjunction(first, rest, phase, meter)
}

/// 構成子の有限列の各判定を保存する連言（Lean の `constructorFieldRelation`）。
///
/// 構成子は渡された葉の順に、Lean の `foldr` と同じ右の入れ子で並べる。
fn constructor_field_relation<S: ActionSink>(
    constructors: &[ConName],
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let mut rest = truth(phase, meter)?;
    for constructor in constructors.iter().rev() {
        let left = constructor_is(left, constructor, phase, meter)?;
        let right = constructor_is(right, constructor, phase, meter)?;
        let same = predicate_iff(left, right, phase, meter)?;
        rest = conjunction(same, rest, phase, meter)?;
    }
    Ok(rest)
}

/// 欄の関係の下で二つの原子を双方向へ移す二節（Lean の `fieldTransfer`）。
///
/// `R` を一度作り、逆向きの節のために複製する。二つの節は
/// `implies (and R p) q` と `implies (and R q) p` である。
pub(in crate::proof) fn field_transfer<S: ActionSink>(
    sort: &Sort,
    constructors: &[ConName],
    left: &Term,
    right: &Term,
    atoms: [Pred; 2],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [first, second] = atoms;
    let relation = field_relation(sort, constructors, None, left, right, phase, meter)?;
    let reverse_relation = clone_pred(&relation, phase, meter)?;
    let reverse_first = clone_pred(&first, phase, meter)?;
    let reverse_second = clone_pred(&second, phase, meter)?;
    let forward = transfer_clause(relation, first, second, phase, meter)?;
    let backward = transfer_clause(
        reverse_relation,
        reverse_second,
        reverse_first,
        phase,
        meter,
    )?;
    Ok(vec![forward, backward])
}

/// 一つの移送の節 `implies (and R p) q`。
fn transfer_clause<S: ActionSink>(
    relation: Pred,
    atom: Pred,
    conclusion: Pred,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let premise = conjunction(relation, atom, phase, meter)?;
    implication(premise, conclusion, phase, meter)
}

/// 二つの判定が一致すること（Lean の `predicateIff`）。
///
/// `or (and p q) (and (not p) (not q))` を作る。二つ目の連言のために、一方の
/// 判定を複製する。
fn predicate_iff<S: ActionSink>(
    left: Pred,
    right: Pred,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let reverse_left = clone_pred(&left, phase, meter)?;
    let reverse_right = clone_pred(&right, phase, meter)?;
    let both = conjunction(left, right, phase, meter)?;
    let neither = conjunction(
        negation(reverse_left, phase, meter)?,
        negation(reverse_right, phase, meter)?,
        phase,
        meter,
    )?;
    disjunction(both, neither, phase, meter)
}

/// 幅に対応する float の sort（Lean の `floatSort`）。
fn float_sort(width: &FloatWidth) -> Sort {
    match width {
        FloatWidth::Binary32 => Sort::Float32,
        FloatWidth::Binary64 => Sort::Float64,
    }
}

/// `measure m t` の等号（`data` 以外の観測の関係）。
fn measure_equality<S: ActionSink>(
    measure: &Measure,
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let left = measure_term(measure, left, phase, meter)?;
    let right = measure_term(measure, right, phase, meter)?;
    equal(left, right, phase, meter)
}

/// data の三引数の腕で、三つ目の文字列が構成子の列に含まれるかを調べる。
///
/// sort が data で三つ目が文字列の定数のときだけ調べる（Lean の
/// `| .data, .string c =>` の腕）。
fn data_member_name<S: ActionSink>(
    sort: &Sort,
    constructors: &[ConName],
    third: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ConName>, ProofStop> {
    if !matches!(sort, Sort::Data) {
        return Ok(None);
    }
    let Term::String(text) = third else {
        return Ok(None);
    };
    member_name(constructors, text, phase, meter)
}

/// 構成子の列に、字面 `text` の構成子が含まれるかを調べ、含まれればその名前を返す。
///
/// 構成子の数と字面の byte の比較を数える。宣言された名前どうしは束縛の番号で
/// 比べ、宣言された名前と字面だけの名前は、`from_text` が正規の `#<n>` を
/// 宣言された名前にするので一致しない。
fn member_name<S: ActionSink>(
    constructors: &[ConName],
    text: &str,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<ConName>, ProofStop> {
    let wanted = copy_name(text, phase, meter)?;
    for constructor in constructors {
        if names_equal(constructor, &wanted, phase, meter)? {
            return Ok(Some(wanted));
        }
    }
    Ok(None)
}

/// 二つの構成子の名前が等しいかを、可変長の比較を数えながら調べる。
fn names_equal<S: ActionSink>(
    left: &ConName,
    right: &ConName,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    match (left.binding(), right.binding()) {
        (Some(left), Some(right)) => {
            meter.work(phase, Operation::CompareWord)?;
            Ok(left == right)
        }
        (None, None) => {
            let left = left.text();
            let right = right.text();
            names_text_equal(&left, &right, phase, meter)
        }
        // 字面だけの名前は正規の `#<n>` を持たないので、宣言された名前とは一致しない。
        _ => Ok(false),
    }
}

/// 二つの字面が等しいかを、byte ごとの読取りと比較を数えながら調べる。
///
/// 長さが違えば、byte を読まずに異なると決める（`proof::term` の比較と同じ）。
fn names_text_equal<S: ActionSink>(
    left: &str,
    right: &str,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    if left.len() != right.len() {
        return Ok(false);
    }
    for (left, right) in left.bytes().zip(right.bytes()) {
        meter.work(phase, Operation::ReadByte)?;
        meter.work(phase, Operation::ReadByte)?;
        meter.work(phase, Operation::CompareByte)?;
        if left != right {
            return Ok(false);
        }
    }
    Ok(true)
}

/// 字面から構成子の名前を作る。字面の byte の読取りを数える。
fn copy_name<S: ActionSink>(
    text: &str,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<ConName, ProofStop> {
    let count = u64::try_from(text.len()).map_err(|_| ProofStop::Malformed)?;
    meter.work_many(phase, Operation::ReadByte, count)?;
    Ok(ConName::from_text(text))
}

/// `regexMatch` の比較の三つの形の原子を作る。
pub(in crate::proof) fn regex_match_atom_form<S: ActionSink>(
    text: &Term,
    pattern: &Term,
    form: RegexCompareForm,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let text = clone_term(text, phase, meter)?;
    let pattern = clone_term(pattern, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    let application = regex_match_app(text, pattern);
    meter.work(phase, Operation::Element)?;
    let (op, value) = match form {
        RegexCompareForm::EqTrue => (Comparison::Eq, true),
        RegexCompareForm::EqFalse => (Comparison::Eq, false),
        RegexCompareForm::NeTrue => (Comparison::Ne, true),
    };
    Ok(Pred::Compare {
        sort: Sort::Boolean,
        op,
        left: application,
        right: Term::Boolean(value),
    })
}

/// `regexMatch(text, pattern) = true` の原子を作る。
pub(super) fn regex_match_atom<S: ActionSink>(
    text: &Term,
    pattern: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    regex_match_atom_form(text, pattern, RegexCompareForm::EqTrue, phase, meter)
}

/// `regexPattern` の比較の三つの形の原子を作る。
pub(in crate::proof) fn regex_pattern_atom_form<S: ActionSink>(
    pattern: &Term,
    form: RegexCompareForm,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let pattern = clone_term(pattern, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    let application = regex_pattern_app(pattern);
    meter.work(phase, Operation::Element)?;
    let (op, value) = match form {
        RegexCompareForm::EqTrue => (Comparison::Eq, true),
        RegexCompareForm::EqFalse => (Comparison::Eq, false),
        RegexCompareForm::NeTrue => (Comparison::Ne, true),
    };
    Ok(Pred::Compare {
        sort: Sort::Boolean,
        op,
        left: application,
        right: Term::Boolean(value),
    })
}

/// `regexPattern(pattern) = true` の原子を作る。
pub(super) fn regex_pattern_atom<S: ActionSink>(
    pattern: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    regex_pattern_atom_form(pattern, RegexCompareForm::EqTrue, phase, meter)
}

/// `compare sort op a b` の節を作る。両辺を複製し、複製と節の生成を数える。
fn compare_pred<S: ActionSink>(
    sort: &Sort,
    op: &Comparison,
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let left = clone_term(left, phase, meter)?;
    let right = clone_term(right, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Pred::Compare {
        sort: sort.clone(),
        op: op.clone(),
        left,
        right,
    })
}

/// `measure m t` の節を作る。引数の項を複製し、複製と節の生成を数える。
fn measure_term<S: ActionSink>(
    measure: &Measure,
    argument: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    let argument = clone_term(argument, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Term::Measure(measure.clone(), Box::new(argument)))
}

/// `charactersIn t lo hi` の節を作る。文字列の項を複製し、複製と節の生成を数える。
fn characters_in<S: ActionSink>(
    text: &Term,
    lo: char,
    hi: char,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let text = clone_term(text, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Pred::CharactersIn { text, lo, hi })
}

/// `constructorIs t c` の節を作る。値の項を複製し、複製と節の生成を数える。
fn constructor_is<S: ActionSink>(
    value: &Term,
    constructor: &ConName,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let value = clone_term(value, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Pred::ConstructorIs {
        value,
        constructor: constructor.clone(),
    })
}

/// 幅の類の原子（Lean の `.floatClass w c a`）。値の項を複製する。
fn float_class_atom<S: ActionSink>(
    width: &FloatWidth,
    class: &FloatClass,
    value: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let value = clone_term(value, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Pred::FloatClass {
        width: width.clone(),
        class: class.clone(),
        value,
    })
}

/// 常に成り立つ述語の節を作り、その生成を数える。
fn truth<S: ActionSink>(phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Pred, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Pred::True)
}

/// 等号の節を一つ作り、その生成を数える。
fn equal<S: ActionSink>(
    left: Term,
    right: Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Pred::Eq(left, right))
}

/// 二つの述語の連言を作り、その生成を数える。
fn conjunction<S: ActionSink>(
    left: Pred,
    right: Pred,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Pred::And(Box::new(left), Box::new(right)))
}

/// 二つの述語の選言を作り、その生成を数える。
fn disjunction<S: ActionSink>(
    left: Pred,
    right: Pred,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Pred::Or(Box::new(left), Box::new(right)))
}

/// 述語の否定を作り、その生成を数える。
fn negation<S: ActionSink>(
    argument: Pred,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Pred::Not(Box::new(argument)))
}

/// Lean の `implies p q`（`or (not p) q`）を作り、二つの節の生成を数える。
fn implication<S: ActionSink>(
    left: Pred,
    right: Pred,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let left = negation(left, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Pred::Or(Box::new(left), Box::new(right)))
}
