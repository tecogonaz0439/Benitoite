//! 状態の正規化・文字の類の分割・証人の計算と検査。

use std::collections::{HashMap, HashSet};

use super::runtime::RuntimeEvaluator;
use super::syntax::{RegexArena, RegexId, TABLE_LIMIT, partition_from_ranges};

/// 正の列 `pos` と負の列 `neg` の組。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct RegexState {
    pub pos: Vec<RegexId>,
    pub neg: Vec<RegexId>,
}

fn normalize_list(arena: &mut RegexArena, ids: &[RegexId]) -> Vec<RegexId> {
    let mut normalized: Vec<RegexId> = Vec::new();
    for &id in ids {
        normalized.push(arena.normalize(id));
    }
    normalized.sort_by(|a, b| arena.compare(*a, *b));
    normalized.dedup();
    normalized
}

/// 状態を正規化する。Lean の `Regex.normalizeState` と同じ。
pub fn normalize_state(arena: &mut RegexArena, state: &RegexState) -> RegexState {
    let pos = normalize_list(arena, &state.pos);
    let mut neg = normalize_list(arena, &state.neg);
    let empty = arena.empty();
    neg.retain(|id| *id != empty);
    if pos.contains(&empty) {
        RegexState {
            pos: vec![empty],
            neg: Vec::new(),
        }
    } else {
        RegexState { pos, neg }
    }
}

/// 最初の状態。
pub fn initial_state(arena: &mut RegexArena, pos: &[RegexId], neg: &[RegexId]) -> RegexState {
    normalize_state(
        arena,
        &RegexState {
            pos: pos.to_vec(),
            neg: neg.to_vec(),
        },
    )
}

fn roots_of_state(state: &RegexState) -> Vec<RegexId> {
    let mut roots = Vec::new();
    roots.extend_from_slice(&state.pos);
    roots.extend_from_slice(&state.neg);
    roots
}

fn derivative_with_evaluator(
    arena: &mut RegexArena,
    evaluator: &mut RuntimeEvaluator,
    class_index: usize,
    id: RegexId,
) -> RegexId {
    evaluator.derivative_of_ast_id(arena, id, class_index)
}

fn deriv_state_with_evaluator(
    arena: &mut RegexArena,
    evaluator: &mut RuntimeEvaluator,
    class_index: usize,
    state: &RegexState,
) -> RegexState {
    let mut pos = Vec::new();
    for &id in &state.pos {
        pos.push(derivative_with_evaluator(arena, evaluator, class_index, id));
    }
    let mut neg = Vec::new();
    for &id in &state.neg {
        neg.push(derivative_with_evaluator(arena, evaluator, class_index, id));
    }
    normalize_state(arena, &RegexState { pos, neg })
}

/// 一文字についての導関数の状態。実行時の導関数と同じ関数を使う。
pub fn deriv_state(arena: &mut RegexArena, c: char, state: &RegexState) -> RegexState {
    let roots = roots_of_state(state);
    let mut evaluator = RuntimeEvaluator::for_ast_roots(arena, &roots, TABLE_LIMIT);
    let class_index = evaluator.class_index(c);
    deriv_state_with_evaluator(arena, &mut evaluator, class_index, state)
}

fn state_bad_with_evaluator(
    arena: &mut RegexArena,
    evaluator: &mut RuntimeEvaluator,
    state: &RegexState,
) -> bool {
    let mut pos_all = true;
    for &id in &state.pos {
        if !evaluator.nullable_of_ast_id(arena, id) {
            pos_all = false;
            break;
        }
    }
    if !pos_all {
        return false;
    }
    for &id in &state.neg {
        if evaluator.nullable_of_ast_id(arena, id) {
            return false;
        }
    }
    true
}

/// 受理の条件に反する状態か。正の列が全て空列を受け、負の列がどれも空列を受けない。
pub fn state_bad(arena: &mut RegexArena, state: &RegexState) -> bool {
    let roots = roots_of_state(state);
    let mut evaluator = RuntimeEvaluator::for_ast_roots(arena, &roots, TABLE_LIMIT);
    state_bad_with_evaluator(arena, &mut evaluator, state)
}

/// 状態の正規表現に現れる文字の集まりの区間。
pub fn state_ranges(arena: &RegexArena, state: &RegexState) -> Vec<(u32, u32)> {
    let mut ranges = Vec::new();
    for &id in state.pos.iter().chain(state.neg.iter()) {
        ranges.extend(arena.range_list(id));
    }
    ranges
}

/// 状態の文字の類の分割。Lean の `Regex.statePartition` と同じ。
pub fn state_partition(arena: &RegexArena, state: &RegexState) -> Vec<(u32, u32)> {
    let ranges = state_ranges(arena, state);
    partition_from_ranges(&ranges)
}

/// 区間の代表の文字。
pub fn interval_char(interval: (u32, u32)) -> Option<char> {
    char::from_u32(interval.0)
}

/// 証人の検査。Lean の `Regex.checkWitness` と同じ。
pub fn check_witness(
    arena: &mut RegexArena,
    pos: &[RegexId],
    neg: &[RegexId],
    witness: &[RegexState],
) -> bool {
    let mut states: Vec<RegexState> = Vec::new();
    for state in witness {
        states.push(normalize_state(arena, state));
    }
    let start = initial_state(arena, pos, neg);
    let known: HashSet<RegexState> = states.iter().cloned().collect();
    if !known.contains(&start) {
        return false;
    }
    let mut roots = roots_of_state(&start);
    for state in &states {
        roots.extend_from_slice(&state.pos);
        roots.extend_from_slice(&state.neg);
    }
    let mut evaluator = RuntimeEvaluator::for_ast_roots(arena, &roots, TABLE_LIMIT);
    for state in &states {
        if state_bad_with_evaluator(arena, &mut evaluator, state) {
            return false;
        }
        for interval in state_partition(arena, state) {
            let Some(c) = interval_char(interval) else {
                return false;
            };
            let class_index = evaluator.class_index(c);
            let derived = deriv_state_with_evaluator(arena, &mut evaluator, class_index, state);
            if !known.contains(&derived) {
                return false;
            }
        }
    }
    true
}

/// 状態を広げた結果の終わり方。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExpansionOutcome {
    /// 広げられる状態をすべて広げ、受理の条件に反する状態は無かった。
    Closed,
    /// 受理の条件に反する状態を見つけた（添字は `states` の位置）。
    Counterexample(usize),
    /// 層の上限に達した。
    LayerLimit,
    /// 状態の数の上限に達した。
    StateLimit,
}

/// 始めの状態から幅優先で状態を広げた結果。
#[derive(Clone, Debug)]
pub struct Expansion {
    pub states: Vec<RegexState>,
    pub parents: Vec<Option<(usize, char)>>,
    pub outcome: ExpansionOutcome,
}

/// 始めの状態から到達できる状態を幅優先で広げる。
///
/// 状態を一つ作るごとに `on_state` を呼ぶ。`on_state` が失敗したらそこで止めて
/// その誤りを返す。受理の条件に反する状態を作ったら、そこで止めて
/// `ExpansionOutcome::Counterexample` を返す。状態の既出の照会は表で行う。
pub fn expand_states<E, F>(
    arena: &mut RegexArena,
    start: &RegexState,
    max_layers: Option<usize>,
    max_states: Option<usize>,
    mut on_state: F,
) -> Result<Expansion, E>
where
    F: FnMut(&RegexArena, &RegexState) -> Result<(), E>,
{
    let normalized_start = normalize_state(arena, start);
    let roots = roots_of_state(&normalized_start);
    let mut evaluator = RuntimeEvaluator::for_ast_roots(arena, &roots, TABLE_LIMIT);
    let mut states: Vec<RegexState> = Vec::new();
    let mut parents: Vec<Option<(usize, char)>> = Vec::new();
    let mut depths: Vec<usize> = Vec::new();
    let mut known: HashMap<RegexState, usize> = HashMap::new();
    on_state(&*arena, &normalized_start)?;
    known.insert(normalized_start.clone(), 0);
    states.push(normalized_start);
    parents.push(None);
    depths.push(0);
    if let Some(state) = states.first()
        && state_bad_with_evaluator(arena, &mut evaluator, state)
    {
        return Ok(Expansion {
            states,
            parents,
            outcome: ExpansionOutcome::Counterexample(0),
        });
    }
    let mut head: usize = 0;
    let mut outcome = ExpansionOutcome::Closed;
    'outer: while let Some(state) = states.get(head).cloned() {
        let depth = depths.get(head).copied().unwrap_or(0);
        if let Some(max_layers) = max_layers
            && depth >= max_layers
        {
            outcome = ExpansionOutcome::LayerLimit;
            break;
        }
        for interval in state_partition(arena, &state) {
            let Some(c) = interval_char(interval) else {
                continue;
            };
            let class_index = evaluator.class_index(c);
            let derived = deriv_state_with_evaluator(arena, &mut evaluator, class_index, &state);
            if known.contains_key(&derived) {
                continue;
            }
            if let Some(max_states) = max_states
                && states.len() >= max_states
            {
                outcome = ExpansionOutcome::StateLimit;
                break 'outer;
            }
            on_state(&*arena, &derived)?;
            let next_index = states.len();
            let bad = state_bad_with_evaluator(arena, &mut evaluator, &derived);
            known.insert(derived.clone(), next_index);
            states.push(derived);
            parents.push(Some((head, c)));
            let Some(next_depth) = depth.checked_add(1) else {
                outcome = ExpansionOutcome::StateLimit;
                break 'outer;
            };
            depths.push(next_depth);
            if bad {
                outcome = ExpansionOutcome::Counterexample(next_index);
                break 'outer;
            }
        }
        let Some(next_head) = head.checked_add(1) else {
            break;
        };
        head = next_head;
    }
    Ok(Expansion {
        states,
        parents,
        outcome,
    })
}

/// 始めの状態から到達できる状態を幅優先で集める。上限の回数だけ広げる。
pub fn reachable_states(
    arena: &mut RegexArena,
    start: &RegexState,
    fuel: usize,
) -> Vec<RegexState> {
    match expand_states::<(), _>(arena, start, Some(fuel), None, |_, _| Ok(())) {
        Ok(expansion) => expansion.states,
        Err(()) => Vec::new(),
    }
}

/// 状態を一つ作るたびに `on_state` を呼んで歩数を数え、完全に閉じた証人だけを返す。
/// 反する状態・上限・不完全な広がりでは証人を作らない。
pub fn inclusion_witness_with<E, F>(
    arena: &mut RegexArena,
    pos: &[RegexId],
    neg: &[RegexId],
    fuel: usize,
    on_state: F,
) -> Result<Option<Vec<RegexState>>, E>
where
    F: FnMut(&RegexArena, &RegexState) -> Result<(), E>,
{
    let start = initial_state(arena, pos, neg);
    let expansion = expand_states(arena, &start, Some(fuel), None, on_state)?;
    match expansion.outcome {
        ExpansionOutcome::Closed => Ok(Some(expansion.states)),
        ExpansionOutcome::Counterexample(_)
        | ExpansionOutcome::LayerLimit
        | ExpansionOutcome::StateLimit => Ok(None),
    }
}

fn path_to(expansion: &Expansion, index: usize) -> Option<String> {
    let mut chars = Vec::new();
    let mut cursor = index;
    loop {
        let entry = expansion.parents.get(cursor).copied()?;
        let Some((parent, character)) = entry else {
            break;
        };
        chars.push(character);
        cursor = parent;
    }
    chars.reverse();
    Some(chars.into_iter().collect())
}

/// 正のパターンすべてに一致し負のパターンすべてに一致しない最短の文字列を返す。
///
/// 状態の幅優先探索で最初に受理の条件を満たす状態へ着いた経路を文字へ戻す。
/// `fuel` は状態の数の上限であり、超えたら見つからなかったものとする。
/// 状態を一つ作るたびに `on_state` を呼ぶ。
pub fn shortest_string_with<E, F>(
    arena: &mut RegexArena,
    pos: &[RegexId],
    neg: &[RegexId],
    fuel: usize,
    on_state: F,
) -> Result<Option<String>, E>
where
    F: FnMut(&RegexArena, &RegexState) -> Result<(), E>,
{
    let start = initial_state(arena, pos, neg);
    let expansion = expand_states(arena, &start, None, Some(fuel), on_state)?;
    match expansion.outcome {
        ExpansionOutcome::Counterexample(index) => Ok(path_to(&expansion, index)),
        ExpansionOutcome::Closed | ExpansionOutcome::LayerLimit | ExpansionOutcome::StateLimit => {
            Ok(None)
        }
    }
}

/// 正のパターンすべてに一致し負のパターンすべてに一致しない最短の文字列を返す。
pub fn shortest_string(
    arena: &mut RegexArena,
    pos: &[RegexId],
    neg: &[RegexId],
    fuel: usize,
) -> Option<String> {
    shortest_string_with::<(), _>(arena, pos, neg, fuel, |_, _| Ok(())).unwrap_or_default()
}

/// 包含の証人を作る。`pos` と `neg` の最初の状態から到達できる状態を集める。
pub fn inclusion_witness(
    arena: &mut RegexArena,
    pos: &[RegexId],
    neg: &[RegexId],
    fuel: usize,
) -> Vec<RegexState> {
    let start = initial_state(arena, pos, neg);
    reachable_states(arena, &start, fuel)
}
