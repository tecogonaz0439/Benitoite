//! 構文木を設計の方言の文字列に戻す印刷と、証人の行形式への書き出し。

use super::state::RegexState;
use super::syntax::{RegexArena, RegexId, RegexNode};

fn push_escape(out: &mut String, scalar: u32) {
    out.push_str(&format!("\\u{{{:X}}}", scalar));
}

fn precedence(node: &RegexNode) -> u8 {
    match node {
        RegexNode::Alt(_) => 1,
        RegexNode::Concat(_) => 2,
        RegexNode::Repeat { .. } => 3,
        RegexNode::Empty | RegexNode::Epsilon | RegexNode::CharClass(_) => 4,
    }
}

fn print_into(arena: &RegexArena, id: RegexId, out: &mut String) {
    let Some(node) = arena.node(id) else {
        out.push_str("[^\\u{0}-\\u{D7FF}\\u{E000}-\\u{10FFFF}]");
        return;
    };
    match node {
        RegexNode::Empty => {
            out.push_str("[^\\u{0}-\\u{D7FF}\\u{E000}-\\u{10FFFF}]");
        }
        RegexNode::Epsilon => {
            out.push_str("()");
        }
        RegexNode::CharClass(ranges) => {
            if ranges.is_empty() {
                out.push_str("[^\\u{0}-\\u{D7FF}\\u{E000}-\\u{10FFFF}]");
                return;
            }
            out.push('[');
            for &(lo, hi) in ranges {
                if lo == hi {
                    push_escape(out, lo);
                } else {
                    push_escape(out, lo);
                    out.push('-');
                    push_escape(out, hi);
                }
            }
            out.push(']');
        }
        RegexNode::Concat(parts) => {
            for &part in parts {
                let child_precedence = arena.node(part).map_or(4, precedence);
                if child_precedence < 2 {
                    out.push('(');
                    print_into(arena, part, out);
                    out.push(')');
                } else {
                    print_into(arena, part, out);
                }
            }
        }
        RegexNode::Alt(parts) => {
            for (index, &part) in parts.iter().enumerate() {
                if index > 0 {
                    out.push('|');
                }
                print_into(arena, part, out);
            }
        }
        RegexNode::Repeat { body, lo, hi } => {
            let child_precedence = arena.node(*body).map_or(4, precedence);
            if child_precedence < 4 {
                out.push('(');
                print_into(arena, *body, out);
                out.push(')');
            } else {
                print_into(arena, *body, out);
            }
            match hi {
                Some(n) => {
                    if *lo == 0 && *n == 1 {
                        out.push('?');
                    } else if *lo == *n {
                        out.push_str(&format!("{{{}}}", *lo));
                    } else {
                        out.push_str(&format!("{{{},{}}}", *lo, *n));
                    }
                }
                None => {
                    if *lo == 0 {
                        out.push('*');
                    } else if *lo == 1 {
                        out.push('+');
                    } else {
                        out.push_str(&format!("{{{},}}", *lo));
                    }
                }
            }
        }
    }
}

/// 構文木を設計の方言の文字列に戻す。印刷した文字列を解析して正規化すると、元の構文木と同じ節になる。
pub fn print_regex(arena: &RegexArena, id: RegexId) -> String {
    let mut out = String::new();
    print_into(arena, id, &mut out);
    out
}

/// 証人を一行一状態のタブ区切りの文字列にする。
/// 一状態の行は「正の列の個数、正の列の各パターン、負の列の個数、負の列の各パターン」の順である。
pub fn format_witness(arena: &RegexArena, witness: &[RegexState]) -> String {
    let mut out = String::new();
    out.push_str(&format!("{}\n", witness.len()));
    for state in witness {
        out.push_str(&format!("{}\t", state.pos.len()));
        for &id in &state.pos {
            out.push_str(&print_regex(arena, id));
            out.push('\t');
        }
        out.push_str(&format!("{}\t", state.neg.len()));
        for &id in &state.neg {
            out.push_str(&print_regex(arena, id));
            out.push('\t');
        }
        out.push('\n');
    }
    out
}
