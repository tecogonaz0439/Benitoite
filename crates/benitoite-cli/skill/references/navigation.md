# Exploring and renaming code

`benitoite ide` answers questions about the code of a workspace without running it, and renames names with a checked diff. Use it before opening files and searching text: it knows what each name refers to, including uses in test files and in modules that `main` does not reach yet. It never runs user code; only `rename --apply` writes files.

```text
benitoite ide <operation> [options] [arguments...]
```

| Operation | Use it to |
|---|---|
| `outline [<path>\|<module>\|<dir>]... [--references]` | List the top-level declarations of files, modules, or directories (all files when no argument is given), with reference counts when asked |
| `doc [<query>...] [--brief]` | Read the signatures and doc comments of modules and declarations; `''` lists the modules, `String.*replace*` searches with globs. Use it to confirm that a function exists before calling it |
| `definition <target> [--context=<n>] [--full]` | Show a declaration with its doc comment, including standard library declarations |
| `references <target> [--include-declaration] [--group-by=declaration]` | Find every use of a binding before changing it |
| `hover <target>` | See the kind, type, effects, and doc comment of the name or expression at a position |
| `diagnostics [<path>...]` | Check the whole workspace, including module files and test files that `check` cannot check on their own |
| `effects [<target>] [--effect=<name>] [--depth=<n>]` | Find the calls that bring each effect into a function (`main` of `main.bnt` when no target is given); a call of a type-class method, or a method passed as a function, also shows the implementation it uses, or the constraint that decides it |
| `obligations <target> [--failed]` | List the refinement obligations of a function, position, or file with their facts and verdicts, when investigating E0474 or E0475 |
| `search-type '<query>' [--scope=workspace\|all] [--pure]` | Find functions, methods, effect operations, and constructors by type, such as `function[T](List[T]) -> Option[T]`; the argument order does not matter up to 6 parameters (4 in a function type inside the query), and the text ends with a note when a declaration may have been missed because of these limits; aliases are expanded, `_` matches any type, and `uses Console.Write` after the result keeps the functions whose effects are within the set. The standard library is searched only in the modules that the workspace reads, so an empty answer does not mean that a module the workspace does not import has no such function |
| `rename <target> <new-name> [--apply] [--expect=<preview-id>]` | Rename a binding everywhere in the workspace |

Every operation accepts `--root=<dir>` (the workspace root; default: the working directory) and `--format=text|json`. `references`, `doc`, `obligations`, `search-type`, and `diagnostics` accept `--limit=<n>` (default 100) and `--offset=<n>`. Value options need `=`. `benitoite ide --help` lists the operations, and `benitoite ide <operation> --help` shows the options of one operation.

## The workspace

`ide` reads every `.bnt` file under the root, as `benitoite test <dir>` collects them, and the root's `package.bnt` with its dependencies. A file whose path segments all start with an uppercase letter (`Lib/Price.bnt`) is a module named by its path (`Lib.Price`); other files (`main.bnt`, `tests/price_test.bnt`) are entries, each checked on its own. Files that cannot be read as part of the workspace are listed in `workspace.skipped` with a reason (`symlink`, `dependencyAliasFailed`, `dependencyHashMismatch`).

## Targets

| Form | Example | Meaning |
|---|---|---|
| `path:line:column` | `Lib/Price.bnt:9:17` | The name covering the position |
| `path:line` | `Lib/Price.bnt:9` | The declaration on that line |
| Qualified name | `Lib.Price.total`, `Price.total`, `List.map` | A declaration of a module; `Benitoite.` may be omitted for the standard library |
| Name inside a type | `Shape.Circle`, `Shape.isCircle`, `Person.name` | A constructor, tester, field, method, or operation |
| Function inside an implementation | `Describe[Integer].describe`, `Show[List].show` | A function inside `implement` |
| Unqualified name | `total` | A top-level declaration of a workspace file |

Paths are relative to the working directory. Local bindings (parameters, `bind` variables) are targeted only by position. Every result has a `path:line:column` position (`position` in JSON): pass it unchanged as the next target instead of computing positions yourself.

The examples use a workspace with two files. `main.bnt`:

```text
import Benitoite.Unofficial.IO.Console
import Lib.Price

function main() -> Unit uses Console.Write
  bind total <- Price.total(prices: [120, 80], rate: 10)
  Console.writeLine("total: ${total}")
end function
```

`Lib/Price.bnt`:

```text
//! Price calculations.

/// Adds tax to a price. `rate` is a percentage.
public function withTax(price: refinement(v: Integer) where 0 <= v, rate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
  return price + price * rate div 100
end function

/// Sums prices after tax.
public function total(prices: List[refinement(v: Integer) where 0 <= v], rate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
  return List.fold(xs: prices, initial: 0, f: lambda(acc, value) return acc + withTax(price: value, rate: rate))
end function
```

```text
$ benitoite ide definition main.bnt:5:23
function Lib.Price.total  Lib/Price.bnt:9:17
    8 | /// Sums prices after tax.
    9 | public function total(prices: List[refinement(v: Integer) where 0 <= v], rate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
   10 |   return List.fold(xs: prices, initial: 0, f: lambda(acc, value) return acc + withTax(price: value, rate: rate))
   11 | end function
$ benitoite ide references Lib.Price.withTax
1 reference to function `Lib.Price.withTax` (declared at Lib/Price.bnt:4:17)

Lib/Price.bnt:10:79  in Lib.Price.total  (call)
  10 |   return List.fold(xs: prices, initial: 0, f: lambda(acc, value) return acc + withTax(price: value, rate: rate))
     |                                                                               ^^^^^^^
```

## Partial answers

When a program in the workspace stops at an error, `ide` answers from the stages it reached and reports `complete: false` with the diagnostics that limited the answer. Do not conclude from an incomplete answer that a declaration is unused or that a function has no effects: run `benitoite ide diagnostics`, fix the errors, and ask again. An operation about one file or position uses only the program that reads that file, so an error in an unrelated entry file does not make it incomplete.

- `stage` is the last stage used: `parse`, `resolve`, `typecheck`, or `checked`.
- In `hover`, `typeKnown: false` with `unknownKind: "error"`, `"unresolved"`, or `"invalidContract"` means that the type of that expression is unknown; `typeKnown: false` with `unknownKind: null` means that the program did not reach type checking. `effects` is an array only when the effects are known; `null` means unknown, and `[]` means none.
- In `effects`, `effects: null` ("the origins are unknown" in text) means that the check does not read the body (an external or standard library function) or that the body has a type error. It does not mean that the function has no effects; `declared` still shows the declared bound.
- `doc` answers standard library modules that the workspace does not import from the embedded source, with `effects: null`; globs search only the standard library modules that the programs read.
- In `obligations`, an empty `results` with `summary.unknownBodies` means that some bodies could not be examined (`unfinishedBody` for a type error, `noCheckedBody` for a body the check does not read).

## Reports

`--format=json` writes one JSON object with `schemaVersion: 1`, `kind` (the format name), `producer`, `status`, `complete`, `stage`, `workspace`, `target`, `results`, `summary`, `page`, `diagnostics`, and `messages`. The format names are `ideOutline`, `ideDefinition`, `ideReferences`, `ideHover`, `ideDoc`, `ideDiagnostics`, `ideEffects`, `ideObligations`, `ideSearchType`, and `ideRename`, each with version `[1]` in `formats` of `benitoite --version=json`; require the one you read. A usage error has `kind: "ideUsage"` when the operation is unknown.

| `status` | Meaning | Exit status |
|---|---|---|
| `ok` | Answered; the results may be empty | 0 |
| `queryError` | The target was not found or not unique, the type query of `search-type` cannot be read, or the rename was refused | 2 |
| `checkError` | Checking stopped before the stage that the answer needs | 2 |
| `usageError` | The command line is wrong | 2 |
| `internalError` | An internal error of `benitoite` | 3 |

Errors and warnings of `ide` itself are not diagnostic codes. They are in `messages` with a `kind`, and in text they start with `error(<kind>):` or `warning(<kind>):`.

| `kind` | Meaning and what to do |
|---|---|
| `notFound` | The name does not exist; read the suggested similar names |
| `checkStopped` | Checking stopped before the needed stage (`status: "checkError"`), for example at a syntax error; fix the errors from `ide diagnostics`. It is not `notFound` |
| `ambiguous` | Several declarations match; pass one of the listed positions |
| `noNameAtPosition` | No name at the position; the names on the line are listed |
| `fileNotInWorkspace` | The file of a position target is not in the workspace |
| `invalidTypeQuery` | The query of `search-type` is not a function type it reads; the message gives the column in the query |
| `invalidName` | The new name breaks the case rule or is a keyword |
| `unrenamable` | The binding cannot be renamed; `reason` and `help` say why and what to do instead |
| `postCheckFailed` | The renamed workspace would fail the check or gain warnings; the diagnostics show the rewritten sources |
| `referencesChanged` | The rename would make a name refer to another declaration |
| `workspaceChanged` | A file changed after it was read, or the edits differ from `--expect`; preview again |
| `writeFailed` | `rename --apply` could not write a file |
| `publicRenamed` (warning) | A `public` name or a parameter of a `public` function was renamed; code outside the workspace is not checked |
| `stdlibPrefixedFile` (warning) | A file under `Benitoite/` cannot be imported |
| `dependencyAliasFailed` (warning) | A file was not read because a dependency with the same first name failed to load |
| `moduleAndDirectory` (warning) | An `outline` argument names both a module and a directory; the module is shown |

## Renaming

Do not rename by editing text: use `rename`, which rewrites the declaration, every use, and the argument labels of calls, then checks the rewritten workspace in memory and compares what every name refers to before and after. First preview the diff, then apply it with the `previewId` that the preview printed:

```text
$ benitoite ide rename Lib/Price.bnt:9:74 taxRate
--- a/Lib/Price.bnt
+++ b/Lib/Price.bnt
@@ -6,6 +6,6 @@
 end function
 
 /// Sums prices after tax.
-public function total(prices: List[refinement(v: Integer) where 0 <= v], rate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
-  return List.fold(xs: prices, initial: 0, f: lambda(acc, value) return acc + withTax(price: value, rate: rate))
+public function total(prices: List[refinement(v: Integer) where 0 <= v], taxRate: refinement(r: Integer) where 0 <= r and r <= 100) -> Integer
+  return List.fold(xs: prices, initial: 0, f: lambda(acc, value) return acc + withTax(price: value, rate: taxRate))
 end function
--- a/main.bnt
+++ b/main.bnt
@@ -2,6 +2,6 @@
 import Lib.Price
 
 function main() -> Unit uses Console.Write
-  bind total <- Price.total(prices: [120, 80], rate: 10)
+  bind total <- Price.total(prices: [120, 80], taxRate: 10)
   Console.writeLine("total: ${total}")
 end function
= 3 edits in 2 files; check after rename: ok; references preserved: ok
= 1 mention in comments and strings left unchanged: Lib/Price.bnt:3:27
= warning(publicRenamed): renamed a parameter of the `public` function `Lib.Price.total`; users outside the workspace are not checked
= not applied (run again with --apply --expect=sha256:7d14c6742c95f2c2a17112b2253797cd958551cc451c1d317efa8fa5997ce4c7)
$ benitoite ide rename Lib/Price.bnt:9:74 taxRate --apply --expect=sha256:7d14c6742c95f2c2a17112b2253797cd958551cc451c1d317efa8fa5997ce4c7
...
= applied (preview id: sha256:7d14c6742c95f2c2a17112b2253797cd958551cc451c1d317efa8fa5997ce4c7)
```

- `--expect` refuses the rename with `workspaceChanged` when the edits built now differ from the preview, with or without `--apply`. Without `--expect`, `--apply` writes what it builds now.
- `--apply` writes only when the workspace has no errors and both checks passed. In a workspace with errors, the preview still shows the edits with a `checkStopped` warning, and `--apply` is refused with `status: "checkError"`.
- Before writing, `rename` reads every file again and refuses with `workspaceChanged` if any file was added, removed, or changed. It writes through temporary files and restores the replaced files if a later replacement fails; `writeFailed` lists any temporary file left and any file it could not restore.
- Mentions of the old name in comments and strings are not rewritten; the preview lists them (`untouchedMentions`). Review them yourself.
- The guarantee covers the workspace only. After renaming a `public` name, update users in other workspaces.
- After applying, run `benitoite check` (or `benitoite test --check`) as usual.

Bindings that `rename` refuses (`unrenamable`, with `reason`):

| `reason` | Binding | What to do |
|---|---|---|
| `outsideWorkspace` | A standard library, dependency, or built-in declaration | Rename it at its source, if at all |
| `importWithoutAlias` | The last segment of an `import` path | Write `import <module> as <name>` and rename the alias |
| `entryMain` | `main` of an entry file, or a new name `main` | Keep `main` |
| `implFunction` | A function inside `implement` | Rename the type-class method |
| `traitParameter` | A parameter of a type-class method or its implementations | Keep the name; add `bind <new> <- <name>` in each body |
| `operationParameter` | A parameter of an effect operation | Keep the name |
| `lambdaParameter` | A lambda parameter, named by the expected function type | Add `bind <new> <- <name>` at the start of the body |
| `functionContract` | A parameter of a function type | Keep the name |
| `functionValue` | A parameter of a function that is used as a value | Keep the name; add `bind <new> <- <name>` at the start of the body |
| `partialApplicationHole` | A parameter filled by a hole of a partial application | Write the call without the hole first, or keep the name and add `bind <new> <- <name>` in the body |
| `constructorValue` | A field of a record whose constructor is used as a value | Keep the name |
| `tester` | A tester such as `Shape.isCircle` | Rename the constructor; its tester follows |
| `external` | A field or constructor reached from the types of an external function | Keep the name |
