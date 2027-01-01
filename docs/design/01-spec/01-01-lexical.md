# Lexical structure

## Purpose and scope

This chapter specifies the rules for splitting a source file's sequence of characters into a sequence of tokens. It covers the character set, whitespace and line breaks, comments, identifiers, keywords, literals (integer, floating-point, string, and character), operators and delimiters, and statement separation by line breaks.

This chapter specifies the lexical elements of the first release as well as the sized numeric literal suffixes and the reservation of `die` added afterward.

## Background

The skeleton of the surface syntax is as follows. Statements are separated by line breaks. Operations with external effects are written in direct style, and functions with external effects are called like ordinary functions. Functions are applied in the form `f(x: x, y: y)` and are not curried. The rules for assembling expressions and statements from token sequences are specified in [Syntax](01-02-syntax.md), and the value ranges and semantics of literals are specified in [Basic types semantics](01-04-types-basic.md).

Among the syntax selection criteria ([Goals and design principles](../00-overview/00-01-goals.md)), the rules in this chapter prioritize having few places where meaning changes implicitly by context. Therefore, forms that look alike but mean different things, or differences caused by invisible characters, are reported as errors rather than interpreted with another meaning.

## Specification

### Source files and character set

[Provisional] A source file must be UTF-8 encoded text. A file containing an invalid UTF-8 byte sequence is a lexical error. A leading U+FEFF (byte order mark) at the start of a file is ignored. U+FEFF at any other position is an error.

[Provisional] Outside string literals, character literals, and comments, only printable ASCII characters (U+0021–U+007E), space (U+0020), tab (U+0009), and line breaks may appear. Writing any other character (such as full-width space U+3000, non-breaking space U+00A0, or control characters) outside them is a lexical error, to prevent invisible or visually similar characters from causing surface appearance and meaning to diverge. Inside string literals, character literals, and comments, any Unicode character can be written except as restricted in the next paragraph and below.

[Decision] Bidirectional control characters — U+061C, U+200E, U+200F, U+202A–U+202E, U+2066–U+2069 — and U+FEFF anywhere other than the start of a file are lexical errors even inside string literals, character literals, and comments. To include these characters as values in a string or `Character`, write the escape `\u{...}`. Right-to-left script characters themselves (Arabic, Hebrew) can be written inside string literals, character literals, and comments.

### Shebang lines (first release)

[Decision] When a source file starts with `#!` (immediately after a leading U+FEFF if present), everything from `#!` up to immediately before the first line break is skipped as a shebang line. A shebang line produces no token and does not affect program meaning. The line break of the shebang line is kept, and line numbering counts the shebang line as line 1. Like comments, a shebang line can contain any Unicode character (subject to the same restrictions on bidirectional control characters and U+FEFF in the preceding section).

```text
#!/usr/bin/env benitoite
//! Summarize the access log.

import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  Console.writeLine("done")
end function
```

- A shebang line can be written in any source file; writing one in an imported module file is not an error.
- `#` anywhere other than the start of a file is a lexical error.
- An OS treats a file as having a shebang only when byte 0 of the file is `#!`. A shebang line in a file with a leading U+FEFF is accepted by the lexer, but does not work for OS launch. The recommended form of a shebang line and its handling in the CLI are specified in [CLI](../06-tooling/06-01-cli.md).

### Line breaks

[Provisional] A line break is LF (U+000A) or the sequence CR LF (U+000D U+000A). Both are treated as a single line break. CR not followed by LF is an error.

In principle, a line break separates statements. The rules governing when a line break is treated as a separator and when it is not are specified in "Line breaks as separators" below.

### Whitespace

[Provisional] Space (U+0020) and tab (U+0009) only separate tokens and do not themselves produce tokens. The amount of leading indentation on a line does not affect meaning.

### Comments

[Provisional] A comment runs from `//` to the end of the line. A comment acts only as a token separator and does not affect program meaning. Multiline comment syntax (such as `/* */`) is not provided, to avoid adding multiple syntaxes for the same role (principle 5).

`//` inside a string literal does not begin a comment.

[Decision] Comments beginning with `///` and `//!` are documentation comments. `///` documents the immediately following declaration, and `//!` documents the file's module. Documentation comments act like other comments as token separators and are also treated as comment-only lines in line-break separation (below). The lexer preserves the contents of documentation comments in a form that the parser can attach to declarations. Body spans are retained in correspondence with the source UTF-8 byte ranges before stripping the prefix, the single space immediately following it, and CR LF. Valid positions for documentation comments are specified in "Documentation comments (first release)" in [Syntax](01-02-syntax.md). A comment starting with four or more `/` characters (`////`) is an ordinary comment, not a documentation comment.

### Token kinds

A token is one of an identifier, a keyword, a literal, an operator or delimiter, or a newline token (`NEWLINE`). The lexer scans the source from the beginning and takes the longest matching token at each position.

### Identifiers

[Provisional] Identifiers are divided into two kinds by their leading character:

| Kind | Form | Use |
|---|---|---|
| Lowercase identifier | Begins with an ASCII lowercase letter or `_`, followed by ASCII letters, digits, or `_` | Variables, functions, arguments |
| Uppercase identifier | Begins with an ASCII uppercase letter, followed by ASCII letters, digits, or `_` | Types, data constructors, modules, effects |

A single `_` alone is not an identifier, but a delimiter (wildcard and placeholder). A name starting with `_` of two or more characters (such as `_unused`) is a lowercase identifier.

Identifiers consist solely of ASCII characters. There is no limit on identifier length.

Dividing kinds by leading character makes it possible to tell from spelling alone whether a name in a pattern binds a new variable or matches a data constructor ([Algebraic data types and pattern matching](01-05-data-types.md)).

### Keywords

[Decision] The following 37 words are keywords. None except `record` can be used as an identifier. There are no reserved words other than keywords ("Tokens" in [Lexer and parser](../02-impl/02-03-frontend.md)).

```text
and  bind  block  case  data  die  div  effect  else  end  false  function  if  lambda  match
mod  not  or  return  shadow  then  true  type  uses  with
const  do  handle  implement  import  lazy  public  record  refinement  resume  trait  try
```

[Decision] `record` can also be used as a lowercase name in positions that expect a name. Parameter names, argument labels, value references, and binding names are treated uniformly. It cannot be used as a record field name and is rejected in declarations, construction, update, and patterns. In a position that begins a declaration, it introduces a record declaration. Rationale: To allow using the explicit contract name in `Log.emit(record: ...)` with ordinary function types and calls.

`effect` is used for effect variable declarations and effect declarations. `end` closes blocks; `lambda` introduces lambdas; `then` is used in `if`; `match`, `with`, and `case` are used for pattern-matching expressions; `bind` and `shadow` are used for local binding statements; `data` declares algebraic data types; `type` declares type aliases; `and`, `or`, and `not` are logical operators; `div` and `mod` are integer division and remainder operators; `return` returns a value from function and lambda bodies. `with` is also used for resource scopes. `handle` and `resume` are used for user-defined effects and handlers. `block` introduces block expressions; `lazy` introduces explicit laziness; `do` separates the binding list of a resource-scope `with` from its body. `trait` and `implement` are used for type classes and their implementations; `try` is used for returning `Result.Error` and `Option.None` to the caller; `record` declares records; `refinement` introduces refinement types (`refinement(x: T) where p`); `const` declares constants; `import` and `public` are used for module imports and visibility.

[Provisional] Abbreviations of the keywords `function`, `public`, and `implement` (`fn`, `pub`, `impl`) and `mut` are not reserved. Keywords are written without abbreviation.

[Decision] `as` is not a keyword. `as` has meaning only inside `import` declarations and can be used as an identifier elsewhere. `permissions` is not a keyword either. `language`, `dependency`, `package`, and the field names inside their blocks are not reserved; they have meaning only in the positions specified in "File header" in [Syntax](01-02-syntax.md).

`equality`, `key`, and `ordered` are not keywords either. They are parsed as built-in constraints in type parameter constraint positions, with `ordered` restricted to standard library source ("Type classes (first release)" in [Syntax](01-02-syntax.md)). Elsewhere they can be used as identifiers.

[Decision] `die` is a keyword and can be used only in the failure action of `try` specified in [Syntax](01-02-syntax.md). It cannot be used as a name or standalone expression. `Die`, `died`, and `dieLater` are not keywords and can be used as identifiers.

[Decision] When `die` is used as an identifier, E0216 reports that it is a keyword and cannot be used as a name. The same rule applies to variables, functions, arguments, labels, fields, import aliases, and names after a dot. Other keywords also cannot be used as names, and are rejected with E0201, E0203, E0246, or similar depending on position.

[Decision] Attribute names are parsed as lowercase identifiers after `@` and are not keywords. `external`, `test`, `deprecated`, `builtin`, and `extensible` are handled specially only in attribute position ("Attributes (first release)" in [Syntax](01-02-syntax.md)). `extensible` can also be used as an ordinary identifier. Argumentless `@extensible` can be attached to `data` and record declarations.

[Provisional] Control-flow words from other languages (`for`, `while`, `loop`, `break`, `continue`), `where`, and `switch` are not reserved. `as` is also not reserved (it has meaning only inside `import` declarations). `switch` is not reserved because `match` is the keyword for pattern-branching expressions. `where` has meaning only after the head `refinement(x: T)` of a refinement type ("Refinement types" in [Syntax](01-02-syntax.md)) and can be used as a name elsewhere.

[Decision] `async`, `await`, `spawn`, and `select` are not reserved. Concurrency is written using functions such as `Task.await`, `TaskGroup.spawn`, and `Task.race` together with resource scopes. These words can be used as ordinary names.

[Decision] `let`, `of`, and `when` are neither keywords nor reserved. Writing `let x = e` at the start of a statement or `case target of` produces syntax-error diagnostics suggesting `bind`/`shadow` or `match ... with` ("Blocks and statements" and "Pattern matching" in [Syntax](01-02-syntax.md)).

[Provisional] Words for syntax with no planned use (`class`, `instance`, `var`, `mutable`, `module`, `derive`) are not reserved. A word becomes a keyword only if a decision is made to add syntax that uses it.

### Integer literals

[Provisional] An integer literal has one of the following forms:

| Form | Examples |
|---|---|
| Decimal | `0`, `42`, `1_000_000` |
| Hexadecimal | `0xff`, `0xFF_FF` |
| Octal | `0o755` |
| Binary | `0b1010_0101` |

- A decimal integer literal other than `0` itself must not start with `0` (`007` is an error), to avoid misreading as octal.
- Hexadecimal, octal, and binary prefixes are lowercase only (`0x`, `0o`, `0b`). Hexadecimal digits can be uppercase or lowercase.
- `_` is a digit separator and does not affect value. `_` can appear only between two digits; placing `_` immediately after a prefix, at the start, at the end, or consecutively is an error.
- Integer literals do not include a sign. `-1` is an expression applying unary `-` to the integer literal `1` ([Syntax](01-02-syntax.md)).

The value ranges represented by integer literals and the handling of out-of-range literals are specified in [Basic types semantics](01-04-types-basic.md).

[Decision] One of the following lowercase suffixes can be attached immediately after the digit sequence. An integer literal without a suffix always has type `Integer`. The rules for radix, leading zero, and `_` between digits are the same regardless of whether a suffix is present.

| Suffix | Type | Examples |
|---|---|---|
| `s8`, `s16`, `s32`, `s64` | `Integer8`, `Integer16`, `Integer32`, `Integer64` (alias `Integer`) | `42s32`, `0o177s8`, `1_000s16` |
| `u8`, `u16`, `u32`, `u64` | `UnsignedInteger8` (alias `Byte`), `UnsignedInteger16`, `UnsignedInteger32`, `UnsignedInteger64` | `0xffu8`, `0b1010u16`, `18446744073709551615u64` |

Rationale: To keep width and signedness visible in the surface text and prevent a literal's type from changing based on the expected type.

### Floating-point literals

[Provisional] A floating-point literal consists of a decimal digit sequence, a decimal point `.`, and a decimal digit sequence, optionally followed by an exponent. The exponent consists of `e` or `E`, an optional sign (`+` or `-`), and a decimal digit sequence. A form without a decimal point that has only an exponent (`1e10`) is also a floating-point literal.

- At least one digit is required both before and after the decimal point; `1.` and `.5` are errors.
- The digit sequence before the decimal point (or before the exponent when there is no decimal point) must not start with `0` except for `0` itself (`00.5` and `01e5` are errors; `0.5` and `0e5` are valid). The digit sequences after the decimal point and in the exponent may start with `0` (`1.05`, `1e05`).
- The rules for the digit separator `_` are the same as for integer literals.
- Hexadecimal floating-point literals are not provided.

The values and rounding of floating-point literals are specified in [Basic types semantics](01-04-types-basic.md).

[Decision] A floating-point literal can take one lowercase suffix `f32` or `f64` (`1.5f32`, `1e-3f32`, `2.0f64`), giving type `Float32` or `Float64` (alias `Float`), respectively. Without a suffix, the type is always `Float`. Either a decimal point or an exponent is required; `1f32` is an error and must be written `1.0f32`.

Rationale: To preserve the lexical distinction between integers and floating-point numbers and add only the part indicating type.

### Decimal literals (first release)

[Decision] Literals for `Decimal` ([Basic types semantics](01-04-types-basic.md)) are provided. A `Decimal` literal consists of a decimal digit sequence, or a decimal digit sequence, decimal point `.`, and decimal digit sequence, followed by the suffix `m` (`12m`, `1.25m`, `1_000.50m`).

- The rules for digits around the decimal point, leading `0`, and the digit separator `_` are the same as for floating-point literals.
- Exponents are not allowed (`1e3m` is an error). Hexadecimal, octal, and binary forms are not provided.
- The suffix must be lowercase `m` (`1.5M` is an error).

### Characters immediately following numeric literals

[Decision] Letters, digits, and `_` immediately following a number are scanned as part of the same token, and only a longest exact match against the suffixes above is accepted. Any trailing text that is not a valid suffix, or identifier characters following a suffix, is a lexical error; it is not split into two tokens. `12abc`, `0xfg`, `1s128`, `1S8`, `1u8x`, `1_s8`, and `1.0s32` are errors. A floating-point literal immediately followed by `.` and a digit (`1.5.2`) is also an error.

Trailing `f32` or `f64` on a hexadecimal literal is read as hexadecimal digits. For example, `0xfff32` is an unsuffixed hexadecimal integer; it is not read as an integer with a floating-point suffix.

An `m` immediately following a decimal digit sequence or a decimal number containing a decimal point is included in the same token as the `Decimal` literal suffix. Duplicate suffixes are rejected. Identifier characters immediately following a suffix are likewise a lexical error (`1.5mm`, `1u8m`, and `2mod` are errors; write `2 mod 3` with whitespace).

### String literals

[Provisional] A string literal is a sequence of characters enclosed in double quotes `"`. A single string literal must fit on one line; a line break inside a literal is an error. Multiline strings and raw strings are specified below.

The following escape sequences can be used inside string literals:

| Escape | Character represented |
|---|---|
| `\n` | LF (U+000A) |
| `\r` | CR (U+000D) |
| `\t` | Tab (U+0009) |
| `\\` | `\` |
| `\"` | `"` |
| `\$` | `$` |
| `\u{H}` | Unicode scalar value H, where H is 1 to 6 hex digits; surrogates (U+D800–U+DFFF) and values above U+10FFFF are errors |

Any character after `\` not listed above is an error.

Control characters (U+0000–U+001F and U+007F), except tab, cannot be written directly in a string literal; write them using escapes.

[Decision] Inside a string literal, the span from `${` to the matching `}` is a string interpolation expression. When `$` is not followed by `{`, `$` is treated as a literal character.

- Between `${` and `}`, write one expression optionally followed by a format specification `:spec`. An empty `${}` is an error. The separation between expression and format specification is specified in "String interpolation (first release)" in [Syntax](01-02-syntax.md). Comments and physical line breaks cannot be written inside a format specification either.
- Other string literals (including nested string interpolations) can appear inside the expression. After `${`, the lexer tokenizes using ordinary lexical rules and returns to the remainder of the string literal at the first `}` outside character and string literals. `{` and `}` are not used as tokens anywhere other than as string-interpolation delimiters.
- Comments cannot be written inside a string interpolation expression; `//` between `${` and `}` is an error.
- The rule that a string literal fits on one line also applies to string interpolation expressions; a line break inside the expression is an error.
- To write `${` literally, escape it with `\$`.

[Provisional] The lexer splits a string literal containing string interpolation into the following tokens interleaved with the tokens of each expression. A string literal without string interpolation is a single token (a string literal).

| Token | Span | Span in example `"a${x}b${y}c"` |
|---|---|---|
| Interpolation start (`StrStart`) | From opening `"` through the first `${` | `"a${` |
| Interpolation middle (`StrMid`) | From `}` after an expression through the next `${` | `}b${` |
| Interpolation end (`StrEnd`) | From `}` after the last expression through closing `"` | `}c"` |

The string value represented by each token (`a`, `b`, `c` in the example above) is the character sequence after unescaping. Grammar rules are specified in "String interpolation (first release)" in [Syntax](01-02-syntax.md).

Expression typing and value-to-string conversion rules are specified in [Type system](01-06-type-system.md) and [Basic types semantics](01-04-types-basic.md).

### Multiline strings and raw strings (first release)

[Decision] Multiline strings `"""..."""` and raw strings `r"..."` and `r"""..."""` are provided. Ordinary string literals `"..."` fit on a single line.

```text
bind page <- """
    <html>
      <p>Hello, ${name}</p>
    </html>
    """
bind digits <- r"\d+"
```

[Provisional] The rules for multiline strings are as follows:

- Begin with `"""` followed immediately by a line break. Writing characters on the same line after the opening `"""` is an error.
- Close on a line containing only leading whitespace (U+0020 and tab) followed by `"""`. Continuation of the expression (such as `)` or `,`) may follow the closing `"""` on the same line.
- The whitespace sequence preceding the closing `"""` is stripped from the start of every line. Every non-whitespace-only line that does not begin with that exact whitespace sequence is an error; mismatches between spaces and tabs are also errors. Whitespace-only lines become empty lines after stripping.
- The line break immediately after the opening `"""` is excluded from the content. The line break before the closing `"""` is included in the content. In the example above, `page` consists of three lines from `<html>` through `</html>`, each ending with a line break.
- A trailing `\` at the end of a line omits that line's line break from the content.
- Escape sequences and string interpolation (`${...}`) work as in ordinary string literals and are processed after stripping indentation. `"` and `""` can be written unescaped; write `\"""` to include `"""` in the content. String interpolation expressions fit on a single line, just as in ordinary string literals.
- Line breaks enter the content as U+000A regardless of the source file's line-ending style.

[Provisional] The rules for raw strings are as follows:

- `r"..."` does not process escape sequences or string interpolation. `\` and `$` enter the content verbatim. Neither `"` nor line breaks can appear inside it.
- `r"""..."""` is a multiline raw string. Its opening, closing, indentation stripping, and line-break handling are the same as for multiline strings, except that a trailing `\` is not processed either. `"""` cannot appear inside it.
- Whitespace cannot appear between `r` and `"`. Although `r"` has the same character sequence as identifier `r` followed by a string literal, no grammar rule makes that sequence a valid expression, so it is lexed as the start of a raw string.

Multiline strings and raw strings without string interpolation are single string-literal tokens. Line breaks inside multiline strings are not subject to the line-break separation rules (below).

### Character literals

[Provisional] A character literal is a single Unicode scalar value enclosed in single quotes `'` (`'a'`, `'あ'`, `'\n'`). Its type is `Character` ([Basic types semantics](01-04-types-basic.md)).

- Write either one character or one escape sequence inside the quotes. An empty character literal (`''`) or one containing two or more characters is an error.
- Escape sequences are the same as for string literals (including `\$`) plus `\'` (representing `'`). `"` can be written directly in a character literal. Inside a string literal, `'` can be written directly and `\'` is an error.
- Restrictions on control characters and bidirectional control characters are the same as for string literals ("Source files and character set" above). A character literal can represent any Unicode scalar value; characters that cannot be written directly are written using escapes.
- A single visual character composed of multiple scalar values (a character with combining marks or an emoji composed of multiple scalar values) cannot be written in a character literal. When reporting this error, the diagnostic indicates using a string literal instead.

### Operators and delimiters

[Provisional] The operators and delimiters are as follows:

```text
+   -   *   /
=   <>  <   <=  >   >=
|>  ->  <-  :   ,   .
(   )   [   ]   _
```

In addition, `@` is used for attributes ("Attributes (first release)" in [Syntax](01-02-syntax.md)).

`=` is used for the equality comparison operator and in `with` bindings, constant declarations, and type alias declarations. `<-` is the arrow in local binding statements (`bind x <- e`, `shadow x <- e`). By the longest-match rule ("Token kinds" above), `x <-1` is tokenized as `x`, `<-`, `1`, not `x < -1`; to compare `x` with `-1`, place whitespace between `<` and `-`. `->` is used before the return type in function types, function declarations, and lambdas, and between pattern and body in `match` and `handle` branches. The logical operators are the keywords `and`, `or`, and `not`. Integer division and remainder operators are the keywords `div` and `mod`.

Writing symbols not listed above (standalone `|`, `%`, `;`, `#`, `?`, `~`, `^`, `` ` ``, and so on) or `{`, `}`, `==`, `!=`, `&&`, `||`, `!`, `=>` outside string literals, character literals, and comments is an error. These symbols are not accepted as tokens; because the suggestion depends on the syntactic context where the symbol appears, they are reported by the parser rather than the lexer ("Lexical errors" in [Lexer and parser](../02-impl/02-03-frontend.md)). When constructs from other languages are used, diagnostics suggest the following: for `;`, separate statements with line breaks; for `{` and `}`, close blocks with `end` and the construct name, and for a refinement written as `T{x | p}` after a type, write `refinement(x: T) where p`; for `==` and `!=`, use `=` and `<>`; for `&&`, `||`, and `!`, use `and`, `or`, and `not`; for `%`, use `mod`; for `=>`, write `match` branches as `case pattern ->`; for `?`, use prefix `try`.

The following symbols also exist: `..` is used in record construction and patterns, and `&` joins multiple type class constraints on a type parameter.

```text
..  &
```

Operator precedence and associativity are specified in [Syntax](01-02-syntax.md), and types and semantics are specified in [Basic types semantics](01-04-types-basic.md) and [Type system](01-06-type-system.md).

### Line breaks as separators

[Decision] At the end of a line containing a short lambda ("Lambdas" in [Syntax](01-02-syntax.md)), the opening of that lambda is closed before applying the rules for outer brackets, blocks, and continuation. Even when outer parentheses or square brackets treat line breaks as whitespace, the single-physical-line condition for a short lambda is maintained. A line break after a trailing line comment is outside the body. A lambda with an explicit closing delimiter keeps its block open until that delimiter, as before.

[Decision] Statements are separated by line breaks; `;` is not used.

[Provisional] The lexer decides whether to emit a `NEWLINE` token or treat a line break as whitespace using the following rules. After resolving short-lambda boundaries, it uses the token immediately before the line break, the token immediately after it, and the kinds of open brackets and blocks. Comment-only lines and blank lines are treated as absent during ordinary continuation decisions, though they are counted when checking a lambda's physical line and the position immediately after its end.

Open brackets and blocks are tracked as follows:

- Parentheses `(` and square brackets `[` are closed by their matching closing brackets.
- The parentheses of the head `refinement(x: T)` of a refinement type are counted as parentheses. When `where` follows the head's `)` on the same line and ends the line, it opens the predicate of the long form, which is closed by `end refinement`. A short-form predicate, which begins on the `where` line, opens nothing and ends at the end of that physical line ("Refinement types" in [Syntax](01-02-syntax.md)).
- The keywords `lambda`, `if`, `match`, `with`, `block`, `lazy`, and `handle` open a block. A block is closed by `end` followed by that keyword (`end lambda`, `end if`, and so on). A short lambda's opening closes at the boundary above. However, `if` immediately following `else` continues the same `if` and does not open a new block.
- A `with` whose next token (skipping line breaks and comments) is `case` begins the branch list of `match` or `handle` and does not open a new block. Any other `with` is a resource scope and opens a block ("Resource scopes (first release)" in [Syntax](01-02-syntax.md)).
- An `if` appearing after `case` and before the branch's `->` in `match` or `handle` is a guard ("Pattern extensions (first release)" in [Syntax](01-02-syntax.md)) and does not open a block.
- Function, type, record, type class, implementation, and effect declarations do not appear inside parentheses and are not counted as open blocks.

[Decision] A physical line break immediately after `return` becomes `NEWLINE` with priority over the rules below. This holds even inside brackets or when the next token is an operator, and even across trailing comments, blank lines, or comment-only lines, so a return value is never started on a subsequent line. Consecutive `NEWLINE` tokens are collapsed into one. The value-less action `or return` also ends under this rule; continuation around `or` follows the operator rules below. Rationale: To keep the start of a value-requiring `return` unambiguous and report a missing value before execution.

1. If the innermost open bracket or block is `(`, `[`, or the predicate of a long-form refinement, the line break is treated as whitespace. If the innermost open construct is a keyword-opened block, the rules below apply just as outside brackets.
2. If the token immediately before the line break cannot end an expression or statement, the line break is treated as whitespace. These tokens are binary operators (`+ - * / div mod = <> < <= > >= and or |>`), `not`, `->`, `<-`, `:`, `,`, `.`, opening brackets (`(`, `[`), `&`, and the keywords `bind`, `block`, `case`, `const`, `data`, `do`, `effect`, `else`, `function`, `handle`, `if`, `implement`, `import`, `lambda`, `lazy`, `match`, `public`, `shadow`, `then`, `trait`, `try`, `type`, `uses`, and `with`. However, a keyword immediately following `end` (the construct name in `end if`, `end function`, and so on) ends a block and is excluded from this rule.
   `record` is excluded from this rule because it can also be a value name. In a record declaration, `NEWLINE` may appear between `record` and the type name (`RecordDecl` in [Syntax](01-02-syntax.md)). When used as a value name, statement separation is preserved even if the next line begins with an uppercase identifier (except for continuation under rules 1 and 3).
3. If the token immediately after the line break is a continuation token that cannot begin an expression, the line break is treated as whitespace. These tokens are binary operators other than `-` (`+ * / div mod = <> < <= > >= and or |>`), `.`, `->`, `<-`, and the keywords `then`, `else`, and `do`. `with` is excluded from this rule because it can begin an expression as a resource scope.
4. Otherwise, a `NEWLINE` token is emitted at the line break. Consecutive `NEWLINE` tokens are collapsed into one.

Rule 3 excludes `-` because `-` can begin an expression as a unary operator; `not` is excluded for the same reason. A `-` at the start of a line is treated as beginning a new statement. If written intending to continue the previous line, it typically produces a non-`Unit` expression statement and is reported as a type error ("Blocks and statements" in [Syntax](01-02-syntax.md)). However, if that line is the last statement of a block, the expression starting with `-` becomes the block's value and is not an error if the type matches.

Under these rules, all of the following forms parse as intended:

```text
bind total <- price
  * quantity

bind n <- lines
  |> List.filter(p: lambda(value) return value <> "" end lambda)
  |> List.length

if ready then
  start()
else
  wait()
end if

match response with
  case Result.Ok(body) -> body
  case Result.Error(message) ->
    Console.writeLine(message)
    ""
end match

List.forEach(xs: items, f: lambda(value)
  bind name <- Item.name(value)
  Console.writeLine(name)
end lambda)
```

In the `match` example, the line breaks immediately after `with` and `->` are treated as whitespace by rule 2. Line breaks between statements in a branch body and before the next `case` become `NEWLINE`. In the last example, because the `lambda` block is opened inside `(`, the line break between the `bind` statement and the `Console.writeLine` statement acts as a statement separator.

A function declaration's return type may start on the next line from `->`. Because `->` is a rule 3 token, the line break after `)` is treated as whitespace.

```text
function double(x: Integer)
  -> Integer
  return x * 2
end function
```

On the other hand, breaking the line after `match target` and writing `with` at the start of the next line is not allowed. Because `with` is not a rule 3 token, the line break becomes `NEWLINE`, leaving the `match` expression without `with`. This form is reported as a syntax error, and the diagnostic indicates writing `with` at the end of the preceding line.
