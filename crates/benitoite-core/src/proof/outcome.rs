//! 判定の結果と理由（設計書 01-12「Surface checking and acceptance with refinements」）。
//!
//! 検査器が受理した証明書だけを `Proved` とし、不正な証明書の拒否・候補の
//! 未実現・会計の打ち切りを別の構成子で区別する。会計の打ち切りの理由は二つだけ
//! である（steps の超過と固定幅の係数の表現外）。上限の超過と不正な証明書を
//! 同じ結果にまとめない（設計書 01-12「Surface checking and acceptance with refinements」）。
//!
//! 人向けの確認と診断に渡す `ProofReport` は、証明書と節の番号を持たない。反例は
//! 結果の中の反例を指す参照で持ち、報告を作るときに複製しない。報告は O(1) で
//! 作れ、内部の番号を利用者の権限の確認へ出さない（設計書 01-12「Surface checking and acceptance
//! with refinements」）。

use super::certificate::{CertificateTree, Malformation};
use super::query::{LimitSource, StepLimit};
use super::steps::{ProofStop, StepUsage};
use crate::types::refine::{Term, TermVar};

/// 判定の結果。成功・反例・候補不足・打ち切り・拒否を区別する。
#[derive(Clone, PartialEq, Debug)]
pub enum Decision {
    /// 検査器が受理した証明書。
    Proved { certificate: CertificateTree },
    /// 元の型に属する具体値で確かめた反例。
    Refuted(Counterexample),
    /// 実現できなかった候補（候補不足）。
    Unproved(Candidate),
    /// steps の超過か係数の表現外。
    Unknown(UnknownReason),
    /// 検査器が証明書を断ったか、探索・実現・入口の内部の不具合で止まった
    /// （処理系の不具合）。
    Rejected(Malformation),
}

impl Decision {
    /// 型付けの根拠にできる結果か。`Proved` だけが真である。
    pub fn is_proved(&self) -> bool {
        matches!(self, Decision::Proved { .. })
    }
}

/// 反例。変数の割り当てであり、値は閉じた項である。
#[derive(Clone, PartialEq, Debug)]
pub struct Counterexample {
    /// 変数と、その変数の閉じた項。
    pub assignment: Vec<(TermVar, Term)>,
}

/// 実現できなかった候補。鍵と係数、及び実現できなかった理由を持つ。
#[derive(Clone, PartialEq, Debug)]
pub struct Candidate {
    /// 候補の鍵と係数。
    pub keys: Vec<(Term, i128)>,
    /// 実現できなかった理由。
    pub reason: UnrealizedReason,
}

/// 判定の量ごとの数。上限ではなく、実際に数えた量である。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ProofMeasures {
    /// 前提と結論の述語と項の節の数（入力の走査）。
    pub input_nodes: u64,
    /// 探索が作った線形式と葉の数（使わなかったものを含む累計）。
    pub generated_constraints: u64,
    /// 最終の証明書の節の数。
    pub certificate_nodes: u64,
    /// 枝の facts へ足した要素の累計（取り消したものを含む）。
    pub appended_facts: u64,
    /// 探索した枝の数。
    pub branches: u64,
}

/// 判定の結果と、その会計。上限の値と出どころ、及び数えた量を持つ。
#[derive(Clone, PartialEq, Debug)]
pub struct ProofOutcome {
    /// 判定の結果。
    pub decision: Decision,
    /// 計上器の使用数と予約数。
    pub usage: StepUsage,
    /// 実行に使った上限と、その出どころ。
    pub limit: StepLimit,
    /// 計上の版。`STEPS_VERSION`。
    pub version: &'static str,
    /// 量ごとの数。
    pub measures: ProofMeasures,
}

/// 人向けの確認と診断に渡す形。証明書と節の番号を持たない。
///
/// 反例は結果を指す参照で持ち、作るときに複製しない（報告は O(1)）。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ProofReport<'a> {
    /// 結果の種類。
    pub kind: ReportKind,
    /// 使用した steps。
    pub used: u64,
    /// 実行に使った上限。
    pub limit: u64,
    /// 上限の出どころ。
    pub source: LimitSource,
    /// 計上の版。
    pub version: &'static str,
    /// 反例。反例の結果のときだけ、結果の中の反例を指す。
    pub counterexample: Option<&'a Counterexample>,
    /// 候補を実現できなかった理由。
    pub unrealized: Option<UnrealizedReason>,
    /// 会計を打ち切った理由。
    pub unknown: Option<UnknownReason>,
}

/// 報告の結果の種類。証明書と節の番号を持たない。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ReportKind {
    /// 検査器が受理した。
    Proved,
    /// 元の型に属する具体値で反例を確かめた。
    Refuted,
    /// 候補を実現できなかった。
    Unproved,
    /// 会計を打ち切った。
    Unknown,
    /// 検査器が証明書を断ったか、処理系の内部の不具合で止まった。
    Rejected,
}

impl ReportKind {
    /// 人向けの短い英語の説明。報告の組み立ては `proof::text` の文を使う。
    pub fn text(self) -> &'static str {
        super::text::report_kind(self)
    }
}

impl ProofOutcome {
    /// 人向けの確認と診断に渡す報告を作る。
    ///
    /// 使用数と上限は計上器が実行した値から写し、上限の出どころは結果の上限から
    /// 写す。証明書は写さず、反例だけを参照で持つ。
    pub fn report(&self) -> ProofReport<'_> {
        let (kind, counterexample, unrealized, unknown) = match &self.decision {
            Decision::Proved { .. } => (ReportKind::Proved, None, None, None),
            Decision::Refuted(counterexample) => {
                (ReportKind::Refuted, Some(counterexample), None, None)
            }
            Decision::Unproved(candidate) => {
                (ReportKind::Unproved, None, Some(candidate.reason), None)
            }
            Decision::Unknown(reason) => (ReportKind::Unknown, None, None, Some(*reason)),
            Decision::Rejected(_) => (ReportKind::Rejected, None, None, None),
        };
        ProofReport {
            kind,
            used: self.usage.used,
            limit: self.usage.limit,
            source: self.limit.source,
            version: self.version,
            counterexample,
            unrealized,
            unknown,
        }
    }
}

/// 会計を打ち切った理由。二つだけを持つ。
///
/// steps 以外の内部の上限（深さ・枝の数・入力の長さ・証明書の大きさ）を理由に
/// 足さない。足す必要が生じたら設計者へ報告する。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UnknownReason {
    /// steps の上限を使い切った。
    StepsExhausted,
    /// 固定幅の係数の表現の外に出た。
    CoefficientRepresentation,
}

impl UnknownReason {
    /// 会計を止めた理由を、打ち切りの理由へ写す。不正な証明書の停止は写さない。
    pub fn from_stop(stop: ProofStop) -> Option<Self> {
        match stop {
            ProofStop::StepsExhausted => Some(UnknownReason::StepsExhausted),
            ProofStop::CoefficientRepresentation => Some(UnknownReason::CoefficientRepresentation),
            ProofStop::Malformed => None,
        }
    }

    /// 人向けの短い英語の説明。報告の組み立ては `proof::text` の文を使う。
    pub fn text(self) -> &'static str {
        super::text::unknown_reason(self)
    }
}

/// 候補を実現できなかった理由。候補の実現の段が、実現できなかった原因ごとに返す。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UnrealizedReason {
    NegativeMeasure,
    StringLengthsInconsistent,
    NonEmptyCollection,
    InvalidCharacterCode,
    UnsupportedKey,
    UnconstrainedAtom,
    PremiseNotTrue,
    GoalNotFalse,
}

impl UnrealizedReason {
    /// 人向けの短い英語の説明。報告の組み立ては `proof::text` の文を使う。
    pub fn text(self) -> &'static str {
        super::text::unrealized_reason(self)
    }
}

#[cfg(test)]
mod tests {
    // 打ち切りの理由の集合、受理の判定、報告が証明書の番号を持たないこと、報告が
    // 反例を参照で持つことを確かめる。テストの失敗は panic で表す
    // （AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::base::{BytePos, FileId, Span};
    use crate::proof::certificate::{CertIx, CertificateNode};
    use crate::proof::query::LimitSource;
    use crate::proof::steps::{NoRecord, STEPS_VERSION, with_meter};

    /// 試験に使うソース上の位置。
    fn span() -> Span {
        Span {
            file: FileId(0),
            start: BytePos(10),
            end: BytePos(12),
        }
    }

    /// 一つの理由の集合の文が、空でなく英語（ASCII）で、互いに異なることを確かめる。
    fn assert_each_has_text(texts: &[&str]) {
        assert!(!texts.is_empty(), "理由の集合が空である");
        for (index, left) in texts.iter().enumerate() {
            assert!(!left.is_empty(), "理由 {index} の文が空である");
            assert!(
                left.is_ascii(),
                "理由 {index} の文が英語の ASCII でない: {left}"
            );
            assert_eq!(left.trim(), *left, "理由 {index} の文の前後に空白がある");
            for right in texts.iter().skip(index + 1) {
                assert_ne!(
                    left, right,
                    "理由 {index} と後ろの理由が同じ文を使っている: {left}"
                );
            }
        }
    }

    /// 報告と会計を比べるための、同じ会計を持つ結果。
    fn outcome(decision: Decision) -> ProofOutcome {
        ProofOutcome {
            decision,
            usage: StepUsage {
                limit: 99,
                used: 7,
                reserved: 0,
            },
            limit: StepLimit {
                value: 99,
                source: LimitSource::Default,
            },
            version: STEPS_VERSION,
            measures: ProofMeasures::default(),
        }
    }

    /// 一つの `Use` の節を根とする、木の規則を通した証明書。
    fn one_use_certificate() -> CertificateTree {
        let (tree, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            CertificateTree::from_parts(
                Vec::new(),
                vec![CertificateNode::Use(0)],
                Vec::new(),
                CertIx(0),
                meter,
            )
            .unwrap()
            .unwrap()
        });
        assert_eq!(usage.reserved, 0);
        tree
    }

    /// 打ち切りの理由が二つだけで、三つの停止のうち二つがその二つへ写り、
    /// 不正な証明書の停止は写らないことを確かめる。
    #[test]
    fn unknown_reasons_are_exactly_two() {
        // 構成子を全て列挙する。構成子を足すと、この腕の追加が要る。
        fn rank(reason: UnknownReason) -> usize {
            match reason {
                UnknownReason::StepsExhausted => 0,
                UnknownReason::CoefficientRepresentation => 1,
            }
        }

        let reasons = [
            UnknownReason::StepsExhausted,
            UnknownReason::CoefficientRepresentation,
        ];
        assert_eq!(reasons.len(), 2);
        assert_eq!(rank(reasons[0]), 0);
        assert_eq!(rank(reasons[1]), 1);

        assert_eq!(
            UnknownReason::from_stop(ProofStop::StepsExhausted),
            Some(UnknownReason::StepsExhausted)
        );
        assert_eq!(
            UnknownReason::from_stop(ProofStop::CoefficientRepresentation),
            Some(UnknownReason::CoefficientRepresentation)
        );
        assert_eq!(UnknownReason::from_stop(ProofStop::Malformed), None);
    }

    /// `is_proved` が五つの結果のうち検査器の受理だけを真とすることを確かめる。
    #[test]
    fn only_proved_is_proved() {
        let cases = [
            (
                Decision::Proved {
                    certificate: CertificateTree::new(),
                },
                true,
            ),
            (
                Decision::Refuted(Counterexample {
                    assignment: vec![(TermVar::Bound(0), Term::Integer(1))],
                }),
                false,
            ),
            (
                Decision::Unproved(Candidate {
                    keys: vec![(Term::Var(TermVar::Bound(0)), 1)],
                    reason: UnrealizedReason::GoalNotFalse,
                }),
                false,
            ),
            (Decision::Unknown(UnknownReason::StepsExhausted), false),
            (Decision::Rejected(Malformation::MissingRoot), false),
        ];
        for (decision, expected) in cases {
            assert_eq!(
                outcome(decision).decision.is_proved(),
                expected,
                "受理だけが型付けの根拠になる"
            );
        }
    }

    /// 報告が証明書と節の番号を持たないことを確かめる。
    ///
    /// 期待を全ての欄を名指しした値で書くので、報告に証明書か節の番号の欄を足すと
    /// このテストはコンパイルの誤りになる。証明書の節が違っても報告が同じである
    /// ことも確かめ、報告が証明書の中身を写さないことを示す。
    #[test]
    fn report_has_no_certificate_indices() {
        let empty = outcome(Decision::Proved {
            certificate: CertificateTree::new(),
        });
        let one_use = outcome(Decision::Proved {
            certificate: one_use_certificate(),
        });
        assert_ne!(empty.decision, one_use.decision);

        let expected = ProofReport {
            kind: ReportKind::Proved,
            used: 7,
            limit: 99,
            source: LimitSource::Default,
            version: STEPS_VERSION,
            counterexample: None,
            unrealized: None,
            unknown: None,
        };
        assert_eq!(empty.report(), expected);
        assert_eq!(one_use.report(), expected);
    }

    /// 報告が判定の結果の四項目（使用数・上限・出どころ・版）を写すことを
    /// 確かめる。出どころは既定でない関数の指定を使い、値だけを写して出どころを
    /// 落とす退行を捕まえる。
    #[test]
    fn report_carries_four_step_items() {
        let outcome = ProofOutcome {
            decision: Decision::Proved {
                certificate: CertificateTree::new(),
            },
            usage: StepUsage {
                limit: 250,
                used: 120,
                reserved: 0,
            },
            limit: StepLimit {
                value: 250,
                source: LimitSource::Function(span()),
            },
            version: STEPS_VERSION,
            measures: ProofMeasures::default(),
        };
        assert_eq!(
            outcome.usage.limit, outcome.limit.value,
            "実行に使った上限と指定した上限は一致する"
        );

        let report = outcome.report();
        assert_eq!(report.used, 120, "使用数を写す");
        assert_eq!(report.limit, 250, "上限を写す");
        assert_eq!(
            report.source,
            LimitSource::Function(span()),
            "上限の出どころを写す"
        );
        assert_eq!(report.version, STEPS_VERSION, "計上の版を写す");
        assert_eq!(report.kind, ReportKind::Proved);
        assert_eq!(
            report.source.text(),
            LimitSource::Function(span()).text(),
            "出どころには人向けの説明がある"
        );
    }

    /// 報告の種類・会計の打ち切りの理由・候補を実現できなかった理由・上限の
    /// 出どころの全てに、空でない英語の文があることを確かめる。
    ///
    /// 網羅の対応は `proof::text` の `match` が持ち、この表は全ての構成子を
    /// 列挙する。構成子を足すと `proof::text` の `match` がコンパイルの誤りに
    /// なり、この表にも行を足すまで気づける。
    #[test]
    fn every_reason_has_text() {
        assert_each_has_text(&[
            ReportKind::Proved.text(),
            ReportKind::Refuted.text(),
            ReportKind::Unproved.text(),
            ReportKind::Unknown.text(),
            ReportKind::Rejected.text(),
        ]);
        assert_each_has_text(&[
            UnknownReason::StepsExhausted.text(),
            UnknownReason::CoefficientRepresentation.text(),
        ]);
        assert_each_has_text(&[
            UnrealizedReason::NegativeMeasure.text(),
            UnrealizedReason::StringLengthsInconsistent.text(),
            UnrealizedReason::NonEmptyCollection.text(),
            UnrealizedReason::InvalidCharacterCode.text(),
            UnrealizedReason::UnsupportedKey.text(),
            UnrealizedReason::UnconstrainedAtom.text(),
            UnrealizedReason::PremiseNotTrue.text(),
            UnrealizedReason::GoalNotFalse.text(),
        ]);
        assert_each_has_text(&[
            LimitSource::Function(span()).text(),
            LimitSource::CommandLine.text(),
            LimitSource::EntryPackage.text(),
            LimitSource::DependencyPackage.text(),
            LimitSource::Default.text(),
        ]);
    }

    /// 報告の反例の欄が、結果の中の反例と同じ場所を指すことを確かめる。
    #[test]
    fn report_borrows_without_copying() {
        let counterexample = Counterexample {
            assignment: vec![(TermVar::Bound(0), Term::Integer(7))],
        };
        let outcome = outcome(Decision::Refuted(counterexample));
        let report = outcome.report();

        let Decision::Refuted(owned) = &outcome.decision else {
            panic!("反例の結果から報告を作った");
        };
        let borrowed = report.counterexample.unwrap();
        assert!(
            std::ptr::eq(borrowed, owned),
            "報告は結果の反例を指し、複製を持たない"
        );
        assert_eq!(borrowed, owned);

        // 報告は Copy であり、結果を借りたまま写せる。写した先も同じ場所を指す。
        let copy = report;
        assert!(std::ptr::eq(copy.counterexample.unwrap(), owned));
    }
}
