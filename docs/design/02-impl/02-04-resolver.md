# Name resolution and module loading

## Purpose and scope

Name resolution and the steps that assemble multiple modules into an executable form: module identification and lookup, dependency graph, cycle detection, type-checking units (whole-program versus per-module), linking symbol references across modules, initialization implementation, and incremental processing. Dependency fetching, version selection, and lockfiles (package management) are excluded from the first release.

This chapter specifies the first-release ([Roadmap](../00-overview/00-03-roadmap.md)) language implementation and dependency-package loading added afterward as experimental. A program consists of the starting module and all modules reachable from it via `import` ([Names, scope, and modules](../01-spec/01-03-names-modules.md)).

## Background

Rules for kinds of names, scope, shadowing, qualified name resolution, modules and imports, visibility, and cyclic imports are defined in [Names, scope, and modules](../01-spec/01-03-names-modules.md); this chapter specifies how to implement them.

Files are loaded by following `import` during loading and parsed as each file is read ([Pipeline](02-01-pipeline.md), [Source management and spans](02-02-source-and-spans.md)). Name resolution receives ASTs of all modules only when no file has loading or syntax errors ("Stage progression when errors are found" in [Pipeline](02-01-pipeline.md)).

## Specification

[Decision] Call labels and function-type contract names are not resolved as value references, and labels do not require local variables of the same name. Only the values of named arguments are traversed as ordinary expressions. Duplicate names inside a function type report E0310. Even when input such as `Pair.Pair(arg1: x)` is parsed with record syntax, if the binding is a positional-field data constructor, E0456 is emitted at the label span; diagnostics for unknown, duplicate, and missing fields on true records are preserved.

### Module table

[Provisional] The loading stage builds a table (module table) holding the following fields per loaded module and passes it to name resolution.

| Field | Contents |
|---|---|
| Module ID | Same value as the file ID of the module's file ([Source management and spans](02-02-source-and-spans.md)) |
| Name | Name relative to the root directory (`Lib.Text`). The starting module has an empty zero-segment name and never matches any `import` name (importing the entry file is caught by file path in step 4 of "Module lookup" below). Dependency modules use the dependency alias plus path from the package root (`Textkit.Slug`). Standard library modules use their `Benitoite` namespace name (`Benitoite.IO.Console`), even for unofficial modules rather than their import name (`Benitoite.Unofficial.IO.Console`) |
| Kind | One of: starting module, user module, dependency package module, prelude module, non-prelude standard library module, entry settings file, or dependency settings file |
| Import targets | Target module ID for each `import` declaration |
| Internal dependencies | IDs of standard modules required by syntax and the `Span` of that syntax, held separately from `import` declarations |

Settings file names are `["package.bnt"]` for root and `[alias, "package.bnt"]` for dependencies; containing lowercase letters and `.`, they never collide with `import` names. Settings files are entered into the table as one row each so file IDs and module IDs align, with an AST containing only the file header and empty import/declaration lists.

The module table is immutable once loading completes.

### Module lookup

[Provisional] The loading stage determines which module to load from an `import` declaration name ("Modules and imports (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)) by the following steps.

1. If the first segment is `Benitoite`, treat it as a standard library module and look it up in standard library source embedded in the language implementation ("Storing standard library source" below) without searching the filesystem. If the second segment is `Unofficial`, look up the unofficial module with that segment removed (`Benitoite.IO.Console` for `Benitoite.Unofficial.IO.Console`); otherwise look up the standard module as written ("Standard library namespace and prelude (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)). If not found, report an error. If a module with the same name exists in the other stability state (such as writing `Benitoite.IO.Console` for an unofficial module), suggest the proper import name. If no module matches, list standard library modules whose final segment matches case-insensitively as suggestions in alphabetical order; if exactly one candidate exists, attach an edit replacing only the import name while keeping any `as` alias, and if multiple exist, show text only. If no final-segment match exists, suggest up to 3 import names within edit distance 2 ([Errors and suggestions](#errors-and-suggestions)), sorted by ascending distance, attaching a replacement if only one candidate exists. If a file or directory named `Benitoite` exists directly under the root directory, note in the diagnostic that it cannot be imported.
2. Any other name `A.B.C` denotes `A/B/C.bnt` under the root directory (the parent of the specified file for a single-file entry, or the selected directory for a project entry). For each intermediate directory and final file, read the directory's entry listing and select the entry matching case-sensitively. If only a case-differing entry exists, report a not-found error showing that entry's name; otherwise suggest uppercase-starting entries in the same directory within edit distance 2. [Decision] Matching is never tested by attempting to open the path, because case-insensitive filesystems (such as default APFS on macOS) succeed in opening paths with differing case. Directory listings preserve stored names, yielding identical results regardless of filesystem case sensitivity. Because module names are ASCII identifiers, Unicode normalization differences do not affect matching.
3. If the symlink-resolved absolute path of the selected file does not lie under the symlink-resolved root directory, report an error.
4. If the selected file is the entry file, report an error.

[Decision] For non-standard-library imports, if the importing module is a package module, run steps 2–4 solely under that package's root. If an import from a root module starts with a dependency alias, look up the remaining segments under the dependency root and also look up the original name under the root: if both resolve to different canonicalized paths, report E0918; if they resolve to the same path, load as the package; if only one exists, use it; if only the alias appears with no remaining segments, treat the dependency side as not found. Otherwise search the root. Rationale: To keep package internals independent of the root and make every import identify a unique source.

Dependency module names are formed from the alias plus segments from the package root, with kind set to package. E0318 labels (not found in package) and E0319 messages (outside root) indicate that the search target is the package root, and E0318 also notes the package name and display root. Outside-root checks use the canonicalized package root and also enforce the ban on importing the entry file.

If a file chosen as a root module lies under a dependency's canonicalized root, report E0921. When every segment of the canonicalized relative path is a valid import name, suggest importing via the dependency alias with a path-replacement edit; otherwise attach only a package note. When root and dependency resolve to the same file and it is loaded as a package, this check does not apply. Imports starting with an unreadable dependency alias do not fall back to searching the root and do not stack E0318 on top of the loading error.

In directory listings, whether a link target is a directory is checked only for symlink entries; if a link target cannot be read, keep it as a non-directory entry without failing the entire listing. Rationale: So editor lockfiles or similar entries not matching module names do not disrupt lookup.

Non-executing test inspection without `--doc` reuses a successfully read listing for the rest of the launch ("Non-executing test inspection" in [User program testing](../06-tooling/06-04-test-runner.md#non-executing-test-inspection)).

These errors are loading-stage errors whose primary span is the module name span in the `import` declaration. The selected file is read with size limits only if it is a regular file ("Sources and file IDs" in [Source management and spans](02-02-source-and-spans.md)); selecting a FIFO or similar is likewise reported as an unreadable file at the same span.

### Dependency graph and cycle detection

[Provisional] Import targets in the module table define a directed graph (dependency graph) whose vertices are modules and whose edges are `import` declarations and internal dependencies. After all files are loaded, the loading stage checks the dependency graph for cycles.

- Starting from each unvisited module in module-table order, traverse depth-first following explicit imports in order and then internal dependencies in order. Prelude and standard modules unreachable from the entry point are also checked. Upon finding a back-edge to a module currently on the active DFS path, report one cycle closed by that edge.
- Depth-first search is written iteratively with an explicit stack so language-implementation recursion depth does not grow with module count.
- Because prelude modules are usable without `import`, the dependency graph has no edges to prelude modules. Any cycle among standard library modules is an internal error of the language implementation caught by tests of the language implementation.

[Decision] Cycle diagnostics display the cyclic import chain using module names in the form `Lib.A -> Lib.B -> Lib.A`. The primary span is the edge closing the cycle, with other edges in the cycle shown as secondary spans; internal-dependency edges use the syntax's `Span`.

Because the starting module cannot be imported (step 4 of the previous section), it never participates in a cycle. Cycle detection runs on successfully parsed `import` declarations even when some files have syntax errors, reporting cycles alongside other loading errors.

[Decision] Internal dependencies on `Trait` and `IO.Process` are extracted from parsed `Die` actions and share standard modules through the normal loading queue, without growing user namespaces or AST imports or fabricating declaration IDs. Expressions inside messages are included in extraction traversal. Production parsing connects to ordinary loading so even `die` without imports adds standard dependencies, passing through normal cycle checking regardless of explicit imports.

### Storing standard library source

[Decision] The standard library is the entire set of modules distributed with the language implementation, and the prelude is the subset usable without `import` ([Names, scope, and modules](../01-spec/01-03-names-modules.md)). Standard library source is written as modules using the same syntax as user modules and exposes items with `public`. Source for module `Benitoite.X.Y` lives at `X/Y.bnt` under the standard library root and has display name `<benitoite>/X/Y.bnt` in diagnostics. Built-in functions are declared as bodyless function declarations annotated with `@builtin("name")` ("Standard library source syntax" in [Lexer and parser](02-03-frontend.md)).

[Provisional] Standard library source files live in the standard library root directory inside the language implementation's source tree and are embedded via Rust's `include_str!` macro, which loads a file's contents at compile time as `&'static str` ([include_str!](https://doc.rust-lang.org/std/macro.include_str.html)). The language implementation holds a table mapping relative paths from the root (`IO/Console.bnt`) to contents, and the loading stage looks up modules in this table.

[Decision] Only prelude modules and standard library modules reachable via `import` are loaded ([Pipeline](02-01-pipeline.md)).

[Provisional] The standard library implementation consists of the following components.

| Component | Contents | Storage |
|---|---|---|
| Standard library source | Standard library modules: type, record, type class, implementation, and effect declarations; functions written in Benitoite (marked as source-implemented in [Standard library](../03-interop/03-06-stdlib.md) plus helper functions); `@builtin` declarations of built-in functions | Source files embedded in the language implementation |
| Built-in function tables | Declaration catalog (mapping `@builtin` names to IDs, capabilities, and arities, generated from `PARTS`) and implementation table `PARTS` (mapping IDs to Rust implementations) | Declaration catalog in `benitoite-core` (`builtin_catalog`); implementation table `PARTS` in `benitoite-std` |
| Built-in type table | Names, type-parameter counts, and owning standard library modules of built-in types lacking declaration syntax (basic types, `List`, `Map`, `Set`, `Bytes`, `Reference`, `Lazy`, `Task`, `TaskGroup`, `IOError`, `NetworkError`, `Regex.Pattern`, `Regex.Match`, `Random.Generator`, etc.) | Same as above |
| Numeric type name table | Mapping between built-in type IDs and canonical names, accepted aliases, and display names | Same as above |
| Built-in effect table | Effects unrepresentable by source declarations (operationless `State` and aggregate `IO.All`) and the list of effects aggregated by `IO.All` | Same as above |
| Standard library module list | Names of all standard library modules, plus whether each belongs to the prelude or is unofficial | Same as above |

Because these tables are immutable after initialization, they may be held globally ("Compiled program and per-run state" in [Pipeline](02-01-pipeline.md)).

[Decision] Canonical names, aliases, and display names of numeric types are held in a separate name table from built-in type definitions. `Integer64` and `Integer`, `Float64` and `Float`, `UnsignedInteger8` and `Byte`, and `UnsignedInteger64` and `UnsignedInteger` each denote the same `BuiltinTypeId`. Existing type IDs and owning modules are preserved, with only the seven new widths appended to the end of the type table; display names preserve `Integer`, `Float`, and `Byte` while the seven new widths use width-explicit names. Rationale: To keep type identity and type class implementation ownership unchanged and preserve existing diagnostics and interface displays.

In addition to prelude names, the same type IDs from the name table are registered on the identically named types in each numeric standard module. The standard library name index `stdlib_names` records those type bindings and public functions. In type position, `Integer64`, `Benitoite.Integer64`, and `Integer64.Integer64` denote the same type, while `Integer64` as a qualifier segment denotes that standard module. User-written `type` aliases continue to be expanded during type checking and are not added to this built-in name table.

[Provisional] Standard library source is handled as follows.

- Name resolution verifies that every `@builtin` name exists in `benitoite-core`'s built-in declaration catalog (`builtin_catalog`); a missing entry is a standard library source error (internal error). Agreement between the declaration catalog, declared types, and `benitoite-std`'s implementation table `PARTS` is verified by regeneration checks and tests of the language implementation.
- Built-in types get bindings as top-level types in their owning modules ("Types and functions special-cased by the language implementation" in [Library structure](../03-interop/03-01-library-structure.md)). `Unit` gets a prelude binding like `State`. Effects from the built-in effect table get bindings with `State` as a prelude name and `IO.All` as a top-level effect of prelude module `Benitoite.IO`.
- Built-in effects with operations such as `Console.Write` are written as ordinary effect declarations in standard library source, and their operations have the same effect-operation binding kind as user operations. For each built-in effect operation binding, name resolution looks up its `Benitoite` namespace name (`Benitoite.IO.Console.writeLine`, etc.) in the built-in declaration catalog and records the match in the built-in operation table ("Bindings and tables" below); a missing operation is a standard library source error (internal error). Desugaring uses this table to lower calls to built-in operations into built-in function applications `b[T̄; Ē]` ("Desugaring" in [Intermediate representations and desugaring](02-06-ir-and-lowering.md)). Operations not caught by any handler are executed by the language implementation via the corresponding handler-table function for that built-in function ("Built-in operations and handler tables" in [Runtime](02-09-runtime.md)).
- Built-in functions and helper functions used only inside standard library source are declared without `public`; they are accessible only inside their declaring module and are distinguished from user module names by binding ID, avoiding collisions even with identical names.
- When standard library module `Benitoite.X` declares a type `X` of the same name (such as type `List` in `Benitoite.List`), name `X` denotes the type in type position and the module as a qualifier segment; `List` in `List.map` looks up top-level names of module `Benitoite.List` as the module of type `List` ("Top-level namespace" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)).

[Provisional] Errors in standard library source are internal errors of the language implementation caught by tests of the language implementation ([Compiler testing strategy](../07-quality/07-03-compiler-testing.md)). On every check, loaded standard library modules run through name resolution through type checking alongside user modules.

[Decision] `Effect` is included among positions selecting an inner declaration with the same name as a standard module. The module binding of `Log` is not overwritten by a built-in root name, and identification of standard inner declaration `Log.Log` matches against the built-in effect table; canonical display `Log` is not applied to identically named user declarations. When a user module or similar shadows prelude `Log` in the diagnostic's module, W0501 replacements and E0501 suggestions write `uses Benitoite.Log`.

### Resolving scope arguments

[Decision] The name of a shorthand group is resolved only once on the first atom, reusing the succeeding effect binding for subsequent atoms so name-lookup and kind-error diagnostics and suggestions are not repeated per expanded atom.

[Decision] Argument kinds are checked only after confirming the effect binding and standard library ownership. Standard `File.Read` and `File.Write` normalize paths, and `Http.Connect` normalizes host-and-port pairs via `types::scope`. Paths are parsed via `scope::text::parse_pattern_text` for absolute, based, and `secrets` forms, with relative ranges anchored at `root`; name resolution reads neither OS paths nor environment variables. Identically named user effects do not receive these rules. `Failure.Fail` alone resolves one value type argument as before. Arguments on user effects or untargeted names such as `IO.All` or `State` report E0513. Writing type arguments on `File` or empty, wrong-count, wrong-kind, or malformed ranges reports E0520. `InvalidScope::Internal` is not treated as a user input error and is reported as `Internal` (CLI exit status 3).

[Decision] Normalized ranges are recorded in the range table keyed by annotation node ID and passed by type checking to effect atoms and type indices. Explicit duplicate identical atoms compare expanded names and ranges and show spans of both original elements. Range normalization never mutates AST tokens, groups, or element spans. Scope arguments on anything other than registered scoped standard value types or type aliases matching the rule below are rejected; this E0520 states that type arguments are expected when the binding has one or more type parameters, and otherwise states that it takes no scope arguments.

Once `File.Read` resolves to the standard effect, its scope-argument check rejects a list expression retained as a candidate, as in `uses File.Read[[secretPath]]`. E0520 points to the invalid element `[secretPath]`, including the inner brackets and excluding the outer brackets.

[Decision] For a type alias declaring one or more bracketed parameters that are all range parameters with no value parameters, bracketed actual arguments are partitioned in parameter declaration order: a closed `path` or `host` takes one element, a closed `endpoint` takes two elements (host and port), and a range variable takes one element regardless of kind. A port takes one element whether a single point or a closed range. The same rule applies to aliases with a single range parameter; aliases with value parameters do not partition bracketed actual arguments under this rule. Rationale: The two elements of an `endpoint` specify a single range rather than two independent scope arguments.

In a group parsed as scope-argument candidates, missing elements of the required shape, excess elements, or normalization failures report E0520. Missing elements identify the parameter name and kind; excess elements explain that each parameter takes one range; a trailing port after an `endpoint` range variable notes that the variable represents the entire endpoint. Range variable kinds are also checked. Closed `host` and `endpoint` values passing normalization and group checking undergo W0405 checking on their original specifications.

For example, given alias `Pair` with two `path` parameters, `Pair["/a", "/b"]` has a closed leading element and `Pair[P, "/b"]` mixes a name and a closed element; both resolve as scope-argument groups. Name-only `Pair[P, P]` resolves through type-argument syntax, looking up names as range variables at declared range-parameter positions. Too few resolved names in `Pair[P]` report E0410 during type checking. Excess range variables such as `Pair[P, P, P]` resolve positions beyond declared range parameters as type names, reporting E0304 on the excess range variable (or E0410 in type checking if the extra name also resolves as a type name).

### Pre-expansion of source location expressions

[Decision] After name resolution and before type checking, the pipeline expands zero-argument direct calls denoting the `Benitoite.SourceLocation.here` binding. Using the shared `IdGen`, it allocates node IDs for fields and literals and links the ordinary `Location` record name and three fields to resolved standard bindings, passing only ordinary records and literals to type checking, constant evaluation, and desugaring. No new core term is introduced for `here`.

[Decision] Invalid source location expressions such as value references or pipes report E0467 and replace the expression with an error expression (`Expr::Error`) having the same node ID and span. Error expressions follow existing type-checker recovery ("Error reporting and continuing checking" in [Type checker](02-05-typechecker.md)) so independent errors across the program are also reported. Constant-form E0433 is not stacked on the error expression itself, and functions containing error expressions do not emit W0501 suggestions based on lost argument effects. The diagnostic's primary span matches the error expression's span, which the type checker uses to identify the cause. For unannotated bindings/rebindings and unknown parts of compound types, types flowed back to the original value from later type annotations or argument requirements are not used as evidence for further downstream mismatches, while mismatches against known outer types, independent parts, or a binding's own type annotation remain reported. Direct calls with arguments are not replaced and fall through to normal arity/label diagnostics. Whenever any error exists, external verification, desugaring, and execution do not proceed.

[Decision] The doc runner passes `benitoite-core`'s existing `SourceMap` and original source at the start of checking and computes original comment positions before type checking and constant evaluation, without rewriting runtime values after restoring diagnostics or synthesizing user calls in internally generated code.

### Bindings and tables

[Decision] The `opaque` flag is stored only on `Binding.opaque` of `Data`/`Record` bindings. Looking up the parent type via `Ctor.data` for constructors and `Field.record` for fields, whenever the parent type's module differs from the usage site's `ModuleId`, E0340 is emitted in value, record construction/update, and constructor/record pattern positions, while type-reference positions are accepted. Passing through shared `checked_name`, `record_call_name`, and pattern lookup applies the same rule to automatic accessors, pipes, partial application, and value references. Type aliases are handled as existing type references without adding construction capabilities, and internal type/constructor tables are not reduced.

Public-contract checks exempt an opaque type's own constructor arguments and fields while keeping checks on declared type-parameter references and public function/method signatures. Declaration-only collection also preserves the flag and owning module in `resolved.bindings` so generation tools can determine usability from target modules.

[Decision] Name resolution does not mutate the AST and outputs the following tables ("Data between stages" in [Pipeline](02-01-pipeline.md)).

| Table | Key | Value |
|---|---|---|
| Binding table | Binding ID | Binding kind, name, declaring module ID, declaring node ID (table entry for built-in types and built-in effects), `span`, whether `public` only or `public(package)` was written, `opaque` flag for `Data`/`Record`, `@deprecated` string |
| Reference table | Node ID of name-use site | Binding ID |
| Range table | Node ID of scoped annotation | Kind-checked normalized closed range expression `RangeExpr` (`ResolveOutput.scopes`), holding only non-`Top` annotations |
| Export table | Module ID and name | `public` binding ID (`ResolveOutput.exports`) |
| Package visibility export table | Module ID and name | `public(package)` binding ID, held internally during name resolution |
| External declaration table | Binding ID of `@external` function or type | Attribute string and declaration span; external declaration verification adds component bytes and type conversion table for functions, or component bytes and resource export name for types ("Matching" in [External functions](../03-interop/03-10-external-functions.md)) |
| Built-in operation table | Binding ID of built-in effect operation | Built-in declaration catalog entry ("Storing standard library source" above) |
| Prelude-shadowing reference table | Node ID of reference where a user name shadowed a prelude name | Shadowed prelude binding ID |
| Declaration table | Node ID of name-binding site (declaration) | Binding ID |
| Standard library name index | Full name starting with `Benitoite` (`Benitoite.Option.Some`) | Binding ID. Contains public names of loaded standard library modules along with their constructors, fields, methods, and operations; the language implementation matches built-in types, functions, and effects by this name rather than spelling |
| Entry point | (Singleton) | Binding ID of top-level function `main` in the starting module, or empty if absent ("Declaration checks" below) |

[Decision] Constructor, field, method, and operation bindings inherit the visibility level of their enclosing declaration.

[Decision] Binding IDs are unique across the entire check and carry their declaring module ID. Cross-module references are linked to these IDs in the reference table (linking). Stages after desugaring refer to definitions by binding ID and do not handle module names or visibility ("Modules" in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md)).

[Provisional] Binding IDs are allocated from a per-check counter just like node IDs. Top-level declaration bindings are numbered in module ID order and declaration order within each module, so the same set of sources always receives the same IDs.

[Provisional] Binding kinds are as follows.

| Binding kind | Declaring node |
|---|---|
| Top-level function (including functions inside implementations) | Function declaration |
| Built-in function | Bodyless function declaration annotated with `@builtin` |
| Constant | Constant declaration |
| Data constructor | Data constructor declaration |
| Type, built-in type | Type declaration, built-in type table entry |
| Type alias | Type alias declaration |
| External type | Bodyless type declaration annotated with `@external` |
| Record | Record declaration |
| Field (also serves as field accessor function) | Field declaration |
| Type class | Type class declaration |
| Method | Method declaration |
| Effect, built-in effect | Effect declaration, built-in effect table entry |
| Effect operation | Operation declaration |
| Module | `import` declaration (name given to imported module); prelude modules and namespace root `Benitoite` are module-table entries |
| Type parameter, effect variable | Type parameter declaration |
| Local binding | Parameter, left-hand name and pattern variables of binding statements (`bind`/`shadow`), lambda parameter, pattern variables (including rest variable of list patterns), `with` binding, `handle` clause parameter |

Implementations (`implement`) have no name and create no binding. Functions inside implementations create bindings but are not entered into module top-level name tables or export tables; the type checker and desugaring refer to implementations by declaration node ID, and each implementation function's declaration name is linked to the type class method binding in the reference table as a method-use site.

Name-use sites are expression names, named types, effect names in `uses` lists, constructor and record patterns, field names in record construction and patterns, operation names in `handle` clauses, type class names in constraints, `implement`, and superclasses, module names in `import` declarations, and function-declaration name nodes inside implementations. Qualified names determine the binding denoted by each segment and record the final segment's binding in the reference table.

[Decision] For the code exploration check ("Stage progression when errors are found" in [Pipeline](02-01-pipeline.md)), name resolution also records a per-segment reference table: for a qualified name, the binding of each segment before the last (the `Shape` of `Shape.Circle`, the `Price` of `Price.total`) and the first segment of a builder's qualified name (the `SB` of `SB.append`), keyed by the node and the segment number. `refs` keeps only the binding of the last segment. The other tables and diagnostics are the same as those of ordinary name resolution, and ordinary checks do not build this table.

### Resolution procedure

[Decision] Name resolution operates on the entire program as a single unit, first collecting top-level declarations of all modules to build export tables and then resolving bodies.

[Provisional] Name resolution runs in the following order, processing modules in module ID order at every step.

1. Collect top-level names. Create bindings for each module's top-level declarations (functions, constants, types, type aliases, records, type classes, effects) and inner declaration names (constructors, fields, methods, effect operations) to build per-module top-level name tables and export tables; built-in type and effect bindings are also created here. Report "Top-level namespace" errors from [Names, scope, and modules](../01-spec/01-03-names-modules.md) (duplicate names, naming an item `Benitoite`), duplicate constructor names within one type declaration, duplicate field names within one record, identical effect and module names (except `Log.Log` matching standard `BuiltinEffectDef`), and operation names colliding with functions or constants in the same module.
2. Resolve `import` declarations. Link each `import` declaration's local name (last segment or `as` alias) to its target in the module table, reporting `import` declaration errors (below).
3. Resolve declaration signatures. Resolve parameter types, return types, and `uses` of functions, methods, and operations, type-parameter constraints, constructor argument types, field types, type alias right-hand sides, constant type annotations, type class superclasses, and `implement` type classes and target types.
4. Run declaration checks ("Declaration checks" below).
5. Resolve bodies. Traverse function bodies (including implementation functions) and constant expressions with a scope stack to resolve names.
6. Run post-body checks. Detect constant cycles ("Declaration checks" below). Constant-expression syntax restrictions are checked at the start of constant checking by the type checker ("Constant checking and evaluation" in [Type checker](02-05-typechecker.md)).

Steps 3 and 5 run independently per declaration so an error in one declaration does not block resolving others. Because all declarations are collected first, references do not depend on declaration or module order.

[Decision] Before traversing signatures, effect names and concrete types in `Module.file_uses` are resolved once in a context with no type or effect variables for that module, preserving original `NodeId`s and targets without re-resolving per function. Choosing one direct function with the widest visibility (`public`, or `public(package)` if none) as representative, visibility of these resolved references is checked once, while individual signature visibility continues to be checked per function.

[Decision] A `block` expression pushes one local scope level to resolve its inner statement sequence and pops it at the end, without changing builder-boundary markers. Rationale: To delimit only name scope while permitting dedicated operations on outer builders just like ordinary statement sequences.

### Errors in import declarations

[Provisional] Name resolution reports the following errors on `import` declarations ("Modules and imports (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)); missing files and similar errors are already reported during loading ("Module lookup" above).

- Two `import` declarations introduce the same local name; suggest writing `as` on at least one.
- Writing `as Benitoite`.
- An imported module's local name collides with a type, record, type class, effect, or type alias in the same file.
- Importing the same module twice in one file (even under different aliases).
- Writing `as` on a module declaring a built-in effect (including an alias identical to its original name). This applies when the target is a prelude or standard library module whose name with leading `Benitoite` stripped matches a module declaring any effect in the built-in effect table, determined from the table rather than spelling rules. Diagnostic E0339 is assembled after resolving that module's signatures and bodies. Its suggestion includes an edit deleting `as` through the alias plus edits replacing the leading segment of references to that alias in expressions, `uses`, types, and patterns in the same file with the original name. Collisions are checked solely against imports and top-level names; if the original name collides with another import or top-level name, omit reference edits and emit only the deletion edit with guidance to rewrite references. This error is not emitted on a second import of the same module (avoiding overlap with the duplicate-import deletion suggestion). Even after the error, a binding is created under the alias and, if the original name does not collide, also under the original name. Rationale: To avoid stacking spurious add-import suggestions on `uses` written with the original name.

[Provisional] Name-collision suggestions never suggest adding `as` to a module declaring a built-in effect, as doing so would trigger the error above.

- When two imports share a name, attach the add-`as` (or rename-alias) edit to the one not declaring a built-in effect. If either already wrote `as` on a built-in-effect module, its remove-`as` suggestion also resolves the collision, so no rename suggestion is stacked. When both declare built-in effects, emit no rename suggestion.
- When an import name collides with a top-level declaration and the imported module declares a built-in effect, omit an `as` edit and suggest renaming the declaration; if that import already has `as`, omit rename suggestions and defer to the remove-`as` suggestion.

An import name matching a prelude name is not an error: importing a different module shadows the prelude name ("Name lookup" below), while explicitly importing the same prelude module is not treated as shadowing.

### Declaration checks

[Provisional] Name resolution performs the following checks decidable from names and declaration relationships alone. Checks comparing types (such as overlapping implementations) and orphan instance checks after resolving target type constructors are performed by the type checker ("Implementation checks" in [Type checker](02-05-typechecker.md)).

| Check | Description | Defining location |
|---|---|---|
| Public contract | Types, type aliases, type classes, and effects appearing in signatures (including inside function types), `uses`, superclasses, and constraints of `public` or `public(package)` declarations have at least that declaration's visibility level; `public(package)` names from other modules are also checked | "Visibility (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md) |
| Type alias cycles | An alias does not reference itself directly or via other aliases; diagnostics display the cyclic alias chain | "Type aliases (first release)" in [Type system](../01-spec/01-06-type-system.md) |
| Superclass cycles | Superclass relationships among type classes contain no cycles | [Type system](../01-spec/01-06-type-system.md) |
| Type class method names | No two methods in one type class declaration share a name | [Type system](../01-spec/01-06-type-system.md) |
| Implementation methods | Every function in `implement` names a method of the type class, and every method is defined exactly once | [Type system](../01-spec/01-06-type-system.md) |
| Constant cycles | A constant's constant expression does not reference itself directly or via other constants; diagnostics display the cyclic constant chain (checked in step 6) | [Names, scope, and modules](../01-spec/01-03-names-modules.md) |
| Location of `main` | Looks up only top-level function `main` in the starting module as the program entry point and passes its binding to the type checker; `main` in other modules is an ordinary function. Missing `main` or invalid signatures are reported by the type checker | "Starting module (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md), [Effects](../01-spec/01-07-effects.md) |

[Provisional] Referencing a `@deprecated` declaration by name from outside that declaration emits a warning from name resolution displaying the attribute string ("Attributes (first release)" in [Syntax](../01-spec/01-02-syntax.md)). Warnings do not block subsequent stages ([Pipeline](02-01-pipeline.md)).

[Decision] Dedicated standard names `StringBuilder`, `ListBuilder`, and `BytesBuilder` are identified by a private contract table keyed by standard `ModuleId` without adding ordinary `BindingKind` variants or declaration types. Local bindings receive ordinary `BindingId`s, recording classification, declaration node, and capture boundary in `builder_decls`. `builder_binds` and `builder_calls` identify dedicated-annotated declarations and direct operations by node ID, checking dedicated targets and boundaries before recording ordinary value references; import aliases are matched through ordinary module bindings.

### Name lookup

[Provisional] The scope stack pushes one level upon entering a function body, block, lambda, `match` branch, `handle` clause, or `with`, and pops upon exit. Each level maps names to binding IDs and holds only local names, never top-level names. Adding an existing name to the same level occurs only for `shadow` in the same block, replacing the earlier binding. Bindings enter a level at the following points ("Scope of local bindings" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)).

- Binding statements add all names bound by the left-hand pattern to the current level after resolving the right-hand side.
- `with` bindings add each name in written order immediately after resolving its right-hand side, allowing subsequent binding right-hand sides and the body to use earlier bindings ([Resource management](../01-spec/01-10-resources.md)).
- `match` branches add pattern variables before resolving the guard and body.
- `handle` clauses add parameter names before resolving the clause body.

[Provisional] For patterns in `match` branches, the following rules apply ("Pattern extensions (first release)" in [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md)).

- Comma-separated alternatives are required to bind the same set of names; any mismatch is an error whose diagnostic reports missing and extra names. Type agreement is checked by the type checker.
- Variables of the same name across alternatives share one binding ID: the binding table's declaring node is the variable node in the first alternative, and variable nodes in later alternatives link to that binding in the reference table so body references denote a single binding regardless of which alternative matched.
- Binding the same name twice within one pattern (one alternative) is an error; `rest` in a list pattern `..rest` counts as a pattern variable.
- Giving a `match` branch pattern variable the same name as a top-level constant visible at that position is an error suggesting comparing in a guard. Rationale: Because a lowercase name in a pattern binds a new variable rather than matching a constant, a branch intended to match a constant would match every value. On the left-hand side of binding statements and in parameters, shadowing a constant name is permitted.

[Provisional] Immediately before adding bindings to a level, check the "Shadowing" rules of [Names, scope, and modules](../01-spec/01-03-names-modules.md). "Visible as a local name" holds when the name exists in any level on the scope stack; top-level functions and constants are not on the stack and are not counted. The checks are as follows.

- `bind` statements: no left-hand variable may exist on the stack. If all exist on the stack, report an error suggesting `shadow`.
- `shadow` statements: the left-hand side binds at least one variable and all of them exist on the stack. If none exist on the stack, report an error whose diagnostic suggests `bind`; if the left-hand side binds no variables (patterns consisting only of literals and constructors, or `_`), report an error whose diagnostic suggests `bind _ <- e`.
- If a binding statement's left-hand pattern mixes names on the stack and names not on the stack, report an error for both `bind` and `shadow`, suggesting splitting the bindings.
- Keywordless bindings (lambda parameters, `match` branch pattern variables, `handle` clause parameters, `with` bindings): no bound name may exist on the stack; if present, report an error suggesting renaming. Because alternatives of a `match` branch share one binding per name, this check runs once per branch name set rather than per alternative. Because `with` bindings enter the level in written order, duplicating an earlier binding in the same `with` is also an error. Function declaration parameters enter an empty stack and never trigger this check.

Every such diagnostic attaches the declaring span of the stack binding as a secondary label to show the shadowed binding (or its absence). Diagnostic codes follow "Diagnostic codes" in [Diagnostics engine](02-10-diagnostics.md); suggestions are shown as `help:` text without editing source.

[Provisional] Name lookup order implements "Resolution of unqualified names" and "Resolution of qualified names" in [Names, scope, and modules](../01-spec/01-03-names-modules.md) as follows.

- Unqualified lowercase names are looked up in the scope stack (innermost first), then top-level functions, constants, and effect operations declared in the same module.
- Unqualified uppercase names in type and `uses` positions are looked up in active type parameters and effect variables, top-level names of the same module, import local names, and prelude names, in that order.
- Qualified names look up the first segment in type parameters and effect variables (in type and `uses` positions only), top-level uppercase names of the same module, import local names, prelude names, and namespace root `Benitoite`, in that order; each subsequent segment is looked up inside the target of the preceding segment. Lookups inside other modules use their export tables, plus package visibility export tables when in the same package. Dependency modules with the same leading segment (dependency alias) belong to the same package; entry and user modules form one package; prelude and standard library modules form one package; settings files share a package with no module.
- Inside namespace root `Benitoite`, only prelude modules and prelude names `Unit` and `State` can be looked up; non-prelude standard library modules cannot be accessed as `Benitoite.IO.Console` even when imported.
- In the starting module and user modules, whenever a name (or the first segment of a qualified name) resolves to a binding different from an identically spelled prelude name, record the reference in the prelude-shadowing reference table regardless of syntactic position (expression, type, `uses`, constructor, or type class). When the first segment shadows the prelude and the second segment reports E0303 or E0330, name resolution attaches a shadowing note and a secondary label at the shadowing declaration or import (distinguishing local declarations from imports); if the shadowed prelude binding exports that segment name, suggest inserting `Benitoite.` before the first segment. In the type checker, when either side of an E0401 expected/actual mismatch contains a same-module type `X` shadowing prelude `X` while the other side contains prelude `X`, or when an E0410 written type resolves to such a declaration, attach a note explaining that prelude `X` can be written `Benitoite.X` (without a replacement edit). Valid references emit no warning.
- Pipes and placeholders are traversed as written in the AST; placeholders are not names and are not resolved.

### Errors and suggestions

[Provisional] Name resolution reports the following errors, continuing to resolve other names after reporting an error; unresolved names are omitted from the reference table.

- Unknown names (unqualified names and any segment of qualified names), reporting the failing segment's span.
- Non-public names (private names in other modules and `public(package)` names in other packages), distinguished from unknown names and reporting that the name is not public ("Visibility (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)).
- Kind mismatches (unqualified type names in expressions, effects in type position, names qualified by a type alias, etc.; [Names, scope, and modules](../01-spec/01-03-names-modules.md), [Type system](../01-spec/01-06-type-system.md)). Names in `handle` clauses are looked up like lowercase expression names, and whether they denote operations is checked by the type checker ("Position checks" in [Type checker](02-05-typechecker.md)).
- Duplicate names (step 1 of "Resolution procedure" above, parameter lists, within a single pattern, type parameter lists); duplicate clauses for the same operation in one `handle` are reported by the type checker ("Position checks" in [Type checker](02-05-typechecker.md)).
- A type parameter sharing a name with a top-level uppercase name or `Benitoite`.
- A name in a `uses` list that is neither an effect variable nor an effect (such as a type, type parameter, or module name).
- Field names in record construction or patterns that do not match the record declaration's fields ("Records (first release)" in [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md)).
- Binding-keyword mistakes from "Name lookup" above (swapping `bind` and `shadow`, mixed left-hand variables, variableless `shadow`, shadowing of local names in keywordless bindings).
- Errors from "Errors in import declarations" and "Declaration checks" above.

[Decision] A non-effect name in the second or later position of a `uses` list may result from longest-match `uses` parsing after a function type consuming the next element of an enclosing type list. In that case, the diagnostic shows `help:` suggesting parenthesizing the function type carrying `uses` (`function((function() -> Unit uses Console.Write), Integer) -> Unit`; "Type parsing" in [Lexer and parser](02-03-frontend.md)); in the first position, it reports only that the name is not an effect.

[Decision] In `uses IO`, `IO` is a prelude module rather than an effect; the diagnostic suggests `uses IO.All` ("Built-in effects" in [Effects](../01-spec/01-07-effects.md)).

[Decision] Public-contract E0329 shows the visibility levels of both the declaration and the referenced name. For private declarations it offers inserting `public ` or `public(package) `, and for a `public(package)` type referenced by a `public` declaration it offers deleting `(package)`. When E0330 fires on a dependency's `public(package)` name, it notes that the name is usable only within the same package and emits no edit touching the dependency; for private root names it continues suggesting inserting `public `.

[Decision] Diagnostics for missing middle segments of qualified names (E0303) and non-public names (E0330) display the prefix before the missing segment as written in source, preserving aliases (`String`, `Benitoite.String`, `S`). Suggestions that change visibility levels display the original name of the declaring module. Rationale: Showing written names identifies the reference error, while showing declaring module names tells the reader which file needs editing.

[Provisional] Diagnostics for unknown names attach the following suggestions.

- Missing `import` declarations. When the first segment of a qualified name is not found and matches the final segment of a standard library module name (`Console`, `Json`, etc.), suggest an `import` declaration such as `import Benitoite.Unofficial.IO.Console` ("Resolution of qualified names" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)). Also suggest when the preceding segment denotes the namespace root or a prelude/standard module and prefix segments match the path of a standard module requiring import, ignoring leading `Benitoite`. For `Benitoite.Unofficial.<module-path>.<name>`, search for the longest-matching unofficial module path after `Unofficial`. In this case, combine inserting the `import` and replacing `IO.Console` etc. with the imported name into one suggestion. If already imported, suggest using that name (including any alias) with a reference replacement only. If the imported name collides with another import or top-level name in the same file, suggest using `as <name>` in text only. For unofficial modules, show the unofficial import name (`import Benitoite.Unofficial.IO.Console`). Because unloaded standard modules are absent from name tables, candidates are searched in the built-in standard library module list.
- Standard library legacy names and aliases used in other languages. This table is checked before edit-distance suggestions and, on a hit, shows only the single right name, citing the renaming version (`0.0.1`) for legacy names. When argument count and order match, attach an edit replacing the missing segment with the right name. Legacy module names such as `Int` are shown from the same table, including root-qualified forms like `Benitoite.Int`: `Int.abs` becomes `Integer.absolute`, and when the next segment exists in the new module as in `Int.toString`, only the first segment is replaced. Standalone legacy names attach an edit only when the target denotes a standard module valid for the syntactic position; when the next segment cannot be resolved, text only is shown. Because `List.count` cannot be distinguished from a predicate-taking call, `List.length` is shown in text only. Keyword legacy names and aliases (`Int.mod`, `Option.bind`) are handled by parser E0216 using the same table indexed by the preceding segment's spelling without resolving import aliases.
- Unitless operations such as `String.length` emit the suggestions specified in [Basic types semantics](../01-spec/01-04-types-basic.md). Missing `unwrap` or `expect` on `Option` or `Result` modules suggests `unwrapOr` and `match`, displaying the module name as written in the reference.
- Close spellings. Candidates are same-kind names visible at that position (for unqualified names, active local bindings and same-module top-level names; for qualified names, names inside the preceding segment's target, restricted to names at visible visibility levels for other modules) within edit distance (Levenshtein distance) 2, showing up to 3 sorted by ascending distance, alongside any dedicated unit or `unwrap` suggestion.
- Writing `Option` or `Result` constructors unqualified (`Some(x)`, `Ok(x)`, `Err(e)`) suggests their qualified forms ("Resolution of unqualified names" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)).

[Decision] On E0303, classification runs in the order: inserting `Benitoite.` for a shadowed prelude, missing mid-segment import, record construction, legacy-name/alias table, dedicated suggestions and close spellings—emitting only the first matching category. When none produces a suggestion, attach a note listing up to 40 names accessible at that position in alphabetical order (showing the first 40 plus remaining count if more exist, or omitting the note if empty). Rationale: To prioritize actionable fixes when known, and otherwise provide concrete material for finding existing names.

[Decision] On E0304 when a record name is written in value position, suggest construction using field names in declaration order (`Point(x: ..., y: ...)`). The same guidance is shown on record E0303 when the missing name is `new`, `create`, `make`, `of`, or `init`. The qualified name written in the reference is used: for an identically named record in a user module, append the record name to the module reference name (`G.Geometry(...)` for `import Geometry as G`), keeping the module reference name alone only when a standard library module shares its name with a type. Constructor patterns receive no construction guidance, and no construction guidance attaches a replacement edit. Rationale: Names alone cannot determine the values to pass to each field.

### Unit of type checking

[Decision] Type checking operates on the entire program (including loaded standard library modules) as a single unit, first checking declarations (types, type classes, implementations, function signatures) across the entire program and then checking function bodies one by one ([Pipeline](02-01-pipeline.md), [Type checker](02-05-typechecker.md)).

### Initialization and incremental processing

[Provisional] Top-level value definitions are restricted to constants whose values are determined before execution ("Starting module (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)). Constant values are computed during type checking ("Constant evaluation" in [Pipeline](02-01-pipeline.md)), and there is no module initialization step when starting execution.

[Decision] Incremental processing that rechecks only changed modules is excluded from the first release; every check reloads and rechecks all modules.
