//! 専用命令だけが遅延を評価する契約（設計書 02-07「Code generation」）。
use super::*;
use benitoite_vm::runtime::heap::{Heap, HeapConfig};
use benitoite_vm::vm::builtin_call::call_builtin;
// 関門: 誤って raw を呼んだときの不具合の報告。FORCE のプログラムのテストはこの経路を通らない。
#[test]
fn raw_force_rejects_execution_outside_the_force_instruction() {
    Heap::new(HeapConfig::default()).epoch(|ctx| {
        assert!(matches!(
            call_builtin(&force::DECL, ctx, None, None, None, &[Value::Unit]),
            Err(Stop::Internal(_))
        ));
    });
}
