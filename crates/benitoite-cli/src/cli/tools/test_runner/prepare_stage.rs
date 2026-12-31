//! 入口ごとに、通常の準備と文書例の準備に一つの段スレッドを使う（設計書 02-11「Test execution」）。

use super::{Diagnostic, FaultThread, internal_diagnostic, panic_boundary, pipeline};
use pipeline::stage::StageStack;

// 通常の準備と文書例では panic の診断に示す段が異なるため、段の中で別々に捕らえる。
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
