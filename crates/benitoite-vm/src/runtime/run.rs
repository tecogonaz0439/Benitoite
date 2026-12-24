//! プログラムの実行の流れ（設計書 02-09「Program execution flow」「Interrupt requests」「Panic boundary」、
//! 02-11「Single CLI execution」「Execution inputs and results」、06-01「Exit status」）。
//! 報告を標準エラー出力に書くのは呼び出し側（CLI、テストの実行器、ゴールデンテストの実行器）である。

use std::sync::{Arc, Mutex};

use crate::runtime::heap::{HeapConfig, HeapStats};
use crate::runtime::io::services::{InterruptSource, RunInput};
use crate::runtime::sched::parts::{HttpProxy, RuntimeParts};
use crate::vm::{ExecMode, VmConfig, builtin_call::BuiltinTable, external_host::ExternalHost};
use benitoite_core::diag::Diagnostic;
use benitoite_core::diag::internal::{FaultThread, internal_diagnostic};
use benitoite_core::types::scope::expr::PathEnv;
use benitoite_core::types::scope::{Path as ScopePath, PathKind, PathPattern};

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
pub struct RunBases {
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
    /// `--http-proxy` で指定したプロキシ。実行ごとの部品を作るときに `RuntimeParts` へ渡す
    /// （設計書 03-09「Client」、06-01「Options」）。
    pub http_proxy: Option<HttpProxy>,
    /// IO の命令の実行の方式（06-01「Development settings」の `BENITOITE_DEV_IO_MODE`）
    pub mode: ExecMode,
    pub vm: VmConfig,
    pub heap: HeapConfig,
    /// この実行の組み込み関数の実行本体。
    pub builtins: BuiltinTable,
    /// この実行で外部関数を呼ぶ部品。呼び出すまでホストの準備を要しない。
    /// `None` で外部の呼び出しに達すると、処理系の不具合として停止する。
    pub externals: Option<Box<dyn ExternalHost>>,
    /// 開発用: 最初の書き込みを出力のバッファに加えた直後に Rust の panic を起こす（`BENITOITE_DEV_PANIC=run`）。
    /// 出力のバッファを書き出してから処理系の不具合を報告する順序を、CLI の別プロセスのテストで確かめるためにある。
    /// デバッグのビルドの CLI だけが真にする
    pub dev_panic_after_first_write: bool,
    /// 測るときだけ `Some`（設計書 02-11「Single CLI execution」、02-09「Profiler measurements」）。
    /// 起動する側が使い方の確かめを全て通した設定を渡す。`None` なら、プロファイラの状態を作らない。
    pub profiler: Option<crate::vm::profile::ProfilerConfig>,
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
    /// 測った実行だけ `Some`。コンパイル済みのプログラムを参照しない中間の形（設計書 02-09「Profiler measurements」）
    pub profile: Option<Box<crate::vm::profile::RunProfile>>,
}

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use benitoite_core::bytecode::program::CompiledProgram;
use benitoite_core::modules::{EntryForm, EntrySpec};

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
                    benitoite_core::diag::DiagBuilder::new(benitoite_core::diag::DiagCode::R0301)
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

#[doc(hidden)]
pub fn unregistered_input_error(error: RunInputError) -> std::io::Error {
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
pub fn resolve_run_bases(
    working_directory: PathBuf,
    registrations: &PathRegistrations,
) -> Result<RunBases, RunInputError> {
    resolve_run_bases_with_home(working_directory, registrations, std::env::var_os("HOME"))
}

#[doc(hidden)]
pub fn resolve_run_bases_with_home(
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
pub fn run_input_at(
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

#[doc(hidden)]
pub mod text {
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
mod sampler;

/// 02-09「Program execution flow」の手順 2〜5。実行ごとの状態を作り、`main` を最初のタスクとして実行し、
/// 出力の最後の転送を標準出力、標準エラー出力の順に行ってから、終わり方・終了状態・報告を返す。
/// VM の実行を `diag::panic::catch` で囲み、捕らえた panic は処理系の不具合（終了状態 3）にする。
pub fn run_program(program: &CompiledProgram, env: RunEnv) -> RunEnd {
    run_entry(program, env, &Entry::Main).run
}

// 最初のタスクにする関数（`main` かテストの関数）。
#[doc(hidden)]
pub enum Entry {
    Main,
    Test(TestTarget),
}

// `run_program` と `run_test` に共通の手順 2〜5（設計書 02-09「Program execution flow」、02-11「Test execution」）。
fn run_entry(program: &CompiledProgram, env: RunEnv, entry: &Entry) -> TestEnd {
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
    let mut parts = env
        .parts
        .unwrap_or_else(|| RuntimeParts::real(wakeup.clone()));
    if parts.http_proxy.is_none() {
        parts.http_proxy = env.http_proxy;
    }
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
    run_vm_entry(
        program,
        env.vm,
        env.heap,
        rt,
        entry,
        env.builtins,
        env.externals,
    )
}
/// VM と外部の資源を作る前に契約の入力を検査する
/// （設計書 02-09「Fixing path bases and preparing execution」）。
pub fn check_run_bases(
    program: &CompiledProgram,
    test: Option<&TestTarget>,
    env: &PathEnv,
) -> Result<(), Box<RunEnd>> {
    use benitoite_core::types::scope::expr::{MissingBase, PathBase};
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
            benitoite_core::diag::DiagBuilder::new(benitoite_core::diag::DiagCode::R0302)
                .arg("base", name)
                .build(),
        ],
        ..internal_end_fields()
    }))
}

// 書き込みを始める前に準備の失敗を報告する（設計書 02-09「Program execution flow」）。
#[doc(hidden)]
pub fn output_start_failure(
    outputs: &(super::io::output::OutputPort, super::io::output::OutputPort),
) -> Option<RunEnd> {
    outputs
        .0
        .start_error()
        .or_else(|| outputs.1.start_error())
        .map(|error| internal_end(&format!("cannot start output thread: {error}")))
}

#[doc(hidden)]
pub fn plain(run: RunEnd) -> TestEnd {
    TestEnd {
        run,
        check_failure: None,
        release_failures: Vec::new(),
    }
}
// 出力先を所有する IO 実行器で実行し、報告より先に最後の転送を終える（設計書 02-09）。
#[cfg(any(test, feature = "test-hooks"))]
#[doc(hidden)]
pub fn run_vm_with_builtins(
    program: &CompiledProgram,
    config: VmConfig,
    heap: HeapConfig,
    rt: super::io::services::IoRuntime,
    builtins: BuiltinTable,
) -> RunEnd {
    run_vm_entry(program, config, heap, rt, &Entry::Main, builtins, None).run
}
#[doc(hidden)]
pub fn run_vm_entry(
    program: &CompiledProgram,
    config: VmConfig,
    heap: HeapConfig,
    mut rt: super::io::services::IoRuntime,
    entry: &Entry,
    builtins: BuiltinTable,
    externals: Option<Box<dyn ExternalHost>>,
) -> TestEnd {
    let mut vm = crate::vm::Vm::new(program, config, heap, builtins, externals);
    // `time` の形だけ、VM の実行を始める前に読み口を差し替えて標本のスレッドを起動する
    // （設計書 02-09「Profiler measurements」）。
    let mut sampler = None;
    if let Some(profiler) = vm.state.profiler.as_deref_mut()
        && profiler.config.sampling == crate::vm::profile::SamplingMode::Time
    {
        match sampler::Sampler::start(&mut rt.interrupt, profiler.config.time_interval_us) {
            Ok((started, time)) => {
                profiler.time = Some(time);
                sampler = Some(started);
            }
            Err(error) => {
                return plain(internal_end(&format!(
                    "cannot start profiler sampler thread: {error}"
                )));
            }
        }
    }
    let execution = std::time::Instant::now();
    let caught = benitoite_core::diag::panic::catch(|| {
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
    });
    // VM の実行の関数が最後の結果を返した。停止の手順の間の刻みを手順の始めの列に付けてから、標本のスレッドを
    // 止める。後に残る刻みは捨てる（設計書 02-08「Profiler sampling」）。
    let wall = execution.elapsed();
    if let Some(profiler) = vm.state.profiler.as_deref_mut() {
        profiler.finish_shutdown();
        profiler.finish_waits(&mut vm.state.scheduler);
    }
    if let Some(sampler) = sampler.as_mut() {
        sampler.stop();
    }
    let resource_exhausted = matches!(
        &caught,
        Ok(VmStep::Stopped(crate::vm::StopEnd {
            reason: StopReason::Error(info),
            ..
        })) if matches!(info.stop, Stop::Resource(_))
    );
    let mut end = match caught {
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
                    profile: None,
                },
                check_failure: Some(failure),
                release_failures,
            },
            None => plain(internal_end("check failure record missing")),
        },
        Ok(step) => plain(step_end(program, step)),
        Err(panic) => plain(RunEnd {
            reports: vec![internal_diagnostic(
                "run",
                &panic.message,
                Some(&panic),
                FaultThread::Vm,
            )],
            ..internal_end_fields()
        }),
    };
    if let Some(panic) = rt.worker_bug.take() {
        record_internal_panic(&mut end, &panic, FaultThread::Worker);
    }
    // panic の場合も標準出力、標準エラー出力の順に最後の転送を終える（設計書 02-09）。
    for port in [&mut rt.stdout, &mut rt.stderr] {
        if let Err(failure) = port.finish() {
            match failure {
                super::io::output::WriteFailure::Io(reason) => {
                    flush_failure(&mut end.run, port.stream, &reason)
                }
                super::io::output::WriteFailure::Panicked(panic) => {
                    record_internal_panic(&mut end, &panic, FaultThread::Writer);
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
    // 名前と行への写しは、コンパイル済みのプログラムがある間に一度だけ行う（設計書 02-09「Profiler measurements」）。
    if let Some(profiler) = vm.state.profiler.as_deref() {
        match profiler.resolve(program) {
            Ok(samples) => {
                end.run.profile = Some(Box::new(crate::vm::profile::RunProfile {
                    config: profiler.config,
                    samples,
                    wall_nanos: u64::try_from(wall.as_nanos()).unwrap_or(u64::MAX),
                    gc_nanos: end.run.heap.pause_total_nanos,
                    collections: end.run.heap.collections,
                    allocated_bytes: end.run.heap.allocated_bytes,
                    resource_exhausted,
                }));
            }
            Err(message) => {
                if end.run.end != EndKind::Internal {
                    end = plain(internal_end(&message));
                }
            }
        }
    }
    end
}

use crate::runtime::report;
use crate::runtime::{Stop, Stream};
use crate::vm::{MainOutcome, StopReason, VmStep};

// VM が写した同じ panic だけをまとめ、別の不具合の記録を残す
// （設計書 02-10「Reporting internal errors and implementation limits」）。
#[doc(hidden)]
pub fn record_internal_panic(
    end: &mut TestEnd,
    panic: &benitoite_core::diag::panic::PanicReport,
    thread: benitoite_core::diag::internal::FaultThread,
) {
    let diagnostic = internal_diagnostic("run", &panic.message, Some(panic), thread);
    let copied = internal_diagnostic("run", &panic.message, None, FaultThread::Vm);
    if end.run.end != EndKind::Internal {
        *end = plain(RunEnd {
            reports: vec![diagnostic],
            ..internal_end_fields()
        });
    } else if let Some(report) = end.run.reports.iter_mut().find(|r| **r == copied) {
        *report = diagnostic;
    } else if thread == FaultThread::Worker {
        // 作業用のスレッドの不具合は VM の panic より前に記録される。
        end.run.reports.insert(0, diagnostic);
    } else {
        end.run.reports.push(diagnostic);
    }
}

#[doc(hidden)]
pub fn internal_end_fields() -> RunEnd {
    RunEnd {
        exit_code: EXIT_INTERNAL,
        end: EndKind::Internal,
        main_error: None,
        die_failure: None,
        reports: Vec::new(),
        heap: HeapStats::default(),
        profile: None,
    }
}
#[doc(hidden)]
pub fn internal_end(message: &str) -> RunEnd {
    RunEnd {
        reports: vec![internal_diagnostic("run", message, None, FaultThread::Vm)],
        ..internal_end_fields()
    }
}
#[doc(hidden)]
pub fn step_end(program: &CompiledProgram, step: VmStep) -> RunEnd {
    let mut end = RunEnd {
        exit_code: EXIT_OK,
        end: EndKind::Returned,
        main_error: None,
        die_failure: None,
        reports: Vec::new(),
        heap: HeapStats::default(),
        profile: None,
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
pub(crate) fn flush_failure(end: &mut RunEnd, stream: Stream, reason: &str) {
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

use crate::runtime::ReleaseFailure;
use crate::runtime::assert::{AssertTable, CheckFailure};
use benitoite_core::bytecode::program::{MainKind, ProtoIdx};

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
/// VM の実行を `diag::panic::catch` で囲み、捕らえた panic は処理系の不具合（終了状態 3）にする。
pub fn run_test(program: &CompiledProgram, target: TestTarget, env: RunEnv) -> TestEnd {
    run_entry(program, env, &Entry::Test(target))
}
