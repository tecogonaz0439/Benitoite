//! VM が外部の関数を呼ぶ境界（設計書 02-09「Executing external functions」）。

use std::sync::{Arc, atomic::AtomicBool};

use crate::runtime::Stop;
use crate::runtime::heap::{NoGcCtx, Value};
use benitoite_core::bytecode::program::ExternalTable;

/// 中断は VM の停止の経路へ返し、実行時エラーと区別する。
#[derive(Debug)]
pub enum ExternalFailure {
    Interrupted,
    Stop(Stop),
}
impl From<Stop> for ExternalFailure {
    fn from(stop: Stop) -> Self {
        Self::Stop(stop)
    }
}

/// 一回の実行で使う外部関数の実装。実行スレッドの外へ渡すことは求めない。
pub trait ExternalHost: std::fmt::Debug {
    /// 渡された番号の関数を、VM の回収しない区間内で呼ぶ。
    /// 中断の共有の印は最初の呼び出しでだけ渡される。
    fn call<'e>(
        &mut self,
        interrupt: Option<Arc<AtomicBool>>,
        table: &ExternalTable,
        index: u32,
        ctx: &mut NoGcCtx<'e>,
        args: &[Value<'e>],
    ) -> Result<Value<'e>, ExternalFailure>;

    /// 前に尋ねてから今までに、Wasm のゲストの中で過ごした時間（ナノ秒）を返し、0 に戻す。プロファイラが
    /// 呼出しの後に読む（設計書 02-09「Profiler measurements」）。ゲストの時間を測らない実装は 0 を返す
    fn take_guest_nanos(&mut self) -> u64 {
        0
    }

    /// この実行の残りで、Wasm のゲストの中の時間を測る。測る実行だけが最初の呼出しの前に呼び、測らない実行は
    /// 呼ばないので時計を読まない（設計書 02-09「Profiler measurements」）。ゲストの時間を測らない実装は何もしない
    fn measure_guest_time(&mut self) {}
}
