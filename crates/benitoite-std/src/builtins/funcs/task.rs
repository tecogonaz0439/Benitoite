//! タスクの起動と待ち（設計書 01-11「Functions that start tasks」「Task groups」）。
//! 名前・権限・引数の数は標準ライブラリのソースの宣言と一致させる
//! （設計書 02-04「Storing standard library source」）。番号は表の中の位置で決まるので、DECLS の中の位置は変えない。

use benitoite_vm::runtime::heap::Value;
use benitoite_vm::runtime::list;
use benitoite_vm::vm::builtin_iface::{BuiltinDecl, builtin};
use benitoite_vm::vm::builtin_iface::{
    Spawn, SpawnMode, StateReply, StateWait, TaskEndTarget, TaskPoll,
};

builtin! {
    /// 起動する関数の並びを VM に渡し、すべての結果を起動した順に待つ（設計書 01-11）。
    name = "Task.all",
    state fn all(ctx, a0: Value<'e>) -> StateReply<'e> {
        Ok(StateReply::SpawnTasks(Spawn { mode: SpawnMode::All, funcs: list::to_vec(&ctx, a0)? }))
    }
}

builtin! {
    /// 起動する関数と待ち方を VM に渡す（設計書 01-11）。
    name = "Task.allOk",
    state fn all_ok(ctx, a0: Value<'e>) -> StateReply<'e> {
        Ok(StateReply::SpawnTasks(Spawn { mode: SpawnMode::AllOk, funcs: list::to_vec(&ctx, a0)? }))
    }
}

builtin! {
    /// 起動する関数と待ち方を VM に渡す（設計書 01-11）。
    name = "Task.race",
    state fn race(ctx, a0: Value<'e>) -> StateReply<'e> {
        Ok(StateReply::SpawnTasks(Spawn { mode: SpawnMode::Race, funcs: list::to_vec(&ctx, a0)? }))
    }
}

builtin! {
    /// 0 以下の期限を 0 に直し、子と期限を VM に渡す（設計書 01-11）。
    name = "Task.withTimeout",
    state fn with_timeout(ctx, a0: i64, a1: Value<'e>) -> StateReply<'e> {
        let _ = ctx;
        Ok(StateReply::SpawnTasks(Spawn {
            mode: SpawnMode::WithTimeout { millis: u64::try_from(a0).unwrap_or(0) },
            funcs: vec![a1],
        }))
    }
}

builtin! {
    /// タスクの結果を読むか、終わりを待つ応答を返す（設計書 01-11）。
    name = "Task.await",
    state fn await_task(ctx, a0: Value<'e>) -> StateReply<'e> {
        let mut ctx = ctx;
        Ok(match ctx.task_poll(a0)? {
            TaskPoll::Done(value) => StateReply::Done(value),
            TaskPoll::Pending(id) => StateReply::Wait(StateWait::TaskEnd(TaskEndTarget::Await(id))),
        })
    }
}

/// 部分の項目。番号は表の中の位置で決まるので、末尾以外には加えない。
pub const DECLS: &[BuiltinDecl] = &[
    all::DECL,
    all_ok::DECL,
    race::DECL,
    with_timeout::DECL,
    await_task::DECL,
];

#[cfg(test)]
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use benitoite_vm::runtime::heap::{Heap, HeapConfig};
    use benitoite_vm::vm::builtin_iface::CallCtx;

    // 関門: 期限の正規化は組み込みの本体が守る独立の境界条件。
    #[test]
    fn timeout_normalizes_non_positive_milliseconds() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let mut resources = benitoite_vm::runtime::io::resources::ResourceTable::default();
            let mut scheduler = benitoite_vm::runtime::sched::Scheduler::default();
            let mut services = benitoite_vm::vm::state::BorrowedStateServices {
                current_task: benitoite_vm::vm::TaskId {
                    index: 0,
                    generation: 0,
                },
                resources: &mut resources,
                scheduler: &mut scheduler,
            };
            for (input, expected) in [
                (i64::MIN, 0),
                (-1, 0),
                (0, 0),
                (1, 1),
                (i64::MAX, i64::MAX as u64),
            ] {
                let reply = with_timeout(
                    CallCtx::new(ctx, None, Some(&mut services), None)
                        .state_ctx()
                        .unwrap(),
                    input,
                    Value::Unit,
                )
                .unwrap();
                let StateReply::SpawnTasks(spawn) = reply else {
                    panic!("timeout did not spawn")
                };
                assert_eq!(spawn.mode, SpawnMode::WithTimeout { millis: expected });
            }
        });
    }
}
