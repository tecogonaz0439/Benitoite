# Standard library

## Purpose and scope

Specifies the standard library namespace and prelude scope, the distinction between standard modules and unofficial modules, prelude types and functions, standard type classes, persistent collections, and how standard library source is written. For persistent collections, in addition to public APIs and user-facing rules (equality comparison, iteration order), this chapter also covers implementation design (chosen data structures and internal representations, structural sharing rules, complexity targets per operation, and tested invariants). Representing and passing values on the VM is covered in [Virtual machine](../02-impl/02-08-vm.md), and memory lifetime management in [Runtime](../02-impl/02-09-runtime.md).

Modules performing IO (under `Benitoite.IO`) are specified in [IO modules](03-07-io-modules.md), pure modules handling text and data (`Benitoite.Path`, `Benitoite.Json`, etc.) in [Text and data processing](03-08-text-and-data.md), and modules performing network operations in [Network modules](03-09-network.md). How the standard library is built (the division between built-in functions and source, and the Rust crates used) is specified in [Library structure](03-01-library-structure.md). The first release has no mechanism (packages) for providing libraries outside the standard library.

## Background

Basic-type operators, position-based string functions, and type conversion functions are specified in [Basic types semantics](../01-spec/01-04-types-basic.md), the semantics of IO functions in [Effects](../01-spec/01-07-effects.md), and the list of IO module functions in [IO modules](03-07-io-modules.md). This chapter provides the function listings including those and specifies the semantics of the remaining functions. Every standard library name is used qualified by its module name ([Names, scope, and modules](../01-spec/01-03-names-modules.md)).

Standard library functions consist of built-in functions implemented in the language implementation's implementation language (Rust) and standard library source functions written in Benitoite ([Name resolution and module loading](../02-impl/02-04-resolver.md)). Which method implements a function has no bearing on whether it belongs to the prelude. Functions taking functions as arguments are in principle defined in standard library source (Σ in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md)). The exceptions are task-spawning functions (`Task` and `TaskGroup`; [Concurrency](../01-spec/01-11-concurrency.md)) and `Reference.update` implemented with a dedicated instruction, which are implemented as built-in functions.

## Specification

[Decision] Known constant arguments to `Regex.compile` receive additional checking on direct calls to the standard binding. `Result` and runtime checking are preserved. Target call forms and budgets are specified in "Post-body checks" in [Type checker](../02-impl/02-05-typechecker.md), and the API in "Regex" in [Text and data processing](03-08-text-and-data.md).

Notation such as `f(a, b)` in function-summary tables indicates a function and its parameters. In actual code, ordinary functions taking two or more arguments are called with named arguments using the declared parameter names.

[Decision] Outer contract names of standard functions are governed by the `.bnt` declarations in the standard library. Callbacks inside types use `value` for a single value, `acc, value` for folds, `key, value` or `acc, key, value` for `Map`, `error` for failure values, `request` for HTTP, and `matched` for `Regex`. Record accessor functions use `value`. Existing public names such as `Integer.toString(n)` and type class `show(x)` are preserved; when a higher-order callback's contract names differ, callers adapt with an explicit lambda.

### Scope and naming conventions

[Decision] The prelude includes commonly used string and list operations as well as functions combining `Option` and `Result`. Character-classification functions covering only the ASCII range indicate so in their names (`Character.isASCIIDigit`). Functions relying on Unicode character properties are specified in "Character" below.

[Decision] Names of standard library types and functions are written as unabbreviated English words (`Integer`, `Boolean`, `Character`, `Console.writeLine`, `Process.arguments`). Rationale: Because scripts are written primarily by LLMs, saving keystrokes offers little benefit, and unabbreviated words make it easier for non-programmer users to infer meaning. Exceptions are `Float` and acronyms that users already encounter as acronyms (next paragraph).

[Decision] Acronyms inside standard library names (IO, UTF-8, ASCII, etc.) are written in all uppercase (`IOError`, `IOErrorKind.InvalidUTF8`, `Character.isASCIIDigit`). However, when an acronym starts a lowercase-initial name, the acronym is written in all lowercase. The language implementation does not enforce this rule on user-chosen names.

[Provisional] Descriptions of standard library types, functions, constructors, and constants are carried in documentation comments (`///`), just like in user modules.

[Provisional] A function's target value (string, list, `Option`, etc.) is placed as its first parameter, so the target can be passed via pipe (`xs |> List.map(f)`).

[Provisional] In the "Type" column of the tables below, `function[T, effect E](a1: A1, …) -> B uses E` is this chapter's notation for function types with type parameters and effect variables, carrying the same meaning as type parameter lists on function declarations ([Syntax](../01-spec/01-02-syntax.md)).

[Provisional] In the tables below, the "Implementation" column indicates whether a function is implemented as a built-in function in Rust ("Built-in") or defined in standard library source ("Source"). This distinction is invisible to users. Functions whose "Runtime error" column is blank never raise runtime errors.

### Namespace and prelude (first release)

[Decision] The standard library is the entire set of modules distributed with the language implementation, placed under the `Benitoite` namespace. The prelude is the part of the standard library usable without `import`.

| Part | Modules, types, and effects | Usage |
|---|---|---|
| prelude | Modules for basic types and their functions (`Integer`, `Float`, `Decimal`, `Byte`, `Character`, `String`, `Boolean`, sized numeric types and their aliases), `List`, `Map`, `Set`, `Bytes`, `ByteOrder`, `Option`, `Result`, `Pair`, `Triple`, `IOError`, `IOErrorKind`, `NetworkError`, `NetworkErrorKind`, `RoundingMode`, `Reference`, `Lazy`, `Task`, `TaskGroup`, `Assert`, `Log`, `SourceLocation`, effect `State`, module `IO` | Can be written as `List.map` without `import`; can also be written as `Benitoite.List.map` |
| Explicit refinement checking | `Benitoite.Refinement` (unofficial) | Requires `import Benitoite.Unofficial.Refinement` |
| Function-local builders | `Benitoite.StringBuilder`, `Benitoite.ListBuilder`, `Benitoite.BytesBuilder` ("StringBuilder" below) | Explicitly import each module and use dedicated annotated `bind` and direct operations |
| Standard type classes | `Benitoite.Trait` ("Standard type classes (first release)" below) | Import with `import Benitoite.Trait` and write `Trait.Monad.flatMap` |
| Typed failures | `Benitoite.Failure` ("Typed failures and Result conversion" in [Error handling](../01-spec/01-09-errors.md#typed-failures-and-result-conversion)) | Import with `import Benitoite.Unofficial.Failure` and use `raise`/`fromResult`/`toResult` |
| Holding conditions and targets | `Benitoite.Scope` ("Scope" below) | Import with `import Benitoite.Unofficial.Scope` and write `Scope.checkHost` |
| Closed integer intervals and `List` length/index checks | `Benitoite.Range` ("Range" below) | Import with `import Benitoite.Unofficial.Range` and write `Range.checkInteger` |
| Non-empty `List` checks | `Benitoite.NonEmptyList` ("NonEmptyList" below) | Explicitly import with `import Benitoite.Unofficial.NonEmptyList` |
| Property trials | `Benitoite.Test.Property` ("Property-based testing" in [User program testing](../06-tooling/06-04-test-runner.md#property-based-testing)) | Import with `import Benitoite.Unofficial.Test.Property` and write `Property.check` |
| Modules performing IO | `Benitoite.IO.Console`, `Benitoite.IO.File`, `Benitoite.IO.Process`, `Benitoite.IO.Clock`, `Benitoite.IO.Random` ([IO modules](03-07-io-modules.md)) | Import with `import Benitoite.Unofficial.IO.Console` and write `Console.writeLine` |
| Modules performing network operations | `Benitoite.Network.Http` ([Network modules](03-09-network.md)) | Import with `import Benitoite.Unofficial.Network.Http` and write `Http.get` |
| Modules handling text and data | `Benitoite.Path`, `Benitoite.Json`, `Benitoite.Json.Codec`, `Benitoite.Regex`, `Benitoite.Csv`, `Benitoite.Time`, `Benitoite.Encoding`, `Benitoite.Hash` ([Text and data processing](03-08-text-and-data.md)) | Import with `import Benitoite.Unofficial.Json` and write `Json.parse` |

- The prelude module `IO` (`Benitoite.IO`) holds only `IO.All`, the effect grouping `State` and the effects of modules under `Benitoite.IO`. Network effects are not included in `IO.All` ([Effects](../01-spec/01-07-effects.md)). Rationale: Network operations touch resources outside the machine running the script and have a different impact scope from local operations (console, files, processes, environment variables, clock, randomness). `uses IO.All` can be written without `import`; calling functions of modules under `Benitoite.IO` requires `import`.
- Only the prelude can be written by full name without `import`. `Benitoite.IO.Console.writeLine` cannot be written without `import`.
- Handling when a user declaration or import has the same name as a prelude item, and the prohibition on importing the top-level `Benitoite` itself, are specified in [Names, scope, and modules](../01-spec/01-03-names-modules.md).

[Decision] The standard modules for sized numeric types `Integer8`, `Integer16`, `Integer32`, `UnsignedInteger16`, `UnsignedInteger32`, `UnsignedInteger64`, and `Float32`, as well as `Integer64`, `Float64`, `UnsignedInteger8`, and `UnsignedInteger` used as aliases/canonical names for the same types, also belong to the prelude. Their type names and module-qualified function names can be used without `import`. Type identity and default display names follow "List of types" in [Basic types semantics](../01-spec/01-04-types-basic.md). Functions of `Integer64`, `Float64`, `UnsignedInteger8`, and `UnsignedInteger` call the same-named functions of `Integer`, `Float`, `Byte`, and `UnsignedInteger64`, respectively, preserving results and stopping conditions. Type class implementations are likewise a single implementation for the same type. Rationale: Aligns type and function names across canonical names and aliases while preserving existing function contracts.

In the first release, among the modules in the table, IO, network, and text-and-data modules are unofficial modules imported under `Benitoite.Unofficial` ("Standard modules and unofficial modules (first release)" below). In the table above, the "Modules" column gives module names, while the "Usage" column and the following example give import names.

```text
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  bind doubled <- List.map(xs: [1, 2, 3], f: lambda(value) return value * 2)
  Console.writeLine(Integer.toString(List.length(doubled)))
end function
```

### Standard modules and unofficial modules (first release)

[Decision] Every standard library module has one of two statuses: "standard" or "unofficial". Unofficial modules are modules whose implementations have not yet been reviewed by the designer and whose names, types, or behavior can change as a result of review. Status is decided per module; functions of a single module are not split across the two statuses. The first release has no official libraries distributed separately from the standard library (official add-on libraries).

| Status | Modules | How to import |
|---|---|---|
| Standard | All prelude modules except `Log` and `SourceLocation` (the prelude row in "Namespace and prelude (first release)" above), plus `Benitoite.Trait`, `Benitoite.StringBuilder`, `Benitoite.ListBuilder`, `Benitoite.BytesBuilder` | Prelude is used without `import`; others are explicitly imported per module |
| Unofficial | `Benitoite.Log`, `Benitoite.SourceLocation`, `Benitoite.Scope`, `Benitoite.Refinement`, `Benitoite.Range`, `Benitoite.NonEmptyList`, `Benitoite.Test.Property`, `Benitoite.Failure`, `Benitoite.IO.Console`, `Benitoite.IO.File`, `Benitoite.IO.Process`, `Benitoite.IO.Clock`, `Benitoite.IO.Random`, `Benitoite.Network.Http`, `Benitoite.Path`, `Benitoite.Json`, `Benitoite.Json.Codec`, `Benitoite.Regex`, `Benitoite.Csv`, `Benitoite.Time`, `Benitoite.Encoding`, `Benitoite.Hash` | Imported with `Unofficial` inserted after `Benitoite` (`import Benitoite.Unofficial.IO.Console`) |

- After importing an unofficial module, usage is identical to standard modules: qualify with the last segment of the name (or the alias given via `as`), such as `Console.writeLine`, `uses Console.Write`, and `File.Reader`. Unofficial modules are placed in the prelude only for `Log` and `SourceLocation` as an exception.
- Writing `import Benitoite.IO.Console` for an unofficial module or `import Benitoite.Unofficial.Trait` for a standard module is in both cases an error for importing a module absent from the standard library. The diagnostic offers the correct import name for that version as a suggestion ("Standard library namespace and prelude (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)).
- This chapter and other chapters (`01-spec`, `03-01`, `03-07`–`03-09`, etc.) write unofficial modules by their names without `Unofficial` (`Benitoite.IO.Console`). Module identity, matching of built-in types and effects by the language implementation, and placement of standard library source ("Writing standard library source" below) all use this name. `Benitoite.Unofficial.IO.Console` is the import name while the module is unofficial.
- Unofficial modules also follow the semantics specified in the design documents, and like standard modules do not change in patch versions ("Compatibility policy" in [Distribution](../05-platform/05-01-distribution.md)).
- The types of prelude `Task` functions (`Task.race` and `Task.withTimeout`) include effect `Clock.Time` from unofficial module `Benitoite.IO.Clock` ([Concurrency](../01-spec/01-11-concurrency.md)). This is the only place where a standard module depends on an unofficial module.

```text
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  Console.writeLine(String.toUppercase("done"))
end function
```

In this example, `String.toUppercase` is a prelude (standard) function, and `Console.writeLine` is a function of an unofficial module.

### Common rules for functions taking functions

[Provisional] Functions taking functions as arguments obey the following rules:

- They invoke the passed function once per element from first to last, never calling it twice for the same element. When the passed function performs IO, that IO occurs in this order.
- `List.any`, `List.all`, and `List.find` stop invoking the function on remaining elements once the result is determined.
- If a runtime error occurs while calling the passed function, execution stops there ([Evaluation semantics](../01-spec/01-08-evaluation.md)).
- Their types represent the passed function's effects with an effect variable `E` and carry that same `E` as their own effects.

[Provisional] Standard library source functions do not use non-tail recursion whose depth is proportional to list length, so processing long lists does not deepen call nesting.

### Size limits on constructed values

[Decision] Built-in functions that construct a new string or list (`String.repeat`, `String.join`, `String.replace`, `String.fromCharacters`, `String.split`, `String.lines`, `String.characters`, `String.toUppercase`, `String.toLowercase`, `List.range`, `List.prepend`, `List.append`, `List.concatenate`, etc.) and `+` on `String` compute the result size before constructing the value; if it exceeds the language implementation's limit, they stop with resource exhaustion without constructing the value ([Evaluation semantics](../01-spec/01-08-evaluation.md)). Rationale: Exhausting the execution environment's memory terminates outside the stopping procedure of evaluation semantics, whereas stopping at a limit set by the language implementation follows that procedure.

[Provisional] The limits are 2^30 bytes for strings and 2^24 elements for lists. The limit values and how result sizes are computed are specified in "Single-operation value size limits" in [Runtime](../02-impl/02-09-runtime.md).

### Scope

[Decision] `Scope.PathIn` is a built-in opaque type indexed by a path range and usable in type annotations. Bare `Scope.PathIn` denotes `Top`, and `Scope.PathIn["/data/**"]` denotes a single path range. It takes neither type arguments nor multiple ranges. User construction, updates, representation patterns, and auto-generated accessors are disallowed. Index invariance and matching restrictions follow "Scoped opaque standard types" in [Type system](../01-spec/01-06-type-system.md#scoped-opaque-standard-types).

[Decision] `Benitoite.Scope` is an unofficial module that checks host, path, and port lexical forms and membership in explicit conditions. Checks and projections are pure, and `PathBases` passed to `Scope.checkPathInAt` (hereafter `At`) is issued by `Process.pathBases`. The existing `CheckedHost`, `CheckedPath`, and `CheckedEndpoint` are opaque types (`@opaque public record`) whose construction, updates, patterns, and auto-generated accessors are used only inside the declaring module. Parameter names and types of public functions are as follows:

| Function | Type |
|---|---|
| `checkHost` | `function(pattern: String, host: String) -> Result[CheckedHost, ScopeError]` |
| `checkPath` | `function(pattern: String, path: String) -> Result[CheckedPath, ScopeError]` |
| `checkEndpoint` | `function(hostPattern: String, host: String, minimumPort: Integer, maximumPort: Integer, port: Integer) -> Result[CheckedEndpoint, ScopeError]` |
| `host`, `hostPattern` | `function(value: CheckedHost) -> String` |
| `path`, `pathPattern` | `function(value: CheckedPath) -> String` |
| `endpointHost`, `endpointHostPattern` | `function(value: CheckedEndpoint) -> String` |
| `endpointPort`, `endpointMinimumPort`, `endpointMaximumPort` | `function(value: CheckedEndpoint) -> Integer` |

[Decision] `Scope.pathMatches(pattern: String, path: String) -> Boolean` and `Scope.hostMatches(pattern: String, host: String) -> Boolean` are pure built-in functions returning lexical membership only. `pathMatches` judges membership of an absolute target in an absolute pattern by the path rules below; it returns `false` for based, relative, or `secrets` patterns, unparseable patterns, and unparseable or relative targets without resolving path bases. `hostMatches` judges membership for hostname, IP address, CIDR, and host wildcard patterns by the host rules below, returning `false` for unparseable patterns or targets. Neither queries the filesystem or DNS, nor represents IO permission. They are predicates that do not produce checked values and do not replace `Result`-returning checks.

On direct calls to these two functions, if `pattern` is a literal parsing to an absolute range without a path base and the target is a local value or literal, the result is typed as a refined `Boolean` in the same form as [Float classification functions](#float). In the true branch, the target can be passed to a position carrying the same membership predicate in a refinement (`if Scope.pathMatches(pattern: "/data/**", path: p) then …`). Calls with non-literal patterns do not attach a refinement to the result.

[Decision] For scoped paths, pure entry points are provided for the legacy absolute-only check, `At` which also checks based ranges, projection, and explicit widening. In the table below, `R` and `S` are explanatory ranges rather than user-declared type arguments; inside the standard signatures, checks and projection carry one range variable and widening carries two (source and destination).

| Function | Type |
|---|---|
| `checkPathIn` | `function(pattern: String, path: String) -> Result[PathIn[R], ScopeError]` |
| `checkPathInAt` | `function(bases: PathBases, pattern: String, path: String) -> Result[PathIn[R], ScopeError]` |
| `pathInValue` | `function(path: PathIn[R]) -> String` |
| `widenPathIn` | `function(path: PathIn[R]) -> PathIn[S]` |

A direct call to `checkPathIn` selects the known pattern from a literal or direct `const` reference as `R` if `R` is not fixed by type constraints, or `Top` if unknown. Local analysis facts are used for a success value matched from `Result.Ok` of a single saved check `Result` and its direct projections. Narrow ranges are not granted where facts are forgotten (unknown calls, aliases, re-wrapping, body boundaries, etc.) or for indirect calls, partial applications with holes, or pipe right-hand calls; expected type annotations alone also never supply membership. Detailed selection and acceptance conditions follow "Scoped opaque standard types" in [Type system](../01-spec/01-06-type-system.md#scoped-opaque-standard-types).

For example, the success type of `checkPathIn(pattern: "/data/**", path: raw)` is `Scope.PathIn["/data/**"]` unless fixed by type constraints. If type constraints fix `R` to `Top`—such as passing the success value directly to a bare `Scope.PathIn` (`Top`) parameter—the check instantiates to `Top` as well. To widen a value whose `R` resolved to a narrow range up to `Top`, call `widenPathIn` at a position where the same success value is known and explicitly annotate the return type as `Scope.PathIn`. `S` is chosen uniquely from the return annotation and accepted only if `S` covers `R`. Widening returns the same value without changing the held path. `Top` means membership in a pattern is not statically narrowed and does not substitute for a value witnessing a runtime check's success.

`checkPathIn` checks dynamic inputs by the path lexical and pattern rules below and verifies membership in the chosen static range. Malformed patterns return `InvalidPattern`, malformed targets return `InvalidTarget`, and non-membership returns `OutsideScope`, checked in that order. On success, `PathIn` holding the exact input path is returned inside `Result.Ok`, and `pathInValue` returns that exact path unchanged. No entry point converts from existing `CheckedPath` without checking.

[Decision] Legacy `checkPath` and `checkPathIn` accept only absolute forms. If `checkPathIn`'s resolved static index is based or `secrets`, `E0520` is emitted, and dynamic relative targets return `InvalidTarget`. While the static index is a range variable, resolution waits, and the runtime body still enforces the absolute-form requirement after instantiation at a call.

[Decision] `PathBases` is a built-in opaque type holding per-run fixed `root`, `cwd`, `home`, `work`, `tmp`, and `secrets`. It has no type or scope arguments and no public constructors, and provides no updates, representation patterns, auto-generated accessors, equality, `key`, `Show`, or `Codec`. It has no entry point for construction from JSON, external functions, or generators. `Process.pathBases()` issues the same run's path bases and carries `Process.Environment`. Because `At` receives that value, `At` is pure.

[Decision] `At` patterns are parsed by the same based, relative, and `secrets` rules as "Closed scope arguments" in [Effects](../01-spec/01-07-effects.md#closed-scope-arguments). Targets accept absolute paths, bare relative / `./` / `.` forms resolved from `cwd`, and `~` / `~/` forms resolved from `home`. Targets likewise reject interior `.`, `..`, empty segments, extra trailing `/`, NUL, backslashes, and `~user`. `{root}` etc. in targets are not expanded as path base symbols, nor is one path chosen automatically from `{secrets}`. Neither filesystem queries nor symlink resolution occur during checking. Known direct arguments are additionally rejected with `E0459`/`E0460` for malformed patterns/targets and `E0462` for absolute-vs-absolute non-membership; non-membership that cannot be decided without resolving path bases is not handled by this static extra check. Known pairs with differing path bases emit `W0406`, and even if disjoint for every valid path base, this warning does not widen the scope of `E0462`.

[Decision] `At`'s static index `R` is chosen from the expected type when a declared type (a binding annotation, return type, parameter type, or an annotation inside a function type) fixes it, including a declared `Top` and a later annotation that reaches the call; otherwise it is the pattern's range when a known direct pattern is given, or `Top` for an unknown pattern. A `Top` required only because a projection or widening's source is unknown does not overwrite a known pattern's index, and that projection or widening is rejected with `unknownSource`. Only direct calls to the standard declaration are recognized; indirect calls, function values, partial applications with holes, and calls placing `At` itself on the right-hand side of a pipe do not infer narrow indices. Projections and explicit widenings of non-`Top` success values are accepted even inside nested expressions only when provenance from the same `At` success value exists. Details follow "Scoped opaque standard types" in [Type system](../01-spec/01-06-type-system.md#scoped-opaque-standard-types).

[Decision] `At` checks in the following order, storing every failure in `ScopeError.At(AtDetail)`. Dynamic condition checking still runs even when the static index is `Top`.

1. Parse pattern then target; if invalid, report `InvalidPattern` or `InvalidTarget`, respectively. Also check the kind of the static index.
2. Resolve path bases in order: dynamic pattern, target, static index. If a required path base is unbound, report `Unbound(PathBase)`; if `secrets` is unspecified, report `SecretsUnbound`.
3. If the target does not belong to the resolved dynamic condition, report `DynamicCondition`; if it does not belong to the static index, report `StaticIndex`. An explicitly empty `secrets` list resolves successfully, with no target belonging to it.
4. If it belongs to both, return `Ok` holding the same resolved absolute path in `PathIn[R]`. `pathInValue` returns that absolute path, and `widenPathIn` leaves the held value unchanged.

[Decision] `AtDetail` is a public record with the following nine fields in declaration order. Fields that failed to parse or could not be resolved are `None`, preserving all obtained information. Original inputs and resolved lists are not truncated when stored.

| Field | Type | Stored contents |
|---|---|---|
| `failure` | `AtFailure` | `Unbound(PathBase)`, `SecretsUnbound`, `InvalidPattern`, `InvalidTarget`, `DynamicCondition`, `StaticIndex` |
| `originalPattern` | `AtInput` | Original pattern; `AtInput` is `Text(String)` or `Pattern(RangeExpression)` |
| `originalTarget` | `AtInput` | Original target; string inputs to public `At` are stored in `Text` |
| `parsedPattern` | `Option[RangeExpression]` | Parsed pattern |
| `parsedTarget` | `Option[TargetInput]` | Parsed target |
| `resolvedPatterns` | `Option[List[RangeAtom]]` | Resolved dynamic condition, distinguishing `Some` of an empty list from `None` |
| `resolvedTarget` | `Option[Target]` | Resolved target |
| `patternBase` | `Option[PathBase]` | Path base of the dynamic pattern |
| `targetBase` | `Option[PathBase]` | Path base of the target |

The public storage types have the following structures. These are ordinary public `data` and `record` types that users can also construct; constructing them does not produce a checked `PathIn` or `PathBases`.

| Type | Structure |
|---|---|
| `PathBase` | `Root`, `Cwd`, `Home`, `Work`, `Tmp` |
| `RangeExpression` | `Absolute(RangeAtom)`, `Based(PathBase, PathPattern)`, `Secrets` |
| `TargetInput` | `Absolute(Target)`, `RelativePath(List[String])`, `HomePath(List[String])` |
| `RangeAtom` | `Top`, `Path(PathPattern)`, `Host(HostPattern)`, `Endpoint(EndpointPattern)` |
| `Target` | `Path(List[String])`, `Host(HostTarget)`, `Endpoint(Endpoint)` |
| `PathPattern` | `Exact(List[String])`, `Tree(List[String])` |
| `NamePattern` | `Exact(List[String])`, `One(List[String])`, `Many(List[String])` |
| `HostPattern`, `HostTarget` | `Name(NamePattern)` / `IP(IPPattern)` and `Name(List[String])` / `IP(IPAddress)`, respectively |
| `IPFamily` | `V4`, `V6` |
| `IPAddress` | `family: IPFamily`, `bytes: Bytes` |
| `CIDR` | `family: IPFamily`, `network: Bytes`, `prefixLength: Integer` |
| `IPPattern` | `Exact(IPAddress)`, `CIDR(CIDR)` |
| `PortRange` | `minimum: Integer`, `maximum: Integer` |
| `Endpoint` | `host: HostTarget`, `port: Integer` |
| `EndpointPattern` | `host: HostPattern`, `ports: PortRange` |

In stored values constructed by the language implementation, path segments run from root to leaf and hostname labels run left to right. IP byte sequences are in network byte order—4 bytes for `V4` and 16 bytes for `V6`—and CIDR prefixes are `0`–`32` and `0`–`128`, respectively. Public constructors themselves do not enforce these invariants.

`CheckedHost` stores `pattern`/`host`, `CheckedPath` stores `pattern`/`path`, and `CheckedEndpoint` stores `hostPattern`/`host`/`minimumPort`/`maximumPort`/`port`, in declaration order. Hostname conditions and targets are normalized to ASCII lowercase, and IP conditions and targets are stored in the canonical form of the shared range algebra. Maximum-prefix CIDRs (`/32` for IPv4, `/128` for IPv6) are normalized to exact matches. Path conditions and targets preserve the accepted canonical lexical form. When a stored pattern is passed back to a check, static and dynamic checks read the same condition. Integers preserve inputs as given. To change values, re-check through the public check functions. Even values of the same type name hold per-value conditions.

A host target is a hostname or a canonical IPv4 or IPv6 address. A hostname consists of non-empty labels of ASCII alphanumeric characters and hyphens separated by dots; leading or trailing hyphens in a label, empty labels, trailing dots, non-ASCII, NUL, URLs, and ports are rejected. Four all-digit labels are not treated as a hostname and are accepted as an IP target only if parseable as canonical IPv4. `localhost` is accepted. Compliance with DNS length standards is not guaranteed. Hostname patterns are exact matches, `*.host` (one label before the stem), and `**.host` (one or more labels before the stem); the latter two exclude the stem itself. IP patterns are exact matches and CIDRs. IP lexical forms, host bits, prefixes, and normalization follow the same rules as "Closed scope arguments" in [Effects](../01-spec/01-07-effects.md#closed-scope-arguments). Hostnames and IPs, and IPv4 and IPv6, never belong to each other, and IPv4-mapped IPv6 remains IPv6 in the range algebra. Neither name resolution nor address-family conversion is performed.

[Decision] `checkHost` and `checkEndpoint` return `InvalidTarget` when given an IPv4-mapped IPv6 address (an address inside `::ffff:0:0/96`), including canonical `::ffff:127.0.0.1`. Notational differences such as uppercase letters, omission of zeros, or a hexadecimal trailing part are also rejected by the direct-input canonical-form rule. The same check applies to known targets, reporting `E0460`. Patterns covering only the IPv4-mapped range are not rejected as `InvalidPattern` or `E0459`, and are accepted as ranges having no valid targets; `::/0`, which includes the IPv4-mapped range, is also accepted. Rationale: Treating target rejection as an entry-point rule preserves the numeric rules for range normalization, membership, and covering.

Paths are slash-separated absolute forms, allowing the root `/`. Trailing slashes other than root, empty segments, `.`, `..`, NUL, and backslashes are rejected, while other Unicode characters are preserved. Patterns are exact matches or trailing `/**` trees only, rejecting `*` in other positions. `/data/reports/**` includes the stem itself and children at any depth, and excludes `/data/reports-old`. `/**` includes root and all accepted paths. `*` on the target side is an ordinary character.

Ports must satisfy `0 ≤ minimumPort ≤ maximumPort ≤ 65535` and `0 ≤ port ≤ 65535`. Membership is inclusive (`minimumPort ≤ port ≤ maximumPort`), allowing a single-point interval. Failure priority is: pattern format, target format, endpoint validity, port validity, host/path membership, port membership. The closed public `data` type `ScopeError` defines the following constructors:

| Constructor | Stored inputs |
|---|---|
| `InvalidPattern(String, String)` | Original pattern, English reason |
| `InvalidTarget(String, String)` | Original target, English reason |
| `InvalidPortRange(Integer, Integer)` | `minimumPort`, `maximumPort` |
| `InvalidPort(Integer)` | `port` |
| `OutsideScope(String, String)` | Original pattern, original target |
| `PortOutsideScope(Integer, Integer, Integer)` | `minimumPort`, `maximumPort`, `port` |
| `At(AtDetail)` | `At` failure and stored parse/resolution values |

The `Show` implementation for `Scope.ScopeError` and its private quoting/truncation helpers live in `Benitoite.Trait`. `Trait` imports `Scope`, and `Scope` does not import `Trait`. Rationale: Avoids loading and type-checking `Trait` in programs using `Scope` or `File` without type classes.

`ScopeError`'s `Show` displays the constructor name and inputs, quoting and escaping strings using existing `Show`. Display inputs are truncated on a UTF-8 boundary to at most 4096 bytes, fitting each quoted argument within 2000 bytes. If quoting makes an argument too long, the pre-quote input is halved on a UTF-8 boundary, `...` is appended, and it is re-quoted. Constructor names, parentheses, quotes, and complete escape sequences are preserved, and `...` is also appended after the closing parenthesis when truncated. The final result is at most 4096 bytes; stored inputs themselves are never truncated.

`At`'s `Show` displays the failure kind, original pattern and target, and resolved pattern and target, quoting strings. It keeps the 4096-byte limit above and summarizes resolved `secrets` lists by count. Lists and inputs stored in `AtDetail` themselves are not omitted.

Format and membership checks are consolidated in heap-independent `builtin_catalog/checked_scope` (in `benitoite-core`) and shared between type checking and runtime. Host checking and canonical forms use the shared algebra in `types::scope`, and paths borrow the accepted canonical lexical form. The private runtime built-ins for the three existing checks return existing `Result`/`Pair`: normalized condition and target on success, and a number plus reason on failure (numbers 1–6 in the order of the table above excluding `At`; the legacy API never returns `At`). Public wrappers in standard library source construct ordinary records and `ScopeError` and provide projections. `checkPathIn`'s runtime body uses the same path check, holding the input string value on success and directly constructing existing `ScopeError` constructors on failure. No dedicated VM value or fixed constructor tag is added for `PathIn`.

Direct calls to `checkHost`, `checkPath`, `checkEndpoint`, `checkPathIn`, and `Http.checkRequestIn` perform additional post-body checks on parts known from literals or direct `const` references. `checkPathIn` checks patterns and paths like `checkPath`, and `Http.checkRequestIn` checks host patterns and port endpoints, leaving parsing of URLs inside requests to runtime. Projections `pathInValue` and `Http.requestInValue` take no condition arguments to check additionally. This extra check is independent of mandatory checking that chooses static ranges. Malformed patterns report `E0459`, malformed targets `E0460`, invalid ports/endpoints `E0461`, and non-membership `E0462`. `Endpoint` evaluates `hostPattern`/`host` and `minimumPort`/`maximumPort`/`port` as separate membership inputs. Only defects guaranteed to produce a runtime `Error` regardless of unknown arguments are rejected, preserving multi-defect priority. Extraction scope, budgets, and target call forms follow "Post-body checks" in [Type checker](../02-impl/02-05-typechecker.md#post-body-checks).

Success means only that the target's lexical form satisfies the stored condition. It does not guarantee user operation permissions, DNS resolution results, network-side address or port translation, URLs or redirects, actual files or symlink targets, post-check changes, or IO success. Existing IO functions retain signatures taking `String` and `Integer`, to which users explicitly pass projected values. Rationale: Lexical checking alone cannot establish external resource identity or operation permissions.

Request checking, projection, and explicit widening live in `Benitoite.Network.Http` as `checkRequestIn`, `requestInValue`, and `widenRequestIn`. All three are pure; inside their standard signatures, checking and projection carry one range variable of kind `endpoint` and widening carries two. Checking matches the endpoint derived from the same request's `url` against the host pattern and closed port interval using the shared range algebra. When type constraints do not fix the range, it instantiates to the range chosen by the rules for known conditions or `Top` if unknown. Failures to obtain an endpoint from the URL and `Scope` failures are distinguished in `Http.RequestCheckError`, and on success the same `Http.ClientRequest` is retained and projected. Explicit widening does not alter the held request or effective endpoint. Signatures and URL rules follow "Client" in [Network modules](03-09-network.md#client).

[Decision] On legacy entry point `Scope.checkPathIn`, when a known pattern or target lexical form can be handled by `At`, `E0459` and `E0460` guide switching to `At` using `Process.pathBases()`. When a resolved bound on the legacy entry point is based or `secrets`, `E0520` gives the same guidance. Rationale: Distinguishes passing non-absolute forms to the legacy entry point from explicitly checking with per-run path bases.

### Refinement

[Decision] Unofficial module `Benitoite.Refinement` is imported via `import Benitoite.Unofficial.Refinement`. Public pure function `check[T, U](value: T) -> Result[U, CheckError]` checks the expected type's outermost refinement at runtime. Acceptance and inference of `U` follow "Explicit runtime refinement checking" in [Type system](../01-spec/01-06-type-system.md#explicit-runtime-refinement-checking). If the predicate evaluates to true, the same value is returned in `Ok`; if false or unevaluable, `Error` is returned. It is not an entry point for creating new inner refinements.

`CheckError` is a public record with one field `expected: String`. `expected` is the expected type displayed in the same format as diagnostics ("Displaying types" in [Diagnostics engine](../02-impl/02-10-diagnostics.md#displaying-types)), not a format for parsing. Clause range variables display as `[_]` because their names cannot be looked up. `Trait.Show[CheckError]` returns `Refinement.CheckError(<expected type display>)`.

### Range

[Decision] `Benitoite.Range` is a pure unofficial module checking closed integer intervals and `List` lengths and indices, imported via `import Benitoite.Unofficial.Range`. `CheckedInteger` is an opaque type (`@opaque public record`) storing `minimum: Integer`, `maximum: Integer`, and `value: refinement(v: Integer) where minimum <= v and v <= maximum` in that order. External use of its internal representation is rejected with `E0340` per "Visibility (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md#visibility-first-release), while type annotations and ordinary value passing are allowed.

| Public function | Type |
|---|---|
| `checkInteger` | `function(minimum: Integer, maximum: Integer, value: Integer) -> Result[CheckedInteger, RangeError]` |
| `minimum` | `function(checked: CheckedInteger) -> refinement(r: Integer) where r = CheckedInteger.minimum(checked)` |
| `maximum` | `function(checked: CheckedInteger) -> refinement(r: Integer) where r = CheckedInteger.maximum(checked)` |
| `value` | `function(checked: CheckedInteger) -> refinement(r: Integer) where r = CheckedInteger.value(checked)` |

`checkInteger` returns `RangeError.InvalidBounds(minimum, maximum)` if `minimum > maximum`. If endpoints are not inverted and `value < minimum` or `value > maximum`, it returns `RangeError.OutOfRange(minimum, maximum, value)`. Otherwise it returns `Ok` holding a `CheckedInteger` preserving the three inputs as given, and each projection returns the corresponding input. On the success path, the record constructed from the three inputs that passed comparison is checked for its field refinement via `Refinement.check` with an explicit result type, and its `Result.Ok` value is wrapped and returned; if that check fails, the same `OutOfRange` is returned. `RangeError` is a closed public `data` type with these two constructors; its handwritten `Show` displays the constructor name and all inputs, such as `InvalidBounds(10, 0)` and `OutOfRange(0, 10, 11)`.

Both endpoints are inclusive, and equal endpoints are accepted as a single-point interval. The minimum and maximum `Integer` values can also be used as endpoints. Checking uses comparisons alone without adding 1 to the upper bound. Rationale: Allows checking closed intervals containing the maximum `Integer` without overflow from endpoint adjustment.

Success means only that the value lies within the stored endpoints. Because endpoints can differ per value even for the same `CheckedInteger` type, a function requiring a specific interval checks the endpoints or re-checks the integer extracted with `value` against new endpoints. Neither implicit conversion to `Integer` nor bounded arithmetic is provided. When only success or failure is needed, the result can be converted to `Option` with `Result.ok`.

[Decision] The three checked types (`CheckedInteger`, and `CheckedLength[T]` and `CheckedIndex[T]` below) are treated as types carrying a refinement obtained by lifting their field refinements into a whole-record predicate. Type checking maps the named type to this refined type, combining it with the result refinements of projections to turn relationships among fields of the same value into caller facts. For example, a success value `c` of `checkInteger` can be passed to a binding annotated `refinement(q: Range.CheckedInteger) where Range.minimum(q) <= Range.value(q)`. User-declared record types remain named types even when their fields carry refinements. Rationale: In the formalization, standard telescopes explicitly treat only these three types as refined data types ("Declaration checks" in [Type checker](../02-impl/02-05-typechecker.md#declaration-checks)).

[Decision] Inside user refinements, direct calls to the nine projections (`minimum`, `maximum`, `value`, `lengthMinimum`, `lengthMaximum`, `checkedLength`, `lengthValues`, `indexValue`, `indexValues`) can be written as observations of the corresponding fields (such as `refinement(v: Integer) where Range.minimum(c) <= v`). Matching uses resolved standard bindings rather than spelling, excluding same-named user functions. Calls to `get`, `getFrom`, and other pure functions remain `E0469` inside refinements.

[Decision] Local interval analysis uses the input-output relationship of standard `checkInteger` and `value` as a function summary. Direct calls are recognized by resolved standard declarations and argument matching; `import` aliases of the same declaration are accepted, while same-named user functions, holes, pipes, and function values are excluded. For recognized calls, only the head ID is traversed and arguments are analyzed in source order under the parent environment; for unrecognized calls, heads and arguments are analyzed as independent inputs forgetting outer facts. Standard function bodies are not re-analyzed per call. The source for the terminology is noted in "Scope and guarantees of interval analysis" in [Type checker](../02-impl/02-05-typechecker.md#scope-and-guarantees-of-interval-analysis).

Provenance of a success value is recognized from a direct call to `checkInteger` with fixed `Integer64` endpoints and a single local save of its `Result`. In a `match` on a recognized `Result`, all arms—including `Error`, guards, whole-`Result` variables, and wildcards—are analyzed under the parent environment, recording the endpoints and call key only on the binding ID of the same success value in a single `Ok(var)`. Records are not copied to other success values, aliases, re-saves, or re-wrappings. Analysis entry points, budgets, and arm shapes follow "match and guards in interval analysis" in [Type checker](../02-impl/02-05-typechecker.md#match-and-guards-in-interval-analysis).

When the same success value is passed directly to standard `value`, the stored closed interval is propagated to subsequent arithmetic. Success-value ID and opaque-type owner are verified, and no endpoints are assumed for dynamic endpoints, aliases, re-wrappings, distinct instances, or joined values. Joining conditional environments also forgets records of success values bound outside the conditional. `Error`, inverted bounds, and out-of-range inputs do not introduce new warnings; existing interval analysis warnings fire when post-projection arithmetic in the success branch always overflows, etc. This analysis is not extended to success values of `CheckedLength`, `CheckedIndex`, or `NonEmptyList`.

Soundness of this analysis is proved for the `Range` rules defined in the evaluation relation for the target fragment. Semantic equivalence with standard library source, desugaring, Release, and the real VM is outside that proof. Adopting fixed-endpoint and success-value rules for `Range` and recognizing resolved standard bindings and occurrences lie within A1's trusted scope. On small closed inputs, the three stored inputs on success, `InvalidBounds` precedence, projection of the same success value and subsequent arithmetic, and reachability to target calls are compared against the real VM. General function calls and distinct instances passed as parameters are excluded from execution comparison with this evaluation relation. Success on finite comparisons does not prove semantic equivalence for all inputs. Comparison scope and limits follow "Evaluation relation for the interval analysis target fragment" in [Formal semantics and verification](../07-quality/07-04-formal-semantics.md#evaluation-relation-for-the-interval-analysis-target-fragment).

Even when constant arguments are inverted or out of range, ordinary `Result.Error` is returned; they are not included in extra constant-argument rejection like `Scope` or `Regex`. Expressions allowed in top-level `const` follow existing rules. The implementation consists of ordinary functions, records, `data`, comparisons, `Call`, and `Refinement.check` in standard library source, adding no new VM values, scoped types, or effects.

[Decision] `CheckedLength[T]` is an opaque public record holding `minimum`, `maximum`, actual length, and original `List`, and `CheckedIndex[T]` is an opaque public record holding original `List`, index, and the element obtained on success. Both reject external construction, updates, representation patterns, and auto-generated accessors with `E0340`. `CheckedLength`'s `values` field carries refinement `refinement(xs: List[T]) where length = List.length(xs) and minimum <= length and length <= maximum`, and `CheckedIndex`'s `index` field carries refinement `refinement(i: Integer) where 0 <= i and i < List.length(values)`.

| Public function | Type |
|---|---|
| `checkLength` | `function[T](minimum: Integer, maximum: Integer, values: List[T]) -> Result[CheckedLength[T], LengthError]` |
| `lengthMinimum` | `function[T](checked: CheckedLength[T]) -> refinement(r: Integer) where r = CheckedLength.minimum(checked)` |
| `lengthMaximum` | `function[T](checked: CheckedLength[T]) -> refinement(r: Integer) where r = CheckedLength.maximum(checked)` |
| `checkedLength` | `function[T](checked: CheckedLength[T]) -> refinement(r: Integer) where r = CheckedLength.length(checked) and r = List.length(CheckedLength.values(checked)) and CheckedLength.minimum(checked) <= r and r <= CheckedLength.maximum(checked)` |
| `lengthValues` | `function[T](checked: CheckedLength[T]) -> refinement(r: List[T]) where List.length(r) = CheckedLength.length(checked) and CheckedLength.minimum(checked) <= List.length(r) and List.length(r) <= CheckedLength.maximum(checked)` |
| `checkIndex` | `function[T](index: Integer, values: List[T]) -> Result[CheckedIndex[T], IndexError]` |
| `indexValue` | `function[T](checked: CheckedIndex[T]) -> refinement(r: Integer) where r = CheckedIndex.index(checked) and 0 <= r and r < List.length(CheckedIndex.values(checked))` |
| `indexValues` | `function[T](checked: CheckedIndex[T]) -> refinement(r: List[T]) where List.length(r) = List.length(CheckedIndex.values(checked))` |
| `get` | `function[T](checked: CheckedIndex[T]) -> T` |
| `getFrom` | `function[T, U](checked: CheckedIndex[T], ys: refinement(v: List[U]) where List.length(v) = List.length(CheckedIndex.values(checked))) -> U` |

`checkLength` checks negative `minimum` or `maximum < minimum` first, returning `LengthError.InvalidBounds(minimum, maximum)`. Next, if actual length lies outside the closed interval, it returns `LengthError.OutOfRange(minimum, maximum, length)`; otherwise it stores the four fields (endpoints, actual length, and target). `minimum = maximum` checks exact length, and `minimum = maximum = 0` accepts an empty `List`. `lengthMinimum`, `lengthMaximum`, `checkedLength`, and `lengthValues` return the stored lower bound, upper bound, actual length, and target, respectively.

`checkIndex` returns `IndexError.OutOfBounds(index, length)` if the 0-based index is negative or greater than or equal to the actual length. On success, `indexValue`, `indexValues`, and `get` return the stored index, target, and element. `get` does not take another `List`. `getFrom` returns the element at the stored index from a `List` whose length can be shown by type checking to equal the stored target's length (such as `Range.getFrom(checked: c, ys: Range.indexValues(c))` or an argument carrying a same-length refinement). A `List` whose length equality cannot be shown is rejected with `E0474`, so such targets are re-checked with `checkIndex`. Rationale: Because index validity depends only on length, a check can be reused on a target shown to have equal length while preventing reuse on targets without that proof. Passing `Range.indexValues(c)` directly is accepted because calls instantiate telescopes without re-binding value arguments ("Simultaneous substitution at calls" in [Type checker](../02-impl/02-05-typechecker.md#simultaneous-substitution-at-calls)). `getFrom`'s body invokes a private built-in function fetching the element directly at the stored index without going through `Option`; an out-of-bounds index halts as an internal error (`Stop::Internal`).

Both failure types are public `data` types holding only the `Integer` values above and never holding a `List`. Ordinary `Trait.Show` displays constructors and numbers such as `InvalidBounds(-1, 0)`, `OutOfRange(1, 2, 0)`, and `OutOfBounds(1, 1)`. Invalid constant inputs also return ordinary `Result.Error` rather than an extra compile error.

The stored `List` is immutable, so the element obtained on success continues to correspond to its position after checking. While the wrapper exists, even a long original `List` is retained. `Reference` values inside elements are shared, and mutations to their contents are visible through projections as well. To check only a length number, use `CheckedInteger`. Lengths and indices are not placed in type arguments, and no custom equality, `key` rules, or `Trait.Show` implementations are added.

When the element type is an equality type, `=` on `CheckedLength[T]` and `CheckedIndex[T]` compares all stored fields by structural equality, including the original `List`: `minimum`, `maximum`, `length`, and `values` for `CheckedLength`, and `values`, `index`, and `element` for `CheckedIndex`. `Assert` failure output shows these internal field names and values, but even displayed field names cannot be used as external auto-generated accessors.

When the element type is a key type, `CheckedLength[T]` and `CheckedIndex[T]` are also key types usable as `Map` keys and `Set` elements. Key comparison uses lexicographic order on stored fields in declaration order: `minimum`, `maximum`, `length`, `values` for `CheckedLength`, and `values`, `index`, `element` for `CheckedIndex`. `Map.keys` and `Set.toList` return items in ascending order of this key order.

The implemented `List` length limit `MAX_LIST_LEN = 16,777,216` is at most the maximum `Integer` `9,223,372,036,854,775,807`. `List.length` converts a `u32` length losslessly to `Integer` via `i64::from`, and every valid index is at least 0 and less than the actual length, fitting in `Integer`. Comparison against an independent small model using mathematical `List`/`Int` operates within this limit in the implementation. Proving the small model alone is not treated as proving the standard library source implementation ("Correspondence with 01-12" in [Formal semantics and verification](../07-quality/07-04-formal-semantics.md#correspondence-with-01-12)).

### NonEmptyList

[Decision] `Benitoite.NonEmptyList` is an unofficial module explicitly imported via `import Benitoite.Unofficial.NonEmptyList` and is not added to the prelude. `NonEmptyList[T]` is a public type alias for a refined `List`: `refinement(xs: List[T]) where 0 < List.length(xs)`. Any `List` shown to have positive length can be passed to a position of this type without conversion. Because it is not an opaque type and has no constructors or fields, `E0340` does not apply; list patterns and `List` functions can be used directly. Rationale: Expressing non-emptiness as a length refinement on ordinary `List` lets callers use non-emptiness established by precise `List.append` results or parameter refinements without wrapper conversion.

| Public function | Type |
|---|---|
| `fromList` | `function[T](values: List[T]) -> Result[NonEmptyList[T], EmptyListError]` |
| `toList` | `function[T](value: NonEmptyList[T]) -> refinement(r: List[T]) where 0 < List.length(r) and List.length(r) = List.length(value)` |
| `head` | `function[T](value: NonEmptyList[T]) -> T` |
| `tail` | `function[T](value: NonEmptyList[T]) -> refinement(r: List[T]) where List.length(r) = List.length(value) - 1` |
| `map` | `function[T, U, effect E](value: NonEmptyList[T], f: function(value: T) -> U uses E) -> refinement(r: List[U]) where 0 < List.length(r) and List.length(r) = List.length(value) uses E` |

`fromList` returns public `data` `EmptyListError.EmptyList` for an empty `List` and the same `List` as the success value if non-empty. Ordinary `Trait.Show` for `EmptyListError` returns `EmptyList`. Constant empty lists also return `Result.Error`. `toList` returns the same `List`, `head` returns the first element without wrapping in `Option`, and `tail` may be empty. All of these are pure. `head`'s body has only a single arm with list pattern `[first, ..rest]` and passes exhaustiveness checking via the parameter's non-empty refinement.

`map` calls `List.map`, transforming elements once each from first to last, and produces a non-empty result of the same length as the input. It declares `f`'s effect `E` directly and never wraps mid-way `Fail` or halts into a success value. `Reference` values inside elements are shared just like in ordinary `List`. Existing `Option`-returning contracts of `List.head` and `List.get` are preserved.

Equality, key order, and `Trait.Show` for `NonEmptyList[T]` are those of `List` directly: equality compares elements structurally, keys compare in `List` lexicographic order, and `Show` renders as a `List` such as `[3, 4]`. Variance is likewise covariant in the element type just like `List`.

### Integer

| Function | Type | Value | Runtime error | Implementation |
|---|---|---|---|---|
| `Integer.toString(n)` | `function(n: Integer) -> String` | "Type conversions" in [Basic types semantics](../01-spec/01-04-types-basic.md) | | Built-in |
| `Integer.parse(s)` | `function(s: String) -> Option[Integer]` | Same as above | | Built-in |
| `Integer.toFloat(n)` | `function(n: Integer) -> Float` | Same as above | | Built-in |
| `Integer.floorDivide(a, b)` | `function(a: Integer, b: Integer) -> Integer` | "Integer" in [Basic types semantics](../01-spec/01-04-types-basic.md) | Same as left | Built-in |
| `Integer.floorModulo(a, b)` | `function(a: Integer, b: Integer) -> Integer` | Same as above | Same as left | Built-in |
| `Integer.absolute(n)` | `function(n: Integer) -> Integer` | Absolute value of `n` | `n` is −2^63 | Built-in |
| `Integer.minimum(a, b)` | `function(a: Integer, b: Integer) -> Integer` | Smaller value | | Built-in |
| `Integer.maximum(a, b)` | `function(a: Integer, b: Integer) -> Integer` | Larger value | | Built-in |

Bitwise operation functions (`Integer.bitwiseAnd`, `bitwiseOr`, `bitwiseExclusiveOr`, `bitwiseNot`, `shiftLeft`, `shiftRight`, `shiftRightUnsigned`) are provided; their semantics are specified in "Bitwise operations (first release)" in [Basic types semantics](../01-spec/01-04-types-basic.md), and all are implemented as built-in functions.

[Decision] Standard functions for the six new integer types are listed in the following table. `U` ranges over `Integer8`, `Integer16`, `Integer32`, `UnsignedInteger16`, `UnsignedInteger32`, and `UnsignedInteger64`, and `T` ranges over the five of those excluding `UnsignedInteger64`. Each function resides in the module of the same name as its type and is a pure built-in function.

| Function | Type | Value | Runtime error |
|---|---|---|---|
| `U.fromInteger(n)` | `function(n: Integer) -> Option[U]` | Range-checked conversion (01-04 "Type conversions") | |
| `T.toInteger(n)` | `function(n: T) -> Integer` | Total exact conversion | |
| `UnsignedInteger64.toInteger(n)` | `function(n: UnsignedInteger64) -> Option[Integer]` | `None` if out of range | |
| `U.parse(s)` | `function(s: String) -> Option[U]` | Decimal token per 01-04 "Type conversions"; rejects suffixes, and unsigned types reject a minus sign | |
| `U.toString(n)` | `function(n: U) -> String` | Decimal representation without suffix | |
| `U.toFloat(n)` | `function(n: U) -> Float` | Nearest `binary64` value; total and exact for `T` | |
| `UnsignedInteger64.toDecimal(n)` | `function(n: UnsignedInteger64) -> Decimal` | Total exact value | |
| `UnsignedInteger64.fromDecimal(x)` | `function(x: Decimal) -> Option[UnsignedInteger64]` | `Some` if mathematically an integer within range, `None` otherwise | |
| `U.absolute(n)` | `function(n: U) -> U` | Absolute value; original value for unsigned types | Minimum value of signed types |
| `U.minimum(a, b)`, `U.maximum(a, b)` | `function(a: U, b: U) -> U` | Smaller / larger value | |
| `U.floorDivide(a, b)` | `function(a: U, b: U) -> U` | Quotient toward negative infinity; identical to `div` for unsigned types | Division by zero, or dividing a signed minimum by −1 |
| `U.floorModulo(a, b)` | `function(a: U, b: U) -> U` | Remainder with same sign as divisor or 0; identical to `mod` for unsigned types | Division by zero; signed minimum with −1 returns 0 |
| `U.bitwiseAnd`, `U.bitwiseOr`, `U.bitwiseExclusiveOr` | `function(a: U, b: U) -> U` | Bitwise operations at each width (01-04 "Bitwise operations (first release)") | |
| `U.bitwiseNot` | `function(a: U) -> U` | Inverts all bits at each width | |
| `U.shiftLeft`, `U.shiftRight` | `function(a: U, n: Integer) -> U` | Shifts at each width | Shift amount negative or ≥ width |
| `shiftRightUnsigned` on the three signed types | `function(a: T, n: Integer) -> T` (`T` is one of the three signed types) | Zero-filling right shift | Shift amount negative or ≥ width |

`None` from conversions is distinct from runtime errors in arithmetic and shifts. Rules for division, minimum values, and shifts are also specified in [Basic types semantics](../01-spec/01-04-types-basic.md) and [Evaluation semantics](../01-spec/01-08-evaluation.md).

[Decision] On direct calls to standard `shiftLeft`, `shiftRight`, and `shiftRightUnsigned` on the four signed types, local interval analysis compares the normal interval of shift amount `n` against the following ranges, identifying calls by resolved standard declarations including alias modules of the same type:

| Module (including alias modules of the same type) | Allowed shift amounts |
|---|---|
| `Byte`, `UnsignedInteger8` | `[0,7]` |
| `Integer8` | `[0,7]` |
| `Integer16`, `UnsignedInteger16` | `[0,15]` |
| `Integer32`, `UnsignedInteger32` | `[0,31]` |
| `Integer`, `Integer64`, `UnsignedInteger64`, `UnsignedInteger` | `[0,63]` |

`W0404` is emitted only when the entire interval is disjoint from the allowed range. The warning indicates that if the call is reached and all arguments evaluate normally, execution will stop at runtime because the shift amount is out of range. It is not emitted when the estimated interval intersects the allowed range, is unknown, or has no normal values. Bits discarded by left shifts are not treated as overflow.

`import` aliases and named arguments are recognized; same-named user functions, holes, pipes, and calls through function values are not. Recognition and budget conditions follow "Direct shift arguments in interval analysis" in [Type checker](../02-impl/02-05-typechecker.md#direct-shift-arguments-in-interval-analysis), and diagnostic spans, notes, and display follow "Handling warnings" in [Diagnostics engine](../02-impl/02-10-diagnostics.md#handling-warnings). Harnesses review warnings in inspection reports and do not describe the absence of warnings as a safety guarantee. Runtime range checks and `Option`/`Result` failure rules are preserved.

`W0404` applies only to direct shift arguments and is not emitted for `Process.exit`, `Http.Listen.listen`, `Http.Listen.respond`, or `Http.Connect.send` operations or HTTP record fields. Rationale: Because operations can be substituted by language handlers, passing a value outside the default implementation's range cannot be guaranteed to halt at runtime ("User-defined effects and handlers (first release)" in [Effects](../01-spec/01-07-effects.md)).

### Float

| Function | Type | Value | Runtime error | Implementation |
|---|---|---|---|---|
| `Float.toString(x)` | `function(x: Float) -> String` | "Type conversions" in [Basic types semantics](../01-spec/01-04-types-basic.md) | | Built-in |
| `Float.parse(s)` | `function(s: String) -> Option[Float]` | Same as above | | Built-in |
| `Float.truncate(x)` | `function(x: Float) -> Option[Integer]` | Same as above | | Built-in |
| `Float.isNaN(x)` | `function(x: Float) -> Boolean` | Whether `x` is NaN | | Built-in |
| `Float.absolute(x)` | `function(x: Float) -> Float` | Value with positive sign; NaN stays NaN | | Built-in |
| `Float.floor(x)` | `function(x: Float) -> Float` | Greatest integer value ≤ `x`; NaN, infinities, and ±0 unchanged; if result is 0, sign matches `x` | | Built-in |
| `Float.ceiling(x)` | `function(x: Float) -> Float` | Least integer value ≥ `x`; NaN, infinities, and ±0 unchanged; if result is 0, sign matches `x` (`Float.ceiling(-0.5)` is `-0.0`) | | Built-in |
| `Float.round(x)` | `function(x: Float) -> Float` | Nearest integer value, ties away from 0; NaN, infinities, and ±0 unchanged; if result is 0, sign matches `x` (`Float.round(-0.4)` is `-0.0`) | | Built-in |
| `Float.squareRoot(x)` | `function(x: Float) -> Float` | IEEE 754 square root; negative numbers yield NaN | | Built-in |
| `Float.isFinite(x)` | `function(x: Float) -> Boolean` | Whether `x` is finite (includes ±0 and subnormals) | | Built-in |
| `Float.isInfinite(x)` | `function(x: Float) -> Boolean` | Whether `x` is positive or negative infinity | | Built-in |
| `Float.isPositiveInfinity(x)`, `Float.isNegativeInfinity(x)` | `function(x: Float) -> Boolean` | Whether `x` is positive / negative infinity | | Built-in |
| `Float.isPositiveZero(x)`, `Float.isNegativeZero(x)` | `function(x: Float) -> Boolean` | Whether `x` is positive / negative zero | | Built-in |

[Decision] Standard functions for `Float32` are as follows; all are pure built-in functions.

| Function | Type | Value | Runtime error |
|---|---|---|---|
| `Float32.fromFloat(n)` | `function(n: Float) -> Option[Float32]` | Narrows using round half to even; `None` only if a finite value overflows to infinity (01-04 "Type conversions") | |
| `Float32.toFloat(n)` | `function(n: Float32) -> Float` | Exact widening of finite values; preserves sign of zero | |
| `Float32.parse(s)` | `function(s: String) -> Option[Float32]` | Parses the same tokens as `Float.parse` directly as `binary32`; malformed syntax and values overflowing to infinity yield `None` | |
| `Float32.toString(n)` | `function(n: Float32) -> String` | Shortest representation that round-trips to `binary32` (01-04 "Type conversions") | |
| `Float32.truncate(n)` | `function(n: Float32) -> Option[Integer]` | Truncates toward 0; special values and out-of-range values yield `None` | |
| `Float32.isNaN(n)`, `Float32.isInfinite(n)` | `function(n: Float32) -> Boolean` | Tests for NaN / positive or negative infinity | |
| `Float32.absolute(n)` | `function(n: Float32) -> Float32` | Value with positive sign; NaN stays NaN | |
| `Float32.floor(n)`, `Float32.ceiling(n)` | `function(n: Float32) -> Float32` | Integer value rounded toward negative / positive infinity; NaN, infinities, and ±0 unchanged; preserves original sign when result is zero | |
| `Float32.round(n)` | `function(n: Float32) -> Float32` | Nearest integer value, ties away from zero; special values and sign of zero follow `Float.round` | |
| `Float32.squareRoot(n)` | `function(n: Float32) -> Float32` | Single-precision square root; negative values yield NaN | |
| `Float32.isFinite(n)` | `function(n: Float32) -> Boolean` | Whether `n` is finite (includes ±0 and subnormals) | |
| `Float32.isPositiveInfinity(n)`, `Float32.isNegativeInfinity(n)` | `function(n: Float32) -> Boolean` | Whether `n` is positive / negative infinity | |
| `Float32.isPositiveZero(n)`, `Float32.isNegativeZero(n)` | `function(n: Float32) -> Boolean` | Whether `n` is positive / negative zero | |

Rounding and square root operate on `binary32` values directly rather than narrowing double-precision results.

[Decision] The `Float` and `Float32` classification functions (`isFinite`, `isInfinite`, `isPositiveInfinity`, `isNegativeInfinity`, `isPositiveZero`, `isNegativeZero`) return `false` for NaN regardless of sign or payload. Because `0.0 = -0.0` is true, positive and negative zero are distinguished by sign bit rather than numeric comparison. On direct calls to these functions whose argument is a local value or literal, the result is typed as `refinement(r: Boolean) where (r = true and P) or (not (r = true) and not P)` (where `P` is the same classification predicate on the argument). For example, in the true branch of `if Float.isFinite(x) then … end if`, `x` can be passed to a `refinement(v: Float) where Float.isFinite(v)` position. The declared types and function values remain unrefined `Boolean`, and no refinement is attached for computed-expression arguments, indirect calls, pipes, or partial applications. Rationale: The same classification predicate can be turned into a fact only when the argument's value term is available when instantiating the call result ("Closing call result types" in [Type checker](../02-impl/02-05-typechecker.md#closing-call-result-types)). No refinement is attached to the results of `Float.isNaN` or `Float32.isNaN`.

### Internal formatting for formatted interpolation

[Decision] Internal `%Format.<basic-type-name>` performing value formatting takes a value of one of the 14 basic types and seven checked constants and returns `String`. Signatures and encodings are specified in "Internal formatting heads" in [Intermediate representations and desugaring](../02-impl/02-06-ir-and-lowering.md#internal-formatting-heads). These are not public functions called from standard library source. Type-checked formatted interpolations call the per-type head, and constant evaluation uses the same formatting core.

[Decision] Integers produce digit strings in each radix from their unsigned magnitude, placing a minus sign before it without negating signed minimum values in signed arithmetic. Radix prefixes are attached even to zero, using `0X` for `X`. Zero-padding is inserted after signs and prefixes, followed by shared display width and alignment. Width is a minimum and never truncates content.

[Decision] `f` for `Float` and `Float32` formats each `binary64`/`binary32` value directly in fixed-point notation using round half to even, rather than reinterpreting the shortest string as decimal before rounding. Omitted precision defaults to 6 digits. The implementation writes Rust's fixed-point formatting into a bounded buffer (source: [`std::fmt` precision and rounding rules](https://doc.rust-lang.org/std/fmt/index.html#precision), verified 2026-10-23). This differs from `Float.round` and `Float32.round`, which round ties away from zero; for example, precision 0 gives `2` for 2.5, `4` for 3.5, and `-2` and `-4` for their negatives.

[Decision] `f` for `Decimal` produces digits from coefficient and scale, applying round half to even when reducing digits and padding display zeros when increasing digits. Omitted precision preserves the original scale. Because formatting does not reconstruct a bounded `Decimal`, `.00` can be appended even to the maximum value. A minus sign on a `Decimal` rounded to zero is dropped, whereas float negative zero and zeros rounded from negative floats preserve their minus sign. NaN carries no sign, while `+` applies to positive `Infinity` as well. Zero-padding on non-finite values becomes space right-alignment.

[Decision] Omitting the kind preserves the existing per-type notation. Default alignment is right for numbers and left for all other types; when centering has an odd remainder, the extra space goes on the right. Width is measured per formatted value by the same algorithm as `String`'s default display width. ASCII digits, decimal point `.`, and fixed signs and prefixes are used without consulting locale settings. Rationale: Preserves per-type numeric meaning and display without varying results by terminal or locale.

### Character

| Function | Type | Value | Runtime error | Implementation |
|---|---|---|---|---|
| `Character.toInteger(c)` | `function(c: Character) -> Integer` | "Character" in [Basic types semantics](../01-spec/01-04-types-basic.md) | | Built-in |
| `Character.fromInteger(n)` | `function(n: Integer) -> Option[Character]` | Same as above | | Built-in |
| `Character.toString(c)` | `function(c: Character) -> String` | Same as above | | Built-in |
| `Character.isASCIIDigit(c)` | `function(c: Character) -> Boolean` | Whether `c` is in `'0'`–`'9'` | | Built-in |
| `Character.isASCIIWhitespace(c)` | `function(c: Character) -> Boolean` | Whether `c` is ASCII whitespace (U+0020, U+0009, U+000A, U+000D) | | Built-in |
| `Character.isAlphabetic(c)` | `function(c: Character) -> Boolean` | Whether `c` has Unicode `Alphabetic` property | | Built-in |
| `Character.isNumeric(c)` | `function(c: Character) -> Boolean` | Whether `c`'s Unicode general category is `Nd`, `Nl`, or `No` | | Built-in |
| `Character.isWhitespace(c)` | `function(c: Character) -> Boolean` | Whether `c` has Unicode `White_Space` property | | Built-in |
| `Character.isUppercase(c)` | `function(c: Character) -> Boolean` | Whether `c` has Unicode `Uppercase` property | | Built-in |
| `Character.isLowercase(c)` | `function(c: Character) -> Boolean` | Whether `c` has Unicode `Lowercase` property | | Built-in |
| `Character.toUppercase(c)` | `function(c: Character) -> String` | Uppercase string of `c` (below) | | Built-in |
| `Character.toLowercase(c)` | `function(c: Character) -> String` | Lowercase string of `c` (below) | | Built-in |

[Decision] Functions for classification and case conversion relying on Unicode character properties obey the following rules:

- Case conversion follows locale-independent Unicode case mappings (including special mappings). Because one character can map to multiple characters, `Character` case conversion returns `String` (`Character.toUppercase('ß')` is `"SS"`). Characters with no mapping become a single-character string of themselves.
- The Unicode version followed is that of the Rust standard library used to build the language implementation, shown by `benitoite --version` ([CLI](../06-tooling/06-01-cli.md)). Results of ASCII-only functions (such as `Character.isASCIIDigit`) do not depend on the Unicode version.

### String

Position and length functions (`byteLength`, `byteSlice`, `characterCount`, `characterAt`, `characterSlice`) are specified in [Basic types semantics](../01-spec/01-04-types-basic.md), and all are implemented as built-in functions. The declared result types of `byteLength` and `characterCount` are `refinement(r: Integer) where r = String.byteLength(s)` and `refinement(r: Integer) where r = String.characterCount(s)`, respectively, binding call results to the measure of the same argument (like `List` measures below).

[Decision] `String.displayWidth` and `String.displayWidthCJK` are pure functions returning display width. The shared core `base::display_width` computes display width and the number of U+0020 spaces short of a target width. U+0000–001F, U+007F–009F, U+2028, and U+2029 act as width-0 boundaries, and `unicode-width` 0.2.2's whole-string algorithm is applied to each maximal contiguous segment between boundaries and summed. Default and CJK modes follow that crate's `width` and `width_cjk`, respectively, including whole-string exceptions (source: [0.2.2 width rules](https://docs.rs/unicode-width/0.2.2/unicode_width/#rules-for-determining-width)). ANSI escape sequences are neither interpreted nor stripped, and width does not represent terminal cursor movement or maximum line width; column alignment assumes a single line free of control characters. Rationale: Defines width for every `String` without introducing value-dependent failures or dependence on terminal state.

[Decision] Adding `n` leading and `m` trailing U+0020 spaces produces width `n + original_width + m` in both modes; this additivity is not required for general string concatenation. Rationale: In the pinned version, `width_in_str` and `width_in_str_cjk` add width 1 for U+0020 and reset state to `DEFAULT`, scanning right-to-left, and U+0020 never begins an emoji presentation sequence (source: [0.2.2 generated source](https://github.com/unicode-rs/unicode-width/blob/v0.2.2/src/tables.rs)). The space count is 0 if the target is ≤ 0 or ≤ original width, and target minus original width otherwise. Total width, space count, and required size (original UTF-8 byte length plus spaces) are computed with checked integer arithmetic; the core does not allocate and returns required size as `u64`.

| Function | Type | Value | Implementation |
|---|---|---|---|
| `String.displayWidth(s)` | `function(s: String) -> Integer` | Default display width above | Built-in |
| `String.displayWidthCJK(s)` | `function(s: String) -> Integer` | CJK display width above | Built-in |
| `String.displayWidthPadStart(s, width)`, `String.displayWidthPadEnd(s, width)` | `function(s: String, width: Integer) -> String` | Pads the start / end with the number of U+0020 spaces needed to reach `width` under default display width | Built-in |
| `String.displayWidthPadStartCJK(s, width)`, `String.displayWidthPadEndCJK(s, width)` | `function(s: String, width: Integer) -> String` | Performs the same operation under CJK display width | Built-in |
| `String.isEmpty(s)` | `function(s: String) -> Boolean` | Whether `s` is the empty string | Built-in |
| `String.contains(s, part)` | `function(s: String, part: String) -> Boolean` | Whether `s` contains `part` as a substring; `true` if `part` is empty | Built-in |
| `String.startsWith(s, prefix)` | `function(s: String, prefix: String) -> Boolean` | Whether `s` starts with `prefix` | Built-in |
| `String.endsWith(s, suffix)` | `function(s: String, suffix: String) -> Boolean` | Whether `s` ends with `suffix` | Built-in |
| `String.byteIndexOf(s, part)` | `function(s: String, part: String) -> Option[Integer]` | Byte offset of first occurrence of `part`, or `Option.None` if absent; `Option.Some(0)` if `part` is empty | Built-in |
| `String.split(s, separator)` | `function(s: String, separator: String) -> List[String]` | Below | Built-in |
| `String.lines(s)` | `function(s: String) -> List[String]` | Below | Built-in |
| `String.join(xs, separator)` | `function(xs: List[String], separator: String) -> String` | Concatenates elements of `xs` in order with `separator` between them; empty string if `xs` is empty | Built-in |
| `String.trim(s)` | `function(s: String) -> String` | Removes leading and trailing ASCII whitespace (`Character.isASCIIWhitespace`) | Built-in |
| `String.replace(s, old, new)` | `function(s: String, old: String, new: String) -> String` | Replaces all non-overlapping occurrences of `old` in `s` from the start with `new`; returns `s` if `old` is empty | Built-in |
| `String.repeat(s, n)` | `function(s: String, n: Integer) -> String` | Concatenates `s` `n` times; empty string if `n` ≤ 0 | Built-in |
| `String.characters(s)` | `function(s: String) -> List[Character]` | List of scalar values of `s` in order | Built-in |
| `String.fromCharacters(cs)` | `function(cs: List[Character]) -> refinement(r: String) where String.characterCount(r) = List.length(cs)` | String concatenating characters of `cs` in order; character count equals length of `cs` | Built-in |
| `String.toUppercase(s)` | `function(s: String) -> String` | String concatenating `Character.toUppercase` of each character in `s` | Built-in |
| `String.toLowercase(s)` | `function(s: String) -> String` | Lowercase string of `s`; word-final Greek sigma becomes `ς` | Built-in |
| `String.charactersIn(text, minimum, maximum)` | `function(text: String, minimum: Character, maximum: Character) -> Boolean` | Whether every scalar value in `text` is ≥ `minimum` and ≤ `maximum` in scalar value order; `true` for empty string; `false` for non-empty strings if `minimum > maximum` | Built-in |

[Decision] On direct calls to `String.charactersIn` where `minimum` and `maximum` are character literals and `text` is a local value or literal, the result is typed as a refined `Boolean` in the same form as `Float` classification functions (with `P` the `String.charactersIn` predicate on `text`). In the true branch, `text` can be passed to a refined position such as `refinement(v: String) where String.charactersIn(text: v, minimum: 'a', maximum: 'z')`. Calls with non-literal endpoints attach no refinement to the result. Rationale: `charactersIn` predicates inside refinements map to character-membership predicates only when endpoints are literals.

[Decision] The character count of a `String.fromCharacters` result can be proved from length facts on the argument `List`, both for arguments carrying length refinements and for direct calls passing value-only list literals (`String.fromCharacters(cs: ['a', 'é', 'c'])`), allowing the result to be used as `refinement(s: String) where String.characterCount(s) = 3`. Because the result's UTF-8 byte length (`String.byteLength`) is not determined by character count, a refinement claiming byte length in the same way is rejected with `E0474`.

[Decision] The four display-width padding functions are pure and return the original value unchanged when `width` ≤ 0 or ≤ original width; otherwise they pad only with U+0020 and never truncate content. When allocation succeeds, the result's width in the corresponding mode is `max(original_width, width)`. Display width is pinned to Unicode 17.0.0 and kept distinct from the Unicode version for `Character` classification/conversion; mode is never selected automatically from terminal or locale. Required UTF-8 byte length is checked against the logical limit before checked conversion to `usize` and shared heap accounting/allocation, without allocating spaces as a temporary string. Success is not guaranteed for huge dynamic `width` values. Rationale: Avoids truncating original content and repeatedly padding with zero-width fill characters.

[Provisional] `String.split(s: s, separator: sep)` returns:

- When `sep` is non-empty: the list of substrings obtained by splitting `s` on non-overlapping occurrences of `sep` from the start. Empty strings appear before/after separators and between consecutive separators. The result always has at least 1 element; if `s` is empty, it is `[""]` (`String.split(s: "a,,b", separator: ",")` is `["a", "", "b"]`).
- When `sep` is empty: the list of single-character strings for each scalar value in `s`; if `s` is empty, `[]`.

[Provisional] `String.lines(s)` splits `s` into lines separated by LF (U+000A), removing one trailing CR (U+000D) from each line if present. A trailing LF at the end of `s` does not produce a trailing empty line; if `s` is empty, the result is `[]` (`String.lines("a\r\nb\n")` is `["a", "b"]`, and `String.lines("a\n\nb")` is `["a", "", "b"]`).

### List

[Decision] `List[T]` does not expose constructors; lists are constructed and decomposed only with list literals and functions of the `List` module. `List[T]` is represented as an indexable persistent vector, specified in "Internal representation of List" below.

| Function | Type | Value | Complexity | Implementation |
|---|---|---|---|---|
| `List.length(xs)` | `function[T](xs: List[T]) -> refinement(r: Integer) where r = List.length(xs)` | Number of elements | O(1) | Built-in |
| `List.isEmpty(xs)` | `function[T](xs: List[T]) -> refinement(r: Boolean) where (r = true and List.length(xs) = 0) or (not (r = true) and not (List.length(xs) = 0))` | Whether empty | O(1) | Built-in |
| `List.head(xs)` | `function[T](xs: List[T]) -> Option[T]` | First element; `Option.None` if empty | O(log n) | Built-in |
| `List.tail(xs)` | `function[T](xs: List[T]) -> Option[List[T]]` | List without the first element; `Option.None` if empty | O(log n) | Built-in |
| `List.get(xs, i)` | `function[T](xs: List[T], i: Integer) -> Option[T]` | Element at position `i` (0-based); `Option.None` if `i` is out of range | O(log n) | Built-in |
| `List.prepend(xs, x)` | `function[T](xs: List[T], x: T) -> refinement(r: List[T]) where List.length(r) = List.length(xs) + 1` | List with `x` added at the start | O(log n) | Built-in |
| `List.append(xs, x)` | `function[T](xs: List[T], x: T) -> refinement(r: List[T]) where List.length(r) = List.length(xs) + 1` | List with `x` added at the end | O(log n) | Built-in |
| `List.concatenate(xs, ys)` | `function[T](xs: List[T], ys: List[T]) -> refinement(r: List[T]) where List.length(r) = List.length(xs) + List.length(ys)` | List with `ys` following `xs` | O(log n) | Built-in |
| `List.reverse(xs)` | `function[T](xs: List[T]) -> refinement(r: List[T]) where List.length(r) = List.length(xs)` | List in reverse order | O(n) | Built-in |
| `List.take(xs, n)` | `function[T](xs: List[T], n: Integer) -> List[T]` | First `n` elements; `[]` if `n` ≤ 0, `xs` if `n` ≥ length | O(log n) | Built-in |
| `List.drop(xs, n)` | `function[T](xs: List[T], n: Integer) -> List[T]` | List without the first `n` elements; `xs` if `n` ≤ 0, `[]` if `n` ≥ length | O(log n) | Built-in |
| `List.range(start, stop)` | `function(start: Integer, stop: Integer) -> List[Integer]` | List of integers ≥ `start` and < `stop` in ascending order; `[]` if `stop` ≤ `start` | O(stop − start) | Built-in |
| `List.contains(xs, x)` | `function[T: equality](xs: List[T], x: T) -> Boolean` | Whether any element equals `x` under `=` | O(n) | Built-in |
| `List.sort(xs)` | `function[T: ordered](xs: List[T]) -> List[T]` | List sorted in ascending order (below) | O(n log n) | Built-in |
| `List.map(xs, f)` | `function[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E) -> refinement(r: List[U]) where List.length(r) = List.length(xs) uses E` | List of results of applying `f` to each element | O(n log n) | Source |
| `List.filter(xs, p)` | `function[T, effect E](xs: List[T], p: function(value: T) -> Boolean uses E) -> refinement(r: List[T]) where List.length(r) <= List.length(xs) uses E` | List of elements for which `p` returns `true`, preserving order | O(n log n) | Source |
| `List.fold(xs, initial, f)` | `function[T, A, effect E](xs: List[T], initial: A, f: function(acc: A, value: T) -> A uses E) -> A uses E` | Value folded from `initial` using `f(acc: acc, value: x)` from first element onward | O(n) | Source |
| `List.forEach(xs, f)` | `function[T, effect E](xs: List[T], f: function(value: T) -> Unit uses E) -> Unit uses E` | Applies `f` to each element | O(n) | Source |
| `List.any(xs, p)` | `function[T, effect E](xs: List[T], p: function(value: T) -> Boolean uses E) -> Boolean uses E` | Whether `p` returns `true` for any element | O(n) | Source |
| `List.all(xs, p)` | `function[T, effect E](xs: List[T], p: function(value: T) -> Boolean uses E) -> Boolean uses E` | Whether `p` returns `true` for all elements; `true` if empty | O(n) | Source |
| `List.find(xs, p)` | `function[T, effect E](xs: List[T], p: function(value: T) -> Boolean uses E) -> Option[T] uses E` | First element for which `p` returns `true` | O(n) | Source |
| `List.at(xs, i)` | `function[T](xs: List[T], i: refinement(k: Integer) where 0 <= k and k < List.length(xs)) -> T` | Element at position `i` (0-based); accepts only calls where type checking proves `i` is in range | O(log n) | Source |

In complexities, `n` is the length of `xs` (for `List.concatenate`, the sum of the lengths of the two lists). The logarithm base of O(log n) is the tree branching factor (32), making it a small constant for practical lengths. Complexities for functions taking functions count each invocation of the passed function as 1.

`equality` in `List.contains`'s type is the built-in constraint requiring `T` to be an equality type, which users can also write in function types ([Type system](../01-spec/01-06-type-system.md)). `ordered` in `List.sort`'s type is the constraint requiring `T` to belong to the set of types supporting ordering comparison operators ("Operator typing" in [Type system](../01-spec/01-06-type-system.md), including `Byte` and `Decimal`). Operator-type-set constraints cannot be written in user function types and can be carried only by standard library functions.

[Provisional] `List.sort` is a stable sort preserving the relative order of equal elements. Ordering follows `<` ([Basic types semantics](../01-spec/01-04-types-basic.md)), except that NaN for `Float` and `Float32` is placed after all other values while preserving the original order among NaNs, and `0.0` and `-0.0` are treated as equal.

Because appending at the end and indexing take logarithmic time, scripts may build lists by appending one element at a time with `List.append` and may read elements sequentially by index.

[Decision] Refined result types in the table express relationships between result and argument lengths that callers can use as facts (`List.append(xs: xs, x: 1)` produces a non-empty list; `List.map` produces the same length as `xs`). Although the declared types of `List.head` and `List.tail` have no refinements as shown in the table, type checking supplies precise result types unwritable in surface syntax from the built-in function table: `List.head(xs)` carries the refinement "not `Option.None` or length of `xs` is 0", and `List.tail(xs)` additionally carries "not `Option.Some` or the length of `Some`'s inner list is 1 less than the length of `xs`". Before using the table, the unrefined base of the precise type is verified to match the declared type. Rationale: The precise types test the constructors of `Option` and, for `tail`, observe the list inside `Option.Some`. Surface predicates cannot write either form for `Option`: `Option.isSome` and `Option.isNone` are ordinary standard-library functions rather than generated constructor tests usable in a predicate (E0469), and no surface projection reads a data constructor's positional field. Generated constructor tests of user data types and record field projections can be written in user refinements ("Refinement types" in [Type system](../01-spec/01-06-type-system.md)); the formalization's standard signatures carry these relationships regardless.

[Decision] `List.at` is a function whose call site proves during type checking that the index is in range—from an index refinement, or a comparison condition against a length bound first (`bind n <- List.length(xs: xs)` followed by `if 0 <= i and i < n then List.at(xs: xs, i: i) … end if`; comparing `List.length(xs)` directly in the condition does not prove the index in range), etc.—rejecting unproved calls with `E0474`. The `Option`-returning contract of `List.get` is unchanged. `List.at`'s body invokes a private built-in function that fetches the element directly, halting with an internal error (`Stop::Internal`) if an out-of-bounds index ever arrives.

[Decision] Under an expected type with a length refinement, a list literal has its element count as its length (`bind a: refinement(v: List[Integer]) where List.length(v) = 2 <- [1, block 2 end block]`). In call argument positions, a literal whose elements are all value expressions (local values, literals, signed literals, `Unit`, nullary constructors, and parenthesized forms of these)—including parenthesized literals—is treated as a value to instantiate other arguments' telescopes and result types; for example, `takes(xs: [1, 2])` can be passed to parameter `xs: refinement(v: List[Integer]) where List.length(v) = 2`. Literals containing non-value element expressions are not treated as values in argument positions. Elements are checked against the expected parameter's element type, and literals are not treated as values unless the expected type is `List` ("Value terms and binding relations" in [Type checker](../02-impl/02-05-typechecker.md#value-terms-and-binding-relations)).

[Decision] A body passing an empty list whose type argument is undetermined (`NonEmptyList.head([])`, `Range.getFrom(checked: c, ys: [])`, or any `[]` lacking information to determine its element type) to a refined position reports `E0407` at that value's position. Because an undetermined-type binding remains in the refinement obligation's context, checking never drops that binding to accept the remainder.

### Option

All `Option` functions are defined in standard library source.

[Decision] Function names follow Rust's names converted to `lowerCamelCase`, and functions like `unwrap` that raise a runtime error on `Option.None` are omitted. However, because `Result`'s failure constructor is named `Result.Error`, the `err` part of Rust's names becomes `Error` (`Result.mapError`, `Result.isError`).

| Function | Type | Value |
|---|---|---|
| `Option.map(o, f)` | `function[T, U, effect E](o: Option[T], f: function(value: T) -> U uses E) -> Option[U] uses E` | `Option.Some(f(x))` if `Option.Some(x)`; `Option.None` if `Option.None` |
| `Option.andThen(o, f)` | `function[T, U, effect E](o: Option[T], f: function(value: T) -> Option[U] uses E) -> Option[U] uses E` | `f(x)` if `Option.Some(x)`; `Option.None` if `Option.None` |
| `Option.unwrapOr(o, fallback)` | `function[T](o: Option[T], fallback: T) -> T` | `x` if `Option.Some(x)`; `fallback` if `Option.None` |
| `Option.isSome(o)` | `function[T](o: Option[T]) -> Boolean` | Whether `Option.Some` |
| `Option.isNone(o)` | `function[T](o: Option[T]) -> Boolean` | Whether `Option.None` |
| `Option.okOr(o, error)` | `function[T, X](o: Option[T], error: X) -> Result[T, X]` | `Result.Ok(x)` if `Option.Some(x)`; `Result.Error(error)` if `Option.None` |

### Result

All `Result` functions are defined in standard library source, following the same naming conventions as `Option`.

| Function | Type | Value |
|---|---|---|
| `Result.map(r, f)` | `function[T, U, X, effect E](r: Result[T, X], f: function(value: T) -> U uses E) -> Result[U, X] uses E` | `Result.Ok(f(x))` if `Result.Ok(x)`; `Result.Error(e)` if `Result.Error(e)` |
| `Result.mapError(r, f)` | `function[T, X, Y, effect E](r: Result[T, X], f: function(error: X) -> Y uses E) -> Result[T, Y] uses E` | `Result.Ok(x)` if `Result.Ok(x)`; `Result.Error(f(e))` if `Result.Error(e)` |
| `Result.andThen(r, f)` | `function[T, U, X, effect E](r: Result[T, X], f: function(value: T) -> Result[U, X] uses E) -> Result[U, X] uses E` | `f(x)` if `Result.Ok(x)`; `Result.Error(e)` if `Result.Error(e)` |
| `Result.unwrapOr(r, fallback)` | `function[T, X](r: Result[T, X], fallback: T) -> T` | `x` if `Result.Ok(x)`; `fallback` if `Result.Error` |
| `Result.isOk(r)` | `function[T, X](r: Result[T, X]) -> Boolean` | Whether `Result.Ok` |
| `Result.isError(r)` | `function[T, X](r: Result[T, X]) -> Boolean` | Whether `Result.Error` |
| `Result.ok(r)` | `function[T, X](r: Result[T, X]) -> Option[T]` | `Option.Some(x)` if `Result.Ok(x)`; `Option.None` if `Result.Error` |

### Assert (first release)

[Decision] Prelude module `Assert` declares effect `Assert.Check` representing test expectation checks. Its operations (`Assert.equal`, `Assert.notEqual`, `Assert.isTrue`, `Assert.fail`) are specified in [User program testing](../06-tooling/06-04-test-runner.md).

[Provisional] Standard library declarations carry the `@deprecated` attribute when deprecated ("Attributes (first release)" in [Syntax](../01-spec/01-02-syntax.md)).

### Task and TaskGroup (first release)

[Decision] `Task` module functions for spawning tasks and awaiting results and the task-group resource type `TaskGroup` are specified in [Concurrency](../01-spec/01-11-concurrency.md); all are implemented as built-in functions. `Task` and `TaskGroup` belong to the prelude. Types of `Task.await`, `TaskGroup.open`, `TaskGroup.spawn`, `Task.race`, and `Task.withTimeout` include prelude `State`, while types of `Task.all` and `Task.allOk` carry only the effects of the passed functions; exact types are specified in [Concurrency](../01-spec/01-11-concurrency.md). These are built-in functions rather than effect operations and cannot be handled by handlers. `TaskGroup.open()` can be written only as the expression of a `with` binding. Elapsed-time sleeping is `Clock.sleep` in `Benitoite.IO.Clock`. `Task[T]` is an opaque type and not an equality type. The HTTP server and client are specified in [Network modules](03-09-network.md).

### Reference and Lazy (first release)

[Decision] Mutable cell type `Reference[T]` and explicit laziness type `Lazy[T]` belong to the prelude. `Reference` functions (`Reference.new`, `Reference.get`, `Reference.set`, `Reference.update`) are specified in "Mutable cells (first release)" in [Effects](../01-spec/01-07-effects.md), and `Lazy.force` in "Explicit laziness (first release)" in [Evaluation semantics](../01-spec/01-08-evaluation.md) and "Types of explicit laziness (first release)" in [Type system](../01-spec/01-06-type-system.md). All are implemented as built-in functions. `Reference.update` and `Lazy.force` are implemented with dedicated instructions because they call passed functions ([Runtime](../02-impl/02-09-runtime.md)).

### Byte (first release)

[Decision] `Byte` is the basic integer type from 0 through 255. Conversion functions (`Byte.fromInteger`, `Byte.toInteger`, `Byte.toString`) and bitwise operation functions are specified in "Byte (first release)" and "Bitwise operations (first release)" in [Basic types semantics](../01-spec/01-04-types-basic.md), and all are implemented as built-in functions.

### Decimal and RoundingMode (first release)

[Decision] `Decimal` is the basic type for decimal numbers. Rounding functions (`Decimal.round`, `Decimal.absolute`) and conversion functions (`Decimal.fromInteger`, `Decimal.truncate`, `Decimal.toFloat`, `Decimal.fromFloat`, `Decimal.toString`, `Decimal.parse`) are specified in "Decimal (first release)" and "Type conversions" in [Basic types semantics](../01-spec/01-04-types-basic.md), and all are implemented as built-in functions. `RoundingMode`, which selects rounding behavior, is an algebraic data type with public constructors ([Algebraic data types and pattern matching](../01-spec/01-05-data-types.md)).

### Pair and Triple (first release)

[Decision] Tuple types `Pair[A, B]` and `Triple[A, B, C]` are algebraic data types with a single constructor each ([Algebraic data types and pattern matching](../01-spec/01-05-data-types.md)). Tuples of 4 or more elements are written by declaring a user `record`.

| Function | Type | Value | Implementation |
|---|---|---|---|
| `Pair.first(p)` | `function[A, B](p: Pair[A, B]) -> A` | First element | Source |
| `Pair.second(p)` | `function[A, B](p: Pair[A, B]) -> B` | Second element | Source |
| `Triple.first(t)` | `function[A, B, C](t: Triple[A, B, C]) -> A` | First element | Source |
| `Triple.second(t)` | `function[A, B, C](t: Triple[A, B, C]) -> B` | Second element | Source |
| `Triple.third(t)` | `function[A, B, C](t: Triple[A, B, C]) -> C` | Third element | Source |

[Decision] Inside a refinement predicate, these five functions are field projections of the constructor, so a type such as `refinement(p: Pair[Integer, Integer]) where Pair.first(p) <= Pair.second(p)` can relate the elements ("Refinement types" in [Type system](../01-spec/01-06-type-system.md)). In a function body they are ordinary calls whose results carry no fact from the refinement; take the value apart with a `match` arm such as `case Pair(a, b) -> ...` to use the relation.

### Map and Set (first release)

[Decision] `Map[K, V]` and `Set[T]` are persistent collections whose constructors are not public. Updating functions return new values without modifying the original. Key and set-element types must be key types ("Key types (first release)" in [Type system](../01-spec/01-06-type-system.md)). Iteration order (the order in which `Map.toList`, etc. emit elements) is ascending key order below.

| Function | Type | Value | Complexity |
|---|---|---|---|
| `Map.empty()` | `function[K: key, V]() -> Map[K, V]` | Empty map | O(1) |
| `Map.fromList(pairs)` | `function[K: key, V](pairs: List[Pair[K, V]]) -> refinement(r: Map[K, V]) where Map.size(r) <= List.length(pairs)` | Map built by inserting pairs in order; on duplicate keys, the later pair's value wins | O(n log n) |
| `Map.toList(m)` | `function[K: key, V](m: Map[K, V]) -> refinement(r: List[Pair[K, V]]) where List.length(r) = Map.size(m)` | List of pairs in key order | O(n) |
| `Map.get(m, k)` | `function[K: key, V](m: Map[K, V], k: K) -> Option[V]` | Value for `k`, or `Option.None` if absent | O(log n) |
| `Map.set(m, k, value)` | `function[K: key, V](m: Map[K, V], k: K, value: V) -> refinement(r: Map[K, V]) where Map.size(r) = Map.size(m) or Map.size(r) = Map.size(m) + 1` | Map with `k` mapped to `value` | O(log n) |
| `Map.remove(m, k)` | `function[K: key, V](m: Map[K, V], k: K) -> refinement(r: Map[K, V]) where Map.size(r) = Map.size(m) or Map.size(r) = Map.size(m) - 1` | Map with `k` removed; equal to `m` if `k` is absent | O(log n) |
| `Map.contains(m, k)` | `function[K: key, V](m: Map[K, V], k: K) -> Boolean` | Whether `k` is present | O(log n) |
| `Map.size(m)` | `function[K: key, V](m: Map[K, V]) -> refinement(r: Integer) where r = Map.size(m)` | Number of pairs | O(1) |
| `Map.keys(m)` | `function[K: key, V](m: Map[K, V]) -> refinement(r: List[K]) where List.length(r) = Map.size(m)` | List of keys in key order | O(n) |
| `Map.values(m)` | `function[K: key, V](m: Map[K, V]) -> refinement(r: List[V]) where List.length(r) = Map.size(m)` | List of values in key order | O(n) |

| Function | Type | Value | Complexity |
|---|---|---|---|
| `Set.empty()` | `function[T: key]() -> Set[T]` | Empty set | O(1) |
| `Set.fromList(xs)` | `function[T: key](xs: List[T]) -> refinement(r: Set[T]) where Set.size(r) <= List.length(xs)` | Set of elements of `xs` | O(n log n) |
| `Set.toList(s)` | `function[T: key](s: Set[T]) -> refinement(r: List[T]) where List.length(r) = Set.size(s)` | List of elements in key order | O(n) |
| `Set.contains(s, x)` | `function[T: key](s: Set[T], x: T) -> Boolean` | Whether `x` is present | O(log n) |
| `Set.add(s, x)` | `function[T: key](s: Set[T], x: T) -> refinement(r: Set[T]) where Set.size(r) = Set.size(s) or Set.size(r) = Set.size(s) + 1` | Set with `x` added | O(log n) |
| `Set.remove(s, x)` | `function[T: key](s: Set[T], x: T) -> refinement(r: Set[T]) where Set.size(r) = Set.size(s) or Set.size(r) = Set.size(s) - 1` | Set with `x` removed | O(log n) |
| `Set.size(s)` | `function[T: key](s: Set[T]) -> refinement(r: Integer) where r = Set.size(s)` | Number of elements | O(1) |
| `Set.union(a, b)` | `function[T: key](a: Set[T], b: Set[T]) -> refinement(r: Set[T]) where Set.size(a) <= Set.size(r) and (Set.size(b) <= Set.size(r) and Set.size(r) <= Set.size(a) + Set.size(b))` | Union | O(m log(n/m + 1)), where `m` and `n` are the smaller and larger element counts |
| `Set.intersection(a, b)` | `function[T: key](a: Set[T], b: Set[T]) -> refinement(r: Set[T]) where Set.size(r) <= Set.size(a) and Set.size(r) <= Set.size(b)` | Intersection | Same as above |
| `Set.difference(a, b)` | `function[T: key](a: Set[T], b: Set[T]) -> refinement(r: Set[T]) where Set.size(r) <= Set.size(a)` | Difference | Same as above |

Refined result types in the tables express relationships between result sizes and argument sizes/lengths that callers can use as facts. `Set.union`'s result refinement is written as a right-associated conjunction. Rationale: Matches the nesting shape of the formalization's standard signature so predicates translated by type checking agree in structure. `key` in the table types is the built-in constraint requiring `K` and `T` to be key types; users can also write it in function types, enabling generic functions using `Map` and `Set` (such as `function countBy[T, K: key](xs: List[T], f: function(value: T) -> K) -> Map[K, Integer]`; [Type system](../01-spec/01-06-type-system.md)).

[Decision] `Map` and `Set` functions taking functions as arguments are as follows. All are written in standard library source and invoke the passed function in key order ("Common rules for functions taking functions" above). Complexities count each invocation of the passed function as 1.

| Function | Type | Value | Complexity |
|---|---|---|---|
| `Map.map(m, f)` | `function[K: key, V, U, effect E](m: Map[K, V], f: function(key: K, value: V) -> U uses E) -> refinement(r: Map[K, U]) where Map.size(r) = Map.size(m) uses E` | Map replacing each pair's value with `f(key: k, value: v)`, keeping keys unchanged | O(n) |
| `Map.filter(m, p)` | `function[K: key, V, effect E](m: Map[K, V], p: function(key: K, value: V) -> Boolean uses E) -> refinement(r: Map[K, V]) where Map.size(r) <= Map.size(m) uses E` | Map of only pairs for which `p(key: k, value: v)` returns `true` | O(n) |
| `Map.fold(m, initial, f)` | `function[K: key, V, A, effect E](m: Map[K, V], initial: A, f: function(acc: A, key: K, value: V) -> A uses E) -> A uses E` | Value folded from `initial` in key order using `f(acc: acc, key: k, value: v)` | O(n) |
| `Map.forEach(m, f)` | `function[K: key, V, effect E](m: Map[K, V], f: function(key: K, value: V) -> Unit uses E) -> Unit uses E` | Applies `f` to each pair | O(n) |
| `Set.map(s, f)` | `function[T: key, U: key, effect E](s: Set[T], f: function(value: T) -> U uses E) -> refinement(r: Set[U]) where Set.size(r) <= Set.size(s) uses E` | Set of results of applying `f` to each element; equal results deduplicate | O(n log n) |
| `Set.filter(s, p)` | `function[T: key, effect E](s: Set[T], p: function(value: T) -> Boolean uses E) -> refinement(r: Set[T]) where Set.size(r) <= Set.size(s) uses E` | Set of only elements for which `p` returns `true` | O(n) |
| `Set.fold(s, initial, f)` | `function[T: key, A, effect E](s: Set[T], initial: A, f: function(acc: A, value: T) -> A uses E) -> A uses E` | Value folded from `initial` in key order using `f(acc: acc, value: x)` | O(n) |
| `Set.forEach(s, f)` | `function[T: key, effect E](s: Set[T], f: function(value: T) -> Unit uses E) -> Unit uses E` | Applies `f` to each element | O(n) |

`Map.map` transforms the key-ordered list of pairs with `List.map` and replaces values onto the original keys in order using private built-in function `replaceValues` (`function[K: key, V, U](m: Map[K, V], values: refinement(vs: List[U]) where List.length(vs) = Map.size(m)) -> refinement(r: Map[K, U]) where Map.size(r) = Map.size(m)`). `Map.filter`, `Set.map`, and `Set.filter` likewise process the list of pairs or elements via `List.map`/`List.filter` and rebuild. `replaceValues` is not `public` and cannot be called by users.

[Decision] There is no literal syntax for `Map` or `Set`. `Map.fromList`, `Set.fromList`, `Map.empty()`, and `Set.empty()` can be written in constant expressions ("Constants (first release)" in [Syntax](../01-spec/01-02-syntax.md)). Outside constant expressions, when a literal list argument to `Map.fromList` contains two or more pairs whose keys are constant expressions with the same value, the language implementation emits a warning; the same applies to elements of `Set.fromList`. Warnings do not stop checking or execution, and values follow the table (the later pair's value wins). Inside constant expressions, duplicate keys are an error.

[Provisional] Key order is the total order defined on values of key types as follows:

- Integers of each width and `Decimal` compare numerically; `String` uses the same order as `<` (lexicographic on scalar value sequences); `Character` compares by scalar value. `Boolean` orders `false` before `true`, and `Unit` has a single value.
- Algebraic data type values compare constructors first in declaration order, and for the same constructor compare arguments from first to last (lexicographically). Records compare as single-constructor types with fields in declaration order, as do `Pair` and `Triple`.
- `List` and `Bytes` compare elements from first to last, ordering the shorter value first when one is a prefix of the other (lexicographically).
- `Set` compares as its list of elements in key order; `Map` compares as its list of pairs in key order.

`Decimal` values that are numerically equal are the same key even if their scales differ (`1.0m` and `1.00m`). When inserting a key already present in a map or set (`Map.set`, `Set.add`, `Map.fromList`, etc.), the existing key is preserved (`Map.set` replaces only the value). For elements present in both sets, `Set.union` and `Set.intersection` preserve the element from the first set; every element in `Set.difference` comes from the first set.

[Provisional] `Map` and `Set` are represented as balanced binary trees. The tree kind (weight-balanced trees) and node contents are specified in "Value representation" in [Virtual machine](../02-impl/02-08-vm.md). Nodes are immutable after creation, and updates copy only the path from the root to modified nodes. In compiler tests, as with lists, sequences of operations are applied simultaneously to a simple model (Rust's `BTreeMap` and `BTreeSet`) to verify matching contents and key order. Tree balance invariants are verified not in tests but by `debug_assert!` inside the implementation in debug builds.

### Bytes and ByteOrder (first release)

[Decision] `Bytes` is an immutable byte-sequence type whose elements are `Byte`. `Bytes` is an equality type. It has no literal syntax and is constructed with the following functions. Functions taking positions return `Option.None` if positions are invalid.

| Function | Type | Value | Complexity |
|---|---|---|---|
| `Bytes.empty()` | `function() -> Bytes` | Empty byte sequence | O(1) |
| `Bytes.fromList(bs)` | `function(bs: List[Byte]) -> refinement(r: Bytes) where Bytes.length(r) = List.length(bs)` | Byte sequence from `bs` in order | O(n) |
| `Bytes.fromIntegers(ns)` | `function(ns: List[Integer]) -> Option[Bytes]` | Byte sequence converting each value in `ns` to `Byte`; `Option.None` if any value is outside 0–255 | O(n) |
| `Bytes.fromHex(s)` | `function(s: String) -> Option[Bytes]` | Byte sequence parsed from 2 hex digits per byte; `Option.None` if rules below are not met | O(n) |
| `Bytes.fromBinary(s)` | `function(s: String) -> Option[Bytes]` | Byte sequence parsed from 8 binary digits per byte; `Option.None` if rules below are not met | O(n) |
| `Bytes.toList(b)` | `function(b: Bytes) -> refinement(r: List[Byte]) where List.length(r) = Bytes.length(b)` | List of elements | O(n) |
| `Bytes.toHex(b)` | `function(b: Bytes) -> String` | String of 2 lowercase hex digits per byte with no separators | O(n) |
| `Bytes.toBinary(b)` | `function(b: Bytes) -> String` | String of 8 binary digits per byte with no separators | O(n) |
| `Bytes.length(b)` | `function(b: Bytes) -> refinement(r: Integer) where r = Bytes.length(b)` | Byte count | O(1) |
| `Bytes.get(b, i)` | `function(b: Bytes, i: Integer) -> Option[Byte]` | Byte at position `i` | O(1) |
| `Bytes.slice(b, start, stop)` | `function(b: Bytes, start: Integer, stop: Integer) -> Option[Bytes]` | Byte sequence from `start` up to (excluding) `stop` | O(n) |
| `Bytes.concatenate(a, b)` | `function(a: Bytes, b: Bytes) -> Bytes` | Byte sequence with `b` following `a` | O(n) |
| `Bytes.readUnsigned(b, offset, count, order)` | `function(b: Bytes, offset: Integer, count: Integer, order: ByteOrder) -> Option[Integer]` | `count` bytes starting at `offset` read as an unsigned integer in byte order `order` | O(count) |
| `Bytes.readSigned(b, offset, count, order)` | `function(b: Bytes, offset: Integer, count: Integer, order: ByteOrder) -> Option[Integer]` | Same, read as a two's-complement signed integer | O(count) |
| `Bytes.fromUnsigned(n, count, order)` | `function(n: Integer, count: Integer, order: ByteOrder) -> Option[Bytes]` | `n` encoded as `count` unsigned bytes; `Option.None` if it does not fit | O(count) |
| `Bytes.fromSigned(n, count, order)` | `function(n: Integer, count: Integer, order: ByteOrder) -> Option[Bytes]` | `n` encoded as `count` two's-complement signed bytes; `Option.None` if it does not fit | O(count) |
| `String.toUTF8(s)` | `function(s: String) -> Bytes` | UTF-8 byte sequence of `s` | O(n) |
| `String.fromUTF8(b)` | `function(b: Bytes) -> Option[String]` | String decoded from `b` as UTF-8; `Option.None` if invalid UTF-8 | O(n) |

- `count` must be between 1 and 8 inclusive, returning `Option.None` otherwise. When `count` is 8 in `Bytes.readUnsigned` and the value exceeds the range of `Integer`, `Option.None` is also returned.
- `Bytes.fromHex` and `Bytes.fromBinary` skip `_` and space (U+0020) as separators. Hexadecimal digits accept both uppercase and lowercase. Excluding separators, the digit count must be a multiple of 2 for hexadecimal and a multiple of 8 for binary.
- `String.fromUTF8` neither replaces nor drops invalid UTF-8 (the same policy under which `File.readText` treats invalid UTF-8 as an error; "Common rules" in [IO modules](03-07-io-modules.md)). A leading BOM (U+FEFF) is not stripped.
- `ByteOrder` is an algebraic data type with constructors `ByteOrder.BigEndian` (most significant byte first) and `ByteOrder.LittleEndian` (least significant byte first) ([Algebraic data types and pattern matching](../01-spec/01-05-data-types.md)).
- Reading and writing files uses `File.readBytes` and `File.writeBytes` ([Effects](../01-spec/01-07-effects.md)). Base64 conversion uses `Benitoite.Encoding` ([Text and data processing](03-08-text-and-data.md)). Character encodings other than UTF-8 and encodings other than Base64 are not included in the first release.

[Provisional] `Bytes` is represented as a contiguous sequence of bytes in a single heap object and is immutable after creation. Because `Bytes.slice` copies the range's bytes into a new value without sharing memory with the original, its complexity is proportional to the result's byte count. A representation sharing backing storage via offset and length is not included in the first release (TODO-218 in docs/todo).

### Standard type classes (first release)

[Decision] Standard library module `Benitoite.Trait` holds the standard type classes and the comparison-result type `Ordering`. `Benitoite.Trait` is not in the prelude; using it requires `import Benitoite.Trait`, writing type classes as `Trait.Monad`, methods as `Trait.Monad.flatMap(x: x, f: f)`, and constraints as `[F: Trait.Monad]`. Rules for type class declarations and implementations (including superclasses and methods whose implementation is selected by return type) are specified in "Type classes (first release)" in [Type system](../01-spec/01-06-type-system.md).

[Decision] Methods of standard type classes duplicate the roles of existing functions (`Trait.Functor.map` alongside `Option.map` and `List.map`, `Trait.Foldable.fold` alongside `List.fold`, etc.). This is an exception to Principle 5 ([Goals and design principles](../00-overview/00-01-goals.md)) made for the learning goal. Existing functions are retained and not hidden.

```text
import Benitoite.Trait

function pairUp[F[_]: Trait.Monad, A, B](xs: F[A], ys: F[B]) -> F[Pair[A, B]]
  return Trait.Monad.flatMap(x: xs, f: lambda(value) return pairWith(left: value, ys: ys))
end function

function pairWith[F[_]: Trait.Functor, A, B](left: A, ys: F[B]) -> F[Pair[A, B]]
  return Trait.Functor.map(x: ys, f: lambda(value) return Pair(left, value))
end function
```

The body of `pairUp` can also use superclass constraint `Trait.Functor` via `F`'s `Trait.Monad` constraint. The value of `pairUp(xs: [1, 2], ys: ["a", "b"])` is a list of 4 tuples.

`Ordering` is an algebraic data type declaring constructors `Ordering.Less`, `Ordering.Equal`, and `Ordering.Greater` in that order.

Notation `f(a, b)` in the function column indicates declared parameter names and order, distinct from call argument expression syntax.

In the tables and descriptions below, names in `Benitoite.Trait` are written without `Trait.` (`Show.show`, `Ordering.Less`). In user programs, write `import Benitoite.Trait` and qualify with `Trait.`, as in `Trait.Show.show` and `Trait.Ordering.Less`.

| Type class | Superclasses | Methods |
|---|---|---|
| `Show[T]` | — | `function show(x: T) -> String` |
| `Order[T]` | — | `function compare(x: T, y: T) -> Ordering` |
| `Semigroup[T]` | — | `function combine(x: T, y: T) -> T` |
| `Monoid[T]` | `Semigroup` | `function empty() -> T` |
| `Functor[F[_]]` | — | `function map[A, B, effect E](x: F[A], f: function(value: A) -> B uses E) -> F[B] uses E` |
| `Applicative[F[_]]` | `Functor` | `function pure[A](x: A) -> F[A]`<br>`function apply[A, B, effect E](fs: F[function(value: A) -> B uses E], x: F[A]) -> F[B] uses E` |
| `Monad[F[_]]` | `Applicative` | `function flatMap[A, B, effect E](x: F[A], f: function(value: A) -> F[B] uses E) -> F[B] uses E` |
| `Functor2[F[_, _]]` | — | `function map[A, B, X, effect E](x: F[A, X], f: function(value: A) -> B uses E) -> F[B, X] uses E` |
| `Applicative2[F[_, _]]` | `Functor2` | `function pure[A, X](x: A) -> F[A, X]`<br>`function apply[A, B, X, effect E](fs: F[(function(value: A) -> B uses E), X], x: F[A, X]) -> F[B, X] uses E` |
| `Monad2[F[_, _]]` | `Applicative2` | `function flatMap[A, B, X, effect E](x: F[A, X], f: function(value: A) -> F[B, X] uses E) -> F[B, X] uses E` |
| `Foldable[F[_]]` | — | `function fold[A, B, effect E](x: F[A], initial: B, f: function(acc: B, value: A) -> B uses E) -> B uses E` |
| `Traversable[F[_]]` | `Functor`, `Foldable` | `function traverse[G[_]: Applicative, A, B, effect E](x: F[A], f: function(value: A) -> G[B] uses E) -> G[F[B]] uses E` |

Because `Monoid.empty` and `Applicative.pure` mention the type class parameter only in their return type, the implementation is selected from the type expected at the call site. No equality type class is provided; equality is handled by `=` and built-in constraint `equality` ([Type system](../01-spec/01-06-type-system.md)).

[Decision] The following implementations are provided for standard library types, all written in standard library source. `Show.show` for `String` and `Character` performs character escaping by calling a private built-in function from source.

| Type class | Implementing types |
|---|---|
| `Show`, `Order` | Basic types (numeric types of each width, `Decimal`, `Character`, `String`, `Boolean`, `Unit`), `List[T]`, `Option[T]`, `Pair[A, B]`, `Triple[A, B, C]` (when element types implement the same type class) |
| `Show` | `Map[K, V]`, `Set[T]` (when key/value/element types implement `Show`), `IOError`, `NetworkError`, `Scope.ScopeError`, `Json.ParseError`, `Csv.ParseError`, `Json.Codec.ConversionError` |
| `Semigroup`, `Monoid` | `String`, `List[T]`, `Map[K, V]`, `Set[T]` |
| `Functor`, `Applicative`, `Monad`, `Foldable`, `Traversable` | `Option`, `List` |
| `Functor2`, `Applicative2`, `Monad2` | `Result` |

- `Result` implements the three binary-type-constructor classes. Because there is no partial application of types, it cannot be passed to unary `Functor`, `Applicative`, `Monad`, or `Traversable` ("Higher-kinded types (first release)" in [Type system](../01-spec/01-06-type-system.md)).
- Implementations for user types are written with `implement`; no deriving mechanism is provided.
- There are no default method implementations, nor derived functions from type classes.
- Operators and string interpolation do not use type classes: `<` cannot be used on types implementing `Order`, and values of types implementing `Show` cannot be embedded in string interpolation.

[Decision] `Result`'s `Functor2.map` delegates to `Result.map`, and `Monad2.flatMap` delegates to `Result.andThen`. `Applicative2.pure` returns `Result.Ok`. `Applicative2.apply` returns `fs`'s error if `fs` is `Error`, or `x`'s error if `fs` is `Ok` and `x` is `Error`, calling the inner function once only when both are `Ok`. Argument expressions themselves are both evaluated in source order as in ordinary calls.

The parentheses around the function-type type argument separate it from the grammar reading `uses E, X` as an effect list. The second type `X` is a type parameter on each method, and the class target is bare `Result`. When `X` of `pure` cannot be inferred, add a type annotation to the result. The same classes can also be implemented for user binary type constructors. Matching implementation types alone does not guarantee laws for arbitrary implementations.

[Provisional] Except for the failure types specified next, `Show.show` formats values as strings close to expression syntax:

- Numeric types of each width and `Decimal` match their respective `toString`; `Boolean` is `true` or `false`, and `Unit` is `()`.
- `String` and `Character` are formatted as literals (`"a\"b"`, `'x'`). Quotes and characters requiring escaping in lexical structure ([Lexical structure](../01-spec/01-01-lexical.md)) use escape sequences, and `$` in `String` is written `\$`.
- `Option` formats as `Option.Some(1)` or `Option.None`; `Pair` and `Triple` format as `Pair(1, "a")` and `Triple(1, "a", true)`.
- `List` formats as `[1, 2, 3]`, `Set` as `Set.fromList([1, 2])`, and `Map` as `Map.fromList([Pair(1, "a")])` with elements in key order.

[Decision] `Show.show` for `IOError`, `NetworkError`, `Json.ParseError`, and `Csv.ParseError` returns the string returned by each type's `message` verbatim, without adding quotes or location information. Rationale: Allows extracting a human-readable cause from failure values and displaying it through the existing type class mechanism.

Implementations for `IOError` and `NetworkError` live in `Benitoite.Trait` and call prelude `IOError.message` and `NetworkError.message`, without importing `Trait` from those two types' modules. Rationale: Avoids loading and type-checking standard type classes in programs that do not use `Trait`. The `Scope.ScopeError` implementation also lives in `Trait` and follows "Scope" in this chapter. Implementations for `Json.ParseError` and `Csv.ParseError` live in the `Json` and `Csv` modules, respectively, importing `Trait` from there. Users invoking `Trait.Show.show` by name require `import Benitoite.Trait`.

[Provisional] `Order.compare` compares in the following order:

- Values of key types compare in the same order as key order ("Map and Set (first release)" above). Because `Option` compares constructors in declaration order, `Option.Some(x)` precedes `Option.None` (`Ordering.Less`). `List`, `Pair`, and `Triple` compare lexicographically.
- `Float` and `Float32` compare in the total order extending `<` with: NaN is greater than every other value, two NaNs are `Ordering.Equal`, and `0.0` and `-0.0` are `Ordering.Equal`. This differs from `=` (NaN is not equal to itself under `=`). `List`, `Option`, etc. containing `Float` or `Float32` compare elements in this order.

[Provisional] `Semigroup.combine` and `Monoid.empty` are as follows:

| Type | `combine(x, y)` | `empty()` |
|---|---|---|
| `String` | String with `y` following `x` (`x + y`) | `""` |
| `List[T]` | `List.concatenate(xs: x, ys: y)` | `[]` |
| `Map[K, V]` | Map combining both sets of pairs; on duplicate keys, `y`'s value wins | `Map.empty()` |
| `Set[T]` | `Set.union(a: x, b: y)` | `Set.empty()` |

[Provisional] Type class methods taking type constructors for `Option` and `List` are as follows:

| Method | `Option` | `List` |
|---|---|---|
| `Functor.map(x, f)` | `Option.map(o: x, f: f)` | `List.map(xs: x, f: f)` |
| `Applicative.pure(v)` | `Option.Some(v)` | `[v]` |
| `Applicative.apply(fs, x)` | `Option.Some` of applying the function to the value if both `fs` and `x` are `Option.Some`; `Option.None` otherwise | List of applying each function in `fs` to each element in `x`, iterating functions of `fs` in order and for each function iterating elements of `x` in order |
| `Monad.flatMap(x, f)` | `Option.andThen(o: x, f: f)` | List concatenating the lists produced by applying `f` to each element, in element order |
| `Foldable.fold(x, initial, f)` | `f(acc: initial, value: v)` if `Option.Some(v)`; `initial` if `Option.None` | `List.fold(xs: x, initial: initial, f: f)` |
| `Traversable.traverse(x, f)` | `Applicative.pure(Option.None)` if `Option.None`; if `Option.Some(v)`, wraps the inner value of `f(v)` in `Option.Some` via `Functor.map` | Passes elements to `f` in order from the front and combines results in order via `Applicative.apply` |

Methods taking functions invoke the passed function in the order needed to build the values in the table; `List` methods process elements from first to last.

### Modules performing IO (first release)

Functions performing IO live in modules under `Benitoite.IO`. Each module's functions, effects, required permissions, and `IOError` handling are specified in [IO modules](03-07-io-modules.md). Functions performing network operations live in modules under `Benitoite.Network` and are specified in [Network modules](03-09-network.md).

### Internal representation of List

[Decision] `List[T]` is represented as an indexable persistent vector. Rationale: With a singly linked list, indexed access (`List.get`) and appending at the end take linear time, so when an LLM writes `List.get` inside an index loop, execution takes quadratic time—a slowdown that is not a type error and cannot be caught by static checking.

[Provisional] The persistent vector is represented as a tree with branching factor 32 (RRB-tree, relaxed radix balanced tree):

- Leaves hold up to 32 elements each, and internal nodes hold up to 32 children; tree height for `n` elements is O(log n).
- The trailing leaf is held separately from the tree so appending at the end usually copies only one leaf.
- For concatenation and splitting (`List.concatenate`, `List.take`, `List.drop`, `List.tail`), relaxed nodes whose children have non-uniform element counts are allowed, storing a cumulative element-count table per child on those nodes.
- A list header stores its length and a head offset counting hidden elements from the start of the tree-plus-tail-leaf sequence. The offset is smaller than 1024 and smaller than the tree's element count (the tail leaf's element count when there is no tree), so hidden elements lie within the tree, or within the tail leaf when there is no tree. Apart from empty and whole-list results, `List.tail` and suffix slices compute the new start position in that sequence and branch on it: a position at or past the end of the tree drops the tree and shares the tail leaf; a position within the tree and below 1024 shares the tree and the tail leaf, updating only the offset; a position within the tree and at or above 1024 copies the left boundary path to drop the hidden elements and resets the offset to 0. Concatenation of two non-empty lists drops the offsets first. Length is read from the header, and indexing and traversal read at offset-adjusted positions, so lists with the same element sequence are indistinguishable under equality, ordering, and display. Rationale: Because standard `List.map` and `List.filter` bodies traverse remaining elements via `List.head` and `List.tail`, copying a path on every `List.tail` would multiply per-element allocation severalfold. While consecutive `List.tail` calls walk a tree long enough to remain, bounding the offset by 1024 rather than by the first leaf copies the left boundary path once per 1024 calls instead of each time a first leaf is used up (every 32 calls when leaves are full), and the bound is checked against the tree's element count in the header without descending to the first leaf. A list keeps at most 1023 hidden elements, which bounds the count of hidden elements, not the bytes of the values they refer to.
- Concatenation rebalances nodes at a level only when the node count exceeds ⌈child count / 32⌉ + 2. Rationale: Bounds extra indexing search steps to at most 2 while reducing copying during concatenation. `e = 2` is an empirically chosen value for branching factor 32 from Section 2.5 of Bagwell and Rompf 2011, not a proved bound.
- Nodes and leaves are immutable after creation; updates copy only nodes along the path from the root to modified leaves, sharing all other nodes (structural sharing).
- Comparing lists with `=`, `List.contains`, and `List.sort` traverses elements without relying on language implementation recursion ([Virtual machine](../02-impl/02-08-vm.md)).

Source: Phil Bagwell, Tiark Rompf. “RRB-Trees: Efficient Immutable Vectors”. EPFL Technical Report, 2011 ([Infoscience record](https://infoscience.epfl.ch/items/c11dbc7a-2601-4228-b42b-466aa313f589), the version bearing "2012/3/11" in the page footers).

[Decision] The following list invariants are verified by the corresponding methods:

| Invariant | Verification method |
|---|---|
| Each node's element-count table matches the sum of its children's element counts; the sum of tree and tail-leaf element counts equals length plus head offset | Verified with `debug_assert!` in the implementation in debug builds only; updated together whenever tree representation details change |
| Head offset is smaller than 1024 and than the tree's element count (the tail leaf's when there is no tree) | Checked in all builds when the root, the tail leaf, and the offset are read from a header, reporting an out-of-range offset as an internal error; also checked with `debug_assert!` when a header is built in debug builds |
| No function mutates nodes or leaves of an argument list | Verified in compiler tests by checking that argument list element sequences remain unchanged before and after calling functions |
| Tree height stays O(log n) in element count | Observed as indexed-operation time on large lists in measurements in [Performance](../07-quality/07-02-performance.md) |

[Decision] Compiler tests for lists apply randomly chosen operation sequences in the same order to both `List` and a simple model (Rust's `Vec`), verifying that element sequences and lengths match ([Compiler testing strategy](../07-quality/07-03-compiler-testing.md)). Because tests run in debug builds, the first invariant is also checked on every operation.

### Composing Property candidates

[Decision] Explicitly imported `Test.Property` exposes ordinary `data` type `ShrinkStep[T]` and pure `mapSteps` and `appendSteps`. Continuations of `Done`, `Yield`, and `Skip` are held as zero-argument functions and are not called until the user advances. `mapSteps` can change the candidate type, and `appendSteps` returns a step invoking the right side after the left finishes; neither requires `equality` on the type. `refineShrinker`, which builds a shrinker for a refined type, is also an ordinary function filtering base-type candidates with a function such as `Refinement.check` and turning failing candidates into `Skip`. No standard-only VM values or effects are added, passing ordinary function, type, and effect checking. Candidate order, comparison steps, `Shrinker`, and `check` budgets are specified in "Property-based testing" in [User program testing](../06-tooling/06-04-test-runner.md#property-based-testing).

### Writing standard library source

[Decision] `Failure.fromResult` is defined as an ordinary `match` and `Failure.toResult` as an ordinary `handle` in `Failure.bnt`. Only `Fail` and `raise` declarations come from standard-only tables; types of `fromResult`/`toResult` and the `NoFail` condition come from ordinary standard library source signatures.

[Decision] Standard library source is written as modules using the same syntax as user modules. The source of module `Benitoite.X.Y` is placed at `X/Y.bnt` under the standard library root bundled in the language implementation. Loading and name resolution are specified in [Name resolution and module loading](../02-impl/02-04-resolver.md).

- Functions, types, type classes, and effects visible to users carry `public`. Helper functions omit `public` and are used only inside that module.
- Built-in functions are declared as bodyless function declarations with attribute `@builtin("name")`, where the name is the key in the language implementation's built-in function table and the type is given by the declaration signature. `@builtin` can be written only in standard library source. Bodyless function declarations can be written only with `@builtin` or `@external` ([External functions](03-10-external-functions.md)).
- The ordering-operator type-set constraint is written as built-in constraint `ordered` ([Type system](../01-spec/01-06-type-system.md)).
- Built-in types (`Integer`, `List`, `Map`, etc.), the operationless effect `State`, and the grouped effect `IO.All` have no declarations in source and are supplied by language implementation tables.
- Functions of other modules are imported and used just as in user modules.
- List traversals are written tail-recursively, building result lists by appending to the end with `List.append`. Public functions declaring a result-length refinement (`List.map`, `List.filter`) compute the input length once and pass it to a private helper function. The helper function takes the length, an index bounded by that length, and the accumulator list as parameters, reads elements with the private built-in function `getFront`, and writes the relationship between accumulator length and index as a refinement on the accumulator parameter. Other functions (`List.fold`, etc.) carry an index as an accumulator parameter.
- Standard library source bodies generate and decide refinement obligations like user module bodies ("Constraint solving" in [Type checker](../02-impl/02-05-typechecker.md#constraint-solving)), so a precise result type of a standard function is proved from its body. A standard body whose obligation is not accepted is an internal error of the language implementation; the language implementation's tests check every standard library body and require no diagnostics.

```text
/// Returns a list with f applied to each element of the list.
public function map[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E) -> refinement(r: List[U]) where List.length(r) = List.length(xs) uses E
  return mapFrom(xs: xs, f: f, n: length(xs: xs), i: 0, acc: [])
end function

function mapFrom[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E, n: refinement(k: Integer) where k = List.length(xs), i: refinement(k: Integer) where k <= n, acc: refinement(a: List[U]) where List.length(a) = i) -> refinement(r: List[U]) where List.length(r) = List.length(xs) uses E
  return if i < n then
    bind x <- getFront(xs: xs, index: i)
    bind y <- f(x)
    mapFrom(xs: xs, f: f, n: n, i: i + 1, acc: append(xs: acc, x: y))
  else
    acc
  end if
end function

/// Returns the element at index i, or Option.None if out of bounds.
@builtin("List.get")
public function get[T](xs: List[T], i: Integer) -> Option[T]

@builtin("List.sort")
public function sort[T: ordered](xs: List[T]) -> List[T]
```

The example above is an excerpt of the `List` module source (`List.bnt`); functions in the same module are called unqualified.

This example illustrates the style. The helper function reads each element with the private built-in function `getFront`, which descends the tree independently for each index like `List.get` (O(log n)), and adds it with `List.append` (O(log n)). Counting one callback call as 1, the example is therefore O(n log n). The actual definitions of standard library source functions are given by the source bundled with the language implementation.


### Declaration inventory for external derivation

[Decision] The development example `derive_inventory --root <dir> --config <path>` uses "Declaration-only collection" in [Pipeline](../02-impl/02-01-pipeline.md#declaration-only-collection) and writes version 5 JSON to standard output; it is not added as a public `benitoite` CLI subcommand. It rejects unknown and duplicate configuration keys and emits each target record's resolved name, span, visibility, fields in declaration order with type trees, dependent types, custom-function signatures, and SHA-256 hashes of all inputs. Type trees distinguish `application`, `parameter`, and `function`, heads `named` and `parameter`, and kinds `value` and `constructor`. Type aliases are expanded, and built-in types are normalized to canonical fully qualified names from the table. The type list records kinds and arities; the class list records parameter kinds, superclasses, and method signatures; and the implementation list records resolved class, target, constraints, methods, spans, and managed regions in declaration order, without omitting anonymous implementations. Internal `Debug` output is never used in public contracts, and both writer and reader verify type-parameter indices, kinds, arities, and uniqueness of contract names. Original annotations and display strings are separated into `metadata`. Type parameters on target records are not uniformly rejected; support for recursion and type arguments is judged per feature by generator tools.

[Decision] Type trees represent refinement types with `{tag: "refined", base, binder, predicate}` entries, retaining the entire predicate and terms. Field refinements on declared records, whole-record predicates lifted from field refinements (`recordPredicate`), and refined record-alias targets (`kind: "alias"` with base record `baseRecord`, expanded refined type `aliasType`, and optional `aliasConstraints`) are emitted without loss. Private standard functions with refined signatures are also kept in the listing. Unknown predicate/term tags, missing or extra keys, invalid constants, out-of-range parameter or earlier-field indices, and aliases with mismatched bases are declaration-inventory errors. `PathBases` appearing in field types—including inside containers or aliases—is rejected before generation. Version 1–4 declaration inventories are regenerated. Rationale: Passes every refinement retained by type checking without loss to refined-field generation and semantic hashing.

[Decision] Type applications and named effect atoms carry indices in the required `ix` field: `Top` is `{"fixed":"top"}`, closed ranges are `{"fixed":range}`, and range variables are `{"rvar":index}`. Closed-range structure and full-width IP integers use the same representation as "Exchange format versions" in [Formal semantics and verification](../07-quality/07-04-formal-semantics.md#exchange-format-versions). `rangeKind` in the type list is the index kind or `null`, and `rkinds`, `admission`, and `shape` on signatures preserve variable kinds, covering conditions, and IO target shapes. Ordinary functions are not omitted, nor are range variables replaced with `Top`. Both writer and reader check variable indices and kinds, closed-range structure, and references to covering and target positions. Rationale: Preserves type and effect range relationships during derivation and signature verification from declaration inventories.

[Decision] Visibility is normalized to `private`, `package`, and `public`, rejecting mismatches against compatibility `public`/`package` fields. `opaque` and generation-site `canConstruct`/`canInspect` are stated explicitly. The generation destination is the type's declaring module; even though the declaration inventory retains representations, automatic generation of JSON decoders, `Property` generators, and shrinkers for opaque types themselves is disallowed. Opaque-type fields of ordinary records require handwritten custom functions handling the whole field. Rationale: Constructibility in the declaring module alone cannot preserve invariants of checked construction paths.

Targets requesting JSON conversion add `Json.Codec` and targets requesting `Property` add `Test.Property` as virtual entry points, including all required post-generation standard library source and its dependencies in full inputs. The JSON also includes module docs, the end byte offset of header declarations, existing `import` aliases and targets, and a declaration list for checking generated-name collisions. File-level declaration source text and span are required as `fileUses`, and its start byte offset as `importInsertLimit`, setting both to `null` when absent; `preambleEnd` retains its meaning as the end of docs and metadata. Function signatures use outermost effect rows already merged during declaration collection, without adding them to implementation methods or nested function types. Detailed fields and configuration are specified in [Declaration inventory, version 5](../../../crates/benitoite-cli/examples/derive_inventory/README.md). Exit status is 0 on success, 1 on declaration/input/target errors, and 2 on argument/configuration format errors; on failure no JSON is emitted and an explanation is written to standard error. This entry point only reads declaration information and neither generates nor edits source.

[Decision] `show` and `order` on targets are independent booleans, adding `Trait` as a virtual entry point only when `true`. Omission and `false` do not request generation. Users may request only `Show` and `Order` without specifying JSON or `Property`. Unknown/duplicate keys and non-boolean values are configuration errors exiting with status 2.

### Management and verification of external derivation

[Decision] Development tool `tools/derive/derive.py` receives generated bodies from generator functions using the declaration inventory and manages them via `preview`, `apply` with a verified manifest, and regeneration `check`. CLI arguments, configuration, and record formats are specified in [Generated-region management](../../../tools/derive/README.md). It provides JSON conversion generation ("Json.Codec" in [Text and data processing](03-08-text-and-data.md#jsoncodec)) and record generators/shrinkers ("Property-based testing" in [User program testing](../06-tooling/06-04-test-runner.md#property-based-testing)). JSON and `Property` can be generated individually or combined in the same region.

[Decision] For records with value type parameters and regular self-recursive or mutually recursive records within the same module, ordinary `implement` blocks are generated for explicitly requested `Show` and `Order` ("Property generators for records" in [Text and data processing](03-08-text-and-data.md#property-generators-for-records)). `Show` displays the local type name and field names in declaration order, delegating quoting and escaping of each value to the field's `Show`. `Order` compares in declaration order, returning on the first non-`Equal` without comparing later fields, and returning `Equal` if all are `Equal`. Round-trip display parsing and built-in equality or `key` consistency with `Order`'s `Equal` are not guaranteed. Empty record declarations are rejected with `E0201` per the syntax specification.

[Decision] Dictionaries required for fields are verified by traversing resolved implementation heads, type arguments, and class constraints. Dependent generation targets require explicit requests for the corresponding `Show`/`Order`; planned signatures are registered first to solve constraints, and dependencies are generated first. `data` fields and fields containing type parameters can also be used if handwritten dictionaries exist. Missing dictionaries are rejected with `derive.missing_implementation`, and collisions with existing implementations for the same class and type head are rejected with `derive.overlapping_implementation` citing the span; inputs with pre-existing duplicate declarations preserve ordinary `E0702`. Bodies and built-in constraints are verified by ordinary `check`/`test` after applying.

[Decision] The generation destination is the type's declaring module, using the same `implement` for `private`, `package`, and `public` types. Explicit requests for `Show`/`Order` on opaque records in that module are also accepted, recording `opaque` and selected classes in `traitTarget` of the generation record. If JSON or `Property` is also requested, unchecked construction is not silently excluded and the entire request is rejected. Only implementations inside a managed region for the same target and class, authenticated by the prior record and body hash, can be replaced; implementations outside the region, in other regions, or handwritten are protected.

[Decision] Managed regions in the `.bnt` file declaring a type are enclosed by whole lines `// benitoite-derive:begin <region>` and `// benitoite-derive:end <region>`. First-time generation without markers proposes appending to the end by default, while existing regions edit only inside the markers. Duplicate, nested, or unpaired markers, unrecorded existing regions, and bodies differing from the recorded output hash are rejected. Bytes outside the region are preserved, and required `import`s are also placed inside the region. Existing `import`s are reused by resolved module identity, and function-name or alias collisions are reported before writing.

[Decision] A first-time region needing new `import`s is placed after module docs, header declarations, and existing `import`s and before the first ordinary declaration; new `import`s in the same source are gathered in this region. If all existing regions lie after declarations and no new region is created, adding `import`s is rejected so the user writes the `import` before declarations and re-runs `preview`. Rationale: The production parser rejects `import` after declarations, so generating only at the end would fail ordinary checking.

[Decision] When a file-level effect declaration exists, new `import`s are permitted only after existing `import`s and before that declaration. Because a region holds both `import`s and ordinary declarations, if a new region containing required `import`s cannot be placed before the file declaration, `preview` rejects while showing the required `import`s; the user writes them before the file declaration and re-runs `preview`. Adding `import`s to an existing region after the file declaration and generating ordinary declarations into an existing region before it are also rejected. Rationale: Placing `import` after a file declaration or ordinary declarations before it violates declaration-ordering rules.

[Decision] When a target module has a file-level effect declaration and requests JSON or `Property`, `preview`, initial `apply`, and `check` reject with `derive.file_effects` at the shared entry point before building a generation plan. If any of multiple targets triggers this, the whole request is rejected without writing source, records, or review artifacts. The diagnostic states the target type, selected feature, original declaration text and UTF-8 byte offset, and why purity is required. Requests for `Show` and `Order` alone are not rejected by this check. Rationale: Top-level ordinary functions generated by JSON and `Property` inherit file-level effects, violating the contract to generate pure functions, whereas implementation methods generated by `Show` and `Order` do not inherit file-level effects.

The workaround is either removing the file-level declaration and writing individual `uses` on functions that need them, or moving the type definition and derivation targets to a model module without a file-level declaration and importing it from the effectful module. Configuration `source` needs to match the type's declaring module and cannot be separated solely by specifying a generation destination. When moving a type with an existing managed region, clean up the old target following "Verification and recovery" in [Generated-region management](../../../tools/derive/README.md#verification-and-recovery) and review the new `preview` and record. After applying, run ordinary `check`/`test` and `derive check` from the harness and review the reports.

Generated bodies, semantic hashes, and generation records of accepted inputs are preserved, and no `E0908` entry is added for this pre-rejection.

[Decision] Purity and monomorphism of custom JSON conversion and `Property` functions are verified against effective merged signatures including range variables. Functions carrying range variables are rejected with a reason. Generated annotations containing types with non-`Top` indices are explicitly rejected as unsupported rather than emitting range-omitted annotations. Independently of `derive`'s `check`, generated bodies are also checked by ordinary `check`/`test` from the harness.

[Decision] Configuration version stays 1, and `<config-stem>.generated.json` in the configuration's directory stores record version 3, `inventoryVersion` 5, `hashVersion` 5, tool version `3.3.0-refinement` (`Property` template version 4), target ID, declaration-ordered field structure, transitive dependent records, custom-function signatures, normalized configuration, and the SHA-256 of the region body after the production formatter. Type and effect indices, signature range-variable kinds, covering conditions, target shapes, refinement base types and entire predicate trees (excluding display binder names), whole-record predicates, and alias bases and expanded types are also included in the semantic hash. Because no refinement fields are added to the semantic structure of records without refinements, their generated bodies and generation records remain semantically unchanged. `Show`/`Order` generation rejects targets with refined rows. Canonical JSON with explicit semantic keys is built, excluding spans, original type spellings, display strings, comments, whitespace, and package display names from the structural hash. Declaration-name-ordered graphs, type-argument edges, strongly connected components, finite-base minima, budget rules, generated signatures and constraints, dependency configuration and specified functions, chosen template versions, field order, dependent implementation identities, and `Property.libraryVersion` (`2.0.0`) are also recorded, without invalidating on unrelated function additions. `check` regenerates from current inputs and compares both record and body; stale outputs that still pass ordinary type checking are also caught by this comparison.

[Decision] Edit spans, raw-byte hashes of all inputs, diffs, and re-apply receipts reuse `tools/source-migrate/`. `preview` does not modify persistent records and includes before/after bodies and the new record in the manifest. `apply` verifies the confirmed manifest hash, all inputs, and existing records and regions before writing. Atomic multi-file writes and exclusion of external updates after verification are not guaranteed. After applying source edits, version 3, generation-rule version, and the new record's SHA-256 are saved to the receipt before writing the generation record; if only the final record write fails, it can be completed after verifying the same manifest and receipt.

[Decision] Old inventories are rejected. `check` on old records including generator version `3.0.0-syntax-batch4` returns `derive.migration_required` without modifying them, and `apply` of old manifests with the new version rejects with `derive.incompatible_manifest`. Incomplete old applies are recovered with the old tool first, after which a new `preview` verifies the old record's output hash against the current body, rejecting mismatches with `derive.modified_region`, proposing a new record and diff from matching bodies, and applying the confirmed new manifest. Old semantic hashes are never reinterpreted as approval for the new version. Rationale: Preserves alignment between handwritten diffs and verified generation rules.

Even when generator versions match, an old manifest can be rejected by input-hash verification of tool sources or executables. Do not reuse manifests unconditionally; review a new `preview` after updates and `apply` with that manifest's verified hash. Keep the old tool before updating if needed for in-flight apply or recovery. Migrating records from past versions follows "Markers, records, and review artifacts" in [Generated-region management](../../../tools/derive/README.md#markers-records-and-review-artifacts).

To remove a target from management, keep the body and manually remove the markers, the target from configuration, and the target from the record, then run `check` on remaining targets and ordinary `check`/`test`. Neither a force-overwrite entry point nor a dedicated unmanage command is provided.

### StringBuilder

[Decision] `Benitoite.StringBuilder`, `Benitoite.ListBuilder`, and `Benitoite.BytesBuilder` are standard modules excluded from the prelude and explicitly imported. Their sources carry only module docs without forging ordinary type or function declarations. Classification names and contracts of the five dedicated operations are resolved by name resolution from a private registry matched against loaded standard `ModuleId`s, and Skill references, indices, and bundles are generated from the same registry and docs. Public operations are specified in "Function-local builders" in [Type system](../01-spec/01-06-type-system.md#function-local-builders).
