//! 証明書の検査器（設計書 01-12「Core calculus formalization with refinements」）。
//!
//! Lean の `CertificateKernel` と `Certificate` の raw の検査だけを置く。探索・
//! 算術・反例の実現の内部は読まず、受理の条件を検査器の側で広げない
//! （設計書 01-12「Surface checking and acceptance with refinements」）。

mod branch;
mod certificate;
pub mod eq;
pub mod refute;

pub use certificate::{check_certificate, check_certificate_list};

#[cfg(test)]
mod tests {
    // 二つの入口が Lean の `Certificate.check` と `CertificateKernel.check` と同じ
    // 受理・拒否を返すことを、表の形で確かめる。テストの失敗は panic で表す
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
    use crate::proof::certificate::{
        BuiltinLemma, CertIx, CertificateNode, CertificateTree, CheckFailure, EqIx, EqNode,
        EqualityMode, Linear, LinearStep, Malformation, PreparedLeaf, RefIx, RefutationNode,
    };
    use crate::proof::steps::{NoRecord, ProofStop, StepUsage, with_meter};
    use crate::types::refine::{Comparison, ConName, Measure, Pred, Sort, Term, TermVar};
    use crate::types::scope;

    fn var(index: u32) -> Term {
        Term::Var(TermVar::Bound(index))
    }

    /// 局所の変数（`TermVar::Local`）。checker-cases.md の `x`・`y` はこちらである。
    fn local(binding: u32) -> Term {
        Term::Var(TermVar::Local(BindingId(binding)))
    }

    fn int(value: i128) -> Term {
        Term::Integer(value)
    }

    fn scale(coefficient: i128, term: Term) -> Term {
        Term::Scale(coefficient, Box::new(term))
    }

    fn measure(term: Term) -> Term {
        Term::Measure(Measure::ListLength, Box::new(term))
    }

    fn list(items: Vec<Option<Term>>) -> Term {
        Term::ListValue(items)
    }

    fn eq(left: Term, right: Term) -> Pred {
        Pred::Eq(left, right)
    }

    fn le(left: Term, right: Term) -> Pred {
        Pred::Le(left, right)
    }

    fn lt(left: Term, right: Term) -> Pred {
        Pred::Lt(left, right)
    }

    fn and(left: Pred, right: Pred) -> Pred {
        Pred::And(Box::new(left), Box::new(right))
    }

    fn or(left: Pred, right: Pred) -> Pred {
        Pred::Or(Box::new(left), Box::new(right))
    }

    fn not(pred: Pred) -> Pred {
        Pred::Not(Box::new(pred))
    }

    fn compare(sort: Sort, op: Comparison, left: Term, right: Term) -> Pred {
        Pred::Compare {
            sort,
            op,
            left,
            right,
        }
    }

    fn linear(coefficients: Vec<i128>, bound: i128) -> Linear {
        Linear {
            coefficients,
            bound,
        }
    }

    fn closed_leaf(predicate: Pred) -> PreparedLeaf {
        PreparedLeaf {
            predicate,
            lemma: BuiltinLemma::Closed,
            arguments: Vec::new(),
            references: Vec::new(),
        }
    }

    /// 対象の値が範囲に属する述語。
    fn member(value: Term) -> Pred {
        Pred::Member {
            kind: scope::Kind::Path,
            value,
            range: scope::Range::Top,
        }
    }

    /// データの値の構成子を調べる述語。
    fn constructor_is(value: Term, constructor: ConName) -> Pred {
        Pred::ConstructorIs { value, constructor }
    }

    /// データ型の局所の変数（`v`）。
    fn data_local(binding: u32) -> Term {
        local(binding)
    }

    /// 集合の snapshot の要素（鍵）の位置を持つ項。
    ///
    /// 整数の等号で要素の位置を書き換えられないことを、集合の snapshot で見る
    /// （checker-cases 行 48）。
    fn set_snapshot(item: Term) -> Term {
        Term::Measure(Measure::SetSize, Box::new(Term::SetValue(vec![Some(item)])))
    }

    /// 木の構築の結果を期待の形へ写す。
    fn observed_tree(result: Result<Result<CertificateTree, Malformation>, ProofStop>) -> Expected {
        match result {
            Ok(Ok(_)) => Expected::Accept,
            Ok(Err(reason)) => Expected::Malformed(reason),
            Err(stop) => Expected::Stopped(stop),
        }
    }

    fn string(text: &str) -> Term {
        Term::String(text.into())
    }

    /// 証明書の三つの配列から木を作る。子が先・一度だけ・全て届くの規則は
    /// `from_parts` が確かめる。
    fn build_tree(
        refutations: Vec<RefutationNode>,
        certificates: Vec<CertificateNode>,
        equalities: Vec<EqNode>,
        root: CertIx,
    ) -> CertificateTree {
        let (result, usage, _) = with_meter(u64::MAX, NoRecord, |meter| {
            CertificateTree::from_parts(refutations, certificates, equalities, root, meter)
        });
        assert_eq!(usage.reserved, 0, "木の予約数");
        result.expect("木の構築が止まった").expect("木の規則")
    }

    /// どちらの入口で検査するか。
    #[derive(Clone, Copy)]
    enum Entry {
        /// `CertificateKernel.check`（前提を分解してから渡す）。
        Kernel,
        /// `Certificate.check`（前提の列をそのまま受ける）。
        List,
        /// `CertificateTree::from_parts`（木の規則だけを確かめる）。
        Parts,
    }

    /// 期待する結果。
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Expected {
        Accept,
        Malformed(Malformation),
        Stopped(ProofStop),
    }

    /// 一つの入力で入口を走らせ、結果と使用数を返す。
    fn check(
        entry: Entry,
        premises: &[Pred],
        goal: &Pred,
        tree: &CertificateTree,
        limit: u64,
    ) -> (Result<(), CheckFailure>, StepUsage) {
        let (result, usage, _) = with_meter(limit, NoRecord, |meter| match entry {
            Entry::Kernel => check_certificate(premises, goal, tree, meter),
            Entry::List => check_certificate_list(premises, goal, tree, meter),
            // 木の規則は `from_parts` が自分で返すので、この入口では呼ばない。
            Entry::Parts => unreachable!("木の構築は from_parts で直接確かめる"),
        });
        (result, usage)
    }

    /// 結果を期待の形へ写す。
    fn observed(result: Result<(), CheckFailure>) -> Expected {
        match result {
            Ok(()) => Expected::Accept,
            Err(CheckFailure::Malformed(reason)) => Expected::Malformed(reason),
            Err(CheckFailure::Stopped(stop)) => Expected::Stopped(stop),
        }
    }

    /// 表の一行。`lean` は比べる Lean の宣言名と入口である。
    struct Row {
        name: &'static str,
        entry: Entry,
        lean: &'static str,
        premises: Vec<Pred>,
        goal: Pred,
        refutations: Vec<RefutationNode>,
        certificates: Vec<CertificateNode>,
        equalities: Vec<EqNode>,
        /// 根。`None` は根を置かない木（`MissingRoot` の行）。
        root: Option<CertIx>,
        expected: Expected,
    }

    /// `checker-cases.md` の一行。`case` は表の行の番号である。
    struct CaseRow {
        /// 表の行の番号。
        case: u32,
        name: &'static str,
        entry: Entry,
        /// 比べる Lean の宣言名と入口。
        lean: &'static str,
        premises: Vec<Pred>,
        goal: Pred,
        refutations: Vec<RefutationNode>,
        certificates: Vec<CertificateNode>,
        equalities: Vec<EqNode>,
        /// 根。`None` は根を置かない木（`MissingRoot` の行）。
        root: Option<CertIx>,
        /// steps の上限。`None` は 100,000。
        limit: Option<u64>,
        expected: Expected,
    }

    /// `twice` の形（三回の `consume`、一つの `derive`、一つの `closeLinear`）。
    fn combine_refutations(
        close_index: u32,
        terms: Vec<(u32, i128)>,
        expected: Linear,
    ) -> (Vec<RefutationNode>, RefIx) {
        let step = LinearStep::Combine { terms, expected };
        let refutations = vec![
            RefutationNode::CloseLinear(close_index),
            RefutationNode::Derive(step, RefIx(0)),
            RefutationNode::Consume(RefIx(1)),
            RefutationNode::Consume(RefIx(2)),
            RefutationNode::Consume(RefIx(3)),
        ];
        (refutations, RefIx(4))
    }

    /// `R/CertificateKernelExamples.lean` の `negativeLength` の反証。
    fn negative_length_refutations() -> (Vec<RefutationNode>, RefIx) {
        let leaf = PreparedLeaf {
            predicate: le(int(0), measure(var(0))),
            lemma: BuiltinLemma::MeasureNonnegative,
            arguments: vec![var(0)],
            references: Vec::new(),
        };
        let step = LinearStep::Combine {
            terms: vec![(0, 1), (1, 1)],
            expected: linear(vec![0, 0], -1),
        };
        let refutations = vec![
            RefutationNode::CloseLinear(2),
            RefutationNode::Derive(step, RefIx(0)),
            RefutationNode::Consume(RefIx(1)),
            RefutationNode::Builtin(Box::new(leaf), RefIx(2)),
            RefutationNode::DiscardTodo(RefIx(3)),
            RefutationNode::Consume(RefIx(4)),
            RefutationNode::Consume(RefIx(5)),
        ];
        (refutations, RefIx(6))
    }

    /// `R/CertificateKernelExamples.lean` と `R/ProofReplayExamples.lean` の行を、
    /// 行ごとの Lean の入口とともに比べる。
    ///
    /// linear・alteredLinear・measure・boolean は `CertificateKernel.check` の行として
    /// `check_certificate`、substitute と legacySix は `Certificate.check` の行として
    /// `check_certificate_list` で走らせる。accountedStop・accountedSuccess は計上器を
    /// 入力に取る `decide` の行なので、証明書だけを読むこの表の対象外とする。
    ///
    /// 表の行は Lean の例の受理・拒否に加えて、受理の条件を一つずつ落とすと落ちる
    /// 対照を持つ（Use・Leaf・Substitute の四条件・Consume の順と形・Cases の枝・
    /// Discard の空と子・Refute の正規化と鍵・二つの入口の分解・根の有無）。
    #[test]
    fn entries_match_lean_replay_rows() {
        // `CertificateKernelExamples.twice` と `badTwice`。
        let premise = le(var(0), int(5));
        let goal = le(scale(2, var(0)), int(10));
        let (twice_refutations, twice_root) =
            combine_refutations(2, vec![(0, 2), (1, 1)], linear(vec![0, 0], -1));
        let (bad_twice_refutations, bad_twice_root) =
            combine_refutations(2, vec![(0, 1), (1, 1)], linear(vec![0, 0], -1));
        let (negative_length_refutations, negative_length_root) = negative_length_refutations();

        // `CertificateKernelExamples.negativeLength` の結論と前提。
        let negative_goal = Pred::False;
        let negative_premise = lt(measure(var(0)), int(0));

        // `CertificateKernelExamples.booleanApart` と `booleanLeaf`。
        let boolean_apart = not(and(
            compare(Sort::Boolean, Comparison::Eq, var(0), Term::Boolean(true)),
            compare(Sort::Boolean, Comparison::Eq, var(0), Term::Boolean(false)),
        ));
        let boolean_leaf = PreparedLeaf {
            predicate: boolean_apart.clone(),
            lemma: BuiltinLemma::BooleanApart,
            arguments: vec![var(0)],
            references: Vec::new(),
        };
        // Lean の `CertificateKernel.check .truth (.compare …) (.leaf …) = false` の行。
        let compare_goal = compare(Sort::Boolean, Comparison::Eq, var(0), Term::Boolean(true));
        let compare_leaf = PreparedLeaf {
            predicate: compare_goal.clone(),
            lemma: BuiltinLemma::BooleanApart,
            arguments: vec![var(0)],
            references: Vec::new(),
        };

        // `CertificateKernelExamples.replacing`。
        let source = and(le(var(0), int(7)), lt(int(0), var(0)));
        let target = and(le(var(1), int(7)), lt(int(0), var(1)));
        let replacing = CertificateNode::Substitute {
            predicate: Box::new(source.clone()),
            left: Box::new(var(0)),
            right: Box::new(var(1)),
            eq: EqIx(0),
            proof: CertIx(0),
            mode: EqualityMode::Integer,
        };

        // `CertificateKernelExamples.legacySix.embed`（置換の mode は structural）。
        let legacy_certificates = vec![
            CertificateNode::Use(0),
            CertificateNode::Leaf(Box::new(closed_leaf(Pred::True))),
            CertificateNode::Substitute {
                predicate: Box::new(Pred::True),
                left: Box::new(int(1)),
                right: Box::new(int(1)),
                eq: EqIx(0),
                proof: CertIx(1),
                mode: EqualityMode::Structural,
            },
            CertificateNode::Cases(CertIx(0), CertIx(2)),
            CertificateNode::Discard(CertIx(3)),
            CertificateNode::Consume(CertIx(4)),
        ];
        let legacy_premises = vec![and(Pred::True, or(Pred::True, Pred::True))];
        // 先頭の `Consume` を外した、分解の後の前提に合う証明書。
        let decomposed = CertificateNode::Cases(CertIx(0), CertIx(2));

        // `LogicKernelExamples.combination` の反証。list の入口で前提が `And` のまま
        // 渡り、`.refute` が連言を組み直してから鍵を作ることを確かめる。
        let combination_refutations = vec![
            RefutationNode::CloseLinear(3),
            RefutationNode::Derive(
                LinearStep::Combine {
                    terms: vec![(0, 2), (1, 3), (2, 1)],
                    expected: linear(vec![0, 0, 0, 0], -1),
                },
                RefIx(0),
            ),
            RefutationNode::Consume(RefIx(1)),
            RefutationNode::Consume(RefIx(2)),
            RefutationNode::Consume(RefIx(3)),
            RefutationNode::Consume(RefIx(4)),
            RefutationNode::Consume(RefIx(5)),
        ];
        let combination_premise = and(le(var(0), int(3)), le(var(1), int(-2)));
        let combination_goal = le(
            Term::Add(Box::new(scale(2, var(0))), Box::new(scale(3, var(1)))),
            int(0),
        );

        // 行 46 の等号の不合格。`hyp` が `le` を参照する。
        let le_substitute = CertificateNode::Substitute {
            predicate: Box::new(le(int(0), var(0))),
            left: Box::new(var(0)),
            right: Box::new(var(1)),
            eq: EqIx(0),
            proof: CertIx(0),
            mode: EqualityMode::Integer,
        };
        // 行 47 の位置の不合格。列の要素は整数の等号で書き換えられない。
        let slot = || list(vec![Some(var(0))]);
        let list_substitute = CertificateNode::Substitute {
            predicate: Box::new(le(int(0), measure(slot()))),
            left: Box::new(var(0)),
            right: Box::new(var(1)),
            eq: EqIx(0),
            proof: CertIx(0),
            mode: EqualityMode::Integer,
        };
        // 受理される置換の子は `p.open t` を読む。子を `use 1` にすると `p.open t`
        // が前提の位置 1 と一致する。
        let child_substitute = CertificateNode::Substitute {
            predicate: Box::new(le(var(0), int(0))),
            left: Box::new(var(0)),
            right: Box::new(var(1)),
            eq: EqIx(0),
            proof: CertIx(0),
            mode: EqualityMode::Integer,
        };

        let rows = vec![
            // Lean の再生の行。
            Row {
                name: "linear",
                entry: Entry::Kernel,
                lean: "ProofReplayExamples.linear / CertificateKernel.check",
                premises: vec![premise.clone()],
                goal: goal.clone(),
                refutations: twice_refutations.clone(),
                certificates: vec![CertificateNode::Refute(twice_root)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                expected: Expected::Accept,
            },
            Row {
                name: "alteredLinear",
                entry: Entry::Kernel,
                lean: "ProofReplayExamples.alteredLinear / CertificateKernel.check",
                premises: vec![premise],
                goal,
                refutations: bad_twice_refutations,
                certificates: vec![CertificateNode::Refute(bad_twice_root)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                expected: Expected::Malformed(Malformation::ExpectedMismatch),
            },
            Row {
                name: "measure",
                entry: Entry::Kernel,
                lean: "ProofReplayExamples.measure / CertificateKernel.check",
                premises: vec![negative_premise],
                goal: negative_goal,
                refutations: negative_length_refutations,
                certificates: vec![CertificateNode::Refute(negative_length_root)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                expected: Expected::Accept,
            },
            Row {
                name: "boolean",
                entry: Entry::Kernel,
                lean: "ProofReplayExamples.boolean / CertificateKernel.check",
                premises: vec![Pred::True],
                goal: boolean_apart,
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Leaf(Box::new(boolean_leaf))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                expected: Expected::Accept,
            },
            Row {
                name: "substitute",
                entry: Entry::List,
                lean: "ProofReplayExamples.substitute / Certificate.check",
                premises: vec![eq(var(0), var(1)), source],
                goal: target,
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(1), replacing],
                equalities: vec![EqNode::Hyp(0)],
                root: Some(CertIx(1)),
                expected: Expected::Accept,
            },
            Row {
                name: "legacySix",
                entry: Entry::List,
                lean: "ProofReplayExamples.legacySix / Certificate.check",
                premises: legacy_premises.clone(),
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: legacy_certificates.clone(),
                equalities: vec![EqNode::Refl],
                root: Some(CertIx(5)),
                expected: Expected::Accept,
            },
            // 仮定の使用（Lean の `Certificate.check` の `.use`）。
            Row {
                name: "use_accepted",
                entry: Entry::List,
                lean: "Certificate.check の .use（Φ[i]? が some）",
                premises: vec![le(var(0), int(0))],
                goal: le(var(0), int(0)),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                expected: Expected::Accept,
            },
            Row {
                name: "use_out_of_range",
                entry: Entry::List,
                lean: "Certificate.check の .use（Φ[i]? が none）",
                premises: vec![le(var(0), int(0))],
                goal: le(var(0), int(0)),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(3)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                expected: Expected::Malformed(Malformation::ReferenceOutOfRange),
            },
            Row {
                name: "use_mismatch",
                entry: Entry::List,
                lean: "Certificate.check の .use（predEq が偽）",
                premises: vec![le(var(0), int(0))],
                goal: le(var(0), int(1)),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                expected: Expected::Malformed(Malformation::UsePredicateMismatch),
            },
            // 葉（Lean の `.leaf` の `predEq` と `checkRaw`）。
            Row {
                name: "leaf_goal_mismatch",
                entry: Entry::List,
                lean: "Certificate.check の .leaf（predEq が偽）",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Leaf(Box::new(closed_leaf(le(
                    var(0),
                    int(0),
                ))))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                expected: Expected::Malformed(Malformation::GoalMismatch),
            },
            Row {
                name: "leaf_raw_rejected",
                entry: Entry::Kernel,
                lean: "CertificateKernelExamples の `.leaf` が false の行",
                premises: vec![Pred::True],
                goal: compare_goal,
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Leaf(Box::new(compare_leaf))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                expected: Expected::Malformed(Malformation::LeafRejected),
            },
            // 置換の四つの条件（Lean の `.substitute`）。
            Row {
                name: "substitute_goal_mismatch",
                entry: Entry::List,
                lean: "Certificate.check の .substitute（predEq goal (p.open u)）",
                premises: vec![eq(var(0), var(1)), le(var(0), int(0))],
                goal: le(var(1), int(1)),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(1), le_substitute.clone()],
                equalities: vec![EqNode::Hyp(0)],
                root: Some(CertIx(1)),
                expected: Expected::Malformed(Malformation::GoalMismatch),
            },
            Row {
                name: "substitute_eq_rejected",
                entry: Entry::List,
                lean: "checker-cases 行 46 / EqProof.checkRaw の .hyp",
                premises: vec![le(var(0), var(1)), le(int(0), var(0))],
                goal: le(int(0), var(1)),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(1), le_substitute.clone()],
                equalities: vec![EqNode::Hyp(0)],
                root: Some(CertIx(1)),
                expected: Expected::Malformed(Malformation::EqProofRejected),
            },
            Row {
                name: "substitute_rewrite_position",
                entry: Entry::List,
                lean: "checker-cases 行 47 / RewritePosition の整数の位置",
                premises: vec![eq(var(0), var(1)), le(int(0), measure(slot()))],
                goal: le(int(0), measure(list(vec![Some(var(1))]))),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(1), list_substitute],
                equalities: vec![EqNode::Hyp(0)],
                root: Some(CertIx(1)),
                expected: Expected::Malformed(Malformation::RewritePosition),
            },
            Row {
                name: "substitute_child_rejected",
                entry: Entry::List,
                lean: "Certificate.check の .substitute（子の証明書）",
                premises: vec![eq(var(0), var(1)), le(var(0), int(0))],
                goal: le(var(1), int(0)),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0), child_substitute],
                equalities: vec![EqNode::Hyp(0)],
                root: Some(CertIx(1)),
                expected: Expected::Malformed(Malformation::UsePredicateMismatch),
            },
            // 連言の分解（Lean の `.consume` の `p::q::rest` の順）。
            Row {
                name: "consume_order",
                entry: Entry::List,
                lean: "Certificate.check の .consume（p::q::rest の順）",
                premises: vec![and(
                    and(le(var(0), int(0)), le(var(0), int(1))),
                    le(var(0), int(2)),
                )],
                goal: le(var(0), int(0)),
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Consume(CertIx(0)),
                    CertificateNode::Consume(CertIx(1)),
                ],
                equalities: Vec::new(),
                root: Some(CertIx(2)),
                expected: Expected::Accept,
            },
            Row {
                name: "consume_wrong_head",
                entry: Entry::List,
                lean: "Certificate.check の .consume（And でない先頭）",
                premises: vec![or(Pred::True, Pred::True)],
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0), CertificateNode::Consume(CertIx(0))],
                equalities: Vec::new(),
                root: Some(CertIx(1)),
                expected: Expected::Malformed(Malformation::WrongTodoShape),
            },
            Row {
                name: "consume_child_rejected",
                entry: Entry::List,
                lean: "Certificate.check の .consume（子の証明書）",
                premises: vec![and(Pred::False, Pred::True)],
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0), CertificateNode::Consume(CertIx(0))],
                equalities: Vec::new(),
                root: Some(CertIx(1)),
                expected: Expected::Malformed(Malformation::UsePredicateMismatch),
            },
            // 選言の分割（Lean の `.cases` の左 `p::rest` と右 `q::rest`）。
            Row {
                name: "cases_branches",
                entry: Entry::List,
                lean: "Certificate.check の .cases（左右の枝）",
                premises: vec![or(
                    le(var(0), int(0)),
                    and(le(int(0), var(0)), le(var(0), int(0))),
                )],
                goal: le(var(0), int(0)),
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Use(1),
                    CertificateNode::Consume(CertIx(1)),
                    CertificateNode::Cases(CertIx(0), CertIx(2)),
                ],
                equalities: Vec::new(),
                root: Some(CertIx(3)),
                expected: Expected::Accept,
            },
            Row {
                name: "cases_wrong_head",
                entry: Entry::List,
                lean: "Certificate.check の .cases（Or でない先頭）",
                premises: vec![and(Pred::True, Pred::True)],
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Use(1),
                    CertificateNode::Cases(CertIx(0), CertIx(1)),
                ],
                equalities: Vec::new(),
                root: Some(CertIx(2)),
                expected: Expected::Malformed(Malformation::WrongTodoShape),
            },
            Row {
                name: "cases_right_rejected",
                entry: Entry::List,
                lean: "Certificate.check の .cases（右の枝を調べる）",
                premises: vec![or(Pred::True, Pred::False)],
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Use(0),
                    CertificateNode::Cases(CertIx(0), CertIx(1)),
                ],
                equalities: Vec::new(),
                root: Some(CertIx(2)),
                expected: Expected::Malformed(Malformation::UsePredicateMismatch),
            },
            // 連言の先頭の破棄（Lean の `.discard` の `_::rest`）。
            Row {
                name: "discard_drops_head",
                entry: Entry::List,
                lean: "Certificate.check の .discard（先頭を落とす）",
                premises: vec![Pred::True, le(var(0), int(0))],
                goal: le(var(0), int(0)),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0), CertificateNode::Discard(CertIx(0))],
                equalities: Vec::new(),
                root: Some(CertIx(1)),
                expected: Expected::Accept,
            },
            Row {
                name: "discard_empty",
                entry: Entry::List,
                lean: "Certificate.check の .discard（空の列）",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0), CertificateNode::Discard(CertIx(0))],
                equalities: Vec::new(),
                root: Some(CertIx(1)),
                expected: Expected::Malformed(Malformation::WrongTodoShape),
            },
            Row {
                name: "discard_child_rejected",
                entry: Entry::List,
                lean: "Certificate.check の .discard（子の証明書）",
                premises: vec![Pred::False, le(var(0), int(1))],
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0), CertificateNode::Discard(CertIx(0))],
                equalities: Vec::new(),
                root: Some(CertIx(1)),
                expected: Expected::Malformed(Malformation::UsePredicateMismatch),
            },
            // 二つの入口（checker-cases 第9節）。
            Row {
                name: "kernel_legacySix_flattened",
                entry: Entry::Kernel,
                lean: "checker-cases 行 56 / CertificateKernel.check の conjuncts",
                premises: legacy_premises.clone(),
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: legacy_certificates,
                equalities: vec![EqNode::Refl],
                root: Some(CertIx(5)),
                expected: Expected::Malformed(Malformation::WrongTodoShape),
            },
            Row {
                name: "kernel_decomposed",
                entry: Entry::Kernel,
                lean: "checker-cases 行 57 / 分解の後の前提に合う証明書",
                premises: legacy_premises,
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Leaf(Box::new(closed_leaf(Pred::True))),
                    CertificateNode::Substitute {
                        predicate: Box::new(Pred::True),
                        left: Box::new(int(1)),
                        right: Box::new(int(1)),
                        eq: EqIx(0),
                        proof: CertIx(1),
                        mode: EqualityMode::Structural,
                    },
                    decomposed,
                ],
                equalities: vec![EqNode::Refl],
                root: Some(CertIx(3)),
                expected: Expected::Accept,
            },
            Row {
                name: "kernel_flattens_conjunction",
                entry: Entry::Kernel,
                lean: "CertificateKernel.check の `p.conjuncts`",
                premises: vec![and(le(var(0), int(0)), le(var(0), int(1)))],
                goal: le(var(0), int(0)),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                expected: Expected::Accept,
            },
            Row {
                name: "list_keeps_conjunction",
                entry: Entry::List,
                lean: "Certificate.check の前提の列（分解しない）",
                premises: vec![and(le(var(0), int(0)), le(var(0), int(1)))],
                goal: le(var(0), int(0)),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                expected: Expected::Malformed(Malformation::UsePredicateMismatch),
            },
            // 根の有無（Lean の帰納型では根の無い証明書を表せない）。
            Row {
                name: "missing_root_list",
                entry: Entry::List,
                lean: "checker-cases 行 13 / 根を置かない木",
                premises: vec![le(var(0), int(0))],
                goal: le(var(0), int(0)),
                refutations: Vec::new(),
                certificates: Vec::new(),
                equalities: Vec::new(),
                root: None,
                expected: Expected::Malformed(Malformation::MissingRoot),
            },
            Row {
                name: "missing_root_kernel",
                entry: Entry::Kernel,
                lean: "checker-cases 行 13 / 根を置かない木",
                premises: vec![le(var(0), int(0))],
                goal: le(var(0), int(0)),
                refutations: Vec::new(),
                certificates: Vec::new(),
                equalities: Vec::new(),
                root: None,
                expected: Expected::Malformed(Malformation::MissingRoot),
            },
            Row {
                name: "refute_list_rebuilds_conjunction",
                entry: Entry::List,
                lean: "LogicKernelExamples.combination / Certificate.check の .refute",
                premises: vec![combination_premise],
                goal: combination_goal,
                refutations: combination_refutations,
                certificates: vec![CertificateNode::Refute(RefIx(6))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                expected: Expected::Accept,
            },
            Row {
                name: "refute_rebuild_drops_truth",
                entry: Entry::List,
                lean: "Conjunction.lean の `Pred.conjuncts` / Certificate.check の .refute",
                premises: vec![Pred::True, le(int(0), int(-1))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Consume(RefIx(0)),
                    RefutationNode::Consume(RefIx(1)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(2))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                expected: Expected::Accept,
            },
        ];

        for row in rows {
            let tree = match row.root {
                None => CertificateTree::new(),
                Some(root) => build_tree(row.refutations, row.certificates, row.equalities, root),
            };
            let (result, _) = check(row.entry, &row.premises, &row.goal, &tree, 100_000);
            assert_eq!(
                observed(result),
                row.expected,
                "{}（Lean: {}）",
                row.name,
                row.lean
            );
        }
    }

    /// 二つの入口が前提を分解するかどうかで結果を変えることを確かめる。
    ///
    /// `legacySix` は `Certificate.check` の行としては受理され、
    /// `CertificateKernel.check` の行としては最初の `Consume` が分解の後の
    /// `Or` に当たるので `WrongTodoShape` になる。分解の後の前提に合う証明書は
    /// カーネルの入口でも受理される。
    #[test]
    fn public_entry_flattens_premises() {
        let premise = and(Pred::True, or(Pred::True, Pred::True));
        let legacy = build_tree(
            Vec::new(),
            vec![
                CertificateNode::Use(0),
                CertificateNode::Leaf(Box::new(closed_leaf(Pred::True))),
                CertificateNode::Substitute {
                    predicate: Box::new(Pred::True),
                    left: Box::new(int(1)),
                    right: Box::new(int(1)),
                    eq: EqIx(0),
                    proof: CertIx(1),
                    mode: EqualityMode::Structural,
                },
                CertificateNode::Cases(CertIx(0), CertIx(2)),
                CertificateNode::Discard(CertIx(3)),
                CertificateNode::Consume(CertIx(4)),
            ],
            vec![EqNode::Refl],
            CertIx(5),
        );
        let decomposed = build_tree(
            Vec::new(),
            vec![
                CertificateNode::Use(0),
                CertificateNode::Leaf(Box::new(closed_leaf(Pred::True))),
                CertificateNode::Substitute {
                    predicate: Box::new(Pred::True),
                    left: Box::new(int(1)),
                    right: Box::new(int(1)),
                    eq: EqIx(0),
                    proof: CertIx(1),
                    mode: EqualityMode::Structural,
                },
                CertificateNode::Cases(CertIx(0), CertIx(2)),
            ],
            vec![EqNode::Refl],
            CertIx(3),
        );

        let (list_result, _) = check(
            Entry::List,
            std::slice::from_ref(&premise),
            &Pred::True,
            &legacy,
            100_000,
        );
        assert_eq!(observed(list_result), Expected::Accept, "list の legacySix");

        let (kernel_result, _) = check(
            Entry::Kernel,
            std::slice::from_ref(&premise),
            &Pred::True,
            &legacy,
            100_000,
        );
        assert_eq!(
            observed(kernel_result),
            Expected::Malformed(Malformation::WrongTodoShape),
            "kernel の legacySix（前提は conjuncts で分解される）"
        );

        let (decomposed_result, _) = check(
            Entry::Kernel,
            std::slice::from_ref(&premise),
            &Pred::True,
            &decomposed,
            100_000,
        );
        assert_eq!(
            observed(decomposed_result),
            Expected::Accept,
            "kernel の分解の後の証明書"
        );

        // 分解の後の列を直接受ける入口でも、同じ証明書が受理される。
        let flat = vec![or(Pred::True, Pred::True)];
        let (flat_result, _) = check(Entry::List, &flat, &Pred::True, &decomposed, 100_000);
        assert_eq!(observed(flat_result), Expected::Accept, "list の分解の後");
    }

    /// 計上の停止を `Malformed` と混ぜないことを確かめる。
    ///
    /// 正しい証明書を上限 0 で走らせると `Stopped(StepsExhausted)` になり、
    /// `Malformed` にはならない。上限を使用数より 1 小さくしても同じ理由で止まる。
    /// 逆に、規則に合わない証明書は上限が十分なら `Malformed` になり、`Stopped` に
    /// ならない。
    #[test]
    fn steps_exhausted_is_not_malformed() {
        let premise = le(var(0), int(5));
        let goal = le(scale(2, var(0)), int(10));
        let (refutations, root) =
            combine_refutations(2, vec![(0, 2), (1, 1)], linear(vec![0, 0], -1));
        let tree = build_tree(
            refutations,
            vec![CertificateNode::Refute(root)],
            Vec::new(),
            CertIx(0),
        );

        let (unlimited, usage) = check(
            Entry::Kernel,
            std::slice::from_ref(&premise),
            &goal,
            &tree,
            u64::MAX,
        );
        assert_eq!(observed(unlimited), Expected::Accept, "上限なしの受理");
        assert!(usage.used > 0, "使用数が 0 でない");

        let (zero, _) = check(
            Entry::Kernel,
            std::slice::from_ref(&premise),
            &goal,
            &tree,
            0,
        );
        assert_eq!(
            observed(zero),
            Expected::Stopped(ProofStop::StepsExhausted),
            "上限 0 の停止"
        );

        if let Some(short) = usage.used.checked_sub(1) {
            let (stopped, _) = check(
                Entry::Kernel,
                std::slice::from_ref(&premise),
                &goal,
                &tree,
                short,
            );
            assert_eq!(
                observed(stopped),
                Expected::Stopped(ProofStop::StepsExhausted),
                "使用数より 1 小さい上限の停止"
            );
        }

        // 規則に合わない証明書は、上限が十分なら `Malformed` で止まる。
        let wrong = build_tree(
            Vec::new(),
            vec![CertificateNode::Use(9)],
            Vec::new(),
            CertIx(0),
        );
        let (malformed, _) = check(
            Entry::List,
            std::slice::from_ref(&premise),
            &premise,
            &wrong,
            100_000,
        );
        assert_eq!(
            observed(malformed),
            Expected::Malformed(Malformation::ReferenceOutOfRange),
            "不正は Malformed"
        );
    }

    /// `x = x` の証拠を、`Hyp(position)` を `count` 回読む `Trans` の鎖にする。
    ///
    /// 各段の右の子に `Hyp(position)` を置くので、検査器が `Hyp` を読む回数は
    /// `count` になる。`x` は局所の変数 0 である。
    fn repeated_hyp_equalities(position: u32, count: u32) -> (Vec<EqNode>, EqIx) {
        let mut nodes = vec![EqNode::Hyp(position)];
        for step in 1..count {
            nodes.push(EqNode::Hyp(position));
            nodes.push(EqNode::Trans {
                middle: local(0),
                left: EqIx(2 * step - 2),
                right: EqIx(2 * step - 1),
            });
        }
        (nodes, EqIx(2 * count - 2))
    }

    /// 前提 `[0 ≤ x, (x = x) × (premise_count - 1)]` と、`x = x` を
    /// `Hyp(premise_count - 1)` で `hyp_count` 回読む置換の証明書を作る。
    fn repeated_hyp_tree(premise_count: u32, hyp_count: u32) -> (Vec<Pred>, Pred, CertificateTree) {
        let x = local(0);
        let goal = le(int(0), x.clone());
        let mut premises = Vec::new();
        premises.push(le(int(0), x.clone()));
        premises.extend((1..premise_count).map(|_| eq(x.clone(), x.clone())));
        let (equalities, eq_root) = repeated_hyp_equalities(premise_count - 1, hyp_count);
        let tree = build_tree(
            Vec::new(),
            vec![
                CertificateNode::Use(0),
                CertificateNode::Substitute {
                    predicate: Box::new(le(int(0), var(0))),
                    left: Box::new(x.clone()),
                    right: Box::new(x),
                    eq: eq_root,
                    proof: CertIx(0),
                    mode: EqualityMode::Integer,
                },
            ],
            equalities,
            CertIx(1),
        );
        (premises, goal, tree)
    }

    /// 置換の `Hyp` の読み出しが、前提の数を `Hyp` ごとに辿らないことを確かめる。
    ///
    /// 前提 1,001 個・`Hyp` 1,000 個の使用数が、両者の和に比例する範囲に収まる。
    /// `Hyp` ごとに鎖を先頭から辿る実装では約 1,006,000 になる。
    #[test]
    fn substitute_hyp_cost_grows_with_premises_and_hypotheses() {
        let premise_count = 1_001;
        let hyp_count = 1_000;
        let (premises, goal, tree) = repeated_hyp_tree(premise_count, hyp_count);
        let (result, usage) = check(Entry::List, &premises, &goal, &tree, u64::MAX);
        assert_eq!(observed(result), Expected::Accept, "置換の受理");
        let input = u64::from(premise_count) + u64::from(hyp_count);
        assert!(
            usage.used <= 8 * input,
            "使用数 {} が前提 {} と Hyp {} の和の 8 倍を超える",
            usage.used,
            premise_count,
            hyp_count
        );
    }

    /// 置換の `Hyp` の読み出しで上限が尽きたとき、停止を拒否に変えない。
    ///
    /// 表の外の対照（`checker-cases.md` の表は変えない）。上限なしの使用数から
    /// 鎖の節の数を引くと、鎖を辿る途中で尽きる。`Stopped(StepsExhausted)` を
    /// 期待し、`Malformed(EqProofRejected)` にしない。
    #[test]
    fn substitute_hyp_stop_is_not_rejection() {
        let premise_count = 257;
        let (premises, goal, tree) = repeated_hyp_tree(premise_count, 1);
        let (result, usage) = check(Entry::List, &premises, &goal, &tree, u64::MAX);
        assert_eq!(observed(result), Expected::Accept, "上限なしの受理");
        let limit = usage.used.saturating_sub(u64::from(premise_count));
        assert!(limit > 0, "上限が 0 でない");
        let (stopped, _) = check(Entry::List, &premises, &goal, &tree, limit);
        assert_eq!(
            observed(stopped),
            Expected::Stopped(ProofStop::StepsExhausted),
            "鎖を辿る途中で尽きた上限"
        );
    }

    /// `checker-cases.md` の検査器の表（66 行）を、行ごとの入口で確かめる。
    ///
    /// 行 1〜12 は `CertificateTree::from_parts` の木の規則、行 13〜57・59〜67 は
    /// `check_certificate`（Lean の `CertificateKernel.check`）と
    /// `check_certificate_list`（Lean の `Certificate.check`）の raw の検査である。
    /// 表の外の行 58（`decide` の問い合わせの sort）は検査器の表に置かない。
    /// 行ごとの Lean の宣言名と入口は `lean` の欄に書く。
    ///
    /// 受理の条件を一つずつ落とすと落ちる対照を含む（表の「期待」の列）。
    #[test]
    fn rejects_malformed_certificates() {
        let x = local(0);
        let y = local(1);
        // path の対象の sort の局所の変数（行 63 の `pa`）。
        let pa = local(3);

        // 行 26〜28 の共通の反証。四回の consume の後に一つの combine と
        // closeLinear(2) を読む。
        let combine_rows = |step: LinearStep| -> (Vec<RefutationNode>, RefIx) {
            let refutations = vec![
                RefutationNode::CloseLinear(2),
                RefutationNode::Derive(step, RefIx(0)),
                RefutationNode::Consume(RefIx(1)),
                RefutationNode::Consume(RefIx(2)),
                RefutationNode::Consume(RefIx(3)),
                RefutationNode::Consume(RefIx(4)),
            ];
            (refutations, RefIx(5))
        };
        // 行 30〜33 の共通の反証。二回の consume の後に round を読む。
        let round_rows = |step: LinearStep| -> (Vec<RefutationNode>, RefIx) {
            let refutations = vec![
                RefutationNode::CloseLinear(0),
                RefutationNode::Derive(step, RefIx(0)),
                RefutationNode::Consume(RefIx(1)),
                RefutationNode::Consume(RefIx(2)),
            ];
            (refutations, RefIx(3))
        };
        // 行 34・52・53 の共通の反証。`2·x = 1` の二つの丸めと結合で閉じる。
        let equality_rows = || -> (Vec<RefutationNode>, RefIx) {
            let refutations = vec![
                RefutationNode::CloseLinear(4),
                RefutationNode::Derive(
                    LinearStep::Combine {
                        terms: vec![(2, 1), (3, 1)],
                        expected: linear(vec![0], -1),
                    },
                    RefIx(0),
                ),
                RefutationNode::Derive(
                    LinearStep::Round {
                        source: 1,
                        divisor: 2,
                        expected: linear(vec![-1], -1),
                    },
                    RefIx(1),
                ),
                RefutationNode::Derive(
                    LinearStep::Round {
                        source: 0,
                        divisor: 2,
                        expected: linear(vec![1], 0),
                    },
                    RefIx(2),
                ),
                RefutationNode::Consume(RefIx(3)),
                RefutationNode::Consume(RefIx(4)),
                RefutationNode::Consume(RefIx(5)),
                RefutationNode::Consume(RefIx(6)),
            ];
            (refutations, RefIx(7))
        };

        // 行 34 の使用数を先に測り、行 53 の上限をその一つ手前にする。
        let (probe_refutations, probe_root) = equality_rows();
        let probe = build_tree(
            probe_refutations,
            vec![CertificateNode::Refute(probe_root)],
            Vec::new(),
            CertIx(0),
        );
        let (probe_result, probe_usage) = check(
            Entry::Kernel,
            &[eq(scale(2, x.clone()), int(1))],
            &Pred::False,
            &probe,
            u64::MAX,
        );
        assert_eq!(
            observed(probe_result),
            Expected::Accept,
            "行 34 の使用数の基準"
        );
        let one_below_row_34 = probe_usage.used.saturating_sub(1);

        // 行 54 とその対照の共通の入力。左の枝では `-x ≤ i128::MIN + 1` と
        // `x ≤ -1` を結合して `0 ≤ i128::MIN` を作り、閉じる。上端を直接
        // `i128::MIN` にする述語は正規化の途中で保存幅を外れるので、二つの
        // 事実の結合で作る（checker-cases 行 54）。
        let split_cut_premises = || {
            vec![
                le(scale(-1, x.clone()), int(i128::MIN + 1)),
                le(x.clone(), int(-1)),
            ]
        };
        // 行 54 の反証。四回の consume の後、左の枝で前提の二つの事実を結合して
        // 閉じ、右の枝は先頭の事実が線形の矛盾でないことを見る。左の閉鎖を cut の
        // 値に依存させないので、同じ証明書を対照の cut にも使える。
        let split_cut_rows = |cut: i128| -> (Vec<RefutationNode>, RefIx) {
            let refutations = vec![
                RefutationNode::CloseLinear(3),
                RefutationNode::Derive(
                    LinearStep::Combine {
                        terms: vec![(0, 1), (1, 1)],
                        expected: linear(vec![0, 0], i128::MIN),
                    },
                    RefIx(0),
                ),
                RefutationNode::CloseLinear(0),
                RefutationNode::Split {
                    key: 0,
                    cut,
                    left: RefIx(1),
                    right: RefIx(2),
                },
                RefutationNode::Consume(RefIx(3)),
                RefutationNode::Consume(RefIx(4)),
                RefutationNode::Consume(RefIx(5)),
                RefutationNode::Consume(RefIx(6)),
            ];
            (refutations, RefIx(7))
        };

        let rows = vec![
            // 1. 配列の形（木の規則）。子の番号・一度だけの参照・届く節・
            // 配列をまたぐ参照・根の有無を、from_parts の入口で確かめる。
            CaseRow {
                case: 1,
                name: "parts_forward_refutation",
                entry: Entry::Parts,
                lean: "Refutation は帰納型で循環を表せない",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: vec![RefutationNode::Consume(RefIx(0))],
                certificates: Vec::new(),
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::ForwardChild),
            },
            CaseRow {
                case: 2,
                name: "parts_future_refutation",
                entry: Entry::Parts,
                lean: "Refutation は帰納型（後ろの節を子にできない）",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: vec![RefutationNode::Cases(RefIx(1), RefIx(0))],
                certificates: Vec::new(),
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::ForwardChild),
            },
            CaseRow {
                case: 3,
                name: "parts_forward_certificate",
                entry: Entry::Parts,
                lean: "Certificate は帰納型（循環を表せない）",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Consume(CertIx(0))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::ForwardChild),
            },
            CaseRow {
                case: 4,
                name: "parts_forward_equality",
                entry: Entry::Parts,
                lean: "EqProof は帰納型（循環を表せない）",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: Vec::new(),
                equalities: vec![EqNode::Symm(EqIx(0))],
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::ForwardChild),
            },
            CaseRow {
                case: 5,
                name: "parts_shared_certificate",
                entry: Entry::Parts,
                lean: "木では同じ部分木を二つの位置に置いても別の節",
                premises: vec![or(le(x.clone(), int(0)), le(int(1), x.clone()))],
                goal: le(x.clone(), int(0)),
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Cases(CertIx(0), CertIx(0)),
                ],
                equalities: Vec::new(),
                root: Some(CertIx(1)),
                limit: None,
                expected: Expected::Malformed(Malformation::SharedChild),
            },
            CaseRow {
                case: 6,
                name: "parts_shared_equality",
                entry: Entry::Parts,
                lean: "木では同じ等号の節を二つの位置に置けない",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: Vec::new(),
                equalities: vec![
                    EqNode::Refl,
                    EqNode::Trans {
                        middle: x.clone(),
                        left: EqIx(0),
                        right: EqIx(0),
                    },
                ],
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::SharedChild),
            },
            CaseRow {
                case: 7,
                name: "parts_shared_refutation",
                entry: Entry::Parts,
                lean: "木では同じ反証の節を二つの位置に置けない",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Cases(RefIx(0), RefIx(0)),
                ],
                certificates: Vec::new(),
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::SharedChild),
            },
            CaseRow {
                case: 8,
                name: "parts_unreachable_certificate",
                entry: Entry::Parts,
                lean: "木の節は全て根から届く",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0), CertificateNode::Use(0)],
                equalities: Vec::new(),
                root: Some(CertIx(1)),
                limit: None,
                expected: Expected::Malformed(Malformation::UnreachableNode),
            },
            CaseRow {
                case: 9,
                name: "parts_cross_reference_refutation",
                entry: Entry::Parts,
                lean: "帰納型では配列をまたぐ範囲外を表せない",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Refute(RefIx(3))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::CrossReferenceOutOfRange),
            },
            CaseRow {
                case: 10,
                name: "parts_cross_reference_equality",
                entry: Entry::Parts,
                lean: "帰納型では配列をまたぐ範囲外を表せない",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Substitute {
                        predicate: Box::new(le(x.clone(), int(0))),
                        left: Box::new(x.clone()),
                        right: Box::new(y.clone()),
                        eq: EqIx(5),
                        proof: CertIx(0),
                        mode: EqualityMode::Integer,
                    },
                ],
                equalities: Vec::new(),
                root: Some(CertIx(1)),
                limit: None,
                expected: Expected::Malformed(Malformation::CrossReferenceOutOfRange),
            },
            CaseRow {
                case: 11,
                name: "parts_shared_equality_across_nodes",
                entry: Entry::Parts,
                lean: "同じ等号の節を二つの置換で使い回せない",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Use(0),
                    CertificateNode::Substitute {
                        predicate: Box::new(le(x.clone(), int(0))),
                        left: Box::new(x.clone()),
                        right: Box::new(y.clone()),
                        eq: EqIx(0),
                        proof: CertIx(0),
                        mode: EqualityMode::Integer,
                    },
                    CertificateNode::Substitute {
                        predicate: Box::new(le(x.clone(), int(0))),
                        left: Box::new(x.clone()),
                        right: Box::new(y.clone()),
                        eq: EqIx(0),
                        proof: CertIx(1),
                        mode: EqualityMode::Integer,
                    },
                    CertificateNode::Cases(CertIx(2), CertIx(3)),
                ],
                equalities: vec![EqNode::Refl],
                root: Some(CertIx(4)),
                limit: None,
                expected: Expected::Malformed(Malformation::SharedChild),
            },
            CaseRow {
                case: 12,
                name: "parts_missing_root",
                entry: Entry::Parts,
                lean: "木では根の無い証明書を表せない",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0)],
                equalities: Vec::new(),
                root: Some(CertIx(5)),
                limit: None,
                expected: Expected::Malformed(Malformation::MissingRoot),
            },
            // 13. 根を置かない木。
            CaseRow {
                case: 13,
                name: "kernel_missing_root",
                entry: Entry::Kernel,
                lean: "checker-cases 行 13 / CertificateKernel.check の根",
                premises: vec![le(x.clone(), int(0))],
                goal: le(x.clone(), int(0)),
                refutations: Vec::new(),
                certificates: Vec::new(),
                equalities: Vec::new(),
                root: None,
                limit: None,
                expected: Expected::Malformed(Malformation::MissingRoot),
            },
            // 2. 仮定の使用。
            CaseRow {
                case: 14,
                name: "list_use_out_of_range",
                entry: Entry::List,
                lean: "Certificate.check の .use（Φ[i]? が none）",
                premises: vec![le(x.clone(), int(0))],
                goal: le(x.clone(), int(0)),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(3)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::ReferenceOutOfRange),
            },
            CaseRow {
                case: 15,
                name: "list_use_mismatch",
                entry: Entry::List,
                lean: "Certificate.check の .use（predEq が偽）",
                premises: vec![le(x.clone(), int(0))],
                goal: le(x.clone(), int(1)),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::UsePredicateMismatch),
            },
            CaseRow {
                case: 16,
                name: "list_use_accepted",
                entry: Entry::List,
                lean: "Certificate.check の .use（Φ[i]? が some）",
                premises: vec![le(x.clone(), int(0))],
                goal: le(x.clone(), int(0)),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Use(0)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Accept,
            },
            // 3. 反証の枝。
            CaseRow {
                case: 17,
                name: "kernel_consume_on_or",
                entry: Entry::Kernel,
                lean: "CertificateKernel.consume の _ => false",
                premises: vec![or(le(x.clone(), int(0)), le(y.clone(), int(0)))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Consume(RefIx(0)),
                    RefutationNode::Consume(RefIx(1)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(2))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::WrongTodoShape),
            },
            CaseRow {
                case: 18,
                name: "kernel_cases_on_linear",
                entry: Entry::Kernel,
                lean: "CertificateKernel.cases の _ => false",
                premises: vec![le(x.clone(), int(0))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Cases(RefIx(0), RefIx(1)),
                    RefutationNode::Consume(RefIx(2)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(3))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::WrongTodoShape),
            },
            CaseRow {
                case: 19,
                name: "kernel_cases_right_branch",
                entry: Entry::Kernel,
                lean: "CertificateKernel.cases の left && right",
                premises: vec![or(le(int(0), int(-1)), le(x.clone(), int(5)))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Consume(RefIx(0)),
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Consume(RefIx(2)),
                    RefutationNode::Cases(RefIx(1), RefIx(3)),
                    RefutationNode::Consume(RefIx(4)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(5))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::NotContradiction),
            },
            CaseRow {
                case: 20,
                name: "kernel_cases_sibling_reference",
                entry: Entry::Kernel,
                lean: "CertificateKernel.cases の兄弟の枝は元の facts から始まる",
                premises: vec![or(le(int(0), int(-1)), le(x.clone(), int(0)))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Consume(RefIx(0)),
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Cases(RefIx(1), RefIx(2)),
                    RefutationNode::Consume(RefIx(3)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(4))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::FactOutOfRange),
            },
            CaseRow {
                case: 21,
                name: "kernel_close_linear_future_fact",
                entry: Entry::Kernel,
                lean: "CertificateKernel.closeLinear の facts[i]? が none",
                premises: vec![le(x.clone(), int(0))],
                goal: Pred::False,
                refutations: vec![RefutationNode::CloseLinear(5)],
                certificates: vec![CertificateNode::Refute(RefIx(0))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::FactOutOfRange),
            },
            CaseRow {
                case: 22,
                name: "list_discard_todo_empty",
                entry: Entry::List,
                lean: "CertificateKernel.discardTodo の [] => false",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::DiscardTodo(RefIx(0)),
                    RefutationNode::DiscardTodo(RefIx(1)),
                    RefutationNode::Consume(RefIx(2)),
                    RefutationNode::Consume(RefIx(3)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(4))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::EmptyTodo),
            },
            CaseRow {
                case: 23,
                name: "kernel_discard_fact_out_of_range",
                entry: Entry::Kernel,
                lean: "CertificateKernel.discardFact の i < facts.length",
                premises: vec![le(x.clone(), int(0))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::DiscardFact(4, RefIx(0)),
                    RefutationNode::Consume(RefIx(1)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(2))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::FactOutOfRange),
            },
            CaseRow {
                case: 24,
                name: "kernel_discard_fact_old_index",
                entry: Entry::Kernel,
                lean: "CertificateKernel.discardFact は facts.eraseIdx i を子へ渡す",
                premises: vec![le(int(0), int(-1)), le(x.clone(), int(0))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(1),
                    RefutationNode::DiscardFact(0, RefIx(0)),
                    RefutationNode::Consume(RefIx(1)),
                    RefutationNode::Consume(RefIx(2)),
                    RefutationNode::Consume(RefIx(3)),
                    RefutationNode::Consume(RefIx(4)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(5))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::FactOutOfRange),
            },
            CaseRow {
                case: 25,
                name: "kernel_discard_fact_shifted_index",
                entry: Entry::Kernel,
                lean: "CertificateKernel.discardFact の削除の後の番号",
                premises: vec![le(int(0), int(-1)), le(x.clone(), int(0))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::DiscardFact(1, RefIx(0)),
                    RefutationNode::Consume(RefIx(1)),
                    RefutationNode::Consume(RefIx(2)),
                    RefutationNode::Consume(RefIx(3)),
                    RefutationNode::Consume(RefIx(4)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(5))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Accept,
            },
            // 4. 線形の導出。
            CaseRow {
                case: 26,
                name: "kernel_combine_negative_multiplier",
                entry: Entry::Kernel,
                lean: "LinearCombination.linearCombination の 0 ≤ k",
                premises: vec![le(x.clone(), int(0)), le(int(1), x.clone())],
                goal: Pred::False,
                refutations: combine_rows(LinearStep::Combine {
                    terms: vec![(0, -1), (1, 1)],
                    expected: linear(vec![0, 0], -1),
                })
                .0,
                certificates: vec![CertificateNode::Refute(
                    combine_rows(LinearStep::Combine {
                        terms: vec![(0, -1), (1, 1)],
                        expected: linear(vec![0, 0], -1),
                    })
                    .1,
                )],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::NegativeMultiplier),
            },
            CaseRow {
                case: 27,
                name: "kernel_combine_expected_bound",
                entry: Entry::Kernel,
                lean: "LinearStep.check・ProofReplayExamples.alteredLinear",
                premises: vec![le(x.clone(), int(0)), le(int(1), x.clone())],
                goal: Pred::False,
                refutations: combine_rows(LinearStep::Combine {
                    terms: vec![(0, 1), (1, 1)],
                    expected: linear(vec![0, 0], 0),
                })
                .0,
                certificates: vec![CertificateNode::Refute(
                    combine_rows(LinearStep::Combine {
                        terms: vec![(0, 1), (1, 1)],
                        expected: linear(vec![0, 0], 0),
                    })
                    .1,
                )],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::ExpectedMismatch),
            },
            CaseRow {
                case: 28,
                name: "kernel_combine_width",
                entry: Entry::Kernel,
                lean: "LinearCombination.linearCombination の長さの条件",
                premises: vec![le(x.clone(), int(0)), le(int(1), x.clone())],
                goal: Pred::False,
                refutations: combine_rows(LinearStep::Combine {
                    terms: vec![(0, 1), (1, 1)],
                    expected: linear(vec![0, 0, 0], -1),
                })
                .0,
                certificates: vec![CertificateNode::Refute(
                    combine_rows(LinearStep::Combine {
                        terms: vec![(0, 1), (1, 1)],
                        expected: linear(vec![0, 0, 0], -1),
                    })
                    .1,
                )],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::LengthMismatch),
            },
            CaseRow {
                case: 29,
                name: "kernel_combine_literal_fact",
                entry: Entry::Kernel,
                lean: "NNF.linear? が none の腕",
                premises: vec![le(x.clone(), int(0)), member(x.clone())],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Derive(
                        LinearStep::Combine {
                            terms: vec![(1, 1)],
                            expected: linear(vec![0], 0),
                        },
                        RefIx(0),
                    ),
                    RefutationNode::Consume(RefIx(1)),
                    RefutationNode::Consume(RefIx(2)),
                    RefutationNode::Consume(RefIx(3)),
                    RefutationNode::Consume(RefIx(4)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(5))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::WrongFactKind),
            },
            CaseRow {
                case: 30,
                name: "kernel_round_zero_divisor",
                entry: Entry::Kernel,
                lean: "LinearStep.check の 0 < d",
                premises: vec![le(scale(2, x.clone()), int(1))],
                goal: Pred::False,
                refutations: round_rows(LinearStep::Round {
                    source: 0,
                    divisor: 0,
                    expected: linear(vec![1], 0),
                })
                .0,
                certificates: vec![CertificateNode::Refute(
                    round_rows(LinearStep::Round {
                        source: 0,
                        divisor: 0,
                        expected: linear(vec![1], 0),
                    })
                    .1,
                )],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::NonPositiveDivisor),
            },
            CaseRow {
                case: 31,
                name: "kernel_round_negative_divisor",
                entry: Entry::Kernel,
                lean: "LinearStep.check の 0 < d",
                premises: vec![le(scale(2, x.clone()), int(1))],
                goal: Pred::False,
                refutations: round_rows(LinearStep::Round {
                    source: 0,
                    divisor: -2,
                    expected: linear(vec![1], 0),
                })
                .0,
                certificates: vec![CertificateNode::Refute(
                    round_rows(LinearStep::Round {
                        source: 0,
                        divisor: -2,
                        expected: linear(vec![1], 0),
                    })
                    .1,
                )],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::NonPositiveDivisor),
            },
            CaseRow {
                case: 32,
                name: "kernel_round_not_divisible",
                entry: Entry::Kernel,
                lean: "LinearStep.check の係数の整除の条件",
                premises: vec![le(scale(3, x.clone()), int(1))],
                goal: Pred::False,
                refutations: round_rows(LinearStep::Round {
                    source: 0,
                    divisor: 2,
                    expected: linear(vec![1], 0),
                })
                .0,
                certificates: vec![CertificateNode::Refute(
                    round_rows(LinearStep::Round {
                        source: 0,
                        divisor: 2,
                        expected: linear(vec![1], 0),
                    })
                    .1,
                )],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::BadRounding),
            },
            CaseRow {
                case: 33,
                name: "kernel_round_toward_zero",
                entry: Entry::Kernel,
                lean: "LinearStep.check の expected.bound = source.bound / d",
                premises: vec![le(scale(2, x.clone()), int(-3))],
                goal: Pred::False,
                refutations: round_rows(LinearStep::Round {
                    source: 0,
                    divisor: 2,
                    expected: linear(vec![1], -1),
                })
                .0,
                certificates: vec![CertificateNode::Refute(
                    round_rows(LinearStep::Round {
                        source: 0,
                        divisor: 2,
                        expected: linear(vec![1], -1),
                    })
                    .1,
                )],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::BadRounding),
            },
            CaseRow {
                case: 34,
                name: "kernel_round_and_combine_accepted",
                entry: Entry::Kernel,
                lean: "LogicKernelExamples.odd_equality_rejected の正しい丸めの対照",
                premises: vec![eq(scale(2, x.clone()), int(1))],
                goal: Pred::False,
                refutations: equality_rows().0,
                certificates: vec![CertificateNode::Refute(equality_rows().1)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Accept,
            },
            // 5. 分枝と閉鎖。
            CaseRow {
                case: 35,
                name: "kernel_split_key_out_of_range",
                entry: Entry::Kernel,
                lean: "CertificateKernel.split の keys[key]? が none",
                premises: vec![le(x.clone(), int(0))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Split {
                        key: 7,
                        cut: 0,
                        left: RefIx(0),
                        right: RefIx(1),
                    },
                    RefutationNode::Consume(RefIx(2)),
                    RefutationNode::Consume(RefIx(3)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(4))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::KeyOutOfRange),
            },
            CaseRow {
                case: 36,
                name: "kernel_split_right_branch",
                entry: Entry::Kernel,
                lean: "CertificateKernel.split の left && right",
                premises: vec![
                    le(int(1), scale(2, x.clone())),
                    le(scale(2, x.clone()), int(1)),
                ],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(3),
                    RefutationNode::Derive(
                        LinearStep::Combine {
                            terms: vec![(0, 1), (2, 2)],
                            expected: linear(vec![0, 0], -1),
                        },
                        RefIx(0),
                    ),
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Split {
                        key: 0,
                        cut: 0,
                        left: RefIx(1),
                        right: RefIx(2),
                    },
                    RefutationNode::Consume(RefIx(3)),
                    RefutationNode::Consume(RefIx(4)),
                    RefutationNode::Consume(RefIx(5)),
                    RefutationNode::Consume(RefIx(6)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(7))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::NotContradiction),
            },
            CaseRow {
                case: 37,
                name: "kernel_close_linear_nonzero",
                entry: Entry::Kernel,
                lean: "CertificateKernel.closeLinear の全係数 0",
                premises: vec![le(x.clone(), int(-1))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Consume(RefIx(0)),
                    RefutationNode::Consume(RefIx(1)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(2))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::NotContradiction),
            },
            CaseRow {
                case: 38,
                name: "kernel_close_linear_nonnegative_bound",
                entry: Entry::Kernel,
                lean: "CertificateKernel.closeLinear の bound < 0",
                premises: vec![le(int(0), int(3))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Consume(RefIx(0)),
                    RefutationNode::Consume(RefIx(1)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(2))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::NotContradiction),
            },
            CaseRow {
                case: 39,
                name: "kernel_close_atom_mismatch",
                entry: Entry::Kernel,
                lean: "CertificateKernel.closeAtom の predEq p q",
                premises: vec![member(x.clone()), not(member(y.clone()))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseAtom {
                        positive: 0,
                        negative: 1,
                    },
                    RefutationNode::Consume(RefIx(0)),
                    RefutationNode::Consume(RefIx(1)),
                    RefutationNode::Consume(RefIx(2)),
                    RefutationNode::Consume(RefIx(3)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(4))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::AtomMismatch),
            },
            CaseRow {
                case: 40,
                name: "kernel_close_atom_same_sign",
                entry: Entry::Kernel,
                lean: "CertificateKernel.closeAtom の符号の条件",
                premises: vec![member(x.clone()), member(x.clone())],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseAtom {
                        positive: 0,
                        negative: 1,
                    },
                    RefutationNode::Consume(RefIx(0)),
                    RefutationNode::Consume(RefIx(1)),
                    RefutationNode::Consume(RefIx(2)),
                    RefutationNode::Consume(RefIx(3)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(4))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::WrongFactKind),
            },
            CaseRow {
                case: 41,
                name: "kernel_close_atom_accepted",
                entry: Entry::Kernel,
                lean: "CertificateKernel.closeAtom の対照",
                premises: vec![member(x.clone()), not(member(x.clone()))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseAtom {
                        positive: 0,
                        negative: 1,
                    },
                    RefutationNode::Consume(RefIx(0)),
                    RefutationNode::Consume(RefIx(1)),
                    RefutationNode::Consume(RefIx(2)),
                    RefutationNode::Consume(RefIx(3)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(4))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Accept,
            },
            // 6. 登録済みの論理補題。
            CaseRow {
                case: 42,
                name: "kernel_builtin_wrong_candidate",
                entry: Entry::Kernel,
                lean: "BuiltinLogicExamples.alteredLeaves",
                premises: vec![le(measure(x.clone()), int(-1))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Builtin(
                        Box::new(PreparedLeaf {
                            predicate: le(int(1), measure(x.clone())),
                            lemma: BuiltinLemma::MeasureNonnegative,
                            arguments: vec![x.clone()],
                            references: Vec::new(),
                        }),
                        RefIx(0),
                    ),
                    RefutationNode::Consume(RefIx(1)),
                    RefutationNode::Consume(RefIx(2)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(3))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::LeafRejected),
            },
            CaseRow {
                case: 43,
                name: "kernel_builtin_references_not_empty",
                entry: Entry::Kernel,
                lean: "PreparedLeaf.checkRaw の一般の腕の l.references.isEmpty",
                premises: vec![le(measure(x.clone()), int(-1))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Builtin(
                        Box::new(PreparedLeaf {
                            predicate: le(int(0), measure(x.clone())),
                            lemma: BuiltinLemma::MeasureNonnegative,
                            arguments: vec![x.clone()],
                            references: vec![0],
                        }),
                        RefIx(0),
                    ),
                    RefutationNode::Consume(RefIx(1)),
                    RefutationNode::Consume(RefIx(2)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(3))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::LeafRejected),
            },
            CaseRow {
                case: 44,
                name: "kernel_builtin_accepted",
                entry: Entry::Kernel,
                lean: "BuiltinSchema.registry の measureNonnegative の行",
                premises: vec![le(measure(x.clone()), int(-1))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(2),
                    RefutationNode::Derive(
                        LinearStep::Combine {
                            terms: vec![(0, 1), (1, 1)],
                            expected: linear(vec![0, 0], -1),
                        },
                        RefIx(0),
                    ),
                    RefutationNode::Consume(RefIx(1)),
                    RefutationNode::Builtin(
                        Box::new(PreparedLeaf {
                            predicate: le(int(0), measure(x.clone())),
                            lemma: BuiltinLemma::MeasureNonnegative,
                            arguments: vec![x.clone()],
                            references: Vec::new(),
                        }),
                        RefIx(2),
                    ),
                    RefutationNode::Consume(RefIx(3)),
                    RefutationNode::Consume(RefIx(4)),
                ],
                certificates: vec![CertificateNode::Refute(RefIx(5))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Accept,
            },
            CaseRow {
                case: 45,
                name: "list_closed_leaf_unused_arguments",
                entry: Entry::List,
                lean: "PreparedLeaf.checkRaw の .closed の腕（旧の成功を保つ）",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Leaf(Box::new(PreparedLeaf {
                    predicate: Pred::True,
                    lemma: BuiltinLemma::Closed,
                    arguments: vec![x.clone()],
                    references: vec![7],
                }))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Accept,
            },
            // 7. 等号の証拠と置換。
            CaseRow {
                case: 46,
                name: "list_substitute_eq_hyp_is_le",
                entry: Entry::List,
                lean: "EqProof.checkRaw の .hyp は some (.eq a b) だけ",
                premises: vec![le(x.clone(), y.clone()), le(int(0), x.clone())],
                goal: le(int(0), y.clone()),
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(1),
                    CertificateNode::Substitute {
                        predicate: Box::new(le(int(0), var(0))),
                        left: Box::new(x.clone()),
                        right: Box::new(y.clone()),
                        eq: EqIx(0),
                        proof: CertIx(0),
                        mode: EqualityMode::Integer,
                    },
                ],
                equalities: vec![EqNode::Hyp(0)],
                root: Some(CertIx(1)),
                limit: None,
                expected: Expected::Malformed(Malformation::EqProofRejected),
            },
            CaseRow {
                case: 47,
                name: "list_substitute_list_position",
                entry: Entry::List,
                lean: "RewritePosition の整数の位置",
                premises: vec![
                    eq(x.clone(), y.clone()),
                    le(int(0), measure(list(vec![Some(x.clone())]))),
                ],
                goal: le(int(0), measure(list(vec![Some(y.clone())]))),
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(1),
                    CertificateNode::Substitute {
                        predicate: Box::new(le(int(0), measure(list(vec![Some(var(0))])))),
                        left: Box::new(x.clone()),
                        right: Box::new(y.clone()),
                        eq: EqIx(0),
                        proof: CertIx(0),
                        mode: EqualityMode::Integer,
                    },
                ],
                equalities: vec![EqNode::Hyp(0)],
                root: Some(CertIx(1)),
                limit: None,
                expected: Expected::Malformed(Malformation::RewritePosition),
            },
            CaseRow {
                case: 48,
                name: "list_substitute_set_snapshot_position",
                entry: Entry::List,
                lean: "EqCertificateExamples の Set の snapshot の反例",
                premises: vec![
                    eq(x.clone(), y.clone()),
                    le(int(0), set_snapshot(x.clone())),
                ],
                goal: le(int(0), set_snapshot(y.clone())),
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(1),
                    CertificateNode::Substitute {
                        predicate: Box::new(le(int(0), set_snapshot(var(0)))),
                        left: Box::new(x.clone()),
                        right: Box::new(y.clone()),
                        eq: EqIx(0),
                        proof: CertIx(0),
                        mode: EqualityMode::Integer,
                    },
                ],
                equalities: vec![EqNode::Hyp(0)],
                root: Some(CertIx(1)),
                limit: None,
                expected: Expected::Malformed(Malformation::RewritePosition),
            },
            CaseRow {
                case: 49,
                name: "list_substitute_goal_mismatch",
                entry: Entry::List,
                lean: "Certificate.check の .substitute の predEq goal (p.open u)",
                premises: vec![eq(x.clone(), y.clone()), le(x.clone(), int(0))],
                goal: le(y.clone(), int(1)),
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(1),
                    CertificateNode::Substitute {
                        predicate: Box::new(le(var(0), int(0))),
                        left: Box::new(x.clone()),
                        right: Box::new(y.clone()),
                        eq: EqIx(0),
                        proof: CertIx(0),
                        mode: EqualityMode::Integer,
                    },
                ],
                equalities: vec![EqNode::Hyp(0)],
                root: Some(CertIx(1)),
                limit: None,
                expected: Expected::Malformed(Malformation::GoalMismatch),
            },
            CaseRow {
                case: 50,
                name: "list_substitute_accepted",
                entry: Entry::List,
                lean: "Certificate.check の .substitute の対照",
                premises: vec![eq(x.clone(), y.clone()), le(x.clone(), int(0))],
                goal: le(y.clone(), int(0)),
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(1),
                    CertificateNode::Substitute {
                        predicate: Box::new(le(var(0), int(0))),
                        left: Box::new(x.clone()),
                        right: Box::new(y.clone()),
                        eq: EqIx(0),
                        proof: CertIx(0),
                        mode: EqualityMode::Integer,
                    },
                ],
                equalities: vec![EqNode::Hyp(0)],
                root: Some(CertIx(1)),
                limit: None,
                expected: Expected::Accept,
            },
            CaseRow {
                case: 51,
                name: "list_substitute_boolean_equality",
                entry: Entry::List,
                lean: "EqProof.checkRaw の .refl（raw は受理する）",
                premises: Vec::new(),
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Leaf(Box::new(closed_leaf(Pred::True))),
                    CertificateNode::Substitute {
                        predicate: Box::new(Pred::True),
                        left: Box::new(Term::Boolean(true)),
                        right: Box::new(Term::Boolean(true)),
                        eq: EqIx(0),
                        proof: CertIx(0),
                        mode: EqualityMode::Integer,
                    },
                ],
                equalities: vec![EqNode::Refl],
                root: Some(CertIx(1)),
                limit: None,
                expected: Expected::Accept,
            },
            // 8. steps と表現外。
            CaseRow {
                case: 52,
                name: "kernel_steps_limit_zero",
                entry: Entry::Kernel,
                lean: "ProofReplayExamples の steps・accountedStop",
                premises: vec![eq(scale(2, x.clone()), int(1))],
                goal: Pred::False,
                refutations: equality_rows().0,
                certificates: vec![CertificateNode::Refute(equality_rows().1)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: Some(0),
                expected: Expected::Stopped(ProofStop::StepsExhausted),
            },
            CaseRow {
                case: 53,
                name: "kernel_steps_one_below_usage",
                entry: Entry::Kernel,
                lean: "checkAccounted_stopped",
                premises: vec![eq(scale(2, x.clone()), int(1))],
                goal: Pred::False,
                refutations: equality_rows().0,
                certificates: vec![CertificateNode::Refute(equality_rows().1)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: Some(one_below_row_34),
                expected: Expected::Stopped(ProofStop::StepsExhausted),
            },
            // 行 54。左の枝の事実 `x ≤ i128::MAX` を足した後、`-x ≤ i128::MIN + 1`
            // と `x ≤ -1` を結合して `0 ≤ i128::MIN` を作り、左の枝を閉じる。
            // 右の枝の `cut + 1` は保存幅を外れるので、`SplitRight` の計算で
            // `S(CoefficientRepresentation)` に止まる。
            CaseRow {
                case: 54,
                name: "kernel_split_cut_overflow",
                entry: Entry::Kernel,
                lean: "CoefficientModel.save・storeCoefficient",
                premises: split_cut_premises(),
                goal: Pred::False,
                refutations: split_cut_rows(i128::MAX).0,
                certificates: vec![CertificateNode::Refute(split_cut_rows(i128::MAX).1)],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Stopped(ProofStop::CoefficientRepresentation),
            },
            // 9. 二つの入口。
            CaseRow {
                case: 55,
                name: "list_legacy_six",
                entry: Entry::List,
                lean: "CertificateKernelExamples.legacySix / Certificate.check",
                premises: vec![and(Pred::True, or(Pred::True, Pred::True))],
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Leaf(Box::new(closed_leaf(Pred::True))),
                    CertificateNode::Substitute {
                        predicate: Box::new(Pred::True),
                        left: Box::new(int(1)),
                        right: Box::new(int(1)),
                        eq: EqIx(0),
                        proof: CertIx(1),
                        mode: EqualityMode::Structural,
                    },
                    CertificateNode::Cases(CertIx(0), CertIx(2)),
                    CertificateNode::Discard(CertIx(3)),
                    CertificateNode::Consume(CertIx(4)),
                ],
                equalities: vec![EqNode::Refl],
                root: Some(CertIx(5)),
                limit: None,
                expected: Expected::Accept,
            },
            CaseRow {
                case: 56,
                name: "kernel_legacy_six_flattened",
                entry: Entry::Kernel,
                lean: "CertificateKernel.check は p.conjuncts を渡す",
                premises: vec![and(Pred::True, or(Pred::True, Pred::True))],
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Leaf(Box::new(closed_leaf(Pred::True))),
                    CertificateNode::Substitute {
                        predicate: Box::new(Pred::True),
                        left: Box::new(int(1)),
                        right: Box::new(int(1)),
                        eq: EqIx(0),
                        proof: CertIx(1),
                        mode: EqualityMode::Structural,
                    },
                    CertificateNode::Cases(CertIx(0), CertIx(2)),
                    CertificateNode::Discard(CertIx(3)),
                    CertificateNode::Consume(CertIx(4)),
                ],
                equalities: vec![EqNode::Refl],
                root: Some(CertIx(5)),
                limit: None,
                expected: Expected::Malformed(Malformation::WrongTodoShape),
            },
            CaseRow {
                case: 57,
                name: "kernel_legacy_six_decomposed",
                entry: Entry::Kernel,
                lean: "CertificateKernel.check の分解の後の対照",
                premises: vec![and(Pred::True, or(Pred::True, Pred::True))],
                goal: Pred::True,
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Leaf(Box::new(closed_leaf(Pred::True))),
                    CertificateNode::Substitute {
                        predicate: Box::new(Pred::True),
                        left: Box::new(int(1)),
                        right: Box::new(int(1)),
                        eq: EqIx(0),
                        proof: CertIx(1),
                        mode: EqualityMode::Structural,
                    },
                    CertificateNode::Cases(CertIx(0), CertIx(2)),
                ],
                equalities: vec![EqNode::Refl],
                root: Some(CertIx(3)),
                limit: None,
                expected: Expected::Accept,
            },
            // 11. 構成子の名前（行 58 は decide の行なので置かない）。
            CaseRow {
                case: 59,
                name: "list_same_observation_data",
                entry: Entry::List,
                lean: "BuiltinSchema.candidates の .sameObservation（observationAtom の .data）",
                premises: Vec::new(),
                goal: or(
                    not(constructor_is(data_local(7), ConName::empty())),
                    constructor_is(data_local(7), ConName::empty()),
                ),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Leaf(Box::new(PreparedLeaf {
                    predicate: or(
                        not(constructor_is(data_local(7), ConName::empty())),
                        constructor_is(data_local(7), ConName::empty()),
                    ),
                    lemma: BuiltinLemma::SameObservation,
                    arguments: vec![data_local(7), data_local(7)],
                    references: Vec::new(),
                }))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Accept,
            },
            CaseRow {
                case: 60,
                name: "list_constructor_apart",
                entry: Entry::List,
                lean: "BuiltinSchema.candidates の .constructorApart（c ≠ d）",
                premises: Vec::new(),
                goal: not(and(
                    constructor_is(data_local(7), ConName::from_text("#12")),
                    constructor_is(data_local(7), ConName::from_text("#13")),
                )),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Leaf(Box::new(PreparedLeaf {
                    predicate: not(and(
                        constructor_is(data_local(7), ConName::from_text("#12")),
                        constructor_is(data_local(7), ConName::from_text("#13")),
                    )),
                    lemma: BuiltinLemma::ConstructorApart,
                    arguments: vec![data_local(7), string("#12"), string("#13")],
                    references: Vec::new(),
                }))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Accept,
            },
            CaseRow {
                case: 61,
                name: "list_constructor_apart_same_name",
                entry: Entry::List,
                lean: "BuiltinSchema.candidates の .constructorApart（c = d は候補が空）",
                premises: Vec::new(),
                goal: not(and(
                    constructor_is(data_local(7), ConName::from_text("#12")),
                    constructor_is(data_local(7), ConName::from_text("#12")),
                )),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Leaf(Box::new(PreparedLeaf {
                    predicate: not(and(
                        constructor_is(data_local(7), ConName::from_text("#12")),
                        constructor_is(data_local(7), ConName::from_text("#12")),
                    )),
                    lemma: BuiltinLemma::ConstructorApart,
                    arguments: vec![data_local(7), string("#12"), string("#12")],
                    references: Vec::new(),
                }))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Malformed(Malformation::LeafRejected),
            },
            CaseRow {
                case: 62,
                name: "list_constructor_apart_arbitrary_names",
                entry: Entry::List,
                lean: "BuiltinSchema.candidates の .constructorApart（任意の字面）",
                premises: Vec::new(),
                goal: not(and(
                    constructor_is(data_local(7), ConName::from_text("A")),
                    constructor_is(data_local(7), ConName::from_text("B")),
                )),
                refutations: Vec::new(),
                certificates: vec![CertificateNode::Leaf(Box::new(PreparedLeaf {
                    predicate: not(and(
                        constructor_is(data_local(7), ConName::from_text("A")),
                        constructor_is(data_local(7), ConName::from_text("B")),
                    )),
                    lemma: BuiltinLemma::ConstructorApart,
                    arguments: vec![data_local(7), string("A"), string("B")],
                    references: Vec::new(),
                }))],
                equalities: Vec::new(),
                root: Some(CertIx(0)),
                limit: None,
                expected: Expected::Accept,
            },
            // 12. 入れ子の節が読む位置。葉はその位置の現在の前提を読む。
            CaseRow {
                case: 63,
                name: "list_leaf_reads_current_premises",
                entry: Entry::List,
                lean: "Certificate.check の .leaf はその位置の Φ[i]? を checkRaw に渡す",
                premises: vec![member(pa.clone()), le(int(0), int(1))],
                goal: member(pa.clone()),
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Leaf(Box::new(PreparedLeaf {
                        predicate: member(pa.clone()),
                        lemma: BuiltinLemma::SameObservation,
                        arguments: vec![pa.clone(), pa.clone()],
                        references: vec![0],
                    })),
                    CertificateNode::Discard(CertIx(0)),
                ],
                equalities: Vec::new(),
                root: Some(CertIx(1)),
                limit: None,
                expected: Expected::Malformed(Malformation::LeafRejected),
            },
            CaseRow {
                case: 64,
                name: "list_substitute_hyp_reads_current_premises",
                entry: Entry::List,
                lean: "EqProof.checkRaw の .hyp はその位置の Φ[i]? を読む",
                premises: vec![
                    eq(x.clone(), y.clone()),
                    le(int(0), int(1)),
                    le(int(0), x.clone()),
                ],
                goal: le(int(0), y.clone()),
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(1),
                    CertificateNode::Substitute {
                        predicate: Box::new(le(int(0), var(0))),
                        left: Box::new(x.clone()),
                        right: Box::new(y.clone()),
                        eq: EqIx(0),
                        proof: CertIx(0),
                        mode: EqualityMode::Integer,
                    },
                    CertificateNode::Discard(CertIx(1)),
                ],
                equalities: vec![EqNode::Hyp(0)],
                root: Some(CertIx(2)),
                limit: None,
                expected: Expected::Malformed(Malformation::EqProofRejected),
            },
            CaseRow {
                case: 65,
                name: "list_refute_reads_current_premises",
                entry: Entry::List,
                lean: "Certificate.check の .refute はその位置の前提を組み直す",
                premises: vec![le(int(0), int(-1)), le(x.clone(), int(0))],
                goal: Pred::False,
                refutations: vec![
                    RefutationNode::CloseLinear(0),
                    RefutationNode::Consume(RefIx(0)),
                    RefutationNode::Consume(RefIx(1)),
                    RefutationNode::Consume(RefIx(2)),
                ],
                certificates: vec![
                    CertificateNode::Refute(RefIx(3)),
                    CertificateNode::Discard(CertIx(0)),
                ],
                equalities: Vec::new(),
                root: Some(CertIx(1)),
                limit: None,
                expected: Expected::Malformed(Malformation::NotContradiction),
            },
            CaseRow {
                case: 66,
                name: "list_refute_negates_child_goal",
                entry: Entry::List,
                lean: ".refute は子へ渡した結論 p.open t を否定する",
                premises: vec![eq(x.clone(), y.clone()), le(int(0), x.clone())],
                goal: le(int(0), y.clone()),
                refutations: vec![
                    RefutationNode::CloseLinear(4),
                    RefutationNode::Derive(
                        LinearStep::Combine {
                            terms: vec![(2, 1), (3, 1)],
                            expected: linear(vec![0, 0, 0, 0], -1),
                        },
                        RefIx(0),
                    ),
                    RefutationNode::Consume(RefIx(1)),
                    RefutationNode::Consume(RefIx(2)),
                    RefutationNode::Consume(RefIx(3)),
                    RefutationNode::Consume(RefIx(4)),
                    RefutationNode::Consume(RefIx(5)),
                    RefutationNode::Consume(RefIx(6)),
                    RefutationNode::Consume(RefIx(7)),
                ],
                certificates: vec![
                    CertificateNode::Refute(RefIx(8)),
                    CertificateNode::Substitute {
                        predicate: Box::new(le(int(0), var(0))),
                        left: Box::new(x.clone()),
                        right: Box::new(y.clone()),
                        eq: EqIx(0),
                        proof: CertIx(0),
                        mode: EqualityMode::Integer,
                    },
                ],
                equalities: vec![EqNode::Hyp(0)],
                root: Some(CertIx(1)),
                limit: None,
                expected: Expected::Accept,
            },
            CaseRow {
                case: 67,
                name: "list_substitute_child_goal_opened",
                entry: Entry::List,
                lean: ".substitute の子の結論は p.open t",
                premises: vec![le(int(0), var(0)), eq(x.clone(), y.clone())],
                goal: le(int(0), y.clone()),
                refutations: Vec::new(),
                certificates: vec![
                    CertificateNode::Use(0),
                    CertificateNode::Substitute {
                        predicate: Box::new(le(int(0), var(0))),
                        left: Box::new(x.clone()),
                        right: Box::new(y.clone()),
                        eq: EqIx(0),
                        proof: CertIx(0),
                        mode: EqualityMode::Integer,
                    },
                ],
                equalities: vec![EqNode::Hyp(1)],
                root: Some(CertIx(1)),
                limit: None,
                expected: Expected::Malformed(Malformation::UsePredicateMismatch),
            },
        ];

        let cases: Vec<u32> = rows.iter().map(|row| row.case).collect();
        let expected_cases: Vec<u32> = (1..=57).chain(59..=67).collect();
        assert_eq!(cases, expected_cases, "checker-cases.md の行の番号");
        assert_eq!(rows.len(), 66, "checker-cases.md の検査器の表の行の数");

        for row in rows {
            let limit = row.limit.unwrap_or(100_000);
            let observed = match row.entry {
                Entry::Parts => {
                    let Some(root) = row.root else {
                        panic!("{}: from_parts の行に根が無い", row.name);
                    };
                    let (result, usage, _) = with_meter(limit, NoRecord, |meter| {
                        CertificateTree::from_parts(
                            row.refutations,
                            row.certificates,
                            row.equalities,
                            root,
                            meter,
                        )
                    });
                    assert_eq!(usage.reserved, 0, "{}: 木の予約数", row.name);
                    observed_tree(result)
                }
                entry @ (Entry::Kernel | Entry::List) => {
                    let tree = match row.root {
                        None => CertificateTree::new(),
                        Some(root) => {
                            build_tree(row.refutations, row.certificates, row.equalities, root)
                        }
                    };
                    let (result, _) = check(entry, &row.premises, &row.goal, &tree, limit);
                    observed(result)
                }
            };
            assert_eq!(
                observed, row.expected,
                "checker-cases 行 {} {}（Lean: {}）",
                row.case, row.name, row.lean
            );
        }

        // 表の外の対照。行 54 と同じ前提・同じ証明書で cut だけを
        // `i128::MAX - 1` にすると、`cut + 1` は保存幅に収まる。左の枝は同じく
        // 閉じ、右の枝は先頭の事実 `-x ≤ i128::MIN + 1` が線形の矛盾でないので
        // `M(NotContradiction)` になる（`S(CoefficientRepresentation)` ではない）。
        let (control_refutations, control_root) = split_cut_rows(i128::MAX - 1);
        let control = build_tree(
            control_refutations,
            vec![CertificateNode::Refute(control_root)],
            Vec::new(),
            CertIx(0),
        );
        let (control_result, _) = check(
            Entry::Kernel,
            &split_cut_premises(),
            &Pred::False,
            &control,
            100_000,
        );
        assert_eq!(
            observed(control_result),
            Expected::Malformed(Malformation::NotContradiction),
            "行 54 の対照（cut = i128::MAX - 1）"
        );
    }
}
