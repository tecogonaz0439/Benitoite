//! 変更できないバイト列の構築・変換・整数の読み書き（設計書 03-06「Bytes and ByteOrder (first release)」）。

use benitoite_core::builtin_catalog::table::tags;
use benitoite_vm::runtime::heap::{CheckedLen, CtorTag, StrBuf, Value, ValueCtx};
use benitoite_vm::runtime::{Stop, list};
use benitoite_vm::vm::builtin_iface::{ArgHeld, BuiltinDecl, FromArg, PureCtx, builtin};

/// 中身を写さずに受けるバイト列の引数。種類と世代の検査は `&[u8]` の引数と同じ所（引数の変換の順）で行い、
/// 中身は関数の中で文脈から短く借りて、要る値だけを取り出してから結果を確保する（部分のバイト列は、
/// 読み出しと確保を続けて行うヒープの操作で作る）。
#[derive(Clone, Copy)]
pub struct BytesValue<'e>(Value<'e>);

impl<'c, 'e> FromArg<'c, 'e> for BytesValue<'e> {
    type Held = BytesValue<'e>;
    fn hold(values: &ValueCtx<'e>, v: Value<'e>) -> Option<BytesValue<'e>> {
        values.bytes(v).map(|_| BytesValue(v))
    }
}

impl<'a, 'e> ArgHeld<'a> for BytesValue<'e> {
    type Out = BytesValue<'e>;
    fn lend(&'a self) -> BytesValue<'e> {
        *self
    }
}

// 変換で種類と世代を確かめた引数を、文脈から借りて読む。
fn read_bytes<'c, 'e>(ctx: &'c ValueCtx<'e>, b: BytesValue<'e>) -> Result<&'c [u8], Stop> {
    ctx.bytes(b.0)
        .ok_or_else(|| Stop::Internal("Bytes expected Bytes".into()))
}

builtin! {
    /// 空のバイト列を作る（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.empty",
    pure fn empty(ctx) -> Value<'e> {
        ctx.alloc_bytes(&[], "Bytes.empty")
    }
}

builtin! {
    /// Byte のリストをバイト列にする（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.fromList",
    pure fn from_list(ctx, xs: Value<'e>) -> Value<'e> {
        CheckedLen::bytes(u64::from(list::len(&ctx, xs)?), "Bytes.fromList")?;
        let bytes = list::to_vec(&ctx, xs)?.into_iter().map(|v| {
            v.as_byte().ok_or_else(|| Stop::Internal("Bytes.fromList expected Byte elements".into()))
        }).collect::<Result<Vec<_>, _>>()?;
        ctx.alloc_bytes(&bytes, "Bytes.fromList")
    }
}

builtin! {
    /// Integer の各要素が Byte の範囲に収まればバイト列にする（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.fromIntegers",
    pure fn from_integers(ctx, xs: Value<'e>) -> Value<'e> {
        let len = list::len(&ctx, xs)?;
        CheckedLen::bytes(u64::from(len), "Bytes.fromIntegers")?;
        let items = list::to_vec(&ctx, xs)?;
        let mut bytes = Vec::with_capacity(items.len());
        for value in items {
            let n = value.as_int().ok_or_else(|| Stop::Internal("Bytes.fromIntegers expected Integer elements".into()))?;
            let Ok(byte) = u8::try_from(n) else {
                return super::option(&mut ctx, None);
            };
            bytes.push(byte);
        }
        let value = Some(ctx.alloc_bytes(&bytes, "Bytes.fromIntegers")?);
        super::option(&mut ctx, value)
    }
}

builtin! {
    /// 区切りを除いた 16 進数をバイト列にする（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.fromHex",
    pure fn from_hex(ctx, s: &'c str) -> Value<'e> {
        parse_digits(ctx, s, 4, 2, "Bytes.fromHex")
    }
}

builtin! {
    /// 区切りを除いた 2 進数をバイト列にする（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.fromBinary",
    pure fn from_binary(ctx, s: &'c str) -> Value<'e> {
        parse_digits(ctx, s, 1, 8, "Bytes.fromBinary")
    }
}

builtin! {
    /// バイト列を Byte のリストにする（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.toList",
    pure fn to_list(ctx, b: &'c [u8]) -> Value<'e> {
        CheckedLen::elements(super::count(b.len())?, "Bytes.toList")?;
        let items = b.iter().copied().map(Value::Byte).collect::<Vec<_>>();
        list::from_values(&mut ctx, &items, "Bytes.toList")
    }
}

builtin! {
    /// 各バイトを小文字の 16 進 2 桁で表す（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.toHex",
    pure fn to_hex(ctx, b: &'c [u8]) -> Value<'e> {
        checked_encoded_len(super::count(b.len())?, 2, "Bytes.toHex")?;
        let mut buf = StrBuf::new("Bytes.toHex");
        for byte in b {
            for digit in [byte >> 4, byte & 0x0f] {
                let c = char::from(if digit < 10 { b'0'.saturating_add(digit) } else { b'a'.saturating_add(digit.saturating_sub(10)) });
                buf.push_char(c)?;
            }
        }
        ctx.alloc_str_buf(buf)
    }
}

builtin! {
    /// 各バイトを 2 進 8 桁で表す（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.toBinary",
    pure fn to_binary(ctx, b: &'c [u8]) -> Value<'e> {
        checked_encoded_len(super::count(b.len())?, 8, "Bytes.toBinary")?;
        let mut buf = StrBuf::new("Bytes.toBinary");
        for byte in b {
            for shift in (0..8).rev() {
                buf.push_char(if (byte >> shift) & 1 == 0 { '0' } else { '1' })?;
            }
        }
        ctx.alloc_str_buf(buf)
    }
}

builtin! {
    /// バイト数を返す（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.length",
    pure fn length(ctx, b: BytesValue<'e>) -> i64 {
        super::integer_count(read_bytes(&ctx, b)?.len())
    }
}

builtin! {
    /// 範囲内の位置の Byte を返す（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.get",
    pure fn get(ctx, b: BytesValue<'e>, i: i64) -> Value<'e> {
        let byte = {
            let b = read_bytes(&ctx, b)?;
            usize::try_from(i).ok().and_then(|i| b.get(i)).copied()
        };
        super::option(&mut ctx, byte.map(Value::Byte))
    }
}

builtin! {
    /// 正しい範囲なら部分のバイト列を写して作る（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.slice",
    pure fn slice(ctx, b: BytesValue<'e>, start: i64, stop: i64) -> Value<'e> {
        // 元の読み出しと部分の確保はヒープの中で続けて行い、部分だけを一度写す。
        let value = match (usize::try_from(start), usize::try_from(stop)) {
            (Ok(start), Ok(stop)) => ctx.alloc_bytes_slice(b.0, start..stop, "Bytes.slice")?,
            _ => None,
        };
        super::option(&mut ctx, value)
    }
}

builtin! {
    /// 合計の大きさを確かめてから二つのバイト列を連結する（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.concatenate",
    pure fn concatenate(ctx, a: &'c [u8], b: &'c [u8]) -> Value<'e> {
        let len = checked_concat_len(super::count(a.len())?, super::count(b.len())?)?;
        ctx.alloc_bytes_with(len, |out| {
            for (dst, src) in out.iter_mut().zip(a.iter().chain(b)) {
                *dst = *src;
            }
        })
    }
}

builtin! {
    /// 範囲内のバイト列を符号なしの Integer として読む（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.readUnsigned",
    pure fn read_unsigned(ctx, b: BytesValue<'e>, offset: i64, count: i64, order: Value<'e>) -> Value<'e> {
        let big = big_endian(order)?;
        let n = read_integer(read_bytes(&ctx, b)?, offset, count, big, false).and_then(|n| i64::try_from(u64::from_be_bytes(n)).ok());
        super::option(&mut ctx, n.map(Value::Int))
    }
}

builtin! {
    /// 範囲内のバイト列を 2 の補数の Integer として読む（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.readSigned",
    pure fn read_signed(ctx, b: BytesValue<'e>, offset: i64, count: i64, order: Value<'e>) -> Value<'e> {
        let big = big_endian(order)?;
        let n = read_integer(read_bytes(&ctx, b)?, offset, count, big, true).map(i64::from_be_bytes);
        super::option(&mut ctx, n.map(Value::Int))
    }
}

builtin! {
    /// 非負の Integer が指定した幅に収まればバイト列にする（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.fromUnsigned",
    pure fn from_unsigned(ctx, n: i64, count: i64, order: Value<'e>) -> Value<'e> {
        write_integer(ctx, n, count, order, false, "Bytes.fromUnsigned")
    }
}

builtin! {
    /// Integer が指定した符号付きの幅に収まればバイト列にする（設計書 03-06「Bytes and ByteOrder (first release)」）。
    name = "Bytes.fromSigned",
    pure fn from_signed(ctx, n: i64, count: i64, order: Value<'e>) -> Value<'e> {
        write_integer(ctx, n, count, order, true, "Bytes.fromSigned")
    }
}

// 巨大な値を確保せず、長さの計算を確かめられる形にする。
fn checked_encoded_len(len: u64, width: u64, function: &'static str) -> Result<CheckedLen, Stop> {
    CheckedLen::bytes(len.saturating_mul(width), function)
}

fn checked_concat_len(a: u64, b: u64) -> Result<CheckedLen, Stop> {
    CheckedLen::bytes(a.saturating_add(b), "Bytes.concatenate")
}

fn separator(b: u8) -> bool {
    matches!(b, b'_' | b' ')
}

fn digit(b: u8, bits: u32) -> Option<u8> {
    match b {
        b'0'..=b'1' => Some(b.saturating_sub(b'0')),
        b'2'..=b'9' if bits == 4 => Some(b.saturating_sub(b'0')),
        b'a'..=b'f' if bits == 4 => Some(b.saturating_sub(b'a').saturating_add(10)),
        b'A'..=b'F' if bits == 4 => Some(b.saturating_sub(b'A').saturating_add(10)),
        _ => None,
    }
}

fn parse_digits<'e>(
    mut ctx: PureCtx<'_, 'e>,
    s: &str,
    bits: u32,
    width: usize,
    function: &'static str,
) -> Result<Value<'e>, Stop> {
    let mut count = 0u64;
    for b in s.bytes().filter(|b| !separator(*b)) {
        if digit(b, bits).is_none() {
            return super::option(&mut ctx, None);
        }
        count = count
            .checked_add(1)
            .ok_or_else(|| Stop::Internal("digit count does not fit u64".into()))?;
    }
    let width_u64 = super::count(width)?;
    if !count.is_multiple_of(width_u64) {
        return super::option(&mut ctx, None);
    }
    let len = count
        .checked_div(width_u64)
        .ok_or_else(|| Stop::Internal("zero digit width".into()))?;
    let len = CheckedLen::bytes(len, function)?;
    // 入力と桁数を先に検査したため、確保後は失敗せず順に書ける（設計書 03-06「Bytes and ByteOrder (first release)」）。
    let value = ctx.alloc_bytes_with(len, |out| {
        let mut digits = s.bytes().filter_map(|b| digit(b, bits));
        for byte in out {
            *byte = digits
                .by_ref()
                .take(width)
                .fold(0u8, |acc, d| acc.wrapping_shl(bits) | d);
        }
    })?;
    super::option(&mut ctx, Some(value))
}

fn big_endian(order: Value<'_>) -> Result<bool, Stop> {
    match order {
        Value::Tag(CtorTag(tags::BYTE_ORDER_BIG_ENDIAN)) => Ok(true),
        Value::Tag(CtorTag(tags::BYTE_ORDER_LITTLE_ENDIAN)) => Ok(false),
        Value::Tag(_)
        | Value::Int(_)
        | Value::Int8(_)
        | Value::Int16(_)
        | Value::Int32(_)
        | Value::UInt16(_)
        | Value::UInt32(_)
        | Value::UInt64(_)
        | Value::Float32(_)
        | Value::Float(_)
        | Value::Byte(_)
        | Value::Bool(_)
        | Value::Char(_)
        | Value::Unit
        | Value::Resource(_)
        | Value::EmptyList
        | Value::EmptyMap
        | Value::EmptySet
        | Value::Obj(_) => Err(Stop::Internal("expected ByteOrder constructor".into())),
    }
}

fn byte_count(count: i64) -> Option<usize> {
    (1..=8)
        .contains(&count)
        .then(|| usize::try_from(count).ok())
        .flatten()
}

// 常に上位のバイトが先の 8 バイトに揃える。符号付きでは最上位のビットで埋める。
fn read_integer(b: &[u8], offset: i64, count: i64, big: bool, signed: bool) -> Option<[u8; 8]> {
    let count = byte_count(count)?;
    let start = usize::try_from(offset).ok()?;
    let bytes = b.get(start..start.checked_add(count)?)?;
    let high = if big { bytes.first()? } else { bytes.last()? };
    let mut out = [if signed && high & 0x80 != 0 { 0xff } else { 0 }; 8];
    if big {
        for (dst, src) in out.iter_mut().rev().zip(bytes.iter().rev()) {
            *dst = *src;
        }
    } else {
        for (dst, src) in out.iter_mut().rev().zip(bytes) {
            *dst = *src;
        }
    }
    Some(out)
}

fn write_integer<'e>(
    mut ctx: PureCtx<'_, 'e>,
    n: i64,
    count: i64,
    order: Value<'e>,
    signed: bool,
    function: &'static str,
) -> Result<Value<'e>, Stop> {
    let big = big_endian(order)?;
    let Some(count) = byte_count(count) else {
        return super::option(&mut ctx, None);
    };
    let bytes = n.to_be_bytes();
    let start = 8usize
        .checked_sub(count)
        .ok_or_else(|| Stop::Internal("integer byte count exceeds eight".into()))?;
    let bytes = bytes
        .get(start..)
        .ok_or_else(|| Stop::Internal("integer byte range missing".into()))?;
    // 読み直して値の一致を確かめることで、8 バイトの幅でもシフトの溢れを起こさない。
    let read_back = read_integer(
        bytes,
        0,
        i64::try_from(count)
            .map_err(|_| Stop::Internal("byte count does not fit Integer".into()))?,
        true,
        signed,
    )
    .ok_or_else(|| Stop::Internal("validated integer bytes cannot be read".into()))?;
    if (!signed && n < 0) || i64::from_be_bytes(read_back) != n {
        return super::option(&mut ctx, None);
    }
    let len = CheckedLen::bytes(super::count(count)?, function)?;
    let value = ctx.alloc_bytes_with(len, |out| {
        if big {
            for (dst, src) in out.iter_mut().zip(bytes) {
                *dst = *src;
            }
        } else {
            for (dst, src) in out.iter_mut().zip(bytes.iter().rev()) {
                *dst = *src;
            }
        }
    })?;
    super::option(&mut ctx, Some(value))
}

/// 部分の項目。番号は表の中の位置で決まるので、末尾以外には加えない。
pub const DECLS: &[BuiltinDecl] = &[
    empty::DECL,
    from_list::DECL,
    from_integers::DECL,
    from_hex::DECL,
    from_binary::DECL,
    to_list::DECL,
    to_hex::DECL,
    to_binary::DECL,
    length::DECL,
    get::DECL,
    slice::DECL,
    concatenate::DECL,
    read_unsigned::DECL,
    read_signed::DECL,
    from_unsigned::DECL,
    from_signed::DECL,
];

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
    // 関門: 各本体の返す値・None・符号とバイト順を守る。ヒープや整数のテストは
    // この変換の配線を通らない。組み込みの関数は関数ごとの単体テストで確かめる（設計書 07-03「Differential testing」）。
    // 似た境界は表にまとめ、本番の公開範囲や差し込み口を増やさない。
    use super::*;
    use benitoite_core::base::limits::MAX_STRING_BYTES;
    use benitoite_vm::runtime::heap::{FieldsKind, Heap, HeapConfig, ValueCtx};
    use benitoite_vm::runtime::{ResourceError, SizeUnit};
    use benitoite_vm::vm::builtin_iface::{CallCtx, Reply, arg_mismatch};

    // Rust のバイト列の入力を一度だけ VM のバイト列にし、写さない引数として渡す。
    fn held_bytes<'e>(ctx: &mut ValueCtx<'e>, b: &[u8]) -> BytesValue<'e> {
        BytesValue(ctx.alloc_bytes(b, "test").unwrap())
    }

    // 引数を先に評価してから文脈を借り直す（`PureCtx` は値の文脈を可変で借りる）。
    macro_rules! call {
        (@hold $ctx:ident, $function:path, [$($held:ident)*] $arg:expr, $($rest:expr,)*) => {{
            let held = $arg;
            call!(@hold $ctx, $function, [$($held)* held] $($rest,)*)
        }};
        (@hold $ctx:ident, $function:path, [$($held:ident)*]) => {
            $function($ctx.reborrow() $(, $held)*)
        };
        ($ctx:ident, $function:path $(, $arg:expr)* $(,)?) => {
            call!(@hold $ctx, $function, [] $($arg,)*)
        };
    }

    fn option_value<'e>(ctx: &ValueCtx<'e>, value: Value<'e>) -> Option<Value<'e>> {
        if matches!(value, Value::Tag(CtorTag(tags::OPTION_NONE))) {
            None
        } else {
            assert_eq!(
                ctx.fields_header(value),
                Some((FieldsKind::Ctor, tags::OPTION_SOME))
            );
            assert_eq!(ctx.fields_len(value), Some(1));
            Some(ctx.field(value, 0).unwrap())
        }
    }

    fn bytes_list<'e>(ctx: &mut ValueCtx<'e>, bytes: &[u8], integer: bool) -> Value<'e> {
        list::from_values(
            ctx,
            &bytes
                .iter()
                .copied()
                .map(|b| {
                    if integer {
                        Value::Int(i64::from(b))
                    } else {
                        Value::Byte(b)
                    }
                })
                .collect::<Vec<_>>(),
            "test",
        )
        .unwrap()
    }

    #[test]
    fn byte_list_construction_and_conversion() {
        Heap::new(HeapConfig::default()).epoch(|ctx| {
            let mut call = CallCtx::new(ctx, None, None, None);
            let mut pure = call.pure_ctx();
            assert_eq!(
                {
                    let built = call!(pure, empty).unwrap();
                    pure.bytes(built)
                },
                Some(&[][..])
            );
            let long = (0..4096)
                .map(|i| u8::try_from(i % 256).unwrap())
                .collect::<Vec<_>>();
            for bytes in [&[][..], &[255][..], &[0, 255][..], &long] {
                let value = call!(pure, from_list, bytes_list(&mut pure, bytes, false)).unwrap();
                assert_eq!(pure.bytes(value), Some(bytes));
                assert_eq!(
                    call!(pure, length, BytesValue(value)).unwrap(),
                    i64::try_from(bytes.len()).unwrap()
                );
                let integer_value = {
                    let built =
                        call!(pure, from_integers, bytes_list(&mut pure, bytes, true)).unwrap();
                    option_value(&pure, built)
                }
                .unwrap();
                assert_eq!(pure.bytes(integer_value), Some(bytes));
                let values = {
                    let listed =
                        call!(pure, to_list, &pure.bytes(value).unwrap().to_vec()).unwrap();
                    list::to_vec(&pure, listed)
                }
                .unwrap();
                assert_eq!(
                    values
                        .iter()
                        .map(|v| v.as_byte().unwrap())
                        .collect::<Vec<_>>(),
                    bytes
                );
            }
            for ns in [
                vec![256],
                vec![-1],
                vec![0, 255, 256],
                vec![i64::MIN],
                vec![i64::MAX],
            ] {
                let xs = list::from_values(
                    &mut pure,
                    &ns.into_iter().map(Value::Int).collect::<Vec<_>>(),
                    "test",
                )
                .unwrap();
                assert!(
                    {
                        let built = call!(pure, from_integers, xs).unwrap();
                        option_value(&pure, built)
                    }
                    .is_none()
                );
            }
        });
    }

    #[test]
    fn hex_and_binary_parse_format_and_round_trip() {
        Heap::new(HeapConfig::default()).epoch(|ctx| {
            let mut call = CallCtx::new(ctx, None, None, None);
            let mut pure = call.pure_ctx();
            for (s, expected) in [
                ("", &[][..]),
                ("_ __ ", &[][..]),
                ("00", &[0][..]),
                ("DE ad_BE ef", &[0xde, 0xad, 0xbe, 0xef][..]),
                ("f_f", &[255][..]),
            ] {
                let value = {
                    let decoded = call!(pure, from_hex, s).unwrap();
                    option_value(&pure, decoded)
                }
                .unwrap();
                assert_eq!(pure.bytes(value), Some(expected));
            }
            for (s, expected) in [
                ("", &[][..]),
                ("_ ", &[][..]),
                ("0000_0001 11111111", &[1, 255][..]),
                ("1_1_1_1_1_1_1_1", &[255][..]),
            ] {
                let value = {
                    let decoded = call!(pure, from_binary, s).unwrap();
                    option_value(&pure, decoded)
                }
                .unwrap();
                assert_eq!(pure.bytes(value), Some(expected));
            }
            for s in [
                "abc", "zz", "0", "0x12", "00\t", "00\n", "ＦＦ", "１２", "é",
            ] {
                assert!(
                    {
                        let decoded = call!(pure, from_hex, s).unwrap();
                        option_value(&pure, decoded)
                    }
                    .is_none(),
                    "{s:?}"
                );
            }
            for s in [
                "0000000",
                "000000000",
                "00000002",
                "00000000\t",
                "００００００００",
                "11111111\r",
            ] {
                assert!(
                    {
                        let decoded = call!(pure, from_binary, s).unwrap();
                        option_value(&pure, decoded)
                    }
                    .is_none(),
                    "{s:?}"
                );
            }
            for (bytes, hex, binary) in [
                (&[][..], "", ""),
                (&[0][..], "00", "00000000"),
                (&[1, 255][..], "01ff", "0000000111111111"),
                (
                    &[0xde, 0xad, 0xbe, 0xef][..],
                    "deadbeef",
                    "11011110101011011011111011101111",
                ),
            ] {
                assert_eq!(
                    {
                        let encoded = call!(pure, to_hex, bytes).unwrap();
                        pure.str(encoded)
                    },
                    Some(hex)
                );
                assert_eq!(
                    {
                        let encoded = call!(pure, to_binary, bytes).unwrap();
                        pure.str(encoded)
                    },
                    Some(binary)
                );
            }
            let bytes = (0..4096)
                .map(|i| u8::try_from(i % 256).unwrap())
                .collect::<Vec<_>>();
            let hex = call!(pure, to_hex, bytes.as_slice()).unwrap();
            let binary = call!(pure, to_binary, bytes.as_slice()).unwrap();
            // 片方だけが同じ誤りをしても往復で通らないよう、標準の書式とも照合する。
            assert_eq!(
                pure.str(hex).unwrap(),
                bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
            );
            assert_eq!(
                pure.str(binary).unwrap(),
                bytes.iter().map(|b| format!("{b:08b}")).collect::<String>()
            );
            for value in [
                {
                    let decoded =
                        call!(pure, from_hex, &pure.str(hex).unwrap().to_owned()).unwrap();
                    option_value(&pure, decoded)
                }
                .unwrap(),
                {
                    let decoded =
                        call!(pure, from_binary, &pure.str(binary).unwrap().to_owned()).unwrap();
                    option_value(&pure, decoded)
                }
                .unwrap(),
            ] {
                assert_eq!(pure.bytes(value).unwrap(), bytes);
            }
        });
    }

    // 登録した入口（`DECL.raw`）を通し、写さないバイト列の引数の各位置の種類と引数の数を確かめることを見る。
    // 誤っていれば引数の誤りを返す。
    #[test]
    fn raw_byte_reads_check_argument_types_and_arity() {
        Heap::new(HeapConfig::default()).epoch(|ctx| {
            let input = ctx.alloc_bytes(&[7, 8, 9], "test").unwrap();
            let text = ctx.alloc_str("789", "test").unwrap();
            let big = Value::Tag(CtorTag(tags::BYTE_ORDER_BIG_ENDIAN));
            let (one, two, three) = (Value::Int(1), Value::Int(2), Value::Int(3));
            let rows: [(BuiltinDecl, Vec<Value<'_>>); 5] = [
                (length::DECL, vec![input]),
                (get::DECL, vec![input, one]),
                (slice::DECL, vec![input, one, three]),
                (read_unsigned::DECL, vec![input, one, two, big]),
                (read_signed::DECL, vec![input, one, two, big]),
            ];
            for (decl, args) in &rows {
                let mut call = CallCtx::new(ctx, None, None, None);
                let Reply::Done(result) = (decl.raw)(&mut call, args).unwrap() else {
                    panic!("{} did not return a value", decl.name);
                };
                let result = if decl.name == "Bytes.length" {
                    result
                } else {
                    option_value(ctx, result).unwrap()
                };
                match decl.name {
                    "Bytes.length" => assert_eq!(result.as_int(), Some(3)),
                    "Bytes.get" => assert_eq!(result.as_byte(), Some(8)),
                    "Bytes.slice" => assert_eq!(ctx.bytes(result), Some(&[8, 9][..])),
                    _ => assert_eq!(result.as_int(), Some(0x0809), "{}", decl.name),
                }
                let mut wrong_first = args.clone();
                wrong_first[0] = text;
                let mut wrong_kind = args.clone();
                wrong_kind[0] = one;
                let mut both_wrong = wrong_first.clone();
                if let Some(second) = both_wrong.get_mut(1) {
                    *second = text;
                }
                let mut extra = args.clone();
                extra.push(one);
                let short = &args[..args.len() - 1];
                for bad in [&wrong_first[..], &wrong_kind, &both_wrong, &extra, short] {
                    let mut call = CallCtx::new(ctx, None, None, None);
                    assert_eq!(
                        (decl.raw)(&mut call, bad).err(),
                        Some(arg_mismatch(decl.name)),
                        "{} {bad:?}",
                        decl.name
                    );
                }
            }
            // 引数の変換も本体も入力を変えない。
            assert_eq!(ctx.bytes(input), Some(&[7, 8, 9][..]));
        });
    }

    // 本体の誤り（バイト順でない `order`）と引数の変換の誤りを組み合わせ、全ての引数の種類と数を確かめてから
    // 本体を走らせることを見る。二つ目より後の引数だけが誤りの場合も、変換の誤りになる。
    #[test]
    fn raw_byte_reads_check_every_argument_before_the_body() {
        Heap::new(HeapConfig::default()).epoch(|ctx| {
            let input = ctx.alloc_bytes(&[7, 8, 9], "test").unwrap();
            let text = ctx.alloc_str("789", "test").unwrap();
            let (one, two, three) = (Value::Int(1), Value::Int(2), Value::Int(3));
            let not_order = Value::Unit;
            let body = Stop::Internal("expected ByteOrder constructor".into());
            for decl in [read_unsigned::DECL, read_signed::DECL] {
                let rows: [(Vec<Value<'_>>, Stop); 5] = [
                    (vec![input, one, two, not_order], body.clone()),
                    (vec![text, one, two, not_order], arg_mismatch(decl.name)),
                    (vec![input, text, two, not_order], arg_mismatch(decl.name)),
                    (vec![input, one, text, not_order], arg_mismatch(decl.name)),
                    (
                        vec![input, one, two, not_order, one],
                        arg_mismatch(decl.name),
                    ),
                ];
                for (args, expected) in rows {
                    let mut call = CallCtx::new(ctx, None, None, None);
                    assert_eq!(
                        (decl.raw)(&mut call, &args).err(),
                        Some(expected),
                        "{} {args:?}",
                        decl.name
                    );
                }
            }
            for (decl, args) in [
                (get::DECL, vec![input, text]),
                (slice::DECL, vec![input, text, three]),
                (slice::DECL, vec![input, one, text]),
            ] {
                let mut call = CallCtx::new(ctx, None, None, None);
                assert_eq!(
                    (decl.raw)(&mut call, &args).err(),
                    Some(arg_mismatch(decl.name)),
                    "{} {args:?}",
                    decl.name
                );
            }
            assert_eq!(ctx.bytes(input), Some(&[7, 8, 9][..]));
        });
    }

    #[test]
    fn get_slice_boundaries_and_concatenation() {
        Heap::new(HeapConfig::default()).epoch(|ctx| {
            let mut call = CallCtx::new(ctx, None, None, None);
            let mut pure = call.pure_ctx();
            for bytes in [&[][..], &[255][..], &[0, 255][..]] {
                let len = i64::try_from(bytes.len()).unwrap();
                let input = held_bytes(&mut pure, bytes);
                for (i, expected) in [
                    (-1, None),
                    (0, bytes.first().copied()),
                    (len - 1, bytes.last().copied()),
                    (len, None),
                    (len + 1, None),
                    (i64::MAX, None),
                ] {
                    let result = {
                        let item = call!(pure, get, input, i).unwrap();
                        option_value(&pure, item)
                    }
                    .map(|v| v.as_byte().unwrap());
                    assert_eq!(result, expected);
                }
                for (start, stop, expected) in [
                    (0, 0, Some(&[][..])),
                    (0, len, Some(bytes)),
                    (len, len, Some(&[][..])),
                    (-1, len, None),
                    (0, -1, None),
                    (1, 0, None),
                    (0, len + 1, None),
                    (len + 1, len + 1, None),
                    (0, i64::MAX, None),
                ] {
                    let result = {
                        let part = call!(pure, slice, input, start, stop).unwrap();
                        option_value(&pure, part)
                    };
                    assert_eq!(result.map(|v| pure.bytes(v).unwrap()), expected);
                }
            }
            let long = vec![0x5a; 4096];
            let suffix = vec![0xff; 4096];
            let joined = call!(pure, concatenate, long.as_slice(), suffix.as_slice()).unwrap();
            let expected = long.iter().chain(&suffix).copied().collect::<Vec<_>>();
            assert_eq!(pure.bytes(joined).unwrap(), expected);
            let part = {
                let part = call!(pure, slice, BytesValue(joined), 4096, 8192).unwrap();
                option_value(&pure, part)
            }
            .unwrap();
            assert_eq!(pure.bytes(part).unwrap(), suffix);
            assert_eq!(
                {
                    let read = call!(pure, get, BytesValue(joined), 8191).unwrap();
                    option_value(&pure, read)
                }
                .unwrap()
                .as_byte(),
                Some(0xff)
            );
            let source = [0, 1, 2, 255];
            let part = {
                let input = held_bytes(&mut pure, &source);
                let part = call!(pure, slice, input, 1, 3).unwrap();
                option_value(&pure, part)
            }
            .unwrap();
            assert_eq!(pure.bytes(part), Some(&[1, 2][..]));
            for (a, b, expected) in [
                (&[][..], &[][..], &[][..]),
                (&[][..], &[1][..], &[1][..]),
                (&[1][..], &[][..], &[1][..]),
                (&[0, 255][..], &[1, 2][..], &[0, 255, 1, 2][..]),
            ] {
                assert_eq!(
                    {
                        let joined = call!(pure, concatenate, a, b).unwrap();
                        pure.bytes(joined)
                    },
                    Some(expected)
                );
            }
        });
    }

    #[test]
    fn integers_all_widths_orders_and_limits() {
        Heap::new(HeapConfig::default()).epoch(|ctx| {
            let mut call = CallCtx::new(ctx, None, None, None);
            let mut pure = call.pure_ctx();
            for order in [
                Value::Tag(CtorTag(tags::BYTE_ORDER_BIG_ENDIAN)),
                Value::Tag(CtorTag(tags::BYTE_ORDER_LITTLE_ENDIAN)),
            ] {
                let big = matches!(order, Value::Tag(CtorTag(tags::BYTE_ORDER_BIG_ENDIAN)));
                for count in 1..=8i64 {
                    let bits = count * 8;
                    let unsigned_max = if count == 8 {
                        i64::MAX
                    } else {
                        i64::try_from((1i128 << bits) - 1).unwrap()
                    };
                    for n in [0, 1, unsigned_max] {
                        let value = {
                            let built = call!(pure, from_unsigned, n, count, order).unwrap();
                            option_value(&pure, built)
                        }
                        .unwrap();
                        let bytes = pure.bytes(value).unwrap().to_vec();
                        let full = if big {
                            n.to_be_bytes()
                        } else {
                            n.to_le_bytes()
                        };
                        let expected = if big {
                            &full[8 - usize::try_from(count).unwrap()..]
                        } else {
                            &full[..usize::try_from(count).unwrap()]
                        };
                        assert_eq!(bytes, expected);
                        let got = {
                            let read =
                                call!(pure, read_unsigned, BytesValue(value), 0, count, order)
                                    .unwrap();
                            option_value(&pure, read)
                        }
                        .unwrap();
                        assert_eq!(got.as_int(), Some(n));
                        let mut padded = vec![99];
                        padded.extend_from_slice(&bytes);
                        padded.push(99);
                        let input = held_bytes(&mut pure, &padded);
                        let got = {
                            let read = call!(pure, read_unsigned, input, 1, count, order).unwrap();
                            option_value(&pure, read)
                        }
                        .unwrap();
                        assert_eq!(got.as_int(), Some(n));
                    }
                    assert!(
                        {
                            let built = call!(pure, from_unsigned, -1, count, order).unwrap();
                            option_value(&pure, built)
                        }
                        .is_none()
                    );
                    if count < 8 {
                        assert!(
                            {
                                let encoded =
                                    call!(pure, from_unsigned, unsigned_max + 1, count, order)
                                        .unwrap();
                                option_value(&pure, encoded)
                            }
                            .is_none()
                        );
                    }
                    let signed_min = i64::try_from(-(1i128 << (bits - 1))).unwrap();
                    let signed_max = i64::try_from((1i128 << (bits - 1)) - 1).unwrap();
                    for n in [signed_min, -1, 0, 1, signed_max] {
                        let value = {
                            let built = call!(pure, from_signed, n, count, order).unwrap();
                            option_value(&pure, built)
                        }
                        .unwrap();
                        let bytes = pure.bytes(value).unwrap().to_vec();
                        let full = if big {
                            n.to_be_bytes()
                        } else {
                            n.to_le_bytes()
                        };
                        let expected = if big {
                            &full[8 - usize::try_from(count).unwrap()..]
                        } else {
                            &full[..usize::try_from(count).unwrap()]
                        };
                        assert_eq!(bytes, expected);
                        let got = {
                            let read = call!(pure, read_signed, BytesValue(value), 0, count, order)
                                .unwrap();
                            option_value(&pure, read)
                        }
                        .unwrap();
                        assert_eq!(got.as_int(), Some(n));
                    }
                    if count < 8 {
                        for n in [signed_min - 1, signed_max + 1] {
                            assert!(
                                {
                                    let built = call!(pure, from_signed, n, count, order).unwrap();
                                    option_value(&pure, built)
                                }
                                .is_none()
                            );
                        }
                    }
                }
                let zeros = held_bytes(&mut pure, &[0; 8]);
                for count in [i64::MIN, -1, 0, 9, i64::MAX] {
                    assert!(
                        {
                            let built = call!(pure, from_unsigned, 0, count, order).unwrap();
                            option_value(&pure, built)
                        }
                        .is_none()
                    );
                    assert!(
                        {
                            let built = call!(pure, from_signed, 0, count, order).unwrap();
                            option_value(&pure, built)
                        }
                        .is_none()
                    );
                    assert!(
                        {
                            let read = call!(pure, read_unsigned, zeros, 0, count, order).unwrap();
                            option_value(&pure, read)
                        }
                        .is_none()
                    );
                    assert!(
                        {
                            let read = call!(pure, read_signed, zeros, 0, count, order).unwrap();
                            option_value(&pure, read)
                        }
                        .is_none()
                    );
                }
                for (offset, count) in [(-1, 1), (8, 1), (9, 1), (1, 8), (i64::MAX, 8)] {
                    assert!(
                        {
                            let read =
                                call!(pure, read_unsigned, zeros, offset, count, order).unwrap();
                            option_value(&pure, read)
                        }
                        .is_none()
                    );
                    assert!(
                        {
                            let read =
                                call!(pure, read_signed, zeros, offset, count, order).unwrap();
                            option_value(&pure, read)
                        }
                        .is_none()
                    );
                }
                let high = if big {
                    [0x80, 0, 0, 0, 0, 0, 0, 0]
                } else {
                    [0, 0, 0, 0, 0, 0, 0, 0x80]
                };
                let high = held_bytes(&mut pure, &high);
                let ones = held_bytes(&mut pure, &[255; 8]);
                assert!(
                    {
                        let read = call!(pure, read_unsigned, high, 0, 8, order).unwrap();
                        option_value(&pure, read)
                    }
                    .is_none()
                );
                assert!(
                    {
                        let read = call!(pure, read_unsigned, ones, 0, 8, order).unwrap();
                        option_value(&pure, read)
                    }
                    .is_none()
                );
                assert_eq!(
                    {
                        let read = call!(pure, read_signed, high, 0, 8, order).unwrap();
                        option_value(&pure, read)
                    }
                    .unwrap()
                    .as_int(),
                    Some(i64::MIN)
                );
                let bytes = if big {
                    &[1, 2, 3, 4][..]
                } else {
                    &[4, 3, 2, 1][..]
                };
                let input = held_bytes(&mut pure, bytes);
                assert_eq!(
                    {
                        let read = call!(pure, read_unsigned, input, 0, 4, order).unwrap();
                        option_value(&pure, read)
                    }
                    .unwrap()
                    .as_int(),
                    Some(0x01020304)
                );
                assert_eq!(
                    {
                        let read = call!(pure, read_signed, input, 0, 4, order).unwrap();
                        option_value(&pure, read)
                    }
                    .unwrap()
                    .as_int(),
                    Some(0x01020304)
                );
            }
        });
    }

    #[test]
    fn encoded_and_concatenated_lengths_reject_large_results() {
        for (function, result, size) in [
            (
                "Bytes.concatenate",
                checked_concat_len(MAX_STRING_BYTES, 1),
                MAX_STRING_BYTES + 1,
            ),
            (
                "Bytes.toHex",
                checked_encoded_len(MAX_STRING_BYTES, 2, "Bytes.toHex"),
                MAX_STRING_BYTES * 2,
            ),
            (
                "Bytes.toBinary",
                checked_encoded_len(MAX_STRING_BYTES, 8, "Bytes.toBinary"),
                MAX_STRING_BYTES * 8,
            ),
            (
                "Bytes.concatenate",
                checked_concat_len(u64::MAX, 1),
                u64::MAX,
            ),
            (
                "Bytes.toHex",
                checked_encoded_len(u64::MAX, 2, "Bytes.toHex"),
                u64::MAX,
            ),
        ] {
            assert_eq!(
                result.unwrap_err(),
                Stop::Resource(ResourceError::ValueTooLarge {
                    function,
                    size,
                    unit: SizeUnit::Bytes,
                    limit: MAX_STRING_BYTES,
                })
            );
        }
        assert_eq!(checked_concat_len(2, 3).unwrap().get(), 5);
        assert_eq!(checked_encoded_len(3, 2, "Bytes.toHex").unwrap().get(), 6);
        assert_eq!(
            checked_encoded_len(3, 8, "Bytes.toBinary").unwrap().get(),
            24
        );
    }
}
