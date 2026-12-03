//! 証明の段が使う英語の文（設計書 02-10「Message language」）。
//!
//! 判定の結果の種類・会計を打ち切った理由・候補を実現できなかった理由・上限の
//! 出どころの短い説明を定数としてまとめる。人向けの報告を組み立てる段はこの文を
//! 使い、証明書の節の番号などの内部の値を説明へ混ぜない（設計書 01-12「Surface
//! checking and acceptance with refinements」）。文は英語で書き、コメントは日本語で書く
//! （AGENTS.md「文言」）。

use super::outcome::{ReportKind, UnknownReason, UnrealizedReason};
use super::query::LimitSource;

/// 検査器が証明書を受理した。
pub(super) const PROVED: &str = "proved";
/// 元の型に属する具体値で反例を確かめた。
pub(super) const REFUTED: &str = "refuted by a counterexample";
/// 候補を元の型に属する具体値へ実現できなかった。
pub(super) const UNPROVED: &str = "unproved: no counterexample was realized";
/// 会計を打ち切った。
pub(super) const UNKNOWN: &str = "unknown: the decision was cut off";
/// 検査器が証明書を断ったか、処理系の内部の不具合で止まった。
pub(super) const REJECTED: &str =
    "rejected: the certificate failed the checker or an internal invariant was violated";

/// steps の上限を使い切った。
pub(super) const STEPS_EXHAUSTED: &str = "the step limit was exhausted";
/// 固定幅の係数の表現の外に出た。
pub(super) const COEFFICIENT_REPRESENTATION: &str =
    "a coefficient is outside the fixed-width representation";

/// 測った値が負であった。
pub(super) const NEGATIVE_MEASURE: &str = "a measure is negative";
/// 文字数と byte 数の組が文字列として成り立たない。
pub(super) const STRING_LENGTHS_INCONSISTENT: &str =
    "the string byte length is inconsistent with its character length";
/// 空でない列・対応・集合を要した。
pub(super) const NON_EMPTY_COLLECTION: &str = "the candidate needs a non-empty collection";
/// 文字の符号が Unicode のスカラ値でない。
pub(super) const INVALID_CHARACTER_CODE: &str = "the character code is not a Unicode scalar value";
/// 鍵を元の型に属する具体値へ写せない。
pub(super) const UNSUPPORTED_KEY: &str = "a key of the candidate cannot be realized";
/// 問い合わせの原子に候補の値が無い。
pub(super) const UNCONSTRAINED_ATOM: &str = "an atom in the query has no value in the candidate";
/// 実現した値の下で前提が真でない。
pub(super) const PREMISE_NOT_TRUE: &str = "a premise is not true for the realized values";
/// 実現した値の下で結論が偽でない。
pub(super) const GOAL_NOT_FALSE: &str = "the goal is not false for the realized values";

/// 関数の `@proofSteps` の指定。
pub(super) const FUNCTION_LIMIT: &str = "the function's `@proofSteps` attribute";
/// コマンドラインの指定。
pub(super) const COMMAND_LINE_LIMIT: &str = "the command line";
/// 入口のパッケージの指定。
pub(super) const ENTRY_PACKAGE_LIMIT: &str = "the entry package";
/// 依存のパッケージの指定。
pub(super) const DEPENDENCY_PACKAGE_LIMIT: &str = "the dependency package";
/// 既定の上限。
pub(super) const DEFAULT_LIMIT: &str = "the default";

/// 判定の結果の種類の説明。
pub(super) fn report_kind(kind: ReportKind) -> &'static str {
    match kind {
        ReportKind::Proved => PROVED,
        ReportKind::Refuted => REFUTED,
        ReportKind::Unproved => UNPROVED,
        ReportKind::Unknown => UNKNOWN,
        ReportKind::Rejected => REJECTED,
    }
}

/// 会計を打ち切った理由の説明。
pub(super) fn unknown_reason(reason: UnknownReason) -> &'static str {
    match reason {
        UnknownReason::StepsExhausted => STEPS_EXHAUSTED,
        UnknownReason::CoefficientRepresentation => COEFFICIENT_REPRESENTATION,
    }
}

/// 候補を実現できなかった理由の説明。
pub(super) fn unrealized_reason(reason: UnrealizedReason) -> &'static str {
    match reason {
        UnrealizedReason::NegativeMeasure => NEGATIVE_MEASURE,
        UnrealizedReason::StringLengthsInconsistent => STRING_LENGTHS_INCONSISTENT,
        UnrealizedReason::NonEmptyCollection => NON_EMPTY_COLLECTION,
        UnrealizedReason::InvalidCharacterCode => INVALID_CHARACTER_CODE,
        UnrealizedReason::UnsupportedKey => UNSUPPORTED_KEY,
        UnrealizedReason::UnconstrainedAtom => UNCONSTRAINED_ATOM,
        UnrealizedReason::PremiseNotTrue => PREMISE_NOT_TRUE,
        UnrealizedReason::GoalNotFalse => GOAL_NOT_FALSE,
    }
}

/// 上限の出どころの説明。関数の指定のときも、指定の種類だけを返す。
///
/// 元位置は `LimitSource::Function` が別に持つので、人向けの報告はこの文と
/// 元位置を組み合わせる（設計書 01-12「Surface checking and acceptance with refinements」）。
pub(super) fn limit_source(source: LimitSource) -> &'static str {
    match source {
        LimitSource::Function(_) => FUNCTION_LIMIT,
        LimitSource::CommandLine => COMMAND_LINE_LIMIT,
        LimitSource::EntryPackage => ENTRY_PACKAGE_LIMIT,
        LimitSource::DependencyPackage => DEPENDENCY_PACKAGE_LIMIT,
        LimitSource::Default => DEFAULT_LIMIT,
    }
}
