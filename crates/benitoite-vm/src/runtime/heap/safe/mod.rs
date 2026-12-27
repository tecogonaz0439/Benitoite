//! `unsafe` を書かないヒープの内部の層（機能 `heap-safe`。設計書 02-09「Memory management」）。
//! 今の内部の層（`core.rs`）と同じ関数を、世代付きの添字の表（`arena.rs`）の上に書く。
//! 守る不変条件: `runtime::heap` の先頭の一覧の H1〜H12。次の項目は、借用の規則と世代の照合が守る。
//!
//! H1・H2: 対象を取り除くのは `&mut HeapCore` を取る `collect` と試験の `free_object` だけである。区間の文脈は
//!   `HeapCore` を可変で借り、回収の機能を持たない。対象は区間の中で解放しない。中身への共有の参照は、
//!   表を変える次の可変の借用（確保）より前に使い終わる（`arena.rs` の S1）。
//! H4・H5: 呼び出す側の契約のままだが、破っても未定義の動作にならない。古い添字は世代の照合で必ず見つけ、
//!   `HeapFaultKind::StaleReference` を記録して `None`（`Slot` の読み出しは `Value::Unit`）を返す。
//!   対象の中の子（`field`・`cell_get`）も、返す前に照合する。`Slot` の移動（`slot_move_slot`）は対象を読まないので
//!   照合せず、移した先の読み出しか回収の印付けで見つける。
//! H9: ヒープの番号は一度だけ払い出し、一周させない（`issue_heap_no`）。尽きたらそのヒープを誤りの状態にし、
//!   確保と `Slot` の読み出しを断る。番号が一周すると、どのヒープも最初の対象が同じ添字と世代を持つので、
//!   破棄したヒープの古い `Slot` が新しいヒープの対象を指してしまう。
//! H7・H8: Host の Rust の値は `HeapCore` と別の `HostStore` に置く。共有の参照は `&HostStore`、
//!   可変の参照は `&mut HostStore` からだけ作る。`NoGcCtx` が `&mut HostStore` を持ち、`host_mut` の閉包へ渡す
//!   `SlotOps`・`ValueCtx` は `HostStore` を持たない。`ObjRef` は `PhantomData<*const ()>` で `Send` でない。
//! H12: 文字列の中身は `Box<str>` に置く。`alloc_str_owned` は検査済みの `String` を受け取る。
//! O9: 生存対象の課金の合計は `current_bytes` と等しい。`commit`・`free_inner`・`recharge_host` だけが揃えて直す。
//! 量の計算は今の内部の層と同じ式（頭 32 バイト、16 バイトへの切り上げ、大きさ別の区分）で行う。

#![forbid(unsafe_code)]

mod arena;
mod collect;
#[cfg(test)]
mod tests;

use std::alloc::Layout;
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicU32, Ordering};

use super::slot::{HeapNo, Slot};
use super::stats::{HeapConfig, HeapFault, HeapFaultKind, HeapStats};
use super::trace::Trace;
use super::trigger::Trigger;
use super::value::{Epoch, FieldsKind, HostData, ObjId, ObjKind, ObjRef, OpaqueData, Value};
use crate::runtime::Stop;
use arena::Arena;
pub(super) use arena::ObjAddr;
use benitoite_core::base::Decimal;

// Heap::new が呼ぶ内部の初期化だけが増やす（設計書 02-09「Memory management」）。
static NEXT_HEAP_NO: AtomicU32 = AtomicU32::new(1);

/// 番号の尽きたヒープの番号。`issue_heap_no` は `u32::MAX` を払い出さないので、どの払い出した番号とも違う。
const EXHAUSTED_HEAP_NO: HeapNo = HeapNo(u32::MAX);

/// 古い参照（解放した対象を指す値）の不具合の説明の頭。VM の `Stop::Internal` の説明に残り、
/// ほかの内部の誤りと区別できる。
pub(crate) const STALE_REFERENCE_STOP: &str = "stale heap reference";

/// 計数器から番号を一つ払い出す。払い出した番号を二度と返さず、尽きたら `None` を返す（H9）。
fn issue_heap_no(counter: &AtomicU32) -> Option<HeapNo> {
    counter
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
        .ok()
        .map(HeapNo)
}

/// 今の内部の層の頭の大きさ。量の計算を今のヒープと揃えるために使う。
const HEADER_BYTES: usize = 32;
const ALIGN: usize = 16;
#[cfg(not(feature = "heap-per-object"))]
const SIZE_CLASSES: [usize; 14] = [
    32, 64, 96, 128, 192, 256, 384, 512, 768, 1024, 1536, 2048, 3072, 4096,
];

/// 区間の寿命を外した値だけを内部に保ち、書き込みは公開層の障壁を経由する（H6・H7）。
/// 量の計算で今の内部の層と同じ大きさになるよう、同じ欄の並びにする。
#[repr(C)]
pub(in crate::runtime::heap) struct CellPayload {
    pub(in crate::runtime::heap) value: Cell<Value<'static>>,
    pub(in crate::runtime::heap) version: Cell<u64>,
}

enum Payload {
    Str(Box<str>),
    Bytes(Box<[u8]>),
    Decimal(Decimal),
    Fields(Box<[Value<'static>]>),
    Cell(CellPayload),
    Opaque(Box<dyn OpaqueData>),
    /// `HostStore` の中の位置
    Host(ObjAddr),
    /// 1 欄なら別の箱を確保しない。種類・長さ・課金は他の欄列と同じ規則を使う。
    Field1(Value<'static>),
}

struct Object {
    kind: ObjKind,
    len: u32,
    tag: u32,
    serial: u64,
    charged: u64,
    payload: Payload,
}

impl Object {
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn fields_header(&self) -> Option<(FieldsKind, u32)> {
        if let ObjKind::Fields(kind) = self.kind {
            Some((kind, self.tag))
        } else {
            None
        }
    }
}

/// Host の対象の Rust の値の表（H7・H8）。`Heap` が持ち、区間の中では `NoGcCtx` が可変で借りる。
pub(in crate::runtime::heap) struct HostStore {
    hosts: Arena<Box<dyn HostData>>,
}

impl HostStore {
    pub(in crate::runtime::heap) fn new() -> Self {
        Self {
            hosts: Arena::new(),
        }
    }
}

#[cfg(test)]
#[derive(Default)]
struct Events {
    retained: Cell<u64>,
    released: Cell<u64>,
}

/// ヒープの状態。確保は `&mut HeapCore` から行う。`&self` から書く欄（古い参照の記録と、`Trigger` の回収と標本の知らせ）だけを内部の可変性で持つ。
pub(super) struct HeapCore {
    heap_no: HeapNo,
    config: HeapConfig,
    /// 回収の要求と割当ての標本の閾値（設計書 02-09「Memory management」「Profiler measurements」）
    mode: Trigger,
    #[cfg(test)]
    notifications: Events,
    objects: Arena<Object>,
    // 回収の間だけ取り出し、印と未処理の対象を消してから使い回す（collect.rs の M1）。
    marks: Vec<u64>,
    pending: Vec<ObjAddr>,
    next_serial: u64,
    stats: HeapStats,
    current_bytes: u64,
    /// 読み出し（`&self`）が古い参照を記録するので内部の可変性で持つ。
    fault: RefCell<Option<HeapFault>>,
    /// `fault` が不具合を持つか。命令ごとの確かめ（`take_fault_in_epoch`）が、借用を取らずに読むためのもの。
    /// `fault` を書く所（`record_fault`・`take_fault`・`take_recorded_fault`）だけが合わせて書く。
    faulted: Cell<bool>,
    /// ヒープの番号を払い出せなかった（H9）。確保と `Slot` の読み出しを断る。
    exhausted: bool,
}

/// `Tracer` が `Slot` を知らせる相手（印付け、検証器の数え上げ）。
pub(super) trait TraceSink {
    fn core(&self) -> &HeapCore;
    fn visit(&mut self, s: &Slot);
    fn foreign_slot(&mut self) {}
}

/// 確保の前に計算して確かめた数。`commit` だけが反映する（O9）。
struct Charge {
    charged: u64,
    current: u64,
    allocations: u64,
    allocated_bytes: u64,
    serial: u64,
    next_serial: u64,
}

impl HeapCore {
    pub(super) fn new(config: HeapConfig) -> Self {
        Self::with_heap_no(config, issue_heap_no(&NEXT_HEAP_NO))
    }

    fn with_heap_no(mut config: HeapConfig, heap_no: Option<HeapNo>) -> Self {
        config.stress |= cfg!(feature = "gc-stress");
        let core = Self {
            heap_no: heap_no.unwrap_or(EXHAUSTED_HEAP_NO),
            config,
            mode: Trigger::new(config),
            #[cfg(test)]
            notifications: Events::default(),
            objects: Arena::new(),
            marks: Vec::new(),
            pending: Vec::new(),
            next_serial: 1,
            stats: HeapStats::default(),
            current_bytes: 0,
            fault: RefCell::new(None),
            faulted: Cell::new(false),
            exhausted: heap_no.is_none(),
        };
        if core.exhausted {
            core.exhausted_fault();
        }
        core
    }

    #[cold]
    #[inline(never)]
    fn exhausted_fault(&self) {
        self.record_fault(
            HeapFaultKind::CorruptHeader,
            "heap number space is exhausted; the heap refuses allocation and slot reads",
        );
    }

    pub(super) fn config(&self) -> HeapConfig {
        self.config
    }
    pub(super) fn stats(&self) -> HeapStats {
        self.stats.clone()
    }

    /// 最初の不具合だけを残す。説明の頭に種類を書き、VM の `Stop::Internal` の説明からも古い参照を区別できるようにする。
    #[cold]
    #[inline(never)]
    pub(super) fn record_fault(&self, kind: HeapFaultKind, detail: &str) {
        let mut fault = self.fault.borrow_mut();
        if fault.is_none() {
            let head = match kind {
                HeapFaultKind::StaleReference | HeapFaultKind::ReachableFreed => {
                    STALE_REFERENCE_STOP
                }
                HeapFaultKind::ForeignHeap
                | HeapFaultKind::CorruptHeader
                | HeapFaultKind::CountMismatch => "heap fault",
            };
            *fault = Some(HeapFault {
                kind,
                detail: format!("{head} ({kind:?}): {detail}"),
            });
            self.faulted.set(true);
        }
    }

    #[cold]
    #[inline(never)]
    fn corrupt(&self, detail: &str) {
        self.record_fault(HeapFaultKind::CorruptHeader, detail);
    }

    pub(super) fn take_fault(&mut self) -> Option<HeapFault> {
        self.faulted.set(false);
        self.fault.get_mut().take()
    }

    /// 区間の中で不具合を取り出す。VM が命令の結果より先に調べ、停止の理由にした不具合を
    /// 区間の外で二度目の停止の理由にしないよう、取り出す。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn take_fault_in_epoch(&self) -> Option<HeapFault> {
        if !self.faulted.get() {
            return None;
        }
        self.take_recorded_fault()
    }

    #[cold]
    #[inline(never)]
    fn take_recorded_fault(&self) -> Option<HeapFault> {
        let fault = self.fault.borrow_mut().take();
        self.faulted.set(false);
        fault
    }

    pub(super) fn object_ids(&self) -> Vec<ObjId> {
        self.objects
            .iter()
            .map(|(_, object)| ObjId(object.serial))
            .collect()
    }

    /// 値が指す生きている対象。古い添字なら不具合を記録して `None` を返す（H4・H5）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn object(&self, value: Value<'_>) -> Option<&Object> {
        self.object_at(value.as_obj()?.addr())
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn object_at(&self, addr: ObjAddr) -> Option<&Object> {
        let found = self.objects.get(addr);
        if found.is_none() {
            self.stale();
        }
        found
    }

    #[cold]
    #[inline(never)]
    fn stale(&self) {
        self.record_fault(
            HeapFaultKind::StaleReference,
            "object is dead or its allocation generation differs",
        );
    }

    /// 対象を指す値が生きているか。古い添字なら不具合を記録する。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn live(&self, object: ObjRef<'_>) -> bool {
        let found = self.objects.get(object.addr()).is_some();
        if !found {
            self.stale();
        }
        found
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn kind(&self, value: Value<'_>) -> Option<ObjKind> {
        self.object(value).map(|object| object.kind)
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn object_id(&self, value: Value<'_>) -> Option<ObjId> {
        self.object(value).map(|object| ObjId(object.serial))
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn same_object(&self, a: Value<'_>, b: Value<'_>) -> bool {
        let a = a.as_obj().filter(|object| self.live(*object));
        let b = b.as_obj().filter(|object| self.live(*object));
        match (a, b) {
            (Some(a), Some(b)) => a.addr() == b.addr(),
            (Some(_), None) | (None, Some(_)) | (None, None) => false,
        }
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn fields_header(&self, value: Value<'_>) -> Option<(FieldsKind, u32)> {
        self.object(value)?.fields_header()
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn len(&self, value: Value<'_>) -> Option<u32> {
        self.object(value).map(|object| object.len)
    }

    /// 量の計算と回収の記録の更新を、確保の前に確かめる（O9）。
    fn charge(&self, kind: ObjKind, len: u32, external: usize) -> Result<Charge, Stop> {
        if self.exhausted {
            self.exhausted_fault();
            return Err(Stop::Internal(
                "heap number space is exhausted; allocation refused".into(),
            ));
        }
        let capacity = charged_capacity(kind, len)?;
        let charged = capacity
            .checked_add(external)
            .and_then(|n| u64::try_from(n).ok())
            .ok_or_else(size_overflow)?;
        let current = self
            .current_bytes
            .checked_add(charged)
            .ok_or_else(size_overflow)?;
        let stats = &self.stats;
        let allocations = stats.allocations.checked_add(1).ok_or_else(size_overflow)?;
        let allocated_bytes = stats
            .allocated_bytes
            .checked_add(charged)
            .ok_or_else(size_overflow)?;
        let serial = self.next_serial;
        let next_serial = serial.checked_add(1).ok_or_else(size_overflow)?;
        if !self.objects.can_insert() {
            return Err(size_overflow());
        }
        Ok(Charge {
            charged,
            current,
            allocations,
            allocated_bytes,
            serial,
            next_serial,
        })
    }

    fn commit<'e>(
        &mut self,
        _epoch: Epoch<'e>,
        charge: Charge,
        kind: ObjKind,
        len: u32,
        tag: u32,
        payload: Payload,
    ) -> Result<Value<'e>, Stop> {
        let object = Object {
            kind,
            len,
            tag,
            serial: charge.serial,
            charged: charge.charged,
            payload,
        };
        let addr = self.objects.insert(object).map_err(|_| size_overflow())?;
        self.next_serial = charge.next_serial;
        let stats = &mut self.stats;
        stats.allocations = charge.allocations;
        stats.allocated_bytes = charge.allocated_bytes;
        stats.peak_heap_bytes = stats.peak_heap_bytes.max(charge.current);
        self.current_bytes = charge.current;
        self.mode.allocated(charge.charged);
        Ok(Value::Obj(ObjRef::from_addr(addr)))
    }

    fn allocate<'e>(
        &mut self,
        epoch: Epoch<'e>,
        kind: ObjKind,
        len: u32,
        external: usize,
        payload: Payload,
    ) -> Result<Value<'e>, Stop> {
        let charge = self.charge(kind, len, external)?;
        self.commit(epoch, charge, kind, len, 0, payload)
    }

    pub(super) fn alloc_str<'e>(
        &mut self,
        epoch: Epoch<'e>,
        text: &str,
    ) -> Result<Value<'e>, Stop> {
        let len = u32::try_from(text.len()).map_err(|_| size_overflow())?;
        self.allocate(epoch, ObjKind::Str, len, 0, Payload::Str(Box::from(text)))
    }
    /// 容量が余ると `into_boxed_str` で縮小が必要になるため、その場合は従来どおり写す。
    /// 課金にはどちらも文字列のバイト長を使う（設計書 02-09「Memory management」）。
    // 容量が余るときは呼び出し元から直接 alloc_str に渡す。
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn alloc_str_owned<'e>(
        &mut self,
        epoch: Epoch<'e>,
        text: String,
    ) -> Result<Value<'e>, Stop> {
        if text.len() != text.capacity() {
            return self.alloc_str(epoch, &text);
        }
        let len = u32::try_from(text.len()).map_err(|_| size_overflow())?;
        self.allocate(
            epoch,
            ObjKind::Str,
            len,
            0,
            Payload::Str(text.into_boxed_str()),
        )
    }
    pub(super) fn alloc_str_parts<'e>(
        &mut self,
        epoch: Epoch<'e>,
        len: u32,
        parts: &[&str],
    ) -> Result<Value<'e>, Stop> {
        let size = usize::try_from(len).map_err(|_| size_overflow())?;
        let total = parts
            .iter()
            .try_fold(0_usize, |sum, s| sum.checked_add(s.len()));
        if total != Some(size) {
            return Err(Stop::Internal("string parts length mismatch".into()));
        }
        let charge = self.charge(ObjKind::Str, len, 0)?;
        let mut text = String::with_capacity(size);
        for part in parts {
            text.push_str(part);
        }
        self.commit(
            epoch,
            charge,
            ObjKind::Str,
            len,
            0,
            Payload::Str(text.into_boxed_str()),
        )
    }
    /// 二つの文字列の対象をつないだ文字列を作る。`a` が文字列でなければ `b` を読まずに `Ok(None)` を返す。
    /// 二つの対象は一度ずつだけ探し、表を読む共有の借用は表に書く（`commit`）前に終える。
    /// `check_len` は二つの長さから合計の長さを確かめる（上限を超えれば `Err`。確保の数は増えない）。
    pub(super) fn alloc_str_concat<'e>(
        &mut self,
        epoch: Epoch<'e>,
        a: Value<'e>,
        b: Value<'e>,
        check_len: impl FnOnce(usize, usize) -> Result<u32, Stop>,
    ) -> Result<Option<Value<'e>>, Stop> {
        let (charge, len, text) = {
            let Some(x) = self.str(a) else {
                return Ok(None);
            };
            let Some(y) = self.str(b) else {
                return Ok(None);
            };
            let len = check_len(x.len(), y.len())?;
            let size = usize::try_from(len).map_err(|_| size_overflow())?;
            if x.len().checked_add(y.len()) != Some(size) {
                return Err(Stop::Internal("string parts length mismatch".into()));
            }
            let charge = self.charge(ObjKind::Str, len, 0)?;
            let mut text = String::with_capacity(size);
            text.push_str(x);
            text.push_str(y);
            (charge, len, text)
        };
        self.commit(
            epoch,
            charge,
            ObjKind::Str,
            len,
            0,
            Payload::Str(text.into_boxed_str()),
        )
        .map(Some)
    }
    /// 文字列の対象 `source` の `range` の部分を新しい文字列の対象にする。範囲が無いか、両端が文字の境目でなければ
    /// 確保せずに `Ok(None)`。元は一度だけ探し、表を読む共有の借用は、部分を写した後、表に書く（`commit`）前に終える。
    /// `check_len` は部分の長さを確かめる（上限を超えれば `Err`。確保の数は増えない）。
    pub(super) fn alloc_str_slice<'e>(
        &mut self,
        epoch: Epoch<'e>,
        source: Value<'e>,
        range: std::ops::Range<usize>,
        check_len: impl FnOnce(usize) -> Result<u32, Stop>,
    ) -> Result<Option<Value<'e>>, Stop> {
        let (charge, len, part) = {
            let Some(text) = self.str(source) else {
                return Err(Stop::Internal("string slice source is not String".into()));
            };
            let Some(part) = text.get(range) else {
                return Ok(None);
            };
            let len = check_len(part.len())?;
            if usize::try_from(len).ok() != Some(part.len()) {
                return Err(Stop::Internal("string slice length mismatch".into()));
            }
            let charge = self.charge(ObjKind::Str, len, 0)?;
            (charge, len, Box::<str>::from(part))
        };
        self.commit(epoch, charge, ObjKind::Str, len, 0, Payload::Str(part))
            .map(Some)
    }
    pub(super) fn alloc_str_space_padded<'e>(
        &mut self,
        epoch: Epoch<'e>,
        len: u32,
        before: usize,
        s: &str,
        after: usize,
    ) -> Result<Value<'e>, Stop> {
        let size = usize::try_from(len).map_err(|_| size_overflow())?;
        let text_end = before.checked_add(s.len()).ok_or_else(size_overflow)?;
        if text_end.checked_add(after) != Some(size) {
            return Err(Stop::Internal("padded string length mismatch".into()));
        }
        let charge = self.charge(ObjKind::Str, len, 0)?;
        let mut text = String::with_capacity(size);
        text.extend(std::iter::repeat_n(' ', before));
        text.push_str(s);
        text.extend(std::iter::repeat_n(' ', after));
        self.commit(
            epoch,
            charge,
            ObjKind::Str,
            len,
            0,
            Payload::Str(text.into_boxed_str()),
        )
    }
    pub(super) fn alloc_bytes_with<'e>(
        &mut self,
        epoch: Epoch<'e>,
        len: u32,
        fill: impl FnOnce(&mut [u8]),
    ) -> Result<Value<'e>, Stop> {
        let size = usize::try_from(len).map_err(|_| size_overflow())?;
        // 確保できるかを先に確かめ、一時の領域へ書かせてから表に入れる。公開の層の `alloc_bytes_with` は
        // 文脈を可変で借りるので、fill の中で同じヒープに確保できない。量の計算は fill の前後で変わらない。
        let charge = self.charge(ObjKind::Bytes, len, 0)?;
        let mut bytes = vec![0_u8; size];
        fill(&mut bytes);
        self.commit(
            epoch,
            charge,
            ObjKind::Bytes,
            len,
            0,
            Payload::Bytes(bytes.into_boxed_slice()),
        )
    }
    /// バイト列の対象 `source` の `range` の部分を新しいバイト列の対象にする。範囲が無ければ確保せずに `Ok(None)`。
    /// 元は一度だけ探し、表を読む共有の借用は、部分を写した後、表に書く（`commit`）前に終える。
    /// `check_len` は部分の長さを確かめる（上限を超えれば `Err`。確保の数は増えない）。
    pub(super) fn alloc_bytes_slice<'e>(
        &mut self,
        epoch: Epoch<'e>,
        source: Value<'e>,
        range: std::ops::Range<usize>,
        check_len: impl FnOnce(usize) -> Result<u32, Stop>,
    ) -> Result<Option<Value<'e>>, Stop> {
        let (charge, len, part) = {
            let Some(bytes) = self.bytes(source) else {
                return Err(Stop::Internal("byte slice source is not Bytes".into()));
            };
            let Some(part) = bytes.get(range) else {
                return Ok(None);
            };
            let len = check_len(part.len())?;
            if usize::try_from(len).ok() != Some(part.len()) {
                return Err(Stop::Internal("byte slice length mismatch".into()));
            }
            let charge = self.charge(ObjKind::Bytes, len, 0)?;
            (charge, len, Box::<[u8]>::from(part))
        };
        self.commit(epoch, charge, ObjKind::Bytes, len, 0, Payload::Bytes(part))
            .map(Some)
    }
    pub(super) fn alloc_bytes<'e>(
        &mut self,
        epoch: Epoch<'e>,
        bytes: &[u8],
    ) -> Result<Value<'e>, Stop> {
        let len = u32::try_from(bytes.len()).map_err(|_| size_overflow())?;
        self.allocate(
            epoch,
            ObjKind::Bytes,
            len,
            0,
            Payload::Bytes(Box::from(bytes)),
        )
    }
    #[inline]
    pub(super) fn alloc_fields<'e>(
        &mut self,
        epoch: Epoch<'e>,
        kind: FieldsKind,
        tag: u32,
        items: &[Value<'e>],
    ) -> Result<Value<'e>, Stop> {
        if let [value] = items {
            self.alloc_field1(epoch, kind, tag, *value)
        } else {
            self.alloc_fields_boxed(epoch, kind, tag, items)
        }
    }
    fn alloc_field1<'e>(
        &mut self,
        epoch: Epoch<'e>,
        kind: FieldsKind,
        tag: u32,
        value: Value<'e>,
    ) -> Result<Value<'e>, Stop> {
        if value.as_obj().is_some() && self.object(value).is_none() {
            return Err(Stop::Internal("field refers to an invalid object".into()));
        }
        let len = 1_u32;
        let charge = self.charge(ObjKind::Fields(kind), len, 0)?;
        self.commit(
            epoch,
            charge,
            ObjKind::Fields(kind),
            len,
            tag,
            Payload::Field1(retime(value, Epoch::new())),
        )
    }
    fn alloc_fields_boxed<'e>(
        &mut self,
        epoch: Epoch<'e>,
        kind: FieldsKind,
        tag: u32,
        items: &[Value<'e>],
    ) -> Result<Value<'e>, Stop> {
        for value in items {
            if value.as_obj().is_some() && self.object(*value).is_none() {
                return Err(Stop::Internal("field refers to an invalid object".into()));
            }
        }
        let len = u32::try_from(items.len()).map_err(|_| size_overflow())?;
        let charge = self.charge(ObjKind::Fields(kind), len, 0)?;
        let values = items
            .iter()
            .map(|value| retime(*value, Epoch::new()))
            .collect();
        self.commit(
            epoch,
            charge,
            ObjKind::Fields(kind),
            len,
            tag,
            Payload::Fields(values),
        )
    }
    pub(super) fn alloc_decimal<'e>(
        &mut self,
        epoch: Epoch<'e>,
        value: Decimal,
    ) -> Result<Value<'e>, Stop> {
        self.allocate(epoch, ObjKind::Decimal, 1, 0, Payload::Decimal(value))
    }
    pub(super) fn alloc_cell<'e>(
        &mut self,
        epoch: Epoch<'e>,
        value: Value<'e>,
    ) -> Result<Value<'e>, Stop> {
        if value.as_obj().is_some() && self.object(value).is_none() {
            return Err(Stop::Internal("cell refers to an invalid object".into()));
        }
        let body = CellPayload {
            value: Cell::new(retime(value, Epoch::new())),
            version: Cell::new(0),
        };
        self.allocate(epoch, ObjKind::Cell, 1, 0, Payload::Cell(body))
    }
    pub(super) fn alloc_opaque<'e, T: OpaqueData>(
        &mut self,
        epoch: Epoch<'e>,
        data: T,
    ) -> Result<Value<'e>, Stop> {
        // 箱の中身と、この対象だけが所有する別領域を一度だけ数える（設計書 02-09「Memory management」）。
        let external = std::mem::size_of::<T>()
            .checked_add(data.heap_bytes())
            .ok_or_else(size_overflow)?;
        self.allocate(
            epoch,
            ObjKind::Opaque,
            1,
            external,
            Payload::Opaque(Box::new(data)),
        )
    }
    pub(super) fn alloc_host<'e, T: HostData>(
        &mut self,
        epoch: Epoch<'e>,
        hosts: &mut HostStore,
        data: T,
    ) -> Result<Value<'e>, Stop> {
        let external = std::mem::size_of::<T>()
            .checked_add(data.heap_bytes())
            .ok_or_else(size_overflow)?;
        // 量と添字を先に確かめ、Host の値を置いた後に確保が失敗しないようにする（O9）。
        let charge = self.charge(ObjKind::Host, 1, external)?;
        let data: Box<dyn HostData> = Box::new(data);
        let addr = hosts.hosts.insert(data).map_err(|_| size_overflow())?;
        self.commit(epoch, charge, ObjKind::Host, 1, 0, Payload::Host(addr))
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn bytes(&self, value: Value<'_>) -> Option<&[u8]> {
        if let Payload::Bytes(bytes) = &self.object(value)?.payload {
            Some(bytes)
        } else {
            None
        }
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn str(&self, value: Value<'_>) -> Option<&str> {
        if let Payload::Str(text) = &self.object(value)?.payload {
            Some(text)
        } else {
            None
        }
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn field<'e>(
        &self,
        epoch: Epoch<'e>,
        value: Value<'e>,
        i: u32,
    ) -> Option<Value<'e>> {
        self.field_of(epoch, self.object(value)?, i)
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn field_of<'e>(&self, epoch: Epoch<'e>, object: &Object, i: u32) -> Option<Value<'e>> {
        let raw = match (&object.payload, i) {
            (Payload::Fields(values), index) => *values.get(usize::try_from(index).ok()?)?,
            (Payload::Field1(value), 0) => *value,
            // Payload に欄の列を表す変種を足すときは、ここにも腕を足す。
            _ => return None,
        };
        // 子も cell_get と同じく生存を確かめてから返す（H4・H5）。
        if raw.as_obj().is_some() && self.object(raw).is_none() {
            return None;
        }
        Some(retime(raw, epoch))
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn decimal(&self, value: Value<'_>) -> Option<Decimal> {
        if let Payload::Decimal(decimal) = &self.object(value)?.payload {
            Some(*decimal)
        } else {
            None
        }
    }
    pub(super) fn cell(&self, value: Value<'_>) -> Option<&CellPayload> {
        if let Payload::Cell(body) = &self.object(value)?.payload {
            Some(body)
        } else {
            None
        }
    }
    pub(super) fn opaque<T: OpaqueData>(&self, value: Value<'_>) -> Option<&T> {
        if let Payload::Opaque(data) = &self.object(value)?.payload {
            let any: &dyn Any = data.as_ref();
            any.downcast_ref()
        } else {
            None
        }
    }
    fn host_addr(&self, value: Value<'_>) -> Option<ObjAddr> {
        if let Payload::Host(addr) = &self.object(value)?.payload {
            Some(*addr)
        } else {
            None
        }
    }
    pub(super) fn host<'a, T: HostData>(
        &'a self,
        hosts: &'a HostStore,
        value: Value<'_>,
    ) -> Option<&'a T> {
        let data = hosts.hosts.get(self.host_addr(value)?)?;
        let any: &dyn Any = data.as_ref();
        any.downcast_ref()
    }

    /// 試験だけが使う直接の解放。安全点からだけ呼ぶ。Host の対象なら、その値も回収の掃除と同じくその場で捨てる。
    #[cfg(test)]
    pub(super) fn free_object(
        &mut self,
        hosts: &mut HostStore,
        object: ObjAddr,
    ) -> Result<(), Stop> {
        // 掃除と違い、呼び出し元から受け取った世代も照合する。
        if self.objects.get(object).is_none() {
            return Err(Stop::Internal("cannot free a non-live object".into()));
        }
        if let Some(host) = self.free_inner(object.index)? {
            self.drop_host(hosts, host);
        }
        Ok(())
    }

    /// 試験だけが使う。Host の対象を表に残したまま、その値だけを Host の値の表から取り除く（印付けと掃除が
    /// 不整合を記録することを確かめる）。取り除いたら `true`。
    #[cfg(test)]
    pub(super) fn remove_host_value(&self, hosts: &mut HostStore, object: ObjAddr) -> bool {
        match self.objects.get(object).map(|o| &o.payload) {
            Some(Payload::Host(host)) => hosts.hosts.remove(*host).is_some(),
            _ => false,
        }
    }

    /// 取り除いた Host の対象の値を捨てる。表に値が無ければ不整合として記録する。
    fn drop_host(&self, hosts: &mut HostStore, host: ObjAddr) {
        if hosts.hosts.remove(host).is_none() {
            self.corrupt("host object has no value in the host table");
        }
    }

    /// 対象を取り除き、課金の合計を直す（O9）。Host の対象なら、その値の位置を返す。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn free_inner(&mut self, index: u32) -> Result<Option<ObjAddr>, Stop> {
        let removed = self.objects.sweep_at(index, |object| {
            let current = self
                .current_bytes
                .checked_sub(object.charged)
                .ok_or_else(size_overflow)?;
            let frees = self.stats.frees.checked_add(1).ok_or_else(size_overflow)?;
            Ok::<_, Stop>((current, frees))
        })?;
        let Some((removed, (current, frees))) = removed else {
            return Ok(None);
        };
        self.stats.frees = frees;
        self.current_bytes = current;
        let host = if let Payload::Host(host) = removed.payload {
            Some(host)
        } else {
            None
        };
        Ok(host)
    }
}

/// 頭と中身の大きさを今の内部の層と同じ式で数える（今の `layout.rs` と `alloc.rs` の `capacity`）。
fn charged_capacity(kind: ObjKind, len: u32) -> Result<usize, Stop> {
    let n = usize::try_from(len).map_err(|_| size_overflow())?;
    let single = |layout: Layout| {
        if len == 1 {
            Ok(layout)
        } else {
            Err(size_overflow())
        }
    };
    let body = match kind {
        ObjKind::Str | ObjKind::Bytes => Layout::array::<u8>(n).map_err(|_| size_overflow())?,
        ObjKind::Fields(_) => Layout::array::<Value<'static>>(n).map_err(|_| size_overflow())?,
        ObjKind::Decimal => single(Layout::new::<Decimal>())?,
        ObjKind::Cell => single(Layout::new::<CellPayload>())?,
        ObjKind::Opaque => single(Layout::new::<Box<dyn OpaqueData>>())?,
        ObjKind::Host => single(Layout::new::<Box<dyn HostData>>())?,
    };
    let header = Layout::from_size_align(HEADER_BYTES, ALIGN).map_err(|_| size_overflow())?;
    let (layout, _) = header.extend(body).map_err(|_| size_overflow())?;
    let layout = layout.pad_to_align();
    u32::try_from(layout.size()).map_err(|_| size_overflow())?;
    if layout.size() == 0 || layout.align() > ALIGN {
        return Err(size_overflow());
    }
    let size = layout
        .size()
        .checked_add(ALIGN.saturating_sub(1))
        .ok_or_else(size_overflow)?
        & !ALIGN.saturating_sub(1);
    Layout::from_size_align(size, ALIGN).map_err(|_| size_overflow())?;
    #[cfg(not(feature = "heap-per-object"))]
    if let Some(capacity) = SIZE_CLASSES.iter().find(|capacity| **capacity >= size) {
        return Ok(*capacity);
    }
    Ok(size)
}

fn size_overflow() -> Stop {
    Stop::Internal("heap allocation size or accounting overflow".into())
}

/// 生の値と区間内の値は同じ表現である。対象の位置に区間の印を付け直すだけである（O6）。
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn retime<'a, 'e>(value: Value<'a>, epoch: Epoch<'e>) -> Value<'e> {
    retime_checked(value, epoch, |_| true)
}

// 寿命の付け直しと対象の検査を同じ分岐で行い、即値の経路に検査を展開しない（H9、O6）。
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn retime_checked<'a, 'e>(
    value: Value<'a>,
    _epoch: Epoch<'e>,
    check: impl FnOnce(ObjRef<'a>) -> bool,
) -> Value<'e> {
    if let Value::Int(n) = value {
        return Value::Int(n);
    }
    match value {
        Value::Int(n) => Value::Int(n),
        Value::Int8(n) => Value::Int8(n),
        Value::Int16(n) => Value::Int16(n),
        Value::Int32(n) => Value::Int32(n),
        Value::UInt16(n) => Value::UInt16(n),
        Value::UInt32(n) => Value::UInt32(n),
        Value::UInt64(n) => Value::UInt64(n),
        Value::Float32(n) => Value::Float32(n),
        Value::Float(n) => Value::Float(n),
        Value::Byte(n) => Value::Byte(n),
        Value::Bool(n) => Value::Bool(n),
        Value::Char(n) => Value::Char(n),
        Value::Unit => Value::Unit,
        Value::Tag(n) => Value::Tag(n),
        Value::Resource(n) => Value::Resource(n),
        Value::EmptyList => Value::EmptyList,
        Value::EmptyMap => Value::EmptyMap,
        Value::EmptySet => Value::EmptySet,
        Value::Obj(r) => {
            if !check(r) {
                return Value::Unit;
            }
            Value::Obj(ObjRef::from_addr(r.addr()))
        }
    }
}

impl HeapCore {
    /// 対象を読むより先に番号だけを比較する（H9）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn check_slot_heap(&self, slot: &Slot) -> bool {
        self.check_heap_no(slot.as_obj().map(|(_, heap)| heap))
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn check_heap_no(&self, heap: Option<HeapNo>) -> bool {
        match heap {
            Some(heap) if heap != self.heap_no || self.exhausted => {
                self.heap_no_fault();
                false
            }
            _ => true,
        }
    }

    /// `check_heap_no` の失敗の記録。尽きたヒープの不具合を、別のヒープの不具合より先に記録する。
    #[cold]
    #[inline(never)]
    fn heap_no_fault(&self) {
        if self.exhausted {
            self.exhausted_fault();
        } else {
            self.record_fault(HeapFaultKind::ForeignHeap, "slot belongs to another heap");
        }
    }

    /// 番号を比べてから世代を照合する。食い違えば不具合を記録して `Value::Unit` を返す（H4・H9）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn slot_load<'e>(&self, slot: &Slot, epoch: Epoch<'e>) -> Value<'e> {
        self.slot_with_object(slot, epoch).0
    }

    /// 読み出し時に照合した対象を同じ借用の間だけ使う。番号が違えば表を引かない（H4・H9）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn slot_with_object<'e>(&self, slot: &Slot, epoch: Epoch<'e>) -> (Value<'e>, Option<&Object>) {
        let (raw, heap) = slot.raw();
        let mut found = None;
        let value = retime_checked(raw, epoch, |object| {
            if !self.check_heap_no(heap) {
                return false;
            }
            found = self.object(Value::Obj(object));
            found.is_some()
        });
        (value, found)
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn slot_fields_header<'e>(
        &self,
        slot: &Slot,
        epoch: Epoch<'e>,
    ) -> (Value<'e>, Option<(FieldsKind, u32)>) {
        let (value, object) = self.slot_with_object(slot, epoch);
        (value, object.and_then(Object::fields_header))
    }

    /// 親の値を使わない欄の読み出しでも、番号を確かめてから世代を照合する（H4・H9）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn slot_object(&self, slot: &Slot) -> Option<&Object> {
        let (addr, heap) = slot.as_obj()?;
        if !self.check_heap_no(Some(heap)) {
            return None;
        }
        self.object_at(addr)
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn slot_field<'e>(
        &self,
        slot: &Slot,
        epoch: Epoch<'e>,
        kind: FieldsKind,
        i: u32,
    ) -> Option<Option<Value<'e>>> {
        let object = self.slot_object(slot)?;
        if object.kind != ObjKind::Fields(kind) {
            return None;
        }
        Some(self.field_of(epoch, object, i))
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn retain(&self, value: Value<'_>) {
        #[cfg(test)]
        if value.as_obj().is_some() {
            self.notifications
                .retained
                .set(self.notifications.retained.get().saturating_add(1));
        }
        // マーク・スイープは参照の数を持たない。通知の境目だけを残す（H6）。
        let _ = value;
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn release(&self, value: Value<'_>) {
        #[cfg(test)]
        if value.as_obj().is_some() {
            self.notifications
                .released
                .set(self.notifications.released.get().saturating_add(1));
        }
        let _ = value;
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn slot_new_slot(&self, value: Value<'_>) -> Slot {
        let mut slot = Slot::default();
        self.retain(value);
        slot.set_raw(retime(value, Epoch::new()), self.heap_no);
        slot
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn slot_store(&self, dst: &mut Slot, value: Value<'_>) {
        // 先に新しい参照の開始を知らせてから前の参照の終了を知らせる（H6）。
        self.retain(value);
        self.slot_release(dst);
        dst.set_raw(retime(value, Epoch::new()), self.heap_no);
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn slot_release(&self, slot: &Slot) {
        if slot.is_immediate() {
            return;
        }
        let (value, heap) = slot.raw();
        if self.check_heap_no(heap) {
            self.release(value);
        }
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn slot_clear(&self, dst: &mut Slot) {
        self.slot_release(dst);
        dst.set_raw(Value::Unit, self.heap_no);
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    /// 契約: 移すだけで対象を読まないので、世代を照合しない。古い値は移した先の読み出しか、
    /// 回収の印付けで見つける（H4）。ヒープの番号だけは比べ、別のヒープの値を移さない（H9）。
    pub(super) fn slot_move_slot(&self, dst: &mut Slot, src: &mut Slot) {
        self.slot_release(dst);
        let (value, heap) = src.raw();
        let value = if self.check_heap_no(heap) {
            value
        } else {
            Value::Unit
        };
        dst.set_raw(value, self.heap_no);
        src.set_raw(Value::Unit, self.heap_no);
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn slot_take<'e>(&self, src: &mut Slot, epoch: Epoch<'e>) -> Value<'e> {
        let value = self.slot_load(src, epoch);
        self.release(value);
        src.set_raw(Value::Unit, self.heap_no);
        value
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn collect_requested(&self) -> bool {
        self.mode.collect_requested()
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn take_collect_signal(&self) -> bool {
        self.mode.take_collect_signal()
    }
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn take_signals(&self) -> u8 {
        self.mode.take_signals()
    }
    pub(super) fn take_sample_weight(&self) -> u64 {
        self.mode.take_sample_weight()
    }
    pub(super) fn sample_allocations(&self, interval: u64, seed: u32) {
        self.mode.sample_allocations(interval, seed);
    }
    #[cfg(test)]
    pub(super) fn sample_threshold(&self) -> Option<u64> {
        self.mode.sample_threshold()
    }
    pub(super) fn collect(&mut self, hosts: &mut HostStore, roots: &dyn Trace) {
        collect::collect(self, hosts, roots);
    }

    pub(super) fn new_cell<'e>(&mut self, epoch: Epoch<'e>, value: Value<'e>) -> Value<'e> {
        let value = self.alloc_cell(epoch, value);
        self.infallible_allocation(value)
    }
    pub(super) fn new_host<'e, T: HostData>(
        &mut self,
        epoch: Epoch<'e>,
        hosts: &mut HostStore,
        data: T,
    ) -> Value<'e> {
        let value = self.alloc_host(epoch, hosts, data);
        self.infallible_allocation(value)
    }
    pub(super) fn new_opaque<'e, T: OpaqueData>(&mut self, epoch: Epoch<'e>, data: T) -> Value<'e> {
        let value = self.alloc_opaque(epoch, data);
        self.infallible_allocation(value)
    }
    pub(super) fn new_decimal<'e>(&mut self, epoch: Epoch<'e>, d: Decimal) -> Value<'e> {
        let value = self.alloc_decimal(epoch, d);
        self.infallible_allocation(value)
    }
    fn infallible_allocation<'e>(&self, value: Result<Value<'e>, Stop>) -> Value<'e> {
        match value {
            Ok(value) => value,
            Err(error) => {
                self.record_fault(
                    HeapFaultKind::CorruptHeader,
                    &format!("cannot allocate heap object: {error:?}"),
                );
                Value::Unit
            }
        }
    }
    pub(super) fn cell_get<'e>(&self, epoch: Epoch<'e>, cell: Value<'e>) -> Option<Value<'e>> {
        let value = self.cell(cell)?.value.get();
        if value.as_obj().is_some() && self.object(value).is_none() {
            return None;
        }
        Some(retime(value, epoch))
    }
    pub(super) fn cell_set(&self, cell: Value<'_>, value: Value<'_>) -> Result<(), Stop> {
        let body = self
            .cell(cell)
            .ok_or_else(|| Stop::Internal("value is not a cell".into()))?;
        let version = body
            .version
            .get()
            .checked_add(1)
            .ok_or_else(|| Stop::Internal("cell version overflow".into()))?;
        self.retain(value);
        self.release(body.value.get());
        // 書き込みの障壁を置く唯一の箇所（H7、設計書 02-09「Memory management」）。
        body.value.set(retime(value, Epoch::new()));
        body.version.set(version);
        Ok(())
    }

    /// 呼び出す公開層は NoGcCtx を可変借用し、`&mut HostStore` をここへ渡す（H7・O8）。
    pub(super) fn with_host_mut<T: HostData, R>(
        &self,
        hosts: &mut HostStore,
        value: Value<'_>,
        f: impl FnOnce(&mut T) -> R,
    ) -> Option<(R, usize, usize)> {
        let addr = self.host_addr(value)?;
        let data = hosts.hosts.get_mut(addr)?;
        let before = data.heap_bytes();
        let any: &mut dyn Any = data.as_mut();
        // Host の書き込みの障壁は、この可変借用を渡す一か所に置く（H7）。
        let result = f(any.downcast_mut()?);
        let after = data.heap_bytes();
        // 容量が変わったときは、呼び出し側が表の共有の借用を終えた後に `recharge_host` で記録する。
        Some((result, before, after))
    }

    // Host の容量の増減を記録と合計に反映し、両者の一致（O9）を保つ。
    pub(super) fn recharge_host(&mut self, value: Value<'_>, before: usize, after: usize) {
        let updated = (|| {
            let addr = value.as_obj()?.addr();
            let Some(object) = self.objects.get_mut(addr) else {
                self.stale();
                return None;
            };
            let growing = after > before;
            let diff = if growing {
                after.checked_sub(before)?
            } else {
                before.checked_sub(after)?
            };
            let diff = u64::try_from(diff).ok()?;
            if growing {
                let charged = object.charged.checked_add(diff)?;
                let current = self.current_bytes.checked_add(diff)?;
                let allocated = self.stats.allocated_bytes.checked_add(diff)?;
                object.charged = charged;
                self.current_bytes = current;
                self.stats.allocated_bytes = allocated;
                self.stats.peak_heap_bytes = self.stats.peak_heap_bytes.max(current);
                self.mode.allocated(diff);
            } else {
                let charged = object.charged.checked_sub(diff)?;
                let current = self.current_bytes.checked_sub(diff)?;
                object.charged = charged;
                self.current_bytes = current;
                // A は前回の回収からの累計なので、容量が減っても引かない（設計書 02-09「Memory management」）。
            }
            Some(())
        })();
        if updated.is_none() {
            self.record_fault(
                HeapFaultKind::CorruptHeader,
                "cannot recharge host owned capacity: invalid record or byte count overflow",
            );
        }
    }

    pub(super) fn reuse_ctor<'e>(
        &self,
        _epoch: Epoch<'e>,
        candidate: Value<'e>,
        _tag: u32,
        args: &[Value<'e>],
    ) -> Result<Option<Value<'e>>, Stop> {
        // 種類と長さの契約は、回収方式と再利用の設定によらない（設計書 02-07「In-place reuse」）。
        if !matches!(
            self.kind(candidate),
            Some(ObjKind::Fields(FieldsKind::Ctor))
        ) || self
            .len(candidate)
            .and_then(|len| usize::try_from(len).ok())
            != Some(args.len())
        {
            return Err(Stop::Internal(
                "reuse candidate is not a constructor of the required length".into(),
            ));
        }
        // マーク・スイープは再利用しない（HeapConfig::reuse の説明）。
        Ok(None)
    }

    pub(super) fn verify(&self, hosts: &HostStore, roots: &dyn Trace) -> Result<(), HeapFault> {
        #[cfg(not(feature = "heap-verify"))]
        {
            let _ = (hosts, roots);
            Ok(())
        }
        #[cfg(feature = "heap-verify")]
        {
            collect::verify(self, hosts, roots)
        }
    }

    #[cfg(test)]
    pub(super) fn notification_counts(&self) -> (u64, u64) {
        (
            self.notifications.retained.get(),
            self.notifications.released.get(),
        )
    }
}
