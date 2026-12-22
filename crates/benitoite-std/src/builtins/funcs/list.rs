//! リストの操作とパターンの内部の項目（設計書 03-06「List」）。
//! 名前・権限・引数の数は標準ライブラリのソースの宣言と一致させる
//! （設計書 02-04「Storing standard library source」）。番号は表の中の位置で決まるので、DECLS の中の位置は変えない。

use benitoite_vm::runtime::Stop;
use benitoite_vm::runtime::heap::CheckedLen;
use benitoite_vm::runtime::heap::Value;
use benitoite_vm::vm::builtin_iface::{BuiltinDecl, builtin};

builtin! {
    /// `List.length` の本体。
    name = "List.length",
    pure fn length(ctx, xs: Value<'e>) -> i64 {
        Ok(i64::from(benitoite_vm::runtime::list::len(&ctx, xs)?))
    }
}

builtin! {
    /// `List.isEmpty` の本体。
    name = "List.isEmpty",
    pure fn is_empty(ctx, xs: Value<'e>) -> bool {
        Ok(benitoite_vm::runtime::list::len(&ctx, xs)? == 0)
    }
}

builtin! {
    /// `List.head` の本体。
    name = "List.head",
    pure fn head(ctx, xs: Value<'e>) -> Value<'e> {
        let value = benitoite_vm::runtime::list::get(&ctx, xs, 0)?;
        super::option(&mut ctx, value)
    }
}

builtin! {
    /// `List.tail` の本体。
    name = "List.tail",
    pure fn tail(ctx, xs: Value<'e>) -> Value<'e> {
        let value = benitoite_vm::runtime::list::tail(&mut ctx, xs)?;
        super::option(&mut ctx, value)
    }
}

builtin! {
    /// `List.get` の本体。
    name = "List.get",
    pure fn get(ctx, xs: Value<'e>, i: i64) -> Value<'e> {
        let value = match u32::try_from(i) {
            Ok(i) => benitoite_vm::runtime::list::get(&ctx, xs, i)?,
            Err(_) => {
                benitoite_vm::runtime::list::len(&ctx, xs)?;
                None
            }
        };
        super::option(&mut ctx, value)
    }
}

builtin! {
    /// `List.prepend` の本体。
    name = "List.prepend",
    pure fn prepend(ctx, xs: Value<'e>, x: Value<'e>) -> Value<'e> {
        benitoite_vm::runtime::list::prepend(&mut ctx, xs, x, "List.prepend")
    }
}

builtin! {
    /// `List.append` の本体。
    name = "List.append",
    pure fn append(ctx, xs: Value<'e>, x: Value<'e>) -> Value<'e> {
        benitoite_vm::runtime::list::append(&mut ctx, xs, x, "List.append")
    }
}

builtin! {
    /// `List.concatenate` の本体。
    name = "List.concatenate",
    pure fn concatenate(ctx, xs: Value<'e>, ys: Value<'e>) -> Value<'e> {
        benitoite_vm::runtime::list::concat(&mut ctx, xs, ys, "List.concatenate")
    }
}

builtin! {
    /// `List.reverse` の本体。
    name = "List.reverse",
    pure fn reverse(ctx, xs: Value<'e>) -> Value<'e> {
        let mut items = benitoite_vm::runtime::list::to_vec(&ctx, xs)?;
        items.reverse();
        benitoite_vm::runtime::list::from_values(&mut ctx, &items, "List.reverse")
    }
}

builtin! {
    /// `List.take` の本体。
    name = "List.take",
    pure fn take(ctx, xs: Value<'e>, n: i64) -> Value<'e> {
        let len = benitoite_vm::runtime::list::len(&ctx, xs)?;
        let n = u32::try_from(n.max(0)).unwrap_or(u32::MAX).min(len);
        benitoite_vm::runtime::list::slice(&mut ctx, xs, 0, n)
    }
}

builtin! {
    /// `List.drop` の本体。
    name = "List.drop",
    pure fn drop(ctx, xs: Value<'e>, n: i64) -> Value<'e> {
        let len = benitoite_vm::runtime::list::len(&ctx, xs)?;
        let n = u32::try_from(n.max(0)).unwrap_or(u32::MAX).min(len);
        benitoite_vm::runtime::list::slice(&mut ctx, xs, n, len)
    }
}

builtin! {
    /// `List.range` の本体。
    name = "List.range",
    pure fn range(ctx, start: i64, end: i64) -> Value<'e> {
        if end <= start {
            return Ok(Value::EmptyList);
        }
        // i128 で差を計算し、端点の差が i64 を超えるときも上限超過として報告する（設計書 02-09）。
        let size = i128::from(end)
            .checked_sub(i128::from(start))
            .and_then(|n| u64::try_from(n).ok())
            .ok_or_else(|| Stop::Internal("range difference does not fit u64".into()))?;
        CheckedLen::elements(size, "List.range")?;
        let items = (start..end).map(Value::Int).collect::<Vec<_>>();
        benitoite_vm::runtime::list::from_values(&mut ctx, &items, "List.range")
    }
}

builtin! {
    /// `List.contains` の本体。
    name = "List.contains",
    pure fn contains(ctx, xs: Value<'e>, x: Value<'e>) -> bool {
        for value in benitoite_vm::runtime::list::to_vec(&ctx, xs)? {
            if benitoite_vm::runtime::equal::values_equal(&ctx, value, x)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

builtin! {
    /// `List.sort` の本体。
    name = "List.sort",
    pure fn sort(ctx, xs: Value<'e>) -> Value<'e> {
        let mut items = benitoite_vm::runtime::list::to_vec(&ctx, xs)?;
        // 比較器に不正な種類を渡さず、一要素だけの場合も型を確かめる
        // （設計書 03-06「List」、AGENTS.md「実装の規約」の「失敗を panic で表さない」）。
        if let Some(first) = items.first().copied() {
            for item in &items {
                compare(&ctx, first, *item)?;
            }
        }
        let mut failure = None;
        items.sort_by(|a, b| match compare(&ctx, *a, *b) {
            Ok(order) => order,
            Err(error) => {
                failure = Some(error);
                std::cmp::Ordering::Equal
            }
        });
        if let Some(error) = failure {
            return Err(error);
        }
        benitoite_vm::runtime::list::from_values(&mut ctx, &items, "List.sort")
    }
}

builtin! {
    /// `%List.length` の本体。
    name = "%List.length",
    pure fn pattern_length(ctx, xs: Value<'e>) -> i64 {
        length(ctx, xs)
    }
}

builtin! {
    /// `%List.getFront` の本体。
    name = "%List.getFront",
    pure fn get_front(ctx, xs: Value<'e>, i: i64) -> Value<'e> {
        let i =
            u32::try_from(i).map_err(|_| Stop::Internal("invalid list pattern front index".into()))?;
        benitoite_vm::runtime::list::get(&ctx, xs, i)?
            .ok_or_else(|| Stop::Internal("list pattern front index out of bounds".into()))
    }
}

builtin! {
    /// `%List.getBack` の本体。
    name = "%List.getBack",
    pure fn get_back(ctx, xs: Value<'e>, i: i64) -> Value<'e> {
        let n = benitoite_vm::runtime::list::len(&ctx, xs)?;
        let i = u32::try_from(i)
            .ok()
            .and_then(|i| n.checked_sub(i))
            .and_then(|i| i.checked_sub(1))
            .ok_or_else(|| Stop::Internal("invalid list pattern back index".into()))?;
        benitoite_vm::runtime::list::get(&ctx, xs, i)?
            .ok_or_else(|| Stop::Internal("list pattern back index out of bounds".into()))
    }
}

builtin! {
    /// `%List.slice` の本体。
    name = "%List.slice",
    pure fn slice(ctx, xs: Value<'e>, front: i64, back: i64) -> Value<'e> {
        let n = benitoite_vm::runtime::list::len(&ctx, xs)?;
        let (Ok(front), Ok(back)) = (u32::try_from(front), u32::try_from(back)) else {
            return Err(Stop::Internal("invalid list pattern slice bounds".into()));
        };
        let end = n
            .checked_sub(back)
            .filter(|end| *end >= front)
            .ok_or_else(|| Stop::Internal("list pattern slice out of bounds".into()))?;
        benitoite_vm::runtime::list::slice(&mut ctx, xs, front, end)
    }
}

fn compare<'e>(
    ctx: &benitoite_vm::runtime::heap::ValueCtx<'e>,
    a: Value<'e>,
    b: Value<'e>,
) -> Result<std::cmp::Ordering, Stop> {
    use std::cmp::Ordering;
    match (a, b) {
        (Value::Int(a), Value::Int(b)) => Ok(a.cmp(&b)),
        (Value::Int8(a), Value::Int8(b)) => Ok(a.cmp(&b)),
        (Value::Int16(a), Value::Int16(b)) => Ok(a.cmp(&b)),
        (Value::Int32(a), Value::Int32(b)) => Ok(a.cmp(&b)),
        (Value::UInt16(a), Value::UInt16(b)) => Ok(a.cmp(&b)),
        (Value::UInt32(a), Value::UInt32(b)) => Ok(a.cmp(&b)),
        (Value::UInt64(a), Value::UInt64(b)) => Ok(a.cmp(&b)),
        (Value::Byte(a), Value::Byte(b)) => Ok(a.cmp(&b)),
        (Value::Char(a), Value::Char(b)) => Ok(a.cmp(&b)),
        (Value::Float(a), Value::Float(b)) => Ok(match (a.is_nan(), b.is_nan()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => a
                .partial_cmp(&b)
                .ok_or_else(|| Stop::Internal("finite float comparison failed".into()))?,
        }),
        (Value::Float32(a), Value::Float32(b)) => Ok(match (a.is_nan(), b.is_nan()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => a
                .partial_cmp(&b)
                .ok_or_else(|| Stop::Internal("finite float comparison failed".into()))?,
        }),
        (Value::Obj(_), Value::Obj(_)) => {
            if let (Some(a), Some(b)) = (ctx.str(a), ctx.str(b)) {
                return Ok(a.cmp(b));
            }
            if let (Some(a), Some(b)) = (ctx.decimal(a), ctx.decimal(b)) {
                return Ok(a.cmp_num(b));
            }
            Err(Stop::Internal("List.sort expected ordered values".into()))
        }
        _ => Err(Stop::Internal(
            "List.sort expected matching ordered values".into(),
        )),
    }
}
builtin! {
    /// 標準の本体から呼ぶ非公開の `List.getFront`。
    name = "List.getFront",
    pure fn declared_get_front(ctx, xs: Value<'e>, index: i64) -> Value<'e> {
        get_front(ctx, xs, index)
    }
}

/// 部分の項目。番号は表の中の位置で決まるので、末尾以外には加えない。
pub const DECLS: &[BuiltinDecl] = &[
    length::DECL,
    is_empty::DECL,
    head::DECL,
    tail::DECL,
    get::DECL,
    prepend::DECL,
    append::DECL,
    concatenate::DECL,
    reverse::DECL,
    take::DECL,
    drop::DECL,
    range::DECL,
    contains::DECL,
    sort::DECL,
    pattern_length::DECL,
    get_front::DECL,
    get_back::DECL,
    slice::DECL,
    declared_get_front::DECL,
];

#[cfg(test)]
mod tests {
    // 本体の共有だけでは、範囲外の停止や取り出す位置の契約を保証できないため、
    // 両入口を独立した期待で照合する（設計書 07-03「Test design principles」）。
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」）。
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;
    use crate::builtins::funcs::operators::tests::direct;
    use benitoite_vm::runtime::heap::{Heap, HeapConfig};

    #[test]
    fn front_getters_match_lean_reply() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let xs = benitoite_vm::runtime::list::from_values(
                ctx,
                &[Value::Int(10), Value::Int(20)],
                "test",
            )
            .unwrap();
            for (xs, index, expected) in [
                // Lean: StandardSafe.frontReply の some v。
                (xs, 0, Ok(10)),
                // Lean: StandardSafe.frontReply の some v（最後の要素）。
                (xs, 1, Ok(20)),
                // Lean: StandardSafe.frontReply の負数。
                (xs, -1, Err("invalid list pattern front index")),
                // Lean: StandardSafe.frontReply の u32 上限超過。
                (xs, 4_294_967_296, Err("invalid list pattern front index")),
                // Lean: StandardSafe.frontReply の none（長さと等しい添字）。
                (xs, 2, Err("list pattern front index out of bounds")),
                // Lean: StandardSafe.frontReply の none（u32 上限は変換できる）。
                (
                    xs,
                    4_294_967_295,
                    Err("list pattern front index out of bounds"),
                ),
                // Lean: StandardSafe.frontReply の none（空リスト）。
                (
                    Value::EmptyList,
                    0,
                    Err("list pattern front index out of bounds"),
                ),
            ] {
                for actual in [
                    direct!(ctx, get_front, xs, index),
                    direct!(ctx, declared_get_front, xs, index),
                ] {
                    match expected {
                        Ok(value) => assert!(
                            matches!(actual, Ok(Value::Int(actual)) if actual == value),
                            "index={index}: {actual:?}"
                        ),
                        Err(message) => assert!(
                            matches!(actual, Err(Stop::Internal(ref actual)) if actual == message),
                            "index={index}: {actual:?}"
                        ),
                    }
                }
            }
        });
    }
}
