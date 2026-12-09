//! 仮想入口だけを差し替え、importとパッケージ探索を通常の読み込みへ渡す
//! （設計書 06-04「Test execution」、02-02「Position mapping for doc comments」）。

use std::io;
use std::path::{Path, PathBuf};

use crate::cli::filesystem::RealFs;
use benitoite_core::modules::{DirEntryName, EntrySpec, ModuleFs};
use benitoite_core::modules::{package::CONFIG_NAME, settings::ConfigSnapshot};

/// 実ファイルと衝突しない入口を持つ、doc一例の読み取り用入力。
pub struct VirtualInput<'a> {
    /// 通常と同じ根・設定・依存を使う独立した入口。
    pub entry: EntrySpec,
    source: &'a [u8],
    original: &'a EntrySpec,
    original_bytes: &'a [u8],
    execution_module: bool,
    configs: Option<&'a ConfigSnapshot>,
}

impl<'a> VirtualInput<'a> {
    /// 元モジュールの宣言やimportを補わず、例の本文だけを入口にする。
    pub fn new(
        original: &'a EntrySpec,
        original_bytes: &'a [u8],
        source: &'a [u8],
        display_name: String,
        execution_module: bool,
    ) -> Self {
        Self {
            entry: EntrySpec {
                // NUL は実ファイル名に現れない。根からの深さは、設定と依存の表示名に使うため保つ
                // （設計書 06-04「Doc examples」）。
                path: original.path.with_file_name("\0benitoite-doc"),
                root: original.root.clone(),
                requested: original.requested.clone(),
                form: original.form,
                display_name,
            },
            source,
            original,
            original_bytes,
            execution_module,
            configs: None,
        }
    }

    /// 設定自身の再読を避け、依存のハッシュの照合でも検査時の有無とバイト列を使う。
    #[doc(hidden)]
    pub fn with_configs(mut self, snapshot: &'a ConfigSnapshot) -> Self {
        self.configs = Some(snapshot);
        self
    }
}

impl ModuleFs for VirtualInput<'_> {
    fn read_file(&self, path: &Path) -> io::Result<Vec<u8>> {
        if path == self.entry.path {
            return Ok(self.source.to_vec());
        }
        if let Some(configs) = self.configs {
            if let Some(bytes) = configs.files.get(path) {
                return Ok(bytes.to_vec());
            }
            if configs.missing.contains(path) {
                return Err(io::ErrorKind::NotFound.into());
            }
        }
        if RealFs
            .canonicalize(&self.original.path)
            .ok()
            .is_some_and(|original| RealFs.canonicalize(path).ok().as_ref() == Some(&original))
        {
            Ok(self.original_bytes.to_vec())
        } else {
            RealFs.read_file(path)
        }
    }

    fn list_dir(&self, dir: &Path) -> io::Result<Vec<DirEntryName>> {
        let mut entries = RealFs.list_dir(dir)?;
        if let Some(configs) = self.configs {
            let path = dir.join(CONFIG_NAME);
            let present = configs.files.contains_key(&path);
            if present || configs.missing.contains(&path) {
                entries.retain(|entry| entry.name != CONFIG_NAME);
            }
            if present {
                entries.push(DirEntryName {
                    name: CONFIG_NAME.to_owned(),
                    is_dir: false,
                });
            }
        }
        Ok(entries)
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        if path == self.entry.path {
            if self.execution_module {
                // mainを持つ元入口へのimportは、通常のE0320の照合で拒否する。
                RealFs.canonicalize(&self.original.path)
            } else {
                Ok(RealFs
                    .canonicalize(&self.entry.root)?
                    .join("\0benitoite-doc"))
            }
        } else {
            let resolved = RealFs.canonicalize(path);
            if let Err(error) = &resolved
                && error.kind() == io::ErrorKind::NotFound
                && self
                    .configs
                    .is_some_and(|configs| configs.files.contains_key(path))
                && let Some(dir) = path.parent()
            {
                // 一覧に復元した設定を、ハッシュの走査が壊れたリンクと見なさないようにする。
                // 実在する項目のリンク照合と、根の正規化を省かない（設計書 06-09「Content hash」）。
                return Ok(RealFs.canonicalize(dir)?.join(CONFIG_NAME));
            }
            resolved
        }
    }
}
