//! 実行時の一致のための内部表現。連結は後ろの部分を共有する組で持ち、状態は選択の子の番号の集まりとする。

use std::collections::HashMap;
use std::rc::Rc;

use super::syntax::{
    RegexArena, RegexId, RegexNode, TABLE_LIMIT, canonical_ranges, in_ranges_nat,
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
    ranges_cache: HashMap<RuntimeId, Vec<(u32, u32)>>,
    nullable_cache: HashMap<RuntimeId, bool>,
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
            ranges_cache: HashMap::new(),
            nullable_cache: HashMap::new(),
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
        let canonical = canonical_ranges(ranges);
        if canonical.is_empty() {
            return self.empty_id;
        }
        self.intern_node(RuntimeNode::CharClass(canonical))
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
        let result = match self.node(head).cloned() {
            Some(RuntimeNode::Seq(first, rest)) => {
                let inner = self.concat_cons(rest, tail);
                if inner == self.empty_id {
                    self.empty_id
                } else if inner == self.epsilon_id {
                    first
                } else {
                    self.intern_seq_raw(first, inner)
                }
            }
            Some(RuntimeNode::Empty) => self.empty_id,
            Some(RuntimeNode::Epsilon) => tail,
            Some(_) => self.intern_seq_raw(head, tail),
            None => self.empty_id,
        };
        self.concat_cache.insert((head, tail), result);
        result
    }

    /// 節に現れる文字の集まりを正準形にして返す。
    fn ranges_of(&mut self, id: RuntimeId) -> Vec<(u32, u32)> {
        if let Some(found) = self.ranges_cache.get(&id) {
            return found.clone();
        }
        let Some(node) = self.node(id).cloned() else {
            return Vec::new();
        };
        let ranges = match node {
            RuntimeNode::Empty | RuntimeNode::Epsilon => Vec::new(),
            RuntimeNode::CharClass(ranges) => ranges,
            RuntimeNode::Alt(children) => {
                let mut all: Vec<(u32, u32)> = Vec::new();
                for child in children {
                    all.extend(self.ranges_of(child));
                }
                all.sort_unstable();
                all.dedup();
                all
            }
            RuntimeNode::Seq(head, tail) => {
                let mut all = self.ranges_of(head);
                all.extend(self.ranges_of(tail));
                all.sort_unstable();
                all.dedup();
                all
            }
            RuntimeNode::Repeat { body, .. } => self.ranges_of(body),
        };
        self.ranges_cache.insert(id, ranges.clone());
        ranges
    }

    /// 空列に一致するか。Lean の `Regex.nullable` と同じ規則である。
    pub fn nullable(&mut self, id: RuntimeId) -> bool {
        if let Some(&found) = self.nullable_cache.get(&id) {
            return found;
        }
        let Some(node) = self.node(id).cloned() else {
            return false;
        };
        let value = match node {
            RuntimeNode::Empty => false,
            RuntimeNode::Epsilon => true,
            RuntimeNode::CharClass(_) => false,
            RuntimeNode::Alt(children) => {
                let mut any = false;
                for child in children {
                    if self.nullable(child) {
                        any = true;
                        break;
                    }
                }
                any
            }
            RuntimeNode::Seq(head, tail) => self.nullable(head) && self.nullable(tail),
            RuntimeNode::Repeat { body, lo, hi } => match hi {
                Some(n) => {
                    if n < lo {
                        false
                    } else if lo == 0 {
                        true
                    } else {
                        self.nullable(body)
                    }
                }
                None => {
                    if lo == 0 {
                        true
                    } else {
                        self.nullable(body)
                    }
                }
            },
        };
        self.nullable_cache.insert(id, value);
        value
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

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct DerivativeKey {
    id: RuntimeId,
    low: u32,
    high: u32,
}

/// 一回の評価の中だけで使う表。節の番号と文字の区間から導関数の結果の集まりを引く。
pub struct RuntimeTable {
    limit: usize,
    entries: usize,
    derivatives: HashMap<DerivativeKey, Rc<Vec<RuntimeId>>>,
    partitions: HashMap<RuntimeId, Rc<Vec<(u32, u32)>>>,
    marks: Vec<u32>,
    stamp: u32,
}

impl RuntimeTable {
    /// 要素の上限を付けた表を作る。
    pub fn with_limit(limit: usize) -> Self {
        Self {
            limit,
            entries: 0,
            derivatives: HashMap::new(),
            partitions: HashMap::new(),
            marks: Vec::new(),
            stamp: 0,
        }
    }

    /// 既定の上限の表を作る。
    pub fn new() -> Self {
        Self::with_limit(TABLE_LIMIT)
    }

    /// 覚えた要素の数。
    pub fn entries(&self) -> usize {
        self.entries
    }

    /// 要素の上限。
    pub fn limit(&self) -> usize {
        self.limit
    }

    fn partition(&mut self, runtime: &mut RuntimeArena, id: RuntimeId) -> Rc<Vec<(u32, u32)>> {
        if let Some(found) = self.partitions.get(&id) {
            return Rc::clone(found);
        }
        let ranges = runtime.ranges_of(id);
        let partition = Rc::new(partition_from_ranges(&ranges));
        if self.entries < self.limit {
            self.partitions.insert(id, Rc::clone(&partition));
            self.entries = self.entries.saturating_add(1);
        }
        partition
    }

    fn derivative_node(
        &mut self,
        runtime: &mut RuntimeArena,
        c: char,
        id: RuntimeId,
    ) -> Rc<Vec<RuntimeId>> {
        let partition = self.partition(runtime, id);
        let scalar = u32::from(c);
        let found_interval = partition
            .iter()
            .copied()
            .find(|&(low, high)| low <= scalar && scalar <= high);
        let Some((low, high)) = found_interval else {
            return Rc::new(Vec::new());
        };
        let key = DerivativeKey { id, low, high };
        if let Some(cached) = self.derivatives.get(&key) {
            return Rc::clone(cached);
        }
        let Some(representative) = char::from_u32(low) else {
            return Rc::new(Vec::new());
        };
        let result = self.compute_derivative(runtime, representative, id);
        let shared = Rc::new(result);
        if self.entries < self.limit {
            self.derivatives.insert(key, Rc::clone(&shared));
            self.entries = self.entries.saturating_add(1);
        }
        shared
    }

    fn compute_derivative(
        &mut self,
        runtime: &mut RuntimeArena,
        c: char,
        id: RuntimeId,
    ) -> Vec<RuntimeId> {
        let Some(node) = runtime.node(id).cloned() else {
            return Vec::new();
        };
        match node {
            RuntimeNode::Empty | RuntimeNode::Epsilon => Vec::new(),
            RuntimeNode::CharClass(ranges) => {
                if in_ranges_nat(&ranges, u32::from(c)) {
                    vec![runtime.epsilon()]
                } else {
                    Vec::new()
                }
            }
            RuntimeNode::Alt(children) => {
                let mut raw: Vec<RuntimeId> = Vec::new();
                for child in children {
                    let derived = self.derivative_node(runtime, c, child);
                    raw.extend(derived.iter().copied());
                }
                state_from_terms(runtime, raw)
            }
            RuntimeNode::Seq(head, tail) => {
                let derived_head = self.derivative_node(runtime, c, head);
                let mut raw: Vec<RuntimeId> = Vec::new();
                for &alternative in derived_head.iter() {
                    let candidate = runtime.concat_cons(alternative, tail);
                    if candidate != runtime.empty() {
                        raw.push(candidate);
                    }
                }
                if runtime.nullable(head) {
                    let derived_tail = self.derivative_node(runtime, c, tail);
                    raw.extend(derived_tail.iter().copied());
                }
                state_from_terms(runtime, raw)
            }
            RuntimeNode::Repeat { body, lo, hi } => {
                if let Some(n) = hi
                    && (n < lo || n == 0)
                {
                    return Vec::new();
                }
                let derived_body = self.derivative_node(runtime, c, body);
                if derived_body.is_empty() {
                    return Vec::new();
                }
                let (next_lo, next_hi) = match hi {
                    Some(n) => {
                        let Some(next_n) = n.checked_sub(1) else {
                            return Vec::new();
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
                let head_term = match derived_body.as_slice() {
                    [only] => *only,
                    _ => runtime.intern_alt(derived_body.as_ref().clone()),
                };
                let candidate = runtime.concat_cons(head_term, next);
                state_from_terms(runtime, vec![candidate])
            }
        }
    }

    /// 状態の導関数を、節ごとの導関数の結果の和集合で作る。
    pub fn state_derivative(
        &mut self,
        runtime: &mut RuntimeArena,
        state: &[RuntimeId],
        c: char,
    ) -> Vec<RuntimeId> {
        if state.is_empty() {
            return Vec::new();
        }
        let mut results: Vec<Rc<Vec<RuntimeId>>> = Vec::new();
        for &id in state {
            results.push(self.derivative_node(runtime, c, id));
        }
        if self.marks.len() < runtime.len() {
            self.marks.resize(runtime.len(), 0);
        }
        let stamp = match self.stamp.checked_add(1) {
            Some(next) => next,
            None => {
                self.marks.fill(0);
                1
            }
        };
        self.stamp = stamp;
        let mut unique: Vec<RuntimeId> = Vec::new();
        for result in results {
            for &id in result.iter() {
                if let Some(slot) = self.marks.get_mut(id.0)
                    && *slot != stamp
                {
                    *slot = stamp;
                    unique.push(id);
                }
            }
        }
        unique.sort();
        unique
    }
}

impl Default for RuntimeTable {
    fn default() -> Self {
        Self::new()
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
            let compiled_body = flatten_term(ast, runtime, body);
            let repeat = ast.intern_repeat(compiled_body, lo, hi);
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
    let mut state = initial_state_for(arena, id, &mut runtime);
    if state.is_empty() {
        return false;
    }
    let mut table = RuntimeTable::new();
    for c in text.chars() {
        state = table.state_derivative(&mut runtime, &state, c);
        if state.is_empty() {
            return false;
        }
    }
    runtime.nullable_state(&state)
}

/// 実行時の内部表現を使う文字の列の一致。Lean の `Regex.matches` と同じ結果を返す。
pub fn matches_chars(arena: &mut RegexArena, id: RegexId, chars: &[char]) -> bool {
    let mut runtime = RuntimeArena::new();
    let mut state = initial_state_for(arena, id, &mut runtime);
    if state.is_empty() {
        return false;
    }
    let mut table = RuntimeTable::new();
    for &c in chars {
        state = table.state_derivative(&mut runtime, &state, c);
        if state.is_empty() {
            return false;
        }
    }
    runtime.nullable_state(&state)
}
