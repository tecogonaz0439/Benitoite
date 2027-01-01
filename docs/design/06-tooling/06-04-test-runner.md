# User program testing


## Purpose and scope

This chapter specifies tests written by users in scripts and the behavior of `benitoite test`, which runs them. It covers how to write tests, checking expectations, substituting built-in operations, running tests and reporting results, non-executing inspection and contract reporting, pre-execution effect bound checking, and pure generation, shrinking, and property trials.

## Background

- Attribute syntax is specified in "Attributes (first release)" in [Syntax](../01-spec/01-02-syntax.md).
- Effects and handlers are specified in [Effects](../01-spec/01-07-effects.md).
- The `test` command line and exit statuses are specified in "`test` command line (first release)" in [CLI](06-01-cli.md).

## Specification

In function tables, `f(a, b)` is notation showing functions and parameters. In actual code, ordinary functions taking multiple arguments are called with named arguments using the declared parameter names.

### Test functions

[Decision] A test is a top-level function annotated with `@test`.

```text
function add(a: Integer, b: Integer) -> Integer
  return a + b
end function

@test("add sums two numbers")
function addSumsTwoNumbers() -> Unit uses Assert.Check
  Assert.equal(actual: add(a: 2, b: 3), expected: 5)
  Assert.equal(actual: add(a: -1, b: 1), expected: 0)
end function
```

[Provisional] Rules for test functions are as follows:

- They take no type parameters and no arguments. Their return type is `Unit` or `Result[Unit, String]`. A `Result[Unit, String]` test fails when it returns `Result.Error(message)`. Tests using `try` use this return type.
- Their effects are any set of built-in effects ([Effects](../01-spec/01-07-effects.md)) and `Assert.Check`. User-defined effects and `Failure.Fail[E]` must be handled inside the test function. Unhandled `Fail` is rejected as E0506 even in non-executing checks and is excluded from `expanded` in inspection reports and from pre-execution allow-list names. Only for standard `Fail`, guidance for `Failure.toResult` is added alongside existing `handle` guidance: import `Benitoite.Unofficial.Failure`, catch it inside the entry point, and remove the handled `Fail` from the entry point's `uses`, leaving other effects intact.
- The description in `@test("description")` is shown as the test's name in result reports. When `@test` omits a description, the function name is shown.
- Test functions can be written in any module and can call private functions in the same module. Other functions may call a test function as an ordinary function.
- `run` does not execute test functions. Test functions are still type-checked by both `check` and `run`.

Attaching `@test` to a function violating the rules above is a type-checking error.

[Decision] File-level effect declarations also apply to `@test`. Non-executing reports, pre-execution allowance checking, and function types use the same upper bound merging individual `uses` and file-level declarations. Even if a body does nothing, file-level additions require allowance, and E0512 on insufficiency shows the function name and the file-level declaration source. Doc examples are independent virtual modules and do not inherit outer file declarations; write required `import` and individual `uses`, or the example's own file-level declaration.

### Checking expectations

[Decision] Expectations are checked via operations of the `Assert.Check` effect declared in the prelude module `Assert`. Operations are functions in `Assert` usable without importing. `Assert.Check` is excluded from `IO.All` and cannot be included in the effects of `main` ("Program entry point" in [Effects](../01-spec/01-07-effects.md)).

| Operation | Type | Failure condition |
|---|---|---|
| `Assert.equal(actual, expected)` | `function[T: equality](actual: T, expected: T) -> Unit uses Assert.Check` | `actual = expected` is `false` |
| `Assert.notEqual(actual, expected)` | `function[T: equality](actual: T, expected: T) -> Unit uses Assert.Check` | `actual = expected` is `true` |
| `Assert.isTrue(condition, message)` | `function(condition: Boolean, message: String) -> Unit uses Assert.Check` | `condition` is `false` |
| `Assert.fail(message)` | `function[T](message: String) -> T uses Assert.Check` | Always fails |

- When a check fails, that test terminates as failed without evaluating subsequent statements. Open `with` resources in the test are released from innermost scope outward ("User-defined effects and handlers (first release)" in [Effects](../01-spec/01-07-effects.md)).
- Checks can also be performed inside helper functions, which declare `uses Assert.Check`.
- `Assert.Check` operations are handled by the test runner as a handler. A user handler may also handle `Assert.Check` (e.g., when testing test helper functions).

### Substituting built-in operations

[Provisional] In tests, built-in operations are substituted with handlers. The following example verifies a function that reads a file and a function that launches an external command without using actual files or commands. `Process.run` and `Process.command` are specified in "Process" in [IO modules](../03-interop/03-07-io-modules.md). Because file and process functions live in modules under `Benitoite.IO`, test files import them as well.

```text
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.IO.Process

function readPort(path: String) -> Result[Integer, String] uses File.Read
  bind text <- try File.readText(path) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
  return Integer.parse(String.trim(text)) |> Option.okOr(o: _, error: "not a number")
end function

@test("readPort reads the number in the file")
function readPortReadsNumber() -> Unit uses Assert.Check, File.Read
  bind result <- handle
    readPort("app.conf")
  with
    case File.readText(path) ->
      Assert.equal(actual: path, expected: "app.conf")
      resume(Result.Ok("8080\n"))
  end handle
  Assert.equal(actual: result, expected: Result.Ok(8080))
end function

function tagRelease(tag: String) -> Result[Unit, String] uses Process.Run
  bind output <- try Process.run(Process.command(program: "git", arguments: ["tag", tag])) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
  return if Process.Output.exitCode(output) = 0 then Result.Ok(()) else Result.Error(Process.Output.standardError(output)) end if
end function

@test
function tagReleaseRunsGit() -> Unit uses Assert.Check, State, Process.Run
  bind calls <- Reference.new([])
  bind result <- handle
    tagRelease("v1.0")
  with
    case Process.run(command) ->
      Reference.set(reference: calls, value: List.append(xs: Reference.get(calls), x: Process.Command.arguments(command)))
      resume(Result.Ok(Process.Output(exitCode: 0, standardOutput: "", standardError: "")))
  end handle
  Assert.equal(actual: result, expected: Result.Ok(()))
  Assert.equal(actual: Reference.get(calls), expected: [["tag", "v1.0"]])
end function
```

The `handle` in `readPortReadsNumber` handles only `File.readText` among the operations of `File.Read`. Because an effect with only some operations handled is not eliminated from the type ("Typing effect declarations and handlers (first release)" in [Type system](../01-spec/01-06-type-system.md)), `File.Read` is still required in the function's `uses`. The same holds for `Process.Run` in `tagReleaseRunsGit`. Neither test actually reads a file or launches a command.

### Table-driven tests

[Provisional] No dedicated syntax is provided for table-driven tests. Put input/expected tuples in a list and check them sequentially inside a test.

```text
@test("add handles several cases")
function addCases() -> Unit uses Assert.Check
  List.forEach(xs: [Triple(1, 2, 3), Triple(0, 0, 0), Triple(-1, 1, 0)], f: lambda(value)
    Assert.equal(actual: add(a: Triple.first(value), b: Triple.second(value)), expected: Triple.third(value))
  end lambda)
end function
```

The test stops at the first failing tuple. Which tuple failed can be traced from the call trace shown in the failure report.

### Test execution

[Decision] `benitoite test <path>...` checks the specified files and runs the test functions written in each file. When a directory is specified, all `.bnt` files beneath it are treated as specified, with the specified directory as each file's root directory. Traversal excludes files named exactly `package.bnt` and does not enter subdirectories below the specified directory that contain a `package.bnt` directly inside them. To test a package, specify the package root. When no bound is specified, files with check errors report errors as in `check` without running tests, while tests in other files continue to run. If a directory yields no entry points, the runner still checks its root `package.bnt`. A settings rejection gives exit status 2 both when executing tests and with `test --check`.

[Provisional] Test functions in modules imported by a specified file are not run unless those module files are themselves specified.

[Decision] Ordinary `test`, `test --check`, and public `test_entries` call the same internal discovery routine once to select entry points. Argument path order and explicit duplicates are preserved, and files within a directory are ordered lexicographically by path. The root of a directly specified file is its parent directory. Directory traversal neither follows symbolic links nor adds them as entry points.

[Decision] Internal discovery returns the selected entry list with request indices together with overall discovery completion or failure (request index, path, and IO reason). On failure, only entry points already selected for earlier argument paths are retained; partial listings of a directory whose traversal failed are never returned. Both ordinary execution and non-executing inspection report discovery failure as E0101 and exit with exit status 2 without starting checking or execution of any entry point. Public `test_entries` discards partial lists and returns the existing `Err((path, error))`. Rationale: Prevents mistaking an aborted discovery for a successful run with fewer targets.

[Decision] Test collection after successful checking verifies that the entry AST and each test's binding and type exist; if any is missing, an internal error is reported and execution exits with exit status 3 rather than silently skipping targets or guessing missing types from return kinds. Rationale: Continuing execution with missing checked information risks reporting success while leaving tests unrun.

[Decision] Each test runs as a separate execution. Compiled programs are shared across runs, while per-run state (heap, tasks, resources) is separate per run ([Runtime](../02-impl/02-09-runtime.md)).

[Decision] The runner bundles per-file checking, compilation, execution-input creation, and verification of all test prototypes into preparation, reusing that artifact across all tests in the same file. If inputs cannot be created or a test prototype is missing, an internal error exits with exit status 3 without starting any test in that file. Sources are not reopened, and without a bound, the next file is prepared after finishing the current file's tests. State held between preparation and execution is specified in "Test execution" in [Script execution and embedding](../02-impl/02-11-embedding.md).

[Decision] When `--allow-effects` is specified, preparation of all entry points completes before execution begins. After each entry point's type checking, declared upper bounds are extracted from each test's binding, name, and span collected by `collect_tests` and checked for ID inclusion just like in "Pre-execution effect bound checking" in [CLI](06-01-cli.md#pre-execution-effect-bound-checking). One E0512 is emitted per insufficient function in entry-point and declaration order without compiling that entry point. Preparation continues for remaining entry points despite check failures, insufficiencies, or compilation limits, while internal errors and interrupts stop preparation. Only when all entry points succeed are retained artifacts consumed in entry order, running each test as a separate execution as usual. Rationale: Prevents earlier tests from performing external writes before a later entry point's rejection is known.

[Decision] When the whole run is rejected after discovery completes and before execution starts, no test result lines are emitted. Summary passed and failed counts are 0, and files not run equals the total entry-point count including error-free entries, test-free entries, and explicit path duplicates. Ordinary rejection exits with exit status 2, internal errors with 3, and interrupts with `interrupted=true` and exit status 130. Counts exceeding `u32` trigger an internal error rather than saturating. No summary is emitted on discovery failure, usage errors, or outer failures where target count cannot be determined. Rationale: Error-free entry points also never started due to whole-run rejection, so counting only failing entry points would underreport unrun files.

- A runtime error in one test fails only that test, and remaining tests continue. Runtime errors themselves cannot be caught from scripts.
- Tests must not depend on the execution order of other tests or whether other tests ran. The language implementation may run tests concurrently.
- The runner does not check permissions for actual IO operations; the first release has no runtime permission control ([Effects](../01-spec/01-07-effects.md)).
- Default `Log` output and `withTextLogger` output are also captured per test as ordinary standard error, included once in the `stderr` field in JSON Lines.
- Standard output and standard error written inside a test function are captured by the runner and shown in the report when that test fails. Standard input is connected to empty input.
- The runner does not call `main` in files; test files may omit `main`. `Process.arguments` inside tests returns an empty list.
- Calling `Process.exit` inside a test ends only that test and reports it as failed.
- Upon receiving an interrupt request (such as `SIGINT`), the runner cancels running tests, releases resources, reports results collected so far, and exits with exit status 130. Even if an interrupt request flag is observed after a test function finishes with a value, that test's result is neither reported nor counted before exiting as interrupted ("Test execution" in [Script execution and embedding](../02-impl/02-11-embedding.md)).

Real `Writer` release on interrupt is verified by separate-process checks in "Interrupt request testing (first release)" in [Compiler testing strategy](../07-quality/07-03-compiler-testing.md#interrupt-request-testing-first-release). The first signal verifies complete flushing of buffered short text and exit status 130; the second verifies mid-release synchronization via FIFO and default signal termination. Because ordinary `@test` has empty standard input, these signal and input-wait checks launch the real CLI `run`.

[Decision] Within a single `test` launch, ordinary tests, multiple entry points, and doc examples share the execution `Engine` and compiled normal/adapter `Component` tables for external functions. `Store`, `Instance`, external handles, deferred destruction queue, heap, and output remain separate per test. If no external function is called, neither execution preparation nor the interrupt watchdog is created. Static external-declaration matching still runs for each entry point and example and is never skipped due to shared artifacts. Preparation keys, limits, and watchdog lifetime are specified in "Execution" in [External functions](../03-interop/03-10-external-functions.md#execution). Rationale: Avoids recompiling external code repeatedly while keeping clean initial state per test.

### Doc examples

[Decision] `test --doc` extracts explicit examples from entry points' `///` and `//!` once and passes the same list to checking, execution, effect reporting, and allowance verification. Entry selection matches ordinary `test`, without recursively collecting docs from imported modules or the standard library. In each entry point, ordinary `@test` functions run first, followed by doc examples in original source-location order.

| Fence tag | `test --doc` | With `--check` |
|---|---|---|
| `benitoite test` | Runs `@test` inside the example via ordinary `Assert` | Signature, type, and effect checking only |
| `benitoite check` | Type and effect checking only | Same |
| `benitoite error` followed by `diagnostic` | Verifies static rejection and inclusion of all expected lines | Same |
| `benitoite` followed by `output` | Runs `main` and compares `stdout`/`stderr` | Checks `main` only; does not treat expected output as verified |

[Decision] Each example is an independent virtual module. It keeps the original entry form and root and uses a snapshot of settings observed while checking that entry. It does not inject original imports, private declarations, or `uses`. It does not load previously unobserved settings. If the example requires such settings, preparation fails with E0933, which does not satisfy an example expecting static rejection. Examples using public APIs write explicit `import`s and cross public/opaque boundaries. Importing an original entry point that defines `main` is rejected with E0320. Write self-contained examples or examples importing public modules without implicitly relying on the entry point's `main` or private declarations. Primary/secondary diagnostic spans and traces map back to the original comments.

[Decision] Preparation and allowance-bound checking of all entry points and runnable examples finish before the first execution begins. `main` in `run` examples obeys the same unhandled-effect restrictions as ordinary entry points, rejecting unhandled `Fail` and user-defined effects with E0506. `test`/`check`/`error` examples also undergo ordinary type and effect checking. Each example uses a fresh heap, tasks, and resources, with empty `stdin` and captured `stdout`/`stderr`. Effect bound checking is not runtime OS isolation.

[Decision] UTF-8 bytes of `output` are matched including the final newline, requiring empty `stderr` when stderr expectations are omitted. `error` requires static rejection and checks that every non-empty line in `diagnostic` appears in diagnostics. An expectation mismatch fails that example while later examples continue running; in non-executing checks, expectation mismatches yield `checkError` and exit status 2. Malformed example syntax is E0260.

[Decision] A file with no examples succeeds with 0 examples. Execution reports distinguish ordinary tests from doc examples, counting pass/fail of doc examples per example while storing multiple `@test` functions inside an example under `tests`. JSON Lines `docExample` has `id`, `mode`, original `location`, `outcome`, `stdout`, `stderr`, `failure`, and `tests`. `docSummary` reports counts of discovered `test`/`run`/`check`/`error` examples and `ignoredBlocks`, appearing right before the final `testSummary`. `passed`/`failed` in `testSummary` sum ordinary tests and completed doc examples. Non-executing checks emit no result or summary lines.

[Decision] Representative doc examples in standard library source are checked by `tests/stdlib_doc_examples.rs` in `benitoite-cli`. It parses original stdlib source and collects all docs (including public and private declarations) via the shared extractor, feeding doc-only inputs preserving original locations into the same `test --doc` preparation, allowance, and execution pipeline without injecting internal declarations or imports. It verifies a fixed list covering `List`, `Option`, `Result`, `String`, `Failure`, `Property`, `Scope`, `Range`, and `IO` totaling 9 `test`, 1 `run`, 1 `check`, and 4 `error` examples, never treating 0 extracted examples as success. Standard library doc examples are not recursively collected from user `test` runs.

### Non-executing test inspection

[Decision] `test --check <path>...` selects entry points via the same discovery as ordinary `test` and checks each entry point from loading through post-type-checking static external-declaration matching. It does not require `main` and accepts test-free files and empty directories. Checking continues for remaining entry points despite ordinary check errors, stopping on internal errors.

[Decision] Non-executing inspection does not build assertion tables (`AssertTable`), desugar, compile, construct VMs or `RuntimeParts`, or run user code or external functions. Existing constant evaluation during type checking and static verification of external declarations still run. Rationale: Verifies conformance to type and effect rules before execution; passing compilation limits or running under ordinary `test` is not guaranteed.

[Decision] Without a report option, standard output remains empty even on success, emitting no per-test results or summary. Warnings and errors are written to standard error in the existing `--diagnostics` format. Exit status is 0 for warnings only, 2 for check errors or `--deny-warnings` rejections, and 3 for internal errors. On discovery failure, checking does not start, diagnostics are written, and exit status is 2.

[Decision] Without `--doc`, entry points are checked on several threads, up to the available parallelism and at most eight, and the main thread writes diagnostics and the report in entry-point order, so the output is the same as checking them one at a time. At most twice as many entry points as threads are checked ahead of the last one written. When an internal error stops checking, the results of later entry points already being checked are discarded without being written. Doc example verification (`--doc`) and executing `test` still prepare one entry point at a time. Peak memory grows with the number of entry points checked at once, and each thread uses its own stage thread with the stack described in [Pipeline](../02-impl/02-01-pipeline.md); a launcher that limits memory for inspection must allow for that number. Rationale: Checking an entry point only reads files and shares nothing with other entry points except the directory listings below, so concurrency shortens the time without changing results.

[Decision] Interrupts are checked only before starting each entry point: the main thread reads the request once before handing an entry point to a thread. If an interrupt request is observed before entry point k, the entry points before k are checked and their diagnostics written, no entry point from k on is started, and execution exits with exit status 130 without emitting results or a summary. No reads are added after entry points or immediately before exit. Requests arriving after the last entry point has been handed out might not be reflected, and immediate halting of type checking is not guaranteed.

[Decision] Within one launch without `--doc`, a directory listing that was read successfully is reused by later module lookups and entry points, including whether each symbolic-link entry pointed to a directory; file contents and the resolution of paths to canonical absolute paths are read each time, and a listing that could not be read is read again. If another process changes a directory during the launch, later entry points may use the earlier listing. Rationale: Every entry point of a project looks up the same directories, and the language implementation itself does not change them during inspection.

[Decision] Non-executing JSON reports add the interval analysis aggregate `intervalAnalysis` to both the top-level report and each Target, returning `basis: localIntervals`, `coverage: all/some/none`, counts of type-checked original definitions, unsupported bodies, body budget overflows, whole-budget skipped scope, unidentified bodies, phase-stop breakdowns, and actual usage. Counts are summed across Targets, counting duplicate entry points as separate checks. Doc examples (including `check`/`error` examples) aggregate into the same Target as the ordinary entry point while preserving the rule excluding `check`/`error` examples from runtime effect unions. Field definitions, sum vs. max rules, discovery failure, and successful empty discovery are specified in "Additional interval analysis report" in [CLI](06-01-cli.md#additional-interval-analysis-report).

`coverage` is information for harnesses to explain analysis scope and is not used to gate report acceptance. Format version 1 for ordinary tests, version 2 for doc tests, and `complete` indicating completion of type/effect checking and contract extraction are preserved. Collected aggregates are retained even when rejected by `--deny-warnings`. Absence of warnings does not imply safety even with `coverage: all`. When the whole-program limit is hit and subsequent warnings are not obtained, adding definitions can change acceptance under `--deny-warnings`.

Harnesses use declared upper bounds from results satisfying the report acceptance conditions in "Non-executing inspection report for main" in [CLI](06-01-cli.md#non-executing-inspection-report-for-main) without adding `coverage: all` as an extra requirement. `complete: true` and `coverage: some` can coexist; conversely, promoting warnings to errors can produce `coverage: all` with `complete: false`.

[Decision] Non-executing inspection with `--report=json` matches the same `collect_tests` list against type-checked declared upper bounds by binding to return a single `testCheckReport`. Tests in imported modules are not added to the entry list. Succeeding test-free entries yield an empty array, failing entries yield undetermined null, and succeeding entries after failures are retained. Contracts including `Assert.Check`, descriptions, spans, source IDs, diagnostic mapping, and partial-result formats are specified in "Non-executing inspection report for tests" in [CLI](06-01-cli.md#non-executing-inspection-report-for-tests). Diagnostics stay solely inside the report, with no test results or summary emitted.

[Decision] Even when a file with the same display path is selected both directly and via a directory, each entry point and its root are retained without deduplicating explicit duplicates in the report. Traversal excludes links, whereas directly specified file or directory links are followed. Rationale: Preserves correspondence between reported entry points and those checked/executed by ordinary `test`.

[Decision] Effects for each test and doc example use the same `basis: declaredUpperBound`, name set `expanded`, and optional range array `bounds` as `main`. Top-level `aggregateEffects` uses the same shape, merging declared upper bounds of runnable ordinary tests and `test`/`run` examples. `check`/`error` examples return empty Effects (`expanded: []`, `bounds: []`) and `tests: []` regardless of entry selection; even if an example contains `main` or `@test` declared upper bounds, they are not reported and this emptiness does not signify a pure contract. `check`/`error` examples are excluded from runtime bound unions. Range kinds, `Top`, unknown, incomplete analysis, and legacy consumer interpretation follow the Effects rules in "Non-executing inspection report for main" in [CLI](06-01-cli.md#non-executing-inspection-report-for-main). Handled user-defined effects are never reintroduced into ranges or permission items.

In `test --allow-effects` and runnable doc example verification too, each name represents the upper bound over all targets of that kind. Declared-range precision is not conflated with missing names, and scoped CLI arguments are rejected as usage errors.

[Decision] `Assert.Check` is included in both each test's declared upper bound and the overall union, without the language implementation omitting it for confirmation screens. Supported report formats can be queried via `formats.testCheckReport: [1, 2]` in `--version=json`.

### Reporting results

[Provisional] The runner reports each test's name and outcome (pass or fail). For failed tests, it shows the following:

| Failure reason | What is shown |
|---|---|
| `Assert` check failure | Span of the failing check and call trace; both values for `Assert.equal` and `Assert.notEqual`; the string for `Assert.isTrue` and `Assert.fail` |
| Returned `Result.Error(message)` | `message` |
| Runtime error | Same content as runtime error reports (kind, span, call trace; [Diagnostics engine](../02-impl/02-10-diagnostics.md)) |

- Values are formatted by the language implementation in human-readable form: constructors and arguments for algebraic data types, field names and values for records, and elements for lists, maps, and sets. This formatting is not a language-callable function.
- [Provisional] For checks directly inside the body of a helper function with type parameters, the type of compared values is determined from the direct caller; from a caller supplying concrete types, it can be determined even across tail calls. For checks inside lambda bodies or `handle` bodies/clauses, candidate use sites are used rather than determining the defining invocation from the frame. For checks inside implementation methods, types are not determined from callers.

  When a function with type parameters calls another function via a tail call, the caller's type arguments are unavailable from the frame. In such cases or when passing a function as a value, a type is used only when type arguments at all use sites can be expanded and the shapes of the two compared values uniquely determine one type.

  Types can remain undetermined when candidates are missing (such as uses involving type parameters inside implementation methods) or when search cycles through self-recursive type-parameterized helper functions.

  Where a type cannot be uniquely determined, constructors are printed as `<constructor #n of an unknown type>`, where `n` is the 0-based constructor index in the type declaration. Checks whose compared values have concrete types print constructors by name. Rationale: Because runtime values carry no type tags distinguishing identically shaped types, undetermined type names are never guessed.
- [Decision] Formatting a single value is capped at 4 KiB (4,096 bytes). If exceeded, output is truncated at the last character boundary at or below 4,093 bytes with a trailing `…` (U+2026) indicating omission, keeping the total including `…` at or below 4,096 bytes. Traversal stops as soon as overflow is detected. Rationale: Values with shared structure can expand exponentially relative to value size, so capping bounds report size and formatting time.
- Finally, pass and fail counts are printed. Exit status indicates success if all tests pass and failure if any fails; exit status values are specified in [CLI](06-01-cli.md).

[Decision] Ordinary runs write per-test results and the final summary counts to standard output. Non-executing inspection output follows the previous section. Check-error diagnostics and internal-error reports go to standard error just like `check` and `run`. With `--diagnostics=json`, results are also written as JSON Lines—one line per test followed by a final summary line. Test results go to standard output because they are the primary output of `test`.

[Decision] Report formats are as follows:

- Text format matches Rust's `cargo test`: one line `test <file>: <name> ... ok` or `... FAILED` per test, where `<name>` is the quoted `@test` description if present or the function name otherwise.
- If any tests failed, a `failures:` heading follows all test lines, with a `---- <file>: <name> ----` heading and failure details from the table above for each failing test. Spans and call traces use the same text format as [Diagnostics engine](../02-impl/02-10-diagnostics.md). When a failure occurs inside a task spawned by a test function, the final entry in task-spawn traces is the test function's name rather than `main`; deadlock reports listing waiting tasks likewise name the first task after the test function (since the first task in a test is the test function). Any captured test output follows `---- captured stdout ----` and `---- captured stderr ----` headings.
- When writing a summary, the final line begins with `test result: ok.` or `test result: FAILED.` followed by pass and fail counts, appending `; {count} files not run` if any entry points did not run and `; interrupted` if ended by interruption. Only zero failed, zero not run, and not interrupted produce `ok`. Ordinary unbounded runs use the same wording.
- In text-format test lines and failure headings, terminal control characters in `<file>` are escaped just like diagnostic file display names ("Text format" in [Diagnostics engine](../02-impl/02-10-diagnostics.md)). JSON Lines `file` holds the original path verbatim.
- Even if tests run concurrently, results are reported in argument file order (lexicographical path order within directories) and declaration order of test functions within each file so reports stay deterministic across runs.

```text
test tests/sum.bnt: "adds two numbers" ... ok
test tests/sum.bnt: sumOfEmpty ... FAILED

failures:

---- tests/sum.bnt: sumOfEmpty ----
assertion failed: Assert.equal
  left:  3
  right: 4
  --> tests/sum.bnt:14:3
   = note: call trace (innermost first):
             sumOfEmpty
   = note: functions left by tail calls are not shown

test result: FAILED. 12 passed; 1 failed
```

- In JSON Lines format, one line with `kind` `"test"` is written per test with fields `file`, `name` (description or function name), `function` (function name), `location` (declaration span in diagnostic span format), `outcome` (`"passed"` or `"failed"`), `failure` (`null` on pass), and `stdout`/`stderr` (captured output strings).
- `failure` has `reason` (`"assert"`, `"error"`, `"runtime"`, or `"exit"`) and `message`, plus reason-specific fields: `"assert"` adds failing check span `primary` and `trace`, plus formatted value strings `left` and `right` for `Assert.equal`/`Assert.notEqual` (same strings as text format, subject to the 4 KiB cap and truncation rule); `"error"` places the `Result.Error` string in `message`; `"runtime"` adds JSON runtime-error report fields (`code`, `primary`, `trace`, `traceOmitted`, `taskOrigins`, etc.); `"exit"` adds `Process.exit`'s exit status `exitCode`.
- `"assert"` and `"exit"` also carry a `notes` string array like `"runtime"`. `"assert"` `notes` follow the same order as runtime-error `notes`: one note per release failure during shutdown (same wording as mid-shutdown release notes in "Reporting release failures" in [Diagnostics engine](../02-impl/02-10-diagnostics.md)) followed by the tail-call note last. `"exit"` `notes` list one such note per mid-shutdown release failure, or an empty array if none occurred.
- Internal `Failure::Exit` can also retain cause, optional message, and span of an explicit failure exit. For `die` in text format, the ordinary "called `Process.exit` with status 1" line is omitted, rendering the failure-exit report from "Exit status" in [CLI](06-01-cli.md) once before supplementary reports. JSON preserves `reason: "exit"`, `exitCode`, and `notes`, adding a `kind: "die"` diagnostic object under `die` only when present, without appending this report to captured `stdout`/`stderr`. Ordinary `exit` retains its existing format and still fails the test even with exit status 0. Source `or die` is also recorded as one failure while continuing to the next test.
- When writing a summary, the final line has `kind` `"testSummary"` with fields `passed`, `failed`, `filesNotRun` (unrun entry points due to check errors, etc., or all entry points on bounded whole-run rejection), and `interrupted` (whether ended by an interrupt request). A root with no entries that is rejected for its settings does not contribute to `filesNotRun`. Read the exit status alongside the summary even when all counts are zero.

[Decision] A successful empty directory and a succeeding test-free entry point return exit status 0 and a summary with 0 passed, 0 failed, 0 files not run, and `interrupted:false`. Consumers judge success using exit status, files not run, interruption, and summary-line presence rather than passed/failed counts alone. Passed, failed, and files-not-run counts are checked against `u32` bounds, triggering an internal error if exceeded.

### Property-based testing

[Decision] The unofficial module `Benitoite.Test.Property` provides pure generation, shrinking, and property trials in ordinary standard library source, imported via `import Benitoite.Unofficial.Test.Property`. No dedicated attribute or CLI seed option is added; an ordinary `@test` returns the result of `Property.check`. `test --check` checks only types and effects without executing generators, shrinkers, or properties.

`Gen[T]` is a public record with `run: function(generator: Random.Generator, size: Integer) -> Pair[T, Random.Generator]`, and `Shrinker[T]` is a public record with `candidates: function(value: T) -> ShrinkStep[T]`. `Random` refers to `Benitoite.Unofficial.IO.Random`.

`Config` fields are `seed`, `trials`, `size`, `maxShrinks`, and `maxShrinkWork` (all `Integer`), allowing full-range `seed`, `trials` 1–10000, `size` 0–10000, `maxShrinks` 0–100000, and `maxShrinkWork` 0–1000000. In `check[T](config, gen, shrinker, property)`, `property` has type `function(value: T) -> Result[Unit, String]` and the result is `Result[Unit, CheckFailure[T]]`. Invalid config returns `CheckFailure.InvalidConfig(String)` without invoking callbacks. Valid config threads the returned `Generator` forward and passes the same `size` to all trials. Direct calls to `Gen.run` are not clamped; `size` interpretation follows the retained function's contract.

[Decision] Basic generators are `constant[T](value)`, `map[A,B](gen, f)`, `both[A,B](left, right)`, `integer(low, high)`, `boolean()`, `float()`, `string()`, `list[T](element)`, `option[T](element)`, `stringMap[T](value)`, and length-bounded `listOfLength[T](element, minimum, maximum)` and `stringOfLength(minimum, maximum)`. `integer` returns `Result[Gen[refinement(x: Integer) where low <= x and x <= high], String]`, `listOfLength` returns `Result[Gen[refinement(xs: List[T]) where minimum <= List.length(xs) and List.length(xs) <= maximum], String]`, `stringOfLength` returns `Result[Gen[refinement(s: String) where minimum <= String.characterCount(s) and String.characterCount(s) <= maximum], String]`, and others return the corresponding `Gen`. Values from refined generators can be passed directly to positions expecting those refinement types. `f` in `map` has type `function(value: A) -> B`; `map` does not guess inverse maps or shrinkers. `both` threads random state left to right using the same `size`.

`integer` is inclusive of both endpoints, returning `Error` if `low > high` and not advancing random state if `low = high`. For `low < high`, it first draws a branch index via `nextInteger(0, 8)`: 0 yields 0 if in bounds (else `low`), 1 yields `low`, 2 yields `high`, and 3–7 draw `nextInteger(0, 2)` yielding `high` on 0 or drawing from the half-open interval `nextInteger(low, high)` on 1, threading state on each draw. It supports the full integer range without computing `high+1` or `high-low`. Overlapping value probabilities sum, and uniform distribution is not guaranteed.

To return the drawn value at the refinement type, `integer`'s body checks by comparison that the `nextInteger(low, high)` result lies within the endpoints before returning, returning an endpoint if outside. Because `nextInteger`'s contract guarantees values stay in bounds, draw order and value distribution are unchanged.

`listOfLength` returns `Error` at construction unless `0 <= minimum <= maximum`; otherwise each run draws length `n` by the same rule as `integer(minimum, maximum)` and invokes the element generator `n` times with the same `size` (length does not depend on `size`). `stringOfLength` passes a scalar-value element generator using the same rule as `string` below to `listOfLength` and joins via `String.fromCharacters`.

`boolean` draws 0/1; `float` chooses with 1/4 each among 0, 1, -1, and `[-1,1)` from `nextFloat`, returning only finite values; `string` draws an index in `[0, 0x10F800)` and adds `0x800` at or above `0xD800` to map onto valid Unicode scalar values.

`string`, `list`, and `stringMap` use lengths, element counts, or draw counts in `0..size`; direct calls to their built-in `run` also require `size` in 0–10000. Nested generators receive the same `size` rather than enforcing an absolute total-element cap. `stringMap` generates key then value each time, retaining the first value on duplicate keys without redrawing to fill gaps. `option` chooses `None` with 1/4 and `Some` with 3/4. The PRNG algorithm itself follows the contract in "Random" in [IO modules](../03-interop/03-07-io-modules.md#random).

[Decision] Shrinkers are `shrinkInteger()`, `shrinkBoolean()`, `shrinkFloat()`, `shrinkString()`, and element-taking `shrinkList[T: equality](element)`, `shrinkOption[T: equality](element)`, and `shrinkStringMap[T: equality](value)`. Integers propose 0 and values repeatedly halved toward 0 without negating the minimum integer; floats propose 0 and halved finite values (only 0 for non-finite values); booleans propose `false` from `true`. `String` and `List` propose empty, contiguous-slice removals (chunk sizes halving from half length down to 1, sliding from start to end per chunk size), then shrinking one element at a time (`String` operates on scalar values, not bytes). `Map` proposes removing one key at a time in key order then shrinking values; `Option` proposes `None` then shrinking the payload. Built-ins filter out candidates equal to the original or already seen. General `Gen`, `Shrinker`, and `check` do not require equality constraints.

[Decision] `refineShrinker[A, B](base: Shrinker[A], narrow: function(value: A) -> Result[B, Refinement.CheckError], widen: function(value: B) -> A) -> Shrinker[B]` builds a shrinker for refinement type `B` from a shrinker for base type `A`. It maps the value back to `A` via `widen`, draws candidates from `base` in order, and applies `narrow` (typically `Refinement.check`) to each: `Ok` candidates become `Yield`, while `Error` candidates become `Skip`, so candidates failing the refinement are never passed to the property and work budget is still charged normally. Rationale: Candidates from the base type's shrinker cannot be used directly at a refined type position.

[Decision] Public `ShrinkStep[T]` representing one candidate step at a time has three constructors: `Done`, `Yield(T, function() -> ShrinkStep[T])`, and `Skip(function() -> ShrinkStep[T])`. `Done` ends iteration, `Yield` produces one candidate and continuation, and `Skip` advances without producing a candidate; held thunks are called only when the consumer advances.

`mapSteps[A,B](steps: ShrinkStep[A], f: function(value: A) -> B) -> ShrinkStep[B]` maps only `Yield` values while preserving `Done` and `Skip`. `appendSteps[T](left: ShrinkStep[T], right: function() -> ShrinkStep[T]) -> ShrinkStep[T]` preserves `left`'s candidates and `Skip`s in order and returns `Skip(right)` when `left` reaches `Done`, invoking `right` only when stepping into that `Skip`. Both place recursive calls from continuations in tail position without eagerly traversing all candidates, and neither requires `equality` on input or output types.

Standard shrinking constructs public `ShrinkStep` via private helpers yielding one candidate at a time. Deduplication performs one comparison per step against the original value and previously seen candidates, returning intermediate comparisons as `Skip`; once the final comparison confirms novelty, it may return `Yield`. `equality` and first-seen order are preserved. Extracting `String` scalar sequences and key-ordered `Map` input sequences is distinct from generating all candidates up front.

[Decision] Public `Shrinker` also returns `ShrinkStep` one step at a time without materializing a full `List` of candidates first. The initial `candidates(value)` call and each invocation of a `Yield`/`Skip` continuation thunk each count as 1 unit of work immediately before execution. Candidate generation, one comparison against the original or a seen candidate, advancing internal state by one step, and obtaining `Done` each form one step; constructing `Skip`/`Yield` in the comparison step is not double-counted. Calling `property` on a candidate counts as 1 work unit and 1 shrink trial. Ordinary trials and the initial failure do not count toward shrink budgets.

[Decision] Shrinking starts from the first property `Error`: an `Ok` candidate advances the current continuation, while an `Error` adopts that candidate and message and rebuilds the candidate stream. `shrinks` and `shrinkWork` accumulate across restarts. If `maxShrinks` or `maxShrinkWork` is 0, the shrinker is never called and limit reached is recorded. Once either budget is exhausted, no further generation, comparison, or `property` call occurs. If `Done` was already obtained, `limitReached` is false even when equal to the limit; if an unknown continuation remains, it is true without invoking the continuation just to check. Untested `Yield` values are never adopted as the failing value. Hand-written duplicate or cyclic candidates still consume trial budget without adding implicit equality checks to `check`.

In built-in `List`, `String`, and `Map` shrinking, internal cost per candidate generation or structural comparison depends on value size. Because budgets do not guarantee absolute bounds on callback termination, CPU time, or allocation, keep `size` small. Driving loops use tail calls. Runtime errors and interrupts propagate as ordinary termination, and functions performing IO, `Assert`, or `exit` do not fit pure callback types.

Failures return `CheckFailure.Falsified(Counterexample[T])`, where `Counterexample` has fields `config`, 1-based `trial`, `original`, `reduced`, `originalMessage`, `message`, `shrinks`, `shrinkWork`, `limitReached`, and `libraryVersion`. Inputs and corresponding failure messages are kept aligned, and minimality of `reduced` is not guaranteed. The library's generation/shrinking rule version is `2.0.0`.

`formatFailure[T](failure, show)` takes `function(value: T) -> String` and formats config, version, original and reduced inputs/messages, shrink trial count, work count, and limit reached into a string. Ordinary `@test` returns this once via `Result.Error`; when connecting to `Assert`, invoke it once at the end of trials.

With the same `seed`, `config`, generation/shrinking rule version, property, and hand-written functions, trials run in the same order. If the display function omits input details, full reconstruction from reports is not guaranteed; keep concrete inputs as ordinary fixed examples for long-term reproduction. Cross-version contracts of `Random.fromSeed` are not extended to cross-version guarantees of `Property` rules, and the same `seed` alone does not reproduce counterexamples from older versions; preserve `libraryVersion`, `GENERATOR_VERSION`, config, hand-written function source, and concrete counterexamples.

The development declaration-collection example reads type structures without checking bodies; its success is neither `test --check` success nor test enumeration/execution ("Declaration inventory for external derivation" in [Standard library](../03-interop/03-06-stdlib.md#declaration-inventory-for-external-derivation)). The external derivation tool generates ordinary zero-argument functions `genPerson() -> Property.Gen[Person]` and `shrinkPerson() -> Property.Shrinker[Person]` from monomorphic records, matching function visibility to the type.

[Decision] Auto-generation handles `String`, `Boolean`, full-range `Integer`, finite `Float`, `List`, `String`-keyed `Map`, `Option`, and records designated as other Property targets. When a field's outer refinement is an `Integer` interval, `List` length interval (including non-empty), or `String` character-count interval, it generates via `integer`/`listOfLength`/`stringOfLength` and shrinks via `refineShrinker` to refinement-preserving candidates. `List` and `String` length upper bounds use `min(upper, max(lower, size))`, satisfying declared lower bounds even when `size` is 0. Conditions referencing earlier fields or the whole record, disjunctions, excluded values, other measures (including `String.byteLength`), container-element refinements, and refined-alias targets are not generated and are rejected with `derive.unsupported_refinement`. Generation threads random state in declaration order. Non-recursive containers reuse the same `size`, while recursive components use the finite basis and total budget in "Property generators for records" in [Text and data processing](../03-interop/03-08-text-and-data.md#property-generators-for-records). Shrinking chains single-field changes in declaration order via `mapSteps` and `appendSteps`, deferring both calling each field's shrinker factory and calling `candidates` until reaching that field. Per-field custom functions are specified as pure monomorphic zero-argument pairs returning `Gen[FieldType]` and `Shrinker[FieldType]`, verified against signatures before generation. Cross-field invariants on a record are not guaranteed by type structure; write whole-type generators and shrinkers by hand when needed.

Nested `Option` for Property alone remains distinct; when combined with JSON, it also needs to satisfy JSON's supported scope. Records from other modules use public types and public generator functions from those modules. Recursion is limited to passing type arguments in the same order within the same module. Types with type parameters take `Gen`/`Shrinker` only for used parameters in declaration order, never for phantom parameters. `equality` required for standard-container shrinking propagates to the shrinker signature and not to the generator. `Show` and `Order` are generated on separate explicit request. Procedures and configuration are specified in "Property generation contracts" in [Generated-region management](../../../tools/derive/README.md#property-generation-contracts). Tool version and config hash are stored in generation records and attached when reporting counterexamples. Reproducibility requires matching type structure, configuration, version, hand-written functions, and property.

External derivation self-checks pass generated JSON conversions, generators, and shrinkers through ordinary `check` and `test` in addition to managed-region editing and verification ("Management and verification of external derivation" in [Standard library](../03-interop/03-06-stdlib.md#management-and-verification-of-external-derivation)). When using generated regions, also verify record agreement with the tool's `check`. The ordinary test runner does not read generation records.
