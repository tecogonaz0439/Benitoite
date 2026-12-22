#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Instant;

use super::nfa::{Inst, Nfa, Runner, expanded_size};
use super::parser::parse;
use super::runtime::{matches_string, matches_string_work, matches_string_work_limited};
use super::syntax::{
    HIGH_SCALAR_MIN, LOW_SCALAR_MAX, RegexArena, RegexId, RegexNode, SCALAR_MAX, normalize_ranges,
    partition_from_ranges,
};

const UNARY: [&str; 7] = ["*", "+", "?", "{0}", "{0,2}", "{1,2}", "{2,}"];

/// 葉・単項・二項の数で数えた大きさが `max` 以下の全ての構文木を、括弧で包んだパターンの文字列にする。
fn enumerate_patterns(leaves: &[&str], max: usize) -> Vec<String> {
    let mut by_size: Vec<Vec<String>> = vec![Vec::new(); max + 1];
    if max == 0 {
        return Vec::new();
    }
    by_size[1] = leaves.iter().map(|leaf| (*leaf).to_string()).collect();
    for size in 2..=max {
        let mut out = Vec::new();
        for inner in &by_size[size - 1] {
            for op in UNARY {
                out.push(format!("({inner}){op}"));
            }
        }
        for left_size in 1..size - 1 {
            let right_size = size - 1 - left_size;
            for left in &by_size[left_size] {
                for right in &by_size[right_size] {
                    out.push(format!("({left}{right})"));
                    out.push(format!("({left}|{right})"));
                }
            }
        }
        by_size[size] = out;
    }
    by_size.into_iter().flatten().collect()
}

/// 導関数を一文字ずつ当てる。同じ式と文字の組は一度だけ計算する。
fn deriv_memo(
    arena: &mut RegexArena,
    memo: &mut HashMap<(RegexId, char), RegexId>,
    id: RegexId,
    c: char,
) -> RegexId {
    if let Some(&found) = memo.get(&(id, c)) {
        return found;
    }
    let derived = arena.deriv(c, id);
    memo.insert((id, c), derived);
    derived
}

fn deriv_matches(
    arena: &mut RegexArena,
    memo: &mut HashMap<(RegexId, char), RegexId>,
    parsed: RegexId,
    text: &str,
) -> bool {
    let mut current = arena.normalize(parsed);
    for c in text.chars() {
        current = deriv_memo(arena, memo, current, c);
    }
    arena.nullable(current)
}

/// `alphabet` の上の長さ `max_len` 以下の全ての文字列を、導関数の結果とともに辿る。
fn deriv_over_strings(
    arena: &mut RegexArena,
    memo: &mut HashMap<(RegexId, char), RegexId>,
    start: RegexId,
    alphabet: &[char],
    max_len: usize,
    out: &mut Vec<(String, bool)>,
) {
    let mut stack: Vec<(String, RegexId)> = vec![(String::new(), start)];
    while let Some((text, id)) = stack.pop() {
        out.push((text.clone(), arena.nullable(id)));
        if text.chars().count() == max_len {
            continue;
        }
        for &c in alphabet {
            let next = deriv_memo(arena, memo, id, c);
            let mut longer = text.clone();
            longer.push(c);
            stack.push((longer, next));
        }
    }
}

#[test]
fn nfa_agrees_with_derivatives_on_all_short_strings() {
    let began = Instant::now();
    let patterns = enumerate_patterns(&["a", "b", "[ab]", ".", ""], 4);
    let alphabet = ['a', 'b', 'c'];
    let mut arena = RegexArena::new();
    let mut memo = HashMap::new();
    let mut pairs: u64 = 0;
    let mut checked_patterns: u64 = 0;
    let mut results = Vec::new();
    for pattern in &patterns {
        let parsed =
            parse(&mut arena, pattern).unwrap_or_else(|e| panic!("generated {pattern:?}: {e:?}"));
        checked_patterns += 1;
        let start = arena.normalize(parsed);
        results.clear();
        deriv_over_strings(&mut arena, &mut memo, start, &alphabet, 6, &mut results);
        for (text, by_deriv) in &results {
            let by_nfa = matches_string(&mut arena, parsed, text);
            assert_eq!(*by_deriv, by_nfa, "pattern {pattern:?} text {text:?}");
            pairs += 1;
        }
    }
    println!(
        "nfa_vs_deriv patterns={checked_patterns} generated={} pairs={pairs} seconds={:.2}",
        patterns.len(),
        began.elapsed().as_secs_f64()
    );
    // 長さ 0〜6 の文字列は 1 + 3 + … + 3^6 = 1,093 個。
    assert_eq!(checked_patterns, 3_100);
    assert_eq!(pairs, 3_100 * 1_093);
}

fn nested(depth: usize, leaf: &str, op: &str) -> String {
    let mut pattern = leaf.to_string();
    for _ in 0..depth {
        pattern = format!("({pattern}){op}");
    }
    pattern
}

fn r_k(k: usize) -> String {
    let mut pattern = "(a?b)*".to_string();
    for _ in 1..k {
        pattern = format!("({pattern}b)*");
    }
    pattern
}

/// `\u{E000}` から一つおきの `count` 個の文字の集まりの中身。
fn sparse_class_body(count: u32) -> String {
    let mut body = String::new();
    for index in 0..count {
        let value = 0xE000 + 2 * index;
        body.push(char::from_u32(value).expect("scalar"));
    }
    body
}

fn escaped(value: u32) -> String {
    format!("\\u{{{value:x}}}")
}

/// `(X_1 d_1 | … | X_8 d_8)*`。`X_i` は 0〜255 のうち i 番目のビットが 1 の文字の集まり。
fn venn_pattern() -> (String, Vec<String>) {
    let mut branches = Vec::new();
    for bit in 0..8u32 {
        let mut class = String::from("[");
        for value in 0..256u32 {
            if value & (1 << bit) != 0 {
                class.push_str(&escaped(value));
            }
        }
        class.push(']');
        branches.push(format!("{class}{}", escaped(0x1000 + bit)));
    }
    let pattern = format!("({})*", branches.join("|"));
    let mut texts = Vec::new();
    let mut text = String::new();
    for value in 1..256u32 {
        let bit = value.trailing_zeros();
        text.push(char::from_u32(value).expect("scalar"));
        text.push(char::from_u32(0x1000 + bit).expect("scalar"));
    }
    texts.push(text.clone());
    text.push('x');
    texts.push(text);
    (pattern, texts)
}

fn pseudo_random_ab(length: usize) -> String {
    let mut seed: u64 = 0x2026_1221;
    let mut text = String::with_capacity(length);
    for _ in 0..length {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        text.push(if (seed >> 33) & 1 == 0 { 'a' } else { 'b' });
    }
    text
}

fn boundary_lengths(m: usize, n: usize) -> Vec<usize> {
    let mut lengths = vec![
        0,
        m.saturating_sub(1),
        m,
        m + 1,
        n.saturating_sub(1),
        n,
        n + 1,
    ];
    lengths.sort_unstable();
    lengths.dedup();
    lengths
}

/// 繰り返しの回数の境の形と、境の長さの `a` の並び。
fn repeat_boundary_cases() -> Vec<(String, Vec<String>)> {
    let forms: [(&str, usize, usize); 8] = [
        ("a{0}", 0, 0),
        ("(a{1000}){0}", 0, 0),
        ("a{1000}", 1000, 1000),
        ("a{500,1000}", 500, 1000),
        ("a{1000,}", 1000, 1001),
        ("(a{2,3}){1000}", 2000, 3000),
        ("(a?){500,1000}", 0, 1000),
        ("(|a){0,500}", 0, 500),
    ];
    forms
        .iter()
        .map(|(pattern, m, n)| {
            let texts = boundary_lengths(*m, *n)
                .into_iter()
                .map(|length| "a".repeat(length))
                .collect();
            ((*pattern).to_string(), texts)
        })
        .collect()
}

/// 空遷移の輪・空の選択肢・空の言語・特別な文字の形と文字列。
fn loop_and_special_cases() -> Vec<(String, Vec<String>)> {
    let patterns = [
        "(|)*",
        "(|)+",
        "(a*)*",
        "(a?|b?)*",
        r"([^\u{0}-\u{d7ff}\u{e000}-\u{10ffff}])*",
        "a|",
        "|a",
        ".",
    ];
    let texts: Vec<String> = [
        "",
        "a",
        "\n",
        "\r",
        "\u{0}",
        "\u{d7ff}",
        "\u{e000}",
        "\u{10ffff}",
        "ab",
        "ba",
        "aa",
    ]
    .iter()
    .map(|text| (*text).to_string())
    .collect();
    patterns
        .iter()
        .map(|pattern| ((*pattern).to_string(), texts.clone()))
        .collect()
}

fn assert_work_bounds(arena: &mut RegexArena, pattern: &str, texts: &[String]) -> usize {
    let id = parse(arena, pattern).unwrap_or_else(|error| panic!("{pattern:?}: {error}"));
    let size = expanded_size(arena, id);
    let nfa = Nfa::compile(arena, id);
    let instructions = nfa.len() as u64;
    assert!(
        instructions < 4 * size,
        "pattern {pattern:?}: {instructions} instructions for size {size}"
    );
    let compile_work = nfa.compile_work();
    for text in texts {
        let chars = text.chars().count() as u64;
        let work = matches_string_work(arena, id, text);
        assert!(
            work.nodes <= compile_work + instructions + (chars + 1) * instructions,
            "pattern {pattern:?}: work {} for {chars} characters and {instructions} instructions",
            work.nodes
        );
    }
    nfa.len()
}

#[test]
fn nfa_instruction_and_work_bounds() {
    let mut arena = RegexArena::new();
    // R_k。
    for k in [10, 30, 60, 99] {
        let pattern = r_k(k);
        let texts = vec!["b".repeat(300), format!("{}c", "b".repeat(300))];
        assert_work_bounds(&mut arena, &pattern, &texts);
    }
    // 大きさの上限の空になりうる連鎖。
    let chain = format!("({})*", "a?".repeat(4096));
    let half = format!("({})({})", "a?".repeat(2048), "a".repeat(2048));
    let texts = vec![
        "a".repeat(2048),
        format!("{}b", "a".repeat(2047)),
        "a".repeat(3000),
    ];
    assert_work_bounds(&mut arena, &chain, &texts);
    assert_work_bounds(&mut arena, &half, &texts);
    // 深さ 100 の係数 1 の繰り返し。
    let texts = vec![
        String::new(),
        "a".repeat(200),
        format!("{}b", "a".repeat(200)),
    ];
    let star = nested(100, "a", "*");
    assert!(assert_work_bounds(&mut arena, &star, &texts) <= 3);
    let star_row = star.repeat(4096);
    assert_work_bounds(&mut arena, &star_row, &texts);
    let plus = nested(100, "a", "{1,}");
    assert!(assert_work_bounds(&mut arena, &plus, &texts) <= 3);
    assert_work_bounds(&mut arena, "(a*){0,1000}", &texts);
    assert_work_bounds(&mut arena, "(a+){500,1000}", &texts);
    // 区間 65,536 の集まり。
    let body = sparse_class_body(65_536);
    let first = '\u{E000}';
    let last = char::from_u32(0xE000 + 2 * 65_535).expect("scalar");
    let texts = vec![
        first.to_string().repeat(200),
        last.to_string().repeat(200),
        "\u{E001}".to_string(),
        format!("{first}{last}").repeat(100),
    ];
    assert_work_bounds(&mut arena, &format!("[{body}]+"), &texts);
    assert_work_bounds(&mut arena, &format!("[{body}]{{1000}}"), &texts);
    assert_work_bounds(&mut arena, &format!("[^{body}]+"), &texts);
    // 交わりが 2^8 通りの集まり。
    let (venn, texts) = venn_pattern();
    assert_work_bounds(&mut arena, &venn, &texts);
    // 決定的にすると指数の状態になる形。
    let texts = vec![pseudo_random_ab(2000)];
    assert_work_bounds(&mut arena, "(a|b)*a(a|b){1000}", &texts);
    // 境の回数と空遷移の輪。
    for (pattern, texts) in repeat_boundary_cases()
        .into_iter()
        .chain(loop_and_special_cases())
    {
        assert_work_bounds(&mut arena, &pattern, &texts);
    }
}

#[test]
fn nfa_agrees_with_derivatives_on_boundary_forms() {
    let mut arena = RegexArena::new();
    let mut memo = HashMap::new();
    for (pattern, texts) in repeat_boundary_cases()
        .into_iter()
        .chain(loop_and_special_cases())
    {
        let parsed = parse(&mut arena, &pattern).expect("pattern should parse");
        for text in &texts {
            let by_deriv = deriv_matches(&mut arena, &mut memo, parsed, text);
            let by_nfa = matches_string(&mut arena, parsed, text);
            assert_eq!(
                by_deriv,
                by_nfa,
                "pattern {pattern:?} text of {} characters",
                text.chars().count()
            );
        }
    }
}

/// パターンに現れる区間で分けた区画の代表の文字。区画がスカラー値の全体を覆うことを確かめる。
fn representatives(arena: &RegexArena, id: RegexId) -> Vec<char> {
    let partition = partition_from_ranges(&arena.range_list(id));
    let mut expected_low: u32 = 0;
    let mut covered_low = false;
    let mut expected_high: u32 = HIGH_SCALAR_MIN;
    let mut covered_high = false;
    for &(lo, hi) in &partition {
        if hi <= LOW_SCALAR_MAX {
            assert_eq!(lo, expected_low, "partition gap below the surrogates");
            expected_low = hi + 1;
            covered_low = hi == LOW_SCALAR_MAX;
        } else {
            assert!(HIGH_SCALAR_MIN <= lo, "partition crosses the surrogates");
            assert_eq!(lo, expected_high, "partition gap above the surrogates");
            expected_high = hi + 1;
            covered_high = hi == SCALAR_MAX;
        }
    }
    assert!(
        covered_low && covered_high,
        "partition does not cover the scalars"
    );
    // 区画の下端と上端、ASCII の表と区間の列の境、サロゲートの前後と最大のスカラー値。
    let mut alphabet: Vec<char> = partition
        .iter()
        .flat_map(|&(lo, hi)| [lo, hi])
        .chain([
            0,
            0x3F,
            0x40,
            0x7F,
            0x80,
            LOW_SCALAR_MAX,
            HIGH_SCALAR_MIN,
            SCALAR_MAX,
        ])
        .map(|value| char::from_u32(value).expect("scalar"))
        .collect();
    alphabet.sort_unstable();
    alphabet.dedup();
    alphabet
}

fn sorted(states: &[u32]) -> Vec<u32> {
    let mut states = states.to_vec();
    states.sort_unstable();
    states
}

const PAIR_LIMIT: usize = 100_000;

/// 導関数の側と NFA の側のオートマトンの組を幅優先で辿り、訪れた組の数を返す。
fn check_equivalence(
    arena: &mut RegexArena,
    memo: &mut HashMap<(RegexId, char), RegexId>,
    pattern: &str,
    parsed: RegexId,
) -> usize {
    let alphabet = representatives(arena, parsed);
    let start = arena.normalize(parsed);
    let nfa = Nfa::compile(arena, parsed);
    let mut runner = Runner::new(&nfa);
    let mut first = Vec::new();
    runner.start(&mut first);
    let first = sorted(&first);
    let mut seen: HashSet<(RegexId, Vec<u32>)> = HashSet::new();
    let mut queue: VecDeque<(RegexId, Vec<u32>, String)> = VecDeque::new();
    seen.insert((start, first.clone()));
    queue.push_back((start, first, String::new()));
    let mut next = Vec::new();
    while let Some((deriv_state, nfa_state, path)) = queue.pop_front() {
        let deriv_accepts = arena.nullable(deriv_state);
        let nfa_accepts = runner.accepts(&nfa_state);
        assert_eq!(
            deriv_accepts, nfa_accepts,
            "pattern {pattern:?}: counterexample {path:?} (derivative {deriv_accepts}, NFA {nfa_accepts})"
        );
        for &c in &alphabet {
            let deriv_next = deriv_memo(arena, memo, deriv_state, c);
            runner.step(&nfa_state, c, &mut next);
            let nfa_next = sorted(&next);
            if seen.insert((deriv_next, nfa_next.clone())) {
                assert!(
                    seen.len() <= PAIR_LIMIT,
                    "pattern {pattern:?}: more than {PAIR_LIMIT} pairs"
                );
                let mut longer = path.clone();
                longer.push(c);
                queue.push_back((deriv_next, nfa_next, longer));
            }
        }
    }
    seen.len()
}

#[test]
fn nfa_and_derivative_automata_accept_the_same_language() {
    let began = Instant::now();
    let patterns = enumerate_patterns(&["a", "b", "[ab]", "[^a]", ".", ""], 5);
    let mut arena = RegexArena::new();
    let mut memo = HashMap::new();
    let mut checked: u64 = 0;
    let mut max_pairs: usize = 0;
    let mut total_pairs: u64 = 0;
    for pattern in &patterns {
        let parsed =
            parse(&mut arena, pattern).unwrap_or_else(|e| panic!("generated {pattern:?}: {e:?}"));
        let pairs = check_equivalence(&mut arena, &mut memo, pattern, parsed);
        checked += 1;
        max_pairs = max_pairs.max(pairs);
        total_pairs += pairs as u64;
    }
    println!(
        "nfa_equivalence patterns={checked} generated={} max_pairs={max_pairs} total_pairs={total_pairs} seconds={:.2}",
        patterns.len(),
        began.elapsed().as_secs_f64()
    );
    assert_eq!(checked, 41_286);
}

/// `alphabet` の上の長さ 0〜`max_len` の全ての文字列。
fn all_strings(alphabet: &[char], max_len: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut layer = vec![String::new()];
    for _ in 0..max_len {
        let mut longer = Vec::new();
        for text in &layer {
            for &c in alphabet {
                let mut next = text.clone();
                next.push(c);
                longer.push(next);
            }
        }
        out.extend(longer.iter().cloned());
        layer = longer;
    }
    out
}

/// 命令の数が `4 * size - 1` 以下で、一致が導関数の側と同じであることを確かめ、NFA を返す。
fn assert_agrees(
    arena: &mut RegexArena,
    memo: &mut HashMap<(RegexId, char), RegexId>,
    label: &str,
    id: RegexId,
    texts: &[String],
) -> Nfa {
    let size = expanded_size(arena, id);
    let nfa = Nfa::compile(arena, id);
    let instructions = nfa.len() as u64;
    assert!(
        instructions < 4 * size,
        "{label}: {instructions} instructions for size {size}"
    );
    for text in texts {
        let by_deriv = deriv_matches(arena, memo, id, text);
        let by_nfa = matches_string(arena, id, text);
        assert_eq!(
            by_deriv,
            by_nfa,
            "{label}: text of {} characters {:?}",
            text.chars().count(),
            text.chars().take(8).collect::<String>()
        );
    }
    nfa
}

const DEAD: &str = r"[^\u{0}-\u{D7FF}\u{E000}-\u{10FFFF}]";

#[test]
fn nfa_one_part_concat_does_not_hide_a_repeat() {
    let mut arena = RegexArena::new();
    let mut memo = HashMap::new();
    let a = arena.intern_char_class(vec![(97, 97)]);
    let inner = arena.intern_repeat(a, 0, None);
    let wrapper = arena.intern_concat(vec![inner]);
    let outer = arena.intern_repeat(wrapper, 0, None);
    let alt = arena.intern_alt(vec![inner]);
    let outer_alt = arena.intern_repeat(alt, 1, None);
    let texts = all_strings(&['a', 'c'], 5);
    for (label, id) in [("(concat(a*))*", outer), ("(alt(a*))+", outer_alt)] {
        assert_eq!(expanded_size(&arena, id), 1, "{label}");
        let nfa = assert_agrees(&mut arena, &mut memo, label, id, &texts);
        assert!(nfa.len() <= 3, "{label}: {} instructions", nfa.len());
    }
}

#[test]
fn nfa_agrees_with_derivatives_on_edge_forms() {
    let mut arena = RegexArena::new();
    let mut memo = HashMap::new();
    let small = all_strings(&['a', 'c'], 5);
    let patterns = [
        // 恒等の繰り返し。
        "((a*){1})+".to_string(),
        "((a+){1,1})?".to_string(),
        // 空の言語の組み合わせ。
        format!("{DEAD}+"),
        format!("{DEAD}?"),
        format!("({DEAD}{{2,}})*"),
        format!("({DEAD}|a){{2,3}}"),
        // 回数に穴のある形。
        "(a{2})?".to_string(),
        "(a{3,4}){1,2}".to_string(),
        // 空列の大きな展開。
        "(()()){1000}".to_string(),
    ];
    for pattern in &patterns {
        let id = parse(&mut arena, pattern).unwrap_or_else(|e| panic!("{pattern:?}: {e:?}"));
        assert_agrees(&mut arena, &mut memo, pattern, id, &small);
    }
    // 空列だけの展開でも、作る仕事を 1,000 以上数える。
    let id = parse(&mut arena, "(()()){1000}").unwrap();
    let work = matches_string_work(&mut arena, id, "");
    assert!(work.matched);
    assert!(work.nodes >= 1_000, "work {}", work.nodes);

    // 上限の等号: P0 = a*、P(k+1) = (Pk|Pk)*。
    let mut p = "a*".to_string();
    for _ in 0..12 {
        p = format!("({p}|{p})*");
    }
    let id = parse(&mut arena, &p).unwrap_or_else(|e| panic!("P12: {e:?}"));
    assert_eq!(expanded_size(&arena, id), 4_096);
    let mut texts = small.clone();
    texts.push("a".repeat(100));
    texts.push(format!("{}c", "a".repeat(100)));
    let nfa = assert_agrees(&mut arena, &mut memo, "P12", id, &texts);
    assert_eq!(nfa.len(), 16_383);
    assert!(matches_string(&mut arena, id, &"a".repeat(100)));

    // 深い入れ子: p0 = a、p(i+1) = (p(i)|b)*c を 99 段。
    let mut deep = "a".to_string();
    for _ in 0..99 {
        deep = format!("({deep}|b)*c");
    }
    let id = parse(&mut arena, &deep).unwrap_or_else(|e| panic!("deep: {e:?}"));
    let texts = all_strings(&['a', 'b', 'c'], 5);
    assert_agrees(&mut arena, &mut memo, "deep", id, &texts);
    let accepted = format!("a{}", "c".repeat(99));
    assert!(matches_string(&mut arena, id, &accepted));
    assert!(!matches_string(
        &mut arena,
        id,
        &accepted[..accepted.len() - 1]
    ));
}

#[test]
fn nfa_agrees_with_derivatives_on_ascii_edges() {
    let mut arena = RegexArena::new();
    let mut memo = HashMap::new();
    let alphabet = ['\u{3F}', '\u{40}', '\u{7F}', '\u{80}', 'c'];
    let texts = all_strings(&alphabet, 4);
    let patterns = [
        "[?-@]",
        r"[\u{7F}-\u{80}]",
        r"[^\u{7F}]",
        r"[^?-@]",
        r"[\u{3F}\u{80}]+",
        r"[\u{40}-\u{7F}]*",
        r"[\u{0}-\u{7F}]*",
        r"[\u{80}-\u{10FFFF}]*",
        r"([?\u{7F}]|[@\u{80}])*c",
        ".*",
    ];
    for pattern in patterns {
        let id = parse(&mut arena, pattern).unwrap_or_else(|e| panic!("{pattern:?}: {e:?}"));
        assert_agrees(&mut arena, &mut memo, pattern, id, &texts);
    }
}

#[test]
fn nfa_runner_survives_generation_overflow() {
    let mut arena = RegexArena::new();
    let mut memo = HashMap::new();
    let texts = all_strings(&['a', 'b', 'c'], 5);
    for pattern in ["(a|b)*ab", "(a?b?){2,3}c?", "((a|)(b|))*", "a{2}b+"] {
        let id = parse(&mut arena, pattern).unwrap_or_else(|e| panic!("{pattern:?}: {e:?}"));
        let nfa = Nfa::compile(&arena, id);
        for text in &texts {
            let expected = deriv_matches(&mut arena, &mut memo, id, text);
            let mut runner = Runner::new(&nfa);
            runner.set_generation(u32::MAX - 1);
            let mut current = Vec::new();
            let mut next = Vec::new();
            runner.start(&mut current);
            for c in text.chars() {
                runner.step(&current, c, &mut next);
                std::mem::swap(&mut current, &mut next);
            }
            assert_eq!(
                runner.accepts(&current),
                expected,
                "pattern {pattern:?} text {text:?}"
            );
        }
    }
}

#[test]
fn nfa_large_class_matches_its_ranges() {
    let mut arena = RegexArena::new();
    let body = sparse_class_body(65_536);
    let first = '\u{E000}'.to_string();
    let last = char::from_u32(0xE000 + 2 * 65_535)
        .expect("scalar")
        .to_string();
    let positive = parse(&mut arena, &format!("[{body}]")).unwrap();
    assert!(matches_string(&mut arena, positive, &first));
    assert!(matches_string(&mut arena, positive, &last));
    assert!(!matches_string(&mut arena, positive, "\u{E001}"));
    assert!(!matches_string(&mut arena, positive, "a"));
    let negative = parse(&mut arena, &format!("[^{body}]")).unwrap();
    assert!(!matches_string(&mut arena, negative, &first));
    assert!(!matches_string(&mut arena, negative, &last));
    assert!(matches_string(&mut arena, negative, "\u{E001}"));
    assert!(matches_string(&mut arena, negative, "a"));
}

#[test]
fn nfa_limited_work_agrees_with_unlimited() {
    let mut arena = RegexArena::new();
    let cases: [(&str, &str); 8] = [
        ("a", ""),
        ("a", "a"),
        ("a{1000}", ""),
        ("a{0,1000}", ""),
        ("(()()){1000}", ""),
        ("(a|b)*a(a|b){20}", "abababababababababababababab"),
        ("(a?b)*c", "ababbbabc"),
        ("x*", "xxxxy"),
    ];
    for (pattern, text) in cases {
        let id = parse(&mut arena, pattern).unwrap();
        let work = matches_string_work(&mut arena, id, text);
        assert_eq!(
            matches_string_work_limited(&mut arena, id, text, u64::MAX),
            Some(work),
            "{pattern:?}"
        );
        assert_eq!(
            matches_string_work_limited(&mut arena, id, text, work.nodes),
            Some(work),
            "{pattern:?}"
        );
        assert_eq!(
            matches_string_work_limited(&mut arena, id, text, work.nodes - 1),
            None,
            "{pattern:?}"
        );
        assert_eq!(
            matches_string_work_limited(&mut arena, id, text, 0),
            None,
            "{pattern:?}"
        );
    }
}

#[test]
fn nfa_work_values_are_fixed() {
    let mut arena = RegexArena::new();
    // 作る仕事 + 命令の数 + 訪れた状態の数。例えば `a` と `""` は、作る仕事 3（節を作る呼出し 1、
    // 節の形 1、集まりの区間 1）、命令 2（文字の集まりと受理）、最初の閉包の状態 1 の和 6。
    let cases: [(&str, &str, bool, u64); 5] = [
        ("a", "", false, 6),
        ("a", "a", true, 7),
        ("a{1000}", "", false, 2_006),
        ("a{0,1000}", "", true, 3_008),
        ("((((((a*)*)*)*)*)*)*", "", true, 17),
    ];
    let mut expected = Vec::new();
    let mut actual = Vec::new();
    for (pattern, text, matched, nodes) in cases {
        let id = parse(&mut arena, pattern).unwrap();
        let work = matches_string_work(&mut arena, id, text);
        expected.push((pattern, text, matched, nodes));
        actual.push((pattern, text, work.matched, work.nodes));
    }
    assert_eq!(actual, expected);
}

#[test]
fn parser_sizes_of_empty_parts() {
    // `(X)` の後に `a` を k 個並べて解析できる最大の k から、解析器の大きさを 4,096 − k と読む。
    fn parser_size(pattern: &str) -> u64 {
        let fits = |k: usize| {
            let mut arena = RegexArena::new();
            parse(&mut arena, &format!("({pattern}){}", "a".repeat(k))).is_ok()
        };
        let (mut lo, mut hi) = (0usize, 4_096usize);
        assert!(fits(lo), "{pattern:?}");
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            if fits(mid) { lo = mid } else { hi = mid - 1 }
        }
        4_096 - lo as u64
    }
    let mut arena = RegexArena::new();
    for (pattern, size) in [("", 1), ("()", 1), ("a|", 2), ("(|)", 2), ("|||", 4)] {
        assert_eq!(parser_size(pattern), size, "{pattern:?}");
        let id = parse(&mut arena, pattern).unwrap();
        assert_eq!(expanded_size(&arena, id), size, "{pattern:?}");
    }
    // 空のパターンそのものも、大きさ 1 として上限に数える。
    assert!(parse(&mut arena, &format!("{}|", "a".repeat(4_095))).is_ok());
    assert!(parse(&mut arena, &format!("{}|", "a".repeat(4_096))).is_err());
}

/// 世代 `generations` の並びで `text` を読む。`Some(g)` の所では、その文字を読む前に世代を `g` にする。
type GenerationSteps = Vec<(char, Option<u32>)>;

fn run_with_generations(nfa: &Nfa, text: &[(char, Option<u32>)]) -> (bool, Vec<u32>) {
    let mut runner = Runner::new(nfa);
    let mut current = Vec::new();
    let mut next = Vec::new();
    runner.start(&mut current);
    for &(c, generation) in text {
        if let Some(generation) = generation {
            runner.set_generation(generation);
        }
        runner.step(&current, c, &mut next);
        std::mem::swap(&mut current, &mut next);
    }
    (runner.accepts(&current), current)
}

#[test]
fn nfa_runner_clears_marks_when_the_generation_wraps() {
    let mut arena = RegexArena::new();
    let mut memo = HashMap::new();
    let wrap = Some(u32::MAX);
    // 世代 1・2 の印を残してから `u32::MAX` にし、次の文字で 1 に折り返させる。
    let cases: [(&str, GenerationSteps); 5] = [
        // 折り返しの後の世代 2 で `c` を読む。集まりの印が残っていれば `c` を `a` と誤る。
        ("a+b", vec![('a', None), ('a', wrap), ('c', None)]),
        ("a+b", vec![('a', None), ('a', wrap), ('b', None)]),
        // 最初の閉包（世代 1）で印を付けた分岐に、折り返しの後の世代 1 で戻る。
        // 状態の印が残っていれば閉包が途中で止まり、`c` を読めない。
        ("(ab)*c", vec![('a', None), ('b', wrap), ('c', None)]),
        // 世代 2 で `a` に当たった集まりを、折り返しの後の世代 2 で `x` について調べる。
        (
            "abac",
            vec![('a', None), ('b', wrap), ('x', None), ('c', None)],
        ),
        (
            "abac",
            vec![('a', None), ('b', wrap), ('a', None), ('c', None)],
        ),
    ];
    let mut results = Vec::new();
    for (pattern, text) in &cases {
        let id = parse(&mut arena, pattern).unwrap();
        let nfa = Nfa::compile(&arena, id);
        let (accepted, states) = run_with_generations(&nfa, text);
        let plain: String = text.iter().map(|(c, _)| *c).collect();
        let expected = deriv_matches(&mut arena, &mut memo, id, &plain);
        assert_eq!(accepted, expected, "pattern {pattern:?} text {plain:?}");
        results.push((accepted, states.is_empty()));
    }
    // `a+b` と `aac` は受理せず、状態の列も空になる。`aab` は受理する。
    assert_eq!(results[0], (false, true));
    assert!(results[1].0);
    assert!(results[2].0);
    assert_eq!(results[3], (false, true));
    assert!(results[4].0);
}

#[test]
fn nfa_compile_stops_at_the_limit() {
    let mut arena = RegexArena::new();
    let id = parse(&mut arena, "a{1000}").unwrap();
    assert!(Nfa::compile_limited(&arena, id, 10).is_none());
    let (exceeded, instructions, work) = Nfa::compile_probe(&arena, id, 10);
    assert!(exceeded);
    assert!(
        instructions as u64 + work <= 11,
        "{instructions} instructions and work {work}"
    );
    assert!(matches_string_work_limited(&mut arena, id, "", 10).is_none());
    // 上限の中では、作った NFA は上限の無いものと同じである。
    let full = Nfa::compile(&arena, id);
    let built = full.compile_work() + full.len() as u64;
    let limited = Nfa::compile_limited(&arena, id, built).expect("within the limit");
    assert_eq!(limited.len(), full.len());
    assert_eq!(limited.compile_work(), full.compile_work());
    assert!(Nfa::compile_limited(&arena, id, built - 1).is_none());
}

#[test]
fn nfa_limited_run_stops_reading_the_text() {
    let mut arena = RegexArena::new();
    let id = parse(&mut arena, "a*").unwrap();
    let mut read: u64 = 0;
    let text = std::iter::repeat('a').inspect(|_| read += 1);
    assert_eq!(super::nfa::run_chars_limited(&arena, id, text, 50), None);
    assert!(read < 50, "read {read} characters");
}

#[test]
fn nfa_agrees_with_derivatives_on_public_trees() {
    let mut arena = RegexArena::new();
    let mut memo = HashMap::new();
    let a = arena.intern_char_class(vec![(97, 97)]);
    let empty_concat = arena.intern_concat(Vec::new());
    let empty_alt = arena.intern_alt(Vec::new());
    let inverted_repeat = arena.intern_repeat(a, 3, Some(1));
    let concat_star = arena.intern_repeat(empty_concat, 0, None);
    let alt_star = arena.intern_repeat(empty_alt, 0, None);
    let concat_many = arena.intern_repeat(empty_concat, 1000, Some(1000));
    let inverted_class = arena.intern_char_class(vec![(98, 97)]);
    let mixed_class = arena.intern_char_class(vec![(97, 97), (300, 200), (0x100, 0x120)]);
    let texts: Vec<String> = ["", "a", "aa", "b", "\u{110}", "\u{150}"]
        .iter()
        .map(|text| (*text).to_string())
        .collect();
    let trees = [
        ("empty concat", empty_concat, Some(true)),
        ("empty alt", empty_alt, Some(false)),
        ("a{3,1}", inverted_repeat, Some(false)),
        ("(empty concat)*", concat_star, Some(true)),
        ("(empty alt)*", alt_star, Some(true)),
        ("(empty concat){1000}", concat_many, Some(true)),
        ("[b-a]", inverted_class, None),
        ("[a\\u{12c}-\\u{c8}\\u{100}-\\u{120}]", mixed_class, None),
    ];
    for (label, id, accepts_empty) in trees {
        assert_agrees(&mut arena, &mut memo, label, id, &texts);
        if let Some(expected) = accepts_empty {
            assert_eq!(matches_string(&mut arena, id, ""), expected, "{label}");
        }
    }
    assert!(!matches_string(&mut arena, inverted_class, "a"));
    assert!(!matches_string(&mut arena, inverted_class, "b"));
    assert!(matches_string(&mut arena, mixed_class, "a"));
    assert!(matches_string(&mut arena, mixed_class, "\u{110}"));
    assert!(!matches_string(&mut arena, mixed_class, "\u{150}"));
}

// ---------------------------------------------------------------------------
// 形式化の NFA の模型と照らすための書き出し。
//
// 環境変数 `BENITOITE_NFA_DUMP` に出力のパスがあるときだけ、構文木ごとに、解析の成否と結果の木、
// 命令の列と入口、各文字の集まりの命令の所属の判定、各文字列の状態の列の移り変わりと受理、最後の
// 一致の値を、行の形で書き出す。形式化の側は同じ構文木と文字列を読み、同じ形を書き出す。二つを
// 比べて、Rust の組み立てと実行が形式化の模型と同じであることを確かめる（設計書 07-04）。
// 期待する結果は保存しない。環境変数が無いときは何もしない。
// ---------------------------------------------------------------------------

/// 構文木の書き出しの形。字句は空白で区切り、括弧も一つの字句にする。
fn dump_tree(arena: &RegexArena, id: RegexId, out: &mut String) {
    match arena.node(id).expect("node of the dumped tree") {
        RegexNode::Empty => out.push_str("emp"),
        RegexNode::Epsilon => out.push_str("eps"),
        RegexNode::CharClass(ranges) => {
            out.push_str("( cls");
            for &(lo, hi) in ranges {
                out.push_str(&format!(" {lo} {hi}"));
            }
            out.push_str(" )");
        }
        RegexNode::Concat(parts) | RegexNode::Alt(parts) => {
            let head = if matches!(arena.node(id), Some(RegexNode::Concat(_))) {
                "( cat"
            } else {
                "( alt"
            };
            out.push_str(head);
            for &part in parts {
                out.push(' ');
                dump_tree(arena, part, out);
            }
            out.push_str(" )");
        }
        RegexNode::Repeat { body, lo, hi } => {
            match hi {
                Some(n) => out.push_str(&format!("( rep {lo} {n} ")),
                None => out.push_str(&format!("( rep {lo} inf ")),
            }
            dump_tree(arena, *body, out);
            out.push_str(" )");
        }
    }
}

fn collect_ranges(arena: &RegexArena, id: RegexId, out: &mut Vec<(u32, u32)>) {
    match arena.node(id).expect("node of the dumped tree") {
        RegexNode::Empty | RegexNode::Epsilon => {}
        RegexNode::CharClass(ranges) => out.extend(ranges.iter().copied()),
        RegexNode::Concat(parts) | RegexNode::Alt(parts) => {
            for &part in parts {
                collect_ranges(arena, part, out);
            }
        }
        RegexNode::Repeat { body, .. } => collect_ranges(arena, *body, out),
    }
}

/// 所属の判定を比べる文字の番号。ASCII の全て、ASCII の印と区間の列の境、UTF-8 の長さの境、
/// サロゲートの前後、最大のスカラー値、構文木の各区間の端とその前後のうち、スカラー値のもの。
fn dump_probes(ranges: &[(u32, u32)]) -> Vec<u32> {
    let mut probes: Vec<u32> = (0..128).collect();
    probes.extend([
        0x80,
        0xFF,
        0x100,
        0x7FF,
        0x800,
        LOW_SCALAR_MAX,
        HIGH_SCALAR_MIN,
        0xFFFF,
        0x10000,
        SCALAR_MAX,
    ]);
    for &(lo, hi) in ranges {
        for end in [lo, hi] {
            for value in [end.checked_sub(1), Some(end), end.checked_add(1)]
                .into_iter()
                .flatten()
            {
                probes.push(value);
            }
        }
    }
    probes.retain(|&value| char::from_u32(value).is_some());
    probes.sort_unstable();
    probes.dedup();
    probes
}

fn dump_numbers(values: &[u32]) -> String {
    if values.is_empty() {
        return "-".to_string();
    }
    values
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn dump_scalars(text: &str) -> String {
    let values: Vec<u32> = text.chars().map(u32::from).collect();
    dump_numbers(&values)
}

/// 一つの構文木の命令・所属・実行を書き出す。`pattern` はパターンから解析した木のときに渡し、
/// 解析を通した全体一致（`matches_pattern`）も書く。
fn dump_compiled(
    arena: &mut RegexArena,
    id: RegexId,
    pattern: Option<&str>,
    texts: &[String],
    out: &mut String,
) {
    let nfa = Nfa::compile(arena, id);
    let insts = nfa.insts();
    out.push_str(&format!("nfa start {} size {}\n", nfa.entry(), insts.len()));
    for (index, inst) in insts.iter().enumerate() {
        match inst {
            Inst::Match => out.push_str(&format!("inst {index} M\n")),
            Inst::Class { next, .. } => out.push_str(&format!("inst {index} C {next}\n")),
            Inst::Split { first, second } => {
                out.push_str(&format!("inst {index} S {first} {second}\n"));
            }
        }
    }
    let mut ranges = Vec::new();
    collect_ranges(arena, id, &mut ranges);
    let probes = dump_probes(&ranges);
    out.push_str(&format!("probes {}\n", dump_numbers(&probes)));
    for (index, inst) in insts.iter().enumerate() {
        if let Inst::Class { class, .. } = inst {
            let bits: String = probes
                .iter()
                .map(|&value| {
                    let c = char::from_u32(value).expect("scalar probe");
                    if nfa.class_contains(*class, c) {
                        '1'
                    } else {
                        '0'
                    }
                })
                .collect();
            out.push_str(&format!("cls {index} {bits}\n"));
        }
    }
    for text in texts {
        out.push_str(&format!("text {}\n", dump_scalars(text)));
        let mut runner = Runner::new(&nfa);
        let mut current = Vec::new();
        let mut next = Vec::new();
        runner.start(&mut current);
        let accepted = u8::from(runner.accepts(&current));
        out.push_str(&format!("st 0 {} {accepted}\n", dump_numbers(&current)));
        // 実行と同じく、状態の列が空になったら残りを読まず、書き出しもそこで止める。
        for (read, c) in text.chars().enumerate() {
            if current.is_empty() {
                break;
            }
            runner.step(&current, c, &mut next);
            std::mem::swap(&mut current, &mut next);
            let accepted = u8::from(runner.accepts(&current));
            out.push_str(&format!(
                "st {} {} {accepted}\n",
                read + 1,
                dump_numbers(&current)
            ));
        }
        let matched = u8::from(matches_string(arena, id, text));
        out.push_str(&format!("final {matched}\n"));
        if let Some(pattern) = pattern {
            let by_pattern = u8::from(super::matches_pattern(arena, pattern, text));
            out.push_str(&format!("pfinal {by_pattern}\n"));
        }
    }
}

fn dump_pattern_case(
    arena: &mut RegexArena,
    number: usize,
    pattern: &str,
    texts: &[String],
    out: &mut String,
) {
    out.push_str(&format!(
        "case {number} pattern {}\n",
        dump_scalars(pattern)
    ));
    match parse(arena, pattern) {
        Ok(id) => {
            let mut tree = String::new();
            dump_tree(arena, id, &mut tree);
            out.push_str(&format!("parse ok {tree}\n"));
            dump_compiled(arena, id, Some(pattern), texts, out);
        }
        Err(_) => {
            out.push_str("parse fail\n");
            for text in texts {
                out.push_str(&format!("text {}\n", dump_scalars(text)));
                let by_pattern = u8::from(super::matches_pattern(arena, pattern, text));
                out.push_str(&format!("pfinal {by_pattern}\n"));
            }
        }
    }
}

fn dump_tree_case(
    arena: &mut RegexArena,
    number: usize,
    id: RegexId,
    texts: &[String],
    out: &mut String,
) {
    let mut tree = String::new();
    dump_tree(arena, id, &mut tree);
    out.push_str(&format!("case {number} tree {tree}\n"));
    dump_compiled(arena, id, None, texts, out);
}

/// 葉と単項と二項で、葉の数と演算の数の和が `max` 以下の全ての構文木を、解析器を通さずに作る。
fn enumerate_trees(arena: &mut RegexArena, leaves: &[RegexId], max: usize) -> Vec<RegexId> {
    // 単項: 繰り返し（`*`・`+`・`?`・`{0}`・`{1}`・`{0,2}`・`{1,2}`・`{2,}`・逆さの `{3,1}`）と、
    // 部品が一つの連結と選択。
    let repeats: [(u32, Option<u32>); 9] = [
        (0, None),
        (1, None),
        (0, Some(1)),
        (0, Some(0)),
        (1, Some(1)),
        (0, Some(2)),
        (1, Some(2)),
        (2, None),
        (3, Some(1)),
    ];
    let mut by_size: Vec<Vec<RegexId>> = vec![Vec::new(); max + 1];
    if max == 0 {
        return Vec::new();
    }
    by_size[1] = leaves.to_vec();
    for size in 2..=max {
        let mut out = Vec::new();
        let inner_list = by_size[size - 1].clone();
        for inner in inner_list {
            for (lo, hi) in repeats {
                out.push(arena.intern_repeat(inner, lo, hi));
            }
            out.push(arena.intern_concat(vec![inner]));
            out.push(arena.intern_alt(vec![inner]));
        }
        for left_size in 1..size - 1 {
            let right_size = size - 1 - left_size;
            let lefts = by_size[left_size].clone();
            let rights = by_size[right_size].clone();
            for &left in &lefts {
                for &right in &rights {
                    out.push(arena.intern_concat(vec![left, right]));
                    out.push(arena.intern_alt(vec![left, right]));
                }
            }
        }
        by_size[size] = out;
    }
    by_size.into_iter().flatten().collect()
}

/// 境の形のパターン。量指定子の畳み込みと展開、空遷移の閉路、空の選択肢、文字の集まりの端、
/// 解析に失敗する形。
const DUMP_BOUNDARY_PATTERNS: [&str; 48] = [
    "a{3,5}",
    "(a{2,3}){3}",
    "((x{0,2}){0,3})*",
    "(|)*",
    "(|)+",
    "(((a)*){1,}){0,1}",
    "(a*)*",
    "((a+)+)+",
    "(((a){1,}){1,}){1,}",
    "(a?|b?)*",
    "(a|)+",
    "(a{0})*",
    "(a{2}){2,3}",
    "(a{2,3}){2}",
    "(a?){2,4}",
    "(|a){0,5}",
    "(a+){2,3}",
    "(a{0,2})+",
    "(a{0,2}){1,2}",
    "((a){1}){1}",
    "((a*){1})+",
    "((a+){1,1})?",
    "(a{2})?",
    "(a{3,4}){1,2}",
    "(()()){10}",
    "a{0}",
    "(a{3}){0}",
    "a{3,}",
    "(ab){2,}",
    "a|",
    "|a",
    "(|)",
    "",
    ".",
    "[^a]",
    r"[\u{7f}-\u{80}]",
    r"[^\u{7F}]",
    r"[\u{80}-\u{10FFFF}]*",
    r"[\u{d7ff}-\u{e000}]",
    r"[^\u{0}-\u{d7ff}\u{e000}-\u{10ffff}]*",
    r"([?\u{7F}]|[@\u{80}])*c",
    "((a|b)*c|b)*c",
    // 空列を受理する選択を含む繰り返しの入れ子、空列を受理する連結と選択が同じ閉包に現れる形、
    // 畳める繰り返しと畳めない繰り返しの組み合わせ。
    "((a|)*)*",
    "((a?b?)|c?)*",
    "((a{2})?){2,3}",
    "a**",
    "a{2,1}",
    "(",
];

/// 非 ASCII の離れた区間を 3・5・8 個持つ文字の集まり（正規化の後も 3・5・8 個残る）、5 個の区間の順を
/// 崩したもの、重なりを含むもの。8 個の例の `(0xFFF0, 0xFFFE)` と `(0x10000, 0x10010)` は、隣り合うと
/// 正規化で一つになるので、U+FFFF を空けている。
const DUMP_SPARSE_CLASSES: [&[(u32, u32)]; 5] = [
    &[(0x100, 0x110), (0x200, 0x210), (0x300, 0x310)],
    &[
        (0x100, 0x110),
        (0x200, 0x210),
        (0x300, 0x310),
        (0x400, 0x410),
        (0x500, 0x510),
    ],
    &[
        (0x100, 0x110),
        (0x800, 0x810),
        (0x3000, 0x3010),
        (0xD7F0, 0xD7FF),
        (0xE000, 0xE010),
        (0xFFF0, 0xFFFE),
        (0x10000, 0x10010),
        (0x10FFF0, 0x10FFFF),
    ],
    &[
        (0x300, 0x310),
        (0x100, 0x110),
        (0x500, 0x510),
        (0x200, 0x210),
        (0x400, 0x410),
    ],
    &[
        (0x100, 0x118),
        (0x110, 0x120),
        (0x300, 0x310),
        (0x305, 0x30A),
        (0x500, 0x510),
    ],
];

#[test]
fn nfa_dump_sparse_classes_keep_their_ranges() {
    // 離れた区間の三つの例は、正規化の後も区間の数が 3・5・8 のまま残る（二分探索が扱う区間の列の長さ）。
    let lengths: Vec<usize> = DUMP_SPARSE_CLASSES
        .iter()
        .take(3)
        .map(|ranges| normalize_ranges(ranges).len())
        .collect();
    assert_eq!(lengths, vec![3, 5, 8]);
}

/// 文字の集まりの区間の端とその前後の一文字の文字列を、`texts` に足す（スカラー値のものだけ）。
fn dump_class_texts(texts: &[String], ranges: &[(u32, u32)]) -> Vec<String> {
    let mut out = texts.to_vec();
    for &(lo, hi) in ranges {
        for value in [lo.checked_sub(1), Some(lo), Some(hi), hi.checked_add(1)]
            .into_iter()
            .flatten()
        {
            if let Some(c) = char::from_u32(value) {
                let text = c.to_string();
                if !out.contains(&text) {
                    out.push(text);
                }
            }
        }
    }
    out
}

/// 文字列の全体: {a, b, c} の上の長さ 3 以下と、繰り返しの回数の境の長い `a` の列と特別な文字。
fn dump_texts() -> Vec<String> {
    let mut texts = all_strings(&['a', 'b', 'c'], 3);
    for length in 4..=7 {
        texts.push("a".repeat(length));
    }
    texts.extend(
        [
            "abab",
            "ababab",
            "\n",
            "\u{0}",
            "\u{7f}",
            "\u{80}",
            "\u{d7ff}",
            "\u{e000}",
            "\u{10ffff}",
            "ab\n",
            "xxxxx",
        ]
        .iter()
        .map(|text| (*text).to_string()),
    );
    texts
}

#[test]
fn nfa_dump_for_formal_comparison() {
    let Some(path) = std::env::var_os("BENITOITE_NFA_DUMP") else {
        return;
    };
    let max_pattern: usize = std::env::var("BENITOITE_NFA_DUMP_PATTERN_SIZE")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(4);
    let max_tree: usize = std::env::var("BENITOITE_NFA_DUMP_TREE_SIZE")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(3);
    let texts = dump_texts();
    let mut arena = RegexArena::new();
    let mut out = String::new();
    let mut number = 0usize;

    // 一: パターンの文字列。両方の解析器を通す。
    let patterns = enumerate_patterns(&["a", "b", "[ab]", "[^a]", ".", ""], max_pattern);
    for pattern in patterns
        .iter()
        .map(String::as_str)
        .chain(DUMP_BOUNDARY_PATTERNS)
    {
        dump_pattern_case(&mut arena, number, pattern, &texts, &mut out);
        number += 1;
    }
    let mut hex_texts = texts.clone();
    hex_texts.push("0a".repeat(32));
    hex_texts.push("0a".repeat(31));
    hex_texts.push(format!("{}0g", "0a".repeat(31)));
    dump_pattern_case(&mut arena, number, "[0-9a-f]{64}", &hex_texts, &mut out);
    number += 1;
    // 長い繰り返しは、`a` の 0・1・999〜1001 回に、パターンごとの受理の境の長さを足す。
    let long_patterns: [(&str, &[usize]); 4] = [
        ("a{1000}", &[]),
        ("a{998,}", &[997, 998]),
        ("(a{2,3}){300}", &[599, 600, 900, 901]),
        ("(a?){50,100}", &[99, 100, 101]),
    ];
    for (pattern, edges) in long_patterns {
        let mut lengths = vec![0, 1];
        lengths.extend_from_slice(edges);
        lengths.extend([999, 1000, 1001]);
        let long_texts: Vec<String> = lengths.iter().map(|&length| "a".repeat(length)).collect();
        dump_pattern_case(&mut arena, number, pattern, &long_texts, &mut out);
        number += 1;
    }

    // 二: 解析器を通さずに作る木。解析器が作らない形（空の言語、部品の無い・一つの連結と選択、
    // 逆さの区間と繰り返し、サロゲートだけの区間）を葉と演算に含める。
    let a = arena.intern_char_class(vec![(97, 97)]);
    let b = arena.intern_char_class(vec![(98, 98)]);
    let empty = arena.empty();
    let epsilon = arena.epsilon();
    let empty_concat = arena.intern_concat(Vec::new());
    let empty_alt = arena.intern_alt(Vec::new());
    let inverted_b = arena.intern_char_class(vec![(98, 98), (98, 96)]);
    let surrogates = arena.intern_char_class(vec![(0xD800, 0xDFFF)]);
    let ascii_edge = arena.intern_char_class(vec![(0x7F, 0x80)]);
    let leaves = [
        a,
        b,
        empty,
        epsilon,
        empty_concat,
        empty_alt,
        inverted_b,
        surrogates,
        ascii_edge,
    ];
    for id in enumerate_trees(&mut arena, &leaves, max_tree) {
        dump_tree_case(&mut arena, number, id, &texts, &mut out);
        number += 1;
    }
    let mixed = arena.intern_char_class(vec![(97, 97), (300, 200), (0x100, 0x120)]);
    let crossing = arena.intern_char_class(vec![(0xD000, 0xE100)]);
    let beyond = arena.intern_char_class(vec![(0x10FFFF, 0x200000), (0x110000, 0x120000)]);
    let unsorted = arena.intern_char_class(vec![(99, 100), (97, 97), (98, 98), (97, 99)]);
    let all = arena.intern_char_class(vec![(0, 0x10FFFF)]);
    let three_alt = arena.intern_alt(vec![a, b, a]);
    let three_concat = arena.intern_concat(vec![a, epsilon, b]);
    let extra = [
        mixed,
        crossing,
        beyond,
        unsorted,
        all,
        three_alt,
        three_concat,
        arena.intern_repeat(a, 1, Some(0)),
        arena.intern_repeat(empty_concat, 1000, Some(1000)),
        arena.intern_repeat(empty_alt, 2, None),
        arena.intern_repeat(three_alt, 2, Some(4)),
        arena.intern_repeat(three_concat, 0, None),
    ];
    for id in extra {
        dump_tree_case(&mut arena, number, id, &texts, &mut out);
        number += 1;
    }
    // 一部品の連結と選択を挟んだ繰り返しの畳み込み（`nfa_one_part_concat_does_not_hide_a_repeat`
    // と同じ木）。
    let a_star = arena.intern_repeat(a, 0, None);
    let concat_a_star = arena.intern_concat(vec![a_star]);
    let alt_a_star = arena.intern_alt(vec![a_star]);
    let folded = [
        arena.intern_repeat(concat_a_star, 0, None),
        arena.intern_repeat(alt_a_star, 1, None),
    ];
    for id in folded {
        dump_tree_case(&mut arena, number, id, &texts, &mut out);
        number += 1;
    }
    // 非 ASCII の離れた区間を 3・5・8 個持つ文字の集まり、順を崩したもの、重なりを含むもの。
    // 区間の二分探索が全ての区間を調べることを、区間の端とその前後の一文字の文字列でも確かめる。
    for ranges in DUMP_SPARSE_CLASSES {
        let ranges = ranges.to_vec();
        let class_texts = dump_class_texts(&texts, &ranges);
        let id = arena.intern_char_class(ranges);
        dump_tree_case(&mut arena, number, id, &class_texts, &mut out);
        number += 1;
    }
    std::fs::write(&path, out).expect("write the dump");
    println!("nfa_dump cases={number}");
}
