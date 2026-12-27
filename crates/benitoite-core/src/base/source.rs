//! ソースと行の表、および行と列の変換（設計書 02-02「Sources and file IDs」「Lines and columns」）。

use super::{BytePos, FileId};

/// 読み込むソースファイルの大きさの上限（256 MiB）。超えたら読み込みの誤り E0101 とする。
/// ノード番号と束縛の番号を u32 に収めるための処理系の制限である。
pub const MAX_SOURCE_BYTES: usize = 256 * 1024 * 1024;

/// ソースの種類。構文解析器は prelude のソースでだけ修飾した関数の宣言を受け付ける（02-03）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SourceKind {
    User,
    Prelude,
}

/// 1 から数える行と列。列はコードポイントの数（02-02「Lines and columns」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LineCol {
    pub line: u32,
    pub column: u32,
}

/// 読み込んだソース一つ。読み込みの後は変更しない。
#[derive(Debug)]
pub struct Source {
    name: String,
    kind: SourceKind,
    text: Vec<u8>,
    /// 各行の先頭のバイトの位置。0 番目は常に 0。
    line_starts: Vec<BytePos>,
}

/// ソースの表。ファイル ID からソースを引く。読み込みを終えた後は変更しない（02-02）。
#[derive(Debug, Default)]
pub struct SourceTable {
    sources: Vec<Source>,
}

impl Source {
    /// 内容から行の表を作ってソースを作る。行は LF の直後から始まる（CR LF の CR は前の行に含む）。
    pub fn new(name: String, kind: SourceKind, text: Vec<u8>) -> Source {
        let mut line_starts = vec![BytePos(0)];

        for (index, byte) in text.iter().enumerate() {
            if *byte == b'\n' {
                let Some(start) = index.checked_add(1) else {
                    continue;
                };
                let start = u32::try_from(start).unwrap_or(u32::MAX);
                line_starts.push(BytePos(start));
            }
        }

        Source {
            name,
            kind,
            text,
            line_starts,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn kind(&self) -> SourceKind {
        self.kind
    }

    pub fn text(&self) -> &[u8] {
        &self.text
    }

    /// バイトの位置を行と列に変換する。ファイルの先頭の BOM は 1 行目の列に数えない。
    /// 位置が内容の長さを超えるときは、最後の行の末尾の行と列を返す。
    pub fn line_col(&self, pos: BytePos) -> LineCol {
        let (clamped_pos, line_index) = self.line_index(pos);
        let line_start = self
            .line_starts
            .get(line_index)
            .map(|start| usize::try_from(start.0).unwrap_or(usize::MAX))
            .unwrap_or(0);

        let mut count_start = line_start;
        if line_index == 0 && self.text.starts_with(b"\xEF\xBB\xBF") {
            count_start = count_start.max(b"\xEF\xBB\xBF".len().min(clamped_pos));
        }

        let column_count = if clamped_pos > count_start {
            count_code_points(&self.text, count_start, clamped_pos)
        } else {
            0
        };

        LineCol {
            line: u32::try_from(line_index)
                .unwrap_or(u32::MAX)
                .saturating_add(1),
            column: column_count.saturating_add(1),
        }
    }

    /// バイトの位置の行（1 から数える）。`line_col` の行と同じ値を、行の表の二分探索だけで求め、列を数えない。
    /// 列の数え方は位置から先の内容を読むので、行だけが要る所（プロファイルの行）で位置ごとに内容を読み直さない
    /// ために分けた。位置が内容の長さを超えるときは、最後の行を返す。
    pub fn line_of(&self, pos: BytePos) -> u32 {
        let (_, line_index) = self.line_index(pos);
        u32::try_from(line_index)
            .unwrap_or(u32::MAX)
            .saturating_add(1)
    }

    // 内容の長さで切り詰めた位置と、0 から数えた行の添字。`line_col` と `line_of` が同じ行を返すように一つにした。
    fn line_index(&self, pos: BytePos) -> (usize, usize) {
        let requested_pos = usize::try_from(pos.0).unwrap_or(usize::MAX);
        let clamped_pos = requested_pos.min(self.text.len());
        let position = u32::try_from(clamped_pos).unwrap_or(u32::MAX);
        let line_index = self
            .line_starts
            .partition_point(|start| start.0 <= position)
            .saturating_sub(1);
        (clamped_pos, line_index)
    }

    /// 1 から数えた行番号の行の内容。改行（LF と、CR LF の CR）と、1 行目の先頭の BOM を含まない。
    pub fn line_text(&self, line: u32) -> Option<&[u8]> {
        let (start, end) = self.line_bounds(line)?;
        self.text.get(start..end)
    }

    /// 行と列（1 から数え、列はコードポイントの数）のバイトの位置。`line_col` の逆で、`line_col` が
    /// その行と列を返す最初の位置を返す。1 行目の 1 列は先頭の BOM の後を指す。列は行の末尾
    /// （LF と、その前の CR の前）の一つ先まで受け付け、それより後と、ファイルの外の行は `None` にする。
    /// 不正な UTF-8 のバイトは、`line_col` と同じく一つを 1 列と数える。行を一度だけ前から読む。
    pub fn byte_pos(&self, at: LineCol) -> Option<BytePos> {
        let (start, end) = self.line_bounds(at.line)?;
        let target = at.column.checked_sub(1)?;
        let line = self.text.get(start..end)?;
        let mut column = 0_u32;
        let mut offset = 0_usize;
        while column < target {
            offset = offset.checked_add(next_unit_len(line.get(offset..)?)?)?;
            column = column.checked_add(1)?;
        }
        u32::try_from(start.checked_add(offset)?).ok().map(BytePos)
    }

    // 行の内容のバイトの範囲（`line_text` の範囲）。1 行目は先頭の BOM の後から、末尾は LF と、
    // その前の CR を除く。
    fn line_bounds(&self, line: u32) -> Option<(usize, usize)> {
        let line_index = usize::try_from(line.checked_sub(1)?).ok()?;
        let mut start = usize::try_from(self.line_starts.get(line_index)?.0).ok()?;
        if line_index == 0 && self.text.starts_with(b"\xEF\xBB\xBF") {
            start = b"\xEF\xBB\xBF".len();
        }
        let mut end = self
            .line_starts
            .get(line_index.checked_add(1)?)
            .and_then(|position| usize::try_from(position.0).ok())
            .unwrap_or(self.text.len());

        if end > start && self.text.get(end.checked_sub(1)?) == Some(&b'\n') {
            end = end.checked_sub(1)?;
            if end > start && self.text.get(end.checked_sub(1)?) == Some(&b'\r') {
                end = end.checked_sub(1)?;
            }
        }
        Some((start, end))
    }

    pub fn line_count(&self) -> u32 {
        u32::try_from(self.line_starts.len()).unwrap_or(u32::MAX)
    }
}

impl SourceTable {
    pub fn new() -> SourceTable {
        SourceTable::default()
    }

    /// ソースを加えてファイル ID を振る。ID は加えた順に 0 から振る。
    pub fn add(&mut self, source: Source) -> FileId {
        let id = FileId(u32::try_from(self.sources.len()).unwrap_or(u32::MAX));
        self.sources.push(source);
        id
    }

    pub fn get(&self, id: FileId) -> Option<&Source> {
        let index = usize::try_from(id.0).ok()?;
        self.sources.get(index)
    }

    pub fn iter(&self) -> impl Iterator<Item = (FileId, &Source)> {
        self.sources
            .iter()
            .enumerate()
            .filter_map(|(index, source)| {
                let id = FileId(u32::try_from(index).ok()?);
                Some((id, source))
            })
    }
}

// 位置が UTF-8 の文字途中でも列に加えず、不正 UTF-8 は先頭の 1 バイトごとに数える（設計書 02-02「Lines and columns」）。
fn count_code_points(text: &[u8], start: usize, end: usize) -> u32 {
    let mut offset = start;
    let mut count = 0_u32;

    while offset < end {
        let Some(remaining) = text.get(offset..) else {
            break;
        };
        let Some(bytes_to_position) = end.checked_sub(offset) else {
            break;
        };

        match std::str::from_utf8(remaining) {
            Ok(_) => {
                if let Some(prefix) = text.get(offset..end) {
                    count = count.saturating_add(count_complete_code_points(prefix));
                }
                break;
            }
            Err(error) if error.valid_up_to() >= bytes_to_position => {
                if let Some(prefix) = text.get(offset..end) {
                    count = count.saturating_add(count_complete_code_points(prefix));
                }
                break;
            }
            Err(error) => {
                let Some(invalid_start) = offset.checked_add(error.valid_up_to()) else {
                    break;
                };
                let Some(valid_prefix) = text.get(offset..invalid_start) else {
                    break;
                };
                count = count.saturating_add(count_complete_code_points(valid_prefix));
                count = count.saturating_add(1);
                let Some(next_offset) = invalid_start.checked_add(1) else {
                    break;
                };
                offset = next_offset;
            }
        }
    }

    count
}

// 行の残り `rest` の先頭の 1 列のバイト数。正しい UTF-8 の文字はその長さ、不正なバイトは 1 とする
// （`count_code_points` と同じ数え方）。残りが空なら `None`。
fn next_unit_len(rest: &[u8]) -> Option<usize> {
    let first = rest.first()?;
    let width = match first {
        0x00..=0x7F => 1,
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF7 => 4,
        _ => return Some(1),
    };
    let valid = rest
        .get(..width)
        .is_some_and(|bytes| std::str::from_utf8(bytes).is_ok());
    Some(if valid { width } else { 1 })
}

fn count_complete_code_points(bytes: &[u8]) -> u32 {
    let count = match std::str::from_utf8(bytes) {
        Ok(valid) => valid.chars().count(),
        Err(error) => {
            let valid_bytes = bytes.get(..error.valid_up_to()).unwrap_or_default();
            std::str::from_utf8(valid_bytes)
                .map(|valid| valid.chars().count())
                .unwrap_or(0)
        }
    };

    u32::try_from(count).unwrap_or(u32::MAX)
}

#[cfg(test)]
#[allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
// テストの失敗は assert で表し、準備データには必要な添字と算術を使う。
mod tests {
    use super::{BytePos, FileId, LineCol, Source, SourceKind, SourceTable};

    #[test]
    fn source_accessors_and_line_col_use_byte_positions_and_code_points() {
        let source = Source::new(
            "sample.bnt".to_owned(),
            SourceKind::User,
            b"ab\ncd".to_vec(),
        );

        assert_eq!(source.name(), "sample.bnt");
        assert_eq!(source.kind(), SourceKind::User);
        assert_eq!(source.text(), b"ab\ncd");
        assert_eq!(source.line_col(BytePos(0)), LineCol { line: 1, column: 1 });
        assert_eq!(source.line_col(BytePos(3)), LineCol { line: 2, column: 1 });
        assert_eq!(source.line_col(BytePos(5)), LineCol { line: 2, column: 3 });

        let unicode = Source::new(
            "unicode.bnt".to_owned(),
            SourceKind::User,
            "あいう".as_bytes().to_vec(),
        );
        assert_eq!(unicode.line_col(BytePos(4)), LineCol { line: 1, column: 2 });
        assert_eq!(unicode.line_col(BytePos(3)), LineCol { line: 1, column: 2 });
        assert_eq!(unicode.line_col(BytePos(6)), LineCol { line: 1, column: 3 });

        let bom = Source::new(
            "bom.bnt".to_owned(),
            SourceKind::User,
            "\u{FEFF}x".as_bytes().to_vec(),
        );
        assert_eq!(bom.line_col(BytePos(3)), LineCol { line: 1, column: 1 });
        assert_eq!(bom.line_text(1), Some(b"x".as_slice()));

        let empty = Source::new(String::new(), SourceKind::User, Vec::new());
        assert_eq!(empty.line_count(), 1);
        assert_eq!(empty.line_col(BytePos(0)), LineCol { line: 1, column: 1 });
        assert_eq!(
            source.line_col(BytePos(100)),
            LineCol { line: 2, column: 3 }
        );
    }

    #[test]
    fn line_of_is_the_line_of_line_col_at_every_position() {
        let texts: [&[u8]; 6] = [
            b"",
            b"a\nbc\n\nd",
            b"\xEF\xBB\xBFx\ny",
            b"a\r\nb\r\n",
            b"a\xFFb\n\xE3\x81\n\xE3\x81\x82z",
            b"\n\n\n",
        ];
        for text in texts {
            let source = Source::new("lines.bnt".to_owned(), SourceKind::User, text.to_vec());
            let end = u32::try_from(text.len()).unwrap();
            for pos in (0..=end.saturating_add(2)).chain([u32::MAX]) {
                assert_eq!(
                    source.line_of(BytePos(pos)),
                    source.line_col(BytePos(pos)).line,
                    "{text:?} at {pos}"
                );
            }
        }
    }

    #[test]
    fn line_col_counts_invalid_utf8_bytes_and_crlf_belongs_to_the_previous_line() {
        let invalid = Source::new(
            "invalid.bnt".to_owned(),
            SourceKind::User,
            b"a\xFFb".to_vec(),
        );
        assert_eq!(invalid.line_col(BytePos(2)), LineCol { line: 1, column: 3 });

        let incomplete = Source::new(
            "incomplete.bnt".to_owned(),
            SourceKind::User,
            b"\xE3\x81".to_vec(),
        );
        assert_eq!(
            incomplete.line_col(BytePos(2)),
            LineCol { line: 1, column: 3 }
        );

        let crlf = Source::new("crlf.bnt".to_owned(), SourceKind::User, b"a\r\nb".to_vec());
        assert_eq!(crlf.line_col(BytePos(1)), LineCol { line: 1, column: 2 });
        assert_eq!(crlf.line_col(BytePos(3)), LineCol { line: 2, column: 1 });
        assert_eq!(crlf.line_text(1), Some(b"a".as_slice()));
    }

    #[test]
    fn byte_pos_returns_the_first_position_of_each_line_and_column() {
        let texts: [&[u8]; 6] = [
            b"ab\ncd",
            b"\xEF\xBB\xBFab\r\nc\rd\n",
            "é日x\n\u{1F600}y".as_bytes(),
            b"a\xFFb\n\xE3\x81z\n\xF0\x9F",
            b"\n\r\n",
            b"",
        ];
        for text in texts {
            let source = Source::new("pos.bnt".to_owned(), SourceKind::User, text.to_vec());
            for line in 1..=source.line_count() {
                let (start, end) = source.line_bounds(line).unwrap();
                for pos in start..=end {
                    let at = source.line_col(BytePos(pos as u32));
                    let first = (start..=pos)
                        .find(|q| source.line_col(BytePos(*q as u32)) == at)
                        .unwrap();
                    assert_eq!(
                        source.byte_pos(at),
                        Some(BytePos(first as u32)),
                        "{text:?} at {pos}"
                    );
                }
                let past = source.line_col(BytePos(end as u32));
                let past = LineCol {
                    line: past.line,
                    column: past.column + 1,
                };
                assert_eq!(source.byte_pos(past), None, "{text:?} line {line}");
                assert_eq!(
                    source.byte_pos(LineCol { line, column: 0 }),
                    None,
                    "{text:?} line {line}"
                );
            }
            let outside = LineCol {
                line: source.line_count() + 1,
                column: 1,
            };
            assert_eq!(source.byte_pos(outside), None, "{text:?}");
            assert_eq!(source.byte_pos(LineCol { line: 0, column: 1 }), None);
        }
    }

    #[test]
    fn line_text_excludes_only_lf_and_its_preceding_cr() {
        let source = Source::new(
            "lines.bnt".to_owned(),
            SourceKind::User,
            b"a\r\nb\rc\n".to_vec(),
        );

        assert_eq!(source.line_count(), 3);
        assert_eq!(source.line_text(1), Some(b"a".as_slice()));
        assert_eq!(source.line_text(2), Some(b"b\rc".as_slice()));
        assert_eq!(source.line_text(3), Some(b"".as_slice()));
        assert_eq!(source.line_text(0), None);
        assert_eq!(source.line_text(4), None);
    }

    #[test]
    fn source_table_assigns_ids_and_supports_lookup_and_iteration() {
        let mut table = SourceTable::new();
        let first = Source::new("first".to_owned(), SourceKind::User, b"one".to_vec());
        let second = Source::new("second".to_owned(), SourceKind::Prelude, b"two".to_vec());

        assert_eq!(table.add(first), FileId(0));
        assert_eq!(table.add(second), FileId(1));
        assert_eq!(table.get(FileId(0)).map(Source::name), Some("first"));
        assert_eq!(table.get(FileId(1)).map(Source::name), Some("second"));
        assert!(table.get(FileId(2)).is_none());
        assert_eq!(
            table
                .iter()
                .map(|(id, source)| (id, source.name()))
                .collect::<Vec<_>>(),
            vec![(FileId(0), "first"), (FileId(1), "second")]
        );
    }
}
