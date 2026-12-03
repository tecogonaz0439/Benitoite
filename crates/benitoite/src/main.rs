//! `benitoite` コマンドの入口。

fn main() -> std::process::ExitCode {
    #[cfg(feature = "formal-exchange")]
    return benitoite::cli_main();
    #[cfg(not(feature = "formal-exchange"))]
    benitoite::cli::main()
}
