# Design documents

Design documents for the functional scripting language Benitoite. The CLI command name is `benitoite`, and the script file extension is `.bnt`. The language implementation is written in Rust.

This English edition (`docs/design/`) is the authoritative master. The Japanese translation is placed in `docs/ja/design/` ([Japanese table of contents](../ja/design/README.md)); if the two disagree, this English edition governs.

These design documents describe only what the language implementation of the first release (`0.0.1`) implements. Unimplemented features, open questions, and unverified facts are tracked as items (`TODO-nnn`) in `docs/todo/`, a separate private repository held locally by the designer and excluded from the public repository.

## Structure and how to read

- `01-spec/` is the language specification. It defines only what constitutes a valid program and how it executes, independent of how the language implementation is built.
- `02-impl/` is the implementation design. It specifies how the rules in `01-spec/` are implemented.
- Chapters record current decisions, with short rationales appended immediately after as `Rationale: ...`. Considered alternatives and rejection reasons are recorded in per-change directories (`docs/YYYY-MM-DD-TODO-nnn_nnn_...-<change-name>/`, named per `AGENTS.md`) and archived under `docs/archive/` once completed.
- Sections added for the first release carry `(first release)` in their headings. Source comments, tests, and tools reference these headings by name.
- Chapter numbers are never compacted. Chapters whose topics were excluded from the first release (`02-12`, part `04`, `05-02`–`05-03`, `06-02`, `06-05`, `06-07`–`06-08`) remain gaps.

## Legend

- `[Decision]`: Agreed decision
- `[Provisional]`: Tentative default direction
- Notation such as `String.split(s, separator)` in function-summary tables indicates a function and its parameters rather than call syntax. In actual code, calls to ordinary functions with two or more parameters use named arguments, as in `String.split(s: s, separator: separator)`.

## Table of contents

### Overview (`00-overview/`)

| Chapter | Scope |
|---|---|
| [Goals and design principles](00-overview/00-01-goals.md) | Direction, scope of guarantees, goal priorities, target users, design principles, conflict-resolution criteria |
| [Architecture overview](00-overview/00-02-architecture.md) | Relationships among language specification, language implementation, toolchain, and deliverables |
| [Roadmap](00-overview/00-03-roadmap.md) | Version and codename, guarantees declared for the first release, first-release scope and completion conditions, in-house versus existing OSS, OSS licenses, formal verification scope, division of work |
| [Glossary](00-overview/00-04-glossary.md) | Definitions of technical terms used in these design documents |

### Language specification (`01-spec/`)

| Chapter | Scope |
|---|---|
| [Lexical structure](01-spec/01-01-lexical.md) | Character set, identifiers, keywords, literals, comments, whitespace and line-break rules |
| [Syntax](01-spec/01-02-syntax.md) | EBNF, operator precedence and associativity, expressions and statements, dot notation and pipes, named arguments and function types, partial-application placeholders |
| [Names, scopes, and modules](01-spec/01-03-names-modules.md) | Bindings, shadowing, visibility, modules and imports, root directory, standard library namespace, cyclic imports, initialization order |
| [Basic types semantics](01-spec/01-04-types-basic.md) | Value ranges and operations for integers, floats, decimals, strings, characters, booleans, and `Unit` |
| [Algebraic data types and pattern matching](01-spec/01-05-data-types.md) | ADT and record declarations and construction, prelude `Option`/`Result`/`List`, pattern kinds, exhaustiveness and unreachable branch checking |
| [Type system](01-spec/01-06-type-system.md) | Type inference, type annotations, contract names and deferred calls, type classes and coherence, mutable state and let-polymorphism |
| [Effects](01-spec/01-07-effects.md) | Effect annotations (`uses`) and checking, built-in effects, user-defined effects and handlers, rules active at each stage |
| [Evaluation semantics](01-spec/01-08-evaluation.md) | Expression and function evaluation (definition, application, partial application, recursion, conditionals, local bindings, entry point), stopping on runtime errors, strict evaluation, evaluation order, explicit laziness, tail-call guarantees |
| [Error handling](01-spec/01-09-errors.md) | `Result`/`Option`, absence of exceptions, mapping external library errors |
| [Resource management](01-spec/01-10-resources.md) | Resource scope syntax, release order, release on errors |
| [Concurrency](01-spec/01-11-concurrency.md) | Semantics, guarantees, and limits of adopted concurrency operations |
| [Core calculus and desugaring](01-spec/01-12-core-calculus.md) | Core language for defining semantics and rules for desugaring from surface syntax |

### Implementation design (`02-impl/`)

| Chapter | Scope |
|---|---|
| [Pipeline](02-impl/02-01-pipeline.md) | Processing stages and inter-stage data structures, inspection report extraction and pre-execution bound checking, VM reentrancy, execution strategy selection |
| [Source management and spans](02-impl/02-02-source-and-spans.md) | File IDs, source identification and hashes for inspection reports, spans, origin spans of synthetic nodes, location encoding conversion |
| [Lexer and parser](02-impl/02-03-frontend.md) | Parser implementation strategy, error recovery, AST structure, retaining comments and tokens |
| [Name resolution and module loading](02-impl/02-04-resolver.md) | Module identification and lookup, dependency graph, cycle detection, type-checking units, linking, initialization, incremental processing |
| [Type checker](02-impl/02-05-typechecker.md) | Constraint generation and unification, contract names and deferred calls, type class resolution and dictionary insertion, effect checking |
| [Intermediate representations and desugaring](02-impl/02-06-ir-and-lowering.md) | Core IR of the language implementation, desugaring, pattern-match compilation, optimizations in the first release |
| [Bytecode and code generation](02-impl/02-07-bytecode.md) | Instruction set, stack-based vs register-based, constant table, closure conversion |
| [Virtual machine](02-impl/02-08-vm.md) | Value representation, calling convention, tail calls, handlers and continuations, task switching, IO instructions, reference interpreter |
| [Runtime](02-impl/02-09-runtime.md) | Memory management, per-run state, built-in operations and handler tables, IO executor, task waiting and cancellation, resource tracking, value size limits, output buffering, interrupt requests, panic boundary |
| [Diagnostics engine](02-impl/02-10-diagnostics.md) | Diagnostic data model, error code system, conversion to adapters |
| [Script execution and embedding](02-impl/02-11-embedding.md) | Separating execution state, loading programs, single CLI execution, test execution, execution inputs and results, resource limits and interruption |

### Standard library (`03-interop/`)

This part specifies the structure and scope of the first-release standard library.

| Chapter | Scope |
|---|---|
| [Library structure](03-interop/03-01-library-structure.md) | How the standard library is built (Benitoite source, built-in functions, crate-wrapping functions), routing through the IO executor, crates and licenses, compiler-special-cased types and functions |
| [Standard library](03-interop/03-06-stdlib.md) | Standard library namespace and prelude scope, basic-type and collection functions, checked length/index/non-empty list, `Log` and `SourceLocation`, standard type classes, persistent collection APIs and internal design |
| [IO modules](03-interop/03-07-io-modules.md) | Modules under `Benitoite.IO` (`Console`, `File`, `Process`, `Clock`, `Random`), external commands and shell, file resource types, mapping between `IOErrorKind` and functions |
| [Text and data processing](03-interop/03-08-text-and-data.md) | `Path`, `Json`, `Regex`, `Csv`, `Time`, `Encoding`, `Hash`, recursive/polymorphic external derivation, declaration inventory and semantic hash v4 / v3 records |
| [Network modules](03-interop/03-09-network.md) | Modules under `Benitoite.Network` (`Http`), HTTP server and client, failure kinds, crates used |
| [External functions](03-interop/03-10-external-functions.md) | External function and external type declarations, path bases, loading and type matching, execution, limits, failures, and freeing external-type values |

### Distribution and platform (`05-platform/`)

| Chapter | Scope |
|---|---|
| [Distribution](05-platform/05-01-distribution.md) | Release format and public repository, supported environments, building from source, licenses and third-party OSS notices, compatibility policy |

### Toolchain (`06-tooling/`)

| Chapter | Scope |
|---|---|
| [CLI](06-tooling/06-01-cli.md) | Subcommands (`run` / `check` / `test` / `fmt` / `skill` / `package`), version and capability queries, non-executing inspection reports, pre-execution effect bound checking, directory invocation, shebang, reserved names, options, standard IO, exit status |
| [Formatter](06-tooling/06-03-formatter.md) | Canonical form (inter-token spacing, indentation, comments, blank lines, line endings and characters, multiline strings), input representation, post-format verification, handling syntax errors and standard library source, testing |
| [User program testing](06-tooling/06-04-test-runner.md) | Test functions and `Assert`, substituting built-in operations, running and reporting tests, non-executing checks and contract reports, pre-execution effect bound checking, pure generation/shrinking and property trials |
| [Agent Skills support](06-tooling/06-06-agent-skills.md) | Bundled Agent Skill layout and generation, installing and retrieving bundled documents via `skill`, pre-execution confirmation procedure, Skill evaluation, language docs and Japanese translations |
| [Packages](06-tooling/06-09-packages.md) | `package.bnt`, language version, dependency resolution, package layout, content hash, `benitoite package` |

### Quality and non-functional requirements (`07-quality/`)

| Chapter | Scope |
|---|---|
| [Security model](07-quality/07-01-security-model.md) | Threat model, guarantee scope of effects and handlers, preconditions for guarantees, division of responsibilities with harness sandboxes |
| [Performance](07-quality/07-02-performance.md) | Performance targets, benchmark suite, comparison languages, measured metrics, measurement environment and records, performance gates, first-release completion measurements |
| [Compiler testing strategy](07-quality/07-03-compiler-testing.md) | Test design principles, golden tests, type checker and VM tests, differential testing between reference interpreter and VM, fuzzing, checking specification examples, implementation conventions and static checks, mapping acceptance examples to specification sections |
| [Formal semantics and verification](07-quality/07-04-formal-semantics.md) | Formal verification stage 2 targets (progress and preservation of core calculus, effect soundness), workflow, tooling (Lean 4), formalization assumptions, correspondence with core calculus and desugaring, reviews |

### Appendix (`08-appendix/`)

| Chapter | Scope |
|---|---|
| [Implementation language comparison](08-appendix/08-01-implementation-language-comparison.md) | Comparison justifying Rust as the implementation language (Go, Zig, Swift, Haskell) |
| [Prior art index](08-appendix/08-02-prior-art.md) | Referenced languages and implementations and reasons for reference (philosophical influence, language design references, implementation/infrastructure prior art) |
| [Language surveys](08-appendix/08-03-language-surveys.md) | Survey results of other languages informing syntax and semantics decisions (primary-source-verified facts and unverified items) |
| [Functional language syntax comparison](08-appendix/08-04-fp-syntax-comparison.md) | Side-by-side comparison of Benitoite core syntax with OCaml, F#, Haskell, Elm, Gleam, Rust, Flix, Scala 3, and Roc (with code examples per language) |
