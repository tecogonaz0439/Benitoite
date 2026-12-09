//! Clock の組み込みの操作（設計書 03-07「Clock」）。

use benitoite_core::builtin_catalog::table::tags;
use benitoite_vm::runtime::Stop;
use benitoite_vm::runtime::heap::FieldsKind;
use benitoite_vm::runtime::heap::Value;
use benitoite_vm::vm::builtin_iface::IoReply;
use benitoite_vm::vm::builtin_iface::{BuiltinDecl, builtin};

builtin! {
    /// `Benitoite.IO.Clock.sleep` の本体。
    name = "Benitoite.IO.Clock.sleep",
    io fn sleep(ctx, millis: i64) -> IoReply<'e> {
        let _ = ctx;
        if millis <= 0 {
            return Ok(IoReply::Done(Value::Unit));
        }
        let millis = u64::try_from(millis)
            .map_err(|_| Stop::Internal("positive sleep duration does not fit u64".into()))?;
        Ok(IoReply::Wait(benitoite_vm::vm::builtin_iface::IoWait::Sleep { millis }))
    }
}

builtin! {
    /// `Benitoite.IO.Clock.monotonicMilliseconds` の本体。
    name = "Benitoite.IO.Clock.monotonicMilliseconds",
    io fn monotonic_milliseconds(ctx) -> IoReply<'e> {
        let mut ctx = ctx;
        Ok(IoReply::Done(Value::Int(ctx.services().monotonic_millis())))
    }
}

/// 部分の項目。番号は表の中の位置で決まるので、末尾以外には加えない。
pub const DECLS: &[BuiltinDecl] = &[sleep::DECL, monotonic_milliseconds::DECL];

#[cfg(test)]
mod tests;

builtin! {
    /// `Benitoite.IO.Clock.now` の本体。
    name = "Benitoite.IO.Clock.now",
    io fn now(ctx) -> benitoite_vm::vm::builtin_iface::IoReply<'e> {
        let mut ctx = ctx;
        let nanos = ctx.services().now_millis().checked_mul(1_000_000)
            .ok_or(Stop::Runtime(benitoite_vm::runtime::RuntimeError::IntegerOverflow))?;
        Ok(IoReply::Done(ctx.alloc_fields(FieldsKind::Ctor, tags::RECORD, &[Value::Int(nanos)])?))
    }
}

builtin! {
    /// `Benitoite.IO.Clock.localOffsetMinutes` の本体。
    name = "Benitoite.IO.Clock.localOffsetMinutes",
    io fn local_offset_minutes(ctx) -> benitoite_vm::vm::builtin_iface::IoReply<'e> {
        let mut ctx = ctx;
        Ok(IoReply::Done(Value::Int(i64::from(ctx.services().local_offset_minutes()))))
    }
}

/// 後から加えた部分の項目。既存の部分の途中に入れると後ろの番号がずれるので、
/// 別の部分にした。末尾以外には加えない。
pub const MORE_DECLS: &[BuiltinDecl] = &[now::DECL, local_offset_minutes::DECL];
