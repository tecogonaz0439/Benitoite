//! ワークスペースの全ての入口のプログラムの診断を一つの一覧に合わせる（`benitoite ide diagnostics`）。
//!
//! 同じモジュールのファイルを二つ以上のプログラムが読むと、同じ診断がプログラムごとに出る。番号は
//! プログラムごとに違うので、符号・重さ・主の位置（ファイルの鍵とバイトの範囲）・文言が全て同じ診断を
//! 一つにまとめ、元になったプログラム（入口のファイルの鍵。全てのモジュールのファイルを読む仮の入口は
//! `None`）を `entries` として添える。注記はまとめた診断の全ての注記を、重ねずに順に残す。
//!
//! 仮の入口を指す診断をどう扱うか（捨てる、`ide` の不具合にする、モジュールのファイルへ移す）は、
//! 仮の入口を作った側（CLI）が決めて渡す。

use std::collections::BTreeMap;

use crate::base::{BytePos, FileId};
use crate::diag::{Diagnostic, ReportKind, Severity};
use crate::modules::ModuleKind;

use super::snapshot::Snapshot;

/// 一つの診断の扱い。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Handling {
    /// そのまま示す
    Keep,
    /// 捨てる
    Drop,
    /// `ide` が作った文の誤り。示したうえで、報告を処理系の不具合にする
    Internal,
    /// 主の位置をファイル `key` の先頭へ移し、注記 `note` を添える
    Move { key: String, note: String },
}

/// まとめた診断一つ。
#[derive(Clone, PartialEq, Debug)]
pub struct MergedDiagnostic {
    /// まとめた最初の診断（注記は全ての診断の注記を合わせたもの）。移した診断は、主の位置と
    /// 副の位置と置き換えを持たない（元の位置は仮の入口の中にあり、利用者のソースでないため）
    pub diagnostic: Diagnostic,
    /// 描くときに使うソースの表を持つプログラム（`snapshots` の添字）
    pub program: usize,
    /// 主の位置のファイルの鍵。主の位置が無いか、鍵の分からないファイルなら `None`
    pub file_key: Option<String>,
    /// 主の位置のバイトの範囲。主の位置が無ければ 0
    pub start: u32,
    pub end: u32,
    /// この診断を出したプログラム。仮の入口は `None`。`None` を先に、入口のファイルの鍵の順に並べる
    pub entries: Vec<Option<String>>,
    /// 仮の入口の `import` の行からモジュールのファイルへ移した診断か
    pub relocated: bool,
}

/// 合わせた診断の一覧と、処理系の不具合（`ide` が作った文の誤りを含む）があったか。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Merged {
    pub diagnostics: Vec<MergedDiagnostic>,
    pub internal: bool,
}

// まとめる鍵: 符号、重さ、主の位置（ファイルの鍵とバイトの範囲）、文言。
type MergeKey = (Option<&'static str>, bool, Option<String>, u32, u32, String);

/// 全てのプログラムの診断を合わせる。`handle` は、プログラムの添字と診断から扱いを決める。
/// 並びは、主の位置の無い診断を先に、ファイルの鍵の順、同じファイルの中は位置の順、同じ位置では
/// 誤りを警告より先に、符号と文言の順にする。
pub fn merge(snapshots: &[Snapshot], handle: impl Fn(usize, &Diagnostic) -> Handling) -> Merged {
    let mut merged = Merged::default();
    let mut index: BTreeMap<MergeKey, usize> = BTreeMap::new();
    for (program, snapshot) in snapshots.iter().enumerate() {
        for diagnostic in &snapshot.result.diagnostics {
            if diagnostic.kind == ReportKind::Internal {
                merged.internal = true;
            }
            let (diagnostic, file_key, start, end, relocated) = match handle(program, diagnostic) {
                Handling::Drop => continue,
                Handling::Internal => {
                    merged.internal = true;
                    let (key, start, end) = primary_place(snapshot, diagnostic);
                    (diagnostic.clone(), key, start, end, false)
                }
                Handling::Keep => {
                    let (key, start, end) = primary_place(snapshot, diagnostic);
                    (diagnostic.clone(), key, start, end, false)
                }
                Handling::Move { key, note } => {
                    let mut moved = diagnostic.clone();
                    moved.primary = None;
                    moved.secondary.clear();
                    for help in &mut moved.helps {
                        help.edits.clear();
                    }
                    moved.notes.push(note);
                    (moved, Some(key), 0, 0, true)
                }
            };
            let key: MergeKey = (
                diagnostic.code.map(|code| code.info().id),
                diagnostic.severity == Severity::Error,
                file_key.clone(),
                start,
                end,
                diagnostic.message.clone(),
            );
            let entry = snapshot.entry.clone();
            match index
                .get(&key)
                .and_then(|at| merged.diagnostics.get_mut(*at))
            {
                Some(existing) => {
                    if !existing.entries.contains(&entry) {
                        existing.entries.push(entry);
                    }
                    for note in &diagnostic.notes {
                        if !existing.diagnostic.notes.contains(note) {
                            existing.diagnostic.notes.push(note.clone());
                        }
                    }
                }
                None => {
                    index.insert(key, merged.diagnostics.len());
                    merged.diagnostics.push(MergedDiagnostic {
                        diagnostic,
                        program,
                        file_key,
                        start,
                        end,
                        entries: vec![entry],
                        relocated,
                    });
                }
            }
        }
    }
    for diagnostic in &mut merged.diagnostics {
        diagnostic.entries.sort();
    }
    merged.diagnostics.sort_by(|a, b| {
        (
            &a.file_key,
            a.start,
            a.end,
            a.diagnostic.severity != Severity::Error,
            a.diagnostic.code.map(|code| code.info().id),
            &a.diagnostic.message,
        )
            .cmp(&(
                &b.file_key,
                b.start,
                b.end,
                b.diagnostic.severity != Severity::Error,
                b.diagnostic.code.map(|code| code.info().id),
                &b.diagnostic.message,
            ))
    });
    merged
}

// 主の位置のファイルの鍵とバイトの範囲。
fn primary_place(snapshot: &Snapshot, diagnostic: &Diagnostic) -> (Option<String>, u32, u32) {
    match diagnostic.primary.as_ref() {
        Some(label) => (
            snapshot.diagnostic_file_key(label.span.file),
            byte(label.span.start),
            byte(label.span.end),
        ),
        None => (None, 0, 0),
    }
}

fn byte(pos: BytePos) -> u32 {
    pos.0
}

impl Snapshot {
    /// 診断の位置のファイルの鍵。`files` の鍵（入口のファイル、ワークスペースのモジュールのファイル、
    /// 標準ライブラリ）に加え、根の設定のファイルは根からのパス（`package.bnt`）、依存のパッケージの
    /// ファイルと設定のファイルは `dep:<依存の別名>/<依存の根からのパス>` を鍵にする。依存は別名で
    /// 示す（読み込みの表は依存のパッケージの名前を持たない）。分からなければ `None`。
    pub fn diagnostic_file_key(&self, file: FileId) -> Option<String> {
        if let Some((key, _)) = self.files.iter().find(|(_, id)| **id == file) {
            return Some(key.clone());
        }
        let module = super::snapshot::module_table(&self.result)?
            .modules
            .iter()
            .find(|module| module.id.file() == file)?;
        match module.kind {
            ModuleKind::Config => Some(module.name.0.join("/")),
            ModuleKind::PackageConfig => Some(format!(
                "{DEPENDENCY_KEY_PREFIX}{}",
                module.name.0.join("/")
            )),
            ModuleKind::Package => Some(format!(
                "{DEPENDENCY_KEY_PREFIX}{}.bnt",
                module.name.0.join("/")
            )),
            ModuleKind::Entry | ModuleKind::User | ModuleKind::Prelude | ModuleKind::Stdlib => None,
        }
    }
}

/// 依存のパッケージのファイルの鍵の接頭辞。
pub const DEPENDENCY_KEY_PREFIX: &str = "dep:";
