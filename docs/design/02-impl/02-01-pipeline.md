# Pipeline

## Purpose and scope

Processing stages and data structures passed between stages, VM reentrancy, execution strategy selection, and workspace crate layout. The internal design of each stage is specified in the per-stage chapters ([Source management and spans](02-02-source-and-spans.md) through [Script execution and embedding](02-11-embedding.md)).

This chapter specifies the architecture of the first-release ([Roadmap](../00-overview/00-03-roadmap.md)) language implementation. A first-release program consists of the starting module and all modules reachable from it via `import` ("Starting module (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)). Paths for a REPL, LSP server, MCP server, or script-embedded executable are excluded from the first release.

## Background

The sequence of stages in the language implementation and the distinction between "checking" and "execution" are defined in [Architecture overview](../00-overview/00-02-architecture.md). Language semantics are specified in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md), and the execution results of the language implementation are required to agree with those of the core calculus.

## Specification

### Execution strategy

[Provisional] The execution strategy is an in-house bytecode VM (without JIT).

### Data between stages

[Provisional] The language implementation processes scripts sequentially through the following stages. Each stage does not mutate its input and outputs new data.

| Stage | Input | Output | Defining chapter |
|---|---|---|---|
| Loading | Path of the starting file, standard library source embedded in the language implementation, parsed file headers and `import` declarations | Source table (file IDs and byte contents) and module table (module names, file IDs, and modules referenced by `import` declarations) | [Source management and spans](02-02-source-and-spans.md), [Name resolution and module loading](02-04-resolver.md) |
| Lexical analysis | Source | Sequence of tokens with spans | [Lexer and parser](02-03-frontend.md) |
| Parsing | Sequence of tokens | Per-module abstract syntax tree (AST) with spans and list of comments | [Lexer and parser](02-03-frontend.md) |
| Name resolution | ASTs of all modules | Table mapping each name reference to the binding it denotes, and per-module export tables | [Name resolution and module loading](02-04-resolver.md) |
| Type checking | AST accompanied by name-resolution results | Tables for expression types, type arguments, operator types, lambda effects, declaration types, and type-class constraint resolutions, plus constant values ("Output" in [Type checker](02-05-typechecker.md)) | [Type checker](02-05-typechecker.md) |
| External function verification | Type-checking results and external function attributes | Component bytes, export names, and type conversion tables (placed into the external function table of name resolution output) | [External functions](../03-interop/03-10-external-functions.md) |
| Desugaring | AST accompanied by type-checking results | Core IR and Lower IR (two intermediate representation stages) | [Intermediate representations and desugaring](02-06-ir-and-lowering.md) |
| Code generation | Lower IR and constant values | Compiled program | [Bytecode and code generation](02-07-bytecode.md) |
| Execution | Compiled program and execution inputs (command-line arguments, standard IO connections, handler table) | Execution result (outputs, exit status, runtime error information) | [Virtual machine](02-08-vm.md), [Runtime](02-09-runtime.md), [Script execution and embedding](02-11-embedding.md) |

[Decision] Loading, lexical analysis, and parsing run consecutively per file. The loading stage starts from the entry file; each time it reads a file, it runs lexical analysis and parsing and pushes the modules named in its `import` declarations onto the list of files to read (work list). For a project entry, immediately after parsing the entry file, it reads the root `package.bnt` if present and then each declared dependency's `package.bnt` to build the dependency table. Files under the root or a package that are not reachable via `import` are not read as source, except for `package.bnt` directly under the root or a dependency. For a dependency specifying `hash`, target files are read as raw bytes for verification ([Packages](../06-tooling/06-09-packages.md)). Rationale: An Agent Skills directory can contain documentation or other scripts that are not imported as source. Work list processing and file ID assignment are specified in [Source management and spans](02-02-source-and-spans.md); looking up files from module names and cycle detection are specified in [Name resolution and module loading](02-04-resolver.md).

[Decision] Name resolution and type checking operate on the entire program as a single unit. Name resolution first collects top-level declarations across all modules to build export tables, then resolves bodies. Type checking first checks declarations across the entire program, then checks function bodies one by one. Cross-module references are linked by binding IDs that are unique across the entire check (linking). Incremental processing that rechecks only changed modules is excluded from the first release. Rationale: Type class implementations apply program-wide, and because type annotations on top-level functions are mandatory, collecting declarations first allows bodies to be checked in any order.

[Decision] Name resolution and type checking do not mutate the AST; they output their results as tables keyed by AST nodes. Rationale: This requires only a single AST definition and allows the formatter to share the same AST. The contents of these tables are specified in [Name resolution and module loading](02-04-resolver.md) and [Type checker](02-05-typechecker.md).

Visibility checking ("Visibility (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)) is performed during name resolution ([Name resolution and module loading](02-04-resolver.md)). [Core calculus and desugaring](../01-spec/01-12-core-calculus.md) assumes visibility checking finishes before desugaring; the desugaring stage does not handle modules or visibility and refers to definitions by binding ID.

[Decision] Standard library source is written as modules using the same syntax as user modules, passes through the same stages as user modules, and is included in the same compiled program. Only prelude modules and standard library modules reachable via `import` are loaded. Standard library source is held as strings embedded in the language implementation binary, and the loading stage adds it to the source table without reading from the filesystem ([Source management and spans](02-02-source-and-spans.md), [Name resolution and module loading](02-04-resolver.md)).

[Provisional] Compiled programs are not saved to files; they are built from source on every run.

### Constant evaluation

[Provisional] Values of top-level constants ("Constants (first release)" in [Syntax](../01-spec/01-02-syntax.md)) are computed during type checking before checking function bodies (step 4 of "Checking unit and procedure" in [Type checker](02-05-typechecker.md)). After checking the types of constant declarations, the type checker evaluates constants one by one with a dedicated evaluator over typed constant-expression ASTs. The evaluator computes basic-type operations and built-in functions such as `Map.fromList` and `Set.fromList` under the same rules as runtime. Because runtime built-in functions take heap values, the evaluator does not call them directly. Representation-independent computations (`Decimal` arithmetic, converting `Float` to strings, and key-order comparison of basic-type values) are placed in a shared module as Rust functions over primitive data, called by both the evaluator and built-in functions ("Constant checking and evaluation" in [Type checker](02-05-typechecker.md)). Because cycles among constants are rejected during name resolution ([Name resolution and module loading](02-04-resolver.md)), constants can be evaluated in dependency order starting from referenced constants.

If evaluation hits a runtime error condition, it is reported as a checking error. Evaluation results are passed to code generation as value descriptions, which code generation places in the constant table. Computing and sharing a constant once before execution produces no observable difference ("Top-level constants" in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md)). The evaluator and value-description format are specified in [Type checker](02-05-typechecker.md) and [Bytecode and code generation](02-07-bytecode.md).

### Intermediate representations

[Decision] The intermediate representation of the language implementation has the same form as the core calculus in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md). Terms are split into values and computations, and computations are sequenced with `return` and `let`. Each node carries its type, effect, and originating source span. The desugaring stage implements the desugaring rules from the core calculus and desugaring chapter. Intermediate representations consist of two levels: Core IR, which has the same form as the core calculus, and Lower IR, which replaces Core IR `match` with decision trees ([Intermediate representations and desugaring](02-06-ir-and-lowering.md)). Rationale: Keeping the intermediate representation in the same form as the core calculus allows desugaring rules and execution rules to be verified directly on the intermediate representation.

[Decision] Pattern alternatives, guards, ranges, and list patterns are included in Core IR `match` just as in the core calculus, and are handled during lowering to decision trees. Type class constraints are lowered by desugaring into implementation dictionary arguments according to the constraint resolutions recorded by type checking.

### Checking and execution paths

[Provisional] Each tool runs the following range of stages ([Architecture overview](../00-overview/00-02-architecture.md)).

| Path | Stages executed | Defining chapter |
|---|---|---|
| `check` | Loading through external function verification (including constant evaluation) | [CLI](../06-tooling/06-01-cli.md) |
| `run` (including invocation omitting `run` and shebang execution) | Loading through execution | [CLI](../06-tooling/06-01-cli.md), [Script execution and embedding](02-11-embedding.md) |
| Normal `test` | Loading through code generation once per entry point, then executing each test function as a separate run | [User program testing](../06-tooling/06-04-test-runner.md) |
| `test --check` | Loading through external function verification per entry point (including constant evaluation); does not run tests | Same as above |
| `fmt` | Loading and parsing only the specified file; does not follow `import` | [Formatter](../06-tooling/06-03-formatter.md) |

The `check`, `run`, and `test` paths share the same implementation for all stages through external function verification. Whenever an error is found through external function verification, behavior in every path matches `check`.

[Decision] Among default public checking entry points in `benitoite-core`, `pipeline::check` and `check_with_limits` take an abstract `ModuleFs`, while `check_files`, `check_files_in_project`, and `check_text` check in-memory files; none of them verify `@external` declarations, and if a program passes earlier checking stages with external declarations remaining, they return an internal error diagnostic (`Internal`). Verification-enabled entry points (`check_with_externals`, `check_files_with_externals`, `check_files_in_project_with_externals`, `check_text_with_externals`) take an `ExternalChecker`, which CLI paths (`check`, `run`, `test`, and `cli::filesystem::check_path` backed by `RealFs`) supply via `benitoite-wasmhost`'s `WasmChecker`. Rationale: Keeps `benitoite-core` free of OS filesystem and Wasmtime dependencies while preserving full verification on all CLI paths.

CLI `check` and `run` share a private preparation function. It runs checking once with `main` required, and only for `run` proceeds to desugar and compile programs that pass checking. CLI paths type-check only those standard library source bodies reachable from user bodies, and desugar only those bodies ("Checking unit and procedure" in [Type checker](02-05-typechecker.md)). If any checked standard library source has an error, compilation does not proceed. Deep ASTs and intermediate representations are dropped inside the stage thread; the caller receives only the check result holding sources and diagnostics (without the program), an optional compilation result, the command kind for reporting, and extracted contract information when reporting is requested. Checking `run` effect bounds also finishes within the same stage, adding insufficiency diagnostics to the check result. Panics during preparation and thread-creation failures are returned as internal errors of the language implementation so the caller emits diagnostics. Panics caught during compilation are retained in the compilation result and reported after checking diagnostics. Rationale: To keep checking and execution preparation identical and prevent dropping deep structures from overflowing the caller's stack.

`check --report=json` extracts from this single check the declaration name, name span, and `Scheme.effects` of `main`, together with whether any reference to standard `IO.Process.shell` exists. It matches the binding of `types.main` against `resolved.decls` and top-level function declarations; missing type-table entries or declarations, effect variables, user effects, unexpanded `IO.All`, or unknown built-in IDs are internal errors. Effects are mapped from the built-in table to canonical names and sorted lexicographically. The declared upper bound is used rather than re-inferring a minimal effect set for the body.

Shell detection checks whether `IO.Process` is present by loaded module kind and full module name; if loaded, it compares the standard `shell` binding against every value in `resolved.refs`. Only expression references whose matching node is in `types.expr_types` are counted, excluding operation names in handler clauses while including expressions in handler bodies. If unloaded, there is no reference; if loaded without the binding, it is an internal error. References in unreachable functions and dependencies are included. No extra re-traversal of imports or AST expressions is added for this check. Extraction and AST disposal finish inside the stage thread, returning only small owned data; checking and loading are never repeated for reporting. The report format is defined in [CLI](../06-tooling/06-01-cli.md#non-executing-inspection-report-for-main).

`test --allow-effects` checks each entry point only once and verifies the declared upper bound of each test function at that entry point using the same shared contract extraction and inclusion check. If any bound is insufficient, desugaring does not proceed. Succeeding entry points retain the compiled program, execution inputs, and prototypes of all tests, running them sequentially only after all entry points succeed. ASTs and Core IR are dropped within each entry point's stage; re-reading, rechecking, and recompiling for execution are never performed. Differences from unbounded sequential execution and ownership rules are defined in [Script execution and embedding](02-11-embedding.md#test-execution).

[Decision] Except for CLI `run`, which performs a single run inside the language implementation process, `Process.exit` does not terminate the process and instead terminates only that run. In test-runner execution, standard input is connected to an empty input, while standard output and standard error are captured per run and included in the result. Rationale: Because the test runner executes multiple tests inside a single process, one test terminating the process or using the language implementation's own standard IO would corrupt other tests and result reporting.

`test --check --report=json` uses the same discovery and `collect_tests` list as normal execution and extracts declared upper bounds from the type table. Assertion tables, desugaring, code generation, and execution inputs are not built. Extraction and disposal of ASTs and type tables finish inside each entry point's stage, returning only owned test info, sources, and diagnostics. Report assembly converts sources and diagnostics to JSON and drops an entry point's source text and line tables once that entry point has been recorded. Because entry points are checked concurrently, the results of up to twice as many entry points as checking threads can be held at once ("Non-executing test inspection" in [User program testing](../06-tooling/06-04-test-runner.md#non-executing-test-inspection)).

The language implementation can report declared effect upper bounds before execution and statically verify inclusion in a specified set. It has no runtime permission control.

[Decision] The language implementation includes a reference interpreter that executes intermediate representations directly according to the core calculus execution rules. The reference interpreter takes Core IR produced by desugaring ([Intermediate representations and desugaring](02-06-ir-and-lowering.md)) as input, bypassing decision-tree lowering, code generation, and the VM. It is used solely for testing, running the same program on both the reference interpreter and the VM to compare results in differential testing; it is not exposed on user-facing paths. Rationale: Because the VM executes bytecode and stores call stack information in its own data structures far removed from the core calculus abstract machine, hand-written expected outputs can verify agreement on only a limited set of programs. Since tasks are not part of the core calculus, differential testing is limited to programs that do not use tasks. Differential testing procedures are defined in [Compiler testing strategy](../07-quality/07-03-compiler-testing.md).

External function declarations that pass verification are desugared as synthetic top-level functions, generating external function table entries and call instructions ("Core IR" in [Intermediate representations and desugaring](02-06-ir-and-lowering.md), "Compiled program" in [Bytecode and code generation](02-07-bytecode.md)).

### Declaration-only collection

[Decision] `pipeline::declarations::collect_declarations(entry, fs)` performs loading, lexical analysis, parsing, name resolution of imports and declarations, and type/constraint checking of declarations. It does not perform body name resolution, body type checking, constant evaluation, external component verification, or execution. Because bodies are still parsed, syntax errors in bodies are rejected. Declaration handling in name resolution and type checking is shared with normal `check` and runs under the same stack and panic boundary.

The returned `DeclarationResult` holds `sources`, `diagnostics`, and `inventory`. If declarations contain any error, `inventory` is `None`. A succeeding `DeclarationInventory` owns sources, paths and raw bytes of all loaded files, the module table, ASTs, and the declaration name-resolution and type tables. Body references, expression types, and constant values are not collected. Files read solely for dependency hash verification are also retained, and reading the same path twice with different contents produces a loading error. `CheckedProgram` is not returned and is not used to report normal checking success. Rationale: Generation tools need accurately resolved declaration structure even when bodies already call functions not yet generated.

### Stage progression when errors are found

[Decision] Each checking stage (loading through external function verification) returns a pair of output and diagnostics. If even one error diagnostic is present, the next stage does not run. As an exception, when E0467 is reported during pre-expansion of source location expressions after name resolution, that expression is replaced with an error expression and type checking continues so independent type errors are also reported ([Name resolution and module loading](02-04-resolver.md#pre-expansion-of-source-location-expressions)); even in this case, external function verification does not proceed. Warning diagnostics do not prevent advancing to the next stage.

[Decision] Because loading, lexical analysis, and parsing run consecutively per file, an error in one file does not stop processing until every file on the work list has been parsed. If any file has a loading or syntax error, processing stops there and does not advance to name resolution.

Within each stage, processing recovers from errors and continues so as many errors as possible in that stage are reported. Parser recovery methods are defined in [Lexer and parser](02-03-frontend.md), and the units over which the type checker recovers and continues are defined in [Type checker](02-05-typechecker.md).

[Decision] Warnings are reported in the same format as errors in both `check` and `run`. When `--deny-warnings` is specified, warnings are treated as errors.

[Provisional] Even when `--deny-warnings` is specified, checking stages do not stop early on warnings and proceed through external function verification. If any warning exists after verification completes, it is treated as an error and desugaring does not proceed, because stopping early would hide warnings discovered in later stages.

Because desugaring and code generation receive only programs that passed type checking, they do not report user program errors. Any unrecoverable condition in those stages is treated as an internal error of the language implementation, whose reporting format is defined in [Diagnostics engine](02-10-diagnostics.md).

The format for writing runtime errors to standard error is also defined in [Diagnostics engine](02-10-diagnostics.md) ([Evaluation semantics](../01-spec/01-08-evaluation.md)).

### Compiled program and per-run state

[Decision] The external function table holds only the qualified function name, component display path, loaded bytes, export name, type conversion table, and argument count. Wasmtime's `Engine`, `Component`, and `Store` live solely in per-run state. Rationale: To allow sharing a compiled program across multiple runs and threads while preventing Wasm state from mixing across runs.

[Decision] The compiled program output by code generation (bytecode, constant table, function table, and source span table) is immutable after creation. Multiple runs and multiple threads may read the same compiled program concurrently.

[Decision] Mutable state during execution is held in an object created per run (per-run state). At most one thread may advance a single run at a time, and no synchronization is added for advancing one run across multiple threads concurrently. Task switching is also performed on that single thread by the scheduler inside per-run state. Rationale: In scenarios such as the test runner where a single process executes multiple runs, restricting shared data to immutable compiled programs eliminates the need for locking between runs.

[Provisional] Compiled programs shared across threads contain only types that can be safely shared across threads (satisfying Rust's `Send` and `Sync`). Live language values live on the per-run heap ("Memory management" in [Runtime](02-09-runtime.md)) and are used only within a single run, so the constant table does not hold live values directly; instead, the constant table holds value descriptions and `LOADK` constructs live values ("Transferring values" in [Bytecode and code generation](02-07-bytecode.md)).

Per-run state includes the following.

| State | Contents | Defining chapter |
|---|---|---|
| Call stack | Per-task stack of return addresses, arguments, and local variables, held as a sequence of segments delimited by `handle` frames; captured continuation segments are moved from here | [Virtual machine](02-08-vm.md) |
| Handler chain | Per-task list of active `handle` frames; when spawning a task, the new task inherits the spawning task's chain | [Virtual machine](02-08-vm.md) |
| Scheduler | Queue of runnable tasks and table of tasks waiting on completion of external operations | [Virtual machine](02-08-vm.md), [Runtime](02-09-runtime.md) |
| Handler table | Table of Rust functions implementing built-in operations not caught by language handlers; `run` and `test` use the production handler table, while test handler tables are used only in tests of the language implementation | [Runtime](02-09-runtime.md) |
| Event loop and wait table | Event loop, channel receiving completions from worker threads, and table of tasks waiting on external operations | [Runtime](02-09-runtime.md) |
| Resource table | Record of open and released resources; resources bound by `with` are referenced by table ID from release frames in the call stack, and are released by walking those frames when the program stops | [Runtime](02-09-runtime.md), [Virtual machine](02-08-vm.md) |
| Execution inputs | Command-line arguments, base directory for resolving relative paths, directory of the entry script, and standard IO connections | [Script execution and embedding](02-11-embedding.md) |
| Output destinations and buffers | Output targets for standard output and standard error, plus written output not yet flushed | [Runtime](02-09-runtime.md) |
| Interrupt request reader | Interface for reading the interrupt request flag; in the CLI, reads the process-wide flag | [Runtime](02-09-runtime.md) |
| Size counters | Call nesting depth (counted across all tasks and saved continuation frames); no upper limit is imposed on heap usage | [Virtual machine](02-08-vm.md) |
| Runtime error information | Kind of runtime error or resource exhaustion, plus material for constructing the call trace and task-spawn trace | [Virtual machine](02-08-vm.md), [Runtime](02-09-runtime.md) |

Because the first release has no runtime permission control, per-run state holds no permission information.

[Decision] No stage of the language implementation holds global mutable state such as package variables. Tables that are immutable after initialization (such as the built-in declaration catalog in `benitoite-core` and the built-in implementation table `PARTS` in `benitoite-std`) may be held globally. This rule applies to language implementation code for both execution and checking stages. Internal global state inside dependency crates is outside the scope of this rule and is documented in [03-01 "Rust crates used"](../03-interop/03-01-library-structure.md#rust-crates-used).

[Decision] The flag indicating receipt of an interrupt request (`SIGINT` or `SIGTERM`) is an exception to this rule and is held once per process. Only the signal-registration mechanism writes the flag, while the VM reads it at task-switching points and when waiting on external operations. CLI `run` and `test` install the flag.

### Function calls and the language implementation stack

[Decision] The VM holds the call stack in VM-managed data structures inside per-run state and does not make nested Rust calls for language function calls and returns. The data structure layout is defined in [Virtual machine](02-08-vm.md). Rationale: To execute all tail calls without growing memory, stop excessively deep call nesting via the same path as runtime errors, and pause execution mid-run to switch to another task.

Built-in functions (implemented in Rust) are called from the VM as Rust functions. The first release includes built-in functions that take functions as arguments (`Task.all`, `TaskGroup.spawn`, `Reference.update`, etc.). Functions that start tasks push the received function onto the new task's call stack as its initial call. How built-in functions invoke received functions without nested Rust calls is defined in [Virtual machine](02-08-vm.md) and [Runtime](02-09-runtime.md).

[Decision] Because checking, desugaring, and compilation traverse ASTs and intermediate representations recursively, their recursion depth is bounded by the nesting limit ("Nesting depth" in [Lexer and parser](02-03-frontend.md)), while actual Rust stack consumption varies with optimization level and other factors. Public pipeline functions invoking these stages therefore spawn a thread with a 64 MiB stack to run the stages and wait for the result. Functions running loading through type checking catch panics inside that thread and return them as internal error diagnostics in the diagnostic list ([Diagnostics engine](02-10-diagnostics.md)). Functions running desugaring and compilation re-raise panics from the worker thread on the caller's thread. Execution (VM) runs on the caller's thread. Rationale: In unoptimized builds, maximum-depth nesting can use around 2 MiB of stack in parsing or type checking, which can overflow Rust's default 2 MiB thread stack so the language implementation terminates abnormally without emitting a diagnostic.

[Decision] Stack usage per recursive call in stages of the language implementation is constrained as follows.

- Recursive dispatch functions (the per-kind expression/computation dispatch functions in parsing, name resolution, type checking, desugaring, decision-tree lowering, and code generation) outline large branch bodies into `#[inline(never)]` helper functions so no per-branch local variables reside in the dispatch function's frame. Error-only paths such as diagnostic construction are moved into `#[cold]` and `#[inline(never)]` functions.
- Statement lists in blocks, list elements, call arguments, and record fields become chains of `Let` nodes during desugaring. Statement-list desugaring, `Let`-chain lowering to decision trees, and `Let` code generation descend iteratively in a loop and assemble backwards rather than recursing over the chain length; the same applies to desugaring `else if` chains. Lowering order matches the recursive order so variable and label numbering stays unchanged.

Rationale: In unoptimized builds, local variables from every branch share the function frame, and in optimized builds single-call helper functions get inlined back into the caller, so dispatch frames need to stay slim under both builds. Moreover, because the nesting limit does not cap statement count, recursion proportional to statement count could overflow even on flat blocks.

[Decision] Tests running stages of the language implementation at maximum nesting depth execute on a thread with an explicit stack size ("Implementation conventions and static checks" in [Compiler testing strategy](../07-quality/07-03-compiler-testing.md)). These tests run parsing through type checking and desugaring, decision-tree lowering, and code generation directly on that thread without spawning a stage thread, and drop the constructed ASTs and intermediate representations on that same thread. The stack size is 16 MiB. Rationale: Measuring 26 maximum-depth shapes in default unoptimized builds showed nested record-update bases used the most stack at 13,959,168 bytes (about 13.3 MiB), with the same usage under `heap-verify` (measured 2026-10-20, rustc 1.98.1, arm64 macOS, binary search in 16 KiB steps). Re-measuring on 2026-11-20 under the same configuration showed nested record-update bases used 15,089,664 bytes (about 14.4 MiB); that run measured that shape plus 8 `if`/`match` branch-nesting shapes, with the maximum among the 8 branch shapes being 13,549,568 bytes (nested `else if`). Setting 16 MiB leaves about 10% headroom above the 2026-11-20 measurement while staying well below the production stage thread (64 MiB), catching frame-size regressions. Earlier measurements in optimized builds showed nested list patterns required about 3.1 MiB (2026-10-11, same OS, architecture, and step size).

### Workspace crate layout

[Decision] The language implementation is organized as a Cargo workspace of eight crates under `crates/`. All workspace crates share `version.workspace = true`, `edition.workspace = true`, `license.workspace = true`, `rust-version.workspace = true`, `publish = false`, and `[lints] workspace = true`. `fuzz/` stays outside the workspace (`exclude = ["fuzz"]`) and depends on the required workspace crates. Rationale: Separating compiler stages, VM/runtime, standard built-in implementations, Wasmtime hosting, CLI, and development-only tools enforces compile-time dependency boundaries and prevents heavy runtime dependencies from leaking into checking stages.

| Crate (`crates/<name>`) | Role and primary contents | Internal normal dependencies | `unsafe` policy |
|---|---|---|---|
| `benitoite-core` | Checking and code-generation stages (`syntax`, `resolve`, `typeck`, `proof`, `modules` with `ModuleFs` trait, `prelude`, `ir`, `bytecode`, `pipeline`, `diag` including `SourceMap` and panic boundary, `base`), `builtin_catalog` (the declaration table generated from `PARTS`, type tables, `checked_regex`, `checked_scope`), `external_decl` data types and `ExternalChecker` trait | None | `#![forbid(unsafe_code)]` |
| `benitoite-vm` | Virtual machine (`vm`), heap and runtime (`runtime`, including `runtime/io`), `BuiltinDecl`/`BuiltinTable`, `builtin!` macro, `ExternalHost` trait, shared arithmetic helpers (`int_divide`, `int_modulo`, `decimal_error`) | `benitoite-core` | Permitted only in the heap internal layer used without the `heap-safe` feature (`runtime/heap/core.rs` and Rust files directly under `runtime/heap/core/`); the default layer `runtime/heap/safe/` carries `#![forbid(unsafe_code)]` |
| `benitoite-std` | Standard library built-in implementations (`builtins/funcs/`) and `PARTS` implementation table; `gen_builtin_catalog` example | `benitoite-core`, `benitoite-vm` | `#![forbid(unsafe_code)]` |
| `benitoite-wasmhost` | Wasmtime-based external component verification (`WasmChecker`) and execution (`WasmHost`, `ExternalRuntime`, `ExternalSession`, `ExecutionOptions`) | `benitoite-core`, `benitoite-vm` | `#![forbid(unsafe_code)]` |
| `benitoite-cli` | `benitoite` executable (`[[bin]] name = "benitoite"`), CLI commands, `RealFs`, `check_path`, `build.rs`, `skill/`, `testdata/`, `formal-shared/`, `licenses/`, integration tests, and development/generation examples | `benitoite-core`, `benitoite-vm`, `benitoite-std`, `benitoite-wasmhost` (dev: `benitoite-refinterp`) | `#![forbid(unsafe_code)]` in crate roots (`lib.rs`, `main.rs`); test exception only in `tests/call_allocations.rs` |
| `benitoite-server` | Empty placeholder library crate (`lib.rs` only, no binary) | None | `#![forbid(unsafe_code)]` |
| `benitoite-refinterp` | Development-only reference interpreter (`refinterp`) for Core IR differential testing | `benitoite-core`, `benitoite-vm`, `benitoite-std`, `benitoite-wasmhost` | `#![forbid(unsafe_code)]` |
| `benitoite-bench` | Benchmark and performance measurement examples (`bench_run`, `verify_bench`, `wasm_cost`, `bytecode_stats`, `wit_transfer_cost`), placing all dependencies in `[dev-dependencies]` without `test-hooks` | None (dev-only: `benitoite-core`, `benitoite-vm`, `benitoite-std`, `benitoite-wasmhost`, `benitoite-cli`) | `#![forbid(unsafe_code)]` |

[Decision] `benitoite-core`, `benitoite-vm`, and `benitoite-std` do not depend on `benitoite-wasmhost`; Wasmtime is reachable only through `benitoite-wasmhost` and crates that depend on it. `benitoite-cli` also depends on `wasmtime` directly (for the `package` command), and `benitoite-bench` holds a direct dev-dependency on `wasmtime`. `benitoite-core` has no internal dependencies and excludes OS filesystem access (`RealFs` and `check_path` live in `benitoite-cli`). The `crate_deps` check verifies that `benitoite-core`'s normal dependencies contain no `wasmtime`, `mio`, `signal-hook`, `ureq`, `rustls`, or `rustix`, and that `test-hooks` is excluded from normal `benitoite-cli` builds and `benitoite-bench` ([Compiler testing strategy](../07-quality/07-03-compiler-testing.md#implementation-conventions-and-static-checks)).

[Decision] Cargo features are placed on the crates that own or forward them as follows:

| Feature | Crates defining or forwarding it | Scope |
|---|---|---|
| `gc-mark-sweep` (default) | `benitoite-vm`, forwarded by `benitoite-cli` | Mark-sweep heap backend |
| `heap-safe` (default) | `benitoite-vm`; the default features of `benitoite-std`, `benitoite-wasmhost`, `benitoite-refinterp`, `benitoite-cli`, and `benitoite-bench` enable `benitoite-vm/heap-safe` | Heap internal layer without `unsafe` ("Memory management" in [Runtime](02-09-runtime.md)). Building with `--no-default-features --features gc-mark-sweep` selects the internal layer that uses `unsafe` |
| `gc-stress` | `benitoite-core`, `benitoite-vm`, `benitoite-std`, `benitoite-refinterp`, forwarded by `benitoite-cli` | Forced collection at every safepoint and scaled test sizes |
| `heap-verify` | `benitoite-core`, `benitoite-vm`, forwarded by `benitoite-cli` | Heap verification (poisoning, allocation generations, UTF-8 checks) |
| `heap-per-object` | `benitoite-vm`, forwarded by `benitoite-cli` | Per-object allocation heap backend for Miri verification |
| `alloc-stats` | `benitoite-cli` | Allocation statistics reporting via `BENITOITE_DEV_ALLOC_STATS=1` |
| `formal-exchange` | `benitoite-core`, forwarded by `benitoite-cli` (which enables `benitoite-core/formal-exchange` and `serde_json/arbitrary_precision`) | Interval-analysis observation recording in `benitoite-core` for formalization exchange, exchange export, `interval_inventory`, and `answer_proof_queries` |
| `bundled-licenses` | `benitoite-cli` | Embedding generated `licenses/THIRD_PARTY_LICENSES` |
| `test-hooks` | `benitoite-core`, `benitoite-vm`, `benitoite-std`, `benitoite-wasmhost` | Test-only hooks gated by `#[cfg(any(test, feature = "test-hooks"))]` |

[Decision] Crates in the workspace depend on `benitoite-vm`, `benitoite-std`, `benitoite-wasmhost`, `benitoite-refinterp`, and `benitoite-cli` with `default-features = false`, and the dependencies on `benitoite-vm` enable `gc-mark-sweep`. Each crate's own default features select `heap-safe`, so `--no-default-features` builds the selected crates with the internal layer that uses `unsafe` (for example, `cargo build -p benitoite-cli --no-default-features --features gc-mark-sweep`). Rationale: a dependency that keeps the default features of `benitoite-vm` would enable `heap-safe` even when the command passes `--no-default-features`.

Detailed rules are specified in their respective chapters: `test-hooks` restrictions, `unsafe` checks, and `crate_deps` in [Compiler testing strategy](../07-quality/07-03-compiler-testing.md#implementation-conventions-and-static-checks); placing benchmark examples in `benitoite-bench` in [Performance](../07-quality/07-02-performance.md#metrics); and excluding `#[doc(hidden)] pub` cross-crate items from any public embedding API in [Script execution and embedding](02-11-embedding.md#separating-state).
