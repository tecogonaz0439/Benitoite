//! `test` と `fmt` のコマンドラインの解釈（設計書 06-01「`test` command line (first release)」
//! 「`fmt` command line (first release)」「Options」）。

use std::num::NonZeroU64;
use std::path::PathBuf;

use crate::cli::DiagFormat;
use crate::cli::registration::RegistrationOption;
use benitoite_vm::runtime::run::PathRegistrations;
use benitoite_vm::runtime::sched::parts::HttpProxy;

/// パスを受け取る補助のコマンド（設計書 06-01「Subcommand behavior」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PathTool {
    Test,
    Fmt,
}

/// 解釈した `test`・`fmt` のコマンドライン。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PathArgs {
    pub diagnostics: DiagFormat,
    /// 非実行の検査を単一 JSON で報告する（`test` だけ）
    pub report: Option<crate::cli::ReportFormat>,
    /// 実行前に照合する原子的なエフェクトの上限（`test` だけ）
    pub allow_effects: Option<crate::cli::EffectLimit>,
    /// `--max-call-stack` の値（バイト。`test` だけ）。指定がなければ `None`
    pub max_call_stack: Option<u64>,
    /// 明示した上限の字面。バイト数が既定と同じ場合も保持する（`test` だけ）。
    pub max_call_stack_text: Option<String>,
    /// 明示した `--proof-steps` の検証済みの値（`test` だけ）。
    pub proof_steps: Option<NonZeroU64>,
    /// 実行時の起点に対する、字句を検証済みの登録（実行する `test` だけ）。
    pub path_registrations: PathRegistrations,
    /// 実行前の確認の形式。指定がなければ出力しない（実行する `test` だけ）。
    pub preflight: Option<crate::cli::PreflightFormat>,
    /// `--deny-warnings`（`test` だけ）
    pub deny_warnings: bool,
    /// `--check`（`test` は非実行の検査、`fmt` は変更の有無の確認）
    pub check: bool,
    /// `--doc`（test だけ）。
    pub doc: bool,
    /// `--root=<dir>`（test だけ）。一つのファイルを、この根の下のプロジェクトの入口として読む
    /// （設計書 06-01「Specifying directories (first release)」）。
    pub root: Option<PathBuf>,
    /// `--http-proxy=<URL>`（実行する test だけ）。HTTP のクライアントの接続をこのプロキシに必ず通す
    /// （設計書 06-01「Options」、03-09「Client」）。
    pub http_proxy: Option<HttpProxy>,
    /// 実行する test の `--profiler-` のオプション。組み合わせまで確かめた指定で、
    /// `--profiler-output` が無ければ `None`（設計書 06-01「Profiler options」）。
    pub profiler: Option<crate::cli::profiler::Profiler>,
    /// 与えた順のパス（一つ以上）
    pub paths: Vec<PathBuf>,
}

/// 使い方の誤りの文（設計書 02-10「Message language」）。ほかの誤りの文は `cli::text` を使う。
pub mod text {
    /// 報告は非実行の検査でだけ受ける
    pub const REPORT_REQUIRES_CHECK: &str = "`--report=json` requires `test --check`";
    /// パスが一つもない
    pub const MISSING_PATH: &str = "missing path";
    /// そのサブコマンドが受け付けないオプション。`{name}` はオプション、`{command}` はサブコマンドの名前
    pub const OPTION_NOT_FOR_COMMAND: &str = "option `{name}` is not accepted by `{command}`";
    /// テストを実行するときだけ意味を持つオプション
    pub const OPTION_NOT_FOR_CHECK: &str = "option `{name}` is not accepted with `test --check`";
}

use std::ffi::OsString;
use std::path::Path;

use crate::cli::parse_size;
use crate::cli::text as cli_text;

/// `benitoite test|fmt` の後の引数を解釈する。
/// 使い方の誤りは、`cli::text::USAGE_ERROR` の `{detail}` に埋める 1 行を返す。
pub fn parse_path_args(tool: PathTool, args: Vec<OsString>) -> Result<PathArgs, String> {
    if tool == PathTool::Test {
        // WasmOptions を返さない入口では、指定を受け付けて捨てない。
        return parse_test_options(args, false)
            .map(|(parsed, _)| parsed)
            .map_err(|error| error.detail);
    }
    let mut parsed = PathArgs {
        diagnostics: DiagFormat::Text,
        report: None,
        allow_effects: None,
        max_call_stack: None,
        max_call_stack_text: None,
        proof_steps: None,
        path_registrations: PathRegistrations::default(),
        preflight: None,
        deny_warnings: false,
        check: false,
        doc: false,
        root: None,
        http_proxy: None,
        paths: Vec::new(),
        profiler: None,
    };
    let mut seen: Vec<String> = Vec::new();
    for arg in args {
        let value = arg.to_string_lossy().into_owned();
        // `-` で始まる引数はすべてオプションとして読む（設計書 06-01「Command-line forms」）。
        if !value.starts_with('-') {
            parsed.paths.push(PathBuf::from(arg));
            continue;
        }
        let (name, setting) = value
            .split_once('=')
            .map_or((value.as_str(), None), |(n, v)| (n, Some(v)));
        let accepted = ["--diagnostics", "--check"];
        if !accepted.contains(&name) {
            return Err(
                if matches!(
                    name,
                    "--diagnostics"
                        | "--max-call-stack"
                        | "--deny-warnings"
                        | "--check"
                        | "--doc"
                        | "--report"
                        | "--allow-effects"
                        | "--proof-steps"
                        | "--preflight"
                        | "--root"
                        | "--http-proxy"
                ) || RegistrationOption::from_name(name).is_some()
                    || crate::cli::profiler::is_option(name)
                {
                    text::OPTION_NOT_FOR_COMMAND
                        .replace("{name}", name)
                        .replace("{command}", "fmt")
                } else {
                    cli_text::UNKNOWN_OPTION.replace("{name}", crate::cli::usage_argument(&value))
                },
            );
        }
        if seen.iter().any(|s| s == name) {
            return Err(cli_text::DUPLICATE_OPTION.replace("{name}", name));
        }
        seen.push(name.to_owned());
        match (name, setting) {
            ("--diagnostics", Some("text")) => parsed.diagnostics = DiagFormat::Text,
            ("--diagnostics", Some("json")) => parsed.diagnostics = DiagFormat::Json,
            ("--check", None) => parsed.check = true,
            _ => {
                return Err(cli_text::BAD_VALUE
                    .replace("{name}", name)
                    .replace("{value}", setting.unwrap_or("")));
            }
        }
    }
    if parsed.paths.is_empty() {
        return Err(text::MISSING_PATH.to_owned());
    }
    Ok(parsed)
}

/// ディレクトリの下のすべての `.bnt` のファイルを、パスの辞書順に並べて返す（06-01「Specifying directories (first release)」）。
/// シンボリックリンクは辿らず、返す並びにも含めない。読めないディレクトリがあれば、そのパスと理由を返す。
pub fn bnt_files(dir: &Path) -> Result<Vec<PathBuf>, (PathBuf, std::io::Error)> {
    collect_bnt_files(dir, PathTool::Fmt).map(|files| files.paths)
}

pub(super) struct BntFiles {
    pub(super) paths: Vec<PathBuf>,
    pub(super) root_has_config: bool,
    /// 辿らずに読み飛ばしたシンボリックリンク（名前が `.bnt` で終わるリンクと、ディレクトリを指すリンク）。
    /// `test` と `fmt` は使わず、集めるファイルを変えない。`ide` が読み飛ばしたファイルとして示す
    pub(super) skipped_links: Vec<PathBuf>,
}

/// テストでは下位のパッケージと設定ファイルを除き、整形ではすべて集める。
pub(super) fn collect_bnt_files(
    root: &Path,
    tool: PathTool,
) -> Result<BntFiles, (PathBuf, std::io::Error)> {
    // 深いディレクトリでも Rust のスタックを増やさない（AGENTS.md「再帰の深さ」）。
    let mut files = BntFiles {
        paths: Vec::new(),
        root_has_config: false,
        skipped_links: Vec::new(),
    };
    let mut pending = vec![root.to_path_buf()];
    while let Some(current) = pending.pop() {
        let entries = std::fs::read_dir(&current).map_err(|error| (current.clone(), error))?;
        let mut children = Vec::new();
        let mut links = Vec::new();
        let mut package = false;
        for entry in entries {
            let entry = entry.map_err(|error| (current.clone(), error))?;
            let path = entry.path();
            // リンクは辿らず集めない。設定の有無の判定にはリンクの項目も使う（設計書 06-01）。
            let kind = entry.file_type().map_err(|error| (path.clone(), error))?;
            let config = tool == PathTool::Test
                && entry.file_name() == benitoite_core::modules::package::CONFIG_NAME;
            if config && current == root {
                // 入口側の設定ファイルは入口ではない。空の収集でも検査するため、名前の一致を残す
                // （設計書 06-09「Settings file checking」「Handling of `test` and `fmt`」）。
                files.root_has_config = true;
            } else if config && !kind.is_dir() {
                package = true;
            }
            let bnt = path.extension().is_some_and(|ext| ext == "bnt");
            if kind.is_dir() {
                children.push((path, true));
            } else if kind.is_file() && bnt && !config {
                children.push((path, false));
            } else if kind.is_symlink()
                && !config
                && (bnt || std::fs::metadata(&path).is_ok_and(|target| target.is_dir()))
            {
                links.push(path);
            }
        }
        if package {
            continue;
        }
        files.skipped_links.append(&mut links);
        for (path, is_dir) in children {
            if is_dir {
                pending.push(path);
            } else {
                files.paths.push(path);
            }
        }
    }
    files.paths.sort();
    files.skipped_links.sort();
    Ok(files)
}

#[cfg(test)]
mod tests;

/// 誤りの後も走査して認識した報告モードと指定パス。
pub(in crate::cli) struct TestParseError {
    pub detail: String,
    pub report: Option<crate::cli::ReportFormat>,
    pub doc: bool,
    pub paths: Vec<PathBuf>,
}

/// 全オプションの範囲を走査してから報告の形式を確定する。
pub(in crate::cli) fn parse_test_invocation(
    args: Vec<OsString>,
) -> Result<(PathArgs, crate::cli::WasmOptions), TestParseError> {
    parse_test_options(args, true)
}

fn parse_test_options(
    args: Vec<OsString>,
    accept_wasm: bool,
) -> Result<(PathArgs, crate::cli::WasmOptions), TestParseError> {
    let mut parsed = PathArgs {
        diagnostics: DiagFormat::Text,
        report: None,
        allow_effects: None,
        max_call_stack: None,
        max_call_stack_text: None,
        proof_steps: None,
        path_registrations: PathRegistrations::default(),
        preflight: None,
        deny_warnings: false,
        check: false,
        doc: false,
        root: None,
        http_proxy: None,
        paths: Vec::new(),
        profiler: None,
    };
    let mut wasm = crate::cli::WasmOptions::default();
    let mut profiling = crate::cli::profiler::ProfilerArgs::default();
    let mut seen = std::collections::BTreeSet::new();
    let mut detail = None;
    let mut report = None;
    let mut remaining = args.into_iter();
    while let Some(arg) = remaining.next() {
        let value = arg.to_string_lossy();
        if !value.starts_with('-') {
            parsed.paths.push(PathBuf::from(arg));
            continue;
        }
        let (name, setting) = value
            .split_once('=')
            .map_or((value.as_ref(), None), |(n, v)| (n, Some(v)));
        let separate = if setting.is_none() && crate::cli::takes_option_value(name) {
            remaining.next()
        } else {
            None
        };
        if name == "--report" && setting == Some("json") {
            report = Some(crate::cli::ReportFormat::Json);
        }
        let result = (|| {
            if let Some(registration) = RegistrationOption::from_name(name) {
                // `--check` が後ろにあっても、指定された登録を記録しておく
                // （設計書 06-01「Options」）。
                seen.insert(name.to_owned());
                return registration.parse(&arg, &mut parsed.path_registrations);
            }
            if !matches!(
                name,
                "--diagnostics"
                    | "--report"
                    | "--max-call-stack"
                    | "--deny-warnings"
                    | "--check"
                    | "--doc"
                    | "--allow-effects"
                    | "--proof-steps"
                    | "--preflight"
                    | "--root"
                    | "--http-proxy"
            ) && !(accept_wasm && crate::cli::WasmOptions::accepts(name))
                && !crate::cli::profiler::is_option(name)
            {
                return Err(
                    cli_text::UNKNOWN_OPTION.replace("{name}", crate::cli::usage_argument(&value))
                );
            }
            if !seen.insert(name.to_owned()) {
                return Err(cli_text::DUPLICATE_OPTION.replace("{name}", name));
            }
            if crate::cli::WasmOptions::accepts(name) {
                return wasm.parse(name, setting);
            }
            if crate::cli::profiler::is_option(name) {
                return profiling.parse(name, setting);
            }
            match (name, setting) {
                ("--diagnostics", Some("text")) => parsed.diagnostics = DiagFormat::Text,
                ("--diagnostics", Some("json")) => parsed.diagnostics = DiagFormat::Json,
                ("--report", Some("json")) => parsed.report = Some(crate::cli::ReportFormat::Json),
                ("--preflight", setting) => {
                    parsed.preflight = Some(crate::cli::preflight::parse(setting)?);
                }
                ("--proof-steps", setting) => {
                    parsed.proof_steps = Some(crate::cli::parse_proof_steps_option(setting)?);
                }
                ("--max-call-stack", Some(size)) => {
                    let bytes = parse_size(size).ok_or_else(|| {
                        cli_text::BAD_VALUE
                            .replace("{name}", name)
                            .replace("{value}", size)
                    })?;
                    parsed.max_call_stack = Some(bytes);
                    parsed.max_call_stack_text = Some(size.to_owned());
                }
                ("--deny-warnings", None) => parsed.deny_warnings = true,
                ("--root", Some(root)) if !root.is_empty() => {
                    parsed.root = Some(PathBuf::from(root));
                }
                ("--http-proxy", setting) => {
                    let value = setting
                        .ok_or_else(|| cli_text::MISSING_OPTION_VALUE.replace("{name}", name))?;
                    parsed.http_proxy = Some(
                        crate::cli::http_proxy::parse(value)
                            .map_err(|()| cli_text::INVALID_HTTP_PROXY.to_owned())?,
                    );
                }
                ("--check", None) => parsed.check = true,
                ("--doc", None) => parsed.doc = true,
                ("--allow-effects", setting) => {
                    let separate = separate
                        .as_ref()
                        .filter(|value| crate::cli::is_separate_option_value(value))
                        .map(|value| value.to_string_lossy());
                    let setting = setting
                        .or(separate.as_deref())
                        .ok_or_else(|| cli_text::MISSING_OPTION_VALUE.replace("{name}", name))?;
                    parsed.allow_effects = Some(crate::cli::effect_limit::parse(setting)?);
                }
                _ => {
                    return Err(cli_text::BAD_VALUE
                        .replace("{name}", name)
                        .replace("{value}", setting.unwrap_or("")));
                }
            }
            Ok(())
        })();
        if let Err(error) = result {
            detail.get_or_insert(error);
        }
    }
    if parsed.report.is_some() && !parsed.check {
        detail.get_or_insert_with(|| text::REPORT_REQUIRES_CHECK.into());
    }
    if parsed.report.is_some()
        && seen.contains("--diagnostics")
        && parsed.diagnostics == DiagFormat::Text
    {
        detail.get_or_insert_with(|| cli_text::REPORT_TEXT_DIAGNOSTICS.into());
    }
    if parsed.check {
        let execution = if parsed.max_call_stack.is_some() {
            Some("--max-call-stack")
        } else {
            seen.iter()
                .find(|name| crate::cli::WasmOptions::accepts(name))
                .map(String::as_str)
        };
        if let Some(name) = execution {
            detail.get_or_insert_with(|| text::OPTION_NOT_FOR_CHECK.replace("{name}", name));
        }
        if seen.contains("--allow-effects") {
            detail.get_or_insert_with(|| {
                text::OPTION_NOT_FOR_CHECK.replace("{name}", "--allow-effects")
            });
        }
        if seen.contains("--preflight") {
            detail
                .get_or_insert_with(|| text::OPTION_NOT_FOR_CHECK.replace("{name}", "--preflight"));
        }
        if seen.contains("--http-proxy") {
            detail.get_or_insert_with(|| {
                text::OPTION_NOT_FOR_CHECK.replace("{name}", "--http-proxy")
            });
        }
        if let Some(name) = seen
            .iter()
            .find(|name| RegistrationOption::from_name(name).is_some())
        {
            detail.get_or_insert_with(|| text::OPTION_NOT_FOR_CHECK.replace("{name}", name));
        }
        // 既定の値を明示しても断る（設計書 06-01「`test` command line (first release)」）。
        if let Some(name) = crate::cli::profiler::NAMES
            .into_iter()
            .find(|name| seen.contains(*name))
        {
            detail.get_or_insert_with(|| text::OPTION_NOT_FOR_CHECK.replace("{name}", name));
        }
    } else {
        match profiling.finish(crate::cli::profiler::ProfiledCommand::Run) {
            Ok(profiler) => parsed.profiler = profiler,
            Err(error) => {
                detail.get_or_insert(error);
            }
        }
    }
    if parsed.paths.is_empty() {
        detail.get_or_insert_with(|| text::MISSING_PATH.into());
    }
    if let Some(detail) = detail {
        Err(TestParseError {
            detail,
            report,
            doc: parsed.doc,
            paths: parsed.paths,
        })
    } else {
        Ok((parsed, wasm))
    }
}
