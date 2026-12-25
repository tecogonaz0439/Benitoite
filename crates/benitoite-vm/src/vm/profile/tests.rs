// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

// 関門: 列の作り方（区画・起動の履歴・`<task>`・上限の根と葉・`<truncated m>`・根の側の最後の位置・
// `framesRead`）と、名前と行への写し（補助の関数を除くこと、除いた後の同じ列の合算、枠の欄）を、
// 手で組んだ枠の積み重ねで確かめる（設計書 02-08「Profiler sampling」、06-01「Run profile」、07-03「Profiler testing」）。
// 実際の VM の枠の形（節・末尾呼出し・継続・起動）は、VM の統合の試験が確かめる。

use std::rc::Rc;
use std::sync::Arc;

use benitoite_core::base::{BytePos, FileId, Source, SourceKind, SourceTable, Span};
use benitoite_core::bytecode::asm::ProgramBuilder;
use benitoite_core::bytecode::program::{CompiledProgram, ProtoIdx, ProtoOrigin};

use super::*;
use crate::runtime::heap::Slot;
use crate::vm::FrameRecord;
use crate::vm::frame::{CallFrame, Segment, TaskStack};
use crate::vm::state::{SpawnHistory, SpawnNode};

const FILE: FileId = FileId(0);
const MAIN: u32 = 0;
const F: u32 = 1;
const HELPER: u32 = 2;
const LAMBDA: u32 = 3;
const G: u32 = 4;
const CLAUSE: u32 = 5;

// 原型ごとの定義の行。命令は一つで、その行は定義の行の次の行。
const LINES: [u32; 6] = [1, 10, 20, 30, 40, 50];

fn span(line: u32) -> Span {
    Span {
        file: FILE,
        start: BytePos(line - 1),
        end: BytePos(line - 1),
    }
}

fn program() -> CompiledProgram {
    let mut b = ProgramBuilder::new();
    let mut sources = SourceTable::new();
    // 全ての文字が改行なので、位置 `k` は `k + 1` 行目にある。
    assert_eq!(
        sources.add(Source::new(
            "main.bnt".into(),
            SourceKind::User,
            vec![b'\n'; 200]
        )),
        FILE
    );
    b.program.sources = Arc::new(sources);
    for (index, (name, origin, definition)) in [
        ("main", ProtoOrigin::UserFn, true),
        ("Report.format", ProtoOrigin::UserFn, true),
        ("listHelper", ProtoOrigin::StdlibHelper, false),
        ("<lambda>", ProtoOrigin::UserLambda, true),
        ("Show[Person].show", ProtoOrigin::UserMethod, true),
        ("<case Log.write>", ProtoOrigin::UserHandleClause, true),
    ]
    .into_iter()
    .enumerate()
    {
        let proto = b.proto(name, 0, 4).unwrap();
        assert_eq!(proto.0 as usize, index);
        let code = b.code(proto).unwrap();
        code.proto.origin = origin;
        let written = definition.then(|| span(LINES[index]));
        if matches!(origin, ProtoOrigin::UserFn | ProtoOrigin::UserMethod) {
            code.proto.definition = written;
        } else {
            code.proto.span = written;
        }
        code.ret(0);
        code.proto.positions[0] = Some(span(LINES[index] + 1));
    }
    b.finish(ProtoIdx(MAIN)).unwrap()
}

fn at(proto: u32) -> InstrRef {
    InstrRef {
        proto: ProtoIdx(proto),
        pc: 0,
    }
}

fn call(proto: u32, called_from: Option<u32>) -> CallFrame {
    CallFrame {
        func: Slot::default(),
        builders: Vec::new(),
        proto: ProtoIdx(proto),
        // 保存した位置は呼んだ命令（番号 0）の次。
        pc: 1,
        base: 0,
        size: 0,
        ret: None,
        call_site: called_from.map(at),
        boundary: true,
        chain_resume: None,
    }
}

// 一つの区画に、根の側から順に原型を積む。各枠は直前の枠の命令から呼ばれる。
fn segment(protos: &[u32], called_from: Option<u32>) -> Segment {
    let mut segment = Segment::default();
    let mut caller = called_from;
    for &proto in protos {
        segment.calls.push(call(proto, caller));
        caller = Some(proto);
    }
    segment
}

fn stack(segments: Vec<Segment>) -> TaskStack {
    TaskStack { segments }
}

// 起動の記録の一段。枠は根の側から並べて渡し、記録には内側から外側の順に入れる。
fn record(protos: &[u32], spawned_at: u32) -> SpawnRecord {
    let mut frames = Vec::new();
    let mut caller = None;
    for &proto in protos {
        frames.push(FrameRecord {
            proto: ProtoIdx(proto),
            call_site: caller.map(at),
            pc: 1,
        });
        caller = Some(proto);
    }
    frames.reverse();
    SpawnRecord {
        spawner_frames: frames,
        spawned_at: at(spawned_at),
    }
}

// 根の側の記録から順に渡し、内側（走っているタスクに近い側）を頭にした鎖にする。
fn history(records: Vec<SpawnRecord>) -> SpawnHistory {
    let mut chain = None;
    for record in records {
        chain = Some(Rc::new(SpawnNode {
            record,
            parent: chain,
        }));
    }
    SpawnHistory { serial: 0, chain }
}

fn state(max_frames: u32) -> ProfilerState {
    ProfilerState::new(ProfilerConfig {
        max_frames,
        ..ProfilerConfig::default()
    })
}

fn c(proto: u32, at_proto: u32) -> RawFrame {
    RawFrame::Call {
        proto: ProtoIdx(proto),
        at: Some(at(at_proto)),
    }
}

#[test]
fn stacks_list_call_frames_of_every_segment_from_root_to_leaf() {
    let mut profiler = state(256);
    // `main` → `handle` の本体（次の区画の最初の枠）→ `Report.format`。標本の命令は `Report.format` の中。
    let stack = stack(vec![
        segment(&[MAIN], None),
        segment(&[LAMBDA, F], Some(MAIN)),
    ]);
    let read = profiler.read(&stack, None, at(F), None);
    assert_eq!(
        read,
        StackRead {
            frames_read: 3,
            truncated: false
        }
    );
    // 各枠の位置は次の枠を呼んだ命令で、一番上は標本の命令。
    assert_eq!(
        profiler.scratch,
        [c(MAIN, MAIN), c(LAMBDA, LAMBDA), c(F, F)]
    );
}

#[test]
fn the_frame_limit_keeps_the_root_and_leaf_sides_at_both_bounds() {
    for limit in [8u32, 256, 4096] {
        let root = (limit / 8) as usize;
        let leaf = (limit - limit / 8) as usize;
        for total in [limit as usize, limit as usize + 1, limit as usize * 3] {
            let mut protos = vec![MAIN];
            protos.extend(std::iter::repeat_n(F, total - 1));
            let stack = stack(vec![segment(&protos, None)]);
            let mut profiler = state(limit);
            let read = profiler.read(&stack, None, at(F), None);
            let frames = &profiler.scratch;
            if total <= limit as usize {
                assert_eq!(read.frames_read as usize, total, "{limit} {total}");
                assert!(!read.truncated);
                assert_eq!(frames.len(), total);
                assert!(!frames.iter().any(|f| matches!(f, RawFrame::Truncated(_))));
                continue;
            }
            // 各枠が自分の位置を持つので、読むのは上限の数の枠だけである。
            assert_eq!(read.frames_read as usize, limit as usize, "{limit} {total}");
            assert!(read.truncated);
            assert_eq!(frames.len(), limit as usize + 1);
            assert_eq!(frames[0], c(MAIN, MAIN));
            assert_eq!(
                frames[root],
                RawFrame::Truncated(u32::try_from(total - limit as usize).unwrap())
            );
            assert_eq!(frames.iter().skip(root + 1).count(), leaf);
            assert_eq!(frames[limit as usize], c(F, F));
        }
    }
}

#[test]
fn the_last_root_side_frame_takes_its_own_saved_position() {
    let mut profiler = state(8);
    // 根の側は 1 枠（`main`）。その位置は `main` が保存した位置の一つ前（`Report.format` を呼んだ命令）で、
    // 読まない次の枠を読まない。
    let mut protos = vec![MAIN, F];
    protos.extend(std::iter::repeat_n(G, 20));
    let stack = stack(vec![segment(&protos, None)]);
    let read = profiler.read(&stack, None, at(G), None);
    assert_eq!(
        read,
        StackRead {
            frames_read: 8,
            truncated: true,
        }
    );
    profiler.add_sample(read, 1);
    let resolved = profiler.resolve(&program()).unwrap();
    let row = &resolved.stacks[0];
    let first = &resolved.frames[row.frames[0] as usize];
    assert_eq!(first.name, "main");
    assert_eq!(row.lines[0], Some(LINES[MAIN as usize] + 1));
    let gap = &resolved.frames[row.frames[1] as usize];
    assert_eq!(gap.name, "<truncated 14>");
    assert_eq!(gap.kind, ProfileFrameKind::Truncated);
    assert_eq!(gap.omitted, Some(14));
    assert_eq!(row.lines[1], None);
}

#[test]
fn spawn_history_is_placed_below_with_task_frames() {
    let mut profiler = state(256);
    // 最初のタスクの `main` → `Report.format` が起動し、その子の `<lambda>` がさらに起動した。
    let history = history(vec![record(&[MAIN, F], F), record(&[LAMBDA], LAMBDA)]);
    let stack = stack(vec![segment(&[LAMBDA, G], None)]);
    let read = profiler.read(&stack, Some(&history), at(G), None);
    assert_eq!(read.frames_read, 5);
    assert_eq!(
        profiler.scratch,
        [
            c(MAIN, MAIN),
            // 起動したタスクの最も内側の枠の位置は、起動した命令。
            c(F, F),
            RawFrame::Task,
            c(LAMBDA, LAMBDA),
            RawFrame::Task,
            c(LAMBDA, LAMBDA),
            c(G, G),
        ]
    );
}

#[test]
fn task_frames_at_and_inside_the_cut_follow_the_read_frames() {
    // 根の側の最後の枠が起動の記録の最も内側の枠のとき、位置は起動した命令である。`<task>` は根の側に残る。
    let mut profiler = state(8);
    let history_one = history(vec![record(&[MAIN], MAIN)]);
    let mut protos = vec![LAMBDA];
    protos.extend(std::iter::repeat_n(G, 19));
    let running = stack(vec![segment(&protos, None)]);
    let read = profiler.read(&running, Some(&history_one), at(G), None);
    assert_eq!(read.frames_read, 8);
    assert_eq!(profiler.scratch[0], c(MAIN, MAIN));
    assert_eq!(profiler.scratch[1], RawFrame::Task);
    assert_eq!(profiler.scratch[2], RawFrame::Truncated(13));
    assert_eq!(profiler.scratch.len(), 10);

    // 読まない範囲の中の境の `<task>` は示さず、葉の側に入った境の `<task>` は示す。
    let mut profiler = state(8);
    let deep = history(vec![record(&[MAIN; 10], MAIN), record(&[F; 10], F)]);
    let running = stack(vec![segment(&[LAMBDA, G, G, G, G], None)]);
    let read = profiler.read(&running, Some(&deep), at(G), None);
    // 全体 25 枠、根の側 1 枠、葉の側 7 枠（番号 18〜24）。番号 10 の境は読まず、番号 20 の境は葉の側にある。
    assert_eq!(read.frames_read, 8);
    assert_eq!(
        profiler.scratch,
        [
            c(MAIN, MAIN),
            RawFrame::Truncated(17),
            c(F, F),
            c(F, F),
            RawFrame::Task,
            c(LAMBDA, LAMBDA),
            c(G, G),
            c(G, G),
            c(G, G),
            c(G, G),
        ]
    );
}

#[test]
fn helper_frames_are_dropped_after_reading_and_can_leave_the_cut_as_the_leaf() {
    let program = program();
    // 葉の側が全て補助の関数の枠: 読む数は補助の関数を含めて数え、除いた後に読み足さない。
    let mut profiler = state(8);
    let mut protos = vec![MAIN, F];
    protos.extend(std::iter::repeat_n(HELPER, 300));
    let stack_all_helpers = stack(vec![segment(&protos, None)]);
    let read = profiler.read(&stack_all_helpers, None, at(HELPER), None);
    assert_eq!(read.frames_read, 8);
    profiler.add_sample(read, 3);
    let resolved = profiler.resolve(&program).unwrap();
    assert_eq!(resolved.stacks.len(), 1);
    let names: Vec<&str> = resolved.stacks[0]
        .frames
        .iter()
        .map(|&i| resolved.frames[i as usize].name.as_str())
        .collect();
    assert_eq!(names, ["main", "<truncated 294>"]);
    assert_eq!(resolved.count, 3);
    assert_eq!(resolved.taken, 1);
    assert_eq!(resolved.frames_read, 8);
    assert_eq!(resolved.truncated_stacks, 1);

    // 補助の関数を呼んだ枠は、補助の関数を呼んだ位置を保つ。補助の関数だけが違う二つの列は一つにまとめる。
    let mut profiler = state(256);
    for helpers in [1usize, 3] {
        let mut protos = vec![MAIN, F];
        protos.extend(std::iter::repeat_n(HELPER, helpers));
        protos.push(LAMBDA);
        let read = profiler.read(&stack(vec![segment(&protos, None)]), None, at(LAMBDA), None);
        profiler.add_sample(read, 2);
    }
    let resolved = profiler.resolve(&program).unwrap();
    assert_eq!(resolved.stacks.len(), 1);
    let row = &resolved.stacks[0];
    assert_eq!(row.weight, 4);
    let names: Vec<&str> = row
        .frames
        .iter()
        .map(|&i| resolved.frames[i as usize].name.as_str())
        .collect();
    assert_eq!(names, ["main", "Report.format", "<lambda>"]);
    // `Report.format` の位置は、補助の関数を呼んだ自分の命令（行 11）。
    assert_eq!(
        row.lines,
        [
            Some(LINES[MAIN as usize] + 1),
            Some(LINES[F as usize] + 1),
            Some(LINES[LAMBDA as usize] + 1)
        ]
    );
    assert_eq!(resolved.count, 4);
    assert_eq!(resolved.taken, 2);
    assert_eq!(resolved.frames_read, 4 + 6);
    assert_eq!(resolved.truncated_stacks, 0);
}

#[test]
fn resolved_frames_carry_names_kinds_sources_and_definition_lines() {
    let program = program();
    let mut profiler = state(256);
    let stack = stack(vec![
        segment(&[MAIN, G], None),
        segment(&[CLAUSE, LAMBDA], Some(G)),
    ]);
    let read = profiler.read(&stack, None, at(LAMBDA), Some(SampleLeaf::Gc));
    profiler.add_sample(read, 1);
    // 同じ列の二度目は重みを足す。
    let read = profiler.read(&stack, None, at(LAMBDA), Some(SampleLeaf::Gc));
    profiler.add_sample(read, 1);
    let resolved = profiler.resolve(&program).unwrap();
    assert_eq!(resolved.stacks.len(), 1);
    let row = &resolved.stacks[0];
    assert_eq!(row.weight, 2);
    let frames: Vec<&ProfileFrame> = row
        .frames
        .iter()
        .map(|&i| &resolved.frames[i as usize])
        .collect();
    let expected = [
        ("main", ProfileFrameKind::Function, Some(1)),
        ("Show[Person].show", ProfileFrameKind::Method, Some(40)),
        ("<case Log.write>", ProfileFrameKind::Clause, Some(50)),
        ("<lambda>", ProfileFrameKind::Lambda, Some(30)),
        ("<gc>", ProfileFrameKind::Gc, None),
    ];
    assert_eq!(frames.len(), expected.len());
    for (frame, (name, kind, line)) in frames.iter().zip(expected) {
        assert_eq!(frame.name, name);
        assert_eq!(frame.kind, kind);
        assert_eq!(frame.line, line, "{name}");
        assert_eq!(frame.source, line.map(|_| FILE), "{name}");
        assert_eq!(frame.omitted, None);
    }
    assert_eq!(
        row.lines,
        [Some(2), Some(41), Some(51), Some(31), None],
        "the leaf builtin-like frames have no line"
    );
    assert_eq!(resolved.frames.len(), 5);
}

#[test]
fn every_frame_kind_has_its_profile_name() {
    let names: Vec<&str> = [
        ProfileFrameKind::Function,
        ProfileFrameKind::Lambda,
        ProfileFrameKind::Method,
        ProfileFrameKind::Handle,
        ProfileFrameKind::Clause,
        ProfileFrameKind::Lazy,
        ProfileFrameKind::Builtin,
        ProfileFrameKind::External,
        ProfileFrameKind::Gc,
        ProfileFrameKind::Task,
        ProfileFrameKind::Test,
        ProfileFrameKind::Truncated,
    ]
    .into_iter()
    .map(ProfileFrameKind::as_str)
    .collect();
    assert_eq!(
        names,
        [
            "function",
            "lambda",
            "method",
            "handle",
            "clause",
            "lazy",
            "builtin",
            "external",
            "gc",
            "task",
            "test",
            "truncated"
        ]
    );
}

// 関門: 葉の側の始まりにある起動の境は `<truncated m>` の後に置き、根の側の終わりにある境は前に置く
// （二段の起動の境が両側にある列）。
#[test]
fn task_frames_at_both_ends_of_the_cut() {
    // 全体 17 枠、根の側 1 枠、葉の側 7 枠（番号 10〜16）。番号 10 の境はちょうど葉の側の始まり。
    let mut profiler = state(8);
    let at_leaf = history(vec![record(&[MAIN; 10], MAIN)]);
    let running = stack(vec![segment(&[LAMBDA, G, G, G, G, G, G], None)]);
    let read = profiler.read(&running, Some(&at_leaf), at(G), None);
    assert_eq!(read.frames_read, 8);
    let mut expected = vec![
        c(MAIN, MAIN),
        RawFrame::Truncated(9),
        RawFrame::Task,
        c(LAMBDA, LAMBDA),
    ];
    expected.extend(std::iter::repeat_n(c(G, G), 6));
    assert_eq!(profiler.scratch, expected);

    // 二段の起動: 番号 1 の境は根の側の終わり、番号 11 の境は葉の側の始まり（全体 18 枠、葉の側は番号 11〜17）。
    let mut profiler = state(8);
    let two = history(vec![record(&[MAIN], MAIN), record(&[F; 10], F)]);
    let running = stack(vec![segment(&[LAMBDA, G, G, G, G, G, G], None)]);
    let read = profiler.read(&running, Some(&two), at(G), None);
    assert_eq!(read.frames_read, 8);
    let mut expected = vec![
        c(MAIN, MAIN),
        RawFrame::Task,
        RawFrame::Truncated(10),
        RawFrame::Task,
        c(LAMBDA, LAMBDA),
    ];
    expected.extend(std::iter::repeat_n(c(G, G), 6));
    assert_eq!(profiler.scratch, expected);
}

// 標準ライブラリの公開の関数とメソッド、値として使う組込みの関数、組込みと外部の関数の葉を持つプログラム。
// 同じ行に二つのラムダを書いた原型も置く。
fn kinds_program() -> (CompiledProgram, BuiltinRefIdx) {
    let mut b = ProgramBuilder::new();
    let mut sources = SourceTable::new();
    assert_eq!(
        sources.add(Source::new(
            "main.bnt".into(),
            SourceKind::User,
            vec![b'\n'; 200]
        )),
        FILE
    );
    b.program.sources = Arc::new(sources);
    for (name, origin, line) in [
        ("main", ProtoOrigin::UserFn, Some(1)),
        ("List.length", ProtoOrigin::StdlibPublic, Some(10)),
        ("Show[Integer].show", ProtoOrigin::StdlibPublic, Some(20)),
        ("Integer.floorDivide", ProtoOrigin::BuiltinValue, None),
        ("<lambda>", ProtoOrigin::UserLambda, Some(30)),
        ("<lambda>", ProtoOrigin::UserLambda, Some(30)),
    ] {
        let proto = b.proto(name, 0, 4).unwrap();
        let code = b.code(proto).unwrap();
        code.proto.origin = origin;
        let written = line.map(span);
        if origin == ProtoOrigin::UserLambda {
            code.proto.span = written;
        } else {
            code.proto.definition = written;
        }
        code.ret(0);
        code.ret(0);
        // 二つの命令は同じ行にある。
        let position = line.map(|line| span(line + 1));
        code.proto.positions[0] = position;
        code.proto.positions[1] = position;
    }
    let builtin = b
        .named_builtin(
            "List.sort",
            1,
            benitoite_core::builtin_catalog::Capability::Pure,
            None,
        )
        .unwrap();
    let source = Arc::new(benitoite_core::external_decl::ComponentSource {
        display: "x.wasm".into(),
        bytes: Arc::from([]),
    });
    b.program.externals.components.push(Arc::clone(&source));
    b.program
        .externals
        .functions
        .push(benitoite_core::bytecode::program::ExternalRef {
            spec: Arc::new(benitoite_core::external_decl::ExternalSpec {
                result_check: None,
                adapter: None,
                id: 0,
                function: "Wasm.hash".into(),
                component: source,
                instance: None,
                export: "hash".into(),
                params: vec![],
                result: None,
                route: benitoite_core::external_decl::ExternalRoute::of(&[], None),
            }),
            component: 0,
            arity: 0,
        });
    (b.finish(ProtoIdx(MAIN)).unwrap(), builtin)
}

fn pos(proto: u32, pc: u32) -> InstrRef {
    InstrRef {
        proto: ProtoIdx(proto),
        pc,
    }
}

// 関門: 種類の欄（標準ライブラリの公開の関数とメソッド、値として使う組込みの関数）、組込みと外部の関数の葉、
// 同じ行の二つのラムダが一つの枠になること、同じ行の二つの命令の列が一つにまとまること。
#[test]
fn frame_kinds_leaves_and_frames_on_one_line() {
    let (program, builtin) = kinds_program();
    let mut profiler = state(256);
    let frames = |leaf: InstrRef| {
        let mut segment = Segment::default();
        let mut caller: Option<InstrRef> = None;
        for proto in [MAIN, 1, 2, 3, 4] {
            let mut frame = call(proto, None);
            frame.call_site = caller;
            frame.pc = 1;
            segment.calls.push(frame);
            caller = Some(pos(proto, 0));
        }
        let mut last = call(leaf.proto.0, None);
        last.call_site = caller;
        segment.calls.push(last);
        stack(vec![segment])
    };
    // 葉のラムダは原型 4 と 5（同じ行の二つのラムダ）。命令は 0 と 1（同じ行）。
    let samples = [
        (pos(4, 0), Some(SampleLeaf::Builtin(builtin))),
        (pos(5, 1), Some(SampleLeaf::Builtin(builtin))),
        (pos(5, 0), Some(SampleLeaf::External(0))),
    ];
    for (leaf, extra) in samples {
        let read = profiler.read(&frames(leaf), None, leaf, extra);
        profiler.add_sample(read, 1);
    }
    let resolved = profiler.resolve(&program).unwrap();
    // 二つのラムダと二つの命令が同じ行なので、組込みの関数の葉の二つの列は一つになる。
    assert_eq!(resolved.stacks.len(), 2, "{:?}", resolved.stacks);
    let builtin_row = resolved.stacks.iter().find(|row| row.weight == 2).unwrap();
    let rows: Vec<(&str, ProfileFrameKind, Option<u32>)> = builtin_row
        .frames
        .iter()
        .map(|&i| {
            let frame = &resolved.frames[i as usize];
            (frame.name.as_str(), frame.kind, frame.line)
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("main", ProfileFrameKind::Function, Some(1)),
            ("List.length", ProfileFrameKind::Function, Some(10)),
            ("Show[Integer].show", ProfileFrameKind::Method, Some(20)),
            ("Integer.floorDivide", ProfileFrameKind::Function, None),
            ("<lambda>", ProfileFrameKind::Lambda, Some(30)),
            ("<lambda>", ProfileFrameKind::Lambda, Some(30)),
            ("List.sort", ProfileFrameKind::Builtin, None),
        ]
    );
    // 同じ欄の二つのラムダは一つの枠である。
    assert_eq!(builtin_row.frames[4], builtin_row.frames[5]);
    let value = &resolved.frames[builtin_row.frames[3] as usize];
    assert_eq!((value.source, value.line), (None, None));
    assert_eq!(
        builtin_row.lines,
        [Some(2), Some(11), Some(21), None, Some(31), Some(31), None]
    );
    let external_row = resolved.stacks.iter().find(|row| row.weight == 1).unwrap();
    let leaf = &resolved.frames[*external_row.frames.last().unwrap() as usize];
    assert_eq!(leaf.name, "Wasm.hash");
    assert_eq!(leaf.kind, ProfileFrameKind::External);
    assert_eq!((leaf.source, leaf.line), (None, None));
    // 外部の関数と組込みの関数の葉は呼出しの枠でないので、読んだ枠に数えない。
    assert_eq!(resolved.frames_read, 3 * 6);
}

// 関門: 呼出しの回数の標本の間隔は、固定の種から引くので二つの生成器で同じ並びになり、正の整数で、平均が
// 間隔に近い。間隔 1 では常に 1 である（設計書 02-08「Profiler sampling」の呼出しの回数の標本）。
#[test]
fn call_countdowns_are_positive_deterministic_and_average_the_interval() {
    let mut one = CallSampling::new(1);
    assert!((0..1000).all(|_| one.draw() == 1));
    for interval in [2u32, 100, 10_000] {
        let mut first = CallSampling::new(interval);
        let mut second = CallSampling::new(interval);
        let draws: Vec<u64> = (0..200_000).map(|_| first.draw()).collect();
        assert!(draws.iter().all(|&c| c >= 1), "{interval}");
        assert_eq!(
            draws,
            (0..200_000).map(|_| second.draw()).collect::<Vec<_>>()
        );
        let mean = draws.iter().sum::<u64>() as f64 / draws.len() as f64;
        let ratio = mean / f64::from(interval);
        assert!((0.97..1.03).contains(&ratio), "{interval}: {mean}");
    }
    // 最大の間隔でも溢れない。
    let mut widest = CallSampling::new(u32::MAX);
    assert!((0..1000).all(|_| widest.draw() >= 1));
}

// 要求と応答の形の試験の、測る実行の状態。時間の標本の印を立て、刻みを `ticks` にし、本当の中断の印を
// `interrupt` にする。
fn request_mode_state(ticks: u64, interrupt: bool) -> RunState {
    let mut state = RunState::new(
        crate::vm::VmConfig {
            profiler: Some(ProfilerConfig::default()),
            ..crate::vm::VmConfig::default()
        },
        0,
        &[],
        None,
    );
    state.profiler.as_deref_mut().unwrap().time = Some(TimeSampling {
        request: Arc::new(AtomicBool::new(true)),
        ticks: Arc::new(AtomicU64::new(ticks)),
        interrupt: Some(Arc::new(AtomicBool::new(interrupt))),
    });
    state
}

fn time_of(state: &RunState) -> &TimeSampling {
    state
        .profiler
        .as_deref()
        .and_then(|profiler| profiler.time.as_ref())
        .unwrap()
}

// 関門: 要求と応答の形で、VM の実行の関数が停止の手順の間に要求を外の実行器へ返すとき、それまでに待っている
// 刻み（手順の作業の刻み）を手順の始めの列に付け、外の実行器へ戻っている間に立った刻みは呼び直されたときに捨てる。
// 返すときに待っている刻みを取らないと、戻っている間の刻みと一緒に捨てる退行になる。停止の手順の外では、idle に
// 入るときと同じく、返すときに待っている刻みも捨て、本当の中断の要求があれば標本の要求の印を消さない（設計書
// 02-08「Profiler sampling」の Idle と Shutdown）。既定のヒープの層（機能 `heap-safe`）の実行の関数は、停止が
// 決まった後に要求を外へ返さない（02-08「Shutdown procedure」を守る確かめ）ので、`Vm::run` からはこの形を
// 作れない。返す所と呼び直された所の二つの関数を直接呼ぶ。
#[test]
fn returning_requests_during_the_shutdown_keeps_the_pending_ticks_on_its_stack() {
    let mut state = request_mode_state(0, false);
    let profiler = state.profiler.as_deref_mut().unwrap();
    // 停止の手順の始めに読んだ列。始めの刻みは 0 なので、まだ数えていない。
    let read = profiler.read(&stack(vec![segment(&[MAIN, F], None)]), None, at(F), None);
    profiler.keep_shutdown(read, 0);
    state.scheduling.stopping = true;
    // 手順の作業の間に立った刻み。
    time_of(&state).ticks.store(2, Ordering::Relaxed);
    return_to_executor(&mut state);
    assert_eq!(time_of(&state).ticks.load(Ordering::Relaxed), 0);
    assert!(!time_of(&state).request.load(Ordering::Relaxed));
    // 外の実行器へ戻っている間に立った刻み。
    time_of(&state).ticks.store(5, Ordering::Relaxed);
    time_of(&state).request.store(true, Ordering::Relaxed);
    resume_from_executor(&mut state, false);
    assert_eq!(time_of(&state).ticks.load(Ordering::Relaxed), 0);
    let profiler = state.profiler.as_deref_mut().unwrap();
    profiler.finish_shutdown();
    assert_eq!(profiler.raw_samples(), [(vec![c(MAIN, MAIN), c(F, F)], 2)]);
    // 始めの読み取りは、刻みを付けたときに一度だけ数える。
    assert_eq!(
        (profiler.count, profiler.taken, profiler.frames_read),
        (2, 1, 2)
    );

    // 停止の手順の外: 返すときに待っている刻みも、戻っている間の刻みも捨てる。
    let mut state = request_mode_state(3, false);
    return_to_executor(&mut state);
    assert_eq!(time_of(&state).ticks.load(Ordering::Relaxed), 0);
    assert!(!time_of(&state).request.load(Ordering::Relaxed));
    time_of(&state).ticks.store(4, Ordering::Relaxed);
    resume_from_executor(&mut state, false);
    let profiler = state.profiler.as_deref().unwrap();
    assert!(profiler.raw_samples().is_empty());
    assert_eq!((profiler.count, profiler.taken), (0, 0));

    // 停止の手順の外で本当の中断の要求があれば、刻みだけを取って捨て、標本の要求の印は残す。
    let mut state = request_mode_state(3, true);
    return_to_executor(&mut state);
    assert_eq!(time_of(&state).ticks.load(Ordering::Relaxed), 0);
    assert!(time_of(&state).request.load(Ordering::Relaxed));
    assert!(state.profiler.as_deref().unwrap().raw_samples().is_empty());
}

// 関門: `time` の形で、切替えの位置でない点（回収を終えた安全点と外部の関数の呼出しの後）は、停止の手順の外に
// 本当の中断の要求があれば刻みだけを取り、標本の要求の印を消さない。印が残るので、次の切替えの位置の冷たい関数が
// 中断を扱う。中断の要求が無ければ印を消す。どちらでも取った刻みはその点の列に付ける（設計書 02-08「Profiler
// sampling」の Collection・Collection outside a task・External call）。
#[test]
fn points_outside_switches_keep_the_request_flag_for_an_interrupt() {
    for interrupt in [false, true] {
        // 走っているタスクの列が無い所の回収は、`<gc>` の一枠の列にする。
        let mut state = request_mode_state(3, interrupt);
        after_collection(&mut state);
        let time = time_of(&state);
        assert_eq!(time.ticks.load(Ordering::Relaxed), 0, "{interrupt}");
        assert_eq!(time.request.load(Ordering::Relaxed), interrupt);
        let profiler = state.profiler.as_deref().unwrap();
        assert_eq!(profiler.raw_samples(), [(vec![RawFrame::Gc], 3)]);
        assert_eq!(profiler.count, 3, "{interrupt}");

        let mut state = request_mode_state(4, interrupt);
        after_external(
            &mut state,
            at(F),
            0,
            std::time::Duration::from_micros(5),
            1_000,
        );
        let time = time_of(&state);
        assert_eq!(time.ticks.load(Ordering::Relaxed), 0, "{interrupt}");
        assert_eq!(time.request.load(Ordering::Relaxed), interrupt);
        let profiler = state.profiler.as_deref().unwrap();
        assert_eq!(profiler.externals.get(&0).map(|e| e.calls), Some(1));
        assert_eq!(profiler.count, 4, "{interrupt}");
    }
}
