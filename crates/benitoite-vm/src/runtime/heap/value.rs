//! 値（設計書 02-08「Value representation」）。値は 16 バイトの列挙型であり、`Send` にしない。

use std::any::Any;
use std::fmt::Debug;
use std::marker::PhantomData;
#[cfg(not(feature = "heap-safe"))]
use std::ptr::NonNull;

#[cfg(feature = "heap-safe")]
use super::core::ObjAddr;
#[cfg(not(feature = "heap-safe"))]
use super::core::ObjHeader;
use super::trace::Trace;

/// 回収しない区間の印。`'e` について不変にするため、`fn(&'e ()) -> &'e ()` を持つ。
#[derive(Clone, Copy, Debug)]
pub struct Epoch<'e>(PhantomData<fn(&'e ()) -> &'e ()>);

impl<'e> Epoch<'e> {
    pub(super) fn new() -> Epoch<'e> {
        Epoch(PhantomData)
    }
}

/// 引数のない構成子のタグ。型の宣言の中で 0 から数えた番号である（設計書 02-07「Compiled program」）。
/// 構成子の表の位置（`CtorIdx`。設計書 02-07「Compiled program」）とは別の値である。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CtorTag(pub u32);

/// 実行ごとのリソースの表の番号（02-09「Resource tracking」）。一つの実行の中で使い回さない。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ResourceId(pub u64);

/// ヒープの対象を指す値。区間 `'e` の中でだけ使える。
#[cfg(not(feature = "heap-safe"))]
#[derive(Clone, Copy, Debug)]
pub struct ObjRef<'e> {
    ptr: NonNull<ObjHeader>,
    /// 確保の世代（機能 `heap-verify`）。対象の頭の世代と比べ、解放後の使用を見つける
    #[cfg(feature = "heap-verify")]
    generation: u32,
    // 読み出しは不要だが、区間の寿命を型に保持する（設計書 02-09「Memory management」）。
    _epoch: Epoch<'e>,
}

#[cfg(not(feature = "heap-safe"))]
impl<'e> ObjRef<'e> {
    #[cfg(not(feature = "heap-verify"))]
    pub(super) fn from_raw(ptr: NonNull<ObjHeader>) -> ObjRef<'e> {
        ObjRef {
            ptr,
            _epoch: Epoch::new(),
        }
    }

    #[cfg(feature = "heap-verify")]
    pub(super) fn from_raw(ptr: NonNull<ObjHeader>, generation: u32) -> ObjRef<'e> {
        ObjRef {
            ptr,
            generation,
            _epoch: Epoch::new(),
        }
    }

    pub(super) fn ptr(self) -> NonNull<ObjHeader> {
        self.ptr
    }

    #[cfg(feature = "heap-verify")]
    pub(super) fn generation(self) -> u32 {
        self.generation
    }
}

/// ヒープの対象を指す値（機能 `heap-safe`）。区間 `'e` の中でだけ使える。
/// 対象の表の添字と確保の世代を持ち、生のポインタを持たない。
/// `PhantomData<*const ()>` で `Send` と `Sync` を外す（不変条件 H8）。
#[cfg(feature = "heap-safe")]
#[derive(Clone, Copy, Debug)]
pub struct ObjRef<'e> {
    addr: ObjAddr,
    _local: PhantomData<*const ()>,
    // 読み出しは不要だが、区間の寿命を型に保持する（設計書 02-09「Memory management」）。
    _epoch: Epoch<'e>,
}

#[cfg(feature = "heap-safe")]
impl<'e> ObjRef<'e> {
    pub(super) fn from_addr(addr: ObjAddr) -> ObjRef<'e> {
        ObjRef {
            addr,
            _local: PhantomData,
            _epoch: Epoch::new(),
        }
    }

    pub(super) fn addr(self) -> ObjAddr {
        self.addr
    }

    /// 検証の試験が対象を直接解放するときの位置（今のヒープの `ptr` に当たる）。
    #[cfg(all(test, feature = "heap-verify"))]
    pub(super) fn ptr(self) -> ObjAddr {
        self.addr
    }
}

/// 値（設計書 02-08「Value representation」）。`Obj` のほかは即値である。
#[derive(Clone, Copy, Debug)]
pub enum Value<'e> {
    Int(i64),
    Float(f64),
    Byte(u8),
    Bool(bool),
    Char(char),
    Unit,
    /// 引数のない構成子
    Tag(CtorTag),
    Resource(ResourceId),
    EmptyList,
    EmptyMap,
    EmptySet,
    /// ヒープの対象。種類は対象の頭にある（`ValueCtx::kind`）
    Obj(ObjRef<'e>),
    Int8(i8),
    Int16(i16),
    Int32(i32),
    UInt16(u16),
    UInt32(u32),
    UInt64(u64),
    Float32(f32),
}

#[cfg(not(feature = "heap-verify"))]
const _: () = assert!(std::mem::size_of::<Value<'static>>() == 16);
// heap-safe は世代を常に持ち、heap-verify を加えても欄を増やさない。
#[cfg(feature = "heap-safe")]
const _: () = assert!(std::mem::size_of::<Value<'static>>() == 16);

impl<'e> Value<'e> {
    /// i8 の即値を読む。別の幅や種類の値なら `None` を返す。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_int8(self) -> Option<i8> {
        if let Value::Int8(n) = self {
            Some(n)
        } else {
            None
        }
    }

    /// i16 の即値を読む。別の幅や種類の値なら `None` を返す。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_int16(self) -> Option<i16> {
        if let Value::Int16(n) = self {
            Some(n)
        } else {
            None
        }
    }

    /// i32 の即値を読む。別の幅や種類の値なら `None` を返す。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_int32(self) -> Option<i32> {
        if let Value::Int32(n) = self {
            Some(n)
        } else {
            None
        }
    }

    /// u16 の即値を読む。別の幅や種類の値なら `None` を返す。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_uint16(self) -> Option<u16> {
        if let Value::UInt16(n) = self {
            Some(n)
        } else {
            None
        }
    }

    /// u32 の即値を読む。別の幅や種類の値なら `None` を返す。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_uint32(self) -> Option<u32> {
        if let Value::UInt32(n) = self {
            Some(n)
        } else {
            None
        }
    }

    /// u64 の即値を読む。別の幅や種類の値なら `None` を返す。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_uint64(self) -> Option<u64> {
        if let Value::UInt64(n) = self {
            Some(n)
        } else {
            None
        }
    }

    /// f32 の即値を読む。別の幅や種類の値なら `None` を返す。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_float32(self) -> Option<f32> {
        if let Value::Float32(n) = self {
            Some(n)
        } else {
            None
        }
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_int(self) -> Option<i64> {
        if let Value::Int(n) = self {
            Some(n)
        } else {
            None
        }
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_float(self) -> Option<f64> {
        if let Value::Float(x) = self {
            Some(x)
        } else {
            None
        }
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_byte(self) -> Option<u8> {
        if let Value::Byte(b) = self {
            Some(b)
        } else {
            None
        }
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_bool(self) -> Option<bool> {
        if let Value::Bool(b) = self {
            Some(b)
        } else {
            None
        }
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_char(self) -> Option<char> {
        if let Value::Char(c) = self {
            Some(c)
        } else {
            None
        }
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_tag(self) -> Option<CtorTag> {
        if let Value::Tag(t) = self {
            Some(t)
        } else {
            None
        }
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_resource(self) -> Option<ResourceId> {
        if let Value::Resource(r) = self {
            Some(r)
        } else {
            None
        }
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn as_obj(self) -> Option<ObjRef<'e>> {
        if let Value::Obj(r) = self {
            Some(r)
        } else {
            None
        }
    }
}

/// ヒープの対象の種類（対象の頭に置く。設計書 02-08「Value representation」）。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ObjKind {
    /// 文字列。中身は常に正しい UTF-8
    Str,
    Bytes,
    Decimal,
    /// 値の並びを持つ対象（下の `FieldsKind`）
    Fields(FieldsKind),
    /// `Reference` のセル。中身の値と版の番号を持ち、その場で書き換える（設計書 02-08「Mutable cells」）
    Cell,
    /// 組み込みの関数が作った、言語の値を含まない Rust の値（`Regex.Pattern` など。設計書 02-08「Value representation」）
    Opaque,
    /// VM とランタイムが定める、言語の値を含む Rust の値（タスク、継続、ハンドラの記録、`Lazy`）
    Host,
}

/// 値の並びを持つ対象の種類。どれも、種類・32 ビットの印（`tag`）・値の並びを持つ。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FieldsKind {
    /// 構成子を適用した値（レコード、`Pair`・`Triple` を含む）。`tag` は構成子のタグ
    Ctor,
    /// 関数の値。`tag` は原型の番号（`ProtoIdx` の値。設計書 02-07「Compiled program」）、並びは捕捉した値
    Func,
    /// 型クラスの辞書。`tag` は実装の番号（`ImplIdx` の値）、並びは実装の制約の辞書（設計書 02-08「Value representation」）
    Dict,
    /// 永続ベクタのノードと葉（設計書 03-06「Internal representation of List」）
    ListNode,
    /// マップの木のノード（設計書 02-08「Value representation」）
    MapNode,
    /// 集合の木のノード
    SetNode,
    /// `IOError` の値。`tag` は `IOErrorKind` の番号、並びは理由の文字列
    IoError,
    /// `NetworkError` の値。`tag` は `NetworkErrorKind` の番号、並びは理由の文字列
    NetworkError,
}

/// `ObjKind::Opaque` の対象が持つ Rust の値。言語の値（`Slot`）を含めてはならない。
/// 作った後に変更しない（`ValueCtx::opaque` は共有の参照だけを返す）。
pub trait OpaqueData: Any + Debug {
    /// この対象だけが所有する別の領域の容量（バイト）を返す。`Rc` などで共有する領域は数えない。
    /// 作った後に変更しない約束により、確保のときに一度だけ読む。
    fn heap_bytes(&self) -> usize {
        0
    }
}

/// `ObjKind::Host` の対象が持つ Rust の値。持つ `Slot` を `Trace` ですべて訪れる（不変条件 H5）。
/// 書き換えは `NoGcCtx::host_mut` だけで行う（不変条件 H7）。
/// 対象を解放するときに内部の層が Rust の値を `drop` するが、`Drop` の実装でリソースの解放やタスクの取り消しなど
/// 言語の後始末を行ってはならない。後始末は VM が枠を降ろす処理と止める手順で行う（設計書 02-09「Memory management」）。
pub trait HostData: Trace + Any + Debug {
    /// この対象だけが所有する別の領域の容量（バイト）を返す。`Rc` などで共有する領域は数えない。
    /// 返す値は `host_mut` の閉包の中でだけ変わってよい。数え直しはその前後だけで行う。
    fn heap_bytes(&self) -> usize {
        0
    }
}

/// 対象の識別（確保ごとにヒープの中で一意な 64 ビットの通し番号。一周しない）。
/// 解放した番地に作った対象も別の識別を持つ。テストで到達可能性を独立に計算するためにも使う。
/// 構造の等しさと鍵の順序の比較で、調べた対象の組を覚える鍵にも使う。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ObjId(pub u64);
