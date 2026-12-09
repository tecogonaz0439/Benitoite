//! File の読み書きの本体と、VM の解放・取り消しを確かめる（設計書 03-07「File」、01-10）。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use super::super::runtime_test_support::*;
use super::*;
use benitoite_vm::runtime::heap::{Heap, HeapConfig, NoGcCtx};
use benitoite_vm::runtime::io::resources::{LendResult, ResourceContent, ResourceTable};
use benitoite_vm::runtime::io::services::{IoRuntime, IoView};
use benitoite_vm::runtime::sched::testing::{ScheduleHandle, ScheduleStep};
use benitoite_vm::runtime::sched::{ExtOpId, Scheduler};
use benitoite_vm::vm::builtin_iface::{CallCtx, Reply, StateWait, WaitRequest};
use benitoite_vm::vm::state::BorrowedStateServices;
use benitoite_vm::vm::{ExecMode, MainOutcome, StopEnd, StopReason, TaskId, Vm, VmConfig, VmStep};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

fn io_call<'e>(
    ctx: &mut NoGcCtx<'e>,
    rt: &mut IoRuntime,
    resources: &mut ResourceTable,
    decl: &BuiltinDecl,
    args: &[Value<'e>],
) -> Result<Value<'e>, Stop> {
    let work = {
        let mut io = IoView { rt, resources };
        let mut call = CallCtx::new(ctx, Some(&mut io), None, None);
        let Reply::Wait(WaitRequest::Io(IoWait::Worker(work))) = (decl.raw)(&mut call, args)?
        else {
            panic!("expected worker")
        };
        work
    };
    let done = match work.lend() {
        Lend::Nothing => work.run(Lent::Nothing),
        Lend::Resource(id) => {
            let LendResult::Lent(mut handle) = resources.lend(
                id,
                ExtOpId(99),
                TaskId {
                    index: 0,
                    generation: 0,
                },
            ) else {
                panic!("not lent")
            };
            let done = work.run(Lent::Resource(handle.as_mut()));
            assert!(!resources.give_back(id, handle));
            done
        }
        Lend::Stdin => panic!("unexpected stdin"),
    };
    let mut io = IoView { rt, resources };
    done.complete(
        &mut CallCtx::new(ctx, Some(&mut io), None, None)
            .io_ctx()
            .unwrap(),
        args,
    )
}

fn close<'e>(
    ctx: &mut NoGcCtx<'e>,
    resources: &mut ResourceTable,
    scheduler: &mut Scheduler,
    id: ResourceId,
) -> StateReply<'e> {
    let mut state = BorrowedStateServices {
        current_task: benitoite_vm::vm::TaskId {
            index: 0,
            generation: 0,
        },
        resources,
        scheduler,
    };
    close_writer(
        CallCtx::new(ctx, None, Some(&mut state), None)
            .state_ctx()
            .unwrap(),
        id,
    )
    .unwrap()
}

fn finish_close<'e>(
    ctx: &mut NoGcCtx<'e>,
    resources: &mut ResourceTable,
    scheduler: &mut Scheduler,
    id: ResourceId,
) -> Value<'e> {
    assert!(
        matches!(close(ctx, resources, scheduler, id), StateReply::Wait(StateWait::Resource(r)) if r == id)
    );
    let (resource, _, handle) = resources.take_release_job().unwrap();
    assert_eq!(resource, id);
    resources.finish_release(id, handle.release());
    let StateReply::Done(result) = close(ctx, resources, scheduler, id) else {
        panic!("close still waited")
    };
    result
}

fn register_readonly_writer(resources: &mut ResourceTable, directory: &Path) -> ResourceId {
    resources.insert(
        ResourceKind::FileWriter,
        ResourceContent::Os(Some(Box::new(FileWriter::new(
            File::open(directory.join("readonly")).unwrap(),
        )))),
        None,
    )
}

// 関門: readChunk の引数の範囲、EOF、バイトの保存、readLine が先読みした後の位置を守る。
// Reader の既存のテストはバイトの読み取りも、巨大な maximumBytes も呼ばない。
#[test]
fn read_chunk_is_bounded_reports_eof_and_continues_the_buffered_reader() {
    let dir = TempDir::new();
    let script = ScheduleHandle::new([], false);
    let (mut rt, _) = runtime(&dir.0, ExecMode::Direct, &script);
    let mut resources = ResourceTable::default();
    Heap::new(HeapConfig::default()).epoch(|ctx| {
        let path = ctx.alloc_str("input", "test").unwrap();
        for (input, reads) in [
            (
                b"a\xffb".as_slice(),
                vec![
                    (1, Some(b"a".as_slice())),
                    (100, Some(b"\xffb".as_slice())),
                    (1, None),
                ],
            ),
            (b"".as_slice(), vec![(i64::MAX, None)]),
            (
                b"tiny".as_slice(),
                vec![(i64::MAX, Some(b"tiny".as_slice())), (1, None)],
            ),
        ] {
            std::fs::write(dir.0.join("input"), input).unwrap();
            let result =
                io_call(ctx, &mut rt, &mut resources, &open_reader::DECL, &[path]).unwrap();
            let reader = payload(ctx, result, tags::RESULT_OK);
            for (maximum, expected) in reads {
                let result = io_call(
                    ctx,
                    &mut rt,
                    &mut resources,
                    &read_chunk::DECL,
                    &[reader, Value::Int(maximum)],
                )
                .unwrap();
                let option = payload(ctx, result, tags::RESULT_OK);
                match expected {
                    Some(expected) => assert_eq!(
                        ctx.bytes(payload(ctx, option, tags::OPTION_SOME)),
                        Some(expected)
                    ),
                    None => assert!(matches!(option, Value::Tag(CtorTag(tags::OPTION_NONE)))),
                }
            }
            for maximum in [0, -1, i64::MIN] {
                assert_eq!(
                    io_call(
                        ctx,
                        &mut rt,
                        &mut resources,
                        &read_chunk::DECL,
                        &[reader, Value::Int(maximum)]
                    )
                    .unwrap_err(),
                    Stop::Runtime(benitoite_vm::runtime::RuntimeError::ArgumentOutOfDomain {
                        function: "Benitoite.IO.File.readChunk",
                        argument: 1
                    })
                );
            }
        }
        std::fs::write(dir.0.join("input"), b"head\r\nabcdef\nlast").unwrap();
        let result = io_call(ctx, &mut rt, &mut resources, &open_reader::DECL, &[path]).unwrap();
        let reader = payload(ctx, result, tags::RESULT_OK);
        let result = io_call(ctx, &mut rt, &mut resources, &read_line::DECL, &[reader]).unwrap();
        assert_eq!(line(ctx, result).as_deref(), Some("head"));
        let result = io_call(
            ctx,
            &mut rt,
            &mut resources,
            &read_chunk::DECL,
            &[reader, Value::Int(3)],
        )
        .unwrap();
        assert_eq!(
            ctx.bytes(payload(
                ctx,
                payload(ctx, result, tags::RESULT_OK),
                tags::OPTION_SOME
            )),
            Some(b"abc".as_slice())
        );
        let result = io_call(ctx, &mut rt, &mut resources, &read_line::DECL, &[reader]).unwrap();
        assert_eq!(line(ctx, result).as_deref(), Some("def"));
        let result = io_call(
            ctx,
            &mut rt,
            &mut resources,
            &read_chunk::DECL,
            &[reader, Value::Int(100)],
        )
        .unwrap();
        assert_eq!(
            ctx.bytes(payload(
                ctx,
                payload(ctx, result, tags::RESULT_OK),
                tags::OPTION_SOME
            )),
            Some(b"last".as_slice())
        );
    });
}

// 関門: Replace と Append の作成・切り詰め・追記、三つの write の内容、close の書き出しと冪等性。
// パスへの書き込みのテストでは Writer のバッファとブロックする解放を通らない。
#[test]
fn writer_modes_and_all_writes_round_trip_through_close_and_read_text() {
    let dir = TempDir::new();
    let script = ScheduleHandle::new([], false);
    let (mut rt, _) = runtime(&dir.0, ExecMode::Direct, &script);
    let mut resources = ResourceTable::default();
    let mut scheduler = Scheduler::default();
    Heap::new(HeapConfig::default()).epoch(|ctx| {
        let text = ctx.alloc_str("日本語\r", "test").unwrap();
        let bytes = ctx.alloc_bytes(b"chunk", "test").unwrap();
        for (name, initial, mode, prefix) in [
            ("replace-new", None, tags::FILE_WRITE_MODE_REPLACE, ""),
            (
                "replace-old",
                Some("old"),
                tags::FILE_WRITE_MODE_REPLACE,
                "",
            ),
            ("append-new", None, tags::FILE_WRITE_MODE_APPEND, ""),
            (
                "append-old",
                Some("old"),
                tags::FILE_WRITE_MODE_APPEND,
                "old",
            ),
        ] {
            if let Some(initial) = initial {
                std::fs::write(dir.0.join(name), initial).unwrap();
            }
            let path = ctx.alloc_str(name, "test").unwrap();
            let result = io_call(
                ctx,
                &mut rt,
                &mut resources,
                &open_writer::DECL,
                &[path, Value::Tag(CtorTag(mode))],
            )
            .unwrap();
            let writer = payload(ctx, result, tags::RESULT_OK);
            let id = writer.as_resource().unwrap();
            assert_eq!(resources.entries[&id].kind, ResourceKind::FileWriter);
            for (decl, data) in [
                (&write::DECL, text),
                (&write_line::DECL, text),
                (&write_chunk::DECL, bytes),
            ] {
                let result = io_call(ctx, &mut rt, &mut resources, decl, &[writer, data]).unwrap();
                assert!(matches!(payload(ctx, result, tags::RESULT_OK), Value::Unit));
            }
            let result = finish_close(ctx, &mut resources, &mut scheduler, id);
            assert!(matches!(payload(ctx, result, tags::RESULT_OK), Value::Unit));
            let StateReply::Done(result) = close(ctx, &mut resources, &mut scheduler, id) else {
                panic!("second close waited")
            };
            assert!(matches!(payload(ctx, result, tags::RESULT_OK), Value::Unit));
            let result = io_call(ctx, &mut rt, &mut resources, &read_text::DECL, &[path]).unwrap();
            assert_eq!(
                ctx.str(payload(ctx, result, tags::RESULT_OK)).unwrap(),
                format!("{prefix}日本語\r日本語\r\nchunk")
            );
        }
        // writeChunk は UTF-8 の文字列に変えず、すべてのバイトを保存する（設計書 03-07「File」）。
        let path = ctx.alloc_str("binary", "test").unwrap();
        let result = io_call(
            ctx,
            &mut rt,
            &mut resources,
            &open_writer::DECL,
            &[path, Value::Tag(CtorTag(tags::FILE_WRITE_MODE_REPLACE))],
        )
        .unwrap();
        let writer = payload(ctx, result, tags::RESULT_OK);
        let bytes = ctx.alloc_bytes(b"\0\xff", "test").unwrap();
        let result = io_call(
            ctx,
            &mut rt,
            &mut resources,
            &write_chunk::DECL,
            &[writer, bytes],
        )
        .unwrap();
        assert!(matches!(payload(ctx, result, tags::RESULT_OK), Value::Unit));
        let result = finish_close(
            ctx,
            &mut resources,
            &mut scheduler,
            writer.as_resource().unwrap(),
        );
        assert!(matches!(payload(ctx, result, tags::RESULT_OK), Value::Unit));
        let result = io_call(ctx, &mut rt, &mut resources, &read_bytes::DECL, &[path]).unwrap();
        assert_eq!(
            ctx.bytes(payload(ctx, result, tags::RESULT_OK)),
            Some(b"\0\xff".as_slice())
        );
        for (name, kind) in [
            ("missing/file", tags::IO_ERROR_KIND_NOT_FOUND),
            (".", tags::IO_ERROR_KIND_IS_DIRECTORY),
        ] {
            let path = ctx.alloc_str(name, "test").unwrap();
            let result = io_call(
                ctx,
                &mut rt,
                &mut resources,
                &open_writer::DECL,
                &[path, Value::Tag(CtorTag(tags::FILE_WRITE_MODE_REPLACE))],
            )
            .unwrap();
            assert_eq!(error_kind(ctx, result), kind);
        }
    });
}

// 関門: 書き込みの OS の失敗は Result.Error に変える。解放の偽の失敗ではこの経路を通らない。
// 読み取り専用の実物の File を使い、OS ごとの特殊な出力先に依存しない。
#[test]
fn writes_return_io_errors_and_unreleased_buffers_are_discarded() {
    let dir = TempDir::new();
    std::fs::write(dir.0.join("readonly"), "original").unwrap();
    let script = ScheduleHandle::new([], false);
    let (mut rt, _) = runtime(&dir.0, ExecMode::Direct, &script);
    let mut resources = ResourceTable::default();
    Heap::new(HeapConfig::default()).epoch(|ctx| {
        let bytes = vec![b'x'; 20_000];
        let text = ctx
            .alloc_str(std::str::from_utf8(&bytes).unwrap(), "test")
            .unwrap();
        let data = ctx.alloc_bytes(&bytes, "test").unwrap();
        for (decl, data) in [
            (&write::DECL, text),
            (&write_line::DECL, text),
            (&write_chunk::DECL, data),
        ] {
            let id = register_readonly_writer(&mut resources, &dir.0);
            let result = io_call(
                ctx,
                &mut rt,
                &mut resources,
                decl,
                &[Value::Resource(id), data],
            )
            .unwrap();
            let error = payload(ctx, result, tags::RESULT_ERROR);
            assert!(matches!(
                ctx.fields_header(error),
                Some((FieldsKind::IoError, _))
            ));
            assert!(!ctx.str(ctx.field(error, 0).unwrap()).unwrap().is_empty());
        }
        let path = ctx.alloc_str("unreleased", "test").unwrap();
        let result = io_call(
            ctx,
            &mut rt,
            &mut resources,
            &open_writer::DECL,
            &[path, Value::Tag(CtorTag(tags::FILE_WRITE_MODE_REPLACE))],
        )
        .unwrap();
        let writer = payload(ctx, result, tags::RESULT_OK);
        let text = ctx.alloc_str("buffered", "test").unwrap();
        let result = io_call(ctx, &mut rt, &mut resources, &write::DECL, &[writer, text]).unwrap();
        assert!(matches!(payload(ctx, result, tags::RESULT_OK), Value::Unit));
        resources.close_all_silently();
        assert_eq!(std::fs::read(dir.0.join("unreleased")).unwrap(), b"");
        assert_eq!(std::fs::read(dir.0.join("readonly")).unwrap(), b"original");
    });
}

// 関門: 最初の書き込みの失敗を、以後の三つの書き込みと明示の close が保持する。
// 既存の OS の失敗のテストは失敗後の操作を呼ばない。本物の読み取り専用 File を使う。
#[test]
fn failed_writer_keeps_error_for_later_writes_and_close() {
    let dir = TempDir::new();
    std::fs::write(dir.0.join("readonly"), "original").unwrap();
    let script = ScheduleHandle::new([], false);
    let (mut rt, _) = runtime(&dir.0, ExecMode::Direct, &script);
    let mut resources = ResourceTable::default();
    let mut scheduler = Scheduler::default();
    Heap::new(HeapConfig::default()).epoch(|ctx| {
        let large = "x".repeat(20_000);
        let text = ctx.alloc_str(&large, "test").unwrap();
        let bytes = ctx.alloc_bytes(large.as_bytes(), "test").unwrap();
        let small_text = ctx.alloc_str("x", "test").unwrap();
        let small_bytes = ctx.alloc_bytes(b"x", "test").unwrap();
        for (decl, data) in [
            (&write::DECL, text),
            (&write_line::DECL, text),
            (&write_chunk::DECL, bytes),
        ] {
            let id = register_readonly_writer(&mut resources, &dir.0);
            let writer = Value::Resource(id);
            let result = io_call(ctx, &mut rt, &mut resources, decl, &[writer, data]).unwrap();
            let kind = error_kind(ctx, result);
            let error = payload(ctx, result, tags::RESULT_ERROR);
            let reason = ctx.str(ctx.field(error, 0).unwrap()).unwrap().to_owned();
            assert!(!reason.is_empty());
            for (later, data) in [
                (&write::DECL, small_text),
                (&write_line::DECL, small_text),
                (&write_chunk::DECL, small_bytes),
            ] {
                let result = io_call(ctx, &mut rt, &mut resources, later, &[writer, data]).unwrap();
                assert_eq!(error_kind(ctx, result), kind);
                let error = payload(ctx, result, tags::RESULT_ERROR);
                assert_eq!(ctx.str(ctx.field(error, 0).unwrap()), Some(reason.as_str()));
            }
            let result = finish_close(ctx, &mut resources, &mut scheduler, id);
            assert_eq!(error_kind(ctx, result), tags::IO_ERROR_KIND_OTHER);
            let error = payload(ctx, result, tags::RESULT_ERROR);
            assert_eq!(ctx.str(ctx.field(error, 0).unwrap()), Some(reason.as_str()));
        }
        assert_eq!(std::fs::read(dir.0.join("readonly")).unwrap(), b"original");
    });
}

// 関門: 書き出しに失敗した時点で、再試行されうるバッファを捨てる。
// 同じ OS の失敗が繰り返されるので、解放の結果だけでは残りの破棄を区別できない。
// 本物の File を使い、差し込み口を足さずにリソースの中身を確かめる。
// 非公開の欄に頼るため、欄を作り直すときはこのテストも直す。
#[test]
fn failed_writer_discards_buffered_data_before_release() {
    let dir = TempDir::new();
    std::fs::write(dir.0.join("readonly"), "original").unwrap();
    let script = ScheduleHandle::new([], false);
    let (mut rt, _) = runtime(&dir.0, ExecMode::Direct, &script);
    let mut resources = ResourceTable::default();
    let mut scheduler = Scheduler::default();
    Heap::new(HeapConfig::default()).epoch(|ctx| {
        let id = register_readonly_writer(&mut resources, &dir.0);
        let writer = Value::Resource(id);
        let small = ctx.alloc_str("buffered", "test").unwrap();
        let result = io_call(ctx, &mut rt, &mut resources, &write::DECL, &[writer, small]).unwrap();
        assert!(matches!(payload(ctx, result, tags::RESULT_OK), Value::Unit));
        let large = ctx.alloc_str(&"x".repeat(20_000), "test").unwrap();
        let result = io_call(ctx, &mut rt, &mut resources, &write::DECL, &[writer, large]).unwrap();
        let error = payload(ctx, result, tags::RESULT_ERROR);
        let reason = ctx.str(ctx.field(error, 0).unwrap()).unwrap().to_owned();
        let ResourceContent::Os(Some(handle)) =
            &mut resources.entries.get_mut(&id).unwrap().content
        else {
            panic!("writer missing")
        };
        let writer = handle.as_any_mut().downcast_mut::<FileWriter>().unwrap();
        assert!(writer.writer.is_none());
        assert_eq!(writer.failure.as_ref().unwrap().reason, reason);
        let result = finish_close(ctx, &mut resources, &mut scheduler, id);
        assert_eq!(error_kind(ctx, result), tags::IO_ERROR_KIND_OTHER);
        let error = payload(ctx, result, tags::RESULT_ERROR);
        assert_eq!(ctx.str(ctx.field(error, 0).unwrap()), Some(reason.as_str()));
        assert_eq!(std::fs::read(dir.0.join("readonly")).unwrap(), b"original");
    });
}

#[derive(Debug)]
struct FailRelease;
impl OsResource for FailRelease {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn release(self: Box<Self>) -> Result<(), String> {
        Err("fake flush failure".into())
    }
}

// 関門: closeWriter が待ちの後の理由を Other と文字列で返す。StateServices だけの検査では
// IOError の値への変換を確かめられない（設計書 02-09「Resource tracking」）。
#[test]
fn close_writer_returns_the_blocking_release_failure_as_ioerror() {
    let mut resources = ResourceTable::default();
    let mut scheduler = Scheduler::default();
    let id = resources.insert(
        ResourceKind::FileWriter,
        ResourceContent::Os(Some(Box::new(FailRelease))),
        None,
    );
    Heap::new(HeapConfig::default()).epoch(|ctx| {
        let result = finish_close(ctx, &mut resources, &mut scheduler, id);
        assert_eq!(error_kind(ctx, result), tags::IO_ERROR_KIND_OTHER);
        let error = payload(ctx, result, tags::RESULT_ERROR);
        assert_eq!(
            ctx.str(ctx.field(error, 0).unwrap()),
            Some("fake flush failure")
        );
        let StateReply::Done(result) = close(ctx, &mut resources, &mut scheduler, id) else {
            panic!("already released")
        };
        assert!(matches!(payload(ctx, result, tags::RESULT_OK), Value::Unit));
    });
}

const IMPORTS: &str = "import Benitoite.Unofficial.IO.File\nimport Benitoite.Unofficial.IO.Console\nimport Benitoite.Unofficial.IO.Clock\n";
fn vm(program: &benitoite_core::bytecode::program::CompiledProgram) -> Vm<'_> {
    let mut vm = Vm::new(
        program,
        VmConfig::default(),
        HeapConfig {
            stress: true,
            ..HeapConfig::default()
        },
        crate::builtins::funcs::PARTS,
        None,
    );
    vm.start_main().unwrap();
    vm
}

// 関門: 実物の Writer の書き出しを、with の正常終了と停止の後始末につなぐ。
// 単体テストで release を直接呼んでも解放の枠の接続の漏れは捕まえられない。
#[test]
fn with_flushes_writer_on_return_and_division_by_zero_in_both_io_modes() {
    let dir = TempDir::new();
    for stop in [false, true] {
        let body = if stop {
            "bind zero <- 0\n bind _ <- 1 div zero\n return Result.Ok(())"
        } else {
            "return Result.Ok(())"
        };
        let program = compile(&format!(
            r#"{IMPORTS}
function writeFile() -> Result[Unit,String] uses File.Write,State
 with w = try File.openWriter(path: "output", mode: File.WriteMode.Replace) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda) do
  bind _ <- try File.write(writer: w,text: "buffered") |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)
  {body}
 end with
end function
function main() -> Result[Unit,String] uses File.Read,File.Write,State
 bind _ <- try writeFile()
 bind content <- try File.readText("output") |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)
 return if content = "buffered" then Result.Ok(()) else Result.Error("with did not flush") end if
end function
"#
        ));
        for mode in [ExecMode::Direct, ExecMode::Request] {
            let script = ScheduleHandle::new([], false);
            let (mut rt, _) = runtime(&dir.0, mode, &script);
            permit_workers(&mut rt, &script);
            let end = finish(&mut vm(&program), &mut rt);
            if stop {
                assert!(
                    matches!(end, VmStep::Stopped(StopEnd {reason: StopReason::Error(ref info), ref release_failures, ..}) if info.stop == Stop::Runtime(benitoite_vm::runtime::RuntimeError::DivisionByZero) && release_failures.is_empty()),
                    "{end:?}"
                );
            } else {
                assert_eq!(end, VmStep::Finished(MainOutcome::Ok));
            }
            assert_eq!(
                std::fs::read_to_string(dir.0.join("output")).unwrap(),
                "buffered"
            );
            consumed(&script);
        }
    }
}

// 関門: 解放済みの write は本体を呼ぶ前の貸し出し境界で止まる。単体テストでは届かない。
#[test]
fn writing_after_close_stops_with_released_resource_used() {
    let dir = TempDir::new();
    let program = compile(&format!(
        r#"{IMPORTS}
function main() -> Result[Unit,String] uses File.Write,State
 with w = try File.openWriter(path: "output",mode: File.WriteMode.Replace) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda) do
  bind _ <- try File.closeWriter(w) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)
  bind _ <- try File.closeWriter(w) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)
  bind _ <- try File.write(writer: w,text: "late") |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)
  return Result.Ok(())
 end with
end function
"#
    ));
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let script = ScheduleHandle::new([], false);
        let (mut rt, _) = runtime(&dir.0, mode, &script);
        let jobs = permit_workers(&mut rt, &script);
        let end = finish(&mut vm(&program), &mut rt);
        assert!(
            matches!(end, VmStep::Stopped(StopEnd {reason: StopReason::Error(ref info), ..}) if info.stop == Stop::Runtime(benitoite_vm::runtime::RuntimeError::ReleasedResourceUsed {kind: ResourceKind::FileWriter})),
            "{end:?}"
        );
        assert!(jobs.borrow().is_empty());
        assert_eq!(std::fs::read(dir.0.join("output")).unwrap(), b"");
        consumed(&script);
    }
}

builtin! {
    /// 解放の失敗を実物の解放の枠へ渡す。
    name = "Test.openFailingWriter",
    io fn open_failing_writer(ctx, path: &'c str, mode: Value<'e>) -> IoReply<'e> {
        let _ = (ctx, path, mode);
        Ok(IoReply::Wait(IoWait::Worker(WorkerWait::new(Lend::Nothing, |_| (), failing_writer_done))))
    }
}
fn failing_writer_done<'c, 'e>(
    ctx: &mut IoCtx<'c, 'e>,
    _: (),
    _: &[Value<'e>],
) -> Result<Value<'e>, Stop> {
    let site = ctx.site();
    let id =
        ctx.services()
            .register_resource(ResourceKind::FileWriter, Box::new(FailRelease), site);
    ctx.alloc_fields(FieldsKind::Ctor, tags::RESULT_OK, &[Value::Resource(id)])
}

builtin! {
    /// 書き込みの失敗を実物の Writer で起こすため、読み取り専用で開く。
    name = "Test.openReadonlyWriter",
    io fn open_readonly_writer(ctx, path: &'c str, mode: Value<'e>) -> IoReply<'e> {
        let _ = mode;
        let mut ctx = ctx;
        let path = ctx.services().working_directory().join(path);
        Ok(IoReply::Wait(IoWait::Worker(WorkerWait::new(
            Lend::Nothing,
            move |_| File::open(path).map_err(IoFailure::from),
            open_writer_done,
        ))))
    }
}

// 関門: write の Error を扱っても、失敗した Writer の with の解放は同じ文の ReleaseFailed になる。
// 偽の解放のテストでは write と失敗の保存がつながらない。本物の File と VM を使う。
#[test]
fn with_failed_writer_reports_release_failure_unless_explicitly_closed() {
    let dir = TempDir::new();
    std::fs::write(dir.0.join("readonly"), "original").unwrap();
    // 処理系を通さず、同じ読み取り専用の File への書き込みの失敗から期待する文を作る。
    let expected_reason = File::open(dir.0.join("readonly"))
        .unwrap()
        .write_all(&vec![b'x'; 20_000])
        .unwrap_err()
        .to_string();
    for close in [false, true] {
        let body = if close {
            r#"bind result <- File.closeWriter(w)
 return match result with
  case Result.Error(e) -> match IOError.kind(e) with
   case IOErrorKind.Other -> if IOError.message(e) = reason then Result.Ok(()) else Result.Error("reason") end if
   case _ -> Result.Error("kind")
  end match
  case _ -> Result.Error("close succeeded")
 end match"#
        } else {
            "return Result.Ok(())"
        };
        let program = compile(&format!(
            r#"{IMPORTS}
function main() -> Result[Unit,String] uses File.Write,State
 with w = try File.openWriter(path: "readonly",mode: File.WriteMode.Replace) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda) do
  bind reason <- match File.write(writer: w,text: String.repeat(s: "x",n: 20000)) with
   case Result.Error(e) -> IOError.message(e)
   case _ -> return Result.Error("write succeeded")
  end match
  {body}
 end with
end function
"#
        ));
        for mode in [ExecMode::Direct, ExecMode::Request] {
            let script = ScheduleHandle::new([], false);
            let (mut rt, _) = runtime(&dir.0, mode, &script);
            permit_workers(&mut rt, &script);
            rt.builtin_overrides.insert(
                benitoite_core::builtin_catalog::lookup_builtin("Benitoite.IO.File.openWriter")
                    .unwrap(),
                &open_readonly_writer::DECL,
            );
            let end = finish(&mut vm(&program), &mut rt);
            if close {
                assert_eq!(end, VmStep::Finished(MainOutcome::Ok));
            } else {
                let VmStep::Stopped(StopEnd {
                    reason: StopReason::Error(info),
                    ..
                }) = end
                else {
                    panic!("expected failed release")
                };
                let Stop::Runtime(benitoite_vm::runtime::RuntimeError::ReleaseFailed(failures)) =
                    info.stop
                else {
                    panic!("wrong stop")
                };
                assert_eq!(failures.len(), 1);
                assert_eq!(failures[0].kind, ResourceKind::FileWriter);
                assert_eq!(failures[0].reason, expected_reason);
            }
            assert_eq!(std::fs::read(dir.0.join("readonly")).unwrap(), b"original");
            consumed(&script);
        }
    }
}

// 関門: 明示の close の Error を扱った後の with は成功し、close しない with は ReleaseFailed。
// 外部の解放の失敗だけを差し替え、VM の待ちと解放の枠は本物を使う（01-10「Release failure」）。
#[test]
fn with_reports_release_failure_unless_close_has_already_returned_it() {
    let dir = TempDir::new();
    for close in [false, true] {
        let body = if close {
            r#"
 bind result <- File.closeWriter(w)
 return match result with
  case Result.Error(e) -> match IOError.kind(e) with
   case IOErrorKind.Other -> if IOError.message(e) = "fake flush failure" then Result.Ok(()) else Result.Error("reason") end if
   case _ -> Result.Error("kind")
  end match
  case _ -> Result.Error("close succeeded")
 end match
"#
        } else {
            "return Result.Ok(())"
        };
        let program = compile(&format!(
            r#"{IMPORTS}
function main() -> Result[Unit,String] uses File.Write,State
 with w = try File.openWriter(path: "unused",mode: File.WriteMode.Replace) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda) do
 {body}
 end with
end function
"#
        ));
        for mode in [ExecMode::Direct, ExecMode::Request] {
            let script = ScheduleHandle::new([], false);
            let (mut rt, _) = runtime(&dir.0, mode, &script);
            permit_workers(&mut rt, &script);
            rt.builtin_overrides.insert(
                benitoite_core::builtin_catalog::lookup_builtin("Benitoite.IO.File.openWriter")
                    .unwrap(),
                &open_failing_writer::DECL,
            );
            let end = finish(&mut vm(&program), &mut rt);
            if close {
                assert_eq!(end, VmStep::Finished(MainOutcome::Ok));
            } else {
                let VmStep::Stopped(StopEnd {
                    reason: StopReason::Error(info),
                    ..
                }) = end
                else {
                    panic!("expected failed release")
                };
                let Stop::Runtime(benitoite_vm::runtime::RuntimeError::ReleaseFailed(failures)) =
                    info.stop
                else {
                    panic!("wrong stop")
                };
                assert_eq!(failures.len(), 1);
                assert_eq!(failures[0].kind, ResourceKind::FileWriter);
                assert_eq!(failures[0].reason, "fake flush failure");
                assert!(failures[0].opened_at.is_some());
            }
            consumed(&script);
        }
    }
}

#[derive(Debug)]
struct CountRelease {
    inner: Box<dyn OsResource>,
    count: Arc<Mutex<usize>>,
}
impl OsResource for CountRelease {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self.inner.as_any_mut()
    }
    fn release(self: Box<Self>) -> Result<(), String> {
        *self.count.lock().unwrap() += 1;
        self.inner.release()
    }
}

#[derive(Debug)]
struct ReleaseWorkers {
    inner: ScriptedWorkers,
    hold_release: bool,
    count: Arc<Mutex<usize>>,
    delayed: Rc<RefCell<bool>>,
}
impl benitoite_vm::runtime::sched::parts::WorkerExec for ReleaseWorkers {
    fn wakeup(&self) -> Option<benitoite_vm::runtime::io::event::Wakeup> {
        self.inner.wakeup()
    }
    fn submit(&mut self, mut job: benitoite_vm::runtime::io::ops::WorkerJob) {
        use benitoite_vm::runtime::io::ops::JobWork;
        let hold = self.hold_release && matches!(job.work, JobWork::Release(_));
        job.work = match job.work {
            JobWork::Release(inner) => JobWork::Release(Box::new(CountRelease {
                inner,
                count: Arc::clone(&self.count),
            })),
            JobWork::Builtin(work) => JobWork::Builtin(work),
        };
        if hold {
            self.inner.resource_jobs.borrow_mut().push(job.op);
            self.inner.inner.submit(job);
        } else {
            self.inner.submit(job);
        }
    }
    fn try_recv(&mut self) -> Option<benitoite_vm::runtime::io::ops::Completion> {
        self.inner.try_recv()
    }
    fn idle(&mut self, deadline: Option<u64>) -> benitoite_vm::runtime::sched::parts::IdleWake {
        // 進められるタスクがなくなるまで書き込みまたは解放を保留する。勝者が終わって
        // 取り消しの後始末が完了を待つ位置で進める（設計書 02-09「Resource tracking」）。
        if (self.inner.hold_resources || self.hold_release)
            && !*self.delayed.borrow()
            && let Some(&op) = self.inner.resource_jobs.borrow().first()
        {
            assert_eq!(
                *self.count.lock().unwrap(),
                0,
                "released before cancellation"
            );
            *self.delayed.borrow_mut() = true;
            self.inner.script.allow_worker(op);
        }
        self.inner.idle(deadline)
    }
}
type ResourceJobs = Rc<RefCell<Vec<ExtOpId>>>;
type ReleaseCount = Arc<Mutex<usize>>;
type Delayed = Rc<RefCell<bool>>;

fn release_workers(
    rt: &mut IoRuntime,
    script: &ScheduleHandle,
    hold: bool,
    hold_release: bool,
) -> (ResourceJobs, ReleaseCount, Delayed) {
    let jobs = Rc::new(RefCell::new(Vec::new()));
    let count = Arc::new(Mutex::new(0));
    let delayed = Rc::new(RefCell::new(false));
    let inner = std::mem::replace(&mut rt.parts.workers, script.parts().workers);
    rt.parts.workers = Box::new(ReleaseWorkers {
        inner: ScriptedWorkers {
            inner,
            script: script.clone(),
            hold_resources: hold,
            resource_jobs: Rc::clone(&jobs),
            before_stdin: None,
        },
        hold_release,
        count: Arc::clone(&count),
        delayed: Rc::clone(&delayed),
    });
    (jobs, count, delayed)
}

fn cancellation_program() -> benitoite_core::bytecode::program::CompiledProgram {
    cancellation_program_with_winner("Result.Ok(2)", "")
}

fn cancellation_program_with_winner(
    winner: &str,
    extra_uses: &str,
) -> benitoite_core::bytecode::program::CompiledProgram {
    compile(&format!(
        r#"{IMPORTS}
import Benitoite.Unofficial.IO.Process
function main() -> Result[Unit,String] uses File.Write,State,Clock.Time,Console.Write{extra_uses}
 bind continued <- Reference.new(false)
 bind winner <- Task.race([
  lambda()
   with w = try File.openWriter(path: "output",mode: File.WriteMode.Replace) do
    bind _ <- try File.write(writer: w,text: "written after cancellation")
    Reference.set(reference: continued,value: true)
    Console.write("continued")
    return Result.Ok(1)
   end with
  end lambda,
  lambda() return {winner} end lambda])
 bind value <- match winner with
  case Option.Some(Result.Ok(n)) -> n
  case _ -> 0
 end match
 return if value = 2 and not Reference.get(continued) then Result.Ok(()) else Result.Error("cancelled writer continued") end if
end function
"#
    ))
}

// 関門: 貸した Writer を race で取り消し、返却してから一度だけ書き出す（設計書 02-09「Resource tracking」）。
// ScriptedWorkers が write を保留し、勝者の後に返却を待つ位置で仕事を許す。
#[test]
fn cancelled_write_returns_writer_before_flushing_in_both_io_modes() {
    let dir = TempDir::new();
    let program = cancellation_program();
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let script = ScheduleHandle::new(
            [
                ScheduleStep::PickTask(1),
                ScheduleStep::PickTask(1),
                ScheduleStep::PickTask(2),
            ],
            false,
        );
        let (mut rt, output) = runtime(&dir.0, mode, &script);
        let (jobs, count, delayed) = release_workers(&mut rt, &script, true, false);
        let mut vm = vm(&program);
        assert_eq!(finish(&mut vm, &mut rt), VmStep::Finished(MainOutcome::Ok));
        assert!(*delayed.borrow());
        assert_eq!(jobs.borrow().len(), 1);
        assert_eq!(*count.lock().unwrap(), 1);
        assert_eq!(
            std::fs::read_to_string(dir.0.join("output")).unwrap(),
            "written after cancellation"
        );
        assert!(output.lock().unwrap().is_empty());
        assert!(rt.ops.records.is_empty());
        consumed(&script);
    }
}

// 関門: 子タスクの die も、貸し出し中の Writer の返却を待って一度だけ解放する。
// 通常の race の勝者は正常終了するため、全体の停止中に資源を捨てる退行を捕まえない。
// 実際のファイルと既存の仕事の筋書きで、取消し後の継続と書き出しを観測する。
#[test]
fn child_die_waits_for_cancelled_write_and_releases_it_once() {
    let dir = TempDir::new();
    let program = cancellation_program_with_winner(
        "try Result.Error(\"child failure\") or die(\"child context\")",
        ",Process.Exit",
    );
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let script = ScheduleHandle::new(
            [
                ScheduleStep::PickTask(1),
                ScheduleStep::PickTask(1),
                ScheduleStep::PickTask(2),
            ],
            false,
        );
        let (mut rt, output) = runtime(&dir.0, mode, &script);
        let (jobs, count, delayed) = release_workers(&mut rt, &script, true, false);
        let mut vm = vm(&program);
        let VmStep::Stopped(StopEnd {
            reason: StopReason::Exit { code, die_failure },
            release_failures,
        }) = finish(&mut vm, &mut rt)
        else {
            panic!("expected child die");
        };
        assert_eq!(code, 1);
        let failure = die_failure.unwrap();
        assert_eq!(failure.cause, "\"child failure\"");
        assert_eq!(failure.message.as_deref(), Some("child context"));
        let source = program.sources.get(failure.at.file).unwrap();
        assert_eq!(
            source
                .text()
                .get(failure.at.start.0 as usize..failure.at.end.0 as usize)
                .unwrap(),
            b"try Result.Error(\"child failure\") or die(\"child context\")"
        );
        assert!(release_failures.is_empty());
        assert!(*delayed.borrow());
        assert_eq!(jobs.borrow().len(), 1);
        assert_eq!(*count.lock().unwrap(), 1);
        assert_eq!(
            std::fs::read_to_string(dir.0.join("output")).unwrap(),
            "written after cancellation"
        );
        assert!(output.lock().unwrap().is_empty());
        assert!(rt.ops.records.is_empty());
        assert!(rt.queue.live.is_empty());
        assert!(!rt.queue.has_outstanding());
        consumed(&script);
    }
}

// 関門: 要求の方式で外側に公開した write を、送り出す前に race が取り消す。
// 貸した後のテストでは、期限切れの要求が本体を呼ぶ退行を捕まえられない（設計書 02-09「IO executor」）。
#[test]
fn outstanding_write_cancelled_by_race_is_never_invoked_or_lent() {
    let dir = TempDir::new();
    let program = cancellation_program();
    let script = ScheduleHandle::new(
        [
            ScheduleStep::PickTask(1),
            ScheduleStep::PickTask(1),
            ScheduleStep::PickTask(2),
        ],
        false,
    );
    let (mut rt, output) = runtime(&dir.0, ExecMode::Request, &script);
    let (jobs, count, _) = release_workers(&mut rt, &script, false, false);
    let mut vm = vm(&program);
    let VmStep::Requests(open) = vm.run(&mut rt) else {
        panic!("open request missing")
    };
    assert_eq!(open.len(), 1);
    vm.serve_request(&mut rt, open[0]);
    let VmStep::Requests(write) = vm.run(&mut rt) else {
        panic!("write request missing")
    };
    assert_eq!(write.len(), 1);
    assert!(jobs.borrow().is_empty());
    assert_eq!(finish(&mut vm, &mut rt), VmStep::Finished(MainOutcome::Ok));
    vm.serve_request(&mut rt, write[0]);
    assert!(jobs.borrow().is_empty());
    assert_eq!(*count.lock().unwrap(), 1);
    assert_eq!(std::fs::read(dir.0.join("output")).unwrap(), b"");
    assert!(output.lock().unwrap().is_empty());
    assert!(rt.ops.records.is_empty());
    consumed(&script);
}

// 関門: closeWriter を待つタスクを取り消すと、with で束縛していないリソースでは
// そのタスクが始めた解放の失敗だけを、他の close が先に受け取らなければ捨てる。
// 他の呼び手が始めた解放の失敗は残す。with の失敗は後の close か枠で一度だけ報告する
// （設計書 01-10「Release failure」、02-09「Resource tracking」）。親の with も守る。
// 書き込み待ちや、後で close しないテストでは理由の残留を捕まえられない。
// 取り消された呼び手を先に選ぶ行だけでは、待っていた別の呼び手が失敗を受け取る
// 経路を守れない。未報告の理由を渡さず成功に変える退行を、選ぶ順序を変えた行で捕まえる。
// 本番の差し込み口は加えず、解放の外部の仕事だけを保留する。
#[test]
fn cancelled_close_failure_is_discarded_only_for_unbound_starter_in_both_io_modes() {
    let dir = TempDir::new();
    let rows = [
        (
            "parent bind: later close succeeds",
            r#"bind w <- try File.openWriter(path: "unused",mode: File.WriteMode.Replace) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)"#,
            r#"bind _ <- File.closeWriter(w)
   Reference.set(reference: continued,value: true)
   return Result.Ok(1)"#,
            "return File.closeWriter(w) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)",
            vec![0, 1, 2],
            Some(MainOutcome::Ok),
        ),
        (
            "parent with: block reports failure",
            r#"with w = try File.openWriter(path: "unused",mode: File.WriteMode.Replace) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda) do"#,
            r#"bind _ <- File.closeWriter(w)
   Reference.set(reference: continued,value: true)
   return Result.Ok(1)"#,
            "return Result.Ok(())\n end with",
            vec![0, 1, 2],
            None,
        ),
        (
            "parent with: later close receives failure once",
            r#"with w = try File.openWriter(path: "unused",mode: File.WriteMode.Replace) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda) do"#,
            r#"bind _ <- File.closeWriter(w)
   Reference.set(reference: continued,value: true)
   return Result.Ok(1)"#,
            r#"bind r <- File.closeWriter(w) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)
 return r
 end with"#,
            vec![0, 1, 2],
            Some(MainOutcome::Error("fake flush failure".into())),
        ),
        (
            "child bind: cancellation discards failure",
            "",
            r#"bind w <- try File.openWriter(path: "unused",mode: File.WriteMode.Replace)
   bind _ <- File.closeWriter(w)
   Reference.set(reference: continued,value: true)
   return Result.Ok(1)"#,
            "return Result.Ok(())",
            vec![1, 1, 2],
            Some(MainOutcome::Ok),
        ),
        (
            "child with: cancellation reports failure",
            "",
            r#"with w = try File.openWriter(path: "unused",mode: File.WriteMode.Replace) do
    bind _ <- File.closeWriter(w)
    Reference.set(reference: continued,value: true)
    return Result.Ok(1)
   end with"#,
            "return Result.Ok(())",
            vec![1, 1, 2],
            None,
        ),
        (
            "cancelled waiter preserves surviving starter failure",
            r#"bind w <- try File.openWriter(path: "unused",mode: File.WriteMode.Replace) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)
 with group = TaskGroup.open() do
 bind b <- TaskGroup.spawn(group: group,action: lambda() return File.closeWriter(w) end lambda)"#,
            r#"bind _ <- File.closeWriter(w)
   Reference.set(reference: continued,value: true)
   return Result.Ok(1)"#,
            "return Task.await(b) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)\n end with",
            vec![0, 1, 2, 3, 2],
            Some(MainOutcome::Error("fake flush failure".into())),
        ),
        (
            "cancelled starter discards failure before surviving waiter",
            r#"bind w <- try File.openWriter(path: "unused",mode: File.WriteMode.Replace) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)
 with group = TaskGroup.open() do
 bind b <- TaskGroup.spawn(group: group,action: lambda() return File.closeWriter(w) end lambda)"#,
            r#"bind _ <- File.closeWriter(w)
   Reference.set(reference: continued,value: true)
   return Result.Ok(1)"#,
            "return Task.await(b) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)\n end with",
            vec![0, 2, 1, 3, 2],
            Some(MainOutcome::Ok),
        ),
        (
            "surviving waiter receives failure before cancelled starter",
            r#"bind w <- try File.openWriter(path: "unused",mode: File.WriteMode.Replace) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)
 with group = TaskGroup.open() do
 bind b <- TaskGroup.spawn(group: group,action: lambda() return File.closeWriter(w) end lambda)"#,
            r#"bind _ <- File.closeWriter(w)
   Reference.set(reference: continued,value: true)
   return Result.Ok(1)"#,
            "return Task.await(b) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)\n end with",
            vec![0, 2, 1, 3, 1],
            Some(MainOutcome::Error("fake flush failure".into())),
        ),
    ];
    for (name, before, body, after, picks, expected) in rows {
        let program = compile(&format!(
            r#"{IMPORTS}
function main() -> Result[Unit,String] uses File.Write,State,Clock.Time
 bind continued <- Reference.new(false)
 {before}
 bind winner <- Task.race([
  lambda()
   {body}
  end lambda,
  lambda() return Result.Ok(2) end lambda])
 bind value <- match winner with
  case Option.Some(Result.Ok(n)) -> n
  case _ -> 0
 end match
 if value <> 2 or Reference.get(continued) then
  return Result.Error("cancelled close continued")
 end if
 {after}
end function
"#
        ));
        for mode in [ExecMode::Direct, ExecMode::Request] {
            let script =
                ScheduleHandle::new(picks.iter().copied().map(ScheduleStep::PickTask), false);
            let (mut rt, _) = runtime(&dir.0, mode, &script);
            let (jobs, count, delayed) = release_workers(&mut rt, &script, false, true);
            rt.builtin_overrides.insert(
                benitoite_core::builtin_catalog::lookup_builtin("Benitoite.IO.File.openWriter")
                    .unwrap(),
                &open_failing_writer::DECL,
            );
            let end = finish(&mut vm(&program), &mut rt);
            if let Some(expected) = &expected {
                assert_eq!(
                    end,
                    VmStep::Finished(expected.clone()),
                    "{name}, {mode:?}: {:?}",
                    script.record()
                );
            } else {
                let VmStep::Stopped(StopEnd {
                    reason: StopReason::Error(info),
                    release_failures,
                }) = &end
                else {
                    panic!(
                        "{name}: expected failed release in {mode:?}: {end:?}, {:?}",
                        script.record()
                    )
                };
                let Stop::Runtime(benitoite_vm::runtime::RuntimeError::ReleaseFailed(failures)) =
                    &info.stop
                else {
                    panic!(
                        "{name}: wrong stop in {mode:?}: {end:?}, {:?}",
                        script.record()
                    )
                };
                assert_eq!(failures.len(), 1, "{name}, {mode:?}: {end:?}");
                assert_eq!(
                    failures[0].kind,
                    ResourceKind::FileWriter,
                    "{name}, {mode:?}"
                );
                assert_eq!(failures[0].reason, "fake flush failure", "{name}, {mode:?}");
                assert!(failures[0].opened_at.is_some(), "{name}, {mode:?}");
                assert!(release_failures.is_empty(), "{name}, {mode:?}: {end:?}");
            }
            assert!(*delayed.borrow(), "{name}, {mode:?}: {:?}", script.record());
            assert_eq!(jobs.borrow().len(), 1, "{name}, {mode:?}");
            assert_eq!(*count.lock().unwrap(), 1, "{name}, {mode:?}");
            let record = script.record();
            assert!(record.error.is_none(), "{name}, {mode:?}: {record:?}");
            assert_eq!(record.remaining, 0, "{name}, {mode:?}: {record:?}");
        }
    }
}

// File の実応答と資源表を、Lean が読む正規 ID 付きの記録にする。
#[test]
fn resource_trace_file_reader() {
    use benitoite_vm::runtime::io::resource_trace_test::{self as trace, Call, Event, Trace};
    use benitoite_vm::vm::state::RunState;
    use benitoite_vm::vm::unwind::{ReleaseLog, UnwindCause, UnwindStep, unwind_release};
    use serde_json::{Value as Json, json};

    let dir = TempDir::new();
    std::fs::write(dir.0.join("trace.txt"), "line\n").unwrap();
    let script = ScheduleHandle::new([], false);
    let (mut io, _) = runtime(&dir.0, ExecMode::Direct, &script);
    let mut run = RunState::new(VmConfig::default(), 0, crate::builtins::funcs::PARTS, None);
    let mut trace = Trace::new();
    let owner = TaskId {
        index: 0,
        generation: 0,
    };
    let snapshot = |table: &ResourceTable, id| {
        trace::snapshot(
            "reader",
            trace::closed(table, id),
            None,
            Json::Null,
            false,
            None,
        )
    };
    Heap::new(HeapConfig::default()).epoch(|ctx| {
        let path = ctx.alloc_str("trace.txt", "test").unwrap();
        let opened = io_call(
            ctx,
            &mut io,
            &mut run.resources,
            &open_reader::DECL,
            &[path],
        )
        .unwrap();
        let id = payload(ctx, opened, tags::RESULT_OK).as_resource().unwrap();
        assert_eq!(run.resources.kind(id), Some(ResourceKind::FileReader));
        let issued = trace.issue(id);
        trace.record(Call {
            key: "File.openReader",
            kind: "io",
            id,
            argument: "trace.txt",
            before: Json::Null,
            after: snapshot(&run.resources, id),
            result: trace::result("issued", json!(issued)),
            event: Event::Io,
            targets: &["trace.txt"],
        });

        for expected_start in [true, false] {
            let before = snapshot(&run.resources, id);
            let was_closed = trace::closed(&run.resources, id);
            let mut services = BorrowedStateServices {
                current_task: owner,
                resources: &mut run.resources,
                scheduler: &mut run.scheduler,
            };
            let StateReply::Done(value) = close_reader(
                CallCtx::new(ctx, None, Some(&mut services), None)
                    .state_ctx()
                    .unwrap(),
                id,
            )
            .unwrap() else {
                panic!("close waited")
            };
            assert!(matches!(payload(ctx, value, tags::RESULT_OK), Value::Unit));
            let is_closed = trace::closed(&run.resources, id);
            let started = !was_closed && is_closed;
            assert_eq!(started, expected_start);
            trace.record(Call {
                key: "File.closeReader",
                kind: "close",
                id,
                argument: "",
                before,
                after: snapshot(&run.resources, id),
                result: trace::result("ok", Json::Null),
                event: Event::explicit_close(is_closed),
                targets: &[],
            });
        }
        let before = snapshot(&run.resources, id);
        let was_closed = trace::closed(&run.resources, id);
        let mut log = ReleaseLog::default();
        let step = unwind_release(
            ctx,
            &mut run,
            owner,
            id,
            benitoite_vm::vm::InstrRef {
                proto: benitoite_core::bytecode::program::ProtoIdx(0),
                pc: 0,
            },
            UnwindCause::Return,
            &mut log,
        )
        .unwrap();
        assert!(matches!(step, UnwindStep::Popped));
        assert!(log.failures.is_empty());
        trace.record(Call {
            key: "with.release",
            kind: "automatic",
            id,
            argument: "",
            before,
            after: snapshot(&run.resources, id),
            result: trace::result("ok", Json::Null),
            event: Event::automatic(was_closed, trace::closed(&run.resources, id)),
            targets: &[],
        });
    });
    trace.write("file-reader");
}

fn writer_trace_snapshot(
    resources: &mut ResourceTable,
    id: ResourceId,
    path: &str,
) -> serde_json::Value {
    use benitoite_vm::runtime::io::resource_trace_test as trace;

    let closed = trace::closed(resources, id);
    let failure = if closed {
        None
    } else {
        let ResourceContent::Os(Some(handle)) =
            &mut resources.entries.get_mut(&id).unwrap().content
        else {
            panic!("writer missing")
        };
        let writer = handle.as_any_mut().downcast_mut::<FileWriter>().unwrap();
        writer
            .failure
            .as_ref()
            .map(|failure| failure.reason.as_str())
    };
    trace::snapshot(
        "writer",
        closed,
        failure,
        serde_json::Value::Null,
        false,
        Some(path),
    )
}

#[test]
fn resource_trace_file_writer() {
    use benitoite_vm::runtime::io::resource_trace_test::{self as trace, Call, Event, Trace};
    use serde_json::{Value as Json, json};

    let dir = TempDir::new();
    std::fs::write(dir.0.join("readonly"), "original").unwrap();
    let script = ScheduleHandle::new([], false);
    let (mut io, _) = runtime(&dir.0, ExecMode::Direct, &script);
    let mut resources = ResourceTable::default();
    let mut scheduler = Scheduler::default();
    let mut trace = Trace::new();
    Heap::new(HeapConfig::default()).epoch(|ctx| {
        let bad = register_readonly_writer(&mut resources, &dir.0);
        trace.seed(bad, writer_trace_snapshot(&mut resources, bad, "readonly"));
        let path = ctx.alloc_str("output", "test").unwrap();
        let opened = io_call(
            ctx,
            &mut io,
            &mut resources,
            &open_writer::DECL,
            &[path, Value::Tag(CtorTag(tags::FILE_WRITE_MODE_REPLACE))],
        )
        .unwrap();
        let good = payload(ctx, opened, tags::RESULT_OK).as_resource().unwrap();
        trace.seed(good, writer_trace_snapshot(&mut resources, good, "output"));
        let flush_error = register_readonly_writer(&mut resources, &dir.0);
        trace.seed(
            flush_error,
            writer_trace_snapshot(&mut resources, flush_error, "readonly"),
        );

        let large = "x".repeat(20_000);
        for (id, path, text, fails) in [
            (bad, "readonly", large.as_str(), true),
            (bad, "readonly", "later", true),
            (good, "output", "buffered", false),
            (flush_error, "readonly", "buffered", false),
        ] {
            let before = writer_trace_snapshot(&mut resources, id, path);
            let data = ctx.alloc_str(text, "test").unwrap();
            let result = io_call(
                ctx,
                &mut io,
                &mut resources,
                &write::DECL,
                &[Value::Resource(id), data],
            )
            .unwrap();
            let result = if fails {
                let error = payload(ctx, result, tags::RESULT_ERROR);
                trace::result(
                    "ioError",
                    json!(ctx.str(ctx.field(error, 0).unwrap()).unwrap()),
                )
            } else {
                assert!(matches!(payload(ctx, result, tags::RESULT_OK), Value::Unit));
                trace::result("ok", Json::Null)
            };
            trace.record(Call {
                key: "File.write",
                kind: "io",
                id,
                argument: text,
                before,
                after: writer_trace_snapshot(&mut resources, id, path),
                result,
                event: Event::Io,
                targets: &[path],
            });
        }
        assert_eq!(std::fs::read(dir.0.join("output")).unwrap(), b"");
        for (id, path, fails) in [
            (bad, "readonly", true),
            (good, "output", false),
            (flush_error, "readonly", true),
        ] {
            let before = writer_trace_snapshot(&mut resources, id, path);
            let result = finish_close(ctx, &mut resources, &mut scheduler, id);
            let result = if fails {
                assert_eq!(error_kind(ctx, result), tags::IO_ERROR_KIND_OTHER);
                let error = payload(ctx, result, tags::RESULT_ERROR);
                trace::result(
                    "ioError",
                    json!(ctx.str(ctx.field(error, 0).unwrap()).unwrap()),
                )
            } else {
                assert!(matches!(payload(ctx, result, tags::RESULT_OK), Value::Unit));
                trace::result("ok", Json::Null)
            };
            trace.record(Call {
                key: "File.closeWriter",
                kind: "close",
                id,
                argument: "",
                before,
                after: writer_trace_snapshot(&mut resources, id, path),
                result,
                event: Event::explicit_close(trace::closed(&resources, id)),
                targets: &[],
            });
        }
    });
    assert_eq!(std::fs::read(dir.0.join("readonly")).unwrap(), b"original");
    assert_eq!(std::fs::read(dir.0.join("output")).unwrap(), b"buffered");
    trace.write("file-writer");
}
