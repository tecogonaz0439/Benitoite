//! 正規表現の構文木・正準化・正規化・比較・導関数の共通の土台。

use std::cmp::Ordering;
use std::collections::HashMap;

/// パターンの展開した大きさの上限（Lean の `parserSizeLimit` と同じ）。
pub const SIZE_LIMIT: u64 = 4096;
/// 括弧の入れ子の段数の上限（Lean の `parserDepthLimit` と同じ）。
pub const DEPTH_LIMIT: usize = 100;
/// 繰り返しの回数の上限。
pub const REPEAT_LIMIT: u32 = 1000;
/// 表の要素の上限。
pub const TABLE_LIMIT: usize = 65_536;
/// Unicode のスカラー値の上限。
pub const SCALAR_MAX: u32 = 0x10FFFF;
/// サロゲートの範囲。
pub const SURROGATE_START: u32 = 0xD800;
pub const SURROGATE_END: u32 = 0xDFFF;
/// スカラー値の二つの区間の境。
pub const LOW_SCALAR_MAX: u32 = 0xD7FF;
pub const HIGH_SCALAR_MIN: u32 = 0xE000;

/// スカラー値かどうか。
pub fn is_scalar(n: u32) -> bool {
    n < SURROGATE_START || (SURROGATE_END < n && n < SCALAR_MAX.saturating_add(1))
}

/// 共有した構文木の節の番号。等しさは番号の比較だけで決まる。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct RegexId(pub usize);

/// 構文木の一つの節。子は共有した節の番号で指す。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum RegexNode {
    Empty,
    Epsilon,
    CharClass(Vec<(u32, u32)>),
    Concat(Vec<RegexId>),
    Alt(Vec<RegexId>),
    Repeat {
        body: RegexId,
        lo: u32,
        hi: Option<u32>,
    },
}

impl RegexNode {
    fn rank(&self) -> u8 {
        match self {
            RegexNode::Empty => 0,
            RegexNode::Epsilon => 1,
            RegexNode::CharClass(_) => 2,
            RegexNode::Concat(_) => 3,
            RegexNode::Alt(_) => 4,
            RegexNode::Repeat { .. } => 5,
        }
    }
}

/// 区間をスカラー値の全体へ切り詰め、サロゲートをまたぐ区間を二つに分ける。
fn clip_range(lo: u32, hi: u32, out: &mut Vec<(u32, u32)>) {
    if lo < SURROGATE_START {
        out.push((lo, hi.min(LOW_SCALAR_MAX)));
    }
    if lo <= SCALAR_MAX && HIGH_SCALAR_MIN <= hi {
        out.push((lo.max(HIGH_SCALAR_MIN), hi.min(SCALAR_MAX)));
    }
}

/// 隣り合う区間を併合するか。サロゲートの境をまたいでは併合しない。
fn mergeable(a: (u32, u32), b: (u32, u32)) -> bool {
    b.0 <= a.1.saturating_add(1) && !(a.1 == LOW_SCALAR_MAX && b.0 == HIGH_SCALAR_MIN)
}

/// 区間の列を正規化する（クリップ、並べ替え、重なりと隣接の併合）。Lean の `normalizeRanges` と同じ。
pub fn normalize_ranges(ranges: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let mut clipped = Vec::new();
    for &(lo, hi) in ranges {
        clip_range(lo, hi, &mut clipped);
    }
    clipped.sort_unstable();
    let mut merged: Vec<(u32, u32)> = Vec::new();
    for range in clipped {
        if let Some(&last) = merged.last()
            && mergeable(last, range)
        {
            let end = last.1.max(range.1);
            if let Some(slot) = merged.last_mut() {
                slot.1 = end;
            }
            continue;
        }
        merged.push(range);
    }
    merged
}

/// スカラー値 `n` が区間の列に入るか。
pub fn in_ranges_nat(ranges: &[(u32, u32)], n: u32) -> bool {
    ranges.iter().any(|&(lo, hi)| lo <= n && n <= hi)
}

/// 文字 `c` が区間の列に入るか。
pub fn in_ranges(ranges: &[(u32, u32)], c: char) -> bool {
    in_ranges_nat(ranges, u32::from(c))
}

/// 一つのスカラー区間から区間の列を引いた残り。
fn subtract_segment(
    seg_hi: u32,
    ranges: &[(u32, u32)],
    mut cur: u32,
    mut out: Vec<(u32, u32)>,
) -> Vec<(u32, u32)> {
    for &(lo, hi) in ranges {
        if hi < cur {
            continue;
        }
        if seg_hi < lo {
            if cur <= seg_hi {
                out.push((cur, seg_hi));
            }
            return out;
        }
        if cur < lo {
            let end = lo.saturating_sub(1).min(seg_hi);
            out.push((cur, end));
        }
        let next = cur.max(hi.saturating_add(1));
        if seg_hi < next {
            return out;
        }
        cur = next;
    }
    if cur <= seg_hi {
        out.push((cur, seg_hi));
    }
    out
}

/// スカラー値の全体から区間の列を引いた残り。Lean の `complementRanges` と同じ。
pub fn complement_ranges(ranges: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let normalized = normalize_ranges(ranges);
    let first = subtract_segment(LOW_SCALAR_MAX, &normalized, 0, Vec::new());
    let second = subtract_segment(SCALAR_MAX, &normalized, HIGH_SCALAR_MIN, Vec::new());
    let mut combined = first;
    combined.extend(second);
    normalize_ranges(&combined)
}

fn compare_range_lists(left: &[(u32, u32)], right: &[(u32, u32)]) -> Ordering {
    for (a, b) in left.iter().zip(right.iter()) {
        let ordering = a.cmp(b);
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    left.len().cmp(&right.len())
}

fn segment_partition(ranges: &[(u32, u32)], seg_lo: u32, seg_hi: u32) -> Vec<(u32, u32)> {
    let mut cuts = vec![seg_lo, seg_hi.saturating_add(1)];
    for &(lo, hi) in ranges {
        let a = lo.max(seg_lo);
        let b = hi.min(seg_hi);
        if a <= b {
            cuts.push(a);
            cuts.push(b.saturating_add(1));
        }
    }
    cuts.sort_unstable();
    cuts.dedup();
    let mut out = Vec::new();
    for pair in cuts.windows(2) {
        if let [a, b] = pair
            && a < b
        {
            out.push((*a, b.saturating_sub(1)));
        }
    }
    out
}

/// 文字の集まりの区間の列から、スカラー値の全体を区間に分ける。Lean の `statePartition` の区間の計算と同じ。
pub fn partition_from_ranges(ranges: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let mut out = segment_partition(ranges, 0, LOW_SCALAR_MAX);
    out.extend(segment_partition(ranges, HIGH_SCALAR_MIN, SCALAR_MAX));
    out
}

/// 構文木の節の表。同じ節は一つだけ持ち、番号で指す。
pub struct RegexArena {
    nodes: Vec<RegexNode>,
    interned: HashMap<RegexNode, RegexId>,
    empty_id: RegexId,
    epsilon_id: RegexId,
    normalize_cache: HashMap<RegexId, RegexId>,
}

impl RegexArena {
    /// 空の言語と空の文字列を先に入れた表を作る。
    pub fn new() -> Self {
        let mut arena = Self {
            nodes: Vec::new(),
            interned: HashMap::new(),
            empty_id: RegexId(0),
            epsilon_id: RegexId(0),
            normalize_cache: HashMap::new(),
        };
        arena.empty_id = arena.intern_node(RegexNode::Empty);
        arena.epsilon_id = arena.intern_node(RegexNode::Epsilon);
        arena
    }

    /// 空の言語の番号。
    pub fn empty(&self) -> RegexId {
        self.empty_id
    }

    /// 空の文字列の番号。
    pub fn epsilon(&self) -> RegexId {
        self.epsilon_id
    }

    /// 節を表へ入れる。同じ節が既にあれば既存の番号を返す。
    pub fn intern_node(&mut self, node: RegexNode) -> RegexId {
        if let Some(id) = self.interned.get(&node) {
            return *id;
        }
        let id = RegexId(self.nodes.len());
        self.nodes.push(node.clone());
        self.interned.insert(node, id);
        id
    }

    /// 文字の集まりの節を作る。区間は呼び出し側で正準形にしておく。
    pub fn intern_char_class(&mut self, ranges: Vec<(u32, u32)>) -> RegexId {
        self.intern_node(RegexNode::CharClass(ranges))
    }

    /// 連結の節を作る。
    pub fn intern_concat(&mut self, parts: Vec<RegexId>) -> RegexId {
        self.intern_node(RegexNode::Concat(parts))
    }

    /// 選択の節を作る。
    pub fn intern_alt(&mut self, parts: Vec<RegexId>) -> RegexId {
        self.intern_node(RegexNode::Alt(parts))
    }

    /// 繰り返しの節を作る。
    pub fn intern_repeat(&mut self, body: RegexId, lo: u32, hi: Option<u32>) -> RegexId {
        self.intern_node(RegexNode::Repeat { body, lo, hi })
    }

    /// 空の文字列を受理するか。Lean の `Regex.nullable` と同じ。
    pub fn nullable(&self, id: RegexId) -> bool {
        let Some(node) = self.node(id) else {
            return false;
        };
        match node {
            RegexNode::Empty | RegexNode::CharClass(_) => false,
            RegexNode::Epsilon => true,
            RegexNode::Concat(parts) => parts.iter().all(|part| self.nullable(*part)),
            RegexNode::Alt(parts) => parts.iter().any(|part| self.nullable(*part)),
            RegexNode::Repeat { body, lo, hi } => match hi {
                Some(n) => {
                    if *n < *lo {
                        false
                    } else if *lo == 0 {
                        true
                    } else {
                        self.nullable(*body)
                    }
                }
                None => {
                    if *lo == 0 {
                        true
                    } else {
                        self.nullable(*body)
                    }
                }
            },
        }
    }

    /// 一文字に対する導関数（正規化の前の形）。Lean の `Regex.derivAux` と同じ。
    pub fn deriv_aux(&mut self, c: char, id: RegexId) -> RegexId {
        let Some(node) = self.node(id).cloned() else {
            return self.empty_id;
        };
        match node {
            RegexNode::Empty | RegexNode::Epsilon => self.empty_id,
            RegexNode::CharClass(ranges) => {
                if in_ranges(&ranges, c) {
                    self.epsilon_id
                } else {
                    self.empty_id
                }
            }
            RegexNode::Concat(parts) => {
                let mut candidates: Vec<RegexId> = Vec::new();
                for (index, &part) in parts.iter().enumerate() {
                    let derived = self.deriv_aux(c, part);
                    let mut concat_parts = Vec::with_capacity(parts.len().saturating_sub(index));
                    concat_parts.push(derived);
                    concat_parts.extend(parts.iter().skip(index.saturating_add(1)).copied());
                    candidates.push(self.intern_concat(concat_parts));
                    if !self.nullable(part) {
                        break;
                    }
                }
                self.intern_alt(candidates)
            }
            RegexNode::Alt(parts) => {
                let mut candidates: Vec<RegexId> = Vec::with_capacity(parts.len());
                for part in parts {
                    let derived = self.deriv_aux(c, part);
                    candidates.push(derived);
                }
                self.intern_alt(candidates)
            }
            RegexNode::Repeat { body, lo, hi } => match hi {
                Some(n) => {
                    if n < lo || n == 0 {
                        self.empty_id
                    } else {
                        let Some(next_n) = n.checked_sub(1) else {
                            return self.empty_id;
                        };
                        let next_lo = lo.saturating_sub(1);
                        let derived = self.deriv_aux(c, body);
                        let repeated = self.intern_repeat(body, next_lo, Some(next_n));
                        self.intern_concat(vec![derived, repeated])
                    }
                }
                None => {
                    let next_lo = lo.saturating_sub(1);
                    let derived = self.deriv_aux(c, body);
                    let repeated = self.intern_repeat(body, next_lo, None);
                    self.intern_concat(vec![derived, repeated])
                }
            },
        }
    }

    /// 一文字に対する導関数（正規化した形）。Lean の `Regex.deriv` と同じ。
    pub fn deriv(&mut self, c: char, id: RegexId) -> RegexId {
        let raw = self.deriv_aux(c, id);
        self.normalize(raw)
    }

    /// 節を取り出す。
    pub fn node(&self, id: RegexId) -> Option<&RegexNode> {
        self.nodes.get(id.0)
    }

    /// 表に入っている節の数。
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// 表が空か（空の言語と空の文字列を入れているので常に偽）。
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    fn compare_ids_list(&self, left: &[RegexId], right: &[RegexId]) -> Ordering {
        for (a, b) in left.iter().zip(right.iter()) {
            let ordering = self.compare(*a, *b);
            if ordering != Ordering::Equal {
                return ordering;
            }
        }
        left.len().cmp(&right.len())
    }

    /// 正規表現の正準の順序。Lean の `Regex.compare` と同じ。
    pub fn compare(&self, left: RegexId, right: RegexId) -> Ordering {
        if left == right {
            return Ordering::Equal;
        }
        let (Some(a), Some(b)) = (self.node(left), self.node(right)) else {
            return left.cmp(&right);
        };
        let rank = a.rank().cmp(&b.rank());
        if rank != Ordering::Equal {
            return rank;
        }
        if let (RegexNode::CharClass(x), RegexNode::CharClass(y)) = (a, b) {
            return compare_range_lists(x, y);
        }
        if let (RegexNode::Concat(x), RegexNode::Concat(y)) = (a, b) {
            return self.compare_ids_list(x, y);
        }
        if let (RegexNode::Alt(x), RegexNode::Alt(y)) = (a, b) {
            return self.compare_ids_list(x, y);
        }
        if let (
            RegexNode::Repeat {
                body: xb,
                lo: xl,
                hi: xh,
            },
            RegexNode::Repeat {
                body: yb,
                lo: yl,
                hi: yh,
            },
        ) = (a, b)
        {
            let body = self.compare(*xb, *yb);
            if body != Ordering::Equal {
                return body;
            }
            let lo = xl.cmp(yl);
            if lo != Ordering::Equal {
                return lo;
            }
            return xh.cmp(yh);
        }
        Ordering::Equal
    }

    fn normalize_concat(&mut self, parts: &[RegexId]) -> RegexId {
        let mut flat: Vec<RegexId> = Vec::new();
        for &part in parts {
            let normalized = self.normalize(part);
            if normalized == self.empty_id {
                return self.empty_id;
            }
            match self.node(normalized).cloned() {
                Some(RegexNode::Epsilon) => {}
                Some(RegexNode::Empty) => return self.empty_id,
                Some(RegexNode::Concat(inner)) => {
                    for child in inner {
                        if child == self.empty_id {
                            return self.empty_id;
                        }
                        if child != self.epsilon_id {
                            flat.push(child);
                        }
                    }
                }
                Some(RegexNode::CharClass(_))
                | Some(RegexNode::Alt(_))
                | Some(RegexNode::Repeat { .. }) => flat.push(normalized),
                None => {}
            }
        }
        match flat.as_slice() {
            [] => self.epsilon_id,
            [only] => *only,
            _ => self.intern_concat(flat),
        }
    }

    fn normalize_alt(&mut self, parts: &[RegexId]) -> RegexId {
        let mut flat: Vec<RegexId> = Vec::new();
        for &part in parts {
            let normalized = self.normalize(part);
            if normalized == self.empty_id {
                continue;
            }
            match self.node(normalized).cloned() {
                Some(RegexNode::Epsilon) => flat.push(normalized),
                Some(RegexNode::Empty) => {}
                Some(RegexNode::Alt(inner)) => {
                    for child in inner {
                        if child != self.empty_id {
                            flat.push(child);
                        }
                    }
                }
                Some(RegexNode::CharClass(_))
                | Some(RegexNode::Concat(_))
                | Some(RegexNode::Repeat { .. }) => flat.push(normalized),
                None => {}
            }
        }
        let empty = self.empty_id;
        flat.retain(|id| *id != empty);
        let ordering_arena = &*self;
        flat.sort_by(|a, b| ordering_arena.compare(*a, *b));
        flat.dedup();
        match flat.as_slice() {
            [] => self.empty_id,
            [only] => *only,
            _ => self.intern_alt(flat),
        }
    }

    fn normalize_repeat(&mut self, body: RegexId, lo: u32, hi: Option<u32>) -> RegexId {
        match hi {
            Some(n) => {
                if n < lo {
                    self.empty_id
                } else if n == 0 {
                    self.epsilon_id
                } else if lo == 1 && n == 1 {
                    body
                } else if body == self.empty_id {
                    if lo == 0 {
                        self.epsilon_id
                    } else {
                        self.empty_id
                    }
                } else if body == self.epsilon_id {
                    self.epsilon_id
                } else {
                    self.intern_repeat(body, lo, hi)
                }
            }
            None => {
                if body == self.empty_id {
                    if lo == 0 {
                        self.epsilon_id
                    } else {
                        self.empty_id
                    }
                } else if body == self.epsilon_id {
                    self.epsilon_id
                } else {
                    self.intern_repeat(body, lo, hi)
                }
            }
        }
    }

    /// 正規表現を正規化する。Lean の `Regex.normalize` と同じ結果を返す。
    pub fn normalize(&mut self, id: RegexId) -> RegexId {
        if let Some(&normalized) = self.normalize_cache.get(&id) {
            return normalized;
        }
        let Some(node) = self.node(id).cloned() else {
            return self.empty_id;
        };
        let result = match node {
            RegexNode::Empty => self.empty_id,
            RegexNode::Epsilon => self.epsilon_id,
            RegexNode::CharClass(_) => id,
            RegexNode::Concat(parts) => self.normalize_concat(&parts),
            RegexNode::Alt(parts) => self.normalize_alt(&parts),
            RegexNode::Repeat { body, lo, hi } => {
                let body = self.normalize(body);
                self.normalize_repeat(body, lo, hi)
            }
        };
        self.normalize_cache.insert(id, result);
        result
    }

    /// 構文木に現れる文字の集まりの区間を全て集める。
    pub fn range_list(&self, root: RegexId) -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            match self.node(id) {
                Some(RegexNode::Empty) | Some(RegexNode::Epsilon) | None => {}
                Some(RegexNode::CharClass(ranges)) => {
                    out.extend(ranges.iter().copied());
                }
                Some(RegexNode::Concat(parts)) | Some(RegexNode::Alt(parts)) => {
                    for part in parts.iter().rev() {
                        stack.push(*part);
                    }
                }
                Some(RegexNode::Repeat { body, .. }) => stack.push(*body),
            }
        }
        out
    }

    /// 共有した節を数えず、木を展開したときの節の数。上限を超えたら `None` を返す。
    /// 上限に達した時点で、子を積む前に止まる。
    pub fn expanded_nodes(&self, root: RegexId, limit: u64) -> Option<u64> {
        let mut stack = vec![root];
        let mut count: u64 = 0;
        while let Some(id) = stack.pop() {
            if count >= limit {
                return None;
            }
            let node = self.node(id);
            let node = node?;
            count = count.checked_add(1)?;
            let children: Vec<RegexId> = match node {
                RegexNode::Empty | RegexNode::Epsilon | RegexNode::CharClass(_) => Vec::new(),
                RegexNode::Concat(parts) | RegexNode::Alt(parts) => parts.clone(),
                RegexNode::Repeat { body, .. } => vec![*body],
            };
            if !children.is_empty() {
                if count >= limit {
                    return None;
                }
                for child in children.iter().rev() {
                    stack.push(*child);
                }
            }
        }
        Some(count)
    }

    /// 正負の列の木を展開したときの節の数の和。上限を超えたら `None` を返す。
    pub fn state_expanded_nodes(
        &self,
        pos: &[RegexId],
        neg: &[RegexId],
        limit: u64,
    ) -> Option<u64> {
        let mut remaining = limit;
        let mut total: u64 = 0;
        for id in pos.iter().chain(neg.iter()) {
            if remaining == 0 {
                return None;
            }
            let cost = self.expanded_nodes(*id, remaining)?;
            total = total.checked_add(cost)?;
            remaining = remaining.checked_sub(cost)?;
        }
        Some(total)
    }
}

impl Default for RegexArena {
    fn default() -> Self {
        Self::new()
    }
}
