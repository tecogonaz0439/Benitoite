//! 組み込みの関数（設計書 02-08「Calling built-in functions」、02-09「Built-in operations and handler tables」、03-01）。
//! iface.rs: 型付きの形、table.rs: 組み込みの表、funcs: 組み込みの関数の本体。

pub(crate) mod checked_regex;
pub(crate) mod checked_scope;
pub mod funcs;
pub mod iface;
pub mod table;

pub use table::{builtin_decl, lookup_builtin};

/// 組み込みの関数の番号（組み込みの表の中の位置）。組み込みの関数は 65536 個に満たない。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct BuiltinId(pub u16);
