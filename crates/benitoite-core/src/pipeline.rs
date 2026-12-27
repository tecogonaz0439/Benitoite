//! 段をつなぐ公開の関数（設計書 02-01「Data between stages」「Checking and execution paths」「Stage progression when errors are found」
//! 「Function calls and the language implementation stack」、02-11「Starting files and program loading」）。

use crate::diag::internal::{FaultThread, internal_diagnostic};
use crate::typeck::StdlibBodies;
use std::collections::BTreeMap;
use std::num::NonZeroU64;
use std::path::PathBuf;
use std::sync::Arc;

use crate::base::{FileId, ModuleId, SourceTable, Span};
use crate::diag::Diagnostic;
use crate::external_decl::ExternalChecker;
use crate::ir::InternalError;
use crate::modules::settings::{
    ExecutionLimitSource, ExecutionLimits, LimitOverrides, LoadedLimits, ResolvedFuelLimit,
    ResolvedSizeLimit, SizeLimitInput, size_override_diagnostics,
};
use crate::modules::{ModuleKind, ModuleTable};
use crate::proof::query::{LimitSource, StepLimit};
use crate::resolve::ResolveOutput;
use crate::syntax::ast::Module;
use crate::syntax::token::Comment;
use crate::typeck::TypeckOutput;

/// 検査のプロファイラの時計の口と、段と本体ごとの時間と歩数（設計書 02-05「Check profiling」）。
#[path = "pipeline/check_profile.rs"]
pub mod check_profile;
/// 本体を検査せず、生成道具へ宣言を渡す入口。
#[path = "pipeline/declarations.rs"]
pub mod declarations;
/// 値でない引数を文の位置へ出す段（設計書 02-05「Hoisting non-value arguments」）。
#[path = "pipeline/hoist.rs"]
pub mod hoist;
/// 篩の判定の上限と会計の集計。
#[path = "pipeline/proof_steps.rs"]
pub mod proof_steps;
#[path = "pipeline/source_location.rs"]
pub mod source_location;

/// 検査・脱糖・コンパイルの段を動かすスレッドのスタックの大きさ（64 MiB。02-01「Function calls and the language implementation stack」）。
pub const STAGE_STACK_BYTES: usize = 64 * 1024 * 1024;

/// ディレクトリを指定したときに実行を始めるファイルの名前（06-01「Specifying directories (first release)」）。
pub const ENTRY_FILE_NAME: &str = "main.bnt";

/// 検査の選択肢。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CheckOptions {
    /// `main` の有無と形を検査する。`check`・`run` で真、`test` で偽（設計書 02-01「Checking and execution paths」）
    pub require_main: bool,
    /// `--deny-warnings`（02-01「Stage progression when errors are found」）
    pub deny_warnings: bool,
}

/// 検査の選択肢と、解決に使う検証済みの CLI 指定。
pub struct CheckRequest<'a> {
    pub options: CheckOptions,
    pub limits: &'a LimitOverrides,
    pub proof_attempts: bool,
    pub capture_config: bool,
    pub external_checker: Option<&'a dyn ExternalChecker>,
    /// 検査のプロファイラの時計（設計書 02-05「Check profiling」）。`None` なら時計を読まない
    pub clock: Option<&'a dyn check_profile::CheckClock>,
    /// コードの探索の検査（`benitoite ide`）か。真なら、誤りで止まった段までの表を
    /// `CheckResult::ide` に残す。`check`・`run`・`test` は偽にし、表を作る費用を払わない
    pub ide: bool,
    /// 外部の関数の照合を省くか。真なら、外部の関数があっても照合器を求めない。
    /// 照合を行わないことを明示した読み取りの検査だけが使う
    pub skip_external_check: bool,
}

impl<'a> CheckRequest<'a> {
    /// CLI 指定を持たない入口では、設定と既定値から解決する。
    pub fn without_overrides(options: CheckOptions) -> Self {
        static NO_OVERRIDES: LimitOverrides = LimitOverrides {
            proof_steps: None,
            max_call_stack: None,
            wasm_memory: None,
            wasm_fuel: None,
            wasm_transfer: None,
        };
        Self {
            options,
            limits: &NO_OVERRIDES,
            proof_attempts: false,
            capture_config: false,
            external_checker: None,
            clock: None,
            ide: false,
            skip_external_check: false,
        }
    }
}

/// 入口と依存に分けた証明の上限。依存の本体をパッケージ名で照合しないため、設定の ID を残す。
#[doc(hidden)]
pub struct ProofLimits {
    pub entry: StepLimit,
    pub(crate) dependencies: BTreeMap<ModuleId, StepLimit>,
    pub(crate) dependency_owners: BTreeMap<ModuleId, ModuleId>,
}

/// 読み込みに成功した設定と検証済みの CLI 指定から、実行と証明の上限を解決する。
#[doc(hidden)]
pub fn resolve_limits(
    loaded: &LoadedLimits,
    cli: &LimitOverrides,
) -> (ExecutionLimits, ProofLimits) {
    let entry = &loaded.entry;
    let wasm = crate::external_decl::Limits::default();
    let wasm_fuel = match execution_override(cli.wasm_fuel.as_ref(), entry.wasm_fuel.as_ref()) {
        Some((fuel, source)) => ResolvedFuelLimit {
            value: fuel.get(),
            source,
        },
        None => ResolvedFuelLimit {
            value: wasm.fuel(),
            source: ExecutionLimitSource::Default,
        },
    };
    let execution = ExecutionLimits {
        max_call_stack: resolve_size(
            cli.max_call_stack.as_ref(),
            entry.max_call_stack.as_ref(),
            crate::base::limits::DEFAULT_MAX_CALL_STACK,
        ),
        wasm_memory: resolve_size(
            cli.wasm_memory.as_ref(),
            entry.wasm_memory.as_ref(),
            wasm.memory(),
        ),
        wasm_fuel,
        wasm_transfer: resolve_size(
            cli.wasm_transfer.as_ref(),
            entry.wasm_transfer.as_ref(),
            wasm.transfer(),
        ),
    };
    let cli_or_default = proof_limit(
        cli.proof_steps,
        LimitSource::CommandLine,
        StepLimit::default_limit(),
    );
    let entry = match cli.proof_steps {
        Some(_) => cli_or_default,
        None => proof_limit(entry.proof_steps, LimitSource::EntryPackage, cli_or_default),
    };
    // 依存自身の未指定には CLI または既定値を使う。入口の設定を依存の設定として扱わない
    // （設計書 02-04「Module table」）。
    let dependencies = loaded
        .dependencies
        .iter()
        .map(|(&owner, overrides)| {
            (
                owner,
                proof_limit(
                    overrides.proof_steps,
                    LimitSource::DependencyPackage,
                    cli_or_default,
                ),
            )
        })
        .collect();
    (
        execution,
        ProofLimits {
            entry,
            dependencies,
            dependency_owners: loaded.dependency_owners.clone(),
        },
    )
}

fn proof_limit(input: Option<NonZeroU64>, source: LimitSource, inherited: StepLimit) -> StepLimit {
    match input {
        Some(value) => StepLimit {
            value: value.get(),
            source,
        },
        None => inherited,
    }
}

/// 本体の所属から上限を引く。依存の設定の不在と鍵の未指定を区別する
/// （設計書 02-04「Module table」、02-05「Decision limits and steps accounting」）。
pub(crate) fn proof_limit_for_module(
    limits: &ProofLimits,
    modules: &ModuleTable,
    module: ModuleId,
) -> Result<StepLimit, InternalError> {
    let error = |message| InternalError {
        stage: "check",
        message,
    };
    match modules.get(module).map(|info| info.kind) {
        Some(ModuleKind::Entry | ModuleKind::User) => Ok(limits.entry),
        Some(ModuleKind::Prelude | ModuleKind::Stdlib) => Ok(StepLimit::default_limit()),
        Some(ModuleKind::Package) => {
            let owner = limits.dependency_owners.get(&module).ok_or_else(|| {
                error(format!(
                    "proof budget owner is missing for module {module:?}"
                ))
            })?;
            if !matches!(
                modules.get(*owner).map(|info| info.kind),
                Some(ModuleKind::PackageConfig)
            ) {
                return Err(error(format!(
                    "proof budget owner {owner:?} is not a dependency configuration"
                )));
            }
            limits.dependencies.get(owner).copied().ok_or_else(|| {
                error(format!(
                    "proof budget is missing for dependency configuration {owner:?}"
                ))
            })
        }
        Some(ModuleKind::Config | ModuleKind::PackageConfig) => Err(error(format!(
            "configuration module {module:?} cannot own a body"
        ))),
        None => Err(error(format!("body module {module:?} is missing"))),
    }
}

fn execution_override<'a, T>(
    cli: Option<&'a T>,
    entry: Option<&'a T>,
) -> Option<(&'a T, ExecutionLimitSource)> {
    match (cli, entry) {
        (Some(value), _) => Some((value, ExecutionLimitSource::CommandLine)),
        (None, Some(value)) => Some((value, ExecutionLimitSource::EntryPackage)),
        (None, None) => None,
    }
}

fn resolve_size(
    cli: Option<&SizeLimitInput>,
    entry: Option<&SizeLimitInput>,
    default: u64,
) -> ResolvedSizeLimit {
    match execution_override(cli, entry) {
        Some((size, source)) => ResolvedSizeLimit {
            text: size.text.clone(),
            bytes: size.bytes.get(),
            source,
        },
        None => ResolvedSizeLimit {
            text: size_text(default),
            bytes: default,
            source: ExecutionLimitSource::Default,
        },
    }
}

// 既定値は CLI と同じ単位で、割り切れる最も大きい単位を使う
// （設計書 06-01「Options」）。
fn size_text(bytes: u64) -> String {
    const UNITS: [(u64, &str); 3] = [(1_073_741_824, "GiB"), (1_048_576, "MiB"), (1024, "KiB")];
    for (factor, unit) in UNITS {
        if bytes != 0
            && bytes.checked_rem(factor) == Some(0)
            && let Some(count) = bytes.checked_div(factor)
        {
            return format!("{count}{unit}");
        }
    }
    bytes.to_string()
}

/// 型検査までを誤りなく通ったプログラム。
#[derive(Debug)]
pub struct CheckedProgram {
    pub modules: ModuleTable,
    /// モジュールごとの AST。添字はモジュールの ID の値（設計書 02-04「Module table」）
    pub asts: Vec<Module>,
    /// モジュールごとのコメントの一覧（フォーマッタは使わない。フォーマッタは `lex` と `parse` を直接呼ぶ）
    pub comments: Vec<Vec<Comment>>,
    pub resolved: ResolveOutput,
    pub types: TypeckOutput,
}

/// 検査の結果。
#[derive(Debug)]
pub struct CheckResult {
    pub sources: Arc<SourceTable>,
    /// 実行を始めるファイルのファイル ID。読めなかったときは `None`
    pub entry: Option<FileId>,
    /// 誤りと警告。段の順に、同じ段の中ではファイル ID の順に、同じファイルの中ではソース上の位置の順に並べる
    /// （02-10「Text format」）。標準ライブラリのソースの中の警告は含めない（02-10「Handling warnings」）
    pub diagnostics: Vec<Diagnostic>,
    /// 誤りがなければ `Some`。`deny_warnings` のときは、警告もなければ `Some`
    pub program: Option<CheckedProgram>,
    /// 区間解析の範囲と件数。警告を誤りに昇格しても保持する。
    pub interval_analysis: crate::typeck::IntervalAnalysis,
    /// 篩の判定の上限と会計。区間解析の集計と同じく、誤りがあっても型検査まで進めば保持する。
    pub proof_steps: proof_steps::ProofStepsSummary,
    /// 読み込みに成功した入口の選択済みの実行上限。型検査の成功とは独立する。
    pub limits: Option<ExecutionLimits>,
    /// 空の集計と、型検査に届かなかったか会計を構築できなかった検査を区別する。
    pub typecheck_started: bool,
    /// コードの探索の検査（`CheckRequest::ide`）のときだけ `Some`。誤りの有無によらず、
    /// 進んだ段までの表を持つ。`program` の意味は変えない（誤りの無いプログラムだけが脱糖に進む）
    pub ide: Option<Box<IdeStages>>,
}

/// コードの探索の検査が、誤りで止まった段までに得た表（設計書 02-01「Stage progression when errors are found」）。
/// 誤りの無い検査では、表は `CheckResult::program` にあり、ここには段だけを残す。
#[derive(Debug)]
pub struct IdeStages {
    /// 検査が進んだ最後の段
    pub stage: crate::ide::Stage,
    /// 依存のハッシュの照合に失敗したので、入口の `import` を読まなかったか
    pub imports_skipped_for_hashes: bool,
    /// 入口の依存のうち読み込みに失敗した別名。この別名で始まる `import` は読まれない
    pub failed_dependency_aliases: std::collections::BTreeSet<String>,
    /// 依存のパッケージのファイル（設定のファイルとモジュールのファイル）のモジュールの ID → そのパッケージ。
    /// 依存のファイルの鍵を作るために読み込みの値を写す
    pub dependency_files: std::collections::BTreeMap<ModuleId, crate::modules::DependencyPackage>,
    /// 展開の前の索引。名前解決まで進んだときだけ `Some`（名前解決の誤りで止まったときも作る）
    pub index: Option<crate::ide::index::PreExpansionIndex>,
    /// 誤りがあったときの表。誤りが無ければ `None`（表は `CheckResult::program` にある）
    pub partial: Option<PartialProgram>,
}

/// 誤りで止まった検査の表。構文の誤りから回復した AST を含む。
/// 名前解決まで進まなければ `resolved` は `None`、型検査まで進まなければ `types` は `None`。
#[derive(Debug)]
pub struct PartialProgram {
    pub modules: ModuleTable,
    pub asts: Vec<Module>,
    pub comments: Vec<Vec<Comment>>,
    pub resolved: Option<ResolveOutput>,
    pub types: Option<TypeckOutput>,
}

impl CheckResult {
    /// 誤りの数（`--deny-warnings` で誤りにした警告を含む）。
    pub fn error_count(&self) -> usize {
        self.diagnostics.iter().filter(|d| d.is_error()).count()
    }

    pub fn warning_count(&self) -> usize {
        self.diagnostics.iter().filter(|d| d.is_warning()).count()
    }
}

/// コンパイルの失敗。
#[derive(Debug)]
pub enum CompileError {
    /// 処理系の制限（`L` のコード）。`run` は終了状態 2 で終える
    Limit(Vec<Diagnostic>),
    /// 処理系の不具合。`run` は終了状態 3 で終える
    Internal(InternalError),
}

use std::path::Path;

use crate::bytecode::program::CompiledProgram;
use crate::ir::core_ir::CoreProgram;
use crate::modules::{ConfigInput, EntryForm, EntrySpec, ModuleFs, load_program_with_config};

/// 実行を始めるファイルから、読み込み・字句解析・構文解析・名前解決・型検査（定数の評価を含む）を行う
/// （02-01「Checking and execution paths」の `check`）。標準ライブラリのソースは `prelude::STDLIB` から読み込みの段に渡す。
/// 段の中身は `STAGE_STACK_BYTES` のスタックを持つスレッドで行う（02-01「Function calls and the language implementation stack」）。そのスレッドの panic は段のスレッドの
/// 中で捕らえ、報告の種類が `Internal` の診断（段は `check`、スレッドは `Stage`）にして `diagnostics` に入れて返す。
///
/// 外部の関数の宣言は照合しない。先行する検査で誤りがなく外部宣言が残ると、処理系の不具合を示す `Internal` の診断を返す。
/// 照合する場合は [`check_with_externals`] を使う。
pub fn check(entry: &EntrySpec, fs: &(dyn ModuleFs + Sync), opts: CheckOptions) -> CheckResult {
    check_with_limits(entry, fs, opts, &LimitOverrides::default())
}

/// 指定されたサイズの字面とバイト数を検証し、入口の上限は設定ファイルや既定値より指定を優先して解決する。
///
/// 外部の関数の宣言は照合しない。先行する検査で誤りがなく外部宣言が残ると、処理系の不具合を示す `Internal` の診断を返す。
/// 照合する場合の公開の入口は [`check_with_externals`] であり、この入口の上限の上書きは受け取らない。
pub fn check_with_limits(
    entry: &EntrySpec,
    fs: &(dyn ModuleFs + Sync),
    opts: CheckOptions,
    cli: &LimitOverrides,
) -> CheckResult {
    check_with_optional_externals(entry, fs, opts, cli, None)
}

/// 型検査を通った外部宣言を、指定された部品で照合する。
pub fn check_with_externals(
    entry: &EntrySpec,
    fs: &(dyn ModuleFs + Sync),
    opts: CheckOptions,
    checker: &dyn ExternalChecker,
) -> CheckResult {
    check_with_optional_externals(entry, fs, opts, &LimitOverrides::default(), Some(checker))
}

fn check_with_optional_externals(
    entry: &EntrySpec,
    fs: &(dyn ModuleFs + Sync),
    opts: CheckOptions,
    cli: &LimitOverrides,
    external_checker: Option<&dyn ExternalChecker>,
) -> CheckResult {
    let diagnostics = size_override_diagnostics(cli);
    if !diagnostics.is_empty() {
        return CheckResult {
            sources: Arc::new(SourceTable::new()),
            entry: None,
            diagnostics,
            program: None,
            interval_analysis: Default::default(),
            proof_steps: Default::default(),
            limits: None,
            typecheck_started: false,
            ide: None,
        };
    }
    check_with_source_origin(
        entry,
        fs,
        CheckRequest {
            options: opts,
            limits: cli,
            external_checker,
            proof_attempts: false,
            capture_config: false,
            clock: None,
            ide: false,
            skip_external_check: false,
        },
        None,
        StdlibBodies::All,
    )
    .0
}

/// 標準ライブラリの到達可能な本体だけを調べる検査の対照。
/// CLI と違い、対照は検査報告を組み立てないので結果だけを返す
/// （設計書 02-05「Checking unit and procedure」）。
#[cfg(test)]
pub(crate) fn check_reachable(
    entry: &EntrySpec,
    fs: &(dyn ModuleFs + Sync),
    opts: CheckOptions,
) -> CheckResult {
    check_reachable_with_details(entry, fs, CheckRequest::without_overrides(opts)).0
}

/// CLI の検査報告へ依存の別名を渡し、test の静的な外部照合のコンパイル数を実行用と分ける
/// （設計書 06-01「Non-executing inspection report for main」、06-04「Non-executing test inspection」）。
pub fn check_reachable_with_details(
    entry: &EntrySpec,
    fs: &(dyn ModuleFs + Sync),
    request: CheckRequest<'_>,
) -> (CheckResult, CheckDetails) {
    check_with_details(entry, fs, request, None, StdlibBodies::Reachable)
}

/// doc の位置対応は型検査・定数評価より前に使う。実行用の値を後から修正しない
/// （設計書 02-04「Pre-expansion of source location expressions」）。
pub(crate) fn check_with_source_origin(
    entry: &EntrySpec,
    fs: &(dyn ModuleFs + Sync),
    request: CheckRequest<'_>,
    origin: Option<source_location::DocOrigin<'_>>,
    bodies: StdlibBodies,
) -> (CheckResult, u64) {
    let (result, details) = check_with_details(entry, fs, request, origin, bodies);
    (result, details.declaration_compilations)
}

/// AST を返さない検査報告とテストの実行器に必要な材料。
#[derive(Default)]
pub struct CheckDetails {
    pub declaration_compilations: u64,
    /// 型検査で拒否した場合も、依存と関数の帰属を示すために保持する。
    pub proof_step_aliases: proof_steps::ProofStepAliases,
    pub config_snapshot: Option<crate::modules::settings::ConfigSnapshot>,
    /// 時計を渡した検査の、段と本体ごとの時間と歩数（設計書 02-05「Check profiling」）。段のスレッドの panic で
    /// 検査が終わったときは `None`
    pub check_profile: Option<check_profile::CheckProfile>,
}

/// 文書例の元位置を扱う場合も、通常の入口と同じ証明の会計と別名を返す
/// （設計書 06-04「Doc examples」）。
pub fn check_with_details(
    entry: &EntrySpec,
    fs: &(dyn ModuleFs + Sync),
    request: CheckRequest<'_>,
    origin: Option<source_location::DocOrigin<'_>>,
    bodies: StdlibBodies,
) -> (CheckResult, CheckDetails) {
    let mut details = CheckDetails::default();
    let result = match on_large_stack(|| {
        crate::diag::panic::catch(|| {
            check_stages_counted(entry, fs, request, &mut details, origin, bodies)
        })
    }) {
        Ok(Ok(result)) => result,
        Ok(Err(panic)) => CheckResult {
            sources: Arc::new(SourceTable::new()),
            entry: None,
            diagnostics: vec![internal_diagnostic(
                "check",
                &panic.message,
                Some(&panic),
                FaultThread::Stage,
            )],
            interval_analysis: Default::default(),
            proof_steps: Default::default(),
            limits: None,
            typecheck_started: false,
            program: None,
            ide: None,
        },
        Err(error) => CheckResult {
            sources: Arc::new(SourceTable::new()),
            entry: None,
            diagnostics: vec![internal_diagnostic(
                "check",
                &error.to_string(),
                None,
                FaultThread::Stage,
            )],
            interval_analysis: Default::default(),
            proof_steps: Default::default(),
            limits: None,
            typecheck_started: false,
            program: None,
            ide: None,
        },
    };
    (result, details)
}

/// メモリ上のファイルを単体として検査する。`files` はパスと内容の組で、最初の要素が実行を始めるファイルである。
/// 相対パスのファイルは、メモリ上のモジュール探索に用いる仮の `/root` の下へ置く。表示名は渡されたパスとする。
///
/// 外部の関数の宣言は照合しない。先行する検査で誤りがなく外部宣言が残ると、処理系の不具合を示す `Internal` の診断を返す。
/// 照合する場合は [`check_files_with_externals`] を使う。
pub fn check_files(files: &[(&str, &[u8])], opts: CheckOptions) -> CheckResult {
    let (entry, fs) = memory_entry(files);
    check(&entry, &fs, opts)
}

/// メモリ上のファイルを単体として検査し、外部宣言を指定された部品で照合する。
pub fn check_files_with_externals(
    files: &[(&str, &[u8])],
    opts: CheckOptions,
    checker: &dyn ExternalChecker,
) -> CheckResult {
    let (entry, fs) = memory_entry(files);
    check_with_externals(&entry, &fs, opts, checker)
}

/// メモリ上のファイルをプロジェクトとして検査する。最初のファイルを入口とし、モジュール探索の仮のルートディレクトリ `/root` の設定だけを読む。
///
/// 外部の関数の宣言は照合しない。先行する検査で誤りがなく外部宣言が残ると、処理系の不具合を示す `Internal` の診断を返す。
/// 照合する場合は [`check_files_in_project_with_externals`] を使う。
pub fn check_files_in_project(files: &[(&str, &[u8])], opts: CheckOptions) -> CheckResult {
    let (entry, fs) = memory_entry_with_form(files, EntryForm::Project);
    check(&entry, &fs, opts)
}

/// メモリ上のファイルをプロジェクトとして検査し、外部宣言を指定された部品で照合する。
pub fn check_files_in_project_with_externals(
    files: &[(&str, &[u8])],
    opts: CheckOptions,
    checker: &dyn ExternalChecker,
) -> CheckResult {
    let (entry, fs) = memory_entry_with_form(files, EntryForm::Project);
    check_with_externals(&entry, &fs, opts, checker)
}

#[doc(hidden)]
pub fn memory_entry(files: &[(&str, &[u8])]) -> (EntrySpec, MemoryFs) {
    memory_entry_with_form(files, EntryForm::SingleFile)
}

#[doc(hidden)]
pub fn memory_entry_with_form(files: &[(&str, &[u8])], form: EntryForm) -> (EntrySpec, MemoryFs) {
    let root = PathBuf::from("/root");
    let fs = MemoryFs {
        files: files
            .iter()
            .map(|(path, bytes)| (root.join(path), bytes.to_vec()))
            .collect(),
    };
    let name = files.first().map_or(ENTRY_FILE_NAME, |(name, _)| *name);
    let requested = match form {
        EntryForm::SingleFile => PathBuf::from(name),
        EntryForm::Project => root.clone(),
    };
    (
        EntrySpec {
            path: root.join(name),
            display_name: name.to_owned(),
            root,
            requested,
            form,
        },
        fs,
    )
}

/// 段用のスレッドを作らず、呼び出し元のスレッドで検査する。スタックの消費を測る例
/// （`examples/stack_probe.rs`）のための入口である（設計書 02-01「Function calls and the language implementation stack」）。
///
/// 外部の関数の宣言は照合しない。先行する検査で誤りがなく外部宣言が残ると、処理系の不具合を示す `Internal` の診断を返す。
/// 照合する場合は、段用のスレッドを使う [`check_text_with_externals`] を使う。
#[doc(hidden)]
pub fn check_text_on_current_thread(name: &str, text: &[u8], opts: CheckOptions) -> CheckResult {
    let (entry, fs) = memory_entry(&[(name, text)]);
    check_stages(&entry, &fs, opts)
}

/// 一つのファイルだけからなるプログラムを検査する（`check_files` の略記。テストで使う）。`name` は表示名。
///
/// 外部の関数の宣言は照合しない。先行する検査で誤りがなく外部宣言が残ると、処理系の不具合を示す `Internal` の診断を返す。
/// 照合する場合は [`check_text_with_externals`] を使う。
pub fn check_text(name: &str, text: &[u8], opts: CheckOptions) -> CheckResult {
    check_files(&[(name, text)], opts)
}

/// 一つのソースを検査し、外部宣言を指定された部品で照合する。
pub fn check_text_with_externals(
    name: &str,
    text: &[u8],
    opts: CheckOptions,
    checker: &dyn ExternalChecker,
) -> CheckResult {
    check_files_with_externals(&[(name, text)], opts, checker)
}

/// 脱糖してコア IR を作る（設計書 02-06「Desugaring」）。`STAGE_STACK_BYTES` のスタックを持つスレッドで行う。
pub fn desugar_checked(checked: &CheckedProgram) -> Result<CoreProgram, InternalError> {
    on_large_stack(|| {
        crate::ir::desugar::desugar(
            &checked.modules,
            &checked.asts,
            &checked.resolved,
            &checked.types,
        )
    })
    .map_err(|error| InternalError {
        stage: "desugar",
        message: error.to_string(),
    })?
}

/// 判定の木への変換（設計書 02-06「Lowering to decision trees」）とコード生成（設計書 02-07「Code generation」）を行う。
/// `STAGE_STACK_BYTES` のスタックを持つスレッドで行う。
///
/// `narrowed` は型検査が篩で網羅と判定した `match` と `bind` の位置である
/// （`TypeckOutput::narrowed`）。判定の木への変換は、この位置の `match` だけに
/// 値の届かない枝を許す。
pub fn compile(
    core: &CoreProgram,
    sources: Arc<SourceTable>,
    narrowed: &std::collections::HashSet<Span>,
) -> Result<CompiledProgram, CompileError> {
    on_large_stack(|| {
        let lower =
            crate::ir::decision::lower_program_with(core, narrowed).map_err(
                |error| match error {
                    crate::ir::decision::LowerError::Limit(diags) => CompileError::Limit(diags),
                    crate::ir::decision::LowerError::Internal(error) => {
                        CompileError::Internal(error)
                    }
                },
            )?;
        crate::bytecode::codegen::codegen(&lower, sources).map_err(|error| match error {
            crate::bytecode::codegen::CodegenError::Limit(diags) => CompileError::Limit(diags),
            crate::bytecode::codegen::CodegenError::Internal(error) => {
                CompileError::Internal(error)
            }
        })
    })
    .map_err(|error| {
        CompileError::Internal(InternalError {
            stage: "codegen",
            message: error.to_string(),
        })
    })?
}

// 借用したファイルシステムも段に渡せるよう scoped thread を使う（設計書 02-01「Function calls and the language implementation stack」）。
pub fn on_large_stack<T: Send>(f: impl FnOnce() -> T + Send) -> std::io::Result<T> {
    std::thread::scope(|scope| {
        let handle = std::thread::Builder::new()
            .stack_size(STAGE_STACK_BYTES)
            .spawn_scoped(scope, f)?;
        match handle.join() {
            Ok(value) => Ok(value),
            Err(payload) => std::panic::resume_unwind(payload),
        }
    })
}

#[doc(hidden)]
pub fn check_stages(entry: &EntrySpec, fs: &dyn ModuleFs, opts: CheckOptions) -> CheckResult {
    check_stages_counted(
        entry,
        fs,
        CheckRequest::without_overrides(opts),
        &mut CheckDetails::default(),
        None,
        StdlibBodies::All,
    )
}

// 依存のパッケージのファイルごとに、そのパッケージを引く表（コードの探索の検査だけが作る）。
// 依存の設定のファイルは自身の ID で、依存のモジュールのファイルは持ち主の設定のファイルの ID で引く。
fn ide_dependency_files(
    loaded: &crate::modules::LoadOutput,
) -> std::collections::BTreeMap<ModuleId, crate::modules::DependencyPackage> {
    let mut files = loaded.dependency_packages.clone();
    for (module, owner) in &loaded.limits.dependency_owners {
        if let Some(package) = loaded.dependency_packages.get(owner) {
            files.insert(*module, package.clone());
        }
    }
    files
}

fn check_stages_counted(
    entry: &EntrySpec,
    fs: &dyn ModuleFs,
    request: CheckRequest<'_>,
    details: &mut CheckDetails,
    origin: Option<source_location::DocOrigin<'_>>,
    bodies: StdlibBodies,
) -> CheckResult {
    let CheckRequest {
        options: opts,
        limits: cli,
        proof_attempts,
        capture_config,
        external_checker,
        clock,
        ide,
        skip_external_check,
    } = request;
    // 時計を渡したときだけ、段と本体の境で時計を読む（設計書 02-05「Check profiling」）。
    let check_timer = clock.map(check_profile::CheckTimer::new);
    let timer = check_timer.as_ref();
    let mut profile_rows = None;
    let mut ids = crate::base::IdGen::new();
    let config = match origin {
        Some(origin) => ConfigInput::Replay(origin.configs),
        None if capture_config => ConfigInput::Capture,
        None => ConfigInput::Live,
    };
    let started = timer.map(check_profile::CheckTimer::now);
    let mut loaded = load_program_with_config(entry, crate::prelude::STDLIB, fs, &mut ids, config);
    if let (Some(timer), Some(started)) = (timer, started) {
        timer.stage(check_profile::CheckStage::Load, started);
    }
    details.config_snapshot = loaded.config_snapshot.take();
    let imports_skipped_for_hashes = loaded.imports_skipped_for_hashes;
    let mut failed_dependency_aliases = std::mem::take(&mut loaded.failed_dependency_aliases);
    let mut dependency_files = if ide {
        ide_dependency_files(&loaded)
    } else {
        std::collections::BTreeMap::new()
    };
    let hidden_warnings: std::collections::BTreeSet<_> = loaded
        .modules
        .iter()
        .filter(|module| {
            matches!(
                module.kind,
                crate::modules::ModuleKind::Package | crate::modules::ModuleKind::PackageConfig
            )
        })
        .map(|module| module.id.file())
        .collect();
    let sources = Arc::new(loaded.sources);
    let entry_file = sources
        .get(FileId(0))
        .filter(|s| s.kind() == crate::base::SourceKind::User)
        .map(|_| FileId(0));
    let mut result = CheckResult {
        sources,
        entry: entry_file,
        diagnostics: Vec::new(),
        interval_analysis: Default::default(),
        proof_steps: Default::default(),
        limits: None,
        typecheck_started: false,
        program: None,
        ide: None,
    };
    append_stage(&mut result, loaded.diagnostics, &hidden_warnings);
    // 段ごとに誤りで止まったときの表を、コードの探索の検査だけが受け取る。
    let mut stopped: Option<(
        crate::ide::Stage,
        Option<ResolveOutput>,
        Option<TypeckOutput>,
    )> = None;
    let mut index = None;
    if !result.diagnostics.iter().any(Diagnostic::is_error) {
        // 読み込みの誤りがあると設定表が不完全なため、成功時だけ選ぶ。
        // （設計書 02-01「Stage progression when errors are found」、02-05「Decision limits and steps accounting」）。
        let (execution, proof_limits) = resolve_limits(&loaded.limits, cli);
        result.limits = Some(execution);

        let started = timer.map(check_profile::CheckTimer::now);
        // コードの探索の検査だけが段ごとの参照の表を作る。表は名前解決の出力から取り出して索引に移すので、
        // 後の段と `program` の名前解決の出力は既定の道と同じになる。
        let mut resolved = if ide {
            crate::resolve::resolve_for_ide(
                &loaded.modules,
                &loaded.asts,
                &result.sources,
                &mut ids,
            )
        } else {
            crate::resolve::resolve(&loaded.modules, &loaded.asts, &result.sources, &mut ids)
        };
        let segment_refs = resolved.segment_refs.take().unwrap_or_default();
        append_stage(
            &mut result,
            std::mem::take(&mut resolved.diagnostics),
            &hidden_warnings,
        );
        // 名前解決の誤りで止まる検査も、名前解決の段の時間を持つ。後の二つの展開の時間は同じ段に足す。
        if let (Some(timer), Some(started)) = (timer, started) {
            timer.stage(check_profile::CheckStage::Resolve, started);
        }
        // 展開の前の索引は、コードの探索の検査だけが作る（`check`・`run`・`test` は費用を払わない）。
        // 名前解決の誤りで止まるときも作り、解決できた名前を位置で引けるようにする。
        if ide {
            index = Some(crate::ide::index::PreExpansionIndex::before_expansion(
                &ids,
                &loaded.asts,
                &resolved,
                segment_refs,
            ));
        }
        if result.diagnostics.iter().any(Diagnostic::is_error) {
            // 既定の道では名前解決の出力をこの区画の終わりで捨て、生存期間とメモリを変えない。
            if ide {
                stopped = Some((crate::ide::Stage::Resolve, Some(resolved), None));
            }
        } else {
            let started = timer.map(check_profile::CheckTimer::now);
            let diagnostics = source_location::expand(
                &loaded.modules,
                &mut loaded.asts,
                &result.sources,
                &mut resolved,
                &mut ids,
                origin,
            );
            append_stage(&mut result, diagnostics, &hidden_warnings);
            hoist::expand(&loaded.modules, &mut loaded.asts, &mut resolved, &mut ids);
            if let (Some(timer), Some(started)) = (timer, started) {
                timer.stage(check_profile::CheckStage::Resolve, started);
            }
            // 位置の式の誤りはErrorへ置換済みなので、独立した型の誤りも報告する。
            let (types, diagnostics) = crate::typeck::typecheck_with(
                &loaded.modules,
                &loaded.asts,
                &result.sources,
                &resolved,
                opts.require_main,
                bodies,
                crate::typeck::ProofCheckOptions {
                    limits: &proof_limits,
                    record_attempts: proof_attempts,
                    ide,
                    timer,
                },
            );
            result.interval_analysis = types.interval_analysis();
            append_stage(&mut result, diagnostics, &hidden_warnings);
            if let Some(timer) = timer {
                profile_rows = Some(check_profile::body_rows(
                    &loaded.modules,
                    &resolved,
                    &types,
                    &timer.body_times(),
                ));
            }
            match proof_steps::summarize_with_aliases(
                &loaded.modules,
                &loaded.asts,
                &resolved,
                &types,
                &proof_limits,
                proof_attempts,
            ) {
                Ok((proof_steps, aliases)) => {
                    result.proof_steps = proof_steps;
                    details.proof_step_aliases = aliases;
                    result.typecheck_started = true;
                }
                Err(error) => result.diagnostics.push(internal_diagnostic(
                    error.stage,
                    &error.message,
                    None,
                    FaultThread::Stage,
                )),
            }
            // 型検査の誤りで止まった表は、外部の関数の照合より前の状態で残す。
            let typecheck_failed = result.diagnostics.iter().any(Diagnostic::is_error);
            // コードの探索の検査は、型検査と義務の要約が済んだら、展開の後の本体を捨てる。名前と位置は展開の
            // 前の索引から引き、型の表はノードの番号で引くので、展開の後の本体は答えに使わない。外部の関数の
            // 照合は宣言の頭だけを読む。宣言の頭とドキュメントコメントは展開が書き換えないので残す
            if ide {
                crate::ide::index::drop_bodies(&mut loaded.asts);
            }
            if !typecheck_failed
                && !skip_external_check
                && resolved.externals.iter().next().is_some()
            {
                if let Some(checker) = external_checker {
                    let started = timer.map(check_profile::CheckTimer::now);
                    let (diagnostics, count) = checker.check_externals(
                        entry,
                        fs,
                        (&loaded.modules, &loaded.asts),
                        &result.sources,
                        &mut resolved,
                        &types,
                    );
                    if let (Some(timer), Some(started)) = (timer, started) {
                        timer.stage(check_profile::CheckStage::ExternalVerification, started);
                    }
                    details.declaration_compilations =
                        details.declaration_compilations.saturating_add(count);
                    append_stage(&mut result, diagnostics, &hidden_warnings);
                } else {
                    result.diagnostics.push(internal_diagnostic(
                        "check",
                        "external checker missing",
                        None,
                        FaultThread::Stage,
                    ));
                }
            }
            if !result.diagnostics.iter().any(Diagnostic::is_error) {
                // 止まった段の表を後で取り出す道と同じ値を、取り出して渡す。
                result.program = Some(CheckedProgram {
                    modules: std::mem::take(&mut loaded.modules),
                    asts: std::mem::take(&mut loaded.asts),
                    comments: std::mem::take(&mut loaded.comments),
                    resolved,
                    types,
                });
                if ide {
                    result.ide = Some(Box::new(IdeStages {
                        stage: crate::ide::Stage::Checked,
                        imports_skipped_for_hashes,
                        failed_dependency_aliases: std::mem::take(&mut failed_dependency_aliases),
                        dependency_files: std::mem::take(&mut dependency_files),
                        index: index.take(),
                        partial: None,
                    }));
                }
            } else if ide {
                // 外部の関数の照合の誤りも、型検査の表で答える（照合は表を変えない）。
                stopped = Some((crate::ide::Stage::Typecheck, Some(resolved), Some(types)));
            }
        }
    } else if ide {
        stopped = Some((crate::ide::Stage::Parse, None, None));
    }
    if ide && let Some((stage, resolved, types)) = stopped {
        result.ide = Some(Box::new(IdeStages {
            stage,
            imports_skipped_for_hashes,
            failed_dependency_aliases,
            dependency_files,
            index,
            partial: Some(PartialProgram {
                modules: loaded.modules,
                asts: loaded.asts,
                comments: loaded.comments,
                resolved,
                types,
            }),
        }));
    }
    if let Some(timer) = check_timer {
        let (stages, wall_nanos, _) = timer.finish();
        let (bodies, top_leaves) = profile_rows.unwrap_or_default();
        details.check_profile = Some(check_profile::CheckProfile {
            stages,
            wall_nanos,
            bodies,
            top_leaves,
        });
    }
    // 標準ライブラリと依存の警告を除いた後に deny を適用する（設計書 02-10「Handling warnings」）。
    if opts.deny_warnings {
        for diag in &mut result.diagnostics {
            if diag.is_warning() {
                diag.deny_warning();
            }
        }
        if result.error_count() > 0 {
            let denied = result.program.take();
            // 警告を誤りにして `program` を捨てるときは、コードの探索の検査の表を止まった段の表へ移し、
            // `program` と段を食い違わせない。全ての段を通ったが誤りがあるので、段は型検査とする。
            if let (Some(program), Some(stages)) = (denied, result.ide.as_deref_mut())
                && stages.partial.is_none()
            {
                stages.stage = crate::ide::Stage::Typecheck;
                stages.partial = Some(PartialProgram {
                    modules: program.modules,
                    asts: program.asts,
                    comments: program.comments,
                    resolved: Some(program.resolved),
                    types: Some(program.types),
                });
            }
        }
    }
    result
}

fn append_stage(
    result: &mut CheckResult,
    mut diagnostics: Vec<Diagnostic>,
    hidden_warnings: &std::collections::BTreeSet<FileId>,
) {
    diagnostics.retain(|diag| {
        !diag.is_warning()
            || !diag.primary.as_ref().is_some_and(|label| {
                hidden_warnings.contains(&label.span.file)
                    || result
                        .sources
                        .get(label.span.file)
                        .is_some_and(|s| s.kind() == crate::base::SourceKind::Prelude)
            })
    });
    diagnostics.sort_by_key(|diag| {
        diag.primary
            .as_ref()
            .map(|label| (label.span.file, label.span.start))
            .map_or(
                (true, FileId(0), crate::base::BytePos(0)),
                |(file, start)| (false, file, start),
            )
    });
    result.diagnostics.extend(diagnostics);
}

// 公開の check_files はテスト用モジュールに依存できないため、ファイルだけを持つ実装を置く。
#[doc(hidden)]
pub struct MemoryFs {
    files: std::collections::BTreeMap<PathBuf, Vec<u8>>,
}
impl ModuleFs for MemoryFs {
    fn read_file(&self, path: &Path) -> std::io::Result<Vec<u8>> {
        self.files
            .get(path)
            .cloned()
            .ok_or_else(|| std::io::ErrorKind::NotFound.into())
    }
    fn canonicalize(&self, path: &Path) -> std::io::Result<PathBuf> {
        Ok(path.to_path_buf())
    }
    fn list_dir(&self, dir: &Path) -> std::io::Result<Vec<crate::modules::DirEntryName>> {
        let mut entries = std::collections::BTreeMap::new();
        for path in self.files.keys() {
            if let Ok(relative) = path.strip_prefix(dir) {
                let mut components = relative.components();
                if let Some(name) = components.next().and_then(|c| c.as_os_str().to_str()) {
                    entries.insert(name.to_owned(), components.next().is_some());
                }
            }
        }
        Ok(entries
            .into_iter()
            .map(|(name, is_dir)| crate::modules::DirEntryName { name, is_dir })
            .collect())
    }
}

#[cfg(test)]
#[path = "../examples/stack_probe/support.rs"]
mod stack_test_inputs;

#[cfg(test)]
mod tests {

    // 関門: 公開の検査の入口が段の順、警告の扱い、深い入力への対応を守る。
    // 各段の単独のテストは段の接続と deny の適用順を確かめない（設計書 07-03）。
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]
    use super::*;
    use crate::base::NodeId;

    #[test]
    fn external_checker_is_required_only_after_successful_typechecking() {
        // 部品なしの公開入口が、照合前の宣言を検査済みとして返さないことを確かめる。
        // 照合部品を使う既存の試験は、この入口の不具合や型エラーを隠す退行を捕まえない。
        let declaration = r#"@external("wasm", "x.wasm", "f")
function f() -> Integer
"#;
        let opts = CheckOptions {
            require_main: true,
            deny_warnings: false,
        };
        let source = format!(
            "{declaration}function main() -> Unit\n  bind _ <- f()\n  return ()\nend function\n"
        );
        let result = check_text("main.bnt", source.as_bytes(), opts);
        assert!(result.program.is_none());
        assert_eq!(result.diagnostics.len(), 1, "{:?}", result.diagnostics);
        let error = &result.diagnostics[0];
        assert_eq!(error.kind, crate::diag::ReportKind::Internal);
        assert!(
            error
                .notes
                .iter()
                .any(|note| note == "the error occurred in the check stage"),
            "{error:?}"
        );

        let wrong = format!(
            "{declaration}function main() -> Unit\n  bind _ <- f()\n  return true\nend function\n"
        );
        let result = check_text("main.bnt", wrong.as_bytes(), opts);
        assert!(result.error_count() > 0);
        assert!(
            result
                .diagnostics
                .iter()
                .all(|error| error.kind != crate::diag::ReportKind::Internal),
            "{:?}",
            result.diagnostics
        );
    }

    // 関門: パーサと CLI の試験は、公開フィールドから組み立てた指定がそのまま結果に出る退行を捕まえない。
    #[test]
    fn check_with_limits_validates_public_size_overrides() {
        let (entry, fs) = memory_entry(&[("main.bnt", b"")]);
        let options = CheckOptions {
            require_main: false,
            deny_warnings: false,
        };
        type SetSize = fn(&mut LimitOverrides, SizeLimitInput);
        let stack: SetSize = |limits, size| limits.max_call_stack = Some(size);
        let memory: SetSize = |limits, size| limits.wasm_memory = Some(size);
        let transfer: SetSize = |limits, size| limits.wasm_transfer = Some(size);
        let mut accepted_invalid = Vec::new();
        for (set, key, text, bytes, parsed) in [
            (stack, "max-call-stack", "1048576", 1_048_576, None),
            (stack, "max-call-stack", "1MiB", 1024, Some(1_048_576)),
            (memory, "wasm-memory", "64MiB", 1, Some(67_108_864)),
            (memory, "wasm-memory", "1048575", 1_048_575, None),
            (transfer, "wasm-transfer", "5GiB", 5_368_709_120, None),
            (
                transfer,
                "wasm-transfer",
                "64MiB",
                33_554_432,
                Some(67_108_864),
            ),
        ] {
            let mut limits = LimitOverrides::default();
            set(
                &mut limits,
                SizeLimitInput {
                    text: text.into(),
                    bytes: NonZeroU64::new(bytes).unwrap(),
                },
            );
            let result = check_with_limits(&entry, &fs, options, &limits);
            if result.error_count() == 0 {
                accepted_invalid.push((key, text, bytes));
            } else {
                assert_eq!(result.error_count(), 1, "{key}: {:?}", result.diagnostics);
                let diagnostic = &result.diagnostics[0];
                assert_eq!(diagnostic.code, Some(crate::diag::DiagCode::E0930));
                assert!(diagnostic.primary.is_none());
                assert!(diagnostic.message.contains(key));
                if let Some(parsed) = parsed {
                    assert_eq!(
                        diagnostic.message,
                        format!(
                            "invalid value for limit `{key}`: size text denotes {parsed} bytes, but {bytes} bytes were supplied"
                        )
                    );
                }
                assert!(result.limits.is_none());
                assert!(result.program.is_none());
            }
        }

        let size = |text: &str| SizeLimitInput {
            text: text.into(),
            bytes: NonZeroU64::new(67_108_864).unwrap(),
        };
        let limits = LimitOverrides {
            max_call_stack: Some(size("65536KiB")),
            wasm_memory: Some(size("67108864")),
            wasm_transfer: Some(size("64MiB")),
            ..LimitOverrides::default()
        };
        let result = check_with_limits(&entry, &fs, options, &limits);
        assert_eq!(result.error_count(), 0, "{:?}", result.diagnostics);
        let resolved = result.limits.unwrap();
        for (limit, text) in [
            (resolved.max_call_stack, "65536KiB"),
            (resolved.wasm_memory, "67108864"),
            (resolved.wasm_transfer, "64MiB"),
        ] {
            assert_eq!(limit.text, text);
            assert_eq!(limit.bytes, 67_108_864);
            assert_eq!(limit.source, ExecutionLimitSource::CommandLine);
        }
        assert!(
            accepted_invalid.is_empty(),
            "accepted invalid sizes: {accepted_invalid:?}"
        );
    }

    // 関門: 同じ入力でも入口の形によって設定・依存を読む範囲が変わる。
    // 設定値だけの試験では、使わないソースまで読んで破棄する退行を捕まえられない。
    #[test]
    fn entry_form_controls_config_and_dependency_loading() {
        fn user_sources(result: &CheckResult) -> Vec<&str> {
            result
                .sources
                .iter()
                .filter(|(_, source)| source.kind() == crate::base::SourceKind::User)
                .map(|(_, source)| source.name())
                .collect()
        }

        fn position(result: &CheckResult, span: crate::base::Span) -> (&str, &[u8]) {
            let source = result.sources.get(span.file).unwrap();
            let start = usize::try_from(span.start.0).unwrap();
            let end = usize::try_from(span.end.0).unwrap();
            (source.name(), &source.text()[start..end])
        }

        let options = CheckOptions {
            require_main: true,
            deny_warnings: false,
        };
        let main = "import Local\nfunction main() -> Unit\nend function\n";
        let dependency = "dependency Kit\npath \"deps/kit\"\nend dependency\n";
        let language = format!("language \"{}\"\n", env!("CARGO_PKG_VERSION"));
        let kit = format!("{language}package Kit\nend package\n");
        let config = format!("{dependency}limits\nwasm-fuel \"7\"\nend limits\n");
        for (settings, valid) in [
            ("limits\nwasm-fuel \"0\"\nend limits\n", false),
            (config.as_str(), true),
        ] {
            let files: &[(&str, &[u8])] = &[
                ("main.bnt", main.as_bytes()),
                ("Local.bnt", b""),
                ("package.bnt", settings.as_bytes()),
                ("deps/kit/package.bnt", kit.as_bytes()),
                ("deps/kit/Tool.bnt", b""),
            ];
            let single = check_files(files, options);
            assert!(single.diagnostics.is_empty(), "{:?}", single.diagnostics);
            assert!(single.program.is_some());
            assert_eq!(user_sources(&single), ["main.bnt", "Local.bnt"]);
            assert_eq!(
                single.limits.unwrap().wasm_fuel.source,
                ExecutionLimitSource::Default
            );
            if valid {
                let project = check_files_in_project(files, options);
                assert!(project.program.is_some(), "{:?}", project.diagnostics);
                assert_eq!(
                    user_sources(&project),
                    [
                        "main.bnt",
                        "package.bnt",
                        "deps/kit/package.bnt",
                        "Local.bnt"
                    ]
                );
                let fuel = project.limits.unwrap().wasm_fuel;
                assert_eq!(
                    (fuel.value, fuel.source),
                    (7, ExecutionLimitSource::EntryPackage)
                );
            } else {
                let (entry, fs) = memory_entry_with_form(files, EntryForm::Project);
                let project = check_with_limits(
                    &entry,
                    &fs,
                    options,
                    &LimitOverrides {
                        wasm_fuel: NonZeroU64::new(7),
                        ..LimitOverrides::default()
                    },
                );
                let [diagnostic] = project.diagnostics.as_slice() else {
                    panic!("{:?}", project.diagnostics);
                };
                assert_eq!(diagnostic.code, Some(DiagCode::E0930));
                assert_eq!(
                    position(&project, diagnostic.primary.as_ref().unwrap().span),
                    ("package.bnt", b"\"0\"".as_slice())
                );
                assert_eq!(
                    user_sources(&project),
                    ["main.bnt", "package.bnt", "Local.bnt"]
                );
                assert!(project.limits.is_none());
            }
        }

        let with_dependency = format!("{language}{dependency}import Kit.Tool\n{main}");
        let files: &[(&str, &[u8])] = &[
            ("start.bnt", with_dependency.as_bytes()),
            ("Local.bnt", b""),
            ("deps/kit/package.bnt", kit.as_bytes()),
            ("deps/kit/Tool.bnt", b""),
        ];
        let single = check_files(files, options);
        // 単体の依存宣言は拒否して別名を登録しない。ローカルの import 探索は続くため、
        // 根に対応するファイルのない Kit.Tool には探索の診断も出る。
        let [placement, missing] = single.diagnostics.as_slice() else {
            panic!("{:?}", single.diagnostics);
        };
        assert_eq!(placement.code, Some(DiagCode::E0932));
        assert_eq!(placement.message, "dependencies require a project entry");
        let label = placement.primary.as_ref().unwrap();
        assert_eq!(
            position(&single, label.span),
            ("start.bnt", b"dependency".as_slice())
        );
        assert_eq!(label.span.start.0, u32::try_from(language.len()).unwrap());
        assert_eq!(label.text, "dependency in a single-file entry");
        assert_eq!(placement.helps[0].message, "specify the project directory");
        assert_eq!(missing.code, Some(DiagCode::E0318));
        assert_eq!(
            position(&single, missing.primary.as_ref().unwrap().span),
            ("start.bnt", b"Kit.Tool".as_slice())
        );
        assert_eq!(user_sources(&single), ["start.bnt", "Local.bnt"]);
        assert!(single.limits.is_none());

        let project = check_files_in_project(files, options);
        assert!(project.program.is_some(), "{:?}", project.diagnostics);
        assert_eq!(
            user_sources(&project),
            [
                "start.bnt",
                "deps/kit/package.bnt",
                "deps/kit/Tool.bnt",
                "Local.bnt"
            ]
        );
        assert_eq!(
            project.limits.unwrap().wasm_fuel.source,
            ExecutionLimitSource::Default
        );

        let duplicate =
            format!("{language}dependency Unreached\npath \"missing\"\nend dependency\n");
        let duplicate = check_files_in_project(
            &[files, &[("package.bnt", duplicate.as_bytes())]].concat(),
            options,
        );
        let [language, dependency] = duplicate.diagnostics.as_slice() else {
            panic!("{:?}", duplicate.diagnostics);
        };
        for (diagnostic, keyword) in [
            (language, b"language".as_slice()),
            (dependency, b"dependency".as_slice()),
        ] {
            assert_eq!(diagnostic.code, Some(DiagCode::E0911));
            assert_eq!(
                position(&duplicate, diagnostic.primary.as_ref().unwrap().span),
                ("start.bnt", keyword)
            );
            let [secondary] = diagnostic.secondary.as_slice() else {
                panic!("{:?}", diagnostic.secondary);
            };
            assert_eq!(
                position(&duplicate, secondary.span),
                ("package.bnt", keyword)
            );
        }
        assert_eq!(
            user_sources(&duplicate),
            [
                "start.bnt",
                "package.bnt",
                "deps/kit/package.bnt",
                "deps/kit/Tool.bnt",
                "Local.bnt"
            ]
        );
        assert!(duplicate.limits.is_none());
    }

    // 関門: 読み込みで確定した設定と CLI が同値でも、実行と証明で異なる優先順を保つ。
    // CLI の報告からは、証明への適用前の選択と依存の所有者を観察できない
    // （設計書 06-01「Non-executing inspection report for main」、02-04「Module table」）。
    #[test]
    fn resolved_limits_preserve_source_when_values_are_equal() {
        let configured = format!(
            "language \"{}\"\npackage Kit\nend package\nlimits\nproof-steps \"100000\"\nend limits\n",
            env!("CARGO_PKG_VERSION")
        );
        let inherited = format!(
            "language \"{}\"\npackage Kit\nend package\n",
            env!("CARGO_PKG_VERSION")
        );
        let (mut entry, fs) = memory_entry(&[
            ("main.bnt", b"import Configured.Lib\nimport Inherited.Lib as Other\n"),
            (
                "package.bnt",
                b"dependency Configured\npath \"configured\"\nend dependency\ndependency Inherited\npath \"inherited\"\nend dependency\nlimits\nproof-steps \"25000\"\nmax-call-stack \"1GiB\"\nend limits\n",
            ),
            ("configured/package.bnt", configured.as_bytes()),
            ("configured/Lib.bnt", b""),
            ("inherited/package.bnt", inherited.as_bytes()),
            ("inherited/Lib.bnt", b""),
        ]);
        entry.requested = entry.root.clone();
        entry.form = EntryForm::Project;
        let loaded = crate::modules::load_program(&entry, &[], &fs, &mut crate::base::IdGen::new());
        assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
        let module_id = |name: &str| {
            loaded
                .modules
                .iter()
                .find(|m| m.name.dotted() == name)
                .unwrap()
                .id
        };
        let cli = LimitOverrides {
            max_call_stack: Some(SizeLimitInput {
                text: "1GiB".to_owned(),
                bytes: NonZeroU64::new(1_073_741_824).unwrap(),
            }),
            proof_steps: NonZeroU64::new(100_000),
            wasm_fuel: NonZeroU64::new(10_000_000_000),
            ..LimitOverrides::default()
        };
        for (overrides, stack_source, fuel_source, entry_steps, entry_source, inherited_source) in [
            (
                LimitOverrides::default(),
                ExecutionLimitSource::EntryPackage,
                ExecutionLimitSource::Default,
                25_000,
                LimitSource::EntryPackage,
                LimitSource::Default,
            ),
            (
                cli,
                ExecutionLimitSource::CommandLine,
                ExecutionLimitSource::CommandLine,
                100_000,
                LimitSource::CommandLine,
                LimitSource::CommandLine,
            ),
        ] {
            let (execution, proofs) = resolve_limits(&loaded.limits, &overrides);
            assert_eq!(
                execution.max_call_stack,
                ResolvedSizeLimit {
                    text: "1GiB".to_owned(),
                    bytes: 1_073_741_824,
                    source: stack_source
                }
            );
            assert_eq!(
                execution.wasm_fuel,
                ResolvedFuelLimit {
                    value: 10_000_000_000,
                    source: fuel_source
                }
            );
            assert_eq!(
                proofs.entry,
                StepLimit {
                    value: entry_steps,
                    source: entry_source
                }
            );
            for (alias, source) in [
                ("Configured", LimitSource::DependencyPackage),
                ("Inherited", inherited_source),
            ] {
                let body = module_id(&format!("{alias}.Lib"));
                let owner = module_id(&format!("{alias}.package.bnt"));
                assert_eq!(proofs.dependency_owners[&body], owner);
                assert_eq!(
                    proofs.dependencies[&owner],
                    StepLimit {
                        value: 100_000,
                        source
                    }
                );
            }
        }
        let (_, mut proofs) = resolve_limits(&loaded.limits, &LimitOverrides::default());
        let body = module_id("Configured.Lib");
        let owner = module_id("Configured.package.bnt");
        for module in [ModuleId(u32::MAX), owner] {
            assert!(proof_limit_for_module(&proofs, &loaded.modules, module).is_err());
        }
        let root_config = loaded
            .modules
            .iter()
            .find(|info| info.kind == ModuleKind::Config)
            .unwrap()
            .id;
        assert!(proof_limit_for_module(&proofs, &loaded.modules, root_config).is_err());
        proofs.dependencies.remove(&owner).unwrap();
        assert!(proof_limit_for_module(&proofs, &loaded.modules, body).is_err());
        proofs.dependency_owners.remove(&body).unwrap();
        assert!(proof_limit_for_module(&proofs, &loaded.modules, body).is_err());
    }

    // 関門: 設定を選ぶだけでは、依存の署名を参照する義務がその依存の予算で
    // 判定される退行を捕まえられない。本体の位置で診断と葉を確かめる
    // （設計書 02-05「Decision limits and steps accounting」）。
    #[test]
    fn proof_budget_is_owned_by_the_body_not_the_referenced_definition() {
        let main = br#"import Benitoite.Unofficial.NonEmptyList
import First.Lib as One
import Second.Lib as Two
import Local
function main() -> Unit
  One.need(n: 1)
  Two.need(n: 2)
end function
"#;
        let local = br#"@proofSteps(5000)
function annotated() -> Unit
  bind f <- lambda() -> Integer{v | v > 0}
    return 3
  end lambda
  ()
end function
"#;
        let dependency = r#"public function need(n: Integer{v | v > 0}) -> Unit
end function
public function own() -> Unit
  need(n: 4)
end function
"#;
        let first_body = format!(
            "{dependency}const limit: Integer{{v | v > 0}} = 5\n\
             trait Check[T]\n  function positive(x: T) -> Integer{{v | v > 0}}\nend trait\n\
             implement Check[Unit]\n  function positive(x: Unit) -> Integer{{v | v > 0}}\n    return 6\n  end function\nend implement\n"
        );
        let dep_config = format!(
            "language \"{}\"\npackage Kit\nend package\n",
            env!("CARGO_PKG_VERSION")
        );
        let first_config = format!("{dep_config}limits\nproof-steps \"4000\"\nend limits\n");
        let (mut entry, fs) = memory_entry(&[
            ("main.bnt", main),
            ("Local.bnt", local),
            (
                "package.bnt",
                b"dependency First\npath \"first\"\nend dependency\ndependency Second\npath \"second\"\nend dependency\nlimits\nproof-steps \"1\"\nend limits\n",
            ),
            ("first/package.bnt", first_config.as_bytes()),
            ("second/package.bnt", dep_config.as_bytes()),
            ("first/Lib.bnt", first_body.as_bytes()),
            ("second/Lib.bnt", dependency.as_bytes()),
        ]);
        entry.requested = entry.root.clone();
        entry.form = EntryForm::Project;
        let loaded = crate::modules::load_program(
            &entry,
            crate::prelude::STDLIB,
            &fs,
            &mut crate::base::IdGen::new(),
        );
        assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);

        for (cli, limit, source, failures) in [
            (
                None,
                1,
                "the entry package",
                vec![("main.bnt", "1"), ("main.bnt", "2")],
            ),
            (
                Some(2),
                2,
                "the command line",
                vec![
                    ("main.bnt", "1"),
                    ("main.bnt", "2"),
                    ("second/Lib.bnt", "4"),
                ],
            ),
            (Some(3000), 3000, "the command line", vec![]),
        ] {
            let overrides = LimitOverrides {
                proof_steps: cli.map(|value| NonZeroU64::new(value).unwrap()),
                ..LimitOverrides::default()
            };
            // 標準の本体では義務を作らない（設計書 02-05「Determining refinement layers」）。
            // 葉の数に混ぜず、所属から予算を引く境界で標準の二種別を確かめる。
            let (_, selected) = resolve_limits(&loaded.limits, &overrides);
            for kind in [ModuleKind::Prelude, ModuleKind::Stdlib] {
                let module = loaded
                    .modules
                    .iter()
                    .find(|info| info.kind == kind)
                    .unwrap();
                assert_eq!(
                    proof_limit_for_module(&selected, &loaded.modules, module.id).unwrap(),
                    StepLimit {
                        value: 100_000,
                        source: LimitSource::Default,
                    }
                );
            }
            let (result, _) = check_with_details(
                &entry,
                &fs,
                CheckRequest {
                    external_checker: None,
                    options: CheckOptions {
                        require_main: true,
                        deny_warnings: false,
                    },
                    limits: &overrides,
                    proof_attempts: false,
                    capture_config: false,
                    clock: None,
                    ide: false,
                    skip_external_check: false,
                },
                None,
                StdlibBodies::All,
            );
            let mut actual = Vec::new();
            for diagnostic in result
                .diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.is_error())
            {
                assert_eq!(
                    diagnostic.code,
                    Some(crate::diag::DiagCode::E0475),
                    "{diagnostic:?}"
                );
                let span = diagnostic.primary.as_ref().unwrap().span;
                let file = result.sources.get(span.file).unwrap();
                let start = usize::try_from(span.start.0).unwrap();
                let end = usize::try_from(span.end.0).unwrap();
                actual.push((
                    file.name(),
                    std::str::from_utf8(&file.text()[start..end]).unwrap(),
                ));
                assert!(
                    diagnostic.notes.iter().any(|note| note.contains(&format!(
                        "of {limit} proof steps for this proof query (limit: {source};"
                    ))),
                    "{diagnostic:?}"
                );
            }
            assert_eq!(actual, failures, "CLI {cli:?}: {:?}", result.diagnostics);
            if failures.is_empty() {
                use crate::typeck::refine_check::LeafClass;
                use std::collections::BTreeSet;

                let mut checked = result.program.unwrap();
                crate::typeck::test_support::retain_user_refinements(
                    &checked.modules,
                    &checked.resolved,
                    &mut checked.types,
                );
                let mut observed = BTreeSet::new();
                for leaf in &checked.types.refine_leaves {
                    assert_eq!(leaf.class, LeafClass::Proved);
                    assert_eq!(leaf.usage.limit, leaf.limit.value);
                    let obligation = &checked.types.refine_obligations
                        [usize::try_from(leaf.obligation).unwrap()];
                    let binding = checked.resolved.bindings.get(obligation.def).unwrap();
                    let module = checked.modules.get(binding.module).unwrap();
                    let (owner, expected) = match module.kind {
                        ModuleKind::Prelude | ModuleKind::Stdlib => {
                            panic!("unexpected leaf: {leaf:?}")
                        }
                        crate::modules::ModuleKind::Entry => {
                            ("entry", (3000, LimitSource::CommandLine))
                        }
                        crate::modules::ModuleKind::User => {
                            let attribute = checked.types.proof_steps.get(obligation.def).unwrap();
                            ("lambda", (5000, LimitSource::Function(attribute.span)))
                        }
                        crate::modules::ModuleKind::Package
                            if module.name.dotted() == "First.Lib" =>
                        {
                            (
                                binding.name.as_str(),
                                (4000, LimitSource::DependencyPackage),
                            )
                        }
                        crate::modules::ModuleKind::Package => {
                            ("second", (3000, LimitSource::CommandLine))
                        }
                        crate::modules::ModuleKind::Config
                        | crate::modules::ModuleKind::PackageConfig => panic!("{module:?}"),
                    };
                    assert_eq!(
                        (leaf.limit.value, leaf.limit.source),
                        expected,
                        "{module:?}: {binding:?}"
                    );
                    observed.insert(owner);
                }
                assert_eq!(
                    observed,
                    BTreeSet::from(["entry", "lambda", "limit", "own", "positive", "second"])
                );
            } else {
                assert!(result.program.is_none());
            }
        }
    }

    // 葉の会計では問い合わせのない本体の上限を検査できないため、脱糖の束縛から読む
    // （設計書 02-05「Decision limits and steps accounting」、02-06「Core IR」）。
    #[test]
    fn selected_body_proof_steps_follow_core_bindings_without_queries() {
        use crate::ir::core_ir::{DefKind, DefOrigin};

        let main = br#"import First.Lib as One
import Second.Lib as Two
record Box
  n: Integer
end record
const count: Integer = 1
@proofSteps(9000)
function fixed() -> Unit
end function
function main() -> Unit
  One.same()
  Two.same()
end function
"#;
        let dependency = br#"public function same() -> Unit
end function
trait Check[T]
  function check(x: T) -> Unit
end trait
implement Check[Unit]
  function check(x: Unit) -> Unit
  end function
end implement
"#;
        let second_method = std::str::from_utf8(dependency).unwrap().replace(
            "  function check(x: Unit)",
            "  @proofSteps(9_100)\n  function check(x: Unit)",
        );
        let config = format!(
            "language \"{}\"\npackage Kit\nend package\n",
            env!("CARGO_PKG_VERSION")
        );
        let first = format!("{config}limits\nproof-steps \"100000\"\nend limits\n");
        let (entry, fs) = memory_entry_with_form(
            &[
                ("main.bnt", main),
                (
                    "package.bnt",
                    b"dependency First\npath \"first\"\nend dependency\ndependency Second\npath \"second\"\nend dependency\nlimits\nproof-steps \"17000\"\nend limits\n",
                ),
                ("first/package.bnt", first.as_bytes()),
                ("second/package.bnt", config.as_bytes()),
                ("first/Lib.bnt", dependency),
                ("second/Lib.bnt", second_method.as_bytes()),
            ],
            EntryForm::Project,
        );
        for (cli, entry_limit, second_limit) in [
            (
                None,
                (17_000, LimitSource::EntryPackage),
                (100_000, LimitSource::Default),
            ),
            (
                NonZeroU64::new(23_000),
                (23_000, LimitSource::CommandLine),
                (23_000, LimitSource::CommandLine),
            ),
        ] {
            let result = check_with_limits(
                &entry,
                &fs,
                opts(false),
                &LimitOverrides {
                    proof_steps: cli,
                    ..LimitOverrides::default()
                },
            );
            assert!(
                !result.diagnostics.iter().any(Diagnostic::is_error),
                "{:?}",
                result.diagnostics
            );
            let checked = result.program.unwrap();
            let core = desugar_checked(&checked).unwrap();
            let attr_start =
                u32::try_from(main.windows(4).position(|s| s == b"9000").unwrap()).unwrap();
            let attr = crate::base::Span {
                file: result.entry.unwrap(),
                start: crate::base::BytePos(attr_start),
                end: crate::base::BytePos(attr_start + 4),
            };
            let method_file = result
                .sources
                .iter()
                .find(|(_, source)| source.name() == "second/Lib.bnt")
                .unwrap()
                .0;
            let method_start = u32::try_from(second_method.find("9_100").unwrap()).unwrap();
            let method_attr = Span {
                file: method_file,
                start: crate::base::BytePos(method_start),
                end: crate::base::BytePos(method_start + 5),
            };
            let first_limit = (100_000, LimitSource::DependencyPackage);
            let mut expected = BTreeMap::from([
                (("main.bnt", "main"), entry_limit),
                (("main.bnt", "fixed"), (9000, LimitSource::Function(attr))),
                (("first/Lib.bnt", "same"), first_limit),
                (("first/Lib.bnt", "check"), first_limit),
                (("second/Lib.bnt", "same"), second_limit),
                (
                    ("second/Lib.bnt", "check"),
                    (9100, LimitSource::Function(method_attr)),
                ),
            ]);
            for def in core
                .defs
                .iter()
                .chain(core.impls.iter().flat_map(|i| &i.methods))
                .filter(|d| d.origin == DefOrigin::User)
            {
                let actual = checked.types.selected_body_proof_steps(def.binding);
                match def.kind {
                    DefKind::Fn | DefKind::Method { .. } => {
                        let file = result.sources.get(def.span.file).unwrap().name();
                        let binding = checked.resolved.bindings.get(def.binding).unwrap();
                        let key = (file, binding.name.as_str());
                        let (value, source) =
                            expected.remove(&key).unwrap_or_else(|| panic!("{key:?}"));
                        assert_eq!(actual, Some(StepLimit { value, source }), "{key:?}");
                        assert!(
                            !checked
                                .types
                                .refine_obligations
                                .iter()
                                .any(|o| o.def == def.binding)
                        );
                    }
                    DefKind::FieldGetter { .. } => assert_eq!(actual, None, "{}", def.name),
                }
            }
            assert!(expected.is_empty(), "{expected:?}");
            let count = core.consts.iter().find(|c| c.name == "count").unwrap();
            assert_eq!(checked.types.selected_body_proof_steps(count.binding), None);
        }
    }

    // 標準のモジュールを最後の段の名前で一つに定め、その AST を返す。同じ名前のモジュールが
    // 二つ以上あれば、別のモジュールの宣言を取り違えないよう失敗にする。
    fn standard_module<'a>(program: &'a CheckedProgram, module: &str) -> &'a Module {
        let mut found = program.modules.modules.iter().filter(|m| {
            matches!(
                m.kind,
                crate::modules::ModuleKind::Prelude | crate::modules::ModuleKind::Stdlib
            ) && m.name.0.last().is_some_and(|n| n == module)
        });
        let first = found.next().expect(module);
        assert!(found.next().is_none(), "{module} is ambiguous");
        &program.asts[usize::try_from(first.id.0).unwrap()]
    }

    // 標準のモジュールの関数の宣言の番号を名前で引く。
    fn standard_function(program: &CheckedProgram, module: &str, name: &str) -> NodeId {
        use crate::syntax::ast::Item;
        standard_module(program, module)
            .decls
            .iter()
            .find_map(|top| match &top.item {
                Item::Fn(f) if f.name.text == name => Some(f.id),
                Item::Fn(_)
                | Item::Const(_)
                | Item::Data(_)
                | Item::Alias(_)
                | Item::Record(_)
                | Item::Trait(_)
                | Item::Impl(_)
                | Item::Effect(_)
                | Item::ExternalType(_)
                | Item::Error(_) => None,
            })
            .unwrap_or_else(|| panic!("{module}.{name}"))
    }

    // 標準のモジュールの `implement <型クラス>[<型>]` の宣言の番号を、型クラスと型の最後の段の名前で引く。
    fn standard_impl(program: &CheckedProgram, module: &str, class: &str, target: &str) -> NodeId {
        use crate::syntax::ast::{Item, TypeExpr};
        standard_module(program, module)
            .decls
            .iter()
            .find_map(|top| match &top.item {
                Item::Impl(i)
                    if i.class.path.last().is_some_and(|n| n.text == class)
                        && matches!(&i.target, TypeExpr::Named(t)
                            if t.path.last().is_some_and(|n| n.text == target)) =>
                {
                    Some(i.id)
                }
                Item::Impl(_)
                | Item::Fn(_)
                | Item::Const(_)
                | Item::Data(_)
                | Item::Alias(_)
                | Item::Record(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::ExternalType(_)
                | Item::Error(_) => None,
            })
            .unwrap_or_else(|| panic!("{module}: implement {class}[{target}]"))
    }

    // 届く範囲の試験の一行。`reached` は飛ばされない宣言、`skipped` は飛ばされる宣言を
    // （モジュール, 関数）で、`*_impls` は実装を（モジュール, 型クラス, 型）で名指しする。
    struct ReachableRow {
        name: &'static str,
        source: &'static str,
        reached: &'static [(&'static str, &'static str)],
        skipped: &'static [(&'static str, &'static str)],
        reached_impls: &'static [(&'static str, &'static str, &'static str)],
        skipped_impls: &'static [(&'static str, &'static str, &'static str)],
    }

    // 一行を CLI の入口で検査し、名指しした宣言の飛ばし方と、飛ばした後の脱糖・IR の検査・
    // コード生成が通ることを確かめる。
    fn assert_reachable_row(row: &ReachableRow) {
        let options = CheckOptions {
            require_main: true,
            deny_warnings: false,
        };
        let (entry, fs) = memory_entry(&[("main.bnt", row.source.as_bytes())]);
        let reachable = check_reachable(&entry, &fs, options);
        assert!(
            !reachable.diagnostics.iter().any(Diagnostic::is_error),
            "{}: {:?}",
            row.name,
            reachable.diagnostics
        );
        let program = reachable.program.unwrap();
        let skipped = &program.types.skipped_bodies;
        for (module, function) in row.reached {
            assert!(
                !skipped.contains(&standard_function(&program, module, function)),
                "{}: {module}.{function} must be checked",
                row.name
            );
        }
        for (module, function) in row.skipped {
            let node = standard_function(&program, module, function);
            assert!(
                skipped.contains(&node),
                "{}: {module}.{function} must be skipped",
                row.name
            );
            let binding = *program.resolved.decls.get(node).unwrap();
            assert_eq!(program.types.selected_body_proof_steps(binding), None);
        }
        for (module, class, target) in row.reached_impls {
            assert!(
                !skipped.contains(&standard_impl(&program, module, class, target)),
                "{}: {module} implement {class}[{target}] must be checked",
                row.name
            );
        }
        for (module, class, target) in row.skipped_impls {
            assert!(
                skipped.contains(&standard_impl(&program, module, class, target)),
                "{}: {module} implement {class}[{target}] must be skipped",
                row.name
            );
        }
        let core = desugar_checked(&program).unwrap();
        assert!(
            crate::ir::check::check_program(&core).is_empty(),
            "{}",
            row.name
        );
        compile(
            &core,
            Arc::clone(&reachable.sources),
            &program.types.narrowed,
        )
        .unwrap();
    }

    // 作成時の関門: CLI の入口（`check_reachable`）は、呼ばれる標準の本体と、それが推移的に呼ぶ
    // 非公開の補助を検査し、呼ばれない本体を飛ばす。飛ばしても脱糖・IR の検査・コード生成が
    // 通る。全てを検査する入口（`check`）は何も飛ばさない。実行の結果は CLI の試験と golden が確かめる。
    // 篩を持つ宣言から届く本体（非公開の組込みの宣言・別名の先の List の本体・Range の射影・
    // 篩付きの生成器・型クラスの辞書で選ぶ実装）を行ごとに名指しし、各行に飛ばされる側を一つ以上置いて、
    // 全てを検査する形へ戻っても通ってしまわないようにする（設計書 02-05「Checking unit and procedure」）。
    #[test]
    fn cli_entry_checks_reachable_standard_bodies_only() {
        let rows = [
            ReachableRow {
                name: "List.map",
                source: "import Benitoite.Unofficial.IO.Console\nfunction main() -> Unit uses Console.Write\n bind xs <- List.map(xs: [1, 2], f: lambda(value: Integer) -> Integer return value + 1 end lambda)\n Console.writeLine(\"${List.length(xs)}\")\nend function\n",
                reached: &[("List", "map"), ("List", "mapFrom")],
                skipped: &[("List", "filter"), ("List", "filterFrom")],
                reached_impls: &[],
                skipped_impls: &[],
            },
            // `Map.map` の本体は非公開の組込みの `replaceValues` と `List.map` を呼ぶ。
            ReachableRow {
                name: "Map.map",
                source: "import Benitoite.Unofficial.IO.Console\nfunction main() -> Unit uses Console.Write\n bind m <- Map.fromList([Pair(1, 10), Pair(2, 20)])\n bind doubled <- Map.map(m: m, f: lambda(key: Integer, value: Integer) -> Integer return key + value end lambda)\n Console.writeLine(\"${Map.size(doubled)}\")\nend function\n",
                reached: &[
                    ("Map", "map"),
                    ("Map", "replaceValues"),
                    ("List", "map"),
                    ("List", "mapFrom"),
                ],
                skipped: &[("Map", "filter"), ("List", "filter")],
                reached_impls: &[],
                skipped_impls: &[],
            },
            // 別名 `NonEmptyList[T]` を引数の型に書き、`NonEmptyList.map` から `List.map` へ届く。
            ReachableRow {
                name: "NonEmptyList.map",
                source: "import Benitoite.Unofficial.IO.Console\nimport Benitoite.Unofficial.NonEmptyList\nfunction count(values: NonEmptyList.NonEmptyList[Integer]) -> Integer\n bind mapped <- NonEmptyList.map(value: values, f: lambda(value: Integer) -> Integer return value + 1 end lambda)\n return List.length(mapped)\nend function\nfunction main() -> Unit uses Console.Write\n match NonEmptyList.fromList([1, 2]) with\n  case Result.Ok(values) -> Console.writeLine(\"${count(values)}\")\n  case Result.Error(_) -> Console.writeLine(\"empty\")\n end match\nend function\n",
                reached: &[
                    ("NonEmptyList", "map"),
                    ("NonEmptyList", "fromList"),
                    ("List", "map"),
                    ("List", "mapFrom"),
                ],
                skipped: &[("NonEmptyList", "head"), ("List", "filter")],
                reached_impls: &[],
                skipped_impls: &[("NonEmptyList", "Show", "EmptyListError")],
            },
            // `Range.getFrom` に、射影 `indexValues` から長さを保って作った列を渡す。失敗の枝の
            // `Trait.Show.show` は `Show[IndexError]` の辞書を選ぶ。
            ReachableRow {
                name: "Range.getFrom",
                source: "import Benitoite.Unofficial.IO.Console\nimport Benitoite.Trait\nimport Benitoite.Unofficial.Range\nfunction main() -> Unit uses Console.Write\n match Range.checkIndex(index: 1, values: [10, 20]) with\n  case Result.Ok(c) ->\n   bind vs <- Range.indexValues(c)\n   bind ys <- List.map(xs: vs, f: lambda(value: Integer) -> Integer return value + 1 end lambda)\n   bind found: Integer <- Range.getFrom(checked: c, ys: ys)\n   Console.writeLine(\"${found}\")\n  case Result.Error(e) -> Console.writeLine(Trait.Show.show(e))\n end match\nend function\n",
                reached: &[
                    ("Range", "checkIndex"),
                    ("Range", "indexValues"),
                    ("Range", "getFrom"),
                    ("Range", "getFront"),
                    ("List", "map"),
                ],
                skipped: &[("Range", "indexValue"), ("Range", "checkLength")],
                reached_impls: &[("Range", "Show", "IndexError")],
                skipped_impls: &[("Range", "Show", "LengthError")],
            },
            // `List.at` は添字の篩を持ち、本体が非公開の組込み `getFront` を呼ぶ。
            ReachableRow {
                name: "List.at",
                source: "import Benitoite.Unofficial.IO.Console\nfunction main() -> Unit uses Console.Write\n bind found <- List.at(xs: [10, 20], i: 1)\n Console.writeLine(\"${found}\")\nend function\n",
                reached: &[("List", "at"), ("List", "getFront")],
                skipped: &[("List", "map")],
                reached_impls: &[],
                skipped_impls: &[],
            },
            // 篩付きの生成器と縮小器は `Refinement.check` と非公開の補助を推移的に呼ぶ。
            ReachableRow {
                name: "Property.stringOfLength",
                source: "import Benitoite.Unofficial.IO.Console\nimport Benitoite.Unofficial.Refinement\nimport Benitoite.Unofficial.Test.Property\nfunction main() -> Unit uses Console.Write\n bind narrow: function(value: Integer) -> Result[Integer{x | 0 <= x}, Refinement.CheckError] <- lambda(value: Integer) -> Result[Integer{x | 0 <= x}, Refinement.CheckError]\n  return Refinement.check(value: value)\n end lambda\n bind widen: function(value: Integer{x | 0 <= x}) -> Integer <- lambda(value: Integer{x | 0 <= x}) -> Integer\n  return value\n end lambda\n bind shrinker <- Property.refineShrinker(base: Property.shrinkInteger(), narrow: narrow, widen: widen)\n match Property.stringOfLength(minimum: 1, maximum: 3) with\n  case Result.Ok(_) -> Console.writeLine(\"generator\")\n  case Result.Error(message) -> Console.writeLine(message)\n end match\nend function\n",
                reached: &[
                    ("Property", "stringOfLength"),
                    ("Property", "listOfLength"),
                    ("Property", "listOfLengthFrom"),
                    ("Property", "integer"),
                    ("Property", "character"),
                    ("Property", "refineShrinker"),
                    ("Property", "refineSteps"),
                    ("Property", "shrinkInteger"),
                    ("Property", "integerSteps"),
                    ("Refinement", "check"),
                ],
                skipped: &[("Property", "listFrom"), ("Property", "check")],
                reached_impls: &[],
                skipped_impls: &[],
            },
        ];
        for row in &rows {
            assert_reachable_row(row);
        }
        // 全てを検査する入口は何も飛ばさない（届く範囲の計算に依らない対照）。
        let options = CheckOptions {
            require_main: true,
            deny_warnings: false,
        };
        let (entry, fs) = memory_entry(&[("main.bnt", rows[0].source.as_bytes())]);
        let all = check(&entry, &fs, options);
        let program = all.program.unwrap();
        assert!(program.types.skipped_bodies.is_empty());
        let node = standard_function(&program, "List", "filter");
        let binding = *program.resolved.decls.get(node).unwrap();
        assert_eq!(
            program.types.selected_body_proof_steps(binding),
            Some(StepLimit {
                value: 100_000,
                source: LimitSource::Default,
            })
        );
    }
    // 関門: 標準ライブラリの全ての本体は、利用者の本体と同じく篩の義務を判定され、誤りも警告も無く通る。
    // ライブラリの入口を使うほかの試験は、その入力が読み込んだ標準のモジュールの本体しか判定しない。
    // prelude でない標準のモジュールを全て import する入力で、どの本体も飛ばさずに判定したことと、
    // 判定を飛ばす退行が無いこと（採った葉が 0 にならないこと）を確かめる。葉を持つ本体ごとに、葉の数・
    // 採った手数の和・葉ごとの手数の最大・上限を出力に書く。上限との差は記録だけにし、閾値では止めない
    // （設計書 02-05「Decision limits and steps accounting」、07-03「Test design principles」）。
    #[test]
    fn every_standard_body_decides_its_obligations() {
        struct FixedClock;
        impl check_profile::CheckClock for FixedClock {
            fn now_nanos(&self) -> u64 {
                0
            }
        }
        let mut source = String::new();
        for module in crate::prelude::STDLIB.iter().filter(|m| !m.prelude) {
            source.push_str(&format!(
                "import Benitoite.{}{}\n",
                if module.unofficial { "Unofficial." } else { "" },
                module.path.join(".")
            ));
        }
        let (entry, fs) = memory_entry(&[("all-standard.bnt", source.as_bytes())]);
        let clock = FixedClock;
        let mut request = CheckRequest::without_overrides(CheckOptions {
            require_main: false,
            deny_warnings: false,
        });
        request.clock = Some(&clock);
        let (result, details) = check_with_details(&entry, &fs, request, None, StdlibBodies::All);
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        let program = result.program.unwrap();
        assert!(program.types.skipped_bodies.is_empty());
        let standard_modules = program
            .modules
            .iter()
            .filter(|m| matches!(m.kind, ModuleKind::Prelude | ModuleKind::Stdlib))
            .count();
        assert_eq!(standard_modules, crate::prelude::STDLIB.len());
        let profile = details.check_profile.unwrap();
        let mut decided = 0;
        let mut leaves = 0;
        let mut widest = (0, String::new());
        for body in profile.bodies.iter().filter(|b| b.library && b.leaves > 0) {
            let limit = program
                .types
                .selected_body_proof_steps(body.binding)
                .map_or(0, |limit| limit.value);
            let file = body
                .location
                .and_then(|span| result.sources.get(span.file))
                .map_or("", |source| source.name());
            eprintln!(
                "standard body {} ({file}): {} leaves, {} adopted steps, {} at most per leaf, limit {limit}",
                body.symbol, body.leaves, body.adopted, body.max_per_leaf
            );
            decided += 1;
            leaves += body.leaves;
            if body.max_per_leaf > widest.0 {
                widest = (body.max_per_leaf, body.symbol.clone());
            }
        }
        eprintln!(
            "{decided} standard bodies with {leaves} leaves; largest steps per leaf: {} in {}",
            widest.0, widest.1
        );
        assert!(decided > 0 && leaves > 0, "no standard body decided a leaf");
    }
    use crate::diag::DiagCode;
    fn opts(deny_warnings: bool) -> CheckOptions {
        CheckOptions {
            require_main: true,
            deny_warnings,
        }
    }
    // 明示した上限で全段をつなぎ、診断による早期終了を成功と取り違えない。
    // 既存の段のスレッドのテストでは、各段の枠が大きくなる退行を捕まえられない
    // （設計書 02-01「Function calls and the language implementation stack」、07-03「Test design principles」）。
    const MEASURED_STACK_BYTES: usize = 16 * 1024 * 1024;

    fn assert_stages_fit_measured_stack(shapes: &[&'static str]) {
        for &shape in shapes {
            let depth = stack_test_inputs::limit(shape, crate::syntax::parser::MAX_DEPTH).unwrap();
            let source = stack_test_inputs::source(shape, depth).unwrap();
            std::thread::Builder::new()
                .stack_size(MEASURED_STACK_BYTES)
                .spawn(move || {
                    let result = check_text_on_current_thread(
                        "deep.bnt",
                        source.as_bytes(),
                        CheckOptions {
                            require_main: false,
                            deny_warnings: false,
                        },
                    );
                    assert!(
                        result.diagnostics.is_empty(),
                        "{shape}: {:?}",
                        result.diagnostics
                    );
                    let program = result
                        .program
                        .as_ref()
                        .expect("check must produce a program");
                    let core = crate::ir::desugar::desugar(
                        &program.modules,
                        &program.asts,
                        &program.resolved,
                        &program.types,
                    )
                    .expect("desugaring must succeed");
                    let lower =
                        crate::ir::decision::lower_program(&core).expect("lowering must succeed");
                    let compiled =
                        crate::bytecode::codegen::codegen(&lower, Arc::clone(&result.sources))
                            .expect("code generation must succeed");
                    // AST と IR をスレッドの外へ返さず、破棄の退行も同じ上限の中で捕まえる
                    // （設計書 02-03「Nesting depth」）。
                    drop((compiled, lower, core, result));
                })
                .expect("measured-stack thread must start")
                .join()
                .expect("stages must finish on the measured stack");
        }
    }

    #[test]
    fn stages_fit_the_measured_stack_for_statement_sequences() {
        assert_stages_fit_measured_stack(&["statements"]);
    }

    #[test]
    #[ignore = "long: wide expressions require repeated type and liveness traversal"]
    fn stages_fit_the_measured_stack_for_flat_sequences() {
        assert_stages_fit_measured_stack(&["list", "arguments", "fields"]);
    }

    #[test]
    fn stages_fit_the_measured_stack_through_deep_branches() {
        assert_stages_fit_measured_stack(&[
            "if",
            "else-if",
            "match-body",
            "match-subject",
            "if-comparison",
            "else-if-comparison",
            "match-integer-body",
            "match-integer-subject",
        ]);
    }

    #[test]
    fn stages_fit_the_measured_stack_through_guard_fallbacks() {
        assert_stages_fit_measured_stack(&["guards"]);
    }

    #[test]
    fn stages_fit_the_measured_stack_through_deep_operators() {
        assert_stages_fit_measured_stack(&[
            "call",
            "binary-right",
            "binary-left",
            "pipe",
            "unary",
            "parentheses",
        ]);
    }

    #[test]
    #[ignore = "long: nested record types require repeated traversal"]
    fn stages_fit_the_measured_stack_through_deep_records() {
        assert_stages_fit_measured_stack(&["record", "record-base"]);
    }

    #[test]
    #[ignore = "long: nested Lazy types require repeated traversal"]
    fn stages_fit_the_measured_stack_through_deep_blocks() {
        assert_stages_fit_measured_stack(&["lambda", "with", "lazy", "handle", "try"]);
    }

    #[test]
    fn stages_fit_the_measured_stack_through_recursive_types() {
        assert_stages_fit_measured_stack(&["list-type", "function-type"]);
    }

    #[test]
    #[ignore = "long: nested pattern coverage is expensive"]
    fn stages_fit_the_measured_stack_through_nested_patterns() {
        assert_stages_fit_measured_stack(&["constructor-pattern", "list-pattern"]);
    }

    #[test]
    #[ignore = "long: nested list types and pattern coverage are expensive"]
    fn stages_fit_the_measured_stack_through_nested_lists() {
        assert_stages_fit_measured_stack(&["nested-list"]);
    }

    #[test]
    fn u3_sources_import_names_and_record_tags_pass_check() {
        // 関門: 公開の検査で標準ライブラリの各モジュールを実際に読み、利用者から見える型と取り込み名を
        // 守る。ソースと Rust の表の照合は、型検査や Clock の別名の取り込みには届かない。
        let main = "function main() -> Unit\nend function\n";
        let mut source = String::new();
        for module in crate::prelude::STDLIB.iter().filter(|m| !m.prelude) {
            let import = format!(
                "import Benitoite.{}{}\n",
                if module.unofficial { "Unofficial." } else { "" },
                module.path.join(".")
            );
            let alone = check_files(
                &[("main.bnt", (import.clone() + main).as_bytes())],
                opts(false),
            );
            assert_eq!(
                alone.error_count(),
                0,
                "{}: {:#?}",
                module.path.join("."),
                alone.diagnostics
            );
            assert!(alone.program.is_some());
            source.push_str(&import);
        }
        source.push_str(main);
        let result = check_files(&[("main.bnt", source.as_bytes())], opts(false));
        assert_eq!(result.error_count(), 0, "{:#?}", result.diagnostics);
        let program = result.program.unwrap();
        assert_eq!(
            program.modules.iter().count(),
            crate::prelude::STDLIB.len() + 1
        );
        for name in [
            "IO.File.Info",
            "IO.Process.Command",
            "IO.Process.Output",
            "Json.ParseError",
            "Csv.ParseError",
            "Time.Instant",
            "Time.DateTime",
            "Network.Http.Request",
            "Network.Http.Response",
            "Network.Http.ClientRequest",
        ] {
            let id = program
                .resolved
                .stdlib(&format!("Benitoite.{name}"))
                .unwrap();
            let record = program.types.adts.get(id).unwrap();
            assert!(record.record.is_some(), "{name}");
            assert_eq!(record.ctors.len(), 1, "{name}");
            assert_eq!(
                record.ctors[0].tag,
                crate::builtin_catalog::table::tags::RECORD,
                "{name}"
            );
        }
        for name in [
            "Time",
            "IO.Random",
            "Path",
            "Json",
            "Regex",
            "Csv",
            "Encoding",
            "Hash",
            "Network.Http",
        ] {
            let wrong = format!("import Benitoite.{name}\n{main}");
            let result = check_files(&[("main.bnt", wrong.as_bytes())], opts(false));
            assert_eq!(result.error_count(), 1, "{name}: {:#?}", result.diagnostics);
            assert_eq!(result.diagnostics[0].code, Some(DiagCode::E0321));
        }
        let prelude = r#"
function bytes() -> Bytes
  return Bytes.empty()
end function
function order() -> ByteOrder
  return ByteOrder.LittleEndian
end function
function kind(error: NetworkError) -> NetworkErrorKind
  return NetworkError.kind(error)
end function
function main() -> Unit
end function
"#;
        let result = check_files(&[("main.bnt", prelude.as_bytes())], opts(false));
        assert_eq!(result.error_count(), 0, "{:#?}", result.diagnostics);
        assert!(result.program.is_some());
        let clock = r#"
import Benitoite.Unofficial.IO.Clock
import Benitoite.Unofficial.Time
function now() -> Time.Instant uses Clock.Time
  return Clock.now()
end function
function main() -> Unit
end function
"#;
        let result = check_files(&[("main.bnt", clock.as_bytes())], opts(false));
        assert_eq!(result.error_count(), 0, "{:#?}", result.diagnostics);
        assert!(result.program.is_some());
    }
    #[test]
    fn checking_sorts_each_stage_and_stops_before_later_errors() {
        let positions_of = |result: &CheckResult| {
            result
                .diagnostics
                .iter()
                .map(|d| {
                    let span = d.primary.as_ref().unwrap().span;
                    (span.file, span.start)
                })
                .collect::<Vec<_>>()
        };
        let result = check_files(&[
            ("main.bnt", b"import Lib.Text\nfunction main() -> Unit\n bind _ <- missing1\n bind _ <- missing2\nend function\n"),
            ("Lib/Text.bnt", b"public function text() -> Unit\n bind _ <- missing3\n bind _ <- missing4\nend function\n"),
        ], opts(false));
        assert!(result.program.is_none());
        assert_eq!(result.diagnostics.len(), 4, "{:?}", result.diagnostics);
        assert!(
            result
                .diagnostics
                .iter()
                .all(|d| d.code == Some(DiagCode::E0301))
        );
        let positions = positions_of(&result);
        assert!(positions.windows(2).all(|p| p[0] <= p[1]));
        assert_eq!(positions[0].0, FileId(0));
        assert!(positions[2].0 > positions[1].0);
        // 関数の前後に誤りのある定数を置き、定数と関数のどちらを先に検査しても、
        // 並べ替えがなければ位置の順にならないようにする。
        // 名前解決の例だけでは、ソース上の順に並べ直さない退行を捕まえない。
        let result = check_files(
            &[("main.bnt", b"const a: Integer = \"x\"\nfunction main() -> Unit\n bind n: Integer <- \"function\"\nend function\nconst b: Integer = \"y\"\n")],
            opts(false),
        );
        assert!(result.program.is_none());
        assert_eq!(result.diagnostics.len(), 3, "{:?}", result.diagnostics);
        assert!(
            result
                .diagnostics
                .iter()
                .all(|d| d.code == Some(DiagCode::E0401))
        );
        let positions = positions_of(&result);
        assert!(positions.windows(2).all(|p| p[0] <= p[1]), "{positions:?}");
        let result = check_files(
            &[
                (
                    "main.bnt",
                    b"import Lib.Text\nfunction main() -> Unit\n bind <-\nend function\n",
                ),
                (
                    "Lib/Text.bnt",
                    b"public function text() -> Integer\n return \"bad\"\nend function\n",
                ),
            ],
            opts(false),
        );
        assert!(result.error_count() > 0);
        assert!(
            result
                .diagnostics
                .iter()
                .all(|d| d.code != Some(DiagCode::E0401))
        );
    }
    #[test]
    fn warnings_are_kept_until_the_last_reached_stage_and_prelude_warnings_are_removed() {
        let source = b"@deprecated(\"old\")\nfunction old() -> Integer\n return 1\nend function\nfunction main() -> Unit\n bind _ <- old()\nend function\n";
        for deny in [false, true] {
            let result = check_text("main.bnt", source, opts(deny));
            assert_eq!(result.diagnostics.len(), 1, "{:?}", result.diagnostics);
            assert_eq!(result.diagnostics[0].code, Some(DiagCode::W0301));
            assert_eq!(result.program.is_some(), !deny);
            assert_eq!(result.error_count(), usize::from(deny));
            assert_eq!(result.warning_count(), usize::from(!deny));
            assert!(
                result
                    .diagnostics
                    .iter()
                    .filter(|d| d.is_warning())
                    .all(|d| result
                        .sources
                        .get(d.primary.as_ref().unwrap().span.file)
                        .unwrap()
                        .kind()
                        != crate::base::SourceKind::Prelude)
            );
        }
        let name_error = String::from_utf8(source.to_vec())
            .unwrap()
            .replace("bind _ <- old()", "bind _ <- old()\n bind _ <- missing");
        let type_error = String::from_utf8(source.to_vec())
            .unwrap()
            .replace("bind _ <- old()", "bind _: String <- old()");
        for source in [name_error, type_error] {
            let result = check_text("main.bnt", source.as_bytes(), opts(true));
            assert!(result.program.is_none());
            assert!(result.diagnostics.iter().all(|d| !d.is_warning()));
            assert!(
                result
                    .diagnostics
                    .iter()
                    .any(|d| d.code == Some(DiagCode::W0301) && d.is_error())
            );
            assert_eq!(result.error_count(), 2, "{:?}", result.diagnostics);
        }
    }
    #[test]
    fn missing_entry_does_not_assign_a_prelude_id_and_main_is_optional() {
        let result = check_files(&[], opts(false));
        assert!(result.entry.is_none());
        assert!(result.program.is_none());
        assert_eq!(result.diagnostics[0].code, Some(DiagCode::E0101));
        let result = check_text(
            "Lib/Text.bnt",
            b"public function value() -> Integer\n return 1\nend function",
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert!(result.program.is_some(), "{:?}", result.diagnostics);
        assert_eq!(
            result.sources.get(result.entry.unwrap()).unwrap().name(),
            "Lib/Text.bnt"
        );
    }
    fn check_depth_boundary(
        name: &str,
        max: usize,
        options: CheckOptions,
        source: impl Fn(usize) -> String,
    ) {
        for depth in [max, max + 1] {
            let source = source(depth);
            let result = check_text("deep.bnt", source.as_bytes(), options);
            if depth == max {
                assert!(
                    result.diagnostics.is_empty(),
                    "{name} at {depth}: {:?}",
                    result.diagnostics
                );
                assert!(result.program.is_some(), "{name} at {depth}");
            } else {
                assert!(result.program.is_none(), "{name} at {depth}");
                assert!(
                    result
                        .diagnostics
                        .iter()
                        .any(|d| d.code == Some(DiagCode::E0208)),
                    "{name} at {depth}: {:?}",
                    result.diagnostics
                );
            }
        }
    }
    #[test]
    fn deep_expressions_check_at_the_parser_depth_limit() {
        // spec: 02-03 Nesting depth
        // 関門: 段のスレッドで、構文の上限まで型検査できる契約を守る。型検査だけの
        // 既定のスレッドのテストは上限より浅く、構文解析との接続を確かめない。
        // 外側は関数(1)、ブロック(2)、bind(3)、値の式(4)。各形の最深部は k * n + c。
        for (name, prefix, leaf, suffix, k, c) in [
            // 括弧と二項演算の右辺で二段ずつ増え、葉は 4 + 2n。
            ("binary", "(1 + ", "1", ")", 2, 4),
            // 括弧一つで一段増え、葉は 4 + n。
            ("parentheses", "(", "1", ")", 1, 4),
            // ラムダのブロック、bind、その値で三段増え、葉は 4 + 3n。
            (
                "lambda",
                "lambda()\n bind _ <- ",
                "()",
                "\nend lambda",
                3,
                4,
            ),
            // if のブロックと最初の文で二段増え、葉は 4 + 2n。
            ("if", "if true then ", "1", " else 0 end if", 2, 4),
            // 最初の分岐、ブロック、文で三段増える。最後の match は深さ
            // 4 + 3(n - 1)、二番目の分岐の値はさらに四段下なので 3n + 5。
            (
                "match-body",
                "match true with\n case true -> ",
                "1",
                "\n case false -> 0\n end match",
                3,
                5,
            ),
            // 対象で一段増える。最後の match は 4 + (n - 1)、
            // 二番目の分岐の値がさらに四段下なので n + 7。
            (
                "match-scrutinee",
                "match ",
                "true",
                " with\n case true -> true\n case false -> false\n end match",
                1,
                7,
            ),
        ] {
            let max = (usize::try_from(crate::syntax::parser::MAX_DEPTH).unwrap() - c) / k;
            check_depth_boundary(name, max, opts(false), |depth| {
                let nested = format!("{}{leaf}{}", prefix.repeat(depth), suffix.repeat(depth));
                format!("function main() -> Unit\n bind _ <- {nested}\nend function\n")
            });
        }
    }
    #[test]
    #[ignore = "long: 構文の上限直前のリストと構成子のパターンを検査する（約26秒）"]
    fn deep_patterns_check_at_the_parser_depth_limit() {
        // spec: 02-03 Nesting depth
        // spec: 01-05 Exhaustiveness checking
        // 関門: 深いパターンの網羅性の判定まで、段のスレッドで上限内の入力を検査する。
        // 関数(1)、ブロック(2)、match の式文(3)。パターンは節ごとに一段を数える。
        // リストは n 個のリスト、葉の _、次の分岐の _ の合計 n + 2 節で k=1, c=5。
        // 構成子は n 個の構成子と葉の _ の n + 1 節で k=1, c=4。
        for (name, k, c) in [("list", 1, 5), ("constructor", 1, 4)] {
            let max = (usize::try_from(crate::syntax::parser::MAX_DEPTH).unwrap() - c) / k;
            check_depth_boundary(
                name,
                max,
                CheckOptions {
                    require_main: false,
                    deny_warnings: false,
                },
                |depth| {
                    if name == "list" {
                        // 引数の型は深さ 3 + n なので、パターンのほうが先に上限に達する。
                        let ty = format!("{}Integer{}", "List[".repeat(depth), "]".repeat(depth));
                        let pat = format!("{}_{}", "[".repeat(depth), "]".repeat(depth));
                        format!(
                            "function f(n: {ty}) -> Unit\n match n with\n case {pat} -> ()\n case _ -> ()\n end match\nend function\n"
                        )
                    } else {
                        let pat = format!("{}_{}", "L.Mk(".repeat(depth), ")".repeat(depth));
                        format!(
                            "data L\n Mk(L)\nend data\nfunction f(n: L) -> Unit\n match n with\n case {pat} -> ()\n end match\nend function\n"
                        )
                    }
                },
            );
        }
    }
    #[test]
    fn long_list_patterns_and_boolean_matrix_check_near_the_depth_limit() {
        // spec: 02-03 Nesting depth
        // spec: 01-05 Exhaustiveness checking
        // 関門: 入れ子が浅くても節の多いパターンで、有用性の判定がスタックを溢れさせず
        // 検査を終える契約を守る。深いパターンだけでは長い列と多数の行の組合せに届かない。
        let limit = usize::try_from(crate::syntax::parser::MAX_DEPTH).unwrap();
        let match_depth = 3; // 関数(1)、ブロック(2)、match の式文(3)。
        // リスト自身一節、要素の節、次の分岐の _ 一節を、match の深さに加える。
        let elements = limit - match_depth - 2;
        let flat = format!(" case [{}] -> ()\n", vec!["_"; elements].join(", "));
        // 正方形の行列で、行ごとにリスト自身一節と列の節を数え、最後に _ 一節を置く。
        let mut side = 1;
        while match_depth + (side + 1) * (side + 2) < limit {
            side += 1;
        }
        let mut matrix = String::new();
        let significant_bits = usize::try_from(usize::BITS - (side - 1).leading_zeros()).unwrap();
        for row in 0..side {
            // 行番号を真偽値の列として表し、互いに覆われない行を作る。
            let values = (0..side)
                .map(|column| {
                    if column >= significant_bits {
                        "_"
                    } else if row & (1 << column) == 0 {
                        "false"
                    } else {
                        "true"
                    }
                })
                .collect::<Vec<_>>();
            matrix.push_str(&format!(" case [{}] -> ()\n", values.join(", ")));
        }
        for (ty, arms) in [("Integer", flat), ("Boolean", matrix)] {
            let source = format!(
                "function f(n: List[{ty}]) -> Unit\n match n with\n{arms} case _ -> ()\n end match\nend function\n"
            );
            let result = check_text(
                "long.bnt",
                source.as_bytes(),
                CheckOptions {
                    require_main: false,
                    deny_warnings: false,
                },
            );
            assert!(
                result.diagnostics.is_empty(),
                "{ty}: {:?}",
                result.diagnostics
            );
            assert!(result.program.is_some(), "{ty}");
        }
    }
    #[test]
    fn deep_if_and_else_if_check_on_the_stage_stack() {
        // if の then の中に次の if を置き、else if の分岐も含める。
        // 構文解析器は if の式とその文の二段を数えるため、490 個で上限 1000 の近くになる。
        let depth = 490;
        let mut source = String::from("function main() -> Unit\n");
        source.push_str(&" if true then\n".repeat(depth));
        source.push_str(" ()\n");
        source.push_str(&" else if false then\n ()\n else\n ()\n end if\n".repeat(depth));
        source.push_str("end function\n");
        let result = check_text("deep.bnt", source.as_bytes(), opts(false));
        assert!(result.program.is_some(), "{:?}", result.diagnostics);
    }
    // 関門: 値化・パイプ・不正な引数を混ぜた入力で、位置の式の拒否後も独立した型診断を一度に返す。
    // 展開単体では、パイプラインが型検査を止める退行を捉えられない。
    #[test]
    fn source_location_errors_do_not_hide_independent_type_errors() {
        use crate::diag::DiagCode as C;
        for (source, expected) in [
            (
                r#"function main() -> Unit
  bind f <- SourceLocation.here
  bind x: Integer <- "not an integer"
end function
"#,
                vec![C::E0467, C::E0401],
            ),
            (
                r#"import Benitoite.Unofficial.IO.Console

function apply(f: function() -> SourceLocation.Location) -> SourceLocation.Location
  return f()
end function

function main() -> Unit uses Console.Write
  bind f <- SourceLocation.here
  bind g <- apply(SourceLocation.here)
  bind h <- () |> SourceLocation.here
  bind i <- () |> SourceLocation.here()
  bind j <- SourceLocation.here(1)
  bind k <- SourceLocation.here(x: 1)
  bind m <- SourceLocation.here(_)
end function
"#,
                vec![
                    C::E0467,
                    C::E0467,
                    C::E0467,
                    C::E0467,
                    C::E0402,
                    C::E0451,
                    C::E0402,
                ],
            ),
            (
                r#"const loc: function() -> SourceLocation.Location = SourceLocation.here

function main() -> Unit
  return ()
end function
"#,
                vec![C::E0467],
            ),
            (
                r#"import Benitoite.Unofficial.IO.Console

const locs: List[function() -> SourceLocation.Location] = [SourceLocation.here]
const count: Integer = List.length(locs)
const again: List[function() -> SourceLocation.Location] = locs

function main() -> Unit uses Console.Write
  Console.writeLine(Integer.toString(List.length(again)))
end function
"#,
                vec![C::E0467, C::E0433],
            ),
            (
                r#"import Benitoite.Unofficial.IO.Console

function noisy() -> Integer uses Console.Write
  Console.writeLine("x")
  return 1
end function

function main() -> Unit uses IO.All
  bind h <- () |> SourceLocation.here(noisy())
end function
"#,
                vec![C::E0467],
            ),
            (
                r#"import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  bind f <- SourceLocation.here
  bind n: Integer <- f
  match f with
    case Option.Some(v) -> Console.writeLine(v)
    case _ -> ()
  end match
end function
"#,
                // 後の注釈で決まった仮の型を根拠に、パターンの不一致を重ねない。
                vec![C::E0467],
            ),
        ] {
            let result = check_text("main.bnt", source.as_bytes(), opts(false));
            let codes: Vec<_> = result
                .diagnostics
                .iter()
                .filter(|d| d.is_error())
                .filter_map(|d| d.code)
                .collect();
            assert_eq!(codes, expected, "{:?}", result.diagnostics);
            assert!(
                !result.diagnostics.iter().any(|d| d.code == Some(C::W0501)),
                "{:?}",
                result.diagnostics
            );
            assert!(result.program.is_none());
        }
        // 同じファイルの独立した関数の警告は抑えない。
        let source = "function main() -> Unit uses IO.All\n bind f <- SourceLocation.here\nend function\nfunction independent() -> Unit uses IO.All\n ()\nend function\n";
        let result = check_text("main.bnt", source.as_bytes(), opts(false));
        assert_eq!(
            result
                .diagnostics
                .iter()
                .filter_map(|d| d.code)
                .collect::<Vec<_>>(),
            [C::E0467, C::W0501],
            "{:?}",
            result.diagnostics
        );
        let warning = result
            .diagnostics
            .iter()
            .find(|d| d.code == Some(C::W0501))
            .unwrap();
        assert_eq!(
            warning.primary.as_ref().unwrap().span.start.0 as usize,
            source.rfind("IO.All").unwrap()
        );
        assert!(result.program.is_none());
    }
}
