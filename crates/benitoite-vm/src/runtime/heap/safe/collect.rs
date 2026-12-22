//! 添字の上の非移動のマーク・スイープと検証器（機能 `heap-safe`。設計書 02-09「Memory management」）。
//! H1・H2: 解放は `&mut HeapCore` を取る `collect` の中だけで行う。
//! H4・H5: 渡された根と対象の内部参照だけを辿り、Host は `HostStore` の値の `Trace` に委ねる。
//! M1: 印は対象の外のビットの表（添字ごとに 1 ビット）に置き、回収ごとに作り直す。印付けが panic しても
//!   表は捨てられ、次の回収で残らない。印付けの間は解放しない。古い添字や別のヒープの `Slot` に当たった回は解放しない。
//! M2: 印付けを止める分岐は、全て不具合を記録する（古い添字は `StaleReference`、別のヒープは `Tracer` が
//!   `ForeignHeap`、表の不整合は `CorruptHeader`）。記録せずに止めると、回収の要求が残ったまま原因を取り出せない。

#![forbid(unsafe_code)]

use std::time::Instant;

use super::super::slot::Slot;
use super::super::stats::HeapFaultKind;
use super::super::trace::{Trace, Tracer};
use super::super::value::Value;
use super::{HeapCore, HostStore, ObjAddr, Payload, TraceSink};

fn bit_position(index: u32) -> Option<(usize, u64)> {
    let word = usize::try_from(index.checked_div(64)?).ok()?;
    let bit = 1_u64.checked_shl(index.checked_rem(64)?)?;
    Some((word, bit))
}

/// 印を立て、新しく立てたかを返す。表の外なら `None`。
fn set_mark(marks: &mut [u64], index: u32) -> Option<bool> {
    let (word, bit) = bit_position(index)?;
    let slot = marks.get_mut(word)?;
    let fresh = *slot & bit == 0;
    *slot |= bit;
    Some(fresh)
}

fn has_mark(marks: &[u64], index: u32) -> Option<bool> {
    let (word, bit) = bit_position(index)?;
    Some(marks.get(word)? & bit != 0)
}

struct Marker<'a> {
    core: &'a HeapCore,
    hosts: &'a HostStore,
    marks: Vec<u64>,
    pending: Vec<ObjAddr>,
    roots_traced: u64,
    tracing_roots: bool,
    failed: bool,
}

impl Marker<'_> {
    fn mark(&mut self, value: Value<'_>) {
        let Some(object) = value.as_obj() else {
            return;
        };
        let addr = object.addr();
        if self.core.objects.get(addr).is_none() {
            // 古い添字を根や対象の中で見つけた。解放後の使用にはならず、不具合として報告する（H4・H5）。
            self.core.stale();
            self.failed = true;
            return;
        }
        match set_mark(&mut self.marks, addr.index) {
            Some(true) => self.pending.push(addr),
            Some(false) => {}
            None => {
                self.core
                    .corrupt("live object index is outside the mark bit table");
                self.failed = true;
            }
        }
    }

    fn trace_object(&mut self, addr: ObjAddr) {
        let core = self.core;
        let Some(object) = core.objects.get(addr) else {
            core.corrupt("marked object disappeared from the object table");
            self.failed = true;
            return;
        };
        match &object.payload {
            Payload::Fields(values) => {
                for value in values.iter() {
                    self.mark(*value);
                }
            }
            Payload::Cell(body) => self.mark(body.value.get()),
            Payload::Host(host) => {
                let hosts = self.hosts;
                match hosts.hosts.get(*host) {
                    Some(data) => data.trace(&mut Tracer::new(self)),
                    None => {
                        core.corrupt("host object has no value in the host table");
                        self.failed = true;
                    }
                }
            }
            Payload::Str(_) | Payload::Bytes(_) | Payload::Decimal(_) | Payload::Opaque(_) => {}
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
        self.mark(slot.raw().0);
    }
    fn foreign_slot(&mut self) {
        if self.tracing_roots {
            self.roots_traced = self.roots_traced.saturating_add(1);
        }
        self.failed = true;
    }
}

pub(super) fn collect(core: &mut HeapCore, hosts: &mut HostStore, roots: &dyn Trace) {
    let started = Instant::now();
    if let Err(fault) = core.verify(hosts, roots) {
        core.record_fault(fault.kind, &fault.detail);
        return;
    }
    let words = usize::try_from(core.objects.bound().div_ceil(64)).unwrap_or(usize::MAX);
    let mut marker = Marker {
        core: &*core,
        hosts: &*hosts,
        marks: vec![0; words],
        pending: Vec::new(),
        roots_traced: 0,
        tracing_roots: true,
        failed: false,
    };
    roots.trace(&mut Tracer::new(&mut marker));
    marker.tracing_roots = false;
    while let Some(addr) = marker.pending.pop() {
        marker.trace_object(addr);
    }
    let roots_traced = marker.roots_traced;
    let failed = marker.failed;
    let marks = std::mem::take(&mut marker.marks);
    drop(marker);
    // 根が欠けたままの解放は行わない。
    if failed {
        return;
    }
    let dead: Vec<ObjAddr> = core
        .objects
        .iter()
        // 表の外の添字は回収の中で作られないが、作られたら残す側に倒す。
        .filter(|(addr, _)| !has_mark(&marks, addr.index).unwrap_or(true))
        .map(|(addr, _)| addr)
        .collect();
    for object in dead {
        match core.free_inner(object) {
            Ok(Some(host)) => core.drop_host(hosts, host),
            Ok(None) => {}
            Err(error) => {
                core.record_fault(
                    HeapFaultKind::CorruptHeader,
                    &format!("mark-sweep cannot free object: {error:?}"),
                );
                return;
            }
        }
    }
    let live_bytes = core.current_bytes.get();
    let stats = core.stats.get_mut();
    stats.collections = stats.collections.saturating_add(1);
    stats.roots_traced = stats.roots_traced.saturating_add(roots_traced);
    stats.live_bytes = live_bytes;
    if let Err(fault) = core.verify(hosts, roots) {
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

#[cfg(feature = "heap-verify")]
mod verify {
    //! 検証器（設計書 07-03「Verifying the heap and runtime (first release)」）。今の `verify.rs` と同じ順で調べる。

    use std::collections::HashSet;

    use super::super::super::slot::Slot;
    use super::super::super::stats::{HeapFault, HeapFaultKind};
    use super::super::super::trace::{Trace, Tracer};
    use super::super::super::value::{ObjKind, Value};
    use super::super::{HeapCore, HostStore, ObjAddr, Object, Payload, TraceSink};

    struct VerifySink<'a> {
        core: &'a HeapCore,
        hosts: &'a HostStore,
        reachable: bool,
        pending: Vec<ObjAddr>,
        seen: HashSet<ObjAddr>,
        fault: Option<HeapFault>,
    }

    impl<'a> VerifySink<'a> {
        fn new(core: &'a HeapCore, hosts: &'a HostStore, reachable: bool) -> Self {
            Self {
                core,
                hosts,
                reachable,
                pending: Vec::new(),
                seen: HashSet::new(),
                fault: None,
            }
        }
        fn value(&mut self, value: Value<'_>) {
            let Some(object) = value.as_obj() else {
                return;
            };
            let addr = object.addr();
            if self.core.objects.get(addr).is_none() {
                self.fail(
                    if self.reachable {
                        HeapFaultKind::ReachableFreed
                    } else {
                        HeapFaultKind::StaleReference
                    },
                    "reference does not point to a live allocation generation",
                );
                return;
            }
            if self.reachable && self.seen.insert(addr) {
                self.pending.push(addr);
            }
        }
        fn fail(&mut self, kind: HeapFaultKind, detail: &str) {
            if self.fault.is_none() {
                self.fault = Some(HeapFault {
                    kind,
                    detail: detail.into(),
                });
            }
        }
        fn children(&mut self, addr: ObjAddr) {
            let core = self.core;
            let Some(object) = core.objects.get(addr) else {
                return;
            };
            match &object.payload {
                Payload::Fields(values) => {
                    for value in values.iter() {
                        self.value(*value);
                    }
                }
                Payload::Cell(body) => self.value(body.value.get()),
                Payload::Host(host) => {
                    let hosts = self.hosts;
                    if let Some(data) = hosts.hosts.get(*host) {
                        data.trace(&mut Tracer::new(self));
                    }
                }
                Payload::Str(_) | Payload::Bytes(_) | Payload::Decimal(_) | Payload::Opaque(_) => {}
            }
        }
    }

    impl TraceSink for VerifySink<'_> {
        fn core(&self) -> &HeapCore {
            self.core
        }
        fn visit(&mut self, slot: &Slot) {
            self.value(slot.raw().0);
        }
        fn foreign_slot(&mut self) {
            self.fail(HeapFaultKind::ForeignHeap, "slot belongs to another heap");
        }
    }

    /// 種類と長さが中身と一致し、Host の値が表にあるか（O2）。
    fn consistent(object: &Object, hosts: &HostStore) -> bool {
        let len = usize::try_from(object.len).ok();
        match &object.payload {
            Payload::Str(text) => object.kind == ObjKind::Str && len == Some(text.len()),
            Payload::Bytes(bytes) => object.kind == ObjKind::Bytes && len == Some(bytes.len()),
            Payload::Fields(values) => {
                matches!(object.kind, ObjKind::Fields(_)) && len == Some(values.len())
            }
            Payload::Decimal(_) => object.kind == ObjKind::Decimal && object.len == 1,
            Payload::Cell(_) => object.kind == ObjKind::Cell && object.len == 1,
            Payload::Opaque(_) => object.kind == ObjKind::Opaque && object.len == 1,
            Payload::Host(host) => {
                object.kind == ObjKind::Host && object.len == 1 && hosts.hosts.get(*host).is_some()
            }
        }
    }

    pub(in super::super) fn verify(
        core: &HeapCore,
        hosts: &HostStore,
        roots: &dyn Trace,
    ) -> Result<(), HeapFault> {
        let corrupt = |detail: &str| HeapFault {
            kind: HeapFaultKind::CorruptHeader,
            detail: detail.into(),
        };
        let mut live = Vec::new();
        let mut charged_bytes = 0_u64;
        for (addr, object) in core.objects.iter() {
            charged_bytes = charged_bytes
                .checked_add(object.charged.get())
                .ok_or_else(|| corrupt("charged bytes of live objects overflow"))?;
            if !consistent(object, hosts) {
                return Err(corrupt("object header differs from allocation metadata"));
            }
            live.push(addr);
        }
        // O9: 生存対象の記録の合計と、確保している量が一致することを確かめる。
        if charged_bytes != core.current_bytes.get() {
            return Err(corrupt(
                "charged bytes of live objects differ from the current heap bytes",
            ));
        }
        // 根からの経路を先に調べ、到達可能な解放済みの対象を専用の種類で報告する。
        let mut reachable = VerifySink::new(core, hosts, true);
        roots.trace(&mut Tracer::new(&mut reachable));
        while reachable.fault.is_none() {
            let Some(addr) = reachable.pending.pop() else {
                break;
            };
            reachable.children(addr);
        }
        if let Some(fault) = reachable.fault {
            return Err(fault);
        }
        // 到達しない親も次の回収まで生きているので、その内部参照も検査する（H5）。
        let mut all = VerifySink::new(core, hosts, false);
        for addr in live {
            all.children(addr);
        }
        roots.trace(&mut Tracer::new(&mut all));
        if let Some(fault) = all.fault {
            return Err(fault);
        }
        Ok(())
    }
}

#[cfg(feature = "heap-verify")]
pub(super) use verify::verify;
