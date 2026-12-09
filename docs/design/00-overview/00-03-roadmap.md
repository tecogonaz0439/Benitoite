# Roadmap

## Purpose and scope

This chapter specifies the scope of the first release (what is included and excluded) and its completion conditions. It also specifies the guarantees declared to users for the first release, version numbers and codename, the boundary between in-house components and existing OSS, licenses of existing OSS dependencies, the scope of formal verification, and the division of work for implementation.

The details of each feature are specified in individual chapters. Post-first-release changes and open investigations are placed in `docs/todo/` (a separate private repository held locally by the designer).

## Background

This chapter assumes the two goals and the conflict-resolution criteria specified in [Goals and design principles](00-01-goals.md). In particular, when in-house core work takes longer, scope and schedule are adjusted rather than weakening declared guarantees of delivered features.

The structure and stages of the language implementation follow [Architecture overview](00-02-architecture.md). The language implementation is written in Rust and implemented by LLMs.

"First release" is the name of a feature scope; the first version releasing that scope is `0.0.1`.

## Specification

### Version and codename

[Decision] The version of the language implementation is written as three numbers joined by `.` (major, minor, patch, such as `1.2.3`).

[Decision] The first version releasing the first-release scope is `0.0.1`. `0.0.1` is a source-only release; no executables are distributed. The git tag is `v0.0.1`. While the major version is 0, breaking changes may be made: in any release during `0.0.x`, and only in minor version bumps (`0.x.0`) from `0.1.0` onward. Details of release packaging and compatibility policy are specified in [Distribution](../05-platform/05-01-distribution.md).

[Decision] The codename is `Yamagoe` through major version 1. The codename of `0.0.1` is `Yamagoe`. The codename is the name of the default branch with its first letter capitalized (the default branch is `yamagoe`).

### Guarantees declared for the first release

[Provisional] The guarantees declared for static checking and runtime permission control in the first release are as follows. The first-release language implementation is not claimed to satisfy any guarantee not listed here.

| Item | Declared scope |
|---|---|
| What static checking guarantees | Conformance to typing rules. Conformance to effect rules (including distinguishing fine-grained built-in effects such as `File.Read` and `Process.Run`; functions taking function arguments are effect-polymorphic via effect variables). Not performing built-in operations (such as process exit or starting external commands) absent from the function's effect type. Every user-defined effect being handled by some handler. |
| Runtime permission control | Not performed. Scripts can perform any operation permitted by the OS privileges of the user who started the language implementation. Isolation is delegated to the caller (harness sandbox, container, or OS permissions). |

[Decision] For packages and external functions added as experimental features after the first release, the following guarantees are added: external functions are restricted to import-free WASM components, functions whose declared type mentions an external type are typed with `State`, and those that do not are typed as pure. Effects of a package appear in the types of its public functions. Local-path dependencies verify contents only when `hash` is specified. There is no runtime mechanism narrowing operation targets. Rationale: External functions receive no host functions, and dependency contracts are verified by ordinary type and effect checking.

[Decision] Because external functions are limited to import-free components, the only external-effect pathways are the standard library's IO and network functions, all of which pass through the IO executor.

[Decision] After the first release, non-executing reporting of declared effect bounds for `main` and test functions and pre-execution inclusion checking against an allowed set were added. This checking operates on static contracts and does not perform runtime permission control ([CLI](../06-tooling/06-01-cli.md#pre-execution-effect-bound-checking)).

[Decision] The current language implementation checks closed scope arguments on `File.Read`, `File.Write`, and `Http.Connect`, and invariant range indices on `Scope.PathIn` and `Http.RequestIn`. Scoped IO uses the same path or request and endpoint retained in the checked value. The guarantee covers operation targets (path strings or host/port passed to the API), not entity isolation or content flow restriction ([Security model](../07-quality/07-01-security-model.md#what-each-mechanism-guarantees)). Non-executing reports also include declared target bounds, whereas pre-execution `--allow-effects` checking uses only the set of names. Runtime permission control and information-flow control are not implemented.

### First release

#### Scope

[Provisional] The first release includes the following:

| Area | Included |
|---|---|
| Language | Single-file scripts, modules and imports (by name, restricted to under the root directory), and directory-based execution. Function definitions and application, local binding statements (`bind`, `shadow`), conditionals, algebraic data type declarations (`data`) and pattern matching (`match ... with`, including exhaustiveness checking), `->` return types, Hindley–Milner type inference, and tail-call guarantees. Type classes (dictionary passing, including superclasses), user-writable built-in constraints (`equality`, `key`), records, mutable state, explicit laziness (`lazy`, `Lazy.force`), resource scopes, string interpolation, multiline and raw strings, pattern extensions (guards, alternatives, ranges, lists), top-level constants, type aliases, documentation comments, error handling, attributes (`@test`, `@deprecated`), and structured IO concurrency. |
| Basic types | `Integer`, `Float`, `String`, `Character`, `Boolean`, `Unit`, `Byte`, `Decimal` ([Basic types semantics](../01-spec/01-04-types-basic.md)) |
| Effects and permissions | Effect annotations and checking, effect variables, fine-grained built-in effects, module-declared effects, user-defined effects and handlers, and a function returning the script directory. Displaying contract diffs in the language implementation is excluded and handled by procedures in the bundled Agent Skill. No permission declaration syntax is provided. Runtime permission control, pre-execution permission display, and permission-diff display are excluded. |
| Libraries | Standard library under namespace `Benitoite`: prelude `Option`, `Result`, lists, and persistent collections; IO modules under `Benitoite.IO` (standard output/error, files, command-line arguments, external commands `Process.run` and `Process.shell`); standard type classes in `Benitoite.Trait`; pure text and data modules (`Benitoite.Path`, `Json`, `Regex`, `Csv`, `Time`, `Encoding`, `Hash`); HTTP server (without TLS) and client (including HTTPS) in `Benitoite.Network.Http`. Crates used are specified in [Library structure](../03-interop/03-01-library-structure.md). |
| Language implementation | All stages of [Architecture overview](00-02-architecture.md) (lexical analysis through VM and runtime), with spans, comment retention, and syntax error recovery. |
| Tools | CLI `run`, `check`, `test`, `fmt`, `skill`, shebang execution (all in standalone mode), and bundled Agent Skill. |
| Diagnostics | Diagnostics with diagnostic codes, spans, and source excerpts, with `help:` suggestions attached to check errors where fixes can be shown ("Suggestions" in [Diagnostics engine](../02-impl/02-10-diagnostics.md)). |
| Distribution | Single binary of the language implementation (macOS arm64, Linux x86_64/arm64; [Distribution](../05-platform/05-01-distribution.md)). `0.0.1` is source-only and distributes no executables. |

[Provisional] External effects are divided into fine-grained built-in effects, restricting high-impact operations such as process exit and starting external commands via effects. No capability values are provided. `IO` is used as a collective name for built-in IO effects. User-defined effects and handlers (algebraic effects) are also included.

Concurrency is scoped to running a simple HTTP server (returning HTML or serving a REST API) in a script: while one task accepts connections or computes, other tasks are not blocked. Multi-core parallelism is excluded ([Concurrency](../01-spec/01-11-concurrency.md)). HTTP server APIs are specified in [Network modules](../03-interop/03-09-network.md).

[Provisional] The following are excluded from the first release: JIT compiler, multi-core parallelism, REPL, LSP server, package management, external functions (WASM module functions), WASM plugins, generating executables with embedded scripts, compiling the language implementation core to WASM, mobile targets, server mode, runtime permission control, OS sandbox enforcement, MCP server, and agent harness.

After the first release, packages (local-path dependencies and `benitoite package`), package visibility (`public(package)`), and external functions and external types were added as experimental features. External functions can target top-level world exports and interface functions and pass records, sum types, and external types. `package add` and `update` report built-in effects in a dependency's public contract and changes to recorded effects ([Packages](../06-tooling/06-09-packages.md)); this report is distinct from displaying `main`'s permissions before execution.

[Decision] The current language implementation implements 36 keywords, external exhaustiveness requirements via `@extensible`, the rule requiring `return` values to start on the same physical line, and explicit failure actions on `try`. `try e or return` returns failures to the caller and `try e or die` terminates via `Process.Exit`; bare `try e` remains permanently fixed to returning failure. Type and effect checking do not guarantee termination of messages or `Show`, conformance to intent, or success of external operations ([Error handling](../01-spec/01-09-errors.md)).

#### Completion conditions

[Provisional] The first release is complete when all of the following conditions are met:

| Condition | Expected behavior |
|---|---|
| An LLM given only the bundled Agent Skill writes a script that reads and aggregates a JSON file | Passes checking through check–diagnose–fix iterations and produces the expected output |
| Run a script starting an external command via argument array (`Process.run`) and a script running via shell (`Process.shell`) | Both produce the expected output |
| Run `test` while substituting handlers in test code for high-impact operations (starting external commands, exiting the process, writing files) | Tests pass without performing those operations externally |
| Apply `fmt` to a script containing comments | Comments are preserved and checking produces the same result after formatting |

Verification across every target environment specified in [Distribution](../05-platform/05-01-distribution.md) is excluded from the first-release completion conditions (TODO-073 in docs/todo).

### In-house components versus existing OSS

[Provisional] Following the conflict-resolution criteria ([Goals and design principles](00-01-goals.md)), components of the language implementation are divided as follows. Here "in-house" means designed and implemented in this project without existing OSS; implementation is performed by LLMs.

| Component | Classification | Rationale |
|---|---|---|
| Type checker (Hindley–Milner type inference, type classes, effect checking) | In-house | Language core |
| Persistent collections | In-house | Language core |
| Lexer and parser | In-house | Target of substantive goal (studying language implementations) |
| Intermediate representations, bytecode, VM | In-house | Target of substantive goal |
| Diagnostics engine | In-house | Uses its own format-independent representation rather than LSP |
| Memory management (value reclamation, allocator, root enumeration) | In-house | Exception to the goals-and-principles boundary solely for memory management, because value layout, GC, and VM frame design tightly constrain one another and delegating GC to an external crate would omit a central learning subject |
| Decimal arithmetic (`Decimal`) | In-house | Neither language core nor a major part of the language implementation, but built in-house as an exception to enforce the scale and rounding rules ([Basic types semantics](../01-spec/01-04-types-basic.md)) in one place |
| Functionality wrapped by standard library (regex, JSON, CSV, time, Base64, SHA-256, OS randomness, and so on) | Existing OSS | Infrastructure outside the core and major stages; crates are specified in [Library structure](../03-interop/03-01-library-structure.md) |
| WASM runtime (Wasmtime) | Existing OSS | Infrastructure outside the core and major stages |
| Mapping between Benitoite types and WIT types, boundary value conversion | In-house | Checked integrally with language types and enforces language value invariants |

### Licenses of existing OSS dependencies

[Provisional] The language implementation and standard library are implemented on top of Rust (and its standard library), dual-licensed under MIT or Apache-2.0. Crates used by the standard library and permitted dependency licenses are specified in "Rust crates used" and "Dependency licenses" in [Library structure](../03-interop/03-01-library-structure.md).

Benchmark comparison targets are used only for measurement and are not included in deliverables.

All are permissive licenses requiring copyright notices and license texts in binary distributions, plus `NOTICE` contents for Apache-2.0 crates. [Provisional] The notice list is generated from modules actually linked into the distributed binary rather than maintained by hand, because licenses can change across versions. Presentation is specified in [Distribution](../05-platform/05-01-distribution.md).

[Decision] The repository license for the language implementation, standard library, bundled Agent Skill, language documentation, and design documents is dual-licensed under MIT or Apache-2.0 (`MIT OR Apache-2.0`). The copyright notice is `Copyright (c) 2026 tecogonaz and Benitoite contributors` ("License notices" in [Distribution](../05-platform/05-01-distribution.md)).

### Scope of formal verification

[Provisional] Formal verification for the first release consists of three stages:

| Stage | Contents |
|---|---|
| 0 | Write syntax, typing rules, and reduction rules of the core calculus in mathematical notation ([Core calculus and desugaring](../01-spec/01-12-core-calculus.md)) |
| 1 | Provide an executable semantics and search for counterexamples with randomly generated programs (not a proof) |
| 2 | Prove selected properties in a proof assistant |

[Decision] Stage 1 executable semantics uses the reference interpreter extended to the first-release scope: well-typed programs are generated randomly, executed on both the VM and the reference interpreter, and compared to find counterexamples ("Differential testing" in [Compiler testing strategy](../07-quality/07-03-compiler-testing.md)). When a counterexample reveals a bug in the rules of [Core calculus and desugaring](../01-spec/01-12-core-calculus.md), the rules are fixed.

[Decision] Stage 2 proves progress, preservation, and effect soundness of [Core calculus and desugaring](../01-spec/01-12-core-calculus.md) in Lean 4. Completion of Stage 2 is excluded from the first-release completion conditions. Scope, workflow, and correspondence with 01-12 are specified in [Formal semantics and verification](../07-quality/07-04-formal-semantics.md).

### Division of work from design to implementation

[Decision] LLMs implement the language implementation. The designer does not write implementation code by hand, instead reading LLM-written code and asking LLMs for implementation rationales when needed ([Goals and design principles](00-01-goals.md)). If design documents and implementation disagree, either the implementation is fixed with the language specification as authority or the design documents are revised.

[Decision] Implementation plans and source code of the language implementation live in the same repository as the design documents.
