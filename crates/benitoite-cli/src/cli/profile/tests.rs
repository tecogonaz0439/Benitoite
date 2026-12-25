// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

// 関門: 二段目の並べ方（枠・列・`summary` の順）と、折り畳んだ列の逃がし・合算・空のファイルを、手で組んだ
// 中間の形で確かめる（設計書 06-01「Run profile」「Folded stacks」、07-03「Profiler testing」）。

use super::*;

fn frame(
    name: &str,
    kind: ProfileFrameKind,
    source: Option<usize>,
    line: Option<u32>,
) -> PartFrame {
    PartFrame {
        name: name.into(),
        kind,
        source: source.map(|position| (position, format!("t0:s{position}"))),
        line,
        omitted: None,
    }
}

fn part(frames: Vec<PartFrame>, stacks: Vec<(Vec<u32>, Vec<Option<u32>>, u64)>) -> ProfilePart {
    ProfilePart {
        frames,
        test: None,
        stacks: stacks
            .into_iter()
            .map(|(frames, lines, weight)| PartStack {
                frames,
                lines,
                weight,
            })
            .collect(),
        alloc_stacks: Vec::new(),
        alloc_samples: 0,
        count: 0,
        taken: 0,
        late: 0,
        frames_read: 0,
        truncated_stacks: 0,
        waits: Vec::new(),
        externals: Vec::new(),
        operations: Vec::new(),
        wall_nanos: 0,
        gc_nanos: 0,
        idle_nanos: 0,
        external_nanos: 0,
        collections: 0,
        allocated_bytes: 0,
    }
}

#[test]
fn frames_stacks_and_summary_follow_the_profile_order() {
    // 中間の形の枠の順はわざと 06-01 の順と違える。
    let frames = vec![
        frame("List.sort", ProfileFrameKind::Builtin, None, None),
        frame("main", ProfileFrameKind::Function, Some(1), Some(1)),
        frame("b", ProfileFrameKind::Function, Some(0), Some(9)),
        frame("a", ProfileFrameKind::Function, Some(0), Some(9)),
        frame("a", ProfileFrameKind::Lambda, Some(0), Some(9)),
        frame("<gc>", ProfileFrameKind::Gc, None, None),
    ];
    let stacks = vec![
        (vec![1, 2], vec![Some(3), Some(10)], 2),
        (vec![1, 2, 0], vec![Some(3), Some(10), None], 5),
        (vec![1], vec![Some(3)], 2),
        (vec![1, 3], vec![Some(3), None], 2),
        (vec![1, 3], vec![Some(3), Some(10)], 2),
        (vec![1, 4, 5], vec![Some(4), Some(11), None], 1),
    ];
    let merged = merge(&[part(frames, stacks)]);
    let names: Vec<(&str, ProfileFrameKind)> = merged
        .frames
        .iter()
        .map(|f| (f.name.as_str(), f.kind))
        .collect();
    // ソースの順（無いものは後）、行、名前の符号位置、種類の順。
    assert_eq!(
        names,
        [
            ("a", ProfileFrameKind::Function),
            ("a", ProfileFrameKind::Lambda),
            ("b", ProfileFrameKind::Function),
            ("main", ProfileFrameKind::Function),
            ("<gc>", ProfileFrameKind::Gc),
            ("List.sort", ProfileFrameKind::Builtin),
        ]
    );
    // 重みの降順、同じ重みは列の順（添字ごと、真の接頭辞が先、行は null が先）。
    let rows: Vec<(Vec<u32>, Vec<Option<u32>>, u64)> = merged
        .stacks
        .iter()
        .map(|s| (s.frames.clone(), s.lines.clone(), s.weight))
        .collect();
    assert_eq!(
        rows,
        [
            (vec![3, 2, 5], vec![Some(3), Some(10), None], 5),
            (vec![3], vec![Some(3)], 2),
            (vec![3, 0], vec![Some(3), None], 2),
            (vec![3, 0], vec![Some(3), Some(10)], 2),
            (vec![3, 2], vec![Some(3), Some(10)], 2),
            (vec![3, 1, 4], vec![Some(4), Some(11), None], 1),
        ]
    );
    let summary = summary(&merged);
    // `self` の降順、同じなら `total` の降順、続けて枠の昇順。
    assert_eq!(
        summary,
        [
            json!({"frame": 5, "self": 5, "total": 5}),
            json!({"frame": 0, "self": 4, "total": 4}),
            json!({"frame": 3, "self": 2, "total": 14}),
            json!({"frame": 2, "self": 2, "total": 7}),
            json!({"frame": 4, "self": 1, "total": 1}),
        ]
    );
}

#[test]
fn the_same_stack_from_two_parts_is_one_row() {
    let frames = || {
        vec![
            frame("main", ProfileFrameKind::Function, Some(0), Some(1)),
            frame("f", ProfileFrameKind::Function, Some(0), Some(5)),
        ]
    };
    // 二つ目の中間の形では、枠の添字の順が違う。
    let second = vec![
        frame("f", ProfileFrameKind::Function, Some(0), Some(5)),
        frame("main", ProfileFrameKind::Function, Some(0), Some(1)),
    ];
    let merged = merge(&[
        part(frames(), vec![(vec![0, 1], vec![Some(2), Some(6)], 3)]),
        part(second, vec![(vec![1, 0], vec![Some(2), Some(6)], 4)]),
    ]);
    assert_eq!(merged.frames.len(), 2);
    assert_eq!(merged.stacks.len(), 1);
    assert_eq!(merged.stacks[0].weight, 7);
}

#[test]
fn folded_stacks_escape_names_merge_equal_name_sequences_and_can_be_empty() {
    assert_eq!(folded_text(&[]), "");
    assert_eq!(folded_text(&[part(Vec::new(), Vec::new())]), "");
    let frames = vec![
        frame("main", ProfileFrameKind::Function, Some(0), Some(1)),
        frame("a;b", ProfileFrameKind::Function, Some(0), Some(5)),
        // 名前が同じで行の違う二つの枠
        frame("<lambda>", ProfileFrameKind::Lambda, Some(0), Some(7)),
        frame("<lambda>", ProfileFrameKind::Lambda, Some(0), Some(8)),
        frame("bel\u{7}name", ProfileFrameKind::Function, Some(0), Some(9)),
    ];
    let stacks = vec![
        (vec![0, 1], vec![Some(2), Some(6)], 3),
        (vec![0, 2], vec![Some(2), Some(7)], 1),
        (vec![0, 3], vec![Some(3), Some(8)], 2),
        (vec![0, 4], vec![Some(4), Some(10)], 1),
    ];
    let text = folded_text(&[part(frames, stacks)]);
    let bel = escape_terminal_controls("\u{7}");
    assert_ne!(bel, "\u{7}");
    let mut expected = [
        "main;a\\u{3B}b 3\n".to_owned(),
        "main;<lambda> 3\n".to_owned(),
        format!("main;bel{bel}name 1\n"),
    ];
    expected.sort();
    assert_eq!(text, expected.concat());
}

// 関門: 枠の無い列（補助の関数の枠だけが除かれた列）は、折り畳んだ列に書かない。先頭が空白の行 `" 5\n"` を書く
// 退行を捕まえる。ほかの列の行は残り、枠の無い列だけならファイルは空になる。実行のプロファイルの JSON では、
// 同じ列が空の `frames` と `lines` の列として残る（設計書 06-01「Run profile」「Folded stacks」）。
#[test]
fn folded_stacks_omit_stacks_without_frames() {
    let frames = vec![
        frame("main", ProfileFrameKind::Function, Some(0), Some(1)),
        frame("List.length", ProfileFrameKind::Builtin, None, None),
    ];
    let stacks = vec![
        (vec![], vec![], 5),
        (vec![0], vec![Some(2)], 2),
        (vec![0, 1], vec![Some(3), None], 1),
    ];
    assert_eq!(
        folded_text(&[part(frames.clone(), stacks)]),
        "main 2\nmain;List.length 1\n"
    );
    let only_empty = part(frames, vec![(vec![], vec![], 5)]);
    assert_eq!(folded_text(std::slice::from_ref(&only_empty)), "");
    let merged = merge(&[only_empty]);
    assert_eq!(merged.stacks.len(), 1);
    assert!(merged.stacks[0].frames.is_empty());
    assert!(merged.stacks[0].lines.is_empty());
    assert_eq!(merged.stacks[0].weight, 5);
}

fn wait(
    kind: WaitKind,
    frames: Vec<u32>,
    lines: Vec<Option<u32>>,
    count: u64,
    nanos: u64,
) -> PartWait {
    PartWait {
        kind,
        frames,
        lines,
        count,
        nanos,
    }
}

// 待ちの一行の理由・列・数・時間（マイクロ秒）。
type WaitRow = (WaitKind, Vec<u32>, Vec<Option<u32>>, u64, u64);

fn times(calls: u64, nanos: u64, guest_nanos: u64) -> ExternalTimes {
    ExternalTimes {
        calls,
        nanos,
        guest_nanos,
    }
}

// 関門: 二つの中間の形の待ちを、枠の添字を付け替えて理由と列が等しいものを合わせ、書き出す時間（マイクロ秒）の
// 降順、同じなら理由の順、列の順に並べる。外部の関数は名前ごとに合わせ、時間の降順、同じなら名前の順に並べる
// （設計書 06-01「Run profile」の `waits`・`externals`）。
#[test]
fn waits_and_externals_from_two_parts_are_merged_and_ordered() {
    let main = || frame("main", ProfileFrameKind::Function, Some(0), Some(1));
    let f = || frame("f", ProfileFrameKind::Function, Some(0), Some(5));
    let mut first = part(vec![main(), f()], Vec::new());
    first.waits = vec![
        wait(WaitKind::Timer, vec![0], vec![Some(2)], 1, 4_000),
        wait(WaitKind::Lazy, vec![0, 1], vec![Some(2), Some(6)], 1, 5_999),
        wait(
            WaitKind::Worker,
            vec![0, 1],
            vec![Some(2), Some(6)],
            1,
            5_000,
        ),
    ];
    first.externals = vec![
        ("b".into(), times(1, 3_000, 1_000)),
        ("a".into(), times(1, 3_999, 0)),
        ("c".into(), times(1, 9_000, 0)),
    ];
    // 二つ目の中間の形では、枠の添字の順が違う。
    let mut second = part(vec![f(), main()], Vec::new());
    second.waits = vec![
        wait(WaitKind::Timer, vec![1], vec![Some(2)], 2, 4_500),
        wait(WaitKind::Lazy, vec![1], vec![Some(3)], 1, 5_100),
    ];
    second.externals = vec![("b".into(), times(2, 500, 200))];
    let parts = [first, second];
    let merged = merge(&parts);
    let rows: Vec<WaitRow> = merged
        .waits
        .iter()
        .map(|w| {
            (
                w.kind,
                w.frames.clone(),
                w.lines.clone(),
                w.count,
                micros(w.nanos),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (WaitKind::Timer, vec![0], vec![Some(2)], 3, 8),
            (WaitKind::Worker, vec![0, 1], vec![Some(2), Some(6)], 1, 5),
            (WaitKind::Lazy, vec![0], vec![Some(3)], 1, 5),
            (WaitKind::Lazy, vec![0, 1], vec![Some(2), Some(6)], 1, 5),
        ]
    );
    assert_eq!(
        externals_value(&parts),
        [
            json!({"name": "c", "calls": 1, "time": 9, "guestTime": 0}),
            json!({"name": "a", "calls": 1, "time": 3, "guestTime": 0}),
            json!({"name": "b", "calls": 3, "time": 3, "guestTime": 1}),
        ]
    );
}

// 関門: 割当ての標本の列は、時間の標本の列と同じ枠の表を指し、二つの中間の形の同じ列を合わせ、重みの降順に
// 並ぶ。`summary` と折り畳んだ列には入らない（設計書 06-01「Run profile」「Folded stacks」）。
#[test]
fn allocation_stacks_share_frames_and_merge_across_parts() {
    let frames = || {
        vec![
            frame("main", ProfileFrameKind::Function, Some(0), Some(1)),
            frame("List.map", ProfileFrameKind::Builtin, None, None),
        ]
    };
    let mut first = part(frames(), vec![(vec![0], vec![Some(2)], 3)]);
    first.alloc_stacks = vec![
        PartStack {
            frames: vec![0, 1],
            lines: vec![Some(2), None],
            weight: 4,
        },
        PartStack {
            frames: vec![0],
            lines: vec![Some(3)],
            weight: 1,
        },
    ];
    first.alloc_samples = 3;
    let mut second = part(frames(), Vec::new());
    second.alloc_stacks = vec![PartStack {
        frames: vec![0],
        lines: vec![Some(3)],
        weight: 6,
    }];
    second.alloc_samples = 2;
    let merged = merge(&[first.clone(), second.clone()]);
    let rows: Vec<(Vec<u32>, Vec<Option<u32>>, u64)> = merged
        .alloc_stacks
        .iter()
        .map(|s| (s.frames.clone(), s.lines.clone(), s.weight))
        .collect();
    assert_eq!(
        rows,
        [
            (vec![0], vec![Some(3)], 7),
            (vec![0, 1], vec![Some(2), None], 4),
        ]
    );
    assert_eq!(merged.stacks.len(), 1);
    assert_eq!(
        summary(&merged),
        [json!({"frame": 0, "self": 3, "total": 3})]
    );
    assert_eq!(folded_text(&[first, second]), "main 3\n");
}
