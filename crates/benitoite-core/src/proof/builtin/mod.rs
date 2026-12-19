//! 登録済みの論理補題の葉の検査（Lean の `PreparedLeaf.checkRaw`）。
//!
//! 葉が使う補題と引数から候補を作り、葉の述語がそのどれかと構造で一致するかを
//! 確かめる。補題の候補の生成は `schema` に、欄の関係と `fieldAtom`・`measured` の
//! 候補の生成は `field` に置く。閉じた葉と長さの葉は Lean と同じく
//! 未使用の引数と参照を許し（旧の成功を保つ特別扱い）、`sameObservation` だけは
//! 参照が一つなら先行する原子の事実を写す。他の補題は参照を空に限る。
//! 使わない引数と参照を読まないので、閉じた評価と候補の生成、参照された事実の
//! 写しだけを数える（設計書 01-12「Surface checking and acceptance with refinements」「Refinement coefficients and primitive-operation accounting」）。

pub mod field;
pub mod schema;

use super::certificate::{BuiltinLemma, PreparedLeaf};
use super::closed::closed_true;
use super::steps::{ActionSink, Phase, ProofStop, StepMeter};
use super::term::{pred_eq, term_eq};
use crate::types::refine::{Measure, Pred, Term};

/// 枝の事実を引く入口。節の番号を受けて、その事実の述語を返す。
type FactReader<'a, S> =
    dyn for<'id> FnMut(u32, &mut StepMeter<'id, S>) -> Result<Option<Pred>, ProofStop> + 'a;

/// 一つの葉を raw の規則で検査する（Lean の `PreparedLeaf.checkRaw`）。
///
/// `fact(i)` は枝の i 番目の事実を述語として返す。`i` は枝の事実の並びの位置であり、
/// Lean の `facts.map (NNF.toPred keys)` の i 番目に当たる。範囲外の番号では
/// `Ok(None)` を返す（`Φ[i]?` の `none` と同じ）。参照された番号だけを写し、写しの
/// 仕事は渡された計上器で数える。範囲外の番号は空の述語にせず、呼び出し側が
/// 偽として扱う。
///
/// `closed`・`lengthNonnegative` の葉は、Lean と同じく未使用の引数と参照を許す
/// （旧の成功を保つ特別扱い）。`sameObservation` の葉は、参照が空なら
/// `schema::candidates` の候補と、参照が一つなら先行する原子の事実と構造で照合する。
/// 他の補題の葉は参照を空に限り、`schema::candidates` が作る候補（`fieldAtom`・
/// `measured` を含む）との構造の一致で照合する。候補が一つも無い補題の葉は
/// 受理されない。仕事は渡された段 `phase` で数える。
pub fn check_raw<S: ActionSink>(
    leaf: &PreparedLeaf,
    fact: &mut FactReader<'_, S>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    match &leaf.lemma {
        // 閉じた葉は述語の閉じた評価だけを見る。引数と参照は読まない。
        BuiltinLemma::Closed => closed_true(&leaf.predicate, phase, meter),
        // 長さの葉は、閉じた評価に加えて 0 ≤ len(t) の形を要求する。
        BuiltinLemma::LengthNonnegative => {
            if !closed_true(&leaf.predicate, phase, meter)? {
                return Ok(false);
            }
            Ok(is_nonnegative_length(&leaf.predicate))
        }
        // `sameObservation` だけは参照を一つまで許す（Lean の `[i]` の腕）。
        BuiltinLemma::SameObservation => {
            match leaf.references.as_slice() {
                // 参照が空なら、欄の無い `sameObservation` の候補と照合する。
                [] => {
                    let built = schema::candidates(&leaf.lemma, &leaf.arguments, phase, meter)?;
                    any_pred_eq(&leaf.predicate, &built, phase, meter)
                }
                // 参照が一つなら、その番号の先行する原子の事実を写す。引数の二項が
                // 構造で等しく、事実が葉の述語と等しく、事実が連言・選言・否定で
                // ないことを確かめる。範囲外の番号は空の述語にせず偽にする
                // （Lean の `Φ[i]?` の `none` と同じ）。
                [index] => {
                    let Some(predicate) = fact(*index, meter)? else {
                        return Ok(false);
                    };
                    let [left, right] = leaf.arguments.as_slice() else {
                        return Ok(false);
                    };
                    if !term_eq(left, right, phase, meter)? {
                        return Ok(false);
                    }
                    if !pred_eq(&predicate, &leaf.predicate, phase, meter)? {
                        return Ok(false);
                    }
                    Ok(!matches!(
                        predicate,
                        Pred::And(..) | Pred::Or(..) | Pred::Not(..)
                    ))
                }
                // 二つ以上の参照は Lean と同じく受理しない。
                _ => Ok(false),
            }
        }
        // 鎖の葉は、引数を空に限り、参照した `dataEq` の事実の列で両端をつなぐ
        // （Lean の `dataEqChainCheck` と同じ手続き）。
        BuiltinLemma::DataEqChain => {
            if !leaf.arguments.is_empty() || leaf.references.is_empty() {
                return Ok(false);
            }
            let Pred::ObsEq(crate::types::refine::Sort::Data, left, right) = &leaf.predicate else {
                return Ok(false);
            };
            data_eq_chain_check(left, &leaf.references, right, fact, phase, meter)
        }
        // Lean の一般の腕。参照を空に限り、補題に応じた候補の生成との構造の
        // 一致で照合する。
        BuiltinLemma::MeasureNonnegative
        | BuiltinLemma::BooleanApart
        | BuiltinLemma::CompareComplement
        | BuiltinLemma::CharactersSubset
        | BuiltinLemma::ConstructorApart
        | BuiltinLemma::ScalarOrder
        | BuiltinLemma::CharacterCodeRange
        | BuiltinLemma::CharacterCompare
        | BuiltinLemma::FloatCompareClass
        | BuiltinLemma::FieldAtom { .. }
        | BuiltinLemma::Measured
        | BuiltinLemma::ListValueLength
        | BuiltinLemma::DataEqRefl
        | BuiltinLemma::DataEqClosed
        | BuiltinLemma::DataEqFieldCongr { .. }
        | BuiltinLemma::DataEqConstructedField { .. }
        | BuiltinLemma::DivMod
        | BuiltinLemma::ListSliceLength
        | BuiltinLemma::ListAtSlice { .. }
        | BuiltinLemma::ListSliceWhole
        | BuiltinLemma::RegexUnsat { .. }
        | BuiltinLemma::RegexLength { .. }
        | BuiltinLemma::RegexChars { .. }
        | BuiltinLemma::CharactersBytes { .. }
        | BuiltinLemma::RegexPatternOfMatch => {
            if !leaf.references.is_empty() {
                return Ok(false);
            }
            // 候補の入口は `schema::candidates` 一つである。欄の原子と測度の
            // 関係も、この関数が `builtin::field` の候補へ振り分ける。
            let built = schema::candidates(&leaf.lemma, &leaf.arguments, phase, meter)?;
            if any_pred_eq(&leaf.predicate, &built, phase, meter)? {
                return Ok(true);
            }
            // `booleanApart` の第 3 の候補（真偽の網羅）は、2 候補と一致しないときにだけ作る。
            if matches!(leaf.lemma, BuiltinLemma::BooleanApart)
                && let Some(exhaust) = schema::boolean_exhaust(&leaf.arguments, phase, meter)?
            {
                return any_pred_eq(&leaf.predicate, &[exhaust], phase, meter);
            }
            Ok(false)
        }
    }
}

/// 参照した事実の列で、始点から終点まで `dataEq` の等式をつなぐ。
/// 各段の向きは、今の端点が事実の左辺と構造で一致すれば左から右、右辺と一致すれば
/// 右から左とする（Lean の `dataEqChainCheck` と同じ）。
fn data_eq_chain_check<S: ActionSink>(
    left: &Term,
    references: &[u32],
    right: &Term,
    fact: &mut FactReader<'_, S>,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    let mut current = left.clone();
    for &reference in references {
        let Some(predicate) = fact(reference, meter)? else {
            return Ok(false);
        };
        let Pred::ObsEq(crate::types::refine::Sort::Data, step_left, step_right) = &predicate
        else {
            return Ok(false);
        };
        if term_eq(&current, step_left, phase, meter)? {
            current = step_right.clone();
        } else if term_eq(&current, step_right, phase, meter)? {
            current = step_left.clone();
        } else {
            return Ok(false);
        }
    }
    term_eq(&current, right, phase, meter)
}

/// 作った候補のどれかと述語が構造で一致するか。候補を一つずつ比べ、最初に
/// 一致したところで止まる（Lean の `List.any (predEq l.predicate)`）。
fn any_pred_eq<S: ActionSink>(
    predicate: &Pred,
    built: &[Pred],
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    for candidate in built {
        if pred_eq(predicate, candidate, phase, meter)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `0 ≤ len(t)` の形か。Lean の `.lengthNonnegative` の腕と同じく、左が整数の 0、
/// 右が `listLength` の measure であることだけを見る（引数の項の形は問わない）。
fn is_nonnegative_length(pred: &Pred) -> bool {
    let Pred::Le(left, right) = pred else {
        return false;
    };
    matches!(left, Term::Integer(0)) && matches!(right, Term::Measure(Measure::ListLength, _))
}

#[cfg(test)]
mod tests {
    // 登録表の候補と葉の検査を Lean の例と比べる。テストの失敗は panic で表す
    // （AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use std::sync::Arc;

    use super::field;
    use super::schema::candidates;
    use super::*;

    /// このモジュールの試験が渡す段。
    const SEARCH: Phase = Phase::Search;
    use crate::proof::certificate::{BuiltinLemma, PreparedLeaf};
    use crate::proof::regex::{RegexStateTree, RegexTree};
    use crate::proof::steps::{Action, ActionLog, NoRecord, with_meter};
    use crate::proof::term::clone_pred;
    use crate::types::refine::{
        Comparison, ConName, FloatClass, FloatWidth, Measure, Pred, Sort, Term, TermVar,
        list_at_app, list_slice_app, regex_match_app, regex_pattern_app,
    };
    use crate::types::scope;

    fn var(index: u32) -> Term {
        Term::Var(TermVar::Bound(index))
    }

    fn int(value: i128) -> Term {
        Term::Integer(value)
    }

    fn boolean(value: bool) -> Term {
        Term::Boolean(value)
    }

    fn text(value: &str) -> Term {
        Term::String(Arc::from(value))
    }

    fn character(value: char) -> Term {
        Term::Character(value)
    }

    fn measure_term(measure: Measure, argument: Term) -> Term {
        Term::Measure(measure, Box::new(argument))
    }

    fn le(left: Term, right: Term) -> Pred {
        Pred::Le(left, right)
    }

    fn compare(sort: Sort, op: Comparison, left: Term, right: Term) -> Pred {
        Pred::Compare {
            sort,
            op,
            left,
            right,
        }
    }

    fn and(left: Pred, right: Pred) -> Pred {
        Pred::And(Box::new(left), Box::new(right))
    }

    fn not(argument: Pred) -> Pred {
        Pred::Not(Box::new(argument))
    }

    fn implies(left: Pred, right: Pred) -> Pred {
        Pred::Or(Box::new(not(left)), Box::new(right))
    }

    fn or(left: Pred, right: Pred) -> Pred {
        Pred::Or(Box::new(left), Box::new(right))
    }

    fn characters_in(text: Term, lo: char, hi: char) -> Pred {
        Pred::CharactersIn { text, lo, hi }
    }

    fn constructor_is(value: Term, name: &ConName) -> Pred {
        Pred::ConstructorIs {
            value,
            constructor: name.clone(),
        }
    }

    fn leaf(
        predicate: Pred,
        lemma: BuiltinLemma,
        arguments: Vec<Term>,
        references: Vec<u32>,
    ) -> PreparedLeaf {
        PreparedLeaf {
            predicate,
            lemma,
            arguments,
            references,
        }
    }

    /// 十分な上限で補題の候補を作る。
    fn run_candidates(lemma: &BuiltinLemma, arguments: &[Term]) -> Result<Vec<Pred>, ProofStop> {
        with_meter(u64::MAX, NoRecord, |meter| {
            candidates(lemma, arguments, SEARCH, meter)
        })
        .0
    }

    /// Lean の `registry` の行（`BuiltinSchema.candidates`）。`booleanApart` は探索の 2 候補の後に
    /// 葉の検査だけが作る第 3 の候補（真偽の網羅）を並べる。
    fn registry_candidates(lemma: &BuiltinLemma, arguments: &[Term]) -> Vec<Pred> {
        let mut out = run_candidates(lemma, arguments).unwrap();
        if matches!(lemma, BuiltinLemma::BooleanApart) {
            let exhaust = with_meter(u64::MAX, NoRecord, |meter| {
                schema::boolean_exhaust(arguments, SEARCH, meter)
            })
            .0
            .unwrap();
            out.extend(exhaust);
        }
        out
    }

    /// 指定した上限で補題の候補を作り、使用数も返す。
    fn run_candidates_with_limit(
        limit: u64,
        lemma: &BuiltinLemma,
        arguments: &[Term],
    ) -> (Result<Vec<Pred>, ProofStop>, u64) {
        let (result, usage, _) = with_meter(limit, NoRecord, |meter| {
            candidates(lemma, arguments, SEARCH, meter)
        });
        (result, usage.used)
    }

    /// 参照された事実を読む入口。閉じた葉と長さの葉では呼ばれない。
    fn unused_fact<S: ActionSink>(
        _: u32,
        _: &mut StepMeter<'_, S>,
    ) -> Result<Option<Pred>, ProofStop> {
        panic!("a closed or length leaf must not read a fact")
    }

    /// 十分な上限で葉を検査する。参照を読む腕が呼ばれたらテストを失敗させる。
    fn run_check(leaf: &PreparedLeaf) -> bool {
        let mut fact = unused_fact::<NoRecord>;
        let (result, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            check_raw(leaf, &mut fact, SEARCH, meter)
        });
        result.unwrap()
    }

    /// 事実の列を渡して葉を検査する。参照された番号だけを写し、範囲外の番号は
    /// `None` を返す（Lean の `Φ[i]?` と同じ）。写しは `clone_pred` で数える。
    fn run_check_with_facts(leaf: &PreparedLeaf, facts: &[Pred]) -> bool {
        let mut fact = |index: u32, meter: &mut StepMeter<'_, NoRecord>| {
            let Ok(position) = usize::try_from(index) else {
                return Ok(None);
            };
            let Some(predicate) = facts.get(position) else {
                return Ok(None);
            };
            clone_pred(predicate, SEARCH, meter).map(Some)
        };
        let (result, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            check_raw(leaf, &mut fact, SEARCH, meter)
        });
        result.unwrap()
    }

    /// `measureNonnegative` の 7 候補。Lean の `measures` の順に `0 ≤ measure(m, t)` を並べる。
    fn expected_measure_nonnegative(term: &Term) -> Vec<Pred> {
        [
            Measure::StringBytes,
            Measure::StringCharacters,
            Measure::ListLength,
            Measure::BytesLength,
            Measure::MapSize,
            Measure::SetSize,
            Measure::CharacterCode,
        ]
        .into_iter()
        .map(|measure| le(int(0), measure_term(measure, term.clone())))
        .collect()
    }

    /// `booleanApart` の 3 候補。Lean の `[false, true]` の順に、`t` が両方に等しくならない
    /// ことを並べ、最後に `t` が真か偽に等しいこと（真偽の網羅）を置く。
    fn expected_boolean_apart(term: &Term) -> Vec<Pred> {
        let mut out: Vec<Pred> = [false, true]
            .into_iter()
            .map(|value| {
                not(and(
                    compare(Sort::Boolean, Comparison::Eq, term.clone(), boolean(value)),
                    compare(Sort::Boolean, Comparison::Eq, term.clone(), boolean(!value)),
                ))
            })
            .collect();
        out.push(Pred::Or(
            Box::new(compare(
                Sort::Boolean,
                Comparison::Eq,
                term.clone(),
                boolean(true),
            )),
            Box::new(compare(
                Sort::Boolean,
                Comparison::Eq,
                term.clone(),
                boolean(false),
            )),
        ));
        out
    }

    /// `compareComplement` の 22 候補。Lean の `scalarSorts`（7 sort）の等号・非等号の補元 14 と、
    /// 順序を持つ Character・Decimal の 8 を、Lean と同じ順に並べる。
    fn expected_compare_complement(left: &Term, right: &Term) -> Vec<Pred> {
        let mut out = Vec::new();
        for sort in [
            Sort::Character,
            Sort::Decimal,
            Sort::Float64,
            Sort::Float32,
            Sort::Boolean,
            Sort::String,
            Sort::Unit,
        ] {
            out.push(implies(
                not(compare(
                    sort.clone(),
                    Comparison::Eq,
                    left.clone(),
                    right.clone(),
                )),
                compare(sort.clone(), Comparison::Ne, left.clone(), right.clone()),
            ));
            out.push(implies(
                compare(sort.clone(), Comparison::Ne, left.clone(), right.clone()),
                not(compare(sort, Comparison::Eq, left.clone(), right.clone())),
            ));
        }
        for sort in [Sort::Character, Sort::Decimal] {
            out.push(implies(
                not(compare(
                    sort.clone(),
                    Comparison::Lt,
                    left.clone(),
                    right.clone(),
                )),
                compare(sort.clone(), Comparison::Ge, left.clone(), right.clone()),
            ));
            out.push(implies(
                compare(sort.clone(), Comparison::Ge, left.clone(), right.clone()),
                not(compare(
                    sort.clone(),
                    Comparison::Lt,
                    left.clone(),
                    right.clone(),
                )),
            ));
            out.push(implies(
                not(compare(
                    sort.clone(),
                    Comparison::Le,
                    left.clone(),
                    right.clone(),
                )),
                compare(sort.clone(), Comparison::Gt, left.clone(), right.clone()),
            ));
            out.push(implies(
                compare(sort.clone(), Comparison::Gt, left.clone(), right.clone()),
                not(compare(sort, Comparison::Le, left.clone(), right.clone())),
            ));
        }
        out
    }

    /// Lean の `observationAtom` をテスト側で写したもの。引数の項をそのまま使う。
    fn expected_observation_atom(sort: &Sort, value: &Term) -> Pred {
        match sort {
            Sort::Integer => Pred::Eq(value.clone(), int(0)),
            Sort::Character => compare(
                Sort::Character,
                Comparison::Eq,
                value.clone(),
                character('\u{0}'),
            ),
            Sort::Float64 => compare(
                Sort::Float64,
                Comparison::Eq,
                value.clone(),
                Term::Float64(0),
            ),
            Sort::Float32 => compare(
                Sort::Float32,
                Comparison::Eq,
                value.clone(),
                Term::Float32(0),
            ),
            Sort::Decimal => compare(
                Sort::Decimal,
                Comparison::Eq,
                value.clone(),
                Term::Decimal {
                    coefficient: 0,
                    scale: 0,
                },
            ),
            Sort::Boolean => compare(Sort::Boolean, Comparison::Eq, value.clone(), boolean(false)),
            Sort::Unit => compare(Sort::Unit, Comparison::Eq, value.clone(), Term::Unit),
            Sort::String => compare(Sort::String, Comparison::Eq, value.clone(), text("")),
            Sort::List => le(int(0), measure_term(Measure::ListLength, value.clone())),
            Sort::Bytes => le(int(0), measure_term(Measure::BytesLength, value.clone())),
            Sort::Map => le(int(0), measure_term(Measure::MapSize, value.clone())),
            Sort::Set => le(int(0), measure_term(Measure::SetSize, value.clone())),
            Sort::Data => Pred::ConstructorIs {
                value: value.clone(),
                constructor: ConName::empty(),
            },
            Sort::Target(kind) => Pred::Member {
                kind: *kind,
                value: value.clone(),
                range: scope::Range::Top,
            },
        }
    }

    /// `sameObservation` の 16 候補。Lean の `sorts` の順に、16 sort の観測の原子の含意を並べる。
    fn expected_same_observation(left: &Term, right: &Term) -> Vec<Pred> {
        [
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
        ]
        .into_iter()
        .map(|sort| {
            implies(
                expected_observation_atom(&sort, left),
                expected_observation_atom(&sort, right),
            )
        })
        .collect()
    }

    /// `scalarOrder` の推移の規則を、Lean の `implies (and p q) r` の形で作る。
    fn scalar_trans(
        sort: &Sort,
        first_op: Comparison,
        second_op: Comparison,
        conclusion_op: Comparison,
        a: &Term,
        b: &Term,
        c: &Term,
    ) -> Pred {
        implies(
            and(
                compare(sort.clone(), first_op, a.clone(), b.clone()),
                compare(sort.clone(), second_op, b.clone(), c.clone()),
            ),
            compare(sort.clone(), conclusion_op, a.clone(), c.clone()),
        )
    }

    /// `scalarOrder` の 30 候補。Lean の `scalarRules`（6）を順序を持つ 4 sort に、
    /// `equalityRules`（2）を等号だけを持つ 3 sort に、Lean と同じ順で並べる。
    fn expected_scalar_order(a: &Term, b: &Term, c: &Term) -> Vec<Pred> {
        let mut out = Vec::new();
        for sort in [Sort::Character, Sort::Decimal, Sort::Float64, Sort::Float32] {
            out.push(implies(
                compare(sort.clone(), Comparison::Eq, a.clone(), b.clone()),
                compare(sort.clone(), Comparison::Eq, b.clone(), a.clone()),
            ));
            out.push(scalar_trans(
                &sort,
                Comparison::Eq,
                Comparison::Eq,
                Comparison::Eq,
                a,
                b,
                c,
            ));
            out.push(scalar_trans(
                &sort,
                Comparison::Lt,
                Comparison::Lt,
                Comparison::Lt,
                a,
                b,
                c,
            ));
            out.push(scalar_trans(
                &sort,
                Comparison::Le,
                Comparison::Le,
                Comparison::Le,
                a,
                b,
                c,
            ));
            out.push(scalar_trans(
                &sort,
                Comparison::Lt,
                Comparison::Le,
                Comparison::Lt,
                a,
                b,
                c,
            ));
            out.push(scalar_trans(
                &sort,
                Comparison::Le,
                Comparison::Lt,
                Comparison::Lt,
                a,
                b,
                c,
            ));
        }
        for sort in [Sort::Boolean, Sort::String, Sort::Unit] {
            out.push(implies(
                compare(sort.clone(), Comparison::Eq, a.clone(), b.clone()),
                compare(sort.clone(), Comparison::Eq, b.clone(), a.clone()),
            ));
            out.push(scalar_trans(
                &sort,
                Comparison::Eq,
                Comparison::Eq,
                Comparison::Eq,
                a,
                b,
                c,
            ));
        }
        out
    }

    /// `characterCodeRange` の 1 候補。Lean の `characterCodeRange` の連言をそのまま作る。
    fn expected_character_code_range(term: &Term) -> Pred {
        let code = measure_term(Measure::CharacterCode, term.clone());
        and(
            le(int(0), code.clone()),
            and(
                le(code.clone(), int(1_114_111)),
                or(
                    Pred::Lt(code.clone(), int(55_296)),
                    Pred::Lt(int(57_343), code),
                ),
            ),
        )
    }

    /// Lean の `comparisonInteger` をテスト側で写したもの。
    fn expected_comparison_integer(op: Comparison, a: &Term, b: &Term) -> Pred {
        match op {
            Comparison::Eq => Pred::Eq(a.clone(), b.clone()),
            Comparison::Ne => not(Pred::Eq(a.clone(), b.clone())),
            Comparison::Lt => Pred::Lt(a.clone(), b.clone()),
            Comparison::Le => Pred::Le(a.clone(), b.clone()),
            Comparison::Gt => Pred::Lt(b.clone(), a.clone()),
            Comparison::Ge => Pred::Le(b.clone(), a.clone()),
        }
    }

    /// `characterCompare` の 6 候補。Lean の `comparisons` の順に、両方向の含意の連言を並べる。
    fn expected_character_compare(a: &Term, b: &Term) -> Vec<Pred> {
        [
            Comparison::Eq,
            Comparison::Ne,
            Comparison::Lt,
            Comparison::Le,
            Comparison::Gt,
            Comparison::Ge,
        ]
        .into_iter()
        .map(|op| {
            let first_code = measure_term(Measure::CharacterCode, a.clone());
            let second_code = measure_term(Measure::CharacterCode, b.clone());
            and(
                implies(
                    compare(Sort::Character, op.clone(), a.clone(), b.clone()),
                    expected_comparison_integer(op.clone(), &first_code, &second_code),
                ),
                implies(
                    expected_comparison_integer(op.clone(), &first_code, &second_code),
                    compare(Sort::Character, op, a.clone(), b.clone()),
                ),
            )
        })
        .collect()
    }

    /// Lean の `floatSort` をテスト側で写したもの。
    fn expected_float_sort(width: &FloatWidth) -> Sort {
        match width {
            FloatWidth::Binary32 => Sort::Float32,
            FloatWidth::Binary64 => Sort::Float64,
        }
    }

    /// Lean の `floatZero` をテスト側で写したもの。
    fn expected_float_zero(width: &FloatWidth, negative: bool) -> Term {
        match width {
            FloatWidth::Binary32 => Term::Float32(if negative { 2_147_483_648 } else { 0 }),
            FloatWidth::Binary64 => Term::Float64(if negative {
                9_223_372_036_854_775_808
            } else {
                0
            }),
        }
    }

    /// Lean の `.floatClass w c a` をテスト側で写したもの。
    fn expected_float_class_atom(width: &FloatWidth, class: &FloatClass, value: &Term) -> Pred {
        Pred::FloatClass {
            width: width.clone(),
            class: class.clone(),
            value: value.clone(),
        }
    }

    /// Lean の `floatPartition` をテスト側で写したもの。
    fn expected_float_partition(width: &FloatWidth, value: &Term) -> Pred {
        let finite = expected_float_class_atom(width, &FloatClass::Finite, value);
        let nan = expected_float_class_atom(width, &FloatClass::Nan, value);
        let positive = expected_float_class_atom(width, &FloatClass::PositiveInfinity, value);
        let negative = expected_float_class_atom(width, &FloatClass::NegativeInfinity, value);
        and(
            or(
                or(or(finite.clone(), nan.clone()), positive.clone()),
                negative.clone(),
            ),
            and(
                not(and(
                    finite.clone(),
                    or(or(nan.clone(), positive.clone()), negative.clone()),
                )),
                and(
                    not(and(nan.clone(), or(positive.clone(), negative.clone()))),
                    not(and(positive, negative)),
                ),
            ),
        )
    }

    /// Lean の `floatClass` の類ごとの含意をテスト側で写したもの。
    fn expected_float_class_body(
        width: &FloatWidth,
        class: &FloatClass,
        a: &Term,
        b: &Term,
    ) -> Pred {
        let sort = expected_float_sort(width);
        match class {
            FloatClass::Finite => implies(
                expected_float_class_atom(width, &FloatClass::Finite, a),
                and(
                    not(expected_float_class_atom(width, &FloatClass::Nan, a)),
                    and(
                        not(expected_float_class_atom(
                            width,
                            &FloatClass::PositiveInfinity,
                            a,
                        )),
                        not(expected_float_class_atom(
                            width,
                            &FloatClass::NegativeInfinity,
                            a,
                        )),
                    ),
                ),
            ),
            FloatClass::Nan => implies(
                expected_float_class_atom(width, &FloatClass::Nan, a),
                and(
                    not(compare(sort.clone(), Comparison::Eq, a.clone(), b.clone())),
                    and(
                        not(compare(sort.clone(), Comparison::Lt, a.clone(), b.clone())),
                        and(
                            not(compare(sort.clone(), Comparison::Le, a.clone(), b.clone())),
                            and(
                                not(compare(sort.clone(), Comparison::Gt, a.clone(), b.clone())),
                                not(compare(sort, Comparison::Ge, a.clone(), b.clone())),
                            ),
                        ),
                    ),
                ),
            ),
            FloatClass::PositiveInfinity => implies(
                and(
                    expected_float_class_atom(width, &FloatClass::PositiveInfinity, a),
                    expected_float_class_atom(width, &FloatClass::Finite, b),
                ),
                and(
                    compare(sort.clone(), Comparison::Gt, a.clone(), b.clone()),
                    not(compare(sort, Comparison::Le, a.clone(), b.clone())),
                ),
            ),
            FloatClass::NegativeInfinity => implies(
                and(
                    expected_float_class_atom(width, &FloatClass::NegativeInfinity, a),
                    expected_float_class_atom(width, &FloatClass::Finite, b),
                ),
                and(
                    compare(sort.clone(), Comparison::Lt, a.clone(), b.clone()),
                    not(compare(sort, Comparison::Ge, a.clone(), b.clone())),
                ),
            ),
            FloatClass::PositiveZero => implies(
                expected_float_class_atom(width, &FloatClass::PositiveZero, a),
                and(
                    and(
                        expected_float_class_atom(width, &FloatClass::Finite, a),
                        compare(
                            sort,
                            Comparison::Eq,
                            a.clone(),
                            expected_float_zero(width, true),
                        ),
                    ),
                    not(expected_float_class_atom(
                        width,
                        &FloatClass::NegativeZero,
                        a,
                    )),
                ),
            ),
            FloatClass::NegativeZero => implies(
                expected_float_class_atom(width, &FloatClass::NegativeZero, a),
                and(
                    and(
                        expected_float_class_atom(width, &FloatClass::Finite, a),
                        compare(
                            sort,
                            Comparison::Eq,
                            a.clone(),
                            expected_float_zero(width, false),
                        ),
                    ),
                    not(expected_float_class_atom(
                        width,
                        &FloatClass::PositiveZero,
                        a,
                    )),
                ),
            ),
        }
    }

    /// `floatCompareClass` の 12 候補。Lean の `[binary32, binary64]` と `classes` の順に並べる。
    fn expected_float_compare_class(a: &Term, b: &Term) -> Vec<Pred> {
        let mut out = Vec::new();
        for width in [FloatWidth::Binary32, FloatWidth::Binary64] {
            for class in [
                FloatClass::Finite,
                FloatClass::Nan,
                FloatClass::PositiveInfinity,
                FloatClass::NegativeInfinity,
                FloatClass::PositiveZero,
                FloatClass::NegativeZero,
            ] {
                out.push(and(
                    expected_float_partition(&width, a),
                    expected_float_class_body(&width, &class, a, b),
                ));
            }
        }
        out
    }

    /// 述語の中の構成子の判定を集める。data の行の位置と名前を見るために使う。
    fn collect_constructors(pred: &Pred, out: &mut Vec<ConName>) {
        match pred {
            Pred::ConstructorIs { constructor, .. } => out.push(constructor.clone()),
            Pred::And(left, right) | Pred::Or(left, right) => {
                collect_constructors(left, out);
                collect_constructors(right, out);
            }
            Pred::Not(inner) => collect_constructors(inner, out),
            Pred::True
            | Pred::False
            | Pred::Eq(..)
            | Pred::Le(..)
            | Pred::Lt(..)
            | Pred::Compare { .. }
            | Pred::FloatClass { .. }
            | Pred::DecimalRepresented(..)
            | Pred::CharactersIn { .. }
            | Pred::Member { .. }
            | Pred::ObsEq(..) => {}
        }
    }

    /// 述語が構成子の判定を含むか。data の行だけが含むことを見る。
    fn contains_constructor(pred: &Pred) -> bool {
        let mut names = Vec::new();
        collect_constructors(pred, &mut names);
        !names.is_empty()
    }

    #[test]
    fn candidates_b01_to_b07_match_lean_registry() {
        // Lean の R/BuiltinLogicExamples.lean の `samples`・`registry` の最初の七つの補題の
        // 7 行（registry の長さは [1,1,7,3,22,1,1]）を比べる。行ごとに Lean の
        // 宣言 `samples` の葉と、`registry` が作る候補の並びを照らす。比べる入口は
        // proof::builtin::check_raw（Lean の PreparedLeaf.checkRaw。raw の葉だけを
        // 見る段なので、証明書全体の Certificate.check は使わない）。

        // closed（samples の 1 行目）。registry は元の葉 1 枚で、候補は空。
        let closed = leaf(
            Pred::True,
            BuiltinLemma::Closed,
            vec![var(0), text("unused")],
            vec![7],
        );
        assert!(run_check(&closed));
        assert!(
            run_candidates(&BuiltinLemma::Closed, &[])
                .unwrap()
                .is_empty()
        );

        // lengthNonnegative（samples の 2 行目）。registry は元の葉 1 枚で、
        // 候補は空。
        let nonnegative = leaf(
            le(
                int(0),
                measure_term(Measure::ListLength, Term::ListValue(Vec::new())),
            ),
            BuiltinLemma::LengthNonnegative,
            vec![var(1)],
            vec![3],
        );
        assert!(run_check(&nonnegative));
        assert!(
            run_candidates(&BuiltinLemma::LengthNonnegative, &[])
                .unwrap()
                .is_empty()
        );

        // 非負性から構成子の排他性まで（samples の 3〜7 行目）。候補の数を Lean の registry の行と
        // 比べ、並びを位置ごとに比べる（集合の比較にしない）。
        let rows = vec![
            (
                "measureNonnegative（samples の 3 行目）",
                BuiltinLemma::MeasureNonnegative,
                vec![var(0)],
                expected_measure_nonnegative(&var(0)),
            ),
            (
                "booleanApart（samples の 4 行目）",
                BuiltinLemma::BooleanApart,
                vec![var(0)],
                expected_boolean_apart(&var(0)),
            ),
            (
                "compareComplement（samples の 5 行目）",
                BuiltinLemma::CompareComplement,
                vec![var(0), var(1)],
                expected_compare_complement(&var(0), &var(1)),
            ),
            (
                "charactersSubset（samples の 6 行目）",
                BuiltinLemma::CharactersSubset,
                vec![
                    var(0),
                    character('a'),
                    character('z'),
                    character('A'),
                    character('~'),
                ],
                vec![implies(
                    characters_in(var(0), 'a', 'z'),
                    characters_in(var(0), 'A', '~'),
                )],
            ),
            (
                "constructorApart（samples の 7 行目）",
                BuiltinLemma::ConstructorApart,
                vec![var(0), text("A"), text("B")],
                vec![not(and(
                    constructor_is(var(0), &ConName::from_text("A")),
                    constructor_is(var(0), &ConName::from_text("B")),
                ))],
            ),
        ];
        for (row, lemma, arguments, expected) in rows {
            let actual = registry_candidates(&lemma, &arguments);
            assert_eq!(actual.len(), expected.len(), "{row}: 候補の数");
            for (position, (got, want)) in actual.iter().zip(expected.iter()).enumerate() {
                assert_eq!(got, want, "{row}: 候補 {position}");
            }
            // registry.flatten.all (PreparedLeaf.checkRaw []) = true。候補を一つずつ
            // 葉の述語にして、参照を空にすると受理される。
            for candidate in &actual {
                let accepted = leaf(
                    candidate.clone(),
                    lemma.clone(),
                    arguments.clone(),
                    Vec::new(),
                );
                assert!(run_check(&accepted), "{row}: 候補が受理されない");
            }
            // samples.all (fun (_, l) => !(checkRaw Φ {l with predicate := .falsity}))
            let rejected = leaf(Pred::False, lemma, arguments, Vec::new());
            assert!(!run_check(&rejected), "{row}: falsity を受理した");
        }
    }

    #[test]
    fn closed_and_length_leaves_ignore_unused_arguments_like_lean() {
        // Lean の PreparedLeaf.checkRaw の .closed と .lengthNonnegative の腕は、
        // 未使用の引数と参照を許す（旧の成功を保つ特別扱い）。未使用の引数と参照を
        // 付けても閉じた葉と長さの葉は受理され、参照を読む腕は呼ばれないことを
        // 確かめる。run_check の事実の入口は、呼ばれたらテストを失敗させる。
        let unused_arguments = vec![var(0), text("unused"), character('x'), int(42)];
        let unused_references = vec![0, 7, 9];
        assert!(run_check(&leaf(
            Pred::True,
            BuiltinLemma::Closed,
            unused_arguments.clone(),
            unused_references.clone(),
        )));
        assert!(run_check(&leaf(
            le(int(0), int(1)),
            BuiltinLemma::Closed,
            unused_arguments.clone(),
            unused_references.clone(),
        )));
        let nonnegative = le(
            int(0),
            measure_term(Measure::ListLength, Term::ListValue(Vec::new())),
        );
        assert!(run_check(&leaf(
            nonnegative,
            BuiltinLemma::LengthNonnegative,
            unused_arguments,
            unused_references,
        )));

        // 閉じていない述語、長さの形でない述語、measure の違う述語は受理されない。
        assert!(!run_check(&leaf(
            le(int(0), var(0)),
            BuiltinLemma::Closed,
            Vec::new(),
            Vec::new(),
        )));
        assert!(!run_check(&leaf(
            le(int(0), int(1)),
            BuiltinLemma::LengthNonnegative,
            Vec::new(),
            Vec::new(),
        )));
        assert!(!run_check(&leaf(
            le(int(0), measure_term(Measure::StringBytes, text("ab")),),
            BuiltinLemma::LengthNonnegative,
            Vec::new(),
            Vec::new(),
        )));
        assert!(!run_check(&leaf(
            le(int(0), measure_term(Measure::ListLength, var(0))),
            BuiltinLemma::LengthNonnegative,
            Vec::new(),
            Vec::new(),
        )));
        assert!(!run_check(&leaf(
            le(measure_term(Measure::ListLength, var(0)), int(0)),
            BuiltinLemma::LengthNonnegative,
            Vec::new(),
            Vec::new(),
        )));
    }

    /// Lean の R/BuiltinLogicExamples.lean の `alteredLeaves` の 6 行を、行ごとの
    /// 事実 Φ と葉の対にして返す（Lean の `alteredBuiltin` の入力）。
    /// 5 行目は参照が二つであり、6 行目は事実 Φ[0] が連言である。
    fn altered_builtin_rows() -> Vec<(Vec<Pred>, PreparedLeaf)> {
        vec![
            // 1 行目: charactersSubset の端点の包含が逆。
            (
                Vec::new(),
                leaf(
                    implies(
                        characters_in(var(0), 'A', '~'),
                        characters_in(var(0), 'a', 'z'),
                    ),
                    BuiltinLemma::CharactersSubset,
                    vec![
                        var(0),
                        character('A'),
                        character('~'),
                        character('a'),
                        character('z'),
                    ],
                    Vec::new(),
                ),
            ),
            // 2 行目: constructorApart の二つの名前が同じ。
            (
                Vec::new(),
                leaf(
                    not(and(
                        constructor_is(var(0), &ConName::from_text("A")),
                        constructor_is(var(0), &ConName::from_text("A")),
                    )),
                    BuiltinLemma::ConstructorApart,
                    vec![var(0), text("A"), text("A")],
                    Vec::new(),
                ),
            ),
            // 3 行目: scalarOrder の推移の結論を取り違えている。
            (
                Vec::new(),
                leaf(
                    implies(
                        and(
                            compare(Sort::Decimal, Comparison::Lt, var(0), var(1)),
                            compare(Sort::Decimal, Comparison::Lt, var(1), var(2)),
                        ),
                        compare(Sort::Decimal, Comparison::Lt, var(2), var(0)),
                    ),
                    BuiltinLemma::ScalarOrder,
                    vec![var(0), var(1), var(2)],
                    Vec::new(),
                ),
            ),
            // 4 行目: string の順序の推移（string は順序を持たない）。
            (
                Vec::new(),
                leaf(
                    implies(
                        and(
                            compare(Sort::String, Comparison::Lt, var(0), var(1)),
                            compare(Sort::String, Comparison::Lt, var(1), var(2)),
                        ),
                        compare(Sort::String, Comparison::Lt, var(0), var(2)),
                    ),
                    BuiltinLemma::ScalarOrder,
                    vec![var(0), var(1), var(2)],
                    Vec::new(),
                ),
            ),
            // 5 行目: sameObservation の参照が二つある。参照を読まずに偽になる。
            (
                vec![le(var(0), int(1)), le(var(0), int(1))],
                leaf(
                    le(var(0), int(1)),
                    BuiltinLemma::SameObservation,
                    vec![var(0), var(0)],
                    vec![0, 1],
                ),
            ),
            // 6 行目: sameObservation の参照先が連言である。事実は読むが、
            // 連言・選言・否定は原子でないので偽になる。
            (
                vec![and(Pred::True, Pred::True)],
                leaf(
                    and(Pred::True, Pred::True),
                    BuiltinLemma::SameObservation,
                    vec![var(0), var(0)],
                    vec![0],
                ),
            ),
        ]
    }

    #[test]
    fn altered_leaves_are_rejected() {
        // Lean の R/BuiltinLogicExamples.lean の `alteredLeaves` の 6 行をそのまま
        // 写し、checkRaw が偽を返すことを比べる（入口は proof::builtin::check_raw）。
        // 1・2 行目は charactersSubset・constructorApart、3・4 行目は scalarOrder、
        // 5・6 行目は sameObservation の行である。どれも Lean の規則でも偽になる。
        // 5・6 行目は同じObservation の行であり、6 行目は事実 Φ[0] を読む。
        // 事実の列は Lean の `alteredLeaves` の各行の Φ をそのまま渡す。
        for (position, (facts, leaf)) in altered_builtin_rows().iter().enumerate() {
            assert!(
                !run_check_with_facts(leaf, facts),
                "alteredLeaves の {position} 行目を受理した"
            );
        }
    }

    #[test]
    fn check_raw_matches_lean_registry() {
        // Lean の R/ProofReplayExamples.lean の `builtin100` と `alteredBuiltin` の
        // 行を全行通す。builtin100 は R/BuiltinLogicExamples.lean の
        // `registry.flatten`（16 補題・105 葉。この入口の raw 候補の列は booleanApart の
        // 第 3 候補を葉の検査だけが作るため 104 葉）を事実を空にして
        // `PreparedLeaf.checkRaw []` に通したものであり、alteredBuiltin は
        // `alteredLeaves` の 6 行を、その Φ を渡して偽になることの全行である。
        // 比べる入口は proof::builtin::check_raw である。

        // `registry` は `.closed` と `.lengthNonnegative` だけ元の葉 1 枚を残し、
        // 他の補題は `candidates` の全候補を参照なしの葉にする。この 2 行は
        // samples の元の葉をそのまま読む。
        let direct = [
            (
                "closed",
                leaf(Pred::True, BuiltinLemma::Closed, Vec::new(), Vec::new()),
            ),
            (
                "lengthNonnegative",
                leaf(
                    le(
                        int(0),
                        measure_term(Measure::ListLength, Term::ListValue(Vec::new())),
                    ),
                    BuiltinLemma::LengthNonnegative,
                    Vec::new(),
                    Vec::new(),
                ),
            ),
        ];
        let mut total = 0;
        for (name, accepted) in direct {
            assert!(run_check(&accepted), "{name}: registry の葉が受理されない");
            total += 1;
        }

        // 残る 14 補題の registry の行。行の最後は Lean の registry の葉の数である
        // （[7,2,22,1,1,16,30,1,6,12,1,1,1,1]）。
        let rows: Vec<(&str, BuiltinLemma, Vec<Term>, usize)> = vec![
            (
                "measureNonnegative（samples の 3 行目）",
                BuiltinLemma::MeasureNonnegative,
                vec![var(0)],
                7,
            ),
            (
                "booleanApart（samples の 4 行目）",
                BuiltinLemma::BooleanApart,
                vec![var(0)],
                2,
            ),
            (
                "compareComplement（samples の 5 行目）",
                BuiltinLemma::CompareComplement,
                vec![var(0), var(1)],
                22,
            ),
            (
                "charactersSubset（samples の 6 行目）",
                BuiltinLemma::CharactersSubset,
                vec![
                    var(0),
                    character('a'),
                    character('z'),
                    character('A'),
                    character('~'),
                ],
                1,
            ),
            (
                "constructorApart（samples の 7 行目）",
                BuiltinLemma::ConstructorApart,
                vec![var(0), text("A"), text("B")],
                1,
            ),
            (
                "sameObservation（samples の 8 行目）",
                BuiltinLemma::SameObservation,
                vec![var(0), var(0)],
                16,
            ),
            (
                "scalarOrder（samples の 9 行目）",
                BuiltinLemma::ScalarOrder,
                vec![var(0), var(1), var(2)],
                30,
            ),
            (
                "characterCodeRange（samples の 10 行目）",
                BuiltinLemma::CharacterCodeRange,
                vec![var(0)],
                1,
            ),
            (
                "characterCompare（samples の 11 行目）",
                BuiltinLemma::CharacterCompare,
                vec![var(0), var(1)],
                6,
            ),
            (
                "floatCompareClass（samples の 12 行目）",
                BuiltinLemma::FloatCompareClass,
                vec![var(0), var(1)],
                12,
            ),
            (
                "divMod（samples の 13 行目）",
                BuiltinLemma::DivMod,
                vec![var(0), int(2)],
                1,
            ),
            (
                "listSliceLength（samples の 14 行目）",
                BuiltinLemma::ListSliceLength,
                vec![var(0), var(1), var(2)],
                1,
            ),
            (
                "listAtSlice（samples の 15 行目）",
                BuiltinLemma::ListAtSlice {
                    sort: Sort::Integer,
                    constructors: Vec::new(),
                    result_data: None,
                },
                vec![var(0), var(1), var(2), var(3)],
                1,
            ),
            (
                "listSliceWhole（samples の 16 行目）",
                BuiltinLemma::ListSliceWhole,
                vec![var(0)],
                1,
            ),
        ];
        for (name, lemma, arguments, length) in rows {
            let registry = run_candidates(&lemma, &arguments).unwrap();
            assert_eq!(registry.len(), length, "{name}: registry の行の長さ");
            for candidate in registry {
                let accepted = leaf(candidate, lemma.clone(), arguments.clone(), Vec::new());
                assert!(run_check(&accepted), "{name}: registry の葉が受理されない");
                total += 1;
            }
        }
        assert_eq!(total, 104, "registry.flatten の raw 候補の葉の数");

        // `alteredBuiltin` の 6 行。行ごとに Lean の Φ を渡す。5 行目は参照が
        // 二つであり、偽になる前に事実を読まない。6 行目は事実を読むが、連言は
        // 原子でないので偽になる。
        let altered = altered_builtin_rows();
        for (position, (facts, rejected)) in altered.iter().enumerate() {
            assert!(
                !run_check_with_facts(rejected, facts),
                "alteredBuiltin の {position} 行目を受理した"
            );
        }

        // `sameObservation` の参照付きの腕。参照が一つなら、先行する原子の事実を
        // 写し、引数の二項が同じで事実が述語と等しく、事実が原子であることを
        // 要求する。範囲外の参照を空の述語として受理しないことを行に含める。
        let fact_atom = constructor_is(var(0), &ConName::from_text("A"));
        let reference_rows: Vec<(&str, Vec<Pred>, PreparedLeaf, bool)> = vec![
            (
                "先行する原子を写す",
                vec![fact_atom.clone()],
                leaf(
                    fact_atom.clone(),
                    BuiltinLemma::SameObservation,
                    vec![var(0), var(0)],
                    vec![0],
                ),
                true,
            ),
            (
                "参照の範囲外は空の述語にしない",
                Vec::new(),
                leaf(
                    fact_atom.clone(),
                    BuiltinLemma::SameObservation,
                    vec![var(0), var(0)],
                    vec![0],
                ),
                false,
            ),
            (
                "引数の二項が構造で等しくない",
                vec![fact_atom.clone()],
                leaf(
                    fact_atom.clone(),
                    BuiltinLemma::SameObservation,
                    vec![var(0), var(1)],
                    vec![0],
                ),
                false,
            ),
            (
                "参照先が葉の述語と等しくない",
                vec![constructor_is(var(0), &ConName::from_text("B"))],
                leaf(
                    fact_atom.clone(),
                    BuiltinLemma::SameObservation,
                    vec![var(0), var(0)],
                    vec![0],
                ),
                false,
            ),
            (
                "引数が二項でない",
                vec![fact_atom.clone()],
                leaf(
                    fact_atom.clone(),
                    BuiltinLemma::SameObservation,
                    vec![var(0)],
                    vec![0],
                ),
                false,
            ),
            (
                "参照先が選言である",
                vec![or(Pred::True, Pred::False)],
                leaf(
                    or(Pred::True, Pred::False),
                    BuiltinLemma::SameObservation,
                    vec![var(0), var(0)],
                    vec![0],
                ),
                false,
            ),
            (
                "参照先が否定である",
                vec![not(Pred::True)],
                leaf(
                    not(Pred::True),
                    BuiltinLemma::SameObservation,
                    vec![var(0), var(0)],
                    vec![0],
                ),
                false,
            ),
            (
                "参照先が順序の原子である",
                vec![le(var(0), int(1))],
                leaf(
                    le(var(0), int(1)),
                    BuiltinLemma::SameObservation,
                    vec![var(0), var(0)],
                    vec![0],
                ),
                true,
            ),
        ];
        for (name, facts, leaf, expected) in reference_rows {
            assert_eq!(
                run_check_with_facts(&leaf, &facts),
                expected,
                "sameObservation の参照付きの腕: {name}"
            );
        }

        // `fieldAtom` の葉は、欄の候補の全行を参照なしで受理する。候補の生成を
        // 読まずに空の列で照合する退行を、この入口で捕まえる。
        let constructors = vec![ConName::from_text("A"), ConName::from_text("B")];
        let left = Term::Add(Box::new(var(0)), Box::new(int(1)));
        let right = Term::Add(Box::new(var(1)), Box::new(int(2)));
        let sort = Sort::Data;
        let arguments = vec![left, right, text("B")];
        let field_rows = run_field_candidates(&sort, &constructors, &arguments).unwrap();
        assert_eq!(field_rows.len(), 2, "fieldAtom の候補の数");
        for candidate in field_rows {
            let accepted = leaf(
                candidate,
                BuiltinLemma::FieldAtom {
                    sort: sort.clone(),
                    constructors: constructors.clone(),
                },
                arguments.clone(),
                Vec::new(),
            );
            assert!(run_check(&accepted), "fieldAtom の候補が受理されない");
        }

        // `measured` の葉は、閉じた同じ観測の候補だけを受理する。候補を作らない
        // 開いた項の葉は、同じ述語でも受理されない。
        let measured_rows = run_measured_candidates(&int(3), &int(3)).unwrap();
        assert_eq!(measured_rows.len(), 7, "measured の候補の数");
        for candidate in measured_rows {
            let accepted = leaf(
                candidate.clone(),
                BuiltinLemma::Measured,
                vec![int(3), int(3)],
                Vec::new(),
            );
            assert!(run_check(&accepted), "measured の候補が受理されない");
            let open = leaf(
                candidate,
                BuiltinLemma::Measured,
                vec![var(0), var(0)],
                Vec::new(),
            );
            assert!(!run_check(&open), "開いた項の measured を受理した");
        }
    }

    #[test]
    fn candidates_stop_at_the_limit_before_building() {
        // 候補の生成は節を作る直前に計上する。上限が仕事の数に足りなければ、候補を
        // 返さずに StepsExhausted で止まる（仕事を終えてから数を引かない）。
        let arguments = vec![var(0), var(1)];
        let lemma = BuiltinLemma::CompareComplement;
        let (result, used) = run_candidates_with_limit(u64::MAX, &lemma, &arguments);
        assert!(result.is_ok());
        assert!(used > 0);
        let (short, _) = run_candidates_with_limit(used - 1, &lemma, &arguments);
        assert_eq!(short, Err(ProofStop::StepsExhausted));
        let (exact, _) = run_candidates_with_limit(used, &lemma, &arguments);
        assert!(exact.is_ok());
    }
    #[test]
    fn candidates_b08_to_b12_match_lean_registry() {
        // Lean の R/BuiltinLogicExamples.lean の `samples`・`registry` の観測の同値から浮動小数点の比較までの
        // 5 行（registry の長さは [16,30,1,6,12]）を比べる。行ごとに Lean の宣言
        // `samples` の葉と、`registry` が作る候補の並び（数と位置ごとの形）を照らす。
        // 比べる入口は proof::builtin::check_raw（Lean の PreparedLeaf.checkRaw の
        // raw の葉だけを見る段なので、証明書全体の Certificate.check は使わない）。
        let a = Term::Add(Box::new(var(0)), Box::new(int(1)));
        let b = Term::Add(Box::new(var(0)), Box::new(int(1)));
        let c = var(2);
        let rows = vec![
            (
                "sameObservation（samples の 8 行目）",
                BuiltinLemma::SameObservation,
                vec![a.clone(), b.clone()],
                expected_same_observation(&a, &b),
            ),
            (
                "scalarOrder（samples の 9 行目）",
                BuiltinLemma::ScalarOrder,
                vec![a.clone(), b.clone(), c.clone()],
                expected_scalar_order(&a, &b, &c),
            ),
            (
                "characterCodeRange（samples の 10 行目）",
                BuiltinLemma::CharacterCodeRange,
                vec![a.clone()],
                vec![expected_character_code_range(&a)],
            ),
            (
                "characterCompare（samples の 11 行目）",
                BuiltinLemma::CharacterCompare,
                vec![a.clone(), b.clone()],
                expected_character_compare(&a, &b),
            ),
            (
                "floatCompareClass（samples の 12 行目）",
                BuiltinLemma::FloatCompareClass,
                vec![a.clone(), b.clone()],
                expected_float_compare_class(&a, &b),
            ),
        ];
        // Lean の registry の観測の同値から浮動小数点の比較までの行の長さ。候補の数も Lean と同じにする。
        let lengths = [16, 30, 1, 6, 12];
        for (index, (row, lemma, arguments, expected)) in rows.into_iter().enumerate() {
            let actual = run_candidates(&lemma, &arguments).unwrap();
            assert_eq!(actual.len(), expected.len(), "{row}: 候補の数");
            assert_eq!(
                actual.len(),
                lengths[index],
                "{row}: Lean の registry の長さ"
            );
            for (position, (got, want)) in actual.iter().zip(expected.iter()).enumerate() {
                assert_eq!(got, want, "{row}: 候補 {position}");
            }
            // registry.flatten.all (PreparedLeaf.checkRaw []) = true。候補を一つずつ
            // 葉の述語にして、参照を空にすると受理される。
            for candidate in &actual {
                let accepted = leaf(
                    candidate.clone(),
                    lemma.clone(),
                    arguments.clone(),
                    Vec::new(),
                );
                assert!(run_check(&accepted), "{row}: 候補が受理されない");
            }
            // samples.all (fun (_, l) => !(checkRaw Φ {l with predicate := .falsity}))
            let rejected = leaf(Pred::False, lemma, arguments, Vec::new());
            assert!(!run_check(&rejected), "{row}: falsity を受理した");
        }

        // Lean の `if termEq a b`。構造が等しくない項では候補を作らない。
        let unequal = run_candidates(&BuiltinLemma::SameObservation, &[var(0), var(1)]).unwrap();
        assert!(
            unequal.is_empty(),
            "構造の違う sameObservation に候補を作った"
        );
    }

    #[test]
    fn data_observation_atom_matches_lean() {
        // Lean の `sorts` の 13 番目（0 起点で 12）が `.data` であり、
        // `observationAtom .data t = .constructorIs t ""` である
        // （設計書 01-12「Closed predicate evaluation and capture」）。
        // data の行が空の名前 `ConName::empty()` の原子で、Lean と同じ位置にあることを
        // 確かめる。名前を宣言された構成子に代える退行と、行を除く退行を捕まえる。
        let a = Term::Add(Box::new(var(0)), Box::new(int(1)));
        let b = Term::Add(Box::new(var(0)), Box::new(int(1)));
        let actual =
            run_candidates(&BuiltinLemma::SameObservation, &[a.clone(), b.clone()]).unwrap();
        assert_eq!(actual.len(), 16, "sameObservation の候補の数");

        // data の原子を含む候補は 0 起点の 12 番目だけである。
        let positions: Vec<usize> = actual
            .iter()
            .enumerate()
            .filter(|(_, candidate)| contains_constructor(candidate))
            .map(|(position, _)| position)
            .collect();
        assert_eq!(positions, vec![12], "data の行の位置");

        let expected = implies(
            Pred::ConstructorIs {
                value: a.clone(),
                constructor: ConName::empty(),
            },
            Pred::ConstructorIs {
                value: b.clone(),
                constructor: ConName::empty(),
            },
        );
        assert_eq!(
            actual.get(12),
            Some(&expected),
            "data の行が Lean と同じ原子でない"
        );

        // 両側の名前が空であること（宣言された構成子の名前に代えていないこと）。
        let mut names = Vec::new();
        if let Some(candidate) = actual.get(12) {
            collect_constructors(candidate, &mut names);
        }
        assert_eq!(names.len(), 2, "data の行の構成子の判定の数");
        assert!(
            names.iter().all(ConName::is_empty),
            "data の行の名前が空でない"
        );
    }

    // 関門: 候補の入口が一つであること。`schema::candidates` が `fieldAtom`・
    // `measured` についても `builtin::field` と同じ列を返す（Lean の
    // `BuiltinSchema.candidates` の `.fieldAtom`・`.measured` の腕）。
    #[test]
    fn candidates_include_field_atom_and_measured() {
        let a = int(1);
        let b = int(2);
        let rows = [
            (
                BuiltinLemma::FieldAtom {
                    sort: Sort::Character,
                    constructors: Vec::new(),
                },
                vec![a.clone(), b.clone(), character('a')],
            ),
            (
                BuiltinLemma::FieldAtom {
                    sort: Sort::String,
                    constructors: Vec::new(),
                },
                vec![a.clone(), b.clone(), character('a'), character('z')],
            ),
            (
                BuiltinLemma::FieldAtom {
                    sort: Sort::Float32,
                    constructors: Vec::new(),
                },
                vec![a.clone(), b.clone()],
            ),
            (
                BuiltinLemma::FieldAtom {
                    sort: Sort::Data,
                    constructors: vec![ConName::from_text("C")],
                },
                vec![a.clone(), b.clone(), text("C")],
            ),
            (
                BuiltinLemma::FieldAtom {
                    sort: Sort::Character,
                    constructors: Vec::new(),
                },
                vec![a.clone()],
            ),
            (BuiltinLemma::Measured, vec![int(3), int(3)]),
            (BuiltinLemma::Measured, vec![var(0), var(0)]),
        ];
        for (lemma, arguments) in rows {
            let actual = run_candidates(&lemma, &arguments).unwrap();
            let expected = match &lemma {
                BuiltinLemma::FieldAtom { sort, constructors } => {
                    run_field_candidates(sort, constructors, &arguments).unwrap()
                }
                BuiltinLemma::Measured => match arguments.as_slice() {
                    [left, right] => run_measured_candidates(left, right).unwrap(),
                    _ => Vec::new(),
                },
                // この表は fieldAtom と measured の行だけを持つ。
                BuiltinLemma::Closed
                | BuiltinLemma::LengthNonnegative
                | BuiltinLemma::MeasureNonnegative
                | BuiltinLemma::BooleanApart
                | BuiltinLemma::CompareComplement
                | BuiltinLemma::CharactersSubset
                | BuiltinLemma::ConstructorApart
                | BuiltinLemma::SameObservation
                | BuiltinLemma::ScalarOrder
                | BuiltinLemma::CharacterCodeRange
                | BuiltinLemma::CharacterCompare
                | BuiltinLemma::FloatCompareClass
                | BuiltinLemma::ListValueLength
                | BuiltinLemma::DataEqRefl
                | BuiltinLemma::DataEqChain
                | BuiltinLemma::DataEqClosed
                | BuiltinLemma::DataEqFieldCongr { .. }
                | BuiltinLemma::DataEqConstructedField { .. } => Vec::new(),
                BuiltinLemma::DivMod
                | BuiltinLemma::ListSliceLength
                | BuiltinLemma::ListAtSlice { .. }
                | BuiltinLemma::ListSliceWhole
                | BuiltinLemma::RegexUnsat { .. }
                | BuiltinLemma::RegexLength { .. }
                | BuiltinLemma::RegexChars { .. }
                | BuiltinLemma::CharactersBytes { .. }
                | BuiltinLemma::RegexPatternOfMatch => Vec::new(),
            };
            assert_eq!(actual, expected, "候補の入口が二つに分かれている");
        }
    }

    /// `dataEqChain` の受理と拒否。Lean の `BuiltinLogicExamples` と同じ表。
    #[test]
    fn data_eq_chain_accepts_and_rejects() {
        let data_eq = |left: u32, right: u32| {
            Pred::ObsEq(crate::types::refine::Sort::Data, var(left), var(right))
        };
        let chain = |predicate: Pred, arguments: Vec<Term>, references: Vec<u32>| {
            leaf(predicate, BuiltinLemma::DataEqChain, arguments, references)
        };
        // 受理: 順向き・逆向き・混ざった向き・長さ1。
        assert!(run_check_with_facts(
            &chain(data_eq(0, 2), vec![], vec![0, 1]),
            &[data_eq(0, 1), data_eq(1, 2)],
        ));
        assert!(run_check_with_facts(
            &chain(data_eq(0, 2), vec![], vec![0, 1]),
            &[data_eq(1, 0), data_eq(2, 1)],
        ));
        assert!(run_check_with_facts(
            &chain(data_eq(0, 2), vec![], vec![0, 1]),
            &[data_eq(0, 1), data_eq(2, 1)],
        ));
        assert!(run_check_with_facts(
            &chain(data_eq(0, 1), vec![], vec![0]),
            &[data_eq(1, 0)],
        ));
        // 拒否: 引数あり・参照なし・述語が dataEq でない・範囲外・原子でない事実・
        // 端点の不一致・終点の不一致。
        assert!(!run_check_with_facts(
            &chain(data_eq(0, 1), vec![var(0)], vec![0]),
            &[data_eq(0, 1)],
        ));
        assert!(!run_check_with_facts(
            &chain(data_eq(0, 0), vec![], vec![]),
            &[data_eq(0, 1)],
        ));
        assert!(!run_check_with_facts(
            &chain(Pred::True, vec![], vec![0]),
            &[data_eq(0, 1)],
        ));
        assert!(!run_check_with_facts(
            &chain(data_eq(0, 2), vec![], vec![5]),
            &[data_eq(0, 1), data_eq(1, 2)],
        ));
        assert!(!run_check_with_facts(
            &chain(data_eq(0, 1), vec![], vec![0]),
            &[not(data_eq(0, 1))],
        ));
        assert!(!run_check_with_facts(
            &chain(data_eq(0, 2), vec![], vec![0]),
            &[and(data_eq(0, 1), data_eq(1, 2))],
        ));
        assert!(!run_check_with_facts(
            &chain(data_eq(0, 2), vec![], vec![0]),
            &[data_eq(1, 2)],
        ));
        assert!(!run_check_with_facts(
            &chain(data_eq(0, 2), vec![], vec![0]),
            &[data_eq(0, 1)],
        ));
    }

    // 関門: 葉の検査が渡された段で数える。証明書の検査器が呼ぶとき
    // （`Phase::CheckCertificate`）の仕事が探索の段として記録されない。
    #[test]
    fn leaf_check_counts_in_the_given_phase() {
        let leaf = leaf(Pred::True, BuiltinLemma::Closed, Vec::new(), Vec::new());
        let mut fact = unused_fact::<ActionLog>;
        let (result, usage, log) = with_meter(u64::MAX, ActionLog::default(), |meter| {
            check_raw(&leaf, &mut fact, Phase::CheckCertificate, meter)
        });
        assert_eq!(result, Ok(true));
        assert!(usage.used > 0);
        for action in &log.actions {
            if let Action::Work { phase, .. } = action {
                assert_eq!(*phase, Phase::CheckCertificate);
            }
        }
    }

    /// Lean の `predicateIff` をテスト側で写したもの。
    fn expected_predicate_iff(left: Pred, right: Pred) -> Pred {
        or(and(left.clone(), right.clone()), and(not(left), not(right)))
    }

    /// Lean の `fieldRelation` のうち Float の二行をテスト側で写したもの。
    ///
    /// 最初の節は IEEE の等号か両辺の NaN、続く六節は類ごとの同値である。
    /// 類は Lean の `classes` の順に、右の入れ子で包む。
    fn expected_float_field_relation(width: &FloatWidth, left: &Term, right: &Term) -> Pred {
        let sort = expected_float_sort(width);
        let equality = compare(sort, Comparison::Eq, left.clone(), right.clone());
        let both_nan = and(
            expected_float_class_atom(width, &FloatClass::Nan, left),
            expected_float_class_atom(width, &FloatClass::Nan, right),
        );
        let first = or(equality, both_nan);
        let mut rest = Pred::True;
        for class in [
            FloatClass::Finite,
            FloatClass::Nan,
            FloatClass::PositiveInfinity,
            FloatClass::NegativeInfinity,
            FloatClass::PositiveZero,
            FloatClass::NegativeZero,
        ]
        .into_iter()
        .rev()
        {
            rest = and(
                expected_predicate_iff(
                    expected_float_class_atom(width, &class, left),
                    expected_float_class_atom(width, &class, right),
                ),
                rest,
            );
        }
        and(first, rest)
    }

    /// Lean の `fieldRelation` の data の腕をテスト側で写したもの。
    ///
    /// 構成子は渡された順に、右の入れ子で包み、最後に `dataEq` の連言を足す。
    fn expected_constructor_field_relation(
        constructors: &[ConName],
        left: &Term,
        right: &Term,
    ) -> Pred {
        let mut rest = Pred::True;
        for constructor in constructors.iter().rev() {
            rest = and(
                expected_predicate_iff(
                    constructor_is(left.clone(), constructor),
                    constructor_is(right.clone(), constructor),
                ),
                rest,
            );
        }
        and(
            rest,
            Pred::ObsEq(
                crate::types::refine::Sort::Data,
                left.clone(),
                right.clone(),
            ),
        )
    }

    /// Lean の `fieldRelation` のうち、`fieldCandidates` の比較の行が使う 7 sort を
    /// テスト側で写したもの。
    fn expected_scalar_field_relation(sort: &Sort, left: &Term, right: &Term) -> Pred {
        match sort {
            Sort::Character => and(
                compare(Sort::Character, Comparison::Eq, left.clone(), right.clone()),
                Pred::Eq(
                    measure_term(Measure::CharacterCode, left.clone()),
                    measure_term(Measure::CharacterCode, right.clone()),
                ),
            ),
            Sort::String => and(
                compare(Sort::String, Comparison::Eq, left.clone(), right.clone()),
                and(
                    Pred::Eq(
                        measure_term(Measure::StringBytes, left.clone()),
                        measure_term(Measure::StringBytes, right.clone()),
                    ),
                    Pred::Eq(
                        measure_term(Measure::StringCharacters, left.clone()),
                        measure_term(Measure::StringCharacters, right.clone()),
                    ),
                ),
            ),
            Sort::Float64 => expected_float_field_relation(&FloatWidth::Binary64, left, right),
            Sort::Float32 => expected_float_field_relation(&FloatWidth::Binary32, left, right),
            Sort::Decimal | Sort::Boolean | Sort::Unit => {
                compare(sort.clone(), Comparison::Eq, left.clone(), right.clone())
            }
            Sort::Integer
            | Sort::List
            | Sort::Bytes
            | Sort::Map
            | Sort::Set
            | Sort::Data
            | Sort::Target(_) => unreachable!("比較の行は scalar の sort だけを使う"),
        }
    }

    /// Lean の `fieldTransfer` の二節をテスト側で写したもの。
    fn expected_field_transfer(relation: &Pred, first: &Pred, second: &Pred) -> Vec<Pred> {
        vec![
            implies(and(relation.clone(), first.clone()), second.clone()),
            implies(and(relation.clone(), second.clone()), first.clone()),
        ]
    }

    /// 十分な上限で欄の関係を作る。
    fn run_field_relation(
        sort: &Sort,
        constructors: &[ConName],
        measure: Option<Measure>,
        left: &Term,
        right: &Term,
    ) -> Result<Pred, ProofStop> {
        with_meter(u64::MAX, NoRecord, |meter| {
            field::field_relation(sort, constructors, measure, left, right, SEARCH, meter)
        })
        .0
    }

    /// 指定した上限で欄の関係を作り、使用数も返す。
    fn run_field_relation_with_limit(
        limit: u64,
        sort: &Sort,
        constructors: &[ConName],
        measure: Option<Measure>,
        left: &Term,
        right: &Term,
    ) -> (Result<Pred, ProofStop>, u64) {
        let (result, usage, _) = with_meter(limit, NoRecord, |meter| {
            field::field_relation(sort, constructors, measure, left, right, SEARCH, meter)
        });
        (result, usage.used)
    }

    /// 十分な上限で欄の原子の候補を作る。
    fn run_field_candidates(
        sort: &Sort,
        constructors: &[ConName],
        arguments: &[Term],
    ) -> Result<Vec<Pred>, ProofStop> {
        with_meter(u64::MAX, NoRecord, |meter| {
            field::field_candidates(sort, constructors, arguments, SEARCH, meter)
        })
        .0
    }

    /// 十分な上限で measured の候補を作る。
    fn run_measured_candidates(left: &Term, right: &Term) -> Result<Vec<Pred>, ProofStop> {
        with_meter(u64::MAX, NoRecord, |meter| {
            field::measured_candidates(left, right, SEARCH, meter)
        })
        .0
    }

    #[test]
    fn field_relation_matches_lean_order() {
        // Lean の `R/FieldRelationSyntax.lean` の `fieldRelation` を 16 sort の行で
        // 比べる。行は `R/BuiltinSchema.lean` の `sorts` の順に並べる。連言は
        // Lean の `foldr` と同じ右の入れ子であり、String の二測度は bytes・
        // characters の順、data の構成子は渡された葉の順である。Float の七原子は
        // 最初の IEEE の等号か両辺の NaN、続く六類の同値である。
        let left = Term::Add(Box::new(var(0)), Box::new(int(1)));
        let right = Term::Add(Box::new(var(1)), Box::new(int(2)));
        let constructors = vec![ConName::from_text("A"), ConName::from_text("B")];
        let rows = vec![
            (
                "integer",
                Sort::Integer,
                Pred::Eq(left.clone(), right.clone()),
            ),
            (
                "character",
                Sort::Character,
                and(
                    compare(Sort::Character, Comparison::Eq, left.clone(), right.clone()),
                    Pred::Eq(
                        measure_term(Measure::CharacterCode, left.clone()),
                        measure_term(Measure::CharacterCode, right.clone()),
                    ),
                ),
            ),
            (
                "float64",
                Sort::Float64,
                expected_float_field_relation(&FloatWidth::Binary64, &left, &right),
            ),
            (
                "float32",
                Sort::Float32,
                expected_float_field_relation(&FloatWidth::Binary32, &left, &right),
            ),
            (
                "decimal",
                Sort::Decimal,
                compare(Sort::Decimal, Comparison::Eq, left.clone(), right.clone()),
            ),
            (
                "boolean",
                Sort::Boolean,
                compare(Sort::Boolean, Comparison::Eq, left.clone(), right.clone()),
            ),
            (
                "unit",
                Sort::Unit,
                compare(Sort::Unit, Comparison::Eq, left.clone(), right.clone()),
            ),
            (
                "string",
                Sort::String,
                and(
                    compare(Sort::String, Comparison::Eq, left.clone(), right.clone()),
                    and(
                        Pred::Eq(
                            measure_term(Measure::StringBytes, left.clone()),
                            measure_term(Measure::StringBytes, right.clone()),
                        ),
                        Pred::Eq(
                            measure_term(Measure::StringCharacters, left.clone()),
                            measure_term(Measure::StringCharacters, right.clone()),
                        ),
                    ),
                ),
            ),
            (
                "list",
                Sort::List,
                and(
                    Pred::Eq(
                        measure_term(Measure::ListLength, left.clone()),
                        measure_term(Measure::ListLength, right.clone()),
                    ),
                    Pred::ObsEq(Sort::List, left.clone(), right.clone()),
                ),
            ),
            (
                "bytes",
                Sort::Bytes,
                Pred::Eq(
                    measure_term(Measure::BytesLength, left.clone()),
                    measure_term(Measure::BytesLength, right.clone()),
                ),
            ),
            (
                "map",
                Sort::Map,
                Pred::Eq(
                    measure_term(Measure::MapSize, left.clone()),
                    measure_term(Measure::MapSize, right.clone()),
                ),
            ),
            (
                "set",
                Sort::Set,
                Pred::Eq(
                    measure_term(Measure::SetSize, left.clone()),
                    measure_term(Measure::SetSize, right.clone()),
                ),
            ),
            (
                "data",
                Sort::Data,
                expected_constructor_field_relation(&constructors, &left, &right),
            ),
            ("target path", Sort::Target(scope::Kind::Path), Pred::True),
            ("target host", Sort::Target(scope::Kind::Host), Pred::True),
            (
                "target endpoint",
                Sort::Target(scope::Kind::Endpoint),
                Pred::True,
            ),
        ];
        assert_eq!(rows.len(), 16, "16 sort の行");
        for (label, sort, expected) in rows {
            // 非 data の行にも構成子を渡し、Lean と同じく読まないことを確かめる。
            let actual = run_field_relation(&sort, &constructors, None, &left, &right).unwrap();
            assert_eq!(actual, expected, "{label}");
        }

        // measure があれば sort によらずその測度の等号だけを返す（Lean の `some m`）。
        for measure in [
            Measure::StringBytes,
            Measure::StringCharacters,
            Measure::ListLength,
            Measure::BytesLength,
            Measure::MapSize,
            Measure::SetSize,
            Measure::CharacterCode,
        ] {
            let expected = Pred::Eq(
                measure_term(measure.clone(), left.clone()),
                measure_term(measure.clone(), right.clone()),
            );
            let actual = run_field_relation(
                &Sort::String,
                &constructors,
                Some(measure.clone()),
                &left,
                &right,
            )
            .unwrap();
            assert_eq!(actual, expected, "measure {measure:?}");
        }
    }

    #[test]
    fn field_atom_float_and_data_are_accepted() {
        // Lean の `R/BuiltinSchema.lean` の `fieldCandidates` を比べる。受理される形は、
        // どの腕でも `fieldTransfer` の `implies (and R p) q` と
        // `implies (and R q) p` の二節である。float と data の行を主に、比較と
        // charactersIn の行も同じ移送の形なので表の行として確かめる。
        let left = Term::Add(Box::new(var(0)), Box::new(int(1)));
        let right = Term::Add(Box::new(var(1)), Box::new(int(2)));
        let third = Term::Add(Box::new(var(2)), Box::new(int(3)));

        // 比較の行。7 sort のそれぞれで、6 比較の左辺と右辺の二方向、計 24 候補。
        for sort in [
            Sort::Character,
            Sort::Decimal,
            Sort::Float64,
            Sort::Float32,
            Sort::Boolean,
            Sort::String,
            Sort::Unit,
        ] {
            let relation = expected_scalar_field_relation(&sort, &left, &right);
            let mut expected = Vec::new();
            for comparison in [
                Comparison::Eq,
                Comparison::Ne,
                Comparison::Lt,
                Comparison::Le,
                Comparison::Gt,
                Comparison::Ge,
            ] {
                let first = compare(
                    sort.clone(),
                    comparison.clone(),
                    left.clone(),
                    third.clone(),
                );
                let second = compare(
                    sort.clone(),
                    comparison.clone(),
                    right.clone(),
                    third.clone(),
                );
                expected.extend(expected_field_transfer(&relation, &first, &second));
                let first = compare(
                    sort.clone(),
                    comparison.clone(),
                    third.clone(),
                    left.clone(),
                );
                let second = compare(
                    sort.clone(),
                    comparison.clone(),
                    third.clone(),
                    right.clone(),
                );
                expected.extend(expected_field_transfer(&relation, &first, &second));
            }
            if sort == Sort::String {
                for (op, value) in [
                    (Comparison::Eq, true),
                    (Comparison::Eq, false),
                    (Comparison::Ne, true),
                ] {
                    let atom = |a: &Term, b: &Term| {
                        compare(
                            Sort::Boolean,
                            op.clone(),
                            regex_match_app(a.clone(), b.clone()),
                            Term::Boolean(value),
                        )
                    };
                    let first = atom(&left, &third);
                    let second = atom(&right, &third);
                    expected.extend(expected_field_transfer(&relation, &first, &second));
                    let first = atom(&third, &left);
                    let second = atom(&third, &right);
                    expected.extend(expected_field_transfer(&relation, &first, &second));
                }
            }
            let actual =
                run_field_candidates(&sort, &[], &[left.clone(), right.clone(), third.clone()])
                    .unwrap();
            assert_eq!(
                actual.len(),
                if sort == Sort::String { 36 } else { 24 },
                "比較の {sort:?} の候補の数"
            );
            assert_eq!(actual, expected, "比較の {sort:?} の欄の原子");
        }

        // charactersIn の行。string の sort のときだけ二節を作る。
        let sort = Sort::String;
        let relation = expected_scalar_field_relation(&sort, &left, &right);
        let first = characters_in(left.clone(), 'a', 'z');
        let second = characters_in(right.clone(), 'a', 'z');
        let expected = expected_field_transfer(&relation, &first, &second);
        let actual = run_field_candidates(
            &sort,
            &[],
            &[left.clone(), right.clone(), character('a'), character('z')],
        )
        .unwrap();
        assert_eq!(actual.len(), 2, "charactersIn の候補の数");
        assert_eq!(actual, expected, "charactersIn の欄の原子");

        for (width, sort) in [
            (FloatWidth::Binary32, Sort::Float32),
            (FloatWidth::Binary64, Sort::Float64),
        ] {
            let relation = expected_float_field_relation(&width, &left, &right);
            let mut expected = Vec::new();
            for class in [
                FloatClass::Finite,
                FloatClass::Nan,
                FloatClass::PositiveInfinity,
                FloatClass::NegativeInfinity,
                FloatClass::PositiveZero,
                FloatClass::NegativeZero,
            ] {
                let first = expected_float_class_atom(&width, &class, &left);
                let second = expected_float_class_atom(&width, &class, &right);
                expected.extend(expected_field_transfer(&relation, &first, &second));
            }
            let actual = run_field_candidates(&sort, &[], &[left.clone(), right.clone()]).unwrap();
            assert_eq!(actual.len(), 12, "float の候補の数");
            assert_eq!(actual, expected, "float の欄の原子");
        }

        // 字面の構成子の列。t は cs の二番目の名前である。
        let constructors = vec![ConName::from_text("A"), ConName::from_text("B")];
        let relation = expected_constructor_field_relation(&constructors, &left, &right);
        let first = constructor_is(left.clone(), &constructors[1]);
        let second = constructor_is(right.clone(), &constructors[1]);
        let expected = expected_field_transfer(&relation, &first, &second);
        let actual = run_field_candidates(
            &Sort::Data,
            &constructors,
            &[left.clone(), right.clone(), text("B")],
        )
        .unwrap();
        assert_eq!(actual.len(), 2, "data の候補の数");
        assert_eq!(actual, expected, "data の欄の原子");

        // 宣言された構成子の名前。`from_text` は正規の `#<n>` を宣言された名前にする。
        let constructors = vec![ConName::from_text("#5"), ConName::from_text("#7")];
        let relation = expected_constructor_field_relation(&constructors, &left, &right);
        let first = constructor_is(left.clone(), &constructors[1]);
        let second = constructor_is(right.clone(), &constructors[1]);
        let expected = expected_field_transfer(&relation, &first, &second);
        let actual = run_field_candidates(
            &Sort::Data,
            &constructors,
            &[left.clone(), right.clone(), text("#7")],
        )
        .unwrap();
        assert_eq!(actual, expected, "宣言された構成子の data の欄の原子");

        // cs に無い名前では候補を作らない（Lean の `c ∈ cs` の判定）。
        let actual =
            run_field_candidates(&Sort::Data, &constructors, &[left, right, text("C")]).unwrap();
        assert!(actual.is_empty(), "cs に無い名前の data に候補を作った");
    }

    #[test]
    fn measured_requires_same_closed_observation() {
        // Lean の `R/BuiltinSchema.lean` の `measuredCandidates` を比べる。
        // `sameClosedObservation` が真のときだけ、7 測度の等号を Lean の
        // `measures` の順に返す。開いた項・観測の失敗・観測の不一致は空である。
        let partial_map = Term::MapValue {
            keys: vec![None],
            values: vec![None],
        };
        let rows: Vec<(&str, Term, Term, bool)> = vec![
            ("同じ閉じた整数", int(3), int(3), true),
            ("違う閉じた整数", int(3), int(4), false),
            ("開いた項", var(0), var(0), false),
            ("種類の違う閉じた値", int(1), text("1"), false),
            (
                "同じ部分的な Map",
                partial_map.clone(),
                partial_map.clone(),
                true,
            ),
            (
                "違う部分的な Map",
                partial_map,
                Term::MapValue {
                    keys: vec![None, None],
                    values: vec![None, None],
                },
                false,
            ),
        ];
        for (label, left, right, same) in rows {
            let actual = run_measured_candidates(&left, &right).unwrap();
            if !same {
                assert!(actual.is_empty(), "{label}: 候補を作った");
                continue;
            }
            let expected: Vec<Pred> = [
                Measure::StringBytes,
                Measure::StringCharacters,
                Measure::ListLength,
                Measure::BytesLength,
                Measure::MapSize,
                Measure::SetSize,
                Measure::CharacterCode,
            ]
            .into_iter()
            .map(|measure| {
                Pred::Eq(
                    measure_term(measure.clone(), left.clone()),
                    measure_term(measure, right.clone()),
                )
            })
            .collect();
            assert_eq!(actual.len(), 7, "{label}: 候補の数");
            assert_eq!(actual, expected, "{label}");
        }
    }

    #[test]
    fn field_relation_stops_before_building() {
        // 長い構成子の列でも、述語の節を作る直前に計上する。上限が仕事の数に
        // 足りなければ、述語を作り終えずに StepsExhausted で止まる。上限ちょうどで
        // 通ることも確かめ、数え落としと数え過ぎを分ける。
        let constructors: Vec<ConName> = (0..4096)
            .map(|index| ConName::from_text(&format!("C{index}")))
            .collect();
        let left = var(0);
        let right = var(1);
        let (full, used) = run_field_relation_with_limit(
            u64::MAX,
            &Sort::Data,
            &constructors,
            None,
            &left,
            &right,
        );
        assert!(full.is_ok(), "十分な上限で欄の関係を作れない");
        assert!(used > 0, "欄の関係の仕事を数えていない");

        let (short, _) = run_field_relation_with_limit(
            used.checked_sub(1).unwrap(),
            &Sort::Data,
            &constructors,
            None,
            &left,
            &right,
        );
        assert_eq!(short, Err(ProofStop::StepsExhausted));

        let (exact, _) =
            run_field_relation_with_limit(used, &Sort::Data, &constructors, None, &left, &right);
        assert!(exact.is_ok(), "上限ちょうどで欄の関係を作れない");

        let (empty, _) =
            run_field_relation_with_limit(0, &Sort::Data, &constructors, None, &left, &right);
        assert_eq!(empty, Err(ProofStop::StepsExhausted));

        // 構成子の列が長いほど仕事が増える。列全体を一節として数える退行を捕まえる。
        let short_constructors: Vec<ConName> = constructors.iter().take(8).cloned().collect();
        let (_, short_used) = run_field_relation_with_limit(
            u64::MAX,
            &Sort::Data,
            &short_constructors,
            None,
            &left,
            &right,
        );
        assert!(
            used > short_used,
            "構成子の列の長さが仕事の数に反映されていない"
        );
    }

    /// `literalSlots`（Lean の BuiltinLogicExamples）。束縛の変数と観測の無い位置を含む。
    fn literal_slots() -> Vec<Option<Term>> {
        vec![Some(var(1)), None, Some(var(0))]
    }

    /// `literalLength n slots`。リストの値の長さが n である等号。
    fn literal_length(length: i128, slots: Vec<Option<Term>>) -> Pred {
        Pred::Eq(
            measure_term(Measure::ListLength, Term::ListValue(slots)),
            int(length),
        )
    }

    // 作成時の関門: 葉 `listValueLength` の候補と生の検査を、Lean の BuiltinLogicExamples の
    // 例と同じ表で守る。探索がこの葉を足し、検査器が受理する根拠である。長さの違い・引数の
    // 形・参照・向き・Set の値の葉を受理する退行を捕まえる。補題を足す前の試験には、この
    // 補題の行が無かった。
    #[test]
    fn list_value_length_follows_lean_examples() {
        let list = Term::ListValue(literal_slots());
        assert_eq!(
            run_candidates(&BuiltinLemma::ListValueLength, std::slice::from_ref(&list)).unwrap(),
            vec![literal_length(3, literal_slots())]
        );
        let accepted = [
            leaf(
                literal_length(3, literal_slots()),
                BuiltinLemma::ListValueLength,
                vec![list.clone()],
                vec![],
            ),
            leaf(
                literal_length(0, vec![]),
                BuiltinLemma::ListValueLength,
                vec![Term::ListValue(vec![])],
                vec![],
            ),
        ];
        for (position, row) in accepted.iter().enumerate() {
            assert!(run_check(row), "受理の {position} 行目を断った");
        }
        let set = Term::SetValue(vec![Some(int(1)), Some(int(1))]);
        let rejected = [
            // 長さの違い。
            leaf(
                literal_length(2, literal_slots()),
                BuiltinLemma::ListValueLength,
                vec![list.clone()],
                vec![],
            ),
            // 別のリストの引数。
            leaf(
                literal_length(3, literal_slots()),
                BuiltinLemma::ListValueLength,
                vec![Term::ListValue(vec![Some(var(0))])],
                vec![],
            ),
            // リストの値でない引数。
            leaf(
                Pred::Eq(measure_term(Measure::ListLength, var(0)), int(3)),
                BuiltinLemma::ListValueLength,
                vec![var(0)],
                vec![],
            ),
            // 余分な引数。
            leaf(
                literal_length(3, literal_slots()),
                BuiltinLemma::ListValueLength,
                vec![list.clone(), var(0)],
                vec![],
            ),
            // 向きを変えた等号。
            leaf(
                Pred::Eq(int(3), measure_term(Measure::ListLength, list.clone())),
                BuiltinLemma::ListValueLength,
                vec![list.clone()],
                vec![],
            ),
            // Set の値の大きさは重複を除くので対象にしない。
            leaf(
                Pred::Eq(measure_term(Measure::SetSize, set.clone()), int(2)),
                BuiltinLemma::ListValueLength,
                vec![set],
                vec![],
            ),
        ];
        for (position, row) in rejected.iter().enumerate() {
            assert!(!run_check(row), "拒否の {position} 行目を受理した");
        }
        // 参照列は空に限る（Lean の一般の腕）。
        let referenced = leaf(
            literal_length(3, literal_slots()),
            BuiltinLemma::ListValueLength,
            vec![list],
            vec![0],
        );
        assert!(!run_check_with_facts(&referenced, &[Pred::True]));
    }

    /// リストの記号の葉の候補と検査を、Lean の `BuiltinSchema` の形で守る。
    #[test]
    fn list_symbol_leaves_follow_lean_examples() {
        let stable = |term: Term| Term::Add(Box::new(term), Box::new(int(0)));
        let slice = |list: Term, start: Term, stop: Term| list_slice_app(list, start, stop);
        let at = |sort: &Sort, list: Term, index: Term| list_at_app(sort, list, index, None);
        let equal = |left: Term, right: Term| Pred::Eq(left, right);
        let lt = |left: Term, right: Term| Pred::Lt(left, right);
        let x = var(0);
        let a = var(1);
        let b = var(2);
        let i = var(3);

        // listSliceLength [x, a, b]
        let length_x = measure_term(Measure::ListLength, x.clone());
        let slice_length = measure_term(
            Measure::ListLength,
            slice(x.clone(), stable(a.clone()), stable(b.clone())),
        );
        let width = Term::Add(
            Box::new(b.clone()),
            Box::new(Term::Neg(Box::new(a.clone()))),
        );
        let list_slice_length_predicate = implies(
            and(
                le(int(0), a.clone()),
                and(le(a.clone(), b.clone()), le(b.clone(), length_x.clone())),
            ),
            equal(slice_length, width),
        );
        let arguments = vec![x.clone(), a.clone(), b.clone()];
        assert_eq!(
            run_candidates(&BuiltinLemma::ListSliceLength, &arguments).unwrap(),
            vec![list_slice_length_predicate.clone()]
        );
        let slice_length_leaf = leaf(
            list_slice_length_predicate.clone(),
            BuiltinLemma::ListSliceLength,
            arguments.clone(),
            vec![],
        );
        assert!(run_check(&slice_length_leaf));
        assert!(!run_check(&leaf(
            Pred::False,
            BuiltinLemma::ListSliceLength,
            arguments.clone(),
            vec![],
        )));
        assert!(!run_check(&leaf(
            list_slice_length_predicate,
            BuiltinLemma::ListSliceLength,
            arguments.clone(),
            vec![0],
        )));
        assert!(
            run_candidates(&BuiltinLemma::ListSliceLength, &[x.clone(), a.clone()])
                .unwrap()
                .is_empty()
        );

        // listAtSlice [x, a, b, i]（要素が整数）
        let sum = |left: Term, right: Term| Term::Add(Box::new(left), Box::new(right));
        let premise = and(
            le(int(0), a.clone()),
            and(
                le(a.clone(), b.clone()),
                and(
                    le(b.clone(), length_x.clone()),
                    and(
                        le(int(0), i.clone()),
                        lt(i.clone(), sum(b.clone(), Term::Neg(Box::new(a.clone())))),
                    ),
                ),
            ),
        );
        let inner = slice(x.clone(), stable(a.clone()), stable(b.clone()));
        let conclusion = equal(
            at(&Sort::Integer, inner, stable(i.clone())),
            at(&Sort::Integer, x.clone(), sum(a.clone(), i.clone())),
        );
        let list_at_slice_predicate = implies(premise, conclusion);
        let arguments_at = vec![x.clone(), a.clone(), b.clone(), i.clone()];
        let integer_lemma = BuiltinLemma::ListAtSlice {
            sort: Sort::Integer,
            constructors: Vec::new(),
            result_data: None,
        };
        assert_eq!(
            run_candidates(&integer_lemma, &arguments_at).unwrap(),
            vec![list_at_slice_predicate.clone()]
        );
        let list_at_slice_leaf = leaf(
            list_at_slice_predicate.clone(),
            integer_lemma.clone(),
            arguments_at.clone(),
            vec![],
        );
        assert!(run_check(&list_at_slice_leaf));
        assert!(!run_check(&leaf(
            Pred::False,
            integer_lemma,
            arguments_at.clone(),
            vec![],
        )));
        assert!(!run_check(&leaf(
            list_at_slice_predicate.clone(),
            BuiltinLemma::ListAtSlice {
                sort: Sort::Integer,
                constructors: Vec::new(),
                result_data: None,
            },
            arguments_at.clone(),
            vec![0],
        )));
        // 範囲の対象と、構成子の無い data には候補を作らない（FieldRelation.Valid）。
        for invalid in [
            BuiltinLemma::ListAtSlice {
                sort: Sort::Target(scope::Kind::Path),
                constructors: Vec::new(),
                result_data: None,
            },
            BuiltinLemma::ListAtSlice {
                sort: Sort::Data,
                constructors: Vec::new(),
                result_data: None,
            },
        ] {
            assert!(
                run_candidates(&invalid, &arguments_at).unwrap().is_empty(),
                "{invalid:?}"
            );
        }
        // data の要素は構成子の列があり、関係の整形式が成り立つときだけ候補を作る。
        let data_lemma = BuiltinLemma::ListAtSlice {
            sort: Sort::Data,
            constructors: vec![ConName::from_text("C")],
            result_data: None,
        };
        assert_eq!(run_candidates(&data_lemma, &arguments_at).unwrap().len(), 1);

        // listSliceWhole [x]
        let whole_predicate = Pred::ObsEq(
            Sort::List,
            slice(
                x.clone(),
                int(0),
                measure_term(Measure::ListLength, x.clone()),
            ),
            x.clone(),
        );
        assert_eq!(
            run_candidates(&BuiltinLemma::ListSliceWhole, std::slice::from_ref(&x)).unwrap(),
            vec![whole_predicate.clone()]
        );
        let whole_leaf = leaf(
            whole_predicate.clone(),
            BuiltinLemma::ListSliceWhole,
            vec![x.clone()],
            vec![],
        );
        assert!(run_check(&whole_leaf));
        assert!(!run_check(&leaf(
            Pred::False,
            BuiltinLemma::ListSliceWhole,
            vec![x],
            vec![],
        )));

        // dataEqClosed [mid, listSlice(root, lo, len(root) - hi)] の閉じた obsEq list 候補。
        let root = Term::ListValue(vec![Some(int(1)), Some(int(2)), Some(int(3))]);
        let mid = Term::ListValue(vec![Some(int(2)), Some(int(3))]);
        let slice_rhs = |root: &Term, lo: i128, hi: i128| {
            let stop = Term::Add(
                Box::new(measure_term(Measure::ListLength, root.clone())),
                Box::new(Term::Neg(Box::new(int(hi)))),
            );
            slice(root.clone(), int(lo), stop)
        };
        let rhs = slice_rhs(&root, 1, 0);
        let closed_list = Pred::ObsEq(Sort::List, mid.clone(), rhs.clone());
        let closed_data = Pred::ObsEq(Sort::Data, mid.clone(), rhs.clone());
        assert_eq!(
            run_candidates(&BuiltinLemma::DataEqClosed, &[mid.clone(), rhs.clone()]).unwrap(),
            vec![closed_data, closed_list.clone()]
        );
        let closed_leaf = leaf(
            closed_list,
            BuiltinLemma::DataEqClosed,
            vec![mid.clone(), rhs.clone()],
            vec![],
        );
        assert!(run_check(&closed_leaf));
        // 幅の一致しない左辺、負の区間、逆順の辺は `listSliceShapeData` の形にならない。
        // 閉じた清いリスト項どうしの観測が等しいときだけ、一般の `obsEq .list` の候補が
        // 付く（観測の異なる三つでは付かず、同じリストになる最後の一つでは付く）。
        for (left, right, observed_equal) in [
            (Term::ListValue(vec![Some(int(2))]), rhs.clone(), false),
            (mid.clone(), slice_rhs(&root, -1, 0), false),
            (mid.clone(), slice_rhs(&root, 2, 2), false),
            (rhs.clone(), mid, true),
        ] {
            assert!(!schema::list_slice_shape_data(&left, &right));
            let candidates = run_candidates(&BuiltinLemma::DataEqClosed, &[left, right]).unwrap();
            let has_obs_eq_list = candidates
                .iter()
                .any(|predicate| matches!(predicate, Pred::ObsEq(Sort::List, ..)));
            assert_eq!(has_obs_eq_list, observed_equal, "{candidates:#?}");
        }
    }
    fn regex_match_test_atom(text: Term, pattern: Term) -> Pred {
        compare(
            Sort::Boolean,
            Comparison::Eq,
            regex_match_app(text, pattern),
            boolean(true),
        )
    }

    fn regex_pattern_test_atom(pattern: Term) -> Pred {
        compare(
            Sort::Boolean,
            Comparison::Eq,
            regex_pattern_app(pattern),
            boolean(true),
        )
    }

    fn regex_unsat_witness(value: u32) -> Vec<RegexStateTree> {
        vec![
            RegexStateTree {
                pos: vec![RegexTree::CharClass(vec![(value, value)])],
                neg: vec![RegexTree::CharClass(vec![(value, value)])],
            },
            RegexStateTree {
                pos: vec![RegexTree::Epsilon],
                neg: vec![RegexTree::Epsilon],
            },
            RegexStateTree {
                pos: vec![RegexTree::Empty],
                neg: Vec::new(),
            },
        ]
    }

    #[test]
    fn regex_leaves_accept_and_reject_hand_built_leaves() {
        let text_var = var(0);
        let pattern_var = var(1);

        // 証人の葉。pos の「a」と neg の「[a]」は同じ文字の類なので同時には成り立たない。
        let unsat = BuiltinLemma::RegexUnsat {
            pos: vec!["a".to_string()],
            neg: vec!["[a]".to_string()],
            witness: regex_unsat_witness(u32::from('a')),
        };
        let unsat_candidates = run_candidates(&unsat, std::slice::from_ref(&text_var)).unwrap();
        let expected_unsat = implies(
            regex_match_test_atom(text_var.clone(), text("a")),
            regex_match_test_atom(text_var.clone(), text("[a]")),
        );
        assert_eq!(unsat_candidates, vec![expected_unsat.clone()]);
        let leaf_unsat = leaf(
            expected_unsat.clone(),
            unsat.clone(),
            vec![text_var.clone()],
            Vec::new(),
        );
        assert!(run_check(&leaf_unsat));
        let wrong_unsat = leaf(
            Pred::True,
            unsat.clone(),
            vec![text_var.clone()],
            Vec::new(),
        );
        assert!(!run_check(&wrong_unsat));
        assert!(!run_check(&leaf(
            expected_unsat.clone(),
            unsat.clone(),
            vec![text_var.clone(), pattern_var.clone()],
            Vec::new(),
        )));
        assert!(!run_check(&leaf(
            expected_unsat.clone(),
            unsat.clone(),
            vec![text_var.clone()],
            vec![0],
        )));

        // 壊した証人: 閉包の状態を抜く、始めの状態を抜く、区間の境をずらす、別パターンの証人。
        let valid_witness = regex_unsat_witness(u32::from('a'));
        let mut shifted = valid_witness.clone();
        shifted[0] = RegexStateTree {
            pos: vec![RegexTree::CharClass(vec![(97, 98)])],
            neg: vec![RegexTree::CharClass(vec![(97, 98)])],
        };
        for (name, witness) in [
            ("drop closure", valid_witness[..2].to_vec()),
            ("drop start", valid_witness[1..].to_vec()),
            ("shift boundary", shifted),
            ("other pattern", regex_unsat_witness(u32::from('b'))),
        ] {
            let corrupted = BuiltinLemma::RegexUnsat {
                pos: vec!["a".to_string()],
                neg: vec!["[a]".to_string()],
                witness,
            };
            assert_eq!(
                run_candidates(&corrupted, std::slice::from_ref(&text_var)).unwrap(),
                Vec::<Pred>::new(),
                "壊した証人 {name} の候補"
            );
            assert!(
                !run_check(&leaf(
                    expected_unsat.clone(),
                    corrupted,
                    vec![text_var.clone()],
                    Vec::new(),
                )),
                "壊した証人 {name} を受理した"
            );
        }

        // 長さの界。pattern "a" の長さは 1 だけである。
        let length = BuiltinLemma::RegexLength {
            pattern: "a".to_string(),
        };
        let length_candidates = run_candidates(&length, std::slice::from_ref(&text_var)).unwrap();
        let characters = measure_term(Measure::StringCharacters, text_var.clone());
        let expected_length = implies(
            regex_match_test_atom(text_var.clone(), text("a")),
            and(le(int(1), characters.clone()), le(characters, int(1))),
        );
        assert_eq!(length_candidates, vec![expected_length.clone()]);
        assert!(run_check(&leaf(
            expected_length.clone(),
            length.clone(),
            vec![text_var.clone()],
            Vec::new(),
        )));
        assert!(!run_check(&leaf(
            implies(
                regex_match_test_atom(text_var.clone(), text("a")),
                le(
                    measure_term(Measure::StringCharacters, text_var.clone()),
                    int(1)
                ),
            ),
            length.clone(),
            vec![text_var.clone()],
            Vec::new(),
        )));
        let invalid_length = BuiltinLemma::RegexLength {
            pattern: "[".to_string(),
        };
        assert!(!run_check(&leaf(
            expected_length.clone(),
            invalid_length,
            vec![text_var.clone()],
            Vec::new(),
        )));
        let open_length = BuiltinLemma::RegexLength {
            pattern: "a+".to_string(),
        };
        let open_candidates =
            run_candidates(&open_length, std::slice::from_ref(&text_var)).unwrap();
        let expected_open = implies(
            regex_match_test_atom(text_var.clone(), text("a+")),
            le(
                int(1),
                measure_term(Measure::StringCharacters, text_var.clone()),
            ),
        );
        assert_eq!(open_candidates, vec![expected_open.clone()]);

        // 文字の範囲。
        let chars = BuiltinLemma::RegexChars {
            pattern: "[a-z]".to_string(),
            lo: 'a',
            hi: 'z',
        };
        let chars_candidates = run_candidates(&chars, std::slice::from_ref(&text_var)).unwrap();
        let expected_chars = implies(
            regex_match_test_atom(text_var.clone(), text("[a-z]")),
            characters_in(text_var.clone(), 'a', 'z'),
        );
        assert_eq!(chars_candidates, vec![expected_chars.clone()]);
        assert!(run_check(&leaf(
            expected_chars.clone(),
            chars.clone(),
            vec![text_var.clone()],
            Vec::new(),
        )));
        let out_of_range = BuiltinLemma::RegexChars {
            pattern: "[a-z]".to_string(),
            lo: 'b',
            hi: 'c',
        };
        assert!(
            run_candidates(&out_of_range, std::slice::from_ref(&text_var))
                .unwrap()
                .is_empty()
        );

        // 文字の範囲から UTF-8 のバイト数の界。
        let bytes = BuiltinLemma::CharactersBytes {
            lo: 'é', hi: '€'
        };
        let bytes_candidates = run_candidates(&bytes, std::slice::from_ref(&text_var)).unwrap();
        let bytes_measure = measure_term(Measure::StringBytes, text_var.clone());
        let expected_bytes = implies(
            characters_in(text_var.clone(), 'é', '€'),
            and(
                le(
                    Term::Scale(
                        2,
                        Box::new(measure_term(Measure::StringCharacters, text_var.clone())),
                    ),
                    bytes_measure.clone(),
                ),
                le(
                    bytes_measure,
                    Term::Scale(
                        3,
                        Box::new(measure_term(Measure::StringCharacters, text_var.clone())),
                    ),
                ),
            ),
        );
        assert_eq!(bytes_candidates, vec![expected_bytes.clone()]);
        assert!(run_check(&leaf(
            expected_bytes.clone(),
            bytes.clone(),
            vec![text_var.clone()],
            Vec::new(),
        )));

        // 一致が真ならパターンは正しい。
        let pattern_of_match = BuiltinLemma::RegexPatternOfMatch;
        let pattern_candidates =
            run_candidates(&pattern_of_match, &[text_var.clone(), pattern_var.clone()]).unwrap();
        let expected_pattern = implies(
            regex_match_test_atom(text_var.clone(), pattern_var.clone()),
            regex_pattern_test_atom(pattern_var.clone()),
        );
        assert_eq!(pattern_candidates, vec![expected_pattern.clone()]);
        assert!(run_check(&leaf(
            expected_pattern,
            pattern_of_match,
            vec![text_var.clone(), pattern_var.clone()],
            Vec::new(),
        )));
        assert!(!run_check(&leaf(
            Pred::True,
            BuiltinLemma::RegexPatternOfMatch,
            vec![text_var.clone(), pattern_var],
            Vec::new(),
        )));

        // 値の引数を閉じる形。閉じた文字列の項を持つ候補を、同じ引数で通し、別の引数では断る。
        let closed_text = text("abc");
        let closed_cases = vec![
            (unsat.clone(), vec![closed_text.clone()]),
            (length.clone(), vec![closed_text.clone()]),
            (chars.clone(), vec![closed_text.clone()]),
            (bytes.clone(), vec![closed_text.clone()]),
            (
                BuiltinLemma::RegexPatternOfMatch,
                vec![closed_text.clone(), text("a")],
            ),
            (
                BuiltinLemma::FieldAtom {
                    sort: Sort::String,
                    constructors: Vec::new(),
                },
                vec![closed_text.clone(), closed_text.clone(), text("a")],
            ),
        ];
        for (lemma, arguments) in closed_cases {
            let candidates = run_candidates(&lemma, &arguments).unwrap();
            assert!(!candidates.is_empty());
            for predicate in candidates {
                assert!(run_check(&leaf(
                    predicate.clone(),
                    lemma.clone(),
                    arguments.clone(),
                    Vec::new(),
                )));
                assert!(!run_check(&leaf(
                    predicate,
                    lemma.clone(),
                    vec![text_var.clone()],
                    Vec::new(),
                )));
            }
        }
    }

    #[test]
    fn regex_field_transfers_accept_and_reject_hand_built_leaves() {
        let x = var(0);
        let y = var(1);
        let third = var(2);
        let relation = expected_scalar_field_relation(&Sort::String, &x, &y);
        let subject = regex_match_test_atom(x.clone(), third.clone());
        let other_subject = regex_match_test_atom(y.clone(), third.clone());
        let pattern = regex_match_test_atom(third.clone(), x.clone());
        let other_pattern = regex_match_test_atom(third.clone(), y.clone());
        let candidates =
            run_field_candidates(&Sort::String, &[], &[x.clone(), y.clone(), third.clone()])
                .unwrap();
        assert_eq!(candidates.len(), 36);
        let first_transfer = expected_field_transfer(&relation, &subject, &other_subject);
        let second_transfer = expected_field_transfer(&relation, &pattern, &other_pattern);
        assert!(candidates.contains(&first_transfer[0]));
        assert!(candidates.contains(&first_transfer[1]));
        assert!(candidates.contains(&second_transfer[0]));
        assert!(candidates.contains(&second_transfer[1]));
        let negative = |a: &Term, b: &Term, op: Comparison, value: bool| {
            compare(
                Sort::Boolean,
                op,
                regex_match_app(a.clone(), b.clone()),
                Term::Boolean(value),
            )
        };
        for (op, value) in [(Comparison::Eq, false), (Comparison::Ne, true)] {
            let first = negative(&x, &third, op.clone(), value);
            let second = negative(&y, &third, op.clone(), value);
            let transfer = expected_field_transfer(&relation, &first, &second);
            assert!(candidates.contains(&transfer[0]));
            assert!(candidates.contains(&transfer[1]));
            let first = negative(&third, &x, op.clone(), value);
            let second = negative(&third, &y, op, value);
            let transfer = expected_field_transfer(&relation, &first, &second);
            assert!(candidates.contains(&transfer[0]));
            assert!(candidates.contains(&transfer[1]));
        }

        let lemma = BuiltinLemma::FieldAtom {
            sort: Sort::String,
            constructors: Vec::new(),
        };
        // 対象の引数の側の移送。
        assert!(run_check(&leaf(
            first_transfer[0].clone(),
            lemma.clone(),
            vec![x.clone(), y.clone(), third.clone()],
            Vec::new(),
        )));
        // パターンの引数の側の移送。
        assert!(run_check(&leaf(
            second_transfer[0].clone(),
            lemma.clone(),
            vec![x.clone(), y.clone(), third.clone()],
            Vec::new(),
        )));
        // 逆向きでない移送と、別の引数の並びは一致しない。
        let mut reversed = first_transfer[0].clone();
        if let Pred::Or(_, right) = &mut reversed {
            **right = first_transfer[1].clone();
        }
        assert!(!run_check(&leaf(
            reversed,
            lemma.clone(),
            vec![x.clone(), y.clone(), third.clone()],
            Vec::new(),
        )));
        assert!(!run_check(&leaf(
            first_transfer[0].clone(),
            lemma.clone(),
            vec![x.clone(), third.clone(), y.clone()],
            Vec::new(),
        )));

        // 正しさの原子の移送は二引数で作る。
        let pattern_atom = regex_pattern_test_atom(x.clone());
        let other_pattern_atom = regex_pattern_test_atom(y.clone());
        let pattern_candidates =
            run_field_candidates(&Sort::String, &[], &[x.clone(), y.clone()]).unwrap();
        let mut expected_patterns =
            expected_field_transfer(&relation, &pattern_atom, &other_pattern_atom);
        for (op, value) in [(Comparison::Eq, false), (Comparison::Ne, true)] {
            let first = compare(
                Sort::Boolean,
                op.clone(),
                regex_pattern_app(x.clone()),
                Term::Boolean(value),
            );
            let second = compare(
                Sort::Boolean,
                op,
                regex_pattern_app(y.clone()),
                Term::Boolean(value),
            );
            expected_patterns.extend(expected_field_transfer(&relation, &first, &second));
        }
        assert_eq!(pattern_candidates, expected_patterns);
        assert!(run_check(&leaf(
            expected_patterns[0].clone(),
            lemma,
            vec![x, y],
            Vec::new(),
        )));
    }
}
