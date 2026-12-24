// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

// 関門: 列の作り方（区間・起動の履歴・`<task>`・上限の根と葉・`<truncated m>`・根の側の最後の位置・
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
        pc: 0,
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
            // 根の側の最後の位置のために、読まない次の枠の呼んだ命令を一つ読む。
            assert_eq!(
                read.frames_read as usize,
                limit as usize + 1,
                "{limit} {total}"
            );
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
fn the_last_root_side_frame_takes_the_call_recorded_in_the_first_unread_frame() {
    let mut profiler = state(8);
    // 根の側は 1 枠（`main`）。次の枠（読まない）は `Report.format` で、`main` の命令から呼ばれた。
    let mut protos = vec![MAIN, F];
    protos.extend(std::iter::repeat_n(G, 20));
    let stack = stack(vec![segment(&protos, None)]);
    profiler.read(&stack, None, at(G), None);
    profiler.add_sample(
        StackRead {
            frames_read: 9,
            truncated: true,
        },
        1,
    );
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
    // 根の側の最後の枠が起動した命令を位置に持つときは、次の枠を読まない。`<task>` は根の側に残る。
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
    assert_eq!(read.frames_read, 9);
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
    assert_eq!(read.frames_read, 9);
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
    assert_eq!(resolved.frames_read, 9);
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
