#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use super::bounds::{LengthBounds, char_bounds, chars_within, length_bounds};
use super::format::{format_witness, print_regex};
use super::parser::{ParseError, ParseErrorReason, parse};
use super::runtime::{RuntimeArena, RuntimeTable, initial_state_for, matches_string};
use super::state::{
    RegexState, check_witness, inclusion_witness, initial_state, normalize_state, state_bad,
};
use super::syntax::{RegexArena, RegexNode};

fn parse_ok(arena: &mut RegexArena, pattern: &str) -> super::syntax::RegexId {
    parse(arena, pattern).expect("pattern should parse")
}

fn parse_err(arena: &mut RegexArena, pattern: &str) -> ParseError {
    parse(arena, pattern).expect_err("pattern should be rejected")
}

#[test]
fn parser_accepts_and_rejects_boundary_forms() {
    let mut arena = RegexArena::new();
    for pattern in [
        "",
        "()",
        "(a|)",
        "(|)",
        "(|a)",
        "a?",
        "a*",
        "a+",
        "a{2,3}",
        "a{0}",
        "a{0,0}",
        "a{1000}",
        "a{0,1000}",
        "a{1000,}",
        "[a-z]",
        "[^a]",
        "[a-z0-9-]",
        "[-a]",
        "[^-a]",
        "[-]",
        "[a-]",
        "[a-z-]",
        "[--]",
        "\\u{1F600}",
        "\\u{0}",
        "\\n",
        "\\t",
        "\\r",
        "\\.",
        "\\-",
        "[a\\-c]",
        "[^\\u{0}-\\u{D7FF}\\u{E000}-\\u{10FFFF}]",
        "[a&b]",
        "a&&b",
        "[a&b~c]",
        "a&&b~~c",
    ] {
        assert!(parse(&mut arena, pattern).is_ok(), "accepts {pattern:?}");
    }
    let cases: &[(&str, ParseErrorReason)] = &[
        ("[a-c-e]", ParseErrorReason::Malformed),
        ("[a--]", ParseErrorReason::Malformed),
        ("[--a]", ParseErrorReason::Malformed),
        ("[---]", ParseErrorReason::Malformed),
        ("[]", ParseErrorReason::Malformed),
        ("[^]", ParseErrorReason::Malformed),
        ("[z-a]", ParseErrorReason::Malformed),
        ("[a&&b]", ParseErrorReason::OutsideDialect),
        ("[a~~b]", ParseErrorReason::OutsideDialect),
        ("[&&]", ParseErrorReason::OutsideDialect),
        ("[~~]", ParseErrorReason::OutsideDialect),
        ("[a&~~b]", ParseErrorReason::OutsideDialect),
        ("a**", ParseErrorReason::NestedQuantifier),
        ("a+?", ParseErrorReason::NestedQuantifier),
        ("a{2}{3}", ParseErrorReason::NestedQuantifier),
        ("a{,3}", ParseErrorReason::Malformed),
        ("a{1001}", ParseErrorReason::RepeatLimit),
        ("a{0,1001}", ParseErrorReason::RepeatLimit),
        ("a{1001,}", ParseErrorReason::RepeatLimit),
        ("a{5,3}", ParseErrorReason::Malformed),
        ("\\d", ParseErrorReason::OutsideDialect),
        ("\\/", ParseErrorReason::OutsideDialect),
        ("\\u{}", ParseErrorReason::Malformed),
        ("\\u{D800}", ParseErrorReason::OutsideDialect),
        ("\\u{110000}", ParseErrorReason::OutsideDialect),
        ("\\u{1234567}", ParseErrorReason::Malformed),
        ("^a", ParseErrorReason::OutsideDialect),
        ("a$", ParseErrorReason::OutsideDialect),
    ];
    for &(pattern, reason) in cases {
        let error = parse_err(&mut arena, pattern);
        assert_eq!(error.reason, reason, "reason for {pattern:?}");
    }
}

#[test]
fn parser_limits_match_lean() {
    let mut arena = RegexArena::new();
    let exact = "a".repeat(4096);
    let over = "a".repeat(4097);
    assert!(parse(&mut arena, &exact).is_ok());
    assert_eq!(
        parse_err(&mut arena, &over).reason,
        ParseErrorReason::SizeLimit
    );
    assert!(parse(&mut arena, "((a{64}){64})").is_ok());
    assert_eq!(
        parse_err(&mut arena, "((a{64}){65})").reason,
        ParseErrorReason::SizeLimit
    );
    let depth_ok = format!("{}a{}", "(".repeat(100), ")".repeat(100));
    let depth_bad = format!("{}a{}", "(".repeat(101), ")".repeat(101));
    assert!(parse(&mut arena, &depth_ok).is_ok());
    assert_eq!(
        parse_err(&mut arena, &depth_bad).reason,
        ParseErrorReason::DepthLimit
    );
}

#[test]
fn parser_reports_position() {
    let mut arena = RegexArena::new();
    let error = parse_err(&mut arena, "ab**");
    assert_eq!(error.position, 3);
    assert_eq!(error.reason, ParseErrorReason::NestedQuantifier);
    let error = parse_err(&mut arena, "ab{1001}");
    assert_eq!(error.reason, ParseErrorReason::RepeatLimit);
    let error = parse_err(&mut arena, "ab\\d");
    assert_eq!(error.position, 3);
    assert_eq!(error.reason, ParseErrorReason::OutsideDialect);
    let error = parse_err(&mut arena, "[a&&b]");
    assert_eq!(error.position, 2);
    assert_eq!(error.reason, ParseErrorReason::OutsideDialect);
}

#[test]
fn parser_reports_position_and_reason_table() {
    // この表は形式化の RegexExamples.lean の表と同じ並び・同じ値である。
    let mut arena = RegexArena::new();
    let long_escape = format!("{}\\n", "a".repeat(4096));
    let long_class = format!("{}[b]", "a".repeat(4096));
    let long_dot = format!("{}.", "a".repeat(4096));
    let cases: Vec<(String, usize, ParseErrorReason, &str)> = vec![
        (
            "\\".to_string(),
            0,
            ParseErrorReason::Malformed,
            "parseEscape no char",
        ),
        (
            "\\u".to_string(),
            1,
            ParseErrorReason::Malformed,
            "parseEscape u not brace",
        ),
        (
            "\\uX".to_string(),
            1,
            ParseErrorReason::Malformed,
            "parseEscape u not brace",
        ),
        (
            "\\u{".to_string(),
            0,
            ParseErrorReason::Malformed,
            "parseEscape digits end",
        ),
        (
            "\\u{}".to_string(),
            0,
            ParseErrorReason::Malformed,
            "parseEscape zero digits",
        ),
        (
            "\\u{12".to_string(),
            0,
            ParseErrorReason::Malformed,
            "parseEscape digits end",
        ),
        (
            "\\u{1g}".to_string(),
            4,
            ParseErrorReason::Malformed,
            "parseEscape non hex",
        ),
        (
            "\\u{1234567}".to_string(),
            9,
            ParseErrorReason::Malformed,
            "parseEscape seventh digit",
        ),
        (
            "\\u{D800}".to_string(),
            0,
            ParseErrorReason::OutsideDialect,
            "parseEscape non scalar",
        ),
        (
            "\\u{110000}".to_string(),
            0,
            ParseErrorReason::OutsideDialect,
            "parseEscape non scalar",
        ),
        (
            "\\d".to_string(),
            1,
            ParseErrorReason::OutsideDialect,
            "parseEscape disallowed",
        ),
        (
            "a{x}".to_string(),
            2,
            ParseErrorReason::Malformed,
            "parseNumber no digits",
        ),
        (
            "a{,3}".to_string(),
            2,
            ParseErrorReason::Malformed,
            "parseNumber no digits",
        ),
        (
            "a{1001}".to_string(),
            2,
            ParseErrorReason::RepeatLimit,
            "parseNumber over limit",
        ),
        (
            "a{0,1001}".to_string(),
            4,
            ParseErrorReason::RepeatLimit,
            "parseNumber over limit",
        ),
        (
            "(a{64}){65}".to_string(),
            7,
            ParseErrorReason::SizeLimit,
            "repeatSize brace",
        ),
        (
            "a{1".to_string(),
            1,
            ParseErrorReason::Malformed,
            "brace m end",
        ),
        (
            "a{1,2".to_string(),
            1,
            ParseErrorReason::Malformed,
            "brace n not close",
        ),
        (
            "a{5,3}".to_string(),
            1,
            ParseErrorReason::Malformed,
            "brace m greater n",
        ),
        (
            "a{1x}".to_string(),
            3,
            ParseErrorReason::Malformed,
            "brace m separator",
        ),
        (
            "a**".to_string(),
            2,
            ParseErrorReason::NestedQuantifier,
            "quantifier suffix nested",
        ),
        (
            "😀a**".to_string(),
            3,
            ParseErrorReason::NestedQuantifier,
            "quantifier suffix nested",
        ),
        (
            "a+?".to_string(),
            2,
            ParseErrorReason::NestedQuantifier,
            "quantifier suffix nested",
        ),
        (
            "a{2}{3}".to_string(),
            4,
            ParseErrorReason::NestedQuantifier,
            "quantifier suffix nested",
        ),
        (
            "é(".to_string(),
            2,
            ParseErrorReason::Malformed,
            "parseGo unclosed at end",
        ),
        (
            "[a-".to_string(),
            3,
            ParseErrorReason::Malformed,
            "parseClassChar no char",
        ),
        (
            "[a^b]".to_string(),
            2,
            ParseErrorReason::Malformed,
            "parseClassChar caret",
        ),
        (
            "[a-c-e]".to_string(),
            4,
            ParseErrorReason::Malformed,
            "parseClassChar dash",
        ),
        (
            "[a&&b]".to_string(),
            2,
            ParseErrorReason::OutsideDialect,
            "parseClassChar double amp",
        ),
        (
            "[a~~b]".to_string(),
            2,
            ParseErrorReason::OutsideDialect,
            "parseClassChar double tilde",
        ),
        (
            "[".to_string(),
            1,
            ParseErrorReason::Malformed,
            "parseClass no char",
        ),
        (
            "[]".to_string(),
            1,
            ParseErrorReason::Malformed,
            "parseClass immediate close",
        ),
        (
            "[^".to_string(),
            2,
            ParseErrorReason::Malformed,
            "parseClass negated no char",
        ),
        (
            "[^]".to_string(),
            2,
            ParseErrorReason::Malformed,
            "parseClass negated immediate close",
        ),
        (
            "[a".to_string(),
            2,
            ParseErrorReason::Malformed,
            "parseClass unclosed",
        ),
        (
            "[z-a]".to_string(),
            2,
            ParseErrorReason::Malformed,
            "parseClass range order",
        ),
        (
            "(".repeat(101),
            100,
            ParseErrorReason::DepthLimit,
            "parseGo depth",
        ),
        (
            ")".to_string(),
            0,
            ParseErrorReason::Malformed,
            "parseGo unmatched close",
        ),
        (
            "((a{64}){64}|b)".to_string(),
            14,
            ParseErrorReason::SizeLimit,
            "parseGo group size",
        ),
        (
            "(a{64}){64}(b)".to_string(),
            13,
            ParseErrorReason::SizeLimit,
            "parseGo append group",
        ),
        (
            "(a{64}){64}|b|c".to_string(),
            13,
            ParseErrorReason::SizeLimit,
            "parseGo bar size",
        ),
        (
            "a".repeat(4097),
            4096,
            ParseErrorReason::SizeLimit,
            "appendAtom char",
        ),
        (
            long_escape,
            4096,
            ParseErrorReason::SizeLimit,
            "appendAtom escape",
        ),
        (
            long_class,
            4096,
            ParseErrorReason::SizeLimit,
            "appendAtom class",
        ),
        (
            long_dot,
            4096,
            ParseErrorReason::SizeLimit,
            "appendAtom dot",
        ),
        (
            "*".to_string(),
            0,
            ParseErrorReason::Malformed,
            "parseGo malformed star",
        ),
        (
            "+".to_string(),
            0,
            ParseErrorReason::Malformed,
            "parseGo malformed plus",
        ),
        (
            "?".to_string(),
            0,
            ParseErrorReason::Malformed,
            "parseGo malformed question",
        ),
        (
            "{".to_string(),
            0,
            ParseErrorReason::Malformed,
            "parseGo malformed brace",
        ),
        (
            "}".to_string(),
            0,
            ParseErrorReason::Malformed,
            "parseGo malformed close brace",
        ),
        (
            "]".to_string(),
            0,
            ParseErrorReason::Malformed,
            "parseGo malformed close class",
        ),
        (
            "^a".to_string(),
            0,
            ParseErrorReason::OutsideDialect,
            "parseGo caret",
        ),
        (
            "a$".to_string(),
            1,
            ParseErrorReason::OutsideDialect,
            "parseGo dollar",
        ),
        (
            "(".to_string(),
            1,
            ParseErrorReason::Malformed,
            "parseGo unclosed paren",
        ),
        (
            "(a{64}){64}|b".to_string(),
            13,
            ParseErrorReason::SizeLimit,
            "parseGo end size",
        ),
    ];
    for (pattern, position, reason, label) in &cases {
        let error = parse_err(&mut arena, pattern);
        assert_eq!(
            error.position, *position,
            "position for {label}: {pattern:?}"
        );
        assert_eq!(error.reason, *reason, "reason for {label}: {pattern:?}");
    }
}

#[test]
fn normalization_and_print_roundtrip() {
    let mut arena = RegexArena::new();
    for pattern in [
        "", "a|b|a", "()", "(a|b)c", "a{0}", "a{1}", "a{2,3}", "[a-c]+", "[^a]", "a**",
    ] {
        if let Ok(raw) = parse(&mut arena, pattern) {
            let normalized = arena.normalize(raw);
            let printed = print_regex(&arena, normalized);
            let reparsed = parse_ok(&mut arena, &printed);
            let renormalized = arena.normalize(reparsed);
            assert_eq!(
                renormalized, normalized,
                "roundtrip for {pattern:?} printed {printed:?}"
            );
        }
    }
    let a = parse_ok(&mut arena, "a");
    let empty = arena.empty();
    let alt = arena.intern_alt(vec![a, empty, a]);
    let normalized = arena.normalize(alt);
    assert_eq!(
        arena.node(normalized),
        Some(&RegexNode::CharClass(vec![(97, 97)]))
    );
    let concat = arena.intern_concat(vec![arena.epsilon(), normalized]);
    let normalized = arena.normalize(concat);
    assert_eq!(
        arena.node(normalized),
        Some(&RegexNode::CharClass(vec![(97, 97)]))
    );
}

#[test]
fn matching_handles_special_characters_and_repeats() {
    let mut arena = RegexArena::new();
    let dot = parse_ok(&mut arena, ".");
    assert!(matches_string(&mut arena, dot, "\0"));
    assert!(!matches_string(&mut arena, dot, "\n"));
    let emoji = parse_ok(&mut arena, "\\u{1F600}");
    assert!(matches_string(&mut arena, emoji, "😀"));
    let newline = parse_ok(&mut arena, "\\n");
    assert!(matches_string(&mut arena, newline, "\n"));
    let optional = parse_ok(&mut arena, "(a?){2,3}");
    assert!(matches_string(&mut arena, optional, ""));
    assert!(matches_string(&mut arena, optional, "aaa"));
    assert!(!matches_string(&mut arena, optional, "aaaa"));
    assert!(!matches_string(&mut arena, optional, "ab"));
    let surrogate_range = parse_ok(&mut arena, "[\\u{D7FF}-\\u{E000}]");
    assert!(matches_string(&mut arena, surrogate_range, "\u{D7FF}"));
    assert!(matches_string(&mut arena, surrogate_range, "\u{E000}"));
    let empty_class = parse_ok(&mut arena, "[^\\u{0}-\\u{D7FF}\\u{E000}-\\u{10FFFF}]");
    assert!(arena.node(empty_class) == Some(&RegexNode::Empty));
    assert!(!matches_string(&mut arena, empty_class, "a"));
}

#[test]
fn length_and_character_bounds() {
    let mut arena = RegexArena::new();
    let empty = arena.empty();
    let epsilon = arena.epsilon();
    assert_eq!(length_bounds(&arena, empty), None);
    assert_eq!(
        length_bounds(&arena, epsilon),
        Some(LengthBounds {
            lower: 0,
            upper: Some(0)
        })
    );
    let empty_star = arena.intern_repeat(empty, 0, None);
    assert_eq!(
        length_bounds(&arena, empty_star),
        Some(LengthBounds {
            lower: 0,
            upper: Some(0)
        })
    );
    let empty_plus = arena.intern_repeat(empty, 1, None);
    assert_eq!(length_bounds(&arena, empty_plus), None);
    let sha = parse_ok(&mut arena, "[0-9a-f]{64}");
    assert_eq!(
        length_bounds(&arena, sha),
        Some(LengthBounds {
            lower: 64,
            upper: Some(64)
        })
    );
    let optional = parse_ok(&mut arena, "(a?){2,3}");
    assert_eq!(
        length_bounds(&arena, optional),
        Some(LengthBounds {
            lower: 0,
            upper: Some(3)
        })
    );
    let a = parse_ok(&mut arena, "a");
    let once = arena.intern_repeat(a, u32::MAX, None);
    let twice = arena.intern_repeat(once, u32::MAX, None);
    let huge = arena.intern_repeat(twice, u32::MAX, None);
    assert_eq!(length_bounds(&arena, huge), None);
    let class = parse_ok(&mut arena, "[a-c]");
    assert!(chars_within(&arena, class, 'a', 'c'));
    assert!(!chars_within(&arena, class, 'b', 'c'));
    assert!(chars_within(&arena, epsilon, 'z', 'a'));
    assert!(chars_within(&arena, empty, 'z', 'a'));
    for (pattern, expected) in [
        ("[a-c]", Some(('a', 'c'))),
        ("[0-9a-f]{64}", Some(('0', 'f'))),
        ("[あ-ん]{2}", Some(('あ', 'ん'))),
        ("[a-zあ-ん]{2}", Some(('a', 'ん'))),
        ("[\\u{D7FF}-\\u{E000}]", Some(('\u{D7FF}', '\u{E000}'))),
        ("a|b", Some(('a', 'b'))),
        ("", Some(('a', 'a'))),
    ] {
        let id = parse_ok(&mut arena, pattern);
        assert_eq!(
            char_bounds(&arena, id),
            expected,
            "char bounds for {pattern:?}"
        );
        if let Some((lo, hi)) = char_bounds(&arena, id) {
            assert!(
                chars_within(&arena, id, lo, hi),
                "chars_within for {pattern:?} with {lo:?}..={hi:?}"
            );
        }
    }
    assert_eq!(char_bounds(&arena, empty), Some(('a', 'a')));
    assert!(chars_within(&arena, empty, 'a', 'a'));

    // 生成したパターンの範囲でも、返した最小と最大の範囲に全ての文字が収まる。
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        state
    };
    let pieces = [
        "a",
        "b",
        "[a-c]",
        "[0-9a-f]",
        "[あ-ん]",
        "[^a-c]",
        ".",
        "a?",
        "(a|b)+",
        "a{2,3}",
    ];
    for _ in 0..200 {
        let count = (next() % 4) as usize + 1;
        let mut pattern = String::new();
        for _ in 0..count {
            let piece = pieces[(next() % pieces.len() as u64) as usize];
            pattern.push_str(piece);
        }
        if let Ok(id) = parse(&mut arena, &pattern) {
            let (lo, hi) = char_bounds(&arena, id).expect("generated char bounds");
            assert!(
                chars_within(&arena, id, lo, hi),
                "generated chars_within for {pattern:?} with {lo:?}..={hi:?}"
            );
        }
    }
}

#[test]
fn derivative_table_respects_the_limit() {
    let mut arena = RegexArena::new();
    let pattern = parse_ok(&mut arena, "[a-c]{2}");
    assert!(matches_string(&mut arena, pattern, "ab"));
    assert!(!matches_string(&mut arena, pattern, "ad"));
    let mut runtime = RuntimeArena::new();
    let start = initial_state_for(&mut arena, pattern, &mut runtime);
    assert!(!runtime.nullable_state(&start));
    let mut cached = RuntimeTable::with_limit(&runtime, &start, 1000);
    assert_eq!(cached.limit(), 1000);
    let class_a = cached.class_index('a');
    let mut state = cached.state_derivative(&mut runtime, &start, class_a);
    assert!(cached.entries() > 0);
    assert!(cached.entries() <= 1000);
    let class_b = cached.class_index('b');
    state = cached.state_derivative(&mut runtime, &state, class_b);
    assert!(runtime.nullable_state(&state));
    assert!(cached.entries() <= 1000);
    let mut limited = RuntimeTable::with_limit(&runtime, &start, 1);
    assert_eq!(limited.limit(), 1);
    let limited_state = limited.state_derivative(&mut runtime, &start, limited.class_index('a'));
    assert!(!limited_state.is_empty());
    assert!(limited.entries() <= 1);
    let mut zero = RuntimeTable::with_limit(&runtime, &start, 0);
    let start_again = initial_state_for(&mut arena, pattern, &mut runtime);
    state = zero.state_derivative(&mut runtime, &start_again, zero.class_index('a'));
    state = zero.state_derivative(&mut runtime, &state, zero.class_index('b'));
    assert!(runtime.nullable_state(&state));
    assert_eq!(zero.entries(), 0);
}

#[test]
fn size_limit_concat_runs_on_a_small_stack() {
    let handle = std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            let mut arena = RegexArena::new();
            let text = "a".repeat(4096);
            for pattern in ["a".repeat(4096), "a?".repeat(4096)] {
                let parsed = parse(&mut arena, &pattern).expect("pattern should parse");
                let normalized = arena.normalize(parsed);
                assert!(matches_string(&mut arena, normalized, &text));
            }
        })
        .expect("thread should start");
    handle.join().expect("thread should finish");
}

#[test]
fn shared_nodes_and_expanded_step_count() {
    let mut arena = RegexArena::new();
    let a = parse_ok(&mut arena, "a");
    let pair = arena.intern_concat(vec![a, a]);
    let first = arena.intern_concat(vec![pair, pair]);
    let before = arena.len();
    let second = arena.intern_concat(vec![pair, pair]);
    assert_eq!(first, second);
    assert_eq!(arena.len(), before);
    // pair の展開は 3 節（連結 + a + a）、全体は 1 + 3 + 3 = 7 節。
    assert_eq!(arena.expanded_nodes(first, 10), Some(7));
    assert_eq!(arena.expanded_nodes(first, 7), Some(7));
    assert_eq!(arena.expanded_nodes(first, 6), None);
    assert_eq!(arena.state_expanded_nodes(&[first], &[a], 8), Some(8));
    assert_eq!(arena.state_expanded_nodes(&[first], &[a], 7), None);
}

#[test]
fn witness_generation_and_corruption() {
    let mut arena = RegexArena::new();
    let a = parse_ok(&mut arena, "a");
    let aa = parse_ok(&mut arena, "aa");
    let start = initial_state(&mut arena, &[aa], &[aa]);
    let witness = inclusion_witness(&mut arena, &[aa], &[aa], 20);
    assert!(check_witness(&mut arena, &[aa], &[aa], &witness));
    assert!(witness.iter().any(|state| state == &start));
    let short = inclusion_witness(&mut arena, &[a], &[a], 20);
    assert!(check_witness(&mut arena, &[a], &[a], &short));
    let mut no_first = short.clone();
    no_first.remove(0);
    assert!(!check_witness(&mut arena, &[a], &[a], &no_first));
    let mut dropped = witness.clone();
    dropped.pop();
    assert!(!check_witness(&mut arena, &[aa], &[aa], &dropped));
    let mut bad_state = short.clone();
    bad_state.push(RegexState {
        pos: vec![arena.epsilon()],
        neg: Vec::new(),
    });
    assert!(!check_witness(&mut arena, &[a], &[a], &bad_state));
    let mut shifted = short.clone();
    let b = parse_ok(&mut arena, "b");
    if let Some(state) = shifted.get_mut(1) {
        state.pos = vec![b];
    }
    assert!(!check_witness(&mut arena, &[a], &[a], &shifted));
    let self_sha = parse_ok(&mut arena, "[0-9a-f]{64}");
    let witness = inclusion_witness(&mut arena, &[self_sha], &[self_sha], 100);
    assert!(check_witness(
        &mut arena,
        &[self_sha],
        &[self_sha],
        &witness
    ));
    let prefix = parse_ok(&mut arena, "[0-9a-f]+");
    let witness = inclusion_witness(&mut arena, &[prefix], &[self_sha], 200);
    assert!(!check_witness(&mut arena, &[prefix], &[self_sha], &witness));
}

fn all_strings(alphabet: &[char], max_len: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut frontier = vec![String::new()];
    for _ in 0..max_len {
        let mut next = Vec::new();
        for prefix in &frontier {
            for &c in alphabet {
                let mut text = prefix.clone();
                text.push(c);
                next.push(text);
            }
        }
        out.extend(next.iter().cloned());
        frontier = next;
    }
    out
}

fn one_char_variants(pattern: &str, alphabet: &[char]) -> Vec<String> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut variants = Vec::new();
    for (index, original) in chars.iter().enumerate() {
        if !alphabet.contains(original) {
            continue;
        }
        for &replacement in alphabet {
            if replacement == *original {
                continue;
            }
            let mut copy = chars.clone();
            copy[index] = replacement;
            variants.push(copy.into_iter().collect());
        }
    }
    variants
}

#[test]
fn inclusion_statement_has_no_short_counterexample() {
    let bases = [
        "a",
        "b",
        "a+",
        "a*b",
        "a+b",
        "a?b",
        "[a-z]+",
        "[a-c]+",
        "[0-9a-f]{2}",
        "(a|b)*a",
        "(a|b)+a",
        "(ab|ba)+",
        "[a-z0-9-]+",
        "a{2,3}",
        "[^a]+",
        ".",
        "a.c",
        "[a-c]+d",
        "a(b|c)*",
    ];
    let alphabet = ['a', 'b', '0', '1'];
    let strings = all_strings(&alphabet, 4);
    let mut pairs = 0usize;
    let mut inclusions = 0usize;
    let mut arena = RegexArena::new();
    for base in bases {
        for variant in one_char_variants(base, &alphabet) {
            for (left, right) in [(base, variant.as_str()), (variant.as_str(), base)] {
                let Ok(pos_id) = parse(&mut arena, left) else {
                    continue;
                };
                let Ok(neg_id) = parse(&mut arena, right) else {
                    continue;
                };
                let witness = inclusion_witness(&mut arena, &[pos_id], &[neg_id], 100);
                if check_witness(&mut arena, &[pos_id], &[neg_id], &witness) {
                    inclusions += 1;
                    for text in &strings {
                        let matches_pos = matches_string(&mut arena, pos_id, text);
                        let matches_neg = matches_string(&mut arena, neg_id, text);
                        assert!(
                            !(matches_pos && !matches_neg),
                            "counterexample {text:?} for {left:?} <= {right:?}"
                        );
                    }
                }
                pairs += 1;
            }
        }
    }
    assert!(pairs > 100);
    assert!(inclusions > 0);
    println!(
        "inclusion_bruteforce pairs={pairs} inclusions={inclusions} strings={}",
        strings.len()
    );
}

#[test]
fn regex_crate_agrees_on_shared_dialect() {
    let patterns = [
        "",
        "a",
        "ab",
        "a*",
        "a+",
        "a?",
        "a{2,5}",
        "(a|b)+",
        "(a|b)*a",
        "[a-z]+",
        "[0-9a-f]{64}",
        "[^a-c]",
        "[a-z0-9-]+",
        "[-a]",
        "[a-]",
        "[--]",
        "[a&b]",
        "a&&b",
        r"\u{1F600}",
        r"\n",
        "\x00",
        ".",
        ".{1,5}",
        "[\u{D7FF}-\u{E000}]",
        "(a?){2,3}",
        "a|b|ab",
        "(a|)(b|)",
        "[a-z][a-z0-9-]*",
    ];
    let targets = [
        "",
        "a",
        "ab",
        "0",
        "\n",
        "\x00",
        "😀",
        "\u{D7FF}",
        "\u{E000}",
        "abcdef0123456789",
        "aaa",
        "~",
        "&",
        "e",
        "i",
        "c",
        "-",
    ];
    let mut arena = RegexArena::new();
    for pattern in patterns {
        let id = parse(&mut arena, pattern).expect("pattern should parse");
        let compiled = regex::Regex::new(&format!("\\A(?:{})\\z", pattern))
            .expect("regex crate should accept the shared form");
        for target in targets {
            let ours = matches_string(&mut arena, id, target);
            let theirs = compiled.is_match(target);
            assert_eq!(ours, theirs, "pattern {pattern:?} target {target:?}");
        }
    }
}

#[test]
fn runtime_shares_concat_tails() {
    let mut arena = RegexArena::new();
    let pattern = "a?".repeat(1000);
    let id = parse(&mut arena, &pattern).expect("pattern should parse");
    let mut runtime = RuntimeArena::new();
    let state = initial_state_for(&mut arena, id, &mut runtime);
    assert!(!state.is_empty());
    assert!(runtime.len() < 1200, "runtime nodes {}", runtime.len());
    assert!(matches_string(&mut arena, id, "a"));
    assert!(matches_string(&mut arena, id, "aa"));
    assert!(!matches_string(&mut arena, id, "b"));
}

#[test]
fn witness_format_and_state_normalization() {
    let mut arena = RegexArena::new();
    let a = parse_ok(&mut arena, "a");
    let state = RegexState {
        pos: vec![a, a],
        neg: vec![arena.empty(), a],
    };
    let normalized = normalize_state(&mut arena, &state);
    assert_eq!(normalized.pos.len(), 1);
    assert_eq!(normalized.neg.len(), 1);
    assert!(!state_bad(&arena, &normalized));
    let text = format_witness(&arena, &[normalized]);
    assert!(text.starts_with("1\n"));
    let mut arena2 = RegexArena::new();
    let aa = parse_ok(&mut arena2, "aa");
    let witness = inclusion_witness(&mut arena2, &[aa], &[aa], 20);
    let text = format_witness(&arena2, &witness);
    let expected = format!("{}", witness.len());
    assert_eq!(text.lines().next(), Some(expected.as_str()));
}

#[test]
fn derivative_shapes_match_lean_examples() {
    let mut arena = RegexArena::new();
    // P = (ab|ac)d、Q = (b|c)d。
    // derivAux 'a' (concat [alt [concat [a, b], concat [a, c]], d])
    //   = alt [concat [alt [alt [concat [epsilon, b]], alt [concat [epsilon, c]]], d]]
    // 正規化で内側の選択が alt [b, c] に平らになり、外の一つだけの選択が外れる。
    let cases = [
        ("(ab|ac)d", "(b|c)d"),
        // P = (a|ab)c、Q = (|b)c。
        // 内側は alt [epsilon, alt [concat [epsilon, b]]] から alt [epsilon, b] になる。
        ("(a|ab)c", "(|b)c"),
        // P = a*b、Q = a*b。
        // 候補は concat [concat [epsilon, a*], b] と、a* が空列を受けるので
        // concat [empty]。後者は empty になり選択から落ちる。
        ("a*b", "a*b"),
        // P = a(b|c)、Q = b|c。
        // concat [epsilon, alt [b, c]] の正規化は alt [b, c]。
        ("a(b|c)", "b|c"),
        // P = a{2,3}、Q = a{1,2}。
        // concat [epsilon, repeat a 1 (some 2)] の正規化は repeat a 1 (some 2)。
        ("a{2,3}", "a{1,2}"),
        // P = (ab|a)b、Q = (|b)b。
        // 内側の導関数は alt [alt [concat [epsilon, b]], epsilon] から alt [epsilon, b] になる。
        ("(ab|a)b", "(|b)b"),
    ];
    for (pattern, expected) in cases {
        let source = parse_ok(&mut arena, pattern);
        let derived = arena.deriv('a', source);
        let expected_id = parse_ok(&mut arena, expected);
        let normalized = arena.normalize(expected_id);
        assert_eq!(
            derived, normalized,
            "deriv 'a' of {pattern:?} should be {expected:?}"
        );
    }
}

#[test]
fn deriv_repeated_agrees_with_matches_string() {
    let patterns = [
        "",
        "a",
        "ab",
        "a*",
        "a+",
        "a?",
        "a{2,5}",
        "(a|b)+",
        "(a|b)*a",
        "[a-z]+",
        "[0-9a-f]{64}",
        "[^a-c]",
        "[a-z0-9-]+",
        "[-a]",
        "[a-]",
        "[--]",
        "[a&b]",
        "a&&b",
        r"\u{1F600}",
        r"\n",
        "\x00",
        ".",
        ".{1,5}",
        "[\u{D7FF}-\u{E000}]",
        "(a?){2,3}",
        "a|b|ab",
        "(a|)(b|)",
        "[a-z][a-z0-9-]*",
    ];
    let targets = [
        "",
        "a",
        "ab",
        "0",
        "\n",
        "\x00",
        "😀",
        "\u{D7FF}",
        "\u{E000}",
        "abcdef0123456789",
        "aaa",
        "~",
        "&",
        "e",
        "i",
        "c",
        "-",
    ];
    let mut arena = RegexArena::new();
    for pattern in patterns {
        let id = parse_ok(&mut arena, pattern);
        let start = arena.normalize(id);
        for target in targets {
            let mut current = start;
            for c in target.chars() {
                current = arena.deriv(c, current);
            }
            let by_deriv = arena.nullable(current);
            let by_runtime = matches_string(&mut arena, id, target);
            assert_eq!(
                by_deriv, by_runtime,
                "pattern {pattern:?} target {target:?}"
            );
        }
    }
}

#[test]
fn inclusion_witness_matches_lean_derivative_shapes() {
    let mut arena = RegexArena::new();
    for (left, right) in [
        ("(ab|ac)d", "a(b|c)d"),
        ("a(b|c)d", "(ab|ac)d"),
        ("(a|ab)c", "[a-c]+"),
    ] {
        let pos = parse_ok(&mut arena, left);
        let neg = parse_ok(&mut arena, right);
        let witness = inclusion_witness(&mut arena, &[pos], &[neg], 200);
        assert!(
            check_witness(&mut arena, &[pos], &[neg], &witness),
            "witness for {left:?} <= {right:?}"
        );
    }
}
