//! 登録済みの論理補題の候補（Lean の `BuiltinSchema.candidates`）。
//!
//! 補題の引数から、その補題が登録する述語の候補を Lean と同じ順と形で作る。
//! 候補は引数の項を共有できず、現れるたびに複製する。複製の訪問と生成、及び
//! 候補の節の生成を、その仕事の直前に計上する。上限が尽きたら、その節を作らずに
//! `Err(ProofStop::StepsExhausted)` を返す（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
//!
//! この関数は探索の葉の生成と、証明書の葉の raw の検査の双方で使う。仕事は
//! 呼び出し側が渡した段 `phase` で数える（検査器は `Phase::CheckCertificate`、
//! 探索は `Phase::Search` を渡す）。補題の引数の形が Lean の腕と合わないときは、
//! Lean の `_ => []` と同じく空の列を返す。

use super::super::certificate::BuiltinLemma;
use super::super::closed::{
    constructors_equal, data_see_in, observe_as_list_closed, term_is_closed,
};
use super::super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::super::term::{clone_term, term_eq};
use super::field;
use crate::proof::regex::{canonical_patterns, meter_regex_witness};
use crate::string_pattern::{
    RegexArena, RegexId, chars_within, check_witness, length_bounds, parse,
};
use crate::types::refine::{
    Comparison, ConName, ErasedTy, FieldRef, FloatClass, FloatWidth, LogicBuiltin, Measure, Pred,
    Sort, SortSlot, SymbolRef, Term, list_at_app, list_slice_app, list_slice_sig, logic_app,
};
use crate::types::scope;

/// `measureNonnegative` が作る 7 種の measure（Lean の `BuiltinSchema.measures`）。
const MEASURES: [Measure; 7] = [
    Measure::StringBytes,
    Measure::StringCharacters,
    Measure::ListLength,
    Measure::BytesLength,
    Measure::MapSize,
    Measure::SetSize,
    Measure::CharacterCode,
];

/// `compareComplement` の等号と非等号を作る 7 sort（Lean の `scalarSorts`）。
const SCALAR_SORTS: [Sort; 7] = [
    Sort::Character,
    Sort::Decimal,
    Sort::Float64,
    Sort::Float32,
    Sort::Boolean,
    Sort::String,
    Sort::Unit,
];

/// `compareComplement` の順序の補元を作る 2 sort（Lean の順序を持つ scalar）。
const ORDERED_SORTS: [Sort; 2] = [Sort::Character, Sort::Decimal];

/// `sameObservation` が観測する 16 sort（Lean の `sorts`）。
const OBSERVATION_SORTS: [Sort; 16] = [
    Sort::Integer,
    Sort::Character,
    Sort::Float64,
    Sort::Float32,
    Sort::Decimal,
    Sort::Boolean,
    Sort::Unit,
    Sort::String,
    Sort::List,
    Sort::Bytes,
    Sort::Map,
    Sort::Set,
    Sort::Data,
    Sort::Target(scope::Kind::Path),
    Sort::Target(scope::Kind::Host),
    Sort::Target(scope::Kind::Endpoint),
];

/// `scalarOrder` の順序の規則を並べる 4 sort（Lean の `orderedScalarSorts`）。
const ORDERED_SCALAR_SORTS: [Sort; 4] =
    [Sort::Character, Sort::Decimal, Sort::Float64, Sort::Float32];

/// `scalarOrder` の等号の規則を並べる 3 sort（Lean の `equalityScalarSorts`）。
const EQUALITY_SCALAR_SORTS: [Sort; 3] = [Sort::Boolean, Sort::String, Sort::Unit];

/// `characterCompare` が全比較について作る 6 比較（Lean の `comparisons`）。
const COMPARISONS: [Comparison; 6] = [
    Comparison::Eq,
    Comparison::Ne,
    Comparison::Lt,
    Comparison::Le,
    Comparison::Gt,
    Comparison::Ge,
];

/// `floatCompareClass` が分類の規則を並べる 2 幅（Lean の `[binary32, binary64]`）。
const FLOAT_WIDTHS: [FloatWidth; 2] = [FloatWidth::Binary32, FloatWidth::Binary64];

/// `floatCompareClass` が分類する 6 類（Lean の `classes`）。
const FLOAT_CLASSES: [FloatClass; 6] = [
    FloatClass::Finite,
    FloatClass::Nan,
    FloatClass::PositiveInfinity,
    FloatClass::NegativeInfinity,
    FloatClass::PositiveZero,
    FloatClass::NegativeZero,
];

/// `scalarOrder` の規則（Lean の `ScalarRule`）。順序を持つ sort は全ての規則を、
/// 等号だけを持つ sort は `EqSymm`・`EqTrans` だけを使う。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ScalarRule {
    EqSymm,
    EqTrans,
    LtTrans,
    LeTrans,
    LtLe,
    LeLt,
}

/// 順序を持つ sort の 6 規則（Lean の `scalarRules` の順）。
const SCALAR_RULES: [ScalarRule; 6] = [
    ScalarRule::EqSymm,
    ScalarRule::EqTrans,
    ScalarRule::LtTrans,
    ScalarRule::LeTrans,
    ScalarRule::LtLe,
    ScalarRule::LeLt,
];

/// 等号だけを持つ sort の 2 規則（Lean の `equalityRules` の順）。
const EQUALITY_RULES: [ScalarRule; 2] = [ScalarRule::EqSymm, ScalarRule::EqTrans];

/// 補題の引数から候補を Lean と同じ順と集合で作る
/// （Lean の `BuiltinSchema.candidates`）。
///
/// `measureNonnegative`・`booleanApart`・`compareComplement`・`charactersSubset`・
/// `constructorApart`・`sameObservation`・`scalarOrder`・`characterCodeRange`・
/// `characterCompare`・`floatCompareClass`・`listValueLength` の候補と、`fieldAtom`・
/// `measured` の候補（`field::field_candidates`・`field::measured_candidates`）を作る。
/// `closed`・`lengthNonnegative` の候補は空である（Lean の `_ => []`）。
/// 引数の数と形が合わない腕も空の列を返す。候補の入口はこの関数一つであり、
/// 葉の検査（`check_raw`）と探索の葉の生成は同じ列を受ける。
pub fn candidates<S: ActionSink>(
    lemma: &BuiltinLemma,
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    match lemma {
        BuiltinLemma::MeasureNonnegative => measure_nonnegative(arguments, phase, meter),
        BuiltinLemma::BooleanApart => boolean_apart(arguments, phase, meter),
        BuiltinLemma::CompareComplement => compare_complement(arguments, phase, meter),
        BuiltinLemma::CharactersSubset => characters_subset(arguments, phase, meter),
        BuiltinLemma::ConstructorApart => constructor_apart(arguments, phase, meter),
        BuiltinLemma::SameObservation => same_observation(arguments, phase, meter),
        BuiltinLemma::ScalarOrder => scalar_order(arguments, phase, meter),
        BuiltinLemma::CharacterCodeRange => character_code_range(arguments, phase, meter),
        BuiltinLemma::CharacterCompare => character_compare(arguments, phase, meter),
        BuiltinLemma::FloatCompareClass => float_compare_class(arguments, phase, meter),
        // 欄の原子と測度の関係は、`builtin::field` の候補と同じ列を返す。
        BuiltinLemma::FieldAtom { sort, constructors } => {
            field::field_candidates(sort, constructors, arguments, phase, meter)
        }
        BuiltinLemma::Measured => match arguments {
            [left, right] => field::measured_candidates(left, right, phase, meter),
            _ => Ok(Vec::new()),
        },
        BuiltinLemma::ListValueLength => list_value_length(arguments, phase, meter),
        BuiltinLemma::DataEqRefl => data_eq_refl(arguments, phase, meter),
        // 鎖の葉の候補は空である（検査は参照した事実で決める。Lean の `.dataEqChain, _ => []`）。
        BuiltinLemma::DataEqChain => Ok(Vec::new()),
        BuiltinLemma::DataEqClosed => data_eq_closed(arguments, phase, meter),
        BuiltinLemma::DataEqFieldCongr {
            reference,
            constructors,
        } => data_eq_field_congr(reference, constructors, arguments, phase, meter),
        BuiltinLemma::DataEqConstructedField {
            reference,
            constructors,
        } => data_eq_constructed_field(reference, constructors, arguments, phase, meter),
        BuiltinLemma::DivMod => div_mod(arguments, phase, meter),
        BuiltinLemma::ListSliceLength => list_slice_length(arguments, phase, meter),
        BuiltinLemma::ListAtSlice {
            sort,
            constructors,
            result_data,
        } => list_at_slice(sort, constructors, result_data, arguments, phase, meter),
        BuiltinLemma::ListSliceWhole => list_slice_whole(arguments, phase, meter),
        BuiltinLemma::RegexUnsat { pos, neg, witness } => {
            regex_unsat(pos, neg, witness, arguments, phase, meter)
        }
        BuiltinLemma::RegexLength { pattern } => regex_length(pattern, arguments, phase, meter),
        BuiltinLemma::RegexChars { pattern, lo, hi } => {
            regex_chars(pattern, *lo, *hi, arguments, phase, meter)
        }
        BuiltinLemma::CharactersBytes { lo, hi } => {
            characters_bytes(*lo, *hi, arguments, phase, meter)
        }
        BuiltinLemma::RegexPatternOfMatch => regex_pattern_of_match(arguments, phase, meter),
        // 閉じた葉と長さの葉の候補は空である（Lean の `_ => []`）。
        BuiltinLemma::Closed | BuiltinLemma::LengthNonnegative => Ok(Vec::new()),
    }
}

fn regex_conjunction<S: ActionSink>(
    mut atoms: Vec<Pred>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let Some(mut current) = atoms.pop() else {
        meter.work(phase, Operation::Element)?;
        return Ok(Pred::True);
    };
    while let Some(atom) = atoms.pop() {
        current = conjunction(atom, current, phase, meter)?;
    }
    Ok(current)
}

fn regex_disjunction<S: ActionSink>(
    mut atoms: Vec<Pred>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let Some(mut current) = atoms.pop() else {
        meter.work(phase, Operation::Element)?;
        return Ok(Pred::False);
    };
    while let Some(atom) = atoms.pop() {
        current = disjunction(atom, current, phase, meter)?;
    }
    Ok(current)
}

fn regex_unsat_predicate<S: ActionSink>(
    text: &Term,
    pos: &[String],
    neg: &[String],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let pos_patterns = canonical_patterns(pos);
    let neg_patterns = canonical_patterns(neg);
    let mut pos_atoms = Vec::new();
    for pattern in &pos_patterns {
        let pattern = string_term(pattern, phase, meter)?;
        pos_atoms.push(field::regex_match_atom(text, &pattern, phase, meter)?);
    }
    let pos = regex_conjunction(pos_atoms, phase, meter)?;
    let mut neg_atoms = Vec::new();
    for pattern in &neg_patterns {
        let pattern = string_term(pattern, phase, meter)?;
        neg_atoms.push(field::regex_match_atom(text, &pattern, phase, meter)?);
    }
    let neg = regex_disjunction(neg_atoms, phase, meter)?;
    implication(pos, neg, phase, meter)
}

fn parse_patterns<S: ActionSink>(
    arena: &mut RegexArena,
    patterns: &[String],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<Vec<RegexId>>, ProofStop> {
    let mut ids = Vec::with_capacity(patterns.len());
    for pattern in patterns {
        meter.work(phase, Operation::Element)?;
        match parse(arena, pattern) {
            Ok(id) => ids.push(id),
            Err(_) => return Ok(None),
        }
    }
    Ok(Some(ids))
}

/// 負のパターンを解析する。解析できないパターンは一致しないことが自明なので除く。
fn parse_negative_patterns<S: ActionSink>(
    arena: &mut RegexArena,
    patterns: &[String],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<(Vec<String>, Vec<RegexId>), ProofStop> {
    let mut valid = Vec::new();
    let mut ids = Vec::new();
    for pattern in patterns {
        meter.work(phase, Operation::Element)?;
        if let Ok(id) = parse(arena, pattern) {
            valid.push(pattern.clone());
            ids.push(id);
        }
    }
    Ok((valid, ids))
}

fn regex_unsat<S: ActionSink>(
    pos: &[String],
    neg: &[String],
    witness: &[crate::proof::regex::RegexStateTree],
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [text] = arguments else {
        return Ok(Vec::new());
    };
    let mut arena = RegexArena::new();
    let Some(pos_ids) = parse_patterns(&mut arena, pos, phase, meter)? else {
        return Ok(Vec::new());
    };
    let (neg_valid, neg_ids) = parse_negative_patterns(&mut arena, neg, phase, meter)?;
    let mut states = Vec::with_capacity(witness.len());
    for state in witness {
        meter.work(phase, Operation::Element)?;
        states.push(state.intern(&mut arena));
    }
    if phase == Phase::CheckCertificate {
        meter_regex_witness(phase, &arena, &states, meter)?;
    }
    if !check_witness(&mut arena, &pos_ids, &neg_ids, &states) {
        return Ok(Vec::new());
    }
    Ok(vec![regex_unsat_predicate(
        text, pos, &neg_valid, phase, meter,
    )?])
}

fn regex_length_bound_predicate<S: ActionSink>(
    text: &Term,
    lower: u64,
    upper: Option<u64>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let count = measure_term(&Measure::StringCharacters, text, phase, meter)?;
    let lower = integer_term(i128::from(lower), phase, meter)?;
    let lower_bound = less_equal(lower, count, phase, meter)?;
    match upper {
        None => Ok(lower_bound),
        Some(upper) => {
            let count_for_upper = measure_term(&Measure::StringCharacters, text, phase, meter)?;
            let upper = integer_term(i128::from(upper), phase, meter)?;
            let upper_bound = less_equal(count_for_upper, upper, phase, meter)?;
            conjunction(lower_bound, upper_bound, phase, meter)
        }
    }
}

fn regex_length<S: ActionSink>(
    pattern: &str,
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [text] = arguments else {
        return Ok(Vec::new());
    };
    let mut arena = RegexArena::new();
    meter.work(phase, Operation::Element)?;
    let Ok(id) = parse(&mut arena, pattern) else {
        return Ok(Vec::new());
    };
    let Some(bounds) = length_bounds(&arena, id) else {
        return Ok(Vec::new());
    };
    let pattern = string_term(pattern, phase, meter)?;
    let premise = field::regex_match_atom(text, &pattern, phase, meter)?;
    let conclusion = regex_length_bound_predicate(text, bounds.lower, bounds.upper, phase, meter)?;
    Ok(vec![implication(premise, conclusion, phase, meter)?])
}

fn regex_chars<S: ActionSink>(
    pattern: &str,
    lo: char,
    hi: char,
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [text] = arguments else {
        return Ok(Vec::new());
    };
    let mut arena = RegexArena::new();
    meter.work(phase, Operation::Element)?;
    let Ok(id) = parse(&mut arena, pattern) else {
        return Ok(Vec::new());
    };
    if !chars_within(&arena, id, lo, hi) {
        return Ok(Vec::new());
    }
    let pattern = string_term(pattern, phase, meter)?;
    let premise = field::regex_match_atom(text, &pattern, phase, meter)?;
    let conclusion = characters_in(text, lo, hi, phase, meter)?;
    Ok(vec![implication(premise, conclusion, phase, meter)?])
}

fn characters_bytes_bound<S: ActionSink>(
    text: &Term,
    lo: char,
    hi: char,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let lo_scale = i128::try_from(lo.len_utf8()).map_err(|_| ProofStop::Malformed)?;
    let hi_scale = i128::try_from(hi.len_utf8()).map_err(|_| ProofStop::Malformed)?;
    let characters = measure_term(&Measure::StringCharacters, text, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    let scaled_characters = Term::Scale(lo_scale, Box::new(characters));
    let bytes = measure_term(&Measure::StringBytes, text, phase, meter)?;
    let lower = less_equal(scaled_characters, bytes, phase, meter)?;
    let characters_for_upper = measure_term(&Measure::StringCharacters, text, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    let scaled_upper = Term::Scale(hi_scale, Box::new(characters_for_upper));
    let bytes_for_upper = measure_term(&Measure::StringBytes, text, phase, meter)?;
    let upper = less_equal(bytes_for_upper, scaled_upper, phase, meter)?;
    conjunction(lower, upper, phase, meter)
}

fn characters_bytes<S: ActionSink>(
    lo: char,
    hi: char,
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [text] = arguments else {
        return Ok(Vec::new());
    };
    let premise = characters_in(text, lo, hi, phase, meter)?;
    let conclusion = characters_bytes_bound(text, lo, hi, phase, meter)?;
    Ok(vec![implication(premise, conclusion, phase, meter)?])
}

fn regex_pattern_of_match<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [text, pattern] = arguments else {
        return Ok(Vec::new());
    };
    let premise = field::regex_match_atom(text, pattern, phase, meter)?;
    let conclusion = field::regex_pattern_atom(pattern, phase, meter)?;
    Ok(vec![implication(premise, conclusion, phase, meter)?])
}

/// `listValueLength [listValue slots]` は `List.length(listValue slots) = slots.length` の
/// 一候補を返す。スロットは束縛の変数や観測の無い位置（`None`）を含んでよく、要素の値を
/// 読まずに位置の数だけを数える（設計書 01-12「Closed predicate evaluation and capture」の
/// 登録表の `listValueLength` の行）。引数が一つのリストの値でなければ空の列を返す。
fn list_value_length<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [list @ Term::ListValue(slots)] = arguments else {
        return Ok(Vec::new());
    };
    let length = i128::try_from(slots.len()).map_err(|_| ProofStop::CoefficientRepresentation)?;
    let measured = measure_term(&Measure::ListLength, list, phase, meter)?;
    let count = integer_term(length, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(vec![Pred::Eq(measured, count)])
}

fn div_mod_term<S: ActionSink>(
    builtin: LogicBuiltin,
    dividend: &Term,
    divisor: i128,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    let left = clone_term(dividend, phase, meter)?;
    let right = integer_term(divisor, phase, meter)?;
    // 適用の節と二つの引数の位置を作る。
    meter.work(phase, Operation::Element)?;
    meter.work(phase, Operation::Element)?;
    meter.work(phase, Operation::Element)?;
    Ok(logic_app(builtin, left, right))
}

fn div_mod_scale<S: ActionSink>(
    coefficient: i128,
    argument: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    let argument = clone_term(argument, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Term::Scale(coefficient, Box::new(argument)))
}

fn div_mod_add<S: ActionSink>(
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    let left = clone_term(left, phase, meter)?;
    let right = clone_term(right, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Term::Add(Box::new(left), Box::new(right)))
}

fn div_mod_neg<S: ActionSink>(
    argument: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    let argument = clone_term(argument, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Term::Neg(Box::new(argument)))
}

fn div_mod_eq<S: ActionSink>(
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let left = clone_term(left, phase, meter)?;
    let right = clone_term(right, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Pred::Eq(left, right))
}

fn div_mod_le<S: ActionSink>(
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let left = clone_term(left, phase, meter)?;
    let right = clone_term(right, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Pred::Le(left, right))
}

fn div_mod_lt<S: ActionSink>(
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let left = clone_term(left, phase, meter)?;
    let right = clone_term(right, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Pred::Lt(left, right))
}

fn div_mod<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [dividend, Term::Integer(divisor)] = arguments else {
        return Ok(Vec::new());
    };
    if *divisor == 0 || *divisor == i128::MIN {
        return Ok(Vec::new());
    }
    let limit = divisor
        .checked_abs()
        .ok_or(ProofStop::Malformed)?
        .checked_sub(1)
        .ok_or(ProofStop::Malformed)?;
    let quotient = div_mod_term(LogicBuiltin::IntDiv, dividend, *divisor, phase, meter)?;
    let remainder = div_mod_term(LogicBuiltin::IntMod, dividend, *divisor, phase, meter)?;
    let scaled = div_mod_scale(*divisor, &quotient, phase, meter)?;
    let sum = div_mod_add(&scaled, &remainder, phase, meter)?;
    let relation = div_mod_eq(dividend, &sum, phase, meter)?;
    let zero = integer_term(0, phase, meter)?;
    let nonneg_low = div_mod_le(&zero, dividend, phase, meter)?;
    let remainder_low = div_mod_term(LogicBuiltin::IntMod, dividend, *divisor, phase, meter)?;
    let nonneg_rem = div_mod_le(&zero, &remainder_low, phase, meter)?;
    let limit_term = integer_term(limit, phase, meter)?;
    let remainder_high = div_mod_term(LogicBuiltin::IntMod, dividend, *divisor, phase, meter)?;
    let upper = div_mod_le(&remainder_high, &limit_term, phase, meter)?;
    let nonneg_inner = conjunction(nonneg_rem, upper, phase, meter)?;
    let nonneg = conjunction(nonneg_low, nonneg_inner, phase, meter)?;
    let below_zero = div_mod_lt(dividend, &zero, phase, meter)?;
    let neg_limit_term = integer_term(limit, phase, meter)?;
    let neg_limit = div_mod_neg(&neg_limit_term, phase, meter)?;
    let neg_remainder_low = div_mod_term(LogicBuiltin::IntMod, dividend, *divisor, phase, meter)?;
    let neg_low = div_mod_le(&neg_limit, &neg_remainder_low, phase, meter)?;
    let neg_remainder_high = div_mod_term(LogicBuiltin::IntMod, dividend, *divisor, phase, meter)?;
    let neg_high = div_mod_le(&neg_remainder_high, &zero, phase, meter)?;
    let neg_inner = conjunction(neg_low, neg_high, phase, meter)?;
    let negative = conjunction(below_zero, neg_inner, phase, meter)?;
    let bounds = disjunction(nonneg, negative, phase, meter)?;
    let predicate = conjunction(relation, bounds, phase, meter)?;
    Ok(vec![predicate])
}

/// `measure` の等号の右辺などに使う和の項を作る。両辺を複製し、節を作る。
fn add_term<S: ActionSink>(
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    let left = clone_term(left, phase, meter)?;
    let right = clone_term(right, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Term::Add(Box::new(left), Box::new(right)))
}

/// 負号の項を作る。引数を複製し、節を作る。
fn neg_term<S: ActionSink>(
    argument: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    let argument = clone_term(argument, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Term::Neg(Box::new(argument)))
}

/// 引数のスロットに既定の 0 を渡すための `t + 0`（Lean の `stableInteger`）。
fn stable_integer<S: ActionSink>(
    term: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    let zero = integer_term(0, phase, meter)?;
    add_term(term, &zero, phase, meter)
}

/// 左辺と右辺を複製して比較の節を作る。
fn le_cloned<S: ActionSink>(
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let left = clone_term(left, phase, meter)?;
    let right = clone_term(right, phase, meter)?;
    less_equal(left, right, phase, meter)
}

fn lt_cloned<S: ActionSink>(
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let left = clone_term(left, phase, meter)?;
    let right = clone_term(right, phase, meter)?;
    less(left, right, phase, meter)
}

fn eq_cloned<S: ActionSink>(
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let left = clone_term(left, phase, meter)?;
    let right = clone_term(right, phase, meter)?;
    equal(left, right, phase, meter)
}

/// `listAt(sort, list, index)` の適用を作る（Lean の `listAtTerm`）。
fn list_at_term<S: ActionSink>(
    sort: &Sort,
    list: &Term,
    index: &Term,
    result_data: Option<(std::sync::Arc<str>, Vec<ErasedTy>)>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    let list = clone_term(list, phase, meter)?;
    let index = clone_term(index, phase, meter)?;
    // 適用の節と二つの引数の位置を作る。
    meter.work(phase, Operation::Element)?;
    meter.work(phase, Operation::Element)?;
    meter.work(phase, Operation::Element)?;
    Ok(list_at_app(sort, list, index, result_data))
}

/// `listSlice(list, start, stop)` の適用を作る（Lean の `listSliceTerm`）。
fn list_slice_term<S: ActionSink>(
    list: &Term,
    start: &Term,
    stop: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    let list = clone_term(list, phase, meter)?;
    let start = clone_term(start, phase, meter)?;
    let stop = clone_term(stop, phase, meter)?;
    // 適用の節と三つの引数の位置を作る。
    meter.work(phase, Operation::Element)?;
    meter.work(phase, Operation::Element)?;
    meter.work(phase, Operation::Element)?;
    meter.work(phase, Operation::Element)?;
    Ok(list_slice_app(list, start, stop))
}

/// 二項の観測の等号を作る。両辺を複製し、節を作る。
fn obs_eq_pred<S: ActionSink>(
    sort: &Sort,
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let left = clone_term(left, phase, meter)?;
    let right = clone_term(right, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Pred::ObsEq(sort.clone(), left, right))
}

/// 関係の整形式か（Lean の `FieldRelation.Valid` の `measure = none` の場合）。
fn field_relation_valid(sort: &Sort, constructors: &[ConName]) -> bool {
    match sort {
        Sort::Target(_) => false,
        Sort::Data => !constructors.is_empty(),
        Sort::Integer
        | Sort::Character
        | Sort::Float64
        | Sort::Float32
        | Sort::Decimal
        | Sort::Boolean
        | Sort::Unit
        | Sort::String
        | Sort::List
        | Sort::Bytes
        | Sort::Map
        | Sort::Set => true,
    }
}

/// `listSliceLength [x, a, b]` は、部分リストの長さが区間の幅に等しいことを返す。
fn list_slice_length<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [x, a, b] = arguments else {
        return Ok(Vec::new());
    };
    let zero = integer_term(0, phase, meter)?;
    let le0a = le_cloned(&zero, a, phase, meter)?;
    let leab = le_cloned(a, b, phase, meter)?;
    let length_x = measure_term(&Measure::ListLength, x, phase, meter)?;
    let leblen = le_cloned(b, &length_x, phase, meter)?;
    let ab_and_length = conjunction(leab, leblen, phase, meter)?;
    let premise = conjunction(le0a, ab_and_length, phase, meter)?;
    let stable_a = stable_integer(a, phase, meter)?;
    let stable_b = stable_integer(b, phase, meter)?;
    let slice = list_slice_term(x, &stable_a, &stable_b, phase, meter)?;
    let slice_length = measure_term(&Measure::ListLength, &slice, phase, meter)?;
    let neg_a = neg_term(a, phase, meter)?;
    let width = add_term(b, &neg_a, phase, meter)?;
    let equality = eq_cloned(&slice_length, &width, phase, meter)?;
    Ok(vec![implication(premise, equality, phase, meter)?])
}

/// `listAtSlice(sort, cs) [x, a, b, i]` は、部分リストの要素と元のリストの
/// 対応する要素が要素の sort の関係を持つことを返す。
fn list_at_slice<S: ActionSink>(
    sort: &Sort,
    constructors: &[ConName],
    result_data: &Option<(std::sync::Arc<str>, Vec<ErasedTy>)>,
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [x, a, b, i] = arguments else {
        return Ok(Vec::new());
    };
    if !field_relation_valid(sort, constructors)
        || (result_data.is_some() && !matches!(sort, Sort::Data))
    {
        return Ok(Vec::new());
    }
    let zero = integer_term(0, phase, meter)?;
    let le0a = le_cloned(&zero, a, phase, meter)?;
    let leab = le_cloned(a, b, phase, meter)?;
    let length_x = measure_term(&Measure::ListLength, x, phase, meter)?;
    let leblen = le_cloned(b, &length_x, phase, meter)?;
    let le0i = le_cloned(&zero, i, phase, meter)?;
    let neg_a = neg_term(a, phase, meter)?;
    let width = add_term(b, &neg_a, phase, meter)?;
    let lt_i = lt_cloned(i, &width, phase, meter)?;
    let index_bounds = conjunction(le0i, lt_i, phase, meter)?;
    let length_bounds = conjunction(leblen, index_bounds, phase, meter)?;
    let ab_bounds = conjunction(leab, length_bounds, phase, meter)?;
    let premise = conjunction(le0a, ab_bounds, phase, meter)?;
    let stable_a = stable_integer(a, phase, meter)?;
    let stable_b = stable_integer(b, phase, meter)?;
    let inner_list = list_slice_term(x, &stable_a, &stable_b, phase, meter)?;
    let stable_i = stable_integer(i, phase, meter)?;
    let left = list_at_term(
        sort,
        &inner_list,
        &stable_i,
        result_data.clone(),
        phase,
        meter,
    )?;
    let sum = add_term(a, i, phase, meter)?;
    let right = list_at_term(sort, x, &sum, result_data.clone(), phase, meter)?;
    let conclusion = field::field_relation(sort, constructors, None, &left, &right, phase, meter)?;
    Ok(vec![implication(premise, conclusion, phase, meter)?])
}

/// `listSliceWhole [x]` は、全体の部分リストと元のリストの観測の等しさを返す。
fn list_slice_whole<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [x] = arguments else {
        return Ok(Vec::new());
    };
    let zero = integer_term(0, phase, meter)?;
    let length_x = measure_term(&Measure::ListLength, x, phase, meter)?;
    let slice = list_slice_term(x, &zero, &length_x, phase, meter)?;
    Ok(vec![obs_eq_pred(&Sort::List, &slice, x, phase, meter)?])
}

/// `measureNonnegative [t]` は、7 種の measure の非負性をこの順に返す。
fn measure_nonnegative<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [term] = arguments else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for measure in &MEASURES {
        let zero = integer_term(0, phase, meter)?;
        let measured = measure_term(measure, term, phase, meter)?;
        meter.work(phase, Operation::Element)?;
        out.push(Pred::Le(zero, measured));
    }
    Ok(out)
}

/// `booleanApart [t]` は、`t` が偽と真の両方に等しくならないことを 2 候補で返す。
/// 第 3 の候補（真偽の網羅）は `boolean_exhaust` が作る。
fn boolean_apart<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [term] = arguments else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for value in [false, true] {
        let first_value = boolean_term(value, phase, meter)?;
        let second_value = boolean_term(!value, phase, meter)?;
        let first = compare_pred(
            &Sort::Boolean,
            &Comparison::Eq,
            term,
            &first_value,
            phase,
            meter,
        )?;
        let second = compare_pred(
            &Sort::Boolean,
            &Comparison::Eq,
            term,
            &second_value,
            phase,
            meter,
        )?;
        let both = conjunction(first, second, phase, meter)?;
        out.push(negation(both, phase, meter)?);
    }
    Ok(out)
}

/// `booleanApart [t]` の第 3 の候補（Lean の `BuiltinSchema.candidates` の末尾）。`t` は真か偽の
/// どちらかに等しい（真偽の網羅）。探索の葉の生成は `candidates` の 2 候補だけを使い、
/// この候補は葉の検査（`check_raw`）が 2 候補と一致しないときにだけ作る。
pub fn boolean_exhaust<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<Pred>, ProofStop> {
    let [term] = arguments else {
        return Ok(None);
    };
    let truth = boolean_term(true, phase, meter)?;
    let falsity = boolean_term(false, phase, meter)?;
    let is_true = compare_pred(&Sort::Boolean, &Comparison::Eq, term, &truth, phase, meter)?;
    let is_false = compare_pred(
        &Sort::Boolean,
        &Comparison::Eq,
        term,
        &falsity,
        phase,
        meter,
    )?;
    Ok(Some(disjunction(is_true, is_false, phase, meter)?))
}

/// `compareComplement [a, b]` は、等号と非等号の補元 14 候補と、文字・十進の
/// 順序の補元 8 候補を返す（`compareComplement`）。
fn compare_complement<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [left, right] = arguments else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for sort in &SCALAR_SORTS {
        let eq = compare_pred(sort, &Comparison::Eq, left, right, phase, meter)?;
        let ne = compare_pred(sort, &Comparison::Ne, left, right, phase, meter)?;
        out.push(implication(negation(eq, phase, meter)?, ne, phase, meter)?);

        let ne = compare_pred(sort, &Comparison::Ne, left, right, phase, meter)?;
        let eq = compare_pred(sort, &Comparison::Eq, left, right, phase, meter)?;
        out.push(implication(ne, negation(eq, phase, meter)?, phase, meter)?);
    }
    for sort in &ORDERED_SORTS {
        out.extend(complement_pair(
            sort,
            &Comparison::Lt,
            &Comparison::Ge,
            left,
            right,
            phase,
            meter,
        )?);
        out.extend(complement_pair(
            sort,
            &Comparison::Le,
            &Comparison::Gt,
            left,
            right,
            phase,
            meter,
        )?);
    }
    Ok(out)
}

/// 一つの比較とその補元を、Lean の二つの向きの候補にする。
///
/// 一つ目は `implies (not (compare op)) (compare complement)`、二つ目は
/// `implies (compare complement) (not (compare op))` である。
fn complement_pair<S: ActionSink>(
    sort: &Sort,
    op: &Comparison,
    complement: &Comparison,
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<[Pred; 2], ProofStop> {
    let inner = compare_pred(sort, op, left, right, phase, meter)?;
    let outer = compare_pred(sort, complement, left, right, phase, meter)?;
    let first = implication(negation(inner, phase, meter)?, outer, phase, meter)?;

    let outer = compare_pred(sort, complement, left, right, phase, meter)?;
    let inner = compare_pred(sort, op, left, right, phase, meter)?;
    let second = implication(outer, negation(inner, phase, meter)?, phase, meter)?;
    Ok([first, second])
}

/// `charactersSubset [a, lo, hi, lo', hi']` は、`lo' ≤ lo` かつ `hi ≤ hi'` の
/// ときだけ、許す文字の包含を 1 候補で返す（`charactersSubset`）。
fn characters_subset<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let Some((text, lo, hi, outer_lo, outer_hi)) = characters_arguments(arguments) else {
        return Ok(Vec::new());
    };
    if outer_lo > lo || outer_hi < hi {
        return Ok(Vec::new());
    }
    let inner = characters_in(text, lo, hi, phase, meter)?;
    let outer = characters_in(text, outer_lo, outer_hi, phase, meter)?;
    Ok(vec![implication(inner, outer, phase, meter)?])
}

/// `charactersSubset` の引数の形を読む。二つ目から五つ目までが文字の定数でなければ
/// `None` を返す（Lean の腕に合わない）。
fn characters_arguments(arguments: &[Term]) -> Option<(&Term, char, char, char, char)> {
    let [
        text,
        Term::Character(lo),
        Term::Character(hi),
        Term::Character(outer_lo),
        Term::Character(outer_hi),
    ] = arguments
    else {
        return None;
    };
    Some((text, *lo, *hi, *outer_lo, *outer_hi))
}

/// `constructorApart [a, c, d]` は、`c ≠ d` のときだけ、異なる構成子を同時に
/// 持たないことを 1 候補で返す（`constructorApart`）。
fn constructor_apart<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let Some((value, left, right)) = constructor_arguments(arguments) else {
        return Ok(Vec::new());
    };
    if !texts_differ(left, right, phase, meter)? {
        return Ok(Vec::new());
    }
    let first_name = copy_name(left, phase, meter)?;
    let second_name = copy_name(right, phase, meter)?;
    let first = constructor_is(value, &first_name, phase, meter)?;
    let second = constructor_is(value, &second_name, phase, meter)?;
    let both = conjunction(first, second, phase, meter)?;
    Ok(vec![negation(both, phase, meter)?])
}

/// `constructorApart` の引数の形を読む。二つ目と三つ目が文字列の定数でなければ
/// `None` を返す（Lean の腕に合わない）。
fn constructor_arguments(
    arguments: &[Term],
) -> Option<(&Term, &std::sync::Arc<str>, &std::sync::Arc<str>)> {
    let [value, Term::String(left), Term::String(right)] = arguments else {
        return None;
    };
    Some((value, left, right))
}

/// 二つの字面が異なるかを、byte ごとの読取りと比較を数えながら調べる。
///
/// 長さが違えば、byte を読まずに異なると決める（`proof::term` の比較と同じ）。
/// Lean の `c ≠ d` の判定に当たる。
fn texts_differ<S: ActionSink>(
    left: &str,
    right: &str,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    if left.len() != right.len() {
        return Ok(true);
    }
    for (left, right) in left.bytes().zip(right.bytes()) {
        meter.work(phase, Operation::ReadByte)?;
        meter.work(phase, Operation::ReadByte)?;
        meter.work(phase, Operation::CompareByte)?;
        if left != right {
            return Ok(true);
        }
    }
    Ok(false)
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

/// 整数の節を一つ作り、その生成を数える。
fn integer_term<S: ActionSink>(
    value: i128,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Term::Integer(value))
}

/// 真偽値の節を一つ作り、その生成を数える。
fn boolean_term<S: ActionSink>(
    value: bool,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Term::Boolean(value))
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

/// `sameObservation [a, b]` は、`a` と `b` が構造で等しいときだけ、16 sort の
/// 観測の原子の含意を返す（`sameObservation`）。Lean の `sorts` の順に、integer・character・
/// float64・float32・decimal・boolean・unit・string・list・bytes・map・set・data・
/// target path・target host・target endpoint を並べる。
///
/// data の原子は Lean と同じく空の名前の `constructorIs` である
/// （Lean の `BuiltinSchema.observationAtom` の `.data` の腕）。
/// 構造が等しくない項では候補を作らない（Lean の `if termEq a b`）。
fn same_observation<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [left, right] = arguments else {
        return Ok(Vec::new());
    };
    if !term_eq(left, right, phase, meter)? {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for sort in &OBSERVATION_SORTS {
        let first = observation_atom(sort, left, phase, meter)?;
        let second = observation_atom(sort, right, phase, meter)?;
        out.push(implication(first, second, phase, meter)?);
    }
    Ok(out)
}

/// sort 一つ分の観測の原子（Lean の `BuiltinSchema.observationAtom`）。
///
/// 定数の項は現れるたびに作り、引数の項は複製する。節を作る直前に数える。
fn observation_atom<S: ActionSink>(
    sort: &Sort,
    value: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    match sort {
        Sort::Integer => {
            let value = clone_term(value, phase, meter)?;
            let zero = integer_term(0, phase, meter)?;
            equal(value, zero, phase, meter)
        }
        Sort::Character => {
            let zero = character_term('\u{0}', phase, meter)?;
            compare_pred(sort, &Comparison::Eq, value, &zero, phase, meter)
        }
        Sort::Float64 => {
            let zero = float64_term(0, phase, meter)?;
            compare_pred(sort, &Comparison::Eq, value, &zero, phase, meter)
        }
        Sort::Float32 => {
            let zero = float32_term(0, phase, meter)?;
            compare_pred(sort, &Comparison::Eq, value, &zero, phase, meter)
        }
        Sort::Decimal => {
            let zero = decimal_term(0, 0, phase, meter)?;
            compare_pred(sort, &Comparison::Eq, value, &zero, phase, meter)
        }
        Sort::Boolean => {
            let false_value = boolean_term(false, phase, meter)?;
            compare_pred(sort, &Comparison::Eq, value, &false_value, phase, meter)
        }
        Sort::Unit => {
            let unit = unit_term(phase, meter)?;
            compare_pred(sort, &Comparison::Eq, value, &unit, phase, meter)
        }
        Sort::String => {
            let empty = string_term("", phase, meter)?;
            compare_pred(sort, &Comparison::Eq, value, &empty, phase, meter)
        }
        Sort::List => observation_measure(&Measure::ListLength, value, phase, meter),
        Sort::Bytes => observation_measure(&Measure::BytesLength, value, phase, meter),
        Sort::Map => observation_measure(&Measure::MapSize, value, phase, meter),
        Sort::Set => observation_measure(&Measure::SetSize, value, phase, meter),
        Sort::Data => constructor_is(value, &ConName::empty(), phase, meter),
        Sort::Target(kind) => member(*kind, value, phase, meter),
    }
}

/// measure の原子 `0 ≤ measure(m, t)`（Lean の list・bytes・map・set の腕）。
fn observation_measure<S: ActionSink>(
    measure: &Measure,
    value: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let zero = integer_term(0, phase, meter)?;
    let measured = measure_term(measure, value, phase, meter)?;
    less_equal(zero, measured, phase, meter)
}

/// `scalarOrder [a, b, c]` は、順序を持つ 4 sort の 6 規則と、等号だけを持つ
/// 3 sort の 2 規則をこの順に返す（Lean の `scalarOrder`）。
fn scalar_order<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [a, b, c] = arguments else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for sort in &ORDERED_SCALAR_SORTS {
        for rule in SCALAR_RULES {
            out.push(scalar_order_pred(sort, rule, (a, b, c), phase, meter)?);
        }
    }
    for sort in &EQUALITY_SCALAR_SORTS {
        for rule in EQUALITY_RULES {
            out.push(scalar_order_pred(sort, rule, (a, b, c), phase, meter)?);
        }
    }
    Ok(out)
}

/// 一つの sort と規則の `scalarOrder` の節（Lean の `BuiltinSchema.scalarOrder`）。
fn scalar_order_pred<S: ActionSink>(
    sort: &Sort,
    rule: ScalarRule,
    (a, b, c): (&Term, &Term, &Term),
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let (first_op, second_op, conclusion_op) = match rule {
        ScalarRule::EqSymm => (Comparison::Eq, Comparison::Eq, Comparison::Eq),
        ScalarRule::EqTrans => (Comparison::Eq, Comparison::Eq, Comparison::Eq),
        ScalarRule::LtTrans => (Comparison::Lt, Comparison::Lt, Comparison::Lt),
        ScalarRule::LeTrans => (Comparison::Le, Comparison::Le, Comparison::Le),
        ScalarRule::LtLe => (Comparison::Lt, Comparison::Le, Comparison::Lt),
        ScalarRule::LeLt => (Comparison::Le, Comparison::Lt, Comparison::Lt),
    };
    match rule {
        ScalarRule::EqSymm => {
            let first = compare_pred(sort, &Comparison::Eq, a, b, phase, meter)?;
            let second = compare_pred(sort, &Comparison::Eq, b, a, phase, meter)?;
            implication(first, second, phase, meter)
        }
        ScalarRule::EqTrans
        | ScalarRule::LtTrans
        | ScalarRule::LeTrans
        | ScalarRule::LtLe
        | ScalarRule::LeLt => {
            let first = compare_pred(sort, &first_op, a, b, phase, meter)?;
            let second = compare_pred(sort, &second_op, b, c, phase, meter)?;
            let both = conjunction(first, second, phase, meter)?;
            let conclusion = compare_pred(sort, &conclusion_op, a, c, phase, meter)?;
            implication(both, conclusion, phase, meter)
        }
    }
}

/// `characterCodeRange [t]` は、文字の符号位置が Unicode の範囲にあり、
/// 代理対の範囲を避けることを 1 候補で返す（`characterCodeRange`）。
fn character_code_range<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [term] = arguments else {
        return Ok(Vec::new());
    };
    let code = measure_term(&Measure::CharacterCode, term, phase, meter)?;

    let zero = integer_term(0, phase, meter)?;
    let code_lower = clone_term(&code, phase, meter)?;
    let lower = less_equal(zero, code_lower, phase, meter)?;

    let maximum = integer_term(1_114_111, phase, meter)?;
    let code_upper = clone_term(&code, phase, meter)?;
    let upper = less_equal(code_upper, maximum, phase, meter)?;

    let surrogate_low = integer_term(55_296, phase, meter)?;
    let code_below = clone_term(&code, phase, meter)?;
    let below = less(code_below, surrogate_low, phase, meter)?;

    let surrogate_high = integer_term(57_343, phase, meter)?;
    let code_above = clone_term(&code, phase, meter)?;
    let above = less(surrogate_high, code_above, phase, meter)?;

    let union = disjunction(below, above, phase, meter)?;
    let both = conjunction(upper, union, phase, meter)?;
    let all = conjunction(lower, both, phase, meter)?;
    Ok(vec![all])
}

/// `characterCompare [a, b]` は、6 比較のそれぞれについて、character の比較と
/// 符号位置の整数の比較が同値であることを 2 方向の含意で返す（`characterCompare`）。
fn character_compare<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [a, b] = arguments else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for op in &COMPARISONS {
        out.push(character_compare_pred(op, a, b, phase, meter)?);
    }
    Ok(out)
}

/// 一つの比較についての `characterCompare` の節（Lean の `characterCompare`）。
fn character_compare_pred<S: ActionSink>(
    op: &Comparison,
    a: &Term,
    b: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let character = compare_pred(&Sort::Character, op, a, b, phase, meter)?;
    let first_code = measure_term(&Measure::CharacterCode, a, phase, meter)?;
    let second_code = measure_term(&Measure::CharacterCode, b, phase, meter)?;
    let integer = comparison_integer(op, &first_code, &second_code, phase, meter)?;
    let first = implication(character, integer, phase, meter)?;

    let first_code = measure_term(&Measure::CharacterCode, a, phase, meter)?;
    let second_code = measure_term(&Measure::CharacterCode, b, phase, meter)?;
    let integer = comparison_integer(op, &first_code, &second_code, phase, meter)?;
    let character = compare_pred(&Sort::Character, op, a, b, phase, meter)?;
    let second = implication(integer, character, phase, meter)?;
    conjunction(first, second, phase, meter)
}

/// 比較の種類を、符号位置の整数の比較に写す（Lean の `comparisonInteger`）。
fn comparison_integer<S: ActionSink>(
    op: &Comparison,
    a: &Term,
    b: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    match op {
        Comparison::Eq => {
            let left = clone_term(a, phase, meter)?;
            let right = clone_term(b, phase, meter)?;
            equal(left, right, phase, meter)
        }
        Comparison::Ne => {
            let inner = comparison_integer(&Comparison::Eq, a, b, phase, meter)?;
            negation(inner, phase, meter)
        }
        Comparison::Lt => {
            let left = clone_term(a, phase, meter)?;
            let right = clone_term(b, phase, meter)?;
            less(left, right, phase, meter)
        }
        Comparison::Le => {
            let left = clone_term(a, phase, meter)?;
            let right = clone_term(b, phase, meter)?;
            less_equal(left, right, phase, meter)
        }
        Comparison::Gt => {
            let left = clone_term(b, phase, meter)?;
            let right = clone_term(a, phase, meter)?;
            less(left, right, phase, meter)
        }
        Comparison::Ge => {
            let left = clone_term(b, phase, meter)?;
            let right = clone_term(a, phase, meter)?;
            less_equal(left, right, phase, meter)
        }
    }
}

/// `floatCompareClass [a, b]` は、2 幅の 6 類の分類の節をこの順に返す。
fn float_compare_class<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [a, b] = arguments else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for width in &FLOAT_WIDTHS {
        for class in &FLOAT_CLASSES {
            out.push(float_class_pred(width, class, a, b, phase, meter)?);
        }
    }
    Ok(out)
}

/// 一つの幅と類の分類の節（Lean の `BuiltinSchema.floatClass`）。
///
/// 分類の分割を先に置き、類ごとの含意を後ろに置く。類に反射則は足さない
/// （NaN は自身との等号を満たさない）。
fn float_class_pred<S: ActionSink>(
    width: &FloatWidth,
    class: &FloatClass,
    a: &Term,
    b: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let partition = float_partition(width, a, phase, meter)?;
    let body = match class {
        FloatClass::Finite => {
            let finite = float_class_atom(width, &FloatClass::Finite, a, phase, meter)?;
            let not_nan = negation(
                float_class_atom(width, &FloatClass::Nan, a, phase, meter)?,
                phase,
                meter,
            )?;
            let not_positive = negation(
                float_class_atom(width, &FloatClass::PositiveInfinity, a, phase, meter)?,
                phase,
                meter,
            )?;
            let not_negative = negation(
                float_class_atom(width, &FloatClass::NegativeInfinity, a, phase, meter)?,
                phase,
                meter,
            )?;
            let inner = conjunction(not_positive, not_negative, phase, meter)?;
            let consequent = conjunction(not_nan, inner, phase, meter)?;
            implication(finite, consequent, phase, meter)?
        }
        FloatClass::Nan => {
            let nan = float_class_atom(width, &FloatClass::Nan, a, phase, meter)?;
            let sort = float_sort(width);
            let not_eq = comparison_negation(&sort, &Comparison::Eq, a, b, phase, meter)?;
            let not_lt = comparison_negation(&sort, &Comparison::Lt, a, b, phase, meter)?;
            let not_le = comparison_negation(&sort, &Comparison::Le, a, b, phase, meter)?;
            let not_gt = comparison_negation(&sort, &Comparison::Gt, a, b, phase, meter)?;
            let not_ge = comparison_negation(&sort, &Comparison::Ge, a, b, phase, meter)?;
            let inner = conjunction(not_gt, not_ge, phase, meter)?;
            let inner = conjunction(not_le, inner, phase, meter)?;
            let inner = conjunction(not_lt, inner, phase, meter)?;
            let consequent = conjunction(not_eq, inner, phase, meter)?;
            implication(nan, consequent, phase, meter)?
        }
        FloatClass::PositiveInfinity => {
            let infinite = float_class_atom(width, &FloatClass::PositiveInfinity, a, phase, meter)?;
            let finite = float_class_atom(width, &FloatClass::Finite, b, phase, meter)?;
            let antecedent = conjunction(infinite, finite, phase, meter)?;
            let sort = float_sort(width);
            let greater = compare_pred(&sort, &Comparison::Gt, a, b, phase, meter)?;
            let not_le = comparison_negation(&sort, &Comparison::Le, a, b, phase, meter)?;
            let consequent = conjunction(greater, not_le, phase, meter)?;
            implication(antecedent, consequent, phase, meter)?
        }
        FloatClass::NegativeInfinity => {
            let infinite = float_class_atom(width, &FloatClass::NegativeInfinity, a, phase, meter)?;
            let finite = float_class_atom(width, &FloatClass::Finite, b, phase, meter)?;
            let antecedent = conjunction(infinite, finite, phase, meter)?;
            let sort = float_sort(width);
            let smaller = compare_pred(&sort, &Comparison::Lt, a, b, phase, meter)?;
            let not_ge = comparison_negation(&sort, &Comparison::Ge, a, b, phase, meter)?;
            let consequent = conjunction(smaller, not_ge, phase, meter)?;
            implication(antecedent, consequent, phase, meter)?
        }
        FloatClass::PositiveZero => {
            let zero = float_class_atom(width, &FloatClass::PositiveZero, a, phase, meter)?;
            let finite = float_class_atom(width, &FloatClass::Finite, a, phase, meter)?;
            let negative_zero = float_zero(width, true, phase, meter)?;
            let sort = float_sort(width);
            let equal_zero = compare_pred(&sort, &Comparison::Eq, a, &negative_zero, phase, meter)?;
            let not_negative = negation(
                float_class_atom(width, &FloatClass::NegativeZero, a, phase, meter)?,
                phase,
                meter,
            )?;
            let both = conjunction(finite, equal_zero, phase, meter)?;
            let consequent = conjunction(both, not_negative, phase, meter)?;
            implication(zero, consequent, phase, meter)?
        }
        FloatClass::NegativeZero => {
            let zero = float_class_atom(width, &FloatClass::NegativeZero, a, phase, meter)?;
            let finite = float_class_atom(width, &FloatClass::Finite, a, phase, meter)?;
            let positive_zero = float_zero(width, false, phase, meter)?;
            let sort = float_sort(width);
            let equal_zero = compare_pred(&sort, &Comparison::Eq, a, &positive_zero, phase, meter)?;
            let not_positive = negation(
                float_class_atom(width, &FloatClass::PositiveZero, a, phase, meter)?,
                phase,
                meter,
            )?;
            let both = conjunction(finite, equal_zero, phase, meter)?;
            let consequent = conjunction(both, not_positive, phase, meter)?;
            implication(zero, consequent, phase, meter)?
        }
    };
    conjunction(partition, body, phase, meter)
}

/// 幅の分類の分割（Lean の `floatPartition`）。四つの類が排反で網羅的であることを
/// 連言で表す。それぞれの類の原子は現れるたびに作り直す。
fn float_partition<S: ActionSink>(
    width: &FloatWidth,
    value: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let finite = float_class_atom(width, &FloatClass::Finite, value, phase, meter)?;
    let nan = float_class_atom(width, &FloatClass::Nan, value, phase, meter)?;
    let positive = float_class_atom(width, &FloatClass::PositiveInfinity, value, phase, meter)?;
    let negative = float_class_atom(width, &FloatClass::NegativeInfinity, value, phase, meter)?;
    let first = disjunction(finite, nan, phase, meter)?;
    let first = disjunction(first, positive, phase, meter)?;
    let first = disjunction(first, negative, phase, meter)?;

    let finite = float_class_atom(width, &FloatClass::Finite, value, phase, meter)?;
    let nan = float_class_atom(width, &FloatClass::Nan, value, phase, meter)?;
    let positive = float_class_atom(width, &FloatClass::PositiveInfinity, value, phase, meter)?;
    let negative = float_class_atom(width, &FloatClass::NegativeInfinity, value, phase, meter)?;
    let rest = disjunction(nan, positive, phase, meter)?;
    let rest = disjunction(rest, negative, phase, meter)?;
    let together = conjunction(finite, rest, phase, meter)?;
    let separated_finite = negation(together, phase, meter)?;

    let nan = float_class_atom(width, &FloatClass::Nan, value, phase, meter)?;
    let positive = float_class_atom(width, &FloatClass::PositiveInfinity, value, phase, meter)?;
    let negative = float_class_atom(width, &FloatClass::NegativeInfinity, value, phase, meter)?;
    let rest = disjunction(positive, negative, phase, meter)?;
    let together = conjunction(nan, rest, phase, meter)?;
    let separated_nan = negation(together, phase, meter)?;

    let positive = float_class_atom(width, &FloatClass::PositiveInfinity, value, phase, meter)?;
    let negative = float_class_atom(width, &FloatClass::NegativeInfinity, value, phase, meter)?;
    let together = conjunction(positive, negative, phase, meter)?;
    let separated_infinite = negation(together, phase, meter)?;

    let inner = conjunction(separated_nan, separated_infinite, phase, meter)?;
    let inner = conjunction(separated_finite, inner, phase, meter)?;
    conjunction(first, inner, phase, meter)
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

/// `not (compare sort op a b)`。比較の節と否定の節を作る。
fn comparison_negation<S: ActionSink>(
    sort: &Sort,
    op: &Comparison,
    a: &Term,
    b: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let comparison = compare_pred(sort, op, a, b, phase, meter)?;
    negation(comparison, phase, meter)
}

/// 幅に対応する float の sort（Lean の `floatSort`）。
fn float_sort(width: &FloatWidth) -> Sort {
    match width {
        FloatWidth::Binary32 => Sort::Float32,
        FloatWidth::Binary64 => Sort::Float64,
    }
}

/// 符号付きのゼロのビット列（Lean の `floatZero`）。
///
/// `negative` が真なら符号のビットを立てる。十進の `0` ではなく、ビット列の定数として
/// 作る（-0 と +0 の区別を構造に保つ）。
fn float_zero<S: ActionSink>(
    width: &FloatWidth,
    negative: bool,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    match width {
        FloatWidth::Binary32 => {
            let bits: u32 = if negative { 2_147_483_648 } else { 0 };
            float32_term(bits, phase, meter)
        }
        FloatWidth::Binary64 => {
            let bits: u64 = if negative {
                9_223_372_036_854_775_808
            } else {
                0
            };
            float64_term(bits, phase, meter)
        }
    }
}

/// 等号の節を一つ作り、その生成を数える。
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

fn data_eq_refl<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [term] = arguments else {
        return Ok(Vec::new());
    };
    Ok(vec![data_eq_pred(term, term, phase, meter)?])
}

fn data_eq_closed<S: ActionSink>(
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [left, right] = arguments else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    // 深い見方が記号の意味に依らない項だけを候補にする（Lean の `dataEqClosed` の
    // `cleanModel`: 記号の適用を含まない項と、結果が固定 sort の組込みの適用で
    // 引数が適用を含まない項）。構文だけの照らしで、数えない。
    if clean_model(left)
        && clean_model(right)
        && term_is_closed(left, phase, meter)?
        && term_is_closed(right, phase, meter)?
    {
        // 深い見方が得られない項（大きな整数の欄など）は候補にしない。既定値に
        // 潰すと異なる値が等しく見えるためである。
        if let (Some(left_seen), Some(right_seen)) = (
            data_see_in(left, None, phase, meter)?,
            data_see_in(right, None, phase, meter)?,
        ) && left_seen == right_seen
        {
            out.push(data_eq_pred(left, right, phase, meter)?);
        }
    }
    // 左がリストの値、右が全体のスロット列の部分を取り出す適用形なら、
    // 観測の等号の候補も返す（Lean の `listSliceShapeData`）。そうでなくても、
    // 閉じた清い項どうしのリストの観測が等しければ `obsEq .list` の候補を返す。
    if list_slice_shape_data(left, right) || list_obs_eq_closed_data(left, right, phase, meter)? {
        out.push(obs_eq_pred(&Sort::List, left, right, phase, meter)?);
    }
    Ok(out)
}

/// 深い見方が記号の意味に依らない項か（Lean の `cleanModel`）。
fn clean_model(term: &Term) -> bool {
    if !term.has_app() {
        return true;
    }
    let Term::App { head, arguments } = term else {
        return false;
    };
    matches!(head.symbol, SymbolRef::Builtin(_))
        && matches!(head.sig.result, SortSlot::Fixed(_))
        && arguments
            .iter()
            .all(|slot| slot.as_ref().is_none_or(|argument| !argument.has_app()))
}

/// 閉じた清い項どうしで、リストの観測が等しいか（Lean の `listObsEqClosedData`）。
pub(crate) fn list_obs_eq_closed_data<S: ActionSink>(
    left: &Term,
    right: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    if !clean_model(left) || !clean_model(right) {
        return Ok(false);
    }
    if !term_is_closed(left, phase, meter)? || !term_is_closed(right, phase, meter)? {
        return Ok(false);
    }
    let Some(left) = observe_as_list_closed(left, phase, meter)? else {
        return Ok(false);
    };
    let Some(right) = observe_as_list_closed(right, phase, meter)? else {
        return Ok(false);
    };
    Ok(left == right)
}

/// 左がリストの値、右がその全体からの部分を取り出す `listSlice` の適用で、
/// スロットの並びと区間が一致するか（Lean の `listSliceShapeData`）。
pub(crate) fn list_slice_shape_data(left: &Term, right: &Term) -> bool {
    let Term::ListValue(mid) = left else {
        return false;
    };
    let Term::App { head, arguments } = right else {
        return false;
    };
    if head.symbol != SymbolRef::Builtin(LogicBuiltin::ListSlice) || head.sig != list_slice_sig() {
        return false;
    }
    let [
        Some(Term::ListValue(root)),
        Some(Term::Integer(lo)),
        Some(Term::Add(measure, neg)),
    ] = arguments.as_slice()
    else {
        return false;
    };
    let Term::Measure(Measure::ListLength, root2) = measure.as_ref() else {
        return false;
    };
    let Term::Neg(hi) = neg.as_ref() else {
        return false;
    };
    let Term::Integer(hi) = hi.as_ref() else {
        return false;
    };
    let Term::ListValue(root2) = root2.as_ref() else {
        return false;
    };
    if root != root2 || *lo < 0 || *hi < 0 {
        return false;
    }
    let (Ok(start), Ok(end)) = (usize::try_from(*lo), usize::try_from(*hi)) else {
        return false;
    };
    let Some(total) = start.checked_add(end) else {
        return false;
    };
    if total > root.len() {
        return false;
    }
    let Some(stop) = root.len().checked_sub(end) else {
        return false;
    };
    root.get(start..stop)
        .is_some_and(|slice| mid.as_slice() == slice)
}

fn field_term<S: ActionSink>(
    reference: &FieldRef,
    term: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    let term = clone_term(term, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Term::Field(reference.clone(), Box::new(term)))
}

fn data_eq_field_congr<S: ActionSink>(
    reference: &FieldRef,
    constructors: &[ConName],
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [left, right] = arguments else {
        return Ok(Vec::new());
    };
    let premise = data_eq_pred(left, right, phase, meter)?;
    let left_field = field_term(reference, left, phase, meter)?;
    let right_field = field_term(reference, right, phase, meter)?;
    let conclusion = field::field_relation(
        &reference.result,
        constructors,
        None,
        &left_field,
        &right_field,
        phase,
        meter,
    )?;
    Ok(vec![implication(premise, conclusion, phase, meter)?])
}

fn data_eq_constructed_field<S: ActionSink>(
    reference: &FieldRef,
    constructors: &[ConName],
    arguments: &[Term],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<Pred>, ProofStop> {
    let [value @ Term::DataValue { fields, .. }, argument] = arguments else {
        return Ok(Vec::new());
    };
    let Term::DataValue { constructor, .. } = value else {
        return Ok(Vec::new());
    };
    if !constructors_equal(
        constructor,
        &ConName::declared(reference.constructor),
        phase,
        meter,
    )? {
        return Ok(Vec::new());
    }
    let slot = usize::try_from(reference.position)
        .ok()
        .and_then(|index| fields.get(index));
    let Some(Some(slot_term)) = slot else {
        return Ok(Vec::new());
    };
    if !term_eq(slot_term, argument, phase, meter)? {
        return Ok(Vec::new());
    }
    let field = field_term(reference, value, phase, meter)?;
    let conclusion = field::field_relation(
        &reference.result,
        constructors,
        None,
        &field,
        argument,
        phase,
        meter,
    )?;
    Ok(vec![conclusion])
}

fn equal<S: ActionSink>(
    left: Term,
    right: Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Pred::Eq(left, right))
}

/// 順序の節を一つ作り、その生成を数える。
fn less<S: ActionSink>(
    left: Term,
    right: Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Pred::Lt(left, right))
}

/// 順序の節を一つ作り、その生成を数える。
fn less_equal<S: ActionSink>(
    left: Term,
    right: Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Pred::Le(left, right))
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

/// 対象の所属の節を作る。値の項を複製し、節の生成を数える。
fn member<S: ActionSink>(
    kind: scope::Kind,
    value: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let value = clone_term(value, phase, meter)?;
    meter.work(phase, Operation::Element)?;
    Ok(Pred::Member {
        kind,
        value,
        range: scope::Range::Top,
    })
}

/// 文字の節を一つ作り、その生成を数える。
fn character_term<S: ActionSink>(
    value: char,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Term::Character(value))
}

/// 倍精度の浮動小数点数の節を一つ作り、その生成を数える。
fn float64_term<S: ActionSink>(
    bits: u64,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Term::Float64(bits))
}

/// 単精度の浮動小数点数の節を一つ作り、その生成を数える。
fn float32_term<S: ActionSink>(
    bits: u32,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Term::Float32(bits))
}

/// 十進の小数の節を一つ作り、その生成を数える。
fn decimal_term<S: ActionSink>(
    coefficient: i128,
    scale: u32,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Term::Decimal { coefficient, scale })
}

/// 単位の値の節を一つ作り、その生成を数える。
fn unit_term<S: ActionSink>(phase: Phase, meter: &mut StepMeter<'_, S>) -> Result<Term, ProofStop> {
    meter.work(phase, Operation::Element)?;
    Ok(Term::Unit)
}

/// 文字列の節を一つ作り、その生成を数える。字面の byte の読取りを数える。
fn string_term<S: ActionSink>(
    text: &str,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Term, ProofStop> {
    let count = u64::try_from(text.len()).map_err(|_| ProofStop::Malformed)?;
    meter.work_many(phase, Operation::ReadByte, count)?;
    meter.work(phase, Operation::Element)?;
    Ok(Term::String(std::sync::Arc::from(text)))
}
