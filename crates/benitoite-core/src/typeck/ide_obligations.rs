//! コードの探索の検査（`benitoite ide`）だけが使う、篩の義務ごとの表示の表。
//!
//! 義務の行き先の位置の文（`argument `price` of `withTax``）を作るには、本体の検査の中だけにある表
//! （呼び出しの引数の位置、欄の位置、本体の定義の束縛）と名前の表が要る。そのため、本体の義務を判定した
//! 直後に、義務ごとに位置の文・求める条件・分かっている事実・反例を控える。判定はし直さない。求める条件と
//! 事実は、E0474 の注記と同じく、記録した義務（`RefineOutcome`）から前提を引き直して作る（設計書 02-10
//! 「Refinement decision diagnostics」）。証明できた義務は、判定に使った経路（値の項の経路か型の分解の経路か）
//! の葉から引き直す。
//!
//! 葉の無い義務（篩を忘れるだけの流れなど、判定が問い合わせをしなかった受理）は控えない。求める条件が無いからである。

use super::context::Body;
use super::infer::ReasonKind;
use super::refine_check::{self, RefineVerdict};
use super::text::{self, KnownFacts, RefinePosition, RequiredCondition};
use super::{ConditionRoute, RefineOutcome};
use crate::base::{BindingId, Span};
use crate::types::Ty;

/// 義務の判定の分類（`check --report=json` の `proofSteps.conditions` の名前のうち、判定の欄に使うもの）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IdeVerdict {
    Proved,
    Refuted,
    Unproved,
    StepsExceeded,
}

impl IdeVerdict {
    /// JSON とテキストの判定の名前。
    pub fn as_str(self) -> &'static str {
        match self {
            IdeVerdict::Proved => "proved",
            IdeVerdict::Refuted => "refuted",
            IdeVerdict::Unproved => "unproved",
            IdeVerdict::StepsExceeded => "stepsExceeded",
        }
    }
}

/// 分かっている事実。描けた事実の表示と、描けなかった事実（引数のスロットや名前の無い値を読む事実）の数。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct IdeFacts {
    pub shown: Vec<String>,
    pub hidden: usize,
}

/// 義務一つの表示。位置は全て、その義務を判定したプログラムのソースの範囲である。
#[derive(Clone, PartialEq, Debug)]
pub struct IdeObligation {
    /// 義務を持つ定義の束縛
    pub def: BindingId,
    /// 義務が生じた位置（`Reason` の範囲）
    pub span: Span,
    /// 義務の種類（[`obligation_kind`] の公開の名前）
    pub kind: &'static str,
    /// 行き先の位置の文（E0474 の位置の注記と同じ句）
    pub site: String,
    /// 判定。設計の四つの分類で表せない判定（固定幅の係数の表現の外、構造の分解の不一致、
    /// 問い合わせの失敗）は `None`（分からない）
    pub verdict: Option<IdeVerdict>,
    /// 求める条件の表示。名前で示せない値を読む条件は `None`
    pub requires: Option<String>,
    /// 分かっている事実。前提を引けなかったときは `None`
    pub known: Option<IdeFacts>,
    /// 反例の名前と値の組。反例の無い判定では `None`
    pub counterexample: Option<Vec<(String, String)>>,
}

/// 義務の種類の公開の名前（JSON の `kind`）。内部の事情の種類（`ReasonKind`）をそのまま出さず、篩の義務が
/// 生じる事情を固定の集合に写す（内部の事情の種類を整理しても JSON が変わらないように）。
///
/// 篩の義務（`refine_obligations` の項目）を積むのは、値の流れに義務を添える関数（`flow`・`flow_value`・
/// `flow_with_reason_value`・`argument_flow`）と、record の欄の義務と、合流の葉（出どころの義務の事情を写す）だけ
/// である。そのうち行き先に篩を持ちうる事情を名前に写す。条件と guard（`Boolean`）、`or die` の説明（`String`）、
/// `try` の `Show` の引数（篩を消した型）への流れは行き先に篩が無いので行にならず、`other` とする。
/// 等しさの制約・エフェクトの制約・型クラスの制約だけを作る事情は義務を積まないので、ここへ来ない。
pub(super) fn obligation_kind(kind: &ReasonKind) -> &'static str {
    match kind {
        ReasonKind::CallArg { .. } => "argument",
        ReasonKind::Return => "return",
        ReasonKind::RecordField { .. } => "field",
        ReasonKind::BindAnnotation => "bindAnnotation",
        ReasonKind::ConstValue => "constantAnnotation",
        ReasonKind::ListElement | ReasonKind::ListSpread => "listElement",
        ReasonKind::Operands { .. } => "operands",
        // 値が if・match の枝か handle の本体・節の値のどれかから来る（合流の出どころ）
        ReasonKind::IfBranches
        | ReasonKind::MatchArms
        | ReasonKind::HandleBody
        | ReasonKind::HandleClause => "branch",
        // record の更新の元の値、`resume` の値、行き先に篩の無い流れ
        ReasonKind::RecordBase
        | ReasonKind::Resume
        | ReasonKind::IfCondition
        | ReasonKind::MatchGuard
        | ReasonKind::DieMessage
        | ReasonKind::Try => "other",
        // 篩の義務を積まない事情（等しさ・エフェクト・型クラスの制約だけを作る）
        ReasonKind::ScopeResult
        | ReasonKind::Call
        | ReasonKind::IfNoElse
        | ReasonKind::Pattern
        | ReasonKind::Alternatives
        | ReasonKind::LambdaReturn
        | ReasonKind::LambdaUses
        | ReasonKind::FnBody
        | ReasonKind::FnUses
        | ReasonKind::ExprStmt
        | ReasonKind::Logic { .. }
        | ReasonKind::Operator { .. }
        | ReasonKind::Interp
        | ReasonKind::InterpFormat
        | ReasonKind::CallEffect
        | ReasonKind::BuiltinParam { .. }
        | ReasonKind::ParamBound { .. }
        | ReasonKind::ClassUse { .. }
        | ReasonKind::ImplSuper { .. }
        | ReasonKind::WithResource
        | ReasonKind::WithState
        | ReasonKind::LazyBody
        | ReasonKind::FailureType => "other",
    }
}

/// 判定に使った葉の、求める型・前提・依存列の引数の名前。
struct Leaf {
    goal: Option<Ty>,
    facts: Option<Vec<crate::types::refine::Pred>>,
    binders: Vec<String>,
}

impl<'a, 'd> Body<'a, 'd> {
    /// 判定した義務一つの表示を作る。`route` は判定に使った経路（自明な流れは `None`）、`leaves` は判定に使った
    /// 経路の判定した葉の数である。葉の無い受理は控えないので `None` を返す。
    pub(super) fn ide_obligation(
        &self,
        outcome: &RefineOutcome,
        verdict: &RefineVerdict,
        route: Option<ConditionRoute>,
        leaves: usize,
    ) -> Option<IdeObligation> {
        let variances = &self.decls.out.data_variances;
        let mut site = self.refine_site(&outcome.reason);
        let (judged, chosen, counterexample) = match verdict {
            RefineVerdict::Accepted { .. } => {
                if leaves == 0 {
                    return None;
                }
                let chosen = match route {
                    Some(ConditionRoute::Value) => value_route_leaves(outcome, variances),
                    Some(ConditionRoute::Type) | None => type_route_leaves(outcome, variances),
                };
                (Some(IdeVerdict::Proved), chosen, None)
            }
            RefineVerdict::NotProved {
                site: index,
                outcome: proof,
            } => {
                // E0474 の注記と同じく、拒否した葉の前提を引き直す（`Body::refuted_diagnostic`）
                let leaf = failing_leaf(outcome, variances, *index);
                let (path, _) = refine_check::failing_path(outcome, variances, *index);
                if text::path_is_flipped(&path) {
                    site.position = RefinePosition::Contravariant(Box::new(site.position));
                }
                use crate::proof::outcome::{Decision, UnknownReason};
                let (judged, assignment) = match &proof.decision {
                    Decision::Refuted(counterexample) => {
                        (Some(IdeVerdict::Refuted), Some(&counterexample.assignment))
                    }
                    Decision::Unproved(_) => (Some(IdeVerdict::Unproved), None),
                    Decision::Unknown(UnknownReason::StepsExhausted) => {
                        (Some(IdeVerdict::StepsExceeded), None)
                    }
                    // 固定幅の係数の表現の外（E0481）は、設計の四つの分類に無いので分からないとする
                    Decision::Unknown(UnknownReason::CoefficientRepresentation)
                    | Decision::Rejected(_)
                    | Decision::Proved { .. } => (None, None),
                };
                (judged, vec![leaf], assignment)
            }
            // 構造の分解の不一致（型の誤り）と問い合わせの失敗は判定の分類に無い。求める型だけを示す
            RefineVerdict::Mismatch(_) | RefineVerdict::QueryFailed(_) => (
                None,
                vec![Leaf {
                    goal: Some(outcome.to.clone()),
                    facts: None,
                    binders: Vec::new(),
                }],
                None,
            ),
        };
        // 葉が一枚でないときに示す、義務の文脈の事実
        let context_facts = (chosen.len() != 1)
            .then(|| super::refine_query::context_diagnostic_facts(outcome).ok())
            .flatten();
        let (requires, known, counterexample) = self.with_refine_names(|names| {
            let site_text = text::site_phrase(&site.position, names);
            match chosen.as_slice() {
                [leaf] => {
                    let condition = Self::refine_condition(
                        names,
                        leaf.goal.as_ref(),
                        leaf.facts.as_deref(),
                        &leaf.binders,
                    );
                    let pairs = counterexample.map(|assignment| {
                        text::counterexample_pairs(
                            assignment,
                            &condition.binder,
                            &condition.bounds,
                            names,
                        )
                    });
                    (
                        (required_text(&condition.required), site_text),
                        condition.facts.map(facts_of),
                        pairs,
                    )
                }
                // 葉が二つ以上の受理は、求める条件を行き先の型の全体で示し、事実は義務の文脈（外の文脈と前の引数）の
                // 事実だけを一度示す。葉ごとの前提は同じ文脈の事実を葉の数だけ含み、葉の自己（`v`）の事実は別の位置の
                // 値を指すので、葉ごとに並べると数が重なり、位置の違う `v` が混ざる
                _ => {
                    let condition = Self::refine_condition(
                        names,
                        Some(&outcome.to),
                        context_facts.as_deref(),
                        &[],
                    );
                    (
                        (Some(outcome.to.show(names)), site_text),
                        condition.facts.map(facts_of),
                        None,
                    )
                }
            }
        });
        let (requires, site_text) = requires;
        Some(IdeObligation {
            def: outcome.def,
            span: outcome.reason.span,
            kind: obligation_kind(&outcome.reason.kind),
            site: site_text,
            verdict: judged,
            requires,
            known,
            counterexample,
        })
    }
}

fn required_text(required: &RequiredCondition) -> Option<String> {
    match required {
        RequiredCondition::Predicate(text) | RequiredCondition::Type(text) => Some(text.clone()),
        RequiredCondition::Hidden => None,
    }
}

fn facts_of(facts: KnownFacts) -> IdeFacts {
    IdeFacts {
        shown: facts.shown,
        hidden: facts.hidden,
    }
}

/// 拒否した葉（`u32::MAX` は値の項の問い合わせ）。`Body::refuted_diagnostic` と同じ引き直し方である。
fn failing_leaf(
    outcome: &RefineOutcome,
    variances: &crate::base::BindingMap<Vec<crate::types::variance::Variance>>,
    index: u32,
) -> Leaf {
    if index == u32::MAX {
        return Leaf {
            goal: Some(outcome.to.clone()),
            facts: super::refine_query::value_diagnostic_facts(outcome)
                .ok()
                .flatten(),
            binders: Vec::new(),
        };
    }
    let (_, binders) = refine_check::failing_path(outcome, variances, index);
    match refine_check::failing_site(outcome, variances, index) {
        Some(leaf) => Leaf {
            facts: super::refine_query::site_diagnostic_facts(outcome, &leaf).ok(),
            goal: Some(leaf.to),
            binders,
        },
        None => Leaf {
            goal: None,
            facts: None,
            binders,
        },
    }
}

/// 型の分解の経路の葉（`decompose(from, to)` の葉の全て）。
fn type_route_leaves(
    outcome: &RefineOutcome,
    variances: &crate::base::BindingMap<Vec<crate::types::variance::Variance>>,
) -> Vec<Leaf> {
    let traced = refine_check::trace(&outcome.from, &outcome.to, variances);
    let Ok(sites) = refine_check::decompose(&outcome.from, &outcome.to, variances) else {
        return Vec::new();
    };
    site_leaves(outcome, sites, &traced)
}

/// 値の項の経路の葉（基の型への分解の葉と、頂上の述語の値の項の問い合わせ）。
fn value_route_leaves(
    outcome: &RefineOutcome,
    variances: &crate::base::BindingMap<Vec<crate::types::variance::Variance>>,
) -> Vec<Leaf> {
    let Ty::Refined(target) = &outcome.to else {
        return type_route_leaves(outcome, variances);
    };
    let traced = refine_check::trace(&outcome.from, target.base(), variances);
    let mut leaves = match refine_check::decompose(&outcome.from, target.base(), variances) {
        Ok(sites) => site_leaves(outcome, sites, &traced),
        Err(_) => Vec::new(),
    };
    leaves.push(value_leaf(outcome));
    leaves
}

/// 値の項の経路の、頂上の述語の問い合わせの葉。問い合わせは行き先の述語を値で開いた形を問うので、前提に
/// 自己の値の事実が無い。求める条件は開く前の行き先の型で示すので、自己と値が等しいこと（`v = <値>`）を
/// 事実の先頭に補う（表示だけ。E0474 の注記と判定の前提は変えない）。値が名前で描けない項を含むときは、
/// 描けない事実として数える。
fn value_leaf(outcome: &RefineOutcome) -> Leaf {
    use crate::types::refine::{Pred, Term, TermVar};
    let mut facts = super::refine_query::value_diagnostic_facts(outcome)
        .ok()
        .flatten();
    if let (Some(facts), Some(value)) = (facts.as_mut(), outcome.value.as_ref()) {
        facts.insert(0, Pred::Eq(Term::Var(TermVar::Bound(0)), value.clone()));
    }
    Leaf {
        goal: Some(outcome.to.clone()),
        facts,
        binders: Vec::new(),
    }
}

fn site_leaves(
    outcome: &RefineOutcome,
    sites: Vec<refine_check::SubtypeSite>,
    traced: &refine_check::DecomposeTrace,
) -> Vec<Leaf> {
    sites
        .into_iter()
        .enumerate()
        .map(|(index, site)| Leaf {
            facts: super::refine_query::site_diagnostic_facts(outcome, &site).ok(),
            binders: traced.leaf_binders.get(index).cloned().unwrap_or_default(),
            goal: Some(site.to),
        })
        .collect()
}
