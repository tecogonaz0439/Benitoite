//! 可変のセルの操作（設計書 01-07「Mutable cells (first release)」）。

use benitoite_vm::runtime::Stop;
use benitoite_vm::runtime::heap::Value;
use benitoite_vm::vm::builtin_iface::StateReply;
use benitoite_vm::vm::builtin_iface::{BuiltinDecl, builtin};

builtin! {
    /// 初期値を持つセルを作る。
    name = "Reference.new",
    state fn new(ctx, value: Value<'e>) -> StateReply<'e> {
        Ok(StateReply::Done(ctx.alloc_cell(value)))
    }
}
builtin! {
    /// セルの現在の値を返す。
    name = "Reference.get",
    state fn get(ctx, cell: Value<'e>) -> StateReply<'e> {
        ctx.cell_get(cell)
            .map(StateReply::Done)
            .ok_or_else(|| Stop::Internal("Reference.get requires a cell".into()))
    }
}
builtin! {
    /// セルに書き、版の番号を一つ増やす。
    name = "Reference.set",
    state fn set(ctx, cell: Value<'e>, value: Value<'e>) -> StateReply<'e> {
        ctx.cell_set(cell, value)?;
        Ok(StateReply::Done(Value::Unit))
    }
}
builtin! {
    /// `Reference.update` の表の項目。コード生成が専用の命令 `UPDATE` に移すので、
    /// この本体は呼ばれない（設計書 02-07「Code generation」）。
    name = "Reference.update",
    state fn update(ctx, a0: Value<'e>, a1: Value<'e>) -> StateReply<'e> {
        let _ = (ctx, a0, a1);
        Err(Stop::Internal("UPDATE instruction must execute this intrinsic".into()))
    }
}

/// 部分の項目。番号は表の中の位置で決まるので、末尾以外には加えない。
pub const DECLS: &[BuiltinDecl] = &[new::DECL, get::DECL, set::DECL, update::DECL];

#[cfg(test)]
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#[allow(clippy::unwrap_used, clippy::panic, clippy::arithmetic_side_effects)]
mod tests {
    use super::*;
    use benitoite_vm::runtime::heap::{Heap, HeapConfig};
    use benitoite_vm::vm::builtin_iface::CallCtx;
    use benitoite_vm::vm::state::BorrowedStateServices;

    // 関門: 名前の付いた本体の値・Unit・版の契約。ヒープのテストは組み込みの応答を
    // 確かめず、スクリプトのテストでは版を読めない。差し込み口は加えない。
    #[test]
    fn new_get_and_set_preserve_values_and_increment_version() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let mut resources = benitoite_vm::runtime::io::resources::ResourceTable::default();
            let mut scheduler = benitoite_vm::runtime::sched::Scheduler::default();
            let mut services = BorrowedStateServices {
                current_task: benitoite_vm::vm::TaskId {
                    index: 0,
                    generation: 0,
                },
                resources: &mut resources,
                scheduler: &mut scheduler,
            };
            let StateReply::Done(cell) = new(
                CallCtx::new(ctx, None, Some(&mut services), None)
                    .state_ctx()
                    .unwrap(),
                Value::Int(7),
            )
            .unwrap() else {
                panic!("new did not finish")
            };
            let StateReply::Done(value) = get(
                CallCtx::new(ctx, None, Some(&mut services), None)
                    .state_ctx()
                    .unwrap(),
                cell,
            )
            .unwrap() else {
                panic!("get did not finish")
            };
            assert_eq!(value.as_int(), Some(7));
            let version = ctx.cell_version(cell).unwrap();
            let replacement = ctx.alloc_str("changed", "test").unwrap();
            let StateReply::Done(value) = set(
                CallCtx::new(ctx, None, Some(&mut services), None)
                    .state_ctx()
                    .unwrap(),
                cell,
                replacement,
            )
            .unwrap() else {
                panic!("set did not finish")
            };
            assert!(matches!(value, Value::Unit));
            assert_eq!(ctx.cell_version(cell), Some(version + 1));
            let StateReply::Done(value) = get(
                CallCtx::new(ctx, None, Some(&mut services), None)
                    .state_ctx()
                    .unwrap(),
                cell,
            )
            .unwrap() else {
                panic!("get did not finish")
            };
            assert_eq!(ctx.str(value), Some("changed"));
            assert!(matches!(
                get(
                    CallCtx::new(ctx, None, Some(&mut services), None)
                        .state_ctx()
                        .unwrap(),
                    Value::Unit,
                ),
                Err(Stop::Internal(_))
            ));
            assert!(matches!(
                set(
                    CallCtx::new(ctx, None, Some(&mut services), None)
                        .state_ctx()
                        .unwrap(),
                    Value::Unit,
                    Value::Int(1),
                ),
                Err(Stop::Internal(_))
            ));
        });
    }
    // 関門: UPDATE のプログラムは raw を通らない。専用命令の外で実行されないことを確かめる。
    #[test]
    fn raw_update_rejects_execution_outside_the_update_instruction() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let mut resources = benitoite_vm::runtime::io::resources::ResourceTable::default();
            let mut scheduler = benitoite_vm::runtime::sched::Scheduler::default();
            let mut services = BorrowedStateServices {
                current_task: benitoite_vm::vm::TaskId {
                    index: 0,
                    generation: 0,
                },
                resources: &mut resources,
                scheduler: &mut scheduler,
            };
            assert!(matches!(
                benitoite_vm::vm::builtin_call::call_builtin(
                    &update::DECL,
                    ctx,
                    None,
                    Some(&mut services),
                    None,
                    &[Value::Unit, Value::Unit]
                ),
                Err(Stop::Internal(_))
            ));
        });
    }
}
