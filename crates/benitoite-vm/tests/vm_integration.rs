#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod vm_integration {
    pub(crate) mod prelude {
        pub use benitoite_core::base::decimal::Decimal;
        pub use benitoite_core::builtin_catalog::Capability;
        pub use benitoite_core::builtin_catalog::table::tags;
        pub use benitoite_core::bytecode::instr::Opcode;
        pub use benitoite_core::bytecode::program::{
            BuiltinRefIdx, CaptureSource, CompiledProgram, ConstDesc, MainKind, OpIdx, ProtoIdx,
        };
        pub use benitoite_core::diag::internal::{FaultThread, internal_diagnostic};
        pub use benitoite_core::types::builtin::BuiltinTypeId;
        pub use benitoite_core::types::scope::{Path as ScopePath, PathKind, PathPattern};
        pub use benitoite_core::types::{Ty, TyCon};
        pub use benitoite_vm::runtime::heap::{FieldsKind, Heap, NoGcCtx, Slot, Value};
        pub use benitoite_vm::runtime::io::ops::{
            self, Accepted, Completion, JobWork, LentOwned, OpKind, OpRecord, Outcome, WorkerJob,
        };
        pub use benitoite_vm::runtime::io::output::WriteFailure;
        pub use benitoite_vm::runtime::io::resources::ResourceState;
        pub use benitoite_vm::runtime::io::services::{IoRuntime, RunInput};
        pub use benitoite_vm::runtime::io::{DispatchAction, WaitPoint};
        pub use benitoite_vm::runtime::report;
        pub use benitoite_vm::runtime::sched::parts::RuntimeParts;
        pub use benitoite_vm::runtime::{
            ReleaseFailure, ResourceError, ResourceKind, RuntimeError, Stop, Stream,
        };
        pub use benitoite_vm::vm::builtin_iface::{
            IoWait, Lend, OutputWaitKind, SpawnMode, WorkerWait,
        };
        pub use benitoite_vm::vm::dispatch::handlers;
        pub use benitoite_vm::vm::dispatch::tasks::io::{ready_for_tokens, reflect_cancellation};
        pub use benitoite_vm::vm::dispatch::tasks::{
            cancel, deliver_all, empty_task, object, park, switch,
        };
        pub use benitoite_vm::vm::dispatch::unwinding::{
            advance, begin_stop, cleanup, next_frame, traverse,
        };
        pub use benitoite_vm::vm::dispatch::{
            BuiltinServices, Control, Cursor, INLINE_OPERANDS, LoopExit, clear_dead_registers,
            index, notify_collect, run_epoch,
        };
        pub use benitoite_vm::vm::frame::{
            CallFrame, CellUpdate, FrameAt, OtherFrame, OtherKind, Segment,
        };
        pub use benitoite_vm::vm::handler::{HandlerRecord, LazyState};
        pub use benitoite_vm::vm::state::{RunState, Switch};
        pub use benitoite_vm::vm::task::{
            SpawnWait, TaskEndWait, TaskObj, TaskResult, TaskState, WaitReason,
        };
        pub use benitoite_vm::vm::unwind::{
            ReleaseLog, ReturnDest, ReturnStage, ReturnWork, UnwindCause, UnwindStep, UnwindWork,
        };
        pub use benitoite_vm::vm::*;
    }

    pub(crate) mod dispatch;
    pub(crate) mod dispatch_cell;
    pub(crate) mod dispatch_collections;
    pub(crate) mod dispatch_handlers;
    pub(crate) mod dispatch_lazy;
    pub(crate) mod dispatch_numeric;
    pub(crate) mod dispatch_resource;
    pub(crate) mod dispatch_tasks;
    pub(crate) mod dispatch_tasks_io;
    pub(crate) mod dispatch_tasks_io_output;
    pub(crate) mod dispatch_traits;
    pub(crate) mod dispatch_unwinding;
    #[cfg(feature = "heap-safe")]
    pub(crate) mod heap_safe;
    pub(crate) mod miri_helpers;
    pub(crate) mod profile;
    pub(crate) mod runtime_assert;
    pub(crate) mod runtime_io;
    pub(crate) mod runtime_report;
    pub(crate) mod runtime_run;
    pub(crate) mod vm_tests;
}
