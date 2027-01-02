//! `ide` のワークスペースの読み込み。
//!
//! 根の下の `.bnt` のファイルを `test <dir>` と同じ決まりで集め（`package.bnt` という名のファイルと、
//! 根より下で `package.bnt` を直下に持つディレクトリの下を除く。設計書 06-01「Specifying directories
//! (first release)」）、入口のファイルはファイルごとに、モジュールのファイルは全てを `import` する
//! 仮の入口から読む。どれもプロジェクトの形の入口なので、根の `package.bnt` とその依存は、
//! 根に `main.bnt` が無くても読む（設計書 06-09「Settings file checking」）。

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use benitoite_core::diag::Diagnostic;
use benitoite_core::diag::panic;
use benitoite_core::external_decl::ExternalChecker;
use benitoite_core::ide::relocate::{self, WorkspaceDiagnostic};
use benitoite_core::ide::snapshot::Snapshot;
use benitoite_core::ide::workspace::{FileClass, classify, file_key, relative_key};
use benitoite_core::ide::{LineColumn, Message, MessageKind, SourcePosition};
use benitoite_core::modules::{DirEntryName, EntryForm, EntrySpec, ModuleFs};
use benitoite_core::pipeline::{self, CheckOptions, CheckRequest};

use crate::cli::filesystem::{RealFs, root_display_name};

use super::super::args::{PathTool, collect_bnt_files};
use super::report::Skipped;
use super::text;

/// 仮の入口のファイルの名前。NUL を含むのでディスクのファイルと重ならず、OS に渡らない
/// （`test` が空のプロジェクトの設定を検査する仮の入口と同じ考え方）。
pub const WORKSPACE_ENTRY_NAME: &str = "\0benitoite-ide-workspace";

/// 入口のファイル一つ。
#[derive(Clone, Debug)]
pub struct PlannedEntry {
    /// ファイルの鍵（根からの正規化した相対パス）
    pub key: String,
    pub spec: EntrySpec,
}

/// 仮の入口の `import` 一つと、読むモジュールのファイル。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct WorkspaceImport {
    /// `ide` が付けた別名（`M1` など）
    pub alias: String,
    /// モジュールの名前（`Lib.Price`）
    pub module: String,
    /// モジュールのファイルの鍵
    pub key: String,
}

/// 全てのモジュールのファイルを `import` する仮の入口。
#[derive(Clone, Debug)]
pub struct WorkspaceEntry {
    pub spec: EntrySpec,
    pub source: Vec<u8>,
    pub imports: Vec<WorkspaceImport>,
}

/// 集めたワークスペースのファイルの鍵（入口のファイル、仮の入口が読むモジュールのファイル、根の
/// `package.bnt`）。書く前に集め直した一覧と比べる。
pub fn file_keys(plan: &Plan) -> std::collections::BTreeSet<String> {
    let mut keys: std::collections::BTreeSet<String> =
        plan.entries.iter().map(|entry| entry.key.clone()).collect();
    if let Some(workspace) = &plan.workspace {
        keys.extend(workspace.imports.iter().map(|import| import.key.clone()));
    }
    if plan.root_has_config {
        keys.insert(benitoite_core::modules::package::CONFIG_NAME.to_owned());
    }
    keys
}

/// 読み込みの計画。
#[derive(Clone, Debug)]
pub struct Plan {
    /// ファイルを読むときの根（作業ディレクトリからの相対か絶対のパス）
    pub root: PathBuf,
    /// 書いた根の字面（`--root` を書かなければ `.`）。表示のパスはこの字面から作る
    pub written_root: PathBuf,
    /// `--root` を書いたか（表示のパスの形を決める）
    pub root_written: bool,
    /// 入口かモジュールに分けたワークスペースの `.bnt` のファイルの数
    pub files: usize,
    pub entries: Vec<PlannedEntry>,
    pub workspace: Option<WorkspaceEntry>,
    /// 集め方から分かる警告（根からのパスの先頭の段が `Benitoite` のファイル）
    pub messages: Vec<Message>,
    /// 読み飛ばしたファイル（`workspace.skipped`）。表示のパスの順
    pub skipped: Vec<Skipped>,
    /// ファイルを集めたときに、根に `package.bnt` があったか
    pub root_has_config: bool,
}

/// `workspace.skipped` の理由: 辿らないシンボリックリンク（`test` と同じく集めない）。
pub const SKIPPED_SYMLINK: &str = "symlink";
/// `workspace.skipped` の理由: 根からのパスの先頭の段が、読めなかった依存の別名と同じファイル。
pub const SKIPPED_DEPENDENCY_ALIAS: &str = "dependencyAliasFailed";
/// `workspace.skipped` の理由: 依存のハッシュが合わず、仮の入口が `import` を読まなかったファイル。
pub const SKIPPED_HASH_MISMATCH: &str = "dependencyHashMismatch";

/// 仮の入口のプログラムの診断一つの扱い。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Relocation {
    /// そのまま示す
    Kept,
    /// 捨てる（仮の入口を指す警告）
    Dropped,
    /// `ide` が作った文の誤り（`internalError`）
    Internal,
    /// 主の位置をモジュールのファイル（鍵 `key`）の先頭に移し、注記 `note` を添える
    /// （JSON では `relocatedFrom: "workspaceEntry"`）。移した先の位置は `Plan::moved_position` で決める
    Moved { key: String, note: &'static str },
}

/// 検査の後に分かる、読み飛ばしたモジュールのファイル（読み込みに失敗した依存の別名で始まる
/// モジュールのファイルと、依存のハッシュが合わないときの全てのモジュールのファイル）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct CheckedSkips {
    /// W1103（`dependencyAliasFailed`）。表示のパスの順
    pub messages: Vec<Message>,
    /// 表示のパスの順
    pub skipped: Vec<Skipped>,
    /// 依存のハッシュが合わなかったときに、ハッシュの誤りの診断に添える注記
    pub hash_note: Option<String>,
}

impl Plan {
    /// 位置の形の対象のパス（作業ディレクトリからの相対か絶対のパス。`--root` を書いても根からの
    /// 相対に読み替えない）を、ワークスペースのファイルの鍵に引き当てる。ワークスペースに無いファイルは
    /// 誤り `fileNotInWorkspace` にする。
    pub fn target_file(&self, cwd: &Path, path: &str) -> Result<String, Box<Message>> {
        let absolute = |path: &Path| {
            if path.is_absolute() {
                path.to_path_buf()
            } else {
                cwd.join(path)
            }
        };
        let key = file_key(&absolute(&self.root), &absolute(Path::new(path)));
        let known = |key: &str| {
            self.entries.iter().any(|entry| entry.key == key)
                || self
                    .workspace
                    .iter()
                    .flat_map(|workspace| &workspace.imports)
                    .any(|import| import.key == key)
        };
        match key {
            Some(key) if known(&key) => Ok(key),
            Some(_) | None => {
                let mut message = Message::new(
                    MessageKind::FileNotInWorkspace,
                    text::FILE_NOT_IN_WORKSPACE.replace("{path}", path),
                );
                message.help.push(text::WORKSPACE_FILES_HELP.replace(
                    "{root}",
                    &root_text(&self.written_root).display().to_string(),
                ));
                Err(Box::new(message))
            }
        }
    }

    /// 位置の形の行と列を、答えに使うプログラムのソースで確かめる。行や列がファイルの外なら
    /// 誤り `noNameAtPosition` にする。`display` は対象に書いたパス。
    pub fn check_position(
        source: &benitoite_core::base::Source,
        display: &str,
        line: u32,
        column: Option<u32>,
    ) -> Result<benitoite_core::base::BytePos, Box<Message>> {
        benitoite_core::ide::target::locate(source, line, column).ok_or_else(|| {
            let detail = match column {
                Some(column) => text::POSITION_OUTSIDE_FILE
                    .replace("{line}", &line.to_string())
                    .replace("{column}", &column.to_string()),
                None => text::LINE_OUTSIDE_FILE.replace("{line}", &line.to_string()),
            };
            Box::new(Message::new(
                MessageKind::NoNameAtPosition,
                detail.replace("{path}", display),
            ))
        })
    }

    /// 仮の入口のプログラム（`snapshots` の入口の無いもの）が読まなかったモジュールのファイルを、
    /// 読み込みの出力の値から理由ごとに分ける。依存のハッシュが合わなかったときは、全ての読まなかった
    /// ファイルを `dependencyHashMismatch` にし、W1103 を付けない。そうでなければ、根からのパスの先頭の
    /// 段が読めなかった依存の別名と同じファイルにだけ W1103 を付ける。ほかの理由で読まなかったファイル
    /// （読み込みの誤りで止まったときなど）はここでは扱わない。
    pub fn skipped_after_check(&self, snapshots: &[Snapshot]) -> CheckedSkips {
        let mut skips = CheckedSkips::default();
        let (Some(workspace), Some(snapshot)) = (
            &self.workspace,
            snapshots.iter().find(|snapshot| snapshot.entry.is_none()),
        ) else {
            return skips;
        };
        let Some(stages) = snapshot.result.ide.as_ref() else {
            return skips;
        };
        for import in &workspace.imports {
            if snapshot.files.contains_key(&import.key) {
                continue;
            }
            let path = self.display(&import.key);
            if stages.imports_skipped_for_hashes {
                skips.skipped.push(Skipped {
                    path,
                    reason: SKIPPED_HASH_MISMATCH,
                });
                continue;
            }
            // 依存の別名はモジュールの名前の最初の段（根の直下の `Dep.bnt` はモジュール `Dep`）
            let first = import.module.split('.').next().unwrap_or_default();
            if stages.failed_dependency_aliases.contains(first) {
                let mut message = Message::new(
                    MessageKind::DependencyAliasFailed,
                    text::DEPENDENCY_ALIAS_FAILED.replace("{alias}", first),
                );
                message.location = Some(file_start(&path));
                skips.messages.push(message);
                skips.skipped.push(Skipped {
                    path,
                    reason: SKIPPED_DEPENDENCY_ALIAS,
                });
            }
        }
        let unread = skips
            .skipped
            .iter()
            .filter(|skipped| skipped.reason == SKIPPED_HASH_MISMATCH)
            .count();
        if unread > 0 {
            let note = if unread == 1 {
                text::HASH_MISMATCH_NOTE_ONE
            } else {
                text::HASH_MISMATCH_NOTE_MANY
            };
            skips.hash_note = Some(note.replace("{count}", &unread.to_string()));
        }
        skips
    }

    /// 仮の入口のプログラム `snapshot` の診断 `diagnostic` の扱い（`ide` が作った文の誤り、捨てる警告、
    /// モジュールのファイルへ移す誤り、そのまま示す診断）。移すときは、その `import` が読もうとした
    /// モジュールのファイルの鍵を返す。
    pub fn relocation(&self, snapshot: &Snapshot, diagnostic: &Diagnostic) -> Relocation {
        match relocate::classify(snapshot, diagnostic) {
            WorkspaceDiagnostic::Kept => Relocation::Kept,
            WorkspaceDiagnostic::Dropped => Relocation::Dropped,
            WorkspaceDiagnostic::Internal => Relocation::Internal,
            WorkspaceDiagnostic::Relocated { import } => self
                .workspace
                .as_ref()
                .and_then(|workspace| workspace.imports.get(import))
                .map_or(Relocation::Internal, |import| Relocation::Moved {
                    key: import.key.clone(),
                    note: text::RELOCATED_FROM_WORKSPACE_ENTRY,
                }),
        }
    }

    /// 移した診断の主の位置: モジュールのファイル `key` の先頭（1 行 1 列）。
    pub fn moved_position(&self, key: &str) -> SourcePosition {
        file_start(&self.display(key))
    }

    /// 根からの相対パス `relative` の表示のパス。`--root` を書いたときは `sourcePaths` の形
    /// （整えた根の字面に根からのパスを続ける）、書かないときは根からのパスだけにする。
    /// どちらも作業ディレクトリからの相対なので、そのまま次の操作の対象に渡せる。
    pub fn display(&self, relative: &str) -> String {
        display(&self.written_root, self.root_written, relative)
    }

    /// `workspace.root` の欄の値。書いた根の字面を表示のパスと同じ決まりで整えたもの
    /// （`--root` を書かなければ `.`）。
    pub fn root_text(&self) -> String {
        root_text(&self.written_root).display().to_string()
    }
}

fn display(root: &Path, root_written: bool, relative: &str) -> String {
    if root_written {
        root_text(root).join(relative).display().to_string()
    } else {
        relative.to_owned()
    }
}

// 表示に使う根の字面。`sourcePaths` の決まり（重なった `/` と途中の `.` を落とす）で整え、さらに先頭の
// `./` を落とす（`--root=./shop/` は `shop`）。根そのものが `.` なら `.` のまま残す。
fn root_text(root: &Path) -> PathBuf {
    let display = root_display_name(root);
    match display.strip_prefix(".") {
        Ok(rest) if !rest.as_os_str().is_empty() => rest.to_path_buf(),
        Ok(_) | Err(_) => display,
    }
}

/// ワークスペースのファイルを集め、入口ごとの読み方を決める。読めないディレクトリがあれば、
/// その表示のパスと理由を返す。相対のパスはプロセスの作業ディレクトリから読む（試験の入口）。
pub fn plan(root: Option<&Path>) -> Result<Plan, (PathBuf, io::Error)> {
    plan_from(Path::new(""), root)
}

/// `plan` の本体。相対のパスを `base`（CLI の作業ディレクトリ。空ならプロセスの作業ディレクトリ）から
/// 読む。表示のパスは書いた根の字面から作るので、`base` に依らない。読めないディレクトリのパスも、
/// 表示のパスと同じ決まりで書いた根の字面から示す。
pub fn plan_from(base: &Path, root: Option<&Path>) -> Result<Plan, (PathBuf, io::Error)> {
    let root_written = root.is_some();
    let written_root = root.map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    let root = base.join(&written_root);
    let collected = collect_bnt_files(&root, PathTool::Test).map_err(|(path, error)| {
        let shown = match path.strip_prefix(&root) {
            Ok(rest) if rest.as_os_str().is_empty() => root_text(&written_root),
            Ok(rest) => PathBuf::from(display(
                &written_root,
                root_written,
                &rest.to_string_lossy(),
            )),
            Err(_) => path,
        };
        (shown, error)
    })?;
    let mut entries = Vec::new();
    let mut modules = Vec::new();
    let mut messages = Vec::new();
    let show = |key: &str| display(&written_root, root_written, key);
    for path in &collected.paths {
        // 集めたパスは根の字面を接頭辞に持つ。根を外してから鍵にするので、根の字面の `..` を解かない
        let Some(key) = path.strip_prefix(&root).ok().and_then(relative_key) else {
            continue;
        };
        let segments: Vec<&str> = key.split('/').collect();
        match classify(&segments) {
            FileClass::Module { name } => modules.push((name.join("."), key)),
            FileClass::Entry { stdlib_prefixed } => {
                if stdlib_prefixed {
                    messages.push(stdlib_prefixed_warning(&show(&key)));
                }
                entries.push(PlannedEntry {
                    spec: EntrySpec {
                        path: path.clone(),
                        display_name: show(&key),
                        root: root.clone(),
                        requested: root.clone(),
                        form: EntryForm::Project,
                    },
                    key,
                });
            }
        }
    }
    let skipped = collected
        .skipped_links
        .iter()
        .filter_map(|path| path.strip_prefix(&root).ok().and_then(relative_key))
        .map(|key| Skipped {
            path: show(&key),
            reason: SKIPPED_SYMLINK,
        })
        .collect();
    let workspace = (!modules.is_empty() || collected.root_has_config)
        .then(|| workspace_entry(&root, &written_root, root_written, &modules));
    Ok(Plan {
        files: entries.len().saturating_add(modules.len()),
        root,
        written_root,
        root_written,
        entries,
        workspace,
        messages,
        skipped,
        root_has_config: collected.root_has_config,
    })
}

// 最後の段が同じモジュール（`Lib.Price` と `Other.Price`）の名前が重ならないよう、全てに別名を付ける。
fn workspace_entry(
    root: &Path,
    written_root: &Path,
    root_written: bool,
    modules: &[(String, String)],
) -> WorkspaceEntry {
    let mut source = String::new();
    let mut imports = Vec::new();
    for (index, (module, key)) in modules.iter().enumerate() {
        let alias = format!("M{}", index.saturating_add(1));
        source.push_str(&format!("import {module} as {alias}\n"));
        imports.push(WorkspaceImport {
            alias,
            module: module.clone(),
            key: key.clone(),
        });
    }
    WorkspaceEntry {
        spec: EntrySpec {
            path: root.join(WORKSPACE_ENTRY_NAME),
            display_name: display(written_root, root_written, WORKSPACE_ENTRY_NAME),
            root: root.to_path_buf(),
            requested: root.to_path_buf(),
            form: EntryForm::Project,
        },
        source: source.into_bytes(),
        imports,
    }
}

fn stdlib_prefixed_warning(display: &str) -> Message {
    let mut message = Message::new(
        MessageKind::StdlibPrefixedFile,
        text::STDLIB_PREFIXED_FILE.to_owned(),
    );
    message.location = Some(file_start(display));
    message
}

/// ファイルの先頭（1 行 1 列）の位置。
pub fn file_start(display: &str) -> SourcePosition {
    let start = LineColumn {
        line: 1,
        column: 1,
        offset: 0,
    };
    SourcePosition {
        file: display.to_owned(),
        start,
        end: start,
    }
}

/// 仮の入口をディスクの上に重ねる読み込み。仮の入口のパスだけをメモリから返す。
struct WorkspaceFs<'a> {
    entry: &'a Path,
    source: &'a [u8],
}

impl ModuleFs for WorkspaceFs<'_> {
    fn read_file(&self, path: &Path) -> io::Result<Vec<u8>> {
        if path == self.entry {
            Ok(self.source.to_vec())
        } else {
            RealFs.read_file(path)
        }
    }

    fn list_dir(&self, dir: &Path) -> io::Result<Vec<DirEntryName>> {
        RealFs.list_dir(dir)
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        if path == self.entry {
            Ok(path.to_path_buf())
        } else {
            RealFs.canonicalize(path)
        }
    }
}

/// 名前を変える前の検査の間に `ModuleFs` を通してディスクから読んだファイル。書き込む前の読み直しの
/// 比べに使うので、正規化したパスごとに中身の SHA-256 を持つ。標準ライブラリは処理系に埋め込んであり、
/// 仮の入口はメモリに置くので入らない。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ReadFiles {
    pub files: BTreeMap<PathBuf, String>,
    /// 同じ検査の中で二度読み、二度目の中身が一度目と違ったファイル
    pub changed: std::collections::BTreeSet<PathBuf>,
}

/// 書き換えた後の検査で、ディスクのファイルの代わりに読むソース（正規化した絶対のパス → 中身）。
pub type Overlay = BTreeMap<PathBuf, Vec<u8>>;

/// 読んだファイルを記録し、書き換えたソースをディスクの上に重ねる読み込み。
pub(super) struct RecordingFs<'a> {
    pub(super) inner: &'a (dyn ModuleFs + Sync),
    pub(super) overlay: Option<&'a Overlay>,
    pub(super) reads: &'a Mutex<ReadFiles>,
}

impl ModuleFs for RecordingFs<'_> {
    fn read_file(&self, path: &Path) -> io::Result<Vec<u8>> {
        if let Some(overlay) = self.overlay
            && let Ok(canonical) = self.inner.canonicalize(path)
            && let Some(bytes) = overlay.get(&canonical)
        {
            return Ok(bytes.clone());
        }
        let bytes = self.inner.read_file(path)?;
        if !path.as_os_str().as_encoded_bytes().contains(&0)
            && let Ok(mut reads) = self.reads.lock()
        {
            let key = self
                .inner
                .canonicalize(path)
                .unwrap_or_else(|_| path.to_path_buf());
            let hash = super::rename::sha256_hex(&bytes);
            match reads.files.get(&key) {
                Some(known) if *known != hash => {
                    reads.changed.insert(key);
                }
                Some(_) => {}
                None => {
                    reads.files.insert(key, hash);
                }
            }
        }
        Ok(bytes)
    }

    fn list_dir(&self, dir: &Path) -> io::Result<Vec<DirEntryName>> {
        self.inner.list_dir(dir)
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        self.inner.canonicalize(path)
    }
}

/// 検査の選択肢。`ide` は `main` を求めない。外部の関数の照合は、`external` のとき
/// （`diagnostics` と `rename`）だけ `check` と同じ照合器で行い、ほかの読み取りの操作では省く。
fn request<'a>(external: bool) -> CheckRequest<'a> {
    CheckRequest {
        ide: true,
        skip_external_check: !external,
        external_checker: external
            .then_some(&benitoite_wasmhost::external::WasmChecker as &dyn ExternalChecker),
        ..CheckRequest::without_overrides(CheckOptions {
            require_main: false,
            deny_warnings: false,
        })
    }
}

/// 入口のプログラムを検査できなかった理由。
#[derive(Debug)]
pub enum CheckFailure {
    /// 段のスレッドを作れなかった
    Thread(io::Error),
    /// 検査の中で panic した
    Panic(panic::PanicReport),
}

/// 計画の全ての入口のプログラムを、外部の関数の照合を省いて検査する。入口のファイルの順に並べ、
/// 仮の入口を最後に置く。段のスレッドを作れなければ、その理由を返す。
pub fn check_all(plan: &Plan) -> io::Result<Vec<Snapshot>> {
    check_all_with(plan, false, false).map_err(|failure| match failure {
        CheckFailure::Thread(error) => error,
        CheckFailure::Panic(report) => io::Error::other(report.message),
    })
}

/// 計画の全ての入口のプログラムを検査する。`external` なら外部の関数の照合まで行う。
/// 入口のファイルの順に並べ、仮の入口を最後に置く。`dev_panic`（`BENITOITE_DEV_PANIC=check`）なら、
/// 最初に誤りなく検査を通ったプログラムの後で意図して panic を起こし、処理系の不具合の報告を試す
/// （`check` が型検査の後に起こすのと同じ開発用の設定。設計書 06-01「Development settings」）。
pub fn check_all_with(
    plan: &Plan,
    external: bool,
    dev_panic: bool,
) -> Result<Vec<Snapshot>, CheckFailure> {
    check_all_recorded(plan, external, dev_panic, None).map(|(snapshots, _)| snapshots)
}

/// [`check_all_with`] と同じく検査し、`ModuleFs` を通してディスクから読んだファイルを記録する。
/// `overlay` があれば、そのパスのファイルをディスクの代わりにメモリのソースから読む（書き換えた後の検査）。
pub fn check_all_recorded(
    plan: &Plan,
    external: bool,
    dev_panic: bool,
    overlay: Option<&Overlay>,
) -> Result<(Vec<Snapshot>, ReadFiles), CheckFailure> {
    let reads = Mutex::new(ReadFiles::default());
    // 検査の状態と IR の破棄も段のスレッドで行い、深い構造の drop によるスタック超過を防ぐ
    // （設計書 02-01「Function calls and the language implementation stack」）。
    let run = |spec: &EntrySpec, fs: &(dyn ModuleFs + Sync)| {
        pipeline::on_large_stack(|| {
            panic::catch(|| {
                let result = pipeline::check_reachable_with_details(spec, fs, request(external)).0;
                if dev_panic && result.program.is_some() {
                    crate::cli::development_check_panic();
                }
                result
            })
        })
        .map_err(CheckFailure::Thread)?
        .map_err(CheckFailure::Panic)
    };
    let mut snapshots = Vec::new();
    for entry in &plan.entries {
        let fs = RecordingFs {
            inner: &RealFs,
            overlay,
            reads: &reads,
        };
        let result = run(&entry.spec, &fs)?;
        snapshots.push(Snapshot::new(Some(entry.key.clone()), result));
    }
    if let Some(workspace) = &plan.workspace {
        let inner = WorkspaceFs {
            entry: &workspace.spec.path,
            source: &workspace.source,
        };
        let fs = RecordingFs {
            inner: &inner,
            overlay,
            reads: &reads,
        };
        let result = run(&workspace.spec, &fs)?;
        snapshots.push(Snapshot::new(None, result));
    }
    let reads = reads.into_inner().unwrap_or_default();
    Ok((snapshots, reads))
}
