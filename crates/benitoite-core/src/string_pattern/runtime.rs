//! 実行時の文字列の一致。パターンを Thompson NFA（`nfa.rs`）に作り、状態の集まりを一文字ずつ進める。

use super::nfa::{run_chars, run_chars_limited};
use super::syntax::{RegexArena, RegexId};

/// 文字列の全体一致。Lean の `Regex.matchesString` と同じ言語を受理する。
pub fn matches_string(arena: &mut RegexArena, id: RegexId, text: &str) -> bool {
    run_chars(arena, id, text.chars()).0
}

/// 一回の一致で実際に行った仕事。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MatchWork {
    pub matched: bool,
    /// NFA を作る仕事（節を作る呼出し、表に無い節の形の計算、文字の集まりの区間の数）と、
    /// 作った命令の数と、全ての文字で訪れた状態の数（最初の閉包を含む）の和。
    pub nodes: u64,
}

/// 一致の結果と、実際に行った仕事を返す。
pub fn matches_string_work(arena: &mut RegexArena, id: RegexId, text: &str) -> MatchWork {
    let (matched, nodes) = run_chars(arena, id, text.chars());
    MatchWork { matched, nodes }
}

/// `matches_string_work` と同じ計算で、仕事が `limit` を超えた時点で止めて `None` を返す。
/// 作り終えた所、最初の閉包の後、各文字の後で確かめる。上限の中に収まるときは
/// `matches_string_work` と同じ結果と仕事を返す。
pub fn matches_string_work_limited(
    arena: &mut RegexArena,
    id: RegexId,
    text: &str,
    limit: u64,
) -> Option<MatchWork> {
    run_chars_limited(arena, id, text.chars(), limit)
        .map(|(matched, nodes)| MatchWork { matched, nodes })
}

/// 文字の列の全体一致。Lean の `Regex.matches` と同じ言語を受理する。
pub fn matches_chars(arena: &mut RegexArena, id: RegexId, chars: &[char]) -> bool {
    run_chars(arena, id, chars.iter().copied()).0
}
