//! テスト入口の検査と部分結果を単一 JSON へまとめる（設計書 06-04「Non-executing test inspection」、
//! 06-01「Non-executing inspection report for tests」）。

use std::path::PathBuf;

use serde_json::{Value, json};

use super::*;
use crate::cli::check_report::{
    CheckObservation, checked_proof_steps_value, diagnostic_value, entry_form_and_root_source,
    interval_value, limits_value, source_id, sources,
};
use crate::cli::inspection::{EffectSummary, ShellReference};
use benitoite_core::diag::internal::internal_diagnostic;
use benitoite_core::modules::settings::ExecutionLimits;
use benitoite_core::typeck::IntervalAnalysis;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Ok,
    CheckError,
    InternalError,
    Interrupted,
}

impl Status {
    fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::CheckError => "checkError",
            Self::InternalError => "internalError",
            Self::Interrupted => "interrupted",
        }
    }

    fn exit(self) -> u8 {
        match self {
            Self::Ok => EXIT_OK,
            Self::CheckError => EXIT_CHECK,
            Self::InternalError => EXIT_INTERNAL,
            Self::Interrupted => EXIT_INTERRUPTED,
        }
    }
}

struct Target {
    selected: SelectedEntry,
    source_id: Option<String>,
    source_ids: Vec<String>,
    sources: Vec<Value>,
    tests: Value,
    shell: ShellReference,
    status: Option<Status>,
    effects: EffectSummary,
    docs: Option<docs::Batch>,
    interval: IntervalAnalysis,
    /// 描画済みの `proofSteps`。ソースの表は入口ごとに捨てるので、検査の直後に描く。
    /// 検査に着手しなかった入口は null とし、件数 0 の集計で補わない。
    proof_steps: Value,
    /// 読み込み前に停止した入口には既定値を補わない。
    limits: Option<ExecutionLimits>,
}

struct Context<'a> {
    paths: &'a [PathBuf],
    targets: Vec<Target>,
    targets_complete: bool,
    /// 通常の診断と同じ順で蓄積し、対象のない設定の診断も並べ替えない。
    diagnostics: Vec<ReportDiagnostic>,
    status: Status,
    active: Option<usize>,
    doc: bool,
}

struct ReportDiagnostic {
    value: Value,
    target_index: Option<usize>,
    doc_example_id: Option<String>,
}

impl ReportDiagnostic {
    fn render(
        diagnostic: &Diagnostic,
        sources: &SourceTable,
        target_index: Option<usize>,
        doc_example_id: Option<&str>,
    ) -> Result<Self, InternalError> {
        Ok(Self {
            value: diagnostic_value(diagnostic, sources)?,
            target_index,
            doc_example_id: doc_example_id.map(str::to_owned),
        })
    }
}

fn report_error(error: InternalError) -> Box<Diagnostic> {
    Box::new(internal_diagnostic(
        error.stage,
        &error.message,
        None,
        FaultThread::Stage,
    ))
}

fn requested(paths: &[PathBuf]) -> Vec<Value> {
    paths
        .iter()
        .enumerate()
        .map(|(index, path)| {
            json!({
                "requestIndex": index, "path": path.display().to_string()
            })
        })
        .collect()
}

/// 認識済みの test の報告モードで使い方の誤りを返す。
pub(in crate::cli::tools) fn usage_error(
    env: &CliEnv,
    paths: &[PathBuf],
    detail: &str,
    doc: bool,
) -> u8 {
    let value = json!({
        "schemaVersion": if doc { 2 } else { 1 }, "kind": "testCheckReport", "producer": crate::cli::build_info::producer(),
        "status": "usageError", "complete": false, "targetsComplete": false, "executed": false,
        "requestedTargets": requested(paths), "targets": [], "sources": [], "sourceSets": [],
        "aggregateEffects": null,
        "intervalAnalysis": interval_value(&IntervalAnalysis::default()),
        "diagnostics": [{ "kind": "check", "severity": "error", "code": null, "message": detail,
            "primary": null, "secondary": [], "notes": [], "helps": [] }],
        "diagnosticTargets": [{ "diagnosticIndex": 0, "targetId": null }]
    });
    write(env, &format!("{value}\n"), EXIT_CHECK)
}

fn internal(message: &str) -> InternalError {
    InternalError {
        stage: text::STAGE_TEST,
        message: message.into(),
    }
}

/// テストごとの契約を報告の項目にする。`observe` があれば、各項目に契約の詳細の `contracts` を
/// 置く（設計書 06-01「Non-executing inspection report for tests」）。版 2 の doc の報告と doc の例は原子を作らず、
/// 欄を置かない。
pub(super) fn inspect_value(
    inspected: TestInspection,
    checked: &CheckResult,
) -> Result<(Value, ShellReference, EffectSummary), InternalError> {
    let TestInspection {
        program: inspection,
        tests: selected,
        contracts,
    } = inspected;
    let mut tests = Vec::new();
    let mut aggregate = EffectSummary::default();
    if inspection.tests.len() != selected.len() {
        return Err(internal("test contract count differs from selected tests"));
    }
    if let Some(contracts) = &contracts
        && contracts.len() != inspection.tests.len()
    {
        return Err(internal(
            "test report atom count differs from selected tests",
        ));
    }
    let mut contracts = contracts.map(Vec::into_iter);
    for (contract, test) in inspection.tests.into_iter().zip(selected) {
        // 束縛と位置を持つ契約だけを報告し、欠落をテストなしに補わない。
        if contract.binding != test.binding || checked.sources.get(contract.location.file).is_none()
        {
            return Err(internal(
                "test contract binding differs or test location source missing",
            ));
        }
        let location: Value = serde_json::from_str(&render::json_location(
            contract.location,
            "",
            &checked.sources,
        ))
        .map_err(|error| internal(&format!("invalid test location JSON: {error}")))?;
        aggregate.extend(&contract.bounds);
        let mut item = json!({ "function": contract.name, "description": test.description, "location": location,
            "effects": contract.bounds.value()? });
        if let Some(contracts) = &mut contracts {
            let value = contracts
                .next()
                .ok_or_else(|| internal("test report atoms missing"))?;
            let object = item
                .as_object_mut()
                .ok_or_else(|| internal("invalid test report item"))?;
            object.insert("contracts".into(), value);
        }
        tests.push(item);
    }
    Ok((
        Value::Array(tests),
        inspection.process_shell_reference,
        aggregate,
    ))
}

fn diagnose(context: &mut Context<'_>, diagnostic: Diagnostic) -> Result<(), InternalError> {
    context.status = Status::InternalError;
    if let Some(target) = context
        .active
        .and_then(|index| context.targets.get_mut(index))
    {
        target.status = Some(Status::InternalError);
        target.tests = Value::Null;
        target.shell = ShellReference::Unknown;
    }
    context.diagnostics.push(ReportDiagnostic::render(
        &diagnostic,
        &SourceTable::new(),
        context.active,
        None,
    )?);
    Ok(())
}

fn prepare_all(
    context: &mut Context<'_>,
    args: &PathArgs,
    env: &mut CliEnv,
    selection: EntrySelection,
) -> Result<(), Box<Diagnostic>> {
    let check = TestCheck::new(args);
    context.targets_complete = selection.completion.is_ok();
    context.targets = selection
        .entries
        .into_iter()
        .map(|selected| Target {
            selected,
            source_id: None,
            source_ids: Vec::new(),
            sources: Vec::new(),
            tests: Value::Null,
            shell: ShellReference::Unknown,
            status: None,
            effects: EffectSummary::default(),
            docs: None,
            interval: IntervalAnalysis::default(),
            proof_steps: Value::Null,
            limits: None,
        })
        .collect();
    if let Err(failure) = selection.completion {
        // 指定番号も探索結果の一部として照合する。失敗したディレクトリ内の部分一覧は作らない。
        if context.paths.get(failure.request_index).is_none() {
            return Err(Box::new(internal_diagnostic(
                text::STAGE_TEST,
                "selection failure request missing",
                None,
                FaultThread::Main,
            )));
        }
        let error = match failure.kind {
            SelectionFailureKind::Io(error) => error,
            // `run` が使い方の誤りを報告してから準備を始める。ここへ来たら処理系の不具合である。
            SelectionFailureKind::Usage(_) => {
                return Err(Box::new(internal_diagnostic(
                    text::STAGE_TEST,
                    "usage failure reached test report preparation",
                    None,
                    FaultThread::Main,
                )));
            }
        };
        let diagnostic = DiagBuilder::new(DiagCode::E0101)
            .arg("path", failure.path.display().to_string())
            .arg("reason", error.to_string())
            .note("reason")
            .build();
        context.diagnostics.push(
            ReportDiagnostic::render(&diagnostic, &SourceTable::new(), None, None)
                .map_err(report_error)?,
        );
        context.status = Status::CheckError;
        for target in &mut context.targets {
            target.status = Some(Status::CheckError);
        }
        return Ok(());
    }
    let interrupt = match env.interrupt.take() {
        Some(interrupt) => interrupt,
        None => run::process_interrupt().map_err(|error| {
            Box::new(internal_diagnostic(
                text::STAGE_TEST,
                &error.to_string(),
                None,
                FaultThread::Main,
            ))
        })?,
    };
    context.status = Status::Ok;
    for root in selection.empty_projects {
        if interrupt.requested() {
            context.status = Status::Interrupted;
            return Ok(());
        }
        let checked = check_empty_project(&root, check.request(false));
        if let Some(error) = prelude_error(&checked) {
            let message =
                render::render_one_text(error, &checked.sources, TextOptions { color: false });
            return Err(Box::new(internal_diagnostic(
                "check",
                &message,
                None,
                FaultThread::Stage,
            )));
        }
        // 設定だけの診断にはテストの入口がない。設定のソースで位置を描いて報告全体に置く
        // （設計書 06-01「Non-executing inspection report for tests」）。
        for diagnostic in &checked.diagnostics {
            context.diagnostics.push(
                ReportDiagnostic::render(diagnostic, &checked.sources, None, None)
                    .map_err(report_error)?,
            );
        }
        if checked
            .diagnostics
            .iter()
            .any(|diag| diag.kind == benitoite_core::diag::ReportKind::Internal)
        {
            context.status = Status::InternalError;
            return Ok(());
        }
        if checked.error_count() > 0 {
            context.status = Status::CheckError;
        }
    }
    if args.doc {
        for index in 0..context.targets.len() {
            context.active = Some(index);
            // 通常の test と同じ、各ファイルを始める前の確認点だけを使う。
            if interrupt.requested() {
                context.status = Status::Interrupted;
                break;
            }
            let Some(target) = context.targets.get_mut(index) else {
                break;
            };
            let (prepared, batch) = docs::prepare(
                &target.selected.entry,
                &check,
                PrepareMode::Inspect,
                None,
                None,
            )?;
            target.docs = Some(batch);
            if record_target(context, args, index, prepared)?.is_break() {
                break;
            }
        }
        context.active = None;
        return Ok(());
    }
    // 文書例のない版 1 は、入口を複数のスレッドで準備し、入口の順に写す。中断の印は通常の test と同じく、
    // 各入口を始める前に一度だけ読む（設計書 06-04「Non-executing test inspection」）。
    let entries: Vec<EntrySpec> = context
        .targets
        .iter()
        .map(|target| target.selected.entry.clone())
        .collect();
    let working_directory = env.working_directory.clone();
    let fs = crate::cli::filesystem::ListingCache::default();
    let ending = parallel::in_order(
        entries.len(),
        parallel::worker_count(entries.len()),
        context,
        |_| !interrupt.requested(),
        |index| {
            entries.get(index).map(|entry| {
                // 起点は入口ごとに検査の前に一度だけ観測し、その入口の全てのテストの原子が同じ値を読む
                // （設計書 02-09「Fixing path bases and preparing execution」）。
                let observe = CheckObservation::observe(entry, &working_directory);
                prepare_entry(
                    entry,
                    check.request(false),
                    PrepareMode::Inspect,
                    None,
                    Some(&observe),
                    &fs,
                )
            })
        },
        |context, index, prepared| {
            context.active = Some(index);
            let prepared = prepared.unwrap_or_else(|| {
                Err(Box::new(internal_diagnostic(
                    text::STAGE_TEST,
                    "test report entry missing",
                    None,
                    FaultThread::Stage,
                )))
            });
            match prepared.and_then(|prepared| record_target(context, args, index, prepared)) {
                Ok(ControlFlow::Continue(())) => ControlFlow::Continue(()),
                Ok(ControlFlow::Break(())) => ControlFlow::Break(Ok(())),
                Err(diagnostic) => ControlFlow::Break(Err(diagnostic)),
            }
        },
    );
    match ending {
        parallel::Ending::Completed | parallel::Ending::Stopped(Ok(())) => {}
        parallel::Ending::Declined(index) => {
            context.active = Some(index);
            context.status = Status::Interrupted;
        }
        parallel::Ending::Stopped(Err(diagnostic)) => return Err(diagnostic),
        parallel::Ending::Lost(index) => {
            // 報告していない最初の入口を、内部の誤りの入口にする。
            context.active = Some(index);
            return Err(Box::new(internal_diagnostic(
                text::STAGE_TEST,
                "test check worker ended without a result",
                None,
                FaultThread::Main,
            )));
        }
    }
    context.active = None;
    Ok(())
}

/// 準備した一つの入口の結果を報告の Target と診断に写す。報告の残りの入口へ進まないときは `Break` を返す
/// （設計書 06-01「Non-executing inspection report for tests」）。
fn record_target(
    context: &mut Context<'_>,
    args: &PathArgs,
    index: usize,
    prepared: Prepared,
) -> Result<ControlFlow<()>, Box<Diagnostic>> {
    let Some(target) = context.targets.get_mut(index) else {
        return Err(Box::new(internal_diagnostic(
            text::STAGE_TEST,
            "test report target missing",
            None,
            FaultThread::Stage,
        )));
    };
    let mut checked = prepared.result;
    target.interval = checked.interval_analysis;
    if let Some(error) = prelude_error(&checked) {
        let message =
            render::render_one_text(error, &checked.sources, TextOptions { color: false });
        checked.diagnostics = vec![internal_diagnostic(
            "check",
            &message,
            None,
            FaultThread::Stage,
        )];
    }
    // ソース本文と行表はこの入口だけが所有し、次の入口へ進む前に捨てる。
    // 部分結果には識別情報と描画済みの診断だけを残す（設計書 06-01「Non-executing inspection report for tests」）。
    let id = format!("t{index}");
    target.source_id = checked.entry.map(|file| source_id(&id, file));
    target.source_ids = checked
        .sources
        .iter()
        .map(|(file, _)| source_id(&id, file))
        .collect();
    target.sources = sources(&checked.sources, &id);
    let ordinary = checked
        .diagnostics
        .iter()
        .map(|diagnostic| ReportDiagnostic::render(diagnostic, &checked.sources, Some(index), None))
        .collect::<Result<Vec<_>, _>>()
        .map_err(report_error)?;
    context.diagnostics.extend(ordinary);
    if let Some(batch) = &target.docs {
        for example in &batch.examples {
            if matches!(
                example.example.expectation,
                super::super::doc_examples::Expectation::Error { .. }
            ) {
                continue;
            }
            for diagnostic in &example.checked.diagnostics {
                context.diagnostics.push(
                    ReportDiagnostic::render(
                        diagnostic,
                        &example.checked.sources,
                        Some(index),
                        Some(&example.id),
                    )
                    .map_err(report_error)?,
                );
            }
        }
    }
    // 誤りのある検査でも集計を残す（main の報告と同じ）。版 2 には置かない。
    if !args.doc {
        target.limits = checked.limits.take();
        target.proof_steps = checked_proof_steps_value(&checked, &prepared.proof_step_aliases)
            .map_err(report_error)?;
    }
    if checked
        .diagnostics
        .iter()
        .any(|diag| diag.kind == benitoite_core::diag::ReportKind::Internal)
    {
        target.status = Some(Status::InternalError);
        context.status = Status::InternalError;
        return Ok(ControlFlow::Break(()));
    }
    if checked.diagnostics.iter().any(Diagnostic::is_error) {
        target.status = Some(Status::CheckError);
        context.status = Status::CheckError;
        return Ok(ControlFlow::Continue(()));
    }
    let inspection = prepared
        .inspection
        .ok_or_else(|| {
            Box::new(internal_diagnostic(
                text::STAGE_TEST,
                "inspection result missing",
                None,
                FaultThread::Stage,
            ))
        })?
        .map_err(report_error)?;
    let (tests, shell, effects) = inspect_value(inspection, &checked).map_err(report_error)?;
    target.tests = tests;
    target.shell = shell;
    target.effects = effects;
    target.status = Some(Status::Ok);
    if let Some(batch) = &target.docs {
        for example in &batch.examples {
            if let Some(effects) = example.execution_effects() {
                target.effects.extend(effects);
            }
            if !example.complete() {
                let status = if example
                    .checked
                    .diagnostics
                    .iter()
                    .any(|d| d.kind == benitoite_core::diag::ReportKind::Internal)
                {
                    Status::InternalError
                } else {
                    Status::CheckError
                };
                target.status = Some(status);
                context.status = status;
                if status == Status::InternalError {
                    break;
                }
            }
        }
    }
    if context.status == Status::InternalError {
        return Ok(ControlFlow::Break(()));
    }
    Ok(ControlFlow::Continue(()))
}

fn value(context: &Context<'_>) -> Result<Value, InternalError> {
    let mut targets = Vec::new();
    let mut all_sources = Vec::new();
    let mut source_sets = Vec::new();
    let mut aggregate = EffectSummary::default();
    let mut intervals = Vec::new();
    for (index, target) in context.targets.iter().enumerate() {
        let id = format!("t{index}");
        let status = target.status.unwrap_or(context.status);
        let shell = match target.shell {
            ShellReference::Present => "present",
            ShellReference::Absent => "absent",
            ShellReference::Unknown => "unknown",
        };
        let interval = if let Some(batch) = &target.docs {
            let missing = IntervalAnalysis::default();
            IntervalAnalysis::aggregate(
                std::iter::once(&target.interval)
                    .chain(
                        batch
                            .examples
                            .iter()
                            .map(|example| &example.checked.interval_analysis),
                    )
                    .chain((!batch.complete).then_some(&missing)),
            )
        } else {
            target.interval
        };
        intervals.push(interval);
        let entry = &target.selected.entry;
        let (entry_form, root_source) = entry_form_and_root_source(entry.form);
        let Value::Object(mut target_value) = json!({
            "targetId": id, "requestIndex": target.selected.request_index,
            "entry": entry.display_name, "root": entry.root.display().to_string(),
            "entryForm": entry_form, "rootSource": root_source,
            "sourceId": target.source_id, "kind": "tests",
            "status": status.as_str(), "complete": target.status == Some(Status::Ok), "tests": target.tests,
            "processShellReference": shell, "shellReferenceScope": "checkedProgram",
            "intervalAnalysis": interval_value(&interval)
        }) else {
            return Err(internal("test report target is not an object"));
        };
        if context.doc {
            target_value.insert("docExamples".into(), Value::Null);
            target_value.insert("ignoredDocBlocks".into(), Value::Null);
        } else {
            target_value.insert("proofSteps".into(), target.proof_steps.clone());
            target_value.insert(
                "limits".into(),
                target.limits.as_ref().map_or(Value::Null, limits_value),
            );
        }
        all_sources.extend(target.sources.iter().cloned());
        let mut ids = target.source_ids.clone();
        if let Some(batch) = &target.docs {
            let mut examples = Vec::new();
            for (doc_index, example) in batch.examples.iter().enumerate() {
                examples.push(example.check_value(&id, doc_index)?);
                let doc_sources = example.source_values(&id, doc_index);
                ids.extend(
                    doc_sources
                        .iter()
                        .filter_map(|source| source["sourceId"].as_str().map(str::to_owned)),
                );
                all_sources.extend(doc_sources);
            }
            if batch.complete {
                target_value.insert("docExamples".into(), Value::Array(examples));
                target_value.insert("ignoredDocBlocks".into(), json!(batch.ignored));
            }
        }
        targets.push(Value::Object(target_value));
        source_sets.push(json!({ "targetId": id, "sourceIds": ids }));
        aggregate.extend(&target.effects);
    }
    let diagnostics: Vec<_> = context
        .diagnostics
        .iter()
        .map(|entry| &entry.value)
        .collect();
    let diagnostic_targets: Vec<_> = context
        .diagnostics
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let target = entry.target_index.map(|index| format!("t{index}"));
            match &entry.doc_example_id {
                Some(id) => {
                    json!({"diagnosticIndex": index, "targetId": target, "docExampleId": id})
                }
                None => json!({"diagnosticIndex": index, "targetId": target}),
            }
        })
        .collect();
    Ok(json!({
        "schemaVersion": if context.doc { 2 } else { 1 }, "kind": "testCheckReport", "producer": crate::cli::build_info::producer(),
        "status": context.status.as_str(), "complete": context.status == Status::Ok, "targetsComplete": context.targets_complete, "executed": false,
        "requestedTargets": requested(context.paths), "targets": targets, "sources": all_sources, "sourceSets": source_sets,
        "intervalAnalysis": interval_value(&if context.targets_complete {
            IntervalAnalysis::aggregate(&intervals)
        } else { IntervalAnalysis::default() }),
        "aggregateEffects": if context.status == Status::Ok { aggregate.value()? } else { Value::Null },
        "diagnostics": diagnostics, "diagnosticTargets": diagnostic_targets
    }))
}

fn write(env: &CliEnv, message: &str, code: u8) -> u8 {
    let written = crate::cli::write_plain(&env.stdout, message);
    if written == EXIT_OK { code } else { written }
}

/// 一回の探索と非実行の準備から、部分結果を保持して単一報告を返す。
pub(super) fn run(args: PathArgs, mut env: CliEnv) -> u8 {
    let selection = select_test_entries(&args.paths, args.root.as_deref());
    if let Err(failure) = &selection.completion
        && let SelectionFailureKind::Usage(detail) = &failure.kind
    {
        // 報告モードでも、根の指定の使い方の誤りは usageError の報告に収める
        // （設計書 06-01「Non-executing inspection report for tests」）。
        return usage_error(&env, &args.paths, detail, args.doc);
    }
    let mut context = Context {
        paths: &args.paths,
        targets: Vec::new(),
        targets_complete: false,
        diagnostics: Vec::new(),
        status: Status::InternalError,
        active: None,
        doc: args.doc,
    };
    let response = panic_boundary::catch(|| {
        if env.dev_panic == crate::cli::DevPanic::Tool {
            crate::cli::development_tool_panic();
        }
        prepare_all(&mut context, &args, &mut env, selection)?;
        value(&context)
            .map(|value| format!("{value}\n"))
            .map_err(|error| {
                Box::new(internal_diagnostic(
                    error.stage,
                    &error.message,
                    None,
                    FaultThread::Main,
                ))
            })
    });
    let result = match response {
        Ok(result) => result,
        Err(panic) => Err(Box::new(internal_diagnostic(
            text::STAGE_TEST,
            &panic.message,
            Some(&panic),
            FaultThread::Main,
        ))),
    };
    let message = match result {
        Ok(message) => message,
        Err(diagnostic) => {
            match diagnose(&mut context, *diagnostic).and_then(|()| value(&context)) {
                Ok(value) => format!("{value}\n"),
                Err(error) => {
                    return write_internal(
                        &env,
                        args.diagnostics,
                        &SourceTable::new(),
                        error.stage,
                        &error.message,
                        None,
                        FaultThread::Main,
                    );
                }
            }
        }
    };
    write(&env, &message, context.status.exit())
}
