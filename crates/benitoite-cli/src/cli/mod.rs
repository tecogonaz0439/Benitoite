//! CLI（設計書 06-01）。サブコマンドは `run`・`check`・`test`・`fmt`・`skill`・`package`。
//! `test`・`fmt`・`skill`・`package` と `--licenses` は `tools` で処理する。

mod build_info;
mod check_report;
mod content_hash;
mod effect_limit;
mod inspection;
mod preflight;
pub mod profile;
pub mod profiler;
mod registration;
pub use effect_limit::EffectLimit;
mod file_read;
pub mod filesystem;
mod http_proxy;
pub mod tools;
mod wasm;
pub use wasm::WasmOptions;

use std::ffi::{OsStr, OsString};
use std::num::NonZeroU64;
use std::path::PathBuf;

use benitoite_core::base::limits::DEFAULT_MAX_CALL_STACK;
use benitoite_core::modules::settings::{ExecutionLimits, parse_stack_size, parse_steps};
use benitoite_vm::runtime::heap::HeapConfig;
use benitoite_vm::runtime::io::services::InterruptSource;
use benitoite_vm::runtime::run::{OutputTarget, PathRegistrations, StdinSource};
use benitoite_vm::runtime::sched::parts::{HttpProxy, RuntimeParts};
use benitoite_vm::vm::ExecMode;
use registration::RegistrationOption;

/// 診断の形式（`--diagnostics`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DiagFormat {
    Text,
    Json,
}

/// 非実行の検査報告の形式（06-01「Non-executing inspection report for main」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReportFormat {
    Json,
}

/// 実行前の確認の形式（`--preflight`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreflightFormat {
    Text,
    Json,
}

/// `run` と `check` の選択肢（06-01「Options」）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Options {
    pub diagnostics: DiagFormat,
    /// 明示した `--proof-steps` の検証済みの値。
    pub proof_steps: Option<NonZeroU64>,
    /// 実行時の起点に対する、字句を検証済みの登録。
    pub path_registrations: PathRegistrations,
    /// 指定したときだけ実行前の確認を標準エラー出力に書く。
    pub preflight: Option<PreflightFormat>,
    /// `--max-call-stack` の値（バイト）
    pub max_call_stack: u64,
    /// `--max-call-stack` に書いた値の字面。指定が無ければ `None`（既定値）。検査報告が
    /// 上限の値と出どころを示す（設計書 06-01「Non-executing inspection report for main」）。
    pub max_call_stack_text: Option<String>,
    /// `--deny-warnings`
    pub deny_warnings: bool,
    /// `check --report=json`
    pub report: Option<ReportFormat>,
    /// `run --allow-effects` の許す集合。
    pub allow_effects: Option<EffectLimit>,
    /// `check`・`test --check`・`run`・実行する `test` の `--root=<dir>`。
    /// 一つのファイルを、この根の下のプロジェクトの入口として読む（06-01「Specifying directories (first release)」）。
    pub root: Option<PathBuf>,
    /// `run` と実行する `test` の `--http-proxy=<URL>`。HTTP のクライアントの接続を
    /// このプロキシに必ず通す（06-01「Options」、03-09「Client」）。
    pub http_proxy: Option<HttpProxy>,
    /// `run` と `check` の `--profiler-` のオプション。組み合わせまで確かめた指定で、
    /// `--profiler-output` が無ければ `None`（06-01「Profiler options」）。
    pub profiler: Option<profiler::Profiler>,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            diagnostics: DiagFormat::Text,
            proof_steps: None,
            path_registrations: PathRegistrations::default(),
            preflight: None,
            max_call_stack: DEFAULT_MAX_CALL_STACK,
            max_call_stack_text: None,
            deny_warnings: false,
            report: None,
            allow_effects: None,
            root: None,
            http_proxy: None,
            profiler: None,
        }
    }
}

/// `tools` で処理するサブコマンド。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToolCommand {
    Test,
    Fmt,
    Skill,
    Package,
    Ide,
}

/// 解釈したコマンドライン。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Command {
    /// `run`、`run` を省いた実行、シェバンによる実行
    Run {
        options: Options,
        script: PathBuf,
        args: Vec<OsString>,
        wasm: WasmOptions,
    },
    Check {
        options: Options,
        script: PathBuf,
    },
    /// `test`・`fmt`・`skill`・`package`。名前の前のオプションと名前の後の引数を、解釈せずに渡す（`tools::run_tool` が解釈する）
    Tool {
        tool: ToolCommand,
        args: Vec<OsString>,
    },
    Help,
    Version,
    /// ビルド情報と提供済みの形式を単一の JSON で問い合わせる。
    VersionJson,
    Licenses,
}

/// 予約したサブコマンドの名前（06-01「Reserved subcommand names (first release)」）。
pub const RESERVED_COMMANDS: &[&str] = &["server", "mcp", "sign", "verify", "repl", "lsp"];

/// 開発用の panic の指定（`BENITOITE_DEV_PANIC`。デバッグのビルドでだけ読む）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DevPanic {
    None,
    /// 型検査の後、脱糖の前に panic を起こす
    Check,
    /// 最初の書き込みを出力のバッファに加えた直後に panic を起こす（`RunEnv::dev_panic_after_first_write`）
    Run,
    /// `skill`・`test`・`fmt` の本体の先頭で、ファイルに触れる前に panic を起こす
    Tool,
    /// panic は起こさず、`check --report=json` の報告の組み立てを毎回、処理系の内部の誤りで失敗させる
    /// （検査の後の組み立てと、その後の代わりの報告の組み立ての両方。`check_report::value`）
    CheckReport,
}

/// CLI の一回の実行の環境。`main` はプロセスの標準入出力で作り、ゴールデンテストの実行器は
/// メモリに捕らえる出力先で作る。
#[derive(Debug)]
pub struct CliEnv {
    /// `--help`・`--version`・`--licenses`・check の検査報告の出力と、スクリプトの標準出力
    pub stdout: OutputTarget,
    /// 診断と報告と、スクリプトの標準エラー出力
    pub stderr: OutputTarget,
    pub stdin: StdinSource,
    /// 基準のディレクトリ（`main` は処理系を起動したときの作業ディレクトリ）
    pub working_directory: PathBuf,
    /// 文章の形式に色を付けるか（標準エラー出力が端末で、`NO_COLOR` がないとき。02-10「Text format」）
    pub color: bool,
    /// `BENITOITE_DEV_IO_MODE`（06-01「Development settings」）
    pub mode: ExecMode,
    /// 中断の要求の読み口。`None` なら、`run` の実行の前に `runtime::run::process_interrupt` で作る
    pub interrupt: Option<Box<dyn InterruptSource>>,
    /// テストで差し替える部品（07-03「Ordered scheduler and virtual time (first release)」）。`main` は `None`
    pub parts: Option<RuntimeParts>,
    pub heap: HeapConfig,
    pub dev_panic: DevPanic,
    /// `run` の終わりに確保の統計を標準エラー出力に一行で書く（機能 `alloc-stats` のビルドの `BENITOITE_DEV_ALLOC_STATS=1`）
    pub dev_alloc_stats: bool,
    /// 検査の JSON に問い合わせの内訳を含める（06-01「Development settings」）。
    pub dev_proof_attempts: bool,
}

/// 使い方の誤りの文と、`--help`・`--version` の文（02-10「Message language」に従い英語で書き、ここにまとめる）。
pub mod text {
    pub const USAGE: &str = "\
Usage:
  benitoite [options] <script> [script arguments...]
  benitoite run   [options] <script> [script arguments...]
  benitoite check [options] <script>
  benitoite test  [options] <path>...
  benitoite fmt   [options] <path>...
  benitoite skill install|uninstall [--user | --project] [--agent <name>]...
  benitoite skill list [--format=text|json]
  benitoite skill show [--format=text|json] <logical-name>
  benitoite package add [options] <alias> --path <directory> [<root or entry>]
  benitoite package update [options] [<alias>] [<root or entry>]
  benitoite package move [options] <entry>
  benitoite ide <operation> [options] [arguments...]
  benitoite --help
  benitoite --version
  benitoite --version=json
  benitoite --licenses

<script> can be a file or a directory containing `main.bnt`.
A file runs on its own, even when `run` is omitted or a shebang starts it.
It ignores `package.bnt` and cannot use package dependencies.
To use a project's dependencies and settings, specify its directory, for example `benitoite run .`.

`benitoite ide` answers questions about the code of a directory without running it;
`benitoite ide --help` lists its operations.

Options:
  --diagnostics=text|json   format of diagnostics and error reports (default: text)
  --proof-steps=N           (run, check, test) step limit per refinement proof query (default: 100000)
  --max-call-stack=<size>   limit for nested calls, such as 512MiB or 2GiB (default: 1GiB)
  --wasm-memory=<size>      (run, test) linear memory limit, 1MiB-4GiB (default: 64MiB)
  --wasm-fuel=<count>       (run, test) fuel per external call (default: 10000000000)
  --wasm-transfer=<size>    (run, test) transfer budget, 1MiB-4GiB (default: 256MiB)
  --wasm-stats              (run, test) write aggregate WASM statistics as JSON to stderr
  --deny-warnings           treat warnings as errors
  --report=json             (check, test --check) write a single JSON inspection report to stdout
  --root=<dir>              (check, test, run) treat a file as an entry of the project rooted at <dir>
  --http-proxy=<URL>        (run, executing test) send HTTP client connections through this HTTP proxy
  --allow-effects=<names>   (run, test) allowed atomic effects, comma-separated; empty means none
  --work=<path>             (run, executing test) register an existing directory for {work}
  --tmp=<path>              (run, executing test) register an existing directory for {tmp}
  --secrets=<pattern>       (run, executing test) register one exact path or tree for {secrets}; repeatable, empty means none
  --preflight=text|json     (run, executing test) write a pre-execution summary to stderr, then run
  --doc                     (test) include documentation examples
  --check                   (test) type-check without running tests; (fmt) report files that would change
  --profiler-output=<path>  (run, executing test, check) write a profile to <path>
  --profiler-sampling=time|calls  (run, executing test) sample stacks by time or by calls (default: time)
  --profiler-format=json|folded   (run, executing test; json only for check) profile format (default: json)
  --profiler-time-interval=<n><unit>  (run, executing test) time sampling interval, 100us-1s (default: 1ms)
  --profiler-calls-interval=<count>   (run, executing test) mean calls between samples (default: 10000)
  --profiler-alloc-interval=<size>    (run, executing test) mean bytes between allocation samples (default: 512KiB)
  --profiler-max-frames=<count>       (run, executing test) call frames read per stack, 8-4096 (default: 256)
";
    /// `--version` の出力。`{version}` は処理系の版、`{unicode}` は文字の分類と変換が従う Unicode の版
    /// （Rust の `char::UNICODE_VERSION`。03-06「Character」）
    pub const VERSION: &str = "benitoite {version}\nUnicode {unicode}\n";
    /// 使い方の誤りの 1 行目。`{detail}` を置き換える
    pub const USAGE_ERROR: &str = "error: {detail}";
    pub const SEE_HELP: &str = "run `benitoite --help` for usage";
    pub const MISSING_COMMAND: &str = "missing subcommand or script path";
    pub const RESERVED_COMMAND: &str =
        "`{name}` is reserved for a later version; to run a file with this name, write `./{name}`";
    pub const UNKNOWN_OPTION: &str = "unknown option `{name}`";
    pub const MISSING_OPTION_VALUE: &str = "missing value for `{name}`";
    pub const INVALID_EFFECT_NAME: &str =
        "invalid effect name `{name}` in `--allow-effects`; use atomic names from `expanded`";
    pub const DUPLICATE_EFFECT_NAME: &str = "duplicate effect name `{name}` in `--allow-effects`";
    pub const EMPTY_EFFECT_NAME: &str = "empty effect name in `--allow-effects`";
    pub const OPTION_TAKES_NO_VALUE: &str = "`{name}` does not take a value";
    pub const WASM_SIZE_RANGE: &str = "expected a size in 1MiB-4GiB";
    pub const WASM_FUEL_RANGE: &str = "expected an integer in 1-18446744073709551615";
    pub const BAD_VALUE: &str = "invalid value `{value}` for `{name}`";
    /// `--http-proxy` の値の誤り。値を写さず、オプションの名前だけを示す
    /// （設計書 07-01「What each mechanism guarantees」）。
    pub const INVALID_HTTP_PROXY: &str = "invalid value for `--http-proxy`";
    pub const REGISTRATION_REQUIRES_EQUALS: &str = "use `{name}=PATH` to register a path";
    pub const INVALID_REGISTRATION_PATH: &str = "invalid path for `{name}`";
    pub const UNRESOLVED_REGISTRATION_PATH: &str = "cannot resolve path for `{name}`: {reason}";
    pub const INVALID_DIRECTORY_REGISTRATION: &str =
        "option `{name}` requires an exact directory path, not a tree pattern";
    pub const MIXED_SECRETS_REGISTRATION: &str =
        "an empty `--secrets=` cannot be combined with secret paths";
    pub const DUPLICATE_OPTION: &str = "option `{name}` may only be specified once";
    pub const OPTION_NOT_FOR_COMMAND: &str = "option `{name}` is not accepted by `{command}`";
    pub const MISSING_SCRIPT: &str = "missing script path";
    pub const EXTRA_ARGUMENT: &str = "unexpected argument `{value}`";
    pub const REPORT_TEXT_DIAGNOSTICS: &str =
        "`--report=json` cannot be combined with `--diagnostics=text`";
    pub const NO_MAIN_FILE: &str = "directory `{dir}` has no `main.bnt`";
    pub const ROOT_NOT_DIRECTORY: &str = "`--root` requires an existing directory, not `{value}`";
    pub const ROOT_WITH_DIRECTORY: &str = "`--root` cannot be combined with directory `{path}`";
    pub const ENTRY_OUTSIDE_ROOT: &str = "`{path}` is not under the root directory `{root}`";
    pub const ENTRY_IN_PACKAGE: &str =
        "`{path}` is inside the package `{package}`; use that package's directory as `--root`";
    pub const CONFIG_ENTRY_WITH_ROOT: &str =
        "`{path}` is a settings file and cannot be the entry point with `--root`";
    pub(super) const PREFLIGHT_HEADING: &str = "Run preflight\n";
    pub(super) const PREFLIGHT_SCHEMA: &str = "Schema version";
    pub(super) const PREFLIGHT_KIND: &str = "Report kind";
    pub(super) const PREFLIGHT_EXECUTED: &str = "Executed";
    pub(super) const PREFLIGHT_REQUESTED: &str = "Requested path";
    pub(super) const PREFLIGHT_ENTRY: &str = "Entry";
    pub(super) const PREFLIGHT_ROOT: &str = "Root";
    pub(super) const PREFLIGHT_TARGET_KIND: &str = "Target kind";
    pub(super) const PREFLIGHT_TARGET: &str = "Target";
    pub(super) const PREFLIGHT_DECLARED: &str = "Declared effects";
    pub(super) const PREFLIGHT_ALLOWED: &str = "Allowed effects";
    pub(super) const PREFLIGHT_CONTRACTS: &str = "Declared contracts";
    pub(super) const PREFLIGHT_LIMITS: &str = "Execution limits";
    pub(super) const PREFLIGHT_PROOF_STEPS: &str = "Proof steps";
    pub(super) const PREFLIGHT_PATH_BASES: &str = "Fixed path bases";
    /// プロファイラのオプションに `--profiler-output` が要る。`{name}` はオプション
    pub const PROFILER_REQUIRES_OUTPUT: &str = "option `{name}` requires `--profiler-output`";
    /// 間隔のオプションが標本の形に合わない。`{name}` はオプション、`{mode}` は要る形
    pub const PROFILER_NEEDS_MODE: &str = "option `{name}` requires `--profiler-sampling={mode}`";
    /// 時間の間隔に単位が無い（設計書 06-01「Profiler options」の文のとおり）
    pub const PROFILER_TIME_UNIT: &str =
        "--profiler-time-interval needs a unit: us, ms or s (for example 250us)";
    pub const PROFILER_TIME_RANGE: &str = "expected an integer with us, ms or s in 100us-1s";
    pub const PROFILER_CALLS_RANGE: &str = "expected an integer in 1-4294967295";
    pub const PROFILER_ALLOC_RANGE: &str =
        "expected a byte count or an integer with KiB, MiB or GiB in 1-1GiB";
    pub const PROFILER_FRAMES_RANGE: &str = "expected an integer in 8-4096";
    /// 検査のプロファイルは JSON だけ
    pub const PROFILER_FOLDED_FOR_CHECK: &str =
        "`--profiler-format=folded` is not accepted by `check`";
    /// プロファイルのファイルを開けない。`{path}` は書いたままのパス、`{reason}` は OS の理由
    pub const PROFILE_OPEN_FAILED: &str = "cannot open the profile file `{path}`: {reason}";
    /// プロファイルを書けない（実行の後）。終了状態は変えない。`{path}` は書いたままのパス、`{reason}` は OS の理由
    pub const PROFILE_WRITE_FAILED: &str = "cannot write the profile file `{path}`: {reason}";
    /// `BENITOITE_DEV_ALLOC_STATS` の行
    pub const ALLOC_STATS: &str = "alloc-stats: allocations={allocations} allocated_bytes={allocated_bytes} peak_heap_bytes={peak_heap_bytes} collections={collections}";
}

use std::process::ExitCode;

/// `benitoite` の後のコマンドライン引数を解釈する（本章「コマンドライン」）。
/// 使い方の誤りは、`text` の型板から作った 1 行の説明（`USAGE_ERROR` の `{detail}` の部分）を返す。
pub fn parse_args(args: Vec<OsString>) -> Result<Command, String> {
    parse_invocation(args).map_err(|error| error.detail)
}

// 診断の kind と区別し、入口で確定した報告の形式だけを保持する。
#[derive(Debug)]
enum ReportKind {
    Check,
}

#[derive(Debug)]
struct CliParseError {
    detail: String,
    report: Option<ReportKind>,
    script: Option<PathBuf>,
}

impl From<String> for CliParseError {
    fn from(detail: String) -> Self {
        Self {
            detail,
            report: None,
            script: None,
        }
    }
}

// サブコマンドの選択と誤りの後の走査でも、値をオプションと取り違えないために使う。
// 分離した値を受理するのは allow-effects だけである（設計書 06-01「Options」）。
fn takes_option_value(name: &str) -> bool {
    matches!(
        name,
        "--diagnostics"
            | "--max-call-stack"
            | "--report"
            | "--root"
            | "--http-proxy"
            | "--allow-effects"
            | "--preflight"
            | "--proof-steps"
            | "--wasm-memory"
            | "--wasm-fuel"
            | "--wasm-transfer"
    ) || RegistrationOption::from_name(name).is_some()
        || profiler::is_option(name)
}

/// 値の書き忘れがあっても、秘密の登録は別のオプションの値として受理しない
/// （設計書 07-01「What each mechanism guarantees」）。
pub(super) fn is_separate_option_value(arg: &OsStr) -> bool {
    !arg.as_encoded_bytes().starts_with(b"--secrets")
}

fn parse_invocation(args: Vec<OsString>) -> Result<Command, CliParseError> {
    if let Some(first) = args.first().and_then(|a| a.to_str()) {
        match first {
            "--help" => return Ok(Command::Help),
            "--version" => return Ok(Command::Version),
            "--version=json" => {
                if let Some(extra) = args.get(1) {
                    return Err(text::EXTRA_ARGUMENT
                        .replace("{value}", usage_argument(&extra.to_string_lossy()))
                        .into());
                }
                return Ok(Command::VersionJson);
            }
            value if value.starts_with("--version=") => {
                return Err(text::BAD_VALUE
                    .replace("{name}", "--version")
                    .replace("{value}", value.strip_prefix("--version=").unwrap_or(""))
                    .into());
            }
            "--licenses" => return Ok(Command::Licenses),
            _ => {}
        }
    }
    let mut command_index = None;
    let mut command_args = args.iter().enumerate();
    while let Some((index, arg)) = command_args.next() {
        let value = arg.to_string_lossy();
        if !value.starts_with('-') {
            command_index = Some(index);
            break;
        }
        if takes_option_value(&value) {
            let _value = command_args.next();
        }
    }
    if let Some(index) = command_index {
        let name = args.get(index).and_then(|a| a.to_str()).unwrap_or("");
        let tool = match name {
            "test" => Some(ToolCommand::Test),
            "fmt" => Some(ToolCommand::Fmt),
            "skill" => Some(ToolCommand::Skill),
            "package" => Some(ToolCommand::Package),
            "ide" => Some(ToolCommand::Ide),
            _ => None,
        };
        if let Some(tool) = tool {
            return Ok(Command::Tool {
                tool,
                args: args
                    .into_iter()
                    .enumerate()
                    .filter_map(|(i, a)| (i != index).then_some(a))
                    .collect(),
            });
        }
        if RESERVED_COMMANDS.contains(&name) {
            return Err(text::RESERVED_COMMAND.replace("{name}", name).into());
        }
    }
    let explicit =
        command_index.and_then(|i| args.get(i).and_then(|a| a.to_str()).map(|name| (i, name)));
    let (skip, checking) = match explicit {
        Some((index, "run")) => (Some(index), false),
        Some((index, "check")) => (Some(index), true),
        _ => (None, false),
    };
    let mut options = Options::default();
    let mut wasm = WasmOptions::default();
    let mut seen = std::collections::BTreeSet::new();
    let mut script = None;
    let mut script_args = Vec::new();
    let mut detail = None;
    let mut report = None;
    let mut profiling = profiler::ProfilerArgs::default();
    let mut remaining = args.into_iter().enumerate();
    while let Some((index, arg)) = remaining.next() {
        if Some(index) == skip {
            continue;
        }
        if script.is_some() {
            if checking {
                detail.get_or_insert_with(|| {
                    text::EXTRA_ARGUMENT.replace("{value}", usage_argument(&arg.to_string_lossy()))
                });
            } else {
                script_args.push(arg);
            }
        } else if arg.to_string_lossy().starts_with('-') {
            let value = arg.to_string_lossy();
            let (name, setting) = value
                .split_once('=')
                .map_or((&*value, None), |(n, v)| (n, Some(v)));
            let separate_value = (setting.is_none() && takes_option_value(name))
                .then(|| remaining.next())
                .flatten();
            // 重複や先行する誤りがあっても、有効な指定の存在を記録する。
            // スクリプト引数と分離値はここへ来ない（設計書 06-01「Options」）。
            if checking && name == "--report" && setting == Some("json") {
                report = Some(ReportKind::Check);
            }
            let parsed = (|| {
                if let Some(registration) = RegistrationOption::from_name(name) {
                    if checking {
                        return Err(text::OPTION_NOT_FOR_COMMAND
                            .replace("{name}", name)
                            .replace("{command}", "check"));
                    }
                    return registration.parse(&arg, &mut options.path_registrations);
                }
                if name == "--report" && !checking {
                    return Err(text::OPTION_NOT_FOR_COMMAND
                        .replace("{name}", name)
                        .replace("{command}", "run"));
                }
                if (matches!(name, "--allow-effects" | "--preflight" | "--http-proxy")
                    || profiler::rejected_by_check(name))
                    && checking
                {
                    return Err(text::OPTION_NOT_FOR_COMMAND
                        .replace("{name}", name)
                        .replace("{command}", "check"));
                }
                if !matches!(
                    name,
                    "--diagnostics"
                        | "--max-call-stack"
                        | "--deny-warnings"
                        | "--allow-effects"
                        | "--preflight"
                        | "--proof-steps"
                        | "--root"
                        | "--http-proxy"
                ) && !(WasmOptions::accepts(name) && !checking || name == "--report" && checking)
                    && !profiler::is_option(name)
                {
                    return Err(text::UNKNOWN_OPTION.replace("{name}", usage_argument(&value)));
                }
                if !seen.insert(name.to_owned()) {
                    return Err(text::DUPLICATE_OPTION.replace("{name}", name));
                }
                if WasmOptions::accepts(name) {
                    return wasm.parse(name, setting);
                }
                if profiler::is_option(name) {
                    return profiling.parse(name, setting);
                }
                if name == "--http-proxy" {
                    let value = setting
                        .ok_or_else(|| text::MISSING_OPTION_VALUE.replace("{name}", name))?;
                    options.http_proxy = Some(
                        http_proxy::parse(value)
                            .map_err(|()| text::INVALID_HTTP_PROXY.to_owned())?,
                    );
                    return Ok(());
                }
                if name == "--allow-effects" {
                    let separate_value = separate_value
                        .as_ref()
                        .filter(|(_, value)| is_separate_option_value(value))
                        .map(|(_, value)| value.to_string_lossy());
                    let value = setting
                        .or(separate_value.as_deref())
                        .ok_or_else(|| text::MISSING_OPTION_VALUE.replace("{name}", name))?;
                    options.allow_effects = Some(effect_limit::parse(value)?);
                    return Ok(());
                }
                let bad_value = |value: &str| {
                    text::BAD_VALUE
                        .replace("{name}", name)
                        .replace("{value}", value)
                };
                match (name, setting) {
                    ("--diagnostics", Some("text")) => options.diagnostics = DiagFormat::Text,
                    ("--diagnostics", Some("json")) => options.diagnostics = DiagFormat::Json,
                    ("--report", Some("json")) => options.report = Some(ReportFormat::Json),
                    ("--root", Some(root)) if !root.is_empty() => {
                        options.root = Some(PathBuf::from(root));
                    }
                    ("--preflight", setting) => {
                        options.preflight = Some(preflight::parse(setting)?);
                    }
                    ("--proof-steps", setting) => {
                        options.proof_steps = Some(parse_proof_steps_option(setting)?);
                    }
                    ("--max-call-stack", Some(size)) => {
                        options.max_call_stack =
                            parse_stack_size(size).map_err(|_| bad_value(size))?.get();
                        options.max_call_stack_text = Some(size.to_owned());
                    }
                    ("--deny-warnings", None) => options.deny_warnings = true,
                    _ => return Err(bad_value(setting.unwrap_or(""))),
                }
                Ok(())
            })();
            if let Err(error) = parsed {
                detail.get_or_insert(error);
            }
        } else {
            script = Some(PathBuf::from(arg));
        }
    }
    if options.report.is_some()
        && seen.contains("--diagnostics")
        && options.diagnostics == DiagFormat::Text
    {
        detail.get_or_insert_with(|| text::REPORT_TEXT_DIAGNOSTICS.into());
    }
    let command = if checking {
        profiler::ProfiledCommand::Check
    } else {
        profiler::ProfiledCommand::Run
    };
    match profiling.finish(command) {
        Ok(profiler) => options.profiler = profiler,
        Err(error) => {
            detail.get_or_insert(error);
        }
    }
    if script.is_none() {
        detail.get_or_insert_with(|| {
            if skip.is_some() || !seen.is_empty() {
                text::MISSING_SCRIPT.to_owned()
            } else {
                text::MISSING_COMMAND.to_owned()
            }
        });
    }
    if let Some(detail) = detail {
        return Err(CliParseError {
            detail,
            report,
            script,
        });
    }
    let script = script.ok_or_else(|| CliParseError::from(text::MISSING_SCRIPT.to_owned()))?;
    Ok(if checking {
        Command::Check { options, script }
    } else {
        Command::Run {
            options,
            script,
            args: script_args,
            wasm,
        }
    })
}

fn parse_proof_steps_option(setting: Option<&str>) -> Result<NonZeroU64, String> {
    // 分離した引数は走査だけで消費し、指定の値としては扱わない
    // （設計書 06-01「Options」）。
    let invalid = |value: &str| {
        text::BAD_VALUE
            .replace("{name}", "--proof-steps")
            .replace("{value}", value)
    };
    let value = setting.ok_or_else(|| invalid(""))?;
    parse_steps(value).map_err(|_| invalid(value))
}

/// `--max-call-stack` の値（`512MiB` など）をバイト数にする。
pub fn parse_size(value: &str) -> Option<u64> {
    // 呼び出し側が従来どおり `None` を使い方の誤りとして扱えるようにする
    // （設計書 06-01「Options」）。
    Some(parse_stack_size(value).ok()?.get())
}

/// 解釈したコマンドを実行し、終了状態を返す（本章「コマンドの実行」）。出力は `env` の出力先に書く。
/// panic hook は設定しない（呼び出し側が設定する）。
pub fn execute(command: Command, env: CliEnv) -> u8 {
    match command {
        Command::Help => write_plain(&env.stdout, text::USAGE),
        Command::Version => {
            let (major, minor, update) = char::UNICODE_VERSION;
            write_plain(
                &env.stdout,
                &text::VERSION
                    .replace("{version}", env!("CARGO_PKG_VERSION"))
                    .replace("{unicode}", &format!("{major}.{minor}.{update}")),
            )
        }
        Command::VersionJson => {
            let (major, minor, update) = char::UNICODE_VERSION;
            let (width_major, width_minor, width_update) =
                benitoite_core::base::display_width::UNICODE_VERSION;
            let value = serde_json::json!({
                "schemaVersion": 1,
                "kind": "version",
                "name": "benitoite",
                "version": env!("CARGO_PKG_VERSION"),
                "unicodeVersion": format!("{major}.{minor}.{update}"),
                "displayWidthUnicodeVersion": format!("{width_major}.{width_minor}.{width_update}"),
                "build": build_info::value(),
                "formats": {
                    "version": [1],
                    "diagnostics": [1],
                    "testResults": [1, 2],
                    "checkReport": [1],
                    "testCheckReport": [1, 2],
                    "effectLimit": [1],
                    "loaderEnvironment": [1],
                    "skillList": [1],
                    "skillDocument": [1],
                    "sourcePaths": [1],
                    "importRoot": [1],
                    "httpProxy": [1],
                    "runProfile": [1],
                    "checkProfile": [1],
                    "ideOutline": [1],
                    "ideDefinition": [1],
                    "ideReferences": [1],
                    "ideHover": [1],
                    "ideDoc": [1],
                    "ideDiagnostics": [1],
                    "ideEffects": [1],
                    "ideObligations": [1],
                    "ideSearchType": [1],
                    "ideRename": [1]
                },
                "loaderEnvironment": {
                    "schemaVersion": 1,
                    "mode": "always",
                    "deniedPrefixes": ["DYLD_", "LD_"],
                    "nameComparison": "asciiCaseInsensitive",
                    "inherited": "unchanged",
                    "errorKind": "InvalidInput"
                }
            });
            write_plain(&env.stdout, &format!("{value}\n"))
        }
        Command::Licenses => tools::print_licenses(&env),
        Command::Tool { tool, args } => tools::run_tool(tool, args, env),
        Command::Run {
            options,
            script,
            args,
            wasm,
        } => {
            let mut statistics = wasm.statistics();
            let stderr = env.stderr.clone();
            let code = execute_script(options, script, Some(args), env, &wasm, &mut statistics);
            statistics.report(&wasm, &stderr);
            code
        }
        Command::Check { options, script } => {
            if options.report.is_some() {
                check_report::run_check(options, script, env)
            } else {
                execute_script(
                    options,
                    script,
                    None,
                    env,
                    &WasmOptions::default(),
                    &mut Default::default(),
                )
            }
        }
    }
}

/// CLI の入口。panic hook を設定し（`diag::panic::install_hook`）、コマンドラインを解釈し、
/// 環境変数（`BENITOITE_DEV_IO_MODE`、`BENITOITE_DEV_PROOF_ATTEMPTS`、デバッグのビルドの
/// `BENITOITE_DEV_PANIC`、機能 `alloc-stats` のビルドの `BENITOITE_DEV_ALLOC_STATS`、`NO_COLOR`）を読み、
/// プロセスの標準入出力の `CliEnv` を作って `execute` を呼ぶ。
/// 使い方の誤りは、認識済みの check の報告に収めるか、`USAGE_ERROR` と `SEE_HELP` の
/// 2 行を標準エラー出力に書き、終了状態 2 で終える。
pub fn main() -> ExitCode {
    main_with(invoke)
}

pub(crate) fn main_with(dispatch: impl FnOnce(Vec<OsString>, CliEnv) -> u8) -> ExitCode {
    benitoite_core::diag::panic::install_hook();
    let mut env = CliEnv {
        stdout: OutputTarget::Stdout,
        stderr: OutputTarget::Stderr,
        stdin: StdinSource::Process,
        working_directory: PathBuf::new(),
        color: false,
        mode: ExecMode::Direct,
        interrupt: None,
        parts: None,
        heap: HeapConfig::default(),
        dev_panic: DevPanic::None,
        dev_alloc_stats: false,
        dev_proof_attempts: false,
    };
    env.color = env.stderr.is_terminal() && std::env::var_os("NO_COLOR").is_none();
    env.working_directory = match std::env::current_dir() {
        Ok(path) => path,
        Err(error) => {
            return ExitCode::from(write_internal(
                &env,
                DiagFormat::Text,
                &SourceTable::new(),
                "run",
                &error.to_string(),
                None,
                FaultThread::Stage,
            ));
        }
    };
    if let Err(detail) = read_development_environment(&mut env) {
        return ExitCode::from(usage_error(&env, &detail));
    }
    ExitCode::from(dispatch(std::env::args_os().skip(1).collect(), env))
}

use benitoite_core::base::{SourceKind, SourceTable};
use benitoite_core::bytecode::program::CompiledProgram;
use benitoite_core::diag::internal::{FaultThread, internal_diagnostic};
use benitoite_core::diag::panic as panic_boundary;
use benitoite_core::diag::render::{self, TextOptions, Verb};
use benitoite_core::diag::{Diagnostic, ReportKind as DiagnosticKind};
use benitoite_core::modules::EntrySpec;
use benitoite_core::pipeline::{self, CheckOptions, CheckResult, CompileError};
use benitoite_vm::runtime::run;
use benitoite_vm::runtime::run::{EXIT_CHECK, EXIT_FAILURE, EXIT_INTERNAL, EXIT_OK};

pub(crate) fn invoke(args: Vec<OsString>, env: CliEnv) -> u8 {
    match parse_invocation(args) {
        Ok(command) => execute(command, env),
        Err(error) => match error.report {
            Some(ReportKind::Check) => {
                check_report::usage_error(&env, error.script.as_deref(), &error.detail)
            }
            None => usage_error(&env, &error.detail),
        },
    }
}
pub(crate) fn write_plain(target: &OutputTarget, message: &str) -> u8 {
    if target.write_bytes(message.as_bytes()).is_ok() {
        EXIT_OK
    } else {
        EXIT_FAILURE
    }
}
// 使用法の誤りに引数を差し込むとき、秘密の指定と、利用者の情報を含みうるプロキシの URL は
// オプション名だけを示す（設計書 07-01「What each mechanism guarantees」、06-01「Options」）。
fn usage_argument(value: &str) -> &str {
    match value.split_once('=') {
        Some((name, _))
            if name == "--http-proxy"
                || matches!(
                    RegistrationOption::from_name(name),
                    Some(RegistrationOption::Secrets)
                ) =>
        {
            name
        }
        _ => value,
    }
}

pub(crate) fn usage_error(env: &CliEnv, detail: &str) -> u8 {
    let message = format!(
        "{}\n{}\n",
        text::USAGE_ERROR.replace("{detail}", detail),
        text::SEE_HELP
    );
    let _result = env.stderr.write_bytes(message.as_bytes());
    EXIT_CHECK
}
fn write_report(env: &CliEnv, format: DiagFormat, sources: &SourceTable, diagnostic: &Diagnostic) {
    write_report_to(&env.stderr, env.color, format, sources, diagnostic);
}
fn write_report_to(
    stderr: &OutputTarget,
    color: bool,
    format: DiagFormat,
    sources: &SourceTable,
    diagnostic: &Diagnostic,
) {
    let message = match format {
        DiagFormat::Text => render::render_one_text(diagnostic, sources, TextOptions { color }),
        DiagFormat::Json => format!("{}\n", render::render_json_line(diagnostic, sources)),
    };
    let _result = stderr.write_bytes(message.as_bytes());
}
fn write_tool_panic(
    stderr: &OutputTarget,
    color: bool,
    format: DiagFormat,
    stage: &str,
    panic: &panic_boundary::PanicReport,
) -> u8 {
    write_report_to(
        stderr,
        color,
        format,
        &SourceTable::new(),
        &internal_diagnostic(stage, &panic.message, Some(panic), FaultThread::Main),
    );
    EXIT_INTERNAL
}
pub(crate) fn write_internal(
    env: &CliEnv,
    format: DiagFormat,
    sources: &SourceTable,
    stage: &str,
    message: &str,
    panic: Option<&panic_boundary::PanicReport>,
    thread: FaultThread,
) -> u8 {
    write_report(
        env,
        format,
        sources,
        &internal_diagnostic(stage, message, panic, thread),
    );
    EXIT_INTERNAL
}
pub(crate) fn prelude_error(result: &CheckResult) -> Option<&Diagnostic> {
    result.diagnostics.iter().find(|diag| {
        diag.is_error()
            && diag.primary.as_ref().is_some_and(|label| {
                result
                    .sources
                    .get(label.span.file)
                    .is_some_and(|s| s.kind() == SourceKind::Prelude)
            })
    })
}
pub(crate) fn report_check(
    result: &CheckResult,
    env: &CliEnv,
    format: DiagFormat,
    verb: Verb,
    name: &str,
) -> Option<u8> {
    if let Some(diag) = prelude_error(result) {
        let message = render::render_one_text(diag, &result.sources, TextOptions { color: false });
        return Some(write_internal(
            env,
            format,
            &result.sources,
            "check",
            &message,
            None,
            FaultThread::Stage,
        ));
    }
    if let Some(diag) = result
        .diagnostics
        .iter()
        .find(|diag| diag.kind == DiagnosticKind::Internal)
    {
        write_report(env, format, &result.sources, diag);
        return Some(EXIT_INTERNAL);
    }
    match format {
        DiagFormat::Text => {
            let text = render::render_check_text(
                &result.diagnostics,
                &result.sources,
                verb,
                name,
                TextOptions { color: env.color },
            );
            let _result = env.stderr.write_bytes(text.as_bytes());
        }
        DiagFormat::Json => {
            for diag in &result.diagnostics {
                write_report(env, format, &result.sources, diag);
            }
        }
    }
    (result.error_count() > 0).then_some(EXIT_CHECK)
}

// CliEnv の IO 部品は Send とは限らないため、段からは所有する結果だけを返す
// （設計書 02-01「Checking and execution paths」「Function calls and the language implementation stack」）。
struct PreparedScript {
    checked: CheckResult,
    proof_step_aliases: pipeline::proof_steps::ProofStepAliases,
    compilation: Option<Result<Result<CompiledProgram, CompileError>, panic_boundary::PanicReport>>,
    verb: Verb,
    inspection: Option<Result<serde_json::Value, benitoite_core::ir::InternalError>>,
    preflight_contract:
        Option<Result<check_report::RenderedContract, benitoite_core::ir::InternalError>>,
    /// `--profiler-output` のときの、検査の段と本体ごとの時間と歩数（設計書 02-05「Check profiling」）
    check_profile: Option<pipeline::check_profile::CheckProfile>,
    /// `--profiler-output` のときの、脱糖とコード生成の段の時間（段の名前、ナノ秒）
    compile_stages: Vec<(&'static str, u64)>,
}

fn prepare_script(
    entry: &EntrySpec,
    options: &Options,
    running: bool,
    observation: Option<&check_report::CheckObservation>,
    dev_panic: DevPanic,
    proof_attempts: bool,
    wasm: &WasmOptions,
) -> Result<PreparedScript, Box<Diagnostic>> {
    let stack_text = options.max_call_stack_text.as_deref();
    let limits = wasm
        .overrides(
            options.proof_steps,
            stack_text.map(|_| options.max_call_stack),
            stack_text,
        )
        .map_err(|message| {
            Box::new(internal_diagnostic(
                "check",
                message,
                None,
                FaultThread::Main,
            ))
        })?;
    // 測るときだけ時計を検査に渡す（設計書 02-05「Check profiling」）。
    let clock = options
        .profiler
        .is_some()
        .then(profile::MonotonicClock::default);
    let request = pipeline::CheckRequest {
        external_checker: Some(&benitoite_wasmhost::external::WasmChecker),
        options: CheckOptions {
            require_main: true,
            deny_warnings: options.deny_warnings,
        },
        limits: &limits,
        proof_attempts,
        capture_config: false,
        clock: clock
            .as_ref()
            .map(|clock| clock as &dyn pipeline::check_profile::CheckClock),
        ide: false,
        skip_external_check: false,
    };
    // 検査の状態と IR の破棄も段のスレッドで行い、深い構造の drop によるスタック超過を防ぐ
    // （設計書 02-01「Function calls and the language implementation stack」）。
    let prepared = panic_boundary::catch(|| {
        pipeline::with_stage_stack(|stack| {
            panic_boundary::catch(|| {
                let fs = &crate::cli::filesystem::RealFs;
                let (mut checked, details) =
                    pipeline::stage::check_reachable(stack, entry, fs, request);

                if dev_panic == DevPanic::Check && checked.program.is_some() {
                    development_check_panic();
                }
                let verb = if running { Verb::Run } else { Verb::Check };
                let sources = Arc::clone(&checked.sources);
                let inspection = observation
                    .zip(checked.program.as_ref())
                    .map(|(observe, program)| check_report::main_value(program, &sources, observe));
                let mut preflight_contract = None;
                if running
                    && checked.error_count() == 0
                    && prelude_error(&checked).is_none()
                    && (options.allow_effects.is_some() || options.preflight.is_some())
                    && let Some(program) = checked.program.as_ref()
                {
                    let contract = inspection::main_contract(program);
                    match contract {
                        Ok(contract) => {
                            if let Some(allowed) = &options.allow_effects
                                && let Some(diagnostic) = effect_limit::check(&contract, allowed)
                            {
                                checked.diagnostics.push(diagnostic);
                            } else if options.preflight.is_some() {
                                preflight_contract = Some(check_report::render_contract(
                                    &contract, program, &sources,
                                ));
                            }
                        }
                        Err(error) => checked.diagnostics.push(internal_diagnostic(
                            error.stage,
                            &error.message,
                            None,
                            FaultThread::Stage,
                        )),
                    }
                }
                let mut compilation = None;
                let mut compile_stages = Vec::new();
                if running
                    && checked.error_count() == 0
                    && checked.program.is_some()
                    && prelude_error(&checked).is_none()
                {
                    // 測るときは、脱糖とコード生成の段の時間も測る（06-01「Run profile」の `stages`）。
                    let now = || {
                        clock
                            .as_ref()
                            .map(pipeline::check_profile::CheckClock::now_nanos)
                    };
                    let mut stage = |name: &'static str, started: Option<u64>| {
                        if let (Some(started), Some(now)) = (started, now()) {
                            compile_stages.push((name, now.saturating_sub(started)));
                        }
                    };
                    compilation = Some(panic_boundary::catch(|| match checked.program.as_ref() {
                        Some(program) => {
                            let started = now();
                            let core = pipeline::stage::desugar(stack, program)
                                .map_err(CompileError::Internal);
                            stage("desugar", started);
                            core.and_then(|core| {
                                let started = now();
                                let compiled = pipeline::stage::compile(
                                    stack,
                                    &core,
                                    Arc::clone(&sources),
                                    &program.types.narrowed,
                                );
                                stage("codegen", started);
                                compiled
                            })
                        }
                        None => Err(CompileError::Internal(benitoite_core::ir::InternalError {
                            stage: "desugar",
                            message: "checked program missing".into(),
                        })),
                    }));
                }
                // 深い AST を呼び出し側へ返さず、診断とソースだけを残す。
                let result = CheckResult {
                    sources,
                    entry: checked.entry,
                    diagnostics: checked.diagnostics,
                    interval_analysis: checked.interval_analysis,
                    proof_steps: checked.proof_steps,
                    limits: checked.limits,
                    typecheck_started: checked.typecheck_started,
                    program: None,
                    ide: None,
                };
                PreparedScript {
                    checked: result,
                    proof_step_aliases: details.proof_step_aliases,
                    compilation,
                    verb,
                    inspection,
                    preflight_contract,
                    check_profile: details.check_profile,
                    compile_stages,
                }
            })
        })
    });
    match prepared {
        Ok(Ok(Ok(prepared))) => Ok(prepared),
        Ok(Ok(Err(panic))) => Err(Box::new(internal_diagnostic(
            "check",
            &panic.message,
            Some(&panic),
            FaultThread::Stage,
        ))),
        Ok(Err(error)) => Err(Box::new(internal_diagnostic(
            "check",
            &error.to_string(),
            None,
            FaultThread::Stage,
        ))),
        Err(panic) => Err(Box::new(internal_diagnostic(
            "check",
            &panic.message,
            Some(&panic),
            FaultThread::Main,
        ))),
    }
}

fn execute_script(
    options: Options,
    script: PathBuf,
    args: Option<Vec<OsString>>,
    mut env: CliEnv,
    wasm: &WasmOptions,
    statistics: &mut wasm::WasmStatistics,
) -> u8 {
    let entry = match options.root.as_deref() {
        Some(root) => crate::cli::filesystem::entry_spec_with_root(&script, root),
        None => crate::cli::filesystem::entry_spec(&script),
    };
    let entry = match entry {
        Ok(entry) => entry,
        Err(error) => return usage_error(&env, &error.detail()),
    };
    let running = args.is_some();
    if running && env.interrupt.is_none() {
        match run::process_interrupt() {
            Ok(interrupt) => env.interrupt = Some(interrupt),
            Err(error) => {
                return write_internal(
                    &env,
                    options.diagnostics,
                    &SourceTable::new(),
                    "run",
                    &error.to_string(),
                    None,
                    FaultThread::Stage,
                );
            }
        }
    }
    // 起動側の登録の誤りは test と同じくソースの検査前に報告する。
    // 入口の root は検査後に加える（設計書 02-09「Fixing path bases and preparing execution」）。
    let run_inputs = if let Some(args) = args {
        match run::resolve_run_bases(env.working_directory.clone(), &options.path_registrations) {
            Ok(bases) => Some((args, bases)),
            Err(run::RunInputError::Registration(error)) => {
                return registration::report_resolution_error(&env, error);
            }
            Err(run::RunInputError::Input(error)) => {
                return write_internal(
                    &env,
                    options.diagnostics,
                    &SourceTable::new(),
                    "run",
                    &error.to_string(),
                    None,
                    FaultThread::Stage,
                );
            }
        }
    } else {
        None
    };
    // 入口の特定と登録の解決を含む使い方の確かめが全て通った後、読み込みの前に開く。
    // 中身は実行（又は検査）の終わりに書く（設計書 06-01「Profiler options」）。
    let profile_file = match options
        .profiler
        .as_ref()
        .map(|profiler| profiler::open(profiler, &env.working_directory))
        .transpose()
    {
        Ok(file) => file,
        Err(detail) => return usage_error(&env, &detail),
    };
    // 実行の後に、どの終わり方でも一度だけプロファイルを書く（設計書 06-01「Profiler options」）。
    // 本体の途中の戻りもここに戻るよう、本体を一つの関数の値にまとめる。
    let mut record = profile::Record::default();
    let exit_code = (|| -> u8 {
        let PreparedScript {
            checked,
            proof_step_aliases,
            compilation: compiled,
            verb,
            inspection: _,
            preflight_contract,
            check_profile,
            compile_stages,
        } = match prepare_script(&entry, &options, running, None, env.dev_panic, false, wasm) {
            Ok(prepared) => prepared,
            Err(diagnostic) => {
                write_report(&env, options.diagnostics, &SourceTable::new(), &diagnostic);
                return EXIT_INTERNAL;
            }
        };
        record.sources = profile::sources_value(&checked.sources, "t0");
        record.stages = profile::check_stages(check_profile.as_ref());
        profile::add_stages(&mut record.stages, &compile_stages);
        record.check = Some((check_profile, checked.proof_steps.counting));
        record.check_sources = Some(Arc::clone(&checked.sources));
        if let Some(code) = report_check(
            &checked,
            &env,
            options.diagnostics,
            verb,
            &entry.display_name,
        ) {
            return code;
        }
        let Some((args, bases)) = run_inputs else {
            return EXIT_OK;
        };
        let program = match compiled {
            Some(Ok(Ok(program))) => program,
            Some(Err(panic)) => {
                return write_internal(
                    &env,
                    options.diagnostics,
                    &checked.sources,
                    "compile",
                    &panic.message,
                    Some(&panic),
                    FaultThread::Stage,
                );
            }
            Some(Ok(Err(CompileError::Limit(diags)))) => {
                match options.diagnostics {
                    DiagFormat::Text => {
                        let text = render::render_check_text(
                            &diags,
                            &checked.sources,
                            verb,
                            &entry.display_name,
                            TextOptions { color: env.color },
                        );
                        let _result = env.stderr.write_bytes(text.as_bytes());
                    }
                    DiagFormat::Json => {
                        for diag in &diags {
                            write_report(&env, options.diagnostics, &checked.sources, diag);
                        }
                    }
                }
                return EXIT_CHECK;
            }
            Some(Ok(Err(CompileError::Internal(error)))) => {
                return write_internal(
                    &env,
                    options.diagnostics,
                    &checked.sources,
                    error.stage,
                    &error.message,
                    None,
                    FaultThread::Stage,
                );
            }
            None => {
                return write_internal(
                    &env,
                    options.diagnostics,
                    &checked.sources,
                    "check",
                    "missing compilation result",
                    None,
                    FaultThread::Stage,
                );
            }
        };
        let arguments = match run::check_args(args) {
            Ok(arguments) => arguments,
            Err(diagnostic) => {
                write_report(&env, options.diagnostics, &checked.sources, &diagnostic);
                return EXIT_FAILURE;
            }
        };
        let input = match run::run_input_at(&entry, arguments, &bases, None) {
            Ok(input) => input,
            Err(error) => {
                let message = match error {
                    run::RunInputError::Input(error) => error.to_string(),
                    run::RunInputError::Registration(_) => {
                        "registration error while selecting an entry".into()
                    }
                };
                return write_internal(
                    &env,
                    options.diagnostics,
                    &checked.sources,
                    "run",
                    &message,
                    None,
                    FaultThread::Stage,
                );
            }
        };
        let interrupt = match env.interrupt.take() {
            Some(interrupt) => interrupt,
            None => {
                return write_internal(
                    &env,
                    options.diagnostics,
                    &checked.sources,
                    "run",
                    "missing interrupt source",
                    None,
                    FaultThread::Stage,
                );
            }
        };
        let Some(limits) = &checked.limits else {
            return write_internal(
                &env,
                options.diagnostics,
                &checked.sources,
                "run",
                "execution limits missing after successful check",
                None,
                FaultThread::Stage,
            );
        };
        // 起点の不足で実行しない対象は、確認にも適用済みの上限にも含めない
        // （設計書 02-09「Fixing path bases and preparing execution」）。
        let preparation = run::check_run_bases(&program, None, &input.path_env);
        if preparation.is_ok()
            && let Some(format) = options.preflight
        {
            let report = (|| {
                let contract =
                    preflight_contract.ok_or_else(|| benitoite_core::ir::InternalError {
                        stage: "run",
                        message: "missing preflight contract after successful check".into(),
                    })??;
                if !checked.typecheck_started {
                    return Err(benitoite_core::ir::InternalError {
                        stage: "run",
                        message: "proof steps missing after successful check".into(),
                    });
                }
                preflight::Preflight {
                    entry: &entry,
                    target: preflight::Target::Main,
                    contract: &contract,
                    allow_effects: options.allow_effects.as_ref(),
                    limits,
                    proof_steps: check_report::checked_proof_steps_value(
                        &checked,
                        &proof_step_aliases,
                    )?,
                    path_env: &input.path_env,
                }
                .render(format)
            })();
            match report {
                Ok(message) => {
                    let exit = write_plain(&env.stderr, &message);
                    if exit != EXIT_OK {
                        return exit;
                    }
                }
                Err(error) => {
                    return write_internal(
                        &env,
                        options.diagnostics,
                        &checked.sources,
                        error.stage,
                        &error.message,
                        None,
                        FaultThread::Stage,
                    );
                }
            }
        }
        let end = match preparation {
            Err(end) => *end,
            Ok(()) => {
                let externals = statistics.execution(limits, None, 0, &entry.display_name);
                // 測らないときは時計を読まない。
                let execution = options.profiler.is_some().then(std::time::Instant::now);
                let end = run::run_program(
                    &program,
                    run::RunEnv {
                        builtins: benitoite_std::builtins::funcs::PARTS,
                        externals: Some(Box::new(benitoite_wasmhost::external::WasmHost::new(
                            externals,
                        ))),
                        input,
                        stdout: env.stdout.clone(),
                        stderr: env.stderr.clone(),
                        stdin: env.stdin.clone(),
                        interrupt,
                        parts: env.parts.take(),
                        http_proxy: options.http_proxy.clone(),
                        mode: env.mode,
                        vm: execution_vm_config(
                            limits,
                            options.profiler.as_ref().map(|p| p.config),
                        ),
                        heap: env.heap,
                        dev_panic_after_first_write: env.dev_panic == DevPanic::Run,
                        profiler: options.profiler.as_ref().map(|profiler| profiler.config),
                    },
                );
                if let Some(execution) = execution {
                    record.stages.push((
                        "execute",
                        u64::try_from(execution.elapsed().as_nanos()).unwrap_or(u64::MAX),
                    ));
                }
                end
            }
        };
        write_run_reports(&env, options.diagnostics, &checked.sources, &end);
        if env.dev_alloc_stats {
            let message = text::ALLOC_STATS
                .replace("{allocations}", &end.heap.allocations.to_string())
                .replace("{allocated_bytes}", &end.heap.allocated_bytes.to_string())
                .replace("{peak_heap_bytes}", &end.heap.peak_heap_bytes.to_string())
                .replace("{collections}", &end.heap.collections.to_string());
            let _result = env.stderr.write_bytes(format!("{message}\n").as_bytes());
        }
        if let Some(measured) = &end.profile {
            record
                .parts
                .push(profile::part(measured, &checked.sources, "t0"));
        }
        record.end = Some(profile::EndKind::of_run(&end));
        end.exit_code
    })();
    // `check` は検査のプロファイルを書く（設計書 06-01「Check profile」）。終わり方は終了状態から決める。
    if !running && let Some(file) = profile_file {
        let sources = record
            .check_sources
            .take()
            .unwrap_or_else(|| Arc::new(SourceTable::new()));
        let (measured, counting) = record.check.take().unwrap_or((None, ""));
        let input = profile::CheckProfileInput {
            end: profile::EndKind::of_check(exit_code),
            exit_status: exit_code,
            sources: &sources,
            counting,
            profile: measured.as_ref(),
        };
        profile::write_check(file, &input, &env.stderr);
    } else if running
        && let Some(file) = profile_file
        && let Some(profiler) = &options.profiler
    {
        let input = profile::RunProfileInput {
            end: record
                .end
                .unwrap_or_else(|| profile::EndKind::before_execution(exit_code)),
            exit_status: exit_code,
            config: profiler.config,
            sources: record.sources,
            stages: record.stages,
            parts: record.parts,
            tests: None,
        };
        profile::write(file, profiler.format, &input, &env.stderr);
    }
    exit_code
}

// 検査で選んだバイト数を再選択せず、VM に渡す（設計書 06-01「Options」）。
fn execution_vm_config(
    limits: &ExecutionLimits,
    profiler: Option<benitoite_vm::vm::profile::ProfilerConfig>,
) -> benitoite_vm::vm::VmConfig {
    benitoite_vm::vm::VmConfig {
        max_call_stack_bytes: limits.max_call_stack.bytes,
        profiler,
        ..benitoite_vm::vm::VmConfig::default()
    }
}

// 最後の転送を終えた RunEnd だけを受け取り、終了理由の後に補足を描画する
// （設計書 06-01「Exit status」）。テストの実行器は捕捉した出力へこの報告を書かない。
fn write_run_reports(env: &CliEnv, format: DiagFormat, sources: &SourceTable, end: &run::RunEnd) {
    if let Some(message) = &end.main_error {
        let _result = env.stderr.write_bytes(format!("{message}\n").as_bytes());
    }
    if end.end == run::EndKind::Exited(run::EXIT_FAILURE)
        && let Some(failure) = &end.die_failure
    {
        write_report(
            env,
            format,
            sources,
            &benitoite_vm::runtime::report::die_diagnostic(failure),
        );
    }
    for diagnostic in &end.reports {
        write_report(env, format, sources, diagnostic);
    }
}

// 処理系の不具合の報告を確認する開発用の panic に限る（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#[allow(clippy::panic)]
fn development_check_panic() {
    panic!("BENITOITE_DEV_PANIC=check");
}

// 処理系の不具合の報告を確認する開発用の panic に限る（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#[allow(clippy::panic)]
fn development_tool_panic() {
    panic!("BENITOITE_DEV_PANIC=tool");
}

fn read_development_environment(env: &mut CliEnv) -> Result<(), String> {
    if let Some(value) = std::env::var_os("BENITOITE_DEV_IO_MODE") {
        env.mode = match value.to_str() {
            Some("direct") => ExecMode::Direct,
            Some("request") => ExecMode::Request,
            _ => return Err(bad_environment("BENITOITE_DEV_IO_MODE", &value)),
        };
    }
    if let Some(value) = std::env::var_os("BENITOITE_DEV_PROOF_ATTEMPTS") {
        if value != "1" {
            return Err(bad_environment("BENITOITE_DEV_PROOF_ATTEMPTS", &value));
        }
        env.dev_proof_attempts = true;
    }
    if cfg!(debug_assertions)
        && let Some(value) = std::env::var_os("BENITOITE_DEV_PANIC")
    {
        env.dev_panic = match value.to_str() {
            Some("check") => DevPanic::Check,
            Some("run") => DevPanic::Run,
            Some("tool") => DevPanic::Tool,
            Some("check-report") => DevPanic::CheckReport,
            _ => return Err(bad_environment("BENITOITE_DEV_PANIC", &value)),
        };
    }
    if cfg!(feature = "alloc-stats")
        && let Some(value) = std::env::var_os("BENITOITE_DEV_ALLOC_STATS")
    {
        if value != "1" {
            return Err(bad_environment("BENITOITE_DEV_ALLOC_STATS", &value));
        }
        env.dev_alloc_stats = true;
    }
    Ok(())
}
fn bad_environment(name: &str, value: &std::ffi::OsStr) -> String {
    text::BAD_VALUE
        .replace("{name}", name)
        .replace("{value}", &value.to_string_lossy())
}
use std::sync::Arc;

#[cfg(test)]
mod tests {
    // 関門: CLI が段をつなぐ時の終了状態・出力・診断を確かめる。各段のテストだけでは
    // 入口の選択や実行を止める判定の退行を捕まえない。内部の段は本物をつなぐ（設計書 07-03）。
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]
    use super::*;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const HELLO: &str = include_str!("../../testdata/modules/f18_hello.bnt");

    // 関門: 構造化した終了結果から、die を補足より先に一度だけ出す。ソースの die の受理は検査しない。
    #[test]
    fn run_reports_put_the_adopted_die_before_supplementary_failures() {
        use benitoite_core::base::{BytePos, Source, SourceKind, Span};
        let mut sources = SourceTable::new();
        let file = sources.add(Source::new(
            "exit.bnt".into(),
            SourceKind::User,
            b"try r or die\n".to_vec(),
        ));
        let die = benitoite_vm::vm::DieFailure {
            cause: "missing".into(),
            message: Some("read input".into()),
            at: Span {
                file,
                start: BytePos(0),
                end: BytePos(12),
            },
        };
        for format in [DiagFormat::Text, DiagFormat::Json] {
            let (env, out, err) = captured();
            let end = run::RunEnd {
                exit_code: 1,
                end: run::EndKind::Exited(1),
                main_error: None,
                die_failure: Some(die.clone()),
                reports: vec![benitoite_vm::runtime::report::write_failed(
                    benitoite_vm::runtime::Stream::Stdout,
                    "broken pipe",
                )],
                heap: Default::default(),
                profile: None,
            };
            write_run_reports(&env, format, &sources, &end);
            let output = String::from_utf8(std::mem::take(&mut *err.lock().unwrap())).unwrap();
            match format {
                DiagFormat::Text => {
                    assert_eq!(output.matches("error: explicit failure exit").count(), 1);
                    assert!(
                        output.find("cause: missing").unwrap()
                            < output.find("runtime error[R0201]").unwrap()
                    );
                }
                DiagFormat::Json => {
                    let lines: Vec<serde_json::Value> = output
                        .lines()
                        .map(|line| serde_json::from_str(line).unwrap())
                        .collect();
                    assert_eq!(lines.len(), 2);
                    assert_eq!(lines[0]["kind"], "die");
                    assert_eq!(lines[1]["kind"], "runtime");
                    assert_eq!(lines[1]["code"], "R0201");
                }
            }
            assert_eq!(end.exit_code, 1);
            assert!(out.lock().unwrap().is_empty());
            for end_kind in [
                run::EndKind::Exited(0),
                run::EndKind::Interrupted,
                run::EndKind::Internal,
            ] {
                let other = run::RunEnd {
                    exit_code: 1,
                    end: end_kind,
                    main_error: None,
                    die_failure: Some(die.clone()),
                    reports: Vec::new(),
                    heap: Default::default(),
                    profile: None,
                };
                write_run_reports(&env, format, &sources, &other);
                assert!(err.lock().unwrap().is_empty());
            }
        }
    }
    struct Directory(PathBuf);
    impl Directory {
        fn new() -> Self {
            // テストのビルドだけの計数器で、処理系の大域の状態ではない。並列のテストが同じ名前のディレクトリを作らないようにする。
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/f18-tests")
                .join(format!(
                    "{}-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed),
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_nanos()
                ));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn write(&self, name: &str, text: &str) -> PathBuf {
            let path = self.0.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, text).unwrap();
            path
        }
    }
    impl Drop for Directory {
        fn drop(&mut self) {
            // 巻き戻しの途中で二度目の panic を起こさない。
            let _removed = std::fs::remove_dir_all(&self.0);
        }
    }
    type Capture = Arc<Mutex<Vec<u8>>>;
    fn captured() -> (CliEnv, Capture, Capture) {
        let out = Arc::new(Mutex::new(Vec::new()));
        let err = Arc::new(Mutex::new(Vec::new()));
        (
            CliEnv {
                stdout: OutputTarget::Capture(Arc::clone(&out)),
                stderr: OutputTarget::Capture(Arc::clone(&err)),
                stdin: StdinSource::Empty,
                working_directory: std::env::current_dir().unwrap(),
                color: false,
                mode: ExecMode::Direct,
                interrupt: Some(Box::new(run::NoInterrupt)),
                parts: None,
                heap: HeapConfig::default(),
                dev_panic: DevPanic::None,
                dev_alloc_stats: false,
                dev_proof_attempts: false,
            },
            out,
            err,
        )
    }
    fn call(args: Vec<OsString>, mode: ExecMode, panic: DevPanic) -> (u8, String, String) {
        let (mut env, out, err) = captured();
        env.mode = mode;
        env.dev_panic = panic;
        let exit = invoke(args, env);
        let out = String::from_utf8(out.lock().unwrap().clone()).unwrap();
        let err = String::from_utf8(err.lock().unwrap().clone()).unwrap();
        (exit, out, err)
    }
    fn strings(args: &[&str]) -> Vec<OsString> {
        args.iter().map(OsString::from).collect()
    }
    fn script_args(verb: &str, path: &std::path::Path, options: &[&str]) -> Vec<OsString> {
        let mut args = strings(&[verb]);
        args.extend(strings(options));
        args.push(path.as_os_str().to_owned());
        args
    }

    // 固定した起点と宣言の字面を混ぜず、確認が済んだ場合だけ実行する
    // （設計書 02-09「Fixing path bases and preparing execution」、06-01「Standard IO」）。
    #[test]
    fn run_preflight_matches_checked_limits_and_fixed_bases() {
        use serde_json::{Value, json};

        let dir = Directory::new();
        let main = dir.write(
            "main.bnt",
            r#"import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.IO.Process
import Benitoite.Unofficial.Scope
function main() -> Unit uses Console.Write, Process.Environment, File.Read["{work}/data/**"], File.Read["{secrets}"]
  bind bases <- Process.pathBases()
  bind _ <- Scope.checkPathInAt(bases: bases, pattern: "data/**", path: "data/input")
  Console.writeLine("ran")
  Console.writeErrorLine("run stderr")
end function
"#,
        );
        dir.write(
            "package.bnt",
            "limits\n  proof-steps \"4321\"\n  max-call-stack \"2MiB\"\n  wasm-memory \"4MiB\"\n  wasm-fuel \"7\"\n  wasm-transfer \"3MiB\"\nend limits\n",
        );
        let root = std::fs::canonicalize(&dir.0).unwrap();
        dir.write("work/data/input", "");
        let work = std::fs::canonicalize(dir.0.join("work")).unwrap();
        let private = root.join("private-preflight-sentinel");
        let secret_option = format!("--secrets={}", private.display());
        let work_option = format!("--work={}", work.display());
        let run = |options: &[&str]| {
            let (mut env, out, err) = captured();
            env.working_directory = root.clone();
            env.dev_alloc_stats = options.contains(&"--wasm-stats");
            let exit = invoke(script_args("run", &dir.0, options), env);
            let out = String::from_utf8(out.lock().unwrap().clone()).unwrap();
            let err = String::from_utf8(err.lock().unwrap().clone()).unwrap();
            (exit, out, err)
        };

        let (code, out, baseline) = run(&[
            "--diagnostics=json",
            &work_option,
            &secret_option,
            "--wasm-memory=5MiB",
        ]);
        assert_eq!((code, out.as_str()), (EXIT_OK, "ran\n"), "{baseline}");
        let warning_line = baseline.strip_suffix("run stderr\n").unwrap();
        let warning: Value = serde_json::from_str(warning_line).unwrap();
        assert_eq!(warning["code"], "W0406");
        assert_eq!(warning["severity"], "warning");

        let (code, out, err) = run(&[
            "--diagnostics=json",
            &work_option,
            &secret_option,
            "--wasm-memory=5MiB",
            "--preflight=json",
            "--allow-effects=Console.Write,File.Read,Process.Environment",
        ]);
        assert_eq!((code, out.as_str()), (EXIT_OK, "ran\n"), "{err}");
        let json_line = err
            .strip_prefix(warning_line)
            .unwrap()
            .strip_suffix("run stderr\n")
            .unwrap();
        assert_eq!(json_line.lines().count(), 1, "{err}");
        let preflight: Value = serde_json::from_str(json_line).unwrap();
        let (code, check, check_err) = call(
            script_args("check", &dir.0, &["--report=json"]),
            ExecMode::Direct,
            DevPanic::None,
        );
        assert_eq!(code, EXIT_OK, "{check_err}");
        let check: Value = serde_json::from_str(&check).unwrap();
        assert_eq!(check["kind"], "checkReport");
        assert_eq!(preflight["schemaVersion"], 1);
        assert_eq!(preflight["kind"], "runPreflight");
        assert_eq!(preflight["executed"], false);
        assert_eq!(preflight["requested"], dir.0.to_str().unwrap());
        assert_eq!(preflight["entry"], main.to_str().unwrap());
        assert_eq!(preflight["root"], root.to_str().unwrap());
        assert_eq!(preflight["targetKind"], "main");
        assert_eq!(preflight.get("target"), Some(&Value::Null));
        assert_eq!(
            preflight["declaredEffects"],
            json!(["Console.Write", "File.Read", "Process.Environment"])
        );
        assert_eq!(
            preflight["allowEffects"],
            json!({
                "source": "commandLine", "names": ["Console.Write", "File.Read", "Process.Environment"]
            })
        );
        assert_eq!(
            preflight["limits"]["wasmMemory"],
            json!({"value":"5MiB","bytes":5242880,"source":"commandLine"})
        );
        for key in ["maxCallStack", "wasmFuel", "wasmTransfer"] {
            assert_eq!(preflight["limits"][key], check["limits"][key], "{key}");
        }
        assert_eq!(preflight["proofSteps"], check["proofSteps"]);
        let bases = &preflight["pathBases"];
        assert_eq!(bases["at"], "run");
        assert_eq!(bases["root"], json!({"source":"projectRoot","path":root}));
        assert_eq!(
            bases["cwd"],
            json!({"source":"workingDirectory","path":root})
        );
        assert_eq!(bases["home"]["source"], "homeEnvironment");
        assert_eq!(bases["work"], json!({"source":"commandLine","path":work}));
        assert_eq!(bases["tmp"], json!({"source":"notRegistered","path":null}));
        assert_eq!(
            bases["secrets"],
            json!({"name":"secrets","source":"commandLine","count":1})
        );
        assert_eq!(preflight["contracts"]["version"], 1);
        assert_eq!(preflight["contracts"]["basis"], "declaredUpperBound");
        let atoms = preflight["contracts"]["atoms"].as_array().unwrap();
        let check_atoms = check["targets"][0]["main"]["contracts"]["atoms"]
            .as_array()
            .unwrap();
        assert_eq!(atoms.len(), check_atoms.len());
        for atom in atoms {
            let checked = check_atoms
                .iter()
                .find(|checked| {
                    checked["name"] == atom["name"] && checked["scope"] == atom["scope"]
                })
                .unwrap();
            for key in ["name", "scope", "written", "origins"] {
                assert_eq!(atom[key], checked[key], "{key}");
            }
            let fixed = match atom["written"].as_str() {
                Some("{work}/data/**") => json!({"at":"run","path":work.join("data")}),
                Some("{secrets}") => json!({"at":"run","name":"secrets","count":1}),
                None => Value::Null,
                other => panic!("{other:?}"),
            };
            assert_eq!(atom.get("fixed"), Some(&fixed));
        }
        assert!(!err.contains("private-preflight-sentinel"), "{err}");

        for (registration, count) in [(&secret_option[..], 1), ("--secrets=", 0)] {
            let (code, out, err) = run(&[
                "--diagnostics=json",
                &work_option,
                registration,
                "--preflight=text",
            ]);
            assert_eq!((code, out.as_str()), (EXIT_OK, "ran\n"), "{err}");
            let text = err
                .strip_prefix(warning_line)
                .unwrap()
                .strip_suffix("run stderr\n")
                .unwrap();
            for needle in [
                "Run preflight",
                "Executed: false",
                "{work}/data/**",
                "entryPackage",
            ] {
                assert!(text.contains(needle), "{needle}: {text}");
            }
            let secrets = text
                .lines()
                .find_map(|line| line.strip_prefix("  secrets: "))
                .unwrap();
            assert_eq!(
                serde_json::from_str::<Value>(secrets).unwrap(),
                json!({"name":"secrets","source":"commandLine","count":count})
            );
            assert!(!text.contains("private-preflight-sentinel"), "{text}");
            assert!(serde_json::from_str::<Value>(text).is_err(), "{text}");
        }

        for (options, exit, diagnostic) in [
            (
                vec![&work_option[..], &secret_option, "--allow-effects="],
                EXIT_CHECK,
                "E0512",
            ),
            (
                vec![&secret_option, "--wasm-stats", "--wasm-fuel=99"],
                EXIT_FAILURE,
                "R0302",
            ),
            (
                vec![&work_option, &secret_option, "--deny-warnings"],
                EXIT_CHECK,
                "W0406",
            ),
        ] {
            let mut args = vec!["--diagnostics=json"];
            args.extend(&options);
            let without_preflight = run(&args);
            args.push("--preflight=json");
            let (code, out, err) = run(&args);
            assert_eq!((code, out.as_str()), (exit, ""), "{err}");
            assert!(
                err.lines().any(|line| {
                    let value: Value = serde_json::from_str(line).unwrap();
                    value["code"] == diagnostic
                        && (diagnostic != "W0406" || value["severity"] == "error")
                }),
                "{diagnostic}: {err}"
            );
            assert_eq!(
                (code, &out, &err),
                (
                    without_preflight.0,
                    &without_preflight.1,
                    &without_preflight.2
                ),
                "{diagnostic}"
            );
            if diagnostic == "R0302" {
                assert!(err.contains("allocations="), "{err}");
                let stats: Value = serde_json::from_str(err.lines().last().unwrap()).unwrap();
                assert_eq!(stats["wasm_stats"], true);
                assert_eq!(stats["calls"], 0);
                assert_eq!(stats["limits"]["memory"], 64 * 1024 * 1024);
                assert_eq!(stats["limits"]["fuel"], 99);
                assert_eq!(stats["overrides"]["fuel"], true);
                assert!(stats.get("targetLimits").is_none(), "{stats}");
            }
        }
    }

    // 実行専用のオプションを、検査の報告やスクリプトの引数と混ぜない
    // （設計書 06-01「Options」「Non-executing inspection report for main」）。
    #[test]
    fn run_preflight_option_scope_and_passthrough() {
        for args in [
            &["run", "--preflight", "json", "script.bnt"][..],
            &["run", "--preflight=", "script.bnt"],
            &["run", "--preflight=xml", "script.bnt"],
            &["run", "--preflight=json", "--preflight=text", "script.bnt"],
        ] {
            let (code, out, err) = call(strings(args), ExecMode::Direct, DevPanic::None);
            assert_eq!((code, out.as_str()), (EXIT_CHECK, ""), "{args:?}: {err}");
            assert_eq!(err.lines().count(), 2, "{args:?}: {err}");
            assert!(err.contains("--preflight"), "{args:?}: {err}");
        }
        let (code, out, err) = call(
            strings(&[
                "--preflight",
                "json",
                "check",
                "--report=json",
                "script.bnt",
            ]),
            ExecMode::Direct,
            DevPanic::None,
        );
        let report: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!((code, err.as_str()), (EXIT_CHECK, ""));
        assert_eq!(report["kind"], "checkReport");
        assert_eq!(report["status"], "usageError");
        assert!(out.contains("is not accepted by `check`"), "{out}");

        let Command::Run { options, args, .. } =
            parse_args(strings(&["run", "script.bnt", "--preflight=json"])).unwrap()
        else {
            panic!("run");
        };
        assert_eq!(options.preflight, None);
        assert_eq!(args, strings(&["--preflight=json"]));
    }

    // 関門: 使い方の誤りは実行前に拒否し、run のパスの後だけはスクリプトへ渡す。
    // spec: 06-01 Options
    #[test]
    fn wasm_options_accept_units_and_reject_invalid_ranges() {
        for (value, expected, fuel) in [
            ("1048576", 1048576, 1),
            ("1MiB", 1048576, u64::MAX),
            ("1024KiB", 1048576, u64::MAX),
            ("64MiB", 67108864, u64::MAX),
            ("4GiB", 4294967296, u64::MAX),
        ] {
            for command in ["run", "test"] {
                let args = strings(&[
                    command,
                    &format!("--wasm-memory={value}"),
                    &format!("--wasm-transfer={value}"),
                    &format!("--wasm-fuel={fuel}"),
                    "--wasm-stats",
                    "a.bnt",
                ]);
                let wasm = if command == "run" {
                    let Command::Run { wasm, .. } = parse_args(args).unwrap() else {
                        panic!("run expected")
                    };
                    wasm
                } else {
                    tools::args::parse_test_invocation(args.into_iter().skip(1).collect())
                        .map_err(|error| error.detail)
                        .unwrap()
                        .1
                };
                assert_eq!(wasm.limits.memory, expected);
                assert_eq!(wasm.limits.transfer, expected);
                assert_eq!(wasm.limits.fuel, fuel);
                assert!(
                    wasm.stats
                        && wasm.memory_overridden
                        && wasm.fuel_overridden
                        && wasm.transfer_overridden
                );
            }
        }
        for option in [
            "--wasm-memory=0",
            "--wasm-memory=1KiB",
            "--wasm-memory=1048575",
            "--wasm-transfer=4294967297",
            "--wasm-memory=5GiB",
            "--wasm-fuel=0",
            "--wasm-fuel=1MiB",
            "--wasm-fuel=-1",
            "--wasm-fuel=+1",
            "--wasm-memory=1mib",
            "--wasm-memory=18446744073709551615GiB",
            "--wasm-fuel=18446744073709551616",
            "--wasm-stats=yes",
            "--wasm-stats=",
            "--wasm-memory",
            "--wasm-memory=",
        ] {
            let error = parse_args(strings(&["run", option, "a.bnt"]))
                .err()
                .unwrap();
            assert!(!error.contains("``"), "{error}");
            if option.starts_with("--wasm-memory") || option.starts_with("--wasm-transfer") {
                assert!(error.contains("1MiB-4GiB"), "{error}");
            } else if option.starts_with("--wasm-fuel") {
                assert!(error.contains("1-18446744073709551615"), "{error}");
            } else if option.starts_with("--wasm-stats=") {
                assert_eq!(error, "`--wasm-stats` does not take a value");
            }
            let test_error = tools::args::parse_test_invocation(strings(&[option, "a.bnt"]))
                .map_err(|error| error.detail)
                .err()
                .unwrap();
            assert_eq!(test_error, error, "{option}");
        }
        assert!(parse_args(strings(&["run", "--wasm-stats", "--wasm-stats", "a.bnt"])).is_err());
        assert!(
            tools::args::parse_test_invocation(strings(&[
                "--wasm-fuel=1",
                "a.bnt",
                "--wasm-fuel=2"
            ]))
            .is_err()
        );
        assert!(parse_args(strings(&["check", "--wasm-stats", "a.bnt"])).is_err());
        assert!(
            tools::args::parse_path_args(
                tools::args::PathTool::Fmt,
                strings(&["--wasm-stats", "a.bnt"])
            )
            .is_err()
        );
        let Command::Run { wasm, args, .. } =
            parse_args(strings(&["a.bnt", "--wasm-fuel=0"])).unwrap()
        else {
            panic!("run expected")
        };
        assert_eq!(wasm, WasmOptions::default());
        assert_eq!(args, strings(&["--wasm-fuel=0"]));
    }

    fn transfer_limit_component() -> Vec<u8> {
        wat::parse_str(
            r#"(component (core module $m
            (memory (export "memory") 32)
            (func (export "f") (result i32)
                i32.const 0 i32.const 16 i32.store
                i32.const 4 i32.const 1048577 i32.store i32.const 0))
            (core instance $i (instantiate $m)) (type $bytes (list u8))
            (func (export "f") (result $bytes)
                (canon lift (core func $i "f") (memory (core memory $i "memory")))))"#,
        )
        .unwrap()
    }

    // 設定を読み取れても実行が既定値へ戻る退行を、実際の上限超過と出力で捕まえる
    // （設計書 06-01「Options」、06-04「Doc examples」）。
    #[test]
    fn limits_and_bases_reach_run_test_and_doc() {
        let dir = Directory::new();
        let main = dir.write(
            "main.bnt",
            r#"@external("wasm", "x.wasm", "f")
function f() -> Bytes
function depth(n: Integer) -> Integer
  if n = 0 then
    return 0
  end if
  return 1 + depth(n - 1)
end function
function main() -> Unit
  bind _ <- depth(64)
  bind _ <- f()
  return ()
end function
"#,
        );
        let wasm = transfer_limit_component();
        std::fs::write(dir.0.join("x.wasm"), &wasm).unwrap();
        let run = |path: &std::path::Path, options: &[&str]| {
            call(
                script_args("run", path, options),
                ExecMode::Direct,
                DevPanic::None,
            )
        };
        let mut mismatches = Vec::new();
        use serde_json::{Value, json};
        for (key, reported, low, high, expected_low, diagnostic) in [
            (
                "max-call-stack",
                "maxCallStack",
                "1KiB",
                "1MiB",
                json!({"value":"1KiB","bytes":1024,"source":"entryPackage"}),
                "R0901",
            ),
            (
                "wasm-memory",
                "wasmMemory",
                "1MiB",
                "2MiB",
                json!({"value":"1MiB","bytes":1048576,"source":"entryPackage"}),
                "R0905",
            ),
            (
                "wasm-fuel",
                "wasmFuel",
                "1",
                "100",
                json!({"value":1,"source":"entryPackage"}),
                "R0904",
            ),
            (
                "wasm-transfer",
                "wasmTransfer",
                "1MiB",
                "2MiB",
                json!({"value":"1MiB","bytes":1048576,"source":"entryPackage"}),
                "R0905",
            ),
        ] {
            dir.write(
                "package.bnt",
                &format!("limits\n  {key} \"{low}\"\nend limits\n"),
            );
            let (code, _, err) = run(&dir.0, &["--preflight=json", "--diagnostics=json"]);
            let (first, remaining) = err.split_once('\n').unwrap();
            let preflight: Value = serde_json::from_str(first).unwrap();
            assert_eq!(preflight["kind"], "runPreflight");
            assert_eq!(preflight["limits"][reported], expected_low, "{key}");
            assert_eq!(
                preflight["pathBases"]["secrets"],
                json!({"name":"secrets","source":"notRegistered","count":null})
            );
            assert_eq!(preflight.get("allowEffects"), Some(&Value::Null));
            let reports = remaining
                .lines()
                .map(|line| serde_json::from_str::<Value>(line).unwrap());
            if code != EXIT_FAILURE
                || !reports
                    .into_iter()
                    .any(|report| report["code"] == diagnostic)
            {
                mismatches.push(format!("{key}: {code} {err}"));
            }
            let (code, _, err) = run(&main, &[]);
            assert_eq!(code, EXIT_OK, "{key} (single file): {err}");
            let high = format!("--{key}={high}");
            let (code, _, err) = run(&dir.0, &[&high]);
            assert_eq!(code, EXIT_OK, "{key} (override): {err}");
        }

        let body = r#"@external("wasm", "x.wasm", "f")
function f() -> Bytes
@test
function sample() -> Unit
  bind _ <- f()
  return ()
end function
"#;
        let first = dir.write("first/nested/T.bnt", body);
        let second = dir.write("second/nested/T.bnt", body);
        for (path, cap) in [(&first, "1MiB"), (&second, "2MiB")] {
            let nested = path.parent().unwrap();
            let root = nested.parent().unwrap();
            std::fs::write(root.join("x.wasm"), &wasm).unwrap();
            std::fs::write(
                root.join("package.bnt"),
                format!("limits\n  wasm-memory \"{cap}\"\nend limits\n"),
            )
            .unwrap();
        }
        let stats = |options: &[&str]| {
            let mut args = strings(&["test", "--wasm-stats"]);
            args.extend(strings(options));
            args.extend([
                dir.0.join("first").into_os_string(),
                dir.0.join("second").into_os_string(),
            ]);
            let (code, out, err) = call(args, ExecMode::Direct, DevPanic::None);
            let stats: serde_json::Value = serde_json::from_str(err.trim()).expect(&err);
            (code, out, stats)
        };
        let (code, out, mixed) = stats(&[]);
        if code != EXIT_FAILURE || !out.contains("R0905") || !out.contains("1 passed; 1 failed") {
            mismatches.push(format!("mixed test targets: {code} {out}"));
        }
        let (code, out, uniform) = stats(&["--wasm-memory=2MiB"]);
        assert_eq!(code, EXIT_OK, "{out}");
        assert!(out.contains("2 passed; 0 failed"), "{out}");

        let nested = second.parent().unwrap();
        let root = nested.parent().unwrap();
        let work = dir.write("work/input", "");
        let root_input = std::fs::canonicalize(dir.write("second/input", "")).unwrap();
        let doc_body = r#"import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.Process
import Benitoite.Unofficial.Scope
@external("wasm", "x.wasm", "f")
function f() -> Bytes
function main() -> Unit uses Process.Environment, Console.Write
  bind _ <- f()
  bind bases <- Process.pathBases()
  bind checkedWork <- Scope.checkPathInAt(bases: bases, pattern: "{work}/**", path: "WORK_INPUT")
  match checkedWork with
  case Result.Ok(w) -> Console.writeLine(Scope.pathInValue(path: w))
  case Result.Error(_) -> Console.writeLine("outside work")
  end match
  bind checkedRoot <- Scope.checkPathInAt(bases: bases, pattern: "{root}/**", path: "ROOT_INPUT")
  match checkedRoot with
  case Result.Ok(r) -> Console.writeLine(Scope.pathInValue(path: r))
  case Result.Error(_) -> Console.writeLine("outside root")
  end match
  bind script <- Process.scriptDirectory()
  Console.writeLine(script)
end function
"#;
        let fence = "\x60\x60\x60";
        let work = std::fs::canonicalize(&work).unwrap();
        let doc_body = doc_body
            .replace("WORK_INPUT", work.to_str().unwrap())
            .replace("ROOT_INPUT", root_input.to_str().unwrap());
        let output = format!(
            "{}\n{}\n{}",
            work.display(),
            root_input.display(),
            std::fs::canonicalize(nested).unwrap().display()
        );
        let doc =
            format!("{fence}benitoite\n{doc_body}{fence}\n{fence}output\n{output}\n{fence}\n");
        let doc = doc
            .lines()
            .map(|line| format!("//! {line}\n"))
            .collect::<String>();
        std::fs::write(&second, format!("{doc}{body}")).unwrap();
        let registered = format!("--work={}", work.parent().unwrap().display());
        let (code, out, err) = call(
            script_args("test", root, &["--doc", &registered]),
            ExecMode::Direct,
            DevPanic::None,
        );
        if code != EXIT_OK || !out.contains("2 passed; 0 failed") {
            mismatches.push(format!("doc: {code} {out} {err}"));
        }
        dir.write(
            "second/package.bnt",
            "limits\n  wasm-memory \"1MiB\"\nend limits\n",
        );
        let (code, out, err) = call(
            script_args("test", root, &["--doc", "--diagnostics=json", &registered]),
            ExecMode::Direct,
            DevPanic::None,
        );
        let doc_line = out.lines().find_map(|line| {
            let value: serde_json::Value = serde_json::from_str(line).unwrap();
            (value["kind"] == "docExample").then_some(value)
        });
        if code != EXIT_FAILURE
            || !doc_line
                .as_ref()
                .is_some_and(|doc| doc["failure"]["diagnostics"][0]["code"] == "R0905")
        {
            mismatches.push(format!("doc cap: {code} {out} {err}"));
        }
        let (code, out, err) = call(
            script_args("test", root, &["--doc", "--check"]),
            ExecMode::Direct,
            DevPanic::None,
        );
        assert_eq!(code, EXIT_OK, "{out}{err}");
        assert!(out.is_empty() && err.is_empty(), "{out}{err}");
        assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
        assert!(
            mixed["limits"].is_null() && mixed["overrides"].is_null(),
            "{mixed}"
        );
        let targets = mixed["targetLimits"].as_array().unwrap();
        assert_eq!(targets.len(), 2);
        for (index, (target, entry)) in targets.iter().zip([first, second]).enumerate() {
            assert_eq!(target["requestIndex"], index);
            assert_eq!(target["entry"], entry.to_str().unwrap());
            assert_eq!(target["limits"]["memory"], (index + 1) * 1048576);
            assert_eq!(target["overrides"]["memory"], false);
        }
        assert_eq!(uniform["limits"]["memory"], 2097152);
        assert_eq!(uniform["overrides"]["memory"], true);
        assert!(uniform.get("targetLimits").is_none(), "{uniform}");
    }

    // 確認と実行の入口・許可・起点を CLI の出力とファイルへの書き込みから照合する
    // （設計書 06-04「Test execution」「Doc examples」、02-09「Fixing path bases and preparing execution」）。
    #[test]
    fn test_preflight_distinguishes_request_root_and_doc_location() {
        use serde_json::{Value, json};

        let dir = Directory::new();
        let cwd = std::fs::canonicalize(&dir.0).unwrap();
        let p = dir.0.join("project");
        let marker = cwd.join("marker.txt");
        let first = dir.write(
            "project/nested/First.bnt",
            &format!(
                r#"//! {fence}benitoite
//! import Benitoite.Unofficial.IO.Console
//! import Benitoite.Unofficial.IO.File
//! @proofSteps(17)
//! function main() -> Unit uses Console.Write, File.Read["{{root}}/input"]
//!   Console.writeLine("doc ran")
//! end function
//! {fence}
//! {fence}output
//! doc ran
//! {fence}
//! {fence}benitoite check
//! function helper() -> Unit
//!   return ()
//! end function
//! {fence}
import Benitoite.Unofficial.IO.File
@test
function first() -> Unit uses File.Write
  bind _ <- File.writeText(path: "marker.txt", text: "test ran")
  return ()
end function
"#,
                fence = "```"
            ),
        );
        let later = dir.write(
            "explicit/nested/Later.bnt",
            r#"import Benitoite.Unofficial.IO.Console
@test
function later() -> Unit uses Console.Write
  Console.writeLine("later ran")
end function
"#,
        );
        dir.write(
            "project/package.bnt",
            "limits\n  wasm-memory \"2MiB\"\n  proof-steps \"99\"\nend limits\n",
        );
        let project_root = std::fs::canonicalize(&p).unwrap();
        let single_root = std::fs::canonicalize(later.parent().unwrap()).unwrap();
        let run = |options: &[&str]| {
            let mut args = strings(&["test", "--diagnostics=json"]);
            args.extend(strings(options));
            args.extend([p.as_os_str().to_owned(), later.as_os_str().to_owned()]);
            let (mut env, out, err) = captured();
            env.working_directory = cwd.clone();
            let code = invoke(args, env);
            let out = String::from_utf8(out.lock().unwrap().clone()).unwrap();
            let err = String::from_utf8(err.lock().unwrap().clone()).unwrap();
            (code, out, err)
        };

        let denied = run(&["--allow-effects=File.Write"]);
        assert_eq!(denied.0, EXIT_CHECK, "{denied:?}");
        assert!(denied.2.contains("E0512"), "{denied:?}");
        assert!(!marker.exists());
        let allow = "--allow-effects=Console.Write,File.Read,File.Write";
        let (code, out, err) = run(&["--doc", allow]);
        assert_eq!(code, EXIT_OK, "{out}{err}");
        assert!(err.is_empty(), "{err}");
        assert_eq!(std::fs::read_to_string(&marker).unwrap(), "test ran");
        std::fs::remove_file(&marker).unwrap();

        assert_eq!(
            run(&["--allow-effects=File.Write", "--preflight=json"]),
            denied
        );
        assert!(!marker.exists());

        let (code, reported_out, err) = run(&["--doc", allow, "--preflight=json", "--wasm-stats"]);
        assert_eq!((code, reported_out), (EXIT_OK, out), "{err}");
        assert_eq!(std::fs::read_to_string(&marker).unwrap(), "test ran");
        let lines = err
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .collect::<Vec<_>>();
        let [first_report, doc, later_report, mixed] = lines.as_slice() else {
            panic!("{err}");
        };
        let doc_id = format!("{}:1:doc:1", first.display());
        for (report, requested, entry, root, root_source, kind, target) in [
            (
                first_report,
                &p,
                &first,
                &project_root,
                "projectRoot",
                "test",
                "first",
            ),
            (
                doc,
                &p,
                &first,
                &project_root,
                "projectRoot",
                "doc",
                doc_id.as_str(),
            ),
            (
                later_report,
                &later,
                &later,
                &single_root,
                "entryParent",
                "test",
                "later",
            ),
        ] {
            assert_eq!(report["kind"], "runPreflight");
            assert_eq!(report["schemaVersion"], 1);
            assert_eq!(report["executed"], false);
            assert_eq!(report["requested"], requested.to_str().unwrap());
            assert_eq!(report["entry"], entry.to_str().unwrap());
            assert_eq!(report["root"], root.to_str().unwrap());
            assert_eq!(
                report["pathBases"]["root"],
                json!({"source": root_source, "path": root})
            );
            assert_eq!(
                report["pathBases"]["cwd"],
                json!({"source":"workingDirectory","path":cwd})
            );
            assert_eq!(report["targetKind"], kind);
            assert_eq!(report["target"], target);
            assert_eq!(
                report["pathBases"]["secrets"],
                json!({"name":"secrets","source":"notRegistered","count":null})
            );
        }
        assert_eq!(
            doc["allowEffects"],
            json!({
                "source": "commandLine", "names": ["Console.Write", "File.Read", "File.Write"]
            })
        );
        assert_eq!(
            doc["declaredEffects"],
            json!(["Console.Write", "File.Read"])
        );
        assert_eq!(
            doc["proofSteps"]["limit"],
            json!({"value":99,"source":"entryPackage"})
        );
        let function = &doc["proofSteps"]["functions"][0];
        assert_eq!(function["location"]["file"], first.to_str().unwrap());
        assert_eq!(function["location"]["start"]["line"], 5);
        assert_eq!(function["limit"], json!({"value":17,"source":"function"}));
        let atom = doc["contracts"]["atoms"]
            .as_array()
            .unwrap()
            .iter()
            .find(|atom| atom["name"] == "File.Read")
            .unwrap();
        assert_eq!(atom["written"], "{root}/input");
        assert_eq!(
            atom["fixed"],
            json!({"at":"run","path":project_root.join("input")})
        );
        assert_eq!(
            atom["origins"][0]["location"]["file"],
            first.to_str().unwrap()
        );
        assert_eq!(atom["origins"][0]["location"]["start"]["line"], 5);

        assert_eq!(mixed["wasm_stats"], true);
        assert_eq!(mixed.get("limits"), Some(&Value::Null));
        assert_eq!(mixed.get("overrides"), Some(&Value::Null));
        let targets = mixed["targetLimits"].as_array().unwrap();
        assert_eq!(targets.len(), 2);
        for (index, (target, (report, source))) in targets
            .iter()
            .zip([(first_report, "entryPackage"), (later_report, "default")])
            .enumerate()
        {
            assert_eq!(target["requestIndex"], index);
            assert_eq!(target["entry"], report["entry"]);
            assert_eq!(
                target["limits"]["memory"],
                report["limits"]["wasmMemory"]["bytes"]
            );
            assert_eq!(target["overrides"]["memory"], false);
            assert_eq!(report["limits"]["wasmMemory"]["source"], source);
        }

        let (code, _, err) = run(&[
            "--preflight=json",
            "--secrets=",
            "--wasm-stats",
            "--wasm-memory=2MiB",
        ]);
        assert_eq!(code, EXIT_OK, "{err}");
        let lines = err
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .collect::<Vec<_>>();
        let [first_report, later_report, uniform] = lines.as_slice() else {
            panic!("{err}");
        };
        for report in [first_report, later_report] {
            assert_eq!(
                report["pathBases"]["secrets"],
                json!({"name":"secrets","source":"commandLine","count":0})
            );
            assert_eq!(
                report["limits"]["wasmMemory"],
                json!({"value":"2MiB","bytes":2097152,"source":"commandLine"})
            );
        }
        assert_eq!(uniform["wasm_stats"], true);
        assert_eq!(uniform["limits"]["memory"], 2097152);
        assert_eq!(uniform["overrides"]["memory"], true);
        assert!(uniform.get("targetLimits").is_none(), "{uniform}");

        let (code, _, err) = run(&["--doc", "--preflight=text"]);
        assert_eq!(code, EXIT_OK, "{err}");
        assert_eq!(err.matches(text::PREFLIGHT_HEADING).count(), 3, "{err}");
        assert!(err.contains(&doc_id), "{err}");

        // 確認を指定しても、起点の不足は対象ごとの従来の実行結果に残す
        // （設計書 02-09「Fixing path bases and preparing execution」、06-04「Reporting results」）。
        let fence = "\x60\x60\x60";
        std::fs::write(
            &first,
            format!(
                r#"//! {fence}benitoite
//! import Benitoite.Unofficial.IO.File
//! function main() -> Unit uses File.Read["{{work}}/input"]
//!   return ()
//! end function
//! {fence}
//! {fence}output
//! {fence}
import Benitoite.Unofficial.IO.File
@test
function first() -> Unit uses File.Read["{{work}}/input"]
  return ()
end function
"#
            ),
        )
        .unwrap();
        let (baseline_code, baseline_out, baseline_err) = run(&["--doc", "--wasm-stats"]);
        assert_eq!(baseline_code, EXIT_FAILURE, "{baseline_out}{baseline_err}");
        assert_eq!(baseline_out.matches("R0302").count(), 2, "{baseline_out}");
        let (code, out, err) = run(&["--doc", "--preflight=json", "--wasm-stats"]);
        assert_eq!((code, out), (baseline_code, baseline_out), "{err}");
        let (preflight, stats) = err.split_once('\n').unwrap();
        let remaining: Value = serde_json::from_str(preflight).unwrap();
        assert_eq!(remaining["target"], "later");
        assert_eq!(stats, baseline_err);
        let stats: Value = serde_json::from_str(stats).unwrap();
        assert_eq!(stats["wasm_stats"], true);
        assert_eq!(stats["limits"]["memory"], 64 * 1024 * 1024);
        assert!(stats.get("targetLimits").is_none(), "{stats}");
    }

    // 関門: CLI から VM への値の受け渡しと test の起動全体の集計を守る。
    // 外部呼び出しの単体では CLI が既定値へ戻す退行を検出できない。
    // spec: 06-01 Options
    #[test]
    fn wasm_limits_and_stats_reach_run_and_test() {
        let temp = Directory::new();
        let function_key = format!("{}#f", temp.0.join("x.wasm").display());
        let component = r#"(component (core module $m
            (memory 32) (func (export "f") (result i64) i64.const 7))
            (core instance $i (instantiate $m))
            (func (export "f") (result s64) (canon lift (core func $i "f"))))"#;
        std::fs::write(temp.0.join("x.wasm"), wat::parse_str(component).unwrap()).unwrap();
        let path = temp.0.join("main.bnt");
        let declaration = "@external(\"wasm\", \"x.wasm\", \"f\")\nfunction f() -> Integer\n";
        std::fs::write(&path, format!("{declaration}function main() -> Unit\n  bind value <- f()\n  return ()\nend function\n")).unwrap();
        for (limit, exit) in [("1MiB", EXIT_FAILURE), ("2MiB", EXIT_OK)] {
            let (code, _, err) = call(
                script_args(
                    "run",
                    &path,
                    &[&format!("--wasm-memory={limit}"), "--wasm-stats"],
                ),
                ExecMode::Direct,
                DevPanic::None,
            );
            assert_eq!(code, exit, "{err}");
            let line = err.lines().find(|line| line.starts_with('{')).unwrap();
            let stats: serde_json::Value = serde_json::from_str(line).unwrap();
            assert_eq!(stats["calls"], 1);
            assert_eq!(stats["routes"]["typed"], 1);
            assert_eq!(
                stats["functions"][function_key.as_str()]["routes"]["typed"],
                1
            );
            assert_eq!(stats["construction_bytes"]["total"], 0);
            assert_eq!(stats["construction_bytes"]["incomplete_calls"], 0);
            assert_eq!(stats["fallback_reasons"], serde_json::json!({}));
            assert_eq!(stats["overrides"]["memory"], true);
            if exit == EXIT_FAILURE {
                assert!(err.contains("R0905"));
                assert_eq!(stats["reached_limits"]["memory"], 1);
                assert_eq!(
                    stats["functions"][function_key.as_str()]["reached_limits"]["memory"],
                    1,
                    "{stats}"
                );
            } else {
                assert_eq!(stats["memory"]["total"], 2 * 1024 * 1024);
                assert_eq!(stats["memory"]["maximum"], 2 * 1024 * 1024);
                assert_eq!(stats["fuel"]["total"], 2);
                assert_eq!(stats["results_transfer"]["total"], 0);
            }
        }
        let (code, out, err) = call(
            script_args("run", &path, &["--wasm-memory=2MiB"]),
            ExecMode::Direct,
            DevPanic::None,
        );
        assert_eq!(code, EXIT_OK, "{err}");
        assert!(out.is_empty());
        assert!(err.is_empty());
        for (fuel, expected) in [("1", EXIT_FAILURE), ("100", EXIT_OK)] {
            let (code, _, err) = call(
                script_args(
                    "run",
                    &path,
                    &[&format!("--wasm-fuel={fuel}"), "--wasm-stats"],
                ),
                ExecMode::Direct,
                DevPanic::None,
            );
            assert_eq!(code, expected, "{err}");
            if code == EXIT_FAILURE {
                assert!(err.contains("R0904"));
                let stats: serde_json::Value =
                    serde_json::from_str(err.lines().find(|line| line.starts_with('{')).unwrap())
                        .unwrap();
                assert_eq!(stats["reached_limits"]["fuel"], 1);
                assert_eq!(
                    stats["functions"][function_key.as_str()]["reached_limits"]["fuel"],
                    1
                );
                assert_eq!(stats["fuel"]["total"], 1);
            }
        }
        std::fs::write(&path, format!("{declaration}@test\nfunction first() -> Unit\n  bind value <- f()\n  return ()\nend function\n@test\nfunction second() -> Unit\n  bind value <- f()\n  return ()\nend function\n")).unwrap();
        let (code, _, err) = call(
            script_args("test", &path, &["--wasm-stats", "--wasm-memory=2MiB"]),
            ExecMode::Direct,
            DevPanic::None,
        );
        assert_eq!(code, EXIT_OK, "{err}");
        let lines: Vec<_> = err.lines().filter(|line| line.starts_with('{')).collect();
        assert_eq!(lines.len(), 1);
        let stats: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(stats["calls"], 2);
        assert_eq!(stats["routes"]["typed"], 2);
        assert_eq!(stats["functions"][function_key.as_str()]["calls"], 2);
        assert_eq!(stats["memory"]["total"], 4 * 1024 * 1024);
        assert_eq!(stats["memory"]["maximum"], 2 * 1024 * 1024);
        let (code, _, err) = call(
            script_args("test", &path, &["--wasm-memory=1MiB"]),
            ExecMode::Direct,
            DevPanic::None,
        );
        assert_eq!(code, EXIT_FAILURE, "{err}");
        assert!(!err.contains("wasm_stats"));
        let (code, _, err) = call(
            script_args("test", &path, &["--wasm-stats", "--wasm-memory=1MiB"]),
            ExecMode::Direct,
            DevPanic::None,
        );
        assert_eq!(code, EXIT_FAILURE, "{err}");
        let lines: Vec<_> = err.lines().filter(|line| line.starts_with('{')).collect();
        assert_eq!(lines.len(), 1);
        let stats: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(stats["calls"], 2);
        assert_eq!(
            stats["functions"][function_key.as_str()]["reached_limits"]["memory"],
            2
        );
        std::fs::write(temp.0.join("x.wasm"), transfer_limit_component()).unwrap();
        std::fs::write(&path, "@external(\"wasm\", \"x.wasm\", \"f\")\nfunction f() -> Bytes\nfunction main() -> Unit\n  bind value <- f()\n  return ()\nend function\n").unwrap();
        for (transfer, expected) in [("1MiB", EXIT_FAILURE), ("2MiB", EXIT_OK)] {
            let (code, _, err) = call(
                script_args(
                    "run",
                    &path,
                    &[&format!("--wasm-transfer={transfer}"), "--wasm-stats"],
                ),
                ExecMode::Direct,
                DevPanic::None,
            );
            assert_eq!(code, expected, "{err}");
            let stats: serde_json::Value =
                serde_json::from_str(err.lines().find(|line| line.starts_with('{')).unwrap())
                    .unwrap();
            if code == EXIT_FAILURE {
                assert!(err.contains("R0905"));
                assert_eq!(stats["reached_limits"]["transfer"], 1);
                assert_eq!(
                    stats["functions"][function_key.as_str()]["reached_limits"]["transfer"],
                    1
                );
                assert_eq!(stats["results_transfer"]["incomplete_calls"], 1);
            } else {
                assert_eq!(stats["results_transfer"]["total"], 1048577);
            }
        }
        // 関門: 公開の補助経路の集計が run/test の指定へ届き、燃料切れを分類する。
        // 内部の補助の試験は CLI のオプションと出力の省略を通らない。
        std::fs::write(
            temp.0.join("x.wasm"),
            wat::parse_str(include_str!("../../testdata/external/adapter-route/x.wat")).unwrap(),
        )
        .unwrap();
        let declaration = "@external(\"wasm\", \"x.wasm\", \"f\")\nfunction f(x: UnsignedInteger32) -> UnsignedInteger32\n";
        for mode in ["run", "test"] {
            let entry = if mode == "run" { "main" } else { "first" };
            let attribute = if mode == "test" { "@test\n" } else { "" };
            std::fs::write(&path, format!("{declaration}{attribute}function {entry}() -> Unit\n  bind value <- f(12u32)\n  return ()\nend function\n")).unwrap();
            for (fuel, expected) in [("1", EXIT_FAILURE), ("100000", EXIT_OK)] {
                for enabled in [true, false] {
                    let fuel_option = format!("--wasm-fuel={fuel}");
                    let options = if enabled {
                        vec![fuel_option.as_str(), "--wasm-stats"]
                    } else {
                        vec![fuel_option.as_str()]
                    };
                    let (code, out, err) = call(
                        script_args(mode, &path, &options),
                        ExecMode::Direct,
                        DevPanic::None,
                    );
                    assert_eq!(code, expected, "{mode}: {err}");
                    if mode == "run" {
                        assert!(out.is_empty(), "{out}");
                    } else if expected == EXIT_OK {
                        assert!(out.contains("1 passed"), "{out}");
                    }
                    if expected == EXIT_FAILURE {
                        assert!(
                            out.contains("R0904") || err.contains("R0904"),
                            "{out}\n{err}"
                        );
                    }
                    let lines: Vec<_> = err.lines().filter(|line| line.starts_with('{')).collect();
                    assert_eq!(lines.len(), usize::from(enabled), "{err}");
                    if !enabled {
                        assert!(!err.contains("wasm_stats"), "{err}");
                        if expected == EXIT_OK {
                            assert!(err.is_empty(), "{err}");
                        }
                        continue;
                    }
                    let stats: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
                    assert_eq!(stats["calls"], 1);
                    assert_eq!(stats["routes"]["adapter"], 1);
                    assert_eq!(
                        stats["functions"][function_key.as_str()]["routes"]["adapter"],
                        1
                    );
                    assert_eq!(stats["fallback_reasons"], serde_json::json!({}));
                    if expected == EXIT_FAILURE {
                        assert_eq!(stats["reached_limits"]["fuel"], 1);
                        assert_eq!(stats["construction_bytes"]["incomplete_calls"], 1);
                    } else {
                        assert_eq!(stats["arguments_transfer"]["total"], 36);
                        assert_eq!(stats["results_transfer"]["total"], 36);
                        assert_eq!(stats["construction_bytes"]["total"], 32);
                        assert_eq!(stats["construction_bytes"]["incomplete_calls"], 0);
                    }
                }
            }
        }
        for (name, guest) in [
            (
                "post-return",
                include_str!("../../testdata/external/adapter-lifetime/post-return.wat"),
            ),
            (
                "utf16",
                include_str!("../../testdata/external/adapter-lifetime/utf16.wat"),
            ),
        ] {
            std::fs::write(
                temp.0.join(format!("{name}.wasm")),
                wat::parse_str(guest).unwrap(),
            )
            .unwrap();
        }
        // 同じ期待値のゴールデンと違い、ここでは宣言ごとの経路が統計に反映されることを確かめる。
        for (script, expected, typed, adapter) in [
            (
                include_str!("../../testdata/external/adapter-route/main.bnt"),
                include_str!("../../testdata/external/adapter-route.stdout"),
                1,
                4,
            ),
            (
                include_str!("../../testdata/external/adapter-lifetime/main.bnt"),
                include_str!("../../testdata/external/adapter-lifetime.stdout"),
                0,
                5,
            ),
        ] {
            std::fs::write(&path, script).unwrap();
            let (code, out, err) = call(
                script_args("run", &path, &["--wasm-stats"]),
                ExecMode::Direct,
                DevPanic::None,
            );
            assert_eq!(code, EXIT_OK, "{err}");
            assert_eq!(out, expected);
            let stats: serde_json::Value = serde_json::from_str(err.trim()).unwrap();
            assert_eq!(stats["calls"], typed + adapter);
            assert_eq!(stats["routes"]["typed"].as_u64().unwrap_or(0), typed);
            assert_eq!(stats["routes"]["adapter"], adapter);
            assert_eq!(stats["construction_bytes"]["incomplete_calls"], 0);
        }
    }

    #[test]
    fn parse_commands_sizes_options_and_passthrough() {
        for (size, expected) in [
            ("512MiB", Some(536870912)),
            ("2GiB", Some(2147483648)),
            ("1KiB", Some(1024)),
            ("18014398509481983KiB", Some(18446744073709550592)),
            ("18014398509481984KiB", None),
            ("0MiB", None),
            ("10", None),
            ("1TiB", None),
            ("18446744073709551616GiB", None),
            ("18446744073709551615KiB", None),
            ("+1KiB", None),
            ("-1KiB", None),
        ] {
            assert_eq!(parse_size(size), expected, "{size}");
        }
        assert_eq!(
            parse_args(strings(&["run", "a.bnt", "--x", "y"])).unwrap(),
            Command::Run {
                options: Options::default(),
                script: "a.bnt".into(),
                args: strings(&["--x", "y"]),
                wasm: WasmOptions::default()
            }
        );
        assert_eq!(
            parse_args(strings(&[
                "a.bnt",
                "--allow-effects",
                "State",
                "--allow-effects="
            ]))
            .unwrap(),
            Command::Run {
                options: Options::default(),
                script: "a.bnt".into(),
                args: strings(&["--allow-effects", "State", "--allow-effects="]),
                wasm: WasmOptions::default(),
            }
        );
        for prefix in [
            vec!["--deny-warnings", "run"],
            vec!["run", "--deny-warnings"],
            vec!["--deny-warnings"],
        ] {
            let mut args = strings(&prefix);
            args.push("a.bnt".into());
            assert!(
                matches!(parse_args(args).unwrap(), Command::Run { options, .. } if options.deny_warnings)
            );
        }
        assert_eq!(
            parse_args(strings(&["--diagnostics=json", "fmt", "--check", "a.bnt"])).unwrap(),
            Command::Tool {
                tool: ToolCommand::Fmt,
                args: strings(&["--diagnostics=json", "--check", "a.bnt"])
            }
        );
        assert_eq!(
            parse_args(strings(&["package", "add", "Text", "--path", "deps/text"])).unwrap(),
            Command::Tool {
                tool: ToolCommand::Package,
                args: strings(&["add", "Text", "--path", "deps/text"]),
            }
        );
        assert!(matches!(
            parse_args(strings(&["./server"])).unwrap(),
            Command::Run { .. }
        ));
        assert!(
            matches!(parse_args(strings(&["check", "--max-call-stack=2GiB", "a.bnt"])).unwrap(),
            Command::Check { options, .. } if options.max_call_stack == 2147483648)
        );
    }

    #[test]
    fn proof_steps_option_has_same_grammar_in_run_check_test() {
        use tools::args::{PathTool, parse_path_args};

        for command in ["run", "check", "test"] {
            let parse = |options: &[&str]| {
                let mut args = strings(&[command]);
                args.extend(strings(options));
                args.push("a.bnt".into());
                match parse_args(args)? {
                    Command::Run { options, .. } | Command::Check { options, .. } => {
                        Ok(options.proof_steps.map(NonZeroU64::get))
                    }
                    Command::Tool {
                        tool: ToolCommand::Test,
                        args,
                    } => parse_path_args(PathTool::Test, args)
                        .map(|parsed| parsed.proof_steps.map(NonZeroU64::get)),
                    other @ (Command::Tool { .. }
                    | Command::Help
                    | Command::Version
                    | Command::VersionJson
                    | Command::Licenses) => panic!("{other:?}"),
                }
            };
            for (options, expected) in [
                (&[][..], None),
                (&["--proof-steps=0001"], Some(1)),
                (&["--proof-steps=18446744073709551615"], Some(u64::MAX)),
            ] {
                assert_eq!(parse(options), Ok(expected), "{command} {options:?}");
            }
            for (options, expected) in [
                (
                    &["--proof-steps", "7"][..],
                    "invalid value `` for `--proof-steps`",
                ),
                (
                    &["--proof-steps=7", "--proof-steps=0"],
                    "option `--proof-steps` may only be specified once",
                ),
                (
                    &["--proof-steps=0"],
                    "invalid value `0` for `--proof-steps`",
                ),
                (
                    &["--proof-steps=+1"],
                    "invalid value `+1` for `--proof-steps`",
                ),
                (
                    &["--proof-steps=18446744073709551616"],
                    "invalid value `18446744073709551616` for `--proof-steps`",
                ),
            ] {
                assert_eq!(
                    parse(options).unwrap_err(),
                    expected,
                    "{command} {options:?}"
                );
            }
        }

        let options_after_script = ["--proof-steps=0", "--proof-steps", "7"];
        let mut args = strings(&["run", "a.bnt"]);
        args.extend(strings(&options_after_script));
        let Command::Run { options, args, .. } = parse_args(args).unwrap() else {
            panic!("run");
        };
        assert_eq!(options.proof_steps, None);
        assert_eq!(args, strings(&options_after_script));
    }

    #[test]
    fn registrations_distinguish_unset_empty_and_patterns() {
        use benitoite_core::types::scope::{Path, PathKind, PathPattern};
        use benitoite_vm::runtime::run::{RegistrationPath, SecretsRegistration};
        use tools::args::{PathTool, parse_path_args};

        let unregistered = PathRegistrations {
            work: None,
            tmp: None,
            secrets: SecretsRegistration::Unspecified,
        };
        let absolute = |parts: &[&str], kind| {
            let stem =
                Path::from_parts(parts.iter().map(|part| (*part).to_owned()).collect()).unwrap();
            RegistrationPath::Absolute(PathPattern::new(kind, stem).unwrap())
        };
        let home_relative = |parts: &[&str], kind| RegistrationPath::HomeRelative {
            suffix: parts.iter().map(|part| (*part).to_owned()).collect(),
            kind,
        };

        for command in ["run", "test"] {
            let parse = |options: Vec<OsString>| {
                let mut args = strings(&[command]);
                args.extend(options);
                args.push("a.bnt".into());
                match parse_args(args)? {
                    Command::Run { options, .. } => Ok(options.path_registrations),
                    Command::Tool {
                        tool: ToolCommand::Test,
                        args,
                    } => parse_path_args(PathTool::Test, args)
                        .map(|parsed| parsed.path_registrations),
                    other @ (Command::Check { .. }
                    | Command::Tool { .. }
                    | Command::Help
                    | Command::Version
                    | Command::VersionJson
                    | Command::Licenses) => panic!("{other:?}"),
                }
            };
            for (options, expected) in [
                (&[][..], unregistered.clone()),
                (
                    &["--secrets="],
                    PathRegistrations {
                        secrets: SecretsRegistration::Empty,
                        ..unregistered.clone()
                    },
                ),
                (
                    &[
                        "--work=/not-created/work",
                        "--tmp=~",
                        "--secrets=/not-created/data",
                        "--secrets=~/tree/**",
                        "--secrets=/not-created/data",
                        "--secrets=~/**",
                    ],
                    PathRegistrations {
                        work: Some(absolute(&["not-created", "work"], PathKind::Exact)),
                        tmp: Some(home_relative(&[], PathKind::Exact)),
                        secrets: SecretsRegistration::Patterns(vec![
                            absolute(&["not-created", "data"], PathKind::Exact),
                            home_relative(&["tree"], PathKind::Tree),
                            absolute(&["not-created", "data"], PathKind::Exact),
                            home_relative(&[], PathKind::Tree),
                        ]),
                    },
                ),
            ] {
                assert_eq!(
                    parse(strings(options)),
                    Ok(expected),
                    "{command} {options:?}"
                );
            }
            for (options, expected) in [
                (
                    &["--secrets=", "--secrets="][..],
                    "option `--secrets` may only be specified once",
                ),
                (
                    &["--secrets=", "--secrets=/secret"],
                    "an empty `--secrets=` cannot be combined with secret paths",
                ),
                (
                    &["--secrets=/secret", "--secrets="],
                    "an empty `--secrets=` cannot be combined with secret paths",
                ),
                (
                    &["--work=/one", "--work=/two"],
                    "option `--work` may only be specified once",
                ),
                (
                    &["--tmp=/one", "--tmp=/two"],
                    "option `--tmp` may only be specified once",
                ),
                (&["--work="], "invalid path for `--work`"),
                (&["--tmp="], "invalid path for `--tmp`"),
                (
                    &["--work=/tree/**"],
                    "option `--work` requires an exact directory path, not a tree pattern",
                ),
                (
                    &["--tmp=~/**"],
                    "option `--tmp` requires an exact directory path, not a tree pattern",
                ),
                (&["--work", "/dir"], "use `--work=PATH` to register a path"),
                (
                    &["--secrets", "/secret"],
                    "use `--secrets=PATH` to register a path",
                ),
            ] {
                assert_eq!(
                    parse(strings(options)),
                    Err(expected.into()),
                    "{command} {options:?}"
                );
            }
            for (name, self_reference) in [
                ("--work", "{work}/x"),
                ("--tmp", "{tmp}/x"),
                ("--secrets", "{secrets}"),
            ] {
                for value in [
                    self_reference,
                    "{root}/x",
                    "{cwd}/x",
                    "{home}/x",
                    "~user/x",
                    "$HOME/x",
                    "${X}/x",
                    ".",
                    "relative/x",
                    "/a/./x",
                    "/a/../x",
                    "/a//x",
                    "/a/",
                    "~/",
                    "/a/\0x",
                    "/a/\\x",
                    "/a/x*",
                    "/a/**/x",
                    "/a/x?",
                    "/a/[xy]",
                    "/a/{x,y}",
                ] {
                    let word = format!("{name}={value}");
                    assert_eq!(
                        parse(vec![word.clone().into()]),
                        Err(format!("invalid path for `{name}`")),
                        "{command} {word:?}",
                    );
                }
                #[cfg(unix)]
                {
                    use std::os::unix::ffi::OsStringExt;
                    let mut word = format!("{name}=/a/").into_bytes();
                    word.push(0xff);
                    assert_eq!(
                        parse(vec![OsString::from_vec(word)]),
                        Err(format!("invalid path for `{name}`")),
                    );
                }
            }
        }

        let run_arguments = ["--work=/other", "--secrets", "/not-an-option"];
        let mut args = strings(&["run", "a.bnt"]);
        args.extend(strings(&run_arguments));
        let Command::Run { options, args, .. } = parse_args(args).unwrap() else {
            panic!("run");
        };
        assert_eq!(options.path_registrations, unregistered);
        assert_eq!(args, strings(&run_arguments));

        let test = parse_path_args(PathTool::Test, strings(&["a.bnt", "--work=~/work"])).unwrap();
        assert_eq!(
            test.path_registrations.work,
            Some(home_relative(&["work"], PathKind::Exact)),
        );
    }

    #[test]
    fn usage_errors_have_two_lines_and_exit_two() {
        let cases = [
            (
                vec!["server"],
                text::RESERVED_COMMAND.replace("{name}", "server"),
            ),
            (
                vec!["run", "--unknown", "a.bnt"],
                text::UNKNOWN_OPTION.replace("{name}", "--unknown"),
            ),
            (
                vec!["check", "--check", "a.bnt"],
                text::UNKNOWN_OPTION.replace("{name}", "--check"),
            ),
            (
                vec!["run", "--diagnostics=bad", "a.bnt"],
                text::BAD_VALUE
                    .replace("{name}", "--diagnostics")
                    .replace("{value}", "bad"),
            ),
            (
                vec!["run", "--max-call-stack=18014398509481984KiB", "a.bnt"],
                text::BAD_VALUE
                    .replace("{name}", "--max-call-stack")
                    .replace("{value}", "18014398509481984KiB"),
            ),
            (
                vec![
                    "run",
                    "--max-call-stack=1MiB",
                    "--max-call-stack=2MiB",
                    "a.bnt",
                ],
                text::DUPLICATE_OPTION.replace("{name}", "--max-call-stack"),
            ),
            (
                vec!["check", "--deny-warnings", "--deny-warnings", "a.bnt"],
                text::DUPLICATE_OPTION.replace("{name}", "--deny-warnings"),
            ),
            (vec!["run"], text::MISSING_SCRIPT.to_owned()),
            (vec![], text::MISSING_COMMAND.to_owned()),
            (
                vec!["check", "a.bnt", "extra"],
                text::EXTRA_ARGUMENT.replace("{value}", "extra"),
            ),
        ];
        for (args, detail) in cases {
            assert_eq!(parse_args(strings(&args)).unwrap_err(), detail);
            let (exit, out, err) = call(strings(&args), ExecMode::Direct, DevPanic::None);
            assert_eq!(exit, EXIT_CHECK);
            assert!(out.is_empty());
            assert_eq!(
                err,
                format!(
                    "{}\n{}\n",
                    text::USAGE_ERROR.replace("{detail}", &detail),
                    text::SEE_HELP
                )
            );
        }
    }

    // 機能 bundled-licenses を付けたビルドでは一覧を埋め込むので、このテストは開発のビルドだけで行う。
    #[cfg(not(feature = "bundled-licenses"))]
    #[test]
    fn licenses_in_development_build_say_list_is_not_bundled() {
        // 開発のビルドは機能 bundled-licenses を持たない（05-01「License notices」）
        let (exit, out, err) = call(strings(&["--licenses"]), ExecMode::Direct, DevPanic::None);
        assert_eq!(exit, EXIT_OK);
        assert!(err.is_empty());
        assert_eq!(
            out,
            format!(
                "{}{}",
                tools::licenses::text::OWN_LICENSE,
                tools::licenses::text::NOT_BUNDLED
            )
        );
    }

    // 登録の解析だけが成功し、実行が登録なしのまま始まる退行を捕まえる
    // （設計書 02-09「Fixing path bases and preparing execution」）。
    #[test]
    fn registered_run_input_preserves_entry_root_and_script_directory() {
        use std::os::unix::ffi::OsStringExt;

        let dir = Directory::new();
        let work = std::fs::canonicalize(dir.write("work/input", "")).unwrap();
        let path = dir.write(
            "main.bnt",
            &r#"
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.Process
import Benitoite.Unofficial.Scope
function main() -> Unit uses Process.Environment, Console.Write
 bind bases <- Process.pathBases()
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: "{work}/**", path: "WORK_INPUT")
 match checked with
 case Result.Ok(path) -> Console.writeLine(Scope.pathInValue(path: path))
 case Result.Error(_) -> Console.writeLine("outside")
 end match
end function
"#
            .replace("WORK_INPUT", work.to_str().unwrap()),
        );
        let option = format!("--work={}", work.parent().unwrap().display());
        let dangling = work.with_file_name("private-registration");
        std::os::unix::fs::symlink(work.with_file_name("missing"), &dangling).unwrap();
        for mode in [ExecMode::Direct, ExecMode::Request] {
            let args = script_args("run", &path, &[&option]);
            let (code, out, err) = call(args, mode, DevPanic::None);
            assert_eq!(code, EXIT_OK, "{err}");
            assert_eq!(out, format!("{}\n", work.display()));
            assert!(err.is_empty(), "{err}");

            let (code, out, err) = call(script_args("run", &path, &[]), mode, DevPanic::None);
            assert_eq!(code, EXIT_FAILURE);
            assert!(out.is_empty(), "{out}");
            assert!(
                err.contains("error[R0302]") && err.contains("{work}"),
                "{err}"
            );
        }
        for name in ["--work", "--tmp", "--secrets"] {
            let invalid = format!("{name}={}", dangling.display());
            let args = if name == "--work" {
                script_args("run", &path, &[&invalid])
            } else {
                script_args("run", &path, &[&option, &invalid])
            };
            let (code, out, err) = call(args, ExecMode::Direct, DevPanic::None);
            assert_eq!(code, EXIT_CHECK, "{err}");
            assert!(out.is_empty(), "{out}");
            assert!(
                err.starts_with(&format!("error: cannot resolve path for `{name}`: ")),
                "{err}"
            );
            assert!(
                !err.contains("private-registration") && !err.contains("R0302"),
                "{err}"
            );
        }
        let mut args = strings(&["run", &option]);
        args.push(OsString::from_vec(b"--secrets=/private-\xff".to_vec()));
        args.push(path.into_os_string());
        let (code, out, err) = call(args, ExecMode::Direct, DevPanic::None);
        assert_eq!(code, EXIT_CHECK, "{err}");
        assert!(out.is_empty(), "{out}");
        assert!(
            err.starts_with("error: invalid path for `--secrets`\n"),
            "{err}"
        );
        assert!(!err.contains("private-"), "{err}");

        // ソースにも型の誤りがあるとき、起動側の登録の誤りを先に報告する。
        let bad_source = dir.write(
            "bad.bnt",
            "function main() -> Unit\n  return 1\nend function\n\n@test\nfunction sample() -> Unit\n  return 1\nend function\n",
        );
        let invalid = format!("--secrets={}", dangling.display());
        for verb in ["run", "test"] {
            let (code, _, checked) = call(
                script_args(verb, &bad_source, &[]),
                ExecMode::Direct,
                DevPanic::None,
            );
            assert_eq!(code, EXIT_CHECK, "{verb}: {checked}");
            assert!(checked.contains("error[E"), "{verb}: {checked}");
            let (code, out, err) = call(
                script_args(verb, &bad_source, &[&invalid]),
                ExecMode::Direct,
                DevPanic::None,
            );
            assert_eq!(code, EXIT_CHECK, "{verb}: {err}");
            assert!(out.is_empty(), "{verb}: {out}");
            assert!(
                err.starts_with("error: cannot resolve path for `--secrets`: "),
                "{verb}: {err}"
            );
            assert!(
                !err.contains("private-registration") && !err.contains("error[E"),
                "{verb}: {err}"
            );
        }
    }

    #[test]
    fn run_implicit_shebang_directory_and_request_execution() {
        let dir = Directory::new();
        let path = dir.write("hello.bnt", HELLO);
        let shebang = dir.write("shebang.bnt", &format!("#!/usr/bin/env benitoite\n{HELLO}"));
        dir.write(
            "Lib/Text.bnt",
            include_str!("../../testdata/modules/f18_directory/Lib/Text.bnt"),
        );
        dir.write(
            "main.bnt",
            include_str!("../../testdata/modules/f18_directory/main.bnt"),
        );
        for mode in [ExecMode::Direct, ExecMode::Request] {
            for args in [
                script_args("run", &path, &[]),
                vec![path.as_os_str().to_owned()],
                vec![shebang.as_os_str().to_owned()],
                script_args("run", &dir.0, &[]),
            ] {
                assert_eq!(
                    call(args, mode, DevPanic::None),
                    (EXIT_OK, "hello\n".into(), String::new())
                );
            }
        }
    }

    #[test]
    fn file_positions_check_errors_json_and_missing_main() {
        let dir = Directory::new();
        let bad = dir.write(
            "bad.bnt",
            "#!/usr/bin/env benitoite\nfunction main() -> Unit\n return \"bad\"\nend function\n",
        );
        for verb in ["run", "check"] {
            let (exit, out, err) = call(
                script_args(verb, &bad, &[]),
                ExecMode::Direct,
                DevPanic::None,
            );
            assert_eq!(exit, EXIT_CHECK);
            assert!(out.is_empty());
            assert!(err.contains("error[E0401]"), "{err}");
            assert!(err.contains(&format!("{}:3:", bad.display())), "{err}");
            assert!(err.contains(&format!("could not {verb}")), "{err}");
            let (exit, out, err) = call(
                script_args(verb, &bad, &["--diagnostics=json"]),
                ExecMode::Direct,
                DevPanic::None,
            );
            assert_eq!(exit, EXIT_CHECK);
            assert!(out.is_empty());
            assert_eq!(err.lines().count(), 1);
            assert!(err.starts_with("{\"kind\":\"check\""));
            assert!(err.ends_with("}\n"));
        }
        let empty = Directory::new();
        let (exit, out, err) = call(
            script_args("run", &empty.0, &["--diagnostics=json"]),
            ExecMode::Direct,
            DevPanic::None,
        );
        assert_eq!(exit, EXIT_CHECK);
        assert!(out.is_empty());
        assert_eq!(
            err,
            format!(
                "{}\n{}\n",
                text::USAGE_ERROR.replace(
                    "{detail}",
                    &text::NO_MAIN_FILE.replace("{dir}", &empty.0.display().to_string())
                ),
                text::SEE_HELP
            )
        );
        dir.write(
            "main.bnt",
            "function main() -> Unit\n\n return \"bad\"\nend function\n",
        );
        let (exit, _, err) = call(
            script_args("check", &dir.0, &[]),
            ExecMode::Direct,
            DevPanic::None,
        );
        assert_eq!(exit, EXIT_CHECK);
        assert!(err.contains(&format!("{}/main.bnt:3:", dir.0.display())));
    }

    #[test]
    fn warnings_are_reported_before_execution_and_deny_prevents_it() {
        let dir = Directory::new();
        let source = HELLO.replace("function main()", "@deprecated(\"old\")\nfunction old() -> String\n return \"hello\"\nend function\nfunction main()").replace("Console.writeLine(\"hello\")", "Console.writeLine(old())");
        let path = dir.write("warnings.bnt", &source);
        for verb in ["check", "run"] {
            for deny in [false, true] {
                let options = if deny {
                    vec!["--deny-warnings"]
                } else {
                    vec![]
                };
                let (exit, out, err) = call(
                    script_args(verb, &path, &options),
                    ExecMode::Direct,
                    DevPanic::None,
                );
                assert_eq!(exit, if deny { EXIT_CHECK } else { EXIT_OK }, "{err}");
                assert_eq!(
                    out,
                    if !deny && verb == "run" {
                        "hello\n"
                    } else {
                        ""
                    }
                );
                assert!(
                    err.contains(if deny {
                        "error[W0301]"
                    } else {
                        "warning[W0301]"
                    }),
                    "{err}"
                );
                if deny {
                    assert!(err.contains("--deny-warnings"));
                }
            }
        }
    }

    #[test]
    fn main_result_runtime_error_and_panic_exit_states() {
        let dir = Directory::new();
        for (name, source, exit, needle) in [
            (
                "result",
                "function main() -> Result[Unit, String]\n return Result.Error(\"bad\")\nend function\n",
                EXIT_FAILURE,
                "bad\n",
            ),
            (
                "division",
                "function main() -> Unit\n bind _ <- 1 div 0\nend function\n",
                EXIT_FAILURE,
                "R0101",
            ),
        ] {
            let path = dir.write(&format!("{name}.bnt"), source);
            for options in [vec![], vec!["--diagnostics=json"]] {
                let (actual, out, err) = call(
                    script_args("run", &path, &options),
                    ExecMode::Direct,
                    DevPanic::None,
                );
                assert_eq!(actual, exit, "{err}");
                assert!(out.is_empty());
                assert!(err.contains(needle), "{err}");
                if name == "result" {
                    assert_eq!(err, "bad\n");
                }
            }
        }
        let path = dir.write("hello.bnt", HELLO);
        for (panic, expected_out) in [(DevPanic::Check, ""), (DevPanic::Run, "hello\n")] {
            let (exit, out, err) = call(script_args("run", &path, &[]), ExecMode::Direct, panic);
            assert_eq!(exit, EXIT_INTERNAL);
            assert_eq!(out, expected_out);
            assert!(err.contains("internal error"), "{err}");
        }
    }

    #[test]
    fn prelude_source_errors_are_internal_and_user_errors_are_check_failures() {
        // check_files では埋め込んだソースを差し替えられないので、判定を直接呼ぶ。
        let mut table = SourceTable::new();
        let user = table.add(benitoite_core::base::Source::new(
            "user.bnt".into(),
            SourceKind::User,
            b"bad".to_vec(),
        ));
        let prelude = table.add(benitoite_core::base::Source::new(
            "<benitoite>/Bad.bnt".into(),
            SourceKind::Prelude,
            b"bad".to_vec(),
        ));
        let mut result = CheckResult {
            sources: Arc::new(table),
            entry: Some(user),
            interval_analysis: Default::default(),
            proof_steps: Default::default(),
            limits: None,
            typecheck_started: false,
            program: None,
            ide: None,
            diagnostics: vec![
                benitoite_core::diag::DiagBuilder::new(benitoite_core::diag::DiagCode::E0301)
                    .arg("name", "bad")
                    .primary(benitoite_core::base::Span {
                        file: user,
                        start: benitoite_core::base::BytePos(0),
                        end: benitoite_core::base::BytePos(3),
                    })
                    .build(),
            ],
        };
        assert!(prelude_error(&result).is_none());
        for format in [DiagFormat::Text, DiagFormat::Json] {
            let (env, _, err) = captured();
            assert_eq!(
                report_check(&result, &env, format, Verb::Check, "user.bnt"),
                Some(EXIT_CHECK)
            );
            result.diagnostics.push(
                benitoite_core::diag::DiagBuilder::new(benitoite_core::diag::DiagCode::E0301)
                    .arg("name", "bad")
                    .primary(benitoite_core::base::Span {
                        file: prelude,
                        start: benitoite_core::base::BytePos(0),
                        end: benitoite_core::base::BytePos(3),
                    })
                    .build(),
            );
            assert_eq!(
                prelude_error(&result)
                    .unwrap()
                    .primary
                    .as_ref()
                    .unwrap()
                    .span
                    .file,
                prelude
            );
            let (env, _, internal) = captured();
            assert_eq!(
                report_check(&result, &env, format, Verb::Check, "user.bnt"),
                Some(EXIT_INTERNAL)
            );
            let internal = String::from_utf8(internal.lock().unwrap().clone()).unwrap();
            assert!(internal.contains("internal"));
            assert!(internal.contains("check"));
            assert!(internal.contains("<benitoite>"));
            assert!(!err.lock().unwrap().is_empty());
            result.diagnostics.pop();
        }
    }

    #[cfg(unix)]
    #[test]
    fn invalid_utf8_script_argument_reports_r0301_without_running() {
        use std::os::unix::ffi::OsStringExt;
        let dir = Directory::new();
        let path = dir.write("hello.bnt", HELLO);
        let mut args = script_args("run", &path, &[]);
        args.extend([OsString::from("good"), OsString::from_vec(vec![255])]);
        let (exit, out, err) = call(args, ExecMode::Direct, DevPanic::None);
        assert_eq!(exit, EXIT_FAILURE);
        assert!(out.is_empty());
        assert!(err.contains("R0301"));
        assert!(err.contains("argument 2"));
    }

    #[test]
    fn codegen_limit_is_a_run_error_but_check_succeeds() {
        let dir = Directory::new();
        // 原型の中の定数の上限の近くまで並べる。
        // 引数を一つ混ぜ、リスト全体を単一の定数へ畳ませない。
        let mut source = String::from("function many(x: Integer) -> Unit\n");
        // 一つのリストと文の数をそれぞれ抑え、構文の入れ子の上限ではなく定数の上限へ届かせる。
        for start in (0..65537).step_by(256) {
            source.push_str(" bind _ <- [x");
            for index in start..(start + 256).min(65537) {
                source.push_str(&format!(", {index}"));
            }
            source.push_str("]\n");
        }
        source.push_str("end function\nfunction main() -> Unit\nend function\n");
        let path = dir.write("limit.bnt", &source);
        let (exit, out, err) = call(
            script_args("check", &path, &[]),
            ExecMode::Direct,
            DevPanic::None,
        );
        assert_eq!(exit, EXIT_OK, "{}", err.lines().next().unwrap_or(""));
        assert!(out.is_empty());
        assert!(err.is_empty());
        let (exit, out, err) = call(
            script_args("run", &path, &[]),
            ExecMode::Direct,
            DevPanic::None,
        );
        assert_eq!(exit, EXIT_CHECK, "{err}");
        assert!(out.is_empty());
        assert!(err.contains("L0102"), "{err}");
        assert!(
            err.lines()
                .last()
                .unwrap()
                .ends_with("due to 1 previous error"),
            "{err}"
        );
    }
}
