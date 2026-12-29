//! 測定を続けてよいシグナルと子の診断（設計書 02-01「Function calls and the language implementation stack」）。

use super::*;

#[test]
fn abort_requires_the_stack_overflow_message() {
    let overflow = b"thread '<unknown>' has overflowed its stack\n";
    let abort = ExitStatus::from_raw(SIGABRT);
    assert!(expect_stack_signal(&abort, overflow).is_ok());
    for (signal, message) in [
        (SIGABRT, "unrelated abort"),
        (15, "has overflowed its stack"),
    ] {
        let result = expect_stack_signal(&ExitStatus::from_raw(signal), message.as_bytes());
        assert!(result.is_err_and(|error| {
            error.contains(&signal.to_string()) && error.contains(message)
        }));
    }
}

#[test]
fn guard_page_faults_do_not_require_a_message() {
    for signal in [Some(SIGSEGV), SIGBUS].into_iter().flatten() {
        assert!(expect_stack_signal(&ExitStatus::from_raw(signal), b"").is_ok());
    }
}
