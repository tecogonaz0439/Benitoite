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

builtin! {
    /// `String.byteSlice` の本体。
    name = "String.byteSlice",
    pure fn byte_slice(ctx, s: &'c str, start: i64, end: i64) -> Value<'e> {
        let value = match (usize::try_from(start), usize::try_from(end)) {
            (Ok(start), Ok(end)) => s
                .get(start..end)
                .map(|s| ctx.alloc_str(s, "String.byteSlice"))
                .transpose()?,
            _ => None,
        };
        super::option(&mut ctx, value)
    }
}

builtin! {
    /// `String.characterSlice` の本体。
    name = "String.characterSlice",
    pure fn character_slice(ctx, s: &'c str, start: i64, end: i64) -> Value<'e> {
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

builtin! {
    /// `String.split` の本体。
    name = "String.split",
    pure fn split(ctx, s: &'c str, sep: &'c str) -> Value<'e> {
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
}

builtin! {
    /// `String.lines` の本体。
    name = "String.lines",
    pure fn lines(ctx, s: &'c str) -> Value<'e> {
        let n = line_parts(s).count();
        CheckedLen::elements(super::count(n)?, "String.lines")?;
        let mut items = Vec::with_capacity(n);
        for part in line_parts(s) {
            items.push(ctx.alloc_str(part, "String.lines")?);
        }
        benitoite_vm::runtime::list::from_values(&mut ctx, &items, "String.lines")
    }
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

builtin! {
    /// `String.trim` の本体。
    name = "String.trim",
    pure fn trim(ctx, s: &'c str) -> Value<'e> {
        ctx.alloc_str(s.trim_matches(super::ascii_whitespace), "String.trim")
    }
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
