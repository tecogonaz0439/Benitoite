//! `benitoite test`（設計書 06-04「Test execution」「Reporting results」、06-01「`test` command line (first release)」、
//! 02-11「Test execution」）。テストは一つずつ別の実行として順に動かす。

mod check_report;
mod docs;
mod parallel;
mod profile;
pub mod report;
pub(super) use check_report::usage_error as check_usage_error;

#[cfg(test)]
mod tests;

use benitoite_core::base::{BindingId, Span};
use benitoite_core::bytecode::program::MainKind;
use benitoite_core::diag::internal::{FaultThread, internal_diagnostic};
use benitoite_core::diag::render;
use benitoite_core::diag::{CallTrace, Diagnostic, TraceFrame};
use benitoite_core::ir::InternalError;
use benitoite_vm::runtime::assert::AssertOp;

/// テストの関数一つ（06-04「Test functions」）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TestFn {
    /// 関数の名前
    pub function: String,
    /// `@test("…")` の説明。省いたときは `None`
    pub description: Option<String>,
    /// 関数の名前の span（JSON の `location`）
    pub location: Span,
    pub binding: BindingId,
    /// 戻り値の型
    pub kind: MainKind,
}

/// 失敗の理由と詳細（06-04「Reporting results」の表）。
#[derive(Clone, PartialEq, Debug)]
pub enum Failure {
    /// `Assert` の確認の失敗
    Assert {
        op: AssertOp,
        message: String,
        left: Option<String>,
        right: Option<String>,
        /// 失敗した確認の位置（操作を呼んだ命令の由来位置）
        primary: Option<Span>,
        trace: CallTrace,
        task_origins: Vec<TraceFrame>,
        /// 止める途中の解放の失敗の注記
        notes: Vec<String>,
    },
    /// `Result.Error(message)` を返した
    Error { message: String },
    /// 実行時エラーか資源の不足（解放の失敗の注記を加えた報告）
    Runtime { report: Box<Diagnostic> },
    /// `Process.exit` で止まった。`reports` は止める途中の解放の失敗の報告
    Exit {
        code: u8,
        die_failure: Option<benitoite_vm::vm::DieFailure>,
        reports: Vec<Diagnostic>,
    },
}

/// テスト一つの結果。
#[derive(Clone, PartialEq, Debug)]
pub struct TestResult {
    pub test: TestFn,
    /// 成功なら `None`
    pub failure: Option<Failure>,
    /// 捕らえた標準出力と標準エラー出力
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// 集計（06-04「Reporting results」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Summary {
    pub passed: u32,
    pub failed: u32,
    /// 検査の拒否や中断などで実行しなかった入口の数
    pub files_not_run: u32,
    /// 中断の要求で終えたか
    pub interrupted: bool,
}

/// 報告の文（02-10「Message language」、06-04「Reporting results」）。`{名前}` は埋める値。
pub mod text {
    pub const TEST_LINE: &str = "test {file}: {name} ... {outcome}";
    pub const OUTCOME_OK: &str = "ok";
    pub const OUTCOME_FAILED: &str = "FAILED";
    pub const FAILURES: &str = "failures:";
    pub const FAILURE_HEADER: &str = "---- {file}: {name} ----";
    /// `{operation}` は `Assert.equal` など
    pub const ASSERT_FAILED: &str = "assertion failed: {operation}";
    pub const LEFT: &str = "  left:  {value}";
    pub const RIGHT: &str = "  right: {value}";
    pub const MESSAGE: &str = "  message: {value}";
    pub const RETURNED_ERROR: &str = "returned `Result.Error`: {message}";
    pub const EXITED: &str = "called `Process.exit` with status {code}";
    pub const CAPTURED_STDOUT: &str = "---- captured stdout ----";
    pub const CAPTURED_STDERR: &str = "---- captured stderr ----";
    /// `{outcome}` は `OUTCOME_OK` か `OUTCOME_FAILED`
    pub const RESULT: &str = "test result: {outcome}. {passed} passed; {failed} failed";
    pub const FILES_NOT_RUN: &str = "; {count} files not run";
    pub const INTERRUPTED: &str = "; interrupted";
    /// 処理系の不具合の報告（`internal_diagnostic`）の段の名前
    pub const STAGE_TEST: &str = "test";
    /// `"exit"` の JSON の注記の前に付ける語（`codes::text::RELEASE_WHILE_STOPPING` と同じ文にする）
    pub(super) const RELEASE_STOPPING_PREFIX: &str = "while stopping, ";
    /// `"exit"` の JSON の注記で、報告の文と失敗の理由の間に置く語
    pub(super) const RELEASE_STOPPING_REASON_SEPARATOR: &str = ": ";
}

use std::{
    collections::BTreeMap,
    ops::ControlFlow,
    path::{Path, PathBuf},
};

use super::args::{PathArgs, PathTool};
use crate::cli::check_report::RenderedContract;
use crate::cli::filesystem::RealFs;
use crate::cli::profiler::ProfileFile;
use crate::cli::{
    CliEnv, EffectLimit, PreflightFormat, WasmOptions, execution_vm_config, wasm::WasmStatistics,
};
use benitoite_core::base::FileId;
use benitoite_core::modules::settings::{ExecutionLimits, LimitOverrides};
use benitoite_core::modules::{DirEntryName, EntryForm, EntrySpec, ModuleFs};
use benitoite_core::pipeline::CheckedProgram;
use benitoite_core::pipeline::proof_steps::ProofStepAliases;
use benitoite_vm::runtime::sched::parts::HttpProxy;
use benitoite_vm::vm::profile::ProfilerConfig;
use benitoite_wasmhost::external::{ExternalSession, stats::ExecutionOptions};

/// `benitoite test` を実行し、終了状態を返す（設計書 06-04「Reporting results」）。
pub fn run_test_command(args: PathArgs, env: CliEnv) -> u8 {
    run_test_with_externals(
        args,
        env,
        &WasmOptions::default(),
        &mut WasmStatistics::default(),
    )
}
pub(super) fn run_test_with_externals(
    args: PathArgs,
    env: CliEnv,
    wasm: &WasmOptions,
    statistics: &mut WasmStatistics,
) -> u8 {
    if args.doc {
        return docs::run(args, env, wasm, statistics);
    }
    if args.report.is_some() {
        return check_report::run(args, env);
    }
    let format = args.diagnostics;
    let selection = select_test_entries(&args.paths, args.root.as_deref());
    let entries = match selection.completion {
        Ok(()) => selection.entries,
        Err(failure) => match failure.kind {
            SelectionFailureKind::Usage(detail) => {
                return crate::cli::usage_error(&env, &detail);
            }
            SelectionFailureKind::Io(error) => {
                let profile_file = match open_profile_on_discovery_failure(&args, &env) {
                    Ok(file) => file,
                    Err(code) => return code,
                };
                // 読めないディレクトリはテストを一つも実行せずに終える。
                let diag = DiagBuilder::new(DiagCode::E0101)
                    .arg("path", failure.path.display().to_string())
                    .arg("reason", error.to_string())
                    .note("reason")
                    .build();
                write_report(&env, format, &SourceTable::new(), &diag);
                profile::write_discovery_failure(
                    profile_file,
                    args.profiler.as_ref(),
                    EXIT_CHECK,
                    &env,
                );
                return EXIT_CHECK;
            }
        },
    };
    let mut runner = match Runner::new(&args, env, wasm, statistics) {
        Ok(runner) => runner,
        Err(code) => return code,
    };
    // 測るときは、どの終わり方でも一度だけプロファイルを書く（設計書 06-01「Profiler options」、
    // 02-11「Test execution」）。途中の戻りもここに戻るよう、本体を一つの関数にまとめる。
    let code = run_entries(&mut runner, &args, entries, &selection.empty_projects);
    runner.write_profile(code);
    code
}

fn run_entries(
    runner: &mut Runner<'_>,
    args: &PathArgs,
    entries: Vec<SelectedEntry>,
    empty_projects: &[PathBuf],
) -> u8 {
    if args.allow_effects.is_some() {
        return runner.run_limited(entries, empty_projects);
    }
    let rejected = match runner.validate_empty_projects(empty_projects) {
        Ok(rejected) => rejected,
        Err(EXIT_INTERRUPTED) => {
            runner.summary.interrupted = true;
            return runner.finish();
        }
        Err(code) => return code,
    };
    if runner.mode == PrepareMode::Inspect {
        return match check_in_parallel(runner, args, &entries) {
            Ok(()) => runner.finish_with_project_rejection(rejected),
            Err(code) => code,
        };
    }
    for (index, selected) in entries.iter().enumerate() {
        let entry = &selected.entry;
        if runner.interrupt.requested() {
            runner.summary.interrupted = true;
            break;
        }
        let prepared = match runner.prepare(entry) {
            Ok(prepared) => prepared,
            Err(code) => return code,
        };
        let target = format!("t{index}");
        runner.add_profile_sources(&prepared.result.sources, &target);
        runner.add_profile_stages(&prepared);
        runner.profile_target = target;
        match runner.run_prepared(selected, prepared) {
            Flow::Continue => {}
            Flow::Interrupted => {
                runner.summary.interrupted = true;
                break;
            }
            Flow::Exit(code) => return code,
        }
    }
    runner.finish_with_project_rejection(rejected)
}

/// 使い方の確かめが全て通った後に、プロファイルのファイルを開く（設計書 06-01「Profiler options」）。
/// 開けなければ使い方の誤りを書いて、その終了状態を返す。
fn open_profile(args: &PathArgs, env: &CliEnv) -> Result<Option<ProfileFile>, u8> {
    args.profiler
        .as_ref()
        .map(|profiler| crate::cli::profiler::open(profiler, &env.working_directory))
        .transpose()
        .map_err(|detail| crate::cli::usage_error(env, &detail))
}

/// 入口の探索が読めないディレクトリで終わったときも、プロファイルは書く（設計書 06-01「Profiler options」）。
/// 測るときだけ、探索の後に行う登録の確かめを先に済ませてから開き、使い方の誤りで既存のファイルを空にしない。
/// 測らないときの振る舞いは変えない。
fn open_profile_on_discovery_failure(
    args: &PathArgs,
    env: &CliEnv,
) -> Result<Option<ProfileFile>, u8> {
    if args.profiler.is_none() {
        return Ok(None);
    }
    // 誤りの扱いは `Runner::new` の登録の解決と同じにする。
    match run::resolve_run_bases(env.working_directory.clone(), &args.path_registrations) {
        Ok(_) => {}
        Err(run::RunInputError::Input(error)) => {
            return Err(write_internal(
                env,
                args.diagnostics,
                &SourceTable::new(),
                text::STAGE_TEST,
                &error.to_string(),
                None,
                FaultThread::Stage,
            ));
        }
        Err(run::RunInputError::Registration(error)) => {
            return Err(crate::cli::registration::report_resolution_error(
                env, error,
            ));
        }
    }
    open_profile(args, env)
}

/// 実行しない検査（`test --check`）の入口を複数のスレッドで検査し、診断を入口の順に書く
/// （設計書 06-04「Non-executing test inspection」）。中断の印は、各入口を始める前に主のスレッドで一度だけ読む。
/// 内部の誤りで止めたときは、先に始めていた後の入口の結果を書かずに捨てる。
fn check_in_parallel(
    runner: &mut Runner<'_>,
    args: &PathArgs,
    entries: &[SelectedEntry],
) -> Result<(), u8> {
    let check = TestCheck::new(args);
    let fs = crate::cli::filesystem::ListingCache::default();
    let ending = parallel::in_order(
        entries.len(),
        parallel::worker_count(entries.len()),
        runner,
        |runner| !runner.interrupt.requested(),
        |index| {
            entries.get(index).map(|selected| {
                prepare_entry(
                    &selected.entry,
                    check.request(false),
                    PrepareMode::Inspect,
                    None,
                    None,
                    &fs,
                )
            })
        },
        |runner, index, prepared| {
            let (Some(selected), Some(prepared)) = (entries.get(index), prepared) else {
                return ControlFlow::Break(runner.internal(
                    &SourceTable::new(),
                    text::STAGE_TEST,
                    "test entry missing",
                ));
            };
            let prepared = match prepared {
                Ok(prepared) => prepared,
                Err(diagnostic) => {
                    write_report(&runner.env, runner.format, &SourceTable::new(), &diagnostic);
                    return ControlFlow::Break(Flow::Exit(EXIT_INTERNAL));
                }
            };
            match runner.run_prepared(selected, prepared) {
                Flow::Continue => ControlFlow::Continue(()),
                stop @ (Flow::Interrupted | Flow::Exit(_)) => ControlFlow::Break(stop),
            }
        },
    );
    match ending {
        parallel::Ending::Completed => Ok(()),
        parallel::Ending::Declined(_) | parallel::Ending::Stopped(Flow::Interrupted) => {
            runner.summary.interrupted = true;
            Ok(())
        }
        parallel::Ending::Stopped(Flow::Exit(code)) => Err(code),
        parallel::Ending::Stopped(Flow::Continue) => Ok(()),
        parallel::Ending::Lost(_) => {
            match runner.internal(
                &SourceTable::new(),
                text::STAGE_TEST,
                "test check worker ended without a result",
            ) {
                Flow::Exit(code) => Err(code),
                Flow::Continue | Flow::Interrupted => Err(EXIT_INTERNAL),
            }
        }
    }
}

/// 与えたパスから、テストするファイルの並びを作る（本章「ファイルごとの手順」の 1）。
/// 読めないディレクトリがあれば、そのパスと理由を返す。
pub fn test_entries(paths: &[PathBuf]) -> Result<Vec<EntrySpec>, (PathBuf, std::io::Error)> {
    let selection = select_test_entries(paths, None);
    selection.completion.map_err(|failure| {
        let error = match failure.kind {
            SelectionFailureKind::Io(error) => error,
            SelectionFailureKind::Usage(detail) => {
                std::io::Error::new(std::io::ErrorKind::InvalidInput, detail)
            }
        };
        (failure.path, error)
    })?;
    Ok(selection
        .entries
        .into_iter()
        .map(|selected| selected.entry)
        .collect())
}

// 完了と失敗を一つの結果で表し、失敗前に選び終えた入口を呼び出し元へ渡す。
// 探索失敗時の部分結果を使って検査や実行を始めてはならない（設計書 06-04「Test execution」）。
struct EntrySelection {
    entries: Vec<SelectedEntry>,
    empty_projects: Vec<PathBuf>,
    completion: Result<(), SelectionFailure>,
}

struct SelectedEntry {
    request_index: usize,
    entry: EntrySpec,
}

struct SelectionFailure {
    request_index: usize,
    path: PathBuf,
    kind: SelectionFailureKind,
}

enum SelectionFailureKind {
    /// ディレクトリの走査などの読み込みの失敗。E0101 で報告する。
    Io(std::io::Error),
    /// `--root` の入口の使い方の誤り。`cli::text` の文をそのまま報告する。
    Usage(String),
}

fn select_test_entries(paths: &[PathBuf], root: Option<&Path>) -> EntrySelection {
    let mut entries = Vec::new();
    let mut empty_projects = Vec::new();
    for (request_index, path) in paths.iter().enumerate() {
        // 根を指定したときは、ディレクトリを渡すこと自体が使い方の誤りになる。
        // 各ファイルを、同じ根の下のプロジェクトの入口にする（06-01「Specifying directories (first release)」）。
        if let Some(root) = root {
            match crate::cli::filesystem::entry_spec_with_root(path, root) {
                Ok(entry) => entries.push(SelectedEntry {
                    request_index,
                    entry,
                }),
                Err(error) => {
                    return EntrySelection {
                        entries,
                        empty_projects,
                        completion: Err(SelectionFailure {
                            request_index,
                            path: path.clone(),
                            kind: SelectionFailureKind::Usage(error.detail()),
                        }),
                    };
                }
            }
            continue;
        }
        if path.is_dir() {
            let files = match test_files(path) {
                Ok(files) => files,
                Err(failure) => {
                    return EntrySelection {
                        entries,
                        empty_projects,
                        completion: Err(SelectionFailure {
                            request_index,
                            path: failure.0,
                            kind: SelectionFailureKind::Io(failure.1),
                        }),
                    };
                }
            };
            if files.paths.is_empty() && files.root_has_config {
                empty_projects.push(path.clone());
            }
            // 各入口から同じ設定を読めるよう、根と元の指定は走査を始めたディレクトリにする
            // （設計書 06-04「Test execution」）。
            for file in files.paths {
                entries.push(SelectedEntry {
                    request_index,
                    entry: EntrySpec {
                        display_name: file.display().to_string(),
                        path: file,
                        root: path.clone(),
                        requested: path.clone(),
                        form: EntryForm::Project,
                    },
                });
            }
        } else {
            match crate::cli::filesystem::entry_spec(path) {
                Ok(entry) => entries.push(SelectedEntry {
                    request_index,
                    entry,
                }),
                // ディレクトリでないパスでは起きない。起きたら読めないパスとして扱う。
                Err(EntryError::NoMainFile { dir }) => {
                    return EntrySelection {
                        entries,
                        empty_projects,
                        completion: Err(SelectionFailure {
                            request_index,
                            path: dir,
                            kind: SelectionFailureKind::Io(std::io::Error::from(
                                std::io::ErrorKind::NotFound,
                            )),
                        }),
                    };
                }
                Err(error) => {
                    return EntrySelection {
                        entries,
                        empty_projects,
                        completion: Err(SelectionFailure {
                            request_index,
                            path: path.clone(),
                            kind: SelectionFailureKind::Usage(error.detail()),
                        }),
                    };
                }
            }
        }
    }
    EntrySelection {
        entries,
        empty_projects,
        completion: Ok(()),
    }
}

// パッケージの中のソースは、そのパッケージを根として検査する。走査の段で枝を除き、
// そこにある読めないディレクトリも入口の探索には含めない（設計書 06-04「Test execution」）。
fn test_files(root: &Path) -> Result<super::args::BntFiles, (PathBuf, std::io::Error)> {
    super::args::collect_bnt_files(root, PathTool::Test)
}

// 入口が一つもなくても設定と依存は検査する。空の入口を検査にだけ使い、対象の件数には含めない
// （設計書 06-09「Settings file checking」「Dependency resolution」、06-04「Test execution」）。
fn check_empty_project(root: &Path, request: pipeline::CheckRequest<'_>) -> CheckResult {
    let entry = EntrySpec {
        path: root.join("\0benitoite-test-config"),
        display_name: root.join(".benitoite-test-config").display().to_string(),
        root: root.to_path_buf(),
        requested: root.to_path_buf(),
        form: EntryForm::Project,
    };
    pipeline::check_reachable_with_details(&entry, &EmptyProjectFs(&entry.path), request).0
}

// NUL を含む仮の入口は OS に渡さない。設定と依存は通常の実ファイルから読む。
struct EmptyProjectFs<'a>(&'a Path);

impl ModuleFs for EmptyProjectFs<'_> {
    fn read_file(&self, path: &Path) -> std::io::Result<Vec<u8>> {
        if path == self.0 {
            Ok(Vec::new())
        } else {
            RealFs.read_file(path)
        }
    }

    fn list_dir(&self, path: &Path) -> std::io::Result<Vec<DirEntryName>> {
        RealFs.list_dir(path)
    }

    fn canonicalize(&self, path: &Path) -> std::io::Result<PathBuf> {
        if path == self.0 {
            Ok(path.to_path_buf())
        } else {
            RealFs.canonicalize(path)
        }
    }
}

/// 実行を始めるファイル `entry` のトップレベルの `@test` の関数を、宣言の順に集める（06-04「Test execution」の
/// 「取り込むモジュールのテストの関数は実行しない」）。
/// 入口の AST、テストの束縛か型が欠けていれば、処理系の不具合を返す。
pub fn collect_tests(
    checked: &CheckedProgram,
    entry: FileId,
) -> Result<Vec<TestFn>, InternalError> {
    let mut tests = Vec::new();
    let module = checked
        .asts
        .iter()
        .find(|module| module.file == entry)
        .ok_or_else(|| InternalError {
            stage: text::STAGE_TEST,
            message: "test entry module missing from checked program".into(),
        })?;
    for top in &module.decls {
        let Item::Fn(function) = &top.item else {
            continue;
        };
        let Some(attr) = top.attrs.iter().find(|attr| attr.name.text == "test") else {
            continue;
        };
        // 検査成功後の欠落でテストを除外すると、未実行のまま成功として報告してしまう（設計書 06-04「Test execution」）。
        let &binding = checked
            .resolved
            .decls
            .get(function.id)
            .ok_or_else(|| InternalError {
                stage: text::STAGE_TEST,
                message: "test function binding missing from checked program".into(),
            })?;
        let scheme = checked
            .types
            .decl_types
            .get(binding)
            .ok_or_else(|| InternalError {
                stage: text::STAGE_TEST,
                message: "test function scheme missing from checked program".into(),
            })?;
        let kind = if scheme.ret
            == Ty::Con(
                TyCon::Builtin(BuiltinTy::UNIT),
                vec![],
                benitoite_core::types::builtin::RangeIndex::TOP,
            ) {
            MainKind::Unit
        } else {
            // 型検査（E0806）を通ったテストの関数の戻り値は `Unit` か `Result[Unit, String]` である。
            MainKind::Result
        };
        tests.push(TestFn {
            function: function.name.text.clone(),
            description: attr.args.first().map(|arg| arg.value.clone()),
            location: function.name.span,
            binding,
            kind,
        });
    }
    Ok(tests)
}

use std::rc::Rc;
use std::sync::{Arc, Mutex};

use crate::cli::filesystem::EntryError;
use crate::cli::{DiagFormat, prelude_error, report_check, write_internal, write_report};
use benitoite_core::base::SourceTable;
use benitoite_core::bytecode::program::CompiledProgram;
use benitoite_core::diag::panic as panic_boundary;
use benitoite_core::diag::render::{TextOptions, Verb};
use benitoite_core::diag::{DiagBuilder, DiagCode, FrameName};
use benitoite_core::pipeline::{self, CheckOptions, CheckResult, CompileError};
use benitoite_core::syntax::ast::Item;
use benitoite_core::types::builtin::BuiltinTypeId as BuiltinTy;
use benitoite_core::types::{Ty, TyCon};
use benitoite_vm::runtime::assert::AssertTable;
use benitoite_vm::runtime::io::event::{InterruptGuard, Wakeup};
use benitoite_vm::runtime::io::services::{InterruptSource, RunInput};
use benitoite_vm::runtime::run::{
    self as run, EXIT_CHECK, EXIT_FAILURE, EXIT_INTERNAL, EXIT_INTERRUPTED, EXIT_OK, EndKind,
    OutputTarget, RunEnv, StdinSource, TestEnd, TestTarget,
};
use benitoite_vm::runtime::{RuntimeError, Stop, report as runtime_report};
use benitoite_vm::vm::StopInfo;

// 一回の `test` の実行で作った中断の要求の読み口を、テストごとの `RunEnv` で共有する包み（設計書 02-11「Test execution」）。
// 待ちを起こす読み口と Wasm の見張りに使う共有の印も渡し、どちらの実行中も中断できるようにする。
#[derive(Debug, Clone)]
struct SharedInterrupt(Rc<Box<dyn InterruptSource>>);

impl InterruptSource for SharedInterrupt {
    fn requested(&self) -> bool {
        self.0.requested()
    }
    fn attach(&self, wakeup: &Wakeup) -> std::io::Result<Option<InterruptGuard>> {
        self.0.attach(wakeup)
    }
    fn flag(&self) -> Option<&std::sync::atomic::AtomicBool> {
        self.0.flag()
    }
    fn shared_flag(&self) -> Option<std::sync::Arc<std::sync::atomic::AtomicBool>> {
        self.0.shared_flag()
    }
}

enum Flow {
    Continue,
    Interrupted,
    Exit(u8),
}

// 大きなスタックのスレッドで作り、呼び出し側へ返すもの。検査の AST はそのスレッドで捨てる。
struct Prepared {
    /// 測るときの、検査の段と本体ごとの時間と歩数（設計書 02-11「Test execution」の段の時間）
    check_profile: Option<benitoite_core::pipeline::check_profile::CheckProfile>,
    declaration_compilations: u64,
    proof_step_aliases: benitoite_core::pipeline::proof_steps::ProofStepAliases,
    config_snapshot: Option<benitoite_core::modules::settings::ConfigSnapshot>,
    result: CheckResult,
    compiled: Option<Result<Compiled, PrepareError>>,
    /// 測るときの、脱糖とコード生成の段の時間（段の名前、ナノ秒）。準備が実装の限界や処理系の不具合で
    /// 失敗しても、走った段の時間を残す（`run` と同じ）
    compile_stages: Vec<(&'static str, u64)>,
    inspection: Option<Result<TestInspection, InternalError>>,
}

struct TestInspection {
    program: crate::cli::inspection::ProgramInspection,
    tests: Vec<TestFn>,
    contracts: Option<Vec<serde_json::Value>>,
}

// 非実行の検査は実行用の成果物を作らない（設計書 06-04「Non-executing test inspection」）。
#[derive(Clone, Copy, PartialEq, Eq)]
enum PrepareMode<'a> {
    Inspect,
    Execute {
        allowed: Option<&'a EffectLimit>,
        preflight: Option<PreflightFormat>,
    },
}

struct Compiled {
    program: CompiledProgram,
    tests: Vec<PreparedTest>,
    assert: Arc<AssertTable>,
    input: RunInput,
    limits: ExecutionLimits,
    proof_steps: Option<Result<serde_json::Value, InternalError>>,
}

// 原型を全件確認した一覧だけを実行へ渡し、先のテストの後で欠落に気付くことを防ぐ
// （設計書 02-11「Test execution」）。
struct PreparedTest {
    test: TestFn,
    proto: benitoite_core::bytecode::program::ProtoIdx,
    contract: Option<Result<RenderedContract, InternalError>>,
}

enum PrepareError {
    Limit(Vec<Diagnostic>),
    Internal {
        stage: &'static str,
        message: String,
    },
}

struct Runner<'a> {
    env: CliEnv,
    format: DiagFormat,
    inputs: Option<RunInputs>,
    check: TestCheck,
    mode: PrepareMode<'a>,
    http_proxy: Option<HttpProxy>,
    interrupt: SharedInterrupt,
    summary: Summary,
    /// 文章の形の失敗の詳細。ソースの表が使えるうちに文字列にして溜める。
    failures: Vec<String>,
    wrote_test_line: bool,
    session: Option<Rc<ExternalSession>>,
    statistics: &'a mut WasmStatistics,
    /// 測るときの実行の設定（06-01「Profiler options」）。各試験の実行に渡す
    profiler: Option<ProfilerConfig>,
    /// 測るときの、使い方の確かめが全て通った後に開いたファイルと集めた材料。最後の試験の後に書く
    profile: Option<profile::TestProfile>,
    /// 走らせている試験のソースの識別子の接頭辞（`t<入口>`、doc の例は `t<入口>:d<例>`）
    profile_target: String,
}

struct RunInputs {
    bases: run::RunBases,
    project_roots: BTreeMap<PathBuf, benitoite_core::types::scope::Path>,
}

impl RunInputs {
    fn entry<'a>(&'a mut self, entry: &'a EntrySpec) -> EntryInput<'a> {
        EntryInput {
            entry,
            inputs: self,
            resolved: None,
        }
    }
}

struct EntryInput<'a> {
    entry: &'a EntrySpec,
    inputs: &'a mut RunInputs,
    resolved: Option<RunInput>,
}

impl EntryInput<'_> {
    fn get(&mut self) -> Result<RunInput, PrepareError> {
        if let Some(input) = &self.resolved {
            return Ok(input.clone());
        }
        let prepare_error = |message| PrepareError::Internal {
            stage: text::STAGE_TEST,
            message,
        };
        let project_roots = &mut self.inputs.project_roots;
        let project_root = match self.entry.form {
            EntryForm::Project => project_roots.get(&self.entry.root),
            EntryForm::SingleFile => None,
        };
        let input = run::run_input_at(self.entry, Vec::new(), &self.inputs.bases, project_root)
            .map_err(|error| match error {
                run::RunInputError::Input(error) => prepare_error(error.to_string()),
                run::RunInputError::Registration(_) => {
                    prepare_error("registration error while selecting an entry".into())
                }
            })?;
        if self.entry.form == EntryForm::Project && project_root.is_none() {
            let root = input
                .path_env
                .lookup(benitoite_core::types::scope::expr::PathBase::Root)
                .ok_or_else(|| prepare_error("resolved project root missing".into()))?;
            project_roots.insert(self.entry.root.clone(), root.clone());
        }
        // 文書例の仮のファイル名は実行の起点に使えないため、元の入口の入力を保存する
        // （設計書 06-04「Doc examples」、02-09「Fixing path bases and preparing execution」）。
        self.resolved = Some(input.clone());
        Ok(input)
    }
}

struct TestCheck {
    options: CheckOptions,
    limits: LimitOverrides,
}

impl TestCheck {
    fn new(args: &PathArgs) -> Self {
        Self::with_limits(
            args,
            LimitOverrides {
                proof_steps: args.proof_steps,
                ..LimitOverrides::default()
            },
        )
    }

    fn with_limits(args: &PathArgs, limits: LimitOverrides) -> Self {
        Self {
            options: CheckOptions {
                require_main: false,
                deny_warnings: args.deny_warnings,
            },
            limits,
        }
    }

    fn request(&self, capture_config: bool) -> pipeline::CheckRequest<'_> {
        pipeline::CheckRequest {
            external_checker: Some(&benitoite_wasmhost::external::WasmChecker),
            options: self.options,
            limits: &self.limits,
            proof_attempts: false,
            capture_config,
            clock: None,
            ide: false,
            skip_external_check: false,
        }
    }
}

impl<'a> Runner<'a> {
    fn new(
        args: &'a PathArgs,
        mut env: CliEnv,
        wasm: &WasmOptions,
        statistics: &'a mut WasmStatistics,
    ) -> Result<Self, u8> {
        let format = args.diagnostics;
        let internal = |env: &CliEnv, message: &str| {
            write_internal(
                env,
                format,
                &SourceTable::new(),
                text::STAGE_TEST,
                message,
                None,
                FaultThread::Stage,
            )
        };
        // 読み口はコマンドラインを解釈した後、最初の検査の前に一度だけ作る。
        let interrupt = match env.interrupt.take() {
            Some(interrupt) => interrupt,
            None => run::process_interrupt().map_err(|e| internal(&env, &e.to_string()))?,
        };
        let (check, mode, inputs, session, profile_file) = if args.check {
            (TestCheck::new(args), PrepareMode::Inspect, None, None, None)
        } else {
            let limits = wasm
                .overrides(
                    args.proof_steps,
                    args.max_call_stack,
                    args.max_call_stack_text.as_deref(),
                )
                .map_err(|message| internal(&env, message))?;
            let bases =
                run::resolve_run_bases(env.working_directory.clone(), &args.path_registrations)
                    .map_err(|error| match error {
                        run::RunInputError::Input(error) => internal(&env, &error.to_string()),
                        run::RunInputError::Registration(error) => {
                            crate::cli::registration::report_resolution_error(&env, error)
                        }
                    })?;
            // 入口の特定と登録の解決を含む使い方の確かめが全て通った後、最初の読み込みの前に開く
            // （設計書 06-01「Profiler options」）。
            let profile_file = open_profile(args, &env)?;
            let inputs = RunInputs {
                bases,
                project_roots: BTreeMap::new(),
            };
            let session = Rc::new(ExternalSession::new(interrupt.shared_flag()));
            let mode = PrepareMode::Execute {
                allowed: args.allow_effects.as_ref(),
                preflight: args.preflight,
            };
            (
                TestCheck::with_limits(args, limits),
                mode,
                Some(inputs),
                Some(session),
                profile_file,
            )
        };
        Ok(Self {
            env,
            format,
            inputs,
            check,
            mode,
            http_proxy: args.http_proxy.clone(),
            interrupt: SharedInterrupt(Rc::new(interrupt)),
            summary: Summary::default(),
            failures: Vec::new(),
            wrote_test_line: false,
            session,
            statistics,
            profiler: args.profiler.as_ref().map(|profiler| profiler.config),
            profile: profile_file
                .zip(args.profiler.as_ref())
                .map(|(file, profiler)| profile::TestProfile::new(file, profiler)),
            profile_target: String::new(),
        })
    }

    /// 測るとき、読み込んだソースの表をプロファイルの `sources` に足す。
    fn add_profile_sources(&mut self, sources: &SourceTable, target: &str) {
        if let Some(profile) = &mut self.profile {
            profile.add_sources(sources, target);
        }
    }

    /// 測るとき、入口の準備の段の時間（検査・脱糖・コード生成）を、同じ段の名前で足す（設計書 02-11「Test execution」）。
    fn add_profile_stages(&mut self, prepared: &Prepared) {
        if let Some(profile) = &mut self.profile {
            profile.add_stages(&crate::cli::profile::check_stages(
                prepared.check_profile.as_ref(),
            ));
            profile.add_stages(&prepared.compile_stages);
        }
    }

    /// 測るとき、始まった一つの試験を記録する。
    fn record_profile(
        &mut self,
        measured: Option<&benitoite_vm::vm::profile::RunProfile>,
        sources: &SourceTable,
        frame: &crate::cli::profile::TestFrame,
        outcome: crate::cli::profile::TestOutcome,
        nanos: Option<u64>,
    ) {
        if let Some(profile) = &mut self.profile {
            profile.record(
                measured,
                sources,
                &self.profile_target,
                frame,
                outcome,
                nanos,
            );
        }
    }

    /// 測るとき、プロファイルを一度だけ書く。
    fn write_profile(&mut self, code: u8) {
        if let Some(profile) = self.profile.take() {
            profile.write(code, &self.env);
        }
    }

    fn execution_options(
        &mut self,
        limits: &ExecutionLimits,
        selected: &SelectedEntry,
    ) -> ExecutionOptions {
        self.statistics.execution(
            limits,
            self.session.clone(),
            selected.request_index,
            &selected.entry.display_name,
        )
    }

    fn validate_empty_projects(&self, roots: &[PathBuf]) -> Result<bool, u8> {
        let mut rejected = false;
        for root in roots {
            if self.interrupt.requested() {
                return Err(EXIT_INTERRUPTED);
            }
            let checked = check_empty_project(root, self.check.request(false));
            match report_check(
                &checked,
                &self.env,
                self.format,
                Verb::Test,
                &root.display().to_string(),
            ) {
                None => {}
                Some(EXIT_CHECK) => rejected = true,
                Some(code) => return Err(code),
            }
        }
        Ok(rejected)
    }

    fn run_limited(&mut self, entries: Vec<SelectedEntry>, empty_projects: &[PathBuf]) -> u8 {
        let count = match u32::try_from(entries.len()) {
            Ok(count) => count,
            Err(_) => {
                return write_internal(
                    &self.env,
                    self.format,
                    &SourceTable::new(),
                    text::STAGE_TEST,
                    "test entry count exceeds u32",
                    None,
                    FaultThread::Stage,
                );
            }
        };
        let mut ready = Vec::new();
        let mut rejected = match self.validate_empty_projects(empty_projects) {
            Ok(rejected) => rejected,
            Err(code) => return self.reject_all(count, code),
        };
        for (index, selected) in entries.into_iter().enumerate() {
            if self.interrupt.requested() {
                return self.reject_all(count, EXIT_INTERRUPTED);
            }
            let prepared = match self.prepare(&selected.entry) {
                Ok(prepared) => prepared,
                Err(code) => return self.reject_all(count, code),
            };
            let target = format!("t{index}");
            self.add_profile_sources(&prepared.result.sources, &target);
            self.add_profile_stages(&prepared);
            match self.validate_prepared(&selected.entry, &prepared) {
                Ok(true) => ready.push((target, selected, prepared)),
                Ok(false) => rejected = true,
                Err(code) => return self.reject_all(count, code),
            }
        }
        // 全入口の準備から最初のファイルの実行へ進む前にも確認する
        // （設計書 02-11「Test execution」）。拒否の報告直前には読み直さない。
        if self.interrupt.requested() {
            return self.reject_all(count, EXIT_INTERRUPTED);
        }
        if rejected {
            return self.reject_all(count, EXIT_CHECK);
        }
        // 検査した成果物だけを消費する。再探索・再検査・再コンパイルを挟まない
        // （設計書 02-11「Test execution」）。
        for (target, selected, prepared) in ready {
            self.profile_target = target;
            match self.execute_prepared(&selected, prepared) {
                Flow::Continue => {}
                Flow::Interrupted => {
                    self.summary.interrupted = true;
                    break;
                }
                Flow::Exit(code) => return code,
            }
        }
        self.finish()
    }

    fn reject_all(&mut self, count: u32, code: u8) -> u8 {
        if code == EXIT_CHECK
            && let Some(profile) = &mut self.profile
        {
            profile.reject();
        }
        self.summary.files_not_run = count;
        self.summary.interrupted = code == EXIT_INTERRUPTED;
        self.write_summary(code);
        code
    }

    fn internal(&self, sources: &SourceTable, stage: &str, message: &str) -> Flow {
        Flow::Exit(write_internal(
            &self.env,
            self.format,
            sources,
            stage,
            message,
            None,
            FaultThread::Stage,
        ))
    }

    fn prepare(&mut self, entry: &EntrySpec) -> Result<Prepared, u8> {
        let mut input = self.inputs.as_mut().map(|inputs| inputs.entry(entry));
        // 測るときだけ、入口ごとの準備の段の時間を測る（設計書 02-11「Test execution」）。
        let clock = self
            .profile
            .is_some()
            .then(crate::cli::profile::MonotonicClock::default);
        let mut request = self.check.request(false);
        request.clock = clock
            .as_ref()
            .map(|clock| clock as &dyn pipeline::check_profile::CheckClock);
        prepare_entry(entry, request, self.mode, input.as_mut(), None, &RealFs).map_err(
            |diagnostic| {
                write_report(&self.env, self.format, &SourceTable::new(), &diagnostic);
                EXIT_INTERNAL
            },
        )
    }

    // 診断は準備時に一度だけ出し、上限付きでは全入口の開始条件として使う
    // （設計書 06-04「Test execution」）。
    fn validate_prepared(&mut self, entry: &EntrySpec, prepared: &Prepared) -> Result<bool, u8> {
        self.statistics
            .declarations_compiled(prepared.declaration_compilations);
        let sources = &prepared.result.sources;
        match report_check(
            &prepared.result,
            &self.env,
            self.format,
            Verb::Test,
            &entry.display_name,
        ) {
            Some(EXIT_CHECK) => {
                self.record_not_run(sources)?;
                return Ok(false);
            }
            Some(code) => return Err(code),
            None => {}
        }
        if self.mode == PrepareMode::Inspect {
            return match &prepared.inspection {
                Some(Ok(_)) => Ok(true),
                Some(Err(error)) => Err(write_internal(
                    &self.env,
                    self.format,
                    sources,
                    error.stage,
                    &error.message,
                    None,
                    FaultThread::Stage,
                )),
                None => Err(write_internal(
                    &self.env,
                    self.format,
                    sources,
                    "check",
                    "missing inspection result",
                    None,
                    FaultThread::Stage,
                )),
            };
        }
        match &prepared.compiled {
            Some(Ok(_)) => {}
            Some(Err(PrepareError::Limit(diags))) => {
                match self.format {
                    DiagFormat::Text => {
                        let text = render::render_check_text(
                            diags,
                            sources,
                            Verb::Test,
                            &entry.display_name,
                            TextOptions {
                                color: self.env.color,
                            },
                        );
                        let _result = self.env.stderr.write_bytes(text.as_bytes());
                    }
                    DiagFormat::Json => {
                        for diag in diags {
                            write_report(&self.env, self.format, sources, diag);
                        }
                    }
                }
                self.record_not_run(sources)?;
                return Ok(false);
            }
            Some(Err(PrepareError::Internal { stage, message })) => {
                return Err(write_internal(
                    &self.env,
                    self.format,
                    sources,
                    stage,
                    message,
                    None,
                    FaultThread::Stage,
                ));
            }
            None => {
                return Err(write_internal(
                    &self.env,
                    self.format,
                    sources,
                    "check",
                    "missing compilation result",
                    None,
                    FaultThread::Stage,
                ));
            }
        };
        Ok(true)
    }

    fn record_not_run(&mut self, sources: &SourceTable) -> Result<(), u8> {
        let count = self.summary.files_not_run.checked_add(1).ok_or_else(|| {
            write_internal(
                &self.env,
                self.format,
                sources,
                text::STAGE_TEST,
                "test entry count exceeds u32",
                None,
                FaultThread::Stage,
            )
        })?;
        self.summary.files_not_run = count;
        Ok(())
    }

    // 準備した成果物を消費し、検査したソースを開き直さず実行する（設計書 02-11「Test execution」）。
    fn run_prepared(&mut self, selected: &SelectedEntry, prepared: Prepared) -> Flow {
        match self.validate_prepared(&selected.entry, &prepared) {
            Ok(true) if self.mode != PrepareMode::Inspect => {
                self.execute_prepared(selected, prepared)
            }
            Ok(_) => Flow::Continue,
            Err(code) => Flow::Exit(code),
        }
    }

    fn execute_prepared(&mut self, selected: &SelectedEntry, prepared: Prepared) -> Flow {
        let sources = prepared.result.sources;
        let Some(Ok(mut compiled)) = prepared.compiled else {
            return self.internal(&sources, "check", "validated compilation result missing");
        };
        for test in std::mem::take(&mut compiled.tests) {
            if self.interrupt.requested() {
                return Flow::Interrupted;
            }
            let result = match self.execute_test(selected, &compiled, test, &sources, None) {
                Ok(result) => result,
                Err(flow) => return flow,
            };
            let count = if result.failure.is_some() {
                &mut self.summary.failed
            } else {
                &mut self.summary.passed
            };
            // 形式1の整数へ収まらない実数を、飽和した件数の成功として報告しない
            // （設計書 06-04「Reporting results」）。
            let Some(next) = count.checked_add(1) else {
                return self.internal(&sources, text::STAGE_TEST, "test count exceeds u32");
            };
            *count = next;
            self.write_result(&selected.entry.display_name, &result, &sources);
        }
        Flow::Continue
    }

    fn execute_test(
        &mut self,
        selected: &SelectedEntry,
        compiled: &Compiled,
        prepared: PreparedTest,
        sources: &SourceTable,
        doc: Option<&str>,
    ) -> Result<TestResult, Flow> {
        let target = TestTarget {
            proto: prepared.proto,
            kind: prepared.test.kind,
            assert: Arc::clone(&compiled.assert),
        };
        let preparation =
            self.write_preflight(selected, compiled, &prepared, Some(&target), sources, doc)?;
        let test = prepared.test;
        let stdout = Arc::new(Mutex::new(Vec::new()));
        let stderr = Arc::new(Mutex::new(Vec::new()));
        // 試験の枠の名前は、文字の結果の行の `<file>: <name>` と同じ（設計書 06-01「Run profile」の枠の名前）。
        let frame = self
            .profile
            .is_some()
            .then(|| crate::cli::profile::TestFrame {
                name: format!(
                    "<test {}: {}>",
                    doc.unwrap_or(&selected.entry.display_name),
                    report::test_name(&test)
                ),
                source: Some(test.location.file),
                line: sources
                    .get(test.location.file)
                    .map(|source| source.line_of(test.location.start)),
            });
        // 測らないときは時計を読まない。
        let started = frame.is_some().then(std::time::Instant::now);
        let mut timed = false;
        // 起点が足りない場合も、通常のテスト実行と同じ失敗として数える
        // （設計書 02-09「Fixing path bases and preparing execution」、06-04「Reporting results」）。
        let mut end = match preparation {
            Some(run) => run::TestEnd {
                run: *run,
                check_failure: None,
                release_failures: Vec::new(),
            },
            None => {
                let externals = self.execution_options(&compiled.limits, selected);
                let end = run::run_test(
                    &compiled.program,
                    target,
                    RunEnv {
                        builtins: benitoite_std::builtins::funcs::PARTS,
                        externals: Some(Box::new(benitoite_wasmhost::external::WasmHost::new(
                            externals,
                        ))),
                        input: compiled.input.clone(),
                        stdin: StdinSource::Empty,
                        stdout: OutputTarget::Capture(Arc::clone(&stdout)),
                        stderr: OutputTarget::Capture(Arc::clone(&stderr)),
                        interrupt: Box::new(self.interrupt.clone()),
                        // `RuntimeParts` は Clone できないので、テストごとの `RunEnv` には常に実際の実装を使う
                        // （設計書 02-11「Test execution」）。
                        parts: None,
                        http_proxy: self.http_proxy.clone(),
                        mode: self.env.mode,
                        vm: execution_vm_config(&compiled.limits, self.profiler),
                        heap: self.env.heap,
                        // 開発用の差し込み口（試験の実行の途中の処理系の不具合を確かめる）。
                        dev_panic_after_first_write: self.env.dev_panic
                            == crate::cli::DevPanic::Run,
                        profiler: self.profiler,
                    },
                );
                timed = true;
                end
            }
        };
        let nanos = started
            .filter(|_| timed)
            .map(|started| u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX));
        let measured = end.run.profile.take();
        let record = |runner: &mut Self, outcome| {
            if let Some(frame) = &frame {
                runner.record_profile(measured.as_deref(), sources, frame, outcome, nanos);
            }
        };
        match end.run.end {
            EndKind::Interrupted => {
                record(self, crate::cli::profile::TestOutcome::Interrupted);
                for diag in &end.run.reports {
                    write_report(&self.env, self.format, sources, diag);
                }
                return Err(Flow::Interrupted);
            }
            EndKind::Internal => {
                record(self, crate::cli::profile::TestOutcome::InternalError);
                for diag in &end.run.reports {
                    write_report(&self.env, self.format, sources, diag);
                }
                return Err(Flow::Exit(EXIT_INTERNAL));
            }
            EndKind::Returned
            | EndKind::MainError
            | EndKind::Stopped
            | EndKind::Exited(_)
            | EndKind::CheckFailed => {}
        }
        let failure = match failure_of(&compiled.program, &test, end) {
            Ok(failure) => failure,
            Err(message) => {
                record(self, crate::cli::profile::TestOutcome::InternalError);
                return Err(self.internal(sources, text::STAGE_TEST, message));
            }
        };
        record(
            self,
            if failure.is_some() {
                crate::cli::profile::TestOutcome::Failed
            } else {
                crate::cli::profile::TestOutcome::Passed
            },
        );
        Ok(TestResult {
            test,
            failure,
            stdout: take_bytes(&stdout),
            stderr: take_bytes(&stderr),
        })
    }

    fn write_result(&mut self, file: &str, result: &TestResult, sources: &SourceTable) {
        let line = match self.format {
            DiagFormat::Text => {
                if result.failure.is_some() {
                    self.failures.push(report::text_failure(
                        file,
                        result,
                        sources,
                        self.stdout_options(),
                    ));
                }
                report::text_line(file, result)
            }
            DiagFormat::Json => format!("{}\n", report::json_test(file, result, sources)),
        };
        self.wrote_test_line = true;
        let _result = self.env.stdout.write_bytes(line.as_bytes());
    }

    // 報告は標準出力に書くので、色は標準出力も端末のときだけ付ける。
    fn stdout_options(&self) -> TextOptions {
        TextOptions {
            color: self.env.color && self.env.stdout.is_terminal(),
        }
    }

    fn finish(&mut self) -> u8 {
        self.finish_with_project_rejection(false)
    }

    fn finish_with_project_rejection(&mut self, rejected: bool) -> u8 {
        // 06-01「`test` command line (first release)」の終了状態の表の、当たる行のうち最も上の行。
        let code = if self.summary.interrupted {
            EXIT_INTERRUPTED
        } else if rejected || self.summary.files_not_run > 0 {
            EXIT_CHECK
        } else if self.summary.failed > 0 {
            EXIT_FAILURE
        } else {
            EXIT_OK
        };
        if self.mode != PrepareMode::Inspect {
            self.write_summary(code);
        }
        code
    }

    fn write_summary(&self, code: u8) {
        let mut output = String::new();
        match self.format {
            DiagFormat::Text => {
                if self.wrote_test_line {
                    output.push('\n');
                }
                if !self.failures.is_empty() {
                    output.push_str(text::FAILURES);
                    output.push_str("\n\n");
                    for failure in &self.failures {
                        output.push_str(failure);
                        output.push('\n');
                    }
                }
                output.push_str(&report::text_summary_with_outcome(
                    &self.summary,
                    code == EXIT_OK,
                ));
            }
            DiagFormat::Json => {
                output.push_str(&report::json_summary(&self.summary));
                output.push('\n');
            }
        }
        let _result = self.env.stdout.write_bytes(output.as_bytes());
    }
}

// 報告の形式によらず、同じ段の境界と破棄の位置を使う（設計書 02-11「Test execution」）。
fn prepare_entry(
    entry: &EntrySpec,
    request: pipeline::CheckRequest<'_>,
    mode: PrepareMode<'_>,
    input: Option<&mut EntryInput<'_>>,
    observation: Option<&crate::cli::check_report::CheckObservation>,
    fs: &(dyn ModuleFs + Sync),
) -> Result<Prepared, Box<Diagnostic>> {
    let prepared = panic_boundary::catch(|| {
        pipeline::on_large_stack(|| {
            panic_boundary::catch(|| prepare(entry, request, mode, input, observation, fs))
        })
    });
    let diagnostic = match prepared {
        Ok(Ok(Ok(prepared))) => return Ok(prepared),
        Ok(Ok(Err(panic))) => {
            internal_diagnostic("check", &panic.message, Some(&panic), FaultThread::Stage)
        }
        Err(panic) => internal_diagnostic("check", &panic.message, Some(&panic), FaultThread::Main),
        Ok(Err(error)) => {
            internal_diagnostic("check", &error.to_string(), None, FaultThread::Stage)
        }
    };
    Err(Box::new(diagnostic))
}

// 検査からコンパイルまで（設計書 06-04「Test execution」）。大きなスタックのスレッドで行う。
fn prepare(
    entry: &EntrySpec,
    request: pipeline::CheckRequest<'_>,
    mode: PrepareMode<'_>,
    input: Option<&mut EntryInput<'_>>,
    observation: Option<&crate::cli::check_report::CheckObservation>,
    fs: &(dyn ModuleFs + Sync),
) -> Prepared {
    let clock = request.clock;
    let (checked, details) = pipeline::check_reachable_with_details(entry, fs, request);
    let inspection = if mode == PrepareMode::Inspect {
        if let (Some(program), Some(file), None) = (
            checked.program.as_ref(),
            checked.entry,
            prelude_error(&checked),
        ) {
            Some(collect_tests(program, file).and_then(|tests| {
                let inspected = crate::cli::inspection::inspect_tests(program, &tests)?;
                // 版 1 の報告だけが原子の出どころを読む。AST は段のスレッドで破棄する
                // （設計書 06-01「Non-executing inspection report for tests」、02-01「Function calls and the language implementation stack」）。
                let contracts = observation
                    .map(|observe| {
                        inspected
                            .tests
                            .iter()
                            .map(|contract| {
                                crate::cli::check_report::contracts_value(
                                    contract,
                                    program,
                                    &checked.sources,
                                    observe,
                                )
                            })
                            .collect::<Result<Vec<_>, _>>()
                    })
                    .transpose()?;
                Ok(TestInspection {
                    program: inspected,
                    tests,
                    contracts,
                })
            }))
        } else {
            None
        }
    } else {
        None
    };
    let mut compiled = None;
    let mut compile_stages = Vec::new();
    if let PrepareMode::Execute { allowed, preflight } = mode
        && let (Some(program), Some(file), None) = (
            checked.program.as_ref(),
            checked.entry,
            prelude_error(&checked),
        )
    {
        let (result, stages) = compile_tests(
            program,
            file,
            &checked,
            input,
            allowed,
            preflight.map(|_| &details.proof_step_aliases),
            clock,
        );
        compiled = Some(result);
        compile_stages = stages;
    }
    Prepared {
        check_profile: details.check_profile,
        declaration_compilations: details.declaration_compilations,
        proof_step_aliases: details.proof_step_aliases,
        config_snapshot: details.config_snapshot,
        result: CheckResult {
            sources: checked.sources,
            entry: checked.entry,
            diagnostics: checked.diagnostics,
            interval_analysis: checked.interval_analysis,
            proof_steps: checked.proof_steps,
            limits: checked.limits,
            typecheck_started: checked.typecheck_started,
            program: None,
            ide: None,
        },
        compiled,
        compile_stages,
        inspection,
    }
}

fn compile_tests(
    program: &CheckedProgram,
    file: FileId,
    checked: &CheckResult,
    input: Option<&mut EntryInput<'_>>,
    allowed: Option<&EffectLimit>,
    preflight: Option<&ProofStepAliases>,
    clock: Option<&dyn pipeline::check_profile::CheckClock>,
) -> (Result<Compiled, PrepareError>, Vec<(&'static str, u64)>) {
    let mut stages = Vec::new();
    let tests = match collect_tests(program, file) {
        Ok(tests) => tests,
        Err(error) => {
            let error = PrepareError::Internal {
                stage: error.stage,
                message: error.message,
            };
            return (Err(error), stages);
        }
    };
    let compiled = compile_selected(
        program,
        tests,
        checked,
        input,
        CompileChecks {
            allowed,
            preflight,
            clock,
        },
        Ok,
        &mut stages,
    );
    (compiled, stages)
}

/// 試験のコンパイルの前の照合と、段の時間の時計。
struct CompileChecks<'a> {
    allowed: Option<&'a EffectLimit>,
    preflight: Option<&'a ProofStepAliases>,
    /// 測るときの時計（脱糖とコード生成の段の時間）
    clock: Option<&'a dyn pipeline::check_profile::CheckClock>,
}

fn compile_selected(
    program: &CheckedProgram,
    tests: Vec<TestFn>,
    checked: &CheckResult,
    input: Option<&mut EntryInput<'_>>,
    checks: CompileChecks<'_>,
    location: impl Fn(Span) -> Result<Span, InternalError>,
    stages: &mut Vec<(&'static str, u64)>,
) -> Result<Compiled, PrepareError> {
    let CompileChecks {
        allowed,
        preflight,
        clock,
    } = checks;
    let sources = &checked.sources;
    // 測るときは、脱糖とコード生成の段の時間を `stages` に足す（06-01「Run profile」の `stages`）。準備が
    // 失敗しても走った段の時間は呼び手に残る。
    let mut stage = |name: &'static str, started: Option<u64>| {
        if let (Some(clock), Some(started)) = (clock, started) {
            stages.push((name, clock.now_nanos().saturating_sub(started)));
        }
    };
    if let Some(allowed) = allowed {
        let diagnostics = tests
            .iter()
            .map(|test| {
                crate::cli::inspection::function_contract(
                    program,
                    test.binding,
                    &test.function,
                    test.location,
                )
                .map(|contract| crate::cli::effect_limit::check(&contract, allowed))
                .map_err(|error| PrepareError::Internal {
                    stage: error.stage,
                    message: error.message,
                })
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        if !diagnostics.is_empty() {
            return Err(PrepareError::Limit(diagnostics));
        }
    }
    let assert = AssertTable::build(program).map_err(|message| PrepareError::Internal {
        stage: text::STAGE_TEST,
        message,
    })?;
    let started = clock.map(pipeline::check_profile::CheckClock::now_nanos);
    let core = pipeline::desugar_checked(program).map_err(|error| PrepareError::Internal {
        stage: error.stage,
        message: error.message,
    });
    stage("desugar", started);
    let core = core?;
    let started = clock.map(pipeline::check_profile::CheckClock::now_nanos);
    let compiled_program = pipeline::compile(&core, Arc::clone(sources), &program.types.narrowed);
    stage("codegen", started);
    let compiled_program = compiled_program.map_err(|error| match error {
        CompileError::Limit(diags) => PrepareError::Limit(diags),
        CompileError::Internal(error) => PrepareError::Internal {
            stage: error.stage,
            message: error.message,
        },
    })?;
    let input = input
        .ok_or_else(|| PrepareError::Internal {
            stage: text::STAGE_TEST,
            message: "execution input missing".into(),
        })?
        .get()?;
    let limits = checked
        .limits
        .as_ref()
        .ok_or_else(|| PrepareError::Internal {
            stage: text::STAGE_TEST,
            message: "execution limits missing after successful check".into(),
        })?
        .clone();
    let tests = tests
        .into_iter()
        .map(|test| {
            let proto = compiled_program
                .top_fns
                .iter()
                .find(|(binding, _)| *binding == test.binding)
                .map(|(_, proto)| *proto)
                .ok_or_else(|| PrepareError::Internal {
                    stage: text::STAGE_TEST,
                    message: "test function prototype missing".into(),
                })?;
            // 検査した AST から位置を取り出す。描画の結果は全入口の許可照合の後で使う
            // （設計書 06-04「Test execution」「Doc examples」）。
            let contract =
                preflight.map(|_| report::preflight_contract(program, &test, sources, &location));
            Ok(PreparedTest {
                test,
                proto,
                contract,
            })
        })
        .collect::<Result<Vec<_>, PrepareError>>()?;
    Ok(Compiled {
        program: compiled_program,
        tests,
        assert: Arc::new(assert),
        input,
        limits,
        proof_steps: preflight
            .map(|aliases| report::preflight_proof_steps(checked, aliases, location)),
    })
}

fn take_bytes(bytes: &Arc<Mutex<Vec<u8>>>) -> Vec<u8> {
    bytes
        .lock()
        .map(|mut bytes| std::mem::take(&mut *bytes))
        .unwrap_or_default()
}

// 実行の結果から失敗の詳細を作る。`Interrupted`・`Internal` は呼び出し側が扱う。
fn failure_of(
    program: &CompiledProgram,
    test: &TestFn,
    end: TestEnd,
) -> Result<Option<Failure>, &'static str> {
    let run = end.run;
    // 捕らえる出力先が失敗するのはミューテックスが毒されたときだけであり、
    // 書き出し用のスレッドの panic は先に処理系の不具合になる（設計書 02-09「Panic boundary」）。
    if matches!(run.end, EndKind::Returned | EndKind::MainError) && !run.reports.is_empty() {
        return Err("output capture failed");
    }
    let failure = match run.end {
        EndKind::Returned => return Ok(None),
        EndKind::MainError => {
            let Some(message) = run.main_error else {
                return Err("main error message missing");
            };
            Failure::Error { message }
        }
        EndKind::Exited(code) => Failure::Exit {
            code,
            die_failure: run.die_failure,
            reports: run.reports,
        },
        EndKind::Stopped => {
            let Some(mut report) = run.reports.into_iter().next() else {
                return Err("runtime error report missing");
            };
            rename_main_task(&mut report.task_origins, &test.function);
            for waiting in &mut report.waiting {
                if is_main_frame(&waiting.task) {
                    waiting.task.name = FrameName::Named(test.function.clone());
                }
            }
            Failure::Runtime {
                report: Box::new(report),
            }
        }
        EndKind::CheckFailed => {
            let Some(check) = end.check_failure else {
                return Err("check failure record missing");
            };
            // 位置と履歴は実行時エラーの報告と同じ規則で作る。規則を書き写さず、位置と履歴を持つ任意の実行時エラーの
            // 報告から取り出す。
            let info = StopInfo {
                stop: Stop::Runtime(RuntimeError::DivisionByZero),
                at: Some(check.at),
                frames: check.frames,
                spawns: check.spawns,
                deadlock: Vec::new(),
            };
            let located = runtime_report::stop_diagnostic(program, &info);
            let Some(trace) = located.trace.clone() else {
                return Err("cannot build check failure trace");
            };
            let mut task_origins = located.task_origins;
            rename_main_task(&mut task_origins, &test.function);
            // 止める途中の解放の失敗は、中身のない報告に加えた注記の文を使う。
            let mut notes_holder = DiagBuilder::new(DiagCode::R0101).build();
            notes_holder.notes.clear();
            runtime_report::add_release_failures(&mut notes_holder, program, &end.release_failures);
            Failure::Assert {
                op: check.op,
                message: check.message,
                left: check.left,
                right: check.right,
                primary: located.primary.map(|label| label.span),
                trace,
                task_origins,
                notes: notes_holder.notes,
            }
        }
        EndKind::Interrupted | EndKind::Internal => return Err("unexpected test end"),
    };
    Ok(Some(failure))
}

// タスクの起動の履歴の最後の段（`main` の段）をテストの関数の名前にする（06-04「Reporting results」）。空の並びは空のまま。
fn rename_main_task(origins: &mut [TraceFrame], function: &str) {
    if let Some(last) = origins.last_mut() {
        last.name = FrameName::Named(function.to_owned());
    }
}

// `runtime::report` の `main_frame` が作る段（名前が `main` で位置なし）か。
fn is_main_frame(frame: &TraceFrame) -> bool {
    frame.call_site.is_none() && matches!(&frame.name, FrameName::Named(name) if name == "main")
}
