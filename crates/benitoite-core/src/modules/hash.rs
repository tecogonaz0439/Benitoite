//! パッケージに含める相対パスと中身からハッシュを計算する
//! （設計書 06-09「Content hash」）。

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::ModuleFs;

/// ハッシュに含めるファイルの数と、バイト数の合計の上限。
#[derive(Clone, Copy)]
#[doc(hidden)]
pub struct HashLimits {
    pub files: usize,
    pub entries: usize,
    pub bytes: usize,
}

impl Default for HashLimits {
    fn default() -> Self {
        Self {
            files: 10_000,
            entries: 100_000,
            bytes: 128 * 1024 * 1024,
        }
    }
}

/// 計算できない理由を分け、読み込みの診断の注記を選べるようにする。
#[derive(Debug)]
pub enum HashError {
    Symlink { path: String },
    Case { path: String, other: String },
    Name { path: String },
    TooMany { limit: usize },
    TooManyEntries { limit: usize },
    TooLarge { limit: usize },
    Read { path: String, reason: io::Error },
}

/// ファイルシステムの列挙順や根の実パスによらないハッシュを返す。
#[doc(hidden)]
pub fn package_hash(
    fs: &dyn ModuleFs,
    root: &Path,
    limits: HashLimits,
) -> Result<String, HashError> {
    hash_files(fs, package_files(fs, root, limits)?, limits.bytes)
}

/// ハッシュと公開宣言の集計に共通する、含める相対パスの一覧。
pub(super) fn package_files(
    fs: &dyn ModuleFs,
    root: &Path,
    limits: HashLimits,
) -> Result<BTreeMap<String, PathBuf>, HashError> {
    let root = fs.canonicalize(root).map_err(|reason| HashError::Read {
        path: root.display().to_string(),
        reason,
    })?;
    let mut pending = vec![(root, String::new(), false)];
    let mut files = BTreeMap::new();
    let mut folded = BTreeMap::new();
    let mut visited = 0usize;
    while let Some((dir, relative, in_wasm)) = pending.pop() {
        let mut entries = fs.list_dir(&dir).map_err(|reason| HashError::Read {
            path: if relative.is_empty() {
                ".".to_owned()
            } else {
                relative.clone()
            },
            reason,
        })?;
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        for entry in entries {
            visited = visited
                .checked_add(1)
                .filter(|count| *count <= limits.entries)
                .ok_or(HashError::TooManyEntries {
                    limit: limits.entries,
                })?;
            if entry.name.starts_with('.') {
                continue;
            }
            let path = dir.join(&entry.name);
            let relative_path = if relative.is_empty() {
                entry.name.clone()
            } else {
                format!("{relative}/{}", entry.name)
            };
            // 一覧に含めないファイルも含め、辿るディレクトリの全項目でリンクを拒否する。
            let canonical = fs.canonicalize(&path).map_err(|reason| {
                // 一覧にあった項目が存在しない場合は、壊れたリンクとして扱う。
                if reason.kind() == io::ErrorKind::NotFound {
                    HashError::Symlink {
                        path: relative_path.clone(),
                    }
                } else {
                    HashError::Read {
                        path: relative_path.clone(),
                        reason,
                    }
                }
            })?;
            if canonical != path {
                return Err(HashError::Symlink {
                    path: relative_path,
                });
            }
            if entry.is_dir {
                let child_in_wasm = in_wasm || (relative.is_empty() && entry.name == "wasm");
                if child_in_wasm
                    || entry
                        .name
                        .as_bytes()
                        .first()
                        .is_some_and(u8::is_ascii_uppercase)
                {
                    pending.push((path, relative_path, child_in_wasm));
                }
                continue;
            }
            if !included(&entry.name) {
                continue;
            }
            if relative_path.contains('\n') {
                return Err(HashError::Name {
                    path: relative_path,
                });
            }
            if let Some(other) = folded.insert(relative_path.to_lowercase(), relative_path.clone())
            {
                return Err(HashError::Case {
                    path: relative_path,
                    other,
                });
            }
            if files.len() >= limits.files {
                return Err(HashError::TooMany {
                    limit: limits.files,
                });
            }
            files.insert(relative_path, path);
        }
    }
    Ok(files)
}

fn included(name: &str) -> bool {
    name.ends_with(".bnt")
        || name.ends_with(".wasm")
        || ["LICENSE", "COPYING", "README"].iter().any(|prefix| {
            name.get(..prefix.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
        })
}

fn hash_files(
    fs: &dyn ModuleFs,
    files: BTreeMap<String, PathBuf>,
    limit: usize,
) -> Result<String, HashError> {
    let mut summary = Sha256::new();
    let mut total = 0usize;
    // BTreeMap の文字列の順は UTF-8 のバイト列の順である。要約は蓄積せず逐次更新する。
    for (relative, path) in files {
        let bytes = fs.read_file(&path).map_err(|reason| HashError::Read {
            path: relative.clone(),
            reason,
        })?;
        total = total
            .checked_add(bytes.len())
            .filter(|total| *total <= limit)
            .ok_or(HashError::TooLarge { limit })?;
        summary.update(hex(Sha256::digest(&bytes).as_slice()).as_bytes());
        summary.update(b"  ");
        summary.update(relative.as_bytes());
        summary.update(b"\n");
    }
    Ok(format!("sha256:{}", hex(summary.finalize().as_slice())))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
