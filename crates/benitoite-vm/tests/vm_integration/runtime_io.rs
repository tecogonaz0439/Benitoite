use super::prelude::*;
// 関門: 番号の失効と Outstanding の再通知は、部品の独立した契約である。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。

use benitoite_core::bytecode::program::ProtoIdx;
use benitoite_vm::runtime::io::*;
#[test]
fn dispatchers_preserve_live_phases_and_expired_requests_are_inert() {
    let decl = benitoite_std::builtins::table::builtin_implementation(
        benitoite_core::builtin_catalog::lookup_builtin("Benitoite.IO.File.readText").unwrap(),
    )
    .unwrap();
    let task = TaskId {
        index: 1,
        generation: 2,
    };
    let site = InstrRef {
        proto: ProtoIdx(0),
        pc: 3,
    };
    let mut queue = DispatchQueue::default();
    let first = queue.publish(task, decl, site);
    assert!(
        matches!(RequestDispatcher.on_wait_point(&mut queue,WaitPoint::Park),DispatchAction::ReturnToExecutor(ids) if ids==[first])
    );
    assert!(queue.has_outstanding());
    assert!(
        matches!(RequestDispatcher.on_wait_point(&mut queue,WaitPoint::SlowPath),DispatchAction::ReturnToExecutor(ids) if ids.is_empty())
    );
    queue.expire_task(task);
    assert!(queue.take_for_serve(first).is_none());
    let next = queue.publish(task, decl, site);
    assert_ne!(first, next);
    assert!(
        matches!(DirectDispatcher.on_wait_point(&mut queue,WaitPoint::Park),DispatchAction::ServeNow(ids) if ids==[next])
    );
    let req = queue.take_for_serve(next).unwrap();
    queue.park_request(req.clone(), RequestPhase::Outstanding);
    assert!(queue.check_park_request(&req).is_err());
    assert!(queue.take_task_request(task).is_some());
    queue.publish(task, decl, site);
    queue.expire_all();
    assert!(queue.queued.is_empty() && queue.live.is_empty());
}
