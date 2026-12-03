# Functional language syntax comparison

## Purpose and scope

This chapter shows Benitoite's core syntax alongside the syntax of nine functional languages (OCaml, F#, Haskell, Elm, Gleam, Rust, Flix, Scala 3, and Roc). The intended readers are people who know other functional languages and want to learn how Benitoite is written, as well as people who want to check how Benitoite's syntax decisions differ from those of other languages.

The comparison covers 15 items: function declarations, local bindings, conditionals, pattern-matching expressions, lambdas, pipes, algebraic data types, records, `Option` and `Result`, error propagation, type classes, effects, modules and imports, block delimiters, and comments. Each section contains one table listing all languages together and a short example expressing the same task in each language. The final section summarizes Benitoite's syntax choices.

This chapter records factual comparisons only. Benitoite's syntax rules are specified in the language specification chapters. Rust is not a functional language, but it is the implementation language of the Benitoite language implementation and a language LLMs write frequently, so it is included in the comparison.

## Background

Benitoite's syntax follows the first-release language specification ([Syntax](../01-spec/01-02-syntax.md), [Names, scope, and modules](../01-spec/01-03-names-modules.md), [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md), [Type system](../01-spec/01-06-type-system.md), [Effects](../01-spec/01-07-effects.md), [Error handling](../01-spec/01-09-errors.md)). All Benitoite examples are verified by the language implementation's tests (`tests/spec_examples.rs` in the language implementation crate) to parse under "Full first-release grammar" in the Syntax chapter. Library functions (such as `List.filter`) and user functions (such as `parse`) in the examples serve to illustrate syntax.

Facts about the other languages were verified on 2026-09-29 from each language's official documentation (specifications, manuals, official website tutorials, and official repository documentation and source). Examples in each language were written against the documentation examples and grammars and have not been verified by executing them in a language implementation. Table cells marked "Not verified" indicate items that could not be verified from primary sources. That Gleam, Rust, and Roc do not curry functions is not stated explicitly in their documentation and was judged from their function types and partial application syntax. Verification of unverified items is tracked in TODO-012 in docs/todo.

The verified versions and main sources are as follows.

| Language | Verified version | Documentation consulted |
|---|---|---|
| OCaml | 5.5.1 (2026-09-05) | OCaml manual (latest; 5.5) |
| F# | F# 10 (.NET 10) | F# Language Reference on Microsoft Learn, draft F# Language Specification (for F# 10) |
| Haskell | Haskell 2010, GHC 9.14.1, base 4.22.0.0 | Haskell 2010 Report, GHC 9.14.1 User's Guide, base Haddock documentation, Haddock markup documentation |
| Elm | 0.19.2 (2026-07-06; no language changes from 0.19.1), elm/core 1.0.5 | Syntax page on elm-lang.org, Official Guide, elm/core source, elm/compiler hints pages |
| Gleam | 1.18.0 (2026-07-29), gleam_stdlib 1.0.5 | Language Tour, official cheatsheets, gleam_stdlib HexDocs |
| Rust | 1.98.1 (2026-09-03) | The Rust Reference and The Rust Programming Language (in-development repository version) |
| Flix | 0.77.0 (2026-09-28) | The Flix Book (doc.flix.dev; commit `bcc7968` of repository flix/book), v0.77.0 standard library and lexer source |
| Scala 3 | 3.9.0 (2026-09-03) | Scala 3 Book (commit `f9b365a` of docs.scala-lang), Scala 3 Reference and Language Specification (tag 3.9.0) |
| Roc | No numbered version (pre-0.1). Commit `b2b9541` of repository roc-lang/roc (2026-09-29) | Tutorial for the new compiler (redirect target of roc-lang.org/tutorial), Language Reference (explicitly marked work in progress), all-syntax test file, built-in module source |

Roc is in the middle of changing its syntax, and its language reference is explicitly marked work in progress. The Roc examples in this chapter follow the syntax of the new-compiler tutorial and all-syntax test file as of 2026-09-29. This differs from earlier versions' syntax (`\x ->` lambdas, `when … is`, `Result`, abilities).

The source URLs are as follows.

- OCaml: https://ocaml.org/releases , https://ocaml.org/manual/latest/ (expr.html, names.html, core.html, coreexamples.html, moduleexamples.html, modules.html, effects.html, bindingops.html, lex.html, doccomments.html, ocamldoc.html, comp.html; api/Stdlib.html, api/Result.html, api/Result.Syntax.html, api/List.html)
- F#: https://learn.microsoft.com/en-us/dotnet/fsharp/whats-new/fsharp-10 , https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/ (functions/, match-expressions, pattern-matching, conditional-expressions-if-then-else, discriminated-unions, records, options, results, computation-expressions, modules, import-declarations-the-open-keyword, verbose-syntax, xml-documentation, interfaces, generics/statically-resolved-type-parameters, symbol-and-operator-reference/), https://fsharp.github.io/fslang-spec/namespaces-and-modules/ , https://fsharp.github.io/fslang-spec/lexical-analysis/
- Haskell: https://www.haskell.org/ghc/ , https://www.haskell.org/onlinereport/haskell2010/ (haskellch2, 3, 4, 5, 9), https://downloads.haskell.org/ghc/latest/docs/users_guide/using-warnings.html , exts/overloaded_record_dot.html and exts/control.html in the same guide, https://hackage-content.haskell.org/package/base-4.22.0.0/docs/Data-Function.html , https://haskell-haddock.readthedocs.io/latest/markup.html
- Elm: https://github.com/elm/compiler/releases/tag/0.19.2 , https://elm-lang.org/docs/syntax , https://guide.elm-lang.org , https://github.com/elm/core , https://github.com/elm/compiler/blob/master/hints/shadowing.md , https://github.com/elm/compiler/blob/master/hints/missing-patterns.md
- Gleam: https://gleam.run/news/ , https://tour.gleam.run/everything/ , https://gleam.run/cheatsheets/gleam-for-elm-users/ , https://gleam.run/cheatsheets/gleam-for-rust-users/ , https://gleam.run/news/v0.33-exhaustive-gleam/ , https://gleam.run/documentation/conventions-patterns-and-anti-patterns/ , https://gleam-stdlib.hexdocs.pm/gleam/result.html
- Rust: https://blog.rust-lang.org/releases/ , https://doc.rust-lang.org/reference/ (items/functions, statements, expressions/if-expr, match-expr, closure-expr, operator-expr, struct-expr, items/enumerations, items/traits, items/modules, items/use-declarations, comments, whitespace, names/preludes), https://doc.rust-lang.org/book/ (Ch. 3.1, 3.3, 5.1, 6.1, 6.2, 7.5, 9.2, 10.2, 13.1)
- Flix: https://github.com/flix/flix/releases , https://doc.flix.dev/ (functions, if-then-else, pattern-matching, enums, records, traits, effects-and-handlers, primitive-effects, monadic-for-yield, modules, redundancy, quick-reference, for-llms), https://github.com/flix/flix/blob/v0.77.0/main/src/ca/uwaterloo/flix/language/phase/Lexer.scala
- Scala 3: https://www.scala-lang.org/download/ , https://docs.scala-lang.org/scala3/book/ (methods-most, control-structures, fun-anonymous-functions, types-adts-gadts, domain-modeling-tools, fp-functional-error-handling, ca-type-classes, packaging-imports), https://docs.scala-lang.org/scala3/reference/ (contextual/givens, changed-features/imports, other-new-features/indentation, experimental/capture-checking), Scala 3 Language Specification (Ch. 01, 02, 06, 08), https://www.scala-lang.org/api/current/scala/util/ChainingOps.html
- Roc: https://www.roc-lang.org/tutorial (redirect target https://github.com/roc-lang/roc/blob/main/docs/mini-tutorial-new-compiler.md ), https://github.com/roc-lang/roc/tree/b2b9541c425da4b15f82b2ba85fed0f8384a9ea5/docs/langref , test/echo/all_syntax_test.roc and src/build/roc/Builtin.roc at the same commit

Some facts are also recorded in [Language surveys](08-03-language-surveys.md) (pattern extensions, documentation comments, import syntax, constructor qualification, and effect handlers).

## Specification

The examples in each section write the same task in each language. "—" in tables indicates that the language has no corresponding syntax.

### Function declarations and calls

Declare a function `add` that returns the sum of two integers and apply it to `1` and `2`.

| Language | Declaration form | Type annotations | Return type position | Call | Returning a value |
|---|---|---|---|---|---|
| OCaml | `let add (x : int) (y : int) : int = …` | Optional (inferred) | After `:` following parameters | `add 1 2` | Value of body expression |
| F# | `let add (x: int) (y: int) : int = …` | Optional (inferred) | After `:` following parameters | `add 1 2` | Value of body expression |
| Haskell | Type signature `add :: Int -> Int -> Int` and equation `add x y = …` | Optional | After the final `->` in the signature | `add 1 2` | Value of body expression |
| Elm | Type annotation `add : Int -> Int -> Int` and definition `add x y = …` | Optional (the guide recommends writing them) | After the final `->` in the annotation | `add 1 2` | Value of body expression |
| Gleam | `fn add(a: Int, b: Int) -> Int { … }` | Optional | After `->` | `add(1, 2)` | Value of final expression (no `return`) |
| Rust | `fn add(a: i32, b: i32) -> i32 { … }` | Parameter types required. Omitting return type yields `()` | After `->` | `add(1, 2)` | Value of trailing expression |
| Flix | `def add(x: Int32, y: Int32): Int32 = …` | Required at top level | After `:` following parameters | `add(1, 2)` | Value of body expression |
| Scala 3 | `def add(x: Int, y: Int): Int = …` | Parameter types required. Return type optional | After `:` following parameters | `add(1, 2)` | Value of body expression |
| Roc | Type annotation `add : I64, I64 -> I64` and `add = \|a, b\| …` | Optional | After `->` in the annotation | `add(1, 2)` | Value of body expression |
| Benitoite | `function add(x: Integer, y: Integer) -> Integer … end function` | Required at top level | After `->` | `add(x: 1, y: 2)` | `return` |

- The languages that apply functions by separating arguments with whitespace are the ML family (OCaml, F#) and the Haskell family (Haskell, Elm). The other languages list arguments in parentheses separated by commas.
- Roc defines a function by binding a lambda to a name (functions in the Language Reference).
- Benitoite writes the return type of a function declaration after `->`, matching function types (`function(x: Integer, y: Integer) -> Integer`). Using `->` in declarations is the same as Gleam and Rust.
- In Benitoite, a function whose return type is not Unit must exit with `return` along every path through its body ("`return`" in [Syntax](../01-spec/01-02-syntax.md)).

**OCaml**

```ocaml
let add (x : int) (y : int) : int = x + y
let r = add 1 2
```

**F#**

```fsharp
let add (x: int) (y: int) : int = x + y
let r = add 1 2
```

**Haskell**

```haskell
add :: Int -> Int -> Int
add x y = x + y

r = add 1 2
```

**Elm**

```elm
add : Int -> Int -> Int
add x y =
  x + y

r = add 1 2
```

**Gleam**

```gleam
fn add(a: Int, b: Int) -> Int {
  a + b
}

add(1, 2)
```

**Rust**

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

add(1, 2)
```

**Flix**

```flix
def add(x: Int32, y: Int32): Int32 = x + y

add(1, 2)
```

**Scala 3**

```scala
def add(x: Int, y: Int): Int = x + y

add(1, 2)
```

**Roc**

```roc
add : I64, I64 -> I64
add = |a, b| a + b

add(1, 2)
```

**Benitoite**

```text
function add(x: Integer, y: Integer) -> Integer
  return x + y
end function

function three() -> Integer
  return add(x: 1, y: 2)
end function
```

Benitoite does not allow expressions or binding statements at the top level ("Programs and declarations" in [Syntax](../01-spec/01-02-syntax.md)), so the call is written inside the function `three`.

### Local bindings and shadowing

Bind `1` to `x`, then rebind `x + 1` to the same name `x` in the same scope.

| Language | Binding form | Binding the same name in the same scope | Syntax kind of binding |
|---|---|---|---|
| OCaml | `let x = … in e` | Allowed (the later binding hides the earlier binding) | Expression |
| F# | `let x = …` (lightweight syntax represents `in` by indentation) | Allowed inside functions. Names must be unique at module top level | Expression |
| Haskell | `let … in e`, `where` | `let` bindings are mutually recursive, so the `x` on the right-hand side of `let x = x + 1` refers to itself. A nested `let` can hide an outer name, and GHC's `-Wname-shadowing` (included in `-Wall`) warns | Expression |
| Elm | `let … in e` | Not allowed (shadowing is prohibited) | Expression |
| Gleam | `let x = …` (listed inside a block) | Allowed | Sequence inside a block |
| Rust | `let x = …;` | Allowed | Statement |
| Flix | `let x = e; following expression` | Not allowed (shadowing is a compile error) | Expression |
| Scala 3 | `val x = …` | Not allowed in the same block. An inner scope can hide an outer name | Definition inside a block |
| Roc | `x = …` | Allowed, but emits a warning | Statement |
| Benitoite | `bind x <- …` (`shadow x <- …` when hiding a visible local name) | Allowed only when written with `shadow` (writing `bind` is an error) | Statement |

- Roc declares reassignable variables with `var $x = …`. Reassignable variables in Scala 3 use `var`. Benitoite has no reassignable variables and handles mutable cells through standard library functions ("Mutable cells (first release)" in [Effects](../01-spec/01-07-effects.md)).
- Among the compared languages, only Benitoite uses a different keyword for a binding that hides a name than for an initial binding. Other languages either rebind with the same keyword to hide the name or prohibit shadowing (Elm, Flix). In Benitoite, it is also an error for lambda parameters or pattern variables to hide a visible local name ("Shadowing" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)).
- Benitoite's `bind` and `shadow` are not recursive bindings; the `x` on the right-hand side of `shadow x <- x + 1` refers to the `x` before shadowing ("Scope of local bindings" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)).

**OCaml**

```ocaml
let x = 1 in
let x = x + 1 in
x
```

**F#**

```fsharp
let f () =
    let x = 1
    let x = x + 1
    x
```

**Haskell**

```haskell
-- let bindings are recursive, so a different name is used
g = let x = 1 in let x' = x + 1 in x'
```

**Elm**

```elm
-- Shadowing is prohibited, so a different name is used
let
  x = 1
  y = x + 1
in
y
```

**Gleam**

```gleam
let x = 1
let x = x + 1
```

**Rust**

```rust
let x = 1;
let x = x + 1;
```

**Flix**

```flix
// Shadowing is an error, so a different name is used
let x = 1;
let y = x + 1;
y
```

**Scala 3**

```scala
// The same name cannot be defined twice in the same block, so a different name is used
val x = 1
val y = x + 1
```

**Roc**

```roc
x = 1
x = x + 1        # Emits a warning
```

**Benitoite**

```text
bind x <- 1
shadow x <- x + 1
```

### Conditionals

Write an expression whose value is `"negative"` if `x` is negative, and `"non-negative"` otherwise.

| Language | Form | Omitting `else` | Condition parentheses | Closing keyword |
|---|---|---|---|---|
| OCaml | `if c then a else b` | Allowed (treated as `else ()`) | Not needed | None |
| F# | `if c then a else b` (also has `elif`) | Allowed (whole expression has unit type) | Not needed | None |
| Haskell | `if c then a else b` | Not allowed | Not needed | None |
| Elm | `if c then a else b` | Not allowed | Not needed | None |
| Gleam | — (matches `True` and `False` with `case`) | — | — | — |
| Rust | `if c { a } else { b }` | Allowed (value is `()`) | Not needed. Branches are limited to `{ }` blocks | None |
| Flix | `if (c) a else b` | Not verified | All documentation examples use parentheses (whether required is not verified) | None |
| Scala 3 | `if c then a else b` (`if (c) a else b` can also be written) | Allowed (treated as `else ()`) | Not needed in the `then` form | `end if` may be written |
| Roc | `if c a else b` | Not allowed unless the body value is `{}` | Not needed (no `then` either) | None |
| Benitoite | `if c then a else b end if` | Allowed (becomes a Unit-typed expression) | Not needed | `end if` (required) |

- `if` is an expression in every language except Gleam. Gleam has no `if` expression ("Gleam for Elm users" official cheatsheet).
- Benitoite reads an `if` immediately following `else` as a continuation of the same `if`, writing only one `end if` ("Conditionals" in [Syntax](../01-spec/01-02-syntax.md)).

**OCaml**

```ocaml
if x < 0 then "negative" else "non-negative"
```

**F#**

```fsharp
if x < 0 then "negative" else "non-negative"
```

**Haskell**

```haskell
if x < 0 then "negative" else "non-negative"
```

**Elm**

```elm
if x < 0 then "negative" else "non-negative"
```

**Gleam**

```gleam
case x < 0 {
  True -> "negative"
  False -> "non-negative"
}
```

**Rust**

```rust
if x < 0 { "negative" } else { "non-negative" }
```

**Flix**

```flix
if (x < 0) "negative" else "non-negative"
```

**Scala 3**

```scala
if x < 0 then "negative" else "non-negative"
```

**Roc**

```roc
if x < 0 "negative" else "non-negative"
```

**Benitoite**

```text
bind sign <- if x < 0 then "negative" else "non-negative" end if
```

### Pattern-matching expressions and guards

Inspect an integer `Option` value `opt`, producing `"positive"` if it is a positive integer, `"non-positive"` for any other integer, and `"none"` if there is no value. Attach a guard to the first branch.

| Language | Form | Branch syntax | Guard | Non-exhaustive branches |
|---|---|---|---|---|
| OCaml | `match e with …` | `\| p -> e` | `when` | Warning 8 (enabled by default) |
| F# | `match e with …` | `\| p -> e` | `when` | Warning FS0025 |
| Haskell | `case e of …` | `p -> e` (layout) | `\| condition` | `-Wincomplete-patterns` warning. Off by default; enabled by `-W` / `-Wall` |
| Elm | `case e of …` | `p -> e` (aligned indentation) | — (not in documentation; `if` is used inside branches) | Error |
| Gleam | `case e { … }` | `p -> e` | `if` (functions cannot be called in guards) | Error |
| Rust | `match e { … }` | `p => e,` | `if` | Error |
| Flix | `match e { … }` | `case p => e` | `if` | Error |
| Scala 3 | `e match …` | `case p => e` | `if` | Warning (`MatchError` at runtime) |
| Roc | `match e { … }` | `p => e` (one per line) | `if` | Error (can still run despite the error) |
| Benitoite | `match e with … end match` | `case p -> e` | `if` | Error |

- The languages that place a keyword at the start of each branch are Flix, Scala 3, and Benitoite, all using `case`. OCaml and F# use `|`.
- OCaml, F#, and Benitoite start the expression with `match target with`. The `->` Benitoite places between a branch pattern and its body is the same symbol as in OCaml, F#, Haskell, Elm, and Gleam.
- Benitoite's guard `if` is not closed with `end if` ("Pattern extensions (first release)" in [Syntax](../01-spec/01-02-syntax.md)). Guarded branches are not counted as covering values when judging exhaustiveness ("Exhaustiveness checking" in [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md)). The Roc tutorial likewise states that guarded branches are not counted toward exhaustiveness.
- Roc has no built-in `Option` type. `Some` and `None` in the Roc example are structural tags usable without declaration (tag-unions in the Language Reference).

**OCaml**

```ocaml
match opt with
| Some n when n > 0 -> "positive"
| Some _ -> "non-positive"
| None -> "none"
```

**F#**

```fsharp
match opt with
| Some n when n > 0 -> "positive"
| Some _ -> "non-positive"
| None -> "none"
```

**Haskell**

```haskell
case opt of
  Just n | n > 0 -> "positive"
  Just _         -> "non-positive"
  Nothing        -> "none"
```

**Elm**

```elm
case opt of
  Just n ->
    if n > 0 then "positive" else "non-positive"

  Nothing ->
    "none"
```

**Gleam**

```gleam
case opt {
  Some(n) if n > 0 -> "positive"
  Some(_) -> "non-positive"
  None -> "none"
}
```

**Rust**

```rust
match opt {
    Some(n) if n > 0 => "positive",
    Some(_) => "non-positive",
    None => "none",
}
```

**Flix**

```flix
match opt {
    case Some(n) if n > 0 => "positive"
    case Some(_)          => "non-positive"
    case None             => "none"
}
```

**Scala 3**

```scala
opt match
  case Some(n) if n > 0 => "positive"
  case Some(_)          => "non-positive"
  case None             => "none"
```

**Roc**

```roc
match opt {
    Some(n) if n > 0 => "positive"
    Some(_) => "non-positive"
    None => "none"
}
```

**Benitoite**

```text
bind label <- match opt with
  case Option.Some(n) if n > 0 -> "positive"
  case Option.Some(_) -> "non-positive"
  case Option.None -> "none"
end match
```

### Lambdas and partial application

Write a lambda that adds 1 to its argument, and create a function by supplying only `1` as the first argument to `add`.

| Language | Lambda | Two-argument lambda | Currying | Partial application syntax |
|---|---|---|---|---|
| OCaml | `fun x -> x + 1` | `fun x y -> …` | Yes | `add 1` |
| F# | `fun x -> x + 1` | `fun x y -> …` | Yes | `add 1` |
| Haskell | `\x -> x + 1` | `\x y -> …` | Yes | `add 1`, operator sections `(+ 1)` |
| Elm | `\x -> x + 1` | `\x y -> …` | Yes | `add 1` |
| Gleam | `fn(x) { x + 1 }` | `fn(x, y) { … }` | No (not verified) | Function capture `add(1, _)` |
| Rust | `\|x\| x + 1` | `\|a, b\| …` | No (not verified) | Written as a closure (`\|y\| add(1, y)`) |
| Flix | `x -> x + 1` | `(x, y) -> …` | Yes | `add(1)` |
| Scala 3 | `x => x + 1` (`_ + 1` can also be written) | `(x, y) => …` | No (possible if declared with multiple parameter lists) | `add(1, _)` |
| Roc | `\|x\| x + 1` | `\|x, y\| …` | No (not verified) | Written as a lambda (`\|y\| add(1, y)`) |
| Benitoite | `lambda(x) return x + 1 end lambda` | `lambda(x, y) … end lambda` | No | Placeholder `add(x: 1, y: _)` |

- Flix curries functions even though arguments are listed in parentheses separated by commas (functions in The Flix Book).
- Benitoite does not treat a call with too few arguments as partial application and reports a type-checking error. `_` can be written only as a direct argument to a call, and `_ + 1` is a syntax error ("Placeholders for partial application" in [Syntax](../01-spec/01-02-syntax.md)). Gleam's function capture and Scala 3's `add(1, _)` likewise create a function taking an argument at the position of `_`.

**OCaml**

```ocaml
let inc = fun x -> x + 1
let add1 = add 1
```

**F#**

```fsharp
let inc = fun x -> x + 1
let add1 = add 1
```

**Haskell**

```haskell
inc = \x -> x + 1
add1 = add 1
```

**Elm**

```elm
inc = \x -> x + 1
add1 = add 1
```

**Gleam**

```gleam
let inc = fn(x) { x + 1 }
let add1 = add(1, _)
```

**Rust**

```rust
let inc = |x| x + 1;
let add1 = |y| add(1, y);
```

**Flix**

```flix
let inc = x -> x + 1;
let add1 = add(1);
```

**Scala 3**

```scala
val inc = (x: Int) => x + 1
val add1 = add(1, _)
```

**Roc**

```roc
inc = |x| x + 1
add1 = |y| add(1, y)
```

**Benitoite**

```text
bind inc <- lambda(x) return x + 1 end lambda
bind add1 <- add(x: 1, y: _)
```

### Pipes

Select positive elements from list `xs` and double each element.

| Language | Operator | Where defined | Position where left-hand value is inserted |
|---|---|---|---|
| OCaml | `\|>` | Function in the standard library (`Stdlib`) | Last argument (via currying) |
| F# | `\|>` | Operator in FSharp.Core | Last argument (via currying) |
| Haskell | `&` | `Data.Function` in base (not in Prelude) | Last argument (via currying) |
| Elm | `\|>` | `Basics` in elm/core (imported by default) | Last argument (via currying) |
| Gleam | `\|>` | Language | First argument. Position can be changed with `_` capture |
| Rust | — (chains iterator methods) | — | — |
| Flix | `\|>` | Language | Last argument (via currying and a library taking collections last) |
| Scala 3 | — (chains methods; `pipe` in `scala.util.chaining` also exists) | — | — |
| Roc | `\|>` (static-dispatch `xs.method(…)` also exists) | Not verified (absent from the operators page of the Language Reference) | First argument |
| Benitoite | `\|>` | Language (syntactic sugar) | First argument. Position can be changed with `_` |

- In currying languages, a pipe is a function or operator defining `x |> f` as `f x`, and chaining works because library functions take the data as their last argument. In non-currying Gleam, Roc, and Benitoite, the pipe is syntactic sugar that inserts the left-hand value as the first argument of a call.
- In Benitoite, parenthesizing the right-hand side expands to `e(x)` regardless of its contents ("Pipes" in [Syntax](../01-spec/01-02-syntax.md)).
- Benitoite treats dot method-call syntax after a value (`xs.map(f)`) as a syntax error and shows `|>` as a suggestion ("Dot notation" in [Syntax](../01-spec/01-02-syntax.md)). Rust, Scala 3, and Roc have method-call syntax.

**OCaml**

```ocaml
xs |> List.filter is_positive |> List.map double
```

**F#**

```fsharp
xs |> List.filter isPositive |> List.map double
```

**Haskell**

```haskell
import Data.Function ((&))

ys = xs & filter isPositive & map double
```

**Elm**

```elm
xs
  |> List.filter isPositive
  |> List.map double
```

**Gleam**

```gleam
xs
|> list.filter(is_positive)
|> list.map(double)
```

**Rust**

```rust
// No pipe operator; chain iterator methods
let ys: Vec<i32> = xs.into_iter().filter(|&x| is_positive(x)).map(double).collect();
```

**Flix**

```flix
xs |> List.filter(isPositive) |> List.map(double)
```

**Scala 3**

```scala
// No pipe operator; chain methods
xs.filter(isPositive).map(double)
```

**Roc**

```roc
xs |> List.keep_if(is_positive) |> List.map(double)
```

**Benitoite**

```text
bind ys <- xs |> List.filter(p: lambda(value) return isPositive(value)) |> List.map(f: lambda(value) return double(value))
```

### Algebraic data types and constructor qualification

Declare a type `Shape` with two constructors, a circle (radius) and a rectangle (width and height), and construct a circle of radius `1.0`.

| Language | Declaration | Constructor in expressions | Constructor in patterns |
|---|---|---|---|
| OCaml | `type shape = Circle of float \| Rect of float * float` | Unqualified (constructors from other modules are `M.Circle`) | Same as expressions |
| F# | `type Shape = \| Circle of float \| Rect of float * float` | Unqualified (`[<RequireQualifiedAccess>]` can require qualification) | Same as expressions |
| Haskell | `data Shape = Circle Double \| Rect Double Double` | Unqualified | Same as expressions |
| Elm | `type Shape = Circle Float \| Rect Float Float` | Unqualified (constructors from other modules are qualified or imported via `exposing`) | Same as expressions |
| Gleam | `pub type Shape { Circle(Float) Rect(Float, Float) }` | Unqualified in the defining module. From other modules, qualified as `shape.Circle` or imported | Same as expressions |
| Rust | `enum Shape { Circle(f64), Rect(f64, f64) }` | `Shape::Circle` (can be omitted with `use Shape::*;`) | Same as expressions |
| Flix | `enum Shape { case Circle(Float64), case Rect(Float64, Float64) }` | Both `Circle` and `Shape.Circle` can be written. Qualification is needed when multiple constructors share a name | Same as expressions |
| Scala 3 | `enum Shape: case Circle(r: Double) …` | `Shape.Circle` (can be omitted with `import Shape.*`) | Same as expressions |
| Roc | `Shape := [Circle(F64), Rect(F64, F64)]` | `Shape.Circle`. Unqualified `Circle` can also be written when the expected type is known | Same as expressions |
| Benitoite | `data Shape … end data` (one constructor per line) | Always `Shape.Circle` | Always `Shape.Circle(r)` |

- Flix and Roc infer the type of an unqualified constructor from the expected type. OCaml chooses the most recently defined type when a constructor's type is not determined ("Constructor qualification and namespaces" in [Language surveys](08-03-language-surveys.md)).
- Benitoite writes constructors unqualified only for single-constructor types whose constructor has the same name as the type (such as `Pair`).
- Haskell and Benitoite start algebraic data type declarations with `data`. OCaml, F#, Elm, and Gleam start with `type`; Rust, Flix, and Scala 3 start with `enum`. Like Haskell, Benitoite uses `type` solely for type aliases ("Type aliases" in [Language surveys](08-03-language-surveys.md)).

**OCaml**

```ocaml
type shape = Circle of float | Rect of float * float
let c = Circle 1.0
```

**F#**

```fsharp
type Shape =
    | Circle of float
    | Rect of float * float

let c = Circle 1.0
```

**Haskell**

```haskell
data Shape = Circle Double | Rect Double Double

c = Circle 1.0
```

**Elm**

```elm
type Shape
  = Circle Float
  | Rect Float Float

c = Circle 1.0
```

**Gleam**

```gleam
pub type Shape {
  Circle(Float)
  Rect(Float, Float)
}

let c = Circle(1.0)
```

**Rust**

```rust
enum Shape {
    Circle(f64),
    Rect(f64, f64),
}

let c = Shape::Circle(1.0);
```

**Flix**

```flix
enum Shape {
    case Circle(Float64),
    case Rect(Float64, Float64)
}

Shape.Circle(1.0)
```

**Scala 3**

```scala
enum Shape:
  case Circle(r: Double)
  case Rect(w: Double, h: Double)

val c = Shape.Circle(1.0)
```

**Roc**

```roc
Shape := [Circle(F64), Rect(F64, F64)]

c = Shape.Circle(1.0)
```

**Benitoite**

```text
data Shape
  Circle(Float)
  Rect(Float, Float)
end data

function unitCircle() -> Shape
  return Shape.Circle(1.0)
end function
```

### Records

Declare a record `Person` with name and age fields, construct a value, read the age, and construct a value with only the age incremented by 1.

| Language | Declaration | Construction | Field access | Updated value | Type distinction |
|---|---|---|---|---|---|
| OCaml | `type person = { name : string; age : int }` | `{ name = …; age = … }` | `p.age` | `{ p with age = … }` | Declared type (whether nominal is stated explicitly is not verified) |
| F# | `type Person = { Name: string; Age: int }` | `{ Name = …; Age = … }` | `p.Age` | `{ p with Age = … }` | Declared type; type is inferred from labels |
| Haskell | `data Person = Person { name :: String, age :: Int }` | `Person { name = …, age = … }` | `age p` (label becomes an accessor function) | `p { age = … }` | Nominal |
| Elm | `type alias Person = { name : String, age : Int }` | `{ name = …, age = … }` | `p.age`, function `.age` | `{ p \| age = … }` | Structural (alias only gives a name) |
| Gleam | `pub type Person { Person(name: String, age: Int) }` | `Person(name: …, age: …)` | `p.age` | `Person(..p, age: …)` | Nominal (constructor of a custom type) |
| Rust | `struct Person { name: String, age: i32 }` | `Person { name: …, age: … }` | `p.age` | `Person { age: …, ..p }` | Nominal |
| Flix | `type alias Person = { name = String, age = Int32 }` | `{ name = …, age = … }` | `p#age` | `{ age = … \| p }` | Structural (row polymorphism) |
| Scala 3 | `case class Person(name: String, age: Int)` | `Person("Ada", 36)` | `p.age` | `p.copy(age = …)` | Nominal |
| Roc | `Person : { name : Str, age : U64 }` | `{ name: …, age: … }` | `p.age` | `{ ..p, age: … }` | Structural (nominal if declared with `:=`) |
| Benitoite | `record Person … end record` (one field per line) | `Person(name: …, age: …)` | `Person.age(p)` | `Person(..p, age: …)` | Nominal |

- Benitoite reads fields with functions in the record's module (`Person.age`) rather than a dot after a value (`p.age`). `p.age` is a syntax error, showing `Person.age(p)` and `p |> Person.age` as suggestions. Construction and update syntax are close to Gleam.
- Haskell allows writing `p.age` with the GHC extension `OverloadedRecordDot`.

**OCaml**

```ocaml
type person = { name : string; age : int }
let p = { name = "Ann"; age = 30 }
let a = p.age
let p2 = { p with age = p.age + 1 }
```

**F#**

```fsharp
type Person = { Name: string; Age: int }
let p = { Name = "Ann"; Age = 30 }
let a = p.Age
let p2 = { p with Age = p.Age + 1 }
```

**Haskell**

```haskell
data Person = Person { name :: String, age :: Int }

p  = Person { name = "Ann", age = 30 }
a  = age p
p2 = p { age = age p + 1 }
```

**Elm**

```elm
type alias Person =
  { name : String, age : Int }

p  = { name = "Ann", age = 30 }
a  = p.age
p2 = { p | age = p.age + 1 }
```

**Gleam**

```gleam
pub type Person {
  Person(name: String, age: Int)
}

let p = Person(name: "Ann", age: 30)
let a = p.age
let p2 = Person(..p, age: p.age + 1)
```

**Rust**

```rust
struct Person { name: String, age: i32 }

let p = Person { name: String::from("Ann"), age: 30 };
let a = p.age;
let p2 = Person { age: p.age + 1, ..p };
```

**Flix**

```flix
type alias Person = { name = String, age = Int32 }

let p = { name = "Ann", age = 30 };
let a = p#age;
let p2 = { age = p#age + 1 | p };
```

**Scala 3**

```scala
case class Person(name: String, age: Int)

val p = Person("Ann", 30)
val a = p.age
val p2 = p.copy(age = p.age + 1)
```

**Roc**

```roc
Person : { name : Str, age : U64 }

p : Person
p = { name: "Ann", age: 30 }
a = p.age
p2 = { ..p, age: p.age + 1 }
```

**Benitoite**

```text
record Person
  name: String
  age: Integer
end record

function older() -> Person
  bind p <- Person(name: "Ann", age: 30)
  bind a <- Person.age(p)
  return Person(..p, age: a + 1)
end function
```

### Names and constructors of `Option` and `Result`

Compare the names and constructors of the type representing presence or absence of a value and the type representing success or failure.

| Language | Optional value type | Constructors | Success/failure type | Constructors | Import |
|---|---|---|---|---|---|
| OCaml | `'a option` | `Some`, `None` | `('a, 'b) result` | `Ok`, `Error` | Not needed |
| F# | `'a option` (`Option<'a>`) | `Some`, `None` | `Result<'T, 'TError>` | `Ok`, `Error` | Not needed (FSharp.Core is opened by default) |
| Haskell | `Maybe a` | `Just`, `Nothing` | `Either a b` | `Left` (failure by convention), `Right` | Not needed (Prelude) |
| Elm | `Maybe a` | `Just`, `Nothing` | `Result error value` | `Ok`, `Err` | Not needed (default imports) |
| Gleam | `Option(a)` | `Some`, `None` | `Result(value, error)` | `Ok`, `Error` | `Result` is built in; for `Option`, import `gleam/option` |
| Rust | `Option<T>` | `Some`, `None` | `Result<T, E>` | `Ok`, `Err` | Not needed (prelude) |
| Flix | `Option[t]` | `Some`, `None` | `Result[e, t]` (failure type first) | `Ok`, `Err` | Documentation examples use them without import (whether in prelude is not verified) |
| Scala 3 | `Option[A]` | `Some`, `None` | `Either[A, B]` | `Left`, `Right` (right is success) | Not needed |
| Roc | — | — | `Try(ok, err)` | `Ok`, `Err` | Not needed (built-in) |
| Benitoite | `Option[T]` | `Option.Some`, `Option.None` | `Result[T, E]` | `Result.Ok`, `Result.Error` | Not needed (prelude) |

- Only Benitoite qualifies constructors with the type name. Benitoite's failure constructor name `Error` is the same as in OCaml, F#, and Gleam.
- Roc has no optional-value type and represents absence with `Try` or ad-hoc tags (Roc tutorial).

**OCaml**

```ocaml
let a : int option = Some 1
let b : (int, string) result = Error "bad"
```

**F#**

```fsharp
let a : int option = Some 1
let b : Result<int, string> = Error "bad"
```

**Haskell**

```haskell
a :: Maybe Int
a = Just 1

b :: Either String Int
b = Left "bad"
```

**Elm**

```elm
a : Maybe Int
a = Just 1

b : Result String Int
b = Err "bad"
```

**Gleam**

```gleam
import gleam/option.{type Option, Some}

let a: Option(Int) = Some(1)
let b: Result(Int, String) = Error("bad")
```

**Rust**

```rust
let a: Option<i32> = Some(1);
let b: Result<i32, String> = Err(String::from("bad"));
```

**Flix**

```flix
let a: Option[Int32] = Some(1);
let b: Result[String, Int32] = Err("bad");
```

**Scala 3**

```scala
val a: Option[Int] = Some(1)
val b: Either[String, Int] = Left("bad")
```

**Roc**

```roc
b : Try(I64, Str)
b = Err("bad")
```

**Benitoite**

```text
bind a: Option[Integer] <- Option.Some(1)
bind b: Result[Integer, String] <- Result.Error("bad")
```

### Error propagation

Using a user function `parse` that converts a string to an integer (returning an error string on failure), write a function `addParsed` that converts two strings to integers and returns their sum. If either conversion fails, return that error as is.

| Language | Syntax | Language syntax? |
|---|---|---|
| OCaml | `let*` (binding operator); open `Result.Syntax` | Binding operators are language syntax (since 4.08); `Result.Syntax` is in the standard library (since 5.4) |
| F# | Chain `Result.bind` | Library function. `let!` in computation expressions is language syntax, but FSharp.Core has no computation expression builder for `Result` |
| Haskell | `do` notation | Language syntax. The `Monad` instance for `Either` is defined in base (not in Haskell 2010 Prelude) |
| Elm | Chain `Result.andThen` | Library function (no syntactic sugar) |
| Gleam | `use x <- result.try(…)` | `use` is language syntax; `result.try` is in the standard library |
| Rust | Postfix `?` | Language syntax; converts error values with `From` |
| Flix | `forM (…) yield …` | Language syntax |
| Scala 3 | `for … yield …` | Language syntax (desugars to `flatMap` and `map`) |
| Roc | Postfix `?` | Language syntax |
| Benitoite | Prefix `try` with `or return` | Language syntax; the bare form is also fixed to mean returning the failure, and error types are not converted automatically |

- Benitoite's `try` is written at the start of an expression and applies to the entire expression to its right (including pipes). There is no postfix `?`; writing `e?` shows `try e or return` as a suggestion ([Error handling](../01-spec/01-09-errors.md)).

- `or return` / `or die` at the same nesting depth terminates the input. `or return` returns the failure, while `or die` used at entry points is a Process.Exit action that prints the cause and exits. The latter does not constrain the enclosing return type and requires Show on the failure type of Result.

**OCaml**

```ocaml
let add_parsed a b =
  let open Result.Syntax in
  let* x = parse a in
  let* y = parse b in
  Ok (x + y)
```

**F#**

```fsharp
let addParsed a b =
    parse a |> Result.bind (fun x ->
    parse b |> Result.bind (fun y -> Ok (x + y)))
```

**Haskell**

```haskell
addParsed :: String -> String -> Either String Int
addParsed a b = do
  x <- parse a
  y <- parse b
  return (x + y)
```

**Elm**

```elm
addParsed : String -> String -> Result String Int
addParsed a b =
  parse a
    |> Result.andThen (\x ->
         parse b
           |> Result.andThen (\y -> Ok (x + y)))
```

**Gleam**

```gleam
import gleam/result

pub fn add_parsed(a: String, b: String) -> Result(Int, String) {
  use x <- result.try(parse(a))
  use y <- result.try(parse(b))
  Ok(x + y)
}
```

**Rust**

```rust
fn add_parsed(a: &str, b: &str) -> Result<i32, String> {
    let x = parse(a)?;
    let y = parse(b)?;
    Ok(x + y)
}
```

**Flix**

```flix
def addParsed(a: String, b: String): Result[String, Int32] =
    forM (x <- parse(a); y <- parse(b)) yield x + y
```

**Scala 3**

```scala
def addParsed(a: String, b: String): Either[String, Int] =
  for
    x <- parse(a)
    y <- parse(b)
  yield x + y
```

**Roc**

```roc
add_parsed = |a, b| {
    x = parse(a)?
    y = parse(b)?
    Ok(x + y)
}
```

**Benitoite**

```text
function addParsed(a: String, b: String) -> Result[Integer, String]
  bind x <- try parse(a) or return
  bind y <- try parse(b) or return
  return Result.Ok(x + y)
end function
```

### Type classes and traits

Declare a type class `Describe` with a method `describe` returning a string describing a value, and implement it for `Shape`.

| Language | Declaration | Implementation | Method call |
|---|---|---|---|
| OCaml | — (written with module signatures and modules) | — | — |
| F# | — (written with .NET interfaces or SRTP constraints) | — | — |
| Haskell | `class Describe a where …` | `instance Describe Shape where …` | `describe s` |
| Elm | — (written with per-type functions) | — | — |
| Gleam | — (written by passing functions as arguments) | — | — |
| Rust | `trait Describe { fn describe(&self) -> String; }` | `impl Describe for Shape { … }` | `s.describe()` |
| Flix | `trait Describe[a] { … }` | `instance Describe[Shape] { … }` | Not verified |
| Scala 3 | `trait Describe[A]:` (declares extension methods) | `given Describe[Shape]:` | `s.describe` |
| Roc | No declaration; methods are placed in `.{ … }` on nominal types, and required methods are written with `where` | Same as left | `s.describe()` |
| Benitoite | `trait Describe[T] … end trait` | `implement Describe[Shape] … end implement` | `Describe.describe(s)` |

- Gleam explicitly states in its documentation that it has no type classes ("Use" in the Language Tour). Elm does not allow users to define type classes and has only constrained type variables (`number`, `comparable`, etc.) for built-in operators (Official Guide). That OCaml and F# do not have type classes follows from the absence of a type class section in their language references.
- The alternatives to type classes (OCaml modules, F# interfaces) are not presented by those languages' documentation as replacements for type classes.
- Benitoite calls methods qualified with the type class name. Type parameter constraints on functions are written `[T: Describe]`, with multiple constraints joined by `&`.

**OCaml**

```ocaml
(* No type classes; written with a module signature and module *)
module type DESCRIBE = sig type t val describe : t -> string end
module Shape_describe : DESCRIBE with type t = shape = struct
  type t = shape
  let describe = function Circle _ -> "circle" | Rect _ -> "rect"
end
```

**F#**

```fsharp
// No type classes; written with an interface
type IDescribe =
    abstract Describe: unit -> string

type Shape =
    | Circle of float
    | Rect of float * float
    interface IDescribe with
        member this.Describe() =
            match this with Circle _ -> "circle" | Rect _ -> "rect"
```

**Haskell**

```haskell
class Describe a where
  describe :: a -> String

instance Describe Shape where
  describe (Circle _) = "circle"
  describe (Rect _ _) = "rect"
```

**Elm**

```elm
-- No type classes; written with per-type functions
describe : Shape -> String
describe shape =
  case shape of
    Circle _ -> "circle"
    Rect _ _ -> "rect"
```

**Gleam**

```gleam
// No type classes; written with per-type functions, passing functions as arguments if needed
pub fn describe(shape: Shape) -> String {
  case shape {
    Circle(_) -> "circle"
    Rect(_, _) -> "rect"
  }
}
```

**Rust**

```rust
trait Describe {
    fn describe(&self) -> String;
}

impl Describe for Shape {
    fn describe(&self) -> String {
        match self {
            Shape::Circle(_) => String::from("circle"),
            Shape::Rect(_, _) => String::from("rect"),
        }
    }
}
```

**Flix**

```flix
trait Describe[a] {
    pub def describe(x: a): String
}

instance Describe[Shape] {
    pub def describe(s: Shape): String = match s {
        case Shape.Circle(_)  => "circle"
        case Shape.Rect(_, _) => "rect"
    }
}
```

**Scala 3**

```scala
trait Describe[A]:
  extension (a: A) def describe: String

given Describe[Shape]:
  extension (s: Shape) def describe: String = s match
    case Shape.Circle(_)  => "circle"
    case Shape.Rect(_, _) => "rect"
```

**Roc**

```roc
Shape := [Circle(F64), Rect(F64, F64)].{
    describe : Shape -> Str
    describe = |s| match s {
        Circle(_) => "circle"
        Rect(_, _) => "rect"
    }
}
```

**Benitoite**

```text
trait Describe[T]
  function describe(x: T) -> String
end trait

implement Describe[Shape]
  function describe(x: Shape) -> String
    return match x with
      case Shape.Circle(_) -> "circle"
      case Shape.Rect(_, _) -> "rectangle"
    end match
  end function
end implement
```

### Effects and effect handlers

Write a function that outputs one line and compare how side effects appear in the function's type. In languages where users can define effects, declare an effect `Log` with an operation `write` and write a handler that handles `write` by outputting the line.

| Language | Type of output function | User-defined effects | Handler | Resuming continuation |
|---|---|---|---|---|
| OCaml | Does not appear (`print_endline : string -> unit`) | `type _ Effect.t += …`, `perform` | `match … with effect E, k -> …` (since 5.3) | At most once (`continue`, `discontinue`) |
| F# | Does not appear | — | — | — |
| Haskell | `IO` type (`putStrLn :: String -> IO ()`) | — (not in the language) | — | — |
| Elm | No output function; effects are passed to the runtime as `Cmd`/`Sub` values | — (interop with JavaScript uses `port`) | — | — |
| Gleam | Does not appear (`io.println` has `-> Nil`) | — | — | — |
| Rust | Does not appear | — | — | — |
| Flix | `\ IO` | `eff Log { def write(…): Unit }` | `run { … } with handler Log { … }` | Multiple times allowed |
| Scala 3 | Does not appear (capture checking is an experimental feature) | — | — | — |
| Roc | `=>` in function types (convention of ending the name with `!`) | — | — | — |
| Benitoite | `uses Console.Write` | `effect Log … end effect` | `handle … with case write(message) -> … end handle` | At most once (`resume`) |

- OCaml does not statically check unhandled effects and raises `Effect.Unhandled` at runtime (effects in the OCaml manual). Flix and Benitoite write effects in function types and check unhandled effects through types.
- Built-in effects in Flix such as `IO` cannot be handled with handlers (primitive-effects in The Flix Book). Benitoite's built-in effects (such as `Console.Write` and `File.Read`), except `State`, can be handled with handlers so operations can be substituted in tests ("User-defined effects and handlers (first release)" in [Effects](../01-spec/01-07-effects.md)).
- All side effects in Roc are supplied by the platform. The Language Reference notes that Roc does not have effect polymorphism like languages with algebraic effects.
- In Benitoite, an effect is declared in a module, and its operations are functions of the module. Handlers are deep handlers and can resume a continuation at most once.

**OCaml**

```ocaml
let greet () = print_endline "hello"

open Effect
open Effect.Deep
type _ Effect.t += Write : string -> unit t
let work () = perform (Write "hello")
let run f =
  match f () with
  | v -> v
  | effect (Write msg), k -> print_endline msg; continue k ()
```

**F#**

```fsharp
// Side effects do not appear in types; no effect handlers
let greet () = printfn "%s" "hello"
```

**Haskell**

```haskell
-- Side effects are represented by the IO type; no effect handlers in the language
greet :: IO ()
greet = putStrLn "hello"
```

**Elm**

```elm
-- No output function; JavaScript interop is declared with port
port time : Float -> Cmd msg
```

**Gleam**

```gleam
// Side effects do not appear in types; no effect handlers
import gleam/io

pub fn greet() -> Nil {
  io.println("hello")
}
```

**Rust**

```rust
// Side effects do not appear in types; no effect handlers
fn greet() {
    println!("hello");
}
```

**Flix**

```flix
def greet(): Unit \ IO = println("hello")

eff Log {
    def write(message: String): Unit
}

def work(): Unit \ Log = Log.write("hello")

def main(): Unit \ IO =
    run {
        work()
    } with handler Log {
        def write(msg, k) = { println(msg); k() }
    }
```

**Scala 3**

```scala
// Side effects do not appear in types; no effect handlers
def greet(): Unit = println("hello")
```

**Roc**

```roc
# Effectful functions are denoted with =>; no effect handlers
greet! : Str => {}
greet! = |name| echo!("Hello, ${name}!")
```

**Benitoite**

```text
import Benitoite.Unofficial.IO.Console

effect Log
  function write(message: String) -> Unit
end effect

function greet(name: String) -> Unit uses Console.Write
  Console.writeLine("Hello, ${name}")
end function

function work(items: List[String]) -> Integer uses Log
  write("items: ${List.length(items)}")
  return List.length(items)
end function

function main() -> Unit uses Console.Write
  bind count <- handle
    work(["a", "b"])
  with
    case write(message) ->
      Console.writeLine(message)
      resume(())
  end handle
  Console.writeLine(Integer.toString(count))
end function
```

### Modules and imports

Import another module, use it with a qualified name, and give it an alias.

| Language | Import | Alias | Unqualified import | Files and modules |
|---|---|---|---|---|
| OCaml | No import statement (referenced by module name) | `module L = List` | `open M`, `let open M in e`, `M.(e)` | File `a.ml` is module `A` |
| F# | `open` (namespaces and modules) | `module X = …` (cannot be used for namespaces) | `open` | A file without a declaration becomes a module named after the file |
| Haskell | `import M`, `import qualified M` | `as` | `import M` allows unqualified use (qualified use is also allowed) | Not specified by Haskell 2010 Report |
| Elm | `import M` | `as` | `exposing (…)` | Module name matches file path |
| Gleam | `import gleam/io` | `as` | `.{…}` | A file is a module; its name is determined by its path |
| Rust | `mod` declaration loads a file; `use` imports names | `as` | `use`, `*` | `mod m;` loads `m.rs` |
| Flix | `mod` declares a module; `use` imports names | `use M.{x => y}` (member renaming) | `use M.x` (no wildcard) | Not verified |
| Scala 3 | `import` | `as` | `import m.*` | Files are not modules (`package` and `object`) |
| Roc | `import Color` | `as` | `exposing [...]` | `.roc` files are modules |
| Benitoite | `import Lib.Text` | `as` | — (always qualified) | A file is a module; its name is determined by its path from the root directory |

- Among the compared languages, only Benitoite has no form of import that uses names from an imported module unqualified ("Modules and imports (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)).
- Benitoite makes top-level declarations private by default, exposing only those marked `public`. Gleam (`pub`), Rust (`pub`), and Flix (`pub`) are also private by default.

**OCaml**

```ocaml
let ys = List.map double xs
module L = List
let zs = L.map double xs
open List
```

**F#**

```fsharp
open System.IO
let ys = List.map double xs
```

**Haskell**

```haskell
import qualified Data.Map as M   -- Written as M.lookup
import Data.List (sortBy)        -- Used unqualified as sortBy
```

**Elm**

```elm
import List as L                  -- Written as L.map
import Maybe exposing (Maybe(..)) -- Used unqualified as Just
```

**Gleam**

```gleam
import gleam/io
import gleam/string as text

io.println(text.reverse("abc"))
```

**Rust**

```rust
mod shapes;                     // Loads shapes.rs as module shapes
use std::collections::HashMap;  // Imports a name
use std::io as stdio;           // Alias
```

**Flix**

```flix
mod Math {
    pub def sum(x: Int32, y: Int32): Int32 = x + y
}

use Math.sum;
```

**Scala 3**

```scala
import scala.collection.mutable as mut   // Written as mut.Map
import scala.math.{max, min}             // Used unqualified
```

**Roc**

```roc
import Color as CC                    # Written as CC.to_str
import Color exposing [to_str]        # Used unqualified
```

**Benitoite**

```text
import Lib.Text
import Lib.Geometry.Shape as GShape
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  Console.writeLine(Text.slug("Hello World"))
end function
```

### Block delimiters and statement separators

Write a function that binds twice its argument to a local name and returns `0` if negative or that value otherwise, comparing how blocks and statements are delimited.

| Language | Block delimiter | Statement/expression separator | Significance of indentation |
|---|---|---|---|
| OCaml | `let … in`, `begin … end`, parentheses; `match` has no closing keyword | `;` (sequence of expressions) | Not significant |
| F# | Indentation (`in`, `begin … end`, `done` in verbose syntax) | Line break (`;` when written on one line) | Significant (off-side rule) |
| Haskell | Layout (after `where`, `let`, `do`, `of`) or `{ ; }` | Line break (layout) or `;` | Significant |
| Elm | Indentation; aligns `let` definitions and `case` branches | Line break | Significant |
| Gleam | `{ }` | Not verified (documentation examples separate with line breaks and do not use `;`) | Not verified |
| Rust | `{ }` | `;`; the value of a block is a trailing expression without `;` | Not significant |
| Flix | `{ }`; function body is the expression after `=` | `;` | Not verified |
| Scala 3 | `{ }` or indentation; indentation after `:` starts a region and may be closed with `end` | Line break (`;` is inferred) | Significant (when braces are omitted) |
| Roc | `{ }` | Line break (explicit rule not verified) | Not verified |
| Benitoite | `end` with construct name (`end function`, `end if`, etc.) | Line break | Not significant |

- Benitoite does not enclose blocks in braces; constructs with blocks start with a keyword and close with `end` followed by the construct's name. When a closing keyword does not match the construct being closed (such as closing `if` with `end match`), it is a syntax error, and the diagnostic reports which construct to close ("Blocks and statements" in [Syntax](../01-spec/01-02-syntax.md)).
- Whether a line break acts as a statement separator in Benitoite is determined by lexical structure rules, and indentation has no meaning ("Line breaks as separators" in [Lexical structure](../01-spec/01-01-lexical.md)).

**OCaml**

```ocaml
let f x =
  let y = x * 2 in
  if y < 0 then 0 else y
```

**F#**

```fsharp
let f x =
    let y = x * 2
    if y < 0 then 0 else y
```

**Haskell**

```haskell
f x =
  let y = x * 2
  in if y < 0 then 0 else y
```

**Elm**

```elm
f x =
  let
    y = x * 2
  in
  if y < 0 then 0 else y
```

**Gleam**

```gleam
fn f(x: Int) -> Int {
  let y = x * 2
  case y < 0 {
    True -> 0
    False -> y
  }
}
```

**Rust**

```rust
fn f(x: i32) -> i32 {
    let y = x * 2;
    if y < 0 { 0 } else { y }
}
```

**Flix**

```flix
def f(x: Int32): Int32 =
    let y = x * 2;
    if (y < 0) 0 else y
```

**Scala 3**

```scala
def f(x: Int): Int =
  val y = x * 2
  if y < 0 then 0 else y
```

**Roc**

```roc
f = |x| {
    y = x * 2
    if y < 0 0 else y
}
```

**Benitoite**

```text
function f(x: Integer) -> Integer
  bind y <- x * 2
  return if y < 0 then 0 else y end if
end function
```

### Comments and documentation comments

Compare line comments, multiline comments, and declaration and module documentation comments.

| Language | Line comment | Multiline comment | Nesting | Declaration docs | Module docs |
|---|---|---|---|---|---|
| OCaml | — | `(* … *)` | Supported | `(** … *)` (immediately before or after an item) | First `(** … *)` in the file |
| F# | `//` | `(* … *)` | Supported | `///` (XML docs) | `///` placed before the module declaration |
| Haskell | `--` | `{- … -}` | Supported | `-- \|` (before), `-- ^` (after) | `{-\| … -}` before `module` |
| Elm | `--` | `{- … -}` | Supported | `{-\| … -}` (before declaration) | `{-\| … -}` after the `module` line (items listed with `@docs`) |
| Gleam | `//` | — | — | `///` | `////` |
| Rust | `//` | `/* … */` | Supported | `///`, `/** … */` | `//!`, `/*! … */` |
| Flix | `//` | `/* … */` | Supported | `///` | Not verified |
| Scala 3 | `//` | `/* … */` | Supported | `/** … */` (Scaladoc) | Not verified |
| Roc | `#` | — | — | `##` | Not verified |
| Benitoite | `//` | — | — | `///` | `//!` |

- Benitoite does not provide multiline comment syntax so as not to add duplicate syntax with the same role ("Comments" in [Lexical structure](../01-spec/01-01-lexical.md)). Documentation comment syntax is the same as Rust's `///` and `//!`.
- Gleam and Roc also do not have multiline comments (Gleam cheatsheet; comments-and-docs in the Roc Language Reference).

**OCaml**

```ocaml
(* comment (* nested *) *)

(** Adds two integers. *)
let add x y = x + y
```

**F#**

```fsharp
// line comment
(* block (* nested *) comment *)

/// Adds two integers.
let add x y = x + y
```

**Haskell**

```haskell
-- line comment
{- block comment {- nested -} -}

-- | Adds two integers.
add :: Int -> Int -> Int
add x y = x + y
```

**Elm**

```elm
-- line comment
{- block comment {- nested -} -}

{-| Adds two integers. -}
add : Int -> Int -> Int
add x y = x + y
```

**Gleam**

```gleam
//// Module documentation.

/// Adds two integers.
pub fn add(a: Int, b: Int) -> Int {
  // line comment
  a + b
}
```

**Rust**

```rust
//! Module documentation.

/// Adds two integers.
fn add(a: i32, b: i32) -> i32 {
    // line comment
    /* block comment /* nested */ */
    a + b
}
```

**Flix**

```flix
/// Adds two integers.
def add(x: Int32, y: Int32): Int32 =
    // line comment
    /* block comment /* nested */ */
    x + y
```

**Scala 3**

```scala
/** Adds two integers. */
def add(x: Int, y: Int): Int =
  // line comment
  /* block comment /* nested */ */
  x + y
```

**Roc**

```roc
## Adds two integers.
add = |a, b| {
    # line comment
    a + b
}
```

**Benitoite**

```text
//! Module description.

/// Adds two integers.
function add(x: Integer, y: Integer) -> Integer
  // A line comment.
  return x + y
end function
```

### Summary of Benitoite's syntax choices

For each construct compared in the sections above, the table shows Benitoite's syntax and the languages with identical or similar syntax.

| Construct | Benitoite syntax | Languages with identical or similar syntax |
|---|---|---|
| Keyword spelling | Unabbreviated English words (`function`, `public`, `implement`, `lambda`) | — (all compared languages use short keywords such as `fn`, `def`, `let`) |
| Function type annotations | Required on top-level functions | Flix |
| Return type position | After `->`; function types also use `->` | Gleam, Rust (Haskell, Elm, and Roc place it after the final `->` in type annotations) |
| Returning a value | Write `return` | — (all compared languages return the value of the body expression) |
| Function application | Parentheses and commas; no currying | Gleam, Rust, Scala 3, Roc |
| Local bindings | `bind x <- e`; only when hiding a visible local name is `shadow x <- e` written | — (compared languages rebind with the same keyword or prohibit shadowing) |
| Blocks | Closed with `end` followed by the construct name | — (Scala 3 allows optional `end`) |
| Conditionals | `if … then … else … end if` | OCaml, F#, Haskell, Elm, Scala 3 (except `end if`) |
| Pattern-matching expressions | `match … with case pattern -> … end match` | OCaml, F# (`match … with`); Flix, Scala 3 (leading `case` on branches); OCaml, F#, Haskell, Elm, Gleam (`->` on branches) |
| Guards | `if` after the branch pattern | Gleam, Rust, Flix, Scala 3, Roc |
| Operators | `=`, `<>`, `and`, `or`, `not`, `div`, `mod` | — (not compared in this chapter; syntax of Pascal-family languages is in "Pipes, dot notation, and operators in Pascal-family languages" in [Language surveys](08-03-language-surveys.md)) |
| Lambdas | `lambda(x) … end lambda` | — |
| Partial application | Placeholder `_` | Gleam, Scala 3 |
| Pipes | `\|>` adds the left-hand value as the first argument; parenthesizing the right-hand side yields `e(x)` | Gleam, Roc |
| Dot | Restricted to module and type-name qualification; no method calls on values | OCaml, Haskell, Elm (dots after values are used for record fields) |
| Algebraic data type declarations | `data … end data`; `type` is restricted to type aliases | Haskell |
| Constructors | Qualified with the type name (`Shape.Circle`, `Option.Some`) | Rust, Scala 3 (constructors of user-defined types) |
| Records | `record`; constructed with named arguments, updated with `..`, accessed with functions | Gleam (construction and update) |
| Tuples | `Pair`, `Triple`; no parenthesized tuples | — |
| Error propagation | Prefix `try` | — (Rust and Roc use postfix `?`) |
| Type classes | `trait … end trait`, `implement … end implement`; methods are called qualified with the type class name | Haskell, Rust, Flix, Scala 3 |
| Effects | Written in function types with `uses`; called in direct style | Flix (`\ IO`) |
| Effect handlers | `handle … with case operation(args) -> … resume(value) … end handle`; resumed at most once | OCaml 5 (resumed at most once), Flix (deep handlers) |
| Imports | Imported by name and always qualified | Gleam, Elm (recommend qualification) |
| Comments | `//` only; docs use `///` and `//!` | Rust (documentation comments), Gleam (no multiline comments) |

The choices that differ most from the compared languages are writing `return`, closing blocks with `end <construct name>`, distinguishing bindings that hide names with `shadow`, always qualifying constructors, always qualifying imported names, and prefix `try`. How accurately LLMs can generate these constructs has not finished being measured in the first release (TODO-017 in docs/todo).
