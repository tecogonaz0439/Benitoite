//! 篩の判定の上限と会計の集計（設計書 06-01「Non-executing inspection report for main」、02-05「Decision limits
//! and steps accounting」）。
//!
//! 型検査が残した葉の問い合わせの会計（`TypeckOutput::refine_leaves`）を、入口のパッケージ・
//! 依存のパッケージごとに数える。集計は誤りのある検査でも行い、警告の昇格で消さない
//! （区間解析の集計と同じ扱い）。打ち切りで止まった葉の件数が、報告で読めるようにするためである。

use std::collections::BTreeMap;

use super::ProofLimits;
use crate::base::{ModuleId, Span};
use crate::ir::InternalError;
use crate::modules::{ModuleKind, ModuleTable};
use crate::proof::outcome::ProofMeasures;
use crate::proof::query::{LimitSource, StepLimit};
use crate::proof::steps::STEPS_VERSION;
use crate::resolve::{Binding, ResolveOutput};
use crate::syntax::ast::{HeaderItem, Module};
use crate::typeck::refine_check::LeafClass;
use crate::typeck::{ConditionQuery, RefineOutcome, TypeckOutput};

/// 葉の問い合わせ一つを一件とした条件の件数。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ConditionCounts {
    pub total: u64,
    pub proved: u64,
    pub refuted: u64,
    pub unproved: u64,
    pub steps_exceeded: u64,
    pub representation: u64,
}

impl ConditionCounts {
    fn add(&mut self, class: LeafClass) {
        let slot = match class {
            LeafClass::Proved => &mut self.proved,
            LeafClass::Refuted => &mut self.refuted,
            LeafClass::Unproved => &mut self.unproved,
            LeafClass::StepsExceeded => &mut self.steps_exceeded,
            LeafClass::Representation => &mut self.representation,
        };
        *slot = slot.saturating_add(1);
        self.total = self.total.saturating_add(1);
    }
}

/// `ProofMeasures` の 5 欄の、全ての問い合わせの累計と、一つの問い合わせの値の最大。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct MeasureSummary {
    pub total: ProofMeasures,
    pub max_per_query: ProofMeasures,
}

impl MeasureSummary {
    fn add(&mut self, measures: &ProofMeasures) {
        let pairs = [
            (
                &mut self.total.input_nodes,
                &mut self.max_per_query.input_nodes,
                measures.input_nodes,
            ),
            (
                &mut self.total.generated_constraints,
                &mut self.max_per_query.generated_constraints,
                measures.generated_constraints,
            ),
            (
                &mut self.total.appended_facts,
                &mut self.max_per_query.appended_facts,
                measures.appended_facts,
            ),
            (
                &mut self.total.certificate_nodes,
                &mut self.max_per_query.certificate_nodes,
                measures.certificate_nodes,
            ),
            (
                &mut self.total.branches,
                &mut self.max_per_query.branches,
                measures.branches,
            ),
        ];
        for (total, max, value) in pairs {
            *total = total.saturating_add(value);
            *max = (*max).max(value);
        }
    }
}

/// 依存のパッケージ一つの上限と条件の件数。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PackageProofSteps {
    /// 依存の `package.bnt` の `package` の名前。
    pub package: String,
    /// そのパッケージの本体に適用する上限（関数の属性による上書きの前）。
    pub limit: StepLimit,
    pub conditions: ConditionCounts,
}

/// `@proofSteps` を持つ関数一つの上限。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FunctionProofSteps {
    pub symbol: String,
    /// 関数の名前の位置。
    pub location: Span,
    pub limit: StepLimit,
    /// 依存のパッケージの関数なら、そのパッケージの名前。
    pub package: Option<String>,
}

/// 検査報告の `proofSteps` の材料。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ProofStepsSummary {
    /// 計上の版。
    pub counting: &'static str,
    /// 入口のパッケージの上限（入口のモジュールの関数に効く値）。
    pub limit: StepLimit,
    pub packages: Vec<PackageProofSteps>,
    pub functions: Vec<FunctionProofSteps>,
    /// 入口のパッケージのモジュールの条件の件数。
    pub conditions: ConditionCounts,
    /// steps の使用数の、一つの問い合わせの最大。
    pub max_used: u64,
    pub measures: MeasureSummary,
    /// 採った試行と経路の葉の使用数の合計。
    pub total_used: u64,
    /// 採らなかった試行と経路を含む会計。
    pub work: ProofWorkSummary,
}

/// 実行した問い合わせの合計と、一つの義務の使用数の最大。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ProofWorkSummary {
    pub queries: u64,
    pub total_used: u64,
    pub max_per_condition: u64,
    pub condition_details: Option<Vec<ConditionWorkDetail>>,
}

/// 計測時にだけ保持する、篩の義務の位置と実行した問い合わせの列。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ConditionWorkDetail {
    pub location: Span,
    pub symbol: String,
    pub alias: Option<String>,
    pub total_used: u64,
    pub attempts: Vec<ConditionQuery>,
}

/// 同名の依存を区別するため、各集計と同じ順に保持する別名
/// （設計書 06-01「Non-executing inspection report for main」）。
#[derive(Default)]
pub struct ProofStepAliases {
    pub packages: Vec<String>,
    /// 関数ごとの `packages` の位置。入口の関数には依存の別名がない。
    pub function_packages: Vec<Option<usize>>,
}

impl Default for ProofStepsSummary {
    fn default() -> Self {
        Self {
            counting: STEPS_VERSION,
            limit: StepLimit::default_limit(),
            packages: Vec::new(),
            functions: Vec::new(),
            conditions: ConditionCounts::default(),
            max_used: 0,
            measures: MeasureSummary::default(),
            total_used: 0,
            work: ProofWorkSummary::default(),
        }
    }
}

/// モジュールの属する側。
enum Owner {
    Entry,
    /// 依存の設定モジュールに対応する集計行。
    Dependency(usize),
    Standard,
}

fn report_error(message: String) -> InternalError {
    InternalError {
        stage: "check",
        message,
    }
}

fn owner(
    modules: &ModuleTable,
    limits: &ProofLimits,
    rows: &BTreeMap<ModuleId, usize>,
    module: ModuleId,
) -> Result<Owner, InternalError> {
    match modules.get(module).map(|info| info.kind) {
        Some(ModuleKind::Entry | ModuleKind::User) => Ok(Owner::Entry),
        Some(ModuleKind::Package) => {
            let config = limits.dependency_owners.get(&module).ok_or_else(|| {
                report_error(format!(
                    "proof report owner is missing for module {module:?}"
                ))
            })?;
            let row = rows.get(config).copied().ok_or_else(|| {
                report_error(format!(
                    "proof report row is missing for package configuration {config:?}"
                ))
            })?;
            Ok(Owner::Dependency(row))
        }
        Some(ModuleKind::Prelude | ModuleKind::Stdlib) => Ok(Owner::Standard),
        Some(ModuleKind::Config | ModuleKind::PackageConfig) | None => Err(report_error(format!(
            "invalid proof report body module {module:?}"
        ))),
    }
}

fn obligation_binding<'a>(
    types: &'a TypeckOutput,
    resolved: &'a ResolveOutput,
    obligation: u32,
) -> Result<(&'a RefineOutcome, &'a Binding), InternalError> {
    let index = usize::try_from(obligation)
        .map_err(|error| report_error(format!("invalid proof obligation index: {error}")))?;
    let outcome = types
        .refine_obligations
        .get(index)
        .ok_or_else(|| report_error(format!("proof report obligation {obligation} is missing")))?;
    let binding = resolved.bindings.get(outcome.def).ok_or_else(|| {
        report_error(format!("proof report binding {:?} is missing", outcome.def))
    })?;
    Ok((outcome, binding))
}

fn add_steps(total: u64, increment: u64) -> Result<u64, InternalError> {
    total
        .checked_add(increment)
        .ok_or_else(|| report_error("proof report work exceeds u64".to_owned()))
}

/// 予算の選択と同じ設定 ID を使い、表示用の名前や import の順序で所有者を
/// 引き直さない（設計書 02-04「Module table」、06-01「Non-executing inspection report for main」）。
pub(super) fn summarize_with_aliases(
    modules: &ModuleTable,
    asts: &[Module],
    resolved: &ResolveOutput,
    types: &TypeckOutput,
    limits: &ProofLimits,
    record_attempts: bool,
) -> Result<(ProofStepsSummary, ProofStepAliases), InternalError> {
    let mut summary = ProofStepsSummary {
        limit: limits.entry,
        work: ProofWorkSummary {
            condition_details: record_attempts.then(Vec::new),
            ..ProofWorkSummary::default()
        },
        ..ProofStepsSummary::default()
    };
    let mut aliases = ProofStepAliases::default();
    let mut rows = BTreeMap::new();
    for module in modules
        .iter()
        .filter(|module| module.kind == ModuleKind::PackageConfig)
    {
        let id = module.id;
        let alias =
            module.name.0.first().ok_or_else(|| {
                report_error(format!("dependency configuration {id:?} has no alias"))
            })?;
        let index = usize::try_from(id.0)
            .map_err(|error| report_error(format!("invalid proof report module index: {error}")))?;
        let ast = asts.get(index).ok_or_else(|| {
            report_error(format!(
                "dependency configuration {id:?} has no syntax tree"
            ))
        })?;
        let name = ast
            .header
            .iter()
            .find_map(|item| match item {
                HeaderItem::Package(block) => Some(&block.name.text),
                HeaderItem::Language(_) | HeaderItem::Dependency(_) | HeaderItem::Limits(_) => None,
            })
            .ok_or_else(|| {
                report_error(format!(
                    "dependency configuration {id:?} has no package name"
                ))
            })?;
        let limit = limits.dependencies.get(&id).copied().ok_or_else(|| {
            report_error(format!(
                "proof report limit is missing for dependency configuration {id:?}"
            ))
        })?;
        if rows.insert(id, summary.packages.len()).is_some() {
            return Err(report_error(format!(
                "duplicate dependency configuration {id:?}"
            )));
        }
        aliases.packages.push(alias.clone());
        summary.packages.push(PackageProofSteps {
            package: name.clone(),
            limit,
            conditions: ConditionCounts::default(),
        });
    }
    for (binding, steps) in types.proof_steps.iter() {
        let info = resolved.bindings.get(binding).ok_or_else(|| {
            report_error(format!(
                "proof report function binding {binding:?} is missing"
            ))
        })?;
        let (package, package_index) = match owner(modules, limits, &rows, info.module)? {
            Owner::Entry => (None, None),
            Owner::Dependency(index) => {
                let package = summary.packages.get(index).ok_or_else(|| {
                    report_error(format!("proof report package row {index} is missing"))
                })?;
                (Some(package.package.clone()), Some(index))
            }
            Owner::Standard => continue,
        };
        summary.functions.push(FunctionProofSteps {
            symbol: info.name.clone(),
            location: info.span.ok_or_else(|| {
                report_error(format!(
                    "proof report function {binding:?} has no name location"
                ))
            })?,
            limit: StepLimit {
                value: steps.value,
                source: LimitSource::Function(steps.span),
            },
            package,
        });
        aliases.function_packages.push(package_index);
    }
    for record in &types.refine_leaves {
        let (_, binding) = obligation_binding(types, resolved, record.obligation)?;
        let counts = match owner(modules, limits, &rows, binding.module)? {
            Owner::Entry => &mut summary.conditions,
            Owner::Dependency(index) => {
                &mut summary
                    .packages
                    .get_mut(index)
                    .ok_or_else(|| {
                        report_error(format!("proof report package row {index} is missing"))
                    })?
                    .conditions
            }
            Owner::Standard => continue,
        };
        counts.add(record.class);
        summary.max_used = summary.max_used.max(record.usage.used);
        summary.total_used = add_steps(summary.total_used, record.usage.used)?;
        summary.measures.add(&record.measures);
    }
    // 義務と問い合わせは型検査が記録した順のまま残す。同じ位置の義務も統合しない
    // （設計書 02-05「Decision limits and steps accounting」）。
    for work in &types.condition_work {
        let (binding, location) = match (work.candidate_binding, work.candidate_location) {
            (Some(binding), Some(location)) => (binding, location),
            (None, None) => {
                let (outcome, _) = obligation_binding(types, resolved, work.obligation)?;
                (outcome.def, outcome.reason.span)
            }
            _ => {
                return Err(report_error(String::from(
                    "proof report candidate work lacks a binding or location",
                )));
            }
        };
        let binding = resolved
            .bindings
            .get(binding)
            .ok_or_else(|| report_error(format!("proof report binding {binding:?} is missing")))?;
        let package = match owner(modules, limits, &rows, binding.module)? {
            Owner::Entry => None,
            Owner::Dependency(index) => Some(index),
            Owner::Standard => continue,
        };
        summary.work.queries = add_steps(summary.work.queries, work.queries)?;
        summary.work.total_used = add_steps(summary.work.total_used, work.total_used)?;
        summary.work.max_per_condition = summary.work.max_per_condition.max(work.total_used);
        match (&mut summary.work.condition_details, &work.attempts) {
            (Some(details), Some(attempts)) => {
                let alias = match package {
                    Some(index) => Some(
                        aliases
                            .packages
                            .get(index)
                            .ok_or_else(|| {
                                report_error(format!(
                                    "proof report alias for row {index} is missing"
                                ))
                            })?
                            .clone(),
                    ),
                    None => None,
                };
                details.push(ConditionWorkDetail {
                    location,
                    symbol: binding.name.clone(),
                    alias,
                    total_used: work.total_used,
                    attempts: attempts.clone(),
                });
            }
            (None, None) => {}
            (Some(_), None) | (None, Some(_)) => {
                return Err(report_error(format!(
                    "proof report detail does not match the recording request for obligation {}",
                    work.obligation
                )));
            }
        }
    }
    Ok((summary, aliases))
}

#[cfg(test)]
mod tests {
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::ProofStepsSummary;
    use crate::diag::DiagCode;
    use crate::modules::settings::LimitOverrides;
    use crate::pipeline::{CheckDetails, CheckOptions, CheckRequest, check_text};
    use crate::proof::query::{LimitSource, StepLimit};
    use crate::typeck::refine_check::{LeafClass, LeafRecord, RefineVerdict};
    use crate::typeck::test_support::{check_files, retain_user_refinements};
    use crate::typeck::{ConditionAttempt, ConditionQuery, ConditionRoute, ConditionWork};

    // 公開の会計の量を型検査が残す葉から独立に数え直す。二件以上なら、最大を累計に
    // 写す退行も捕まえられる（設計書 02-05「Decision limits and steps accounting」）。
    fn assert_measures(summary: &ProofStepsSummary, records: &[LeafRecord]) {
        assert!(!records.is_empty());
        macro_rules! check_field {
            ($field:ident) => {{
                let values = records.iter().map(|record| record.measures.$field);
                assert_eq!(summary.measures.total.$field, values.clone().sum::<u64>());
                assert_eq!(Some(summary.measures.max_per_query.$field), values.max());
            }};
        }
        check_field!(input_nodes);
        check_field!(generated_constraints);
        check_field!(appended_facts);
        check_field!(certificate_nodes);
        check_field!(branches);
        assert_eq!(
            Some(summary.max_used),
            records.iter().map(|record| record.usage.used).max()
        );
        assert_eq!(
            summary.total_used,
            records.iter().map(|record| record.usage.used).sum::<u64>()
        );
    }

    // 関門: 葉の会計が、判定に使った上限と、受理・拒否を決めた試行と経路の葉だけを持つことを
    // 守る。報告は葉の会計から件数と上限を作るので、計上器に渡した上限（`usage.limit`）と結果の
    // 上限（`limit.value`）が食い違う退行、関数の `@proofSteps` を義務へ渡し損ねる退行、捨てた
    // 試行やもう一方の経路の葉を数える退行は、報告の件数が合っていても気付けない。CLI の報告の
    // 試験は件数と出どころだけを見る（設計書 02-05「Decision limits and steps accounting」）。
    #[test]
    fn leaf_records_follow_the_verdict_and_carry_the_limit_their_meter_used() {
        let source = "function shift(x: refinement(v: Integer) where v > 0) -> refinement(v: Integer) where v > 1\n  return x + 1\nend function\n@proofSteps(200000)\nfunction annotated(x: refinement(v: Integer) where v > 0) -> refinement(v: Integer) where v > 1\n  return x + 2\nend function\nfunction main() -> Unit\n  ()\nend function\n";
        let mut result = check_text(
            "main.bnt",
            source.as_bytes(),
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        );
        let program = result.program.as_mut().expect("checked program");
        retain_user_refinements(&program.modules, &program.resolved, &mut program.types);
        let program = &*program;
        let types = &program.types;
        let name = |obligation: u32| {
            let def = types.refine_obligations[obligation as usize].def;
            program.resolved.bindings.get(def).unwrap().name.clone()
        };
        assert!(!types.refine_leaves.is_empty(), "{types:#?}");
        for record in &types.refine_leaves {
            assert_eq!(record.usage.limit, record.limit.value, "{record:?}");
            let expected = match name(record.obligation).as_str() {
                "annotated" => 200000,
                "shift" => StepLimit::default_limit().value,
                other => panic!("unexpected owner {other}"),
            };
            assert_eq!(record.limit.value, expected, "{record:?}");
            assert_eq!(
                matches!(record.limit.source, LimitSource::Function(_)),
                expected == 200000,
                "{record:?}"
            );
        }
        let owners = types
            .refine_leaves
            .iter()
            .map(|record| name(record.obligation))
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            owners,
            ["annotated", "shift"]
                .map(String::from)
                .into_iter()
                .collect()
        );
        // 受理した義務の使用数の列は、その義務の `Proved` の葉の会計と同じ順で一致する。
        for result in &types.refine_results {
            let RefineVerdict::Accepted { usage } = &result.verdict else {
                panic!("{result:?}");
            };
            let recorded = types
                .refine_leaves
                .iter()
                .filter(|record| record.obligation == result.obligation)
                .inspect(|record| assert_eq!(record.class, LeafClass::Proved, "{record:?}"))
                .map(|record| record.usage)
                .collect::<Vec<_>>();
            assert_eq!(&recorded, usage, "{result:?}");
        }
        // 集計は葉の会計と同じ上限を示す。
        let summary = &result.proof_steps;
        assert_eq!(summary.limit, StepLimit::default_limit());
        assert_eq!(summary.functions.len(), 1, "{summary:?}");
        assert_eq!(summary.functions[0].symbol, "annotated");
        assert_eq!(summary.functions[0].limit.value, 200000);
        assert_eq!(
            summary.conditions.total,
            types.refine_leaves.len() as u64,
            "{summary:?}"
        );
    }

    fn retry_source() -> String {
        // 無関係な引数で、短い文脈を絞らない経路を避ける。腕の事実は b を参照するが、
        // need(n: 0) の義務は b を参照しない（設計書 02-05「Decision limits and steps accounting」）。
        let unrelated = (0..16)
            .map(|index| format!("unused{index}: Integer"))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "function need(n: refinement(v: Integer) where 0 < v) -> Unit\n ()\nend function\nfunction f(b: refinement(x: Boolean) where x = true, {unrelated}) -> Unit\n match b with\n case true -> ()\n case false -> need(n: 0)\n end match\nend function"
        )
    }

    // 絞った文脈では届かない腕の義務を、全節の事実から証明する。捨てた試行の葉まで残すと
    // 採用した使用数の列と合わない（設計書 02-05「Decision limits and steps accounting」）。
    #[test]
    fn proof_steps_keep_only_the_successful_retry() {
        let source = retry_source();
        let (load, resolved, mut types, diagnostics) = check_files(&[("main.bnt", &source)], false);
        retain_user_refinements(&load.modules, &resolved, &mut types);
        assert!(
            diagnostics.iter().all(|d| !d.is_error()),
            "{diagnostics:#?}"
        );
        let [leaf] = types.refine_leaves.as_slice() else {
            panic!(
                "the discarded attempt must not contribute: {:?}",
                types.refine_leaves
            );
        };
        assert_eq!(leaf.class, LeafClass::Proved);
        let result = types
            .refine_results
            .iter()
            .find(|result| result.obligation == leaf.obligation)
            .unwrap();
        let RefineVerdict::Accepted { usage } = &result.verdict else {
            panic!("{result:?}");
        };
        assert_eq!(usage, &[leaf.usage]);
        let report = check_text(
            "main.bnt",
            source.as_bytes(),
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert_eq!(report.proof_steps.conditions.total, 1);
    }

    fn assert_condition_queries<'a>(
        work: &'a ConditionWork,
        expected: &[(ConditionAttempt, ConditionRoute)],
    ) -> &'a [ConditionQuery] {
        let attempts = work.attempts.as_deref().unwrap();
        assert_eq!(
            attempts
                .iter()
                .map(|query| (query.attempt, query.route))
                .collect::<Vec<_>>(),
            expected,
            "{work:?}"
        );
        assert_eq!(work.queries, u64::try_from(expected.len()).unwrap());
        assert_eq!(
            work.total_used,
            attempts
                .iter()
                .map(|query| query.leaf.usage.used)
                .sum::<u64>()
        );
        for query in attempts {
            assert_eq!(query.leaf.obligation, work.obligation);
            assert_eq!(query.leaf.usage.limit, query.leaf.limit.value);
            assert!(query.leaf.usage.used <= query.leaf.limit.value);
        }
        attempts
    }

    // 関門: 各試行の上限と条件全体の使用数を区別する。採用済みの葉だけを数える
    // 試験では、採らなかった問い合わせを会計から落としても分からない
    // （設計書 02-05「Decision limits and steps accounting」）。
    #[test]
    fn condition_work_adds_full_retry_without_changing_selected_route() {
        use ConditionAttempt::{Full, Narrowed, Reduced};
        use ConditionRoute::{Type, Value};

        let source = retry_source();
        let (load, resolved, mut baseline, diagnostics) =
            check_files(&[("main.bnt", &source)], false);
        retain_user_refinements(&load.modules, &resolved, &mut baseline);
        assert!(
            diagnostics.iter().all(|d| !d.is_error()),
            "{diagnostics:#?}"
        );
        let [baseline_leaf] = baseline.refine_leaves.as_slice() else {
            panic!("{:?}", baseline.refine_leaves);
        };
        // 採った問い合わせがちょうど収まる上限なら、先の試行の手数は別予算でなければ足りない。
        let limit = baseline_leaf.usage.used;
        let limits = LimitOverrides {
            proof_steps: Some(std::num::NonZeroU64::new(limit).unwrap()),
            ..Default::default()
        };

        // 結論が読む x の篩で手数を使い切るが、その篩を除いても x = x を証明できる。
        let expensive = (0..160)
            .map(|i| format!("v = {i}"))
            .collect::<Vec<_>>()
            .join(" or ");
        let padding = (0..16)
            .map(|i| format!("arg{i}: Integer"))
            .collect::<Vec<_>>()
            .join(", ");
        let source = format!(
            "{source}
@proofSteps(1024)
function recover(x: refinement(v: Integer) where {expensive}, {padding}) -> refinement(v: Integer) where v = x
 return x
end function
function forget(n: refinement(v: Integer) where 0 < v) -> Integer
 return n
end function"
        );
        let (entry, fs) = super::super::memory_entry(&[("main.bnt", source.as_bytes())]);
        let check = |proof_attempts| {
            super::super::check_stages_counted(
                &entry,
                &fs,
                CheckRequest {
                    external_checker: None,
                    options: CheckOptions {
                        require_main: false,
                        deny_warnings: false,
                    },
                    limits: &limits,
                    proof_attempts,
                    capture_config: false,
                    clock: None,
                    ide: false,
                    skip_external_check: false,
                },
                &mut CheckDetails::default(),
                None,
                crate::typeck::StdlibBodies::All,
            )
        };
        let measured = check(true);
        let plain = check(false);
        assert_eq!(measured.error_count(), 0, "{:#?}", measured.diagnostics);
        assert_eq!(measured.proof_steps.conditions.total, 2);
        let mut measured_summary = measured.proof_steps.clone();
        assert!(measured_summary.work.condition_details.take().is_some());
        assert_eq!(plain.proof_steps, measured_summary);
        assert_eq!(plain.diagnostics, measured.diagnostics);
        let mut measured = measured.program.unwrap();
        retain_user_refinements(&measured.modules, &measured.resolved, &mut measured.types);
        let resolved = &measured.resolved;
        let [selected, recovered] = measured.types.refine_leaves.as_slice() else {
            panic!("{:?}", measured.types.refine_leaves);
        };
        let measured = &measured.types;
        assert_eq!(selected.usage.used, limit);
        let work_for = |leaf: &LeafRecord| {
            measured
                .condition_work
                .iter()
                .find(|work| work.obligation == leaf.obligation)
        };
        let work = work_for(selected);
        assert_eq!(work.map(|work| work.queries), Some(3));
        let work = work.unwrap();
        let [narrowed_value, narrowed_type, full] =
            assert_condition_queries(work, &[(Narrowed, Value), (Narrowed, Type), (Full, Value)])
        else {
            panic!("{work:?}");
        };
        assert_eq!(full.leaf, *selected);
        for query in [narrowed_value, narrowed_type] {
            assert_eq!(query.leaf.class, LeafClass::Refuted);
            assert_eq!(query.leaf.limit, selected.limit);
            assert!(query.leaf.usage.used > 0);
        }
        assert!(work.total_used > limit);
        let work = work_for(recovered).unwrap();
        let [
            narrowed_value,
            narrowed_type,
            full_value,
            full_type,
            reduced,
        ] = assert_condition_queries(
            work,
            &[
                (Narrowed, Value),
                (Narrowed, Type),
                (Full, Value),
                (Full, Type),
                (Reduced, Value),
            ],
        )
        else {
            panic!("{work:?}");
        };
        for stopped in [narrowed_value, narrowed_type, full_value, full_type] {
            assert_eq!(stopped.leaf.class, LeafClass::StepsExceeded);
            assert_eq!(stopped.leaf.limit, recovered.limit);
        }
        assert_eq!(reduced.leaf, *recovered);
        assert_eq!(recovered.class, LeafClass::Proved);
        assert_eq!(recovered.limit.value, 1024);
        let zero = measured
            .condition_work
            .iter()
            .find(|work| {
                let outcome =
                    &measured.refine_obligations[usize::try_from(work.obligation).unwrap()];
                resolved.bindings.get(outcome.def).unwrap().name == "forget"
            })
            .unwrap();
        assert_condition_queries(zero, &[]);
        let mut plain = plain.program.unwrap();
        retain_user_refinements(&plain.modules, &plain.resolved, &mut plain.types);
        let plain = &plain.types;
        assert_eq!(plain.refine_leaves, measured.refine_leaves);
        assert_eq!(plain.refine_results, measured.refine_results);
        assert_eq!(plain.condition_work.len(), measured.condition_work.len());
        for (plain, measured) in plain.condition_work.iter().zip(&measured.condition_work) {
            assert_eq!(plain.obligation, measured.obligation);
            assert_eq!(plain.queries, measured.queries);
            assert_eq!(plain.total_used, measured.total_used);
            assert!(plain.attempts.is_none());
        }

        let source = include_str!(
            "../../../benitoite-cli/testdata/types/refinement-e0481-coefficient-representation.bnt"
        );
        let (loaded, resolved, mut baseline, baseline_diagnostics) =
            check_files(&[("main.bnt", source)], true);
        retain_user_refinements(&loaded.modules, &resolved, &mut baseline);
        let (_, limits) = super::super::resolve_limits(&loaded.limits, &LimitOverrides::default());
        let (mut rejected, diagnostics) = crate::typeck::typecheck_with(
            &loaded.modules,
            &loaded.asts,
            &loaded.sources,
            &resolved,
            true,
            crate::typeck::StdlibBodies::All,
            crate::typeck::ProofCheckOptions {
                limits: &limits,
                record_attempts: true,
                ide: false,
                timer: None,
            },
        );
        assert_eq!(diagnostics, baseline_diagnostics);
        retain_user_refinements(&loaded.modules, &resolved, &mut rejected);
        assert_eq!(rejected.refine_leaves, baseline.refine_leaves);
        for leaf in &rejected.refine_leaves {
            let work = rejected
                .condition_work
                .iter()
                .find(|work| work.obligation == leaf.obligation)
                .unwrap();
            let [value, ty] = assert_condition_queries(work, &[(Full, Value), (Full, Type)]) else {
                panic!("{work:?}");
            };
            assert_eq!(value.leaf.class, LeafClass::Refuted);
            assert_eq!(leaf.class, LeafClass::Representation);
            assert_eq!(ty.leaf, *leaf);
            assert!(work.total_used < leaf.limit.value);
        }
    }

    // 値の経路と型の経路が両方とも判定した義務では、採らなかった経路を数えない。
    // 打ち切りでも、判定の上限と計上器に渡した上限は一致する
    // （設計書 02-05「Decision limits and steps accounting」）。
    #[test]
    fn proof_steps_retain_only_the_selected_route_even_when_stopped() {
        for (source, code, expected, function_limit) in [
            (
                include_str!(
                    "../../../benitoite-cli/testdata/types/refinement-e0475-steps-exhausted.bnt"
                ),
                DiagCode::E0475,
                LeafClass::StepsExceeded,
                1000,
            ),
            (
                include_str!(
                    "../../../benitoite-cli/testdata/types/refinement-e0481-coefficient-representation.bnt"
                ),
                DiagCode::E0481,
                LeafClass::Representation,
                50000,
            ),
        ] {
            let (load, resolved, mut types, diagnostics) =
                check_files(&[("main.bnt", source)], true);
            retain_user_refinements(&load.modules, &resolved, &mut types);
            assert_eq!(
                diagnostics
                    .iter()
                    .filter(|d| d.is_error())
                    .map(|d| d.code)
                    .collect::<Vec<_>>(),
                [Some(code), Some(code)]
            );
            let records = &types.refine_leaves;
            assert_eq!(records.len(), 2, "{records:?}");
            let mut owners = std::collections::BTreeSet::new();
            for record in records {
                let obligation =
                    &types.refine_obligations[usize::try_from(record.obligation).unwrap()];
                let owner = resolved.bindings.get(obligation.def).unwrap().name.as_str();
                assert!(owners.insert(owner));
                let expected_limit = match owner {
                    "limited" => function_limit,
                    "inherited" => StepLimit::default_limit().value,
                    _ => panic!("unexpected owner {owner}"),
                };
                assert_eq!(record.class, expected, "{record:?}");
                assert_eq!(record.limit.value, expected_limit, "{record:?}");
                assert_eq!(record.usage.limit, record.limit.value, "{record:?}");
                match expected {
                    LeafClass::StepsExceeded => assert_eq!(record.usage.used, record.usage.limit),
                    LeafClass::Representation | LeafClass::Refuted => {
                        assert!(record.usage.used < record.usage.limit)
                    }
                    LeafClass::Proved | LeafClass::Unproved => {
                        panic!("unexpected class {expected:?}");
                    }
                }
            }
            let report = check_text(
                "main.bnt",
                source.as_bytes(),
                CheckOptions {
                    require_main: true,
                    deny_warnings: false,
                },
            );
            assert_eq!(report.proof_steps.conditions.total, 2);
            assert_measures(&report.proof_steps, records);
        }
    }

    // 絞った文脈・全節・事実を除いた文脈の三つの試行で、打ち切りの経路を選び、
    // 短縮の文脈が反証に変わっても全節の打ち切りの判定と歩数を保つ
    // （設計書 02-05「Connecting refinement obligations to decision」）。
    #[test]
    fn cutoff_route_selection_keeps_attempt_steps() {
        use ConditionAttempt::{Full, Narrowed, Reduced};
        use ConditionRoute::{Type, Value};

        let params = (0..5)
            .map(|i| format!("x{i}: Integer"))
            .chain((0..16).map(|i| format!("d{i}: Integer")))
            .collect::<Vec<_>>()
            .join(", ");
        let expr = "(if x0 >= x1 then (if x0 >= x2 then (if x0 >= x3 then (if x0 >= x4 then x0 else x4 end if) else (if x3 >= x4 then x3 else x4 end if) end if) else (if x2 >= x3 then (if x2 >= x4 then x2 else x4 end if) else (if x3 >= x4 then x3 else x4 end if) end if) end if) else (if x1 >= x2 then (if x1 >= x3 then (if x1 >= x4 then x1 else x4 end if) else (if x3 >= x4 then x3 else x4 end if) end if) else (if x2 >= x3 then (if x2 >= x4 then x2 else x4 end if) else (if x3 >= x4 then x3 else x4 end if) end if) end if) end if)";
        let source = format!(
            "@proofSteps(18000)\nfunction maxn({params}) -> refinement(r: Integer) where r >= x0 and r >= x1 and r >= x2 and r >= x3 and r >= x4\n  return {expr}\nend function\nfunction main() -> Unit\n  ()\nend function"
        );
        let (loaded, resolved, _, diagnostics) = check_files(&[("main.bnt", &source)], false);
        assert_eq!(
            diagnostics
                .iter()
                .filter(|d| d.is_error())
                .map(|d| d.code)
                .collect::<Vec<_>>(),
            vec![Some(DiagCode::E0475); 16],
            "{diagnostics:#?}"
        );
        let (_, limits) = super::super::resolve_limits(&loaded.limits, &LimitOverrides::default());
        let (mut checked, diagnostics) = crate::typeck::typecheck_with(
            &loaded.modules,
            &loaded.asts,
            &loaded.sources,
            &resolved,
            false,
            crate::typeck::StdlibBodies::All,
            crate::typeck::ProofCheckOptions {
                limits: &limits,
                record_attempts: true,
                ide: false,
                timer: None,
            },
        );
        assert!(
            diagnostics
                .iter()
                .filter(|d| d.is_error())
                .all(|d| d.code == Some(DiagCode::E0475)),
            "{:#?}",
            diagnostics
        );
        retain_user_refinements(&loaded.modules, &resolved, &mut checked);
        assert!(
            checked.refine_leaves.iter().all(|leaf| {
                leaf.class == LeafClass::StepsExceeded
                    && leaf.usage.used == 18000
                    && leaf.limit.value == 18000
            }),
            "{:?}",
            checked.refine_leaves
        );
        let attempts = checked
            .condition_work
            .iter()
            .find_map(|work| {
                let attempts = work.attempts.as_deref()?;
                (attempts.iter().any(|q| q.attempt == Reduced)).then_some(attempts)
            })
            .expect("reduced attempt was not recorded");
        let outcomes = attempts
            .iter()
            .map(|q| (q.attempt, q.route, q.leaf.class, q.leaf.usage.used))
            .collect::<Vec<_>>();
        assert_eq!(
            outcomes,
            vec![
                (Narrowed, Value, LeafClass::StepsExceeded, 18000),
                (Narrowed, Type, LeafClass::Refuted, outcomes[1].3),
                (Full, Value, LeafClass::StepsExceeded, 18000),
                (Full, Type, LeafClass::StepsExceeded, 18000),
                (Reduced, Value, LeafClass::Refuted, outcomes[4].3),
                (Reduced, Type, LeafClass::Refuted, outcomes[5].3),
            ],
            "{outcomes:?}"
        );
        assert!(
            attempts
                .iter()
                .filter(|q| matches!(q.attempt, Narrowed | Full) && q.route == Value)
                .all(|q| q.leaf.class == LeafClass::StepsExceeded && q.leaf.usage.used == 18000),
            "{outcomes:?}"
        );
    }
}
