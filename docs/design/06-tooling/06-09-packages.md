# Packages

## Purpose and scope

This chapter specifies the role of `package.bnt`, checking of file headers during loading, language version matching, and handling in `test` and `fmt`. It also specifies dependency resolution, package layout, content hashes, and editing and reporting by `benitoite package`.

## Background

Syntax follows "File header" in [Syntax](../01-spec/01-02-syntax.md), and allowed locations and version semantics follow "Dependency declarations and `package.bnt`" in [Names, scope, and modules](../01-spec/01-03-names-modules.md). The root directory is determined from the path specified to [CLI](06-01-cli.md).

## Specification

### Entry settings and package settings

Entry settings are the settings read from `package.bnt` directly under the root directory selected for a project entry. Package settings are the settings read from `package.bnt` at a dependency’s package root. A package’s own `package.bnt` serves as entry settings when that package is checked at its own root, and as package settings when it is loaded as a dependency. These names distinguish loading roles; the rules for a `package` block apply in either role.

[Decision] A project’s settings file `package.bnt` sits directly under its root and can hold settings separately from the entry header. Parent directories are not searched. In addition to `language`, `dependency`, and `package`, it can contain one `limits` block with uninterpolated string values. The block can be empty. Entry keys are `proof-steps`, `max-call-stack`, `wasm-memory`, `wasm-fuel`, and `wasm-transfer`. Only `proof-steps` is allowed in dependency settings. Dependency paths are resolved at load time. Package commands check settings syntax and values before editing.

Example of entry settings:

```text
language "0.0.15"

dependency Textkit
  path "../textkit"
end dependency
```

[Decision] A package's own settings contain a `package` block naming the package and a separate `language` line. The `license` field is optional. Dependencies cannot be declared in package settings. Rationale: Transitive dependencies are not handled in this release.

[Decision] When the root `package.bnt` contains a `package` block, even when checking the package at its own root, `@external` paths in the entry point and root modules are restricted to under the root's `wasm/`. Entry settings without a `package` block do not apply this restriction. Path verification follows [External functions](../03-interop/03-10-external-functions.md). Rationale: Prevents declarations that pass at their own root from failing only when loaded as a dependency.

```text
language "0.0.15"

package Textkit
  license "MIT"
end package
```

### Settings file checking

[Decision] After parsing a project entry and before resolving imports, the loader checks `package.bnt` at the selected root. A directory of that name is not treated as absent settings. Single-file entries do not load adjacent settings or search parents. The loader checks the language versions of the entry and any loaded settings separately and adds the settings file to the source and module tables.

[Decision] The breaking-change version table registers the following changes:

| Version | Registered change | Guidance |
|---|---|---|
| `0.0.5` | Named calls, named-parameter function types, function-value name/order matching, and higher-order contract names | Refer to the 0.0.5 section of CHANGELOG for named arguments and named function types |
| `0.0.6` | Reserving `die`, `@extensible` on the four standard failure types, and removing newline continuation right after `return` | Review renaming `die`, patterns handling `@extensible` values, `return` value start positions, and `try` actions, and refer to CHANGELOG |
| `0.0.7` | ASCII case-insensitive rejection of explicit `Command.environment` names starting with `DYLD_` or `LD_` (including `LD_RUN_PATH`) | Review explicit settings of these environment variables and refer to CHANGELOG |
| `0.0.8` | Rejecting unreachable branches after ranges covering all of `Character` | Prompt handling unreachable branches and updating expected character counterexamples of E0601, and refer to the 0.0.8 section of CHANGELOG |
| `0.0.9` | Rejecting invalid constant `source` in `Regex.compile` and invalid known arguments in `Scope` on direct calls | Route `Result.Error` tests through ordinary function parameters and review constant patterns, `language` declarations, and dependency hashes, referring to the 0.0.9 section of CHANGELOG |
| `0.0.10` | Reserving `block` and rejecting unreachable branches after intervals covering all of `Integer` | In addition to those two, check `Log`/`SourceLocation` prelude names, explicit `Log` allowance, sized-integer warnings under `--deny-warnings`, and derive version-3 records, referring to the 0.0.10 section of CHANGELOG |
| `0.0.11` | Updating derive to inventory 3 / generator 3.1.0, try-actions to inventory/manifest 2, and `package` to aggregate `Log` and file-level declarations | Re-verify old derive records with a new `preview` with original-body/hash checks and `apply` with the confirmed manifest hash then `check`; regenerate and re-confirm old try-actions manifests; review `Log` records and `package update` effect diffs, referring to the 0.0.11 section of CHANGELOG |
| `0.0.12` | Limiting live component handles per WASM `Store` to 100,000, halting with R0906 on overflow | Release unused guest handles and also review local interval warnings under `--deny-warnings`, `intervalAnalysis` in reports, and JSON/Property derive targets with file-level `uses`; after reviewing source, update `language` declarations and dependency hashes, referring to the 0.0.12 section of CHANGELOG |
| `0.0.13` | Adding scoped operations to `File.Read`, `File.Write`, and `Http.Connect`, making handlers that handle only legacy operations partial handlers that leave the effect in contracts | State that `File.Read` declares 13 operations, `File.Write` 16, and `Http.Connect` `send` and `sendIn`, and that handlers not covering all operations leave the effect in contracts |
| `0.0.14` | File targets no longer read adjacent `package.bnt` and reject `dependency`; `ScopeError` adds `At`; ten `Range` functions rename `value` to `checked`; `NonEmptyList` becomes a refinement type of `List` and cannot be a type class implementation target. In a function declaration, a same-line opening parenthesis immediately following a result type name or its type arguments starts value arguments | Use the project directory with `run`, `check`, or `test` when using settings or dependencies. Add a `ScopeError.At` arm to matches that covered only the six earlier constructors. Keep the absolute Path APIs for absolute paths and use the At APIs with explicit bases for relative paths. Change `value:` to `checked:` in affected named `Range` calls and update corresponding function type parameter names. Where the expected function type still requires `value`, pass a lambda with an annotated `value` parameter or a helper function with that parameter name. Implement user-defined type classes for `List` instead of `NonEmptyList` and handle non-emptiness separately. Annotate `NonEmptyList` types in invariant positions such as `Reference` and `Set`. Replace partial applications of `Property.integer` that fix one bound, even in a pipe, with a lambda with an annotated parameter. Rewrite host patterns naming only IPv4-mapped IPv6 addresses in IPv4 form to avoid W0405 under `--deny-warnings`. Move a function body that starts with a parenthesis in this position to the next line. Review source and dependencies, then update `language` to the current version and recompute dependency hashes with `benitoite package update`. See the 0.0.14 section of CHANGELOG. |
| `0.0.15` | Types without value parameters, including type aliases, reject empty value arguments `()` with E0402; component handle limits count allocated slots and active lends rather than live handles; WIT `map` types whose values contain a component handle, or whose keys are not integers, `bool`, `char`, or `string`, are rejected; external-function parameter and result types deeper than 97 are rejected | Remove empty value-argument parentheses from types without value parameters, for example write `NonEmptyList[Integer]` instead of `NonEmptyList[Integer]()`. Drop unused guest handles knowing that the slot count does not decrease. Replace WIT `map` types whose values contain a component handle or whose keys are not integers, `bool`, `char`, or `string`. External-function parameter and result types deeper than 97 now report E1010; simplify the declaration |

Guidance through 0.0.12 refers to CHANGELOG: 0.0.5 and 0.0.8–0.0.12 name the corresponding section, whereas 0.0.6 and 0.0.7 do not. Guidance for 0.0.7, 0.0.8, 0.0.10, 0.0.11, and 0.0.12 prompts updating `language` to the current language implementation version and updating dependency hashes after reviewing scripts; 0.0.9 prompts reviewing `language` declarations and dependency hashes; 0.0.5 and 0.0.6 prompt neither. Target versions for updating declarations are not pinned to the change version. Guidance for 0.0.13 neither refers to CHANGELOG nor prompts updating declarations or hashes. Guidance for 0.0.14 names its CHANGELOG section and prompts updating `language` declarations to the current version and recomputing dependency hashes with `benitoite package update` after reviewing source and dependencies.

[Decision] All breaking changes strictly after the declared version and at or before the language implementation version are selected and listed in version order in E0908 guidance. The primary message names the earliest applicable version; notes list each change's version and summary as `version: summary`; suggestions list per-change guidance in the same order. The historical 0.0.13 guidance states only the fact of the change. Guidance for 0.0.14 gives migration steps and refers to its CHANGELOG section. Guidance for 0.0.15 directs users to remove empty value-argument parentheses from types without value parameters, to account for allocated component-handle slots that remain counted after a handle is dropped, to replace WIT `map` types whose values contain component handles or whose keys are not integers, `bool`, `char`, or `string`, and to simplify external-function parameter and result types deeper than 97. No source-replacement edits are attached to suggestions. If no breaking change applies after the declaration, the version is accepted; declarations newer than the language implementation emit E0907. Files without `language` are read under current rules, and old declarations are never rewritten automatically. Rationale: Reporting only the first change would cause later changes to be missed.

[Decision] The loading stage checks allowed file kinds, declarations in both the entry point and the settings file, `import`s and declarations in settings files, and missing package versions and dependencies, using diagnostics E0907–E0918, E0921, and E0922. Using `package.bnt` as entry point emits E0913 without reading the same file twice. Declaring dependencies in both entry point and settings file emits E0911 and follows only the entry point's dependencies, without duplicating E0922 caused by the settings file's dependencies.

A missing dependency `path` is reported solely by the parser as E0904; loading skips that dependency without duplicating E0916.

### Handling of `test` and `fmt`

[Decision] Directory traversal in `test` does not treat `package.bnt` as an entry point and does not enter subdirectories containing `package.bnt` directly inside them. To test a package, specify the package root. Rationale: Prevents resolving and checking a package's source from the consumer's root. Even when no entry point is found, `test` checks the selected entry settings and exits with exit status 2 on a settings error. `fmt` formats settings but does not validate their values or placement.

[Decision] `fmt` also formats `package.bnt`. Header indentation and blank lines follow [Formatter](06-03-formatter.md), without file-kind checks.

### Package layout

[Decision] Place `package.bnt` at the package root and organize importable `.bnt` modules as files and directories whose names start with an uppercase letter. Placing `Slug.bnt` at the root makes it importable as `import Textkit.Slug` via alias `Textkit`. `Internal/Words.bnt` is imported internally within the package as `import Internal.Words`.

License and documentation files can also be placed in a package.

### Dependency resolution

[Decision] `path` is resolved relative to the root directory where the declaration is written and may point outside the root; absolute paths also work directly. Each dependency root is canonicalized. If a canonicalized dependency root equals the root itself or an ancestor of it, E0922 is reported. If it equals another dependency root or one contains the other, E0922 is also reported, pointing to the later dependency's `path` and the earlier dependency's alias. Overlap checks run regardless of settings-file or hash check results. Without overlaps, `package.bnt` is loaded in declaration order regardless of whether the dependency is imported, using the same filesystem operations as modules. Unreadable directories or settings files emit E0916 with an OS-independent English note per error kind. A missing settings file emits E0917; a settings file lacking a `package` block also emits E0917. Rationale: Allows locally developed packages and packages copied under the root to use the same declaration syntax.

[Decision] Dependency settings are checked when loaded: `language` is checked against the language implementation version, `package` and `language` are required, and transitive dependencies are forbidden. The dependency table records alias, original declaration and spans (including `path` and `hash`), canonicalized root, display root, package name, and settings-file ID.

[Decision] Importing dependency modules follows "Importing dependency packages" in [Names, scope, and modules](../01-spec/01-03-names-modules.md). If a file selected as a root module lies under a dependency root, E0921 is emitted. If the dependency alias and every segment of the normalized relative path are identifiers starting with an uppercase letter, a suggestion and edit rewriting the `import` path via the alias are provided; if the name cannot be written as a valid identifier path, only a package note is attached without suggestion or edit. Selecting the same file via the package is accepted. Package modules participate in whole-program name resolution and type checking. Warnings in dependency modules and settings files are suppressed while errors are reported, and `--deny-warnings` does not apply to dependency warnings. Using a private name from a dependency emits a note advising use of a public name rather than suggesting editing the dependency to add `public`. Rationale: Distinguishes warnings in user-edited root source from warnings in dependency source.

### Content hash

[Decision] For dependencies declaring `hash`, contents are verified immediately after checking the settings file and before loading modules. A mismatch between declared and computed values emits E0919 showing the `hash` value span, expected value, computed value, alias, and package name; imports are not resolved for an entry point whose verification failed. Malformed `hash` syntax is reported by the parser as E0906 without computing a hash. Dependencies omitting `hash` perform neither hashing nor hash checks and emit no warnings. Rationale: Lets in-development local packages omit verification while reporting unintended content changes at load time when a hash is declared.

[Decision] Files directly under the package root are inspected, and subdirectories whose names start with an ASCII uppercase letter at each segment are traversed. As an exception, once inside `wasm/` directly under the root, all subdirectories including lowercase-named ones are traversed; `wasm` elsewhere (such as `Mod/wasm/`) is not an exception. Entries whose names start with `.` are neither traversed nor included. Within traversed scope, files matching the table below are included. Entries in each directory are inspected in UTF-8 byte lexicographical order of names so failure reasons never depend on enumeration order.

| File name | Case sensitivity |
|---|---|
| Ending with `.bnt` or `.wasm` | Case-sensitive |
| Starting with `LICENSE`, `COPYING`, or `README` | ASCII case-insensitive |

`package.bnt` is included as a `.bnt` file; `License.md` and `readme.md` are included, while `rust/`, `wit/`, and `target/` directly under the root are not traversed; `wasm/impl/x.wasm` is included. Rationale: Verifies source, components, licenses, and documentation without hashing original Rust source or build artifacts.

[Decision] Package hashes are computed as follows:

1. Express each included file's path as a UTF-8 string relative to the package root separated by `/`, without Unicode normalization.
2. Sort paths in UTF-8 byte lexicographical order.
3. For each file, form a line consisting of the 64 lowercase hexadecimal digits of its content SHA-256, two spaces (U+0020), the path, and a newline (U+000A); concatenate these lines in order to form the summary byte sequence. Contents are read as raw bytes without newline conversion.
4. Prefix `sha256:` to the 64 lowercase hexadecimal digits of the summary's SHA-256.

Rationale: Verifies both paths and contents while keeping the value independent of enumeration order or real root path. The summary format matches Go's dirhash [`Hash1`](https://github.com/golang/mod/blob/v0.28.0/sumdb/dirhash/hash.go) (verified 2026-10-13); compared to Go's `HashDir`, it omits module name and version prefixes from paths, encodes the summary hash in hexadecimal rather than base64, prefixes `sha256:`, and selects targets via an allow-list.

At the package root, passing included paths in the order above to `sha256sum <sorted-paths...> | sha256sum` verifies the hash via the first 64 characters of output; for example, for `Value.bnt` and `package.bnt`, run the command below. If any path contains a backslash, strip `sha256sum`'s path escaping before verifying the summary.

```sh
sha256sum Value.bnt package.bnt | sha256sum
```

[Decision] When computation fails, E0920 is emitted showing the `hash` value span, the reason note below, alias, and package name (using `.` as path if the root listing cannot be read):

| Note | Condition |
|---|---|
| `symlink` | An entry in a traversed directory is a symbolic link, rejected regardless of allow-list membership (excluding entries starting with `.`); also used for broken links when canonicalizing an enumerated entry fails as non-existent |
| `case` | Two included files have identical relative paths when lowercased with Unicode lowercasing (Rust `str::to_lowercase`) |
| `name` | An included relative path contains a newline (U+000A) |
| `too_many` | Number of included files exceeds 10,000 |
| `too_many_entries` | Number of enumerated entries across traversed directories exceeds 100,000 (counting excluded files, hidden entries, and untraversed directory entries themselves) |
| `too_large` | Total byte count of included files exceeds 128 MiB (134,217,728 bytes) |
| `read` | Directory listing, canonical path, or contents cannot be read, or an included entry is not a regular file |

Rationale: Rejects potentially colliding paths and ambiguous summary lines while bounding bytes read and canonicalizations per check. Exact limits are allowed. The enumerated-entry limit is 10× the included-file limit. Individual file reads obey the existing 256 MiB limit, reporting `too_large` if the total hash limit is exceeded first.

In a measurement verifying the 128 MiB limit, hashing took 0.090 seconds (2026-10-13, macOS 27.0.1, aarch64, rustc 1.98.1, default release profile) on two files: `package.bnt` and a zero-filled `large.wasm` totaling exactly 134,217,728 bytes. A temporary harness called production `package_hash` and `RealFs` once from traversal through completion; exact agreement with `sha256sum` was checked beforehand, so this was not a cold-cache measurement. Because many small files increase entry-enumeration and path-canonicalization overhead, this figure does not guarantee hashing time for all packages.

[Decision] Files whose names are not valid UTF-8 are neither read by the language implementation nor included in hashes. Empty directories and executable bits are excluded from the value. Rationale: Excludes files the language implementation cannot reference and verifies only paths and contents.

Modifications to files outside the language implementation between hash computation and module loading are not prevented.

### `benitoite package`

[Decision] `add` adds a dependency under a new alias, and `update` recomputes the hash and recorded effects of specified dependencies; `update` without an alias targets only dependencies with a `hash`. Target-file selection and arguments follow "`package` command line" in [CLI](06-01-cli.md). Adding an existing alias emits E0923, and updating a missing alias emits E0924. Rationale: Avoids modifying unhashed in-development dependencies during batch updates while requiring an explicit alias when starting hash verification.

[Decision] Commands lex and parse the target file and do not write if lexical or syntax errors exist. Header-field diagnostics alone do not block editing, allowing malformed `hash` and `effects` to be updated. Header items, leading explanatory comments contiguous without blank lines, inter-item comments, and trailing comments on the last item are edited as a single region. Shebangs and `//!` remain in entry points; when no items exist, new items are inserted after them and any following blank line. `move` into an existing comment-only settings file inserts after the last comment. Only the edited region is formatted with one blank line before and after; outside tokens and comments are preserved, and CR LF outside the region causes CR LF to be used inside the inserted region. After editing, the file is re-parsed to verify the added alias, hash, and effects. Rationale: Keeps diffs restricted to header declarations without touching body code.

[Decision] `add` and `update` overlay the post-edit bytes virtually onto the filesystem and run ordinary loading dependency checks; a root lacking an entry point is shown an empty virtual entry point under an unused name. Errors in the target dependency declaration and its dependency root's settings file are reported even when `path` contains `..` or symlinks, while unrelated body import/declaration errors or errors in other dependencies' settings do not block editing. When a verification diagnostic points to a span in the virtual post-edit buffer, a note states that it is a proposed unapplied span. If hashing fails, E0920 is reported without writing even when no value span yet exists. Batch updates also write once only after verifying all targets. Rationale: Avoids reimplementing dependency rules in the command and prevents partial updates.

[Decision] In effect reporting in this section, "public" means `public` only and excludes `public(package)` declarations. Rationale: Shows the contract visible to consumers of the package.

[Decision] Effect reporting performs no type checking, inspecting types in public top-level functions, public type class methods, right-hand sides of public type aliases, and constructor fields of public records and public `data` types. It reports the union of built-in effects from direct `uses` and nested function-type `uses` in parameters, return types, alias right-hand sides, and record/`data` fields, sorted lexicographically by user-written names. Built-ins are identified from official standard-library import names (e.g., `Benitoite.Unofficial.IO.Console`), ignoring effects imported through names absent from the standard-library table. `State`, `IO.All`, and prelude bare `Log` and `Benitoite.Log` are recognized without imports; bare `Log` is not counted as standard `Log` if shadowed by a same-named top-level declaration or another import, and `Benitoite.Log` is recognized unless root `Benitoite` is shadowed by a same-named declaration or import. References via official imports of standard `Log` and their aliases are likewise shown as `Log`. Because aggregation runs without type checking, effect import aliases rejected during checking are still counted syntactically. `IO.All` is not expanded, and effect variables and user-defined effects are not counted. All `.bnt` files included by hash traversal except root `package.bnt` and files under `wasm/` are read; if lexical or syntax errors make aggregation incomplete, diagnostics are emitted without writing. Rationale: Reviews public contracts even when unused by imports and reports declared effects on in-development packages with type errors.

[Decision] In any file containing at least one externally public top-level function, identifiable built-in effects in file-level `uses` are added once to the union by the same identification rules as individual `uses`. Files containing only `public(package)` functions, private functions, or type class/type declarations do not add them. File-level declarations are not copied into type class methods or nested function types, while explicit `uses` on those remain counted. Rationale: Records contracts added to externally public functions by file-level declarations while distinguishing declarations not subject to them.

Changes solely to file-level `uses` are also reflected in records and `update` diffs. Furthermore, because bare `Log` recognition was added, updating existing source without file-level declarations can add previously unrecorded `Log`.

[Decision] Commands record sorted built-in effects as `effects "Console.Write, File.Read"` (`effects ""` for the empty set). `update` compares against the recorded set as the prior set, marking additions with `+` and removals with `-`; if absent or malformed, it notes that the prior set is unknown and shows the current set. Loading checks only field syntax without comparing contents against the package. Rationale: By update time the local package has already changed, and old effects cannot be reconstructed from an old hash.

[Decision] Components referenced by `@external` across all sources are deduplicated in lexicographical path order and checked for the package `wasm/` restriction and absence of imports, reporting `(no imports)` on success or the failure reason on error. Component errors alone do not block writing; actual declaration matching remains `check`'s responsibility. Rationale: Reports current status during editing while keeping function-type verification in ordinary checking. Because component inspection includes Cranelift compilation, duration scales with component size.

[Decision] `move` moves the entry point's header items and in-region comments into `package.bnt`. It emits E0925 if the entry point has no items and E0926 if the destination already has `language` or `dependency`, without writing. Settings containing only comments and a `package` block have items appended after one blank line. Mixing a `package` block with dependencies emits E0915, and specifying `package.bnt` itself as entry point emits E0928. Rationale: Avoids overwriting existing declarations, duplicate settings across two files, and transitive dependencies.

[Decision] Existing files are updated via a 0600 temporary file in the same directory, copying original permissions after writing and replacing via rename; files owned by another user, lacking owner write permission, or having two or more hard links are rejected. A new `package.bnt` is created via hard link from a temporary file copying the entry point's permissions without execute bits so concurrently created files are never overwritten. Read failures emit E0101 and write failures E0126. `move` writes settings first and entry point second, restoring old settings bytes (or deleting newly created settings) if writing the entry point fails; if restoration also fails, the diagnostic warns that duplicate items remain and can trigger E0911 on the next check. If removing the temporary file fails after creating a new settings file, the created settings file is deleted and the command fails, noting if that deletion also fails that the entry point remains unchanged. Rationale: Minimizes partial writes and half-completed moves.
