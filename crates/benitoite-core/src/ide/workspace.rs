//! ワークスペースのファイルの分け方と、結果を合わせるときのファイルの鍵。
//!
//! 集めたファイルを一つのプログラムにまとめず、`test` と同じく入口ごとのプログラムとして読む。
//! 根からのパスの各段が大文字で始まるファイルはモジュールのファイルとし、全てを `import` する
//! 仮の入口の一つのプログラムで読む。それ以外は入口のファイルとし、ファイルごとに入口として読む
//! （設計書 01-03「Starting module (first release)」、02-04「Module lookup」）。

use std::path::{Component, Path};

use crate::modules::find::module_segment;

/// 根の下の `.bnt` のファイルの分け方。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FileClass {
    /// `import` で読めるモジュールのファイル。`name` は根からのパスの段（`Lib.Price` なら `["Lib", "Price"]`）
    Module { name: Vec<String> },
    /// 入口として単独で読むファイル
    Entry {
        /// 根からのパスの各段が大文字で始まるが、先頭の段が `Benitoite` なので `import` できない
        stdlib_prefixed: bool,
    },
}

/// 標準ライブラリの名前空間の根。この名前で始まる `import` は全て標準ライブラリへ回る。
const STDLIB_ROOT: &str = "Benitoite";

/// 根からの相対パスの段（最後の段は拡張子を含むファイル名）からファイルを分ける。
/// 段の決まりは `import` のモジュールの探索と同じにする（`modules::find` の段の判定）。
pub fn classify(segments: &[&str]) -> FileClass {
    let Some((file, dirs)) = segments.split_last() else {
        return FileClass::Entry {
            stdlib_prefixed: false,
        };
    };
    let Some(stem) = file.strip_suffix(".bnt") else {
        return FileClass::Entry {
            stdlib_prefixed: false,
        };
    };
    let name: Vec<String> = dirs
        .iter()
        .copied()
        .chain(std::iter::once(stem))
        .map(str::to_owned)
        .collect();
    if !name.iter().all(|segment| module_segment(segment)) {
        return FileClass::Entry {
            stdlib_prefixed: false,
        };
    }
    if name.first().is_some_and(|first| first == STDLIB_ROOT) {
        return FileClass::Entry {
            stdlib_prefixed: true,
        };
    }
    FileClass::Module { name }
}

/// 根の下のファイルの鍵。根を除き、`.` と `..` を字面で解いて `/` でつないだ根からの相対パス。
/// 根の外に出るか、根の下でなければ `None` を返す。表示のパスは入口の指し方で揺れるので使わない。
pub fn file_key(root: &Path, path: &Path) -> Option<String> {
    let root = normalize(root)?;
    let path = normalize(path)?;
    if path.get(..root.len())? != root.as_slice() {
        return None;
    }
    let rest = path.get(root.len()..)?;
    if rest.is_empty() {
        return None;
    }
    Some(rest.join("/"))
}

/// 段の並びに直す。根より上へ出る `..` は解けないので `None` にする。
/// 絶対のパスの印は先頭の空の段で表し、相対のパスと混ざらないようにする。
fn normalize(path: &Path) -> Option<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    let mut floor = 0usize;
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => {
                out.push(prefix.as_os_str().to_string_lossy().into_owned());
                floor = out.len();
            }
            Component::RootDir => {
                out.push(String::new());
                floor = out.len();
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if out.len() <= floor {
                    return None;
                }
                out.pop();
            }
            Component::Normal(part) => out.push(part.to_string_lossy().into_owned()),
        }
    }
    Some(out)
}

/// モジュールの名前の表示（`Lib.Price`）。
pub fn dotted(name: &[String]) -> String {
    name.join(".")
}
