//! IO の要求と完了を、待ちと予算の終わりの冷たい境界で処理する（設計書 02-09「IO executor」）。
use super::*;
use crate::runtime::Stream;
use crate::runtime::io::ops::{
    self, Accepted, Completion, JobWork, LentOwned, OpKind, OpRecord, Outcome, WorkerJob,
};
use crate::runtime::io::output::WriteFailure;
use crate::runtime::io::resources::{LendResult, ReleaseStart};
use crate::runtime::io::services::IoView;
use crate::runtime::io::{DispatchAction, Request, RequestPhase, STDIN_LEND, WaitPoint};
use crate::vm::builtin_iface::{IoWait, Lend, OutputWaitKind, WorkerWait};

#[cold]
#[inline(never)]
pub(in crate::vm::dispatch) fn publish(
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    locals: &LoopLocals<'_>,
    rt: &mut IoRuntime,
    op: &'static crate::vm::builtin_iface::BuiltinDecl,
    #[cfg(any(test, feature = "test-hooks"))] id: benitoite_core::builtin_catalog::BuiltinId,
) -> Result<Control, Stop> {
    #[cfg(any(test, feature = "test-hooks"))]
    let op = rt.builtin_overrides.get(&id).copied().unwrap_or(op);
    locals.save(state.frame_mut()?);
    park(state, WaitReason::Response)?;
    rt.queue.publish(
        state.current_task,
        op,
        InstrRef {
            proto: locals.proto,
            pc: locals.pc,
        },
    );
    crate::vm::dispatch::notify_alloc(
        state,
        ctx,
        crate::vm::profile::AllocSite::At(InstrRef {
            proto: locals.proto,
            pc: locals.pc,
        }),
    );
    Ok(Control::Return)
}

#[cold]
#[inline(never)]
#[doc(hidden)]
pub fn reflect_cancellation(state: &mut RunState, rt: &mut IoRuntime) -> Result<(), Stop> {
    if std::mem::take(&mut state.scheduling.expire_io) {
        rt.queue.expire_all();
        rt.stdin_waiters.clear();
        rt.sleeps.clear();
        rt.stdout.cancel_all_pending();
        rt.stderr.cancel_all_pending();
        rt.output_sites.clear();
        rt.sleep_timers.clear();
        rt.ops.detach_all();
        for timer in std::mem::take(&mut rt.readiness.op_timers).into_values() {
            rt.readiness.retries.remove(&timer);
            state.scheduler.remove_timer(timer);
        }
    }
    for task in std::mem::take(&mut state.scheduling.cancelled_io) {
        rt.queue.expire_task(task);
        for op in rt.ops.task_operations(task) {
            let kind = rt.ops.records.get(&op).map(|record| record.kind);
            if kind == Some(OpKind::Readiness) {
                // 準備の待ちは対応と記録を消し、共有リソースの生きた待ちは残す。
                // （設計書 02-09「Task waiting and cancellation」）
                clear_ready(state, rt, op)?;
                rt.ops.remove_readiness(op)?;
            }
        }
        rt.ops.detach_task(task);
        rt.stdin_waiters.retain(|&id| id != task);
        if let Some(timer) = rt.sleep_timers.remove(&task) {
            rt.sleeps.remove(&timer);
        }
        rt.stdout.cancel_pending(task);
        rt.stderr.cancel_pending(task);
        rt.output_sites.remove(&task);
    }
    Ok(())
}

fn operands(
    program: &CompiledProgram,
    site: InstrRef,
) -> Result<benitoite_core::bytecode::program::BuiltinCallOperands, Stop> {
    let instruction = program
        .proto(site.proto)
        .and_then(|p| p.code.get(usize::try_from(site.pc).ok()?))
        .copied()
        .ok_or_else(|| missing("IO instruction missing"))?;
    program
        .builtin_call_operands(instruction)
        .ok_or_else(|| missing("IO operands missing"))
}
// 待つ呼び出しの範囲も命令の参照から読み、再開時に同じ列を使う
// （設計書 02-08「IO instructions」）。
fn call_ranges<'p>(
    program: &'p CompiledProgram,
    state: &RunState,
    ctx: &NoGcCtx<'_>,
    task: TaskId,
    site: InstrRef,
) -> Result<crate::vm::builtin_iface::RangeRefs<'p>, Stop> {
    let call = operands(program, site)?;
    let reference = program
        .builtin(call.builtin)
        .ok_or_else(|| missing("IO builtin ranges missing"))?;
    let values = call_values(program, state, ctx, task, site, true)?;
    resolve_call_ranges(program, reference, &values)
}
fn args<'e>(
    program: &CompiledProgram,
    state: &RunState,
    ctx: &NoGcCtx<'e>,
    task: TaskId,
    site: InstrRef,
) -> Result<Operands<'e>, Stop> {
    call_values(program, state, ctx, task, site, false)
}
fn call_values<'e>(
    program: &CompiledProgram,
    state: &RunState,
    ctx: &NoGcCtx<'e>,
    task: TaskId,
    site: InstrRef,
    hidden: bool,
) -> Result<Operands<'e>, Stop> {
    let call = operands(program, site)?;
    let value = object(state, ctx, task)?;
    let task = ctx
        .host::<TaskObj>(value)
        .ok_or_else(|| missing("IO task missing"))?;
    let segment = task
        .stack
        .segments
        .last()
        .ok_or_else(|| missing("IO segment missing"))?;
    let frame = segment
        .calls
        .last()
        .ok_or_else(|| missing("IO frame missing"))?;
    if frame.proto != site.proto || frame.pc != site.pc {
        return Err(missing("IO frame changed"));
    }
    let start = frame
        .base
        .checked_add(u32::from(call.args_start))
        .ok_or_else(|| missing("IO argument overflow"))?;
    let count = if hidden {
        let reference = program
            .builtin(call.builtin)
            .ok_or_else(|| missing("IO builtin missing"))?;
        call.arg_count
            .checked_add(reference.hidden)
            .ok_or_else(|| missing("IO argument count overflow"))?
    } else {
        call.arg_count
    };
    let end = start
        .checked_add(u32::from(count))
        .ok_or_else(|| missing("IO argument overflow"))?;
    let slots = segment
        .regs
        .get(index(start)?..index(end)?)
        .ok_or_else(|| missing("IO arguments missing"))?;
    let mut values = Operands::new(slots.len());
    for (dst, slot) in values.as_mut_slice().iter_mut().zip(slots) {
        *dst = ctx.load(slot);
    }
    Ok(values)
}

#[cold]
#[inline(never)]
pub(super) fn write_result<'e>(
    program: &CompiledProgram,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'e>,
    task: TaskId,
    site: InstrRef,
    result: Value<'e>,
) -> Result<(), Stop> {
    let call = operands(program, site)?;
    let value = object(state, ctx, task)?;
    ctx.host_mut::<TaskObj, _>(value, |task, slots| -> Result<(), Stop> {
        let segment = task
            .stack
            .segments
            .last_mut()
            .ok_or_else(|| missing("IO segment missing"))?;
        let frame = segment
            .calls
            .last_mut()
            .ok_or_else(|| missing("IO frame missing"))?;
        if frame.proto != site.proto || frame.pc != site.pc {
            return Err(missing("IO result frame changed"));
        }
        let dst = frame
            .base
            .checked_add(u32::from(call.result))
            .ok_or_else(|| missing("IO result overflow"))?;
        let next = site
            .pc
            .checked_add(1)
            .ok_or_else(|| missing("IO pc overflow"))?;
        // 書き込みと位置の更新を一続きにする。回収が見るのは次の命令の入口だけである（設計書 02-08「IO instructions」）。
        slots.store(
            segment
                .regs
                .get_mut(index(dst)?)
                .ok_or_else(|| missing("IO result missing"))?,
            result,
        );
        frame.pc = next;
        Ok(())
    })
    .ok_or_else(|| missing("IO result task missing"))??;
    crate::vm::dispatch::notify_alloc(
        state,
        ctx,
        crate::vm::profile::AllocSite::Parked {
            task,
            at: Some(site),
        },
    );
    Ok(())
}

fn waiting(state: &RunState, task: TaskId, reason: WaitReason) -> bool {
    state
        .scheduler
        .waiting
        .get(&task)
        .is_some_and(|w| w.reason == reason)
}
fn repark(
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    task: TaskId,
    from: WaitReason,
    to: WaitReason,
) -> Result<(), Stop> {
    state.scheduler.repark(task, from, to)?;
    let value = object(state, ctx, task)?;
    ctx.host_mut::<TaskObj, _>(value, |t, _| {
        if matches!(t.state, TaskState::Waiting(_)) {
            t.state = TaskState::Waiting(to);
        }
    })
    .ok_or_else(|| missing("reparked task missing"))?;
    crate::vm::profile::on_repark(state, ctx, task, to);
    Ok(())
}
fn fail_task(
    state: &mut RunState,
    ctx: &NoGcCtx<'_>,
    task: TaskId,
    site: InstrRef,
    stop: Stop,
) -> Result<(), Stop> {
    // タスクを失敗にする全ての呼出し（`serve`・Worker の完了・`resume_lender`・`poll_outputs`・要求の引き渡し）に
    // 共通の確かめ。古い参照から生じた誤りより、ヒープの不具合を先にする（機能 `heap-safe`）。
    #[cfg(feature = "heap-safe")]
    let stop = crate::vm::dispatch::prefer_heap_fault(state, ctx, stop);
    if state.stopping.is_none() {
        let value = object(state, ctx, task)?;
        let task_obj = ctx
            .host::<TaskObj>(value)
            .ok_or_else(|| missing("failed IO task missing"))?;
        let frames = task_obj
            .stack
            .segments
            .iter()
            .rev()
            .flat_map(|s| {
                s.calls.iter().rev().map(|f| crate::vm::FrameRecord {
                    proto: f.proto,
                    call_site: f.call_site,
                    pc: f.pc,
                })
            })
            .collect();
        state.stopping = Some(StopReason::Error(crate::vm::StopInfo {
            stop,
            at: Some(site),
            frames,
            spawns: state
                .scheduling
                .spawns
                .get(&task)
                .map_or_else(Vec::new, |s| s.records()),
            deadlock: Vec::new(),
        }));
    }
    Ok(())
}

#[cold]
#[inline(never)]
pub(in crate::vm) fn serve(
    program: &CompiledProgram,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    rt: &mut IoRuntime,
    id: crate::vm::RequestId,
) -> Result<(), Stop> {
    reflect_cancellation(state, rt)?;
    let Some(req) = rt.queue.take_for_serve(id) else {
        return Ok(());
    };
    if !waiting(state, req.task, WaitReason::Response) {
        return Err(missing("request task is not waiting for response"));
    }
    let (task, site) = (req.task, req.site);
    let result = serve_inner(program, state, ctx, rt, req);
    if let Err(stop) = result {
        fail_task(state, ctx, task, site, stop)?;
    }
    if state.stopping.is_some() {
        // handler 表の関数が止めた（`Process.exit`・誤り）。直接の呼出しの形では、要求元のタスクの列を停止の手順の
        // 始めの列にする（設計書 02-08「Profiler sampling」の Shutdown）。
        crate::vm::profile::note_stop_task(state, task, site);
        begin_stop_all(state, ctx)?;
        reflect_cancellation(state, rt)?;
    }
    Ok(())
}
#[cold]
#[inline(never)]
fn serve_inner(
    program: &CompiledProgram,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    rt: &mut IoRuntime,
    mut req: Request,
) -> Result<(), Stop> {
    let args = args(program, state, ctx, req.task, req.site)?;
    // Request は外側へ渡す前に所有した情報を使い、Direct はこの呼び出しで所有する。
    // 応答を待つ間のヒープの値を読み直さない（設計書 02-08「IO instructions」）。
    let die_failure = match req.die_failure.take() {
        Some(report) => Some(report),
        None => own_exit_report(program, state, ctx, &req)?,
    };
    rt.output_task = req.task;
    let ranges = call_ranges(program, state, ctx, req.task, req.site)?;
    // 古い参照を読んだ引数で外への作用を始めない（機能 `heap-safe`）。
    #[cfg(feature = "heap-safe")]
    if let Some(stop) = crate::vm::dispatch::heap_fault_stop(ctx) {
        return Err(stop);
    }
    let reply = {
        let mut view = IoView {
            rt,
            resources: &mut state.resources,
        };
        let mut call =
            CallCtx::new(ctx, Some(&mut view), None, Some(req.site)).with_ranges(ranges.as_slice());
        (req.op.raw)(&mut call, &args)
    };
    // 操作の中で子や保存した Slot を読んで記録した不具合を、成功・失敗の両方で結果より先にする
    // （機能 `heap-safe`）。結果の書き戻し、待ちの登録、終了の理由へ進まない。
    #[cfg(feature = "heap-safe")]
    let reply = crate::vm::dispatch::heap_fault_result(state, ctx, reply);
    let reply = reply?;
    match reply {
        Reply::Done(value) => {
            write_result(program, state, ctx, req.task, req.site, value)?;
            state.scheduler.wake_if(req.task, WaitReason::Response);
            // 直接の呼出しの形で直ちに終わった `IO` の後の読み込み（設計書 02-08「Profiler sampling」）。
            if state.profiler.is_some() {
                crate::vm::profile::sample_after_served(state, ctx, req.task, req.site);
            }
        }
        Reply::Wait(WaitRequest::Io(IoWait::Worker(work))) => {
            submit(state, ctx, rt, req, work, WaitReason::Response)?
        }
        Reply::Wait(WaitRequest::Io(IoWait::Readiness { resource, interest })) => {
            let op = state.scheduler.new_ext_op_id();
            rt.ops.check_insert(op)?;
            repark(
                state,
                ctx,
                req.task,
                WaitReason::Response,
                WaitReason::Readiness(op),
            )?;
            rt.ops.insert(
                op,
                OpRecord {
                    kind: OpKind::Readiness,
                    deliver_to: Some(req.task),
                    lent: None,
                    site: Some(req.site),
                },
            );
            rt.readiness.resources.insert(op, resource);
            rt.readiness
                .resource_ops
                .entry(resource)
                .or_default()
                .insert(op);
            state.resources.watch_readiness(resource);
            // 待ちの記録を公開してから OS の登録を行う（設計書 02-09「IO executor」）。
            let armed = crate::runtime::io::http::arm(
                &mut state.resources,
                resource,
                &rt.wakeup,
                interest,
            )?;
            for &token in &armed.tokens {
                rt.readiness.tokens.entry(token).or_default().insert(op);
            }
            rt.readiness.op_tokens.insert(op, armed.tokens);
            if let Some(deadline) = armed.deadline {
                let timer = state.scheduler.new_timer_id();
                rt.readiness.retries.insert(timer, op);
                rt.readiness.op_timers.insert(op, timer);
                state.scheduler.add_timer(deadline, timer, req.task);
            }
        }
        Reply::Wait(WaitRequest::Io(IoWait::Sleep { millis })) => {
            let timer = state.scheduler.new_timer_id();
            let deadline = rt
                .parts
                .clock
                .monotonic_millis()
                .checked_add(millis)
                .ok_or_else(|| missing("sleep deadline overflow"))?;
            repark(
                state,
                ctx,
                req.task,
                WaitReason::Response,
                WaitReason::Timer(timer),
            )?;
            state.scheduler.add_timer(deadline, timer, req.task);
            rt.sleeps.insert(timer, (req.task, req.site));
            rt.sleep_timers.insert(req.task, timer);
        }
        Reply::Wait(WaitRequest::Io(IoWait::Output { stream, kind })) => {
            if kind != OutputWaitKind::Capacity {
                return Err(missing("builtin returned output flush wait"));
            }
            repark(
                state,
                ctx,
                req.task,
                WaitReason::Response,
                WaitReason::Output(stream, kind),
            )?;
            rt.output_sites.insert(req.task, req.site);
        }
        Reply::Exit(status) => {
            if state.stopping.is_none() {
                state.stopping = Some(StopReason::Exit {
                    code: status.0,
                    die_failure: if status.0 == 1 { die_failure } else { None },
                });
            }
        }
        Reply::Wait(_) | Reply::SpawnTasks(_) => {
            return Err(missing("IO reply has unsupported wait or spawn"));
        }
    }
    Ok(())
}

// 値を区間の外へ出さず、所有した文字列だけを返す。
fn own_exit_report(
    program: &CompiledProgram,
    state: &RunState,
    ctx: &NoGcCtx<'_>,
    req: &Request,
) -> Result<Option<crate::vm::DieFailure>, Stop> {
    let report = program
        .proto(req.site.proto)
        .ok_or_else(|| missing("exit report prototype missing"))?
        .exit_reports
        .get(index(req.site.pc)?)
        .copied()
        .ok_or_else(|| missing("exit report table entry missing"))?;
    let Some(report) = report else {
        return Ok(None);
    };
    let reference = program
        .builtin(operands(program, req.site)?.builtin)
        .ok_or_else(|| missing("exit report builtin missing"))?;
    let args = args(program, state, ctx, req.task, req.site)?;
    if Some(reference.id)
        != benitoite_core::builtin_catalog::lookup_builtin("Benitoite.IO.Process.exit")
        || !matches!(args.as_ref(), [Value::Int(1)])
    {
        return Err(missing("exit report requires canonical Process.exit(1)"));
    }
    let task = object(state, ctx, req.task)?;
    let segment = ctx
        .host::<TaskObj>(task)
        .and_then(|task| task.stack.segments.last())
        .ok_or_else(|| missing("exit report task stack missing"))?;
    let frame = segment
        .calls
        .last()
        .ok_or_else(|| missing("exit report frame missing"))?;
    let string = |reg: u16| -> Result<String, Stop> {
        if u32::from(reg) >= frame.size {
            return Err(missing("exit report register outside window"));
        }
        let absolute = frame
            .base
            .checked_add(u32::from(reg))
            .ok_or_else(|| missing("exit report register overflow"))?;
        let slot = segment
            .regs
            .get(index(absolute)?)
            .ok_or_else(|| missing("exit report register missing"))?;
        ctx.str(ctx.load(slot))
            .map(str::to_owned)
            .ok_or_else(|| missing("exit report requires String"))
    };
    Ok(Some(crate::vm::DieFailure {
        cause: string(report.cause_reg)?,
        message: report.message_reg.map(string).transpose()?,
        at: report.span,
    }))
}

#[cold]
#[inline(never)]
fn submit(
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    rt: &mut IoRuntime,
    req: Request,
    work: WorkerWait,
    from: WaitReason,
) -> Result<(), Stop> {
    if work.needs_output_flush() {
        // 再開時は既に完了した出力を待ち直さない。貸し出しの待ちも出力の後である（設計書 02-09「Built-in operations and handler tables」）。
        let streams: &[Stream] = match from {
            WaitReason::Output(Stream::Stdout, OutputWaitKind::Flush) => &[Stream::Stderr],
            WaitReason::Output(Stream::Stderr, OutputWaitKind::Flush) | WaitReason::Lend(_) => &[],
            WaitReason::Response => &[Stream::Stdout, Stream::Stderr],
            WaitReason::Worker(_)
            | WaitReason::Timer(_)
            | WaitReason::Readiness(_)
            | WaitReason::Output(_, OutputWaitKind::Capacity)
            | WaitReason::Release(_)
            | WaitReason::TaskEnd(_)
            | WaitReason::Lazy => return Err(missing("invalid wait before output flush")),
        };
        for &stream in streams {
            let port = match stream {
                Stream::Stdout => &mut rt.stdout,
                Stream::Stderr => &mut rt.stderr,
            };
            port.request_transfer();
            if port
                .flush_pending()
                .map_err(|failure| output_failure(stream, failure))?
            {
                port.flush_target(req.task);
                rt.queue.check_park_request(&req)?;
                let task = req.task;
                rt.queue.park_request(req, RequestPhase::AwaitFlush(work));
                return repark(
                    state,
                    ctx,
                    task,
                    from,
                    WaitReason::Output(stream, OutputWaitKind::Flush),
                );
            }
        }
    }
    let (op, lent) = match work.lend() {
        Lend::Nothing => (state.scheduler.new_ext_op_id(), LentOwned::Nothing),
        Lend::Stdin => {
            let Some(reader) = rt.stdin.take() else {
                rt.stdin_waiters.push_back(req.task);
                return await_lend(state, ctx, rt, req, work, from, STDIN_LEND);
            };
            (state.scheduler.new_ext_op_id(), LentOwned::Stdin(reader))
        }
        Lend::Resource(id) => {
            state.resources.check_lend(id)?;
            let op = state.scheduler.new_ext_op_id();
            match state.resources.lend(id, op, req.task) {
                LendResult::Lent(handle) => (op, LentOwned::Resource(id, handle)),
                LendResult::MustWait => return await_lend(state, ctx, rt, req, work, from, id),
                LendResult::Released(kind) => {
                    return Err(Stop::Runtime(RuntimeError::ReleasedResourceUsed { kind }));
                }
            }
        }
    };
    rt.ops.check_insert(op)?;
    repark(state, ctx, req.task, from, WaitReason::Worker(op))?;
    rt.ops.insert(
        op,
        OpRecord {
            kind: OpKind::Worker,
            deliver_to: Some(req.task),
            lent: match &lent {
                LentOwned::Resource(id, _) => Some(*id),
                LentOwned::Nothing | LentOwned::Stdin(_) => None,
            },
            site: Some(req.site),
        },
    );
    rt.parts.workers.submit(WorkerJob {
        op,
        work: JobWork::Builtin(work),
        lent,
    });
    Ok(())
}
fn await_lend(
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    rt: &mut IoRuntime,
    req: Request,
    work: WorkerWait,
    from: WaitReason,
    resource: crate::runtime::heap::ResourceId,
) -> Result<(), Stop> {
    rt.queue.check_park_request(&req)?;
    let task = req.task;
    rt.queue
        .park_request(req, RequestPhase::AwaitLend(resource, work));
    repark(state, ctx, task, from, WaitReason::Lend(resource))
}
fn resume_lender(
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    rt: &mut IoRuntime,
    task: TaskId,
    resource: crate::runtime::heap::ResourceId,
) -> Result<bool, Stop> {
    let reason = WaitReason::Lend(resource);
    if !waiting(state, task, reason) {
        return Ok(false);
    }
    let request = rt
        .queue
        .take_task_request(task)
        .ok_or_else(|| missing("lender request missing"))?;
    let RequestPhase::AwaitLend(id, work) = request.phase else {
        return Err(missing("lender request phase mismatch"));
    };
    if id != resource {
        return Err(missing("lender resource mismatch"));
    }
    let site = request.req.site;
    let submitted = submit(state, ctx, rt, request.req, work, reason);
    #[cfg(feature = "heap-safe")]
    let submitted = crate::vm::dispatch::heap_fault_result(state, ctx, submitted);
    if let Err(stop) = submitted {
        fail_task(state, ctx, task, site, stop)?;
        begin_stop_all(state, ctx)?;
        reflect_cancellation(state, rt)?;
    }
    Ok(true)
}
fn resume_resource(
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    rt: &mut IoRuntime,
    id: crate::runtime::heap::ResourceId,
    all: bool,
) -> Result<(), Stop> {
    while let Some(task) = state.resources.pop_waiter(id) {
        if resume_lender(state, ctx, rt, task, id)? && !all {
            break;
        }
    }
    Ok(())
}
fn output_failure(stream: Stream, failure: WriteFailure) -> Stop {
    match failure {
        WriteFailure::Io(reason) => Stop::Runtime(RuntimeError::WriteFailed { stream, reason }),
        WriteFailure::Panicked(report) => internal(&report.message),
    }
}

#[cold]
#[inline(never)]
fn poll_outputs(
    program: &CompiledProgram,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    rt: &mut IoRuntime,
) -> Result<(), Stop> {
    reflect_cancellation(state, rt)?;
    for stream in [Stream::Stdout, Stream::Stderr] {
        let (tasks, failure) = match stream {
            Stream::Stdout => rt.stdout.poll(),
            Stream::Stderr => rt.stderr.poll(),
        };
        for task in tasks {
            let reason = WaitReason::Output(stream, OutputWaitKind::Capacity);
            let (site, result) = if waiting(state, task, reason) {
                let site = rt
                    .output_sites
                    .remove(&task)
                    .ok_or_else(|| missing("output capacity site missing"))?;
                let result = match &failure {
                    Some(failure) => Err(output_failure(stream, failure.clone())),
                    None => {
                        write_result(program, state, ctx, task, site, Value::Unit)?;
                        state.scheduler.wake_if(task, reason);
                        Ok(())
                    }
                };
                (site, result)
            } else {
                let reason = WaitReason::Output(stream, OutputWaitKind::Flush);
                if !waiting(state, task, reason) {
                    continue;
                }
                let request = rt
                    .queue
                    .take_task_request(task)
                    .ok_or_else(|| missing("output flush request missing"))?;
                let RequestPhase::AwaitFlush(work) = request.phase else {
                    return Err(missing("output flush phase mismatch"));
                };
                let site = request.req.site;
                let result = match &failure {
                    Some(failure) => Err(output_failure(stream, failure.clone())),
                    None => submit(state, ctx, rt, request.req, work, reason),
                };
                (site, result)
            };
            #[cfg(feature = "heap-safe")]
            let result = crate::vm::dispatch::heap_fault_result(state, ctx, result);
            if let Err(stop) = result {
                fail_task(state, ctx, task, site, stop)?;
                begin_stop_all(state, ctx)?;
                reflect_cancellation(state, rt)?;
            }
        }
    }
    Ok(())
}

#[cold]
#[inline(never)]
#[doc(hidden)]
pub fn boundary(
    program: &CompiledProgram,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    rt: &mut IoRuntime,
    at: WaitPoint,
) -> Result<(), Stop> {
    reflect_cancellation(state, rt)?;
    if state.stopping.is_some() && !state.scheduling.stopping {
        begin_stop_all(state, ctx)?;
        reflect_cancellation(state, rt)?;
    }
    dispatch_pending(program, state, ctx, rt, at)?;
    // この境界の繰り返しでは cancelled_io は増えず、止める手順の枝も記録を消さないため、集めた操作の記録は残る。
    let mut readiness = ready_ops(state, rt).into_iter();
    loop {
        while let Some((id, op, resource)) = state.resources.take_release_job() {
            rt.ops.check_insert(op)?;
            rt.ops.insert(
                op,
                OpRecord {
                    kind: OpKind::Release(id),
                    deliver_to: None,
                    lent: None,
                    site: None,
                },
            );
            rt.parts.workers.submit(WorkerJob {
                op,
                work: JobWork::Release(resource),
                lent: LentOwned::Nothing,
            });
        }
        let Some(completion) = readiness
            .next()
            .map(|op| Completion {
                op,
                outcome: Outcome::Ready,
                returned: LentOwned::Nothing,
            })
            .or_else(|| rt.parts.workers.try_recv())
        else {
            break;
        };
        if matches!(completion.outcome, Outcome::Ready) {
            clear_ready(state, rt, completion.op)?;
        }
        ops::check_completion(&rt.ops, &state.resources, &completion)?;
        let accepted =
            ops::accept_completion(&mut rt.ops, &mut state.resources, &mut rt.stdin, completion);
        for event in accepted {
            match event {
                Accepted::Returned(id) => resume_resource(state, ctx, rt, id, false)?,
                Accepted::StartRelease(id) => {
                    state.resources.check_release(id)?;
                    let op = state.scheduler.new_ext_op_id();
                    if let ReleaseStart::Done(result) = state.resources.request_release(id, op) {
                        state.resources.finish_release(id, result);
                        state.scheduler.wake_all(WaitReason::Release(id));
                        resume_resource(state, ctx, rt, id, true)?;
                    }
                }
                Accepted::ReleaseFinished(id) => {
                    state.scheduler.wake_all(WaitReason::Release(id));
                    resume_resource(state, ctx, rt, id, true)?;
                }
                Accepted::Bug(report) => {
                    state.fail(internal(&report.message), None);
                    rt.worker_bug = Some(report);
                    begin_stop_all(state, ctx)?;
                    reflect_cancellation(state, rt)?;
                }
                Accepted::Deliver {
                    task,
                    op,
                    site,
                    outcome,
                } => {
                    if !waiting(state, task, WaitReason::Worker(op))
                        && !waiting(state, task, WaitReason::Readiness(op))
                    {
                        continue;
                    }
                    let site = site.ok_or_else(|| missing("completion site missing"))?;
                    if matches!(outcome, Outcome::Ready) {
                        retry_request(program, state, ctx, rt, task, op, site)?;
                        continue;
                    }
                    let result = complete(program, state, ctx, rt, task, site, outcome);
                    match result {
                        Ok(value) => {
                            write_result(program, state, ctx, task, site, value)?;
                            if !state.scheduler.wake_if(task, WaitReason::Worker(op)) {
                                state.scheduler.wake_if(task, WaitReason::Readiness(op));
                            }
                        }
                        Err(stop) => {
                            fail_task(state, ctx, task, site, stop)?;
                            begin_stop_all(state, ctx)?;
                            reflect_cancellation(state, rt)?;
                        }
                    }
                }
                Accepted::Dropped => {}
            }
        }
        while rt.stdin.is_some() {
            let Some(task) = rt.stdin_waiters.pop_front() else {
                break;
            };
            if resume_lender(state, ctx, rt, task, STDIN_LEND)? {
                break;
            }
        }
    }
    poll_outputs(program, state, ctx, rt)?;
    Ok(())
}
// やり直した要求を、同じ境界で実行器へ渡す。
fn dispatch_pending(
    program: &CompiledProgram,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    rt: &mut IoRuntime,
    at: WaitPoint,
) -> Result<(), Stop> {
    match rt.dispatcher.on_wait_point(&mut rt.queue, at) {
        DispatchAction::ServeNow(ids) => {
            for id in ids {
                serve(program, state, ctx, rt, id)?;
            }
        }
        DispatchAction::ReturnToExecutor(ids) => {
            // 所有した文字列を要求の番号に結び付け、完了・取り消しとともに手放す
            // （設計書 02-08「IO instructions」）。
            for id in &ids {
                let req = &mut rt
                    .queue
                    .live
                    .get_mut(id)
                    .ok_or_else(|| missing("outstanding request missing"))?
                    .req;
                let report = own_exit_report(program, state, ctx, req);
                // 終了の報告を読んで記録した不具合は、通常の誤りより先に、IO の位置と枠でタスクを失敗にする。
                // 要求を外へ返さない（機能 `heap-safe`）。
                #[cfg(feature = "heap-safe")]
                if let Some(stop) = crate::vm::dispatch::heap_fault_result(state, ctx, Ok(())).err()
                {
                    let (task, site) = (req.task, req.site);
                    fail_task(state, ctx, task, site, stop)?;
                    begin_stop_all(state, ctx)?;
                    reflect_cancellation(state, rt)?;
                    return Ok(());
                }
                req.die_failure = report?;
            }
            // 要求を外へ返す前に、まだ取り出していない不具合が無いことを確かめる（機能 `heap-safe`）。
            #[cfg(feature = "heap-safe")]
            if let Some(stop) = crate::vm::dispatch::heap_fault_result(state, ctx, Ok(())).err() {
                return Err(stop);
            }
            // 停止が確定した後は、外へ返す要求を新しく作らない。停止の始めに要求を全て失効させるので、標準の部品は
            // ここへ来ないが、差し替えた部品が空の一覧を返し続けても、停止の手順は外へ戻らずに進む（機能 `heap-safe`）。
            #[cfg(feature = "heap-safe")]
            if state.stop_determined() {
                return Ok(());
            }
            if !ids.is_empty() || at == WaitPoint::SlowPath || state.scheduler.ready.is_empty() {
                if let Some(VmStep::Requests(existing)) = &mut state.step {
                    existing.extend(ids);
                } else {
                    state.step = Some(VmStep::Requests(ids));
                }
            }
        }
        DispatchAction::Nothing => {}
    }
    Ok(())
}
fn retry_request(
    program: &CompiledProgram,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    rt: &mut IoRuntime,
    task: TaskId,
    op: crate::runtime::sched::ExtOpId,
    site: InstrRef,
) -> Result<(), Stop> {
    if !waiting(state, task, WaitReason::Readiness(op)) {
        return Ok(());
    }
    let builtin = program
        .builtin(operands(program, site)?.builtin)
        .ok_or_else(|| missing("readiness builtin reference missing"))?;
    let decl = builtin_at(state.builtins, builtin.id)
        .ok_or_else(|| missing("readiness builtin declaration missing"))?;
    repark(
        state,
        ctx,
        task,
        WaitReason::Readiness(op),
        WaitReason::Response,
    )?;
    rt.queue.publish(task, decl, site);
    dispatch_pending(program, state, ctx, rt, WaitPoint::Park)
}
fn clear_ready(
    state: &mut RunState,
    rt: &mut IoRuntime,
    op: crate::runtime::sched::ExtOpId,
) -> Result<(), Stop> {
    if let Some(tokens) = rt.readiness.op_tokens.remove(&op) {
        for token in tokens {
            if let Some(ops) = rt.readiness.tokens.get_mut(&token) {
                ops.remove(&op);
                if ops.is_empty() {
                    rt.readiness.tokens.remove(&token);
                }
            }
        }
    }
    if let Some(timer) = rt.readiness.op_timers.remove(&op) {
        rt.readiness.retries.remove(&timer);
        state.scheduler.remove_timer(timer);
    }
    if let Some(resource) = rt.readiness.resources.remove(&op)
        && let Some(ops) = rt.readiness.resource_ops.get_mut(&resource)
    {
        ops.remove(&op);
        if ops.is_empty() {
            rt.readiness.resource_ops.remove(&resource);
            state.resources.unwatch_readiness(resource);
            crate::runtime::io::http::disarm(&mut state.resources, resource, &rt.wakeup)?;
        }
    }
    Ok(())
}
fn ready_ops(
    state: &RunState,
    rt: &mut IoRuntime,
) -> std::collections::BTreeSet<crate::runtime::sched::ExtOpId> {
    let tokens = if rt.readiness.tokens.is_empty() {
        Vec::new()
    } else {
        crate::runtime::io::event::take_ready(&rt.wakeup)
    };
    ready_for_tokens(state, rt, tokens)
}
// 一つの操作を二度完了させず、配送後の古い知らせを捨てる。
#[doc(hidden)]
pub fn ready_for_tokens(
    state: &RunState,
    rt: &IoRuntime,
    tokens: impl IntoIterator<Item = usize>,
) -> std::collections::BTreeSet<crate::runtime::sched::ExtOpId> {
    let mut ready = std::collections::BTreeSet::new();
    for token in tokens {
        if let Some(ops) = rt.readiness.tokens.get(&token) {
            ready.extend(ops);
        }
    }
    // 解放で登録が外れた資源の待ちもやり直し、解放後の使用の誤りとして起こす。
    for resource in state.resources.closed_readiness() {
        if let Some(ops) = rt.readiness.resource_ops.get(&resource) {
            ready.extend(ops);
        }
    }
    ready.retain(|op| rt.ops.records.contains_key(op));
    ready
}

/// 受け付けの再試行か、閉じる途中の接続の期限の満了を Ready の完了として処理する。
pub(super) fn expire_retry(
    program: &CompiledProgram,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    rt: &mut IoRuntime,
    timer: crate::runtime::sched::TimerId,
) -> Result<(), Stop> {
    let Some(op) = rt.readiness.retries.remove(&timer) else {
        return Ok(());
    };
    rt.readiness.op_timers.remove(&op);
    if !rt.ops.records.contains_key(&op) {
        return Ok(());
    }
    clear_ready(state, rt, op)?;
    let completion = Completion {
        op,
        outcome: Outcome::Ready,
        returned: LentOwned::Nothing,
    };
    ops::check_completion(&rt.ops, &state.resources, &completion)?;
    for accepted in
        ops::accept_completion(&mut rt.ops, &mut state.resources, &mut rt.stdin, completion)
    {
        if let Accepted::Deliver {
            task,
            op,
            site,
            outcome: Outcome::Ready,
        } = accepted
        {
            retry_request(
                program,
                state,
                ctx,
                rt,
                task,
                op,
                site.ok_or_else(|| missing("accept retry site missing"))?,
            )?;
        }
    }
    Ok(())
}

fn complete<'e>(
    program: &CompiledProgram,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'e>,
    rt: &mut IoRuntime,
    task: TaskId,
    site: InstrRef,
    outcome: Outcome,
) -> Result<Value<'e>, Stop> {
    let args = args(program, state, ctx, task, site)?;
    let Outcome::Worker(done) = outcome else {
        return Err(missing("unsupported completion outcome"));
    };
    rt.output_task = task;
    let ranges = call_ranges(program, state, ctx, task, site)?;
    // 待ちの間の回収で古くなった引数で完了の処理を走らせない（機能 `heap-safe`）。
    #[cfg(feature = "heap-safe")]
    if let Some(stop) = crate::vm::dispatch::heap_fault_stop(ctx) {
        return Err(stop);
    }
    #[cfg(not(feature = "heap-safe"))]
    {
        let mut view = IoView {
            rt,
            resources: &mut state.resources,
        };
        let mut call =
            CallCtx::new(ctx, Some(&mut view), None, Some(site)).with_ranges(ranges.as_slice());
        done.complete(&mut call.io_ctx()?, &args)
    }
    // 完了の処理の中で記録した不具合を、成功・失敗の両方で結果より先にする（機能 `heap-safe`）。`call` が
    // `state.resources` を借りるので、完了の処理を内側の区切りで終えてから確かめる。
    #[cfg(feature = "heap-safe")]
    {
        let completed = {
            let mut view = IoView {
                rt,
                resources: &mut state.resources,
            };
            let mut call =
                CallCtx::new(ctx, Some(&mut view), None, Some(site)).with_ranges(ranges.as_slice());
            done.complete(&mut call.io_ctx()?, &args)
        };
        crate::vm::dispatch::heap_fault_result(state, ctx, completed)
    }
}
