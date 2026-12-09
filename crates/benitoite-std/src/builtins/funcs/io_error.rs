//! IO の失敗のメッセージと種類（設計書 01-07「IO failures」、01-09「Kinds of IO failures」）。

use benitoite_vm::runtime::Stop;
use benitoite_vm::runtime::heap::FieldsKind;
use benitoite_vm::runtime::heap::Value;
use benitoite_vm::vm::builtin_iface::{BuiltinDecl, builtin};

builtin! {
    /// `IOError.message` の本体。
    name = "IOError.message",
    pure fn message(ctx, error: Value<'e>) -> Value<'e> {
        if !matches!(ctx.fields_header(error), Some((FieldsKind::IoError, _)))
            || ctx.fields_len(error) != Some(1)
        {
            return Err(Stop::Internal("IOError.message expected IOError".into()));
        }
        let message = ctx
            .field(error, 0)
            .ok_or_else(|| Stop::Internal("IOError has no message".into()))?;
        if ctx.str(message).is_none() {
            return Err(Stop::Internal("IOError message is not String".into()));
        }
        Ok(message)
    }
}

builtin! {
    /// `IOError.kind` の本体。
    name = "IOError.kind",
    pure fn kind(ctx, error: Value<'e>) -> Value<'e> {
        let Some((FieldsKind::IoError, tag)) = ctx.fields_header(error) else {
            return Err(Stop::Internal("IOError.kind expected IOError".into()));
        };
        Ok(Value::Tag(benitoite_vm::runtime::heap::CtorTag(tag)))
    }
}

/// 部分の項目。番号は表の中の位置で決まるので、末尾以外には加えない。
pub const DECLS: &[BuiltinDecl] = &[message::DECL, kind::DECL];

#[cfg(test)]
mod tests;
