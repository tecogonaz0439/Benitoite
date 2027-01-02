//! 位置の形の対象（`path:line:column` と `path:line`）を、展開の前の索引の名前に引き当てる。
//!
//! 位置が名前の範囲に入るかは半開区間（`start <= pos < end`）で決める。`path:line` はその行で始まる
//! 宣言の名前だけを対象にし、複数あれば候補を返す。仮引数・型引数・節の引数と、`match` の腕の二つ目
//! から後の選択肢の変数（一つ目の選択肢の変数を指す）は数えない。

use crate::base::{BindingId, FileId};
use crate::resolve::ResolveOutput;

use super::index::{NamePart, NameSite, PreExpansionIndex};
use super::snapshot::Snapshot;
use super::target::locate;

/// 位置の形の対象を引いた結果。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum PositionResolution {
    /// 名前に当たった。`binding` は名前解決の表から引けた束縛（修飾名の途中の段と引数のラベルは、
    /// 段ごとの参照の表と呼び出しの表を引く操作が決める。ここでは `None`）
    Name {
        site: NameSite,
        binding: Option<BindingId>,
    },
    /// 行と列はファイルの中だが、名前が無い（誤り `noNameAtPosition`）
    NoName,
    /// 行の宣言の名前が複数ある（誤り `ambiguous`）。名前の始まりの順
    Ambiguous(Vec<NameSite>),
    /// 行か列がファイルの外（誤り `noNameAtPosition`）
    OutsideFile,
    /// このプログラムはファイル `key` を読んでいないか、展開の前の索引を持たない
    Unavailable,
}

/// プログラム `snapshot` の中で、ファイル `key` の行と列（列を書かなければ行）の名前を引く。
pub fn resolve_position(
    snapshot: &Snapshot,
    key: &str,
    line: u32,
    column: Option<u32>,
) -> PositionResolution {
    let (Some(source), Some(file), Some((index, resolved))) = (
        snapshot.source(key),
        snapshot.files.get(key).copied(),
        tables(snapshot),
    ) else {
        return PositionResolution::Unavailable;
    };
    let Some(pos) = locate(source, line, column) else {
        return PositionResolution::OutsideFile;
    };
    if column.is_some() {
        return match index.name_at(file, pos) {
            Some(site) => found(*site, resolved),
            None => PositionResolution::NoName,
        };
    }
    let declared = declared_on_line(index, file, source, line);
    match declared.as_slice() {
        [] => PositionResolution::NoName,
        [site] => found(*site, resolved),
        _ => PositionResolution::Ambiguous(declared),
    }
}

// 行の中で始まる、宣言した名前（関数・定数・型・構成子・欄・型クラスとそのメソッド・エフェクトとその操作・
// 実装の中の関数・`bind` と `with` とパターンの変数）。仮引数・型引数・節の引数は数えない。
fn declared_on_line(
    index: &PreExpansionIndex,
    file: FileId,
    source: &crate::base::Source,
    line: u32,
) -> Vec<NameSite> {
    index
        .names(file)
        .iter()
        .filter(|site| site.part == NamePart::Declared && source.line_of(site.span.start) == line)
        .copied()
        .collect()
}

fn found(site: NameSite, resolved: &ResolveOutput) -> PositionResolution {
    let binding = match (site.part, site.node) {
        (NamePart::FnTypeParam, _) => site.binding,
        (NamePart::Segment { last: true, .. }, Some(node)) => resolved
            .refs
            .get(node)
            .or_else(|| resolved.decls.get(node))
            .copied(),
        (
            NamePart::Declared
            | NamePart::Parameter
            | NamePart::ImportAlias
            | NamePart::RefinementBinder,
            Some(node),
        ) => resolved
            .decls
            .get(node)
            .or_else(|| resolved.refs.get(node))
            .copied(),
        (NamePart::AlternativeVariable | NamePart::Field, Some(node)) => resolved
            .refs
            .get(node)
            .or_else(|| resolved.decls.get(node))
            .copied(),
        (NamePart::Segment { last: false, .. } | NamePart::Label { .. }, _)
        | (
            NamePart::Segment { .. }
            | NamePart::Declared
            | NamePart::Parameter
            | NamePart::AlternativeVariable
            | NamePart::ImportAlias
            | NamePart::RefinementBinder
            | NamePart::Field,
            None,
        ) => None,
    };
    PositionResolution::Name { site, binding }
}

// 展開の前の索引と名前解決の出力。索引は名前解決まで進んだプログラムが持つ（名前解決の誤りで止まった
// プログラムも、解決できた名前を引ける）。
fn tables(snapshot: &Snapshot) -> Option<(&PreExpansionIndex, &ResolveOutput)> {
    let stages = snapshot.result.ide.as_ref()?;
    let index = stages.index.as_ref()?;
    let resolved = match (&snapshot.result.program, &stages.partial) {
        (Some(program), _) => &program.resolved,
        (None, Some(partial)) => partial.resolved.as_ref()?,
        (None, None) => return None,
    };
    Some((index, resolved))
}

/// プログラム `snapshot` の中で、ファイル `key` の行 `line` で始まる名前の範囲（始まりの順。同じ範囲は一つ）。
/// 位置に名前が無いときの誤りに、その行の名前を位置付きで添えるために使う。索引を持たなければ空。
pub fn names_on_line(snapshot: &Snapshot, key: &str, line: u32) -> Vec<crate::base::Span> {
    let (Some(source), Some(file), Some((index, _))) = (
        snapshot.source(key),
        snapshot.files.get(key).copied(),
        tables(snapshot),
    ) else {
        return Vec::new();
    };
    let mut spans: Vec<crate::base::Span> = index
        .names(file)
        .iter()
        .filter(|site| source.line_of(site.span.start) == line)
        .map(|site| site.span)
        .collect();
    spans.sort_by_key(|span| (span.start, span.end));
    spans.dedup();
    spans
}
