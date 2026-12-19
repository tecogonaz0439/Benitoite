//! 状態の正規化・文字の類の分割・証人の計算と検査。

use super::runtime::{RuntimeArena, RuntimeTable, flatten_state_to_ast, initial_state_for};
use super::syntax::{RegexArena, RegexId, partition_from_ranges};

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

fn derivative_ast_id(
    arena: &mut RegexArena,
    runtime: &mut RuntimeArena,
    table: &mut RuntimeTable,
    c: char,
    id: RegexId,
) -> RegexId {
    let mut runtime_state = initial_state_for(arena, id, runtime);
    runtime_state = table.state_derivative(runtime, &runtime_state, c);
    flatten_state_to_ast(arena, runtime, &runtime_state)
}

/// 一文字についての導関数の状態。実行時の導関数と同じ関数を使う。
pub fn deriv_state(arena: &mut RegexArena, c: char, state: &RegexState) -> RegexState {
    let mut runtime = RuntimeArena::new();
    let mut table = RuntimeTable::new();
    let mut pos = Vec::new();
    for &id in &state.pos {
        pos.push(derivative_ast_id(arena, &mut runtime, &mut table, c, id));
    }
    let mut neg = Vec::new();
    for &id in &state.neg {
        neg.push(derivative_ast_id(arena, &mut runtime, &mut table, c, id));
    }
    normalize_state(arena, &RegexState { pos, neg })
}

/// 受理の条件に反する状態か。正の列が全て空列を受け、負の列がどれも空列を受けない。
pub fn state_bad(arena: &mut RegexArena, state: &RegexState) -> bool {
    let mut runtime = RuntimeArena::new();
    let mut pos_all = true;
    for &id in &state.pos {
        let runtime_state = initial_state_for(arena, id, &mut runtime);
        if !runtime.nullable_state(&runtime_state) {
            pos_all = false;
            break;
        }
    }
    if !pos_all {
        return false;
    }
    for &id in &state.neg {
        let runtime_state = initial_state_for(arena, id, &mut runtime);
        if runtime.nullable_state(&runtime_state) {
            return false;
        }
    }
    true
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
    if !states.iter().any(|state| state == &start) {
        return false;
    }
    for state in &states {
        if state_bad(arena, state) {
            return false;
        }
        for interval in state_partition(arena, state) {
            let Some(c) = interval_char(interval) else {
                return false;
            };
            let derived = deriv_state(arena, c, state);
            if !states.iter().any(|candidate| candidate == &derived) {
                return false;
            }
        }
    }
    true
}

/// 始めの状態から到達できる状態を幅優先で集める。上限の回数だけ広げる。
pub fn reachable_states(
    arena: &mut RegexArena,
    start: &RegexState,
    fuel: usize,
) -> Vec<RegexState> {
    let normalized_start = normalize_state(arena, start);
    let mut seen: Vec<RegexState> = vec![normalized_start.clone()];
    let mut frontier: Vec<RegexState> = vec![normalized_start];
    for _ in 0..fuel {
        if frontier.is_empty() {
            break;
        }
        let mut next: Vec<RegexState> = Vec::new();
        for state in &frontier {
            let partition = state_partition(arena, state);
            for interval in partition {
                let Some(c) = interval_char(interval) else {
                    continue;
                };
                let derived = deriv_state(arena, c, state);
                if !seen.iter().any(|candidate| candidate == &derived) {
                    seen.push(derived.clone());
                    next.push(derived);
                }
            }
        }
        frontier = next;
    }
    seen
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
