# Benitoite Language Reference

<!--
How the code examples in this file are checked (crates/benitoite-cli/tests/reference_examples.rs):
- A `benitoite` block is run, and its standard output is compared with the `output` block after it.
  A last line `exit N` in the `output` block is the expected exit code (0 when absent).
  A `stderr` block after the `output` block is the expected standard error (empty when absent).
- A `benitoite check` block is only checked; it must have no errors and no warnings.
- A `benitoite test` block is run with `benitoite test`; all its tests must pass.
- A `benitoite error` block must fail `benitoite check`, and every line of the `diagnostic` block after it must appear in the report.
- A `files` block before an example creates a file next to the script: the first line is `name: <file name>`, the rest is the content.
  A name with `/` creates the directories on the way.
- Blocks with other info strings (such as `text` and `sh`) are not checked.
-->

This reference describes Benitoite `0.0.15`, including the experimental features in [section 21](#21-experimental-packages-and-external-functions). It explains how to write and run Benitoite scripts, with examples. Every example marked as a program in this file is checked against `benitoite` by the test suite of the repository.

To install `benitoite`, see [Installing Benitoite](install.md).

Benitoite is a statically typed functional scripting language. A script is a `.bnt` file. Before anything runs, `benitoite` checks the types of the script and the effects it uses: what each function may do outside the program, such as writing files or starting commands. Scoped effects also express static upper bounds on operation targets. The checks guarantee only that the script follows these rules. They do not guarantee that the script does what you intended, that an outside operation succeeds, or that the script finishes. Have the agent or harness inspect the declared contracts before execution and use its sandbox for runtime isolation; target bounds do not enforce runtime permissions or information-flow control.

## Contents

1. [A first script](#1-a-first-script)
2. [The command line](#2-the-command-line)
3. [Program structure](#3-program-structure)
4. [Basic types and literals](#4-basic-types-and-literals)
5. [Operators](#5-operators)
6. [Functions and lambdas](#6-functions-and-lambdas)
7. [Data types, records, and pattern matching](#7-data-types-records-and-pattern-matching)
8. [Constants and type aliases](#8-constants-and-type-aliases)
   - [Refinement types](#refinement-types)
9. [Errors: `Option`, `Result`, and `try`](#9-errors-option-result-and-try)
10. [Effects](#10-effects)
11. [Effect handlers](#11-effect-handlers)
12. [Modules](#12-modules)
13. [Type classes](#13-type-classes)
14. [Explicit laziness](#14-explicit-laziness)
15. [Mutable cells, resources, and tasks](#15-mutable-cells-resources-and-tasks)
16. [Tests](#16-tests)
17. [Formatting](#17-formatting)
18. [Diagnostics](#18-diagnostics)
19. [The standard library](#19-the-standard-library)
20. [Compatibility](#20-compatibility)
21. [Experimental: packages and external functions](#21-experimental-packages-and-external-functions)

## 1. A first script

Save the following as `hello.bnt`:

```benitoite
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  Console.writeLine("Hello, world!")
end function
```

```output
Hello, world!
```

Check it, then run it:

```sh
benitoite check hello.bnt
benitoite run hello.bnt
```

`check` prints nothing when the script has no errors and no warnings. `run` checks the script again and then calls `main`.

The first line imports the module `Console`. The signature of `main` says, after `uses`, that it writes to the console (`Console.Write`). A function that does something outside the program must list it this way, and so must every function that calls it. Reading the `uses` of `main` tells you the kinds of operations a script may perform; it does not tell you their targets or results.

## 2. The command line

```text
benitoite [options] <script> [script arguments...]
benitoite run   [options] <script> [script arguments...]
benitoite check [options] <script>
benitoite test  [options] <path>...
benitoite fmt   [options] <path>...
benitoite skill install|uninstall [--user | --project] [--agent <name>]...
benitoite skill list [--format=text|json]
benitoite skill show [--format=text|json] <logical-name>
benitoite package add|update|move ...
benitoite ide <operation> [options] [arguments...]
benitoite --help
benitoite --version
benitoite --version=json
benitoite --licenses
```

| Command | What it does |
|---|---|
| `run` | Checks the script and calls its `main`. Arguments after the script path are passed to the script (`Process.arguments()`), also when they start with `-`. |
| `check` | Checks the script without running it. |
| `test` | Runs the test functions in the given files, or in all `.bnt` files under the given directories, except `package.bnt` and nested packages. See [Tests](#16-tests). |
| `fmt` | Rewrites the given files, or all `.bnt` files under the given directories, in the standard layout. See [Formatting](#17-formatting). |
| `skill` | Installs or removes the bundled Agent Skill, or lists and retrieves its embedded documents without installing them. See [Installing Benitoite](install.md#3-install-the-agent-skill). |
| `package` | Experimental. Adds, updates, or moves local dependency declarations. See [The package commands](#the-package-commands). |
| `ide` | Answers questions about the code of a directory without running it, and renames names with a checked diff. See [Exploring code with `ide`](#exploring-code-with-ide). |
| `--help` | Prints the usage. |
| `--version` | Prints the version of `benitoite` on the first line (`benitoite 0.0.15`) and the Unicode version used by character functions on the second line (`Unicode 17.0.0`). |
| `--version=json` | Prints version, build, and supported-format information as one JSON object. It must be the first argument and accepts no following arguments. |
| `--licenses` | Prints the licenses of the third-party software in the executable. A build from source does not contain this list and says so. |

`<script>` is a file, or a directory that contains `main.bnt`. The file name and its extension are not checked, except that `package.bnt` is a settings file and cannot be the starting file. The module-loading root, the *root directory*, is the parent of the supplied file for a single-file entry, or the supplied directory for a project entry. The script can import modules from that directory and its subdirectories and from the standard library ([Modules](#12-modules)).

Pass the directory to check or run a project. Benitoite reads `package.bnt` in that directory if present and loads declared local dependencies (see [section 21](#21-experimental-packages-and-external-functions)). It does not look outside the root for the project's settings file. If you pass a file instead, Benitoite does not read `package.bnt` and rejects any `dependency` block in the starting file with `E0932` and exit status 2.

To treat one file as an entry of a project rooted elsewhere, pass `--root=<directory>` to `check`, `test`, `test --check`, or `run`. The file must be under that directory after resolving symbolic links, outside any nested package root, and not named `package.bnt`; `--root` cannot be combined with a directory path. Benitoite reads the root's `package.bnt` and shows the entry and imported modules from the root's display name: with `--root=.`, `A/X.bnt` is shown as `./A/X.bnt` and `Lib/M.bnt` as `./Lib/M.bnt`, while `--root=proj/` shows `proj/A/X.bnt` and `proj/Lib/M.bnt`. The report Target keeps `entryForm: "project"` and `rootSource: "projectRoot"`.

To send HTTP client connections through an explicit HTTP proxy, pass `--http-proxy=http://[user:password@]host[:port]` to `run` (including when `run` is omitted) or executing `test`. The port defaults to 80; the path must be empty or `/`; other schemes, paths, queries, fragments, and control characters are usage errors. `check`, `test --check`, and `fmt` reject the option. When it is present, every connection made by `Http.get`, `Http.send`, and `Http.sendIn`, including a plain `http` destination, goes through the proxy with `CONNECT host:port`; the client does not use absolute-form requests. A proxy that permits `CONNECT` only to ports such as 443 rejects plain HTTP destinations. A non-200 proxy response returns `NetworkErrorKind.Other` without the proxy response body. Failure to reach the proxy returns the corresponding network failure and never falls back to a direct connection. When the option is absent, proxy environment variables are ignored. The value is not echoed in usage errors or preflight summaries. A user name and password written in the URL may be visible to other users of the same machine in the process list (`ps` and similar tools). `Http.Listen` is unaffected.

The script and its modules must be regular files. A path to a pipe, such as `/dev/stdin` connected to a pipe or `<(...)` in the shell, cannot be read and is reported as `E0101`; write such a script to a temporary file and pass that path.

`benitoite script.bnt` without a command means `benitoite run script.bnt`. A file whose name is a command (such as `check`) is run as `benitoite ./check`. The names `server`, `mcp`, `sign`, `verify`, `repl`, and `lsp` are reserved for later versions; `benitoite server` is a usage error.

To run a script directly, make the file executable and put this line first:

```text
#!/usr/bin/env benitoite
```

On Linux, do not write `#!/usr/bin/env benitoite run`: Linux passes everything after the interpreter name as one argument. To pass options, use `env -S`, as in `#!/usr/bin/env -S benitoite --max-call-stack=2GiB`.

### Options

For `run` and `check`, options come after the command and before the script path (or before the script when `run` is omitted). For `test` and `fmt`, options may also follow paths. Unknown options, repeated options, missing or invalid values, and options that the command does not accept are usage errors with exit status 2. Value options in this table require `=`, except that `--allow-effects` also accepts a separate value.

| Option | Meaning | Default |
|---|---|---|
| `--diagnostics=text` or `--diagnostics=json` | Format of diagnostics and error reports. For `test`, also the format of the test results. | `text` |
| `--proof-steps=<N>` | Positive step limit per refinement proof query for `check`, `run`, and `test`. `fmt` rejects the option. | `100000` |
| `--max-call-stack=<size>` | Limit for nested calls in `run` and `test` (for `test`, per test), written as an integer with `KiB`, `MiB`, or `GiB`, such as `512MiB`. | `1GiB` |
| `--deny-warnings` | Treat warnings as errors in `check`, `run`, and `test`. | off |
| `--report=json` | For `check` and `test --check`, write a single JSON inspection report to standard output. See [Inspection reports](#inspection-reports). | off |
| `--root=<directory>` | For `check`, `test`, and `run`, treat each given file as an entry of the project rooted at the directory. The file must be under it, outside nested package roots, and not named `package.bnt`; a directory path cannot be combined with it. See [section 2](#2-the-command-line). | off |
| `--http-proxy=<URL>` | For `run` and executing `test`, send every HTTP client connection through `http://[user:password@]host[:port]`. The port defaults to 80; the path is empty or `/`. See [section 2](#2-the-command-line). | off |
| `--allow-effects=<names>` or `--allow-effects <names>` | For `run` and executing `test`, compare each entry function's declared effects against an allowed set before execution. See [Effect limits before execution](#effect-limits-before-execution). | no limit |
| `--work=<path>` | For `run` and executing `test`, register an existing directory as the `{work}` path base. `check`, `test --check`, and `fmt` reject the option. | not registered |
| `--tmp=<path>` | For `run` and executing `test`, register an existing directory as the `{tmp}` path base. `check`, `test --check`, and `fmt` reject the option. | not registered |
| `--secrets=<path>` | For `run` and executing `test`, register an exact path or tree as the `{secrets}` path base; repeatable. An empty `--secrets=` registers the empty set and cannot be combined with paths. `check`, `test --check`, and `fmt` reject the option. | not registered |
| `--preflight=text` or `--preflight=json` | For `run` and executing `test`, write a pre-execution summary to standard error before each target starts, then run. JSON is one version-1 `runPreflight` object per target. `check`, `test --check`, and `fmt` reject the option. | off |
| `--doc` | For `test`, include documentation examples. See [Documentation examples](#documentation-examples). | off |
| `--check` | For `test`, check without running tests. For `fmt`, report the files that would change, without rewriting them. | off |
| `--profiler-output=<path>` | For `run`, executing `test`, and `check`, measure where the script spends time and memory in terms of functions and source lines, and write the profile to the file. See [Profiling](#profiling). | off |
| `--profiler-sampling=time` or `--profiler-sampling=calls` | For `run` and executing `test`, sample stacks by elapsed time or by counted calls. | `time` |
| `--profiler-time-interval=<integer><unit>` | Interval of time sampling with a required unit `us`, `ms`, or `s`, from `100us` to `1s`. Only in `time` mode. | `1ms` |
| `--profiler-calls-interval=<integer>` | Mean number of calls between call-count samples, from 1 to 4,294,967,295. Only with `--profiler-sampling=calls`. | `10000` |
| `--profiler-alloc-interval=<size>` | Mean number of allocated bytes between allocation samples, as a byte count or an integer with `KiB`, `MiB`, or `GiB`, from 1 byte to `1GiB`. | `512KiB` |
| `--profiler-max-frames=<integer>` | Maximum number of call frames read for one sampled stack, from 8 to 4,096. | `256` |
| `--profiler-format=json` or `--profiler-format=folded` | Write the JSON profile, or for `run` and executing `test` the sampled stacks as folded stacks for FlameGraph. | `json` |

The four `--wasm-*` options for `run` and executing `test` are described under [Execution limits and statistics](#execution-limits-and-statistics).

### Profiling

`--profiler-output=<path>` makes `run` and executing `test` (including `--doc`) write a run profile and makes `check` write a check profile to the path. A run profile holds sampled stacks of language functions with their source lines, the time spent waiting, idle, in collections, and in external functions, allocation samples, effect-operation counts, and stage times. A check profile holds the time of each checking stage and of each checked body, with the refinement proof steps of each body and the 20 most expensive proof leaves. Profiles contain no language values. Read `formats.runProfile` and `formats.checkProfile` in `benitoite --version=json` for the supported versions.

```sh
benitoite run --profiler-output=out/p.json report.bnt
benitoite run --profiler-output=p.json --profiler-sampling=calls sim.bnt
benitoite test --profiler-output=t.json --profiler-alloc-interval=64KiB tests/
benitoite check --profiler-output=c.json report.bnt
benitoite run --profiler-output=p.folded --profiler-format=folded main.bnt
```

Every other `--profiler-` option requires `--profiler-output`, even with its default value. `check` accepts only `--profiler-output` and `--profiler-format=json`; `test --check`, `fmt`, `package`, and `skill` reject every `--profiler-` option. With `--profiler-sampling=calls`, two runs of a deterministic program give the same samples. The profile file is opened only after every usage check succeeds and is written once when the command ends, including on errors, `Process.exit`, and an interrupt request. Profiling does not change the program's output or exit status; if the profile cannot be written, one line naming the path is added to standard error. The profile is written by `benitoite`, not by the script, so it needs no `File.Write` permission.

Allocation samples estimate the bytes allocated in total at each stack, not the memory still in use. Folded stacks hold only the sampled stacks, without waits, allocations, or the other parts of the JSON profile. A tail call replaces the calling frame, so a loop written as tail recursion appears as one frame, and a function that ends with a tail call is not shown below the function it calls.

### Exit status of `run` and `check`

| Status | Meaning |
|---:|---|
| 0 | `check` found no errors, or `main` returned `()` or `Result.Ok(())`. |
| 1 | `main` returned `Result.Error`, the program stopped with a runtime error or ran out of a resource, or a command-line argument is not valid UTF-8. |
| 2 | The script has check errors (or warnings with `--deny-warnings`), exceeds `--allow-effects` (`E0512`), cannot run because of a limit of `benitoite`, or cannot be read; or the command line is wrong. |
| 3 | An internal error of `benitoite`. Please report it. |
| 130 | `run` received `SIGINT` or `SIGTERM`. It cancelled all tasks, released resources, and flushed output before ending. |

A script that calls `Process.exit(n)` ends with `n` (0 to 255). Because 1, 2, and 3 can come from `Process.exit` too, a tool that runs scripts can tell them apart by whether standard error contains a report in the format of `benitoite`.

For `run` and `check` without `--report=json`, diagnostics, runtime errors, the message of `Result.Error` returned by `main`, and usage errors go to standard error. Standard output contains only what the script writes. If the reader of standard output or standard error goes away (a closed pipe), the program stops with a runtime error and exit status 1. Inspection reports instead contain their diagnostics in the single JSON object on standard output.

`benitoite` sets no limit on memory. To limit it, use the tool that starts `benitoite` (`ulimit`, a container, or the agent harness).

### Version and supported formats

Use `benitoite --version=json` to discover the formats that an executable supports. Check both the required key in `formats` and an integer version that your tool understands; do not infer capabilities from the release version alone. For example, a build with unknown commit and dirty state can return:

```json
{
  "schemaVersion": 1,
  "kind": "version",
  "name": "benitoite",
  "version": "0.0.15",
  "unicodeVersion": "17.0.0",
  "displayWidthUnicodeVersion": "17.0.0",
  "build": {
    "commit": null,
    "dirty": null,
    "target": "aarch64-apple-darwin",
    "provenance": {"commit": "unknown", "dirty": "notCollected"}
  },
  "formats": {
    "version": [1],
    "diagnostics": [1],
    "testResults": [1, 2],
    "checkReport": [1],
    "testCheckReport": [1, 2],
    "effectLimit": [1],
    "loaderEnvironment": [1],
    "skillList": [1],
    "skillDocument": [1],
    "sourcePaths": [1],
    "importRoot": [1],
    "httpProxy": [1],
    "runProfile": [1],
    "checkProfile": [1],
    "ideOutline": [1],
    "ideDefinition": [1],
    "ideReferences": [1],
    "ideHover": [1],
    "ideDoc": [1],
    "ideDiagnostics": [1],
    "ideEffects": [1],
    "ideObligations": [1],
    "ideSearchType": [1],
    "ideRename": [1]
  },
  "loaderEnvironment": {
    "schemaVersion": 1,
    "mode": "always",
    "deniedPrefixes": ["DYLD_", "LD_"],
    "nameComparison": "asciiCaseInsensitive",
    "inherited": "unchanged",
    "errorKind": "InvalidInput"
  }
}
```

`unicodeVersion` describes character classification and conversion. The optional `displayWidthUnicodeVersion` describes display width separately: this build always emits `"17.0.0"`; older executables may omit it. The human-readable `--version` output keeps its two lines.

`build.commit` is a full lowercase hexadecimal Git object ID or `null`. `build.dirty` is a boolean or `null`; `null` means unknown, not a clean tree. Dirty state is not collected automatically: an unspecified build input gives `provenance.dirty: "notCollected"`. An explicit build input, including an explicit unknown value, gives `"environment"`. Commit provenance is `"environment"`, `"git"`, or `"unknown"`. These are values embedded at build time, not observations of the runtime environment. See [Build information](install.md#build-information) for inputs, monitoring limits, and when to rebuild.

`diagnostics: [1]` and version 1 of `testResults` refer to the existing JSON Lines formats, including `kind: "die"`, `code: null`, and test `failure.die`. Those lines have no added `schemaVersion` or initial version record. `checkReport` and `testCheckReport` describe the single-object reports below. `effectLimit` versions the option syntax, set comparison, and `E0512` contract; it is not an output object. `loaderEnvironment` describes the [explicit environment restriction](#io-and-network-behavior). `skillList` and `skillDocument` describe [embedded Skill queries](install.md#read-the-skill-without-installing-it). `sourcePaths` means that a module under the root directory is shown as the root's display name joined with the module's path relative to the root, so within one invocation the same module has the same display path from every entry point that shares that root. `importRoot` means that `check`, `test`, `test --check`, and `run` accept `--root=<directory>` and treat the file as a project entry rooted there; the root's `package.bnt`, the `project` entry form, and display paths built from the `--root` text apply. `httpProxy` means that `run` and executing `test` accept `--http-proxy=<URL>` and send every HTTP client connection through that proxy, as described in [section 2](#2-the-command-line). `runProfile` and `checkProfile` describe the run and check profiles written by `--profiler-output` ([Profiling](#profiling)); version 1 also covers the `--profiler-` options and folded stacks. The `ide` format names describe the JSON reports of the `benitoite ide` operations ([Exploring code with `ide`](#exploring-code-with-ide)).

Removing fields or changing their types, required presence, or meaning changes the corresponding format version, as does adding a classification that requires a new interpretation of success. An optional field that can be ignored without changing the meaning may be added within the same format version. Treat unknown formats, statuses, and effect names as unsupported, not as success or an empty effect set.

### Inspection reports

Reported upper bounds include [file-level effect declarations](#file-level-effect-declarations).

These commands check scripts without executing user functions:

```sh
benitoite check --report=json main.bnt
benitoite test --check --report=json tests/
```

`check` requires `main`; `test --check` uses the same file and test selection as executing `test` and requires no `main`. Neither mode generates Benitoite bytecode or runs a VM. Existing compile-time constant evaluation and static checking of external declarations still take place. An external WASM component may be compiled for that static check, without being instantiated or called. A successful inspection does not guarantee that later code generation will fit the compiler's limits.

When `proofSteps` is present, `functions[]` includes attributed top-level functions and implementation methods. `symbol` is a declaration name, not a unique identifier. Use the declaration-name `location` to distinguish same-named rows and the dependency `alias` to match the owning package. The per-declaration `limit.source` is `function`. The report’s separate `limits` object describes execution settings, not proof steps, and is null before those settings are resolved.

`--report=json` accepts only this spelling, without a separate value. It can be combined with `--diagnostics=json`; diagnostics then appear only inside the report. Explicit `--diagnostics=text` is a usage error, while leaving diagnostics unspecified is allowed. `test --report=json` without `--check` is a usage error and runs no tests. `test --check` rejects `--max-call-stack`, every `--wasm-*` option, `--allow-effects`, `--preflight`, `--http-proxy`, `--work`, `--tmp`, `--secrets`, and every `--profiler-` option, even when the given value equals the default. `run` and `fmt` do not accept reports.

After a valid report option has been recognized within the command's option range, recognizable usage errors are also returned in a report, regardless of whether the error precedes the option. For `check`, that range ends at the script path; for `test`, it includes options before and after paths. A known option's separate value is consumed while scanning, even when that spelling is invalid, so a value that happens to be `--report=json` does not enable reports. Without a recognized report option, usage errors remain text on standard error.

Each report is one UTF-8 JSON object followed by LF on standard output. It includes warnings, check errors, usage errors, and caught internal errors, without repeating them on standard error. It writes no test result or summary lines. Object key order and JSON whitespace are not part of the contract.

| Common field | Meaning |
|---|---|
| `schemaVersion`, `kind` | Integer `1` for `"checkReport"` and ordinary `"testCheckReport"`; integer `2` for `test --doc` inspection. |
| `producer` | `{name, version, build}`, with the same version and build information as the version query. |
| `status` | `"ok"`, `"checkError"`, `"usageError"`, or `"internalError"`; test inspection can also return `"interrupted"`. |
| `complete` | True only when selection, every target's check, and contract extraction have succeeded. |
| `targetsComplete` | Whether entry selection or directory discovery finished; independent of type-checking success. |
| `executed` | Always `false`. |
| `requestedTargets` | `[{requestIndex, path}]`, in argument order, with zero-based indices and the supplied paths, including invalid ones. |
| `targets` | Entries in discovery order: explicit argument order, and lexical file order within each directory. |
| `sources` | `[{sourceId, displayPath, kind, contentHash}]`, in target order and then source-file ID order. `kind` is `"user"` or `"prelude"`; the latter includes all embedded standard-library sources. |
| `sourceSets` | `[{targetId, sourceIds}]`, one row per target, including an empty source-ID array for an uninspected target. |
| `aggregateEffects` | An Effects object for `main`, or the union of all selected tests' effects, only when the whole report is complete; otherwise `null`. |
| `diagnostics` | An array of the diagnostic objects described in [Diagnostics](#18-diagnostics). |
| `diagnosticTargets` | One `{diagnosticIndex, targetId}` per diagnostic. Discovery-wide and usage errors have `targetId: null`. |
| `intervalAnalysis` | Additional local interval analysis information, described under [Interval analysis coverage](#interval-analysis-coverage). It does not change report acceptance. |

Every target has `targetId`, `requestIndex`, `entry`, `root`, `sourceId`, `kind`, `status`, and `complete`, plus the additional `intervalAnalysis` field. `entry` and `root` are display paths; `sourceId` is `null` if the entry's bytes were not retained. Main targets have `kind: "main"` and a `main` field. Test targets have `kind: "tests"` and a `tests` field, without `main`.

A successful `main` is `{symbol: "main", location, effects, processShellReference, shellReferenceScope}`. Each item in `tests` is `{function, description, location, effects}` in declaration order. An omitted test description is `null`; an explicitly empty description is `""`. `location` identifies the function name, using `{file, start, end, label: ""}`; start and end contain one-based `line` and `column` and a zero-based byte `offset` in the original source.

An Effects object has `basis: "declaredUpperBound"`, `expanded: [...]`, and an optional `bounds` array described under [Declared target bounds](#declared-target-bounds). `expanded` contains unique atomic built-in names in lexical order, without scope arguments. It reports the declared upper bound, including effects that the body does not use. `IO.All` expands to `Clock.Time`, `Console.Read`, `Console.Write`, `File.Read`, `File.Write`, `Process.Environment`, `Process.Exit`, `Process.Run`, `Random.Generate`, and `State`; it includes neither HTTP effect nor `Assert.Check` nor Log. Tests retain `Assert.Check` in each contract, the aggregate, and later effect-limit comparisons. Declaring `Assert.Check` on `main` is a check error (`E0415`). An unhandled `or die` needs `Process.Exit`; fully handling it and removing it from the declared bound removes it from the report. A bare `try` or `or return` adds no exit effect.

An unhandled `Failure.Fail[E]` on `main` or a test is a check error (`E0506`), including during `test --check`. Handle it inside the entry, or convert it with `Failure.toResult`. Fail is excluded from `IO.All`, `expanded`, and the names accepted by `--allow-effects`; the report and effect-limit schema versions stay unchanged.

Pure success has `expanded: []`. Unknown effects are represented by a `null` Effects value, never an empty array. If a target's check fails, its `main` or `tests` is `null`. A checked file with no tests has `tests: []`. An empty directory is a complete success with `targets: []` and an empty aggregate effect set. A failure in one file leaves successful targets' contracts available, but makes the overall `complete` false and `aggregateEffects` null. Discovery failure stops before checking any entries; previously discovered targets remain incomplete reference information with `status: "checkError"` and `tests: null`. Internal errors and observed interruptions can leave later entries uninspected.

`processShellReference` is `"present"` or `"absent"` for a successful check, and `"unknown"` for an unconfirmed test target. It is inside `main` for a main target and directly on a test target, alongside `shellReferenceScope: "checkedProgram"`. A `null` main also leaves shell references unconfirmed. The check covers expression references to the standard `IO.Process.shell` throughout the checked program, including dependencies, standard sources, function values, and functions that are never called. It does not analyze reachability from `main` or a test. An import alone, a handler operation name alone, comments, strings, and user functions of the same name do not count. `"present"` does not mean a shell will run; `"absent"` does not mean arbitrary commands cannot start one.

`contentHash` is `{algorithm: "sha256", value: "<64 lowercase hexadecimal digits>"}` over the same complete source bytes used by the check, with no normalization of BOM, line endings, or invalid UTF-8. It covers sources read into the source table, including settings, dependencies, and prelude sources. It excludes WASM binaries, files read only to verify dependency hashes, missing settings files, and directory observations. Sources whose complete bytes were not retained have no `sources` item. Display paths are neither reversible OS-path encodings nor instructions to open files.

IDs such as `t0` and `t0:s0` are local to a report. Repeated explicit paths create separate targets and source sets; equal display names or hashes are not merged. A report does not fix the source bytes for a later run, and its hashes are not an attestation of executable trust.

Usage errors have `complete: false`, `targetsComplete: false`, empty `targets`, `sources`, and `sourceSets`, and `aggregateEffects: null`. Their diagnostic uses `kind: "check"`, `severity: "error"`, `code: null`, `primary: null`, and empty `secondary`, `notes`, and `helps`. This combination of `kind: "check"` and `code: null` exists only inside a report with `status: "usageError"`; it is not added to ordinary diagnostic JSON Lines. For example, `benitoite check --report=json` returns status 2 with `requestedTargets: []` and the message `"missing script path"`.

| Report status | Exit status |
|---|---:|
| `ok` | 0 |
| `checkError` or `usageError` | 2 |
| `internalError` | 3 |
| `interrupted` (test inspection only) | 130 |

Check for a complete single JSON object, an understood `schemaVersion` and `kind`, `status: "ok"`, `complete: true`, and exit status 0 before using the aggregate as a confirmed set. A warning promoted by `--deny-warnings` makes the report a `checkError`. For multiple test-inspection failures, precedence is interrupted, internal error, usage error, then check error.

Report assembly and serialization finish before output starts. A write or flush failure takes precedence and exits with 1, without appending or resending another report. OS writes are not guaranteed to be indivisible. Initialization failures, failures outside the report boundary, a failure while building the failure report itself, aborts, forced termination, and broken output do not guarantee a complete report. Without `--doc`, test inspection checks several files at once on separate threads, which raises peak memory, and writes diagnostics and reports in entry order. It observes interruption before starting each file, not continuously during checking; a request that arrives after the last file has started may go unreported. Main inspection leaves signals to the OS default behavior.

### Declared target bounds

The harness reads `effects.bounds` alongside `expanded` on main, selected tests, executable documentation examples, and aggregates. Each item is `{name, scope}`. The basis is the declared upper bound, including unused declarations, rather than an inferred minimum or an observation of execution. This implementation emits `bounds` whenever it emits an Effects object. The field is optional for compatibility: when absent, read every name in `expanded` as covering all targets of that kind. Report versions and the acceptance rules under [Inspection reports](#inspection-reports) are unchanged.

For compatibility, `bounds` reports based paths and `{secrets}` as `{kind: "all"}`. For details, read version 1 of `contracts` alongside an individual entry's `effects`. Each atom's `scope` retains its path base kind and `observed` records check-time resolution. The bases at check time and at execution need not agree. There is no `contracts` field on `aggregateEffects`, and a reader that does not understand these fields still uses the same report acceptance rules.

| `scope.kind` | Additional fields and meaning |
|---|---|
| `all` | All targets, including a target whose narrower range is unknown; no additional fields. |
| `pathExact` | `path`: one absolute path spelling. |
| `pathTree` | `path`: a tree stem without `/**`, including that stem and its descendants. |
| `endpoint` | `host` and `ports: {minimum, maximum}`, with inclusive port bounds. |

An endpoint's `host` is `{kind: "exact"|"one"|"many", name}` for a named host, without wildcard prefixes in `name`. For an IP address it is `{kind: "exact"|"cidr", family: "v4"|"v6", address}`, with canonical `address` and an additional `prefixLength` for CIDR. Host and port bounds cover both HTTP and HTTPS; they do not select a scheme, URL path, message contents, or a fixed origin. See [Scoped effects](#scoped-effects) for the scope syntax and guarantee.

`expanded` removes repeated names. `bounds` removes only structurally identical atoms; it retains different scopes of one name, including a narrow scope alongside Top, even when one covers another. An unknown target is `{kind: "all"}`, never an empty array. An unfinished contract is a null Effects value. A known pure contract has empty `expanded` and `bounds` arrays.

Documentation `check` and `error` examples select no execution entry and return an empty Effects object and `tests: []`, even when their source declares effects on `main` or tests. This empty object does not assert purity. These examples do not contribute to execution's aggregate; ordinary tests and `test`/`run` examples do. Fully handled user effects do not reappear in `expanded`, `bounds`, or permissions. Diagnostic explanations of local check provenance are separate from declared bounds: a user effect named in an explanation adds no permission.

### Interval analysis coverage

The report and each target include an `intervalAnalysis` object with `basis: "localIntervals"`. It describes how much of the [local interval analysis](#local-interval-warnings) ran. The existing report acceptance rule still requires a complete single JSON object, an understood schema version and kind, `status: "ok"`, `complete: true`, and exit status 0. The harness must not add a required `coverage: "all"` check. `complete` concerns type and effect checking and contract extraction; `coverage` concerns this additional analysis. A successful report can have `coverage: "some"`. A report rejected by `--deny-warnings` can retain `coverage: "all"`.

| `intervalAnalysis` field | Meaning |
|---|---|
| `basis` | `"localIntervals"`. |
| `coverage` | `"all"`, `"some"`, or `"none"`, as defined below. |
| `inputDefinitions` | Original definitions that passed type checking and were supplied to the analysis; separately analyzed lambda and handler bodies do not add to this count. |
| `unsupportedBodies` | Body results containing unsupported syntax in the body or one of its independently analyzed inputs; counted once per body result, including stopped bodies. |
| `bodyBudgetExceeded` | Body results stopped by a body budget, excluding stops during expression identification. |
| `wholeBudgetSkipped` | Incomplete ranges caused by the whole-check budget: stopped body results, discovered bodies left unanalyzed, remaining valid original definitions, or original definitions whose body discovery or preparation is incomplete. Repeated phase stops in the same original definition do not multiply its incomplete range. |
| `unidentifiedBodies` | Body results stopped by a budget during expression identification, whether the body or whole-check budget caused the stop. |
| `phaseStops` | Separate stop counts for preparation, body discovery, queue construction, nested-body control, and whole-check control. `exceeded` and `unidentified` each contain `bodyOperations`, `bodyItems`, `wholeOperations`, and `wholeItems`; `depth` and `other` count the remaining stop kinds. |
| `usage` | `operations`, `savedItems`, `peakItems`, `maxBodyOperations`, and `maxBodyItems`: actual analysis work, retained items, peak simultaneously held items, and the two body maxima. Items are analysis budget units, not bytes. |

All counts and usage values are nonnegative JSON integers. `wholeBudgetSkipped` does not count bodies that have not yet been discovered or count the same body's whole-budget identification stop again. A stop before a body result exists contributes to `phaseStops`, rather than `bodyBudgetExceeded` or `unidentifiedBodies`. Phase stops count events; adding them does not give a count of unanalyzed bodies.

For one check, `"all"` means analysis started and left no unsupported or stopped range, invalid body, pending input, or incomplete preparation, discovery, or queue. `"some"` means analysis started but such a range remains, including a mix of valid and invalid bodies. `"none"` means analysis did not start, including failure before type checking or a check with one or more bodies all invalidated by type checking. A checked target with no bodies at all is a zero-count `"all"`. Zero counts alone do not establish `"all"`. Even `"all"` with no warnings is not proof of safety, successful outside operations, reachability, or termination.

For test inspection, the overall coverage is `"none"` when every target is `"none"`, `"all"` when every target is `"all"`, and `"some"` otherwise. Successful discovery of an empty directory is a zero-count `"all"`; usage and discovery failures are `"none"`. Counts, `usage.operations`, and `usage.savedItems` are summed across targets; `usage.peakItems`, `usage.maxBodyOperations`, and `usage.maxBodyItems` use the maximum. Repeated explicit entries remain separate checks. With `--doc`, the target includes analysis of ordinary code and all generated examples, including check/error examples. This does not add check/error examples to `aggregateEffects`.

Already collected analysis information remains available when `--deny-warnings` rejects a check. A whole-check budget can prevent warnings from later bodies, so adding an unrelated definition can change acceptance under `--deny-warnings`. Unknown or unanalyzed code is not reported as safe. These additional fields leave the main and ordinary test report versions at 1, the doc test report version at 2, and diagnostic JSON Lines at version 1. No analysis summary line is appended to diagnostic JSON Lines.

### Effect limits before execution

The comparison includes effects added by [file-level effect declarations](#file-level-effect-declarations).

After inspecting and reviewing a script, an agent or harness can pass the accepted atomic names to an executing command:

```sh
benitoite run --allow-effects=Console.Write,Process.Exit main.bnt
benitoite test --allow-effects=Assert.Check,File.Read tests/
benitoite --allow-effects= pure.bnt
```

The last command allows the empty set. The option accepts one comma-separated set in any order, using the 14 atomic names in [Effects](#10-effects), with `State` and `Assert.Check` included. It rejects duplicate names, empty elements, whitespace anywhere, unknown or user-defined names, import aliases, `IO.All`, `*`, and scope arguments such as `File.Read["/data/**"]`; it does not trim the value. Each accepted name covers all targets of that kind, including scoped atoms in the contract. The option may occur once. It is not accepted by `check`, `test --check`, or `fmt`. After a `run` script path it is a script argument.

The newly checked declared upper bound must be a subset of the supplied set; extra allowed names are accepted. A missing effect produces one `E0512` per offending function, with its location, the missing effects, and the allowed set, and exits with 2 before execution. With `--diagnostics=json`, these are ordinary diagnostic lines on standard error, without an approval object on standard output. Earlier type or effect errors take precedence over comparing an unknown contract.

`run` compiles the same checked program whose contract was compared. With an effect limit, `test` prepares every entry, compares every selected test's contract (including `Assert.Check`), and finishes compilation and execution preparation for all entries before any test starts. If any entry fails preparation, none run. See [Tests](#16-tests) for the resulting summary. Without the option, executing tests retain their usual per-file preparation and execution.

This is a static contract comparison. It neither fixes the source after inspection nor restricts operations at runtime. Changes that keep `File.Write` but alter its path or contents, or keep `Process.Run` but change the command, still fit the same set. Different test entries may also observe different dependency contents if files change between preparations; there is no single snapshot of all inputs. Use the harness or OS sandbox to restrict actual operations and resources.

### Exploring code with `ide`

`benitoite ide <operation>` answers questions about the code under a directory (the *workspace*, `--root=<dir>`, default: the working directory) without running it. It reads every `.bnt` file there as `test` collects them, checks module files (`Lib/Price.bnt`, named `Lib.Price`) together and every other file as its own entry, and does not require `main`. Only `rename --apply` writes files.

| Operation | Answer |
|---|---|
| `outline [<path>\|<module>\|<dir>]...` | Top-level declarations, one per line (`--references` adds reference counts) |
| `doc [<query>...]` | Signatures and doc comments of modules and declarations; `''` lists modules, `*` globs search names |
| `definition <target>` | The declaration with its doc comment |
| `references <target>` | Every use of a binding, with its role and enclosing declaration |
| `hover <target>` | Kind, type, effects, and doc comment at a position |
| `diagnostics [<path>...]` | Diagnostics of the whole workspace, including files without `main` |
| `effects [<target>]` | Where each effect of a function comes from, with the implementation or the constraint that a type-class method call uses (`--effect=<name>`, `--depth=<n>`) |
| `obligations <target>` | Refinement obligations with facts and verdicts (`--failed`) |
| `search-type '<query>'` | Functions, methods, effect operations, and constructors whose type matches a function type such as `function[T](List[T]) -> Option[T]`, in any argument order, with aliases expanded and `_` matching any type (`--scope=workspace\|all`, `--pure`) |
| `rename <target> <new-name>` | A checked diff that renames a binding; `--apply --expect=<previewId>` writes it |

A target is a position (`Lib/Price.bnt:9:17` or `Lib/Price.bnt:9`) or a name (`Lib.Price.total`, `Price.total`, `List.map`, `Shape.Circle`, `Describe[Integer].describe`, or a top-level name such as `total`). Local bindings are targeted by position. Every result carries a `path:line:column` position that can be passed as the next target. With `--format=json`, each operation writes one JSON object whose `kind` is the format name listed in `formats` (`ideOutline` and so on), with `status` (`ok`, `queryError`, `checkError`, `usageError`, or `internalError`), `complete`, `stage`, `results`, `diagnostics`, and `messages`. When a program stops at an error, the answer is partial and `complete` is `false`: an empty partial answer does not mean that a name is unused. Errors of `ide` itself, such as `notFound` or `unrenamable`, are not diagnostic codes; they are reported as `error(<kind>): ...` and in `messages`. The exit status is 0 for `ok`, 2 for query, check, and usage errors and for a write failure, 3 for an internal error, and 1 when writing standard output fails.

`rename` rewrites the declaration, every use, and the argument labels of calls, checks the rewritten workspace in memory, and compares what each name refers to before and after. It refuses bindings whose names are part of a contract, such as lambda parameters, parameters of type-class methods, and functions inside `implement`. Mentions in comments and strings are listed, not rewritten. Without `--apply` it writes nothing; `--apply` writes only when the workspace has no errors and both checks pass, and `--expect` refuses the rename when the edits differ from the preview:

The example uses a workspace with two files. `main.bnt`:

```text
import Benitoite.Unofficial.IO.Console
import Lib.Price

function main() -> Unit uses Console.Write
  bind total <- Price.total(prices: [120, 80], rate: 10)
  Console.writeLine("total: ${total}")
end function
```

`Lib/Price.bnt`:

```text
//! Price calculations.

/// Adds tax to a price. `rate` is a percentage.
public function withTax(price: refinement(v: Integer) where 0 <= v, rate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
  return price + price * rate div 100
end function

/// Sums prices after tax.
public function total(prices: List[refinement(v: Integer) where 0 <= v], rate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
  return List.fold(xs: prices, initial: 0, f: lambda(acc, value) return acc + withTax(price: value, rate: rate))
end function
```

```text
$ benitoite ide references Lib.Price.withTax
1 reference to function `Lib.Price.withTax` (declared at Lib/Price.bnt:4:17)

Lib/Price.bnt:10:79  in Lib.Price.total  (call)
  10 |   return List.fold(xs: prices, initial: 0, f: lambda(acc, value) return acc + withTax(price: value, rate: rate))
     |                                                                               ^^^^^^^
$ benitoite ide rename Lib/Price.bnt:9:74 taxRate
--- a/Lib/Price.bnt
+++ b/Lib/Price.bnt
@@ -6,6 +6,6 @@
 end function

 /// Sums prices after tax.
-public function total(prices: List[refinement(v: Integer) where 0 <= v], rate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
-  return List.fold(xs: prices, initial: 0, f: lambda(acc, value) return acc + withTax(price: value, rate: rate))
+public function total(prices: List[refinement(v: Integer) where 0 <= v], taxRate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
+  return List.fold(xs: prices, initial: 0, f: lambda(acc, value) return acc + withTax(price: value, rate: taxRate))
 end function
--- a/main.bnt
+++ b/main.bnt
@@ -2,6 +2,6 @@
 import Lib.Price

 function main() -> Unit uses Console.Write
-  bind total <- Price.total(prices: [120, 80], rate: 10)
+  bind total <- Price.total(prices: [120, 80], taxRate: 10)
   Console.writeLine("total: ${total}")
 end function
= 3 edits in 2 files; check after rename: ok; references preserved: ok
= 1 mention in comments and strings left unchanged: Lib/Price.bnt:3:27
= warning(publicRenamed): renamed a parameter of the `public` function `Lib.Price.total`; users outside the workspace are not checked
= not applied (run again with --apply --expect=sha256:7d14c6742c95f2c2a17112b2253797cd958551cc451c1d317efa8fa5997ce4c7)
```

The guarantee covers the workspace that `ide` read: after renaming a `public` name, update users in other workspaces. Before writing, `rename` reads every file again and stops if any file was added, removed, or changed; it writes through temporary files and restores replaced files if a later replacement fails.

## 3. Program structure

A program starts at the function `main` in the script file. `main` takes no parameters and returns `Unit` or `Result[Unit, String]`. When it returns `Result.Error(message)`, the message is written to standard error and the exit status is 1.

The top level of a file contains, in this order, `import` declarations, an optional single [file-level `uses` declaration](#file-level-effect-declarations), and then declarations: functions, constants, data types, type aliases, records, type classes, implementations, and effects. Code that runs is written only inside functions.

Except for a short lambda (see [Functions and lambdas](#6-functions-and-lambdas)), blocks are closed with `end` and the keyword that opened them: `end function`, `end if`, `end match`, `end lambda`, `end data`, `end record`, `end trait`, `end implement`, `end effect`, `end handle`, `end with`, `end lazy`, `end block`. There are no braces, and indentation has no meaning. Statements are separated by line breaks; there are no semicolons. A physical line break immediately after `return` always ends the statement, even inside parentheses or before a continuation operator on the next line. Comments and blank lines do not change this rule.

Inside a block:

- `bind name <- expression` gives a name to a value. Names cannot be reassigned.
- `shadow name <- expression` binds a name that hides a local name already visible. `bind` with a name that is already visible as a local name is an error, so hiding is always explicit. `shadow` is valid but discouraged; prefer a new name that describes the new value, even when hiding the old name is intentional. This is documentation advice and does not add a warning.
- `return expression` ends the function and returns the value. Start the value on the same physical line as `return`; a missing value is an error (E0201). Once the value has started, ordinary continuation rules allow multiple lines, such as after an operator in `return x +`, inside `return (` or the arguments of `return f(`, or after `then` in `return if condition then`. A short lambda must still fit entirely on one physical line.
- An expression on its own line is a statement. When it is not the last statement of its block, or when it is the last statement of a function or lambda body, its value must be `Unit`; write `bind _ <- expression` to discard any other value.

A function whose return type is not `Unit` must end with `return` (or with an `if` or `match` whose every branch returns). The value of an `if`, of a `match` branch, of a handler clause, and of the bodies of `with`, `handle`, and `lazy` is its last expression. A `return` inside an `if`, a `match` branch, a handler clause, or the body of `with` or `handle` returns from the function that contains it. A `lazy` body and a `match` guard cannot contain `return` or `try`, except inside a `lambda ... end lambda` written there; the arguments of a call with `_` placeholders are not such an exception.

`//` starts a comment that runs to the end of the line. `///` before a declaration documents it, and `//!` at the start of a file documents the module. Identifiers use ASCII letters, digits, and `_`. Names of functions, values, and parameters start with a lowercase letter; names of types, constructors, modules, and effects start with an uppercase letter.

`record` is accepted where a lowercase name is required, including parameters, argument labels, bindings, and value references; at declaration position it still starts a record declaration.

`die` is reserved and cannot be used as a name, including an argument label, field, import alias, or name after a dot; it is accepted only in `try e or die` and `try e or die(message)`, never as a standalone expression.

```benitoite
//! Prints a short report.

import Benitoite.Unofficial.IO.Console

/// Returns the larger of two integers.
function larger(a: Integer, b: Integer) -> Integer
  if a > b then
    return a
  end if
  return b
end function

function main() -> Unit uses Console.Write
  bind total <- 10
  bind increased <- total + larger(a: 3, b: 7)
  bind label <- match increased > 15 with
    case true -> "big"
    case false -> "small"
  end match
  Console.writeLine("${label}: ${increased}")
end function
```

```output
big: 17
```

There are no loop statements, no `null`, and no exceptions. Use recursion or list functions instead of loops, `Option` instead of `null`, and `Result` with `try` instead of exceptions.

Prefer `match` for selecting a value or action. Use `if` without `else` for a conditional action or an early return, as in `larger` above. `else` and `else if` are valid but discouraged; the checker adds no warning for them. When rewriting a selection, preserve the number and order of condition evaluations, evaluate only the selected branch, and keep `return` in the same function or lambda. Conditions with effects cannot be match guards; nest matches on their boolean results instead.

This example evaluates the second condition only when the first is false. Each `return` ends `choose`, and only the selected result is returned.

```benitoite
import Benitoite.Unofficial.IO.Console

function condition(label: String, value: Boolean) -> Boolean uses Console.Write
  Console.writeLine(label)
  return value
end function

function choose(first: Boolean, second: Boolean) -> String uses Console.Write
  match condition(label: "first", value: first) with
    case true -> return "first selected"
    case false ->
      match condition(label: "second", value: second) with
        case true -> return "second selected"
        case false -> return "neither selected"
      end match
  end match
end function

function main() -> Unit uses Console.Write
  Console.writeLine(choose(first: true, second: true))
  Console.writeLine(choose(first: false, second: true))
  Console.writeLine(choose(first: false, second: false))
end function
```

```output
first
first selected
first
second
second selected
first
second
neither selected
```

## 4. Basic types and literals

| Type | Values | Literals |
|---|---|---|
| `Integer` | Signed 64-bit integers | `42`, `-7`, `1_000_000`, `0xff`, `0o755`, `0b1010` |
| `Float` | IEEE 754 binary64 | `3.14`, `1e10`, `1.2e-3` |
| `Decimal` | 128-bit decimal fractions, for money and other exact decimal values | `12m`, `1.25m`, `1_000.50m` |
| `Byte` | Integers from 0 to 255; no arithmetic | `255u8`, or `Byte.fromInteger` |
| `Integer8`, `Integer16`, `Integer32` | Signed 8-, 16-, and 32-bit integers | `-128s8`, `42s16`, `0xffs32` |
| `UnsignedInteger16`, `UnsignedInteger32`, `UnsignedInteger64` | Unsigned 16-, 32-, and 64-bit integers | `42u16`, `0xffffu32`, `18446744073709551615u64` |
| `Float32` | IEEE 754 binary32 | `1.5f32`, `1e-3f32` |
| `Character` | One Unicode scalar value | `'a'`, `'あ'`, `'\n'` |
| `String` | Immutable sequences of Unicode scalar values | `"text"`, `"""…"""`, `r"…"` |
| `Boolean` | `true` and `false` | `true`, `false` |
| `Unit` | Only `()` | `()` |

There are no implicit conversions. Use conversion functions such as `Integer.toFloat`, `Integer.toString`, `Decimal.fromInteger`, and `Integer.parse` (which returns `Option[Integer]`).

Every integer type with arithmetic stops with a runtime error on overflow or `div`/`mod` by zero. Unsigned subtraction below zero also overflows. The signed minimum `div -1` overflows, while the signed minimum `mod -1` is zero. `Byte` has comparisons, bit operations, and conversions, but no arithmetic. `Float` and `Float32` division follow IEEE 754: dividing by zero gives an infinity or NaN. A floating-point literal needs digits on both sides of the point (`1.0`, not `1.` or `.5`).

### Numeric type names and suffixes

Width-qualified names are the canonical names. The aliases `Integer`, `Float`, and `Byte` are the main names in this reference, diagnostics, and displayed signatures. The names in each row below denote one type; switching between them requires no conversion. All these types and their standard modules are in the prelude.

| Canonical name | Alias | Default display | Integer range or floating-point format |
|---|---|---|---|
| `Integer8` | — | `Integer8` | −128 through 127 |
| `Integer16` | — | `Integer16` | −32768 through 32767 |
| `Integer32` | — | `Integer32` | −2^31 through 2^31−1 |
| `Integer64` | `Integer` | `Integer` | −2^63 through 2^63−1 |
| `UnsignedInteger8` | `Byte` | `Byte` | 0 through 255; no arithmetic |
| `UnsignedInteger16` | — | `UnsignedInteger16` | 0 through 65535 |
| `UnsignedInteger32` | — | `UnsignedInteger32` | 0 through 2^32−1 |
| `UnsignedInteger64` | `UnsignedInteger` | `UnsignedInteger64` | 0 through 2^64−1 |
| `Float32` | — | `Float32` | binary32 |
| `Float64` | `Float` | `Float` | binary64 |

`Integer8`, `Integer16`, `Integer32`, `UnsignedInteger16`, `UnsignedInteger32`, `UnsignedInteger64`, and `Float32` are seven distinct types. A literal without a suffix has a fixed type: `1` is always `Integer`, and `1.0` is always `Float`, even when the surrounding code expects another width. Binary arithmetic, equality, and comparisons require the same type on both sides after expanding aliases. Use `1s32 + 2s32` for `Integer32` arithmetic, or an explicit conversion for a computed value.

The integer suffixes are lowercase `s8`, `s16`, `s32`, `s64`, `u8`, `u16`, `u32`, and `u64`; the floating-point suffixes are `f32` and `f64`. **This suffix syntax is provisional and may change when the language syntax is revised.** The ordinary compatibility policy still applies. `1s64` is an `Integer`, `1.0f64` is a `Float`, and `255u8` is a `Byte`. Integer suffixes retain hexadecimal, octal, binary, and underscores between digits: `0xffu8`, `0o177s8`, `0b1010u16`, `1_000s32`. A floating-point suffix needs a decimal point or exponent: use `1.0f32`, not `1f32`. In hexadecimal, `0xfff32` remains an unsuffixed integer because `f32` consists of hexadecimal digits. Decimal's `m` suffix cannot be combined with another suffix.

Out-of-range literals are static errors. A minus sign directly on a signed literal includes the sign in range checking, so `-128s8` is valid; `-(128s8)` contains an out-of-range positive literal. Unary minus is forbidden for unsigned types, including `-0u16` and `-1u8`. `Integer8`, `Integer16`, `Integer32`, the unsigned integer types, `Byte`, and `Float32` do not support constant or range patterns; bind the value and compare in a guard instead. Constant overflow and division by zero are errors in `const` expressions and warnings in ordinary expressions.

`Float32` rounds at value creation and after each arithmetic operation to binary32, using nearest rounding with ties to even. Operations are not combined into a fused multiply-add. Infinity, NaN, signed zero, and comparisons follow `Float`; NaN payload bits are not preserved as a contract. `toString`, interpolation, and `Trait.Show` use decimal integers and the shortest decimal representation that reads back to the same floating-point width, without a suffix. All integer types support equality, `ordered`, and map/set keys; `Float32` supports equality and `ordered`, but cannot be a key. `Trait.Show` and `Trait.Order` have standard implementations for all seven types; `Trait.Order` treats all NaNs as equal and greater than other values, and treats positive and negative zero as equal.

### Numeric conversions and standard functions

Conversion functions return `Option` when the value can be outside the destination's range. Arithmetic overflow stops execution; it does not return `Option.None`. There are no direct conversions between every pair of widths: use `Integer` as the intermediate type, and `Decimal` for the full unsigned 64-bit range.

| Module(s) | Functions | Contract |
|---|---|---|
| `Integer8`, `Integer16`, `Integer32`, `UnsignedInteger16`, `UnsignedInteger32` | `fromInteger`, `toInteger` | `fromInteger` returns `Option[T]`; `toInteger` is exact and returns `Integer` |
| `UnsignedInteger64` | `fromInteger`, `toInteger` | Both return `Option`; negative input or a result above `Integer`'s maximum gives `None` |
| `UnsignedInteger64` | `fromDecimal`, `toDecimal` | Exact over the full range; `fromDecimal` accepts only integral values in range (including `1.0m`) and returns `Option` |
| Signed 8/16/32-bit and unsigned 16/32/64-bit integer modules | `parse`, `toString`, `toFloat` | Decimal parsing returns `Option` and rejects whitespace, base prefixes, underscores, out-of-range values, and negative unsigned values; `toFloat` rounds to binary64 |
| Signed 8/16/32-bit and unsigned 16/32/64-bit integer modules | `absolute`, `minimum`, `maximum`, `floorDivide`, `floorModulo` | Same-width results; signed minimum `absolute` overflows; unsigned `absolute` is the identity |
| Signed 8/16/32-bit and unsigned 16/32/64-bit integer modules | `bitwiseAnd`, `bitwiseOr`, `bitwiseExclusiveOr`, `bitwiseNot`, `shiftLeft`, `shiftRight` | Shift counts are `Integer` in 0 through width−1; left shifts discard bits beyond the width; signed right shifts extend the sign, unsigned right shifts fill with zero |
| `Integer8`, `Integer16`, `Integer32` | `shiftRightUnsigned` | Right shift with zero fill |
| `Float32` | `fromFloat`, `toFloat` | `fromFloat` returns `Option`, rounds to binary32, and rejects finite values that become infinite; infinite and NaN inputs give `Some`; `toFloat` widens finite values exactly |
| `Float32` | `parse`, `toString`, `truncate` | Parse directly to binary32 using `Float`'s decimal spelling, returning `Some` only for finite values; `truncate` returns `Option[Integer]`, rounding toward zero and rejecting NaN, infinity, and out-of-range values |
| `Float32` | `absolute`, `floor`, `ceiling`, `round`, `squareRoot`, `isNaN`, `isInfinite` | Same behavior as `Float` at binary32 precision; `round` takes halfway values away from zero; negative square roots give NaN |

For `Float32` to a narrow integer, combine `truncate` and `fromInteger`. There is no direct `Float` conversion to the upper half of `UnsignedInteger64`; use a literal, `parse`, or an exact `Decimal`. `Decimal.fromFloat` uses decimal formatting and is not an exact binary-integer conversion.

```benitoite
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  bind small <- Option.unwrapOr(o: Integer8.fromInteger(42), fallback: 0s8)
  bind maximum <- 18446744073709551615u64
  bind narrowed <- Option.unwrapOr(o: Float32.fromFloat(0.1), fallback: 0.0f32)
  bind same: Integer64 <- Integer8.toInteger(small)
  Console.writeLine("${small + 1s8} ${same} ${Integer8.fromInteger(128) = Option.None}")
  Console.writeLine("${UnsignedInteger64.toInteger(maximum) = Option.None} ${UnsignedInteger64.toDecimal(maximum)}")
  Console.writeLine("${narrowed} ${Float32.toFloat(narrowed) = 0.1}")
end function
```

```output
43 42 true
true 18446744073709551615
0.1 false
```

### Strings

A string literal fits on one line. The escapes are `\n`, `\r`, `\t`, `\\`, `\"`, `\$`, and `\u{H}` (a Unicode scalar value in hexadecimal). `${expression}` inside a string inserts the value of the expression; write `\$` for a literal `$` followed by `{`. Values of the basic types except `Unit` can be inserted directly; for other types, convert them to `String` first.

A multi-line string starts with `"""` at the end of a line and ends with `"""` on a line of its own. The indentation before the closing `"""` is removed from every line. A raw string `r"…"` (or `r"""…"""`) processes neither escapes nor `${…}`, which is convenient for regular expressions.

Write a static format after a complete expression, such as `${amount:.2f}`, `${number:#08x}`, or `${label:>8s}`. A colon inside a named argument, record field, pattern, or block annotation remains part of the expression. A colon after a short lambda applies to the whole lambda. Format items appear in this order: optional alignment (`<`, `>`, `^`), sign (`+`), `#`, zero padding (`0`), width, precision, and kind (`d`, `b`, `o`, `x`, `X`, `f`, `s`, `c`). Width is 1–65535 and precision is 0–28, using ASCII digits. Precision requires `f`; alignment and zero padding require width; zero padding cannot have explicit alignment; `#` requires `b`, `o`, `x`, or `X`. Empty formats, whitespace inside the format, and `-` are rejected with `E0262`. `fmt` preserves valid formats and removes whitespace before their colon.

Integer formats accept the eight integer types, including Byte; `f` accepts Float, Float32, and Decimal; `s` requires String and `c` requires Character. Sign and zero padding require a numeric type. Width and alignment alone accept the same fourteen basic types as ordinary interpolation. Type incompatibility is reported as `E0468`, with the format and value locations. The harness can check and run scripts with formatted interpolation; constant expressions use the same formatting rules. All interpolation expressions are evaluated once, from left to right, before conversion and concatenation.

Numbers align right by default; other values align left. Center alignment puts an extra space on the right when needed. Width uses the default display-width rules below, for each formatted value separately; long content is preserved. Zero padding follows the sign and base prefix. Negative integers use a minus sign and the digits of the absolute value. Fixed-point formatting rounds to nearest, ties to even, directly from the value. Without precision, `f` uses six decimal places for Float and Float32 and preserves Decimal's scale: `${1.5:f}` is `1.500000`, while `${1.50m:f}` is `1.50`. Precision zero omits the decimal point. Float types preserve negative zero, Decimal drops its sign when rounded to zero, NaN has no sign, and nonfinite values use spaces instead of zero padding. Formatting uses ASCII digits, `.` as the decimal point, and fixed signs and prefixes. Ordinary interpolation and raw strings retain their behavior.

```benitoite
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  bind name <- "Ada"
  bind price <- 1.25m
  bind page <- """
    <p>Hello, ${name}</p>
    <p>Total: ${price * 3m}</p>
    """
  Console.write(page)
  Console.writeLine(r"\d+ and ${not interpolated}")
  Console.writeLine("${String.characterCount("héllo")} characters, ${String.byteLength("héllo")} bytes")
  Console.writeLine(Decimal.toString(Decimal.round(x: 2.675m, places: 2, mode: RoundingMode.HalfToEven)))
end function
```

```output
<p>Hello, Ada</p>
<p>Total: 3.75</p>
\d+ and ${not interpolated}
5 characters, 6 bytes
2.68
```

`String.length` does not exist: choose `String.characterCount` (Unicode scalar values) or `String.byteLength` (UTF-8 bytes). Comparison of strings is by Unicode scalar value and does not normalize text.

`String.displayWidth(s)` returns a display width using Unicode 17.0.0 and [unicode-width 0.2.2](https://docs.rs/unicode-width/0.2.2/unicode_width/). `String.displayWidthCJK(s)` selects its CJK rules, including string sequence exceptions. Neither function inspects the terminal or locale. The default mode generally counts ambiguous-width characters as 1. For example, `"猫"` has width 2, `"e\u{301}"` has width 1, and `"·"` has width 1 by default and 2 in CJK mode. Display width differs from scalar count and UTF-8 byte length.

U+0000–001F, U+007F–009F, U+2028 and U+2029 are zero-width boundaries. Each function adds the widths of the maximal parts between boundaries and returns an `Integer` for every string. Thus `"a\nb"` has width 2. ANSI sequences are not interpreted or removed: `"\u{1b}[31m"` has width 4. The result does not describe cursor movement or the maximum width of a line. Use a single line without control characters when aligning columns.

| Function | Pure signature | Behavior |
|---|---|---|
| `String.displayWidth` / `String.displayWidthCJK` | `function(s: String) -> Integer` | Default / CJK display width |
| `String.displayWidthPadStart` / `String.displayWidthPadEnd` | `function(s: String, width: Integer) -> String` | Add U+0020 spaces at the start / end to reach the default display width |
| `String.displayWidthPadStartCJK` / `String.displayWidthPadEndCJK` | `function(s: String, width: Integer) -> String` | Add spaces using the CJK display width |

The four padding functions preserve the content and return the original value if `width <= 0` or the string is already wide enough. When allocation succeeds, the result has width `max(original width, width)` in the corresponding mode. Large dynamic targets can exceed the string byte limit and stop with a resource report before allocation. Adding U+0020 spaces has this width contract; arbitrary concatenation need not have additive widths.

```benitoite
import Benitoite.Unofficial.IO.Console
function main() -> Unit uses Console.Write
  Console.writeLine("[" + String.displayWidthPadStart(s: "猫", width: 4) + "]")
  Console.writeLine("[" + String.displayWidthPadEndCJK(s: "·", width: 4) + "]")
end function
```

```output
[  猫]
[·  ]
```

## 5. Operators

From lowest to highest precedence:

| Operators | Meaning | Associativity |
|---|---|---|
| `|>` | Pipe: supply the first parameter, as in `xs |> List.map(f: action)` | Left |
| `or` | Logical or (short-circuit) | Left |
| `and` | Logical and (short-circuit) | Left |
| `=` `<>` `<` `<=` `>` `>=` | Comparison | None (`a < b < c` is an error) |
| `+` `-` | Addition, subtraction; `+` also joins strings | Left |
| `*` `/` `div` `mod` | Multiplication; `/` for `Float`, `Float32`, and `Decimal`; `div` and `mod` for integer types with arithmetic | Left |
| `-` `not` | Negation | Prefix |
| `f(...)` | Call | Postfix |

`==`, `!=`, `&&`, `||`, `!`, and `%` do not exist. `div` rounds toward zero and the sign of `mod` follows the dividend: `-7 div 2` is `-3` and `-7 mod 2` is `-1`. For rounding down, use `Integer.floorDivide` and `Integer.floorModulo`. Integer types have no `/`; use a floating-point or decimal conversion for a fractional result. Ordinary `div` and `mod` results carry the relations `result = intDiv(a, b)` and `result = intMod(a, b)` in the refinement layer; in a refinement predicate, `div` and `mod` are accepted only with a closed constant integer divisor that evaluates without overflow to a nonzero integer.

In an ordinary expression, the constant divisor of `div` or `mod` folds integer literals of any width, parentheses, unary `-`, `+`, `-`, and constant `div` or `mod` without overflow to a nonzero integer. It does not fold a product such as `2 * 3`. For example, `x mod (1 + 5)` is treated like `x mod 6`, so a refinement requiring `x mod 6` accepts it, while `x mod (2 * 3)` is not folded and is rejected with E0474 when that refinement is required.

`=` and `<>` compare values of *equality types*: types with no function types and no built-in opaque types without equality such as `IOError` (`NetworkError`, `Reference`, `Lazy`, `Task`, resources, `Regex.Pattern`, and others are also excluded), and no external types. Lists, maps, sets, options, results, records, and data types are compared by their contents. `<`, `<=`, `>`, and `>=` work only on all the numeric types, `Character`, and `String`. `Float` and `Float32` comparison follow IEEE 754: NaN is not equal to anything, even to itself, so use the corresponding `isNaN` function to detect it.

Operands are evaluated from left to right.

## 6. Functions and lambdas

A function declares the types of its parameters and its return type after `->`. It is pure when the union of its individual and applicable file-level `uses` declarations is empty.

```text
function name(a: Type, b: Type) -> ReturnType uses Effect1, Effect2
  ...
end function
```

Calls are not curried: give every argument. For an ordinary function with two or more parameters, write every argument with its parameter name: `between(low: 2, value: 3, high: 4)`. A one-parameter function can be called with or without its name, and a zero-parameter function uses `f()`. Do not mix named and positional arguments. Named arguments can be written in any order, but each parameter must be supplied exactly once. A label names a parameter, not a local variable: `value: input` passes the local value `input` to the parameter `value`. The callee is evaluated first, then the argument expressions once each in source order, even when labels are written in a different order from the declaration.

These calling rules apply to declared functions, built-ins, function values, lambdas, type-class methods, effect operations, and external functions. Direct data construction and data patterns use positional fields, such as `Pair(1, "one")`; records use named fields (see [Data types and records](#7-data-types-records-and-pattern-matching)). Attributes, handler-clause bindings, and `resume(value)` have their own syntax.

A *lambda* is a function value; its parameter and return types may be left out. Like a function, a lambda returns its value with `return`; a lambda that returns `Unit` can end with a statement instead.

Prefer a short lambda for a one-statement body. Explicit terminators are valid, and the formatter preserves the chosen form. A lambda containing one statement can omit `end lambda` when its entire header and body fit on one physical line, for example `lambda(x) return x + 1`. When the body starts on the last line of the header, only an `end lambda` on that same physical line closes it. An `end lambda` on a later line can close an outer lambda; blank lines do not change that correspondence. To write a multiline lambda, start its body on the line after the header and close it with `end lambda`.

A short lambda needs `return` to return a non-`Unit` value. The pipe in `lambda(x) return x + 1 |> increment` belongs to its body; write `(lambda(x) return x + 1)(3)` to call the lambda itself. If either lambda in a directly nested pair omits its terminator, put parentheses around the entire inner lambda: `lambda(x) return (lambda(y) return x + y)`. A call argument or a binding statement provides an independent boundary. Before adding a second statement to a short body, move the body to the line after the header and add `end lambda`.

### Function contracts and callbacks

Write a function type with a name for each parameter: `function(value: Integer) -> Integer`, or `function(acc: Integer, value: Integer) -> Integer`. Names in a type do not bind local values. Parameter names and their order are part of the contract, together with types and effects. They must match at every position, even for a one-parameter callback; the checker does not rename a lambda to fit an expected type. Calling a function with labels in a different order does not change its contract order.

`List.map` expects `function(value: T) -> U`, so write `List.map(xs: xs, f: lambda(value) return value * 2)`. See [The standard library](#19-the-standard-library) for common callback contracts and the complete declarations. Keep the expected name even when the parameter is unused; do not replace it with `_unused`. To use a descriptive local name, add a `bind` in a multiline body.

To pass a function with a different contract, wrap it in a lambda with the required names. For example, `Integer.toString` takes `n`, so pass `lambda(value) return Integer.toString(value)` to `List.map`. Constructor function values and record accessors also have named contracts, described in [Data types and records](#7-data-types-records-and-pattern-matching).

A call through an unannotated function parameter does not determine contract order from its labels. If constraints in the same function body do not establish the contract, add a type annotation, for example `g: function(a: Integer, b: Integer) -> Integer`. Otherwise the checker reports `E0455`, also for an unused lambda or a call with one positional argument. A caller cannot later supply the missing contract of an already checked function.

### Block expressions

`block ... end block` groups statements into one expression. Its value is the last expression; an empty block or a final binding has type Unit. Local bindings stay inside it, and effects are the union of its statements. A block does not create a return boundary: `return` and `try ... or return` still target the enclosing function or lambda. The existing restrictions on `return` and `try` in a lazy body or guard also apply inside a block there. A builder may be declared and used inside the block, but its final value must be an ordinary value such as a copy.

```benitoite
import Benitoite.StringBuilder
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  bind text <- block
    bind builder: StringBuilder <- StringBuilder.new()
    StringBuilder.appendAll(builder: builder, texts: ["hello", " world"])
    StringBuilder.copy(builder)
  end block
  Console.writeLine(text)
end function
```
```output
hello world
```

`block` is reserved, including in names after a dot and argument labels. Rename existing identifiers with that spelling.

### Holes and pipes

`_` as a direct argument of a call makes a function of the missing argument: `Integer.maximum(a: _, b: 0)` has type `function(a: Integer) -> Integer`. Each hole inherits the name of its target parameter, and multiple holes are ordered as written: `between(high: _, value: 3, low: _)` takes `high, low`, not `low, high`. A direct positional constructor hole inherits its original position name: `Pair(_, "one")` takes `arg1`. The callee and fixed argument expressions are evaluated when the generated function is called, not when it is created. `return` and `try` inside those expressions target the generated function; `resume` cannot cross that boundary.

Without direct holes, a call on the right of a pipe receives the left value as its first declared parameter: `xs |> List.map(f: action)`. Label every remaining explicit argument when the function has two or more parameters. Explicitly supplying the first parameter again is a duplicate; the pipe does not search for some other free parameter. Evaluation is the left side once, then the right callee, then explicit arguments in source order.

With direct holes, as in `xs |> List.map(xs: _, f: action)`, the pipe instead calls the generated function with one argument. A parenthesized right side also receives a single argument as a function value. Two holes require two arguments; a pipe does not automatically partially apply that function again.

### Typed failures

Import `Benitoite.Unofficial.Failure` explicitly. `Failure.raise(error)` has type
`function(error: E) -> T uses Failure.Fail[E]`. The error can be any value type and
requires neither Show nor equality. Only the standard Fail takes a type argument;
other effects do not. Write qualified type-argument effects, such as `Failure.Fail[String]`,
after a comma in a uses list.

```benitoite
import Benitoite.Unofficial.Failure
import Benitoite.Unofficial.IO.Console

function recovered() -> Integer
  return handle Failure.raise(error: "bad") with
    case Failure.raise(error) -> String.characterCount(error)
  end handle
end function

function main() -> Unit uses Console.Write
  Console.writeLine(Integer.toString(recovered()))
end function
```

```output
3
```

A failure clause returns the result of the whole handle. It cannot use `resume`,
and one handle cannot mix failure and ordinary operation clauses. Nest two handles
when both are needed. The nearest failure clause catches the failure; runtime code
does not select handlers by the error's type. A clause may explicitly raise a new
failure with a different error type, which an outer handle can catch.

One source effect set has at most one invariant failure type. Incompatible joins
report E0514. In a declared signature, an effect row beside an explicit Fail excludes
failures, including inside callback and result function types. This internal condition
is described as `Rest excludes Failure.Fail`; it survives function values, higher-order
calls, and module boundaries. It is computed from the signature, never from the body.
A handle whose remaining row lacks that condition reports E0515. A plain effect row,
such as the row in List.map, can propagate failures. Capturing a failure does not
remove latent effects from a returned function. Handle failures before main or a test
returns.

`Failure.fromResult(result)` returns the value in Ok or raises the original E in
Error. `Failure.toResult(body)` calls body once inside a failure handler, wraps its
normal return value in Ok, and returns Error for a raised failure. Its callback has
type `function() -> T uses Failure.Fail[E], Rest`; its result is `Result[T, E]`
and its remaining effects are Rest, which excludes Fail. Neither conversion
requires Show or equality. Use a binding or callback type annotation when E cannot
be inferred; calls do not accept explicit type arguments.

```benitoite
import Benitoite.Unofficial.Failure
import Benitoite.Unofficial.IO.Console

record Invalid
  value: Integer
end record

function convert(value: Integer) -> Integer uses Failure.Fail[Invalid]
  return Failure.fromResult(if value = 2 then Result.Error(Invalid(value: value)) else Result.Ok(value) end if)
end function

function main() -> Unit uses Console.Write
  bind result: Result[List[Integer], Invalid] <- Failure.toResult(body: lambda()
    return List.map(xs: [1, 2, 3], f: convert)
  end lambda)
  match result with
    case Result.Ok(_) -> Console.writeLine("all succeeded")
    case Result.Error(error) -> Console.writeLine("failed at " + Integer.toString(Invalid.value(error)))
  end match
end function
```

```output
failed at 2
```

The first failure stops the map, including later elements. Other effects and
completed external work remain. Nested with scopes release resources once, from
inner to outer, before toResult returns. A release failure stops execution as a
runtime error; it is not converted to Error. A normal return from body is always
wrapped in Ok, even when body returns a Result using return or try.

Convert failures inside each child task and return its Result through the existing
Task APIs. A child that uses its parent's non-resumable failure handler still stops
with R0502. A lazy body must remain pure: handle its failure inside the body with
toResult to cache a Result, or use a lambda to defer an effectful computation.
The conversions do not catch die, Process.Exit, runtime errors, resource limits,
interruption, cancellation, or external traps.

### Type and effect parameters

Type parameters are written in brackets after the name: `function first[T](xs: List[T]) -> Option[T]`. Type arguments also use brackets: `List[Integer]`, `Map[String, Integer]`. An *effect variable* is a type parameter that stands for a set of effects; it lets a function take a function argument with any effects and pass them on.

```benitoite
import Benitoite.Unofficial.IO.Console

function between(low: Integer, value: Integer, high: Integer) -> Boolean
  return low <= value and value <= high
end function

function twice[T, effect E](x: T, f: function(value: T) -> T uses E) -> T uses E
  return f(f(x))
end function

function main() -> Unit uses Console.Write
  bind text <- [1, 2, 3, 4, 5]
    |> List.filter(p: between(low: 2, value: _, high: 4))
    |> List.map(f: lambda(value) return Integer.toString(value))
    |> String.join(separator: ",")
  Console.writeLine(text)
  Console.writeLine(Integer.toString(twice(x: 5, f: lambda(value) return value * 3)))
  bind shout <- lambda(value: String) -> String
    Console.writeLine("shouting ${value}")
    return String.toUppercase(value)
  end lambda
  Console.writeLine(twice(x: "hi", f: shout))
end function
```

```output
2,3,4
45
shouting hi
shouting HI
HI
```

`twice` has the effect variable `E`. Called with the pure lambda, it is pure; called with `shout`, which writes to the console, it uses `Console.Write`, which `main` declares.

A call in tail position (`return f(...)`) does not grow the call stack, also between different functions. Write loops as recursive functions in this form, or use `List.map`, `List.fold`, and `List.forEach`. Deep recursion that is not in tail position is limited by `--max-call-stack`.

## 7. Data types, records, and pattern matching

### Data types

A data type lists its constructors, one per line. Constructors are written with the type name, in expressions and in patterns: `Shape.Circle(1.0)`, `Option.Some(x)`, `Result.Error(e)`. A type whose only constructor has the same name as the type, such as `Pair` and `Triple`, is written without the type name: `Pair(1, "one")`.

A constructor with fields can also be used as a function value. Its parameters are `arg1`, `arg2`, and so on, in field order: after `bind make <- Pair`, call `make(arg1: 1, arg2: "one")`. A direct constructor call such as `Pair(1, "one")` uses positional fields; labels in that direct call report `E0456`.

### Records

A record has named fields. Build one with named arguments, read a field with `Type.field(value)`, and make a copy with some fields changed with `Type(..value, field: newValue)`. `value.field` is not valid.

A record accessor such as `Item.price` has the parameter name `value`. A record constructor used as a function value takes the field names in declaration order. These names must match any expected callback contract, as described in [Function contracts and callbacks](#function-contracts-and-callbacks).

### Pattern matching

`match value with` is followed by one `case pattern -> body` per branch and closed by `end match`. Branches are tried in order. The checker reports a `match` that does not cover every value, and a branch that can never be chosen.

Patterns can be:

- `_` (anything), a name (binds the value), and literals of `Integer`, `String`, `Character`, and `Boolean`;
- constructors, `Shape.Circle(r)`, and records, `Person(name: n, ..)`;
- ranges that include both ends, `0..9` and `'a'..'z'`;
- lists, `[]`, `[x]`, `[first, ..rest]`, `[.., last]`;
- several alternatives separated by commas, `case 1, 2 ->`;
- followed by a guard, `case n if n > 0 ->`.

Character ranges can cover the entire Unicode scalar domain. A single `case '\u{0}'..'\u{10ffff}' ->` or the two ranges `'\u{0}'..'\u{d7ff}'` and `'\u{e000}'..'\u{10ffff}'` are exhaustive without a catch-all. The same rule applies inside records, constructors and lists, and a full range can be used in a `bind` pattern. A later catch-all is rejected with `E0602`; a redundant comma alternative uses `E0608`. Guarded branches do not establish exhaustiveness. Integer ranges covering -9223372036854775808 through 9223372036854775807 are also exhaustive, whether written as one range or several adjacent ranges. A following catch-all is E0602. A gap, a guarded range, or missing correlation between fields still needs coverage; E0601 shows a concrete missing Integer. For a missing character, `E0601` shows a concrete uncovered scalar, such as `'\u{0}'` for a match containing only `'a'`.

```benitoite check
function scalarHalf(c: Character) -> Integer
  bind '\u{0}'..'\u{10ffff}' <- c
  return match c with
    case '\u{0}'..'\u{d7ff}' -> 0
    case '\u{e000}'..'\u{10ffff}' -> 1
  end match
end function

function main() -> Unit
  bind _ <- scalarHalf('\u{e000}')
end function
```

```benitoite check
function sign(n: Integer) -> Integer
  return match n with
    case -9223372036854775808..-1 -> -1
    case 0..9223372036854775807 -> 1
  end match
end function

function main() -> Unit
  bind _ <- sign(0)
end function
```

A list literal can contain one spread, `[first, ..rest]`, which inserts the elements of another list. `bind` and `shadow` accept a pattern that always matches, such as `bind Pair(a, b) <- pair`.

For a final catch-all branch, prefer an ordinary name such as `case other ->` or `case otherCode ->`. These names bind the matched value and are not keywords. Choose a name that does not collide with an outer local name or a visible constant; put no unreachable branch after an unguarded catch-all. `case _ ->` is valid and produces no warning. This recommendation does not apply to `_` inside a constructor pattern, in a discarded binding, or as a partial-application placeholder.

```benitoite
import Benitoite.Unofficial.IO.Console

data Shape
  Circle(Float)
  Rectangle(Float, Float)
end data

record Item
  name: String
  price: Integer
  quantity: Integer
end record

function area(shape: Shape) -> Float
  return match shape with
    case Shape.Circle(r) -> 3.0 * r * r
    case Shape.Rectangle(w, h) -> w * h
  end match
end function

function describe(xs: List[Integer]) -> String
  return match xs with
    case [] -> "empty"
    case [x] -> "one: ${x}"
    case [first, ..rest] if first < 0 -> "starts negative, ${List.length(rest)} more"
    case [first, ..] -> "starts with ${first}"
  end match
end function

function grade(score: Integer) -> String
  return match score with
    case 90..100 -> "A"
    case 70..89 -> "B"
    case 0, 1 -> "almost nothing"
    case otherScore -> "C"
  end match
end function

function main() -> Unit uses Console.Write
  List.forEach(xs: [Shape.Circle(1.0), Shape.Rectangle(2.0, 3.5)], f: lambda(value)
    Console.writeLine(Float.toString(area(value)))
  end lambda)
  bind item <- Item(name: "pen", price: 120, quantity: 3)
  bind more <- Item(..item, quantity: 10)
  Console.writeLine("${Item.name(more)}: ${Item.price(more) * Item.quantity(more)}")
  bind Pair(low, high) <- Pair(1, 9)
  Console.writeLine(describe([low, ..[high, 4]]))
  Console.writeLine(describe([-1, 2, 3]))
  Console.writeLine("${grade(95)} ${grade(75)} ${grade(1)} ${grade(50)}")
end function
```

```output
3.0
7.0
pen: 1200
starts with 1
starts negative, 2 more
A B almost nothing C
```

Data types and records can have type parameters: `data Tree[T]` with constructors `Leaf` and `Node(Tree[T], T, Tree[T])`.

### Opaque types

An *opaque type* keeps its constructors private to its declaring module. This includes `@opaque` data types and records, built-in types such as `IOError`, `NetworkError`, `Reference`, `Lazy`, `Task`, resources, `Regex.Pattern`, and external types. Opacity alone does not prohibit equality: `@opaque` data types and records follow the equality rules for their contents.

Put `@opaque` before a `public data`, `public record`, or package-public declaration to expose the type while keeping its representation inside the declaring module. `@opaque()` is also accepted. Type parameters and `@deprecated` are supported. Arguments report `E0818` (`E0220` for non-string arguments), duplicates report `E0803`, other declaration kinds report `E0802`, and private declarations report `E0820`. Combining it with `@extensible` or `@external` reports `E0819` at the later attribute.

Outside the declaring module, including another module of the same package, constructor references, calls, values, partial applications and patterns, record construction, updates and patterns, and generated field accessors report `E0340`. Use the module's public construction and inspection functions. Import aliases and type aliases preserve the original owner. Type annotations, type arguments, passing values, variable bindings, and wildcard matches remain available.

The representation can use private helper types, but public functions and methods must still satisfy the usual visibility checks on their signatures (`E0329`). The attribute does not validate a public factory or prevent public functions from returning representation details. Equality and key constraints follow the ordinary internal structure of the type, and exhaustiveness still uses its complete constructor set. Adding the attribute to an existing public type can break callers that construct, update, inspect, or match its representation.

### Extensible types

Put the argument-free attribute `@extensible` before a `data` or `record` declaration, before `public` or `public(package)` if present. It can also be used on private declarations and alongside `@deprecated`. `@extensible()` is accepted as the same attribute; the formatter keeps the parentheses. Arguments report `E0817` (or `E0220` for non-string arguments), duplicates report `E0803`, and use on another kind of declaration reports `E0802`. Attributes before individual constructors are not allowed (`E0201`).

Inside the defining package, patterns covering every declared constructor can be exhaustive. Outside it, a source `match` must also cover future shapes with an unguarded variable or `_` pattern. A constructor named `Other` is a known constructor and does not cover future shapes. Guards do not count toward exhaustiveness. This rule also applies inside `Result`, `Option`, lists, and record fields, and through type aliases. After all known constructors, a branch for future shapes remains valid; a branch after an unguarded `_` is still unreachable.

The package boundary is the same as for `public(package)`: the starting script and its root modules form one package, the standard library and prelude form another, and each dependency's internal modules belong to that dependency. Importing a type into another module of the same package does not make the use external.

The standard library marks `IOErrorKind`, `NetworkErrorKind`, `Json.ParseError`, `Json.Codec.ConversionError`, `Csv.ParseError`, `String.PatternError`, and `String.PatternErrorReason` as extensible. `Result` and `Option` themselves remain closed: `Result.Ok(value)` and `Result.Error(error)` cover both cases when their contents are bound as variables. `String` error values keep the ordinary string-pattern rules; the opaque `IOError` and `NetworkError` have no constructors to match.

For an extensible record, `ParseError(message: text, ..)` covers only the known record shape; `..` omits current fields. Outside its package, add a variable or `_` branch to `match`. A destructuring `bind` or `shadow` must always match, so using just that record pattern reports `E0607`; use a getter or a `match` with a branch for future shapes. Construction, updates, and getters keep their declared field contracts. The attribute does not guarantee compatibility when record fields are added or changed.

This example handles a known JSON error shape and keeps a branch for future shapes. It also constructs and updates the record using its existing API:

```benitoite
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.Json

function describe(result: Result[Json.Value, Json.ParseError]) -> String
  return match result with
    case Result.Ok(_) -> "parsed"
    case Result.Error(Json.ParseError(message: text, ..)) -> text
    case Result.Error(otherError) -> "another JSON error"
  end match
end function

function main() -> Unit uses Console.Write
  bind original <- Json.ParseError(line: 1, column: 2, message: "expected a value")
  bind revised <- Json.ParseError(..original, message: "invalid input")
  Console.writeLine(describe(Result.Error(original)))
  Console.writeLine(Json.ParseError.message(revised))
end function
```

```output
expected a value
invalid input
```

Missing future shapes report `E0601` for `match`, or `E0607` for a binding pattern, with the type declaration as a secondary location. The counterexample is shown as `<future constructor of TypeName>` or `<future shape of TypeName>` for a record. These are diagnostic descriptions, not constructor names you can write in source. `E0601` suggests an unguarded variable or `_`; `E0607` suggests rewriting the binding as a `match` with an unguarded `case _ ->` branch.

Adding `@extensible` to a closed type can reject external matches and destructuring bindings that were previously accepted. Adding constructors to an extensible data type preserves the exhaustiveness of external source patterns; it does not guarantee the same results, including when values formerly classified as `Other` receive a new constructor. Removing or renaming constructors, or changing their fields, is outside that guarantee. Removing the attribute commits to a closed constructor set and can make a branch for future shapes unreachable. The attribute does not let callers add constructors. Runtime constructor tags, ABI, equality, and key constraints keep their existing rules. [WIT structural matching](#external-functions-and-types-through-wasm) is a separate contract and still requires an exact match.

To attach a predicate to a type, see [Refinement types](#refinement-types) in the next section.

## 8. Constants and type aliases

`const` declares a constant at the top level. The type is required, and the value must be computable before the program runs: literals, other constants, constructors, records, lists, operators, interpolation of constants, and `Map.fromList`, `Set.fromList`, `Map.empty()`, `Set.empty()`. Refer to a constant by its name, without parentheses.

Top-level constant evaluation accounts for storage of direct constant references as well as evaluated values. Programs with many constant dependencies may therefore reach the evaluation limit (E0435) earlier than in 0.0.8.

A direct call to the standard `Regex.compile` also checks a known constant `source`. A syntax error is E0457; the same compilation limit used at runtime is E0458. An import alias still refers to the standard binding. This does not permit `Regex.compile` in a top-level `const` (E0433), and it does not propagate local `bind` values or evaluate arbitrary pure functions. To check a regular expression statically, use `String.matches` ([String patterns](#string-patterns)).

Direct calls to `Scope.checkHost`, `Scope.checkPath`, `Scope.checkEndpoint`, `Scope.checkPathIn`, and `Http.checkRequestIn` also reject known invalid arguments. E0459 identifies a malformed pattern, E0460 a malformed target, E0461 invalid port bounds or a port outside 0..65535, and E0462 a target outside its supplied condition. Known parts are checked even when other arguments are dynamic: Endpoint checks host membership when its two strings are known and port membership when its three integers are known. `Http.checkRequestIn` checks its known host pattern and port bounds here; URL parsing remains a runtime check. The projections `Scope.pathInValue` and `Http.requestInValue` have no condition arguments for this additional check. A rejected call would return `Result.Error` for every possible value of the unknown arguments. See [Scope](#scope) for its spelling rules and guarantees. These extra constant diagnostics are separate from the required scope admission checks described under [Scoped values and IO](#scoped-values-and-io); runtime checking of dynamic inputs does not bypass those required checks.

Dynamic arguments, local function values, partial application, placeholders, higher-order calls, and pipes keep runtime checking. The additional check has its own 64 MiB evaluation budget shared across the program; regex compilation provisionally allows 1 MiB of source per pattern and 8 MiB in total, reusing identical inputs. Exceeding these check budgets leaves the call for runtime; it is not E0458. An accepted call still returns `Result[Regex.Pattern, String]` and still compiles at runtime. To observe an invalid pattern's `Result.Error`, including in tests, pass it through a normal function parameter:

```benitoite
import Benitoite.Trait
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.Regex
function parse(source: String) -> Result[Regex.Pattern, String]
  return Regex.compile(source)
end function
function main() -> Unit uses Console.Write
  Console.writeLine(Trait.Show.show(Result.isError(parse("["))))
end function
```
```output
true
```

`type Name = Type` declares another name for a type. It does not create a new type.

```benitoite
import Benitoite.Unofficial.IO.Console

type UserId = Integer

const defaultPort: Integer = 8000 + 80
const banner: String = "listening on ${defaultPort}"
const statusNames: Map[Integer, String] = Map.fromList([Pair(200, "OK"), Pair(404, "Not Found")])

function lookup(id: UserId) -> String
  return Option.unwrapOr(o: Map.get(m: statusNames, k: id), fallback: "unknown")
end function

function main() -> Unit uses Console.Write
  Console.writeLine(banner)
  Console.writeLine(lookup(404))
end function
```

```output
listening on 8080
Not Found
```

### Refinement types

A *refinement type* attaches a predicate to any type: `refinement(v: Integer) where 0 <= v` is the type of integers satisfying `0 <= v`. Inside the parentheses after `refinement`, the name before `:` is the *binder*, a lowercase name for the value being described, and the type after `:` is the base type. The predicate follows `where`. A refinement type can appear wherever a type can appear: in a parameter or return type, inside a type argument such as `List[refinement(v: Integer) where 0 < v]`, in a field type, and in a binding annotation. The predicate may refer to the binder, to earlier parameters of the enclosing function type, and to value arguments of an enclosing type alias. The binder must not have the same name as a parameter it would shadow; choose a different binder name in that case. A refinement type cannot, however, be written as the target type of an `implement` declaration (E0479).

A refinement type has two forms. In the short form, the predicate starts on the line of `where` and ends at the end of that line; it also ends before `,`, `)`, `]`, `<-`, `uses`, or `return`, so it can be written inside a parameter list or before the arrow of a binding. In the long form, `where` ends its line, the predicate follows on the next lines, and `end refinement` closes the type. A short-form predicate cannot continue on the next line (E0264); use the long form instead:

```benitoite check
type Window = refinement(xs: List[Integer]) where
  0 < List.length(xs)
    and List.length(xs) <= 10
end refinement

function size(xs: Window) -> refinement(n: Integer) where 0 < n and n <= 10
  return List.length(xs)
end function

function main() -> Unit
  bind _ <- size([1, 2, 3])
end function
```

A refinement type can also be written in parentheses, as in `(refinement(v: Integer) where 0 < v)`, and its base can be another refinement type or a function type. When a constant's type ends with a short-form refinement type, enclose the type in parentheses or close it with `end refinement` before `=`: `const limit: (refinement(v: Integer) where 0 < v) = 10`. Without them the predicate would also read `=` and the value (E0265). In the result type of a lambda, a short-form predicate ends at `uses`, `return`, or the end of the line, so start a short body after it with `return`, as in `lambda(x: refinement(v: Integer) where 0 < v) -> refinement(r: Integer) where 0 < r return x`.

`where` is not a keyword and can be used as a name elsewhere. Braces do not write refinement types: `Integer{v | 0 <= v}` is E0263, and `Integer where 0 <= v` without `refinement` is E0266.

A type alias can take value arguments, and its predicate can use them:

```benitoite check
type Bounded(n: Integer) = refinement(i: Integer) where 0 <= i and i < n

function next(i: Bounded(10)) -> refinement(v: Integer) where 1 <= v and v <= 10
  return i + 1
end function

function main() -> Unit
  bind _ <- next(3)
end function
```

Later parameter types may refer to earlier parameters, and a result type may refer to all parameters:

```benitoite check
function pick(xs: List[Integer], i: refinement(k: Integer) where 0 <= k and k < List.length(xs)) -> Integer
  return List.at(xs: xs, i: i)
end function

function max(a: Integer, b: Integer) -> refinement(r: Integer) where a <= r and b <= r and (r = a or r = b)
  return if a >= b then a else b end if
end function

function main() -> Unit
  bind _ <- pick(xs: [10, 20], i: 1)
  bind _ <- max(a: 1, b: 2)
end function
```

A refined value can be used wherever its base type is expected, and wherever a weaker refinement is expected when the checker can prove the implication: a value of type `refinement(v: Integer) where v < 10` can be passed to a `refinement(w: Integer) where w <= 10` position, and a `List[refinement(v: Integer) where 0 < v]` can be passed to a `List[Integer]` position. The reverse direction is not automatic: a plain `Integer` does not become `refinement(v: Integer) where 0 < v` without a proof or a runtime check (see [Fixing E0474 and E0475](#fixing-e0474-and-e0475) below). In invariant type-argument positions such as `Set` elements, `Map` keys, and `Reference` contents, the two types must instead be the same including the refinement; forgetting is not accepted there in either direction.

#### Predicates you can write

A predicate is built from comparisons and logic over *terms*. A term can be:

- the binder or another visible value variable (an earlier parameter, an alias value argument, or an earlier record field; see below);
- a literal: an integer of any width, a floating-point or decimal literal, a character, a string, `true` or `false`, or `()`;
- a field projection: a record accessor such as `Span.low(s)`, possibly chained, and the nine `Range` projections (`minimum`, `maximum`, `value`, `lengthMinimum`, `lengthMaximum`, `checkedLength`, `lengthValues`, `indexValue`, `indexValues`) read as observations of the corresponding fields, and the tuple projections `Pair.first`, `Pair.second`, `Triple.first`, `Triple.second`, and `Triple.third`, as in `refinement(p: Pair[Integer, Integer]) where Pair.first(p) <= Pair.second(p)`. The tuple projections are terms only inside predicates: in a function body, `Pair.first(p)` is an ordinary call whose result does not know the refinement of `p`, so use a `match` arm such as `case Pair(a, b) -> ...` to work with the related elements;
- a *measure* applied to a variable or a chain of field projections (see the table below);
- integer arithmetic over terms: `+`, `-` (binary and unary), `*` only when one side is an integer literal, as in `2 * v` or `v * 2`, and `div`/`mod` only when the divisor is a closed constant integer expression (integer literals of any width, unary minus, `+`, `-`, `*`, and constant `div`/`mod`, evaluated without overflow to a nonzero integer). A zero, overflowing, or non-constant divisor is rejected with E0469. For example `refinement(v: Integer) where v mod 2 = 0` is accepted.

Comparisons (`=`, `<>`, `<`, `<=`, `>`, `>=`) combine terms, subject to the type of the operands:

| Operand types | Comparisons |
|---|---|
| any integer type (including `Byte`) | all six |
| `Character`, `Decimal`, `Float`, `Float32` | all six |
| `Boolean`, `String`, `Unit` | `=` and `<>` only |
| lists, maps, sets, bytes, records and data types, scoped target values, type parameters, function types | none |

A bare Boolean variable is not a predicate; write `b = true`. Predicates combine with `and`, `or`, and `not`, and with parentheses. Comparison chains such as `0 <= v < 10` are not valid; write `0 <= v and v < 10`.

Seven standard functions can be used as terms. They are called *measures*; each takes exactly one argument, and the argument must be a variable or a chain of field projections. A computed argument, such as a list literal or another measure call, is rejected with E0470.

| Measure | Argument | Result |
|---|---|---|
| `List.length(xs)` | `List[T]` | number of elements |
| `Bytes.length(b)` | `Bytes` | number of bytes |
| `String.characterCount(s)` | `String` | number of Unicode scalar values |
| `String.byteLength(s)` | `String` | number of UTF-8 bytes |
| `Map.size(m)` | `Map[K, V]` | number of entries |
| `Set.size(s)` | `Set[T]` | number of elements |
| `Character.toInteger(c)` | `Character` | Unicode scalar value |

Six kinds of calls can be used directly as predicates:

- a *constructor test* generated for a data type, such as `Shape.isCircle(s)`: the argument must be a value of that data type. Generated constructor tests are produced only for data types declared in user programs; standard-library data types such as `Option` and `Result` have none. Ordinary functions are not predicate calls, even when their names look like tests; for example, `Option.isSome` and `Option.isNone` cannot be written inside a predicate.
- the `Float` and `Float32` classification tests `isNaN`, `isFinite`, `isInfinite`, `isPositiveInfinity`, `isNegativeInfinity`, `isPositiveZero`, and `isNegativeZero`, applied to a value of the matching width, such as `Float.isFinite(y)`;
- `String.charactersIn(text: t, minimum: 'a', maximum: 'z')`, where both bounds must be character literals;
- `String.matches(text: t, pattern: P)`, which holds when the whole of the `String` term `t` matches the pattern `P`, and `String.isPattern(t)`, which holds when the `String` term `t` is a valid pattern; see [String patterns](#string-patterns) for the supported dialect and for the forms allowed as `P`;
- `Scope.pathMatches(pattern: "/data/**", path: p)` and `Scope.hostMatches(pattern: "192.168.1.0/24", host: h)`, where the pattern must be a string literal and, for paths, an absolute pattern.

```benitoite check
import Benitoite.Unofficial.Scope

data Shape
  Circle(Float)
  Square(Float)
end data

type CircleOnly = refinement(s: Shape) where Shape.isCircle(s)
type Lowercase = refinement(t: String) where String.charactersIn(text: t, minimum: 'a', maximum: 'z')
type DataPath = refinement(p: String) where Scope.pathMatches(pattern: "/data/**", path: p)
type ShortText = refinement(t: String) where 1 <= String.characterCount(t) and String.byteLength(t) <= 64
type Finite = refinement(y: Float) where Float.isFinite(y)
type Digits = refinement(t: String) where String.matches(text: t, pattern: "[0-9]+")

function main() -> Unit
  bind c: CircleOnly <- Shape.Circle(1.0)
  bind t: Lowercase <- "abc"
  bind p: DataPath <- "/data/x.txt"
  bind s: ShortText <- "hi"
  bind f: Finite <- 1.5
  bind digits: Digits <- "123"
end function
```

Anything else inside a predicate is rejected with E0469: `/`; `div` or `mod` with a non-constant divisor; a product of two non-literals such as `a * b`; a call to an ordinary function, including a user-defined predicate function; a constant name used as a term (write the literal instead); an `if`, a `match`, a lambda, or a list or record literal; and a measure applied to a computed value (E0470). A value of a type parameter type has no comparable sort, so it cannot appear in a comparison inside a predicate.

List patterns use the internal logical functions `listAt` and `listSlice` together with list observation equality: only the elements of a list pattern are related to `listAt` of the scrutinee and its rest part to `listSlice` of the scrutinee, and list bindings and record list accessors preserve both the length and the observable equality of lists. An ordinary `List.at` call is not related to `listAt` in refinements. These internal names are not written in predicates; write `List.at` in an ordinary expression or match the list with a pattern when the refinement needs element facts. Ordinary integer `div` and `mod` expressions carry the result relations `result = intDiv(a, b)` and `result = intMod(a, b)` in the refinement layer, including for non-constant divisors, so their results can satisfy predicates about the same quotient or remainder.

#### String patterns

`String.matches(text: t, pattern: P)` returns whether the whole of `t` matches the regular expression `P`; it does not search for a substring. It is distinct from `Regex.isMatch` in `Benitoite.Unofficial.Regex`, which takes a `Regex.Pattern` compiled at runtime by `Regex.compile` (returning a `Result`) and tests whether some part of the text matches. Use `String.matches` when the pattern is known and you want static checking and whole-text matching, and use the `Regex` module when you need runtime compilation, partial matches, captures, or the wider `regex` dialect.

```benitoite check
import Benitoite.Unofficial.Regex

function digitsOnly(text: String) -> Boolean
  return String.matches(text: text, pattern: "[0-9]+")
end function

function anyDigits(text: String) -> Boolean
  return match Regex.compile("[0-9]+") with
    case Result.Ok(pattern) -> Regex.isMatch(pattern: pattern, text: text)
    case Result.Error(_) -> false
  end match
end function

function main() -> Unit
  bind _ <- digitsOnly("123")
  bind _ <- anyDigits("abc123")
end function
```

The pattern dialect is smaller than the `regex` dialect of the `Regex` module. A pattern is matched against the whole text, so write neither `^` nor `$`. Concatenation, alternation `|`, grouping `(...)`, empty alternatives, repetition `*`, `+`, `?`, `{m}`, `{m,n}`, and `{m,}` with `0 <= m <= n <= 1000`, `.` for any scalar value except newline, character classes `[...]` and `[^...]` with ranges and escaped metacharacters, and the escapes `\n`, `\t`, `\r`, `\u{...}` (one to six hexadecimal digits naming a Unicode scalar value), and `\` before a metacharacter (`. * + ? ( ) [ ] { } | \ ^ $ -`) are supported. Raw strings such as `r"[0-9]+"` avoid doubling backslashes in source. The following table lists boundary cases and common dialect changes.

| Form | Result | Note or write instead |
|---|---|---|
| `""`, `()`, `(a\|)`, `(\|)`, `(\|a)` | accepted | The empty pattern and empty alternatives match the empty string. |
| `[]`, `[^]` | E0482 `malformed pattern` | An empty character class is rejected. |
| `[a-]`, `[-a]`, `[a-z-]` | accepted | `-` immediately after `[` or `[^`, or immediately before `]`, is a literal character. |
| `[z-a]` | E0482 `malformed pattern` | A range must have its lower endpoint no greater than its upper endpoint. |
| `[a-a]` | accepted | A single-character range. |
| `[\u{D7FF}-\u{E000}]` | accepted | A range crossing the surrogate range matches only `U+D7FF` and `U+E000`; surrogates are not scalar values. |
| bare `{`, `}`, `]` | E0482 `malformed pattern` | Escape a metacharacter with `\` to use it literally. |
| `/` | accepted | `/` is an ordinary character, inside or outside a character class. |
| unmatched `(`, `)` | E0482 `malformed pattern` | Close every group and remove a closing parenthesis that has no opening one. |
| `^` and `$` outside a character class | E0482 `pattern uses syntax outside the supported dialect` | Remove them; matching is always over the whole text. `\^` and `\$` are literal characters. |
| `a{,3}` | E0482 `malformed pattern` | Write `a{0,3}`. |
| `a**`, `a+?`, `a{2}{3}` | E0482 `repetition operators cannot be stacked` | Write `a*`, `a+`, and `(a{2}){3}`. |
| `a{0}`, `a{0,0}`, `a{1000}`, `a{0,1000}`, `a{1000,}` | accepted | Repetition counts are at most 1,000. |
| `a{1001}`, `a{0,1001}`, `a{1001,}` | E0482 `repetition count exceeds the limit of 1000` | Keep the repetition count at most 1,000. |
| `a{5,3}` | E0482 `malformed pattern` | The lower bound must not exceed the upper bound. |
| `\u{000041}`, `\u{0}` | accepted | One to six hexadecimal digits, including leading zeros. |
| `\u{}`, `\u{1234567}` | E0482 `malformed pattern` | Use one to six hexadecimal digits. |
| `\u{110000}`, `\u{D800}` | E0482 `pattern uses syntax outside the supported dialect` | `\u{...}` must name a Unicode scalar value. |
| `\n`, `\t`, `\r`, an actual newline, `.` | accepted | These escapes denote their characters; `.` matches any scalar value except newline. |
| `\d`, `\w`, `\s` | E0482 `pattern uses syntax outside the supported dialect` | Write `[0-9]`, `[A-Za-z0-9_]`, and `[ \t\n\r]` respectively. |
| `\p{L}`, `\b`, `\1`, `\/` | E0482 `pattern uses syntax outside the supported dialect` | Use syntax of the supported dialect, or use the `Regex` module for the `regex` dialect. |
| `[^\u{0}-\u{D7FF}\u{E000}-\u{10FFFF}]` | accepted | The complement of every scalar value is an empty class. |
| `[a&&b]`, `[a~~b]` | E0482 `pattern uses syntax outside the supported dialect` | Write `&` or `~` only once inside a character class. `[a&b]`, `a&&b`, and `a~~b` are accepted. |
| `a-b,c`, `[[]` | accepted | Outside a character class `-` and `,` are ordinary characters; `[` is an ordinary character inside a class. |
| 4,096 expanded size; 100 nested groups | accepted | The limits apply to expanded size and group nesting. |
| 4,097 expanded size | E0482 `pattern exceeds the size limit of 4096` | Reduce repetition counts or split the pattern. |
| 101 nested groups | E0482 `pattern exceeds the nesting depth limit of 100` | Reduce the nesting of groups. |

The expanded size of a pattern counts a character, character class, or `.` as 1, and an empty alternative, an empty pattern, or an empty group counts as 1; a concatenation or alternation has the sum of its parts; `*`, `+`, and `?` have the size of their operand; `{m}` and `{m,}` have the size of their operand multiplied by `m`, and `{m,n}` by `n`, with 1 used for 0. The expanded size must be at most 4,096, groups may be nested at most 100 deep, and repetition counts may be at most 1,000. After parsing and compiling the pattern, matching takes worst-case time proportional to the length of the text times the expanded size of the pattern (with no exponential backtracking). Pattern parsing and compilation take time proportional to the expanded size of the pattern plus O(|pattern| log |pattern|) for normalizing character classes.

A value passed as `pattern` must be known to be a valid pattern. Four forms provide such a value:

- A constant expression: a string literal, a constant name, `+` concatenation of strings, or interpolation without a numeric format. The checker computes the value and verifies the pattern before execution. A numeric-formatted interpolation such as `${n:03d}` is not accepted as a pattern constant.

```benitoite check
const date: String = "[0-9]{4}-[0-9]{2}-[0-9]{2}"
type Date = refinement(t: String) where String.matches(text: t, pattern: date)

function takeDate(d: Date) -> Unit
  ()
end function

function main() -> Unit
  bind ok: Date <- "2026-12-21"
  bind _ <- takeDate(d: "2026-12-21")
end function
```

- A value of type `refinement(p: String) where String.isPattern(p)`, such as a parameter or a constant with that type. Passing a valid string literal to that type is proved by checking the literal.

```benitoite check
type Pattern = refinement(p: String) where String.isPattern(p)

function matchesAny(text: String, pattern: Pattern) -> Boolean
  return String.matches(text: text, pattern: pattern)
end function

function main() -> Unit
  bind _ <- matchesAny(text: "123", pattern: "[0-9]+")
end function
```

- A variable inside the true branch of `if String.isPattern(p) then ... else ... end if`.

```benitoite check
function isDigits(text: String, pattern: String) -> Boolean
  if String.isPattern(pattern) then
    return String.matches(text: text, pattern: pattern)
  else
    return false
  end if
end function

function main() -> Unit
  bind _ <- isDigits(text: "123", pattern: "[0-9]+")
end function
```

- The `Result.Ok` value of `String.parsePattern`, which checks the pattern and returns either `Result.Ok` with a value of type `refinement(p: String) where String.isPattern(p)` or `Result.Error` with a `String.PatternError` whose fields are `position` (characters from 0) and `reason` (a `String.PatternErrorReason`). Because `String.PatternErrorReason` is extensible, a `match` on it outside the standard library needs a final variable or `_` branch.

```benitoite check
import Benitoite.Unofficial.IO.Console

function reasonText(reason: String.PatternErrorReason) -> String
  return match reason with
    case String.PatternErrorReason.Malformed -> "malformed"
    case String.PatternErrorReason.OutsideDialect -> "outside the dialect"
    case String.PatternErrorReason.NestedQuantifier -> "stacked repetition"
    case String.PatternErrorReason.RepeatLimit -> "repetition count too large"
    case String.PatternErrorReason.SizeLimit -> "pattern too large"
    case String.PatternErrorReason.DepthLimit -> "groups nested too deeply"
    case _ -> "another reason"
  end match
end function

function describe(source: String, text: String) -> String
  return match String.parsePattern(source) with
    case Result.Ok(pattern) ->
      if String.matches(text: text, pattern: pattern) then "match" else "no match" end if
    case Result.Error(error) ->
      "invalid at ${String.PatternError.position(error)}: ${reasonText(String.PatternError.reason(error))}"
  end match
end function

function main() -> Unit uses Console.Write
  Console.writeLine(describe(source: "[0-9]+", text: "123"))
  Console.writeLine(describe(source: "[", text: "123"))
end function
```

At positions whose destination type is decided later—list elements, type arguments of generic calls, an unannotated `bind`, and an `if` written directly as an argument—an unannotated constant and a literal concatenation or interpolation cannot be used as a pattern (E0482). Give the constant the type `refinement(p: String) where String.isPattern(p)` to use it there:

```benitoite error
type Pattern = refinement(p: String) where String.isPattern(p)
const plain: String = "[0-9]+"
function many(ps: List[Pattern]) -> Unit
  ()
end function
function main() -> Unit
  many(ps: [plain])
end function
```

```diagnostic
error[E0482]: invalid regular expression pattern: cannot prove that the pattern value is valid
```

```benitoite check
type Pattern = refinement(p: String) where String.isPattern(p)
const pattern: Pattern = "[0-9]+"
function many(ps: List[Pattern]) -> Unit
  ()
end function
function main() -> Unit
  many(ps: [pattern])
end function
```

Inside a type predicate, a variable may be used as a pattern only when the type written at that position already establishes `String.isPattern` for it, such as a parameter declared as `refinement(v: String) where String.isPattern(v)`. A plain `String` parameter used as the pattern of `String.matches` in a later parameter type is rejected with E0482:

```benitoite check
function f(p: refinement(v: String) where String.isPattern(v), s: refinement(t: String) where String.matches(text: t, pattern: p)) -> Unit
  ()
end function
function main() -> Unit
  ()
end function
```

```benitoite error
function bad(p: String, s: refinement(t: String) where String.matches(text: t, pattern: p)) -> Unit
  ()
end function
function main() -> Unit
  ()
end function
```

```diagnostic
error[E0482]: invalid regular expression pattern: cannot prove that the pattern value is valid
```

Pattern errors report E0482 with the message `invalid regular expression pattern: <reason>`. The reasons are:

| Reason | Meaning |
|---|---|
| `malformed pattern` | The pattern has an unmatched group or class, an invalid range or repetition specification, an empty character class, or another malformed form. |
| `repetition operators cannot be stacked` | One repetition operator directly follows another, as in `a**` or `a+?`. |
| `pattern uses syntax outside the supported dialect` | The pattern uses `^`, `$`, an unsupported escape such as `\d`, `\p{L}`, `\b`, `\1`, or `\/`, an invalid `\u{...}` value, or `&&`/`~~` in a character class. |
| `pattern exceeds the size limit of 4096` | The expanded size is greater than 4,096. |
| `pattern exceeds the nesting depth limit of 100` | Groups are nested more than 100 deep. |
| `repetition count exceeds the limit of 1000` | A repetition bound is greater than 1,000. |
| `cannot prove that the pattern value is valid` | The checker cannot show from its facts that a variable or unannotated value has a valid pattern. |

At runtime, `String.isPattern` returns `false` and `String.parsePattern` returns `Result.Error` instead of reporting an E0482 diagnostic; the diagnostic is produced only by static checking. Three earlier restrictions also remain:

- String equality `a = b` does not transfer conditions about `String.matches`, `String.isPattern`, or string lengths from one variable to the other; check the condition on the variable you use. For example, this is rejected with E0482:

```benitoite error
function equalText(a: String, b: String, t: String) -> Boolean
  if a = b then
    if String.isPattern(a) then
      return String.matches(text: t, pattern: b)
    else
      return false
    end if
  else
    return false
  end if
end function
function main() -> Unit
  ()
end function
```

```diagnostic
error[E0482]: invalid regular expression pattern: cannot prove that the pattern value is valid
```

- After `if not String.isPattern(p) then return false end if`, the checker still does not know that `p` is a valid pattern. Put the call in the true branch of `if String.isPattern(p) then ... else ... end if`. This is rejected with E0482:

```benitoite error
function isDigits(p: String, t: String) -> Boolean
  if not String.isPattern(p) then
    return false
  end if
  return String.matches(text: t, pattern: p)
end function
function main() -> Unit
  ()
end function
```

```diagnostic
error[E0482]: invalid regular expression pattern: cannot prove that the pattern value is valid
```

- A constant name cannot be passed as a value argument of a type alias, such as using `Of(digits)` for `type Of(p: Pattern) = refinement(s: String) where String.matches(text: s, pattern: p)`. This is E0469, and the same rule applies to integer constants.

```benitoite error
type Pattern = refinement(p: String) where String.isPattern(p)
type Of(p: Pattern) = refinement(s: String) where String.matches(text: s, pattern: p)
const digits: String = "[0-9]+"
function main() -> Unit
  bind x: Of(digits) <- "123"
  ()
end function
```

```diagnostic
error[E0469]: this expression cannot be used in a refinement type (a constant)
```

#### Refinements on records and data types

In a record declaration, the top-level refinement of a field may refer to earlier fields. It becomes part of the whole-record condition and is checked again on construction and on update. That field condition alone does not become a known fact for a value received at the plain record type: a function taking `s: Span` cannot use `low <= high` unless the whole-record refinement is written in its type, as `ValidSpan` below.

```benitoite check
record Span
  low: Integer
  high: refinement(h: Integer) where low <= h
end record

type ValidSpan = refinement(s: Span) where Span.low(s) <= Span.high(s)

function width(s: ValidSpan) -> refinement(r: Integer) where 0 <= r
  return Span.high(s) - Span.low(s)
end function

function main() -> Unit
  bind _ <- width(Span(low: 1, high: 3))
end function
```

A field refinement cannot refer to its own or a later field (E0343), and a refinement nested inside a field's type, such as inside `List[...]`, cannot refer to an earlier field at all (E0480); put the condition in the field's top-level refinement instead. The fields of a data constructor cannot refer to each other: in `data Ordered / Ordered(refinement(v: Integer) where 0 < v, refinement(w: Integer) where v < w) / end data`, the name `v` is not in scope in the second field type. To relate constructor data, put the fields in a record instead and write the condition there over the record's field projections, as with `ValidSpan` above. A constructor test such as `Shape.isCircle(s)` says which constructor a value is, but it cannot read a constructor's positional field, so it cannot relate the fields of a constructor value.

#### Static checking, runtime checking, and the step limit

When a value flows into a refined position, the checker must prove that the known facts (parameter types, branch conditions, precise result types of operators and standard functions, and so on) imply the destination predicate. Conditions that become known facts include the condition of an `if` or `else if` in its true branch, and the negated condition in its `else` branch; the sides of an `and` in condition position, in the true branch; a `match` guard that is a comparison, a generated constructor test, or a Boolean variable bound to a comparison; the `true` and `false` arms of a `match` on a comparison (`match 0 < x with case true -> ...`); and the right operand of a short-circuit `and` or `or`. This proof is static: it runs during `check`, before anything executes.

A `match` on a local variable relates the matched value to that variable, so the arm's facts also hold for the variable: inside the `Shape.Circle(_)` arm of `match s with`, passing `s` to a parameter requiring `Shape.isCircle(t)` is proved. When the matched expression is not a local variable, the arm pattern gives facts only about the matched value itself.

Two familiar shapes do not make the needed fact known. First, comparing a call result directly in a condition does not relate that result to its argument: `if 0 < List.length(xs) then List.at(xs: xs, i: 0) end if` is rejected with E0474. Bind the result first (`bind n <- List.length(xs: xs)`, then compare `0 < n`); see [Fixing E0474 and E0475](#fixing-e0474-and-e0475). Second, a `not` condition and an `or` condition give no fact in either branch (an `or` condition of an early `return` is the exception described in [Fixing E0474 and E0475](#fixing-e0474-and-e0475)), and an `and` inside a guard does not expose its sides as facts. Write each test positively and exclude the cases one at a time with `else if`: instead of `if x <= 0 or 100 < x then () else needPositive(x) end if`, write `if x <= 0 then () else if 100 < x then () else needPositive(x) end if`.

The proof search for each obligation has its own step budget. The default limit is 100000 steps per proof query (counting version `proof-steps-v1`); it can be set with `--proof-steps`, in package settings, or per function with `@proofSteps(n)` on a top-level function or an `implement` method. Exhausting the budget is E0475. A condition that is not proved is E0474; its report names the required condition and where it is required, lists known facts when available, and shows a counterexample only when one was confirmed with concrete values.

`Refinement.check` moves the check to runtime. Import `Benitoite.Unofficial.Refinement` and call it where the expected type gives the refined result type:

```benitoite
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.Refinement

type Port = refinement(p: Integer) where 1 <= p and p <= 65535

function toPort(n: Integer) -> Result[Port, Refinement.CheckError]
  return Refinement.check(n)
end function

function showPort(n: Integer) -> String
  return match toPort(n) with
    case Result.Ok(p) -> "${p}"
    case Result.Error(_) -> "invalid"
  end match
end function

function main() -> Unit uses Console.Write
  Console.writeLine(showPort(8080))
  Console.writeLine(showPort(0))
end function
```

```output
8080
invalid
```

`check[T, U](value: T)` returns `Result[U, Refinement.CheckError]`. `U` is determined from the expected type (a return type or a binding annotation); when it cannot be determined uniquely, the call is rejected (E0407), so annotate the result. `U` must be `T` with an outer refinement added, or `T` itself; the input is checked against the base type `T`, so a value with a stronger refinement can be forgotten and then checked. At runtime the outer predicate is evaluated on the actual value (with any captured values substituted): `true` gives `Result.Ok` holding the same value, and `false` or an unevaluable predicate gives `Result.Error` holding a `CheckError` that displays the expected type. A runtime check is not removed because the checker could also prove the condition statically. Only the outermost predicate is evaluated: `check` cannot introduce a refinement inside the type, such as turning a `List[Integer]` into a `List[refinement(v: Integer) where 0 < v]`. For elements, check each element with `Refinement.check`, handle any failure, and collect the checked elements.

#### Refined joins and inferred types

When the ordinary join rule for an unannotated `if`, `else if`, or `match` yields only a base type, the checker can still keep a refinement when candidate predicates are visible at the join position and every returning branch proves them under its branch facts. Candidates come from four sources: the enclosing function's parameter and result signatures, annotations in the body, the argument types of called functions, and constructor argument types, including refinements nested inside those types. Only refinements written where the inferred or joined value flows to or from are candidates: a candidate is used at a join or inference position only when its origin is on the value flow from or into that position, and signature refinements follow the same rule. An unrelated line such as `needSmall(n: 3)` or a refinement on an unused parameter is therefore not a candidate. Conditions and guards are not part of the flow, and flows through `Reference` cells or effects are not followed. Refinements declared on record fields, call result types, and checker-made relation types are not candidates either; if the needed refinement is not on a flow path, write it in an annotation. The value flow also includes the following. When a call's declared parameter types share a type argument, a refinement written in the type of one argument is on the flow of the other: in `Reference.set(reference: q, value: y)`, a refinement written in the type of `q` applies to `y`. When a function value is called, the arguments flow to its parameters, whether the function is a lambda, a partial application, a name bound to either, or the result of an `if` or `block`. `ListBuilder.append` and `ListBuilder.appendAll` send the added values into the builder. A call written as `y |> need` also contributes the called function's parameter types. A candidate must have the branches' common base type (including type arguments and ranges) and may read only locals visible at the join position. To use a record field's refinement or a called function's result refinement in a candidate join, state it in an annotation on the value (for example, `bind y: refinement(v: Integer) where 0 <= v and v <= 10 <- ...`). A branch that ends on every path through blocks, parentheses, nested `if`/`else`, or `match` arms with `return` or a direct `Failure.raise` does not count as returning and is skipped. The accepted predicates are conjoined into the join type. In particular, an `if` or `match` passed directly as a function argument receives a refined type even though the ordinary join would forget the refinements:

```benitoite check
function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function

function choose(c: Boolean) -> Unit
  needPositive(n: if c then 1 else 2 end if)
  needPositive(n: match c with
    case true -> 1
    case false -> 2
  end match)
end function

function main() -> Unit
  bind _ <- choose(true)
end function
```

When a function body does not pass ordinary checking, the checker can also infer refinement types for call type arguments whose base type is fixed while their refinement layer is open and for unannotated lambda parameters without an expected type. It starts from the candidate predicates visible at each position, narrowed by the same value-flow rule including function signatures, checks base matching, visibility of free locals, and formation, and weakens the conjunction through repeated checking until the remaining obligations hold. Inferred types are written as ordinary type annotations in the exchange document and checked by the same annotation rules as user-written annotations. For example, `List.fold` needs no explicit type arguments or lambda parameter annotations here:

```benitoite check
function sumPositive(xs: List[refinement(v: Integer) where 0 < v]) -> refinement(v: Integer) where 0 <= v
  return List.fold(xs: xs, initial: 0,
    f: lambda(acc, value) return acc + value end lambda)
end function

function main() -> Unit
  bind _ <- sumPositive(xs: [1, 2])
end function
```

If the body still fails after inference, the report keeps the pre-inference E0474 and adds `inference_attempt` notes for inference positions that have candidates, in source order and at most eight positions per diagnostic. Each note gives the position and its source line, the tried candidates, and the outcome: `none could be shown`, `could not show ...; the rest were not used because a condition in the body could not be shown`, or `not used because a condition in the body could not be shown`; if inference stopped at its proof step limit, the note ends with `stopped at the proof step limit of ...` (after any `could not show ...; `). Positions without candidates are omitted, long candidate lists are shortened with a remaining count, and leftover positions are summarized as `inference was also tried at N more positions` (`position` for one):

```benitoite error
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  ()
end function

function flip(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 11 - acc end lambda)
  needSmall(n: r)
  return r
end function

function main() -> Unit
  ()
end function
```

```diagnostic
error[E0474]: the refinement condition is not satisfied
  = note: the destination requires `v <= 10`
  = note: inference at type argument 1 of `fold` on line 6: tried 0 <= v, v <= 10; none could be shown
  = note: inference at type argument 2 of `fold` on line 6: tried 0 <= v, v <= 10; none could be shown
```

The notes describe each inference position (a call type argument or an unannotated lambda parameter) separately; they appear only when inference was tried and the final body still failed. An explicit annotation, stronger branch facts, or splitting the computation so the candidates follow can resolve the error. When the body succeeds, the inferred annotations are visible in the exchange document, not in the source text.

An unrelated line such as `needSmall(n: 3)` does not make `v <= 10` a candidate. If the refinement is needed on a path with no candidate, state it in an annotation:

```benitoite error
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  needSmall(n: 3)
  bind r <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
```

```diagnostic
error[E0474]: the refinement condition is not satisfied
  = note: the destination requires `0 <= v`
  = note: inference at type argument 1 of `fold` on line 6: tried 0 <= v; none could be shown
  = note: inference at type argument 2 of `fold` on line 6: tried 0 <= v; none could be shown
```

```benitoite check
function needSmall(n: refinement(v: Integer) where v <= 10) -> Unit
  return ()
end function
function f(xs: List[Integer]) -> refinement(v: Integer) where 0 <= v
  needSmall(n: 3)
  bind r: refinement(v: Integer) where 0 <= v and v <= 10 <- List.fold(xs: xs, initial: 0, f: lambda(acc, value) return 10 - acc end lambda)
  return r
end function
function main() -> Unit
  ()
end function
```

Not every type is inferred. Top-level function signatures are never inferred. Annotated parameters of lambdas are not inference positions; write the refined parameter type in the lambda annotation. Type arguments with a default base layer (for example, invariant type arguments such as the contents of `Reference.new`, which default to the base type), type arguments constrained by a type class, type arguments of `@external` functions, and type arguments of `Failure.raise` are not inferred. Already determined type arguments stay fixed while inference runs. For example, this lambda body is rejected with E0474 and no `inference_attempt` note because the annotated parameter is not inferred:

```benitoite error
function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function

function make() -> Unit
  bind g <- lambda(x: Integer)
    needPositive(n: x)
    ()
  end lambda
  ()
end function

function main() -> Unit
  ()
end function
```

```diagnostic
error[E0474]: the refinement condition is not satisfied
  = note: the destination requires `0 < v`
  = note: required by argument `n` of `needPositive`
```

A cutoff inside a candidate join query or an inference query does not report E0475; the checker drops the candidate or returns the positions to their core types and runs the final ordinary check. Only a cutoff in the final proof query produces E0475, with notes for the limit, its source, and the per-query accounting; its guidance raises the limit with `@proofSteps(n)` only where that attribute can be written, and otherwise suggests stating an intermediate fact or splitting the condition.

#### Fixing E0474 and E0475

E0474 means the known facts do not prove the destination predicate. The usual fixes are to establish the fact in a branch, state it in an annotation, weaken the destination predicate, or check at runtime.

Establish the fact where the value is used. After an `if` without `else` whose branch reaches `return` on every path, the following statements of the same block know the negation of the condition: after `if x <= 0 then return () end if`, the checker keeps `0 < x`, so this is accepted:

```benitoite check
function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function

function f(x: Integer) -> Unit
  if x <= 0 then
    return ()
  end if
  needPositive(x)
end function

function main() -> Unit
  bind _ <- f(1)
end function
```

The paths are followed through the last statement of each block: the branch may end with a nested `if`/`else` or a `match` without guards whose branches and arms all end with `return`. For an `or` condition, the following statements know the negation of each side when the checker proves the negation of the whole condition from them within the proof step limit (this takes one proof step for each side beyond the first, so a long `or` fits the default limit); after an `else if` chain without a final `else` whose branches all end that way, they know the negation of every condition. A `match` on a local list variable whose earlier arms are `[]` and end that way, followed by one final `_` or variable arm, passes `0 < List.length(xs)` to the following statements. A branch that ends by raising a failure (`Failure.raise`) is not treated as ending.

```benitoite check
import Benitoite.Unofficial.NonEmptyList

function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function

function f(x: Integer, y: Integer) -> Unit
  if x <= 0 or y <= 0 then
    return ()
  end if
  needPositive(x)
  needPositive(y)
end function

function first(xs: List[Integer]) -> Integer
  match xs with
    case [] -> return 0
    case _ -> ()
  end match
  return NonEmptyList.head(value: xs)
end function

function main() -> Unit
  bind _ <- f(x: 1, y: 1)
  bind _ <- first(xs: [1])
end function
```

A branch that does not always end passes no fact to the following statements, so this is rejected:

```benitoite error
function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function

function f(x: Integer) -> Unit
  if x <= 0 then
    ()
  end if
  needPositive(x)
end function

function main() -> Unit
  bind _ <- f(1)
end function
```

```diagnostic
error[E0474]: the refinement condition is not satisfied
  = note: the destination requires `0 < v`
  = note: required by argument `n` of `needPositive`
```

Move the use into the branch whose condition proves it:

```benitoite check
function needPositive(n: refinement(v: Integer) where 0 < v) -> Unit
  ()
end function

function f(x: Integer) -> Unit
  if 0 < x then
    needPositive(x)
  end if
end function

function main() -> Unit
  bind _ <- f(1)
end function
```

Bind a call result before comparing it. Comparing `List.length(xs)` directly in a condition and then calling `List.at(xs: xs, i: 0)` inside that branch is rejected with E0474, because the comparison does not relate the call result to `xs` there. Binding the length first keeps that relation:

```benitoite check
function firstOr(xs: List[Integer]) -> Integer
  bind n <- List.length(xs: xs)
  if 0 < n then
    return List.at(xs: xs, i: 0)
  end if
  return 0
end function

function main() -> Unit
  bind _ <- firstOr([1])
end function
```

State the needed type in an annotation where the value is bound when you want to name the refined type explicitly or when candidate joins do not select it. The checker checks each branch of the right-hand side against the annotation instead of using the join result:

```benitoite check
function pickOne(c: Boolean) -> refinement(v: Integer) where 0 < v
  bind y: refinement(v: Integer) where 0 < v <- if c then 1 else 2 end if
  return y
end function

function main() -> Unit
  bind _ <- pickOne(true)
end function
```

Weaken the destination when the stronger condition is not needed. A source refinement that implies a weaker destination is accepted, as is forgetting to the base type:

```benitoite check
function needNonNegative(n: refinement(v: Integer) where 0 <= v) -> Unit
  ()
end function

function f(x: refinement(v: Integer) where 0 < v) -> Unit
  needNonNegative(x)
end function

function main() -> Unit
  bind _ <- f(1)
end function
```

An element refinement is not implied by the element type alone, so returning a plain `List[Integer]` where positive elements are required is rejected; check each element with `Refinement.check` and collect the successes instead:

```benitoite error
function requirePositive(xs: List[Integer]) -> List[refinement(x: Integer) where 0 < x]
  return xs
end function

function main() -> Unit
  bind _ <- requirePositive([1])
end function
```

```diagnostic
error[E0474]: the refinement condition is not satisfied
  = note: the destination requires `0 < x`
  = note: the returned value must match the declared return type
  = help: check each list element at runtime with `Refinement.check`, handle any failures, and collect the checked elements
```

Checking each element and collecting the successes keeps the values that pass and drops the rest; from `[3, 0, 5]` it keeps 2 elements:

```benitoite
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.Refinement

type Positive = refinement(x: Integer) where 0 < x

function checkOne(n: Integer) -> Result[Positive, Refinement.CheckError]
  return Refinement.check(n)
end function

function positives(xs: List[Integer]) -> List[Positive]
  bind empty: List[Positive] <- []
  return List.fold(xs: xs, initial: empty, f: lambda(acc: List[Positive], value: Integer) -> List[Positive]
    return match checkOne(value) with
      case Result.Ok(p) -> List.append(xs: acc, x: p)
      case Result.Error(_) -> acc
    end match
  end lambda)
end function

function main() -> Unit uses Console.Write
  Console.writeLine("${List.length(xs: positives([3, 0, 5]))}")
end function
```

```output
2
```

When the value is only known at runtime, use `Refinement.check` as shown above and handle the `Error` case; the checker then needs no static proof. The E0474 report also suggests this fix whenever it applies.

E0475 means the proof search exhausted the per-query step budget before deciding. This shape, with four disjunctive parameter refinements feeding one sum, exhausts the default budget:

```benitoite error
function inherited(x1: refinement(v: Integer) where v = 0 or v = 1, x2: refinement(v: Integer) where v = 0 or v = 2,
                   x3: refinement(v: Integer) where v = 0 or v = 3, x4: refinement(v: Integer) where v = 0 or v = 4,
                   s: refinement(v: Integer) where v = x1 + x2 + x3 + x4) -> refinement(v: Integer) where v <= 10
  return s
end function

function main() -> Unit
  bind _ <- inherited
end function
```

```diagnostic
error[E0475]: the refinement condition could not be decided within the proof steps
  = note: used 100000 of 100000 proof steps for this proof query (limit: the default; counting: proof-steps-v1)
  = help: raise the limit with `@proofSteps(n)`
```

Raise the budget for the enclosing function or method, state an intermediate fact in an annotation, or split the condition with an explicit `if` or `match` so that each branch needs fewer steps. Raising the limit applies to every proof query in that body's checking, not to the whole program. A cutoff in a candidate join query or an inference query does not report E0475: the checker drops that candidate or abandons the inference attempt and runs the final ordinary check, which reports E0475 only when one of its own proof queries is cut off. E0475's notes and help identify the limit and its source; they suggest raising the limit with `@proofSteps(n)` only where that attribute can be written, and otherwise suggest stating an intermediate fact or splitting the condition. If the limit comes from package settings or the command line, adjust that setting:

```benitoite check
@proofSteps(1000000)
function inherited(x1: refinement(v: Integer) where v = 0 or v = 1, x2: refinement(v: Integer) where v = 0 or v = 2,
                   x3: refinement(v: Integer) where v = 0 or v = 3, x4: refinement(v: Integer) where v = 0 or v = 4,
                   s: refinement(v: Integer) where v = x1 + x2 + x3 + x4) -> refinement(v: Integer) where v <= 10
  return s
end function

function main() -> Unit
  bind _ <- inherited
end function
```

## 9. Errors: `Option`, `Result`, and `try`

An operation that may have no value returns `Option[T]` (`Option.Some(x)` or `Option.None`). An operation that may fail returns `Result[T, E]` (`Result.Ok(x)` or `Result.Error(e)`). IO operations return `Result[T, IOError]`; a missing file is a value, not a crash.

`try e` and `try e or return` evaluate `e` once. If it is `Result.Error` (or `Option.None`), the innermost function or lambda returns that failure at once; otherwise the expression gives the value inside. These returning forms require the enclosing return type to be `Result` with the same error type, or `Option`, respectively. Bare `try e` is permanently fixed to this returning meaning; it never switches to an exit based on the return type or its position. It adds no Show constraint or exit effect. `try` applies to the whole expression on its right, including pipes, up to an action at the same depth. When the error types differ, convert first with `Result.mapError(r: result, f: lambda(error) return IOError.message(error))`, for example when a function returns `Result[T, String]` and `result` contains an `IOError`. The callback parameter is named `error`.

For a returning pipeline, write `try File.readText(path) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return`. Here `try` unwraps the result of the whole pipeline. A returning try inside a lambda returns from that lambda. Inside the callee or fixed arguments of a call with `_` holes, it returns from the generated function, so it does not return from the surrounding function. See [Holes and pipes](#holes-and-pipes).

Use an explicit action in new code: `or return` for reusable functions, libraries, and callbacks; `or die` for an entry point that should report a failure and end the run. An entry point whose contract returns a `Result.Error`, or which cannot use `Process.Exit`, can also use `or return`. The following example illustrates returning a failure from `main`.

```benitoite
import Benitoite.Unofficial.IO.Console

function parsePort(text: String) -> Result[Integer, String]
  return match Integer.parse(text) with
    case Option.Some(n) if n > 0 and n < 65536 -> Result.Ok(n)
    case otherPort -> Result.Error("not a port: ${text}")
  end match
end function

function main() -> Result[Unit, String] uses Console.Write
  bind port <- try parsePort("8080") or return
  Console.writeLine("port ${port}")
  bind other <- try parsePort("http") or return
  Console.writeLine("never printed ${other}")
  return Result.Ok(())
end function
```

```output
port 8080
exit 1
```

```stderr
not a port: http
```

Some failures are not values: integer overflow, division by zero, a value too large to build, and running out of the call stack *stop* the program with a runtime error and exit status 1. A `match` cannot catch them. The report shows the place and the calls that led to it.

`try e or die` and `try e or die(message)` accept a standard `Result[T, E]` or `Option[T]` and produce `T` on success, without restricting the enclosing function's return type. They add `Process.Exit`; import `Benitoite.Unofficial.IO.Process` to name it in `uses`. The module cannot be renamed with `as` (E0339), so write `uses Process.Exit`. The compiler connects the standard Show and exit references internally, but does not import names into your scope. No `Console.Write` effect is required for the host's failure report.

| Action | Enclosing return type | Display requirement | Additional effect |
|---|---|---|---|
| Bare try or `or return` | `Result[U, E]` or `Option[U]`, matching the input | None | None |
| `or die` or `or die(message)` | Any | `Trait.Show` for Result's error type; none for Option | `Process.Exit` |

The input is evaluated once. Success evaluates neither the message nor Show. Failure evaluates the optional pure `String` message once, then the error's Show once, then calls the standard exit operation with status 1. A message does not implicitly bind the error to a name. Direct `return`, `try`, and outer `resume` are forbidden in the message; a lambda written there has its own return boundary. `IOError`, `NetworkError`, `Json.ParseError`, and `Csv.ParseError` already implement Show by returning their `message` string unchanged. Implement Show for another error type, or use `Result.mapError` to convert it to a type with Show. The returning forms need no Show.

A String cause retains Show's quotes and escapes. Option.None has the fixed cause `expected a value, got Option.None`. The message is displayed as plain text, and an empty message is distinct from no message; neither removes the cause. If the message or Show stops with a runtime error or resource failure, that stop is used instead of a die report. Purity and static checking do not guarantee termination, the intended result, or success of external operations.

The default exit ends the whole run, including when called by a child task: remaining tasks are cancelled, resources are released, and buffered output is transferred. The CLI then reports `error: explicit failure exit`, the source location, an optional `message: ...`, and a `cause: ...` once to standard error. Release and final output failures follow as supplementary reports and keep status 1. With `--diagnostics=json`, the die report has `kind: "die"`, `code: null`, and the same location and notes. Cancellation does not undo external work already started. Competing exits, interruption, and internal errors follow the ordinary stop rules; only the adopted die carries this report.

A language handler can replace the existing `Process.Exit` operation; it receives only the usual exit code, and the handled call's report is discarded rather than attached to a later exit. In `benitoite test`, die fails that test and the runner continues with the next one. Text and JSON preserve its cause, message, and location without adding a second copy to captured output. Use `Process.exit(code)` for an arbitrary exit status.

The input includes pipes up to `or return` or `or die` at the same depth; ordinary Boolean `or` stays an operator. Parenthesize an explicit try before adding an operator or call, as in `(try parsePort(text) or die) + 1`. `or return` takes no value. A physical newline immediately after its `return` ends the statement. Start a message's `(` on the same physical line as `die`; outside parentheses, a newline after `die` or its message ends the statement. A short lambda must include its whole action and message on one physical line. The formatter preserves bare and explicit forms.

```files
name: input.txt
ready
```

```benitoite
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.IO.Process

function load(path: String) -> Result[String, IOError] uses File.Read
  return Result.Ok(try File.readText(path) or return)
end function

function main() -> Unit uses File.Read, Console.Write, Process.Exit
  bind text <- try load("input.txt") or die("could not read input.txt")
  Console.write(text)
end function
```

```output
ready
```

`load` preserves the original IOError for its caller. `main` uses the standard Show implementation if loading fails, so it needs no conversion solely for display. Adding Process.Exit changes the function's contract; review the action, return type, and effects together.

## 10. Effects

An *effect* names a kind of operation that a function may perform outside pure computation. A function's effective `uses` lists every effect it performs directly or through the functions it calls. For a top-level function it is the union of the function's individual `uses` and the file-level declaration, if present. Lambdas infer their effects from their bodies.

The built-in effects are:

| Effect | Allows |
|---|---|
| `Console.Write` | writing to standard output and standard error |
| `Console.Read` | reading standard input |
| `File.Read` | reading files and directories |
| `File.Write` | creating, changing, moving, and deleting files and directories |
| `Process.Run` | starting external commands |
| `Process.Exit` | ends the run with a chosen exit code; `or die` reports its cause and optional message to standard error and exits with status 1 |
| `Process.Environment` | reading command-line arguments, environment variables, the working directory, and the script directory |
| `Clock.Time` | reading the clock and waiting |
| `Random.Generate` | generating random numbers |
| `Http.Listen` | accepting connections as an HTTP server |
| `Http.Connect` | connecting to HTTP servers |
| `Log` | structured log events; independent of Console.Write and IO.All |
| `State` | mutable cells and concurrent tasks inside the program |
| `Assert.Check` | checking expectations in tests |
| `IO.All` | all of `Console`, `File`, `Process`, `Clock`, `Random`, and `State` (not Log or the network effects) |

Bare effects say what *kind* of operation a function may perform. Selected standard effects can also bound operation targets with [scope arguments](#scoped-effects). A script that passes `check` performs no built-in operation outside the `uses` of `main`. This release does not restrict operations while a script runs; run scripts inside the agent's or harness's sandbox. Prefer listing specific effects over `IO.All`, so that readers of `main` see what the script does.

```benitoite error
import Benitoite.Unofficial.IO.Console

function greet(name: String) -> Unit
  Console.writeLine("Hello, ${name}")
end function

function main() -> Unit uses Console.Write
  greet("Ada")
end function
```

```diagnostic
error[E0501]
```

Adding `uses Console.Write` to `greet` fixes the error.

An effect is part of the type of a function value: `function(text: String) -> Unit uses Console.Write`.

### Scoped effects

`File.Read["/data/**"]` and `File.Write["/out/report.txt"]` bound path spellings. `Http.Connect["api.example", 443]` bounds a host and port; `Http.Connect["192.168.1.0/24", 80..81]` uses an IP network and inclusive port interval. Omitting the arguments means Top, the unrestricted scope. Top is distinct from `File.Read["/**"]`, which covers accepted absolute path spellings. These examples specify closed ranges. Runtime expressions and values cannot be used as scope arguments. A declared range parameter can be used in a position that takes a range of that kind. Other effects, including user effects, do not accept scope arguments.

Path patterns are absolute or based exact paths or trees ending in `/**`, or `{secrets}`. A path pattern can use `{root}`, `{cwd}`, `{home}`, `{work}`, or `{tmp}`. Relative patterns use `{root}`, and `~` denotes `{home}`. Static coverage does not assume that different bases coincide. Path bounds are interpreted under the fixed per-run bases and secret ranges. Host patterns are exact names, `*.example.com` for one preceding label, or `**.example.com` for one or more; neither wildcard includes the stem. Canonical IPv4/IPv6 addresses and CIDR networks are also accepted. See [Scope](#scope) for spelling, normalization, and rejected targets. Ports are integer literals from 0 through 65535, written as one port or `minimum..maximum` with minimum no greater than maximum.

Multiple scopes can be abbreviated in one pair of brackets: `File.Write["/out/a/**", "/out/b/**"]` is two atoms, and `Http.Connect["a.example", 443, "b.example", 80..81]` is two endpoint atoms. Duplicate normalized atoms are errors. Different scopes remain separate atoms even if one covers another.

Where effect bounds are compared, each required atom must be covered by one surrounding atom of the same name. A tree includes its stem and descendants, IP containment stays within one address family, and an endpoint requires both host containment and port containment. Two intervals `0..4` and `5..9` do not jointly cover one required `0..9` atom. Top covers every scope of the same name; a closed scope does not cover Top. Checked value types keep invariant indices, so effect coverage does not implicitly convert a narrow value to a wider value type.

E0519 reports a same-name scope admission failure. Its reasons are `notCovered`, `atomicCoverOnly` (no single atom covers the requirement; unions are not decided), `unknownSource` (Top, including explicit Top), and `budgetExceeded` (required local analysis exhausted its budget). It does not prove that an executed target would be outside the contract. A missing effect name retains E0501/E0502, and an incompatible invariant value type can report E0401. E0521 means consistent handler scopes could not be determined; its suggested changes do not guarantee convergence. These required checks are separate from the optional local interval warnings and their coverage report.

The bound concerns the same operation target retained by a checked value: a path spelling, or the program's connection endpoint consisting of host and port. It does not identify the actual file after symbolic-link resolution, the peer after DNS or OS/network conversion, or destinations of DNS queries and OS TLS certificate/revocation traffic. An endpoint is not a scheme-bearing origin. Bounds do not constrain contents or information flow and do not authorize execution. The harness explains [declared target bounds](#declared-target-bounds) and uses canonical names for [effect limits](#effect-limits-before-execution).

### File-level effect declarations

A file can put one `uses Console.Write, Log` declaration after imports and before other declarations. It adds those effects to every top-level function, including `main`, `@test`, and generated top-level functions, even when a body performs no operations. It does not add effects to function types, lambdas, trait/implement methods, constants, or handler clauses. Keep pure callbacks and Property helpers in a separate file without the shared declaration. Documentation examples are independent modules and do not inherit the outer file's declaration.

The harness should show `targets[0].main.effects.expanded` from a successful `check --report=json` as the merged declared upper bound. Require a complete single JSON object, understood `schemaVersion` and `kind`, `status: "ok"`, `complete: true`, and exit status 0 before using it. A failed or unknown report is not an empty set and does not authorize execution. Normal `check` keeps standard output empty. `run --allow-effects` and the test equivalent compare the merged upper bound; E0512 also labels the file declaration when it adds a missing effect. A handler in main cannot cancel the file declaration, so adding a user effect or Fail there still violates main's entry restrictions even when its body handles every operation. Remove the shared declaration or move main to another file. W0501 for shared IO.All is per function and offers no automatic edit to the common declaration; individual IO.All edits account for the file's effects.

### Structured logging and source locations

`Log` and `SourceLocation` are unofficial modules included in the prelude. Explicit imports use `Benitoite.Unofficial.Log` and `Benitoite.Unofficial.SourceLocation`. `Log.debug`, `info`, `warn`, and `error` take explicit `message: String`, `attributes: List[Log.Attribute]`, and `location: SourceLocation.Location`, return Unit, and use Log. `Log.emit(record: Log.Record)` and `Log.enabled(level: Log.Level)` are the two operations. `Log.Level` has Debug, Info, Warn, Error in that order. Error logs do not terminate execution.

```benitoite check
function main() -> Unit uses Log
  if Log.enabled(Log.Level.Debug) then
    Log.debug(message: "starting", attributes: [Log.attribute(key: "count", value: 3)], location: SourceLocation.here())
  end if
  Log.info(message: "ready", attributes: [], location: SourceLocation.here())
end function
```

`SourceLocation.here()` is a pure, direct zero-argument call expanded to the location where it is written. Line and column are one-based Unicode positions; the file is a display path, not an absolute-path promise. A wrapper reports its own call site, so accept an explicit Location to preserve the caller's position. Function values, holes, and pipes are E0467; invalid argument counts or labels use ordinary call diagnostics first. Locations may also be constructed as ordinary `Location(file: ..., line: ..., column: ...)` records. SourceLocation import aliases work; Log cannot be renamed with `as` (E0339). Review user names colliding with the new prelude modules.

Arguments evaluate eagerly once in source order, including for a level the handler drops. Use `Log.enabled` around expensive message construction. Attributes retain order and duplicate keys. `Log.attribute(key: ..., value: ...)` uses `Log.ToLogValue`; String, Boolean, integer widths and floating-point widths have standard implementations. There is no implicit Show conversion for arbitrary records or collections.

Unhandled Log uses the default logger: Info and above go to stderr as `level=INFO source="app/Main.bnt:12:3" message="ready" attr."count"=3`, followed by LF. Control characters, quotes, and backslashes are escaped. It adds no timestamp, color, or sorting. Direct and request IO modes use the same format and stderr buffer; output or flush failure follows ordinary IO failure rules. `Log.enabled` follows the selected handler's threshold.

`Log.withAttributes(attributes: ..., body: ...)` prepends attributes and forwards both operations to the outer handler. `Log.withTextLogger(minimum: ..., body: ...)` handles Log and requires Console.Write. `Log.withSinks(sinks: ..., body: ...)` handles both operations, calls accepted `(minimum, sink)` pairs once in list order, and propagates a failure before later sinks. An empty list discards events. The sink callback takes `record`; its effects remain in the result. A custom handler must handle both operations to remove Log.

Log is independent of IO.All, Console.Write, and HTTP. Declare `uses Log` and include canonical `Log` in `--allow-effects` when it remains in the declared upper bound: `benitoite run --allow-effects=Log script.bnt`. A complete handler may remove Log while leaving the declared effects of its output. Inspection reports declared upper bounds, including unused entries; it does not infer permission from a level being disabled.

#### File and JSON log sinks

Open the Writer once and capture it in the sink. `Log.formatRecord` is pure: it keeps the default text format and escaping, but adds no newline and filters no levels. `withSinks` filters Debug here; `File.writeLine` adds the newline. Common attributes precede event attributes, including duplicate keys.

Both examples construct a fixed `Location` so their output is reproducible. For the actual call site, pass `SourceLocation.here()` directly to each logging call instead.

```benitoite
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.IO.Process

function main() -> Unit uses File.Write, File.Read, Console.Write, State, Process.Exit
  bind location <- SourceLocation.Location(file: "app/Main.bnt", line: 12, column: 3)
  with writer = try File.openWriter(path: "events.log", mode: File.WriteMode.Replace) or die do
    bind sink <- lambda(record: Log.Record) -> Unit uses File.Write, Process.Exit
      bind _ <- try File.writeLine(writer: writer, text: Log.formatRecord(record: record)) or die
      return ()
    end lambda
    Log.withSinks(sinks: [Pair(Log.Level.Info, sink)], body: lambda()
      Log.withAttributes(attributes: [Log.attribute(key: "tag", value: "common")], body: lambda()
        Log.debug(message: "filtered", attributes: [], location: location)
        Log.info(message: "first\n\"quoted\"", attributes: [Log.attribute(key: "tag", value: "event")], location: location)
        Log.warn(message: "second", attributes: [Log.attribute(key: "n", value: 42)], location: location)
      end lambda)
    end lambda)
    ()
  end with
  Console.write(try File.readText("events.log") or die)
end function
```
```output
level=INFO source="app/Main.bnt:12:3" message="first\n\"quoted\"" attr."tag"="common" attr."tag"="event"
level=WARN source="app/Main.bnt:12:3" message="second" attr."tag"="common" attr."n"=42
```

Keep the sink and all its calls inside the Writer's `with` block; using the captured Writer after release is a runtime error. The Writer is buffered: a successful `writeLine` does not guarantee a successful flush at release. Write failures propagate through `or die`; a flush failure at `end with` is a resource-release runtime error. If a write error is handled as a value, the Writer remains failed and release still reports it. To handle the close result explicitly, call `File.closeWriter` and inspect its Result before leaving the block. These follow the File and resource rules; the example does not guarantee that each event has reached storage.

The readback happens after release so the checked output includes both writes. File.Read and Console.Write are needed only for this readback and display. Ask the harness to inspect the declared upper bound before running: File.Write, File.Read, Console.Write, State for release, and Process.Exit for `or die`. The complete handler removes the body's Log effect. A file-level `uses Log` would still add Log to main's declaration. These declarations do not enforce path-specific runtime permissions.

For JSON lines, define an application format with a pure conversion function. Keep attributes as an array of `{key, value}` objects: converting them to a Map keyed by attribute name would lose duplicates and their order. This example includes level and location, encodes unsigned integers as `{"unsignedInteger":"..."}` to preserve the full u64 range, and encodes non-finite Float values as `{"nonFiniteFloat":"..."}`. `Json.Value` has no unsigned-integer constructor; directly stringifying a non-finite `Json.Value.Float` would produce null. The `Float.isNaN(number - number)` test identifies non-finite values using existing APIs. The executed example includes NaN; it does not exercise positive or negative infinity. This is an application format, not a standard Log JSON schema.

```benitoite
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.IO.Process
import Benitoite.Unofficial.Json

function jsonScalar(value: Log.Value) -> Json.Value
  return match value with
    case Log.Value.Text(text) -> Json.Value.String(text)
    case Log.Value.Boolean(flag) -> Json.Value.Boolean(flag)
    case Log.Value.Integer(number) -> Json.Value.Integer(number)
    case Log.Value.UnsignedInteger(number) ->
      Json.Value.Object(Map.fromList([Pair("unsignedInteger", Json.Value.String(UnsignedInteger64.toString(number)))]))
    case Log.Value.Float(number) ->
      if Float.isNaN(number - number) then
        Json.Value.Object(Map.fromList([Pair("nonFiniteFloat", Json.Value.String(Float.toString(number)))]))
      else
        Json.Value.Float(number)
      end if
  end match
end function

function jsonAttribute(value: Log.Attribute) -> Json.Value
  return Json.Value.Object(Map.fromList([
    Pair("key", Json.Value.String(Log.Attribute.key(value))),
    Pair("value", jsonScalar(Log.Attribute.value(value)))
  ]))
end function

function jsonRecord(record: Log.Record) -> Json.Value
  bind level <- match Log.Record.level(record) with
    case Log.Level.Debug -> "debug"
    case Log.Level.Info -> "info"
    case Log.Level.Warn -> "warn"
    case Log.Level.Error -> "error"
  end match
  bind location <- Log.Record.location(record)
  return Json.Value.Object(Map.fromList([
    Pair("level", Json.Value.String(level)),
    Pair("message", Json.Value.String(Log.Record.message(record))),
    Pair("attributes", Json.Value.Array(List.map(xs: Log.Record.attributes(record), f: jsonAttribute))),
    Pair("location", Json.Value.Object(Map.fromList([
      Pair("file", Json.Value.String(SourceLocation.Location.file(location))),
      Pair("line", Json.Value.Integer(SourceLocation.Location.line(location))),
      Pair("column", Json.Value.Integer(SourceLocation.Location.column(location)))
    ])))
  ]))
end function

function main() -> Unit uses File.Write, File.Read, Console.Write, State, Process.Exit
  bind location <- SourceLocation.Location(file: "app/Main.bnt", line: 12, column: 3)
  with writer = try File.openWriter(path: "events.jsonl", mode: File.WriteMode.Replace) or die do
    bind sink <- lambda(record: Log.Record) -> Unit uses File.Write, Process.Exit
      bind _ <- try File.writeLine(writer: writer, text: Json.stringify(jsonRecord(record))) or die
      return ()
    end lambda
    Log.withSinks(sinks: [Pair(Log.Level.Info, sink)], body: lambda()
      Log.withAttributes(attributes: [Log.attribute(key: "tag", value: "common")], body: lambda()
        Log.debug(message: "filtered", attributes: [], location: location)
        Log.info(message: "first\n\"quoted\"", attributes: [Log.attribute(key: "tag", value: "event"), Log.attribute(key: "n", value: 42)], location: location)
        Log.warn(message: "second", attributes: [Log.attribute(key: "flag", value: true), Log.attribute(key: "unsigned", value: 18446744073709551615u64), Log.attribute(key: "finite", value: 1.5), Log.attribute(key: "nan", value: Float.squareRoot(-1.0))], location: location)
      end lambda)
    end lambda)
    ()
  end with
  Console.write(try File.readText("events.jsonl") or die)
end function
```
```output
{"attributes":[{"key":"tag","value":"common"},{"key":"tag","value":"event"},{"key":"n","value":42}],"level":"info","location":{"column":3,"file":"app/Main.bnt","line":12},"message":"first\n\"quoted\""}
{"attributes":[{"key":"tag","value":"common"},{"key":"flag","value":true},{"key":"unsigned","value":{"unsignedInteger":"18446744073709551615"}},{"key":"finite","value":1.5},{"key":"nan","value":{"nonFiniteFloat":"NaN"}}],"level":"warn","location":{"column":3,"file":"app/Main.bnt","line":12},"message":"second"}
```

The message's newline and quotes are escaped within one JSON line. The same lifetime, failure, and effect rules as the text sink apply. Import Json in the application; no Json dependency or dedicated file/JSON handler is added to Log.

## 11. Effect handlers

You can declare your own effects. An `effect` declaration lists its operations, which are called like functions. `handle body with case operation(arguments) -> clause end handle` runs `body` and, whenever the body calls one of the listed operations, runs the clause instead. In the clause, `resume(value)` continues the body, with `value` as the result of the operation. A clause that does not call `resume` ends the `handle` with its own value. `resume` is written directly in the clause; it cannot appear in a lambda, a `lazy` body, a `match` guard, or an argument of a call with `_` placeholders (a `handle` written there can resume its own clauses).

```benitoite
import Benitoite.Unofficial.IO.Console

effect Log
  function write(message: String) -> Unit
end effect

function sumPrices(items: List[Integer]) -> Integer uses Log
  write("items: ${List.length(items)}")
  return List.fold(xs: items, initial: 0, f: lambda(acc, value) return acc + value)
end function

function main() -> Unit uses Console.Write
  bind total <- handle
    sumPrices([120, 300, 80])
  with
    case write(message) ->
      Console.writeLine("log: ${message}")
      resume(())
  end handle
  Console.writeLine("total: ${total}")
end function
```

```output
log: items: 3
total: 500
```

An operation can constrain its value type parameters with traits and built-in constraints, for example `function render[T: Trait.Show](value: T) -> String`. Callers select the implementation; a handler clause can use the declared methods for any caller type. Several constraints use `&`, including supertraits. The constraints add no public arguments. Operations cannot declare type constructor parameters, effect variables, or their own `uses`.

A constrained operation can also be stored as a function value, partially applied with `_`, or used on the right of `|>`. Its function type keeps only the declared public parameters and the operation effect. A lambda inside a clause can capture the declared constraints, including supertraits; nested clauses keep their own constraints. Named arguments are evaluated once in source order before they are placed in declaration order.

Operations of built-in effects, such as `File.readText` or `Process.run`, can be handled in the same way. This is how tests replace the outside world ([Tests](#16-tests)). A handler that handles only some operations of an effect does not remove the effect from the type. Functions whose effects include `State` (`Reference`, `TaskGroup`, `Task.await`, and the `close…` functions) cannot be handled.

### Complete and partial handlers

A complete handler supplies every operation of an effect; a partial handler leaves that effect in the enclosing contract even if its body calls only the intercepted operation. The current operation sets are:

| Effect | All operations required for completeness |
|---|---|
| `File.Read` (13) | `readText`, `readTextIn`, `openReader`, `readLine`, `readBytes`, `readBytesIn`, `readLines`, `exists`, `info`, `listDirectory`, `walk`, `canonicalize`, `readChunk` |
| `File.Write` (16) | `writeText`, `writeTextIn`, `appendText`, `appendTextIn`, `writeBytes`, `writeBytesIn`, `appendBytes`, `appendBytesIn`, `createDirectory`, `remove`, `removeTree`, `rename`, `openWriter`, `write`, `writeLine`, `writeChunk` |
| `Http.Connect` (2) | `send`, `sendIn` |

For example, the `File.readText` clause in [Tests](#16-tests) leaves the other 12 Read operations unhandled and keeps `File.Read`. A `File.writeText` clause alone leaves 15 Write operations unhandled. A handler with only `Http.send` is partial because `sendIn` is missing, and retains `Http.Connect`; `Http.get` is an ordinary function that calls `send`. A complete handler removes the body's handled effect, but any IO performed by its clauses remains outside that handler, at the clauses' own scopes. File-level declarations also remain part of the enclosing contract.

Completeness uses resolved operation identities, not matching spellings. Standard modules declaring effects, including File and Http, cannot be renamed with `as` (E0339). A permitted alias for the pure Scope module still refers to its standard declarations; a user function or operation with the same name does not acquire their scope rules. The clause's target argument has the invariant range selected from the protected body's inferred effects. See [Scoped values and IO](#scoped-values-and-io) for its projection and forwarding limits.

In `uses` and in `case`, an effect or operation declared in the same module is written without a module name (`Log`, `write`); one from another module is written with it (`Logging.Log`, `Logging.write`, `Console.writeLine`).

## 12. Modules

Each file is a module. Its name is its path from the root directory, with `/` replaced by `.` and without `.bnt`: the file `Lib/Text.bnt` is the module `Lib.Text`. `import Lib.Text` makes it available as `Text`; `import Lib.Text as T` makes it available as `T`. Declarations marked `public` can be used from any module that imports them. Declarations marked `public(package)` can be used only by modules of the same package. A dependency package consists of the modules under its root; the starting file and the modules under the starting root also count as one package. Unmarked declarations are private to their module. Imports cannot form a cycle.

```files
name: Lib/Text.bnt
/// Turns "Hello World" into "hello-world".
public function slug(text: String) -> String
  return String.toLowercase(String.replace(s: String.trim(text), old: " ", new: "-"))
end function
```

```benitoite
import Benitoite.Unofficial.IO.Console
import Lib.Text

function main() -> Unit uses Console.Write
  Console.writeLine(Text.slug(" Hello World "))
end function
```

```output
hello-world
```

Visibility has three levels: private < `public(package)` < `public`. Types, traits, and effects used in a declaration's contract must be at least as visible as the declaration. This includes nested function types, constraints, and `uses`; a `public` function cannot expose a `public(package)` type from another module either. Constructors, record fields, trait methods, and effect operations inherit the visibility of their enclosing declaration. `public(package)` can also mark constants and type aliases. Neither `public` nor `public(package)` can mark `implement` or its functions.

The parentheses accept only `package` (`E0253` for other words). Spaces before `(` are accepted and removed by `fmt`; a newline between `public` and `(` is accepted; a newline after `public(package)` separates it from the declaration and is an error. `package` remains available as an identifier. The effect report from `benitoite package` counts only `public` contracts.

### Standard and unofficial modules

The modules of the standard library are named `Benitoite.<Name>`. Most of the core modules (`Integer`, `String`, `List`, `Map`, `Option`, `Result`, and others) are in the *prelude*: they can be used without `import`.

In this release, the IO and network modules and the text and data modules are *unofficial*: their interfaces may still change, so they are imported under `Benitoite.Unofficial`. Write `import Benitoite.Unofficial.IO.Console` and refer to the module as `Console`. `import Benitoite.IO.Console` is an error in this release. When an unofficial module becomes standard in a later minor version, its import name changes to `Benitoite.<Name>` and scripts must change their imports.

Every module outside the prelude must be imported, also when it appears only in `uses`. See [The standard library](#19-the-standard-library) for the list.

The modules that declare built-in effects (`IO.Console`, `IO.File`, `IO.Process`, `IO.Clock`, `IO.Random`, `Network.Http`, `IO`, and `Assert`) cannot be renamed with `as`; that is the error `E0339`, also when the new name is the same as the original one. This keeps the effect names in `uses` true: `uses Console.Write` always means writing to the console. When an imported module of your own has the same name as one of these modules, rename your module with `as`.

For importing modules from a local dependency, see [Experimental: packages and external functions](#21-experimental-packages-and-external-functions).

## 13. Type classes

A *type class* (`trait`) declares functions that several types implement. `implement` gives the implementation for one type. A type parameter can be constrained with `[T: Show]`; several constraints are joined with `&`. The built-in constraints `equality` (values can be compared with `=`) and `key` (values can be keys of `Map` and elements of `Set`) can be used in the same place.

Methods are called through the class name: `Describe.describe(x)`. Methods with two or more parameters require named arguments.

Each implementation must use the parameter names and order declared by the class, including names in nested function types; a mismatch reports `E0454`. Standard methods follow the same rule: the callback of `Functor.map` takes `value`, and that of `Foldable.fold` takes `acc, value`.

```benitoite
import Benitoite.Unofficial.IO.Console

trait Describe[T]
  function describe(x: T) -> String
end trait

implement Describe[Integer]
  @proofSteps(9000)
  function describe(x: Integer) -> String
    return "the number ${x}"
  end function
end implement

implement[T: Describe] Describe[List[T]]
  function describe(x: List[T]) -> String
    return "[" + String.join(xs: List.map(xs: x, f: lambda(value) return Describe.describe(value)), separator: ", ") + "]"
  end function
end implement

function describeIfSame[T: Describe & equality](a: T, b: T) -> String
  return match a = b with
    case true -> Describe.describe(a)
    case false -> "different"
  end match
end function

function main() -> Unit uses Console.Write
  Console.writeLine(Describe.describe([1, 2]))
  Console.writeLine(describeIfSame(a: 3, b: 3))
end function
```

```output
[the number 1, the number 2]
the number 3
```

The `@proofSteps(n)` attribute sets a positive limit per refinement proof query in that body. Put it before a top-level function or before the method’s `function` inside `implement`, as above. Do not put it on `implement` itself, in a `trait` (including a default implementation), on an operation or handler clause, or on a lambda. E0475 means the proof query exhausted its steps. E0481 means a coefficient could not be represented, so raising the step limit does not address it.

An implementation applies to the whole program. An implementation must be in the module of the class or of the type, and two implementations cannot overlap. The standard classes, such as `Show`, `Order`, `Monoid`, `Functor`, and `Monad`, are in the module `Benitoite.Trait`.

`Functor2`, `Applicative2`, and `Monad2` take a two-parameter type constructor, written `F[_, _]`. They transform the first type of `F[A, X]` and keep the second type `X`. `Applicative2` includes `Functor2`, and `Monad2` includes `Applicative2`. All three have standard implementations for `Result` and require an explicit `import Benitoite.Trait`.

```benitoite
import Benitoite.Trait
import Benitoite.Unofficial.IO.Console

function twice[F[_, _]: Trait.Monad2, X](x: F[Integer, X]) -> F[Integer, X]
  return Trait.Functor2.map(x: x, f: lambda(value) return value * 2 end lambda)
end function

function main() -> Unit uses Console.Write
  bind result: Result[Integer, String] <- twice(Result.Ok(3))
  Console.writeLine(Integer.toString(Result.unwrapOr(r: result, fallback: 0)))
end function
```

```output
6
```

| Class | Method signatures (inside `Benitoite.Trait`) |
|---|---|
| `Functor2[F[_, _]]` | `function map[A, B, X, effect E](x: F[A, X], f: function(value: A) -> B uses E) -> F[B, X] uses E` |
| `Applicative2[F[_, _]: Functor2]` | `function pure[A, X](x: A) -> F[A, X]`; `function apply[A, B, X, effect E](fs: F[(function(value: A) -> B uses E), X], x: F[A, X]) -> F[B, X] uses E` |
| `Monad2[F[_, _]: Applicative2]` | `function flatMap[A, B, X, effect E](x: F[A, X], f: function(value: A) -> F[B, X] uses E) -> F[B, X] uses E` |

For Result, map delegates to `Result.map`, flatMap to `Result.andThen`, and pure returns Ok. Annotate the result of pure when `X` cannot be inferred, for example `bind value: Result[Integer, String] <- Trait.Applicative2.pure(3)`. Apply returns the error from `fs` first, then the error from `x`; it calls the wrapped function once only when both are Ok. Both argument expressions are evaluated in source order. Parentheses around the function type in `Result[(function(value: A) -> B uses E), X]` separate the effect row from the second type argument and are preserved by `fmt`.

A user-defined two-parameter data type with the successful value first can implement the same classes. Methods can be used as values, and an inherited method uses the superclass dictionary. Matching method types alone does not establish the laws for an arbitrary implementation. Fully applied transparent aliases expand to their underlying type; a bare alias cannot be passed as a type constructor or given an independent dictionary. Type constructors cannot be partially applied, so `Result` cannot be passed to one-parameter `Monad` or `Traversable` functions.

Prefer `List.map/fold`, `Option.map/andThen`, and `Result.map/andThen/mapError` when the concrete container is known; require only the smallest class needed for generic code. `andThen/flatMap` continues from a successful value with the same error type (use mapError to align different error types). `try … or return` returns a failure, `or die` ends the run, and `Failure.toResult` handles typed Fail and returns a Result while removing that Fail from the enclosing effect bound. For display and comparison, choose by meaning: numeric `toString` and `Show`, and built-in Float comparisons and `Order[Float]`, are not interchangeable.

`IOError`, `NetworkError`, `Json.ParseError`, and `Csv.ParseError` have standard `Trait.Show` implementations. Each returns exactly its type's `message` string, without adding quotes, line or column numbers, or other location information. The implementations for IOError and NetworkError live in `Benitoite.Trait`; the ParseError implementations live in Json and Csv. Explicit calls to `Trait.Show.show` require `import Benitoite.Trait`. In contrast, `or die` connects its Show reference internally. Ordinary `Show[String]` still adds quotes and escapes.

## 14. Explicit laziness

`lazy ... end lazy` makes a value of type `Lazy[T]` without evaluating its body. `Lazy.force(value)` evaluates the body the first time and returns the saved result after that. The body must be pure.

```benitoite
import Benitoite.Unofficial.IO.Console

function choose(useFirst: Boolean, first: Lazy[Integer], second: Lazy[Integer]) -> Integer
  return match useFirst with
    case true -> Lazy.force(first)
    case false -> Lazy.force(second)
  end match
end function

function main() -> Unit uses Console.Write
  bind result <- choose(useFirst: true, first: lazy 42 end lazy, second: lazy 100 div String.characterCount("") end lazy)
  Console.writeLine("${result}")
end function
```

```output
42
```

The division by zero is never evaluated.

## 15. Mutable cells, resources, and tasks

### Mutable cells

A `Reference` is a mutable cell. `Reference.new`, `Reference.get`, and `Reference.set` need the effect `State`. Values themselves never change: lists, maps, and sets are persistent, and their functions return new collections.

### Resources and `with`

`with name = expression do ... end with` binds a resource, such as an HTTP listener or a task group, and releases it when the block ends, also when it ends with `return`, `try`, or a runtime error. Several resources are separated by commas and released in reverse order. Releasing has the effect `State`, so a function that uses `with` lists `State` in `uses`.

### Tasks

Tasks run concurrently within one program. `TaskGroup.open()` opens a group as a resource; `TaskGroup.spawn(group: group, action: lambda() ...)` starts a task in it, and `Task.await(task)` waits for its result. Releasing the group at `end with` waits for all its tasks. `Task.all` runs a list of functions as tasks and returns their results in order; `Task.race` returns the first result and cancels the other tasks. `Task.withTimeout(milliseconds: milliseconds, action: action)` returns `Option.Some` with the result when the task finishes before the time has passed, and otherwise cancels the task and returns `Option.None`; a task that finishes just before the deadline can still give `Option.None`, because the deadline is checked when `benitoite` next switches tasks. Operations that wait, such as reading a file, an HTTP request, or `Clock.sleep`, let other tasks run.

```benitoite
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write, State
  bind counter <- Reference.new(0)
  bind squares <- with group = TaskGroup.open() do
    bind tasks <- List.map(xs: [1, 2, 3], f: lambda(value)
      return TaskGroup.spawn(group: group, action: lambda()
        Reference.set(reference: counter, value: Reference.get(counter) + 1)
        return value * value
      end lambda)
    end lambda)
    List.map(xs: tasks, f: lambda(value) return Task.await(value))
  end with
  Console.writeLine("${String.join(xs: List.map(xs: squares, f: lambda(value) return Integer.toString(value)), separator: " ")} after ${Reference.get(counter)} tasks")
  Console.writeLine(String.join(xs: List.map(xs: Task.all([lambda() return "a", lambda() return "b"]), f: lambda(value) return value), separator: ""))
end function
```

```output
1 4 9 after 3 tasks
ab
```

When a task stops with a runtime error, the program stops. When the program is interrupted, all tasks are cancelled and resources are released.

## 16. Tests

A test is a function with the attribute `@test("description")`, no parameters, and the return type `Unit` or `Result[Unit, String]`. Check values with `Assert.equal(actual: actual, expected: expected)` and `Assert.isTrue(condition: condition, message: message)`, which need the effect `Assert.Check`. A failed check stops that test; returning `Result.Error(message)` also fails it. Each test runs on its own, so a failure or a runtime error in one test does not stop the others.

Only tests declared in a selected entry file are run; tests in its imported modules are not added. A directly named file uses its parent directory as the import root. Files discovered under a named directory use that directory as their shared root, with nested package roots excluded. Repeated explicit paths remain separate entries. Inspection with `test --check` uses the same rules.

```benitoite test
import Benitoite.Unofficial.IO.File

function countWords(path: String) -> Result[Integer, String] uses File.Read
  bind text <- try File.readText(path) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
  return Result.Ok(List.length(List.filter(xs: String.split(s: text, separator: " "), p: lambda(value) return value <> "")))
end function

@test("countWords counts words separated by spaces")
function countWordsCounts() -> Unit uses Assert.Check, File.Read
  bind result <- handle
    countWords("notes.txt")
  with
    case File.readText(path) ->
      Assert.equal(actual: path, expected: "notes.txt")
      resume(Result.Ok("one two  three"))
  end handle
  Assert.equal(actual: result, expected: Result.Ok(3))
end function
```

The handler replaces `File.readText`, so the test reads no file. The test still lists `File.Read`, because the handler handles only `File.readText`, one of the operations of `File.Read`, and an effect is removed only when all its operations are handled.

Run tests with `benitoite test`. For a file `t.bnt` with one passing test and one test that checks `Assert.equal(actual: double(2), expected: 5)`, the report is:

```sh
benitoite test t.bnt
```

```text
test t.bnt: "double doubles" ... ok
test t.bnt: "fails" ... FAILED

failures:

---- t.bnt: "fails" ----
assertion failed: Assert.equal
  left:  4
  right: 5
  --> t.bnt:12:3
   = note: call trace (innermost first):
             fails
   = note: functions left by tail calls are not shown

test result: FAILED. 1 passed; 1 failed
```

In reports of failed `Assert.equal` and `Assert.notEqual` checks, `left` and `right` each contain at most 4 KiB (4,096 bytes), including any final `…` (U+2026). A longer rendering is cut at the last character boundary within 4,093 bytes and ends with `…`; the remaining value is not traversed. The cut may fall inside an escape sequence such as `\u{202e}`. Text and JSON Lines reports use the same rendered strings.

Checks directly in generic helper bodies recover constructor names from the direct caller's type arguments, including a tail call from a caller with concrete types. Recovery stops after a tail call, even if an outer call of the same function is still running. Checks inside lambda bodies or handler bodies and clauses use the types with which the enclosing function is used in the program, rather than guessing which call created them. Checks inside implementation methods do not recover types from callers.

When a generic helper calls another helper through a tail call, the caller's type arguments are no longer available from that call. In this case, or when a generic function is passed as a value, the report uses a type only if the types at every use of the function can be determined and the shapes of both compared values identify a unique type. A recursive generic helper can also leave the type unknown.

At positions where the type remains unknown, constructors appear as `<constructor #n of an unknown type>`, where `n` is their zero-based position in the type declaration. A check with a concrete compared type renders constructors by name; known parts of a type, such as `Option` in `Option[T]`, retain their names even when `T` cannot be recovered.

A file with check errors is not run: its diagnostics go to standard error, and, without `--allow-effects`, the tests of the other files still run. `benitoite check` reports an error for a file without `main`. To inspect test files without executing them, use `benitoite test --check <path>...`; success writes nothing to standard output, and diagnostics use the selected format on standard error. Add `--report=json` for an [inspection report](#inspection-reports), which includes the selected test contracts and does not produce test result or summary lines.

With `--diagnostics=json`, executing `test` writes one JSON object per line to standard output: one with `"kind": "test"` per test, with the fields `file`, `name`, `function`, `location`, `outcome` (`"passed"` or `"failed"`), `failure`, `stdout`, and `stderr`, and a last one with `"kind": "testSummary"` and the counts `passed`, `failed`, and `filesNotRun`, and `interrupted`. A `failure` has a `reason` and a `message`. The reason is `"assert"` (a failed check, with `primary`, `trace`, and for `Assert.equal` and `Assert.notEqual` the values `left` and `right`), `"error"` (the test returned `Result.Error`), `"runtime"` (a runtime error, with the fields of a runtime error report), or `"exit"` (the test called `Process.exit` or stopped with `or die`, with `exitCode`; `or die` also includes its diagnostic object in `die`). Failures with the reasons `"assert"`, `"runtime"`, and `"exit"` also have `notes`, an array of strings that includes failures to release resources while stopping. Check diagnostics go to standard error.

With `--allow-effects`, all entries must finish preparation before any test starts. A check error, an insufficient effect set, or a compilation limit rejects the entire run with status 2. When discovery has finished, the JSON output contains no `kind: "test"` lines and only a summary such as:

```json
{"kind":"testSummary","passed":0,"failed":0,"filesNotRun":2,"interrupted":false}
```

Here two entries were selected and neither started. `filesNotRun` counts all entries skipped by the rejection, including entries with no tests and repeated explicit paths, rather than only entries with errors. Text summaries use `; 2 files not run` and report `FAILED`. If preparation ends with an observed interruption or internal error and the selected entries are known, the summary uses the same skipped count, with status 130 and `interrupted: true` for interruption, or status 3 for an internal error. Discovery failures, usage errors, and outer failures that cannot establish the targets produce no summary. A successful empty selection can return 0 passed, 0 failed, and `filesNotRun: 0`. A reader must check the exit status, summary presence, `filesNotRun`, and `interrupted`, not just `passed` and `failed`.

The exit status of executing `test` is 0 when all tests pass, 1 when a test fails, 2 for check errors, effect-limit rejection, compilation limits, unreadable files, and usage errors, 3 for an internal error, and 130 when interrupted. When several apply, the first in the order 130, 3, 2, 1 is used. Output failures exit with 1. Non-executing `test --check` uses the [inspection statuses](#inspection-reports), with or without a JSON report.

### Documentation examples

Use `benitoite test --doc <path>...` to include the selected entry files' `///` and `//!` examples. Ordinary tests run first within each entry, followed by examples in source order. Imported modules and embedded standard-library docs are not recursively collected. Selection, directory roots, package boundaries, and explicit duplicates follow ordinary test selection.

Each example is an independent module. Write its imports, declarations, `main` or `@test`, and `uses` explicitly. The entry's language/dependency environment and import root are inherited; its imports and private declarations are not. Import an ordinary module to test its public API, including the boundaries of its opaque types. A source that contains `main` cannot be imported by its own examples (E0320); use a self-contained example or an importable library module. Diagnostics point back into the original comments.

| Fence info | Behavior |
|---|---|
| `benitoite test` | Check and run the example's `@test` functions, with ordinary Assert behavior. |
| `benitoite check` | Check types and effects without executing functions. |
| `benitoite error` | Require static rejection and a following `diagnostic` fence. Each nonempty expected line must occur in the diagnostics; at least one line must be a recognized E code. |
| `benitoite` | Check and run `main`; require a following `output` fence with exact UTF-8 stdout, including the final newline. An optional `stderr` fence is exact too; omission requires empty stderr. |

Unmarked and `text` fences are ignored. Unsupported Benitoite marks, missing expectations, and unclosed fences are E0260. Comment examples do not support files blocks, hidden lines, prompts, or nonzero exit expectations. Ordinary `test` does not parse these examples for execution.

All entries and executable examples are prepared before any execution, including any `--allow-effects` comparison. The permitted set covers ordinary tests and test/run examples only; check/error examples add no execution permissions. Each execution gets fresh heap, task, and resource state, empty stdin, and captured stdout/stderr. Static effect limits do not provide OS isolation.

`test --doc --check` checks all four modes but runs no tests or main functions and does not measure output. Add `--report=json` to get `testCheckReport` version 2. Version 2 retains ordinary Target.tests and adds `docExamples` and `ignoredDocBlocks`. Each example has `id` (path:line:doc:index), `mode`, original `location`, virtual `sourceId`, `status`, `complete`, `effects`, `tests`, `expectedDiagnosticCodes`, and `observedDiagnostics`. Unknown arrays/effects are null; successful empty values are empty arrays. Expected rejection is a successful example, stored only in observedDiagnostics. Unexpected rejection or a diagnostic expectation mismatch makes the target and report incomplete, with checkError and exit 2. Source sets include original comments and the virtual input; diagnosticTargets identifies example diagnostics with docExampleId.

Execution with `--doc --diagnostics=json` uses `testResults` version 2: `docExample` lines carry id/mode/location/outcome/stdout/stderr/failure/tests, followed by a `docSummary` with discovered test/run/check/error counts and ignoredBlocks, then the final `testSummary`. The final passed/failed counts combine ordinary test functions and completed examples, counting an example containing multiple tests once. A diagnostic or output mismatch fails that example with exit 1 and later examples continue. No examples is a valid zero-example success.

Query `formats.testCheckReport` and `formats.testResults` for `[1,2]` support. Calls without `--doc` keep version 1, including its original JSON Lines; a version 1 consumer must omit `--doc`. JSON Lines gain no schemaVersion or initial version record. `--check` emits no execution result or summary lines, and existing option conflicts remain errors.

### Pure property trials

Import `Benitoite.Unofficial.Test.Property` for pure generators, shrinkers, and
bounded property trials. These are ordinary library functions: one `@test`
calls `Property.check`, matches its result, and returns a formatted String error.
`test --check` only inspects types and effects; it runs no generators or properties.

```benitoite test
import Benitoite.Unofficial.Test.Property

@test("integer addition agrees with multiplication")
function addition() -> Result[Unit, String]
  bind gen <- try Property.integer(low: -100, high: 100)
  bind config <- Property.Config(seed: 17, trials: 100, size: 8, maxShrinks: 100, maxShrinkWork: 10000)
  bind result <- Property.check(config: config, gen: gen, shrinker: Property.shrinkInteger(), property: lambda(value)
    return if value + value = value * 2 then Result.Ok(()) else Result.Error("addition disagrees") end if
  end lambda)
  return match result with
    case Result.Ok(_) -> Result.Ok(())
    case Result.Error(failure) -> Result.Error(Property.formatFailure(failure: failure, show: lambda(value) return Integer.toString(value) end lambda))
  end match
end function
```

`Gen[T]` is a public record with
`run: function(generator: Random.Generator, size: Integer) -> Pair[T, Random.Generator]`;
`Shrinker[T]` has `candidates: function(value: T) -> ShrinkStep[T]`. Import
`Benitoite.Unofficial.IO.Random` when writing a generator by hand. Pass each returned
random state to the next draw. Both callbacks and the property must be pure;
Assert, IO, typed Fail, and exit cannot run inside them. Runtime errors and
interruptions propagate normally, without becoming counterexamples.

`Config` allows any Integer seed, trials from 1 to 10000, size from 0 to 10000,
maxShrinks from 0 to 100000, and maxShrinkWork from 0 to 1000000, all inclusive.
Every Config must supply all five fields; 10000 is the suggested initial
maxShrinkWork for small examples, pending final performance measurements. Invalid settings return
`CheckFailure.InvalidConfig(String)` before calling any callback. Each trial
gets the same size. A direct `Gen.run` call uses its stored function's size
contract; built-in string/list/map generators require size in 0..10000.

Generators include `constant(value)`, `map(gen, f)`, `both(left, right)`,
`integer(low, high)`, `boolean()`, `float()`, `string()`, `list(element)`,
`option(element)`, and `stringMap(value)`. Only integer returns a Result:
reversed bounds are an error, equal bounds do not advance random state, and
both endpoints are included even across the entire Integer range. Integer draws
are deliberately biased toward zero and endpoints, without a uniformity promise.
Float draws are finite, in [-1, 1], with explicit zero and ±1 branches.
Strings use valid Unicode scalars. Strings and lists have length 0..size;
stringMap makes 0..size key/value attempts and keeps the first value for a duplicate
key without retrying. Nested generators receive the same size, so this is not an
absolute total allocation bound. Option chooses None with probability 1/4.

`shrinkInteger`, `shrinkFloat`, `shrinkBoolean`, and `shrinkString` take no arguments.
`shrinkList(element)`, `shrinkOption(element)`, and `shrinkStringMap(value)` take an
element shrinker and require equality on the element type to remove unchanged
and duplicate candidates. Integer candidates start with zero and successive
halves toward zero, without overflowing on the minimum Integer. Float candidates
are zero and a finite half. Strings/lists try empty, contiguous deletions with
halving widths, then one element at a time. Maps delete keys in key order before
shrinking values in key order. Option tries None before shrinking its content.
A mapped Gen needs a separately supplied Shrinker; no inverse is inferred.
Handwritten Gen, Shrinker, and check need no equality constraint and may handle
function values.

`ShrinkStep[T]` represents one pure step using `Done`,
`Yield(T, function() -> ShrinkStep[T])`, or
`Skip(function() -> ShrinkStep[T])`. Call a stored continuation only when you
want to advance. `mapSteps[A, B](steps: ShrinkStep[A],
f: function(value: A) -> B) -> ShrinkStep[B]` transforms a yielded value,
preserves Skip, and defers the continuation. `appendSteps[T](left: ShrinkStep[T],
right: function() -> ShrinkStep[T]) -> ShrinkStep[T]` keeps the left sequence's
values and Skips. When left is Done, it returns `Skip(right)`; right is called
only when that Skip is advanced. Neither helper requires equality, and neither
traverses the whole sequence before returning.

Built-in shrinkers use steps for candidate generation and deduplication.
Each comparison against the original or one previously accepted candidate is a
separate step; intermediate comparisons return Skip. The last comparison may
return Yield. They preserve equality and first-occurrence order. Neither the
public entry point nor element shrinkers collect all candidates into a List.

The first property `Result.Error` starts shrinking. Passing candidates advance
the current continuation; a failing candidate updates the input and message and
restarts the candidate sequence. Every candidate property call counts as one
shrink and one work unit. The initial `candidates(value)` call and each
continuation call also cost one work unit, counted immediately before calling.
Generating a candidate, comparing once, advancing internal state, or obtaining
Done is one step. Returning Skip or Yield after a comparison adds no extra unit.
Ordinary trials and the initial failure do not consume the shrinking budgets.
Both counters accumulate across restarts, including repeated or cyclic candidates.

If either budget is zero, the shrinker is never called. Once either budget is
exhausted, no further generation, comparison, or property call starts. A known
Done completes with `limitReached=false`, even exactly at the limit; an unknown
continuation gives true without calling it just to find out. An untried Yield
is never adopted as a failing input. Budgets count calls, not execution time or
allocation inside a callback or structural comparison. Keep container size small;
these operations can still be expensive, and user callbacks may not terminate.

`CheckFailure.Falsified(Counterexample[T])` carries `config`, the first failing
1-based `trial`, `original`, `reduced`, `originalMessage`, `message`, `shrinks`,
`shrinkWork`, `limitReached`, and `libraryVersion` (currently `2.0.0`). The reduced input still
fails with its recorded message; it need not be the smallest counterexample.
`formatFailure(failure, show)` includes these budgets and replay data, plus concrete
original/reduced inputs using `show: function(value: T) -> String`.
Use the same seed, config, library rules, property, and handwritten callbacks to
replay. This does not extend Random.fromSeed's cross-version contract to changed
Property rules. The same seed alone does not reproduce an old counterexample.
Save libraryVersion, GENERATOR_VERSION for generated code, the full config,
handwritten function sources, and the concrete counterexample. A lossy show function cannot guarantee full reconstruction;
keep important concrete failures as fixed examples. For record generator/shrinker
code generation, see [Record generators and shrinkers](#record-generators-and-shrinkers).

## 17. Formatting

`benitoite fmt` rewrites files in the standard layout. It changes only whitespace: spaces within lines, indentation, blank lines, and trailing spaces. It keeps your line breaks and comments, does not add or remove tokens, and has no settings. `fmt` checks only the syntax, so a file with type errors can be formatted. A file with lexical or syntax errors (codes `E01nn` and `E02nn`) is left unchanged and its diagnostics are reported; the other files are still formatted. Other errors found while reading the file, such as a wrong attribute, do not stop formatting.

`fmt --check` rewrites nothing and lists the files that would change on standard error. `fmt` writes nothing to standard output. A file is replaced only after the new content is written completely, so an interrupted `fmt` does not leave a broken file. The new content is first written to a temporary file in the same directory that only the owner can read.

`fmt` does not replace a file whose owner has no write permission (such as mode `0444`), a file with more than one hard link, or a file owned by another user. It reports `E0125` with the reason and leaves the file unchanged. To format such a file, make it writable for its owner, remove the other hard links, or run `fmt` as the owner. `fmt --check` checks these files as usual. `fmt` reads only regular files.

The exit status of `fmt` is 0 on success, 1 when `--check` finds a file that would change, 2 for syntax errors, files that cannot be read or written, and usage errors, and 3 for an internal error.

## 18. Diagnostics

A diagnostic has a code: `E` for errors, `W` for warnings, and `L` for limits of `benitoite` (reported by `run` and `test` only, so a script that passes `check` can still end `run` with status 2). The text form shows the code, the place in the source, and often `= help:` with a suggested fix:

```benitoite error
function main() -> Unit
  let total = 1 + 2
end function
```

```diagnostic
error[E0230]: `let` is not used to bind names
   = help: write `bind total <- 1 + 2`
```

Warnings are reported by `check`, `run`, and `test` without failing them, unless `--deny-warnings` is given.

With `--diagnostics=json`, each diagnostic is one JSON object on its own line of standard error, with the fields `kind`, `severity`, `code`, `message`, `primary`, `secondary`, `notes`, and `helps`. `primary` is the main place (`null` when there is none), with `file`, `start`, `end` (each with `line`, `column`, and `offset`), and `label`. Each element of `helps` is an object with a `message` and an array `edits` of replacements; each replacement has `file`, `start`, `end`, and the `replacement` text. A help without a mechanical fix has an empty `edits`.

An `or die` report has `kind: "die"`, `severity: "error"`, and `code: null`, with the source location and notes containing the rendered cause and optional user message; it ends a run with status 1. It is distinct from a runtime error. Usage errors normally remain text, even with `--diagnostics=json`. The [inspection report](#inspection-reports) modes put diagnostics in their `diagnostics` array instead of standard error; only their `usageError` diagnostics use the combination `kind: "check"`, `code: null`.

Tell diagnostics apart by `code` and the JSON fields, not by the message: messages and the contents of helps may change even in patch versions. A code that has been removed is never reused with another meaning.

For E0506, an entry must handle its declared user effects. The standard `Failure.Fail[E]` also has a conversion to a value:

```benitoite error
import Benitoite.Unofficial.Failure

function main() -> Unit uses Failure.Fail[String]
  return Failure.raise("bad")
end function
```

```diagnostic
error[E0506]
handle `Failure.Fail` with `handle ... with` inside `main`
or convert the failure with Failure.toResult inside `main`
```

Import `Benitoite.Unofficial.Failure` and catch the failure with `Failure.toResult` inside `main` or the `@test` function. Remove the handled Fail from that entry's `uses`; keep any other effects, such as `Console.Write` below. The failure now becomes `Result.Error`, so the entry passes the checks and can run:

```benitoite
import Benitoite.Unofficial.Failure
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  bind result: Result[Unit, String] <- Failure.toResult(body: lambda()
    return Failure.raise("bad")
  end lambda)
  match result with
    case Result.Ok(_) -> return ()
    case Result.Error(message) -> Console.writeLine("handled: ${message}")
  end match
end function
```

```output
handled: bad
```

`Result.andThen`/`flatMap` chains existing Result values; it does not catch Fail. The conversion help is specific to the standard Fail. Other user effects, such as Log or a user-defined effect named Fail, need their own handler.

Width-specific integer helpers also report W0401 for a constant zero divisor, even with an unknown dividend, and W0402 for constant overflow. Signed minimum absolute/floorDivide(minimum, -1) warn; floorModulo(minimum, -1) = 0 does not. These constant-evaluation warnings remain separate from the local analysis below. Declaration-derived constraints suppress duplicate downstream errors while independent errors remain; distinct same-named types include their module in diagnostics.

### Local interval warnings

Local interval analysis tracks inclusive integer bounds through `bind`, `shadow`, comparisons with constants, `if`, short-circuiting `and`/`or`, and `match` guards. It covers `Integer8`, `Integer16`, `Integer32`, `Integer64`, `UnsignedInteger16`, `UnsignedInteger32`, and `UnsignedInteger64`, including their aliases. Integer64 patterns can use literals and ranges; the other six types still require bindings or wildcards with guards. The analysis adds no range annotations or changes to the type and effect rules.

| Code | Condition found by local analysis |
|---|---|
| W0401 | The divisor of `div` or `mod` has the single-value interval `[0,0]`. |
| W0402 | The nonempty mathematical result interval is wholly outside the type's range for addition, subtraction, signed negation, or multiplication with a single-value interval on at least one side. |
| W0404 | The nonempty interval for the direct shift-count argument `n` is wholly outside `[0,width−1]`, and every argument has a normal value. |

W0404 applies to direct calls to the standard `shiftLeft` and `shiftRight` functions on all integer types, including `Byte`/`UnsignedInteger8`, and `shiftRightUnsigned` on signed integers. Aliases and import aliases of the same standard declaration are recognized. Calls through function values, holes, pipes, and user functions with the same name are outside this recognition. Bits discarded by a left shift do not count as overflow. Effect operations and HTTP record fields are outside W0404: a language handler can replace an operation's default behavior.

These warnings describe failure only **if execution reaches the operation or call and every operand or argument evaluates successfully**. They do not establish that the program reaches that point or fails as a whole. Local analysis adds no warning for a parent operation when a child has no normal value. Notes show the inferred interval, the allowed range where applicable, and this condition; up to eight contributing bindings or comparisons appear as secondary locations. An existing constant warning takes precedence when both analyses find the same failure, and no automatic numeric replacement is proposed.

The analysis does not track correlations between variables or propagate intervals between functions. General multiplication and the result intervals of division and remainder become unknown; Byte arithmetic remains a type error. A result interval partly overlapping the type's range, or a divisor interval containing both zero and other values, does not produce a new interval warning. Unknown normal integer values use the type's full range and are distinct from having no normal value. Function, lambda, lazy, and handler-clause bodies start without facts from callers or captures. Independently analyzed children of unsupported expressions also discard outside facts, while retaining facts found inside the child.

Each body has limits of 100,000 analysis operations and 100,000 simultaneously held items; one check has limits of 1,000,000 for each. Unsupported forms and exhausted budgets add no check error, and runtime checks remain in place. Already collected warnings remain available. The harness should explain [coverage](#interval-analysis-coverage) and warnings separately, and review additional warnings when using `--deny-warnings`.

The formal guarantee concerns normal-value membership and conditional failure at warning locations in an **evaluation relation for the target fragment**. Agreement with the compiler, standard-library source, and VM is checked on selected finite inputs; some results, such as returned intervals, are not compared. This is not a proof for all programs. The project's formal-semantics design document records the trusted rules and comparison limits. No warning-free result is a proof that execution succeeds.

### Calls, function contracts, and lambdas

| Code | Meaning and correction |
|---|---|
| `E0254` | A lambda without `end lambda` crosses a physical line. Put the body after the header line and add `end lambda` for a multiline body. |
| `E0256` | Directly nested lambdas need parentheses around the inner lambda when either omits `end lambda`. |
| `E0257` | A function-type parameter has no name. Write each parameter as `name: Type`, using the expected contract's names. |
| `E0449` | A function with two or more parameters requires named arguments. Use the declared names while preserving expression order. |
| `E0450` | A call mixes named and positional arguments. Use one form consistently. |
| `E0451` | A label does not name a parameter. Read the available names in declaration order. |
| `E0452` | A parameter is supplied more than once, including a pipe's implicit first argument. Supply it once. |
| `E0453` | Named arguments omit required parameters. Supply the missing names listed by the diagnostic. |
| `E0454` | Function parameter names or their order differ from the expected contract, including in an implementation method. Match the contract or use a wrapper with the required names. |
| `E0455` | A function's parameter names and order cannot be determined. Add a named function-type annotation. Call-label order does not establish a contract. |
| `E0456` | A direct data constructor call uses labels. Use positional fields, or bind the constructor to a function value and use that value's parameter names. |

`E0402` reports positional argument-count errors, including direct constructor calls. `E0453` reports missing named arguments at the call site and lists their names. Apply suggested edits after checking the target declaration; reordering effectful expressions can change the program's behavior.

The meaning of every code is listed in the bundled Agent Skill (`references/diagnostics.md`, installed by `benitoite skill install`).

## 19. The standard library

Modules in the prelude need no import. The others are imported with the name in the table. The full list of functions of each module is in the bundled Agent Skill (`references/stdlib/`).

| Module | Import | Contents |
|---|---|---|
| `Integer`, `Float`, `Decimal`, `RoundingMode`, `Byte`, `Character`, `String`, `Boolean`, all numeric widths and aliases in [section 4](#numeric-type-names-and-suffixes) | prelude | Functions on the basic types |
| `List`, `Map`, `Set` | prelude | Persistent collections; maps and sets are ordered by key |
| `Option`, `Result`, `Pair`, `Triple` | prelude | Optional values, results, and tuples |
| `Bytes`, `ByteOrder` | prelude | Immutable byte sequences |
| `IOError`, `IOErrorKind`, `NetworkError`, `NetworkErrorKind` | prelude | Failures of IO and network operations |
| `Reference`, `Lazy`, `Task`, `TaskGroup`, `State` | prelude | Mutable cells, explicit laziness, tasks, and the effect `State` |
| `Log`, `SourceLocation` | prelude | Structured logging and explicit call-site locations |
| `Assert` | prelude | Checks in tests |
| `IO` | prelude | The effect `IO.All` |
| `StringBuilder` | `import Benitoite.StringBuilder` | Dedicated local string construction; dedicated operations add no State |
| `ListBuilder`, `BytesBuilder` | Import each module explicitly | Dedicated local list/byte construction; dedicated operations add no State |
| `Trait` | `import Benitoite.Trait` | Standard type classes |
| `IO.Console` | `import Benitoite.Unofficial.IO.Console` | Standard input and output |
| `IO.File` | `import Benitoite.Unofficial.IO.File` | Files and directories |
| `IO.Process` | `import Benitoite.Unofficial.IO.Process` | Arguments, environment, external commands, exit |
| `IO.Clock` | `import Benitoite.Unofficial.IO.Clock` | The clock and waiting |
| `IO.Random` | `import Benitoite.Unofficial.IO.Random` | Random numbers |
| `Time` | `import Benitoite.Unofficial.Time` | Points in time and calendar dates |
| `Path` | `import Benitoite.Unofficial.Path` | Joining and splitting paths |
| `Json` | `import Benitoite.Unofficial.Json` | JSON |
| `Failure` | `import Benitoite.Unofficial.Failure` | Typed failures and Result conversions |
| `Test.Property` | `import Benitoite.Unofficial.Test.Property` | Pure generators, shrinkers, and property trials |
| `Json.Codec` | `import Benitoite.Unofficial.Json.Codec` | Pure Result-based JSON conversion |
| `Csv` | `import Benitoite.Unofficial.Csv` | CSV (RFC 4180) |
| `Scope` | `import Benitoite.Unofficial.Scope` | Checked hosts, absolute paths, and inclusive port ranges, retaining their conditions |
| `Range` | `import Benitoite.Unofficial.Range` | Checked Integer ranges, list lengths and indices, retaining the validated values |
| `NonEmptyList` | `import Benitoite.Unofficial.NonEmptyList` | Checked nonempty lists and direct head/tail/map |
| `Regex` | `import Benitoite.Unofficial.Regex` | Regular expressions; finding one match takes time proportional to the input length times the pattern size, and finding all matches can take time proportional to the square of the input length |
| `Encoding` | `import Benitoite.Unofficial.Encoding` | Base64 |
| `Hash` | `import Benitoite.Unofficial.Hash` | SHA-256 hash values of bytes |
| `Network.Http` | `import Benitoite.Unofficial.Network.Http` | HTTP/1.1 servers without TLS, and clients for `http` and `https` |

### Parameter names in library calls

Read parameter names from the declarations in the [standard library reference](../../crates/benitoite-cli/skill/references/stdlib/index.md). For example, `List.map` takes outer arguments `xs, f`; its `f` argument has the contract `function(value: T) -> U uses E`. These are separate sets of names: write `List.map(xs: items, f: lambda(value) return value * 2)`.

Common callback contracts are:

| Functions | Callback parameter names, in order |
|---|---|
| `List.map`, `List.filter`, `List.forEach`, `Set.map`, `Set.filter`, `Set.forEach`, `Option.map`, `Result.map` | `value` |
| `List.fold`, `Set.fold` | `acc, value` |
| `Map.map`, `Map.filter`, `Map.forEach` | `key, value` |
| `Map.fold` | `acc, key, value` |
| `Result.mapError` | `error` |
| `Trait.Functor.map` | `value` |
| `Trait.Foldable.fold` | `acc, value` |

Keep these names even for unused parameters. When passing a function with different parameter names, use the wrappers described in [Function contracts and callbacks](#function-contracts-and-callbacks).

### IO and network behavior

A few behaviors worth knowing:

- After a write to a `File.Writer` fails, including a write that flushes the buffer, the writer discards the buffered data and keeps the error. Later `File.write`, `File.writeLine`, and `File.writeChunk` return the same error without writing anything. `File.closeWriter` closes without writing and returns the same message with `IOErrorKind.Other`. Leaving a `with` block that holds the writer is a release failure (a runtime error), even if you handled the write error. To handle the release error, call `File.closeWriter` at the end of the block and check its result. Stop writing at the first error and open the file again to retry.
- `Process.run` and `Process.shell` wait until the command's standard output and standard error are closed. If the command starts a background process that keeps either output open, they do not return after the command exits; wrap the call in `Task.withTimeout` to limit the wait. A timeout does not stop the started processes.
- Relative file paths are resolved against the working directory. Use `Process.scriptDirectory()` for files next to the script.
- `Process.run` starts a program with a list of arguments, without a shell. A non-zero exit code is not an error; read it from the result. When the command does not read all of the `input` you gave it (as `head` does), that is not an error either.
- `Process.shell` runs a command line with `/bin/sh -c`. Write only POSIX sh.
- `Process.run` and `Process.runAttached` reject explicitly supplied `Command.environment` names starting with `DYLD_` or `LD_`, comparing ASCII letters without regard to case. This includes `LD_RUN_PATH` used by build tools, lowercase spellings, empty values, and resetting a variable to its inherited value. They return `Result.Error` with `IOErrorKind.InvalidInput` before starting a child or arranging its pipes. Existing invalid-input checks (including NUL, empty names, and `=` in names) take precedence. The message names the first forbidden variable in lexical order of the original names and does not expose its value.
- This environment rule always applies, on every OS, but leaves inherited variables unchanged; `Process.shell` continues to inherit them too. Allowing `Process.Run` permits commands such as `env` or a shell to set variables themselves. The rule does not control the initial environment, `PATH`, command-specific settings, grandchildren, or all Windows DLL search behavior. It is not a sandbox; the harness and OS must enforce isolation.
- `Http.respond` accepts statuses from 200 to 599; any other status, including the `1xx` statuses, is a runtime error. `benitoite` sets `content-length` and `connection: close` and drops your `content-length`, `connection`, `transfer-encoding`, `trailer`, `keep-alive`, `proxy-connection`, `te`, and `upgrade` headers, as well as any headers named in any of your `connection` values. Names are compared without regard to case; `connection` values are split at commas, surrounding spaces and tabs are removed, and empty elements are skipped. It sends no body for responses to `HEAD` requests, for the statuses 204, 205, and 304, and for `2xx` responses to `CONNECT` requests; a body given in these cases is dropped.
- The HTTP server accepts targets beginning with `/` (including `//a`), absolute targets beginning with `http://` or `https://` (case-insensitive), `*` for uppercase `OPTIONS` only, and authority targets for uppercase `CONNECT` only. A `CONNECT` target must consist of a non-empty host made of ASCII letters, digits, and `-._~!$&'()*+,;=:[]%`, followed by `:` and one or more ASCII digits with a value from 0 to 65535; other forms, including `/path` and absolute targets, are rejected for `CONNECT`. Other target forms, and any target containing a literal `"`, `<`, `>`, or a non-ASCII character, receive 400 without calling the handler. Percent-encode these characters. Literal `[`, `]`, `\`, `^`, `` ` ``, `{`, `|`, and `}` are accepted in paths and queries. A `%` that is not followed by two hexadecimal digits is accepted and kept as is.
- The HTTP server answers 400 to a request target containing `#` and does not pass it to the handler. Omit the fragment or encode a literal `#` as `%23`; the `path` keeps percent encoding. For an uppercase `OPTIONS` request, an absolute target with neither a path nor a query component (`OPTIONS http://host`) gives `path` `*` and an empty `query`; `OPTIONS http://host/`, `OPTIONS http://host?x=1`, and `OPTIONS http://host?` give `path` `/`. Other methods, such as `GET http://host` or `options http://host`, give `path` `/` for an empty absolute path.
- `Http.get` and `Http.send` accept only the standard methods (`GET`, `HEAD`, `POST`, `PUT`, `DELETE`, `CONNECT`, `OPTIONS`, `TRACE`, `PATCH`, in uppercase). Another method, or a non-empty body with `GET`, `HEAD`, or `CONNECT`, gives `NetworkErrorKind.InvalidInput` without sending anything. A host name that cannot be resolved gives `NetworkErrorKind.HostNotFound`.

Local interval analysis treats `Http.text`, `Http.html`, and `Http.json` as ordinary functions with unknown results. It does not infer `Response.status` facts from their returned records. It also does not track HTTP fields through explicit record construction, local storage, or updates. For example, this script passes `check` without W0404 even though the statuses are outside the default `Http.respond` range:

```benitoite check
import Benitoite.Unofficial.Network.Http
import Benitoite.Unofficial.Json

function main() -> Unit
  bind plain <- Http.text(status: 700, s: "example")
  bind _ <- Http.html(status: 700, s: "<p>example</p>")
  bind _ <- Http.json(status: 700, value: Json.Value.Null)
  bind _ <- Http.Response(status: 700, headers: [], body: Bytes.empty())
  bind _ <- Http.Response(..plain, status: 701)
end function
```

This example constructs values only; it sends no response. The default `Http.respond` implementation still checks the status at runtime. Absence of a warning does not validate a response or authorize a network operation.

This example reads a JSON file and sums the amounts per category:

```files
name: orders.json
[
  {"category": "book", "amount": 1200},
  {"category": "food", "amount": 300},
  {"category": "book", "amount": 800}
]
```

```benitoite
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.IO.Process
import Benitoite.Unofficial.Json

function amountOf(order: Json.Value) -> Option[Pair[String, Integer]]
  bind category <- try Option.andThen(o: Json.get(value: order, k: "category"), f: Json.asString) or return
  bind amount <- try Option.andThen(o: Json.get(value: order, k: "amount"), f: Json.asInteger) or return
  return Option.Some(Pair(category, amount))
end function

function main() -> Unit uses File.Read, Console.Write, Process.Exit
  bind text <- try File.readText("orders.json") or die
  bind parsed <- try Json.parse(text) or die
  bind orders <- try Option.okOr(o: Json.asArray(parsed), error: "orders.json is not an array") or die
  bind totals <- List.fold(xs: orders, initial: Map.empty(), f: lambda(acc, value)
    return match amountOf(value) with
      case Option.Some(Pair(category, amount)) ->
        Map.set(m: acc, k: category, value: Option.unwrapOr(o: Map.get(m: acc, k: category), fallback: 0) + amount)
      case Option.None -> acc
    end match
  end lambda)
  Map.forEach(m: totals, f: lambda(key, value)
    Console.writeLine("${key}: ${value}")
  end lambda)
  return ()
end function
```

```output
book: 2000
food: 300
```

### Function-local builders

Import `Benitoite.StringBuilder` and declare a builder with an annotated local bind and a direct `new()` call. A builder is a second-class value: it cannot be stored in an ordinary variable, returned from a function, or captured by a lambda or lazy expression. `StringBuilder` names its kind, not an ordinary type. Declaration and dedicated operations add no State; ordinary argument effects remain.

```benitoite
import Benitoite.StringBuilder

function main() -> Unit
  bind b: StringBuilder <- StringBuilder.new()
  StringBuilder.append(builder: b, text: "a")
  bind before <- StringBuilder.copy(b)
  StringBuilder.appendAll(texts: ["b", "c"], builder: b)
  bind after <- StringBuilder.copy(b)
  bind size <- StringBuilder.byteLength(b)
end function
```

```output
exit 0
```

`append` takes a String; `appendAll` takes a List[String] and adds its elements in order without a separator. Both return Unit. `copy` returns the current immutable String, and `byteLength` returns its UTF-8 byte count. In the example, `before` remains `"a"`, `after` is `"abc"`, and `size` is 3. Copy allocates an immutable snapshot of the current buffer. Later appends leave it unchanged. Repeated intermediate copies cost time and space proportional to their contents. Each ordinary argument is evaluated once in source order before the current contents are read. A size-limit failure during concatenation stops the run with the existing runtime error; the builder is never left partially updated.

Import `Benitoite.ListBuilder` or `Benitoite.BytesBuilder` explicitly to use the corresponding kind of second-class builder. Declare `bind xs: ListBuilder[T] <- ListBuilder.new()` with an explicit ordinary element type T, or `bind bs: BytesBuilder <- BytesBuilder.new()`. Each starts empty and dedicated operations add no State.

| Direct operation | ListBuilder[T] | BytesBuilder |
|---|---|---|
| `append(builder: b, value: value)` | Append one T | Append one Byte |
| `appendAll(builder: b, …)` | `values: List[T]` | `bytes: Bytes` |
| `copy(b)` | Immutable List[T] | Immutable Bytes |
| `length(b)` | Element count as Integer | Byte count as Integer |

Both append operations return Unit, evaluate each ordinary argument once before reading the current contents, and update only after successful size checks. Copy preserves the list or byte structure across later appends. A copied List[Reference[T]] still shares its element cells, so updating one of those cells is visible through the snapshot. These operations use the same restrictions below as StringBuilder; operation and target kinds must match.

```benitoite
import Benitoite.ListBuilder
import Benitoite.BytesBuilder

function main() -> Unit
  bind xs: ListBuilder[Integer] <- ListBuilder.new()
  ListBuilder.append(value: 1, builder: xs)
  bind before <- ListBuilder.copy(xs)
  ListBuilder.appendAll(builder: xs, values: [2, 3])
  bind bs: BytesBuilder <- BytesBuilder.new()
  BytesBuilder.append(builder: bs, value: 0xffu8)
  BytesBuilder.appendAll(bytes: Bytes.fromList([0x00u8]), builder: bs)
  bind bytes <- BytesBuilder.copy(bs)
end function
```
```output
exit 0
```

A builder cannot be returned, passed to an ordinary function, stored, compared, or interpolated (E0464). Its kind cannot be used in ordinary annotations, type arguments, data fields, or Failure.Fail arguments. Lambda, lazy, partial-application, and handler-clause boundaries reject references to outer builders (E0465). Partial application includes both the callee expression and fixed arguments. Bind a copy or length before creating the function value, or declare a new builder inside the boundary. Ordinary branches and handler bodies can use builders from their enclosing block. Guards, die messages, and lazy bodies still require purity; a builder declared inside a lazy body may be used there when its ordinary arguments are pure.

Operations require direct calls; function values, holes, and pipes are rejected (E0466). The declaration requires both the dedicated annotation and a matching direct new call (E0463). Import aliases referring to the same standard module are accepted. A final builder bind produces Unit. Build dynamic fragment lists before calling appendAll; a List.forEach callback cannot capture the builder. There is no clear, reserve, or finish operation. Existing uses State declarations remain valid; making an API pure is an explicit contract change. Reference operations, tasks, IO, and ordinary resource release retain their effects.

## 20. Compatibility

### Migrating to 0.0.14

Have the harness review the [0.0.14 migration guide](../../CHANGELOG.md#0014-yamagoe). Use a project directory when the script needs settings or dependencies. Review exhaustive `ScopeError` matches, named calls and function annotations for the affected `Range` functions, and user-defined type class implementations for `NonEmptyList`.

- If the expected function type requires a parameter named `value`, wrap the affected `Range` function. For `Range.value`, use `lambda(value: Range.CheckedInteger) return Range.value(value) end lambda`, or pass a helper function with a parameter named `value`.
- To preserve `NonEmptyList` in an invariant position, annotate the binding. For example, use `bind r: Reference[NonEmptyList.NonEmptyList[Integer]] <- Reference.new(value: xs)` or `bind s: Set[NonEmptyList.NonEmptyList[Integer]] <- Set.fromList(xs: [xs])`.
- If a partial application of `Property.integer` fixes one bound, use a lambda with an annotated parameter even when a pipe applies it immediately. For example, bind `lambda(limit: Integer) return Property.integer(low: 0, high: limit) end lambda` to `f`, then call `f(limit: high)`.
- A host pattern that names only IPv4-mapped IPv6 addresses emits W0405 and fails checking with `--deny-warnings`. Rewrite it in IPv4 form.

After reviewing source and dependencies, update their `language` declarations to `0.0.14`, run `benitoite package update` at the project root, and review the new content hashes and effect records. For derive, use a fresh preview instead of reusing an old semantic hash or approval.

### Migrating to 0.0.12

Have the harness review the [0.0.12 migration guide](../../CHANGELOG.md#0012-yamagoe) before updating `language` and dependency hashes. Each WASM Store now limits live component handles to 100,000; guests must drop handles they no longer need, including across stateful calls. Review extended W0401/W0402 and new W0404 when using `--deny-warnings`. Runtime checks and failure handling remain necessary; missing warnings or full analysis coverage do not prove success. Update strict inspection-report readers to allow `intervalAnalysis` on the report and each target while preserving the existing acceptance checks.

JSON/Property derive targets with file-level `uses` are refused before writing artifacts. Use individual effect declarations or move the type and target to a pure model module; follow the derive tool's relocation and recovery procedure for existing regions. Generator and record versions remain unchanged, but old preview hashes cannot approve new inputs. Rebuild the executable and reinstall its embedded Skill together. After reviewing source and dependencies, set `language "0.0.12"` and run `benitoite package update`.

### Migrating to 0.0.11

Read the [0.0.11 migration guide](../../CHANGELOG.md#0011-yamagoe) before updating `language` and dependency hashes. Rebuild the executable and reinstall its embedded Skill together. Derive inventory 3 and generator 3.1.0 require a fresh preview with original body/hash verification and a newly reviewed apply hash. try-actions inventory/manifest 2 require regenerated, reviewed candidates; unknown effective contracts and unmapped file declarations remain held. Review package update's Log records and effect additions/removals, including unchanged sources with individual Log declarations. Only then update language declarations to 0.0.11 and dependency hashes.

File-level `uses` adds to every top-level function's contract, even if unused. Inspect the merged bound through the harness before execution; move pure callbacks to a file without that declaration. New static interpolation formats and display-width functions are described in [Strings](#strings).

### Migrating to 0.0.10

Read the [0.0.10 migration guide](../../CHANGELOG.md#0010-yamagoe) before updating `language` and dependency hashes. Rename identifiers spelled block, review catch-alls after full-domain Integer ranges, and check new prelude names Log/SourceLocation. Local builders no longer add State; explicitly review any public effect contract you make pure, and account for the cost of physical copies. Declare Log independently of IO.All and include it in accepted effect sets when it remains in the declared bound. Width-specific numeric warnings can now fail --deny-warnings.

Development derive uses inventory 2, configuration 1, and generator/manifest/receipt/record version 3 (`3.0.0-syntax-batch4`); Property.libraryVersion stays 2.0.0. Finish pending old recovery with the saved old tool. Verify old protected bodies against their record, then make and review a new preview and its exact manifest hash before apply/check. Never approve changed dependency hashes automatically. See [derive migration](../../tools/derive/README.md#markers-records-and-review-artifacts). The retired named-argument migrator is not kept in the public repository. Rebuild and reinstall the Skill from the matching executable.

### Migrating to 0.0.9

See the [0.0.9 migration guide](../../CHANGELOG.md#009-yamagoe) for Regex/Scope constant rejection, Range errors, opaque boundaries, builder restrictions, documentation report versions, and the combined inventory/generation/Property transition. Review source and dependencies before updating language declarations and hashes; rebuild and reinstall the matching Skill.

### Version policy

While the major version is 0:

- A minor version (`0.1.0` to `0.2.0`) may change the language, the standard library, the command line, and diagnostics in incompatible ways. Each incompatible change is listed in the [CHANGELOG](../../CHANGELOG.md) with how to migrate.
- A patch version (`0.1.0` to `0.1.1`) only fixes bugs, that is, behavior of `benitoite` that differs from its specification. It does not change the language, the standard library (including unofficial modules), the command line, diagnostic codes, or the JSON formats. Messages and suggested fixes in diagnostics may change.
- Moving an unofficial module into the standard library changes its import name, and happens only in a minor version.
- The bundled Agent Skill describes only the version of `benitoite` it comes with. Run `benitoite skill install` again after updating.

> Note: Releases `0.0.1` through `0.0.15` are source-only releases; no executables are provided. Executables will be provided from `0.1.0`, and until then any release may contain incompatible changes.

## 21. Experimental: packages and external functions

Packages and external functions are experimental. Their spelling may change as the syntax is revised. They follow the same [compatibility policy](#20-compatibility) as the rest of the language; experimental features have no exception to that policy.

### Local dependencies

A package is a directory with a `package.bnt` settings file and modules that other scripts can import. For example, create these two files under `packages/textkit`:

```files
name: packages/textkit/package.bnt
language "0.0.15"

package Textkit
  license "MIT"
end package
```

```files
name: packages/textkit/Slug.bnt
public function slug(text: String) -> String
  return String.toLowercase(String.replace(s: String.trim(text), old: " ", new: "-"))
end function
```

Declare the dependency before imports and declarations in the starting script:

```benitoite
// spec: 01-03 Importing dependency packages
language "0.0.15"

dependency Textkit
  path "packages/textkit"
end dependency

import Benitoite.Unofficial.IO.Console
import Textkit.Slug

function main() -> Unit uses Console.Write
  Console.writeLine(Slug.slug(" Hello Packages "))
end function
```

```output
hello-packages
```

Save the starting script as `main.bnt` and run it with `benitoite run .` from the project directory. If you run `benitoite run main.bnt` instead, Benitoite rejects the script's `dependency` block with `E0932` and exit status 2. A file target does not read the root's `package.bnt`.

`Textkit` in `dependency Textkit` is the dependency alias: an uppercase identifier other than `Benitoite`. It may differ from the name in the package's `package` block. `import Textkit.Slug` uses this alias and the path from the package root, so it reads `Slug.bnt` in `packages/textkit`. Inside a package, imports use paths from that package's own root; they cannot import modules from the caller's root. Only `public` declarations are available to callers.

The dependency's `path` is relative to the starting script's root directory, rather than the working directory. It may point outside the root, and an absolute path is also accepted. Each package needs its own `package.bnt` with a `package` block and a `language` declaration. Dependencies cannot themselves declare dependencies in this version. Git sources, version selection, and downloading packages are not supported; `source`, `version`, and `commit` fields are rejected.

Keep dependency directories distinct from root module names, as in lowercase `packages/textkit` above. An import that finds different modules in both the root and a dependency is an error. A file inside a declared dependency must be imported through its alias. Dependency roots cannot contain the starting root, equal another dependency root, or contain one another. Imported package modules take part in the normal name and type checks. Their errors are reported; their warnings are suppressed, also with `--deny-warnings`.

### File headers, settings, and language versions

The file header contains `language` and `dependency` items after any leading `//!` documentation and before imports or declarations. Imported modules cannot contain these settings. Alternatively, place settings in `package.bnt` in the root directory itself. Benitoite does not search parent directories for it.

Pass the project directory to `check`, `run`, or `test` when using these settings. Directory arguments to `check` and `run` select `main.bnt`; `test` discovers test entries under the selected directory and uses it as their shared root.

For example, an entry settings file can record the language version while the starting script contains only declarations:

```files
name: package.bnt
language "0.0.15"
```

```benitoite check
// spec: 01-03 Dependency declarations and `package.bnt`
function main() -> Unit
end function
```

Dependency blocks can also be moved into that entry settings file. Put all dependencies in one place: declaring them in both the starting script and `package.bnt` is an error. Declaring `language` in both files is also an error.

`language "MAJOR.MINOR.PATCH"` records the language version the file was written for, using three decimal integers. For Benitoite `0.0.15`, a declaration of `0.0.15` passes the compatibility check; a later version reports `E0907`, and an earlier version reports `E0908`. The declaration is optional in the starting script and entry settings without a `package` block, and required in a package's settings. The interpreter uses the same language rules with or without a declaration. Entry and dependency versions are checked independently. The migration help for the loader-environment change asks you to review the script, then update its declaration to the current interpreter version and update dependency hashes; the target version is not fixed to the release that introduced the change. The [version policy](#version-policy) explains compatibility guarantees; release-specific changes are recorded in the [CHANGELOG](../../CHANGELOG.md).

`package.bnt` contains settings only: `language`, `dependency`, `package`, and `limits` items, with no imports or declarations. A `package` block can appear only in this file, and cannot be combined with dependencies. Its name is an uppercase identifier; its only metadata field is the optional `license`. Fields take plain string literals; interpolation is not allowed. Field order is unrestricted, but duplicate or unknown fields are errors.

At most one `limits` block can appear, and only in `package.bnt`. Write each setting as a name and a string without interpolation. Project settings allow `proof-steps`, `max-call-stack`, `wasm-memory`, `wasm-fuel`, and `wasm-transfer`. A dependency's settings allow only `proof-steps`.

`package.bnt` cannot be the starting file for `run`, `check`, or `test`. `benitoite test <directory>` skips it and skips nested directories that contain their own `package.bnt`. To test a package, specify that package's root. `fmt` formats settings files as well as scripts.

### Content hashes and effect records

`hash` is optional for a local dependency. When present, Benitoite checks the package's included paths and file contents on every load, even if no module from the package is imported. A mismatch reports the expected and computed values. Without `hash`, no content check or warning about the missing hash is made; this is useful while developing a package.

The following shows the field syntax. The all-zero hash is illustrative; use `package add` or `package update` to compute the actual value:

```text
dependency Textkit
  path "packages/textkit"
  hash "sha256:0000000000000000000000000000000000000000000000000000000000000000"
  effects ""
end dependency
```

The hash covers `.bnt` and `.wasm` files and files whose names start with `LICENSE`, `COPYING`, or `README` (the latter names ignore ASCII case). It includes `package.bnt`. It follows directories whose names start with an ASCII uppercase letter, and all non-hidden directories under the root's `wasm/`. Hidden entries and names that are not valid UTF-8 are excluded. Root directories such as `rust/`, `wit/`, and `target/` are not followed. Relative paths and file bytes determine the hash; file permissions and empty directories do not.

Hashing rejects symbolic links in the visited non-hidden entries, included paths that collide after lowercasing or contain a newline, and unreadable included files. Limits are 10,000 included files, 100,000 visited entries, and 128 MiB of included file contents. A hash does not prevent another process from changing files between hashing and loading them.

`effects` is a record written by the package commands, for example `effects "Console.Write, File.Read"`, or `effects ""` for an empty set. Loading checks its format but does not compare it with the package. The actual effect checks use function types, and operations reachable from `main` must appear in its `uses`, after accounting for handlers. The record is for reviewing changes to dependencies; it neither grants permissions nor restricts the files or hosts a script may access.

### The package commands

```text
benitoite package add <alias> --path <directory> [<root or entry>]
benitoite package update [<alias>] [<root or entry>]
benitoite package move <entry>
```

`add` declares a new dependency, computes its hash, records its public built-in effects, and reports its components. The `--path` value is relative to the selected root (or absolute), and is copied into the declaration as written. Existing aliases are errors. `add` writes where dependencies already exist; otherwise it uses an existing `package.bnt`, or the starting file if there is no settings file. It needs a settings file or a starting file to edit.

`update` recomputes hashes and effect records. Without an alias, it updates only dependencies that already have a hash. With an alias, it also adds a hash if one was absent. It shows effects added with `+` and removed with `-`, comparing with the stored `effects` field. If that record is absent or malformed, it reports `(not recorded)` and the current effects. A malformed `hash` or `effects` field can be repaired by an explicit update. If the hash is unchanged and only effects are updated, it shows the hash once. If no dependencies have hashes, a bulk update reports `no dependencies with hash to update`. If both records are unchanged, it reports `unchanged` and does not replace the file.

For `add` and `update`, omitting the target selects the working directory. A directory target uses its `main.bnt` if present. You can also pass `main.bnt` or an existing `package.bnt` directly. Passing `package.bnt` selects its directory as the root and uses the sibling `main.bnt` as the starting file if present. An explicitly named `package.bnt` that does not exist reports `E0101` and does not edit the starting file. An existing file with any other name is rejected with `E0927`. A single uppercase identifier argument to `update` is an alias; write an identifier-shaped directory path as `./Name` to distinguish it.

For the pure Textkit package above, if `main.bnt` does not declare `Textkit` yet, adding it prints the following (`<computed-hash>` stands for the actual `sha256:` value):

```text
benitoite package add Textkit --path packages/textkit main.bnt

added dependency Textkit (package Textkit) to main.bnt
  hash: <computed-hash>
  effects: (none)
  components: (none)
```

The commands report built-in effects from all public function and public trait-method declarations, public type-alias right-hand sides, public record field types, and public `data` constructor field types, including effects in nested function types. Library modules are identified by their official import names, such as `Benitoite.Unofficial.IO.Console`; `State`, `IO.All`, and the prelude references `Log` and `Benitoite.Log` need no import. A top-level declaration or another import named `Log` hides the bare standard name; `Benitoite.Log` remains identifiable unless `Benitoite` itself is hidden. An official import of the standard Log module, including references through its alias, is recorded as `Log` too. Because this aggregation does not type-check the source, it also counts effect import aliases that checking rejects. Effects reached through import names absent from the standard-library table are not counted. They do not type-check the package to make that report, include user-defined effects or effect variables, or expand `IO.All`. Component reports identify components with `(no imports)` or give a failure reason. A component failure alone does not prevent editing; `benitoite check` still checks the paths, exports, and types actually used by the script.

When a file contains at least one externally public top-level function, the commands also add its file-level `uses` to the reported set once, using the same built-in identification rules as individual `uses`. Files containing only `public(package)` functions, private functions, traits, or type declarations do not contribute file-level effects. Existing explicit effects in trait methods and nested function types are still counted. Changing only the file-level declaration changes the stored record and the `update` additions and removals. The improved recognition of bare `Log` can also add `Log` to records for existing sources that use only individual declarations. Review these changes with your harness when updating dependencies.

`move` moves the starting file's header settings and associated comments into `package.bnt` next to it. It requires a file target; a directory is a usage error. It refuses an empty header or a destination that already contains `language` or dependencies. For example:

```text
benitoite package move main.bnt
moved language, dependency Textkit from main.bnt to package.bnt
```

These commands edit the header while preserving the source body and its comments. Moving into a comment-only settings file appends after its comments and keeps their bytes and line endings. A newly created settings file copies the starting file's permissions with executable bits removed. They format the edited settings and replace files through temporary files; `move` attempts to restore the settings if writing the starting file fails. Validation checks the target dependency's declaration and settings, and does not reject editing because of errors in unrelated dependency settings. Diagnostics that point into a proposed edit identify it as not yet written. They report changes on standard output and diagnostics on standard error, returning 0 for success and 2 for invalid input or read/write failures (3 for an internal error). All three accept `--diagnostics=text|json`; their change reports remain text, and there is no `--json` report option.

### External functions and types through WASM

An external function gets its body from a binary WebAssembly Component Model component. The component must have no imports: Benitoite provides no host functions or WASI. A core Wasm module or a text-format file is not accepted. Declare a top-level function without a body or `end function`:

<!-- WASM のバイナリは files ブロックで置けないため、以下は text の例とする。照合・実行は testdata/external/ のゴールデンが確かめる。 -->

```text
@external("wasm", "wasm/fuzzy.wasm", "distance")
public function distance(a: String, b: String) -> Integer
```

The corresponding WIT contract exports the function directly from a world:

```text
package example:fuzzy;

world fuzzy {
  export distance: func(a: string, b: string) -> s64;
}
```

The declaration must give concrete parameter and result types. It cannot have type parameters, constraints, or effect variables. Functions whose expanded parameter or result types contain an external type must declare `uses State`; all other external functions are pure and cannot declare `uses`. `public`, `public(package)`, and `@deprecated` may be used, but `@test` and `@builtin` may not. The third attribute argument names a function exported directly in the world, or a function inside an exported interface as `interface#function`, for example `bnt:test/api@1.2.0#add`. If the string contains `#`, the last `#` separates the interface export name from the function name; neither side may be empty (`E0815`). The interface name must match the export exactly, including its version; compatible versions are not substituted. `check`, `run`, and `test` check parameter counts and types by position and the result type before execution. Parameter names need not match. Missing-function diagnostics (`E1006`) list both direct exports and `interface#function` exports. Signature mismatches (`E1007`–`E1009`) suggest a declaration when every WIT type has a supported Benitoite representation; WIT parameter names such as `byte-start` become `byteStart`, `list<u8>` becomes `Bytes`, and omitted results become `Unit`.

The component path is relative to the root that owns the declaration, including for declarations in nested modules. It uses `/`, ends in `.wasm`, and cannot contain empty segments, `.` or `..`, hidden segments, or backslashes. Names must match directory entries exactly, including case. Resolved paths must stay under the root. For a dependency, or a root whose `package.bnt` declares a package, components must also stay under `wasm/`.

| Benitoite type | WIT type |
|---|---|
| `Integer8`, `Integer16`, `Integer32`, `Integer` (`Integer64`) | `s8`, `s16`, `s32`, `s64`, respectively |
| `Byte` (`UnsignedInteger8`), `UnsignedInteger16`, `UnsignedInteger32`, `UnsignedInteger64` (`UnsignedInteger`) | `u8`, `u16`, `u32`, `u64`, respectively |
| `Float32`, `Float` (`Float64`), `Boolean`, `Character`, `String` | `f32`, `f64`, `bool`, `char`, `string`, respectively |
| `Bytes`, `List[Byte]` | `list<u8>` |
| `List[T]`, `Option[T]`, `Result[T, E]` | `list<T>`, `option<T>`, `result<T, E>`, using the same correspondence recursively |
| `Pair[A, B]`, `Triple[A, B, C]` | `tuple<A, B>`, `tuple<A, B, C>` |
| Records with concrete type arguments | `record` with matching fields after substituting type arguments |
| `data` with concrete type arguments | `variant` with matching cases; zero arguments mean no payload, one means that type, two or more mean one flat tuple payload |
| `data` with only argument-free constructors | `enum` or a `variant` with no payloads |
| Other single-constructor `data` with one or more arguments | `tuple` when the WIT type is a tuple; match arguments by position, ignoring the constructor name |
| `Set[D]`, where D is concrete `data` with 1–32 argument-free constructors | `flags` with matching count, order, and names |
| `Map[K, V]` | `map<K, V>`; K must be `Boolean`, an integer type (including `Byte`), `Character`, or `String`, and V must not contain `own` or `borrow` |
| External type | `borrow<R>` in parameters, `own<R>` in results |
| `Unit` as the function result | No result |

Type aliases are expanded. `Option`, `Result`, `Pair`, and `Triple` must be the standard library types. For a `Unit` side of `Result`, omit that side in WIT: `Result[Unit, String]` corresponds to `result<_, string>`, and `Result[Unit, Unit]` to `result`. Other nested or parameter uses of `Unit`, including zero-element tuples, are unsupported. Records and `data` types from user modules and the standard library use the same structural rules. Their type names need not match WIT type names. Field and case counts, declaration order, names, types, and payload presence must match. Names are compared after removing `-` and lowercasing ASCII letters: `byte-start` matches `byteStart`, and `not-found` matches `NotFound`. Underscores are preserved and cannot match WIT names. Duplicate normalized names on the declaration side of a record, variant, enum, or flags type report `E1008` or `E1009`; duplicate normalized names within one WIT type are rejected by component validation and report `E1004`.

`@extensible` does not relax these checks for `enum`, `variant`, or `record`, and does not allow unknown external tags. Adding a constructor or field still requires the WIT declaration to match the current Benitoite declaration exactly.

Concrete type arguments are substituted into fields and constructor arguments, so `Box[Box[Integer]]` is accepted when `Box[T]` contains a field of type T. External functions themselves remain monomorphic. Unresolved type/effect variables and recursive declaration dependencies, including recursion through `List` or `Option`, report `E1010`. Type expansion is limited to depth 97, 100,000 nodes per root type, and 1,000,000 nodes per check. The depth counts value types directly; `wasmparser` 0.263 adds one level for a function type, one for a component import or export, and one more inside an interface. The declaration limit is therefore 97, the deepest value type the implementation accepts in both places. Sharing one type between sibling fields is allowed. Structural mismatches report `E1008` or `E1009`, showing the WIT shape and the first mismatch in a `reason` note. A suggested declaration is omitted when its signature requires a user-defined record, variant, enum, flags element type, or resource handle, since Benitoite type names cannot be inferred.

An empty flags selection is allowed even though the flags type needs 1–32 items. Returned bits beyond the declared items are discarded. A map argument is sent in key order. Every returned entry is checked in its original order, including entries later discarded by duplicate-key normalization; the last value for each key wins, and the final map is ordered by key. Unsupported key types such as `Decimal`, `Bytes`, records, and `data` report `E1010` even if they are valid map keys inside Benitoite. A WIT `map` whose key is outside the permitted set or whose value contains a handle makes the whole component invalid, so checking reports `E1004` even when no function uses that type. `Set` is supported only as flags. Functions, `Decimal`, the resource types used with `with`, and tasks cannot cross this boundary. External types use the separate rules below.

For example, these declarations use the same components and exports as the repository's `crates/benitoite-cli/testdata/external/wit-docs-values` executable example:

```text
record Box[T]
  value: T
end record
@external("wasm", "generic.wasm", "box")
function box(v: Box[Integer]) -> Box[Integer]
@external("wasm", "generic.wasm", "nested")
function nested(v: Box[Box[Integer]]) -> Box[Box[Integer]]

data D1
  F1
end data
@external("wasm", "flags.wasm", "f1")
function f1(v: Set[D1]) -> Pair[Set[D1], Integer]

@external("wasm", "maps.wasm", "result")
function result(v: Map[String, Integer]) -> Map[String, Integer]

data Four
  Item(Integer, Integer, Integer, Integer)
end data
@external("wasm", "tuples.wasm", "tuple4")
function tuple4(v: Four) -> Four

data Two
  Value(Integer, Integer)
  Empty
end data
@external("wasm", "variants.wasm", "fields")
function two(v: Two) -> Two
```

The corresponding WIT shapes are a record with `value: s64`, a nested record, `flags { f1 }` with a `tuple<flags-type, s64>` result, `map<string, s64>`, `tuple<s64, s64, s64, s64>`, and `variant { value(tuple<s64, s64>), empty }`. The sample guests return `42` from `box(Box(value: 35))`, `0` as the inner value of `nested(Box(value: Box(value: -7)))`, `Pair(Set.fromList([D1.F1]), 0)` from `f1(Set.empty())`, `[Pair("a", 2), Pair("z", 3)]` from `Map.toList(result(Map.empty()))`, `Four.Item(12, 14, 16, 18)` from `tuple4(Four.Item(1, 2, 3, 4))`, and `Two.Value(14, 29)` from `two(Two.Value(3, 7))`. These outputs describe the sample guests, not transformations imposed on arbitrary external functions.

#### External types and instance lifetime

Declare an external type with an `@external` attribute and a `type` declaration without `=` or a right-hand side. It names an exported WIT resource and has no type parameters. `public`, `public(package)`, and `@deprecated` are allowed. `@test` and `@builtin` are not. Missing or non-resource exports report `E1012`, listing resource exports.

```text
@external("wasm", "wasm/counter.wasm", "bnt:test/counter@0.1.0#cell")
public type Cell
@external("wasm", "wasm/counter.wasm", "bnt:test/counter@0.1.0#[constructor]cell")
public function newCell(start: Integer) -> Cell uses State
@external("wasm", "wasm/counter.wasm", "bnt:test/counter@0.1.0#[method]cell.bump")
public function bump(self: Cell, by: Integer) -> Integer uses State
```

An external type corresponds to `borrow<R>` in a parameter and `own<R>` in a result. These rules also apply inside lists, options, results, tuples, records, and variants. The declaration and function must refer to the same resource in the same component file. Parameters that take ownership (`own<R>`) are rejected (`E1008`). External values are opaque and cannot be compared for equality, used as map keys or set elements, or passed to `Assert.equal`. They have no default `Show` implementation; user implementations follow the ordinary rules for user types. They are separate from the resource types managed by `with`, so they cannot be used in `with`. A function that passes an external type but omits `uses State` reports `E0816` with an insertion edit. Other effect declarations are rejected with `E0812`; functions with external types receive an edit replacing the declaration with `uses State`. Effect checking happens during type checking, before component matching, so `E0816` or `E0812` can precede unsupported-type (`E1010`) or missing-resource (`E1012`) errors.

When an external value is collected, its handle is queued for destruction before the next call into its stateful instance. Destruction time depends on collection; methods that inspect shared guest state, and resource consumption, may therefore depend on collection time. There is no explicit destruction function. Destruction waits for collection, so retaining many non-external values can let repeatedly created and discarded external values reach the stateful instance’s memory limit (64 MiB by default). Functions whose signatures contain no external type, including `[static]` functions, create fresh instances and cannot inspect the stateful instance. Guest memory growth during a call that returns external values contributes to heap accounting to trigger collection; the first converted external value accounts for the whole increment. Execution end, interruption, or a failed call discards the stateful instance. Stateful calls are excluded from comparison with the reference interpreter.

#### Execution limits and statistics

External calls run synchronously. Functions that pass external types share one stateful component instance per component in each execution; other functions create a fresh instance on every call. During a call, other Benitoite tasks do not run and `Task.withTimeout` cannot cancel it. `SIGINT` and `SIGTERM` can interrupt Wasm execution and end the process with status 130. By default, each call has a fuel limit of 10^10, a total linear-memory limit of 64 MiB (over the lifetime of a stateful instance), and a value-transfer budget of 256 MiB in each direction. Fuel limits computation, not elapsed time. Each call also limits core instances, memories, and tables to 16 each, and each guest table to 10,000 elements. A `memory.grow` beyond the memory's own declared maximum returns -1 as in Wasm.

The value-transfer budget also applies to strings copied between nested components inside a user component. Each crossing of a nested component boundary, in each direction, keeps the copied strings within the configured value-transfer budget, with the count starting anew at that crossing. It is not a budget shared by the whole external call, and it is not shared with the external call's own argument and result accounting; exceeding it reports `R0905`.

Each Store limits allocated component-handle slots plus active lends to 100,000, separately from core table elements and linear memory. In stateful instances, the count of allocated slots persists across calls, while active lends end with the call. Exceeding the cap stops execution with R0906, without a reported required count, and `--wasm-stats` records `component_handles` in `reached_limits`. This security limit narrows the accepted guest behavior compared with 0.0.11; guests should drop handles they no longer need. A guest `resource.drop` frees its slot for reuse in the same table, but does not decrease the count. It counts Wasmtime component handles, not just external handles represented as Benitoite values.

The checker selects a transfer route before execution. It calls the original guest function once and never retries through another route after a failure:

| Route in statistics | When used | Transfer accounting |
|---|---|---|
| `stateful` | A parameter or result contains an external resource type | Dynamic WIT values, retaining the component instance |
| `typed` | No resources; zero to three parameters and one result; all types are `Integer`, `Float`, `String`, `Bytes`, `List[Byte]`, `List[Integer]`, or `List[Float]`; numeric-list parameters require at most two parameters | Numbers cost zero, bytes one per element, numeric lists eight per element, argument strings their UTF-8 byte length |
| `adapter` | Other supported, nonrecursive values, including numeric widths outside the `typed` route, nested lists, maps, flags, general tuples, variants, and functions without a result | Actual packed bytes, including the 32-byte header and padding; a separate construction budget uses the same configured limit |
| `dynamic` | The adapter would exceed its 16 MiB generated-code limit or memory32 layout range, or the conservative core-instance estimate (including three adapter instances) would exceed 16 | Dynamic WIT values; the decision happens before the guest is called |

Aliases preserve route selection: `Integer64`, `Float64`, and `UnsignedInteger8` denote the same types as `Integer`, `Float`, and `Byte`. Adapters are composed per function, so adding a declaration for another function does not change its composition or instance-count estimate. Compiled components and generated adapters are reused within checking or one execution; there is no persistent cache. The adapter's memory, core instances, and tables count toward the same Store limits as the guest, and its instructions consume the same fuel and respond to the same interruption requests. Each adapter adds three core instances for memory, conversion, and fusion. The defaults do not increase to accommodate the adapter. Multiple copies can make adapter linear-memory use approximately three to four times the transfer size, so a value whose transfer size is below the value-transfer budget may reach the default 64 MiB memory limit. Original guest string encodings, including UTF-16, are handled by the Component Model; the adapter's packed strings are UTF-8. Guest post-return cleanup runs through the Component Model after values have been copied, and the host does not call it a second time.

For the adapter route, the value-transfer budget limits the complete packed argument and result byte sequences independently. A second budget limits the logical construction cost in each direction to the same `--wasm-transfer` value: 16 bytes per occurrence of a Benitoite value, plus string and `Bytes` contents. List elements, constructor fields, every map key/value, and selected flags constructors count as occurrences. A `Bytes` element does not add a separate 16 bytes; a `List[Byte]` element does. ABI-only root records, map-entry tuples, and tuples used to group a constructor's arguments do not add a Benitoite value. Duplicate map entries are counted and validated before normalization. Even zero-size ABI values count toward construction. This is logical construction cost, not allocated heap bytes or total process memory.

Dynamic routes count each list element as a host `Val` (48 bytes on supported platforms), including each byte of `Bytes`; maps count both key and value representations. Record fields include their WIT names and child representations; variants include the selected name and a representation for a present payload; enums and selected flags include name bytes. Children add their own costs. Scalars and resource handles cost zero. On the typed route, result strings are charged their guest-encoded byte length during lifting, while statistics report UTF-8 bytes. Thus the same value can reach the value-transfer budget differently depending on the signature and route. The default value-transfer budget is unchanged, so dynamic routes fit fewer elements of values containing many `Val`s than when `Val` was 40 bytes. `Bytes` and `List[Byte]` keep distinct Benitoite result types. Arguments are checked and prepared before execution-time compilation or instantiation; returned lists are built directly into small leaves, without an intermediate array of Benitoite values for the whole list.

Value-size limits apply before construction: strings and `Bytes` at most 2^30 bytes, and lists at most 2^24 elements. Map and Set have no language-wide element-count limit. The value-transfer and construction budgets, fuel, and Store limits are checked even without statistics.

`run` and `test` accept `--wasm-memory=<size>`, `--wasm-fuel=<count>`, and `--wasm-transfer=<size>` to change these limits. Sizes are byte counts or integers with a `KiB`, `MiB`, or `GiB` suffix, from 1 MiB through 4 GiB. Fuel is a decimal integer from 1 through 2^64−1. Invalid or duplicate settings are usage errors (exit status 2). For `run`, put these options before the script path; `test` also accepts them between paths. Every test function uses the same configured limits.

`--wasm-stats` writes one JSON line to stderr at the end, including the configured `limits`, explicit `overrides`, `calls`, `functions`, `fuel`, `memory`, `arguments_transfer`, `results_transfer`, `stateful_instances`, and `reached_limits`. It also includes `routes` (call counts for `typed`, `adapter`, `dynamic`, and `stateful`), `fallback_reasons`, adapter-only `construction_bytes`, and `adapter_failures` with a numeric `code`, `requested`, `limit`, and `calls`. Each consumption object contains `total`, `maximum`, and `incomplete_calls`. `construction_bytes` aggregates argument and result logical costs so its maximum is the largest per-call sum; it is separate from packed transfer bytes. Typed, dynamic, and stateful calls do not increase `construction_bytes` or its `incomplete_calls`; only adapter calls stopped before the whole construction cost is measured increase that field. The memory total counts growth once; its maximum counts the whole call or stateful instance lifetime. Calls rejected during argument validation are included in the call count. Transfer totals include only calls whose values could be counted; unavailable consumption increases `incomplete_calls`. Dynamic and typed string statistics count host UTF-8 bytes, which may differ from the guest-encoded bytes charged during lifting. Adapter transfer statistics count the packed byte sequences. `test` aggregates all test executions into one report without a per-test breakdown. Without this option, output is unchanged. The public embedding API and reference interpreter keep the default limits. `runtime_compilations.normal` and `runtime_compilations.adapter` count successful additions of runtime Components to their respective caches; `test_declaration_compilations` separately counts compilation attempts for static declaration checks of test entries and documentation examples.

Traps, ABI violations, and instantiation failures other than resource-limit failures stop execution with `R0601`; exhausted fuel reports `R0904`, memory, transfer, and construction limits report `R0905` with notes identifying the exhausted budget and the adapter failure stage when available, table-size and core object-count limits report `R0906` with the resource kind and required count, and returned-value-size limits report `R0902`. The diagnostic code and failure category are consistent across routes, but trap wording can differ: a guest ABI violation may surface while the adapter lowers a value or calls the guest. These failures are not converted to `Result.Error`. A component that returns an error through a declared `Result` returns an ordinary value.

Arguments and results can coexist in host memory. Dynamic WIT representations, typed arrays, packed adapter buffers, guest and adapter linear memory, and Benitoite values all consume memory. The configured transfer and memory budgets constrain different parts of this consumption; they do not bound total process memory.

These checks do not guarantee a component's result is correct or that it returns normally. Component compilation happens during checking as well as execution. Input components are limited to 256 MiB, but checking has no time or host-memory limit. Isolation of the interpreter, including checking untrusted components, remains the responsibility of the harness or OS; scripts have no runtime permission control.

### JSON record conversion

`Benitoite.Unofficial.Json.Codec` provides pure `Result` conversions for String,
Boolean, Integer, finite Float, List, String-keyed Map, and Option. Numbers must
have the exact JSON constructor; Integer is not implicitly converted to Float.
NaN and infinities fail in both directions. ConversionError is an extensible
record with `path`, `expected`, `found`, and `reason`. Paths contain Field, Index,
and Key steps, from the outermost container to the first failure. Show displays
the path and kinds without automatically printing the input payload.

```benitoite
import Benitoite.Unofficial.Json
import Benitoite.Unofficial.Json.Codec

function main() -> Result[Unit, String]
  bind encoded <- try Codec.encodeList(value: [1, 2, 3], encode: Codec.encodeInteger)
    |> Result.mapError(r: _, f: lambda(error) return Codec.ConversionError.reason(error) end lambda)
  bind decoded <- try Codec.decodeList(value: encoded, decode: Codec.decodeInteger)
    |> Result.mapError(r: _, f: lambda(error) return Codec.ConversionError.reason(error) end lambda)
  if decoded <> [1, 2, 3] then
    return Result.Error("JSON conversion roundtrip failed")
  end if
  return Result.Ok(())
end function
```

```output
```

The development [derive tool](../../tools/derive/README.md) generates ordinary
encode/decode functions for noncyclic records without type parameters. It checks
fields in declaration order and then rejects the first extra key in key order.
Missing and null automatic Option fields decode to None; required fields have no
implicit defaults. `json.keys` renames keys. Nested Option and unsupported types
need whole-field custom encode/decode; optional decodeMissing handles absence.
Custom conversions must be pure and satisfy the intended roundtrip law.

JSON and Property generation refuse target modules with file-level `uses`,
including previously generated targets; Show/Order-only generation remains
accepted. Generated top-level functions inherit the file declaration, so they
cannot satisfy the required pure-function contracts. Remove the file declaration
and write individual `uses` on functions that need effects, or move the type
definition and derive target to a pure model module imported by the effectful
code. Merely changing the configured `source` cannot redirect generated output:
it must match the type's declaring module. For existing regions, follow the
[target removal and relocation procedure](../../tools/derive/README.md#verification-and-recovery).
The whole request is refused before writing review artifacts, source, or records
when any target violates this rule.

Use preview, review its diff/manifest, apply with the reviewed manifest hash,
then run ordinary check/test and **derive check**. Normal check does not read the
generation record and cannot detect all stale encoders after fields are added.
The [two-level record example](../../tools/derive/examples/People.bnt) includes
an ordinary `@test`, generated Gen/Shrinker functions, a property that tries JSON
roundtrips, and an explicit `Failure.fromResult` application boundary;
the codec itself requires no Fail effect. JSON text parsing remains a separate
Result with ParseError. Arbitrary JSON spelling and representation across
parse/stringify are outside the conversion roundtrip guarantee.

### Generated Show and Order implementations

The development [derive tool](../../tools/derive/README.md) also accepts independent
`"show": true` and `"order": true` target settings. It emits ordinary implementations
in the record's declaring module. Show formats the local record name and fields
in declaration order, delegating each value's quoting and escaping to its Show
dictionary. Order compares fields in that order and stops at the first non-Equal
result; otherwise it returns Equal. Equal does not establish builtin equality
or a key constraint, and Show output is not a serialization format.

Targets may be regular self-recursive or mutually recursive records within one module, with type parameters. Required dictionaries propagate through recursive fields; phantom parameters add no constraints. Every field needs
the requested dictionary; another generated record needs its own explicit
selection for that class. Handwritten implementations for field types can be
used. Existing implementations outside the authenticated target region block
generation. Empty record declarations remain syntax errors. Opaque records may
explicitly request Show/Order within their owner module: review the opaque flag
and selected classes in the proposed record before approving their display.
Automatic JSON/Property construction of the opaque target remains refused.
Use preview, review, apply with the exact manifest hash, normal check/test and
derive check for these implementations too. The checked-in People/Address
example has completed the combined API migration with a version 3 record and
Property library 2.0.0. Person requests Show; Address requests Show and Order.

### Record generators and shrinkers

The development derive tool accepts `property.generator` and `property.shrinker` independently, including regular self/mutual recursion within one module and type parameters. Only used parameters receive Gen/Shrinker arguments, in declaration order; phantom parameters add none. JSON retains its monomorphic, noncyclic scope. Unsupported selections are rejected rather than silently omitted.

Generators need a finite base and regular recursive type arguments. The size budget bounds total generated record nodes, not each branch's depth separately; optional/container edges may form a finite base. Nonregular recursion, required cycles without a finite base, and constraints that cannot close are refused. Fields consume successive random states in declaration order. Recursive factories defer their work until generation or candidate demand.

Shrinkers delete recursive container contents before shrinking one field at a time in declaration order. A required record field shrinks itself; it does not replace its parent with a child. Standard leaves/containers discard self candidates and do not increase recursive node count. A custom Shrinker supplied for an unconstrained type parameter must exclude its own input. Custom callback termination and global minimality are not guaranteed. Show/Order constraints propagate through the declaration graph; Order does not imply builtin equality.

Custom fields.gen/fields.shrink remain paired, fully qualified pure monomorphic zero-argument functions replacing an entire field. The declaration inventory and semantic hashes use version 5, including type/effect indices and range-polymorphic standard signatures. Configuration stays 1; manifest, receipt, and `.generated.json` record envelopes stay 3. Manifests and generation records carry `inventoryVersion: 5` and `hashVersion: 5`; receipts remain tied to the exact manifest hash and record hash. Generator rules are `3.3.0-refinement` with Property template revision 4, and Property.libraryVersion stays 2.0.0. Old manifests and receipts do not authorize a new apply: approval is tied to the exact reviewed manifest hash and its input/tool identities. An unchanged generator-rules version does not make an old semantic hash comparable or preserve approval. A seed alone cannot reproduce distributions across generator versions. Have the harness use the [derive tool](../../tools/derive/README.md) as the workflow authority and retain the configuration, record, source, concrete failures, and custom functions.

### Range

Import `Benitoite.Unofficial.Range`. All functions are pure. `CheckedInteger` is an opaque record retaining `minimum: Integer`, `maximum: Integer`, and `value: Integer`. Use these public functions; external construction, updates, patterns, and automatic field accessors are rejected with E0340.

| Function | Result |
|---|---|
| `checkInteger(minimum: Integer, maximum: Integer, value: Integer)` | `Result[CheckedInteger, RangeError]` |
| `minimum(checked: CheckedInteger)` | The retained inclusive lower bound |
| `maximum(checked: CheckedInteger)` | The retained inclusive upper bound |
| `value(checked: CheckedInteger)` | The retained Integer |

The check first returns `Result.Error(RangeError.InvalidBounds(minimum, maximum))` for reversed bounds. Otherwise it returns `Result.Error(RangeError.OutOfRange(minimum, maximum, value))` if the value lies outside the inclusive range, or `Result.Ok` retaining all three inputs. `RangeError` is a closed data type with these two public constructors and a `Trait.Show` implementation displaying the constructor name and inputs, such as `OutOfRange(0, 10, 11)`.

Equal bounds describe a single value. Both Integer endpoints, -9223372036854775808 and 9223372036854775807, are supported without adding one to the upper bound. There is no implicit conversion to Integer or range-aware arithmetic. Bounds can differ between values of the same `CheckedInteger` type: inspect them or call `checkInteger` again with the required bounds. Use `Result.ok` when an Option is sufficient.

Range returns ordinary `Result.Error` even for invalid constant arguments. It is excluded from the extra static checks for Scope and Regex. This does not extend the expressions allowed in a top-level `const`.

Local interval analysis uses a **function summary** for direct standard `Range.checkInteger` and `Range.value` calls. With fixed Integer bounds, it can retain the bounds through a directly matched result or a result saved once in a local binding, and use them for direct `Range.value` on the same `Ok` value. It recognizes the resolved standard declarations, including import aliases. Dynamic bounds, copied aliases of the success value, merged or rewrapped values, other instances, function-value calls, holes, and pipes do not carry this information. Merging condition environments also discards the success-value information. It does not generate summaries for arbitrary functions or extend this rule to checked lengths, indices, or nonempty lists. Invalid bounds and out-of-range inputs still return `Result.Error` without a new interval warning.

```benitoite
import Benitoite.Trait
import Benitoite.Unofficial.Range
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  match Range.checkInteger(minimum: 0, maximum: 10, value: 10) with
    case Result.Ok(checked) ->
      Console.writeLine(Integer.toString(Range.minimum(checked: checked)))
      Console.writeLine(Integer.toString(Range.maximum(checked)))
      Console.writeLine(Integer.toString(Range.value(checked)))
    case Result.Error(error) -> Console.writeLine(Trait.Show.show(error))
  end match
  match Range.checkInteger(minimum: 0, maximum: 10, value: 11) with
    case Result.Ok(_) -> Console.writeLine("unexpected success")
    case Result.Error(error) -> Console.writeLine(Trait.Show.show(error))
  end match
end function
```
```output
0
10
10
OutOfRange(0, 10, 11)
```

### Checked lengths, indices, and nonempty lists

Import `Benitoite.Unofficial.Range` and `Benitoite.Unofficial.NonEmptyList` explicitly. The Range wrappers `CheckedLength[T]` and `CheckedIndex[T]` are opaque: use public checks and projections, not constructors, updates, patterns, or automatic field accessors (E0340). `NonEmptyList[T]` is not a wrapper: it is a public alias for the refined list type `refinement(xs: List[T]) where 0 < List.length(xs)`, so it has no constructor or fields. Invalid constant inputs return ordinary Result.Error.

| Check | Successful wrapper and projections | Failure, in priority order |
|---|---|---|
| `Range.checkLength(minimum: Integer, maximum: Integer, values: List[T])` | CheckedLength[T]; lengthMinimum, lengthMaximum, checkedLength, lengthValues (each takes checked) | LengthError.InvalidBounds(minimum, maximum) for a negative minimum or reversed bounds, then OutOfRange(minimum, maximum, actualLength) |
| `Range.checkIndex(index: Integer, values: List[T])` | CheckedIndex[T]; indexValue, indexValues, get (each takes checked) | IndexError.OutOfBounds(index, length) for a negative or too-large zero-based index |
| `NonEmptyList.fromList(values: List[T])` | NonEmptyList[T]; toList, head, tail (each takes value) | EmptyListError.EmptyList |

```benitoite test
import Benitoite.Unofficial.Range
import Benitoite.Unofficial.NonEmptyList

@test("checked lists retain their values")
function checkedLists() -> Unit uses Assert.Check
  match Range.checkLength(minimum: 2, maximum: 2, values: [10, 20]) with
    case Result.Ok(checked) ->
      Assert.equal(actual: Range.checkedLength(checked: checked), expected: 2)
      Assert.equal(actual: Range.lengthValues(checked), expected: [10, 20])
    case Result.Error(_) -> Assert.fail("valid length was rejected")
  end match
  match Range.checkIndex(index: 1, values: [10, 20]) with
    case Result.Ok(checked) -> Assert.equal(actual: Range.get(checked: checked), expected: 20)
    case Result.Error(_) -> Assert.fail("valid index was rejected")
  end match
  match NonEmptyList.fromList([10, 20]) with
    case Result.Ok(checked) ->
      Assert.equal(actual: NonEmptyList.head(checked), expected: 10)
      Assert.equal(actual: NonEmptyList.tail(checked), expected: [20])
    case Result.Error(_) -> Assert.fail("nonempty list was rejected")
  end match
end function
```

Successful wrappers retain the original immutable list; `get` takes only the checked index and returns the retained element without a second list/check. `Range.getFrom(checked: c, ys: list)` returns the element at the checked index from another list whose length the checker can prove equal to the retained list, such as `Range.indexValues(c)` or a parameter with the same length refinement; otherwise it reports E0474, and a different list must be checked again. Reference elements remain shared. Failures retain only bounds/counts/indices, not the list. Error types have Show implementations; wrappers do not. Wrapper equality and key ordering follow their stored contents when the element type permits them.

`NonEmptyList.fromList` returns the same list on success. Any List whose positive length the checker can prove, for example from a parameter refinement or the result of `List.append`, can be passed where `NonEmptyList[T]` is expected without calling `fromList`, and ordinary List functions and patterns apply to a `NonEmptyList[T]`. `NonEmptyList.head` returns T, and tail returns a possibly empty List[T] one element shorter. `NonEmptyList.map(value: ..., f: ...)` calls `f(value: T)` once per element from first to last, preserves its effects and failures, and on success returns a nonempty List of the same length. Equality, key ordering, `Trait.Show` (for example `[3, 4]`), and variance are those of List. These checks do not change ordinary List or IO function argument types.

### Scope

Import `Benitoite.Unofficial.Scope`. All its functions are pure. The opaque records `CheckedHost`, `CheckedPath`, and `CheckedEndpoint` can be passed as ordinary values; their constructors, updates, patterns, and automatic field accessors are private to Scope (E0340). Use the public checks and projections:

| Function | Contract |
|---|---|
| `checkHost(pattern: String, host: String)` | `Result[CheckedHost, ScopeError]` |
| `checkPath(pattern: String, path: String)` | `Result[CheckedPath, ScopeError]` |
| `checkEndpoint(hostPattern: String, host: String, minimumPort: Integer, maximumPort: Integer, port: Integer)` | `Result[CheckedEndpoint, ScopeError]` |
| `host(value: CheckedHost)`, `hostPattern(value: CheckedHost)` | `String` |
| `path(value: CheckedPath)`, `pathPattern(value: CheckedPath)` | `String` |
| `endpointHost(value: CheckedEndpoint)`, `endpointHostPattern(value: CheckedEndpoint)` | `String` |
| `endpointPort(value: CheckedEndpoint)`, `endpointMinimumPort(value: CheckedEndpoint)`, `endpointMaximumPort(value: CheckedEndpoint)` | `Integer` |

Named hosts contain nonempty ASCII alphanumeric/hyphen labels separated by dots, with no edge hyphens, empty labels, trailing dot, URL, port suffix, non-ASCII, or NUL. `localhost` is accepted. Named patterns are an exact host, `*.host` for exactly one preceding label, and `**.host` for one or more preceding labels. Both wildcards exclude the stem itself. Successful named-host checks store lowercase pattern and target. DNS length standards are outside this contract.

Hosts also accept canonical IPv4 and IPv6 addresses; patterns accept exact addresses and CIDR networks. IPv4 requires four decimal components in 0..255 without leading zeros except for `0` itself. Malformed four all-decimal labels are rejected rather than reinterpreted as names. IPv6 must use its canonical lowercase spelling with leading zeros omitted and the first longest run of at least two zero groups compressed. CIDR prefixes are decimal without leading zeros and require zero host bits. `/32` for IPv4 and `/128` for IPv6 normalize to exact addresses. IP families stay distinct and are never compared by DNS resolution. Zone IDs, IPvFuture, brackets in these direct host arguments, and wildcards with an IP stem are rejected. URL IPv6 syntax is described under [Checked HTTP requests](#checked-http-requests).

IPv4-mapped IPv6 patterns retain mixed canonical spelling such as `::ffff:192.0.2.1` and remain IPv6 in the range algebra. The checks reject any target in `::ffff:0:0/96` as `InvalidTarget`; a pattern confined to that range is valid but matches no accepted target. A broader pattern such as `::/0` can still match other IPv6 targets. This prevents a mapped target from being treated as an IPv6-only operation when the OS can connect to IPv4 through it.

Paths use absolute slash-separated spelling. `/` is accepted; other trailing slashes, empty components, `.`/`..`, NUL, and backslash are rejected. Other Unicode characters keep their spelling. A pattern is exact or ends in `/**`; stars elsewhere in a pattern are rejected. `/data/reports/**` includes `/data/reports` and its children, while `/data/reports-old` is outside. `/**` includes the root and all accepted paths. Stars in a target path are ordinary characters. Successful checks preserve both path strings exactly.

Endpoint bounds satisfy `0 <= minimumPort <= maximumPort <= 65535`, and the port must lie in the inclusive range. Equal endpoints are allowed. All three integers are preserved. Checks report the first failure in this order: pattern form, target form, bounds, port form, host/path membership, port membership. These checks return one of six `ScopeError` constructors, retaining the original inputs. Runtime failures of `Scope.checkPathInAt` are reported as `ScopeError.At`, described under [Scoped values and IO](#scoped-values-and-io).

- `InvalidPattern(pattern, reason)` and `InvalidTarget(target, reason)`; the reason is English.
- `InvalidPortRange(minimumPort, maximumPort)` and `InvalidPort(port)`.
- `OutsideScope(pattern, target)` and `PortOutsideScope(minimumPort, maximumPort, port)`.

Its `Trait.Show` implementation quotes and escapes strings, and limits displayed inputs and the final message to 4096 UTF-8 bytes, using `...` for truncation. Stored inputs are kept in full. To change a condition or target, call the check again. A type name alone does not identify a particular pattern or range.

```benitoite
import Benitoite.Trait
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.Console
function main() -> Result[Unit, String] uses Console.Write
  bind checked <- try Scope.checkHost(pattern: "*.EXAMPLE.COM", host: "API.EXAMPLE.COM") |> Result.mapError(r: _, f: lambda(error) return Trait.Show.show(error) end lambda)
  Console.writeLine(Scope.host(checked))
  Console.writeLine(Scope.hostPattern(checked))
  return Result.Ok(())
end function
```
```output
api.example.com
*.example.com
```

Known invalid direct arguments are rejected with E0459–E0462, even in tests or when a `match` handles the Error. To inspect a dynamic Error, pass the input through an ordinary function parameter:

```benitoite
import Benitoite.Trait
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.Console
function inspect(pattern: String, host: String) -> Result[Scope.CheckedHost, Scope.ScopeError]
  return Scope.checkHost(pattern: pattern, host: host)
end function
function main() -> Unit uses Console.Write
  Console.writeLine(Trait.Show.show(Result.isError(inspect(pattern: "*.example.com", host: "a.b.example.com"))))
end function
```
```output
true
```

Success means the saved target spelling satisfies the saved condition. It does not grant permission, identify DNS resolution or filesystem/link targets, guarantee isolation, prevent later changes, validate URLs or redirects, or guarantee IO success. Existing IO functions continue to accept `String` and `Integer`; explicitly pass the projected value when using a checked target through those entries. The separate scoped entries below retain the checked target instead.

### Scoped values and IO

`Scope.PathIn["/data/**"]` and `Http.RequestIn["api.example", 443]` are opaque standard value types with one invariant scope index. The bare types `Scope.PathIn` and `Http.RequestIn` have Top scope. They accept neither type parameters nor multiple scopes and do not support equality, external construction, updates, representation patterns, or automatic accessors. Bind a non-Top value to a variable or `_` when matching it. Effect coverage does not implicitly widen these value types.

These declarations are pure. The signatures below show bare types; the checker selects the static scope for each call.

| Declaration | Result and scope relationship |
|---|---|
| `Scope.checkPathIn(pattern: String, path: String)` | `Result[Scope.PathIn, Scope.ScopeError]`; checks both the dynamic condition and the selected static range, retaining the same path. |
| `Scope.checkPathInAt(bases: Scope.PathBases, pattern: String, path: String)` | `Result[Scope.PathIn, Scope.ScopeError]`; checks both conditions using the bases and retains the resolved absolute path. |
| `Scope.pathInValue(path: Scope.PathIn)` | `String`; returns that retained path. |
| `Scope.widenPathIn(path: Scope.PathIn)` | `Scope.PathIn`; preserves the same value, with an explicitly annotated covering destination range. |
| `Http.checkRequestIn(hostPattern: String, minimumPort: Integer, maximumPort: Integer, request: Http.ClientRequest)` | `Result[Http.RequestIn, Http.RequestCheckError]`; checks both conditions and retains the same request and effective endpoint. |
| `Http.requestInValue(request: Http.RequestIn)` | `Http.ClientRequest`; returns the same retained record. |
| `Http.widenRequestIn(request: Http.RequestIn)` | `Http.RequestIn`; preserves the request and endpoint, with an explicitly annotated covering destination range. |

`Process.pathBases()` returns the fixed per-run bases as `Scope.PathBases` and requires `Process.Environment`. `Scope.checkPathInAt` takes that value and succeeds only if the same target belongs to both the dynamic pattern and the static range. A bare relative target resolves from `cwd`, but a bare relative pattern resolves from `root`. A runtime failure of `Scope.checkPathInAt` returns `ScopeError.At`. Legacy `Scope.checkPath` and `Scope.checkPathIn` still take only absolute forms. If you save the `Scope.checkPathInAt` result once and match the same `Result.Ok`, direct projection or widening can use that provenance inside expressions in the same body. This expression-interior rule does not apply to legacy checks.

A direct legacy check selects a narrow scope when its conditions are recognized literals or direct `const` references; unknown conditions require Top. Ordinary type constraints can require a covering scope, including Top. Static Top does not omit the dynamic membership check. These rules recognize resolved standard declarations, including permitted import aliases, not user functions with the same spelling. Narrow check results are not supplied by these local rules through function-value calls, holes, or pipes.

For legacy checks, the checker tracks a check result saved once and that same `Ok` value locally. Place projection and widening calls directly on the right of `bind`, then use the bound result in other expressions. Nested calls in interpolation, argument lists, or collection elements do not read those local facts. Aliases, rewrapping, and unknown calls do not establish provenance. Required analysis has its own budget, separate from interval warnings; exhaustion can forget provenance and require Top. Type annotations alone do not establish membership.

This example performs only a pure check and projection at runtime. Its unused function also demonstrates forwarding an invariant narrow value to IO without projecting it.

```benitoite
import Benitoite.Unofficial.Scope as S
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.IO.Console

function readInput(path: S.PathIn["/data/**"]) -> Result[String, IOError] uses File.Read["/data/**"]
  return File.readTextIn(path: path)
end function

function main() -> Unit uses Console.Write
  bind checked: Result[S.PathIn["/data/a"], S.ScopeError] <- S.checkPathIn(pattern: "/data/a", path: "/data/a")
  match checked with
    case Result.Ok(value) ->
      bind path <- S.pathInValue(path: value)
      bind wider: S.PathIn["/data/**"] <- S.widenPathIn(path: value)
      Console.writeLine(path)
    case Result.Error(_) -> Console.writeLine("path check failed")
  end match
end function
```

```output
/data/a
```

A narrow function parameter, declared return value, or handler clause parameter has no local check provenance at the receiving boundary. Moving its projection or widening into a direct `bind` still cannot establish that provenance. It can be forwarded unchanged to IO with the same narrow input type. To widen a function argument, do so in the caller where check provenance is available and use the wider parameter type. A bare parameter permits Top projection, but IO through it has Top scope. A clause parameter's type is selected from the protected body's inferred effects; making it Top also requires a Top protected body and may require a wider enclosing contract. This is a current precision limit of projection and widening.

| Scoped operation | Other arguments | Result | Effect at the input's scope |
|---|---|---|---|
| `File.readTextIn(path: Scope.PathIn)` | None | `Result[String, IOError]` | `File.Read` |
| `File.readBytesIn(path: Scope.PathIn)` | None | `Result[Bytes, IOError]` | `File.Read` |
| `File.writeTextIn(path: Scope.PathIn, text: String)` | `text` | `Result[Unit, IOError]` | `File.Write` |
| `File.appendTextIn(path: Scope.PathIn, text: String)` | `text` | `Result[Unit, IOError]` | `File.Write` |
| `File.writeBytesIn(path: Scope.PathIn, content: Bytes)` | `content` | `Result[Unit, IOError]` | `File.Write` |
| `File.appendBytesIn(path: Scope.PathIn, content: Bytes)` | `content` | `Result[Unit, IOError]` | `File.Write` |
| `Http.sendIn(request: Http.RequestIn)` | None | `Result[Http.Response, NetworkError]` | `Http.Connect` |

Each operation uses the same path or request retained by its checked input; the input type determines both the value's scope and the operation's effect scope. This also applies to operation values and partial applications when their expected or later input type determines the scope; unconstrained inputs default to Top. Results do not determine target scopes. The older String-based File operations and `Http.get`/`Http.send` keep Top effects. Handling only those older operations is partial, as explained under [Complete and partial handlers](#complete-and-partial-handlers).

#### Checked HTTP requests

`checkRequestIn` accepts ASCII absolute HTTP/HTTPS URLs without userinfo, with valid percent escapes and a nonempty host. Encode non-ASCII path/query characters before constructing the URL. Omitted or empty URL ports mean 80 for HTTP and 443 for HTTPS; explicit ports must be decimal in 0..65535. Bracketed IPv6 in a URL is parsed numerically and canonicalized for its effective endpoint. IPv4-mapped IPv6 targets, zone IDs, IPvFuture, malformed IPv4, and ambiguous numeric-looking hosts such as `127.1`, `2130706433`, or `127.0x.0.1` are rejected. This numeric-looking-host restriction is specific to URL checking; direct Scope host checks use the spelling rules above.

The successful value retains the exact five-field `ClientRequest` (`method`, `url`, `headers`, `body`, `timeoutMilliseconds`) and its effective host and port. Query and fragment remain in the saved URL; the fragment is not transmitted. Projection returns that record. Updating a projected record does not update the checked value; a changed request needs another check. Widening changes only its static index.

`Http.RequestCheckError` has `InvalidUrl(String)` for URL forms from which an endpoint cannot be extracted and `Scope(Scope.ScopeError)` for target, condition, port, or membership failures. It has no standard Show implementation. Match its constructors, or convert the error before using `or die`; the inner ScopeError has Show. Sending and preparation failures use `NetworkError`, separately from these pure-check errors.

```benitoite
import Benitoite.Unofficial.Network.Http

function describe(error: Http.RequestCheckError) -> String
  return match error with
    case Http.RequestCheckError.InvalidUrl(message) -> message
    case Http.RequestCheckError.Scope(_) -> "endpoint check failed"
  end match
end function

function main() -> Unit
  ()
end function
```

```output
```

`sendIn` sends the retained request, returns 3xx responses without following redirects, and does not automatically use an environment proxy. An explicit Host header must match the URI and the retained endpoint's effective host and port; a mismatch returns `NetworkErrorKind.InvalidInput`. The program's connection target is the retained endpoint before DNS/OS conversion. DNS traffic and OS TLS intermediate-certificate or revocation lookups can have other destinations outside this static guarantee. `Http.send` keeps its existing automatic redirect behavior and Top scope, including when passed a projected record.
