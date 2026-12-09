# Algebraic data types and pattern matching

## Purpose and scope

This chapter specifies algebraic data type declarations and value construction, prelude algebraic data types, pattern kinds and matching semantics, and `match` exhaustiveness and unreachable branch checking.

It also specifies records ("Records (first release)" below), tuple types (`Pair` and `Triple`), patterns on the left-hand side of binding statements (`bind` and `shadow`; "Irrefutable patterns (first release)" below), and pattern extensions (guards, alternatives, range patterns, and list patterns; "Pattern extensions (first release)" below). Parenthesized tuples are not provided.

## Background

The syntax of algebraic data type declarations, data constructor calls, `match`, and patterns is specified in [Syntax](01-02-syntax.md). Type equality, type parameter inference, and typing of `=` on algebraic data type values are specified in [Type system](01-06-type-system.md), and evaluation order of `match` targets and branch bodies is specified in [Evaluation semantics](01-08-evaluation.md).

In this chapter, "branch" refers to each `case pattern -> body` entry inside `match ... with`.

## Specification

### Type declarations

[Provisional] A type declaration (algebraic data type declaration) is written `data Name ... end data` and consists of a type name, optional type parameters, and one or more data constructors (hereafter "constructors"). A constructor has a name and zero or more argument types. `type` is used solely for type aliases ("Type aliases (first release)" in [Syntax](01-02-syntax.md)).

```text
data Shape
  Circle(Float)
  Rect(Float, Float)
end data

data Tree[T]
  Leaf
  Node(Tree[T], T, Tree[T])
end data
```

- A type declaration must have at least one constructor; a type declaration with no constructors is an error.
- A constructor with no arguments is declared without parentheses; writing empty parentheses (`Leaf()`) in a declaration is an error.
- Two constructors in the same type must not share a name; constructors of different types may share a name.
- Type parameter names must be unique within the same declaration. Every uppercase name in constructor argument types must be a type parameter of the declaration or a top-level type name.
- A type may include itself in constructor arguments (recursive type). Top-level type declarations can reference each other regardless of declaration order (mutually recursive types).
- In value-type positions, a parameterized type must be given all its type arguments (`Tree[Integer]`); wrong type-argument arity is a type error. Only in positions expecting a type constructor (such as arguments to a type class taking a type constructor) is the type name written without type arguments ("Higher-kinded types (first release)" in [Type system](01-06-type-system.md)).
- Disallowed type names and name scopes are specified in [Names, scope, and modules](01-03-names-modules.md).

All type parameters on type declarations and records denote value types. Type parameters denoting type constructors (higher-kinded types) can appear only on type class parameters and function type parameters ("Type classes (first release)" in [Type system](01-06-type-system.md)).

### Extensible types

[Decision] Argumentless `@extensible` can be attached to `data` and record declarations. Types without it are closed types. Inside the package defining an `@extensible` type, patterns covering all declared constructors are judged exhaustive. Outside that package, checking adds a future shape that must be covered by an unguarded variable or `_` pattern. A constructor named `Other` is still a known constructor and does not cover the future shape. Rationale: To let authors state explicitly that a type can be extended and prevent external matches from depending solely on current constructors.

Package boundaries are the same as for `public(package)`: the root script and its user modules, the standard library and prelude, and internal modules of the same dependency each form one package. The attribute can be attached regardless of whether visibility is private, `public`, or `public(package)`. `Result` and `Option` themselves are closed types.

This requirement also applies to `match` and binding patterns, nested `Result`, `Option`, list, and record fields, expanded type aliases, and unreachable branch or alternative checking. A variable or `_` following all known constructors covers the future shape outside the defining package and is not treated as unreachable, whereas a subsequent branch duplicating a preceding `_` is still rejected.

`..` in a record pattern omits current fields and does not cover the future shape. Outside the defining package, a `match` using only record patterns is E0601, and a binding requiring an irrefutable pattern is E0607. Counterexamples are displayed as `<future constructor of TypeName>`, or `<future shape of TypeName>` for records, with a secondary span at the type declaration. Help for E0601 suggests adding an unguarded variable or `_` pattern; help for E0607 suggests rewriting to `match ... with` and adding an unguarded `case _ ->` branch. Record construction, update, and getters preserve the contract of declared fields. The attribute does not allow adding constructors from outside, nor does it grant compatibility for adding or changing record fields.

[Decision] In the standard library, `@extensible` is attached to five types: `IOErrorKind`, `NetworkErrorKind`, `Json.ParseError`, `Csv.ParseError`, and `Json.Codec.ConversionError`. The two variants of `Result` and `Option` remain closed; binding the entire inner value with a variable such as `Result.Error(error)` satisfies exhaustiveness even when `error`'s type is extensible. `String` errors and the opaque types `IOError` and `NetworkError` do not receive this attribute. Rationale: To unify external matching requirements across dedicated failure types decomposable by constructors.

[Decision] Adding `@extensible` to a closed type is a breaking change that can reject external exhaustive enumerations or destructuring bindings. Adding a constructor to an extensible `data` type preserves external pattern-match exhaustiveness, but does not guarantee identical runtime results; reclassifying values previously placed in `Other` into a new constructor can also change runtime results. Removing or renaming constructors or changing record fields is outside this exhaustiveness guarantee. Removing the attribute commits to fixing the constructor set thereafter and can cause catch-all branches to be flagged as unreachable. Rationale: To distinguish keeping matches exhaustive after adding a constructor from guaranteeing that existing code returns the same result.

### Opaque types

[Decision] An opaque type is a type whose constructors are not exposed outside its declaring module. It is declared by attaching argumentless `@opaque` to a `public` or `public(package)` `data` or record declaration. Outside the declaring module — even within the same package — constructors, record updates, internal-representation patterns, and auto-generated accessors cannot be used, while type annotations and ordinary value passing are allowed. Equality and key-type eligibility are determined by the internal structure ([Type system](01-06-type-system.md#equality-types)). Built-in types such as `IOError` and `Regex.Pattern` are also opaque types, and those among them lacking equality are specified separately in that chapter.

### Value construction

[Decision] Binding a data constructor with positional fields to a function value assigns contract names `arg1`, `arg2`, ... from declaration positions; this is distinct from positional direct construction and patterns. Converting a record constructor to a function value uses field names in declaration order. The single parameter contract name of a record field accessor function is `value`.

[Decision] Constructors are written qualified by their type name in expressions; this includes prelude constructors of `Option` and `Result`.

[Provisional] A constructor `T.C` with arguments can be used as a function taking the argument types and returning a value of type `T`. A constructor `T.C` with no arguments is itself a value of type `T`.

```text
bind s <- Shape.Circle(1.0)
bind t <- Tree.Node(Tree.Leaf, 3, Tree.Leaf)
bind f <- Shape.Rect(_, 2.0)         // function(arg1: Float) -> Shape
bind circles <- List.map(xs: radii, f: lambda(value) return Shape.Circle(value))
```

- Calling a constructor with arguments must supply the exact number of arguments declared; when fewer are provided, use partial-application placeholders ([Syntax](01-02-syntax.md)).
- Putting parentheses on a nullary constructor (`Tree.Leaf()`) is an error. Writing a constructor with arguments without parentheses yields a function value (`Shape.Circle` has type `function(arg1: Float) -> Shape`).
- Type arguments of values of parameterized types are inferred (`Tree.Leaf` gets a type such as `Tree[Integer]` from context).

Algebraic data type values are immutable.

### Types defined by the prelude

[Provisional] The prelude defines the following algebraic data types; their constructors are also written qualified by type name (`Option.Some(x)`, `Result.Error(e)`):

```text
data Option[T]
  Some(T)
  None
end data

data Result[T, E]
  Ok(T)
  Error(E)
end data
```

[Decision] The prelude defines the tuple types `Pair` and `Triple`. For tuples of 4 or more elements, users declare a `record`.

```text
data Pair[A, B]
  Pair(A, B)
end data

data Triple[A, B, C]
  Triple(A, B, C)
end data
```

- Because each has a single constructor with the same name as the type, the constructor is written unqualified (`Pair(1, "one")`, `case Pair(a, b) ->`; [Names, scope, and modules](01-03-names-modules.md)). The same applies when a user declares a single-constructor type whose constructor matches the type name.
- Elements are retrieved with `Pair.first`, `Pair.second`, `Triple.first`, `Triple.second`, `Triple.third` or destructured with patterns. Accessor functions are specified in [Standard library](../03-interop/03-06-stdlib.md).
- If all element types are equality types, `Pair` and `Triple` are also equality types ("Equality types" in [Type system](01-06-type-system.md)).

[Provisional] The prelude defines the byte-order type `ByteOrder` for byte-sequence reading and writing ([Standard library](../03-interop/03-06-stdlib.md)); its constructors are qualified like other types (`ByteOrder.BigEndian`).

```text
data ByteOrder
  BigEndian
  LittleEndian
end data
```

[Provisional] The prelude defines `RoundingMode` representing rounding directions for `Decimal` ([Basic types semantics](01-04-types-basic.md)):

```text
data RoundingMode
  HalfToEven
  HalfAwayFromZero
  TowardZero
  TowardNegativeInfinity
  TowardPositiveInfinity
end data
```

[Decision] The prelude type `List[T]` does not expose constructors. `List[T]` values are created with list literals (`[1, 2, 3]`, `[]`) and `List` module functions and inspected via `List` module functions. `List[T]` values cannot be destructured with constructor patterns (list patterns are specified in "Pattern extensions (first release)" below). `List` module functions and internal list representation are specified in [Standard library](../03-interop/03-06-stdlib.md).

[Provisional] Element types of list literals follow [Type system](01-06-type-system.md): if a list literal has type `List[T]`, each element's type must equal `T` or be usable where `T` is expected by effect subsumption.

### Patterns

[Provisional] Patterns consist of the following kinds:

| Pattern | Examples | Matched values | Bound variables |
|---|---|---|---|
| Wildcard | `_` | All values | None |
| Variable | `x` | All values | Binds the value to `x` |
| Integer literal | `0`, `-1` | That integer | None |
| String literal | `"yes"` | Equal string (`=` in [Basic types semantics](01-04-types-basic.md)) | None |
| Character literal | `'a'` | That scalar value | None |
| Boolean | `true`, `false` | That boolean | None |
| Unit | `()` | `()` | None |
| Constructor | `Shape.Circle(r)`, `Tree.Leaf`, `Option.Some(x)`, `Option.None`, `Pair(a, b)` | Values constructed by that constructor whose arguments match the corresponding subpatterns | All variables bound by argument subpatterns |

- Constructor patterns are qualified by type name just as in expressions, except that constructors of single-constructor types sharing the type's name (`Pair`, `Triple`, and so on) are written unqualified ("Resolution of unqualified names" in [Names, scope, and modules](01-03-names-modules.md)).
- A constructor pattern must have the same number of subpatterns as declared arguments. Writing parentheses on a nullary constructor pattern is an error.
- The same variable name must not be bound twice in one pattern (`Shape.Rect(x, x)` is an error).
- A pattern's type must match the `match` target's type, and each subpattern inside a constructor pattern must match the corresponding constructor argument's type.
- Floating-point literals cannot appear in patterns.

Variables in a pattern are in scope only within that branch's body (and its guard, if any). Pattern variables in a branch must not shadow visible outer local names ("Shadowing" in [Names, scope, and modules](01-03-names-modules.md)).

[Decision] Naming a pattern variable in a `match` branch the same as a visible top-level constant ("Constants (first release)" in [Syntax](01-02-syntax.md)) is an error. A lowercase name in a pattern always binds a new variable rather than matching a constant; this rule prevents a branch intended to match a constant from matching every value. The diagnostic suggests comparing in a guard instead.

```text
const maxRetries: Integer = 3

function describe(count: Integer) -> String
  return match count with
    case 0 -> "none"
    case n if n = maxRetries -> "limit"      // case maxRetries -> is an error
    case otherCount -> "some"
  end match
end function
```

Binding a name that matches a constant on the left-hand side of a binding statement or as a function or lambda parameter is allowed as hiding the constant. Because constants are not local names, binding statements use `bind` ("Shadowing" in [Names, scope, and modules](01-03-names-modules.md)).

### Pattern extensions (first release)

[Decision] Branches can carry guards and comma-separated alternatives, and patterns include range patterns and list patterns. Syntax is specified in "Pattern extensions (first release)" in [Syntax](01-02-syntax.md).

```text
match command with
  case ["help"], ["--help"], [] -> showUsage()
  case ["add", name] -> add(name)
  case ["remove", first, ..rest] -> removeAll(first: first, rest: rest)
  case otherCommand -> showUsage()
end match

match score with
  case n if n < 0 -> "invalid"
  case 90..100 -> "A"
  case 70..89 -> "B"
  case otherScore -> "C"
end match
```

| Pattern | Examples | Matched values | Bound variables |
|---|---|---|---|
| Range | `1..9`, `'a'..'z'` | `Integer` or `Character` from lower bound through upper bound inclusive | None |
| List (no rest) | `[]`, `[x, 0]` | Lists whose length equals the number of pattern elements and each element matches its subpattern | Variables bound by element subpatterns |
| List (with rest) | `[first, ..rest]`, `[first, .., last]` | Lists whose length is at least the number of non-`..` element patterns, with prefix and suffix elements matching their subpatterns | Variables bound by element subpatterns, plus `rest` in `..rest` (the list of unmatched middle elements) |

[Provisional] The rules for pattern extensions are as follows:

- Both endpoints of a range must be literals of the same type — either `Integer` literals (including negative integers) or `Character` literals. Neither endpoint can be omitted. A range whose lower bound exceeds its upper bound is an error. Writing Rust `..=` or Swift `..<`/`...` produces a diagnostic suggesting `low..high`.
- At most one `..` can appear in a list pattern. Writing a name after `..` binds that slice of the list. List literals also allow spreading `..e` under the same position and count rules so lists decomposed by patterns can be constructed in the same shape ("List spreading (first release)" in [Syntax](01-02-syntax.md)).
- Comma-separated patterns on a branch (alternatives) select that branch if the value matches any alternative, checked from left to right. All alternatives must bind the same set of variable names with the same types; bound values come from the matching alternative.
- A guard `if condition` is evaluated after the pattern (or one of its alternatives) matches. `condition` must have type `Boolean` and must have no effects. If `false`, the branch is not taken and checking proceeds to the next branch. Guards can use variables bound by the branch. `return` and `try` cannot appear in a guard except inside the body of an inner `lambda ... end lambda`; although the callee and arguments of a placeholder-containing call end up in the expanded lambda's body ("Placeholders for partial application" in [Syntax](01-02-syntax.md)), they do not qualify for this exception. `resume` resuming an outer `handle` clause's continuation also cannot appear (writing a `handle` inside a guard and using that clause's own `resume` is allowed; see the `resume` rules in [Type system](01-06-type-system.md)). Rationale: `return` and `try` inside the callee or arguments of a placeholder-containing call exit the expanded lambda, whereas a reader expects them to exit the enclosing function; if types matched, the unintended meaning would pass checking, so it is rejected, and the same behavior can be written with an explicit `lambda ... end lambda`.
- Alternatives and guards can appear only in `match` branches. Range and list patterns can appear anywhere patterns are allowed, except that the left-hand side of a binding statement accepts only irrefutable patterns ("Irrefutable patterns (first release)" below). Range patterns not covering all characters and length-restricting list patterns (`[x]`, `[first, ..rest]`, and so on) are refutable and cannot appear on the left-hand side of a binding statement; `[..rest]` and `[..]`, which match all lists, can appear.

### Semantics of `match`

[Provisional] The value of `match e with case p1 -> b1 ... case pn -> bn end match` is determined as follows:

1. Evaluate `e` once to obtain a value `v`.
2. Test whether `v` matches each pattern starting from `p1`. For the first matching pattern `pi`, bind the variables bound by `pi` and evaluate `bi`; its value is the value of the `match`. A branch whose guard evaluates to `false` is treated as not matching and matching continues to the next branch.
3. By exhaustiveness checking below, every value `v` matches at least one pattern.

The type of `match` is a single type accepting all branch body types; each branch body's type must equal that type or be usable in its place by effect subsumption ([Type system](01-06-type-system.md)).

### Exhaustiveness checking

[Provisional] `match` must be exhaustive. A `match` not judged exhaustive by type checking is a type error and is not executed. Exhaustiveness is specified separately as a semantic definition (what it means to be exhaustive) and the decision rules used by type checking.

A `match` is exhaustive (semantic definition) when every value having the value shape of the target expression's type matches at least one unguarded branch pattern (or at least one alternative of an unguarded branch). A value shape views a value solely by constructor and literal shapes: applying a declared constructor to values having the value shapes of its argument types has the value shape of that type, and every value belongs to types not distinguishable by patterns (function types, type parameters, and so on; exact definition in "Typing rules" in [Core calculus and desugaring](01-12-core-calculus.md)). Guarded branches can evaluate to `false` and are not counted toward coverage.

Type checking judges exhaustiveness using the following decision rules. The decision rules are conservative: every `match` accepted as exhaustive satisfies the semantic definition, while the converse does not hold (for instance, omitting a branch for a constructor of an uninhabited type such as `L.Mk` in "Unreachable branch checking" below satisfies the semantic definition but is not judged exhaustive). Rationale: Erring on the non-exhaustive side ensures that every `match` passing checking never fails to match at runtime.

- When reporting an error, the diagnostic shows at least one counterexample value shape matching no pattern (such as `Tree.Node(Tree.Leaf, _, _)`). For `Integer`, the counterexample is the lower bound of the first uncovered interval in ascending integer order (for example, matching all negative integers and `1..9223372036854775807` yields counterexample `0`). For `Character`, the counterexample is the smallest valid character in the uncovered intervals found by the decision procedure (for example, matching only `'a'` yields `'\u{0}'`).
- `Integer` (including its alias `Integer64`) is judged exhaustive if the union of unguarded literals and ranges covers the entire value range `[-9223372036854775808, 9223372036854775807]` (for example, the two ranges `-9223372036854775808..-1` and `0..9223372036854775807`). The same rule applies inside records, constructors, and lists while preserving inter-field correlations. A `case _` after branches covering the full range is unreachable and must be removed when migrating older code.
- A `match` on `String` is never judged exhaustive by literal patterns alone and requires a wildcard or variable pattern.
- `Character` is judged exhaustive if the union of unguarded literals and ranges covers all Unicode scalar values (U+0000–U+D7FF and U+E000–U+10FFFF), such as the single range `'\u{0}'..'\u{10ffff}'` or the two ranges `'\u{0}'..'\u{d7ff}'` and `'\u{e000}'..'\u{10ffff}'`. The same rule applies inside records, constructors, and lists while preserving inter-field correlations. A `_` placed after full-range coverage becomes an unreachable branch.
- `Boolean` is covered by `true` and `false`, and `Unit` by `()`. Algebraic data types and records are covered by branches handling all declared constructors; however, matching an `@extensible` type from outside its defining package must also satisfy "Extensible types" above. Whether a value can actually be constructed is not considered ("Unreachable branch checking" below).
- Values of `Float` and `List[T]` cannot be distinguished by constructor patterns and match only wildcard or variable patterns; the same applies to `Byte`, `Decimal`, `Map[K, V]`, `Set[T]`, and `Bytes`, except that `List[T]` can match by length and elements via list patterns ("Pattern extensions (first release)" above).
- Guarded branches are not counted toward coverage. Comma-separated alternatives are each counted as separate branches.
- List patterns are checked for exhaustiveness by length (for example, `[]` and `[_, ..]` cover `List[T]`).

[Provisional] The language implementation may set a work budget for checking a single `match` or binding statement. If the budget is exceeded before finishing, a `match` is rejected as not judged exhaustive and a binding statement's left-hand side as not judged irrefutable ("Irrefutable patterns (first release)" below); in that case, unreachable branches and non-exhaustiveness of that `match` need not be reported. Rationale: Because decision work can grow exponentially with branch and pattern structure, checking could fail to terminate even on small sources without a budget; rejecting budget-exceeded matches preserves runtime match safety.

### Irrefutable patterns (first release)

[Decision] An irrefutable pattern can be written on the left-hand side of a binding statement (`bind` or `shadow`). A single range covering the full `Integer` or `Character` domain is also accepted (for example, `bind '\u{0}'..'\u{10ffff}' <- c`). Comma-separated alternatives are not added to binding statements. `shadow` continues to require a pattern binding existing local variables.

- A pattern `p` is irrefutable for type `T` when a `match` with the single branch `case p ->` is exhaustive for type `T` ("Exhaustiveness checking" above). This includes variables, wildcards, `()`, patterns of single-constructor types whose argument patterns are also irrefutable, record patterns whose field patterns are also irrefutable, and list patterns with no element patterns other than `..` (`[..rest]`, `[..]`).
- `bind p <- e` and `shadow p <- e` evaluate `e`, match its value against `p`, and bind the variables bound by `p`. `bind` and `shadow` differ solely in whether the pattern's variables are already visible as local names at that position: use `bind` if none are visible, `shadow` if all are visible, and mixing both is an error ("Shadowing" in [Names, scope, and modules](01-03-names-modules.md)).
- Writing a refutable pattern (`Option.Some(x)`, literals, constructors of multi-constructor types) on the left-hand side of a binding statement is a type error, and the diagnostic suggests branching with `match`.

```text
bind Pair(count, label) <- Pair(3, "items")           // valid
bind Person(name: n, ..) <- person                    // valid: record pattern
bind Option.Some(x) <- Integer.parse(text)            // error: does not match Option.None
```

### Unreachable branch checking

[Decision] A `match` containing a branch that can never be selected because preceding branch patterns already match all values is a type error and is not executed.

Type checking tests each alternative for unreachability using the same decision rules as exhaustiveness checking. An alternative `q` is unreachable when every value matching `q` also matches some alternative counted before `q`. Counted preceding alternatives are all alternatives of preceding unguarded branches and all alternatives to the left of `q` within the same branch (regardless of whether the branch has a guard). Alternatives of guarded branches are not counted when checking later branches, as in exhaustiveness checking, though alternatives of guarded branches are themselves checked. Even one unreachable alternative is an error (such as the second `1` in `case 1, 1 ->` or `case 1, 1 if g ->`). Rationale: A guard is evaluated once with the bindings of the first matching alternative, and if `false` the remaining alternatives of the same branch are skipped to proceed to the next branch ("Pattern extensions (first release)" above, `E-GuardF` in [Core calculus and desugaring](01-12-core-calculus.md)); hence an alternative covered by an earlier alternative in the same branch can never be selected even when guarded.

Exhaustiveness and unreachable branch checking depend on constructor and pattern structure rather than whether values are inhabitable: every constructor of a type is treated as having constructible values. Thus even for an uninhabited type such as `data L Mk(L) end data`, a branch matching `L.Mk(_)` is not unreachable.

```text
match n with
  case _ -> "other"
  case 0 -> "zero"       // error: the preceding branch matches all values
end match
```

```text
match n with
  case x if x > 0 -> "positive"
  case otherNumber -> "other"      // valid: the preceding branch has a guard, so it does not count toward coverage
end match
```

The diagnostic indicates both the unreachable branch and the preceding branch covering it.

### Records (first release)

[Decision] A record is a type with named fields, declared with `record` and constructed with named arguments. Field values are retrieved via functions in the type's module. Syntax is specified in "Records (first release)" in [Syntax](01-02-syntax.md).

[Provisional] Record declarations obey the following rules:

- A record must have at least one field, and no two fields in one record may share a name.
- Type parameters, recursion, mutual recursion, and type-name restrictions are the same as for type declarations.
- A record's type name also serves as a module of the same name containing one accessor function per field (`Person.name : function(value: Person) -> String`). For parameterized records, these functions are likewise parameterized (for `record Box[T]` with `value: T`, `Box.value : function(value: Box[T]) -> T`).

[Provisional] `T(f1: e1, ..., fn: en)` constructs a value of record `T`. Every declared field must be written exactly once; missing, undeclared, or duplicate fields are errors. Field order may differ from declaration order. Each field expression's type must equal the field's type or be usable in its place by subsumption, just as for function call arguments ([Type system](01-06-type-system.md)). Like `Pair`'s constructor, a record type name can be used unqualified in expressions in this form ("Resolution of unqualified names" in [Names, scope, and modules](01-03-names-modules.md); records from imported modules use `M.T(...)`).

[Provisional] `T(..e, f1: e1, ..., fk: ek)` constructs a new value identical to `e` except with the listed fields updated to `e1` through `ek`. `e` must have record type `T`, at least one field must be written, and `e` is not mutated.

[Provisional] The result type of an update is the same as the type of `e`. For parameterized records, each updated field expression must be usable at the field's type instantiated with `e`'s type arguments; changing type arguments in an update is an error (when `b : Box[Integer]`, `Box(..b, value: "x")` is an error). To change type arguments, construct a value writing all fields.

[Provisional] A record pattern `T(f1: p1, ..., fk: pk)` matches when each listed field's value matches its subpattern. Either list every field or end with `..` to ignore remaining fields; at least one field must be written (`Person(..)` is a syntax error; "Records (first release)" in [Syntax](01-02-syntax.md)). For exhaustiveness and unreachable branch checking, a record pattern is treated as a single-constructor pattern with fields in declaration order and omitted fields treated as wildcards.

[Provisional] Record values are immutable. Two record values are equal when all their fields are equal (equality-type rules are in [Type system](01-06-type-system.md)).
