//! コンポーネントのパス診断の型板に埋める語（設計書 02-10「Message language」）。

pub(super) const ROOT: &str = "root directory";
pub(super) const PACKAGE: &str = "package's wasm directory";
pub(super) const MISSING: &str = "no such file";
pub(super) const IO_REASONS: &[(std::io::ErrorKind, &str)] = &[
    (std::io::ErrorKind::NotFound, MISSING),
    (std::io::ErrorKind::PermissionDenied, "permission denied"),
    (
        std::io::ErrorKind::NotADirectory,
        "a path component is not a directory",
    ),
    (std::io::ErrorKind::InvalidInput, "invalid file or path"),
];
pub(super) const IO_OTHER: &str = "cannot access the file";
pub fn io_reason(error: &std::io::Error) -> &'static str {
    IO_REASONS
        .iter()
        .find_map(|(kind, reason)| (*kind == error.kind()).then_some(*reason))
        .unwrap_or(IO_OTHER)
}
