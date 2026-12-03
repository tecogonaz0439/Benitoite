//! プログラムの実行の流れ（設計書 02-09「Program execution flow」「Interrupt requests」「Panic boundary」、
//! 02-11「Single CLI execution」「Execution inputs and results」、06-01「Exit status」）。
//! 報告を標準エラー出力に書くのは呼び出し側（CLI、テストの実行器、ゴールデンテストの実行器）である。

use std::sync::{Arc, Mutex};

use crate::diag::Diagnostic;
use crate::runtime::heap::{HeapConfig, HeapStats};
use crate::runtime::io::services::{InterruptSource, RunInput};
use crate::runtime::sched::parts::RuntimeParts;
use crate::types::scope::expr::PathEnv;
use crate::types::scope::{Path as ScopePath, PathKind, PathPattern};
use crate::vm::{ExecMode, VmConfig};

/// 終了状態（06-01「Exit status」）。`Process.exit(code)` では `code`。
pub const EXIT_OK: u8 = 0;
pub const EXIT_FAILURE: u8 = 1;
pub const EXIT_CHECK: u8 = 2;
pub const EXIT_INTERNAL: u8 = 3;
pub const EXIT_INTERRUPTED: u8 = 130;

/// 起点に登録する検証済みのパスの表記。実体とリンクはまだ解決していない
/// （設計書 02-09「Fixing path bases and preparing execution」）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistrationPath {
    Absolute(PathPattern),
    HomeRelative { suffix: Vec<String>, kind: PathKind },
}

/// 秘密のパスの登録。未指定と明示の空一覧を区別する。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SecretsRegistration {
    #[default]
    Unspecified,
    Empty,
    Patterns(Vec<RegistrationPath>),
}

/// 実行の起動側が明示した起点。入口の root と実行の cwd は含めない。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PathRegistrations {
    pub work: Option<RegistrationPath>,
    pub tmp: Option<RegistrationPath>,
    pub secrets: SecretsRegistration,
}

/// 起点の登録の誤り。欄ごとに失敗した理由を保持する。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistrationError {
    Work(String),
    Tmp(String),
    Secrets(String),
}

/// 実行の起点を固定できなかった理由。共通の入力の誤りと、明示した登録の誤りを分ける。
#[derive(Debug)]
pub enum RunInputError {
    Input(std::io::Error),
    Registration(RegistrationError),
}

/// 複数の入口で共有する起点。入口ごとの root とスクリプトのディレクトリは含めない。
pub(crate) struct RunBases {
    pub(crate) working_directory: PathBuf,
    pub(crate) cwd: ScopePath,
    pub(crate) home: Option<ScopePath>,
    pub(crate) work: Option<ScopePath>,
    pub(crate) tmp: Option<ScopePath>,
    pub(crate) secrets: Option<Vec<PathPattern>>,
}

/// 出力先（02-11「Execution inputs and results」）。
#[derive(Clone, Debug)]
pub enum OutputTarget {
    /// 処理系のプロセスの標準出力
    Stdout,
    /// 処理系のプロセスの標準エラー出力
    Stderr,
    /// メモリに捕らえる。端末でない出力先として扱う
    Capture(Arc<Mutex<Vec<u8>>>),
}

/// 標準入力（02-11「Execution inputs and results」）。
#[derive(Clone, Debug)]
pub enum StdinSource {
    /// 処理系のプロセスの標準入力（CLI の `run`）
    Process,
    /// 空の入力（テストの実行器）
    Empty,
    /// 与えたバイト列（ゴールデンテストの実行器）
    Bytes(Vec<u8>),
}

/// 中断の要求を受けない読み口（テストと、`check` の経路）。
#[derive(Clone, Copy, Debug, Default)]
pub struct NoInterrupt;

impl InterruptSource for NoInterrupt {
    fn requested(&self) -> bool {
        false
    }
}

/// 一回の実行の環境（02-09「Program execution flow」の手順 2、02-11「Execution inputs and results」）。
#[derive(Debug)]
pub struct RunEnv {
    pub input: RunInput,
    pub stdin: StdinSource,
    pub stdout: OutputTarget,
    pub stderr: OutputTarget,
    pub interrupt: Box<dyn InterruptSource>,
    /// テストで差し替える部品（07-03「Ordered scheduler and virtual time (first release)」）。`None` は実際の実装。CLI と `benitoite test` は `None` を渡す。
    pub parts: Option<RuntimeParts>,
    /// IO の命令の実行の方式（06-01「Development settings」の `BENITOITE_DEV_IO_MODE`）
    pub mode: ExecMode,
    pub vm: VmConfig,
    pub heap: HeapConfig,
    /// 開発用: 最初の書き込みを出力のバッファに加えた直後に Rust の panic を起こす（`BENITOITE_DEV_PANIC=run`）。
    /// 出力のバッファを書き出してから処理系の不具合を報告する順序を、CLI の別プロセスのテストで確かめるためにある。
    /// デバッグのビルドの CLI だけが真にする
    pub dev_panic_after_first_write: bool,
}

/// 終わり方（02-11「Execution inputs and results」の結果の表）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum EndKind {
    /// `main` が `()` か `Result.Ok(())` を返した
    Returned,
    /// `main` が `Result.Error(msg)` を返した
    MainError,
    /// 実行時エラーか資源の不足で止まった
    Stopped,
    /// `Process.exit(code)` で止まった
    Exited(u8),
    /// 中断の要求で止まった
    Interrupted,
    /// テストの確認の失敗で止まった（テストの実行器だけ）
    CheckFailed,
    /// 処理系の不具合
    Internal,
}

/// 実行の結果（02-11「Execution inputs and results」）。出力の最後の転送は済ませてある。
#[derive(Debug)]
pub struct RunEnd {
    pub exit_code: u8,
    pub end: EndKind,
    /// `main` が返した `Result.Error` の文字列
    pub main_error: Option<String>,
    /// 採用した既定の失敗終了の原因と説明。`main_error` とは別に保持する
    pub die_failure: Option<crate::vm::DieFailure>,
    /// 実行時エラー・資源の不足・解放の失敗・書き込みの失敗・処理系の不具合の報告
    pub reports: Vec<Diagnostic>,
    /// 実行を終えたときのヒープの記録（CLI の `BENITOITE_DEV_ALLOC_STATS` と性能の測定が使う）
    pub heap: HeapStats,
}

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::bytecode::program::CompiledProgram;
use crate::modules::{EntryForm, EntrySpec};

impl OutputTarget {
    /// 報告を書く（CLI が診断と `main` の `Result.Error` の文字列を書くときに使う）。
    /// `Stdout` はプロセスの標準出力に、`Stderr` は標準エラー出力に書き、書いた後に flush する。
    /// `Capture` はバイト列の末尾に加える。
    pub fn write_bytes(&self, bytes: &[u8]) -> std::io::Result<()> {
        use std::io::Write;
        match self {
            Self::Stdout => {
                let mut out = std::io::stdout().lock();
                out.write_all(bytes)?;
                out.flush()
            }
            Self::Stderr => {
                let mut out = std::io::stderr().lock();
                out.write_all(bytes)?;
                out.flush()
            }
            Self::Capture(out) => {
                out.lock()
                    .map_err(|_| std::io::Error::from(std::io::ErrorKind::Other))?
                    .extend_from_slice(bytes);
                Ok(())
            }
        }
    }
    /// 出力先が端末か。`Stdout`・`Stderr` はそれぞれのストリームを `std::io::IsTerminal` で調べる。
    /// `Capture` は偽。
    pub fn is_terminal(&self) -> bool {
        use std::io::IsTerminal;
        match self {
            Self::Stdout => std::io::stdout().is_terminal(),
            Self::Stderr => std::io::stderr().is_terminal(),
            Self::Capture(_) => false,
        }
    }
}

/// 02-09「Program execution flow」の手順 1。コマンドライン引数が正しい UTF-8 でなければ、
/// 最初に見つけた引数の位置（1 から数える）を示す R0301 の報告を返す。呼び出し側は終了状態 1 で終える。
pub fn check_args(args: Vec<OsString>) -> Result<Vec<String>, Box<Diagnostic>> {
    args.into_iter()
        .enumerate()
        .map(|(index, arg)| {
            arg.into_string().map_err(|_| {
                Box::new(
                    crate::diag::DiagBuilder::new(crate::diag::DiagCode::R0301)
                        .arg("index", index.saturating_add(1).to_string())
                        .build(),
                )
            })
        })
        .collect()
}

/// 起点の明示登録なしで実行の入力を作る（設計書 02-09「Fixing path bases and preparing execution」）。
pub fn run_input(
    entry: &EntrySpec,
    arguments: Vec<String>,
    working_directory: PathBuf,
) -> std::io::Result<RunInput> {
    run_input_registered(
        entry,
        arguments,
        working_directory,
        &PathRegistrations::default(),
    )
    .map_err(unregistered_input_error)
}

fn unregistered_input_error(error: RunInputError) -> std::io::Error {
    match error {
        RunInputError::Input(error) => error,
        RunInputError::Registration(_) => std::io::Error::other(text::UNEXPECTED_REGISTRATION),
    }
}

/// 明示の登録を解決してから入口の起点と合わせ、実行時に使う起点を一度だけ固定する
/// （設計書 02-09「Fixing path bases and preparing execution」）。
pub fn run_input_registered(
    entry: &EntrySpec,
    arguments: Vec<String>,
    working_directory: PathBuf,
    registrations: &PathRegistrations,
) -> Result<RunInput, RunInputError> {
    let bases = resolve_run_bases(working_directory, registrations)?;
    run_input_at(entry, arguments, &bases, None)
}

/// 一回の起動に共通の起点を固定する。各入口で HOME や登録先のリンクを調べ直さない
/// （設計書 02-09「Fixing path bases and preparing execution」）。
pub(crate) fn resolve_run_bases(
    working_directory: PathBuf,
    registrations: &PathRegistrations,
) -> Result<RunBases, RunInputError> {
    resolve_run_bases_with_home(working_directory, registrations, std::env::var_os("HOME"))
}

fn resolve_run_bases_with_home(
    working_directory: PathBuf,
    registrations: &PathRegistrations,
    home: Option<OsString>,
) -> Result<RunBases, RunInputError> {
    let cwd = std::fs::canonicalize(&working_directory)
        .and_then(|path| scope_path(&path))
        .map_err(RunInputError::Input)?;
    // HOME が解決できない場合は未束縛を保ち、必要な契約の検査へ渡す
    // （設計書 02-09「Fixing path bases and preparing execution」）。別の起点で代用すると契約の対象が変わる。
    let home = home
        .filter(|value| value.to_str().is_some())
        .and_then(|value| std::fs::canonicalize(value).ok())
        .and_then(|path| scope_path(&path).ok());
    let directory = |path: &RegistrationPath| {
        resolve_registration(path, home.as_ref(), true).map(|(path, _)| path)
    };
    let work = registrations
        .work
        .as_ref()
        .map(directory)
        .transpose()
        .map_err(|error| RunInputError::Registration(RegistrationError::Work(error.to_string())))?;
    let tmp = registrations
        .tmp
        .as_ref()
        .map(directory)
        .transpose()
        .map_err(|error| RunInputError::Registration(RegistrationError::Tmp(error.to_string())))?;
    let secrets = match &registrations.secrets {
        SecretsRegistration::Unspecified => None,
        SecretsRegistration::Empty => Some(Vec::new()),
        SecretsRegistration::Patterns(paths) => {
            if paths.is_empty() {
                return Err(RunInputError::Registration(RegistrationError::Secrets(
                    text::NO_SECRET_PATHS.to_owned(),
                )));
            }
            let mut patterns = paths
                .iter()
                .map(|path| {
                    let (stem, kind) = resolve_registration(path, home.as_ref(), false)?;
                    PathPattern::new(kind, stem).map_err(|_| invalid_path_base())
                })
                .collect::<std::io::Result<Vec<_>>>()
                .map_err(|error| {
                    RunInputError::Registration(RegistrationError::Secrets(error.to_string()))
                })?;
            // 表記の異なる登録でも、解決後の幹と種類が同じなら同じ範囲である
            // （設計書 02-09「Fixing path bases and preparing execution」）。
            patterns.sort_unstable();
            patterns.dedup();
            Some(patterns)
        }
    };
    Ok(RunBases {
        working_directory,
        cwd,
        home,
        work,
        tmp,
        secrets,
    })
}

/// 共通の起点に入口の情報を加える。project の正規化済みの根を共有する場合は、
/// その入口を選んだ根を渡す（設計書 02-09「Fixing path bases and preparing execution」）。
pub(crate) fn run_input_at(
    entry: &EntrySpec,
    arguments: Vec<String>,
    bases: &RunBases,
    project_root: Option<&ScopePath>,
) -> Result<RunInput, RunInputError> {
    let path = std::fs::canonicalize(&entry.path).map_err(RunInputError::Input)?;
    let script_directory = path
        .parent()
        .ok_or_else(|| RunInputError::Input(std::io::Error::other(text::SCRIPT_HAS_NO_PARENT)))?
        .to_path_buf();
    let script_base = scope_path(&script_directory).map_err(RunInputError::Input)?;
    // project の根は入口を選んだディレクトリなので、リンク先の親とは別に固定する
    // （設計書 02-09「Fixing path bases and preparing execution」）。
    let root = match (entry.form, project_root) {
        (EntryForm::SingleFile, None) => script_base,
        (EntryForm::SingleFile, Some(_)) => {
            return Err(RunInputError::Input(invalid_path_base()));
        }
        (EntryForm::Project, Some(root)) => root.clone(),
        (EntryForm::Project, None) => std::fs::canonicalize(&entry.root)
            .and_then(|path| scope_path(&path))
            .map_err(RunInputError::Input)?,
    };
    let path_env = PathEnv::new(
        root,
        bases.cwd.clone(),
        bases.home.clone(),
        bases.work.clone(),
        bases.tmp.clone(),
        bases.secrets.clone(),
    )
    .map_err(|_| RunInputError::Input(invalid_path_base()))?;
    Ok(RunInput {
        arguments,
        working_directory: bases.working_directory.clone(),
        script_directory,
        path_env,
    })
}

fn resolve_registration(
    registration: &RegistrationPath,
    home: Option<&ScopePath>,
    directory: bool,
) -> std::io::Result<(ScopePath, PathKind)> {
    let (base, parts, kind) = match registration {
        RegistrationPath::Absolute(pattern) => (None, pattern.stem().parts(), pattern.kind()),
        RegistrationPath::HomeRelative { suffix, kind } => (
            Some(home.ok_or_else(|| std::io::Error::other(text::HOME_NOT_BOUND))?),
            suffix.as_slice(),
            *kind,
        ),
    };
    // 登録型は埋め込み側でも作れるため、OS が語を正規化する前に要素を検証する
    // （設計書 02-09「Fixing path bases and preparing execution」）。
    if (directory && kind != PathKind::Exact)
        || parts
            .iter()
            .any(|part| part.contains(['*', '?', '[', ']', '{', '}']))
    {
        return Err(invalid_path_base());
    }
    let stem = ScopePath::from_parts(parts.to_vec()).map_err(|_| invalid_path_base())?;
    let mut path = PathBuf::from("/");
    if let Some(base) = base {
        path.extend(base.parts());
    }
    path.extend(stem.parts());
    let resolved = canonicalize_registration(&path, directory)?;
    Ok((scope_path(&resolved)?, kind))
}

fn canonicalize_registration(mut path: &Path, directory: bool) -> std::io::Result<PathBuf> {
    use std::io::{Error, ErrorKind};

    let mut missing = Vec::new();
    loop {
        // work/tmp は起点自身のリンクを固定できる既存のディレクトリに限る。
        // 秘密の範囲では、リンクを辿らない検査で未作成の要素と実体がないリンクを区別する
        // （設計書 02-09「Fixing path bases and preparing execution」）。
        match std::fs::symlink_metadata(path) {
            Ok(_) => {
                let mut resolved = std::fs::canonicalize(path)?;
                if (directory || !missing.is_empty()) && !std::fs::metadata(&resolved)?.is_dir() {
                    return Err(Error::new(ErrorKind::NotADirectory, text::NOT_A_DIRECTORY));
                }
                resolved.extend(missing.into_iter().rev());
                return Ok(resolved);
            }
            Err(error) if !directory && error.kind() == ErrorKind::NotFound => {
                let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
                    return Err(error);
                };
                missing.push(name);
                path = parent;
            }
            Err(error) => return Err(error),
        }
    }
}

fn scope_path(path: &Path) -> std::io::Result<ScopePath> {
    let text = path.to_str().ok_or_else(invalid_path_encoding)?;
    ScopePath::parse(text).map_err(|_| invalid_path_base())
}

#[cold]
#[inline(never)]
fn invalid_path_base() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidInput, text::INVALID_PATH_BASE)
}

#[cold]
#[inline(never)]
fn invalid_path_encoding() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidInput, text::PATH_NOT_UTF8)
}

mod text {
    pub const MISSING_ENTRY_BASES: &str = "missing required bases for entry prototype";
    pub const SCRIPT_HAS_NO_PARENT: &str = "script has no parent";
    pub const PATH_NOT_UTF8: &str = "path base is not valid UTF-8";
    pub const INVALID_PATH_BASE: &str = "invalid path base";
    pub const HOME_NOT_BOUND: &str = "HOME could not be resolved";
    pub const NOT_A_DIRECTORY: &str = "expected a directory";
    pub const NO_SECRET_PATHS: &str = "expected at least one registered pattern";
    pub const UNEXPECTED_REGISTRATION: &str = "registration error without a registration";
}

/// プロセス全体の中断の印を読む読み口を作り、`SIGINT`・`SIGTERM`（Windows では Ctrl-C と Ctrl-Break）を受ける設定をする
/// （02-09「Interrupt requests」）。二度目の要求で OS の既定の振る舞いが起きるように、一度目の後に登録を戻す。
/// CLI の `run` と `test` が、コマンドラインを解釈した後、検査の前に一度だけ呼ぶ（02-11「Single CLI execution」の手順 2）。
pub fn process_interrupt() -> std::io::Result<Box<dyn InterruptSource>> {
    interrupt::register()
}

mod interrupt;

/// 02-09「Program execution flow」の手順 2〜5。実行ごとの状態を作り、`main` を最初のタスクとして実行し、
/// 出力の最後の転送を標準出力、標準エラー出力の順に行ってから、終わり方・終了状態・報告を返す。
/// VM の実行を `runtime::panic::catch` で囲み、捕らえた panic は処理系の不具合（終了状態 3）にする。
pub fn run_program(program: &CompiledProgram, env: RunEnv) -> RunEnd {
    run_entry(program, env, &Entry::Main, Default::default()).run
}

// 最初のタスクにする関数（`main` かテストの関数）。
enum Entry {
    Main,
    Test(TestTarget),
}

// `run_program` と `run_test` に共通の手順 2〜5（設計書 02-09「Program execution flow」、02-11「Test execution」）。
fn run_entry(
    program: &CompiledProgram,
    env: RunEnv,
    entry: &Entry,
    externals: crate::external::stats::ExecutionOptions,
) -> TestEnd {
    let test = match entry {
        Entry::Main => None,
        Entry::Test(target) => Some(target),
    };
    if let Err(end) = check_run_bases(program, test, &env.input.path_env) {
        return plain(*end);
    }
    let seed = match getrandom::u64() {
        Ok(seed) => seed,
        Err(error) => {
            return plain(internal_end(&format!(
                "cannot seed hidden random generator: {error}"
            )));
        }
    };
    let wakeup = if let Some(parts) = &env.parts {
        parts
            .workers
            .wakeup()
            .unwrap_or_else(super::io::event::wakeup_without_poll)
    } else {
        match super::io::event::wakeup_with_poll() {
            Ok(wakeup) => wakeup,
            Err(error) => {
                return plain(internal_end(&format!("cannot create event loop: {error}")));
            }
        }
    };
    let _interrupt_guard = if env.parts.is_none() {
        match env.interrupt.attach(&wakeup) {
            Ok(guard) => guard,
            Err(error) => {
                return plain(internal_end(&format!("cannot attach interrupt: {error}")));
            }
        }
    } else {
        None
    };
    let outputs = (
        super::io::output::OutputPort::start(
            Stream::Stdout,
            output_sink(env.stdout.clone()),
            env.stdout.is_terminal(),
            wakeup.clone(),
        ),
        super::io::output::OutputPort::start(
            Stream::Stderr,
            output_sink(env.stderr.clone()),
            env.stderr.is_terminal(),
            wakeup.clone(),
        ),
    );
    if let Some(end) = output_start_failure(&outputs) {
        return plain(end);
    }
    // stdin を消費する前に、子へ継がせるストリームを個別に決める（設計書 02-11「Execution inputs and results」）。
    let process_stdio = super::io::services::ProcessStdio {
        inherit_stdin: matches!(env.stdin, StdinSource::Process),
        inherit_stdout: matches!(env.stdout, OutputTarget::Stdout),
        inherit_stderr: matches!(env.stderr, OutputTarget::Stderr),
    };
    let stdin: Box<dyn super::io::ops::StdinReader> = match env.stdin {
        StdinSource::Process => Box::new(std::io::BufReader::new(std::io::stdin())),
        StdinSource::Empty => Box::new(std::io::Cursor::new(Vec::<u8>::new())),
        StdinSource::Bytes(bytes) => Box::new(std::io::Cursor::new(bytes)),
    };
    let parts = env
        .parts
        .unwrap_or_else(|| RuntimeParts::real(wakeup.clone()));
    let mut rt = super::io::services::IoRuntime::new(
        env.input,
        env.mode,
        outputs,
        stdin,
        parts,
        env.interrupt,
        wakeup,
    );
    rt.random_state = crate::runtime::random::seeded_state(seed);
    rt.process_stdio = process_stdio;
    rt.dev_panic_after_first_write = env.dev_panic_after_first_write;
    run_vm_entry(program, env.vm, env.heap, rt, entry, externals)
}
/// VM と外部の資源を作る前に契約の入力を検査する
/// （設計書 02-09「Fixing path bases and preparing execution」）。
pub(crate) fn check_run_bases(
    program: &CompiledProgram,
    test: Option<&TestTarget>,
    env: &PathEnv,
) -> Result<(), Box<RunEnd>> {
    use crate::types::scope::expr::{MissingBase, PathBase};
    let proto = match test {
        None => program.main,
        Some(target) => Some(target.proto),
    };
    let Some(bases) = proto.and_then(|p| program.entry_bases.get(&p)) else {
        return Err(Box::new(internal_end(text::MISSING_ENTRY_BASES)));
    };
    let Err(missing) = bases.ready(env) else {
        return Ok(());
    };
    let name = match missing {
        MissingBase::Base(PathBase::Root) => "{root}",
        MissingBase::Base(PathBase::Cwd) => "{cwd}",
        MissingBase::Base(PathBase::Home) => "{home}",
        MissingBase::Base(PathBase::Work) => "{work}",
        MissingBase::Base(PathBase::Tmp) => "{tmp}",
        MissingBase::Secrets => "{secrets}",
    };
    Err(Box::new(RunEnd {
        exit_code: EXIT_FAILURE,
        end: EndKind::Stopped,
        reports: vec![
            crate::diag::DiagBuilder::new(crate::diag::DiagCode::R0302)
                .arg("base", name)
                .build(),
        ],
        ..internal_end_fields()
    }))
}

// 書き込みを始める前に準備の失敗を報告する（設計書 02-09「Program execution flow」）。
fn output_start_failure(
    outputs: &(super::io::output::OutputPort, super::io::output::OutputPort),
) -> Option<RunEnd> {
    outputs
        .0
        .start_error()
        .or_else(|| outputs.1.start_error())
        .map(|error| internal_end(&format!("cannot start output thread: {error}")))
}

fn plain(run: RunEnd) -> TestEnd {
    TestEnd {
        run,
        check_failure: None,
        release_failures: Vec::new(),
    }
}
// 出力先を所有する IO 実行器で実行し、報告より先に最後の転送を終える（設計書 02-09）。
#[cfg(test)]
fn run_vm(
    program: &CompiledProgram,
    config: VmConfig,
    heap: HeapConfig,
    rt: super::io::services::IoRuntime,
) -> RunEnd {
    run_vm_entry(program, config, heap, rt, &Entry::Main, Default::default()).run
}
fn run_vm_entry(
    program: &CompiledProgram,
    config: VmConfig,
    heap: HeapConfig,
    mut rt: super::io::services::IoRuntime,
    entry: &Entry,
    externals: crate::external::stats::ExecutionOptions,
) -> TestEnd {
    let mut vm = crate::vm::Vm::new(program, config, heap);
    vm.configure_externals(externals);

    let mut end = match crate::runtime::panic::catch(|| {
        let started = match entry {
            Entry::Main => vm.start_main(),
            Entry::Test(target) => {
                vm.start_test(target.proto, target.kind, Arc::clone(&target.assert))
            }
        };
        if let Err(info) = started {
            return crate::vm::VmStep::Stopped(crate::vm::StopEnd {
                reason: crate::vm::StopReason::Error(*info),
                release_failures: Vec::new(),
            });
        }
        loop {
            match vm.run(&mut rt) {
                crate::vm::VmStep::Requests(ids) => {
                    for id in ids {
                        vm.serve_request(&mut rt, id);
                    }
                }
                finished @ (crate::vm::VmStep::Finished(_) | crate::vm::VmStep::Stopped(_)) => {
                    return finished;
                }
            }
        }
    }) {
        Ok(VmStep::Stopped(crate::vm::StopEnd {
            reason: StopReason::CheckFailed(_),
            release_failures,
        })) if matches!(entry, Entry::Test(_)) => match vm.take_check_failure() {
            // 確認の失敗の報告は実行器が記録から作る（設計書 02-11「Test execution」の表）。
            Some(failure) => TestEnd {
                run: RunEnd {
                    exit_code: EXIT_FAILURE,
                    end: EndKind::CheckFailed,
                    main_error: None,
                    die_failure: None,
                    reports: Vec::new(),
                    heap: HeapStats::default(),
                },
                check_failure: Some(failure),
                release_failures,
            },
            None => plain(internal_end("check failure record missing")),
        },
        Ok(step) => plain(step_end(program, step)),
        Err(panic) => plain(RunEnd {
            reports: vec![report::internal_diagnostic(
                "run",
                &panic.message,
                Some(&panic),
                report::FaultThread::Vm,
            )],
            ..internal_end_fields()
        }),
    };
    if let Some(panic) = rt.worker_bug.take() {
        record_internal_panic(&mut end, &panic, report::FaultThread::Worker);
    }
    // panic の場合も標準出力、標準エラー出力の順に最後の転送を終える（設計書 02-09）。
    for port in [&mut rt.stdout, &mut rt.stderr] {
        if let Err(failure) = port.finish() {
            match failure {
                super::io::output::WriteFailure::Io(reason) => {
                    flush_failure(&mut end.run, port.stream, &reason)
                }
                super::io::output::WriteFailure::Panicked(panic) => {
                    record_internal_panic(&mut end, &panic, report::FaultThread::Writer);
                }
            }
        }
    }
    // 最後の呼び出しから転送の完了までに受けた中断も、値で終わった実行に反映する。
    // 全タスクは終了済みなので止める手順は始めず、既に止まった理由と転送の失敗の報告は
    // 変えない（設計書 02-09「Interrupt requests」「Program execution flow」）。
    if matches!(end.run.end, EndKind::Returned | EndKind::MainError) && rt.interrupt.requested() {
        end.run.end = EndKind::Interrupted;
        end.run.exit_code = EXIT_INTERRUPTED;
        end.run.main_error = None;
        end.run.die_failure = None;
    }
    end.run.heap = vm.heap_stats();
    end
}

use crate::runtime::report;
use crate::runtime::{Stop, Stream};
use crate::vm::{MainOutcome, StopReason, VmStep};

// VM が写した同じ panic だけをまとめ、別の不具合の記録を残す
// （設計書 02-10「Reporting internal errors and implementation limits」）。
fn record_internal_panic(
    end: &mut TestEnd,
    panic: &super::panic::PanicReport,
    thread: report::FaultThread,
) {
    let diagnostic = report::internal_diagnostic("run", &panic.message, Some(panic), thread);
    let copied = report::internal_diagnostic("run", &panic.message, None, report::FaultThread::Vm);
    if end.run.end != EndKind::Internal {
        *end = plain(RunEnd {
            reports: vec![diagnostic],
            ..internal_end_fields()
        });
    } else if let Some(report) = end.run.reports.iter_mut().find(|r| **r == copied) {
        *report = diagnostic;
    } else if thread == report::FaultThread::Worker {
        // 作業用のスレッドの不具合は VM の panic より前に記録される。
        end.run.reports.insert(0, diagnostic);
    } else {
        end.run.reports.push(diagnostic);
    }
}

fn internal_end_fields() -> RunEnd {
    RunEnd {
        exit_code: EXIT_INTERNAL,
        end: EndKind::Internal,
        main_error: None,
        die_failure: None,
        reports: Vec::new(),
        heap: HeapStats::default(),
    }
}
fn internal_end(message: &str) -> RunEnd {
    RunEnd {
        reports: vec![report::internal_diagnostic(
            "run",
            message,
            None,
            report::FaultThread::Vm,
        )],
        ..internal_end_fields()
    }
}
fn step_end(program: &CompiledProgram, step: VmStep) -> RunEnd {
    let mut end = RunEnd {
        exit_code: EXIT_OK,
        end: EndKind::Returned,
        main_error: None,
        die_failure: None,
        reports: Vec::new(),
        heap: HeapStats::default(),
    };
    match step {
        VmStep::Finished(MainOutcome::Ok) => {}
        VmStep::Finished(MainOutcome::Error(message)) => {
            end.end = EndKind::MainError;
            end.exit_code = EXIT_FAILURE;
            end.main_error = Some(message);
        }
        VmStep::Requests(_) => {
            return internal_end("execution ended with pending requests");
        }
        VmStep::Stopped(stopped) => match stopped.reason {
            StopReason::Error(info) => {
                let mut diagnostic = report::stop_diagnostic(program, &info);
                end.end = if matches!(info.stop, Stop::Internal(_)) {
                    EndKind::Internal
                } else {
                    report::add_release_failures(
                        &mut diagnostic,
                        program,
                        &stopped.release_failures,
                    );
                    EndKind::Stopped
                };
                end.exit_code = if end.end == EndKind::Internal {
                    EXIT_INTERNAL
                } else {
                    EXIT_FAILURE
                };
                end.reports.push(diagnostic);
            }
            StopReason::Exit { code, die_failure } => {
                end.end = EndKind::Exited(code);
                end.exit_code = code;
                if code == EXIT_FAILURE {
                    end.die_failure = die_failure;
                }
                end.reports = stopped
                    .release_failures
                    .iter()
                    .map(|failure| {
                        report::release_report(program, failure, report::ReleaseCause::Exit(code))
                    })
                    .collect();
            }
            StopReason::Interrupted => {
                end.end = EndKind::Interrupted;
                end.exit_code = EXIT_INTERRUPTED;
                end.reports = stopped
                    .release_failures
                    .iter()
                    .map(|failure| {
                        report::release_report(program, failure, report::ReleaseCause::Interrupted)
                    })
                    .collect();
            }
            StopReason::CheckFailed(_) => return internal_end("main ended with CheckFailed"),
        },
    }
    end
}
fn flush_failure(end: &mut RunEnd, stream: Stream, reason: &str) {
    match end.end {
        EndKind::Returned | EndKind::MainError => {
            end.exit_code = EXIT_FAILURE;
            end.reports.push(report::write_failed(stream, reason));
        }
        EndKind::Stopped => {
            if let Some(diagnostic) = end.reports.first_mut() {
                report::add_flush_failure(diagnostic, stream, reason);
            }
        }
        EndKind::Exited(_) | EndKind::Interrupted => {
            end.reports.push(report::write_failed(stream, reason))
        }
        EndKind::Internal | EndKind::CheckFailed => {}
    }
}

// 出力先は書き出し用のスレッドが所有する。書き込みの失敗を最後の転送で報告する（設計書 02-09）。
struct TargetWriter(OutputTarget);
impl std::io::Write for TargetWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.write_bytes(bytes)?;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn output_sink(target: OutputTarget) -> Box<dyn std::io::Write + Send> {
    Box::new(TargetWriter(target))
}
impl super::io::ops::StdinReader for std::io::Cursor<Vec<u8>> {}
impl super::io::ops::StdinReader for std::io::BufReader<std::io::Stdin> {}

#[cfg(test)]
mod tests {
    // 関門: 出力の最終転送が失敗した場合の終了状態と報告、開始時の失敗を公開の run_program で確かめる。
    // VM と IO の単独のテストは、最後の転送で失敗した後の終わり方の分類を捕まえない（設計書 02-09）。
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]
    use super::*;
    use crate::modules::EntryForm;
    mod interrupt;
    mod registered_bases;
    mod test_entry;

    fn run_input_with_home(
        entry: &EntrySpec,
        arguments: Vec<String>,
        working_directory: PathBuf,
        home: Option<OsString>,
    ) -> std::io::Result<RunInput> {
        let bases =
            resolve_run_bases_with_home(working_directory, &PathRegistrations::default(), home)
                .map_err(unregistered_input_error)?;
        run_input_at(entry, arguments, &bases, None).map_err(unregistered_input_error)
    }
    // 関門: 公開の run_input で基準の決定と失敗を確かめる。環境の変更は子プロセスへ限る。
    // 実行後の読み口も同じ値を返し、リンクの付け替えで契約の対象が変わらないことを守る
    // （設計書 02-09「Fixing path bases and preparing execution」）。
    #[test]
    fn path_env_is_fixed_once_from_entry() {
        use crate::builtins::iface::IoServices;
        use crate::types::scope::expr::PathBase;
        use std::os::unix::ffi::OsStringExt;
        use std::os::unix::fs::symlink;

        const CASE: &str = "BENITOITE_TEST_PATH_ENV_CASE";
        if let Some(case) = std::env::var_os(CASE) {
            let entry = EntrySpec {
                path: "entry.bnt".into(),
                display_name: "entry.bnt".into(),
                // 単体指定の根は `.` だが、実行の Root はリンク先の親である
                // （設計書 02-09「Fixing path bases and preparing execution」）。
                root: ".".into(),
                requested: "entry.bnt".into(),
                form: EntryForm::SingleFile,
            };
            let result = run_input(&entry, vec!["argument".into()], "../cwd-link".into());
            if case != "valid" {
                assert_eq!(
                    result.unwrap().path_env.lookup(PathBase::Home),
                    None,
                    "{case:?}"
                );
                return;
            }
            let input = result.unwrap();
            let base = std::env::current_dir()
                .unwrap()
                .parent()
                .unwrap()
                .to_path_buf();
            let expected_path = |name: &str| {
                crate::types::scope::Path::parse(base.join(name).to_str().unwrap()).unwrap()
            };
            assert_eq!(
                input.path_env.lookup(PathBase::Root),
                Some(&expected_path("scripts"))
            );
            assert_eq!(
                input.path_env.lookup(PathBase::Cwd),
                Some(&expected_path("cwd"))
            );
            assert_eq!(
                input.path_env.lookup(PathBase::Home),
                Some(&expected_path("home"))
            );
            assert_eq!(input.arguments, ["argument"]);
            assert_eq!(input.script_directory, base.join("scripts"));
            let direct_entry = EntrySpec {
                path: base.join("scripts/main.bnt"),
                requested: base.join("scripts/main.bnt"),
                ..entry
            };
            let direct = run_input(&direct_entry, Vec::new(), base.join("cwd")).unwrap();
            assert_eq!(direct.path_env, input.path_env);
            let snapshot = input.path_env.clone();
            for link in ["cwd-link", "home-link"] {
                std::fs::remove_file(base.join(link)).unwrap();
                symlink(base.join("other"), base.join(link)).unwrap();
            }
            std::fs::remove_file("entry.bnt").unwrap();
            symlink(base.join("other/main.bnt"), "entry.bnt").unwrap();
            // 環境の読み口は新しいリンク先を観測するが、保存済みの σ は変わらない。
            assert_eq!(
                std::fs::canonicalize("entry.bnt").unwrap(),
                base.join("other/main.bnt")
            );
            assert_eq!(
                std::fs::canonicalize(std::env::var_os("HOME").unwrap()).unwrap(),
                base.join("other")
            );
            let fixed = crate::builtins::funcs::fixed_io::FixedIo::new(input.clone());
            assert_eq!(fixed.path_env(), &snapshot);
            let mut runtime = crate::vm::dispatch::test_support::TestIo::new(input);
            let mut resources = crate::runtime::io::resources::ResourceTable::default();
            let view = crate::runtime::io::services::IoView {
                rt: &mut runtime.rt,
                resources: &mut resources,
            };
            assert_eq!(view.path_env(), &snapshot);
            return;
        }

        for case in [
            "valid",
            "unset",
            "missing-directory",
            "non-utf8",
            "dangling-link",
        ] {
            let fixture = PathEnvDirectory::new();
            let base = &fixture.0;
            for name in ["scripts", "cwd", "home", "other"] {
                std::fs::create_dir(base.join(name)).unwrap();
            }
            std::fs::write(base.join("scripts/main.bnt"), "").unwrap();
            std::fs::write(base.join("other/main.bnt"), "").unwrap();
            // 祖先のパッケージの設定を入口の root の決定へ使わない（設計書 02-09「Fixing path bases and preparing execution」）。
            std::fs::write(base.join("package.bnt"), "invalid package contents").unwrap();
            symlink(base.join("scripts/main.bnt"), base.join("cwd/entry.bnt")).unwrap();
            symlink(base.join("cwd"), base.join("cwd-link")).unwrap();
            symlink(base.join("home"), base.join("home-link")).unwrap();
            let mut command = std::process::Command::new(std::env::current_exe().unwrap());
            command
                .args([
                    "--exact",
                    "runtime::run::tests::path_env_is_fixed_once_from_entry",
                ])
                .current_dir(base.join("cwd"))
                .env(CASE, case)
                .env("HOME", base.join("home-link"));
            match case {
                "unset" => {
                    command.env_remove("HOME");
                }
                "missing-directory" => {
                    command.env("HOME", base.join("absent"));
                }
                "non-utf8" => {
                    command.env("HOME", OsString::from_vec(vec![b'/', b'h', 0xff]));
                }
                "dangling-link" => {
                    std::fs::remove_file(base.join("home-link")).unwrap();
                    symlink(base.join("absent"), base.join("home-link")).unwrap();
                }
                _ => {}
            }
            let output = command.output().unwrap();
            assert!(
                output.status.success(),
                "{case}: {:?}\n{}\n{}",
                output.status,
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    #[test]
    fn missing_home_leaves_home_unbound() {
        use crate::types::scope::expr::PathBase;
        use std::os::unix::ffi::OsStringExt;
        use std::os::unix::fs::symlink;

        let fixture = PathEnvDirectory::new();
        let base = &fixture.0;
        let entry = EntrySpec {
            path: base.join("main.bnt"),
            display_name: "main.bnt".into(),
            root: base.clone(),
            requested: base.join("main.bnt"),
            form: EntryForm::SingleFile,
        };
        std::fs::write(&entry.path, "").unwrap();
        std::fs::create_dir(base.join("home")).unwrap();
        symlink(base.join("absent"), base.join("dangling")).unwrap();
        let non_utf8 = base.join(OsString::from_vec(vec![b'h', 0xff]));
        for (name, home, expected_home) in [
            ("unset", None, None),
            (
                "missing-directory",
                Some(base.join("absent").into_os_string()),
                None,
            ),
            (
                "dangling-link",
                Some(base.join("dangling").into_os_string()),
                None,
            ),
            ("non-utf8", Some(non_utf8.into_os_string()), None),
            (
                "valid",
                Some(base.join("home").into_os_string()),
                Some(
                    crate::types::scope::Path::parse(base.join("home").to_str().unwrap()).unwrap(),
                ),
            ),
        ] {
            let input = run_input_with_home(&entry, Vec::new(), base.clone(), home).unwrap();
            assert_eq!(
                input.path_env.lookup(PathBase::Home),
                expected_home.as_ref(),
                "{name}"
            );
            let expected_base = crate::types::scope::Path::parse(base.to_str().unwrap()).unwrap();
            assert_eq!(
                input.path_env.lookup(PathBase::Root),
                Some(&expected_base),
                "{name}"
            );
            assert_eq!(
                input.path_env.lookup(PathBase::Cwd),
                Some(&expected_base),
                "{name}"
            );
        }
        for (name, entry_path, cwd) in [
            ("missing-root", base.join("absent.bnt"), base.clone()),
            ("missing-cwd", entry.path.clone(), base.join("absent")),
        ] {
            let invalid_entry = EntrySpec {
                requested: entry_path.clone(),
                path: entry_path,
                ..entry.clone()
            };
            assert_eq!(
                run_input_with_home(&invalid_entry, Vec::new(), cwd, None)
                    .unwrap_err()
                    .kind(),
                std::io::ErrorKind::NotFound,
                "{name}"
            );
        }
    }

    #[test]
    fn program_without_home_runs_without_home() {
        use crate::types::scope::expr::PathBase;

        let fixture = PathEnvDirectory::new();
        let source = "function main() -> Unit\n ()\nend function\n";
        let entry = EntrySpec {
            path: fixture.0.join("main.bnt"),
            display_name: "main.bnt".into(),
            root: fixture.0.clone(),
            requested: fixture.0.join("main.bnt"),
            form: EntryForm::SingleFile,
        };
        std::fs::write(&entry.path, source).unwrap();
        let input = run_input_with_home(&entry, Vec::new(), fixture.0.clone(), None).unwrap();
        assert_eq!(input.path_env.lookup(PathBase::Home), None);
        let program = compiled(source);
        for mode in [ExecMode::Direct, ExecMode::Request] {
            let mut env = environment();
            env.input = input.clone();
            env.mode = mode;
            let end = run_program(&program, env);
            assert_eq!(end.end, EndKind::Returned, "{:?}", end.reports);
            assert_eq!(end.exit_code, EXIT_OK);
            assert!(end.reports.is_empty(), "{:?}", end.reports);
        }
    }

    #[test]
    fn path_env_leaves_work_tmp_secrets_unbound() {
        use crate::types::scope::expr::PathBase;
        let fixture = PathEnvDirectory::new();
        let path = fixture.0.join("main.bnt");
        std::fs::write(&path, "").unwrap();
        let entry = EntrySpec {
            requested: path.clone(),
            path,
            display_name: "main.bnt".into(),
            root: fixture.0.clone(),
            form: EntryForm::SingleFile,
        };
        let input = run_input(&entry, Vec::new(), fixture.0.clone()).unwrap();
        assert_eq!(input.path_env.lookup(PathBase::Work), None);
        assert_eq!(input.path_env.lookup(PathBase::Tmp), None);
        assert_eq!(input.path_env.secrets(), None);
    }

    struct PathEnvDirectory(PathBuf);
    impl PathEnvDirectory {
        fn new() -> Self {
            for attempt in 0..1000 {
                let path = std::env::temp_dir().join(format!(
                    "benitoite-path-env-{}-{attempt}",
                    std::process::id()
                ));
                match std::fs::create_dir(&path) {
                    Ok(()) => return Self(std::fs::canonicalize(path).unwrap()),
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(error) => panic!("cannot create path environment fixture: {error}"),
                }
            }
            panic!("no unused path environment fixture directory")
        }
    }
    impl Drop for PathEnvDirectory {
        fn drop(&mut self) {
            let _removed = std::fs::remove_dir_all(&self.0);
        }
    }
    fn compiled(source: &str) -> CompiledProgram {
        crate::pipeline::on_large_stack(|| {
            let checked = crate::pipeline::check_text(
                "main.bnt",
                source.as_bytes(),
                crate::pipeline::CheckOptions {
                    require_main: true,
                    deny_warnings: false,
                },
            );
            assert!(checked.program.is_some(), "{:?}", checked.diagnostics);
            let checked_program = checked.program.as_ref().unwrap();
            let core = crate::pipeline::desugar_checked(checked_program).unwrap();
            crate::pipeline::compile(&core, checked.sources, &checked_program.types.narrowed)
                .unwrap()
        })
        .unwrap()
    }
    fn contract_source(base: Option<&str>) -> String {
        let uses = base.map_or_else(String::new, |base| format!(", File.Read[\"{{{base}}}\"]"));
        format!(
            "import Benitoite.Unofficial.IO.Console\nimport Benitoite.Unofficial.IO.File\nfunction main() -> Unit uses Console.Write{uses}\n Console.write(\"started\")\nend function\n"
        )
    }

    fn assert_prepared_run(program: &CompiledProgram, env: RunEnv, missing: Option<&str>) {
        let OutputTarget::Capture(out) = &env.stdout else {
            panic!("capture missing")
        };
        let out = Arc::clone(out);
        let end = run_program(program, env);
        if let Some(name) = missing {
            assert_eq!(end.end, EndKind::Stopped);
            assert_eq!(end.exit_code, EXIT_FAILURE);
            assert_eq!(end.reports.len(), 1);
            assert_eq!(end.reports[0].code, Some(crate::diag::DiagCode::R0302));
            assert!(end.reports[0].message.contains(name), "{:?}", end.reports);
            assert!(out.lock().unwrap().is_empty());
        } else {
            assert_eq!(end.end, EndKind::Returned, "{:?}", end.reports);
            assert_eq!(end.exit_code, EXIT_OK);
            assert!(end.reports.is_empty());
            assert_eq!(out.lock().unwrap().as_slice(), b"started");
        }
    }

    #[test]
    fn unbound_required_base_stops_before_main() {
        use crate::types::scope::Path;
        use crate::types::scope::expr::{PathBase, PathEnv};
        let mut rows: Vec<_> = ["work", "tmp", "secrets"]
            .into_iter()
            .map(|base| (base, contract_source(Some(base))))
            .collect();
        // Lean: Required.base / Child.ty.data → constructor。使わない欄も実行前に必要とする。
        rows.push((
            "work",
            r#"
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.Scope
data Choice
 Empty
 Hidden(Scope.PathIn["{work}/x"])
end data
function main() -> Unit uses Console.Write
 bind _ <- Choice.Empty
 Console.write("started")
end function
"#
            .into(),
        ));
        // Lean: Required.secrets / Child.ty.dict → typeclass → 呼ばないメソッドの契約。
        rows.push((
            "secrets",
            r#"
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.File
trait Readable[T]
 function unused(value: T) -> Unit uses File.Read["{secrets}"]
end trait
implement Readable[Integer]
 function unused(value: Integer) -> Unit uses File.Read["{secrets}"]
  ()
 end function
end implement
function needs[T: Readable](value: T) -> Unit
 ()
end function
function main() -> Unit uses Console.Write
 needs(1)
 Console.write("started")
end function
"#
            .into(),
        ));
        for (base, source) in rows {
            let program = compiled(&source);
            let required = &program.entry_bases[&program.main.unwrap()];
            assert_eq!(required.secrets, base == "secrets");
            assert_eq!(required.bases.contains(&PathBase::Work), base == "work");
            for mode in [ExecMode::Direct, ExecMode::Request] {
                let mut env = environment();
                env.mode = mode;
                assert_prepared_run(&program, env, Some(base));
                let mut env = environment();
                env.mode = mode;
                let path = Path::parse("/bound").unwrap();
                env.input.path_env = PathEnv::new(
                    path.clone(),
                    path.clone(),
                    None,
                    Some(path.clone()),
                    Some(path),
                    Some(vec![]),
                )
                .unwrap();
                // secrets の明示の空一覧は「束縛済み」である（PathEnv.Ready）。
                assert_prepared_run(&program, env, None);
            }
        }
        // TestTarget の原型ごとに別の契約を使い、main の契約を代用しない。
        let prepared = crate::runtime::assert::tests::prepare(
            r#"
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.File
@test
function blocked() -> Unit uses Console.Write, File.Read["{work}"]
 Console.write("started")
end function
@test
function available() -> Unit uses Console.Write
 Console.write("started")
end function
"#,
        );
        for name in ["blocked", "available"] {
            let env = environment();
            let OutputTarget::Capture(out) = &env.stdout else {
                panic!("capture missing")
            };
            let out = Arc::clone(out);
            let end = run_test(
                &prepared.program,
                prepared.target(name, MainKind::Unit),
                env,
            )
            .run;
            if name == "blocked" {
                assert_eq!(end.reports[0].code, Some(crate::diag::DiagCode::R0302));
                assert_eq!(end.exit_code, EXIT_FAILURE);
                assert!(out.lock().unwrap().is_empty());
            } else {
                assert_eq!(end.exit_code, EXIT_OK, "{:?}", end.reports);
                assert_eq!(out.lock().unwrap().as_slice(), b"started");
            }
        }
        let mut program = compiled(&contract_source(None));
        program.entry_bases.clear();
        let env = environment();
        let OutputTarget::Capture(out) = &env.stdout else {
            panic!("capture missing")
        };
        let out = Arc::clone(out);
        let end = run_program(&program, env);
        assert_eq!(end.end, EndKind::Internal);
        assert_eq!(end.exit_code, EXIT_INTERNAL);
        assert!(out.lock().unwrap().is_empty());
    }

    #[test]
    fn missing_home_rejects_only_home_contracts() {
        let fixture = PathEnvDirectory::new();
        for needs_home in [false, true] {
            let source = contract_source(needs_home.then_some("home"));
            let entry = EntrySpec {
                path: fixture.0.join("main.bnt"),
                display_name: "main.bnt".into(),
                root: fixture.0.clone(),
                requested: fixture.0.join("main.bnt"),
                form: EntryForm::SingleFile,
            };
            std::fs::write(&entry.path, &source).unwrap();
            let input = run_input_with_home(&entry, vec![], fixture.0.clone(), None).unwrap();
            let program = compiled(&source);
            for mode in [ExecMode::Direct, ExecMode::Request] {
                let mut env = environment();
                env.mode = mode;
                env.input = input.clone();
                assert_prepared_run(&program, env, needs_home.then_some("home"));
            }
        }
    }

    #[test]
    fn unset_home_child_process_follows_required_bases() {
        const CHILD: &str = "BENITOITE_TEST_REQUIRED_BASES_CHILD";
        if std::env::var_os(CHILD).is_some() {
            assert!(std::env::var_os("HOME").is_none());
            let fixture = PathEnvDirectory::new();
            for needs_home in [false, true] {
                let source = contract_source(needs_home.then_some("home"));
                let entry = EntrySpec {
                    path: fixture.0.join("main.bnt"),
                    display_name: "main.bnt".into(),
                    root: fixture.0.clone(),
                    requested: fixture.0.join("main.bnt"),
                    form: EntryForm::SingleFile,
                };
                std::fs::write(&entry.path, &source).unwrap();
                let input = run_input(&entry, vec![], fixture.0.clone()).unwrap();
                assert!(
                    input
                        .path_env
                        .lookup(crate::types::scope::expr::PathBase::Home)
                        .is_none()
                );
                if !needs_home {
                    let registration = PathRegistrations {
                        work: Some(RegistrationPath::HomeRelative {
                            suffix: Vec::new(),
                            kind: PathKind::Exact,
                        }),
                        ..PathRegistrations::default()
                    };
                    assert!(matches!(
                        run_input_registered(&entry, vec![], fixture.0.clone(), &registration),
                        Err(RunInputError::Registration(RegistrationError::Work(reason)))
                            if reason == text::HOME_NOT_BOUND
                    ));
                }
                let program = compiled(&source);
                let mut env = environment();
                env.input = input;
                assert_prepared_run(&program, env, needs_home.then_some("home"));
            }
            return;
        }
        let home_before = std::env::var_os("HOME");
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "runtime::run::tests::unset_home_child_process_follows_required_bases",
            ])
            .env(CHILD, "1")
            .env_remove("HOME")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(std::env::var_os("HOME"), home_before);
    }

    #[test]
    fn root_cwd_are_always_ready() {
        use crate::types::scope::expr::{PathBase, RequiredBases};
        let fixture = PathEnvDirectory::new();
        for base in ["root", "cwd"] {
            let source = contract_source(Some(base));
            let entry = EntrySpec {
                path: fixture.0.join("main.bnt"),
                display_name: "main.bnt".into(),
                root: fixture.0.clone(),
                requested: fixture.0.join("main.bnt"),
                form: EntryForm::SingleFile,
            };
            std::fs::write(&entry.path, &source).unwrap();
            let input = run_input_with_home(&entry, vec![], fixture.0.clone(), None).unwrap();
            let required = RequiredBases {
                bases: [PathBase::Root, PathBase::Cwd].into_iter().collect(),
                secrets: false,
            };
            assert_eq!(required.ready(&input.path_env), Ok(()));
            let program = compiled(&source);
            let mut env = environment();
            env.input = input;
            assert_prepared_run(&program, env, None);
        }
    }

    fn environment() -> RunEnv {
        RunEnv {
            input: RunInput {
                path_env: crate::types::scope::expr::PathEnv::new(
                    crate::types::scope::Path::parse("/scripts").unwrap(),
                    crate::types::scope::Path::parse("/work").unwrap(),
                    Some(crate::types::scope::Path::parse("/home").unwrap()),
                    None,
                    None,
                    None,
                )
                .unwrap(),
                arguments: vec![],
                working_directory: "/".into(),
                script_directory: "/".into(),
            },
            stdout: OutputTarget::Capture(Arc::new(Mutex::new(Vec::new()))),
            stderr: OutputTarget::Capture(Arc::new(Mutex::new(Vec::new()))),
            stdin: StdinSource::Empty,
            interrupt: Box::new(NoInterrupt),
            parts: None,
            mode: ExecMode::Direct,
            vm: VmConfig::default(),
            heap: HeapConfig::default(),
            dev_panic_after_first_write: false,
        }
    }
    // 関門: VM で捕えた仕事の panic を VM のスレッドと報告する退行を、実行の結果で捕まえる。
    #[test]
    fn panicked_external_work_is_reported_as_worker_failure() {
        use super::super::io::ops::{Completion, JobWork, WorkerJob};
        use super::super::sched::parts::{IdleWake, WorkerExec};
        #[derive(Debug, Default)]
        struct PanickingWork(std::collections::VecDeque<Completion>);
        impl WorkerExec for PanickingWork {
            fn submit(&mut self, mut job: WorkerJob) {
                job.work = JobWork::Builtin(crate::builtins::iface::WorkerWait::new(
                    crate::builtins::iface::Lend::Nothing,
                    |_| panic!("external work panic"),
                    |_, _: (), _| Ok(crate::runtime::heap::Value::Unit),
                ));
                self.0.push_back(super::super::io::ops::execute_job(job));
            }
            fn try_recv(&mut self) -> Option<Completion> {
                self.0.pop_front()
            }
            fn idle(&mut self, _: Option<u64>) -> IdleWake {
                IdleWake::Progress
            }
        }
        crate::runtime::panic::install_hook();
        let program = compiled(
            "import Benitoite.Unofficial.IO.File\nfunction main() -> Unit uses File.Read\n bind _ <- File.readText(\"unused\")\n return ()\nend function\n",
        );
        for mode in [ExecMode::Direct, ExecMode::Request] {
            let mut env = environment();
            env.mode = mode;
            let script = crate::runtime::sched::testing::ScheduleHandle::new([], false);
            let mut parts = script.parts();
            parts.workers = Box::<PanickingWork>::default();
            env.parts = Some(parts);
            let end = run_program(&program, env);
            assert_eq!(end.end, EndKind::Internal);
            assert!(end.die_failure.is_none());
            assert_eq!(end.exit_code, EXIT_INTERNAL);
            assert_eq!(end.reports.len(), 1);
            assert!(
                end.reports[0]
                    .notes
                    .iter()
                    .any(|note| note.contains("worker")),
                "{:?}",
                end.reports
            );
        }
    }
    // 起動の失敗は書き込みを待たず終了状態 3 になる（設計書 02-09「Program execution flow」）。
    #[test]
    fn output_thread_start_failure_stops_before_execution() {
        use super::super::io::output::{OutputPort, WriterShared};
        for stream in [Stream::Stdout, Stream::Stderr] {
            let failed = OutputPort::with_thread(
                stream,
                false,
                Arc::new(WriterShared::default()),
                Err(std::io::Error::other("injected")),
            );
            let started = OutputPort::start(
                stream,
                Box::new(std::io::sink()),
                false,
                super::super::io::event::wakeup_without_poll(),
            );
            let outputs = if stream == Stream::Stdout {
                (failed, started)
            } else {
                (started, failed)
            };
            let end = output_start_failure(&outputs).unwrap();
            assert_eq!(end.end, EndKind::Internal);
            assert!(end.die_failure.is_none());
            assert_eq!(end.exit_code, EXIT_INTERNAL);
            assert!(
                end.reports[0]
                    .notes
                    .iter()
                    .any(|note| note.contains("cannot start output thread"))
            );
        }
    }

    fn poisoned() -> OutputTarget {
        let out = Arc::new(Mutex::new(Vec::new()));
        assert!(
            std::panic::catch_unwind(|| {
                let _guard = out.lock().unwrap();
                panic!("external capture failed");
            })
            .is_err()
        );
        // 別の失敗を模擬するための panic の記録を、本体の panic 境界へ持ち越さない。
        drop(crate::runtime::panic::take_report());
        OutputTarget::Capture(out)
    }
    // 関門: writer の失敗と panic の分類を、run_program と同じ実行・最後の転送の経路で確かめる。
    // 出力先だけを置き換える。RunEnv の OutputTarget にテスト専用の種類を加えない。
    // 短い出力を非端末のバッファに残し、write の中で初めて印を立てるので、転送前に印を
    // 読む退行と、転送の失敗の報告を失う退行、既に止まった理由を中断で置き換える退行を
    // 捕まえる。既存の中断のテストは最初から印を立てるので、転送前後の順序は確かめない
    // （設計書 02-09「Interrupt requests」「Program execution flow」）。
    #[test]
    fn writer_failure_and_panic_finish_with_the_required_reports() {
        use std::sync::atomic::{AtomicBool, Ordering};

        #[derive(Debug)]
        struct Flag(Arc<AtomicBool>);
        impl InterruptSource for Flag {
            fn requested(&self) -> bool {
                self.0.load(Ordering::Relaxed)
            }
            fn shared_flag(&self) -> Option<Arc<AtomicBool>> {
                Some(Arc::clone(&self.0))
            }
            fn flag(&self) -> Option<&AtomicBool> {
                Some(&self.0)
            }
        }
        struct FaultyWriter {
            panic: bool,
            interrupt: Option<Arc<AtomicBool>>,
        }
        impl std::io::Write for FaultyWriter {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                if let Some(flag) = &self.interrupt {
                    flag.store(true, Ordering::Relaxed);
                }
                assert!(!self.panic, "writer test panic");
                Err(std::io::ErrorKind::BrokenPipe.into())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        for (kind, body) in [
            (EndKind::Returned, "return ()"),
            (EndKind::MainError, "return Result.Error(\"bad\")"),
            (EndKind::Stopped, "bind _ <- 1 div 0\n return ()"),
            (EndKind::Exited(7), "Process.exit(7)"),
            (
                EndKind::Exited(1),
                "bind missing: Option[Unit] <- Option.None\n try missing or die(\"context\")",
            ),
        ] {
            let ty = if kind == EndKind::MainError {
                "Result[Unit,String]"
            } else {
                "Unit"
            };
            let uses = if matches!(kind, EndKind::Exited(_)) {
                "Console.Write, Process.Exit"
            } else {
                "Console.Write"
            };
            let program = compiled(&format!(
                "import Benitoite.Unofficial.IO.Console\nimport Benitoite.Unofficial.IO.Process\nfunction main() -> {ty} uses {uses}\n Console.write(\"last\")\n {body}\nend function\n"
            ));
            for mode in [ExecMode::Direct, ExecMode::Request] {
                for (panic, interrupt) in
                    [(false, false), (true, false), (false, true), (true, true)]
                {
                    let env = environment();
                    let flag = Arc::new(AtomicBool::new(false));
                    let wakeup = super::super::io::event::wakeup_with_poll().unwrap();
                    let outputs = (
                        super::super::io::output::OutputPort::start(
                            Stream::Stdout,
                            Box::new(FaultyWriter {
                                panic,
                                interrupt: interrupt.then(|| Arc::clone(&flag)),
                            }),
                            false,
                            wakeup.clone(),
                        ),
                        super::super::io::output::OutputPort::start(
                            Stream::Stderr,
                            Box::new(std::io::sink()),
                            false,
                            wakeup.clone(),
                        ),
                    );
                    let rt = super::super::io::services::IoRuntime::new(
                        env.input,
                        mode,
                        outputs,
                        Box::new(std::io::Cursor::new(Vec::<u8>::new())),
                        RuntimeParts::real(wakeup.clone()),
                        Box::new(Flag(Arc::clone(&flag))),
                        wakeup,
                    );
                    let end = run_vm(&program, env.vm, env.heap, rt);
                    assert_eq!(flag.load(Ordering::Relaxed), interrupt);
                    let interrupted = interrupt
                        && matches!(kind, EndKind::Returned | EndKind::MainError)
                        && !panic;
                    assert_eq!(
                        end.exit_code,
                        if panic {
                            EXIT_INTERNAL
                        } else if interrupted {
                            EXIT_INTERRUPTED
                        } else if let EndKind::Exited(code) = kind {
                            code
                        } else {
                            EXIT_FAILURE
                        }
                    );
                    if kind == EndKind::Exited(1) && !panic {
                        let failure = end.die_failure.as_ref().unwrap();
                        assert_eq!(failure.cause, "expected a value, got Option.None");
                        assert_eq!(failure.message.as_deref(), Some("context"));
                        let source = program.sources.get(failure.at.file).unwrap();
                        assert_eq!(
                            source
                                .text()
                                .get(failure.at.start.0 as usize..failure.at.end.0 as usize)
                                .unwrap(),
                            b"try missing or die(\"context\")"
                        );
                    } else {
                        assert_eq!(end.die_failure, None);
                    }
                    assert_eq!(
                        end.main_error.as_deref(),
                        if kind == EndKind::MainError && !panic && !interrupted {
                            Some("bad")
                        } else {
                            None
                        }
                    );
                    assert_eq!(end.reports.len(), 1);
                    if panic {
                        assert_eq!(end.end, EndKind::Internal);
                        assert!(
                            end.reports[0]
                                .notes
                                .iter()
                                .any(|n| n.contains("output writer"))
                        );
                    } else {
                        assert_eq!(
                            end.end,
                            if interrupted {
                                EndKind::Interrupted
                            } else {
                                kind.clone()
                            }
                        );
                        assert_eq!(
                            end.reports[0].code,
                            Some(if kind == EndKind::Stopped {
                                crate::diag::DiagCode::R0101
                            } else {
                                crate::diag::DiagCode::R0201
                            })
                        );
                        if kind == EndKind::Stopped {
                            assert!(
                                end.reports[0]
                                    .notes
                                    .iter()
                                    .any(|n| n.contains("standard output"))
                            );
                        }
                    }
                }
            }
        }
    }
    // 関門: 別々の不具合は発生順に残し、VM が写した同じ説明だけを置き換える。
    #[test]
    fn internal_panic_reports_preserve_distinct_faults_and_replace_copies() {
        use super::super::panic::PanicReport;
        use report::FaultThread;
        let panic = |message: &str| PanicReport {
            message: message.into(),
            location: None,
            backtrace: None,
        };
        let vm = panic("vm panic");
        let worker = panic("worker panic");
        let writer = panic("writer panic");
        let vm_report = report::internal_diagnostic("run", &vm.message, Some(&vm), FaultThread::Vm);
        let worker_report =
            report::internal_diagnostic("run", &worker.message, Some(&worker), FaultThread::Worker);
        let writer_report =
            report::internal_diagnostic("run", &writer.message, Some(&writer), FaultThread::Writer);
        for (first, expected_worker, expected_writer) in [
            (
                internal_end("worker panic"),
                vec![worker_report.clone()],
                vec![worker_report.clone(), writer_report.clone()],
            ),
            (
                RunEnd {
                    reports: vec![vm_report.clone()],
                    ..internal_end_fields()
                },
                vec![worker_report.clone(), vm_report.clone()],
                vec![
                    worker_report.clone(),
                    vm_report.clone(),
                    writer_report.clone(),
                ],
            ),
        ] {
            let mut end = plain(first);
            record_internal_panic(&mut end, &worker, FaultThread::Worker);
            assert_eq!(end.run.reports, expected_worker);
            record_internal_panic(&mut end, &writer, FaultThread::Writer);
            assert_eq!(end.run.reports, expected_writer);
        }
        let writer_copy =
            report::internal_diagnostic("run", &writer.message, None, FaultThread::Vm);
        for (reports, expected) in [
            (vec![writer_copy.clone()], vec![writer_report.clone()]),
            (
                vec![worker_report.clone(), writer_copy.clone()],
                vec![worker_report.clone(), writer_report.clone()],
            ),
            (
                vec![worker_report.clone(), writer_copy, vm_report.clone()],
                vec![worker_report, writer_report, vm_report],
            ),
        ] {
            let mut end = plain(RunEnd {
                reports,
                ..internal_end_fields()
            });
            record_internal_panic(&mut end, &writer, FaultThread::Writer);
            assert_eq!(end.run.reports, expected);
        }
    }

    #[test]
    fn development_panic_returns_only_after_accepted_output_is_transferred() {
        let program = compiled(
            "import Benitoite.Unofficial.IO.Console\nfunction main() -> Unit uses Console.Write\n Console.write(\"before panic\")\nend function\n",
        );
        for mode in [ExecMode::Direct, ExecMode::Request] {
            let mut env = environment();
            let OutputTarget::Capture(bytes) = &env.stdout else {
                panic!("capture missing")
            };
            let bytes = Arc::clone(bytes);
            env.dev_panic_after_first_write = true;
            env.mode = mode;
            let end = run_program(&program, env);
            assert_eq!(end.end, EndKind::Internal);
            assert!(end.die_failure.is_none());
            assert_eq!(end.exit_code, EXIT_INTERNAL);
            assert_eq!(end.reports.len(), 1);
            assert_eq!(bytes.lock().unwrap().as_slice(), b"before panic");
        }
    }
    #[test]
    fn final_output_failure_preserves_the_reason_for_ending_and_reports_once() {
        for (body, end_kind, code, report_code, note) in [
            (
                "()",
                EndKind::Returned,
                EXIT_FAILURE,
                crate::diag::DiagCode::R0201,
                false,
            ),
            (
                "return Result.Error(\"bad\")",
                EndKind::MainError,
                EXIT_FAILURE,
                crate::diag::DiagCode::R0201,
                false,
            ),
            (
                "bind _ <- 1 div 0",
                EndKind::Stopped,
                EXIT_FAILURE,
                crate::diag::DiagCode::R0101,
                true,
            ),
        ] {
            let result_type = if end_kind == EndKind::MainError {
                "Result[Unit, String]"
            } else {
                "Unit"
            };
            let source = format!(
                "import Benitoite.Unofficial.IO.Console\nfunction main() -> {result_type} uses Console.Write\n Console.writeLine(\"first\")\n Console.writeLine(\"second\")\n {body}\nend function\n"
            );
            let program = compiled(&source);
            let mut env = environment();
            env.stdout = poisoned();
            let end = run_program(&program, env);
            assert_eq!(end.end, end_kind);
            assert_eq!(end.exit_code, code);
            assert_eq!(end.reports.len(), 1);
            assert_eq!(end.reports[0].code, Some(report_code));
            if note {
                assert!(
                    end.reports[0]
                        .notes
                        .iter()
                        .any(|n| n.contains("standard output"))
                );
            }
            if end_kind == EndKind::MainError {
                assert_eq!(end.main_error.as_deref(), Some("bad"));
            }
        }
    }
    #[test]
    fn start_main_failure_invalid_targets_and_panic_are_internal() {
        let source = "import Benitoite.Unofficial.IO.Console\nfunction main() -> Unit uses Console.Write\n Console.writeLine(\"before panic\")\nend function\n";
        let mut program = compiled(source);
        let mut env = environment();
        env.stdout = poisoned();
        env.dev_panic_after_first_write = true;
        let end = run_program(&program, env);
        assert_eq!(end.end, EndKind::Internal);
        assert_eq!(end.exit_code, EXIT_INTERNAL);
        assert_eq!(end.reports.len(), 1);
        assert_eq!(end.reports[0].kind, crate::diag::ReportKind::Internal);
        let mut env = environment();
        env.stdout = OutputTarget::Stdout;
        assert_eq!(run_program(&program, env).end, EndKind::Returned);
        program.main = None;
        let end = run_program(&program, environment());
        assert_eq!(end.end, EndKind::Internal);
        assert_eq!(end.exit_code, EXIT_INTERNAL);
        assert_eq!(end.reports[0].kind, crate::diag::ReportKind::Internal);
    }
}

use crate::bytecode::program::{MainKind, ProtoIdx};
use crate::runtime::ReleaseFailure;
use crate::runtime::assert::{AssertTable, CheckFailure};

/// テストの関数一つの実行の指定（02-11「Test execution」）。
#[derive(Clone, Debug)]
pub struct TestTarget {
    /// テストの関数の原型（`CompiledProgram::top_fns` から引く。設計書 02-07「Compiled program」）
    pub proto: ProtoIdx,
    /// 戻り値の型（`Unit` か `Result[Unit, String]`）
    pub kind: MainKind,
    /// ファイル一つの検査の結果から作った表。そのファイルのテストで共有する
    pub assert: Arc<AssertTable>,
}

/// テストの関数一つの実行の結果。
#[derive(Debug)]
pub struct TestEnd {
    /// 終わり方と報告（設計書 02-11「Test execution」）
    pub run: RunEnd,
    /// `run.end` が `EndKind::CheckFailed` のときの確認の失敗の記録
    pub check_failure: Option<CheckFailure>,
    /// `run.end` が `EndKind::CheckFailed` のときの、止める途中の解放の失敗
    pub release_failures: Vec<ReleaseFailure>,
}

/// テストの関数を、引数なしで最初のタスクとして実行する（設計書 02-11「Test execution」）。
/// VM の実行を `runtime::panic::catch` で囲み、捕らえた panic は処理系の不具合（終了状態 3）にする。
pub fn run_test(program: &CompiledProgram, target: TestTarget, env: RunEnv) -> TestEnd {
    run_entry(program, env, &Entry::Test(target), Default::default())
}

pub(crate) fn run_program_with_externals(
    program: &CompiledProgram,
    env: RunEnv,
    externals: crate::external::stats::ExecutionOptions,
) -> RunEnd {
    run_entry(program, env, &Entry::Main, externals).run
}
pub(crate) fn run_test_with_externals(
    program: &CompiledProgram,
    target: TestTarget,
    env: RunEnv,
    externals: crate::external::stats::ExecutionOptions,
) -> TestEnd {
    run_entry(program, env, &Entry::Test(target), externals)
}
