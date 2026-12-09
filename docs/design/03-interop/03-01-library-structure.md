# Library structure

## Purpose and scope

Specifies how the standard library is built. It covers the classification of implementation methods for standard library functions, the division between prelude and modules requiring `import`, the rules obeyed by externally acting functions, the Rust crates used in the implementation and their licenses, and types and functions special-cased by the language implementation. Functions in individual modules are specified in [Standard library](03-06-stdlib.md), [IO modules](03-07-io-modules.md), [Text and data processing](03-08-text-and-data.md), and [Network modules](03-09-network.md).

## Background

The standard library is the entire set of modules distributed with the language implementation, placed under the `Benitoite` namespace. The first release has no package manager, external-function layer, or official libraries distributed separately from the standard library ([Roadmap](../00-overview/00-03-roadmap.md)). Within that scope, features needed by scripts (regular expressions, JSON, CSV, paths, time, HTTP, etc.) are provided in the standard library. Later, importing local [Packages](../06-tooling/06-09-packages.md) and [External functions](03-10-external-functions.md) whose bodies are supplied by Wasm components were added as experimental features.

## Specification

### Implementation methods

[Decision] Every standard library function is built by one of the following four methods. Which method is used is invisible to users and independent of whether the module belongs to the prelude.

| Method | Targets | Examples |
|---|---|---|
| Standard library source (written in Benitoite and embedded in the language implementation) | Functions taking functions as arguments (except task-spawning functions and `Reference.update`), standard type class implementations, and other functions writable in the language | `List.map`, `Option.map`, `Benitoite.Trait` implementations, `Http.serve` |
| In-house built-in functions (Rust) | Language core (persistent collections, basic-type operations, `Decimal`) and small features | `List`, `Map`, and `Set` operations, hexadecimal conversion, random number generator, HTTP server connection layer (parsing uses a crate) |
| Built-in functions using the Rust standard library | Functions using OS facilities | Files, directories (tree operations `File.walk` and `File.removeTree` use `rustix`), processes, environment variables, standard input, paths, reading the clock |
| Built-in functions wrapping Rust crates | Features using existing OSS implementations | Regular expressions, JSON, CSV, time formatting, Base64, SHA-256, HTTP client and TLS |

How standard library source is written is specified in "Writing standard library source" in [Standard library](03-06-stdlib.md), and how name resolution connects built-in functions with standard library source is specified in [Name resolution and module loading](../02-impl/02-04-resolver.md).

[Provisional] Functions belonging to the language core (type system, effects, collections) are built in-house, and other features use existing OSS ("Resolution criteria when goals conflict" in [Goals and design principles](../00-overview/00-01-goals.md)).

### Prelude and modules requiring `import`

[Decision] The seven sized numeric type modules `Integer8`, `Integer16`, `Integer32`, `UnsignedInteger16`, `UnsignedInteger32`, `UnsignedInteger64`, and `Float32`, as well as `Integer64`, `Float64`, `UnsignedInteger8`, and `UnsignedInteger`, are also standard modules in the prelude. Their type names and module-qualified names can be used without `import` and without `Unofficial`. The order of existing standard modules is preserved, and these are appended to the end of the list.

Public functions of `Integer64`, `Float64`, and `UnsignedInteger8` are language functions forwarding to the existing functions of `Integer`, `Float`, and `Byte`, respectively. `UnsignedInteger` likewise forwards to `UnsignedInteger64` functions. Because a type alias alone does not alias module function names, type identity and function forwarding are handled separately. Rust bodies, built-in function numbers, and type class implementations are not duplicated. Rationale: Allows sized names to be used uniformly for both types and functions while preserving existing function behavior and diagnostic names.

[Decision] The prelude contains modules used by almost every script: basic types, collections, `Option`, `Result`, and so on. Modules performing IO (under `Benitoite.IO`), modules performing network operations (under `Benitoite.Network`), standard type classes (`Benitoite.Trait`), and pure modules for text and data (`Benitoite.Path`, `Benitoite.Json`, etc.) require `import`. The full list is specified in "Namespace and prelude (first release)" in [Standard library](03-06-stdlib.md).

[Decision] In the first release, prelude modules and `Benitoite.Trait` are standard modules, while IO, network, and text-and-data modules are unofficial modules. Unofficial modules are imported under `Benitoite.Unofficial` ("Standard modules and unofficial modules (first release)" in [Standard library](03-06-stdlib.md)). This chapter refers to unofficial modules by their names without `Unofficial` (the names used for module identity, such as `Benitoite.IO.Console`).

[Decision] `Benitoite.Refinement` is also an unofficial module requiring `import`, imported as `Benitoite.Unofficial.Refinement`. The `check` declaration, `CheckError`, and `Show` reside in standard library source, while accepting type arguments, building pre-erasure plans, and runtime evaluation are handled by the language implementation. `Scope`'s `PathIn` and `PathBases` are built-in opaque types with no constructors in standard library source, while `At`'s storage types are ordinary public `data` and `record` types.

### Rules for externally acting functions

[Decision] In the first release, the only paths that act externally are the standard library's IO and network functions. These functions obey the following rules:

- All externally acting operations go through the IO executor ("IO executor" in [Runtime](../02-impl/02-09-runtime.md)). The VM searches for a language handler that handles the operation, and the IO executor receives and performs only operations not handled by any handler ("Operation dispatch" in [Runtime](../02-impl/02-09-runtime.md)).
- Each function's type carries the built-in effect of the operation it performs ([Effects](../01-spec/01-07-effects.md)).
- Built-in functions wrapping crates that act externally follow the same rules. When a crate touches OS resources directly, that call runs inside the IO executor.

`Process.pathBases` is a built-in function that issues fixed execution inputs; it neither goes through the IO executor nor is handled by language handlers. Its type retains `Process.Environment`. Obtaining path bases is kept distinct from substituting operation execution.

### Rust crates used

[Decision] The following crates are used for the standard library and checking external functions:

| Purpose | Crate | Repository | License |
|---|---|---|---|
| Checking and runtime for Wasm components | `wasmtime` | https://github.com/bytecodealliance/wasmtime | Apache-2.0 WITH LLVM-exception |
| Regular expressions | `regex` | https://github.com/rust-lang/regex | MIT OR Apache-2.0 |
| JSON | `serde_json` | https://github.com/serde-rs/json | MIT OR Apache-2.0 |
| Constructing JSON values (reader trait invoked by `serde_json`) | `serde_core` | https://github.com/serde-rs/serde | MIT OR Apache-2.0 |
| CSV | `csv-core` | https://github.com/BurntSushi/rust-csv | Unlicense OR MIT |
| Time computation and formatting | `jiff` | https://github.com/BurntSushi/jiff | Unlicense OR MIT |
| Base64 | `base64` | https://github.com/marshallpierce/rust-base64 | MIT OR Apache-2.0 |
| SHA-256 | `sha2` | https://github.com/RustCrypto/hashes | MIT OR Apache-2.0 |
| OS randomness (random seeds) | `getrandom` | https://github.com/rust-random/getrandom | MIT OR Apache-2.0 |
| Directory tree operations (`File.walk`, `File.removeTree`) | `rustix` | https://github.com/bytecodealliance/rustix | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| Display width calculation | `unicode-width` | https://github.com/unicode-rs/unicode-width/tree/v0.2.2 | MIT OR Apache-2.0 |

- `unicode-width` is specified as an ordinary direct dependency with `version = "=0.2.2"`, `default-features = false`, and `features = ["cjk"]`. The Unicode version for display width is pinned to 17.0.0 and kept distinct from the version used for `Character` classification. In default configuration it has no required dependencies and can be used in `no_std` (sources: [0.2.2 Cargo.toml](https://github.com/unicode-rs/unicode-width/blob/v0.2.2/Cargo.toml), [API docs](https://docs.rs/unicode-width/0.2.2/unicode_width/), [generated table `UNICODE_VERSION`](https://github.com/unicode-rs/unicode-width/blob/v0.2.2/src/tables.rs)). The shared core lives in `base::display_width` with no dependency on the VM, language values, `Host`, or Wasmtime. Width changes from dependency updates are recorded as compatibility changes. Rationale: Computes identical widths regardless of OS or configuration, delegating the algorithm including whole-string exceptions to foundational OSS. So that the set of pure `String` functions does not vary by configuration, embedded configurations also include this dependency in common and do not gate it behind a Cargo feature.
- `jiff` is used with its bundled time-zone data feature disabled. `jiff` 0.2.37 uses two process-wide internal global states: a cache retaining the system time zone for 5 minutes (source: `TTL` and `CACHE` in `src/tz/system/mod.rs` of `jiff` 0.2.37) and a single process-wide zoneinfo database (source: `DB` in `src/tz/db/mod.rs` of the same version). The database re-reads loaded zone data and name lists every 5 minutes (source: `DEFAULT_TTL` in `src/tz/db/zoneinfo/enabled.rs` of the same version). The language implementation uses these via `TimeZone::try_system()` in `crates/benitoite-vm/src/runtime/sched/parts.rs`. Within a single process, system time-zone changes appear in `Clock.localOffsetMinutes` with up to a 5-minute delay, and multiple runs in the test runner share this cache.
- `serde_json` is used with the `float_roundtrip` feature enabled and the `arbitrary_precision` feature disabled. JSON values are constructed directly by implementing `serde_core`'s reader trait, deciding whether a number is an integer or floating-point from the original lexical form ("Json" in [Text and data processing](03-08-text-and-data.md)). Rationale: `arbitrary_precision` passes numbers as objects with a special key, which would confuse input objects containing that same key with numbers.
- Hexadecimal conversion and the random number generator are built in-house. The random number generator's algorithm is fixed by the specification so the same seed produces the same sequence ("Random" in [IO modules](03-07-io-modules.md)).
- The following crates are used for HTTP and TLS. The HTTP server builds its connection layer in-house on top of `httparse` and `mio`. `mio` is used not only for HTTP but also for the IO executor's event loop (including elapsed-time waits for `Clock.sleep`). `rustls-graviola` is used as the TLS cryptographic provider. Rationale: Among production-grade TLS crypto implementations, `ring` and `aws-lc-rs` require a C compiler to build, whereas `graviola` can be built with the Rust compiler alone. OS root certificates are used; `webpki-roots` is not used.

  | Purpose | Crate | Repository | License |
  |---|---|---|---|
  | HTTP parsing | `httparse` | https://github.com/seanmonstar/httparse | MIT OR Apache-2.0 |
  | Event loop (accepting and reading/writing connections, elapsed-time waits) | `mio` | https://github.com/tokio-rs/mio | MIT |
  | HTTP client | `ureq` | https://github.com/algesten/ureq | MIT OR Apache-2.0 |
  | HTTP client request and response handling | `ureq-proto` | https://github.com/algesten/ureq-proto | MIT OR Apache-2.0 |
  | TLS | `rustls` | https://github.com/rustls/rustls | Apache-2.0 OR ISC OR MIT |
  | TLS cryptography | `rustls-graviola`, `graviola` | https://github.com/ctz/graviola | Apache-2.0 OR ISC OR MIT-0 |
  | Root certificate verification | `rustls-platform-verifier` | https://github.com/rustls/rustls-platform-verifier | MIT OR Apache-2.0 |

  `rustls` is pinned to `=0.23.46` with default features disabled and `std` and `tls12` enabled. `ureq` uses `=3.4.2` with `rustls-no-provider` and `platform-verifier`, and `rustls-graviola` uses `=0.4.0`. Transitive dependencies are resolved to the same versions in both the root and fuzz lockfiles: `rustls-platform-verifier` 0.7.1, `rustls-webpki` 0.103.16, and `webpki-root-certs` 1.0.10. Rationale: Incorporates fixes for four `rustls` advisories and certificate-path and root-certificate advisories (sources: [RUSTSEC-2026-0346](https://rustsec.org/advisories/RUSTSEC-2026-0346.html), [0347](https://rustsec.org/advisories/RUSTSEC-2026-0347.html), [0348](https://rustsec.org/advisories/RUSTSEC-2026-0348.html), [0349](https://rustsec.org/advisories/RUSTSEC-2026-0349.html), [0382](https://rustsec.org/advisories/RUSTSEC-2026-0382.html), [0383](https://rustsec.org/advisories/RUSTSEC-2026-0383.html), verified 2026-10-24). This update does not guarantee general certificate revocation checking.

- Wasmtime 51.0.1's `runtime` feature compiles a small C file `helpers.c` with a C compiler on supported targets; the same build script decides native signal support with `has_unix_signal_handler` (sources: `build_c_helpers` and `has_unix_signal_handler` in [Wasmtime's build.rs](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/build.rs#L102-L157)). This is treated as the only exception: the only dependency that requires a C compiler. No other dependency contains C code, and all others can be built with the Rust toolchain alone. This property holds as a result of choosing the crates in the tables above.

Wasmtime 51.0.1 enables only the `runtime`, `component-model`, `std`, and `cranelift` features, and does not load precompiled code. Both the root and fuzz lockfiles align Wasmtime internal crates to 51.0.1 and Cranelift to 0.138.1. Rationale: Incorporates 51-series fixes while preserving the existing synchronous-call architecture (source: [51.0.1 release](https://github.com/bytecodealliance/wasmtime/releases/tag/v51.0.1) and [Cranelift 0.138.1](https://docs.rs/crate/cranelift-codegen/0.138.1), verified 2026-12-07). An `Engine` is created per check and per `run` invocation. `benitoite test` passes one per-launch `ExternalSession` to each test run; the engine is created on the first external call, and each component is compiled once on its first use; `Store`, `Instance`, and the like remain separate per run ("Test execution" in [Script execution and embedding](../02-impl/02-11-embedding.md)). The following internal Wasmtime state is shared:

- Process-wide code registry `GLOBAL_CODE` (`src/runtime/module/registry.rs`), mapping compiled code locations to trap information.
- Per-thread activation record `TLS` (`src/runtime/vm/sys/std_tls.rs`).
- Process-wide page size record (`src/runtime/vm.rs`) and `Store` ID counter (`src/runtime/store/data.rs`).
- On Linux, process-wide `sigaction` handlers are registered for `SIGSEGV` and `SIGILL`, and on `x86_64` and `s390x` for `SIGFPE` as well; signals that are not Wasm traps are chained to the previous handler. `SIGBUS` registration is limited to Apple and FreeBSD and is not performed on Linux. A thread entering Wasm replaces its alternate signal stack `sigaltstack` if the existing one is disabled or smaller than 256 KiB (sources: [`foreach_handler` in signals.rs](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/runtime/vm/sys/unix/signals.rs#L72), [`trap_handler`](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/runtime/vm/sys/unix/signals.rs#L131), [`lazy_per_thread_init`](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/runtime/vm/sys/unix/signals.rs#L488)).
- On macOS, the default Mach ports path is used. One process-lifetime exception-handling thread is spawned, and a `pthread_atfork` child handler is registered; entering Wasm in a forked child panics. Each thread entering Wasm configures exception ports via `thread_set_exception_ports` and does not replace `sigaltstack` on this path. Separately, a `SIGBUS` handler detecting host fiber stack overflow is registered, chaining non-matching signals to the previous handler (sources: [defaults in config.rs](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/config.rs#L312), [`TrapHandler::new` in machports.rs](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/runtime/vm/sys/unix/machports.rs#L75), [`sigbus_handler`](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/runtime/vm/sys/unix/machports.rs#L133), [`lazy_per_thread_init`](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/runtime/vm/sys/unix/machports.rs#L496)).

Trap handling and Spectre mitigation settings remain at Wasmtime's defaults.

Source: [Wasmtime 51.0.1 source](https://github.com/bytecodealliance/wasmtime/tree/v51.0.1/crates/wasmtime/src). These are internal states of a dependency and do not add global mutable state to the language implementation's code.

### Dependency licenses

[Decision] Permitted licenses for dependency crates are MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, 0BSD, and Unicode-3.0. Unlicense is permitted only when offered as a choice alongside MIT. Copyleft licenses such as GPL, LGPL, and MPL are not permitted. Rationale: The LLVM exception relaxes Apache-2.0 conditions and is not copyleft (source: [Wasmtime license](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/LICENSE)).

- When a license not on the permitted list (such as MIT-0) appears as one option in an OR license, as in `graviola` (`Apache-2.0 OR ISC OR MIT-0`) or `rustix` (`Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`), a license from the permitted list is chosen and used.
- When adding a dependency, its license is verified with `cargo deny`, and only licenses actually required from the permitted list are added to `deny.toml`.
- Distributions bundle a file collecting copyright and license notices of dependency crates. How that file is produced is specified in [Distribution](../05-platform/05-01-distribution.md).

### Types and functions special-cased by the language implementation

[Provisional] The language implementation special-cases certain standard library types, functions, and effects within the language rules:

- Types referenced by syntax or type rules: `List` (list literals), `Option` and `Result` (`try`; [Error handling](../01-spec/01-09-errors.md); `Result` is also used when checking `main`'s return type `Result[Unit, String]`), `Pair` and `Triple`, and `Map` and `Set` (constant expressions; [Syntax](../01-spec/01-02-syntax.md)).
- Items provided by language implementation tables without declarations in source: built-in types (basic types, `List`, `Map`, `Set`, `Bytes`, `Reference`, `Lazy`, `Task`, `TaskGroup`, `IOError`, `NetworkError`, resource types, `Regex.Pattern`, `Regex.Match`, `Random.Generator`, `Scope.PathIn`, `Scope.PathBases`, `Http.RequestIn`), the operationless effect `State`, and the grouped effect `IO.All`.
- Built-in effects ([Effects](../01-spec/01-07-effects.md)) and `Assert.Check`, which the test runner handles as a handler ([User program testing](../06-tooling/06-04-test-runner.md)).
- Functions restricted in where they can be written: `TaskGroup.open` (can be written only as the expression of a `with` binding).
- Functions that can be written in constant expressions: `Map.fromList`, `Set.fromList`, `Map.empty`, and `Set.empty` ("Constants (first release)" in [Syntax](../01-spec/01-02-syntax.md)).
- Functions evaluated by the constant evaluator to detect definite arithmetic errors: `Integer.absolute`, `Integer.floorDivide`, and `Integer.floorModulo` ("Warnings" in [Type checker](../02-impl/02-05-typechecker.md)).
- Functions implemented with dedicated instructions: `Reference.update` and `Lazy.force` (because they invoke passed functions; [Runtime](../02-impl/02-09-runtime.md)).
- Resource types whose release failures are not runtime errors: `Http.Exchange` ("Release failure" in [Resource management](../01-spec/01-10-resources.md), "Server" in [Network modules](03-09-network.md)).

The language implementation matches these by which name they are in the `Benitoite` namespace rather than by spelling. Rationale: Prevents user declarations or imports sharing a prelude name from being confused with built-in types or effects. Types and functions of unofficial modules (such as `Http.Exchange`) are likewise matched by their names without `Unofficial` (`Benitoite.Network.Http.Exchange`), not by their import names.

[Provisional] Built-in types without declarations in source belong as top-level types to the following modules. Name resolution creates bindings from this mapping in the built-in type table ("Storing standard library source" in [Name resolution and module loading](../02-impl/02-04-resolver.md)).

| Type | Owning module |
|---|---|
| `Unit` | Has no module of the same name, so like `State` it is a prelude name directly under the root of the `Benitoite` namespace (`Benitoite.Unit`) |
| All other basic types, `List`, `Map`, `Set`, `Bytes`, `Reference`, `Lazy`, `Task`, `TaskGroup`, `IOError`, `NetworkError` | The prelude module of the same name (type `Integer` in `Benitoite.Integer`, type `IOError` in `Benitoite.IOError`, etc.). Name `X` refers to the type in type positions and to the module in qualified segments |
| `Scope.PathIn`, `Scope.PathBases` | `Benitoite.Scope` |
| Resource types, and opaque types of IO, network, and text-and-data modules | The module in the chapter defining that type (`Reader` and `Writer` in `Benitoite.IO.File`, `Generator` in `Benitoite.IO.Random`, `Pattern` and `Match` in `Benitoite.Regex`, `Listener` and `Exchange` in `Benitoite.Network.Http`, etc.; [IO modules](03-07-io-modules.md), [Text and data processing](03-08-text-and-data.md), [Network modules](03-09-network.md)) |

Canonical names, aliases, and display names of numeric types are mapped in an internal table separate from type definitions ("Storing standard library source" in [Name resolution and module loading](../02-impl/02-04-resolver.md)). The seven new types belong to modules of the same names, while preserving the ownership of existing `Integer`, `Float`, and `Byte` definitions. In each sized-name and alias module, the same-named type binding and standard library index point to the same type ID. For example, type `Integer64` in module `Integer64` is identical to type `Integer` in module `Integer`. One `Show` and one `Order` implementation exist per type and are not added to alias modules.

Information the language implementation needs before loading the standard library (the built-in function table) is specified in [Name resolution and module loading](../02-impl/02-04-resolver.md).
