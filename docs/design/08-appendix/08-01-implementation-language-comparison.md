# Implementation language comparison

This comparison of Rust with Go, Zig, Swift, and Haskell explains why Rust was chosen for the language implementation.

## Purpose and scope

This chapter presents the comparison criteria, facts about each language per criterion, and the rationale for choosing Rust. The implementation language was changed from Go to Rust before writing any code for the language implementation. Because no stage is planned to reconsider the implementation language for performance reasons, a comparison of what would be gained and lost by reimplementation candidates is not covered.

## Background

External facts used in this comparison carry citations where verified from primary sources. Unverified facts are marked "not verified" in the text (verification is tracked in TODO-010 in docs/todo).

The performance of the language implementation cannot be judged until measured ([Performance](../07-quality/07-02-performance.md)). Accordingly, expected execution speed is included among the comparison criteria, but is not used as a basis for selection.

## Specification

### Comparison criteria

Based on the properties of the language implementation, the comparison uses the following eight criteria.

| Criterion | Property of the language implementation |
|---|---|
| Memory reclamation | Language values (environments captured by lambdas, persistent data structures, mutable cells, and explicit laziness values) are placed on the heap. Using mutable cells can create reference cycles among values. The language implementation needs to decide how to handle cyclic values (the first release reclaims them with mark-sweep) |
| Type system | The language implementation handles many data items of predefined kinds, such as syntax trees, values, and instructions. Whether the implementation language's checking can catch omitted cases when adding a kind affects the robustness of a language implementation written by an LLM |
| Using the host standard library | Under the plan to implement in Go, a layer (go.* layer) was planned to automatically wrap Go standard library APIs from type information. This layer has been abolished |
| WASM | Running the language implementation on WASM is a possibility |
| Concurrency | The language implementation builds concurrency on top of host mechanisms |
| OS sandbox | Enforcing runtime permission control with an OS sandbox as well is under consideration (TODO-148 in docs/todo). The first release does not include this |
| Distribution | The language implementation is distributed as a single executable for multiple OSes ([Distribution](../05-platform/05-01-distribution.md)) |
| Code generation accuracy of the implementing LLM | The language implementation is written not by hand by the designer, but by an LLM |

### Comparison summary

The table below summarizes the comparison by criterion. Citations for the facts in each cell are given in "Properties of each language" below.

| Criterion | Go | Rust | Zig | Swift | Haskell (GHC) |
|---|---|---|---|---|---|
| Memory reclamation | Can be delegated to the runtime GC | No GC. `Rc` does not release cycles. Requires writing a GC in-house or relying on an external crate | The language does not manage memory. The entire GC must be written in-house | ARC. Strong reference cycles leak. The language implementation needs its own handling for cycles | Can be delegated to the runtime's generational copying GC. Cyclic values are also reclaimed |
| Type system | No sum types; `switch` does not require exhaustiveness of branches | Has enums, and `match` requires exhaustiveness | Not verified | Not verified | Has algebraic data types. Pattern exhaustiveness checking is a warning (enabled with `-W`) and can be made an error with `-Werror` |
| go.* layer (abolished) | Could be built assuming `go/types` and `go/packages` | Required redesigning the layer | Same as left | Same as left | Same as left |
| Concurrency | `go` statements and channels are built into the language | The standard library provides no asynchronous runtime executor, so one chooses Tokio or similar. The language implementation adopted an in-house single-threaded scheduler and a `mio` event loop | `async`/`await` were removed, and `std.Io` was introduced in 0.16.0 | Actors and structured concurrency are built into the language | Has lightweight threads (`forkIO`) and STM. The default runtime runs lightweight threads on a single OS thread |
| OS sandbox | The Go library for Landlock applies settings to all threads managed by the Go runtime | Because the runtime has no threads, it can be applied before creating threads (not verified) | Same as left (not verified) | Not verified | The default runtime has one OS thread. The `-threaded` runtime is said to create threads at startup (not verified); in that case, applying Landlock to all threads requires `LANDLOCK_RESTRICT_SELF_TSYNC` from ABI 8 |
| WASM targets | Not verified | `wasm32-unknown-unknown`, `wasm32-wasip1`, and `wasm32-wasip2` are Tier 2 targets including the standard library | Not verified | Not verified | Has a `wasm32-wasi` backend, but it is a technology preview and not included in official distributions |
| Distribution | Links statically by default, selecting targets with `GOOS` and `GOARCH` | musl targets link the C runtime statically by default | Bundles libc for many targets and treats cross-compilation as a first-class use case | Since Swift 6, fully statically linked executables can be built for Linux | GHC provides distributions for Alpine (musl). The procedure for building a fully statically linked executable has not been verified |
| Language version (latest as of 2026-09-26) | go1.27.1 | 1.98.1 | 0.16.0 (pre-1.0) | — (not verified) | GHC 9.14.1 (2025-12-19; verified on 2026-09-29) |
| LLM code generation accuracy benchmarks | Aider polyglot, MultiPL-E | Aider polyglot, MultiPL-E | None found | MultiPL-E | MultiPL-E (not included in Aider polyglot) |
| Execution speed | Not compared until measured | Same as left | Same as left | Same as left | Same as left |

The benchmark row indicates only whether public benchmarks include that language, not the level of generation accuracy ("Code generation accuracy of the implementing LLM" below).

### Properties of each language

Verified facts for each language are listed by criterion.

**Go** (latest stable release: go1.27.1, 2026-09-01; [Release History](https://go.dev/doc/devel/release))

- Memory reclamation: Go's standard toolchain bundles a runtime containing a GC into every application ([A Guide to the Go Garbage Collector](https://go.dev/doc/gc-guide)). The language implementation can delegate reclamation of language values to Go's GC.
- Using the host standard library: `go/types` in the standard library type-checks Go packages and can extract package declarations and type information ([go/types](https://pkg.go.dev/go/types)). `golang.org/x/tools/go/packages` loads packages ([go/packages](https://pkg.go.dev/golang.org/x/tools/go/packages)). Automatic wrapping in the go.* layer had been designed assuming these two.
- Concurrency: The `go` statement for launching goroutines and channel types are built into the language ([Language Specification](https://go.dev/ref/spec#Go_statements)).
- Distribution: The gc toolchain linker produces statically linked executables by default. The target environment is selected via `GOOS` and `GOARCH`, and cgo can be disabled with `CGO_ENABLED=0` ([Go FAQ](https://go.dev/doc/faq), [Installing Go from source](https://go.dev/doc/install/source), [cmd/cgo](https://pkg.go.dev/cmd/cgo)).
- Type system: The language specification has no sum types, and `switch` statements do not require branch exhaustiveness ([Language Specification](https://go.dev/ref/spec#Switch_statements)).
- OS sandbox: The Go library for Landlock sets "no new privileges" on all threads managed by the Go runtime when applying path restrictions ([go-landlock](https://pkg.go.dev/github.com/landlock-lsm/go-landlock/landlock)).
- Disadvantages: Targets of `goto` are restricted to labels within the same function, and jump targets cannot be treated as values ([Language Specification](https://go.dev/ref/spec#Goto_statements)). Dispatch via computed goto as used by interpreters written in C cannot be written. In addition, there is an expectation that array bounds checks, value representations via interfaces, and GC write barriers add cost to the evaluation loop, making interpreters written in Go tend to be slower than comparable language implementations written in C, though this has not been verified.

**Rust** (latest stable release: 1.98.1, 2026-09-03; [Release announcement](https://blog.rust-lang.org/2026/09/03/Rust-1.98.1/))

- Memory reclamation: Rust guarantees memory safety without using a GC ([The Rust Programming Language, Ch. 4](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)). Reference-counted `Rc` does not release cycles ([std::rc](https://doc.rust-lang.org/std/rc/index.html)). To reclaim potentially cyclic language values, the language implementation needs to write a GC in-house or use an external crate providing a GC.
- Concurrency: The standard library provides no asynchronous runtime executor; one chooses Tokio or similar ([Asynchronous Programming in Rust](https://rust-lang.github.io/async-book/part-guide/async-await.html)).
- Type system: `match` is exhaustive, and code that does not handle all cases is not valid code ([The Rust Programming Language, Ch. 6.2](https://doc.rust-lang.org/book/ch06-02-match.html)).
- WASM: `wasm32-unknown-unknown`, `wasm32-wasip1`, and `wasm32-wasip2` are Tier 2 targets including the standard library ([Platform Support](https://doc.rust-lang.org/rustc/platform-support.html)).
- Distribution: Whether the C runtime is linked statically is determined by the `crt-static` setting, and targets such as `x86_64-unknown-linux-musl` link statically by default ([The Rust Reference: Linkage](https://doc.rust-lang.org/reference/linkage.html)). `x86_64-unknown-linux-musl` is a Tier 2 target, for which the Rust project provides standard library binaries ([Platform Support](https://doc.rust-lang.org/rustc/platform-support.html)).
- Other: The WASM runtimes wasmtime and wasmer are written primarily in Rust (per repository language statistics).

**Zig** (latest release: 0.16.0, 2026-04-13; pre-1.0; [Downloads](https://ziglang.org/download/))

- Memory reclamation: Zig does not manage memory on the programmer's behalf and has no runtime. There is no default allocator; allocating functions accept an allocator as an argument ([Language Reference 0.16.0](https://ziglang.org/documentation/0.16.0/#Memory)). The language implementation needs to write the entire GC in-house.
- Concurrency: The `async` and `await` keywords were removed in 0.15.1, and `std.Io`, which passes I/O as an interface, was introduced in 0.16.0 ([0.15.1 Release Notes](https://ziglang.org/download/0.15.1/release-notes.html), [0.16.0 Release Notes](https://ziglang.org/download/0.16.0/release-notes.html)). Because it is pre-1.0, the language and standard library can still change.
- Distribution: Treats cross-compilation as a first-class use case and bundles libc for many targets ([Zig Overview](https://ziglang.org/learn/overview/)).

**Swift**

- Memory reclamation: Swift uses Automatic Reference Counting (ARC). Strong reference cycles leak, and cycles are broken with `weak` or `unowned` references ([The Swift Programming Language: ARC](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/automaticreferencecounting/)). As with Rust, reclaiming potentially cyclic language values requires handling on the language implementation's side.
- Concurrency: The language has built-in support for asynchronous and parallel processing, with actors and structured concurrency ([The Swift Programming Language: Concurrency](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/concurrency/)).
- Distribution: Since Swift 6, fully statically linked executables can be built for Linux. This SDK is built on top of musl ([Announcing Swift 6](https://www.swift.org/blog/announcing-swift-6/), [Static Linux SDK](https://www.swift.org/documentation/articles/static-linux-getting-started.html)).

**Haskell (GHC)** (latest release: GHC 9.14.1, 2025-12-19; [GHC page](https://www.haskell.org/ghc/), [Distributions](https://downloads.haskell.org/~ghc/); verified on 2026-09-29)

- Memory reclamation: The GHC runtime uses a generational copying GC across all generations by default. A concurrent mark-sweep GC (`--nonmoving-gc`) can also be chosen for the oldest generation ([GHC User's Guide: Running a compiled program](https://ghc.gitlab.haskell.org/ghc/doc/users_guide/runtime_control.html)). The language implementation can delegate reclamation of language values to GHC's GC, and cyclic values are also reclaimed. This is the same advantage as Go, avoiding the need to write a mechanism in-house to reclaim cyclic values (the first release written in Rust implemented mark-sweep in-house).
- Type system: Has algebraic data types and pattern matching. The `-Wincomplete-patterns` warning checking pattern exhaustiveness is not enabled by default and is enabled with `-W` (and `-Wall`) ([GHC User's Guide: Warnings](https://ghc.gitlab.haskell.org/ghc/doc/users_guide/using-warnings.html)). Adding the flag that turns warnings into errors (`-Werror`) can achieve an effect close to Rust's exhaustiveness checking. Lambdas and pattern bindings have a separate warning `-Wincomplete-uni-patterns` (same source).
- Concurrency: The default runtime runs on a single OS thread. Even on this default runtime, concurrency among Haskell threads is usable. Using multiple OS threads requires linking with `-threaded` ([GHC User's Guide: Options related to a particular phase](https://ghc.gitlab.haskell.org/ghc/doc/users_guide/phases.html)). Whether to replace the language implementation's in-house scheduler with GHC's lightweight threads needs to be judged together with the policy of implementing major parts of the language implementation in-house ([Goals and design principles](../00-overview/00-01-goals.md)).
- OS sandbox: Landlock's `landlock_restrict_self` restricts only the calling thread (and threads created afterward) by default. Starting with ABI version 8, the `LANDLOCK_RESTRICT_SELF_TSYNC` flag allows applying it to all threads in the process ([Linux Kernel Documentation: Landlock](https://docs.kernel.org/userspace-api/landlock.html)). Because GHC's default runtime uses a single OS thread, it is compatible with the approach where a child process restricts itself. Whether the `-threaded` runtime creates OS threads before `main` and whether that causes restriction gaps on older kernels have not been verified.
- WASM: GHC has a backend targeting `wasm32-wasi`. However, it is treated as a technology preview, is not included in official distributions, and requires a separately built GHC targeting WASM. Its runtime runs on a single thread ([GHC User's Guide: WebAssembly backend](https://ghc.gitlab.haskell.org/ghc/doc/users_guide/wasm.html)).
- Distribution: GHC 9.14.1 distributions include macOS (arm64, x86_64) and Alpine Linux (musl; x86_64 and aarch64). For x86_64 Alpine, a statically linked distribution of GHC itself is also available ([9.14.1 distributions](https://downloads.haskell.org/~ghc/9.14.1/)). The procedure for building the language implementation as a fully statically linked executable, whether that executable runs on Linux outside Alpine, and whether GHC uses a C toolchain for linking have not been verified.
- Libraries: Hackage provides an HTTP server (`warp` 3.4.16), HTTP client (`http-client-tls` 0.4.0), JSON (`aeson` 2.3.2.0), and regular expressions (`regex-tdfa` 1.3.2.6) (latest versions as of 2026-09-29). The TLS package `tls` (2.4.8) describes itself as a "Native Haskell TLS 1.2/1.3 protocol implementation" ([tls](https://hackage.haskell.org/package/tls)). On the other hand, the cryptography package `crypton` (2.1.2) contains C source (`cbits`), which does not fit the decision to avoid a C compiler for HTTP and TLS ([Standard library](../03-interop/03-06-stdlib.md)). The maintenance status and licenses of these libraries have not been verified.
- Disadvantages: There is no equivalent to computed goto, so instruction-dispatch cost can be a concern as with Go. Because lazy evaluation is the default, there is also an expectation that unevaluated values (thunks) can accumulate during the evaluation loop and require careful strictness annotations (such as `BangPatterns`) inside the language implementation, though this has not been verified. Neither has been measured.

### Code generation accuracy of the implementing LLM

No public benchmark was found that compares LLM code generation accuracy uniformly across all five languages. Aider's polyglot benchmark includes Go and Rust, and excludes Swift and Zig ([Aider polyglot](https://aider.chat/2024/12/21/polyglot.html)). MultiPL-E includes Go, Rust, and Swift, and excludes Zig ([MultiPL-E](https://github.com/nuprl/MultiPL-E)). The MultiPL-E repository has a converter to Haskell (`dataset_builder/humaneval_to_hs.py`), so it includes Haskell as well. Haskell is not among the 6 languages in Aider's polyglot benchmark (C++, Go, Java, JavaScript, Python, Rust) (verified on 2026-09-29). No material was found showing how accurately LLMs write large programs such as language implementations in Haskell compared with Rust.

Both benchmarks use short problems. They do not measure accuracy on large programs such as language implementations.

### Evaluation with Haskell included

Even when Haskell is added to the comparison, the evaluation of the four reasons for choosing Rust ("Rationale for choosing Rust as the implementation language" below) is as follows and is not expected to justify switching:

1. **Type system**: Haskell also has algebraic data types, and turning warnings into errors allows checking to catch omitted exhaustiveness cases. On this criterion it nearly matches Rust. However, because exhaustiveness checking is not enabled by default, it is weaker than Rust in that an LLM removing the flag weakens checking. Writing `-Werror` in the cabal configuration is expected to provide the same safeguard as writing lint levels in files so they cannot be relaxed ([Compiler testing strategy](../07-quality/07-03-compiler-testing.md)), though this has not been verified.
2. **WASM**: GHC's WASM backend is a technology preview and is not in official distributions. Compared with Rust's Tier 2 targets, it is harder to prepare for the possibility of running the language implementation on WASM.
3. **Memory reclamation**: Because Haskell can delegate to GC, it is more advantageous than Rust on this criterion. Reclaiming cycles created by mutable cells and the memory-management portion of value representation and runtime become unnecessary if delegated to GHC's GC. On the other hand, this also loses the learning material of implementing the language implementation's runtime (value representation and reclamation) in-house.
4. **Switching cost**: A language implementation written in Rust (`crates/benitoite`) already exists, and the fuzzing setup is also built in Rust. Switching to Haskell would mean rewriting these. Because the benchmarking tools are written in Python and Benitoite scripts, they do not depend on the implementation language.

From the perspective of the learning goal ([Goals and design principles](../00-overview/00-01-goals.md)), Haskell has a distinctive advantage. The designer learns both functional programming (type classes, monads, algebraic data types) and language implementations by reading the language implementation written by the LLM. Writing the language implementation in Haskell means reading the language implementation itself serves as reading real examples of functional programming and also as a setting to learn monads. What can be learned from a language implementation written in Rust is primarily on the language-implementation side.

The following points are either disadvantages for Haskell or have not been verified:

- Whether code written by an LLM can avoid excessive memory consumption from lazy evaluation.
- Whether an LLM can correctly write code at the scale of a language implementation in Haskell. This cannot be judged from public benchmarks.
- Execution speed. No language implementation written in Haskell has been measured.
- The point of building an in-house scheduler and IO executor on top of GHC's runtime. Using GHC's lightweight threads and IO manager would reduce implementation work, but the relationship with the policy of implementing major parts of the language implementation in-house would need to be re-decided.

Haskell is more advantageous than Rust for memory reclamation and the learning goal, and less advantageous for WASM, switching cost, and outlook on LLM generation accuracy. It is unlikely to justify switching the implementation language to Haskell.

### Rationale for choosing Rust as the implementation language

[Decision] An LLM implements the language implementation in Rust. No stage is planned to reconsider the implementation language for performance reasons; performance measurement results serve as input for deciding whether optimization is needed. The rationale is as follows:

1. **Type system**: With Rust's enums and exhaustive `match`, omitted handling when adding kinds of syntax trees, values, or instructions can be caught by the implementation language's checks. Go does not detect such omissions in the language. Because an LLM implements the language implementation, catching mistakes via the implementation language's checks is weighted heavily.
2. **WASM**: Rust treats three WASM targets as Tier 2 including the standard library, making it easy to prepare for the possibility of running the language implementation on WASM.
3. **Memory reclamation**: Within the language scope at the time Rust was chosen (a scope excluding mutable cells and explicit laziness), references among values did not form cycles, so reference counting alone could reclaim unused values. Accordingly, the advantage of delegating GC to Go was not decisive.
4. **Switching cost**: At the time Rust was chosen, no code for the language implementation existed yet, so the cost of changing the implementation language was smallest.

Ease of applying an OS sandbox was also compared, but is not treated as decisive. In Go as well, the Go library for Landlock applies settings to all threads, so the language implementation can restrict itself. Running scripts in a child process restricted by an OS sandbox does not depend on the implementation language.

On the other hand, choosing Rust loses the following:

- A GC to which reclamation of language values can be delegated. Adding mutable cells allows values to form cycles, so the language implementation has a mechanism to reclaim cycles. The first release prototyped and compared mark-sweep and improved reference counting, adopting mark-sweep ([Runtime](../02-impl/02-09-runtime.md)).
- Automatic wrapping of Go's standard library via the go.* layer. The standard library is written by hand.
