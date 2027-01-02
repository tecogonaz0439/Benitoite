//! 子の異常終了をスタックの測定結果と区別する（設計書 02-01「Function calls and the language implementation stack」）。

use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

#[cfg(test)]
#[path = "signal/tests.rs"]
mod tests;

const SIGABRT: i32 = 6;
const SIGSEGV: i32 = 11;
// SIGBUS の番号が分からない環境では、別のシグナルをスタック不足とみなさない。
const SIGBUS: Option<i32> = if cfg!(any(target_os = "linux", target_os = "android")) {
    Some(7)
} else if cfg!(any(
    target_vendor = "apple",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd",
    target_os = "dragonfly"
)) {
    Some(10)
} else {
    None
};

pub(super) fn expect_stack_signal(status: &ExitStatus, stderr: &[u8]) -> Result<(), String> {
    let signal = status.signal().ok_or("missing child signal")?;
    let message = String::from_utf8_lossy(stderr);
    match signal {
        // 標準ライブラリがガードページへのあふれを報告してから abort する。
        SIGABRT if message.contains("has overflowed its stack") => Ok(()),
        SIGSEGV => Ok(()),
        _ if Some(signal) == SIGBUS => Ok(()),
        _ => Err(format!("child terminated by signal {signal}: {message}")),
    }
}
