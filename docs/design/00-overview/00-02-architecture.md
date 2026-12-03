# Architecture overview

## Purpose and scope

This chapter specifies the components that make up Benitoite (language specification, language implementation, libraries, toolchain, and deliverables) and the relationships among them. The contents of each component are specified in separate chapters; this chapter covers only which components depend on which and what information flows between them. The scope is the architecture of the first release.

## Background

This chapter builds on the division of roles specified in [Goals and design principles](00-01-goals.md): users decide the task and permitted operations, the language implementation checks conformance to type and effect rules, and LLMs handle authoring, modification, and diagnostic explanation.

## Specification

### Components

[Provisional] Benitoite consists of the following components:

| Component | Contents | Defining chapters |
|---|---|---|
| Language specification | Conditions for valid programs and their execution semantics; independent of implementation strategy | `01-spec/` |
| Language implementation | Program that checks and executes scripts according to the language specification; written in Rust | `02-impl/` |
| Libraries | `core` (`prelude`) and `std` | `03-interop/` |
| Toolchain | CLI, formatter, test runner, and bundled Agent Skill | `06-tooling/` |
| Deliverables | Packaging used to deliver the above to user environments | `05-platform/` |

Only the language specification is normative; all other components conform to it. If the behavior of the language implementation disagrees with the language specification, the language specification is authoritative and the language implementation is fixed.

The first release does not include external functions (WASM module functions), WASM plugins, an LSP server, an MCP server, or package management. After the first release, [Packages](../06-tooling/06-09-packages.md) and [External functions](../03-interop/03-10-external-functions.md) were added as experimental features.

### Boundary between language specification and language implementation

[Decision] The language implementation is written in Rust and implemented by LLMs. There is no phase to reconsider the implementation language after benchmarking. [Provisional] The execution strategy is an in-house bytecode VM (without JIT). Memory reclamation of language values is performed by the language implementation. [Decision] The first release manages language values with stop-the-world non-moving mark-sweep GC that can also reclaim cyclic values ("Memory management" in [Runtime](../02-impl/02-09-runtime.md)). This was chosen over enhanced reference counting. Rationale: Cyclic values can be reclaimed without adding a separate cycle collector.

So that the execution strategy can be replaced or the language implementation rewritten in another language without changing the language specification, `01-spec/` contains no descriptions dependent on VM, bytecode, or implementation-language types. For example, tail-call guarantees are specified in `01-spec/` as the observable property that deep tail recursion does not exhaust the stack, while how the VM achieves this is specified in `02-impl/`.

### Stages of the language implementation

[Provisional] The language implementation processes scripts through the following stages in order:

```text
Source loading ─ source bytes tagged with file IDs
  │
  ▼
Lexical analysis and parsing ─ AST with spans
  │
  ▼
Name resolution and module loading ─ dependency graph, resolved bindings
  │
  ▼
Type checking (inference, type class resolution, effect checking)
  │                                  ┌────────────────────┐
  ├─ Diagnostics from each stage ───▶│ Diagnostics engine │──▶ CLI
  ▼                                  └────────────────────┘
Desugaring to IR and pattern-match compilation
  │
  ▼
Bytecode generation
  │
  ▼
VM and runtime (IO executor, resource tracking)
```

Stages up through type checking are called "check", and subsequent stages are called "run". There is a check-only path (`check`) and a check-then-run path (`run`); execution is performed only on scripts that pass check. This enforces Design Principle 1 (report statically detectable errors before execution) structurally in the language implementation. In compiler tests, an alternative path executes intermediate representation on a reference interpreter instead of bytecode generation and the VM ("Checking and execution paths" in [Pipeline](../02-impl/02-01-pipeline.md)).

[Provisional] A span (source location) is a required field on every AST node. Nodes generated during desugaring also carry an origin span so diagnostics emitted at any stage can point to a source location. Handling of location information is specified in [Source management and spans](../02-impl/02-02-source-and-spans.md).

Data structures passed between stages, and the separation between a checked, compiled program and per-run state, are specified in [Pipeline](../02-impl/02-01-pipeline.md).

### Flow of diagnostics

[Provisional] Diagnostics are collected in the diagnostics engine in an output-format-independent internal representation, and the CLI converts them to output formats. The internal representation does not directly reuse LSP `Diagnostic`; it holds file ID, span, diagnostic code, secondary locations, and suggestions.

### Flow from script authoring to execution

[Provisional] In the first release, the user, LLM, and language implementation interact in the following order:

1. The user instructs the LLM on the task to perform.
2. The LLM writes a script and checks it with the language implementation. If checking fails, the LLM reads the diagnostics, fixes the script, and checks again.
3. The language implementation runs the script that passed checking.
4. The language implementation presents the execution result and failure reasons to the user.

Step 2 goes through CLI `check` and Step 3 through CLI `run`, with execution performed by the runtime of the language implementation.

[Decision] In the first release, the language implementation does not display required runtime permissions, does not ask for execution authorization, and does not reject operations during execution. Displaying permissions before execution, user authorization, and runtime rejection of unauthorized operations are not included in the first release ("Scope of guarantees" in [Goals and design principles](00-01-goals.md)).

### Placement of effects and permissions

[Provisional] Static tracking of effects, handlers giving meaning to effects, and runtime control over permitted operations (permissions) are treated as separate mechanisms. The first release includes the first two, placed in different components:

| Mechanism | Location | Defining chapters |
|---|---|---|
| Static tracking of effects | Type checker | [Effects](../01-spec/01-07-effects.md), [Type checker](../02-impl/02-05-typechecker.md) |
| Handlers | VM and runtime | [Effects](../01-spec/01-07-effects.md), [Virtual machine](../02-impl/02-08-vm.md) |

[Provisional] The first release has no runtime permission control and delegates restricting script reach and isolating hostile code to the sandbox of the harness running Agent Skills (containers or OS permissions). It does not assume a self-contained security boundary in the language alone. The division of responsibilities is specified in [Security model](../07-quality/07-01-security-model.md).

### Relationship between libraries and the language implementation

[Provisional] Libraries are organized into the following layers. External functions added after the first release provide bodies from import-free WASM components separately from the standard library. How the standard library is built (Benitoite source, Rust built-in functions, crate-wrapping functions) and the crates used are specified in [Library structure](../03-interop/03-01-library-structure.md).

| Layer | Contents | Relationship to language implementation |
|---|---|---|
| `core` / `prelude` | Language-specific types and persistent collections (`Option`, `Result`, ADTs, and so on) | Partially special-cased by the compiler |
| `std` | Idiomatic APIs for files, processes, text processing, and so on | Called from the VM as functions implemented in Rust |

The boundary between types/operations special-cased by the compiler (`Result`, `Option`, `IO`, and so on) and library code is specified in [Library structure](../03-interop/03-01-library-structure.md).

[Provisional] Operations with external effects go through the runtime's IO executor. In the first release, the only pathways with external effects are the standard library's IO and network functions, all of which pass through the IO executor as part of the language implementation. Rationale: Routing all external-effect pathways through one choke point ensures that operation controls added later cannot be bypassed.

### Relationship between the toolchain and the language implementation

[Provisional] Every tool in the toolchain shares the same checking stages (lexical analysis through type checking) and the same diagnostics engine as the language implementation. Separate parsers are not maintained per tool, because separate parsers would cause diagnostics for the same script to diverge across tools, leaving LLMs and users unable to tell which to trust. Because of this policy, the parser is required to preserve comments for the formatter. Details are specified in [Lexer and parser](../02-impl/02-03-frontend.md).

| Tool | Stages used |
|---|---|
| CLI `check` | Check |
| CLI `run` | Check and run |
| CLI `test` | Check and run (substituting test handlers) |
| CLI `fmt` | Lexical analysis and parsing (preserving comments) |

### Deliverables

[Provisional] The language implementation is designed to build as a single executable with no runtime dependencies. Build policies avoiding C library dependencies and supported platforms are specified in [Distribution](../05-platform/05-01-distribution.md). The first release does not include generating standalone executables with embedded scripts.

[Provisional] Language rules, `std` reference, and idioms are packaged as a dedicated Agent Skill bundled in the language implementation executable. How the language implementation is installed into environments running Agent Skills is specified in [Distribution](../05-platform/05-01-distribution.md), and the bundled Agent Skill is specified in [Agent Skills support](../06-tooling/06-06-agent-skills.md).
