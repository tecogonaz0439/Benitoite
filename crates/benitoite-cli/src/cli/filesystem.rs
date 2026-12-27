//! 実ファイルから検査するときの入口とファイルシステムの実装
//! （設計書 06-01「Specifying directories (first release)」、02-04「Module lookup」）。

use std::collections::HashMap;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use benitoite_core::modules::package::CONFIG_NAME;
use benitoite_core::modules::{DirEntryName, EntryForm, EntrySpec, ModuleFs};
use benitoite_core::pipeline::{CheckOptions, CheckResult, ENTRY_FILE_NAME, check_with_externals};

/// 本番のファイルシステム（`std::fs`）。
#[derive(Clone, Copy, Debug, Default)]
pub struct RealFs;

impl ModuleFs for RealFs {
    fn read_file(&self, path: &Path) -> io::Result<Vec<u8>> {
        crate::cli::file_read::read_regular_file(
            path,
            benitoite_core::base::source::MAX_SOURCE_BYTES,
            false,
        )
    }
    fn list_dir(&self, dir: &Path) -> io::Result<Vec<DirEntryName>> {
        let mut entries = Vec::new();
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let kind = entry.file_type()?;
            // 壊れたリンクも一覧には残し、各操作の規則で無視または拒否する。
            let is_dir = if kind.is_symlink() {
                std::fs::metadata(entry.path()).is_ok_and(|metadata| metadata.is_dir())
            } else {
                kind.is_dir()
            };
            entries.push(DirEntryName { name, is_dir });
        }
        Ok(entries)
    }
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        std::fs::canonicalize(path)
    }
}

/// 一回の起動の中で、読めたディレクトリの一覧を覚えて使い回す読み口（設計書 06-04「Non-executing test inspection」）。
/// ファイルの内容とシンボリックリンクの解決は、毎回 `RealFs` で読む。
///
/// 利用者のコードを実行しない `test --check` だけが使う。起動の途中でほかのプロセスがディレクトリを
/// 変えると、後の入口が古い一覧を使うことがある。読めなかった一覧は覚えず、次の問い合わせで読み直す。
#[derive(Debug, Default)]
pub struct ListingCache {
    listings: Mutex<HashMap<PathBuf, Vec<DirEntryName>>>,
}

impl ListingCache {
    fn remembered(&self, dir: &Path) -> Option<Vec<DirEntryName>> {
        // 表を書き換える途中で panic する処理はないので、壊れた印が付いても表は一貫している。
        let listings = self.listings.lock().unwrap_or_else(PoisonError::into_inner);
        listings.get(dir).cloned()
    }
}

impl ModuleFs for ListingCache {
    fn read_file(&self, path: &Path) -> io::Result<Vec<u8>> {
        RealFs.read_file(path)
    }
    fn list_dir(&self, dir: &Path) -> io::Result<Vec<DirEntryName>> {
        if let Some(entries) = self.remembered(dir) {
            return Ok(entries);
        }
        // 二つのスレッドが同時に読むと両方が読み、後の結果が残る。どちらも同じ起動の中の一覧である。
        let entries = RealFs.list_dir(dir)?;
        self.listings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(dir.to_path_buf(), entries.clone());
        Ok(entries)
    }
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        RealFs.canonicalize(path)
    }
}

/// 実行を始めるファイルを決められない（CLI の使い方の誤り。終了状態 2。06-01「Specifying directories (first release)」）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum EntryError {
    /// 指定したディレクトリに `main.bnt` がない
    NoMainFile { dir: PathBuf },
    /// `--root` の値が既存のディレクトリでない
    RootNotDirectory { root: PathBuf },
    /// `--root` とディレクトリの指定を併用した
    RootWithDirectory { path: PathBuf },
    /// 指定したファイルが根の下にない（シンボリックリンクを解いて比べる）
    EntryOutsideRoot { path: PathBuf, root: PathBuf },
    /// 根と入口の間に `package.bnt` を持つディレクトリがある
    EntryInPackage { path: PathBuf, package: PathBuf },
    /// ファイル名が `package.bnt` の入口を `--root` で指定した
    ConfigEntry { path: PathBuf },
}

impl EntryError {
    /// 使い方の誤りの 1 行（06-01「Options」）。`cli::text` の型板から作る。
    pub fn detail(&self) -> String {
        match self {
            Self::NoMainFile { dir } => {
                crate::cli::text::NO_MAIN_FILE.replace("{dir}", &dir.display().to_string())
            }
            Self::RootNotDirectory { root } => {
                crate::cli::text::ROOT_NOT_DIRECTORY.replace("{value}", &root.display().to_string())
            }
            Self::RootWithDirectory { path } => {
                crate::cli::text::ROOT_WITH_DIRECTORY.replace("{path}", &path.display().to_string())
            }
            Self::EntryOutsideRoot { path, root } => crate::cli::text::ENTRY_OUTSIDE_ROOT
                .replace("{path}", &path.display().to_string())
                .replace("{root}", &root.display().to_string()),
            Self::EntryInPackage { path, package } => crate::cli::text::ENTRY_IN_PACKAGE
                .replace("{path}", &path.display().to_string())
                .replace("{package}", &package.display().to_string()),
            Self::ConfigEntry { path } => crate::cli::text::CONFIG_ENTRY_WITH_ROOT
                .replace("{path}", &path.display().to_string()),
        }
    }
}

/// コマンドラインで与えたパスから、実行を始めるファイルを決める（06-01「Specifying directories (first release)」、02-02「Sources and file IDs」の表示名）。
/// ディレクトリなら、その下の `main.bnt` を読むファイルとし、表示名をディレクトリのパスに `main.bnt` を続けた名前にする。
/// ディレクトリに `main.bnt` がなければ `EntryError::NoMainFile`。ファイル（と、存在しないパス）はそのまま読むファイルとし、
/// 表示名はパスの文字列（`Path::display`）とする。存在しないパスの誤りは、読み込みの段が E0101 にする。
/// モジュール探索のルートディレクトリは、ディレクトリ指定ならその指定、ファイル指定なら読むファイルの親（親の指定がなければ `.`）とする。
pub fn entry_spec(path: &Path) -> Result<EntrySpec, EntryError> {
    let requested = path.to_path_buf();
    let (path, root, form) = if path.is_dir() {
        let main = path.join(ENTRY_FILE_NAME);
        if !main.is_file() {
            return Err(EntryError::NoMainFile {
                dir: path.to_path_buf(),
            });
        }
        (main, path.to_path_buf(), EntryForm::Project)
    } else {
        // 親の指定がない相対パスも、読み込みの失敗は読み込みの段で報告する
        // （設計書 02-11「Starting files and program loading」）。
        let root = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .to_path_buf();
        (path.to_path_buf(), root, EntryForm::SingleFile)
    };
    Ok(EntrySpec {
        display_name: path.display().to_string(),
        path,
        root,
        requested,
        form,
    })
}

/// 一つのファイルを、指定した根の下のプロジェクトの入口として決める（06-01「Specifying directories (first release)」）。
/// `test --check <dir>` がそのファイルについて作る入口と同じ形（`EntryForm::Project`）にし、根の `package.bnt` を読む。
/// 表示名は、根に書いた文字列を整えたもの（重なった `/` と途中の `.` を落とす）に根からの相対パスをつないだものにする。
/// `--root=.` と `A/X.bnt` の組み合わせでも、入口自身と取り込んだモジュールが同じ接頭辞で表示されるようにするためである
/// （設計書 02-02「Sources and file IDs」）。
///
/// 根の外のファイル（シンボリックリンクを解いて比べる）、根と入口の間に `package.bnt` を持つディレクトリがあるファイル、
/// ディレクトリ、`package.bnt` の入口、根がディレクトリでない値は使い方の誤りにする（06-01「Options」）。
pub fn entry_spec_with_root(path: &Path, root: &Path) -> Result<EntrySpec, EntryError> {
    if !root.is_dir() {
        return Err(EntryError::RootNotDirectory {
            root: root.to_path_buf(),
        });
    }
    if path.is_dir() {
        return Err(EntryError::RootWithDirectory {
            path: path.to_path_buf(),
        });
    }
    if path.file_name().is_some_and(|name| name == CONFIG_NAME) {
        return Err(EntryError::ConfigEntry {
            path: path.to_path_buf(),
        });
    }
    let outside = || EntryError::EntryOutsideRoot {
        path: path.to_path_buf(),
        root: root.to_path_buf(),
    };
    let canonical_root = std::fs::canonicalize(root).map_err(|_| EntryError::RootNotDirectory {
        root: root.to_path_buf(),
    })?;
    let canonical_path = std::fs::canonicalize(path).ok();
    if canonical_path
        .as_deref()
        .is_some_and(|canonical| !canonical.starts_with(&canonical_root))
    {
        return Err(outside());
    }
    let relative = relative_to_root(path, root, canonical_path.as_deref(), &canonical_root)
        .ok_or_else(outside)?;
    let root_display = root_display_name(root);
    if let Some(package) = nested_package(root, &relative) {
        return Err(EntryError::EntryInPackage {
            path: path.to_path_buf(),
            package: root_display.join(package),
        });
    }
    Ok(EntrySpec {
        display_name: root_display.join(&relative).display().to_string(),
        path: path.to_path_buf(),
        root: root.to_path_buf(),
        requested: path.to_path_buf(),
        form: EntryForm::Project,
    })
}

/// 根の表示名。`Path::components` で重なった `/` と途中の `.` を落とし、`./.` は `.`、`proj//` と `proj/.` は `proj` にする。
pub(crate) fn root_display_name(root: &Path) -> PathBuf {
    let display: PathBuf = root.components().collect();
    if display.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        display
    }
}

/// 根からの相対パス（`..` を含まず、空でない）を返す。まず利用者が書いた字面で比べ、字面で決まらないとき
/// （根と入口の一方だけが絶対パス、`..` を含む指定など）は、シンボリックリンクを解いたパスで比べる。
/// ファイルがなくリンクを解けないときは、絶対パスに直した字面で比べる（設計書 02-02「Sources and file IDs」）。
fn relative_to_root(
    path: &Path,
    root: &Path,
    canonical_path: Option<&Path>,
    canonical_root: &Path,
) -> Option<PathBuf> {
    if let Some(relative) = lexical_relative(path, root) {
        return Some(relative);
    }
    if let Some(canonical_path) = canonical_path {
        return canonical_path
            .strip_prefix(canonical_root)
            .ok()
            .and_then(plain_relative);
    }
    let path = std::path::absolute(path).ok()?;
    let root = std::path::absolute(root).ok()?;
    lexical_relative(&path, &root)
}

/// 字面の比べ。根と入口の一方だけが絶対パスなら決めない。
fn lexical_relative(path: &Path, root: &Path) -> Option<PathBuf> {
    if path.is_absolute() != root.is_absolute() {
        return None;
    }
    let path = strip_leading_current_dir(path);
    let root = strip_leading_current_dir(root);
    let relative = if root.as_os_str().is_empty() {
        path.as_path()
    } else {
        path.strip_prefix(&root).ok()?
    };
    plain_relative(relative)
}

/// 相対パスを `Path::components` で整え、`..`・根・接頭辞を含むものと空のものを除く。
fn plain_relative(relative: &Path) -> Option<PathBuf> {
    let mut plain = PathBuf::new();
    for component in relative.components() {
        match component {
            Component::Normal(name) => plain.push(name),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    (!plain.as_os_str().is_empty()).then_some(plain)
}

fn strip_leading_current_dir(mut path: &Path) -> PathBuf {
    loop {
        let mut components = path.components();
        if matches!(components.next(), Some(Component::CurDir)) {
            path = components.as_path();
        } else {
            return path.to_path_buf();
        }
    }
}

/// 根と入口の間のディレクトリ（根からの相対パスの祖先。根そのものは除く）のうち、`package.bnt` の項目
/// （ディレクトリでないもの。宛先のないリンクを含む）を持つ、根に最も近いものの設定ファイルを、根からの相対パスで返す。
/// `test --check <dir>` の走査が下位のパッケージとして除くディレクトリと同じ判定にする（06-01「Specifying directories (first release)」）。
fn nested_package(root: &Path, relative: &Path) -> Option<PathBuf> {
    let parent = relative.parent()?;
    let mut ancestors: Vec<&Path> = parent
        .ancestors()
        .filter(|ancestor| !ancestor.as_os_str().is_empty())
        .collect();
    ancestors.reverse();
    ancestors.into_iter().find_map(|directory| {
        let package = directory.join(CONFIG_NAME);
        std::fs::symlink_metadata(root.join(&package))
            .is_ok_and(|metadata| !metadata.is_dir())
            .then_some(package)
    })
}

/// 本番のファイルシステムと外部コンポーネントの照合部品で指定されたパスを検査する。
pub fn check_path(path: &Path, opts: CheckOptions) -> Result<CheckResult, EntryError> {
    Ok(check_with_externals(
        &entry_spec(path)?,
        &RealFs,
        opts,
        &benitoite_wasmhost::external::WasmChecker,
    ))
}

#[cfg(test)]
mod tests {
    //! 一覧の使い回しが、読めた一覧だけを覚えることを確かめる（設計書 06-04「Non-executing test inspection」）。
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn temporary(tag: &str) -> PathBuf {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "benitoite-listing-{tag}-{}-{stamp}",
            std::process::id()
        ))
    }

    fn names(entries: &[DirEntryName]) -> Vec<&str> {
        let mut names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
        names.sort_unstable();
        names
    }

    #[test]
    fn a_read_listing_is_reused_and_an_unreadable_one_is_read_again() {
        let dir = temporary("cache");
        let missing = dir.join("later");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("A.bnt"), "").unwrap();
        let cache = ListingCache::default();
        assert_eq!(names(&cache.list_dir(&dir).unwrap()), ["A.bnt"]);
        // 同じ起動の中では、後で足したファイルを一覧に出さない。
        std::fs::write(dir.join("B.bnt"), "").unwrap();
        assert_eq!(names(&cache.list_dir(&dir).unwrap()), ["A.bnt"]);
        assert_eq!(names(&RealFs.list_dir(&dir).unwrap()), ["A.bnt", "B.bnt"]);
        // 読めなかった一覧は覚えず、次の問い合わせで読み直す。
        assert!(cache.list_dir(&missing).is_err());
        std::fs::create_dir(&missing).unwrap();
        std::fs::write(missing.join("C.bnt"), "").unwrap();
        assert_eq!(names(&cache.list_dir(&missing).unwrap()), ["C.bnt"]);
        // ファイルの内容は毎回読む。
        std::fs::write(dir.join("A.bnt"), "x").unwrap();
        assert_eq!(cache.read_file(&dir.join("A.bnt")).unwrap(), b"x");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
