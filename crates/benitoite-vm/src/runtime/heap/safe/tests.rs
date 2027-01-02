//! `unsafe` を書かない内部の層の試験（機能 `heap-safe`）。
//! 作成時の関門: `unsafe` を使う内部の層の `gc-mark-sweep` だけの構成は、根に入れなかった `Slot` を回収の後に読むと
//! 解放した対象を読む
//! （`runtime::heap` の先頭の「安全の範囲」）。この層では世代の照合で必ず見つけ、決まった誤りにすることを、
//! 公開の層の操作だけで確かめる。添字の再使用で別の対象を読む退行（同じ添字の取り違え）も捕まえる。

#![forbid(unsafe_code)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::AtomicU32;

use super::super::ObjKind;
use super::super::trace::Tracer;
use super::super::value::Epoch;
use super::super::{
    FieldsKind, Heap, HeapConfig, HeapFaultKind, HostData, ObjId, RootIdx, RootStack, Slot, Trace,
    Value,
};
use super::{HeapCore, HeapNo, ObjAddr, STALE_REFERENCE_STOP, charged_capacity, issue_heap_no};

// 古い参照を元にした部分の確保は、添字が再使用されていても世代の照合で断り、確保せずに止める。
#[test]
fn byte_slices_reject_a_stale_source_at_a_reused_index() {
    let mut heap = Heap::new(HeapConfig::default());
    let old = heap.epoch(|ctx| {
        let value = ctx.alloc_bytes(b"old", "test").unwrap();
        ctx.new_slot(value)
    });
    heap.collect(&RootStack::new());
    let mut roots = RootStack::new();
    heap.epoch(|ctx| {
        let new = ctx.alloc_bytes(b"new", "test").unwrap();
        roots.push(ctx, new);
    });
    let raw = old.raw().0;
    let allocations = heap.stats().allocations;
    heap.epoch(|ctx| {
        let new = roots.get(ctx, RootIdx(0)).unwrap();
        let (old_addr, new_addr) = (addr_of(&old), new.as_obj().unwrap().addr());
        assert_eq!(old_addr.index, new_addr.index);
        assert_ne!(old_addr.generation, new_addr.generation);
        let stale = super::retime(raw, Epoch::new());
        assert!(matches!(
            ctx.alloc_bytes_slice(stale, 0..1, "test"),
            Err(crate::runtime::Stop::Internal(_))
        ));
    });
    stale_fault(&mut heap);
    assert_eq!(heap.stats().allocations, allocations);
    heap.epoch(|ctx| {
        let new = roots.get(ctx, RootIdx(0)).unwrap();
        let part = ctx.alloc_bytes_slice(new, 1..3, "test").unwrap().unwrap();
        assert_eq!(ctx.bytes(part), Some(&b"ew"[..]));
    });
    assert!(heap.take_fault().is_none());
    // 古い Slot を終え、根を空にした後にも不具合が残らない。
    heap.epoch(|ctx| {
        ctx.discard(old);
        roots.truncate(ctx, 0);
    });
    assert!(heap.take_fault().is_none());
}

fn addr_of(slot: &Slot) -> ObjAddr {
    slot.raw().0.as_obj().unwrap().addr()
}

fn stale_fault(heap: &mut Heap) {
    let fault = heap.take_fault().expect("stale reference fault");
    assert_eq!(fault.kind, HeapFaultKind::StaleReference);
    assert!(
        fault.detail.starts_with(STALE_REFERENCE_STOP),
        "{}",
        fault.detail
    );
}

#[derive(Debug)]
struct Counted {
    id: u32,
    drops: Rc<Cell<u32>>,
}
impl Trace for Counted {
    fn trace(&self, _t: &mut Tracer<'_>) {}
}
impl HostData for Counted {}
impl Drop for Counted {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[derive(Debug, Default)]
struct Keep(Vec<Slot>);
impl Trace for Keep {
    fn trace(&self, t: &mut Tracer<'_>) {
        t.slots(&self.0);
    }
}
impl HostData for Keep {}

// heap-safe は heap-verify を加えても値に欄を足さないので、どの組み合わせでも 16 バイトを求める。
#[test]
fn value_and_slot_stay_sixteen_bytes() {
    let value_size = std::mem::size_of::<Value<'static>>();
    let slot_size = std::mem::size_of::<Slot>();
    println!("heap-safe: Value={value_size}, Slot={slot_size}");
    assert_eq!((value_size, slot_size), (16, 16));
}

#[test]
fn unrooted_slot_read_after_collection_is_a_stale_reference() {
    let mut heap = Heap::new(HeapConfig::default());
    let mut saved = heap.epoch(|ctx| {
        let text = ctx.alloc_str("omitted", "test").unwrap();
        ctx.new_slot(text)
    });
    heap.collect(&RootStack::new());
    assert!(heap.object_ids().is_empty());
    assert!(heap.take_fault().is_none());
    heap.epoch(|ctx| assert!(matches!(ctx.load(&saved), Value::Unit)));
    assert_eq!(
        heap.take_fault().unwrap().kind,
        HeapFaultKind::StaleReference
    );
    heap.epoch(|ctx| assert!(matches!(ctx.take(&mut saved), Value::Unit)));
    assert_eq!(
        heap.take_fault().unwrap().kind,
        HeapFaultKind::StaleReference
    );
}

// 解放した添字を次の確保が使っても、古い Slot は新しい対象を読まない（世代の照合）。
#[test]
fn reused_index_does_not_alias_the_new_object() {
    let mut heap = Heap::new(HeapConfig::default());
    let old = heap.epoch(|ctx| {
        let text = ctx.alloc_str("old", "test").unwrap();
        ctx.new_slot(text)
    });
    heap.collect(&RootStack::new());
    let mut roots = RootStack::new();
    heap.epoch(|ctx| {
        let new = ctx.alloc_str("new", "test").unwrap();
        roots.push(ctx, new);
    });
    assert_eq!(heap.object_ids().len(), 1);
    heap.epoch(|ctx| {
        assert!(matches!(ctx.load(&old), Value::Unit));
        let new = roots.get(ctx, super::super::RootIdx(0)).unwrap();
        assert_eq!(ctx.str(new), Some("new"));
    });
    assert_eq!(
        heap.take_fault().unwrap().kind,
        HeapFaultKind::StaleReference
    );
}

// Trace が訪れなかった Host の中の Slot（H5 の違反）も、未定義の動作にならず決まった誤りになる。
#[test]
fn untraced_host_slot_is_rejected_by_slot_ops() {
    #[derive(Debug, Default)]
    struct Hidden(Vec<Slot>);
    impl Trace for Hidden {
        fn trace(&self, _t: &mut Tracer<'_>) {}
    }
    impl HostData for Hidden {}

    let mut heap = Heap::new(HeapConfig::default());
    let mut roots = RootStack::new();
    heap.epoch(|ctx| {
        let child = ctx
            .alloc_fields(FieldsKind::Ctor, 3, &[Value::Int(1)])
            .unwrap();
        let host = {
            let hidden = Hidden(vec![ctx.new_slot(child)]);
            ctx.alloc_host(hidden)
        };
        roots.push(ctx, host);
    });
    heap.collect(&roots);
    assert_eq!(heap.object_ids().len(), 1);
    heap.epoch(|ctx| {
        let host = roots.get(ctx, super::super::RootIdx(0)).unwrap();
        let read = ctx
            .host_mut::<Hidden, _>(host, |data, ops| ops.load(&data.0[0]))
            .unwrap();
        assert!(matches!(read, Value::Unit));
        roots.truncate(ctx, 0);
    });
    assert_eq!(
        heap.take_fault().unwrap().kind,
        HeapFaultKind::StaleReference
    );
    heap.collect(&roots);
    assert!(heap.object_ids().is_empty());
}

// 古い Slot を根に渡した回収は、不具合を記録して何も解放しない。
#[test]
fn collection_with_a_stale_root_records_a_fault_and_frees_nothing() {
    let mut heap = Heap::new(HeapConfig::default());
    let stale = heap.epoch(|ctx| {
        let text = ctx.alloc_str("gone", "test").unwrap();
        ctx.new_slot(text)
    });
    heap.collect(&RootStack::new());
    let keep = heap.epoch(|ctx| {
        let live = ctx.alloc_str("live", "test").unwrap();
        let garbage = ctx.alloc_str("garbage", "test").unwrap();
        {
            let slot = ctx.new_slot(garbage);
            ctx.discard(slot)
        };
        Keep(vec![stale, ctx.new_slot(live)])
    });
    let frees = heap.stats().frees;
    heap.collect(&keep);
    assert_eq!(heap.stats().frees, frees);
    assert_eq!(heap.object_ids().len(), 2);
    let fault = heap.take_fault().unwrap();
    #[cfg(feature = "heap-verify")]
    assert_eq!(fault.kind, HeapFaultKind::ReachableFreed);
    #[cfg(not(feature = "heap-verify"))]
    assert_eq!(fault.kind, HeapFaultKind::StaleReference);
}

// Host の値は別の表に置く。回収で Host の対象を捨てると、その Rust の値も一度だけ捨てる。
#[test]
fn host_values_are_dropped_once_with_their_objects() {
    let drops = Rc::new(Cell::new(0));
    let counted = |id| Counted {
        id,
        drops: Rc::clone(&drops),
    };
    let mut heap = Heap::new(HeapConfig::default());
    let mut roots = RootStack::new();
    heap.epoch(|ctx| {
        for id in 0..3 {
            let host = ctx.alloc_host(counted(id));
            roots.push(ctx, host);
        }
        ctx.alloc_host(counted(3));
    });
    heap.collect(&roots);
    assert_eq!(drops.get(), 1);
    heap.epoch(|ctx| roots.truncate(ctx, 1));
    heap.collect(&roots);
    assert_eq!(drops.get(), 3);
    drop(heap);
    assert_eq!(drops.get(), 4);
}

// 関門（H9）: ヒープの番号が一周すると、破棄したヒープの古い Slot が新しいヒープの最初の対象を指す。
// 払い出しは使った番号を二度と返さず、尽きたら払い出さないことを、局所の計数器で上限の手前から確かめる。
#[test]
fn heap_numbers_are_never_reissued_at_the_upper_limit() {
    let counter = AtomicU32::new(u32::MAX - 1);
    assert_eq!(issue_heap_no(&counter), Some(HeapNo(u32::MAX - 1)));
    assert_eq!(issue_heap_no(&counter), None);
    assert_eq!(issue_heap_no(&counter), None);
    let fresh = AtomicU32::new(1);
    assert_eq!(issue_heap_no(&fresh), Some(HeapNo(1)));
    assert_eq!(issue_heap_no(&fresh), Some(HeapNo(2)));
}

// 番号を払い出せなかったヒープは誤りの状態になり、確保と Slot の読み出しを断る（公開の API の形は変えない）。
#[test]
fn exhausted_heap_refuses_allocation_and_slot_reads() {
    let mut other = Heap::new(HeapConfig::default());
    let foreign = other.epoch(|ctx| {
        let text = ctx.alloc_str("other", "test").unwrap();
        ctx.new_slot(text)
    });
    let mut core = HeapCore::with_heap_no(HeapConfig::default(), None);
    assert_eq!(
        core.take_fault().unwrap().kind,
        HeapFaultKind::CorruptHeader
    );
    let before = core.stats();
    let stop = core.alloc_str(Epoch::new(), "refused").unwrap_err();
    let fault = core.take_fault().unwrap();
    assert_eq!(fault.kind, HeapFaultKind::CorruptHeader);
    assert!(core.take_fault().is_none());
    for capacity in [7, 128] {
        let mut text = String::with_capacity(capacity);
        text.push_str("refused");
        assert_eq!(text.len() == text.capacity(), capacity == 7);
        let result = core.alloc_str_owned(Epoch::new(), text);
        assert_eq!(result.unwrap_err(), stop);
        assert_eq!(core.take_fault().unwrap(), fault);
        assert!(core.take_fault().is_none());
        assert!(core.object_ids().is_empty());
        assert_eq!(core.stats(), before);
    }
    assert!(matches!(
        core.slot_load(&foreign, Epoch::new()),
        Value::Unit
    ));
    assert_eq!(
        core.take_fault().unwrap().kind,
        HeapFaultKind::CorruptHeader
    );
    other.epoch(|ctx| ctx.discard(foreign));
}

// 関門（S2）: 同じ添字を続けて再使用しても、最後の世代だけが読め、過去の全ての世代は古い参照になる。
// 添字と世代を直接確かめ、公開の層から読めることだけでは捕まえない取り違えを捕まえる。
#[test]
fn repeated_reuse_of_one_index_rejects_every_older_generation() {
    let mut heap = Heap::new(HeapConfig::default());
    let mut old = Vec::new();
    for round in 0..100_u32 {
        let slot = heap.epoch(|ctx| {
            let text = ctx.alloc_str(&round.to_string(), "test").unwrap();
            ctx.new_slot(text)
        });
        let addr = addr_of(&slot);
        assert_eq!(addr.index, 0);
        assert_eq!(addr.generation, round);
        if round < 99 {
            heap.collect(&RootStack::new());
        }
        old.push(slot);
    }
    let last = old.pop().unwrap();
    heap.epoch(|ctx| assert_eq!(ctx.str(ctx.load(&last)), Some("99")));
    assert!(heap.take_fault().is_none());
    for slot in &old {
        heap.epoch(|ctx| assert!(matches!(ctx.load(slot), Value::Unit)));
        stale_fault(&mut heap);
    }
    heap.epoch(|ctx| {
        ctx.discard(last);
        for slot in old {
            ctx.discard(slot);
        }
    });
}

// 一つの欄を親に直接置いても、前後の長さと同じ読み方、課金、再使用の条件を守る（O2・O9）。
#[test]
fn single_field_uses_the_same_length_charge_and_reuse_rules() {
    let mut core = HeapCore::new(HeapConfig::default());
    for items in [&[][..], &[Value::Int(1)], &[Value::Int(1), Value::Int(2)]] {
        let len = u32::try_from(items.len()).unwrap();
        let before = core.current_bytes;
        let parent = core
            .alloc_fields(Epoch::new(), FieldsKind::Ctor, 7, items)
            .unwrap();
        let charge = charged_capacity(ObjKind::Fields(FieldsKind::Ctor), len).unwrap();
        assert_eq!(core.current_bytes - before, u64::try_from(charge).unwrap());
        let object = core.object(parent).unwrap();
        assert_eq!(object.len, len);
        assert_eq!(
            matches!(object.payload, super::Payload::Field1(_)),
            len == 1
        );
        assert!(
            core.reuse_ctor(Epoch::new(), parent, 8, items)
                .unwrap()
                .is_none()
        );
        assert!(
            core.reuse_ctor(Epoch::new(), parent, 8, &[Value::Unit; 3])
                .is_err()
        );
        let slot = core.slot_new_slot(parent);
        for i in [0, 1, 2, u32::MAX] {
            let expected = items
                .get(usize::try_from(i).unwrap())
                .and_then(|v| v.as_int());
            assert_eq!(
                core.slot_field(&slot, Epoch::new(), FieldsKind::Ctor, i)
                    .unwrap()
                    .and_then(|v| v.as_int()),
                expected
            );
        }
        core.slot_release(&slot);
    }
    assert!(core.take_fault().is_none());
}

// 一要素の葉や一つの捕捉値を根にする。印付けで欄を見落とすと子だけが消える（H5）。
#[test]
fn single_field_retains_a_child_only_while_rooted() {
    for kind in [
        FieldsKind::ListNode,
        FieldsKind::Func,
        FieldsKind::Ctor,
        FieldsKind::Dict,
        FieldsKind::IoError,
        FieldsKind::NetworkError,
    ] {
        let mut heap = Heap::new(HeapConfig::default());
        let root = heap.epoch(|ctx| {
            let child = ctx.alloc_str("child", "test").unwrap();
            let parent = ctx.alloc_fields(kind, 1, &[child]).unwrap();
            ctx.new_slot(parent)
        });
        heap.collect(&root);
        assert_eq!(heap.object_ids().len(), 2);
        assert_eq!(heap.verify(&root), Ok(()));
        heap.epoch(|ctx| {
            let parent = ctx.load(&root);
            assert_eq!(ctx.fields_header(parent), Some((kind, 1)));
            let child = ctx.field(parent, 0).unwrap();
            assert_eq!(ctx.str(child), Some("child"));
            assert!(ctx.field(parent, 1).is_none());
            ctx.discard(root);
        });
        heap.collect(&RootStack::new());
        assert!(heap.object_ids().is_empty());
        assert!(heap.take_fault().is_none());
    }
}

// 子の添字を使い直しても、欄の読み、印付け、根からの検査と全対象の検査で世代を照合する（H4・H5）。
#[test]
fn single_field_rejects_an_old_child_generation() {
    let mut heap = Heap::new(HeapConfig::default());
    let (root, old) = heap.epoch(|ctx| {
        let child = ctx.alloc_str("old", "test").unwrap();
        let parent = ctx.alloc_fields(FieldsKind::Func, 3, &[child]).unwrap();
        (ctx.new_slot(parent), ctx.new_slot(child))
    });
    heap.free_object(old.raw().0.as_obj().unwrap()).unwrap();
    heap.epoch(|ctx| {
        let new = ctx
            .alloc_str("new", "test")
            .unwrap()
            .as_obj()
            .unwrap()
            .addr();
        assert_eq!(new.index, addr_of(&old).index);
        assert_ne!(new.generation, addr_of(&old).generation);
        assert!(ctx.load_field(&root, FieldsKind::Ctor, 0).is_none());
        assert!(matches!(
            ctx.load_field(&root, FieldsKind::Func, 1),
            Some(None)
        ));
        assert!(ctx.take_fault_in_epoch().is_none());
        assert!(matches!(
            ctx.load_field(&root, FieldsKind::Func, 0),
            Some(None)
        ));
        assert_eq!(
            ctx.take_fault_in_epoch().unwrap().kind,
            HeapFaultKind::StaleReference
        );
        assert!(ctx.field(ctx.load(&root), 0).is_none());
    });
    stale_fault(&mut heap);
    #[cfg(feature = "heap-verify")]
    {
        assert_eq!(
            heap.verify(&root).unwrap_err().kind,
            HeapFaultKind::ReachableFreed
        );
        assert_eq!(
            heap.verify(&RootStack::new()).unwrap_err().kind,
            HeapFaultKind::StaleReference
        );
    }
    heap.collect(&root);
    // 検証器を使うときは印付けの前に根からの検査で止まる。
    #[cfg(feature = "heap-verify")]
    assert_eq!(
        heap.take_fault().unwrap().kind,
        HeapFaultKind::ReachableFreed
    );
    #[cfg(not(feature = "heap-verify"))]
    stale_fault(&mut heap);
    assert_eq!(heap.object_ids().len(), 2);
    heap.epoch(|ctx| {
        ctx.discard(old);
        ctx.discard(root);
    });
}

// 親に置いた欄でも、壊れた種類や長さを検査で拒む（O2）。
#[cfg(feature = "heap-verify")]
#[test]
fn single_field_verify_rejects_boxed_singleton() {
    let mut core = HeapCore::new(HeapConfig::default());
    let hosts = super::HostStore::new();
    // 入口の振り分けを通さず、頭の長さだけは正しい不正な表現を作る（O2）。
    core.alloc_fields_boxed(Epoch::new(), FieldsKind::Ctor, 0, &[Value::Unit])
        .unwrap();
    assert_eq!(
        core.verify(&hosts, &RootStack::new()).unwrap_err().kind,
        HeapFaultKind::CorruptHeader
    );
}

#[cfg(feature = "heap-verify")]
#[test]
fn single_field_verify_rejects_corrupt_headers() {
    let mut core = HeapCore::new(HeapConfig::default());
    let hosts = super::HostStore::new();
    let kind = FieldsKind::Ctor;
    let parent = core
        .alloc_fields(Epoch::new(), kind, 0, &[Value::Unit])
        .unwrap();
    for (k, len) in [
        (ObjKind::Str, 1),
        (ObjKind::Fields(kind), 0),
        (ObjKind::Fields(kind), 2),
    ] {
        let object = core
            .objects
            .get_mut(parent.as_obj().unwrap().addr())
            .unwrap();
        object.kind = k;
        object.len = len;
        assert_eq!(
            core.verify(&hosts, &RootStack::new()).unwrap_err().kind,
            HeapFaultKind::CorruptHeader
        );
    }
}

// 同じ添字に同種の親があっても、欄を読む前にヒープの番号と世代を照合する（H4・H9）。
#[test]
fn slot_field_checks_the_parent_heap_and_generation() {
    fn parent(core: &mut HeapCore, n: i64) -> Slot {
        let value = core
            .alloc_fields(Epoch::new(), FieldsKind::Ctor, 0, &[Value::Int(n)])
            .unwrap();
        core.slot_new_slot(value)
    }

    let mut live = HeapCore::new(HeapConfig::default());
    let mut other = HeapCore::new(HeapConfig::default());
    let mut gone = HeapCore::with_heap_no(HeapConfig::default(), None);
    assert!(gone.take_fault().is_some());
    let immediate = live.slot_new_slot(Value::Int(7));
    let old = parent(&mut live, 1);
    let foreign = parent(&mut other, 2);
    assert_eq!(addr_of(&old), addr_of(&foreign));
    for (core, slot, expected) in [
        (&live, &immediate, None),
        (&gone, &immediate, None),
        (&live, &foreign, Some(HeapFaultKind::ForeignHeap)),
        (&gone, &foreign, Some(HeapFaultKind::CorruptHeader)),
    ] {
        assert!(
            core.slot_field(slot, Epoch::new(), FieldsKind::Ctor, 0)
                .is_none()
        );
        let fault = core.take_fault_in_epoch();
        assert_eq!(fault.as_ref().map(|f| f.kind), expected);
        if expected == Some(HeapFaultKind::CorruptHeader) {
            assert!(
                fault
                    .unwrap()
                    .detail
                    .contains("heap number space is exhausted")
            );
        }
        assert!(core.take_fault_in_epoch().is_none());
    }

    live.free_object(&mut super::HostStore::new(), addr_of(&old))
        .unwrap();
    let new = parent(&mut live, 3);
    assert_eq!(addr_of(&old).index, addr_of(&new).index);
    assert_ne!(addr_of(&old).generation, addr_of(&new).generation);
    assert!(
        live.slot_field(&old, Epoch::new(), FieldsKind::Ctor, 0)
            .is_none()
    );
    assert_eq!(
        live.take_fault_in_epoch().unwrap().kind,
        HeapFaultKind::StaleReference
    );
    assert!(live.take_fault_in_epoch().is_none());
    assert!(matches!(
        live.slot_field(&new, Epoch::new(), FieldsKind::Ctor, 0),
        Some(Some(Value::Int(3)))
    ));
    assert!(live.take_fault_in_epoch().is_none());
    live.slot_release(&old);
    live.slot_release(&new);
    other.slot_release(&foreign);
}

// 関門（H4・H5）: 回収の退行や直接の解放で子だけが解放されても、field は古い子を返さない。
#[test]
fn field_rejects_a_child_freed_directly() {
    let mut heap = Heap::new(HeapConfig::default());
    let (parent, child) = heap.epoch(|ctx| {
        let child = ctx.alloc_str("child", "test").unwrap();
        let parent = ctx
            .alloc_fields(FieldsKind::Ctor, 0, &[Value::Int(7), child])
            .unwrap();
        (ctx.new_slot(parent), ctx.new_slot(child))
    });
    heap.free_object(child.raw().0.as_obj().unwrap()).unwrap();
    // 種類が違えば古い子を読まない。範囲外と古い子は同じ Some(None) でも不具合の有無が違う。
    heap.epoch(|ctx| {
        assert!(ctx.load_field(&parent, FieldsKind::Func, 1).is_none());
        assert!(ctx.take_fault_in_epoch().is_none());
        for (index, expected) in [(2, None), (1, Some(HeapFaultKind::StaleReference))] {
            assert!(matches!(
                ctx.load_field(&parent, FieldsKind::Ctor, index),
                Some(None)
            ));
            assert_eq!(ctx.take_fault_in_epoch().map(|f| f.kind), expected);
            assert!(ctx.take_fault_in_epoch().is_none());
        }
        let parent = ctx.load(&parent);
        assert!(matches!(ctx.field(parent, 0), Some(Value::Int(7))));
        assert!(ctx.field(parent, 1).is_none());
    });
    stale_fault(&mut heap);
    heap.epoch(|ctx| {
        ctx.discard(parent);
        ctx.discard(child);
    });
}

// 先頭を隠した末尾でも、旧要素を読み終えてから追加する子を検査する。
// どちらの検査で止まっても、葉も頭も増やさない（設計書 03-06「Internal representation of List」）。
#[test]
fn append_checks_old_leaf_elements_before_the_new_child() {
    use crate::runtime::{Stop, list};
    for (index, stale_x) in [
        (Some(0), false),
        (Some(30), false),
        (None, true),
        (Some(30), true),
    ] {
        let mut heap = Heap::new(HeapConfig::default());
        let (list, child) = heap.epoch(|ctx| {
            let child = ctx.alloc_str("child", "test").unwrap();
            let mut items = [Value::Unit; 31];
            if let Some(i) = index {
                items[i] = child;
            }
            let list = list::from_values(ctx, &items, "test").unwrap();
            let tail = list::tail(ctx, list).unwrap().unwrap();
            (ctx.new_slot(tail), ctx.new_slot(child))
        });
        heap.free_object(child.raw().0.as_obj().unwrap()).unwrap();
        let before = heap.stats().allocations;
        heap.epoch(|ctx| {
            let tail = ctx.load(&list);
            let x = if stale_x {
                super::retime(child.raw().0, Epoch::new())
            } else {
                Value::Unit
            };
            let message = if index.is_some() {
                "invalid persistent list value or node"
            } else {
                "field refers to an invalid object"
            };
            let stop = list::append(ctx, tail, x, "test").unwrap_err();
            assert_eq!(stop, Stop::Internal(message.into()));
            ctx.discard(list);
            ctx.discard(child);
        });
        stale_fault(&mut heap);
        assert!(heap.take_fault().is_none());
        assert_eq!(heap.stats().allocations, before);
    }
}

// 古い根で回収を止めた後に、正しい根で回収し直すと、ごみを解放し、生存対象と統計が正しい。
// 印は回収ごとに作り直すので、止めた回の印が次の回に残らない。
#[test]
fn collection_after_a_stale_root_abort_frees_garbage_with_fresh_marks() {
    let mut heap = Heap::new(HeapConfig::default());
    let stale = heap.epoch(|ctx| {
        let text = ctx.alloc_str("gone", "test").unwrap();
        ctx.new_slot(text)
    });
    heap.collect(&RootStack::new());
    let (live, garbage) = heap.epoch(|ctx| {
        let live = ctx.alloc_str("live", "test").unwrap();
        let garbage = ctx.alloc_str("garbage", "test").unwrap();
        let garbage = ctx.new_slot(garbage);
        (ctx.new_slot(live), garbage)
    });
    let ids = heap.object_ids();
    let aborted = Keep(vec![stale, live, garbage]);
    let frees = heap.stats().frees;
    let collections = heap.stats().collections;
    heap.collect(&aborted);
    assert_eq!(heap.object_ids(), ids);
    assert_eq!(heap.stats().frees, frees);
    assert_eq!(heap.stats().collections, collections);
    assert!(heap.take_fault().is_some());
    let Keep(mut slots) = aborted;
    let garbage = slots.pop().unwrap();
    let live = slots.pop().unwrap();
    let stale = slots.pop().unwrap();
    heap.epoch(|ctx| {
        ctx.discard(stale);
        ctx.discard(garbage);
    });
    let kept = Keep(vec![live]);
    heap.collect(&kept);
    assert!(heap.take_fault().is_none());
    assert_eq!(heap.object_ids().len(), 1);
    assert_eq!(heap.stats().frees, frees + 1);
    assert_eq!(heap.stats().collections, collections + 1);
    let live_bytes = u64::try_from(charged_capacity(ObjKind::Str, 4).unwrap()).unwrap();
    assert_eq!(heap.stats().live_bytes, live_bytes);
    heap.epoch(|ctx| assert_eq!(ctx.str(ctx.load(&kept.0[0])), Some("live")));
    heap.collect(&RootStack::new());
    assert!(heap.object_ids().is_empty());
    assert!(heap.take_fault().is_none());
    heap.epoch(|ctx| {
        for slot in kept.0 {
            ctx.discard(slot);
        }
    });
}

// 印のビットの語の境目（63・64・127・128）と塊の境目（1023・1024）に、生存対象とごみを交互に置く。
#[test]
fn marks_at_word_and_chunk_boundaries_are_not_confused() {
    let mut heap = Heap::new(HeapConfig::default());
    let mut roots = RootStack::new();
    let mut expected = Vec::new();
    heap.epoch(|ctx| {
        for i in 0..1100_u32 {
            let value = ctx.alloc_str(&i.to_string(), "test").unwrap();
            if i % 2 == 0 {
                roots.push(ctx, value);
                expected.push(ctx.object_id(value).unwrap());
            }
        }
    });
    heap.collect(&roots);
    assert!(heap.take_fault().is_none());
    assert_eq!(heap.object_ids(), expected);
    heap.epoch(|ctx| {
        for (n, i) in [64_u32, 128, 1024].into_iter().enumerate() {
            let value = roots.get(ctx, RootIdx(i / 2)).unwrap();
            assert_eq!(ctx.str(value), Some(i.to_string().as_str()), "case {n}");
        }
    });
    // 奇数の添字（63・127・1023 を含む）は空き、偶数の添字は元の対象を指したまま。
    // 対象の一覧は一度だけ作る（Miri でも短く走るように）。
    let live: std::collections::BTreeSet<ObjId> = heap.object_ids().into_iter().collect();
    assert!(
        (0..1100_u64)
            .filter(|i| i % 2 == 1)
            .all(|i| !live.contains(&ObjId(i + 1)))
    );
    heap.epoch(|ctx| roots.truncate(ctx, 0));
    heap.collect(&roots);
    assert!(heap.object_ids().is_empty());
}

// Host と普通の対象を混ぜて解放し、別の順で確保し直す。古い Host の Slot は新しい Rust の値を読み書きせず、
// 破棄の回数は確保した Host の数と一致する（Host の値の表と対象の表の両方の再使用）。
#[test]
fn reused_host_and_object_tables_never_alias_old_slots() {
    let drops = Rc::new(Cell::new(0));
    let counted = |id| Counted {
        id,
        drops: Rc::clone(&drops),
    };
    let mut heap = Heap::new(HeapConfig::default());
    let old = heap.epoch(|ctx| {
        let mut old = Vec::new();
        for id in 0..4 {
            old.push({
                let host = ctx.alloc_host(counted(id));
                ctx.new_slot(host)
            });
            old.push({
                let text = ctx.alloc_str("plain", "test").unwrap();
                ctx.new_slot(text)
            });
        }
        old
    });
    heap.collect(&RootStack::new());
    assert_eq!(drops.get(), 4);
    let mut roots = RootStack::new();
    heap.epoch(|ctx| {
        for id in 10..16 {
            let plain = ctx.alloc_str("new plain", "test").unwrap();
            roots.push(ctx, plain);
            let host = ctx.alloc_host(counted(id));
            roots.push(ctx, host);
        }
    });
    for slot in &old {
        heap.epoch(|ctx| {
            let value = ctx.load(slot);
            assert!(matches!(value, Value::Unit));
            assert!(ctx.host::<Counted>(value).is_none());
        });
        stale_fault(&mut heap);
    }
    heap.epoch(|ctx| {
        let ids: Vec<u32> = (0..12)
            .filter(|i| i % 2 == 1)
            .map(|i| {
                ctx.host::<Counted>(roots.get(ctx, RootIdx(i)).unwrap())
                    .unwrap()
                    .id
            })
            .collect();
        assert_eq!(ids, (10..16).collect::<Vec<_>>());
        for slot in old {
            ctx.discard(slot);
        }
        roots.truncate(ctx, 0);
    });
    assert!(heap.take_fault().is_none());
    heap.collect(&roots);
    assert_eq!(drops.get(), 10);
    drop(heap);
    assert_eq!(drops.get(), 10);
}

// Host → Cell → Fields → Host の循環を作る。根がある間は全て残り、根を外すと全て一度だけ解放する。
#[test]
fn cycle_through_a_host_is_kept_while_rooted_and_freed_once() {
    #[derive(Debug)]
    struct Holder {
        cell: Slot,
        drops: Rc<Cell<u32>>,
    }
    impl Trace for Holder {
        fn trace(&self, t: &mut Tracer<'_>) {
            t.slot(&self.cell);
        }
    }
    impl HostData for Holder {}
    impl Drop for Holder {
        fn drop(&mut self) {
            self.drops.set(self.drops.get() + 1);
        }
    }

    let drops = Rc::new(Cell::new(0));
    let mut heap = Heap::new(HeapConfig::default());
    let mut roots = RootStack::new();
    heap.epoch(|ctx| {
        let cell = ctx.alloc_cell(Value::Unit);
        let host = {
            let holder = Holder {
                cell: ctx.new_slot(cell),
                drops: Rc::clone(&drops),
            };
            ctx.alloc_host(holder)
        };
        let fields = ctx.alloc_fields(FieldsKind::Ctor, 0, &[host]).unwrap();
        ctx.cell_set(cell, fields).unwrap();
        roots.push(ctx, host);
    });
    heap.collect(&roots);
    assert_eq!(heap.object_ids().len(), 3);
    assert_eq!(drops.get(), 0);
    heap.epoch(|ctx| roots.truncate(ctx, 0));
    heap.collect(&roots);
    assert!(heap.object_ids().is_empty());
    assert_eq!(drops.get(), 1);
    assert!(heap.take_fault().is_none());
    drop(heap);
    assert_eq!(drops.get(), 1);
}

// 関門: 試験だけの直接の解放で Host の対象を捨てると、その Rust の値もその場で一度だけ捨てる。
// 後の回収とヒープの破棄で二度目を捨てない（値を次の回収まで残す作りや、二度捨てる作りを捕まえる）。
#[test]
fn directly_freed_host_value_is_dropped_once_on_the_spot() {
    let drops = Rc::new(Cell::new(0));
    let mut heap = Heap::new(HeapConfig::default());
    let slot = heap.epoch(|ctx| {
        let host = ctx.alloc_host(Counted {
            id: 0,
            drops: Rc::clone(&drops),
        });
        ctx.new_slot(host)
    });
    heap.free_object(slot.raw().0.as_obj().unwrap()).unwrap();
    assert_eq!(drops.get(), 1);
    assert!(heap.take_fault().is_none());
    heap.collect(&RootStack::new());
    assert_eq!(drops.get(), 1);
    assert!(heap.take_fault().is_none());
    heap.epoch(|ctx| ctx.discard(slot));
    drop(heap);
    assert_eq!(drops.get(), 1);
}

// 関門: Host の対象が表にあるのに値が Host の値の表に無いと、到達できる場合は印付けが、
// 到達できない場合は掃除が、`CorruptHeader` を記録する。
#[test]
fn host_value_missing_from_its_table_is_corrupt_on_mark_and_on_sweep() {
    let drops = Rc::new(Cell::new(0));
    for reachable in [true, false] {
        let mut heap = Heap::new(HeapConfig::default());
        let mut roots = RootStack::new();
        let slot = heap.epoch(|ctx| {
            let value = ctx.alloc_host(Counted {
                id: 0,
                drops: Rc::clone(&drops),
            });
            if reachable {
                roots.push(ctx, value);
            }
            ctx.new_slot(value)
        });
        assert!(heap.remove_host_value(slot.raw().0.as_obj().unwrap()));
        heap.collect(&roots);
        let fault = heap.take_fault().expect("corrupt host table fault");
        assert_eq!(
            fault.kind,
            HeapFaultKind::CorruptHeader,
            "reachable {reachable}"
        );
        // `heap-verify` では、印付けの前の照合が表と対象の食い違いを先に見つけるので、説明の文が違う。
        #[cfg(not(feature = "heap-verify"))]
        assert!(
            fault.detail.contains("host"),
            "reachable {reachable}: {}",
            fault.detail
        );
        assert!(
            !fault.detail.contains("heap number space"),
            "{}",
            fault.detail
        );
        heap.epoch(|ctx| {
            roots.truncate(ctx, 0);
            ctx.discard(slot);
        });
    }
}

// 番号が尽きたときの種類は `CorruptHeader` のままにし（公開の列挙型に種類を足さない）、説明の文で原因を
// 見分ける。作るとき・確保・Slot の読み出しのどの不具合の説明も、番号が尽きたことを書く。
#[test]
fn exhausted_heap_faults_name_the_cause_in_their_description() {
    const CAUSE: &str = "heap number space is exhausted";
    let mut other = Heap::new(HeapConfig::default());
    let foreign = other.epoch(|ctx| {
        let text = ctx.alloc_str("other", "test").unwrap();
        ctx.new_slot(text)
    });
    let mut core = HeapCore::with_heap_no(HeapConfig::default(), None);
    let created = core.take_fault().unwrap();
    assert!(core.alloc_str(Epoch::new(), "refused").is_err());
    let allocation = core.take_fault().unwrap();
    assert!(matches!(
        core.slot_load(&foreign, Epoch::new()),
        Value::Unit
    ));
    let read = core.take_fault().unwrap();
    for fault in [created, allocation, read] {
        assert_eq!(fault.kind, HeapFaultKind::CorruptHeader);
        assert!(fault.detail.contains(CAUSE), "{}", fault.detail);
    }
    other.epoch(|ctx| ctx.discard(foreign));
}

// 回収で取り除いた文字列の対象を指す Slot（読むと古い参照になる）。
fn stale_string_slot(heap: &mut Heap) -> Slot {
    let slot = heap.epoch(|ctx| {
        let old = ctx.alloc_str("old", "test").unwrap();
        ctx.new_slot(old)
    });
    heap.collect(&RootStack::new());
    assert!(heap.object_ids().is_empty());
    slot
}

// 型違いでも左右の古い鍵を検出し、空の木でも挿入前に拒む。通常の Slot の読み出しでは
// 比較の前に古い参照を検出するため、回収前の値を直接比較へ渡す（設計書 02-09「Memory management」）。
#[test]
fn stale_key_fault_precedes_invalid_key_stop() {
    use crate::runtime::{Stop, map};
    let mut heap = Heap::new(HeapConfig::default());
    let old = stale_string_slot(&mut heap);
    let invalid = Stop::Internal("invalid ordered collection or key".into());
    heap.epoch(|ctx| {
        let text = ctx.alloc_str("old", "test").unwrap();
        let cell = ctx.alloc_cell(Value::Unit);
        let ctor = ctx.alloc_fields(FieldsKind::Ctor, 0, &[text]).unwrap();
        let stale = super::retime(old.raw().0, Epoch::new());
        assert!(ctx.take_fault_in_epoch().is_none());
        for other in [Value::Int(0), text, Value::Float(0.0), cell, ctor, stale] {
            for (a, b) in [(other, stale), (stale, other)] {
                let result = map::compare_keys(ctx, a, b);
                let fault = ctx.take_fault_in_epoch().unwrap();
                assert_eq!(fault.kind, HeapFaultKind::StaleReference);
                assert!(ctx.take_fault_in_epoch().is_none());
                assert_eq!(result, Err(invalid.clone()));
            }
        }
    });
    let before = heap.stats().allocations;
    heap.epoch(|ctx| {
        let stale = super::retime(old.raw().0, Epoch::new());
        let result = map::map_insert(ctx, Value::EmptyMap, stale, Value::Unit, "test");
        assert_eq!(result.unwrap_err(), invalid);
    });
    stale_fault(&mut heap);
    assert!(heap.take_fault().is_none());
    assert_eq!(heap.stats().allocations, before);
    heap.epoch(|ctx| ctx.discard(old));
}

// 親は生きたまま第 2 欄だけを古くする。複合鍵の欄を作業列に積む時点で
// 左右のどちらでも古い子を検出する（H4・H5）。
#[test]
fn stale_second_field_of_a_composite_key_is_rejected_on_either_side() {
    use crate::runtime::{Stop, map};
    let mut heap = Heap::new(HeapConfig::default());
    let (child, a, b) = heap.epoch(|ctx| {
        let old = ctx.alloc_str("text", "test").unwrap();
        let text = ctx.alloc_str("text", "test").unwrap();
        let a = ctx
            .alloc_fields(FieldsKind::Ctor, 0, &[Value::Int(1), old])
            .unwrap();
        let b = ctx
            .alloc_fields(FieldsKind::Ctor, 0, &[Value::Int(1), text])
            .unwrap();
        assert_eq!(map::compare_keys(ctx, a, b), Ok(std::cmp::Ordering::Equal));
        (ctx.new_slot(old), ctx.new_slot(a), ctx.new_slot(b))
    });
    heap.free_object(child.raw().0.as_obj().unwrap()).unwrap();
    heap.epoch(|ctx| {
        let (x, y) = (ctx.load(&a), ctx.load(&b));
        assert!(ctx.take_fault_in_epoch().is_none());
        for (left, right) in [(x, y), (y, x)] {
            assert_eq!(
                map::compare_keys(ctx, left, right),
                Err(Stop::Internal("invalid ordered collection or key".into()))
            );
            assert_eq!(
                ctx.take_fault_in_epoch().unwrap().kind,
                HeapFaultKind::StaleReference
            );
            assert!(ctx.take_fault_in_epoch().is_none());
        }
        ctx.discard(vec![child, a, b]);
    });
}

// 第 2 欄の 1 欄構成子は生かし、作業列から取り出して比べるときにだけ
// 古い孫を検出する。第 1 欄で順序が決まるときは孫を読まない（H4・H5）。
#[test]
fn stale_grandchild_in_a_pending_key_is_rejected_on_either_side() {
    use crate::runtime::{Stop, map};
    use std::cmp::Ordering;

    let mut heap = Heap::new(HeapConfig::default());
    let (child, a, b, different) = heap.epoch(|ctx| {
        let old = ctx.alloc_str("text", "test").unwrap();
        let text = ctx.alloc_str("text", "test").unwrap();
        let inner_old = ctx.alloc_fields(FieldsKind::Ctor, 0, &[old]).unwrap();
        let inner_live = ctx.alloc_fields(FieldsKind::Ctor, 0, &[text]).unwrap();
        let mut pair = |first, second| {
            ctx.alloc_fields(FieldsKind::Ctor, 0, &[Value::Int(first), second])
                .unwrap()
        };
        let a = pair(1, inner_old);
        let b = pair(1, inner_live);
        let different = pair(2, inner_live);
        assert_eq!(map::compare_keys(ctx, a, b), Ok(Ordering::Equal));
        (
            ctx.new_slot(old),
            ctx.new_slot(a),
            ctx.new_slot(b),
            ctx.new_slot(different),
        )
    });
    heap.free_object(child.raw().0.as_obj().unwrap()).unwrap();
    heap.epoch(|ctx| {
        let (x, y, z) = (ctx.load(&a), ctx.load(&b), ctx.load(&different));
        assert_eq!(map::compare_keys(ctx, x, z), Ok(Ordering::Less));
        assert_eq!(map::compare_keys(ctx, z, x), Ok(Ordering::Greater));
        assert!(ctx.take_fault_in_epoch().is_none());
        for (left, right) in [(x, y), (y, x)] {
            assert_eq!(
                map::compare_keys(ctx, left, right),
                Err(Stop::Internal("invalid ordered collection or key".into()))
            );
            assert_eq!(
                ctx.take_fault_in_epoch().unwrap().kind,
                HeapFaultKind::StaleReference
            );
            assert!(ctx.take_fault_in_epoch().is_none());
        }
        ctx.discard(vec![child, a, b, different]);
    });
}

// 同じ木同士でも、解放済みの鍵を読まずに等しいと判定してはならない。
#[test]
fn equality_detects_a_freed_map_or_set_key() {
    use crate::runtime::{Stop, equal::values_equal, map};
    let mut heap = Heap::new(HeapConfig::default());
    let (key, trees) = heap.epoch(|ctx| {
        let key = ctx.alloc_str("key", "test").unwrap();
        let map = map::map_insert(ctx, Value::EmptyMap, key, Value::Unit, "test").unwrap();
        let set = map::set_insert(ctx, Value::EmptySet, key, "test").unwrap();
        (ctx.new_slot(key), [ctx.new_slot(map), ctx.new_slot(set)])
    });
    heap.free_object(key.raw().0.as_obj().unwrap()).unwrap();
    heap.epoch(|ctx| {
        for tree in trees {
            let value = ctx.load(&tree);
            assert!(matches!(
                values_equal(ctx, value, value),
                Err(Stop::Internal(_))
            ));
            let fault = ctx.take_fault_in_epoch().unwrap();
            assert_eq!(fault.kind, HeapFaultKind::StaleReference);
            assert!(ctx.take_fault_in_epoch().is_none());
            ctx.discard(tree);
        }
        ctx.discard(key);
    });
}

// alloc_str_concat は一つ目の引数が文字列でなければ二つ目を読まない。二つ目が古い対象でも不具合を記録せず、
// 確保もしない（`unsafe` を使う内部の層と同じ読み出しの規則）。
#[test]
fn concat_does_not_read_the_second_argument_after_a_non_string() {
    let mut heap = Heap::new(HeapConfig::default());
    let old = stale_string_slot(&mut heap);
    let raw = old.raw().0;
    let before = heap.stats();
    heap.epoch(|ctx| {
        let stale = super::retime(raw, Epoch::new());
        assert!(matches!(
            ctx.alloc_str_concat(Value::Int(7), stale, "test"),
            Ok(None)
        ));
    });
    assert!(heap.take_fault().is_none());
    assert_eq!(heap.stats().allocations, before.allocations);
    heap.epoch(|ctx| ctx.discard(old));
}

// 一つ目が正しい文字列で二つ目が古い対象なら、二つ目の読み出しが古い参照を記録して `Ok(None)` を返し、確保しない。
#[test]
fn concat_with_a_stale_second_argument_records_the_fault_without_allocating() {
    let mut heap = Heap::new(HeapConfig::default());
    let old = stale_string_slot(&mut heap);
    let raw = old.raw().0;
    let mut roots = RootStack::new();
    heap.epoch(|ctx| {
        let first = ctx.alloc_str("first", "test").unwrap();
        roots.push(ctx, first);
    });
    let before = heap.stats();
    heap.epoch(|ctx| {
        let first = roots.get(ctx, RootIdx(0)).unwrap();
        let stale = super::retime(raw, Epoch::new());
        assert!(matches!(
            ctx.alloc_str_concat(first, stale, "test"),
            Ok(None)
        ));
    });
    stale_fault(&mut heap);
    assert_eq!(heap.stats().allocations, before.allocations);
    heap.epoch(|ctx| {
        ctx.discard(old);
        roots.truncate(ctx, 0);
    });
}

// 空の文字列どうし、同じ対象どうし、複数バイトの UTF-8 をつなぐ。どれも一度だけ確保し、課金は結果の長さで決まる。
#[test]
fn concat_joins_empty_same_and_multibyte_strings() {
    let mut heap = Heap::new(HeapConfig::default());
    let mut roots = RootStack::new();
    heap.epoch(|ctx| {
        for text in ["", "ab", "猫", "と犬"] {
            let value = ctx.alloc_str(text, "test").unwrap();
            roots.push(ctx, value);
        }
    });
    for (a, b, expected) in [(0, 0, ""), (1, 1, "abab"), (2, 3, "猫と犬"), (0, 2, "猫")] {
        let before = heap.stats();
        let joined = heap.epoch(|ctx| {
            let a = roots.get(ctx, RootIdx(a)).unwrap();
            let b = roots.get(ctx, RootIdx(b)).unwrap();
            let joined = ctx.alloc_str_concat(a, b, "test").unwrap().unwrap();
            assert_eq!(ctx.str(joined), Some(expected));
            ctx.new_slot(joined)
        });
        let after = heap.stats();
        let len = u32::try_from(expected.len()).unwrap();
        let charged = u64::try_from(charged_capacity(ObjKind::Str, len).unwrap()).unwrap();
        assert_eq!(after.allocations, before.allocations + 1);
        assert_eq!(after.allocated_bytes, before.allocated_bytes + charged);
        heap.epoch(|ctx| ctx.discard(joined));
    }
    assert!(heap.take_fault().is_none());
    heap.epoch(|ctx| roots.truncate(ctx, 0));
}

// 合計の長さが上限を超えれば、確保の前に `ValueTooLarge` で止め、確保の数を増やさない。
// 上限の半分を超える文字列を作るので、Miri では遅すぎて走らせない。
#[test]
#[cfg_attr(miri, ignore)]
fn concat_over_the_size_limit_stops_before_allocating() {
    use crate::runtime::{ResourceError, SizeUnit, Stop};
    use benitoite_core::base::limits::MAX_STRING_BYTES;
    let half = usize::try_from(MAX_STRING_BYTES / 2 + 1).unwrap();
    let mut heap = Heap::new(HeapConfig::default());
    let mut roots = RootStack::new();
    heap.epoch(|ctx| {
        let big = ctx.alloc_str(&"x".repeat(half), "test").unwrap();
        roots.push(ctx, big);
    });
    let before = heap.stats();
    heap.epoch(|ctx| {
        let big = roots.get(ctx, RootIdx(0)).unwrap();
        assert_eq!(
            ctx.alloc_str_concat(big, big, "String.concat").err(),
            Some(Stop::Resource(ResourceError::ValueTooLarge {
                function: "String.concat",
                size: u64::try_from(half * 2).unwrap(),
                unit: SizeUnit::Bytes,
                limit: MAX_STRING_BYTES,
            }))
        );
    });
    let after = heap.stats();
    assert_eq!(after.allocations, before.allocations);
    assert_eq!(after.allocated_bytes, before.allocated_bytes);
    assert!(heap.take_fault().is_none());
    heap.epoch(|ctx| roots.truncate(ctx, 0));
}

// 不具合の印は記録した不具合に合わせて立ち、どちらの取り出しでも下がる。二つ目の記録は最初の不具合を上書きしない。
#[test]
fn fault_flag_follows_the_recorded_fault() {
    let mut core = HeapCore::new(HeapConfig::default());
    assert!(core.take_fault_in_epoch().is_none());
    core.record_fault(HeapFaultKind::StaleReference, "a");
    core.record_fault(HeapFaultKind::ForeignHeap, "b");
    let first = core.take_fault_in_epoch().expect("first fault");
    assert_eq!(first.kind, HeapFaultKind::StaleReference);
    assert!(core.take_fault_in_epoch().is_none());
    core.record_fault(HeapFaultKind::ForeignHeap, "c");
    assert!(core.take_fault().is_some());
    assert!(core.take_fault_in_epoch().is_none());
    core.record_fault(HeapFaultKind::CorruptHeader, "d");
    assert_eq!(
        core.take_fault_in_epoch().expect("again").kind,
        HeapFaultKind::CorruptHeader
    );
    assert!(core.take_fault().is_none());
}

// 別のヒープの Slot を生きたヒープで読むと ForeignHeap、番号の尽きたヒープで読むと CorruptHeader
// （尽きたヒープの不具合を先に記録する）。
#[test]
fn foreign_slot_fault_kind_depends_on_exhaustion() {
    let mut other = Heap::new(HeapConfig::default());
    let foreign = other.epoch(|ctx| {
        let text = ctx.alloc_str("other", "test").unwrap();
        ctx.new_slot(text)
    });
    let live = HeapCore::new(HeapConfig::default());
    assert!(matches!(
        live.slot_load(&foreign, Epoch::new()),
        Value::Unit
    ));
    assert_eq!(
        live.take_fault_in_epoch().expect("foreign").kind,
        HeapFaultKind::ForeignHeap
    );
    assert!(live.take_fault_in_epoch().is_none());
    let mut gone = HeapCore::with_heap_no(HeapConfig::default(), None);
    assert!(gone.take_fault().is_some());
    assert!(gone.take_fault_in_epoch().is_none());
    assert!(matches!(
        gone.slot_load(&foreign, Epoch::new()),
        Value::Unit
    ));
    let read = gone.take_fault_in_epoch().expect("exhausted");
    assert_eq!(read.kind, HeapFaultKind::CorruptHeader);
    assert!(
        read.detail.contains("heap number space is exhausted"),
        "{}",
        read.detail
    );
    other.epoch(|ctx| ctx.discard(foreign));
}

// 番号の尽きたヒープを作った直後の不具合は、区間の中の取り出しでも取れ、取った後は残らない。
#[test]
fn exhausted_heap_fault_is_taken_in_an_epoch_right_after_creation() {
    let mut gone = HeapCore::with_heap_no(HeapConfig::default(), None);
    let created = gone.take_fault_in_epoch().expect("created");
    assert_eq!(created.kind, HeapFaultKind::CorruptHeader);
    assert!(
        created.detail.contains("heap number space is exhausted"),
        "{}",
        created.detail
    );
    assert!(gone.take_fault_in_epoch().is_none());
    assert!(gone.take_fault().is_none());
}

// 即値を持つ Slot はヒープの番号を持たないので、番号の尽きたヒープで読んでも値が返り、不具合は立たない。
#[test]
fn exhausted_heap_reads_an_immediate_slot_without_a_fault() {
    let mut other = Heap::new(HeapConfig::default());
    let immediate = other.epoch(|ctx| ctx.new_slot(Value::Int(7)));
    assert!(immediate.raw().1.is_none());
    let mut gone = HeapCore::with_heap_no(HeapConfig::default(), None);
    assert!(gone.take_fault().is_some());
    assert!(matches!(
        gone.slot_load(&immediate, Epoch::new()),
        Value::Int(7)
    ));
    assert!(gone.take_fault_in_epoch().is_none());
    assert!(gone.check_slot_heap(&immediate));
    assert!(gone.take_fault().is_none());
    other.epoch(|ctx| ctx.discard(immediate));
}

// 古い参照を元にした文字列の部分の確保は、添字が再使用されていても世代の照合で断り、確保せずに止める。
#[test]
fn string_slices_reject_a_stale_source_at_a_reused_index() {
    let mut heap = Heap::new(HeapConfig::default());
    let old = heap.epoch(|ctx| {
        let value = ctx.alloc_str("old", "test").unwrap();
        ctx.new_slot(value)
    });
    heap.collect(&RootStack::new());
    let mut roots = RootStack::new();
    heap.epoch(|ctx| {
        let new = ctx.alloc_str("new", "test").unwrap();
        roots.push(ctx, new);
    });
    let raw = old.raw().0;
    let allocations = heap.stats().allocations;
    heap.epoch(|ctx| {
        let new = roots.get(ctx, RootIdx(0)).unwrap();
        let (old_addr, new_addr) = (addr_of(&old), new.as_obj().unwrap().addr());
        assert_eq!(old_addr.index, new_addr.index);
        assert_ne!(old_addr.generation, new_addr.generation);
        let stale = super::retime(raw, Epoch::new());
        assert!(matches!(
            ctx.alloc_str_slice(stale, 0..1, "test"),
            Err(crate::runtime::Stop::Internal(_))
        ));
    });
    stale_fault(&mut heap);
    assert_eq!(heap.stats().allocations, allocations);
    heap.epoch(|ctx| {
        let new = roots.get(ctx, RootIdx(0)).unwrap();
        let part = ctx.alloc_str_slice(new, 1..3, "test").unwrap().unwrap();
        assert_eq!(ctx.str(part), Some("ew"));
    });
    assert!(heap.take_fault().is_none());
    heap.epoch(|ctx| {
        ctx.discard(old);
        roots.truncate(ctx, 0);
    });
    assert!(heap.take_fault().is_none());
}
