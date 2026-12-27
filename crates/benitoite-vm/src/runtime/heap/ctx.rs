//! 実行ごとのヒープ（Heap）と、回収しない区間の文脈（ValueCtx・NoGcCtx・SlotOps）（設計書 02-09「Memory management」）。

use std::ops::{Deref, DerefMut};

use super::core::HeapCore;
#[cfg(feature = "heap-safe")]
use super::core::HostStore;
use super::value::Epoch;

/// 実行ごとのヒープ。
pub struct Heap {
    core: Box<HeapCore>,
    /// Host の対象の Rust の値（機能 `heap-safe`）。区間の中では `NoGcCtx` が可変で借りる（H7・H8）。
    #[cfg(feature = "heap-safe")]
    hosts: HostStore,
}

/// 作った後に変わらない対象を確保し読む文脈。
pub struct ValueCtx<'e> {
    #[cfg(not(feature = "heap-safe"))]
    core: &'e HeapCore,
    /// 機能 `heap-safe` では表を可変で借り、確保の関数（`&mut self`）だけが表に書く。
    #[cfg(feature = "heap-safe")]
    core: &'e mut HeapCore,
    epoch: Epoch<'e>,
}

/// 回収しない区間の文脈。`Heap::epoch` だけが作る。`Clone` を持たない。
pub struct NoGcCtx<'e> {
    values: ValueCtx<'e>,
    /// `host` は共有で、`host_mut` は可変で再借用する（機能 `heap-safe`。H7）。
    #[cfg(feature = "heap-safe")]
    hosts: &'e mut HostStore,
}

impl<'e> Deref for NoGcCtx<'e> {
    type Target = ValueCtx<'e>;

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn deref(&self) -> &ValueCtx<'e> {
        &self.values
    }
}

impl<'e> DerefMut for NoGcCtx<'e> {
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn deref_mut(&mut self) -> &mut ValueCtx<'e> {
        &mut self.values
    }
}

/// 区間の中で、確保の関数と並べて読める文字列の中身（`ValueCtx::str_arg`）。`str` へ参照を外す。
/// 機能 `heap-safe` を外した構成は対象の中身を区間の終わりまで借り（H1）、`heap-safe` の構成（既定）は中身を写して持つ。
///
/// 区間の外へ持ち出す（H3）:
///
/// ```rust,compile_fail
/// use benitoite_vm::runtime::heap::{Heap, HeapConfig};
/// let mut heap = Heap::new(HeapConfig::default());
/// let escaped = heap.epoch(|ctx| {
///     let value = ctx.alloc_str("abc", "test").unwrap();
///     ctx.str_arg(value).unwrap() // 戻り値の型が 'e を含む
/// });
/// println!("{}", escaped.len());
/// ```
///
/// ```rust
/// use benitoite_vm::runtime::heap::{Heap, HeapConfig};
/// let mut heap = Heap::new(HeapConfig::default());
/// let len = heap.epoch(|ctx| {
///     let value = ctx.alloc_str("abc", "test").unwrap();
///     ctx.str_arg(value).map(|text| text.len())
/// });
/// assert_eq!(len, Some(3));
/// ```
///
/// `str` の借用を持ったまま確保する（確保の関数は文脈を可変で借りる）:
///
/// ```rust,compile_fail
/// use benitoite_vm::runtime::heap::{Heap, HeapConfig};
/// let mut heap = Heap::new(HeapConfig::default());
/// heap.epoch(|ctx| {
///     let value = ctx.alloc_str("abc", "test").unwrap();
///     let text = ctx.str(value).unwrap();
///     let _other = ctx.alloc_str("other", "test").unwrap(); // text が ctx を共有で借りている
///     assert_eq!(text, "abc");
/// });
/// ```
///
/// `str_arg` で持てば、確保の後にも読める:
///
/// ```rust
/// use benitoite_vm::runtime::heap::{Heap, HeapConfig};
/// let mut heap = Heap::new(HeapConfig::default());
/// heap.epoch(|ctx| {
///     let value = ctx.alloc_str("abc", "test").unwrap();
///     let text = ctx.str_arg(value).unwrap();
///     let other = ctx.alloc_str("other", "test").unwrap();
///     assert_eq!(&*text, "abc");
///     assert_eq!(ctx.str(other), Some("other"));
/// });
/// ```
pub struct StrArg<'e> {
    #[cfg(not(feature = "heap-safe"))]
    text: &'e str,
    #[cfg(feature = "heap-safe")]
    text: Box<str>,
    #[cfg(feature = "heap-safe")]
    _epoch: Epoch<'e>,
}

impl Deref for StrArg<'_> {
    type Target = str;

    #[cfg(not(feature = "heap-safe"))]
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn deref(&self) -> &str {
        self.text
    }

    #[cfg(feature = "heap-safe")]
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn deref(&self) -> &str {
        &self.text
    }
}

/// 区間の中で、確保の関数と並べて読めるバイト列の中身（`ValueCtx::bytes_arg`）。`StrArg` と同じく持つ。
///
/// 区間の外へ持ち出す（H3）:
///
/// ```rust,compile_fail
/// use benitoite_vm::runtime::heap::{Heap, HeapConfig};
/// let mut heap = Heap::new(HeapConfig::default());
/// let escaped = heap.epoch(|ctx| {
///     let value = ctx.alloc_bytes(b"abc", "test").unwrap();
///     ctx.bytes_arg(value).unwrap() // 戻り値の型が 'e を含む
/// });
/// println!("{}", escaped.len());
/// ```
///
/// ```rust
/// use benitoite_vm::runtime::heap::{Heap, HeapConfig};
/// let mut heap = Heap::new(HeapConfig::default());
/// let len = heap.epoch(|ctx| {
///     let value = ctx.alloc_bytes(b"abc", "test").unwrap();
///     ctx.bytes_arg(value).map(|bytes| bytes.len())
/// });
/// assert_eq!(len, Some(3));
/// ```
///
/// `bytes` の借用を持ったまま確保する:
///
/// ```rust,compile_fail
/// use benitoite_vm::runtime::heap::{Heap, HeapConfig};
/// let mut heap = Heap::new(HeapConfig::default());
/// heap.epoch(|ctx| {
///     let value = ctx.alloc_bytes(b"abc", "test").unwrap();
///     let bytes = ctx.bytes(value).unwrap();
///     let _other = ctx.alloc_bytes(b"other", "test").unwrap(); // bytes が ctx を共有で借りている
///     assert_eq!(bytes, b"abc");
/// });
/// ```
///
/// `bytes_arg` で持てば、確保の後にも読める:
///
/// ```rust
/// use benitoite_vm::runtime::heap::{Heap, HeapConfig};
/// let mut heap = Heap::new(HeapConfig::default());
/// heap.epoch(|ctx| {
///     let value = ctx.alloc_bytes(b"abc", "test").unwrap();
///     let bytes = ctx.bytes_arg(value).unwrap();
///     let other = ctx.alloc_bytes(b"other", "test").unwrap();
///     assert_eq!(&*bytes, b"abc");
///     assert_eq!(ctx.bytes(other), Some(b"other".as_slice()));
/// });
/// ```
pub struct BytesArg<'e> {
    #[cfg(not(feature = "heap-safe"))]
    bytes: &'e [u8],
    #[cfg(feature = "heap-safe")]
    bytes: Box<[u8]>,
    #[cfg(feature = "heap-safe")]
    _epoch: Epoch<'e>,
}

impl Deref for BytesArg<'_> {
    type Target = [u8];

    #[cfg(not(feature = "heap-safe"))]
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn deref(&self) -> &[u8] {
        self.bytes
    }

    #[cfg(feature = "heap-safe")]
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn deref(&self) -> &[u8] {
        &self.bytes
    }
}

/// `NoGcCtx::host_mut` の閉包の中で `Slot` を読み書きする文脈。
pub struct SlotOps<'a, 'e> {
    core: &'a HeapCore,
    epoch: Epoch<'e>,
}

use super::slot::Slot;
use super::stats::{HeapConfig, HeapFault, HeapSignals, HeapStats};
use super::trace::{Discard, Trace};
use super::value::{ObjId, Value};

#[cfg(test)]
#[path = "verification_tests.rs"]
mod verification_tests;

impl Heap {
    pub fn new(config: HeapConfig) -> Heap {
        Heap {
            core: Box::new(HeapCore::new(config)),
            #[cfg(feature = "heap-safe")]
            hosts: HostStore::new(),
        }
    }
    pub fn config(&self) -> HeapConfig {
        self.core.config()
    }
    /// 回収しない区間を開き、`f` を実行する。
    ///
    /// 区間の外へ値を持ち出す（H3）:
    ///
    /// ```rust,compile_fail
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig};
    /// let mut heap = Heap::new(HeapConfig::default());
    /// let _escaped = heap.epoch(|ctx| ctx.alloc_str("x", "test")); // 戻り値の型が 'e を含む
    /// ```
    ///
    /// ```rust,no_run
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig};
    /// let mut heap = Heap::new(HeapConfig::default());
    /// let _len = heap.epoch(|ctx| ctx.alloc_str("x", "test").map(|v| ctx.str(v).map(str::len)).ok());
    /// ```
    ///
    /// 閉包の外の変数に値を残す（H3）:
    ///
    /// ```rust,compile_fail
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig, Value};
    /// let mut heap = Heap::new(HeapConfig::default());
    /// let mut kept: Option<Value<'_>> = None;
    /// heap.epoch(|ctx| {
    ///     kept = ctx.alloc_str("x", "test").ok(); // 外の寿命と 'e は一致しない
    /// });
    /// ```
    ///
    /// ```rust,no_run
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig, Slot};
    /// let mut heap = Heap::new(HeapConfig::default());
    /// let mut kept = Slot::default();
    /// heap.epoch(|ctx| {
    ///     if let Ok(v) = ctx.alloc_str("x", "test") {
    ///         ctx.store(&mut kept, v);
    ///     }
    /// });
    /// ```
    ///
    /// 別のヒープの区間に値を渡す（H9）:
    ///
    /// ```rust,compile_fail
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig, Slot};
    /// let mut a = Heap::new(HeapConfig::default());
    /// let mut b = Heap::new(HeapConfig::default());
    /// let mut slot = Slot::default();
    /// a.epoch(|ca| {
    ///     if let Ok(v) = ca.alloc_str("x", "test") {
    ///         b.epoch(|cb| cb.store(&mut slot, v)); // 'a の値を 'b の区間で書く
    ///     }
    /// });
    /// ```
    ///
    /// ```rust,no_run
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig, Slot};
    /// let mut a = Heap::new(HeapConfig::default());
    /// let mut b = Heap::new(HeapConfig::default());
    /// let mut slot = Slot::default();
    /// a.epoch(|ca| {
    ///     if let Ok(_v) = ca.alloc_str("x", "test") {
    ///         b.epoch(|cb| {
    ///             if let Ok(w) = cb.alloc_str("y", "test") {
    ///                 cb.store(&mut slot, w);
    ///             }
    ///         });
    ///     }
    /// });
    /// ```
    ///
    /// 区間の中で回収する（H2）:
    ///
    /// ```rust,compile_fail
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig, RootStack};
    /// let mut heap = Heap::new(HeapConfig::default());
    /// let roots = RootStack::new();
    /// heap.epoch(|_ctx| {
    ///     heap.collect(&roots); // 区間は heap を &mut で借りている
    /// });
    /// ```
    ///
    /// ```rust,no_run
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig, RootStack};
    /// let mut heap = Heap::new(HeapConfig::default());
    /// let roots = RootStack::new();
    /// heap.epoch(|_ctx| {
    ///     let _ = roots.len();
    /// });
    /// ```
    ///
    /// `Host` の対象の共有の参照を持ったまま書き換える（H7）:
    ///
    /// ```rust,compile_fail
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig, HostData, Trace, Tracer};
    /// #[derive(Debug)]
    /// struct Data(u32);
    /// impl Trace for Data {
    ///     fn trace(&self, _t: &mut Tracer<'_>) {}
    /// }
    /// impl HostData for Data {}
    /// let mut heap = Heap::new(HeapConfig::default());
    /// heap.epoch(|ctx| {
    ///     let v = ctx.alloc_host(Data(1));
    ///     let shared = ctx.host::<Data>(v);
    ///     ctx.host_mut::<Data, _>(v, |d, _| d.0 = 2); // `host` の参照を持ったまま `&mut` で借りる
    ///     let _ = shared.map(|d| d.0);
    /// });
    /// ```
    ///
    /// ```rust,no_run
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig, HostData, Trace, Tracer};
    /// #[derive(Debug)]
    /// struct Data(u32);
    /// impl Trace for Data {
    ///     fn trace(&self, _t: &mut Tracer<'_>) {}
    /// }
    /// impl HostData for Data {}
    /// let mut heap = Heap::new(HeapConfig::default());
    /// heap.epoch(|ctx| {
    ///     let v = ctx.alloc_host(Data(1));
    ///     let shared = ctx.host::<Data>(v);
    ///     let _ = ctx.host::<Data>(v);
    ///     let _ = shared.map(|d| d.0);
    /// });
    /// ```
    ///
    /// 値を作業用のスレッドへ渡す（H8。`Send`）:
    ///
    /// ```rust,compile_fail
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig};
    /// fn require_send<T: Send>(_: T) {}
    /// let mut heap = Heap::new(HeapConfig::default());
    /// heap.epoch(|ctx| {
    ///     if let Ok(v) = ctx.alloc_str("x", "test") {
    ///         require_send(v); // Value は Send でない
    ///     }
    /// });
    /// ```
    ///
    /// ```rust,no_run
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig};
    /// fn require_send<T: Send>(_: T) {}
    /// let mut heap = Heap::new(HeapConfig::default());
    /// heap.epoch(|ctx| {
    ///     if let Ok(v) = ctx.alloc_str("x", "test") {
    ///         require_send(ctx.str(v).map(str::len));
    ///     }
    /// });
    /// ```
    ///
    /// 値を作業用のスレッドと共有する（H8。`Sync`）:
    ///
    /// ```rust,compile_fail
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig};
    /// fn require_sync<T: Sync>(_: &T) {}
    /// let mut heap = Heap::new(HeapConfig::default());
    /// heap.epoch(|ctx| {
    ///     if let Ok(v) = ctx.alloc_str("x", "test") {
    ///         require_sync(&v); // Value は Sync でない
    ///     }
    /// });
    /// ```
    ///
    /// ```rust,no_run
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig};
    /// fn require_sync<T: Sync>(_: &T) {}
    /// let mut heap = Heap::new(HeapConfig::default());
    /// heap.epoch(|ctx| {
    ///     if let Ok(v) = ctx.alloc_str("x", "test") {
    ///         require_sync(&ctx.str(v).map(str::len));
    ///     }
    /// });
    /// ```
    ///
    /// `Slot` を作業用のスレッドへ渡す（H8。`Send`）:
    ///
    /// ```rust,compile_fail
    /// use benitoite_vm::runtime::heap::Slot;
    /// fn require_send<T: Send>(_: T) {}
    /// let slot = Slot::default();
    /// require_send(slot); // Slot は Send でない
    /// ```
    ///
    /// ```rust,no_run
    /// use benitoite_vm::runtime::heap::Slot;
    /// fn require_send<T: Send>(_: T) {}
    /// let slot = Slot::default();
    /// require_send(slot.is_immediate());
    /// ```
    ///
    /// `Slot` を作業用のスレッドと共有する（H8。`Sync`）:
    ///
    /// ```rust,compile_fail
    /// use benitoite_vm::runtime::heap::Slot;
    /// fn require_sync<T: Sync>(_: &T) {}
    /// let slot = Slot::default();
    /// require_sync(&slot); // Slot は Sync でない
    /// ```
    ///
    /// ```rust,no_run
    /// use benitoite_vm::runtime::heap::Slot;
    /// fn require_sync<T: Sync>(_: &T) {}
    /// let slot = Slot::default();
    /// require_sync(&slot.is_immediate());
    /// ```
    ///
    /// `SlotOps` の借用を `host_mut` の外へ持ち出す（H2・H7）:
    /// 値の寿命の例では扱わない、操作用の文脈の寿命を確かめる（設計書 02-09「Memory management」）。
    ///
    /// ```rust,compile_fail
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig, HostData, Trace, Tracer};
    /// #[derive(Debug)]
    /// struct Data;
    /// impl Trace for Data { fn trace(&self, _: &mut Tracer<'_>) {} }
    /// impl HostData for Data {}
    /// let mut heap = Heap::new(HeapConfig::default());
    /// heap.epoch(|ctx| {
    ///     let host = ctx.alloc_host(Data);
    ///     let _escaped = ctx.host_mut::<Data, _>(host, |_, ops| ops); // 借用は閉包の外へ出せない
    /// });
    /// ```
    ///
    /// ```rust,no_run
    /// use benitoite_vm::runtime::heap::{Heap, HeapConfig, HostData, Trace, Tracer};
    /// #[derive(Debug)]
    /// struct Data;
    /// impl Trace for Data { fn trace(&self, _: &mut Tracer<'_>) {} }
    /// impl HostData for Data {}
    /// let mut heap = Heap::new(HeapConfig::default());
    /// heap.epoch(|ctx| {
    ///     let host = ctx.alloc_host(Data);
    ///     let _escaped = ctx.host_mut::<Data, _>(host, |_, ops| ops.new_slot(benitoite_vm::runtime::heap::Value::Unit));
    /// });
    /// ```
    ///
    /// `Discarder` の借用を `discard` の外に残す（H2・H11）:
    /// 手放す操作の文脈を保存して後で使う書き方を拒む。
    ///
    /// ```rust,compile_fail
    /// use benitoite_vm::runtime::heap::{Discard, Discarder, Heap, HeapConfig};
    /// struct Save<'a, 'd>(&'a mut Option<&'a mut Discarder<'d>>);
    /// impl Discard for Save<'_, '_> {
    ///     fn discard(self, d: &mut Discarder<'_>) {
    ///         *self.0 = Some(d); // 借用は discard の外へ出せない
    ///     }
    /// }
    /// let mut heap = Heap::new(HeapConfig::default());
    /// let mut kept = None;
    /// heap.epoch(|ctx| ctx.discard(Save(&mut kept)));
    /// ```
    ///
    /// ```rust,no_run
    /// use benitoite_vm::runtime::heap::{Discard, Discarder, Heap, HeapConfig};
    /// struct Save<'a, 'd>(&'a mut Option<&'a mut Discarder<'d>>);
    /// impl Discard for Save<'_, '_> {
    ///     fn discard(self, d: &mut Discarder<'_>) {
    ///         *self.0 = None; // 文脈を保存しなければよい
    ///     }
    /// }
    /// let mut heap = Heap::new(HeapConfig::default());
    /// let mut kept = None;
    /// heap.epoch(|ctx| ctx.discard(Save(&mut kept)));
    /// ```
    pub fn epoch<R>(&mut self, f: impl for<'e> FnOnce(&mut NoGcCtx<'e>) -> R) -> R {
        let mut ctx = NoGcCtx {
            values: ValueCtx {
                #[cfg(not(feature = "heap-safe"))]
                core: &self.core,
                #[cfg(feature = "heap-safe")]
                core: &mut self.core,
                epoch: Epoch::new(),
            },
            #[cfg(feature = "heap-safe")]
            hosts: &mut self.hosts,
        };
        f(&mut ctx)
    }
    /// 回収の要求が立っているか（`HeapConfig::stress` の構成では常に真）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn collect_requested(&self) -> bool {
        self.core.collect_requested()
    }
    /// 割当ての標本を始める（測る実行だけ。VM の実行を始める前に呼ぶ）。平均 `interval` バイトの間隔で、
    /// 固定の種 `seed` の生成器から標本の位置を引く（設計書 02-09「Profiler measurements」）。
    pub fn sample_allocations(&self, interval: u64, seed: u32) {
        self.core.sample_allocations(interval, seed);
    }
    /// 試験だけが使う: 次の割当ての標本の閾値（測らなければ `None`）。
    #[cfg(test)]
    pub(crate) fn sample_threshold(&self) -> Option<u64> {
        self.core.sample_threshold()
    }
    /// 安全点で回収する。`roots` は、この先使う `Slot` をすべて辿る（不変条件 H4）。
    /// `roots` が辿らなかった `Slot` を、この呼び出しの後に読んではならない。読むと解放した対象を読むことがある
    /// （モジュールの先頭の「安全の範囲」）。`gc-mark-sweep` だけの構成では、この誤りを見つけない。
    pub fn collect(&mut self, roots: &dyn Trace) {
        #[cfg(not(feature = "heap-safe"))]
        self.core.collect(roots);
        #[cfg(feature = "heap-safe")]
        self.core.collect(&mut self.hosts, roots);
    }
    pub fn stats(&self) -> HeapStats {
        self.core.stats()
    }
    /// ヒープの検証器（設計書 07-03「Verifying the heap and runtime (first release)」）。`heap-verify` を無効にした構成では何もせず `Ok` を返す。
    /// すべての対象の頭と、対象と根の `Slot` が指す先を確かめる。
    pub fn verify(&self, roots: &dyn Trace) -> Result<(), HeapFault> {
        #[cfg(not(feature = "heap-safe"))]
        {
            self.core.verify(roots)
        }
        #[cfg(feature = "heap-safe")]
        {
            self.core.verify(&self.hosts, roots)
        }
    }
    /// 区間の中の読み出しや回収の中で記録した不具合を取り出す。VM は安全点ごとに呼ぶ。
    pub fn take_fault(&mut self) -> Option<HeapFault> {
        self.core.take_fault()
    }
    /// 試験だけが使う直接の解放。安全点からだけ呼ぶ。機能 `heap-safe` では、内部の層の表と Host の値の表を
    /// 同時に渡し、Host の値もその場で捨てる。
    #[cfg(all(test, any(feature = "heap-verify", feature = "heap-safe")))]
    pub(super) fn free_object(&mut self, object: super::value::ObjRef<'_>) -> Result<(), Stop> {
        #[cfg(not(feature = "heap-safe"))]
        {
            self.core.free_object(object.ptr())
        }
        #[cfg(feature = "heap-safe")]
        {
            self.core.free_object(&mut self.hosts, object.addr())
        }
    }
    /// 試験だけが使う。Host の対象の値だけを Host の値の表から取り除く（機能 `heap-safe`）。
    #[cfg(all(test, feature = "heap-safe"))]
    pub(super) fn remove_host_value(&mut self, object: super::value::ObjRef<'_>) -> bool {
        self.core.remove_host_value(&mut self.hosts, object.addr())
    }
    /// 生きている対象（回収していない対象）の識別をすべて返す。到達可能性を比べるテストで使う。
    pub fn object_ids(&self) -> Vec<ObjId> {
        self.core.object_ids()
    }
}

impl<'e> NoGcCtx<'e> {
    /// `Slot` の値を読む。区間の終わりまで使える写しを返す（数は変えない）。
    /// すべての構成でヒープの番号を比べる。確保の世代は、`heap-safe` の構成（既定）では
    /// `heap-verify` の有無によらず確かめ、機能 `heap-safe` を外した構成では `heap-verify` の構成だけで確かめる。
    /// 食い違えば不具合を記録して `Value::Unit` を返す。
    /// `s` は、最後の回収で根から辿れた `Slot` か、その回収の後に書いた `Slot` でなければならない（H4）。
    /// そうでない `Slot` を読むと、`heap-safe` の構成（既定）と、`heap-safe` を外した `heap-verify` の構成では
    /// 不具合（`HeapFaultKind::StaleReference`）を記録して `Value::Unit` を返し、`heap-safe` を外した
    /// `gc-mark-sweep` だけの構成では解放した対象を読む（モジュールの先頭の「安全の範囲」）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn load(&self, s: &Slot) -> Value<'e> {
        self.values.core.slot_load(s, self.values.epoch)
    }

    /// `load` と同じ照合で、値と欄の種類・タグを一緒に読む（CALL・SWITCH）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(crate) fn load_fields_header(&self, s: &Slot) -> (Value<'e>, Option<(FieldsKind, u32)>) {
        #[cfg(feature = "heap-safe")]
        {
            self.values.core.slot_fields_header(s, self.values.epoch)
        }
        #[cfg(not(feature = "heap-safe"))]
        {
            let value = self.load(s);
            (value, self.fields_header(value))
        }
    }

    /// 種類が違えば外側の `None`、種類が合っても欄を読めなければ内側の `None`。
    /// FIELD・GETCAP が種類の誤りを先に返し、その場合は子を読まないようにする。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(crate) fn load_field(
        &self,
        s: &Slot,
        kind: FieldsKind,
        i: u32,
    ) -> Option<Option<Value<'e>>> {
        #[cfg(feature = "heap-safe")]
        {
            self.values.core.slot_field(s, self.values.epoch, kind, i)
        }
        #[cfg(not(feature = "heap-safe"))]
        {
            let value = self.load(s);
            if self.fields_header(value)?.0 != kind {
                return None;
            }
            Some(self.field(value, i))
        }
    }

    /// `v` を持つ新しい `Slot` を作る（`v` の参照の開始を方式に知らせる）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn new_slot(&mut self, v: Value<'e>) -> Slot {
        self.values.core.slot_new_slot(v)
    }
    /// `dst` に `v` を書く。前の値の参照の終了と、`v` の参照の開始を方式に知らせる。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn store(&self, dst: &mut Slot, v: Value<'e>) {
        self.values.core.slot_store(dst, v)
    }
    /// `dst` を空（`Unit`）にする。使わなくなったレジスタを根から除くときに使う（02-08「Causes and handling of frame unwinding」）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn clear(&self, dst: &mut Slot) {
        self.values.core.slot_clear(dst)
    }
    /// `src` の値を `dst` に移し、`src` を空にする。移した値の数は変えない（最後の使用での移動）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn move_slot(&self, dst: &mut Slot, src: &mut Slot) {
        self.values.core.slot_move_slot(dst, src)
    }
    /// `src` の値を読み、`src` を空にする。最後の使用の読み出しに使う。
    /// `src` は、最後の回収で根から辿れた `Slot` か、その後に書いた `Slot` でなければならない（H4）。
    /// そうでない `Slot` を読むと、`heap-safe` の構成（既定）と、`heap-safe` を外した `heap-verify` の構成では
    /// 不具合（`HeapFaultKind::StaleReference`）を記録して `Value::Unit` を返し、`heap-safe` を外した
    /// `gc-mark-sweep` だけの構成では解放した対象を読む（モジュールの先頭の「安全の範囲」）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn take(&self, src: &mut Slot) -> Value<'e> {
        self.values.core.slot_take(src, self.values.epoch)
    }
    /// `x` が所有する `Slot` をすべて手放す（`Discard`。不変条件 H11）。枠や継続の区画を捨てるときに使う。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn discard<T: Discard>(&self, x: T) {
        #[cfg(not(feature = "heap-safe"))]
        let core = self.values.core;
        #[cfg(feature = "heap-safe")]
        let core = &*self.values.core;
        let mut d = super::trace::Discarder::new(core);
        x.discard(&mut d);
    }
    /// 回収の要求が、前にこの関数を呼んだ後に新しく立ったかを返す（一度だけ真を返す）。
    /// VM は真を受けたら予算を 0 にして遅い経路に入る（設計書 02-08「Task switching」）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn take_collect_signal(&self) -> bool {
        self.values.core.take_collect_signal()
    }
    /// 前にこの関数か `take_collect_signal` を呼んだ後に立った知らせ（回収の要求と割当ての標本）を全て受け取る。
    /// 確保する命令の知らせの口が、知らせが無いときに一つの比べで済むように、二つを一度に読む
    /// （設計書 02-09「Profiler measurements」）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn take_signals(&self) -> HeapSignals {
        HeapSignals(self.values.core.take_signals())
    }
    /// 割当ての標本の、まだ受け取っていない重み（越えた標本の位置の数）を受け取り、0 に戻す。
    pub fn take_sample_weight(&self) -> u64 {
        self.values.core.take_sample_weight()
    }
    /// 回収の要求が立っているか。続けて戻る処理と後始末の回収の位置が調べる（設計書 02-08「Task switching」）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn collect_requested(&self) -> bool {
        self.values.core.collect_requested()
    }
}

use super::build::{CheckedLen, StrBuf};
use super::value::{FieldsKind, ObjKind, OpaqueData};
use crate::runtime::Stop;

#[cfg(feature = "heap-safe")]
impl ValueCtx<'_> {
    /// 区間の中でヒープが記録し、まだ取り出していない不具合を取り出す（機能 `heap-safe`）。
    /// VM は命令の結果や外への引き渡しより先に調べ、古い参照を停止の理由にする。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(crate) fn take_fault_in_epoch(&self) -> Option<HeapFault> {
        self.core.take_fault_in_epoch()
    }
}

impl<'e> ValueCtx<'e> {
    /// 対象の種類。即値には `None` を返す。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn kind(&self, v: Value<'e>) -> Option<ObjKind> {
        self.core.kind(v)
    }
    /// 二つの値が同じ対象を指すか（即値どうしは `false`）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn same_object(&self, a: Value<'e>, b: Value<'e>) -> bool {
        self.core.same_object(a, b)
    }
    /// 生きている対象（最後の回収で根から辿れた対象か、その後に作った対象）の識別を返す。
    /// 生きていない対象に呼ぶと、`gc-mark-sweep` だけの構成では解放した領域を読む（モジュールの先頭の「安全の範囲」）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn object_id(&self, v: Value<'e>) -> Option<ObjId> {
        self.core.object_id(v)
    }

    /// 文字列の値を作る。大きさの上限を確かめる。
    pub fn alloc_str(&mut self, s: &str, function: &'static str) -> Result<Value<'e>, Stop> {
        CheckedLen::bytes(u64::try_from(s.len()).unwrap_or(u64::MAX), function)?;
        self.core.alloc_str(self.epoch, s)
    }
    /// 部分をつないだ文字列の値を作る。合計の大きさを先に確かめ、一度だけ写す。
    pub fn alloc_str_parts(
        &mut self,
        parts: &[&str],
        function: &'static str,
    ) -> Result<Value<'e>, Stop> {
        let len = checked_parts_len(parts.iter().map(|s| s.len()), function)?;
        self.core.alloc_str_parts(self.epoch, len.get(), parts)
    }
    /// 長さを検査し、文字列の片側へ U+0020 を加える。一時文字列を確保しない。
    pub fn alloc_str_space_padded(
        &mut self,
        s: &str,
        spaces: u64,
        at_start: bool,
        function: &'static str,
    ) -> Result<Value<'e>, Stop> {
        let size = u64::try_from(s.len())
            .ok()
            .and_then(|len| len.checked_add(spaces))
            .unwrap_or(u64::MAX);
        let len = CheckedLen::bytes(size, function)?;
        let spaces = usize::try_from(spaces)
            .map_err(|_| Stop::Internal("validated space count does not fit usize".into()))?;
        let before = if at_start { spaces } else { 0 };
        let after = if at_start { 0 } else { spaces };
        // 全長を検査し、共通の確保器が計上を済ませてから各部分を直接写す
        // （設計書 02-09「Single-operation value size limits」）。
        self.core
            .alloc_str_space_padded(self.epoch, len.get(), before, s, after)
    }
    /// 外部から受け取ったバイト列を文字列の値にする。上限を超えれば `Err(Stop)`、
    /// 正しい UTF-8 でなければ `Ok(None)`（呼び出し側が `IOErrorKind.InvalidUTF8` にする。設計書 01-09「Kinds of IO failures」）。
    pub fn alloc_str_utf8(
        &mut self,
        bytes: &[u8],
        function: &'static str,
    ) -> Result<Option<Value<'e>>, Stop> {
        CheckedLen::bytes(u64::try_from(bytes.len()).unwrap_or(u64::MAX), function)?;
        match std::str::from_utf8(bytes) {
            Ok(s) => self.core.alloc_str(self.epoch, s).map(Some),
            Err(_) => Ok(None),
        }
    }
    /// 二つの文字列の値をつないだ文字列の値を作る。読み出しと確保をヒープの中で続けて行い、
    /// 借りた中身を持ったまま確保の関数を呼ばずに済ませる。`a` が文字列でなければ `b` を読まずに、
    /// どちらかが文字列でなければ `Ok(None)` を返す。合計の大きさを先に確かめ、一度だけ写す。
    pub fn alloc_str_concat(
        &mut self,
        a: Value<'e>,
        b: Value<'e>,
        function: &'static str,
    ) -> Result<Option<Value<'e>>, Stop> {
        #[cfg(not(feature = "heap-safe"))]
        {
            let core = self.core;
            let Some(x) = core.str(a) else {
                return Ok(None);
            };
            let Some(y) = core.str(b) else {
                return Ok(None);
            };
            let len = checked_parts_len([x.len(), y.len()].into_iter(), function)?;
            core.alloc_str_parts(self.epoch, len.get(), &[x, y])
                .map(Some)
        }
        #[cfg(feature = "heap-safe")]
        {
            self.core.alloc_str_concat(self.epoch, a, b, |x, y| {
                checked_parts_len([x, y].into_iter(), function).map(|len| len.get())
            })
        }
    }
    /// 文字列の値 `source` の `range`（バイトの位置）の部分を、新しい文字列の値として一度だけ写して作る。
    /// 呼び出し側は、元の中身を借りたまま文脈を可変で借り直す必要がない（`alloc_bytes_slice` と同じく、元の読み出しと
    /// 確保はこの関数の中で続けて行う）。範囲が元の中に無いか、両端のどちらかが文字の境目でなければ、確保せずに
    /// `Ok(None)` を返す。`source` が文字列でなければ `Stop::Internal` を返す。機能 `heap-safe` では、古い参照を
    /// `str` と同じく不具合として記録する。範囲が元の全体でも、元を返さずに新しい値を作る。
    pub fn alloc_str_slice(
        &mut self,
        source: Value<'e>,
        range: std::ops::Range<usize>,
        function: &'static str,
    ) -> Result<Option<Value<'e>>, Stop> {
        #[cfg(not(feature = "heap-safe"))]
        {
            let core = self.core;
            let Some(text) = core.str(source) else {
                return Err(Stop::Internal("string slice source is not String".into()));
            };
            let Some(part) = text.get(range) else {
                return Ok(None);
            };
            CheckedLen::bytes(u64::try_from(part.len()).unwrap_or(u64::MAX), function)?;
            core.alloc_str(self.epoch, part).map(Some)
        }
        #[cfg(feature = "heap-safe")]
        {
            self.core.alloc_str_slice(self.epoch, source, range, |len| {
                CheckedLen::bytes(u64::try_from(len).unwrap_or(u64::MAX), function)
                    .map(CheckedLen::get)
            })
        }
    }
    pub fn alloc_str_buf(&mut self, buf: StrBuf) -> Result<Value<'e>, Stop> {
        #[cfg(feature = "heap-safe")]
        {
            self.core.alloc_str_owned(self.epoch, buf.into_string())
        }
        #[cfg(not(feature = "heap-safe"))]
        {
            self.core.alloc_str(self.epoch, &buf.into_string())
        }
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn str(&self, v: Value<'e>) -> Option<&str> {
        self.core.str(v)
    }
    /// 文字列の中身を、この文脈の借用から離して返す。返した値を持ったまま確保の関数を呼べる。
    /// 文字列でなければ `None`（`str` と同じく、古い参照は不具合を記録する）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn str_arg(&self, v: Value<'e>) -> Option<StrArg<'e>> {
        #[cfg(not(feature = "heap-safe"))]
        {
            let core: &'e HeapCore = self.core;
            core.str(v).map(|text| StrArg { text })
        }
        #[cfg(feature = "heap-safe")]
        {
            self.core.str(v).map(|text| StrArg {
                text: Box::from(text),
                _epoch: self.epoch,
            })
        }
    }

    // 予約前の追加長には不変対象の長さだけが必要である。共有した断片ごとの UTF-8 の
    // 再走査を避け、内容を写すときは str を通す（設計書 02-09「Physical buffers of builders」）。
    pub(super) fn str_byte_len(&self, v: Value<'e>) -> Option<u32> {
        if self.core.kind(v) != Some(ObjKind::Str) {
            return None;
        }
        self.core.len(v)
    }

    pub fn alloc_bytes(&mut self, bytes: &[u8], function: &'static str) -> Result<Value<'e>, Stop> {
        CheckedLen::bytes(u64::try_from(bytes.len()).unwrap_or(u64::MAX), function)?;
        self.core.alloc_bytes(self.epoch, bytes)
    }
    /// 確かめた長さの `Bytes` を作り、`fill` で中身を書く。
    ///
    /// `fill` の中で同じ文脈から確保する（確保の関数は文脈を可変で借りる）:
    ///
    /// ```rust,compile_fail
    /// use benitoite_vm::runtime::heap::{CheckedLen, Heap, HeapConfig};
    /// let mut heap = Heap::new(HeapConfig::default());
    /// heap.epoch(|ctx| {
    ///     let len = CheckedLen::bytes(3, "test").unwrap();
    ///     let _ = ctx.alloc_bytes_with(len, |bytes| {
    ///         let _ = ctx.alloc_str("inner", "test"); // 外の確保が ctx を可変で借りている
    ///         bytes.copy_from_slice(b"abc");
    ///     });
    /// });
    /// ```
    ///
    /// ```rust,no_run
    /// use benitoite_vm::runtime::heap::{CheckedLen, Heap, HeapConfig};
    /// let mut heap = Heap::new(HeapConfig::default());
    /// heap.epoch(|ctx| {
    ///     let len = CheckedLen::bytes(3, "test").unwrap();
    ///     let _ = ctx.alloc_bytes_with(len, |bytes| {
    ///         bytes.copy_from_slice(b"abc");
    ///     });
    /// });
    /// ```
    pub fn alloc_bytes_with(
        &mut self,
        len: CheckedLen,
        fill: impl FnOnce(&mut [u8]),
    ) -> Result<Value<'e>, Stop> {
        self.core.alloc_bytes_with(self.epoch, len.get(), fill)
    }
    /// バイト列の値 `source` の `range` の部分を、新しいバイト列の値として一度だけ写して作る。
    /// 呼び出し側は、元の中身を借りたまま文脈を可変で借り直す必要がない（元の読み出しと確保はこの関数の中で
    /// 続けて行う。機能 `heap-safe` では、元を借りている間に対象の表を書き換えず、部分を写し終えてから登録する）。
    /// 範囲が元の中に無ければ確保せずに `Ok(None)` を返す。`source` がバイト列でなければ `Stop::Internal` を返す。
    /// 機能 `heap-safe` では、古い参照を `bytes` と同じく不具合として記録する。
    pub fn alloc_bytes_slice(
        &mut self,
        source: Value<'e>,
        range: std::ops::Range<usize>,
        function: &'static str,
    ) -> Result<Option<Value<'e>>, Stop> {
        #[cfg(not(feature = "heap-safe"))]
        {
            let core = self.core;
            let Some(bytes) = core.bytes(source) else {
                return Err(Stop::Internal("byte slice source is not Bytes".into()));
            };
            let Some(part) = bytes.get(range) else {
                return Ok(None);
            };
            CheckedLen::bytes(u64::try_from(part.len()).unwrap_or(u64::MAX), function)?;
            core.alloc_bytes(self.epoch, part).map(Some)
        }
        #[cfg(feature = "heap-safe")]
        {
            self.core
                .alloc_bytes_slice(self.epoch, source, range, |len| {
                    CheckedLen::bytes(u64::try_from(len).unwrap_or(u64::MAX), function)
                        .map(CheckedLen::get)
                })
        }
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn bytes(&self, v: Value<'e>) -> Option<&[u8]> {
        self.core.bytes(v)
    }
    /// バイト列の中身を、この文脈の借用から離して返す（`str_arg` と同じ）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn bytes_arg(&self, v: Value<'e>) -> Option<BytesArg<'e>> {
        #[cfg(not(feature = "heap-safe"))]
        {
            let core: &'e HeapCore = self.core;
            core.bytes(v).map(|bytes| BytesArg { bytes })
        }
        #[cfg(feature = "heap-safe")]
        {
            self.core.bytes(v).map(|bytes| BytesArg {
                bytes: Box::from(bytes),
                _epoch: self.epoch,
            })
        }
    }

    /// 値の並びを持つ対象を作る。並びの長さが u32 に収まらなければ `Stop::Internal`。
    pub fn alloc_fields(
        &mut self,
        kind: FieldsKind,
        tag: u32,
        items: &[Value<'e>],
    ) -> Result<Value<'e>, Stop> {
        u32::try_from(items.len())
            .map_err(|_| Stop::Internal("fields length exceeds u32".into()))?;
        // 内部参照の開始は内部層の allocated が方式へ通知する（設計書 02-09「Memory management」、H6）。
        self.core.alloc_fields(self.epoch, kind, tag, items)
    }
    /// 値の並びを持つ対象の種類と `tag`。それ以外の値には `None`。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn fields_header(&self, v: Value<'e>) -> Option<(FieldsKind, u32)> {
        self.core.fields_header(v)
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn fields_len(&self, v: Value<'e>) -> Option<u32> {
        self.core.fields_header(v)?;
        self.core.len(v)
    }
    /// `i` 番目の値の写し。範囲の外なら `None`。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn field(&self, v: Value<'e>, i: u32) -> Option<Value<'e>> {
        self.core.field(self.epoch, v, i)
    }

    pub fn alloc_opaque<T: OpaqueData>(&mut self, data: T) -> Value<'e> {
        self.core.new_opaque(self.epoch, data)
    }
    pub fn opaque<T: OpaqueData>(&self, v: Value<'e>) -> Option<&T> {
        self.core.opaque(v)
    }
}

// 合計が表現できないときも上限超過として返す（設計書 02-09「Single-operation value size limits」）。
fn checked_parts_len(
    mut lengths: impl Iterator<Item = usize>,
    function: &'static str,
) -> Result<CheckedLen, Stop> {
    let sum = lengths
        .try_fold(0_u64, |sum, len| sum.checked_add(u64::try_from(len).ok()?))
        .unwrap_or(u64::MAX);
    CheckedLen::bytes(sum, function)
}

use super::value::HostData;

impl<'e> NoGcCtx<'e> {
    pub fn alloc_cell(&mut self, v: Value<'e>) -> Value<'e> {
        self.values.core.new_cell(self.values.epoch, v)
    }
    /// セルの中身。セルでなければ `None`。
    pub fn cell_get(&self, cell: Value<'e>) -> Option<Value<'e>> {
        self.values.core.cell_get(self.values.epoch, cell)
    }
    pub fn cell_version(&self, cell: Value<'e>) -> Option<u64> {
        self.values.core.cell(cell).map(|body| body.version.get())
    }
    /// セルに書き、版の番号を一つ増やす。書き込みの障壁の位置。セルでなければ `Stop::Internal`。
    pub fn cell_set(&self, cell: Value<'e>, v: Value<'e>) -> Result<(), Stop> {
        self.values.core.cell_set(cell, v)
    }

    pub fn alloc_host<T: HostData>(&mut self, data: T) -> Value<'e> {
        #[cfg(not(feature = "heap-safe"))]
        {
            self.values.core.new_host(self.values.epoch, data)
        }
        #[cfg(feature = "heap-safe")]
        {
            self.values
                .core
                .new_host(self.values.epoch, &mut *self.hosts, data)
        }
    }
    pub fn host<T: HostData>(&self, v: Value<'e>) -> Option<&T> {
        #[cfg(not(feature = "heap-safe"))]
        {
            self.values.core.host(v)
        }
        #[cfg(feature = "heap-safe")]
        {
            self.values.core.host(&*self.hosts, v)
        }
    }
    /// `Host` の対象を書き換える。書き込みの障壁の位置。型が違えば `None`。
    pub fn host_mut<T: HostData, R>(
        &mut self,
        v: Value<'e>,
        f: impl FnOnce(&mut T, &SlotOps<'_, 'e>) -> R,
    ) -> Option<R> {
        self.host_mut_with_values(v, |data, ops, _| f(data, ops))
    }

    // ValueCtx は Host の読取・変更を持たないため、可変借用中の Host への別名参照は
    // 作れない。不変の入力だけを読む（設計書 02-09「Physical buffers of builders」）。
    pub(super) fn host_mut_with_values<T: HostData, R>(
        &mut self,
        v: Value<'e>,
        f: impl FnOnce(&mut T, &SlotOps<'_, 'e>, &ValueCtx<'e>) -> R,
    ) -> Option<R> {
        #[cfg(not(feature = "heap-safe"))]
        {
            let ops = SlotOps {
                core: self.values.core,
                epoch: self.values.epoch,
            };
            self.values
                .core
                .with_host_mut(v, |data| f(data, &ops, &self.values))
        }
        // 閉包には表の共有の借用を渡し、閉包が返った後に容量の変化を可変の借用で記録する。
        #[cfg(feature = "heap-safe")]
        {
            let (result, before, after) = {
                let values = &self.values;
                let ops = SlotOps {
                    core: &*values.core,
                    epoch: values.epoch,
                };
                values
                    .core
                    .with_host_mut(&mut *self.hosts, v, |data| f(data, &ops, values))?
            };
            if before != after {
                self.values.core.recharge_host(v, before, after);
            }
            Some(result)
        }
    }
}

impl<'a, 'e> SlotOps<'a, 'e> {
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn load(&self, s: &Slot) -> Value<'e> {
        self.core.slot_load(s, self.epoch)
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn new_slot(&self, v: Value<'e>) -> Slot {
        self.core.slot_new_slot(v)
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn store(&self, dst: &mut Slot, v: Value<'e>) {
        self.core.slot_store(dst, v)
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn clear(&self, dst: &mut Slot) {
        self.core.slot_clear(dst)
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn move_slot(&self, dst: &mut Slot, src: &mut Slot) {
        self.core.slot_move_slot(dst, src)
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn take(&self, src: &mut Slot) -> Value<'e> {
        self.core.slot_take(src, self.epoch)
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn discard<T: Discard>(&self, x: T) {
        let mut d = super::trace::Discarder::new(self.core);
        x.discard(&mut d);
    }
}

impl<'e> NoGcCtx<'e> {
    /// `CONR` のその場での再利用（上の手順 1〜4）。再利用したら同じ対象を指す値を、しなければ `None` を返す。
    pub fn reuse_ctor(
        &mut self,
        candidate: Value<'e>,
        tag: u32,
        args: &[Value<'e>],
    ) -> Result<Option<Value<'e>>, Stop> {
        self.values
            .core
            .reuse_ctor(self.values.epoch, candidate, tag, args)
    }
}

use benitoite_core::base::Decimal;

impl<'e> ValueCtx<'e> {
    pub fn alloc_decimal(&mut self, d: Decimal) -> Value<'e> {
        self.core.new_decimal(self.epoch, d)
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn decimal(&self, v: Value<'e>) -> Option<Decimal> {
        self.core.decimal(v)
    }
}

impl NoGcCtx<'_> {
    pub(super) fn root_overflow(&self) {
        self.values.core.record_fault(
            super::stats::HeapFaultKind::CorruptHeader,
            "root stack length exceeds u32",
        );
    }
}

#[cfg(test)]
mod tests {
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::super::slot::{RootIdx, RootStack};
    use super::super::stats::HeapFaultKind;
    use super::super::trace::{Discarder, Tracer};
    use super::*;

    // 作成時の関門: 内部層のテストでは
    // 区間・Slot・RootStack・Host の借用と方式への通知を経由しないため、その退行を捕まえない。
    // 以下は区間をまたぐ値の保存、参照の所有の移動、型の検査、外国の Slot の拒否を守る。
    // 文字列の準備と方式への通知の計数だけを内部層で行い、公開範囲は広げない。

    // 作成時の関門: 公開の値操作による UTF-8・型・欄・上限の契約を守る。
    // 内部層の既存のテストは公開層の検査の抜けを捕まえない。上限超過時の確保数も確認し、
    // 本番の公開範囲を広げない。大きさは定数の表明とは別にテストでも測り、出力する。

    // 部分のバイト列は、元を読みながらヒープの中で確保し、部分だけを持つ新しい対象になる。
    // 範囲の外とバイト列でない元は確保しない（前者は `None`、後者は内部の誤り）。
    #[test]
    fn byte_slices_hold_only_the_part_and_allocate_only_for_valid_ranges() {
        let mut heap = Heap::new(HeapConfig::default());
        let mut roots = RootStack::new();
        heap.epoch(|ctx| {
            let source = ctx.alloc_bytes(b"abcdef", "test").unwrap();
            let text = ctx.alloc_str("abc", "test").unwrap();
            roots.push(ctx, source);
            roots.push(ctx, text);
        });
        let allocations = heap.stats().allocations;
        heap.epoch(|ctx| {
            let source = roots.get(ctx, RootIdx(0)).unwrap();
            let text = roots.get(ctx, RootIdx(1)).unwrap();
            for (range, expected) in [(1..4, &b"bcd"[..]), (0..6, b"abcdef"), (6..6, b"")] {
                let part = ctx
                    .alloc_bytes_slice(source, range, "test")
                    .unwrap()
                    .unwrap();
                assert_eq!(ctx.bytes(part), Some(expected));
            }
            for range in [
                std::ops::Range { start: 4, end: 3 },
                0..7,
                7..7,
                usize::MAX..usize::MAX,
            ] {
                assert!(
                    ctx.alloc_bytes_slice(source, range, "test")
                        .unwrap()
                        .is_none()
                );
            }
            assert!(matches!(
                ctx.alloc_bytes_slice(text, 0..1, "test"),
                Err(Stop::Internal(_))
            ));
            assert_eq!(ctx.bytes(source), Some(&b"abcdef"[..]));
        });
        assert_eq!(heap.stats().allocations, allocations + 3);
        assert!(heap.take_fault().is_none());
    }

    // 部分の確保は、同じ中身を `alloc_bytes` で確保したときと同じ数・同じ量を課金する（元の長さでは課金しない）。
    // 確保器の大きさの区分をまたぐ長さを含める。範囲の外とバイト列でない元は、数も量も回収の要求も変えない。
    #[test]
    fn byte_slices_charge_the_same_as_allocating_the_part() {
        let source: Vec<u8> = (0..4096u32)
            .map(|i| u8::try_from(i % 251).unwrap())
            .collect();
        // 同じ初期の状態（元のバイト列と文字列を一つずつ根に置く）のヒープを作る。
        let prepare = || {
            let mut heap = Heap::new(HeapConfig::default());
            let mut roots = RootStack::new();
            heap.epoch(|ctx| {
                let value = ctx.alloc_bytes(&source, "test").unwrap();
                let text = ctx.alloc_str("abc", "test").unwrap();
                roots.push(ctx, value);
                roots.push(ctx, text);
            });
            (heap, roots)
        };
        let ranges = [
            0..1,
            4095..4096,
            0..0,
            3..18,
            0..16,
            0..17,
            100..124,
            0..64,
            1..65,
            0..4095,
            0..4096,
        ];
        for range in ranges {
            let (mut sliced, mut sliced_roots) = prepare();
            let (mut copied, mut copied_roots) = prepare();
            let (s0, c0) = (sliced.stats(), copied.stats());
            sliced.epoch(|ctx| {
                let value = sliced_roots.get(ctx, RootIdx(0)).unwrap();
                let part = ctx
                    .alloc_bytes_slice(value, range.clone(), "test")
                    .unwrap()
                    .unwrap();
                assert_eq!(ctx.bytes(part), source.get(range.clone()));
                sliced_roots.push(ctx, part);
            });
            copied.epoch(|ctx| {
                let part = ctx.alloc_bytes(&source[range.clone()], "test").unwrap();
                copied_roots.push(ctx, part);
            });
            let (s1, c1) = (sliced.stats(), copied.stats());
            assert_eq!(s1.allocations - s0.allocations, 1, "{range:?}");
            assert_eq!(
                s1.allocations - s0.allocations,
                c1.allocations - c0.allocations,
                "{range:?}"
            );
            assert_eq!(
                s1.allocated_bytes - s0.allocated_bytes,
                c1.allocated_bytes - c0.allocated_bytes,
                "{range:?}"
            );
            assert_eq!(
                s1.peak_heap_bytes - s0.peak_heap_bytes,
                c1.peak_heap_bytes - c0.peak_heap_bytes,
                "{range:?}"
            );
            assert_eq!(
                sliced.collect_requested(),
                copied.collect_requested(),
                "{range:?}"
            );
            assert!(sliced.take_fault().is_none());
            sliced.epoch(|ctx| sliced_roots.truncate(ctx, 0));
            copied.epoch(|ctx| copied_roots.truncate(ctx, 0));
        }
        let (mut heap, mut roots) = prepare();
        let before = heap.stats();
        let requested = heap.collect_requested();
        heap.epoch(|ctx| {
            let value = roots.get(ctx, RootIdx(0)).unwrap();
            let text = roots.get(ctx, RootIdx(1)).unwrap();
            for range in [
                4096..4097,
                std::ops::Range { start: 1, end: 0 },
                usize::MAX..usize::MAX,
            ] {
                assert!(
                    ctx.alloc_bytes_slice(value, range, "test")
                        .unwrap()
                        .is_none()
                );
            }
            assert!(matches!(
                ctx.alloc_bytes_slice(text, 0..1, "test"),
                Err(Stop::Internal(_))
            ));
        });
        let after = heap.stats();
        assert_eq!(after.allocations, before.allocations);
        assert_eq!(after.allocated_bytes, before.allocated_bytes);
        assert_eq!(after.peak_heap_bytes, before.peak_heap_bytes);
        assert_eq!(heap.collect_requested(), requested);
        assert!(heap.take_fault().is_none());
        heap.epoch(|ctx| roots.truncate(ctx, 0));
    }

    // 部分の文字列は、元を読みながらヒープの中で確保し、部分だけを持つ新しい対象になる。範囲の外・逆の範囲・
    // 文字の境目でない端は確保せずに `None`、文字列でない元は内部の誤りにする。元の全体の範囲でも新しい対象を作る。
    #[test]
    fn string_slices_hold_only_the_part_and_allocate_only_for_valid_ranges() {
        let mut heap = Heap::new(HeapConfig::default());
        let mut roots = RootStack::new();
        heap.epoch(|ctx| {
            let source = ctx.alloc_str("aあ🙂", "test").unwrap();
            let bytes = ctx.alloc_bytes(b"abc", "test").unwrap();
            roots.push(ctx, source);
            roots.push(ctx, bytes);
        });
        let allocations = heap.stats().allocations;
        heap.epoch(|ctx| {
            let source = roots.get(ctx, RootIdx(0)).unwrap();
            let bytes = roots.get(ctx, RootIdx(1)).unwrap();
            for (range, expected) in [(1..4, "あ"), (0..8, "aあ🙂"), (8..8, ""), (0..0, "")] {
                let part = ctx.alloc_str_slice(source, range, "test").unwrap().unwrap();
                assert_eq!(ctx.str(part), Some(expected));
                assert!(!ctx.same_object(part, source));
            }
            for range in [
                std::ops::Range { start: 4, end: 1 },
                2..4,
                1..3,
                0..9,
                9..9,
                usize::MAX..usize::MAX,
            ] {
                assert!(
                    ctx.alloc_str_slice(source, range, "test")
                        .unwrap()
                        .is_none()
                );
            }
            assert!(matches!(
                ctx.alloc_str_slice(bytes, 0..1, "test"),
                Err(Stop::Internal(_))
            ));
            assert!(matches!(
                ctx.alloc_str_slice(Value::Int(1), 0..0, "test"),
                Err(Stop::Internal(_))
            ));
            assert_eq!(ctx.str(source), Some("aあ🙂"));
        });
        assert_eq!(heap.stats().allocations, allocations + 4);
        assert!(heap.take_fault().is_none());
    }

    // 部分の文字列の確保は、同じ中身を `alloc_str` で確保したときと同じ数・同じ量を課金する（元の長さでは課金しない）。
    // 確保器の大きさの区分をまたぐ長さを含める。確保しない範囲と文字列でない元は、数も量も回収の要求も変えない。
    #[test]
    fn string_slices_charge_the_same_as_allocating_the_part() {
        let source: String = (0..4096u32)
            .map(|i| char::from(b'a' + u8::try_from(i % 26).unwrap()))
            .collect();
        let prepare = || {
            let mut heap = Heap::new(HeapConfig::default());
            let mut roots = RootStack::new();
            heap.epoch(|ctx| {
                let value = ctx.alloc_str(&source, "test").unwrap();
                let bytes = ctx.alloc_bytes(b"abc", "test").unwrap();
                roots.push(ctx, value);
                roots.push(ctx, bytes);
            });
            (heap, roots)
        };
        for range in [
            0..1,
            4095..4096,
            0..0,
            3..18,
            0..16,
            0..17,
            100..124,
            0..64,
            1..65,
            0..4095,
            0..4096,
        ] {
            let (mut sliced, mut sliced_roots) = prepare();
            let (mut copied, mut copied_roots) = prepare();
            let (s0, c0) = (sliced.stats(), copied.stats());
            sliced.epoch(|ctx| {
                let value = sliced_roots.get(ctx, RootIdx(0)).unwrap();
                let part = ctx
                    .alloc_str_slice(value, range.clone(), "test")
                    .unwrap()
                    .unwrap();
                assert_eq!(ctx.str(part), source.get(range.clone()));
                sliced_roots.push(ctx, part);
            });
            copied.epoch(|ctx| {
                let part = ctx.alloc_str(&source[range.clone()], "test").unwrap();
                copied_roots.push(ctx, part);
            });
            let (s1, c1) = (sliced.stats(), copied.stats());
            assert_eq!(s1.allocations - s0.allocations, 1, "{range:?}");
            assert_eq!(
                s1.allocated_bytes - s0.allocated_bytes,
                c1.allocated_bytes - c0.allocated_bytes,
                "{range:?}"
            );
            assert_eq!(
                s1.peak_heap_bytes - s0.peak_heap_bytes,
                c1.peak_heap_bytes - c0.peak_heap_bytes,
                "{range:?}"
            );
            assert_eq!(
                sliced.collect_requested(),
                copied.collect_requested(),
                "{range:?}"
            );
            assert!(sliced.take_fault().is_none());
            sliced.epoch(|ctx| sliced_roots.truncate(ctx, 0));
            copied.epoch(|ctx| copied_roots.truncate(ctx, 0));
        }
        let (mut heap, mut roots) = prepare();
        let before = heap.stats();
        let requested = heap.collect_requested();
        heap.epoch(|ctx| {
            let value = roots.get(ctx, RootIdx(0)).unwrap();
            let bytes = roots.get(ctx, RootIdx(1)).unwrap();
            for range in [
                4096..4097,
                std::ops::Range { start: 1, end: 0 },
                usize::MAX..usize::MAX,
            ] {
                assert!(ctx.alloc_str_slice(value, range, "test").unwrap().is_none());
            }
            assert!(matches!(
                ctx.alloc_str_slice(bytes, 0..1, "test"),
                Err(Stop::Internal(_))
            ));
        });
        let after = heap.stats();
        assert_eq!(after.allocations, before.allocations);
        assert_eq!(after.allocated_bytes, before.allocated_bytes);
        assert_eq!(after.peak_heap_bytes, before.peak_heap_bytes);
        assert_eq!(heap.collect_requested(), requested);
        assert!(heap.take_fault().is_none());
        heap.epoch(|ctx| roots.truncate(ctx, 0));
    }

    // 機能 `heap-safe` を外した構成の heap-verify は対象の世代を値に加えるため、heap-verify のない構成だけで 16 バイトを要求する
    // （設計書 02-08「Value representation」）。`heap-safe` の構成の heap-verify は値に欄を足さず、`safe/tests.rs` が 16 バイトを確かめる。
    #[cfg(not(feature = "heap-verify"))]
    #[test]
    fn r06_value_and_slot_sizes_are_sixteen_bytes() {
        let value_size = std::mem::size_of::<Value<'static>>();
        let slot_size = std::mem::size_of::<Slot>();
        println!("Value={value_size}, Slot={slot_size}");
        assert_eq!((value_size, slot_size), (16, 16));
    }

    // 作成時の関門: 幅の違う即値を Slot と対象の欄へ保存し、回収後も種類とビットを保つ。
    // 既存の保存のテストは旧型だけであり、符号の取り違えや f64 への置き換えを捕まえない。
    // 公開のヒープ API で確かめ、即値のための対象とテスト専用の差し込み口は作らない。
    #[test]
    fn width_immediates_preserve_kinds_and_bits_across_collection() {
        fn cases<'e>() -> [Value<'e>; 21] {
            [
                Value::Int8(i8::MIN),
                Value::Int8(i8::MAX),
                Value::Int16(i16::MIN),
                Value::Int16(i16::MAX),
                Value::Int32(i32::MIN),
                Value::Int32(i32::MAX),
                Value::UInt16(0),
                Value::UInt16(u16::MAX),
                Value::UInt32(0),
                Value::UInt32(u32::MAX),
                Value::UInt64(0),
                Value::UInt64(1_u64 << 63),
                Value::UInt64(u64::MAX),
                Value::Float32(0.1),
                Value::Float32(0.0),
                Value::Float32(-0.0),
                Value::Float32(f32::from_bits(1)),
                Value::Float32(f32::MAX),
                Value::Float32(f32::INFINITY),
                Value::Float32(f32::NEG_INFINITY),
                Value::Float32(f32::from_bits(0x7fc0_1234)),
            ]
        }
        fn check<'e>(actual: Value<'e>, expected: Value<'e>) {
            assert!(actual.as_obj().is_none());
            assert!(actual.as_int().is_none());
            assert!(actual.as_float().is_none());
            assert!(actual.as_byte().is_none());
            assert_eq!(actual.as_int8(), expected.as_int8());
            assert_eq!(actual.as_int16(), expected.as_int16());
            assert_eq!(actual.as_int32(), expected.as_int32());
            assert_eq!(actual.as_uint16(), expected.as_uint16());
            assert_eq!(actual.as_uint32(), expected.as_uint32());
            assert_eq!(actual.as_uint64(), expected.as_uint64());
            assert_eq!(
                actual.as_float32().map(f32::to_bits),
                expected.as_float32().map(f32::to_bits)
            );
            assert_eq!(
                std::mem::discriminant(&actual),
                std::mem::discriminant(&expected)
            );
        }
        let mut heap = Heap::new(HeapConfig::default());
        let mut roots = heap.epoch(|ctx| {
            // 読み出しは別の幅を受け付けず、整数と浮動小数点を混同しない。
            macro_rules! reader {
                ($variant:ident, $reader:ident, $n:expr) => {
                    assert_eq!(Value::$variant($n).$reader(), Some($n));
                    for other in [
                        Value::Int(0),
                        Value::Float(0.0),
                        Value::Byte(0),
                        Value::Int8(0),
                        Value::Int16(0),
                        Value::Int32(0),
                        Value::UInt16(0),
                        Value::UInt32(0),
                        Value::UInt64(0),
                        Value::Float32(0.0),
                        Value::Unit,
                    ] {
                        if !matches!(other, Value::$variant(_)) {
                            assert!(other.$reader().is_none());
                        }
                    }
                };
            }
            reader!(Int8, as_int8, i8::MIN);
            reader!(Int16, as_int16, i16::MIN);
            reader!(Int32, as_int32, i32::MIN);
            reader!(UInt16, as_uint16, u16::MAX);
            reader!(UInt32, as_uint32, u32::MAX);
            reader!(UInt64, as_uint64, u64::MAX);
            reader!(Float32, as_float32, 0.1);
            let mut roots = Vec::new();
            for expected in cases() {
                assert!(ctx.kind(expected).is_none());
                let mut src = ctx.new_slot(expected);
                assert!(src.is_immediate());
                let mut dst = Slot::default();
                ctx.move_slot(&mut dst, &mut src);
                assert!(matches!(ctx.load(&src), Value::Unit));
                check(ctx.take(&mut dst), expected);
                assert!(matches!(ctx.load(&dst), Value::Unit));
                ctx.store(&mut dst, expected);
                roots.push(dst);
            }
            roots
        });
        assert!(heap.object_ids().is_empty());
        heap.epoch(|ctx| {
            let value = ctx.alloc_fields(FieldsKind::Ctor, 0, &cases()).unwrap();
            roots.push(ctx.new_slot(value));
            let garbage = ctx.alloc_cell(Value::Unit);
            let mut slot = ctx.new_slot(garbage);
            ctx.clear(&mut slot);
        });
        heap.collect(&roots);
        heap.epoch(|ctx| {
            for (slot, expected) in roots.iter().zip(cases()) {
                check(ctx.load(slot), expected);
            }
            let parent = ctx.load(roots.last().unwrap());
            for (index, expected) in cases().into_iter().enumerate() {
                check(
                    ctx.field(parent, u32::try_from(index).unwrap()).unwrap(),
                    expected,
                );
            }
            ctx.discard(roots);
        });
        heap.collect(&Vec::<Slot>::new());
        assert!(heap.object_ids().is_empty());
        assert!(heap.take_fault().is_none());
    }

    // 関門: Decimal の公開の確保・読み取りの接続と、根に残した値の区間をまたぐ保持。
    // 内部の対象のテストだけでは公開 API の種類や桁数の取り違えを検出できない。
    #[test]
    fn decimal_values_preserve_representation_across_collection() {
        let mut heap = Heap::new(HeapConfig::default());
        let mut roots = RootStack::new();
        let expected = Decimal::new(-12300, 4).unwrap();
        let root = heap.epoch(|ctx| {
            let value = ctx.alloc_decimal(expected);
            assert_eq!(ctx.kind(value), Some(ObjKind::Decimal));
            assert!(ctx.decimal(value).unwrap().same_repr(expected));
            for value in [
                Value::Int(1),
                Value::Byte(1),
                Value::Unit,
                ctx.alloc_str("1", "test").unwrap(),
                ctx.alloc_fields(FieldsKind::Ctor, 0, &[]).unwrap(),
            ] {
                assert!(ctx.decimal(value).is_none());
            }
            roots.push(ctx, value)
        });
        heap.collect(&roots);
        heap.epoch(|ctx| {
            let value = roots.get(ctx, root).unwrap();
            assert!(ctx.decimal(value).unwrap().same_repr(expected));
            roots.truncate(ctx, 0);
        });
        heap.collect(&roots);
        assert!(heap.take_fault().is_none());
    }

    #[test]
    fn r06_strings_bytes_and_fields_preserve_contents_and_check_kinds() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let text = ctx.alloc_str("あい", "test").unwrap();
            assert_eq!(ctx.str(text), Some("あい"));
            assert_eq!(ctx.kind(text), Some(ObjKind::Str));
            let parts = ctx.alloc_str_parts(&["", "あ", "い", ""], "join").unwrap();
            assert_eq!(ctx.str(parts), Some("あい"));
            let empty = ctx.alloc_str_parts(&[], "join").unwrap();
            assert_eq!(ctx.str(empty), Some(""));
            assert!(ctx.alloc_str_utf8(&[0xff, 0xc0], "read").unwrap().is_none());
            let external = ctx
                .alloc_str_utf8("うえ".as_bytes(), "read")
                .unwrap()
                .unwrap();
            assert_eq!(ctx.str(external), Some("うえ"));
            let mut buf = StrBuf::new("format");
            buf.push_str("お").unwrap();
            buf.push_char('か').unwrap();
            let built = ctx.alloc_str_buf(buf).unwrap();
            assert_eq!(ctx.str(built), Some("おか"));
            let bytes = ctx.alloc_bytes(&[0, 255, 127], "bytes").unwrap();
            assert_eq!(ctx.bytes(bytes), Some([0, 255, 127].as_slice()));
            // 埋める閉包の中では文脈を借りられない（確保の関数が `&mut self` を取る）。
            // 前に作った値が埋めた後も読めることを確かめる。
            let other = ctx.alloc_str("before fill", "test").unwrap();
            let filled = ctx
                .alloc_bytes_with(CheckedLen::bytes(3, "fill").unwrap(), |b| {
                    assert_eq!(b, &[0, 0, 0]);
                    b[0] = 17;
                    b[2] = 42;
                })
                .unwrap();
            assert_eq!(ctx.str(other), Some("before fill"));
            assert_eq!(ctx.bytes(filled), Some([17, 0, 42].as_slice()));
            let empty = ctx
                .alloc_bytes_with(CheckedLen::bytes(0, "empty").unwrap(), |b| {
                    assert!(b.is_empty())
                })
                .unwrap();
            assert_eq!(ctx.bytes(empty), Some([].as_slice()));
            let fields = ctx
                .alloc_fields(FieldsKind::Ctor, 1, &[text, Value::Int(-7), bytes])
                .unwrap();
            assert_eq!(ctx.fields_header(fields), Some((FieldsKind::Ctor, 1)));
            assert_eq!(ctx.fields_len(fields), Some(3));
            assert_eq!(ctx.str(ctx.field(fields, 0).unwrap()), Some("あい"));
            assert_eq!(ctx.field(fields, 1).unwrap().as_int(), Some(-7));
            assert_eq!(
                ctx.bytes(ctx.field(fields, 2).unwrap()),
                Some([0, 255, 127].as_slice())
            );
            assert!(ctx.field(fields, 3).is_none());
            assert!(ctx.field(fields, u32::MAX).is_none());
            let empty = ctx.alloc_fields(FieldsKind::Ctor, 9, &[]).unwrap();
            assert_eq!(ctx.fields_header(empty), Some((FieldsKind::Ctor, 9)));
            assert_eq!(ctx.fields_len(empty), Some(0));
            assert!(ctx.field(empty, 0).is_none());
            for v in [Value::Unit, Value::Int(1), bytes, fields] {
                assert!(ctx.str(v).is_none());
            }
            for v in [Value::Unit, text, fields] {
                assert!(ctx.bytes(v).is_none());
            }
            for v in [Value::Unit, text, bytes] {
                assert!(ctx.fields_header(v).is_none());
                assert!(ctx.fields_len(v).is_none());
                assert!(ctx.field(v, 0).is_none());
            }
        });
        assert!(heap.take_fault().is_none());
    }

    // 関門: 空白を直接書く確保経路の初期化・UTF-8 と、確保前の論理上限の検査を守る。
    // 統合テストは Miri の対象でなく、既存の文字列片のテストはこの専用経路を通らない。
    // 公開の層の入口で独立したバイト列と照合し、テスト専用の本番 API は加えない。
    #[test]
    fn space_padded_strings_preserve_bytes_and_reject_oversize_before_allocation() {
        use crate::runtime::{ResourceError, SizeUnit};
        use benitoite_core::base::limits::MAX_STRING_BYTES;

        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            for (s, spaces, at_start, expected) in [
                ("a", 2, true, "  a"),
                ("a", 3, false, "a   "),
                ("", 2, true, "  "),
                ("", 3, false, "   "),
                ("", 0, true, ""),
                ("", 0, false, ""),
                ("猫e\u{301}🐈", 2, true, "  猫e\u{301}🐈"),
                ("猫e\u{301}🐈", 3, false, "猫e\u{301}🐈   "),
                ("猫", 0, true, "猫"),
                ("猫", 0, false, "猫"),
            ] {
                let original = ctx.alloc_str(s, "test").unwrap();
                let text = ctx.str_arg(original).unwrap();
                let padded = ctx
                    .alloc_str_space_padded(&text, spaces, at_start, "pad")
                    .unwrap();
                assert_eq!(ctx.str(padded).unwrap().as_bytes(), expected.as_bytes());
                assert_eq!(ctx.str(original).unwrap().as_bytes(), s.as_bytes());
            }
        });
        let allocations = heap.stats().allocations;
        heap.epoch(|ctx| {
            for at_start in [true, false] {
                for (s, spaces) in [("", MAX_STRING_BYTES + 1), ("猫", MAX_STRING_BYTES - 2)] {
                    assert_eq!(
                        ctx.alloc_str_space_padded(s, spaces, at_start, "pad")
                            .unwrap_err(),
                        Stop::Resource(ResourceError::ValueTooLarge {
                            function: "pad",
                            size: MAX_STRING_BYTES + 1,
                            unit: SizeUnit::Bytes,
                            limit: MAX_STRING_BYTES,
                        })
                    );
                }
            }
        });
        assert_eq!(heap.stats().allocations, allocations);
        assert!(heap.take_fault().is_none());
    }

    #[test]
    fn r06_checked_lengths_accept_limits_and_reject_one_more() {
        use crate::runtime::{ResourceError, SizeUnit};
        use benitoite_core::base::limits::{MAX_LIST_LEN, MAX_STRING_BYTES};
        for (limit, unit, check) in [
            (
                MAX_STRING_BYTES,
                SizeUnit::Bytes,
                CheckedLen::bytes as fn(u64, &'static str) -> Result<CheckedLen, Stop>,
            ),
            (MAX_LIST_LEN, SizeUnit::Elements, CheckedLen::elements),
        ] {
            assert_eq!(u64::from(check(limit, "boundary").unwrap().get()), limit);
            assert_eq!(
                check(limit + 1, "boundary"),
                Err(Stop::Resource(ResourceError::ValueTooLarge {
                    function: "boundary",
                    size: limit + 1,
                    unit,
                    limit,
                }))
            );
        }
    }

    // Miri では実際の巨大な値を作らずに上限を確かめる CheckedLen のテストを使う。
    // このテストの 1 MiB の準備を毎回解釈するのは遅すぎる（check-heap.sh の方針）。
    #[cfg_attr(miri, ignore)]
    #[test]
    fn r06_string_parts_reject_oversize_and_overflow_without_allocating() {
        use crate::runtime::{ResourceError, SizeUnit};
        use benitoite_core::base::limits::MAX_STRING_BYTES;
        let mut heap = Heap::new(HeapConfig::default());
        let part = "x".repeat(1 << 20);
        let parts = vec![part.as_str(); 1025];
        let before = heap.stats().allocations;
        heap.epoch(|ctx| {
            assert_eq!(
                ctx.alloc_str_parts(&parts, "join").unwrap_err(),
                Stop::Resource(ResourceError::ValueTooLarge {
                    function: "join",
                    size: 1025 * (1 << 20),
                    unit: SizeUnit::Bytes,
                    limit: MAX_STRING_BYTES,
                })
            );
            // 安全な実在の &str の配列では u64 の合計を溢れさせられないので、同じ計算へ長さを与える。
            assert_eq!(
                checked_parts_len([usize::MAX, usize::MAX, 2].into_iter(), "join"),
                Err(Stop::Resource(ResourceError::ValueTooLarge {
                    function: "join",
                    size: u64::MAX,
                    unit: SizeUnit::Bytes,
                    limit: MAX_STRING_BYTES,
                }))
            );
        });
        assert_eq!(heap.stats().allocations, before);
    }

    #[derive(Debug, PartialEq)]
    struct Pattern(u32);
    impl OpaqueData for Pattern {}
    #[derive(Debug)]
    struct OtherPattern;
    impl OpaqueData for OtherPattern {}

    #[test]
    fn r06_opaque_checks_rust_type_and_object_kind() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let opaque = ctx.alloc_opaque(Pattern(42));
            assert_eq!(ctx.kind(opaque), Some(ObjKind::Opaque));
            assert_eq!(ctx.opaque::<Pattern>(opaque), Some(&Pattern(42)));
            assert!(ctx.opaque::<OtherPattern>(opaque).is_none());
            assert!(ctx.opaque::<Pattern>(Value::Int(42)).is_none());
            let string = ctx.alloc_str("42", "test").unwrap();
            assert!(ctx.opaque::<Pattern>(string).is_none());
        });
        assert!(heap.take_fault().is_none());
    }

    fn string<'e>(ctx: &mut NoGcCtx<'e>, text: &str) -> Value<'e> {
        ctx.values.core.alloc_str(ctx.values.epoch, text).unwrap()
    }

    #[derive(Debug, Default)]
    struct Data {
        slots: Vec<Slot>,
        number: u32,
    }
    impl Trace for Data {
        fn trace(&self, t: &mut Tracer<'_>) {
            self.slots.trace(t);
        }
    }
    impl HostData for Data {}
    #[derive(Debug)]
    struct Other;
    impl Trace for Other {
        fn trace(&self, _t: &mut Tracer<'_>) {}
    }
    impl HostData for Other {}
    struct Owned {
        slots: Vec<Slot>,
        extra: Option<Slot>,
    }
    impl Discard for Owned {
        fn discard(self, d: &mut Discarder<'_>) {
            self.slots.discard(d);
            self.extra.discard(d);
        }
    }

    #[test]
    fn slots_preserve_values_between_epochs_and_transfer_ownership() {
        let mut heap = Heap::new(HeapConfig::default());
        let mut saved = Slot::default();
        heap.epoch(|ctx| {
            let value = string(ctx, "日本語");
            ctx.store(&mut saved, value);
            assert!(!saved.is_immediate());
        });
        heap.epoch(|ctx| {
            let value = ctx.load(&saved);
            assert_eq!(ctx.values.core.str(value), Some("日本語"));
            let mut dst = ctx.new_slot(Value::Int(99));
            ctx.move_slot(&mut dst, &mut saved);
            assert!(saved.is_immediate());
            assert!(matches!(ctx.load(&saved), Value::Unit));
            assert_eq!(ctx.values.core.str(ctx.load(&dst)), Some("日本語"));
            let taken = ctx.take(&mut dst);
            assert!(dst.is_immediate());
            assert!(matches!(ctx.load(&dst), Value::Unit));
            assert_eq!(ctx.values.core.str(taken), Some("日本語"));
            ctx.store(&mut dst, taken);
            ctx.clear(&mut dst);
            assert!(dst.is_immediate());
            assert!(matches!(ctx.load(&dst), Value::Unit));
            ctx.store(&mut dst, Value::Int(-7));
            assert!(dst.is_immediate());
            assert_eq!(ctx.load(&dst).as_int(), Some(-7));
        });
        assert!(heap.take_fault().is_none());
    }

    #[test]
    fn root_stack_tracks_positions_and_truncation() {
        let mut heap = Heap::new(HeapConfig::default());
        let mut roots = RootStack::new();
        assert!(roots.is_empty());
        assert_eq!(roots.len(), 0);
        heap.epoch(|ctx| {
            let a = roots.push(ctx, Value::Int(17));
            let saved = string(ctx, "saved");
            let b = roots.push(ctx, saved);
            assert_eq!(a, RootIdx(0));
            assert_eq!(b, RootIdx(1));
            assert_eq!(roots.len(), 2);
            assert_eq!(roots.get(ctx, a).unwrap().as_int(), Some(17));
            assert_eq!(
                ctx.values.core.str(roots.get(ctx, b).unwrap()),
                Some("saved")
            );
            roots.truncate(ctx, 1);
            assert!(roots.get(ctx, b).is_none());
            assert!(roots.get(ctx, RootIdx(u32::MAX)).is_none());
            assert_eq!(roots.len(), 1);
            roots.truncate(ctx, 99);
            assert_eq!(roots.len(), 1);
            roots.truncate(ctx, 0);
            assert!(roots.is_empty());
        });
        assert!(heap.take_fault().is_none());
    }

    #[test]
    fn cell_writes_update_value_and_version_and_reject_other_kinds() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let first = string(ctx, "first");
            let cell = ctx.alloc_cell(first);
            assert_eq!(ctx.cell_version(cell), Some(0));
            assert_eq!(
                ctx.values.core.str(ctx.cell_get(cell).unwrap()),
                Some("first")
            );
            for (version, value) in [(1, Value::Int(42)), (2, Value::Bool(true))] {
                ctx.cell_set(cell, value).unwrap();
                assert_eq!(ctx.cell_version(cell), Some(version));
            }
            assert_eq!(ctx.cell_get(cell).unwrap().as_bool(), Some(true));
            // 自己参照も版を進め、一つの実行の中で循環を作れる（設計書 02-08「Mutable cells」）。
            ctx.cell_set(cell, cell).unwrap();
            assert!(ctx.same_object(ctx.cell_get(cell).unwrap(), cell));
            assert_eq!(ctx.cell_version(cell), Some(3));
            for value in [Value::Unit, Value::Int(5), first] {
                assert!(ctx.cell_get(value).is_none());
                assert!(ctx.cell_version(value).is_none());
                assert!(matches!(
                    ctx.cell_set(value, Value::Unit),
                    Err(Stop::Internal(_))
                ));
            }
        });
        assert!(heap.take_fault().is_none());
    }

    // 中身を離して持つ引数（`str_arg`・`bytes_arg`）を持ったまま確保を続け、後で読み直す。`heap-safe` を外した構成は
    // 対象の中身を区間の終わりまで借りる（H1）ので、Miri でも確かめる（check-heap.sh の対象）。同じ文字列を二つの
    // 引数として持つ場合、バイト列の引数から `alloc_bytes_with` で結果を作る場合、`alloc_str_concat` も含める。
    #[test]
    fn held_arguments_survive_later_allocations_and_feed_new_values() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let text = ctx.alloc_str("持つ文字列", "test").unwrap();
            let bytes = ctx.alloc_bytes(&[1, 2, 3], "test").unwrap();
            let held = ctx.str_arg(text).unwrap();
            let held_bytes = ctx.bytes_arg(bytes).unwrap();
            for i in 0..64_u8 {
                ctx.alloc_str(&i.to_string(), "test").unwrap();
                ctx.alloc_bytes(&[i; 5], "test").unwrap();
                ctx.alloc_fields(FieldsKind::Ctor, 0, &[text, bytes])
                    .unwrap();
            }
            assert_eq!(&*held, "持つ文字列");
            assert_eq!(&*held_bytes, &[1, 2, 3]);
            let copied = ctx
                .alloc_bytes_with(CheckedLen::bytes(3, "test").unwrap(), |out| {
                    out.copy_from_slice(&held_bytes)
                })
                .unwrap();
            assert_eq!(ctx.bytes(copied), Some([1, 2, 3].as_slice()));
            let first = ctx.str_arg(text).unwrap();
            let second = ctx.str_arg(text).unwrap();
            let both = ctx.alloc_str_parts(&[&first, &second], "test").unwrap();
            assert_eq!(ctx.str(both), Some("持つ文字列持つ文字列"));
            let joined = ctx.alloc_str_concat(text, both, "test").unwrap().unwrap();
            assert_eq!(ctx.str(joined), Some("持つ文字列持つ文字列持つ文字列"));
            assert!(
                ctx.alloc_str_concat(Value::Int(1), text, "test")
                    .unwrap()
                    .is_none()
            );
            assert!(ctx.alloc_str_concat(text, bytes, "test").unwrap().is_none());
            assert_eq!(
                (&*held, &*first, &*second),
                ("持つ文字列", "持つ文字列", "持つ文字列")
            );
        });
        assert!(heap.take_fault().is_none());
    }

    #[derive(Debug, Default)]
    struct Grown(Vec<u8>);
    impl Trace for Grown {
        fn trace(&self, _t: &mut Tracer<'_>) {}
    }
    impl HostData for Grown {
        fn heap_bytes(&self) -> usize {
            self.0.capacity()
        }
    }

    // Host の値を書き換えて別の領域が増えると、確保の数を増やさずに増えた量だけを数え直す。書き換えた後に
    // 確保しても、Host の中身と文字列の引数を読み直せる（Miri でも確かめる）。
    #[test]
    fn host_growth_is_recharged_and_read_back_after_allocation() {
        let mut heap = Heap::new(HeapConfig::default());
        let host = heap.epoch(|ctx| {
            let host = ctx.alloc_host(Grown::default());
            ctx.new_slot(host)
        });
        let before = heap.stats();
        let grown = heap.epoch(|ctx| {
            let host = ctx.load(&host);
            let text = ctx.alloc_str("grown host", "test").unwrap();
            let held = ctx.str_arg(text).unwrap();
            let grown = ctx
                .host_mut::<Grown, _>(host, |data, _| {
                    data.0.extend_from_slice(held.as_bytes());
                    data.0.capacity()
                })
                .unwrap();
            ctx.alloc_str("after", "test").unwrap();
            assert_eq!(
                ctx.host::<Grown>(host).map(|data| data.0.as_slice()),
                Some(b"grown host".as_slice())
            );
            assert_eq!(&*held, "grown host");
            u64::try_from(grown).unwrap()
        });
        let after = heap.stats();
        // 二つの文字列の量は、別のヒープで同じ長さの文字列を確保して測る。
        let mut other = Heap::new(HeapConfig::default());
        other.epoch(|ctx| {
            ctx.alloc_str("0123456789", "test").unwrap();
            ctx.alloc_str("01234", "test").unwrap();
        });
        let strings = other.stats().allocated_bytes;
        assert_eq!(after.allocations, before.allocations + 2);
        assert_eq!(
            after.allocated_bytes,
            before.allocated_bytes + strings + grown
        );
        assert!(heap.take_fault().is_none());
        heap.epoch(|ctx| ctx.discard(host));
    }

    #[test]
    fn host_mutation_uses_slot_ops_and_checks_rust_types() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let value = string(ctx, "host slot");
            let host = ctx.alloc_host(Data::default());
            assert!(ctx.host::<Other>(host).is_none());
            assert!(
                ctx.host_mut::<Other, _>(host, |_, _| panic!("wrong type"))
                    .is_none()
            );
            assert!(ctx.host::<Data>(Value::Unit).is_none());
            assert!(
                ctx.host_mut::<Data, _>(Value::Unit, |_, _| panic!("wrong kind"))
                    .is_none()
            );
            assert_eq!(
                ctx.host_mut::<Data, _>(host, |data, ops| {
                    let mut src = ops.new_slot(value);
                    let mut dst = ops.new_slot(Value::Int(9));
                    ops.move_slot(&mut dst, &mut src);
                    assert!(src.is_immediate());
                    assert!(matches!(ops.load(&src), Value::Unit));
                    assert!(!dst.is_immediate());
                    let taken = ops.take(&mut dst);
                    assert!(dst.is_immediate());
                    ops.store(&mut dst, taken);
                    ops.clear(&mut dst);
                    assert!(matches!(ops.load(&dst), Value::Unit));
                    ops.store(&mut dst, value);
                    ops.discard(Some(ops.new_slot(value)));
                    data.slots.push(dst);
                    data.number = 12;
                    data.number
                }),
                Some(12)
            );
            let data = ctx.host::<Data>(host).unwrap();
            assert_eq!(data.number, 12);
            assert_eq!(
                ctx.values.core.str(ctx.load(&data.slots[0])),
                Some("host slot")
            );
        });
        assert!(heap.take_fault().is_none());
    }

    #[test]
    fn discard_notifies_each_owned_object_reference_once() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let value = ctx.alloc_cell(Value::Unit);
            let before = ctx.values.core.notification_counts();
            let slots = vec![
                ctx.new_slot(value),
                ctx.new_slot(value),
                ctx.new_slot(Value::Int(1)),
            ];
            ctx.discard(slots);
            let slot = ctx.new_slot(value);
            ctx.discard(Some(slot));
            let owned = Owned {
                slots: vec![ctx.new_slot(value)],
                extra: Some(ctx.new_slot(value)),
            };
            ctx.discard(owned);
            assert_eq!(
                ctx.values.core.notification_counts(),
                (before.0 + 5, before.1 + 5)
            );
            let mut src = ctx.new_slot(value);
            let mut dst = ctx.new_slot(value);
            let before = ctx.values.core.notification_counts();
            ctx.move_slot(&mut dst, &mut src);
            assert_eq!(
                ctx.values.core.notification_counts(),
                (before.0, before.1 + 1)
            );
            ctx.clear(&mut dst);
        });
    }

    #[derive(Clone, Copy, Debug)]
    enum Operation {
        Load,
        Store,
        Clear,
        Take,
        Discard,
        MoveSource,
        MoveDestination,
        Collect,
        Verify,
        RootGet,
        RootTruncate,
    }

    #[test]
    fn foreign_slots_are_rejected_before_reading_or_notifying_their_heap() {
        let mut a = Heap::new(HeapConfig::default());
        let ids = a.epoch(|ctx| {
            let _ = ctx.alloc_cell(Value::Int(7));
            ctx.values.core.object_ids()
        });
        for operation in [
            Operation::Load,
            Operation::Store,
            Operation::Clear,
            Operation::Take,
            Operation::Discard,
            Operation::MoveSource,
            Operation::MoveDestination,
            Operation::Collect,
            Operation::Verify,
            Operation::RootGet,
            Operation::RootTruncate,
        ] {
            // 各行で本物の元ヒープと対象を使い、番号違反以外の理由では拒否させない。
            let mut foreign = a.epoch(|ctx| {
                let epoch = ctx.values.epoch;
                let value = ctx.values.core.alloc_cell(epoch, Value::Int(7)).unwrap();
                ctx.new_slot(value)
            });
            let mut roots = RootStack::new();
            if matches!(operation, Operation::RootGet | Operation::RootTruncate) {
                a.epoch(|ctx| {
                    let value = ctx.alloc_cell(Value::Int(7));
                    roots.push(ctx, value);
                });
            }
            let before_ids = a.object_ids();
            let before_counts = a.core.notification_counts();
            let mut b = Heap::new(HeapConfig::default());
            match operation {
                Operation::Collect => b.collect(&foreign),
                Operation::Verify => {
                    let result = b.verify(&foreign);
                    #[cfg(feature = "heap-verify")]
                    assert_eq!(result.unwrap_err().kind, HeapFaultKind::ForeignHeap);
                    #[cfg(not(feature = "heap-verify"))]
                    {
                        assert!(result.is_ok());
                        b.collect(&foreign);
                    }
                }
                Operation::Load
                | Operation::Store
                | Operation::Clear
                | Operation::Take
                | Operation::Discard
                | Operation::MoveSource
                | Operation::MoveDestination
                | Operation::RootGet
                | Operation::RootTruncate => b.epoch(|ctx| match operation {
                    Operation::Load => assert!(matches!(ctx.load(&foreign), Value::Unit)),
                    Operation::Store => {
                        ctx.store(&mut foreign, Value::Int(1));
                        assert_eq!(ctx.load(&foreign).as_int(), Some(1));
                    }
                    Operation::Clear => {
                        ctx.clear(&mut foreign);
                        assert!(foreign.is_immediate());
                    }
                    Operation::Take => {
                        assert!(matches!(ctx.take(&mut foreign), Value::Unit));
                        assert!(foreign.is_immediate());
                    }
                    Operation::Discard => ctx.discard(std::mem::take(&mut foreign)),
                    Operation::MoveSource => {
                        let mut dst = Slot::default();
                        ctx.move_slot(&mut dst, &mut foreign);
                        assert!(matches!(ctx.load(&dst), Value::Unit));
                        assert!(foreign.is_immediate());
                    }
                    Operation::MoveDestination => {
                        let mut src = ctx.new_slot(Value::Int(8));
                        ctx.move_slot(&mut foreign, &mut src);
                        assert_eq!(ctx.load(&foreign).as_int(), Some(8));
                        assert!(src.is_immediate());
                    }
                    Operation::RootGet | Operation::RootTruncate => {
                        if matches!(operation, Operation::RootGet) {
                            assert!(matches!(roots.get(ctx, RootIdx(0)), Some(Value::Unit)));
                        } else {
                            roots.truncate(ctx, 0);
                            assert!(roots.is_empty());
                        }
                    }
                    Operation::Collect | Operation::Verify => unreachable!(),
                }),
            }
            assert_eq!(
                b.take_fault().unwrap().kind,
                HeapFaultKind::ForeignHeap,
                "{operation:?}"
            );
            assert!(b.take_fault().is_none());
            assert_eq!(b.core.notification_counts(), (0, 0), "{operation:?}");
            assert_eq!(a.object_ids(), before_ids);
            assert_eq!(a.core.notification_counts(), before_counts);
        }
        assert!(a.object_ids().starts_with(&ids));
        assert!(a.take_fault().is_none());
    }

    #[test]
    fn collection_preserves_rooted_contents_and_counts_one_collection() {
        for stress in [false, true] {
            let config = HeapConfig {
                stress,
                ..HeapConfig::default()
            };
            let mut heap = Heap::new(config);
            assert_eq!(heap.config().stress, stress || cfg!(feature = "gc-stress"));
            let mut roots = RootStack::new();
            let index = heap.epoch(|ctx| {
                let rooted = string(ctx, "rooted");
                roots.push(ctx, rooted)
            });
            let before = heap.stats();
            if stress || cfg!(feature = "gc-stress") {
                assert!(heap.collect_requested());
                heap.epoch(|ctx| {
                    assert!(ctx.collect_requested());
                    assert!(ctx.take_collect_signal());
                    assert!(!ctx.take_collect_signal());
                });
            }
            heap.collect(&roots);
            assert_eq!(heap.stats().collections, before.collections + 1);
            assert_eq!(heap.stats().roots_traced, before.roots_traced + 1);
            assert!(heap.stats().peak_heap_bytes >= heap.stats().live_bytes);
            heap.epoch(|ctx| {
                assert_eq!(
                    ctx.values.core.str(roots.get(ctx, index).unwrap()),
                    Some("rooted")
                );
                roots.truncate(ctx, 0);
            });
            assert!(heap.take_fault().is_none());
        }
    }

    #[cfg(feature = "heap-verify")]
    #[test]
    fn freed_generation_is_rejected_without_reading_released_memory() {
        let mut heap = Heap::new(HeapConfig::default());
        let saved = heap.epoch(|ctx| {
            let stale = string(ctx, "stale");
            ctx.new_slot(stale)
        });
        heap.free_object(saved.raw().0.as_obj().unwrap()).unwrap();
        heap.epoch(|ctx| assert!(matches!(ctx.load(&saved), Value::Unit)));
        assert_eq!(
            heap.take_fault().unwrap().kind,
            HeapFaultKind::StaleReference
        );
        assert_eq!(
            heap.verify(&saved).unwrap_err().kind,
            HeapFaultKind::ReachableFreed
        );
        heap.epoch(|ctx| {
            let host = ctx.alloc_host(Data::default());
            ctx.host_mut::<Data, _>(host, |_, ops| {
                assert!(matches!(ops.load(&saved), Value::Unit))
            })
            .unwrap();
        });
        assert_eq!(
            heap.take_fault().unwrap().kind,
            HeapFaultKind::StaleReference
        );
    }
}

#[cfg(test)]
mod r04_tests {
    // 作成時の関門: 公開層で H1・H6 と再利用の契約を確かめる。
    // 方式への通知や値の読み書きのテストだけでは、候補の重複・
    // 循環の残留・再利用の契約違反を捕まえないため、ここで確かめる。
    // 期待する到達集合は操作とともに作る独立のグラフから求める。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]
    use super::super::trace::Tracer;
    use super::*;
    use std::cell::Cell;
    use std::collections::{BTreeMap, BTreeSet};
    use std::rc::Rc;

    #[test]
    fn r04_candidates_survive_resaving_and_free_exactly_once() {
        let mut heap = Heap::new(HeapConfig::default());
        let mut roots = Vec::new();
        heap.epoch(|ctx| {
            ctx.alloc_str("temporary", "test").unwrap();
            let again = ctx.alloc_str("discard twice", "test").unwrap();
            let mut slot = ctx.new_slot(again);
            ctx.clear(&mut slot);
            ctx.store(&mut slot, again);
            ctx.clear(&mut slot);
            assert_eq!(ctx.str(again), Some("discard twice"));
            let saved = ctx.alloc_str("saved", "test").unwrap();
            ctx.store(&mut slot, saved);
            let saved = ctx.take(&mut slot);
            assert_eq!(ctx.str(saved), Some("saved"));
            ctx.store(&mut slot, saved);
            roots.push(slot);
        });
        let before = heap.stats().frees;
        heap.collect(&roots);
        assert_eq!(heap.stats().frees - before, 2);
        heap.epoch(|ctx| {
            assert_eq!(ctx.str(ctx.load(&roots[0])), Some("saved"));
            ctx.discard(std::mem::take(&mut roots));
        });
        heap.collect(&roots);
        assert_eq!(heap.stats().frees - before, 3);
        assert!(heap.take_fault().is_none());
    }

    #[test]
    fn r04_reuse_checks_contract_and_returns_none_without_mutation() {
        for reuse in [false, true] {
            let mut heap = Heap::new(HeapConfig {
                reuse,
                ..HeapConfig::default()
            });
            let mut roots = Vec::new();
            heap.epoch(|ctx| {
                for bad in [
                    Value::Int(1),
                    ctx.alloc_str("wrong", "test").unwrap(),
                    ctx.alloc_fields(FieldsKind::Func, 0, &[Value::Int(1)])
                        .unwrap(),
                ] {
                    assert!(matches!(
                        ctx.reuse_ctor(bad, 2, &[Value::Int(2)]),
                        Err(Stop::Internal(_))
                    ));
                }
                let ctor = ctx
                    .alloc_fields(FieldsKind::Ctor, 1, &[Value::Int(10)])
                    .unwrap();
                assert!(matches!(
                    ctx.reuse_ctor(ctor, 2, &[]),
                    Err(Stop::Internal(_))
                ));
                assert_eq!(ctx.fields_header(ctor), Some((FieldsKind::Ctor, 1)));
                let mut a = ctx.new_slot(ctor);
                let b = ctx.new_slot(ctor);
                let candidate = ctx.take(&mut a);
                let arg = ctx.load(&b);
                assert!(ctx.reuse_ctor(candidate, 2, &[arg]).unwrap().is_none());
                assert_eq!(ctx.field(candidate, 0).unwrap().as_int(), Some(10));
                ctx.discard(b);
                assert!(
                    ctx.reuse_ctor(candidate, 2, &[Value::Int(20)])
                        .unwrap()
                        .is_none()
                );
                assert_eq!(ctx.fields_header(candidate), Some((FieldsKind::Ctor, 1)));
                assert_eq!(ctx.field(candidate, 0).unwrap().as_int(), Some(10));
                roots.push(ctx.new_slot(candidate));
                // 根に保存しない候補も変更されず、次の安全点で回収される。
                let unsaved = ctx.alloc_fields(FieldsKind::Ctor, 3, &[]).unwrap();
                assert!(ctx.reuse_ctor(unsaved, 4, &[]).unwrap().is_none());
                assert_eq!(ctx.fields_header(unsaved), Some((FieldsKind::Ctor, 3)));
            });
            let before = heap.stats().frees;
            heap.collect(&roots);
            assert_eq!(heap.stats().frees - before, 3);
            assert_eq!(heap.object_ids().len(), 1);
            heap.epoch(|ctx| {
                let value = ctx.load(&roots[0]);
                assert_eq!(ctx.fields_header(value), Some((FieldsKind::Ctor, 1)));
                assert_eq!(ctx.field(value, 0).unwrap().as_int(), Some(10));
                ctx.discard(std::mem::take(&mut roots));
            });
            heap.collect(&roots);
            assert_eq!(heap.stats().frees - before, 4);
            assert!(heap.take_fault().is_none());
        }
    }

    #[test]
    #[cfg_attr(
        not(miri),
        ignore = "long: 大きさで確かめるテスト。全体の検査（scripts/check.sh --full）で走らせる"
    )]
    fn r04_million_linked_and_nested_objects_free_without_recursion() {
        // Miri は解放の連鎖の安全性を小さな構造で調べ、百万の深さは通常実行に残す。
        let depth = if cfg!(miri) { 64 } else { 1_000_000 };
        for linked in [true, false] {
            let mut heap = Heap::new(HeapConfig::default());
            let mut roots = Vec::new();
            heap.epoch(|ctx| {
                let mut value = Value::Unit;
                for i in 0..depth {
                    value = if linked {
                        ctx.alloc_fields(FieldsKind::Ctor, 0, &[Value::Int(i), value])
                    } else {
                        ctx.alloc_fields(FieldsKind::Ctor, 0, &[value])
                    }
                    .unwrap();
                }
                roots.push(ctx.new_slot(value));
            });
            heap.collect(&roots);
            assert_eq!(heap.stats().frees, 0);
            heap.epoch(|ctx| ctx.discard(std::mem::take(&mut roots)));
            let before = heap.stats().frees;
            heap.collect(&roots);
            assert_eq!(heap.stats().frees - before, u64::try_from(depth).unwrap());
            assert!(heap.object_ids().is_empty());
            assert!(heap.take_fault().is_none());
        }
    }

    #[derive(Debug)]
    struct Host {
        slot: Slot,
        drops: Rc<Cell<u32>>,
    }
    impl Trace for Host {
        fn trace(&self, t: &mut Tracer<'_>) {
            t.slot(&self.slot);
        }
    }
    impl HostData for Host {}
    impl Drop for Host {
        fn drop(&mut self) {
            self.drops.set(self.drops.get() + 1);
        }
    }
    #[test]
    fn r04_shared_substructure_and_host_edges_remain_until_last_owner() {
        let mut heap = Heap::new(HeapConfig::default());
        let mut roots = Vec::new();
        let drops = Rc::new(Cell::new(0));
        heap.epoch(|ctx| {
            let shared = ctx.alloc_str("shared", "test").unwrap();
            let slot = ctx.new_slot(shared);
            let host = ctx.alloc_host(Host {
                slot,
                drops: Rc::clone(&drops),
            });
            let ctor = ctx.alloc_fields(FieldsKind::Ctor, 0, &[shared]).unwrap();
            roots.push(ctx.new_slot(host));
            roots.push(ctx.new_slot(ctor));
        });
        heap.collect(&roots);
        heap.epoch(|ctx| ctx.discard(roots.pop().unwrap()));
        heap.collect(&roots);
        assert_eq!(heap.stats().frees, 1);
        heap.epoch(|ctx| {
            let host = ctx.load(&roots[0]);
            assert_eq!(
                ctx.str(ctx.load(&ctx.host::<Host>(host).unwrap().slot)),
                Some("shared")
            );
            ctx.discard(std::mem::take(&mut roots));
        });
        heap.collect(&roots);
        assert_eq!(heap.stats().frees, 3);
        assert_eq!(drops.get(), 1);
        assert!(heap.take_fault().is_none());
    }

    #[test]
    fn r04_cell_cycles_remain_reachable_then_free_with_exact_statistics() {
        let long = if cfg!(miri) { 100 } else { 100_000 };
        // 自己循環、二つのセル、セルと並びが交互の長い循環。
        for (len, fields) in [(1, false), (2, false), (long, true)] {
            let mut heap = Heap::new(HeapConfig {
                stress: true,
                ..HeapConfig::default()
            });
            let mut roots = Vec::new();
            heap.epoch(|ctx| {
                let first = ctx.alloc_cell(Value::Unit);
                let mut previous = first;
                for _ in 1..len {
                    let next = ctx.alloc_cell(Value::Unit);
                    let edge = if fields {
                        ctx.alloc_fields(FieldsKind::Ctor, 0, &[next]).unwrap()
                    } else {
                        next
                    };
                    ctx.cell_set(previous, edge).unwrap();
                    previous = next;
                }
                let edge = if fields {
                    ctx.alloc_fields(FieldsKind::Ctor, 0, &[first]).unwrap()
                } else {
                    first
                };
                ctx.cell_set(previous, edge).unwrap();
                roots.push(ctx.new_slot(first));
            });
            let before = heap.stats();
            heap.collect(&roots);
            assert_eq!(heap.stats().frees, before.frees);
            assert_eq!(heap.stats().live_bytes, before.allocated_bytes);
            heap.epoch(|ctx| {
                assert_eq!(ctx.cell_version(ctx.load(&roots[0])), Some(1));
                ctx.discard(std::mem::take(&mut roots));
            });
            heap.collect(&roots);
            assert_eq!(
                heap.stats().frees - before.frees,
                u64::try_from(len * if fields { 2 } else { 1 }).unwrap()
            );
            assert_eq!(heap.stats().live_bytes, 0);
            assert!(heap.object_ids().is_empty());
            assert_eq!(heap.verify(&roots), Ok(()));
            assert!(heap.take_fault().is_none());
        }
    }

    #[test]
    fn r04_reachable_sets_match_an_independent_graph() {
        let mut heap = Heap::new(HeapConfig {
            stress: true,
            ..HeapConfig::default()
        });
        let mut roots = Vec::new();
        let mut graph = BTreeMap::<ObjId, Vec<ObjId>>::new();
        let ids = heap.epoch(|ctx| {
            let shared = ctx.alloc_str("shared", "test").unwrap();
            let a = ctx.alloc_cell(shared);
            let b = ctx.alloc_cell(Value::Unit);
            let node = ctx
                .alloc_fields(FieldsKind::Ctor, 0, &[a, shared, a])
                .unwrap();
            let outside = ctx.alloc_fields(FieldsKind::Ctor, 0, &[shared]).unwrap();
            let ids: Vec<_> = [shared, a, b, node, outside]
                .into_iter()
                .map(|v| ctx.object_id(v).unwrap())
                .collect();
            graph.insert(ids[0], vec![]);
            graph.insert(ids[1], vec![ids[0]]);
            graph.insert(ids[2], vec![]);
            graph.insert(ids[3], vec![ids[1], ids[0], ids[1]]);
            graph.insert(ids[4], vec![ids[0]]);
            roots.extend([
                ctx.new_slot(a),
                ctx.new_slot(b),
                ctx.new_slot(node),
                ctx.new_slot(outside),
            ]);
            ids
        });
        for phase in 0..4 {
            heap.epoch(|ctx| {
                if phase == 0 {
                    let a = ctx.load(&roots[0]);
                    let b = ctx.load(&roots[1]);
                    let node = ctx.load(&roots[2]);
                    ctx.cell_set(a, b).unwrap();
                    ctx.cell_set(b, node).unwrap();
                    graph.insert(ids[1], vec![ids[2]]);
                    graph.insert(ids[2], vec![ids[3]]);
                    ctx.clear(&mut roots[0]);
                    ctx.clear(&mut roots[1]);
                } else if phase == 1 {
                    ctx.clear(&mut roots[2]);
                } else if phase == 2 {
                    ctx.clear(&mut roots[3]);
                }
            });
            let mut work = if phase == 0 {
                vec![ids[3], ids[4]]
            } else if phase == 1 {
                vec![ids[4]]
            } else {
                vec![]
            };
            let mut expected = BTreeSet::new();
            while let Some(id) = work.pop() {
                if expected.insert(id) {
                    work.extend(&graph[&id]);
                }
            }
            heap.collect(&roots);
            assert_eq!(
                heap.object_ids().into_iter().collect::<BTreeSet<_>>(),
                expected
            );
            assert!(heap.take_fault().is_none());
        }
    }
}
