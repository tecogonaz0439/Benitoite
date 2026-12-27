//! 不変の二分木の分割と連結（設計書 03-06「Map and Set (first release)」）。
//! すべての走査は積み重ねで行い、回転で作るノードの局所の平衡と要素数を確かめる。

use super::{Stop, Value, ValueCtx, compare_keys};
use crate::runtime::heap::FieldsKind;
use std::cmp::Ordering;

const DELTA: u64 = 3;
const GAMMA: u64 = 2;

pub(super) fn invalid() -> Stop {
    Stop::Internal("invalid ordered collection or key".into())
}

#[derive(Clone, Copy)]
pub(super) enum TreeKind {
    Map,
    Set,
}

#[derive(Clone, Copy)]
pub(super) struct Node<'e> {
    pub key: Value<'e>,
    pub value: Value<'e>,
    left: Value<'e>,
    right: Value<'e>,
}

// 更新の帰りにたどる節を逆順に取り出す。32 は木の高さの上限ではない。
// slots の先頭 used 個に extra を続けた列が、まだ戻っていない道筋になる
// （設計書 03-06「Map and Set (first release)」）。
#[cfg(feature = "heap-safe")]
type UpdatePath<T> = Path<T, 32>;
#[cfg(not(feature = "heap-safe"))]
type UpdatePath<T> = Vec<T>;

#[cfg(feature = "heap-safe")]
struct Path<T: Copy, const N: usize> {
    slots: [Option<T>; N],
    used: usize,
    extra: Vec<T>,
}

#[cfg(feature = "heap-safe")]
impl<T: Copy, const N: usize> Path<T, N> {
    fn new() -> Self {
        Self {
            slots: [None; N],
            used: 0,
            extra: Vec::new(),
        }
    }

    fn push(&mut self, value: T) {
        if let Some(slot) = self.slots.get_mut(self.used) {
            *slot = Some(value);
            self.used = self.used.saturating_add(1);
        } else {
            self.extra.push(value);
        }
    }

    fn len(&self) -> usize {
        self.used.saturating_add(self.extra.len())
    }

    fn pop_above(&mut self, base: usize) -> Option<T> {
        if self.len() > base { self.pop() } else { None }
    }

    fn pop(&mut self) -> Option<T> {
        if let Some(value) = self.extra.pop() {
            return Some(value);
        }
        self.used = self.used.checked_sub(1)?;
        self.slots.get_mut(self.used)?.take()
    }
}

// 平衡木の通常の入力では届きにくい深さと、境界をまたいで再び積む場合を照合する
// （設計書 03-06「Map and Set (first release)」）。
#[cfg(all(test, feature = "heap-safe"))]
#[test]
fn update_path_matches_vec_across_spills() {
    fn check<const N: usize>() {
        for depth in [0, 1, 2, 3, 31, 32, 33, 65] {
            let mut path = Path::<_, N>::new();
            let mut model = Vec::new();
            for i in 0..depth {
                path.push(i);
                model.push(i);
            }
            assert_eq!(path.used, depth.min(N));
            assert_eq!(path.extra.len(), depth.saturating_sub(N));
            for _ in 0..depth / 2 {
                assert_eq!(path.pop(), model.pop());
            }
            for i in 100..135 {
                path.push(i);
                model.push(i);
            }
            while let Some(value) = model.pop() {
                assert_eq!(path.pop(), Some(value));
            }
            assert_eq!(path.pop(), None);
        }
    }
    check::<2>();
    check::<32>();
}

impl TreeKind {
    fn empty<'e>(self) -> Value<'e> {
        match self {
            Self::Map => Value::EmptyMap,
            Self::Set => Value::EmptySet,
        }
    }
    fn kind(self) -> FieldsKind {
        match self {
            Self::Map => FieldsKind::MapNode,
            Self::Set => FieldsKind::SetNode,
        }
    }
    pub(super) fn len<'e>(self, ctx: &ValueCtx<'e>, tree: Value<'e>) -> Result<u32, Stop> {
        if matches!(
            (self, tree),
            (Self::Map, Value::EmptyMap) | (Self::Set, Value::EmptySet)
        ) {
            return Ok(0);
        }
        let (kind, count) = ctx.fields_header(tree).ok_or_else(invalid)?;
        let fields = match self {
            Self::Map => 4,
            Self::Set => 3,
        };
        if kind != self.kind() || count == 0 || ctx.fields_len(tree) != Some(fields) {
            return Err(invalid());
        }
        Ok(count)
    }
    fn weight<'e>(self, ctx: &ValueCtx<'e>, tree: Value<'e>) -> Result<u64, Stop> {
        Ok(u64::from(self.len(ctx, tree)?).saturating_add(1))
    }
    fn node<'e>(self, ctx: &ValueCtx<'e>, tree: Value<'e>) -> Result<Node<'e>, Stop> {
        if self.len(ctx, tree)? == 0 {
            return Err(invalid());
        }
        // 0 以外の固定添字は読み出しに直接渡し、1 欄の分岐を省けるようにする。
        #[cfg(feature = "heap-safe")]
        let (value, left, right) = match self {
            Self::Map => (
                ctx.field(tree, 1).ok_or_else(invalid)?,
                ctx.field(tree, 2).ok_or_else(invalid)?,
                ctx.field(tree, 3).ok_or_else(invalid)?,
            ),
            Self::Set => (
                Value::Unit,
                ctx.field(tree, 1).ok_or_else(invalid)?,
                ctx.field(tree, 2).ok_or_else(invalid)?,
            ),
        };
        #[cfg(not(feature = "heap-safe"))]
        let field = |i| ctx.field(tree, i).ok_or_else(invalid);
        #[cfg(not(feature = "heap-safe"))]
        let (value, left, right) = match self {
            Self::Map => (field(1)?, field(2)?, field(3)?),
            Self::Set => (Value::Unit, field(1)?, field(2)?),
        };
        Ok(Node {
            #[cfg(feature = "heap-safe")]
            key: ctx.field(tree, 0).ok_or_else(invalid)?,
            #[cfg(not(feature = "heap-safe"))]
            key: field(0)?,
            value,
            left,
            right,
        })
    }
    #[cfg(not(feature = "heap-safe"))]
    fn make<'e>(
        self,
        ctx: &mut ValueCtx<'e>,
        n: Node<'e>,
        left: Value<'e>,
        right: Value<'e>,
    ) -> Result<Value<'e>, Stop> {
        let l = self.len(ctx, left)?;
        let r = self.len(ctx, right)?;
        let count = l
            .checked_add(r)
            .and_then(|n| n.checked_add(1))
            .ok_or_else(invalid)?;
        let lw = u64::from(l).saturating_add(1);
        let rw = u64::from(r).saturating_add(1);
        debug_assert!(DELTA.saturating_mul(lw) >= rw && DELTA.saturating_mul(rw) >= lw);
        let result = match self {
            Self::Map => ctx.alloc_fields(self.kind(), count, &[n.key, n.value, left, right])?,
            Self::Set => ctx.alloc_fields(self.kind(), count, &[n.key, left, right])?,
        };
        debug_assert_eq!(ctx.fields_header(result), Some((self.kind(), count)));
        debug_assert_eq!(
            u64::from(count),
            u64::from(l).saturating_add(u64::from(r)).saturating_add(1)
        );
        Ok(result)
    }
    #[cfg(feature = "heap-safe")]
    fn make<'e>(
        self,
        ctx: &mut ValueCtx<'e>,
        n: Node<'e>,
        left: Value<'e>,
        right: Value<'e>,
    ) -> Result<Value<'e>, Stop> {
        let l = self.len(ctx, left)?;
        let r = self.len(ctx, right)?;
        self.make_sized(ctx, n, (left, l), (right, r))
    }
    // 長さを調べた子とその長さを対にして渡す。回転で子が変わる場合は make で調べ直す。
    #[cfg(feature = "heap-safe")]
    fn make_sized<'e>(
        self,
        ctx: &mut ValueCtx<'e>,
        n: Node<'e>,
        (left, l): (Value<'e>, u32),
        (right, r): (Value<'e>, u32),
    ) -> Result<Value<'e>, Stop> {
        debug_assert_eq!(self.len(ctx, left), Ok(l));
        debug_assert_eq!(self.len(ctx, right), Ok(r));
        let count = l
            .checked_add(r)
            .and_then(|n| n.checked_add(1))
            .ok_or_else(invalid)?;
        let lw = u64::from(l).saturating_add(1);
        let rw = u64::from(r).saturating_add(1);
        debug_assert!(DELTA.saturating_mul(lw) >= rw && DELTA.saturating_mul(rw) >= lw);
        let result = match self {
            Self::Map => ctx.alloc_fields(self.kind(), count, &[n.key, n.value, left, right])?,
            Self::Set => ctx.alloc_fields(self.kind(), count, &[n.key, left, right])?,
        };
        debug_assert_eq!(ctx.fields_header(result), Some((self.kind(), count)));
        debug_assert_eq!(
            u64::from(count),
            u64::from(l).saturating_add(u64::from(r)).saturating_add(1)
        );
        Ok(result)
    }
    // 重み size + 1 の原型の条件で回転する。一重の判定は厳密な < とする
    // （設計書 02-08「Value representation」。Hirai・Yamamoto 2011（JFP 21(3)）の 3.4 節の原型の条件）。
    fn balance<'e>(
        self,
        ctx: &mut ValueCtx<'e>,
        n: Node<'e>,
        left: Value<'e>,
        right: Value<'e>,
    ) -> Result<Value<'e>, Stop> {
        #[cfg(feature = "heap-safe")]
        let (l, r) = (self.len(ctx, left)?, self.len(ctx, right)?);
        #[cfg(feature = "heap-safe")]
        let (lw, rw) = (
            u64::from(l).saturating_add(1),
            u64::from(r).saturating_add(1),
        );
        #[cfg(not(feature = "heap-safe"))]
        let lw = self.weight(ctx, left)?;
        #[cfg(not(feature = "heap-safe"))]
        let rw = self.weight(ctx, right)?;
        if rw > DELTA.saturating_mul(lw) {
            let r = self.node(ctx, right)?;
            if self.weight(ctx, r.left)? < GAMMA.saturating_mul(self.weight(ctx, r.right)?) {
                let l = self.make(ctx, n, left, r.left)?;
                self.make(ctx, r, l, r.right)
            } else {
                let middle = self.node(ctx, r.left)?;
                let l = self.make(ctx, n, left, middle.left)?;
                let r = self.make(ctx, r, middle.right, r.right)?;
                self.make(ctx, middle, l, r)
            }
        } else if lw > DELTA.saturating_mul(rw) {
            let l = self.node(ctx, left)?;
            if self.weight(ctx, l.right)? < GAMMA.saturating_mul(self.weight(ctx, l.left)?) {
                let r = self.make(ctx, n, l.right, right)?;
                self.make(ctx, l, l.left, r)
            } else {
                let middle = self.node(ctx, l.right)?;
                let l = self.make(ctx, l, l.left, middle.left)?;
                let r = self.make(ctx, n, middle.right, right)?;
                self.make(ctx, middle, l, r)
            }
        } else {
            #[cfg(feature = "heap-safe")]
            {
                self.make_sized(ctx, n, (left, l), (right, r))
            }
            #[cfg(not(feature = "heap-safe"))]
            {
                self.make(ctx, n, left, right)
            }
        }
    }
    // 重い側の内側を下り、帰りに Γ の判定で回転する。Hirai・Yamamoto 2011 の付属の
    // Coq のスクリプト Balance.v の join と同じ形で、join_balanced（Δ = 3、Γ = 2）が
    // その平衡を示す。一方が空のとき Coq は insert を呼ぶ点が違う
    // （設計書 02-08「Value representation」）。
    #[cfg(feature = "heap-safe")]
    fn join<'e>(
        self,
        ctx: &mut ValueCtx<'e>,
        pivot: Node<'e>,
        left: Value<'e>,
        right: Value<'e>,
    ) -> Result<Value<'e>, Stop> {
        self.join_with_path(ctx, pivot, left, right, &mut UpdatePath::new())
    }
    #[cfg(feature = "heap-safe")]
    fn join_with_path<'e, const N: usize>(
        self,
        ctx: &mut ValueCtx<'e>,
        pivot: Node<'e>,
        mut left: Value<'e>,
        mut right: Value<'e>,
        path: &mut Path<(Node<'e>, bool), N>,
    ) -> Result<Value<'e>, Stop> {
        let base = path.len();
        loop {
            let lw = self.weight(ctx, left)?;
            let rw = self.weight(ctx, right)?;
            if lw > DELTA.saturating_mul(rw) {
                let n = self.node(ctx, left)?;
                path.push((n, true));
                left = n.right;
            } else if rw > DELTA.saturating_mul(lw) {
                let n = self.node(ctx, right)?;
                path.push((n, false));
                right = n.left;
            } else {
                break;
            }
        }
        let mut result = self.make(ctx, pivot, left, right)?;
        while let Some((n, from_left)) = path.pop_above(base) {
            result = if from_left {
                self.balance(ctx, n, n.left, result)?
            } else {
                self.balance(ctx, n, result, n.right)?
            };
        }
        Ok(result)
    }
    #[cfg(feature = "heap-safe")]
    fn join2<'e>(
        self,
        ctx: &mut ValueCtx<'e>,
        left: Value<'e>,
        right: Value<'e>,
    ) -> Result<Value<'e>, Stop> {
        self.join2_with_path(ctx, left, right, &mut UpdatePath::new())
    }
    #[cfg(feature = "heap-safe")]
    fn join2_with_path<'e, const N: usize>(
        self,
        ctx: &mut ValueCtx<'e>,
        left: Value<'e>,
        mut right: Value<'e>,
        path: &mut Path<(Node<'e>, bool), N>,
    ) -> Result<Value<'e>, Stop> {
        if self.len(ctx, left)? == 0 {
            return Ok(right);
        }
        if self.len(ctx, right)? == 0 {
            return Ok(left);
        }
        let base = path.len();
        let pivot = loop {
            let n = self.node(ctx, right)?;
            if self.len(ctx, n.left)? == 0 {
                right = n.right;
                break n;
            }
            path.push((n, false));
            right = n.left;
        };
        while let Some((n, _)) = path.pop_above(base) {
            right = self.balance(ctx, n, right, n.right)?;
        }
        self.join_with_path(ctx, pivot, left, right, path)
    }
    #[cfg(not(feature = "heap-safe"))]
    fn join<'e>(
        self,
        ctx: &mut ValueCtx<'e>,
        pivot: Node<'e>,
        mut left: Value<'e>,
        mut right: Value<'e>,
    ) -> Result<Value<'e>, Stop> {
        let mut path = UpdatePath::new();
        loop {
            let lw = self.weight(ctx, left)?;
            let rw = self.weight(ctx, right)?;
            if lw > DELTA.saturating_mul(rw) {
                let n = self.node(ctx, left)?;
                path.push((n, true));
                left = n.right;
            } else if rw > DELTA.saturating_mul(lw) {
                let n = self.node(ctx, right)?;
                path.push((n, false));
                right = n.left;
            } else {
                break;
            }
        }
        let mut result = self.make(ctx, pivot, left, right)?;
        while let Some((n, from_left)) = path.pop() {
            result = if from_left {
                self.balance(ctx, n, n.left, result)?
            } else {
                self.balance(ctx, n, result, n.right)?
            };
        }
        Ok(result)
    }
    #[cfg(not(feature = "heap-safe"))]
    fn join2<'e>(
        self,
        ctx: &mut ValueCtx<'e>,
        left: Value<'e>,
        mut right: Value<'e>,
    ) -> Result<Value<'e>, Stop> {
        if self.len(ctx, left)? == 0 {
            return Ok(right);
        }
        if self.len(ctx, right)? == 0 {
            return Ok(left);
        }
        let mut path = UpdatePath::new();
        let pivot = loop {
            let n = self.node(ctx, right)?;
            if self.len(ctx, n.left)? == 0 {
                right = n.right;
                break n;
            }
            path.push(n);
            right = n.left;
        };
        while let Some(n) = path.pop() {
            right = self.balance(ctx, n, right, n.right)?;
        }
        self.join(ctx, pivot, left, right)
    }
    pub(super) fn find<'e>(
        self,
        ctx: &ValueCtx<'e>,
        mut tree: Value<'e>,
        key: Value<'e>,
    ) -> Result<Option<Node<'e>>, Stop> {
        while self.len(ctx, tree)? != 0 {
            let n = self.node(ctx, tree)?;
            tree = match compare_keys(ctx, key, n.key)? {
                Ordering::Less => n.left,
                Ordering::Greater => n.right,
                Ordering::Equal => return Ok(Some(n)),
            };
        }
        Ok(None)
    }
    pub(super) fn insert<'e>(
        self,
        ctx: &mut ValueCtx<'e>,
        tree: Value<'e>,
        key: Value<'e>,
        value: Value<'e>,
    ) -> Result<Value<'e>, Stop> {
        let mut at = tree;
        let mut path = UpdatePath::new();
        let mut result = loop {
            if self.len(ctx, at)? == 0 {
                compare_keys(ctx, key, key)?;
                break self.make(
                    ctx,
                    Node {
                        key,
                        value,
                        left: self.empty(),
                        right: self.empty(),
                    },
                    self.empty(),
                    self.empty(),
                )?;
            }
            let mut n = self.node(ctx, at)?;
            match compare_keys(ctx, key, n.key)? {
                Ordering::Equal => {
                    if matches!(self, Self::Set) {
                        return Ok(tree);
                    }
                    n.value = value;
                    break self.make(ctx, n, n.left, n.right)?;
                }
                Ordering::Less => {
                    path.push((n, false));
                    at = n.left;
                }
                Ordering::Greater => {
                    path.push((n, true));
                    at = n.right;
                }
            }
        };
        while let Some((n, right)) = path.pop() {
            result = if right {
                self.balance(ctx, n, n.left, result)?
            } else {
                self.balance(ctx, n, result, n.right)?
            };
        }
        Ok(result)
    }
    pub(super) fn remove<'e>(
        self,
        ctx: &mut ValueCtx<'e>,
        tree: Value<'e>,
        key: Value<'e>,
    ) -> Result<Value<'e>, Stop> {
        let mut at = tree;
        let mut path = UpdatePath::new();
        let mut result = loop {
            if self.len(ctx, at)? == 0 {
                return Ok(tree);
            }
            let n = self.node(ctx, at)?;
            match compare_keys(ctx, key, n.key)? {
                Ordering::Equal => {
                    // 削除する節までの道と、右の子から最小の節までの道は元の木の
                    // 一つの根から葉への道に収まる。深さの和は木の高さを超えない。
                    // 最小の節を取り出す道を戻り切ってから join_with_path に渡すので、
                    // 二つの結合の道も同時には重ならない。
                    #[cfg(feature = "heap-safe")]
                    break self.join2_with_path(ctx, n.left, n.right, &mut path)?;
                    #[cfg(not(feature = "heap-safe"))]
                    break self.join2(ctx, n.left, n.right)?;
                }
                Ordering::Less => {
                    path.push((n, false));
                    at = n.left;
                }
                Ordering::Greater => {
                    path.push((n, true));
                    at = n.right;
                }
            }
        };
        while let Some((n, right)) = path.pop() {
            result = if right {
                self.balance(ctx, n, n.left, result)?
            } else {
                self.balance(ctx, n, result, n.right)?
            };
        }
        Ok(result)
    }
    fn split<'e>(
        self,
        ctx: &mut ValueCtx<'e>,
        tree: Value<'e>,
        key: Value<'e>,
    ) -> Result<(Value<'e>, Option<Node<'e>>, Value<'e>), Stop> {
        let mut at = tree;
        let mut path = Vec::new();
        let (mut left, found, mut right) = loop {
            if self.len(ctx, at)? == 0 {
                break (self.empty(), None, self.empty());
            }
            let n = self.node(ctx, at)?;
            match compare_keys(ctx, key, n.key)? {
                Ordering::Equal => break (n.left, Some(n), n.right),
                Ordering::Less => {
                    path.push((n, false));
                    at = n.left;
                }
                Ordering::Greater => {
                    path.push((n, true));
                    at = n.right;
                }
            }
        };
        while let Some((n, went_right)) = path.pop() {
            if went_right {
                left = self.join(ctx, n, n.left, left)?;
            } else {
                right = self.join(ctx, n, right, n.right)?;
            }
        }
        Ok((left, found, right))
    }
    // 中央の組を親にして後順で組む。各組を一度だけ読み、並べ替えない（設計書 02-07「Constant table」）。
    pub(super) fn build_sorted<'e>(
        self,
        ctx: &mut ValueCtx<'e>,
        pairs: &[(Value<'e>, Value<'e>)],
    ) -> Result<Value<'e>, Stop> {
        debug_assert!(pairs.windows(2).all(|w| matches!(w, [a, b]
            if matches!(compare_keys(ctx, a.0, b.0), Ok(Ordering::Less)))));
        u32::try_from(pairs.len()).map_err(|_| invalid())?;
        let mut work = vec![(0usize, pairs.len(), false)];
        let mut results = Vec::new();
        while let Some((start, count, ready)) = work.pop() {
            if count == 0 {
                results.push(self.empty());
                continue;
            }
            let half = count / 2;
            let mid = start.checked_add(half).ok_or_else(invalid)?;
            if !ready {
                work.push((start, count, true));
                work.push((
                    mid.checked_add(1).ok_or_else(invalid)?,
                    count.saturating_sub(half).saturating_sub(1),
                    false,
                ));
                work.push((start, half, false));
            } else {
                let right = results.pop().ok_or_else(invalid)?;
                let left = results.pop().ok_or_else(invalid)?;
                let &(key, value) = pairs.get(mid).ok_or_else(invalid)?;
                results.push(self.make(
                    ctx,
                    Node {
                        key,
                        value,
                        left,
                        right,
                    },
                    left,
                    right,
                )?);
            }
        }
        results.pop().ok_or_else(invalid)
    }
}

// 削除と結合の道を深さ 65 まで調べる。全節を作ると数億件になるため、
// 下らない兄弟は件数を持つ頭だけで代用する。下る側は実際の節を作り、
// 帰りに作り直す各節の鍵と件数を Vec に保存した列と照らす。
#[cfg(all(test, feature = "heap-safe"))]
#[test]
fn deletion_and_join_preserve_the_outer_path() -> Result<(), Stop> {
    use crate::runtime::heap::{Heap, HeapConfig};
    fn check<'e, const N: usize>(
        ctx: &mut ValueCtx<'e>,
        left: Value<'e>,
        right: Value<'e>,
        depth: usize,
    ) -> Result<(), Stop> {
        let set = TreeKind::Set;
        let pivot = set.node(ctx, left)?;
        let mut path = Path::<_, N>::new();
        // 呼び手の節だけで境をまたぐ場合と、最小の取り出しで初めて超える場合。
        for i in 0..depth {
            path.push((
                Node {
                    key: Value::Int(i64::try_from(i).map_err(|_| invalid())?),
                    ..pivot
                },
                true,
            ));
        }
        let joined = set.join2_with_path(ctx, left, right, &mut path)?;
        let direct = set.join_with_path(ctx, pivot, set.empty(), right, &mut path)?;
        for tree in [joined, direct] {
            assert_eq!(set.len(ctx, tree)?, set.len(ctx, right)?.saturating_add(1));
            assert!(set.find(ctx, tree, pivot.key)?.is_some());
            assert!(set.find(ctx, tree, Value::Int(1))?.is_some());
        }
        assert_eq!(path.len(), depth);
        for i in (0..depth).rev() {
            let (node, side) = path.pop().ok_or_else(invalid)?;
            assert!(side);
            assert_eq!(node.key.as_int(), i64::try_from(i).ok());
        }
        assert!(path.pop().is_none());
        Ok(())
    }
    let mut heap = Heap::new(HeapConfig::default());
    heap.epoch(|ctx| {
        let set = TreeKind::Set;
        let empty = set.empty();
        let leaf = |i| (Value::Int(i), Value::Unit);
        let left = set.build_sorted(ctx, &[leaf(-1)])?;
        let mut right = set.build_sorted(ctx, &[leaf(1)])?;
        let mut tree = set.build_sorted(ctx, &[leaf(-1), leaf(0), leaf(1), leaf(2), leaf(3)])?;
        let mut model = Vec::new();
        for depth in 0..=65 {
            check::<2>(ctx, left, right, depth)?;
            check::<32>(ctx, left, right, depth)?;
            check::<0>(ctx, left, right, depth)?;
            let mut at = set.remove(ctx, tree, Value::Int(1))?;
            assert!(set.find(ctx, at, Value::Int(1))?.is_none());
            assert!(set.find(ctx, tree, Value::Int(1))?.is_some());
            for &(key, count) in model.iter().rev() {
                let n = set.node(ctx, at)?;
                assert_eq!(n.key.as_int(), Some(key));
                assert_eq!(set.len(ctx, at)?, count);
                at = n.left;
            }
            assert_eq!(set.len(ctx, at)?, 4);
            if depth < 65 {
                let key = i64::try_from(depth)
                    .map_err(|_| invalid())?
                    .saturating_mul(2)
                    .saturating_add(10);
                for t in [&mut tree, &mut right] {
                    let weight = set.weight(ctx, *t)?;
                    let size =
                        u32::try_from(weight.saturating_add(1).div_ceil(3).saturating_sub(1))
                            .map_err(|_| invalid())?;
                    let sibling = if size == 0 {
                        empty
                    } else {
                        ctx.alloc_fields(
                            FieldsKind::SetNode,
                            size,
                            &[Value::Int(key.saturating_add(1)), empty, empty],
                        )?
                    };
                    let pivot = Node {
                        key: Value::Int(key),
                        value: Value::Unit,
                        left: *t,
                        right: sibling,
                    };
                    *t = set.make(ctx, pivot, *t, sibling)?;
                }
                model.push((key, set.len(ctx, tree)?.saturating_sub(1)));
            }
        }
        Ok(())
    })
}

// 無回転の境界と左右の一重・二重回転では、作り直す節の子がそれぞれ異なる
// （設計書 02-08「Value representation」）。
#[cfg(all(test, feature = "heap-safe"))]
#[test]
fn balance_counts_children_after_rotations_and_rejects_overflow() -> Result<(), Stop> {
    use crate::runtime::heap::{Heap, HeapConfig};
    let mut heap = Heap::new(HeapConfig::default());
    heap.epoch(|ctx| {
        for kind in [TreeKind::Map, TreeKind::Set] {
            let empty = kind.empty();
            let node = |key| Node {
                key: Value::Int(key),
                value: Value::Unit,
                left: empty,
                right: empty,
            };
            for sign in [1, -1] {
                let sides = |a, b| if sign == 1 { (a, b) } else { (b, a) };
                let range = |lo, hi| {
                    let mut pairs: Vec<_> = (lo..hi)
                        .map(|i| (Value::Int(sign * i), Value::Unit))
                        .collect();
                    if sign < 0 {
                        pairs.reverse();
                    }
                    pairs
                };
                // Δ の等号では回さない。内側の重みが外側のちょうど Γ 倍なら二重に回す。
                // 2 要素の内側の木では、昇順で後の鍵（2 または −1）が根になる。
                let middle = if sign == 1 { 2 } else { 1 };
                for (inner, outer, expected) in [(1, 0, 0), (1, 1, 2), (2, 0, middle), (3, 1, 2)] {
                    let a = kind.build_sorted(ctx, &range(1, inner + 1))?;
                    let b = kind.build_sorted(ctx, &range(inner + 2, inner + outer + 2))?;
                    let (left, right) = sides(a, b);
                    let heavy = kind.make(ctx, node(sign * (inner + 1)), left, right)?;
                    let (left, right) = sides(empty, heavy);
                    let result = kind.balance(ctx, node(0), left, right)?;
                    assert_eq!(kind.node(ctx, result)?.key.as_int(), Some(sign * expected));
                    assert_eq!(i64::from(kind.len(ctx, result)?), inner + outer + 2);
                    for (key, _) in range(0, inner + outer + 2) {
                        assert!(kind.find(ctx, result, key)?.is_some());
                    }
                }
            }
            for (left, right) in [(empty, Value::Unit), (Value::Unit, empty)] {
                assert_eq!(
                    kind.balance(ctx, node(0), left, right).err(),
                    Some(invalid())
                );
            }
        }
        let set = TreeKind::Set;
        let empty = set.empty();
        let fields = [Value::Int(0), empty, empty];
        let large = ctx.alloc_fields(set.kind(), 1 << 31, &fields)?;
        let smaller = ctx.alloc_fields(set.kind(), (1 << 31) - 1, &fields)?;
        let n = set.node(ctx, large)?;
        for right in [smaller, large] {
            assert_eq!(set.balance(ctx, n, large, right).err(), Some(invalid()));
        }
        Ok(())
    })
}

// 中順の位置だけを保存し、木全体の写しを持たない。
/// 木を複製せず、回収しない区間の中で鍵の順に走査する。
pub struct Cursor<'e> {
    kind: TreeKind,
    at: Value<'e>,
    path: Vec<Node<'e>>,
}
impl<'e> Cursor<'e> {
    pub(super) fn new(at: Value<'e>, kind: TreeKind) -> Self {
        Self {
            kind,
            at,
            path: Vec::new(),
        }
    }
    pub(in crate::runtime) fn map(at: Value<'e>) -> Self {
        Self::new(at, TreeKind::Map)
    }
    pub(in crate::runtime) fn set(at: Value<'e>) -> Self {
        Self::new(at, TreeKind::Set)
    }
    /// 次の鍵と値を返す。集合では値を使わず、鍵だけを読む。
    pub fn next(&mut self, ctx: &ValueCtx<'e>) -> Result<Option<(Value<'e>, Value<'e>)>, Stop> {
        while self.kind.len(ctx, self.at)? != 0 {
            let n = self.kind.node(ctx, self.at)?;
            self.path.push(n);
            self.at = n.left;
        }
        if let Some(n) = self.path.pop() {
            self.at = n.right;
            Ok(Some((n.key, n.value)))
        } else {
            Ok(None)
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Operation {
    Union,
    Intersection,
    Difference,
}

// 分割と join で道筋だけを写す（設計書 03-06「Map and Set (first release)」の計算量）。
// Blelloch・Ferizovic・Sun 2016（arXiv v4）の図 1 と違い、各段で小さい木を軸にし、
// Γ の判定で回転する join を使うため、論文の計算量の定理をそのまま当てはめない。
pub(super) fn combine<'e>(
    ctx: &mut ValueCtx<'e>,
    a: Value<'e>,
    b: Value<'e>,
    op: Operation,
) -> Result<Value<'e>, Stop> {
    enum Work<'e> {
        Visit(Value<'e>, Value<'e>),
        Finish(Node<'e>, bool),
    }
    let kind = TreeKind::Set;
    let mut work = vec![Work::Visit(a, b)];
    let mut results = Vec::new();
    while let Some(job) = work.pop() {
        match job {
            Work::Visit(a, b) => {
                let an = kind.len(ctx, a)?;
                let bn = kind.len(ctx, b)?;
                if an == 0 || bn == 0 || ctx.same_object(a, b) {
                    results.push(match op {
                        Operation::Union => {
                            if an == 0 {
                                b
                            } else {
                                a
                            }
                        }
                        Operation::Intersection => {
                            if an == 0 || bn == 0 {
                                Value::EmptySet
                            } else {
                                a
                            }
                        }
                        Operation::Difference => {
                            if bn == 0 {
                                a
                            } else {
                                Value::EmptySet
                            }
                        }
                    });
                    continue;
                }
                let (pivot, al, ar, bl, br, keep) = if an <= bn {
                    let n = kind.node(ctx, a)?;
                    let (bl, found, br) = kind.split(ctx, b, n.key)?;
                    let keep = match op {
                        Operation::Union => true,
                        Operation::Intersection => found.is_some(),
                        Operation::Difference => found.is_none(),
                    };
                    (n, n.left, n.right, bl, br, keep)
                } else {
                    let n = kind.node(ctx, b)?;
                    let (al, found, ar) = kind.split(ctx, a, n.key)?;
                    let keep = match op {
                        Operation::Union => true,
                        Operation::Intersection => found.is_some(),
                        Operation::Difference => false,
                    };
                    (found.unwrap_or(n), al, ar, n.left, n.right, keep)
                };
                work.push(Work::Finish(pivot, keep));
                work.push(Work::Visit(ar, br));
                work.push(Work::Visit(al, bl));
            }
            Work::Finish(pivot, keep) => {
                let right = results.pop().ok_or_else(invalid)?;
                let left = results.pop().ok_or_else(invalid)?;
                results.push(if keep {
                    kind.join(ctx, pivot, left, right)?
                } else {
                    kind.join2(ctx, left, right)?
                });
            }
        }
    }
    results.pop().ok_or_else(invalid)
}
