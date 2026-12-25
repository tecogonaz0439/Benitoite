//! 入口のプログラムごとの検査の結果（`Snapshot`）と、結果の合わせ方。
//!
//! 同じファイルを二つ以上のプログラムが読むと、ノードの番号と束縛の番号はプログラムごとに違う。
//! 合わせるときの鍵は番号でなくファイルの鍵（根からの正規化した相対パス）と名前の範囲にする。
//! あるファイルについての答えは、そのファイルを読んだプログラムのうち検査が一番先の段まで進んだ
//! プログラムを正とし、同じ段なら、モジュールのファイルでは仮の入口を、入口のファイルでは
//! そのファイル自身のプログラムを正とする。

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use crate::base::FileId;
use crate::modules::{DependencyPackage, ModuleInfo, ModuleKind, ModuleTable};
use crate::pipeline::CheckResult;

use super::Stage;

/// 入口のプログラム一つの検査の結果。
#[derive(Debug)]
pub struct Snapshot {
    /// 入口のファイルの鍵。全てのモジュールのファイルを読む仮の入口は `None`
    pub entry: Option<String>,
    /// コードの探索の検査（`CheckRequest::ide`）の結果
    pub result: CheckResult,
    /// このプログラムが読んだワークスペースのファイルと標準ライブラリのファイルの鍵 → ファイルの ID
    pub files: BTreeMap<String, FileId>,
    /// 読んだ全てのファイルの ID → ファイルの鍵（`files` のファイルに加え、根の設定のファイルと
    /// 依存のパッケージのファイル）
    pub keys: BTreeMap<FileId, FileKey>,
}

/// 標準ライブラリのファイルの鍵の接頭辞。
pub const STDLIB_KEY_PREFIX: &str = "stdlib:";

/// 依存のパッケージのファイルの鍵の接頭辞。
pub const DEPENDENCY_KEY_PREFIX: &str = "dep:";

/// 根の設定のファイルの鍵（根からのパス）。
pub const CONFIG_KEY: &str = "package.bnt";

/// 結果を合わせるときのファイルの鍵。
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum FileKey {
    /// ワークスペースのファイル（根からの正規化した相対パス）、標準ライブラリ（`stdlib:<モジュール>`）、
    /// 根の設定のファイル（`package.bnt`）
    Plain(String),
    /// 依存のパッケージのファイル
    Dependency(DependencyFile),
}

/// 依存のパッケージのファイル一つの鍵。比べるときはパッケージの名前、正規化した根、根からのパスの
/// 全てを比べる。パッケージの名前は依存の設定の `package` の宣言から取るので、別名が入口ごとに違っても
/// 同じファイルは同じ鍵になる。`package` の宣言の無い依存（読み込みが E0917 で断り、診断に出るのは
/// その `package.bnt` だけである）は別名で鍵を作るので、二つの入口が別の別名で読めば別の鍵になる。
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct DependencyFile {
    /// パッケージの名前（設定に `package` の宣言が無ければ依存の別名）
    pub package: String,
    /// 依存の根の正規化したパス
    pub root: PathBuf,
    /// 依存の根からの相対パス（`/` でつなぐ）
    pub path: String,
}

impl Snapshot {
    /// 検査の結果から、読んだファイルの鍵の表を作る。鍵の作り方は [`module_key`] の一か所で決める。
    pub fn new(entry: Option<String>, result: CheckResult) -> Self {
        let mut files = BTreeMap::new();
        let mut keys = BTreeMap::new();
        if let Some(modules) = module_table(&result) {
            let dependencies = result.ide.as_ref().map(|ide| &ide.dependency_files);
            for module in &modules.modules {
                let Some(key) = module_key(entry.as_deref(), module, dependencies) else {
                    continue;
                };
                // 名前と位置の対象を引く表には、ワークスペースと標準ライブラリのファイルだけを置く
                if let FileKey::Plain(text) = &key
                    && module.kind != ModuleKind::Config
                {
                    files.insert(text.clone(), module.id.file());
                }
                keys.insert(module.id.file(), key);
            }
        }
        Self {
            entry,
            result,
            files,
            keys,
        }
    }

    /// ファイルの鍵。鍵の分からないファイルなら `None`。
    pub fn file_key(&self, file: FileId) -> Option<&FileKey> {
        self.keys.get(&file)
    }

    /// 検査が進んだ最後の段。
    pub fn stage(&self) -> Stage {
        self.result.ide.as_ref().map_or(
            if self.result.program.is_some() {
                Stage::Checked
            } else {
                Stage::Parse
            },
            |ide| ide.stage,
        )
    }

    /// 入口のファイル（仮の入口なら、メモリに置いた仮の入口）の ID。読み込みの表が無ければ `None`。
    pub fn entry_file(&self) -> Option<crate::base::FileId> {
        module_table(&self.result)?
            .modules
            .iter()
            .find(|module| module.kind == ModuleKind::Entry)
            .map(|module| module.id.file())
    }

    /// このプログラムがファイルを読んだか。
    pub fn reads(&self, key: &str) -> bool {
        self.files.contains_key(key)
    }

    /// このプログラムが読んだファイル `key` のソース。
    pub fn source(&self, key: &str) -> Option<&crate::base::Source> {
        self.files
            .get(key)
            .and_then(|file| self.result.sources.get(*file))
    }
}

/// モジュール一つのファイルの鍵。ワークスペースのモジュールのファイルの鍵は、モジュールの名前の段を
/// `/` でつなぎ `.bnt` を足したものである（`import` の探索は名前の段とファイルの名前の大文字と小文字まで
/// 照合するので、名前からパスが一つに決まる）。依存のモジュールのファイルの名前は依存の別名で始まるので、
/// 別名を除いた段を依存の根からのパスにする。
fn module_key(
    entry: Option<&str>,
    module: &ModuleInfo,
    dependencies: Option<&BTreeMap<crate::base::ModuleId, DependencyPackage>>,
) -> Option<FileKey> {
    let joined = |segments: &[String]| segments.join("/");
    match module.kind {
        ModuleKind::Entry => entry.map(|entry| FileKey::Plain(entry.to_owned())),
        ModuleKind::User => Some(FileKey::Plain(format!("{}.bnt", joined(&module.name.0)))),
        ModuleKind::Prelude | ModuleKind::Stdlib => Some(FileKey::Plain(format!(
            "{STDLIB_KEY_PREFIX}{}",
            module.name.dotted()
        ))),
        ModuleKind::Config => Some(FileKey::Plain(CONFIG_KEY.to_owned())),
        ModuleKind::PackageConfig | ModuleKind::Package => {
            let package = dependencies?.get(&module.id)?;
            let path = if module.kind == ModuleKind::PackageConfig {
                CONFIG_KEY.to_owned()
            } else {
                format!("{}.bnt", joined(module.name.0.get(1..).unwrap_or(&[])))
            };
            Some(FileKey::Dependency(DependencyFile {
                package: package
                    .package_name
                    .clone()
                    .unwrap_or_else(|| package.alias.clone()),
                root: package.root.clone(),
                path,
            }))
        }
    }
}

/// JSON の `fileKey` に書くファイルの鍵の文字列。依存のファイルは `dep:<パッケージの名前>/<依存の根からの
/// パス>` とし、ワークスペースの全てのプログラムで同じパッケージの名前に異なる正規化した根が結び付く
/// ときだけ、根の辞書順の番号で `dep:<名前>#1/<パス>`・`dep:<名前>#2/<パス>` と分ける（絶対のパスを出さない）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct FileKeyNames {
    /// 名前のぶつかる依存の（パッケージの名前、根） → 番号（1 から数える）。根だけで引くと、同じ根を
    /// 別の名前で読んだぶつからない鍵にまで番号が付く
    numbers: BTreeMap<(String, PathBuf), usize>,
}

impl FileKeyNames {
    /// 全てのプログラムが読んだ依存の根から、ぶつかる名前の番号を決める。
    pub fn new(snapshots: &[Snapshot]) -> Self {
        Self::from_keys(snapshots.iter().flat_map(|snapshot| snapshot.keys.values()))
    }

    /// 読んだファイルの鍵の全てから、ぶつかる名前の番号を決める。
    pub fn from_keys<'a>(keys: impl IntoIterator<Item = &'a FileKey>) -> Self {
        let mut roots: BTreeMap<&str, BTreeSet<&PathBuf>> = BTreeMap::new();
        for key in keys {
            if let FileKey::Dependency(file) = key {
                roots.entry(&file.package).or_default().insert(&file.root);
            }
        }
        let mut numbers = BTreeMap::new();
        for (package, roots) in roots.iter().filter(|(_, roots)| roots.len() > 1) {
            for (index, root) in roots.iter().enumerate() {
                numbers.insert(
                    ((*package).to_owned(), (*root).clone()),
                    index.saturating_add(1),
                );
            }
        }
        Self { numbers }
    }

    /// 鍵の文字列。
    pub fn name(&self, key: &FileKey) -> String {
        match key {
            FileKey::Plain(text) => text.clone(),
            FileKey::Dependency(file) => {
                match self.numbers.get(&(file.package.clone(), file.root.clone())) {
                    Some(number) => format!(
                        "{DEPENDENCY_KEY_PREFIX}{}#{number}/{}",
                        file.package, file.path
                    ),
                    None => format!("{DEPENDENCY_KEY_PREFIX}{}/{}", file.package, file.path),
                }
            }
        }
    }
}

// 誤りの有無によらず、読み込みのモジュールの表を引く。
pub(crate) fn module_table(result: &CheckResult) -> Option<&ModuleTable> {
    if let Some(program) = &result.program {
        return Some(&program.modules);
    }
    result
        .ide
        .as_ref()
        .and_then(|ide| ide.partial.as_ref())
        .map(|partial| &partial.modules)
}

/// ファイル `key` についての答えに使うプログラム。読んだプログラムが無ければ `None`。
/// `module_file` はモジュールのファイル（仮の入口から読む）か。
pub fn program_for_file<'a>(
    snapshots: &'a [Snapshot],
    key: &str,
    module_file: bool,
) -> Option<&'a Snapshot> {
    let preferred = |snapshot: &Snapshot| {
        if module_file {
            snapshot.entry.is_none()
        } else {
            snapshot.entry.as_deref() == Some(key)
        }
    };
    let mut best: Option<&Snapshot> = None;
    for snapshot in snapshots.iter().filter(|snapshot| snapshot.reads(key)) {
        best = match best {
            None => Some(snapshot),
            Some(current) => {
                let better = snapshot.stage() > current.stage()
                    || (snapshot.stage() == current.stage()
                        && preferred(snapshot)
                        && !preferred(current));
                Some(if better { snapshot } else { current })
            }
        };
    }
    best
}

/// 答えに使ったプログラムの段と、全てが誤りなく通ったか（`stage` と `complete` の欄）。
/// プログラムが無ければ、検査する物が無いので `checked` で完全とする。
pub fn answer_stage<'a>(snapshots: impl IntoIterator<Item = &'a Snapshot>) -> (Stage, bool) {
    let mut stage = Stage::Checked;
    for snapshot in snapshots {
        stage = stage.min(snapshot.stage());
    }
    (stage, stage == Stage::Checked)
}
