//! 実行時の一致のための内部表現。連結は後ろの部分を共有する組で持ち、状態は選択の子の番号の集まりとする。

use std::collections::HashMap;
use std::rc::Rc;

use super::syntax::{
    RegexArena, RegexId, RegexNode, TABLE_LIMIT, in_ranges_nat, normalize_ranges,
    partition_from_ranges,
};

/// 実行時の構文木の節の番号。
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct RuntimeId(pub usize);

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum RuntimeNode {
    Empty,
    Epsilon,
    CharClass(Vec<(u32, u32)>),
    Alt(Vec<RuntimeId>),
    Seq(RuntimeId, RuntimeId),
    Repeat {
        body: RuntimeId,
        lo: u32,
        hi: Option<u32>,
    },
}

/// 実行時の構文木の節の表。
pub struct RuntimeArena {
    nodes: Vec<RuntimeNode>,
    interned: HashMap<RuntimeNode, RuntimeId>,
    empty_id: RuntimeId,
    epsilon_id: RuntimeId,
    concat_cache: HashMap<(RuntimeId, RuntimeId), RuntimeId>,
    nullable_cache: HashMap<RuntimeId, bool>,
    examined_nodes: u64,
}

impl RuntimeArena {
    /// 空の表を作る。空の言語と空列の節を最初に置く。
    pub fn new() -> Self {
        let mut arena = Self {
            nodes: Vec::new(),
            interned: HashMap::new(),
            empty_id: RuntimeId(0),
            epsilon_id: RuntimeId(0),
            concat_cache: HashMap::new(),
            nullable_cache: HashMap::new(),
            examined_nodes: 0,
        };
        let empty = arena.intern_node(RuntimeNode::Empty);
        let epsilon = arena.intern_node(RuntimeNode::Epsilon);
        arena.empty_id = empty;
        arena.epsilon_id = epsilon;
        arena
    }

    /// 空の言語の番号。
    pub fn empty(&self) -> RuntimeId {
        self.empty_id
    }

    /// 空列の番号。
    pub fn epsilon(&self) -> RuntimeId {
        self.epsilon_id
    }

    /// 節の数。
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// 空列の判定で実際に調べた節の数。
    pub fn examined_nodes(&self) -> u64 {
        self.examined_nodes
    }

    /// 節が一つも無いか。
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    fn node(&self, id: RuntimeId) -> Option<&RuntimeNode> {
        self.nodes.get(id.0)
    }

    fn intern_node(&mut self, node: RuntimeNode) -> RuntimeId {
        if let Some(&found) = self.interned.get(&node) {
            return found;
        }
        let id = RuntimeId(self.nodes.len());
        self.nodes.push(node.clone());
        self.interned.insert(node, id);
        id
    }

    fn intern_seq_raw(&mut self, head: RuntimeId, tail: RuntimeId) -> RuntimeId {
        self.intern_node(RuntimeNode::Seq(head, tail))
    }

    fn intern_char_class(&mut self, ranges: &[(u32, u32)]) -> RuntimeId {
        let normalized = normalize_ranges(ranges);
        if normalized.is_empty() {
            return self.empty_id;
        }
        self.intern_node(RuntimeNode::CharClass(normalized))
    }

    fn intern_alt(&mut self, children: Vec<RuntimeId>) -> RuntimeId {
        let mut flat: Vec<RuntimeId> = Vec::new();
        let mut pending = children;
        while let Some(child) = pending.pop() {
            if child == self.empty_id {
                continue;
            }
            match self.node(child).cloned() {
                Some(RuntimeNode::Alt(inner)) => pending.extend(inner),
                Some(_) => flat.push(child),
                None => {}
            }
        }
        flat.sort();
        flat.dedup();
        match flat.as_slice() {
            [] => self.empty_id,
            [only] => *only,
            _ => self.intern_node(RuntimeNode::Alt(flat)),
        }
    }

    fn normalized_repeat(&mut self, body: RuntimeId, lo: u32, hi: Option<u32>) -> RuntimeId {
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
                    self.intern_node(RuntimeNode::Repeat {
                        body,
                        lo,
                        hi: Some(n),
                    })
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
                    self.intern_node(RuntimeNode::Repeat { body, lo, hi: None })
                }
            }
        }
    }

    /// 後ろの部分を共有して、先頭と残りを連結する。正規化した連結の形にする。
    fn concat_cons(&mut self, head: RuntimeId, tail: RuntimeId) -> RuntimeId {
        if head == self.empty_id || tail == self.empty_id {
            return self.empty_id;
        }
        if head == self.epsilon_id {
            return tail;
        }
        if tail == self.epsilon_id {
            return head;
        }
        if let Some(&found) = self.concat_cache.get(&(head, tail)) {
            return found;
        }
        let mut prefixes: Vec<RuntimeId> = Vec::new();
        let mut current = head;
        loop {
            match self.node(current).cloned() {
                Some(RuntimeNode::Seq(first, rest)) => {
                    prefixes.push(first);
                    current = rest;
                }
                Some(RuntimeNode::Empty) => {
                    self.concat_cache.insert((head, tail), self.empty_id);
                    return self.empty_id;
                }
                Some(_) | None => break,
            }
        }
        if current == self.empty_id {
            self.concat_cache.insert((head, tail), self.empty_id);
            return self.empty_id;
        }
        let mut result = if current == self.epsilon_id {
            tail
        } else {
            self.intern_seq_raw(current, tail)
        };
        for &prefix in prefixes.iter().rev() {
            if prefix == self.empty_id {
                self.concat_cache.insert((head, tail), self.empty_id);
                return self.empty_id;
            }
            if prefix == self.epsilon_id {
                continue;
            }
            result = self.intern_seq_raw(prefix, result);
        }
        self.concat_cache.insert((head, tail), result);
        result
    }

    /// 根の節に現れる文字の集まりを、区間の境界を保ったまま集める。
    fn collect_ranges(&self, roots: &[RuntimeId]) -> Vec<(u32, u32)> {
        let mut ranges: Vec<(u32, u32)> = Vec::new();
        let mut stack: Vec<RuntimeId> = roots.to_vec();
        while let Some(id) = stack.pop() {
            match self.node(id) {
                Some(RuntimeNode::Empty) | Some(RuntimeNode::Epsilon) | None => {}
                Some(RuntimeNode::CharClass(found)) => {
                    ranges.extend(found.iter().copied());
                }
                Some(RuntimeNode::Alt(children)) => {
                    stack.extend(children.iter().copied());
                }
                Some(RuntimeNode::Seq(head, tail)) => {
                    stack.push(*tail);
                    stack.push(*head);
                }
                Some(RuntimeNode::Repeat { body, .. }) => stack.push(*body),
            }
        }
        ranges.sort_unstable();
        ranges.dedup();
        ranges
    }

    /// 空列に一致するか。Lean の `Regex.nullable` と同じ規則である。
    pub fn nullable(&mut self, id: RuntimeId) -> bool {
        if let Some(&found) = self.nullable_cache.get(&id) {
            return found;
        }
        let mut stack: Vec<(RuntimeId, bool)> = vec![(id, false)];
        while let Some((current, expanded)) = stack.pop() {
            if self.nullable_cache.contains_key(&current) {
                continue;
            }
            if expanded {
                let Some(node) = self.node(current).cloned() else {
                    self.nullable_cache.insert(current, false);
                    continue;
                };
                let value = match node {
                    RuntimeNode::Empty => false,
                    RuntimeNode::Epsilon => true,
                    RuntimeNode::CharClass(_) => false,
                    RuntimeNode::Alt(children) => children
                        .iter()
                        .any(|child| matches!(self.nullable_cache.get(child), Some(true))),
                    RuntimeNode::Seq(head, tail) => {
                        matches!(self.nullable_cache.get(&head), Some(true))
                            && matches!(self.nullable_cache.get(&tail), Some(true))
                    }
                    RuntimeNode::Repeat { body, lo, hi } => match hi {
                        Some(n) => {
                            if n < lo {
                                false
                            } else if lo == 0 {
                                true
                            } else {
                                matches!(self.nullable_cache.get(&body), Some(true))
                            }
                        }
                        None => {
                            if lo == 0 {
                                true
                            } else {
                                matches!(self.nullable_cache.get(&body), Some(true))
                            }
                        }
                    },
                };
                self.nullable_cache.insert(current, value);
            } else {
                self.examined_nodes = self.examined_nodes.saturating_add(1);
                stack.push((current, true));
                match self.node(current).cloned() {
                    Some(RuntimeNode::Alt(children)) => {
                        for child in children {
                            if !self.nullable_cache.contains_key(&child) {
                                stack.push((child, false));
                            }
                        }
                    }
                    Some(RuntimeNode::Seq(head, tail)) => {
                        if !self.nullable_cache.contains_key(&tail) {
                            stack.push((tail, false));
                        }
                        if !self.nullable_cache.contains_key(&head) {
                            stack.push((head, false));
                        }
                    }
                    Some(RuntimeNode::Repeat { body, .. }) => {
                        if !self.nullable_cache.contains_key(&body) {
                            stack.push((body, false));
                        }
                    }
                    Some(RuntimeNode::Empty)
                    | Some(RuntimeNode::Epsilon)
                    | Some(RuntimeNode::CharClass(_))
                    | None => {}
                }
            }
        }
        self.nullable_cache.get(&id).copied().unwrap_or(false)
    }

    /// 状態の選択の列のどれかが空列に一致するか。
    pub fn nullable_state(&mut self, state: &[RuntimeId]) -> bool {
        for &id in state {
            if self.nullable(id) {
                return true;
            }
        }
        false
    }
}

impl Default for RuntimeArena {
    fn default() -> Self {
        Self::new()
    }
}

fn compile_node(
    ast: &RegexArena,
    runtime: &mut RuntimeArena,
    id: RegexId,
    memo: &mut HashMap<RegexId, RuntimeId>,
) -> RuntimeId {
    if let Some(&found) = memo.get(&id) {
        return found;
    }
    let Some(node) = ast.node(id).cloned() else {
        return runtime.empty();
    };
    let compiled = match node {
        RegexNode::Empty => runtime.empty(),
        RegexNode::Epsilon => runtime.epsilon(),
        RegexNode::CharClass(ranges) => runtime.intern_char_class(&ranges),
        RegexNode::Concat(parts) => {
            let mut children: Vec<RuntimeId> = Vec::new();
            for part in parts {
                children.push(compile_node(ast, runtime, part, memo));
            }
            let mut tail: Option<RuntimeId> = None;
            for &child in children.iter().rev() {
                tail = Some(match tail {
                    None => child,
                    Some(rest) => runtime.intern_seq_raw(child, rest),
                });
            }
            match tail {
                Some(result) => result,
                None => runtime.epsilon(),
            }
        }
        RegexNode::Alt(parts) => {
            let mut children: Vec<RuntimeId> = Vec::new();
            for part in parts {
                children.push(compile_node(ast, runtime, part, memo));
            }
            runtime.intern_alt(children)
        }
        RegexNode::Repeat { body, lo, hi } => {
            let compiled_body = compile_node(ast, runtime, body, memo);
            runtime.normalized_repeat(compiled_body, lo, hi)
        }
    };
    memo.insert(id, compiled);
    compiled
}

fn state_from_term(runtime: &RuntimeArena, id: RuntimeId) -> Vec<RuntimeId> {
    if id == runtime.empty() {
        return Vec::new();
    }
    match runtime.node(id) {
        Some(RuntimeNode::Alt(children)) => children.clone(),
        Some(_) => vec![id],
        None => Vec::new(),
    }
}

fn state_from_terms(runtime: &RuntimeArena, terms: Vec<RuntimeId>) -> Vec<RuntimeId> {
    let mut flat: Vec<RuntimeId> = Vec::new();
    let mut pending = terms;
    while let Some(term) = pending.pop() {
        if term == runtime.empty() {
            continue;
        }
        match runtime.node(term) {
            Some(RuntimeNode::Alt(children)) => pending.extend(children.iter().copied()),
            Some(_) => flat.push(term),
            None => {}
        }
    }
    flat.sort();
    flat.dedup();
    flat
}

fn push_terms_from_id(runtime: &RuntimeArena, id: RuntimeId, terms: &mut Vec<RuntimeId>) {
    if id == runtime.empty() {
        return;
    }
    match runtime.node(id) {
        Some(RuntimeNode::Alt(children)) => terms.extend(children.iter().copied()),
        Some(_) => terms.push(id),
        None => {}
    }
}

#[derive(Debug)]
struct CachedDerivative {
    terms: Vec<RuntimeId>,
    follow: Vec<RuntimeId>,
}

impl CachedDerivative {
    fn empty() -> Self {
        Self {
            terms: Vec::new(),
            follow: Vec::new(),
        }
    }
}

/// 一回の評価の中だけで使う表。文字の類の分割は最初に一度だけ作り、節の番号と類の番号で並びの表から引く。
pub struct RuntimeTable {
    limit: usize,
    entries: usize,
    allocated: usize,
    intervals: Vec<(u32, u32)>,
    classes: usize,
    max_rows: usize,
    rows: Vec<Option<Vec<Option<Rc<CachedDerivative>>>>>,
    marks: Vec<u32>,
    stamp: u32,
    examined_nodes: u64,
}

impl RuntimeTable {
    /// 根の節に現れる文字の集まりから類の分割を一度だけ作り、上限を付けた表を作る。
    pub fn for_roots(runtime: &RuntimeArena, roots: &[RuntimeId], limit: usize) -> Self {
        let ranges = runtime.collect_ranges(roots);
        let intervals = partition_from_ranges(&ranges);
        let classes = intervals.len();
        let max_rows = limit.checked_div(classes).unwrap_or_default();
        Self {
            limit,
            entries: 0,
            allocated: 0,
            intervals,
            classes,
            max_rows,
            rows: Vec::new(),
            marks: Vec::new(),
            stamp: 0,
            examined_nodes: 0,
        }
    }

    /// 要素の上限を付けた表を作る。
    pub fn with_limit(runtime: &RuntimeArena, roots: &[RuntimeId], limit: usize) -> Self {
        Self::for_roots(runtime, roots, limit)
    }

    /// 既定の上限の表を作る。
    pub fn new(runtime: &RuntimeArena, roots: &[RuntimeId]) -> Self {
        Self::for_roots(runtime, roots, TABLE_LIMIT)
    }

    /// 覚えた要素の数。
    pub fn entries(&self) -> usize {
        self.entries
    }

    /// 要素の上限。
    pub fn limit(&self) -> usize {
        self.limit
    }

    /// 導関数の計算で実際に調べた節の数。
    pub fn examined_nodes(&self) -> u64 {
        self.examined_nodes
    }

    /// 文字の類の数。
    pub fn classes(&self) -> usize {
        self.classes
    }

    /// 文字の類の区間。
    pub fn intervals(&self) -> &[(u32, u32)] {
        &self.intervals
    }

    /// 文字が属する類の番号を返す。
    pub fn class_index(&self, c: char) -> usize {
        let scalar = u32::from(c);
        let index = self.intervals.partition_point(|&(_, high)| high < scalar);
        if index < self.intervals.len() {
            index
        } else {
            self.intervals.len().saturating_sub(1)
        }
    }

    fn get_cached(&self, id: RuntimeId, class_index: usize) -> Option<Rc<CachedDerivative>> {
        let row = self.rows.get(id.0)?.as_ref()?;
        row.get(class_index)?.as_ref().map(Rc::clone)
    }

    fn store_cached(&mut self, id: RuntimeId, class_index: usize, value: Rc<CachedDerivative>) {
        if id.0 >= self.max_rows {
            return;
        }
        let row_length = id.0.saturating_add(1);
        if self.rows.len() < row_length {
            self.rows.resize_with(row_length, || None);
        }
        let Some(row_slot) = self.rows.get_mut(id.0) else {
            return;
        };
        if row_slot.is_none() {
            let Some(next_allocated) = self.allocated.checked_add(self.classes) else {
                return;
            };
            if next_allocated > self.limit {
                return;
            }
            *row_slot = Some(vec![None; self.classes]);
            self.allocated = next_allocated;
        }
        if let Some(row) = row_slot.as_mut()
            && let Some(slot) = row.get_mut(class_index)
            && slot.is_none()
        {
            *slot = Some(value);
            self.entries = self.entries.saturating_add(1);
        }
    }

    fn derivative_result(
        &mut self,
        runtime: &mut RuntimeArena,
        id: RuntimeId,
        class_index: usize,
        c: char,
    ) -> Rc<CachedDerivative> {
        if let Some(cached) = self.get_cached(id, class_index) {
            return cached;
        }
        let computed = Rc::new(self.compute_derivative(runtime, id, class_index, c));
        self.store_cached(id, class_index, Rc::clone(&computed));
        computed
    }

    fn compute_derivative(
        &mut self,
        runtime: &mut RuntimeArena,
        id: RuntimeId,
        class_index: usize,
        c: char,
    ) -> CachedDerivative {
        let Some(node) = runtime.node(id).cloned() else {
            return CachedDerivative::empty();
        };
        match node {
            RuntimeNode::Empty | RuntimeNode::Epsilon => CachedDerivative::empty(),
            RuntimeNode::CharClass(ranges) => {
                if in_ranges_nat(&ranges, u32::from(c)) {
                    CachedDerivative {
                        terms: vec![runtime.epsilon()],
                        follow: Vec::new(),
                    }
                } else {
                    CachedDerivative::empty()
                }
            }
            RuntimeNode::Alt(children) => CachedDerivative {
                terms: Vec::new(),
                follow: children,
            },
            RuntimeNode::Seq(head, tail) => {
                let head_state = self.state_derivative(runtime, &[head], class_index);
                let mut terms: Vec<RuntimeId> = Vec::new();
                for alternative in head_state {
                    let candidate = runtime.concat_cons(alternative, tail);
                    push_terms_from_id(runtime, candidate, &mut terms);
                }
                let follow = if runtime.nullable(head) {
                    vec![tail]
                } else {
                    Vec::new()
                };
                CachedDerivative { terms, follow }
            }
            RuntimeNode::Repeat { body, lo, hi } => {
                if let Some(n) = hi
                    && (n < lo || n == 0)
                {
                    return CachedDerivative::empty();
                }
                let body_state = self.state_derivative(runtime, &[body], class_index);
                if body_state.is_empty() {
                    return CachedDerivative::empty();
                }
                let (next_lo, next_hi) = match hi {
                    Some(n) => {
                        let Some(next_n) = n.checked_sub(1) else {
                            return CachedDerivative::empty();
                        };
                        let next_lo = if lo == 0 { 0 } else { lo.saturating_sub(1) };
                        (next_lo, Some(next_n))
                    }
                    None => {
                        let next_lo = if lo == 0 { 0 } else { lo.saturating_sub(1) };
                        (next_lo, None)
                    }
                };
                let next = runtime.normalized_repeat(body, next_lo, next_hi);
                let head_term = match body_state.as_slice() {
                    [only] => *only,
                    _ => runtime.intern_alt(body_state),
                };
                let candidate = runtime.concat_cons(head_term, next);
                let mut terms: Vec<RuntimeId> = Vec::new();
                push_terms_from_id(runtime, candidate, &mut terms);
                CachedDerivative {
                    terms,
                    follow: Vec::new(),
                }
            }
        }
    }

    /// 状態の導関数を、調べる番号の作業の列と訪れた印で作る。
    pub fn state_derivative(
        &mut self,
        runtime: &mut RuntimeArena,
        state: &[RuntimeId],
        class_index: usize,
    ) -> Vec<RuntimeId> {
        if state.is_empty() {
            return Vec::new();
        }
        let Some(&(low, _high)) = self.intervals.get(class_index) else {
            return Vec::new();
        };
        let Some(c) = char::from_u32(low) else {
            return Vec::new();
        };
        let stamp = match self.stamp.checked_add(1) {
            Some(next) => next,
            None => {
                self.marks.fill(0);
                1
            }
        };
        self.stamp = stamp;
        let mut worklist: Vec<RuntimeId> = state.to_vec();
        let mut emitted: Vec<RuntimeId> = Vec::new();
        while let Some(node_id) = worklist.pop() {
            if self.marks.len() < runtime.len() {
                self.marks.resize(runtime.len(), 0);
            }
            let Some(mark) = self.marks.get_mut(node_id.0) else {
                continue;
            };
            if *mark == stamp {
                continue;
            }
            *mark = stamp;
            self.examined_nodes = self.examined_nodes.saturating_add(1);
            let cached = self.derivative_result(runtime, node_id, class_index, c);
            emitted.extend(cached.terms.iter().copied());
            for &follow in cached.follow.iter() {
                worklist.push(follow);
            }
        }
        state_from_terms(runtime, emitted)
    }
}

impl Default for RuntimeTable {
    fn default() -> Self {
        Self::new(&RuntimeArena::new(), &[])
    }
}

fn collect_seq_terms(runtime: &RuntimeArena, id: RuntimeId, out: &mut Vec<RuntimeId>) {
    let mut current = id;
    loop {
        if current == runtime.epsilon() {
            return;
        }
        if current == runtime.empty() {
            out.clear();
            out.push(runtime.empty());
            return;
        }
        match runtime.node(current) {
            Some(RuntimeNode::Seq(head, rest)) => {
                out.push(*head);
                current = *rest;
            }
            Some(_) => {
                out.push(current);
                return;
            }
            None => return,
        }
    }
}

fn flatten_term(ast: &mut RegexArena, runtime: &RuntimeArena, id: RuntimeId) -> RegexId {
    let Some(node) = runtime.node(id).cloned() else {
        return ast.empty();
    };
    match node {
        RuntimeNode::Empty => ast.empty(),
        RuntimeNode::Epsilon => ast.epsilon(),
        RuntimeNode::CharClass(ranges) => ast.intern_char_class(ranges),
        RuntimeNode::Alt(children) => {
            let mut parts: Vec<RegexId> = Vec::new();
            for child in children {
                parts.push(flatten_term(ast, runtime, child));
            }
            let alt = match parts.as_slice() {
                [] => ast.empty(),
                [only] => *only,
                _ => ast.intern_alt(parts),
            };
            ast.normalize(alt)
        }
        RuntimeNode::Seq(_, _) => {
            let mut terms: Vec<RuntimeId> = Vec::new();
            collect_seq_terms(runtime, id, &mut terms);
            let mut parts: Vec<RegexId> = Vec::new();
            for term in terms {
                parts.push(flatten_term(ast, runtime, term));
            }
            let concat = match parts.as_slice() {
                [] => ast.epsilon(),
                [only] => *only,
                _ => ast.intern_concat(parts),
            };
            ast.normalize(concat)
        }
        RuntimeNode::Repeat { body, lo, hi } => {
            let flattened_body = flatten_term(ast, runtime, body);
            let repeat = ast.intern_repeat(flattened_body, lo, hi);
            ast.normalize(repeat)
        }
    }
}

/// 実行時の状態を、Lean と同じ正規形の構文木に戻す。
pub fn flatten_state_to_ast(
    ast: &mut RegexArena,
    runtime: &RuntimeArena,
    state: &[RuntimeId],
) -> RegexId {
    if state.is_empty() {
        return ast.empty();
    }
    let mut parts: Vec<RegexId> = Vec::new();
    for &id in state {
        parts.push(flatten_term(ast, runtime, id));
    }
    let base = match parts.as_slice() {
        [] => ast.empty(),
        [only] => *only,
        _ => ast.intern_alt(parts),
    };
    ast.normalize(base)
}

/// 正規表現を実行時の内部表現に写し、最初の状態を返す。
pub fn initial_state_for(
    arena: &mut RegexArena,
    id: RegexId,
    runtime: &mut RuntimeArena,
) -> Vec<RuntimeId> {
    let normalized = arena.normalize(id);
    let mut memo = HashMap::new();
    let compiled = compile_node(arena, runtime, normalized, &mut memo);
    state_from_term(runtime, compiled)
}

/// 実行時の内部表現を使う文字列の一致。Lean の `Regex.matchesString` と同じ結果を返す。
pub fn matches_string(arena: &mut RegexArena, id: RegexId, text: &str) -> bool {
    let mut runtime = RuntimeArena::new();
    let normalized = arena.normalize(id);
    let mut memo = HashMap::new();
    let root = compile_node(arena, &mut runtime, normalized, &mut memo);
    let mut state = state_from_term(&runtime, root);
    if state.is_empty() {
        return false;
    }
    let mut table = RuntimeTable::new(&runtime, &[root]);
    for c in text.chars() {
        let class_index = table.class_index(c);
        state = table.state_derivative(&mut runtime, &state, class_index);
        if state.is_empty() {
            return false;
        }
    }
    runtime.nullable_state(&state)
}

/// 一回の一致で実際に調べた仕事。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MatchWork {
    pub matched: bool,
    /// 導関数と空列の判定で実際に調べた節の数。
    pub nodes: u64,
}

/// 一致の結果と、評価器が実際に調べた仕事を返す。
pub fn matches_string_work(arena: &mut RegexArena, id: RegexId, text: &str) -> MatchWork {
    let mut runtime = RuntimeArena::new();
    let normalized = arena.normalize(id);
    let mut memo = HashMap::new();
    let root = compile_node(arena, &mut runtime, normalized, &mut memo);
    let mut state = state_from_term(&runtime, root);
    if state.is_empty() {
        return MatchWork {
            matched: false,
            nodes: runtime.examined_nodes(),
        };
    }
    let mut table = RuntimeTable::new(&runtime, &[root]);
    for c in text.chars() {
        let class_index = table.class_index(c);
        state = table.state_derivative(&mut runtime, &state, class_index);
        if state.is_empty() {
            break;
        }
    }
    let matched = !state.is_empty() && runtime.nullable_state(&state);
    let nodes = table
        .examined_nodes()
        .saturating_add(runtime.examined_nodes());
    MatchWork { matched, nodes }
}

/// 実行時の内部表現を使う文字の列の一致。Lean の `Regex.matches` と同じ結果を返す。
pub fn matches_chars(arena: &mut RegexArena, id: RegexId, chars: &[char]) -> bool {
    let mut runtime = RuntimeArena::new();
    let normalized = arena.normalize(id);
    let mut memo = HashMap::new();
    let root = compile_node(arena, &mut runtime, normalized, &mut memo);
    let mut state = state_from_term(&runtime, root);
    if state.is_empty() {
        return false;
    }
    let mut table = RuntimeTable::new(&runtime, &[root]);
    for &c in chars {
        let class_index = table.class_index(c);
        state = table.state_derivative(&mut runtime, &state, class_index);
        if state.is_empty() {
            return false;
        }
    }
    runtime.nullable_state(&state)
}

/// 証人の計算の中で、一つの実行時の表を使い回すための文脈。
pub struct RuntimeEvaluator {
    runtime: RuntimeArena,
    table: RuntimeTable,
    compiled: HashMap<RegexId, RuntimeId>,
}

impl RuntimeEvaluator {
    /// 初めの正規表現の根から表を作る。
    pub fn for_ast_roots(arena: &mut RegexArena, roots: &[RegexId], limit: usize) -> Self {
        let mut runtime = RuntimeArena::new();
        let mut compiled: HashMap<RegexId, RuntimeId> = HashMap::new();
        let mut compiled_roots: Vec<RuntimeId> = Vec::new();
        for &root in roots {
            let normalized = arena.normalize(root);
            let runtime_id = match compiled.get(&normalized) {
                Some(&found) => found,
                None => {
                    let mut memo = HashMap::new();
                    let id = compile_node(arena, &mut runtime, normalized, &mut memo);
                    compiled.insert(normalized, id);
                    id
                }
            };
            compiled_roots.push(runtime_id);
        }
        let table = RuntimeTable::for_roots(&runtime, &compiled_roots, limit);
        Self {
            runtime,
            table,
            compiled,
        }
    }

    fn compile_ast(&mut self, arena: &mut RegexArena, id: RegexId) -> RuntimeId {
        let normalized = arena.normalize(id);
        if let Some(&found) = self.compiled.get(&normalized) {
            return found;
        }
        let mut memo = HashMap::new();
        let runtime_id = compile_node(arena, &mut self.runtime, normalized, &mut memo);
        self.compiled.insert(normalized, runtime_id);
        runtime_id
    }

    /// 文字が属する類の番号を返す。
    pub fn class_index(&self, c: char) -> usize {
        self.table.class_index(c)
    }

    /// 構文木の節の番号の導関数を、この表を使って求める。
    pub fn derivative_of_ast_id(
        &mut self,
        arena: &mut RegexArena,
        id: RegexId,
        class_index: usize,
    ) -> RegexId {
        let runtime_id = self.compile_ast(arena, id);
        let initial = state_from_term(&self.runtime, runtime_id);
        let derived = self
            .table
            .state_derivative(&mut self.runtime, &initial, class_index);
        flatten_state_to_ast(arena, &self.runtime, &derived)
    }

    /// 構文木の節の番号が空列に一致するかを、この表の実行時の表現で調べる。
    pub fn nullable_of_ast_id(&mut self, arena: &mut RegexArena, id: RegexId) -> bool {
        let runtime_id = self.compile_ast(arena, id);
        let state = state_from_term(&self.runtime, runtime_id);
        self.runtime.nullable_state(&state)
    }

    /// 覚えた要素の数。
    pub fn entries(&self) -> usize {
        self.table.entries()
    }

    /// 要素の上限。
    pub fn limit(&self) -> usize {
        self.table.limit()
    }
}
