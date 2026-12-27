//! 大きさを確かめる構築（設計書 02-09「Single-operation value size limits」）。

use crate::runtime::{ResourceError, SizeUnit, Stop};
use benitoite_core::base::limits::{MAX_LIST_LEN, MAX_STRING_BYTES};

/// 上限を確かめた長さ（文字列と `Bytes` はバイト数、リストは要素の数）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CheckedLen {
    len: u32,
}

impl CheckedLen {
    /// 文字列と `Bytes` の大きさを確かめる。`function` は報告に使う関数の名前。
    pub fn bytes(len: u64, function: &'static str) -> Result<CheckedLen, Stop> {
        Self::check(len, MAX_STRING_BYTES, SizeUnit::Bytes, function)
    }

    /// リストの長さを確かめる。
    pub fn elements(len: u64, function: &'static str) -> Result<CheckedLen, Stop> {
        Self::check(len, MAX_LIST_LEN, SizeUnit::Elements, function)
    }

    pub fn get(self) -> u32 {
        self.len
    }

    fn check(
        len: u64,
        limit: u64,
        unit: SizeUnit,
        function: &'static str,
    ) -> Result<CheckedLen, Stop> {
        let too_large = Stop::Resource(ResourceError::ValueTooLarge {
            function,
            size: len,
            unit,
            limit,
        });
        if len > limit {
            return Err(too_large);
        }
        match u32::try_from(len) {
            Ok(len) => Ok(CheckedLen { len }),
            Err(_) => Err(too_large),
        }
    }
}

/// 上限を確かめながら文字列を作る場所。`ValueCtx::alloc_str_buf` で文字列の値にする。
#[derive(Debug)]
pub struct StrBuf {
    buf: String,
    function: &'static str,
}

impl StrBuf {
    pub fn new(function: &'static str) -> StrBuf {
        StrBuf {
            buf: String::new(),
            function,
        }
    }

    /// 加えた後の大きさが上限を超えるなら、加えずに資源の不足を返す。
    pub fn push_str(&mut self, s: &str) -> Result<(), Stop> {
        let new_len = u64::try_from(self.buf.len())
            .ok()
            .and_then(|n| n.checked_add(u64::try_from(s.len()).ok()?))
            .unwrap_or(u64::MAX);
        CheckedLen::bytes(new_len, self.function)?;
        self.buf.push_str(s);
        Ok(())
    }

    pub fn push_char(&mut self, c: char) -> Result<(), Stop> {
        let mut tmp = [0u8; 4];
        self.push_str(c.encode_utf8(&mut tmp))
    }

    pub fn as_str(&self) -> &str {
        &self.buf
    }

    pub fn function(&self) -> &'static str {
        self.function
    }

    pub(super) fn into_string(self) -> String {
        self.buf
    }
}

#[cfg(all(test, feature = "heap-safe"))]
mod tests {
    use super::*;
    use crate::runtime::heap::{Heap, HeapConfig};

    // 構築器の余りを値の大きさに含めると、同じ内容でも確保量や回収の時点が変わる。
    // 通常の文字列の確保と一つずつ照合する（設計書 02-09「Memory management」）。
    #[test]
    fn built_strings_charge_only_their_contents() -> Result<(), Stop> {
        let config = HeapConfig {
            trigger_min_bytes: 256,
            ..HeapConfig::default()
        };
        let mut copied = Heap::new(config);
        let mut built = Heap::new(config);
        // 頭の32バイトを含めて最後の区分（4096バイト）に収まる場合と超える場合。
        let boundary = "a".repeat(4096 - 32);
        let larger = format!("{boundary}b");
        for text in [
            "", "a", "ab", "京", "🙂", "京ab", "京都", "京🙂", &boundary, &larger,
        ] {
            for spare in [false, true] {
                let mut buf = StrBuf::new("test");
                if spare {
                    buf.buf.reserve(text.len() + 128);
                } else {
                    buf.buf.reserve_exact(text.len());
                }
                buf.push_str(text)?;
                assert_eq!(buf.buf.len() < buf.buf.capacity(), spare);
                copied.epoch(|ctx| ctx.alloc_str(text, "test").map(|_| ()))?;
                built.epoch(|ctx| -> Result<(), Stop> {
                    let value = ctx.alloc_str_buf(buf)?;
                    assert_eq!(ctx.str(value), Some(text));
                    Ok(())
                })?;
                assert_eq!(built.stats(), copied.stats());
                assert_eq!(built.collect_requested(), copied.collect_requested());
            }
        }
        assert!(built.take_fault().is_none());
        assert!(copied.take_fault().is_none());
        Ok(())
    }

    // 長さの判定だけでは、失敗した追加の前の内容が残ることを確かめられない。
    #[test]
    #[ignore = "long: 文字列の上限と同じ長さの入力を使う"]
    fn rejected_append_preserves_the_built_string() -> Result<(), Stop> {
        let mut buf = StrBuf::new("test");
        buf.push_char('x')?;
        let limit = usize::try_from(MAX_STRING_BYTES).unwrap_or(usize::MAX);
        assert_eq!(
            buf.push_str(&"a".repeat(limit)),
            Err(Stop::Resource(ResourceError::ValueTooLarge {
                function: "test",
                size: MAX_STRING_BYTES + 1,
                unit: SizeUnit::Bytes,
                limit: MAX_STRING_BYTES,
            }))
        );
        assert_eq!(buf.as_str(), "x");
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let value = ctx.alloc_str_buf(buf)?;
            assert_eq!(ctx.str(value), Some("x"));
            Ok(())
        })
    }
}
