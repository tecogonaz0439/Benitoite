# Formatter


## Purpose and scope

This chapter specifies the formatter used by CLI `fmt`. It covers formatting rules (inter-token spacing, indentation, comments, blank lines, line endings and characters, multiline strings), formatter input, post-format verification, handling of files with syntax errors and standard library source, and formatter testing. The formatter's input representation depends on information retained by [Lexer and parser](../02-impl/02-03-frontend.md).

## Background

The formatter is invoked via CLI `fmt`. The `fmt` command line, `--check`, exit status, and overwrite procedure (temporary file and rename) are specified in "`fmt` command line (first release)" in [CLI](06-01-cli.md) and are not repeated here. `fmt` operates on syntax only and performs neither name resolution nor type checking.

Formatting rules presuppose the rules of [Lexical structure](../01-spec/01-01-lexical.md) and [Syntax](../01-spec/01-02-syntax.md). In particular, statements are separated by line breaks, and whether a line break acts as a statement separator (`NEWLINE`) or whitespace depends on surrounding tokens and open brackets/blocks ("Line breaks as separators" in [Lexical structure](../01-spec/01-01-lexical.md)). Leading indentation does not affect program meaning ("Whitespace" in the same chapter). When surface syntax is revised, the rules in this chapter are revised accordingly.

## Specification

[Decision] Named arguments and parameter names in function types are preserved without reordering arguments from source order. A single space is placed after the colon in named arguments and type annotations. Because reordering into declaration order during formatting would change the order of side effects, labels and the author's order are preserved.

### Formatting principles

[Decision] The formatter has no configuration. Indentation width, inter-token spacing, and blank-line counts are fixed by the language implementation and cannot be changed via settings files or options. Rationale: Because scripts are written primarily by LLMs and users touch code only for small surface edits, there is little need to customize formatting style.

[Decision] The formatter preserves author-placed line-break positions and adjusts only intra-line spaces, indentation, blank lines, trailing spaces, and the trailing newline at end of file. It imposes no line-length limit, neither wraps long lines nor joins lines. Line breaks between `public` and `(package)` are also preserved, indenting the line starting with `(package)` one level deeper as a continuation line; the declaration body and `end` take that continuation line's depth as reference. Rationale: Because line breaks separate statements, moving line breaks could change statement boundaries and alter program meaning.

[Decision] Whether a lambda has an explicit terminator preserves the author's choice. Short lambdas keep parameters, type annotations, and body on the same physical line without automatically adding or removing `end lambda`. Rationale: Preserves the author's terminator choice and body extent as well as the single-line rule in "Lambdas" in [Syntax](../01-spec/01-02-syntax.md).

[Decision] Bare `try` and explicit `or return`, `or die`, and `or die(message)` preserve the author's choice of failure action and optional message. Actions are never auto-inserted onto bare `try`, and `die` messages remain re-parseable as the same expression. Failure actions remain after the input expression without moving pipes across parentheses. Line breaks around `or` and comment order are preserved, and in short lambdas the failure action stays on the same physical line. Rationale: Formatting that alters action presence or input extent would fail to preserve the author's chosen syntax.

[Decision] The formatter modifies only whitespace and indentation and neither adds nor removes tokens. It neither inserts nor removes parentheses, neither inserts nor removes trailing `,`, and does not reorder `import` declarations. Rationale: Enables comparing token sequences and syntactic spans before and after formatting in "Post-format verification" below.

By these rules, formatted output is uniquely determined by the original source's token sequence, the presence of line breaks between tokens, and comment bodies and order. This output is called the source's **canonical form**. Even with the same token sequence, canonical form differs if author-placed line breaks differ. Formatting a source already in canonical form yields the same source (idempotence).

The following sections specify individual formatting rules and verification procedures. All rules in the sections below are [Provisional].

Integer literals in `@proofSteps(n)` preserve their original lexeme including underscores and width suffixes.

### Inter-token spacing

[Provisional] A single space is placed between two adjacent tokens on the same line, except at the positions in the table below. Leading spaces on a line are determined by indentation (next section), and no spaces are placed at the end of a line.

| Position | Example |
|---|---|
| After `(` or `[`, and before `)` or `]` | `f(x)`, `[1, 2]`, `()` |
| Before `(` of the head of a refinement type | `refinement(p: Integer) where 1 <= p` |
| Before `(` opening type-alias value parameters or type value arguments | `type Window[T](n: Integer)`, `Bounded(List.length(xs))` |
| Before `,` | `f(a: a, b: b)` |
| Before `:` | `x: Integer`, `bind n: Integer <- 0` |
| Before and after `.` | `Console.writeLine` |
| After `..`, and before `..` unless preceded by `,` | `Person(..p, age: 1)`, `[first, ..rest]`, `90..100` |
| Before `(` or `[` opening call argument lists, declaration/lambda/operation parameter lists, function-type parameter type lists, type-argument/scope-argument/type-parameter lists, constructor/record pattern parentheses, attribute argument lists, and `(` in `public(package)` | `f(x)(y)`, `List[Integer]`, `function getOr[A](opt: Option[A], default: A)`, `lambda(x)`, `function(x: Integer) -> Integer`, `implement[T: Show] Show[Option[T]]`, `resume(())`, `public(package)` |
| After unary `-` | `-x`, `-(a + b)` |
| After `@` | `@test` |
| After interpolation start/middle tokens (`StrStart`, `StrMid`), and before interpolation middle/end tokens (`StrMid`, `StrEnd`) | `"total: ${total}"` |

Everywhere outside the table, one space is inserted: around binary operators (including `=`, `->`, `<-`, `|>`, `&`, `and`, `or`, `div`, `mod`), after `,` and `:`, and around keywords. A single space is also placed before `(` or `[` opening parenthesized expressions, list literals, list patterns, `()` values, or parenthesized types (`return (x)`, `not (a or b)`, `case [x, ..rest] ->`, `else (if b then 1 end if)`). Immediately after `(`, `[`, or unary `-`, however, the table rule takes precedence (`f((a))`, `-(x)`). Because `not` is a keyword, one space follows it.

In a refinement type, the `(` and `)` of the head sit flush against the binder and the base, one space follows `:` after the binder, and one space is placed before and after `where`, as around keywords (`refinement(p: Integer) where 1 <= p`). Range parameters place one space between `range` and the name and after `:`, as in `[range R: path]`. When writing a value-parameterized alias as a lambda return type in `-> (Bounded(n))`, the outer parentheses form a parenthesized type, so one space precedes `(`.

`<-` columns across consecutive binding statements are not aligned. Regardless of differing lengths of `bind`/`shadow` or left-hand names, one space precedes `<-`. Aligning them would change whitespace on neighboring lines whenever one name changed, widening diffs (the same reason trailing-comment columns are not aligned).

Whether a space precedes `(` or `[` depends on whether the bracket opens a call/argument list or groups an expression/type, and cannot be decided from the preceding token alone. The formatter determines this from parse results ("Input representation" below). The distinction between unary `-` and binary `-` is handled the same way.

[Decision] Format specifications in string interpolation preserve their original lexeme without applying ordinary operator or numeric-literal spacing rules. The expression is formatted normally, spaces between the expression and the format colon are removed, no spaces are added within valid format specifications after the colon, and the specification sits flush against the closing `}`. For example, `${n :#08x}` becomes `${n:#08x}` and `${f(value:n):>8}` with a named argument becomes `${f(value: n):>8}`. Invalid format specifications are rejected with E0262 without modifying the file.

[Decision] Scope-argument shorthands preserve their original bracketed group rather than expanding into a sequence of atoms. String lexemes, hostname casing, IP/CIDR spelling, integer radices and underscores, and range order are left unchanged. Ranges normalized by name resolution are not used in formatted output. Brackets and spacing/indentation of each element follow type-argument rules, with no spaces around port `..`.

Expression, interpolation, or constant-reference elements not accepted as scope arguments are copied verbatim from the original source from first token to last, preserving internal spaces, indentation, blank lines, and comments. Separators outside those elements follow ordinary formatting rules.

### Indentation

[Provisional] One indentation level is 2 spaces. Lines beginning a top-level declaration (including `import` declarations and attributes) have level 0. A line's level is determined by its first token—specifically, the first token of a line whose start is not inside a string token (multiline string content lines and closing `"""` lines). Multiline string content lines are shifted per "Multiline strings" below.

[Decision] File-level effect declarations are retained after `import` declarations and before ordinary declarations. Their role is determined from the original AST, without copying them into individual function `uses` clauses. Effect order and comments are preserved, and inputs with type errors are still formatted syntactically. The declaration's first line is at level 0, continuation lines are one level deeper, and lines inside type-argument brackets follow ordinary indentation rules. Top-level declaration blank-line rules apply before and after the declaration.

To determine line levels, opening, separator, and closing tokens for each construct are defined as follows. The line containing an opening token is called the construct's opening line.

| Construct | Opening token | Lines at the same level as the opening line | Lines one level deeper than the opening line |
|---|---|---|---|
| Function declarations (with body), algebraic data type / record / type class / implementation / effect declarations | `function`, `data`, `record`, `trait`, `implement`, `effect` | Lines starting with `end` | Body statements, constructors, fields, methods, operations, and function declaration lines inside implementations |
| Terminated `lambda`, `with`, `lazy` | Same keyword | Lines starting with `end` | Body statement lines, and 2nd and subsequent binding lines of `with` |
| Long-form refinement types | `refinement` | Lines starting with `end` | Predicate lines |
| `if` | `if` (excluding `if` immediately after `else`) | Lines starting with `else` or `end` | Branch statement lines |
| `match` | `match` | Lines starting with `end` | Branch lines starting with `case` (branch body statement lines are one level deeper than their `case` line) |
| `handle` | `handle` | Lines starting with `with` (opening the clause list) or `end` | Body statement lines, and clause lines starting with `case` (clause body statement lines are one level deeper than their `case` line) |
| Parentheses, brackets | `(`, `[` | Lines starting with the matching closing token | Element lines inside brackets |

Function, algebraic data type, record, type class, implementation, and effect declarations are not counted as block openers by the line-break separator rule ("Line breaks as separators" in [Lexical structure](../01-spec/01-01-lexical.md)), but are treated as opening tokens for indentation. The `with` opening `match` branches or `handle` clauses and guard `if` in branches are not opening tokens. Because `match`'s `with` is written on the same line as `match <target>` ("Pattern matching" in [Syntax](../01-spec/01-02-syntax.md)), it never starts a line.

The single statement of a short lambda body is not given block-indentation or blank-line roles. Calls, brackets, and single-line blocks inside that statement follow their respective construct rules.

A line's indentation level is determined by applying the following rules in order:

1. If the line's first token is a closing token (`end`, `)`, `]`), `else` of `if`, or `with` opening `handle` clauses, the level equals that of its construct's opening line.
2. If the line's first token is `case` for a `match` branch or `handle` clause, the level is one deeper than the `match` or `handle` opening line.
3. If the line's first token is the first token of a sequence item, the level follows the table above for its enclosing construct. Sequence items are statements, top-level declarations with their attributes and `import` declarations, constructors/fields/methods/operations/function declarations inside declarations, `with` bindings, and elements inside brackets (arguments, list elements, field arguments, pattern elements, type arguments, scope arguments, etc.). Statements in an `if` branch are one level deeper than the `if` or `else` line starting that branch; statements in a `match` branch or `handle` clause body are one level deeper than their `case` line.
4. Any line matching none of the above is a continuation line, indented one level deeper than the starting line of the innermost sequence item containing its first token. Under this rule, `match` branches and `handle` clauses also count as sequence items (continuation lines of a branch or clause header are one level deeper than its `case` line). Multiple continuation lines of a single item share the same level.

By rule 4, all of the following are indented one level deeper as continuations of the preceding line:

```text
bind total <- price
  * quantity

bind n <- lines
  |> List.filter(p: lambda(value) return value <> "" end lambda)
  |> List.length
```

When multiple constructs open on a single line, the innermost construct's opening line determines the level, so indentation increases by only one level:

```text
List.forEach(xs: items, f: lambda(value)
  bind name <- Item.name(value)
  Console.writeLine(name)
end lambda)
```

Body statements of `lambda` are one level deeper than the line opening `lambda`. Because `end lambda)` starts with `end`, it sits at the same level as the line opening `lambda`.

In the same way, the predicate lines of a long-form refinement type are one level deeper than the line opening `refinement`, and `end refinement` sits at the same level as that line. By rule 4, a continuation line of the predicate is one level deeper than the first line of the predicate:

```text
type Window[T](n: Integer) = refinement(xs: List[T]) where
  List.length(xs) = n
    and 0 < n
end refinement
```

File-header items also sit at level 0, with fields of `dependency` and `package` indented one level deeper than their opening line and `end` at the same level as the opening line.

### Comments

Indent an implementation method’s `@proofSteps` and its preceding documentation comments at the method’s depth. Keep the order of comments, attribute, and declaration. Formatting the result again leaves it unchanged.

[Provisional] Comment bodies are not modified, including spaces and tabs inside them, except that trailing spaces are removed ("Line endings and characters" below). No space is inserted after `//`.

[Provisional] Comments written on the same line after code (trailing comments) remain on that line separated from the preceding token by one space. Trailing-comment columns on consecutive lines are not aligned, because changing one line would alter whitespace on neighboring lines and widen diffs.

[Provisional] Comment-only lines sit at the same level as the next code line (skipping comment-only and blank lines). However, if that code line starts with a closing token (`end`, `)`, `]`), the comment sits at the interior level of the closing construct (one level deeper than its opening line). Lines starting with `else`, or `with` opening `handle` clauses, also place preceding comments at the interior level when the preceding branch or body has no statements. Rationale: In a branch or body consisting solely of comments, the comments belong to its interior. If no code line follows, the level is 0. Under this rule, a comment before `else` after a non-empty branch aligns with `else`, and a comment before `end if` aligns with branch statements.

[Provisional] Documentation comments (`///`, `//!`) are indented as comment-only lines by the same rules. Because `///` lines immediately precede the declaration they document ("Documentation comments (first release)" in [Syntax](../01-spec/01-02-syntax.md)) and the formatter does not move lines, attachment to declarations is preserved. Blank-line rules (next section) never insert blank lines between `///` lines and declarations or attributes. `//!` lines stay at the top of the file (immediately after any shebang line).

### Blank lines

[Provisional] A blank line is a line containing only spaces and tabs, or an empty line. Content lines of multiline strings are not treated as blank lines. Blank lines are normalized by the following rules:

- Place exactly one blank line between file-header items, and between the last header item and the first `import` or declaration.
- Place exactly one blank line between the last line of a top-level declaration (including `import` declarations) and the next line: insert one if absent, and collapse two or more into one. Place none if no line follows (end of file).
- However, when an `import` declaration follows an `import` declaration, or a constant declaration follows a constant declaration, preserve author-placed blank lines collapsed to at most one, without inserting one if absent. The same applies when comment-only lines appear between the two declarations.
- Remove blank lines between attribute lines and their declaration.
- Inside blocks, brackets, and long-form refinement predicates, preserve author-placed blank lines collapsed to at most one.
- Remove blank lines before the first line inside a construct (the line after its opening line, counting comment-only lines) and before lines starting with a closing token, `else`, or `with` opening `handle` clauses. Construct interiors are blocks, branch/clause bodies, declaration interiors, brackets, and long-form refinement predicates. Before `case` lines of `match` branches and `handle` clauses, preserve blank lines collapsed to at most one.
- Remove leading blank lines at the start of the file. Preserve blank lines after shebang and `//!` lines collapsed to at most one.
- Remove trailing blank lines at the end of the file.

A file with a blank line between `///` lines and a declaration or attribute triggers E0228 and is not formatted.

The span of a top-level declaration includes its attributes and documentation comments, from its first line through its `end` line (or the line of its last token for declarations without `end`). If a trailing comment follows on the declaration's last line, that line is the last line. When comment-only lines appear between declarations, place one blank line immediately after the preceding declaration and preserve at most one author blank line between the comment-only lines and the next declaration.

### Line endings and characters

[Provisional] Source characters are normalized as follows:

- Line endings are LF; CR LF is converted to LF, including line breaks inside multiline strings. Because multiline string values always use U+000A regardless of source line endings ("Multiline strings and raw strings (first release)" in [Lexical structure](../01-spec/01-01-lexical.md)), values do not change.
- Tabs outside string literals, character literals, and comments are recomputed by indentation and inter-token spacing rules: leading tabs become indentation spaces, and inter-token tabs become either one space or no space per the table above. Tabs inside string literals, character literals, and comments are untouched.
- Trailing spaces and tabs are removed, except trailing spaces on non-empty content lines of multiline strings, which belong to the string value and are left unchanged.
- Files end with a single newline; one is added if missing on the last line.
- A leading U+FEFF (byte order mark) at the start of a file is preserved if present and not added if absent.
- Shebang lines are preserved verbatim, including any trailing spaces.

Trailing spaces in documentation comment bodies are also removed. Because Markdown's two-trailing-space hard line break is lost under this rule, write hard line breaks in documentation comments with a trailing `\` (CommonMark [trailing `\`](https://spec.commonmark.org/0.31.2/#hard-line-break) hard line break).

### Multiline strings

[Provisional] Content lines and the closing `"""` line of a multiline string (`"""` or `r"""`) are shifted by the same amount as the indentation change of the line containing the opening `"""`:

- Let `a` be the indentation character count of the line containing the opening `"""` before formatting, and `b` after formatting, counting each space or tab as 1 character.
- If `b > a`, prepend `b - a` characters to each non-empty content line and to the closing `"""` line. The prepended character is the first character (space or tab) of the pre-format whitespace before the closing `"""`, or space if that whitespace is empty.
- If `b < a`, remove `a - b` characters from the start of those lines, without exceeding the character count of the whitespace before the closing `"""`.
- Blank content lines become empty lines. Because whitespace-only lines become empty after indentation stripping ([Lexical structure](../01-spec/01-01-lexical.md)), the string value does not change.

Because every non-empty content line starts with the whitespace prefix before the closing `"""`, shifting preserves the relative offset between stripped indentation and content, leaving the string value unchanged. Because the opening line's post-format indentation is canonical-form indentation, a second formatting pass has `a = b` and does not move content lines.

### Formatting example

[Provisional] Formatting the following source produces the second source:

```text
import Benitoite.Unofficial.IO.Console
data Shape
    Circle(Float)
    Rect(Float,Float)
end data
function area(s: Shape)->Float
    return match s with
    case Shape.Circle(r)  ->  3.14159*r*r    // circle
    case Shape.Rect(w,h)->
    w*h
    end match
end function
function main() -> Unit uses Console.Write


    bind shapes<-[ Shape.Circle(1.0), Shape.Rect(2.0,3.0) ]
    // total area
    bind total <- shapes
    |> List.map(f: lambda(value) return area(value))
    |> List.fold(initial: 0.0, f: lambda (acc, value) return acc+value end lambda)
    Console.writeLine("total: ${ total }")
end function
```

```text
import Benitoite.Unofficial.IO.Console

data Shape
  Circle(Float)
  Rect(Float, Float)
end data

function area(s: Shape) -> Float
  return match s with
    case Shape.Circle(r) -> 3.14159 * r * r // circle
    case Shape.Rect(w, h) ->
      w * h
  end match
end function

function main() -> Unit uses Console.Write
  bind shapes <- [Shape.Circle(1.0), Shape.Rect(2.0, 3.0)]
  // total area
  bind total <- shapes
    |> List.map(f: lambda(value) return area(value))
    |> List.fold(initial: 0.0, f: lambda(acc, value) return acc + value end lambda)
  Console.writeLine("total: ${total}")
end function
```

Before and after formatting, the token sequence and the presence of line breaks between tokens are identical. What changed are inter-token spaces, indentation, blank lines between declarations (inserted), the blank line before the first line of `main`'s body (removed), and spaces before the trailing comment. The body of the `Shape.Rect(w, h)` branch stays on the next line because the author placed a line break after `->`, indented one level deeper than its `case` line. The two lines starting with `|>` are continuation lines of the `bind total` statement and sit one level deeper than the statement.

### Input representation

[Provisional] The formatter lexes and parses each file individually ([Lexer and parser](../02-impl/02-03-frontend.md)), taking the following three inputs. Per-file parsing, formatting, and post-format verification run on a thread with a 64 MiB stack just like checking stages, reporting panics on that thread as internal errors ("Function calls and the language implementation stack" in [Pipeline](../02-impl/02-01-pipeline.md)).

| Input | Purpose |
|---|---|
| Sequence of tokens and line-break markers produced by tokenization (each with a `span`) | Provides token sequence, author line-break positions, blank-line positions, and multiline string indentation; serves as the source for emitting formatted tokens |
| Comment list (body, kind, `span`) | Writes comments back onto their original lines |
| AST | Provides original scope-argument groups and element spans, construct opening/separator/closing tokens ("Indentation" table above), first tokens of sequence items, whether `(` or `[` opens a call or argument list, and whether `-` is unary or binary |

Because line-break separator judgment counts only `lambda`, `if`, `match`, `with` (excluding branch-list openers), `lazy`, and `handle` as block openers ("Line breaks as separators" in [Lexical structure](../01-spec/01-01-lexical.md), "Processing flow" in [Lexer and parser](../02-impl/02-03-frontend.md)), indentation inside function or algebraic data type declarations cannot be determined from the token stream alone. Whether `case` belongs to a `match` branch or a `handle` clause, and whether `if` is a guard, are also determined by parsing. Therefore, the formatter traverses the AST to build a table keyed by token `span` recording the roles required by indentation and spacing rules (opening/separator/closing token, first token of a sequence item, call bracket, unary `-`).

Formatted output is not produced by pretty-printing the AST. Instead, the formatter walks the token and line-break marker stream from start to finish, emitting token lexemes verbatim and inserting the spaces, indentation, blank lines, and comments determined by the rules above, because author line-break positions are absent from the AST and remain on spans of the token/line-break stream. Multiline string tokens emit their lexeme line by line, shifting content lines per the previous section.

### Post-format verification

[Provisional] Before writing formatted output to a file, the formatter lexes the formatted output and verifies that the following two items match the pre-format source:

- Token sequence: compared on the stream after line-break separator judgment (including `NEWLINE`). Tokens are compared by kind plus: token value for string tokens (string literals and interpolation start/middle/end, using indentation-stripped values for multiline strings), kind alone for `NEWLINE` and end-of-input, and lexeme for all other tokens (since newline lexemes convert from CR LF to LF). A `NEWLINE` immediately preceding end-of-input is excluded from comparison (since the trailing-newline rule can introduce a final `NEWLINE` that does not separate statements).
- Comment sequence: compared in order by comment kind and body with trailing spaces stripped.

[Provisional] In addition, both pre-format and post-format sources are parsed to verify the absence of lexical and syntax errors, using the same error scope that rejects formatting in "Files with syntax errors" below. Because documentation comment attachment to declarations depends on line adjacency rather than token sequence alone ("Comments and documentation comments" in [Lexer and parser](../02-impl/02-03-frontend.md)), comparing tokens and comments alone cannot verify it.

[Decision] From parse results, the formatter compares for every lambda (including nested ones) its overall and body token ranges, terminator kind, and explicit terminator token range or omitted-body end. Ranges are half-open intervals of sequential token numbers excluding line-break markers, `NEWLINE`, and end-of-input. Lambdas are matched across the tree by start-token order and overall range. For short lambdas, it also verifies that all tokens from start through body end lie on the same physical line. Rationale: Byte offsets and absolute line numbers change during formatting, whereas token numbers allow comparing body membership and terminator correspondence before and after formatting.

[Provisional] If verification fails to match or finds syntax errors, the file is left unmodified and an internal error is reported; formatting continues for remaining files and `fmt` exits with exit status 3 ("`fmt` command line (first release)" in [CLI](06-01-cli.md)). `--check` runs the same verification before comparing formatted output against the original file. If verification passes and formatted output is byte-identical to the original file, the file is not overwritten.

This verification catches formatter implementation bugs that alter tokens or turn line breaks into or out of statement separators before overwriting files. It also verifies physical-line and body/terminator correspondence of lambdas so formatting never changes syntactic extents or type-checking results.

### Files with syntax errors

Source starting a `return` value on the next line also triggers E0201 and is left unformatted and unmodified. The formatter has no feature for migrating code by joining lines. Valid continuation lines after a value starting on the same physical line as `return` are formatted preserving original line-break positions.

[Provisional] Files with lexical errors (diagnostic codes `E01nn`) or syntax errors (`E02nn`) are neither formatted nor overwritten; diagnostics are written to standard error and formatting continues for remaining files, because an AST recovered from syntax errors (containing error nodes) cannot determine indentation roles. Diagnostic code categories are specified in "Diagnostic codes" in [Diagnostics engine](../02-impl/02-10-diagnostics.md).

[Provisional] Files having only other errors reported by the parser (attribute errors E0801, E0803, E0804; invalid `resume` position E0509; unknown or duplicate header fields E0901–E0906, etc.) are formatted just like files with type-checking errors, and `fmt` does not print those diagnostics.

### Standard library source

[Provisional] Standard library source bundled with the language implementation ("Writing standard library source" in [Standard library](../03-interop/03-06-stdlib.md)) is also stored in canonical form formatted by this chapter's rules. Because standard library source contains bodyless `@builtin` function declarations, it needs to be parsed as standard library source ("Standard library source syntax" in [Lexer and parser](../02-impl/02-03-frontend.md)). Since CLI `fmt` parses inputs as user source, standard library source is verified in compiler tests by invoking the formatter function flagged as standard library source (next section).

### Testing

[Provisional] The formatter is verified by the following tests; test kinds and organization are specified in [Compiler testing strategy](../07-quality/07-03-compiler-testing.md):

| What is verified | Test |
|---|---|
| Individual formatting rules (spacing table, indentation rules, comments, blank lines, line endings and characters, multiline strings) | `fmt` mode of golden tests: place expected canonical form in `.formatted` and verify that formatting the formatted output again leaves it unchanged (idempotence) |
| Bare and explicit `return`, nested failure actions, input pipes, interpolation, and comment preservation | `fmt` golden tests, also verifying post-format verification including re-parsing and idempotence |
| `--check` exit status and reporting of changed files | `fmt-check` mode of golden tests |
| `check` diagnostics unchanged after formatting, and formatting idempotence | Automatically verified by the test runner across all `check` and `run` golden tests |
| No internal errors on arbitrary input, idempotence, and diagnostics before/after formatting | Fuzzing |
| Short-lambda same physical line, body/terminator preservation, comments, blank-line removal before terminators, and idempotence | Per-stage unit tests: format mixed/nested inputs via the public formatting function and compare against expected canonical form |
| Post-format verification detects token-sequence, comment, and lambda-boundary differences | Per-stage unit tests: pass modified tokens, dropped comments, multi-line short forms, and altered terminators to the verification function |
| Bundled standard library source is in canonical form | Per-stage unit tests: format every module as standard library source and verify that the result is identical to the original |
