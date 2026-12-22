//! 世代付きの添字の表（機能 `heap-safe`。設計書 02-09「Memory management」）。
//! 区間の中の共有の借用で置き、安全点の可変の借用で取り除く。`unsafe` を書かない。
//! S1: 塊は作った後に動かず、置いた中身は可変の借用でだけ取り除く。共有の借用の間に返した参照は正しい。
//! S2: 添字と世代の組は、置いた中身を一つだけ指す。取り除くと世代を上げ、世代が尽きた添字は再び使わない。

#![forbid(unsafe_code)]

use std::cell::{Cell, OnceCell, RefCell};

/// 最初の塊の大きさの 2 の指数（1,024 個）。塊 k は `1024 << k` 個を持つ。
const FIRST_BITS: u32 = 10;
/// 塊の数。`u32` の添字（`u32::MAX` を除く）を全て覆う。
const CHUNKS: usize = 23;

/// 表の中の位置。添字と、置いたときの世代の組（S2）。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(in crate::runtime::heap) struct ObjAddr {
    pub(in crate::runtime::heap) index: u32,
    pub(in crate::runtime::heap) generation: u32,
}

struct Entry<T> {
    generation: u32,
    value: OnceCell<T>,
}

pub(super) struct Arena<T> {
    chunks: [OnceCell<Box<[Entry<T>]>>; CHUNKS],
    next: Cell<u32>,
    free: RefCell<Vec<u32>>,
}

/// 添字から塊の番号と塊の中の位置を求める。
#[cfg_attr(debug_assertions, inline)]
#[cfg_attr(not(debug_assertions), inline(always))]
fn locate(index: u32) -> Option<(usize, usize)> {
    let first = 1_u64.checked_shl(FIRST_BITS)?;
    let n = u64::from(index).checked_add(first)?;
    let bit = 63_u32.checked_sub(n.leading_zeros())?;
    let chunk = bit.checked_sub(FIRST_BITS)?;
    let start = first.checked_shl(chunk)?;
    let offset = n.checked_sub(start)?;
    Some((usize::try_from(chunk).ok()?, usize::try_from(offset).ok()?))
}

fn chunk_len(chunk: usize) -> Option<usize> {
    let shift = u32::try_from(chunk).ok()?.checked_add(FIRST_BITS)?;
    usize::try_from(1_u64.checked_shl(shift)?).ok()
}

impl<T> Arena<T> {
    pub(super) fn new() -> Self {
        Self {
            chunks: std::array::from_fn(|_| OnceCell::new()),
            next: Cell::new(0),
            free: RefCell::new(Vec::new()),
        }
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn entry(&self, index: u32) -> Option<&Entry<T>> {
        let (chunk, offset) = locate(index)?;
        self.chunks.get(chunk)?.get()?.get(offset)
    }

    fn entry_mut(&mut self, index: u32) -> Option<&mut Entry<T>> {
        let (chunk, offset) = locate(index)?;
        self.chunks.get_mut(chunk)?.get_mut()?.get_mut(offset)
    }

    /// 添字と世代が置いた中身を指せば、その中身を返す（S2）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn get(&self, addr: ObjAddr) -> Option<&T> {
        let entry = self.entry(addr.index)?;
        if entry.generation != addr.generation {
            return None;
        }
        entry.value.get()
    }

    pub(super) fn get_mut(&mut self, addr: ObjAddr) -> Option<&mut T> {
        let entry = self.entry_mut(addr.index)?;
        if entry.generation != addr.generation {
            return None;
        }
        entry.value.get_mut()
    }

    /// まだ添字を払い出せるか。払い出した添字は `u32::MAX` 未満である。
    pub(super) fn can_insert(&self) -> bool {
        !self.free.borrow().is_empty() || self.next.get() != u32::MAX
    }

    /// 中身を置き、その位置を返す。置けなければ中身を返す（S1）。
    pub(super) fn insert(&self, value: T) -> Result<ObjAddr, T> {
        let reused = self.free.borrow_mut().pop();
        let index = match reused {
            Some(index) => index,
            None => {
                let index = self.next.get();
                if index == u32::MAX {
                    return Err(value);
                }
                index
            }
        };
        let Some((chunk, offset)) = locate(index) else {
            return Err(value);
        };
        let Some(cell) = self.chunks.get(chunk) else {
            return Err(value);
        };
        let Some(len) = chunk_len(chunk) else {
            return Err(value);
        };
        let entries = cell.get_or_init(|| {
            (0..len)
                .map(|_| Entry {
                    generation: 0,
                    value: OnceCell::new(),
                })
                .collect()
        });
        let Some(entry) = entries.get(offset) else {
            return Err(value);
        };
        // 空きの並びの添字は中身を持たない（S1）。食い違えば添字を戻さずに中身を返す。
        entry.value.set(value)?;
        if reused.is_none() {
            // index は u32::MAX 未満なので溢れない。
            self.next.set(index.saturating_add(1));
        }
        Ok(ObjAddr {
            index,
            generation: entry.generation,
        })
    }

    /// 置いた中身を取り除いて返し、世代を上げる。世代が尽きた添字は空きの並びに戻さない（S2）。
    pub(super) fn remove(&mut self, addr: ObjAddr) -> Option<T> {
        let entry = self.entry_mut(addr.index)?;
        if entry.generation != addr.generation {
            return None;
        }
        let value = entry.value.take()?;
        match entry.generation.checked_add(1) {
            Some(next) => {
                entry.generation = next;
                self.free.get_mut().push(addr.index);
            }
            None => {
                // 同じ組を二度作らないよう、この添字を退役させる。
            }
        }
        Some(value)
    }

    /// 払い出した添字の上限（これより小さい添字だけが中身を持ちうる）。
    pub(super) fn bound(&self) -> u32 {
        self.next.get()
    }

    /// 置いた中身を添字の順に返す。
    pub(super) fn iter(&self) -> impl Iterator<Item = (ObjAddr, &T)> + '_ {
        (0..self.next.get()).filter_map(move |index| {
            let entry = self.entry(index)?;
            let value = entry.value.get()?;
            Some((
                ObjAddr {
                    index,
                    generation: entry.generation,
                },
                value,
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]
    use super::*;

    // 作成時の関門: 塊の境目の添字の計算と、取り除いた後の古い世代の拒否を守る。
    #[test]
    fn locate_covers_chunk_boundaries_and_the_last_index() {
        assert_eq!(locate(0), Some((0, 0)));
        assert_eq!(locate(1023), Some((0, 1023)));
        assert_eq!(locate(1024), Some((1, 0)));
        assert_eq!(locate(3071), Some((1, 2047)));
        assert_eq!(locate(3072), Some((2, 0)));
        let (chunk, offset) = locate(u32::MAX - 1).unwrap();
        assert!(chunk < CHUNKS);
        assert!(offset < chunk_len(chunk).unwrap());
    }

    #[test]
    fn removed_entries_reject_old_generations_and_are_reused() {
        let mut arena = Arena::new();
        let a = arena.insert("a").unwrap();
        let b = arena.insert("b").unwrap();
        assert_eq!(arena.get(a), Some(&"a"));
        assert_eq!(arena.remove(a), Some("a"));
        assert_eq!(arena.get(a), None);
        assert_eq!(arena.remove(a), None);
        let c = arena.insert("c").unwrap();
        assert_eq!(c.index, a.index);
        assert_ne!(c.generation, a.generation);
        assert_eq!(arena.get(a), None);
        assert_eq!(arena.get(c), Some(&"c"));
        assert_eq!(
            arena.iter().map(|(_, v)| *v).collect::<Vec<_>>(),
            vec!["c", "b"]
        );
        assert_eq!(arena.get(b), Some(&"b"));
    }

    // 関門（S2）: 世代の上限で、同じ添字と世代の組を二度作らない。MAX の世代は一度だけ確保でき、
    // その対象を解放すると添字を退役させ、空きの並びに戻さない。
    #[test]
    fn generation_limit_retires_the_index_and_rejects_both_old_references() {
        let mut arena = Arena::new();
        let first = arena.insert("first").unwrap();
        assert_eq!(arena.remove(first), Some("first"));
        arena.entry_mut(first.index).unwrap().generation = u32::MAX - 1;
        let before_max = arena.insert("before max").unwrap();
        assert_eq!((before_max.index, before_max.generation), (0, u32::MAX - 1));
        assert_eq!(arena.remove(before_max), Some("before max"));
        let at_max = arena.insert("at max").unwrap();
        assert_eq!((at_max.index, at_max.generation), (0, u32::MAX));
        assert_eq!(arena.remove(at_max), Some("at max"));
        assert!(arena.free.borrow().is_empty());
        let next = arena.insert("next").unwrap();
        assert_eq!((next.index, next.generation), (1, 0));
        for old in [first, before_max, at_max] {
            assert_eq!(arena.get(old), None);
            assert_eq!(arena.remove(old), None);
        }
        assert_eq!(arena.get(next), Some(&"next"));
        assert_eq!(arena.iter().map(|(a, _)| a).collect::<Vec<_>>(), vec![next]);
    }

    #[test]
    fn references_survive_later_insertions_across_chunks() {
        let arena = Arena::new();
        let first = arena.insert(String::from("first")).unwrap();
        let held: &String = arena.get(first).unwrap();
        for i in 0..5000 {
            arena.insert(i.to_string()).unwrap();
        }
        assert_eq!(held, "first");
        assert_eq!(arena.bound(), 5001);
    }
}
