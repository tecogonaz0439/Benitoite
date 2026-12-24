//! 安全点で止めて行う非移動のマーク・スイープ（設計書 02-09「Memory management」）。
//! H1・H2: 確保は要求だけを立て、解放は区間の外の collect だけが行う。
//! H4・H5: 渡された根と対象の内部参照だけを辿り、Host は Trace に委ねる。
//! H6・H9: 参照の数は持たず、Slot のヒープの番号の検査は Tracer に委ねる。
//! O1・O2・O4・O7: 親の生存対象一覧は初期化済みの頭と正しい配置を持つ。
//! 解放には一覧から得たポインタを渡し、解放後は頭も中身も読まない。
//! M1: 印付けの間は解放しない。印は回収ごとの番号で付け、頭の印が今の回収の番号と等しい対象だけを、
//! 今の回収で辿った対象とみなす。対象は印を付けたときに一度だけ積み、前の回収の印は消さない。
//! 確保した対象の印は 0、回収の番号は 1 以上なので、確保した対象は次の回収で未訪問とみなす。
//! 番号が一周するときだけ、印付けの前に全対象の印を 0 に戻す。

// 内部の層で Host の所有値と生存対象の頭を読む（設計書 02-09「Memory management」）。
#![allow(unsafe_code)]

use std::cell::Cell;
use std::ptr::NonNull;
use std::time::Instant;

use super::super::slot::Slot;
use super::super::stats::{HeapConfig, HeapFaultKind};
use super::super::trace::{Trace, Tracer};
use super::super::value::{Epoch, HostData, ObjKind, Value};
use super::{HeapCore, ObjHeader, TraceSink, retime};
use crate::runtime::Stop;

pub(super) struct State {
    config: HeapConfig,
    allocated_bytes: Cell<u64>,
    live_bytes: Cell<u64>,
    signal: Cell<bool>,
    requested: Cell<bool>,
    mark_epoch: Cell<u64>,
}
impl State {
    pub(super) fn new(config: HeapConfig) -> Self {
        Self {
            config,
            allocated_bytes: Cell::new(0),
            live_bytes: Cell::new(0),
            signal: Cell::new(config.stress),
            requested: Cell::new(config.stress),
            mark_epoch: Cell::new(0),
        }
    }
    pub(super) fn retain(&self, _core: &HeapCore, _value: Value<'_>) {}
    pub(super) fn release(&self, _core: &HeapCore, _value: Value<'_>) {}
    pub(super) fn allocated(&self, _core: &HeapCore, _value: Value<'_>, bytes: u64) {
        let allocated = self.allocated_bytes.get().checked_add(bytes);
        self.allocated_bytes.set(allocated.unwrap_or(u64::MAX));
        let threshold = self
            .live_bytes
            .get()
            .checked_mul(u64::from(self.config.trigger_factor_percent))
            .and_then(|scaled| scaled.checked_div(100))
            .map(|scaled| scaled.max(self.config.trigger_min_bytes));
        // 溢れたときは回収を遅らせない。
        let reached = match (allocated, threshold) {
            (Some(allocated), Some(threshold)) => allocated >= threshold,
            _ => true,
        };
        if (self.config.stress || reached) && !self.requested.replace(true) {
            self.signal.set(true);
        }
    }
    pub(super) fn cell_allocated(&self, _core: &HeapCore, _cell: Value<'_>) {}
    pub(super) fn freed(&self, _object: NonNull<ObjHeader>) {}
    pub(super) fn moved(&self, _core: &HeapCore, _value: Value<'_>) {}
    pub(super) fn collect_requested(&self) -> bool {
        self.config.stress || self.requested.get()
    }
    pub(super) fn take_collect_signal(&self) -> bool {
        self.signal.replace(false)
    }
    pub(super) fn reuse_ctor<'e>(
        &self,
        _core: &HeapCore,
        _epoch: Epoch<'e>,
        _candidate: Value<'e>,
        _tag: u32,
        _args: &[Value<'e>],
    ) -> Result<Option<Value<'e>>, Stop> {
        Ok(None)
    }
}

struct Marker<'a> {
    core: &'a HeapCore,
    epoch: u64,
    pending: Vec<Value<'a>>,
    roots_traced: u64,
    tracing_roots: bool,
    failed: bool,
}
impl<'a> Marker<'a> {
    fn mark(&mut self, value: Value<'a>) {
        if value.as_obj().is_none() {
            return;
        }
        let Some(word) = self.core.word(value) else {
            self.failed = true;
            return;
        };
        if word.get() != self.epoch {
            word.set(self.epoch);
            self.pending.push(value);
        }
    }

    fn trace_object(&mut self, value: Value<'a>) {
        match self.core.kind(value) {
            Some(ObjKind::Fields(_)) => {
                if let Some(len) = self.core.len(value) {
                    for i in 0..len {
                        if let Some(field) = self.core.field(Epoch::new(), value, i) {
                            self.mark(field);
                        }
                    }
                }
            }
            Some(ObjKind::Cell) => {
                if let Some(child) = self.core.cell_get(Epoch::new(), value) {
                    self.mark(child);
                }
            }
            Some(ObjKind::Host) => {
                if let Some((payload, _)) = self.core.payload(value, ObjKind::Host) {
                    // SAFETY: H4・H5・O2・O4・M1。生存する Host の初期化済みの Box を読み、辿る間は解放しない。
                    let host = unsafe { payload.cast::<Box<dyn HostData>>().as_ref() };
                    host.trace(&mut Tracer::new(self));
                }
            }
            Some(ObjKind::Str | ObjKind::Bytes | ObjKind::Decimal | ObjKind::Opaque) => {}
            None => self.failed = true,
        }
    }
}
impl TraceSink for Marker<'_> {
    fn core(&self) -> &HeapCore {
        self.core
    }
    fn visit(&mut self, slot: &Slot) {
        if self.tracing_roots {
            self.roots_traced = self.roots_traced.saturating_add(1);
        }
        self.mark(retime(slot.raw().0, Epoch::new()));
    }
    fn foreign_slot(&mut self) {
        if self.tracing_roots {
            self.roots_traced = self.roots_traced.saturating_add(1);
        }
        self.failed = true;
    }
}

pub(super) fn collect(core: &mut HeapCore, roots: &dyn Trace) {
    let started = Instant::now();
    // 壊れた頭で中身を辿ると範囲外を読みうるので、検証失敗では印付けに進まない。
    if let Err(fault) = core.verify(roots) {
        core.record_fault(fault.kind, &fault.detail);
        return;
    }
    let epoch = match core.mode.mark_epoch.get().checked_add(1) {
        Some(epoch) => epoch,
        None => {
            // 番号が一周すると古い印と一致するので、全対象を未訪問に戻してから始める。
            for record in core.objects.get_mut().iter() {
                // SAFETY: O1・O4・M1。一覧の初期化済みの頭を印付けと解放の前に読み、印だけを戻す。
                let head = unsafe { record.allocation.ptr.cast::<ObjHeader>().as_ref() };
                head.word.set(0);
            }
            1
        }
    };
    // Trace が panic しても番号を残し、次の回収では途中まで付けた印を未訪問とみなす。
    core.mode.mark_epoch.set(epoch);
    let mut marker = Marker {
        core,
        epoch,
        pending: Vec::new(),
        roots_traced: 0,
        tracing_roots: true,
        failed: false,
    };
    roots.trace(&mut Tracer::new(&mut marker));
    marker.tracing_roots = false;
    while let Some(value) = marker.pending.pop() {
        marker.trace_object(value);
    }
    let roots_traced = marker.roots_traced;
    let failed = marker.failed;
    drop(marker);

    let mut dead = Vec::new();
    for record in core.objects.get_mut().iter() {
        let ptr = record.allocation.ptr.cast::<ObjHeader>();
        // SAFETY: O1・O2・O4・O7・M1。一覧の初期化済みの頭を解放前に読み、元の provenance のまま解放へ渡す。
        let head = unsafe { ptr.as_ref() };
        if head.word.get() != epoch {
            dead.push(ptr);
        }
    }
    // 印は回収ごとの番号なので消さずに戻ってよい。根が欠けたままの解放は行わない。
    if failed {
        return;
    }
    for object in dead {
        if let Err(error) = core.free_object(object) {
            core.record_fault(
                HeapFaultKind::CorruptHeader,
                &format!("mark-sweep cannot free object: {error:?}"),
            );
            return;
        }
    }
    let live_bytes = core.current_bytes();
    let stats = core.stats.get_mut();
    stats.collections = stats.collections.saturating_add(1);
    stats.roots_traced = stats.roots_traced.saturating_add(roots_traced);
    stats.live_bytes = live_bytes;
    if let Err(fault) = core.verify(roots) {
        core.record_fault(fault.kind, &fault.detail);
    }
    core.mode.live_bytes.set(live_bytes);
    core.mode.allocated_bytes.set(0);
    core.mode.requested.set(false);
    core.mode.signal.set(false);
    let pause = u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
    let record_pauses = core.config().record_pauses;
    let stats = core.stats.get_mut();
    stats.pause_total_nanos = stats.pause_total_nanos.saturating_add(pause);
    stats.pause_max_nanos = stats.pause_max_nanos.max(pause);
    if record_pauses {
        stats.pause_nanos.push(pause);
    }
}
