//! 入口のプログラムごとの検査の結果（`Snapshot`）と、結果の合わせ方。
//!
//! 同じファイルを二つ以上のプログラムが読むと、ノードの番号と束縛の番号はプログラムごとに違う。
//! 合わせるときの鍵は番号でなくファイルの鍵（根からの正規化した相対パス）と名前の範囲にする。
//! あるファイルについての答えは、そのファイルを読んだプログラムのうち検査が一番先の段まで進んだ
//! プログラムを正とし、同じ段なら、モジュールのファイルでは仮の入口を、入口のファイルでは
//! そのファイル自身のプログラムを正とする。

use std::collections::BTreeMap;

use crate::base::FileId;
use crate::modules::{ModuleKind, ModuleTable};
use crate::pipeline::CheckResult;

use super::Stage;

/// 入口のプログラム一つの検査の結果。
#[derive(Debug)]
pub struct Snapshot {
    /// 入口のファイルの鍵。全てのモジュールのファイルを読む仮の入口は `None`
    pub entry: Option<String>,
    /// コードの探索の検査（`CheckRequest::ide`）の結果
    pub result: CheckResult,
    /// このプログラムが読んだワークスペースのファイルの鍵 → ファイルの ID
    pub files: BTreeMap<String, FileId>,
}

/// 標準ライブラリのファイルの鍵の接頭辞。
pub const STDLIB_KEY_PREFIX: &str = "stdlib:";

impl Snapshot {
    /// 検査の結果から、読んだファイルの鍵の表を作る。ワークスペースのモジュールのファイルの鍵は、
    /// モジュールの名前の段を `/` でつなぎ `.bnt` を足したものである（`import` の探索は名前の段と
    /// ファイルの名前の大文字と小文字まで照合するので、名前からパスが一つに決まる）。
    pub fn new(entry: Option<String>, result: CheckResult) -> Self {
        let mut files = BTreeMap::new();
        if let Some(modules) = module_table(&result) {
            for module in &modules.modules {
                let key = match module.kind {
                    ModuleKind::Entry => entry.clone(),
                    ModuleKind::User => Some(format!("{}.bnt", module.name.0.join("/"))),
                    ModuleKind::Prelude | ModuleKind::Stdlib => {
                        Some(format!("{STDLIB_KEY_PREFIX}{}", module.name.dotted()))
                    }
                    // 設定のファイルと依存のパッケージの鍵は、それを読む操作を足すときに決める。
                    ModuleKind::Config | ModuleKind::PackageConfig | ModuleKind::Package => None,
                };
                if let Some(key) = key {
                    files.insert(key, module.id.file());
                }
            }
        }
        Self {
            entry,
            result,
            files,
        }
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
