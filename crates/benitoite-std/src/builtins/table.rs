//! 標準実装の表から組み込みの本体を取得する（設計書 02-08「Calling built-in functions」）。

use benitoite_core::builtin_catalog::BuiltinId;
use benitoite_vm::vm::builtin_call::builtin_at;
use benitoite_vm::vm::builtin_iface::BuiltinDecl;

/// 番号から標準の実行本体を引く。VM は注入された表を使う。
pub fn builtin_implementation(id: BuiltinId) -> Option<&'static BuiltinDecl> {
    builtin_at(super::funcs::PARTS, id)
}
