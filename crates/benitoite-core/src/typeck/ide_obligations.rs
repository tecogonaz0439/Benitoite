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
    /// 義務の種類（義務が生じた事情の種類の名前）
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

/// 事情の種類の名前（JSON の `kind`）。呼び出しの引数は `argument`、関数の結果は `result`、record の欄は
/// `field`、ほかは事情の種類の名前を小文字で始めたもの。
pub(super) fn reason_kind_name(kind: &ReasonKind) -> &'static str {
    match kind {
        ReasonKind::CallArg { .. } => "argument",
        ReasonKind::FnBody => "result",
        ReasonKind::RecordField { .. } => "field",
        ReasonKind::ScopeResult => "scopeResult",
        ReasonKind::Call => "call",
        ReasonKind::IfCondition => "ifCondition",
        ReasonKind::IfBranches => "ifBranches",
        ReasonKind::IfNoElse => "ifNoElse",
        ReasonKind::MatchArms => "matchArms",
        ReasonKind::MatchGuard => "matchGuard",
        ReasonKind::Pattern => "pattern",
        ReasonKind::Alternatives => "alternatives",
        ReasonKind::ListElement => "listElement",
        ReasonKind::ListSpread => "listSpread",
        ReasonKind::BindAnnotation => "bindAnnotation",
        ReasonKind::LambdaReturn => "lambdaReturn",
        ReasonKind::LambdaUses => "lambdaUses",
        ReasonKind::Return => "return",
        ReasonKind::FnUses => "functionUses",
        ReasonKind::ExprStmt => "expressionStatement",
        ReasonKind::Operands { .. } => "operands",
        ReasonKind::Logic { .. } => "logic",
        ReasonKind::Operator { .. } => "operator",
        ReasonKind::Interp => "interpolation",
        ReasonKind::InterpFormat => "interpolationFormat",
        ReasonKind::CallEffect => "callEffect",
        ReasonKind::BuiltinParam { .. } => "builtinParameter",
        ReasonKind::ParamBound { .. } => "parameterBound",
        ReasonKind::RecordBase => "recordUpdate",
        ReasonKind::ClassUse { .. } => "classUse",
        ReasonKind::ImplSuper { .. } => "implementationSuperclass",
        ReasonKind::Try => "try",
        ReasonKind::WithResource => "withResource",
        ReasonKind::WithState => "withState",
        ReasonKind::LazyBody => "lazyBody",
        ReasonKind::DieMessage => "dieMessage",
        ReasonKind::HandleBody => "handleBody",
        ReasonKind::HandleClause => "handleClause",
        ReasonKind::Resume => "resume",
        ReasonKind::ConstValue => "constantAnnotation",
        ReasonKind::FailureType => "failureType",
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
                // 葉が二つ以上の受理は、求める条件を行き先の型の全体で示し、葉ごとの事実を一つにまとめる
                leaves => {
                    let mut known = Some(IdeFacts::default());
                    for leaf in leaves {
                        let condition = Self::refine_condition(
                            names,
                            leaf.goal.as_ref(),
                            leaf.facts.as_deref(),
                            &leaf.binders,
                        );
                        match (condition.facts, known.as_mut()) {
                            (Some(facts), Some(all)) => {
                                for fact in facts.shown {
                                    if !all.shown.contains(&fact) {
                                        all.shown.push(fact);
                                    }
                                }
                                all.hidden = all.hidden.saturating_add(facts.hidden);
                            }
                            (None, _) => known = None,
                            (Some(_), None) => {}
                        }
                    }
                    ((Some(outcome.to.show(names)), site_text), known, None)
                }
            }
        });
        let (requires, site_text) = requires;
        Some(IdeObligation {
            def: outcome.def,
            span: outcome.reason.span,
            kind: reason_kind_name(&outcome.reason.kind),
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
    leaves.push(failing_leaf(outcome, variances, u32::MAX));
    leaves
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
