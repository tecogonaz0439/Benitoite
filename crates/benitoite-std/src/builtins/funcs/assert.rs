//! テストの確認の操作の登録（設計書 06-04「Checking expectations」）。
//! `Assert.Check` はテストの実行器が VM の中で処理するため、表の関数としては呼ばれない。
//! この本体に達した場合は処理系の不具合である。

use benitoite_vm::runtime::Stop;
use benitoite_vm::runtime::heap::Value;
use benitoite_vm::vm::builtin_iface::{BuiltinDecl, IoReply, builtin};

builtin! {
    /// `Benitoite.Assert.equal` の登録。確認は VM の中で処理する（設計書 02-11「Test execution」）。
    name = "Benitoite.Assert.equal",
    io fn equal(ctx, actual: Value<'e>, expected: Value<'e>) -> IoReply<'e> {
        let _ = (ctx, actual, expected);
        Err(Stop::Internal(String::from("Assert operation reached the handler table")))
    }
}

builtin! {
    /// `Benitoite.Assert.notEqual` の登録。確認は VM の中で処理する（設計書 02-11「Test execution」）。
    name = "Benitoite.Assert.notEqual",
    io fn not_equal(ctx, actual: Value<'e>, expected: Value<'e>) -> IoReply<'e> {
        let _ = (ctx, actual, expected);
        Err(Stop::Internal(String::from("Assert operation reached the handler table")))
    }
}

builtin! {
    /// `Benitoite.Assert.isTrue` の登録。確認は VM の中で処理する（設計書 02-11「Test execution」）。
    name = "Benitoite.Assert.isTrue",
    io fn is_true(ctx, condition: Value<'e>, message: Value<'e>) -> IoReply<'e> {
        let _ = (ctx, condition, message);
        Err(Stop::Internal(String::from("Assert operation reached the handler table")))
    }
}

builtin! {
    /// `Benitoite.Assert.fail` の登録。確認は VM の中で処理する（設計書 02-11「Test execution」）。
    name = "Benitoite.Assert.fail",
    io fn fail(ctx, message: Value<'e>) -> IoReply<'e> {
        let _ = (ctx, message);
        Err(Stop::Internal(String::from("Assert operation reached the handler table")))
    }
}

/// 部分の項目。番号は表の中の位置で決まるので、末尾以外には加えない。
pub const DECLS: &[BuiltinDecl] = &[equal::DECL, not_equal::DECL, is_true::DECL, fail::DECL];

#[cfg(test)]
mod tests {
    use benitoite_core::pipeline::{CheckOptions, check_text};

    #[test]
    fn assert_effect_and_equal_call_typecheck_without_main() {
        // 表だけの照合では確かめられない、prelude の操作の解決と @test のエフェクトの
        // 接続を公開の検査の入口で確かめる。
        let result = check_text(
            "assert.bnt",
            b"@test\nfunction equalValues() -> Unit uses Assert.Check\n  checkEqual()\nend function\n\nfunction checkEqual() -> Unit uses Assert.Check\n  Assert.equal(actual: 1, expected: 1)\nend function\n",
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert_eq!(result.error_count(), 0, "{:?}", result.diagnostics);
        assert!(result.program.is_some(), "{:?}", result.diagnostics);
    }
}
