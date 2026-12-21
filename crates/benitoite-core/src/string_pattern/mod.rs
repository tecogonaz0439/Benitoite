//! 正規表現の構文木・解析器・正規化・導関数・一致・状態と証人・長さと文字の範囲の土台。
//! 利用者の構文・記号・葉・探索へはまだつながない。

pub mod bounds;
pub mod format;
pub(crate) mod nfa;
pub mod parser;
pub mod runtime;
pub mod state;
pub mod syntax;

pub use bounds::{LengthBounds, chars_within, length_bounds};
pub use format::{format_witness, print_regex};
pub use parser::{ParseError, ParseErrorReason, parse};
pub use runtime::{
    MatchWork, matches_chars, matches_string, matches_string_work, matches_string_work_limited,
};
pub use state::{
    Expansion, ExpansionOutcome, RegexState, check_witness, deriv_state, expand_states,
    inclusion_witness, inclusion_witness_with, initial_state, normalize_state, reachable_states,
    shortest_string, shortest_string_with, state_bad, state_partition,
};
pub use syntax::{
    DEPTH_LIMIT, REPEAT_LIMIT, RegexArena, RegexId, RegexNode, SIZE_LIMIT, TABLE_LIMIT,
    complement_ranges, normalize_ranges, partition_from_ranges,
};

/// パターンを読んで正規化した構文木を返す。
pub fn parse_normalized(arena: &mut RegexArena, pattern: &str) -> Result<RegexId, ParseError> {
    let parsed = parse(arena, pattern)?;
    Ok(arena.normalize(parsed))
}

/// パターンと文字列の全体一致。解析できないパターンは偽とする。
pub fn matches_pattern(arena: &mut RegexArena, pattern: &str, text: &str) -> bool {
    match parse(arena, pattern) {
        Ok(id) => matches_string(arena, id, text),
        Err(_) => false,
    }
}

#[cfg(test)]
mod nfa_tests;
#[cfg(test)]
mod tests;
