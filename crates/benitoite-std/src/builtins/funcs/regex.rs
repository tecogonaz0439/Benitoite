//! 正規表現の組み立てと照合（設計書 03-08「Regex」）。

use benitoite_core::builtin_catalog::table::tags;
use benitoite_vm::runtime::Stop;
use benitoite_vm::runtime::heap::{CheckedLen, FieldsKind, OpaqueData, Value, ValueCtx};
use benitoite_vm::vm::builtin_iface::{BuiltinDecl, builtin};
use std::collections::BTreeMap;
use std::rc::Rc;

#[derive(Debug)]
struct Pattern {
    regex: ::regex::Regex,
    names: Rc<BTreeMap<String, usize>>,
}
impl OpaqueData for Pattern {}

// 入力の全文を保持しないよう一致の部分だけを所有する。名前の表は Pattern と共有し、
// 別領域の容量には含めない（設計書 03-08「Regex」、02-09「Memory management」）。
#[derive(Debug)]
struct Match {
    text: Box<str>,
    start: usize,
    groups: Box<[Option<(usize, usize)>]>,
    names: Rc<BTreeMap<String, usize>>,
}
impl OpaqueData for Match {
    fn heap_bytes(&self) -> usize {
        self.text.len().saturating_add(
            self.groups
                .len()
                .saturating_mul(std::mem::size_of::<Option<(usize, usize)>>()),
        )
    }
}

// 次の三つは文脈を共有で借りて読む。確保の関数は文脈を可変で借りるので、照合や読み出しを先に済ませ、
// 結果の確保に要る部分（一致の位置、選んだ捕獲の文字列など）だけを借用の外へ出してから確保する。
fn string<'c, 'e>(ctx: &'c ValueCtx<'e>, value: Value<'e>) -> Result<&'c str, Stop> {
    ctx.str(value)
        .ok_or_else(|| Stop::Internal("Regex expected String".into()))
}

fn pattern<'c, 'e>(ctx: &'c ValueCtx<'e>, value: Value<'e>) -> Result<&'c Pattern, Stop> {
    ctx.opaque::<Pattern>(value)
        .ok_or_else(|| Stop::Internal("Regex expected Pattern".into()))
}

fn matched<'c, 'e>(ctx: &'c ValueCtx<'e>, value: Value<'e>) -> Result<&'c Match, Stop> {
    ctx.opaque::<Match>(value)
        .ok_or_else(|| Stop::Internal("Regex expected Match".into()))
}

fn names(pattern: &::regex::Regex) -> Rc<BTreeMap<String, usize>> {
    Rc::new(
        pattern
            .capture_names()
            .enumerate()
            .filter_map(|(i, name)| name.map(|name| (name.to_owned(), i)))
            .collect(),
    )
}

// 一致の部分だけを持つ `Match` を作る。入力の全文は借りたまま読み、写さない。
fn match_data(
    names: &Rc<BTreeMap<String, usize>>,
    captures: ::regex::Captures<'_>,
) -> Result<Match, Stop> {
    let whole = captures
        .get(0)
        .ok_or_else(|| Stop::Internal("Regex match without group zero".into()))?;
    let start = whole.start();
    let groups = captures
        .iter()
        .map(|m| {
            m.map(|m| {
                let relative_start = m.start().checked_sub(start);
                let relative_end = m.end().checked_sub(start);
                match (relative_start, relative_end) {
                    (Some(s), Some(e)) if s <= e && m.end() <= whole.end() => Ok((s, e)),
                    _ => Err(Stop::Internal("Regex group outside the match".into())),
                }
            })
            .transpose()
        })
        .collect::<Result<Box<[_]>, Stop>>()?;
    Ok(Match {
        text: whole.as_str().into(),
        start,
        groups,
        names: Rc::clone(names),
    })
}

fn whole(m: &Match) -> Result<(usize, usize), Stop> {
    let end = m
        .start
        .checked_add(m.text.len())
        .ok_or_else(|| Stop::Internal("Regex match byte end overflow".into()))?;
    Ok((m.start, end))
}

// 選んだ捕獲の文字列。一致しなかった捕獲と範囲の外の番号は `None`。
fn selected_group(m: &Match, index: Option<usize>) -> Result<Option<&str>, Stop> {
    let range = index.and_then(|i| m.groups.get(i)).copied().flatten();
    range
        .map(|(start, end)| {
            m.text
                .get(start..end)
                .ok_or_else(|| Stop::Internal("Regex group outside UTF-8 text".into()))
        })
        .transpose()
}

// 選んだ捕獲の文字列だけを写したものから、`Option` の値を作る。
fn group_value<'e>(
    ctx: &mut ValueCtx<'e>,
    text: Option<String>,
    function: &'static str,
) -> Result<Value<'e>, Stop> {
    let value = text
        .as_deref()
        .map(|text| ctx.alloc_str(text, function))
        .transpose()?;
    super::option(ctx, value)
}

builtin! {
    /// `Regex.compile` の本体。既定の設定で組み立て、長い誤りの表示を切り詰める
    /// （設計書 03-08「Regex」「Common rules」）。
    name = "Regex.compile",
    pure fn compile(ctx, arg0: Value<'e>) -> Value<'e> {
        let compiled = benitoite_core::builtin_catalog::checked_regex::compile(string(&ctx, arg0)?);
        let (tag, value) = match compiled {
            Ok(regex) => {
                let names = names(&regex);
                (tags::RESULT_OK, ctx.alloc_opaque(Pattern { regex, names }))
            },
            Err(error) => (tags::RESULT_ERROR, ctx.alloc_str(&benitoite_core::builtin_catalog::checked_regex::compile_error(error), "Regex.compile")?),
        };
        ctx.alloc_fields(FieldsKind::Ctor, tag, &[value])
    }
}

builtin! {
    /// `Regex.isMatch` の本体（設計書 03-08「Regex」）。
    name = "Regex.isMatch",
    pure fn is_match(ctx, arg0: Value<'e>, arg1: Value<'e>) -> Value<'e> {
        Ok(Value::Bool(pattern(&ctx, arg0)?.regex.is_match(string(&ctx, arg1)?)))
    }
}

builtin! {
    /// `Regex.find` の本体（設計書 03-08「Regex」）。
    name = "Regex.find",
    pure fn find(ctx, arg0: Value<'e>, arg1: Value<'e>) -> Value<'e> {
        let found = {
            let pattern = pattern(&ctx, arg0)?;
            let text = string(&ctx, arg1)?;
            pattern.regex.captures(text)
                .map(|captures| match_data(&pattern.names, captures))
                .transpose()?
        };
        let value = found.map(|m| ctx.alloc_opaque(m));
        super::option(&mut ctx, value)
    }
}

builtin! {
    /// `Regex.matchText` の本体（設計書 03-08「Regex」）。
    name = "Regex.matchText",
    pure fn match_text(ctx, arg0: Value<'e>) -> Value<'e> {
        let text = String::from(&*matched(&ctx, arg0)?.text);
        ctx.alloc_str(&text, "Regex.matchText")
    }
}

builtin! {
    /// `Regex.matchByteStart` の本体。位置はバイトで数える（設計書 03-08「Regex」）。
    name = "Regex.matchByteStart",
    pure fn match_byte_start(ctx, arg0: Value<'e>) -> Value<'e> {
        Ok(Value::Int(super::integer_count(whole(matched(&ctx, arg0)?)?.0)?))
    }
}

builtin! {
    /// `Regex.matchByteEnd` の本体。半開区間の終端を返す（設計書 03-08「Regex」）。
    name = "Regex.matchByteEnd",
    pure fn match_byte_end(ctx, arg0: Value<'e>) -> Value<'e> {
        Ok(Value::Int(super::integer_count(whole(matched(&ctx, arg0)?)?.1)?))
    }
}

builtin! {
    /// `Regex.group` の本体。負の番号と存在しない番号も `None` を返す（設計書 03-08「Regex」）。
    name = "Regex.group",
    pure fn group(ctx, arg0: Value<'e>, arg1: Value<'e>) -> Value<'e> {
        let index = arg1.as_int().ok_or_else(|| Stop::Internal("Regex.group expected Integer".into()))?;
        let text = selected_group(matched(&ctx, arg0)?, usize::try_from(index).ok())?.map(str::to_owned);
        group_value(&mut ctx, text, "Regex.group")
    }
}

builtin! {
    /// `Regex.namedGroup` の本体（設計書 03-08「Regex」）。
    name = "Regex.namedGroup",
    pure fn named_group(ctx, arg0: Value<'e>, arg1: Value<'e>) -> Value<'e> {
        let text = {
            let m = matched(&ctx, arg0)?;
            let index = m.names.get(string(&ctx, arg1)?).copied();
            selected_group(m, index)?.map(str::to_owned)
        };
        group_value(&mut ctx, text, "Regex.namedGroup")
    }
}

// 先頭の一致を一度だけ探し、置き換えた後の長さを先に確かめる。
// 結果の確保より先に上限を検査する（設計書 03-08「Regex」、
// 02-09「Single-operation value size limits」）。
// 一致しなければ入力を写さず、呼び出し側が入力をそのまま新しい文字列として確保する。
// 結果の文字列は文脈を借りたまま作り、確保は呼び出し側で借用を終えてから行う。
enum Replacement {
    Unchanged,
    Changed(String),
}

fn replace(
    pattern: &::regex::Regex,
    text: &str,
    replacement: &str,
    function: &'static str,
) -> Result<Replacement, Stop> {
    let Some(m) = pattern.find(text) else {
        CheckedLen::bytes(super::count(text.len())?, function)?;
        return Ok(Replacement::Unchanged);
    };
    let remaining = super::count(text.len())?
        .checked_sub(super::count(m.len())?)
        .ok_or_else(|| Stop::Internal("Regex matches overlap".into()))?;
    let len = remaining.saturating_add(super::count(replacement.len())?);
    CheckedLen::bytes(len, function)?;
    let mut out = String::with_capacity(usize::try_from(len).unwrap_or(0));
    out.push_str(&text[..m.start()]);
    out.push_str(replacement);
    out.push_str(&text[m.end()..]);
    Ok(Replacement::Changed(out))
}

builtin! {
    /// `Regex.replaceFirst` の本体。置換の文字列を展開しない（設計書 03-08「Regex」）。
    name = "Regex.replaceFirst",
    pure fn replace_first(ctx, arg0: Value<'e>, arg1: Value<'e>, arg2: Value<'e>) -> Value<'e> {
        let result = {
            let (pattern, text, replacement) = (pattern(&ctx, arg0)?, string(&ctx, arg1)?, string(&ctx, arg2)?);
            replace(&pattern.regex, text, replacement, "Regex.replaceFirst")?
        };
        match result {
            Replacement::Changed(text) => ctx.alloc_str(&text, "Regex.replaceFirst"),
            Replacement::Unchanged => {
                let text = ctx
                    .str_arg(arg1)
                    .ok_or_else(|| Stop::Internal("Regex expected String".into()))?;
                ctx.alloc_str(&text, "Regex.replaceFirst")
            }
        }
    }
}

// 入力を切らずに探すため、呼び出し側のバイト位置だけを先に確かめる。
// 不正な位置は標準ライブラリの誤りである（設計書 03-08「Regex」）。
fn search_start(text: &str, start: i64) -> Result<usize, Stop> {
    let start = usize::try_from(start)
        .ok()
        .filter(|&start| start <= text.len() && text.is_char_boundary(start))
        .ok_or_else(|| Stop::Internal("Regex search start outside UTF-8 text".into()))?;
    Ok(start)
}

// 直前の一致の終わりと重なる空の一致を捨て、次の文字の境目から探す。
// 入力の終わりなら探し直さない（設計書 03-08「Regex」）。
fn retry_start(
    text: &str,
    start: usize,
    after_match: bool,
    range: Option<(usize, usize)>,
) -> Option<usize> {
    if after_match && range == Some((start, start)) {
        text.get(start..)?
            .chars()
            .next()
            .map(|c| start.saturating_add(c.len_utf8()))
    } else {
        Some(start)
    }
}

builtin! {
    /// 位置から一つの一致を求め、捕獲を残す（設計書 03-08「Regex」）。
    name = "Regex.findAt",
    pure fn find_at(ctx, arg0: Value<'e>, arg1: Value<'e>, start: i64, after_match: bool) -> Value<'e> {
        // 照合と一致の部分の取り出しを借用の中で済ませ、入力の全文を写さない。
        let found = {
            let pattern = pattern(&ctx, arg0)?;
            let text = string(&ctx, arg1)?;
            let start = search_start(text, start)?;
            let captures = pattern.regex.captures_at(text, start);
            let range = captures.as_ref().and_then(|c| c.get(0)).map(|m| (m.start(), m.end()));
            match retry_start(text, start, after_match, range) {
                None => None,
                Some(next) => {
                    let captures = if next == start { captures } else { pattern.regex.captures_at(text, next) };
                    captures.map(|c| match_data(&pattern.names, c)).transpose()?
                }
            }
        };
        let value = found.map(|m| ctx.alloc_opaque(m));
        super::option(&mut ctx, value)
    }
}

builtin! {
    /// 捕獲を作らずに位置から一つの範囲を求める（設計書 03-08「Regex」）。
    name = "Regex.spanAt",
    pure fn span_at(ctx, arg0: Value<'e>, arg1: Value<'e>, start: i64, after_match: bool) -> Value<'e> {
        // 照合を借用の中で済ませ、範囲の位置だけを外へ出す。入力の全文を写さない。
        let found = {
            let pattern = pattern(&ctx, arg0)?;
            let text = string(&ctx, arg1)?;
            let start = search_start(text, start)?;
            let found = pattern.regex.find_at(text, start);
            let range = found.map(|m| (m.start(), m.end()));
            match retry_start(text, start, after_match, range) {
                None => None,
                Some(next) if next == start => range,
                Some(next) => pattern.regex.find_at(text, next).map(|m| (m.start(), m.end())),
            }
        };
        let value = found.map(|(start, end)| {
            ctx.alloc_fields(FieldsKind::Ctor, tags::PAIR, &[
                Value::Int(super::integer_count(start)?),
                Value::Int(super::integer_count(end)?),
            ])
        }).transpose()?;
        super::option(&mut ctx, value)
    }
}

builtin! {
    /// 文字列の値の上限（バイト）を返す。`Regex.bnt` の結合の判定が使う（設計書 03-08「Regex」）。
    name = "Regex.maxStringBytes",
    pure fn max_string_bytes(ctx) -> i64 {
        let _ = ctx;
        i64::try_from(benitoite_core::base::limits::MAX_STRING_BYTES)
            .map_err(|_| Stop::Internal("string limit does not fit Integer".into()))
    }
}

/// 部分の項目。番号は表の中の位置で決まるので、末尾以外には加えない。
pub const DECLS: &[BuiltinDecl] = &[
    compile::DECL,
    is_match::DECL,
    find::DECL,
    match_text::DECL,
    match_byte_start::DECL,
    match_byte_end::DECL,
    group::DECL,
    named_group::DECL,
    replace_first::DECL,
    find_at::DECL,
    span_at::DECL,
    max_string_bytes::DECL,
];

#[cfg(test)]
mod tests;
