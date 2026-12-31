//! 一つの入口の検査からコード生成までを同じ段スレッドで行うための関数。
//! 呼び手は [`super::with_stage_stack`] の中で呼び、検査の状態と IR もそこで捨てる
//! （設計書 02-01「Function calls and the language implementation stack」）。

use super::{
    CheckDetails, CheckRequest, CheckResult, CheckedProgram, CompileError, CompiledProgram,
    CoreProgram, EntrySpec, ModuleFs, check_stages_counted, source_location,
};
use crate::base::{SourceTable, Span};
use crate::diag::internal::{FaultThread, internal_diagnostic};
use crate::diag::panic::{PanicReport, catch};
use crate::ir::InternalError;
use crate::typeck::StdlibBodies;
use std::collections::HashSet;
use std::marker::PhantomData;
use std::sync::Arc;

/// [`super::with_stage_stack`] が渡す、段スレッド上であることの証人。
/// 借用は呼び出しの間だけ有効で、値も参照も別のスレッドには渡せない。
pub struct StageStack<'a> {
    marker: PhantomData<(*mut (), &'a ())>,
}

impl StageStack<'_> {
    pub(super) fn new_on_stage_thread() -> Self {
        Self {
            marker: PhantomData,
        }
    }
}

/// `STAGE_STACK_BYTES` の段スレッド上で、到達する標準本体だけを検査する。
pub fn check_reachable(
    stack: &StageStack<'_>,
    entry: &EntrySpec,
    fs: &(dyn ModuleFs + Sync),
    request: CheckRequest<'_>,
) -> (CheckResult, CheckDetails) {
    check_with_details(stack, entry, fs, request, None, StdlibBodies::Reachable)
}

/// `STAGE_STACK_BYTES` の段スレッド上で、文書例の位置と検査する標準本体の範囲を指定して検査する。
pub fn check_with_details(
    stack: &StageStack<'_>,
    entry: &EntrySpec,
    fs: &(dyn ModuleFs + Sync),
    request: CheckRequest<'_>,
    origin: Option<source_location::DocOrigin<'_>>,
    bodies: StdlibBodies,
) -> (CheckResult, CheckDetails) {
    let mut details = CheckDetails::default();
    let result = check_into(stack, entry, fs, request, &mut details, origin, bodies);
    (result, details)
}

pub(super) fn check_into(
    _stack: &StageStack<'_>,
    entry: &EntrySpec,
    fs: &(dyn ModuleFs + Sync),
    request: CheckRequest<'_>,
    details: &mut CheckDetails,
    origin: Option<source_location::DocOrigin<'_>>,
    bodies: StdlibBodies,
) -> CheckResult {
    catch(|| check_stages_counted(entry, fs, request, details, origin, bodies))
        .unwrap_or_else(|panic| check_failure(&panic.message, Some(&panic)))
}

pub(super) fn check_failure(message: &str, panic: Option<&PanicReport>) -> CheckResult {
    CheckResult {
        sources: Arc::new(SourceTable::new()),
        entry: None,
        diagnostics: vec![internal_diagnostic(
            "check",
            message,
            panic,
            FaultThread::Stage,
        )],
        interval_analysis: Default::default(),
        proof_steps: Default::default(),
        limits: None,
        typecheck_started: false,
        program: None,
        ide: None,
    }
}

/// `STAGE_STACK_BYTES` の段スレッド上で検査済みのプログラムを脱糖する。
pub fn desugar(
    _stack: &StageStack<'_>,
    checked: &CheckedProgram,
) -> Result<CoreProgram, InternalError> {
    crate::ir::desugar::desugar(
        &checked.modules,
        &checked.asts,
        &checked.resolved,
        &checked.types,
    )
}

/// `STAGE_STACK_BYTES` の段スレッド上で、[`super::compile`] と同じ網羅判定を使ってコードを生成する。
pub fn compile(
    _stack: &StageStack<'_>,
    core: &CoreProgram,
    sources: Arc<SourceTable>,
    narrowed: &HashSet<Span>,
) -> Result<CompiledProgram, CompileError> {
    use crate::bytecode::codegen::{CodegenError, codegen};
    use crate::ir::decision::{LowerError, lower_program_with};

    let lower = lower_program_with(core, narrowed).map_err(|error| match error {
        LowerError::Limit(diags) => CompileError::Limit(diags),
        LowerError::Internal(error) => CompileError::Internal(error),
    })?;
    codegen(&lower, sources).map_err(|error| match error {
        CodegenError::Limit(diags) => CompileError::Limit(diags),
        CodegenError::Internal(error) => CompileError::Internal(error),
    })
}
