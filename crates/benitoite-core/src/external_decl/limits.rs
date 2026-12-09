//! 外部の関数の上限の既定値（設計書 03-10「Execution」）。

pub(crate) const FUEL: u64 = 10_000_000_000;
#[doc(hidden)]
pub const MEMORY: u64 = 64 * 1024 * 1024;
#[doc(hidden)]
pub const TRANSFER: u64 = 256 * 1024 * 1024;

/// 外部の関数の上限の既定値（設計書 03-10「Execution」）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// 線形メモリの合計の上限（バイト）。
    pub memory: u64,
    /// 一回の呼び出しの燃料の上限。
    pub fuel: u64,
    /// 引数・戻り値それぞれの受け渡しの予算（バイト）。
    pub transfer: u64,
}
impl Limits {
    /// 線形メモリの合計の上限をバイト数で返す。
    pub fn memory(&self) -> u64 {
        self.memory
    }
    /// 一回の呼び出しの燃料の上限を返す。
    pub fn fuel(&self) -> u64 {
        self.fuel
    }
    /// 引数・戻り値それぞれの受け渡しの予算をバイト数で返す。
    pub fn transfer(&self) -> u64 {
        self.transfer
    }
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            memory: MEMORY,
            fuel: FUEL,
            transfer: TRANSFER,
        }
    }
}
