# Diagnostics engine

## Purpose and scope

Diagnostic data model, error code system, and conversion to each adapter.

This chapter specifies the scope of the first release ([Roadmap](../00-overview/00-03-roadmap.md)). It covers the internal representation of diagnostics, suggestions and their replacements, the diagnostic code system and categories, handling warnings, CLI output (text and JSON), reporting runtime errors, resource exhaustion, release failures, internal errors, and implementation limits, and delivering reports to the test runner. The format of test result reports is specified in [User program testing](../06-tooling/06-04-test-runner.md). MCP and LSP servers are not included in the first release.

## Background

Each stage returns a pair of output and diagnostics, and does not advance to the next stage if errors exist. A first-release program consists of multiple modules, and name resolution and type checking run on the entire program as a single unit. Spans are stored internally as byte offsets and converted to line and column immediately before output ([Source management and spans](02-02-source-and-spans.md)). The content of diagnostics emitted by each stage (what is shown for which error) is specified in the specification chapters and each stage's chapter. Runtime error kinds are specified in [Evaluation semantics](../01-spec/01-08-evaluation.md), and collecting materials for runtime reports is specified in [Virtual machine](02-08-vm.md) and [Runtime](02-09-runtime.md).

## Specification

### Internal representation of diagnostics

[Provisional] Diagnostics are represented in the following protocol-independent form:

| Field | Contents |
|---|---|
| Severity | Error or warning |
| Code | Diagnostic code (below) |
| Message | One-sentence description of the error |
| Primary span | Span and a short label attached to that location (`expected Integer, found String`, etc.) |
| Secondary spans | Sequence of span-and-label pairs (where a type was declared, a preceding covering branch, etc.) |
| Notes | Sequence of supplementary sentences (`note:`) |
| Machine-readable data | Optional structured data; emitted only in JSON format |
| Suggestions | Sequence of suggestions (`help:`); each suggestion carries a sentence explaining how to fix it and a sequence of replacements ("Suggestions" below) |

Each stage builds diagnostics in this representation and returns a list of diagnostics. Messages, labels, notes, and suggestion sentences are constructed by filling type names, identifiers, and other values into templates in the per-diagnostic-code message table (below).

[Decision] `E0908`, which reports language version compatibility, states the first matching version in the primary message, adds the version and summary of every matching change as notes, and adds guidance for each change as suggestions, in the same version order. After constructing the primary message and span with `DiagBuilder`, per-change sentences are appended to `Diagnostic.notes` and `Diagnostic.helps`. Note templates and summary/guidance text live in `modules::text`, and suggestion replacements are left empty. Rationale: Constructing one sentence per variable-count item avoids duplicate guidance from overwriting shared template arguments. Selecting the version range and distinguishing guidance that shows migration steps from guidance that states only the fact of a change follow "Settings file checking" in [Packages](../06-tooling/06-09-packages.md).

Reports for runtime errors, resource exhaustion, and release failures carry, in addition to the fields above, a call trace and a task-spawn trace ("Reporting runtime errors and resource exhaustion" below).

CLI text output, CLI JSON output, and the test runner all produce their output from this representation.

[Decision] Positional arguments for multi-parameter calls use `E0449`, and unnamed function types use `E0257`. In named calls, mixing positional and named arguments uses `E0450`, unknown names use `E0451`, duplicate names use `E0452`, missing names use `E0453`, mismatched known contract names use `E0454`, unresolved contracts use `E0455`, and named arguments on direct data constructors use `E0456`. Parse errors and non-callable values are handled first so argument-matching errors do not cascade into missing-argument or type-mismatch errors. Label errors point to the label span, and contract-name mismatches show expected and actual names and order. Suggestions preserve expression evaluation order; a label insertion uniquely determined by the contract and argument count, and a rename uniquely determined when exactly one unknown label and one missing declared name remain in an ordinary call, an alias, or a refinement predicate call, attach edits. For holes, mixed arguments, multiple candidates, and unresolved matches, text alone is shown unless safety can be verified. In refinement predicate calls whose resolved signature declares parameter names—measures, public `Range` and record-field projections, generated constructor tests, `Float` and `Float32` classification tests, `String.charactersIn`, `Scope.pathMatches`, `Scope.hostMatches`, and multi-argument operator relations—an unknown label is `E0451` at the label span, correct labels and positional arguments remain accepted, and a uniquely determined rename replaces only that label.

[Decision] Types and diagnostics display ranges in the same normal form. Non-`Top` atoms are displayed as `File.Read["/data/**"]` or `Http.Connect["api.example.com", 443..445]`, while `Top` scope arguments are omitted. Declared bounds and body-inferred effects are presented with their respective roles in contracts and covering checks kept distinct rather than collapsing to names alone. Non-executing JSON reports separate the compatibility name set `expanded` from the range structure `bounds`, presenting both as declared bounds. Structure and acceptance conditions follow [CLI](../06-tooling/06-01-cli.md#non-executing-inspection-report-for-main).

[Decision] Known-constant-argument `Scope` defects use the following diagnostics. They target direct calls to `Scope.checkHost`, `checkPath`, `checkEndpoint`, `checkPathIn`, and `Http.checkRequestIn`, running as an additional post-body check independent of the mandatory check before type constraints. For `Http.checkRequestIn`, only the host pattern and port endpoints are checked, leaving parsing of the URL inside the request to runtime. Projections `Scope.pathInValue` and `Http.requestInValue` take no condition arguments to check additionally. Messages use existing templates in `diag::codes`. Extraction scope and diagnostic spans follow [Type checker](02-05-typechecker.md#post-body-checks).

| Code | Known defect | Target input |
|---|---|---|
| `E0459` | Malformed pattern | Path or host pattern |
| `E0460` | Malformed target | Path or host |
| `E0461` | Port or endpoint out of range, or inverted endpoints | Port, minimum and maximum ports |
| `E0462` | Non-membership in condition | Path, host, or port where both condition and target are known |

[Decision] `E0519` represents rejection at a position where inclusion is judged by covering, when the bound contains same-named atoms but no single atom covers the required atom. The primary message names the required atom and explains the reason in notes without appending the reason enum value to the primary message. The primary span is the call or argument from which that atom originates, with a label listing only same-named atoms in the bound. The required bound's annotation is attached as a `declared here` secondary span. When the bound has no same-named atom, legacy `E0501` (function) and `E0502` (lambda) paths are preserved, and type-structure mismatches keep their legacy codes.

The reason is `unknownSource` if the required atom's range is `Top`. For a non-`Top` closed range, it is `atomicCoverOnly` if the bound contains two or more non-`Top` closed same-named atoms, and `notCovered` otherwise (including range variables). `atomicCoverOnly` is a conservative classification when two or more non-`Top` closed same-named atoms exist; its note states that no single atom covers the requirement and that union covering is not decided, without claiming a union would cover it. The `notCovered` note states that no same-named atom covers it. Both are diagnostics stating that inclusion cannot be confirmed, without claiming the target is necessarily outside the range.

Suggestions distinguish changes that preserve the current contract from changes that widen it. The former guide using an entry point whose contract covers the declared range or narrowing the callee's `uses` bound—for example, when `Top` `File.readText` is used under a scoped contract, checking with `Scope.checkPathIn`, annotating the success type with a range covered by the contract, and calling `File.readTextIn`. Because `File.Read["/**"]` also does not cover `Top`, the same guidance applies under that all-paths annotation. `File.Write` illustrates `File.writeTextIn`, and `Http.Connect` illustrates `Http.checkRequestIn` and `Http.sendIn`, guiding to the entry point corresponding to each effect. The latter guide explicitly widening the `uses` bound so a single atom covers the required range, or omitting the scope argument on that effect if `Top` is acceptable. No automatic edit widening declarations is attached. When an absolute atom flows in while surrounding atoms of the same name include a based atom or `secrets` atom, if the path was checked via the legacy entry point, a suggestion is also attached to switch to `Scope.checkPathInAt` (hereafter `At`) specifying a pattern with the same path base as the surrounding range.

[Decision] Mandatory checks for pure `Scope` checks, projections, and explicit widenings also reject with `E0519`. The primary span is the call, and the primary message distinguishes the three roles and whether the contract fails to cover the chosen range or `Top` was chosen because provenance could not be established. When the contract does not cover a known range, the reason is `notCovered`; when provenance cannot be established and `Top` is required, the reason is `unknownSource`. An explicitly annotated `Top` in the type is also `unknownSource`.

If the final state of either the legacy provenance analysis or the `At` success-value analysis exceeded its budget, the reason at any `Top` position is `budgetExceeded` regardless of location or contract shape. Already-recorded non-`Top` ranges and non-`Top` ranges readable from literals are not rewritten to this reason. Numbering budget overflow is an implementation-specific resource cap that requires `Top` for all rules and reports `budgetExceeded`; its note states the definition's numbering-event limit and that all rules require `Top`, with a suggestion to split or shrink the definition. Local-analysis overflow emits one note per exceeded analysis, identifying which analysis exceeded its limit (legacy check provenance analysis or `At` success-value analysis), whole vs body, operations vs items, the exceeded limit value (e.g., "the At analysis of this definition exceeded the whole operations limit (65,536)"), and that provenance was forgotten; the legacy analysis note also states that literal patterns remain readable. Rationale: Because the two analyses have separate budgets, users need to know which overflowed in order to decide which part of the definition to split.

Even when the source type of a projection or widening that required `Top` during typing resolves to a non-`Top` type via an unannotated `At` result or similar, it is reported not as a type mismatch (`E0401`) but as the same admission `E0519` with the same reason (`budgetExceeded` or `unknownSource`) and notes, preserving the resolved number in JSON. Rationale: The root cause is budget overflow or unknown provenance, so users receive the same diagnostic and suggestions as with an annotation. Inside a function or operation clause with range parameters, projecting or widening a range-variable type of a value without provenance (such as a clause parameter or captured value) is likewise reported not as a range-admission error (effect-covering `notCovered` wording) but as a mandatory-check `E0519` with `unknownSource` (or `budgetExceeded` on budget overflow). Rationale: This rejects a range-variable contract on a provenance-less position requiring `Top`, matching the reason classification in 01-12.

[Decision] Admission failures of `Scope.widenPathIn` and `Http.widenRequestIn` are also classified first by the rule's `Required`. Requiring `Top` due to local-analysis overflow yields `budgetExceeded`; unknown provenance and explicit `Top` yield `unknownSource`. When `Required` is known, either the source contract failing to cover the required range or the destination failing to cover the source contract chosen during typing yields `notCovered`. Rationale: Separates rejections due to unknown provenance or budget overflow from covering failures where known range information is present. Because Lean chooses range lists during typing before admission, reason comparison also checks how typing selected the list.

[Decision] `E0519` notes state in prose whichever of the following apply: the range written in the contract, the range chosen for the call, the uncovered atom, the rejection reason, and the provenance. Mandatory checks attach the obtainable contract annotation and the span of the originating successful check as secondary spans. Definition names use user-written names without a leading dot for the empty main-module name. Preorder numbers appear only in JSON `data.scope.surfacePreorder`, set to `null` for definitions where numbering stopped. Projections and widenings with unknown provenance state so in the primary message, without emitting reason identifiers like `unknownSource` at the end of the primary message or in keyed notes; machine-readable values go in `data.scope` ("JSON format" below). Rationale: Lets programs inspect rejection classification, ranges, and spans without parsing note prose.

[Decision] When a scoped call or function value cannot determine its required scope arguments, it is rejected with `E0519` rather than substituted with `Top`. The primary message states that the range could not be determined, with distinct notes and suggestions for calls versus function values: calls guide using declarations whose argument types supply the range, and function values guide placing them in an expected-type position carrying the required range or using a direct call. The JSON reason is `undeterminedRange`, distinguishing it from `unknownSource` where a mandatory check picks `Top` for lack of provenance.

[Decision] `E0520` uses the invalid scope argument as its primary span and shows both the expected format and the input text. The expected format explicitly specifies that `Scope.PathIn` accepts a single path string and `Http.RequestIn` accepts a single host-and-port pair. Invalid type or scope arguments on parameterless user effects or value-type-parameterized `Failure.Fail` retain `E0513`.

If a nested bracketed expression is the invalid element, the primary span includes the brackets of that element, not the surrounding group. In `uses File.Read[[secretPath]]` it is `[secretPath]`.

[Decision] The following diagnostics point to the source that needs correction:

- E0402 on an argument whose function arity differs from the expected function type points to the expression supplying the function value.
- E0407 points to the whole `try` expression when its target type remains undetermined. If the target is known to be `Result` and the error type is undetermined when selecting the `Show` dictionary for `or die`, it points to `or die`.
- When checking integer literal expressions, E0408 covers out-of-range unsuffixed `Integer` and `s64` literals. E0447 covers out-of-range `s8`, `s16`, `s32`, `u16`, `u32`, and `u64` literals. E0446 covers out-of-range `u8` literals. For a direct unary minus on a signed literal, the primary span includes the sign and the full literal. For a parenthesized positive literal under unary minus, it points to the literal alone.
- E1010 for a return type that cannot cross the external-function boundary points to the full return type annotation, including any scope-argument brackets.

[Decision] Suggestions for projections and widenings with unknown provenance distinguish nested expression positions from function or clause parameters carrying only a narrow type annotation. For the former, lift the call to the right-hand side of a `bind` and use that name. For the latter, placing it in a `bind` alone does not supply provenance: to keep the narrow contract, either pass the value directly to a scoped entry point taking the same narrow type (such as `File.readTextIn`) without projecting or widening there, or widen at the call site where the checked value is bound and change the parameter to that wider type. To widen the contract to accept all targets, remove the parameter's scope argument and widen to an unscoped `Top` type at the call site with `Scope.widenPathIn` or `Http.widenRequestIn` before passing it. When widening a `Top` input further, the return type also needs to be `Top`. Making a clause parameter `Top` needs the protected body's chosen range to be `Top` as well, and can also need widening the `uses` bound; this change is never presented as preserving the original narrow contract. Accepted positions follow [Type system](../01-spec/01-06-type-system.md#scoped-opaque-standard-types).

[Decision] `E0521` reports that even after hitting the function re-inference limit, the range chosen at a handler disagrees with the final effect of the protected body. The primary span is the mismatched `handle`, suggesting explicitly annotating the function type and effects of callbacks used in the protected body or simplifying inter-handler dependencies. Clause parameters cannot take type annotations. This suggestion does not guarantee convergence. Limits and `const` pre-rejection are specified in "Representation of types and effects" in [Type checker](02-05-typechecker.md).

[Decision] For `E0407` when the result type of an explicit range widening cannot be determined, instead of the generic "add a type annotation" guidance, suggest annotating the corresponding checked type `Scope.PathIn` or `Http.RequestIn` together with the destination range. If an annotation is already present, ask the user to confirm it is the corresponding checked type. Omitting scope arguments denotes a `Top` destination.

Message, note, and suggestion templates live in `diag::codes`, while reason enums and dynamically constructed supplements live in each module's `text`. CLI `E0512` covers name-set shortfalls and legacy `Scope` `E0459`–`E0462` cover known condition/target defects; neither is conflated with `E0519`'s unverified inclusion.

[Decision] When a failure type containing an operation clause's parameter attempts to escape the clause, emit `E0514` showing the escaping type and the parameter's origin. Inference never widens ranges to `Top`. Suggestions guide using a failure type independent of the parameter or handling the failure inside the clause ([Type system](../01-spec/01-06-type-system.md#typing-effect-declarations-and-handlers-first-release)).

### Suggestions

[Decision] `E0512` attaches the file-level effect declaration of the missing effect as a secondary span. For file-level `IO.All`, `W0501` puts the primary span on the function name and a secondary span on the contributing declaration, without attaching an edit to the file declaration. Suggestions narrowing only a per-function `IO.All` omit effects already covered by the file-level declaration. When `IO.All` appears on both the function and the file, emit one warning per function without automatic edits. Rationale: Editing a file-level declaration based on one function's body would break other functions' contracts.

[Decision] Inclusion failures of `run --allow-effects` and `test --allow-effects` are checking diagnostics with code `E0512`. The primary message is ``effects of `{function}` exceed `--allow-effects` ``, the primary span is the function name, and the label is `effect limit checked for this function`. Missing and allowed sets are noted in order as `effects not allowed: {missing}` and `allowed effects: {allowed}`, formatted in lexicographic order of canonical names separated by comma and space, or `(none)` if empty. Help is `review the required effects before changing --allow-effects` with no edits. Output uses existing text and JSON Lines diagnostic formats and rejects with exit status 2. Checked contracts and order are specified in [CLI](../06-tooling/06-01-cli.md#pre-execution-effect-bound-checking).

[Decision] The language implementation never edits source files directly; it only presents suggestions, leaving edits to users or to an LLM instructed by users.

[Decision] Suggestions are attached to checking error diagnostics where a fix can be described. In the first release, some checking diagnostic codes carry no suggestion (entries whose suggestion field is empty in the diagnostic table `diag::codes`). Where provided, rewritten code examples are constructed from the relevant part of the user's source.

[Provisional] A suggestion consists of a descriptive sentence and a sequence of replacements. Each replacement is a pair of a source range (file and span) and the string to insert into that range; an empty range denotes insertion and an empty string denotes deletion.

- Replacements are attached only when the language implementation can determine that applying them resolves the error (such as changing `uses IO` to `uses IO.All`, removing `;`, or removing parentheses from `Tree.Leaf()`). When no single fix is uniquely determined (multiple similarly spelled names, an undetermined type for a type annotation, etc.), only the sentence is shown. Replacements within a single suggestion never overlap.
- The language implementation does not apply replacements. CLI text format previews the line with replacements applied ("Text format" below), and JSON format emits replacement ranges and strings ("JSON format" below).
- The sentence explains how to judge whether to apply the replacement and is written so the fix is clear even without replacements.

[Decision] `E0601` keeps the single counterexample of the primary label specified in [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md) (including `<future constructor of T>` and concrete `Integer` and `Character` values), and separately builds the missing branch patterns that can be written in the current module. Constructor and record names use the qualification visible from the current module: the type name in the same module, the `import` alias (or the last segment of the module name) for imported modules, and for a prelude type the name of its module, which is the type name itself when the two names are the same (`Option.None`) and comes before the type name otherwise (`Log.Level.Debug`, or the `import` alias of that module when the current module imports it); `Benitoite.` comes first when a name of the current module or an `import` name hides that module name. As in name lookup, the type name is left out only for a record and for a `data` type whose single constructor has the type's name (`Box(false)` when `Box` is the only constructor of `data Box`, but `Node.Node(_)` when `data Node` also has `Empty`). Constructors of `@opaque` types outside their declaring module, types of modules the current module does not import, future shapes of `@extensible` types outside their package, and wide domains (`Integer`, `Character`, `String`, `Float`, functions, and type variables) become `_`; a record whose fields are all `_` becomes `_`, and lists are written as `[]`, `[_]`, `[_, ..]` and so on. Parts of a counterexample nested deeper than 32 levels from the outside become `_`, so the outer constructors remain. Integers are written as a value or range only in the narrowed domain of a refinement at the top of the matched type (such as `1..12`). The patterns are collected by adding each written pattern to the rows and searching again, so every pattern covers values that the earlier ones do not, up to 16 patterns within the remaining exhaustiveness budget; once the first counterexample has decided that the `match` is not exhaustive, reaching the budget or the limit ends the collection without turning the error into `E0609`. The help lists every collected branch (``add the branches `case A ->` and `case B ->`, or `case _ ->` ``); when the limit or the budget stopped the collection, it lists them as examples and says that `case _ ->` matches the remaining values; when the only branch is `_`, it suggests `case _ ->` alone, and it is omitted when the help on future shapes already says so.

`E0601` attaches no replacements (`edits`) for any result type, including `Unit`, because the language has no expression that every result type accepts without adding effects, and a branch body (even a no-op `()`) cannot be determined by the language implementation. Instead, JSON output attaches `data.missingArms` ("JSON format" below), so that an agent can write the bodies and add the branches in one edit without parsing the help. Rationale: Replacements that leave a branch without a valid body would stop the whole-program check at a parse or type error, and keeping `edits` limited to changes that resolve the error lets them be applied mechanically.

[Decision] The unhandled-entry-effect diagnostic `E0506` keeps existing `handle ... with` guidance. Only for the resolved standard `Failure.Fail`, it also adds guidance to turn failures back into values inside the entry point via `Failure.toResult`; this is not added for same-named user effects or `Log`. The explanation includes importing `Benitoite.Unofficial.Failure` and removing the handled `Fail` from the entry point's `uses`. Applicability is decided by the standard effect's binding ID, not by spelling.

[Provisional] Diagnostics carrying suggestions include at least the following, each requested by a specification chapter or an implementation design chapter. The "Replacements" column indicates whether replacements are attached.

| Error | Suggestion | Replacements | Defining chapter |
|---|---|---|---|
| Used `die` as a name (`E0216`) | State that the word is a keyword and suggest another name; same guidance for variables, labels, fields, `import` aliases, and after dots. Other keywords are also disallowed as names, rejected by `E0201`, `E0203`, `E0246`, etc. depending on position | No | [Lexical structure](../01-spec/01-01-lexical.md), [Lexer and parser](02-03-frontend.md) |
| Wrote `die` as a standalone expression (`E0201`) | State that `die` cannot appear in standalone expression position and suggest `try value or die` / `try value or die(message)` | No | "Tokens" in [Lexer and parser](02-03-frontend.md) |
| Line break right after `return` without a value (`E0201`) | ``start the return value on the same physical line as `return` ``; primary span on the newline, secondary span on `return`; not attached to other errors after starting the value | No | "`return`" in [Syntax](../01-spec/01-02-syntax.md) |
| Wrote `;` | Separate statements with line breaks | Yes | [Lexical structure](../01-spec/01-01-lexical.md) |
| Multi-scalar character in a character literal | Use a string literal | Yes | [Lexical structure](../01-spec/01-01-lexical.md) |
| Wrote a block with braces `{` and `}` | Open blocks with keywords and close with `end` plus the construct name | No | [Lexical structure](../01-spec/01-01-lexical.md), "Blocks and statements" in [Syntax](../01-spec/01-02-syntax.md), [Lexer and parser](02-03-frontend.md) |
| Chained comparison operators | Form `a < b and b < c` | Yes | [Syntax](../01-spec/01-02-syntax.md) |
| Wrote a refinement type with braces (`Integer{x \| 0 < x}`, `E0263`) or `where` after a type without `refinement` (`E0266`) | Form `refinement(x: Integer) where 0 < x`; for `E0266` on a type-parameter constraint, declare it in the type-parameter brackets | No | "Refinement types" in [Syntax](../01-spec/01-02-syntax.md), [Lexer and parser](02-03-frontend.md) |
| Wrote a dot after a value | Form using `\|>` | No | [Syntax](../01-spec/01-02-syntax.md) |
| Wrote `{` immediately after `try` | Absence of exceptions and returning `Result` | No | [Error handling](../01-spec/01-09-errors.md) |
| Wrote a record as a value (`E0304`), or missing `new`/`create`/`make`/`of`/`init` on a record (`E0303`) | Construction form using field names in declaration order; for a user-module record of the same name, include the type name such as `G.Geometry(...)` | No | [Name resolution and module loading](02-04-resolver.md) |
| Wrote type arguments on a call (`E0201`) | Calls take no type arguments; annotate the binding instead; list indexing uses `List.get` | Delete `[...]` when the matching `]` after a name is immediately followed by `(` | [Lexer and parser](02-03-frontend.md) |
| Trailing expression statement in a function or lambda body (`E0416`) | If resolved return type is `Unit`, only discarding the value; if non-`Unit`, `return`; for an unannotated lambda whose return type is unresolved or non-`Unit`, both `return` and discarding in that order | `return` when expression type equals resolved return type (or for an unannotated lambda, return type is unresolved or equals expression type); always attached for discarding | [Type checker](02-05-typechecker.md) |
| Wrote a keyword legacy name or alias immediately after `.` in a qualified name (`E0216`) | Look up the legacy/alias table from the preceding segment's spelling and show the right name; does not match `import` aliases | Name replacement; also fixes legacy module names such as `Int.mod` to `Integer.floorModulo` | [Name resolution and module loading](02-04-resolver.md) |
| Name not found | Correct name from the legacy/alias table (with the renaming version for legacy names), or similarly spelled name; unit-bearing functions for unitless `String.length` etc.; `unwrapOr` and `match` for `Option.unwrap` etc.; shown with the module name written in the reference. For `E0303` without suggestions, a note lists up to 40 names in scope at that position plus the omitted count if more | From the table when parameter count and order match; for legacy module names when the replacement target is a standard module and either it is accepted at that position when standalone or the next segment also resolves in a qualified reference; for close names when there is one candidate; none for dedicated guidance or scope lists | [Names, scope, and modules](../01-spec/01-03-names-modules.md), [Name resolution and module loading](02-04-resolver.md), [Basic types semantics](../01-spec/01-04-types-basic.md) |
| Standard library module requiring `import` in an intermediate segment of a qualified name | Missing `import` declaration and reference using the imported name; if already imported, show that name, or suggest aliasing with `as <name>` on collision | Insert `import` and replace reference when no name collision; replace reference only if already imported | [Name resolution and module loading](02-04-resolver.md) |
| `E0303`/`E0330` on the second segment of a reference shadowing prelude | Note on shadowing and span of the declaration or `import` (excluding explicit `import` of the same prelude module); `Benitoite.X` targeting prelude | Insert `Benitoite.` when the shadowed binding exports that segment's name | [Name resolution and module loading](02-04-resolver.md) |
| `E0401` (when the other side includes a same-named prelude type) or `E0410` involving a user type declared in the diagnostic's module with the same name as a prelude type | Note on shadowing and `Benitoite.X` targeting the prelude type | No | [Type checker](02-05-typechecker.md) |
| Wrote `as` on an `import` of a module declaring built-in effects (`E0339`) | Remove `as` and rewrite alias references in the same file to the original name | Deletion and reference replacement; deletion only if the original name collides with another `import` or top-level name | [Name resolution and module loading](02-04-resolver.md) |
| Imported a nonexistent standard library module (`E0321`) | Show names whose last segment matches case-insensitively ahead of edit-distance candidates | If one candidate, replace only the imported name and preserve any alias | [Name resolution and module loading](02-04-resolver.md) |
| Wrote `Option` or `Result` constructors unqualified | Qualified form (`Option.Some(x)`, etc.) | Yes | [Names, scope, and modules](../01-spec/01-03-names-modules.md) |
| Used a name from an unimported standard library module | The corresponding `import` line | Yes | [Names, scope, and modules](../01-spec/01-03-names-modules.md) |
| Wrote an integer literal in a `Float` position | Floating-point literal such as `2.0` | Yes | [Basic types semantics](../01-spec/01-04-types-basic.md) |
| Concatenated `String` with another type using `+` | Convert with `Integer.toString` etc., or use string interpolation | No | [Basic types semantics](../01-spec/01-04-types-basic.md) |
| Undetermined type, or undetermined constrained type variable | Add a type annotation | No | [Type system](../01-spec/01-06-type-system.md) |
| Wrote a non-effect name in a `uses` list | Parenthesize the function type | For `E0209` on a function type inside a type list with a matching `]`; yes for name-resolution `E0316` | [Syntax](../01-spec/01-02-syntax.md), [Name resolution and module loading](02-04-resolver.md) |
| Wrote module name `IO` in an effect position (`uses IO`) | `uses IO.All` | Yes | [Effects](../01-spec/01-07-effects.md) |
| Wrote `TaskGroup.open()` outside a `with` binding | Form `with group = TaskGroup.open() do … end with` | No | [Concurrency](../01-spec/01-11-concurrency.md) |
| Added parentheses to a nullary constructor (`Tree.Leaf()`) | Remove the parentheses | Yes | [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md), [Type checker](02-05-typechecker.md) |
| Wrote a range pattern in Rust-like syntax (`1..=9`) | Form `lower..upper` | Yes | [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md) |
| Wrote a refutable pattern on the left-hand side of a binding statement | Branch with `match` | No | [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md) |
| Named a pattern variable in a `match` branch the same as a constant | Compare in a guard (`case n if n = maxRetries ->`) | Yes | [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md) |
| Wrote a binding statement as `let x = e` | `bind x <- e`, or `shadow x <- e` if the name is already visible as a local name | No | [Syntax](../01-spec/01-02-syntax.md), [Lexer and parser](02-03-frontend.md) |
| Wrote pattern branches as `case e of` or `when p:` | Forms `match e with` and `case p ->` | No | [Syntax](../01-spec/01-02-syntax.md), [Lexer and parser](02-03-frontend.md) |
| Declared an algebraic data type with `type` | `data … end data` | Yes | [Syntax](../01-spec/01-02-syntax.md), [Lexer and parser](02-03-frontend.md) |
| Wrote a return type after `:` | Change `:` to `->` | Yes | [Syntax](../01-spec/01-02-syntax.md), [Lexer and parser](02-03-frontend.md) |
| Bound a visible local name with `bind`, or an invisible name with `shadow` | Write `shadow` / `bind` | Yes | [Names, scope, and modules](../01-spec/01-03-names-modules.md), [Name resolution and module loading](02-04-resolver.md) |
| Mixed visible and invisible names in a binding statement's left-hand pattern | Split into separate bindings | No | [Names, scope, and modules](../01-spec/01-03-names-modules.md), [Name resolution and module loading](02-04-resolver.md) |
| Wrote `shadow` on a left-hand side binding no variable | Form `bind _ <- e` | Yes | [Names, scope, and modules](../01-spec/01-03-names-modules.md), [Name resolution and module loading](02-04-resolver.md) |
| Lambda parameter, `match` branch pattern variable, `handle` clause parameter, or `with` binding shadowed a local name | Rename it; show the shadowed binding's span as a secondary span | No | [Names, scope, and modules](../01-spec/01-03-names-modules.md), [Name resolution and module loading](02-04-resolver.md) |
| Expression statement comparing a name and expression with `=` (`x = 5`) | Variables cannot be mutated; form `shadow x <- 5` | Yes | [Syntax](../01-spec/01-02-syntax.md), [Type checker](02-05-typechecker.md) |
| Wrote a disallowed attribute | List of allowed attributes | No | [Syntax](../01-spec/01-02-syntax.md) |

Checking errors not listed in this table also show suggestions via per-diagnostic-code templates. Which diagnostics attach replacements is specified in the language implementation's diagnostic table ("Diagnostic codes" below).

[Decision] If the colliding target of `E0306` is a predicate function generated from a `data` constructor, note its origin. When a kinded range-parameter declaration omits `range`, `E0425` names that kind. Because `data` and `record` cannot declare range parameters, `E0425` there does not attach a replacement inserting `range`, and instead notes which declarations allow them; `E0222` in implementation headers attaches the replacement as for functions, because an implementation can declare one range parameter. `E0345` notes the shape required of an implementation with a range parameter, the methods that declare their own range parameters, and type classes with supertraits. When the value-argument count of a type alias mismatches, `E0402` shows the alias and expected/actual counts; when value arguments are missing, it suggests specifying them, and for lambda result types also suggests parenthesizing the whole type. `E0469`, rejecting relative path patterns in refinements, guides toward runtime checks using path bases.

[Decision] Name resolution rejects value arguments to types that have no value parameters with E0402. The primary span covers the value-argument parentheses and their contents. A type alias with no value parameters still reports the expected and actual counts when given one or more arguments. Empty parentheses also produce an error. For a declaration result type, when the parenthesized text can start the body, the diagnostic suggests inserting a line break and indentation only before `(`. It does not insert a line break before following tokens, so `(a) - b` remains one expression. The insertion uses the line ending of that line, or the preceding line ending if the line has none, defaulting to LF. It adds one tab if the existing indentation ends with a tab and two spaces otherwise. Where the text cannot be moved, including declarations without bodies, it suggests removing the value-argument parentheses and their contents.

### Diagnostic codes

[Decision] A diagnostic code consists of one uppercase letter indicating kind followed by four digits, where the first two digits denote the category. Once published, a code's meaning never changes, and retired codes are never reused for another meaning.

[Provisional] Classifications and categories are as follows. `E` and `W` categories share the same meaning when their first two digits match. The "Example errors included" column highlights errors not obvious from the category name alone.

| Code | Classification | Category | Example errors included |
|---|---|---|---|
| `E01nn` | Checking error | Loading and lexing | File read errors (including files reached via `import`), total size limit across all sources ("Source size limits" in [Source management and spans](02-02-source-and-spans.md)) |
| `E02nn` | Checking error | Syntax | Syntax errors, constructs absent from the language (`let`, `case … of` and `when`, algebraic data type declared with `type`, return type after `:`), `{` right after `try`, malformed attributes, writing anything other than `package` inside `public(...)` (`E0253`), `return`/`try` inside `lazy` bodies or guards, disallowed lowercase names in constraint position (including `ordered` in user source; "Context restrictions" in [Lexer and parser](02-03-frontend.md)) |
| `E03nn` | Checking error | Names, imports, visibility | `uses IO` (module name in effect position), missing module, duplicate import of the same module, cyclic imports, importing the starting module, non-public type/type class/effect used in a public contract, declaring names in the `Benitoite` namespace, duplicate method names in one type class, binding keyword errors (confusing `bind` and `shadow`, mixing visible and invisible names on the left-hand side, `shadow` without variables, shadowing local names in bindings without a keyword), `as` on an import of a module declaring built-in effects (`E0339`) |
| `E04nn` | Checking error | Types (including declarations, literal ranges, and `main` requirements) | Record construction/update field errors, type alias errors, constant declaration and constant expression errors (certain arithmetic errors in constant expressions, constant cycles, duplicate keys in constant `Map.fromList`/`Set.fromList`), refinement coefficient out of representable range (`E0481`) |
| `E05nn` | Checking error | Effects, handlers | Unhandled user effects in `main` or test functions, effect declaration errors, writing a non-operation function (such as one with `State` in its type) in a `handle` `case` clause, duplicate clauses for the same operation in one `handle`, `resume` in disallowed positions (outside clauses, inside lambdas/`lazy` in clauses, and in `match` guards are reported by the parser; in call arguments containing placeholders by type checking), `TaskGroup.open` position, `run --allow-effects` and `test --allow-effects` inclusion failure (`E0512`), `Scope` mandatory-check and range-covering failure (`E0519`), handler range re-inference limit (`E0521`) |
| `E06nn` | Checking error | Patterns | Range pattern errors, unreachable alternatives, differing bound names across alternatives, refutable binding-statement patterns, pattern variables sharing a constant's name, `match` or binding statement exceeding exhaustiveness-checking work budget (`E0609`; "Post-body checks" in [Type checker](02-05-typechecker.md)) |
| `E07nn` | Checking error | Type classes | Orphan instances, overlapping instances, superclass cycles, implementations whose superclass constraints cannot be solved, unsolvable constraints, missing methods in implementations, methods not mentioning the type class's parameter, constraints exceeding dictionary-size budget (`E0715`; "Resolving type class constraints" in [Type checker](02-05-typechecker.md)) |
| `E08nn` | Checking error | Attributes | Disallowed attributes, type-parameter/parameter/return-type requirements for `@test` functions ([User program testing](../06-tooling/06-04-test-runner.md)), invalid `@deprecated` arguments (missing, two or more, empty string), `@builtin` in user source, bodyless function without `@external`, invalid `@external` arguments (including empty side before or after `#`), target declarations, type parameters, `uses`, attribute combinations, or bodies, missing `uses State` on functions passing/returning external types (`E0816`), passing arguments to `@extensible` (`E0817`) |
| `E09nn` | Checking error | Packages and dependencies | File headers, `package.bnt`, language version matching, dependency loading and import collisions, root/dependency overlap, content hash mismatches and inability to compute hashes, `benitoite package` command errors and effect-record format; syntactic-position errors belong in `E02nn` |
| `E10nn` | Checking error | External functions | Component paths and loading, presence of imports, matching top-level world and interface functions and types, missing resource export specified for an external type (`E1012`). Exceeding `flags` item counts, `map` keys, recursion, type expansion, or adapter preparation budgets uses `E1010` with per-cause notes. `E1008`/`E1009` show the first composite-type mismatch and types within a 2,000-character limit. Once total type-expansion budget is exhausted, per-case `E1010` templates show the function name and declaration span |
| `W03nn` | Warning | Names | References to `@deprecated` declarations |
| `W04nn` | Warning | Types and operations | Division by zero or overflow proven by constant evaluation or local integer interval analysis, out-of-domain direct arguments to standard shifts, duplicate keys in literal list arguments to `Map.fromList`/`Set.fromList`, host patterns matching only IPv4-mapped IPv6 (`W0405`), differing `At` path bases (`W0406`) |
| `W05nn` | Warning | Effects | Body of a function annotated `uses IO.All` exercises only a subset of the effects in `IO.All` |
| `R01nn` | Runtime error | Basic type operations | Division by zero, `Integer` and `Decimal` overflow |
| `R02nn` | Runtime error | Standard output and standard error | Write failures |
| `R03nn` | Pre-execution error | Command-line arguments | Arguments that are not valid UTF-8 |
| `R04nn` | Runtime error | Resources | Resource release failures, use of released resources |
| `R05nn` | Runtime error | Handlers | Second resumption of a continuation, invalid inherited handler clause |
| `R06nn` | Runtime error | External functions | Primary-guest traps, ABI violations, primary-guest instantiation failures other than resource limits; adapter generation/format/instantiation bugs are reported as internal errors |
| `R07nn` | Runtime error | Arguments | Argument outside domain |
| `R08nn` | Runtime error | Network | Second transmission of a response |
| `R09nn` | Resource exhaustion | Call nesting too deep ([Virtual machine](02-08-vm.md)), value constructed by a single operation too large ("Single-operation value size limits" in [Runtime](02-09-runtime.md)) | Size limits on operations constructing strings, `Bytes`, or lists and on input-reading operations; size of values built from external-function return values (`R0902`); limits on fuel, memory including adapters, value-transfer and adapter construction budgets, table elements, core instances/memories/tables, and component handles (`R0904`–`R0906`) |
| `R10nn` | Runtime error | Concurrency | Task deadlock (`R1001`), awaiting the result of a cancelled task (`R1002`) |
| `L01nn` | Implementation limit | Code generation limits ([Bytecode and code generation](02-07-bytecode.md)) | Per-prototype register, constant, branch table, and handler descriptor counts; whole-program table sizes (constructors, built-in function references, implementations, operations) and per-type-class/per-implementation counts ("Implementation limits" in the same chapter); work limits for lowering to decision trees (`L0112`; "Lowering to decision trees" in [Intermediate representations and desugaring](02-06-ir-and-lowering.md)) |

The mapping between runtime error kinds and categories assigns one or more codes to each kind in the table in "Stopping on runtime errors" in [Evaluation semantics](../01-spec/01-08-evaluation.md). Multiple codes per kind are used when splitting "value too large" resource exhaustion into value-constructing operations (`R0902`) and input-reading operations (`R0903`), and when splitting write failures into standard output (`R0201`) and standard error (`R0202`).

Numbers within a category are assigned sequentially starting at `01`, and new checks take the next available number in their category. Retired code numbers are never reused (which accounts for gaps in the numbering). Duplicate-name `E0305` covers names in the type namespace (types, type aliases, records, type classes, effects, and names introduced by `import`), while `E0306` covers names in the function namespace (functions, constants, and effect operations). Individual code assignments are managed in the language implementation's diagnostic table.

[Provisional] The language implementation maintains a table (the diagnostic table) holding the following for each diagnostic code:

- Code, severity, and category
- Templates for message, label, notes, and suggestions (in English)
- Whether replacements are attached
- Explanation of the code (meaning of the error and common fixes); the diagnostic reference document in the bundled Agent Skill is generated from these explanations

[Decision] Reservation failures of builder physical buffers map from `ResourceError::AllocationFailed` to resource exhaustion `R0907`, reporting the operation name and requested buffer capacity in bytes while distinguishing it from process-wide memory usage. Logical-limit overflows and uncomputable sizes remain `R0902`. `Byte` is represented by Rust `u8`, and no diagnostic is added for out-of-range inputs corresponding to formalization `Nat`.

`E0821` (the diagnostic rejecting refinements on external-function result types) is retired and left unassigned. Declared result refinements are checked at runtime, reporting failure as `R0602`.

### Refinement decision diagnostics

[Decision] `E0474` indicates where a refinement was required using names or positions for parameters, results, fields, and constructor arguments (`position`), and using the same origin sentence as type mismatches for binding/constant annotations, `return`, etc. (`because`). When the required predicate can be displayed, it is shown in `required`; when only the required type can be shown, in `required_type`; and when the predicate references call arguments or unnamed values, `required_hidden` states it cannot be displayed.

When a decision result exists, up to 8 refinement and context facts from the rejected leaf proof query's premises are shown in `known`, with any remainder summarized as `and {count} more`. Premises derived from a type's value domain are omitted from display unless the user wrote the same condition in a refinement. If nothing remains, the diagnostic states that no facts exist beyond the type's value domain. Premises used by the decision procedure itself are unchanged. Conjunctions representing a single floating-point value are shown with one equality such as `v = 2.0`; `NaN` and signed zero are shown via classification predicates because equality does not distinguish them. A data value equality fact (the internal `dataEq` atom of 01-12) is shown as "`x` and `y` have equal observable fields", never with `=`, because the user-visible `=` also compares fields that the logic cannot observe (01-06 "Equality types"); this display is used both in `known` facts and in counterexamples. Individual undisplayable premises are reported by count, and when premises cannot be obtained, `known_unavailable` is shown.

`counterexample` is shown only when verified with concrete values. When a candidate could not be realized, `unproved` states that the obligation could not be proved and why, adding `unsupported` if an unhandled term key was the cause. Rejections that did not run the decision procedure omit counterexample and candidate-shortfall notes, showing the actual rejection reason such as `absent_local` when a local is invisible outside the call. At a block exit, when the invisible local is an unnamed intermediate value created by hoisting, its refinement is omitted from the destination type display and a note states that the display omits a refinement referring to an unnamed intermediate value. When a call result's refinement at a position checked in the opposite direction or in both directions reads a call argument, `contravariant_slot` states that it cannot be moved outside the call; layers at positive positions are closed without a note (02-05 "Closing call result types").

When refinement inference was attempted for a rejected body and the final judgment rejects the body, the pre-inference `E0474` carries `inference_attempt` notes in source order for at most the standard note-list limit of inference positions that have candidates; remaining positions are summarized by one `inference was also tried at N more positions` note (singular `position` for one). Each note gives the position and its source line, the tried candidates, and either the candidates that could not be shown with the rest unused because a condition in the body could not be shown, none could be shown, or the result not used because a condition in the body could not be shown; when inference stopped at the proof step limit, the note ends with that limit (prefixing any candidates that could not be shown). Positions without candidates are omitted, and candidate lists use the standard note list limit with the remaining count. The notes are added only after inference was attempted and do not share keys with the other `E0474` or `E0475` notes; their presence tells the reader that inference was tried and the final body still failed, while the rest of the diagnostic remains the pre-inference report.

When the rejected refinement lies on the outermost layer of a type, suggest checking the value with `Refinement.check` and handling failure or writing the needed facts on a binding annotation. For a refinement on the outermost layer of a list's element type, suggest checking elements individually, handling failure, and collecting passing elements. No suggestion is attached for deeper nesting. Rationale: Applying `Refinement.check` to the whole value does not change a nested type.

When the rejected definition calls one of the standard tuple projections (`Pair.first`, `Pair.second`, `Triple.first`, `Triple.second`, `Triple.third`) in its body, `E0474` also suggests taking the value apart with a `match` arm (`case Pair(a, b) -> ...` or `case Triple(a, b, c) -> ...`), once for each arm form in the order of the projections' full names. Rationale: In a body these calls are ordinary calls whose results carry no fact from the refinement, while the pattern variables of a `match` arm carry the facts about the fields ("Refinement types" in [Type system](../01-spec/01-06-type-system.md)). A `bind` pattern is not suggested because it adds no facts.

Counterexamples show values of the original types as a sequence of `name = value` bindings formatted and escaped like `Show`, with `Bytes` shown as `Bytes.fromList([0x00u8, ...])`. The entire assignment sequence is capped at 4096 bytes, truncating long quoted values while preserving quotes and complete escape sequences, and summarizing omitted assignments with `and {count} more`. Leaf conditions, premises, and counterexamples of dependent function types use the referenced parameter names. Internal proof certificate numbers are never displayed.

When decomposing function types and similar composite types, notes list each step (parameter, result, type argument, etc.) and comparison direction from outside in. Contravariant parameters note the reversed direction, showing the condition required by the original value's type in `required_flipped` (or `required_flipped_hidden` if undisplayable). Invariant positions require equal types, and effect rows require covering. Decomposition mismatches reported via `E0401` also show the relevant step. When reporting missing effects on a caller-supplied function type via `E0501`, notes show the argument index and missing effects, suggesting either annotating `uses` on the parameter's function type or passing a function without those effects.

[Decision] `E0475` reports that a proof query in the body being checked could not finish within its steps limit. It reports steps used, limit, source, and accounting version. The limit does not come from a declaration merely called or referenced by the body. If the source is `@proofSteps`, the diagnostic shows the attribute span. Suggestions cover intermediate facts in annotations, splitting conditions with `if` or `match`, and adjusting the limit in a body that permits the attribute. The explanation for the code also describes changing the owning package’s `proof-steps` for a package-sourced limit, or adjusting an existing CLI override for a CLI-sourced limit. A cutoff in a candidate join query or an inference query discards that candidate or inference attempt without reporting `E0475`; only a cutoff in the final ordinary proof query reports `E0475`.

[Decision] `E0481` states that storable coefficients are signed 128-bit integers and reports the same four accounting items as `E0475`. Suggestions guide splitting conditions, shrinking constants, or moving large arithmetic outside refinements, without suggesting raising the limit. Rationale: Raising `steps` does not widen the representable coefficient range.

[Decision] `E0482` reports an invalid regular expression pattern with message `invalid regular expression pattern: {reason}`, primary label `invalid pattern`, and seven reasons: `malformed pattern`, `repetition operators cannot be stacked`, `pattern uses syntax outside the supported dialect`, `pattern exceeds the size limit of 4096`, `pattern exceeds the nesting depth limit of 100`, `repetition count exceeds the limit of 1000`, and `cannot prove that the pattern value is valid`. For a literal, the parser's character position is mapped back into the literal's source: a position at an escaped character covers the whole escape sequence, a raw-string position covers one source character, an indented multiline literal skips the indentation of the closing line and escaped line continuations, and a position at the decoded end, such as the end of an unclosed group or character class, covers the closing quote. For a constant expression or variable, the primary span is the expression at its use site, and the declarations of constants contributing to the value are attached as secondary spans labeled `constant declared here` up to the standard limit with a note for omitted declarations. The help is selected by the reason and the dialect case. A deletion edit removing a directly stacked second repetition operator is attached only for the pairs `**`, `++`, `??`, `*?`, `+?`, and `*+` and only when deleting it makes the pattern parse. For syntax outside the dialect, the replacements `\d` to `[0-9]`, `\w` to `[A-Za-z0-9_]`, `\s` to `[ \t\n\r]`, removal of a leading `^`, and removal of a trailing unescaped `$` are attached together as one suggestion only when applying all of them produces a parseable pattern. Malformed, size, depth, and repetition-limit errors attach no edits.

### Handling warnings

[Decision] Warnings are reported in the same form as errors under both `check` and `run`: placed in `diagnostics` when a single inspection report is requested, and written to standard error otherwise. If only warnings occur, `check` exits with exit status 0 and `run` proceeds to execute. When `--deny-warnings` is passed to `check`, `run`, or `test`, warnings are treated as errors and exit with exit status 2 just like checking errors.

[Decision] `W0401` and `W0402` are used not only for legacy constant evaluation but also for division by zero and overflow proven certain by local integer interval analysis. New candidates include notes showing the inferred closed interval, the type's value domain for overflow, and that the warning holds only if the operation is reached and all operands evaluate normally. The primary span is the divisor or whole operation, with up to 8 secondary spans on contributing bindings and comparisons. Legacy constant warnings take priority, and candidates sharing original `NodeId`, cause, and primary span are deduplicated into one. Typing rules and runtime checks are unchanged, and no automatic edits are attached. Warning generation and selection order follow [Type checker](02-05-typechecker.md#warnings).

Local analysis targets the seven arithmetic integer types, reporting overflow for addition, subtraction, unary negation on the four signed types, and multiplication by a single-point constant on either side, as well as division by zero for `div` and `mod`. The same checks apply to the `Integer` and `UnsignedInteger` aliases. General multiplication, propagating quotient/remainder result intervals, and `Byte` arithmetic are not added. Existing constant warnings for standard functions and `Decimal` are preserved.

Type names in `W0402` use the default display names of built-in types, showing `Integer64` as `Integer` and `UnsignedInteger` as `UnsignedInteger64`. Divisor intervals in `W0401` and pre-range-check result intervals and allowed ranges in `W0402` are shown as decimal closed intervals `[lo,hi]`; endpoints outside the target type—such as the product of two `UnsignedInteger64` maxima—are displayed accurately as-is. Text and JSON diagnostics share this display without changing JSON fields or format version.

[Decision] `W0404` is emitted when the entire inferred interval of a standard shift's direct argument `n` is disjoint from the allowed range `[0,w−1]`, covering the seven arithmetic integer types, `Byte`, and their type-alias modules. It is not emitted on intersection, `Top`, `Bottom`, unreachable calls, or calls where not all arguments produce normal values. Operations and HTTP record fields are excluded. Rationale: Because operations can be intercepted by language handlers, the default implementation's domain alone does not prove a call halts at runtime.

The primary message is ``argument `{parameter}` to `{function}` is always out of range``, the primary label is `always out of range`, and the primary span is the shift-amount argument. Notes show the inferred interval (`inferred_range`), allowed range (`allowed_range`), and the condition that the call is reached and all arguments evaluate normally (`local_analysis`). Intervals use decimal closed intervals `[lo,hi]`, with up to 8 secondary spans (`origin`) on contributing bindings and comparisons. Function names strip `Benitoite.` from the resolved standard declaration name. Text and JSON use the same diagnostic without changing JSON fields or format version; no field-specific primary message or automatic edits are attached. Generation order, selection order, and deduplication match `W0401` and `W0402`.

These local-analysis warnings do not assert whole-program failure, reachability of the site, or termination. Unknowns, unsupported constructs, and budget overflows emit no new diagnostics, and absence of warnings is never used to judge safety. Proofs over the evaluation relation for the target fragment and the scope and limits of finite comparison with the implementation follow [Formal semantics and verification](../07-quality/07-04-formal-semantics.md#evaluation-relation-for-the-interval-analysis-target-fragment).

[Provisional] Warning handling follows these rules:

- Warnings are placed into the diagnostic list alongside errors by each checking stage. Error-free stages produce lists containing only warnings. When an error stops advancement to subsequent stages, warnings from stages up to that point are still emitted alongside the errors.
- Under `run`, all warnings are written before execution begins; script output appears after warnings.
- With `--deny-warnings`, warnings are emitted with error severity and a note stating they were treated as errors due to `--deny-warnings`, while keeping their `W` code unchanged.
- No option to silence warnings and no source syntax to suppress warnings are provided.
- Warnings inside the standard library, dependency package modules, and dependency `package.bnt` files are not shown, whereas errors are shown. Because `--deny-warnings` applies after filtering out those warnings, dependency warnings never stop checking. When checking a package under development as the root, its warnings are shown as root warnings; entry and dependency settings files are distinguished by module kind.

[Decision] `W0405` is emitted for valid exact-host matches or CIDRs wholly contained in `::ffff:0:0/96`, targeting closed scope arguments on effects, types, and aliases as well as known dynamic patterns in `Scope.checkHost`, `Scope.checkEndpoint`, and `Http.checkRequestIn`. The primary span is the originally specified host string, deduplicating multiple paths or expansions reaching the same original specification into one warning. For dynamic patterns, the primary span is the call's pattern argument, attaching the originating declaration as a secondary span when passed through a constant; passing the same constant to distinct calls emits one warning per call. It is checked independently of target or port defect diagnostics. Notes state that because this IPv6 form is rejected as a target, the condition matches no valid target, and suggest specifying it in IPv4 form with no automatic edit.

[Decision] `W0406` is emitted on direct `Scope.checkPathInAt` calls when both a valid pattern and a valid target have path bases and their path bases differ. The primary span is the target and a secondary span is the pattern, also attaching the originating declaration when passed through a constant. Separate notes distinguish cases where membership depends on path base values from cases where non-membership holds for every valid path base value. For example, when a target relative to `cwd` was intended, suggest writing the pattern as `{cwd}/data/**`; `{name}` on the target side is not a path base specification. No automatic edit is attached, and the warning is not replaced by an additional `E0462` rejection. Both warnings follow standard/dependency warning suppression and `--deny-warnings` rules. Excluded pairs and additional-check order follow [Type checker](02-05-typechecker.md#post-body-checks).

The guidance identifies the entry as the source of `{root}`, the working directory as the source of `{cwd}`, and a valid `HOME` as the source of `{home}`. Braces on the target side do not select a path base.

### Displaying types

[Decision] Before displaying a diagnostic, all types appearing in its body, labels, notes, and suggestions are collected, and only type constructors sharing a short name with distinct declaration IDs are qualified with module names. The same table applies to type arguments, tuples, function parameters and return types, and types inside `Fail`. Type aliases referring to the same declaration are not collisions. Type parameters and rigid type names also share one table per diagnostic. Rationale: Avoids `expected Box, found Box` while keeping ordinary type displays short.

Qualification uses an `import` alias visible in the primary span's module—choosing the shortest if multiple exist, breaking ties lexicographically—and otherwise the module name at load time (`A.Box` / `B.Box` for root types, `Tk.Slug.Box` / `Words.Slug.Box` for dependency types, `main.Box` for entry types). If a collision persists even after qualification, the declaration's file, line, and column are noted. Text and JSON share the same display without changing JSON fields or format version. Type identity and name resolution are unchanged, and `E1010` external-boundary notes and prelude-shadowing guidance still decide from declaration IDs.

[Decision] Refinement predicates are displayed using binding, field, and parameter names and constructor predicate names such as `Shape.isCircle(v)`. Comparisons and binary logical operators use source infix notation with `<>` for inequality. Characters and strings use `Show` escaping. Finite floats use standard stringification formatting with `f32` appended for `Float32`; `Decimal` appends `m` to standard stringification formatting. `NaN` and positive/negative infinity are shown as `(0.0 / 0.0)`, `(1.0 / 0.0)`, and `(-1.0 / 0.0)`, appending `f32` to each literal for `Float32`.

Range variables are displayed by their declaration name, adding the clause's operation name for clause range variables sharing a name with an enclosing function's range variable, or `[_]` if no name can be resolved. Diagnostics, generated artifacts, and runtime `CheckError.expected` share this format, except that clause range variables in runtime expected types display as `[_]` and Lean's synthetic-table renderer returns the fixed string `expected refinement` (which is not a public diagnostic display).

### Message language

[Decision] Messages for diagnostics and for runtime error, resource exhaustion, release failure, and internal error reports are written in English. Messages are collected in templates in the diagnostic table, separated from the code that emits diagnostics. Rationale: Keeping text separate from logic allows adding messages in other languages by swapping the table.

### Text format

[Decision] When no single inspection report is requested, the CLI defaults to writing diagnostics to standard error in Rust-style text format. An option enables writing the same content in JSON ("JSON format" below). Text and JSON are produced from the same internal representation.

[Provisional] Each diagnostic is formatted as follows:

```text
error[E0401]: mismatched types
  --> count.bnt:3:22
   |
 3 |   bind n: Integer <- "a"
   |                      ^^^ expected `Integer`, found `String`
   |
  ::: count.bnt:1:10
   |
 1 | function f(x: Integer) -> Integer
   |          --- declared here
   |
   = note: ...
   = help: ...
```

- Line 1 shows severity (`error` or `warning`), the code in square brackets, and the message.
- The `-->` line shows the primary span's file display name, line, and column. Display names, including imported modules and standard library files (`<benitoite>/X/Y.bnt`), are specified in [Source management and spans](02-02-source-and-spans.md).
- The source excerpt shows the line containing the primary span with its line number, underlining the span with `^` and attaching the label. A leading byte order mark on line 1 is omitted from excerpts. When a span spans multiple lines, the first line is shown with `^` extending to line end.
- Secondary spans appear on the same line if on the primary line, or with an added `:::` line and excerpt if on another line or file, underlined with `-` and labeled.
- Notes and suggestions appear as `= note:` and `= help:` lines. Suggestions with replacements follow the `= help:` line with the post-replacement line (numbered) and `~` under changed parts.

```text
error[E0333]: `IO` is a module, not an effect
  --> report.bnt:4:30
   |
 4 | function main() -> Unit uses IO
   |                              ^^ expected an effect
   |
   = help: use `IO.All` to allow every effect in `Benitoite.IO`
   |
 4 | function main() -> Unit uses IO.All
   |                              ~~~~~~
```

Tabs in excerpts are expanded to 4 spaces so `^`, `-`, and `~` align. Diagnostic code numbers and wording in examples in this chapter are illustrative.

[Provisional] In text format, terminal control characters (`C0`, `DEL`, `C1`), bidirectional formatting controls (`U+061C`, `U+200E`, `U+200F`, `U+202A`–`U+202E`, `U+2066`–`U+2069`), and `U+FEFF` appearing in excerpts, lines with suggestions applied, file display names, headings, labels, notes, help text, trace frame names, wait kinds, or backtraces are never printed raw; they are escaped as `\u{1B}` using uppercase hexadecimal code points. Tabs in excerpts and suggestions become 4 spaces as above. Alignment of `^`, `-`, `~`, and trace name columns matches the post-escape display width. Rationale: Prevents characters embedded in diagnostics from altering terminal display, reordering text, or forging extra lines.

Notes and help text strip one trailing LF, split on LF, escape each line, and align continuation lines with the start of line 1's body. Backtraces are likewise split into lines and escaped per line; other embedded LFs are escaped. Lines with suggestions applied split on LF and strip CR from CRLF before display, so bare CR renders as `\u{D}`. Escaping happens during rendering without altering diagnostic values. JSON format does not apply this escaping and emits original characters as JSON strings. `Result.Error` strings returned by `main` are printed verbatim as user output.

[Provisional] If standard error is a terminal, severity, codes, and markers may be colored. If the `NO_COLOR` environment variable is set, no color is emitted.

[Provisional] Checking diagnostics are emitted in stage order; within a stage, in the order files were loaded (starting file first); and within a file, in source-span order. Type checking continues after type errors to report all mutually independent errors. In text format, at most 50 diagnostics (errors and warnings combined) are printed per check, showing only the counts beyond that limit.

[Provisional] A summary count line is printed at the end, counting errors and warnings separately. Warnings treated as errors via `--deny-warnings` are counted as errors.

| Case | Summary line |
|---|---|
| Errors present | `error: could not run count.bnt due to 3 previous errors; 2 warnings emitted` (omit `; …` if no warnings) |
| Warnings only | `warning: 2 warnings emitted` |
| Neither errors nor warnings | Omitted |

Under `check`, `could not run` becomes `could not check`; under `test`, `could not test`.

### JSON format

[Provisional] When `--diagnostics=json` ([CLI](../06-tooling/06-01-cli.md)) is specified without requesting a single inspection report, each diagnostic is written to standard error as a one-line JSON object instead of text, with the following fields:

| Field | Contents |
|---|---|
| `kind` | Report kind; values in the table below |
| `severity` | `"error"` or `"warning"` |
| `code` | Diagnostic code |
| `message` | Message |
| `primary` | Primary span in the location format below |
| `secondary` | Array of secondary spans |
| `notes` | Array of note strings |
| `data` | Optional machine-readable data; field omitted when none applies |
| `helps` | Array of suggestions; each element has `message` (string) and `edits` (array of replacements, each with `file`, `start` and `end` containing `line`/`column`/`offset`, and `replacement` string; empty array when no replacements) |

Each location has `file` (display name), `start` and `end` (each with `line`, `column`, `offset`), and `label`. As in text format, `line` and `column` are 1-based (`column` counts Unicode code points), and `offset` is the byte offset from the start of the file. Reports without a location set `primary` to `null`.

[Provisional] `kind` values are as follows. `severity` is `"warning"` only for warning diagnostics and `"error"` for all others; warnings treated as errors via `--deny-warnings` have `"error"`.

| `kind` | Report | `code` |
|---|---|---|
| `"check"` | Checking error and warning diagnostics; inside `checkReport`/`testCheckReport`, also includes usage errors (below) | `E`/`W` codes; `null` only for usage errors inside reports |
| `"limit"` | Implementation limits | `L` codes |
| `"runtime"` | Runtime errors, including final output flush failures (`R02nn`) after stopping via `Process.exit` or an interrupt request | `R01nn`, `R02nn`, `R04nn`, `R05nn`, `R06nn`, `R07nn`, `R08nn`, `R10nn` |
| `"resource"` | Resource exhaustion | `R09nn` |
| `"release"` | Release failures during shutdown caused by `Process.exit` or an interrupt request (below) | `R04nn` |
| `"die"` | Explicit failure exit rendered from an internal exit result ("Exit status" in [CLI](../06-tooling/06-01-cli.md), including information returned on `or die` failure in source) | `null` |
| `"args"` | Pre-execution errors (command-line arguments) | `R03nn` |
| `"internal"` | Internal errors | `null` |

[Decision] The single reports of `check --report=json` and `test --check --report=json` ([CLI](../06-tooling/06-01-cli.md#non-executing-inspection-report-for-main)) place JSON produced by the existing diagnostic renderer into the `diagnostics` array without also writing diagnostics to standard error or appending JSON Lines lines. Under `status: "usageError"` in both reports, `kind: "check"` with `code: null` and `primary: null` is allowed only inside `diagnostics`; this exception is not added to existing diagnostic JSON Lines, preserving diagnostic format 1 semantics.

JSON Lines format never truncates by diagnostic count and writes no summary count line; every report is written one by one as a single-line JSON object.

[Decision] Interval analysis summaries are placed in the optional `intervalAnalysis` field of the single inspection report overall and per `Target`, never adding summary lines to diagnostic objects or ordinary diagnostic JSON Lines. Definitions of `basis: localIntervals`, `coverage: all/some/none`, original definition counts, counts, `phaseStops`, and `usage` follow "Additional interval analysis report" in [CLI](../06-tooling/06-01-cli.md#additional-interval-analysis-report). Report format 1 for `main` and ordinary `test`, format 2 for doc tests, and existing diagnostic format 1 are preserved.

`coverage` describes only analysis scope and does not affect type/effect checking, contract-extraction `complete`, or report acceptance rules. `coverage: all` does not assert exhaustiveness of warnings, and `some`/`none` alone never turn into checking errors. Promoting warnings via `--deny-warnings` retains the summary and keeps existing `checkError` and exit status 2 behavior. Harnesses do not describe the absence of warnings as safety, reading the summary showing unsupported/unanalyzed coverage separately from diagnostics.

The following are never formatted as JSON even when JSON format is requested:

- `Result.Error` strings returned by `main`: script output rather than a language implementation report, written verbatim with a newline just as in text format ("Program execution flow" in [Runtime](02-09-runtime.md)).
- Usage errors ([CLI](../06-tooling/06-01-cli.md)): because option specification itself can be invalid, they are written as text. However, if a valid `--report=json` appears within the options of `check` or `test`, the error is placed inside the corresponding single report in the form above; `test --report=json` without `--check` is a `testCheckReport` usage error and does not run tests. Consumption of separate values and recognition scope for reports are specified in [CLI](../06-tooling/06-01-cli.md#options).
- Messages written by Rust's standard library on heap allocation failure ("Resource tracking" in [Runtime](02-09-runtime.md)), emitted outside the language implementation's formatting.

Text format and JSON format are produced from the same internal representation, keeping human-facing messages, spans, notes, and suggestions identical. Machine-readable `data` is emitted only in JSON.

[Decision] Public `E0519` diagnostics populate `data.scope` as follows in both JSON Lines and single inspection reports. This is an optional-field addition that does not change the diagnostic format or inspection report versions.

| Field | Value |
|---|---|
| `role` | `check`, `projection`, `widen` (mandatory checks), `effect` (effect covering), or `admission` (scoped call admission) |
| `reason` | `notCovered`, `atomicCoverOnly`, `unknownSource`, `budgetExceeded`, or `undeterminedRange` (the last indicates rejection under `role: admission` when the range could not be determined) |
| `definition` | Definition name for mandatory checks (no leading dot in the main module; user-facing names for implementation methods); `null` for other roles |
| `definitionKind` | `implementMethod` only for implementation methods |
| `surfacePreorder` | Surface preorder number; `null` when numbering stopped or for roles other than mandatory checks |
| `required`, `known` | Arrays of the contract's range and the range chosen by local rules. Each closed-range element shares the structure of `contracts.atoms[].scope` in "Non-executing inspection report for main" in [CLI](../06-tooling/06-01-cli.md#non-executing-inspection-report-for-main). `Top` is `{"kind":"all"}`, and a field is `null` only when the array itself cannot be obtained. Range variables use `{"kind":"variable","name":"R"}`, adding the clause operation name in `operation` for a clause range variable colliding in name |
| `uncoveredAtom` | Display of the atom not covered in effect covering; `null` otherwise |
| `source` | `literalConditions`, `unknownConditions`, `noProvenance`, `numberingStopped`, `analysisBudget`, `effectFlow`, or `successfulCheck`; `null` if no provenance information exists |
| `budget` | Array of exceeded budgets; each element has `analysis` (`at`, `legacy`, `numbering`), `resource` (`operations`, `items`, `events`), `scope` (`whole`, `body`), and integer `limit`; `null` if none exceeded |

When a rule chooses `Top` due to unknown provenance or budget overflow, the elements of `known` are also `{"kind":"all"}`; the reason for choosing `Top` is distinguished by `reason` and `source`.

[Decision] `E0601` diagnostics populate `data.missingArms` as follows in both JSON Lines and single inspection reports. This is an optional-field addition that does not change the diagnostic format or inspection report versions.

| Field | Value |
|---|---|
| `insertAt` | Place to insert the branches, with `file` (display name), `line`, `column`, and `offset`: the start of the line of `end match`, or the position of `end` when other tokens precede it on that line (a one-line `match`) |
| `indent` | Whitespace at the start of the line of the last `case`, placed before each added branch |
| `lineEnding` | Line ending of the line of the last `case` (`"\n"` when that line has none), placed after each added branch |
| `newLineBefore` | `true` when a line ending must precede the inserted branches (one-line `match`) |
| `resultType` | Result type of the `match` in the type display rules ("Displaying types" above); `null` when unknown |
| `patterns` | Array of the writable patterns in the order to add them (at most 16) |
| `complete` | `true` when adding branches for all `patterns` makes the `match` exhaustive; `false` when the limit of 16 or the exhaustiveness budget stopped the collection |

### Path base preparation failures

[Decision] When the run's `σ` lacks a path base required by the entry point's known contracts, emit `R0302` naming the missing base and return before starting `main` or tests as a stop with exit status 1. Dynamic `At` failures remain `ScopeError.At` values and are never turned into `R0302`.

### Reporting runtime errors and resource exhaustion

[Decision] When an external function's result refinement fails or cannot be evaluated, emit `R0602` showing the function's qualified name and expected type display. The primary message is ``the result of external function `{function}` does not satisfy `{expected}` ``, returning `EndKind::Stopped` with exit status 1 and reporting the same diagnostic in both text and JSON. Plan, environment, or value-shape mismatches are reported as internal errors rather than `R0602`.

[Decision] External-function traps, component ABI violations, and instantiation failures other than resource limits report `R0601`; fuel reports `R0904`; linear memory and value-transfer budget report `R0905`; table element counts, core instance/memory/table counts, and component handles report `R0906`; and oversized language values constructed from return values report `R0902`. Reports include the function's qualified name; `R0601` attaches the component's display path, export name, and trap display; `R0904`–`R0906` attach the limit value and component's display path. `R0905` notes whether linear memory or value-transfer budget was exceeded. Wasmtime's hostcall-fuel exhaustion is recognized by downcasting to the public `Trap::HostcallFuelExhausted`; adapter internal report codes 1–4, the host-side value-transfer budget checks of arguments on the typed fast path (`typed.rs`) and on the dynamic path and the stateful dynamic path (`convert.rs`), and the host-side encoding and decoding of adapter buffers (`adapter/codec.rs`) also report `R0905`. `codec_failure` in `adapter/runtime.rs` reports `WireError::TransferLimit`, `ConstructionLimit`, and `Memory32` as `R0905` for the value-transfer budget. The value-transfer budget also applies to strings copied between nested components inside a user component, with the count starting anew at each crossing in each direction. `R0906` names the resource kind and includes the required count for table elements and core resource counts where available. Because component handles cannot report a required count, the body is ``the external function `{function}` exceeded the limit of {limit} component handles``, stating the limit and overflow. Component handle limits count allocated slots and active lends; dropping a handle frees its slot for reuse in the same table but does not decrease the count. The primary span is the synthesized external-function declaration span, with the caller span appearing in the remaining call trace. Interrupts produce no trap report and exit with exit status 130.

[Provisional] Runtime errors and resource exhaustion are written to standard error in the same text format as checking diagnostics, with `runtime error` in the severity slot and the primary span on the expression that caused the runtime error (or for resource exhaustion, the overflowing call or the operation attempting to construct an oversized value; [Evaluation semantics](../01-spec/01-08-evaluation.md)). Handling when that expression lies inside standard library source follows "Recording runtime error information" in [Virtual machine](02-08-vm.md).

[Decision] Reports include a trace of remaining call frames listed from innermost outward. Each frame shows the function name (or `<lambda>` and its definition span for lambdas) and the call site span. When more than 20 frames exist, the innermost 10 and outermost 10 frames are shown along with the omitted frame count. A note states that functions left by tail calls are not shown.

[Provisional] Trace frames, their names and call-site spans, and the primary span are built per "Recording runtime error information" in [Virtual machine](02-08-vm.md). Each frame occupies one line of `name` and `at location`, aligning the `at` column to the longest name width across the call trace and the task-spawn trace below combined. Names are formatted as follows:

- User top-level functions: function name, qualified by module name (`Report.format`) when not in the starting module
- User implementation methods: composed from type class name, implemented type, and method name (`Show[Person].show`)
- User lambdas: `<lambda file:line:column>` (span where the lambda was written)
- User `handle` bodies/clauses and `lazy` bodies: `<handle file:line:column>`, `<case operation-name file:line:column>` (e.g., `<case Log.write report.bnt:8:5>`), and `<lazy file:line:column>` (span where written)
- Public standard library functions and implementation methods, and built-in functions/operations used as values: qualified names (`List.map`, `Integer.floorDivide`, `Console.writeLine`, etc.), with methods in the same form as user implementation methods
- Standard library helper functions (including lambdas, `handle` bodies/clauses, and `lazy` bodies inside standard library source): omitted

These names are constructed from prototype names and origin kinds ("Prototype names and origin kinds" in [Bytecode and code generation](02-07-bytecode.md)).

Frames without a call-site span (a task's initial frame, or frames called from standard library source) show only their name. The outermost frame of each task's stack—including `main`'s task—remains a frame without a call-site span even after replacement by a tail call.

```text
runtime error[R0101]: division by zero
  --> count.bnt:10:13
   |
10 |   bind q <- a div b
   |             ^^^^^^^
   |
   = note: call trace (innermost first):
             ratio                    at count.bnt:22:55
             <lambda count.bnt:22:34>
             main
   = note: functions left by tail calls are not shown
```

In this example, `List.map` on line 22 (`bind rs <- List.map(xs: xs, f: lambda(value) return ratio(a: value, b: n) + 1 end lambda)`) tail-calls a standard library helper function, which calls the lambda, which calls `ratio`. Because `List.map`'s frame is replaced by the helper function's frame via tail call and helper frames are omitted, neither appears in the trace. Because the lambda was called from standard library source, only its name is shown. Because `ratio` is called before adding 1, it is not a tail call and the lambda's frame remains; had the lambda been written `lambda(value) return ratio(a: value, b: n) end lambda`, it would be a tail call and the lambda's frame would not appear.

[Provisional] When a runtime error occurs in a task other than `main`'s task ([Concurrency](../01-spec/01-11-concurrency.md)), the call trace shows only the failing task's frames, followed by a task-spawn trace listing spawn sites from the innermost task out to `main`'s task. Under the `test` command, because the initial task is the test function rather than `main`, the trace ends at the test function's task with the test function's name as the outermost frame ("Reporting results" in [User program testing](../06-tooling/06-04-test-runner.md)). Each frame shows the task-spawning function (`TaskGroup.spawn`, `Task.all`, etc.) and its call span; if that call is in standard library source (such as `TaskGroup.spawn` inside `Http.serve`), it shows the innermost call's name and span in user source, just like the call trace's primary span. Call traces of other tasks are not shown. Materials are recorded per task by [Virtual machine](02-08-vm.md).

```text
runtime error[R0101]: division by zero
  --> server.bnt:10:13
   |
10 |   bind q <- a div b
   |             ^^^^^^^
   |
   = note: call trace (innermost first):
             ratio      at server.bnt:18:9
             route
   = note: in a task started by (innermost first):
             Http.serve at server.bnt:25:10
             main
   = note: functions left by tail calls are not shown
```

In JSON format, a single line is emitted carrying the same fields as diagnostics plus `trace` (array of call-trace frames), `traceOmitted` (count of omitted frames), and `taskOrigins` (array of task-spawn trace frames). Each element of `trace` and `taskOrigins` has `function` (the name above) and `location` (location format, or `null` if absent). When the error occurred in `main`'s task (or the test function's task under `test`), `taskOrigins` is an empty array.

[Provisional] Runtime errors without a primary span omit the `-->` line and excerpt. Write failures to standard output or standard error ("Output buffering" in [Runtime](02-09-runtime.md)) have neither primary span nor call trace, printing only line 1 and a note naming the failed stream and reason.

```text
runtime error[R0201]: failed to write to standard output
   = note: broken pipe
```

Final flush failures after stopping via `Process.exit` or an interrupt request ("Program execution flow" in [Runtime](02-09-runtime.md)) use the same format. Unlike release failures during shutdown ("Reporting release failures" below), JSON `kind` is `"runtime"`, and the exit status remains that of the stop cause.

[Provisional] Resource exhaustion reports for single-operation oversized values name the value-constructing function (or `+`) in the message and state the computed size and limit in notes; input-reading operations name the called public function and limit in the message. Even when `File.readTextIn` and `File.readBytesIn` share internal reading logic, the primary message uses each scoped entry point's own name.

Because the first-release language implementation performs no runtime permission control, permission denials are never reported.

[Provisional] Task deadlock (`R1001`; "Failure and shutdown" in [Concurrency](../01-spec/01-11-concurrency.md)) has no single halting expression, so it carries no primary span or call trace and omits the `-->` line and excerpt. Instead, notes list one line per waiting task showing the task (`main` for `main`'s task, or the innermost frame name and span of the task-spawn trace for other tasks; under `test`, the test function's name for the initial task), the wait kind, and the wait location. The task column and wait-kind column are each aligned to their longest width; lines without a wait location omit it. Wait locations are built from the materials of "Recording runtime error information" in [Virtual machine](02-08-vm.md) by the same rule as primary spans; for a line awaiting `TaskGroup` release, the wait location is the `with` binding (the bound name's span), matching the primary span in "Reporting release failures" below. Tasks are listed in spawn order.

```text
runtime error[R1001]: no task can proceed because tasks are waiting for each other
   = note: waiting tasks:
             main                              waits for TaskGroup release at pair.bnt:11:8
             TaskGroup.spawn at pair.bnt:12:15 waits for Task.await        at pair.bnt:4:31
             TaskGroup.spawn at pair.bnt:13:15 waits for Task.await        at pair.bnt:4:31
```

In this example, two tasks spawned on lines 12 and 13 wait for each other's results at `Task.await` on line 4 of the same user function. `main` waits for group release upon leaving `with group = TaskGroup.open() do` on line 11, with its wait location on the bound name `group`.

In JSON format, `trace` and `taskOrigins` are empty arrays and `waitingTasks` is added, with each element holding `task` (task name and location above), `waitsFor` (wait kind), and `location` (wait location, or `null` if absent).

Reports for command-line arguments that are not valid UTF-8 have no source span, omit excerpts, and state the argument's index in the message.

### Reporting release failures

[Provisional] Release failures on leaving `with`, task cancellation, or a handler discarding the body's continuation are reported as runtime errors (resource release failure; "Release failure" in [Resource management](../01-spec/01-10-resources.md)). The primary span is the released `with` binding, or the clause returning without `resume` / the call that spawned the cancelled task, and notes list the resource type, open span, and failure reason for each failed release (listing all when multiple fail).

[Provisional] Release failures occurring during shutdown caused by a runtime error or resource exhaustion are appended as notes to that report without replacing the prior runtime error.

```text
   = note: while stopping, failed to release `File.Writer` opened at count.bnt:5:8: no space left on device
```

[Provisional] Release failures occurring during shutdown caused by `Process.exit` or an interrupt request are written in the following form per failure without changing the exit status ("Shutdown procedure" in [Virtual machine](02-08-vm.md)); in JSON format, `kind` is `"release"`.

```text
error[R0401]: failed to release `File.Writer` opened at count.bnt:5:8
   = note: no space left on device
   = note: the program was exiting by `Process.exit(2)`; the exit status is not changed
```

For an interrupt request, the final note is `the program was interrupted; the exit status is not changed`. Failures of resource types whose release failures are not runtime errors (`Http.Exchange`) are never reported at any time.

### Reporting internal errors and implementation limits

[Provisional] Internal errors (unrecoverable states in desugaring or code generation, missing table entries, Rust panics; [Pipeline](02-01-pipeline.md), [Runtime](02-09-runtime.md)) are written to standard error as `internal error` with no diagnostic code, exiting with exit status 3. Reports include the language implementation version, the stage where the internal error occurred, for Rust panics the payload and panicking thread (main thread, checking stage, VM thread, worker thread, or writer thread), a backtrace of the language implementation if available, and a sentence asking the user to report it as an internal error. The thread note is written only for panics, and the panic payload is not repeated if identical to the error description. In JSON format, version, stage, thread, panic payload, and reporting request go in `notes`, and the backtrace in string field `backtrace`. Checking errors whose primary span lies inside standard library source ("Storing standard library source" in [Name resolution and module loading](02-04-resolver.md)) are also internal errors; rather than being emitted as checking diagnostics, they are emitted as `internal error` with checking as the stage and exit with exit status 3.

[Decision] Under `check --report=json` and `test --check --report=json`, internal-error diagnostics caught inside the report boundary are placed in the single report's `diagnostics`, setting `status` to `internalError`, `complete` to `false`, and returning exit status 3. Errors inside standard library source share this classification, while user warnings promoted by `--deny-warnings` yield `checkError` and exit status 2. Diagnostics are not duplicated to standard error. JSON serialization completes before writing begins; if writing fails, exit status 1 is returned without emitting another report. Catching scope and failures outside completed-report guarantees are specified in "Non-executing inspection report for main" in [CLI](../06-tooling/06-01-cli.md#non-executing-inspection-report-for-main). Existing diagnostic JSON Lines format is unchanged.

[Provisional] When the VM has transcribed a worker-thread or writer-thread panic as a description-only internal error, even if listed alongside other internal-error reports, it is replaced in place by the original panic report while preserving any distinct internal-error reports alongside it. If no transcribed report exists, worker-thread internal errors are placed at the start of the report list and writer-thread internal errors at the end. Rationale: Avoids duplicating the same internal error into two reports while never losing records of distinct internal errors.

Implementation limits (`L` codes) indicate that a program is not erroneous but cannot be executed. They use the same text format as checking errors, with blank lines between diagnostics and ending with a summary count line. Per-prototype limits (`L0101`–`L0104`) put the primary span on the declaration of the overflowing function. Whole-program table-size limits and per-type-class/per-implementation count limits (`L0105`–`L0111`) have no primary span, omitting `-->` and excerpts and writing line 1 plus a note stating the limit. For `L0112`, decision-tree lowering limits put the primary span on the overflowing `match`, and generated instruction-count limits put it on the definition's span; the header states that the definition is too large to compile.

### Delivering reports outside execution

[Decision] Unless a single report is requested, the test runner writes checking diagnostics and internal-error reports to standard error in the same form as `check`. In ordinary runs, per-test results and totals are written to standard output, or as JSON Lines when `--diagnostics=json` is specified.

`test --check` emits no result lines or totals. With `--report=json`, only diagnostics, per-entry contracts, and source identification are placed in a single report. Partial results and completeness, discovery failures, internal errors, and interrupts are specified in [CLI](../06-tooling/06-01-cli.md#non-executing-inspection-report-for-tests).

[Provisional] Runtime error reports for failing tests are built from the same internal representation as runtime error reports in this chapter. Text and JSON Lines formats for per-test results are specified in [User program testing](../06-tooling/06-04-test-runner.md).

### Diagnostics in `ide` reports

[Decision] `benitoite ide` ("`ide` command line" in [CLI](../06-tooling/06-01-cli.md)) reports the diagnostics of the programs it checked in the text and JSON formats of this chapter. The `diagnostics` operation adds to each JSON diagnostic the programs that report it (`entries`, display paths, with `null` for the hidden entry of the module files), the key of its file (`fileKey`), and `relocatedFrom` (`"workspaceEntry"` when a diagnostic of the hidden entry's `import` line was moved to the start of the imported module file, otherwise `null`). The errors and warnings of `ide` itself (a target not found, a refused rename, a skipped file, and so on) are not diagnostics and have no diagnostic codes: they are reported as `messages` with a string `kind`, and their text form is `error(<kind>): ...` or `warning(<kind>): ...` with notes and help lines drawn as in "Text format". Rationale: Diagnostic codes are a contract of the language's checks shared by every subcommand; failures of a query tool would otherwise enter that contract and the generated diagnostic reference.

### Diagnostics for package commands

[Decision] Precondition errors of `benitoite package` commands and malformed records written by those commands belong to the packages-and-dependencies category, while file write failures use `E0126`. Where a pre-edit location is known, that alias or entry is the primary span. Malformed `effects` records (`E0929`) are also reported by the parser during normal loading ("Diagnostics from syntax rules" in [Lexer and parser](02-03-frontend.md)).

| Code | Condition |
|---|---|
| `E0126` | Safe replacement or creation of a file failed; if restoring `move` also failed, its reason is noted |
| `E0923` | Alias to add already exists |
| `E0924` | Alias to update does not exist |
| `E0925` | No header entries to move into the entry file |
| `E0926` | Destination already contains `language` or `dependency` |
| `E0927` | No dependency destination, or `add/update` was given an existing file other than `main.bnt` or `package.bnt` |
| `E0928` | `package.bnt` was specified as the entry file for `move` |
| `E0929` | `effects` record is empty or not a comma-separated list of capitalized names |
| `E0930` | Invalid limit value |
| `E0931` | Misplaced settings item or limit key |
| `E0932` | Dependency declared in a single-file entry |
| `E0933` | Doc example requires settings not observed by the original entry |

For E0930 from a settings file, the primary span is the entire string literal. A value supplied to `check_with_limits` has no source span. If the parsed byte count differs from the supplied byte count, the reason reports the mismatch.

Rationale: Treats command errors with source locations as diagnostics, distinguishing them from usage errors. `fmt`'s write diagnostic `E0125` is preserved unchanged.

### Diagnostics for file-level effect declarations

[Decision] Effects added by file-level declarations are diagnosed on the resolved effective contract. Unbound names, internal list errors, and visibility `E0329` are reported once at the file declaration span. Visibility `E0329`, entry-point `E0506`/`E0415`, and external-function `E0812` put the primary span on the contributing effect. File-originated `E0329` notes that the effect is added to every top-level public function and suggests removing the effect from the file declaration or moving the public function to another file rather than handling it in the body. For `E0514` where per-function and file-level `Fail` differ, the primary span is the contributing effect and the secondary span is the per-function `uses`. When the same effect appears on both the function and the file, entry-point `E0506`/`E0415` prioritize the file-level contributor. File-originated `E0506` explains that effects added by the file declaration cannot be cancelled by `handle` in the body. `E0812` suggests removing the file declaration or moving the function to another file, never automatically editing the file declaration for one function.

[Decision] `E0261` points to the `uses` token when file-level `uses` is empty, repeated, or placed after ordinary declarations. For misplacement, it suggests placing a single declaration after the `import` group, and when placed on the line after a bodyless function, also suggests writing a function's `uses` on the same physical line as its return type. Post-declaration `import` uses `E0219`, metadata uses `E0252`, and a file-level declaration in `package.bnt` uses `E0912`.

### Diagnostics for string interpolation formatting

[Decision] `E0262` reports empty format specs, whitespace, `-` signs, unknown kinds, specifier ordering, digit limits, and invalid combinations. The primary span covers the relevant part of original source, offering deletion of the colon on empty specs, deletion of whitespace or `-`, and adding `f` to precision without a kind as fix candidates when they match intent. Digit limits are checked before converting to host integers. Only the confirmed format range of the same interpolation after finishing the expression replaces pending diagnostics. UTF-8, disallowed characters, bidirectional controls, comments, and physical line breaks preserve their original diagnostics.

[Decision] `E0468` reports mismatches between a formatted interpolation's value type and its format spec, putting the primary span on the whole format including the colon and a related span on the value expression, showing the actual type and allowed type set. Implicit value conversion and parsing strings into numbers are not auto-fixed; guidance suggests choosing another format or explicitly converting to a number according to intent. Unformatted `E0422` and undetermined-type `E0407` remain distinct. When the whole type became undetermined due to an already-diagnosed cause, additional mismatches are suppressed, while mismatches against known outer structure, the binding's own contract, or a valid function's declared return type are retained.

The current language implementation checks type compatibility, but because execution is not yet connected, valid format specs are still rejected after compatibility checking with `E0262` and an unconnected note. Parsing and `fmt` accept valid format specs. This guard is an interim state until execution is connected (TODO-273 in docs/todo).

### Diagnostics for refinement type syntax

[Decision] `E0263` reports a refinement type written with braces after a type, such as `Integer{x | 0 < x}`, once over the whole type, and shows the form `refinement(x: Integer) where 0 < x`. The diagnostics produced while reading the braces are not reported separately. A `{` after a type is read this way only under the test in "Diagnostics for other-language syntax" in [Lexer and parser](02-03-frontend.md); other braces report `E0212`.

[Decision] `E0264` reports a short-form condition that continues on a later physical line. The primary span covers `refinement` and a secondary span the token on the later line, and the help shows the long form, which ends the line after `where` and closes the type with `end refinement`. A long form without `end refinement` reports `E0214`.

[Decision] `E0265` reports a short-form refinement type that other text follows on the same line where the condition cannot end: `=` and the value of a `const` declaration, or, in a lambda result type, a token other than `uses` and `return` after a complete condition. The primary span covers the refinement type. For a constant, a secondary span covers `=`, and the help shows enclosing the type in parentheses or closing it with `end refinement`; for a lambda, it shows that the condition ends at `uses`, `return`, a same-line `end refinement`, or the end of the line.

[Decision] `E0266` reports `where` after a type without `refinement`. The primary span covers `where`, and the help shows `refinement(x: T) where condition` with the base type. When the condition is a type-parameter constraint such as `T where T: Ord`, the help shows declaring it in the type-parameter brackets.
