//! Boolean の文字列補間（設計書 01-04「Type conversions」）。
//! 名前・権限・引数の数は標準ライブラリのソースの宣言と一致させる
//! （設計書 02-04「Storing standard library source」）。番号は表の中の位置で決まるので、DECLS の中の位置は変えない。

use benitoite_vm::runtime::heap::Value;
use benitoite_vm::vm::builtin_iface::{BuiltinDecl, builtin};

builtin! {
    /// `%Boolean.toString` の本体。
    name = "%Boolean.toString",
    pure fn to_string(ctx, b: bool) -> Value<'e> {
        ctx.alloc_str(if b { "true" } else { "false" }, "%Boolean.toString")
    }
}

/// 部分の項目。番号は表の中の位置で決まるので、末尾以外には加えない。
pub const DECLS: &[BuiltinDecl] = &[to_string::DECL];
