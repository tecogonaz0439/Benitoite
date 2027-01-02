# Syntax

## Purpose and scope

This chapter specifies the rules for assembling programs, declarations, expressions, patterns, and types from sequences of tokens. It covers the grammar (EBNF), operator precedence and associativity, blocks and statements, dot notation and pipes, and placeholders for partial application.

The semantics of syntactic constructs (typing and evaluation) are specified in their respective chapters. This chapter specifies only which token sequences form valid syntax and how syntactic sugar expands.

This chapter specifies the syntax of the first release. The core grammar is shown in "Grammar", and the constructs added to it (modules and imports, records, string interpolation, type classes, `try`, explicit laziness, resource scopes, effect declarations and handlers, attributes, pattern extensions, constants, type aliases, and documentation comments) are written in sections whose headings carry `(first release)`. The full grammar is collected in "Full first-release grammar". Constructs not specified in this chapter are excluded from the first release ("Syntax excluded from the first release" below).

## Background

Tokens follow [Lexical structure](01-01-lexical.md). `NL` in the grammar denotes the newline token `NEWLINE` emitted by "Line breaks as separators" in [Lexical structure](01-01-lexical.md).

Four points of the surface syntax skeleton are [Decision]: dots are restricted to qualification by module and type names, and dots after values are not allowed; top-level functions must always carry type signatures; statements are separated by line breaks; functions are applied in the form `f(x: x, y: y)` and are not curried. Writing operations with external effects in direct style and writing effects with `uses` on function types are also [Decision]. Closing blocks with `end` followed by the construct name, `lambda`, `if ... then`, operator spelling, `->` for return types, `bind` and `shadow`, `data`, and `match ... with` are also [Decision]. The remaining concrete rules of the core grammar are [Provisional]. The certainty of rules in sections carrying `(first release)` follows the marker attached to each section.

## Specification

### EBNF notation

The grammar is written in the following notation:

| Notation | Meaning |
|---|---|
| `"function"` | That token |
| `A B` | `A` followed by `B` |
| `A \| B` | `A` or `B` |
| `[ A ]` | Optional `A` |
| `{ A }` | Zero or more repetitions of `A` |
| `( A )` | Grouping |
| `LowerIdent`, `UpperIdent`, `IntLit`, `FloatLit`, `DecimalLit`, `StringLit`, `CharLit` | Lowercase identifier, uppercase identifier, integer literal, floating-point literal, `Decimal` literal, string literal, and character literal from [Lexical structure](01-01-lexical.md). `StringLit` is a string literal without string interpolation |
| `NL` | The newline token (`NEWLINE`) from [Lexical structure](01-01-lexical.md) |
| `StrStart`, `StrMid`, `StrEnd` | Tokens produced by splitting a string literal with string interpolation in [Lexical structure](01-01-lexical.md) (interpolation start, middle, and end) |
| `(* ... *)` | Grammar comment; not part of the rule |
| `X = ... \| A` | Used in sections carrying `(first release)`. Keeps all previously specified alternatives of `X` and adds alternative `A` |

Rules written without `...` in those sections replace the rule of the same name. The complete grammar is collected in "Full first-release grammar" below.

`LowerIdent` and `UpperIdent` exclude the 37 keywords of [Lexical structure](01-01-lexical.md). `die` is a keyword and can be used only as the failure action of `try`; it cannot be used as a name or standalone expression. `fn`, `pub`, `impl`, and `mut` are ordinary identifiers and cannot be used as abbreviations for declaration or lambda keywords.

List-like constructs use the following two helper rules. Elements inside parentheses or square brackets are comma-separated and allow a trailing comma. Elements inside blocks (statements, constructors in type declarations, record fields, and so on) are separated by line breaks.

```text
CommaList(X) = [ X { "," X } [ "," ] ] .
LineList(X)  = [ NL ] [ X { NL X } [ NL ] ] .
```

### Grammar

[Provisional] The core grammar is as follows. The first-release grammar adds to it the rules from the sections carrying `(first release)`, shown in full in "Full first-release grammar" below.

```text
Program     = LineList(TopItem) .
TopItem     = FnDecl | DataDecl | AliasDecl .

(* Function declarations *)
FnDecl      = "function" LowerIdent [ FnTypeParams ] "(" CommaList(Param) ")"
              "->" Type [ Uses ] Body "end" "function" .
FnTypeParams = "[" FnTypeParam { "," FnTypeParam } [ "," ] "]" .
FnTypeParam = [ "effect" ] UpperIdent .
TypeParams  = "[" UpperIdent { "," UpperIdent } [ "," ] "]" .
Param       = LowerIdent ":" Type .
Uses        = "uses" UpperIdent { "," UpperIdent } .

(* Type declarations *)
DataDecl    = "data" UpperIdent [ TypeParams ] LineList(Variant) "end" "data" .
AliasDecl   = "type" UpperIdent [ TypeParams ] [ ValueParams ] "=" Type .
ValueParams = "(" CommaList(Param) ")" .
Variant     = UpperIdent [ "(" CommaList(Type) ")" ] .

(* Types *)
Type        = UpperIdent [ TypeArgs ] [ TypeValueArgs ] | OtherType | RefinedType .
TypeArgs    = "[" Type { "," Type } [ "," ] "]" .
OtherType   = "function" "(" CommaList(NamedType) ")" "->" Type [ Uses ]
            | "(" Type ")" .
TypeValueArgs = "(" CommaList(TypeValueArg) ")" .
TypeValueArg  = [ LowerIdent ":" ] Expr .
RefinedType = "refinement" "(" LowerIdent ":" Type ")" "where" Expr [ "end" "refinement" ] .
              (* "where" is the lowercase identifier where; "Refinement types" specifies where Expr ends *)

(* Statement sequences and statements *)
Body        = LineList(Stmt) .
Stmt        = BindStmt | Expr .
BindStmt    = ( "bind" | "shadow" ) ( LowerIdent | "_" ) [ ":" Type ] "<-" Expr .

(* Expressions *)
Expr        = "return" Expr
            | PipeExpr .
PipeExpr    = OrExpr { "|>" OrExpr } .
OrExpr      = AndExpr { "or" AndExpr } .
AndExpr     = CmpExpr { "and" CmpExpr } .
CmpExpr     = AddExpr [ CmpOp AddExpr ] .
CmpOp       = "=" | "<>" | "<" | "<=" | ">" | ">=" .
AddExpr     = MulExpr { ( "+" | "-" ) MulExpr } .
MulExpr     = UnaryExpr { ( "*" | "/" | "div" | "mod" ) UnaryExpr } .
UnaryExpr   = ( "-" | "not" ) UnaryExpr | CallExpr .
CallExpr    = Primary { "(" CommaList(Arg) ")" } .
Arg         = [ LowerIdent ":" ] ( Expr | "_" ) .
NamedType   = LowerIdent ":" Type .
Primary     = Literal
            | Name
            | "(" ")"
            | "(" Expr ")"
            | "[" CommaList(Expr) "]"
            | IfExpr
            | MatchExpr
            | Lambda
            | "block" Body "end" "block" .
Literal     = IntLit | FloatLit | StringLit | CharLit | "true" | "false" .
Name        = LowerIdent
            | UpperIdent
            | UpperIdent "." ( LowerIdent | UpperIdent ) .

IfExpr      = "if" Expr "then" Body { "else" "if" Expr "then" Body } [ "else" Body ] "end" "if" .
MatchExpr   = "match" Expr "with" [ NL ] Arm { NL Arm } [ NL ] "end" "match" .
Arm         = "case" Pattern "->" ArmBody .
ArmBody     = Stmt { NL Stmt } .
Lambda      = LambdaHeader ( Body "end" "lambda" | ShortBody ) .
LambdaHeader = "lambda" "(" CommaList(LambdaParam) ")" [ "->" LambdaResult [ Uses ] ] .
LambdaResult = UpperIdent [ TypeArgs ] | OtherType | RefinedType .
ShortBody   = Stmt . (* Keep the entire lambda on one physical line, leaving outer delimiters *)
LambdaParam = LowerIdent [ ":" Type ] .

(* Patterns *)
Pattern     = "_"
            | LowerIdent
            | [ "-" ] IntLit
            | StringLit
            | CharLit
            | "true" | "false"
            | "(" ")"
            | UpperIdent [ "." UpperIdent ] [ "(" CommaList(Pattern) ")" ] .
```

Value arguments follow the bracketed type arguments, or the type name if it has no type arguments. As in calls, positional and named arguments must not be mixed, and two or more arguments must all be named. A partial-application placeholder `_` is not allowed as a direct value argument. A refinement binder is a lowercase identifier. The predicate has the syntax of `Expr`. The [Type system](01-06-type-system.md) specifies which predicates are allowed. The long and short forms of a refinement type and where its predicate ends are specified in "Refinement types" below.

Each `UpperIdent` in `Uses` is either an effect name or an effect variable declared with `effect` in the function's type parameter list. Effect names are specified in [Effects](01-07-effects.md). Type parameters of type declarations cannot carry `effect`. Rules for effect variables are specified in [Type system](01-06-type-system.md).

[Decision] A type can be enclosed in parentheses; a parenthesized type denotes the same type as the unparenthesized type. `uses` attaches to the immediately preceding innermost function type, and the comma-separated list after `uses` is parsed as long as possible (longest match). An uppercase name in this list that is not an effect is a name-resolution error. The `uses` list closes before a lowercase parameter name of the next parameter of an enclosing function type. When an unqualified name at the second or later position in the list is immediately followed by `[` (such as `List[Integer]`), that form cannot appear in a `uses` list and is a syntax error, with a diagnostic likewise suggesting parenthesizing the function type.

```text
function(action: (function() -> Unit uses Console.Write), count: Integer) -> Unit // Example of a function type
function f() -> (function() -> Integer uses Console.Write) uses Console.Write ... end function // When the return type is a function type with uses
```

The first line names the parameters of a function type and parenthesizes the inner function type. If the parentheses around the return type on the second line are removed, in `function f() -> function() -> Integer uses Console.Write ... end function` the `uses Console.Write` attaches to the return type (the inner function type), leaving `f` itself pure.

### Programs and declarations

[Provisional] In the core grammar, a program is a single source file containing function declarations and type declarations at the top level. Syntax for multi-file programs and other declarations allowed at the top level are specified in "Modules and imports (first release)" and subsequent sections below. Expressions and `bind`/`shadow` cannot appear at the top level. The function that begins program execution (entry point) is specified in [Evaluation semantics](01-08-evaluation.md). Name scopes (cross-references among top-level declarations, shadowing of local bindings, and so on) are specified in [Names, scope, and modules](01-03-names-modules.md).

[Decision] A top-level function declaration must write the types of all parameters and the return type. The return type is written after `->` following the parameter list. A function returning no value also writes `-> Unit`. Function types likewise write the return type after `->` (`function(x: Integer) -> Integer`). Writing the return type after `:` (`function double(x: Integer): Integer`) is a syntax error, and the diagnostic suggests writing `->`. Functions with external effects write `uses` and effect names after the return type. Functions without `uses` are pure.

[Decision] In a function, method, or operation declaration, an opening parenthesis on the same physical line immediately after a result type name or its bracketed type arguments starts value arguments to the type. When the declaration has a body, a body beginning with `(` in this position must start on the next line. After a `uses` clause, `(` can start the body. A lambda instead treats `(` after the outermost result type name or its type arguments as the start of the body. To supply value arguments there, parenthesize the type as in `-> (Bounded(n))`.

[Provisional] A C-style brace function declaration `fn f(x: Integer) -> Integer { ... }` is a syntax error, and the diagnostic suggests `function f(x: Integer) -> Integer ... end function` (for `fn(x) { ... }` lambdas, see "Lambdas").

[Provisional] Qualifying the name in a function declaration with a module name (`function List.map(...)`) is a syntax error, and the diagnostic suggests removing the qualification. The same applies to method and operation declaration names. The module to which a function belongs is determined by the file containing its declaration ("Modules and imports (first release)" below).

```text
function double(x: Integer) -> Integer
  return x * 2
end function

function greet(name: String) -> Unit uses IO
  bind message <- "Hello, " + name
  Console.writeLine(message)
end function
```

`uses IO` in `greet` is shorthand notation for effects. Because `IO` is not an effect name, `uses IO` is an error in real scripts ("Built-in effects" in [Effects](01-07-effects.md)); write `import Benitoite.Unofficial.IO.Console` and `uses Console.Write`. Every example in this chapter that writes `uses IO` should be read with the same substitution.

Library names used in examples in this chapter (such as `Console.writeLine`) are illustrative placeholders for showing syntax; actual APIs are specified in [Standard library](../03-interop/03-06-stdlib.md).

A function with type parameters lists them in `[ ]` after the function name. Type parameters are uppercase identifiers. Effect variables are written in the same list prefixed with `effect` ([Type system](01-06-type-system.md)).

```text
function getOr[A](opt: Option[A], default: A) -> A
  return match opt with
    case Option.Some(x) -> x
    case Option.None -> default
  end match
end function
```

[Decision] An algebraic data type declaration (type declaration) begins with `data Name` and ends with `end data`. `type` is used solely for type aliases ("Type aliases (first release)" below). A type declaration lists data constructors one per line. Arguments of data constructors are positional and unnamed; named fields are handled by records.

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

A constructor with no arguments is declared without parentheses. Writing empty parentheses in a declaration (`Leaf()`) is an error ([Algebraic data types and pattern matching](01-05-data-types.md)).

### Blocks and statements

[Decision] A block is a sequence of statements separated by line breaks. The bodies of function declarations and lambdas, branches of `if` and `match`, bodies of `with`, `lazy`, `handle`, and `block`, and clauses of `handle` are blocks. Blocks are not enclosed in braces; constructs with blocks start with a keyword and close with `end` followed by that construct's name (`end function`, `end lambda`, `end if`, `end match`, and so on). A statement is either a binding via `bind` or `shadow` (a binding statement) or an expression. A line break immediately after `return` separates statements regardless of brackets or the next line's token ("Line breaks as separators" in [Lexical structure](01-01-lexical.md)).

When a closing keyword does not match the construct being closed (such as closing `if` with `end match`), it is a syntax error and the diagnostic indicates which construct should be closed. When an LLM writes a block with braces (`{` and `}` are rejected symbols; "Operators and delimiters" in [Lexical structure](01-01-lexical.md)), the diagnostic suggests closing the block with `end` and the construct name.

- If the last statement of a block is an expression, that expression's value is the value of the block. If the last statement is a binding statement or the block is empty, the block's value is `Unit`.
- Any expression in a position other than the last statement (an expression statement) must have type `Unit`; this is checked by type checking ([Type system](01-06-type-system.md)). To discard a value, write `bind _ <- expr`.
- The body blocks of function declarations and lambdas return values with `return` ("`return`" below). Even the last statement of a body block is treated as an expression statement, so any non-`return` expression must have type `Unit`.

Restricting expression statements to type `Unit` catches accidentally discarded computed values and misplaced line breaks ("Line breaks as separators" in [Lexical structure](01-01-lexical.md)) before execution.

[Decision] A binding statement binds the value of the expression on the right of `<-` to a name or `_`. Write `bind x <- e` when binding a name not visible as a local name at that position, and `shadow x <- e` when hiding a visible local name. The rules for which keyword is allowed are specified in "Shadowing" in [Names, scope, and modules](01-03-names-modules.md). A type annotation can be written as `bind x: Integer <- e` and is inferred when omitted. Besides a name or `_`, the left-hand side of a binding statement can hold an irrefutable pattern ("Tuples and `bind`/`shadow` patterns (first release)" below). To branch on values, use `match`.

[Decision] When `Benitoite.StringBuilder`, `Benitoite.ListBuilder`, or `Benitoite.BytesBuilder` is explicitly imported, `bind b: StringBuilder <- StringBuilder.new()`, `bind xs: ListBuilder[T] <- ListBuilder.new()`, and `bind bs: BytesBuilder <- BytesBuilder.new()` are dedicated local declarations. Both the type annotation and the direct `new()` call are required, and they are not treated as ordinary type-inferred bindings. Even when written as the last statement, the block's value is `Unit`, and the dedicated declaration itself has no `State` effect. First-class use, placeholders, and piping of dedicated operations are disallowed. Detailed contracts are specified in [Type system](01-06-type-system.md#function-local-builders).

Writing another language's binding form `let x = e` at the start of a statement is a syntax error, and the diagnostic suggests `bind x <- e` (or `shadow x <- e` if the name is visible as a local name). `let` is not a keyword.

### Block expressions

[Decision] `block stmts end block` is an expression and can appear anywhere an expression can appear, such as the right-hand side of a binding, an argument, a list element, a branch, or the right-hand side of `return`. Its precedence with respect to calls and operators is the same as other primaries. Statement separation, taking the last expression as value, `Unit` for empty or trailing-binding blocks, and requiring `Unit` for intermediate expression statements follow "Blocks and statements". Local function declarations cannot be written inside it.

```text
function greeting(loud: Boolean) -> String
  bind text <- block
    bind word <- "hello"
    if loud then word + "!" else word end if
  end block
  return text
end function
```

[Decision] The interior of `block` is a new name scope that can read outer names. Inner names are not visible outside, and hiding a visible name uses `shadow`. A `block` is not a builder capture boundary, so dedicated operations can append to outer builders. Returning a builder as the final value or capturing it into a `lambda`, `lazy`, handler clause, or similar is rejected with the existing E0464 and E0465 errors.

[Decision] `return` and `try`'s `return` action inside a `block` target the innermost enclosing function or lambda. `block` does not create a `return` target and inherits the prohibition on `return` and `try` from `lazy` and guards. Statements following a terminating `block` in the same statement sequence are rejected with E0439. Rationale: To allow evaluating statement sequences in expression position while keeping control boundaries aligned with existing functions and lambdas.

[Decision] The type of a `block` is the type of its final value, and its effects are the union of the effects of expressions evaluated inside it. Dedicated builder operations follow the same local rules, while `State` from ordinary `Reference` and other effects remain visible outside. Closing-keyword mismatch is E0213, unclosed `block` is E0214, `block` in a name position is E0216, and diagnostics include the opening position.

### `return`

[Decision] Function declarations and lambda bodies return values with `return expr`.

- `return e` evaluates `e`, terminates the invocation of the innermost enclosing function declaration or lambda containing `return`, and returns the value of `e`. It can also appear in the middle of a body.
- `return` must be followed by an expression, and the value must begin on the same physical line as `return`. A line break immediately after `return` ends the statement even inside brackets, reporting a missing value with E0201; the primary span is the line break and the secondary span is `return`, guiding the author to start the value on the same physical line. This holds even across trailing comments, blank lines, or comment-only lines. Once the value has started, it can continue across multiple lines under the normal line-break rules (such as the next line after `return x +`, inside parentheses after `return (`, arguments of `return f(`, or branches after `return if condition then`). The single-physical-line condition for a short lambda remains unchanged. To exit early from a function whose return type is `Unit`, write `return ()`.
- `return e` is an expression and can appear wherever an expression of any type is allowed (such as the body of a `match` branch). `return` applies to the entire expression to its right; `return x |> f` is `return f(x)`.
- Reaching the end of a body returns `()`. A function or lambda whose return type is not `Unit` must exit via `return` along every path through its body; any path that fails to return is an error, and the diagnostic indicates where to add `return`.
- Placing another statement in the same block after a terminating statement (`return e`, an `if` whose both branches terminate, a `match` all of whose branches terminate, and so on; specified in [Type system](01-06-type-system.md)) is an error because that statement will never execute.
- `return` cannot be written inside a `lazy` block or a `match` guard, except inside the body of an inner `lambda ... end lambda`. The callee and arguments of a placeholder-containing call inside them do not qualify for this exception ("Explicit laziness (first release)" below, "Pattern extensions (first release)" in [Algebraic data types and pattern matching](01-05-data-types.md)).

```text
function sign(x: Integer) -> Integer
  if x < 0 then
    return -1
  end if
  return match x = 0 with
    case true -> 0
    case false -> 1
  end match
end function
```

Branches of `if` and `match` take the value of their last expression. `return` is written only when exiting a function declaration or lambda body.

### Conditionals

[Decision] `if` is written `if condition then stmts else stmts end if` and always closes with `end if`. The condition is not enclosed in parentheses.

- A branch can contain a single expression or multiple statements separated by line breaks (`return if x = 0 then 0 else 1 end if`).
- An `if` immediately following `else` is parsed as a continuing branch of the same `if`, closed by a single `end if` (`if a then ... else if b then ... else ... end if`). To nest another `if` inside an `else` branch, parenthesize the nested `if` (`else (if b then ... end if)`), because writing `if` on a new line after `else` is still parsed as a continuation.
- Line breaks immediately after `then` and immediately before or after `else` are treated as whitespace (rules 2 and 3 of "Line breaks as separators" in [Lexical structure](01-01-lexical.md)).

[Provisional] `match` is recommended for selecting among values or actions. `if` without `else` is recommended for conditional side actions or early returns. `else` and `else if` remain valid but discouraged and emit no warnings. Rationale: To show selection as a list of branches and distinguish it from single-condition actions.

When rewriting `if` to `match`, preserve the evaluation count and order of conditions, evaluating only the selected branch, and the target of `return`. Do not move effectful conditions into guards; instead nest boolean `match` expressions. For example, the following evaluates `second()` only when `first()` is false:

```text
match first() with
  case true -> onFirst()
  case false ->
    match second() with
      case true -> onSecond()
      case false -> onNeither()
    end match
end match
```

An `if` without `else` is a `Unit`-typed expression, and its branch must have type `Unit`; this is also checked by type checking.

### Pattern matching

[Decision] A pattern-branching expression starts with `match target with` and ends with `end match`. Each branch begins with `case pattern ->`. A branch body can contain a single expression or multiple statements separated by line breaks. The body extends to the next `case` or `end match`, and its value is the value of its last expression. Because a line break immediately after `->` is treated as whitespace (rule 2 of "Line breaks as separators" in [Lexical structure](01-01-lexical.md)), a multi-statement body breaks the line after `->` and starts on the next line. `with` must be written on the same line as `match target`; because `with` is not a rule 3 token for line-break continuation, writing `with` at the start of the next line does not continue the preceding line and is a syntax error.

```text
match shape with
  case Shape.Circle(r) -> 3.14159 * r * r
  case Shape.Rect(w, h) ->
    bind area <- w * h
    area
end match
```

Branches do not fall through to the next branch (there is no C-style `switch` fallthrough). The following forms imported from other languages are syntax errors and produce suggestions:

- Writing `switch`: suggests `match target with`.
- Writing `case target of` (Pascal/Haskell style): suggests `match target with`. `of` and `when` are not keywords.
- Writing `default:`: suggests `case _ ->`.
- Writing `break` after a branch body: indicates that `break` is unnecessary.
- Writing `pattern => expr` (Rust/Scala) or `pattern -> expr` without `case` (Haskell): suggests `case pattern -> expr`.

A lowercase identifier in a pattern binds a new variable, and an uppercase identifier matches a data constructor. Data constructors are qualified with their type name just as in expressions. Floating-point literals cannot appear in patterns. Among suffixed integers, only `s64` can be used in constant and range patterns; `s8`, `s16`, `s32`, `u8`, `u16`, `u32`, and `u64` cannot, and are branched on using bindings or wildcards with guards. Pattern semantics and exhaustiveness and unreachability checking are specified in [Algebraic data types and pattern matching](01-05-data-types.md).

[Provisional] For a final catch-all branch, an ordinary name that does not collide with outer local names or visible constants — such as `case other ->` or `case otherCode ->` — is recommended. These are not reserved words, just variables binding the matched value. Do not place unreachable branches after an unguarded catch-all branch. `case _ ->` is also valid and produces no warning. This recommendation does not apply to `_` inside constructors, discarding bindings, or partial application.

### Named arguments and function types

[Decision] For an ordinary function with two or more parameters, all explicit arguments must be named. Multiple positional arguments are E0449, and mixing positional and named arguments is E0450. Even for a single positional argument, the contract name of a passed function value is checked for agreement. Default values, argument spreading, and automatic partial application from missing arguments are not added.

[Decision] Call arguments can carry parameter names as in `f(b: readB(), a: readA())`. The call order may differ from the declaration order. Arguments are matched by the parameter names of the callee's function type; unknown names, duplicate positions, missing arguments, and mixing positional and named arguments are errors. With zero arguments write `f()`; with one argument either `f(e)` or `f(value: e)` can be used. Named argument labels are ordinary lowercase identifiers like parameters, and `record` can be used as a name; `_`, other reserved keywords, and qualified names cannot be written. Labels are not references to local values.

[Decision] Function types name every parameter, as in `function(a: Integer, b: Integer) -> Integer`. The legacy unnamed form is E0257, guiding migration to named type annotations. Names are part of the type contract and must not duplicate within a function type. Names inside types do not bind local values. Name checking and inference follow [Type system](01-06-type-system.md).

[Decision] Function declarations, built-ins, lambdas, local function values, type class methods, effect operations, and external functions match arguments by the names of their function types. Direct construction and patterns of data constructors are positional; naming arguments in direct construction is E0456. Record construction, update, and patterns follow field rules, and `..base` cannot be used to spread function arguments. Attributes, handler-clause parameter bindings, and `resume` use their own dedicated syntax.

### Refinement types

[Decision] A refinement type is written `refinement(x: T) where p` (`RefinedType` in "Grammar"). `refinement` is a keyword. `where` is not a keyword: it has this meaning only after the head `refinement(x: T)` and can be used as a name elsewhere ("Keywords" in [Lexical structure](01-01-lexical.md)). The base `T` can be any type, including a refinement type and a function type; a function type needs no parentheses as the base. The binder, the predicate, and the positions where a refinement type can be written are specified in "Refinement types" in [Type system](01-06-type-system.md).

[Decision] A refinement type has a long form and a short form, distinguished by the line on which the predicate starts.

- Long form: `where` ends its line, the predicate starts on the next line, and `end refinement` closes the type. Line breaks inside the predicate do not separate statements ("Line breaks as separators" in [Lexical structure](01-01-lexical.md)). A long form without `end refinement` is E0214.
- Short form: the predicate starts on the line of `where` and ends at the end of that physical line. `end refinement` on the same line also closes it. The predicate also ends before a token that cannot continue an expression, such as `,`, `)`, `]`, `<-`, `uses`, and `return`. Continuing a short-form predicate on the next line, or closing it with `end refinement` at the start of the next line, is E0264, with a suggestion to use the long form.

```text
type Percent = refinement(p: Integer) where 0 <= p and p <= 100

type Window[T](n: Integer) = refinement(xs: List[T]) where
  List.length(xs) = n
    and 0 < n
end refinement

function clamp(x: refinement(v: Integer) where 0 <= v, limit: Integer) -> refinement(r: Integer) where r <= limit
  bind y: refinement(z: Integer) where z <= x <- x
  if y <= limit then
    return y
  end if
  return limit
end function
```

In the last example, the predicate of the parameter `x` ends before `,`, and the predicate in the binding ends before `<-`. The predicate of the return type ends at the end of the line. A refinement type can also be enclosed in parentheses, as in `(refinement(x: T) where p)`, which ends the predicate at `)` ("Grammar" above). A base can itself be a refinement type, as in `refinement(k: refinement(m: Integer) where m < 10) where 0 < k`, a type argument can be one, as in `refinement(xs: List[refinement(a: Integer) where 0 < a]) where 0 < List.length(xs)`, and a function type can be the base without parentheses, as in `refinement(f: function(x: Integer) -> Integer) where true`.

[Decision] The ends of a short-form predicate in the result type of a lambda and before `=` in a constant declaration are specified in "Lambdas" and "Constants (first release)" in this chapter.

[Decision] The following forms from other languages or earlier versions are rejected, and the diagnostic shows the Benitoite form:

- A refinement in braces after a type, such as `Integer{x | 0 < x}`, is E0263, reported once for the whole braces. A `{` after a type is read as a refinement only when a value starts right after it on the same line and a `|` or a comparison operator appears outside parentheses before the closing `}`; a brace block such as `function main() -> Unit { () }` is E0212 ("Blocks and statements" above). After a result type (the type after `->`), a `{` written after a space is also the brace of a body in other languages, so only a `|` makes it a refinement: `function f(x: Integer) -> Boolean { x > 0 }` is E0212, while `-> Integer{x > 0}` and `-> Integer {r | 0 < r}` are E0263.
- `where` after a type without `refinement`, such as `Integer where 0 < x`, is E0266. Constraints of type parameters, such as `T where T: Show`, are written in the brackets of the type parameters ("Type classes (first release)" below).
- A range shorthand in a predicate, such as `x in 0..10`, is E0201, with a suggestion to join comparisons with `and`, as in `0 <= x and x < 10`.

### Lambdas

[Decision] A lambda (anonymous function) writes `lambda` followed by a parameter list and body. The delimited form closes with `end lambda`. The short form can omit the closing delimiter when the entire lambda fits on a single physical line and the body is a single statement. `function` is used for function declarations and function types. Unlike function declarations, parameter types and return types can be omitted and are inferred when omitted. Return types follow `->` as in function declarations. `uses` can be written only after an explicit return type; if `uses` is omitted, effects are inferred from the body ([Type system](01-06-type-system.md)). The body returns a value with `return` just as in function declarations.

[Provisional] The short form is recommended for single-statement lambdas. The delimited form is also valid, and the formatter does not automatically add or remove closing delimiters. In the following examples, the first is the short form, the second is a single-line delimited form, and the third is a delimited form whose body starts on the next line:

```text
bind doubled <- List.map(xs: [1, 2, 3], f: lambda(value) return value * 2)
bind tripled <- List.map(xs: [1, 2, 3], f: lambda(value) return value * 3 end lambda)
bind makeAdder: function(x: Integer) -> function(y: Integer) -> Integer <- lambda(x)
  bind add <- lambda(y) return x + y
  return add
end lambda
```

Even when an outer lambda's last statement creates a short lambda, the closing delimiter on the next line closes the outer lambda. Blank lines or comment lines in between do not change the pairing.

```text
bind wrap: function(x: Integer) -> Unit <- lambda(x)
  bind add <- lambda(y: Integer) return x + y
end lambda
```

`_` cannot be written as a lambda parameter (`lambda(_, x) return x end lambda` is a syntax error). Give unused parameters a name starting with `_`, such as `_unused` ([Lexical structure](01-01-lexical.md)).

When the body starts on a physical line after the last token of the header, a matching `end lambda` is required. When body statements span multiple lines, line breaks inside a `lambda` block separate statements even inside the parentheses of a function call ("Line breaks as separators" in [Lexical structure](01-01-lexical.md)). When an LLM writes Python syntax `lambda x: x + 1`, the diagnostic suggests the short form `lambda(x) return x + 1` and guides keeping the whole lambda on one physical line or starting the body on the next line with `end lambda`. When C-style braces `fn(x) { ... }` are written, the diagnostic suggests `lambda(x) ... end lambda`.

[Decision] When the body begins on the same line as the header, the lambda is delimited only if a matching `end lambda` immediately follows that single statement on the same physical line. Delimiters on later lines or past outer delimiters are not consumed; if no candidate exists, it is parsed as a single-line short lambda. Blank lines do not affect delimiter matching. Bodies containing multiple statements, continuation lines, or multiline blocks start on the line after the header. Rationale: To prevent an inner short lambda from consuming an outer closing delimiter and ensure adding or removing blank lines does not change body extent.

The two-line form that writes the body on the header line and puts `end lambda` on the next line to close that lambda is rejected; either move the body to the next line after the header or put the closing delimiter on the same line. A closing delimiter with no matching outer lambda reports a delimiter mismatch or unexpected token along with this fix.

[Decision] The single-line condition of the short form applies from the start of `lambda` to the end of the body's last token. It counts LF and CRLF, line breaks inside strings, comments, interpolations, and type annotations, and line breaks discarded as whitespace. A trailing line comment and the line break after it lie outside the body. The body expression parses with ordinary precedence, consuming inner calls, lists, types, and blocks while leaving outer commas, closing brackets, branch boundaries, block boundaries, end-of-line, and EOF untouched. In `lambda(x) return x + 1 |> increment`, the pipe belongs to the body. Calling a lambda directly is written `(lambda(x) return x + 1)(3)`. A single-line closed `if` or single-branch `match` can also be written as a single expression; a multi-branch `match` still requires line breaks between branches.

Short lambdas are type-checked as ordinary statements. No implicit return is added; `return` and `try` targets, end-of-body `Unit` handling, and restrictions on `resume`, guards, and `lazy` are preserved. A separate line following a valid short lambda is an outer statement. To add another statement to the body, first move the body start to the next line and add `end lambda`. A short-form candidate crossing a line break is E0254, and juxtaposing two statements on the same line produces the usual statement-separation diagnostic.

[Decision] When the result type of a lambda ends with a short-form refinement type ("Refinement types" above), its predicate ends at `uses`, `return`, the end of the line, or `end refinement` on the same line. When a token that is not an operator follows a complete expression of the predicate on the same line, the predicate ends before that token, and the refinement type is E0265. When `uses`, `return`, or `end refinement` appears later on the same line, however, the predicate extends up to it, and a call written with a space before `(` is part of the predicate. To start a short body right after such a result type, begin it with `return`, or enclose the type in parentheses or close it with `end refinement`.

```text
bind keep <- lambda(x: refinement(v: Integer) where 0 < v) -> refinement(r: Integer) where 0 < r return x
bind nonNegative <- lambda(x: Integer) -> refinement(r: Integer) where 0 <= r
  if x < 0 then
    return 0
  end if
  return x
end lambda
```

[Decision] In direct nesting where either the outer or inner lambda is short, the entire inner lambda must be enclosed in parentheses. Direct nesting means an outer expression statement's `return`, operator, or similar contains a bare lambda without an independent delimiter such as parentheses, call arguments, or a binding statement separating them. Bare nesting is allowed when both lambdas are delimited. Violations are E0256 with a suggestion to parenthesize the inner lambda. Rationale: To make unambiguous by parentheses which lambda a closing delimiter belongs to.

```text
lambda(x) return x + 1 end lambda
lambda(x: Integer) -> Integer return x + 1 end lambda
lambda(line: String) -> Unit uses IO Console.writeLine(line) end lambda
```

`uses IO` on line 3 is shorthand notation, as in "Programs and declarations" above; in real scripts, import the `Console` module and write `uses Console.Write`.

### Operator precedence and associativity

[Provisional] Operator precedence and associativity are as follows, from lowest precedence at the top to highest at the bottom:

| Precedence | Operators | Associativity |
|---|---|---|
| 1 | `\|>` | Left-associative |
| 2 | `or` | Left-associative |
| 3 | `and` | Left-associative |
| 4 | `=` `<>` `<` `<=` `>` `>=` | Non-associative |
| 5 | `+` `-` | Left-associative |
| 6 | `*` `/` `div` `mod` | Left-associative |
| 7 | Unary `-` `not` | Prefix |
| 8 | Function call `f(...)` | Postfix |

`return` and `try` ("Returning `Result.Error` and `Option.None` to the caller (first release)" below) appear at the front of an expression and apply to the entire expression to their right (including pipes). `try`'s operand ends before `or return` or `or die` at the same nesting depth. Both bind looser than all operators. However, `return`'s value must begin on the same physical line and does not cross an immediate line break; line breaks after the value has started follow the normal continuation rules.

Comparison operators do not associate. `a < b < c` is a syntax error, and the diagnostic suggests writing `a < b and b < c`.

[Decision] Equality is written `=`, inequality `<>`, and logical operators `and`, `or`, `not`. `=` is also used in `with` bindings, constant declarations, and type alias declarations; because these `=` tokens occur only immediately after a name (and type), they are unambiguously distinguished from comparison `=`. Because local binding statements use `<-`, binding a comparison result (`bind ok <- a = b`) parses without parentheses. An expression statement `x = 5` written intending assignment becomes a `Boolean`-valued expression statement and fails type checking, with a diagnostic explaining that variables cannot be mutated and showing how to rebind the same name with `shadow x <- 5`.

[Decision] Integer division is written `div` and remainder `mod`. The operands of `/` are restricted to `Float`, `Float32`, and `Decimal` (the operator typing table in [Type system](01-06-type-system.md)).

Types and semantics of each operator are specified in [Basic types semantics](01-04-types-basic.md) and [Type system](01-06-type-system.md).

[Decision] Numeric suffixes are part of integer and floating-point literal tokens and add no new expression forms to the grammar. Negation is a unary operator. Only a unary `-` directly attached to a signed literal is range-checked together with the sign (`-128s8`). A parenthesized `-(128s8)` is general negation and rejects the out-of-range inner literal. Negation of unsigned types, including `-0u16`, is an error. Rationale: To allow representing minimum signed values while preserving the typing rules of general unary negation.

### Dot notation

[Decision] Dot `.` is used solely for module qualification and qualifying data constructors by type name. To the left of `.` is a module name or type name written as an uppercase identifier; to the right is a name defined by that module or a constructor of that type (`List.map`, `String.lines`, `Shape.Circle`). Prelude constructors of `Option` and `Result` are also qualified by type name (`Option.Some`, `Result.Error`).

Modules available for qualification are standard library modules and imported modules ("Modules and imports (first release)" below, [Names, scope, and modules](01-03-names-modules.md)).

Writing a dot after a value (`xs.map(f)`, `s.length`) is a syntax error. In this case, the diagnostic must suggest writing the call with `|>` (`xs |> List.map(f: f)`). Record fields are likewise accessed via functions in the type's module rather than dots.

### Pipes

[Decision] The pipe `x |> e` is syntactic sugar passing the left value to the function on the right.

[Provisional] `x |> e` expands according to the form of the right-hand side `e`:

1. If `e` is a function call none of whose direct arguments is the placeholder `_`, insert `x` at declared position 0. Placeholders in calls nested inside arguments are not counted; for example, `x |> f(action: g(_))` passes `x` at position 0 of `f` and passes the function formed from `g(_)` as `action`. If `e` is a chained call (`g(a)(b)`), insert into the outermost (final) call.
2. Otherwise, expand to `e(x)`, applying `e` as a function to `x`. A call whose direct arguments include a placeholder also follows this rule: because the expansion in the next section turns `e` into a function, `x` fills the placeholder position.

[Decision] If the right-hand side `e` is a parenthesized expression, it expands to `e(x)` by rule 2 regardless of its contents: `x |> (f(a))` becomes `(f(a))(x)`. To pass `x` to the result of a call that returns a function, parenthesize the right-hand side in this way.

```text
lines |> List.filter(p: nonEmpty)    // List.filter(xs: lines, p: nonEmpty)
lines |> List.length              // List.length(lines)
x |> clamp(lo: 0, value: _, hi: 100) // clamp(lo: 0, value: x, hi: 100)
x |> lambda(v) return v * 2 end lambda              // (lambda(v) return v * 2 end lambda)(x)
x |> (makeHandler(config))        // (makeHandler(config))(x)
```

Because `try` applies to the entire expression to its right, to apply `try` to the result of a pipe, write `try` at the start of the pipe (`try x |> f(next: a) or return` applies `try` to the whole call with `x` inserted at position 0).

The evaluation order of `x` and `e` is specified in [Evaluation semantics](01-08-evaluation.md).

[Decision] Piping into an ordinary function call without direct placeholders inserts the left-hand side at declared position 0, and remaining explicit arguments are specified by name. `xs |> List.map(f: action)` passes `xs` at position 0 and `f`, while `xs |> List.map(xs: ys, f: action)` is a duplicate at position 0; the compiler does not search for an unoccupied position. A right-hand side with direct placeholders or parentheses is applied with one argument to the function constructed first; two placeholders do not automatically re-partially-apply. Insertion into a direct data constructor preserves positional arguments.

### Placeholders for partial application

[Decision] Partial application is written explicitly using the placeholder `_`. Because functions are not curried, a call with too few arguments is not partial application and is a type error.

[Provisional] Among the arguments of a call `f(a1: e1, ..., an: en)`, an argument that is `_` itself is a placeholder. A call containing one or more placeholders expands to a lambda replacing each placeholder from left to right with a fresh parameter. The local variable names used in the expansion are fresh names occurring nowhere in the source. The contract names of the resulting function type are the original parameter names in the source order of the placeholders. Local variable names and contract names are distinct; synthesized local variables do not capture existing bindings.

```text
clamp(lo: 0, value: _, hi: 100) // function(value: Integer) -> Integer
between(value: _, lo: lo, hi: _) // Placeholder contract names are in the order value, hi
```

- A placeholder belongs only to the call of which it is a direct argument. In `f(g(_))`, only the inner `g(_)` becomes a function, taking its contract name from `g`'s original parameter.
- Writing `_` anywhere other than as a direct argument of a call (such as `_ + 1`) is a syntax error.
- The expanded lambda body contains the callee `f` and the non-placeholder argument expressions unchanged. Their evaluation timing follows the expanded lambda ([Evaluation semantics](01-08-evaluation.md)). `return` and `try` inside those expressions exit the expanded lambda and are checked against its return type. However, in a placeholder-containing call written inside a `lazy` body or a `match` guard (outside an inner `lambda ... end lambda` body), `return` and `try` cannot appear in those expressions ("`return`" in this chapter, "`try` syntax for returning `Result.Error` and `Option.None` to the caller" in [Error handling](01-09-errors.md)). `resume` resuming an outer `handle` clause's continuation cannot appear in those expressions (just as inside a lambda body).

[Decision] The function type of `f(b: _, a: _)` is `function(b: B, a: A) -> R` when the original contract is `a: A, b: B`; placeholder order is not reordered to declaration order. Placeholders in a direct positional-field constructor generate contract names `arg1`, `arg2`, ... from the original field positions.

### Modules and imports (first release)

[Decision] One source file is one module. A module's name is determined by its path from the root directory, and other modules are brought in by writing their names in `import` declarations. Attaching `public` to a top-level declaration makes it usable from importing modules; attaching `public(package)` makes it usable only from modules in the same package. Whitespace and line breaks may appear between `public` and `(`. Because a line break after `public(package)` becomes a separator after `)`, no line break may appear between `public(package)` and the declaration. Only `package` can appear inside the parentheses, and it is not a reserved word. Value definitions cannot appear at the top level, except for constants restricted to constant expressions ("Constants (first release)" below). Top-level items can be `import`, function, constant, type, type alias, record, type class, effect, and implementation declarations.

The following grammar rules are updated; all other rules are the same as in "Grammar".

```text
Visibility  = "public" [ "(" "package" ")" ] .
TopItem     = ImportDecl | [ Visibility ] ( FnDecl | DataDecl | AliasDecl ) .
ImportDecl  = "import" UpperIdent { "." UpperIdent } [ "as" UpperIdent ] .

Type        = NamedTypeBase | OtherType | RefinedType .
NamedTypeBase = QualUpper ( ScopeArgs | [ TypeArgs ] [ TypeValueArgs ] ) .
LambdaResult = QualUpper [ TypeArgs | ScopeArgs ] | OtherType | RefinedType .
ScopeArgs   = "[" ScopeArg { "," ScopeArg } [ "," ] "]" .
ScopeArg    = UpperIdent | StringLit | EndpointArg .
QualUpper   = UpperIdent { "." UpperIdent } .
Name        = { UpperIdent "." } ( LowerIdent | UpperIdent ) .
Pattern     = ...
            | QualUpper [ "(" CommaList(Pattern) ")" ] .
```

`TypeArgs` and `EndpointArg` are defined in [Effect declarations and handlers (first release)](#effect-declarations-and-handlers-first-release).

- `import` declarations are placed before all other top-level declarations in a file. Writing an `import` declaration after another declaration is a syntax error.
- After `import`, write the imported module name as dot-separated uppercase names (`import Lib.Text`, `import Benitoite.Unofficial.IO.Console`). How files corresponding to names are located is specified in [Names, scope, and modules](01-03-names-modules.md).
- `as` has meaning only inside `import` declarations and is not a keyword. The imported module is referenced by the uppercase name after `as`, or by the last segment of its name if `as` is omitted.
- Qualified names (`QualUpper` and `Name`) can chain any number of uppercase names separated by dots; the grammar imposes no limit on segment count. What each segment refers to (namespace, module, type, constructor, and so on) is determined from left to right during name resolution ("Resolution of qualified names" in [Names, scope, and modules](01-03-names-modules.md)).
- When an LLM imports by path string (`import Text from "./lib/text.bnt"`, `import "./text.bnt"`), the diagnostic suggests importing by module name.

```text
import Lib.Geo

public function area(s: Geo.Shape) -> Float
  return match s with
    case Geo.Shape.Circle(r) -> Geo.pi() * r * r
    case Geo.Shape.Rect(w, h) -> w * h
  end match
end function
```

### File header

[Decision] After leading `//!` documentation comments and before the first `import` or declaration, a file can specify the language version, dependency declarations, and a package name, in any order. `language`, `dependency`, `package`, `limits`, and their field names are not reserved words; they carry meaning only in this position. Rationale: To preserve their use as ordinary identifiers while using the same syntax for configuration in both entry files and settings files.

```text
language "0.0.15"

dependency Textkit
  path "../packages/textkit"
end dependency

import Textkit.Slug

function main() -> Unit
  ()
end function
```

[Decision] Each item has the following form. Values are restricted to string literals without interpolation.

| Item | Form and fields |
|---|---|
| Language version | A single line `language "MAJOR.MINOR.PATCH"`. Each component is an ASCII digit sequence fitting in `u64`, with no leading `0` except `0` itself |
| Dependency declaration | `dependency Alias` through `end dependency`. `Alias` is an uppercase identifier and cannot be `Benitoite`. Fields are `path` (required), `hash`, and `effects` (optional). `source`, `version`, and `commit` are parsed as fields but reported as errors not usable in this release |
| Package name | `package Name` through `end package`. `Name` is an uppercase identifier. The only field is `license` (optional). The contents of the license string are not checked, and an empty string is allowed |
| Limits | `limits` through `end limits`. At most one block may appear in the `package.bnt` header. A `limits` block in any other file header is rejected with E0931. It can be empty. Each field consists of a key and an uninterpolated string literal on one line. Entry settings allow `proof-steps`, `max-call-stack`, `wasm-memory`, `wasm-fuel`, and `wasm-transfer`. Dependency settings allow only `proof-steps` |

[Decision] Block fields are written one name and string per line, in any order. Writing the same field twice, writing an unknown field, or writing a duplicate dependency alias, language version, or package block is an error. `hash` must be `sha256:` followed by 64 lowercase hexadecimal digits. Rationale: So configuration is uniquely determined and diagnostics for unknown fields can list the valid fields.

[Decision] `effects` is either an empty string or a comma-separated list of effect names. After trimming leading and trailing whitespace around each name, each dot-separated segment must start with an ASCII uppercase letter and contain only ASCII alphanumerics and `_`; malformed entries are errors (diagnostics are in [Lexer and parser](../02-impl/02-03-frontend.md)). This records the built-in effects last reported by the package command and is not re-verified against package contents on load. Rationale: To keep pre-update effects on record so changes can be diffed.

[Decision] After the first `import` or declaration, a line where `language` is followed by a string, or `dependency` or `package` is followed by an uppercase name, is reported as an item that must appear in the header. Syntactic validation is separated from file-kind placement validation; placement rules and version semantics are specified in "Dependency declarations and `package.bnt`" in [Names, scope, and modules](01-03-names-modules.md).

[Decision] A file-level effect declaration is written once, after header metadata and imports and before ordinary declarations, as `uses` followed by a non-empty list of effect references. Omitting it denotes the empty set; bare `uses`, `uses []`, a second declaration, or a declaration after ordinary declarations are errors. Imports and metadata cannot follow it. Rationale: To fix the position and multiplicity of the declaration and avoid forms that look as though its effect changes mid-file.

[Decision] A file-level declaration ends at `NEWLINE` or end of file. Line breaks after commas follow the ordinary continuation rules, and a trailing comma is allowed. Unlike function-type `uses`, references at the second or later position can also carry type arguments such as `Fail[MyError]`. A `uses` belonging to a function signature must begin on the same physical line as the return type; a `uses` on the line after a bodyless `@builtin` or `@external` is also reported as a late file-level declaration.

The current language implementation retains the syntax and source spans of file-level declarations and uses the merged contract for checking and execution; package aggregation, the formatter, and the `derive` and `try-actions` inventories read the original declaration ([Packages](../06-tooling/06-09-packages.md), [Formatter](../06-tooling/06-03-formatter.md), [Standard library](../03-interop/03-06-stdlib.md), [try-actions migrator](../../../tools/try-actions-migrate/README.md)). File-level declarations cannot be written in `package.bnt`.

### Records (first release)

[Decision] A record is declared with `record`, listing fields one per line as `name: Type`. Values are constructed with named arguments, and values with selected fields updated are constructed with `..`. Field values are retrieved via functions in the type's module; a record declaration adds an accessor function of the same name for each field to that type's module. Record type and value semantics are specified in "Records (first release)" in [Algebraic data types and pattern matching](01-05-data-types.md).

Add the following rules to the grammar:

```text
TopItem     = ... | [ Visibility ] RecordDecl .
RecordDecl  = "record" [ NL ] UpperIdent [ TypeParams ] LineList(Field) "end" "record" .
Field       = LowerIdent ":" Type .

Primary     = ... | RecordExpr .
RecordExpr  = QualUpper "(" [ ".." Expr "," ] FieldArg { "," FieldArg } [ "," ] ")" .
FieldArg    = LowerIdent ":" Expr .

Pattern     = ... | QualUpper "(" FieldPat { "," FieldPat } [ "," ".." ] [ "," ] ")" .
FieldPat    = LowerIdent ":" Pattern .
```

```text
record Person
  name: String
  age: Integer
end record

function birthday(p: Person) -> Person
  return Person(..p, age: Person.age(p) + 1)
end function

function greeting(p: Person) -> String
  return match p with
    case Person(name: n, age: 0) -> "Welcome, ${n}"
    case Person(name: n, ..) -> "Hello, ${n}"
  end match
end function
```

- A record declaration must contain at least one field. Although `LineList(Field)` accepts zero elements, a declaration with no fields (`record Empty` immediately followed by `end record`) is a syntax error.
- The parser parses `QualUpper` immediately followed by `(` as record construction (or a record pattern, in pattern position) if what follows `(` is `lowercase-name :` or `..`; otherwise it parses it as a constructor call or constructor pattern.
- [Provisional] When constructing a value with updated fields, at least one updated field must be written. Writing none (`Person(..p)`) is a syntax error, and the diagnostic suggests using `p` directly.
- [Provisional] A record pattern must also specify at least one field. Writing none (`Person(..)`) is a syntax error, and the diagnostic suggests using the wildcard `_`.
- Partial-application placeholders `_` cannot appear in record construction.
- Field accessor functions are written as lowercase names qualified by the record name (`Person.age`, or `Geo.Point.x` for record `Point` in imported module `Geo`). The `Name` rule in "Modules and imports (first release)" above parses this form; what each segment of a qualified name refers to is specified in "Resolution of qualified names" in [Names, scope, and modules](01-03-names-modules.md).
- Writing a dot after a value (`p.name`) is a syntax error, and the diagnostic suggests `Person.name(p)` and `p |> Person.name`.

### Tuples and `bind`/`shadow` patterns (first release)

[Decision] The tuple types `Pair` and `Triple` are provided in the prelude; parenthesized tuples are not provided. `Pair` and `Triple` are single-constructor algebraic data types rather than records. Tuple type and value semantics are specified in [Algebraic data types and pattern matching](01-05-data-types.md).

```text
bind p <- Pair(1, "one")
bind Pair(n, name) <- p

match p with
  case Pair(0, label) -> label
  case Pair(k, _) -> Integer.toString(k)
end match
```

- Constructors are normally qualified by type name, with an exception for single-constructor types whose constructor has the same name as the type (`Pair`, `Triple`, and user types of the same shape), which are written without type-name qualification (`Pair(1, "one")`). Single-segment names in `Name` and `Pattern` parse this form.
- The left-hand side of a binding statement can hold an irrefutable pattern. The grammar rule is updated as follows. How irrefutability is judged is specified in "Irrefutable patterns (first release)" in [Algebraic data types and pattern matching](01-05-data-types.md). Pattern variables must all be new names (`bind`) or all be visible local names (`shadow`) ("Shadowing" in [Names, scope, and modules](01-03-names-modules.md)).

```text
BindStmt    = ( "bind" | "shadow" ) Pattern [ ":" Type ] "<-" Expr .
```

- Parenthesized comma-separated expressions, types, or patterns (`(1, "one")`, `(Integer, String)`, `(a, b)`) are syntax errors; diagnostics suggest `Pair` for 2 elements, `Triple` for 3 elements, and a `record` declaration for 4 or more.

### String interpolation (first release)

[Decision] `${e}` inside a string literal embeds the value of expression `e` converted to a string. Lexical rules are specified in [Lexical structure](01-01-lexical.md), and the type of `e` is specified in [Type system](01-06-type-system.md).

Add the following rules to the grammar. A string literal containing string interpolation is split by the rules in [Lexical structure](01-01-lexical.md) into interpolation start, middle, and end tokens and expression tokens, which the parser reads with these rules:

```text
Primary     = ... | InterpString .
InterpString = StrStart Expr [ ":" FormatSpec ] { StrMid Expr [ ":" FormatSpec ] } StrEnd .
FormatSpec  = [ Align ] [ Sign ] [ "#" ] [ "0" ] [ Width ] [ Precision ] [ Kind ] .
Align       = "<" | ">" | "^" .
Sign        = "+" .
Width       = NonZeroDigit { Digit } .
Precision   = "." Digit { Digit } .
Kind        = "d" | "b" | "o" | "x" | "X" | "f" | "s" | "c" .
NonZeroDigit = "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" .
Digit       = "0" | NonZeroDigit .
```

[Decision] `${e:spec}` is formatted interpolation. The parser first parses one ordinary complete expression `e`, and reads from an immediately following colon up to just before the same interpolation's `}` as the source format specification. Colons in named arguments, record and pattern fields, and type annotations inside blocks are part of the expression. A colon following the body expression of a short lambda separates the format specification after the entire lambda. Ordinary whitespace may appear between the end of the expression and the colon. Rationale: To distinguish colons inside expressions from the format-specification separator without duplicating the expression grammar.

[Decision] Digits in a format specification are ASCII. Width is 1 to 65535 and precision is 0 to 28, distinguishing an omitted precision from an explicit precision of 0. Empty specifications, whitespace inside specifications, the `-` sign, unknown kinds, and ordering violations are rejected. Precision requires kind `f`; alignment and zero-padding require a width; zero-padding and explicit alignment cannot be combined. `#` is restricted to `b`, `o`, `x`, and `X`. Type compatibility is checked separately from syntactic validity.

[Decision] Format syntax, bounds, option combinations, and type compatibility are checked before execution. Valid format specifications can be used in constant expressions and runtime interpolation while preserving the typing and evaluation rules of unformatted interpolation. `fmt` preserves valid format specifications.

Because patterns accept only `StringLit`, string interpolation cannot appear in patterns.

```text
Console.writeLine("${name} is ${age} years old")
```

### Type classes (first release)

[Decision] Type classes are declared with `trait` and implemented with `implement`. Constraints on a function's type parameter are written `[T: Show]`; multiple constraints on one type parameter are joined with `&` (`[T: Show & equality]`). Type class rules are specified in [Type system](01-06-type-system.md).

[Decision] Besides type class names, constraint positions accept the built-in constraints `equality` (is an equality type) and `key` (is a key type). A type class can have superclasses written `trait Monoid[T: Semigroup]`.

Add the following rules to the grammar and update `FnTypeParam`:

```text
TopItem     = ... | [ Visibility ] TraitDecl | ImplDecl .
TraitDecl   = "trait" UpperIdent "[" TypeParamDecl [ ":" QualUpper { "&" QualUpper } ] "]"
              LineList(MethodSig) "end" "trait" .
MethodSig   = "function" LowerIdent [ FnTypeParams ] "(" CommaList(Param) ")" "->" Type [ Uses ] .
ImplDecl    = "implement" [ FnTypeParams ] QualUpper "[" Type "]" LineList(ImplMethod) "end" "implement" .
ImplMethod  = [ ProofStepsAttribute [ NL ] ] FnDecl .
ProofStepsAttribute = "@" "proofSteps" "(" IntLit ")" .

FnTypeParam = "effect" UpperIdent
            | TypeParamDecl [ ":" Constraint { "&" Constraint } ] .
Constraint  = QualUpper | LowerIdent .
TypeParamDecl = UpperIdent [ "[" "_" { "," "_" } "]" ] .
```

- `F[_]` declares a type parameter representing a type constructor; the number of `_` placeholders is the number of arguments the type constructor takes.
- In user source, `LowerIdent` in `Constraint` must be the built-in constraint `equality` or `key`; any other lowercase name is a syntax error. Standard library source may also write the built-in constraint `ordered` ("Writing standard library source" in [Standard library](../03-interop/03-06-stdlib.md)); writing `ordered` in user source produces a diagnostic stating that the constraint is usable only in the standard library. `equality` and `key` are not keywords and have this meaning only in constraint position; elsewhere they can be used as variable or other names. Because type class names begin with an uppercase letter, they cannot be confused with lowercase names in constraint position. Rules governing which type parameters may carry built-in constraints are specified in [Type system](01-06-type-system.md).
- Names following `:` after a `trait`'s type parameter are superclasses; built-in constraints cannot appear in superclass position.
- Giving two methods in the same `trait` the same name is an error; methods in different type classes may share a name.
- Function declarations inside `implement` do not take `public` or `public(package)`, nor does `implement` itself.
- [Provisional] Implementations are in effect across the whole program. Whenever a type class constraint is solved in any module, implementations from all modules in the program are searched. Because orphan instances and overlapping implementations are errors, the applicable implementation is uniquely determined ([Type system](01-06-type-system.md)).
- `M.C.m` (with a lowercase third segment) refers to method `m` of type class `C` in imported module `M`.
- An `implement` without a type class name (`implement Person ... end implement`) is a syntax error, and the diagnostic suggests writing top-level functions instead.

### Returning `Result.Error` and `Option.None` to the caller (first release)

[Decision] Prefix `try` is provided to choose between returning failure to the caller or terminating. Semantics are specified in [Error handling](01-09-errors.md). The grammar rules are updated as follows:

```text
Expr        = "return" Expr
            | "try" TryOperand [ "or" TryAction ]
            | PipeExpr .
TryOperand  = Expr . (* Ends before or return / or die at the same nesting depth. See the try section. *)
TryAction   = "return" | "die" [ "(" Expr ")" ] .
```

- `try` applies to the entire expression to its right (including pipes): `try e |> f(_) or return` is `try f(e) or return`. An `or return` or `or die` at the same nesting depth terminates the operand and is parsed as the failure action. `or return` takes no value. `try r or return` and bare `try r` have the same typing and evaluation semantics.
- If `or` is not followed by `return` or `die`, it is parsed as the ordinary `Boolean` operator: `try r or flag or return` is `try (r or flag) or return`. Inside parentheses, arguments, lambdas, or blocks, the operand is parsed within that delimited scope. An inner `try` claims its action first, so `try try r or return or return` attaches one action to the inner `try` and one to the outer `try`.
- Action parsing does not consume outer closing brackets, commas, `then`, `do`, `with case`, `case`, `else`, or `end`. An inner `match` guard is parsed as its own inner expression. Writing `try` directly in a guard — whether bare or explicit — is E0218, whereas it can appear inside the body of a lambda within a guard.
- To follow an explicit action form with an operator, call, or type application, parenthesize it as `(try r or return) + 1`. Continuing without parentheses is E0259, and attaching a value to the action as in `try r or return extra` is E0258. An action awaited by an enclosing `try` does not trigger E0259.
- Line breaks before and after `or` continue the expression. A line break immediately after `return` ends the statement regardless of brackets or the next token, just like ordinary `return`; because this action takes no value, it is distinguished from ordinary `return` with a missing value. In call arguments write `or return,` and in parenthesized expressions write `or return)` with the delimiter on the same line. A short lambda fits on one physical line including its action.
- `or die` terminates on failure, and `or die(message)` attaches a pure `String` explanation. Typing and evaluation follow [Error handling](01-09-errors.md#termination-action-on-failure). `die()` and `die(a, b)` are E0258. Standalone `die` is E0201 and guides toward `try` actions.
- The opening parenthesis of `die`'s explanation must start on the same physical line as `die`. Outside brackets, a line break after action `die` or after the closing parenthesis of its explanation ends the statement and does not consume brackets or operators on the next line. Inside the explanation's parentheses, normal continuation rules apply. A short lambda fits on one physical line through the closing parenthesis of the explanation. Direct `return` or `try` inside the explanation is E0218, while an inner lambda creates a normal function boundary.
- The formatter preserves the choice among bare, explicit `or return`, and `or die` (with or without explanation) and does not add `or return` to bare forms.
- When an LLM writes `try { ... } catch` intending exception handling (`{` is a rejected symbol), the diagnostic explains that Benitoite has no exception-catching syntax ("Exceptions" in [Error handling](01-09-errors.md)) and shows prefixing `try` to an expression returning `Result` or `Option`.

### Explicit laziness (first release)

[Decision] `lazy ... end lazy` creates a `Lazy[T]` value without evaluating its block. Semantics are specified in [Evaluation semantics](01-08-evaluation.md).

```text
Primary     = ... | "lazy" Body "end" "lazy" .
```

### Resource scopes (first release)

[Decision] `with x = e do ... end with` binds the resource value of `e` to `x`, evaluates the block, and releases the resource when exiting the block. Semantics are specified in [Resource management](01-10-resources.md).

```text
Primary     = ... | WithExpr .
WithExpr    = "with" WithBind { "," WithBind } "do" Body "end" "with" .
WithBind    = LowerIdent "=" Expr .
```

Line breaks may follow commas in a `with` binding list (a line break immediately after a comma is treated as whitespace by rule 2 of "Line breaks as separators" in [Lexical structure](01-01-lexical.md)). Write `do` after the binding list, followed by the body, and close with `end with`. `do` lexically separates the binding expressions from the body.

`with` is also used to begin the branch lists of `match` and `handle`. Grammatically, `with` after `match target` or `handle body` starts a branch list, whereas `with` in any other position is a resource scope. Because the next token after a branch-list `with` is `case` while the next token after a resource-scope `with` is a binding name, the two are also distinguishable lexically ("Line breaks as separators" in [Lexical structure](01-01-lexical.md)).

### Pattern extensions (first release)

[Decision] A `match` branch can list multiple comma-separated patterns (alternatives) and attach a guard `if condition` after the patterns (`case 1, 2 -> ...`, `case n if n > 0 -> ...`). Patterns can include range patterns and list patterns. Semantics and exhaustiveness rules are specified in "Pattern extensions (first release)" in [Algebraic data types and pattern matching](01-05-data-types.md). A range covering all characters can also appear inside an irrefutable pattern of `bind` or `shadow`. Comma-separated alternatives cannot appear in binding statements.

```text
Arm         = "case" Pattern { "," Pattern } [ "if" Expr ] "->" ArmBody .
Pattern     = ...
            | RangeEnd ".." RangeEnd
            | "[" [ ListPatElem { "," ListPatElem } [ "," ] ] "]" .
RangeEnd    = [ "-" ] IntLit | CharLit .
ListPatElem = Pattern | ".." [ LowerIdent ] .
```

- Outermost commas in a branch separate alternatives. Commas inside constructor pattern arguments are inside parentheses and do not separate alternatives.
- A guard's `if` is not closed with `end if`. An `if` appearing after `case` and before the branch's `->` is a guard, not an `if` expression. To write an `if` expression inside a guard, enclose it in parentheses.
- Both sides of `..` in a range must be literals of the same kind.
- When an LLM writes alternatives with `|` (`case 1 | 2 ->`), guards with `when` or `where`, or ranges with `..=`, `..<`, or `...`, diagnostics suggest the Benitoite syntax.

### List spreading (first release)

[Decision] One element of a list literal can be a spread `..e`, placing the elements of `e`'s list at that position. The allowed position and count of spreads are the same as `..` in list patterns: at most one per list literal, at any position. Typing is specified in [Type system](01-06-type-system.md), and evaluation order and size limits are specified in [Evaluation semantics](01-08-evaluation.md).

```text
Primary     = ... | "[" [ ListElem { "," ListElem } [ "," ] ] "]" .
ListElem    = Expr | ".." Expr .
```

```text
function insertByCount(pair: Pair[String, Integer], xs: List[Pair[String, Integer]]) -> List[Pair[String, Integer]]
  match xs with
    case [] -> return [pair]
    case [first, ..rest] if Pair.second(first) >= Pair.second(pair) ->
      return [first, ..insertByCount(pair: pair, xs: rest)]
    case _ -> return [pair, ..xs]
  end match
end function
```

- Writing two or more spreads in a single list literal (`[..xs, ..ys]`) is a syntax error, and the diagnostic suggests using `List.concatenate`.
- Writing JavaScript `...xs` or Python `*xs` produces a suggestion to write `..xs`.
- `..` in a spread is followed by an expression; unlike in patterns, bare `..` (`[x, ..]`) cannot appear.

### Effect declarations and handlers (first release)

[Decision] A user-defined effect is declared at module top level with `effect Name ... end effect`, listing its operations in `function` form. Operations are functions of the module declaring the effect. A handler is written `handle body with case op(args) -> clause ... end handle`, resuming the continuation of `body` with `resume(value)` inside a clause. Semantics are specified in "User-defined effects and handlers (first release)" in [Effects](01-07-effects.md), and typing is specified in [Type system](01-06-type-system.md).

```text
TopItem     = ... | [ Visibility ] EffectDecl .
EffectDecl  = "effect" UpperIdent LineList(OpSig) "end" "effect" .
OpSig       = "function" LowerIdent [ FnTypeParams ] "(" CommaList(Param) ")" "->" Type .
Primary     = ... | HandleExpr | "resume" "(" Expr ")" .
HandleExpr  = "handle" Body "with" [ NL ] HandleArm { NL HandleArm } [ NL ] "end" "handle" .
HandleArm   = "case" OpName "(" CommaList(OpParam) ")" "->" ArmBody .
OpName      = { UpperIdent "." } LowerIdent .
OpParam     = LowerIdent | "_" .
Uses        = "uses" EffectRef { "," EffectRef } .
EffectRef   = QualUpper [ EffectArgs ] .
EffectArgs  = TypeArgs | PathEffectArgs | EndpointEffectArgs .
TypeArgs    = "[" CommaList(Type) "]" .
PathEffectArgs = "[" StringLit { "," StringLit } [ "," ] "]" .
EndpointEffectArgs = "[" EndpointArg { "," EndpointArg } [ "," ] "]" .
EndpointArg = StringLit "," PortArg .
PortArg     = IntLit [ ".." IntLit ] .
```

- Standard `File.Read` and `File.Write` take path scope arguments written as uninterpolated string literals. Listing multiple strings is shorthand expanding to a sequence of atoms with the same effect name. `Http.Connect` repeats pairs of a host string and a port integer or closed integer range: `Http.Connect["a.example", 443, "192.168.1.0/24", 80..81]` is two atoms. Trailing commas are allowed; empty brackets and partial pairs are rejected. An effect name without scope arguments denotes the full target range (`Top`).
- Expressions, string interpolation, and constant references cannot appear in scope arguments. The parser distinguishes tokens starting types from tokens starting ranges and checks argument kinds according to the resolved name: `File.Write[Integer]` is E0520, while `Failure.Fail["x"]` and arguments to user effects are E0513. Input that cannot be recovered syntactically produces ordinary syntax diagnostics. Range tokens and normalization are specified in [Effects](01-07-effects.md#closed-scope-arguments).
- Only standard `Failure.Fail[E]` takes one value type argument. Import it explicitly with `import Benitoite.Unofficial.Failure` and write `uses Failure.Fail[E]`. General `effect L[E]` cannot be declared. Type arguments on other effects, or missing/extra type arguments on `Fail`, are E0513.
- A second or subsequent effect reference with type arguments must be qualified with a module name. Unqualified `uses A, List[Integer]` continues to emit the E0209 suggestion to parenthesize the function type.
- A `Fail` clause is written `case Failure.raise(error) -> ...`. The clause returns the overall result of `handle` and cannot contain `resume` (E0516). Mixing it with ordinary operation clauses is E0518 with a suggestion to nest `handle` expressions.
- Operation declarations cannot have `uses`. Effect variables and type-constructor type parameters (`F[_]`) cannot be declared in an operation's type parameter list. Value type parameters of operations can carry built-in constraints (`equality`, `key`) and type class constraints, joined with `&` as on functions.
- The body of `handle` extends to the `with` starting the clause list. Each clause body extends to the next `case` or `end handle`, just like a `match` branch, and its value is the value of its last expression.
- After `case`, write the operation name in the same form used to call it in expressions: unqualified for operations of effects declared in the same module (`case write(message) ->`), and module-qualified for operations from other modules (`case Logging.write(message) ->`, `case Console.writeLine(s) ->`). Follow with one name or `_` per parameter; patterns cannot be written. Writing two clauses for the same operation in one `handle` is an error.
- `resume` must appear directly inside a `handle` clause. Writing it inside a lambda in a clause, inside a `lazy` body, inside a `match` guard, inside the callee or non-placeholder arguments of a placeholder-containing call, or outside any clause is an error. Inside a `handle` clause written within a guard or placeholder argument, that clause's own `resume` can be written.
- In `uses`, effects from other modules are qualified by module name (`Logging.Log`, `Console.Write`), while effects declared in the same module are written unqualified.
- Giving an effect the same name as its declaring module is an error. Giving an operation the same name as a top-level function or constant in the same module is also an error.
- When a handler is written in another language's syntax (such as `with handler do ...`, attempting to attach a handler with `with` at the start of an expression) or clauses are written `when op(args):`, diagnostics suggest `handle ... with case ... -> ... end handle`.

```text
effect Log
  function write(message: String) -> Unit
end effect

function sumPrices(items: List[Integer]) -> Integer uses Log
  write("items: ${List.length(items)}")
  return List.fold(xs: items, initial: 0, f: lambda(acc, value) return acc + value end lambda)
end function

function total(items: List[Integer]) -> Integer uses Console.Write
  return handle
    sumPrices(items)
  with
    case write(message) ->
      Console.writeErrorLine(message)
      resume(())
  end handle
end function
```

This example assumes a module containing `import Benitoite.Unofficial.IO.Console`.

### Attributes (first release)

[Decision] Attributes can be attached before top-level declarations. Before a method inside `implement`, only `@proofSteps` is permitted. The only attributes that alter evaluation semantics are `@builtin` and `@external`: `@builtin` attaches to bodyless functions, and `@external` attaches to bodyless functions and right-hand-side-less type declarations. `@extensible` changes usage requirements during type checking, `@opaque` restricts use of internal representation to the declaring module during name resolution, and `@proofSteps` sets the static decision step limit for refinements. Other attributes do not alter typing or evaluation semantics and indicate how the language implementation or tools handle the declaration. Rationale: To express declarations whose bodies come from another implementation via attributes without adding reserved words.

Update `TopItem` in the grammar as follows. All previously defined `TopItem` alternatives except `ImportDecl` are grouped under `Decl` so attributes can precede them; later sections add alternatives to `Decl`.

```text
TopItem     = ImportDecl | AttrDecl .
AttrDecl    = { Attribute [ NL ] } Decl .
Attribute   = "@" LowerIdent [ "(" CommaList(StringLit) ")" ]
            | "@" "proofSteps" "(" IntLit ")" .
Visibility  = "public" [ "(" "package" ")" ] .
Decl        = [ Visibility ] FnDecl
            | [ Visibility ] DataDecl
            | [ Visibility ] RecordDecl
            | [ Visibility ] TraitDecl
            | [ Visibility ] EffectDecl
            | ImplDecl .
```

- Attributes are written on a preceding line or on the same line before the declaration. Multiple attributes can be attached to a single declaration.
- Except for `@proofSteps`, attribute arguments are restricted to string literals without string interpolation.
- Attribute names are lowercase identifiers; `external`, `test`, `deprecated`, `builtin`, `extensible`, `opaque`, and `proofSteps` themselves are not reserved.
- User source is limited to the six attributes below. Any other attribute name is an error, and the diagnostic lists the valid attributes. Attaching the same attribute twice to one declaration is an error.
- Standard library source can also use `@builtin("name")` to declare built-in functions. A function declaration carrying `@builtin` omits `Body "end" "function"` and ends with its signature (through `Uses`; "Writing standard library source" in [Standard library](../03-interop/03-06-stdlib.md)). Writing `@builtin` in user source is an error.

| Attribute | Allowed declarations | Meaning |
|---|---|---|
| `@external("wasm", "path", "name")` | Top-level functions with no type parameters (`uses State` only when external types appear) and `type` without a right-hand side | A component provides the function body or type entity. Can combine with `public`/`public(package)` and `@deprecated`; cannot combine with `@test` or `@builtin` |
| `@opaque` | `public` or `public(package)` `data` and records | Exports the type name and value passing while restricting constructors, fields, updates, and internal-representation patterns to the declaring module |
| `@extensible` | `data` and records | Requires an unguarded variable or `_` covering future variants when matching from outside the defining package ([Algebraic data types and pattern matching](01-05-data-types.md#extensible-types)) |
| `@proofSteps(n)` | Top-level functions and methods inside `implement` | Sets the `steps` limit per leaf refinement proof query |
| `@test`, `@test("description")` | Functions | Marks a test function ([User program testing](../06-tooling/06-04-test-runner.md)) |
| `@deprecated("reason and migration target")` | Functions, constants, types, type aliases, records, type classes, effects | Marks as deprecated. Requires exactly one string argument and cannot be omitted; an empty string (`@deprecated("")`) is an error |

[Decision] `@extensible` takes no arguments. `@extensible()` is also accepted as 0 arguments, and the formatter preserves the parentheses. A string argument is E0817, a non-string argument is E0220, a duplicate is E0803, and attachment to declarations other than `data` or records is E0802. When the same attribute has both an argument error and an invalid target, only the earlier-detected argument error is reported. Attributes before constructors are disallowed (E0201). `@extensible` can combine with `@deprecated`.

[Decision] `@opaque` takes no arguments, and `@opaque()` is also accepted as 0 arguments with parentheses preserved. Any argument is E0818 (non-string is E0220), a duplicate is E0803, attachment to declarations other than `data` or records is E0802, and attachment to a non-public declaration is E0820. When argument and target errors overlap, the argument error is reported first. Combining with `@extensible` or `@external` is E0819 at the later attribute's position; combining with `@deprecated` is allowed.

[Provisional] Referencing a `@deprecated` declaration by name from outside that declaration causes the language implementation to emit a warning showing the attribute's string. Warnings do not halt checking or execution. Standard library declarations also use `@deprecated`. Warning diagnostic codes are specified in [Diagnostics engine](../02-impl/02-10-diagnostics.md).

```text
@deprecated("use String.split instead")
public function splitWords(s: String) -> List[String]
  return String.split(s: s, separator: " ")
end function
```

When an LLM writes attribute syntax from another language (`#[test]`, `[<Test>]`, `@Test`, and so on), the diagnostic suggests the Benitoite syntax.

[Decision] The argument of `@proofSteps(n)` is a single decimal integer literal representing a value from 1 through 18446744073709551615. Underscores are excluded from the value, and width suffixes do not affect this limit value. Values exceeding the limit are syntax errors. The unit to which the limit applies is specified in [Type checker](../02-impl/02-05-typechecker.md#decision-limits-and-steps-accounting).

On an implementation method, `@proofSteps` may appear on the preceding line or immediately before `function` on the same line. It must not appear on a type class method signature or default implementation, on `implement` itself, on an operation declaration or handler clause, or on a lambda. An invalid argument form or value gives E0807, a duplicate gives E0803, and a recognized attribute on an ineligible declaration gives E0802. An unknown attribute gives E0801. In a position that does not admit declaration attributes, it is an ordinary syntax error (E0201).

For example, the attribute can appear on the implementation of `describe`.

```text
trait Describe[T]
  function describe(value: T) -> String
end trait

implement Describe[Integer]
  @proofSteps(9000)
  function describe(value: Integer) -> String
    return "integer"
  end function
end implement
```

### External function declarations

[Decision] A function carrying `@external` omits its body and `end function`, ending at its return type. Parameters and return type must be concrete types; type parameters (including effect variables and constraints) cannot be written. Write `uses State` when the signature includes an external type, and omit `uses` otherwise. The three attribute arguments are the kind (`"wasm"` only), the relative path to the component, and the exported function name. [External functions](../03-interop/03-10-external-functions.md) specifies path and type checking.

[Decision] If the third argument contains `#`, the part before the last `#` is the exported interface name and the part after is the function name inside it; neither half can be empty. Without `#`, it is a function name directly under the world. Rationale: To let the same attribute form address functions inside exported interfaces as well.

[Decision] `@external("wasm", "path", "export-name") type Name` is an external type declaration without a right-hand side. It takes no type parameters, can carry `public`, `public(package)`, and `@deprecated`, and cannot carry `@test` or `@builtin`. The third argument addresses a resource using the same `#` splitting rule as functions. A right-hand-side-less `type` without `@external` is an error. Rationale: To show in the declaration that the external type's entity is provided by a component and distinguish it from ordinary type aliases.

### Constants (first release)

[Decision] Top-level constants can be declared with `const`. A constant's value is restricted to a constant expression determined before program execution.

```text
Decl        = ... | [ Visibility ] ConstDecl .
ConstDecl   = "const" LowerIdent ":" Type "=" Expr .
```

```text
const maxRetries: Integer = 3
public const defaultPort: Integer = 8000 + 80
const greeting: String = "hello, ${defaultPort}"
const primaryColors: List[Color] = [Color.Red, Color.Green, Color.Blue]
const statusNames: Map[Integer, String] = Map.fromList([Pair(200, "OK"), Pair(404, "Not Found")])
```

- Type annotations cannot be omitted. Constants take no type parameters.
- When the type ends with a short-form refinement type ("Refinement types" above), `=` and the value cannot follow it directly. In `const limit: refinement(v: Integer) where 0 < v = 10`, the predicate could also read `=` and the value, so this form is E0265. Enclose the type in parentheses, or close it with `end refinement`. Inside a predicate closed with `end refinement` or ended by `uses`, `=` is an equality comparison.

```text
const limit: (refinement(v: Integer) where 0 < v) = 10
const answer: refinement(v: Integer) where v = 42 end refinement = 42
```

- The expression on the right of `=` must be a constant expression. Allowed in constant expressions are: literals of basic types (including `Decimal`), names of other constants, constructor applications, record construction, list literals, `Pair` and `Triple` construction, basic-type operators (arithmetic, comparison, logical, `div`, `mod`), string interpolation embedding only constant expressions, and calls to `Map.fromList`, `Set.fromList`, `Map.empty()`, and `Set.empty()` (with constant-expression arguments only). Other function calls, lambdas, `if`, `match`, `block`, `lazy`, `with`, `handle`, and `try` cannot appear. Writing a non-constant expression is an error, and the diagnostic suggests writing a zero-argument function instead.
- Duplicate keys in a constant expression's `Map.fromList` argument or duplicate elements in `Set.fromList` are errors. There is no literal syntax for `Map` or `Set`.
- Constants are referenced by name. Calling a constant as a function (`maxRetries()`) is a type error, and the diagnostic suggests removing the parentheses.
- Constant evaluation, declaration ordering and cycles, and name collisions are specified in [Names, scope, and modules](01-03-names-modules.md) and [Evaluation semantics](01-08-evaluation.md). Rules for pattern variables and constant names are specified in [Algebraic data types and pattern matching](01-05-data-types.md).

[Decision] For direct calls to `Regex.compile` in function bodies, any `source` obtainable within the same constant-expression subset is additionally checked, rejecting invalid regular expressions. `Scope`'s `checkHost`, `checkPath`, and `checkEndpoint` also additionally check statically known arguments. These functions and `Regex.compile` itself are not added to top-level constant expressions. Typing and budget handling for these additional checks are specified in "Constant types (first release)" in [Type system](01-06-type-system.md).

### Type aliases (first release)

[Decision] Top-level type aliases can be declared with `type Name = Type`. An alias denotes the same type as its right-hand side. Value parameters follow the type parameters and use the same `name: Type` syntax as function parameters.

```text
Decl        = ... | [ Visibility ] AliasDecl .
AliasDecl   = "type" UpperIdent [ TypeParams ] [ ValueParams ] "=" Type .
ValueParams = "(" CommaList(Param) ")" .
```

```text
type UserId = Integer
type Validator[T] = function(value: T) -> Result[T, String]
type Bounded(n: Integer) = refinement(i: Integer) where 0 <= i and i < n
```

- `type` is used only for type aliases; algebraic data types are declared with `data`. Listing constructors after `type Name` without `=` (`type Shape ... end type`) is a syntax error, and the diagnostic suggests `data`.
- The right-hand side can be a refinement type in either form ("Refinement types" above). A short-form predicate ends at the end of the line, so write a predicate spanning lines in the long form.
- An alias can be used only in type positions; qualifying constructors or functions through an alias (`UserId.toString`) is not allowed.
- Alias typing rules (prohibition of recursion, type parameters, visibility) are specified in "Type aliases (first release)" in [Type system](01-06-type-system.md).
- When an LLM writes syntax from another language (Haskell/OCaml `type T = A | B`, Elm `type alias`, Kotlin/Swift `typealias`), diagnostics suggest the Benitoite syntax. Because `|` in `type T = A | B` is a rejected symbol ("Operators and delimiters" in [Lexical structure](01-01-lexical.md)), the diagnostic shows listing constructors one per line in a `data` declaration.

### Documentation comments (first release)

[Decision] Declaration documentation is written with `///` documentation comments, and module documentation with `//!` documentation comments. Documentation comment tokens are specified in "Comments" in [Lexical structure](01-01-lexical.md).

```text
//! Utilities for reading the application config.

import Benitoite.Unofficial.IO.File

/// Reads the port number from the config file.
///
/// Returns `Result.Error` when the file does not contain a number.
public function readPort(path: String) -> Result[Integer, String] uses File.Read
  bind text <- try File.readText(path) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
  return Integer.parse(String.trim(text)) |> Option.okOr(o: _, error: "not a number")
end function

record Server
  /// The TCP port to listen on.
  port: Integer
end record
```

- Consecutive `///` lines form a single documentation comment attached to the immediately following declaration. No blank lines or ordinary comment lines may appear between the documentation comment and the declaration. On attributed declarations, write documentation comment, attributes, then declaration.
- `///` can attach to top-level declarations (functions, constants, types, type aliases, records, type classes, effects) as well as type constructors, record fields, type class methods, and effect operations, and functions inside `implement`. It cannot attach to file-level `uses`, nor does a documentation comment before file-level `uses` carry over to a subsequent function.
- `//!` begins on line 1 of the file, or on the next line if a leading U+FEFF and shebang line ("Shebang lines (first release)" in [Lexical structure](01-01-lexical.md)) are present. Only spaces and tabs may precede `//!`. Preceding blank lines or ordinary comments cause `//!` to be treated as misplaced even if it appears before `import` declarations. Consecutive `//!` lines without intervening blank lines form one documentation comment; a `//!` after a blank line is treated as misplaced.
- A file containing only a `//!` documentation comment and no `import` or other declarations is valid and forms an empty module with no declarations.
- Writing documentation comments anywhere else (inside a function body, a trailing `///` at end of file, `//!` outside the file start, and so on) is a syntax error, and the diagnostic suggests replacing it with an ordinary `//` comment.
- Documentation comment content is treated as Markdown, and normal parsing does not validate Markdown formatting. The language implementation retains documentation attached to declarations. MCP and LSP servers exposing documentation alongside declaration types are excluded from the first release.
- When an LLM writes documentation comment syntax from other languages (`/** ... */`, `{-| ... -}`, `(** ... *)`, `@doc`), the diagnostic suggests `///`.
- The read-only API that extracts examples from documentation comments reads triple-backtick fences preceded by leading whitespace. Fences tagged `benitoite test`, `benitoite check`, `benitoite error`, and `benitoite` immediately followed by `output` are recognized as examples; untagged or `text` fences are counted as non-examples. Body lines strip only the single space immediately after the prefix while preserving remaining indentation and blank lines.
- `benitoite error` requires an immediately following `diagnostic` block, expecting every non-empty line to appear in the diagnostic report, with at least one line in documentation-comment examples consisting solely of an existing E-code. `output` specifies expected stdout including the trailing newline; omitting an immediately following `stderr` expects empty stderr. `files` and non-zero `exit` expectations are disallowed inside documentation comments. Unknown `benitoite` tags, unclosed fences, or missing expectations produce E0260 upon explicit extraction.
- Normal `test` does not extract documentation comments for execution. The read-only API returns the list of code, expectations, and source spans without executing them.

### Full first-release grammar

[Provisional] The following grammar combines "Grammar" above with the rules added and replaced by every `(first release)` section, together with the rules for "File header" and "External function declarations" added after the first release. The meaning and decision certainty of each rule follow its section. The ordering of top-level items (header metadata, `import` declarations, file-level effect declaration, then other declarations) is also expressed by this grammar.

Declarations carrying `@external` use `ExternalFnDecl` instead of `FnDecl` for functions and `ExternalTypeDecl` for external types; `Uses` restrictions follow "External function declarations".

```text
(* Program *)
Program     = [ NL ] [ ProgramBody [ NL ] ] .
ProgramBody = Header [ NL Items ]
            | Items .
Header      = HeaderItem { NL HeaderItem } .
HeaderItem  = "language" StringLit
            | "dependency" UpperIdent NL { HeaderField NL } "end" "dependency"
            | "package" UpperIdent NL { HeaderField NL } "end" "package"
            | "limits" NL { LimitField NL } "end" "limits" .
HeaderField = LowerIdent StringLit .
LimitField  = LimitKey StringLit .
LimitKey    = "proof-steps" | "max-call-stack" | "wasm-memory" | "wasm-fuel" | "wasm-transfer" .
Items       = ImportDecl [ NL Items ]
            | FileUses [ NL Decls ]
            | Decls .
FileUses    = "uses" EffectRef { "," EffectRef } [ "," ] .
Decls       = AttrDecl { NL AttrDecl } .
AttrDecl    = { Attribute [ NL ] } Decl .
Attribute   = "@" LowerIdent [ "(" CommaList(StringLit) ")" ]
            | "@" "proofSteps" "(" IntLit ")" .
Visibility  = "public" [ "(" "package" ")" ] .
Decl        = [ Visibility ] FnDecl
            | [ Visibility ] ExternalFnDecl
            | [ Visibility ] ExternalTypeDecl
            | [ Visibility ] ConstDecl
            | [ Visibility ] DataDecl
            | [ Visibility ] AliasDecl
            | [ Visibility ] RecordDecl
            | [ Visibility ] TraitDecl
            | [ Visibility ] EffectDecl
            | ImplDecl .

(* Import declarations *)
ImportDecl  = "import" UpperIdent { "." UpperIdent } [ "as" UpperIdent ] .

(* Function declarations *)
FnDecl      = "function" LowerIdent [ FnTypeParams ] "(" CommaList(Param) ")"
              "->" Type [ Uses ] Body "end" "function" .
ExternalFnDecl = "function" LowerIdent "(" CommaList(Param) ")" "->" Type [ Uses ] .
ExternalTypeDecl = "type" UpperIdent .
FnTypeParams = "[" FnTypeParam { "," FnTypeParam } [ "," ] "]" .
FnTypeParam = "effect" UpperIdent
            | TypeParamDecl [ ":" Constraint { "&" Constraint } ] .
Constraint  = QualUpper | LowerIdent .
TypeParamDecl = UpperIdent [ "[" "_" { "," "_" } "]" ] .
Param       = LowerIdent ":" Type .
Uses        = "uses" EffectRef { "," EffectRef } .
EffectRef   = QualUpper [ EffectArgs ] .
EffectArgs  = TypeArgs | PathEffectArgs | EndpointEffectArgs .
TypeArgs    = "[" CommaList(Type) "]" .
PathEffectArgs = "[" StringLit { "," StringLit } [ "," ] "]" .
EndpointEffectArgs = "[" EndpointArg { "," EndpointArg } [ "," ] "]" .
EndpointArg = StringLit "," PortArg .
PortArg     = IntLit [ ".." IntLit ] .

(* Constant declarations *)
ConstDecl   = "const" LowerIdent ":" Type "=" Expr .

(* Type, type alias, record, and type class declarations *)
DataDecl    = "data" UpperIdent [ TypeParams ] LineList(Variant) "end" "data" .
AliasDecl   = "type" UpperIdent [ TypeParams ] [ ValueParams ] "=" Type .
ValueParams = "(" CommaList(Param) ")" .
TypeParams  = "[" UpperIdent { "," UpperIdent } [ "," ] "]" .
Variant     = UpperIdent [ "(" CommaList(Type) ")" ] .
RecordDecl  = "record" [ NL ] UpperIdent [ TypeParams ] LineList(Field) "end" "record" .
Field       = LowerIdent ":" Type .
TraitDecl   = "trait" UpperIdent "[" TypeParamDecl [ ":" QualUpper { "&" QualUpper } ] "]"
              LineList(MethodSig) "end" "trait" .
MethodSig   = "function" LowerIdent [ FnTypeParams ] "(" CommaList(Param) ")" "->" Type [ Uses ] .
ImplDecl    = "implement" [ FnTypeParams ] QualUpper "[" Type "]" LineList(ImplMethod) "end" "implement" .
ImplMethod  = [ ProofStepsAttribute [ NL ] ] FnDecl .
ProofStepsAttribute = "@" "proofSteps" "(" IntLit ")" .
EffectDecl  = "effect" UpperIdent LineList(OpSig) "end" "effect" .
OpSig       = "function" LowerIdent [ FnTypeParams ] "(" CommaList(Param) ")" "->" Type .

(* Types *)
Type        = NamedTypeBase | OtherType | RefinedType .
NamedTypeBase = QualUpper ( ScopeArgs | [ TypeArgs ] [ TypeValueArgs ] ) .
OtherType   = "function" "(" CommaList(NamedType) ")" "->" Type [ Uses ]
            | "(" Type ")" .
TypeValueArgs = "(" CommaList(TypeValueArg) ")" .
TypeValueArg  = [ LowerIdent ":" ] Expr .
RefinedType = "refinement" "(" LowerIdent ":" Type ")" "where" Expr [ "end" "refinement" ] .
              (* "where" is the lowercase identifier where; "Refinement types" specifies where Expr ends *)
ScopeArgs   = "[" ScopeArg { "," ScopeArg } [ "," ] "]" .
ScopeArg    = UpperIdent | StringLit | EndpointArg .
QualUpper   = UpperIdent { "." UpperIdent } .

(* Statement sequences and statements *)
Body        = LineList(Stmt) .
Stmt        = BindStmt | Expr .
BindStmt    = ( "bind" | "shadow" ) Pattern [ ":" Type ] "<-" Expr .

(* Expressions *)
Expr        = "return" Expr
            | "try" TryOperand [ "or" TryAction ]
            | PipeExpr .
TryOperand  = Expr . (* Ends before or return / or die at the same nesting depth. See the try section. *)
TryAction   = "return" | "die" [ "(" Expr ")" ] .
PipeExpr    = OrExpr { "|>" OrExpr } .
OrExpr      = AndExpr { "or" AndExpr } .
AndExpr     = CmpExpr { "and" CmpExpr } .
CmpExpr     = AddExpr [ CmpOp AddExpr ] .
CmpOp       = "=" | "<>" | "<" | "<=" | ">" | ">=" .
AddExpr     = MulExpr { ( "+" | "-" ) MulExpr } .
MulExpr     = UnaryExpr { ( "*" | "/" | "div" | "mod" ) UnaryExpr } .
UnaryExpr   = ( "-" | "not" ) UnaryExpr | CallExpr .
CallExpr    = Primary { "(" CommaList(Arg) ")" } .
Arg         = [ LowerIdent ":" ] ( Expr | "_" ) .
NamedType   = LowerIdent ":" Type .
Primary     = Literal
            | InterpString
            | Name
            | "(" ")"
            | "(" Expr ")"
            | "[" [ ListElem { "," ListElem } [ "," ] ] "]"
            | IfExpr
            | MatchExpr
            | Lambda
            | RecordExpr
            | "block" Body "end" "block"
            | "lazy" Body "end" "lazy"
            | WithExpr
            | HandleExpr
            | "resume" "(" Expr ")" .
Literal     = IntLit | FloatLit | DecimalLit | StringLit | CharLit | "true" | "false" .
InterpString = StrStart Expr [ ":" FormatSpec ] { StrMid Expr [ ":" FormatSpec ] } StrEnd .
FormatSpec  = [ Align ] [ Sign ] [ "#" ] [ "0" ] [ Width ] [ Precision ] [ Kind ] .
Align       = "<" | ">" | "^" .
Sign        = "+" .
Width       = NonZeroDigit { Digit } .
Precision   = "." Digit { Digit } .
Kind        = "d" | "b" | "o" | "x" | "X" | "f" | "s" | "c" .
NonZeroDigit = "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" .
Digit       = "0" | NonZeroDigit .
ListElem    = Expr | ".." Expr .
Name        = { UpperIdent "." } ( LowerIdent | UpperIdent ) .
RecordExpr  = QualUpper "(" [ ".." Expr "," ] FieldArg { "," FieldArg } [ "," ] ")" .
FieldArg    = LowerIdent ":" Expr .
IfExpr      = "if" Expr "then" Body { "else" "if" Expr "then" Body } [ "else" Body ] "end" "if" .
MatchExpr   = "match" Expr "with" [ NL ] Arm { NL Arm } [ NL ] "end" "match" .
Arm         = "case" Pattern { "," Pattern } [ "if" Expr ] "->" ArmBody .
ArmBody     = Stmt { NL Stmt } .
Lambda      = LambdaHeader ( Body "end" "lambda" | ShortBody ) .
LambdaHeader = "lambda" "(" CommaList(LambdaParam) ")" [ "->" LambdaResult [ Uses ] ] .
LambdaResult = QualUpper [ TypeArgs | ScopeArgs ] | OtherType | RefinedType .
ShortBody   = Stmt . (* Keep the entire lambda on one physical line, leaving outer delimiters *)
LambdaParam = LowerIdent [ ":" Type ] .
WithExpr    = "with" WithBind { "," WithBind } "do" Body "end" "with" .
WithBind    = LowerIdent "=" Expr .
HandleExpr  = "handle" Body "with" [ NL ] HandleArm { NL HandleArm } [ NL ] "end" "handle" .
HandleArm   = "case" OpName "(" CommaList(OpParam) ")" "->" ArmBody .
OpName      = { UpperIdent "." } LowerIdent .
OpParam     = LowerIdent | "_" .

(* Patterns *)
Pattern     = "_"
            | LowerIdent
            | [ "-" ] IntLit
            | StringLit
            | CharLit
            | "true" | "false"
            | "(" ")"
            | QualUpper [ "(" CommaList(Pattern) ")" ]
            | QualUpper "(" FieldPat { "," FieldPat } [ "," ".." ] [ "," ] ")"
            | RangeEnd ".." RangeEnd
            | "[" [ ListPatElem { "," ListPatElem } [ "," ] ] "]" .
FieldPat    = LowerIdent ":" Pattern .
RangeEnd    = [ "-" ] IntLit | CharLit .
ListPatElem = Pattern | ".." [ LowerIdent ] .
```

In a `Type` position, `[` is parsed as a candidate scope-argument list if it is immediately followed by `StringLit`, `StrStart`, or `IntLit`, or if standalone uppercase names and elements starting with those tokens are mixed directly inside the same square brackets. Under this parse, if the name does not accept scope arguments or the element kinds or counts do not match, E0520 is reported.

For example, given an alias `Pair` with two `path` parameters, `Pair["/a", "/b"]` starts with a closed element and `Pair[P, "/b"]` mixes a name and a closed element. `Pair[P, P]` with only names and no closed elements is parsed with type-argument syntax and each name is resolved as a range variable from its declared position; arity diagnostics for the names-only case follow [Type system, "Type aliases (first release)"](01-06-type-system.md#type-aliases-first-release).

With names alone, too few names give E0410 once the supplied names resolve in their declared positions. An extra name is resolved as an ordinary type name, so an extra range variable gives E0304 and an extra resolvable type name gives E0410. A scope-argument list with a closed element instead gives E0520 if the range kinds or counts do not match.

Rules not determined by this grammar alone are listed below; each either rejects a subset of sequences accepted by the grammar or chooses a unique parse:

| Rule | Defining section |
|---|---|
| Tokenization, keywords and reserved words, and where `NL` is emitted | [Lexical structure](01-01-lexical.md) |
| Longest-match parsing of the list after `uses` | The `[Decision]` following "Grammar" in this chapter |
| Distinguishing record construction/patterns from constructor calls/patterns by the token after `(` following `QualUpper` | "Records (first release)" in this chapter |
| Matching the construct name after `end` with the block being closed | "Blocks and statements" in this chapter |
| Conditions for `bind` versus `shadow` and not hiding visible local names | "Blocks and statements" in this chapter, "Shadowing" in [Names, scope, and modules](01-03-names-modules.md) |
| Distinguishing a branch-list `with` from a resource-scope `with` by the following token | "Resource scopes (first release)" in this chapter, "Line breaks as separators" in [Lexical structure](01-01-lexical.md) |
| Parsing `if` immediately after `else` as continuing the same `if` | "Conditionals" in this chapter |
| Locating files for `import` names, optional `as`, and what each segment of a qualified name refers to | "Modules and imports (first release)" in this chapter, [Names, scope, and modules](01-03-names-modules.md) |
| Diagnostics for `implement` without a type class name | "Type classes (first release)" in this chapter |
| `uses` and effect variables on operation declarations, valid positions for `resume`, duplicate operation clauses, and effect/operation name collisions | "Effect declarations and handlers (first release)" in this chapter |
| Attribute names, allowed target declarations, per-attribute arguments, and duplicate attributes | "Attributes (first release)" in this chapter |
| Restricting constant right-hand sides to constant expressions | "Constants (first release)" in this chapter |
| Where the predicate of a refinement type ends (long and short forms, lambda result types, and before `=` of a constant) | "Refinement types", "Lambdas", and "Constants (first release)" in this chapter |
| Valid positions for documentation comments | "Documentation comments (first release)" in this chapter |
| Requiring at least one field in a record declaration (syntax error) | "Records (first release)" in this chapter |
| Parsing guard `if`, binding variables in alternatives, matching range endpoint kinds, and `..` count in list patterns | "Pattern extensions (first release)" in this chapter, [Algebraic data types and pattern matching](01-05-data-types.md) |
| Valid positions for `return`, paths failing to `return`, and statements after `return` | "`return`" in this chapter, [Type system](01-06-type-system.md) |
| Expansion of pipes and placeholders | "Pipes" and "Placeholders for partial application" in this chapter, [Core calculus and desugaring](01-12-core-calculus.md) |

### Syntax excluded from the first release

The first-release syntax consists solely of "Grammar" and the sections of this chapter carrying `(first release)`. The syntax of "File header" and "External function declarations" and numeric literal suffixes were added afterward. Constructs not specified in this chapter are excluded from the first release: for example, loop constructs (`for`, `while`, `loop`), exception-catching syntax, parenthesized tuples, and `Map`/`Set` literals are not provided.

### Example

An example program written within the "Grammar" subset. Library names and `uses IO` are illustrative placeholders, as in "Programs and declarations" above.

```text
data Shape
  Circle(Float)
  Rect(Float, Float)
end data

function area(s: Shape) -> Float
  return match s with
    case Shape.Circle(r) -> 3.14159 * r * r
    case Shape.Rect(w, h) -> w * h
  end match
end function

function totalArea(shapes: List[Shape]) -> Float
  return shapes
    |> List.map(f: lambda(value) return area(value))
    |> List.fold(initial: 0.0, f: lambda(acc, value) return acc + value end lambda)
end function

function main() -> Unit uses IO
  bind shapes <- [Shape.Circle(1.0), Shape.Rect(2.0, 3.0)]
  Console.writeLine(Float.toString(totalArea(shapes)))
end function
```
