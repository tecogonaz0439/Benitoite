# Type system

## Purpose and scope

This chapter specifies the kinds of types and type equality, type inference and type annotations, function-type effects and effect polymorphism, typing of operators and equality, and type classes.

This chapter specifies the type system. It also covers typing of string interpolation, built-in constraints, type classes and standard type classes, explicit laziness, mutable state, and typing of effect handlers. Record typing is specified in [Algebraic data types and pattern matching](01-05-data-types.md).

## Background

The grammar of types and signatures is specified in [Syntax](01-02-syntax.md), values and operational semantics of basic types in [Basic types semantics](01-04-types-basic.md), and typing of algebraic data types and patterns in [Algebraic data types and pattern matching](01-05-data-types.md). Which binding each name denotes is assumed already determined by the rules of [Names, scope, and modules](01-03-names-modules.md). Built-in functions with IO effects and the semantics of IO effects are specified in [Effects](01-07-effects.md).

In this chapter, type-checking errors are referred to simply as "errors". A program containing even one error is not executed.

## Specification

### Types

[Provisional] A type is one of the following. "Opaque type" refers to a type whose constructors are not exposed outside its declaring module; it includes `@opaque` `data`/record types, built-in opaque types, and external types, and is not a separate category in the table.

| Type | Form | Examples |
|---|---|---|
| Basic types | Type name | `Integer`, `Integer32`, `UnsignedInteger64`, `Float32`, `String`, `Unit`, `Byte`, `Decimal` |
| Algebraic data types (including records) | Type name and type arguments | `Shape`, `Tree[Integer]`, `Option[String]` |
| Lists and collections | `List[T]`, `Map[K, V]`, `Set[T]`, `Bytes` | `List[Integer]`, `Map[String, Integer]` |
| Built-in opaque types | Type name and type arguments | `IOError` ([Effects](01-07-effects.md)), `Reference[Integer]`, `Lazy[String]` |
| External types | Type name | Types declared with `@external` ([Syntax](01-02-syntax.md#external-function-declarations)) |
| Function types | `function(name: ParamType, ...) -> ReturnType` with optional `uses` | `function(x: Integer) -> Integer`, `function(text: String) -> Unit uses Console.Write` |
| Type parameters | Name declared on a function or type declaration ([Algebraic data types and pattern matching](01-05-data-types.md)) | `T` |
| Application of a type-constructor type parameter (first release) | Type-constructor type parameter and type arguments | `F[A]` ("Higher-kinded types (first release)" below) |

During inference, type variables representing not-yet-determined types appear; type variables never appear in user-written types.

When showing the type of a polymorphic name in this chapter, type parameters are written after `function`, as in `function[T: Show](x: T) -> String`. This is explanatory notation for polymorphic names and cannot be written as a type by users.

[Provisional] Two types are equal under the following conditions:

- Built-in opaque types, external types, and algebraic data types are equal when they have the same type name and all corresponding type arguments and range indices are equal (`Reference[Integer]` and `Reference[String]` are not equal). Differently named types are unequal even if their constructors have the same shape. Record types are treated the same as algebraic data types.
- Function types are equal when they have the same parameter count and all corresponding parameter types, return types, and effect sets are equal. Parameter names at each position must also be equal. Effect sets are order-independent.
- A type parameter is equal only to the same type parameter of the same declaration.
- Applications of type-constructor type parameters `F[A1, ..., An]` are equal when `F` is the same type parameter of the same declaration and all corresponding type arguments are equal.

[Decision] A type alias equals the type obtained by expanding its right-hand side with its type arguments substituted; all aliases are expanded before comparing two types ("Type aliases (first release)" below).

[Decision] Identity between canonical names and aliases of numeric types follows the table in "List of types" in [Basic types semantics](01-04-types-basic.md): `Integer64` and `Integer`, `Float64` and `Float`, `UnsignedInteger8` and `Byte`, and `UnsignedInteger` and `UnsignedInteger64` are respectively the same types, whereas types of different width or signedness are unequal. Default diagnostic display uses `Integer`, `Float`, `Byte`, and the canonical names of the seven additional numeric types. Rationale: To preserve type contracts and existing display even when aliases are used.

[Decision] Types also have a subtyping relation, written ≤, which is used where a value flows into a typed position. Type equality above is unchanged: subtyping does not make types equal.

- A refined type is a subtype of its base type, with the predicate forgotten, and of the same base type carrying a weaker predicate when the stronger predicate implies the weaker one under the facts known at the flow site. Flow in the reverse direction, into a refined type, is accepted only when that implication is proved ("Refinement types" below).
- For the refinement part inside type arguments, conformance follows the variance of each position: covariant positions keep the direction, contravariant positions reverse it, and invariant positions require equality of the whole type argument after alias expansion, including its refinements. The decomposition of a conformance obligation is specified in [Type checker](../02-impl/02-05-typechecker.md#structural-decomposition-of-refinement-obligations).
- For function types, parameter types are compared contravariantly and the return type covariantly, with earlier parameters in scope when later ones are compared. Effect sets are compared by covering: each atom of the source effects must be covered by a single atom of the destination effects. That covering is the effect part of function subtyping and is governed by "Effect subsumption" below; covering alone does not make two function types equal. It applies only at the value-flow sites listed in "Effect subsumption" below, and only to the latent effects of the outermost function type of the flowing value; a function type inside a type argument, a parameter type, or a return type must have an effect set equal to the other side's, not merely covered by it.

### Scoped opaque standard types

[Decision] The standard types `Scope.PathIn` and `Http.RequestIn` are opaque value types. `Scope.PathIn["/data/**"]` carries one path range, and `Http.RequestIn["api.example", 443]` carries one endpoint range consisting of a host and port pair. Range syntax and normalization follow the same rules as [Effects](01-07-effects.md#closed-scope-arguments). Bare types omitting the range carry `Top`. Type arguments, empty scope arguments, and multiple ranges are disallowed.

[Decision] Range indices are invariant: the same standard type with different indices is a distinct type, and implicit conversion by range covering is disallowed. User construction, update, representation patterns, and auto-generated accessors are disallowed. Matching non-`Top` values is restricted to variables or `_`. These types are not equality types.

[Decision] Only the standard types above are recognized as scoped value types. Same-named user types, ordinary `@opaque` `data`/record types, and other opaque types such as `IOError`, `Task`, and `Regex.Pattern` do not receive this recognition. Other named types that contain resources can be indexed only by `Top`. Range parameters are declared with kinds `range R: path`, `range R: host`, or `range R: endpoint`, and `R` can be referenced in type and effect range positions within its scope; they are distinct from type parameters. Rationale: Being opaque and tracking the target range held by a value are separate conditions.

[Decision] `Scope.checkPathIn` and `Http.checkRequestIn` are pure checks validating membership in both the dynamic condition and the static range. Path checks preserve the same path, and request checks preserve the same request record and effective endpoint. When a direct call can establish a known condition, it selects that range; otherwise it requires `Top`. Projections `Scope.pathInValue` and `Http.requestInValue` return the same preserved path or request. Signatures and failure conditions follow [Standard library](../03-interop/03-06-stdlib.md#scope) and [Network modules](../03-interop/03-09-network.md#client).

[Decision] Provenance of a once-stored `Result` from a check and the success value extracted from its `Ok` is tracked locally. Direct projection and widening re-verify the range selected from their argument's provenance. Provenance is not assumed across aliases, re-wrapping, unknown calls, or body entries. Local state is recorded at the start of statements (before the right-hand side of `bind`) and at the start of constant bodies, and direct calls at those positions read that state. State is also recorded at the start of the second and later bindings of `with`, though calls for binding values are not read from that record. Calls without a record — including calls nested in arguments, interpolations, or list elements — are read with no facts. Function parameter types or expected type annotations alone do not grant membership. The contract at the position chosen by the rule must cover that range, and positions choosing `Top` accept only `Top`. Indirect calls, function values, placeholder partial applications, and pipe right-hand sides are not given narrow success types by this rule.

[Decision] Local analysis for mandatory checking has a separate budget from interval-analysis warnings. Provenance analysis for legacy checks (`Scope.checkPathIn`, `Http.checkRequestIn`) and success-value analysis for `Scope.checkPathInAt` each have their own budget with the same cap and do not carry consumption or overflow over to each other; thus the combined operations and retained facts of both analyses on one definition can reach up to the sum of their caps (at worst twice the cap). Rationale: To match the budget structure of the formalized rules in [Core calculus and desugaring](01-12-core-calculus.md) so acceptance matches the formalization. Upon exceeding its budget, that analysis forgets local provenance, and positions whose provenance cannot be established require `Top`; already-recorded non-`Top` ranges and conditions readable from literals or direct `const` references are not turned unknown solely due to budget overflow. Patterns are not guessed from local strings. If the final state of either legacy-provenance or `At` success-value analysis exceeded budget, the rejection reason at `Top` positions is `budgetExceeded` regardless of site or contract shape; all other `Top` rejections (including explicitly typed `Top`) use `unknownSource`.

[Decision] Results or early stops of interval analysis for warnings do not alter acceptance of mandatory checking or type contracts. Callers use declared contracts, and narrow ranges inferred inside a body are not added to public return or effect contracts.

[Decision] `Scope.widenPathIn` and `Http.widenRequestIn` are pure explicit widenings taking source range `R` and target range `S`. `S` is determined uniquely from the return annotation and must cover `R`. Widening returns the same value without changing the request record or effective endpoint. Contracts are not widened automatically without specifying the target return range.

Recognition of these six declarations is restricted to the resolved standard declarations: import aliases resolving to the same declaration are recognized, while same-named user functions are not. Named arguments preserve declared parameter positions and do not alter contracts based on source order.

[Decision] `File.readTextIn`, `readBytesIn`, `writeTextIn`, `appendTextIn`, `writeBytesIn`, and `appendBytesIn` determine range `R` from the type of target argument `path: Scope.PathIn[R]` and give their latent effect `File.Read[R]` or `File.Write[R]` the same `R`. `Http.sendIn` similarly determines its endpoint range from `request: Http.RequestIn[H,P]` and gives its latent effect `Http.Connect[H,P]` the same range. When used as function values, the range is instantiated from the expected input type or later call input-type constraints, defaulting to `Top` if no input-type constraint ever appears; target ranges are not inferred backward from return types. These are effect operations defined in [IO modules](../03-interop/03-07-io-modules.md#file) and [Network modules](../03-interop/03-09-network.md#client), distinct from the local rules of the six legacy declarations above and from `At` checking rules.

[Decision] Handler clause parameters likewise have no local provenance on entry. Even when a clause's index is a narrow range `S`, calling `pathInValue` or `widenPathIn` directly on the caught `Scope.PathIn[S]` is rejected with `unknownSource` even on the right-hand side of `bind`; the same holds for `requestInValue` and `widenRequestIn` on a narrow `Http.RequestIn` caught in an `Http.sendIn` clause. A caught value can be passed directly to a parameter of the same narrow type, but cannot be implicitly converted to a wider invariant parameter. A function requiring projection can be written with bare `Scope.PathIn` or `Http.RequestIn`, making IO using that type have range `Top`. Projection and widening to `Top` are accepted when the clause parameter is `Top`; widening from `Top` to a narrow range is rejected.

[Decision] Narrow-typed values obtained from function parameters or declared return types likewise receive no local provenance from annotations alone. Moving a projection or widening call to the right-hand side of `bind` does not resolve this lack of provenance. Placing projection/widening of a success value checked in the same body at a recorded position is distinct from granting provenance across function or clause boundaries; the former can be accepted at recorded positions, while the latter is not performed under current rules — a current precision limitation of projection and widening (TODO-341 in docs/todo).

[Decision] Instantiation of user range parameters uses ranges obtained from input types first, filling only missing positions from the expected result type. Input ranges are never overwritten when input and expected types conflict. Unconstrained positions are not defaulted to `Top`, nor are ranges chosen solely from effect upper bounds or latent effects of functions inside the result. The instantiated list is checked for kind and admissibility before passing the same list to types, effects, and execution.

[Decision] `Scope.PathBases` is an opaque standard type holding the per-run fixed path bases and secret range list. It takes no scope arguments or type arguments and provides no construction, update, representation patterns, auto-generated accessors, equality, key, `Show`, or `Codec`. Only `Process.pathBases()` issues it, carrying `Process.Environment`; this function is not an effect operation and cannot appear in a `handle` clause.

[Decision] `Scope.checkPathInAt(bases: PathBases, pattern: String, path: String)` is a pure check returning `Result[Scope.PathIn[R], Scope.ScopeError]` whose success type carries path range `R`. `R` is taken from the expected type when a declared type (a binding annotation, return type, parameter type, or an annotation inside a function type) fixes it, including a declared `Top` and a later annotation that reaches the call; otherwise it is taken from a known direct pattern if present, else `Top` for an unknown pattern. A `Top` required only because a projection or widening's source is unknown does not overwrite a known pattern's index; the projection or widening is rejected with `unknownSource`. Statically determined based and `secrets` ranges are preserved. Dynamic patterns and targets are resolved using `bases`, checking membership in both the dynamic condition and static `R`; success is never assumed from the expected type alone. Legacy `checkPath` and `checkPathIn` handle absolute forms only, and a based or `secrets` index on `checkPathIn` is E0520.

[Decision] Where a once-stored `Result` from `At` yields a success value from the same `Result.Ok` that is directly projected or explicitly widened, its provenance is read inside expressions as well as statement positions — including function arguments, constructor arguments, match branches, interpolations, record fields, binary operands, `else if`, `try`, and pipes. At lambda entry, outer provenance is forgotten and only provenance obtained from `At` inside the lambda's own body is used. Unknown values and aliases never receive non-`Top` membership, and widening to a different base is disallowed. Expression-interior positions of legacy checks do not receive this rule.

### Refinement types

[Decision] A refinement type is written `refinement(x: T) where p`, where `T` is any type, `x` is a lowercase binder name for the described value, and `p` is a predicate. A refinement type may appear in any type position: parameter types, return types, type arguments, field types, binding annotations, constant types, the right-hand side of an alias, and nested inside any of these. The one exception is the target type of an `implement` declaration, which cannot have a refinement type (E0479). The binder must not have the same name as a parameter already in scope; such a binder is rejected rather than shadowing the parameter.

[Decision] A refinement type has a long form, whose predicate starts on the line after `where` and is closed with `end refinement`, and a short form, whose predicate starts on the line of `where` and ends at the end of that physical line. Both forms, and the parenthesized form `(refinement(x: T) where p)`, denote the same type. Where a predicate ends and the diagnostics for other forms are specified in "Refinement types" in [Syntax](01-02-syntax.md). Diagnostics and tools display a refinement type as `refinement(x: T) where p`.

[Decision] The predicate may refer to the binder `x` and to value bindings declared before the refined type in the enclosing telescope: earlier parameters of a function type or declaration (a result type may refer to all parameters), and the value arguments of an enclosing type alias after they are substituted into the alias body. In the top-level refinement of a record field only, it may also refer to earlier fields of that record ("Records (first release)" in [Algebraic data types and pattern matching](01-05-data-types.md)). Names of later parameters are not in scope, and the field types of a data constructor cannot refer to sibling fields.

[Decision] A predicate is built from comparisons and logic over terms. A term is one of the following:

- a variable: the binder, an earlier parameter or alias value argument, or, in the position just described, an earlier record field;
- a literal: an integer of any width, a floating-point literal, a decimal literal, a character literal, a string literal, `true` or `false`, or `()`;
- a field projection: a record accessor applied to one term, such as `Span.low(s)`, including chains of projections, and the nine public `Range` projections (`minimum`, `maximum`, `value`, `lengthMinimum`, `lengthMaximum`, `checkedLength`, `lengthValues`, `indexValue`, `indexValues`) read as observations of the corresponding fields, and the five standard tuple projections (`Pair.first`, `Pair.second`, `Triple.first`, `Triple.second`, `Triple.third`) read as the corresponding constructor fields. Matching is by resolved standard binding, not by spelling, so a user function named `first` is an ordinary call. The sort and integer width of a field projection are those of the field's declared type after substituting the type arguments of the receiver's type; for example, `Pair.first(p)` with `p: Pair[Integer8, Integer]` has width `Integer8`;
- a measure (below) applied to one argument;
- integer arithmetic over terms: `+` and `-` (binary and unary), `*` only when one operand is an integer literal, denoting integer scaling, and `div`/`mod` only when the divisor is a closed constant integer expression (integer literals of any width, unary minus, `+`/`-`/`*`, and constant `div`/`mod`, evaluated without overflow to a nonzero integer); a zero, overflowing, or non-constant divisor is E0469. Parentheses do not change a term.

No other expression form is a term. In particular, calls other than measures and field projections, `/`, a product of two variables, `div` or `mod` with a non-constant divisor, constant names, `if`, `match`, lambdas, list and record literals, interpolation, pipes, blocks, and `try` are rejected in a predicate with E0469.

[Decision] A predicate is `true`, `false`, a comparison of two terms, `and`/`or`/`not` combinations of predicates (parentheses allowed), or one of the predicate calls below. A bare Boolean variable is not a predicate; write `b = true`. Comparison chains such as `0 <= v < 10` are not predicates; write the conjunction instead.

- Operand types determine which comparisons are permitted: integer types (including `Byte`), `Character`, `Decimal`, `Float`, and `Float32` permit all six comparisons; `Boolean`, `String`, and `Unit` permit only `=` and `<>`; lists, maps, sets, bytes, records and algebraic data types, scoped target values, function types, and types without a refinement sort (including type parameters) permit none. Both operands must have the same sort; integer operands must have the same width, with an unsuffixed integer literal taking the width of the other operand and required to fit it.
- A *measure* is one of `List.length`, `Bytes.length`, `String.characterCount`, `String.byteLength`, `Map.size`, `Set.size`, and `Character.toInteger`, matched by resolved standard binding. Its single argument must be a variable or a chain of field projections over a variable; a computed argument, including another measure application, is E0470. Every measure has sort `Integer`.
- A generated constructor test of a data type, such as `Shape.isCircle(s)`, is a predicate when its argument has the corresponding data type. Generated constructor tests are produced only for data types declared in user programs; standard-library data types such as `Option` and `Result` have none. Ordinary functions are not predicate calls, even when declared as tests by name; `Option.isSome` and `Option.isNone` are ordinary standard-library functions and cannot be written in a predicate.
- The classification tests of `Float` and `Float32` (`isNaN`, `isFinite`, `isInfinite`, `isPositiveInfinity`, `isNegativeInfinity`, `isPositiveZero`, `isNegativeZero`) are predicates on a value of the matching width.
- `String.charactersIn(text: t, minimum: lo, maximum: hi)` is a predicate only when both bounds are character literals. `Scope.pathMatches(pattern: pat, path: p)` and `Scope.hostMatches(pattern: pat, host: h)` are predicates only when `pat` is a string literal, and for paths an absolute pattern; `p` and `h` have sort `String` or the corresponding scoped target sort.
- `String.matches(text: t, pattern: p)` and `String.isPattern(t)` are predicates when `t` and `p` have sort `String`. `String.matches` holds when the whole of `t` matches the pattern `p`; `String.isPattern` holds when `t` is a valid pattern under the supported dialect and limits. The pattern `p` must be a string literal, a constant expression computed at checking time, a term whose `String.isPattern` is established at the position where the type is written, or a value from the `Result.Ok` branch of `String.parsePattern`. An invalid constant pattern is E0482; any other expression form is E0469.

[Decision] A non-constant pattern term inside a type predicate is accepted only when `String.isPattern` for it is proved from the value context at the position where the type is written—earlier parameters, enclosing type-alias value arguments, earlier record fields, and the left-hand conjunct when the refined type is applied—or, in a body annotation, from the facts at that annotation's position after type inference. This check is performed only by the language implementation: it adds no proof obligation or exchange query, and Lean leaves predicates total by evaluating an unparseable pattern string as `false`. The check only rejects more programs, so it preserves agreement with Lean acceptance. A constant pattern that fails to parse is E0482 at the constant expression with the constant declaration locations attached; a pattern term whose validity cannot be proved is E0482 whose reason is that the pattern value cannot be proved valid.

[Decision] Named argument labels in refinement predicate calls are checked against the declared parameter names of the resolved signature. This covers measures, public `Range`, tuple, and record-field projections, generated constructor tests, `Float`/`Float32` classification tests, `String.charactersIn`, `String.matches`, `String.isPattern`, `Scope.pathMatches`, `Scope.hostMatches`, and multi-argument operator relations. A label that does not name a declared parameter is E0451 at the label span; when exactly one unknown label and one missing declared name remain, the diagnostic proposes replacing the label with the declared name. Correct labels and positional arguments remain accepted. Ordinary calls and aliases use the same unique-rename rule for E0451.

[Decision] In a record declaration, a field's top-level refinement may refer to earlier fields; it becomes part of the whole-record predicate and is checked on construction and on update. Referring to the field itself or a later field is E0343. A refinement nested inside a field's type, such as inside a type argument or a function type, cannot refer to an earlier field (E0480).

[Decision] A flow into a refined position is accepted only when the predicate implied by the known facts at that site (context types, branch and matching facts, precise result types of operators and standard functions) is proved by the decision procedure. Failure to prove it is E0474, reported as specified for refinement diagnostics ([Diagnostics engine](../02-impl/02-10-diagnostics.md#refinement-decision-diagnostics)); exhausting the per-query step budget is E0475 (default 100000 steps under `proof-steps-v1`, selectable by `@proofSteps(n)` and by the settings described in "Decision limits and steps accounting" in [Type checker](../02-impl/02-05-typechecker.md#decision-limits-and-steps-accounting)). Subtyping into and out of refined types follows the rules in "Types" above; the runtime counterpart is "Explicit runtime refinement checking" below.

[Decision] The tuple projections are terms only inside predicates. In a function body, `Pair.first(p)` is an ordinary call whose result carries no fact from the refinement of `p`. To use the relation in a body, take the value apart with a `match` arm; the pattern variables of the arm carry the facts about the fields. When a definition that calls one of the five tuple projections in its body is rejected with E0474, the diagnostic suggests the arm.

```benitoite
type Ordered = refinement(p: Pair[Integer, Integer]) where Pair.first(p) <= Pair.second(p)

function gap(p: Ordered) -> refinement(g: Integer) where 0 <= g
  match p with
    case Pair(a, b) -> return b - a   // accepted: a <= b is known in the arm
  end match
end function

// return Pair.second(p) - Pair.first(p) is E0474: the calls carry no facts
```

### Explicit runtime refinement checking

[Decision] `Refinement.check[T, U](value: T) -> Result[U, Refinement.CheckError]` is a pure function. `U` must be a normal form `refinement(x: T) where p` for some predicate `p` (allowing `U = T` when `p` is true). Range indices of `T` and refinements nested inside the type structure are preserved; an outer check cannot introduce inner refinements or alter range indices. Rationale: To prevent substituting an outer predicate check for inner structural type conformance.

[Decision] `U` is determined from the expected type, reporting E0407 if not uniquely determined; `U` is never inferred from the input alone. `T` is chosen as the base of `U`, and the actual argument is checked for passability to `T` under ordinary subtyping rules (for example, an input with a stronger refinement can be forgotten to the base type). Inadmissible type-argument pairs are E0401.

[Decision] Checking evaluates the outer refinement predicate of `U` closed with the runtime value and captured values, wrapping the same value in `Result.Ok` only if it evaluates to true; if false or unevaluable, it returns `CheckError` preserving the expected type's display in `Result.Error`. Unrefined `U` wraps the value in `Ok`. Runtime checks are not eliminated on the basis of static proofs.

[Decision] Runtime checking, the closed evaluation used inside static decision, and the confirmation of counterexamples with concrete values must all use the one closed predicate evaluation defined in [Core calculus and desugaring](01-12-core-calculus.md#closed-predicate-evaluation-and-capture). An implementation must not maintain a separate evaluator for runtime refinement checks; extending the predicates permitted in "Refinement types" above extends that one evaluation, and the runtime check inherits the extension through it. Rationale: A second evaluator could disagree with static checking on the same predicate, rejecting at runtime what checking proved or accepting what a confirmed counterexample refuted. The processor's correspondence for static checking is specified in "Typing and planning explicit refinement checks" and "Implication decision procedure" in [Type checker](../02-impl/02-05-typechecker.md#typing-and-planning-explicit-refinement-checks), and for runtime checking in "Shared refinement checking" in [Runtime](../02-impl/02-09-runtime.md#shared-refinement-checking).

### Matching and inference of named function types

[Decision] Comparing two function types checks arity and per-position parameter name agreement before applying parameter-type, return-type, and effect rules. Names and declaration order are preserved without alpha-renaming, and are retained across type-parameter substitution, type-alias expansion, and effect subsumption.

[Decision] Regardless of positional vs. named call style or arity, the actual parameter names of a lambda passed to a higher-order call must match the required function type (for example, the inner contract in `List.map(xs: xs, f: lambda(value) return value * 2)` is `value`). Functions with different names are adapted with an explicit lambda such as `lambda(value) return old(value)`. Lambda binding names are not reinterpreted from expected types.

[Decision] Calls to undetermined function values do not synthesize declaration order from call-site label order; contracts are obtained from declarations, lambdas, named type annotations, or same-body constraints. If names and order remain undetermined at the end, E0455 requests a named type annotation. Contracts are never invented for unused lambdas or single-argument positional calls, contract-name variables are not generalized, and contracts of already-checked functions are not retroactively determined from call sites. Ordinary type and effect polymorphism is preserved.

### Function types and effects

[Decision] A function type carries the set of effects that can occur when it is called. Elements of the set are effect names and effect variables. Effect names are built-in effects (`Console.Write`, `File.Read`, and so on; [Effects](01-07-effects.md)) and user-declared effects. `IO.All` bundles `State` and the built-in effects under `Benitoite.IO` and is expanded into that set of effect names before comparing types; network effects and `Assert.Check` are excluded from `IO.All` ([Effects](01-07-effects.md)). A function whose merged effect set from individual `uses` and file-level declarations is empty is pure; in a file without a file-level declaration, a function without `uses` is pure.

[Decision] Effect names are written unqualified (`Log`) inside their declaring module and qualified by module name (`Logging.Log`, `Console.Write`) from other modules. Two effect names are equal when they denote the same declaring module and name, regardless of import alias. Qualified name resolution after `uses` is specified in [Names, scope, and modules](01-03-names-modules.md).

Examples in this chapter writing `uses IO` use shorthand notation; because `IO` is not an effect name, `uses IO` is an error in real scripts ([Effects](01-07-effects.md)). Read them as `uses IO.All` or fine-grained effects with the corresponding `Console`/`File` imports.

[Decision] Effect variables are declared with prefix `effect` in a top-level function's type parameter list, and can also be declared in type class and implementation method type parameter lists ("Type classes (first release)" below).

```text
function map[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E) -> List[U] uses E   // body omitted
function twice[effect E](act: function() -> Unit uses E) -> Unit uses E
  act()
  act()
end function
function logEach[T, effect E](xs: List[T], show: function(value: T) -> String uses E) -> Unit uses Console.Write, E   // body omitted
```

- Effect variables can appear only after `uses`. Writing an effect variable in type position or a type parameter after `uses` is an error.
- At most one effect variable can appear in a single `uses`; using the same effect variable across two function parameters combines their effects via subsumption below.
- Every declared effect variable must appear somewhere in the parameter types.
- Listing the same name twice in one `uses` is an error.
- Effect variables cannot be declared in type parameters of `data` declarations.

[Decision] A file-level effect declaration merges only into the outermost effect row of top-level function declarations directly in the file, leaving function types inside parameters/return types and lambdas unchanged. Merging uses effect identity after expanding type aliases and `IO.All`. Duplicates within either list are errors, while identical effects across lists are deduplicated. Differing failure types conflict as an error, and `NoFail` conditions are derived from the merged signature as a whole ([Effects](01-07-effects.md#file-level-effect-declarations)).

### Expression effects

[Provisional] The set of effects that can occur when evaluating an expression is called the expression's effects, determined as follows:

- The effects of a call `f(a1: e1, ..., an: en)` are the union of the effects of `f`, each argument expression, and the effects of `f`'s function type.
- Evaluating a lambda expression itself has the empty effect set; its body's effects become the lambda's function-type effects.
- The effects of `if`, `match`, blocks, operators, and similar expressions are the union of the effects of their constituent expressions (conditions, targets, all branches, all statements, operands).
- Names and literals have the empty effect set.

Operators themselves have no effects; runtime errors from operators ([Basic types semantics](01-04-types-basic.md)) are not treated as effects.

[Decision] The effects of a top-level function's body must be contained in the set written in its `uses`; any effect not contained is an error.

[Provisional] Inside a function body, a declared effect variable is treated as a distinct element unequal to anything else.

```text
function greet(name: String) -> Unit
  Console.writeLine("Hello, " + name)    // error: greet is pure, but its body produces Console.Write
end function
```

When a lambda carries `uses`, its body's effects must likewise be contained in that set; when a lambda omits `uses`, its body's effects become the lambda's function-type effects directly.

Error reports indicate both the undeclared effect and the call site producing it.

### Effect subsumption

[Decision] An expression of type `function(a1: A1, ..., an: An) -> R uses X` may be used wherever type `function(a1: A1, ..., an: An) -> R uses Y` is expected if every atom of `X` is covered by a single atom in `Y`.

[Decision] Covering for named atoms requires matching names and a single enclosing atom whose range covers the required atom's range; a union of multiple atoms does not cover one atom. Only same-named `Top` covers `Top`, and there is no cross-family covering among hostnames, IPv4, and IPv6. Closed-range covering follows [Effects](01-07-effects.md#closed-scope-arguments). Row atoms and `Fail` error types check membership by structural identity.

[Decision] Type equality and range indices are invariant: covering is never used for function-type equality or matching parameter types, return types, or type arguments, and mutually covering effects with different structures do not make types equal. Rationale: To keep widening of latent effects at value-flow sites distinct from type identity.

[Decision] Subsumption applies at all of the following sites where a value flows into a typed position:

- Each argument of a function call
- Each element of a list literal
- Each branch of `if` and each branch body of `match` (the overall type is a single type accepting every branch via subsumption)
- Type annotations on binding statements (`bind`, `shadow`)
- Return-type annotations on lambdas
- `return` expressions and the return type of the enclosing function declaration or lambda
- The body and every clause body of `handle` (the overall type accepts the body and all clauses via subsumption)
- Arguments to `resume` and the return type of the clause's operation
- Each field expression in record construction and record update

```text
function runAll(actions: List[function() -> Unit uses Console.Write]) -> Unit uses Console.Write   // body omitted

runAll([lambda() Console.writeLine("a"), lambda() ()])   // a pure lambda can also be an element
bind f: function() -> Unit uses Console.Write <- lambda() () end lambda             // subsumption also applies to type annotations
```

- This rule applies only to the outermost function type of an expression, not inside parameter types, return types, or type arguments. For example, passing a variable of type `List[function() -> Unit]` to a parameter of type `List[function() -> Unit uses Console.Write]` is an error.
- Where a function type with an effect variable (`uses E`) is expected, a function with the empty effect set can be used; because `E` inside the body equals nothing else, a `uses Console.Write` function cannot.

[Decision] Single-atom covering is also used when checking bodies of functions, implementation methods, and lambdas against their declared bounds, call latent effects against ambient effects, and `resume` argument effects against clause effects. Structural inclusion is used for handler protected bodies and clauses, `Fail` clauses, purity requirements, and inferring latent effects of partial-application lambdas; file-level declaration merging and `main`/test effect bounds preserve existing structural rules. Rationale: To preserve handler-removed and inferred atoms structurally while distinguishing sites that widen computation upper bounds.

### Instantiating effect variables

[Provisional] Each time a function with effect variables is called or used as a value, each effect variable is replaced with an effect set inferred to satisfy argument types and effect subsumption.

```text
bind ys <- map(xs: xs, f: lambda(value) return value + 1 end lambda)                 // E is the empty set; this call is pure
bind zs <- map(xs: xs, f: lambda(value) return File.readText(value) end lambda)      // E is {File.Read}; the call reads files
```

Replacing `E` with `{File.Read}` in `uses Console.Write, E` yields `{Console.Write, File.Read}`. When inference does not uniquely determine the set, the smallest set satisfying the constraints is chosen.

### Polymorphism

[Decision] The following are polymorphic names:

- Top-level functions (type parameters and effect variables declared in their signatures)
- Data constructors (type parameters of their owning type)
- Prelude functions

[Provisional] The following are also polymorphic names; polymorphic names are limited to this paragraph and the preceding paragraph:

- Type class methods ("Type classes (first release)" below)
- Record construction (`T(...)`) and field accessor functions (`Box.value`), with the record's type parameters ("Records (first release)" in [Algebraic data types and pattern matching](01-05-data-types.md))
- Effect operations, with the type parameters declared on the operation ("Typing effect declarations and handlers (first release)" below)

Each use of a polymorphic name instantiates its type parameters with types and its effect variables with effect sets; replacements are inferred, with no syntax for users to supply them explicitly.

[Decision] Local bindings (binding statements `bind`/`shadow`, function and lambda parameters, pattern variables) are not polymorphic; a local binding has the same type at every use. Rationale: Top-level functions declare type parameters in their signatures, so polymorphic functions can be written without polymorphic local bindings; keeping local bindings monomorphic simplifies inference and diagnostics and avoids the problem of binding mutable cells to polymorphic names ("Mutable state (first release)" below).

```text
function example() -> Unit
  bind id <- lambda(x) return x end lambda
  bind a <- id(1)
  bind b <- id("one")      // error: id's type is fixed to function(x: Integer) -> Integer
end function
```

Inside a function body, a declared type parameter is treated as a distinct type unequal to any other; a value of type parameter `T` cannot be used as another type.

### Type inference and type annotations

[Decision] Top-level function declarations write all parameter types, the return type, and effects.

[Provisional] Type checking first determines the types of all top-level functions, data constructors, and constants from declarations, then checks each function body independently; checking one body does not affect another. Types inside function bodies are determined by Hindley–Milner type inference (inference by unification).

[Provisional] Inside function bodies, the following type annotations can be written and must equal the inferred type (except that binding-statement type annotations and lambda return-type annotations allow effect subsumption; "Effect subsumption" above):

- `T` in `bind x: T <- e` and `shadow x: T <- e`
- Parameter types, return type, and `uses` on lambdas

Type annotations can reference type parameters and effect variables declared by the enclosing function, but cannot introduce new type parameters.

[Provisional] The following are errors:

- Using two types that do not satisfy type equality where equality is required.
- Requiring a type variable to equal a type containing itself (such as `lambda(f) f(f) end lambda`).
- Calling a function with a different number of arguments than its function type's parameter count.

[Provisional] Type variables still undetermined when checking a function body finishes are allowed if they carry no constraints below and are not the target type of `try` ([Error handling](01-09-errors.md)), as such variables do not affect value semantics (such as the element type of an empty list `[]`).

### Constant types (first release)

[Decision] The type of a top-level constant is the type written in its declaration, and its constant expression's type must equal that declared type. Constants are not polymorphic and have no type parameters; parameterized types must be written concretely (as in `const empty: List[Integer] = []`).

- Constant expressions have no effects; allowed expression forms are specified in "Constants (first release)" in [Syntax](01-02-syntax.md).
- If evaluating a constant expression hits a runtime error condition (exceeding `Integer` range, division by zero, and so on; [Basic types semantics](01-04-types-basic.md)), it is a type error identifying the condition and the failing subexpression.
- Duplicate keys in a constant expression's `Map.fromList` or duplicate elements in `Set.fromList` are type errors pointing to the duplicate key.

[Decision] Direct calls to standard binding `Regex.compile` in function bodies additionally check statically known constant arguments (including through import aliases). Local function values, partial applications, placeholders, higher-order calls, pipes, and user wrappers are excluded; local `bind` propagation and arbitrary pure function execution are not performed. Invalid regex syntax is E0457, and hitting the same compile-time resource limits as runtime compilation is E0458. Bodies with type or name errors are not additionally evaluated. The primary span is the whole argument; secondary spans for `const` prioritize declarations directly referenced by the argument plus the chain origin up to 8 entries, noting omitted declarations as `N other constant declarations omitted`.

[Decision] Direct calls to `Scope.checkHost`, `Scope.checkPath`, `Scope.checkEndpoint`, `Scope.checkPathIn`, and `Http.checkRequestIn` undergo the same additional checking on patterns, paths, hosts, and ports known from literals or direct `const` references. `Http.checkRequestIn` checks the host pattern and port bounds while leaving URL parsing inside the request to runtime. Projections `Scope.pathInValue` and `Http.requestInValue` have no such condition inputs and are not subject to this check. Malformed known patterns are E0459, malformed targets E0460, malformed endpoints/ports E0461, and membership failures E0462. For `Endpoint`, host and port membership are checked independently when their inputs are known, preserving priority order: format → endpoint → port → host membership → port membership. Only defects that would yield `Error` for every possible value of unknown arguments are rejected. Membership conditions and targets follow [Standard library](../03-interop/03-06-stdlib.md#scope). Primary spans point to the invalid argument, membership errors attach the condition as secondary span, and inverted port bounds put `maximumPort` as primary and `minimumPort` as secondary. Related `const` origins follow the same 8-entry limit and omission note.

Checked types in `Scope` express conformance to the condition stored inside the value; the type name alone does not guarantee membership in a particular condition, operation permission, identity of external resources, or IO success.

[Decision] `checkInteger` in [Range](../03-interop/03-06-stdlib.md#range) is excluded from additional rejection of constant arguments: inverted bounds and out-of-range values return `Result.Error` in ordinary calls. `CheckedInteger` expresses membership in the closed interval stored in the value, and the type name alone fixes no specific endpoints. Callers requiring a specific interval verify the endpoints or re-check the extracted integer. No static range narrowing, implicit conversion to `Integer`, or arithmetic check elimination is performed.

Additional checking shares a 64 MiB fetch budget per type-checking pass. Regex compilation has provisional limits of 1 MiB per pattern, 8 MiB total source length, and 256 distinct patterns per check pass, reusing results for identical inputs. Inputs exceeding these budgets or unknown inputs are left to runtime checking without additional rejection. Even after acceptance, `Result` return types, effects, and runtime checks are preserved. Rationale: To avoid treating unobtainable values as invalid and report only certainly failing constants before execution while keeping ordinary call contracts intact.

### Type aliases (first release)

[Decision] For a type alias `type A[P1, ..., Pn] = T`, `A[U1, ..., Un]` denotes `T` with each `Pi` replaced by `Ui`. The following are errors:

- An alias referencing itself directly or through other aliases (declare recursive types with algebraic data types).
- An alias leaving an ordinary type parameter unused on the right-hand side (unused range parameters are not errors).
- Failing to supply one argument for each parameter of an alias; parameterized aliases cannot be written without type arguments (cannot be used as type constructors).

[Decision] For an alias declaring one or more parameters inside square brackets that are all range parameters with no value parameters, elements parsed as candidate scope arguments are grouped in declared range-parameter order, counting each group as one scope argument: closed `path` and `host` take one element, closed `endpoint` takes two elements (host and port), and a range variable takes one element regardless of kind. For example, for `type Api[range P: path, range E: endpoint] = ...`, `Api["/data/**", "api.example.com", 443]` gives the first element to `P` and the next two to `E`; counting works the same even for a single range parameter. Missing or extra elements are E0520. Rationale: So the host and port specifying one `endpoint` are not misinterpreted as arguments to separate parameters.

For example, for an alias `Pair` with two `path` parameters, `Pair["/a", "/b"]` starts with a closed element and `Pair[P, "/b"]` mixes a name and a closed element; both are counted by this rule. `Pair[P, P]` with only names parses as ordinary type arguments and resolves `P` as a range variable in range-parameter position. If all given names resolve in their positions but too few are supplied (`Pair[P]`), it is E0410. Any extra name with no corresponding position is resolved as an ordinary type name, so a range variable (`Pair[P, P, P]`'s third `P`) produces name-kind error E0304, while a resolvable type name produces arity error E0410.

Aliases that include value parameters do not group bracket elements by this rule.

[Decision] On an alias having both type parameters and range parameters, scope arguments can be written only as names of range variables in scope at the use site.

[Decision] On an alias having both type parameters and range parameters, closed scope arguments cannot compensate for missing type arguments: for `type Mixed[T, range E: endpoint] = ...`, `Mixed["api.example.com", 443]` supplies one endpoint in two elements but omits `T`, and is rejected before expansion with E0410 pointing to that application.

[Decision] If replacing range variables with scope arguments during alias expansion produces identical effect atoms in a function type's effects, they are deduplicated into one (atom equality follows [Effects](01-07-effects.md#closed-scope-arguments)). Method-signature matching against implementations also compares the post-substitution sets.

[Provisional] Diagnostics display types as written in source (including aliases), adding the expanded type when it differs from what was written.

### Types of expressions and statements

[Provisional] The types of expressions and statements are determined as follows (basic-type operator types are in the next section):

| Expression / statement | Type |
|---|---|
| Integer literal | `Integer` if unsuffixed; the width-specific type from [Lexical structure](01-01-lexical.md) if suffixed |
| Floating-point literal | `Float` if unsuffixed or `f64`; `Float32` if `f32` |
| String literal | `String` |
| Character literal | `Character` |
| `true`, `false` | `Boolean` |
| `()` | `Unit` |
| List literal `[e1, ..., en]` | `List[T]`, where each element's type equals `T` or is accepted by subsumption; for spread `..e`, `e`'s type equals `List[T]` or is accepted by subsumption |
| Function call | Return type of the function type; each argument's type equals its parameter type or is accepted by subsumption |
| Lambda | Function type formed from parameter types and return type; the return type is one type accepting every `return` expression in the body via subsumption, and equals `Unit` if the end of the body is reachable ("Terminating statements" below) |
| `return e` | Any type (expected at that position); `e`'s type equals the enclosing function declaration or lambda's return type or is accepted by subsumption |
| `try e`, `try e or return`, `try e or die(message)` | Specified in [Error handling](01-09-errors.md); `die`'s explanation is optional, imposes no constraint on enclosing return type, and carries `Process.Exit` |
| `if c then ... else ... end if` | A single type accepting both branches via subsumption; `c` is `Boolean` |
| `if` without `else` | `Unit`; branch type is `Unit` |
| `match` | A single type accepting all branch bodies via subsumption ([Algebraic data types and pattern matching](01-05-data-types.md)) |
| Block | Type of the last statement if it is an expression; otherwise `Unit` |
| Expression statement (non-final expression) | Must have type `Unit` ([Syntax](01-02-syntax.md)) |
| Body block of function declaration or lambda | Must have type `Unit`; if the final statement is a terminating statement such as `return e`, its type is arbitrary and satisfies this |
| `a and b`, `a or b`, `not a` | `Boolean`; operands are `Boolean` |

Pipes and partial-application placeholders are typed as their expanded expressions per [Syntax](01-02-syntax.md).

### Terminating statements

[Provisional] For `return` checking, "terminating" statements and blocks are defined as follows:

- `return e` terminates.
- A block terminates if any of its statements terminates.
- An `if` with `else` terminates if all of its branch blocks terminate.
- A `match` terminates if all of its branch bodies terminate.
- A `with` terminates if its block terminates.
- A block expression `block ... end block` terminates if its inner block terminates.
- Other expressions and binding statements are not considered terminating; function calls are not considered terminating even if the callee does not return (such as a process-exiting function).

[Provisional] The following are errors:

- A function declaration with a non-`Unit` return type whose body block does not terminate; the diagnostic indicates a path reaching the end of the body and where to add `return`.
- Placing a statement after a terminating statement in the same block (the subsequent statements are never executed), including inside `handle` bodies and clauses; the diagnostic reports once per block pointing to the first statement after the terminating statement. Rationale: Subsequent statements are never executed for the same single cause, so reporting each statement separately would produce redundant dependent errors.

When a lambda without a return-type annotation has a non-terminating body block, its return type is equated with `Unit`, making any non-`Unit` `return` expression in its body a type error.

```text
function sign(x: Integer) -> Integer
  if x < 0 then
    return -1
  end if
  if x = 0 then return 0 else return 1 end if   // both branches terminate, so the body terminates
end function

function bad(x: Integer) -> Integer
  if x < 0 then
    return -1
  end if                                           // error: reaches the end of the body when x >= 0
end function
```

### Operator typing

[Decision] Operands of arithmetic and ordering comparison operators must belong to the fixed set of types for each operator; operators are not moved to type classes ("Type classes (first release)" below).

In the table below, "arithmetic integer types" refers to the seven types `Integer`, `Integer8`, `Integer16`, `Integer32`, `UnsignedInteger16`, `UnsignedInteger32`, and `UnsignedInteger64` (excluding `Byte`), and "signed integer types" refers to the first four of these.

| Operator | Type | Allowed operand type set |
|---|---|---|
| `+` | `(T, T) -> T` | Arithmetic integer types, `Float`, `Float32`, `String`, `Decimal` |
| `-`, `*` | `(T, T) -> T` | Arithmetic integer types, `Float`, `Float32`, `Decimal` |
| `/` | `(T, T) -> T` | `Float`, `Float32`, `Decimal` |
| Unary `-` | `(T) -> T` | Signed integer types, `Float`, `Float32`, `Decimal` |
| `div`, `mod` | `(T, T) -> T` | Arithmetic integer types |
| `<`, `<=`, `>`, `>=` | `(T, T) -> Boolean` | Arithmetic integer types, `Float`, `Float32`, `String`, `Character`, `Byte`, `Decimal` |
| `=`, `<>` | `(T, T) -> Boolean` | Equality types (next section) |

Both operands must have equal types after alias expansion. Numbers of different widths or signedness are never implicitly converted, nor does context change the type of an unsuffixed literal. `Byte` arithmetic and unsigned unary `-` are type errors even on zero. Operator semantics for each resolved type are specified in [Basic types semantics](01-04-types-basic.md). Integer `div` and `mod` expressions additionally carry the precise result relation `result = intDiv(a, b)` or `result = intMod(a, b)` in the refinement layer (01-12 "Refinement logic and its soundness"; 02-05 "Determining refinement layers"), so ordinary division and remainder computations can discharge predicates about the same computation, while refinement predicates may write `div` and `mod` only with a closed constant divisor as stated in "Refinement types".

[Provisional] When an operand's type is still a type variable, it carries a constraint requiring it to belong to the set, handled as follows:

- When a constrained type variable is unified with a concrete type, it is an error if that type is not in the set.
- When two constrained type variables are unified, the resulting constraint is the intersection of their sets; an empty intersection is an error.
- Unifying a constrained type variable with a type parameter is an error; arithmetic and ordering operators cannot be used on user function type parameters.
- If a constrained type variable has not resolved to a concrete type by the end of checking the function body, it is an error suggesting a type annotation.

```text
function f() -> Unit
  bind add <- lambda(a, b) return a + b end lambda      // error: parameter types of add are undetermined; add type annotations
end function

function g() -> Integer
  bind add <- lambda(a, b) return a + b end lambda
  return add(a: 1, b: 2)                          // valid: a and b are determined to be Integer
end function
```

Users cannot write these constraints in type annotations.

[Decision] Expression `e` in string interpolation `${e}` must have one of the types `String`, any numeric width, `Character`, `Boolean`, or `Decimal`. When `e`'s type is a type variable, it carries a constraint requiring membership in this set under the same rules as operator constraints. Any other type is an error suggesting a string-conversion function. The overall type of string interpolation is `String`.

[Decision] Formatted interpolation `${e:spec}` checks `e` against a closed set of types selected by the format specification, evaluated after expanding type aliases:

| Format specification | Accepted types |
|---|---|
| Omitted kind (width/alignment only) | The same 14 basic types as unformatted interpolation |
| `d`, `b`, `o`, `x`, `X` | `Integer8`, `Integer16`, `Integer32`, `Integer`, `Byte`, `UnsignedInteger16`, `UnsignedInteger32`, `UnsignedInteger64` |
| `f` (including omitted precision) | `Float`, `Float32`, `Decimal` |
| `s` | `String` |
| `c` | `Character` |

Sign `+` and zero-padding are further restricted to the eight integer types or `Float`, `Float32`, `Decimal`. `b` cannot be used with `Boolean`. `Unit`, collections, user types, and ordinary type parameters cannot be used in formatted interpolation, and user-defined `Show` instances do not change the set. No implicit numeric conversions occur. Remaining an unresolved type variable at the end of the body is E0407, incompatibility with a concrete type is E0468, and unformatted incompatibility remains E0422. The overall type of interpolation is `String`, and its effects are the union of each expression's effects.

[Decision] Compatibility between format specification and type is checked before execution. Valid specifications follow the same formatting rules in constant expressions and runtime interpolation. Rationale: To report type–format mismatches statically and format using verified specifications.

### Function-local builders

[Decision] Explicitly importing `Benitoite.StringBuilder`, `Benitoite.ListBuilder`, or `Benitoite.BytesBuilder` enables second-class builder values and their dedicated operations. A second-class value cannot be stored in ordinary variables, returned from functions, or captured in lambdas or `lazy`. Builder kind names are not ordinary types and can be written only in dedicated annotated `bind` statements; they cannot be returned, passed as arguments, stored, compared, or interpolated as ordinary values. Unannotated `new` or obtaining a builder from an ordinary expression is E0463, and use as an ordinary type or value is E0464.

| Dedicated direct operation | Result | Contract |
|---|---|---|
| `StringBuilder.new()` | Fresh local builder | Restricted to `bind b: StringBuilder <- StringBuilder.new()`; initially empty string |
| `StringBuilder.append(builder: b, text: text)` | `Unit` | Appends `String` `text` |
| `StringBuilder.appendAll(builder: b, texts: texts)` | `Unit` | Appends elements of `List[String]` `texts` in order with no separator |
| `StringBuilder.copy(b)` | `String` | Extracts current immutable value |
| `StringBuilder.byteLength(b)` | `Integer` | Returns UTF-8 byte length of current contents |

`ListBuilder` is declared with `bind b: ListBuilder[T] <- ListBuilder.new()` (with ordinary type `T` written explicitly), and `BytesBuilder` with `bind b: BytesBuilder <- BytesBuilder.new()`. Operation and target kind must match.

| Dedicated direct operation | `ListBuilder[T]` | `BytesBuilder` |
|---|---|---|
| `new()` | Empty `List[T]` | Empty `Bytes` |
| `append(builder: b, value: value)` | Appends `value` of type `T`, returns `Unit` | Appends `value` of type `Byte`, returns `Unit` |
| `appendAll(builder: b, ...)` | Appends `values: List[T]` in order | Appends `bytes: Bytes` in order |
| `copy(b)` | Current immutable `List[T]` | Current immutable `Bytes` |
| `length(b)` | Element count `Integer` | Byte length `Integer` |

Dedicated declarations and operations themselves add no effects; effects of ordinary arguments are preserved, and types, arities, and labels follow existing rules. The tables describe dedicated operation contracts, not ordinary function types taking builders as parameters. Treating an operation as a function value, partial application, placeholders, and pipes are E0466; writing a builder kind name in ordinary type annotations, type arguments, `data` fields, or `Fail` arguments is also E0464.

[Decision] `lambda`, `lazy`, partial application, and `handle` clauses are checked under a fresh local builder context; referencing an outer builder is E0465 with secondary spans pointing to the declaration and capture boundary. For ordinary partial application, both the callee expression and fixed arguments lie inside this boundary. Values bound beforehand via `copy` or length operations are ordinary values and can be captured. `if`, `match`, `handle` bodies, and ordinary call arguments inherit the same local context. `try`'s `die` explanation and `match` guards share the same local context and allow dedicated operations if ordinary arguments are pure; appends in a failing guard are not rolled back.

[Decision] `append` and `appendAll` evaluate ordinary arguments once each in source order, then append to current contents. If appending would exceed the size limit or buffer reservation fails, contents are left unchanged. Copied values do not change on later appends: `String` and `Bytes` physically copy into immutable output, and `List` builds an ordinary persistent list (sharing of ordinary elements is allowed; mutating a cell inside `List[Reference[T]]` later remains visible through the copied `List`). Ordinary `Reference` and release `State` are preserved, and explicit `uses State` continues to be accepted as an effect upper bound and kept in function contracts; no `finish` operation is added. Rationale: To restrict mutable builder contents to dedicated local contexts while treating extracted immutable values as ordinary values.

```text
import Benitoite.StringBuilder

function main() -> Unit uses State
  bind b: StringBuilder <- StringBuilder.new()
  StringBuilder.append(builder: b, text: "a")
  bind before <- StringBuilder.copy(b)
  StringBuilder.appendAll(builder: b, texts: ["b", "c"])
  bind after <- StringBuilder.copy(b)
end function
```

### Equality types

[Decision] `@opaque` `data` and record types remain ordinary nominal types retaining their internal constructor and field types. Equality and key-type eligibility follow existing rules on internal structure regardless of external visibility. Exhaustiveness checking likewise uses all constructors and does not treat inaccessible external constructors as an empty type; external matches can cover with a variable or `_`.

[Decision] Operands of `=` and `<>` must have an equality type. A type is an equality type if it contains no function type, no built-in opaque type lacking equality, and no external type.

[Decision] Built-in opaque types such as `IOError` and external types have no defined value equality. Opacity itself does not forbid equality, and `@opaque` `data`/record types follow internal-structure rules. Comparing `Result[String, IOError]` or similar with `=` or `<>` is an error. Rationale: Value equality is not defined for the excluded built-in and external types.

[Provisional] `Reference`, `Lazy`, `Task` ([Concurrency](01-11-concurrency.md)), `NetworkError` ([Error handling](01-09-errors.md)), and resource types ([Resource management](01-10-resources.md)) are also built-in opaque types lacking equality, so any type containing them is not an equality type. Standard library built-in opaque types (`Regex.Pattern`, `Regex.Match`, `Random.Generator`; [Standard library](../03-interop/03-06-stdlib.md)) are treated identically under these rules.

[Provisional] Whether a type contains a function type, a built-in opaque type lacking equality, or an external type is determined as follows:

- Basic types do not contain them.
- Function types, built-in opaque types lacking equality, and external types contain them.
- `List[T]` and `Set[T]` contain them if `T` does; `Map[K, V]` contains them if `K` or `V` does; `Bytes` does not.
- An algebraic data type `D[A1, ..., An]` is judged from the summary of `D`'s declaration below, consisting of whether `D` contains them unconditionally and the set of type parameters on which containment depends: `D[A1, ..., An]` contains them if `D` does unconditionally or if `Ai` does for some dependent parameter `αi`. Records are treated as single-constructor algebraic data types whose constructor arguments are the field types.
- Type parameters inside a function body are treated as equality types if constrained by built-in constraint `equality` or `key` ("Built-in constraints (first release)" below), and as non-equality types otherwise.

[Decision] Summaries of all algebraic data type declarations are computed simultaneously as follows:

1. Initialize every declaration with "contains unconditionally" = false and dependent parameter set = empty.
2. For each declaration `D` and each constructor argument type `τ`, compute `τ`'s containment condition — either "unconditional" or a set of `D`'s type parameters (meaning `D` contains them if any argument substituted for those parameters does): basic types and `Bytes` yield empty set; function types, built-in opaque types lacking equality, and external types yield "unconditional"; `D`'s parameter `αi` yields `{αi}`; `List[τ']` and `Set[τ']` yield `τ'`'s condition; `Map[κ, τ']` yields the union of `κ`'s and `τ'`'s conditions; `E[τ1, ..., τm]` yields "unconditional" if `E`'s current summary is unconditional, otherwise the union of `τj`'s conditions over `E`'s dependent parameters `βj`. Combine the conditions of all constructor argument types of `D` as `D`'s new summary.
3. Repeat step 2 until no declaration's summary changes.

Because summaries move only monotonically from false to true and sets only grow, and declarations and type parameters are finite, this procedure always terminates — even for non-regular recursive types such as `Nest[List[T]]` without expanding concrete types.

When an operand's type is still a type variable, it carries an "is an equality type" constraint handled like operator constraints: unifying with `List[T]` or `Set[T]` transfers the constraint to `T`; with `Map[K, V]` transfers it to `K` and `V`; with `Bytes` satisfies it; with `D[A1, ..., An]` fails if `D` is unconditional, otherwise transfers it to each `Ai` corresponding to a dependent `αi`.

[Provisional] `=` on algebraic data types is `true` when constructors match and all corresponding arguments compare equal with `=`; on lists when lengths match and all corresponding elements compare equal; on sets when element sets match; on maps when key sets match and corresponding values compare equal; on `Bytes` when lengths and all bytes match. Comparisons of `Float` and `Float32` components follow IEEE 754 (`Option.Some(0.0 / 0.0) = Option.Some(0.0 / 0.0)` is `false`). `a <> b` is the negation of `a = b`.

[Decision] Inside refinement checking only, data values are also related by equality of their observable fields: constructors must match and every field that a predicate can observe must be equal recursively, while unobserved fields (functions, references, lazies, and values without a sort) are not compared. This internal relation is weaker than `=`: two values differing only in unobserved fields are related by it but are not `=`-equal. Users cannot write this relation in a refinement predicate, and `Refinement.check` never evaluates it, because it cannot appear in a user-written predicate (01-12 "Closed predicate evaluation and capture"). No predicate can read the unobserved fields, so deriving facts from this relation does not change the meaning of runtime `=` or of any user predicate. Diagnostics display a fact of this relation as "`x` and `y` have equal observable fields" (02-10 "Refinement decision diagnostics").

Ordering comparison operators cannot be used on algebraic data types, lists, maps, sets, or `Bytes`.

### Key types (first release)

[Decision] Map keys and set elements must have a key type. A key type is an equality type containing neither `Float` nor `Float32`.

- Whether a type contains `Float` or `Float32` is computed by the same summary procedure as in the preceding section, with `Float` and `Float32` as the unconditional types.
- Key-type constraints appear on standard library functions for `Map` and `Set`, and users can write the built-in constraint `key` on function types (next section). Type variables carry an "is a key type" constraint handled like equality constraints.
- Diagnostics when using a type containing `Float` or `Float32` as a key suggest converting to `Integer` or `String` first, because NaN is not equal to itself under `=`.
- A total order (key order) is defined on values of key types and determines iteration/storage order of maps and sets ([Standard library](../03-interop/03-06-stdlib.md)); key order is not used by comparison operators.

### Built-in constraints (first release)

[Decision] Users can attach built-in constraints `equality` (is an equality type) and `key` (is a key type) to function type parameters (`[T: equality]`, `[K: key]`). Syntax is specified in "Type classes (first release)" in [Syntax](01-02-syntax.md).

```text
function countBy[T, K: key](xs: List[T], keyOf: function(value: T) -> K) -> Map[K, Integer]
  return List.fold(xs: xs, initial: Map.empty(), f: lambda(acc, value)
    bind k <- keyOf(value)
    return Map.set(m: acc, k: k, value: Option.unwrapOr(o: Map.get(m: acc, k: k), fallback: 0) + 1)
  end lambda)
end function
```

- Satisfaction of built-in constraints is determined by "Equality types" and "Key types (first release)" above; `implement` is neither needed nor allowed. Every type satisfying `key` also satisfies `equality`.
- Inside the function body, a parameter with `equality` can be used with `=` and `<>`, and a parameter with `key` can be used as a `Map` key or `Set` element.
- Calling a constrained function generates "is an equality type" / "is a key type" constraints on the type arguments, solved by the rules above. If a type argument is a constrained type parameter, it must declare the same or a stronger constraint (`key` satisfies `equality`); otherwise it is an error suggesting adding the constraint.
- Built-in constraints can appear on type parameters of functions, implementations, methods, and effect operations; they cannot appear on type declarations, type-constructor type parameters (`F[_]`), or superclasses.
- Built-in constraints are used only during type checking and pass no runtime dictionaries ([Core calculus and desugaring](01-12-core-calculus.md)).

### Types of standard library functions

[Provisional] Standard library functions have polymorphic types and may have effect variables, and their type parameters may carry built-in constraints, type class constraints, or may have constraints requiring membership in an operator type set above. Operator type-set constraints appear only in standard library function types and cannot be written by users; standard library source writes the ordering-operator set constraint as `[T: ordered]`, which is an error in user source. Types of standard library functions are specified in [Standard library](../03-interop/03-06-stdlib.md).

### Type classes (first release)

[Decision] Type classes are declared with `trait` and implemented for types with `implement`. Methods are called qualified by type class name, selecting the implementation from argument types. Type class constraints are written `[T: Show]` on function type parameters. Syntax is specified in "Type classes (first release)" in [Syntax](01-02-syntax.md).

```text
trait Show[T]
  function show(x: T) -> String
end trait

implement Show[Person]
  function show(x: Person) -> String return "Person(${Person.name(x)})" end function
end implement

implement[T: Show] Show[Option[T]]
  function show(x: Option[T]) -> String
    return match x with
      case Option.Some(v) -> "Some(${Show.show(v)})"
      case Option.None -> "None"
    end match
  end function
end implement

function describeAll[T: Show](xs: List[T]) -> String
  return List.map(xs: xs, f: lambda(value) return Show.show(value)) |> String.join(xs: _, separator: ", ")
end function
```

`Show` in this example is a user-declared type class, distinct from the standard type class `Trait.Show` ("Standard type classes (first release)" below).

[Decision] A type class parameter can be a value type parameter (`T`) or a type-constructor type parameter (`F[_]`). Higher-kinded type classes (`Functor`, `Monad`, and so on) are not placed in the prelude; standard type classes live in `Benitoite.Trait`, which requires `import`. `Functor` below is a user-declared type class:

```text
trait Functor[F[_]]
  function map[A, B, effect E](x: F[A], f: function(value: A) -> B uses E) -> F[B] uses E
end trait

implement Functor[Option]
  function map[A, B, effect E](x: Option[A], f: function(value: A) -> B uses E) -> Option[B] uses E
    return Option.map(o: x, f: f)
  end function
end implement
```

#### Higher-kinded types (first release)

[Provisional] A type-constructor type parameter (`F[_]`, `F[_, _]`, and so on) denotes a type constructor taking as many type arguments as there are `_` placeholders ("Type classes (first release)" in [Syntax](01-02-syntax.md)); supporting such parameters is called higher-kinded types. Type-constructor type parameters can be declared only on type class parameters and function type parameters ([Algebraic data types and pattern matching](01-05-data-types.md)), governed by the following rules:

- Type positions are divided into value-type positions and type-constructor positions (arguments to a higher-kinded type class such as `Option` in `implement Functor[Option]` or `F` in `[F: Functor]`; all other positions are value-type positions).
- In value-type positions, a type constructor must be given all its type arguments (`F[A]`, `Option[Integer]`). In type-constructor positions, write the name without type arguments, and its arity must match the type-constructor parameter (`implement Show[Option]`, `implement Functor[Integer]`, and `implement Functor[Result]` are errors).
- During inference, unifying `F[A]` (`F` a type-constructor type variable) with `D[B1, ..., Bn]` succeeds only when `D`'s arity matches `F`, setting `F = D` and unifying corresponding type arguments. Because there is no partial type application, `F[A]` cannot unify with `Result[Integer, String]` and is an error.

Bare `Result` or two-parameter user type constructors with the success type first can be passed to `F[_, _]`. The standard type classes varying the first type of `F[A, X]` while keeping `X` fixed are `Trait.Functor2`, `Trait.Applicative2`, and `Trait.Monad2`. Fully applied transparent aliases expand to their underlying types; bare aliases cannot be passed as type constructors.

[Provisional] Type class declarations obey the following rules:

- A type class has one parameter and one or more method declarations (bodyless function declarations).
- [Decision] Giving two methods in the same type class the same name is an error even if their types differ; methods of different type classes live in separate type class modules and may share names.
- [Decision] Every method must mention the type class's parameter in at least one parameter type or its return type (zero-argument methods such as `function empty() -> T` are allowed); a method not mentioning it anywhere is an error. Implementation selection is determined by types at the call site — for return-type-only methods, from the expected type (type annotation or target parameter type).
- Methods may have their own type parameters, effect variables, type class constraints, and built-in constraints.
- Type classes have no default method implementations.

[Decision] Type classes can have superclasses: `trait Monoid[T: Semigroup]` declares `Monoid` with superclass `Semigroup`, subject to:

- If `S` is a superclass of `C`, a constraint `C` on `T` implies `S` on `T` (inside `[T: Monoid]`, `Semigroup.combine` can be used on `T`), transitively through superclasses of superclasses.
- Writing `implement C[X]` requires `S[X]` to be solvable from the implementation's parameter constraints (missing an `S` implementation for `X` is an error).
- Cyclic superclass relationships (`trait A[T: B]` and `trait B[T: A]`) are errors.
- Superclasses are subject to the visibility-level rules in "Visibility (first release)" in [Names, scope, and modules](01-03-names-modules.md).
- Superclasses of higher-kinded type classes must be higher-kinded type classes (`trait Monad[F[_]: Applicative]`), and superclasses of value-kinded type classes must be value-kinded.
- Type class names share the uppercase namespace with types, modules, and effects and serve as modules containing their methods (`Show.show` has type `function[T: Show](x: T) -> String`).

[Provisional] Type class implementations obey the following rules:

- `implement` must define every method of the type class exactly once and cannot define undeclared methods.
- Each method's type must equal the type class declaration's method type with the target type substituted, except that the effects declared by an implementation method may be a structural subset of the declaration's effects; checking the implementation method body against its declared effects uses single-atom covering subsumption.
- Target types are restricted to a type constructor applied to distinct type parameters or a parameterless type (or, for higher-kinded type classes, a type constructor name of matching arity such as `Option`).
- Implementation type parameters are declared right after `implement` with optional constraints (`implement[T: Show] Show[Option[T]]`), and every declared parameter must appear in the target type (`implement[T, U] Show[Option[T]]` is an error).
- Function types cannot be implementation targets.
- An implementation can instead declare exactly one range parameter and no type parameters, and use it as the range of a standard type with a range index: `implement[range R: path] Keep[Scope.PathIn[R]]`. The range is the variable itself; expressions such as `"{R}/x"` and closed ranges cannot appear in its place. Such an implementation supplies the dictionary for every range of the target type: `Top`, closed ranges, and the range variables of the caller. Two restrictions apply in the first release: its methods cannot declare their own range parameters, and its type class cannot have supertraits. The core calculus does not need them ("Type classes" in [Core calculus and desugaring](01-12-core-calculus.md)); they keep the first release to the forms that the language implementation and the formal checker both check. Calls are typed with the type class declaration's method type, so a call must cover the declaration's effects (for example `File.Write`, whose range is `Top`), not effects narrowed by `R`. The coherence rule below applies to the same `(type class, type constructor)` pair, so such an implementation cannot be combined with an implementation for `Top` or for a specific range of the same type.

[Decision] `implement` implementing type class `C` for type `T` can be written only in the module declaring `C` or the module declaring `T`; implementations in any other module (orphan instances) are errors. Users cannot implement standard library type classes for standard library types. Writing two implementations for the same `(type class, type constructor)` pair anywhere in a program is an error.

[Provisional] Standard library types (including opaque types) are declared in standard library modules (under `Benitoite`), so implementations users can write for standard library types (`Integer`, `Reference`, `IOError`, and so on) are restricted to user-declared type classes.

[Provisional] Implementations are active across the entire program: constraint solving searches implementations from all modules in the program regardless of whether the defining module is imported. Because orphan and overlapping instances are errors, at most one implementation exists for any `(type class, type constructor)` pair.

[Provisional] Type class constraints are handled as follows:

- Using a method or constrained function generates a "implements `C`" constraint on the type at that use site.
- When checking a function body finishes, if a constrained type is a concrete type constructor, the matching implementation is located and any constraints on its parameters are solved recursively; missing implementations are errors.
- If the constrained type is a type parameter of the enclosing function or implementation (after `implement`), that parameter must declare the constraint; otherwise it is an error suggesting adding it.
- Any superclass of a declared constraint on a type parameter is treated as declared (`[T: Monoid]` implies `Semigroup`).
- The language implementation may impose a size limit on the dictionary built to solve a constraint, rejecting constraints that exceed it. Rationale: Nesting implementations that require two or more constraints on the same parameter doubles dictionary size per nesting level, allowing small sources to exhaust checking resources.
- If a constrained type fails to resolve to a concrete type (including return-type-only methods such as `Monoid.empty()` used in an unconstrained position), it is an error suggesting a type annotation, just like operator constraints. Because local bindings are not polymorphic, they never hold constrained polymorphic types.

[Provisional] Programs using type classes have their semantics defined by translating each type class constraint into a dictionary parameter carrying the implementation's methods (dictionary passing), specified in [Core calculus and desugaring](01-12-core-calculus.md).

[Decision] Operators and string interpolation are not moved to type classes: `=` and `<>` compare equality types structurally, and other operators and string interpolation are typed via closed type-set constraints.

#### Standard type classes (first release)

[Decision] Standard type classes live in `Benitoite.Trait` (not in the prelude, so `import Benitoite.Trait` is required), qualified by module name (`Trait.Monad`, `Trait.Monad.flatMap(x: x, f: f)`). The list of type classes and methods, `Ordering`, and standard library implementations are specified in [Standard library](../03-interop/03-06-stdlib.md).

```text
import Benitoite.Trait

function combineAll[T: Trait.Monoid](xs: List[T]) -> T
  return List.fold(xs: xs, initial: Trait.Monoid.empty(), f: lambda(acc, value) return Trait.Semigroup.combine(x: acc, y: value))
end function
```

The type of `Trait.Monoid.empty()` resolves to `T` as the initial value of `List.fold`, and the `Semigroup` constraint on `T` is implied by `Monoid` via the superclass rule.

Standard type class methods overlap in role with existing functions (`Trait.Functor.map` alongside `Option.map` and `List.map`, and so on); this overlap is an exception to principle 5 (do not add multiple syntaxes for the same role without reason; [Goals and design principles](../00-overview/00-01-goals.md)) for study purposes.

[Decision] Two-argument type constructors use `Functor2`, `Applicative2` (holding `Functor2` as superclass dictionary), and `Monad2` (holding `Applicative2`). The following function uses `Functor2.map` two superclasses above `Monad2`, varying the success type while preserving `X`:

```text
import Benitoite.Trait

function twice[F[_, _]: Trait.Monad2, X](x: F[Integer, X]) -> F[Integer, X]
  return Trait.Functor2.map(x: x, f: lambda(value) return value * 2 end lambda)
end function
```

`Result` implements all three classes. If `X` in `Applicative2.pure` is not determined elsewhere, a type annotation such as `Result[Integer, String]` is required on the result. `flatMap`'s callback must preserve the same `X`, aligning differing error types explicitly via `Result.mapError` or similar. `Result` cannot be passed to single-parameter `Monad` or `Traversable`.

Rationale: To allow constraining only the required methods for two-parameter type constructors without adding partial type application. For concrete types, existing `List.map`/`fold`, `Option.map`/`andThen`, and `Result.map`/`andThen`/`mapError` remain available. `try ... or return` returns failure to the caller, `or die` terminates execution, and `Failure.toResult` converts typed `Fail` back to a value, distinct from `andThen`/`flatMap` which thread success values to the next computation.

[Decision] Standard type classes are implemented for user types with `implement`; automatic derivation is excluded from the first release. Operators and string interpolation do not use standard type classes: implementing `Order` does not enable `<`, and implementing `Show` does not enable string interpolation.

### Types of explicit laziness (first release)

[Decision] `lazy b end lazy` has type `Lazy[T]` where `b` has type `T`. `b` must have no effects; an effectful body is an error suggesting a zero-argument lambda. `Lazy.force` has type `function[T](l: Lazy[T]) -> T` and has no effects.

[Provisional] `Lazy[T]` is a built-in opaque type and is not an equality type.

### Mutable state (first release)

[Decision] Mutable state is represented by single-value cell type `Reference[T]`. Functions creating, reading, and mutating cells carry the prelude effect `State` ("Mutable cells (first release)" in [Effects](01-07-effects.md)).

[Decision] No extra typing rules (such as value restriction) are added for mutable state, because local bindings are never polymorphic and top-level values are restricted to constant-expression constants that cannot call user functions, leaving no way to bind a cell to a polymorphic name.

[Provisional] `Reference[T]` is a built-in opaque type and is not an equality type; comparing two cells with `=` is an error.

### Typing effect declarations and handlers (first release)

[Decision] Effect operations and handlers are typed as follows (syntax in "Effect declarations and handlers (first release)" in [Syntax](01-02-syntax.md), semantics in [Effects](01-07-effects.md)):

- Operation `function op[ᾱ](x1: A1, ..., xn: An) -> B` of effect `L` has type `function[ᾱ](x1: A1, ..., xn: An) -> B uses L` as function `op` in `L`'s declaring module. Operations of built-in effects carry their standard library function types. `State` has no operations, and functions carrying `State` cannot be handled by handlers ([Effects](01-07-effects.md)).
- For a `handle` expression with body `b` of type `T` and effects `ε`, each clause body must have type `T`. Inside a clause body, `resume(v)` type-checks when `v` has the clause operation's return type, and `resume(v)` has type `T`.
- Using the final protected-body effects `ε` after inference of the enclosing function finishes, one range index `S` is chosen per clause. For a built-in operation with a range variable, if `ε` contains no effect variable and has exactly one closed atom with that operation's effect name, `S` is that range; if multiple atoms of that name exist, none exist, an effect variable is present, or the atom's range is `Top`, `S` is `Top`. Operations without range variables and user operations also get `Top`. The range variable in the operation's signature instantiates only the top-level target argument position with `S`; built-in operations cannot have range variables in their return types, and fixed ranges on user operations are unchanged. Range parameters declared by user operations are bound as rigid per-clause range variables, checking the clause for all kind-matching instantiations (distinct from the single-`S` rule for built-in clauses). `S` is never inferred backward from clause bodies, declared upper bounds of enclosing functions, or expected result types. Rationale: To accept only solutions where final effects match the chosen `S` and assign accurate ranges to caught arguments even when inferred call effects flow into the protected body later.
- Operation type parameters are restricted to value-type parameters (type-constructor parameters cannot be declared) and can carry built-in and type class constraints. Constrained operations still support function-value use, placeholder partial application, and pipes while preserving public value-parameter names and arity. Lambdas inside clauses can capture the clause's constraints, while nested clause constraints stay distinct from outer function/clause constraints. Inside a clause, an operation's type parameters are treated as distinct rigid types carrying their declared constraints, using implementations chosen at the call site: hence a clause for `function fail[T](message: String) -> T` cannot construct a `T` to pass to `resume` and exits without resuming, whereas `function identity[T](value: T) -> T` can type-check `resume(value)`.
- A `handle` that provides clauses for all operations of effect `L` and where `L` has no base issuer handles `L` (`Process.Environment` has `Process.pathBases` as a base issuer and is not subtracted even when all four operations have clauses). The `handle` expression's effects are `ε` minus all atoms of handled `L` regardless of range, union the effects of all clause bodies; effects with only partial operation clauses are not removed from `ε`.
- Effect variables in `ε` are never removed: because the contents of effect variable `E` are unknown inside a function body, no handler can handle effects represented by `E`.
- `resume` can appear only directly inside a `handle` clause ([Syntax](01-02-syntax.md)); it cannot appear inside a lambda body, `lazy` body, `match` guard, or the callee or non-placeholder arguments of a placeholder-containing call (which move into an expanded lambda body; "Placeholders for partial application" in [Syntax](01-02-syntax.md)). A `handle` clause written inside a guard or placeholder argument may use its own `resume`. Rationale: Lambdas and `lazy` values can escape a clause and resume after the clause ends, preventing well-defined continuation discard and resource release; guards are pure and continuations are one-shot, so resuming in a guard that later returns `false` would prevent resuming in later branches or trigger a second-resumption runtime error.

```text
effect Abort
  function fail[T](message: String) -> T
end effect

function parseAll(texts: List[String]) -> Result[List[Integer], String]
  return handle
    Result.Ok(List.map(xs: texts, f: lambda(value)
      return match Integer.parse(value) with
        case Option.Some(n) -> n
        case Option.None -> fail("bad: " + value)
      end match
    end lambda))
  with
    case fail(message) ->
      Result.Error(message)
  end handle
end function
```

This example is written inside the module declaring effect `Abort`; because operation `fail` is a function of the same module, it is called unqualified.

Because `handle` in `parseAll`'s body handles `Abort`, `parseAll` is a pure function.

### Typed failures and row conditions

[Decision] Standard `Failure.raise` takes two value type arguments: return type `T` and error type `E`. Whereas ordinary operation clauses make all declared type parameters rigid, a `Fail` clause fixes `E` from the outside and makes only `T` rigid; `error` has type `E`, and the clause result has the overall `handle` result type.

[Decision] Types and effects, including `Fail` error types, are substituted simultaneously. `Fail` error types are invariant; even when a function type is used as an error type, agreement is checked including its latent effects. `NoFail` is computed from signatures and never strengthened from function or implementation method bodies. Sites checking single `Fail` after instantiation (including inside function types) and row `NoFail` are specified in [Effects](01-07-effects.md#typed-failures).
