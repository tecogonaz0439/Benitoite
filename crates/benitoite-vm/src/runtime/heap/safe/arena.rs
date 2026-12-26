//! 世代付きの添字の表（機能 `heap-safe`。設計書 02-09「Memory management」）。
//! 置くのも取り除くのも可変の借用で行い、内部の可変性を持たない。`unsafe` を書かない。
//! S1: 置いた中身は取り除くまで同じ添字にある。返した参照は借用の規則で表の変更の前に終わる。
//! S2: 添字と世代の組は、置いた中身を一つだけ指す。取り除くと世代を上げ、世代が尽きた添字は再び使わない。

#![forbid(unsafe_code)]

/// 表の中の位置。添字と、置いたときの世代の組（S2）。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(in crate::runtime::heap) struct ObjAddr {
    pub(in crate::runtime::heap) index: u32,
    pub(in crate::runtime::heap) generation: u32,
}

struct Entry<T> {
    generation: u32,
    value: Option<T>,
}

impl<T> Entry<T> {
    /// 世代が尽きた添字は、同じ組を二度作らないように退役させる（S2）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn take(&mut self, index: u32, free: &mut Vec<u32>) -> Option<T> {
        let value = self.value.take()?;
        if let Some(next) = self.generation.checked_add(1) {
            self.generation = next;
            free.push(index);
        }
        Some(value)
    }
}

pub(super) struct Arena<T> {
    // 確保をまたぐのは ObjAddr だけなので、配列の伸長で格納領域が移ってもよい（S1）。
    entries: Vec<Entry<T>>,
    free: Vec<u32>,
}

impl<T> Arena<T> {
    pub(super) fn new() -> Self {
        Self {
            entries: Vec::new(),
            free: Vec::new(),
        }
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn entry(&self, index: u32) -> Option<&Entry<T>> {
        self.entries.get(usize::try_from(index).ok()?)
    }

    #[inline]
    fn entry_mut(&mut self, index: u32) -> Option<&mut Entry<T>> {
        self.entries.get_mut(usize::try_from(index).ok()?)
    }

    /// 添字と世代が置いた中身を指せば、その中身を返す（S2）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn get(&self, addr: ObjAddr) -> Option<&T> {
        let entry = self.entry(addr.index)?;
        if entry.generation != addr.generation {
            return None;
        }
        entry.value.as_ref()
    }

    pub(super) fn get_mut(&mut self, addr: ObjAddr) -> Option<&mut T> {
        let entry = self.entry_mut(addr.index)?;
        if entry.generation != addr.generation {
            return None;
        }
        entry.value.as_mut()
    }

    /// まだ添字を払い出せるか。払い出した添字は `u32::MAX` 未満である。
    pub(super) fn can_insert(&self) -> bool {
        !self.free.is_empty() || self.bound() != u32::MAX
    }

    /// 中身を置き、その位置を返す。置けなければ中身を返す（S1）。
    pub(super) fn insert(&mut self, value: T) -> Result<ObjAddr, T> {
        if let Some(index) = self.free.pop() {
            let Some(entry) = self.entry_mut(index) else {
                return Err(value);
            };
            if entry.value.is_some() {
                return Err(value);
            }
            entry.value = Some(value);
            return Ok(ObjAddr {
                index,
                generation: entry.generation,
            });
        }
        let index = self.bound();
        if index == u32::MAX {
            return Err(value);
        }
        self.entries.push(Entry {
            generation: 0,
            value: Some(value),
        });
        Ok(ObjAddr {
            index,
            generation: 0,
        })
    }

    /// 置いた中身を取り除いて返し、世代を上げる。世代が尽きた添字は空きの並びに戻さない（S2）。
    #[inline]
    pub(super) fn remove(&mut self, addr: ObjAddr) -> Option<T> {
        let entry = self.entries.get_mut(usize::try_from(addr.index).ok()?)?;
        if entry.generation != addr.generation {
            return None;
        }
        entry.take(addr.index, &mut self.free)
    }

    /// 掃除で添字を順に調べるときだけ使う。古い参照からは呼ばない（H4・H5）。
    /// 空きは飛ばし、課金の計算が失敗したら取り除かずに返す（O9）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub(super) fn sweep_at<R, E>(
        &mut self,
        index: u32,
        prepare: impl FnOnce(&T) -> Result<R, E>,
    ) -> Result<Option<(T, R)>, E> {
        let Some(entry) = usize::try_from(index)
            .ok()
            .and_then(|i| self.entries.get_mut(i))
        else {
            return Ok(None);
        };
        let Some(value) = &entry.value else {
            return Ok(None);
        };
        let update = prepare(value)?;
        Ok(entry.take(index, &mut self.free).map(|v| (v, update)))
    }

    /// 払い出した添字の上限（これより小さい添字だけが中身を持ちうる）。
    pub(super) fn bound(&self) -> u32 {
        u32::try_from(self.entries.len()).unwrap_or(u32::MAX)
    }

    /// 置いた中身を添字の順に返す。
    pub(super) fn iter(&self) -> impl Iterator<Item = (ObjAddr, &T)> + '_ {
        (0..self.bound())
            .zip(&self.entries)
            .filter_map(|(index, entry)| {
                let value = entry.value.as_ref()?;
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

    // 旧表と同じ添字を払い出すことを境目で比べるため、旧表の計算は試験にだけ残す。
    const FIRST_BITS: u32 = 10;
    const CHUNKS: usize = 23;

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

        let mut arena = Arena::new();
        for index in 0..=3072 {
            let addr = arena.insert(index).unwrap();
            let (chunk, offset) = locate(index).unwrap();
            let start: usize = (0..chunk).map(|k| chunk_len(k).unwrap()).sum();
            assert_eq!(usize::try_from(addr.index).unwrap(), start + offset);
            assert_eq!(arena.get(addr), Some(&index));
        }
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
        assert!(arena.free.is_empty());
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
    fn address_survives_later_insertions_across_chunks() {
        let mut arena = Arena::new();
        let first = arena.insert(String::from("first")).unwrap();
        for i in 0..5000 {
            arena.insert(i.to_string()).unwrap();
        }
        assert_eq!(arena.get(first).map(String::as_str), Some("first"));
        assert_eq!(arena.bound(), 5001);
    }
}
