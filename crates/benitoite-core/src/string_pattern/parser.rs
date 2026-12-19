//! 設計の正規表現の方言を読む解析器。断るときは文字の位置と理由を返す。

use std::fmt;

use super::syntax::{
    DEPTH_LIMIT, REPEAT_LIMIT, RegexArena, RegexId, SIZE_LIMIT, canonical_ranges,
    complement_ranges, is_scalar,
};

/// 解析を断る理由。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ParseErrorReason {
    /// 括弧・文字の集まり・量の形などが整っていない。
    Malformed,
    /// 設計の方言の外の書き方（対応しないエスケープ、位置の指定、非スカラー値など）。
    OutsideDialect,
    /// 繰り返しの演算子を繰り返しの演算子に直接重ねた。
    NestedQuantifier,
    /// 繰り返しの回数が上限を超えた。
    RepeatLimit,
    /// 展開した大きさが上限を超えた。
    SizeLimit,
    /// 括弧の入れ子の段数が上限を超えた。
    DepthLimit,
}

impl ParseErrorReason {
    /// 理由の短い名前。
    pub fn code(self) -> &'static str {
        match self {
            ParseErrorReason::Malformed => "malformed",
            ParseErrorReason::OutsideDialect => "outside_dialect",
            ParseErrorReason::NestedQuantifier => "nested_quantifier",
            ParseErrorReason::RepeatLimit => "repeat_limit",
            ParseErrorReason::SizeLimit => "size_limit",
            ParseErrorReason::DepthLimit => "depth_limit",
        }
    }
}

/// 解析の誤り。位置は 0 から数えた文字（Unicode スカラー値）の位置である。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ParseError {
    pub position: usize,
    pub reason: ParseErrorReason,
}

impl ParseError {
    fn new(position: usize, reason: ParseErrorReason) -> Self {
        Self { position, reason }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at character {}", self.reason.code(), self.position)
    }
}

impl std::error::Error for ParseError {}

fn is_quantifier_start(c: char) -> bool {
    matches!(c, '*' | '+' | '?' | '{')
}

fn is_escapable(c: char) -> bool {
    matches!(
        c,
        '.' | '*' | '+' | '?' | '(' | ')' | '[' | ']' | '{' | '}' | '|' | '\\' | '^' | '$' | '-'
    )
}

fn hex_value(c: char) -> Option<u32> {
    if c.is_ascii_digit() {
        Some((c as u32).saturating_sub('0' as u32))
    } else if ('a'..='f').contains(&c) {
        Some((c as u32).saturating_sub('a' as u32).saturating_add(10))
    } else if ('A'..='F').contains(&c) {
        Some((c as u32).saturating_sub('A' as u32).saturating_add(10))
    } else {
        None
    }
}

fn digit_value(c: char) -> Option<u32> {
    if c.is_ascii_digit() {
        Some((c as u32).saturating_sub('0' as u32))
    } else {
        None
    }
}

fn parse_number(chars: &[char], start: usize) -> Result<(u32, usize), ParseError> {
    let mut position = start;
    let mut value: u32 = 0;
    let mut digits: usize = 0;
    while let Some(&c) = chars.get(position) {
        let Some(d) = digit_value(c) else {
            break;
        };
        digits = digits.saturating_add(1);
        let Some(next) = value.checked_mul(10).and_then(|v| v.checked_add(d)) else {
            return Err(ParseError::new(start, ParseErrorReason::RepeatLimit));
        };
        if next > REPEAT_LIMIT {
            return Err(ParseError::new(start, ParseErrorReason::RepeatLimit));
        }
        value = next;
        position = position.saturating_add(1);
    }
    if digits == 0 {
        return Err(ParseError::new(start, ParseErrorReason::Malformed));
    }
    Ok((value, position))
}

fn parse_escape(chars: &[char], position: usize, slash: usize) -> Result<(u32, usize), ParseError> {
    let Some(&c) = chars.get(position) else {
        return Err(ParseError::new(slash, ParseErrorReason::Malformed));
    };
    match c {
        'n' => Ok((10, position.saturating_add(1))),
        't' => Ok((9, position.saturating_add(1))),
        'r' => Ok((13, position.saturating_add(1))),
        'u' => {
            let Some(&'{') = chars.get(position.saturating_add(1)) else {
                return Err(ParseError::new(position, ParseErrorReason::Malformed));
            };
            let mut cursor = position.saturating_add(2);
            let mut value: u32 = 0;
            let mut digits: usize = 0;
            loop {
                let Some(&d) = chars.get(cursor) else {
                    return Err(ParseError::new(slash, ParseErrorReason::Malformed));
                };
                if d == '}' {
                    if digits == 0 {
                        return Err(ParseError::new(slash, ParseErrorReason::Malformed));
                    }
                    if !is_scalar(value) {
                        return Err(ParseError::new(slash, ParseErrorReason::OutsideDialect));
                    }
                    return Ok((value, cursor.saturating_add(1)));
                }
                let Some(h) = hex_value(d) else {
                    return Err(ParseError::new(cursor, ParseErrorReason::Malformed));
                };
                if digits >= 6 {
                    return Err(ParseError::new(cursor, ParseErrorReason::Malformed));
                }
                value = value
                    .checked_mul(16)
                    .and_then(|v| v.checked_add(h))
                    .ok_or(ParseError::new(cursor, ParseErrorReason::Malformed))?;
                digits = digits.saturating_add(1);
                cursor = cursor.saturating_add(1);
            }
        }
        _ if is_escapable(c) => Ok((c as u32, position.saturating_add(1))),
        _ => Err(ParseError::new(position, ParseErrorReason::OutsideDialect)),
    }
}

fn repeat_size(body: u64, factor: u32, position: usize) -> Result<u64, ParseError> {
    let factor = u64::from(factor);
    let Some(size) = body.checked_mul(factor) else {
        return Err(ParseError::new(position, ParseErrorReason::SizeLimit));
    };
    if size > SIZE_LIMIT {
        return Err(ParseError::new(position, ParseErrorReason::SizeLimit));
    }
    Ok(size)
}

fn parse_quantifier_once(
    arena: &mut RegexArena,
    atom: RegexId,
    atom_size: u64,
    chars: &[char],
    position: usize,
) -> Result<(RegexId, u64, usize), ParseError> {
    let Some(&c) = chars.get(position) else {
        return Ok((atom, atom_size, position));
    };
    match c {
        '*' => {
            let size = repeat_size(atom_size, 1, position)?;
            Ok((
                arena.intern_repeat(atom, 0, None),
                size,
                position.saturating_add(1),
            ))
        }
        '+' => {
            let size = repeat_size(atom_size, 1, position)?;
            Ok((
                arena.intern_repeat(atom, 1, None),
                size,
                position.saturating_add(1),
            ))
        }
        '?' => {
            let size = repeat_size(atom_size, 1, position)?;
            Ok((
                arena.intern_repeat(atom, 0, Some(1)),
                size,
                position.saturating_add(1),
            ))
        }
        '{' => {
            let brace = position;
            let after_brace = position.saturating_add(1);
            let (m, after_m) = parse_number(chars, after_brace)?;
            let Some(&separator) = chars.get(after_m) else {
                return Err(ParseError::new(brace, ParseErrorReason::Malformed));
            };
            match separator {
                '}' => {
                    let size = repeat_size(atom_size, m.max(1), brace)?;
                    Ok((
                        arena.intern_repeat(atom, m, Some(m)),
                        size,
                        after_m.saturating_add(1),
                    ))
                }
                ',' => {
                    let after_comma = after_m.saturating_add(1);
                    if let Some(&'}') = chars.get(after_comma) {
                        let size = repeat_size(atom_size, m.max(1), brace)?;
                        return Ok((
                            arena.intern_repeat(atom, m, None),
                            size,
                            after_comma.saturating_add(1),
                        ));
                    }
                    let (n, after_n) = parse_number(chars, after_comma)?;
                    let Some(&'}') = chars.get(after_n) else {
                        return Err(ParseError::new(brace, ParseErrorReason::Malformed));
                    };
                    if m > n {
                        return Err(ParseError::new(brace, ParseErrorReason::Malformed));
                    }
                    let size = repeat_size(atom_size, n.max(1), brace)?;
                    Ok((
                        arena.intern_repeat(atom, m, Some(n)),
                        size,
                        after_n.saturating_add(1),
                    ))
                }
                _ => Err(ParseError::new(after_m, ParseErrorReason::Malformed)),
            }
        }
        _ => Ok((atom, atom_size, position)),
    }
}

fn parse_quantifier_suffix(
    arena: &mut RegexArena,
    atom: RegexId,
    atom_size: u64,
    chars: &[char],
    position: usize,
) -> Result<(RegexId, u64, usize), ParseError> {
    match chars.get(position) {
        Some(&c) if is_quantifier_start(c) => {
            let (quantified, size, next) =
                parse_quantifier_once(arena, atom, atom_size, chars, position)?;
            if let Some(&following) = chars.get(next)
                && is_quantifier_start(following)
            {
                return Err(ParseError::new(next, ParseErrorReason::NestedQuantifier));
            }
            Ok((quantified, size, next))
        }
        _ => Ok((atom, atom_size, position)),
    }
}

fn parse_class_char(chars: &[char], position: usize) -> Result<(u32, usize), ParseError> {
    let Some(&c) = chars.get(position) else {
        return Err(ParseError::new(position, ParseErrorReason::Malformed));
    };
    match c {
        '\\' => parse_escape(chars, position.saturating_add(1), position),
        ']' | '^' => Err(ParseError::new(position, ParseErrorReason::Malformed)),
        '-' => {
            if let Some(&']') = chars.get(position.saturating_add(1)) {
                Ok(('-' as u32, position.saturating_add(1)))
            } else {
                Err(ParseError::new(position, ParseErrorReason::Malformed))
            }
        }
        '&' | '~' => match chars.get(position.saturating_add(1)) {
            Some(&next) if next == c => {
                Err(ParseError::new(position, ParseErrorReason::OutsideDialect))
            }
            _ => Ok((c as u32, position.saturating_add(1))),
        },
        '[' => Ok(('[' as u32, position.saturating_add(1))),
        _ => Ok((c as u32, position.saturating_add(1))),
    }
}

fn parse_class(
    arena: &mut RegexArena,
    chars: &[char],
    mut position: usize,
) -> Result<(RegexId, usize), ParseError> {
    let mut negated = false;
    if let Some(&'^') = chars.get(position) {
        negated = true;
        position = position.saturating_add(1);
    }
    let Some(&first) = chars.get(position) else {
        return Err(ParseError::new(position, ParseErrorReason::Malformed));
    };
    if first == ']' {
        return Err(ParseError::new(position, ParseErrorReason::Malformed));
    }
    let mut items: Vec<(u32, u32)> = Vec::new();
    if first == '-' {
        items.push(('-' as u32, '-' as u32));
        position = position.saturating_add(1);
    }
    loop {
        let Some(&c) = chars.get(position) else {
            return Err(ParseError::new(position, ParseErrorReason::Malformed));
        };
        if c == ']' {
            let after = position.saturating_add(1);
            let canonical = canonical_ranges(&items);
            let final_ranges = if negated {
                complement_ranges(&canonical)
            } else {
                canonical
            };
            let atom = if final_ranges.is_empty() {
                arena.empty()
            } else {
                arena.intern_char_class(final_ranges)
            };
            return Ok((atom, after));
        }
        let (lo, after_lo) = parse_class_char(chars, position)?;
        if let Some(&'-') = chars.get(after_lo) {
            if let Some(&']') = chars.get(after_lo.saturating_add(1)) {
                items.push((lo, lo));
                position = after_lo;
                continue;
            }
            let hi_start = after_lo.saturating_add(1);
            let (hi, after_hi) = parse_class_char(chars, hi_start)?;
            if lo > hi {
                return Err(ParseError::new(after_lo, ParseErrorReason::Malformed));
            }
            items.push((lo, hi));
            position = after_hi;
        } else {
            items.push((lo, lo));
            position = after_lo;
        }
    }
}

fn finish_concat(arena: &mut RegexArena, current: &[RegexId]) -> RegexId {
    match current {
        [] => arena.epsilon(),
        [only] => *only,
        _ => arena.intern_concat(current.to_vec()),
    }
}

fn finish_alt(arena: &mut RegexArena, alts: &[RegexId], current: &[RegexId]) -> RegexId {
    let mut parts = alts.to_vec();
    parts.push(finish_concat(arena, current));
    match parts.as_slice() {
        [only] => *only,
        _ => arena.intern_alt(parts),
    }
}

struct Frame {
    current: Vec<RegexId>,
    current_size: u64,
    alts: Vec<RegexId>,
    alts_size: u64,
}

fn branch_size(current_size: u64) -> u64 {
    if current_size == 0 { 1 } else { current_size }
}

fn append_atom(
    current: &mut Vec<RegexId>,
    current_size: &mut u64,
    atom: RegexId,
    atom_size: u64,
    error_position: usize,
) -> Result<(), ParseError> {
    let Some(size) = current_size.checked_add(atom_size) else {
        return Err(ParseError::new(error_position, ParseErrorReason::SizeLimit));
    };
    if size > SIZE_LIMIT {
        return Err(ParseError::new(error_position, ParseErrorReason::SizeLimit));
    }
    current.push(atom);
    *current_size = size;
    Ok(())
}

/// パターンを読む。成功したら構文木の節の番号、失敗したら位置と理由を返す。
pub fn parse(arena: &mut RegexArena, pattern: &str) -> Result<RegexId, ParseError> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut position: usize = 0;
    let mut current: Vec<RegexId> = Vec::new();
    let mut current_size: u64 = 0;
    let mut alts: Vec<RegexId> = Vec::new();
    let mut alts_size: u64 = 0;
    let mut stack: Vec<Frame> = Vec::new();
    let dot = arena.intern_char_class(canonical_ranges(&[(0, 9), (11, 0x10FFFF)]));

    while let Some(&c) = chars.get(position) {
        match c {
            '(' => {
                if stack.len() >= DEPTH_LIMIT {
                    return Err(ParseError::new(position, ParseErrorReason::DepthLimit));
                }
                let frame = Frame {
                    current: std::mem::take(&mut current),
                    current_size,
                    alts: std::mem::take(&mut alts),
                    alts_size,
                };
                stack.push(frame);
                current_size = 0;
                alts_size = 0;
                position = position.saturating_add(1);
            }
            ')' => {
                let Some(frame) = stack.pop() else {
                    return Err(ParseError::new(position, ParseErrorReason::Malformed));
                };
                let Some(group_size) = alts_size.checked_add(branch_size(current_size)) else {
                    return Err(ParseError::new(position, ParseErrorReason::SizeLimit));
                };
                if group_size > SIZE_LIMIT {
                    return Err(ParseError::new(position, ParseErrorReason::SizeLimit));
                }
                let group = finish_alt(arena, &alts, &current);
                let (atom, atom_size, next) = parse_quantifier_suffix(
                    arena,
                    group,
                    group_size,
                    &chars,
                    position.saturating_add(1),
                )?;
                current = frame.current;
                current_size = frame.current_size;
                alts = frame.alts;
                alts_size = frame.alts_size;
                append_atom(&mut current, &mut current_size, atom, atom_size, position)?;
                position = next;
            }
            '|' => {
                let Some(new_alts_size) = alts_size.checked_add(branch_size(current_size)) else {
                    return Err(ParseError::new(position, ParseErrorReason::SizeLimit));
                };
                if new_alts_size > SIZE_LIMIT {
                    return Err(ParseError::new(position, ParseErrorReason::SizeLimit));
                }
                let branch = finish_concat(arena, &current);
                alts.push(branch);
                current.clear();
                current_size = 0;
                alts_size = new_alts_size;
                position = position.saturating_add(1);
            }
            '\\' => {
                let (value, after_escape) =
                    parse_escape(&chars, position.saturating_add(1), position)?;
                let atom = arena.intern_char_class(vec![(value, value)]);
                let (atom, atom_size, next) =
                    parse_quantifier_suffix(arena, atom, 1, &chars, after_escape)?;
                append_atom(&mut current, &mut current_size, atom, atom_size, position)?;
                position = next;
            }
            '[' => {
                let (atom, after_class) = parse_class(arena, &chars, position.saturating_add(1))?;
                let (atom, atom_size, next) =
                    parse_quantifier_suffix(arena, atom, 1, &chars, after_class)?;
                append_atom(&mut current, &mut current_size, atom, atom_size, position)?;
                position = next;
            }
            '.' => {
                let (atom, atom_size, next) =
                    parse_quantifier_suffix(arena, dot, 1, &chars, position.saturating_add(1))?;
                append_atom(&mut current, &mut current_size, atom, atom_size, position)?;
                position = next;
            }
            '*' | '+' | '?' | '{' | '}' | ']' => {
                return Err(ParseError::new(position, ParseErrorReason::Malformed));
            }
            '^' | '$' => {
                return Err(ParseError::new(position, ParseErrorReason::OutsideDialect));
            }
            _ => {
                let value = c as u32;
                let atom = arena.intern_char_class(vec![(value, value)]);
                let (atom, atom_size, next) =
                    parse_quantifier_suffix(arena, atom, 1, &chars, position.saturating_add(1))?;
                append_atom(&mut current, &mut current_size, atom, atom_size, position)?;
                position = next;
            }
        }
    }

    if !stack.is_empty() {
        return Err(ParseError::new(chars.len(), ParseErrorReason::Malformed));
    }
    let Some(final_size) = alts_size.checked_add(branch_size(current_size)) else {
        return Err(ParseError::new(chars.len(), ParseErrorReason::SizeLimit));
    };
    if final_size > SIZE_LIMIT {
        return Err(ParseError::new(chars.len(), ParseErrorReason::SizeLimit));
    }
    Ok(finish_alt(arena, &alts, &current))
}
