# External functions

## Purpose and scope

Specifies declarations supplying external function bodies from Wasm components, external type declarations, pre-execution matching, invocation and failures, and freeing values of external types.

## Background

Assumes attributes from [Syntax](../01-spec/01-02-syntax.md) as well as pure-function rules and "Effects of external functions" in [Effects](../01-spec/01-07-effects.md). The binary format is the WebAssembly Component Model and types are described in WIT. Roots and dependency aliases are specified in [Packages](../06-tooling/06-09-packages.md).

WIT is the language describing a component's imports and exports, and a world bundles both contracts (sources: [Component Model WIT specification](https://github.com/WebAssembly/component-model/blob/6c48079b/design/mvp/WIT.md#the-wit-text-format), [WIT Worlds](https://github.com/WebAssembly/component-model/blob/6c48079b/design/mvp/WIT.md#wit-worlds)).

The runtime is pinned to Wasmtime 51.0.1 with `default-features = false` and `runtime`, `component-model`, `std`, and `cranelift`. Adapter binaries are generated using the safe public API of `wasm-encoder` 0.263.0 and validated afterward with `Component::from_binary`. `wasm-encoder` disables default features, enabling only `std` and `component-model` without its optional `wasmparser` dependency. Estimating core instance counts of the original guest uses a separate direct dependency on `wasmparser` 0.263.0 (no default features, `std` and `component-model`). WAT parsing is used only for test guests and never in production.

In this configuration, `async`, `component-model-async`, and WASI are not enabled. Guests containing async component functions or `future`/`stream` types are rejected at validation, reporting `E1004` with the validator's reason. Exception handling follows Wasmtime's default; because in 51.0.1 the exception default tracks Cargo's `gc` feature, guests using exceptions also report `E1004` in this `gc`-free configuration (source: [Config feature defaults](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/config.rs#L2638-L2644), verified 2026-12-07).

From each crate's distributed `Cargo.toml`, Wasmtime is `Apache-2.0 WITH LLVM-exception`, `wasm-encoder` and `wasmparser` are `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`, and the encoder's required dependency `leb128fmt` 0.1.0 is `MIT OR Apache-2.0`. All lie within the permitted set in "Dependency licenses" in [Library structure](03-01-library-structure.md#dependency-licenses) (sources: [Wasmtime 51.0.1](https://docs.rs/crate/wasmtime/51.0.1/source/Cargo.toml), [wasm-encoder 0.263.0](https://docs.rs/crate/wasm-encoder/0.263.0/source/Cargo.toml), [wasmparser 0.263.0](https://docs.rs/crate/wasmparser/0.263.0/source/Cargo.toml), [leb128fmt 0.1.0](https://docs.rs/crate/leb128fmt/0.1.0/source/Cargo.toml)).

## Specification

### Declaration syntax

[Decision] `@external("wasm", "component-path", "function-name")` is attached to a bodyless top-level function. Parameters and return type are written as concrete types; type parameters, constraints, effect variables, bodies, and `end function` cannot be written. `uses State` is written if and only if an external type appears in the declaration's parameter or return types. `public` or `public(package)` and `@deprecated` can be combined with it, while `@test` and `@builtin` cannot.

```text
@external("wasm", "wasm/fuzzy.wasm", "distance")
public function distance(a: String, b: String) -> Integer
```

[Decision] The third argument is either a function name directly under the world or `exported-interface-name#function-name`. If `#` is present, splitting occurs at the last `#`, and if either side is empty, parsing reports `E0815`. Interface names require exact string equality including version. Rationale: Reports version mismatches in exports before execution so contract changes are never missed.

```text
@external("wasm", "wasm/calc.wasm", "bnt:test/api@1.2.0#add")
function add(a: Integer, b: Integer) -> Integer
```

[Decision] An external type (corresponding to a WIT resource) is declared as `@external("wasm", "path", "interface#resource") type Name`, with neither right-hand side nor type parameters. Like functions, it can carry visibility modifiers and `@deprecated`. It is excluded from 01-10 resource types and cannot be used with `with`. It satisfies no equality, key, or ordering constraints and has no default `Show` implementation; type class implementations can be written under the same rules as user types. Rationale: Manages values of opaque types via garbage collection and distinguishes them from resource types specifying cleanup of external operations.

```text
@external("wasm", "wasm/counter.wasm", "bnt:test/counter@0.1.0#cell")
public type Cell
@external("wasm", "wasm/counter.wasm", "bnt:test/counter@0.1.0#[constructor]cell")
public function newCell(start: Integer) -> Cell uses State
```

### Component paths

[Decision] The base for component paths is the root to which the declaring module belongs: the canonicalized module-loading root directory for the starting module and root modules, and the package root for dependency modules. Paths in dependency modules are restricted to under `wasm/`; if the root's `package.bnt` contains a `package` block, the same restriction applies to entry and root modules as well. Without a `package` block, the entire root is allowed even if `package.bnt` exists. This base comes from module loading and is distinct from the entry root directory used for `{root}` in scoped ranges. Rationale: Keeps allowed paths identical whether a package is checked at its own root or loaded as a dependency.

- Paths are `/`-separated relative paths ending in `.wasm`. Empty strings, leading `/`, `\`, empty segments, `.` or `..`, and segments starting with `.` are errors.
- Each segment is matched case-sensitively against directory entries. Intermediate segments must be directories and the final segment must be a file.
- The symlink-resolved path is verified to lie under the canonicalized root (and under the root's `wasm/` for packages).
- Only regular files are read, up to a 256 MiB limit.

Rationale: Ensures declarations and content hashes refer to the exact same names even on case-insensitive filesystems and prevents reading files excluded from package hashes.

### Matching

[Decision] Calls to external functions within Benitoite match declared parameter names as contracts, placing arguments evaluated in source order into declared positions before passing them externally. Matching against WIT functions uses positional types and does not require WIT parameter names to match. Benitoite's static contracts are kept distinct from external ABI matching.

[Decision] After type checking, matching runs on the shared path of `check`, `run`, and `test`. In `benitoite-core`, matching is invoked through the `ExternalChecker` trait supplied to verification-enabled checking entry points (CLI paths pass `benitoite-wasmhost`'s `WasmChecker`); default entry points without a checker report an internal error if external declarations remain after type checking. If there are no external declarations, no Wasmtime `Engine` is created. Each canonicalized path is read once and compiled once during a check. `fmt` does not perform matching.

1. Verify that the binary has component magic and version; core modules and text formats are rejected.
2. Compile with Wasmtime's `Component::from_binary` and verify that imports are empty. If imports exist, up to five import names are listed; if WASI imports exist, a build-target fix is also suggested.
3. Look up a synchronous function of the specified name directly under the world (if no `#`) or inside the exported instance whose name exactly matches the prefix (if `#` is present), using type-side `get_export` in sequence without version-compatibility fallback.
4. Match parameter count and positional types without matching parameter names. If the return type is `Unit`, the WIT function must have zero return values; otherwise it must have one return value of matching type. Record fields and sum-type cases match count, order, names, and types per "Type correspondence".

Rationale: Accepts only import-free components and checks positional types and field/case names used for value transfer before execution.

[Decision] External types are matched first against exported resources (directly under the world if no `#`, or inside the prefix interface if `#` is present), and functions are matched afterward. External types in parameters match `borrow<R>` and in return values match `own<R>`, down to being the exact same resource of the same component. If the type export is missing or not a resource, `E1012` is reported listing exported resources, and matching of functions using that type is skipped to avoid cascading diagnostics from the same root cause. Rationale: Fixes the mapping between external types and resources before matching functions.

[Decision] After expanding declared types, whether a declaration mentions an external type is checked: missing `uses State` reports `E0816` with an insertion suggestion, while any other effect or `uses` on a function without external types reports `E0812`. This check runs during the type-checking stage after expanding aliases and resolving record/sum-type fields, suggesting replacement with `uses State` when external types are present and deletion of `uses` when absent. Because external-function effect checking runs during type checking, it is reported before `E1010` and `E1012`. Rationale: Avoids dependence on declaration order or aliases and prevents caller effect errors from hiding external-declaration errors.

[Decision] When a function is not found, `E1006` is reported showing the full third argument. Note `exports` lists world-level functions and interface functions as `name#function` in export order (including resource methods and other functions). If an export exists differing only in version on the prefix, note `version` shows the actual name and notes that exact equality is required. If a `#`-free specifier names an interface, note `interface` shows the `name#function` form. Rationale: Lets authors pick valid declaration names directly from diagnostics.

[Decision] On parameter-count, parameter-type, or return-type mismatch (`E1007`–`E1009`), note `declaration` shows the expected `function name(params) -> return_type` only when every WIT type maps back unambiguously via the "Type correspondence" table. The function name is Benitoite's declared name; parameter names convert WIT names by lowercasing the leading segment and removing `-` while uppercasing the letter immediately after; reserved words become `argN` (1-based parameter position `N`), advancing `N` while colliding with other parameter names or already-chosen replacements. `list<u8>` maps to `Bytes`, 2- and 3-element `tuple` to `Pair`/`Triple`, and no return value or omitted `result` side to `Unit`. Basic sized numeric types also map back. If any type cannot be mapped back—including `record`, `variant`, `enum`, `flags`, `map`, and 1-element or 4+-element `tuple`—the note is omitted. Rationale: Avoids showing guessed type names when Benitoite type names cannot be determined.

[Decision] If an I/O failure occurs when the matching stage re-opens the base root for component paths (such as when the root or dependency directory was deleted after loading), `E1001` is reported at the component path span of declarations using that root. Rationale: Prevents external filesystem changes from being treated as internal errors.

[Decision] Checking and runtime engine settings are consolidated in `external::engine_config()`: fuel counting and epoch interruption are enabled, the Wasm stack limit is 512 KiB, Wasm backtrace capture is disabled, and WIT `map` is enabled. Signal handling and Spectre mitigation remain at Wasmtime's defaults. Matching results are stored in name resolution's `externals` table as path, exported interface name (none if directly under the world), function name, bytes, and type conversion tables; Wasmtime types are excluded from matching results.

### Type correspondence

[Decision] Declared types—after expanding type aliases and substituting concrete type arguments of records and `data` into field and constructor parameter types—are matched against the following table. Unresolved type or effect variables are not accepted.

[Decision] Parameters and results carrying refinements can also be declared. Type matching against WIT and ABI conversion operate on the underlying type structure with refinements stripped. Arguments undergo ordinary static conformance checking, and results are checked at runtime for all declared nested refinements immediately after conversion to language values; false or unevaluable predicates halt with `R0602` without returning the value to the caller. `Scope.PathBases`, `Scope.PathIn`, and `Http.RequestIn` cannot cross external boundaries even when nested.

| Benitoite | WIT |
|---|---|
| `Integer8`, `Integer16`, `Integer32` | `s8`, `s16`, `s32` |
| `Integer` (`Integer64`) | `s64` |
| `Float32` | `f32` |
| `Float` (`Float64`) | `f64` |
| `Boolean` | `bool` |
| `Character` | `char` |
| `String` | `string` |
| `Byte` (`UnsignedInteger8`) | `u8` |
| `UnsignedInteger16`, `UnsignedInteger32`, `UnsignedInteger64` (`UnsignedInteger`) | `u16`, `u32`, `u64` |
| `Bytes` | `list<u8>` |
| `List[T]` | `list<T>` |
| `Option[T]` | `option<T>` |
| `Result[T, E]` | `result<T, E>` |
| `Pair[A, B]` | `tuple<A, B>` |
| `Triple[A, B, C]` | `tuple<A, B, C>` |
| Record with concrete type arguments substituted | `record` |
| `data` with concrete type arguments substituted | `variant`; 2+ parameters form one flat `tuple` payload |
| Concrete `data` whose constructors all take no parameters | `enum`, or payloadless-only `variant` |
| Concrete single-constructor `data` with 1+ parameters | `tuple` of same count, order, and types |
| `Set[D]` (`D` is concrete `data` with 1–32 parameterless constructors) | `flags` |
| `Map[K, V]` | `map<K, V>`; keys restricted as below |
| External type | `borrow<R>` as parameter, `own<R>` as return value |
| `Unit` (function return type only) | No return value |

When one side of `Result` is `Unit`, that side is omitted in WIT: for example, `Result[Unit, String]` corresponds to `result<_, string>`, and `Result[Unit, Unit]` to bare `result`. `Unit` cannot be transferred as a parameter or inside `List`, `Option`, or tuples. Both `List[Byte]` and `Bytes` correspond to `list<u8>`, while conversion tables preserve the declared type distinction.

Standard library `Option`, `Result`, `Pair`, and `Triple` are identified by binding ID. All other records and `data` types follow the same rules for user and standard library types. Functions, `Decimal`, other `Set` types, 01-10 resource types, `Task`, and other unlisted types are errors. External types can also be transferred inside `List`, `Option`, `Result`, tuples, records, and sum types. Rationale: Accepts only types with defined transfer mappings and reports unsupported types before execution.

[Decision] Records match `record` by field count, declaration order, name, and type; `data` matches `variant` by case count, declaration order, name, payload presence, and payload type; `data` with only parameterless constructors also matches `enum` of the same count, order, and names. Type names themselves are not matched. Field and case names are compared after removing `-` from both sides and lowercasing ASCII letters (`byte-start` matches `byteStart`, `not-found` matches `NotFound`), keeping `_`. Duplicate normalized names within one `record`, `variant`, `enum`, or `flags` on either the WIT or Benitoite side are matching errors. Rationale: Uniquely determines name-based value transfer and catches swapped fields or cases.

[Decision] `@extensible` is a source-level pattern usage condition and does not relax structural matching against WIT. Annotated types match their current declaration's names, counts, order, and types under the same rules, rejecting unknown external tags. The attribute does not alter runtime constructor tags, ABI, equality, or key conditions. Rationale: Separates source exhaustiveness guarantees from external value-transfer contracts.

[Decision] Standard `Pair` and `Triple` are identified first by binding ID. Any other single-constructor `data` matches a WIT `tuple` by parameter count, order, and types without comparing constructor names, accepting 1-element and 4+-element tuples while rejecting 0-element tuples and record-to-tuple mappings. If the WIT type is `variant`, variant rules apply to single-constructor declarations as well: 0 parameters means no payload, 1 parameter means that type, 2+ parameters means a flat tuple, without omitting ordinary `Unit` arguments. Rationale: Maps a single WIT payload onto multiple language fields and reconstructs return values directly into declared constructors.

[Decision] `flags` matches item count, declaration order, and normalized names against `D`'s constructors in `Set[D]`, recording the mapping between constructor tags and WIT flag indices. Empty flag sets are permitted. Types with 0 or 33+ items report `E1010` with the reason and the 1–32 range. Adapter storage and wire format use 1 byte for 1–8 items, 2 bytes for 9–16, and 4 bytes for 17–32, with a single flat `i32` parameter. Excess high bits in return values are discarded so only declared items enter the `Set`. Rationale: Matches the flags range accepted by `wasmparser` 0.263.0's validator used by Wasmtime 51.0.1 (source: [flags validation](https://docs.rs/crate/wasmparser/0.263.0/source/src/validator/component.rs)).

[Decision] `map` keys `K` are restricted to `Boolean`, signed and unsigned integers of all widths, `Character`, and `String`. Other in-language key types (`Decimal`, `Bytes`, `Unit`, `data`, records, etc.) report `E1010` at the boundary. A map value must not contain a component handle (`own` or `borrow`), and a WIT key outside the permitted set is invalid. `wasmparser` 0.263 rejects a component containing either form during validation, so checking reports `E1004` with the validator's reason even when no function uses that type. `V` is otherwise any transferable non-recursive type. Outbound transfer passes unique pairs in key order from `Map`'s cursor. Inbound transfer validates all pairs in original order, taking later values on duplicate keys and ordering the result by key order; overwritten duplicate values are still validated and budgeted. No intermediate `List[Pair]` is allocated. Rationale: Preserves WIT key restrictions along with language `Map` last-wins semantics and key order without letting invalid values escape checking via deduplication.

[Decision] Type arguments are substituted via an environment while walking fields rather than cloning large type trees up front. Recursion is detected as a dependency cycle explicitly appearing in fields or constructor parameters of reached type declarations (with type parameters as leaves), reporting `E1010` (note `recursive`). Interiors of `List`/`Option` and declarations newly reached by substitution are checked; unused declarations are not. Finite `Box[Box[Integer]]` is accepted, while a `Nest[T]` field of shape `Nest[List[T]]` and cycles through other declarations are rejected. Type-checking whether external types are present uses the same substitution and budget, requiring `State` only when an actual field contains an external type (not for unused type arguments). Budget exhaustion halts with `E1010` on the root type. Rationale: Distinguishes finite nesting of a declaration from non-terminating declaration cycles.

[Decision] Expanding parameter and return types is bounded per type to depth 97 and 100,000 nodes, with a total of 1,000,000 expanded nodes per check. Counting the root at depth 1, every type occurrence including leaves counts as one node, and a type used in multiple fields is counted each time. Budget counting starts at expansion entry; once exceeded, expansion stops and reports `E1010` (note `budget`) on the declared root parameter or return type. Declarations after total budget exhaustion each report one `E1010` with the same note and function name (located at the first parameter type, or the function name if parameterless), without naming unexpanded types or `Unit` returns. Rationale: `wasmparser` 0.263 combines types while checking that the depth never exceeds `MAX_WASM_COMPONENT_TYPE_DEPTH` (100), adding one level for a function type, one for a component import or export, and one more for an interface (instance) function. A value type can therefore reach depth 98 in a world-level function and 97 in an interface function. The declaration limit is 97 so that checking rejects both shapes before component validation. Node count stays below `wasmparser`'s 1,000,000 type-size limit to bound checking cost and avoid full expansion on exponentially shared types (sources: [`wasmparser` 0.263.0 type limits](https://docs.rs/crate/wasmparser/0.263.0/source/src/limits.rs), [type depth and size accounting](https://docs.rs/crate/wasmparser/0.263.0/source/src/validator/types.rs)).

[Decision] Mismatches in fields, cases, `flags` items, `tuple` count/order/names/types, `map` key/value types, payload presence, or duplicate normalized names on the declaration side report `E1008`/`E1009`, indicating the first mismatch in note `reason` (and noting normalization rules for name mismatches or duplicates). Duplicate normalized names within one WIT type are rejected during component validation and report `E1004` instead. Tables constructed from WIT types and declarations display contents as `record { byte-start: s64, y: s64 }`, `variant { circle(f64), empty }`, `enum { red, blue-ish }`. Each type display for `declared` and `wit` in `E1008`/`E1009` and corresponding tables is capped at 2,000 characters, truncating excess with trailing `…`. Rationale: Lets diagnostics pinpoint the exact field or case to fix.

[Decision] Tables constructed from declarations retain Benitoite field and constructor names. Post-matching runtime conversion tables store WIT names and order, constructor tags, payload presence, matched kind (`record`, `variant`, `enum`, `flags`, `map`, `tuple`), constructor field count, and whether a payload maps to one field or splits across multiple fields. Conversion in both directions uses an explicit worklist without recursive Rust function calls. Rationale: Dynamic runtime values need WIT names, and value nesting never grows the language implementation's stack.

When a declared return type cannot be mapped across the external-function boundary, E1010 points to the whole return type annotation, including the brackets of any scope arguments.

For nested types, except on budget exhaustion, `E1010` wording names the non-transferable inner type—for example, `Decimal` in `Option[List[Decimal]]`. User types sharing the spelling of standard library `Option`, `Result`, `Pair`, or `Triple` are annotated with their declaring file to distinguish them from standard library types. The `user_type` note on `E1008`/`E1009` checks only the outermost declared type without descending inward, and is omitted on budget exhaustion.

Records with concrete type arguments and finite nesting are declared as follows:

```text
record Box[T]
  value: T
end record
@external("wasm", "generic.wasm", "box")
function box(v: Box[Integer]) -> Box[Integer]
@external("wasm", "generic.wasm", "nested")
function nested(v: Box[Box[Integer]]) -> Box[Box[Integer]]
```

`flags` are declared as a `Set` of parameterless constructors:

```text
data D1
  F1
end data
@external("wasm", "flags.wasm", "f1")
function f1(v: Set[D1]) -> Pair[Set[D1], Integer]
```

`map` writes concrete key and value types in `Map`:

```text
@external("wasm", "maps.wasm", "result")
function result(v: Map[String, Integer]) -> Map[String, Integer]
```

A 4-element `tuple` is represented with a single-constructor `data`:

```text
data Four
  Item(Integer, Integer, Integer, Integer)
end data
@external("wasm", "tuples.wasm", "tuple4")
function tuple4(v: Four) -> Four
```

A multi-argument `variant` writes each field type on the constructor:

```text
data Two
  Value(Integer, Integer)
  Empty
end data
@external("wasm", "variants.wasm", "fields")
function two(v: Two) -> Two
```

The declarations and input examples in this chapter correspond to the following golden test cases, which use the exact same paths, export names, declarations, and inputs to verify results and exit status through the CLI's real external-function entry point. Because `spec_examples` does not read this chapter, it is not a substitute for these tests.

| Example and input | Result | Case |
|---|---|---|
| World-level: `distance(a: "kitten", b: "sitting")` | `3` | `external/wit-docs-declarations` |
| Interface: `add(a: 20, b: 22)` | `42` | Same as above |
| Resource: reading `newCell(10)` via `[method]cell.get` | `10` | Same as above |
| Type arguments: `box(Box(value: 35))`, `value` of `nested(Box(value: Box(value: -7)))` | `42`, inner `0` | `external/wit-docs-values` |
| `flags`: `f1(Set.fromList([D1.F1]))`, `f1(Set.empty())` | Both return only `F1`; input bit values `1`, `0` | Same as above |
| `map`: `result(Map.empty())` | `[Pair("a", 2), Pair("z", 3)]`; duplicates keep later value | Same as above |
| `tuple`: `tuple4(Four.Item(1, 2, 3, 4))` | `Four.Item(12, 14, 16, 18)` | Same as above |
| `variant`: `two(Two.Value(3, 7))` | `Two.Value(14, 29)` | Same as above |

Cases live in [wit-docs-declarations](../../../crates/benitoite-cli/testdata/external/wit-docs-declarations/main.bnt) and [wit-docs-values](../../../crates/benitoite-cli/testdata/external/wit-docs-values/main.bnt). Guests are copies of existing test components—[Fuzzy component](../../../crates/benitoite-cli/testdata/packages/libraries.files/fuzzy/README.md) plus `interface`, `resource`, `wit-generic-values`, `wit-flags-boundaries`, `wit-map-values`, `wit-tuple-values`, and `wit-variant-fields`—placed at the example paths. All except Fuzzy keep handwritten WAT alongside their binaries. Run both with `BENITOITE_GOLDEN_FILTER=wit-docs cargo test -p benitoite-cli --test golden`.

### Build example

Import-free Rust components are written with `wit-bindgen`, built for `wasm32-unknown-unknown`, and wrapped. `wasm32-wasip2` adds WASI imports and can fail the empty-imports requirement.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/fuzzy.wasm -o ../wasm/fuzzy.wasm
wasm-tools component wit ../wasm/fuzzy.wasm
```

Sources: [`wit-bindgen` Rust example](https://github.com/bytecodealliance/wit-bindgen/tree/v0.62.0/crates/guest-rust) and [`wasm-tools` `component` command](https://github.com/bytecodealliance/wasm-tools/tree/v1.261.0/src/bin/wasm-tools/component). Test Fuzzy ships a component built with Rust 1.98.1, `wit-bindgen` 0.62.0, and `wasm-tools` 1.261.0 alongside its source and instructions. Verification packages Hash, Regex, and Json also include their sources and rebuild instructions; each package's README ([Hash WASM verification package](../../../crates/benitoite-cli/testdata/packages/libraries.files/wasm-hash/README.md), [Regex WASM verification package](../../../crates/benitoite-cli/testdata/packages/libraries.files/wasm-regex/README.md), [Json WASM verification package](../../../crates/benitoite-cli/testdata/packages/libraries.files/wasm-json/README.md)) sets `CARGO_TARGET_DIR` to the root's `target/wasm-guests` and remaps host paths with `--remap-path-prefix` in `RUSTFLAGS`.

### Execution

[Decision] External functions go through the same entry point whether called directly or passed as function values. Arguments and return values are converted per the "Type correspondence" table, and functions that do not pass external types recreate component state on every call. Returned `String` and `Bytes` check the 2^30-byte limit and `List` checks the 2^24-element limit before constructing language values; strings pass through a UTF-8 validating API. Rationale: Ensures results for the same arguments never depend on prior call state and preserves language value invariants.

[Decision] Functions passing external types execute on one stateful instance per run and per component. When an external-type value is garbage-collected, its ID is enqueued in the deferred destruction queue and dropped before the next entry into that instance. Because drop timing depends on GC timing, results of methods reading shared state and resource usage can vary with collection timing. No explicit free function is provided. Because freeing awaits GC, while many non-external values remain live, creating and discarding external-type values can hit the stateful instance's linear memory limit (default 64 MiB). Destructor traps, fuel exhaustion, or interruption in the deferred destruction queue are reported as failures of the next call, showing the dropped type in the trap's export name such as `[resource-drop]cell`. Functions whose types contain no external types (including `[static]`) run on per-call instances and cannot observe stateful-instance state. State is discarded at run end, interruption, or call failure. The reference interpreter does not handle this route and is excluded from differential testing. Rationale: Allows external-type values to persist across calls while reusing guest storage of collected values.

[Decision] For interface functions, the exact interface name fixed during matching is looked up with `Component::get_export_index`, and the function name's index is looked up under that parent index (without a parent for world-level functions). Indices are obtained per call from the runtime-compiled component and passed to `get_func` on the instance created from that component. Because `get_export_index` tries exact matches first, names verified for exact equality at matching always resolve to the same export (sources: Wasmtime 51.0.1 [NameMap::get](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/environ/src/component/names.rs) and [Component::get_export_index](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/wasmtime/src/runtime/component/component.rs)). Rationale: Indices belong to the compiled component, so indices from a separate component compiled during checking are not reused.

[Decision] Per-call fuel defaults to 10^10, and total linear memory per call defaults to 64 MiB (lifetime total for a stateful instance). Limits can be changed with `--wasm-memory`, `--wasm-fuel`, and `--wasm-transfer` on `run` and `test`. Sizes are integers in bytes or with `KiB`/`MiB`/`GiB`: linear memory and value-transfer budget are between 1 MiB and 4 GiB inclusive, and fuel is an integer from 1 to 2^64−1 inclusive; out-of-range values are rejected before execution as usage errors. Core instances, memories, and tables are each limited to 16, and each table to 10,000 elements. Fuel bounds computation rather than wall-clock time. Rationale: Lets executing users configure limits while keeping default fuel at roughly 18.2× the 549,697,585 consumed by test Fuzzy computing distance between two 3,000-character strings.

[Decision] Call routes are chosen at matching time in the following order; failed calls are never retried on another route:

1. If an actual field of any parameter or return type contains an external type, use the stateful dynamic route (`stateful` in stats); new numeric types, `map`, and tuples are also passed via `Val` on the same `Store`.
2. Without external types, if within the existing typed invocation scope, use the typed fast path (`typed`).
3. Remaining supported non-recursive values use the type-generated adapter route (`adapter`), including functions with no return value.
4. If estimated adapter code size, memory32 layout, or core instance count exceeds limits, fall back to the dynamic route (`dynamic`) before calling. Unsupported language types remain static errors.

Rationale: Preserves the existing typed fast path, handles new type combinations with one shared generator, and never repeats a failed external operation.

The typed fast path handles 0–3 arguments and one return value where `Integer`, `Float`, `String`, `Bytes`, `List[Byte]`, `List[Integer]`, or `List[Float]` appear directly, except at most 2 arguments when any argument is `List[Integer]` or `List[Float]`. Three-argument functions containing numeric lists and values nested in records or `Option` go to the adapter. Existing aliases denote the same type and do not change routes. Rust instantiations for `Bytes` and `List[Byte]` are shared, converting return values back to the declared type. Rationale: Keeps the existing 642 instantiations from growing and curbs executable size growth.

[Decision] Adapter composition is per-function, keyed by original bytes, interface and function export names, WIT shape, language construction-cost counting mode, and wire format version; only declarations with identical keys share one composition. The original component is nested once inside an outer wrapper containing only that function's conversion code and adapter memory, so adding declarations of other functions never changes its core instance count or generation-limit verdict. Constructor tag numbers stay in each declaration's conversion table and are excluded from the sharing key. `Bytes` vs. `List[Byte]` and `One(Pair[A, B])` vs. `Two(A, B)` have different construction costs despite identical WIT shapes and therefore produce distinct compositions, whereas declarations differing only in tag numbers can share. Rationale: Composing all functions together would let adding one declaration push another function over the core instance limit.

[Decision] Compiled `Component` tables for original sources and adapters are stored separately alongside the `Engine` in the single `ExternalSession` owned by one `test` launch. Ordinary tests, multiple entry points, and `test --doc` tests/examples share that owner, while a lone `run` invocation creates its own owner. The `Engine`, tables, and watchdog are lazily initialized on the first external call. Tables are partitioned per `Engine` owner and keyed by SHA-256 and exact original bytes; adapters additionally verify generated bytes and the existing `ComponentKey` (including ABI, types, function, construction rules, and version). Display paths and per-entry array indices are never sufficient keys, and failed compilations are never cached as compiled `Component`s. Rationale: Reuses preparation for identical inputs while preventing confusion from differing per-entry indices or paths.

No compiled code is passed from checking to execution, and neither persistent caches nor `deserialize` are used. Adapter calls create a fresh `Store` and instance each time and drop them after converting the result to a language value; because the adapter allocator never frees, instances are never reused across calls. Adapters target only import-free original guests, connecting only the internal reporting function `adapter-fail: (u32, u64, u64) -> ()` on the outside without exposing user-specified host function hooks.

[Decision] The generated adapter portion (excluding the original binary) is limited to 16 MiB, checking remaining capacity before writes. If the generation limit or memory32 representation limit is hit, partial output is discarded and that function falls back to the dynamic route. Core instance counts of the original guest are estimated conservatively without running `start`; if adding the three adapter instances (memory, conversion, fusion) exceeds 16, it also falls back to dynamic. `fallback_reasons` in stats records `generation_limit`, `memory32_layout`, and `core_instance_limit`, respectively. Adapter preparation applies a separate per-declaration type-walk budget of 4,000,000, reporting `E1010` at the export span if exceeded. Generated-code validation failures or ABI rule inconsistencies are reported as internal errors. Rationale: Distinguishes pre-execution resource-estimate fallbacks from generator bugs.

[Decision] The adapter's host call signature is fixed to `TypedFunc<(&[u8],), (Vec<u8>,)>`. Internal wire format version 1 starts with a 32-byte little-endian header (`BNTW` 4 bytes, version `u32`, total length `u32`, root count `u32`, transfer limit `u64`, construction limit `u64`), followed by the fixed parts of roots (argument roots in positional order; 0 or 1 return root). Fixed parts use Canonical ABI memory32 layout; `string`, `list`, and `map` references hold relative offset `u32` and length `u32` (`map` points to a sequence of key-value tuples). Padding and unselected regions are zeroed, and dynamic referents are packed depth-first in declaration order. Full fixed parts of `list`/`map` are reserved first, and empty references use offset 0.

Fixed-part scalars occupy their widths: `bool` is 1 byte, `char` is a Unicode scalar value `u32`, `record`/`tuple` lay out aligned fields in declaration order, `enum` uses a discriminant sized to case count, and `variant`/`option`/`result` use a discriminant plus selected payload. In flat ABI form, `s`/`u8`, `16`, `32`, `bool`, `char`, `enum`, and `flags` are `i32`; `s`/`u64` are `i64`; `f32`/`f64` keep their types; `string`/`list`/`map` are two `i32`s; and `record`/`tuple` concatenate child sequences. `variant` starts with its discriminant and joins each case's flat sequence position-wise: identical types keep that type, `i32` + `f32` joins to `i32`, and any other width/kind mix joins to `i64`, reinterpreting bits without numeric conversion. Rationale: Avoids numeric conversions that would alter integer or NaN bits (sources: [Wasmtime 51.0.1 ABI layout](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/environ/src/component/types.rs) and [flat type joining](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/environ/src/component/types_builder.rs)).

[Decision] Each run gets fresh `Store`, `Instance`, external handles, deferred destruction queue, and run ID. A stateful `Store` is retained within the same run and never passed to another test. Fuel and transfer budgets reset per call, while memory accounting persists over the `Store`'s lifetime. All routes, including adapters, apply the same per-`Store` cap to allocated component-handle slots and active lends from owned handles. See [Executing external functions](../02-impl/02-09-runtime.md#executing-external-functions) for accounting across calls and reuse of freed slots. A single interrupt watchdog is spawned for the CLI-wide `SIGINT`/`SIGTERM` flag, advancing the shared `Engine`'s epoch; each `Store` sets a deadline, and no further tests start after interruption. Dropping the last owner unparks and joins the watchdog. Individual timeouts and concurrent execution are not introduced. Rationale: Preserves global interruption while keeping per-run limits and state off the shared `Engine`.

The authoritative definition of the wire format is `external/adapter/wire.rs`. Decoding checks version, magic, total length, root count, and both budgets against host-specified values, verifying alignment and next unused offset. Sharing, overlap, backward references, out-of-bounds offsets, trailing garbage, addition overflow, and non-zero padding or unselected regions are rejected; language values are constructed only after full validation. Adapters use memory32, synchronous calls, and UTF-8; more than 16 flat arguments pass one pointer to an argument record, and more than 1 lowered result appends a caller-allocated result-area pointer as the final argument. Indirect result directions for lift and lower are generated separately. Original-guest UTF-16 or other encodings and `post-return` are left to the Component Model; the original function is called once, moving its result into adapter memory before repacking. Outer `TypedFunc::call` also runs `post-return`, so it is not called again. Rationale: Separates original-guest pointers from host-side relative offsets and preserves results after guest cleanup.

[Decision] The value-transfer budget defaults to 256 MiB each for arguments and return values, counting the following per route:

| Route | Transfer amount |
|---|---|
| Adapter | Total length of the wire byte buffer including header, roots, padding, and referents; even if the CLI limit is higher, it needs to fit in a `u32` total length |
| Typed | 1 per byte for `Bytes` and `List[Byte]`, 8 per element for `List[Integer]` and `List[Float]`; UTF-8 byte count for argument `string`, guest-encoded byte count for returned `string`; 0 for scalars |
| Dynamic and stateful dynamic | `size_of::<Val>()` (48 bytes on supported platforms) per `list`/`tuple` element and present `Option`/`Result` payload, counting each byte of `Bytes` as a `Val`; for `record`, each field's `Val` plus WIT field name; for `variant`, case name plus present payload `Val`; for `enum`, case name; for `map`, key and value `Val` for every pair; for `flags`, UTF-8 byte count of selected item names; plus child costs; UTF-8 for argument `string`, guest-encoded byte count for returned `string`, 0 for external types |

The value-transfer budget also applies to strings copied between nested components inside a user component. Each crossing of a nested component boundary, in each direction, keeps the copied strings within the configured value-transfer budget, with the count starting anew at that crossing. The charge is computed, before the copy, from the source string's length in code units, multiplied by 1 or 2 bytes according to the source and destination encodings; for a copy within one encoding it equals the source string's byte length. It is not a budget shared by the whole external call, and it is not shared with the external call's own argument and result accounting. A crossing whose copied strings exceed the budget traps and is reported as `R0905` (source: [FACT trampoline](https://github.com/bytecodealliance/wasmtime/blob/v51.0.1/crates/environ/src/fact/trampoline.rs)).

Rationale: Because typed and adapter routes avoid dynamic `Val` expansion, the amount hitting the limit for the same value depends on function contract and route. The default budget is unchanged, so the dynamic route now fits fewer elements of values containing many `Val`s than when `Val` was 40 bytes. Storage of dynamic `flags` name lists themselves is not treated as bounded by this logical budget.

[Decision] Separate from transfer budget, adapters enforce a language-value construction budget on arguments and results alike, capped at the same `--wasm-transfer` value. Each value occurrence counts as 16 bytes, plus content byte lengths of `String` and `Bytes`. Constructors and each of their fields, `list` elements, keys and values of every `map` pair, and selected `flags` items count as occurrences; individual `u8` bytes of `Bytes` do not, while elements of `List[Byte]` do. `Map` and `Set` themselves count as one value. Root records, `map` pairs, and ABI-only tuples bundling multi-argument payloads are not counted as occurrences. Zero-sized ABI elements and `map` values overwritten by duplicates are still counted. Adapters check before adding, and the host checks before allocating values. Rationale: Prevents small wire buffers from constructing huge numbers of language values, charging cost proportional to actually constructed constructors.

Construction cost is a logical measure, not a process-wide memory cap covering heap nodes, allocators, or conversion scratch buffers. The 2^30-byte `String`/`Bytes` and 2^24-element `List` limits are checked before allocation on all routes, without introducing a new language-wide element-count limit on `Map`/`Set`. Adapter linear memory, core instances, and tables count toward existing `Store` limits, and generated traversal shares fuel and epoch interruption with the original guest; defaults are not raised automatically. Because adapters hold multiple copies, they can require roughly 3–4× the transfer size in memory, so values passing on legacy routes can hit the 64 MiB default limit; out-of-memory diagnostics note that adapter memory is included.

[Decision] Argument budget checks and conversion (borrowing strings/`Bytes` on the typed fast path, converting lists into typed vectors) run before lazy runtime compilation, `Store` creation, instantiation, and deferred destruction queue draining, while return values are bounded mid-lift via Wasmtime hostcall fuel. This budget can be reached before language value-construction size limits. The basis for these values and their implementation are specified in "Executing external functions" in [Runtime](../02-impl/02-09-runtime.md). Check-time compilation is a separate stage before argument values exist. Rationale: Reports argument errors before `start` failures.

[Decision] When `--wasm-stats` is passed, one JSON line of limits and consumption is written to standard error at the end of a CLI invocation. `test` aggregates across all test function runs without per-test breakdowns. Call counts include attempts stopped during argument checking. When omitted, no stats are collected and no return-value traversal for stats is run. Adapter transfer, construction, and value-size budget checks run regardless of `--wasm-stats`. The reference interpreter and public embedding execution API use default limits. Rationale: Lets users inspect configured limits and measured usage without altering ordinary output.

If `limits` and `overrides` agree across the targets handed to execution, report them at the top level. Otherwise both top-level fields are `null`, and `targetLimits` lists `requestIndex`, `entry`, `limits`, and `overrides` per target. Exclude targets that do not start due to R0302. If no target reaches execution, report the CLI configuration at the top level. Static declaration matching is separate from runtime consumption accounting.

`runtime_compilations.normal` and `runtime_compilations.adapter` count successful `Component` insertions into each runtime table, excluding static declaration matching and adapter original-guest purity re-verification compilations. In `test`, Wasmtime compilation attempts during static declaration matching for entry points and doc examples are recorded separately in `test_declaration_compilations`. Adding ordinary tests does not increase runtime compilations for the same key, while static matching for distinct entry points and doc examples is never skipped.

`construction_bytes` for adapters is the sum of checked argument and result construction costs, tallied separately from transfer bytes. Calls on typed, dynamic, and stateful routes increment neither this total nor its `incomplete_calls`; only adapter calls stopping before measuring the full amount increment its `incomplete_calls`.

Fuel consumption subtracts remaining `Store::get_fuel()` from the configured per-call fuel, including instantiation and deferred destruction queue processing. Linear memory uses total growth accepted by the limiter, excluding rejections by a guest's own `maximum`; counts are not rolled back if a later allocation fails. Maximum is the maximum per-call total (lifetime total for stateful instances), and total is the sum of per-call growth without double-counting the same instance's memory.

Argument transfer uses the amount counted during budget checking, while return transfer counts the obtained return value per the rules above, because Wasmtime 51.0.1's public `Store::hostcall_fuel()` returns the configured value rather than the remainder (sources: [`Store` implementation](https://docs.rs/crate/wasmtime/51.0.1/source/src/runtime/component/store.rs), [local lifting budget](https://docs.rs/crate/wasmtime/51.0.1/source/src/runtime/component/func/options.rs)). Calls unmeasurable due to failure before obtaining a value increment `incomplete_calls` and are excluded from that direction's total and maximum; partial lifting consumption of failed calls cannot be obtained.

String stats on typed and dynamic routes use the language implementation's UTF-8 byte length; adapter stats use the full UTF-8 wire buffer length without splitting out strings alone. When typed or dynamic routes lift a return value encoded as UTF-16 or Compact UTF-16, Wasmtime charges guest-encoded byte counts, so UTF-8 stats can differ from actual hostcall fuel consumed: UTF-16 charges 2 bytes per code unit, and Compact UTF-16 charges 1 byte for Latin-1 or 2 bytes per UTF-16 code unit otherwise (source: [Wasmtime 51.0.1 `WasmStr::new`](https://docs.rs/crate/wasmtime/51.0.1/source/src/runtime/component/func/typed.rs)).

| JSON field | Meaning |
|---|---|
| `wasm_stats` | `true` identifying the report |
| `limits.memory`, `limits.fuel`, `limits.transfer` | Configured limits (sizes in bytes) |
| `overrides.memory`, `overrides.fuel`, `overrides.transfer` | Whether the corresponding flag was specified (`true` even if equal to default) |
| `calls` | Total number of calls |
| `fuel`, `memory`, `arguments_transfer`, `results_transfer` | `total`, `maximum`, and `incomplete_calls` (unmeasurable count) for each metric |
| `construction_bytes` | `total`, `maximum`, and `incomplete_calls` of summed logical construction cost for adapter arguments and results |
| `routes` | Attempt counts for `typed`, `adapter`, `dynamic`, and `stateful` |
| `fallback_reasons` | Attempt counts per pre-call dynamic-fallback reason |
| `adapter_failures` | List of adapter report `code`, `requested`, `limit`, and `calls` |
| `functions` | Per-key counts, consumption metrics, and reached limits keyed by `"<component>#<function>"` (display path and declared function name), with the same fields as top-level |
| `reached_limits` | Map from limit name causing a halt to count: `fuel`, `memory`, `transfer`, or `core_instances`, `core_memories`, `core_tables`, `table_elements`, `component_handles` |
| `stateful_instances` | Per-instance `instance` (per-launch sequence number), `component` (display path), and `maximum` (lifetime peak linear memory) |

[Decision] Guest traps, component ABI violations, and original-guest instantiation failures other than resource limits halt with runtime error `R0601`; fuel limits halt with resource exhaustion `R0904`; linear memory, transfer, and construction budget limits halt with `R0905` (noting whether linear memory or value-transfer budget, reporting construction limits as value-transfer budget); table element counts, core instance/memory/table counts, and component handle limits halt with `R0906`; and return-value construction size limits halt with `R0902`. Because component-handle overflow cannot report the requested count, it reports the resource name, limit, and fact of overflow. A component's `Result.Error` is a typed value per the declaration, distinct from traps. Guest panics and Rust OOM can also surface as `unreachable` traps. Classification is identical even if Wasmtime trap wording varies across routes. Generated-code validation failures, adapter format/conversion-table mismatches, and adapter instantiation failures other than guest traps or resource limits are internal errors.

Internal report codes 1/2 are argument/result transfer, 3/4 are argument/result construction, 5 is existing value size, 6 is `realloc` OOM, and 7 is adapter format/layout mismatch. Codes 1–4 and 6 report `R0905`, 5 reports `R0902`, and 7 or unknown codes are internal errors. The host receives them via a dedicated Rust error type and never re-invokes diagnostic Wasm functions after failure. Fuel, interruption, and `Store` limiter failures take precedence under existing classifications.

[Decision] Execution is synchronous and does not switch to other tasks while running. `SIGINT`/`SIGTERM` interruption is accepted even during Wasm execution, ending with exit status 130 without a trap report. `Task.withTimeout` cancellation does not take effect during external function execution. Rationale: Task switching does not occur, so execution never returns to a point handling timer expiration.
