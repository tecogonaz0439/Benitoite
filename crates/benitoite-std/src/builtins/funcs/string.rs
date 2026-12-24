//! 文字列の位置・分割・構築（設計書 01-04「String」、03-06「String」）。
//! 名前・権限・引数の数は標準ライブラリのソースの宣言と一致させる
//! （設計書 02-04「Storing standard library source」）。番号は表の中の位置で決まるので、DECLS の中の位置は変えない。

use benitoite_core::base::display_width::{self as width_algorithm, WidthMode};
use benitoite_core::base::limits::MAX_STRING_BYTES;
use benitoite_core::builtin_catalog::table::tags;
use benitoite_core::string_pattern::{ParseErrorReason, RegexArena, matches_pattern, parse};
use benitoite_vm::runtime::ResourceError;
use benitoite_vm::runtime::SizeUnit;
use benitoite_vm::runtime::Stop;
use benitoite_vm::runtime::heap::StrBuf;
use benitoite_vm::runtime::heap::Value;
use benitoite_vm::runtime::heap::{CheckedLen, FieldsKind, ValueCtx};
use benitoite_vm::vm::builtin_iface::{ArgHeld, BuiltinDecl, FromArg, PureCtx, builtin};

/// 中身を写さずに受ける文字列の引数（バイト列の `BytesValue` と同じ形）。種類と世代の検査は `&str` の引数と
/// 同じ所（引数の変換の順）で行い、中身は関数の中で文脈から短く借りて、要る値（長さ・数・位置・真偽値・文字）だけを
/// 取り出してから結果を作る。
#[derive(Clone, Copy)]
pub struct StrValue<'e>(pub(super) Value<'e>);

impl<'c, 'e> FromArg<'c, 'e> for StrValue<'e> {
    type Held = StrValue<'e>;
    fn hold(values: &ValueCtx<'e>, v: Value<'e>) -> Option<StrValue<'e>> {
        values.str(v).map(|_| StrValue(v))
    }
}

impl<'a, 'e> ArgHeld<'a> for StrValue<'e> {
    type Out = StrValue<'e>;
    fn lend(&'a self) -> StrValue<'e> {
        *self
    }
}

// 変換で種類と世代を確かめた引数を、文脈から借りて読む。
fn read_str<'c, 'e>(ctx: &'c ValueCtx<'e>, s: StrValue<'e>) -> Result<&'c str, Stop> {
    ctx.str(s.0)
        .ok_or_else(|| Stop::Internal("String expected String".into()))
}

builtin! {
    /// `String.byteLength` の本体。
    name = "String.byteLength",
    pure fn byte_length(ctx, s: StrValue<'e>) -> i64 {
        super::integer_count(read_str(&ctx, s)?.len())
    }
}

builtin! {
    /// `String.characterCount` の本体。
    name = "String.characterCount",
    pure fn character_count(ctx, s: StrValue<'e>) -> i64 {
        super::integer_count(read_str(&ctx, s)?.chars().count())
    }
}

/// `String.byteSlice` の本体の、引数の中身を借りて受ける Rust の関数。
/// 宣言の表の入口（`byte_slice::DECL`）と結果・誤り・確保の数が同じである。
pub fn byte_slice<'c, 'e>(
    mut ctx: PureCtx<'c, 'e>,
    s: &'c str,
    start: i64,
    end: i64,
) -> Result<Value<'e>, Stop> {
    let value = match (usize::try_from(start), usize::try_from(end)) {
        (Ok(start), Ok(end)) => s
            .get(start..end)
            .map(|s| ctx.alloc_str(s, "String.byteSlice"))
            .transpose()?,
        _ => None,
    };
    super::option(&mut ctx, value)
}

/// `String.byteSlice` の宣言。VM は、元の文字列の値の部分を写して作る入口（`sliced`）を呼ぶ。
pub mod byte_slice {
    pub const DECL: super::BuiltinDecl = super::sliced::byte_slice::DECL;
}

/// `String.characterSlice` の本体の、引数の中身を借りて受ける Rust の関数。
/// 宣言の表の入口（`character_slice::DECL`）と結果・誤り・確保の数が同じである。
pub fn character_slice<'c, 'e>(
    mut ctx: PureCtx<'c, 'e>,
    s: &'c str,
    start: i64,
    end: i64,
) -> Result<Value<'e>, Stop> {
    let (Ok(start), Ok(end)) = (usize::try_from(start), usize::try_from(end)) else {
        return super::option(&mut ctx, None);
    };
    if end < start || end > s.chars().count() {
        return super::option(&mut ctx, None);
    }
    let offset = |i| {
        s.char_indices()
            .nth(i)
            .map_or(s.len(), |(offset, _)| offset)
    };
    let slice = s
        .get(offset(start)..offset(end))
        .ok_or_else(|| Stop::Internal("validated character slice out of bounds".into()))?;
    let value = Some(ctx.alloc_str(slice, "String.characterSlice")?);
    super::option(&mut ctx, value)
}

/// `String.characterSlice` の宣言。VM は、元の文字列の値の部分を写して作る入口（`sliced`）を呼ぶ。
pub mod character_slice {
    pub const DECL: super::BuiltinDecl = super::sliced::character_slice::DECL;
}

builtin! {
    /// `String.characterAt` の本体。
    name = "String.characterAt",
    pure fn character_at(ctx, s: StrValue<'e>, i: i64) -> Value<'e> {
        // 文字を数える走査は前と同じで、引数の中身を写さないだけである。
        let c = {
            let s = read_str(&ctx, s)?;
            usize::try_from(i).ok().and_then(|i| s.chars().nth(i))
        };
        super::option(&mut ctx, c.map(Value::Char))
    }
}

builtin! {
    /// `String.isEmpty` の本体。
    name = "String.isEmpty",
    pure fn is_empty(ctx, s: StrValue<'e>) -> bool {
        Ok(read_str(&ctx, s)?.is_empty())
    }
}

builtin! {
    /// `String.contains` の本体。
    name = "String.contains",
    pure fn contains(ctx, s: StrValue<'e>, sub: StrValue<'e>) -> bool {
        Ok(read_str(&ctx, s)?.contains(read_str(&ctx, sub)?))
    }
}

builtin! {
    /// `String.startsWith` の本体。
    name = "String.startsWith",
    pure fn starts_with(ctx, s: StrValue<'e>, sub: StrValue<'e>) -> bool {
        Ok(read_str(&ctx, s)?.starts_with(read_str(&ctx, sub)?))
    }
}

builtin! {
    /// `String.endsWith` の本体。
    name = "String.endsWith",
    pure fn ends_with(ctx, s: StrValue<'e>, sub: StrValue<'e>) -> bool {
        Ok(read_str(&ctx, s)?.ends_with(read_str(&ctx, sub)?))
    }
}

builtin! {
    /// `String.byteIndexOf` の本体。
    name = "String.byteIndexOf",
    pure fn byte_index_of(ctx, s: StrValue<'e>, sub: StrValue<'e>) -> Value<'e> {
        let found = read_str(&ctx, s)?.find(read_str(&ctx, sub)?);
        let i = found.map(super::integer_count).transpose()?;
        super::option(&mut ctx, i.map(Value::Int))
    }
}

/// `String.split` の本体の、引数の中身を借りて受ける Rust の関数。
/// 宣言の表の入口（`split::DECL`）と結果・誤り・確保の数が同じである。
pub fn split<'c, 'e>(
    mut ctx: PureCtx<'c, 'e>,
    s: &'c str,
    sep: &'c str,
) -> Result<Value<'e>, Stop> {
    let n = if sep.is_empty() {
        s.chars().count()
    } else {
        s.split(sep).count()
    };
    CheckedLen::elements(super::count(n)?, "String.split")?;
    let mut items = Vec::with_capacity(n);
    if sep.is_empty() {
        for c in s.chars() {
            let mut buf = [0; 4];
            items.push(ctx.alloc_str(c.encode_utf8(&mut buf), "String.split")?);
        }
    } else {
        for part in s.split(sep) {
            items.push(ctx.alloc_str(part, "String.split")?);
        }
    }
    benitoite_vm::runtime::list::from_values(&mut ctx, &items, "String.split")
}

/// `String.split` の宣言。VM は、元の文字列の値の部分を写して作る入口（`sliced`）を呼ぶ。
pub mod split {
    pub const DECL: super::BuiltinDecl = super::sliced::split::DECL;
}

/// `String.lines` の本体の、引数の中身を借りて受ける Rust の関数。
/// 宣言の表の入口（`lines::DECL`）と結果・誤り・確保の数が同じである。
pub fn lines<'c, 'e>(mut ctx: PureCtx<'c, 'e>, s: &'c str) -> Result<Value<'e>, Stop> {
    let n = line_parts(s).count();
    CheckedLen::elements(super::count(n)?, "String.lines")?;
    let mut items = Vec::with_capacity(n);
    for part in line_parts(s) {
        items.push(ctx.alloc_str(part, "String.lines")?);
    }
    benitoite_vm::runtime::list::from_values(&mut ctx, &items, "String.lines")
}

/// `String.lines` の宣言。VM は、元の文字列の値の部分を写して作る入口（`sliced`）を呼ぶ。
pub mod lines {
    pub const DECL: super::BuiltinDecl = super::sliced::lines::DECL;
}

// Console も同じ区切り規則を使い、末尾の LF と単独の CR の扱いを揃える
// （設計書 03-07「Common rules」）。
pub(super) fn line_parts(s: &str) -> impl Iterator<Item = &str> {
    s.split_terminator('\n')
        .map(|part| part.strip_suffix('\r').unwrap_or(part))
}

builtin! {
    /// `String.join` の本体。
    name = "String.join",
    pure fn join(ctx, xs: Value<'e>, sep: &'c str) -> Value<'e> {
        let items = benitoite_vm::runtime::list::to_vec(&ctx, xs)?;
        let mut size = 0u64;
        for item in &items {
            let s = ctx
                .str(*item)
                .ok_or_else(|| Stop::Internal("String.join expected String elements".into()))?;
            size = size
                .checked_add(super::count(s.len())?)
                .ok_or_else(|| too_large("String.join"))?;
        }
        let separators = super::count(items.len().saturating_sub(1))?
            .checked_mul(super::count(sep.len())?)
            .ok_or_else(|| too_large("String.join"))?;
        let size = size
            .checked_add(separators)
            .ok_or_else(|| too_large("String.join"))?;
        CheckedLen::bytes(size, "String.join")?;
        let mut buf = StrBuf::new("String.join");
        for (i, item) in items.into_iter().enumerate() {
            if i != 0 {
                buf.push_str(sep)?;
            }
            buf.push_str(
                ctx.str(item)
                    .ok_or_else(|| Stop::Internal("String.join expected String elements".into()))?,
            )?;
        }
        ctx.alloc_str_buf(buf)
    }
}

/// `String.trim` の本体の、引数の中身を借りて受ける Rust の関数。
/// 宣言の表の入口（`trim::DECL`）と結果・誤り・確保の数が同じである。
pub fn trim<'c, 'e>(mut ctx: PureCtx<'c, 'e>, s: &'c str) -> Result<Value<'e>, Stop> {
    ctx.alloc_str(s.trim_matches(super::ascii_whitespace), "String.trim")
}

/// `String.trim` の宣言。VM は、元の文字列の値の部分を写して作る入口（`sliced`）を呼ぶ。
pub mod trim {
    pub const DECL: super::BuiltinDecl = super::sliced::trim::DECL;
}

builtin! {
    /// `String.replace` の本体。
    name = "String.replace",
    pure fn replace(ctx, s: &'c str, old: &'c str, new: &'c str) -> Value<'e> {
        if old.is_empty() {
            return ctx.alloc_str(s, "String.replace");
        }
        // 出現を数えてから結果の大きさを確かめる（設計書 02-09「Single-operation value size limits」）。
        let n = super::count(s.matches(old).count())?;
        let removed = n
            .checked_mul(super::count(old.len())?)
            .ok_or_else(|| too_large("String.replace"))?;
        let added = n
            .checked_mul(super::count(new.len())?)
            .ok_or_else(|| too_large("String.replace"))?;
        let size = super::count(s.len())?
            .checked_sub(removed)
            .and_then(|n| n.checked_add(added))
            .ok_or_else(|| too_large("String.replace"))?;
        CheckedLen::bytes(size, "String.replace")?;
        ctx.alloc_str(&s.replace(old, new), "String.replace")
    }
}

builtin! {
    /// `String.repeat` の本体。
    name = "String.repeat",
    pure fn repeat(ctx, s: &'c str, n: i64) -> Value<'e> {
        if n <= 0 || s.is_empty() {
            return ctx.alloc_str("", "String.repeat");
        }
        let n = u64::try_from(n)
            .map_err(|_| Stop::Internal("positive repeat count out of bounds".into()))?;
        let size = super::count(s.len())?
            .checked_mul(n)
            .ok_or_else(|| too_large("String.repeat"))?;
        CheckedLen::bytes(size, "String.repeat")?;
        let n =
            usize::try_from(n).map_err(|_| Stop::Internal("repeat count does not fit usize".into()))?;
        ctx.alloc_str(&s.repeat(n), "String.repeat")
    }
}

builtin! {
    /// `String.characters` の本体。
    name = "String.characters",
    pure fn characters(ctx, s: &'c str) -> Value<'e> {
        CheckedLen::elements(super::count(s.chars().count())?, "String.characters")?;
        let items = s.chars().map(Value::Char).collect::<Vec<_>>();
        benitoite_vm::runtime::list::from_values(&mut ctx, &items, "String.characters")
    }
}

builtin! {
    /// `String.fromCharacters` の本体。
    name = "String.fromCharacters",
    pure fn from_characters(ctx, xs: Value<'e>) -> Value<'e> {
        let items = benitoite_vm::runtime::list::to_vec(&ctx, xs)?;
        let mut size = 0u64;
        for item in &items {
            let Value::Char(c) = item else {
                return Err(Stop::Internal(
                    "String.fromCharacters expected Character elements".into(),
                ));
            };
            size = size
                .checked_add(super::count(c.len_utf8())?)
                .ok_or_else(|| too_large("String.fromCharacters"))?;
        }
        CheckedLen::bytes(size, "String.fromCharacters")?;
        let mut buf = StrBuf::new("String.fromCharacters");
        for item in items {
            let Value::Char(c) = item else {
                return Err(Stop::Internal(
                    "String.fromCharacters expected Character elements".into(),
                ));
            };
            buf.push_char(c)?;
        }
        ctx.alloc_str_buf(buf)
    }
}

fn too_large(function: &'static str) -> Stop {
    Stop::Resource(ResourceError::ValueTooLarge {
        function,
        size: u64::MAX,
        unit: SizeUnit::Bytes,
        limit: MAX_STRING_BYTES,
    })
}

builtin! {
    /// `String.charactersIn` の本体。
    name = "String.charactersIn",
    pure fn characters_in(ctx, text: &'c str, minimum: char, maximum: char) -> bool {
        let _ = ctx;
        Ok(text.chars().all(|character| minimum <= character && character <= maximum))
    }
}

builtin! {
    /// `String.isPattern` の本体。
    name = "String.isPattern",
    pure fn is_pattern(ctx, text: &'c str) -> bool {
        let _ = ctx;
        Ok(parse(&mut RegexArena::new(), text).is_ok())
    }
}

builtin! {
    /// `String.matches` の本体。
    name = "String.matches",
    pure fn matches(ctx, text: &'c str, pattern: &'c str) -> bool {
        let _ = ctx;
        Ok(matches_pattern(&mut RegexArena::new(), pattern, text))
    }
}

fn parse_error_reason(reason: ParseErrorReason) -> i64 {
    match reason {
        ParseErrorReason::Malformed => 1,
        ParseErrorReason::OutsideDialect => 2,
        ParseErrorReason::NestedQuantifier => 3,
        ParseErrorReason::RepeatLimit => 4,
        ParseErrorReason::SizeLimit => 5,
        ParseErrorReason::DepthLimit => 6,
    }
}

builtin! {
    /// `String.inspectPattern` の本体。誤りの位置と理由の番号を返す。
    name = "String.inspectPattern",
    pure fn inspect_pattern(ctx, text: &'c str) -> Value<'e> {
        let (position, reason) = match parse(&mut RegexArena::new(), text) {
            Ok(_) => (0, 0),
            Err(error) => (
                i64::try_from(error.position)
                    .map_err(|_| Stop::Internal("pattern position out of range".into()))?,
                parse_error_reason(error.reason),
            ),
        };
        ctx.alloc_fields(
            FieldsKind::Ctor,
            tags::PAIR,
            &[Value::Int(position), Value::Int(reason)],
        )
    }
}

// 宣言の表から VM が呼ぶ、部分の文字列を作る五つの関数の入口。引数の文字列は写さずに受け（種類と世代の検査は
// `&str` の引数と同じ所で行う）、部分のバイトの範囲を文脈から短く借りた中身で求め、借用を終えてから
// `ValueCtx::alloc_str_slice` で部分だけを写して確保する。結果・誤り・その順・確保の数は、同じ名前の Rust の関数と同じである。
mod sliced {
    use super::*;

    // `lines`・`split` が一度の借用で求める範囲の数。範囲は固定の大きさの塊に溜め、塊ごとに借り直す。
    const CHUNK: usize = 64;

    fn add(a: usize, b: usize) -> Result<usize, Stop> {
        a.checked_add(b)
            .ok_or_else(|| Stop::Internal("string part offset overflows usize".into()))
    }

    fn part_missing(function: &'static str) -> Stop {
        Stop::Internal(format!("{function} computed a part outside its input"))
    }

    // `rest`（元の文字列の `base` の位置から後）を `str::split`（`sep` が空なら文字ごと）と同じ規則で分けた部分の
    // 範囲（元の中のバイトの位置）を、`out` の先頭から埋まるか部分が尽きるまで書く。書いた数と、次の部分の
    // 始まりの位置を返す。区切りの探索は左から重ならずに行うので、次の部分の始まりから分け直しても同じ部分が続く。
    fn split_ranges(
        rest: &str,
        base: usize,
        sep: &str,
        out: &mut [(usize, usize)],
    ) -> Result<(usize, usize), Stop> {
        let (mut written, mut next) = (0, base);
        if sep.is_empty() {
            for (slot, (offset, c)) in out.iter_mut().zip(rest.char_indices()) {
                let start = add(base, offset)?;
                next = add(start, c.len_utf8())?;
                *slot = (start, next);
                written = add(written, 1)?;
            }
        } else {
            for (slot, part) in out.iter_mut().zip(rest.split(sep)) {
                let end = add(next, part.len())?;
                *slot = (next, end);
                next = add(end, sep.len())?;
                written = add(written, 1)?;
            }
        }
        Ok((written, next))
    }

    // `line_parts` と同じ規則（`split_terminator('\n')` と末尾の `'\r'` の除去）で、`split_ranges` と同じく書く。
    fn line_ranges(
        rest: &str,
        base: usize,
        out: &mut [(usize, usize)],
    ) -> Result<(usize, usize), Stop> {
        let (mut written, mut next) = (0, base);
        for (slot, part) in out.iter_mut().zip(rest.split_terminator('\n')) {
            let content = part.strip_suffix('\r').unwrap_or(part).len();
            *slot = (next, add(next, content)?);
            next = add(add(next, part.len())?, 1)?;
            written = add(written, 1)?;
        }
        Ok((written, next))
    }

    // `n` 個の部分を塊ごとに求めて確保し、リストにする。`fill` は元の中身と次の部分の始まりの位置と書く先を受け、
    // `split_ranges` と同じく書いた数と次の始まりを返す。
    fn collect_parts<'c, 'e>(
        ctx: &mut PureCtx<'c, 'e>,
        source: StrValue<'e>,
        n: usize,
        function: &'static str,
        mut fill: impl FnMut(
            &ValueCtx<'e>,
            usize,
            &mut [(usize, usize)],
        ) -> Result<(usize, usize), Stop>,
    ) -> Result<Value<'e>, Stop> {
        let mut items = Vec::with_capacity(n);
        let mut ranges = [(0_usize, 0_usize); CHUNK];
        let mut next = 0;
        while items.len() < n {
            let want = n.saturating_sub(items.len()).min(CHUNK);
            let out = ranges
                .get_mut(..want)
                .ok_or_else(|| part_missing(function))?;
            let (written, after) = fill(ctx, next, out)?;
            if written == 0 {
                return Err(part_missing(function));
            }
            next = after;
            for &(start, end) in ranges
                .get(..written)
                .ok_or_else(|| part_missing(function))?
            {
                let part = ctx
                    .alloc_str_slice(source.0, start..end, function)?
                    .ok_or_else(|| part_missing(function))?;
                items.push(part);
            }
        }
        benitoite_vm::runtime::list::from_values(ctx, &items, function)
    }

    builtin! {
        /// `String.byteSlice` の本体。
        name = "String.byteSlice",
        pure fn byte_slice(ctx, s: StrValue<'e>, start: i64, end: i64) -> Value<'e> {
            let value = match (usize::try_from(start), usize::try_from(end)) {
                (Ok(start), Ok(end)) => ctx.alloc_str_slice(s.0, start..end, "String.byteSlice")?,
                _ => None,
            };
            super::super::option(&mut ctx, value)
        }
    }

    builtin! {
        /// `String.characterSlice` の本体。
        name = "String.characterSlice",
        pure fn character_slice(ctx, s: StrValue<'e>, start: i64, end: i64) -> Value<'e> {
            let (Ok(start), Ok(end)) = (usize::try_from(start), usize::try_from(end)) else {
                return super::super::option(&mut ctx, None);
            };
            let range = {
                let s = read_str(&ctx, s)?;
                if end < start || end > s.chars().count() {
                    None
                } else {
                    let offset = |i| {
                        s.char_indices()
                            .nth(i)
                            .map_or(s.len(), |(offset, _)| offset)
                    };
                    Some(offset(start)..offset(end))
                }
            };
            let Some(range) = range else {
                return super::super::option(&mut ctx, None);
            };
            let value = ctx
                .alloc_str_slice(s.0, range, "String.characterSlice")?
                .ok_or_else(|| Stop::Internal("validated character slice out of bounds".into()))?;
            super::super::option(&mut ctx, Some(value))
        }
    }

    builtin! {
        /// `String.split` の本体。
        name = "String.split",
        pure fn split(ctx, s: StrValue<'e>, sep: StrValue<'e>) -> Value<'e> {
            let n = {
                let (s, sep) = (read_str(&ctx, s)?, read_str(&ctx, sep)?);
                if sep.is_empty() {
                    s.chars().count()
                } else {
                    s.split(sep).count()
                }
            };
            CheckedLen::elements(super::super::count(n)?, "String.split")?;
            collect_parts(&mut ctx, s, n, "String.split", |values, next, out| {
                let text = values
                    .str(s.0)
                    .ok_or_else(|| Stop::Internal("String expected String".into()))?;
                let sep = values
                    .str(sep.0)
                    .ok_or_else(|| Stop::Internal("String expected String".into()))?;
                let rest = text.get(next..).ok_or_else(|| part_missing("String.split"))?;
                split_ranges(rest, next, sep, out)
            })
        }
    }

    builtin! {
        /// `String.lines` の本体。
        name = "String.lines",
        pure fn lines(ctx, s: StrValue<'e>) -> Value<'e> {
            let n = line_parts(read_str(&ctx, s)?).count();
            CheckedLen::elements(super::super::count(n)?, "String.lines")?;
            collect_parts(&mut ctx, s, n, "String.lines", |values, next, out| {
                let text = values
                    .str(s.0)
                    .ok_or_else(|| Stop::Internal("String expected String".into()))?;
                let rest = text.get(next..).ok_or_else(|| part_missing("String.lines"))?;
                line_ranges(rest, next, out)
            })
        }
    }

    builtin! {
        /// `String.trim` の本体。
        name = "String.trim",
        pure fn trim(ctx, s: StrValue<'e>) -> Value<'e> {
            let range = {
                let s = read_str(&ctx, s)?;
                let rest = s.trim_start_matches(super::super::ascii_whitespace);
                let start = s.len().saturating_sub(rest.len());
                start..add(start, rest.trim_end_matches(super::super::ascii_whitespace).len())?
            };
            ctx.alloc_str_slice(s.0, range, "String.trim")?
                .ok_or_else(|| Stop::Internal("String.trim computed a part outside its input".into()))
        }
    }

    // 宣言の表の入口と、中身を借りた引数で受ける同じ名前の Rust の関数を、同じ入力で比べる。結果の中身、誤り、
    // 確保の数・量・頂点が同じであることを確かめる。塊の境目、多バイトの UTF-8、空文字列、`\r\n` と末尾の改行、
    // 空の区切り、重なりうる区切りを含める。
    #[cfg(test)]
    mod tests {
        #![allow(
            clippy::unwrap_used,
            clippy::expect_used,
            clippy::panic,
            clippy::indexing_slicing,
            clippy::arithmetic_side_effects
        )]

        use super::super::{BuiltinDecl, DECLS, PureCtx, Stop, Value, ValueCtx};
        use benitoite_core::base::limits::MAX_LIST_LEN;
        use benitoite_vm::runtime::heap::{Heap, HeapConfig, HeapStats};
        use benitoite_vm::runtime::{ResourceError, SizeUnit};
        use benitoite_vm::vm::builtin_iface::{CallCtx, Reply};

        // 結果を比べられる形にする。文字列はそのまま、リストは要素の文字列の並び、Option は中身の有無と中身。
        #[derive(Debug, PartialEq)]
        enum Shown {
            Str(String),
            List(Vec<String>),
            Option(Option<String>),
        }

        #[derive(Clone, Copy)]
        enum Kind {
            Str,
            List,
            Option,
        }

        fn show<'e>(ctx: &ValueCtx<'e>, value: Value<'e>, kind: Kind) -> Shown {
            match kind {
                Kind::Str => Shown::Str(ctx.str(value).unwrap().to_owned()),
                Kind::List => Shown::List(
                    benitoite_vm::runtime::list::to_vec(ctx, value)
                        .unwrap()
                        .iter()
                        .map(|item| ctx.str(*item).unwrap().to_owned())
                        .collect(),
                ),
                Kind::Option => Shown::Option(match ctx.fields_len(value) {
                    Some(1) => Some(ctx.str(ctx.field(value, 0).unwrap()).unwrap().to_owned()),
                    _ => None,
                }),
            }
        }

        fn decl(name: &str) -> &'static BuiltinDecl {
            DECLS.iter().find(|decl| decl.name == name).unwrap()
        }

        fn kind_of(name: &str) -> Kind {
            match name {
                "String.split" | "String.lines" => Kind::List,
                "String.trim" => Kind::Str,
                _ => Kind::Option,
            }
        }

        type Direct =
            for<'c, 'e> fn(PureCtx<'c, 'e>, &'c [&'c str], &[i64]) -> Result<Value<'e>, Stop>;

        fn delta(before: &HeapStats, after: &HeapStats) -> (u64, u64, u64) {
            (
                after.allocations - before.allocations,
                after.allocated_bytes - before.allocated_bytes,
                after.peak_heap_bytes - before.peak_heap_bytes,
            )
        }

        // 一つの入力を、宣言の表の入口と Rust の関数で別々のヒープに走らせ、結果と確保の数を比べる。
        fn same(name: &str, texts: &[&str], ints: &[i64], direct: Direct) -> Shown {
            let entry = decl(name);
            let kind = kind_of(name);
            let mut a = Heap::new(HeapConfig::default());
            let a0 = a.stats();
            let by_entry = a.epoch(|ctx| {
                let mut args: Vec<Value<'_>> = texts
                    .iter()
                    .map(|s| ctx.alloc_str(s, "test").unwrap())
                    .collect();
                args.extend(ints.iter().map(|n| Value::Int(*n)));
                let mut call = CallCtx::new(ctx, None, None, None);
                match (entry.raw)(&mut call, &args) {
                    Ok(Reply::Done(value)) => Ok(show(ctx, value, kind)),
                    Ok(_) => panic!("{name} did not finish"),
                    Err(stop) => Err(stop),
                }
            });
            let a1 = a.stats();
            assert!(a.take_fault().is_none());
            let mut b = Heap::new(HeapConfig::default());
            let b0 = b.stats();
            let by_direct = b.epoch(|ctx| {
                // 入口の側と同じく、引数の文字列の値を先に確保する。
                for s in texts {
                    ctx.alloc_str(s, "test").unwrap();
                }
                let mut call = CallCtx::new(ctx, None, None, None);
                direct(call.pure_ctx(), texts, ints).map(|value| show(ctx, value, kind))
            });
            let b1 = b.stats();
            assert_eq!(by_entry, by_direct, "{name} {texts:?} {ints:?}");
            assert_eq!(
                delta(&a0, &a1),
                delta(&b0, &b1),
                "{name} {texts:?} {ints:?}"
            );
            match by_entry {
                Ok(shown) => shown,
                Err(stop) => panic!("{name} {texts:?} {ints:?}: {stop:?}"),
            }
        }

        fn split<'c, 'e>(
            ctx: PureCtx<'c, 'e>,
            t: &'c [&'c str],
            _: &[i64],
        ) -> Result<Value<'e>, Stop> {
            super::super::split(ctx, t[0], t[1])
        }
        fn lines<'c, 'e>(
            ctx: PureCtx<'c, 'e>,
            t: &'c [&'c str],
            _: &[i64],
        ) -> Result<Value<'e>, Stop> {
            super::super::lines(ctx, t[0])
        }
        fn trim<'c, 'e>(
            ctx: PureCtx<'c, 'e>,
            t: &'c [&'c str],
            _: &[i64],
        ) -> Result<Value<'e>, Stop> {
            super::super::trim(ctx, t[0])
        }
        fn byte_slice<'c, 'e>(
            ctx: PureCtx<'c, 'e>,
            t: &'c [&'c str],
            n: &[i64],
        ) -> Result<Value<'e>, Stop> {
            super::super::byte_slice(ctx, t[0], n[0], n[1])
        }
        fn character_slice<'c, 'e>(
            ctx: PureCtx<'c, 'e>,
            t: &'c [&'c str],
            n: &[i64],
        ) -> Result<Value<'e>, Stop> {
            super::super::character_slice(ctx, t[0], n[0], n[1])
        }

        // 決まった種から作る入力。区切りになる文字と多バイトの文字を多く含める。
        fn generated(count: usize) -> Vec<String> {
            const PIECES: [&str; 12] = [
                "a", "b", ",", "\n", "\r", "\r\n", "あ", "🙂", " ", "\t", "aa", "e\u{301}",
            ];
            let mut state: u64 = 0x2545_f491_4f6c_dd1d;
            let mut next = move || {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state
            };
            (0..count)
                .map(|_| {
                    let len = usize::try_from(next() % 300).unwrap();
                    (0..len)
                        .map(|_| PIECES[usize::try_from(next() % 12).unwrap()])
                        .collect()
                })
                .collect()
        }

        // 塊（64 個）の境目の前後の数の部分を持つ入力と、空・多バイトの入力。
        fn edge_inputs() -> Vec<String> {
            let mut out: Vec<String> =
                ["", "a", ",", "\n", "\r", "\r\n", "あ🙂", "a\r\r\n", "\n\n"]
                    .iter()
                    .map(|s| (*s).to_owned())
                    .collect();
            for n in [1, 63, 64, 65, 127, 128, 129, 200] {
                out.push(vec!["あ"; n].join(","));
                out.push(vec!["🙂x"; n].join("\n"));
                out.push(vec!["b"; n].join("\r\n") + "\r\n");
                out.push("é".repeat(n));
            }
            out
        }

        #[test]
        fn split_and_lines_match_the_direct_functions_across_chunk_boundaries() {
            let mut inputs = edge_inputs();
            inputs.extend(generated(if cfg!(miri) { 8 } else { 400 }));
            for s in &inputs {
                for sep in ["", ",", "\n", "\r\n", "a", "aa", "🙂", "é", "\u{301}"] {
                    same("String.split", &[s, sep], &[], split);
                }
                same("String.lines", &[s], &[], lines);
                same("String.trim", &[s], &[], trim);
            }
            assert_eq!(
                same("String.split", &[&vec!["x"; 65].join(","), ","], &[], split),
                Shown::List(vec!["x".to_owned(); 65])
            );
            assert_eq!(
                same("String.split", &["aaa", "aa"], &[], split),
                Shown::List(vec![String::new(), "a".to_owned()])
            );
            assert_eq!(
                same("String.split", &["", ""], &[], split),
                Shown::List(vec![])
            );
            assert_eq!(
                same("String.split", &["", ","], &[], split),
                Shown::List(vec![String::new()])
            );
            assert_eq!(
                same("String.lines", &["a\r\nb\n"], &[], lines),
                Shown::List(vec!["a".to_owned(), "b".to_owned()])
            );
            assert_eq!(
                same("String.lines", &[&"\r\n".repeat(130)], &[], lines),
                Shown::List(vec![String::new(); 130])
            );
            assert_eq!(same("String.lines", &[""], &[], lines), Shown::List(vec![]));
        }

        #[test]
        fn slices_and_trim_match_the_direct_functions() {
            let mut inputs = edge_inputs();
            inputs.extend(generated(if cfg!(miri) { 2 } else { 40 }));
            inputs.extend([" \t\r\na \t", "\u{a0}a\u{a0}", " \t\n\r"].map(str::to_owned));
            for s in inputs.iter().filter(|s| s.len() <= 64) {
                let bytes = i64::try_from(s.len()).unwrap();
                let chars = i64::try_from(s.chars().count()).unwrap();
                for start in -1..=bytes + 1 {
                    for end in -1..=bytes + 1 {
                        same("String.byteSlice", &[s], &[start, end], byte_slice);
                    }
                }
                for start in -1..=chars + 1 {
                    for end in -1..=chars + 1 {
                        same(
                            "String.characterSlice",
                            &[s],
                            &[start, end],
                            character_slice,
                        );
                    }
                }
                same("String.trim", &[s], &[], trim);
            }
            for (start, end) in [(i64::MIN, 0), (0, i64::MAX), (i64::MAX, i64::MAX)] {
                same("String.byteSlice", &["aあ"], &[start, end], byte_slice);
                same(
                    "String.characterSlice",
                    &["aあ"],
                    &[start, end],
                    character_slice,
                );
            }
            assert_eq!(
                same("String.byteSlice", &["aあ🙂"], &[1, 4], byte_slice),
                Shown::Option(Some("あ".to_owned()))
            );
            assert_eq!(
                same("String.byteSlice", &["aあ🙂"], &[2, 4], byte_slice),
                Shown::Option(None)
            );
            assert_eq!(
                same(
                    "String.characterSlice",
                    &["aあ🙂"],
                    &[1, 3],
                    character_slice
                ),
                Shown::Option(Some("あ🙂".to_owned()))
            );
            assert_eq!(
                same("String.trim", &[" \t\n\r"], &[], trim),
                Shown::Str(String::new())
            );
        }

        // 要素の数の上限を超える分け方は、入口も Rust の関数も同じ誤りで、部分を一つも確保せずに止まる
        // （引数の文字列だけを確保したヒープと、確保の数・量・頂点が同じ）。
        #[test]
        #[cfg_attr(miri, ignore)]
        fn split_and_lines_over_the_element_limit_stop_before_allocating_parts() {
            let over = usize::try_from(MAX_LIST_LEN + 1).unwrap();
            let chars = "a".repeat(over);
            let commas = ",".repeat(over - 1);
            let newlines = "\n".repeat(over);
            let rows: [(&str, Vec<&str>); 3] = [
                ("String.split", vec![&chars, ""]),
                ("String.split", vec![&commas, ","]),
                ("String.lines", vec![&newlines]),
            ];
            for (name, texts) in rows {
                let entry = decl(name);
                let mut called = Heap::new(HeapConfig::default());
                let by_entry = called.epoch(|ctx| {
                    let args: Vec<Value<'_>> = texts
                        .iter()
                        .map(|s| ctx.alloc_str(s, "test").unwrap())
                        .collect();
                    let mut call = CallCtx::new(ctx, None, None, None);
                    (entry.raw)(&mut call, &args).err()
                });
                let mut only_args = Heap::new(HeapConfig::default());
                only_args.epoch(|ctx| {
                    for s in &texts {
                        ctx.alloc_str(s, "test").unwrap();
                    }
                });
                let (c, o) = (called.stats(), only_args.stats());
                assert_eq!(
                    (c.allocations, c.allocated_bytes, c.peak_heap_bytes),
                    (o.allocations, o.allocated_bytes, o.peak_heap_bytes),
                    "{name}"
                );
                let mut direct_heap = Heap::new(HeapConfig::default());
                let by_direct = direct_heap.epoch(|ctx| {
                    let mut call = CallCtx::new(ctx, None, None, None);
                    if name == "String.lines" {
                        super::super::lines(call.pure_ctx(), texts[0]).err()
                    } else {
                        super::super::split(call.pure_ctx(), texts[0], texts[1]).err()
                    }
                });
                assert!(
                    matches!(
                        by_entry,
                        Some(Stop::Resource(ResourceError::ValueTooLarge {
                            function,
                            size,
                            unit: SizeUnit::Elements,
                            limit: MAX_LIST_LEN,
                        })) if function == name && size == MAX_LIST_LEN + 1
                    ),
                    "{name} {by_entry:?}"
                );
                assert_eq!(by_entry, by_direct, "{name}");
                assert!(called.take_fault().is_none());
            }
        }
    }
}

/// 部分の項目。番号は表の中の位置で決まるので、末尾以外には加えない。
pub const DECLS: &[BuiltinDecl] = &[
    byte_length::DECL,
    character_count::DECL,
    byte_slice::DECL,
    character_slice::DECL,
    character_at::DECL,
    is_empty::DECL,
    contains::DECL,
    starts_with::DECL,
    ends_with::DECL,
    byte_index_of::DECL,
    split::DECL,
    lines::DECL,
    join::DECL,
    trim::DECL,
    replace::DECL,
    repeat::DECL,
    characters::DECL,
    from_characters::DECL,
    characters_in::DECL,
    is_pattern::DECL,
    matches::DECL,
    inspect_pattern::DECL,
];

builtin! {
    /// `String.toUppercase` の本体。各文字の地域に依らない大文字への対応を連結する（設計書 03-06「String」）。
    name = "String.toUppercase",
    pure fn to_uppercase(ctx, s: &'c str) -> Value<'e> {
        checked_case_len(
            s.chars().flat_map(char::to_uppercase).map(char::len_utf8),
            "String.toUppercase",
        )?;
        let mut buf = StrBuf::new("String.toUppercase");
        for c in s.chars().flat_map(char::to_uppercase) {
            buf.push_char(c)?;
        }
        ctx.alloc_str_buf(buf)
    }
}

builtin! {
    /// `String.toLowercase` の本体。`str::to_lowercase` で語末のシグマも変換する（設計書 03-06「String」）。
    name = "String.toLowercase",
    pure fn to_lowercase(ctx, s: &'c str) -> Value<'e> {
        // 語末の判定は Rust に任せ、言語の値を確保する前に結果のバイト数を確かめる。
        let lower = s.to_lowercase();
        checked_case_len([lower.len()], "String.toLowercase")?;
        let mut buf = StrBuf::new("String.toLowercase");
        buf.push_str(&lower)?;
        ctx.alloc_str_buf(buf)
    }
}

// 複数文字への展開後の UTF-8 のバイト数を合計してから構築する（設計書 02-09「Single-operation value size limits」）。
fn checked_case_len(
    lengths: impl IntoIterator<Item = usize>,
    function: &'static str,
) -> Result<CheckedLen, Stop> {
    let size = lengths.into_iter().try_fold(0u64, |size, len| {
        size.checked_add(super::count(len)?)
            .ok_or_else(|| too_large(function))
    })?;
    CheckedLen::bytes(size, function)
}

/// 後から加えた部分の項目。既存の部分の途中に入れると後ろの番号がずれるので、
/// 別の部分にした。末尾以外には加えない。
pub const UNICODE_DECLS: &[BuiltinDecl] = &[to_uppercase::DECL, to_lowercase::DECL];

builtin! {
    /// `String.toUTF8` の本体。
    name = "String.toUTF8",
    pure fn to_u_t_f8(ctx, s: &'c str) -> Value<'e> {
        ctx.alloc_bytes(s.as_bytes(), "String.toUTF8")
    }
}

builtin! {
    /// `String.fromUTF8` の本体。
    name = "String.fromUTF8",
    pure fn from_u_t_f8(ctx, b: &'c [u8]) -> Value<'e> {
        // UTF-8 の検査を公開 API に集め、BOM もそのまま残す（設計書 03-06「Bytes and ByteOrder (first release)」）。
        let value = ctx.alloc_str_utf8(b, "String.fromUTF8")?;
        super::option(&mut ctx, value)
    }
}

/// 後から加えた部分の項目。既存の部分の途中に入れると後ろの番号がずれるので、
/// 別の部分にした。末尾以外には加えない。
pub const UTF8_DECLS: &[BuiltinDecl] = &[to_u_t_f8::DECL, from_u_t_f8::DECL];

#[cfg(test)]
mod tests {
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
    #![allow(clippy::unwrap_used)]
    // 関門: 文字列の変換結果を守る。複数文字への展開と語末シグマの欠落を捕まえる。
    // 既存の位置・分割のテストとは重ならない。長さ計算は巨大な値を確保せずに確かめる。
    use super::*;
    use crate::builtins::funcs::operators::tests::direct;
    use benitoite_vm::runtime::heap::{Heap, HeapConfig};

    #[test]
    fn characters_in_follows_lean_run() {
        Heap::new(HeapConfig::default()).epoch(|ctx| {
            for (text, minimum, maximum, expected) in [
                // Lean: PredicateResponse.API.run / List.all は空列で真。
                ("", 'a', 'z', true),
                // Lean: API.run は両端の scalar 値を含む。
                ("az", 'a', 'z', true),
                // Lean: API.run は全ての文字に同じ条件を課す。
                ("aZz", 'a', 'z', false),
                // Lean: API.run の Char.toNat は UTF-8 のバイト値ではない。
                ("é", 'é', 'é', true),
                // Lean: API.run は上端を越える文字を拒否する。
                ("é", 'a', 'z', false),
                // Lean: API.run は複数バイトの文字でも scalar 値順で比較する。
                ("éΩ中🐈", 'é', '🐈', true),
                // Lean: API.run は下端を下回る文字を拒否する。
                ("è", 'é', '🐈', false),
                // Lean: API.run は逆転した端でも空列なら真。
                ("", 'z', 'a', true),
                // Lean: API.run は逆転した端の非空列を拒否する。
                ("m", 'z', 'a', false),
            ] {
                assert_eq!(
                    direct!(ctx, characters_in, text, minimum, maximum).unwrap(),
                    expected,
                    "{text:?} / {minimum:?}..{maximum:?}"
                );
            }
        });
    }

    #[test]
    fn pattern_builtins_report_character_positions_and_reason_numbers() {
        Heap::new(HeapConfig::default()).epoch(|ctx| {
            for (pattern, expected) in [
                ("", true),
                ("[0-9]+", true),
                ("(", false),
                ("[a&&b]", false),
                ("ab**", false),
                ("ab{1001}", false),
            ] {
                assert_eq!(
                    direct!(ctx, is_pattern, pattern).unwrap(),
                    expected,
                    "{pattern:?}"
                );
            }
            for (text, pattern, expected) in [
                ("123", "[0-9]+", true),
                ("abc", "[0-9]+", false),
                ("v12", "v[0-9]+", true),
                ("123", "[", false),
                ("", "", true),
            ] {
                assert_eq!(
                    direct!(ctx, matches, text, pattern).unwrap(),
                    expected,
                    "{text:?} / {pattern:?}"
                );
            }
            // 位置は 0 から数えた文字の番号である（"é(" の閉じない括弧は文字の終わりで 2、
            // byte では 3。"😀a**" の二つ目の "*" は文字で 3、byte では 7）。
            // 理由の番号は Malformed=1, OutsideDialect=2, NestedQuantifier=3,
            // RepeatLimit=4, SizeLimit=5, DepthLimit=6 の順である。
            for (pattern, position, reason) in [
                ("", 0, 0),
                ("[0-9]+", 0, 0),
                ("é(", 2, 1),
                ("😀a**", 3, 3),
                ("ab\\d", 3, 2),
                ("ab**", 3, 3),
                ("ab{1001}", 3, 4),
                ("[]", 1, 1),
            ] {
                let value = direct!(ctx, inspect_pattern, pattern).unwrap();
                let actual_position = match ctx.field(value, 0) {
                    Some(Value::Int(actual_position)) => actual_position,
                    _ => i64::MIN,
                };
                let actual_reason = match ctx.field(value, 1) {
                    Some(Value::Int(actual_reason)) => actual_reason,
                    _ => i64::MIN,
                };
                assert_eq!(actual_position, position, "{pattern:?}");
                assert_eq!(actual_reason, reason, "{pattern:?}");
            }
            // 位置と理由の番号の範囲を確かめる。正しいパターンは (0, 0)、
            // 誤りは 1〜6 の理由と 0 以上の文字の位置である。
            let deep = format!("{}a{}", "(".repeat(101), ")".repeat(101));
            let oversized = "a".repeat(4097);
            for pattern in [
                "(",
                "[a&&b]",
                "ab**",
                "ab{1001}",
                deep.as_str(),
                oversized.as_str(),
            ] {
                let value = direct!(ctx, inspect_pattern, pattern).unwrap();
                let position = match ctx.field(value, 0) {
                    Some(Value::Int(position)) => position,
                    _ => i64::MIN,
                };
                let reason = match ctx.field(value, 1) {
                    Some(Value::Int(reason)) => reason,
                    _ => i64::MIN,
                };
                assert!(position >= 0, "{pattern:?}");
                assert!((1..=6).contains(&reason), "{pattern:?}: {reason}");
            }
        });
    }

    #[test]
    fn unicode_string_case_mappings() {
        Heap::new(HeapConfig::default()).epoch(|ctx| {
            for (s, upper, lower) in [
                ("", "", ""),
                ("aB1", "AB1", "ab1"),
                ("straße", "STRASSE", "straße"),
                ("İ", "İ", "i\u{307}"),
                ("ΣΑΣ", "ΣΑΣ", "σας"),
                ("ΑΣ ΑΣΑ", "ΑΣ ΑΣΑ", "ας ασα"),
                ("éΩ中", "ÉΩ中", "éω中"),
            ] {
                let value = direct!(ctx, to_uppercase, s).unwrap();
                assert_eq!(ctx.str(value), Some(upper));
                let value = direct!(ctx, to_lowercase, s).unwrap();
                assert_eq!(ctx.str(value), Some(lower));
            }
        });
    }

    #[test]
    fn unicode_case_lengths_check_byte_limit_without_large_allocations() {
        let limit = usize::try_from(MAX_STRING_BYTES).unwrap();
        for function in ["String.toUppercase", "String.toLowercase"] {
            assert_eq!(checked_case_len([0], function).unwrap().get(), 0);
            assert_eq!(checked_case_len([1, 2, 4], function).unwrap().get(), 7);
            assert_eq!(
                u64::from(checked_case_len([limit], function).unwrap().get()),
                MAX_STRING_BYTES
            );
            assert!(matches!(
                checked_case_len([limit, 1], function),
                Err(Stop::Resource(ResourceError::ValueTooLarge { .. }))
            ));
            assert!(checked_case_len([usize::MAX, 1], function).is_err());
        }
    }

    // 関門: UTF-8 の本体での変換・None・BOM の保存を守る。ヒープのテストは
    // この組み込みの返す Option と文字列の接続を通らない。公開範囲は増やさない。
    #[test]
    fn utf8_conversion_preserves_bytes_and_bom_and_rejects_invalid_input() {
        Heap::new(HeapConfig::default()).epoch(|ctx| {
            let mut call = benitoite_vm::vm::builtin_iface::CallCtx::new(ctx, None, None, None);
            let mut pure = call.pure_ctx();
            for (text, bytes) in [
                ("", &[][..]),
                ("a", &[0x61][..]),
                ("é", &[0xc3, 0xa9][..]),
                ("\u{feff}é", &[0xef, 0xbb, 0xbf, 0xc3, 0xa9][..]),
                ("中😀", &[0xe4, 0xb8, 0xad, 0xf0, 0x9f, 0x98, 0x80][..]),
            ] {
                let value = to_u_t_f8(pure.reborrow(), text).unwrap();
                assert_eq!(pure.bytes(value), Some(bytes));
                let option = {
                    let held = pure.bytes(value).unwrap().to_vec();
                    from_u_t_f8(pure.reborrow(), &held).unwrap()
                };
                assert_eq!(
                    pure.fields_header(option),
                    Some((
                        benitoite_vm::runtime::heap::FieldsKind::Ctor,
                        benitoite_core::builtin_catalog::table::tags::OPTION_SOME
                    ))
                );
                assert_eq!(pure.str(pure.field(option, 0).unwrap()), Some(text));
            }
            for bytes in [
                &[0xff][..],
                &[0xc3][..],
                &[0xe4, 0xb8][..],
                &[0xf0, 0x9f, 0x98][..],
                &[0xc0, 0x80][..],
                &[0xed, 0xa0, 0x80][..],
                &[0x80][..],
            ] {
                assert!(matches!(
                    from_u_t_f8(pure.reborrow(), bytes).unwrap(),
                    Value::Tag(benitoite_vm::runtime::heap::CtorTag(
                        benitoite_core::builtin_catalog::table::tags::OPTION_NONE
                    ))
                ));
            }
            let long = "é".repeat(4096);
            let bytes = to_u_t_f8(pure.reborrow(), long.as_str()).unwrap();
            assert_eq!(pure.bytes(bytes).unwrap().len(), 8192);
            let option = {
                let held = pure.bytes(bytes).unwrap().to_vec();
                from_u_t_f8(pure.reborrow(), &held).unwrap()
            };
            assert_eq!(
                pure.str(pure.field(option, 0).unwrap()),
                Some(long.as_str())
            );
        });
    }
}

// 幅の算法は値と実行器を知らず、組み込みの境界だけが資源の不足へ変換する
// （設計書 03-06「String」）。
fn measured_width(s: &str, mode: WidthMode) -> Result<i64, Stop> {
    width_algorithm::width(s, mode)
        .and_then(|width| i64::try_from(width).ok())
        .ok_or_else(|| Stop::Internal("display width does not fit Integer".into()))
}

fn pad_display_width<'e>(
    mut ctx: PureCtx<'_, 'e>,
    s: Value<'e>,
    width: i64,
    mode: WidthMode,
    at_start: bool,
    function: &'static str,
) -> Result<Value<'e>, Stop> {
    let text = ctx
        .str_arg(s)
        .ok_or_else(|| Stop::Internal("display width padding expected String".into()))?;
    let padding =
        width_algorithm::space_padding(&text, width, mode).ok_or_else(|| too_large(function))?;
    if padding.spaces == 0 {
        return Ok(s);
    }
    ctx.alloc_str_space_padded(&text, padding.spaces, at_start, function)
}

builtin! {
    /// `String.displayWidth` の本体。
    name = "String.displayWidth",
    pure fn display_width(ctx, s: &'c str) -> i64 {
        let _ = ctx;
        measured_width(s, WidthMode::Default)
    }
}

builtin! {
    /// `String.displayWidthCJK` の本体。
    name = "String.displayWidthCJK",
    pure fn display_width_cjk(ctx, s: &'c str) -> i64 {
        let _ = ctx;
        measured_width(s, WidthMode::Cjk)
    }
}

builtin! {
    /// `String.displayWidthPadStart` の本体。
    name = "String.displayWidthPadStart",
    pure fn display_width_pad_start(ctx, s: Value<'e>, width: i64) -> Value<'e> {
        pad_display_width(ctx, s, width, WidthMode::Default, true, "String.displayWidthPadStart")
    }
}

builtin! {
    /// `String.displayWidthPadEnd` の本体。
    name = "String.displayWidthPadEnd",
    pure fn display_width_pad_end(ctx, s: Value<'e>, width: i64) -> Value<'e> {
        pad_display_width(ctx, s, width, WidthMode::Default, false, "String.displayWidthPadEnd")
    }
}

builtin! {
    /// `String.displayWidthPadStartCJK` の本体。
    name = "String.displayWidthPadStartCJK",
    pure fn display_width_pad_start_cjk(ctx, s: Value<'e>, width: i64) -> Value<'e> {
        pad_display_width(ctx, s, width, WidthMode::Cjk, true, "String.displayWidthPadStartCJK")
    }
}

builtin! {
    /// `String.displayWidthPadEndCJK` の本体。
    name = "String.displayWidthPadEndCJK",
    pure fn display_width_pad_end_cjk(ctx, s: Value<'e>, width: i64) -> Value<'e> {
        pad_display_width(ctx, s, width, WidthMode::Cjk, false, "String.displayWidthPadEndCJK")
    }
}

/// 表示の幅の項目。既存の番号を保つため表の末尾へ接続する。
pub const DISPLAY_WIDTH_DECLS: &[BuiltinDecl] = &[
    display_width::DECL,
    display_width_cjk::DECL,
    display_width_pad_start::DECL,
    display_width_pad_end::DECL,
    display_width_pad_start_cjk::DECL,
    display_width_pad_end_cjk::DECL,
];
