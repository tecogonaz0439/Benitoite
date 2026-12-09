# Effects

## Purpose and scope

This chapter specifies effect annotations (`uses`) and checking, built-in effects, and user-defined effects and handlers. It covers built-in effects and where they are defined, timing and order of IO, handling of IO failures, the program entry point `main`, built-in functions performing IO, mutable cells, high-impact operations, and user-defined effects and handlers. The first release does not include runtime permission control ("Distinguishing effect types from permission control" below).

## Background

The syntax of `uses` is specified in [Syntax](01-02-syntax.md). Function-type effect sets, expression effects, function-body effect checking, effect variables, and effect subsumption are specified in [Type system](01-06-type-system.md). This chapter specifies what the effect names checked by the type system mean at runtime and the semantics of handlers. Handler syntax is specified in [Syntax](01-02-syntax.md), typing in [Type system](01-06-type-system.md), and formal semantics in [Core calculus and desugaring](01-12-core-calculus.md).

Expression evaluation order and how a program stops on runtime errors are specified in [Evaluation semantics](01-08-evaluation.md).

## Specification

[Decision] Calling an operation as a function also matches arguments by declared parameter names. Explicit arguments are evaluated in source order, and their values are placed into the operation's declared parameter positions before starting the operation. Parameter names written in a handler clause are local bindings of that clause and need not match the operation's contract names. `resume` retains its dedicated single-argument syntax.

### Distinguishing effect types from permission control

[Provisional] Effect types are information for checking before execution which kinds of operations can occur when a function is called. They are a separate mechanism from permission control, which decides at runtime which operations are allowed.

The first-release language implementation has no runtime permission control and guarantees only static checking via effect types. A script can perform any operation allowed by the OS privileges of the user who starts the language implementation. The scope of guarantees is specified in [Security model](../07-quality/07-01-security-model.md).

### Closed scope arguments

[Decision] Standard `File.Read`, `File.Write`, and `Http.Connect` are scoped effects that express target ranges alongside the effect name. `File.Read` and `File.Write` take path ranges, and `Http.Connect` takes host-and-port pair ranges. User effects, `IO.All`, `State`, and other untargeted names cannot take scope arguments and use only the full target range (`Top`). Ranges are static annotations and do not grant runtime permissions.

[Decision] `host` can be declared as a range parameter kind and produces no diagnostic when unused. No standard type or effect is indexed by a `host` range; `endpoint` is a distinct kind. In type aliases, unused ordinary type parameters are errors, whereas unused range parameters are allowed ([Type system, "Type aliases (first release)"](01-06-type-system.md#type-aliases-first-release)).

Rationale: To treat unused `host` range parameters uniformly with unused function type parameters and unused `path` range parameters.

[Decision] A path range is an absolute exact match or subtree, a based exact match or subtree, or `{secrets}`. A subtree ends with `/**` and includes its stem itself. A based range retains its base symbol and the path condition beneath it.

| Notation | Meaning |
|---|---|
| `/data/a`, `/data/**` | Absolute exact match, subtree |
| `{root}`, `{root}/data/**` | Entry root directory itself, subtree beneath it |
| `{cwd}`, `{cwd}/data/**` | Execution working directory itself, subtree beneath it |
| `{home}`, `~`, `~/notes/**` | Range rooted at home directory (`~` is the same as `{home}`) |
| `{work}`, `{tmp}` | Per-run `work` / `tmp` base itself; conditions such as `/data/**` can follow |
| `data/**`, `./data/**`, `.` | Same as `{root}/data/**`, `{root}/data/**`, and `{root}`, respectively |
| `{secrets}` | Per-run list of secret path ranges |

[Decision] For a single-file entry, the entry root directory is the parent of the starting file after resolving symbolic links. For a project entry, it is the selected project directory after resolving symbolic links, even if the starting file is a link to a file in another directory. Relative ranges in imported modules use the same entry root as base. Path base symbols are strictly the fixed symbols in the table above; arbitrary environment variables or custom `{name}` forms are not expanded. `$HOME/a` is a literal relative path. Attaching a suffix to `{secrets}` is disallowed. Runtime `PathBases` values or secret lists cannot be embedded directly in scope annotations.

[Decision] `.` can appear only alone or as leading `./`; internal `.`, `..`, empty segments, redundant trailing `/`, NUL, backslashes, and partial wildcards are rejected. Bare base notation is accepted, whereas `{root}/` and `~/` are rejected. `~user` is rejected. Inputs are not rewritten to strip `..`.

[Decision] In static covering, based ranges are compared only against conditions sharing the same base, and `{secrets}` covers only `{secrets}`. `Top` covers all of them. No covering is recognized across different bases, between based and absolute forms, or between `{secrets}` and any other non-`Top` range, even when they resolve to the same absolute path at runtime. Rationale: To prevent static contracts from depending on path coincidences that vary by execution environment.

[Decision] In a direct call to `Scope.checkPathInAt`, if a known valid pattern and target have different bases, W0406 is emitted. For example, a bare relative form uses `root` as base in a pattern and `cwd` as base in a target. The warning is emitted both when membership depends on base values and when the target fails to match under all valid base values; it is distinct from existing non-membership rejection.

[Decision] Host names take the forms exact match, `*.example.com`, and `**.example.com`, normalizing ASCII uppercase letters to lowercase; the latter two exclude the stem itself. Hosts also accept canonical IPv4, IPv6, and CIDR. IPv4 has four decimal octets and rejects leading zeros other than `0`; malformed all-numeric four-label strings are not reinterpreted as host names.

[Decision] IPv6 accepts only strings matching the chosen canonical form. IPv4-mapped IPv6 keeps the mixed notation `::ffff:192.0.2.1` and is not equated with IPv4. CIDR requires a decimal prefix without leading zeros and zero host bits; maximum prefixes (32 for IPv4, 128 for IPv6) normalize to exact matches. Zone IDs, `IPvFuture`, bracketed IPs, and wildcards with an IP stem are rejected. DNS resolution is not performed. The numerical definition of canonical form follows [Core calculus and desugaring](01-12-core-calculus.md#domain-and-covering-of-operation-target-ranges).

[Decision] Patterns referring to IPv4-mapped IPv6 continue to be treated as IPv6 in the range algebra. However, `Scope.checkHost`, `Scope.checkEndpoint`, and `Http.checkRequestIn` reject addresses in `::ffff:0:0/96` as targets. Exact matches or CIDRs naming only IPv4-mapped ranges are accepted as patterns but match no valid target at these entry points, and W0405 is emitted on such known patterns. Ranges that also include other IPv6 addresses, such as `::/0`, do not emit this warning for this reason. Rationale: To avoid conflating OS handling of IPv4-mapped forms as IPv4 destinations with the range algebra that separates IPv4 from IPv6. Target conditions and failures follow [Standard library](../03-interop/03-06-stdlib.md#scope) and [Network modules](../03-interop/03-09-network.md#client).

[Decision] Ports are integer literals from 0 through 65535, and `80..81` is an inclusive closed interval; lower bound exceeding upper bound is rejected. `443` and `443..443` are the same singleton. Integer radices, underscores, and suffixes follow existing integer literal rules, including suffix-specific range checks.

[Decision] Scoped atoms are distinguished by name and normalized range. Different ranges for the same name, a wider and narrower range, and `Top` and a narrower range are each kept distinct. Explicit duplicate identical atoms — whether within a shorthand or across separate groups — are E0419, pointing to both duplicate elements. Type equality, display, and substitution in types and effect rows preserve ranges.

After replacing range variables via type-alias expansion, atom equality is still determined by name and range. Two atoms that become equal only after substitution are deduplicated into one, whereas one atom covering another is not merged. This deduplication does not alter E0419 checking for explicitly written identical atoms.

[Decision] At positions where subsumption is judged by covering, each required atom must be covered by a single enclosing atom of the same name. A path subtree covers its stem and descendants; host one/many wildcards exclude the stem and cover one-label children and arbitrary positive-depth children, respectively. IPs use same-family exact match or CIDR, ports use closed-interval inclusion, and an endpoint pair covers another when both host and port cover. `Top` covers any closed range of the same name, whereas no non-`Top` covers `Top` (for example, `/data/**` covers `/data/a`, while even `/**` does not cover `Top`). Two port atoms `0..4` and `5..9` do not cover the single atom `0..9`. Where covering applies and where structural preservation remains is specified in [Type system](01-06-type-system.md#effect-subsumption).

[Decision] At a covering-subsumption position, if the upper bound has at least one atom of the same name but no single atom covers the required atom, E0519 is reported, showing the required atom, the same-named atoms in the bound, and the rejection reason: `unknownSource` if the required range is `Top`, `atomicCoverOnly` if the required range is non-`Top` closed and the bound contains two or more non-`Top` closed atoms of the same name, and `notCovered` otherwise. `atomicCoverOnly` notes that no single atom covers the required range and that covering by a union of multiple atoms is not judged, without claiming that the union would cover it. When the bound contains no atom of the same name, existing E0501 (functions), E0502 (lambdas), and E0401 (structural type mismatch) are preserved.

A diagnostic stating that range subsumption could not be verified does not conclude that the operation's target is definitely out of range. Suggestions distinguish between using scoped entry points with checked values covered by the original contract and explicitly widening the `uses` contract: for example, when using `Top`-scoped `File.readText` under `File.Read["/**"]`, preserving the contract means annotating a checked value's type with the range and passing it to `File.readTextIn`, whereas omitting scope arguments (`File.Read`) widens the contract to allow `Top`.

```text
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.Network.Http

function declared() -> Unit uses File.Write["/data/a/**", "/data/b/**"], Http.Connect["a.example", 443, "192.168.1.0/24", 80..81]
  ()
end function
```

This example shows annotation acceptance and shorthand syntax; it is not an example of operations for which type checking establishes path or endpoint membership.

[Decision] `File.readTextIn` and `readBytesIn` are operations of `File.Read`; `File.writeTextIn`, `appendTextIn`, `writeBytesIn`, and `appendBytesIn` are operations of `File.Write`. These six operations act on the same path held by their first argument `Scope.PathIn[R]` and also use that type's range `R` in the operation's effect. Existing `File` operations taking `String` have range `Top`. Completely handling `File.Read` requires clauses for all 13 operations including the two new ones, and completely handling `File.Write` requires clauses for all 16 operations including the four new ones; partial handlers covering only legacy operations leave the effect unhandled.

[Decision] `Http.sendIn` is an operation of `Http.Connect` using the same request and endpoint held by its first argument `Http.RequestIn[H,P]` and using the same endpoint range in its effect. It does not follow redirects and returns `3xx` responses. `Http.get` and `Http.send` have range `Top` and preserve automatic redirect following. Completely handling `Http.Connect` requires clauses for both `send` and `sendIn` (`get` is an ordinary function calling `send`); a partial handler with only a legacy `send` clause leaves `Http.Connect` unhandled.

### File-level effect declarations

[Decision] Effects written in `uses` in the [file header](01-02-syntax.md#file-header) are merged into the outermost effect row of every top-level function declaration directly in that file, including public functions, `main`, `@test`, `@external`, and `@builtin` functions. There is no restriction on which kinds of effects can be declared. Rationale: To keep the uniform addition visible in function types without exceptions by entry point or attribute.

[Decision] File-level effects are not added to type class method declarations, implementation methods, lambdas, function types inside parameters or return types, effect operation declarations, constants, handler clauses, local function values, or internally generated accessors; they are added to generated functions written as ordinary top-level functions.

[Decision] Explicit duplicates within each list remain existing errors, while merging between the individual and file lists takes the set union. Identical failure types are merged by identity after type alias expansion, and differing failure types are E0514. `IO.All` expands as usual. Row variables alongside a merged `Fail` also require `NoFail`. A function declaring `State` retains `State` in its type even when it uses only dedicated local builder operations.

[Decision] Visibility, entry-point, external-function, higher-order function, and purity rules apply to the merged contract. Handling inside the body of `main` or `@test` does not cancel a declared upper bound added from the file header. Diagnostics caused by a file-level addition point to the source span of the added file-level effect.

[Decision] A file-level declaration in an imported file is not re-applied to functions in the importer; imported functions are checked using their already-merged types under the ordinary rules for calls and function values.

### Built-in effects

[Decision] External operations and mutable cell operations are split into fine-grained built-in effects. Rationale: Substituting built-in operations with handlers for testing requires the unit of substitution to appear as an effect in types, and so that a function's type shows whether it only reads files or can launch external commands.

[Decision] Effects are declared inside modules and qualified by module name from other modules. Built-in effects are declared in the following standard library modules. IO modules live under `Benitoite.IO` and modules performing network operations under `Benitoite.Network`; neither can be used without `import`.

| Module | Effect | Operations represented |
|---|---|---|
| `Benitoite.IO.Console` | `Console.Write` | Writing to stdout and stderr |
| `Benitoite.IO.Console` | `Console.Read` | Reading from stdin |
| `Benitoite.IO.File` | `File.Read` | Reading files and directories |
| `Benitoite.IO.File` | `File.Write` | Creating, writing, deleting, and moving files and directories |
| `Benitoite.IO.Process` | `Process.Run` | Launching external commands and executing commands via shell |
| `Benitoite.IO.Process` | `Process.Exit` | Terminating the process with a specified exit status |
| `Benitoite.IO.Process` | `Process.Environment` | Reading command-line arguments, environment variables, working directory, and starting script directory |
| `Benitoite.IO.Clock` | `Clock.Time` | Reading time and waiting for time to elapse |
| `Benitoite.IO.Random` | `Random.Generate` | Generating random numbers |
| `Benitoite.Network.Http` | `Http.Listen` | Listening for HTTP connections, accepting requests, and sending responses |
| `Benitoite.Network.Http` | `Http.Connect` | Connecting to HTTP servers and sending requests |
| `Benitoite.Log` (unofficial prelude) | `Log` | Explicit structured log `emit` and `enabled` |
| `Benitoite` (prelude) | `State` | Mutable cells ("Mutable cells (first release)" below), task-group operations, and awaiting tasks (`Task.await`; [Concurrency](01-11-concurrency.md)) |

Effect names in the table are shown as written after importing each module (`uses Console.Write` after `import Benitoite.Unofficial.IO.Console`). Importing is also required to write a module's effects in `uses`.

[Decision] Modules declaring built-in effects (those in the table plus `Benitoite.IO` and `Benitoite.Assert` below) cannot be imported with an `as` alias ("Modules and imports (first release)" in [Names, scope, and modules](01-03-names-modules.md)), so built-in effect names in `uses` cannot be disguised under another name. Whether a module is subject to this rule is determined by whether it declares built-in effects, not by spelling. Rationale: To prevent aliases from falsifying the `uses` clauses users inspect before execution ("What each mechanism guarantees" in [Security model](../07-quality/07-01-security-model.md)).

[Decision] Each module's IO functions are operations of that module's effect (`Console.writeLine` is an operation of `Console.Write`). They can be handled by handlers, and if no handler handles them, the language implementation performs them ("User-defined effects and handlers (first release)" below). `State` has no operations and cannot be handled by handlers; `Reference` and `TaskGroup` functions, `Task.await`, and resource release functions (such as `File.closeReader`; [Resource management](01-10-resources.md)) are built-in functions carrying `State`.

[Decision] The only effect declared by prelude module `IO` (`Benitoite.IO`) is `All`, which bundles prelude `State` and all built-in effects declared by modules under `Benitoite.IO`. `uses IO.All` means the same as listing all those effects in `uses`, and requires no `import`. Below in this chapter, "IO" refers to operations of effects included in `IO.All`.

[Decision] Effects of modules under `Benitoite.Network` (network effects) are excluded from `IO.All`. Rationale: Network operations touch resources outside the machine running the script, differing in impact scope from local-machine operations (console, files, processes, environment variables, clock, randomness). Network effects are also built-in effects, and their operations (network operations) can be handled by handlers just like IO. A function using both IO and network writes `uses IO.All, Http.Connect` or similar. The first release has no bundle effect for network effects. IO and network operations together are called external operations.

[Decision] `IO` is a prelude module name, not an effect. Writing `uses IO` is an error suggesting `uses IO.All`.

[Decision] The built-in effect `Assert.Check` representing test expectation checks is declared in prelude module `Assert` and excluded from `IO.All`. Its operations are specified in [User program testing](../06-tooling/06-04-test-runner.md).

[Decision] The language implementation identifies built-in modules and effects by their identity under `Benitoite` rather than by spelling; a user module declaring an effect with the same spelling is not treated as a built-in effect.

[Provisional] Each standard library function carries only the effects corresponding to the operations it performs. When the body of a function annotated `uses IO.All` uses only a subset of `IO.All`, the language implementation warns showing the set of effects actually used by the body.

The following are not included in any effect:

- Runtime errors (integer overflow, division by zero, and so on); whether a function can raise runtime errors is expressed in neither types nor effects ([Error handling](01-09-errors.md)).
- Non-termination.
- Exhausting language-implementation resources such as memory.

Because mutable cell operations carry `State`, a pure function's ([Type system](01-06-type-system.md)) result depends solely on its arguments: apart from resource exhaustion ([Evaluation semantics](01-08-evaluation.md)), calling it twice with the same arguments returns the same value if both return. If either stops with a runtime error, which runtime error occurs can depend on task-switching order for tasks started inside the function via `Task.all` or `Task.allOk` ([Concurrency](01-11-concurrency.md)).

[Decision] `Log` is a built-in effect excluded from `IO.All`. `uses Log` refers to the standard internal declaration `Log.Log`; only this declaration matching standard registration may share its name with its module. User same-name declarations and `as` aliases on built-in effect modules remain forbidden. Bodies using `Log` undergo ordinary effect-subsumption checking.

### Timing and order of IO

[Decision] IO occurs when a call to a function performing IO is evaluated. There is no type (such as `IO[T]`) constructing IO computations as values; functions with external effects are called like ordinary functions.

[Provisional] The rules for timing and order of IO are as follows:

- Each evaluation of a call performs that function's IO once.
- Evaluating a lambda expression does not perform its body's IO; the body's IO occurs when the lambda is called.
- Multiple IO actions occur in the evaluation order of the expressions containing them ([Evaluation semantics](01-08-evaluation.md)).

Network operations likewise occur when calls are evaluated and follow the rules of this section.

[Provisional] Within stdout and within stderr separately, written contents appear in the order of write calls; relative ordering between stdout and stderr is not guaranteed. When a program terminates normally, when `main` returns `Result.Error`, or when execution stops due to a runtime error or resource exhaustion, all output written so far must be flushed before exiting — except when writing itself fails (next section) or the execution environment exhausts a resource for which the language implementation sets no limit ("Resource exhaustion" in [Evaluation semantics](01-08-evaluation.md)), in which case some written output can go unflushed.

### IO failures

[Decision] IO functions that can fail due to external state return `Result[T, IOError]`. Network functions return `NetworkError` rather than `IOError` ("Kinds of network failures (first release)" in [Error handling](01-09-errors.md)). `IOError` is a prelude type exposing no constructors and cannot be destructured with patterns.

[Decision] `IOError` is a built-in opaque type belonging to neither basic types nor algebraic data types. `IOError` and types containing it (such as `Result[String, IOError]`) are not equality types and cannot be compared with `=` or `<>` ("Equality types" in [Type system](01-06-type-system.md)). Rationale: Equality between `IOError` values is not well-defined. Inspect failures via `IOError.kind`, convert to a string via `IOError.message`, or branch on `Result.Ok`/`Result.Error` with `match`.

[Provisional] The following function is defined for `IOError`:

| Function | Type | Value |
|---|---|---|
| `IOError.message(e)` | `function(e: IOError) -> String` | Human-readable string describing the failure reason |

The exact wording of `message` is unspecified and can change across versions, so it is not a means to classify failures; use `IOError.kind` ([Error handling](01-09-errors.md)).

[Provisional] Failure when writing to stdout or stderr is a runtime error (write failure); write functions do not return `Result`.

[Decision] Write failure may be detected after the write function call rather than at the call site. Rationale: Because the language implementation buffers writes and flushes them in batches, failure is not known until flushing. Upon detection, the language implementation stops with a write-failure runtime error carrying no source span, without undoing evaluations or IO performed up to detection. Detection occurs at latest during flushing before program exit; flush timing is specified in implementation design ([Runtime](../02-impl/02-09-runtime.md)), and shutdown steps in "Stopping on runtime errors" in [Evaluation semantics](01-08-evaluation.md).

`Result.Error` is handled with `match`, prelude `Result` functions, or prefix `try` returning `Result.Error` to the caller ([Error handling](01-09-errors.md)).

### Strings received from outside

[Decision] Operations receiving external bytes as `String` do not replace or drop invalid UTF-8 byte sequences. If a file's contents are not valid UTF-8, `File.readText` returns `Result.Error`. Command-line arguments are specified in the next section.

### Program entry point

[Decision] The program entry point is the zero-argument top-level function `main` in the starting module ([Names, scope, and modules](01-03-names-modules.md)). The return type of `main` must be `Unit` or `Result[Unit, String]`.

[Provisional] `main` must additionally satisfy:

- No type parameters and no effect variables.
- Its effects are any subset of built-in effects in `IO.All`, network effects, and `Log` (`uses IO.All`, `uses File.Read, Console.Write`, `uses IO.All, Http.Listen`, or no `uses`). User-defined effects must be handled inside `main`. `Assert.Check` cannot be included.

Absence of `main` or violation of the conditions above is a type error.

The following example shows the shape of `main` and returning `Result.Error` to report failure. Because it omits imports and writes `uses IO`, it is an error as written; in real scripts, import `Console` and `File` and write `uses IO.All` (or `uses File.Read, Console.Write`).

```text
function main() -> Result[Unit, String] uses IO
  return match File.readText("input.txt") with
    case Result.Ok(text) ->
      Console.writeLine(Integer.toString(List.length(String.lines(text))))
      Result.Ok(())
    case Result.Error(e) -> Result.Error(IOError.message(e))
  end match
end function
```

[Provisional] When running a program, the language implementation proceeds in this order:

1. Validate command-line arguments; if any is not valid UTF-8, report a diagnostic identifying that argument's position and exit with a failure exit status without calling `main`.
2. Call `main` once.
3. Exit according to `main`'s return value:

| How `main` finishes | Language implementation behavior |
|---|---|
| Returns `()` | Exit with a success exit status |
| Returns `Result.Ok(())` | Exit with a success exit status |
| Returns `Result.Error(msg)` | Write `msg` and a newline to stderr and exit with a failure exit status |
| Stops with runtime error or resource exhaustion | As specified in [Evaluation semantics](01-08-evaluation.md) |

Concrete exit status values and how command-line arguments are passed to scripts are specified in [CLI](../06-tooling/06-01-cli.md).

[Decision] `try e or die` carries standard `Process.Exit` and performs the standard exit operation on failure. Writing `uses Process.Exit` requires the ordinary `Process` import; internal standard references do not add user names. Host exit reporting does not require `Console.Write`. Handler handling and `uses` subsumption follow ordinary operation rules ([Error handling](01-09-errors.md#termination-action-on-failure)).

### Built-in functions that perform IO

[Provisional] Basic IO functions are specified below. They belong to modules under `Benitoite.IO` and require `import`. Each function is an operation of the effect written in its `uses`.

| Function | Type | Behavior |
|---|---|---|
| `Console.write(text)` | `function(text: String) -> Unit uses Console.Write` | Write `text` to stdout |
| `Console.writeLine(text)` | `function(text: String) -> Unit uses Console.Write` | Write `text` and a newline to stdout |
| `Console.writeErrorLine(text)` | `function(text: String) -> Unit uses Console.Write` | Write `text` and a newline to stderr |
| `File.readText(path)` | `function(path: String) -> Result[String, IOError] uses File.Read` | Read the entire file at `path` as a UTF-8 string |
| `Process.arguments()` | `function() -> List[String] uses Process.Environment` | Return the list of command-line arguments |

- Newline is a single U+000A character.
- `File.readText` returns `Result.Error` if the file does not exist, lacks read permission, is a directory, or is not valid UTF-8. Relative paths are resolved against the working directory at launch. A leading BOM (U+FEFF) in file contents is not stripped.
- `Process.arguments()` excludes the script file path and contains only the arguments passed to the script in order.

[Decision] When multiple runs occur inside one language-implementation process (the test runner), the per-run base directory is treated as that run's working directory; "the working directory at launch" in this chapter and [IO modules](../03-interop/03-07-io-modules.md) is read as that base directory, and `Process.workingDirectory` returns it.

[Decision] `Benitoite.IO.Process` provides a function returning the starting script's directory:

| Function | Type | Behavior |
|---|---|---|
| `Process.scriptDirectory()` | `function() -> String uses Process.Environment` | Return the absolute path of the directory containing the starting script file |

- The returned path is a symlink-resolved absolute path independent of the working directory at launch.
- Files colocated with the script are accessed via paths built from this path.

[Provisional] The following functions read and write byte sequences (`Bytes` in [Standard library](../03-interop/03-06-stdlib.md)):

| Function | Type | Behavior |
|---|---|---|
| `File.readBytes(path)` | `function(path: String) -> Result[Bytes, IOError] uses File.Read` | Read the entire file at `path` as bytes without character-encoding interpretation |
| `File.writeBytes(path: path, content: content)` | `function(path: String, content: Bytes) -> Result[Unit, IOError] uses File.Write` | Create or replace the file at `path` with `content` |

- Failure conditions of `File.readBytes` are the same as `File.readText` except for character encoding.

The full list of IO module functions (stdin reading, file and directory operations, file resource types, environment variables, launching external commands, clock, random numbers, and so on) is specified in [IO modules](../03-interop/03-07-io-modules.md); the functions in this section are included there.

### Mutable cells (first release)

[Provisional] The prelude defines the following functions for mutable cells `Reference[T]`. Their effect is the prelude effect `State`. These are built-in functions carrying `State`, not effect operations, and cannot be handled by handlers.

| Function | Type | Behavior |
|---|---|---|
| `Reference.new(value)` | `function[T](value: T) -> Reference[T] uses State` | Create a new cell holding `value` |
| `Reference.get(reference)` | `function[T](reference: Reference[T]) -> T uses State` | Return the current value in `reference` |
| `Reference.set(reference: reference, value: value)` | `function[T](reference: Reference[T], value: T) -> Unit uses State` | Replace the value in `reference` with `value` |
| `Reference.update(reference: reference, f: f)` | `function[T](reference: Reference[T], f: function(value: T) -> T) -> Unit uses State` | Replace the value in `reference` with `f` applied to it (`f` has no effects) |

- Cells can be passed as values; all references to the same cell share state, so writes through one are visible through another.
- `Reference.get` returns the last value written by `Reference.set` (or the initial value passed to `Reference.new`).
- Because cell operations do not touch external state, IO failures do not occur.
- Cells may be shared across concurrent tasks; each cell operation is atomic, and no other task accesses the cell between the read and write of `Reference.update` ([Concurrency](01-11-concurrency.md)).
- No extra typing rule (such as value restriction) is added for mutable state, because local bindings are never polymorphic and top-level values are restricted to constant-expression constants that take no type parameters and cannot call `Reference.new` ("Mutable state (first release)" in [Type system](01-06-type-system.md)).

```text
function countNonEmpty(lines: List[String]) -> Integer uses State
  bind n <- Reference.new(0)
  List.forEach(xs: lines, f: lambda(value)
    if String.trim(value) <> "" then Reference.set(reference: n, value: Reference.get(n) + 1) end if
  end lambda)
  return Reference.get(n)
end function
```

[Decision] Dedicated local declarations and operations of `StringBuilder`, `ListBuilder`, and `BytesBuilder` do not themselves add `State`. Effects of ordinary arguments are preserved, as is `State` from ordinary `Reference` and resource release; `State` is never subtracted from effect sets ([Type system](01-06-type-system.md#function-local-builders)).

### High-impact operations (first release)

[Decision] Launching external commands, terminating the process with a specified exit status, and writing files are performed by functions carrying `Process.Run`, `Process.Exit`, and `File.Write`, respectively. Functions whose effect sets omit them do not perform those operations. These functions take no capability value, nor does `main` take parameters. Rationale: Capability values can be captured in lambdas, hiding from a function's type whether it can perform the operation; expressing them as effects makes them readable from types and replaceable with handlers in tests. The scope of guarantees is specified in [Security model](../07-quality/07-01-security-model.md).

[Provisional] Rules for high-impact operations are as follows:

- Functions launching external commands (`Process.run`, and so on) and shell execution (`Process.shell`) live in `Benitoite.IO.Process`; names and types are specified in "Process" in [IO modules](../03-interop/03-07-io-modules.md).
- `Process.exit`, which terminates the process with a specified exit status, lives in `Benitoite.IO.Process` ("Process" in [IO modules](../03-interop/03-07-io-modules.md)). It stops evaluation, releases all open `with` resources in all tasks ([Concurrency](01-11-concurrency.md)) from the innermost scope outward ([Resource management](01-10-resources.md)), flushes all output, and exits with the specified status. Release failures are reported to stderr (excluding resource types whose release failure is not a runtime error; "Release failure" in [Resource management](01-10-resources.md)) without altering the exit status; flush failures are likewise reported without altering the exit status.

```text
import Benitoite.Unofficial.IO.Process

function tagRelease(tag: String) -> Result[Unit, String] uses Process.Run
  bind output <- try Process.run(Process.command(program: "git", arguments: ["tag", tag])) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
  return match Process.Output.exitCode(output) with
    case 0 -> Result.Ok(())
    case otherCode -> Result.Error(Process.Output.standardError(output))
  end match
end function

function main() -> Result[Unit, String] uses Process.Run
  return tagRelease("v1.0")
end function
```

Because `Process.run` returns `Result.Ok` even when the command exits with a non-zero exit status, this example inspects the exit status and turns failure into `Result.Error` ([IO modules](../03-interop/03-07-io-modules.md)).

### User-defined effects and handlers (first release)

[Decision] Users can declare effects and handle their operations with handlers. An effect is declared inside a module, and its operations are functions of that module. Syntax is specified in "Effect declarations and handlers (first release)" in [Syntax](01-02-syntax.md).

The following example declares and uses effect `Log` within a single file, writing both the effect `Log` and operation `write` unqualified in the same module:

```text
import Benitoite.Unofficial.IO.Console

effect Log
  function write(message: String) -> Unit
end effect

function process(items: List[String]) -> Integer uses Log
  List.forEach(xs: items, f: lambda(value) write("item: " + value))
  return List.length(items)
end function

function main() -> Unit uses Console.Write
  bind count <- handle
    process(["a", "b"])
  with
    case write(message) ->
      Console.writeLine(message)
      resume(())
  end handle
  Console.writeLine(Integer.toString(count))
end function
```

If the same effect is declared as `public effect Log` in `Logging.bnt` under the root, importers write `Logging.Log` for the effect, `Logging.write` for the operation, and `case Logging.write(message) ->` in handler clauses.

[Provisional] Rules for effect declarations and operations are as follows:

- An effect declaration consists of an effect name and a list of operations. An operation has a name, parameters, and a return type, and may have type parameters; operations have no `uses`, and effects have no type parameters.
- Operations are functions of the declaring module and follow ordinary function naming rules (`write(args)` in the declaring module, `Logging.write(args)` from other modules). Calling an operation raises that effect. Operation names share the same namespace as other functions in the module, so declaring a function and an operation with the same name is an error.
- Operations of built-in effects are the IO functions of the standard library module declaring that effect (`Console.writeLine`, `File.readText`, and so on).
- Effect names are uppercase names usable in `uses` (`Log` in the declaring module, `Logging.Log` from other modules). Users cannot declare an effect with the same name as its module, with `Log.Log` matching standard registration as the sole exception. An effect marked `public` and its operations are usable from other modules ([Names, scope, and modules](01-03-names-modules.md)).

[Provisional] The semantics of `handle body with case op(args) -> clause ... end handle` are as follows. Operation names after `case` use the same form as in expression calls (`case write(message) ->`, `case Logging.write(message) ->`, `case Console.writeLine(s) ->`).

- Evaluate `body`. When an operation is called during evaluation of `body`, the innermost handler with a clause for that operation handles it, binding the call's arguments to the clause's parameters.
- Evaluating `resume(v)` inside the clause supplies `v` as the operation call's result and resumes the continuation of `body`. Further operations called in the resumed continuation are handled by the same handler (deep handler). The value of `resume(v)` is the value of the `handle` expression after the continuation finishes.
- If `body` finishes with a value, that value is the value of the `handle` expression. If a clause finishes with a value, that value is the value of the `handle` expression.
- Clauses execute outside the handler; operations called inside a clause are handled by outer handlers.
- `return` and `try` inside a clause exit the function call enclosing `handle`.
- Tasks started inside the body of `handle` inherit the handler; when an operation called inside a task is handled by an inherited handler, the clause must be tail-resumptive ("Tasks and handlers" in [Concurrency](01-11-concurrency.md)).

[Decision] Only effect names for which all operations have clauses and that have no base-issuer function are removed from the protected body's effects. Because `Process.Environment` has `Process.pathBases` as a base issuer, even handling all four operations does not remove it. Atoms of the handled name are removed regardless of range, while effects of the clauses themselves remain visible outside — including IO performed by a clause on another target of the same effect name. Clause parameter ranges and removed atoms are chosen from the final protected body's effects after type inference of the enclosing function finishes ([Type system](01-06-type-system.md#typing-effect-declarations-and-handlers-first-release)).

[Decision] A continuation can be resumed at most once:

- `resume` can be called only directly inside a clause; it cannot be called from a lambda or `lazy` body inside a clause. Rationale: Lambda and `lazy` values can escape the clause, allowing the continuation to resume after the clause ends and making it impossible to define when to discard continuations and release resources.
- Calling `resume` a second time within one execution of a clause is a runtime error (second resumption of continuation).
- When a clause finishes without calling `resume` (by returning a value, exiting the function via `return` or `try`, or stopping with a runtime error), the continuation of `body` is discarded: open `with` resources in `body` are released from the innermost scope outward ([Resource management](01-10-resources.md)), and unfinished tasks started in `body` are cancelled ([Concurrency](01-11-concurrency.md)).

[Provisional] Operations of built-in effects can also be handled with `handle`. However, `State` has no operations, so naming a `State`-typed function (mutable cell and task-group functions, `Task.await`, or resource release functions) in a `case` clause is an error. Built-in operations handled by no handler are actually performed by the language implementation.

[Provisional] Handlers allow tests to substitute built-in operations. The following example tests a file-reading function without reading a real file:

```text
import Benitoite.Unofficial.IO.File

function readPort(path: String) -> Result[Integer, String] uses File.Read
  bind text <- try File.readText(path) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
  return Integer.parse(String.trim(text)) |> Option.okOr(o: _, error: "not a number")
end function

function portIsRead() -> Boolean uses File.Read
  bind result <- handle
    readPort("app.conf")
  with
    case File.readText(path) ->
      resume(Result.Ok("8080"))
  end handle
  return result = Result.Ok(8080)
end function
```

Although the `handle` in `portIsRead` does not handle all operations of `File.Read`, `File.readText` is the only `File.Read` operation called by the body, so unhandled operations are never called. In types, partially handled effects are not removed ([Type system](01-06-type-system.md)), so `portIsRead` still needs `uses File.Read`. Test authoring and the test runner are specified in [User program testing](../06-tooling/06-04-test-runner.md).

### Typed failures

[Decision] `Benitoite.Unofficial.Failure` provides the standard effect `Failure.Fail[E]` and operation `Failure.raise[T, E](error: E) -> T uses Failure.Fail[E]`. It is not in the prelude and must be imported explicitly; it is distinguished from user definitions of the same spelling by declaration identity. `E` can be any value type and requires no equality, key, or `Show` constraint.

[Decision] A single source effect set must not contain two `Fail` atoms with different error types. When merging, `E` is unified as an invariant type, reporting E0514 on mismatch. No implicit union of error types or conversion to `String` is performed. Checking extends inside instantiated types across function/method/built-in values, calls, pipes, partial application, branch results, and expected types.

[Decision] For every `uses` across a signature, any row variable placed alongside an explicit `Fail` receives an internal `NoFail` condition, including inside parameter and return function types and inside `Fail`'s error type. The condition is stored in the type scheme and instantiated at calls and value references. A `NoFail` row can be instantiated only with sets containing no `Fail` or rows carrying a declaration-derived `NoFail`. A standalone row variable may contain `Fail`, so ordinary `List.map` can propagate `Fail`. `NoFail` must not be additionally inferred from function bodies; missing `NoFail` is E0515. The condition is displayed as `Rest excludes Failure.Fail`.

[Decision] A `Fail` `handle` has exactly one `raise` clause and cannot be mixed with ordinary operation clauses. The body's `Fail` error type `E` is fixed at the boundary, while only the operation's result type `T` becomes a fresh rigid type in the clause. The clause's `error` has type `E`, and the clause result has the `handle`'s result type; failure to determine `E` is E0517. The body's permitted effects are `Fail[E] ∪ Rest` where `Rest` must satisfy `NoFail`; the outer effects are `Rest` union the clause's effects. If the clause itself raises a failure of another type, that `Fail` remains visible outside.

[Decision] At runtime, the innermost `raise` clause is selected and the saved continuation is discarded without resuming; error types are not compared at runtime. Nested handlers of the same type are caught by the inner handler, while nested handlers of different types let the outer handler use the result produced by the inner handler. Latent effects inside a returned function type are not removed by catching. Unhandled `Fail` cannot remain on `main` or test functions.

### Runtime permission control (server mode)

The first-release language implementation has no runtime permission control and guarantees only static checking via effect types ("Distinguishing effect types from permission control" above).

### Effects of external functions

[Decision] External functions are restricted to component functions with no imports. If the declared parameter or return types contain an external type, the merged effect of individual and file-level declarations must be exactly `State`, and no other effect can be added; aliases are expanded and external types inside collections, records, and sum types are included. Functions whose signatures contain no external types are pure, cannot write individual `uses`, and cannot receive file-level effects. Rationale: Functions passing external types can hold state across calls so results for the same arguments can depend on earlier calls.

Matching requirements are specified in [External functions](../03-interop/03-10-external-functions.md).

### Displaying effects and permissions of external libraries (after first release)

Effects of external functions are limited to pure or `State` ("Effects of external functions" above). There is no mechanism to display effects declared by a library wrapping external commands or services separately from built-in effects. Because effects handled by handlers do not appear in `main`'s type, when such a library calls `Process.run` in its default handler, only `Process.Run` remains in `main`'s type.

### Secret values and effects (after first release)

The first release has no type representing secret information (API keys, access tokens, passwords, and so on) and no effect for handling secrets. Because secrets are handled as `String` values, scripts can write them to stdout or logs.
