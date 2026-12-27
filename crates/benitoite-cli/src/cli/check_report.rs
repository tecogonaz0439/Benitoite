//! 非実行の検査結果を単一の JSON にする（設計書 06-01「Non-executing inspection report for main」、
//! 02-02「Source identification in inspection reports」）。

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};

use benitoite_core::base::{FileId, SourceKind, SourceTable, Span};
use benitoite_core::diag::internal::{FaultThread, internal_diagnostic};
use benitoite_core::diag::panic as panic_boundary;
use benitoite_core::diag::{Diagnostic, ReportKind, render};
use benitoite_core::ir::InternalError;
use benitoite_core::modules::settings::{ExecutionLimitSource, ExecutionLimits, ResolvedSizeLimit};
use benitoite_core::modules::{EntryForm, EntrySpec};
use benitoite_core::pipeline::proof_steps::{
    ConditionCounts, ProofStepAliases, ProofStepsSummary, ProofWorkSummary,
};
use benitoite_core::pipeline::{CheckResult, CheckedProgram};
use benitoite_core::proof::outcome::ProofMeasures;
use benitoite_core::proof::query::{LimitSource, StepLimit};
use benitoite_core::typeck::refine_check::LeafClass;
use benitoite_core::typeck::{
    ConditionAttempt, ConditionQuery, ConditionRoute, IntervalAnalysis, IntervalBudgetStops,
    IntervalCoverage,
};
use benitoite_core::types::scope::expr::{PathBase, PathEnv, RangeExpr};
use benitoite_vm::runtime::run::{self, EXIT_CHECK, EXIT_INTERNAL, EXIT_OK};

use super::inspection::{
    FunctionContract, OriginKind, ShellReference, WrittenElement, contract_atoms,
    contract_scope_value,
};
use super::{CliEnv, Options, build_info, prelude_error};

// 入口とソースを報告の境界で保持し、失敗しても読み直して補わない
// （設計書 06-01「Non-executing inspection report for main」）。深い AST は保持しない。
struct ReportContext<'a> {
    script: &'a Path,
    entry: Option<EntrySpec>,
    checked: CheckResult,
    /// `--profiler-output` で開いたファイルと、検査で測った時間と歩数（設計書 06-01「Check profile」）
    profile_file: Option<super::profiler::ProfileFile>,
    check_profile: Option<benitoite_core::pipeline::check_profile::CheckProfile>,
    /// 開発用: 報告の組み立て（`value`）を毎回、処理系の内部の誤りで失敗させる（`BENITOITE_DEV_PANIC=check-report`）
    dev_report_failure: bool,
}

/// check の時点の起点の観測。実行の入力を作る `run_input` と同じ解決で一度だけ求め、
/// 報告の全ての原子が同じ値を読む（設計書 02-09「Fixing path bases and preparing execution」）。
/// run は実行ごとに改めて固定するので、この値は run の固定値を保証しない。
pub(super) struct CheckObservation {
    /// root・cwd の解決に失敗したときは None。ほかの起点で代用しない。
    env: Option<PathEnv>,
}

impl CheckObservation {
    /// 入口と作業ディレクトリから起点を一度だけ解決する。check の専用の規則を作らないため、
    /// 実行と同じ関数を通す。引数は起点の解決に使わないので渡さない。
    pub(super) fn observe(entry: &EntrySpec, working_directory: &Path) -> Self {
        Self {
            env: run::run_input(entry, Vec::new(), working_directory.to_path_buf())
                .ok()
                .map(|input| input.path_env),
        }
    }
}

/// 検査のスレッドで原子の字面と元位置を描画し、起点の解決だけを表示する時点に委ねる
/// （設計書 06-01「Non-executing inspection report for main」、02-09「Fixing path bases and preparing execution」）。
pub(super) struct RenderedContract(Vec<RenderedAtom>);

struct RenderedAtom {
    name: String,
    written: Option<String>,
    scope: RangeExpr,
    scope_value: Value,
    origins: Vec<Value>,
}

/// 起点を観測した check と、実行のために起点を固定した run を区別する。
pub(super) enum ContractPaths<'a> {
    Observed(&'a CheckObservation),
    Fixed(&'a PathEnv),
}

impl RenderedContract {
    /// 範囲が異なっても同じ正規名は一度だけ示す。
    pub(super) fn names(&self) -> std::collections::BTreeSet<&str> {
        self.0.iter().map(|atom| atom.name.as_str()).collect()
    }

    /// 起点に依存する欄だけを観測または固定の形式で加える。
    pub(super) fn value(&self, paths: ContractPaths<'_>) -> Result<Value, InternalError> {
        let atoms = self
            .0
            .iter()
            .map(|atom| {
                let (key, value) = match paths {
                    ContractPaths::Observed(observe) => {
                        ("observed", observed_value(&atom.scope, observe)?)
                    }
                    ContractPaths::Fixed(env) => ("fixed", fixed_value(&atom.scope, env)?),
                };
                Ok(json!({
                    "name": atom.name, "written": atom.written,
                    "scope": atom.scope_value, "origins": atom.origins, (key): value
                }))
            })
            .collect::<Result<Vec<_>, InternalError>>()?;
        Ok(json!({"version": 1, "basis": "declaredUpperBound", "atoms": atoms}))
    }
}

/// 観測と固定のどちらでも使う、入口の宣言上限の字面・範囲・出どころ。
pub(super) fn render_contract(
    contract: &FunctionContract,
    program: &CheckedProgram,
    sources: &SourceTable,
) -> Result<RenderedContract, InternalError> {
    render_contract_at(contract, program, sources, Ok)
}

/// 字面は検査した入力から取り、表示する位置は元のソースを使う（設計書 06-04「Doc examples」）。
pub(super) fn render_contract_at(
    contract: &FunctionContract,
    program: &CheckedProgram,
    sources: &SourceTable,
    location: impl Fn(Span) -> Result<Span, InternalError>,
) -> Result<RenderedContract, InternalError> {
    let atoms = contract_atoms(program, contract)?
        .into_iter()
        .map(|atom| {
            let origins = atom.origins.iter().map(|origin| {
                Ok(json!({
                    "kind": match origin.kind {
                        OriginKind::Uses => "uses", OriginKind::File => "file", OriginKind::IoAll => "ioAll"
                    },
                    "location": location_value(location(origin.location)?, sources)?
                }))
            }).collect::<Result<Vec<_>, InternalError>>()?;
            Ok(RenderedAtom {
                name: atom.name,
                written: written_value(atom.written.as_deref(), sources)?,
                scope_value: contract_scope_value(&atom.scope)?,
                scope: atom.scope,
                origins,
            })
        })
        .collect::<Result<Vec<_>, InternalError>>()?;
    Ok(RenderedContract(atoms))
}

/// check では未確定な起点があっても報告できる。実行の固定値としては扱わない。
pub(super) fn contracts_value(
    contract: &FunctionContract,
    program: &CheckedProgram,
    sources: &SourceTable,
    observe: &CheckObservation,
) -> Result<Value, InternalError> {
    render_contract(contract, program, sources)?.value(ContractPaths::Observed(observe))
}

// 解読値では元のエスケープを探せないので、範囲引数の位置から字句を取る。
// 文字列は引用符を除き、複数の要素をソース順に並べる（設計書 06-01「Non-executing inspection report for main」）。
fn written_value(
    elements: Option<&[WrittenElement]>,
    sources: &SourceTable,
) -> Result<Option<String>, InternalError> {
    elements
        .map(|elements| {
            elements
                .iter()
                .map(|element| {
                    let span = element.span;
                    let invalid = || InternalError {
                        stage: "check",
                        message: "invalid source range for written scope".into(),
                    };
                    let start = usize::try_from(span.start.0).map_err(|_| invalid())?;
                    let end = usize::try_from(span.end.0).map_err(|_| invalid())?;
                    let source = sources.get(span.file).ok_or_else(invalid)?;
                    let bytes = source.text().get(start..end).ok_or_else(invalid)?;
                    let lexeme = std::str::from_utf8(bytes).map_err(|_| invalid())?;
                    if element.quoted {
                        // raw 文字列も同じ字句種なので、区切りと raw の接頭辞を除く
                        // （設計書 01-01「Multiline strings and raw strings (first release)」）。
                        let quoted = match lexeme.strip_prefix('r') {
                            Some(quoted) => quoted,
                            None => lexeme,
                        };
                        if let Some(inner) = quoted.strip_prefix("\"\"\"") {
                            inner.strip_suffix("\"\"\"").ok_or_else(invalid)
                        } else {
                            quoted
                                .strip_prefix('"')
                                .and_then(|inner| inner.strip_suffix('"'))
                                .ok_or_else(invalid)
                        }
                    } else {
                        Ok(lexeme)
                    }
                })
                .collect::<Result<Vec<_>, InternalError>>()
                .map(|parts| parts.join(", "))
        })
        .transpose()
}

// 絶対の範囲と all は観測の対象が無い。登録の無い起点と解決できなかった起点は、
// 別の起点で代用せず未確定として示す（設計書 02-09「Fixing path bases and preparing execution」）。
fn observed_value(scope: &RangeExpr, observe: &CheckObservation) -> Result<Value, InternalError> {
    let unresolved = |reason: &str| json!({"at": "check", "unresolved": reason});
    Ok(match scope {
        RangeExpr::Absolute(_) => Value::Null,
        // check では登録しない起点なので、root や cwd を解決できたかに依存しない
        // （設計書 06-01「Non-executing inspection report for main」）。
        RangeExpr::Based(PathBase::Work | PathBase::Tmp, _) => unresolved("notRegistered"),
        RangeExpr::Based(base, pattern) => {
            match observe.env.as_ref().map(|env| env.lookup(*base)) {
                Some(Some(path)) => json!({
                    "at": "check",
                    "path": path_text(pattern.at_base(path).stem())
                }),
                // HOME の未設定・解決不能と、root・cwd の解決の失敗。
                Some(None) | None => unresolved("unavailable"),
            }
        }
        RangeExpr::Secrets => match observe.env.as_ref().map(PathEnv::secrets) {
            Some(Some(_)) => {
                return Err(InternalError {
                    stage: "check",
                    message: "secrets registered for check observation".into(),
                });
            }
            Some(None) | None => unresolved("notRegistered"),
        },
    })
}

// 実行の準備を通った入力を受け取る。未束縛を固定値として表示せず、秘密は件数だけを読む
// （設計書 02-09「Fixing path bases and preparing execution」）。
fn fixed_value(scope: &RangeExpr, env: &PathEnv) -> Result<Value, InternalError> {
    let missing = || InternalError {
        stage: "run",
        message: "declared path base missing after execution preparation".into(),
    };
    Ok(match scope {
        RangeExpr::Absolute(_) => Value::Null,
        RangeExpr::Based(base, pattern) => {
            let path = env.lookup(*base).ok_or_else(missing)?;
            json!({"at": "run", "path": path_text(pattern.at_base(path).stem())})
        }
        RangeExpr::Secrets => {
            let count = env.secrets().ok_or_else(missing)?.len();
            json!({"at": "run", "name": "secrets", "count": count})
        }
    })
}

/// 検証済みの絶対パスを、範囲の種類を加えずに表示する。
pub(super) fn path_text(path: &benitoite_core::types::scope::Path) -> String {
    format!("/{}", path.parts().join("/"))
}

fn location_value(
    span: benitoite_core::base::Span,
    sources: &SourceTable,
) -> Result<Value, InternalError> {
    if sources.get(span.file).is_none() {
        return Err(InternalError {
            stage: "check",
            message: "contract location source missing".into(),
        });
    }
    serde_json::from_str(&render::json_location(span, "", sources)).map_err(|error| InternalError {
        stage: "check",
        message: format!("invalid rendered location JSON: {error}"),
    })
}

/// 型検査まで進んだ検査の会計だけを報告する（設計書 06-01「Non-executing inspection report for main」）。
pub(super) fn checked_proof_steps_value(
    checked: &CheckResult,
    aliases: &ProofStepAliases,
) -> Result<Value, InternalError> {
    checked_proof_steps_value_at(checked, aliases, Ok)
}

/// 証明の会計を保ち、義務と関数の位置だけを元のソースに戻す（設計書 06-04「Doc examples」）。
pub(super) fn checked_proof_steps_value_at(
    checked: &CheckResult,
    aliases: &ProofStepAliases,
    location: impl Fn(Span) -> Result<Span, InternalError>,
) -> Result<Value, InternalError> {
    if checked.typecheck_started {
        proof_steps_value(&checked.proof_steps, &checked.sources, aliases, location)
    } else {
        Ok(Value::Null)
    }
}

/// 篩の判定の上限と会計の欄（設計書 06-01「Non-executing inspection report for main」）。
///
/// 関数の位置を他の欄と同じ形で示すので、ソースの表を受け取る。
fn proof_steps_value(
    summary: &ProofStepsSummary,
    sources: &SourceTable,
    aliases: &ProofStepAliases,
    location: impl Fn(Span) -> Result<Span, InternalError>,
) -> Result<Value, InternalError> {
    let invalid_aliases = || InternalError {
        stage: "check",
        message: "proof report package aliases do not match the summary".into(),
    };
    if summary.packages.len() != aliases.packages.len()
        || summary.functions.len() != aliases.function_packages.len()
    {
        return Err(invalid_aliases());
    }
    let packages = summary
        .packages
        .iter()
        .zip(&aliases.packages)
        .map(|(package, alias)| {
            json!({
                "package": package.package,
                "alias": alias,
                "limit": step_limit_value(package.limit),
                "conditions": conditions_value(&package.conditions)
            })
        })
        .collect::<Vec<_>>();
    let functions = summary
        .functions
        .iter()
        .zip(&aliases.function_packages)
        .map(|(function, package_index)| {
            let mut fields = serde_json::Map::new();
            fields.insert("symbol".into(), json!(function.symbol));
            fields.insert(
                "location".into(),
                location_value(location(function.location)?, sources)?,
            );
            fields.insert("limit".into(), step_limit_value(function.limit));
            match (&function.package, package_index) {
                (Some(package), Some(index)) => {
                    let alias = aliases.packages.get(*index).ok_or_else(invalid_aliases)?;
                    fields.insert("package".into(), json!(package));
                    fields.insert("alias".into(), json!(alias));
                }
                (None, None) => {}
                (Some(_), None) | (None, Some(_)) => return Err(invalid_aliases()),
            }
            Ok(Value::Object(fields))
        })
        .collect::<Result<Vec<_>, InternalError>>()?;
    let measures = |total: &ProofMeasures, max: &ProofMeasures| {
        let measure = |unit: &str, total: u64, max: u64| json!({"unit": unit, "total": total, "maxPerQuery": max});
        json!({
            "inputNodes": measure("node", total.input_nodes, max.input_nodes),
            "generatedConstraints": measure("constraint", total.generated_constraints, max.generated_constraints),
            "appendedFacts": measure("fact", total.appended_facts, max.appended_facts),
            "certificateNodes": measure("node", total.certificate_nodes, max.certificate_nodes),
            "branches": measure("branch", total.branches, max.branches)
        })
    };
    Ok(json!({
        "counting": summary.counting,
        "limit": step_limit_value(summary.limit),
        "packages": packages,
        "functions": functions,
        "conditions": conditions_value(&summary.conditions),
        "maxUsed": summary.max_used,
        "totalUsed": summary.total_used,
        "measures": measures(&summary.measures.total, &summary.measures.max_per_query),
        "work": proof_work_value(&summary.work, sources, location)?
    }))
}

fn proof_work_value(
    work: &ProofWorkSummary,
    sources: &SourceTable,
    location: impl Fn(Span) -> Result<Span, InternalError>,
) -> Result<Value, InternalError> {
    let mut fields = serde_json::Map::new();
    fields.insert("queries".into(), json!(work.queries));
    fields.insert("totalUsed".into(), json!(work.total_used));
    fields.insert("maxPerCondition".into(), json!(work.max_per_condition));
    if let Some(details) = &work.condition_details {
        let rows = details
            .iter()
            .map(|detail| {
                Ok(json!({
                    "location": location_value(location(detail.location)?, sources)?,
                    "symbol": detail.symbol,
                    "alias": detail.alias,
                    "totalUsed": detail.total_used,
                    "attempts": detail.attempts.iter().map(proof_attempt_value).collect::<Vec<_>>()
                }))
            })
            .collect::<Result<Vec<_>, InternalError>>()?;
        fields.insert("conditionDetails".into(), Value::Array(rows));
    }
    Ok(Value::Object(fields))
}

fn proof_attempt_value(query: &ConditionQuery) -> Value {
    let context = match query.attempt {
        ConditionAttempt::Narrowed => "narrowed",
        ConditionAttempt::Full => "full",
        ConditionAttempt::Reduced => "reduced",
    };
    let route = match query.route {
        ConditionRoute::Value => "value",
        ConditionRoute::Type => "type",
    };
    let outcome = match query.leaf.class {
        LeafClass::Proved => "proved",
        LeafClass::Refuted => "refuted",
        LeafClass::Unproved => "unproved",
        LeafClass::StepsExceeded => "stepsExceeded",
        LeafClass::Representation => "representation",
    };
    let mut value = json!({
        "context": context, "route": route, "outcome": outcome,
        "used": query.leaf.usage.used, "limit": step_limit_value(query.leaf.limit),
        "certificateNodes": query.leaf.measures.certificate_nodes,
        "branchFacts": query.branch_facts, "matchedSlots": query.matched_slots
    });
    if query.candidate_query
        && let Some(object) = value.as_object_mut()
    {
        object.insert("candidateQuery".to_owned(), Value::Bool(true));
    }
    value
}

fn step_limit_value(limit: StepLimit) -> Value {
    let source = match limit.source {
        LimitSource::Function(_) => "function",
        LimitSource::CommandLine => "commandLine",
        LimitSource::EntryPackage => "entryPackage",
        LimitSource::DependencyPackage => "dependencyPackage",
        LimitSource::Default => "default",
    };
    json!({"value": limit.value, "source": source})
}

fn conditions_value(counts: &ConditionCounts) -> Value {
    json!({
        "total": counts.total, "proved": counts.proved, "refuted": counts.refuted,
        "unproved": counts.unproved, "stepsExceeded": counts.steps_exceeded,
        "representation": counts.representation
    })
}

fn execution_limit_source(source: &ExecutionLimitSource) -> &'static str {
    match source {
        ExecutionLimitSource::CommandLine => "commandLine",
        ExecutionLimitSource::EntryPackage => "entryPackage",
        ExecutionLimitSource::Default => "default",
    }
}

fn size_limit_value(limit: &ResolvedSizeLimit) -> Value {
    json!({"value": limit.text, "bytes": limit.bytes, "source": execution_limit_source(&limit.source)})
}

/// 選択済みの上限を示す。非実行の報告と実行前の確認で個別の選択を行わない
/// （設計書 06-01「Non-executing inspection report for main」）。
pub(super) fn limits_value(limits: &ExecutionLimits) -> Value {
    json!({
        "maxCallStack": size_limit_value(&limits.max_call_stack),
        "wasmMemory": size_limit_value(&limits.wasm_memory),
        "wasmFuel": {"value": limits.wasm_fuel.value, "source": execution_limit_source(&limits.wasm_fuel.source)},
        "wasmTransfer": size_limit_value(&limits.wasm_transfer)
    })
}

/// main と test は同じ追加解析の欄を返し、既存の complete と独立して読む。
pub(super) fn interval_value(summary: &IntervalAnalysis) -> Value {
    let budget_stops = |stops: IntervalBudgetStops| {
        json!({
            "bodyOperations": stops.body_operations, "bodyItems": stops.body_items,
            "wholeOperations": stops.whole_operations, "wholeItems": stops.whole_items
        })
    };
    json!({
        "basis": "localIntervals",
        "coverage": match summary.coverage {
            IntervalCoverage::All => "all", IntervalCoverage::Some => "some", IntervalCoverage::None => "none"
        },
        "inputDefinitions": summary.input_definitions,
        "unsupportedBodies": summary.unsupported_bodies,
        "bodyBudgetExceeded": summary.body_budget_exceeded,
        "wholeBudgetSkipped": summary.whole_budget_skipped,
        "unidentifiedBodies": summary.unidentified_bodies,
        "phaseStops": {
            "exceeded": budget_stops(summary.phase_stops.exceeded),
            "unidentified": budget_stops(summary.phase_stops.unidentified),
            "depth": summary.phase_stops.depth, "other": summary.phase_stops.other
        },
        "usage": {
            "operations": summary.usage.operations, "savedItems": summary.usage.saved_items,
            "peakItems": summary.usage.peak_items, "maxBodyOperations": summary.usage.max_body_operations,
            "maxBodyItems": summary.usage.max_body_items
        }
    })
}

pub(super) fn source_id(target_id: &str, file: FileId) -> String {
    format!("{target_id}:s{}", file.0)
}

/// 元のソースの全バイト列を識別する。表示のための改行・UTF-8 の変換を挟まない。
pub(super) fn sources(sources: &SourceTable, target_id: &str) -> Vec<Value> {
    sources.iter().map(|(file, source)| json!({
        "sourceId": source_id(target_id, file),
        "displayPath": source.name(),
        "kind": match source.kind() { SourceKind::User => "user", SourceKind::Prelude => "prelude" },
        "contentHash": super::content_hash::value(source.text())
    })).collect()
}

/// 既存の renderer を使い、診断の二つ目の形式を作らない。
pub(super) fn diagnostic_value(
    diag: &Diagnostic,
    sources: &SourceTable,
) -> Result<Value, InternalError> {
    serde_json::from_str(&render::render_json_line(diag, sources)).map_err(|error| InternalError {
        stage: "check",
        message: format!("invalid rendered diagnostic JSON: {error}"),
    })
}

// 深い AST を段のスレッドから返さないため、main の報告は検査済みの表がある間に作る
// （設計書 02-01「Function calls and the language implementation stack」）。
pub(super) fn main_value(
    program: &CheckedProgram,
    sources: &SourceTable,
    observe: &CheckObservation,
) -> Result<Value, InternalError> {
    let main = super::inspection::main_contract(program)?;
    if sources.get(main.location.file).is_none() {
        return Err(InternalError {
            stage: "check",
            message: "main location source missing".into(),
        });
    }
    let location: Value = serde_json::from_str(&render::json_location(main.location, "", sources))
        .map_err(|error| InternalError {
            stage: "check",
            message: format!("invalid rendered location JSON: {error}"),
        })?;
    Ok(json!({
        "symbol": main.name, "location": location,
        "effects": main.bounds.value()?,
        "contracts": contracts_value(&main, program, sources, observe)?,
        "processShellReference": match super::inspection::shell_reference(program)? {
            ShellReference::Present => "present", ShellReference::Absent => "absent",
            ShellReference::Unknown => "unknown",
        },
        "shellReferenceScope": "checkedProgram"
    }))
}

/// 元の入口の形から二欄を決め、報告の読み手がパスから根の由来を推測せずに済むようにする
/// （設計書 06-01「Non-executing inspection report for main」「Non-executing inspection report for tests」）。
pub(super) fn entry_form_and_root_source(form: EntryForm) -> (&'static str, &'static str) {
    match form {
        EntryForm::SingleFile => ("singleFile", "entryParent"),
        EntryForm::Project => ("project", "projectRoot"),
    }
}

fn value(
    context: &ReportContext<'_>,
    inspection: Option<Result<Value, InternalError>>,
    aliases: Option<&ProofStepAliases>,
) -> Result<(Value, u8), InternalError> {
    if context.dev_report_failure {
        return Err(InternalError {
            stage: "check",
            message: "BENITOITE_DEV_PANIC=check-report".into(),
        });
    }
    let checked = &context.checked;
    let prelude_failure = prelude_error(checked).map(|error| {
        render::render_one_text(
            error,
            &checked.sources,
            render::TextOptions { color: false },
        )
    });
    let mut diagnostics = checked.diagnostics.clone();
    let mut main = Value::Null;
    let mut status = "checkError";
    let mut code = EXIT_CHECK;
    if let Some(message) = prelude_failure {
        diagnostics = vec![internal_diagnostic(
            "check",
            &message,
            None,
            FaultThread::Stage,
        )];
    }
    if diagnostics
        .iter()
        .any(|diag| diag.kind == ReportKind::Internal)
    {
        status = "internalError";
        code = EXIT_INTERNAL;
    } else if !diagnostics.iter().any(Diagnostic::is_error) {
        let inspected = inspection
            .ok_or_else(|| InternalError {
                stage: "check",
                message: "inspection result missing".into(),
            })
            .and_then(|inspection| inspection);
        match inspected {
            Ok(value) => {
                main = value;
                status = "ok";
                code = EXIT_OK;
            }
            Err(error) => {
                diagnostics.push(internal_diagnostic(
                    error.stage,
                    &error.message,
                    None,
                    FaultThread::Stage,
                ));
                status = "internalError";
                code = EXIT_INTERNAL;
            }
        }
    }
    let diagnostics = diagnostics
        .iter()
        .map(|diag| diagnostic_value(diag, &checked.sources))
        .collect::<Result<Vec<_>, _>>()?;
    let sources = sources(&checked.sources, "t0");
    let source_ids = checked
        .sources
        .iter()
        .map(|(file, _)| source_id("t0", file))
        .collect::<Vec<_>>();
    let diagnostic_targets = diagnostics
        .iter()
        .enumerate()
        .map(|(index, _)| {
            json!({ "diagnosticIndex": index,
            "targetId": context.entry.as_ref().map(|_| "t0") })
        })
        .collect::<Vec<_>>();
    let aggregate = main.get("effects").cloned().unwrap_or(Value::Null);
    let proof_steps = match aliases {
        Some(aliases) => checked_proof_steps_value(checked, aliases)?,
        // 報告の組み立てが失敗した場合は、失敗した材料で JSON を再構築しない。
        None => Value::Null,
    };
    let limits = checked.limits.as_ref().map_or(Value::Null, limits_value);
    let targets = context.entry.iter().map(|entry| {
        let (entry_form, root_source) = entry_form_and_root_source(entry.form);
        json!({
            "targetId": "t0", "requestIndex": 0, "entry": entry.display_name,
            "root": entry.root.display().to_string(), "entryForm": entry_form, "rootSource": root_source,
            "sourceId": checked.entry.map(|file| source_id("t0", file)),
            "kind": "main", "status": status, "complete": code == EXIT_OK, "main": main,
            "intervalAnalysis": interval_value(&checked.interval_analysis),
            "proofSteps": proof_steps, "limits": limits
        })
    }).collect::<Vec<_>>();
    let source_sets = context
        .entry
        .iter()
        .map(|_| {
            json!({
                "targetId": "t0", "sourceIds": source_ids
            })
        })
        .collect::<Vec<_>>();
    Ok((
        json!({
            "schemaVersion": 1, "kind": "checkReport", "producer": build_info::producer(),
            "status": status, "complete": code == EXIT_OK, "targetsComplete": context.entry.is_some(), "executed": false,
            "requestedTargets": [{ "requestIndex": 0, "path": context.script.display().to_string() }],
            "targets": targets,
            "intervalAnalysis": interval_value(&checked.interval_analysis),
            "proofSteps": proof_steps, "limits": limits,
            "sources": sources, "sourceSets": source_sets,
            "aggregateEffects": aggregate, "diagnostics": diagnostics, "diagnosticTargets": diagnostic_targets
        }),
        code,
    ))
}

/// 入口を確定できない使い方の誤りも、認識済みの報告の共通欄で返す。
pub(super) fn usage_error(env: &CliEnv, script: Option<&Path>, detail: &str) -> u8 {
    let value = usage_value(script, detail);
    write_message(env, &format!("{value}\n"), EXIT_CHECK)
}

fn usage_value(script: Option<&Path>, detail: &str) -> Value {
    let requested_targets = script
        .map(|path| json!({ "requestIndex": 0, "path": path.display().to_string() }))
        .into_iter()
        .collect::<Vec<_>>();
    // kind:check・code:null は報告内の使い方の誤りだけに用いる。
    // 既存の診断ストリームへは追加しない（設計書 02-10「JSON format」）。
    json!({
        "schemaVersion": 1, "kind": "checkReport", "producer": build_info::producer(),
        "status": "usageError", "complete": false, "targetsComplete": false, "executed": false,
        "requestedTargets": requested_targets, "targets": [], "sources": [], "sourceSets": [],
        "aggregateEffects": null,
        "intervalAnalysis": interval_value(&IntervalAnalysis::default()),
        "diagnostics": [{ "kind": "check", "severity": "error", "code": null,
            "message": detail, "primary": null, "secondary": [], "notes": [], "helps": [] }],
        "diagnosticTargets": [{ "diagnosticIndex": 0, "targetId": null }]
    })
}

fn write_message(env: &CliEnv, message: &str, code: u8) -> u8 {
    let written = super::write_plain(&env.stdout, message);
    if written == EXIT_OK { code } else { written }
}

fn prepare_value(
    context: &mut ReportContext<'_>,
    options: &Options,
    env: &CliEnv,
) -> Result<(Value, u8), Box<Diagnostic>> {
    let entry = match options.root.as_deref() {
        Some(root) => crate::cli::filesystem::entry_spec_with_root(context.script, root),
        None => crate::cli::filesystem::entry_spec(context.script),
    };
    let entry = match entry {
        Ok(entry) => entry,
        Err(error) => {
            return Ok((
                usage_value(Some(context.script), &error.detail()),
                EXIT_CHECK,
            ));
        }
    };
    // 入口を特定した後、読み込みの前に開く。開けなければ報告の中の使い方の誤りにする
    // （設計書 06-01「Profiler options」）。中身は検査の終わりに書く。
    context.profile_file = match options
        .profiler
        .as_ref()
        .map(|profiler| super::profiler::open(profiler, &env.working_directory))
        .transpose()
    {
        Ok(file) => file,
        Err(detail) => return Ok((usage_value(Some(context.script), &detail), EXIT_CHECK)),
    };
    context.entry = Some(entry);
    let entry = context.entry.as_ref().ok_or_else(|| {
        Box::new(internal_diagnostic(
            "check",
            "selected entry missing",
            None,
            FaultThread::Main,
        ))
    })?;
    // 起点は検査の前に一度だけ観測し、報告の組み立ての途中で読み直さない。
    let observe = CheckObservation::observe(entry, &env.working_directory);
    let prepared = super::prepare_script(
        entry,
        options,
        false,
        Some(&observe),
        env.dev_panic,
        env.dev_proof_attempts,
        &super::WasmOptions::default(),
    )?;
    context.checked = prepared.checked;
    context.check_profile = prepared.check_profile;
    value(
        context,
        prepared.inspection,
        Some(&prepared.proof_step_aliases),
    )
    .map_err(|error| {
        Box::new(internal_diagnostic(
            error.stage,
            &error.message,
            None,
            FaultThread::Main,
        ))
    })
}

/// main を必須として一度検査し、利用者の関数を実行せずに報告する。
pub(super) fn run_check(options: Options, script: PathBuf, env: CliEnv) -> u8 {
    let mut context = ReportContext {
        script: &script,
        entry: None,
        checked: CheckResult {
            sources: Arc::new(SourceTable::new()),
            entry: None,
            diagnostics: Vec::new(),
            interval_analysis: Default::default(),
            proof_steps: Default::default(),
            limits: None,
            typecheck_started: false,
            program: None,
            ide: None,
        },
        profile_file: None,
        check_profile: None,
        dev_report_failure: env.dev_panic == super::DevPanic::CheckReport,
    };
    // JSON の直列化までを捕捉し、書き始めた後は再報告しない。部分的な出力に
    // 二つ目の JSON を継ぎ足さないためである（設計書 06-01「Non-executing inspection report for main」）。
    let response = panic_boundary::catch(|| {
        prepare_value(&mut context, &options, &env)
            .map(|(value, code)| (format!("{value}\n"), code))
    });
    let result = match response {
        Ok(Ok(response)) => Ok(response),
        Ok(Err(diagnostic)) => Err(diagnostic),
        Err(panic) => Err(Box::new(internal_diagnostic(
            "check",
            &panic.message,
            Some(&panic),
            FaultThread::Main,
        ))),
    };
    let (message, code) = match result {
        Ok(response) => response,
        Err(diagnostic) => {
            // 失敗した組立の途中の診断は再利用せず、確定した入口とソースだけを残す。
            context.checked.diagnostics = vec![*diagnostic];
            match value(&context, None, None) {
                Ok((value, code)) => (format!("{value}\n"), code),
                Err(error) => {
                    // 代わりの報告も組み立てられなければ、報告を書かずに処理系の不具合を標準エラー出力に書く。
                    // その後もプロファイルは書く（設計書 06-01「Profiler options」）。
                    let exit_code = super::write_internal(
                        &env,
                        options.diagnostics,
                        &context.checked.sources,
                        error.stage,
                        &error.message,
                        None,
                        FaultThread::Main,
                    );
                    write_profile(
                        &mut context,
                        super::profile::EndKind::InternalError,
                        exit_code,
                        &env,
                    );
                    return exit_code;
                }
            }
        }
    };
    let exit_code = write_message(&env, &message, code);
    // 検査の報告を標準出力に書いた後に、検査のプロファイルをファイルに書く。報告の欄は替えない
    // （設計書 06-01「Check profile」）。終わり方は報告の終了状態から決める。
    write_profile(
        &mut context,
        super::profile::EndKind::of_check(code),
        exit_code,
        &env,
    );
    exit_code
}

/// `--profiler-output` で開いたファイルがあれば、検査のプロファイルを一度だけ書く（設計書 06-01「Check profile」）。
fn write_profile(
    context: &mut ReportContext<'_>,
    end: super::profile::EndKind,
    exit_status: u8,
    env: &CliEnv,
) {
    if let Some(file) = context.profile_file.take() {
        let input = super::profile::CheckProfileInput {
            end,
            exit_status,
            sources: &context.checked.sources,
            counting: context.checked.proof_steps.counting,
            profile: context.check_profile.as_ref(),
        };
        super::profile::write_check(file, &input, &env.stderr);
    }
}

#[cfg(test)]
mod tests {
    use super::{ProofMeasures, ProofStepsSummary, SourceTable, json, proof_steps_value};
    use benitoite_core::pipeline::proof_steps::{MeasureSummary, ProofStepAliases};

    // 各量で値を変え、累計と最大も違う値にする。実 CLI の単位と大小の検査だけでは、
    // 値の参照先を取り違えても検出できない（設計書 06-01「Non-executing inspection report for main」）。
    #[test]
    fn proof_steps_names_each_measure_and_uses_its_total_and_maximum()
    -> Result<(), benitoite_core::ir::InternalError> {
        let summary = ProofStepsSummary {
            measures: MeasureSummary {
                total: ProofMeasures {
                    input_nodes: 13,
                    generated_constraints: 17,
                    appended_facts: 19,
                    certificate_nodes: 23,
                    branches: 29,
                },
                max_per_query: ProofMeasures {
                    input_nodes: 2,
                    generated_constraints: 3,
                    appended_facts: 5,
                    certificate_nodes: 7,
                    branches: 11,
                },
            },
            ..ProofStepsSummary::default()
        };
        let value = proof_steps_value(
            &summary,
            &SourceTable::new(),
            &ProofStepAliases::default(),
            Ok,
        )?;
        assert_eq!(
            value.get("measures"),
            Some(&json!({
                "inputNodes": {"unit": "node", "total": 13, "maxPerQuery": 2},
                "generatedConstraints": {"unit": "constraint", "total": 17, "maxPerQuery": 3},
                "appendedFacts": {"unit": "fact", "total": 19, "maxPerQuery": 5},
                "certificateNodes": {"unit": "node", "total": 23, "maxPerQuery": 7},
                "branches": {"unit": "branch", "total": 29, "maxPerQuery": 11},
            }))
        );
        Ok(())
    }
}
