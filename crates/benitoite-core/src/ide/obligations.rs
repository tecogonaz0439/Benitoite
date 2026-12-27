//! `obligations`: 篩の義務の位置・求める条件・分かっている事実・判定。
//!
//! 義務の表示は、型検査が本体の義務を判定した直後に控えた表（`TypeckOutput::ide_obligations`。
//! [`crate::typeck::IdeObligation`]）から作る。ここでは対象（関数・位置・ファイル）で義務を選び、答えに使う
//! プログラム（対象のファイルを読んだ正のプログラム、関数なら宣言の正のプログラム）の判定を答える。
//! 同じ義務をほかのプログラムも判定し、判定が違えば、プログラムごとの判定を `variants` に添える
//! （入口ごとに `limits` が違うとき）。義務は、義務を持つ定義の宣言の鍵・義務の位置（ファイルの鍵とバイトの範囲）・
//! 義務の種類・求める条件の表示の組で同じものとみなす。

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

/// 義務が分からない定義一つ（封筒の `summary` の `unknownBodies` の要素）。
#[derive(Clone, PartialEq, Debug)]
pub struct UnknownBody {
    /// 定義の、答えに使ったプログラムの候補
    pub candidate: Candidate,
    /// 分からないわけ
    pub reason: UnknownOrigins,
}

/// `obligations` の答え。
#[derive(Clone, PartialEq, Debug)]
pub struct Obligations {
    /// 答えに使ったプログラムの番号
    pub snapshot: usize,
    /// 位置の順の義務
    pub entries: Vec<ObligationEntry>,
    /// 答えに含む定義のうち、義務が分からないもの（位置の順）。本体の検査が表を埋めずに終わった（型引数の形の
    /// 誤り、E0208）か、検査が本体を読まない関数（外部の関数、標準ライブラリ）である。ファイルと位置の対象では、
    /// 対象のファイル（位置なら、その位置を覆う定義）のうち本体の検査が表を埋めずに終わった定義を並べる
    pub unknown: Vec<UnknownBody>,
}

/// 対象の義務。答えに使うプログラムが型検査まで進まなかったときは `None`。`failed` は証明できなかった義務
/// （答えに使ったプログラムか、同じ義務を判定したほかのプログラムの判定が `proved` でないもの）だけに絞るか。
pub fn obligations(
    snapshots: &[Snapshot],
    target: &ObligationsTarget,
    failed: bool,
) -> Option<Obligations> {
    let mut function = None;
    let (number, select): (usize, Selection) = match target {
        ObligationsTarget::Function(candidate) => {
            let best = best_candidate(snapshots, candidate);
            let found = (best.snapshot, Selection::Def(best.binding));
            function = Some(best);
            found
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
    let (_, resolved, types) = tables(snapshot)?;
    let types = types?;
    let unknown = match &function {
        // 関数の対象は、その関数の義務が分からないときだけ並べる
        Some(best) => function_unknown(best, types).into_iter().collect(),
        None => unknown_bodies(snapshots, number, &select, resolved, types),
    };
    let mut chosen: Vec<&IdeObligation> = types
        .ide_obligations
        .iter()
        .filter(|shown| match &select {
            Selection::Def(def) => shown.def == *def,
            Selection::File { .. } | Selection::Position { .. } => {
                select.accepts(snapshot, shown.span)
            }
        })
        .collect();
    chosen.sort_by_key(|shown| (shown.span.start, shown.span.end));
    // `--failed` は、ほかの入口の判定も見てから絞る（答えに使ったプログラムで証明できても、別の入口で
    // 証明できなかった義務を残す）
    let entries = chosen
        .into_iter()
        .map(|shown| ObligationEntry {
            obligation: shown.clone(),
            enclosing: binding_candidate(snapshots, number, shown.def),
            variants: variants(snapshots, number, shown),
        })
        .filter(|entry| {
            !failed
                || entry.obligation.verdict != Some(IdeVerdict::Proved)
                || entry
                    .variants
                    .iter()
                    .any(|variant| variant.verdict != Some(IdeVerdict::Proved))
        })
        .collect();
    Some(Obligations {
        snapshot: number,
        entries,
        unknown,
    })
}

/// 関数の対象の義務が分からないわけ。本体の表の項目は、本体を検査し終えたら `Some(Some(..))`、表を埋めずに
/// 終えたら `Some(None)`、本体を検査しなかったら `None` である（`effects` と同じ表で決める）。
fn function_unknown(best: &Candidate, types: &crate::typeck::TypeckOutput) -> Option<UnknownBody> {
    let reason = match types.ide_effect_origins.get(&best.binding) {
        Some(Some(_)) => return None,
        Some(None) => UnknownOrigins::Unfinished,
        None => UnknownOrigins::NoCheckedBody,
    };
    Some(UnknownBody {
        candidate: best.clone(),
        reason,
    })
}

/// ファイルと位置の対象の、答えに含む定義のうち本体の検査が表を埋めずに終わったもの。
fn unknown_bodies(
    snapshots: &[Snapshot],
    number: usize,
    select: &Selection,
    resolved: &crate::resolve::ResolveOutput,
    types: &crate::typeck::TypeckOutput,
) -> Vec<UnknownBody> {
    let Some(snapshot) = snapshots.get(number) else {
        return Vec::new();
    };
    let asts = super::query::asts_of(snapshot).unwrap_or_default();
    let mut found: Vec<(Span, UnknownBody)> = types
        .ide_effect_origins
        .iter()
        .filter(|(_, origins)| origins.is_none())
        .filter_map(|(def, _)| {
            let name = resolved.bindings.get(*def)?.span?;
            // 定義の全体の範囲（位置の対象は、その位置を覆う定義だけを並べる）
            let (_, whole) = super::query::find_declaration(asts, name)?;
            let candidate = binding_candidate(snapshots, number, *def)?;
            select.accepts(snapshot, whole).then_some((
                whole,
                UnknownBody {
                    candidate,
                    reason: UnknownOrigins::Unfinished,
                },
            ))
        })
        .collect();
    found.sort_by_key(|(whole, _)| (whole.start, whole.end));
    found.into_iter().map(|(_, found)| found).collect()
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
    /// 範囲 `span`（義務の位置か定義の全体の範囲）を答えに含むか。関数の対象は義務の定義で選ぶので、
    /// 範囲では選ばない。
    fn accepts(&self, snapshot: &Snapshot, span: Span) -> bool {
        match self {
            Selection::Def(_) => true,
            Selection::File { key } => snapshot.files.get(key) == Some(&span.file),
            Selection::Position { key, line, column } => {
                if snapshot.files.get(key) != Some(&span.file) {
                    return false;
                }
                let Some(source) = snapshot.source(key) else {
                    return false;
                };
                match column {
                    Some(column) => super::target::locate(source, *line, Some(*column))
                        .is_some_and(|pos| covers(span, pos)),
                    None => {
                        let first = source.line_col(span.start).line;
                        let last = source.line_col(span.end).line;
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

/// 義務を同じものとみなす鍵: 定義の宣言の鍵、ファイルの鍵とバイトの範囲、義務の種類、求める条件の表示。
/// 種類を含めるのは、同じ範囲に別の事情の義務が重なり、求める条件が描けない（`None`）か同じ表示のときに、
/// 別の義務を同じとみなさないためである。
type ObligationKey = (
    Option<DeclKey>,
    Option<FileKey>,
    u32,
    u32,
    &'static str,
    Option<String>,
);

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
        shown.kind,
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
