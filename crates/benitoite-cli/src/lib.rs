//! `benitoite` コマンドと CLI 用の補助機能（設計書 02-11・06-01〜06-06）。

#![forbid(unsafe_code)]

pub mod cli;

#[cfg(all(feature = "formal-exchange", not(test)))]
#[path = "cli/formal_check.rs"]
mod formal_check;

/// `benitoite` コマンドの入口。
pub fn cli_main() -> std::process::ExitCode {
    #[cfg(all(feature = "formal-exchange", not(test)))]
    return cli::main_with(formal_check::dispatch);
    #[cfg(not(all(feature = "formal-exchange", not(test))))]
    cli::main()
}
