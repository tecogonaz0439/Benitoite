# Language surveys

## Purpose and scope

This chapter records the results of surveys of other languages conducted to decide syntax and semantics. It records facts only. The beginning of each section lists the Benitoite decisions made using that survey; the decisions themselves are written in the language specification and language implementation chapters.

Except where a section notes another date, the facts in each section were verified on 2026-09-28 from primary sources such as language specifications, official documentation, and official source code. Table cells marked "Not verified" indicate items that could not be verified from primary sources. Verification of unverified items is tracked in TODO-011 in docs/todo.

## Background

The surveys cover only languages considered relevant at the time of each decision. Versions follow the latest documentation on the date surveyed. Because language specifications and documentation are revised over time, descriptions in this chapter reflect the state as of the survey date.

## Specification

### Pipes, dot notation, and operators in Pascal-family languages

Used when deciding `<>` for inequality, `and`, `or`, `not` for logical operators, `div` and `mod` for integer division and remainder, and not using `/` for `Integer` (limiting `/` to `Float` and `Decimal`).

| Language | Operator corresponding to `\|>` | User-defined new operator symbols | Postfix calls |
|---|---|---|---|
| Ada 2022 | None | Cannot be defined (RM 6.1 10/5: operator symbols are limited to those corresponding to operators in 4.5) | Prefixed view (`X.Op(Y)`), limited to values of tagged or class-wide types (RM 4.1.3 9.2/3). GNAT has an extension widening this to non-tagged types (Curated extension, enabled with `-gnatX`) |
| Free Pascal | None | Cannot be defined (overloadable symbols are enumerated in syntax diagrams) | Can be called with dot via helpers (class helper, record helper, type helper) |
| Oberon-07 | None | Cannot be defined (operators are fixed in the grammar) | None |
| Nim | None (built-in) | Can be defined (combinations of `= + - * / < > @ $ ~ & % \| ! ? ^ . : \`) | Method call syntax (`e.m(args)` is `m(e, args)`) |

Comparison, logical, and arithmetic operators are as follows.

| Operation | ISO 7185 Pascal | Free Pascal | Ada 2022 | Oberon-07 |
|---|---|---|---|---|
| Inequality | `<>` | `<>` | `/=` | `#` |
| Logical AND, OR, NOT | `and`, `or`, `not` | `and`, `or`, `not` | `and`, `or`, `not` (`and then` and `or else` for short-circuiting) | `&`, `OR`, `~` |
| Real division | `/` | `/` (always returns a real number) | `/` | `/` |
| Integer division | `div` | `div` | `/` | `DIV` |
| Remainder | `mod` | `mod` | `rem` (same sign as dividend), `mod` (same sign as divisor) | `MOD` |

- Precedence: ISO 7185 Pascal, Free Pascal, and Oberon-07 give logical AND the same precedence as multiplication and logical OR the same precedence as addition. Ada gives logical operators the lowest precedence.
- Short-circuit evaluation: Oberon-07 defines `p & q` as "if p then q, else FALSE". Free Pascal uses short-circuit evaluation by default. Ada separates short-circuiting into `and then` and `or else`. ISO 7185 does not specify whether short-circuiting occurs.
- Integer division in Ada satisfies `(-A)/B = -(A/B) = A/(-B)` (RM 4.5.5).
- `div` and `mod` in Free Pascal accept only integer operands.

Sources

- https://www.adaic.org/resources/add_content/standards/22rm/html/RM-4-1-3.html
- https://www.adaic.org/resources/add_content/standards/22rm/html/RM-6-1.html
- https://www.adaic.org/resources/add_content/standards/22rm/html/RM-4-5.html
- https://www.adaic.org/resources/add_content/standards/22rm/html/RM-4-5-1.html
- https://www.adaic.org/resources/add_content/standards/22rm/html/RM-4-5-5.html
- https://docs.adacore.com/gnat_rm-docs/html/gnat_rm/gnat_rm/gnat_language_extensions.html
- https://www.freepascal.org/docs-html/ref/refse103.html
- https://www.freepascal.org/docs-html/ref/refch12.html
- https://www.freepascal.org/docs-html/ref/refsu44.html
- https://www.freepascal.org/docs-html/ref/refsu46.html
- https://wiki.freepascal.org/Helper_types
- https://www.standardpascal.org/iso7185.html
- https://people.inf.ethz.ch/wirth/Oberon/Oberon07.Report.pdf
- https://nim-lang.org/docs/manual.html

### Real-number types and decimal types in functional languages

Used when deciding the decimal basic type `Decimal`.

| Language | Binary floating-point | Other real-number types | Notes |
|---|---|---|---|
| OCaml | `float` (double precision, 64 bit) only | None in standard library | No `Float32` in standard library |
| Haskell 2010 | `Float` (at least single precision desirable), `Double` (covers double precision) | `Rational` (ratio of `Integer`) | Precision is determined by the language implementation |
| F# | `float` = `double` (64 bit), `float32` = `single` (32 bit) | `decimal` (at least 28 significant digits; literal `1.0m`) | Uses .NET types |
| Lean 4 | `Float` (binary64), `Float32` (binary32) | — | |
| Roc | `F64`, `F32` | `Dec` | |
| Gleam | `Float` (64 bit on both Erlang and JavaScript) | None in standard library | Division by 0 returns 0 |
| Erlang | 64 bit floating-point | — | Has no Inf or NaN; operations producing them raise `badarith` exception |

Implementations of decimal numbers are as follows.

- .NET's `Decimal` is a 128 bit value holding a 96 bit integer, sign, and decimal digit count (scaling factor, 0–28). Its value range is ±79,228,162,514,264,337,593,543,950,335. The scaling factor preserves trailing zeros, which do not affect value.
- The Rust crate `rust_decimal` (MIT License) holds a 128 bit value of the form `m / 10^e` (−2^96 < m < 2^96, 0 ≤ e ≤ 28). It provides overflow-detecting operations.

Sources

- https://ocaml.org/manual/latest/api/Stdlib.html
- https://www.haskell.org/onlinereport/haskell2010/haskellch6.html
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/basic-types
- https://lean-lang.org/doc/reference/latest/Basic-Types/Floating-Point-Numbers/
- https://www.roc-lang.org/builtins/Num
- https://gleam-stdlib.hexdocs.pm/gleam/float.html
- https://www.erlang.org/doc/system/data_types.html
- https://learn.microsoft.com/en-us/dotnet/api/system.decimal?view=net-8.0
- https://docs.rs/rust_decimal/latest/rust_decimal/

### Concurrency models

Used when deciding to provide structured IO concurrency via library APIs and `with`.

| Language | Model | Syntax or library | Structured concurrency | Child failure and cancellation | Multiple cores |
|---|---|---|---|---|---|
| Go | Goroutines and channels | Syntax (`go`, `select`, `chan`, `<-`) | None; return value of function launched with `go` is discarded | Unrecovered panic stops the entire program | Used |
| Erlang | Processes and messages | `!` and `receive … after … end` are syntax; `spawn`, `link`, `monitor` are built-in functions | None (links, monitors, OTP supervisors) | Links propagate exit signals; `receive … after` for timeouts | Used |
| Elixir | BEAM processes | `receive` is a special form; `Task.async` and `await` are functions | Partial (`Task.async` links with caller) | If either caller or task crashes, the other crashes too; default `await` timeout is 5000 ms | Used |
| Gleam | BEAM processes | Library only | None (supervisors) | `spawn` links by default | Used |
| Haskell (GHC) | Lightweight threads, `MVar`, STM | Library only (`atomically` is also a function) | Not in base; `withAsync`, `concurrently`, `race` in the `async` package | Exceptions in `forkIO` threads do not propagate to the spawner; `concurrently` cancels the other and rethrows | Used with `-threaded` and `+RTS -N` |
| OCaml 5 | `Domain`, effect handlers, Eio fibers | Handler syntax since 5.3; Eio is a library | Eio's `Switch.run` awaits fibers it owns | A failing fiber cancels the `Switch` | `Domain` maps 1-to-1 to OS threads |
| Kotlin | Coroutines | Only `suspend` is a keyword; `launch`, `async`, `coroutineScope` are library | `coroutineScope` | Child exception cancels parent and siblings; cancellation is cooperative | — |
| Swift | async/await, tasks, actors | Syntax (`async`, `await`, `async let`, `actor`); TaskGroup is library | `async let` and TaskGroup | Canceling parent cancels children | — |
| Java | Virtual threads (JEP 444, finalized in JDK 21) | API only | `StructuredTaskScope` (preview in JDK 21–27; JEP 543 proposes finalizing in JDK 28) | Failure of one interrupts the others | Used |
| Python | asyncio | Syntax (`async def`, `await`); `TaskGroup` (3.11) is library | `asyncio.TaskGroup` | First failure cancels the rest and collects into `ExceptionGroup` | Not used by asyncio |
| Trio | nursery | Python syntax and library | nursery | Child exception cancels nursery | Not used |
| Koka | Algebraic effects | Effect syntax; async is a library written with effects | — | — | — |
| F# | `async { }`, `task { }` | Computation expression syntax (`let!`, `do!`, etc.) | No scope syntax | `async` passes cancellation tokens implicitly | Used |
| Clojure | Atoms, STM, core.async | Macros (`dosync`, `go`, `alt!`, `thread`) | None | STM retries on conflict | Used |
| Rust | OS threads, async/await | Syntax (`async`, `.await`) | `std::thread::scope` (since 1.63) | If an automatically joined thread panics, `scope` panics too | Used |

- Except for Swift's `async let`, structured concurrency scopes are library functions or types in every language. Go and Erlang, which express concurrency in syntax, are unstructured.
- The term "structured concurrency" was popularized by Nathaniel J. Smith's article (2018-04-25), which cites Martin Sústrik's writings and libdill as prior work.
- Rust's `Rc` uses non-atomic reference counting and cannot be sent across threads (not `Send`). `Arc` is used to share values across threads.
- OCaml's effect handlers do not provide static effect safety. Unhandled effects become `Effect.Unhandled` at runtime.

Sources

- https://go.dev/ref/spec
- https://pkg.go.dev/runtime
- https://www.erlang.org/doc/system/ref_man_processes.html
- https://www.erlang.org/doc/apps/erts/erl_cmd.html
- https://elixir.hexdocs.pm/Task.html
- https://elixir.hexdocs.pm/Kernel.SpecialForms.html
- https://gleam-otp.hexdocs.pm/
- https://gleam-erlang.hexdocs.pm/gleam/erlang/process.html
- https://hackage.haskell.org/package/stm/docs/Control-Monad-STM.html
- https://hackage-content.haskell.org/package/async-2.2.6/docs/Control-Concurrent-Async.html
- https://hackage-content.haskell.org/package/base-4.22.0.0/docs/Control-Concurrent.html
- https://ocaml.org/manual/5.3/parallelism.html
- https://ocaml.org/api/Domain.html
- https://ocaml.org/p/eio/latest/doc/Eio/Switch/index.html
- https://ocaml.org/p/eio/latest/doc/Eio/Fiber/index.html
- https://github.com/ocaml-multicore/eio
- https://kotlinlang.org/docs/coroutines-basics.html
- https://kotlinlang.org/docs/exception-handling.html
- https://kotlinlang.org/docs/cancellation-and-timeouts.html
- https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Concurrency.md
- https://openjdk.org/jeps/444
- https://openjdk.org/jeps/505
- https://openjdk.org/jeps/543
- https://docs.python.org/3/library/asyncio-task.html
- https://peps.python.org/pep-0703/
- https://peps.python.org/pep-0779/
- https://trio.readthedocs.io/en/stable/reference-core.html
- https://vorpus.org/blog/notes-on-structured-concurrency-or-go-statement-considered-harmful/
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/task-expressions
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/async-expressions
- https://clojure.org/reference/refs
- https://clojure.github.io/core.async/clojure.core.async.html
- https://doc.rust-lang.org/reference/expressions/await-expr.html
- https://doc.rust-lang.org/std/thread/fn.scope.html
- https://doc.rust-lang.org/std/rc/index.html
- https://ocaml.org/manual/5.3/effects.html

### Effect handlers, effect granularity, and permission mechanisms

Used when deciding to split IO into fine-grained built-in effects, not to introduce capability values and instead restrict high-impact operations through effects, and to provide user-defined effects with handlers resuming continuations at most once.

| Language | Effect declaration | Handler | Effects in types | IO granularity | Resuming continuation |
|---|---|---|---|---|---|
| Koka | `effect fun emit(msg : string) : ()`, etc.; operations are `fun`, `ctl`, `val` | `with handler { … }`; `resume` inside `ctl` | Inferred; rows (`<console,exn> int`) | Split into `console`, `fsys`, `net`, `ndet`, etc., with `io` as an alias grouping them | Multiple times for `ctl`; exactly once for `fun` |
| Effekt | `interface Exc { def throw(msg: String): Nothing }`, `effect tell(): Int` | `try { … } with Eff { … resume(v) }` | Sets (`Double / { exc }`) | Built-in IO is tracked by capture sets rather than effects | 0, 1, or multiple times |
| OCaml 5 | `type _ Effect.t += …`, `perform` | `match … with effect E, k -> continue k v` (since 5.3) | None (unhandled raises `Effect.Unhandled` at runtime) | — | Once only (second time raises `Continuation_already_resumed`) |
| Unison | `ability KVStore a b where …` | `handle e with h` (`resume` is a conventional name) | `{IO, Exception}` | Coarse `IO` plus library abilities | — |
| Eff | `effect Select : bool`, `perform` | `with h handle e` (continuation named e.g. `k`) | — | — | Multiple times |
| Flix | `eff Ask { def ask(): String }` | `run { … } with handler Ask { … }` (`resume` is a parameter name) | Sets (`\ {FsRead, FsWrite, IO}`) | Split into `FileRead`, `FileWrite`, `Http`, `Console`, `Env`, `Exit`, `Process`, `Clock`, `Random`, etc., each with a default handler; `IO` and `NonDet` cannot be handled | Multiple times |
| Ante | `effect Database with query : …`, `can Database` | `handle f () \| query _msg -> resume …`, `expr with h` | `can E` | — | — |
| Roc | No user handlers; effects are supplied by the platform | — | `=>` in function types (functions with effects) | Decided by the platform | — |

Handler syntax keywords are as follows.

| Language | `with` | `handle` | `resume` |
|---|---|---|---|
| Koka | Used | Not in current documentation | Used (function inside `ctl`) |
| Effekt | Used | Not used | Used |
| OCaml 5 | Used | Not used | Not used (`continue`, `discontinue`) |
| Unison | Used | Used | Conventional name only |
| Eff | Used | Used | Not used |
| Flix | Used | Not used | Parameter name only |
| Ante | Used | Used | Used |

- The Flix documentation notes the difficulty of testing code where everything is `IO`. `@Test` functions can use effects that have default handlers. There is an in-memory filesystem handler.
- Haskell's `effectful` allows interpreting the same effect in different ways at runtime via handlers. `polysemy` shows an example interpreting `Teletype` both as actual IO and as a pure sequence of IO.
- Scala 3's capture checking is an experimental feature that writes captured capabilities in types in the form `T^{fs}`.
- Brachthäuser, Schuster, and Ostermann's "Effects as Capabilities" (OOPSLA 2020) reads effect types as capabilities required by a computation, with handlers supplying those capabilities.
- Ante's documentation shows a database-substitution handler as an example of using effects for dependency injection.

Permission mechanisms are as follows.

| Mechanism | Form | Specifying targets | Time of check |
|---|---|---|---|
| Deno | `--allow-read`, `--allow-write`, `--allow-net`, `--allow-env`, `--allow-run`, `--allow-ffi`, `--allow-import`; `--deny-*` takes precedence over `--allow-*` | `--allow-net=example.com`, `--allow-read=./data`, etc. | Runtime; prompts at runtime in a terminal; denial is `Deno.errors.NotCapable` |
| Node.js | `--permission` with `--allow-fs-read`, `--allow-fs-write`, `--allow-net`, `--allow-child-process`, etc. (stable in v23.5.0 / v22.13.0) | Paths | Runtime; denial is `ERR_ACCESS_DENIED`; documentation explicitly states it does not protect against malicious code |
| WASI | Capabilities such as unforgeable handles | Handles | No ambient authority |
| Roc platforms | The platform owns all primitive IO operations | Decided by the platform | Decided by the platform |

- The Deno documentation says that `--allow-run` and `--allow-ffi` can escape the sandbox, and that the combination of `--allow-write` and `--allow-run` ought to be treated as equivalent to `--allow-all`.

Sources

- https://koka-lang.github.io/koka/doc/book.html
- https://github.com/koka-lang/koka/blob/master/lib/std/core.kk
- https://effekt-lang.org/tour/effects
- https://effekt-lang.org/tour/captures
- https://effekt-lang.org/docs/concepts/effect-safety
- https://effekt-lang.org/docs/concepts/effect-handlers
- https://ocaml.org/manual/5.3/effects.html
- https://www.unison-lang.org/docs/fundamentals/abilities/writing-abilities/
- https://www.unison-lang.org/docs/fundamentals/abilities/faqs/
- https://www.unison-lang.org/docs/language-reference/abilities-and-ability-handlers/
- https://github.com/matijapretnar/eff/blob/master/examples/amb.eff
- https://doc.flix.dev/print.html
- https://antelang.org/blog/why_effects/
- https://github.com/roc-lang/roc/blob/main/docs/mini-tutorial-new-compiler.md
- https://hackage.haskell.org/package/effectful-core/docs/Effectful-Dispatch-Dynamic.html
- https://hackage.haskell.org/package/polysemy
- https://docs.scala-lang.org/scala3/reference/experimental/cc.html
- https://doi.org/10.1145/3428194
- https://docs.deno.com/runtime/fundamentals/security/
- https://nodejs.org/api/permissions.html
- https://github.com/WebAssembly/WASI/blob/main/docs/DesignPrinciples.md
- https://www.roc-lang.org/platforms

### Writing tests

Used when deciding to make tests functions annotated with `@test` and to check expectations via operations of the built-in effect `Assert`.

| Language / tool | Declaration | Same file | Checking expectations | Aborts test on failure? | Failure output | Name |
|---|---|---|---|---|---|---|
| Zig | Keyword block `test "name" { }` | Allowed (included only under `zig test`) | `try std.testing.expect(b)`, `expectEqual`, etc. | Aborts; runner continues other tests | `expectEqual` shows expected and actual values | String or identifier |
| Rust | Attribute `#[test]` | Allowed (can reach private items via `use super::*`) | Macros `assert!`, `assert_eq!` | Aborts (panic) | `assert_eq!` shows both sides | Function name |
| Go | Naming convention `func TestXxx(t *testing.T)` (`*_test.go`) | Separate file | Compare manually and call `t.Error` / `t.Fatal` | `Error` continues; `Fatal` aborts | Written message | Function name (subtests use strings) |
| D | Keyword block `unittest { }` | Allowed | `assert` expression | Determined by language implementation | — | Unnamed |
| Roc | Keyword `expect` (top level) | Allowed | Same `expect` | That test fails | — | None |
| Flix | Annotation `@Test` | — | Functions with `Assert` effect (`assertEq`, etc.) | — | Pass/fail and duration | Function name |
| Elixir ExUnit | Macro `test "name" do … end` | Separate file (`test/`) | Macro `assert` | Aborts | Operator, code, both sides | String |
| Gleam (gleeunit) | Naming convention (public functions ending in `_test` under `test/`) | Separate directory | Keyword `assert` (since v1.11) | Aborts | Assertion code, both sides of `==`, call argument values | Function name |
| pytest | Naming convention (functions starting with `test_`, etc.) | Both layouts are documented | `assert` statement (rewritten by pytest) | Aborts only that test | Subexpression values, per-type diffs | Function name |
| Deno | Library call `Deno.test("name", fn)` | Collected by filename convention | Functions from `@std/assert` | Aborts | — | String |
| Nim | Template `test "name":` | Allowed | `check`, `require` | `check` continues | — | String |
| OCaml (ppx_inline_test) | Syntax extension `let%test "name" = …` | Allowed (excluded from normal builds) | Boolean or exception | Fails on false or exception | — | String (optional) |
| OCaml (Alcotest) | Library `test_case` | Separate executable | `Alcotest.(check int) "msg" expected actual` | Aborts | Expected and actual values | String |
| Haskell (Hspec) | Library DSL (`describe`, `it`) | Separate file | `shouldBe`, etc. | Aborts | Expected and actual values | String |
| Free Pascal (FPCUnit) | Published procedures on `TTestCase` | Separate file | `AssertEquals`, `CheckEquals` | Aborts (exception) | `Check*` shows expected and actual values | Procedure name |

- Table-driven tests: Go uses `t.Run` subtests. Zig, Rust, Roc, and D write loops inside tests.
- Property-based tests: Go has built-in fuzzing (`FuzzXxx`). Hspec integrates with QuickCheck.
- Test isolation: Rust runs each test in its own thread and ExUnit in its own process, so one panic does not stop the whole suite. Zig's default runner continues after a failed test. In Go, a panic in one test stops the entire test program (golang/go#47525).
- Top-level `expect` in Roc runs under `roc test`. `expect` inside blocks is removed in `--opt=speed` builds.
- Flix makes expectation checking an effect and makes the test runner its handler.

Sources

- https://ziglang.org/documentation/master/
- https://codeberg.org/ziglang/zig/raw/branch/master/lib/std/testing.zig
- https://doc.rust-lang.org/book/ch11-01-writing-tests.html
- https://doc.rust-lang.org/book/ch11-03-test-organization.html
- https://pkg.go.dev/testing
- https://pkg.go.dev/cmd/go#hdr-Test_packages
- https://github.com/golang/go/issues/47525
- https://dlang.org/spec/unittest.html
- https://github.com/roc-lang/roc/blob/main/docs/mini-tutorial-new-compiler.md
- https://doc.flix.dev/test-framework.html
- https://api.flix.dev/Assert.html
- https://ex-unit.hexdocs.pm/ExUnit.html
- https://ex-unit.hexdocs.pm/ExUnit.Case.html
- https://ex-unit.hexdocs.pm/ExUnit.Assertions.html
- https://gleeunit.hexdocs.pm/
- https://gleam.run/news/gleam-javascript-gets-30-percent-faster/
- https://docs.pytest.org/en/stable/how-to/assert.html
- https://docs.pytest.org/en/stable/explanation/goodpractices.html
- https://docs.deno.com/runtime/fundamentals/testing/
- https://jsr.io/@std/assert/doc/~/assertEquals
- https://nim-lang.org/docs/unittest.html
- https://ocaml.org/p/ppx_inline_test/latest
- https://github.com/mirage/alcotest
- https://hspec.github.io/
- https://wiki.freepascal.org/fpcunit

### Attribute syntax in functional languages

Used when deciding the syntax for attributes on declarations and the attributes `@test` and `@deprecated`.

| Language | Attribute syntax | Form | Main uses | Expressed via keywords |
|---|---|---|---|---|
| Haskell (GHC) | Yes (pragmas) | `{-# INLINE f #-}`, `{-# DEPRECATED f "…" #-}` | Inlining, deprecation, language extensions, etc. | Derivation uses `deriving` clauses; Haskell 2010 says a language implementation may ignore unknown pragmas |
| OCaml | Yes | `[@attr]`, `[@@attr]`, `[@@@attr]`, extension nodes `[%ext]` | Warnings, deprecation, inlining, tail calls, C interop | `[@@deriving]` is implemented by ppx rather than built into the language implementation |
| F# | Yes (.NET attributes) | `[<Name(args)>]` | Deprecation (`Obsolete`), external functions (`DllImport`), etc. | Test markers are library attributes |
| Scala | Yes | `@name(args)` | `@deprecated`, `@tailrec`, `@inline`, `@main` | Derivation in Scala 3 uses `derives` |
| Elixir | Yes (module attributes) | `@name value` | `@moduledoc`, `@doc`, `@spec`, `@behaviour`, constants | — |
| Erlang | Yes (module attributes) | `-Tag(Value).` | `-module`, `-export`, `-spec`, etc.; arbitrary names can be written and remain in compiled output | — |
| Gleam | Yes | `@name(args)` | `@external`, `@deprecated("…")`, `@internal` (v1.1), `@target` (deprecated) | Neither derivation nor test attributes |
| Elm | No | — | — | External interop uses `port` |
| Roc | None found | — | — | Tests use `expect`, `dbg` |
| PureScript | Not in documentation | — | — | `derive instance` |
| Lean 4 | Yes | `@[attr]`, `attribute [simp] foo` | `simp`, `instance`, `ext`, etc.; extensible | `deriving` |
| Clojure | Yes (metadata) | `^{:k v}`, `^:kw` | `:private`, `:doc`, `:test`, `:tag`, `:dynamic` | — |
| Flix | Yes | `@Name` | `@Test`, `@Parallel`, `@Lazy`, etc. | `flix test` collects `@Test` functions |
| Koka | No | — | — | Keywords such as `inline`, `noinline`, `fip`, `extern` |
| Unison | No | — | — | Tests use `test>` expressions |
| Idris 2 | Yes (pragmas) | `%name …` | `%inline`, `%deprecate`, `%foreign`, etc. | — |
| Racket | No | — | — | Tests use `(module+ test …)` |

- The main uses of attributes are deprecation, inlining, and calling external functions.
- Derivation is expressed with keywords in Haskell, PureScript, Lean, and Scala 3. Only OCaml expresses it via attributes handled by a preprocessor.

Sources

- https://downloads.haskell.org/ghc/latest/docs/users_guide/exts/pragmas.html
- https://www.haskell.org/onlinereport/haskell2010/haskellch12.html
- https://www.haskell.org/onlinereport/haskell2010/haskellch4.html
- https://ocaml.org/manual/5.3/attributes.html
- https://ocaml.org/docs/metaprogramming
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/attributes
- https://docs.scala-lang.org/tour/annotations.html
- https://docs.scala-lang.org/scala3/reference/contextual/derivation.html
- https://elixir.hexdocs.pm/module-attributes.html
- https://www.erlang.org/doc/system/modules.html
- https://tour.gleam.run/everything/
- https://github.com/gleam-lang/gleam/blob/main/changelog/v1.1.md
- https://github.com/gleam-lang/gleam/discussions/5192
- https://guide.elm-lang.org/interop/ports.html
- https://github.com/purescript/documentation/blob/master/language/Type-Classes.md
- https://lean-lang.org/doc/reference/latest/Attributes/
- https://lean-lang.org/doc/reference/latest/Type-Classes/Deriving-Instances/
- https://clojure.org/reference/reader
- https://doc.flix.dev/test-framework.html
- https://github.com/flix/flix/blob/master/main/src/ca/uwaterloo/flix/language/ast/shared/Annotation.scala
- https://koka-lang.github.io/koka/doc/book.html
- https://www.unison-lang.org/docs/usage-topics/testing/
- https://idris2.readthedocs.io/en/latest/reference/pragmas.html
- https://docs.racket-lang.org/guide/Module_Syntax.html

### Pattern extensions

Used when deciding pattern guards, comma-separated alternatives, range patterns, and list patterns.

| Language | Guard | Or-patterns and bindings in alternatives | List patterns | Range patterns |
|---|---|---|---|---|
| Haskell 2010 / GHC | `n \| n > 0 -> …` | Not in Haskell 2010; GHC 9.12.1 `OrPatterns` extension is `(p1; p2)`, where alternatives cannot bind variables | `[]`, `[a, b]`, `(x:xs)` | None |
| OCaml | `when` | `p1 \| p2`; all alternatives bind variables of the same name and type | `[]`, `[a; b]`, `h :: t` | Characters only (`'a'..'z'`) |
| F# | `when` | `p1 \| p2` | `[a; b]`, `h :: t`, arrays `[\| a; b \|]` | None |
| Rust | `if` | `A(a) \| B(a)`; all alternatives have the same name, type, and binding mode; guards can be evaluated per alternative | `[]`, `[a, b]`, `[head, tail @ ..]`, `[first, .., last]` (at most one `..`, anywhere) | `1..=5`, `'a'..='z'`, `5..`, `..=5`; half-open `a..b` stabilized in 1.80 |
| Scala 3 | `if` | `p1 \| p2`; cannot bind variables other than wildcards | `List(a, b)`, `a :: rest`, `List(a, rest*)` (rest only at end) | None |
| Elixir | `when` (multiple `when` clauses act as `or`) | — | `[a, b]`, `[h \| t]`, string prefix `"a" <> rest` | — |
| Gleam | `if` (cannot call functions in guards) | `2 \| 4 \| 6`; if binding, all alternatives bind the same names and types | `[]`, `[_, _]`, `[x, ..rest]` (rest only at end), string prefix `"Hello, " <> name` | None |
| Swift | `where` | Commas (`case 1, 2, 3:`); if binding, all alternatives bind the same names and types | None | `1..<18`, `18...65` |
| Kotlin `when` | Guards on `when` with subject (stable in 2.2.0) | Commas (sequence of conditions, no binding) | None | `in 1..10`, `!in 10..20` |
| Python 3.10+ | `if` | `p1 \| p2`; all alternatives bind the same set of names | `[x, *rest]`, `[first, *mid, last]` (at most one `*`) | None |
| Free Pascal | None | Commas (`'a','e','i':`) | — | `1..5:`, `else` / `otherwise`; duplicates and overlaps are errors |
| Ada | None | `when 0 \| 360 =>` | — | `when 1 .. 89 =>`, `when others =>`; exhaustiveness checked at compile time |

- Bindings in or-patterns: OCaml, Rust, Python, Gleam, and Swift require all alternatives to bind the same names. Haskell (GHC 9.12) and Scala prohibit binding.
- When guards and or-patterns are combined, the guard applies to the whole branch. Rust documents that a guard can be evaluated for each alternative.

Sources

- https://ghc.gitlab.haskell.org/ghc/doc/users_guide/exts/or_patterns.html
- https://www.haskell.org/onlinereport/haskell2010/haskellch3.html
- https://ocaml.org/manual/5.3/patterns.html
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/pattern-matching
- https://doc.rust-lang.org/reference/patterns.html
- https://doc.rust-lang.org/reference/expressions/match-expr.html
- https://blog.rust-lang.org/2024/07/25/Rust-1.80.0/
- https://docs.scala-lang.org/scala3/reference/syntax.html
- https://scala-lang.org/files/archive/spec/2.13/08-pattern-matching.html
- https://elixir.hexdocs.pm/patterns-and-guards.html
- https://tour.gleam.run/everything/
- https://docs.swift.org/swift-book/documentation/the-swift-programming-language/controlflow/
- https://kotlinlang.org/docs/control-flow.html
- https://kotlinlang.org/docs/whatsnew22.html
- https://peps.python.org/pep-0634/
- https://docs.python.org/3/reference/compound_stmts.html
- https://www.freepascal.org/docs-html/ref/refsu56.html
- https://learn.adacore.com/courses/intro-to-ada/chapters/imperative_language.html

### Multiline strings and raw strings

Used when deciding `"""` multiline strings and `r"…"` / `r"""…"""` raw strings.

| Language | Delimiter | Indentation stripping | Leading and trailing line breaks | Escapes | String interpolation | Raw form |
|---|---|---|---|---|---|---|
| Python | `"""…"""`, `'''…'''` | Not stripped | As written | Processed | `f"""…"""` | `r"…"` |
| Java (JEP 378) | `"""` and line break … `"""` | Strips common indentation; a closing `"""` on its own line also counts | Opening line break excluded; closing `"""` on its own line includes the final line break | Processed after stripping; added `\<newline>` and `\s` | None | None |
| Kotlin | `"""…"""` | Not stripped built-in; `trimIndent()`, `trimMargin("\|")` | Stripped by functions | Not processed | `$x`, `${e}`; `$$"""…"""` (stable in 2.2.0) | `"""` itself is raw |
| Swift | `"""` and line break … `"""` | Stripped by position of closing delimiter | Line breaks immediately after opening and immediately before closing are excluded | Processed | `\(e)` | `#"…"#`, `#"""…"""#` |
| C# 11 | `"""` (three or more) | Strips whitespace to the left of the closing delimiter from all lines (must match) | Line break immediately before closing is excluded | Not processed | `$"""…{x}…"""`, `$$"""…{{x}}…"""` | Enclosed in a longer run of quotes than appears in content |
| Rust | Ordinary `"…"` can contain line breaks | Not stripped | As written | Processed in `"…"`, not in `r"…"` | None (`format!` macro only) | `r"…"`, `r#"…"#` |
| Go | `` `…` `` | Not stripped | As written (CR is discarded) | Not processed | None | Cannot contain backticks |
| Scala | `"""…"""` | `.stripMargin` | As written | Not processed in `"""` | `s"""…$x…"""` | `"""` itself is raw, `raw"…"` |
| Elixir | Heredoc `"""` and line break … `"""` | Removed based on the indentation of the closing `"""` | Result always ends with a line break | Processed | `#{}` | Uppercase sigil (`~S"""…"""`) |
| Gleam | Ordinary `"…"` can span multiple lines | Not stripped | As written | Processed | None | None |
| OCaml | `{\|…\|}`, `{id\|…\|id}` | Not stripped | As written (normalized to LF since 5.2) | Not processed | None | Choose an `id` such that `\|id}` does not appear |
| Haskell (`MultilineStrings` in GHC 9.12.1+) | `"""…"""` | Strips common whitespace excluding the first line and whitespace-only lines | Strips leading and trailing line breaks | Processed after stripping | None | None |
| F# | `"""…"""`, verbatim `@"…"` | Not stripped | As written | Not processed in `"""` | `$"""…{e}…"""`, `$$"""…{{e}}…"""` (F# 8) | `"""` can contain `"` |
| Zig | Each line starts with `\\` | Indentation precedes `\\` and is not part of content | Line break after final line is excluded | Not processed | None | Raw by design |
| Delphi 12 | `'''` and line break … `'''` on its own line | Stripped by position of closing `'''` | Not verified | Not verified | None | Odd number (5, 7, …) of quotes to include `'''` |
| Julia | `"""…"""` | Strips common whitespace excluding the line after opening `"""` and whitespace-only lines; closing line counts | Strips line break immediately after opening | Processed | `$x`, `$(e)` | `raw"…"` |
| Nim | `"""…"""` | Not stripped | Strips line break immediately after `"""` | Not processed | None (`fmt` is a library) | `r"…"` |
| Lua | `[[…]]`, `[==[…]==]` | Not stripped | Skips line break immediately after opening brackets | Not processed | None | Vary number of `=` |

- There are three ways to strip indentation: by the position of the closing delimiter (Swift, C#, Elixir, Delphi), by common leading whitespace (Java, Julia, Haskell), and via explicit functions or symbols (Kotlin, Scala, Zig).
- When the closing delimiter is on its own line, Java, Python, and Elixir include the final line break in the content, while Swift, C#, and Haskell exclude it.

Sources

- https://docs.python.org/3/reference/lexical_analysis.html
- https://openjdk.org/jeps/378
- https://kotlinlang.org/docs/strings.html
- https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.text/trim-indent.html
- https://docs.swift.org/swift-book/documentation/the-swift-programming-language/stringsandcharacters/
- https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/tokens/raw-string
- https://doc.rust-lang.org/reference/tokens.html
- https://go.dev/ref/spec
- https://docs.scala-lang.org/scala3/book/string-interpolation.html
- https://elixir.hexdocs.pm/syntax-reference.html
- https://tour.gleam.run/everything/
- https://ocaml.org/manual/5.3/lex.html
- https://ghc.gitlab.haskell.org/ghc/doc/users_guide/exts/multiline_strings.html
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/strings
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/interpolated-strings
- https://ziglang.org/documentation/master/
- https://blogs.embarcadero.com/yukon-beta-blog-delphi-language-modernizing-string-literals/
- https://www.mail-archive.com/fpc-pascal@lists.freepascal.org/msg57756.html
- https://docs.julialang.org/en/v1/manual/strings/
- https://nim-lang.org/docs/manual.html
- https://www.lua.org/manual/5.4/manual.html

### Top-level constants

Used when deciding top-level `const` constants and restricting their values to constant expressions.

| Language | Syntax | Initializer expression | Time evaluated | Polymorphism | Type annotation | Order and cycles |
|---|---|---|---|---|---|---|
| ISO Pascal (ISO 7185) | `const N = constant;` | Signed numbers, names of other constants, and strings only; no expressions (6.3) | Translation time | None | Not written | Cannot use its own name in its definition (6.3) |
| Free Pascal | `N = expr;`, typed `N : T = value;` | Ordinary constants are limited to compile-time expressions using `+ - * / not and or div mod ord chr sizeof pi int trunc round frac odd`, etc., and types such as ordinal types, sets, reals, characters, strings; typed constants can also hold arrays, records, etc. | Ordinary constants at compile time; typed constants initialized at program startup and writable at runtime under `{$J+}` (default) | None | Optional for ordinary constants; required for typed constants | — |
| Ada | Named number `N : constant := static_expr;`, constant object `C : constant T := expr;` | Named numbers are limited to static expressions and have type universal_integer or universal_real (RM 3.3.2); constant objects allow arbitrary expressions (RM 3.3.1) | Named numbers are static; constant objects at elaboration time | None | Not written for named numbers; required for objects | Not verified |
| OCaml | `let x = e` in structures | Arbitrary expressions (including effects) | Evaluated at module initialization in order written in the structure | Polymorphic under the value restriction | Optional | Only later definitions can refer to earlier definitions |
| F# | `let x = e`, `[<Literal>] let X = e` | `let` is an arbitrary expression evaluated at runtime; `[<Literal>]` is a compile-time constant and cannot use functions; starting with uppercase allows use in patterns | `let` at runtime; `[<Literal>]` at compile time | Not verified | Optional | Not verified |
| Haskell 2010 | `x = e` (`x :: T` can be attached) | Arbitrary pure expressions | Non-strict (when needed) | Polymorphic; pattern bindings without type annotations are subject to the monomorphism restriction (4.5.5) | Optional | Order-independent; dependency analysis groups mutually recursive bindings (4.5.1) |
| Elm | `x = e` | Arbitrary expressions (no effects) | Not verified | Not verified | Optional | Value recursion is an error unless a lambda intervenes before returning to itself |
| Gleam | `const x = …`, `pub const` | Literal values only; functions cannot be used | Not specified in documentation | Not verified | Not verified | Not verified |
| Rust | `const N: T = e;`, `static N: T = e;` | Constant expressions | Compile time; free `const` items are always evaluated at compile time to detect panics; `const` is inlined at each use site, while `static` has a single address | Free `const` cannot be generic | Required | Not verified |
| Go | `const X [T] = e`, `var x = e` | `const` takes constant expressions (literals, constants, conversions, some built-in functions such as `len`, `min`, `max`); `var` takes arbitrary expressions | `const` at compile time; package `var` at package initialization time | No generic constants | Optional (becomes an untyped constant) | `var` initialized in dependency order; initialization cycles are errors |
| Kotlin | `const val X = e`, `val x = e` | `const val` is placed at top level or inside an `object`, limited to String and primitive values, decided at compile time | `const val` at compile time, inlined at use sites | None | Optional | Not verified |
| Swift | Global `let x[: T] = e` | Arbitrary expressions; declaration must provide a value | Global constants and variables are evaluated on first use (no need for `lazy`) | None | Optional if inferable | Not verified |
| Zig | Container `const x = e;` | Compile-time-evaluable expressions (namespace variable initializers are implicitly comptime) | Compile time | Generic via compile-time functions returning types or values | Optional | Order-independent; only used items are analyzed |
| Roc | Top-level `x = e` | Not verified | The new compiler evaluates top-level constants at compile time | Not verified | Optional | Not verified |
| Elixir | Module attributes `@name value` | Arbitrary expressions including function calls; cannot call functions in the same module | Compile time; reading inside a function embeds the value at that point | — (dynamically typed) | — | Order written; reading before setting warns |

- Languages divide between those restricting values to compile-time-evaluable expressions (ordinary constants in Pascal and Free Pascal, Rust, Go's `const`, Kotlin's `const val`, F#'s `[<Literal>]`, Gleam, Zig) and those evaluating arbitrary expressions at load time or first use (OCaml, Go's `var`, Ada constant objects, Swift, Haskell).

Sources

- https://www.standardpascal.org/iso7185.html
- https://www.freepascal.org/docs-html/ref/refse9.html
- https://www.freepascal.org/docs-html/ref/refse10.html
- https://www.adaic.org/resources/add_content/standards/22rm/html/RM-3-3-1.html
- https://www.adaic.org/resources/add_content/standards/22rm/html/RM-3-3-2.html
- https://ocaml.org/manual/5.2/modules.html
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/literals
- https://www.haskell.org/onlinereport/haskell2010/haskellch4.html
- https://github.com/elm/compiler/blob/master/hints/bad-recursion.md
- https://tour.gleam.run/basics/constants/
- https://doc.rust-lang.org/reference/items/constant-items.html
- https://doc.rust-lang.org/reference/items/static-items.html
- https://go.dev/ref/spec
- https://kotlinlang.org/docs/properties.html
- https://github.com/swiftlang/swift-book/blob/main/TSPL.docc/ReferenceManual/Declarations.md
- https://github.com/swiftlang/swift-book/blob/main/TSPL.docc/LanguageGuide/Properties.md
- https://ziglang.org/documentation/master/
- https://github.com/roc-lang/roc/blob/main/docs/mini-tutorial-new-compiler.md
- https://github.com/elixir-lang/elixir/blob/main/lib/elixir/pages/getting-started/module-attributes.md

### Type aliases

Used when deciding type aliases `type Name = Type` that are interchangeable with their underlying types.

| Language | Alias syntax | Interchangeable with original type? | Type parameters | Recursion | Creating a type distinct from original |
|---|---|---|---|---|---|
| ISO Pascal | `type T = Integer;` | A definition with a type name on the right-hand side denotes the same type (6.4.1) | None | Cannot write its own name on the right-hand side (except pointer target types) | A new structured type is distinct from every other type |
| Ada | `subtype S is T [constraint];` | A subtype does not define a new type (RM 3.2.2) | — | — | `type D is new T;` (derived type; requires explicit conversion; RM 3.4) |
| Haskell 2010 | `type T a = t` | Completely interchangeable | Supported; cannot be partially applied | Prohibited unless passing through an algebraic data type (4.2.2) | `newtype N = N t` (creates a distinct type without changing representation; 4.2.3) |
| OCaml | `type t = int` | Abbreviation replaced during typing | Supported | Not verified | Not verified |
| F# | `type A = T` | Replaced and does not remain in CIL | Supported | Not verified | Not verified |
| Elm | `type alias A = …` | Interchangeable | Not verified | Prohibited (because expansion would not terminate; it suggests using `type` instead) | Custom `type`; record aliases also generate a constructor function |
| Gleam | `type A = B`, `pub type A = B` | Does not create a new type; same type; documentation advises against overuse | Not verified | Not verified | Custom types; `pub opaque type` hides constructors |
| Rust | `type A<T> = …;` | Another name for the same type | Supported | Not verified | Wrap in a struct (newtype); constructors cannot be called through an alias of a tuple struct |
| Go | `type A = B` | Same type | Supported since Go 1.24; `type A[P any] = P` cannot be written | Not verified | `type A B` (defined type; distinct from original and does not inherit methods) |
| Kotlin | `typealias A<T> = …` | Does not create a new type; interchangeable; can be written at top level or nested, not locally | Supported | Not verified | Not verified |
| Swift | `typealias A<T> = …` | Does not create a new type | Supported; constraints must match the original type | Not verified | Not verified |
| Scala 3 | `type A = …`, `opaque type L = Double` | `type` is interchangeable (details not verified) | Not verified | Not verified | `opaque type` is treated as an alias only inside its defining scope and hides its representation outside |
| TypeScript | `type A = …` | An alias is only an alias, identical to writing the original type | Not verified | Not verified | No nominal types |

- TypeScript was the only language whose documentation specifies whether aliases appear in error output: it says aliases may or may not appear in error output.
- Delphi treats `type T = Integer;` as the same type and `type T = type Integer;` as a distinct type (from official docwiki search excerpts; not verified).

Sources

- https://www.standardpascal.org/iso7185.html
- https://www.adaic.org/resources/add_content/standards/22rm/html/RM-3-2-2.html
- https://www.adaic.org/resources/add_content/standards/22rm/html/RM-3-4.html
- https://www.haskell.org/onlinereport/haskell2010/haskellch4.html
- https://ocaml.org/manual/5.2/typedecl.html
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/type-abbreviations
- https://guide.elm-lang.org/types/type_aliases.html
- https://github.com/elm/compiler/blob/master/hints/recursive-alias.md
- https://tour.gleam.run/everything/
- https://doc.rust-lang.org/reference/items/type-aliases.html
- https://go.dev/ref/spec
- https://kotlinlang.org/docs/type-aliases.html
- https://github.com/swiftlang/swift-book/blob/main/TSPL.docc/ReferenceManual/Declarations.md
- https://docs.scala-lang.org/scala3/reference/other-new-features/opaques.html
- https://www.typescriptlang.org/docs/handbook/2/everyday-types.html

### Documentation comments

Used when deciding documentation comments written with `///` for declarations and `//!` for modules.

| Language | Syntax | Placement | Position with no target declaration | Content format | Runs examples as tests? | Structured tags | Read by compiler? |
|---|---|---|---|---|---|---|---|
| Rust | `///`, `/** */` (outer), `//!`, `/*! */` (inner); lowered to `#[doc]` attributes | Before declaration; inner form documents enclosing item | Error (E0585, etc.) or warning depending on position (`unused_doc_comments`) | Markdown | Yes (`cargo test --doc`) | None (convention of `# Examples` heading) | Yes (as attributes); rendered by rustdoc |
| Gleam | `///` (declarations), `////` (modules) | `///` immediately before type or function; `////` at top of module | Not verified | Not verified | Not verified | Not verified | Not verified |
| Elm | `{-\| … -}` | Module docs after `module` line; declaration docs before declaration; `@docs` lists items | Not verified | Markdown | Not verified | `@docs` | Published packages cannot register modules without docs |
| Haskell (Haddock) | `-- \|` (before), `-- ^` (after) | Before or after declaration | GHC's `-Winvalid-haddock` (since 9.0) warns when `-haddock` is passed that comments in invalid positions were discarded | Haddock markup | Not run by Haddock | `@since`, etc. | Read by GHC when `-haddock` is passed |
| OCaml | `(** … *)` | Immediately before or after item; blank lines before and after make an independent comment | Warning 50 | odoc markup | Not run by odoc | `@param`, `@return`, `@raise`, `@since`, `@deprecated`, `@see` | Yes (parser turns into `ocaml.doc` attributes) |
| Go | Ordinary `//` comments | Immediately before package, constant, function, type, or variable declaration with no blank line | Treated as ordinary comments | Headings, lists, indented code, `[Name]` links; formatted by gofmt | `ExampleXxx` functions in `_test.go`; compares `// Output:` or only compiles if absent | None | Read by go/doc and gofmt |
| Kotlin | `/** */` (KDoc) | Before declaration | Not verified | Markdown, `[name]` links | Not verified | `@param`, `@return`, `@throws`, `@property`, `@see`, `@since`, etc. | Read by separate tool (Dokka) |
| Swift | `///`, `/** */` | Before declaration; first line is the summary | Not verified | Markdown | Not verified | `- Parameters:`, `- Returns:`, `- Throws:` bullet lists | Rendered by DocC; whether read by compiler is not verified |
| Zig | `///` (exactly three), `//!` (top level) | `//!` at top of namespace | Compile error | Not verified | Yes (named `test` blocks shown as doctests and checked by `zig test`) | None | Yes (generates package docs) |
| Elixir | `@moduledoc`, `@doc`, `@typedoc` | Before `def` | `@doc` on private functions warns (content discarded) | Markdown | Yes (ExUnit.DocTest runs `iex>` examples) | `## Examples` convention | Yes (stored in bytecode, readable via `Code.fetch_docs/1`) |
| Python | String literal as first statement (docstring) | Modules, functions, classes, methods | Strings in other positions simply do not become `__doc__` | By convention | Yes (`doctest` module runs `>>>` sessions) | By convention | Yes (`__doc__`) |
| Julia | String literal before target | No intervening blank lines or comments | Not verified | Markdown | ` ```jldoctest ` blocks run by Documenter.jl (separate package) | `# Arguments`, `# Examples` conventions | Attached to target at runtime |
| D | `///`, `/** */`, `/++ +/` | Before declaration or to the right on the same line; before `module` for module docs | Comments not attached to a declaration are ignored | Ddoc macros and Markdown-like syntax | `unittest` blocks annotated with `///` are included in docs as examples | `Params:`, `Returns:`, `Throws:`, `Examples:`, etc. | Yes (`dmd -D`) |

- Languages using `///` before declarations for documentation are Rust, Swift, Zig, Gleam, and D. For module documentation, Rust and Zig use `//!`, and Gleam uses `////`.
- For documentation comments in positions with no target declaration, Zig makes them an error, Rust makes them an error or warning depending on position, OCaml and Haskell (GHC) warn, and Go and D treat them as ordinary comments or ignore them.

Sources

- https://doc.rust-lang.org/reference/comments.html
- https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html
- https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html
- https://github.com/rust-lang/rust/tree/master/compiler/rustc_error_codes/src/error_codes
- https://tour.gleam.run/everything/
- https://raw.githubusercontent.com/elm/package.elm-lang.org/master/assets/help/documentation-format.md
- https://haskell-haddock.readthedocs.io/latest/markup.html
- https://downloads.haskell.org/ghc/latest/docs/users_guide/using-warnings.html
- https://ocaml.org/manual/5.2/doccomments.html
- https://ocaml.github.io/odoc/odoc/odoc_for_authors.html
- https://go.dev/doc/comment
- https://pkg.go.dev/testing
- https://kotlinlang.org/docs/kotlin-doc.html
- https://github.com/swiftlang/swift-docc/blob/main/Sources/docc/DocCDocumentation.docc/writing-symbol-documentation-in-your-source-files.md
- https://ziglang.org/documentation/master/
- https://elixir.hexdocs.pm/writing-documentation.html
- https://peps.python.org/pep-0257/
- https://docs.python.org/3/library/doctest.html
- https://docs.julialang.org/en/v1/manual/documentation/
- https://dlang.org/spec/ddoc.html

### Source file layout and invocation

Used when deciding to determine module names from paths relative to the root directory, to start from `main.bnt` without a configuration file when invoking a directory, and to provide a function returning the directory of the starting script.

| Language | Single-file execution and entry point | Base for importing local files | Directory execution and entry point | Configuration file | Single-file dependency specification |
|---|---|---|---|---|---|
| Python | `python f.py`; places script's directory at the front of `sys.path` (working directory for `-m` and `-c`) | Searches `sys.path`; relative imports only inside packages | `python dir/` executes `__main__.py`; `python -m pkg` executes `pkg.__main__` | `pyproject.toml` | Yes (PEP 723 inline metadata; `uv run` does not use surrounding project dependencies) |
| Node | Entry path resolved from working directory | CJS resolves from calling file's directory; ESM resolves from importing module, extension required, directories cannot be imported | `main` in `package.json`, then `index.js`; directory-as-module form is "Legacy" | `package.json`; permissions via command-line options | None found (not verified) |
| Deno | `deno run main.ts` (URLs and `npm:` also accepted) | From importing module; extension required | Not verified | `deno.json`; searches working directory and parents; named `permissions` sets can be written | Yes (`npm:`, `jsr:`, or URLs in imports) |
| Ruby | `ruby f.rb` | `require_relative` resolves from importing file's directory; `require` starting with `./` resolves from working directory | None | `Gemfile` | Yes (`bundler/inline`) |
| Perl | `perl f.pl` | Searches `@INC`; removed working directory `.` in 5.26; `FindBin` obtains script's directory | None | — | None found (not verified) |
| Lua | `lua script.lua` | `package.path`; defaults to `./?.lua` in working directory | None | LuaRocks `.rockspec` | None |
| Go | `go run f.go`; single-file usage is discouraged | Module path and directory; packages are directories | `go run .`; entry point is `func main` in `package main` | `go.mod`; module containing working directory is main module | None |
| Rust | `cargo -Zscript f.rs` is unstable (`-Zscript` even in Cargo 1.98) | `mod foo;` looks for `foo.rs` next to declaring module | `cargo run`; `src/main.rs`, `src/bin/*`, `default-run` | `Cargo.toml` (working directory or parent) | Unstable `---cargo` frontmatter |
| Julia | `julia f.jl`; `@main` since 1.11 | `include` resolves from importing file's directory | `julia -m Package` | `Project.toml` | None found (not verified) |
| Elixir | `elixir f.exs` | `Code.require_file` resolves from working directory | `mix run` | `mix.exs` | Yes (`Mix.install`; cannot be called inside a Mix project) |
| Gleam | Single files cannot be executed | Path under `src/` is the module name | `gleam run` runs `main` in module matching package name | `gleam.toml` | None |
| Kotlin | `kotlin f.main.kts` | `@file:Import` resolves from script's directory | — (Gradle not surveyed) | — | Yes (`@file:DependsOn`) |
| Swift | `swift f.swift` (interpreter mode) | No file imports; files in the same module are mutually visible | `swift run`; `main.swift` or `@main` | `Package.swift` | None |
| Dart | `dart run tool/debug.dart` | Relative paths, `package:`, `dart:` | Package `bin/<package-name>.dart` | `pubspec.yaml` | None |
| Racket | `racket f.rkt`; runs the `main` submodule if present | From importing file | None | Not verified | None |
| PowerShell | `pwsh -File f.ps1` | `using module ./x` resolves from script; `$PSScriptRoot` obtains script's directory | — | — | `#Requires` only loads installed modules and does not fetch them |
| Roc | `roc main.roc`; defaults to `main.roc` with no arguments; entry point is `app [main!]` in header | From base directory (see note below) | Same as left | No configuration file; dependencies are written in the application header | Yes (header doubles as configuration file) |

Roc's imports and packages are as follows.

- For import targets, unqualified names and paths starting with `./` denote the base directory, `../` moves toward the package root, and a leading `/` denotes the package root. Internal paths of another package cannot be imported directly; they are used through the names that package publishes.
- A type module has no header and must define a named type at top level with the same name as the file (`Url :=` or `Url ::` in `Url.roc`).
- Packages are specified by HTTPS URLs pointing to `.tar.zst` archives. The final segment of the URL (immediately before `.tar.zst`) is the content hash, which is verified after fetching and rejected on mismatch. HTTP is restricted to `localhost`. Any host capable of serving static files over HTTPS may be used; official examples use GitHub Releases. There is no central registry. URLs can include a `MAJOR.MINOR.PATCH` version. Fetched archives are cached and not fetched a second time. Paths to a local package's `main.roc` can also be written, resolved relative to the module declaring the dependency.
- Built-in modules of the new compiler are gathered in a single file `src/build/roc/Builtin.roc`. The file begins with `Builtin :: [].{` and defines `Str`, `List`, `Dict`, and others as nested types.

Agent Skills documentation is as follows.

| Item | Documentation description |
|---|---|
| Structure | `SKILL.md` (required) and optional `scripts/`, `references/`, `assets/` |
| Scripts | Keep dependencies self-contained or state dependencies explicitly; supported languages depend on the agent implementation |
| Working directory at launch | agentskills.io says the agent runs from the Skill directory; Claude Code documentation says it runs in the session shell's working directory and recommends constructing absolute paths with `${CLAUDE_SKILL_DIR}` |
| Writing scripts | Do not prompt interactively for input; support `--help`; structure output and write diagnostics to standard error; give meaningful exit status codes |
| Dependencies and environment | Claude API has no network access and cannot install packages at runtime; Claude Code has network access |

- Many languages resolve imports relative to the importing file (Node, Deno, Ruby's `require_relative`, Julia, Racket, Kotlin, PowerShell, Roc). Imports depending on the working directory are treated as problematic (Perl removing `.`, Ruby's `require_relative`).
- Directory entry points are determined by a fixed filename, a configuration file field, or a naming convention.
- In languages that search upward from the working directory for configuration files (Deno, Rust, Go), the active configuration can change depending on where execution starts.
- Single-file dependency mechanisms often ignore surrounding project configuration or prohibit combining the two.

Sources

- https://docs.python.org/3/using/cmdline.html
- https://docs.python.org/3/library/sys_path_init.html
- https://packaging.python.org/en/latest/specifications/inline-script-metadata/
- https://docs.astral.sh/uv/guides/scripts/
- https://nodejs.org/api/esm.html
- https://nodejs.org/api/modules.html
- https://nodejs.org/api/cli.html
- https://docs.deno.com/runtime/fundamentals/modules/
- https://docs.deno.com/runtime/fundamentals/configuration/
- https://docs.deno.com/runtime/reference/deno_json/
- https://docs.ruby-lang.org/en/master/Kernel.html
- https://guides.rubygems.org/bundler_in_a_single_file_ruby_script/
- https://perldoc.perl.org/perlvar
- https://perldoc.perl.org/FindBin
- https://www.lua.org/manual/5.4/manual.html
- https://pkg.go.dev/cmd/go
- https://go.dev/ref/mod
- https://doc.rust-lang.org/nightly/cargo/reference/unstable.html#script
- https://doc.rust-lang.org/cargo/commands/cargo-run.html
- https://docs.julialang.org/en/v1/manual/command-line-interface/
- https://mix.hexdocs.pm/Mix.html
- https://gleam.run/documentation/command-line-reference
- https://kotlinlang.org/docs/custom-script-deps-tutorial.html
- https://www.swift.org/getting-started/cli-swiftpm/
- https://dart.dev/tools/dart-run
- https://docs.racket-lang.org/guide/module-paths.html
- https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_automatic_variables
- https://github.com/roc-lang/roc/blob/main/docs/mini-tutorial-new-compiler.md
- https://github.com/roc-lang/roc/blob/main/docs/langref/modules.md
- https://github.com/roc-lang/roc/blob/main/docs/langref/packages.md
- https://github.com/roc-lang/roc/blob/main/src/build/roc/Builtin.roc
- https://agentskills.io/specification
- https://agentskills.io/skill-creation/using-scripts
- https://platform.claude.com/docs/en/agents-and-tools/agent-skills/overview
- https://code.claude.com/docs/en/skills

### Import syntax

Used when deciding the form of `import` that imports modules by module name.

| Language | Import target | Who determines the name on the caller side | Default qualification | Extension and base | Does the file declare its own name? |
|---|---|---|---|---|---|
| Python | Dot-separated module name | Module (`as` optional) | Qualified; `from m import x` | Omitted; `sys.path` | No |
| JavaScript (ESM) | String (relative path, package name, `node:`) | Importer (`* as ns`) | `* as ns` qualified; `{a}` unqualified | Extension required for relative paths; from importer | No |
| Deno | Relative path, URL, `jsr:`, `npm:` | Importer | Same as ESM | Extension required | No |
| Ruby | Path string | Binds no name; file defines constants | — | `require` can omit extension | Modules are independent of files |
| Perl | `Foo::Bar` (`Foo/Bar.pm`) | File's `package` name | Qualified; imported side decides what is usable unqualified | `@INC` | Declares `package` |
| Lua | String module name | Importer (`local m = require "a.b"`) | Qualified | `package.path` | No |
| Go | Import path string | `package` name; alias optional | Qualified | Points to a directory; relative paths disallowed | Declares `package`; does not need to match path |
| Rust | `mod` and `use` paths | `mod` name | Qualified | `foo.rs` or `foo/mod.rs` | No |
| Zig | String (file path or module name) | Importer (always `const m = @import(...)`) | Qualified | Write extension; from importer | No |
| Nim | Path-like name (`std/`, `pkg/`) | Filename | **Unqualified** | Omitted | No |
| Julia | Module name; `include` takes a path | Declared name | `using` is unqualified | `include` resolves from importer | Declares `module` |
| Elixir | Module name | Last component of `alias` | Qualified | — | Declares `defmodule`; filename is convention |
| Gleam | Path-like name (`gleam/io`) | Last component; `as` optional | Qualified | From `src/` | No |
| Elm | Module name | Declared name; `as` optional | Qualified | `src/A/B.elm` | Declares `module`, matching path |
| Haskell | Module name | Module name; `as` optional | **Unqualified** (qualified also allowed) | GHC search path | Declares `module`; GHC requires match (except `Main`) |
| OCaml | Module name; no import statement | Filename | Qualified; `open` omits it | Search path | No |
| F# | Namespace and module name | Declared name | Qualified; `open` omits it | File order in project | Declares it; does not need to match |
| Dart | URI string (`dart:`, `package:`, relative path) | Importer (`as`) | **Unqualified** | Write extension | No |
| Swift | Module (build unit) name | Module name | **Unqualified** | Build unit | No |
| Racket | String (file) and name (library) | Exported names | **Unqualified** | Strings resolve from importer | No |
| Roc | Module name; packages use header URL shorthand | Path; `as` optional | Qualified; wildcards intentionally omitted | Omitted | No |
| Free Pascal | Unit name | Unit name | **Unqualified**; on collision, last unit in `uses` wins | Search path | Declares `unit` |
| Delphi | Unit name (can contain dots) | Unit name | **Unqualified**; last unit wins | Search path; `in 'path'` allowed only in program file | Declares it, matching filename |
| Ada | Library unit name | Unit name | Qualified with `with` alone; colliding names become invisible under `use` | Determined by language implementation | Declares it |
| Oberon-07 | Module name | Importer alias optional (`IMPORT M := M1`) | **Always qualified** | Unspecified | Declares `MODULE M;` |

- Languages split between writing targets as path strings (JavaScript, Deno, Zig, Ruby, Racket's string form, Dart's relative form) and writing them as names (Python, Perl, Lua, Rust, Go, Nim, Julia, Elixir, Swift, Gleam, Elm, Haskell, OCaml, F#, Roc, Pascal family, Ada, Oberon). Some languages distinguish kinds with prefixes (Dart's `dart:` and `package:`, Deno's `jsr:` and `npm:`, Nim's `std/` and `pkg/`).
- Only languages that write targets as path strings include file extensions.
- When unqualified imports collide, Pascal, Delphi, and F#'s `open` let the later name win silently, Ada makes the name invisible, and Racket, Julia, and Nim report an error.
- Documentation for Gleam, Elm, Elixir, and OCaml recommends qualified usage.

Sources

- https://docs.python.org/3/reference/import.html
- https://nodejs.org/api/esm.html
- https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import
- https://docs.deno.com/runtime/fundamentals/modules/
- https://ruby-doc.org/3.4.1/Kernel.html
- https://perldoc.perl.org/perlmod
- https://www.lua.org/manual/5.4/manual.html
- https://go.dev/ref/spec#Import_declarations
- https://doc.rust-lang.org/reference/items/modules.html
- https://ziglang.org/documentation/master/#import
- https://nim-lang.org/docs/manual.html#modules
- https://docs.julialang.org/en/v1/manual/modules/
- https://hexdocs.pm/elixir/alias-require-and-import.html
- https://tour.gleam.run/basics/modules/
- https://guide.elm-lang.org/webapps/modules.html
- https://www.haskell.org/onlinereport/haskell2010/haskellch5.html
- https://downloads.haskell.org/ghc/latest/docs/users_guide/separate_compilation.html
- https://ocaml.org/manual/latest/compunit.html
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/import-declarations-the-open-keyword
- https://dart.dev/language/libraries
- https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/ReferenceManual/Declarations.md
- https://docs.racket-lang.org/reference/require.html
- https://www.roc-lang.org/faq
- https://www.freepascal.org/docs-html/current/ref/refse111.html
- https://www.learndelphi.org/wp-content/uploads/2020/03/DelphiLanguageGuide-10.3-Rio-CreativeCommons-LearnDelphi.org_.pdf
- https://www.adaic.org/resources/add_content/standards/22rm/html/RM-8-4.html
- https://people.inf.ethz.ch/wirth/Oberon/Oberon07.Report.pdf

### Names of built-in effects

Used when deciding to declare effects inside modules with their operations as module functions, as well as the names and locations of built-in effects (modules under `Benitoite.IO`, `IO.All`).

| Language | Definition of built-in effect names | How the language implementation matches them | Special handling | Annotation syntax |
|---|---|---|---|---|
| Haskell (GHC) | `IO` is an ordinary newtype in an internal library (wrapping primitive type `State# RealWorld`); not a reserved word | Internal identifier (known-key) | `main` must have type `IO τ` (Report Ch. 5) | Ordinary type `IO a` |
| PureScript | `Effect` is a type in a separate package | Names module `Effect` only for optimization | Type checking does not enforce `main`'s type; `main :: Effect Unit` is tooling convention | Ordinary type |
| Idris 2 | `IO` is an ordinary data type in prelude (primitive type is `%World`); not a keyword | — | Entry point expands as `unsafePerformIO main`, so `main` has type `IO a` | Ordinary type |
| Lean 4 | `IO` is an ordinary definition in the standard library (`abbrev IO := EIO Error`) | Root constant `IO` | Restricts `main`'s type to `IO Unit`, etc. | Ordinary type |
| Koka | Declares `div`, `ndet`, `console`, `exn`, `io`, etc. in the standard library; reserved words are declaration keywords such as `effect`, `handle` | Qualified names (`std/core/types/div`, etc.) | Attaches `div` to recursive functions; `io = <exn, ioc>`, etc. are ordinary `alias`; inserts default handlers for effects remaining on `main` | Effect rows `<a,b\|e>` |
| Flix | Declares `IO`, `Chan`, `NonDet` as `pub eff` in prelude; `Console`, etc. are ordinary effects with operations | Symbols in root namespace | Primitive effects cannot be handled by handlers; entry point allows only primitive effects and effects with default handlers | Expression of form `\ IO` |
| OCaml 5 | No built-in names; effects are constructors extending `Effect.t`; `effect` is a keyword since 5.3 | — | No typing; unhandled effects are runtime exceptions | None |
| Unison | `IO` is a runtime built-in; `Exception` is a built-in declaration identified by hash | Hash | Functions launched with `run` must fit within `{IO, Exception}` | `{IO, Exception}` |
| Roc | No named effects; IO is provided by the platform | — | Entry point is `app [main!]` in header | `->` if pure, `=>` if effectful |
| F\* | `Tot` and `GTot` are declared in Prims; `Div`, `ML`, etc. in the standard library; reserved words are declaration keywords such as `effect` | Qualified names | Treats `Tot` and `GTot` by name only when checking Prims itself | Computation type `Tot int` |

- No language makes effect names keywords or grammar rules. Reserved words are only keywords that declare effects (`effect` in Koka and F\*, `eff` in Flix, `effect` in OCaml).
- Names are declared in the prelude or standard library, and language implementations match them by qualified name, internal identifier, or hash rather than spelling.
- Special handling concentrates on entry-point types, primitive effects that cannot be handled by handlers, and inference rules. Names grouping multiple effects are ordinary library aliases (Koka's `io`, F\*'s `ML`).

Sources

- https://www.haskell.org/onlinereport/haskell2010/haskellch2.html
- https://www.haskell.org/onlinereport/haskell2010/haskellch5.html
- https://github.com/ghc/ghc/blob/master/libraries/ghc-internal/src/GHC/Internal/Types.hs
- https://github.com/ghc/ghc/blob/master/compiler/GHC/Tc/Module.hs
- https://github.com/purescript/purescript-effect/blob/master/src/Effect.purs
- https://github.com/purescript/spago/blob/master/README.md
- https://github.com/idris-lang/Idris2/blob/main/libs/prelude/PrimIO.idr
- https://github.com/leanprover/lean4/blob/master/src/Init/System/IO.lean
- https://github.com/leanprover/lean4/blob/master/src/Lean/Compiler/LCNF/Main.lean
- https://github.com/koka-lang/koka/blob/dev/lib/std/core.kk
- https://github.com/koka-lang/koka/blob/dev/lib/std/core/types.kk
- https://github.com/koka-lang/koka/blob/dev/src/Syntax/Lexer.x
- https://github.com/flix/flix/blob/master/main/src/library/Prelude.flix
- https://github.com/flix/flix/blob/master/main/src/ca/uwaterloo/flix/language/phase/Safety.scala
- https://github.com/ocaml/ocaml/blob/trunk/stdlib/effect.mli
- https://github.com/unisonweb/unison/blob/trunk/parser-typechecker/src/Unison/Builtin.hs
- https://github.com/unisonweb/unison/blob/trunk/parser-typechecker/src/Unison/Codebase/MainTerm.hs
- https://github.com/roc-lang/roc/blob/main/docs/mini-tutorial-new-compiler.md
- https://github.com/FStarLang/FStar/blob/master/ulib/Prims.fst
- https://github.com/FStarLang/FStar/blob/master/src/parser/FStarC.Parser.Const.fst

### Prelude and standard library

Used when deciding to place the standard library in the `Benitoite` namespace and to define the prelude as the part usable without imports.

| Language | Usable without import | Includes IO? | Requires import and scope | Root name | Way to disable prelude |
|---|---|---|---|---|---|
| Haskell | Unqualified names from `Prelude` | Includes both console and files | `Data.List`, etc.; `Data.Map` is a separate package | `Data.`, `Control.`, `System.` | `NoImplicitPrelude` |
| Elm | Modules such as `Basics`, `List`, `Maybe`, `Result`, `String` | No | `Dict`, `Set`, etc.; minimal | Flat | Not verified |
| Gleam | Types and constructors only; no functions | No | All functions (`gleam/list`, etc.); standard library is a separate versioned package | `gleam/` | Standard library need not be used |
| Roc | Built-in modules (inferred from examples) | No (provided by platform) | Platform and packages | Flat | Not verified |
| OCaml | Automatically opens `Stdlib`; used qualified as `List.map` | Includes both console and files | About 70 modules | `Stdlib.` | `-nopervasives`, `-nostdlib` |
| F# | Automatically opens `FSharp.Core`, etc. | Console (printf) only | .NET libraries | `FSharp.` | Not verified |
| Rust | Unqualified names of types, traits, etc.; `std::` usable by full name | Macros only | `std::collections`, `std::fs`, etc.; excludes regex, JSON, HTTP | `core`, `alloc`, `std` | `no_implicit_prelude`, `no_std` |
| PureScript | Nothing | — | Even prelude is a separate package | `Data.`, `Control.` | — |
| Idris 2 | `Prelude` | Console only | base, contrib | Similar to Haskell | `--no-prelude` |
| Lean 4 | `Init` | Includes both console and files | `Std` (includes HTTP and async), Batteries | `Std.` | `prelude` keyword (for language implementation development) |
| Koka | Names from `std/core` | Console only | `std/os/file`, etc. | `std/` | Not verified |
| Flix | Small Prelude; `List.map`, etc. usable qualified (explicit rule not verified) | Console only | Small but covers essentials | Flat | Standard library can be replaced |
| Elixir | `Kernel`; all modules usable by full name | `IO.puts`, `File.*` (no import needed) | Comprehensive (`JSON` since 1.18) | `Elixir.` | `import Kernel, except:` |
| Scala 3 | `java.lang._`, `scala._`, `Predef._` | Console only | JVM libraries | `scala.` | `-Yno-imports`, `-Yno-predef` |
| Clojure | `clojure.core` | Includes both console and files | `clojure.string`, etc.; excludes JSON | `clojure.` | `:refer-clojure :exclude` |
| Unison | No import stage; adds `base` to project and looks up by name suffix | Not verified | Installs libraries | `base.` | Not verified |

- Many languages combine a small prelude with an imported standard library (Haskell, Rust, Idris, Koka, Gleam, Elm, Flix). Rust says the prelude is kept as small as possible and limited to things used in almost every program, and Flix says it includes only very frequently used items.
- Standard library usage divides into forms requiring import even for qualified use (Haskell, Gleam, Idris, Koka, Clojure, Lean) and forms allowing full names without import (OCaml, F#, Elixir, Scala, Rust's `std::`, Roc, Flix).
- Many languages reserve a root name. OCaml reorganized its standard library under `Stdlib` to keep the global namespace free for users and other libraries. `Stdlib.List`, `Elixir.List`, and Rust's `::std` serve as escape hatches on name collisions.
- Membership in the prelude is determined by availability without import rather than implementation language. Rust's prelude is part of the standard library written in Rust.

Sources

- https://www.haskell.org/onlinereport/haskell2010/haskellch5.html
- https://github.com/elm/core/blob/master/README.md
- https://github.com/gleam-lang/gleam/blob/main/compiler-core/src/type_/prelude.rs
- https://tour.gleam.run/everything/
- https://github.com/gleam-lang/stdlib/blob/main/gleam.toml
- https://www.roc-lang.org/builtins
- https://ocaml.org/manual/5.3/stdlib.html
- https://github.com/ocaml/ocaml/blob/trunk/Changes
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/import-declarations-the-open-keyword
- https://doc.rust-lang.org/std/prelude/index.html
- https://doc.rust-lang.org/reference/names/preludes.html
- https://github.com/purescript/documentation/blob/master/language/Differences-from-Haskell.md
- https://github.com/idris-lang/Idris2/blob/main/src/Idris/CommandLine.idr
- https://lean-lang.org/doc/reference/latest/Source-Files-and-Modules/
- https://github.com/koka-lang/koka/blob/dev/lib/std/core.kk
- https://flix.dev/principles/
- https://elixir.hexdocs.pm/Kernel.html
- https://www.scala-lang.org/files/archive/spec/3.4/09-top-level-definitions.html
- https://clojure.org/reference/namespaces
- https://www.unison-lang.org/docs/language-reference/name-resolution-and-the-environment/

### Equality and ordering constraints

Used when deciding to allow writing equality-type and key-type constraints as the built-in constraints `equality` and `key`.

| Language | Equality constraint syntax | Ordering constraint syntax | How constraints are satisfied | Handling of function types | Can custom equality be defined? |
|---|---|---|---|---|---|
| SML'97 | Equality type variable `''a`, `eqtype` | None (ordering via per-type functions) | Satisfied automatically from type structure; equality of datatypes is inferred | Excluded statically; `real` also disallows equality | No (`=` cannot be rebound) |
| OCaml | None (`=` has type `'a -> 'a -> bool`) | None (`compare : 'a -> 'a -> int`) | Always compares structurally | `Invalid_argument` at runtime | Pass `compare` to `Map.Make` |
| Elm | None (`==` has type `a -> a -> Bool`) | Type variable starting with `comparable` | Limited to built-in types and lists/tuples of them; custom types and records are not comparable | `==` crashes at runtime; comparable is decided statically | No |
| F# | `when 'T : equality` | `when 'T : comparison` | Satisfied automatically from type structure; dependencies on type arguments are also inferred; changeable via attributes | Excluded statically (function types do not satisfy equality) | `[<CustomEquality>]`, `[<CustomComparison>]` |
| Go | `[K comparable]` | `[T cmp.Ordered]` | Satisfied automatically from type structure | Excluded statically (interface keys panic at runtime) | No |
| Haskell | `Eq a =>` | `Ord a =>` | Explicit `deriving`; requires implementations on components | No instance; static error | Write instance by hand |
| Roc (current) | Method constraint `where [a.is_eq : a, a -> Bool]` | Method constraints such as `is_lt` | Structural types get it automatically; nominal types opt in with `is_eq : _`; ordering is not derived | Functions have no equality (check time not stated in documentation) | Write method body |
| Gleam | None (`==` on any type) | None (pass comparison function) | Always compares structurally | Not excluded | No |
| Flix | `with Eq[t]` | `with Order[t]` | Derived explicitly with `with Eq, Order` | Not verified | Write instance |
| Swift | `T: Equatable` | `T: Comparable` | Synthesized on declaring conformance (Comparable synthesis for enums only) | Function types do not conform (not verified) | Write `==` |
| Rust | `T: PartialEq`, `Eq` | `T: PartialOrd`, `Ord` | Explicit `#[derive]` | Function pointers implement `Eq` and `Ord` (documentation notes comparison is unreliable) | Write impl |
| Koka | Implicit parameter `?(==)` | Implicit parameter `?cmp` | Resolved statically by name | Not verified | Define function with same name |

- In SML'97's initial basis, the types disallowing equality are `real` and `exn`. §G.21 states "real is no longer an equality type". Datatypes infer equality under the rule "as many of these new names as possible admit equality".
- F#'s `=`, `compare`, and `hash` are typed with `equality` and `comparison` constraints rather than type classes (`(=) : 'T -> 'T -> bool (requires equality)`). `Map` and `Set` require `comparison` on keys. F#'s designer explains that function types have "no equality", making `id = id` a static error.
- Elm's comparable is restricted to `String`, `Char`, `Int`, `Float`, and lists and tuples containing comparable values. `Dict` keys and `Set` elements require this as well. Constrained type variables are fixed to four: `number`, `appendable`, `comparable`, and `compappend`. The compiler decides constraints from the prefix of the type variable's name.
- Go added `comparable` in Go 1.18 and `cmp.Ordered` in the `cmp` package in Go 1.21. Map key types must not be functions, maps, or slices.
- Haskell's derived `Ord` treats constructors written earlier in the declaration as smaller and compares lexicographically. Rust's derived `PartialOrd` likewise compares lexicographically by discriminant (declaration order by default) for enums and member declaration order for structs. Swift's synthesized `Comparable` on enums also compares in declaration order.
- Rust's `f64` implements only `PartialEq` and `PartialOrd`, not `Eq`, `Ord`, or `Hash`. `BTreeMap` keys require `Ord`.
- Current Roc documentation describes methods and `where` clauses instead of abilities (`implements`). `Dict` keys require `is_eq` and `to_hash`. Derivable methods are `is_eq`, `to_hash`, `parser_for`, `encoder_for`, `map`, and `map!`.
- Koka has no type classes and resolves implicit parameters by name (v3.2.3: "No more qualified types but we use instead implicit phantom parameters").
- Approaches fall into four groups. Languages that always permit structural equality (OCaml, Elm's `==`, Gleam) do not exclude functions statically. Languages with dedicated built-in constraints (SML, F#, Go, Elm's comparable) satisfy them automatically from type structure and exclude functions statically; among these, only F# lets users customize equality. Type-class languages (Haskell, Rust, Swift, Flix) require explicit derivation or conformance declarations. Current Roc is automatic for structural types and explicit for nominal types.

Sources

- https://smlfamily.github.io/sml97-defn.pdf
- https://ocaml.org/manual/5.2/api/Stdlib.html
- https://ocaml.org/manual/5.2/api/Map.OrderedType.html
- https://raw.githubusercontent.com/elm/core/master/src/Basics.elm
- https://raw.githubusercontent.com/elm/core/master/src/Dict.elm
- https://raw.githubusercontent.com/evancz/guide.elm-lang.org/master/book/types/reading_types.md
- https://raw.githubusercontent.com/elm/compiler/master/compiler/src/Data/Name.hs
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/generics/constraints
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/records
- https://fsharp.github.io/fsharp-core-docs/reference/fsharp-core-operators.html
- https://fsharp.github.io/fsharp-core-docs/reference/fsharp-core-noequalityattribute.html
- https://learn.microsoft.com/en-us/archive/blogs/dsyme/equality-and-comparison-constraints-in-f
- https://go.dev/ref/spec
- https://pkg.go.dev/cmp
- https://go.dev/doc/go1.21
- https://www.haskell.org/onlinereport/haskell2010/haskellch6.html
- https://www.haskell.org/onlinereport/haskell2010/haskellch11.html
- https://hackage-content.haskell.org/package/containers-0.8/docs/Data-Map-Strict.html
- https://github.com/roc-lang/roc/tree/main/docs/langref
- https://tour.gleam.run/everything/
- https://raw.githubusercontent.com/gleam-lang/gleam/main/compiler-core/templates/prelude.mjs
- https://doc.flix.dev/traits.html
- https://doc.flix.dev/automatic-derivation.html
- https://api.flix.dev/Map.html
- https://github.com/swiftlang/swift-evolution/blob/main/proposals/0185-synthesize-equatable-hashable.md
- https://github.com/swiftlang/swift-evolution/blob/main/proposals/0266-synthesized-comparable-for-enumerations.md
- https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Protocols.md
- https://doc.rust-lang.org/std/cmp/trait.PartialOrd.html
- https://doc.rust-lang.org/std/primitive.f64.html
- https://doc.rust-lang.org/std/collections/struct.BTreeMap.html
- https://doc.rust-lang.org/std/primitive.fn.html
- https://koka-lang.github.io/koka/doc/book.html
- https://raw.githubusercontent.com/koka-lang/koka/master/lib/std/core/list.kk

### Standard type classes

Used when deciding to place standard type classes in `Benitoite.Trait` and deciding their superclasses. In the table, `A ⊂ B` means A is a superclass of B.

| Language | String conversion | Equality and ordering | Concatenation | Mapping and chaining abstractions | Folding | Hashing | Numbers | Derivation | Methods selecting implementation by return type |
|---|---|---|---|---|---|---|---|---|---|
| Haskell 2010 | `Show` (and `Read`) | `Eq` ⊂ `Ord` | None | `Functor`, `Monad` (independent of each other) | None | None | `Num` ⊂ `Real` ⊂ `Integral`, etc. | `deriving` (`Eq`, `Ord`, `Enum`, `Bounded`, `Show`, `Read`) | `return`, `minBound`, `fromInteger`, `toEnum`, `read`, `pi` |
| GHC base Prelude | `Show`, `Read` | `Eq` ⊂ `Ord` | `Semigroup` ⊂ `Monoid` | `Functor` ⊂ `Applicative` ⊂ `Monad`, `MonadFail` | `Foldable`, `Traversable` | None | Same as Report | `deriving` and extensions (`DeriveFunctor`, etc.) | Above plus `pure`, `mempty` |
| PureScript | `Show` | `Eq` ⊂ `Ord` ⊂ `Bounded` | `Semigroup` ⊂ `Monoid` | `Functor` ⊂ `Apply` ⊂ `Applicative`, `Apply` ⊂ `Bind`, `Monad` | Separate package | None | `Semiring` ⊂ `Ring`, etc. | `derive instance` (`Show` via `Generic`) | `pure`, `mempty`, `top`, `bottom`, `zero`, `one` |
| Flix | `ToString` (used by string interpolation) | `Eq` ⊂ `Order` | `SemiGroup` ⊂ `Monoid` | `Functor` ⊂ `Applicative` ⊂ `Monad` | `Foldable`, `Traversable` | `Hash` | `Add`, `Sub`, `Mul`, `Div`, `Neg` | `enum T with Eq, Order, ToString, Hash, Coerce` | `point`, `empty`, `minValue`, `maxValue`, `fromString` |
| Lean 4 | `ToString`, `Repr` | `BEq`, `Ord`, `LT` are independent | `Append` only | `Functor` ⊂ `Applicative` ⊂ `Monad` | None | `Hashable` | `Add`, etc., `OfNat` | `deriving` (`ToString` cannot be derived) | `pure`, `default`, `OfNat.ofNat`, `zero`, `one` |
| Idris 2 | `Show` | `Eq` ⊂ `Ord` | `Semigroup` ⊂ `Monoid` | `Functor` ⊂ `Applicative` ⊂ `Monad` | `Foldable`, `Traversable` | None | `Num` ⊂ `Neg`, etc. | `%runElab derive` (`Functor`, `Foldable`, `Traversable`, `Show`) | `pure`, `neutral`, `fromInteger` |
| Scala 3 | None (`toString` is a method on `Object`) | `Ordering`, `CanEqual` | None | None (cats is a separate library) | None | None | `Numeric` | `derives` (`CanEqual` in standard library) | Selected by implicit implementation for requested type (`zero`, `one`) |

- Default implementations exist in Haskell, Flix, Lean, and Idris. Haskell annotates each type class with its minimal complete definition (`==` or `/=` for `Eq`, `>>=` and `return` for `Monad`). PureScript has no default implementations ("it is not possible to declare default member implementations"), keeping type classes small and making derived operations ordinary functions.
- Every language that provides `Applicative` or `Monoid` has methods that select their implementation solely by return type, such as `pure` and `mempty`. Flix permits methods that mention the type class's type parameter only in the return type ("every signature must mention that type parameter").
- Operators are type class methods in Haskell, Idris, and PureScript. Flix and Lean desugar operators to single-method type classes (in Flix, `+` is `Add.add`, `<` is `Order.less`, `==` is `Eq.eq`; in Lean, `+` is `HAdd.hAdd`, `==` is `BEq.beq`).
- Every language except Lean makes `Eq` a superclass of `Ord`.
- Lean 4's core does not have `Semigroup`, `Monoid`, `Foldable`, or `Traversable`. Scala 3's standard library does not have `Functor`, `Monad`, `Semigroup`, or `Monoid`.

Sources

- https://www.haskell.org/onlinereport/haskell2010/haskellch6.html
- https://www.haskell.org/onlinereport/haskell2010/haskellch9.html
- https://www.haskell.org/onlinereport/haskell2010/haskellch11.html
- https://hackage-content.haskell.org/package/base-4.22.0.0/docs/Prelude.html
- https://downloads.haskell.org/ghc/latest/docs/users_guide/exts/deriving_extra.html
- https://github.com/purescript/purescript-prelude/blob/master/src/Prelude.purs
- https://github.com/purescript/documentation/blob/master/language/Type-Classes.md
- https://github.com/purescript/documentation/blob/master/language/Differences-from-Haskell.md
- https://doc.flix.dev/
- https://github.com/flix/book
- https://github.com/flix/flix/tree/master/main/src/library
- https://api.flix.dev/
- https://github.com/leanprover/lean4
- https://github.com/idris-lang/Idris2
- https://idris2.readthedocs.io/en/latest/tutorial/interfaces.html
- https://www.scala-lang.org/api/current/scala/math/Ordering.html
- https://www.scala-lang.org/api/current/scala/math/Numeric.html
- https://docs.scala-lang.org/scala3/reference/contextual/derivation.html

### Shebang

Used when deciding to skip a leading `#!` line in files and to allow running scripts with `benitoite <path>` omitting `run`.

OS handling is as follows.

| OS | Shebang line arguments | Line length limit | Position of `#!` |
|---|---|---|---|
| Linux | Passes everything after the interpreter name as a single argument without splitting on whitespace | 255 characters (127 before Linux 5.1) | Byte 0 of file |
| macOS (XNU) | Splits on whitespace and passes as separate arguments; strips from `#` to end of line | 512 bytes | Byte 0 of file |
| FreeBSD | Passes as a single argument without splitting | Page size | Byte 0 of file |
| Windows | Not interpreted by OS; Python launcher (`py.exe`) reads shebang lines itself | — | — |

- The Linux man page advises writing either no arguments or a single word for portability.
- `env -S` for splitting on whitespace was added in GNU coreutils 8.30 (2018) and FreeBSD 6.0. Current macOS `env` also supports `-S`. BusyBox `env` does not have `-S`.
- Linux and XNU kernels check that bytes 0 and 1 are `#!`, so a file with a leading UTF-8 BOM is not executed via shebang.

Handling by each language is as follows.

| Language | Shebang handling | Allowed files and positions | How to invoke via shebang | Subcommand |
|---|---|---|---|---|
| ECMAScript (ES2023) / Node | Dedicated lexical rule (Hashbang Comment) | Start of Script and Module | `env node` | Not needed |
| Deno | Same as ECMAScript | Start | `env -S deno run` | `run` can be omitted (`deno main.ts`) |
| Bun | Same as ECMAScript | Start | Not verified | Not needed (`bun file`) |
| Rust | Dedicated lexical rule; excludes `#!` followed by `[` (inner attributes) | Any file, at start or immediately after BOM | (outside rustc's scope) | — |
| Python | Ordinary comment | Any line | `env python3` | Not needed |
| Ruby | Comment; interprets switches on line 1 of main script if line contains `ruby` | Line 1 | `env ruby` | Not needed |
| Perl | Interprets switches on the line; if line does not contain `perl`, launches the specified program | Line 1 | `/usr/bin/perl -w`, etc. | Not needed |
| Lua | Skips line 1 starting with `#`; may follow a BOM | All loaded files | `env lua` | Not needed |
| Julia / Elixir / Roc | Ordinary `#` comment | Any line | `env -S julia …`, `env elixir`, `env -S roc --` | Not needed |
| Haskell (GHC) | Treats lines starting with `#!` as whitespace | Any line | Not verified | — |
| OCaml | In script mode, skips line 1 starting with `#!` | Line 1 of main script | `ocamlrun …/ocaml` | Not needed |
| Swift | Dedicated lexical rule | Start of main file only; error in other files | `/usr/bin/swift` | Not needed |
| Kotlin | Grammar `shebangLine` | Start of file | `env kotlin` (`.main.kts`) | Not needed |
| Dart | Grammar `scriptTag` | Start of any library, before whitespace or comments | `env dart` | Not needed (official docs recommend `dart run`) |
| Go | Not supported; proposals rejected multiple times | — | Unofficial `//usr/bin/env go run` | — |
| Scala (scala-cli) | Dedicated subcommand `shebang` | Start | `env -S scala-cli shebang` | Needed |
| uv (Python) | Ordinary comment | Start | `env -S uv run --script` | Needed |
| F# | Official documentation guides `#!` execution | Start | `env -S dotnet fsi` | Needed |
| Gleam | Not supported (`#` is token `Hash`) | — | — | — |

- Verified implementations (Rust, Swift, Lua, Ruby) preserve or compensate for the shebang line's line break so line numbering starts from line 1.
- The lexers of Rust, Swift, and Lua accept a shebang line after a BOM.
- Language implementations that can run as `<command> <file>` (such as Deno, Bun, and Dart) can be launched with a single-word shebang without `env -S`. Language implementations requiring subcommands or options (scala-cli, uv, F#, Julia) guide users to use `env -S`.
- In Roc, because `#!/usr/bin/env roc` interprets script arguments as `roc`'s own arguments, this is avoided with `env -S roc --`. A fix ensuring `roc fmt` does not break shebang lines has also been merged.

Sources

- https://man7.org/linux/man-pages/man2/execve.2.html
- https://github.com/torvalds/linux/blob/master/fs/binfmt_script.c
- https://github.com/torvalds/linux/blob/master/include/uapi/linux/binfmts.h
- https://github.com/apple-oss-distributions/xnu/blob/main/bsd/kern/kern_exec.c
- https://man.freebsd.org/cgi/man.cgi?query=execve&sektion=2
- https://git.savannah.gnu.org/cgit/coreutils.git/plain/NEWS
- https://www.gnu.org/software/coreutils/manual/html_node/env-invocation.html
- https://man.freebsd.org/cgi/man.cgi?query=env&sektion=1
- https://github.com/apple-oss-distributions/shell_cmds/blob/main/env/env.c
- https://github.com/mirror/busybox/blob/master/coreutils/env.c
- https://docs.python.org/3/using/windows.html
- https://tc39.es/ecma262/#sec-hashbang
- https://doc.rust-lang.org/reference/shebang.html
- https://github.com/rust-lang/rust/blob/master/compiler/rustc_lexer/src/lib.rs
- https://docs.deno.com/examples/hashbang_tutorial/
- https://docs.deno.com/runtime/reference/cli/run/
- https://bun.com/docs/runtime
- https://docs.python.org/3/reference/lexical_analysis.html
- https://github.com/ruby/ruby/blob/master/ruby.c
- https://perldoc.perl.org/perlrun
- https://www.lua.org/manual/5.4/manual.html
- https://www.lua.org/source/5.4/lauxlib.c.html
- https://docs.julialang.org/en/v1/manual/faq/
- https://github.com/elixir-lang/elixir/blob/main/lib/elixir/src/elixir_tokenizer.erl
- https://ghc.gitlab.haskell.org/ghc/doc/users_guide/exts/whitespace.html
- https://ocaml.org/manual/5.3/toplevel.html
- https://github.com/swiftlang/swift/blob/main/lib/Parse/Lexer.cpp
- https://kotlinlang.org/spec/syntax-and-grammar.html
- https://github.com/Kotlin/kotlin-script-examples/blob/master/jvm/main-kts/MainKts.md
- https://github.com/dart-lang/language/blob/main/specification/dartLangSpec.tex
- https://dart.dev/tools/dart-tool
- https://github.com/golang/go/issues/24118
- https://scala-cli.virtuslab.org/docs/guides/scripting/shebang/
- https://docs.astral.sh/uv/guides/scripts/
- https://learn.microsoft.com/en-us/dotnet/fsharp/tools/fsharp-interactive/
- https://github.com/roc-lang/roc/issues/7405
- https://github.com/gleam-lang/gleam/blob/main/compiler-core/src/parse/lexer.rs

### Writing Map and Set values

Used when deciding not to add Map and Set literals and to allow calling `Map.fromList`, etc. in constant expressions.

| Language | Map literal | Set literal | Function construction | Duplicate keys | Can be a constant? | Empty value |
|---|---|---|---|---|---|---|
| Haskell | None (OverloadedLists extension allows writing `[(k, v)] :: Map`) | None (same as left) | `Map.fromList`, `Set.fromList` | Later value | Top-level value (evaluated lazily) | `Map.empty` |
| Elm | None | None | `Dict.fromList`, `Set.fromList` | Later value (per source) | Top-level value | `Dict.empty` |
| OCaml | None | None | `M.of_list` (5.1), `M.of_seq` | Later value | Top-level `let` only | `M.empty` |
| F# | None | None | `Map [...]`, `Map.ofList`, `set [...]` | Later value (via `add`) | `[<Literal>]` only for basic types and strings | `Map.empty` |
| Gleam | None | None | `dict.from_list`, `set.from_list` | Later value | No (`const` restricted to literals) | `dict.new()` |
| Roc | None | None | `Dict.from_list` | Not verified | Not verified | `Dict.empty` |
| Elixir | `%{k => v}`, `%{a: 1}` | None (`MapSet.new`) | — | Later value; compiler warns | Module attribute (compile-time value) | `%{}` |
| Clojure | `{:a 1}` | `#{1 2}` | `hash-map`, `hash-set` | Error in literals (at compile time if all keys are constants); later value in functions | `def` | `{}`, `#{}` |
| Scala 3 | None (`Map("a" -> 1)`) | None (`Set(1, 2)`) | `Map(...)`, `Set(...)` | Not verified | No | `Map()` |
| Kotlin | None | Experimental (`[1, 2]` in 2.4 typed as `Set`) | `mapOf("a" to 1)`, `setOf` | Later value; iterates in specified order | No (`const val` restricted to strings and basic types) | `mapOf()` |
| Swift | `["a": 1]` | Array literal with `Set` type annotation | `Dictionary(uniqueKeysWithValues:)` | Stops at runtime; compiler warns on duplicate keys in literals | Global `let` | `[:]`, `[]` |
| Python | `{"a": 1}` | `{1, 2}` | `dict(...)`, `set(...)` | Later value | No constant mechanism | `{}` is dict; empty set is `set()` |
| JavaScript | Object `{x: 1}` (string keys) | None | `new Map([[k, v]])`, `new Set([...])` | Later value | Only binding is constant | `new Map()` |
| Rust | None | None | `HashMap::from([(k, v)])`, `BTreeMap::from` | Keeps one and discards others (unspecified which) | Empty only (`BTreeMap::new` is const fn) | `HashMap::new()` |
| Go | `map[K]V{k: v}` | None | — | Error on duplicate constant keys | No (package `var`) | `map[K]V{}` |
| Dart | `{'a': 1}` | `{1, 2}` | `Map.fromEntries`, etc. | Error in `const` maps; warns and uses later value otherwise | Yes (`const {...}`) | `{}` is Map; empty set is `<T>{}` |
| Julia | None (`Dict("a" => 1)`) | None (`Set([...])`) | `Dict(pairs...)` | Not verified | `const` applies to binding only | `Dict()` |
| Ruby | `{"a" => 1}`, `{a: 1}` | None (`Set[1, 2]`) | `Set.new` | Later value; warns | Constant applies to binding only | `{}` |
| Perl | List assignment `(a => 1)`, anonymous hash `{...}` | None | — | Later value | — | `()` |
| Lua | Table constructor `{k = v, [e] = v}` | None | — | Unspecified (assignment order in constructors is unspecified) | `<const>` applies to binding only | `{}` |

- None of the functional languages (Haskell, Elm, OCaml, F#, Gleam, Roc) have map literals; they construct maps in a `fromList` style. Kotlin's experimental collection literals (KEEP-0416) explicitly excluded maps citing Java interoperability, `Map.Entry` boxing, and ambiguity in the constructed implementation.
- Duplicate keys are handled as static errors (Go constant keys, Dart constant maps, Clojure literals), runtime stops (Swift), or taking the later value (others; Elixir, Dart, Ruby, and Swift emit warnings).
- Only Dart's `const` allows maps as constants, and Elixir's module attributes are close to this. Go, Kotlin, Gleam, and F#'s `[<Literal>]` explicitly prohibit it, and Rust allows only empty maps.
- For ambiguity of empty `{}`, Python and Dart resolve `{}` as a map, Swift uses `[:]`, and Clojure and Elixir avoid it with distinct delimiters (`#{}`, `%{}`).

Sources

- https://downloads.haskell.org/ghc/latest/docs/users_guide/exts/overloaded_lists.html
- https://hackage-content.haskell.org/package/containers-0.8/docs/Data-Map-Strict.html
- https://github.com/elm/core/blob/master/src/Dict.elm
- https://github.com/ocaml/ocaml/blob/trunk/stdlib/map.mli
- https://fsharp.github.io/fsharp-core-docs/reference/fsharp-collections-fsharpmap-2.html
- https://fsharp.github.io/fsharp-core-docs/reference/fsharp-collections-mapmodule.html
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/literals
- https://gleam-stdlib.hexdocs.pm/gleam/dict.html
- https://tour.gleam.run/everything/
- https://www.roc-lang.org/builtins/Dict
- https://elixir.hexdocs.pm/Map.html
- https://github.com/elixir-lang/elixir/blob/main/lib/elixir/src/elixir_map.erl
- https://clojure.org/reference/reader
- https://github.com/clojure/clojure/blob/master/changes.md
- https://docs.scala-lang.org/scala3/book/collections-classes.html
- https://kotlinlang.org/api/core/kotlin-stdlib/kotlin.collections/map-of.html
- https://kotlinlang.org/docs/properties.html
- https://github.com/Kotlin/KEEP/blob/main/proposals/KEEP-0416-collection-literals.md
- https://github.com/swiftlang/swift-book/blob/main/TSPL.docc/LanguageGuide/CollectionTypes.md
- https://github.com/swiftlang/swift/blob/main/stdlib/public/core/Dictionary.swift
- https://docs.python.org/3/reference/expressions.html
- https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Object_initializer
- https://doc.rust-lang.org/std/collections/struct.BTreeMap.html
- https://go.dev/ref/spec
- https://dart.dev/language/collections
- https://dart.dev/tools/diagnostics/equal_keys_in_const_map
- https://github.com/JuliaLang/julia/blob/master/base/dict.jl
- https://docs.ruby-lang.org/en/master/Hash.html
- https://perldoc.perl.org/perldata
- https://www.lua.org/manual/5.4/manual.html

### Scope of the standard library

Used when deciding the scope and structure of the first-release standard library.

Legend: ✓ is in the language or standard library. inst is installed with the language implementation but outside the core (Ruby's bundled gems, GHC's boot packages, OCaml's `str`/`unix`, OTP used from Elixir, JDK used from Kotlin). pkg installs a separate package. ~ is partially present. platform is provided by Roc's platform (basic-cli).

| Language | Regex | JSON | CSV | Path | Directory | Date/time / timezone | HTTP client | HTTP server | Base64 / hex | SHA-256 | Process | Env vars | Stdin lines | URL | gzip |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Python | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ / ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Ruby | ✓ | ✓ | inst | ✓ | ✓ | ✓ / pkg | ✓ | pkg | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Perl | ✓ | ✓ | pkg | ✓ | ✓ | ✓ / pkg | ✓ | pkg | ✓ | ✓ | ✓ | ✓ | ✓ | pkg | ✓ |
| Go | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ / ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Deno (runtime) | ✓ | ✓ | ✗ | ✗ | ✓ | ~ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Node.js | ✓ | ✓ | pkg | ✓ | ✓ | ~ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Elixir | ✓ | ✓ | pkg | ✓ | ✓ | ✓ / pkg | inst | Not verified | ✓ | inst | ✓ | ✓ | ✓ | ✓ | inst |
| Gleam | pkg | pkg | pkg | pkg | pkg | pkg | pkg | pkg | ✓ | pkg | pkg | pkg | pkg | ✓ | pkg |
| Roc | ✗ | Not verified | ✗ | platform | platform | platform / ✗ | platform | ✗ | ~ | Not verified | platform | platform | platform | platform | ✗ |
| OCaml | inst | pkg | pkg | ✓ | ✓ | inst (no formatting) | pkg | pkg | pkg | pkg | ✓ | ✓ | ✓ | pkg | pkg |
| Haskell (base) | pkg | pkg | pkg | inst | inst | inst / pkg | pkg | pkg | pkg | pkg | inst | ✓ | ✓ | pkg | pkg |
| Lua | ~ | ✗ | ✗ | ✗ | ✗ | ~ | ✗ | ✗ | ✗ | ✗ | ✓ | ✓ | ✓ | ✗ | ✗ |
| Rust | pkg | pkg | pkg | ✓ | ✓ | pkg | pkg | pkg | pkg | pkg | ✓ | ✓ | ✓ | pkg | pkg |
| Kotlin (JVM) | ✓ | pkg | pkg | ✓ | ✓ | inst | inst | inst | ✓ | inst | inst | inst | ✓ | inst | inst |
| Julia | ✓ | pkg | pkg | ✓ | ✓ | ✓ / pkg | ✓ | pkg | ✓ | ✓ | ✓ | ✓ | ✓ | pkg | pkg |
| Nushell | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ / ✓ | ✓ | ✗ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✗ |

- Ruby moved `csv` and `base64` from default gems to bundled gems in 3.4, and removed WEBrick from the standard library in 3.0.
- Deno's `@std` is not built into the runtime; it is a set of separately versioned packages hosted on JSR.
- Gleam's standard library (`gleam_stdlib`) is itself a Hex package, and regular expressions were moved to `gleam_regexp` in v0.50.
- Julia moved `DelimitedFiles` to a separate package in v1.9.

Official positions on the scope of the standard library are as follows.

- Python PEP 206 describes its "batteries included" policy as "a rich and versatile standard library which is immediately available, without making the user download separate packages". PEP 594 removed old modules (implemented in 3.13) citing ease of installation via PyPI and maintenance cost.
- The Go FAQ states the goals of the standard library as runtime support, OS interfacing, formatted IO and networking, and support for standards such as HTTP, JSON, and XML. It states "New additions to the standard library are rare and the bar for inclusion is high.", citing maintenance cost, the Go 1 compatibility promise, and release cadence.
- The Deno std FAQ states that the reason for versioning std separately from the runtime is so it can be used on runtimes other than Deno and both can evolve independently.
- Gleam writes that because it also runs on embedded devices and browsers, it does not include features such as reading command-line arguments or environment variables in the standard library.
- Rust's standard library documentation describes itself as "minimal and battle-tested shared abstractions".

Sources

- https://docs.python.org/3/py-modindex.html
- https://peps.python.org/pep-0206/
- https://peps.python.org/pep-0594/
- https://docs.ruby-lang.org/en/master/standard_library_md.html
- https://github.com/ruby/ruby/blob/v3_4_0/NEWS.md
- https://perldoc.perl.org/modules
- https://pkg.go.dev/std
- https://go.dev/doc/faq
- https://docs.deno.com/api/deno/
- https://jsr.io/@std
- https://github.com/denoland/std/blob/main/.github/FAQ.md
- https://nodejs.org/api/index.html
- https://elixir.hexdocs.pm/api-reference.html
- https://gleam-stdlib.hexdocs.pm/
- https://tour.gleam.run/standard-library/standard-library-package/
- https://gleam.run/writing-gleam/
- https://github.com/gleam-lang/stdlib/blob/main/CHANGELOG.md
- https://www.roc-lang.org/builtins
- https://roc-lang.github.io/basic-cli/0.23.0/
- https://ocaml.org/manual/latest/stdlib.html
- https://hackage.haskell.org/package/base
- https://downloads.haskell.org/ghc/latest/docs/users_guide/9.14.1-notes.html
- https://www.lua.org/manual/5.4/contents.html
- https://doc.rust-lang.org/std/
- https://kotlinlang.org/api/core/kotlin-stdlib/
- https://docs.julialang.org/en/v1/
- https://github.com/JuliaLang/julia/blob/master/HISTORY.md
- https://www.nushell.sh/commands/

### Rust crate licenses

Used when deciding the Rust crates to use in implementing the standard library and the allowed licenses. Licenses are the Cargo.toml values registered on crates.io (latest stable versions as of 2026-09-28), and transitive dependencies were checked with `cargo tree --target all` under default features.

| Crate | License | Notable dependencies | C / assembly |
|---|---|---|---|
| `regex` | MIT OR Apache-2.0 | `aho-corasick`, `memchr` (Unlicense OR MIT) | None |
| `regex-lite` | MIT OR Apache-2.0 | None | None |
| `fancy-regex` | MIT | Same as `regex` | None |
| `serde` | MIT OR Apache-2.0 | `unicode-ident` ((MIT OR Apache-2.0) AND Unicode-3.0; proc macro) | None |
| `serde_json` | MIT OR Apache-2.0 | `serde_core`, `itoa` (MIT OR Apache-2.0), `memchr`, `zmij` (MIT) | None |
| `csv` | Unlicense OR MIT | `serde`, `ryu` (Apache-2.0 OR BSL-1.0) | None |
| `csv-core` | Unlicense OR MIT | None | None |
| `jiff` | Unlicense OR MIT | Crates by same author (Unlicense OR MIT) | None |
| `time`, `chrono`, `chrono-tz` | MIT OR Apache-2.0 | Proc macro `unicode-ident` | None |
| `base64` | MIT OR Apache-2.0 | None | None |
| `hex` | MIT OR Apache-2.0 | None (last release in 2021) | None |
| `sha2`, `md-5` | MIT OR Apache-2.0 | None | None |
| `flate2` | MIT OR Apache-2.0 | `miniz_oxide` (MIT OR Zlib OR Apache-2.0) | None by default |
| `ureq` | MIT OR Apache-2.0 | `ring` (Apache-2.0 AND ISC), `webpki-roots` (CDLA-Permissive-2.0), `subtle` (BSD-3-Clause) | Yes, via `ring` |
| `reqwest` | MIT OR Apache-2.0 | `aws-lc-sys` (AND of ISC, BSD-3-Clause, etc.), ICU4X crates (Unicode-3.0), etc.; 173 transitive dependencies | Yes, via `aws-lc-sys` |
| `hyper`, `tokio`, `mio` | MIT | None | None |
| `rustls` | Apache-2.0 OR ISC OR MIT | Default `aws-lc-rs`, `aws-lc-sys` | Yes, via default crypto implementation |
| `ring` | Apache-2.0 AND ISC | `untrusted` (ISC) | Yes (C and perlasm derived from BoringSSL) |
| `url` | MIT OR Apache-2.0 | ICU4X crates (Unicode-3.0) via `idna` | None |
| `walkdir`, `globset` | Unlicense OR MIT | None | None |
| `glob`, `tempfile`, `percent-encoding`, `unicode-normalization`, `unicode-segmentation` | MIT OR Apache-2.0 | None | None |
| `icu_*` | Unicode-3.0 | ICU4X crates (Unicode-3.0) | None |
| `getrandom`, `rand` | MIT OR Apache-2.0 | — | — |

- `webpki-roots` was MPL-2.0 from 0.2.0 (2016) and changed to CDLA-Permissive-2.0 in 0.26.9 (2025-04-27).
- `ring` has listed the SPDX expression `Apache-2.0 AND ISC` since 0.17.10-alpha1 (February 2025); previously it pointed to a custom license file.
- TLS defaults: the default crypto implementation for `rustls` 0.23 is `aws-lc-rs`. `ureq` 3 defaults to `ring` and `webpki-roots`; `reqwest` 0.13 defaults to `aws-lc-rs` and the OS verifier. Building `aws-lc-sys` requires a C toolchain, and depending on configuration also CMake or NASM.
- `cargo-deny`'s `[licenses]` check permits only SPDX identifiers listed in `allow` and rejects others. `OR` in an expression passes if any one is allowed; `AND` requires all to be allowed. Per-crate exceptions are handled via `exceptions`, and crates without SPDX expressions via `[[licenses.clarify]]`.
- Unicode-3.0 is a permissive license that requires including copyright and permission notices in copies or accompanying documentation.
- The source comments for `rand`'s `StdRng` say "non-portable" and "any future library version may replace the algorithm", indicating that its output is not portable even with a fixed seed.

Sources

- https://crates.io/crates/regex
- https://crates.io/crates/serde_json
- https://crates.io/crates/csv-core
- https://crates.io/crates/jiff
- https://crates.io/crates/base64
- https://crates.io/crates/sha2
- https://crates.io/crates/getrandom
- https://crates.io/crates/zmij
- https://crates.io/crates/webpki-roots
- https://crates.io/crates/ring
- https://embarkstudios.github.io/cargo-deny/checks/licenses/cfg.html
- https://spdx.org/licenses/Unicode-3.0.html
- https://github.com/rust-random/rand/blob/master/src/rngs/std.rs

### External function declarations

This survey was conducted to consider a proposal to write external function declarations as functions with attributes and no body. The first release did not include external functions. External functions in the current language implementation are specified in [External functions](../03-interop/03-10-external-functions.md).

| Language / mechanism | Declaration form | Keyword or attribute | Target | Handling of types and effects | Relation to permissions |
|---|---|---|---|---|---|
| Gleam | Attaches `@external(erlang, "m", "f")` to a bodyless function; can have a Gleam fallback body | Attribute | Erlang functions, JS modules | Types are trusted | None |
| PureScript | `foreign import f :: T` | Keyword | JS modules | Effectful functions declare returning `Effect`; declarations are trusted | None |
| Haskell 2010 | `foreign import ccall "h f" f :: T` | Keyword (`foreign`) | C | `IO` or pure (a pure declaration asserts it is a "true function") | None |
| OCaml | `external f : T = "c_name"` | Keyword | C stubs | Trusted | None |
| Idris 2 | `%foreign "C:fn,lib"` | Directive | C shared libraries, etc. | `PrimIO` has effects; others are trusted as pure | None |
| Koka | `extern f(x : T) : eff R { c "…"; js "…" }` | Keyword | C, C#, JS | Declared effects are trusted | None |
| Rust | `unsafe extern "C" { safe fn f(); }` | Keyword | C ABI | No effects; `unsafe extern` required since 2024 edition | None |
| Roc | Applications have no external functions | — | Platform host | All effects supplied by platform | Platform can deny or prompt |
| Flix | `import java.lang.Math` | import | JVM | Java calls always get `IO`; removed with `unsafe` | None |
| Deno | `Deno.dlopen(path, {…})` | Runtime API | C ABI | — | Requires `--allow-ffi` |
| Node.js | Native addons, WASI, FFI | Runtime API | C, C++ | — | Requires `--allow-addons`, etc. under `--permission` |
| Extism | `#[host_fn] extern "ExtismHost" { … }` | Attribute (macro) | Host functions | Calls are `unsafe` | Manifest `allowed_hosts`, `allowed_paths` (deny by default) |
| Wasmtime / WASI | `import` / `export` in WIT `world` | IDL | Host-supplied functions | — | Capability-based; accesses only granted directories |
| Elm | `port f : T -> Cmd msg` | Keyword (`port`) | Messages with JS | `Cmd` and `Sub` only | Cannot be used in packages |

- Gleam deprecated the keyword forms `external fn` and `external type` in v0.30 and removed them in v0.31. Its stated reasons for the attribute form are unifying the declaration header so per-target definitions align, writing documentation in one place, and letting the compiler infer targets. On naming, the maintainer writes "Attribute is the name for metadata attached to code in all the languages I checked".
- For `extern "Rust"`, the Rust Reference states, "The Rust ABI offers no stability guarantees."
- Rust 2024 made `unsafe extern` mandatory to indicate that ensuring the declared signature is correct is the responsibility of the author of the declaration and that mistakes can cause undefined behavior.
- The Deno documentation writes that native code runs outside Deno's security sandbox and can make direct system calls regardless of `--allow-*` flags, treating `--allow-ffi` and `--allow-run` as equivalent to granting everything when deciding whether to trust code.
- Node.js's permission model describes itself as a "seat belt" and states it does not provide security guarantees against malicious code.
- Roc's documentation states that the platform exclusively owns and manages all primitive IO operations and writes "There are no escape hatches".
- Wasmtime's documentation writes that a WASM instance can interact with the outside only through explicitly wired interfaces and cannot directly access system calls.

Sources

- https://gleam.run/documentation/externals/
- https://tour.gleam.run/advanced-features/externals/
- https://raw.githubusercontent.com/gleam-lang/gleam/v0.31.0/CHANGELOG.md
- https://gleam.run/news/v0.30-local-dependencies-and-enhanced-externals/
- https://github.com/gleam-lang/gleam/discussions/2133
- https://github.com/purescript/documentation/blob/master/guides/FFI.md
- https://www.haskell.org/onlinereport/haskell2010/haskellch8.html
- https://ocaml.org/manual/5.2/intfc.html
- https://idris2.readthedocs.io/en/latest/ffi/ffi.html
- https://koka-lang.github.io/koka/doc/book.html
- https://doc.rust-lang.org/reference/items/external-blocks.html
- https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-extern.html
- https://www.roc-lang.org/docs/main/langref/platforms/
- https://doc.flix.dev/calling-methods.html
- https://docs.deno.com/runtime/fundamentals/ffi/
- https://docs.deno.com/runtime/fundamentals/security/
- https://nodejs.org/api/permissions.html
- https://extism.org/docs/concepts/manifest
- https://docs.wasmtime.dev/security.html
- https://component-model.bytecodealliance.org/design/wit.html
- https://guide.elm-lang.org/interop/limits.html

### Separation of network operations and IO

Used when deciding to separate network operations from local IO, placing them under `Benitoite.Network` and excluding them from `IO.All`.

| Language | Type / effect for network operations | Relation to file operations | Namespace |
|---|---|---|---|
| Haskell | `IO` (`connect :: Socket -> SockAddr -> IO ()`) | Same `IO` | `Network.*` (`network` package; separate from `System.IO`) |
| Koka | `net` | Separate effect from `fsys`; `io` is an alias grouping `net`, `fsys`, `console`, etc. | `std/core` |
| Flix | `IO`; library effect `Http` | Description of `IO` includes "accessing the network"; files use `FileSystem` | `Net.Http` |
| OCaml Eio | Permission value `env#net` | Separate value from filesystem `env#fs` | `Eio.Net` |
| Unison | `{IO, Exception}` | Same `IO` | `io.clientSocket` (under `io`) |
| Idris 2 | `HasIO io => … -> io ResultCode` | Same `HasIO` | `Network.Socket` |
| Lean 4 | `IO`, `Async` | Same `IO` | `Std.Net`, `Std.Async.TCP` |
| Effekt | `Exception[IOError]` | Same form | `io/network` (alongside `io/filesystem`) |
| Scala (fs2) | Type class `Network` over `F[_]` | Type class alongside `Files` | `fs2.io.net` (alongside `fs2.io.file`) |
| PureScript | `Effect` | Same `Effect` | Node-bindings package |
| Roc (basic-cli) | Effectful function arrow `=>` | Same `=>` | `Http`, `Tcp`, `File` at same level |
| Elm | `Cmd`, `Task` | Has no file operations | `Http` |

- Flix's documentation writes: "The `IO` effect represents any action that interacts with the world outside the program. Such actions include printing to the console, creating, reading, and writing files, accessing the network, and more."
- Koka's `std/core` writes "The `:net` effect signifies a function may access the network" and defines `pub alias ioc-total = <ndet,console,net,fsys,ui,st<global>>` and `pub alias io = <exn,ioc>`.
- Haskell's base describes `IO a` as "a computation which, when performed, does some I/O before returning a value of type `a`".
- OCaml Eio's README writes "Only `env`'s network access is used, so we know this program doesn't access the filesystem".

Sources:

- https://hackage-content.haskell.org/package/network-3.2.9.0/docs/Network-Socket.html
- https://hackage-content.haskell.org/package/base-4.22.0.0/docs/System-IO.html
- https://github.com/koka-lang/koka/blob/master/lib/std/core.kk
- https://doc.flix.dev/primitive-effects.html
- https://doc.flix.dev/http.html
- https://ocaml.org/p/eio/latest/doc/Eio/Stdenv/index.html
- https://github.com/ocaml-multicore/eio
- https://github.com/unisonweb/base/issues/10
- https://github.com/idris-lang/Idris2/blob/main/libs/network/Network/Socket.idr
- https://github.com/leanprover/lean4/blob/master/src/Std/Async/TCP.lean
- https://github.com/effekt-lang/effekt/tree/main/libraries/common/io
- https://github.com/typelevel/fs2/blob/main/io/shared/src/main/scala/fs2/io/net/Network.scala
- https://github.com/roc-lang/basic-cli/tree/main/platform
- https://github.com/elm/http/blob/master/src/Http.elm

### HTTP in the standard library

Used when deciding the scope of HTTP in the standard library (an HTTP server without TLS and an HTTP client including HTTPS) and providing the HTTP server in two layers: a listener resource layer and `Http.serve`.

Legend: ✓ is in the standard library. pkg is left to external packages.

| Language | Server | Client | HTTPS client | TCP | Server style | Routing |
|---|---|---|---|---|---|---|
| Go (`net/http`) | ✓ | ✓ | ✓ | ✓ | Per-request function writes to `ResponseWriter` | ✓ (method and `{name}` patterns since 1.22) |
| Python | ✓ (`http.server`) | ✓ (`urllib.request`) | ✓ | ✓ | Per-HTTP-method methods write response | None |
| Java | ✓ (`jdk.httpserver`) | ✓ (`java.net.http` since 11) | ✓ | ✓ | Writes to `HttpExchange` | Path prefix match only |
| Dart (`dart:io`) | ✓ | ✓ | ✓ | ✓ | Iterates over request stream and writes | None |
| Erlang/OTP (`inets`) | ✓ (`httpd`) | ✓ (`httpc`) | ✓ | ✓ | Callback module | None |
| Ruby | pkg (WEBrick removed in 3.0) | ✓ (`Net::HTTP`) | ✓ | ✓ | — | — |
| Deno | ✓ (`Deno.serve`) | ✓ (`fetch`) | ✓ | ✓ | Function from request to response | None (`URLPattern`) |
| Bun | ✓ (`Bun.serve`) | ✓ (`fetch`) | ✓ | ✓ | Function from request to response | ✓ (`routes` since 1.2.3) |
| Racket | ✓ (included in main distribution) | ✓ | ✓ | ✓ | Function from request to response | None |
| Roc (basic-webserver) | platform | platform | platform | platform | Function from request to response | None |
| Julia | pkg | ✓ (`Downloads`) | ✓ | ✓ | — | — |
| Gleam / Haskell / OCaml / Rust | pkg | pkg | pkg | ✓ except Haskell | Gleam's Wisp is a function from request to response | — |

- Python's documentation writes "`http.server` is not recommended for production. It only implements basic security checks."
- Java's documentation describes `SimpleFileServer` as "intended for testing, development and debugging purposes only".
- The Ruby 3.0 release announcement states that WEBrick was removed from the standard library.
- A helper function for constructing JSON responses exists in the Web standard `Response.json` (Deno, Bun).

Sources:

- https://pkg.go.dev/net/http
- https://go.dev/blog/routing-enhancements
- https://docs.python.org/3/library/http.server.html
- https://docs.python.org/3/library/urllib.request.html
- https://docs.oracle.com/en/java/javase/21/docs/api/jdk.httpserver/com/sun/net/httpserver/package-summary.html
- https://docs.oracle.com/en/java/javase/21/docs/api/java.net.http/java/net/http/HttpClient.html
- https://api.dart.dev/stable/dart-io/HttpServer-class.html
- https://www.erlang.org/doc/apps/inets/httpd.html
- https://www.ruby-lang.org/en/news/2020/12/25/ruby-3-0-0-released/
- https://docs.deno.com/runtime/fundamentals/http_server/
- https://bun.sh/docs/api/http
- https://docs.racket-lang.org/web-server/run.html
- https://github.com/roc-lang/basic-webserver
- https://docs.julialang.org/en/v1/stdlib/Sockets/
- https://github.com/gleam-wisp/wisp

### Network permissions

Used when considering permissions for network operations. The first release tracks network operations statically with built-in effects, separating listening (`Http.Listen`) and connecting (`Http.Connect`) into distinct effects. How to specify targets and when to check them in runtime permission control are not included in the first release (TODO-324 in docs/todo).

| Runtime / mechanism | Listening and connecting | Granularity of specification | Time of check |
|---|---|---|---|
| Deno 2 | Both under a single `--allow-net` | Hostname or IP address; port optional (omitting means all ports); subdomains excluded unless explicit | Allow checked on written name; after name resolution, only deny rules are checked |
| Node.js | `--allow-net` (since v25; in development) | All or nothing | — |
| Java's `SocketPermission` (discontinued in JDK 24) | Separates `connect`, `listen`, `accept`, `resolve` | Host and port range; leading `*.` wildcard | — |
| Linux Landlock | Separates bind and connect (ABI 4, Linux 6.7) | TCP ports only (cannot specify addresses) | Kernel |
| OpenBSD `pledge` | Both under `inet` | All or nothing | Kernel |
| macOS sandbox profiles | `network-bind`, `network-inbound`, `network-outbound` | Local and remote addresses and ports | Kernel |
| wasmtime | CLI is all or nothing (`inherit-network`, etc.); embedding API separates `TcpBind`, `TcpListen`, `TcpConnect` | Embedding API uses socket addresses | Host |
| Roc (basic-webserver) | No permission mechanism | — | — |

- Deno's `Deno.serve` listens on `0.0.0.0` port 8000 by default. Roc's basic-webserver defaults to `127.0.0.1:8000` only.
- Deno's permission check source comments on post-resolution IP addresses: "Only checks deny rules — the allow check has already been performed against the original hostname."
- The macOS `sandbox-exec` manual marks the command "DEPRECATED".

Sources:

- https://github.com/denoland/docs/blob/main/runtime/reference/permissions.md
- https://github.com/denoland/deno/blob/main/runtime/permissions/lib.rs
- https://github.com/denoland/deno/blob/main/ext/net/ops.rs
- https://nodejs.org/api/cli.html#--allow-net
- https://docs.oracle.com/javase/8/docs/api/java/net/SocketPermission.html
- https://openjdk.org/jeps/486
- https://man7.org/linux/man-pages/man7/landlock.7.html
- https://man.openbsd.org/pledge.2
- https://github.com/bytecodealliance/wasmtime/blob/main/crates/cli-flags/src/lib.rs
- https://github.com/roc-lang/basic-webserver/blob/main/README.md

### HTTP and TLS crates

Used when deciding to build the HTTP server in-house on top of httparse and mio and to use ureq and rustls for the client. Licenses are the values registered on crates.io (latest versions as of 2026-09-28).

| Crate | Version | License | C / assembly | Notes |
|---|---|---|---|---|
| `hyper` | 1.11.1 | MIT | None | Always depends on `tokio` |
| `tiny_http` | 0.12.0 | MIT OR Apache-2.0 | None | Last release in 2022 |
| `httparse` | 1.10.1 | MIT OR Apache-2.0 | None | Zero dependencies and no IO |
| `mio` | 1.2.3 | MIT | None | Does not depend on `tokio` |
| `ureq` | 3.4.2 | MIT OR Apache-2.0 | Yes via `ring` under default features | Synchronous API; default features use `webpki-roots` |
| `reqwest` | 0.13.5 | MIT OR Apache-2.0 | Yes under default features | Uses `tokio` |
| `attohttpc` | 0.31.0 | MPL-2.0 | — | Copyleft license |
| `rustls` | 0.23.45 | Apache-2.0 OR ISC OR MIT | Yes via default provider (`aws-lc-rs`) | Provider is selectable |
| `ring` | 0.17.14 | Apache-2.0 AND ISC | Yes (requires C compiler) | No post-quantum key exchange |
| `aws-lc-rs` | 1.18.1 | ISC AND (Apache-2.0 OR ISC) | Yes via `aws-lc-sys` | Recommended by rustls |
| `aws-lc-sys` | 0.45.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | Yes (requires C compiler) | Bundles AWS-LC C source |
| `graviola`, `rustls-graviola` | 0.4.1, 0.4.0 | Apache-2.0 OR ISC OR MIT-0 | Assembly inside Rust only (no C compiler required) | x86_64 and aarch64 only; new crate |
| `rustls-rustcrypto` | 0.0.2-alpha | MIT OR Apache-2.0 | None | Alpha version |
| `native-tls` | 0.2.18 | MIT OR Apache-2.0 | OpenSSL on Linux | Uses OS TLS |
| `webpki-roots` | 1.0.9 | CDLA-Permissive-2.0 | None | License not on allowed list |
| `rustls-native-certs` | 0.8.4 | Apache-2.0 OR ISC OR MIT | None | Reads OS root certificates |
| `rustls-platform-verifier` | 0.7.1 | MIT OR Apache-2.0 | None | Uses OS verification; `webpki-root-certs` only on wasm32 |

- AWS-LC's LICENSE retains original licenses by provenance: BoringSSL (ISC or Apache-2.0), OpenSSL and SSLeay (Apache-2.0), Fiat Cryptography (MIT), RNG portions (BSD-3-Clause), and s2n-bignum (Apache-2.0 OR ISC OR MIT-0).
- aws-lc-rs's README writes "This library is licensed under the Apache-2.0 or the ISC License." This describes the `aws-lc-rs` crate, while `aws-lc-sys` carries the license in the table above.
- rustls's README recommends the `aws-lc-rs` provider and writes that the `ring` provider "does not support post-quantum algorithms".
- graviola's README writes "no C compiler, assembler or other tooling needed: just the Rust compiler" and "This project is very new, so exercise due caution." It requires CPU features `aes`, `ssse3`, `avx`, `avx2`, `adx`, `bmi2`, `pclmulqdq` on x86_64, and `aes`, `sha2`, `pmull`, `neon` on aarch64.
- `rustls-rustcrypto`'s README writes "USE THIS AT YOUR OWN RISK! DO NOT USE THIS IN PRODUCTION".
- `ureq`'s README writes that when using the `rustls-no-provider` feature, root certificates and a provider need to be configured on the agent.

Sources:

- https://crates.io/api/v1/crates/ (registration information for each crate)
- https://github.com/aws/aws-lc/blob/main/LICENSE
- https://github.com/aws/aws-lc-rs
- https://github.com/rustls/rustls/blob/main/README.md
- https://github.com/ctz/graviola
- https://github.com/RustCrypto/rustls-rustcrypto
- https://github.com/algesten/ureq
- https://github.com/rustls/rustls-platform-verifier/blob/main/rustls-platform-verifier/Cargo.toml
- https://github.com/briansmith/ring/blob/main/BUILDING.md

### Kinds of IO failures

Used when deciding the 9 constructors of `IOErrorKind` and `NetworkError` / `NetworkErrorKind` for representing network failures.

| Language | Representation | Number of kinds | Network failures | Handling when adding new kinds |
|---|---|---|---|---|
| Rust | Enum `std::io::ErrorKind` | Nearly 40 in stable (16 in 1.0; added 15 in 1.83, 2 in 1.85, 1 in 1.87) | ConnectionRefused, ConnectionReset, ConnectionAborted, TimedOut, AddrInUse, HostUnreachable, etc.; no kind for name-resolution failure | `#[non_exhaustive]` requires `_` in `match` outside the defining crate |
| Python | Subclasses of `OSError` (PEP 3151) | About 15 | ConnectionRefusedError, ConnectionResetError, TimeoutError, etc.; name-resolution failure is `socket.gaierror` | Caught via subclass hierarchy in `except`, so no exhaustiveness |
| Go | Sentinel values (`io/fs`) and `errors.Is` | 5 (ErrInvalid, ErrPermission, ErrExist, ErrNotExist, ErrClosed) | `Timeout()` on `net.Error`, `IsNotFound` on `DNSError` | Predicate functions, so no exhaustiveness |
| Deno | Classes in `Deno.errors` | 25 | ConnectionRefused, ConnectionReset, TimedOut, AddrInUse, etc. | Classes, so no exhaustiveness |
| Haskell | Opaque type `IOErrorType` and predicate functions | 9 predicate functions | — | Constructors are hidden, so adding kinds does not break callers |
| Node.js | `error.code` strings | Open set | ECONNREFUSED, ECONNRESET, ETIMEDOUT, ENOTFOUND, etc. | Strings, so no exhaustiveness |
| Gleam (simplifile) | Enum `FileError` | 51 per POSIX errno plus `NotUtf8`, `Unknown` | — | Has exhaustiveness checking, so adding breaks compatibility (inferred) |
| Java | Exception subclasses | 8 NIO file exceptions | ConnectException, SocketTimeoutException, UnknownHostException | Exception hierarchy, so no exhaustiveness |
| Flix | Enum `IoError.ErrorKind` | 18 | ConnectionFailed (grouped into one), Timeout, UnknownHost | Ordinary enum |
| Swift | Non-frozen enums | — | — | Requires `@unknown default` and warns on missing known constructors (Swift 5.0, SE-0192) |

- Rust's documentation writes about `ErrorKind`: "This list is intended to grow over time and it is not recommended to exhaustively match against it." `Other` is not used by the standard library; unclassified OS errors go into the hidden `Uncategorized`, and source comments state "It is not recommended to match an error against `Uncategorized`; use a wildcard match (`_`) instead."
- PEP 3151 writes about mapping all error numbers: "Trying to map all errno mnemonics, indeed, seems foolish, pointless, and would pollute the root namespace."
- Deno separates runtime permission denial (`NotCapable`) from OS denial (`PermissionDenied`).
- Every language has an "other" bucket (Rust's `Other` and `Uncategorized`, simplifile's `Unknown`, OCaml's `EUNKNOWNERR`, Flix's `Other`).

Sources:

- https://doc.rust-lang.org/std/io/enum.ErrorKind.html
- https://github.com/rust-lang/rust/blob/master/library/core/src/io/error.rs
- https://doc.rust-lang.org/reference/attributes/type_system.html
- https://peps.python.org/pep-3151/
- https://docs.python.org/3/library/exceptions.html
- https://pkg.go.dev/io/fs
- https://pkg.go.dev/net
- https://docs.deno.com/api/deno/~/Deno.errors
- https://hackage-content.haskell.org/package/base-4.22.0.0/docs/System-IO-Error.html
- https://nodejs.org/api/errors.html
- https://simplifile.hexdocs.pm/simplifile.html
- https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/nio/file/FileSystemException.html
- https://github.com/flix/flix/blob/master/main/src/library/IoError.flix
- https://github.com/swiftlang/swift-evolution/blob/main/proposals/0192-non-exhaustive-enums.md
- https://ocaml.org/manual/api/Unix.html

### Handling arithmetic failures

Used when deciding not to represent the possibility of runtime errors in types or effects.

| Language | Integers | Overflow | Division by 0 | Appearance in types / effects | Value-returning failure variants |
|---|---|---|---|---|---|
| Koka | Arbitrary precision | Does not occur | Returns 0 (`D/0 == 0`) | Does not attach `exn` to arithmetic; explicitly partial functions (such as `unjust`) carry `exn` | — |
| Flix | Fixed width | Not stated in documentation | Returns 0 | None | Only conversions return `Option` |
| Gleam | Arbitrary precision on Erlang; double-precision float on JavaScript | Does not occur on Erlang | Returns 0 (`Int` and `Float`) | None | `int.divide`, etc. return `Result` |
| Elm | Defined over 32 bit range | Depends on runtime | `//` returns 0; `modBy 0` crashes | None | — |
| Roc | Fixed width | Stops | — | None | `plus_try`, etc. return `Try`; wrapping and saturating variants also exist |
| Pony | Fixed width | Wraps | Returns 0 | Partial operators `+?`, `/?` appear in types with `?` | `addc`, etc. return tuples |
| Swift | Fixed width | Stops (trap) | Stops | None | `&+` wraps |
| Rust | Fixed width | Panics in debug, wraps in release | Panics | None | `checked_*`, `wrapping_*`, `overflowing_*`, `saturating_*` |
| Zig | Fixed width | Illegal behavior (stops under safety checks) | Illegal behavior | None | `+%` (wrapping), `+\|` (saturating) |
| Haskell | `Int` is fixed width; `Integer` is arbitrary precision | Report leaves undefined | Exception `DivideByZero` | None | — |
| OCaml | 63 bit | Wraps | Exception `Division_by_zero` | None | — |
| Lean 4 | `Nat` is arbitrary precision; fixed-width types also exist | Fixed width wraps | `Nat` returns 0 | None | — |
| Idris 2 | `Nat` | — | Functions requiring proof of nonzero divisor and `partial` functions | Proofs and totality checking | — |
| Python | Arbitrary precision | Does not occur | Exception `ZeroDivisionError` | None | — |

- Koka's documentation calls functions with no effects `total` and writes "a `total` function is truly total in the mathematical sense". Functions that can raise exceptions carry `exn`, and functions that might not terminate carry `div`.
- Rust RFC 560 describes integer overflow as "a program error (but not undefined behavior in the C sense)" and rejected distinguishing overflow behavior by type noting "Vec<u8> and Vec<u8c> are incompatible".
- Flix's documentation calls defining division by 0 as 0 "Controversial". Pony's documentation writes "might lead to silent errors".
- Gleam's documentation writes "Gleam does not have partial functions and operators in core so instead division by zero returns zero."

Whether division by literal 0 and out-of-range integer literals are reported before execution is as follows.

| Language | Division by literal 0 | Out-of-range integer literals |
|---|---|---|
| GHC (Haskell) | Not reported | Warning (`-Woverflowed-literals`) |
| OCaml | Not reported | Error |
| Scala 3 | Not reported (silent even if constant folding raises an exception) | Not verified |
| Erlang / Elixir | Warning (byproduct of constant folding: "will fail with a 'badarith' exception") | Integers are arbitrary precision |
| Elm / PureScript / Lean / Gleam / Koka | Not applicable because division by 0 is defined as 0 | — |
| Rust | Error (deny-by-default lint `unconditional_panic`) | Error (`arithmetic_overflow`) |
| Swift | Error | Error |
| Go | Error (spec: "If the divisor is a constant, it must not be zero.") | Error |
| C# | Error (CS0020) | Not verified |
| Kotlin | Warning | Error |
| Java (javac) | Warning (`-Xlint:divzero`) | Not verified |

- The Scala 3 compiler source (`ConstFold.scala`) comments on `ArithmeticException` during constant folding: "the code will crash at runtime, but that is better than the compiler itself crashing".

Sources:

- https://koka-lang.github.io/koka/doc/std_core_int.html
- https://koka-lang.github.io/koka/doc/std_core_exn.html
- https://github.com/flix/flix/blob/master/docs/DIDYOUKNOW.md
- https://gleam-stdlib.hexdocs.pm/gleam/int.html
- https://tour.gleam.run/basics/ints/
- https://raw.githubusercontent.com/elm/core/master/src/Basics.elm
- https://www.roc-lang.org/builtins/Num
- https://tutorial.ponylang.io/expressions/arithmetic.html
- https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/AdvancedOperators.md
- https://doc.rust-lang.org/reference/expressions/operator-expr.html
- https://rust-lang.github.io/rfcs/0560-integer-overflow.html
- https://ziglang.org/documentation/master/
- https://www.haskell.org/onlinereport/haskell2010/haskellch6.html
- https://ocaml.org/manual/5.3/api/Stdlib.html
- https://lean-lang.org/doc/reference/latest/Basic-Types/Natural-Numbers/
- https://raw.githubusercontent.com/idris-lang/Idris2/main/libs/base/Data/Nat.idr
- https://docs.python.org/3/library/stdtypes.html
- https://downloads.haskell.org/ghc/latest/docs/users_guide/using-warnings.html
- https://ocaml.org/manual/latest/comp.html
- https://github.com/scala/scala3/blob/main/compiler/src/dotty/tools/dotc/typer/ConstFold.scala
- https://github.com/erlang/otp/blob/master/lib/compiler/src/sys_core_fold.erl
- https://doc.rust-lang.org/rustc/lints/listing/deny-by-default.html
- https://github.com/swiftlang/swift/blob/main/include/swift/AST/DiagnosticsSIL.def
- https://go.dev/ref/spec
- https://learn.microsoft.com/en-us/dotnet/csharp/misc/cs0020
- https://docs.oracle.com/en/java/javase/21/docs/specs/man/javac.html

### Constructor qualification and namespaces

Used when deciding to qualify `Option` and `Result` constructors with the type name as well and to use a single namespace for uppercase names.

| Language | Writing Option / Result | Constructors of other types | Type and constructor namespaces | Infers constructor from expected type? |
|---|---|---|---|---|
| Rust | `Some`, `Ok` (re-exported by prelude) | `Enum::V` (qualified) | Separate (types and values) | No (RFC 3444 not adopted) |
| Swift | `.some`, `.success`, `nil` | `.case` or `Type.case` | Constructors are type members | Yes (leading `.`) |
| OCaml | `Some`, `Ok` | Unqualified (can qualify with module) | Separate | Yes (if the type does not determine it, the last defined type is chosen) |
| Haskell | `Just`, `Right` | Unqualified | Separate | No |
| F# | `Some`, `Ok` | Unqualified (`RequireQualifiedAccess` can require qualification) | Separate | Not verified |
| Elm | `Just`, `Ok` (default import) | Unqualified (can qualify with module) | Separate | No |
| Gleam | `Ok` is built-in; `Some` is imported or `option.Some` | Unqualified (can qualify with module) | Appears separate | No |
| Roc | `Ok`, `Err` (no Option) | `Red` or `Color.Red` | Unqualified names are structural tags | Yes (resolved to nominal type by expected type) |
| Scala 3 | `Some`, `Left` (package `scala`) | enum uses `Color.Red` (omittable with `import Color.*`) | Separate (types and terms) | No (proposal closed) |
| Lean 4 | `some` (exported by prelude), `Except.ok` | `T.c` | Single hierarchical namespace | Yes (leading `.`) |
| Kotlin | `Result.success(..)` (constructed via functions) | `Sealed.Sub` | ─ | Experimental (since 2.2; only when normal resolution fails) |
| Koka | `Just`, `Ok` | Unqualified | Lowercase types, uppercase constructors | Not verified |

- Rust RFC 390 motivated qualifying enum constructors with "Enums are the odd one out" and removing the convention of manually prefixing names. The prelude documentation writes about `Option` that "its variants are also exported".
- The OCaml manual warns regarding the rule that chooses the last defined type for an undetermined constructor that adding or moving type definitions or opening a module "may change surreptitiously" which constructor is chosen.
- On the Scala 3 leading `.` proposal (PR #23801), Odersky wrote "code writers will use it and most likely abuse it, whereas code readers will hate it".
- Kotlin's KEEP rejected Swift-style leading `.`, stating "Code that compiled perfectly may now have an ambiguous reading".
- The Haskell 2010 Report writes "`Int` may simultaneously be the name of a module, class, and constructor within a single scope". The OCaml manual states that namespaces are "distinguished both by the context and by the capitalization".
- The Java Language Specification 7.1 writes "A package may not contain two members of the same name, or a compile-time error results.", noting that if package `mouse` contains class `Button`, there cannot be a package named `mouse.Button`. The Rust Reference places module declarations in the same type namespace as structs, enums, etc.

Sources:

- https://doc.rust-lang.org/std/prelude/index.html
- https://doc.rust-lang.org/reference/names/namespaces.html
- https://rust-lang.github.io/rfcs/0390-enum-namespacing.html
- https://github.com/rust-lang/rfcs/pull/3444
- https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/ReferenceManual/Expressions.md
- https://ocaml.org/manual/5.3/names.html
- https://ocaml.org/manual/5.3/coreexamples.html
- https://www.haskell.org/onlinereport/haskell2010/haskellch1.html
- https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/discriminated-unions
- https://raw.githubusercontent.com/elm/core/master/README.md
- https://tour.gleam.run/data-types/results/
- https://raw.githubusercontent.com/roc-lang/roc/main/docs/langref/tag-unions.md
- https://docs.scala-lang.org/scala3/reference/enums/enums.html
- https://github.com/scala/scala3/pull/23801
- https://lean-lang.org/doc/reference/latest/Terms/Identifiers/
- https://github.com/Kotlin/KEEP/blob/main/proposals/KEEP-0379-context-sensitive-resolution.md
- https://raw.githubusercontent.com/koka-lang/koka/master/lib/std/core/types.kk
- https://docs.oracle.com/javase/specs/jls/se21/html/jls-7.html

### Mechanisms for representing target ranges of permissions in types or values

This survey was conducted to consider two proposals: representing the ranges of operation targets (paths, hosts, and ports) on the type side in runtime permission control (TODO-142 in docs/todo), and deriving the effects of external functions from the functions a WASM module imports (TODO-048 in docs/todo). Neither is included in the first release. Facts in this section were verified from primary sources on 2026-10-01.

| System | Where permissions or effects are represented | Can concrete targets be named? | Time of enforcement |
|---|---|---|---|
| Scala 3 capture checking | Types (sets of captured capabilities) and capability values | Cannot be named in types (types track which variable's capability is captured); TACIT (next section) passes paths and hosts as runtime values | Capability lifetime and purity are static; ranges are runtime |
| Effekt | Types (capabilities required by a computation from its context) and second-class capability passing | No mechanism found for naming targets | Static |
| Koka | Types (effect rows) | Cannot be named; effects such as `net` and `fsys` take no arguments, and only heap `alloc`, `read`, `write` take arguments (heap indices) | Static |
| Unison | Types (abilities); built-in `IO` is a single coarse ability | No mechanism found for naming targets | Static |
| Roc | Types distinguish only pure `->` and effectful `=>`; all primitive I/O operations belong to the platform | Cannot be named in types; can be restricted in the platform implementation | Purity is static; ranges are decided by the platform at runtime |
| Austral | Linearly typed capability values; types indicate kind only (`Path`, etc.) | Named in values (descending from root `Filesystem` into subdirectories or files; cannot ascend to parent) | Linearity is static; ranges depend on value construction |
| Pony | Permission token types (constructed stepwise from `AmbientAuth` to `NetAuth`, `TCPAuth`, `TCPConnectAuth`) and `FilePath` values | Named via `FilePath` (can only construct inside base, with permissions intersected); no type narrows hosts | Presence of tokens is static; path containment is runtime |
| E / Joe-E | Object references | Named in values (files can be handled only when holding a reference to the file or an enclosing directory) | In Joe-E, a verifier statically checks a subset excluding APIs granting ambient authority; ranges follow reference reachability |
| Capsicum (FreeBSD) | OS file descriptors and their rights | Named per descriptor (`openat` family is restricted below the passed directory) | Runtime (kernel) |
| WASI / Component Model | Imports (at link time) and handles (values) | Named via runtime configuration (wasmtime's `preopened_dir`, `socket_addr_check`) | Link time (linking fails if imports are not provided) and runtime |
| Deno (non-type reference) | Runtime flags | Named (`--allow-net=github.com,jsr.io`, `"*.example.com"`, ports may be attached to hosts, paths) | Runtime |
| Extism (non-type reference) | manifest | Named (`allowed_hosts`, `allowed_paths`) | Runtime |

- Within the surveyed scope, no language or paper was found that writes concrete paths, hosts, or ports in effect or capability types and decides their inclusion statically. Target ranges are either carried inside capability values (Austral, Pony, E/Joe-E, TACIT, WASI handles) or narrowed by runtime configuration (Deno, Extism, wasmtime, Roc platforms).
- Scala 3's capture checking tracks the set of capabilities referenced by a value in the type `T^{c1, …}`, distinguishing pure functions `A -> B` from functions `A => B` that may capture anything. Xu, Bračevac, Pham, and Odersky's "What's in the Box" (arXiv 2509.07609) states that the type soundness proof of its calculus System Capless was mechanized in Lean. Pham et al.'s "Classifying Capabilities" (arXiv 2607.24504) introduces a tree classifying capabilities by role; classification targets capability kinds, not resource locations.
- Brachthäuser, Schuster, and Ostermann's "Effects as Capabilities" (OOPSLA 2020) reads effect types as capabilities a computation requires from its context (the abstract states "In Effekt, effect types express which _capabilities_ a computation requires from its context."). Effekt tracks built-in side effects such as console output as second-class resources rather than effects.
- Koka's `io` is the alias `<exn,ioc>`.
- Roc's documentation states that because the platform owns all primitive I/O operations, the platform can provide guarantees ("There are no escape hatches..."). As an example, it cites a plugin platform that prompts the user before I/O on files outside an opened directory.
- Austral's specification states that beneath a filesystem-wide capability, one can hold capabilities for specific directories, files, or hosts. The constraint against forging capabilities out of thin air is upheld by library authors rather than the language ("The fourth restriction must be implemented manually by the programmer.").
- With `--safe`, Pony's compiler can restrict which packages can use the C FFI.
- Miller's PhD dissertation "Robust Composition" (2006) contrasts designating targets by name (`cp foo.txt bar.txt` accepts strings and thus requires whole-filesystem permission) with designating by handle (`cat < foo > bar` receives open descriptors), stating that languages that designate by reference take the latter approach, which bundles designation with the permission to use.
- Joe-E (Mettler, Wagner, Close, NDSS 2010) is a subset of Java that prohibits mutable global state and excludes APIs granting ambient authority such as `File(String)`.
- In Capsicum, entering capability mode via `cap_enter(2)` disables access to global namespaces (filesystem, PID, etc.) irreversibly. `cap_rights_limit(2)` narrows the rights of each descriptor.
- WASI's design principles state that WASI has no ambient authority, no global runtime namespaces, and no global functions at link time. Functions not taking handles can be weakened by substitution (attenuation). A Component Model world is a contract of what a component provides (exports) and requires (imports), with imported interfaces satisfied by external code.
- Wasmtime's `Linker` fails instantiation by default when an import is undefined, returning `UnknownImportError`. Missing imports can also be filled to continue, e.g., with `define_unknown_imports_as_traps` (filling with trapping functions). `WasiCtxBuilder` provides no filesystem by default, specifying granted directories with `preopened_dir` and a per-socket-address check function with `socket_addr_check`.
- No tool or runtime was found that automatically derives and displays a module's permissions or effects from its set of imports.

Sources

- https://docs.scala-lang.org/scala3/reference/experimental/cc.html
- https://docs.scala-lang.org/scala3/reference/experimental/capture-checking/classifiers.html
- https://arxiv.org/abs/2509.07609
- https://arxiv.org/abs/2607.24504
- https://pl.cs.uni-tuebingen.de/publications/brachthaeuser20effects/
- https://effekt-lang.org/docs/concepts/effect-handlers
- https://raw.githubusercontent.com/koka-lang/koka/master/lib/std/core/types.kk
- https://www.unison-lang.org/docs/fundamentals/abilities/using-abilities-pt2
- https://www.roc-lang.org/platforms
- https://austral-lang.org/spec/spec.html
- https://stdlib.ponylang.io/files-FilePath/
- https://tutorial.ponylang.io/object-capabilities/trust-boundary.html
- https://www.ndss-symposium.org/wp-content/uploads/2017/09/met.pdf
- https://man.freebsd.org/cgi/man.cgi?query=capsicum&sektion=4
- https://github.com/WebAssembly/WASI/blob/main/docs/DesignPrinciples.md
- https://component-model.bytecodealliance.org/design/worlds.html
- https://docs.wasmtime.dev/api/wasmtime/struct.Linker.html
- https://docs.wasmtime.dev/api/wasmtime_wasi/struct.WasiCtxBuilder.html
- https://extism.org/docs/concepts/manifest/
- https://docs.deno.com/runtime/reference/permissions/

### Research on permission control for AI agents

This survey was conducted to consider runtime permission control (TODO-324 in docs/todo) and restrictions on agent harnesses (TODO-127 in docs/todo). It surveys research that controls operations performed by LLM agents not through OS sandboxes, but through capabilities, effects, information-flow labels, and permission policies. Facts in this section were verified on 2026-10-01 from each paper's primary text (arXiv full text; scope read is noted per item).

| Work | Approach | Time of enforcement | Concrete targets | Human approval | Formal results |
|---|---|---|---|---|---|
| TACIT ("Tracking Capabilities for Safer Agents") | Tracks capabilities in types via Scala 3 capture checking; agents do not call tools directly and instead write code in a safe Scala subset handling capabilities | Static (capability lifetime and purity) and runtime (ranges) | Directory root, command name, hostname (no mention of ports) | One sentence says a human checks the runtime environment before launching the agent | No new theorems; relies on mechanized soundness proofs of underlying capture checking |
| PORTICO ("Lingering Authority") | Reference monitor between agent and tools; closes permissions granted per subgoal upon trusted events | Runtime | Per-path allow/deny, hosts (no mention of ports) | Human approval is one trusted event that can grant or close permissions | Defines guarantees and argues in prose; not mechanized |
| λ_A | Typed lambda calculus representing agent configurations | Does not perform permission control | None | None | Mechanizes type safety, termination, etc. in Coq (effect types left as future work) |
| Governed Execution | Formalizes in Rocq Interaction Trees that every external effect passes through a governance boundary | Capability sets static; checks runtime | None (capabilities at kind granularity) | Not described | Proved in Rocq; module count differs between abstract and body |
| APPA | Lattice of information-flow labels and tool contracts; confines taint to child branches | Runtime (checked before tool calls) | Reader sets (destinations) and per-tool contracts; no path or host syntax | Lifting strong restrictions requires adjudication by an approval component | Proves propositions and theorems in appendix; not mechanized |
| IntentCap | Builds permission leases assigning a single owner per deciding field by information source (such as user intent) and checks with a deterministic checker | Runtime (MCP gateway and OS policies via eBPF) | User-selected files, named destinations | User supplies upper bounds on permissions via structured input | No theorems |
| CaMeL | Separates two LLMs; a custom Python interpreter tracks data flow and per-value tags | Runtime (before executing tools) | Value reader sets; policies are arbitrary Python functions | Execution violating policy is expected to ask user confirmation | Formal verification left as future work |
| FIDES | Agent planner dynamically tracks confidentiality and integrity labels | Runtime | Recipient sets | Not described | Shows non-interference, etc. on paper |
| Progent | Symbolic policy language over tool names and arguments; widening decided by SMT solver and requires approval | Runtime | Argument conditions (regexes, set membership) constrain destinations and paths | Policy-widening updates require approval (configurable to auto-deny, auto-approve, human review, etc.) | Claims no permission increase without approval; not mechanized |

- TACIT (Odersky, Zhao, Xu, Bračevac, Pham. arXiv 2603.00991, ACM CAIS 2026, DOI 10.1145/3786335.3813127)
  - Agents receive capabilities in forms such as `requestFileSystem(root){ fs => … }` and cannot let them escape the block. `Classified[T].map`, accepting only pure functions, prevents leaking sensitive data. Output visible to the agent masks the contents of `Classified`, showing actual contents only on the user's terminal. Paths outside root raise an exception at runtime ("Paths outside root are rejected at runtime with a SecurityException.").
  - The implementation is an MCP server (Scala 3 compiler, REPL, and library). Because external processes lie outside the boundary and guarantees there drop to allowlist level, combining with a sandbox is recommended.
  - In evaluation, on a custom security benchmark (using AgentDojo attack techniques), security was 100% across two models in configurations marking sensitive data as `Classified`.
  - The implementation is published by an EPFL lab on GitHub at `lampepfl/TACIT` under Apache-2.0. It states that prebuilt JARs and a CLI (`tacit`) are available and can connect from MCP-capable agents (Claude Code, OpenCode, GitHub Copilot, etc.). The repository states that safe mode and capture checking are experimental features ("Safe mode is an experimental feature still under active development.", "Capture checking is experimental.") and that using Scala 3 nightly means compiler behavior can change across versions. The paper leaves a semantic soundness argument that safe mode upholds its promises as future work.
  - It evaluates path- or command-pattern permission rules as coarse-grained mechanisms unable to express context-sensitive policies ("Pattern-based permission rules (allowlists or blocklists over paths or commands) are coarse-grained and cannot capture context-sensitive policies."). It notes that sandboxes cannot control information flow within permitted operations.
- PORTICO (Santos-Grueiro. arXiv 2606.22504, 2026-06)
  - Addresses the problem of temporary permissions granted for a subgoal remaining after the subgoal finishes (lingering authority). Permission grants are issued as generation-bound opaque handles and closed on trusted events such as test success, subgoal completion, or cancellation. Closed handles disappear from the planner's next interface, and reuse is rejected before side effects occur.
  - Shell calls extract operation targets and effects from a tool table for checking, and unclassifiable commands require explicit approval or are rejected.
  - It states that revocation does not erase model memory; what changes is only the list of callable capabilities.
- λ_A (Liu. arXiv 2604.11767, 2026-04)
  - Translates agent configuration files (YAML) into a lambda calculus for checking. Effects are treated implicitly (LLM and tool calls as IO, memory as state), sketching a type-and-effect system as future work.
- Governed Execution (McCann. arXiv 2605.01032, 2026-05)
  - Represents external effects (LLM calls, HTTP requests, file operations, etc.) as 14 kinds of commands and defines a handler transformation inserting governance checks before each I/O. It shows that a program with an empty capability set can emit only observation commands. It says capability sets restrict effects statically, while governance dynamically ensures that every effect passes a check.
- APPA (Kravchenko et al., Archestra AI. arXiv 2607.24625, 2026-07)
  - In dynamic information-flow tracking, reading restricted data once permanently lowers the context label, preventing subsequent tool calls (label creep). APPA avoids this through single-call adjudication and confining taint to child branches so only checked values return to the parent.
  - Evaluation on a custom benchmark (14 scenarios, 4 models) reduced attack success rate from 31–50% in the undefended baseline to 0–7%.
- IntentCap (Zheng, Zhang, Mao. arXiv 2609.14631, 2026-09; short paper)
  - Addresses the problem that when user requests, tool results, documents, and Skill or MCP instructions all enter planning through the same channel, any source can fill deciding fields such as destinations. It lets an untrusted LLM act as a compiler proposing permission leases, while a deterministic checker verifies per-field ownership and that permissions only narrow.
  - It takes the position that capabilities must be composed at runtime from multiple sources and no programmer declares the composition statically ("no programmer exists to declare the composition statically.").
- CaMeL (Debenedetti et al. arXiv 2503.18813, 2025)
  - Separates an LLM that writes code seeing only trusted user queries from an LLM without tools that returns only structured output. A custom interpreter tracks value provenance and readers, stopping policy-violating tool calls before execution. It reports solving 77% of AgentDojo tasks under provable security, while stating that prompt injection is not completely solved.
- FIDES (Costa et al., Microsoft. arXiv 2505.23643, 2025)
  - A planner tracks confidentiality and integrity labels and compares them against per-tool and per-argument policies. Highly restricted results are hidden in variables to avoid tainting the context. It states that because policies are enforced only on tool calls, text-to-text attacks cannot be stopped.
- Progent (Shi et al. arXiv 2504.11703, 2025–2026)
  - A language for writing allow/deny rules on tool names and arguments, rejecting calls matching no rule. An LLM generates initial policies from the user's task, and runtime updates use an SMT solver to judge whether they narrow or widen permissions, requiring approval for widening.

Sources

- https://arxiv.org/html/2603.00991
- https://github.com/lampepfl/TACIT
- https://dl.acm.org/doi/10.1145/3786335.3813127
- https://arxiv.org/html/2606.22504
- https://arxiv.org/html/2604.11767
- https://arxiv.org/html/2605.01032
- https://arxiv.org/html/2607.24625v1
- https://arxiv.org/html/2609.14631v1
- https://arxiv.org/html/2503.18813
- https://arxiv.org/html/2505.23643
- https://arxiv.org/html/2504.11703
