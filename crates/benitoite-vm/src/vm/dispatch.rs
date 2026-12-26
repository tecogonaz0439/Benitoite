//! 振り分けのループ（設計書 02-08「Execution procedure」）。命令ごとの処理は設計書 02-07「Instructions」に従う。

mod cell;
mod collections;
#[doc(hidden)]
pub mod handlers;
#[doc(hidden)]
pub mod lazy;
mod numeric;
#[doc(hidden)]
pub mod resource;
#[doc(hidden)]
pub mod tasks;
mod traits;
#[doc(hidden)]
pub mod unwinding;

use benitoite_core::bytecode::instr::Instr;
use benitoite_core::bytecode::program::ProtoIdx;

/// 振り分けのループの局所の状態。
#[derive(Clone, Copy, Debug)]
pub struct LoopLocals<'p> {
    pub proto: ProtoIdx,
    /// 実行中の原型の命令の並び（設計書 02-07「Instructions」）
    pub code: &'p [Instr],
    /// 次に実行する命令の位置
    pub pc: u32,
    /// 窓の先頭（実行中の区画の `regs` の中の位置）
    pub base: u32,
}

/// 振り分けのループが区間を閉じて出る理由。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LoopExit {
    /// 回収のために区間を閉じる。局所の状態は書き戻してある
    Collect,
    /// 実行を終えた、止まった、要求を返すなど、実行関数から戻る
    Return,
}

use crate::runtime::Stop;
use benitoite_core::bytecode::program::CompiledProgram;

use super::frame::CallFrame;

impl<'p> LoopLocals<'p> {
    /// 呼び出しの枠から局所の状態を読む。原型の番号が表にないときは `Stop::Internal`。
    pub fn load(program: &'p CompiledProgram, frame: &CallFrame) -> Result<LoopLocals<'p>, Stop> {
        let proto = program
            .proto(frame.proto)
            .ok_or_else(|| missing("prototype missing"))?;
        Ok(LoopLocals {
            proto: frame.proto,
            code: &proto.code,
            pc: frame.pc,
            base: frame.base,
        })
    }
    /// 局所の状態を呼び出しの枠に書き戻す（`pc` を書く）。
    pub fn save(&self, frame: &mut CallFrame) {
        frame.pc = self.pc;
    }
}

use super::arithmetic;
use super::builtin_call::{BuiltinTable, builtin_at};
use super::external_host::ExternalFailure;
use crate::runtime::heap::{CtorTag, FieldsKind, NoGcCtx, Slot, Value};
use crate::runtime::{ResourceError, RuntimeError, equal, list};
use crate::vm::builtin_iface::{CallCtx, Capability, Reply, WaitRequest};
use benitoite_core::builtin_catalog::table::tags;
use benitoite_core::bytecode::instr::Opcode;
use benitoite_core::bytecode::program::{
    BuiltinRefIdx, CaptureSource, ConstDesc, ConstIdx, CtorIdx, MainKind, Proto,
};

use super::budget::SlowPathEnd;
use super::state::{RunState, internal};
use super::{InstrRef, MainOutcome, StopEnd, StopReason, Vm, VmConfig, VmStep};
use crate::runtime::io::services::IoRuntime;
use std::sync::atomic::{AtomicBool, Ordering};

// 失敗の説明の確保を、命令ごとの正常な経路へ展開しない（設計書 07-02「Performance gate」）。
#[cold]
#[inline(never)]
fn missing(message: &'static str) -> Stop {
    internal(message)
}

// 原型と窓の大きさは、呼び出しなどの境目でだけ読み直す（設計書 02-08「Execution procedure」）。
struct ActiveProto<'p> {
    proto: &'p Proto,
    size: u32,
}

// `LoopLocals` の欄を増やさず、原型への参照と窓の大きさを一緒に切り替える（設計書 02-08「Execution procedure」）。
#[doc(hidden)]
pub struct Cursor<'p> {
    #[doc(hidden)]
    pub locals: LoopLocals<'p>,
    active: ActiveProto<'p>,
    interrupt: Option<&'p AtomicBool>,
}
impl<'p> Cursor<'p> {
    #[doc(hidden)]
    pub fn load(
        program: &'p CompiledProgram,
        frame: &CallFrame,
        interrupt: Option<&'p AtomicBool>,
    ) -> Result<Self, Stop> {
        let proto = program
            .proto(frame.proto)
            .ok_or_else(|| missing("prototype missing"))?;
        Ok(Self {
            locals: LoopLocals {
                proto: frame.proto,
                code: &proto.code,
                pc: frame.pc,
                base: frame.base,
            },
            interrupt,
            active: ActiveProto {
                proto,
                size: frame.size,
            },
        })
    }
}

struct CallTarget<'p, 'e> {
    value: Value<'e>,
    index: ProtoIdx,
    proto: &'p Proto,
    arity: u16,
}

#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn active_window(
    segment: &mut super::frame::Segment,
    base: u32,
    size: u32,
) -> Result<&mut [Slot], Stop> {
    let end = base
        .checked_add(size)
        .ok_or_else(|| missing("window overflow"))?;
    segment
        .regs
        .get_mut(index(base)?..index(end)?)
        .ok_or_else(|| missing("window missing"))
}

#[derive(Clone, Copy)]
#[doc(hidden)]
pub enum Control {
    Jumped,
    Next,
    Reload,
    Collect,
    Return,
}

// 印への参照と IO の可変の借用を分け、panic の巻き戻しでも読み口を戻す。
// 最後の出力の転送を終えるまでシグナルの登録を保つ。
struct InterruptLease<'a> {
    rt: &'a mut IoRuntime,
    source: Box<dyn crate::runtime::io::services::InterruptSource>,
}

impl Drop for InterruptLease<'_> {
    fn drop(&mut self) {
        std::mem::swap(&mut self.rt.interrupt, &mut self.source);
    }
}

// 区間の外側は回収と不具合の取り出しだけを受け持つ。命令の振り分けはここ一つに置く
// （設計書 02-08「Execution procedure」）。
#[doc(hidden)]
pub fn run_epoch(
    program: &CompiledProgram,
    config: VmConfig,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    rt: &mut IoRuntime,
) -> LoopExit {
    loop {
        if state.scheduling.switch.is_some() || !state.scheduling.active {
            let switched = tasks::switch(program, state, ctx, rt);
            // 切り替えはタスクの表の Slot を読む。通常の誤りより、成功のときも、ヒープの不具合を先にする
            // （機能 `heap-safe`）。
            #[cfg(feature = "heap-safe")]
            let switched = heap_fault_result(state, ctx, switched);
            if let Err(stop) = switched {
                if state.scheduling.stopping {
                    tasks::stop_without_progress(state, ctx, stop);
                    return LoopExit::Return;
                }
                state.fail(stop, None);
                if !state.scheduling.active {
                    let begun = tasks::begin_stop_all(state, ctx);
                    #[cfg(feature = "heap-safe")]
                    let begun = heap_fault_result(state, ctx, begun);
                    if let Err(stop) = begun {
                        // 停止の対象を数えられない不整合では、進められないタスクを残さずに終える（機能 `heap-safe`）。
                        #[cfg(feature = "heap-safe")]
                        {
                            tasks::stop_without_progress(state, ctx, stop);
                            return LoopExit::Return;
                        }
                        #[cfg(not(feature = "heap-safe"))]
                        state.fail(stop, None);
                    }
                    state.scheduling.switch = Some(super::state::Switch::Done);
                    continue;
                }
            }
            // 停止が確定した後は、まだ返していない要求を返さず、停止の手順を続ける（機能 `heap-safe`）。
            #[cfg(feature = "heap-safe")]
            if matches!(state.step, Some(VmStep::Requests(_))) && state.stop_determined() {
                state.step = None;
                continue;
            }
            if state.step.is_some() {
                return LoopExit::Return;
            }
            if !state.scheduling.active && ctx.collect_requested() {
                let cleared = clear_dead_registers(program, state, ctx);
                #[cfg(feature = "heap-safe")]
                let cleared = heap_fault_result(state, ctx, cleared);
                if let Err(stop) = cleared {
                    state.fail(stop, None);
                }
                return LoopExit::Collect;
            }
        }
        // 待ちの処理はこの呼び出しの外で行う。計算中だけ読み口を別に所有して、
        // 印への参照と IO の可変の借用を両立させる。
        let exit = {
            let source = std::mem::replace(
                &mut rt.interrupt,
                Box::new(crate::runtime::run::NoInterrupt),
            );
            let lease = InterruptLease { rt, source };
            if !state.external_started && !program.externals.functions.is_empty() {
                // エンジンは EXT まで作らず、借り出した読み口の共有の印だけを保存する。
                state.external_interrupt = lease.source.shared_flag();
            }
            run_until_exit(program, config, state, ctx, lease.rt, lease.source.flag())
        };
        if state.scheduling.switch.is_some() {
            continue;
        }
        if exit != LoopExit::Collect {
            return exit;
        }
        // 呼び出しの前・戻りの後・停止の途中の出口をここに集め、区間を閉じる前に
        // 回収済みの対象を指す Slot が窓に残らないようにする（設計書 02-08「Causes and handling of frame unwinding」）。
        let cleared = clear_dead_registers(program, state, ctx);
        #[cfg(feature = "heap-safe")]
        let cleared = heap_fault_result(state, ctx, cleared);
        match cleared {
            Ok(()) => return LoopExit::Collect,
            Err(stop) => state.fail(stop, None),
        }
        // 不整合を見つけた検証用の構成では、次の周回で停止の手順へ進む。
        // その途中の回収も同じ出口を通す（設計書 02-08「Shutdown procedure」）。
    }
}

#[doc(hidden)]
pub fn run_until_exit(
    program: &CompiledProgram,
    config: VmConfig,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    rt: &mut IoRuntime,
    interrupt: Option<&AtomicBool>,
) -> LoopExit {
    if state.stopping.is_some() {
        return cleanup(state, ctx);
    }
    if (state.unwinding.is_some() || state.returning.is_some())
        && let Some(exit) = handlers::resume_return(program, state, ctx, interrupt)
    {
        return exit;
    }
    let mut cursor = match state
        .frame()
        .and_then(|f| Cursor::load(program, f, interrupt))
    {
        Ok(cursor) => cursor,
        Err(stop) => {
            state.fail(stop, None);
            return cleanup(state, ctx);
        }
    };
    loop {
        let at = InstrRef {
            proto: cursor.locals.proto,
            pc: cursor.locals.pc,
        };
        #[cfg(feature = "heap-safe")]
        let determined_before = state.stop_determined();
        let result = execute(program, config, state, ctx, rt, &mut cursor);
        #[cfg(feature = "heap-safe")]
        let result = heap_fault_first(state, ctx, determined_before, result);
        match result {
            Ok(Control::Next) => match cursor.locals.pc.checked_add(1) {
                Some(pc) => cursor.locals.pc = pc,
                None => {
                    state.fail(missing("pc overflow"), Some(at));
                    return cleanup(state, ctx);
                }
            },
            Ok(Control::Reload) => {
                if state.stopping.is_some() {
                    return cleanup(state, ctx);
                }
                match state
                    .frame()
                    .and_then(|f| Cursor::load(program, f, interrupt))
                {
                    Ok(next) => cursor = next,
                    Err(stop) => {
                        state.fail(stop, Some(at));
                        return cleanup(state, ctx);
                    }
                }
            }
            Ok(Control::Jumped) => {}
            Ok(Control::Collect) => return LoopExit::Collect,
            Ok(Control::Return) => return LoopExit::Return,
            Err(stop) => return handlers::fail_instruction(state, ctx, &cursor, at, stop),
        }
    }
}

/// 命令の中でヒープが記録した不具合を、命令の結果より先に停止の理由にする（機能 `heap-safe`。
/// 設計書 02-09「Memory management」）。古い参照を読むと内部の層は `Value::Unit` を返すので、命令はその値で
/// 別の誤りを返すか、成功して次の命令へ進みうる。どちらの場合も不具合を誤りにして命令の失敗の経路へ渡す。
/// 規則は `settle_step_fault` に置く。
#[cfg(feature = "heap-safe")]
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn heap_fault_first(
    state: &mut RunState,
    ctx: &NoGcCtx<'_>,
    determined_before: bool,
    result: Result<Control, Stop>,
) -> Result<Control, Stop> {
    match heap_fault_stop(ctx) {
        None => result,
        Some(stop) => match settle_step_fault(state, stop, determined_before) {
            None => result,
            Some(stop) => Err(stop),
        },
    }
}

/// 区間の中の一歩（命令、戻りの再開）の後に取り出したヒープの不具合を扱う（機能 `heap-safe`）。
/// 一歩の前から停止の理由が確定していれば（`RunState::stop_determined`）、理由・位置・枠を保ち、不具合は
/// `late_heap_faults` に残して `None` を返す（設計書 02-08「Shutdown procedure」）。
/// 停止の理由を置く所（検査の命令、外の関数の戻り、IO の応答）は、理由を置く前に不具合を調べるので、一歩の中で
/// 置かれた理由は、ふつう不具合より後のものではない。取り消すのは検査の失敗だけに限る: 検査は読んだ値を比べた
/// 結果なので、古い値を読めば失敗になりうる。取り消すときは、付随の検査の失敗の記録も外す。ほかの理由（中断・
/// 終了・誤り）は読んだ値から生じたとは限らないので取り消さず、確定した理由として保ち、不具合は記録に残す。
#[cfg(feature = "heap-safe")]
#[cold]
#[inline(never)]
pub(super) fn settle_step_fault(
    state: &mut RunState,
    stop: Stop,
    determined_before: bool,
) -> Option<Stop> {
    if determined_before {
        state.record_late_heap_fault(stop);
        return None;
    }
    match state.stopping.take() {
        None => {}
        Some(StopReason::CheckFailed(_)) => state.check_failure = None,
        Some(reason) => {
            state.stopping = Some(reason);
            state.record_late_heap_fault(stop);
            return None;
        }
    }
    Some(stop)
}

/// 区間の中で記録した、まだ取り出していないヒープの不具合を取り出し、停止の理由にする（機能 `heap-safe`）。
/// 説明は内部の層が種類を頭に付けたもので、古い参照なら `stale heap reference` で始まる。
/// 取り出すので、区間の外の取り出し（`Vm::run_io`）は同じ不具合で二度目の停止を記録しない。
#[cfg(feature = "heap-safe")]
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
pub(super) fn heap_fault_stop(ctx: &NoGcCtx<'_>) -> Option<Stop> {
    ctx.take_fault_in_epoch()
        .map(|fault| Stop::Internal(fault.detail))
}

/// 処理の結果（成功でも失敗でも）より、まだ取り出していないヒープの不具合を先にする（機能 `heap-safe`）。
/// 停止の理由が確定していれば、不具合は `late_heap_faults` に残し、結果をそのまま返す。
#[cfg(feature = "heap-safe")]
pub(super) fn heap_fault_result<T>(
    state: &mut RunState,
    ctx: &NoGcCtx<'_>,
    result: Result<T, Stop>,
) -> Result<T, Stop> {
    match heap_fault_stop(ctx) {
        None => result,
        Some(stop) if state.stop_determined() => {
            state.record_late_heap_fault(stop);
            result
        }
        Some(stop) => Err(stop),
    }
}

/// 通常の誤り `stop` より、まだ取り出していないヒープの不具合を先にする（機能 `heap-safe`）。
/// 停止の理由が確定していれば、不具合は `late_heap_faults` に残し、`stop` を返す（確定した理由は置き換わらない）。
#[cfg(feature = "heap-safe")]
pub(super) fn prefer_heap_fault(state: &mut RunState, ctx: &NoGcCtx<'_>, stop: Stop) -> Stop {
    match heap_fault_stop(ctx) {
        None => stop,
        Some(fault) if state.stop_determined() => {
            state.record_late_heap_fault(fault);
            stop
        }
        Some(fault) => fault,
    }
}

// 切替えの位置で印を見たときの冷たい経路。`time` の形で本当の中断の要求が無ければ標本を取って偽を返し、呼び出し側は
// 予算を読まず変えずに同じ命令を続ける。そのほかは中断の停止の手順に入って真を返す（設計書 02-08「Profiler sampling」）。
// 測っていないときと `calls` の形では、印は本当の中断の印なので、前と同じく停止の手順に入る。
#[cold]
#[inline(never)]
pub(crate) fn flag_raised(
    state: &mut RunState,
    locals: Option<&LoopLocals<'_>>,
    at: InstrRef,
) -> Result<bool, Stop> {
    if super::profile::sample_at_switch_point(state, at) {
        return Ok(false);
    }
    super::profile::note_stop_at(state, at);
    interrupt_call(state, locals)?;
    Ok(true)
}

// 呼出しの前の読み取りの冷たい経路。呼び出し側の形を中断だけのときと同じ `return` 一つに保ち、振り分けのループに
// 展開される命令を変えない。標本を取ったら枠を保存して同じ命令を初めからやり直す。やり直しは予算を読む前の位置から
// 始まり、印は消えているので速い経路を通る（設計書 02-08「Profiler sampling」）。
#[cold]
#[inline(never)]
fn switch_point_call(
    state: &mut RunState,
    locals: &LoopLocals<'_>,
    at: InstrRef,
) -> Result<Control, Stop> {
    if super::profile::sample_at_switch_point(state, at) {
        locals.save(state.frame_mut()?);
        return Ok(Control::Reload);
    }
    super::profile::note_stop_at(state, at);
    interrupt_call(state, Some(locals))
}

// 組込みの関数の後の読み込みで印を見たときの冷たい経路。標本を取るか、何もせずに戻る。停止の手順に入らない
// （設計書 02-08「Profiler sampling」）。
#[cold]
#[inline(never)]
fn builtin_flag_raised(state: &mut RunState, locals: &LoopLocals<'_>, instr: Instr) {
    super::profile::sample_after_builtin(
        state,
        InstrRef {
            proto: locals.proto,
            pc: locals.pc,
        },
        super::profile::SampleLeaf::Builtin(BuiltinRefIdx(u32::from(instr.b()))),
    );
}

// 中断の停止処理を通常の呼び出しへ展開しない（設計書 02-08「Task switching」）。
#[cold]
#[inline(never)]
fn interrupt_call(state: &mut RunState, locals: Option<&LoopLocals<'_>>) -> Result<Control, Stop> {
    if state.stopping.is_none() {
        if let Some(locals) = locals {
            locals.save(state.frame_mut()?);
        }
        state.stopping = Some(StopReason::Interrupted);
    }
    Ok(Control::Reload)
}

// 窓以外の根（枠の func、包む枠、根の保存領域）は触れない（設計書 02-08「Causes and handling of frame unwinding」）。
#[doc(hidden)]
pub fn clear_dead_registers(
    program: &CompiledProgram,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
) -> Result<(), Stop> {
    clear_stack(
        program,
        &mut state.stack,
        state.returning.as_ref(),
        |slot| ctx.clear(slot),
    )?;
    let tasks: Vec<_> = state
        .tasks
        .entries
        .iter()
        .filter_map(|e| e.task.as_ref().map(|slot| ctx.load(slot)))
        .collect();
    for value in tasks {
        ctx.host_mut::<super::task::TaskObj, _>(value, |task, slots| {
            clear_stack(program, &mut task.stack, task.returning.as_ref(), |slot| {
                slots.clear(slot)
            })
        })
        .ok_or_else(|| missing("collection task missing"))??;
    }
    Ok(())
}

fn clear_stack(
    program: &CompiledProgram,
    stack: &mut super::frame::TaskStack,
    returning: Option<&super::unwind::ReturnWork>,
    mut clear: impl FnMut(&mut Slot),
) -> Result<(), Stop> {
    let top_segment = stack.segments.len().checked_sub(1);
    // 呼び出しの枠を降ろした後は、最内の呼び出し元も ReturnWork の値をまだ待つ。
    // RETURN 自身の解放の枠を処理中なら、最内の枠は RETURN の入口である（設計書 02-08「Causes and handling of frame unwinding」）。
    // Escaping の最内の枠は ESCAPE の入口か、降ろす途中の呼び出し元である。
    // 区画を抜けた直後には結果を書く予定がなく、分類できないので窓を保つ（設計書 02-08「Causes and handling of frame unwinding」）。
    if returning.is_some_and(|work| work.stage == super::unwind::ReturnStage::Escaping) {
        return Ok(());
    }
    // UnwindWork の区画は通常の再開をせず、ここでは整理せずに保つ。
    let wrapping_return =
        returning.is_some_and(|work| work.stage == super::unwind::ReturnStage::Wrapping);
    for (segment_index, segment) in stack.segments.iter_mut().enumerate() {
        let top_call = segment.calls.len().checked_sub(1);
        for (call_index, frame) in segment.calls.iter_mut().enumerate() {
            let innermost = !wrapping_return
                && Some(segment_index) == top_segment
                && Some(call_index) == top_call;
            let info = frame_live_registers(program, frame, innermost).and_then(|(live, dest)| {
                let end = frame
                    .base
                    .checked_add(frame.size)
                    .ok_or_else(|| missing("window overflow"))?;
                let window = segment
                    .regs
                    .get_mut(index(frame.base)?..index(end)?)
                    .ok_or_else(|| missing("collection window missing"))?;
                Ok((window, live, dest))
            });
            let (window, live, dest) = match info {
                Ok(info) => info,
                Err(stop) => {
                    // 未検証の情報で途中まで消さない。通常の構成は窓全体を保存する。
                    if cfg!(feature = "heap-verify") {
                        return Err(stop);
                    }
                    continue;
                }
            };
            if let Some(proto) = program.proto(frame.proto) {
                for item in proto.live.at(frame.pc) {
                    if let benitoite_core::bytecode::liveness::LiveItem::Builder(local) = item {
                        let slot = frame
                            .builders
                            .get_mut(usize::from(*local))
                            .ok_or_else(|| missing("dead builder slot missing"))?;
                        clear(slot);
                    }
                }
            }
            let mut remaining = live.iter().copied().peekable();
            for (reg, slot) in window.iter_mut().enumerate() {
                let keep = remaining
                    .peek()
                    .is_some_and(|next| usize::from(*next) == reg);
                if keep {
                    remaining.next();
                }
                if !keep || dest.is_some_and(|dest| usize::from(dest) == reg) {
                    clear(slot);
                }
            }
        }
    }
    Ok(())
}

fn frame_live_registers<'p>(
    program: &'p CompiledProgram,
    frame: &CallFrame,
    innermost: bool,
) -> Result<(&'p [u16], Option<u16>), Stop> {
    let proto = program
        .proto(frame.proto)
        .ok_or_else(|| missing("collection prototype missing"))?;
    if index(frame.pc)? >= proto.code.len() {
        return Err(missing("collection pc outside code"));
    }
    let live = proto
        .live
        .live_in_at(frame.pc)
        .ok_or_else(|| missing("live-in information missing"))?;
    let dest = if innermost {
        None
    } else {
        Some(
            frame
                .pc
                .checked_sub(1)
                .and_then(|pc| proto.live.call_write(pc))
                .ok_or_else(|| missing("suspended frame has no call result"))?,
        )
    };
    // 番号は窓の相対位置であり、ret の区画内の位置とは異なる。集合全体を先に
    // 確かめ、異常な番号の前にあるレジスタも保存する（設計書 02-08「Causes and handling of frame unwinding」）。
    if live.iter().any(|reg| u32::from(*reg) >= frame.size)
        || live.iter().zip(live.iter().skip(1)).any(|(a, b)| a >= b)
        || dest.is_some_and(|reg| u32::from(reg) >= frame.size)
    {
        return Err(missing("invalid live-in register order or range"));
    }
    Ok((live, dest))
}

// 検証器のあるデバッグ構成へ強制展開すると一時変数の保存領域が増えるため、
// 強制展開は最適化した構成に限る（設計書 07-02「Performance gate」）。
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
#[doc(hidden)]
pub fn execute<'p, 'e>(
    program: &'p CompiledProgram,
    config: VmConfig,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'e>,
    rt: &mut IoRuntime,
    cursor: &mut Cursor<'p>,
) -> Result<Control, Stop> {
    let instr = *cursor
        .locals
        .code
        .get(index(cursor.locals.pc)?)
        .ok_or_else(|| missing("pc outside code"))?;
    let opcode = instr.opcode().ok_or_else(|| missing("unknown opcode"))?;
    let Cursor { locals, active, .. } = cursor;
    let proto = active.proto;
    let segment = state
        .stack
        .segments
        .last_mut()
        .ok_or_else(|| missing("no active segment"))?;
    let end = locals
        .base
        .checked_add(active.size)
        .ok_or_else(|| missing("window overflow"))?;
    let window = segment
        .regs
        .get_mut(index(locals.base)?..index(end)?)
        .ok_or_else(|| missing("window missing"))?;
    let calls = &mut segment.calls;
    // 引数は使う分岐で復号し、通常のループで state と同時に保持する値を減らす
    // （設計書 07-02「Performance gate」）。命令はこの match で一度だけ判定する。
    macro_rules! binary_values {
        ($decode:expr, $operation:expr) => {{
            let [left, right] = read_pair(ctx, window, instr.b(), instr.c())?;
            let value = ($operation)(($decode)(left)?, ($decode)(right)?)?;
            write(ctx, window, instr.a(), value)?;
        }};
    }
    'fast: {
        match opcode {
            Opcode::BuilderNew
            | Opcode::BuilderAppend
            | Opcode::BuilderAppendAll
            | Opcode::BuilderCopy
            | Opcode::BuilderLength => {
                builder_instruction(ctx, proto, calls, window, instr, opcode)?;
                return Ok(after_alloc(state, ctx, locals));
            }
            Opcode::GetDict => traits::get_dict(program, window, calls, ctx, instr)?,
            Opcode::Dict => {
                traits::dict(program, window, ctx, instr)?;
                return Ok(after_alloc(state, ctx, locals));
            }
            Opcode::Super => {
                traits::super_dict(program, window, ctx, instr)?;
                return Ok(after_alloc(state, ctx, locals));
            }
            Opcode::Method | Opcode::TailMethod => {
                return traits::method(program, config, state, ctx, cursor, instr);
            }
            Opcode::Move => {
                let v = read_one(ctx, window, instr.b())?;
                write(ctx, window, instr.a(), v)?;
            }
            Opcode::LoadK => {
                let k = proto
                    .constant(instr.bx())
                    .ok_or_else(|| missing("constant index missing"))?;
                let cached = state
                    .constants
                    .get(index(k.0)?)
                    .ok_or_else(|| missing("constant cache index missing"))?;
                let desc = program
                    .constant(k)
                    .ok_or_else(|| missing("constant description missing"))?;
                // Integer は根の表へ保存しない即値なので、値の構築と保存をここで終える。
                // 定数表・根の表・レジスタの範囲の検査は省かない（設計書 02-08「Execution procedure」）。
                if let ConstDesc::Int(n) = desc {
                    write(ctx, window, instr.a(), Value::Int(*n))?;
                    return Ok(Control::Next);
                }
                if let Some(slot) = cached {
                    write(ctx, window, instr.a(), ctx.load(slot))?;
                    // 作り終えた定数は確保しない（設計書 02-07「Constant table」）。
                    return Ok(Control::Next);
                }
                if let ConstDesc::Float(n) = desc {
                    write(ctx, window, instr.a(), Value::Float(*n))?;
                    return Ok(Control::Next);
                }
                if !load_k_slow(program, &mut state.constants, ctx, window, instr, k, desc)? {
                    return Ok(Control::Next);
                }
                return Ok(after_alloc(state, ctx, locals));
            }
            Opcode::GetCap => {
                let func = &calls
                    .last()
                    .ok_or_else(|| missing("call frame missing"))?
                    .func;
                let value = ctx
                    .load_field(func, FieldsKind::Func, u32::from(instr.b()))
                    .ok_or_else(|| missing("function value required"))?
                    .ok_or_else(|| missing("capture missing"))?;
                write(ctx, window, instr.a(), value)?;
            }
            Opcode::Closure => {
                build_closure(program, ctx, window, calls, instr)?;
                return Ok(after_alloc(state, ctx, locals));
            }
            Opcode::Call | Opcode::TailCall => {
                let (func, header) = ctx.load_fields_header(reg_ref(window, instr.b())?);
                let target = ProtoIdx(require_func_header(header)?);
                let called = program
                    .proto(target)
                    .ok_or_else(|| missing("called prototype missing"))?;
                if called.num_params != instr.c() || instr.c() > called.num_regs {
                    return Err(missing("call argument count mismatch"));
                }
                let target = CallTarget {
                    value: func,
                    index: target,
                    proto: called,
                    arity: instr.c(),
                };
                return if opcode == Opcode::TailCall {
                    call::<true>(config, state, ctx, cursor, instr, target)
                } else {
                    call::<false>(config, state, ctx, cursor, instr, target)
                };
            }
            Opcode::Handle | Opcode::Perform | Opcode::Resume | Opcode::Escape => break 'fast,
            Opcode::Return => {
                if !segment.others.is_empty() {
                    break 'fast;
                }
                return return_plain(program, state, ctx, cursor, instr);
            }
            Opcode::Ext => return external_call(program, state, ctx, cursor, instr),
            Opcode::Prim | Opcode::Io => {
                if proto
                    .exit_reports
                    .get(index(locals.pc)?)
                    .ok_or_else(|| missing("exit report table entry missing"))?
                    .is_some()
                {
                    check_exit_report(program, ctx, window, instr, opcode)?;
                }
                let reference = program
                    .builtin(BuiltinRefIdx(u32::from(instr.b())))
                    .ok_or_else(|| missing("builtin reference missing"))?;
                match reference.capability {
                    Capability::State if opcode == Opcode::Prim => {
                        return builtin_slow(
                            state,
                            ctx,
                            BuiltinSlow::State {
                                program,
                                cursor,
                                instr,
                                rt,
                            },
                        );
                    }
                    Capability::Io if opcode == Opcode::Io => {}
                    Capability::Pure if opcode == Opcode::Prim => {}
                    Capability::Pure | Capability::State | Capability::Io => {
                        return Err(missing("builtin capability does not match instruction"));
                    }
                }
                if opcode == Opcode::Io && reference.op.is_some() {
                    break 'fast;
                }
                let end = execute_builtin(
                    program,
                    ctx,
                    window,
                    locals,
                    instr,
                    BuiltinServices { rt },
                    state.builtins,
                )?;
                if let BuiltinEnd::Value = end {
                    // 直ちに終わった組込みの関数の後の読み込み。測らないときも印を一度読む
                    // （設計書 02-08「Profiler sampling」）。
                    if cursor
                        .interrupt
                        .is_some_and(|flag| flag.load(Ordering::Relaxed))
                    {
                        builtin_flag_raised(state, locals, instr);
                    }
                    return Ok(after_alloc(state, ctx, locals));
                }
                return finish_builtin(state, ctx, locals, end);
            }
            Opcode::Con | Opcode::ConR => {
                if !build_constructor(program, ctx, window, instr, opcode == Opcode::ConR)? {
                    return Ok(Control::Next);
                }
                return Ok(after_alloc(state, ctx, locals));
            }
            Opcode::List => {
                build_list(ctx, window, instr)?;
                return Ok(after_alloc(state, ctx, locals));
            }
            Opcode::Field => {
                let value = ctx
                    .load_field(
                        reg_ref(window, instr.b())?,
                        FieldsKind::Ctor,
                        u32::from(instr.c()),
                    )
                    .ok_or_else(|| missing("FIELD requires constructor"))?
                    .ok_or_else(|| missing("constructor field missing"))?;
                write(ctx, window, instr.a(), value)?;
            }
            Opcode::Jmp | Opcode::JmpF => {
                let jump = if opcode == Opcode::JmpF {
                    !read_one(ctx, window, instr.a())?
                        .as_bool()
                        .ok_or_else(|| missing("JMPF requires Boolean"))?
                } else {
                    true
                };
                if jump {
                    locals.pc = jump_target(locals, instr.sbx())?;
                    return Ok(Control::Jumped);
                }
            }
            Opcode::Switch => {
                let (v, header) = ctx.load_fields_header(reg_ref(window, instr.a())?);
                let tag = match v.as_tag() {
                    Some(tag) => tag.0,
                    None => match header {
                        Some((FieldsKind::Ctor, tag)) => tag,
                        _ => return Err(missing("SWITCH requires constructor")),
                    },
                };
                let table = proto
                    .switch_table(instr.bx())
                    .ok_or_else(|| missing("switch table missing"))?;
                let offset = table
                    .targets
                    .get(index(tag)?)
                    .copied()
                    .flatten()
                    .or(table.default)
                    .ok_or_else(|| missing("switch has no matching branch"))?;
                locals.pc = jump_target(locals, offset)?;
                return Ok(Control::Jumped);
            }
            Opcode::NegI => {
                let v = integer_value(read_one(ctx, window, instr.b())?)?;
                write(ctx, window, instr.a(), integer_result(v.checked_neg())?)?;
            }
            Opcode::NegF => {
                let v = float_value(read_one(ctx, window, instr.b())?)?;
                write(ctx, window, instr.a(), Value::Float(-v))?;
            }
            Opcode::Not => {
                let v = boolean_value(read_one(ctx, window, instr.b())?)?;
                write(ctx, window, instr.a(), Value::Bool(!v))?;
            }
            Opcode::AddI => binary_values!(integer_value, |x: i64, y: i64| integer_result(
                x.checked_add(y)
            )),
            Opcode::SubI => binary_values!(integer_value, |x: i64, y: i64| integer_result(
                x.checked_sub(y)
            )),
            Opcode::MulI => binary_values!(integer_value, |x: i64, y: i64| integer_result(
                x.checked_mul(y)
            )),
            Opcode::DivI => binary_values!(integer_value, |x, y| arithmetic::int_divide(x, y)
                .map(Value::Int)),
            Opcode::ModI => binary_values!(integer_value, |x, y| arithmetic::int_modulo(x, y)
                .map(Value::Int)),
            Opcode::EqI => binary_values!(integer_value, |x: i64, y: i64| Ok::<_, Stop>(
                Value::Bool(x == y)
            )),
            Opcode::LtI => binary_values!(integer_value, |x: i64, y: i64| Ok::<_, Stop>(
                Value::Bool(x < y)
            )),
            Opcode::LeI => binary_values!(integer_value, |x: i64, y: i64| Ok::<_, Stop>(
                Value::Bool(x <= y)
            )),
            Opcode::EqF => binary_values!(float_value, |x: f64, y: f64| Ok::<_, Stop>(
                Value::Bool(x == y)
            )),
            Opcode::LtF => binary_values!(float_value, |x: f64, y: f64| Ok::<_, Stop>(
                Value::Bool(x < y)
            )),
            Opcode::LeF => binary_values!(float_value, |x: f64, y: f64| Ok::<_, Stop>(
                Value::Bool(x <= y)
            )),
            Opcode::EqC => binary_values!(character_value, |x: char, y: char| Ok::<_, Stop>(
                Value::Bool(x == y)
            )),
            Opcode::LtC => binary_values!(character_value, |x: char, y: char| Ok::<_, Stop>(
                Value::Bool(x < y)
            )),
            Opcode::LeC => binary_values!(character_value, |x: char, y: char| Ok::<_, Stop>(
                Value::Bool(x <= y)
            )),
            Opcode::AddF => binary_values!(float_value, |x: f64, y: f64| Ok::<_, Stop>(
                Value::Float(std::ops::Add::add(x, y))
            )),
            Opcode::SubF => binary_values!(float_value, |x: f64, y: f64| Ok::<_, Stop>(
                Value::Float(std::ops::Sub::sub(x, y))
            )),
            Opcode::MulF => binary_values!(float_value, |x: f64, y: f64| Ok::<_, Stop>(
                Value::Float(std::ops::Mul::mul(x, y))
            )),
            Opcode::DivF => binary_values!(float_value, |x: f64, y: f64| Ok::<_, Stop>(
                Value::Float(std::ops::Div::div(x, y))
            )),
            Opcode::EqS => cold_binary(
                ctx,
                window,
                instr,
                |v| ctx.str(v).ok_or_else(|| missing("string operand required")),
                |x: &str, y: &str| Ok::<_, Stop>(Value::Bool(x == y)),
            )?,
            Opcode::LtS => cold_binary(
                ctx,
                window,
                instr,
                |v| ctx.str(v).ok_or_else(|| missing("string operand required")),
                |x: &str, y: &str| Ok::<_, Stop>(Value::Bool(x < y)),
            )?,
            Opcode::LeS => cold_binary(
                ctx,
                window,
                instr,
                |v| ctx.str(v).ok_or_else(|| missing("string operand required")),
                |x: &str, y: &str| Ok::<_, Stop>(Value::Bool(x <= y)),
            )?,
            Opcode::Concat => {
                let [x, y] = read_pair(ctx, window, instr.b(), instr.c())?;
                let value = ctx
                    .alloc_str_concat(x, y, "+")?
                    .ok_or_else(|| missing("string operand required"))?;
                write(ctx, window, instr.a(), value)?;
                return Ok(after_alloc(state, ctx, locals));
            }
            Opcode::EqB => binary_values!(boolean_value, |x, y| Ok::<_, Stop>(Value::Bool(x == y))),
            Opcode::EqV => cold_binary(ctx, window, instr, Ok::<_, Stop>, |x, y| {
                equal::values_equal(ctx, x, y).map(Value::Bool)
            })?,
            Opcode::AddD => {
                let v = numeric::arithmetic(window, ctx, instr, |x, y| x.checked_add(y))?;
                write(ctx, window, instr.a(), v)?;
                return Ok(after_alloc(state, ctx, locals));
            }
            Opcode::SubD => {
                let v = numeric::arithmetic(window, ctx, instr, |x, y| x.checked_sub(y))?;
                write(ctx, window, instr.a(), v)?;
                return Ok(after_alloc(state, ctx, locals));
            }
            Opcode::MulD => {
                let v = numeric::arithmetic(window, ctx, instr, |x, y| x.checked_mul(y))?;
                write(ctx, window, instr.a(), v)?;
                return Ok(after_alloc(state, ctx, locals));
            }
            Opcode::DivD => {
                let v = numeric::arithmetic(window, ctx, instr, |x, y| x.checked_div(y))?;
                write(ctx, window, instr.a(), v)?;
                return Ok(after_alloc(state, ctx, locals));
            }
            Opcode::NegD => {
                let v = numeric::negate(window, ctx, instr)?;
                write(ctx, window, instr.a(), v)?;
                return Ok(after_alloc(state, ctx, locals));
            }
            Opcode::EqD => {
                let v = numeric::compare(window, ctx, instr, |order| order.is_eq())?;
                write(ctx, window, instr.a(), v)?;
            }
            Opcode::LtD => {
                let v = numeric::compare(window, ctx, instr, |order| order.is_lt())?;
                write(ctx, window, instr.a(), v)?;
            }
            Opcode::LeD => {
                let v = numeric::compare(window, ctx, instr, |order| order.is_le())?;
                write(ctx, window, instr.a(), v)?;
            }
            Opcode::EqBt => binary_values!(byte_value, |x: u8, y: u8| Ok::<_, Stop>(Value::Bool(
                x == y
            ))),
            Opcode::LtBt => {
                binary_values!(byte_value, |x: u8, y: u8| Ok::<_, Stop>(Value::Bool(x < y)))
            }
            Opcode::LeBt => binary_values!(byte_value, |x: u8, y: u8| Ok::<_, Stop>(Value::Bool(
                x <= y
            ))),
            // 遅延・セル・リソースの命令の処理は、それぞれの子のモジュールに置く。
            Opcode::Lazy | Opcode::Force => {
                return lazy::dispatch(program, config, state, ctx, cursor, instr);
            }
            Opcode::Update => {
                return cell::update(program, state, ctx, cursor, instr);
            }
            Opcode::Use | Opcode::Release => {
                return resource::dispatch(state, ctx, cursor, instr);
            }
        }
        return Ok(Control::Next);
    }
    handlers::dispatch(
        program,
        config,
        state,
        ctx,
        cursor,
        instr,
        BuiltinServices { rt },
    )
}

// 整数・浮動小数点数と保存済みの定数は振り分けの中で扱う。ほかの即値も確保しないので、
// 回収の要求を調べるのは constant を通ったときだけである（設計書 02-07「Constant table」）。
#[cold]
#[inline(never)]
fn load_k_slow(
    program: &CompiledProgram,
    constants: &mut [Option<Slot>],
    ctx: &mut NoGcCtx<'_>,
    window: &mut [Slot],
    instr: Instr,
    k: ConstIdx,
    desc: &ConstDesc,
) -> Result<bool, Stop> {
    if let Some(v) = immediate_constant(program, desc)? {
        write(ctx, window, instr.a(), v)?;
        return Ok(false);
    }
    let v = constant(program, constants, ctx, k)?;
    write(ctx, window, instr.a(), v)?;
    Ok(true)
}

#[cold]
#[inline(never)]
fn check_exit_report(
    program: &CompiledProgram,
    ctx: &NoGcCtx<'_>,
    window: &[Slot],
    instr: Instr,
    opcode: Opcode,
) -> Result<(), Stop> {
    let reference = program
        .builtin(BuiltinRefIdx(u32::from(instr.b())))
        .ok_or_else(|| missing("exit report builtin missing"))?;
    if opcode != Opcode::Io
        || Some(reference.id)
            != benitoite_core::builtin_catalog::lookup_builtin("Benitoite.IO.Process.exit")
        || reference.capability != Capability::Io
        || reference.arity != 1
        || !matches!(read_one(ctx, window, instr.c())?, Value::Int(1))
    {
        return Err(missing("exit report requires canonical Process.exit(1)"));
    }
    Ok(())
}

#[inline(never)]
fn builder_instruction<'e>(
    ctx: &mut NoGcCtx<'e>,
    proto: &Proto,
    calls: &mut [CallFrame],
    window: &mut [Slot],
    instr: Instr,
    opcode: Opcode,
) -> Result<(), Stop> {
    use benitoite_core::resolve::builders::BuilderOp;
    let site = proto
        .builder_sites
        .get(index(instr.bx())?)
        .ok_or_else(|| missing("builder site missing"))?;
    let frame = calls
        .last_mut()
        .ok_or_else(|| missing("builder frame missing"))?;
    let slot = frame
        .builders
        .get_mut(usize::from(site.local))
        .ok_or_else(|| missing("builder slot missing"))?;
    if opcode == Opcode::BuilderNew {
        if instr.a() != 0 || !site.args.is_empty() {
            return Err(missing("invalid builder new"));
        }
        let value = crate::runtime::heap::builders::new(ctx, site.kind)?;
        ctx.store(slot, value);
    } else {
        let op = if opcode == Opcode::BuilderAppend {
            BuilderOp::Append
        } else if opcode == Opcode::BuilderAppendAll {
            BuilderOp::AppendAll
        } else if opcode == Opcode::BuilderCopy {
            BuilderOp::Copy
        } else if opcode == Opcode::BuilderLength {
            BuilderOp::Length
        } else {
            return Err(missing("invalid builder opcode"));
        };
        let args = site
            .args
            .iter()
            .map(|reg| read_one(ctx, window, *reg))
            .collect::<Result<Vec<_>, _>>()?;
        let result =
            crate::runtime::heap::builders::apply(ctx, site.kind, op, ctx.load(slot), &args)?;
        write(ctx, window, instr.a(), result)?;
    }
    Ok(())
}

// 包む枠のない戻りは ReturnWork を作らない（設計書 02-08「Execution procedure」）。
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn return_plain<'p>(
    program: &'p CompiledProgram,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    cursor: &mut Cursor<'p>,
    instr: Instr,
) -> Result<Control, Stop> {
    let Cursor { locals, active, .. } = cursor;
    let segment = state.segment_mut()?;
    let window = active_window(segment, locals.base, active.size)?;
    let a = instr.a();
    let value = read_one(ctx, window, a)?;
    // 古い戻り値で枠を降ろさず、呼び出し元へ書かず、タスクも終えない（機能 `heap-safe`）。
    #[cfg(feature = "heap-safe")]
    if let Some(stop) = heap_fault_stop(ctx) {
        return Err(stop);
    }
    let calls = &mut segment.calls;
    let frame = calls
        .last_mut()
        .ok_or_else(|| missing("call frame missing"))?;
    locals.save(frame);
    let ret = frame.ret;
    pop_call(state, ctx)?;
    if let Some(ret) = ret {
        let slot = state
            .segment_mut()?
            .regs
            .get_mut(index(ret)?)
            .ok_or_else(|| missing("return register missing"))?;
        ctx.store(slot, value);
        let frame = state.frame()?;
        let proto = program
            .proto(frame.proto)
            .ok_or_else(|| missing("return prototype missing"))?;
        *locals = LoopLocals {
            proto: frame.proto,
            code: &proto.code,
            pc: frame.pc,
            base: frame.base,
        };
        *active = ActiveProto {
            proto,
            size: frame.size,
        };
        if ctx.collect_requested() {
            return Ok(Control::Collect);
        }
        return Ok(Control::Jumped);
    }
    tasks::finish(program, state, ctx, value)
}

#[doc(hidden)]
pub struct BuiltinServices<'a> {
    #[doc(hidden)]
    pub rt: &'a mut IoRuntime,
}

enum BuiltinEnd<'a> {
    Value,
    Request {
        rt: &'a mut IoRuntime,
        op: &'static crate::vm::builtin_iface::BuiltinDecl,
        #[cfg(any(test, feature = "test-hooks"))]
        id: benitoite_core::builtin_catalog::BuiltinId,
    },
}

#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn execute_builtin<'a>(
    program: &CompiledProgram,
    ctx: &mut NoGcCtx<'_>,
    window: &mut [Slot],
    locals: &LoopLocals<'_>,
    instr: Instr,
    services: BuiltinServices<'a>,
    builtins: BuiltinTable,
) -> Result<BuiltinEnd<'a>, Stop> {
    let reference = program
        .builtin(BuiltinRefIdx(u32::from(instr.b())))
        .ok_or_else(|| missing("builtin reference missing"))?;
    reg_ref(window, instr.a())?;
    let total = reference
        .arity
        .checked_add(reference.hidden)
        .ok_or_else(|| missing("builtin argument count overflow"))?;
    let regs = reg_range(instr.c(), total)?;
    if reference.capability == Capability::Io {
        window
            .get(regs)
            .ok_or_else(|| missing("builtin argument range missing"))?;
        let decl = builtin_at(builtins, reference.id)
            .ok_or_else(|| missing("builtin declaration missing"))?;
        if decl.arity != reference.arity || decl.capability != reference.capability {
            return Err(missing("builtin reference does not match declaration"));
        }
        return Ok(BuiltinEnd::Request {
            rt: services.rt,
            op: decl,
            #[cfg(any(test, feature = "test-hooks"))]
            id: reference.id,
        });
    }
    let args = read_range(ctx, window, &regs)?;
    let value = invoke_pure(
        program,
        builtins,
        ctx,
        instr,
        InstrRef {
            proto: locals.proto,
            pc: locals.pc,
        },
        &args,
    )?;
    write(ctx, window, instr.a(), value)?;
    Ok(BuiltinEnd::Value)
}

// 隠れた範囲の値は検証器の有無によらず実行時にも確かめる（設計書 02-08「Execution procedure」）。
#[inline(never)]
fn resolve_call_ranges<'p>(
    program: &'p CompiledProgram,
    reference: &'p benitoite_core::bytecode::program::BuiltinRef,
    args: &[Value<'_>],
) -> Result<crate::vm::builtin_iface::RangeRefs<'p>, Stop> {
    use benitoite_core::bytecode::program::RangeArg;
    let mut ranges = crate::vm::builtin_iface::RangeRefs::new();
    let mut hidden = 0_u16;
    for range in &reference.ranges {
        ranges.push(match range {
            RangeArg::Closed(range) => range,
            RangeArg::Hidden(i) => {
                if *i != hidden || *i >= reference.hidden {
                    return Err(missing("range value index is out of bounds"));
                }
                hidden = hidden
                    .checked_add(1)
                    .ok_or_else(|| missing("hidden range count overflow"))?;
                let offset = usize::from(reference.arity)
                    .checked_add(usize::from(*i))
                    .ok_or_else(|| missing("hidden range offset overflow"))?;
                let Value::Int(index) = args
                    .get(offset)
                    .ok_or_else(|| missing("hidden range value missing"))?
                else {
                    return Err(missing("range value is not an integer"));
                };
                let index = u32::try_from(*index)
                    .map_err(|_| missing("range value index is out of bounds"))?;
                program
                    .ranges
                    .get(
                        usize::try_from(index)
                            .map_err(|_| missing("range value index overflow"))?,
                    )
                    .ok_or_else(|| missing("range value index is out of bounds"))?
            }
        })?;
    }
    let environment = reference.refine.as_ref().map_or(0, |plan| plan.env.len());
    if usize::from(hidden).checked_add(environment) != Some(usize::from(reference.hidden)) {
        return Err(missing("hidden range count mismatch"));
    }
    Ok(ranges)
}

// `invoke` はループの外に置く。応答の片付けをループへ展開しない（設計書 07-02「Performance gate」）。
#[inline(never)]
fn invoke_pure<'e>(
    program: &CompiledProgram,
    builtins: BuiltinTable,
    ctx: &mut NoGcCtx<'e>,
    instr: Instr,
    at: InstrRef,
    args: &[Value<'e>],
) -> Result<Value<'e>, Stop> {
    let reference = program
        .builtin(BuiltinRefIdx(u32::from(instr.b())))
        .ok_or_else(|| missing("builtin reference missing"))?;
    let decl =
        builtin_at(builtins, reference.id).ok_or_else(|| missing("builtin declaration missing"))?;
    if decl.arity != reference.arity || decl.capability != Capability::Pure {
        return Err(missing("builtin reference does not match declaration"));
    }
    let ranges = resolve_call_ranges(program, reference, args)?;
    let ordinary = args
        .get(..usize::from(reference.arity))
        .ok_or_else(|| missing("builtin arguments missing"))?;
    let range_count = reference
        .ranges
        .iter()
        .filter(|range| {
            matches!(
                range,
                benitoite_core::bytecode::program::RangeArg::Hidden(_)
            )
        })
        .count();
    let offset = usize::from(reference.arity)
        .checked_add(range_count)
        .ok_or_else(|| missing("refinement environment offset overflow"))?;
    let values = args
        .get(offset..)
        .ok_or_else(|| missing("refinement environment missing"))?;
    let reply = (decl.raw)(
        &mut CallCtx::new(ctx, None, None, Some(at))
            .with_ranges(ranges.as_slice())
            .with_refinement(reference.refine.as_deref(), values),
        ordinary,
    )?;
    match reply {
        Reply::Done(value) => Ok(value),
        Reply::Wait(_) | Reply::SpawnTasks(_) | Reply::Exit(_) => {
            Err(missing("pure builtin returned effectful reply"))
        }
    }
}

#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn finish_builtin(
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    locals: &mut LoopLocals<'_>,
    end: BuiltinEnd<'_>,
) -> Result<Control, Stop> {
    match end {
        BuiltinEnd::Request {
            rt,
            op,
            #[cfg(any(test, feature = "test-hooks"))]
            id,
        } => tasks::io::publish(
            state,
            ctx,
            locals,
            rt,
            op,
            #[cfg(any(test, feature = "test-hooks"))]
            id,
        ),
        BuiltinEnd::Value => Ok(after_alloc(state, ctx, locals)),
    }
}

// Wasmtime の処理を振り分けのループへ展開しない（設計書 07-02「Performance gate」）。
#[inline(never)]
fn external_call(
    program: &CompiledProgram,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    cursor: &mut Cursor<'_>,
    instr: Instr,
) -> Result<Control, Stop> {
    if cursor.interrupt.is_some_and(|f| f.load(Ordering::Relaxed)) {
        let at = InstrRef {
            proto: cursor.locals.proto,
            pc: cursor.locals.pc,
        };
        return switch_point_call(state, &cursor.locals, at);
    }
    let operands = program
        .external_call_operands(instr)
        .ok_or_else(|| missing("external reference missing"))?;
    let start = usize::from(operands.args_start);
    let end = start
        .checked_add(usize::from(operands.arg_count))
        .ok_or_else(|| missing("external operand overflow"))?;
    let args = {
        let window = active_window(state.segment_mut()?, cursor.locals.base, cursor.active.size)?;
        read_range(ctx, window, &(start..end))?
    };
    // 古い参照を読んだ引数を外の関数へ渡さない（機能 `heap-safe`）。
    #[cfg(feature = "heap-safe")]
    if let Some(stop) = heap_fault_stop(ctx) {
        return Err(stop);
    }
    let host = state
        .externals
        .as_mut()
        .ok_or_else(|| missing("external host not provided"))?;
    state.external_started = true;
    let interrupt = state.external_interrupt.take();
    // 測るときだけ、呼出しの時間とゲストの中の時間を測る（設計書 02-09「Profiler measurements」）。
    let started = if state.profiler.is_some() {
        host.measure_guest_time();
        Some(std::time::Instant::now())
    } else {
        None
    };
    let called = host.call(interrupt, &program.externals, operands.external, ctx, &args);
    if let Some(started) = started {
        let elapsed = started.elapsed();
        let guest = host.take_guest_nanos();
        let at = InstrRef {
            proto: cursor.locals.proto,
            pc: cursor.locals.pc,
        };
        super::profile::after_external(state, at, operands.external, elapsed, guest);
    }
    // 外の関数の中で記録した不具合は、外の関数が返した結果（中断を含む）を停止の理由にする前に、先に理由にする
    // （機能 `heap-safe`）。
    #[cfg(feature = "heap-safe")]
    if let Some(stop) = heap_fault_stop(ctx) {
        return Err(stop);
    }
    // 結果を途中まで変えて失敗した呼出しの確保の知らせも、この命令の位置で受け取る（割当ての標本の知らせと重みを
    // 停止の後の確保へ持ち越さない。設計書 02-09「Profiler measurements」）。
    if called.is_err() {
        let _next = after_alloc(state, ctx, &cursor.locals);
    }
    match called {
        Ok(value) => {
            let window =
                active_window(state.segment_mut()?, cursor.locals.base, cursor.active.size)?;
            write(ctx, window, operands.result, value)?;
            finish_builtin(state, ctx, &mut cursor.locals, BuiltinEnd::Value)
        }
        Err(ExternalFailure::Interrupted) => {
            let at = InstrRef {
                proto: cursor.locals.proto,
                pc: cursor.locals.pc,
            };
            super::profile::note_stop_at(state, at);
            interrupt_call(state, Some(&cursor.locals))
        }
        Err(ExternalFailure::Stop(stop)) => Err(stop),
    }
}

// State の操作はタスクを切り替えうるため、窓の借用を終えた後に
// 同じ冷たい関数へ出す。通常の PRIM の振り分けには展開しない（設計書 07-02「Performance gate」）。
enum BuiltinSlow<'a, 'p> {
    State {
        program: &'p CompiledProgram,
        cursor: &'a Cursor<'p>,
        instr: Instr,
        rt: &'a mut IoRuntime,
    },
}
#[cold]
#[inline(never)]
fn builtin_slow(
    state: &mut RunState,
    ctx: &mut NoGcCtx<'_>,
    action: BuiltinSlow<'_, '_>,
) -> Result<Control, Stop> {
    match action {
        BuiltinSlow::State {
            program,
            cursor,
            instr,
            rt,
        } => tasks::dispatch(program, state, ctx, cursor, instr, rt),
    }
}

// 構築と構造の比較はループの外で行い、数値・跳躍・呼び出しの命令の経路を
// 小さく保つ。振り分けの match は execute の一つだけである（設計書 07-02「Performance gate」）。
#[inline(never)]
fn build_closure<'e>(
    program: &CompiledProgram,
    ctx: &mut NoGcCtx<'e>,
    window: &mut [Slot],
    calls: &[CallFrame],
    instr: Instr,
) -> Result<(), Stop> {
    let value = closure_value(program, ctx, window, calls, ProtoIdx(instr.bx()))?;
    write(ctx, window, instr.a(), value)
}

// LAZY も同じ捕捉の表から関数を作る。保存先は呼び出し側が決める
// （設計書 02-08「Explicit laziness」）。
#[inline(never)]
fn closure_value<'e>(
    program: &CompiledProgram,
    ctx: &mut NoGcCtx<'e>,
    window: &[Slot],
    calls: &[CallFrame],
    target: ProtoIdx,
) -> Result<Value<'e>, Stop> {
    let called = program
        .proto(target)
        .ok_or_else(|| missing("closure prototype missing"))?;
    let func = ctx.load(
        &calls
            .last()
            .ok_or_else(|| missing("call frame missing"))?
            .func,
    );
    let mut values = Operands::new(called.captures.len());
    for (dst, capture) in values.as_mut_slice().iter_mut().zip(&called.captures) {
        *dst = match capture {
            CaptureSource::Reg(reg) => ctx.load(reg_ref(window, *reg)?),
            CaptureSource::Capture(i) => {
                require_func(ctx, func)?;
                ctx.field(func, u32::from(*i))
                    .ok_or_else(|| missing("outer capture missing"))?
            }
        };
    }
    ctx.alloc_fields(FieldsKind::Func, target.0, &values)
}

#[inline(never)]
fn build_constructor<'e>(
    program: &CompiledProgram,
    ctx: &mut NoGcCtx<'e>,
    window: &mut [Slot],
    instr: Instr,
    reuse: bool,
) -> Result<bool, Stop> {
    let (a, b, c) = (instr.a(), instr.b(), instr.c());

    let ctor = program
        .ctor(CtorIdx(u32::from(b)))
        .ok_or_else(|| missing("constructor missing"))?;
    if ctor.arity == 0 {
        if reuse {
            return Err(missing("CONR requires a heap constructor"));
        }
        write(ctx, window, a, Value::Tag(CtorTag(ctor.tag)))?;
        return Ok(false);
    }
    let regs = reg_range(c, ctor.arity)?;
    let args = read_range(ctx, window, &regs)?;
    if reuse {
        if regs.contains(&usize::from(a)) {
            return Err(missing("reuse candidate overlaps arguments"));
        }
        let candidate = ctx.load(reg_ref(window, a)?);
        if !matches!(ctx.fields_header(candidate), Some((FieldsKind::Ctor, _)))
            || ctx.fields_len(candidate) != Some(u32::from(ctor.arity))
        {
            return Err(missing("invalid reuse candidate"));
        }
    }
    // マーク・スイープでは再利用しない。候補の形だけを確かめて新しく作る（設計書 02-07「In-place reuse」、02-08「Execution procedure」）。
    let value = ctx.alloc_fields(FieldsKind::Ctor, ctor.tag, &args)?;
    write(ctx, window, a, value)?;

    Ok(true)
}

#[inline(never)]
fn build_list<'e>(ctx: &mut NoGcCtx<'e>, window: &mut [Slot], instr: Instr) -> Result<(), Stop> {
    let (a, b, c) = (instr.a(), instr.b(), instr.c());

    let regs = reg_range(b, c)?;
    let args = read_range(ctx, window, &regs)?;
    let value = list::from_values(ctx, &args, "LIST")?;
    write(ctx, window, a, value)?;

    Ok(())
}

#[inline(never)]
fn cold_binary<'e, T>(
    ctx: &NoGcCtx<'e>,
    window: &mut [Slot],
    instr: Instr,
    mut decode: impl FnMut(Value<'e>) -> Result<T, Stop>,
    operation: impl FnOnce(T, T) -> Result<Value<'e>, Stop>,
) -> Result<(), Stop> {
    let [x, y] = read_pair(ctx, window, instr.b(), instr.c())?;
    let value = operation(decode(x)?, decode(y)?)?;
    write(ctx, window, instr.a(), value)
}

// 引数は窓から窓へ直接写す。末尾では写し元が写し先より後ろなので、先頭から
// 写せば未読の引数を壊さない（設計書 02-08「Execution procedure」）。
// 通常と末尾の選択は命令の分岐で確定し、手順の途中で繰り返し判定しない。
#[inline]
fn call<'p, 'e, const TAIL: bool>(
    config: VmConfig,
    state: &mut RunState,
    ctx: &mut NoGcCtx<'e>,
    cursor: &mut Cursor<'p>,
    instr: Instr,
    called: CallTarget<'p, 'e>,
) -> Result<Control, Stop> {
    let Cursor {
        locals,
        active,
        interrupt,
    } = cursor;
    let CallTarget {
        value: func,
        index: target,
        proto: called,
        arity,
    } = called;
    let old_size = active.size;
    let new_size = u32::from(called.num_regs);
    let old_slots = active.proto.frame_slots();
    let new_slots = called.frame_slots();
    let added_regs = if TAIL {
        new_slots.saturating_sub(old_slots)
    } else {
        new_slots
    };
    if !state.meter.fits(u64::from(!TAIL), u64::from(added_regs)) {
        return Err(Stop::Resource(ResourceError::CallStackTooDeep {
            frames: state.meter.frames(),
        }));
    }
    let at = InstrRef {
        proto: locals.proto,
        pc: locals.pc,
    };
    if interrupt.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        return switch_point_call(state, locals, at);
    }
    // 回収から再開した命令は tick を繰り返さず、引数をまだ根に残す。
    if state.precall_done != Some(at)
        && !state.budget.tick()
        && let Some(control) = call_slow_path(state, ctx, locals, at, config.call_budget)?
    {
        return Ok(control);
    }
    state.precall_done = None;
    let source = instr
        .b()
        .checked_add(1)
        .ok_or_else(|| missing("call range overflow"))?;
    let range = reg_range(source, arity)?;
    let old_base = locals.base;
    let segment = state.segment_mut()?;
    let old_end = old_base
        .checked_add(old_size)
        .ok_or_else(|| missing("window overflow"))?;
    let old_base_index = index(old_base)?;
    let old_end_index = index(old_end)?;
    let ret = if TAIL {
        // 最も上の枠の終わりが regs.len() である形を使う（設計書 02-08「Execution procedure」）。
        debug_assert_eq!(old_end_index, segment.regs.len());
        None
    } else {
        reg_ref(active_window(segment, old_base, old_size)?, instr.a())?;
        Some(
            old_base
                .checked_add(u32::from(instr.a()))
                .ok_or_else(|| missing("register index overflow"))?,
        )
    };
    let base = if TAIL {
        old_base
    } else {
        u32::try_from(segment.regs.len()).map_err(|_| missing("register count overflow"))?
    };
    let end = base
        .checked_add(new_size)
        .ok_or_else(|| missing("window overflow"))?;
    let base_index = index(base)?;
    let end_index = index(end)?;
    // 末尾の縮小は、写し元を読む前に行わない。
    if end_index > segment.regs.len() {
        segment.regs.resize_with(end_index, Slot::default);
    }
    if TAIL {
        let caller = segment
            .regs
            .get_mut(old_base_index..old_end_index)
            .ok_or_else(|| missing("window missing"))?;
        copy_tail_arguments(ctx, caller, range)?;
    } else {
        let (before, callee) = segment
            .regs
            .split_at_mut_checked(base_index)
            .ok_or_else(|| missing("call destination missing"))?;
        let caller = before
            .get_mut(old_base_index..old_end_index)
            .ok_or_else(|| missing("window missing"))?;
        let args = caller
            .get(range.clone())
            .ok_or_else(|| missing("call argument range missing"))?;
        let destinations = callee
            .get_mut(..usize::from(arity))
            .ok_or_else(|| missing("call destination missing"))?;
        for (src, dst) in args.iter().zip(destinations) {
            ctx.store(dst, ctx.load(src));
        }
    }
    if TAIL {
        // 拡張前の最上位の枠の終わりは regs.len()。拡張後は旧窓と新窓の大きい方になる
        // （設計書 02-08「Execution procedure」）。窓の内部の旧値は回収の前に生存集合で空にする。
        // コード生成した原型の入口では引数だけが生きている（設計書 02-08「Causes and handling of frame unwinding」）。
        debug_assert_eq!(old_end_index.max(end_index), segment.regs.len());
        // 窓の外になる場所だけを必ず空にしてから縮める（設計書 02-08「Causes and handling of frame unwinding」）。
        if new_size < old_size {
            shrink_tail_window(ctx, &mut segment.regs, end_index, old_end_index)?;
        }
        let frame = segment
            .calls
            .last_mut()
            .ok_or_else(|| missing("call frame missing"))?;
        locals.save(frame);
        ctx.store(&mut frame.func, func);
        ctx.discard(std::mem::take(&mut frame.builders));
        frame.builders = std::iter::repeat_with(Slot::default)
            .take(usize::from(called.builder_slots))
            .collect();
        frame.proto = target;
        frame.pc = 0;
        frame.size = new_size;
        frame.call_site = Some(at);
        frame.boundary = true;
        frame.chain_resume = None;
        if new_slots > old_slots {
            state.meter.grow(0, u64::from(added_regs));
        } else if new_slots < old_slots {
            state
                .meter
                .shrink(0, u64::from(old_slots.saturating_sub(new_slots)));
        }
    } else {
        locals.pc = locals
            .pc
            .checked_add(1)
            .ok_or_else(|| missing("pc overflow"))?;
        locals.save(
            segment
                .calls
                .last_mut()
                .ok_or_else(|| missing("call frame missing"))?,
        );
        segment.calls.push(CallFrame {
            func: ctx.new_slot(func),
            builders: std::iter::repeat_with(Slot::default)
                .take(usize::from(called.builder_slots))
                .collect(),
            proto: target,
            pc: 0,
            base,
            size: new_size,
            ret,
            call_site: Some(at),
            boundary: called.boundary,
            chain_resume: None,
        });
        state.meter.grow(1, u64::from(new_slots));
    }
    *locals = LoopLocals {
        proto: target,
        code: &called.code,
        pc: 0,
        base,
    };
    *active = ActiveProto {
        proto: called,
        size: new_size,
    };
    Ok(Control::Jumped)
}

// 保存して回収か切り替えへ出る二つの枝をまとめ、CALL/TAILCALL の機械語に
// 枠の保存を二度展開しない（設計書 07-02「Performance gate」）。
#[cold]
#[inline(never)]
fn call_slow_path(
    state: &mut RunState,
    ctx: &NoGcCtx<'_>,
    locals: &LoopLocals<'_>,
    at: InstrRef,
    initial: u32,
) -> Result<Option<Control>, Stop> {
    let control = if ctx.collect_requested() {
        Control::Collect
    } else if tasks::slow_path_end_at(state, initial, Some(at))? {
        Control::Return
    } else {
        return Ok(None);
    };
    state.precall_done = Some(at);
    locals.save(state.frame_mut()?);
    Ok(Some(control))
}

// 窓が同じ大きさの末尾再帰では使わない片付けを、呼び出しの経路へ展開しない。
#[inline(never)]
fn shrink_tail_window(
    ctx: &NoGcCtx<'_>,
    regs: &mut Vec<Slot>,
    end: usize,
    old_end: usize,
) -> Result<(), Stop> {
    for slot in regs
        .get_mut(end..old_end)
        .ok_or_else(|| missing("tail cleanup range missing"))?
    {
        ctx.clear(slot);
    }
    regs.truncate(end);
    Ok(())
}

// 写し元は写し先より後ろにあり、先頭から写しても未読の引数に重ならない。
// 最後の使用の移動はせず、写し終えた後に call が窓の外になった場所だけを空にする（設計書 02-08「Execution procedure」「Causes and handling of frame unwinding」）。
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn copy_tail_arguments(
    ctx: &NoGcCtx<'_>,
    window: &mut [Slot],
    range: std::ops::Range<usize>,
) -> Result<(), Stop> {
    if range.start == 0 {
        return Err(missing("tail argument overlaps unread source"));
    }
    // 確かめた引数の終端をコピーでも使い、同じ窓の範囲を引き直さない。
    let window = window
        .get_mut(..range.end)
        .ok_or_else(|| missing("call argument range missing"))?;
    for (dst, src) in range.enumerate() {
        let value = ctx.load(
            window
                .get(src)
                .ok_or_else(|| missing("call argument missing"))?,
        );
        ctx.store(
            window
                .get_mut(dst)
                .ok_or_else(|| missing("call destination missing"))?,
            value,
        );
    }
    Ok(())
}

// 確保の結果を保存してから通知する。opcode を振り分けの後まで保持しない
// （設計書 02-08「Task switching」）。
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn after_alloc(state: &mut RunState, ctx: &NoGcCtx<'_>, locals: &LoopLocals<'_>) -> Control {
    let signals = ctx.take_signals();
    if signals.any() {
        heap_signals(
            state,
            ctx,
            signals,
            super::profile::AllocSite::At(InstrRef {
                proto: locals.proto,
                pc: locals.pc,
            }),
        );
    }
    Control::Next
}

/// 確保の知らせの口（命令の位置を渡さない口）。割当ての標本の位置は、走っているタスクの一番上の枠の保存した位置に
/// する。
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
#[doc(hidden)]
pub fn notify_collect(state: &mut RunState, ctx: &NoGcCtx<'_>) {
    notify_alloc(state, ctx, super::profile::AllocSite::Top);
}

/// 確保の知らせの口。知らせが無ければ一つの比べで戻る。回収の要求なら予算を中断し、割当ての標本なら重みを位置
/// `site` の列に付ける（設計書 02-08「Task switching」、02-09「Profiler measurements」）。
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
pub(crate) fn notify_alloc(
    state: &mut RunState,
    ctx: &NoGcCtx<'_>,
    site: super::profile::AllocSite,
) {
    let signals = ctx.take_signals();
    if signals.any() {
        heap_signals(state, ctx, signals, site);
    }
}

// 知らせが立ったときだけの冷たい関数。
#[cold]
#[inline(never)]
fn heap_signals(
    state: &mut RunState,
    ctx: &NoGcCtx<'_>,
    signals: crate::runtime::heap::HeapSignals,
    site: super::profile::AllocSite,
) {
    if signals.collect() {
        state.budget.interrupt();
    }
    if signals.sample() {
        let weight = ctx.take_sample_weight();
        super::profile::sample_allocation(state, ctx, site, weight);
    }
}

#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
#[doc(hidden)]
pub fn index(n: u32) -> Result<usize, Stop> {
    usize::try_from(n).map_err(|_| missing("index exceeds usize"))
}

#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn reg_ref(window: &[Slot], reg: u16) -> Result<&Slot, Stop> {
    window
        .get(usize::from(reg))
        .ok_or_else(|| missing("register outside current window"))
}

#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn reg_mut(window: &mut [Slot], reg: u16) -> Result<&mut Slot, Stop> {
    window
        .get_mut(usize::from(reg))
        .ok_or_else(|| missing("register outside current window"))
}

#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn write<'e>(ctx: &NoGcCtx<'e>, window: &mut [Slot], reg: u16, v: Value<'e>) -> Result<(), Stop> {
    ctx.store(reg_mut(window, reg)?, v);
    Ok(())
}

#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn reg_range(start: u16, count: u16) -> Result<std::ops::Range<usize>, Stop> {
    let end = u32::from(start)
        .checked_add(u32::from(count))
        .ok_or_else(|| missing("register range overflow"))?;
    if end > u32::from(u16::MAX).saturating_add(1) {
        return Err(missing("register range overflow"));
    }
    Ok(usize::from(start)..index(end)?)
}

// 組み込みの引数の上限は表のテストで確かめる。大きな構築は Vec に退避する。
#[doc(hidden)]
pub const INLINE_OPERANDS: usize = 8;
enum Operands<'e> {
    Inline {
        values: [Value<'e>; INLINE_OPERANDS],
        len: usize,
    },
    Many(Vec<Value<'e>>),
}
impl<'e> Operands<'e> {
    fn new(len: usize) -> Self {
        if len <= INLINE_OPERANDS {
            Self::Inline {
                values: [Value::Unit; INLINE_OPERANDS],
                len,
            }
        } else {
            Self::Many(vec![Value::Unit; len])
        }
    }
    fn as_mut_slice(&mut self) -> &mut [Value<'e>] {
        match self {
            Self::Inline { values, len } => values.get_mut(..*len).unwrap_or_default(),
            Self::Many(values) => values,
        }
    }
}
impl<'e> std::ops::Deref for Operands<'e> {
    type Target = [Value<'e>];
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Inline { values, len } => values.get(..*len).unwrap_or_default(),
            Self::Many(values) => values,
        }
    }
}

fn read_range<'e>(
    ctx: &NoGcCtx<'e>,
    window: &mut [Slot],
    range: &std::ops::Range<usize>,
) -> Result<Operands<'e>, Stop> {
    let slots = window
        .get(range.clone())
        .ok_or_else(|| missing("operand range missing"))?;
    let mut values = Operands::new(slots.len());
    for (dst, src) in values.as_mut_slice().iter_mut().zip(slots) {
        *dst = ctx.load(src);
    }
    Ok(values)
}

#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn read_one<'e>(ctx: &NoGcCtx<'e>, window: &[Slot], reg: u16) -> Result<Value<'e>, Stop> {
    Ok(ctx.load(reg_ref(window, reg)?))
}

#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn require_func<'e>(ctx: &NoGcCtx<'e>, value: Value<'e>) -> Result<u32, Stop> {
    require_func_header(ctx.fields_header(value))
}

#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn require_func_header(header: Option<(FieldsKind, u32)>) -> Result<u32, Stop> {
    match header {
        Some((FieldsKind::Func, proto)) => Ok(proto),
        _ => Err(missing("function value required")),
    }
}

#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn jump_target(locals: &LoopLocals<'_>, offset: i32) -> Result<u32, Stop> {
    let target = i64::from(locals.pc)
        .checked_add(1)
        .and_then(|pc| pc.checked_add(i64::from(offset)))
        .ok_or_else(|| missing("jump overflow"))?;
    let target = u32::try_from(target).map_err(|_| missing("negative jump target"))?;
    if index(target)? >= locals.code.len() {
        return Err(missing("jump outside code"));
    }
    Ok(target)
}

#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn integer_value(value: Value<'_>) -> Result<i64, Stop> {
    value
        .as_int()
        .ok_or_else(|| missing("integer operand required"))
}
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn float_value(value: Value<'_>) -> Result<f64, Stop> {
    value
        .as_float()
        .ok_or_else(|| missing("float operand required"))
}
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn character_value(value: Value<'_>) -> Result<char, Stop> {
    value
        .as_char()
        .ok_or_else(|| missing("character operand required"))
}
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn boolean_value(value: Value<'_>) -> Result<bool, Stop> {
    value
        .as_bool()
        .ok_or_else(|| missing("Boolean operand required"))
}
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn byte_value(value: Value<'_>) -> Result<u8, Stop> {
    value
        .as_byte()
        .ok_or_else(|| missing("Byte operand required"))
}
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn integer_result<'e>(value: Option<i64>) -> Result<Value<'e>, Stop> {
    value.map(Value::Int).ok_or_else(integer_overflow)
}

// 成功のたびに RuntimeError の後始末をしない。
#[cold]
#[inline(never)]
fn integer_overflow() -> Stop {
    Stop::Runtime(RuntimeError::IntegerOverflow)
}

// 同じレジスタを二度使う命令でも、書き込みの前に両方を読む（設計書 02-07「Instructions」）。
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn read_pair<'e>(
    ctx: &NoGcCtx<'e>,
    window: &mut [Slot],
    a: u16,
    b: u16,
) -> Result<[Value<'e>; 2], Stop> {
    let values = [ctx.load(reg_ref(window, a)?), ctx.load(reg_ref(window, b)?)];
    Ok(values)
}

// 子を持たない即値は根の表を使わずに作る（設計書 02-07「Constant table」）。
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn immediate_constant<'e>(
    program: &CompiledProgram,
    desc: &ConstDesc,
) -> Result<Option<Value<'e>>, Stop> {
    // Integer の読み込みは繰り返し通るので、ほかの幅の判定を振り分けの中へ展開しない。
    // 値の種類と範囲の検査は残す（設計書 02-08「Execution procedure」）。
    if let ConstDesc::Int(n) = desc {
        return Ok(Some(Value::Int(*n)));
    }
    if let ConstDesc::Float(n) = desc {
        return Ok(Some(Value::Float(*n)));
    }
    other_immediate_constant(program, desc)
}

#[inline(never)]
fn other_immediate_constant<'e>(
    program: &CompiledProgram,
    desc: &ConstDesc,
) -> Result<Option<Value<'e>>, Stop> {
    Ok(match desc {
        ConstDesc::Int(n) => Some(Value::Int(*n)),
        ConstDesc::Float(n) => Some(Value::Float(*n)),
        ConstDesc::Int8(n) => Some(Value::Int8(*n)),
        ConstDesc::Int16(n) => Some(Value::Int16(*n)),
        ConstDesc::Int32(n) => Some(Value::Int32(*n)),
        ConstDesc::UInt16(n) => Some(Value::UInt16(*n)),
        ConstDesc::UInt32(n) => Some(Value::UInt32(*n)),
        ConstDesc::UInt64(n) => Some(Value::UInt64(*n)),
        ConstDesc::Float32(n) => Some(Value::Float32(*n)),
        ConstDesc::Char(c) => Some(Value::Char(*c)),
        ConstDesc::Bool(b) => Some(Value::Bool(*b)),
        ConstDesc::Unit => Some(Value::Unit),
        ConstDesc::Byte(b) => Some(Value::Byte(*b)),
        ConstDesc::Ctor { ctor, args } => {
            if args.is_empty() {
                let ctor = program
                    .ctor(*ctor)
                    .ok_or_else(|| missing("constant constructor missing"))?;
                if ctor.arity != 0 {
                    return Err(missing("constant constructor arity mismatch"));
                }
                Some(Value::Tag(CtorTag(ctor.tag)))
            } else {
                None
            }
        }
        ConstDesc::List(args) => args.is_empty().then_some(Value::EmptyList),
        ConstDesc::Str(_)
        | ConstDesc::Func(_)
        | ConstDesc::Decimal { .. }
        | ConstDesc::Map(_)
        | ConstDesc::Set(_)
        | ConstDesc::Dict(_) => None,
    })
}

// ヒープの値だけを根の表へ置き、組み立て中の子は局所の積み重ねに残す。
// 区間の中では回収が起きず、深い定数でも Rust の再帰を使わない
// （設計書 02-07「Constant table」）。
fn constant<'e>(
    program: &CompiledProgram,
    constants: &mut [Option<Slot>],
    ctx: &mut NoGcCtx<'e>,
    wanted: ConstIdx,
) -> Result<Value<'e>, Stop> {
    let desc = program
        .constant(wanted)
        .ok_or_else(|| missing("constant description missing"))?;
    if let Some(value) = immediate_constant(program, desc)? {
        return Ok(value);
    }
    if let Some(slot) = constants
        .get(index(wanted.0)?)
        .ok_or_else(|| missing("constant cache index missing"))?
    {
        return Ok(ctx.load(slot));
    }
    let mut work = vec![(wanted, false)];
    let mut values = Vec::new();
    while let Some((idx, ready)) = work.pop() {
        if let Some(slot) = constants
            .get(index(idx.0)?)
            .ok_or_else(|| missing("constant cache index missing"))?
        {
            values.push(ctx.load(slot));
            continue;
        }
        let desc = program
            .constant(idx)
            .ok_or_else(|| missing("constant description missing"))?;
        if let Some(value) = immediate_constant(program, desc)? {
            values.push(value);
            continue;
        }
        let children = match desc {
            ConstDesc::Ctor { args, .. } | ConstDesc::List(args) | ConstDesc::Set(args) => {
                args.clone()
            }
            ConstDesc::Map(pairs) => pairs.iter().flat_map(|&(k, v)| [k, v]).collect(),
            ConstDesc::Int(_)
            | ConstDesc::Float(_)
            | ConstDesc::Int8(_)
            | ConstDesc::Int16(_)
            | ConstDesc::Int32(_)
            | ConstDesc::UInt16(_)
            | ConstDesc::UInt32(_)
            | ConstDesc::UInt64(_)
            | ConstDesc::Float32(_)
            | ConstDesc::Str(_)
            | ConstDesc::Char(_)
            | ConstDesc::Bool(_)
            | ConstDesc::Unit
            | ConstDesc::Byte(_)
            | ConstDesc::Func(_)
            | ConstDesc::Decimal { .. }
            | ConstDesc::Dict(_) => Vec::new(),
        };
        if !ready && !children.is_empty() {
            work.push((idx, true));
            for &child in children.iter().rev() {
                if child.0 >= idx.0 {
                    return Err(missing("constant child is not before parent"));
                }
                work.push((child, false));
            }
            continue;
        }
        let start = values
            .len()
            .checked_sub(children.len())
            .ok_or_else(|| missing("constant child missing"))?;
        let args = values.split_off(start);
        let value = match desc {
            ConstDesc::Str(s) => ctx.alloc_str(s, "LOADK")?,
            ConstDesc::Func(p) => {
                let proto = program
                    .proto(*p)
                    .ok_or_else(|| missing("constant prototype missing"))?;
                if !proto.captures.is_empty() {
                    return Err(missing("constant function requires captures"));
                }
                ctx.alloc_fields(FieldsKind::Func, p.0, &[])?
            }
            ConstDesc::Ctor { ctor, .. } => {
                let ctor = program
                    .ctor(*ctor)
                    .ok_or_else(|| missing("constant constructor missing"))?;
                if args.len() != usize::from(ctor.arity) {
                    return Err(missing("constant constructor arity mismatch"));
                }
                ctx.alloc_fields(FieldsKind::Ctor, ctor.tag, &args)?
            }
            ConstDesc::List(_) => list::from_values(ctx, &args, "LOADK")?,
            ConstDesc::Dict(imp) => traits::alloc_dict(program, ctx, *imp, &[])?,
            ConstDesc::Int(_)
            | ConstDesc::Float(_)
            | ConstDesc::Int8(_)
            | ConstDesc::Int16(_)
            | ConstDesc::Int32(_)
            | ConstDesc::UInt16(_)
            | ConstDesc::UInt32(_)
            | ConstDesc::UInt64(_)
            | ConstDesc::Float32(_)
            | ConstDesc::Char(_)
            | ConstDesc::Bool(_)
            | ConstDesc::Unit
            | ConstDesc::Byte(_) => {
                return Err(missing("immediate constant reached heap construction"));
            }
            ConstDesc::Decimal { mantissa, scale } => numeric::constant(ctx, *mantissa, *scale)?,
            ConstDesc::Map(_) => collections::map_constant(ctx, &args)?,
            ConstDesc::Set(_) => collections::set_constant(ctx, &args)?,
        };
        *constants
            .get_mut(index(idx.0)?)
            .ok_or_else(|| missing("constant cache index missing"))? = Some(ctx.new_slot(value));
        values.push(value);
    }
    values
        .pop()
        .ok_or_else(|| missing("built constant missing"))
}

fn main_outcome<'e>(
    kind: MainKind,
    ctx: &NoGcCtx<'e>,
    value: Value<'e>,
) -> Result<MainOutcome, Stop> {
    match kind {
        MainKind::Unit => {
            if matches!(value, Value::Unit) {
                Ok(MainOutcome::Ok)
            } else {
                Err(missing("main did not return Unit"))
            }
        }
        MainKind::Result => {
            if ctx.fields_len(value) != Some(1) {
                return Err(missing("main result arity mismatch"));
            }
            let arg = ctx
                .field(value, 0)
                .ok_or_else(|| missing("main result argument missing"))?;
            match ctx.fields_header(value) {
                Some((FieldsKind::Ctor, tags::RESULT_OK)) if matches!(arg, Value::Unit) => {
                    Ok(MainOutcome::Ok)
                }
                Some((FieldsKind::Ctor, tags::RESULT_ERROR)) => ctx
                    .str(arg)
                    .map(|s| MainOutcome::Error(s.to_owned()))
                    .ok_or_else(|| missing("main error is not String")),
                _ => Err(missing("main did not return Result[Unit, String]")),
            }
        }
    }
}

#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn pop_call(state: &mut RunState, ctx: &NoGcCtx<'_>) -> Result<(), Stop> {
    let segment = state.segment_mut()?;
    let frame = segment
        .calls
        .pop()
        .ok_or_else(|| missing("call frame missing"))?;
    let base = index(frame.base)?;
    let size = frame.size;
    let end = base
        .checked_add(index(size)?)
        .ok_or_else(|| missing("window overflow"))?;
    for slot in segment
        .regs
        .get_mut(base..end)
        .ok_or_else(|| missing("return window missing"))?
    {
        ctx.clear(slot);
    }
    segment.regs.truncate(base);
    state.meter.shrink(
        1,
        u64::from(size).saturating_add(u64::try_from(frame.builders.len()).unwrap_or(u64::MAX)),
    );
    ctx.discard(frame);
    Ok(())
}

#[cold]
#[inline(never)]
fn cleanup(state: &mut RunState, ctx: &mut NoGcCtx<'_>) -> LoopExit {
    unwinding::cleanup(state, ctx)
}

#[cfg(any(test, feature = "test-hooks"))]
#[doc(hidden)]
pub mod test_support;

impl<'p> Vm<'p> {
    /// 最初のタスクを実行する。直接呼び出しの方式では `VmStep::Requests` を返さない。
    pub(crate) fn run_io(&mut self, rt: &mut IoRuntime) -> VmStep {
        if let Some(step) = &self.state.step
            && !matches!(step, VmStep::Requests(_))
        {
            return step.clone();
        }
        self.state.step = None;
        #[cfg(any(test, feature = "test-hooks"))]
        if let Some(parts) = self.state.scheduling.test_parts.take() {
            rt.parts = parts;
        }
        // 外の実行器へ戻っていた間は idle（設計書 02-09「Profiler measurements」）。
        if self.state.profiler.is_some() {
            super::profile::resume_from_executor(&mut self.state, rt.dispatcher.direct());
        }
        if !rt.main_announced
            && let Some(main) = self.state.scheduling.main
        {
            rt.parts.picker.spawned(0, main);
            rt.main_announced = true;
        }
        if !self.state.started {
            self.state
                .fail(super::state::internal("VM has not started"), None);
        }
        // 区間の外の三か所（区間の前、区間の直後、回収の直後）の取り出し。機能 `heap-safe` では、停止の理由が
        // 確定していれば（`stopping` にある間も `VmStep::Stopped` に移った後も）、理由・位置・枠・解放の失敗の
        // 記録を保ち、不具合は記録に残す（`RunState::heap_fault`）。確定した `VmStep::Stopped` を消さない。
        // `VmStep::Finished` と `VmStep::Requests` は、不具合が残れば成功や要求として返さず、停止の手順を続ける
        // （設計書 02-08「Shutdown procedure」）。
        loop {
            if let Some(fault) = self.heap.take_fault() {
                let at = self.state.frame().ok().map(|f| super::InstrRef {
                    proto: f.proto,
                    pc: f.pc,
                });
                #[cfg(feature = "heap-safe")]
                self.state
                    .heap_fault(crate::runtime::Stop::Internal(fault.detail), at);
                #[cfg(not(feature = "heap-safe"))]
                self.state
                    .fail(crate::runtime::Stop::Internal(fault.detail), at);
            }
            let exit = self.heap.epoch(|ctx| {
                super::dispatch::run_epoch(self.program, self.config, &mut self.state, ctx, rt)
            });
            if let Some(fault) = self.heap.take_fault() {
                #[cfg(feature = "heap-safe")]
                if self
                    .state
                    .heap_fault_after_epoch(crate::runtime::Stop::Internal(fault.detail))
                {
                    continue;
                }
                #[cfg(not(feature = "heap-safe"))]
                {
                    self.state
                        .fail(crate::runtime::Stop::Internal(fault.detail), None);
                    self.state.step = None;
                    continue;
                }
            }
            match exit {
                super::dispatch::LoopExit::Collect => {
                    self.heap.collect(&self.state);
                    // 回収の間の刻みを `<gc>` の葉で記録する（設計書 02-08「Profiler sampling」の Collection）。
                    if self.state.profiler.is_some() {
                        super::profile::after_collection(&mut self.state);
                    }
                    if let Some(fault) = self.heap.take_fault() {
                        #[cfg(feature = "heap-safe")]
                        self.state.heap_fault(
                            crate::runtime::Stop::Internal(fault.detail),
                            self.state.precall_done,
                        );
                        #[cfg(not(feature = "heap-safe"))]
                        self.state.fail(
                            crate::runtime::Stop::Internal(fault.detail),
                            self.state.precall_done,
                        );
                    } else if self.state.precall_done.is_some() {
                        // 呼び出しの遅い経路は回収後に終える。戻りと止める手順の回収では
                        // 予算を数えない。
                        if let Err(stop) = super::dispatch::tasks::slow_path_end(
                            &mut self.state,
                            self.config.call_budget,
                        ) {
                            self.state.fail(stop, self.state.precall_done);
                        }
                    }
                }
                super::dispatch::LoopExit::Return => {
                    if let Some(step) = &self.state.step {
                        if matches!(step, VmStep::Requests(_)) && self.state.profiler.is_some() {
                            let step = step.clone();
                            super::profile::return_to_executor(&mut self.state);
                            return step;
                        }
                        return step.clone();
                    }
                    self.state.fail(
                        super::state::internal("dispatch returned without result"),
                        None,
                    );
                }
            }
        }
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn serve_io(&mut self, rt: &mut IoRuntime, id: super::RequestId) {
        let result = self
            .heap
            .epoch(|ctx| tasks::io::serve(self.program, &mut self.state, ctx, rt, id));
        // 機能 `heap-safe` の責任の分け方: 引数を読んだ後の確かめ（`serve_inner`）と、タスクを失敗にする前の
        // 確かめ（`fail_task`）は区間の中で不具合を取り出し、IO の位置と枠を停止の理由に付ける。直接呼び出しの
        // 方式はここを通らないので、両方式に共通の確かめは `tasks::io` に置く。ここで取り出すのは、それらの確かめの
        // 後に区間の中で記録した不具合である。例えば、要求を出したタスクの表の対象が古いと、`fail_task` は始めの
        // 確かめで一つ目の不具合を取り出した後、枠を得るためにタスクを読み直して二つ目を記録し、通常の誤りを返す。
        // 確定した理由は置き換えず、通常の誤りより先にし、同じ一括の後の要求を失効させる。
        #[cfg(feature = "heap-safe")]
        if let Some(fault) = self.heap.take_fault() {
            self.state.heap_fault(Stop::Internal(fault.detail), None);
            self.state.scheduling.expire_io = true;
        }
        if let Err(stop) = result {
            self.state.fail(stop, None);
            // 外側は同じ一括の次の番号も処理する。次の serve より先に失効を反映する。
            self.state.scheduling.expire_io = true;
        }
        if let Some(fault) = self.heap.take_fault() {
            self.state.fail(Stop::Internal(fault.detail), None);
            self.state.scheduling.expire_io = true;
        }
    }
}

#[cfg(all(test, feature = "heap-safe"))]
mod heap_safe_tests {
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
    #![allow(clippy::panic)]
    use super::*;
    use crate::runtime::assert::{AssertOp, CheckFailure};

    fn state() -> RunState {
        RunState::new(VmConfig::default(), 0, &[], None)
    }

    fn stale() -> Stop {
        Stop::Internal("stale heap reference: test".into())
    }

    fn check_failure() -> Box<CheckFailure> {
        Box::new(CheckFailure {
            op: AssertOp::NotEqual,
            message: "values are equal".into(),
            left: None,
            right: None,
            at: InstrRef {
                proto: benitoite_core::bytecode::program::ProtoIdx(0),
                pc: 0,
            },
            frames: Vec::new(),
            spawns: Vec::new(),
        })
    }

    // 一歩の中で置かれた検査の失敗は、古い値を読んだ検査の結果でありうるので取り消し、付随の記録も外す。
    #[test]
    fn settle_step_fault_cancels_a_check_failure_and_its_record() {
        let mut state = state();
        state.stopping = Some(StopReason::CheckFailed("Assert.notEqual".into()));
        state.check_failure = Some(check_failure());
        assert_eq!(settle_step_fault(&mut state, stale(), false), Some(stale()));
        assert!(state.stopping.is_none());
        assert!(state.check_failure.is_none());
        assert!(state.scheduling.late_heap_faults.is_empty());
    }

    // 一歩の中で置かれたほかの理由（中断など）は、読んだ値から生じたとは限らないので取り消さない。一歩の前から
    // 確定していた理由も保つ。どちらも不具合は記録に残す。
    #[test]
    fn settle_step_fault_keeps_other_reasons_and_reasons_determined_before() {
        for determined_before in [false, true] {
            let mut state = state();
            state.stopping = Some(StopReason::Interrupted);
            assert_eq!(
                settle_step_fault(&mut state, stale(), determined_before),
                None
            );
            assert_eq!(state.stopping, Some(StopReason::Interrupted));
            assert_eq!(state.scheduling.late_heap_faults, vec![stale()]);
        }
        let mut state = state();
        state.stopping = Some(StopReason::CheckFailed("Assert.notEqual".into()));
        state.check_failure = Some(check_failure());
        assert_eq!(settle_step_fault(&mut state, stale(), true), None);
        assert!(state.check_failure.is_some());
        assert!(matches!(state.stopping, Some(StopReason::CheckFailed(_))));
    }
}
