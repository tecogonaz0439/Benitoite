//! 操作の対象（`<target>`）の字面の読み方。
//!
//! 位置の形か名前の形かは字面だけで決め、ファイルがあるかを見ない。文字列に `/` を含むか、
//! 末尾の `:<数字>` と `:<数字>:<数字>` を除いた残りが `.bnt` で終わるときは位置の形とする。
//! Benitoite の識別子と修飾名は `/` と `:` を含まないので、重なるのは `bnt` という名前の宣言を
//! 修飾名で書いたとき（`Lib.bnt`）だけであり、その字面は位置の形として読む。

/// 対象の字面を読んだ形。名前の解決と位置の引き当ては、検査の結果を持つ側で行う。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TargetSpec {
    /// `path:line:column`（列あり）か `path:line`（列なし）
    Position {
        path: String,
        line: u32,
        column: Option<u32>,
    },
    /// 行の無い位置の形。ファイルだけを受け付ける操作で使い、ほかの操作では誤りにする
    File { path: String },
    /// 修飾名か修飾しない名前（`Lib.Price.total`・`Shape.Circle`・`total`）
    Name { segments: Vec<String> },
    /// 実装の中の関数（`Describe[Integer].describe`）。`ty` は角括弧の中の字面のまま
    ImplFunction {
        class: Vec<String>,
        ty: String,
        function: String,
    },
    /// 名前の形として読めない字面（空の段、閉じない角括弧など）
    Malformed,
}

/// 対象の字面を読む。
pub fn parse(text: &str) -> TargetSpec {
    let (rest, numbers) = strip_numbers(text);
    if text.contains('/') || rest.ends_with(".bnt") {
        return match numbers.as_slice() {
            [] => TargetSpec::File {
                path: text.to_owned(),
            },
            [line] => TargetSpec::Position {
                path: rest.to_owned(),
                line: *line,
                column: None,
            },
            [line, column, ..] => TargetSpec::Position {
                path: rest.to_owned(),
                line: *line,
                column: Some(*column),
            },
        };
    }
    parse_name(text)
}

// 末尾の `:<数字>` を二つまで外す。外した数は前から順に並べる（行、列）。
fn strip_numbers(text: &str) -> (&str, Vec<u32>) {
    let mut rest = text;
    let mut numbers = Vec::new();
    for _ in 0..2 {
        let Some((head, tail)) = rest.rsplit_once(':') else {
            break;
        };
        if tail.is_empty() || !tail.bytes().all(|b| b.is_ascii_digit()) {
            break;
        }
        let Ok(value) = tail.parse::<u32>() else {
            break;
        };
        numbers.insert(0, value);
        rest = head;
    }
    (rest, numbers)
}

fn parse_name(text: &str) -> TargetSpec {
    if let Some(open) = text.find('[') {
        let Some(close) = matching_bracket(text, open) else {
            return TargetSpec::Malformed;
        };
        let (Some(class), Some(ty), Some(after)) = (
            text.get(..open),
            text.get(open.saturating_add(1)..close),
            text.get(close.saturating_add(1)..),
        ) else {
            return TargetSpec::Malformed;
        };
        let Some(function) = after.strip_prefix('.') else {
            return TargetSpec::Malformed;
        };
        let (Some(class), true) = (segments(class), identifier(function)) else {
            return TargetSpec::Malformed;
        };
        if ty.trim().is_empty() {
            return TargetSpec::Malformed;
        }
        return TargetSpec::ImplFunction {
            class,
            ty: ty.to_owned(),
            function: function.to_owned(),
        };
    }
    match segments(text) {
        Some(segments) => TargetSpec::Name { segments },
        None => TargetSpec::Malformed,
    }
}

// 開き角括弧に対応する閉じ角括弧の位置。入れ子（`Show[List[T]]`）を数える。
fn matching_bracket(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (index, byte) in text.bytes().enumerate().skip(open) {
        match byte {
            b'[' => depth = depth.saturating_add(1),
            b']' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}

fn segments(text: &str) -> Option<Vec<String>> {
    let parts: Vec<String> = text.split('.').map(str::to_owned).collect();
    parts.iter().all(|part| identifier(part)).then_some(parts)
}

// 識別子の字面だけを確かめる。予約語や大文字と小文字の決まりは名前の解決で確かめる。
fn identifier(text: &str) -> bool {
    let mut chars = text.chars();
    chars
        .next()
        .is_some_and(|first| first.is_alphabetic() || first == '_')
        && chars.all(|c| c.is_alphanumeric() || c == '_')
}

/// 位置の形の行と列（列はコードポイントで数え、1 から始める）を、ファイルの中のバイトの位置に引き当てる。
/// 列を書かないときは行の始まりを返す。行がファイルの外か、列が行の末尾（改行の前）より後なら
/// `None` を返す（誤り `noNameAtPosition`）。列の数え方は診断の位置（`Source::line_col`）と同じにする
/// ため、候補のバイトの位置を `line_col` に通して比べる。
pub fn locate(
    source: &crate::base::Source,
    line: u32,
    column: Option<u32>,
) -> Option<crate::base::BytePos> {
    let text = source.text();
    let line_index = usize::try_from(line.checked_sub(1)?).ok()?;
    let start = if line_index == 0 {
        0
    } else {
        text.iter()
            .enumerate()
            .filter(|(_, byte)| **byte == b'\n')
            .nth(line_index.checked_sub(1)?)
            .and_then(|(index, _)| index.checked_add(1))?
    };
    let rest = text.get(start..)?;
    if start == text.len() && line_index > 0 {
        // 最後の改行の後の空の行は、エディタの見せ方に合わせて行として数える
        return column
            .is_none_or(|column| column == 1)
            .then(|| byte_pos(start));
    }
    let end = rest
        .iter()
        .position(|byte| *byte == b'\n')
        .map_or(text.len(), |offset| start.saturating_add(offset));
    let Some(column) = column else {
        return Some(byte_pos(start));
    };
    (start..=end)
        .map(byte_pos)
        .find(|pos| source.line_col(*pos).column == column && source.line_col(*pos).line == line)
}

fn byte_pos(offset: usize) -> crate::base::BytePos {
    crate::base::BytePos(u32::try_from(offset).unwrap_or(u32::MAX))
}
