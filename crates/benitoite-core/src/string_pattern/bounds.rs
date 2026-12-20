//! 長さの界と文字の範囲。

use super::syntax::{RegexArena, RegexId, RegexNode};

/// 長さの界。下限と、上端があればその値。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LengthBounds {
    pub lower: u64,
    pub upper: Option<u64>,
}

/// 区間がスカラー値を含むか。Lean の `rangeHasScalar` と同じ。
pub fn range_has_scalar(lo: u32, hi: u32) -> bool {
    lo <= hi && (lo <= 0xD7FF || (0xE000 <= hi && lo <= 0x10FFFF))
}

/// 文字の集まりがスカラー値を含むか。Lean の `classHasScalar` と同じ。
pub fn class_has_scalar(ranges: &[(u32, u32)]) -> bool {
    ranges.iter().any(|&(lo, hi)| range_has_scalar(lo, hi))
}

/// 長さの界を求める。空の言語、または計算のあふれのときは `None` を返す。
pub fn length_bounds(arena: &RegexArena, id: RegexId) -> Option<LengthBounds> {
    let node = arena.node(id)?;
    match node {
        RegexNode::Empty => None,
        RegexNode::Epsilon => Some(LengthBounds {
            lower: 0,
            upper: Some(0),
        }),
        RegexNode::CharClass(ranges) => {
            if class_has_scalar(ranges) {
                Some(LengthBounds {
                    lower: 1,
                    upper: Some(1),
                })
            } else {
                None
            }
        }
        RegexNode::Concat(parts) => {
            let mut lower: u64 = 0;
            let mut upper: Option<u64> = Some(0);
            for &part in parts {
                let bounds = length_bounds(arena, part)?;
                lower = lower.checked_add(bounds.lower)?;
                upper = match (upper, bounds.upper) {
                    (Some(a), Some(b)) => Some(a.checked_add(b)?),
                    (Some(_), None) | (None, _) => None,
                };
            }
            Some(LengthBounds { lower, upper })
        }
        RegexNode::Alt(parts) => {
            let mut found: Option<LengthBounds> = None;
            for &part in parts {
                let Some(bounds) = length_bounds(arena, part) else {
                    continue;
                };
                found = match found {
                    None => Some(bounds),
                    Some(current) => {
                        let lower = current.lower.min(bounds.lower);
                        let upper = match (current.upper, bounds.upper) {
                            (Some(a), Some(b)) => Some(a.max(b)),
                            (Some(_), None) | (None, _) => None,
                        };
                        Some(LengthBounds { lower, upper })
                    }
                };
            }
            found
        }
        RegexNode::Repeat { body, lo, hi } => {
            let body_bounds = length_bounds(arena, *body);
            match body_bounds {
                None => {
                    if *lo == 0 {
                        Some(LengthBounds {
                            lower: 0,
                            upper: Some(0),
                        })
                    } else {
                        None
                    }
                }
                Some(body_bounds) => match hi {
                    Some(n) => {
                        if n < lo {
                            return None;
                        }
                        let lower = body_bounds.lower.checked_mul(u64::from(*lo))?;
                        let upper = match body_bounds.upper {
                            Some(m) => Some(m.checked_mul(u64::from(*n))?),
                            None => None,
                        };
                        Some(LengthBounds { lower, upper })
                    }
                    None => {
                        let lower = body_bounds.lower.checked_mul(u64::from(*lo))?;
                        let upper = match body_bounds.upper {
                            Some(0) => Some(0),
                            Some(_) | None => None,
                        };
                        Some(LengthBounds { lower, upper })
                    }
                },
            }
        }
    }
}

/// 区間のスカラー値の最小値。Lean の `rangeScalarMin` と同じ。
pub fn range_scalar_min(lo: u32, hi: u32) -> Option<u32> {
    if lo <= hi.min(0xD7FF) {
        Some(lo)
    } else if lo.max(0xE000) <= hi.min(0x10FFFF) {
        Some(lo.max(0xE000))
    } else {
        None
    }
}

/// 区間のスカラー値の最大値。Lean の `rangeScalarMax` と同じ。
pub fn range_scalar_max(lo: u32, hi: u32) -> Option<u32> {
    if lo.max(0xE000) <= hi.min(0x10FFFF) {
        Some(hi.min(0x10FFFF))
    } else if lo <= hi.min(0xD7FF) {
        Some(hi.min(0xD7FF))
    } else {
        None
    }
}

/// 区間に含まれる全てのスカラー値が `[lo, hi]` に収まるか。Lean の `rangeWithin` と同じ。
pub fn range_within(lo: u32, hi: u32, lower: u32, upper: u32) -> bool {
    match (range_scalar_min(lo, hi), range_scalar_max(lo, hi)) {
        (Some(minimum), Some(maximum)) => lower <= minimum && maximum <= upper,
        _ => true,
    }
}

/// 構文木の全ての文字の集まりが `[lo, hi]` に収まるか。Lean の `charsWithin` と同じ。
pub fn chars_within(arena: &RegexArena, id: RegexId, lo: char, hi: char) -> bool {
    let lower = u32::from(lo);
    let upper = u32::from(hi);
    let Some(node) = arena.node(id) else {
        return true;
    };
    match node {
        RegexNode::Empty | RegexNode::Epsilon => true,
        RegexNode::CharClass(ranges) => ranges
            .iter()
            .all(|&(range_lo, range_hi)| range_within(range_lo, range_hi, lower, upper)),
        RegexNode::Concat(parts) | RegexNode::Alt(parts) => {
            parts.iter().all(|&part| chars_within(arena, part, lo, hi))
        }
        RegexNode::Repeat { body, .. } => chars_within(arena, *body, lo, hi),
    }
}

/// 構文木の全ての文字の集まりの最小と最大を返す。
///
/// 正規化した区間の列から、サロゲートを避けたスカラー値の最小と最大を取る。
/// 文字を持たない構文木では `('a', 'a')` を返す。返した範囲には構文木の全ての
/// 文字が収まるので、`chars_within` が真になる。
pub fn char_bounds(arena: &RegexArena, id: RegexId) -> Option<(char, char)> {
    fn visit(arena: &RegexArena, id: RegexId, bounds: &mut Option<(u32, u32)>) -> Option<()> {
        let node = arena.node(id)?;
        match node {
            RegexNode::Empty | RegexNode::Epsilon => {}
            RegexNode::CharClass(ranges) => {
                for &(lo, hi) in ranges {
                    if let Some(minimum) = range_scalar_min(lo, hi) {
                        *bounds = Some(match *bounds {
                            Some((current_lo, current_hi)) => (current_lo.min(minimum), current_hi),
                            None => (minimum, minimum),
                        });
                    }
                    if let Some(maximum) = range_scalar_max(lo, hi) {
                        *bounds = Some(match *bounds {
                            Some((current_lo, current_hi)) => (current_lo, current_hi.max(maximum)),
                            None => (maximum, maximum),
                        });
                    }
                }
            }
            RegexNode::Concat(parts) | RegexNode::Alt(parts) => {
                for &part in parts {
                    visit(arena, part, bounds)?;
                }
            }
            RegexNode::Repeat { body, .. } => visit(arena, *body, bounds)?,
        }
        Some(())
    }
    let mut bounds = None;
    visit(arena, id, &mut bounds)?;
    let (lo, hi) = bounds.unwrap_or((u32::from('a'), u32::from('a')));
    Some((char::from_u32(lo)?, char::from_u32(hi)?))
}
