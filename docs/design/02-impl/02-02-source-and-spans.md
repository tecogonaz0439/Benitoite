# Source management and spans

## Purpose and scope

File IDs, spans, origin spans of synthetic nodes, and location encoding conversion.

This chapter specifies the first-release ([Roadmap](../00-overview/00-03-roadmap.md)) language implementation. Sources handled during checking are the entry file, root `package.bnt`, user module files reachable via `import`, dependency `package.bnt` files and dependency module files reachable via `import`, and standard library source embedded in the language implementation ([Pipeline](02-01-pipeline.md)). An LSP server is excluded from the first release.

## Background

A `span` (source location) is a required field on every AST node from the initial version of the lexer and parser ([Architecture overview](../00-overview/00-02-architecture.md)). Source file character sets, line breaks, and shebang lines are defined in [Lexical structure](../01-spec/01-01-lexical.md). Looking up files from module names is defined in [Name resolution and module loading](02-04-resolver.md).

## Specification

### Sources and file IDs

[Provisional] The loading stage reads file contents as raw bytes and stores them as sources. Each source contains the following fields.

| Field | Contents |
|---|---|
| File ID | Small integer distinguishing sources within a single check |
| Display name | Name shown in diagnostics (below) |
| Contents | Raw bytes as read, without conversion |
| Line table | List of starting byte offsets of each line, built during loading immediately after reading contents |
| Kind | Whether the source is user source or standard library source (independent of whether it is a prelude module). Determines whether the parser accepts standard library source syntax ("Standard library source syntax" in [Lexer and parser](02-03-frontend.md)) and whether warnings whose primary span lies in this source are reported ("Handling warnings" in [Diagnostics engine](02-10-diagnostics.md)) |

[Provisional] Display names are determined per source kind as follows.

| Source | Display name | Example |
|---|---|---|
| Entry file (when a file path is given) | Path given on the command line | `report.bnt` |
| Entry file (when a directory is given) | Directory path given on the command line followed by `main.bnt` | `./report/main.bnt` |
| User module loaded via `import` | Root display name followed by the relative path from the root directory | `./report/Lib/Text.bnt` |
| Dependency settings file and module | Root display name followed by the written `path` and relative path from the package, without normalizing `..` | `./report/../textkit/package.bnt`, `./report/../textkit/Slug.bnt` |
| Entry settings file | Root display name followed by `package.bnt` | `./report/package.bnt` |
| Standard library module `Benitoite.X.Y` | `<benitoite>/X/Y.bnt` | `<benitoite>/IO/Console.bnt`, `<benitoite>/List.bnt` |

For an entry created by `test` from a subdirectory of the specified directory, the root display name is the specified directory, so an imported module is shown at its real path from that root (for example, `./Lib/Text.bnt`).

[Provisional] File IDs are assigned sequentially starting from 0 in the per-check source table in load order. Load order is determined by the loading stage's work list ([Pipeline](02-01-pipeline.md)) as follows.

1. Place the entry file first on the work list, followed by prelude modules in the order of the language implementation's table.
2. Pop one module from the front of the work list, read its file, assign a file ID, and run lexical analysis and parsing.
3. For a project entry, immediately after parsing the entry file, read the root `package.bnt` if present, assign a file ID, and parse it. Then read each dependency's `package.bnt` in declaration order. These settings files are not pushed onto the work list and are read before resolving the entry file's imports.
4. Inspect `import` declarations from parsing in source order and append any module not yet enqueued to the back of the work list.
5. Repeat steps 2–4 until the work list is empty.

Modules are identified by name (relative to the root directory, alias plus package-root path for dependencies, or `Benitoite` namespace name for standard library modules), and each module name is loaded only once. Load order depends solely on `import` declaration order and the language implementation's table order, never on filesystem directory-entry order. Consequently, the same set of sources always receives the same file IDs.

[Provisional] Module identity is determined by name ("Modules and imports (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)). Even when symlinks cause two names under the root (`Lib/A.bnt` and `Lib/B.bnt`) to point to the same file, both are loaded as separate modules with distinct file IDs, and types declared in the two modules are distinct types.

The source table maps file IDs to sources. Entries are appended during loading and the table is immutable once loading finishes. Because line tables are also completed during loading, sources never change after loading and may be read concurrently from multiple threads. Compiled programs reference this table to report runtime error locations ([Pipeline](02-01-pipeline.md)).

[Provisional] Source contents are obtained from the following origins.

- Entry files are read from the command-line path; when a directory is given, `main.bnt` under that directory is read.
- For a project entry, the entry settings file is read through the same file-loading operation as modules only when the root directory listing contains a non-directory entry matching `package.bnt` exactly. Single-file entries do not load adjacent settings files.
- Dependency settings files are read from `package.bnt` under the canonicalized package root obtained by resolving the written `path` from the root.
- User and dependency modules loaded via `import` are read from the path determined by "Module lookup" in [Name resolution and module loading](02-04-resolver.md).
- Standard library modules are not read from the filesystem; their contents are the strings embedded in the language implementation ("Storing standard library source" in [Name resolution and module loading](02-04-resolver.md)).

[Provisional] Entry files, entry and dependency settings files, and user and dependency modules are read only if they are regular files. Files are opened non-blocking (`O_NONBLOCK`), verified via the opened file descriptor to be regular files, and read up to 1 byte past the "Source size limits" below. Named pipes (FIFOs), devices, and directories are treated as unreadable files. Rationale: Checking by path before opening allows a race where the file is replaced by a FIFO and blocks reading; stopping at the limit avoids reading oversized files in full. As a consequence, scripts passed via pipe paths (such as `benitoite check /dev/stdin` connected to a pipe or `benitoite run <(...)`) are also treated as unreadable files.

Whether contents are valid UTF-8 is not checked during loading; the lexer checks UTF-8 validity and reports errors as lexical analysis errors ([Lexical structure](../01-spec/01-01-lexical.md)).

When a file does not exist or cannot be read, a loading-stage diagnostic is emitted showing the path and reason. For an imported file, the primary span is the module name span in the `import` declaration. Loading errors for the entry file or entry settings file carry no source span. Loading errors for a dependency settings file use the dependency's `path` string as the primary span.

### Source identification in inspection reports

[Decision] `check --report=json` and `test --check --report=json` return every entry of the exact source table used for checking and diagnostics, in entry-point order and file ID order. Each entry carries an in-report identifier `t<entry-index>:s<file-id>` (`t0:s<file-id>` for `main` reports), display name, kind (`user` or `prelude`), and SHA-256 of the entire original bytes. The hash has the form `{algorithm: "sha256", value: "<64-digit lowercase hex string>"}`. BOMs, line endings, and invalid UTF-8 are not converted, and files are never reopened for reporting. Rationale: To guarantee the reported inputs match the inputs that were diagnosed.

Entry and dependency `package.bnt` files, user and dependency modules, and embedded standard sources are all included whenever present in the source table. Read failures that do not retain complete bytes produce no entry and remain in diagnostics. Wasm binaries, hash-verification-only reads, non-existent settings files, and directory observations are excluded. Entries with identical display names are not merged. Identifiers serve for references within a single report and do not prove identity across runs; display names are neither reversible encodings of OS paths nor instructions for consumers to read files.

[Decision] `sourceSets` maps each entry point's `targetId` to the `sourceIds` of its source table in file ID order. Even when multiple entry points read the same file, entries are not merged by display name or hash. Failing entry points also have a row; unstarted entry points holding no sources have an empty `sourceIds` array. Source hashes identify the checked inputs and are not an API pinning those contents for subsequent execution.

For example, the presence of a BOM and the difference between LF and CRLF are reflected in the hash. A source containing invalid UTF-8 still reports the hash of its original bytes if reading completed into the source table, while retaining the lexer diagnostic in the report. Unreadable `import` targets are not assigned a `sourceId`, preserving entries for readable entry points and standard sources.

### Source size limits

[Provisional] The loading stage enforces the following two size limits on sources.

| Limit | Value |
|---|---|
| Single file size | 256 MiB |
| Sum of sizes of all sources read in a single check (including standard library sources) | 512 MiB |

The language implementation stores byte offsets, node IDs ("AST" in [Lexer and parser](02-03-frontend.md)), and binding IDs ("Bindings and tables" in [Name resolution and module loading](02-04-resolver.md)) as 32-bit integers. Because nodes and bindings are created from source tokens and declarations, their counts grow with total source size; these limits keep those IDs within 32 bits.

Files exceeding a limit are treated as loading errors just like unreadable files in the previous section and are not added to the source table. The cumulative limit adds file sizes in load order and reports an error on the file that causes the sum to exceed the limit, using the same diagnostic primary-span rules as the previous section.

### span

[Provisional] A `span` is a triple of file ID, start byte offset, and end byte offset. Offsets count from the start of the file contents (including any byte order mark and shebang line), with start inclusive and end exclusive. Zero-length spans (start equal to end) are allowed and are used, for example, for missing-token errors at end of file.

Every token and every AST node carries a `span`. An AST node's `span` runs from the start of its first constituent token to the end of its last constituent token.

[Provisional] A token's `span` points directly to the range written in source, even for tokens whose value is transformed.

- In string literals with string interpolation, the interpolation start, middle, and end tokens ("String literals" in [Lexical structure](../01-spec/01-01-lexical.md)) and the tokens of expressions between `${` and `}` each carry their own source range as their `span`.
- The `span` of a multiline string or raw string token runs from the opening `"""` (or `r"""`) to the closing `"""`. Although the lexer produces the unindented content as the token value, errors inside it (invalid escape sequences, misindented lines, etc.) are reported at their pre-unindent source locations.

### Position mapping for doc comments

[Decision] `DocComment` holds the existing joined body `text` together with each line's UTF-8 byte range inside the body, its range in the original comment including prefix and line break, and its body range with only the prefix removed. Line breaks in joined `text` are LF, and spaces immediately following the prefix are preserved in `text`; original CRLF/LF endings are preserved in per-line ranges.

`SourceMap` (mapping normalized positions back to original source) lives in `benitoite-core` (`diag::source_map`), while the shared documentation-example extractor lives in `benitoite-cli` (`cli/tools/doc_examples/`). For executable comment inputs, an optional single space immediately after the prefix is stripped and line breaks are normalized to LF. While reading each example's code and expectations, a mapping from normalized positions back to original source is also extracted. Column numbers are never guessed from joined text; mapped UTF-8 byte positions are converted to normal source lines and columns. Unicode, interpolation, and blank lines follow the same rules.

Primary spans, secondary spans, and call traces belonging to virtual inputs are mapped back to original comments. Spans in other files are preserved, and unmappable synthetic spans point to the whole example. For any suggestion targeting a comment, only its description is kept and all automatic edits in that suggestion are stripped. Rationale: To avoid corrupting comment prefixes with cross-line edits or changing a fix's meaning by applying only a subset of its edits.

Markdown examples also use the shared fence, mode, and expectation extractor. Repository-doc-only `files` and exit-status directives remain in the Markdown input contract. When embedding docs into the generated Skill, only the single space immediately after the prefix is stripped, preserving indentation inside fences and expectations. Normal parsing and `test` do not invoke executable extraction.

### Lines and columns

[Decision] Lines and columns shown in diagnostics are 1-based. Columns count Unicode characters (code points) from the start of the line. Rationale: Counting columns in bytes causes column numbers inside string literals and comments containing Japanese or other non-ASCII text to diverge from what humans and LLMs count.

[Provisional] A line begins immediately after a line break (LF or CR LF). The CR of CR LF belongs to the preceding line. A leading byte order mark at the start of the file is not counted toward column numbers on line 1.

[Decision] Although a shebang line does not produce tokens, it is included in line numbering as line 1. The line table is constructed solely from line-break positions regardless of whether a shebang line is present.

Converting a byte offset to a line and column binary-searches the line table for the line, then counts code points in the bytes from the start of that line to the offset. Code points are counted by decoding UTF-8 sequentially from the start of the line; any byte that cannot start a valid UTF-8 sequence counts as 1 column per byte and decoding resumes at the next byte. Although invalid UTF-8 is a lexical analysis error ([Lexical structure](../01-spec/01-01-lexical.md)), diagnostics for that error still show a line and column, so this counting rule is defined. Conversion is performed only when displaying diagnostics, building inspection-report locations, or reporting runtime errors.

### Origin spans of synthetic nodes

[Provisional] Nodes not written directly in source (synthetic nodes) carry the `span` of the source syntax that produced them as their origin span. Synthetic nodes arise during desugaring when building intermediate representations ([Intermediate representations and desugaring](02-06-ir-and-lowering.md)). Origin spans per construct are as follows.

| Original syntax | Synthetic node | Origin span |
|---|---|---|
| Expression | Each computation created when splitting an expression into intermediate-representation `let` chains | Span of the part of the original expression corresponding to that computation; the division computation from `a / b` has the span of all of `a / b` |
| Pipe `x \|> e` | Call created by expansion | Entire pipe expression |
| Call containing placeholders | Lambda created by expansion and the call in its body | Entire call expression containing placeholders |
| String interpolation | Computation converting the value of `${e}` to a string | From `${` through `}` |
| String interpolation | Computation concatenating string parts | Entire string literal |
| `try e` | `match` dispatching on the value of `e` and computation returning to caller | Entire `try e` |
| `with x = e do … end with` | Computation releasing the resource | Binding `x = e` corresponding to that release |
| `lazy … end lazy` | Computation creating the `Lazy` value and function created from its body | From `lazy` through `end lazy` |
| `handle … end handle` | Computation pushing the `handle` frame | From `handle` through `end handle` |
| `handle … end handle` | Function created from a clause | From `case` of that clause through the end of the clause body |
| Type class constraint | Computation creating an implementation dictionary and dictionary argument | Call or name reference that generated the constraint |
| Record update `R(..e, f: v)` | Constructor application and extraction of unchanged fields | Entire record expression |
| Pattern alternatives in a `match` branch | Computations produced by lowering expanded rows per alternative to a decision tree | Entire `match` expression (rows themselves are not computations and cannot raise runtime errors, so they carry no origin span) |
| Pattern in a binding statement `bind p <- e` / `shadow p <- e` | `match` on the value of `e` | Entire binding statement |
| Constant reference | Computation loading the constant value | Constant name reference |

Origin spans are used when reporting runtime errors. The origin span of the computation that raised a runtime error is the "source location of the expression that caused the runtime error" in [Evaluation semantics](../01-spec/01-08-evaluation.md).

The parser and type checker do not create synthetic nodes. Pipes, placeholders, string interpolation, `try`, record updates, and similar constructs are represented in the AST as written, and the type checker computes their types directly as their expanded forms ([Type checker](02-05-typechecker.md)).

### Location encoding conversion

[Provisional] Internal positions are stored in bytes and converted to display units immediately before output. Output targets in the first release are as follows, all using the lines and columns defined in the previous section.

| Output target | Format | Defining chapter |
|---|---|---|
| CLI diagnostics and runtime error reports | Text format and JSON format; JSON format includes byte offsets in addition to lines and columns | [Diagnostics engine](02-10-diagnostics.md) |
| `test` result reports | Locations of failing assertions and runtime errors | [User program testing](../06-tooling/06-04-test-runner.md) |
| `check --report=json`, `test --check --report=json` | Locations of `main` and test function names, using the same JSON location format as diagnostics | [CLI](../06-tooling/06-01-cli.md#non-executing-inspection-report-for-main) |
