//! `obligations`: 篩の義務の位置・求める条件・分かっている事実・判定。
//!
//! 義務の表示は、型検査が本体の義務を判定した直後に控えた表（`TypeckOutput::ide_obligations`。
//! [`crate::typeck::IdeObligation`]）から作る。ここでは対象（関数・位置・ファイル）で義務を選び、答えに使う
//! プログラム（対象のファイルを読んだ正のプログラム、関数なら宣言の正のプログラム）の判定を答える。
//! 同じ義務をほかのプログラムも判定し、判定が違えば、プログラムごとの判定を `variants` に添える
//! （入口ごとに `limits` が違うとき）。義務は、義務を持つ定義の宣言の鍵・義務の位置（ファイルの鍵とバイトの範囲）・
//! 求める条件の表示の組で同じものとみなす。

use crate::base::{BytePos, Span};
use crate::typeck::{IdeObligation, IdeVerdict};

use super::effects::UnknownOrigins;
use super::query::{best_candidate, tables};
use super::snapshot::{FileKey, Snapshot};
use super::symbols::{Candidate, DeclKey, binding_candidate, declaration_key};

/// `obligations` の対象。
#[derive(Clone, PartialEq, Debug)]
pub enum ObligationsTarget {
    /// トップレベルの関数か実装の中の関数の本体の全ての義務
    Function(Candidate),
    /// ファイル `key` の全ての義務（`module_file` はモジュールのファイルか）
    File { key: String, module_file: bool },
    /// ファイル `key` の位置を覆う義務。列が無ければ、その行に掛かる義務
    Position {
        key: String,
        module_file: bool,
        line: u32,
        column: Option<u32>,
    },
}

/// 義務を判定したほかのプログラムの判定（`variants` の要素）。
#[derive(Clone, PartialEq, Debug)]
pub struct Variant {
    /// 入口のファイルの鍵。仮の入口は `None`
    pub entry: Option<String>,
    pub verdict: Option<IdeVerdict>,
}

/// 義務一つの答え。
#[derive(Clone, PartialEq, Debug)]
pub struct ObligationEntry {
    /// 答えに使ったプログラムの表示（位置はこのプログラムのソースの範囲）
    pub obligation: IdeObligation,
    /// 義務を持つ定義の、答えに使ったプログラムの候補（記号の `enclosing`）
    pub enclosing: Option<Candidate>,
    /// プログラムごとの判定。判定が全て同じなら空
    pub variants: Vec<Variant>,
}

/// `obligations` の答え。
#[derive(Clone, PartialEq, Debug)]
pub struct Obligations {
    /// 答えに使ったプログラムの番号
    pub snapshot: usize,
    /// 位置の順の義務
    pub entries: Vec<ObligationEntry>,
    /// 関数の対象の義務が分からないわけ。本体の検査が表を埋めずに終わった（型引数の形の誤り、E0208）か、
    /// 検査が本体を読まない関数（外部の関数、標準ライブラリ）である。分かるとき（ファイルと位置の対象を含む）は
    /// `None`
    pub unknown: Option<UnknownOrigins>,
}

/// 対象の義務。答えに使うプログラムが型検査まで進まなかったときは `None`。`failed` は証明できなかった義務
/// （判定が `proved` でないもの）だけに絞るか。
pub fn obligations(
    snapshots: &[Snapshot],
    target: &ObligationsTarget,
    failed: bool,
) -> Option<Obligations> {
    let (number, select): (usize, Selection) = match target {
        ObligationsTarget::Function(candidate) => {
            let best = best_candidate(snapshots, candidate);
            (best.snapshot, Selection::Def(best.binding))
        }
        ObligationsTarget::File { key, module_file } => (
            super::hover::file_program(snapshots, key, *module_file)?,
            Selection::File { key: key.clone() },
        ),
        ObligationsTarget::Position {
            key,
            module_file,
            line,
            column,
        } => (
            super::hover::file_program(snapshots, key, *module_file)?,
            Selection::Position {
                key: key.clone(),
                line: *line,
                column: *column,
            },
        ),
    };
    let snapshot = snapshots.get(number)?;
    let (_, _, types) = tables(snapshot)?;
    let types = types?;
    // 本体の表の項目は、本体を検査し終えたら `Some(Some(..))`、表を埋めずに終えたら `Some(None)`、
    // 本体を検査しなかったら `None` である（`effects` と同じ表で決める）
    let unknown = match &select {
        Selection::Def(def) => match types.ide_effect_origins.get(def) {
            Some(Some(_)) => None,
            Some(None) => Some(UnknownOrigins::Unfinished),
            None => Some(UnknownOrigins::NoCheckedBody),
        },
        Selection::File { .. } | Selection::Position { .. } => None,
    };
    let mut chosen: Vec<&IdeObligation> = types
        .ide_obligations
        .iter()
        .filter(|shown| select.accepts(snapshot, shown))
        .filter(|shown| !failed || shown.verdict != Some(IdeVerdict::Proved))
        .collect();
    chosen.sort_by_key(|shown| (shown.span.start, shown.span.end));
    let entries = chosen
        .into_iter()
        .map(|shown| ObligationEntry {
            obligation: shown.clone(),
            enclosing: binding_candidate(snapshots, number, shown.def),
            variants: variants(snapshots, number, shown),
        })
        .collect();
    Some(Obligations {
        snapshot: number,
        entries,
        unknown,
    })
}

/// 義務を選ぶ条件。
enum Selection {
    Def(crate::base::BindingId),
    File {
        key: String,
    },
    Position {
        key: String,
        line: u32,
        column: Option<u32>,
    },
}

impl Selection {
    fn accepts(&self, snapshot: &Snapshot, shown: &IdeObligation) -> bool {
        match self {
            Selection::Def(def) => shown.def == *def,
            Selection::File { key } => snapshot.files.get(key) == Some(&shown.span.file),
            Selection::Position { key, line, column } => {
                if snapshot.files.get(key) != Some(&shown.span.file) {
                    return false;
                }
                let Some(source) = snapshot.source(key) else {
                    return false;
                };
                match column {
                    Some(column) => super::target::locate(source, *line, Some(*column))
                        .is_some_and(|pos| covers(shown.span, pos)),
                    None => {
                        let first = source.line_col(shown.span.start).line;
                        let last = source.line_col(shown.span.end).line;
                        first <= *line && *line <= last
                    }
                }
            }
        }
    }
}

// 範囲が位置を覆うか。空の範囲は、その始まりの位置だけを覆う。
fn covers(span: Span, pos: BytePos) -> bool {
    span.start <= pos && (pos < span.end || span.start == span.end && pos == span.start)
}

/// 義務を同じものとみなす鍵: 定義の宣言の鍵、ファイルの鍵とバイトの範囲、求める条件の表示。
type ObligationKey = (Option<DeclKey>, Option<FileKey>, u32, u32, Option<String>);

fn key_of(snapshots: &[Snapshot], number: usize, shown: &IdeObligation) -> ObligationKey {
    let snapshot = snapshots.get(number);
    let def = binding_candidate(snapshots, number, shown.def)
        .and_then(|candidate| declaration_key(snapshots, &candidate));
    let file = snapshot
        .and_then(|snapshot| snapshot.file_key(shown.span.file))
        .cloned();
    (
        def,
        file,
        shown.span.start.0,
        shown.span.end.0,
        shown.requires.clone(),
    )
}

/// ほかのプログラムが同じ義務を違う判定にしたときの、プログラムごとの判定。全て同じなら空。
fn variants(snapshots: &[Snapshot], number: usize, shown: &IdeObligation) -> Vec<Variant> {
    let key = key_of(snapshots, number, shown);
    let mut found: Vec<Variant> = Vec::new();
    for (other, snapshot) in snapshots.iter().enumerate() {
        let Some((_, _, Some(types))) = tables(snapshot) else {
            continue;
        };
        let verdict = if other == number {
            Some(shown.verdict)
        } else {
            types
                .ide_obligations
                .iter()
                .find(|candidate| key_of(snapshots, other, candidate) == key)
                .map(|candidate| candidate.verdict)
        };
        if let Some(verdict) = verdict {
            found.push(Variant {
                entry: snapshot.entry.clone(),
                verdict,
            });
        }
    }
    if found.iter().all(|variant| variant.verdict == shown.verdict) {
        return Vec::new();
    }
    found
}
