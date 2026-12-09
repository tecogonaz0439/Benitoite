#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod core_contracts {
    mod builtin_catalog_table;
    mod prelude;
    mod resolve_stdlib;
}
