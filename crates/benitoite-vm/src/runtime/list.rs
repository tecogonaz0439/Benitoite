//! リストの値（設計書 03-06「Internal representation of List」、02-08「Value representation」）。
//!
//! 非空のリストは `ListNode` の頭を指す。tag の下位 2 ビットは、0 = 頭、
//! 1 = 厳密な内部ノード、2 = 緩和した内部ノード、3 = 葉。上位ビットは
//! シフト量（葉は 0、内部ノードは 5 刻み）であり、頭の tag は 0 とする。
//! 頭の欄は `[長さ, 根のシフト量, 根（空なら Unit）, 末尾の葉, 先頭のずれ]`。
//! 先頭のずれ d は、木と末尾の葉を順に並べた列の先頭から隠す要素の数であり、
//! `OFFSET_LIMIT`（1024）より小さく、根があれば根の要素数より、なければ末尾の葉の
//! 要素数より小さい（隠す要素は根の中か、根がなければ末尾の葉の中にある）。
//! 長さは隠した後の要素の数で、木と末尾の葉の要素の数の和は長さ + d である。
//! `tail` と、末尾まで残す切り出しのうち d が上限に収まるものは、木と葉を共有して
//! d だけを変えた頭を作る。根を使い切るときは根を外して末尾の葉を共有する。
//! d が上限に達するときだけ cut で左の境界の道筋を写し、d を 0 に戻す。
//! 緩和したノードの欄は `[子 k 個, 累積要素数 k 個]`、厳密なノードは子だけを持つ。
//!
//! 連結は末尾の葉を木へ押し込んで、両端の道筋を下から結合する。
//! 各高さの境界の並びが r 個のノードに s 個の子（葉では要素）を持つとき、
//! `r > ceil(s / 32) + 2` なら隣へ詰め直す（E_MAX = 2）。
//! 詰め直すときは 32 個ずつに詰め、区切りが合う満ちたノードは共有する。
//! 分割は両境界の道筋だけを写す。新しいノードの不変条件だけを debug_assert で検査する。
//! 長さ 2^24 は 32 進で 5 桁なので連結の根一段を含め MAX_SHIFT = 25 とし、cut の境界の単子鎖は根直下を 32 欄以内にまとめられる段も縮め、連結の履歴で高さを増やさない。

use crate::runtime::Stop;
use crate::runtime::heap::{CheckedLen, FieldsKind, Value, ValueCtx};
mod rrb;
pub use rrb::Cursor;
use rrb::{Tree, WIDTH};

/// 並びの順のリストを作る。
pub fn from_values<'e>(
    ctx: &mut ValueCtx<'e>,
    items: &[Value<'e>],
    function: &'static str,
) -> Result<Value<'e>, Stop> {
    let length =
        CheckedLen::elements(u64::try_from(items.len()).unwrap_or(u64::MAX), function)?.get();
    if length == 0 {
        return Ok(Value::EmptyList);
    }
    let tail_start = (items.len().checked_sub(1).ok_or_else(invalid_list)? / WIDTH)
        .checked_mul(WIDTH)
        .ok_or_else(invalid_list)?;
    let tail = rrb::leaf(ctx, items.get(tail_start..).ok_or_else(invalid_list)?)?;
    let mut nodes = items
        .get(..tail_start)
        .ok_or_else(invalid_list)?
        .chunks(WIDTH)
        .map(|c| rrb::leaf(ctx, c))
        .collect::<Result<Vec<_>, _>>()?;
    while nodes.len() > 1 {
        nodes = nodes
            .chunks(WIDTH)
            .map(|c| rrb::branch(ctx, c, false))
            .collect::<Result<_, _>>()?;
    }
    head(ctx, length, nodes.pop(), tail, 0)
}
/// 要素数を先に検査し、反復子から葉へ直接詰めて中間の値の並びを省く。
/// 外部の型付きの戻り値に要素数分の Vec<Value> を重ねて確保しないためである
/// （設計書 02-09「Executing external functions」、03-06「Internal representation of List」）。
pub fn from_iter_exact<'e>(
    ctx: &mut ValueCtx<'e>,
    length: u64,
    mut items: impl Iterator<Item = Value<'e>>,
    function: &'static str,
) -> Result<Value<'e>, Stop> {
    let mut builder = TryListBuilder::new(length, function)?;
    for _ in 0..builder.length {
        builder.push(ctx, items.next().ok_or_else(invalid_list))?;
    }
    if items.next().is_some() {
        return Err(invalid_list());
    }
    builder.finish(ctx)
}

/// 失敗しうる要素を小さい葉へ順次詰める、回収しない区間内の構築器。
/// 入れ子の外部の値を作業列で復号し、全要素の値の並びを保存せずに組み立てる。
pub struct TryListBuilder<'e> {
    length: u32,
    remaining: u32,
    buffer: [Value<'e>; WIDTH],
    buffered: usize,
    nodes: Vec<Tree<'e>>,
    tail: Option<Tree<'e>>,
}

impl<'e> TryListBuilder<'e> {
    /// 最初の要素を受け取る前に言語の要素数上限を検査する。
    pub fn new(length: u64, function: &'static str) -> Result<Self, Stop> {
        let length = CheckedLen::elements(length, function)?.get();
        Ok(Self {
            length,
            remaining: length,
            buffer: [Value::Unit; WIDTH],
            buffered: 0,
            nodes: Vec::with_capacity(usize::try_from(length).map_err(|_| invalid_list())? / WIDTH),
            tail: None,
        })
    }

    /// 要素の失敗を保存せず返し、葉が満ちたときだけヒープへ移す。
    pub fn push(
        &mut self,
        ctx: &mut ValueCtx<'e>,
        item: Result<Value<'e>, Stop>,
    ) -> Result<(), Stop> {
        let value = item?;
        self.remaining = self.remaining.checked_sub(1).ok_or_else(invalid_list)?;
        *self
            .buffer
            .get_mut(self.buffered)
            .ok_or_else(invalid_list)? = value;
        self.buffered = self.buffered.checked_add(1).ok_or_else(invalid_list)?;
        if self.buffered == WIDTH || self.remaining == 0 {
            let leaf = rrb::leaf(
                ctx,
                self.buffer.get(..self.buffered).ok_or_else(invalid_list)?,
            )?;
            self.buffered = 0;
            if self.remaining == 0 {
                self.tail = Some(leaf);
            } else {
                self.nodes.push(leaf);
            }
        }
        Ok(())
    }

    /// 宣言した個数が揃ったことを確認し、葉から内部ノードと頭を作る。
    pub fn finish(mut self, ctx: &mut ValueCtx<'e>) -> Result<Value<'e>, Stop> {
        if self.remaining != 0 {
            return Err(invalid_list());
        }
        if self.length == 0 {
            return Ok(Value::EmptyList);
        }
        while self.nodes.len() > 1 {
            self.nodes = self
                .nodes
                .chunks(WIDTH)
                .map(|c| rrb::branch(ctx, c, false))
                .collect::<Result<_, _>>()?;
        }
        head(
            ctx,
            self.length,
            self.nodes.pop(),
            self.tail.ok_or_else(invalid_list)?,
            0,
        )
    }
}
/// 長さ。リストでなければ `Stop::Internal`。
pub fn len<'e>(ctx: &ValueCtx<'e>, list: Value<'e>) -> Result<u32, Stop> {
    if matches!(list, Value::EmptyList) {
        return Ok(0);
    }
    if !is_list(ctx, list) {
        return Err(invalid_list());
    }
    let length = integer(ctx, list, 0)?;
    if length == 0 || u64::from(length) > benitoite_core::base::limits::MAX_LIST_LEN {
        return Err(invalid_list());
    }
    Ok(length)
}
/// 位置 `i` の要素。範囲の外なら `None`。
pub fn get<'e>(ctx: &ValueCtx<'e>, list: Value<'e>, i: u32) -> Result<Option<Value<'e>>, Stop> {
    let length = len(ctx, list)?;
    if i >= length {
        return Ok(None);
    }
    let (root, tail, skip) = parts(ctx, list, length)?;
    // 先頭のずれを足して、木と末尾の葉を並べた列の中の位置にする。
    let i = i.checked_add(skip).ok_or_else(invalid_list)?;
    let tree_len = total_len(length, skip)?
        .checked_sub(tail.size)
        .ok_or_else(invalid_list)?;
    let item = if i >= tree_len {
        rrb::lookup(ctx, tail, i.checked_sub(tree_len).ok_or_else(invalid_list)?)?
    } else {
        rrb::lookup(ctx, root.ok_or_else(invalid_list)?, i)?
    };
    Ok(Some(item))
}
/// 先頭のずれの上限。隠して保持する要素は 1023 個まで（葉 32 枚分に満たない）とし、
/// 左の境界の道筋の写しを、`tail` の 1024 回に一回にまとめる（設計書 03-06「Internal representation of List」）。
const OFFSET_LIMIT: u32 = 1024;

/// 先頭の要素を除いたリスト。空なら `None`。
/// 先頭のずれが上限に収まる間は木と葉を共有し、頭だけを作る（`slice` の先頭のずれの経路）。
pub fn tail<'e>(ctx: &mut ValueCtx<'e>, list: Value<'e>) -> Result<Option<Value<'e>>, Stop> {
    let length = len(ctx, list)?;
    if length == 0 {
        Ok(None)
    } else {
        Ok(Some(slice_within(ctx, list, length, 1, length)?))
    }
}
/// 元のリストを共有し、先頭に要素を加える。
pub fn prepend<'e>(
    ctx: &mut ValueCtx<'e>,
    list: Value<'e>,
    x: Value<'e>,
    function: &'static str,
) -> Result<Value<'e>, Stop> {
    checked_sum(len(ctx, list)?, 1, function)?;
    let one = from_values(ctx, &[x], function)?;
    concat(ctx, one, list, function)
}
/// 元のリストを変えず、末尾に要素を加える。
pub fn append<'e>(
    ctx: &mut ValueCtx<'e>,
    list: Value<'e>,
    x: Value<'e>,
    function: &'static str,
) -> Result<Value<'e>, Stop> {
    let old_len = len(ctx, list)?;
    let length = checked_sum(old_len, 1, function)?;
    if old_len == 0 {
        return from_values(ctx, &[x], function);
    }
    // 追加は右端だけを変え、最初の葉を縮めないので、先頭のずれをそのまま保つ。
    let (mut root, tail, skip) = parts(ctx, list, old_len)?;
    let tail = if tail.size < 32 {
        #[cfg(feature = "heap-safe")]
        {
            rrb::append_leaf(ctx, tail, x)?
        }
        #[cfg(not(feature = "heap-safe"))]
        {
            let mut items = rrb::elements(ctx, tail)?;
            items.push(x);
            rrb::leaf(ctx, &items)?
        }
    } else {
        root = Some(rrb::push_leaf(ctx, root, tail)?);
        rrb::leaf(ctx, &[x])?
    };
    head(ctx, length, root, tail, skip)
}
/// 二つのリストを順に連結する。
pub fn concat<'e>(
    ctx: &mut ValueCtx<'e>,
    a: Value<'e>,
    b: Value<'e>,
    function: &'static str,
) -> Result<Value<'e>, Stop> {
    let a_len = len(ctx, a)?;
    let b_len = len(ctx, b)?;
    let length = checked_sum(a_len, b_len, function)?;
    if a_len == 0 {
        return Ok(b);
    }
    if b_len == 0 {
        return Ok(a);
    }
    // 連結は境界の葉の要素を詰め直すので、隠した要素を先に落とした形で結ぶ。
    let (ar, at) = exact_parts(ctx, a, a_len)?;
    let (br, bt) = exact_parts(ctx, b, b_len)?;
    let a = rrb::push_leaf(ctx, ar, at)?;
    let b = rrb::push_leaf(ctx, br, bt)?;
    let joined = rrb::join(ctx, a, b)?;
    let (root, tail) = rrb::pop_leaf(ctx, joined)?;
    head(ctx, length, root, tail, 0)
}
/// 位置 `start` 以上 `end` 未満の要素のリスト（`start` と `end` は長さの中に切り詰める）。
pub fn slice<'e>(
    ctx: &mut ValueCtx<'e>,
    list: Value<'e>,
    start: u32,
    end: u32,
) -> Result<Value<'e>, Stop> {
    let length = len(ctx, list)?;
    slice_within(ctx, list, length, start.min(length), end.min(length))
}
/// 長さを読んだ後の `slice`。`start` と `end` は長さの中にある。
fn slice_within<'e>(
    ctx: &mut ValueCtx<'e>,
    list: Value<'e>,
    length: u32,
    start: u32,
    end: u32,
) -> Result<Value<'e>, Stop> {
    if start >= end {
        return Ok(Value::EmptyList);
    }
    if start == 0 && end == length {
        return Ok(list);
    }
    let count = end.checked_sub(start).ok_or_else(invalid_list)?;
    let (root, tail, skip) = parts(ctx, list, length)?;
    // 以下の位置は、先頭のずれを足した、木と末尾の葉を並べた列の中の位置である。
    let start = start.checked_add(skip).ok_or_else(invalid_list)?;
    let end = end.checked_add(skip).ok_or_else(invalid_list)?;
    let tree_len = total_len(length, skip)?
        .checked_sub(tail.size)
        .ok_or_else(invalid_list)?;
    if end == total_len(length, skip)? {
        // 末尾まで残す切り出し（tail など）は、先頭のずれが上限に収まる間、木と葉を共有して
        // ずれだけを変える。根の大きさは頭から求まるので、木を降りずに判定できる。
        if start >= tree_len {
            // 根をすべて隠すなら根を外し、末尾の葉を共有する。ずれは葉の中に収まる。
            return head(
                ctx,
                count,
                None,
                tail,
                start.checked_sub(tree_len).ok_or_else(invalid_list)?,
            );
        }
        if start < OFFSET_LIMIT {
            return head(ctx, count, root, tail, start);
        }
        // 上限に達したら左の境界の道筋を写して隠した要素を落とす。元の末尾の葉は
        // 切り出しに含まれるので、押し込み直さずに共有する。
        let root = rrb::cut(ctx, root.ok_or_else(invalid_list)?, start, tree_len)?;
        return head(ctx, count, Some(root), tail, 0);
    }
    if start >= tree_len {
        let sliced = rrb::cut(
            ctx,
            tail,
            start.checked_sub(tree_len).ok_or_else(invalid_list)?,
            end.checked_sub(tree_len).ok_or_else(invalid_list)?,
        )?;
        return head(ctx, count, None, sliced, 0);
    }
    let tree = if end <= tree_len {
        root.ok_or_else(invalid_list)?
    } else {
        rrb::push_leaf(ctx, root, tail)?
    };
    let cut = rrb::cut(ctx, tree, start, end)?;
    let (root, tail) = rrb::pop_leaf(ctx, cut)?;
    head(ctx, count, root, tail, 0)
}
/// 要素を先頭から順に並べた `Vec`。
pub fn to_vec<'e>(ctx: &ValueCtx<'e>, list: Value<'e>) -> Result<Vec<Value<'e>>, Stop> {
    let capacity = usize::try_from(len(ctx, list)?).map_err(|_| invalid_list())?;
    let mut items = Vec::with_capacity(capacity);
    let mut cursor = cursor(ctx, list)?;
    while let Some(item) = cursor.next(ctx)? {
        items.push(item);
    }
    if items.len() != capacity {
        return Err(invalid_list());
    }
    Ok(items)
}

/// リストの値か。内部ノードと葉をリストの値として受け付けない。
pub fn is_list<'e>(ctx: &ValueCtx<'e>, list: Value<'e>) -> bool {
    matches!(list, Value::EmptyList)
        || (ctx.fields_header(list) == Some((FieldsKind::ListNode, rrb::HEAD))
            && ctx.fields_len(list) == Some(5))
}
/// 表現を外へ見せず、要素を順に辿る走査を作る。
pub fn cursor<'e>(ctx: &ValueCtx<'e>, list: Value<'e>) -> Result<Cursor<'e>, Stop> {
    let length = len(ctx, list)?;
    if length == 0 {
        return Ok(Cursor::new(None, None, 0));
    }
    let (root, tail, skip) = parts(ctx, list, length)?;
    Ok(Cursor::new(root, Some(tail), skip))
}
fn integer<'e>(ctx: &ValueCtx<'e>, list: Value<'e>, i: u32) -> Result<u32, Stop> {
    ctx.field(list, i)
        .and_then(Value::as_int)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(invalid_list)
}
fn checked_sum(a: u32, b: u32, function: &'static str) -> Result<u32, Stop> {
    Ok(CheckedLen::elements(
        u64::from(a)
            .checked_add(u64::from(b))
            .ok_or_else(invalid_list)?,
        function,
    )?
    .get())
}
/// 木と末尾の葉の要素の数の和（長さ + 先頭のずれ）。
fn total_len(length: u32, skip: u32) -> Result<u32, Stop> {
    length.checked_add(skip).ok_or_else(invalid_list)
}
/// 頭から根・末尾の葉・先頭のずれを読み、ずれが上限と根（なければ末尾の葉）に収まることを確かめる。
fn parts<'e>(
    ctx: &ValueCtx<'e>,
    list: Value<'e>,
    length: u32,
) -> Result<(Option<Tree<'e>>, Tree<'e>, u32), Stop> {
    let tail = rrb::leaf_tree(ctx, ctx.field(list, 3).ok_or_else(invalid_list)?)?;
    let skip = integer(ctx, list, 4)?;
    if skip >= OFFSET_LIMIT {
        return Err(invalid_list());
    }
    let size = total_len(length, skip)?
        .checked_sub(tail.size)
        .ok_or_else(invalid_list)?;
    let shift = integer(ctx, list, 1)?;
    if shift % rrb::BITS != 0 || shift > rrb::MAX_SHIFT {
        return Err(invalid_list());
    }
    let value = ctx.field(list, 2).ok_or_else(invalid_list)?;
    // 根がなければ長さが 1 以上なので、ずれは末尾の葉の中にある。
    let root = if size == 0 {
        if !matches!(value, Value::Unit) || shift != 0 {
            return Err(invalid_list());
        }
        None
    } else {
        if skip >= size {
            return Err(invalid_list());
        }
        Some(Tree { value, shift, size })
    };
    Ok((root, tail, skip))
}
/// 先頭のずれを落とした根と末尾の葉。ずれは根（なければ末尾の葉）の中にあるので、
/// 左の境界の道筋とその葉の残りだけを写す。
fn exact_parts<'e>(
    ctx: &mut ValueCtx<'e>,
    list: Value<'e>,
    length: u32,
) -> Result<(Option<Tree<'e>>, Tree<'e>), Stop> {
    let (root, tail, skip) = parts(ctx, list, length)?;
    if skip == 0 {
        return Ok((root, tail));
    }
    match root {
        None => Ok((None, rrb::cut(ctx, tail, skip, tail.size)?)),
        Some(tree) => Ok((Some(rrb::cut(ctx, tree, skip, tree.size)?), tail)),
    }
}
fn head<'e>(
    ctx: &mut ValueCtx<'e>,
    length: u32,
    root: Option<Tree<'e>>,
    tail: Tree<'e>,
    skip: u32,
) -> Result<Value<'e>, Stop> {
    // 作成と追加は子が一つの根を作らず、連結・切り出しは各操作が根を縮める。
    // 頭では辿り直さず、末尾の葉だけを写す追加の定数の費用を保つ。
    debug_assert_eq!(
        root.map_or(0, |tree| tree.size).checked_add(tail.size),
        length.checked_add(skip)
    );
    debug_assert!(root.is_none_or(|tree| tree.shift <= rrb::MAX_SHIFT));
    // 隠す要素は根（なければ末尾の葉）の中に収まり、保持する隠した要素は 1023 個までである。
    debug_assert!(skip < OFFSET_LIMIT && skip < root.map_or(tail.size, |tree| tree.size));
    let (value, shift) = root.map_or((Value::Unit, 0), |tree| (tree.value, tree.shift));
    ctx.alloc_fields(
        FieldsKind::ListNode,
        rrb::HEAD,
        &[
            Value::Int(i64::from(length)),
            Value::Int(i64::from(shift)),
            value,
            tail.value,
            Value::Int(i64::from(skip)),
        ],
    )
}
fn invalid_list() -> Stop {
    Stop::Internal("invalid persistent list value or node".into())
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
    use super::*;
    use crate::runtime::heap::{Heap, HeapConfig};
    use crate::runtime::{ResourceError, SizeUnit};
    use benitoite_core::base::limits::MAX_LIST_LEN;

    // 作成時の関門: 公開 API の要素の順・永続性・上限と、非再帰の走査を守る。
    // Vec を独立したモデルにし、位置や共有の誤りを捕まえる。既存のヒープのテストは
    // リストの操作を呼ばない。本番にテスト用の口は加えず、上限の頭だけ準備する。
    fn ints<'e>(ctx: &ValueCtx<'e>, list: Value<'e>) -> Vec<i64> {
        to_vec(ctx, list)
            .unwrap()
            .into_iter()
            .map(|v| v.as_int().unwrap())
            .collect()
    }

    #[test]
    fn fallible_leaf_builder_propagates_element_failure_and_checks_completion() {
        // 関門: 入れ子の復号の失敗を葉の構築でそのまま返す。成功だけの反復子の
        // 試験では失敗の握りつぶしを捕まえない。葉の境界の直前・直後を小さく試す。
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            for good in [0, 31, 32, 33] {
                let mut builder = TryListBuilder::new(64, "test").unwrap();
                for i in 0..good {
                    builder.push(ctx, Ok(Value::Int(i))).unwrap();
                }
                let failure = Stop::Internal("nested element failure".into());
                assert_eq!(builder.push(ctx, Err(failure.clone())), Err(failure));
            }
            let mut builder = TryListBuilder::new(2, "test").unwrap();
            builder.push(ctx, Ok(Value::Int(1))).unwrap();
            assert!(matches!(builder.finish(ctx), Err(Stop::Internal(_))));
            let mut builder = TryListBuilder::new(0, "test").unwrap();
            assert!(matches!(
                builder.push(ctx, Ok(Value::Unit)),
                Err(Stop::Internal(_))
            ));
        });
    }

    // 関門: 葉の境界と末尾を既存の構築と同じに保ち、構造の等値と長さを守る。
    // 新しい入口の要素数の不一致と確保前の上限検査は、既存の操作の検査では届かない。
    // 本番にテスト用の入口を加えず、反復子からの構築そのものを呼ぶ。
    // spec: 03-06 Internal representation of List
    #[test]
    fn iterator_build_matches_values_at_leaf_and_tree_boundaries() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            for length in [0, 1, 31, 32, 33, 1023, 1024, 1025, 1056, 1057, 32768, 32769] {
                let values: Vec<_> = (0..length).map(Value::Int).collect();
                let expected = from_values(ctx, &values, "test").unwrap();
                let actual = from_iter_exact(
                    ctx,
                    u64::try_from(length).unwrap(),
                    values.iter().copied(),
                    "test",
                )
                .unwrap();
                assert_eq!(len(ctx, actual).unwrap(), u32::try_from(length).unwrap());
                assert!(crate::runtime::equal::values_equal(ctx, actual, expected).unwrap());
                // 要素の等値だけでは見えない、頭・内部ノード・葉・末尾の形も比べる。
                let mut pending = vec![(actual, expected)];
                while let Some((actual, expected)) = pending.pop() {
                    assert_eq!(ctx.fields_header(actual), ctx.fields_header(expected));
                    assert_eq!(ctx.fields_len(actual), ctx.fields_len(expected));
                    if let Some(count) = ctx.fields_len(actual) {
                        for i in 0..count {
                            let a = ctx.field(actual, i).unwrap();
                            let b = ctx.field(expected, i).unwrap();
                            pending.push((a, b));
                        }
                    } else {
                        assert!(
                            crate::runtime::equal::values_equal(ctx, actual, expected).unwrap()
                        );
                    }
                }
            }
        });
    }

    // 関門: 宣言した長さに合わせて要素を捨てたり空きを補ったりせず、不整合を停止にする。
    // 過大な長さは反復子を読む前に拒否し、実際の巨大なリストは作らない。
    #[test]
    fn iterator_build_rejects_length_mismatches_and_checks_limit_first() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            for (declared, supplied) in [(0, 1), (1, 0), (31, 32), (32, 31), (33, 32), (33, 34)] {
                assert!(matches!(
                    from_iter_exact(ctx, declared, (0..supplied).map(Value::Int), "test"),
                    Err(Stop::Internal(_))
                ));
            }
        });
        let before = heap.stats().allocations;
        heap.epoch(|ctx| {
            let unread = std::iter::from_fn(|| panic!("oversized iterator was read"));
            assert_eq!(
                from_iter_exact(ctx, MAX_LIST_LEN + 1, unread, "test").unwrap_err(),
                Stop::Resource(ResourceError::ValueTooLarge {
                    function: "test",
                    size: MAX_LIST_LEN + 1,
                    unit: SizeUnit::Elements,
                    limit: MAX_LIST_LEN,
                })
            );
        });
        assert_eq!(heap.stats().allocations, before);
    }

    #[test]
    fn operations_match_vec_and_keep_previous_lists() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let mut list =
                from_values(ctx, &[Value::Int(1), Value::Int(2), Value::Int(3)], "list").unwrap();
            let mut model = vec![1, 2, 3];
            let original = list;
            let prefixed = prepend(ctx, list, Value::Int(0), "prepend").unwrap();
            assert_eq!(
                {
                    let held = tail(ctx, prefixed).unwrap().unwrap();
                    ints(ctx, held)
                },
                ints(ctx, original)
            );
            assert_eq!(ints(ctx, original), vec![1, 2, 3]);
            assert_eq!(ints(ctx, prefixed), vec![0, 1, 2, 3]);
            let joined = concat(ctx, prefixed, original, "concat").unwrap();
            assert_eq!(
                {
                    let held = slice(ctx, joined, 4, u32::MAX).unwrap();
                    ints(ctx, held)
                },
                ints(ctx, original)
            );
            assert_eq!(
                {
                    let held = slice(ctx, original, 1, u32::MAX).unwrap();
                    ints(ctx, held)
                },
                {
                    let held = tail(ctx, original).unwrap().unwrap();
                    ints(ctx, held)
                }
            );
            for (start, end, expected) in [
                (0, u32::MAX, vec![1, 2, 3]),
                (1, 2, vec![2]),
                (9, 20, vec![]),
                (2, 1, vec![]),
                (1, 1, vec![]),
            ] {
                assert_eq!(
                    {
                        let held = slice(ctx, original, start, end).unwrap();
                        ints(ctx, held)
                    },
                    expected
                );
            }
            let empty = from_values(ctx, &[], "list").unwrap();
            assert!(matches!(empty, Value::EmptyList));
            assert!(tail(ctx, empty).unwrap().is_none());
            assert!(get(ctx, empty, 0).unwrap().is_none());
            assert_eq!(
                {
                    let held = append(ctx, empty, Value::Int(7), "append").unwrap();
                    ints(ctx, held)
                },
                vec![7]
            );
            assert_eq!(
                {
                    let held = prepend(ctx, empty, Value::Int(7), "prepend").unwrap();
                    ints(ctx, held)
                },
                vec![7]
            );
            assert!({
                let held = concat(ctx, empty, original, "concat").unwrap();
                ctx.same_object(held, original)
            });
            assert_eq!(
                {
                    let held = concat(ctx, original, empty, "concat").unwrap();
                    ints(ctx, held)
                },
                vec![1, 2, 3]
            );
            let mut seed = 0x06_u64;
            let mut history = Vec::new();
            let steps = if cfg!(miri) { 30 } else { 300 };
            for n in 0..steps {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                history.push((list, model.clone()));
                match (seed >> 32) % 6 {
                    0 => {
                        list = prepend(ctx, list, Value::Int(n), "prepend").unwrap();
                        model.insert(0, n);
                    }
                    1 => {
                        list = append(ctx, list, Value::Int(n), "append").unwrap();
                        model.push(n);
                    }
                    2 => {
                        let extra =
                            from_values(ctx, &[Value::Int(n), Value::Int(-n)], "list").unwrap();
                        list = concat(ctx, list, extra, "concat").unwrap();
                        model.extend([n, -n]);
                    }
                    3 => {
                        let start = (seed % 12) as u32;
                        let end = ((seed >> 8) % 15) as u32;
                        list = slice(ctx, list, start, end).unwrap();
                        let start = (start as usize).min(model.len());
                        let end = (end as usize).min(model.len()).max(start);
                        model = model[start..end].to_vec();
                    }
                    4 => {
                        list = tail(ctx, list).unwrap().unwrap_or(Value::EmptyList);
                        if !model.is_empty() {
                            model.remove(0);
                        }
                    }
                    5 => {
                        let values: Vec<_> = model.iter().copied().map(Value::Int).collect();
                        list = from_values(ctx, &values, "list").unwrap();
                    }
                    _ => unreachable!(),
                }
                assert_eq!(len(ctx, list).unwrap() as usize, model.len());
                assert_eq!(ints(ctx, list), model);
                for i in 0..=model.len() {
                    assert_eq!(
                        get(ctx, list, i as u32)
                            .unwrap()
                            .map(|v| v.as_int().unwrap()),
                        model.get(i).copied()
                    );
                }
                assert!(get(ctx, list, u32::MAX).unwrap().is_none());
            }
            for (old, expected) in history {
                assert_eq!(ints(ctx, old), expected);
            }
        });
        assert!(heap.take_fault().is_none());
    }

    fn oversized_head<'e>(ctx: &mut ValueCtx<'e>) -> Value<'e> {
        // 上限の失敗は長さだけで決まり、実際に 2^24 要素を作る必要がない。
        ctx.alloc_fields(
            FieldsKind::ListNode,
            rrb::HEAD,
            &[
                Value::Int(i64::try_from(MAX_LIST_LEN).unwrap()),
                Value::Int(0),
                Value::Unit,
                Value::Unit,
                Value::Int(0),
            ],
        )
        .unwrap()
    }

    #[test]
    fn limits_and_invalid_inputs_fail_before_building_nodes() {
        let mut heap = Heap::new(HeapConfig::default());
        let (large, one) = heap.epoch(|ctx| {
            (
                {
                    let held = oversized_head(ctx);
                    ctx.new_slot(held)
                },
                {
                    let held = from_values(ctx, &[Value::Unit], "list").unwrap();
                    ctx.new_slot(held)
                },
            )
        });
        let before = heap.stats().allocations;
        heap.epoch(|ctx| {
            let list = ctx.load(&large);
            for (function, result) in [
                ("prepend", prepend(ctx, list, Value::Unit, "prepend")),
                ("append", append(ctx, list, Value::Unit, "append")),
                ("concat", {
                    let held = ctx.load(&one);
                    concat(ctx, list, held, "concat")
                }),
            ] {
                assert_eq!(
                    result.unwrap_err(),
                    Stop::Resource(ResourceError::ValueTooLarge {
                        function,
                        size: 16777217,
                        unit: SizeUnit::Elements,
                        limit: 16777216,
                    })
                );
            }
            ctx.discard(vec![large, one]);
        });
        assert_eq!(heap.stats().allocations, before);
        heap.epoch(|ctx| {
            for invalid in [
                Value::Unit,
                Value::Int(1),
                ctx.alloc_str("x", "test").unwrap(),
                ctx.alloc_fields(FieldsKind::Ctor, 0, &[]).unwrap(),
            ] {
                assert!(matches!(len(ctx, invalid), Err(Stop::Internal(_))));
                assert!(matches!(get(ctx, invalid, 0), Err(Stop::Internal(_))));
                assert!(matches!(tail(ctx, invalid), Err(Stop::Internal(_))));
                assert!(matches!(to_vec(ctx, invalid), Err(Stop::Internal(_))));
                assert!(matches!(slice(ctx, invalid, 0, 0), Err(Stop::Internal(_))));
            }
        });
        assert!(heap.take_fault().is_none());
    }

    // 先頭がずれたまま、末尾を満たしてから根に移す。各時点の版を後から調べる
    // （設計書 03-06「Internal representation of List」）。
    #[test]
    fn shifted_tail_append_preserves_previous_versions() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let values: Vec<_> = (0..31).map(Value::Int).collect();
            let original = from_values(ctx, &values, "list").unwrap();
            let shifted = tail(ctx, original).unwrap().unwrap();
            let full = append(ctx, shifted, Value::Int(31), "append").unwrap();
            let next = append(ctx, full, Value::Int(32), "append").unwrap();
            for (list, end, size) in [(shifted, 31, 31), (full, 32, 32), (next, 33, 1)] {
                let (_, leaf, skip) = parts(ctx, list, len(ctx, list).unwrap()).unwrap();
                assert_eq!((leaf.size, skip), (size, 1));
                assert_eq!(ints(ctx, list), (1..end).collect::<Vec<_>>());
                assert_valid_tree(ctx, list);
            }
            assert_eq!(ints(ctx, original), (0..31).collect::<Vec<_>>());
            assert_valid_tree(ctx, original);
        });
    }

    // 根の先頭を最大 1023 要素隠したまま、満杯の末尾を既存の根に加える。
    // 根の大きさと先頭のずれを各版で確かめる（設計書 03-06「Internal representation of List」）。
    #[cfg(feature = "heap-safe")]
    #[test]
    fn rooted_shifted_tail_append_keeps_the_root_and_previous_versions() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            for (count, start, size, shift) in
                [(63, 1, 32, 0), (63, 31, 32, 0), (1055, 1023, 1024, 5)]
            {
                let values: Vec<_> = (0..i64::from(count)).map(Value::Int).collect();
                let original = from_values(ctx, &values, "list").unwrap();
                let shifted = if start == 1 {
                    tail(ctx, original).unwrap().unwrap()
                } else {
                    slice(ctx, original, start, count).unwrap()
                };
                let full = append(ctx, shifted, Value::Int(i64::from(count)), "append").unwrap();
                let next = append(ctx, full, Value::Int(i64::from(count + 1)), "append").unwrap();
                for (list, end, root_size, root_shift, leaf_size) in [
                    (shifted, count, size, shift, 31),
                    (full, count + 1, size, shift, 32),
                    (next, count + 2, size + 32, shift + 5, 1),
                ] {
                    let length = len(ctx, list).unwrap();
                    let (root, leaf, skip) = parts(ctx, list, length).unwrap();
                    let root = root.unwrap();
                    assert_eq!(
                        (root.size, root.shift, leaf.size, skip),
                        (root_size, root_shift, leaf_size, start)
                    );
                    let boundary = root_size - start;
                    for i in [0, boundary - 1, boundary, length - 1] {
                        assert_eq!(
                            get(ctx, list, i).unwrap().unwrap().as_int(),
                            Some(i64::from(start + i))
                        );
                    }
                    assert_eq!(
                        ints(ctx, list),
                        (i64::from(start)..i64::from(end)).collect::<Vec<_>>()
                    );
                    assert_valid_tree(ctx, list);
                }
                assert_eq!(
                    ints(ctx, original),
                    (0..i64::from(count)).collect::<Vec<_>>()
                );
                assert_valid_tree(ctx, original);
            }
        });
    }

    // 通常の追加では呼び出し前に除かれる入力を、葉の検査に直接渡す
    // （設計書 03-06「Internal representation of List」）。
    #[cfg(feature = "heap-safe")]
    #[test]
    fn append_leaf_rejects_wrong_role_size_and_full_leaf() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let one = rrb::leaf(ctx, &[Value::Unit]).unwrap();
            let value = ctx
                .alloc_fields(FieldsKind::ListNode, 1, &[Value::Unit])
                .unwrap();
            let full = rrb::leaf(ctx, &[Value::Unit; rrb::WIDTH]).unwrap();
            for tree in [Tree { value, ..one }, Tree { size: 2, ..one }, full] {
                assert_eq!(
                    rrb::append_leaf(ctx, tree, Value::Unit).err(),
                    Some(invalid_list())
                );
            }
        });
    }

    // 関門: 葉の要素の読み出しが、末尾の葉の大きさの境で順と旧値を保ち、役割か欄の数が
    // 親の示す大きさと合わない葉を、要素を返さずに同じ停止で断る。既存の無作為の試験は、
    // 末尾の葉が 1・31・32 要素のときの追加を必ずは通らず、壊れた葉の値も作らない。
    // 壊れた葉は根に置き、要素を読む切り出しから届かせる（末尾の欄は先に別の検査が断る）。
    // spec: 03-06 Internal representation of List
    #[test]
    fn leaf_reads_keep_order_at_tail_boundaries_and_reject_mismatched_leaves() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            for n in [
                0_i64, 1, 2, 31, 32, 33, 63, 64, 65, 1023, 1024, 1025, 1055, 1056, 1057,
            ] {
                let values: Vec<_> = (0..n).map(Value::Int).collect();
                let list = from_values(ctx, &values, "list").unwrap();
                let appended = append(ctx, list, Value::Int(-1), "append").unwrap();
                let mut model: Vec<_> = (0..n).collect();
                assert_eq!(ints(ctx, list), model, "before {n}");
                model.push(-1);
                assert_eq!(ints(ctx, appended), model, "after {n}");
                assert_valid_tree(ctx, appended);
            }
            #[cfg(feature = "heap-safe")]
            {
                // 要素数が合っていても、末尾が葉でなければ追加できない。
                let bad = ctx
                    .alloc_fields(FieldsKind::ListNode, 1, &[Value::Unit])
                    .unwrap();
                let list = ctx
                    .alloc_fields(
                        FieldsKind::ListNode,
                        rrb::HEAD,
                        &[
                            Value::Int(1),
                            Value::Int(0),
                            Value::Unit,
                            bad,
                            Value::Int(0),
                        ],
                    )
                    .unwrap();
                assert_eq!(
                    append(ctx, list, Value::Unit, "append").unwrap_err(),
                    invalid_list()
                );
            }
            // 長さ 33・ずれ 0 の頭は、根に大きさ 32 の葉を、末尾に 1 要素の葉を持つ。
            // タグは「シフト量 << 2 | 役割」で、葉は 3、厳密な内部ノードは 1。
            let tail_leaf = rrb::leaf(ctx, &[Value::Int(99)]).unwrap().value;
            let items = |count: i64| (0..count).map(Value::Int).collect::<Vec<_>>();
            let roots = [
                (
                    "valid leaf",
                    ctx.alloc_fields(FieldsKind::ListNode, 3, &items(32)),
                ),
                (
                    "short leaf",
                    ctx.alloc_fields(FieldsKind::ListNode, 3, &items(31)),
                ),
                (
                    "long leaf",
                    ctx.alloc_fields(FieldsKind::ListNode, 3, &items(33)),
                ),
                (
                    "strict node",
                    ctx.alloc_fields(FieldsKind::ListNode, 1, &items(32)),
                ),
                (
                    "constructor",
                    ctx.alloc_fields(FieldsKind::Ctor, 3, &items(32)),
                ),
            ];
            for (name, root) in roots {
                let list = ctx
                    .alloc_fields(
                        FieldsKind::ListNode,
                        rrb::HEAD,
                        &[
                            Value::Int(33),
                            Value::Int(0),
                            root.unwrap(),
                            tail_leaf,
                            Value::Int(0),
                        ],
                    )
                    .unwrap();
                let result = slice(ctx, list, 0, 5).map(|held| ints(ctx, held));
                if name == "valid leaf" {
                    assert_eq!(result, Ok(vec![0, 1, 2, 3, 4]));
                } else {
                    assert_eq!(result, Err(invalid_list()), "{name}");
                }
            }
        });
        assert!(heap.take_fault().is_none());
    }

    #[test]
    #[ignore = "long: 大きさで確かめるテスト。全体の検査（scripts/check.sh --full）で走らせる"]
    fn ten_million_elements_are_traversed_without_rust_recursion() {
        // Miri でも同じ操作の経路を調べ、解釈するセルの数だけ減らす。
        let count: u32 = if cfg!(miri) { 24 } else { 10_000_000 };
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let values: Vec<_> = (0..count).map(|i| Value::Int(i64::from(i))).collect();
            let list = from_values(ctx, &values, "list").unwrap();
            drop(values);
            assert_eq!(len(ctx, list).unwrap(), count);
            let values = to_vec(ctx, list).unwrap();
            assert_eq!(values.len(), count as usize);
            for (i, value) in values.into_iter().enumerate() {
                assert_eq!(value.as_int(), Some(i as i64));
            }
            let part = slice(ctx, list, count - 3, count - 1).unwrap();
            assert_eq!(
                ints(ctx, part),
                vec![i64::from(count - 3), i64::from(count - 2)]
            );
            assert_eq!(len(ctx, list).unwrap(), count);
        });
        assert!(heap.take_fault().is_none());
    }
    // 関門: 境界をまたぐ連結・分割・追加の組み合わせと旧値の永続性を公開 API で守る。
    // 小さいモデルでは内部ノードの境界に届かず、単独の大きい作成では緩和を作らない。
    // 独立した Vec を使い、内部の高さや対象の同一性は期待値にしない。公開の口は増やさない。
    #[test]
    fn boundary_operations_match_vec_and_preserve_shared_inputs() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let boundaries = [
                0_usize, 1, 31, 32, 33, 63, 64, 65, 1023, 1024, 1025, 1055, 1056, 1057, 32767,
                32768, 32769,
            ];
            let sizes = if cfg!(miri) {
                &boundaries[..7]
            } else {
                &boundaries[..]
            };
            let mut seed = 0x36_0211_u64;
            let mut versions = Vec::new();
            for &n in sizes {
                let model: Vec<_> = (0..n).map(|i| i64::try_from(i).unwrap()).collect();
                let values: Vec<_> = model.iter().copied().map(Value::Int).collect();
                let list = from_values(ctx, &values, "list").unwrap();
                versions.push((list, model));
            }
            let steps = if cfg!(miri) { 12 } else { 320 };
            for step in 0..steps {
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let a_index = usize::try_from(seed >> 32).unwrap() % versions.len();
                let b_index = usize::try_from(seed & 0xffff).unwrap() % versions.len();
                let (a, mut model) = versions[a_index].clone();
                let (b, other) = versions[b_index].clone();
                let before_a = ints(ctx, a);
                let before_b = ints(ctx, b);
                let result = match step % 8 {
                    0 => {
                        let items: Vec<_> = model.iter().copied().map(Value::Int).collect();
                        from_values(ctx, &items, "list").unwrap()
                    }
                    1 => {
                        model.push(step);
                        append(ctx, a, Value::Int(step), "append").unwrap()
                    }
                    2 => {
                        model.insert(0, -step);
                        prepend(ctx, a, Value::Int(-step), "prepend").unwrap()
                    }
                    3 | 4 => {
                        if model.len() + other.len() < 100_000 {
                            model.extend(other);
                            concat(ctx, a, b, "concat").unwrap()
                        } else {
                            a
                        }
                    }
                    5 | 6 => {
                        let start = boundaries[usize::try_from(seed >> 8).unwrap() % sizes.len()]
                            .min(model.len());
                        let stop = boundaries[usize::try_from(seed >> 16).unwrap() % sizes.len()]
                            .min(model.len());
                        let end = stop.max(start);
                        model = model[start..end].to_vec();
                        slice(
                            ctx,
                            a,
                            u32::try_from(start).unwrap(),
                            u32::try_from(end).unwrap(),
                        )
                        .unwrap()
                    }
                    7 => {
                        if !model.is_empty() {
                            model.remove(0);
                        }
                        tail(ctx, a).unwrap().unwrap_or(Value::EmptyList)
                    }
                    _ => unreachable!(),
                };
                assert_eq!(
                    usize::try_from(len(ctx, result).unwrap()).unwrap(),
                    model.len()
                );
                assert_eq!(ints(ctx, result), model, "step {step}");
                for &pos in sizes {
                    assert_eq!(
                        get(ctx, result, u32::try_from(pos).unwrap())
                            .unwrap()
                            .map(|x| x.as_int().unwrap()),
                        model.get(pos).copied()
                    );
                }
                assert_eq!(ints(ctx, a), before_a);
                assert_eq!(ints(ctx, b), before_b);
                if model.is_empty() {
                    assert!(matches!(result, Value::EmptyList));
                }
                // 小さいモデルだけで共有部分も含む全体の不変条件を検査する。
                if model.len() < 2048 {
                    assert_valid_tree(ctx, result);
                }
                versions.push((result, model));
            }
            for (list, model) in versions {
                assert_eq!(ints(ctx, list), model);
            }
        });
        assert!(heap.take_fault().is_none());
    }

    // 関門: tail を繰り返して長いリストを辿るとき、tail ごとのヒープの確保を定数に保ち、
    // 先頭のずれを持つ値への添字・追加・連結・切り出し・旧値の永続性を Vec と突き合わせる。
    // 既存の無作為テストは tail を数回しか連ねず、ずれの上限の境界と確保の量に届かない。
    // ずれを最初の葉の中に限っていた版は、既定（10 万回）と gc-stress（5,000 回）の件数で確保の
    // 上限の表明に失敗する。Miri の 200 回では旧版も上限に収まる（設計書 03-06「Internal representation of List」）。
    #[test]
    fn repeated_tails_share_nodes_and_match_vec() {
        let count: u32 = if cfg!(miri) {
            200
        } else if cfg!(feature = "gc-stress") {
            5_000
        } else {
            100_000
        };
        let mut heap = Heap::new(HeapConfig::default());
        let saved = heap.epoch(|ctx| {
            let values: Vec<_> = (0..count).map(|n| Value::Int(i64::from(n))).collect();
            {
                let held = from_values(ctx, &values, "list").unwrap();
                ctx.new_slot(held)
            }
        });
        let before = heap.stats().allocations;
        heap.epoch(|ctx| {
            let mut list = ctx.load(&saved);
            let mut remaining = count;
            while let Some(next) = tail(ctx, list).unwrap() {
                list = next;
                remaining -= 1;
            }
            assert_eq!(remaining, 0);
        });
        // 頭一つに加え、ずれが上限に達する 1024 回に一回だけ左の境界の道筋（高さ 4 以下）と
        // 葉の残りを写す。旧版は 10 万回で頭 99,999 個に加え、根が複数の葉を持つ間の cut で
        // 枝を少なくとも 3,123 個確保し、合計 103,122 個以上が上限 101,570 個を超える。
        // この表明は確保が段階的に増える退行を捕まえる予算であり、ずれが 1023 まで共有されることを
        // 単独では保証しない（隠した要素の共有は collection_keeps_hidden_elements_until_the_offset_is_dropped
        // が、隠した文字列の生存で確かめる）。
        let allocations = heap.stats().allocations - before;
        assert!(
            allocations < u64::from(count) + u64::from(count) / 64 + 8,
            "{allocations} allocations for {count} tails"
        );
        heap.epoch(|ctx| {
            let original = ctx.load(&saved);
            let mut list = original;
            // 先頭からの要素の除去は、Vec の先頭を毎回詰めず、位置をずらした部分列で表す。
            let full: Vec<i64> = (0..i64::from(count)).collect();
            let mut versions = Vec::new();
            let mut step = 0_i64;
            for offset in 1..=full.len() {
                step += 1;
                list = tail(ctx, list).unwrap().unwrap_or(Value::EmptyList);
                let model = &full[offset..];
                if step % 6007 != 0 && model.len() >= 70 {
                    continue;
                }
                assert_eq!(ints(ctx, list), model);
                for pos in [0, 1, 30, 31, 32, 33] {
                    assert_eq!(
                        get(ctx, list, pos).unwrap().map(|v| v.as_int().unwrap()),
                        model.get(usize::try_from(pos).unwrap()).copied()
                    );
                }
                if model.len() < 2048 {
                    assert_valid_tree(ctx, list);
                }
                let mut expected = model.to_vec();
                expected.push(-step);
                let result = append(ctx, list, Value::Int(-step), "append").unwrap();
                assert_eq!(ints(ctx, result), expected);
                let mut expected = model.to_vec();
                expected.insert(0, -step);
                let result = prepend(ctx, list, Value::Int(-step), "prepend").unwrap();
                assert_eq!(ints(ctx, result), expected);
                let mut expected = model.to_vec();
                expected.extend(model);
                let result = concat(ctx, list, list, "concat").unwrap();
                assert_eq!(ints(ctx, result), expected);
                let middle = model.len() / 2;
                let result = slice(ctx, list, 1, u32::try_from(middle).unwrap()).unwrap();
                assert_eq!(ints(ctx, result), model[1.min(middle)..middle].to_vec());
                let result = slice(ctx, list, 40, u32::MAX).unwrap();
                assert_eq!(ints(ctx, result), model[40.min(model.len())..].to_vec());
                versions.push((list, model.to_vec()));
            }
            assert!(matches!(list, Value::EmptyList));
            assert_eq!(
                ints(ctx, original),
                (0..i64::from(count)).collect::<Vec<_>>()
            );
            for (old, expected) in versions {
                assert_eq!(ints(ctx, old), expected);
            }
            ctx.discard(saved);
        });
        assert!(heap.take_fault().is_none());
    }

    // 関門: 末尾まで残す切り出しと tail が、ずれの上限（1024）と、根と末尾の葉の境をまたぐとき、
    // 要素の順・添字・追加・連結・入れ子の切り出しと旧値の永続性を Vec と突き合わせる。
    // 長さ 2100 の土台で 1025 を切り出した後に 1023 を重ねる行は、1 回目の cut で根の最初の子が
    // 1023 要素になり（根の子二つの直下の葉は 32 枚と 1 枚で合計 33 枚なので normalize で一段に縮まらない）、2 回目は
    // ずれ 1023 を持つので、走査がその子を丸ごと飛ばして元の位置 2048 から読む。長さ 33 のリストの
    // 連結は、32 要素に満たない葉を含む緩和した木の土台にする。既存のテストは作成した直後の満ちた木から tail を連ねるか、
    // 無作為の切り出しを数回重ねるだけで、上限の前後・根をすべて隠す形・小さい葉をまたぐずれを
    // 名指しで作らない（設計書 03-06「Internal representation of List」）。
    #[test]
    fn suffix_slices_across_offset_limit_match_vec() {
        fn check<'e>(ctx: &mut ValueCtx<'e>, list: Value<'e>, model: &[i64]) {
            let n = model.len();
            assert_eq!(usize::try_from(len(ctx, list).unwrap()).unwrap(), n);
            assert_eq!(ints(ctx, list), model);
            if n == 0 {
                assert!(matches!(list, Value::EmptyList));
                return;
            }
            assert_valid_tree(ctx, list);
            for pos in [0, 1, 31, 32, 33, 1023, 1024, n - 1, n] {
                assert_eq!(
                    get(ctx, list, u32::try_from(pos).unwrap())
                        .unwrap()
                        .map(|v| v.as_int().unwrap()),
                    model.get(pos).copied(),
                    "get {pos} of {n}"
                );
            }
            let mut expected = model.to_vec();
            expected.push(-1);
            assert_eq!(
                {
                    let held = append(ctx, list, Value::Int(-1), "append").unwrap();
                    ints(ctx, held)
                },
                expected
            );
            let mut expected = model.to_vec();
            expected.insert(0, -2);
            assert_eq!(
                {
                    let held = prepend(ctx, list, Value::Int(-2), "prepend").unwrap();
                    ints(ctx, held)
                },
                expected
            );
            let mut expected = model.to_vec();
            expected.extend(model);
            let joined = concat(ctx, list, list, "concat").unwrap();
            assert_eq!(ints(ctx, joined), expected);
            assert_valid_tree(ctx, joined);
            let half = u32::try_from(n / 2).unwrap();
            assert_eq!(
                {
                    let held = slice(ctx, list, 0, half).unwrap();
                    ints(ctx, held)
                },
                model[..n / 2]
            );
            let inner = slice(ctx, list, 1, u32::try_from(n - 1).unwrap()).unwrap();
            assert_eq!(ints(ctx, inner), model[1.min(n - 1)..n - 1]);
            let mut rest = list;
            for k in 1..=3.min(n) {
                rest = tail(ctx, rest).unwrap().unwrap_or(Value::EmptyList);
                assert_eq!(ints(ctx, rest), model[k..]);
            }
        }
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let small = cfg!(miri);
            let mut bases: Vec<(Value<'_>, Vec<i64>)> = Vec::new();
            let sizes: &[i64] = if small {
                &[1, 33, 70]
            } else {
                &[1, 32, 33, 1056, 1057, 2100]
            };
            for &n in sizes {
                let model: Vec<i64> = (0..n).collect();
                let values: Vec<_> = model.iter().copied().map(Value::Int).collect();
                bases.push((from_values(ctx, &values, "list").unwrap(), model));
            }
            // 長さ 33 のリストを連結し、32 要素に満たない葉を含む緩和した木を作る
            // （葉の並びは連結の詰め直しで決まる）。
            let mut list = Value::EmptyList;
            let mut model = Vec::new();
            for k in 0..if small { 3 } else { 40 } {
                let part: Vec<i64> = (0..33).map(|i| k * 100 + i).collect();
                let values: Vec<_> = part.iter().copied().map(Value::Int).collect();
                list = {
                    let held = from_values(ctx, &values, "list").unwrap();
                    concat(ctx, list, held, "concat")
                }
                .unwrap();
                model.extend(part);
            }
            bases.push((list, model));
            // 末尾の追加だけで作り、木へ押し込んだ葉を持つ形。
            let mut list = Value::EmptyList;
            let mut model = Vec::new();
            for i in 0..if small { 40 } else { 1100 } {
                list = append(ctx, list, Value::Int(i), "append").unwrap();
                model.push(i);
            }
            bases.push((list, model));
            let snapshots: Vec<Vec<i64>> = bases.iter().map(|(l, _)| ints(ctx, *l)).collect();
            for (base, model) in &bases {
                let n = model.len();
                let mut starts = vec![
                    0, 1, 2, 31, 32, 33, 40, 63, 64, 65, 1022, 1023, 1024, 1025, 1100,
                ];
                starts.extend([n.saturating_sub(33), n.saturating_sub(32)]);
                starts.extend([n.saturating_sub(31), n.saturating_sub(1), n]);
                for &start in starts.iter().filter(|&&s| s <= n) {
                    let first = slice(ctx, *base, u32::try_from(start).unwrap(), u32::MAX).unwrap();
                    check(ctx, first, &model[start..]);
                    // 隠した要素を持つ値をさらに切り出し、ずれを重ねて上限をまたがせる。
                    for again in [1, 1000, 1023] {
                        let rest = &model[start..];
                        let again = again.min(rest.len());
                        let second =
                            slice(ctx, first, u32::try_from(again).unwrap(), u32::MAX).unwrap();
                        check(ctx, second, &rest[again..]);
                    }
                }
            }
            for ((base, _), before) in bases.iter().zip(snapshots) {
                assert_eq!(ints(ctx, *base), before);
            }
        });
        assert!(heap.take_fault().is_none());
    }

    // 関門: 広がった先頭のずれを持つリストだけを根にして回収をまたぐとき、隠した要素が指す
    // 対象を早く回収せず、ずれを落とした後は隠した部分の対象だけを回収することを、対象の識別で確かめる。
    // ほかの列のテストは要素が即値か、ずれを持つ値を根にして回収しない。隠した要素を別の根で
    // 保持しないので、走査が隠した欄を辿らない誤りや、cut の後に古い部分木を残す誤りで失敗する
    // （設計書 03-06「Internal representation of List」、02-09「Memory management」）。
    #[test]
    fn collection_keeps_hidden_elements_until_the_offset_is_dropped() {
        use crate::runtime::heap::Slot;
        use std::collections::BTreeSet;
        // 長さ 1057 の作成では、根が要素 0〜1055（1024 と 32 の二つの子）、末尾の葉が要素 1056 になる。
        let marked = [0_i64, 1022, 1023, 1024, 1056];
        let mut heap = Heap::new(HeapConfig::default());
        let mut saved = Slot::default();
        let ids = heap.epoch(|ctx| {
            let mut ids = Vec::new();
            let mut values = Vec::new();
            for i in 0..1057_i64 {
                if marked.contains(&i) {
                    let s = ctx.alloc_str(&format!("item {i}"), "test").unwrap();
                    ids.push(ctx.object_id(s).unwrap());
                    values.push(s);
                } else {
                    values.push(Value::Int(i));
                }
            }
            let list = from_values(ctx, &values, "list").unwrap();
            // 先頭 1023 個を隠したリストだけを根に残す。
            let dropped = slice(ctx, list, 1023, u32::MAX).unwrap();
            ctx.store(&mut saved, dropped);
            ids
        });
        heap.collect(&saved);
        let live: BTreeSet<_> = heap.object_ids().into_iter().collect();
        for id in &ids {
            assert!(live.contains(id), "{id:?} was collected while hidden");
        }
        heap.epoch(|ctx| {
            let list = ctx.load(&saved);
            assert_eq!(len(ctx, list).unwrap(), 34);
            let first = get(ctx, list, 0).unwrap().unwrap();
            assert_eq!(ctx.str(first), Some("item 1023"));
            // ずれが上限に達するので、左の境界を写して隠した要素を落とす。
            let next = tail(ctx, list).unwrap().unwrap();
            ctx.store(&mut saved, next);
        });
        heap.collect(&saved);
        let live: BTreeSet<_> = heap.object_ids().into_iter().collect();
        for (i, id) in marked.iter().zip(&ids) {
            assert_eq!(live.contains(id), *i >= 1024, "item {i}");
        }
        heap.epoch(|ctx| {
            let list = ctx.load(&saved);
            assert_eq!(len(ctx, list).unwrap(), 33);
            let first = get(ctx, list, 0).unwrap().unwrap();
            assert_eq!(ctx.str(first), Some("item 1024"));
            let last = get(ctx, list, 32).unwrap().unwrap();
            assert_eq!(ctx.str(last), Some("item 1056"));
            ctx.discard(saved);
        });
        assert!(heap.take_fault().is_none());
    }

    fn assert_valid_tree<'e>(ctx: &ValueCtx<'e>, list: Value<'e>) {
        let length = len(ctx, list).unwrap();
        if length == 0 {
            return;
        }
        let (root, tail, skip) = parts(ctx, list, length).unwrap();
        // 隠す要素は上限の内にあり、根（なければ末尾の葉）の中に収まる。
        assert!(skip < OFFSET_LIMIT);
        assert!(skip < root.map_or(tail.size, |tree| tree.size));
        let mut pending: Vec<_> = root.into_iter().chain(Some(tail)).collect();
        let mut total = 0;
        while let Some(tree) = pending.pop() {
            if tree.shift == 0 {
                let items = rrb::elements(ctx, tree).unwrap();
                assert!(!items.is_empty() && items.len() <= 32);
                total += items.len();
            } else {
                let children = rrb::children(ctx, tree).unwrap();
                assert_eq!(children.iter().map(|x| x.size).sum::<u32>(), tree.size);
                pending.extend(children);
            }
        }
        assert_eq!(total, usize::try_from(length + skip).unwrap());
    }

    // 関門: 2^20 回の末尾追加と全添字の読み出し、連結・分割の非再帰と永続性を守る。
    // 大きい from_values だけでは追加時の木への押し込みを確かめられない。
    // 根を通常の Slot に保存して回収を行い、長い区間に全履歴を残す準備は避ける。
    #[test]
    #[ignore = "long: 大きさで確かめるテスト。全体の検査（scripts/check.sh --full）で走らせる"]
    fn million_appends_gets_and_repeated_splits_do_not_recurse() {
        use crate::runtime::heap::Slot;
        let count: u32 = if cfg!(miri) { 40 } else { 1 << 20 };
        let mut heap = Heap::new(HeapConfig::default());
        let mut saved = Slot::default();
        let mut collected_bytes = 0;
        for start in (0..count).step_by(8192) {
            heap.epoch(|ctx| {
                let mut list = if start == 0 {
                    Value::EmptyList
                } else {
                    ctx.load(&saved)
                };
                for n in start..(start + 8192).min(count) {
                    list = append(ctx, list, Value::Int(i64::from(n)), "append").unwrap();
                }
                ctx.store(&mut saved, list);
            });
            // 最大の木も回収の強制も全要素を毎追加で辿らない。安全点の区切りを明示する。
            if heap.stats().allocated_bytes - collected_bytes > 64 * 1024 * 1024 {
                heap.collect(&saved);
                collected_bytes = heap.stats().allocated_bytes;
            }
        }
        heap.collect(&saved);
        heap.epoch(|ctx| {
            let original = ctx.load(&saved);
            assert_eq!(len(ctx, original).unwrap(), count);
            for n in 0..count {
                assert_eq!(
                    get(ctx, original, n).unwrap().unwrap().as_int(),
                    Some(i64::from(n))
                );
            }
            let before = ints(ctx, original);
            let mut list = original;
            for offset in [1, 31, 32, 33, 1023, 1024, 1025] {
                let cut = offset.min(count);
                let left = slice(ctx, list, 0, cut).unwrap();
                let right = slice(ctx, list, cut, count).unwrap();
                list = concat(ctx, left, right, "concat").unwrap();
                assert_eq!(ints(ctx, list), before);
                assert_eq!(ints(ctx, original), before);
            }
            ctx.discard(saved);
        });
        assert!(heap.take_fault().is_none());
    }

    // 関門: 切り出しの単子鎖を連結・再切り出しで蓄積させても、公開 API が値を拒まない。
    // 32769 要素までの無作為テストと短い葉だけの連結では、この履歴の退行に届かない。
    // 修正前は二巡目の連結で get が Internal になった。高さは検査せず Vec と比べる（設計書 03-06「Internal representation of List」）。
    #[test]
    #[ignore = "long: 大きさで確かめるテスト。全体の検査（scripts/check.sh --full）で走らせる"]
    fn repeated_cuts_of_joined_lists_preserve_sequences() {
        let count: usize = if cfg!(miri) { 8 } else { 26_039 };
        let pivot: u32 = if cfg!(miri) { 64 } else { 1 << 20 };
        let mut heap = Heap::new(HeapConfig::default());
        let mut model: Vec<_> = (pivot - 33..pivot + 33).map(i64::from).collect();
        let mut roots = heap.epoch(|ctx| {
            let values: Vec<_> = (0..pivot + 74).map(|n| Value::Int(i64::from(n))).collect();
            let large = from_values(ctx, &values, "list").unwrap();
            let chunk = slice(ctx, large, pivot - 33, pivot + 33).unwrap();
            assert_eq!(ints(ctx, chunk), model);
            vec![ctx.new_slot(Value::EmptyList), ctx.new_slot(chunk)]
        });
        let mut collected_bytes = 0;
        for cycle in 0..2 {
            heap.epoch(|ctx| ctx.store(&mut roots[0], Value::EmptyList));
            for start in (0..count).step_by(512) {
                heap.epoch(|ctx| {
                    let mut list = ctx.load(&roots[0]);
                    let chunk = ctx.load(&roots[1]);
                    for _ in start..(start + 512).min(count) {
                        list = concat(ctx, list, chunk, "concat").unwrap();
                    }
                    ctx.store(&mut roots[0], list);
                });
                if heap.stats().allocated_bytes - collected_bytes > 64 * 1024 * 1024 {
                    heap.collect(&roots);
                    collected_bytes = heap.stats().allocated_bytes;
                }
            }
            heap.collect(&roots);
            heap.epoch(|ctx| {
                let list = ctx.load(&roots[0]);
                let expected = model.repeat(count);
                assert_eq!(ints(ctx, list), expected);
                assert_eq!(ints(ctx, ctx.load(&roots[1])), model);
                let length = u32::try_from(expected.len()).unwrap();
                for i in [0, 31, 32, 33, length - 1] {
                    assert_eq!(
                        get(ctx, list, i).unwrap().unwrap().as_int(),
                        Some(expected[usize::try_from(i).unwrap()])
                    );
                }
                if cycle == 0 {
                    let start = length - 66;
                    let chunk = slice(ctx, list, start, length).unwrap();
                    model = expected[usize::try_from(start).unwrap()..].to_vec();
                    assert_eq!(ints(ctx, chunk), model);
                    ctx.store(&mut roots[1], chunk);
                }
            });
        }
        heap.epoch(|ctx| ctx.discard(roots));
        assert!(heap.take_fault().is_none());
    }

    // 関門: 小さいリストの反復連結で疎な境界が蓄積しても値と順序を保ち、再帰しない。
    // 単発の境界テストでは反復連結の平衡の退行を検出できない。高さは検査しない（設計書 03-06「Internal representation of List」）。
    #[test]
    #[ignore = "long: 大きさで確かめるテスト。全体の検査（scripts/check.sh --full）で走らせる"]
    fn hundred_thousand_short_concatenations_match_vec() {
        use crate::runtime::heap::Slot;
        let count = if cfg!(miri) { 20 } else { 100_000 };
        let mut heap = Heap::new(HeapConfig::default());
        let mut saved = Slot::default();
        let mut model = Vec::new();
        let mut collected_bytes = 0;
        for start in (0..count).step_by(1024) {
            heap.epoch(|ctx| {
                let mut list = if start == 0 {
                    Value::EmptyList
                } else {
                    ctx.load(&saved)
                };
                for n in start..(start + 1024).min(count) {
                    let values = [Value::Int(n), Value::Int(-n), Value::Int(n + 7)];
                    let extra = from_values(ctx, &values, "list").unwrap();
                    list = concat(ctx, list, extra, "concat").unwrap();
                    model.extend([n, -n, n + 7]);
                }
                ctx.store(&mut saved, list);
            });
            if heap.stats().allocated_bytes - collected_bytes > 64 * 1024 * 1024 {
                heap.collect(&saved);
                collected_bytes = heap.stats().allocated_bytes;
            }
        }
        heap.collect(&saved);
        heap.epoch(|ctx| {
            let list = ctx.load(&saved);
            assert_eq!(ints(ctx, list), model);
            assert_eq!(
                usize::try_from(len(ctx, list).unwrap()).unwrap(),
                model.len()
            );
            ctx.discard(saved);
        });
        assert!(heap.take_fault().is_none());
    }
}
