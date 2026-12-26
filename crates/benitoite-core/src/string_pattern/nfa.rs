//! 実行時の一致のための Thompson NFA。捕獲も後戻りもせず、状態の集まりを一文字ずつ進める。
//!
//! 命令は文字の集まり・分岐・受理の三つである。連結と空列は命令を作らず、出口を次の命令へつなぐ。
//! 係数 1 の繰り返し（`*`・`+`・`?`）の入れ子は、作る前に同じ言語の一つの繰り返しへ畳み込む。
//! 畳み込みの後の構文木から作る命令の数は、展開した大きさを `S` として `4 * S - 1` 以下である。
//! 一文字ごとに各状態を高々一度だけ訪れるので、一致の仕事は文字数と命令の数の積で抑えられる。

use std::collections::HashMap;

use super::syntax::{RegexArena, RegexId, RegexNode, normalize_ranges};

/// ASCII の上限（この値より小さいスカラー値は印で判定する）。
const ASCII_END: u32 = 128;

/// 一つの文字の集まり。ASCII は 128 ビットの印、それより上は正規化した区間の列で持つ。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompiledClass {
    ascii: [u64; 2],
    upper: Vec<(u32, u32)>,
}

impl CompiledClass {
    /// 正規化した区間の列（昇順・重なり無し）から作る。
    fn from_normalized(ranges: &[(u32, u32)]) -> Self {
        let mut ascii = [0u64; 2];
        let mut upper = Vec::new();
        for &(lo, hi) in ranges {
            // 公開の構文木から渡る逆さの区間は、どの文字も含まない。
            if hi < lo {
                continue;
            }
            if lo < ASCII_END {
                for value in lo..=hi.min(ASCII_END.saturating_sub(1)) {
                    let word = (value / 64) as usize;
                    let bit = value % 64;
                    if let Some(slot) = ascii.get_mut(word) {
                        *slot |= 1u64 << bit;
                    }
                }
            }
            if ASCII_END <= hi {
                upper.push((lo.max(ASCII_END), hi));
            }
        }
        Self { ascii, upper }
    }

    /// 文字が集まりに入るか。ASCII は印、そうでなければ二分探索で判定する。
    pub fn contains(&self, c: char) -> bool {
        let n = u32::from(c);
        if n < ASCII_END {
            let word = (n / 64) as usize;
            let bit = n % 64;
            return self
                .ascii
                .get(word)
                .is_some_and(|slot| slot & (1u64 << bit) != 0);
        }
        let index = self.upper.partition_point(|&(_, hi)| hi < n);
        self.upper.get(index).is_some_and(|&(lo, _)| lo <= n)
    }
}

/// NFA の一つの命令。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inst {
    /// 文字が集まり `class` に入れば `next` へ進む。
    Class { class: u32, next: u32 },
    /// 文字を読まずに `first` と `second` の両方へ進む。
    Split { first: u32, second: u32 },
    /// 受理。
    Match,
}

/// 作り終えた NFA。
#[derive(Clone, Debug)]
pub struct Nfa {
    insts: Vec<Inst>,
    classes: Vec<CompiledClass>,
    start: u32,
    compile_work: u64,
}

/// 畳み込んだ後の節の形。`Rep` の本体は構文木の節の番号で、その形も畳み込んだ後のものを使う。
#[derive(Clone, Copy, Debug)]
enum Shape {
    /// 空列だけを受理する。
    Eps,
    /// 何も受理しない。
    Dead,
    /// 文字の集まり・連結・選択。
    Plain(RegexId),
    /// 繰り返し。
    Rep {
        body: RegexId,
        lo: u32,
        hi: Option<u32>,
    },
}

/// 内側の繰り返し `r{l2,h2}` を外側の繰り返し `{lo,hi}` で包んだ形を、同じ言語の `r{l,h}` へ畳む。
/// 外側は `{0}`・`{1}` でないこと（呼び出し側が先に処理する）。畳めないときは `None`。
fn combine(
    lo: u32,
    hi: Option<u32>,
    inner_lo: u32,
    inner_hi: Option<u32>,
) -> Option<(u32, Option<u32>)> {
    match (inner_lo, inner_hi) {
        // (r*){lo,hi} は r*。
        (0, None) => Some((0, None)),
        // (r+){0,hi} は r*、(r+){lo,hi}（lo >= 1）は r{lo,}。
        (1, None) => {
            if lo == 0 {
                Some((0, None))
            } else {
                Some((lo, None))
            }
        }
        // (r?){lo,} は r*、(r?){lo,n} は r{0,n}。
        (0, Some(1)) => match hi {
            None => Some((0, None)),
            Some(n) => Some((0, Some(n))),
        },
        // (r{0,h})* と (r{0,h})+ は r*、(r{0,h})? は r{0,h}。
        (0, Some(h)) => {
            if hi.is_none() {
                Some((0, None))
            } else if lo == 0 && hi == Some(1) {
                Some((0, Some(h)))
            } else {
                None
            }
        }
        _ => None,
    }
}

struct Compiler<'a> {
    arena: &'a RegexArena,
    insts: Vec<Inst>,
    classes: Vec<CompiledClass>,
    class_index: HashMap<Vec<(u32, u32)>, u32>,
    node_class: HashMap<RegexId, u32>,
    shapes: HashMap<RegexId, Shape>,
    /// 作る仕事: `compile_id` の呼出し、表に無い節の形の計算、集まりの区間の数（0 なら 1）。
    compile_work: u64,
    /// 作る仕事と命令の数の和の上限。超えたら `exceeded` を真にし、残りを作らない。
    limit: u64,
    exceeded: bool,
}

fn index_u32(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

impl<'a> Compiler<'a> {
    fn new(arena: &'a RegexArena, limit: u64) -> Self {
        Self {
            arena,
            insts: Vec::new(),
            classes: Vec::new(),
            class_index: HashMap::new(),
            node_class: HashMap::new(),
            shapes: HashMap::new(),
            compile_work: 0,
            limit,
            exceeded: false,
        }
    }

    /// 作る仕事と命令の数の和が上限を超えたかを確かめる。
    fn check_limit(&mut self) {
        let built = self
            .compile_work
            .saturating_add(u64::try_from(self.insts.len()).unwrap_or(u64::MAX));
        if built > self.limit {
            self.exceeded = true;
        }
    }

    fn add_work(&mut self, amount: u64) {
        self.compile_work = self.compile_work.saturating_add(amount);
        self.check_limit();
    }

    fn push(&mut self, inst: Inst) -> u32 {
        let index = index_u32(self.insts.len());
        self.insts.push(inst);
        self.check_limit();
        index
    }

    fn set_first(&mut self, split: u32, target: u32) {
        if let Some(Inst::Split { first, .. }) = self.insts.get_mut(split as usize) {
            *first = target;
        }
    }

    /// 区間の列を正規化して集まりの表に置く。同じ区間の列は一つにまとめる。
    fn class_for_ranges(&mut self, ranges: &[(u32, u32)]) -> u32 {
        self.add_work(u64::try_from(ranges.len()).unwrap_or(u64::MAX).max(1));
        let normalized = normalize_ranges(ranges);
        if let Some(&index) = self.class_index.get(&normalized) {
            return index;
        }
        let index = index_u32(self.classes.len());
        self.classes
            .push(CompiledClass::from_normalized(&normalized));
        self.class_index.insert(normalized, index);
        index
    }

    /// 構文木の節の文字の集まり。繰り返しの展開で同じ節を何度も作るので、節ごとに覚える。
    fn class_for_node(&mut self, id: RegexId, ranges: &[(u32, u32)]) -> u32 {
        if let Some(&index) = self.node_class.get(&id) {
            return index;
        }
        let index = self.class_for_ranges(ranges);
        self.node_class.insert(id, index);
        index
    }

    /// 節の畳み込んだ形。繰り返しの鎖だけを再帰で辿る。
    fn shape(&mut self, id: RegexId) -> Shape {
        if let Some(&shape) = self.shapes.get(&id) {
            return shape;
        }
        self.add_work(1);
        let arena = self.arena;
        let shape = match arena.node(id) {
            None | Some(RegexNode::Empty) => Shape::Dead,
            Some(RegexNode::Epsilon) => Shape::Eps,
            // 部品の無い連結は空列、部品の無い選択は何も受理しない（Lean の意味と同じ）。
            Some(RegexNode::Concat(parts)) if parts.is_empty() => Shape::Eps,
            Some(RegexNode::Alt(parts)) if parts.is_empty() => Shape::Dead,
            // 部品が一つの連結と選択は、その部品と同じ形にする（中の繰り返しを畳み込みから隠さない）。
            Some(RegexNode::Concat(parts)) | Some(RegexNode::Alt(parts)) if parts.len() == 1 => {
                match parts.first() {
                    Some(&only) => self.shape(only),
                    None => Shape::Plain(id),
                }
            }
            Some(RegexNode::CharClass(_))
            | Some(RegexNode::Concat(_))
            | Some(RegexNode::Alt(_)) => Shape::Plain(id),
            Some(RegexNode::Repeat { body, lo, hi }) => self.fold_repeat(*body, *lo, *hi),
        };
        self.shapes.insert(id, shape);
        shape
    }

    fn fold_repeat(&mut self, body: RegexId, lo: u32, hi: Option<u32>) -> Shape {
        if let Some(n) = hi {
            if n < lo {
                return Shape::Dead;
            }
            if n == 0 {
                return Shape::Eps;
            }
            if lo == 1 && n == 1 {
                return self.shape(body);
            }
        }
        let mut body = body;
        let mut lo = lo;
        let mut hi = hi;
        loop {
            match self.shape(body) {
                Shape::Eps => return Shape::Eps,
                Shape::Rep {
                    body: inner,
                    lo: inner_lo,
                    hi: inner_hi,
                } => match combine(lo, hi, inner_lo, inner_hi) {
                    Some((next_lo, next_hi)) => {
                        body = inner;
                        lo = next_lo;
                        hi = next_hi;
                    }
                    None => return Shape::Rep { body, lo, hi },
                },
                Shape::Dead | Shape::Plain(_) => return Shape::Rep { body, lo, hi },
            }
        }
    }

    /// 節を作り、入口の命令の番号を返す。出口は `next` へつなぐ。
    fn compile_id(&mut self, id: RegexId, next: u32) -> u32 {
        if self.exceeded {
            return next;
        }
        self.add_work(1);
        match self.shape(id) {
            Shape::Eps => next,
            Shape::Dead => {
                let class = self.class_for_ranges(&[]);
                self.push(Inst::Class { class, next })
            }
            Shape::Plain(plain) => self.compile_plain(plain, next),
            Shape::Rep { body, lo, hi } => self.compile_repeat(body, lo, hi, next),
        }
    }

    fn compile_plain(&mut self, id: RegexId, next: u32) -> u32 {
        let arena = self.arena;
        match arena.node(id) {
            Some(RegexNode::CharClass(ranges)) => {
                let class = self.class_for_node(id, ranges);
                self.push(Inst::Class { class, next })
            }
            Some(RegexNode::Concat(parts)) => {
                let mut entry = next;
                for &part in parts.iter().rev() {
                    if self.exceeded {
                        return entry;
                    }
                    entry = self.compile_id(part, entry);
                }
                entry
            }
            Some(RegexNode::Alt(parts)) => {
                let mut entries: Vec<u32> = Vec::with_capacity(parts.len());
                for &part in parts {
                    if self.exceeded {
                        return next;
                    }
                    entries.push(self.compile_id(part, next));
                }
                let Some((&last, rest)) = entries.split_last() else {
                    let class = self.class_for_ranges(&[]);
                    return self.push(Inst::Class { class, next });
                };
                let mut entry = last;
                for &first in rest.iter().rev() {
                    entry = self.push(Inst::Split {
                        first,
                        second: entry,
                    });
                }
                entry
            }
            Some(RegexNode::Epsilon) => next,
            None | Some(RegexNode::Empty) | Some(RegexNode::Repeat { .. }) => {
                self.compile_id(id, next)
            }
        }
    }

    fn compile_repeat(&mut self, body: RegexId, lo: u32, hi: Option<u32>, next: u32) -> u32 {
        match hi {
            None => {
                // e* は一つの分岐、e{m,}（m >= 1）は e を m-1 回の後に e+。
                let split = self.push(Inst::Split {
                    first: 0,
                    second: next,
                });
                let loop_entry = self.compile_id(body, split);
                self.set_first(split, loop_entry);
                if lo == 0 {
                    return split;
                }
                let mut entry = loop_entry;
                for _ in 1..lo {
                    if self.exceeded {
                        return entry;
                    }
                    entry = self.compile_id(body, entry);
                }
                entry
            }
            Some(n) => {
                // e{m,n} は e を m 回の後に e? を n-m 回。e? の抜け道は全体の出口へ直接つなぐ。
                let mut entry = next;
                for _ in lo..n {
                    if self.exceeded {
                        return entry;
                    }
                    let body_entry = self.compile_id(body, entry);
                    entry = self.push(Inst::Split {
                        first: body_entry,
                        second: next,
                    });
                }
                for _ in 0..lo {
                    if self.exceeded {
                        return entry;
                    }
                    entry = self.compile_id(body, entry);
                }
                entry
            }
        }
    }
}

/// 解析器と同じ数え方の展開した大きさ。文字の集まりは 1、連結と選択は部分の和、
/// 繰り返しは本体の大きさに回数（`{m,n}` は `n`、上限の無いものは `m`、0 には 1）を掛ける。
pub fn expanded_size(arena: &RegexArena, id: RegexId) -> u64 {
    fn go(arena: &RegexArena, id: RegexId, memo: &mut HashMap<RegexId, u64>) -> u64 {
        if let Some(&size) = memo.get(&id) {
            return size;
        }
        let size = match arena.node(id) {
            None
            | Some(RegexNode::Empty)
            | Some(RegexNode::Epsilon)
            | Some(RegexNode::CharClass(_)) => 1,
            Some(RegexNode::Concat(parts)) | Some(RegexNode::Alt(parts)) => {
                let mut total: u64 = 0;
                for &part in parts {
                    total = total.saturating_add(go(arena, part, memo));
                }
                total.max(1)
            }
            Some(RegexNode::Repeat { body, lo, hi }) => {
                let factor = u64::from(hi.unwrap_or(*lo).max(1));
                go(arena, *body, memo).saturating_mul(factor)
            }
        };
        memo.insert(id, size);
        size
    }
    go(arena, id, &mut HashMap::new())
}

impl Nfa {
    /// 解析した構文木から上限なしで NFA を作る（試験のため）。
    #[cfg(test)]
    #[allow(clippy::expect_used)]
    pub fn compile(arena: &RegexArena, id: RegexId) -> Self {
        Self::compile_limited(arena, id, u64::MAX).expect("no limit")
    }

    /// 解析した構文木から NFA を作る。構文木は正規化しない（言語は同じ）。
    /// 作る仕事と命令の数の和が `limit` を超えた時点で止めて `None` を返す。
    pub fn compile_limited(arena: &RegexArena, id: RegexId, limit: u64) -> Option<Self> {
        let mut compiler = Compiler::new(arena, limit);
        let accept = compiler.push(Inst::Match);
        let start = compiler.compile_id(id, accept);
        if compiler.exceeded {
            return None;
        }
        debug_assert!(
            u64::try_from(compiler.insts.len()).unwrap_or(u64::MAX)
                <= expanded_size(arena, id).saturating_mul(4).saturating_sub(1),
            "instruction count exceeds 4 * size - 1"
        );
        Some(Self {
            insts: compiler.insts,
            classes: compiler.classes,
            start,
            compile_work: compiler.compile_work,
        })
    }

    /// 上限 `limit` で作り、打ち切ったかと、止まった時点の命令の数と作る仕事を返す（試験のため）。
    #[cfg(test)]
    pub fn compile_probe(arena: &RegexArena, id: RegexId, limit: u64) -> (bool, usize, u64) {
        let mut compiler = Compiler::new(arena, limit);
        let accept = compiler.push(Inst::Match);
        compiler.compile_id(id, accept);
        (
            compiler.exceeded,
            compiler.insts.len(),
            compiler.compile_work,
        )
    }

    /// 作る仕事（`compile_id` の呼出し、表に無い節の形の計算、集まりの区間の数の和）。
    pub fn compile_work(&self) -> u64 {
        self.compile_work
    }

    /// 命令の数（受理の命令を含む）。
    pub fn len(&self) -> usize {
        self.insts.len()
    }

    /// 文字の集まりの数（同じ区間の列は一つと数える）。
    #[cfg(test)]
    pub fn class_count(&self) -> usize {
        self.classes.len()
    }

    /// 命令の列（形式化の模型と照らす試験のため）。
    #[cfg(test)]
    pub fn insts(&self) -> &[Inst] {
        &self.insts
    }

    /// 入口の命令の番号（形式化の模型と照らす試験のため）。
    #[cfg(test)]
    pub fn entry(&self) -> u32 {
        self.start
    }

    /// 文字の集まりの表の `class` 番が文字 `c` を含むか。実行と同じ `CompiledClass::contains` で
    /// 判定する（形式化の模型と照らす試験のため）。
    #[cfg(test)]
    pub fn class_contains(&self, class: u32, c: char) -> bool {
        self.classes
            .get(class as usize)
            .is_some_and(|compiled| compiled.contains(c))
    }
}

/// NFA を一文字ずつ進める実行。状態の列は文字の集まりと受理の命令だけを持つ（分岐は閉包の中で辿る）。
pub struct Runner<'n> {
    nfa: &'n Nfa,
    marks: Vec<u32>,
    class_marks: Vec<u32>,
    class_hits: Vec<bool>,
    stack: Vec<u32>,
    generation: u32,
    visited: u64,
}

impl<'n> Runner<'n> {
    /// 実行の作業場所を用意する。
    pub fn new(nfa: &'n Nfa) -> Self {
        Self {
            nfa,
            marks: vec![0; nfa.insts.len()],
            class_marks: vec![0; nfa.classes.len()],
            class_hits: vec![false; nfa.classes.len()],
            stack: Vec::new(),
            generation: 0,
            visited: 0,
        }
    }

    fn next_generation(&mut self) {
        match self.generation.checked_add(1) {
            Some(generation) => self.generation = generation,
            None => {
                self.marks.fill(0);
                self.class_marks.fill(0);
                self.generation = 1;
            }
        }
    }

    /// 空遷移の閉包を明示のスタックで取る。この世代で訪れた状態は二度と訪れない。
    fn closure(&mut self, from: u32, out: &mut Vec<u32>) {
        self.stack.clear();
        self.stack.push(from);
        while let Some(state) = self.stack.pop() {
            let Some(mark) = self.marks.get_mut(state as usize) else {
                continue;
            };
            if *mark == self.generation {
                continue;
            }
            *mark = self.generation;
            self.visited = self.visited.saturating_add(1);
            match self.nfa.insts.get(state as usize) {
                Some(Inst::Class { .. }) | Some(Inst::Match) => out.push(state),
                Some(Inst::Split { first, second }) => {
                    self.stack.push(*second);
                    self.stack.push(*first);
                }
                None => {}
            }
        }
    }

    fn class_matches(&mut self, class: u32, c: char) -> bool {
        let index = class as usize;
        if self.class_marks.get(index) == Some(&self.generation) {
            return self.class_hits.get(index).copied().unwrap_or(false);
        }
        let hit = self
            .nfa
            .classes
            .get(index)
            .is_some_and(|compiled| compiled.contains(c));
        if let Some(mark) = self.class_marks.get_mut(index) {
            *mark = self.generation;
        }
        if let Some(slot) = self.class_hits.get_mut(index) {
            *slot = hit;
        }
        hit
    }

    /// 最初の状態の列を `out` に書く。
    pub fn start(&mut self, out: &mut Vec<u32>) {
        out.clear();
        self.next_generation();
        self.closure(self.nfa.start, out);
    }

    /// `current` から文字 `c` を一つ読んだ後の状態の列を `out` に書く。
    pub fn step(&mut self, current: &[u32], c: char, out: &mut Vec<u32>) {
        out.clear();
        self.next_generation();
        for &state in current {
            if let Some(&Inst::Class { class, next }) = self.nfa.insts.get(state as usize)
                && self.class_matches(class, c)
            {
                self.closure(next, out);
            }
        }
    }

    /// 状態の列が受理の命令を含むか。
    pub fn accepts(&self, states: &[u32]) -> bool {
        states
            .iter()
            .any(|&state| matches!(self.nfa.insts.get(state as usize), Some(Inst::Match)))
    }

    /// これまでに訪れた状態の数（全ての文字の和）。
    pub fn visited(&self) -> u64 {
        self.visited
    }

    /// 世代の番号を置く（世代のあふれの試験のため）。
    #[cfg(test)]
    pub fn set_generation(&mut self, generation: u32) {
        self.generation = generation;
    }
}

/// 一致の結果と仕事（作る仕事 + 命令の数 + 全ての文字で訪れた状態の数）。
pub(crate) fn run_chars<I: IntoIterator<Item = char>>(
    arena: &RegexArena,
    id: RegexId,
    text: I,
) -> (bool, u64) {
    run_chars_limited(arena, id, text, u64::MAX).unwrap_or((false, u64::MAX))
}

/// `run_chars` と同じ計算で、作り終えた所・最初の閉包の後・各文字の後に、ここまでの仕事が
/// `limit` を超えたら `None` を返す。上限の中に収まるときの結果と仕事は `run_chars` と同じである。
pub(crate) fn run_chars_limited<I: IntoIterator<Item = char>>(
    arena: &RegexArena,
    id: RegexId,
    text: I,
    limit: u64,
) -> Option<(bool, u64)> {
    let nfa = Nfa::compile_limited(arena, id, limit)?;
    let built = nfa
        .compile_work()
        .saturating_add(u64::try_from(nfa.len()).unwrap_or(u64::MAX));
    if built > limit {
        return None;
    }
    let mut runner = Runner::new(&nfa);
    let mut current = Vec::new();
    let mut next = Vec::new();
    runner.start(&mut current);
    if built.saturating_add(runner.visited()) > limit {
        return None;
    }
    for c in text {
        if current.is_empty() {
            break;
        }
        runner.step(&current, c, &mut next);
        std::mem::swap(&mut current, &mut next);
        if built.saturating_add(runner.visited()) > limit {
            return None;
        }
    }
    let matched = runner.accepts(&current);
    Some((matched, built.saturating_add(runner.visited())))
}
