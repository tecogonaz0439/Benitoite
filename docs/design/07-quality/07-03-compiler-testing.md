# Compiler testing strategy


## Purpose and scope

This chapter specifies test design principles, golden tests, type checker and VM tests, fuzzing, checking specification examples, and implementation conventions and static checks. It also covers the policy for mapping acceptance examples listed as roadmap completion conditions to specification items.

Searching for counterexamples with randomly generated well-typed programs is carried out as stage 1 of formal verification ("Scope of formal verification" in [Roadmap](../00-overview/00-03-roadmap.md)). Only its key points are written in "Differential testing" below. For external functions added as experimental features after the first release, `testdata/external/` golden tests in `benitoite-cli` verify declaration matching, execution, and failures, while `tests/external_signals.rs` verifies process-wide signals and interruption.

## Background

Compiler tests are written with Rust's standard testing framework and run via `cargo test`. Tests do not launch the language implementation as a separate process; they invoke the language implementation's Rust API directly to check and run programs. However, the following process-wide behaviors cannot be verified through the API and are instead verified by tests that launch the CLI as a separate process:

- Setting the panic hook and the order in which internal error reports are written to standard error ("Panic boundary" in [Runtime](../02-impl/02-09-runtime.md)). That test triggers a panic intentionally via the development environment variable `BENITOITE_DEV_PANIC`.
- Behavior upon receiving an interrupt request (`SIGINT`, `SIGTERM`), specified in "Interrupt request testing (first release)" below.

Tests calling the API run with the same IO implementation as production. Standard output and standard error are captured in memory, and files are placed in a per-test temporary directory used as the working directory. External commands are actually launched, and network operations are actually performed ("HTTP testing (first release)" below). The only components swappable for test implementations are the scheduler component that chooses the next task to advance, the clock, execution of work submitted to worker threads ("Ordered scheduler and virtual time (first release)" below), and the network failure table ("HTTP testing (first release)" below).

## Specification

### Test design principles

[Decision] Compiler tests are written according to the following principles, aligned with Vladimir Khorikov's *Unit Testing Principles, Practices, and Patterns* (Japanese translation: *Tantai Tesuto no Kangaekata/Tsukaikata*). New tests are added only after passing the creation gate of the project's `test-audit` skill (`.claude/skills/test-audit/`). This summary of the book has not been verified against the corresponding passages of the original text (TODO-160 in docs/todo).

[Provisional] The principles are as follows:

- **Test value**: Tests carry maintenance cost. Value is judged along four pillars: protection against regressions, resistance to behavior-preserving refactoring, fast feedback, and readability. Resistance to refactoring is not traded away for other properties.
- **What to verify**: Verify observable behavior and do not verify implementation details. In the language implementation, observable behavior consists of the results returned by public functions and types of each stage, diagnostics, and script output and exit status. Private functions within stages and internal ordering of intermediate data are not verified.
- **Unit of testing**: The unit of testing is a unit of behavior, not a class or function. Stages and types inside the language implementation are not replaced with test doubles.
- **Where test doubles are used**: Test doubles are used only for dependencies outside the language implementation that it does not manage (files, processes, standard output, environment variables, etc.). In the language implementation, this corresponds to the swappable components listed in "Background" above (the task-choosing component, clock, worker-thread job execution, and network failure table). Files, processes, and standard output are not replaced; they are isolated via temporary directories and output capture.
- **Verification priority**: Prioritize output-based verification first, state-based verification second, and communication-based verification last. Because most stages of the language implementation are functions without external effects, they can be written as output-based tests.
- **Coverage**: Do not treat coverage as a target. Use coverage only as a cue to find under-tested areas.
- **Test structure**: Organize tests into three sections: Arrange, Act, and Assert. Add similar cases as rows of a table-driven (parameterized) test.
- **Ownership boundaries**: Protect each contract with a single test at the most suitable boundary. Add a test at another layer only when that layer carries a distinct risk. The three ownership boundaries are:
  1. Public functions and types of each stage of the language implementation (module loading, lexical analysis, parsing, name resolution, type checking, desugaring, decision-tree lowering, code generation, VM, VM scheduler, runtime, formatter). The runtime includes persistent collections, and tests checking lists against a simple model use those public functions as their boundary. Private functions within a stage are not boundaries. However, the entry point of the heap's internal layer (`runtime::heap::core`) is a test boundary for verifying `unsafe` invariants.
  2. CLI golden tests.
  3. Specification example checks and differential testing against the reference interpreter.
- **Regression tests**: Before adding a test when fixing a bug, confirm that it fails on the unfixed code and passes after the fix.

[Decision] The ownership boundaries are the three listed above. Ownership boundaries are specified in this chapter, and the "Ownership boundaries" ("持ち主の境界") section of the `test-audit` skill states the same content. If the two diverge, this chapter is authoritative and the skill is updated.

[Provisional] As tests accumulate, low-value tests are pruned periodically following the audit procedure of `test-audit`. Pruning takes place at the end of a change.

### Test kinds

[Provisional] Compiler tests are built on the following kinds:

| Kind | Content |
|---|---|
| Per-stage unit tests | Verify lexical analysis (including newline handling), parsing (AST shape and error recovery), name resolution, type checking (constraints and diagnostics), desugaring, decision-tree lowering, code generation, VM instructions, and runtime per stage using Rust tests |
| Golden tests | Run `check` or `run` on a script and compare the result against expected output files |
| Differential testing | Run the same script on the reference interpreter and the VM and compare their results |
| IO mode tests | Run the same script under both IO modes and compare their results |
| Core IR checking | Verify that desugaring output type-checks under the typing rules of the core calculus |
| Fuzzing | Verify that checking stages of the language implementation suffer no internal errors on arbitrary input |

### Test kinds (first release)

[Provisional] In the first release, the kinds above are extended as follows and two new kinds are added. Details for each row are specified in the section named in the right-hand column.

| Kind | Additions in the first release | Details |
|---|---|---|
| Per-stage unit tests | Module loading (discovering files under the root directory, diagnostics for cyclic imports), decision-tree lowering including pattern extensions, formatter, VM scheduler, and runtime persistent collections. The scheduler is verified with a scheduler whose switch order can be specified ("Task switching" in [Virtual machine](../02-impl/02-08-vm.md)). Lists are compared against a simple model | "Tests required by other chapters (first release)" below |
| Golden tests | Multi-module scripts, `test`, `fmt`, and `fmt-check` modes, and CLI options. Formatter properties are verified on every `check` and `run` test | "Golden test format (first release)" below |
| Differential testing | Randomly generated well-typed programs | "Differential testing" below |
| IO mode tests | Scripts containing operations that suspend tasks | "IO mode testing" below |
| Core IR checking | Typing rules of the core calculus first-release extensions ("First-release extensions" in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md)) | "Core IR checking" below |
| Fuzzing | Module loading (multi-file inputs) and formatter | "Fuzzing" below |
| Interrupt request testing (newly added) | Launch the CLI as a separate process and send signals | "Interrupt request testing (first release)" below |
| HTTP testing (newly added) | Loopback communication within a single script | "HTTP testing (first release)" below |

### Golden tests

[Decision] Golden tests place a script file alongside its expected-result files. A mode is provided to rewrite expected-result files with actual results.

[Provisional] Tests are placed under `testdata/` in `benitoite-cli`, organized into category directories (`lexical`, `syntax`, `names`, `types`, `effects`, `patterns`, `eval`, `io`, `acceptance`, etc.). Each test consists of the following files sharing a base name with different extensions:

| File | Content | Required |
|---|---|---|
| `<name>.bnt` | Script | Required |
| `<name>.mode` | One of `check`, `run`, `test`, `fmt`, or `fmt-check` | Required |
| `<name>.exit` | Expected exit status ("Exit status" in [CLI](../06-tooling/06-01-cli.md)) | Required; may be omitted when rewriting expected outputs |
| `<name>.stdout` | Expected standard output | For `run` and `test` |
| `<name>.stderr` | Expected standard error written by the script and `main`'s `Result.Error` string | When `run` writes to stderr |
| `<name>.diag.json` | Expected diagnostics, runtime errors, and resource exhaustion reports, one JSON object per line ([Diagnostics engine](../02-impl/02-10-diagnostics.md)) | When reports are emitted |
| `<name>.args` | Command-line arguments passed to the script, one per line | Optional |
| `<name>.stdin` | Byte sequence supplied to the script's standard input; empty if absent | Optional |
| `<name>.files/` | Files and directories copied into the test's temporary directory (working directory) | Optional |
| `<name>.text.stderr` | Expected text-format diagnostics | Optional; placed only in tests verifying text formatting |
| `<name>.text.stdout` | Expected text-format standard output (`test` reports) | Optional for `test`; placed only in tests verifying text formatting |

Diagnostics are compared in JSON format, requiring exact agreement on message, code, primary span, secondary spans, notes, and suggestions. Text-format presentation is verified via `.text.stderr` on a small number of tests.

Leading comments in the script record the specification items verified by the test (such as `// spec: 01-05 Exhaustiveness checking`). A single test may verify multiple items.

### Golden test format (first release)

[Decision] In the first release, golden test layout and modes are extended as follows. Files in the table above continue to be used as before.

| File | Content | Required |
|---|---|---|
| `<name>/` | Directory placed in place of `<name>.bnt`, containing the starting file `main.bnt` and modules it imports. The directory is passed to the language implementation ("Specifying directories (first release)" in [CLI](../06-tooling/06-01-cli.md)). Expected files are placed next to the directory | Either `<name>.bnt` or this directory |
| `<name>.mode` | One of `test`, `fmt`, or `fmt-check` in addition to `check` and `run` | Required |
| `<name>.options` | CLI options (such as `--deny-warnings`), one per line | Optional |
| `<name>.formatted` | Expected formatting result; for a directory script, a directory `<name>.formatted/` with the same layout | For `fmt` |

A `.formatted` file with no corresponding source script, or a `.formatted` placed on a case whose mode is not `fmt`, is treated as an error by the runner. When rewriting expected outputs with `BENITOITE_BLESS=1`, such files are deleted. When rewriting, `.exit` may be absent, and the actual exit status is written. A `fmt` test whose idempotence check fails does not have its expected output rewritten.

What is verified for each mode is as follows:

| Mode | What is verified |
|---|---|
| `test` | Exit status, test result reports and summary in `.stdout` ("Reporting results" in [User program testing](../06-tooling/06-04-test-runner.md)), and checking error diagnostics |
| `fmt` | That formatting output matches `.formatted` and that re-formatting the actual output leaves it unchanged (idempotence). Files that cannot be formatted due to syntax errors are excluded from the idempotence check. Formatting runs on a copy in the test's temporary directory and does not alter the original file |
| `fmt-check` | Exit status and standard error when `--check` is specified |

[Decision] For every `check` and `run` golden test, the test runner automatically verifies the following two properties:

- Running `check` on the `fmt` output produces the same diagnostics as the original script.
- Applying `fmt` twice leaves the output unchanged on the second pass (idempotence).

[Provisional] Because formatting changes spans, diagnostic equality is checked by comparing the sequence of diagnostic codes and messages without comparing spans. Scripts with syntax errors are excluded from these two checks because `fmt` does not rewrite them.

[Provisional] In the first release, the following category directories are added:

| Category | Main content |
|---|---|
| `modules` | Modules and imports, visibility, root directories, and running by specifying a directory |
| `traits` | Type class declarations and implementations, constraints, and superclasses |
| `handlers` | User-defined effects and handlers, and substituting built-in operations |
| `concurrency` | Tasks, `TaskGroup`, cancellation, and failure propagation |
| `network` | HTTP server and client ("HTTP testing (first release)" below) |
| `stdlib` | Functions of standard library modules |
| `warnings` | Warnings and `--deny-warnings` ("Warning tests (first release)" below) |
| `test` | `test` mode |
| `fmt` | `fmt` and `fmt-check` modes |

[Provisional] Scripts in `concurrency` and `network` tests are written so that output order does not depend on task-switching timing (for example, printing after receiving the result of `Task.all`). Task-switching order itself is verified in per-stage unit tests using a scheduler whose switch order can be specified ("Task switching" in [Virtual machine](../02-impl/02-08-vm.md)).

### Differential testing

[Decision] Differential testing runs the same program on both the reference interpreter and the VM and compares their results. The reference interpreter shares no value implementation with the VM, because sharing would cause bugs in value implementation to appear identically in both and escape differential testing. However, built-in function bodies call the same implementation in the reference interpreter as in the VM ("Reference interpreter" in [Virtual machine](../02-impl/02-08-vm.md)). Therefore, differential testing finds bugs in evaluation, value representation, heap, and VM, and does not find bugs in built-in functions. Built-in functions are verified by per-function unit tests. However, the seven `Task` and `TaskGroup` built-in functions that only assemble responses are verified by script acceptance tests, with only independent boundary conditions (deadline normalization in `Task.withTimeout`) covered by unit tests.

[Provisional] Differential testing covers `run` golden tests and benchmarks from [Performance](07-02-performance.md) (with reduced inputs) that do not use task-spawning built-in functions. Tasks are not part of the core calculus, and the reference interpreter does not execute task-spawning built-in functions ("Scope of the reference interpreter" in [Intermediate representations and desugaring](../02-impl/02-06-ir-and-lowering.md)).

[Decision] Sharing of ordinary values is not treated as a reason to exclude a case from differential comparison. At the bridging boundary, reusing the same object across arguments and sharing in return values are verified independently. Constructor tag and kind distinctions, rejection of cross-call generations, and re-reading after collection are also checked. Deep shared inputs compare VM and reference evaluation via small integer or boolean observations, without mixing full structural equality re-traversal into bridging checks. Post-copy appends on `String`, `Bytes`, and `List` builders are checked against independent string, byte-sequence, and sequence expectations for both the real host snapshot and shared children, and verified again after GC. Abstract store theorems alone are not treated as evidence of physical representation.

Per-reason counts and names of cases excluded from differential comparison, as well as counts and names of cases excluded from golden tests under the forced-collection configuration, can be checked in `golden-summary.txt` under `CARGO_TARGET_TMPDIR` (`golden-summary-gc-stress.txt` under forced collection). The summary of the last run is retained, with that run's filter and selected count recorded at the top of the file.

[Provisional] Comparisons check standard output and standard error contents, how execution ended (whether it finished with a value or halted with which kind of runtime error), and the runtime error span. Golden test scripts expected to halt due to resource exhaustion are excluded from comparison. Benchmarks are required to end normally (with a value), and halting due to resource exhaustion is also treated as a failure. Golden tests expected to halt with an implementation limit (`L` code: expected exit status 2 and expected diagnostics containing an `L` code) are likewise excluded from comparison, because implementation limits are not part of the abstract machine rules. Hitting an unexpected implementation limit fails differential testing. Halting in the reference interpreter with an internal error (`Stop::Internal`) also fails differential testing. When results disagree, the rules of [Core calculus and desugaring](../01-spec/01-12-core-calculus.md) are consulted to determine which side is wrong.

[Provisional] `list_hof_long`, which runs standard library higher-order functions on a long list, is excluded from differential comparison. Rationale: The reference interpreter converts the entire argument and result lists on every built-in function call, and `List.map`, `filter`, and `fold` call built-in functions (`get`, `append`) per element; from the code, per-call conversion is proportional to list length and total conversion for this case is estimated to be quadratic in length. In a 2026-10-12 measurement, even an implementation reading only required roots and budgeting collections hit the 300-second limit without finishing differential comparison on 50,000 elements. The reference interpreter prioritizes simplicity, and this case's result is verified by the VM-side golden expectation.

Except under the forced-collection configuration, this case still undergoes comparison of the two CLI IO modes and core IR checking.

[Decision] Randomly generated well-typed programs are added as differential testing targets. This constitutes stage 1 of formal verification, using the reference interpreter as an executable semantics. When a counterexample reveals an error in the rules of 01-12, the rules are fixed ("Scope of formal verification" in [Roadmap](../00-overview/00-03-roadmap.md), [Formal semantics and verification](07-04-formal-semantics.md)).

[Decision] As differential testing for desugaring, the language implementation's desugaring and Lean's desugaring—for which property 1 is proved ([Formal semantics and verification](07-04-formal-semantics.md))—are verified to produce identical core terms on the same inputs. Inputs are golden test inputs and randomly generated programs (1,000 cases with a fixed seed, configured to use only syntax within the scope of the formalization). The language implementation exports elaborated surface syntax and desugared core IR to JSON (integration test `tests/desugar_export.rs` in `benitoite-cli`), and the Lean executable compares against Lean's desugaring result. Before comparing, variable names and numbers, `match` row and branch representations, and uncompared auxiliary metadata (type annotations, origins, lambda IDs, and parameter names) are normalized. The exporter sets the type annotation of `return` and `match` at positions where the language implementation's desugaring moves them with the function's return type (positions propagating from a `with` body in tail position) to the function's return type (01-12 "Elaborated surface syntax and surface typing"). Definitions containing elements outside the scope of the formalization are counted as out of scope together with the element names. `scripts/check-formal.sh` in `BenitoiteFormal` runs this end-to-end and fails if any in-scope definition disagrees. Rationale: Because property 1 is a theorem about Lean's desugaring, it says nothing about the language implementation unless the language implementation's desugaring is confirmed to agree with Lean's.

[Decision] To connect the properties proved for Lean's procedures and checking functions in formalization stage E ([Formal semantics and verification](07-04-formal-semantics.md)) to the language implementation, the following four checks are included in `scripts/check-formal.sh` in `BenitoiteFormal`. Except for the fourth check (differential testing of the exhaustiveness procedure), inputs are the well-typed subset of the desugaring differential testing inputs (258 golden test inputs and 1,000 random programs). Rationale: Because stage E theorems are about Lean definitions, they say nothing about the language implementation unless its decisions and outputs are confirmed to match Lean's definitions per input.

- Built-in function table check (Lean executable `builtinCheck`): exports the language implementation's table of built-in function and data type declarations per input, verifying that every built-in function and constructor used by the input appears in the table and converts to Lean's representation, and that the type summaries derived by Lean from declarations (whether an equality type or key type) match the language implementation's export (about 93,000 entries).
- Exhaustiveness check on well-typed programs (`coverageProgramDiff`): adds the type of the matched expression and whether each branch has a guard to the desugaring export, verifying for all `match` expressions (about 16,000) and binding statements with patterns on the left-hand side (about 6,000) that Lean's procedure judges them exhaustive with no unreachable alternatives and judges binding left-hand sides as always matching. Matches synthesized by desugaring for `try` and record updates do not correspond to type-checker exhaustiveness checking and are excluded.
- Checking type-checker output (`surfaceCheckAll`): checks user function definitions and implementations (about 49,000) with Lean's surface-checking function. When all branches of a `match` in tail position exit, the type checker can leave an unresolved type in the annotation as the default type; in this case only, the annotation is replaced with the function's return type before checking, and the replacement count is compared against the export record (because the branch value is unused, the annotation carries no meaning). Definitions using built-in functions whose types cannot be converted to Lean's representation (`Task.await`, `TaskGroup.spawn`) are counted as out of scope.
- Differential testing of the exhaustiveness procedure (`coverageDiff`): integration test `tests/coverage_export.rs` in `benitoite-cli` generates 10,000 random types (including data type declarations) and branch sequences with a fixed seed, adds 20 boundary inputs (same shapes as golden tests expecting exhaustiveness errors, extremes of `Integer`, boundaries around `Character` surrogates, and list-length boundaries), and exports the results of calling the language implementation's exhaustiveness check directly. The Lean executable compares exhaustiveness, counterexample strings, positions of unreachable alternatives, covering branches, whether a binding left-hand side always matches, and its counterexample. Because inputs expecting exhaustiveness errors fail type checking and do not appear in the desugaring export, they are compared by this differential test. The export records the number of hits on the language implementation's exhaustiveness work budget ("Post-body checks" in [Type checker](../02-impl/02-05-typechecker.md)) and the maximum work of a single check, failing if the budget hit count is nonzero, since budget-hit inputs produce no result from the language implementation and cannot be compared with Lean.

The script fails if any of the four checks shows a discrepancy between the language implementation and Lean, if a Lean procedure runs out of fuel, or if loading an export fails. As of 2026-10-11, discrepancies and fuel-exhaustion counts are 0. The type-checking bugs that the language implementation accepted up through 0.0.2 (`return`, `try`, and `resume` inside placeholder arguments) are checked by golden inputs that expect the language implementation's diagnostics (E0401, E0441, and E0509). No Lean example currently checks that the checking function rejects these forms (TODO-388 in docs/todo).

[Decision] Interval analysis comparison is also included in `scripts/check-formal.sh` in `BenitoiteFormal`. While retaining the existing six entry points (desugaring, built-in table, ordinary coverage, program coverage, `surfaceCheck`, `surfaceCheckAll`) and each independent exchange, it compares the five profiles of the independent `interval-corpus`, Rust/Lean analysis of all relevant definitions in real source, and the evaluation relation against the real VM on closed target inputs. Normal type checking, out-of-analysis-scope, `Top`, budget stop, unstarted, and undiscovered states are separated, verifying per-key candidates and merged user-facing warnings as well as operation counts, peak simultaneous retention, stop locations, and classifications. Counts are not mixed between independent expectations and real-source expectations, nor between evaluation-relation comparisons and VM checks against independent expectations. Concrete scope is specified in "Standalone exchange reader for interval analysis" in [Formal semantics and verification](07-04-formal-semantics.md#standalone-exchange-reader-for-interval-analysis).

Full comparison stores interval outputs in `target/interval-diff/run-ID/` of the language implementation's working tree, separate from desugaring and exhaustiveness. Output destinations outside that working tree, including ones inside `BenitoiteFormal`, are rejected. Pre-run input hashes and post-run hashes and counts of all inputs and reports across the three output destinations are recorded in a manifest and verified by reading back at the end. Missing correspondences for any relevant definition, mismatches, empty comparisons, all-`Top`-only agreement, or depth-based analysis exclusions are not treated as success. Public-use inputs directly calling `Log.formatRecord` are also verified against reports and input hashes of the existing six entry points. Output destinations and saved artifacts are documented in the "Checks" section of [README.md in `BenitoiteFormal`](https://github.com/tecogonaz0439/BenitoiteFormal/blob/v0.0.15/README.md#checks). Rationale: Building Lean alone does not verify the connection between Rust analysis and evaluation, and partial entry-point success alone cannot detect missing inputs or stale reports mixed in.

Reasoned exclusions allowed in the all-definitions interval manifest are out-of-exchange range variables (`outsideRangeVariable`) and generated constructor-predicate functions (`outsideGeneratedTester`). Original definition and all alternate-body names are preserved, confirming that discovery and observation align for all bodies, candidates are empty, and ordinary integer intervals are only `Top` or `Bottom`. Remaining bodies are re-run from the original entry state including consumption, retention, and peak retention of excluded bodies, and comparison counts are tallied from bodies compared with Lean. Negative cases corrupt each of the four observation fields for every allowed reason and also verify rejection of unknown reasons. Detailed acceptance conditions are specified in "Resource record verification" in [Formal semantics and verification](07-04-formal-semantics.md#resource-record-verification).

Links between full cases and independent programs are stored as an index carrying relative paths to original files, without copying material, manifest, reader corpus, or observation bodies. Both the index and referenced files are included in pre- and post-run hash verification. Full JSON passed to Lean in real-source comparison is retained gzip-compressed after execution. Counts of compared inputs, expectations, and reports are not reduced for compression.

[Decision] The comparison of the Thompson automaton used for run-time whole-text matching of `String.matches` with its Lean model runs as the separate stage `regex-nfa` of `scripts/check-formal.sh` in `BenitoiteFormal`. For finite samples of patterns, directly built syntax trees, and strings, it compares the parse results, the constructed instructions, class membership, the state lists and their acceptance, and the final match results. Because the export is built from the language implementation's sources, previous results are not reused. The scope of the comparison is specified in "Scope of the formalization with refinements" in [Formal semantics and verification](07-04-formal-semantics.md#scope-of-the-formalization-with-refinements).

[Provisional] Full export tests carry `#[ignore = "formal: ..."]` and are run by `scripts/check-formal.sh` in `BenitoiteFormal`. The four interval-specific exports (`identity`, `manifest`, `range`, `vm`) are ordinary tests that the same script runs once each into separate output destinations. The automaton export `nfa_dump_for_formal_comparison` in `benitoite-core` is an ordinary test that writes its output only when the environment variable `BENITOITE_NFA_DUMP` names an output file and otherwise does nothing; the stage `regex-nfa` runs it. Compatibility invocations without a level (`long`/`full` with `--include-ignored`) also run the exports, verifying only that export finishes without an internal error. `long_only` under the new levels does not select `formal` targets. Wall-clock times of full comparisons are recorded per relevant state. Rationale: Comparison requires the Lean toolchain and is therefore separated from routine Rust checks (07-04 "Tools and locations").

### IO mode testing

[Provisional] All `run` golden tests are executed under both IO modes (direct call and request-response; [Runtime](../02-impl/02-09-runtime.md)), verifying that both modes match expected outputs.

[Provisional] In both modes, built-in operation responses include "wait", moving the waiting task to the scheduler's wait table and returning it to the runnable task queue once the operation completes ("IO executor" in [Runtime](../02-impl/02-09-runtime.md)). Agreement of these transitions across both modes is verified by running `concurrency` and `network` `run` tests under both modes.

In differential checking with formalization, all inputs are exported to corpus 15, type-table and program-coverage sidecar 7, and independent coverage inputs (version 4 for corpus and accompanying type table and program coverage), and compared across the six official entry points (`desugarDiff`, `builtinCheck`, `coverageDiff`, `coverageProgramDiff`, `surfaceCheck`, `surfaceCheckAll`). Input identifiers, exclusion reasons, in-scope definition counts, and out-of-scope reasons are verified against the manifest. Inputs with corrupted names, spans, holes, or insertion metadata are confirmed to be rejected as intended contract errors.

### Core IR checking

[Provisional] For every script that passes through desugaring in golden tests and differential testing, the desugaring output is passed to the core IR checker ([Intermediate representations and desugaring](../02-impl/02-06-ir-and-lowering.md)) to verify that it type-checks. Failure to type-check fails the test as an internal error.

### Testing absence of cascading diagnostics

[Provisional] Type checking continues checking inside function bodies after an error ([Type checker](../02-impl/02-05-typechecker.md)). To verify this, the following golden tests are included:

- A script with multiple independent type errors in a single function, verifying that all errors are reported.
- A script where a single error can propagate into the types of later expressions (such as reusing a variable with an erroneous type multiple times), verifying that only the first error is reported.

Because expected files hold the full list of diagnostics, any extra diagnostic fails the test.

### Fuzzing

[Provisional] Using `cargo-fuzz`, arbitrary byte sequences and mutations of existing test scripts are fed to lexical analysis, parsing, name resolution, and type checking. The properties verified are:

- No internal error occurs (Rust panic or internal error report).
- Every diagnostic's span lies within the source bounds.
- Any script judged error-free passes through desugaring and code generation without internal errors.

[Provisional] In the first release, the following two targets are added to fuzzing:

- Module loading: multi-file inputs (sequences of file-name and content pairs) are loaded as if placed under a root directory and run through type checking. The properties verified are the same three as above.
- Formatter: `fmt` is applied to arbitrary inputs, verifying that no internal error occurs, that idempotence holds for inputs without syntax errors, and that `check` diagnostics match before and after formatting (compared by the same rule as "Golden test format (first release)" above).

[Provisional] The fuzzing crate is placed in `fuzz/` in the repository. `cargo-fuzz` uses libFuzzer and requires a nightly Rust compiler ([Rust Fuzz Book](https://rust-fuzz.github.io/book/cargo-fuzz/setup.html)). Because all other checks run on stable Rust, `fuzz/` is excluded from the Cargo workspace and only fuzzing runs on nightly.

[Provisional] Fuzzing is not included in the completion checks below and is run separately. Short runs use `scripts/fuzz-short.sh`, which runs `scripts/fuzz-seed.sh` to copy golden test scripts as mutation seeds and then runs each target for a short time. Long runs are performed separately per target with specified durations.

### Tests required by other chapters (first release)

[Decision] For `try` failure actions, syntax and formatting boundaries check actions, messages, newlines, and re-parsing, while type checking checks return values, `Show`, message purity, and `Process.Exit`. Single evaluation of `die`'s input, non-evaluation on the success side, message-before-`Show` order, discarding information after a handler, Direct/Request results, and child-task cancellation and release are verified at their respective public execution boundaries. Because purity of messages and single evaluation of their display (`Show`) cannot be distinguished from results alone, they are also verified via `let` on the failure side of independent expected core IR. CLI and the test runner verify text/JSON report ordering, single reporting, exit status, and continuation to subsequent tests. These divide responsibility with the type-preservation proof while preserving checks for bare `try` success and failure.

[Provisional] Verification delegated by other chapters to compiler tests is handled by the following tests:

| What is verified | Requesting chapter | Test kind |
|---|---|---|
| Every standard library source module passes name resolution and type checking without error; every `@builtin` name exists in the built-in function table and its declared type matches the Rust implementation | "Storing standard library source" in [Name resolution and module loading](../02-impl/02-04-resolver.md) | Per-stage unit tests (name resolution and type checking) |
| Constructor tag constants held by built-in function implementations match the declaration order of types in standard library source | "Compiled program" in [Bytecode and code generation](../02-impl/02-07-bytecode.md) | Per-stage unit tests (code generation) |
| Built-in functions return results, runtime errors, and responses matching the semantics specified in [Standard library](../03-interop/03-06-stdlib.md) and elsewhere; because the reference interpreter calls the same built-in function implementations as the VM, differential testing cannot cover this | "Reference interpreter" in [Virtual machine](../02-impl/02-08-vm.md) | Per-stage unit tests (runtime built-in functions), written per built-in function; the seven `Task` and `TaskGroup` functions that only assemble responses are verified by script acceptance tests |
| Task switching, waiting, and cancellation behavior | "Task switching" in [Virtual machine](../02-impl/02-08-vm.md) | Per-stage unit tests (VM scheduler), using a scheduler whose switch order can be specified so each switch point picks tasks in a test-supplied order |
| Both IO modes produce identical results including task waiting | "IO executor" in [Runtime](../02-impl/02-09-runtime.md) | IO mode tests |
| Sequences of list operations produce the same element order and length as a simple model (Rust's `Vec`), and no function mutates its argument list | "Internal representation of List" in [Standard library](../03-interop/03-06-stdlib.md) | Per-stage unit tests (runtime persistent collections) |
| Sequences of `Map` and `Set` operations produce the same contents and key order as a simple model (Rust's `BTreeMap` and `BTreeSet`); tree balance conditions are checked via `debug_assert!` rather than tests | "Map and Set (first release)" in [Standard library](../03-interop/03-06-stdlib.md) | Per-stage unit tests (runtime persistent collections) |
| Standard library source is in canonical form (unchanged by formatting) | "Standard library source" in [Formatter](../06-tooling/06-03-formatter.md) | Per-stage unit tests (formatter), formatting as standard library source |
| Post-format verification (comparing token sequences and comments) detects formatting bugs | "Post-format verification" in [Formatter](../06-tooling/06-03-formatter.md) | Per-stage unit tests (formatter), passing outputs with altered tokens or comments to the verification function |

### Warning tests (first release)

[Provisional] Warnings are reported by both `check` and `run`, and treated as errors when `--deny-warnings` is specified ("Options" in [CLI](../06-tooling/06-01-cli.md)). This is verified by golden tests in the `warnings` category. For the same script, a test without `.options` (reporting warnings; `check` exits with status 0 and `run` executes the script) is paired with a test specifying `--deny-warnings` in `.options` (exiting with exit status 2 without running). That the diagnostic count line counts errors and warnings separately is verified via `.text.stderr`.

### HTTP testing (first release)

[Decision] The primary method for HTTP testing is actual loopback communication. In `network`-category golden tests, a single script listens with `Http.listen(host: "127.0.0.1", port: 0)`, inspects the chosen port via `Http.listenerPort` ("Server" in [Network modules](../03-interop/03-09-network.md)), runs the server in a task, and connects from the same script as a client. This verifies the event loop, task switching, HTTP request parsing, and response generation together without reaching an external network.

[Decision] The network failure table is used solely to produce deterministic outcomes for failures hard to trigger over loopback (name resolution failure, connection refused, connection reset, timeout; "Built-in operations and handler tables" in [Runtime](../02-impl/02-09-runtime.md)). [Provisional] Failures are supplied from Rust tests via the network failure table passed as a swappable component to language implementation execution. No failure-specification file is added to the golden test format.

[Provisional] Scripts in `network`-category tests connect only to loopback addresses.

[Decision] Because verifying an HTTPS client requires connecting externally, connections involving certificate verification are excluded from compiler tests. [Provisional] TLS assembly is also not verified against a local TLS server.

### Interrupt request testing (first release)

[Decision] Interrupt request testing is performed by tests that launch the CLI as a separate process. Rationale: Signals are delivered process-wide and the interrupt request flag is process-wide, so sending signals inside the test process would affect other tests. Tests proceed as follows:

1. Locate the built `benitoite` executable via the environment variable `CARGO_BIN_EXE_<name>` set by Cargo when building integration tests ([The Cargo Book: Environment variables Cargo sets for crates](https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-crates)) and launch it as a child process.
2. The script writes a line to standard output indicating it is ready, then waits (reading standard input or waiting for a long duration).
3. After reading that line, the test sends `SIGINT` or `SIGTERM`.
4. Verify that the exit status is 130, that buffered output was flushed, and that `with` resources were released (contents written to a file opened for writing were flushed).

`crates/benitoite-cli/tests/interrupt_process.rs` opens a real `File.Writer` with `with`, writes a short text that fits in the buffer, and then waits on standard input. The parent reads the ready line, confirms the output destination is still empty, and then interrupts. Across all combinations of `SIGINT`/`SIGTERM` and direct/request modes, it checks exit status 130, the full short text, standard output containing only the ready line, and empty standard error. It does not substitute an explicit `closeWriter` or a mere check that the file is non-empty, and does not require disk sync.

[Decision] One case is included to send a second signal during release and verify termination by OS default behavior without waiting for release to finish. These tests are Unix-only; all supported environments for the language implementation are Unix-like ("Supported environments (first release)" in [Distribution](../05-platform/05-01-distribution.md)).

This case also uses real `File.Writer` instances in both IO modes. Two `with` blocks are nested to buffer content into separate FIFOs. At the ready line both FIFOs are confirmed empty, and the outer FIFO is filled with padding until a parent non-blocking write reports full. After the first `SIGINT`, the full marker written by inner release is read. Next, only part of the outer padding is read, and reading stops thereafter while confirming a partial flush write of the outer writer via an increase in unread bytes. After the second `SIGINT`, signal termination is required, and it is also verified that only the remaining padding and part of the writer's body are in the FIFO. This prevents treating output initiated by an ordinary write or a flush that already wrote its full payload after observation as success.

Mid-release status is not judged solely from the ready line, `kill` success, or fixed elapsed time. Waits carry deadlines; even on failure, `Process`'s `Drop` kills/waits the child and wakes and joins the stdout reader. Both ends of each parent FIFO are held as non-blocking fds by the same owner without spawning extra waiting reader threads, cleaning up fds, FIFOs, and the temporary directory at the end. No test-only flag is added to production code.

[Decision] In the same separate-process test, another case runs `List.sort` on a large unsorted list without waiting after the ready line, followed by `main` ending with a value without going through another call. The ready line and 2 MiB of padding are written at once, and the parent stops reading after the ready line and sends `SIGINT`. For both returning `Unit` and returning `Result.Error`, in both IO modes, it checks exit status 130, flushing of accepted output, and non-reporting of the `Result.Error` string. This procedure guarantees that the signal is sent before the final flush completes, though not that it arrives during `List.sort`.

Runtime unit tests set the flag through the existing reader without sending signals and verify `main` and test functions ending with a value without calls in both IO modes.

[Provisional] Interruption during `test` execution (stopping the running test, reporting results so far, and exiting with exit status 130; "Test execution" in [Script execution and embedding](../02-impl/02-11-embedding.md)) is also verified once by the same procedure.

### Ordered scheduler and virtual time (first release)

[Decision] For compiler tests, the scheduler component choosing the next runnable task, the clock and timers, and execution of jobs submitted to worker threads can be swapped for test implementations. Test implementations pick tasks in a test-supplied order, expire timers only when the test advances time, and run worker jobs on the VM thread returning completion at the point instructed by the test. Swapping is available only to compiler tests and not to user-written tests (`benitoite test`) or the CLI.

[Decision] Reproduction tests for behaviors dependent on switch order are written by supplying explicit order through this mechanism rather than relying on wall-clock waits or incidental thread scheduling order.

### Wall-clock timeout limits and test cleanup

These are rules for Rust tests that wait on real threads or loopback communication where ordering cannot be supplied by swapping the scheduler.

[Provisional] Wall-clock timeout limits are used only for hang detection, with outer waits (120 seconds) longer than inner waits (10–30 seconds). Limits are not extended solely for the forced-collection configuration. Rationale: Prevents outer waits from timing out first while an inner wait is still running, and enables investigating hang causes without tracking per-configuration limits.

[Provisional] Timeout messages state what was being waited on, and on timeout the test sets the interrupt request flag or releases held locks before failing. Because some waits cannot be unblocked by the interrupt request flag, timed-out tests detach rather than waiting on stuck threads. Rationale: Keeps the stuck wait in failure reports and prevents lingering execution, locks, or thread joins from stalling later checks.

[Provisional] `Drop` implementations performing test cleanup do not panic. Rationale: Triggering a second panic during unwinding loses the report of the first failure.

[Provisional] Port collisions are retried up to 3 times beyond the initial attempt only when the result clearly indicates a collision. Rationale: Reduces incidental failures from port collisions without masking non-collision failures behind retries.

### Implementation conventions and static checks

The language implementation is implemented by LLMs. Implementation LLMs can fail to follow conventions written only in prose. Therefore, conventions are enforced wherever possible by type definitions, the compiler and lints, and tests, restricting prose conventions to rules that cannot easily be encoded there.

[Provisional] Data structures defined in implementation design (`02-impl/`) are specified prior to implementation as Rust type definitions and signatures of primary functions. Types include enums for syntax trees, values, instructions, and error kinds, plus distinct types to avoid confusing integers with different meanings (file IDs, spans, register numbers, etc.). Implementation LLMs write implementations without changing the given types and signatures. Whenever changing a type or signature becomes necessary, work stops and reports the issue, continuing only after the specified types are updated.

[Provisional] Conventions verifiable by tools are checked by tools, and the results serve as completion conditions for each work unit.

[Decision] Checks divide responsibilities across four levels: `work`, `stage`, `change`, and `release`. Levels represent when checks run and are orthogonal to target categories such as unit or integration; `work` also runs integration tests wiring real components together. Concrete criteria, contracts, commands, configurations, targets, owners, time estimates, and result storage locations are gathered in the "Check assignment" ("検査の割り当て") section of the change's plan. [Common implementation request](../../workflow/implementation-request.md) and [Implementation plan template](../../workflow/change-plan-template.md) are copied into the change directory for use and maintained in the same change whenever `check.sh` or this section changes.

Rationale: Assigning local checks during work, checks for newly wired components, full-change regression checks, and actual release-candidate acceptance reduces redundant full-suite repetition while keeping required configurations covered.

#### Responsibilities and exceptions across the four levels

| Level | Owner and focus | Check set run | Deferred to later stages |
|---|---|---|---|
| `work` | Implementer: changed contracts and consumers of changed inputs pass | Only relevant tests mid-work. At the end of Rust-changing work, once each of default `lib` all tests, related integration tests, Clippy, and `fmt`. Clippy also covers compilation and linting of `examples`. Relevant generated artifacts, spec tally, doc examples, and tool self-tests. Heap and other exceptions follow the table below | All-targets tests including `examples` (done at `change`), full special configurations, all long-running tests, release-candidate confirmation |
| `stage` | Coordinator: handoffs between newly wired components | Only connection checks named in the plan. If the final work unit already verified the same connection, cite it under the rules of this section | Re-running `work`'s full `lib` or lints, or full checks triggered solely by stage count |
| `change` | Coordinator: post-integration regressions and missed configurations | When Rust changes exist: default and `heap-verify` workspace all-targets, default doc-comment tests (`doctest`), `heap-verify+gc-stress` `lib`/`tests`, two Clippy configurations (default `lib`/`tests`/`examples`, `heap-verify` workspace all-targets), `fmt`, mechanical convention checks, generated Skill and spec tally, and long-running targets only. Corresponding checks also run when tools, dependencies, etc. change. Regardless of diff, `formal_exchange` checks the Rust exchange layer and `advisories` checks and displays dependency advisories | Release-candidate version, distribution, and real-CLI confirmation. Completed heap and full formal comparisons are cited if the relevant state is unchanged |
| `release` | Release coordinator: agreement between actual candidate and evidence | Cross-check against `change` check records, candidate identification, version, bundled artifacts, generated artifacts, migration guidance, representative real-CLI runs, and distribution procedures. Runs the Rust exchange checks (`formal_exchange`), runs optimized `release_stack` once, and runs `advisories` to check and display dependency advisories | Repeating full regression suites on the same relevant state. Tagging and publishing operations follow separate instructions |

[Decision] Mid-work, only relevant tests are run directly. At the end of work, `scripts/check.sh --level work --base <previous work integration commit> [--test <related target> ...]` is run once, using `--only` when named by the plan. The first work unit uses the baseline fixed in the plan. Direct commands are written in the plan only while `work` is unimplemented during migration. Pure doc, shell, Python, or Lean work does not require unrelated full Rust `lib` tests. End-of-work Rust full `lib`, related integration tests, Clippy, and `fmt` run once each through this entry point without stacking duplicate direct commands.

When shared types or inputs change, related integration tests are widened to consumers reading those inputs—for example, golden additions also cover codegen-corpus and verify readers, and syntax migrations also cover inputs embedded in Rust strings. Targets and configurations not fully determined by file classification are supplemented in the plan.

Stage checks run when there is a new connection, multi-unit interaction, or shared-contract switch. If the last work unit already verified the same connection, if the change is independent documentation only, or if an immediately following `change` check covers that connection, record the citation source and reason for omission. Re-checks after reviews and finding fixes are kept. After fixing a failure or making related additional edits, re-run only stale checks while recording the initial failure as well. Expectations, sizes, `ignore` markers, and time limits are not loosened to shorten execution time.

| Exception condition | Checks required at work/connection time | Handling at end of change |
|---|---|---|
| Changing invariants of allocation, collection, pointer liveness, roots, or write barriers | Relevant default and `heap-verify`, `doc_default` (doc tests including `compile_fail`), local `gc-stress`, required long targets, and `check-heap.sh`; pass before becoming a precondition for the next work unit | Do not repeat if a passing run for the last relevant change can be cited |
| Changing preservation of values across safepoints in VM, etc. | Relevant `heap-verify` and `gc-stress` even if located outside `heap/`; add `check-heap` if it reaches the GC core | Also run full special configurations once |
| Changing only comments, etc. in heap | Record rationale showing no effect on implementation, inputs, or configurations and narrow explicitly in the plan | Do not repeat Miri solely based on path |
| Changing formalized rules or desugaring inside the formalization | Definitions, proofs, 01-12 copy, and required correspondence tables before the language implementation; default `lake build` rejecting `sorry` and review of definitions, statements, and assumptions | Full `check-formal.sh` in `BenitoiteFormal` at Rust-Lean connection milestones and final relevant state; cite if already passed, except that composite success copying previous results is not cited as final-state full comparison ("Recording and citing results") |
| Changing recursion shape, frames, optimizations, or build settings | Name relevant `release_stack` | If publishing, gather passing runs matching the final candidate's configuration; for unpublished changes, run at `change` |

#### Entry point, baseline, and exit status

[Decision] `scripts/check.sh` with no arguments selects `work`. `--level work|stage|change|release` specifies the level: `work` and `change` auto-select from changes, and `change` also selects `formal_exchange` and `advisories` regardless of diff; `stage` requires `--only` from the plan; `release` skips classification and auto-selects `formal_exchange`, `release_stack`, and `advisories` even without Rust changes. For `release`, identify the actual candidate by version, commit, uncommitted state, build configuration, and bundled artifacts, and manually verify regression evidence, generated artifacts, migration guidance, representative real-CLI runs, and distribution procedures. Fix acceptance approver and storage location in the plan, and do not treat `check.sh` exit 0 alone as completion. Tagging and publishing operations follow separate explicit instructions.

The default `--base` is `origin/yamagoe`, but plans fix a full commit ID: `work` uses the previous work unit's integration commit, `stage` uses stage start, and `change` uses change start. `release` only displays the change's starting commit while identifying the candidate separately. Auto-selection includes staged, uncommitted, and untracked changes from baseline to the current working tree, deduplicating `git diff --name-only --no-renames <base> --` and `git ls-files --others --exclude-standard` and classifying deleted and old renamed paths as well. Paths moved to `BenitoiteFormal` select no checks and are not unclassifiable if they are absent from the working tree. Any ignored file used as input is noted explicitly in the plan and results.

`--test <integration test name>` can be repeated in `work` and `stage`, passing the same targets to `tests_related`, `heap_local`, and `stress_local` in a single Cargo invocation. Omitting it in automatic Rust `work` makes `tests_related` run `cargo test --workspace --test '*'`, passing `*` as a single argument to Cargo. If integration tests are omitted for a change confined to `lib`, record the reason and explicit `--only` in the plan. Target existence is judged by Cargo at run time, and ordinary test counts are not parsed.

| Specification | Preserved meaning and new restrictions |
|---|---|
| `--only` without a level | Preserves 12 legacy names (`rust`, `default_lib`, `long`, `release_stack`, `licenses`, `heap`, `spec_examples`, `reference_examples`, `skill`, `spec_coverage`, `skill_eval`, `python`) and adds the builtin declaration catalog check to the legacy `rust` set. `policy_selftest` can also be named. `rust` runs the previous checks for formatting, both lints, `heap-verify` workspace tests, `gc-stress`, source conventions, Skill generation, and tally, plus catalog regeneration. `long` adds `rust` and runs `include-ignored`. `default_lib` can also be specified alone. `heap` is `check-heap` only. The former `formal` name is rejected as unknown |
| `--full` without a level | Preserves legacy `rust`, `default_lib`, `long`, `release_stack`, `licenses`, `spec_examples`, `spec_coverage`, `reference_examples`, `skill`, `skill_eval`, and `python`. The `rust` set includes the builtin declaration catalog check. Does not add `heap`, `formal_exchange`, full `check-formal`, or two-configuration `all-targets`, and is not an alias for `release` |
| `--level` with `--only` | Allows only check names valid for that level. Runs only named checks without classifying diffs or stopping on classification. `--base` is displayed only. Displays partial selection. Rejects legacy composite names such as `rust`, `long`, `python`, and `skill` |
| `--test` | Used only with `tests_related`, `heap_local`, and `stress_local` in `work`/`stage`. Rejected when combined with level-less legacy `only`/`full`. Nonexistent targets fail in Cargo at run time and `check.sh` returns 1 (check failure). Existence is not checked in `dry-run` |
| `--base` | Commit existence is checked only for auto-selection in `work`/`change`; displayed only in legacy `only`/`full`, level-qualified `only`, and `release` |
| `--dry-run` | Displays the plan only without building, testing, or generating. Returns 3 on stop regardless of whether a level is specified, without carrying over the legacy auto-selection behavior of exiting 0 with a stop notice |
| `--none` | Explicit specification when the designer judges no check is needed; cannot be combined with other execution options |

[Decision] Invocation errors exit with status 2. This includes combining `--full` and `--level`, mutual combinations of `full`/`only`/`none`, invalid levels, missing values, empty `only` elements, duplicate single-valued options, empty/duplicate/unneeded `test`, missing `only` on `stage`, and missing targets for explicit `tests_related` or local checks. Fix the plan's specification rather than turning it into a choice question to the designer.

Unclassifiable files or unknown baselines in auto-classification stop without starting checks, printing `== stop:` and exiting 3 (including in `dry-run`). Show the relevant files or baseline and ask the designer to choose among level-qualified `--level … --only` (listing units selected up to the stop and supplementing units needed for unclassifiable files), legacy `--full` / level-less `--only`, or `--none`, and follow that answer. Checks already named in the plan proceed as specified. Ordinary check failure or missing required tools exits 1; success of selected checks exits 0, distinct from level-wide completion. As an exception, `advisories` displays and records advisories-found, unverified, or missing-tool states with exit 0, and exits 1 on configuration errors or runner bugs.

Before running checks, inform the designer of the kind and verify with `--dry-run` using the same baseline and options as the plan; for long checks, `heap`, and full special configurations, also report estimated time. `dry-run` performs no build, test, or generation, displaying level, baseline, change count, check names, full commands, configurations, targets, reasons, checks omitted by subsumption, and later owners. Non-classifying invocations display `changed files not classified`. Time estimates are fixed per-check values, and execution uses the exact same selection.

#### Check units and selection

| Check name | What runs and scope |
|---|---|
| `fmt` | `cargo fmt --all --check` |
| `lint_default` | `cargo clippy --workspace --lib --bins --no-default-features --features gc-mark-sweep` and `cargo clippy --workspace --lib --tests --examples --no-default-features --features gc-mark-sweep`. Lints libraries and binaries without dev-dependencies (`test-hooks`) first, then compiles and lints `tests` and `examples` even on `src`-only changes; `benches` is not selected explicitly |
| `lib_default` | `cargo test --workspace --lib` |
| `tests_related` | Related integration tests above; all integration targets in unspecified `work` |
| `test_default_all` | `cargo test --workspace --all-targets` |
| `test_heap_all` | `cargo test --workspace --all-targets --no-default-features --features gc-mark-sweep,heap-verify` |
| `test_stress` | `cargo test --workspace --lib --tests --no-default-features --features gc-mark-sweep,heap-verify,gc-stress` |
| `doc_default` | `cargo test --workspace --doc` |
| `lint_heap` | `cargo clippy --workspace --all-targets --no-default-features --features gc-mark-sweep,heap-verify,alloc-stats` |
| `source_rules` | Existing checks for temporary allows across `crates/*/src/`, allowed `unsafe` locations, and `#![forbid(unsafe_code)]` in non-`benitoite-vm` crate roots |
| `crate_deps` | Verifies via `cargo tree --offline --locked -e normal -p benitoite-core --target all --prefix none --format '{p}'` that no normal dependency matches `wasmtime`, `mio`, `signal-hook`, `ureq`, `rustls`, `rustix` or starts with `wasmtime-`, `signal-hook-`, `ureq-`, `rustls-`, `rustix-`, via `cargo tree --offline --locked -e normal,features -p benitoite-cli` that `test-hooks` is not enabled in the normal CLI build, and via `cargo tree --offline --locked -e normal,dev,features -p benitoite-bench` that `test-hooks` is not enabled in `benitoite-bench` |
| `skill_generated` | Existing regeneration verification via `gen_skill` |
| `builtin_catalog_generated` | Regenerate the builtin declaration catalog via `gen_builtin_catalog` and compare file digests before and after. Fail if the contents change |
| `spec_tally` | Existing `spec-coverage` self-test and tally |
| `heading_refs` | `python3 -B scripts/check/check_headings.py --include-lean`. Checks design heading references and specification markers in `crates/`, `scripts/`, `tools/`, and `fuzz/` against the English design chapters. Includes Lean files in the processor repository, including the shared copies. Excludes build artifacts and frozen syntax-measure inputs |
| `spec_examples` / `reference_examples` / `skill_docs` | Corresponding existing integration tests |
| `python_syntax` | Python syntax check of active `tools/` |
| `migrate_selftests` | `source-migrate` self-test, `cargo build -p benitoite-cli --example try_actions_inventory`, and `try-actions-migrate` self-test; archived legacy migration tools and dedicated helpers are excluded |
| `skill_eval_selftest` / `licenses` | Current `skill-eval` self-test / license check; does not include LLM-invoking evaluations |
| `advisories` | `python3 -B scripts/check/advisories.py`. Checks and displays advisories for both root and `fuzz` manifests using shared `deny.toml` and `--locked`, distinguishing unverified from verified-0 |
| `long_only` | Runs once per configuration (`heap-verify` and `heap-verify+gc-stress`), excluding formalization exports; requires at least 1 passing test |
| `heap_local` / `stress_local` | Runs only integration tests named with `--test` under `heap-verify` / `heap-verify+gc-stress` |
| `heap_checks` | `scripts/check-heap.sh` |
| `formal_exchange` | Uses the usual Cargo target directory and runs `cargo clippy --workspace --features formal-exchange --all-targets -- -D warnings`, plus `answer_proof_queries` example tests, `cli_process` tests filtered by `formal_check::`, the full `desugar_export` test target, and `interval_inventory` with `-p benitoite-cli --features formal-exchange`; does not require Lean |
| `release_stack` | Runs measured-stack targets in `release` by name prefix; requires exactly 10 passing tests |
| `policy_selftest` | `python3 -B scripts/check/test_policy.py`. Also runs `bash -n` on `check.sh`, `check-heap.sh`, `fuzz-seed.sh`, and `release/licenses.sh` |

`heap_local` and `stress_local` require `--test`. For local `lib` tests, write `cargo test --workspace --lib --no-default-features --features gc-mark-sweep,heap-verify <filter>` (or `-p <crate>`) and the `gc-stress` configuration directly in the plan. Full `scripts/check-formal.sh` in `BenitoiteFormal` is likewise a direct command in the plan. It receives the location of the language implementation's working tree in `BENITOITE_REPO`, which defaults to `../Benitoite` beside `BenitoiteFormal`.

| Level | Check names allowed with `--only` |
|---|---|
| `work` | `fmt`, `lint_default`, `lint_heap`, `doc_default`, `lib_default`, `tests_related`, `source_rules`, `crate_deps`, `skill_generated`, `builtin_catalog_generated`, `spec_tally`, `heading_refs`, `spec_examples`, `reference_examples`, `skill_docs`, `python_syntax`, `migrate_selftests`, `skill_eval_selftest`, `licenses`, `policy_selftest`, `heap_local`, `stress_local`, `heap_checks`, `formal_exchange`, `release_stack`, `advisories` |
| `stage` | `tests_related`, `heap_local`, `stress_local`, `policy_selftest`, `advisories` |
| `change` | `fmt`, `lint_default`, `lint_heap`, `test_default_all`, `test_heap_all`, `test_stress`, `doc_default`, `source_rules`, `crate_deps`, `skill_generated`, `builtin_catalog_generated`, `spec_tally`, `heading_refs`, `spec_examples`, `reference_examples`, `skill_docs`, `python_syntax`, `migrate_selftests`, `skill_eval_selftest`, `licenses`, `policy_selftest`, `long_only`, `heap_checks`, `formal_exchange`, `release_stack`, `advisories` |
| `release` | `formal_exchange`, `release_stack`, `advisories` |

Each identical command, configuration, and target runs only once. `test_default_all` subsumes `lib_default` and individual `spec_examples`, `reference_examples`, and `skill_docs`. When `work`'s `tests_related` covers all integration targets or includes the same doc-example target, doc-example checks are not duplicated. Reasons for omission are displayed, and distinct `gc-stress` configurations are not subsumed.

Mapping from existing file classifications to levels is as follows; multiple kinds take their union and apply the subsumption rules above.

| Existing kind | `work` auto-selection | `change` auto-selection |
|---|---|---|
| `rust` | `fmt`, `lint_default`, `lib_default`, `tests_related`, `source_rules`, `skill_generated`, `builtin_catalog_generated`, `spec_tally` | `fmt`, `lint_default`, `lint_heap`, `test_default_all`, `test_heap_all`, `test_stress`, `doc_default`, `source_rules`, `skill_generated`, `builtin_catalog_generated`, `spec_tally`, `long_only` |
| `default_lib` | `lib_default` | `test_default_all` |
| `long` | Not auto-added; if changing values crossing safepoints, etc., add local special configurations to the plan | `long_only` |
| `heap` | `lint_heap`, `doc_default`, `heap_checks`; local two-configuration checks use direct Cargo commands in the plan or targeted `heap_local`/`stress_local` | `heap_checks` |
| Rust exchange layer, interval observation paths, and shared inputs | `formal_exchange` in addition to the ordinary Rust checks | `formal_exchange` is always selected |
| `licenses` | `licenses` | `licenses` |
| `crate_deps` | Selected when `Cargo.toml`, `crates/*/Cargo.toml`, or `Cargo.lock` changed | Selected when `Cargo.toml`, `crates/*/Cargo.toml`, or `Cargo.lock` changed |
| `advisories` | Selected when dependency manifests, either lockfile, or `deny.toml` changed | Selected regardless of diff |
| `python` | `python_syntax`, `migrate_selftests` | `python_syntax`, `migrate_selftests` |
| `skill_eval` | `skill_eval_selftest` | `skill_eval_selftest` |
| `spec_examples` | `spec_examples` | `spec_examples` |
| `reference_examples` | `reference_examples` | `reference_examples` |
| `skill` | `skill_generated`, `skill_docs` | `skill_generated`, `skill_docs` |
| `spec_coverage` | `spec_tally` | `spec_tally` |
| `heading_refs` | `heading_refs` | `heading_refs` |
| `release_stack` | Does not appear in auto-classification; named in plans that need it | Not auto-selected; named in plans for unpublished changes |
| `policy_selftest` | `policy_selftest` | `policy_selftest` |
| `full` (unclassifiable marker) | Stop before running | Stop before running |

`Cargo.toml`, `crates/*/Cargo.toml`, and `Cargo.lock` classify as `rust`, `licenses`, `advisories`, and `crate_deps`. `deny.toml` classifies as `rust`, `licenses`, and `advisories`. `fuzz/Cargo.toml` and `fuzz/Cargo.lock` classify as `rust` and `advisories`. Existing `rust` and `licenses` selection for `deny.toml` is preserved. `advisories` can be named at every level and does not require `--test` in `stage`; neither `advisories` nor `crate_deps` is added to level-less legacy `only`/`full` sets.

In `work` and `change`, changes under the reference-source directories listed for `heading_refs` and changes to the English design contents or numbered chapters select `heading_refs` in addition to any other applicable checks.

Rust `work` always selects `skill_generated`, `builtin_catalog_generated`, and `spec_tally` without separately inspecting generator-source or `spec`-marker paths. Changes to the syntax chapter select `skill_generated`, `skill_docs`, `spec_examples`, and `spec_tally`. `lint_heap` is auto-added in `work` for `heap/`, and named in the plan whenever another path modifies `heap-verify`-conditional code or configurations.

`work` selects `formal_exchange` for changes to `crates/benitoite-cli/src/cli/formal_check*`, the `answer_proof_queries` and `binding_relation_inventory` examples, `crates/benitoite-cli/tests/desugar_export*`, `crates/benitoite-cli/tests/coverage_export.rs`, `crates/benitoite-cli/tests/interval_inventory.rs`, `crates/benitoite-cli/tests/cli_process/formal_check*`, `crates/benitoite-cli/tests/fixtures/formal-check/*`, `crates/benitoite-cli/formal-shared/`, `crates/benitoite-core/src/typeck/interval/*`, `crates/benitoite-core/src/typeck/decls.rs`, `crates/benitoite-core/src/typeck/mod.rs`, or the `[features]` table of `crates/*/Cargo.toml`.

`check.sh` and self-tests, runners, lists, and fixed fixtures in `scripts/check/` classify as `policy_selftest`. `scripts/check-heap.sh` classifies as `heap_checks` and `policy_selftest`, `scripts/fuzz-seed.sh` as `rust` and `policy_selftest`, and `scripts/release/licenses.sh` as `licenses` and `policy_selftest`. Unknown scripts and toolchain settings are unclassifiable. Changed files still present under the former `formal/` tree or at other paths moved to `BenitoiteFormal` are unclassifiable too. Comment-only edits are not detected automatically. Changes judged comment-only in the plan may name `--only policy_selftest`, for example.

`crates/benitoite-cli/build.rs` classifies as `rust` via `crates/*` without adding a dedicated check name. Independent real-build and Git-state checks in `crates/benitoite-cli/tests/build_info.rs` are marked ignored as long tests. When changing build info, required long targets are named in the plan and run via `long_only` at `change`. `change`'s `lint_heap` includes `all-targets`.

[Decision] `advisories` attempts both targets in order without skipping the second on findings, unverified status, or configuration error in the first. Per target, it displays headings "ADVISORIES FOUND", "CHECKED: 0 advisories", or "UNVERIFIED", together with raw exit status and observed count and IDs. Advisory IDs, crates and versions, primary sources, and any fix guidance from cargo-deny are displayed with diagnostics. If JSON completion summaries, diagnostics, and raw exit status cannot be reconciled, the target is marked unverified; overall 0 findings applies only when both targets complete verification with 0 findings. Rejection of lock updates by `--locked` is reported as an input error with "ERROR" and reason "lock needs update (--locked)", exiting 1 like configuration errors and runner bugs. Rationale: Distinguishes advisory detection from verification failure and avoids treating unverified results as confirmation of safety.

[Decision] Root `deny.toml`'s `[advisories]` explicitly specifies RustSec `db-urls` and an empty `ignore`. No `ignore`-exception workflow or `sources` check is added. With the default scopes, `unsound` and `unmaintained` advisories are reported only when a workspace member directly depends on the affected crate. The configuration, reporting scopes, JSON diagnostics, completion summary, and exit status were verified against cargo-deny 0.22.3 ([configuration](https://github.com/EmbarkStudios/cargo-deny/blob/0.22.3/src/advisories/cfg.rs), [reporting](https://github.com/EmbarkStudios/cargo-deny/blob/0.22.3/src/advisories.rs), [diagnostics](https://github.com/EmbarkStudios/cargo-deny/blob/0.22.3/src/diag/grapher.rs), and [summary and exit status](https://github.com/EmbarkStudios/cargo-deny/blob/0.22.3/src/cargo-deny/stats.rs), 2026-12-04).

On every run, the runner writes to a fresh directory under `target/check-advisories/`: stdout/stderr, tool version, shared config and SHA-256, pre- and post-run SHA-256 of both lockfiles, per-target start/end timestamps, DB URL/commit/fetch timestamp, detected IDs and dependency graphs, and raw and unit exit statuses. After finishing verification and fetching the DB commit, saved stdout/stderr, config copy, and `report.json` replace the repository root with `<repo>`, home with `<home>`, and temporary directory with `<tmp>`, preserving all non-path output bytes and raw exit status. `report.json`'s `path_redaction` records that redaction occurred and that the config SHA-256 is computed over the actual pre-redaction input. Terminal output and the config passed to execution use original paths. When saving terminal logs beside `results.md`, repository root, home, and temporary directory are redacted by the same rule. Rationale: Keeps local absolute paths out of public records while keeping verification inputs and results identifiable.

Target configurations and feature selections are identified by the saved shared config and commands. DB information is extracted from actual logs, with unavailable values represented as `null` or empty arrays. When recording results in a change record, save output logs, `report.json`, and config beside the relevant `results.md` rather than pointing only to temporary files in `target`.

In environments unable to write to the default DB location, a writable directory can be specified via `BENITOITE_ADVISORY_DB_PATH` or the helper runner's `--db-path`. Only in that case is `db-path` added to a copy of the shared config, and both targets use the same copy. The original config is left untouched, and the diff and config used are recorded. `dry-run` displays both commands and any DB override without invoking tools or the network.

[Decision] When a new advisory appears at `change` or `release`, it is displayed and recorded in results, and the coordinator reports it to the designer. Findings are not treated as check failures or acceptance blockers; the designer decides whether to incorporate remediation at the initial check of the next change. The presence or absence of advisories never turns another check's failure into success.

#### Long-running targets and policy self-tests

[Provisional] Tests that verify behavior by scale itself (million-scale structures or deep nesting confirming no Rust recursion and constant space) carry `#[ignore = "long: ..."]`. Heap tests shrunk only under Miri use `#[cfg_attr(not(miri), ignore = "long: ...")]`. Sizes are never shrunk to move them back into ordinary tests, nor are they skipped via environment variables to appear passing.

[Decision] No separate list of long-running targets is maintained. `long_only` runs `cargo test --workspace <configuration> --lib --tests -- --ignored --skip export_coverage --skip export_desugar_corpus` once per configuration (`heap-verify` and `heap-verify+gc-stress`). The two `--skip` flags exclude formalization exports, leaving their execution to `check-formal`. It uses libtest's parallel execution and fails if the sum of passed counts across target summaries is 0. Adding a long test requires only attaching the `ignore` attribute above in source, with no separate list registration.

`release_stack` selects tests via `cargo test --release -p benitoite-core --lib -- pipeline::tests::stages_fit_the_measured_stack_ --include-ignored` and requires exactly 10 passing tests. Test attributes, names, and expectations are not altered. Work changing recursion shape, frames, optimizations, or build settings names relevant `release_stack` checks, assigning passing runs to `change` for unpublished changes or to the final candidate's configuration for published releases.

`scripts/check/run_ignored.py` handles solely this batch execution and summary count check. Its entry point is `python3 -B scripts/check/run_ignored.py --kind long|release-stack --configuration heap|stress|release`, allowing only `heap`/`stress` with `long` and `release` with `release-stack`. It invokes neither `cargo metadata` nor per-target enumeration. Missing summaries, mixed-in failures/ignores/benchmarks, or Cargo failures are not treated as success. Standard error including build progress and standard output are streamed live.

Level-less legacy `long`/`full` retain legacy `include-ignored` and also run the export tests marked `formal:`; this is not counted as passing full `check-formal`. Legacy `full` does not add `heap`, `formal_exchange`, full `check-formal`, or two-configuration `all-targets`, and is not an alias for `release`.

Policy self-tests live in `scripts/check/test_policy.py` and verify selection, execution, stopping, and failure propagation through the real `check.sh` entry point, as well as runner filtering and counts. Selection tests copy the real scripts into a temporary Git repository, replacing only `cargo` and `check-heap.sh` with doubles while using real Git and Python. Legacy invocation baselines are pinned in `fixtures/legacy-commands.json` and expectations are not regenerated from later implementations. `bash -n` on `check.sh`, `check-heap.sh`, `fuzz-seed.sh`, and `release/licenses.sh` also runs inside this self-test. Per-configuration batch runs, exclusion of formalization exports, pass counts, and failure propagation are verified. `advisories` selection, shared config and lock-immutability flags for both targets, three-state display, and config/runner failures are also verified with external `cargo` doubles without touching the network from the self-test.

The full-comparison self-test is in `scripts/check/test_formal_policy.py` in `BenitoiteFormal`. It checks the entry wiring by copying the real `check-formal.sh` into a temporary directory and replacing external Cargo, Lake, and Python with doubles. It confirms invocations of the existing six entry points, independent exchanges, four interval exports, 10 families, VM comparison, and manifest, as well as propagation of mid-run failures. A separate check uses real `formal_interval.py` and real files to verify rejection of output-destination collisions, stale outputs, and tampered or missing inputs and reports. This self-test is not counted as passing a real-data Lean/Rust full comparison.

#### Recording and citing results

[Decision] Ordinary work units record only the baseline commit, commands run, exit status, wall-clock time, deviations from the plan, and handoffs; on failure, they also record cause and fix. All columns below are recorded only when citing a result. Except for explicit full-comparison reuse (below), no automatic cache is built, and the owner judges whether relevant inputs match. Results are placed in `<lowercase-work-id>/results.md` in the change directory, and stage/change/release-candidate aggregations in `results.md`.

| Field recorded | Required content |
|---|---|
| Target state | Full baseline commit ID, target `HEAD`, presence and list of diffs; only when citing a result for a different state, also save SHA-256 of uncommitted diffs and untracked inputs; `HEAD` alone does not establish identity |
| Check inputs | Relevant source, tests and inputs/expectations, generator sources and outputs, configs, exchange tools and input manifest, and versions or hashes of executed tools |
| Execution | Level, exact command with configuration/targets/filters, toolchain, target counts and pass/fail/ignore/out-of-scope counts, exit status, wall-clock elapsed time, and environment limits |
| Citation | Location of original result, subsequent changes, why they have no effect, approver, and date; checks to re-run if not citable |
| Fixes | Initial failure, cause, fix, and re-run; an assumption of environmental cause is never substituted for functional success |

When citing, record `HEAD` and whether diffs exist along with their file list; when citing for a different state, also save SHA-256 of uncommitted diffs and untracked inputs. Even Japanese translations count as input changes if they are targets for runnable-example extraction. Check which checks are invalidated by changes to standard library source, Cargo config, `build.rs`, doc examples, generated artifacts, expected spans, exchange tools, manifests, etc. Results whose unaffectedness cannot be explained are not cited. Checks omitted by citation are noted in the plan, with required remainders specified via `--only`.

When a full comparison fails partway through, distinguish passed stages from failed or unreached stages. After fixing, re-verify affected and incomplete stages and cite already-passed stages using all fields above. Record old and new hashes of regenerated inputs, changed locations, and per-stage impact. If overall pass judgment combines cited stages and re-verified stages, explicitly state that scope and judgment without rewriting the initial overall exit status to pass.

[Decision] Multi-machine full-comparison plans (version 2) hold only parts, dependencies, tools, settings, and expectations, without pinning which machine runs each part. Operators pass machine name (typically hostname), concurrency, and parts to `run-worker`. One build exists per stage, run per machine and stored under `machines/<machine-name>/` in the output directory. Non-build parts do not list builds in dependencies; instead they derive required builds from their stage and use that same machine's build. Required builds are the build producing the stage's tool executables plus `lean-build` shared across all stages. `lean-build` (default-target `lake build`) produces the seven Lean executables and records their SHA-256 hashes. Executables launched by a stage's script are declared as stage tools, and policy self-tests cross-check script references against declarations. Rationale: Ensures that even executables omitted from declarations can be verified via `lean-build`'s record to come from the current build on the same machine. `run-worker` runs missing required builds first and reuses existing ones after verifying current executable SHA-256 against the record. To prevent two `run-worker` instances from sharing an output directory simultaneously, an exclusive lock (`run-worker.lock`) is created in the output directory and removed on exit. Placing a stop marker (`stop`) in the output directory waits for running parts to finish, records unlaunched parts, and exits. `collect` merges per-machine output directories into one location, rejects identically named parts with differing contents, and records the attempt chain of re-run parts along with operator-supplied causes and fixes. `collect` performs all checks in place before copying and leaves the destination untouched on rejection, refusing output directories with remaining locks. Build attempt chains attach only failed attempts with the same machine name and node. Re-running on another machine is not limited to resource failures; post-judgment-failure attempts are also adopted if causes are recorded, with failed attempts and causes retained in the chain. `attemptP1Violations` in merged results records per-part and per-attempt P1-violation rows from failed attempts (`program` rows accepted by Rust and rejected by Lean after completing required exchanges), and `merge` and `compare-results` display their count so violations do not vanish from merged summaries even when re-runs are adopted. Rationale: Enables choosing which machine runs parts according to each machine's workload at the time.

Comparison CLI builds use `formal-cli/` under the ordinary Cargo target directory. Responder builds and dedicated Rust proof/check stages (`proof-rust-build`, `proof-rust-clippy`, `proof-rust-test`, `formal-check-test`) use `formal-exchange/`. The six export stages (`desugar-export`, `desugar-export-programs`, `interval-export-identity`, `interval-export-manifest`, `interval-export-range`, and `interval-export-vm`) all run with `--features formal-exchange` and keep the ordinary Cargo target directory. Rationale: Prevents test and export execution order from overwriting the comparison `benitoite` binary in `formal-cli/` and causing part executable SHA-256 mismatches against build records.

Merging checks the following: non-build parts have each plan ID exactly once, with matching plan SHA-256 and `HEAD`; every build used by a part resides under the same machine name, passes its stage judgment, shares the part's node, and matches recorded tool executable SHA-256 hashes; parts sharing a machine name use only one SHA-256 per tool. Part OS and CPU are recorded as evidence and not compared. Builds unused by any part are also accepted as records. Rationale: Rows and counts are reconstructed from raw reports during merging, and executables and inputs governing judgment are each verified by SHA-256, so the machine where a part ran is not an input to judgment calculation. `compare-results` does not count builds present only on one side's machine as differences and lists them separately.

[Decision] The full-comparison runner launches the responder (`answer_proof_queries`) and the seven Lean comparison executables under the memory limits in the plan's `memoryLimits` setting (responder 2 GiB, Lean 8 GiB). Python script stages declaring the responder or a Lean comparison executable among stage tools (such as `record-projection`, `entry-acceptance`, `named-final`) apply a 10 GiB limit (sum of Lean and responder) to the script and all descendants. On Linux, they run under a `systemd-run --user --scope -p MemoryMax=<limit> -p MemorySwapMax=0 -p OOMPolicy=stop` scope; when the child and descendants exceed the limit, the in-cgroup OOM killer stops processes and `OOMPolicy=stop` stops remaining processes in the scope ([systemd.resource-control(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.resource-control.html), [systemd.scope(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.scope.html)). Whether a child was stopped by the limit is determined by the scope's `Result` being `oom-kill` on non-zero exit, and failed scopes are cleared with `reset-failed`. Nested scopes are not created inside a scope; children launched by a script invoking the full-comparison runner remain inside the outer scope while enforcing their own limits via the watchdog below. Parts launching limited children verify before producing output that such launch works, refusing to run the part if not. Outside Linux (macOS), a watchdog polls the sum of resident memory of the child and descendants (including descendants in other sessions) every 0.25 seconds via `ps` and sends `SIGKILL` to the whole tree on exceeding the limit; compressed memory and swapped-out pages are not counted. Because allocations exceeding the limit between polls are permitted until killed, recorded resident memory of a stopped child can exceed the limit, and that value is recorded. macOS rejects `ulimit -v` and `ulimit -m` (`RLIMIT_AS` and `RLIMIT_RSS`) with `EINVAL`, so these are not used. A child stopped by the limit exits via signal (9 for watchdog and cgroup OOM killer, 15 for stopping remaining scope processes), writing the stop reason to the end of the child log and attaching it to proof-exchange failure reasons and stage failure reasons; no logic reinterprets a limit-stopped child's exit as success. If `ps` fails while the child is still running, the child is stopped and reaped as an execution-environment failure, recording the reason in the child log without counting it as a limit overrun. Lake, Cargo, and script children that launch neither responder nor Lean carry no limit. Lean builds and `lake env lean` are bounded via the plan's `leanArgs` (`-M 12288`) and kept outside these limits. Rationale: Limits act as a safeguard protecting the machine, turning over-limit children into clearly explained failures so other concurrent parts and work on the same machine do not fail from running out of memory. Because limits are not judgment criteria, results of children succeeding within limits do not depend on limit values.

On Linux, `environment.peakRssBytes` records cgroup v2 `memory.peak` in bytes for the scope created per child launch, read after waiting for the child and before the scope empties—or read from outside while the scope remains if the recording process also stopped. Children without a scope or whose value cannot be read record `null` without substituting `wait4` values. If a directly launched child is stopped by cgroup OOM and its scope value cannot be read, it stays `null`; when launched via a script whose scope value can be read, that measured value is written. A script scope measures the script and all descendants together rather than a single process's resident memory. Rationale: `wait4`'s `ru_maxrss` retains resident memory from before the child's `execve`, failing to separate the comparison part's memory usage from the runner's resident memory, whereas `memory.peak` is the peak memory charged to that cgroup and its descendants, matching the scope where the limit applies. Sources: [getrusage(2)](https://man7.org/linux/man-pages/man2/getrusage.2.html), [wait4(2)](https://man7.org/linux/man-pages/man2/wait4.2.html), and [Linux kernel cgroup v2 documentation](https://docs.kernel.org/admin-guide/cgroup-v2.html#memory-interface-files).

On macOS, `peakRssBytes` remains `wait4`'s `ru_maxrss` (maximum single resident size including waited descendants, in bytes), distinct from the descendant resident sum used by the watchdog. On both OSes, a part records the maximum readable child value together with the limit set on that child as a pair `peakRssBytes` and `memoryLimitBytes`; ties take the larger limit. If no child value is readable, the maximum is `null`, recording only the maximum limit if limits were set on children. Parts launching no children and children copied from previous results are not counted. Limit values reside in plan settings and enter both plan SHA-256 and driver SHA-256 (`_MEMORY_LIMITS`); plans with changed limits do not copy previous results, and `reuse-plan` rejects previous plans lacking `memoryLimits`. Rationale: Preserves part JSON shape while distinguishing measured values from configured limits.

[Decision] Full comparison (`scripts/check-formal.sh` in `BenitoiteFormal`) copies raw evidence from previously passed parts without re-running Lean comparisons only for surface inputs and stages whose keys match when a previous plan and part results are passed to `reuse-plan`. Otherwise, all parts run under the current plan. Full export (`prepare`), builds, and Rust stages are never reused and run every time. Rationale: Re-running all parts after every small Rust fix takes roughly one hour across multiple machines, whereas judgments for inputs with identical exchange artifacts and Lean executables do not change from the previous run.

[Decision] At mid-change milestones, composite success containing copied inputs and stages from previous results counts as full-comparison success. At a change's final relevant state (change completion or release candidate), results are not copied and all parts are run fresh. Final-state merging and verification run with `--final`, rejecting reuse manifests and results containing copied parts or inputs. Composite success containing copied previous results is not cited as final-state full comparison even when the relevant state is unchanged. Rationale: Reduces comparison time after intermediate fixes while preserving fresh-run evidence over all cases for the final state.

| Target | Key components |
|---|---|
| Surface comparison inputs | SHA-256 of the three sliced exchange documents per input, that input's row key and approved expectation, full plan settings, SHA-256 of `surfaceCheck` and `surfaceCheckAll` executables, and comparison-driver SHA-256 |
| Stages (including `budget-whole-inner`) | List and SHA-256 of bundle artifacts read by the stage, stage key/rows/expectations, dependent stage kinds, plan settings, list of tracked-file SHA-256 hashes, tools recorded by the previous part, and SHA-256 of the seven Lean executables recorded by the previous build part under the same machine name |

The comparison-driver SHA-256 is computed over all of `scripts/check/formal_plan.py` in `BenitoiteFormal` excluding functions and constants for reuse judgment/copying, merge/verify checking, result comparison, and self-tests, including decorators on functions and classes. Excluded functions and constants are listed in `_REUSE_DRIVER_EXCLUDED` in the script, never including functions involved in comparison launch, input slicing, stage execution, or judgment reading. Rationale: Enumerating launch functions positively would miss changes to callees or constants. The tracked-file SHA-256 list is built from blob IDs of tracked files excluding Rust sources (`.rs`), `Cargo.toml`, `Cargo.lock`, `docs/`, and `.md`, plus contents of uncommitted diffs and untracked inputs. Rationale: Rust changes are captured by exchange-artifact SHA-256 hashes, and doc changes do not block stage reuse. The full-comparison self-test (`scripts/check/test_formal_policy.py` in `BenitoiteFormal`) verifies via script text checks that reusable stage scripts (Python resolved from stage working locations and `.lean` read by `lake env lean`) do not read these excluded files.

Inputs copied by the previous part from an earlier run are copied onward only when both the previous copy-judgment definition SHA-256 and reuse version (`_REUSE_VERSION`) match the current ones. That definition SHA-256 is computed from the source (including decorators) of the functions and constants excluded from the driver SHA-256 (`_REUSE_DRIVER_EXCLUDED`), and is recorded in surface part reports and stage copy records. Rationale: Repeated copying otherwise runs each comparison under that run's definition, and after widening the definition nobody compares the original evidence against the current version. Inputs run directly in the previous run depend only on driver SHA-256 because direct-run evidence does not depend on copy-judgment logic. Stages copied in the previous run are not copied onward because they cannot be re-read under the run before that; once readable, this exclusion will be revised.

For surface inputs, before copying, previous queries are re-answered with the current responder (`answer_proof_queries`) and required to match saved responses byte-for-byte, because the responder is a Rust tool whose changes alter inputs to Lean re-checking. In the following cases, reuse is skipped and the input or stage runs under the current plan:

- The previous part is absent, re-reading under the previous plan fails, or comparison of the input's original or bundle entry ended with a reason.
- The previous part or input contains a timed-out child launch or a timeout/non-convergence reason row (such as `budgetWholeInnerTimeout`), since timeouts can change outcomes even on identical inputs.
- Input position within the part differs; the seven Lean build records are incomplete under the previous part's machine name; or the build SHA-256 referenced by the previous part's dependency record (`dependencies.json`) differs from that machine's previous build part.
- An input was copied by the previous part and either copy-judgment definition SHA-256 or reuse version differs; or a stage was copied in the previous run.
- The stage is a build, Cargo, real-CLI, or responder stage, a full-bundle reading stage (`named-final`, `p1-scope`), a named individual input, `batch-profile-*`, or an interval/range stage.
- The stage is connected by dependencies to a stage running under the current plan; dependency-connected stages are copied or run together as a group.
- At copy time, any executable, previous artifact, or re-answered response differs from the record; stage groups measure executables after the current machine's build of keyed Lean tools finishes.
- The previous plan's uncommitted diff includes `formal_plan.py` and that diff is not provided; because the previous comparison-driver SHA-256 cannot be computed, all surface inputs are run.

`reuse-plan` refuses without producing a reuse manifest if: the previous plan carries worker assignments (version 1 `workers`), previous and current plan kinds differ (single-machine version 1 vs. multi-machine version 2), or a previous build lies outside `machines/<machine-name>/<id>/` or its recorded machine name differs from that directory name. Rationale: All of these are structural errors in previous results where re-selecting individual inputs or stages cannot yield a valid citation.

Merging (`merge --reuse`) re-reads copied inputs with the current reader to build rows, checking agreement with the previous part's rows, raw artifacts, and child launch records, recomputing every key component from both plans against the records, and checking SHA-256 of cited previous parts. Copied stages are re-read under the previous plan, requiring tool SHA-256 agreement with the build part under the copied machine name. Verification (`verify`) repeats the same checks from the reuse manifest, previous plan, and previous part records under `reuse/` in merged output, rejecting tampering with citation sources or keys. Because verification reads the previous plan's `HEAD` from Git, history containing that `HEAD` is retained. Citation fields map to recorded locations as follows:

| Citation field | Recorded location |
|---|---|
| Target state | Current `HEAD` and diff in the plan; previous `HEAD`, uncommitted diff, and untracked inputs in `previous` of the reuse manifest and `reuse/` of merged output |
| Check inputs | Per-input and per-stage key components (reuse manifest, `reused` in surface part reports) |
| Execution | Machine and tool SHA-256 in copied stage's `reuse-adoption.json`; launch and completion of response re-answering in surface part reports |
| Citation | Original result location via previous plan SHA-256, part ID, and part SHA-256; reason for unaffectedness via agreement of all key components; subsequent changes recorded by coordinator in change's `results.md` via `git diff --stat <previous HEAD> <current HEAD>`; approver and date also recorded by coordinator in `results.md`; merged judgment field defaults to `merge` and does not represent a human approver |
| Fixes | Inputs/stages run instead of copied and their reasons (`reuseFallbacks` in surface part reports, `worker-<machine-name>-reuse-fallbacks.json` in remote-machine output) |

The change's `results.md` also records counts of copied inputs and stages and the reuse manifest SHA-256. Usage instructions live in the "Reusing previous results" section of [README.md in `BenitoiteFormal`](https://github.com/tecogonaz0439/BenitoiteFormal/blob/v0.0.15/README.md#reusing-previous-results). In the first change using reuse, compare against a full fresh re-run with `compare-results --strict-raw` over rows, counts, and raw artifacts, requiring exit 0 for acceptance. Excluded from comparison are logs, child launch records (`surface-report.json`), dependency verification hashes (`dependencies.json`), stage failure records (`stage-failure.json`), reuse records, and elapsed-time / peak-RSS fields (fields ending in `Nanos` plus `seconds`, `outerSeconds`, `elapsed_seconds`, `maxRssBytesAuxiliary`, `peakRssBytes` when present in raw artifacts). Because part records (`part.json`) are not raw artifacts, their `environment` (`memoryLimitBytes`, `peakRssBytes`, machine name, etc.) is not compared; limit values reside in plan settings and match via plan SHA-256 comparison. Standard output fields (`stdout`) are parsed as JSON to strip only elapsed-time fields. Output-location paths are normalized to `<results>` only in path fields (launch arguments `argv`/`command`, interval manifest `directories`, artifact reference `path`) for strings whose prefix before the part ID matches that part's actual location (parent of the part launch's `--output` and absolute paths in child launch records); no other strings are rewritten. Artifact references inside raw JSON look up the matching artifact in the part's artifacts by size, SHA-256, and path suffix; compared targets compare target part and path, while excluded targets skip comparison and report their count (`excludedReferences`), and unresolved references compare size and SHA-256 directly. Rationale: Removes only storage-location differences without hiding differences in queries, proof certificates, input strings, or reference targets.

[Provisional] The identity that full comparison uses for plans, parts, merging, verification (`verify`), and reuse covers only the state of the `BenitoiteFormal` working tree: the `HEAD`, uncommitted diff, and untracked inputs recorded in plans and parts, the list of tracked-file SHA-256 hashes in the reuse keys built by `reuse-plan`, and plan versions. Exchange-artifact SHA-256 hashes reflect the contents of the language implementation's exports, but the language implementation's `HEAD`, uncommitted diff, and untracked inputs are neither recorded nor checked. Therefore, until this identity is reworked to cover both repositories (TODO-377 and TODO-382 in docs/todo), full-comparison results are not used for acceptance: they are not cited, and they count as full-comparison success neither at mid-change milestones nor on the final relation state. Rationale: Otherwise a result could be cited for a state in which only the language implementation changed, on the grounds that the `BenitoiteFormal` state matches.

[Decision] Complete the final-state full comparison and confirm acceptance before moving the change documentation to the archive. Do not rerun the full comparison after the move if the changes are limited to relocating the documents, updating references and evidence fingerprints, and recording the relocation checks. Verify that the comparison inputs, executable code, tools and settings are unchanged, and that all expectation keys, judgments, and approvals are unchanged when evidence and approval references are resolved at their new locations. Keep the original run bound to the revision and plan that were actually used, and record the relocation checks separately in the move commit. If these conditions are not met, resolve the difference and establish acceptance before archiving.

Rationale: Moving the documents can change paths and fingerprints without changing any comparison judgment. Keeping the relocation checks separate preserves the evidence of what was actually run.

In range-exchange comparisons, real source, hand-written expectations, and SHA-256 lists pinned prior to comparison are stored separately from actual exports, reports, and full input lists. Expectations are not generated from Rust or Lean output. Expectations alone are not swapped after a mismatch; initial drafts, failures, input corrections, and reasons are preserved. Expectation errors in auxiliary observations are not hidden and are distinguished from contracts that actually matched (such as required-judgment keys, indices, and rejection reasons). Per-family non-`Top` counts are verified excluding export candidate fields, never treating regression to all-`Top` bodies with non-`Top` candidates only as success.

Build caches are distinguished from check evidence: even when raw logs stay in `target/` or `work/`, state, commands, counts, and conclusions needed for citation are recorded in tracked documents. When only commits change while semantic inputs remain identical, regression results can be cited, whereas build info, version, and bundled artifacts are verified on the actual release candidate.

| Check | Tool | What is verified |
|---|---|---|
| Formatting | `cargo fmt --check` | Source conforms to `rustfmt` formatting without modifying files ([rustfmt](https://github.com/rust-lang/rustfmt)) |
| Lints | Clippy, treating warnings as errors | No violations of the lints in the table below or Clippy's default lints |
| Tests | `cargo test` (golden tests run cases side by side) | Tests in this chapter pass; work adding or modifying tests passed the creation gate of `test-audit` ("Test design principles" above) |
| Specification examples | `crates/benitoite-cli/tests/spec_examples.rs` ("Checking specification examples" below) | Specification examples parse under the full first-release grammar |
| Specification item tally | `tools/spec-coverage/` self-test and production tally | The tool mapping golden tests to specification sections ("Mapping acceptance examples to specification sections" below) works properly, test markers point to existing sections, and the completion-condition index has no gaps |
| Forced collection | Running `cargo test` with the `gc-stress` feature ("Verifying the heap and runtime (first release)" below) | Tests pass even under a setting that collects at every safepoint |
| Default-configuration lints | Both new-level `lint_default` and compatibility `rust`: `cargo clippy --workspace --lib --bins --no-default-features --features gc-mark-sweep` and `cargo clippy --workspace --lib --tests --examples --no-default-features --features gc-mark-sweep` | Lints code on the side without `heap-verify` as well, checking libraries and binaries without `test-hooks` first and then compiling and linting `tests` and `examples` |
| Default-configuration library tests | `lib_default`: `cargo test --workspace --lib`; compatibility `default_lib`: `cargo test --workspace --lib --no-default-features --features gc-mark-sweep` | Library tests pass under the default configuration (`gc-mark-sweep` feature only); included in `lib_default` at Rust `work` and `test_default_all` at `change`; legacy name `default_lib` is preserved in compatibility `only`/`full` and excludes long tests |
| Leftover temporary allows | Check inside `scripts/check.sh` | No `AGENTS.md` temporary `todo!()` allows remain in files without `todo!()` under `crates/*/src/` |
| Locations of the word `unsafe_code` | `check_unsafe_allows` in `scripts/check.sh` | Under `source_rules` (`rust` in compatibility mode), verifies that non-`benitoite-vm` crate roots (`crates/*/src/lib.rs` and `crates/benitoite-cli/src/main.rs`) contain a single `#![forbid(unsafe_code)]` line and that other files containing `unsafe_code` are limited to `crates/benitoite-vm/src/runtime/heap/core.rs`, Rust files directly under `crates/benitoite-vm/src/runtime/heap/core/`, and `crates/benitoite-cli/tests/call_allocations.rs`, reporting missing forbids or out-of-bounds files and line numbers. Because it searches for the word as a token, do not write this word even in comments outside the allowed list. It does not check attribute inheritance to child modules or child file paths specified via `#[path]` |
| Generated Skill artifacts | `cargo run -p benitoite-cli --example gen_skill` | Generated artifacts of the bundled Agent Skill match those regenerated from the syntax chapter, standard library source, and diagnostics table |
| Generated builtin declaration catalog | `cargo run -p benitoite-std --example gen_builtin_catalog` | The generated catalog uses the order of `PARTS` and records the name, capability, and arity for each index. Regeneration must leave the file contents unchanged |
| Dependency licenses | `cargo-deny` licenses check and allowed-list comparison | `accepted` in `scripts/release/about.toml` has the same order as `[licenses]` `allow` in `deny.toml`, and dependency crate licenses belong to the allowed list ([cargo-deny](https://embarkstudios.github.io/cargo-deny/checks/licenses/index.html)) |

[Provisional] Treating warnings as errors is configured via `[build] warnings = "deny"` in `.cargo/config.toml` (the file equivalent of `CARGO_BUILD_WARNINGS=deny` recommended by Clippy; [Clippy README](https://github.com/rust-lang/rust-clippy/blob/master/README.md)). Because it does not depend on command arguments (`cargo clippy -- -D warnings`), warnings remain errors even when commands change.

[Provisional] Lint levels are declared in the workspace `Cargo.toml`'s `[workspace.lints]` table rather than command arguments and inherited via `[lints]` in crate `Cargo.toml` files ([The Cargo Book: lints](https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section)), so implementation LLMs cannot loosen checks by changing command arguments. The following lints are set to error level. Meanings of Clippy lints follow [Clippy lints list](https://rust-lang.github.io/rust-clippy/stable/index.html).

| Lint | What it detects | Rationale for error level |
|---|---|---|
| `unsafe_code` (rustc, set to `deny`) | `unsafe` blocks, etc. | Set to `deny`; non-`benitoite-vm` crate roots (`lib.rs` and CLI `main.rs`) additionally set `#![forbid(unsafe_code)]`. In the language implementation core, `#[allow(unsafe_code)]` is written only in the heap's internal layer (`crates/benitoite-vm/src/runtime/heap/core.rs` and Rust files directly under `crates/benitoite-vm/src/runtime/heap/core/`), and in tests only in the allocation-counting allocator (`crates/benitoite-cli/tests/call_allocations.rs`). Allowed locations are listed in the table of locations where `#[allow]` may be written in `AGENTS.md`. `scripts/check.sh` verifies which files contain the word `unsafe_code` and that non-`benitoite-vm` crate roots carry `#![forbid(unsafe_code)]`. `unsafe` is not permitted for omitting bounds checking in the dispatch loop ([Virtual machine](../02-impl/02-08-vm.md)) |
| `wildcard_enum_match_arm` | `_` branches in enum `match` | Catches missed handling via type checking when adding syntax-tree, value, or instruction variants ([Implementation language comparison](../08-appendix/08-01-implementation-language-comparison.md)) |
| `unwrap_used`, `expect_used` | `unwrap` and `expect` on `Option` / `Result` | Handle failure with `Result` rather than panicking |
| `panic`, `todo`, `unimplemented` | `panic!`, `todo!`, `unimplemented!` | Reserve panics for internal errors ("Panic boundary" in [Runtime](../02-impl/02-09-runtime.md)) and leave no unfinished code |
| `dbg_macro` | `dbg!` | Leave no debug output behind |
| `indexing_slicing` | Indexing and slicing that can panic | Handle index errors with `get`, etc. rather than panicking |
| `arithmetic_side_effects` | Arithmetic operations that can overflow | Avoid missing overflow; language `Integer` arithmetic checks overflow and raises a runtime error ([Basic types semantics](../01-spec/01-04-types-basic.md)) |
| `let_underscore_must_use` | Discarding a `#[must_use]` value with `let _ =` | Prevent silently discarding results of calls that can fail (closing the loophole in `unused_must_use` below) |
| `clone_on_ref_ptr` | `.clone()` on reference-counted pointers | Make reference-count clones explicit as `Rc::clone(&x)` to distinguish them from value copies |
| `undocumented_unsafe_blocks` | `unsafe` blocks without an immediately preceding `// SAFETY:` comment | Document the invariants assumed by `unsafe` operations and why they hold |
| `multiple_unsafe_ops_per_block` | Blocks containing two or more `unsafe` operations | State preconditions per operation |

`Result` is marked `#[must_use]` ([`core::result` source](https://github.com/rust-lang/rust/blob/master/library/core/src/result.rs)), so discarding a value without using it triggers rustc's `unused_must_use` warning ([rustc lints list](https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html#unused-must-use)). Because warnings are treated as errors, code discarding a `Result` fails to build.

Where individual lint allows (`#[allow(...)]`) may be written and which lints are allowed are specified in the "Implementation conventions" ("実装の規約") table of `AGENTS.md`, with a comment stating the reason at each site. Test code may allow `panic`, `unwrap_used`, `expect_used`, and similar lints.

[Decision] Test-only hooks (fields, branches, functions, and helper modules) needed by cross-crate tests across workspace crates are gated with `#[cfg(any(test, feature = "test-hooks"))]` and marked `#[doc(hidden)] pub`. The `test-hooks` feature is enabled only through `[dev-dependencies]` (of downstream crates, or of the crate itself for its own integration tests) and is excluded from release builds, normal `benitoite-cli` builds, and `benitoite-bench` builds; `crate_deps` above verifies this exclusion. Test builds of `benitoite-cli` (including `cargo test --workspace`) unify `test-hooks` into the CLI executable; recording and override paths stay inactive unless a test explicitly enables them. Rationale: Keeps test-only instrumentation out of release executables and benchmark builds while allowing cross-crate integration tests to exercise internal invariants.

[Decision] Internal entry points and recording paths used only by formalization exchange, such as the interval-analysis observations in `benitoite-core`, are gated with `#[cfg(feature = "formal-exchange")]` and marked `#[doc(hidden)] pub`, separately from `test-hooks`. The `formal-exchange` feature is enabled only by formalization exchange checks and tests, not by default, release, or benchmark builds. Rationale: Keeps the exchange-only recording path out of default builds without turning it into test-only instrumentation or weakening the checks that use it.

[Provisional] Integer overflow checks (Cargo profile `overflow-checks`) are enabled in release builds as well. By default they are enabled in dev builds and disabled in release builds ([The Cargo Book: profiles](https://doc.rust-lang.org/cargo/reference/profiles.html#overflow-checks)). Enabling them turns overflow into a panic, reporting internal language-implementation overflow as an internal error. Language `Integer` overflow does not rely on this check; arithmetic functions check it and raise a runtime error.

[Decision] In the workspace `Cargo.toml`'s `[profile.dev.package]`, `opt-level` is set to 2 for Cranelift, Wasmtime, and related analysis crates. Rationale: Allows checking large WASM components to complete quickly even in debug builds.

[Provisional] Conventions hard to check with tools are written in "Implementation conventions" in `AGENTS.md` and checked when reviewing implementations:

- Language values are created through functions of the runtime heap's public layer ("Memory management" in [Runtime](../02-impl/02-09-runtime.md)).
- Language-implementation recursion depth does not grow in proportion to user program size or depth: either stay within the parser's nesting-depth limit ("Nesting depth" in [Lexer and parser](../02-impl/02-03-frontend.md)) or use an explicit stack ([Virtual machine](../02-impl/02-08-vm.md)).
- Dependency crates are restricted to those approved by the designer. External code is not copied; when used, source and license are recorded.

[Provisional] When reviewing implementations, aspects hard to verify with tools are read against a fixed checklist including `#[allow]` and its rationale, numeric conversions via `as`, places representing errors as strings, and deviations from specified types. [Decision] The language implementation is implemented by LLMs, and the orchestrator Claude Code verifies all work; an LLM carrying out implementation does not participate in reviewing its own work.

[Provisional] Naming, comments, module organization, and other style conventions hard to enforce with types, tools, or tests are written in the "Implementation conventions" ("実装の規約") section of `AGENTS.md`, so every LLM and harness reads the same conventions rather than relying on per-conversation prompts.

### Verifying the heap and runtime (first release)

[Decision] `unsafe` code in the heap module and task/resource state handling are verified by the following tests. Check timing follows the four levels and exception table above. Changes to heap invariants pass local default, `heap-verify`, `gc-stress`, required long targets, and `scripts/check-heap.sh` before becoming a precondition for subsequent work. Changes to values crossing safepoints in the VM, etc. likewise add local special configurations. Nightly Miri and long reachability comparisons live in `check-heap.sh`. Paths under `heap/` auto-select `heap_checks` at `work`/`change`, while comment-only edits can be narrowed explicitly in the plan with rationale. Passing runs on the last relevant state are not repeated if citable. GitHub Actions is not used.

| What is verified | Test kind |
|---|---|
| No undefined behavior in the heap module or small VM programs | Heap unit tests (`runtime::heap::`) and representative VM Miri tests (`miri_tests::` in `crates/benitoite-vm/tests/miri.rs`) run under Miri (`-p benitoite-vm --lib --test miri -- runtime::heap:: miri_tests::`); tests unrunnable under Miri are excluded with a reason. VM tests run only representative shapes exercising heap `unsafe` code as used by the VM, keeping the separate script as a whole within 10 minutes |
| No missed root accounting | Forced collection: run golden tests and differential testing with collection forced at every safepoint. Cases with live structures proportional to length that take quadratic time and do not finish when traced at every safepoint (such as a 50,000-element list) are excluded only in forced-collection builds via a name list in the runner, displaying excluded names |
| Heap integrity is not corrupted | Heap verifier under the `heap-verify` feature: poisons freed regions, attaches allocation generations to values to check liveness before creating references, and checks UTF-8 validity when borrowing string objects |
| Library tests pass under the default configuration | Library tests with only the `gc-mark-sweep` feature (without `heap-verify`), run via `lib_default` at `work` and `test_default_all` at `change`; compatibility `default_lib` is preserved without a level |
| Values cannot escape no-collection regions, values from different run heaps cannot be mixed, and values cannot be passed to worker threads | `heap` at `work` also runs compile-fail tests via `doc_default`; mixing values from another heap through root storage is checked by unit tests comparing stored values' heap IDs (all builds) |
| Collection retains reachable objects and removes unreachable ones | Tests randomly combining allocation, reference mutation, and root addition/removal and comparing against independently computed reachability |
| Transitions for each combination of task state and resource state ("Resource tracking" in [Runtime](../02-impl/02-09-runtime.md)) | Per-stage unit tests (VM scheduler and runtime), swapping cancellation and completion order to verify return and release happen once each |

### Mapping acceptance examples to specification sections

[Provisional] Each row of roadmap completion conditions ("Completion conditions" in [Roadmap](../00-overview/00-03-roadmap.md)) verified by compiler tests is mapped to one or more golden tests in `benitoite-cli`'s `testdata/acceptance/`. The mapping is stored in the test directory as a list of test names per completion-condition row.

[Provisional] For each section of each specification chapter (`01-spec/`), whether a test verifies it can be tallied from leading test comments (`// spec:` above), outputting a list of sections with no verifying test.

[Provisional] Each row of roadmap completion conditions is verified as follows; the list above includes only rows verified by compiler tests.

| Completion-condition row | How it is verified |
|---|---|
| An LLM given only the bundled Agent Skill writes a script that reads and aggregates a JSON file | Trials running an LLM are excluded from compiler tests and performed separately at completion judgment; the script obtained in the trial is kept as an `acceptance` `run` test |
| Scripts using `Process.run` and `Process.shell` | `acceptance` `run` tests; the tests actually launch external commands |
| Running `test` while substituting high-impact operations with handlers in test code | `acceptance` `test`-mode tests |
| Applying `fmt` to a script containing comments | `acceptance` `fmt`-mode tests plus the formatter property checks above |

[Provisional] Sections tallied for specification coverage include sections whose headings carry "(first release)". The tallying tool lives in `tools/spec-coverage/`.

### Checking specification examples

[Provisional] Code examples in the language specification (`01-spec/`) are checked by the language implementation to verify that they parse under "Full first-release grammar" in [Syntax](../01-spec/01-02-syntax.md) and conform to local binding rules, preventing examples from drifting out of sync with the grammar when the syntax chapter or examples change.

- Checking is performed by `crates/benitoite-cli/tests/spec_examples.rs` using the first-release parser and name resolution. It extracts examples, parses each as a program, statement sequence, type, or pattern, and checks local binding-rule diagnostics. Examples importing user modules supply empty source for those modules and proceed through name resolution. Examples with dependency declarations supply package settings and empty modules at the specified paths and run dependency resolution through real loading; examples whose dependency loading fails are not counted as passing name resolution.
- Examples that are intentionally unparseable or violate local binding rules (token lists, error examples, declarations with omitted bodies, etc.) are registered in a list inside the Rust test, which verifies that listed examples still fail to parse or violate the rules.
- Benitoite examples (`text` code blocks) in [Functional language syntax comparison](../08-appendix/08-04-fp-syntax-comparison.md) in the appendix are checked by the same test, because the appendix assumes its examples parse under the first-release grammar.
- Specification examples write `import` for unofficial modules using the names they will have once promoted to standard ("Standard library namespace and prelude (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)). When checking examples in the language implementation, `import` declarations for unofficial modules are replaced with their import names (`import Benitoite.Unofficial.IO.Console`) before checking.
