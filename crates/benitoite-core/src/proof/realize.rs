//! 反例の候補の組み立てと実現の確認（設計書 01-12「Surface checking and acceptance with refinements」）。
//!
//! 探索が開いた枝の整数の割当を、枝の線形の事実の鍵の項と値の組の候補にする。
//! 値は算術の段が返した整数の割当をそのまま使い、値の無い鍵を 0 で埋めない。
//! 候補は、鍵の全ての位置に値があり、割当が枝の線形の事実を全て満たすことを
//! 一つずつ確かめたときだけ返す。確かめの仕事は基本操作として計上する
//! （設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
//!
//! 実現の確認は、候補の鍵を元の型に属する具体値へ写し、写した値で前提を全て
//! 真・結論を偽に評価できたときだけ反例を返す。写せる鍵は、整数の変数、bytes の
//! 長さ、同じ文字列の文字数と byte 数（片方だけのときは同じ n で補い、`a` を n 個
//! 並べた ASCII の文字列にする）、空の列・対応・集合、文字の符号に限る。
//! 欄の射影、それ以外の形、鍵に現れず原子にだけ現れる変数は写さず、閉じた評価が
//! `None` を返した前提・結論も真・偽として扱わない。

use std::collections::BTreeMap;
use std::sync::Arc;

use super::certificate::Linear;
use super::closed::eval_pred_realized;
use super::coefficient::{Binary, binary};
use super::keys::KeyTable;
use super::outcome::{Candidate, Counterexample, UnrealizedReason};
use super::query::LogicQuery;
use super::regex::{
    meter_regex_state, pred_mentions_regex, regex_match_atom_signed, regex_pattern_atom_signed,
};
use super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::term::clone_term;
use crate::string_pattern::{RegexArena, parse, shortest_string_with};
use crate::types::refine::{Comparison, Measure, Pred, Sort, Term, TermVar};

/// 候補の組み立ての段。探索の葉で行うので、探索の段で数える。
const PHASE: Phase = Phase::Search;

/// 実現の確認の段。値の組み立てと閉じた評価をこの段で数える。
const REALIZE_PHASE: Phase = Phase::Realize;

/// 枝の整数の割当を、鍵の項と値の組の候補にする。
///
/// `model` は算術の段が返した整数の割当（鍵の番号と値）である。鍵の表の全ての
/// 位置に値があり、割当が `facts` の線形の事実を全て満たすときだけ `Some` を
/// 返す。値の無い位置を 0 で埋めない。満たさないときは `None` を返し、呼ぶ側は
/// 候補を作らずに「候補なし」の理由を結果へ残す。
///
/// 位置ごとの値の表の作成、割当の一組の読み出し、鍵の複製、確認の乗算と加算を
/// 一つずつ数える。値の表は、割当の順に依らずに位置で引ける形にする。
pub(crate) fn candidate_from_model<S: ActionSink>(
    keys: &KeyTable,
    facts: &[(u32, Linear)],
    model: &[(u32, i128)],
    reason: UnrealizedReason,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<Candidate>, ProofStop> {
    let width = keys.len();
    let Ok(width_usize) = usize::try_from(width) else {
        return Err(ProofStop::Malformed);
    };
    // 位置ごとの値。割当に無い位置は `None` のまま残す。
    let mut values: Vec<Option<i128>> = Vec::new();
    for _ in 0..width_usize {
        meter.work(PHASE, Operation::Element)?;
        values.push(None);
    }
    for (index, value) in model {
        // 割当の一組を読む仕事。
        meter.work(PHASE, Operation::Node)?;
        let Ok(position) = usize::try_from(*index) else {
            return Ok(None);
        };
        let Some(slot) = values.get_mut(position) else {
            // 鍵の表の範囲外の値は、枝の鍵を覆っていない。
            return Ok(None);
        };
        meter.work(PHASE, Operation::CompareWord)?;
        if slot.is_some() {
            // 同じ位置に二つの値を置く割当は受け付けない。
            return Ok(None);
        }
        *slot = Some(*value);
    }
    // 割当が枝の線形の事実を全て満たすことを確かめる。満たさなければ、鍵を
    // 複製せずに候補を作らない。
    if !model_satisfies(facts, &values, meter)? {
        return Ok(None);
    }
    let mut assigned: Vec<(Term, i128)> = Vec::new();
    for position in 0..width_usize {
        let Some(value) = values.get(position).copied().flatten() else {
            // 事実に出ない鍵でも、値の無い位置は 0 で埋めず、候補を作らない。
            return Ok(None);
        };
        let position = u32::try_from(position).map_err(|_| ProofStop::Malformed)?;
        let Some(term) = keys.get(position) else {
            return Err(ProofStop::Malformed);
        };
        // 鍵の項を一つ読み、候補のための複製を作る。
        meter.work(PHASE, Operation::Node)?;
        let term = clone_term(term, PHASE, meter)?;
        meter.work(PHASE, Operation::Element)?;
        assigned.push((term, value));
    }
    Ok(Some(Candidate {
        keys: assigned,
        reason,
    }))
}

/// 割当が枝の線形の事実を全て満たすかを、事実を一つずつ確かめる。
///
/// 係数は鍵の位置の順に並ぶ。零の係数は積を作らず、比較だけを数える。乗算と
/// 加算は固定幅の一操作として数え、保存幅を超えたら `CoefficientRepresentation`
/// で止める（整数の割当の確認と同じ扱い。満たすとも満たさないとも決めない）。
fn model_satisfies<S: ActionSink>(
    facts: &[(u32, Linear)],
    values: &[Option<i128>],
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    for (_, linear) in facts {
        // 事実を一つ読む仕事。
        meter.work(PHASE, Operation::Node)?;
        let mut total: i128 = 0;
        let mut index: usize = 0;
        while index < linear.coefficients.len() {
            let Some(coefficient) = linear.coefficients.get(index) else {
                return Err(ProofStop::Malformed);
            };
            meter.work(PHASE, Operation::CompareWord)?;
            if *coefficient != 0 {
                let Some(value) = values.get(index).copied().flatten() else {
                    // 値の無い鍵を参照する事実がある割当は、事実を満たすか決められない。
                    return Ok(false);
                };
                let product = match binary(Binary::Mul, *coefficient, value, PHASE, meter)? {
                    Ok(product) => product,
                    // 保存幅の外では割当が事実を満たすかを決められない。候補を
                    // 作らず、算術の段と同じ理由で止める（設計書 01-12「Refinement coefficients
                    // and primitive-operation accounting」）。
                    Err(_) => return Err(ProofStop::CoefficientRepresentation),
                };
                total = match binary(Binary::Add, total, product, PHASE, meter)? {
                    Ok(total) => total,
                    Err(_) => return Err(ProofStop::CoefficientRepresentation),
                };
            }
            index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
        }
        // 上端との比較を一つ数える。
        meter.work(PHASE, Operation::CompareWord)?;
        if total > linear.bound {
            return Ok(false);
        }
    }
    Ok(true)
}

/// 候補の鍵から作る、元の型に属する具体値の種類。
enum Realized {
    /// 整数の変数の値。
    Integer(i128),
    /// bytes の長さ。各 byte は 0 にする。
    Bytes(i128),
    /// 同じ文字列の変数の文字数と byte 数。片方だけのときは、写しの段で同じ n を
    /// もう片方に補い、`a` を n 個並べた ASCII の文字列を作る。
    StringLengths {
        characters: Option<i128>,
        bytes: Option<i128>,
    },
    /// 列の長さ。0 のときだけ空の列にする。
    List(i128),
    /// 対応の大きさ。0 のときだけ空の対応にする。
    Map(i128),
    /// 集合の大きさ。0 のときだけ空の集合にする。
    Set(i128),
    /// 文字の符号位置。
    Character(i128),
    /// 最短の反例文字列。
    String(String),
}

impl Realized {
    /// 同じ変数の値を二つ受け取り、一致すれば `None`、一致しなければ理由を返す。
    ///
    /// 文字列の二つの長さは片方が欠けていても、後の鍵が補えばよい。整数・bytes・
    /// 列・対応・集合・文字の同じ変数に違う値が来た候補は、一つの値へ写せないので
    /// 実現しない。
    fn absorb(&mut self, incoming: Self) -> Option<UnrealizedReason> {
        match (self, incoming) {
            (
                Realized::StringLengths { characters, bytes },
                Realized::StringLengths {
                    characters: next_characters,
                    bytes: next_bytes,
                },
            ) => {
                if !merge_length(characters, next_characters) || !merge_length(bytes, next_bytes) {
                    return Some(UnrealizedReason::StringLengthsInconsistent);
                }
                None
            }
            (Realized::Integer(existing), Realized::Integer(next)) => conflict(*existing != next),
            (Realized::Bytes(existing), Realized::Bytes(next)) => conflict(*existing != next),
            (Realized::List(existing), Realized::List(next)) => conflict(*existing != next),
            (Realized::Map(existing), Realized::Map(next)) => conflict(*existing != next),
            (Realized::Set(existing), Realized::Set(next)) => conflict(*existing != next),
            (Realized::Character(existing), Realized::Character(next)) => {
                conflict(*existing != next)
            }
            (Realized::String(existing), Realized::String(next)) => conflict(*existing != next),
            // 同じ変数を二つの形（整数の変数と長さなど）で写すことはできない。
            _ => Some(UnrealizedReason::UnsupportedKey),
        }
    }
}

/// 一致しなければ実現しない理由を返す。
fn conflict(different: bool) -> Option<UnrealizedReason> {
    if different {
        Some(UnrealizedReason::UnsupportedKey)
    } else {
        None
    }
}

/// 文字列の長さの片方を、既にある値へ合わせる。食い違えば偽。
fn merge_length(existing: &mut Option<i128>, next: Option<i128>) -> bool {
    match next {
        None => true,
        Some(value) => match existing {
            Some(current) => *current == value,
            None => {
                *existing = Some(value);
                true
            }
        },
    }
}

/// 実現できなかった候補に、理由を付けて返す。
fn with_reason(mut candidate: Candidate, reason: UnrealizedReason) -> Candidate {
    candidate.reason = reason;
    candidate
}

/// 鍵の形が引く measure の入力の sort。
fn measure_sort(measure: &Measure) -> Sort {
    match measure {
        Measure::StringBytes | Measure::StringCharacters => Sort::String,
        Measure::ListLength => Sort::List,
        Measure::BytesLength => Sort::Bytes,
        Measure::MapSize => Sort::Map,
        Measure::SetSize => Sort::Set,
        Measure::CharacterCode => Sort::Character,
    }
}

/// 候補を元の値へ写し、閉じた評価で前提が全て真・結論が偽なら反例、他は候補不足。
///
/// 写せる鍵は、整数の sort の変数、bytes の長さ、同じ文字列の変数の文字数と
/// byte 数（片方だけのときは同じ n で補い、`a` を n 個並べた ASCII の文字列に
/// する）、空の列・対応・集合の大きさ、文字の符号位置に限る。欄の射影、他の形、
/// 鍵に現れず原子にだけ現れる変数は写さない。前提か結論の評価が `None` のときも、
/// 真・偽に読み替えずに候補不足とする。評価の仕事は
/// `closed::eval_pred_with` が同じ計上器へ数える。
pub fn realize<S: ActionSink>(
    query: &LogicQuery,
    candidate: Candidate,
    meter: &mut StepMeter<'_, S>,
) -> Result<Result<Counterexample, Candidate>, ProofStop> {
    let mut realized: BTreeMap<TermVar, Realized> = BTreeMap::new();
    for (term, value) in &candidate.keys {
        meter.work(REALIZE_PHASE, Operation::Node)?;
        if let Some(reason) = realize_key(term, *value, &query.sorts, &mut realized, meter)? {
            return Ok(Err(with_reason(candidate, reason)));
        }
    }
    if query.premises.iter().any(pred_mentions_regex) || pred_mentions_regex(&query.goal) {
        match collect_regex_assignments(query, meter)? {
            Ok(values) => {
                for (variable, text) in values {
                    if let Some(existing) = realized.get(&variable) {
                        match existing {
                            Realized::String(existing_text) if existing_text == &text => {}
                            Realized::String(_)
                            | Realized::Integer(_)
                            | Realized::Bytes(_)
                            | Realized::List(_)
                            | Realized::Map(_)
                            | Realized::Set(_)
                            | Realized::Character(_) => {
                                return Ok(Err(with_reason(
                                    candidate,
                                    UnrealizedReason::UnsupportedKey,
                                )));
                            }
                            Realized::StringLengths { .. } => {
                                realized.insert(variable, Realized::String(text));
                            }
                        }
                    } else {
                        realized.insert(variable, Realized::String(text));
                    }
                }
            }
            Err(reason) => return Ok(Err(with_reason(candidate, reason))),
        }
    }
    // 鍵に現れない変数は、原子の中にだけ現れる。その値を問い合わせから作れない。
    if !variables_are_realized(query, &realized, meter)? {
        return Ok(Err(with_reason(
            candidate,
            UnrealizedReason::UnconstrainedAtom,
        )));
    }
    let mut assignment: Vec<(TermVar, Term)> = Vec::new();
    for (variable, value) in realized {
        meter.work(REALIZE_PHASE, Operation::Node)?;
        let built = match build_value(value, meter)? {
            Ok(built) => built,
            Err(reason) => return Ok(Err(with_reason(candidate, reason))),
        };
        meter.work(REALIZE_PHASE, Operation::Element)?;
        assignment.push((variable, built));
    }
    for premise in &query.premises {
        meter.work(REALIZE_PHASE, Operation::Node)?;
        if eval_pred_realized(premise, &assignment, REALIZE_PHASE, meter)? != Some(true) {
            return Ok(Err(with_reason(
                candidate,
                UnrealizedReason::PremiseNotTrue,
            )));
        }
    }
    if eval_pred_realized(&query.goal, &assignment, REALIZE_PHASE, meter)? != Some(false) {
        return Ok(Err(with_reason(candidate, UnrealizedReason::GoalNotFalse)));
    }
    Ok(Ok(Counterexample { assignment }))
}

/// 問い合わせの前提を真、結論を偽にするための正規表現の制約を集める。
///
/// 対象とパターンが変数でない閉じた文字列のときだけ制約にし、それ以外の形や
/// 変数パターンは実現しない理由として断る（誤った反例を作らない）。
fn collect_regex_assignments<S: ActionSink>(
    query: &LogicQuery,
    meter: &mut StepMeter<'_, S>,
) -> Result<Result<BTreeMap<TermVar, String>, UnrealizedReason>, ProofStop> {
    let mut constraints: BTreeMap<TermVar, Vec<(String, bool)>> = BTreeMap::new();
    for premise in &query.premises {
        if let Err(reason) = collect_regex_pred(premise, true, &mut constraints, meter)? {
            return Ok(Err(reason));
        }
    }
    if let Err(reason) = collect_regex_pred(&query.goal, false, &mut constraints, meter)? {
        return Ok(Err(reason));
    }
    let mut equalities: Vec<(TermVar, TermVar)> = Vec::new();
    let mut literal_equalities: Vec<(TermVar, String)> = Vec::new();
    for premise in &query.premises {
        collect_string_equalities(premise, &mut equalities, &mut literal_equalities, meter)?;
    }
    let mut parent: BTreeMap<TermVar, TermVar> = BTreeMap::new();
    for variable in constraints.keys() {
        parent
            .entry(variable.clone())
            .or_insert_with(|| variable.clone());
    }
    for (left, right) in &equalities {
        parent.entry(left.clone()).or_insert_with(|| left.clone());
        parent.entry(right.clone()).or_insert_with(|| right.clone());
    }
    for (variable, _) in &literal_equalities {
        parent
            .entry(variable.clone())
            .or_insert_with(|| variable.clone());
    }
    for (left, right) in &equalities {
        union_variables(&mut parent, left, right);
    }
    let variables: Vec<TermVar> = parent.keys().cloned().collect();
    let mut groups: BTreeMap<TermVar, Vec<TermVar>> = BTreeMap::new();
    for variable in variables {
        let root = variable_root(&mut parent, &variable);
        groups.entry(root).or_default().push(variable);
    }
    let mut group_literals: BTreeMap<TermVar, String> = BTreeMap::new();
    for (variable, literal) in literal_equalities {
        let root = variable_root(&mut parent, &variable);
        if let Some(existing) = group_literals.get(&root) {
            if existing != &literal {
                return Ok(Err(UnrealizedReason::UnsupportedKey));
            }
        } else {
            group_literals.insert(root, literal);
        }
    }
    let mut values = BTreeMap::new();
    for (root, members) in groups {
        meter.work(REALIZE_PHASE, Operation::Node)?;
        for variable in &members {
            if query.sorts.get(variable) != Some(Sort::String) {
                return Ok(Err(UnrealizedReason::UnsupportedKey));
            }
        }
        let value = if let Some(literal) = group_literals.get(&root) {
            literal.clone()
        } else {
            let mut items = Vec::new();
            for variable in &members {
                if let Some(entry) = constraints.get(variable) {
                    items.extend(entry.iter().cloned());
                }
            }
            if items.is_empty() {
                String::new()
            } else {
                let mut arena = RegexArena::new();
                let mut pos = Vec::new();
                let mut neg = Vec::new();
                for (pattern, must_match) in items {
                    meter.work(REALIZE_PHASE, Operation::CompareWord)?;
                    match parse(&mut arena, &pattern) {
                        Ok(id) => {
                            if must_match {
                                pos.push(id);
                            } else {
                                neg.push(id);
                            }
                        }
                        Err(_) => {
                            if must_match {
                                return Ok(Err(UnrealizedReason::UnsupportedKey));
                            }
                        }
                    }
                }
                let Some(text) = shortest_string_with(
                    &mut arena,
                    &pos,
                    &neg,
                    4096,
                    |arena_for_state, state| {
                        meter_regex_state(REALIZE_PHASE, arena_for_state, state, meter)
                    },
                )?
                else {
                    return Ok(Err(UnrealizedReason::UnsupportedKey));
                };
                text
            }
        };
        for variable in members {
            values.insert(variable, value.clone());
        }
    }
    Ok(Ok(values))
}

/// 等号で結ばれた文字列の変数の組の根を返し、経路を根へ縮める。
fn variable_root(parent: &mut BTreeMap<TermVar, TermVar>, variable: &TermVar) -> TermVar {
    let mut root = variable.clone();
    while let Some(next) = parent.get(&root).cloned() {
        if next == root {
            break;
        }
        root = next;
    }
    let mut current = variable.clone();
    while let Some(next) = parent.get(&current).cloned() {
        if next == root {
            break;
        }
        parent.insert(current.clone(), root.clone());
        current = next;
    }
    root
}

/// 二つの文字列の変数を同じ組へまとめる。
fn union_variables(parent: &mut BTreeMap<TermVar, TermVar>, left: &TermVar, right: &TermVar) {
    let left_root = variable_root(parent, left);
    let right_root = variable_root(parent, right);
    if left_root != right_root {
        parent.insert(right_root, left_root);
    }
}

/// 前提の中の文字列の等号を、変数どうしと変数とリテラルの組に分けて集める。
fn collect_string_equalities<S: ActionSink>(
    pred: &Pred,
    equalities: &mut Vec<(TermVar, TermVar)>,
    literal_equalities: &mut Vec<(TermVar, String)>,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    meter.work(REALIZE_PHASE, Operation::Node)?;
    match pred {
        Pred::And(left, right) => {
            collect_string_equalities(left, equalities, literal_equalities, meter)?;
            collect_string_equalities(right, equalities, literal_equalities, meter)
        }
        Pred::Compare {
            sort: Sort::String,
            op: Comparison::Eq,
            left,
            right,
        } => {
            match (left, right) {
                (Term::Var(left), Term::Var(right)) => {
                    equalities.push((left.clone(), right.clone()));
                }
                (Term::Var(variable), Term::String(text))
                | (Term::String(text), Term::Var(variable)) => {
                    literal_equalities.push((variable.clone(), text.to_string()));
                }
                _ => {}
            }
            Ok(())
        }
        Pred::Compare { .. } => Ok(()),
        Pred::True
        | Pred::False
        | Pred::Eq(..)
        | Pred::Le(..)
        | Pred::Lt(..)
        | Pred::FloatClass { .. }
        | Pred::DecimalRepresented(_)
        | Pred::CharactersIn { .. }
        | Pred::Member { .. }
        | Pred::ConstructorIs { .. }
        | Pred::ObsEq(..)
        | Pred::Or(..)
        | Pred::Not(_) => Ok(()),
    }
}

fn collect_regex_pred<S: ActionSink>(
    pred: &Pred,
    desired: bool,
    constraints: &mut BTreeMap<TermVar, Vec<(String, bool)>>,
    meter: &mut StepMeter<'_, S>,
) -> Result<Result<(), UnrealizedReason>, ProofStop> {
    if !pred_mentions_regex(pred) {
        return Ok(Ok(()));
    }
    meter.work(REALIZE_PHASE, Operation::Node)?;
    match pred {
        Pred::Not(inner) => collect_regex_pred(inner, !desired, constraints, meter),
        Pred::And(left, right) if desired => {
            if let Err(reason) = collect_regex_pred(left, true, constraints, meter)? {
                return Ok(Err(reason));
            }
            collect_regex_pred(right, true, constraints, meter)
        }
        Pred::Or(left, right) if !desired => {
            if let Err(reason) = collect_regex_pred(left, false, constraints, meter)? {
                return Ok(Err(reason));
            }
            collect_regex_pred(right, false, constraints, meter)
        }
        Pred::And(..) | Pred::Or(..) => Ok(Err(UnrealizedReason::UnsupportedKey)),
        Pred::Compare { .. } => {
            if let Some((text, pattern, internal)) = regex_match_atom_signed(pred) {
                let Term::Var(variable) = text else {
                    return Ok(if matches!(text, Term::String(_)) {
                        Ok(())
                    } else {
                        Err(UnrealizedReason::UnsupportedKey)
                    });
                };
                let Term::String(pattern) = pattern else {
                    return Ok(Err(UnrealizedReason::UnsupportedKey));
                };
                let must_match = if desired { internal } else { !internal };
                constraints
                    .entry(variable.clone())
                    .or_default()
                    .push((pattern.to_string(), must_match));
                Ok(Ok(()))
            } else if let Some((pattern, _internal)) = regex_pattern_atom_signed(pred) {
                Ok(if matches!(pattern, Term::String(_)) {
                    Ok(())
                } else {
                    Err(UnrealizedReason::UnsupportedKey)
                })
            } else {
                Ok(Ok(()))
            }
        }
        Pred::True
        | Pred::False
        | Pred::Eq(..)
        | Pred::Le(..)
        | Pred::Lt(..)
        | Pred::FloatClass { .. }
        | Pred::DecimalRepresented(_)
        | Pred::CharactersIn { .. }
        | Pred::Member { .. }
        | Pred::ConstructorIs { .. }
        | Pred::ObsEq(..) => Ok(Ok(())),
    }
}

/// 鍵の一組を、変数と具体値の種類へ写す。写せなければ理由を返す。
fn realize_key<S: ActionSink>(
    term: &Term,
    value: i128,
    sorts: &super::query::VarSorts,
    realized: &mut BTreeMap<TermVar, Realized>,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<UnrealizedReason>, ProofStop> {
    match term {
        Term::Var(variable) => {
            meter.work(REALIZE_PHASE, Operation::CompareWord)?;
            if !matches!(sorts.get(variable), Some(Sort::Integer)) {
                return Ok(Some(UnrealizedReason::UnsupportedKey));
            }
            remember(realized, variable, Realized::Integer(value), meter)
        }
        Term::Measure(measure, argument) => {
            meter.work(REALIZE_PHASE, Operation::Node)?;
            let Term::Var(variable) = argument.as_ref() else {
                return Ok(Some(UnrealizedReason::UnsupportedKey));
            };
            meter.work(REALIZE_PHASE, Operation::CompareWord)?;
            if sorts.get(variable) != Some(measure_sort(measure)) {
                return Ok(Some(UnrealizedReason::UnsupportedKey));
            }
            let value = match measure {
                Measure::BytesLength => {
                    if value < 0 {
                        return Ok(Some(UnrealizedReason::NegativeMeasure));
                    }
                    Realized::Bytes(value)
                }
                Measure::StringCharacters => Realized::StringLengths {
                    characters: Some(value),
                    bytes: None,
                },
                Measure::StringBytes => Realized::StringLengths {
                    characters: None,
                    bytes: Some(value),
                },
                Measure::ListLength => {
                    if value != 0 {
                        return Ok(Some(UnrealizedReason::NonEmptyCollection));
                    }
                    Realized::List(value)
                }
                Measure::MapSize => {
                    if value != 0 {
                        return Ok(Some(UnrealizedReason::NonEmptyCollection));
                    }
                    Realized::Map(value)
                }
                Measure::SetSize => {
                    if value != 0 {
                        return Ok(Some(UnrealizedReason::NonEmptyCollection));
                    }
                    Realized::Set(value)
                }
                Measure::CharacterCode => {
                    if u32::try_from(value).ok().and_then(char::from_u32).is_none() {
                        return Ok(Some(UnrealizedReason::InvalidCharacterCode));
                    }
                    Realized::Character(value)
                }
            };
            remember(realized, variable, value, meter)
        }
        // 欄の射影と、それ以外の形は元の値へ写さない。
        Term::Integer(_)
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
        | Term::Field(..)
        | Term::Add(..)
        | Term::Neg(_)
        | Term::Scale(..)
        | Term::App { .. } => Ok(Some(UnrealizedReason::UnsupportedKey)),
    }
}

/// 同じ変数の値が既にあれば合わせ、無ければ入れる。
fn remember<S: ActionSink>(
    realized: &mut BTreeMap<TermVar, Realized>,
    variable: &TermVar,
    value: Realized,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<UnrealizedReason>, ProofStop> {
    meter.work(REALIZE_PHASE, Operation::CompareWord)?;
    match realized.get_mut(variable) {
        Some(existing) => Ok(existing.absorb(value)),
        None => {
            meter.work(REALIZE_PHASE, Operation::Element)?;
            realized.insert(variable.clone(), value);
            Ok(None)
        }
    }
}

/// 長さが `u64`・`usize` に収まらない候補を、残りの予算を数え切ってから断る。
///
/// 変換の失敗をそのまま `StepsExhausted` として返すと、計上器が尽きていないのに
/// 停止したことになり、上限を上げても結果が変わらない。長さの分の仕事は上限より
/// 大きいので、収まる分を数えてから止まる（設計書 01-12「Refinement coefficients and primitive-operation
/// accounting」）。
fn exhaust_budget<S: ActionSink>(meter: &mut StepMeter<'_, S>) -> ProofStop {
    // `work_many` は収まる分を数えてから `StepsExhausted` を返す。数えた後は
    // 上限に達しているので、停止として返す。
    match meter.work_many(REALIZE_PHASE, Operation::Element, u64::MAX) {
        Ok(()) | Err(_) => ProofStop::StepsExhausted,
    }
}

/// 実現した種類から、元の型に属する具体の項を作る。
///
/// 作れない値（負の bytes の長さ、空でない列、UTF-8 の範囲外の文字列など）は
/// 実現しない理由を内側の `Err` で返す。長さに比例する生成と写しは、その要素を
/// 一つずつ数えてから行う。
fn build_value<S: ActionSink>(
    value: Realized,
    meter: &mut StepMeter<'_, S>,
) -> Result<Result<Term, UnrealizedReason>, ProofStop> {
    let built = match value {
        Realized::Integer(value) => {
            meter.work(REALIZE_PHASE, Operation::Element)?;
            Term::Integer(value)
        }
        Realized::Bytes(length) => {
            if length < 0 {
                // 鍵の読みの時点で断るが、写しの側でも負の長さを 0 に直さない。
                return Ok(Err(UnrealizedReason::NegativeMeasure));
            }
            let Ok(count) = u64::try_from(length) else {
                return Err(exhaust_budget(meter));
            };
            // 各 byte の生成と、不変のバイト列への写しを別に数える。
            meter.work_many(REALIZE_PHASE, Operation::Element, count)?;
            let Ok(length_usize) = usize::try_from(count) else {
                return Err(exhaust_budget(meter));
            };
            let bytes = vec![0_u8; length_usize];
            if bytes.len() != length_usize {
                return Err(ProofStop::Malformed);
            }
            meter.work_many(REALIZE_PHASE, Operation::ReadByte, count)?;
            Term::BytesValue(Arc::from(bytes))
        }
        Realized::StringLengths { characters, bytes } => {
            // 片方だけが候補にあるときは、同じ n でもう片方を補う。`a` を n 個
            // 並べた ASCII の文字列は文字数・byte 数ともに n であり、元の型に
            // 属する具体値になる。補った値も、この後の閉じた評価で前提と結論を
            // 確かめ直す（設計書 01-12「Surface checking and acceptance with refinements」）。
            let (characters, bytes) = match (characters, bytes) {
                (Some(n), None) | (None, Some(n)) => (n, n),
                (Some(characters), Some(bytes)) => (characters, bytes),
                (None, None) => return Ok(Err(UnrealizedReason::UnsupportedKey)),
            };
            if characters < 0 {
                return Ok(Err(UnrealizedReason::NegativeMeasure));
            }
            if bytes < 0 {
                // byte 数が負なら、文字数との大小より先に負の measure として断る。
                return Ok(Err(UnrealizedReason::NegativeMeasure));
            }
            if bytes < characters {
                return Ok(Err(UnrealizedReason::StringLengthsInconsistent));
            }
            let too_wide = match characters.checked_mul(4) {
                Some(limit) => bytes > limit,
                // 4 倍が保存域を超えるほどの文字数なら、byte 数は必ずその内側である。
                None => false,
            };
            if too_wide {
                return Ok(Err(UnrealizedReason::StringLengthsInconsistent));
            }
            let Some(text) = build_string(characters, bytes, meter)? else {
                return Ok(Err(UnrealizedReason::StringLengthsInconsistent));
            };
            let Ok(count) = u64::try_from(bytes) else {
                return Err(exhaust_budget(meter));
            };
            // 文字列から不変の文字列への写しを数える。
            meter.work_many(REALIZE_PHASE, Operation::ReadByte, count)?;
            Term::String(Arc::from(text))
        }
        Realized::List(length) => {
            if length != 0 {
                return Ok(Err(UnrealizedReason::NonEmptyCollection));
            }
            meter.work(REALIZE_PHASE, Operation::Element)?;
            Term::ListValue(Vec::new())
        }
        Realized::Map(length) => {
            if length != 0 {
                return Ok(Err(UnrealizedReason::NonEmptyCollection));
            }
            meter.work(REALIZE_PHASE, Operation::Element)?;
            Term::MapValue {
                keys: Vec::new(),
                values: Vec::new(),
            }
        }
        Realized::Set(length) => {
            if length != 0 {
                return Ok(Err(UnrealizedReason::NonEmptyCollection));
            }
            meter.work(REALIZE_PHASE, Operation::Element)?;
            Term::SetValue(Vec::new())
        }
        Realized::Character(code) => {
            let Ok(code) = u32::try_from(code) else {
                return Ok(Err(UnrealizedReason::InvalidCharacterCode));
            };
            let Some(character) = char::from_u32(code) else {
                return Ok(Err(UnrealizedReason::InvalidCharacterCode));
            };
            meter.work(REALIZE_PHASE, Operation::Element)?;
            Term::Character(character)
        }
        Realized::String(text) => {
            let Ok(bytes) = u64::try_from(text.len()) else {
                return Err(exhaust_budget(meter));
            };
            meter.work(REALIZE_PHASE, Operation::Element)?;
            meter.work_many(REALIZE_PHASE, Operation::ReadByte, bytes)?;
            Term::String(Arc::from(text))
        }
    };
    Ok(Ok(built))
}

/// 文字数 `characters`・byte 数 `bytes` を正確に満たす文字列を作る。
///
/// ASCII の 1 byte 文字、2・3・4 byte の文字を組み合わせ、`0 ≤ characters ≤
/// bytes ≤ 4 * characters` の範囲でだけ作る。作った文字列の文字数と byte 数を
/// 返す前に数え直し、合わなければ処理系の不具合として止まる。生成と写しは
/// 一つずつ数える。確保する byte 数は確保の前に数え、上限を超える長さの文字列は
/// 確保しない（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
fn build_string<S: ActionSink>(
    characters: i128,
    bytes: i128,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<String>, ProofStop> {
    // 長さが `u64`・`usize` に収まらない文字列は、上限の内で作れない。文字列を
    // 作らず、残りの予算を数え切ってから止まる。
    let Ok(character_count) = u64::try_from(characters) else {
        return Err(exhaust_budget(meter));
    };
    let Ok(byte_count) = u64::try_from(bytes) else {
        return Err(exhaust_budget(meter));
    };
    let Ok(character_count) = usize::try_from(character_count) else {
        return Err(exhaust_budget(meter));
    };
    let Ok(byte_count) = usize::try_from(byte_count) else {
        return Err(exhaust_budget(meter));
    };
    let Some(extra) = byte_count.checked_sub(character_count) else {
        return Ok(None);
    };
    if extra > character_count.saturating_mul(3) {
        return Ok(None);
    }
    let four_byte_count = extra.checked_div(3).ok_or(ProofStop::Malformed)?;
    let remainder = extra.checked_rem(3).ok_or(ProofStop::Malformed)?;
    let multibyte_count = four_byte_count
        .checked_add(usize::from(remainder > 0))
        .ok_or(ProofStop::Malformed)?;
    if multibyte_count > character_count {
        return Ok(None);
    }
    // 確保する byte の数を、確保の前に数える。上限が尽きたら確保しない。
    let Ok(allocation) = u64::try_from(byte_count) else {
        return Err(exhaust_budget(meter));
    };
    meter.work_many(REALIZE_PHASE, Operation::Element, allocation)?;
    let mut text = String::with_capacity(byte_count);
    for index in 0..character_count {
        let (character, width) = if index < four_byte_count {
            // U+10000 は UTF-8 で 4 byte。
            ('𐀀', 4_usize)
        } else if remainder > 0 && index == four_byte_count {
            if remainder == 1 {
                // U+00E9 は UTF-8 で 2 byte。
                ('é', 2_usize)
            } else {
                // U+20AC は UTF-8 で 3 byte。
                ('€', 3_usize)
            }
        } else {
            ('a', 1_usize)
        };
        meter.work(REALIZE_PHASE, Operation::Element)?;
        let width = u64::try_from(width).map_err(|_| ProofStop::Malformed)?;
        meter.work_many(REALIZE_PHASE, Operation::ReadByte, width)?;
        text.push(character);
    }
    // 作った文字列を返す前に、文字数と byte 数を数え直す。
    let Ok(scan) = u64::try_from(byte_count) else {
        return Err(exhaust_budget(meter));
    };
    meter.work_many(REALIZE_PHASE, Operation::ReadByte, scan)?;
    let observed_characters = text.chars().count();
    let observed_bytes = text.len();
    if observed_characters != character_count || observed_bytes != byte_count {
        return Err(ProofStop::Malformed);
    }
    Ok(Some(text))
}

/// 問い合わせに現れる値の変数が全て実現されているかを、節と位置を一つずつ
/// 数えながら確かめる。
fn variables_are_realized<S: ActionSink>(
    query: &LogicQuery,
    realized: &BTreeMap<TermVar, Realized>,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    for premise in &query.premises {
        if !predicate_variables_are_realized(premise, realized, meter)? {
            return Ok(false);
        }
    }
    predicate_variables_are_realized(&query.goal, realized, meter)
}

/// 一つの述語の変数が全て実現されているかを確かめる。
fn predicate_variables_are_realized<S: ActionSink>(
    pred: &Pred,
    realized: &BTreeMap<TermVar, Realized>,
    meter: &mut StepMeter<'_, S>,
) -> Result<bool, ProofStop> {
    let mut tasks: Vec<VariableTask<'_>> = vec![VariableTask::Pred(pred)];
    while let Some(task) = tasks.pop() {
        match task {
            VariableTask::Pred(pred) => {
                meter.work(REALIZE_PHASE, Operation::Node)?;
                match pred {
                    Pred::True | Pred::False => {}
                    Pred::And(left, right) | Pred::Or(left, right) => {
                        tasks.push(VariableTask::Pred(right));
                        tasks.push(VariableTask::Pred(left));
                    }
                    Pred::Not(argument) => tasks.push(VariableTask::Pred(argument)),
                    Pred::Eq(left, right)
                    | Pred::Le(left, right)
                    | Pred::Lt(left, right)
                    | Pred::ObsEq(_, left, right) => {
                        tasks.push(VariableTask::Term(right));
                        tasks.push(VariableTask::Term(left));
                    }
                    Pred::Compare { left, right, .. } => {
                        tasks.push(VariableTask::Term(right));
                        tasks.push(VariableTask::Term(left));
                    }
                    Pred::FloatClass { value, .. }
                    | Pred::DecimalRepresented(value)
                    | Pred::CharactersIn { text: value, .. }
                    | Pred::Member { value, .. }
                    | Pred::ConstructorIs { value, .. } => {
                        tasks.push(VariableTask::Term(value));
                    }
                }
            }
            VariableTask::Term(term) => {
                meter.work(REALIZE_PHASE, Operation::Node)?;
                match term {
                    Term::Var(variable) => {
                        meter.work(REALIZE_PHASE, Operation::CompareWord)?;
                        if !realized.contains_key(variable) {
                            return Ok(false);
                        }
                    }
                    Term::ListValue(items)
                    | Term::SetValue(items)
                    | Term::App {
                        arguments: items, ..
                    } => {
                        push_slots(&mut tasks, items);
                    }
                    Term::MapValue { keys, values } => {
                        // 鍵を先に辿る。取り出す順は逆になるので、値を後に積む。
                        push_slots(&mut tasks, values);
                        push_slots(&mut tasks, keys);
                    }
                    Term::DataValue { fields, .. } => push_slots(&mut tasks, fields),
                    Term::Field(_, receiver)
                    | Term::Measure(_, receiver)
                    | Term::Neg(receiver)
                    | Term::Scale(_, receiver) => tasks.push(VariableTask::Term(receiver)),
                    Term::Add(left, right) => {
                        tasks.push(VariableTask::Term(right));
                        tasks.push(VariableTask::Term(left));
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
            VariableTask::Slots { items, next } => {
                let Some(slot) = items.get(next) else {
                    return Err(ProofStop::Malformed);
                };
                // 中身の無い位置も一つとして数える。
                meter.work(REALIZE_PHASE, Operation::Node)?;
                let following = next.saturating_add(1);
                if following < items.len() {
                    tasks.push(VariableTask::Slots {
                        items,
                        next: following,
                    });
                }
                if let Some(term) = slot {
                    tasks.push(VariableTask::Term(term));
                }
            }
        }
    }
    Ok(true)
}

/// 変数の走査の待ち。位置の並びは一つずつ進める。
enum VariableTask<'a> {
    Pred(&'a Pred),
    Term(&'a Term),
    Slots {
        items: &'a [Option<Term>],
        next: usize,
    },
}

/// 位置の並びを一つの待ちとして積む。空の並びは積まない。
fn push_slots<'a>(tasks: &mut Vec<VariableTask<'a>>, items: &'a [Option<Term>]) {
    if !items.is_empty() {
        tasks.push(VariableTask::Slots { items, next: 0 });
    }
}

#[cfg(test)]
mod tests {
    // 開いた枝の整数の割当が、鍵の項と値の候補として返り、枝の線形の事実を
    // 全て満たすことを確かめる。テストの失敗は panic で表す
    // （AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::base::BindingId;
    use crate::proof::keys::pred_linear_keys;
    use crate::proof::outcome::ProofMeasures;
    use crate::proof::query::{LogicQuery, VarSorts};
    use crate::proof::search::{SearchResult, search};
    use crate::proof::steps::{NoRecord, StepUsage, with_meter};
    use crate::types::refine::{Comparison, FieldRef, Measure, Pred, Sort, Term, TermVar};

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

    /// 和。
    fn add(left: Term, right: Term) -> Term {
        Term::Add(Box::new(left), Box::new(right))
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

    /// 候補。実現の前の理由は探索が返すものと同じにする。
    fn candidate_keys(keys: Vec<(Term, i128)>) -> Candidate {
        Candidate {
            keys,
            reason: UnrealizedReason::UnconstrainedAtom,
        }
    }

    /// 問い合わせ。値の変数は束縛の番号で与える。
    fn logic_query(premises: Vec<Pred>, goal: Pred, sorts: &[(u32, Sort)]) -> LogicQuery {
        let mut vars = VarSorts::new();
        for (index, sort) in sorts {
            vars.insert(TermVar::Bound(*index), sort.clone())
                .expect("問い合わせの sort");
        }
        LogicQuery {
            premises,
            goal,
            sorts: vars,
        }
    }

    /// 実現の確認を上限なしで走らせ、結果と使用数を返す。
    fn run_realize(
        query: &LogicQuery,
        candidate: Candidate,
    ) -> (Result<Counterexample, Candidate>, StepUsage) {
        let (result, usage, _) =
            with_meter(u64::MAX, NoRecord, |meter| realize(query, candidate, meter));
        (result.expect("実現の確認が steps で止まった"), usage)
    }

    /// measure の項。
    fn measure(measure: Measure, term: Term) -> Term {
        Term::Measure(measure, Box::new(term))
    }

    /// 開いた枝の整数の割当が、枝の線形の事実を全て満たす候補になる。
    ///
    /// `x + y ≤ 2 ∧ 1 ≤ x ∧ 1 ≤ y ⊢ false` の枝は x = y = 1 という整数の解を
    /// 持ち、閉じない。探索は開いた枝の割当を、枝の鍵の項（重複を含む
    /// `x`・`y`・`x`・`y`）と値の組として返す。値の無い鍵を 0 で埋める実装は、
    /// 位置 2・3 が事実に出ないので事実の確認だけでは捕まらない。そこで、
    /// 位置 2・3 の値を欠いた割当を渡したときは候補を作らないことも確かめる。
    #[test]
    fn candidate_satisfies_branch_linear_facts() {
        // 前提を `x + y ≤ 2 ∧ 1 ≤ x ∧ 1 ≤ y`、結論を偽にする。
        let premise = and(
            and(le(add(var(0), var(1)), int(2)), le(int(1), var(0))),
            le(int(1), var(1)),
        );
        let goal = Pred::False;
        // 枝の線形の鍵。葉の順に `x`・`y`・`x`・`y` である。
        let (keys, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut terms = Vec::new();
            pred_linear_keys(&premise, &mut terms, Phase::Normalize, meter).expect("前提の鍵");
            pred_linear_keys(&goal, &mut terms, Phase::Normalize, meter).expect("結論の鍵");
            KeyTable::from_keys(terms, Phase::Normalize, meter).expect("鍵の表")
        });
        // 枝の線形の事実。係数は鍵の位置の順で、重複した鍵の位置の列は零である。
        let facts = vec![
            (0, linear(vec![1, 1, 0, 0], 2)),
            (1, linear(vec![-1, 0, 0, 0], -1)),
            (2, linear(vec![0, -1, 0, 0], -1)),
        ];
        let (result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            let mut measures = ProofMeasures::default();
            search(
                std::slice::from_ref(&premise),
                &goal,
                &VarSorts::new(),
                meter,
                &mut measures,
            )
        });
        let SearchResult::Open(candidate) = result else {
            panic!("閉じない枝が候補にならなかった: {result:?}");
        };
        assert_eq!(
            candidate.keys,
            vec![(var(0), 1), (var(1), 1), (var(0), 1), (var(1), 1)],
            "枝の鍵の項の全てに、整数の割当の値が付く"
        );
        assert_eq!(
            candidate.reason,
            UnrealizedReason::UnconstrainedAtom,
            "実現の前の理由"
        );
        // 候補の値だけで、枝の線形の事実を全て満たすことを確かめる。
        let values: Vec<i128> = candidate.keys.iter().map(|(_, value)| *value).collect();
        for (position, expected) in &facts {
            let mut total: i128 = 0;
            for (index, coefficient) in expected.coefficients.iter().enumerate() {
                total += coefficient * values[index];
            }
            assert!(
                total <= expected.bound,
                "事実 {position} を満たさない: {total} > {}",
                expected.bound
            );
        }
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        // 値の無い鍵を 0 で埋めない。位置 2・3 は事実に出ないので、0 を埋めると
        // 上の確認では捕まらない。候補を作らないことを直接確かめる。
        let (built, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            candidate_from_model(
                &keys,
                &facts,
                &[(0, 1), (1, 1)],
                UnrealizedReason::UnconstrainedAtom,
                meter,
            )
            .expect("候補の組み立て")
        });
        assert!(
            built.is_none(),
            "値の無い鍵を 0 で埋めて候補を作った: {built:?}"
        );
    }

    /// 割当の確認の乗算が保存幅を超えたら、候補なしでなく表現外で止まる。
    ///
    /// 保存幅の外では割当が事実を満たすかを決められないので、「満たさない」とも
    /// 「満たす」とも言わない。
    #[test]
    fn model_overflow_is_a_representation_stop() {
        let facts = vec![(0, linear(vec![i128::MAX, 1], 0))];
        let values = vec![Some(2_i128), Some(0_i128)];
        let (result, _, _) = with_meter(u64::MAX, NoRecord, |meter| {
            model_satisfies(&facts, &values, meter)
        });
        assert_eq!(result, Err(ProofStop::CoefficientRepresentation));
    }

    /// 整数のモデルが、前提を満たし結論を偽にする具体値として反例になる。
    ///
    /// 前提を満たさないモデルと、結論を偽にしないモデルが反例にならないことも
    /// 同じ問い合わせで確かめる。
    #[test]
    fn realized_integer_model_is_refuted() {
        let query = logic_query(
            vec![le(var(0), int(5))],
            le(var(0), int(2)),
            &[(0, Sort::Integer)],
        );
        let (result, usage) = run_realize(&query, candidate_keys(vec![(var(0), 3)]));
        let counterexample = result.expect("整数の反例を実現できなかった");
        assert_eq!(
            counterexample.assignment,
            vec![(TermVar::Bound(0), int(3))],
            "整数の変数をその整数へ写す"
        );
        assert!(usage.used > 0, "実現の確認が仕事を数えていない");
        assert_eq!(usage.reserved, 0, "終わりの予約数");

        // 前提を満たさないモデルは反例にしない。
        let (result, _) = run_realize(&query, candidate_keys(vec![(var(0), 6)]));
        let Err(candidate) = result else {
            panic!("前提を満たさないモデルを反例にした");
        };
        assert_eq!(candidate.reason, UnrealizedReason::PremiseNotTrue);

        // 結論を偽にしないモデルも反例にしない。
        let (result, _) = run_realize(&query, candidate_keys(vec![(var(0), 1)]));
        let Err(candidate) = result else {
            panic!("結論を偽にしないモデルを反例にした");
        };
        assert_eq!(candidate.reason, UnrealizedReason::GoalNotFalse);
    }

    /// 負の bytes の長さの候補を、0 の長さに直さずに未証明のまま返す。
    #[test]
    fn negative_length_candidate_is_unproved() {
        let length = measure(Measure::BytesLength, var(0));
        let query = logic_query(
            vec![le(length.clone(), int(-1))],
            Pred::False,
            &[(0, Sort::Bytes)],
        );
        let (result, _) = run_realize(&query, candidate_keys(vec![(length.clone(), -1)]));
        let Err(candidate) = result else {
            panic!("負の bytes の長さを反例にした");
        };
        assert_eq!(candidate.reason, UnrealizedReason::NegativeMeasure);
        assert_eq!(
            candidate.keys,
            vec![(length.clone(), -1)],
            "未証明の候補は鍵と値を保つ"
        );

        // 0 の長さは空の bytes で実現する。負の長さを 0 に直す実装との差を、
        // この対照で捕まえる。
        let query = logic_query(
            vec![le(length.clone(), int(0))],
            Pred::False,
            &[(0, Sort::Bytes)],
        );
        let (result, _) = run_realize(&query, candidate_keys(vec![(length, 0)]));
        let counterexample = result.expect("空の bytes を実現できなかった");
        assert_eq!(
            counterexample.assignment,
            vec![(
                TermVar::Bound(0),
                Term::BytesValue(Arc::from(Vec::<u8>::new()))
            )]
        );
    }

    /// 空でない列の候補を反例にせず、0 の長さだけを空の列で実現する。
    #[test]
    fn non_empty_list_is_not_realized() {
        let length = measure(Measure::ListLength, var(0));
        let query = logic_query(
            vec![le(length.clone(), int(1))],
            Pred::False,
            &[(0, Sort::List)],
        );
        let (result, _) = run_realize(&query, candidate_keys(vec![(length.clone(), 1)]));
        let Err(candidate) = result else {
            panic!("空でない列の候補を反例にした");
        };
        assert_eq!(candidate.reason, UnrealizedReason::NonEmptyCollection);

        // 0 の長さは空の列で実現する。要素の型が問い合わせに無くても、空なら作れる。
        let query = logic_query(
            vec![le(length.clone(), int(0))],
            Pred::False,
            &[(0, Sort::List)],
        );
        let (result, _) = run_realize(&query, candidate_keys(vec![(length, 0)]));
        let counterexample = result.expect("空の列を実現できなかった");
        assert_eq!(
            counterexample.assignment,
            vec![(TermVar::Bound(0), Term::ListValue(Vec::new()))]
        );
    }

    /// 文字列の二つの長さが UTF-8 の範囲に収まるときだけ、正確な文字列を作る。
    ///
    /// 作った文字列の文字数と byte 数を、値の側から数え直す。範囲の外の長さは
    /// 実現せず、未証明のまま返す。
    #[test]
    fn string_lengths_are_realized_within_utf8_bounds() {
        let characters_key = measure(Measure::StringCharacters, var(0));
        let bytes_key = measure(Measure::StringBytes, var(0));
        // `0 ≤ c ≤ b ≤ 4c` の境界を含む行。
        for (characters, bytes) in [(0_i128, 0_i128), (1, 1), (1, 4), (2, 2), (2, 5), (3, 12)] {
            let query = logic_query(
                vec![
                    Pred::Eq(characters_key.clone(), int(characters)),
                    Pred::Eq(bytes_key.clone(), int(bytes)),
                ],
                Pred::False,
                &[(0, Sort::String)],
            );
            let (result, usage) = run_realize(
                &query,
                candidate_keys(vec![
                    (characters_key.clone(), characters),
                    (bytes_key.clone(), bytes),
                ]),
            );
            let counterexample = result.expect("UTF-8 の範囲内の長さを実現できなかった");
            assert_eq!(counterexample.assignment.len(), 1, "文字列の変数は一つ");
            assert_eq!(counterexample.assignment[0].0, TermVar::Bound(0));
            let Term::String(text) = &counterexample.assignment[0].1 else {
                panic!("文字列の変数を文字列へ写していない");
            };
            assert_eq!(
                u64::try_from(text.chars().count()).expect("文字数"),
                u64::try_from(characters).expect("期待の文字数"),
                "文字列の文字数（c = {characters}, b = {bytes}）"
            );
            assert_eq!(
                u64::try_from(text.len()).expect("byte 数"),
                u64::try_from(bytes).expect("期待の byte 数"),
                "文字列の byte 数（c = {characters}, b = {bytes}）"
            );
            assert!(usage.used > 0, "実現の確認が仕事を数えていない");
            assert_eq!(usage.reserved, 0, "終わりの予約数");
        }

        // 範囲の外の行。負の文字数、byte 数が文字数より少ない、4 倍を超える。
        let rows = [
            (-1_i128, 0_i128, UnrealizedReason::NegativeMeasure),
            // byte 数が負なら、文字数が 0 以上でも「負の measure」である。
            (0, -1, UnrealizedReason::NegativeMeasure),
            (2, 1, UnrealizedReason::StringLengthsInconsistent),
            (1, 5, UnrealizedReason::StringLengthsInconsistent),
            (0, 1, UnrealizedReason::StringLengthsInconsistent),
        ];
        for (characters, bytes, reason) in rows {
            let query = logic_query(
                vec![
                    Pred::Eq(characters_key.clone(), int(characters)),
                    Pred::Eq(bytes_key.clone(), int(bytes)),
                ],
                Pred::False,
                &[(0, Sort::String)],
            );
            let (result, _) = run_realize(
                &query,
                candidate_keys(vec![
                    (characters_key.clone(), characters),
                    (bytes_key.clone(), bytes),
                ]),
            );
            let Err(candidate) = result else {
                panic!("UTF-8 の範囲外の長さを実現した: c = {characters}, b = {bytes}");
            };
            assert_eq!(
                candidate.reason, reason,
                "範囲外の長さの理由（c = {characters}, b = {bytes}）"
            );
        }
    }

    /// 文字数と byte 数の片方だけの候補を、同じ n の ASCII の文字列で補う。
    ///
    /// `a` を n 個並べた文字列は文字数・byte 数ともに n なので、片方だけの候補
    /// でも元の型に属する具体値を作れる。両方の向きの行で、補う値が n である
    /// こと（0 にすること）を確かめる。
    #[test]
    fn one_string_length_is_completed_with_ascii() {
        // 文字数だけ 2 の行と、byte 数だけ 2 の行。どちらも "aa" になる。
        let rows = [
            measure(Measure::StringCharacters, var(0)),
            measure(Measure::StringBytes, var(0)),
        ];
        for key in rows {
            let query = logic_query(
                vec![le(key.clone(), int(2))],
                Pred::False,
                &[(0, Sort::String)],
            );
            let (result, usage) = run_realize(&query, candidate_keys(vec![(key, 2)]));
            let counterexample = result.expect("片方の長さ 2 の候補を実現できなかった");
            assert_eq!(
                counterexample.assignment,
                vec![(TermVar::Bound(0), Term::String(Arc::from("aa")))],
                "片方の長さ 2 から作る ASCII の文字列"
            );
            assert!(usage.used > 0, "実現の確認が仕事を数えていない");
            assert_eq!(usage.reserved, 0, "終わりの予約数");
        }
    }

    /// 補った文字列でも、閉じた評価で前提と結論を確かめ直す。
    ///
    /// 文字数だけ 2 の候補から作る "aa" の byte 数は 2 である。byte 数を 3 とする
    /// 前提は成り立たず、byte 数が 2 である結論は偽にならない。補うことを、確かめ
    /// 直しを飛ばす理由にしない。
    #[test]
    fn completed_string_failing_recheck_is_unproved() {
        let characters = measure(Measure::StringCharacters, var(0));
        let bytes = measure(Measure::StringBytes, var(0));

        // 前提が成り立たない: chars = 2 でも bytes = 3 ではない。
        let query = logic_query(
            vec![
                Pred::Eq(characters.clone(), int(2)),
                Pred::Eq(bytes.clone(), int(3)),
            ],
            Pred::False,
            &[(0, Sort::String)],
        );
        let (result, _) = run_realize(&query, candidate_keys(vec![(characters.clone(), 2)]));
        let Err(candidate) = result else {
            panic!("補った文字列で前提を確かめ直さなかった");
        };
        assert_eq!(candidate.reason, UnrealizedReason::PremiseNotTrue);
        assert_eq!(
            candidate.keys,
            vec![(characters.clone(), 2)],
            "未証明の候補は鍵と値を保つ"
        );

        // 結論が偽にならない: 補った "aa" の byte 数も 2 である。
        let query = logic_query(
            vec![Pred::Eq(characters.clone(), int(2))],
            Pred::Eq(bytes, int(2)),
            &[(0, Sort::String)],
        );
        let (result, _) = run_realize(&query, candidate_keys(vec![(characters, 2)]));
        let Err(candidate) = result else {
            panic!("補った文字列で結論を偽にできるとした");
        };
        assert_eq!(candidate.reason, UnrealizedReason::GoalNotFalse);
    }

    /// 補った長さの文字列を確保する前に、steps の計上で止まる。
    ///
    /// 文字数だけ 2^50 の候補は、補うと 2^50 byte の ASCII の文字列になる。上限
    /// 100,000 では確保の前に尽きる。確保を先に行う実装は、この試験で 1 PiB を
    /// 確保しようとする（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
    #[test]
    fn completed_string_respects_steps() {
        let characters = measure(Measure::StringCharacters, var(0));
        let query = logic_query(
            vec![le(characters.clone(), int(1_i128 << 50))],
            Pred::False,
            &[(0, Sort::String)],
        );
        let limit = 100_000;
        let (result, usage, _) = with_meter(limit, NoRecord, |meter| {
            realize(
                &query,
                candidate_keys(vec![(characters, 1_i128 << 50)]),
                meter,
            )
        });
        let Err(stop) = result else {
            panic!("大きな文字列の実現を steps の上限で止めなかった: {result:?}");
        };
        assert_eq!(stop, ProofStop::StepsExhausted);
        assert_eq!(usage.used, limit, "上限まで数えてから止まる");
        assert_eq!(usage.reserved, 0, "終わりの予約数");
    }

    /// 実現した値の下で前提が偽なら反例にせず、評価できない前提も真としない。
    ///
    /// 結論が評価できない場合も偽と読み替えない（`None` を反例の根拠にしない）。
    #[test]
    fn premise_false_under_realization_is_unproved() {
        // x = 3 は 10 ≤ x を満たさない。
        let query = logic_query(
            vec![le(int(10), var(0))],
            le(var(0), int(2)),
            &[(0, Sort::Integer)],
        );
        let (result, _) = run_realize(&query, candidate_keys(vec![(var(0), 3)]));
        let Err(candidate) = result else {
            panic!("前提が偽のモデルを反例にした");
        };
        assert_eq!(candidate.reason, UnrealizedReason::PremiseNotTrue);

        // 整数の項への `charactersIn` は評価できない。`None` を真としない。
        let unobservable = Pred::CharactersIn {
            text: var(0),
            lo: 'a',
            hi: 'z',
        };
        let query = logic_query(vec![unobservable], Pred::False, &[(0, Sort::Integer)]);
        let (result, _) = run_realize(&query, candidate_keys(vec![(var(0), 3)]));
        let Err(candidate) = result else {
            panic!("評価できない前提を真とした");
        };
        assert_eq!(candidate.reason, UnrealizedReason::PremiseNotTrue);

        // 整数の項への `charactersIn` を結論に置いても評価できない。`None` を偽と
        // 読み替えて反例にしない。
        let unobservable_goal = Pred::CharactersIn {
            text: var(0),
            lo: 'a',
            hi: 'z',
        };
        let query = logic_query(Vec::new(), unobservable_goal, &[(0, Sort::Integer)]);
        let (result, _) = run_realize(&query, candidate_keys(vec![(var(0), 3)]));
        let Err(candidate) = result else {
            panic!("評価できない結論を偽とした");
        };
        assert_eq!(candidate.reason, UnrealizedReason::GoalNotFalse);
    }

    /// 表に無い鍵の形と、鍵に現れない変数を実現しない。
    #[test]
    fn unsupported_key_and_unconstrained_atom_are_unproved() {
        // 欄の射影は元の値へ写さない。
        let field = Term::Field(
            FieldRef {
                owner: BindingId(1),
                constructor: BindingId(2),
                position: 0,
                result: Sort::Integer,
            },
            Box::new(var(0)),
        );
        let query = logic_query(
            vec![le(field.clone(), int(0))],
            Pred::False,
            &[(0, Sort::Data)],
        );
        let (result, _) = run_realize(&query, candidate_keys(vec![(field, 0)]));
        let Err(candidate) = result else {
            panic!("欄の射影を実現した");
        };
        assert_eq!(candidate.reason, UnrealizedReason::UnsupportedKey);

        // 鍵に現れず原子にだけ現れる変数は、その値を問い合わせから作れない。
        let query = logic_query(
            vec![Pred::Compare {
                sort: Sort::Integer,
                op: Comparison::Eq,
                left: var(0),
                right: int(1),
            }],
            Pred::False,
            &[(0, Sort::Integer)],
        );
        let (result, _) = run_realize(&query, candidate_keys(Vec::new()));
        let Err(candidate) = result else {
            panic!("原子にだけ現れる変数を持つ候補を反例にした");
        };
        assert_eq!(candidate.reason, UnrealizedReason::UnconstrainedAtom);
    }

    /// 対応・集合の大きさと文字の符号を、表の行のとおりに実現する。
    #[test]
    fn map_set_and_character_measures_follow_the_table() {
        // 対応の大きさは 0 のときだけ空の対応にする。
        let map_size = measure(Measure::MapSize, var(0));
        let query = logic_query(
            vec![le(map_size.clone(), int(0))],
            Pred::False,
            &[(0, Sort::Map)],
        );
        let (result, _) = run_realize(&query, candidate_keys(vec![(map_size.clone(), 0)]));
        let counterexample = result.expect("空の対応を実現できなかった");
        assert_eq!(
            counterexample.assignment,
            vec![(
                TermVar::Bound(0),
                Term::MapValue {
                    keys: Vec::new(),
                    values: Vec::new(),
                },
            )]
        );
        let query = logic_query(
            vec![le(map_size.clone(), int(1))],
            Pred::False,
            &[(0, Sort::Map)],
        );
        let (result, _) = run_realize(&query, candidate_keys(vec![(map_size, 1)]));
        let Err(candidate) = result else {
            panic!("空でない対応の候補を反例にした");
        };
        assert_eq!(candidate.reason, UnrealizedReason::NonEmptyCollection);

        // 集合の大きさも同じ。
        let set_size = measure(Measure::SetSize, var(0));
        let query = logic_query(
            vec![le(set_size.clone(), int(0))],
            Pred::False,
            &[(0, Sort::Set)],
        );
        let (result, _) = run_realize(&query, candidate_keys(vec![(set_size.clone(), 0)]));
        let counterexample = result.expect("空の集合を実現できなかった");
        assert_eq!(
            counterexample.assignment,
            vec![(TermVar::Bound(0), Term::SetValue(Vec::new()))]
        );
        let query = logic_query(
            vec![le(set_size.clone(), int(1))],
            Pred::False,
            &[(0, Sort::Set)],
        );
        let (result, _) = run_realize(&query, candidate_keys(vec![(set_size, 1)]));
        let Err(candidate) = result else {
            panic!("空でない集合の候補を反例にした");
        };
        assert_eq!(candidate.reason, UnrealizedReason::NonEmptyCollection);

        // 文字の符号は Unicode のスカラ値だけを文字にする。
        let code = measure(Measure::CharacterCode, var(0));
        let query = logic_query(
            vec![le(code.clone(), int(65))],
            Pred::False,
            &[(0, Sort::Character)],
        );
        let (result, _) = run_realize(&query, candidate_keys(vec![(code.clone(), 65)]));
        let counterexample = result.expect("文字の符号を実現できなかった");
        assert_eq!(
            counterexample.assignment,
            vec![(TermVar::Bound(0), Term::Character('A'))]
        );
        for invalid in [0xD800_i128, 0x110000] {
            let query = logic_query(
                vec![le(code.clone(), int(invalid))],
                Pred::False,
                &[(0, Sort::Character)],
            );
            let (result, _) = run_realize(&query, candidate_keys(vec![(code.clone(), invalid)]));
            let Err(candidate) = result else {
                panic!("Unicode のスカラ値でない符号を実現した: {invalid}");
            };
            assert_eq!(
                candidate.reason,
                UnrealizedReason::InvalidCharacterCode,
                "符号 {invalid}"
            );
        }
    }
}
