//! `unsafe` を書かない内部の層の試験（機能 `heap-safe`）。
//! 作成時の関門: 今のヒープの既定の構成は、根に入れなかった `Slot` を回収の後に読むと解放した対象を読む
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

use super::super::trace::Tracer;
use super::super::{
    FieldsKind, Heap, HeapConfig, HeapFaultKind, HostData, RootStack, Slot, Trace, Value,
};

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
    let mut saved = heap.epoch(|ctx| ctx.new_slot(ctx.alloc_str("omitted", "test").unwrap()));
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
    let old = heap.epoch(|ctx| ctx.new_slot(ctx.alloc_str("old", "test").unwrap()));
    heap.collect(&RootStack::new());
    let mut roots = RootStack::new();
    heap.epoch(|ctx| {
        roots.push(ctx, ctx.alloc_str("new", "test").unwrap());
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
        let host = ctx.alloc_host(Hidden(vec![ctx.new_slot(child)]));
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
    let stale = heap.epoch(|ctx| ctx.new_slot(ctx.alloc_str("gone", "test").unwrap()));
    heap.collect(&RootStack::new());
    let keep = heap.epoch(|ctx| {
        let live = ctx.alloc_str("live", "test").unwrap();
        let garbage = ctx.alloc_str("garbage", "test").unwrap();
        ctx.discard(ctx.new_slot(garbage));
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
    use std::cell::Cell;
    use std::rc::Rc;
    #[derive(Debug)]
    struct Counted(Rc<Cell<u32>>);
    impl Trace for Counted {
        fn trace(&self, _t: &mut Tracer<'_>) {}
    }
    impl HostData for Counted {}
    impl Drop for Counted {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    let drops = Rc::new(Cell::new(0));
    let mut heap = Heap::new(HeapConfig::default());
    let mut roots = RootStack::new();
    heap.epoch(|ctx| {
        for _ in 0..3 {
            roots.push(ctx, ctx.alloc_host(Counted(Rc::clone(&drops))));
        }
        ctx.alloc_host(Counted(Rc::clone(&drops)));
    });
    heap.collect(&roots);
    assert_eq!(drops.get(), 1);
    heap.epoch(|ctx| roots.truncate(ctx, 1));
    heap.collect(&roots);
    assert_eq!(drops.get(), 3);
    drop(heap);
    assert_eq!(drops.get(), 4);
}
