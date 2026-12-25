//! 回収方式の試験（設計書 02-09「Memory management」）。公開の層だけを使うので、`unsafe` を使う内部の層（`core/`）と
//! 機能 `heap-safe` の内部の層（`safe/`。既定）に同じ試験を当てる。
//! 作成時の関門: 公開層の根の保存と一回の回収だけでは、回収方式の状態遷移の退行を捕まえない。
//! ここでは方式の持ち主の公開境界で、辿り漏れ・循環の残留・印の消し忘れ・
//! 閾値と信号の退行・深い値でのスタックの枯渇を確かめる。差し込み口は加えない。
//! 到達の期待値は操作と同時に記録する独立したグラフから求め、本番の Trace を使わない。

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::slot::Slot;
use super::stats::HeapConfig;
use super::trace::{Trace, Tracer};
use super::value::{HostData, Value};
use crate::runtime::heap::{FieldsKind, Heap, NoGcCtx, ObjId, OpaqueData, RootIdx, RootStack};

#[derive(Debug)]
struct Data {
    slots: Vec<Slot>,
    drops: Rc<Cell<u32>>,
}
impl Trace for Data {
    fn trace(&self, t: &mut Tracer<'_>) {
        t.slots(&self.slots);
    }
}
impl HostData for Data {}
impl Drop for Data {
    fn drop(&mut self) {
        // Rust の記憶域の破棄だけを観察する。言語の後始末は行わない。
        self.drops.set(self.drops.get() + 1);
    }
}
#[derive(Debug)]
struct Opaque(Rc<Cell<u32>>);
impl OpaqueData for Opaque {}
impl Drop for Opaque {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

// 関門: 印付けが panic で止まっても、次の回収で到達できる子を解放しない契約を守る。
// 既存の正常終了の回収では残った印の退行を捕まえない。公開の Trace だけで止め、差し込み口は加えない。
#[test]
fn reachable_child_survives_collection_after_marking_panics() {
    struct PanicRoots {
        slot: Slot,
        calls: Cell<u32>,
        panic_at: Cell<Option<u32>>,
    }
    impl Trace for PanicRoots {
        fn trace(&self, t: &mut Tracer<'_>) {
            t.slot(&self.slot);
            let calls = self.calls.get() + 1;
            self.calls.set(calls);
            if self.panic_at.get() == Some(calls) {
                panic!("stop during marking");
            }
        }
    }

    let mut heap = Heap::new(HeapConfig::default());
    let (parent, child_id) = heap.epoch(|ctx| {
        let child = ctx.alloc_str("保持する子", "test").unwrap();
        let parent = ctx.alloc_fields(FieldsKind::Ctor, 0, &[child]).unwrap();
        (ctx.new_slot(parent), ctx.object_id(child).unwrap())
    });
    let roots = PanicRoots {
        slot: parent,
        calls: Cell::new(0),
        panic_at: Cell::new(None),
    };
    // 検証器の呼び出し数を測り、その後の印付けで親を積んだ直後に止める。
    heap.verify(&roots).unwrap();
    roots.panic_at.set(Some(roots.calls.get() + 1));
    roots.calls.set(0);
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            heap.collect(&roots);
        }))
        .is_err()
    );

    roots.panic_at.set(None);
    heap.collect(&roots);
    // 解放済みの領域を読まないよう、生存と不具合の有無を中身より先に確かめる。
    assert!(
        heap.object_ids().contains(&child_id),
        "{:?}",
        heap.take_fault()
    );
    assert!(heap.take_fault().is_none());
    heap.epoch(|ctx| {
        let parent = ctx.load(&roots.slot);
        let child = ctx.field(parent, 0).unwrap();
        assert_eq!(ctx.str(child), Some("保持する子"));
    });
}

#[derive(Default)]
struct Model {
    edges: BTreeMap<ObjId, Vec<ObjId>>,
    bytes: BTreeMap<ObjId, u64>,
}
impl Model {
    fn add(
        &mut self,
        heap: &mut Heap,
        children: &[ObjId],
        make: impl for<'e> FnOnce(&mut NoGcCtx<'e>) -> Value<'e>,
    ) -> (Slot, ObjId) {
        // 確保器の量の計数を確かめる。対象ごとの記録から生存分だけを合計する。
        let before = heap.stats().allocated_bytes;
        let (slot, id) = heap.epoch(|ctx| {
            let value = make(ctx);
            (ctx.new_slot(value), ctx.object_id(value).unwrap())
        });
        self.edges.insert(id, children.to_vec());
        self.bytes.insert(id, heap.stats().allocated_bytes - before);
        (slot, id)
    }
    fn reachable(&self, roots: &[ObjId]) -> BTreeSet<ObjId> {
        let mut found = BTreeSet::new();
        let mut pending = roots.to_vec();
        while let Some(id) = pending.pop() {
            if found.insert(id) {
                pending.extend(&self.edges[&id]);
            }
        }
        found
    }
    fn collect_and_check(&self, heap: &mut Heap, roots: &RootStack, ids: &[ObjId]) {
        let expected = self.reachable(ids);
        let before_ids: BTreeSet<_> = heap.object_ids().into_iter().collect();
        let before = heap.stats();
        heap.collect(roots);
        let after = heap.stats();
        assert_eq!(
            heap.object_ids().into_iter().collect::<BTreeSet<_>>(),
            expected
        );
        assert_eq!(
            after.frees - before.frees,
            u64::try_from(before_ids.len() - expected.len()).unwrap()
        );
        assert_eq!(after.collections - before.collections, 1);
        assert_eq!(
            after.roots_traced - before.roots_traced,
            u64::from(roots.len())
        );
        assert_eq!(
            after.live_bytes,
            expected.iter().map(|id| self.bytes[id]).sum::<u64>()
        );
        assert!(after.pause_nanos.is_empty());
        assert!(after.pause_total_nanos >= before.pause_total_nanos);
        assert!(after.pause_max_nanos >= before.pause_max_nanos);
        assert!(after.pause_total_nanos >= after.pause_max_nanos);
        assert_eq!(heap.verify(roots), Ok(()));
        assert!(heap.take_fault().is_none());
    }
}

// 生の並びは測定の設定でだけ保持し、合計と最大と同じ停止時間を表す（設計書 07-02「Metrics」）。
#[test]
fn pause_samples_are_recorded_when_requested() {
    let mut heap = Heap::new(HeapConfig {
        record_pauses: true,
        ..HeapConfig::default()
    });
    let roots = RootStack::new();
    heap.collect(&roots);
    let stats = heap.stats();
    assert_eq!(stats.collections, 1);
    assert_eq!(stats.pause_nanos.len(), 1);
    assert_eq!(stats.pause_total_nanos, stats.pause_nanos[0]);
    assert_eq!(stats.pause_max_nanos, stats.pause_nanos[0]);
}

#[test]
fn reachability_cycles_and_stats_match_independent_model() {
    let mut heap = Heap::new(HeapConfig::default());
    let mut roots = RootStack::new();
    let mut model = Model::default();
    let host_drops = Rc::new(Cell::new(0));
    let opaque_drops = Rc::new(Cell::new(0));
    let (shared, shared_id) =
        model.add(&mut heap, &[], |ctx| ctx.alloc_str("共有", "test").unwrap());
    let (bytes, bytes_id) = model.add(&mut heap, &[], |ctx| {
        ctx.alloc_bytes(&[0, 255, 7], "test").unwrap()
    });
    let (inner, inner_id) = model.add(&mut heap, &[shared_id, bytes_id], |ctx| {
        let items = [ctx.load(&shared), ctx.load(&bytes), ctx.load(&shared)];
        ctx.alloc_fields(FieldsKind::Ctor, 7, &items).unwrap()
    });
    let (outer, outer_id) = model.add(&mut heap, &[inner_id], |ctx| {
        let items = [ctx.load(&inner)];
        ctx.alloc_fields(FieldsKind::Ctor, 8, &items).unwrap()
    });
    let (cell, cell_id) = model.add(&mut heap, &[outer_id], |ctx| {
        let value = ctx.load(&outer);
        ctx.alloc_cell(value)
    });
    let (host, host_id) = model.add(&mut heap, &[cell_id, shared_id], |ctx| {
        let (cell, shared) = (ctx.load(&cell), ctx.load(&shared));
        let slots = vec![ctx.new_slot(cell), ctx.new_slot(shared)];
        ctx.alloc_host(Data {
            slots,
            drops: Rc::clone(&host_drops),
        })
    });
    let (cycle, cycle_id) = model.add(&mut heap, &[], |ctx| ctx.alloc_cell(Value::Unit));
    let (a, a_id) = model.add(&mut heap, &[cycle_id], |ctx| {
        let items = [ctx.load(&cycle)];
        ctx.alloc_fields(FieldsKind::Ctor, 1, &items).unwrap()
    });
    let (b, b_id) = model.add(&mut heap, &[a_id], |ctx| {
        let items = [ctx.load(&a)];
        ctx.alloc_fields(FieldsKind::Ctor, 2, &items).unwrap()
    });
    heap.epoch(|ctx| {
        {
            let held = ctx.load(&b);
            ctx.cell_set(ctx.load(&cycle), held)
        }
        .unwrap();
        let value = ctx.load(&host);
        roots.push(ctx, value);
        let value = ctx.load(&host);
        roots.push(ctx, value);
        roots.push(ctx, Value::Int(42));
        let value = ctx.load(&cycle);
        roots.push(ctx, value);
    });
    model.edges.insert(cycle_id, vec![b_id]);
    let (garbage, garbage_id) = model.add(&mut heap, &[], |ctx| {
        ctx.alloc_str("garbage", "test").unwrap()
    });
    let (garbage_host, _) = model.add(&mut heap, &[garbage_id], |ctx| {
        let garbage = ctx.load(&garbage);
        let slots = vec![ctx.new_slot(garbage)];
        ctx.alloc_host(Data {
            slots,
            drops: Rc::clone(&host_drops),
        })
    });
    let (garbage_opaque, _) = model.add(&mut heap, &[], |ctx| {
        ctx.alloc_opaque(Opaque(Rc::clone(&opaque_drops)))
    });
    // 準備の保存領域も手放し、指定した RootStack だけからの到達を確かめる。
    heap.epoch(|ctx| {
        ctx.discard(vec![
            shared,
            bytes,
            inner,
            outer,
            cell,
            host,
            cycle,
            a,
            b,
            garbage,
            garbage_host,
            garbage_opaque,
        ])
    });
    model.collect_and_check(&mut heap, &roots, &[host_id, cycle_id]);
    assert_eq!(host_drops.get(), 1);
    assert_eq!(opaque_drops.get(), 1);
    // 同じ根で二度回収し、印を消し忘れて辿りを省く退行も捕まえる。
    model.collect_and_check(&mut heap, &roots, &[host_id, cycle_id]);
    heap.epoch(|ctx| {
        let host = roots.get(ctx, RootIdx(0)).unwrap();
        let data = ctx.host::<Data>(host).unwrap();
        let cell = ctx.load(&data.slots[0]);
        let outer = ctx.cell_get(cell).unwrap();
        let inner = ctx.field(outer, 0).unwrap();
        assert_eq!(ctx.fields_header(outer), Some((FieldsKind::Ctor, 8)));
        assert_eq!(ctx.fields_header(inner), Some((FieldsKind::Ctor, 7)));
        assert_eq!(ctx.str(ctx.field(inner, 0).unwrap()), Some("共有"));
        assert_eq!(
            ctx.bytes(ctx.field(inner, 1).unwrap()),
            Some([0, 255, 7].as_slice())
        );
        assert!(ctx.same_object(ctx.field(inner, 0).unwrap(), ctx.field(inner, 2).unwrap()));
        let cycle = roots.get(ctx, RootIdx(3)).unwrap();
        let b = ctx.cell_get(cycle).unwrap();
        let a = ctx.field(b, 0).unwrap();
        assert!(ctx.same_object(ctx.field(a, 0).unwrap(), cycle));
        ctx.cell_set(cell, Value::Int(17)).unwrap();
    });
    model.edges.insert(cell_id, vec![]);
    model.collect_and_check(&mut heap, &roots, &[host_id, cycle_id]);
    heap.epoch(|ctx| {
        let host = roots.get(ctx, RootIdx(0)).unwrap();
        let data = ctx.host::<Data>(host).unwrap();
        assert_eq!(ctx.str(ctx.load(&data.slots[1])), Some("共有"));
        assert_eq!(
            ctx.cell_get(ctx.load(&data.slots[0])).unwrap().as_int(),
            Some(17)
        );
        roots.truncate(ctx, 3);
    });
    model.collect_and_check(&mut heap, &roots, &[host_id]);
    heap.epoch(|ctx| roots.truncate(ctx, 0));
    model.collect_and_check(&mut heap, &roots, &[]);
    assert_eq!(host_drops.get(), 2);
    assert_eq!(opaque_drops.get(), 1);
    model.collect_and_check(&mut heap, &roots, &[]);
}

#[test]
#[cfg_attr(
    not(miri),
    ignore = "long: 大きさで確かめるテスト。全体の検査（scripts/check.sh --full）で走らせる"
)]
fn million_linked_and_nested_fields_use_bounded_rust_stack() {
    // Miri は内部参照と回収の安全性を小さな構造で調べ、深さの検査は通常実行に残す。
    let depth = if cfg!(miri) { 64_u32 } else { 1_000_000_u32 };
    for linked in [true, false] {
        let mut heap = Heap::new(HeapConfig::default());
        let mut roots = RootStack::new();
        heap.epoch(|ctx| {
            let mut value = ctx.alloc_str("end", "test").unwrap();
            for i in 0..depth {
                value = if linked {
                    ctx.alloc_fields(FieldsKind::Ctor, i + 1, &[Value::Int(i64::from(i)), value])
                } else {
                    ctx.alloc_fields(FieldsKind::Ctor, i, &[value])
                }
                .unwrap();
            }
            roots.push(ctx, value);
        });
        let before = heap.stats();
        heap.collect(&roots);
        assert_eq!(heap.object_ids().len(), usize::try_from(depth).unwrap() + 1);
        assert_eq!(heap.stats().frees, before.frees);
        assert_eq!(heap.stats().live_bytes, before.allocated_bytes);
        heap.epoch(|ctx| {
            let mut value = roots.get(ctx, RootIdx(0)).unwrap();
            for i in (0..depth).rev() {
                let next = if linked {
                    assert_eq!(ctx.field(value, 0).unwrap().as_int(), Some(i64::from(i)));
                    1
                } else {
                    0
                };
                value = ctx.field(value, next).unwrap();
            }
            assert_eq!(ctx.str(value), Some("end"));
            roots.truncate(ctx, 0);
        });
        heap.collect(&roots);
        assert_eq!(heap.stats().frees - before.frees, u64::from(depth) + 1);
        assert!(heap.object_ids().is_empty());
        assert!(heap.take_fault().is_none());
    }
}

#[derive(Debug)]
struct OwnedBytes(Vec<u8>);
impl OpaqueData for OwnedBytes {
    fn heap_bytes(&self) -> usize {
        self.0.capacity()
    }
}
impl HostData for OwnedBytes {
    fn heap_bytes(&self) -> usize {
        self.0.capacity()
    }
}
impl Trace for OwnedBytes {
    fn trace(&self, _t: &mut Tracer<'_>) {}
}

// 関門: 公開の確保・書き換えから回収要求までの契約を守る。内部層の合計だけでは
// 回収方式への通知漏れを捕まえない。閾値を使い、A を読む差し込み口は加えない。
#[test]
fn discarded_opaque_owned_capacity_requests_collection() {
    if cfg!(feature = "gc-stress") {
        return;
    }
    let mut heap = Heap::new(HeapConfig {
        trigger_min_bytes: 8192,
        stress: false,
        ..HeapConfig::default()
    });
    heap.epoch(|ctx| {
        for i in 0..3 {
            assert_eq!(ctx.collect_requested(), i >= 2);
            ctx.alloc_opaque(OwnedBytes(Vec::with_capacity(4096)));
        }
        assert!(ctx.collect_requested());
    });
    heap.collect(&RootStack::new());
    assert!(heap.object_ids().is_empty());
    assert_eq!(heap.stats().live_bytes, 0);
    assert!(heap.take_fault().is_none());
}

#[test]
fn host_shrinkage_does_not_reduce_allocations_since_collection() {
    if cfg!(feature = "gc-stress") {
        return;
    }
    let mut probe = Heap::new(HeapConfig::default());
    probe.epoch(|ctx| {
        ctx.alloc_host(OwnedBytes(Vec::new()));
    });
    let base = probe.stats().allocated_bytes;
    let mut heap = Heap::new(HeapConfig {
        trigger_min_bytes: base + 6144,
        stress: false,
        ..HeapConfig::default()
    });
    let added_capacity = heap.epoch(|ctx| {
        let host = ctx.alloc_host(OwnedBytes(Vec::new()));
        let mut added_capacity = 0;
        for size in [4096, 0] {
            added_capacity += ctx
                .host_mut(host, |data: &mut OwnedBytes, _| {
                    data.0 = Vec::with_capacity(size);
                    data.0.capacity()
                })
                .unwrap();
            assert!(!ctx.collect_requested());
        }
        added_capacity += ctx
            .host_mut(host, |data: &mut OwnedBytes, _| {
                data.0 = Vec::with_capacity(4096);
                data.0.capacity()
            })
            .unwrap();
        assert!(ctx.collect_requested());
        added_capacity
    });
    assert_eq!(
        heap.stats().allocated_bytes,
        base + u64::try_from(added_capacity).unwrap()
    );
    heap.collect(&RootStack::new());
    assert_eq!(heap.stats().live_bytes, 0);
    assert!(heap.take_fault().is_none());
}

#[test]
fn threshold_and_signal_follow_allocated_bytes_and_last_live_bytes() {
    // gc-stress は閾値による偽を上書きするので、その構成は専用の強制テストが持つ。
    if cfg!(feature = "gc-stress") {
        return;
    }
    // 一つの空文字列の頭・切り上げ込みの量を公開の統計で読む。
    let mut probe = Heap::new(HeapConfig::default());
    probe.epoch(|ctx| {
        ctx.alloc_str("", "test").unwrap();
    });
    let unit = probe.stats().allocated_bytes;
    for percent in [50, 100, 200] {
        let mut heap = Heap::new(HeapConfig {
            trigger_min_bytes: unit * 3,
            trigger_factor_percent: percent,
            stress: false,
            ..HeapConfig::default()
        });
        let mut roots = RootStack::new();
        assert!(!heap.collect_requested());
        heap.epoch(|ctx| {
            for i in 1..=8 {
                let value = ctx.alloc_str("", "test").unwrap();
                roots.push(ctx, value);
                assert_eq!(ctx.collect_requested(), i >= 3);
                assert_eq!(ctx.take_collect_signal(), i == 3);
                assert!(!ctx.take_collect_signal());
            }
        });
        assert_eq!(heap.stats().frees, 0);
        assert_eq!(heap.object_ids().len(), 8);
        heap.collect(&roots);
        assert_eq!(heap.stats().live_bytes, unit * 8);
        let count = u64::from(percent) * 8 / 100;
        for _ in 0..2 {
            assert!(!heap.collect_requested());
            let before = heap.stats().allocated_bytes;
            heap.epoch(|ctx| {
                assert!(!ctx.take_collect_signal());
                for i in 1..=count + 1 {
                    ctx.alloc_str("", "test").unwrap();
                    assert_eq!(ctx.collect_requested(), i >= count);
                    assert_eq!(ctx.take_collect_signal(), i == count);
                    assert!(!ctx.take_collect_signal());
                }
            });
            assert_eq!(heap.stats().allocated_bytes - before, unit * (count + 1));
            assert!(heap.collect_requested());
            let frees = heap.stats().frees;
            heap.collect(&roots);
            assert_eq!(heap.stats().frees - frees, count + 1);
            assert_eq!(heap.stats().live_bytes, unit * 8);
            heap.epoch(|ctx| assert!(!ctx.take_collect_signal()));
        }
        heap.epoch(|ctx| roots.truncate(ctx, 0));
        heap.collect(&roots);
        assert_eq!(heap.stats().live_bytes, 0);
        heap.epoch(|ctx| {
            for i in 1..=3 {
                ctx.alloc_str("", "test").unwrap();
                assert_eq!(ctx.collect_requested(), i == 3);
            }
        });
        assert!(heap.take_fault().is_none());
    }
}

#[test]
fn stress_always_requests_and_allocation_rearms_signal() {
    let mut heap = Heap::new(HeapConfig {
        stress: true,
        ..HeapConfig::default()
    });
    let mut roots = RootStack::new();
    heap.epoch(|ctx| {
        assert!(ctx.take_collect_signal());
        assert!(!ctx.take_collect_signal());
    });
    for _ in 0..3 {
        assert!(heap.collect_requested());
        heap.epoch(|ctx| {
            assert!(ctx.collect_requested());
            assert!(!ctx.take_collect_signal());
        });
        heap.collect(&roots);
        assert!(heap.collect_requested());
        heap.epoch(|ctx| {
            assert!(ctx.collect_requested());
            assert!(!ctx.take_collect_signal());
            let value = ctx.alloc_str("stress", "test").unwrap();
            roots.push(ctx, value);
            assert!(ctx.take_collect_signal());
            let value = ctx.alloc_str("stress", "test").unwrap();
            roots.push(ctx, value);
            assert!(!ctx.take_collect_signal());
        });
    }
    heap.collect(&roots);
    assert_eq!(heap.object_ids().len(), 6);
    assert!(heap.take_fault().is_none());
}

// 関門: 課金の量は回収の要求の位置を決める（設計書 02-09「Memory management」）。二つの内部の層が同じ量を
// 数えることを、実装と独立に書いた式で確かめる。頭 32 バイトと中身を 16 バイトに切り上げ、大きさ別の区分
// （32〜4096）の収まる最小のものに丸める。区分の外と機能 `heap-per-object` は切り上げた大きさのまま。
fn expected_charge(body: usize) -> u64 {
    const CLASSES: [usize; 14] = [
        32, 64, 96, 128, 192, 256, 384, 512, 768, 1024, 1536, 2048, 3072, 4096,
    ];
    let size = (32 + body).div_ceil(16) * 16;
    let charged = if cfg!(feature = "heap-per-object") {
        size
    } else {
        CLASSES.iter().copied().find(|c| *c >= size).unwrap_or(size)
    };
    u64::try_from(charged).unwrap()
}

#[test]
fn charges_at_size_class_boundaries_match_the_independent_formula() {
    // heap-verify を付けない構成では、どちらの層も値が 16 バイトなので、欄の数の期待も同じ定数になる。
    #[cfg(not(feature = "heap-verify"))]
    assert_eq!(std::mem::size_of::<Value<'static>>(), 16);
    let value_size = std::mem::size_of::<Value<'static>>();
    let mut heap = Heap::new(HeapConfig::default());
    let mut lens = vec![0_usize, 1, 10000, 4065];
    for class in [
        32_usize, 64, 96, 128, 192, 256, 384, 512, 768, 1024, 1536, 2048, 3072, 4096,
    ] {
        for total in [class - 1, class, class + 1] {
            if let Some(len) = total.checked_sub(32) {
                lens.push(len);
            }
        }
    }
    let mut slots = Vec::new();
    for len in lens {
        let before = heap.stats().allocated_bytes;
        let text = "x".repeat(len);
        slots.push(heap.epoch(|ctx| {
            let value = ctx.alloc_str(&text, "test").unwrap();
            ctx.new_slot(value)
        }));
        assert_eq!(
            heap.stats().allocated_bytes - before,
            expected_charge(len),
            "string of {len} bytes"
        );
    }
    for fields in [
        0_usize, 1, 2, 3, 4, 5, 6, 10, 11, 14, 22, 30, 62, 126, 254, 255, 300,
    ] {
        let before = heap.stats().allocated_bytes;
        slots.push(heap.epoch(|ctx| {
            let items = vec![Value::Int(1); fields];
            let value = ctx.alloc_fields(FieldsKind::Ctor, 0, &items).unwrap();
            ctx.new_slot(value)
        }));
        assert_eq!(
            heap.stats().allocated_bytes - before,
            expected_charge(fields * value_size),
            "{fields} fields"
        );
    }
    // Cell は頭と中身を 16 バイトに切り上げて 64 バイト。中身の型の大きさ（構成ごとに違う）に依らず、
    // 確保の前後の量の差で照らす。
    let before = heap.stats().allocated_bytes;
    slots.push(heap.epoch(|ctx| {
        let value = ctx.alloc_cell(Value::Unit);
        ctx.new_slot(value)
    }));
    assert_eq!(heap.stats().allocated_bytes - before, 64, "cell");
    heap.epoch(|ctx| {
        for slot in slots {
            ctx.discard(slot);
        }
    });
}

// 回収の要求は、前の回収からの確保の量が閾値に達した確保で立つ（境目の直前では立たない）。
#[test]
fn collection_request_rises_exactly_at_the_charge_threshold() {
    if cfg!(feature = "gc-stress") {
        // gc-stress は常に要求を立てるので、境目を観察できない。
        return;
    }
    let mut heap = Heap::new(HeapConfig {
        trigger_min_bytes: 64 * 64 + 1,
        stress: false,
        ..HeapConfig::default()
    });
    let mut roots = RootStack::new();
    let text = "y".repeat(20);
    assert_eq!(expected_charge(20), 64);
    for _ in 0..64 {
        heap.epoch(|ctx| {
            let value = ctx.alloc_str(&text, "test").unwrap();
            roots.push(ctx, value);
        });
        assert!(!heap.collect_requested());
    }
    assert_eq!(heap.stats().allocated_bytes, 64 * 64);
    heap.epoch(|ctx| {
        let value = ctx.alloc_str(&text, "test").unwrap();
        roots.push(ctx, value);
        assert!(ctx.take_collect_signal());
    });
    assert!(heap.collect_requested());
    heap.collect(&roots);
    assert!(!heap.collect_requested());
    assert_eq!(heap.stats().live_bytes, 65 * 64);
    heap.epoch(|ctx| roots.truncate(ctx, 0));
}

// 割当ての標本（設計書 02-09「Profiler measurements」）。二つの内部の層に同じ試験を当てる。

// 大きさの違う文字列を確保し、回収の要求があれば根を半分に減らして回収する。回収の知らせを受けた確保の番号、
// 回収の回数、標本の重みの和と知らせの数、確保した量の合計を返す。`interval` が `Some` なら割当ての標本を始める。
fn allocation_run(interval: Option<u64>) -> (Vec<usize>, u64, u64, u64, u64) {
    let mut heap = Heap::new(HeapConfig {
        trigger_min_bytes: 20_000,
        ..HeapConfig::default()
    });
    if let Some(interval) = interval {
        heap.sample_allocations(interval, 0x85EB_CA6B);
    }
    let mut roots = RootStack::new();
    let mut collected_at = Vec::new();
    let (mut weight, mut samples) = (0, 0);
    for i in 0..3_000 {
        let text = "x".repeat(i % 300);
        let collect = heap.epoch(|ctx| {
            let value = ctx.alloc_str(&text, "test").unwrap();
            roots.push(ctx, value);
            let signals = if interval.is_some() {
                ctx.take_signals()
            } else {
                super::stats::HeapSignals(u8::from(ctx.take_collect_signal()))
            };
            if signals.sample() {
                samples += 1;
                weight += ctx.take_sample_weight();
            }
            signals.collect()
        });
        if collect {
            collected_at.push(i);
            heap.epoch(|ctx| {
                let keep = roots.len() / 2;
                roots.truncate(ctx, keep);
            });
            heap.collect(&roots);
        }
    }
    assert!(heap.take_fault().is_none());
    let stats = heap.stats();
    (
        collected_at,
        stats.collections,
        weight,
        samples,
        stats.allocated_bytes,
    )
}

// 関門: 割当ての標本を始めても、回収を要求する確保の位置と回収の回数は変わらない。重み × 間隔は確保した量の
// 見積もりで、間隔 1 では確保した量と等しい。種が固定なので重みは決まっている。重みは課金の規則で決まり、
// 大きさ別の区分に丸める層と、丸めない機能 `heap-per-object` の層で異なる（`expected_charge`）。同じ課金の規則の
// 層の間では同じ値になる（この試験を両方の層の構成で走らせる）。大きさが 0〜300 バイトの確保でも、間隔に近い
// 大きさの確保を少なく見積もらない（設計書 02-09「Profiler measurements」）。
#[test]
fn allocation_sampling_keeps_the_collection_points_and_weighs_the_bytes() {
    let (plain, collections, weight, samples, total) = allocation_run(None);
    assert!(!plain.is_empty());
    assert_eq!((weight, samples), (0, 0));
    // 区分に丸める層と丸めない層の、間隔 64 と 4,096 の重み。
    let (weight_64, weight_4096) = if cfg!(feature = "heap-per-object") {
        (8_823, 130)
    } else {
        (10_342, 155)
    };
    for interval in [1u64, 64, 4_096, 1 << 30] {
        let (points, sampled_collections, weight, samples, sampled_total) =
            allocation_run(Some(interval));
        assert_eq!(points, plain, "{interval}");
        assert_eq!(sampled_collections, collections, "{interval}");
        assert_eq!(sampled_total, total, "{interval}");
        assert!(samples <= weight, "{interval}");
        let estimate = weight as f64 * interval as f64 / total as f64;
        match interval {
            1 => assert_eq!(weight, total),
            // 標本は区分に丸める層で 2,696、丸めない層で 2,639 で、見積もりは確保の量の 0.992 倍と 0.996 倍。
            64 => {
                assert!((0.97..1.03).contains(&estimate), "{interval}: {estimate}");
                assert_eq!(weight, weight_64);
            }
            // 標本は 151 と 126 なので、見積もりの揺れは 1 割ほどある（0.952 倍と 0.939 倍）。
            4_096 => {
                assert!((0.85..1.15).contains(&estimate), "{interval}: {estimate}");
                assert_eq!(weight, weight_4096);
            }
            _ => assert_eq!(weight, 0, "{interval}"),
        }
    }
}

// 関門: 一回の大きな確保が越えた標本の位置の数を一度の計算で重みにし、次の閾値をその確保の後に引く。回収の閾値も
// 越えたら、二つの知らせが一度に立つ。回収を要求している間も、標本の閾値は確保ごとに確かめる。
#[test]
fn one_large_allocation_crosses_many_points_and_both_thresholds() {
    if cfg!(feature = "gc-stress") {
        return;
    }
    for collect_at in [u64::MAX / 2, 500_000] {
        let mut heap = Heap::new(HeapConfig {
            trigger_min_bytes: collect_at,
            stress: false,
            ..HeapConfig::default()
        });
        heap.sample_allocations(100, 1);
        let threshold = heap.sample_threshold().unwrap();
        assert!(threshold >= 1);
        let text = "x".repeat(1_000_000);
        let (signals, weight) = heap.epoch(|ctx| {
            ctx.alloc_str(&text, "test").unwrap();
            (ctx.take_signals(), ctx.take_sample_weight())
        });
        let allocated = heap.stats().allocated_bytes;
        assert!(signals.sample());
        assert_eq!(signals.collect(), collect_at == 500_000);
        // 越えた量の商に 1 を足し、余りがあれば確率 `余り / 間隔` でもう 1 を足す。
        let beyond = allocated - threshold;
        assert!(
            weight == 1 + beyond / 100
                || (!beyond.is_multiple_of(100) && weight == 2 + beyond / 100),
            "{weight} {beyond}"
        );
        assert!(heap.sample_threshold().unwrap() > allocated);
        // 回収を要求している間（または要求の無い間）の小さな確保も、標本の閾値を越えれば知らせる。回収の知らせは
        // 二度立たない。
        let mut sampled = 0;
        heap.epoch(|ctx| {
            for _ in 0..2_000 {
                ctx.alloc_str("", "test").unwrap();
                let signals = ctx.take_signals();
                assert!(!signals.collect());
                if signals.sample() {
                    sampled += 1;
                    assert!(ctx.take_sample_weight() >= 1);
                }
            }
        });
        assert!(sampled > 100, "{sampled}");
        assert_eq!(heap.collect_requested(), collect_at == 500_000);
    }
}

// 関門: 回収が確保の量を 0 に戻すとき、標本の閾値をその量だけ下げ、次の標本の位置までの距離を引き継ぐ。回収は
// 標本の知らせと重みを消さない。測らないヒープには標本の閾値が無い。
#[test]
fn a_collection_carries_the_distance_to_the_next_sampling_point() {
    if cfg!(feature = "gc-stress") {
        return;
    }
    let mut plain = Heap::new(HeapConfig::default());
    assert_eq!(plain.sample_threshold(), None);
    plain.epoch(|ctx| assert!(!ctx.take_signals().any()));
    let mut heap = Heap::new(HeapConfig {
        trigger_min_bytes: u64::MAX / 2,
        stress: false,
        ..HeapConfig::default()
    });
    heap.sample_allocations(1 << 20, 2);
    let roots = RootStack::new();
    heap.epoch(|ctx| {
        for _ in 0..10 {
            ctx.alloc_str("small", "test").unwrap();
        }
    });
    let before = heap.stats().allocated_bytes;
    let threshold = heap.sample_threshold().unwrap();
    assert!(threshold > before);
    heap.collect(&roots);
    assert_eq!(heap.sample_threshold(), Some(threshold - before));
    // 標本の知らせは回収の後の最初の受け取りまで残る。
    heap.sample_allocations(1, 3);
    heap.epoch(|ctx| {
        ctx.alloc_str("small", "test").unwrap();
    });
    heap.collect(&roots);
    let (signals, weight) = heap.epoch(|ctx| (ctx.take_signals(), ctx.take_sample_weight()));
    assert!(signals.sample() && !signals.collect());
    assert!(weight >= 1);
    assert!(heap.take_fault().is_none());
}
