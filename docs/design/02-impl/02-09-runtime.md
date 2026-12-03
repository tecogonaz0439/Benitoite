# Runtime

## Purpose and scope

Memory management, the IO executor, resource tracking, the panic boundary, per-run state management, and executing external functions (runtime, limits, and interruption). This is where externally acting built-in operations are executed, and where external errors are converted into language values (`IOError` and `NetworkError`).

This chapter specifies the scope of the first release ([Roadmap](../00-overview/00-03-roadmap.md)). It covers memory management, per-run state, the handler table that executes built-in operations, the IO executor (event loop and worker threads), the parts of task switching owned by the runtime, resource tracking, output buffering, single-operation value size limits, interrupt requests, the panic boundary, program execution flow, and executing external functions (runtime, limits, and interruption). Runtime permission control and the MCP server are not included in the first release.

Pure external functions go through the entry point in "Executing external functions" below. Externally acting built-in functions go through the IO executor.

## Background

Built-in effects, operations, and handler semantics are specified in [Effects](../01-spec/01-07-effects.md); stopping on runtime errors and resource exhaustion in [Evaluation semantics](../01-spec/01-08-evaluation.md); release timing and order for resources in [Resource management](../01-spec/01-10-resources.md); and tasks, cancellation, and shutdown in [Concurrency](../01-spec/01-11-concurrency.md). The behavior of each built-in operation is specified in [IO modules](../03-interop/03-07-io-modules.md) and [Network modules](../03-interop/03-09-network.md). This chapter specifies only how the language implementation carries them out, without repeating their behavior.

VM execution procedures, handler continuations, and per-task call stacks are specified in [Virtual machine](02-08-vm.md). The guarantee scope of each mechanism is specified in [Security model](../07-quality/07-01-security-model.md).

## Specification

### Memory management

[Decision] Dictionaries passed to operations are held in ordinary registers, dictionaries captured by lambdas inside clauses are held in closure environments, and dictionaries used after resumption are held in saved continuation segments. Each is retained by existing root and child tracing rather than saved separately as bare values across safepoints.

[Decision] Heap objects for language values are allocated in a per-run heap by an in-house allocator. Object allocation and tracing of referenced values are confined to the runtime's heap module, and `unsafe` is used only in that module. When freeing or marking long lists or deep trees, traversal uses an explicit stack so as not to exhaust the language implementation's stack.

[Decision] The heap module exposes types that represent a non-collecting region using a Rust lifetime (`Value<'epoch>` and `NoGcCtx<'epoch>`), and does not pass collection capability into operations inside that region. Before returning to a safepoint, values needed later are placed in the VM's root storage. Only a small internal implementation managing root storage and root enumeration handles values detached from the region lifetime. Passing values from another run's heap is prevented inside the region by a type brand, and in root storage is caught in all builds by comparing the heap ID stored in the value. Because missing root enumeration cannot be prevented by types, the heap module's API is safe only as long as the VM enumerates all roots without omission and does not read unenumerated roots after collection.

[Decision] `Scope.checkPathIn` creates `PathIn` holding the input string value and `Result.Ok` holding it via the existing `alloc_fields` within a single non-collecting region. After storing the success value in the result register, the constructor's existing child tracing reaches the input string. `pathInValue` returns the stored field value without reconstructing the string. No dedicated root or host-side storage is added, and existing safepoint and write-barrier rules apply.

[Decision] The execution bodies of the six `File.*In` operations borrow the held path from the single field of `PathIn` within the same non-collecting region. Because existing `File` processing constructs a job owning a host-side `PathBuf` and write payload before waiting, no language values or borrows are passed to worker threads. The representation of `PathIn`, root enumeration, write barriers, and safepoints are not extended.

[Decision] `Http.checkRequestIn` stores the passed request record value itself and the effective endpoint derived from its URL in existing constructor fields. `RequestIn` and `Result.Ok` are constructed within a single non-collecting region; after storing the result in the register, the constructor's existing child tracing reaches all five fields of the request. `requestInValue` returns the held record value without allocating a new record. `widenRequestIn` also returns the same three field values. `Http.sendIn` reads the five fields of the held record into a host-side request and timeout, and checks the held host and port against the outgoing URI's endpoint. Legacy `Http.send` reads the five fields of an arbitrary record and does not accept `RequestIn`'s host and port fields. Only Rust-owned request, body, timeout, and endpoint are passed to worker threads, and completion handling converts only the response into a language value. The language request remains in the VM's argument roots while waiting. No language values are stored in host-side storage, and the allocator, root, write-barrier, and safepoint invariants are unchanged.

[Decision] References to objects freed due to omitted root enumeration are detected in the `heap-verify` feature configuration by checking allocation generations, but are not detected in the default configuration (`gc-mark-sweep` alone). Rationale: To avoid the cost of consulting an out-of-region table on every read in the default configuration.

[Decision] Object identity (`ObjId`) is a 64-bit sequential number unique within a heap per allocation, never wrapping around, and assigning a distinct number even to an object allocated at a freed address. Rationale: Using addresses for identity cannot distinguish a newly allocated object reusing the same address after deallocation.

[Decision] String objects are verified to be valid UTF-8 at construction and are not re-verified on borrowing in normal configurations. Paths copying from `&str` are guaranteed valid by Rust's type system, and paths constructing from external byte sequences verify UTF-8 in the API that constructs string values. Under the `heap-verify` feature configuration, validity is also checked on borrowing and recorded as an internal error if invalid. Rationale: Verifying the entire string on every borrow makes operations that borrow a long string per match take quadratic time when the number of matches is proportional to string length.

[Decision] Unreferenced objects are reclaimed by stop-the-world non-moving mark-sweep collection. Collection runs only at safepoints ("Task switching" in [Virtual machine](02-08-vm.md)). Collection is requested when the bytes allocated since the previous collection `A` and the live bytes counted at the previous collection `L` satisfy `A >= max(4 MiB, k × L)`, with coefficient `k = 1`. Rationale: Mark-sweep reclaims cyclic values without separate machinery, and collection pauses stay within a few milliseconds even under workloads involving handlers, tasks, and HTTP. The value of `k` was chosen by comparing 0.5, 1, and 2.

[Provisional] The allocated bytes `A` and live bytes `L` include, in addition to object headers and payloads, the out-of-line capacity held by built-in opaque-type objects (`Opaque`; "Value representation" in [Virtual machine](02-08-vm.md)) and objects holding Rust values mutated by the language implementation (`Host`, such as task objects)—for example, matched substrings held by `Regex.Match`. Capacity is counted as follows. Rationale: Without counting out-of-line capacity, workloads that repeatedly allocate and discard small objects owning large buffers can exhaust memory without increasing `A` enough to trigger collection.

- Each object kind has a function returning the out-of-line capacity exclusively owned by that object, defaulting to 0. Memory shared with other objects via `Rc` or similar is not counted, because counting it would count the same memory once per sharing object.
- Capacity is read when the object is allocated and added to the allocated total. Because `Opaque` objects are immutable after creation, they are counted once at allocation.
- For `Host` objects, capacity is read before and after the public-layer mutation function (`host_mut`) and recounted if changed. Any increase is added to both `A` and `L`; any decrease is subtracted from `L`. Because `A` is cumulative allocations since the previous collection, decreases are not subtracted from `A`.
- Task objects holding frame stacks and continuation-state objects keep capacity at 0. Because frame stacks are moved on suspension rather than freshly allocated, adding them to `A` on recount would trigger extra collections on every task switch or operation call. Stack size is bounded separately by the call nesting limit ("Call nesting limit" in [Virtual machine](02-08-vm.md)).
- The internal automaton capacity of compiled regular expressions (`Regex.Pattern`) is not counted, because `Regex` in the `regex` crate (1.13.1) provides no function to query its capacity.

The first-release language implementation does not use reference counting. Incremental collection and a young generation for shorter pauses are not included in the first release.

The language has no finalizers run when values are freed, and resources are not released by memory management ("Resource tracking" below). Collection timing is therefore unobservable.

Write-barrier insertion points (cell writes, `Lazy` result writes, task result writes, and continuation-state updates) are consolidated to one location each in the API.

As specified in "Resource tracking" below, resource values are held as indices into the resource table. Because resource-table entries do not point to language values, spawning a task from a lambda that captures a resource value cannot create a reference cycle.

### Per-run state

[Provisional] The runtime creates a fresh per-run state whenever a run starts. Only one thread advances a single run at a time; below, this thread is called the VM thread. In addition to the parts used by the VM (per-task call stacks, scheduler, and resource table; [Virtual machine](02-08-vm.md)), per-run state holds the following:

| State | Contents |
|---|---|
| Handler table | Table mapping each built-in operation to the Rust function that performs it ("Built-in operations and handler tables" below) |
| Event loop | `mio` readiness registrations and a timer queue waiting for elapsed time ("IO executor" below) |
| Dispatch queue | Queue of requests for built-in effect operations not handled by any language handler ("IO executor" below) |
| External-operation records | Table mapping operation IDs to operations running on worker threads or the event loop, holding the waiting task (if any) and lent resources; kept until completion even if result delivery to the task is cancelled |
| Wait table | Table mapping operation IDs to tasks waiting for completion of externally acting operations |
| Output destinations and output buffers | Destinations, buffers, and communication channels to writer threads for standard output and standard error ("Output buffering" below) |
| Standard input reader | Buffered reader for standard input, preserving the read position across the run |
| Execution inputs | Command-line arguments, base directory, and starting script directory ("Execution inputs and results" in [Script execution and embedding](02-11-embedding.md)) |
| Clock origin | Monotonic clock value at run start; `Clock.monotonicMilliseconds` returns elapsed milliseconds from this origin |
| Hidden random generator | Generator used by `Random.Generate` operations ("Built-in operations and handler tables" below) |
| Swappable components | Component choosing the next runnable task, clock, worker-thread job execution, and network-failure table ("Built-in operations and handler tables" below) |
| Interrupt-request reader | Reader for the interrupt request flag ("Interrupt requests" below) |
| Runtime error information | Kind of runtime error or resource exhaustion, halted task and instruction, and materials for the call trace and task spawn location ("Recording runtime error information" in [Virtual machine](02-08-vm.md)) |
| Write-failure records | For each of standard output and standard error, whether a write failed and the failure reason (string from Rust's `std::io::Error`) |
| External-function runtime | Per-run linker, `Store`, `Instance`, external handles, deferred destruction queue, limits, run ID, and a reference to shared preparation state. The preparation owner creates the `Engine`, primary/adapter `Component` tables, and interrupt watchdog on the first external call, sharing them across ordinary, doc, and multi-entry runs within one `test` invocation. Holds no language values |
| Termination record | Reason the shutdown procedure started (runtime error, resource exhaustion, `Process.exit` and its exit status, interrupt request, or test assertion failure) |

The base directory is the starting point for resolving relative paths. In CLI `run`, it is the working directory when the language implementation was invoked; in test-runner runs, it is supplied per run. The language implementation does not modify the process working directory or environment variables per run.

### Fixing path bases and preparing execution

[Decision] The execution input `RunInput.path_env` holds a per-run fixed `PathEnv` σ. For a single-file entry, `root` is the parent of the resolved entry file. For a project entry, it is the resolved directory argument. Startup resolves `cwd`, `HOME`, and explicit registrations once, and combines them with the entry’s `root` to fix the path bases. If `root` or `cwd` cannot be resolved or converted to a valid UTF-8 term, execution input construction fails. An absent or invalid `HOME` leaves `home` unbound.

`work` and `tmp` must be existing directories. A missing secrets-tree trunk can be registered only when the missing components can be identified and the longest existing ancestor resolves to a directory. In that case the missing suffix is appended to the resolved ancestor. A dangling link or permission error is not an absent component. `PathEnv::new` checks path bases and secrets patterns, distinguishing an unspecified set from an explicitly empty one. Required bases are checked before the preflight report and VM startup.

[Decision] `IoServices.path_env` returns a reference to the same σ. Direct, Request, the reference interpreter, and `Process.pathBases` use this reader and never re-query the current directory or `HOME`. The opaque `PathBases` value stores a clone of σ. `PathBases` received by `At` also resolves against the same fixed values. Handling of unbound `home` is outside the guarantees of the Lean model, which treats `home` as a required term.

[Decision] Code generation traverses declarations, bodies, types, effects, and refinement terms reachable from `main` and each test entry point, collecting the path bases required by contracts as `RequiredBases`. It also traverses fields of unused `data` constructors and contracts of all type-class methods, and reads range instantiation lists. Dynamic strings are not interpreted as static ranges. The collected result is stored per entry point in `CompiledProgram.entry_bases`.

[Decision] `run_entry` checks `RequiredBases::ready` before setting up the random generator, IO executor, or VM. If any required path base or `secrets` is unbound, it returns `EndKind::Stopped` with `R0302` and exit status 1 without executing a single line of the entry body. A missing entry row is treated as an internal error with exit status 3. An unbound dynamic `At` path base not required by static contracts is handled as an explicit `Error` from `At` itself.

### Shared refinement checking

[Decision] `runtime::refine_check` uses plans built from pre-erasure types to perform partial observation of runtime values and evaluate closed predicates. `value_term` maps observable positions to terms and keeps unobservable positions as `None`. `environment` maps free variables of the plan to actual captured values and external actual arguments. Values and recursive `data` are traversed using an explicit work queue so value depth does not correspond to the language implementation's stack.

[Decision] `accepts` evaluates outer refinement layers after inner checks. `Refinement.check` checks only the outermost layer, whereas external results check all nested elements including `List` elements, `Map` keys and values, `Set` elements, and `data` fields. Even when a substitute term is used for size observation, refinement checks on keys and elements use the original values. False results and inability to evaluate a closed predicate fail the check, while mismatches in plan ID, declaration, environment, or value tag/field count yield `Stop::Internal`. Values that cannot be converted to terms are never treated as satisfying a refinement.

### Built-in operations and handler tables

[Decision] Each built-in effect operation ("Built-in effects" in [Effects](../01-spec/01-07-effects.md), such as `Console.writeLine`, `File.readText`, and `Http.send`) corresponds to one entry in the handler table. A handler-table entry is a Rust function that takes a sequence of argument values and returns one of the responses specified below. Like built-in functions, entry functions are written to take named and typed arguments and registered from their declarations.

The handler table is distinct from language handlers (`handle` expressions). Language handlers process operations with clauses written in the script, whereas the handler table is the table the language implementation uses to actually perform built-in operations not handled by any language handler.

Built-in functions whose types carry `State` (`Reference` and `TaskGroup` functions, `Task.await`, and resource-releasing functions) are not operations, so they do not pass through the handler table or dispatch queue and do not search language handlers. They can, however, wait for task completion or resource return (wait reasons in "Calling built-in functions" in [Virtual machine](02-08-vm.md)).

[Provisional] There is only one handler table, and `run`, `test`, and compiler tests ([Compiler testing strategy](../07-quality/07-03-compiler-testing.md)) all perform operations for real. Compiler tests can swap per run only the following components:

| Component | Production component | Swapped component in compiler tests |
|---|---|---|
| Component choosing the next runnable task | Picks from the head of the queue | Picks in an order supplied by the test ("Ordered scheduler and virtual time (first release)" in [Compiler testing strategy](../07-quality/07-03-compiler-testing.md)) |
| Clock | Reads the OS clock | Reads a virtual clock advanced by the test |
| Worker-thread job execution | Runs on worker threads | Completion order is controlled by the test |
| Network-failure table | Empty | Maps hostnames (URL host of `Http.send`, `Http.sendIn`, and `Http.get`, and `host` of `Http.listen`) to failures difficult to trigger over loopback (name-resolution failure, connection refused, connection reset, timeout). IPv6 hostnames in URLs are looked up without square brackets (`::1`). Operations to hostnames not in the table run for real ("HTTP tests (first release)" in the same chapter) |

Files, process spawning, and randomness use the same implementation as production even in runs with swapped components. The hidden random generator is also seeded from the OS. Golden tests do not swap components and run with production components. Separately from swappable components, compiler tests supply per-run execution inputs (command-line arguments and base directory), input bytes for standard input, and output destinations (in-memory capturing destinations; "Execution inputs and results" in [Script execution and embedding](02-11-embedding.md)). Files read by tests are placed for real in per-test temporary directories.

User program tests (`test`) also use production components. Substituting built-in operations is done by language handlers written in scripts ([User program testing](../06-tooling/06-04-test-runner.md)).

[Provisional] Handler-table functions return one of the responses in "Calling built-in functions" in [Virtual machine](02-08-vm.md): completion, wait, or exit (`Process.exit`). Each operation runs in the following location:

| Execution location | Operations |
|---|---|
| Completes immediately on the VM thread | `Console.write`, `Console.writeLine`, `Console.writeError`, `Console.writeErrorLine` (writes to the output buffer; waits if rejected by the unflushed-byte limit; "Output buffering" below), `Process.arguments`, `Process.scriptDirectory`, `Process.workingDirectory`, `Process.environmentVariable`, `Process.exit` (returns the "Exit" response and starts "Shutdown procedure" in [Virtual machine](02-08-vm.md)), `Http.listenerPort`, `Clock.now`, `Clock.localOffsetMinutes`, `Clock.monotonicMilliseconds`, and `Random` operations |
| Waits on the event loop | `Clock.sleep`, and `Http.Listen` operations other than `Http.listenerPort` (`Http.listen`, `Http.accept`, `Http.respond`) |
| Runs on a worker thread | `Console.readLine`, `Console.readAll`, `Console.readAllLines`, `Console.readAllBytes`, all `File.Read` and `File.Write` operations (including reading and writing `File.Reader` and `File.Writer`), `Process.run`, `Process.runAttached`, `Process.shell`, `Http.Connect` operations (`Http.send`, `Http.sendIn`; `Http.get` calls `send`), and hostname resolution for `Http.listen` |

- `Process.workingDirectory` returns the absolute path of the base directory, and relative paths are resolved from the base directory. External commands launch with the base directory as their working directory when `Process.Command`'s `workingDirectory` is `Option.None`, and resolve relative `workingDirectory` paths from the base directory.
- `Process.scriptDirectory` returns from execution inputs the value resolved when execution started.
- The hidden random generator is seeded at run start with OS randomness obtained via `getrandom` and generates values using the same algorithm as `Random.fromSeed` ("Random" in [IO modules](../03-interop/03-07-io-modules.md)).
- Standard input reading runs by lending per-run state's standard input reader to a worker thread. When two tasks read standard input concurrently, reads run one at a time in call order.
- `Process.runAttached` waits for completion of prior output flushes before launching the command ("Output buffering" below), so text already written by the script appears before the command's output. The command's standard IO is connected to per-run state's output destinations and standard input (in CLI `run`, the language implementation's process streams; in test-runner runs, empty input and that run's output destinations).
- The HTTP server is built in-house on `httparse` for request parsing and `mio` for accepting and reading/writing sockets. The HTTP client calls `ureq` on a worker thread ("Crates used in the implementation" in [Network modules](../03-interop/03-09-network.md)).
- `Http.accept` classifies accept failures into per-connection failures, OS resource shortage, and listener failures, returning `NetworkError` only for listener failures ("Failure kinds" in [Network modules](../03-interop/03-09-network.md)). On Unix, OS errors corresponding to OS resource shortage are `EMFILE`, `ENFILE`, `ENOBUFS`, and `ENOMEM`. On Linux, `ENETDOWN`, `EPROTO`, `ENOPROTOOPT`, `EHOSTDOWN`, `ENONET`, `EHOSTUNREACH`, `EOPNOTSUPP`, and `ENETUNREACH` returned by `accept(2)` for network errors already pending on the new connection are treated as per-connection failures, advancing to accept the next connection (source: Linux man page `accept(2)`, which requires TCP/IP callers to retry these like `EAGAIN`). The backoff wait on OS resource shortage uses the event loop's timer queue like `Clock.sleep`.
- Errors returned by the OS or crates are converted by handler-table functions into `IOError` or `NetworkError` values carrying an `IOErrorKind` or `NetworkErrorKind` and a reason string. The mapping from each error to its kind is defined by the language implementation.
- Operations converting externally received byte sequences into `String` verify UTF-8 validity on the VM thread and return `IOErrorKind.InvalidUTF8` if invalid. Verification is centralized in the API that creates string values so no path can construct a string value without verification.

[Provisional] Even when a built-in function needs to call a language function (such as `f` in `Reference.update`), Rust functions do not call language functions nestedly. Such behavior is implemented in standard library source or by returning the call to the VM (the "Spawn task" response, or dedicated `UPDATE` and `FORCE` instructions). `Reference.update` may switch tasks while calling `f`, and checks the cell's version number before writing, retrying from the read if it changed ("Mutable cells" in [Virtual machine](02-08-vm.md)).

### Operation dispatch

[Provisional] When the VM evaluates a call to a built-in operation in a task, it processes it in the following order ("User-defined effects and handlers (first release)" in [Effects](../01-spec/01-07-effects.md); [Security model](../07-quality/07-01-security-model.md)). The first-release runtime performs no runtime permission control checks. All built-in operations execute within the OS permissions of the user who launched the language implementation.

1. The VM searches the task's handler chain for the innermost language handler with a clause for that operation ([Virtual machine](02-08-vm.md)). If found, it executes that clause. If a handler clause inherited by a task is not a tail-resumptive clause, it raises a runtime error (invalid inherited handler clause). In this case the operation does not reach the runtime.
2. If none is found, the VM wraps the operation and argument values into a numbered request, puts the task into the waiting state, and places the request in the dispatch queue. The IO executor receives requests from the queue.
3. The IO executor performs the operation using the handler-table function.

Because type checking guarantees that every user-defined effect operation is handled by some language handler ("Program entry point" in [Effects](../01-spec/01-07-effects.md)), it never reaches step 2; reaching step 2 is an internal error. `Assert.Check` operations are handled by the test runner ("Test execution" in [Script execution and embedding](02-11-embedding.md)).

### IO executor

[Decision] The IO executor is the runtime component that executes built-in operations and manages tasks waiting for their completion. The runtime runs a `mio` event loop on the VM thread. Socket listening and I/O and elapsed-time waits (`Clock.sleep`, `Task.withTimeout`) wait on the event loop. Blocking operations run on worker threads. Arguments are converted into Rust types satisfying `Send` before being passed to worker threads, and results are converted into language values on the VM thread. Completions are signaled via a channel and `mio::Waker`.

[Decision] Built-in operation execution has two modes—direct call and request-response—switched by an internal configuration of the language implementation. Both are retained, with direct call as the default. In both modes, built-in operation responses include "wait" in addition to completion. Response kinds are specified in "Calling built-in functions" in [Virtual machine](02-08-vm.md).

[Decision] In both modes, requests for built-in operations are placed into a single dispatch queue. The two modes differ only in the component that drains the queue.

- In direct-call mode, the dispatcher passes queued requests directly to handler-table functions in place, and the functions return responses.
- In request-response mode, at a point that blocks the requesting task, the VM stops and returns the queued list of requests even if other runnable tasks remain. While any request has no response yet, the VM stops with an empty list whenever its budget is exhausted so it can receive arriving responses ("Task switching" and "IO instructions" in [Virtual machine](02-08-vm.md)). The IO executor calls the handler-table function for each request; if the response is wait, it does not send a response to that task until completion, and resumes VM execution immediately.

[Decision] Queue handling follows these rules:

- Put the task into the waiting state before publishing its request to the queue. This order holds even for operations that complete immediately.
- Assign each request an ID and maintain the mapping between the request and the waiting task's saved frame using that ID.
- When the requesting task is cancelled or the shutdown procedure starts, invalidate requests that have not yet entered external execution (requests in the queue, requests awaiting responses in request-response mode, and requests waiting for a lent resource's return or output flush completion). Invalidated requests never invoke their built-in functions. The request processor (in request-response mode, the processing invoked by the outer executor) verifies that the request is not invalidated and that the requesting task is still in the same generation awaiting that request's response before invoking the handler-table function. Being asked to process an invalidated request is a no-op.
- In both modes, queued requests are dispatched and completed operations are ingested at task-blocking points. Completion ingestion also runs on the slow path when the budget is exhausted ("Task switching" in [Virtual machine](02-08-vm.md)). The IO executor never blocks the VM waiting for external operations to finish.
- No shortcut bypassing the queue is added even for immediately completing operations (such as writing to the output buffer).

In both modes, a waiting task moves from the scheduler's runnable queue to the wait table and returns to the runnable queue with its result upon completion. Compiler tests verify that both modes produce identical results ([Compiler testing strategy](../07-quality/07-03-compiler-testing.md)). The mode-switching setting is not exposed as a user-facing CLI option ("Development settings" in [CLI](../06-tooling/06-01-cli.md)).

[Provisional] The IO executor waits as follows:

- At task switch points, the VM polls the event loop without blocking and moves completed operations from the wait table back to runnable tasks.
- When no runnable tasks remain and only waiting tasks exist, the VM thread blocks on the event loop, with a timeout up to the earliest pending timer. If neither tasks waiting on external wait reasons nor timers exist, the VM does not block on the event loop and immediately raises a task deadlock runtime error ("Task switching" in [Virtual machine](02-08-vm.md)). Deadlock is still reported even if external operations no task awaits (records with cancelled delivery) or output flushes remain in flight.
- When an event-loop wait fails (excluding `EINTR`), it sleeps 1 millisecond and returns to the VM. If 1,000 consecutive failures occur, the VM halts with an internal error. Any successful wait or `EINTR` resets the counter. Rationale: Avoids halting on transient failures (such as temporary OS resource shortage) while preventing an infinite 1-millisecond spin loop if OS polling is broken; counting failures makes the outcome deterministic without consulting a clock.
- When a worker thread completes a job, it sends the result on the channel and wakes the event loop via `mio::Waker`. Worker threads are spawned on demand when no idle thread is available, capped at 64 threads; when at the cap, jobs wait in a queue until a thread becomes free. Idle threads remain alive until the end of the run. This allows other jobs to start even when threads are occupied long-term by stdin reads or external commands, while the cap avoids exhausting OS resources. Worker threads never touch language values; because language value types are not `Send`, passing a language value to a worker thread is a compile error. Jobs and results passed across worker threads have `Send + 'static` types.

[Provisional] When converting a worker thread's result into a language value, "Single-operation value size limits" below is checked. For inputs of unbounded size (whole files, remaining stdin, command output, HTTP response bodies), worker threads read up to 1 byte past the limit and return an over-limit result.

[Decision] Work executed on worker threads is wrapped in `catch_unwind`. Lent resources are held outside the `catch_unwind` closure so the completion's returned-resource field can still be constructed if a panic occurs. When a Rust panic occurs on a worker thread, its panic record ("Panic boundary" below) is returned as the result to the VM thread and handled as an internal error on the VM thread.

### Task waiting and cancellation

Task-switching mechanics (per-task call stacks, switch points, call-count budgets, and waiting on `Lazy` evaluation) are specified in [Virtual machine](02-08-vm.md). This section specifies the parts owned by the runtime.

[Provisional] `Clock.sleep(ms)` registers a timer in the event loop expiring `ms` milliseconds from now and moves the task to the wait table. `Task.withTimeout(milliseconds: ms, action: action)` spawns a task for `action` and likewise registers a timer. When the deadline expires, it cancels `action`'s task. When `action` finishes, it does not return the result immediately; at the next switch boundary it reads the clock, removing the timer and returning the result if the deadline has not passed, or discarding the result and returning `Option.None` if it has ("Spawning and awaiting tasks" in [Virtual machine](02-08-vm.md)). When `ms` is 0 or less, [Concurrency](../01-spec/01-11-concurrency.md) governs.

[Provisional] `Task.race` returns the result of the first task to finish and cancels the remaining tasks. `Task.allOk` remembers positions in `actions`, cancelling only tasks after a task that returned `Result.Error` while awaiting earlier tasks. Spawned tasks inherit the spawning task's handler chain.

[Provisional] Cancelling a task follows "Cancellation" in [Concurrency](../01-spec/01-11-concurrency.md) as follows:

- If the task is in the wait table, remove it. Remove any registered timers. For event-loop readiness waits (socket accept and I/O such as `Http.accept`), delete the wait record and the token/resource-to-wait mappings; if no other wait remains for the same resource, deregister the resource from the event loop as well, otherwise keep the registration. Also remove the task from any queue waiting for a lent resource's return. However, waits for release completion—both release-frame waits and `close`-function waits—are not removed ("Cancellation" in [Virtual machine](02-08-vm.md)). Deleting readiness-wait records prevents unbounded growth when `Http.accept` on the same listener is repeatedly cancelled.
- Invalidate requests that have not yet entered external execution without calling their built-in functions ("IO executor" above).
- Operations already running on worker threads are not stopped, and launched external commands are not terminated. The worker-thread operation record is kept with a flag marking result delivery to the task as cancelled. As specified, cancellation does not guarantee the operation did not occur; for example, cancelling `Process.run` via `Task.withTimeout` leaves the child process running. Operations with cancelled delivery are not counted as external waits in deadlock detection if no task is waiting on them.
- Release the task's `with` resources according to "Resource tracking" below.

[Decision] Completions from worker threads and the event loop carry two fields: "task result" and "returned resource". The task result is a value, a failure (source for `IOError` etc.), or an internal error (a worker thread's panic record). Shared completion handling runs in the following order rather than delegating resource return to individual built-in functions:

1. Return the returned resource to the resource table.
2. If the result is an internal error, enter "Panic boundary" handling (reporting an internal error) below regardless of whether the task is still waiting for the result.
3. Otherwise, check whether the task is still waiting for that operation's result; if so, deliver the result and wake the task, otherwise discard the result.

### Resource tracking

[Decision] Aborting via `Failure.toResult` also requests resource release as an ordinary drop of an unresumed continuation. Waiting for a `Writer` flush uses the existing resource tracking and lending path. Release failures are reported as runtime errors and are not mixed into typed error values ([Resource management](../01-spec/01-10-resources.md#release-failure)).

[Provisional] Resource-type values (`File.Reader`, `File.Writer`, `Http.Listener`, `Http.Exchange`, `TaskGroup`) are represented as indices into per-run state's resource table. Indices are never reused within a run. Each resource-table entry holds:

| Field | Contents |
|---|---|
| Kind | Resource type |
| Payload | OS resource (file, socket, etc.), or for `TaskGroup` the list of spawned tasks (non-owning generational task IDs; "Parts of per-run state used by the VM" in [Virtual machine](02-08-vm.md)) |
| State | `Open` (open), `Lent(op_id, close_requested)` (lent to a worker thread), `Releasing(op_id)` (release in progress), or `Released` (released) |
| Open span | Source location of the call that opened the resource, used when reporting release failure |
| `with`-binding flag | `with_bound`, set when `USE` pushes a release frame; used to decide whether to discard a cancelled `close` failure |
| Task that started release | `release_starter` (optional generational task ID) identifying the caller of a `close` function that initiated release, so a cancelled waiter does not discard a failure meant for another caller |

[Provisional] `with_bound` starts false when the entry is created and, once set, is never cleared. Rationale: A release frame is not popped until release finishes and any unreported failure is extracted. After popping, the resource is released and `close` functions return without waiting for release completion, so leaving the flag set never retains a cancelled `close` failure. A resource owned by another task's release frame can also be distinguished by this flag without scanning frames.

[Provisional] `release_starter` starts empty when the entry is created. When a `close` function requests release and receives `Blocking` or `AfterReturn`, it records the first caller's task ID; `InProgress` does not change the record. Rationale: Subsequent callers during lending also receive `AfterReturn`, so overwriting the ID would lose which caller initiated release.

[Provisional] Released entries are kept in the table only while a task waiting for return, an unreported release failure, or an unfinished `TaskGroup` child remains, and are removed once no longer needed. On immediate release failure, the entry is retained until the receiver of the reason extracts the open span needed for reporting. The low 3 bits of the index encode the resource kind, and the remaining bits hold a per-kind sequential number. The issued range is recorded per kind, and any issued index absent from the table is judged `Released`. Per-kind range tracking takes fixed space per run and avoids a table proportional to the number of released resources. On teardown at run end, discarded index ranges are also recorded so those indices are likewise treated as absent from the table; indices are never reused even after teardown.

[Provisional] An index maps each task to the resources whose return it awaits and the `TaskGroup`s it belongs to, so removing waits or memberships on cancellation or exit inspects only relevant entries. The VM also maintains positional indices on tasks belonging to a handler and children spawned by a parent, removing finished tasks by swap-remove with the tail. These lists do not represent result order; result order for spawned children is stored separately. IO requests, external operations, timers, and HTTP readiness waits also carry indices from task, operation, and resource IDs to their records. When waking readiness waits on resource release, resources with readiness waits whose release started are recorded so only waits for those resources are inspected.

- Every operation on a resource checks its state first; if released, it performs no operation and raises a runtime error (use of a released resource; "Use of released resources" in [Resource management](../01-spec/01-10-resources.md)). Because indices are never reused, use of released resources is never missed.
- Operations executed on worker threads lend the OS resource to the worker thread only for the duration of the operation and return it on completion. If another task operates on the same resource while lent, it waits until return and proceeds in call order.

[Decision] Combinations of task state ("Cancellation" in [Virtual machine](02-08-vm.md)) and resource state are handled as follows, with a test for each combination:

| Task × Resource | Handling |
|---|---|
| `Waiting(op)` × `Lent(op, no close request)` | On completion, return the resource to the table before delivering the result to the task |
| `Unwinding` × `Lent(op, close requested)` | Wait until returned, then release; reject new lends |
| `Waiting` / `Unwinding` × `Releasing` | Resume original processing upon release completion; never return a cancelled task to normal execution. [Provisional] `Http.Exchange` during the shutdown procedure is an exception: shut down the connection, transition to `Released`, and drop the release-completion wait |
| Operation wait × `Released` | Wake the waiter and handle as use of a released resource |
| `Done` × `Lent` | Can occur when the borrowing task and the task responsible for release differ; keep the operation record. A task whose own releases have not finished is not marked `Done` |

[Provisional] Resources bound by `with` are held as release frames on the task's frame stack ("Frame kinds" and "Resource release frames" in [Virtual machine](02-08-vm.md)) and released in reverse order on leaving `with`. Resources bound by binding statements (`bind`, `shadow`) do not push release frames. Handler continuation segments include any release frames pushed within those segments. Release frames are traversed to release resources at the following times ("Release timing and order" in [Resource management](../01-spec/01-10-resources.md)):

| Timing | What is released |
|---|---|
| Leaving `with` (including via `return` or `try`) | The resource in that `with`'s release frame |
| A handler clause finishes without calling `resume`, discarding the body's continuation | Resources in release frames inside the discarded continuation segment, from innermost outward |
| Cancelling a task | Resources in all release frames of that task, from innermost outward |
| Shutdown procedure ("Shutdown procedure" in [Virtual machine](02-08-vm.md)) | Resources in all release frames of all tasks, from innermost outward per task; order across tasks is unspecified |

[Provisional] Per-resource-type release processing is as follows:

- `File.Reader`: closes the file. `File.Writer`: flushes buffered writes and closes the file. A `Writer` in a failed state closes without flushing and reports the recorded write failure as a release failure ("File" in [IO modules](../03-interop/03-07-io-modules.md)).
- `Http.Listener`: deregisters from the event loop and closes the listener. Connections partway through reading a request and connections closing after writing a rejection response are also closed; if unread data remains, this can end with TCP RST ("Server connections and reading requests" in [Network modules](../03-interop/03-09-network.md)).
- `Http.Exchange`: if not a single byte of response has been sent, sends a status 500 response within a 3-second total timeout and closes the connection; also closes if the timeout expires or writing fails. If a response was partially written, shuts down and closes without sending the rest. During the shutdown procedure, does not send 500 and shuts down and closes without awaiting any already-started release ("Server" in [Network modules](../03-interop/03-09-network.md)). Failures are neither runtime errors nor reported, and are discarded.
- `TaskGroup`: on leaving `with`, awaits completion of all spawned tasks. During cancellation, cancels those tasks and waits for them to stop. During the shutdown procedure, does not await child tasks; child tasks also stop by the same shutdown procedure.

[Provisional] Blocking release operations (such as flushing `File.Writer`) run on worker threads and make the releasing task wait. During the shutdown procedure this is identical except for `Http.Exchange`, advancing other tasks' shutdown while waiting ("Shutdown procedure" in [Virtual machine](02-08-vm.md)). Release frames for resources currently being released or awaiting return before release are not popped until release completes, so original processing resumes on completion. `Http.Exchange` during the shutdown procedure is an exception: the connection is closed and the release frame is popped. Even if a normal release was already handed to a worker thread, ownership is shared so the VM can shut down the same connection; the resource is marked released and the release wait is removed, while the external-operation record is kept until completion and the worker thread's completion is received through the common path.

[Provisional] Release failures are handled as follows:

- When leaving `with`, during cancellation, or when a handler discards the body's continuation, if one release fails, release of remaining resources continues; all failures are collected and raised as a runtime error (resource release failure; "Release failure" in [Resource management](../01-spec/01-10-resources.md)).
- Failures during shutdown caused by a runtime error or resource exhaustion do not replace the prior runtime error and are appended to its report. Failures during shutdown caused by a test assertion failure are likewise appended to that test's failure report.
- Failures during shutdown caused by `Process.exit` or an interrupt request are reported to standard error without changing the exit status ("High-impact operations (first release)" in [Effects](../01-spec/01-07-effects.md)).
- Failures of releases initiated by `close` functions (`File.closeWriter`, `Http.closeListener`, etc.) are not runtime errors; the runtime returns the failure reason string to the `close` function, which returns it as `Result.Error` ([Resource management](../01-spec/01-10-resources.md)).
- When a task that called a `close` function is cancelled while waiting for release completion, for a resource not bound by `with`, the failure reason is discarded upon entering cancellation only if that task is the caller recorded in `release_starter`. Discarding happens when the cancelled task is selected, so another caller that retried `close` earlier can extract the reason. If the task was waiting on a release started by another task, the reason is kept. If it was waiting during the shutdown procedure, discarding does not run and the reason is dropped with the entry when execution ends (because user code does not run during the shutdown procedure, no later `close` receives it). For a resource bound by `with`, the reason remains in the resource-table entry; whichever party next requests release of that resource (a release frame or a `close` function) extracts it and handles it under its own rules. When a `with` release frame extracts it, it handles it according to the cause traversing that frame ("Release failure" in [Resource management](../01-spec/01-10-resources.md)).
- Reports include the resource type, open span, and failure reason, formatted per [Diagnostics engine](02-10-diagnostics.md).

[Provisional] Resources bound by binding statements and left unreleased are not released even during the shutdown procedure ([Resource management](../01-spec/01-10-resources.md)). When dropping per-run state at the end of a run, the runtime closes any OS resources remaining in the resource table. This is not language-level release: unflushed `File.Writer` contents are not flushed and failures are not reported. This prevents OS resources from leaking across repeated runs in the test runner.

[Decision] External operations can remain in flight after all tasks finish (such as a cancelled task's stdin read, or a cancelled operation still holding a binding-statement resource). Because `with`-bound resources have release frames that wait for return before releasing, remaining operations can hold only binding-statement resources or no resources. At run end, the runtime does not wait for remaining external operations to finish, because waiting could prevent a run from terminating on an unbounded read. When per-run state is dropped, external-operation records are dropped as well. When a worker thread later finishes with no receiver, any returned resource is dropped on the worker thread and its OS resource is closed; this is likewise not language-level release and reports no failure.

[Provisional] The call stack is held as data inside per-run state by the VM, and its size limit counts frames across all tasks and saved continuations combined ([Virtual machine](02-08-vm.md)).

[Decision] The first-release language implementation imposes no cap on heap usage; memory limits are delegated to the launcher (harness, `ulimit`, containers, etc.). Mistakes that create a huge value in one step are stopped by "Single-operation value size limits" below. When heap memory is exhausted, execution terminates outside the resource exhaustion procedure of [Evaluation semantics](../01-spec/01-08-evaluation.md), in one of two ways depending on where exhaustion occurs:

- When the language implementation's heap allocation fails: Rust's standard library default behavior prints a message to standard error and aborts the process ([handle_alloc_error](https://doc.rust-lang.org/std/alloc/fn.handle_alloc_error.html)). Because abort does not unwind, the panic boundary below does not run. The exit status is determined by the OS and not specified by the language implementation.
- When the OS runs out of memory before allocation fails (for example under Linux overcommit): process termination behavior has not been verified and is not specified by the language implementation.

In either case, contents remaining in output buffers can go unflushed and resources can go unreleased.

### Single-operation value size limits

[Decision] The language implementation limits the string size (in bytes) and list length produced by a single built-in function call. Built-in functions compute the result size before constructing the value and, if it exceeds the limit, halt via the resource exhaustion procedure in [Evaluation semantics](../01-spec/01-08-evaluation.md) without allocating the value.

[Provisional] The limit values are as follows, with no user-configurable override. `Bytes` uses the same limit as strings.

| Value | Limit |
|---|---|
| String, `Bytes` | 2^30 bytes (1,073,741,824 bytes, 1 GiB) |
| List | 2^24 elements (16,777,216 elements) |

[Provisional] Limits are checked on all built-in functions (including built-in operations) that construct a new `String`, `Bytes`, or `List` value, and on every `CONCAT` instruction. Exceeding a limit returns the "value too large" resource exhaustion kind ("Calling built-in functions" in [Virtual machine](02-08-vm.md)). Reports include the function attempting to construct the value, the computed result size, and the limit.

- Result size is computed from arguments before starting construction using overflow-checked Rust `i64` arithmetic (such as `checked_mul`—for example, `String.repeat(s: s, n: n)` checks whether `n` exceeds the limit divided by the byte length of `s`). Functions whose size requires scanning arguments, such as `String.replace`, count occurrences first and then compute the size.
- Operations reading unbounded input (`File.readText`, `File.readBytes`, `File.readLines`, `Console.readAll`, `Console.readAllLines`, `Console.readAllBytes`, `Process.run`, `Process.shell`, stdout/stderr of `Process.runAttached` under the output-capturing test runner, and response bodies of `Http.get`, `Http.send`, and `Http.sendIn`) read up to 1 byte past the limit and trigger resource exhaustion if exceeded. Operations returning lists of lines or directory entries (`File.readLines`, `Console.readAllLines`, `File.listDirectory`, `File.walk`) also check list length.
- Line-reading functions (`File.readLine`, `Console.readLine`) read up to the limit plus 2 bytes for line endings and check the limit against the content length excluding the line ending (trailing LF plus one immediately preceding CR if present, or trailing CR alone if no LF). Rationale: The produced value excludes the line ending.
- List-length overflow in operations listing lines or directory entries is also classified as input-reading resource exhaustion (`R0903` in [Diagnostics engine](02-10-diagnostics.md)). Rationale: To classify failures of unbounded external input reads under one rule.
- `File.readChunk(reader: reader, maximumBytes: maximumBytes)` reads up to the limit when `maximumBytes` exceeds the limit.
- Request bodies accepted by the HTTP server have a separate, smaller limit; requests exceeding it receive a status 413 response from the language implementation ([Network modules](../03-interop/03-09-network.md)). That limit is 16 MiB (16,777,216 bytes).
- `List.prepend` and `List.append` also check the result length (original length plus 1).
- Functions whose output never exceeds input size (`List.take`, `String.trim`, `Bytes.slice`, etc.) do not need to check, because their arguments are already within the limit.

Because every operation checks the limit, no `String`, `Bytes`, or `List` value exceeding the limit is ever constructed. This limit caps only a single operation's output; exhausting the heap by repeatedly constructing small values terminates per the preceding section.

Bridging ordinary values in the reference interpreter also uses mapping tables only inside a non-collecting region. In-flight heap values are kept in that region's work queue and tables, while opaque objects spanning regions are held in `RootStack` roots. Mapping tables are not carried across collection and are re-read from roots on the next call. Bidirectional sharing and boundaries with the interpreter's own store are specified in [Virtual machine](02-08-vm.md#reference-interpreter).

### Physical buffers of builders

[Decision] Physical buffers of local builders are private `StringBuilderData { buffer: String }`, `BytesBuilderData { buffer: Vec<u8> }`, and `ListBuilderData { buffer: Vec<Slot> }` stored inside existing `ObjKind::Host`. Internal heap entry points provide `new`, `append`, `appendAll`, `copy`, and length queries. Language execution calls this `Host` via dedicated core and builder instructions. Rooting, liveness, continuation/task retention, and destruction of dedicated `Slot`s are managed by the VM.

Logical length is bytes for `String` and `Bytes`, and elements for `List`, with the same limits as the preceding section. An empty buffer has capacity 0; the first request asks for 64 bytes for `String`/`Bytes` and 8 elements for `List`. Subsequent requests generally ask for at least the needed length and double the current capacity, clamped to the logical limit. Actual allocated capacity is not guaranteed to match the requested value.

[Decision] Appending proceeds in order: scan added length, check required length, logical limit, `usize` conversion, capacity doubling, and multiplication by element size using checked arithmetic, reserve via `try_reserve`-family methods, and write the payload. Uncomputable sizes and logical-limit overflows halt before reservation with `ValueTooLarge` (`R0902`). Reservation failure when logical length fits halts with `AllocationFailed { function, requested_bytes }` (`R0907`), where `requested_bytes` is the buffer capacity in bytes requested by this operation, not process-wide memory usage. Content and length are not modified on failure; capacity-only growth on a successful reservation is allowed.

Scanning added length for `String` reads the byte length from the header of immutable strings after checking kind and generation, and copying uses the existing string-reading entry point. Rationale: Avoids repeatedly scanning UTF-8 of shared fragments during added-length computation.

Mutating `Host` goes through the borrowing, write-barrier, and capacity-recounting entry point shared with `host_mut`. Private closures that read immutable inputs also receive `ValueCtx`, which has no ability to borrow or mutate `Host`. Writing to `List` goes through the closure's `SlotOps::new_slot`, and `Trace` visits every `Slot`. `heap_bytes` returns owned actual capacity for `String`/`Bytes`, and the checked product of actual capacity and `size_of::<Slot>()` for `List`; element objects are not double-counted, and the `Host` header and `Box` are counted by the existing allocator.

[Decision] `copy` does not mutate the source buffer, and also performs fallible reservation first for `String`/`Bytes` temporary buffers and `List` input `Slot` arrays. Strings pass through the existing string-allocation entry point, `Bytes` uses the verified-length allocation entry point, and `List` builds an ordinary persistent vector without sharing the mutable `Slot` array. Temporary `Slot`s are released on both success and failure. Operations complete inside a `NoGc` region, and values crossing safepoints are held by the caller in existing roots. Existing immutable object and heap header allocations are not treated as recoverable, nor is resilience against OS forced termination, or OOM tolerance of stop reporting or unwinding itself, guaranteed.

### Output buffering

[Decision] Default `Log` output also sends each formatted record with its newline intact to the same `Stream::Stderr` buffer. `withTextLogger` calls ordinary `Console.writeErrorLine`. No dedicated thread or global logger is added, sharing the unflushed-byte wait limit, flush completion, interruption, exit flushing, and `R0202` reporting. Values being formatted are read inside a non-collecting region, and waits receive an owned output byte sequence without passing bare heap values to output threads.

[Provisional] Writes to standard output and standard error (`Console.write`, `Console.writeLine`, `Console.writeError`, `Console.writeErrorLine`) append to their respective buffers on the VM thread. Because a single write call's string is appended all at once, it is not interleaved with output from other tasks ([Concurrency](../01-spec/01-11-concurrency.md)). Buffer contents appear in output in call order; ordering between the two streams is not guaranteed ([Effects](../01-spec/01-07-effects.md)).

[Provisional] Buffer output destinations are installed into per-run state when a run starts: the language implementation process's stdout and stderr for CLI `run`, and in-memory capturing destinations for test-runner runs so output is included in run results ([Script execution and embedding](02-11-embedding.md)). In-memory capturing destinations go through the same flush and completion procedure.

[Decision] Flushing buffer contents to output destinations is performed by one writer thread each for standard output and standard error. If a writer thread cannot be spawned, execution halts with an internal error before calling `main` ("Program execution flow" below). Flush trigger points are divided into fire-and-forget flush requests and points that wait for completion of prior output flushes:

| Kind | Trigger point | Action |
|---|---|---|
| Request only | After a write function appends to a buffer and the buffer reaches 64 KiB (65,536 bytes) or more | Request flushing that buffer and continue VM execution |
| Request only | Before blocking on the event loop when no runnable tasks remain | Request flushing both buffers |
| Request only | When the output destination is a terminal and a write includes a newline | Request flushing that buffer |
| Request only | When a task exhausts its per-turn budget and switches to another task | If either buffer has output, request flushing both buffers; performed on the budget-exhaustion slow path without adding work to per-instruction or per-call paths |
| Wait for completion | Before reading standard input, and before `Process.runAttached` launches a command | Wait for completion of output flushes up to that point (stdout then stderr) before starting the read or launch |
| Wait for completion | At the end of the shutdown procedure and before ending the program (step 4 of "Program execution flow" below, including before reporting an internal error at the panic boundary) | Complete the final flush and failure check for stdout then stderr |

While waiting for completion, the VM continues processing events and checking the interrupt request flag. Waiting covers only output appended up to that point, not output appended later by other tasks. Terminal detection is specified in the values table below.

[Decision] Unflushed volume is counted as the sum of the buffer, the writer thread's queue, and bytes currently being flushed. Letting `N` be the unflushed volume, `n` the write size, and `B` the limit, writes are accepted as follows:

- If `N + n ≤ B`, append to the buffer.
- If `n > B` (a single write larger than the limit), append only when `N = 0`.
- Otherwise, request flushing the buffer and put the writing task into an output wait. Once space opens, waiting writes are accepted in call order under the same rules. While any write is waiting, later writes wait behind it without overtaking.

Accepted output is not revoked if the writing task is cancelled. A write from a task cancelled while waiting was not accepted and is not appended. The value of limit `B` is specified in the table below.

[Provisional] Output buffer parameters are as follows:

| Item | Value | Rationale |
|---|---|---|
| Detecting whether destination is a terminal | Checked once per destination at run start using Rust standard library `std::io::IsTerminal`; in-memory capturing destinations are treated as non-terminals | Available in the standard library without adding dependency crates |
| Unflushed-byte limit `B` | 1 MiB (1,048,576 bytes) per stream | 16 times the flush-request threshold (64 KiB), keeping the VM from blocking immediately even on slow sinks |

[Decision] Write failures are detected when flushing, not when the write function is called, and at latest during the final flush before program exit. Rationale: Flushing on every write would add system calls and slow down line-heavy scripts, and write failures are limited to cases such as a pipe whose reader has already closed.

[Provisional] Write failures are handled as follows:

- The writer thread records the failure in the per-stream write-failure record. Subsequent writes to that stream are discarded without buffering, and failed output is never retried. On failure, capacity waits and completion waits for that stream are released. Failure recording and notification do not depend on the lifetime of the writing task.
- Writer-thread execution is also wrapped in `catch_unwind`. If a panic occurs, the panic record is stored in that stream's record as an internal error, capacity and completion waits are released, and the thread exits. When the VM thread sees this while reading the failure record, it enters "Panic boundary" handling below.
- The VM thread reads the failure record inside write functions, on flush requests, and during completion waits. If a failure is recorded, the handler-table function returns the write-failure runtime error kind. This runtime error carries no source location or call trace ("Recording runtime error information" in [Virtual machine](02-08-vm.md)). Evaluation and externally acting operations performed before detection are not rolled back.
- Reporting failures during the final flush before exit is specified in "Program execution flow" below.

[Provisional] On Unix-like OSes, Rust's standard library ignores `SIGPIPE` before `main`, turning writes to a pipe whose reader has closed into `ErrorKind::BrokenPipe` errors ([on-broken-pipe](https://doc.rust-lang.org/beta/unstable-book/compiler-flags/on-broken-pipe.html)). The language implementation leaves this default unchanged so closed pipe readers can be handled as write-failure runtime errors.

[Provisional] Reports written to standard error by the language implementation (`main`'s `Result.Error` string, warnings and checking diagnostics, and reports of runtime errors, resource exhaustion, release failures, and internal errors) bypass the buffer and are written directly to standard error after waiting for the final output flush to complete. In test-runner runs, they are returned as part of the run result rather than written to standard error. If writing a report itself fails, that failure is not reported and only the specified exit status is returned.

### Interrupt requests

[Decision] CLI `run` and `test` set a single process-wide interrupt request flag on receiving `SIGINT` or `SIGTERM`. The flag is implemented with an existing signal-registration crate and an atomic boolean. The interrupt request flag is an exception to the rule against global mutable state: only the signal-registration mechanism writes it, and only VM execution boundaries, the runtime once at run end, the test runner before starting each file and test, and the watchdog thread from the first external call until run end read it.

[Provisional] Per-run state holds an interrupt-request reader. In the CLI, this reader reads the process-wide interrupt request flag.

[Decision] The VM checks the interrupt request flag at task switch points, wait points for externally acting operations, and before calling external functions. If set, it starts "Shutdown procedure" in [Virtual machine](02-08-vm.md) as an interrupt request and exits with exit status 130. Release failures are reported without changing the exit status. Receiving a second interrupt request during release exits immediately via the OS default behavior without waiting for releases.

[Decision] After `main` (or a test function in `test`) finishes with a value and the final output flush completes, the runtime reads the interrupt request flag once more. If set, without starting the shutdown procedure, it records termination as an interrupt request and exits with exit status 130. Even if `Result.Error` was returned, its string is not reported, while flush-failure reports are retained. Terminations already caused by runtime error, resource exhaustion, internal error, `Process.exit`, or test assertion failure are not overwritten.

Rationale: Ensures the flag is reflected in the exit status even when execution finishes with a value after a long pure built-in function without hitting another call boundary, or when an interrupt request arrives while awaiting the final flush. Once finished with a value, all tasks have finished and no frames or resources remain to unwind or release. If execution has already stopped, the stop cause is not replaced by a later event.

[Provisional] To exit the wait and check the flag when an interrupt request arrives while waiting on the event loop, an interrupt request wakes the event loop. After receiving the first request, signal registration is restored so a second request triggers the OS default behavior.

[Provisional] Signal registration uses `signal-hook` 0.4.5 and `signal-hook-mio` 0.3.0 to wait for signals from the `mio` event loop (both licensed `MIT OR Apache-2.0`; versions are pinned in `Cargo.toml` and `Cargo.lock`, and licenses were verified in each crate's `Cargo.toml` `license` field). Because the first release supports only macOS and Linux, the two crates only need to support Unix-like OS signal registration.

### Executing external functions

[Decision] Configuration and limit fields for external functions are crate-internal; external Rust code is allowed only to construct default values and read limits. CLI overrides are applied through range-checking argument parsing. Rationale: Prevents any path from supplying unchecked limits from outside.

[Decision] `external::call` is the shared entry point for both the VM and the reference interpreter. `ExternalSession` holds the Wasmtime `Engine`, compiled component tables separated for primary source and adapters, and the interrupt watchdog. Ordinary tests, multi-entry tests, and doc examples within one `test` invocation share the same owner, while a lone `run` invocation has its own owner. Per-run `ExternalRuntime` holds a reference to that owner, a `Linker` with nothing registered for primary guests, a `Linker` registering only the adapter's internal reporting function, `Store`, `Instance`, external handles, deferred destruction queue, limits, and run ID. The engine and watchdog are created on the first `EXT`, and a component is compiled via `Component::from_binary` on the first call for a given key within the owner. Key bytes/hash/Engine and adapter conditions are specified in "Execution" in [External functions](../03-interop/03-10-external-functions.md#execution). Checking and execution use the same settings and loaded bytes, and a runtime compilation failure is an internal error. Rationale: Avoids adding compilation cost to runs or tests that never call external functions.

[Decision] Calls that do not pass or return external types create a fresh `Store` and instance per call. They set fuel to the configured limit (default 10^10), set the epoch deadline to 1 from current, attach the memory limiter, instantiate the import-free component, and synchronously invoke the exported function. Because `Func::call` and `TypedFunc::call` in Wasmtime 49.0.4 also execute post-return, it is not called additionally (source: `call` in [Wasmtime 49.0.4 Func](https://github.com/bytecodealliance/wasmtime/blob/v49.0.4/crates/wasmtime/src/runtime/component/func.rs) and `call` in [TypedFunc](https://github.com/bytecodealliance/wasmtime/blob/v49.0.4/crates/wasmtime/src/runtime/component/func/typed.rs)). The instance is dropped once result conversion finishes, leaving no state for the next call.

[Decision] Functions passing or returning external types create one `Store` and instance per run and per component on the first call, retaining state. Fuel, hostcall fuel, and epoch deadline are reset before each call. Initial instantiation is charged to the first call's budget. Linear memory is bounded over the entire lifetime of the `Store` with a default limit of 64 MiB. If a call fails, that state is discarded. Rationale: External-type values belong to the instance that created them, and a failed `Store`'s state is not reused.

[Decision] External-type values are created via `alloc_opaque` holding the component, external type, object index, and a reference to a deferred destruction queue holding only indices. The object table lives in the external-function runtime. Collection only pushes indices onto the queue, and `resource_drop` frees them before the next call. The value's accounted size includes the guest linear-memory growth during the call that returned it; if multiple values are returned, the entire growth is attributed to the first converted value and 0 to the rest. While the guest reuses freed regions, growth is 0. Peak heap statistics include part of guest memory. Rationale: Reflects guest memory growth in collection triggers so loops that allocate and discard only external values still drain the deferred destruction queue.

[Decision] Total linear memory per call (or `Store` lifetime for stateful instances) defaults to 64 MiB, a single function table is limited to 10,000 elements, and core instances, memories, and tables are each limited to 16 per `Store`. `ResourceLimiter` adds each memory's growth `desired - current` to the `Store` total and checks it. Exceeding the memory total or table element limit returns a dedicated Rust error type for each. A `memory.grow` exceeding the memory's own `maximum` is rejected before the total check and returns -1 per Wasm rules. If an approved allocation subsequently fails, the total is left over-counted rather than rolled back. Rationale: Enforces a call-wide cap even on components with multiple instances or memories.

[Decision] Live component handles are counted as a resource separate from core instance counts and table element counts, capped at 100,000 per `Store`. When creating a `Store` shared across all paths, a dedicated constant of the language implementation is passed to `Store::set_max_component_handles`. On the stateful path, the live count is not reset per call, and handles freed via `resource.drop` can be reused. Rationale: Because component handles use a host-side table, linear memory and core table limits alone cannot bound their growth. Passing the same 100,000 as Wasmtime 49.0.4's default via an explicit constant avoids relying on default changes; 49.0.2 used in 0.0.11 lacked this limit, so guests holding more than 100,000 live component handles simultaneously now stop with `R0906` (source: [Store component handle limit in Wasmtime 49.0.4](https://github.com/bytecodealliance/wasmtime/blob/v49.0.4/crates/wasmtime/src/runtime/component/store.rs) and [49.0.2 implementation](https://github.com/bytecodealliance/wasmtime/blob/v49.0.2/crates/wasmtime/src/runtime/component/store.rs)).

[Decision] The call path is chosen during verification: functions involving external types use the stateful dynamic path, existing typed-compatible shapes use the typed fast path, and other supported values use the adapter path. Only when code generation, `memory32` layout, or estimated core instance count reaches a limit does dispatch fall back to the dynamic path before calling. Execution failures never retry on another path. Exact type coverage and sharing keys are specified in "Execution" in [External functions](../03-interop/03-10-external-functions.md#execution).

[Decision] Adapters are synthesized per primary-guest function, sharing only declarations matching in bytes, export, WIT shape, construction-size table, and format version; distinct functions are not merged into one synthesis. Language tag numbers live in per-declaration tables and are excluded from the sharing key. Even for the same WIT shape, `Bytes` vs `List[Byte]` or single `Pair` vs multiple constructor fields differ in construction size and are not shared. Compiled `Component`s are held with the `Engine` by the preparation owner, while instances and `Store`s are freshly created per call. Rationale: Prevents instance-count growth as declarations grow, and prevents pure guest state or unfreed adapter allocations from persisting to the next call.

[Decision] Adapters are called via a fixed `TypedFunc<(&[u8],), (Vec<u8>,)>`. Arguments are packed into version 1 transfer format, the primary function's lowering is called once, and results are copied to adapter memory and repacked into transfer format. Because the Component Model and outer `call` perform post-return, post-return is not called manually. Adapters target only import-free primary guests, wiring internal `adapter-fail` only to the synthesized outer layer. Language values are never stored in the `Store` or compiled-code tables.

[Decision] The value-transfer budget defaults to 256 MiB each for arguments and return values. Adapters count the full transfer byte-sequence length including headers, padding, and referenced data; the typed path counts actual numbers and byte sequences; dynamic and stateful dynamic paths count `Val` elements and name sequences. `map` counts entries even if later deduplicated; `flags` counts selected item names on the dynamic path and bit sequences on the adapter path. Exact per-path accounting is specified in the table in "Execution" in [External functions](../03-interop/03-10-external-functions.md#execution). Rationale: Because typed and adapter paths do not materialize per-element `Val`s, the required representation size for the same logical value depends on the path.

[Decision] Adapters also enforce a construction budget separately for arguments and results, using the same `--wasm-transfer` limit. Each value occurrence is counted as 16 bytes plus `String`/`Bytes` payload, excluding ABI-only roots and intermediate tuples. Individual bytes of `Bytes` are excluded from value occurrences, while each element of `List[Byte]` and each constructor field is included. Full un-deduplicated `map` sizes and zero-sized ABI elements are counted as well. Generated code checks before adding, and the host validates the entire transfer buffer before constructing language values. Lists and maps are traversed by cursor without building an element-count `Vec<Value>` or intermediate `List[Pair]`. Rationale: Bounds inputs that construct huge numbers of language values from small ABI payloads.

[Decision] Arguments are validated and prepared before lazy runtime compilation, `Store` creation, instantiation, and draining the deferred destruction queue. Compilation during checking is a separate stage when argument values do not yet exist. On the typed fast path, `String`/`Bytes` are borrowed from a non-collecting region, and lists check budget by length before packing into `Vec<u8>`, `Vec<i64>`, or `Vec<f64>`. For return values, `Store::set_hostcall_fuel` is set to the value-transfer budget so Wasmtime meters lifting in flight; because an adapter return value is `list<u8>`, the full byte-sequence length counts against this budget. Rationale: Reports argument errors before `start` failures.

Transfer and construction budgets are not a process-wide memory cap covering the engine, work queues, heap nodes, and allocators. Argument and result representations can coexist. Adapter linear memory, instances, and tables count toward existing `Store` limits, and scanning/copying instructions are subject to the same fuel and epoch interruption as the primary guest. Adapter copying can use roughly 3–4 times the transfer volume in memory, so values that passed on legacy paths can reach the default 64 MiB; the default is not raised automatically, and `R0905` notes that adapter memory is included. `realloc` checks alignment, bounds, addition, and `memory.grow` results, reporting failure via the internal reporting function.

[Decision] Typed return lists check the element-count limit first and construct leaves 32 elements at a time without allocating an intermediate full-length `Vec<Value>`, using only a 32-element scratch buffer and a list of leaf references during conversion. Rationale: Materializing a full language-value vector alongside the typed vector would hold two representations of the same values until copied into leaves.

Sources: Wasmtime 49.0.4 [typed lifting](https://github.com/bytecodealliance/wasmtime/blob/v49.0.4/crates/wasmtime/src/runtime/component/func/typed.rs), [dynamic value lifting](https://github.com/bytecodealliance/wasmtime/blob/v49.0.4/crates/wasmtime/src/runtime/component/values.rs), [hostcall fuel setting](https://github.com/bytecodealliance/wasmtime/blob/v49.0.4/crates/wasmtime/src/runtime/component/store.rs), and [limiter](https://github.com/bytecodealliance/wasmtime/blob/v49.0.4/crates/wasmtime/src/runtime/limits.rs).

[Decision] The fuel limit is independent of elapsed wall-clock time, with no real-time deadline. Rationale: On 2026-10-13, passing 3,000 `"a"` characters and 3,000 `"b"` characters to test Fuzzy produced distance 3,000 and consumed 549,697,585 fuel, measured via `Store::get_fuel` including argument conversion and post-return under Wasmtime 49.0.2 with shared engine settings and per-call instances; the default 10^10 provides roughly 18.2× headroom over that run.

[Decision] Only when a shared interrupt request flag is present does the preparation owner spawn one watchdog thread. From the first external call until the last owner is dropped, it reads the flag every 10 ms and calls `Engine::increment_epoch` if set. Normally the epoch is never incremented so results do not vary with wall-clock time. Each `Store` has a deadline set; when the last `ExternalSession` is dropped, a stop flag is set, the wait is woken, and the thread is joined. In `test`, the watchdog stays alive across per-run `ExternalRuntime` lifetimes, and no further tests start after an interrupt. `NoInterrupt` and the reference interpreter spawn no thread. An interrupt before calling an external function or a Wasm `Trap::Interrupt` returns to the VM's interrupt-shutdown path without completing the instruction. `Task.withTimeout` cannot process expiration during this synchronous call.

[Decision] `Trap::OutOfFuel` is reported as `R0904`; dedicated memory-limit errors and value-transfer budget overflows as `R0905`; table-element, core instance/memory/table count, and component handle limit errors as `R0906`; and other primary-guest `Trap`s, component ABI violations, and primary-guest instantiation failures other than resource limits as `R0601`. Mismatches between the language implementation's own conversion tables and values, compilation failures of verified components, missing verified exports, generated-code validation failures, adapter format mismatches, and adapter instantiation failures not caused by guest traps or resource limits are internal errors. Adapter internal report codes 1–4 map to transfer/construction `R0905`, 5 to value-size `R0902`, 6 to `realloc` out-of-memory `R0905`, and 7 or unknown codes to internal errors. Classification uses dedicated Rust error types and never re-invokes the guest after failure, preserving classification even when trap messages differ across paths. Rationale: Surfaces invalid strings, characters, discriminants, or pointers returned by guests to users as component failures.

Because Wasmtime 49.0.4's value-transfer budget exhaustion type `HostcallFuelExhausted` is private, it is classified as `R0905` only when the error cause's `Display` matches that version's exact wording (source: [`HostcallFuelExhausted` in options.rs](https://github.com/bytecodealliance/wasmtime/blob/v49.0.4/crates/wasmtime/src/runtime/component/func/options.rs)). Because core instance/memory/table count limit overflows also lack a public Rust error type, they are classified as `R0906` by matching that version's cause message prefix and required count (source: [`bump_resource_counts` in store.rs](https://github.com/bytecodealliance/wasmtime/blob/v49.0.4/crates/wasmtime/src/runtime/store.rs)).

Component handle limit overflow is classified as `R0906` only when the cause's `Display` exactly matches `cannot allocate another handle: store handle limit exceeded`. Because the required count cannot be obtained, a dedicated resource error stores the function name, component, and limit, presenting the limit and overflow without a required count (source: [`HandleTable::insert` in the same version](https://github.com/bytecodealliance/wasmtime/blob/v49.0.4/crates/wasmtime/src/runtime/vm/component/handle_table.rs)). Interruption, fuel, and dedicated memory/table limiter types are checked first, and component handle overflow takes priority over adapter internal reports. The guest is never re-invoked for diagnostics after failure. Whenever the dependency is updated, tests for actual lifting budget overflow, instantiation exceeding count limits, and component handle boundaries and post-drop reuse verify these classifications.

Before constructing language values from return values, the 2^30-byte limit for strings and `Bytes` and 2^24-element limit for lists are checked, placing the external function's qualified name into `R0902` on overflow (the value-transfer budget can cap earlier). Conversion uses an explicit work queue, and strings pass through the UTF-8-verifying API.

[Decision] The Wasm stack limit is 512 KiB. The VM and reference interpreter do not nest Rust calls for language calls, leaving the host stack this call needs. Wasm recursion exceeding the limit is handled as a stack trap. Wasmtime's default signal handler is registered, and Wasmtime sets up `sigaltstack` on threads entering Wasm. Interactions with process-wide state and Rust stack-overflow detection are specified in "Rust crates used" in [Library structure](../03-interop/03-01-library-structure.md).

[Decision] CLI `run` and `test` pass `--wasm-memory`, `--wasm-fuel`, and `--wasm-transfer` from per-run VM state to the external-function runtime. The same values apply across dynamic, typed fast path, adapter, and stateful paths and across each run in `test`. Public `RunEnv` and `VmConfig` are unchanged, and the reference interpreter and public embedding API use default values. Rationale: Applies user-specified limits uniformly regardless of call path.

[Decision] `--wasm-stats` aggregation is created per CLI invocation and shared across VMs in `test`, holding no language values. Fuel is computed from Wasmtime's remaining fuel, and linear memory from the limiter's total growth. Arguments reuse existing budget-check counts, while typed and dynamic return values are counted with an explicit work queue only when stats are requested. Adapter transfer and construction checks run regardless of stats, adding the sum of argument and result construction bytes to `construction_bytes` only when stats are requested; typed and dynamic calls are not counted as uncounted construction attempts. `routes` records per-path attempt counts, and `fallback_reasons` records reasons for pre-execution fallback to the dynamic path. Report fields and uncounted handling on failure are specified in "Execution" in [External functions](../03-interop/03-10-external-functions.md#execution). Rationale: Avoids imposing extra value traversal or stats allocation on calls when stats are not requested.

### Runtime actions during the shutdown procedure

[Provisional] The procedure for stopping execution on a runtime error, resource exhaustion, `Process.exit`, interrupt request, or test assertion failure ("Test execution" in [Script execution and embedding](02-11-embedding.md)) is specified in "Shutdown procedure" in [Virtual machine](02-08-vm.md). The runtime performs the following parts of that procedure ("Stopping on runtime errors" in [Evaluation semantics](../01-spec/01-08-evaluation.md); "Failure and shutdown" in [Concurrency](../01-spec/01-11-concurrency.md); "High-impact operations (first release)" in [Effects](../01-spec/01-07-effects.md)):

1. Record the stop reason in the termination record.
2. Remove operations already waiting before shutdown from the wait table, and deregister timers and listeners. Invalidate requests not yet handed to external operations without calling their built-in functions ("IO executor" above). For operations already running on worker threads, as in cancellation, keep their external-operation records, returning any returned resource to the table on completion and discarding the result.
3. When the VM traverses release frames to release resources, perform per-resource-type release processing ("Resource tracking" above).
4. Once the VM returns its termination result, wait for completion of the final output flush and proceed to step 5 of "Program execution flow" below.

Because no language functions are called during the shutdown procedure, no additional runtime errors or `Process.exit` calls occur. Release failures do not replace the stop reason.

### Panic boundary

[Decision] The language implementation is built with unwinding panics, and the IO executor wraps overall VM execution in `catch_unwind`. Because the event loop and HTTP server layer run on the VM thread, they sit inside this boundary. `catch_unwind` catches only unwinding panics, not aborts such as heap allocation failures ([catch_unwind](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html)).

[Provisional] When a Rust panic occurs inside a built-in function, handler-table function, worker thread, or writer thread (an internal error), it is reported as an internal error rather than a runtime error. Output flush completion is awaited before reporting, but resources are not released. The internal error report is written directly to standard error, and execution exits with exit status 3. Report format is specified in [Diagnostics engine](02-10-diagnostics.md).

Built-in functions and handler-table functions never use panics to represent language-specified failures (division by zero, IO failures, etc.), returning a runtime error kind or `Result.Error` value instead.

[Provisional] Rust's panic hook runs before `catch_unwind` catches the panic, and the default hook writes a message to standard error ([set_hook](https://doc.rust-lang.org/std/panic/fn.set_hook.html)). With the default hook, a message not in diagnostic format would appear before buffered output. Programs using the language implementation (such as the CLI) therefore install the language implementation's hook once right after startup, before spawning threads. That hook writes nothing to standard error, instead recording the panic payload, source location, and backtrace in thread-local storage of the panicking thread. After catching the panic, the panic boundary retrieves this record for reporting; worker-thread boundaries forward the retrieved record to the VM thread. Because the hook is process-wide, it is not reinstalled per run.

[Provisional] The CLI also wraps every checking stage (from loading through code generation) and the bodies of `skill`, `test`, and `fmt` (file collection, file I/O, and result display) in `catch_unwind`, likewise reporting caught panics as internal errors and exiting with exit status 3 ("Reporting internal errors and implementation limits" in [Diagnostics engine](02-10-diagnostics.md)). Panics caught at the CLI outer boundary or in `skill`, `test`, or `fmt` bodies are reported as main-thread panics. Because suppressing hook output and report ordering cannot be verified by tests calling the language implementation's API, tests launching the CLI as a separate process verify standard error output ([Compiler testing strategy](../07-quality/07-03-compiler-testing.md)).

### Program execution flow

[Provisional] After receiving a compiled program, `run` proceeds in the following order ("Program entry point" in [Effects](../01-spec/01-07-effects.md)):

1. Validate command-line arguments. If any argument is not valid UTF-8, emit a diagnostic indicating that argument's position and exit with exit status 1 without calling `main`.
2. Create per-run state, installing production components, execution inputs, output destinations, and the interrupt-request reader, recording the clock origin, and seeding the hidden random generator. If OS randomness cannot be obtained, the event loop cannot be created, or writer threads cannot be spawned, exit with exit status 3 as an internal error without calling `main`. The seed is obtained from the OS before creating threads or the event loop.
3. Run the `main` call as the initial task via the IO executor until all tasks finish or the shutdown procedure completes.
4. Perform the final flush of output buffers—standard output then standard error—and wait for completion ("Output buffering" above). After a shutdown procedure, step 4 of "Runtime actions during the shutdown procedure" above serves as this flush. After recording any flush failures, if `main` finished with a value and no internal error occurred, read the interrupt request flag once; if set, record termination as an interrupt request without starting the shutdown procedure ("Interrupt requests" above).
5. Depending on the termination outcome after step 4, write the following report directly to standard error and exit with the following exit status. If termination was turned into an interrupt request after finishing with a value, do not report the `Result.Error` string.

| Outcome | Report | Exit status |
|---|---|---|
| `main` returned `()` or `Result.Ok(())` | None | 0 |
| `main` returned `Result.Error(msg)` | `msg` and a newline | 1 |
| Stopped by runtime error | Runtime error report, with any release failures during shutdown appended as notes ([Evaluation semantics](../01-spec/01-08-evaluation.md)) | 1 |
| Stopped by resource exhaustion | Resource exhaustion report, with any release failures during shutdown appended as notes | 1 |
| Stopped by `Process.exit(code)` | Report of any release failures during shutdown | `code` |
| Stopped by interrupt request, or interrupt request flag observed after finishing with a value | Report of any release failures during shutdown | 130 |
| Internal error (Rust panic caught at panic boundary, setup failure in step 2, or consecutive event-loop wait failures) | Internal error report ("Panic boundary" above) | 3 |

By structured concurrency ("Tasks" in [Concurrency](../01-spec/01-11-concurrency.md)), no unfinished tasks remain once the `main` call returns.

If the flush in step 4 fails, handling depends on the outcome after reflecting the interrupt request flag:

- If `main` returned `()` or `Result.Ok(())`, write a write-failure runtime error report and exit with exit status 1.
- If `main` returned `Result.Error(msg)`, write `msg` and a newline followed by a write-failure runtime error report, and exit with exit status 1.
- If stopped by a runtime error or resource exhaustion, append the flush failure as a note to the prior report and exit with exit status 1.
- If stopped by `Process.exit` or an interrupt request, report the flush failure and keep the exit status from the table above. When the interrupt request flag was observed after finishing with a value, keep the flush-failure report and exit with exit status 130. As with release failures, flush failures never change the stop reason.
- If stopped by an internal error, write only the internal error report and exit with exit status 3.

The format of reports written to standard error is specified in [Diagnostics engine](02-10-diagnostics.md). Exit status values match "Exit status" in [CLI](../06-tooling/06-01-cli.md). In test-runner runs, step 5 does not terminate the process with the exit status, instead returning the outcome and exit status as part of the run result ([Script execution and embedding](02-11-embedding.md)).

