//! 入口ごとに、通常の準備と文書例の準備に一つの段スレッドを使う（設計書 02-11「Test execution」）。

use super::{Diagnostic, FaultThread, internal_diagnostic, panic_boundary, pipeline};
use pipeline::stage::StageStack;

/// 閉包が返す `Err(panic)` は常に段 `"check"` の不具合として報告する。
/// 文書例のように別の段で報告する場合は、閉包の中で捕らえて `Ok` に包んで返す。
pub(super) fn run<T: Send>(
    prepare: impl for<'a> FnOnce(&StageStack<'a>) -> Result<T, panic_boundary::PanicReport> + Send,
) -> Result<T, Box<Diagnostic>> {
    let prepared = panic_boundary::catch(|| pipeline::with_stage_stack(prepare));
    let diagnostic = match prepared {
        Ok(Ok(Ok(prepared))) => return Ok(prepared),
        Ok(Ok(Err(panic))) => {
            internal_diagnostic("check", &panic.message, Some(&panic), FaultThread::Stage)
        }
        Err(panic) => internal_diagnostic("check", &panic.message, Some(&panic), FaultThread::Main),
        Ok(Err(error)) => {
            internal_diagnostic("check", &error.to_string(), None, FaultThread::Stage)
        }
    };
    Err(Box::new(diagnostic))
}
