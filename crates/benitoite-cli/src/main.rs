//! `benitoite` コマンドの入口。

#![forbid(unsafe_code)]

fn main() -> std::process::ExitCode {
    benitoite_cli::cli_main()
}
