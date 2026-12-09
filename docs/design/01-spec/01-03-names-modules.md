# Names, scope, and modules

## Purpose and scope

This chapter specifies bindings, shadowing, visibility, and modules and `import`. It also covers whether cyclic imports are allowed and the user-observable rules for top-level initialization order.

The rules in this chapter specify the first release as well as the dependency package names and imports added afterward as experimental. Value definitions cannot appear at the top level ([Syntax](01-02-syntax.md)). Because constants are restricted to constant expressions whose values are determined before program execution, no initialization-order rules are needed. Rules for dependency aliases and package names are specified in "Importing dependency packages" below.

## Background

The lexical forms of identifiers (lowercase and uppercase identifiers) are specified in [Lexical structure](01-01-lexical.md), and the grammar of declarations, expressions, and patterns is specified in [Syntax](01-02-syntax.md). Types of bound entities are specified in [Type system](01-06-type-system.md).

In this chapter, a "binding" is a pair of a name and the entity it denotes (a function, value, type, module, constructor, type parameter, or effect).

## Specification

### Kinds of names

[Provisional] Names are divided by their leading character as follows:

| Kind | Entities denoted | Binding constructs |
|---|---|---|
| Lowercase name | Values (including functions) | Top-level function declarations, function and lambda parameters, binding statements (`bind`, `shadow`), pattern variables, constant declarations, `with` bindings, `handle` clause parameters |
| Uppercase name | Types, modules, effects, data constructors, type parameters, effect variables, type classes | Type declarations (`data`), constructor declarations, function type parameter lists, prelude, record declarations, type class declarations, implementation type parameter lists, `import` declarations, effect declarations, type alias declarations, files and directories under the root directory (module names) |

`_` is not a name and binds nothing ([Syntax](01-02-syntax.md)).

### Top-level namespace

[Decision] Top-level uppercase names (type, module, and effect names) share a single namespace. A type name also serves as a module of the same name.

[Decision] An effect name does not serve as a module. An effect is a single name in the namespace of its declaring module, and its operations are functions of that declaring module. From other modules, the effect is written qualified by module name (`Logging.Log`) and its operations as `Logging.write`. A single name denotes only one of a module, type, or effect. Users cannot declare an effect with the same name as its module (`effect Log` inside module `Log`), with the sole exception of `Log.Log` matching the standard registration.

- A user-declared type's module contains the type's constructors (`Shape.Circle`).
- A prelude type's module contains functions operating on that type (`List.map`, `Integer.toString`). The modules for `Option` and `Result` also contain their constructors (`Option.Some`, `Option.None`, `Result.Ok`, `Result.Error`). `List` does not expose constructors.
- The scope of the prelude and the placement of IO modules are specified in "Standard library namespace and prelude (first release)" below.

[Provisional] This namespace also contains record names, type class names, type aliases, and names bound by `import`. Type aliases do not serve as modules. Module contents extend as follows:

- A record name also serves as a module of the same name containing its field accessor functions (`Person.name`).
- A type class name also serves as a module of the same name containing its type class methods (`Show.show`).
- Modules of prelude types that expose constructors (`IOErrorKind`, `NetworkErrorKind`, `ByteOrder`, `RoundingMode`) contain those constructors. Like user-declared types, these constructors are written qualified by type name (`IOErrorKind.NotFound`, `ByteOrder.BigEndian`, `RoundingMode.HalfToEven`; [Basic types semantics](01-04-types-basic.md), [Error handling](01-09-errors.md), [Standard library](../03-interop/03-06-stdlib.md)).
- The modules for the tuple types `Pair` and `Triple` contain element accessor functions (`Pair.first`, and so on). Because their constructors share the type name, they are written unqualified ("Resolution of unqualified names" below).

The full list of names defined by the prelude is specified in [Standard library](../03-interop/03-06-stdlib.md) and [Effects](01-07-effects.md).

[Provisional] For top-level names, the following cases are errors:

- Giving any two of type, type alias, record, type class, effect declarations, and `import` names the same name (effect names belong to this namespace as stated above).
- Giving any two of top-level functions, constants, and effect operations the same name.
- Naming a top-level uppercase declaration (type, type alias, record, type class, or effect) `Benitoite`. The namespace root `Benitoite` cannot be shadowed by user names so that names starting with `Benitoite` always refer to the standard library ("Modules and imports (first release)" below).

A user name matching a prelude name is not an error; the user name shadows the prelude name ("Standard library namespace and prelude (first release)" below).

[Provisional] The prelude defines no lowercase names usable unqualified. All prelude functions are used qualified by module name, so top-level function names never collide with prelude names.

[Provisional] Top-level declarations are visible throughout their declaring module regardless of declaration order. Functions can call themselves and other top-level functions (recursion and mutual recursion).

[Decision] Constants can also be referenced regardless of declaration order. If a constant's constant expression refers to itself directly or through other constants, it is an error, and the diagnostic shows the cycle of constants. Type alias cycles are specified in "Type aliases (first release)" in [Type system](01-06-type-system.md).

### Resolution of qualified names

[Decision] A qualified name (dot notation in [Syntax](01-02-syntax.md)) consists of one or more dot-separated uppercase names followed by a final uppercase or lowercase name, with no limit on the number of segments. Qualified names are resolved segment by segment from left to right:

1. Look up the first name in order: type parameters and effect variables in scope at that position (in type and `uses` positions only), top-level uppercase names of the same module, names bound by `import`, prelude names, and the namespace root `Benitoite`. If none matches, it is an error. Because user names cannot be `Benitoite` ("Top-level namespace" above, "Scope of type parameters and effect variables" and "Modules and imports (first release)" below), a leading `Benitoite` always refers to the namespace root.
2. Look up each subsequent name inside the entity denoted by the preceding name:

   | Entity denoted by preceding name | Names looked up inside |
   |---|---|
   | Namespace root `Benitoite` | Prelude names (below) |
   | Module | Top-level functions, constants, types, type aliases, records, type classes, effects, and effect operations of that module (for imported modules, only those marked `public`; "Visibility (first release)" below) |
   | Type | Constructors of that type |
   | Record | Record construction and field accessor functions (`Person.name`) |
   | Type class | Methods (`Show.show`) |

3. An internal declaration with the same name as a standard module is chosen over the standard module in `uses` positions as well as type, value, record, type class, and constructor positions. If the final name does not denote an entity valid in that syntactic position (value, constructor, or record construction in expressions; type in type positions; effect in `uses`; constructor or record in patterns), it is an error.

Thus `Geo.Shape.Circle` resolves to constructor `Circle` of type `Shape` in imported module `Geo`, and `Benitoite.Option.Some` resolves to constructor `Some` of prelude `Option`. In `M.R(...)` where `R` is a record in `M`, `M.R` resolves to record construction ("Records (first release)" in [Syntax](01-02-syntax.md)).

`A` is never looked up as a local binding, nor is the name to the right of a dot looked up from a value's type.

Diagnostics for a nonexistent name suggest similarly spelled names visible at that position (prelude names, `import` names, top-level names of the same module, type parameters, local bindings). When a failure occurs at the second or later segment of a qualified name, candidates are chosen from the module or type denoted by the preceding segment. When the first name is an unimported standard library module (such as `Console`), the diagnostic suggests the missing `import` declaration (`import Benitoite.Unofficial.IO.Console`, using the import name for unofficial modules as below). Suggestions for unitless names (such as `String.length`) are specified in [Basic types semantics](01-04-types-basic.md).

### Resolution of unqualified names

[Provisional] An unqualified lowercase name in an expression is looked up in order:

1. The innermost local binding in scope at that position.
2. Top-level functions, constants, and effect operations declared in the same module.

If neither matches, it is an error.

[Provisional] Unqualified uppercase names cannot be written in expressions or patterns, except for two cases:

- Record type names, solely in record construction and record patterns ([Algebraic data types and pattern matching](01-05-data-types.md)).
- Constructors of single-constructor types whose constructor has the same name as the type (`Pair(1, "one")`, `case Pair(a, b) ->`), including user-declared types of the same shape.

Writing a type name or module name without a dot in an expression is an error. Writing a constructor without qualifying by type name (`Some(x)`, `Circle(r)`) produces a suggestion with the qualified form (`Option.Some(x)`, `Shape.Circle(r)`), searching prelude types, imported module types, and same-module types and showing all matches if multiple exist; `Err(e)` suggests `Result.Error(e)`.

[Provisional] An unqualified uppercase name in type position is looked up first among the enclosing function's type parameters, then among top-level type names. An unqualified name after `uses` is looked up first among the enclosing function's effect variables, then among effect names (effects declared in the same module and the prelude effect `State`). Effects from other modules are written qualified (`Console.Write`, `IO.All`). Any other name (such as `Integer`) is a name-resolution error. Diagnostic suggestions depend on position: if the first name in `uses` is not an effect, suggest qualifying an effect from another module; if a second or later name is not an effect, suggest parenthesizing the function type in case the name belongs to an enclosing list such as parameter types ([Syntax](01-02-syntax.md)). Writing module `IO` alone suggests `IO.All`.

### Source location expression

[Decision] `here()` in the unofficial prelude module `SourceLocation` is a source location expression usable only via zero-argument direct call. Its type is the ordinary record `SourceLocation.Location`, where `file` is the source display name and `line` and `column` are 1-based line and Unicode code point column numbers at the start of the call expression. An entry specified by absolute path uses only the file name, while relative display names and dependency package identifiers are preserved. File-opening permissions and call stacks are not included in the value.

[Decision] An import alias referring to the standard binding is treated as the same expression, whereas a user-defined function of the same name is treated as an ordinary function. Converting to a function value or piping is E0467, while extra arguments (including placeholders) prioritize ordinary arity/label diagnostics. Caller locations are not propagated automatically into wrapper functions. Documentation-comment examples use the original comment location. Users are also allowed to construct `Location` directly.

### Scope of type parameters and effect variables

[Provisional] Type parameters and effect variables declared in a function declaration's type parameter list ([Type system](01-06-type-system.md)) are in scope in the function's parameter types, return type, `uses`, and type annotations inside its body. Type parameters of a type declaration are in scope in its constructor argument types.

[Provisional] Names of type parameters and effect variables must be unique within the same list. They must not match top-level uppercase names of the same module, `import` names, prelude names (`function f[List](...)` is an error), or `Benitoite`. Although top-level user declarations shadow prelude names ("Standard library namespace and prelude (first release)" below), type parameters and effect variables cannot shadow prelude names.

[Decision] Effect names and type arguments in a file-level effect declaration are resolved against the file's top-level, `import`, and prelude names. Function type parameters and effect variables are not in scope in this declaration. Unbound names are reported once at the declaration site. Effects and types added to public functions are also subject to public-contract visibility checking.

### Scope of local bindings

[Provisional] The scopes of local bindings are as follows:

| Binding | Scope |
|---|---|
| Function and lambda parameters | Body of that function or lambda |
| Binding statement `bind x <- e` / `shadow x <- e` | From the next statement through the end of the same block, excluding `e`; for a pattern on the left-hand side, all pattern variables share this scope |
| `match` branch pattern variables | Guard and body of that branch ([Algebraic data types and pattern matching](01-05-data-types.md)) |
| `handle` clause parameters | Body of that clause |
| `with` bindings | Body of that `with` |

[Decision] A block expression `block ... end block` introduces a new local scope: outer names remain visible and inner bindings go out of scope at `end block`. The `bind`/`shadow` rules for hiding visible names are the same. `block` is not a builder capture boundary, so outer builders can be used with dedicated operations.

[Decision] Local names of `StringBuilder`, `ListBuilder`, and `BytesBuilder` are likewise in scope only in subsequent statements of the same block, except that outer builders cannot be referenced inside `lambda`, `lazy`, partial application, or `handle` clauses (including `Fail` clauses). The boundary for partial application includes both the callee expression and fixed arguments. Builders declared inside a boundary and ordinary values copied before a boundary can be used. Import aliases are recognized only when resolving to the same standard module; user declarations with the same spelling receive no special treatment.

Inside the right-hand side `e` of a binding statement, the name being bound refers to any outer binding of that name in scope. Thus binding statements are not recursive; recursive functions are declared at top level.

```text
function f(x: Integer) -> Integer
  shadow x <- x + 1     // x on the right is the parameter x
  return x * 2          // x bound on the left
end function
```

[Provisional] Writing the same parameter name twice in one function or lambda parameter list is an error. Binding the same variable name twice in one pattern is also an error ([Algebraic data types and pattern matching](01-05-data-types.md)).

[Decision] Call-site `name:` labels and parameter names inside function types are neither local references nor bindings and are not entered into the value name-resolution table. Uniqueness of parameter names inside a function type is checked, with duplicates reported as E0310. Actual parameter bindings of functions and lambdas and local names of handler clauses retain normal scope.

### Shadowing

In this section, "local names" refers to function and lambda parameters, names bound by preceding binding statements, `match` branch pattern variables, `handle` clause parameters, and `with` bindings in scope at that position (preceding section). Top-level functions and constants are not counted as local names.

[Provisional] `shadow` is valid but discouraged; in general, bind once with distinct names reflecting each value's meaning. Avoid even intentional name reuse so values before and after transformation and their referents stay distinct by name. The language implementation emits no warning.

[Decision] Shadowing a local name can be written only with `shadow` in a binding statement, under the following rules:

- `bind` can be written only when the variable on the left-hand side is not visible as a local name at that position; if visible, it is an error suggesting `shadow`.
- `shadow` can be written only when the variable on the left-hand side is visible as a local name; if not visible, it is an error suggesting `bind`.
- With a pattern on the left-hand side, all pattern variables must be not-visible (`bind`) or all must be visible local names (`shadow`). Mixing both is an error suggesting splitting the bindings.
- Because top-level functions and constants are not local names, binding the same name with `bind` to hide them is allowed, so adding a top-level function does not break existing `bind` statements.
- Non-keyword bindings (function and lambda parameters, `match` branch pattern variables, `handle` clause parameters, `with` bindings) hiding a visible outer local name are errors suggesting renaming. Parameters of a function declaration are its outermost bindings and cannot shadow local names.

[Provisional] `shadow` cannot be written with a left-hand side that binds no variables (`_`, or patterns containing only literals or constructors); write `bind _ <- e`, because `shadow` signals lexically that a name is being shadowed.

```text
function normalize(text: String) -> String
  bind trimmed <- String.trim(text)
  bind spaced <- String.replace(s: trimmed, old: "\t", new: " ")
  bind words <- String.split(s: spaced, separator: " ")
  return String.join(xs: words, separator: " ")
end function
```

This example shows the recommended style using distinct names. `shadow x <- x + 1` in the preceding section is kept to illustrate the syntax and scope of intentional shadowing.

The library functions in this example (`String.trim`, and so on) are specified in [Standard library](../03-interop/03-06-stdlib.md). The following example is an error because the lambda parameter `sum` shadows the outer local name `sum`:

```text
function total(items: List[Integer]) -> Integer
  bind sum <- 0
  return List.fold(xs: items, initial: sum, f: lambda(sum, x) return sum + x end lambda)
end function
```

The value of a binding shadowed by `shadow` does not change; outside the scope of `shadow`, the shadowed binding becomes visible again.

[Decision] Top-level constants may also be hidden by binding statements and parameters. However, naming a `match` branch pattern variable the same as a visible constant is an error ("Patterns" in [Algebraic data types and pattern matching](01-05-data-types.md)).

### Modules and imports (first release)

[Decision] One source file is one module. A root module's name is determined by its path from the root directory; dependency modules follow "Importing dependency packages" below. `Lib/Text.bnt` under the root has module name `Lib.Text`. Module names are not declared inside files. For how the root directory is selected, see "Starting module (first release)" below. The script file extension is `.bnt`.

[Decision] Other modules are imported by writing `import Name`.

```text
import Lib.Text
import Lib.Geometry.Shape as GShape
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  Console.writeLine(Text.slug("Hello World"))
end function
```

- An imported module is used by the last segment of its name (`Text`), or by the `as` name (`GShape`) if present. `as` cannot be used on modules declaring built-in effects (see the error list below).
- Imported modules are always used qualified; there is no unqualified import form.
- Only files in or under the root directory, modules of declared dependency packages, and standard library modules ("Standard library namespace and prelude (first release)" below) can be imported.
- Imported file and directory names (excluding the extension) must be uppercase identifiers; names not matching this form (`my-lib.bnt`, `lib/text.bnt`) cannot be imported.

[Provisional] For `import`, the following cases are errors:

- The corresponding file (`Lib/Text.bnt` under root for `Lib.Text`) does not exist or cannot be read. File and module name matching is case-sensitive.
- Resolving symlinks for the corresponding file points outside the root directory or package root being searched.
- Importing the starting file.
- Attempting to import a file or directory named `Benitoite` directly under the root directory; names starting with `Benitoite` always refer to the standard library.
- Writing `as Benitoite`, for the same reason.
- Writing `as` on a module declaring built-in effects (`Benitoite.IO`, `Benitoite.IO.Console`, `Benitoite.IO.File`, `Benitoite.IO.Process`, `Benitoite.IO.Clock`, `Benitoite.IO.Random`, `Benitoite.Network.Http`, `Benitoite.Assert`; "Built-in effects" in [Effects](01-07-effects.md)), including aliasing to the original name (`import Benitoite.Unofficial.IO.Console as Console`). Rationale: Allowing aliases would let `import Benitoite.Unofficial.IO.File as Console` followed by `uses Console.Write` make the effect name in `uses` disagree with the actual operation, breaking the premise that reading `uses` reveals the operations performed; aliasing to the same name has no meaning and avoiding exceptions keeps the rule concise.
- Two imports having the same last segment (or `as` name); at least one must use `as` (if one declares built-in effects, attach `as` to the other).
- An imported module name colliding with a type, record, type class, effect, or type alias name in the same file (top-level uppercase namespace).
- Importing the same module twice in one file, even under different aliases.

[Decision] Imports of the same module refer to the same module regardless of where the import is written or its `as` alias. Root module identity is determined by path from the root directory, and dependency module identity by dependency alias and path from the package root. Thus a type from a module is the same type wherever imported.

[Provisional] Modules imported by an imported module are not visible to the importer: if module `A` writes `import Lib.B`, a module importing `A` cannot write `A.B`.

### Standard library namespace and prelude (first release)

[Decision] The standard library is the totality of modules shipped with the language implementation under namespace `Benitoite`. The prelude is the portion of the standard library usable without `import`. Whether a function is implemented in the host language or written in Benitoite is independent of whether it is in the prelude.

- A prelude name `X` can be written `X` without `import`, or `Benitoite.X` (`List.map` or `Benitoite.List.map`). Types, modules, and effects in the prelude are specified in [Standard library](../03-interop/03-06-stdlib.md).
- IO modules live under `Benitoite.IO` (`Benitoite.IO.Console`, `Benitoite.IO.File`, `Benitoite.IO.Process`, and so on). These and other non-prelude standard library modules require `import` and cannot be used by full name (`Benitoite.IO.Console.writeLine`) without `import`.
- The prelude module `IO` (`Benitoite.IO`) provides `IO.All`, bundling `State` and the effects of modules under `Benitoite.IO`. Effects under `Benitoite.Network` (network effects), `Assert.Check`, and `Log` are excluded from `IO.All` ([Effects](01-07-effects.md)). `IO.All` can be written without `import`.
- If a top-level declaration or `import` name in a user module matches a prelude name, the user name takes precedence and shadows the prelude name; the shadowed prelude name remains accessible as `Benitoite.X`.
- `Log` and `SourceLocation` are unofficial prelude modules that can also be explicitly imported. `uses Log` selects the standard internal declaration `Log.Log` with canonical name `Log`. Aliasing `Log` with `as` is forbidden (resolve collisions by renaming on the user side or using full standard qualification); aliasing `SourceLocation` with `as` is allowed.
- The language implementation matches built-in types, modules, and effects by their identity under `Benitoite` rather than by spelling; a user declaration with the same spelling is not treated as built-in.

[Decision] Each standard library module has status either "standard" or "unofficial", specified in [Standard library](../03-interop/03-06-stdlib.md).

- An unofficial module `Benitoite.X.Y` is imported with `Unofficial` inserted after `Benitoite` (its import name, e.g. `import Benitoite.Unofficial.IO.Console`). After import, it is qualified by its last segment or `as` name just like standard modules (`Console.writeLine`, `uses Console.Write`). Unofficial modules are excluded from the prelude except `Log` and `SourceLocation`.
- Importing an unofficial module as `Benitoite.X.Y` or importing a standard module with `Benitoite.Unofficial` inserted are both errors, with diagnostics suggesting the correct import name.
- Module identity and built-in matching by the language implementation use the `Benitoite.X.Y` name even for unofficial modules; the import name appears only in `import` declarations.
- Prose and examples in this part also write `Benitoite.X.Y` for unofficial modules; while a module remains unofficial, read example `import` declarations with its import name.

### Visibility (first release)

[Decision] By default, top-level functions and types are usable only within their declaring module. Declarations marked `public` are usable from importing modules; declarations marked `public(package)` are usable only from modules in the same package. In a dependency package, modules under its root form one package; the entry file and modules under its root also form one package, and declarations in the entry file may carry `public(package)`. `public data` exports the type and all its constructors.

[Decision] Pattern matching on `@extensible` types uses the same package boundary: other modules in the same package can judge exhaustiveness using declared constructors, while external modules also require a pattern covering future shapes ([Algebraic data types and pattern matching](01-05-data-types.md#extensible-types)). The standard library and prelude are treated as one package. Rationale: To align defining-side boundaries across visibility and exhaustiveness checking.

[Provisional] Visibility of records, type classes, effects, constants, and type aliases is as follows:

- `public record` exports the record type, construction, update, patterns, and field accessor functions; per-field visibility is not supported.
- `public trait` exports the type class and its methods.
- `public effect` exports the effect and its operations; importers write `M.Log` for the effect and `M.write` for the operation.
- `public const` exports the constant; importers reference `M.maxRetries` and can use it in their own constant expressions.
- `public type Name = Type` exports the type alias; whether constructors of the aliased type are visible is determined by the original type declaration.
- `implement` takes neither `public` nor `public(package)`: implementations are active across the whole program and participate in constraint solving in any module regardless of whether the type class or target type is public ("Type classes (first release)" in [Syntax](01-02-syntax.md)).

[Decision] Visibility levels are ordered `private < public(package) < public`. Following the same rules as `public` above, `public(package)` exposes a type with all its constructors, a record with its fields, a type class with its methods, and an effect with its operations at the same level; it can also be attached to constants and type aliases.

[Decision] Every type, type alias, type class, and effect name appearing in a declaration's signature must have visibility at least as broad as that declaration's level. The following contracts are checked, including names nested inside function types:

- Function parameter types, return type, type class constraints, and `uses`.
- Type constructor argument types and record field types.
- Type class method parameter types, return types, constraints, `uses`, and superclasses.
- Effect operation parameter types, return types, constraints, and `uses`.
- Constant type annotations and right-hand sides of type aliases.

A `public(package)` declaration using a private type from the same module, or a `public` declaration using a `public(package)` type (even from another module in the same package), is an error. Rationale: A caller allowed to use a declaration cannot use its contract if names in that contract are not accessible to it.

Private effects are used inside functions within a module and handled by a handler before escaping any public function.

[Provisional] When an importer references an invisible name, the diagnostic reports that the name is not public (noting for a `public(package)` name from another package that it is usable only within the same package), distinguishing it from a nonexistent name.

[Decision] On a `public` or `public(package)` `data` or record carrying `@opaque`, type-name visibility follows the three levels above, while use of its internal representation is restricted strictly to the declaring module. Even other modules in the same package are treated as external, rejecting constructor references, first-class constructor values, calls, partial application, patterns, record construction/update/patterns, and auto-generated accessors with E0340. Import aliases and type aliases do not change the declaring module. Type annotations, type arguments, value passing, variable bindings, and wildcard matches are allowed. Rationale: To let validation be centralized in public constructor functions.

Types inside hidden constructor arguments and record fields are excluded from the opaque type's own public contract. Public function and method signatures remain subject to E0329 rejecting exposure of private types. Public functions and `implement` blocks in the declaring module can use the internal representation; the attribute does not guarantee what information those functions expose or the correctness of their checks. Adding `@opaque` to an existing public type breaks external construction, updates, patterns, and accessors.

### Cyclic imports (first release)

[Decision] Cyclic imports are an error, and the diagnostic shows the cycle of imports (`Lib.A -> Lib.B -> Lib.A`).

### Starting module (first release)

[Decision] The file passed to the language implementation to run is the starting module; when a directory is passed, `main.bnt` in that directory is the starting module. The module-loading root directory is the parent of the specified file for a single-file entry and the selected directory for a project entry. The working directory at launch is not searched as an alternative root. The starting module cannot be imported by other modules, and there is no settings-file mechanism to specify the root directory. When a directory is passed to test execution, each file under it is treated as a starting module with the passed directory as root directory ([CLI](../06-tooling/06-01-cli.md)). As an exception, `check`, `test --check`, `run`, and executing `test` accept `--root=<dir>`; the specified file is then a project entry with `<dir>` as root directory, the settings file directly under that root is read, and the display paths of modules under the root begin with the `--root` text ("Specifying directories (first release)" in [CLI](../06-tooling/06-01-cli.md)).

[Provisional] A program consists of the starting module and all modules reachable from it via `import`. The program entry point `main` ([Effects](01-07-effects.md)) must be a top-level function of the starting module; functions named `main` in other modules are ordinary functions.

[Decision] Because top-level value definitions are restricted to constants whose values are determined before execution, importing a module executes no computation and causes neither IO nor runtime errors.

### Dependency declarations and `package.bnt`

[Decision] `dependency` can appear only in the header of the starting file or in `package.bnt` directly under the root directory. `language` can appear in those locations and in `package.bnt` directly under a package root. Writing dependencies in both the entry file and the settings file, or writing the language version in both, is an error. Writing header items in an imported module is an error. Rationale: To define configuration for a root in a single place and prevent two configurations from diverging.

A single-file entry does not read an adjacent settings file, and an entry `dependency` is rejected with E0932. To use dependencies with the entry file and entry settings, select the root directory as a project.

[Decision] Only a file whose name matches `package.bnt` case-sensitively is a settings file. Parent directories are not searched upward, nor is `package.bnt` used to specify a root. It cannot contain `import` or declarations and cannot be imported. Passing it directly as the entry to `run`, `check`, or `test` produces an error stating that a settings file cannot be an entry point.

[Decision] A `package` block can appear only in `package.bnt`. A settings file containing a `package` block requires `language` and cannot contain `dependency`. The same rule applies when checking a package under development as the root. Rationale: To keep package configuration rules identical for consumers and package authors.

[Decision] `language` declares one Benitoite version as of when the file was written. It can be omitted in entry files and in entry settings files without a `package` block.

If the declared version is newer than the language implementation's version, it is an error. If older, the language implementation checks for breaking changes after the declared version up through its own version; if any exist, the primary error names the first breaking version and lists all applicable breaking changes and migration guidance in version order. Rationale: To avoid asking authors to predict future compatibility windows and keep breaking-change knowledge in the language implementation.

Registered per-version entries and concrete migration guidance are specified in "Settings file checking" in [Packages](../06-tooling/06-09-packages.md#settings-file-checking).

Dependency declarations are checked during loading and used for import resolution. A dependency with `hash` has its contents verified on every load. Settings file examples, tool behavior, and content-hash rules are specified in [Packages](../06-tooling/06-09-packages.md).

### Importing dependency packages

[Decision] The directory pointed to by a `dependency`'s `path` is the package root. `path` is resolved relative to the root directory and may point outside the root. A dependency root requires `package.bnt` containing both a `package` block and a `language` line. Dependencies have their settings files checked in declaration order regardless of whether they are imported; modules inside a package are read only when reachable via `import`. Rationale: To report dependency configuration errors before use while avoiding reading unrelated source files.

[Decision] If a canonicalized dependency root is the root directory itself or an ancestor of it, it is an error. If two dependencies share a root or one contains the other, it is also an error, even under different aliases for the same package. Rationale: To prevent the same source file from being loaded as both a root module and a dependency module (or under multiple dependencies), splitting import lookup and type identity.

[Decision] From root modules, a dependency module is imported by writing the dependency alias followed by the path from the package root: if `dependency Words` points to package `Textkit`, `import Words.Slug` imports `Slug.bnt` in that root. The alias and package name may differ. Imports inside a package — other than standard library imports — search only that package's root, never root modules, other dependencies, or the package's own alias; transitive dependencies are not allowed. Rationale: To prevent a package's source from depending on the layout of its importer.

[Decision] When a root import begins with a dependency alias, both root modules and dependency modules are searched. If two different files exist, it is a collision error; if symlink-resolved paths match the same file, it is read as the package module; if only one exists, it is imported. Importing the alias alone does not refer to a package module and imports a same-named root file if one exists. Rationale: To report ambiguity between distinct sources while still allowing layouts where a package is copied under the root.

[Decision] If the canonicalized path of a file selected as a root module lies under any dependency root, it is an error. If the dependency alias and every segment of the canonicalized relative path are uppercase identifiers, the diagnostic suggests importing through that alias with the replacement import path; otherwise it attaches only a note identifying the owning package without a suggestion. However, if the preceding rule selected the same file as a package module, it can be imported. Rationale: To prevent loading the same file as both a root module and a dependency module even when alias and directory name differ.

[Decision] Dependency modules undergo name resolution and type checking together with root modules. Diagnostic locations use the package source path.
