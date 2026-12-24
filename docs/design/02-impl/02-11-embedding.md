# Script execution and embedding

## Purpose and scope

The lifecycle of script execution: separating compiled programs from per-run state (handler tables, diagnostics, resource tracking, etc.), execution-environment inputs, returning results, interrupt requests, and cleanup. This chapter distinguishes the scope of state retained across a single CLI run versus repeated runs in the test runner, and specifies which parts of interruption and resource limits are implemented by the language implementation versus delegated to a harness. Language-observable entry points are covered in [Evaluation semantics](../01-spec/01-08-evaluation.md), release rules on interruption in [Resource management](../01-spec/01-10-resources.md), and exit codes and standard IO in [CLI](../06-tooling/06-01-cli.md).

This chapter specifies the scope of the first release ([Roadmap](../00-overview/00-03-roadmap.md)). In the first release, scripts are executed via CLI `run` (including execution omitting `run` and shebang execution) and test execution via CLI `test`. Execution in server mode, a REPL, executables with embedded scripts, and a Rust library API for invoking the language implementation are not included in the first release.

## Background

A compiled program can be shared across runs, while state that mutates during execution is separated per run. The contents of per-run state and the handling of execution flow, the shutdown procedure, and interrupt requests are specified in [Pipeline](02-01-pipeline.md), [Virtual machine](02-08-vm.md), and [Runtime](02-09-runtime.md). Command-line forms and options are specified in [CLI](../06-tooling/06-01-cli.md), and writing tests and reporting results in [User program testing](../06-tooling/06-04-test-runner.md).

## Specification

### Separating state

[Provisional] State involved in script execution is separated into the following four kinds:

| State | Contents | When created | Sharing |
|---|---|---|---|
| Checking state | Source table (starting file, modules reached via `import`, loaded standard library source), node ID and binding ID counters, name-resolution and type-checking tables, diagnostic list | Per check | Not shared |
| Compiled program | "Compiled program" in [Bytecode and code generation](02-07-bytecode.md), including descriptions of top-level constant values | Per code generation of a checked program | May be shared across multiple runs and threads |
| External-execution preparation | Lazily initialized `Engine`, table of normal and generated-adapter `Component`s, thread watching for launch-wide interrupts | On first external call | Shared across ordinary tests, multiple entry points, and doc examples in a single `test` launch; a lone `run` invocation has a dedicated owner |
| Per-run state | "Per-run state" in [Runtime](02-09-runtime.md) (tasks and call stacks, handler table, event loop, resource table, output destinations and output buffers, execution inputs, runtime error information, etc.) | Per run | Not shared |

[Provisional] In the first release, only constants can be placed at top level, and constant values are determined before program execution. Descriptions of constant values live in the compiled program, and language values are constructed from those descriptions during execution ("Compiled program and per-run state" in [Pipeline](02-01-pipeline.md)). Because mutable cells and resources can only be created during execution, no module state carries over between runs.

[Decision] Workspace crates expose production items required only by cross-crate tests or internal tooling as `#[doc(hidden)] pub` (and gate test-only hooks behind the `test-hooks` feature). `#[doc(hidden)] pub` items are internal to the workspace and are excluded from any public embedding API. Rationale: Keeps cross-crate tests working without committing internal representations to an external Rust API.

### Starting files and program loading

[Decision] When a directory is given to `run` or `check`, `main.bnt` in that directory is the starting file; when a file is given, that file is the starting file. The root directory is the given directory for a project entry, or the parent of the specified file for a single-file entry. Only a project entry reads `package.bnt` directly under the root directory as its settings file; a single-file entry does not read an adjacent settings file. Parent directories are not searched ([Packages](../06-tooling/06-09-packages.md)). When a directory is given to `test`, each `.bnt` file under it is a starting file and the given directory is the root directory, excluding `package.bnt` and everything under any subdirectory below the given directory that directly contains a `package.bnt` ("Test execution" in [User program testing](../06-tooling/06-04-test-runner.md)).

[Decision] `benitoite [options] <script-path> [script-args...]` has the same meaning as `benitoite run`. Shebang execution launches the language implementation in this form per the OS's handling of the shebang line and is identical to a single CLI `run` ("Execution omitting `run` and shebang (first release)" in [CLI](../06-tooling/06-01-cli.md)). Lexical analysis skips a shebang line ("Shebang lines (first release)" in [Lexical structure](../01-spec/01-01-lexical.md)).

[Decision] The loading stage starts from the starting file and follows files referenced by `import`. Files under the root directory not reachable via `import` are not loaded. Name resolution and type checking run on the entire program as a single unit ([Name resolution and module loading](02-04-resolver.md)).

[Provisional] The starting script directory returned by `Process.scriptDirectory()` is resolved once at run start from the starting file's path and placed in the execution inputs as a symlink-resolved absolute path independent of the working directory ([Effects](../01-spec/01-07-effects.md)).

### Single CLI execution

[Provisional] `run` proceeds in the following order:

1. Parse the command line and determine the starting file. On a usage error, exit with exit status 2 ([CLI](../06-tooling/06-01-cli.md)). With `--profiler-output`, open the profile file only after parsing, every option combination check, and the determination of the starting file have succeeded, so a usage error never truncates an existing file; if the file cannot be opened, this is also a usage error.
2. Configure handling for interrupt requests (`SIGINT`, `SIGTERM`; "Interrupt requests" in [Runtime](02-09-runtime.md)).
3. Create checking state and run stages from loading through external-function matching. If errors occur, print diagnostics and exit with exit status 2 ([Pipeline](02-01-pipeline.md)). Warnings are printed; unless `--deny-warnings` is specified, execution proceeds to the next step.
   If `--allow-effects` is specified, extract `main`'s declared upper bound on the same stage stack and compare inclusion against the allowed set; if insufficient, add `E0512` and reject with exit status 2 without advancing to desugaring. Checking failures and standard-source internal errors are handled first, never comparing unknown contracts. The same checked program that passed comparison is handed to the next step without re-reading or re-checking source ([CLI](../06-tooling/06-01-cli.md#pre-execution-effect-bound-checking)).
4. Perform desugaring and code generation to produce a compiled program. On an implementation limit, print the diagnostic and exit with exit status 2; on an internal error, print its report and exit with exit status 3 ([Diagnostics engine](02-10-diagnostics.md)). Checking state is no longer needed after this step.
5. Create per-run state, execute `main`, and exit according to how execution ended ("Program execution flow" in [Runtime](02-09-runtime.md)).

`check` performs only steps 1 and 3. Both drop all state upon completion.

[Decision] With `--profiler-output`, the time of each stage in steps 3 to 5 is measured, step 5 runs with profiler state in per-run state, and the profile is written once after step 5 ends, whichever way it ends, or after step 3 or 4 when those end the invocation ("Profiler" in [CLI](../06-tooling/06-01-cli.md#profiler)). `check` writes its check profile after step 3. The profiler is requested through an optional field of the run environment (`RunEnv`) and a checking-time clock passed to the checking stages, not through state read by the VM or the checker on their own, so any caller that creates runs or checks can profile them.

### Test execution

[Provisional] For each starting file, `test` runs checking and code generation just like steps 1, 3, and 4, and executes the test functions defined in that file ("Test execution" in [User program testing](../06-tooling/06-04-test-runner.md)). Tests in one file share the same compiled program. Without an effect bound, files with checking errors do not run their tests and execution moves on to other files.

[Decision] Per-file processing is split into preparation and execution of prepared artifacts. Preparation runs checking, desugaring, and code generation on the stage's large stack, finishing creation of execution inputs (`RunInput`) and verification of prototypes for all test bindings, and also drops ASTs, type tables, and core IR within that same stage. Returned to the caller are the checking result carrying sources and diagnostics (`program: None`) together with either the compiled program, list of tests and their prototypes, check table, and execution inputs, or a preparation failure. Execution consumes these artifacts without re-reading, re-checking, or recompiling source, re-looking-up prototypes, or recreating execution inputs. Rationale: Keeps checked content identical to executed artifacts, reports preparation failures before the file's first test, and finishes traversing and dropping deep structures inside the stage stack.

[Decision] An unbounded runner finishes preparing and executing one file before preparing the next, without retaining artifacts for all files, and continues counting files skipped due to checking errors as before.

[Decision] `test --allow-effects` uses the same preparation in `ExecuteLimited` mode. After comparing contracts of each test that passed type checking, it proceeds to desugaring and retains `(EntrySpec, Prepared)` pairs for all succeeding entry points in a `Vec`. Retained data is limited to the owned artifacts above; ASTs, type tables, and core IR are dropped in each entry point's stage. Once preparation and diagnostic checks succeed for all entry points, that `Vec` is consumed sequentially without repeating source loading, target discovery, checking, compilation, or execution preparation, while creating each test's `RunEnv` and `RuntimeParts` separately as before. Dependency files can change while entry points are being prepared, so no point-in-time snapshot across all targets is guaranteed, nor are files added after discovery included.

[Decision] A bounded runner reads the interrupt request flag before preparing each entry point and after finishing all entry-point preparations before executing the first file. The latter also counts as a pre-file/pre-test reader point of the test runner defined in "Interrupt requests" in [Runtime](02-09-runtime.md#interrupt-requests). Whole-run rejection reports do not re-read the flag, reusing either the interrupt observed in pre-start checks or the failure exit status returned by preparation. When an internal error occurs during preparation, no extra read is performed solely to check for subsequent interrupt requests. Rationale: Checks for interrupts before execution begins without adding global state read points solely right before exit.

[Decision] `test --check` uses the same entry discovery and preparation logic in non-executing mode with `require_main=false`, stopping after external-function matching without creating check tables, desugaring, code generation, execution inputs, VM, or `RuntimeParts`. Dropping ASTs and type tables completes on the same stage stack as ordinary preparation, returning the checking result with sources and diagnostics (`program: None`), the owned test list gathered by the same `collect_tests`, function contracts matched by binding, and program-wide `shell` references. After emitting diagnostics, ordinary checking errors advance to the next entry point without printing test results or totals. Interruption uses only the existing pre-entry check ([User program testing](../06-tooling/06-04-test-runner.md#non-executing-test-inspection)).

[Decision] `test --check --report=json` uses the same stage boundary as ordinary non-executing checking and assembles returned sources, diagnostics, and test information into a single report. Immediately after preparing each entry point, source identification, hashes, diagnostics, and tests are serialized to JSON, dropping source text and line tables before moving to the next entry point. Each discovered entry carries the index of its specified path so it maps to `requestedTargets` without re-running discovery. Ordinary checking failures advance to the next entry, whereas internal errors and interrupts preserve already-processed results and mark unstarted entries incomplete. No AST is retained in checking results, and missing items are never filled by re-reading or re-checking source.

[Decision] Each test runs as a separate execution.

[Provisional] The test runner executes each test as follows:

- Create per-run state and invoke the test function with no arguments as the initial task instead of `main`. The next-task chooser, clock, and worker-thread job execution use production components, and the network failure table is empty ("Built-in operations and handler tables" in [Runtime](02-09-runtime.md)).
- `Assert.Check` operations are handled by a built-in handler placed by the test runner at the outermost end of the initial task's handler chain, inherited by spawned tasks as well. If an assertion succeeds, it returns `()` to the operation call and continues; if it fails, it stops that test's run via "Shutdown procedure" in [Virtual machine](02-08-vm.md) with assertion failure as the cause. If the user installed a language handler for `Assert.Check`, that handler runs first ("Operation dispatch" in [Runtime](02-09-runtime.md)).
- [Provisional] Types of values compared by `Assert.equal` and `Assert.notEqual` are looked up from type arguments recorded by type checking at the call site using the call expression's span.

  When a type contains type parameters, they are substituted with the call-site type arguments of the innermost frame only if that frame matches the function prototype of the top-level function where the assertion was written.

  Advancing to the next frame occurs only when the call is an ordinary `CALL` whose instruction prototype matches the immediately outer frame's prototype and the function prototype of the top-level function containing the call. Tail calls stop frame traversal after applying one frame's type arguments; a tail call from a caller with concrete types resolves the type in that single frame. Rationale: Avoids pulling type arguments from another live activation sharing the prototype of a frame eliminated by a tail call.

  For assertions inside lambda bodies or `handle` bodies/clauses, the defining activation cannot be determined from frames, so use-site candidates are computed directly. Assertions inside implementation methods do not infer types from callers.

  When a function with type parameters tail-calls another function, the caller frame is gone and its type arguments cannot be read from frames. In this case, or when a function is passed as a value or otherwise cannot be resolved from frames, type arguments across all use sites of that function in the program are traversed. If the candidate set is complete and exactly one type fits the value shapes of the two compared values, that type is used. Candidates are not used if any unexpandable entry exists, such as a use containing type parameters inside an implementation method or a use with type-constructor arguments.

  If the reconstructed type does not match the two value shapes, candidates are recomputed from the type at the assertion site; only unresolved positions are printed from value shapes, formatting constructors as `<constructor #n of an unknown type>`. Even for a self-calling helper function with type parameters, use-site search can cycle and leave the type unresolved. Value representation and bytecode carry no runtime type information. Rationale: Adding type information to runtime values would require changing value representation and every built-in function that constructs values, so types for reporting are reconstructed from static tables and frames at failure time.
- [Decision] Use-site type-argument search is capped at depth 8 and at most 64 deduplicated items; exceeding either limit discards candidates. Items containing type parameters are deduplicated by pair of type argument and enclosing function, and concrete items by type argument alone. Value-shape matching uses an explicit stack and treats any remainder beyond 4,096 steps as matching. Rationale: Prevents type-argument cycles, numerous use sites, or shared value structures from making failure reporting take too long.
- A test function succeeds if it returns `()` or `Result.Ok(())`, and fails if it returns `Result.Error(message)` or stops due to assertion failure, runtime error, resource exhaustion, or `Process.exit`. Runtime error and resource exhaustion reports are constructed in the same internal representation as runtime error reports in [Diagnostics engine](02-10-diagnostics.md) and included in the test result.
- Standard input is empty, and standard output and standard error are captured per test and included in the result. Capturing output destinations also go through writer-thread flushing and completion waiting like other destinations, waiting for the final flush to complete before including output in the result ("Output buffering" in [Runtime](02-09-runtime.md)). The base directory is the working directory at language implementation launch, and command-line arguments are empty.
- The test runner performs no runtime permission control checks.
- On an internal error, remaining tests are not executed; the internal error report is printed and execution exits with exit status 3.

[Decision] External-execution preparation for `test` places the launch-owned `ExternalSession` into `benitoite-wasmhost`'s `ExecutionOptions` and passes a per-run `WasmHost` through `RunEnv.externals` (alongside `RunEnv.builtins` for `benitoite-std`'s `PARTS`), without adding Wasmtime-specific sharing fields to `VmConfig`. `Store`, `Instance`, external handles, deferred destruction queue, language heap, output, and run ID remain separate per run. If no external call occurs, `Engine`/`Component` execution compilation and the watchdog are not created. Static declaration matching runs per entry point and per doc example via `WasmChecker`. Rationale: Reduces repeated preparation while keeping `benitoite-vm` independent of Wasmtime and preserving per-run execution state and checking contracts.

[Decision] With `--profiler-output`, each test runs with its own profiler state, and after each run the runner converts that run's samples, waits, allocations, operation counts, external timings, and totals to names and lines while the compiled program of its entry point is still held, and merges them into one run profile under the test's `<test …>` frame. Stage times of each entry point's preparation are added by stage name. The profile is written once after the last test, including when `test` ends on an interrupt request or an internal error.

[Provisional] The test runner executes tests sequentially one by one. Because per-run state is separate for each test, internal state of the language implementation never carries over between tests; however, because tests sharing external state (files, environment) can vary in result, a test must not depend on the execution of other tests ([User program testing](../06-tooling/06-04-test-runner.md)).

[Provisional] When an interrupt request arrives during `test`, the currently running test stops via the shutdown procedure, remaining tests are not run, results so far are reported, and `test` exits with exit status 130. Even when the interrupt request flag is observed after a test function finishes with a value ("Interrupt requests" in [Runtime](02-09-runtime.md)), that test's result is neither reported nor counted, and execution ends as interrupted.

### Execution inputs and results

[Provisional] What a script receives from outside execution is limited to the following:

| Input | CLI `run` | Test runner | Operations using it |
|---|---|---|---|
| Command-line arguments | Arguments after the script path | Empty list | `Process.arguments` |
| Standard input | Standard input of the language implementation's process | Empty input | `Console.Read` operations, `Process.runAttached` |
| Environment variables | Environment variables of the language implementation's process | Same | `Process.environmentVariable`, spawning external commands |
| Base directory | Working directory when the language implementation was launched | Same | Operations taking relative paths, `Process.workingDirectory`, spawning external commands |
| Starting script directory | Resolved from the starting file | Same | `Process.scriptDirectory` |
| Filesystem | OS | Same | `File` operations |
| External commands | OS | Same | `Process.Run` operations |
| Time | OS clock; monotonic clock origin is run start | Same | `Clock.Time` operations |
| Random seed | Obtained from OS randomness at run start | Same | `Random.Generate` operations |
| Network | OS | Same | `Http.Listen` and `Http.Connect` operations |

Built-in operations handled by language handlers do not use the inputs above. Because the first release performs no runtime permission control, user permissions are not part of execution inputs, and all built-in operations can be performed.

[Provisional] Execution results are as follows. Under CLI `run`, outputs are written to the language implementation process's standard output and standard error and the ending is represented by exit status; under the test runner, these are received as results without terminating the language implementation's process.

| Result | Contents |
|---|---|
| Ending | `main` (or the test function in tests) returned a value, returned `Result.Error`, runtime error, resource exhaustion, assertion failure (tests only), `Process.exit`, interrupt request, or internal error |
| Exit status | Same values as CLI exit status ("Exit status" in [CLI](../06-tooling/06-01-cli.md)): specified value for `Process.exit`, 130 for interrupt requests |
| Output | Contents written by the script to standard output and standard error |
| Reports | Warnings, `Result.Error` string from `main`, and reports for runtime errors, resource exhaustion, release failures, and internal errors ([Diagnostics engine](02-10-diagnostics.md)) |

[Decision] Executing an internal reported exit retains cause, optional message, and source span in `RunEnd.die_failure` with exit status 1 in either IO mode only when the adopted stop cause carries that information. Strings are owned, leaving no runtime heap values in the result. Information from ordinary `Process.exit` calls and calls handled by language handlers is not retained, nor is information transcribed onto cancelled requests or another already-adopted exit, interrupt, or internal error. `main_error` continues to represent only the `Result.Error` string from `main`. Runs from production source likewise retain this exit result along with span, cause, and optional message.

### Resource limits and interruption

[Provisional] Resource limits implemented by the language implementation are the size of the call stack (counted across all tasks and saved continuations combined) and the size of strings, `Bytes`, and lists constructed by a single operation ("Single-operation value size limits" in [Runtime](02-09-runtime.md)). Limits on CLI execution time and heap usage are delegated to the launcher of the language implementation (Agent Skills harness, shell, OS).

[Decision] Upon receiving an interrupt request (`SIGINT`, `SIGTERM`), CLI `run` and `test` cancel all tasks, release `with` resources, flush outputs, and exit with exit status 130. If a second request arrives during release, the process terminates with the OS's default behavior. The mechanism is specified in "Interrupt requests" in [Runtime](02-09-runtime.md). `check` and `fmt` do not handle interrupt requests specially and leave them to the OS's default behavior. To avoid corrupting files if interrupted mid-way, `fmt` writes formatted output to a temporary file before replacing via rename.
