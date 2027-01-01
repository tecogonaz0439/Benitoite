# Lexer and parser

## Purpose and scope

Implementation strategy of the lexer and parser, error recovery, and AST structure. Also covers through which stages comments and original tokens are retained and how the syntax tree is used for execution and the formatter.

This chapter specifies the first-release ([Roadmap](../00-overview/00-03-roadmap.md)) language implementation. Lexical and grammar rules themselves are defined in [Lexical structure](../01-spec/01-01-lexical.md) and [Syntax](../01-spec/01-02-syntax.md); this chapter specifies how to implement them.

## Background

A `span` is a required field on every token and AST node ([Source management and spans](02-02-source-and-spans.md)). If a checking stage finds an error, the next stage does not run, while within each stage processing recovers to report as many errors as possible ([Pipeline](02-01-pipeline.md)). Lexical analysis and parsing run for each file as the loading stage reads it ([Pipeline](02-01-pipeline.md)).

## Specification

### Processing flow

[Provisional] Lexical analysis and parsing run per file in the following three passes.

1. Tokenization: Read the source bytes from start to end and produce a sequence of tokens and line-break markers. If the start of the file (immediately after a leading U+FEFF if present) begins with `#!`, skip through the character before the first line break as a shebang line while retaining the line-break marker ("Shebang lines (first release)" in [Lexical structure](../01-spec/01-01-lexical.md)). Comments are omitted from the token sequence and collected in a separate list.
2. Line-break resolution: For each line-break marker, decide whether to emit `NEWLINE` or discard it as whitespace according to the rules in "Line breaks as separators" in [Lexical structure](../01-spec/01-01-lexical.md). Because the rules inspect the tokens immediately before and after the line break as well as open delimiters and keyword block kinds, this pass runs after tokenization in a single scan carrying a stack of open delimiters and blocks.
3. Parsing: Build an AST from the token sequence containing `NEWLINE`.

[Decision] During line-break resolution, a line break immediately after `KwReturn` becomes `NEWLINE` ahead of both delimiter-internal line-break omission and next-line continuation-token checks. `KwReturn` is excluded from preceding continuation tokens while remaining classified as a keyword, with no branch depending on whether the preceding token is `or`. In parsing, `parse_return` requires a value and attaches the `return_value_line` guidance and a secondary span on `return` to E0201 only when immediately followed by `NEWLINE`, recovering without consuming the next line as the value. This guidance is not attached to errors occurring after a value has begun.

The line-break resolution pass maintains the stack as follows.

- The `(` immediately after `refinement` is pushed as a parenthesis marked as the head of a refinement type. When the `)` closing such a head is followed on the same physical line by `where` and a line break, the `where` pushes a long-form refinement opener, which is popped by `end refinement`. An `end refinement` pops nothing unless the innermost entry is a long-form refinement opener, so the same-line `end refinement` of a short form leaves the outer entries in place. A short form pushes nothing and ends with its physical line.
- For recovery of the brace form reported with E0263 ("Diagnostics for other-language syntax" below), a `{` immediately following a token that can end a type (an uppercase name, `die`, `)`, or `]`), and followed by the form the parser reads as a brace-form refinement, is also pushed as a refinement opener. A `}` closes the innermost block-brace opener (below) that lies above the innermost entry that is a delimiter (a parenthesis, a bracket, or a refinement opener) or a keyword block (`lambda`, `block`, `lazy`, `with`, `handle`, `if`, or `match`), or, when there is none, the innermost refinement opener pushed by `{`; a long-form opener is closed only by `end refinement`. Line breaks inside refinement openers are not statement separators. When the innermost entry is a refinement opener and the next line begins with a word that starts a statement, a declaration, or an `else` branch (`return`, `bind`, `shadow`, `end` other than the `end refinement` closing a long-form opener, `else`, `case`, a top-level declaration starter other than `record`, or `record` followed by an uppercase name), each refinement opener is turned into a block-brace opener that records no keyword block (below) until the innermost entry is no longer a refinement opener, before that line break is resolved. The opener is kept rather than removed because the parser counts that `{` as an unclosed `{` of the statement and reads a later `}` as its close, so that `}` must not close an enclosing block-brace opener. A refinement predicate is an expression, so these words cannot continue it there (an `else` inside a predicate follows an inner `if`, which is the innermost entry), and an unclosed long form or `{` therefore does not discard line breaks up to the end of the file. Turning the openers before `else` does not keep the line break before it, because `else` continues the preceding line. This handling of `{` is solely for line-break resolution; whether it is read as a brace-form refinement is decided by the parser.
- Any other `{` is pushed as a block-brace opener and is popped by the matching `}`. When the `{` stands where the parser reads it as the opener of a keyword block, the opener records that keyword block: right after `block`, `lazy`, or `handle`, right after `do` of `with`, right after `else`, and after the condition of `if`, the scrutinee of `match`, or the header of `lambda` before the body has started (before `then` of `if`, before `with` of `match`, and before a `NEWLINE` inside the block). The matching `}` then pops the opener of that keyword block as well, except when the next token is `else` of that `if`, or a `with` of that `handle` that starts the clauses (a `with` whose next token after any line breaks is `case`, a `NEWLINE`, or a legacy `when …:` head), since the same construct continues. A `{` after `then` or after `->` of a branch, and a `{` inside a body that has already started, do not record a keyword block. While the innermost entry is a block-brace opener that records a keyword block, line breaks are resolved as in a block, not as inside delimiters. A block-brace opener that records no keyword block (for example `g() {`, a function body, or an unclosed `{`) is pushed only to be matched with a `}`: the rules that inspect the innermost entry skip it, so line breaks inside it are resolved by the enclosing entry. Because a function is not pushed, `end function` pops the block-brace openers that record no keyword block and lie above the innermost delimiter entry. Rationale: Without this, the opener of a keyword block closed with `}` would stay on the stack, so inside parentheses or a list the line break after the `}` would remain as `NEWLINE` and be reported as an error before `)` or `]`. Skipping the openers that record no keyword block and not letting a `}` inside delimiters close an opener outside them keep an unclosed `{` or a stray `}` inside a list from changing how the line breaks of the list are resolved. A `}` inside a keyword block not opened with `{` is read by the parser as a wrong close of that keyword block, so it does not close a block-brace opener below that keyword block either.
- Block-opening keywords (`lambda`, `if`, `match`, `with`, `block`, `lazy`, `handle`) are pushed and popped by the matching keyword immediately after `end`.
- An `if` immediately following `else` is not pushed.
- A `with` whose next token (ignoring line-break markers and comments) is `case` opens the branch list of `match` or `handle` and is not pushed; any other `with` opens a resource scope and is pushed. Because resolution runs after tokenization, the next token can be inspected ahead.
- When the innermost stack entry is a `match` or `handle` block, or a block-brace opener that records one, tokens from `case` until `->` at the same delimiter depth constitute a branch header. An `if` directly inside a branch header is a guard and is not pushed; an `if` inside parentheses within a branch header is an expression and is pushed ("Pattern extensions (first release)" in [Syntax](../01-spec/01-02-syntax.md)).

All three passes are hand-written. None holds global mutable state such as package variables ("Compiled program and per-run state" in [Pipeline](02-01-pipeline.md)).

### Lambda boundary scan

[Decision] Private `syntax/lambda_bounds.rs` classifies lambda headers and closing candidates solely from the token sequence and physical line numbers, without constructing ASTs, diagnostics, or node IDs. Line-break resolution and the regular parser share this classification, preserving the `lexer → newline → parser` pipeline order and `resolve_newlines(Vec<Token>) -> Vec<Token>`. Line-break resolution never calls the parser, and the parser never moves its cursor speculatively. Rationale: To separate classification needed for line-break removal from checking statement and expression validity.

It builds matching maps for parentheses, brackets, interpolations, and keyword blocks, classifying lambdas from innermost outward and reusing results. The header cursor reads matching parameter parentheses and optional return type and `uses` end. Function-type return types are read iteratively, distinguishing commas in type arguments, `uses` inside function types, branch guards, `else if`, and `with case`. Inputs whose headers cannot be recognized are left to ordinary syntax diagnostics. Search work is bounded by a budget proportional to input length, and type chains use the existing depth limit. The matching scan also pushes unclassified lambda candidates, popping any top-of-stack candidate on the next `case` before recording the branch header. Rationale: Leaving a short-lambda candidate on the stack would misidentify a guard `if` on the next branch as a block opener.

When a lambda body begins on the header line, only a matching `end lambda` on that same physical line is treated as a closing candidate; endings on subsequent lines are not taken. Blank lines and comment-only lines do not affect matching. A `{` that ends the header line, after the parameters, return type, or `uses`, is an other-language block opener rather than a refinement, because a refinement binder is written on the same line as its `{`. The scan reads that `{` as part of the header, so a body that starts on the next line is classified like a multiline lambda closed with `end lambda`.

A refinement type in the header is skipped as a whole, including refinement types inside its base and predicate. A long-form predicate is read up to `end refinement`. A short-form predicate ends at `uses`, `return`, `,`, a closing delimiter, the end of the line, or `end refinement` on the same line. For the outermost short-form predicate, the scan also follows the alternation of operands and operators; when a token that is not an operator follows an operand on the same line (`where 0 < r x`), the predicate ends before it and the short body starts at that token. The scan records this cut position, and the parser cuts the predicate at the same position, so the scan and the parser divide the header and the body identically. Only a `(` with no space after the operand starts a call in this tracking. When `uses`, `return`, or `end refinement` appears later on the same line, the predicate ends there instead, and no cut is made by the shape; a call with a space before `(` is then part of the predicate. When the scan meets a token whose shape it does not follow, such as `lambda`, it reads the predicate to the end of the line. A `where` written after a type without `refinement` is skipped with its condition up to the same line's `,`, closing delimiter, `<-`, `uses`, `return`, or `end`, matching the range that the parser skips for E0266; a `where` not followed by the start of a value on the same line begins the short body instead.

Classifications are keyed by start span. Boundary positions of short candidates are also stored as a set so errors do not trigger full-token scans. Migration help for cross-line legacy endings is attached only when a boundary position matches and the preceding body token can end an expression. Indices that shift under line-break removal or recovery-token insertion are not used as persistent keys. Short candidates close their provisional opener at an outer delimiter or physical line end before resolving outer line breaks. The parser parses a single ordinary statement and compares the lambda's start line with the end line of the consumed body, recording explicit endings as `Explicit { end_span }` and omitted endings as `Omitted { body_end }` in the AST while passing the same body to semantic analysis. Endings are never reassigned to rescue a missing outer closing keyword.

### Tokens

[Provisional] Each token carries a kind, a `span`, and a value. Identifier values hold the spelling, invalid-symbol tokens ("Lexical errors" below) hold the symbol text, and literal values are as in the table below. Other tokens carry no value; their text is obtained by indexing into the source with their `span`.

[Decision] Every token carries 1-based `start_line: u32` and `end_line: u32` giving the physical lines of `span.start` and exclusive `span.end`. Both LF and CRLF count as one line break, while bare CR without LF does not count as a line break. Before tokenizing, the source is scanned once to build a line-start offset table, and all tokens—including string interpolation tokens—look up this table through a shared constructor path. Line breaks inside comments, shebangs, and strings are included in the table. Rationale: So later passes can reference physical lines even for line breaks inside strings that do not remain as line-break markers.

Token cloning and kind changes during line-break resolution preserve line information. EOF carries a zero-length span at end of source and the line at that position; empty input has line 1, and a trailing line break places EOF on the next line. When the parser synthesizes EOF or recovery `NEWLINE` tokens, it likewise computes both endpoint lines from the source.

| Literal | Token value |
|---|---|
| Integer | Radix and digit string with `_` removed. Whether the value fits in `Integer` depends on pairing with unary `-` ([Basic types semantics](../01-spec/01-04-types-basic.md)) and is checked by the type checker |
| Floating-point | Text with `_` removed; rounding to a value and range checking are performed by the type checker |
| Suffixed integer | Radix, digit string with prefix, `_`, and suffix removed, plus suffix kind giving sign and width (`s8`–`s64`, `u8`–`u64`). Signed range checking is performed by the type checker |
| Suffixed floating-point | Text with `_` and suffix removed, plus suffix kind giving width (`f32`, `f64`). The type checker parses at that width and performs rounding and range checking |
| `Decimal` | Text with `_` and suffix `m` removed; conversion to a value and range checking are performed by the type checker |
| String (without interpolation) | String after decoding escape sequences; for multiline strings, after stripping indentation and processing line-end `\`; for raw strings, the exact character sequence as written |
| Interpolation start, middle, end | String for that segment after decoding escape sequences |
| Character | Scalar value after decoding escape sequences |

Suffixes are part of numeric literal tokens and are not lexed as trailing identifiers. Unsuffixed integer/float tokens are distinguished from suffixed ones, while minus signs remain separate tokens. Floating-point suffixes require a decimal point or exponent. Rationale: To avoid parsing the upper half of `u64` or signed minimums as positive `Integer` and rejecting them as out of range.

[Decision] Keywords are the 37 words from "Keywords" in [Lexical structure](../01-spec/01-01-lexical.md), listed below. There are no reserved words other than keywords.

```text
and  bind  block  case  const  data  die  div  do  effect  else  end  false  function
handle  if  implement  import  lambda  lazy  match  mod  not  or  public
record  refinement  resume  return  shadow  then  trait  true  try  type  uses  with
```

`as` (in `import` declarations), `where` (after the head of a refinement type), and `equality`, `key`, `ordered` (in type parameter constraint positions) are not keywords ([Lexical structure](../01-spec/01-01-lexical.md), "Type classes (first release)" in [Syntax](../01-spec/01-02-syntax.md)). `language`, `dependency`, `package`, and their field names likewise have special meaning only in file headers ("File header" in the same chapter). Tokenization lexes these as lowercase identifiers, and the parser recognizes them specially only in those positions.

Attribute names are also lexed as lowercase identifiers. `external`, `test`, `deprecated`, `builtin`, and `extensible` are interpreted in attribute positions; `extensible` can also be used as an ordinary identifier. Argumentless `@extensible` may be attached to `data` and record declarations. Non-reserved words such as `fn`, `pub`, `impl`, `mut`, `async`, `await`, `spawn`, and `select` are also lexed as ordinary identifiers; guidance for erroneous other-language syntax is emitted by the parser when it recognizes those forms.

`refinement` is lexed as `TokenKind::KwRefinement`. Line-break resolution and the lambda boundary scan classify it as a keyword, without adding it to block-opening keywords or line-continuing keywords; the predicate of the long form is opened by `where` ("Processing flow" above). `where` is lexed as a lowercase identifier.

`die` is lexed as a dedicated `TokenKind::KwDie`. Line-break resolution and the lambda boundary scan classify it as a keyword, without adding it to block-opening keywords or line-continuing keywords. The production parser reports E0216 in name positions and E0201 in standalone expression positions, accepting it only as a `try` failure action; diagnostics on standalone expressions attach `or die` guidance.

[Provisional] Punctuation and operator tokens consist of those in "Operators and delimiters" in [Lexical structure](../01-spec/01-01-lexical.md) plus first-release `@`, `..`, and `&`. Longest-match tokenization applies, so `..` is not split into two `.` tokens and `<-` is not split into `<` and `-` (`x <-1` lexes as `x`, `<-`, `1`, not `x < -1`; "Operators and delimiters" in [Lexical structure](../01-spec/01-01-lexical.md)). A `..` immediately after a numeric literal is not read as a floating-point decimal point; because a decimal point requires following digits, `1..5` lexes as integer `1`, `..`, integer `5`. This agrees with the rule on characters immediately following numeric literals ([Lexical structure](../01-spec/01-01-lexical.md)), which rejects only identifier characters and `.` followed by digits after a floating-point literal.

[Provisional] An `r` immediately followed by `"` is read as the start of a raw string ("Multiline strings and raw strings (first release)" in [Lexical structure](../01-spec/01-01-lexical.md)).

### Lexing string interpolation and multiline strings

[Provisional] String literals containing string interpolation are split into interpolation start, middle, and end tokens (`StrStart`, `StrMid`, `StrEnd`) and tokens for the expressions between `${` and `}` ("String literals" in [Lexical structure](../01-spec/01-01-lexical.md)). Tokenization maintains a stack of lexing contexts.

- On reading `${` inside a string literal, emit the preceding segment as an interpolation start (or middle) token, push an "interpolation expression" context onto the stack, and continue lexing under normal token rules.
- Inside an interpolation expression, on reading the first `}` outside character and string literals, pop one context level and resume reading the remainder of the string, emitting up to the next `${` or closing quote as an interpolation middle or end token.
- String literals nested inside an interpolation expression push a "string" context onto the stack; nesting depth is tracked by stack height.
- Line breaks and `//` inside interpolation expressions are errors ([Lexical structure](../01-spec/01-01-lexical.md)).

Because `{` and `}` are not used as tokens outside string interpolation delimiters, no `{` inside an interpolation expression needs matching against `}`.

[Provisional] For multiline strings (`"""` and `r"""`), upon reading opening `"""`, scan ahead to the closing `"""` line first to determine the indentation to strip, skipping string literals inside interpolation expressions when searching for the closing line. Once indentation is determined, tokenize the contents and string interpolations. Misindented lines and invalid escape sequences are reported at pre-unindent source positions ([Source management and spans](02-02-source-and-spans.md)).

### Nested interpolation

[Decision] The lexer saves diagnostics produced in the numeric-literal branch inside an interpolation into `LexOutput.pending` together with an interpolation ID (file ID plus start byte offset of the original `${`), original span, diagnostic kind, and original diagnostic. Any `BadSymbol` inside an interpolation is saved into the same list with interpolation ID, original span, and kind; symbol diagnostic messages and suggestions continue to be chosen by the parser according to context. Diagnostics for UTF-8, disallowed characters, bidirectional control characters, escapes, comments, and physical line breaks are not deferred. Rationale: To avoid widening the scope of deferred diagnostics solely by error code numbers.

`resolve_newlines` passes only the token sequence. Callers pass the pending list from the same lexing output as a required argument to `parse`. After parsing one complete ordinary expression, the parser fixes the range from the remaining colon to the closing `}` of the same interpolation and parses the format specification from the original source. Only pending items whose interpolation ID and original span both fall within the fixed range are replaced by dedicated E0262 parsing. All numeric diagnostics whose range was not fixed are restored ahead of parser diagnostics in original start-offset order, including when expression parsing fails, when the whole string is replaced by an error token, or when parsing aborts on the depth limit. Symbols already reported with context are not duplicated, while unreported tokens use ordinary symbol reporting; symbol tokens discarded along with an entire string are not reported.

When the original format range contains invalid UTF-8, only the lexer's E0102 is kept and format parsing is not run on replacement characters. Non-ASCII characters that did not become tokens likewise retain lexer diagnostics without adding E0262. Non-ASCII characters inside literals lie within token spans and are checked as format errors. Suggestions show only removal of the whole colon for empty formats and edits that pass format syntax checking; removing spaces or `-` is emitted as a single edit over the entire original range.

[Decision] Line-break resolution saves outer delimiter, block, depth, guard, short-lambda, and `die` state on `StrStart` and resets interpolation-local state, resets for the next interpolation on `StrMid`, and restores outer state on `StrEnd`. Outside, the entire string is treated as a single value. Matching tables for delimiters and blocks used by the lambda boundary scan likewise separate state at string boundaries and expose only the whole-string correspondence outward.

Format parsing results are stored in `InterpSegment.format: Option<Box<FormatSpec>>`, carrying kind, alignment, sign, prefix, zero-pad, width, precision, and each item's original span; the whole format span runs from the colon to just before `}`. Digit sequences are checked against the upper bound by length and lexicographical order before converting to integers. A colon right after parsing a short lambda also acts as a format separator, and `end lambda` inside a format specification does not act as a real terminator. Type checking verifies compatibility with the type, while constant evaluation and desugaring build the same seven constants from the parsed format. Formatted `String` values are also passed to the internal formatting head.

Lookahead searching for colons in legacy `when` and `with when` skips entire strings when viewed from outside; lookahead started inside an interpolation stops at its own `StrMid` or `StrEnd`. Colons in named arguments and type annotations are handled by ordinary parsing, without re-parsing expressions for every candidate colon.

### Comments and documentation comments

[Decision] Comments are not stored in the AST; they are included in parser output as a list of text and span pairs. Rationale: To keep only semantically relevant information in the AST so stages from name resolution through execution need not handle comments. Whitespace and line breaks that do not become `NEWLINE` are not retained in parser output; the formatter separately receives the token and line-break-marker sequence with spans to know author line breaks and blank lines ("Uses" below).

[Provisional] Tokenization collects comments into the list classified into three kinds: ordinary comments (`//`, including `////` or more), declaration documentation comments (`///`), and module documentation comments (`//!`) ("Comments" in [Lexical structure](../01-spec/01-01-lexical.md)). Line-break resolution treats all three kinds as comment-only lines.

[Provisional] The parser attaches documentation comments to fields on declaration nodes.

- When starting to parse a declaration that permits `///` ("Documentation comments (first release)" in [Syntax](../01-spec/01-02-syntax.md)), collect contiguous `///` lines immediately above the line of the declaration's first token (the first `@` if attributes are present) into a single description on the declaration node, stopping at any blank line or ordinary comment line.
- Contiguous `//!` lines starting at the top of the file (immediately after a shebang line if present) are attached as a single description on the module node. A file containing only `//!` comments and no declarations is read as an empty module with no declarations ("Documentation comments (first release)" in [Syntax](../01-spec/01-02-syntax.md)).
- After parsing completes, any `///` not attached to a declaration and any `//!` outside the top of the file are reported as syntax errors, with a suggestion to rewrite them as ordinary `//` comments.

Documentation comments remain in the comment list in addition to declaration node fields so the formatter can emit every comment back in its original position.

### Lexical errors

[Provisional] Tokenization reports the following errors ([Lexical structure](../01-spec/01-01-lexical.md)).

- Disallowed characters and invalid UTF-8.
- Bidirectional control characters (U+061C, U+200E, U+200F, U+202A–U+202E, U+2066–U+2069) and U+FEFF anywhere other than start of file. Regardless of position (inside or outside string literals, character literals, comments, or shebang lines), these are reported separately from disallowed characters; inside string and character literals, the diagnostic suggests writing `\u{...}` escapes.
- Unterminated string and character literals, invalid escape sequences, empty string interpolation `${}`, line breaks and `//` inside interpolation expressions, and character literals containing multiple scalar values (suggesting a string literal).
- Malformed multiline strings (characters on the same line after opening `"""`, lines not starting with the indentation preceding closing `"""`).
- Malformed integer, floating-point, and `Decimal` literals, including identifier characters (letters, digits, `_`) immediately after a numeric literal other than accepted suffixes (`12abc`, `0xfg`, `1.5mm`, `2mod`) and `.` followed by digits immediately after a floating-point literal (`1.5.2`). These are consumed from the start of the numeric literal through the end of the trailing identifier characters and `.`/digit sequence as a single error token.

[Provisional] Symbols not valid as tokens outside string literals, character literals, and comments (`;`, `{`, `}`, `==`, `!=`, `&&`, `||`, `!`, `=>`, `%`, `?`, `#`, `|`, etc.) are not reported during tokenization and are instead emitted as error tokens carrying the symbol text. Because suggestions depend on context ("Diagnostics for other-language syntax" below), the parser reports them.

[Provisional] Tokenization continues after reporting an error: disallowed characters skip 1 character, unterminated string and character literals are treated as closed at line end, and malformed literals become error tokens. The parser treats error tokens already reported by tokenization as error nodes for the expected construct (expression, type, pattern, or name) without emitting a new syntax error for that token.

### Parsing strategy

[Decision] The parser is hand-written recursive descent. Declarations, statements, types, and patterns have one function per EBNF rule in [Syntax](../01-spec/01-02-syntax.md). Expression operators are parsed with Pratt parsing using a binding-power table per operator. Rationale: Hand-written parsers make it straightforward to write per-rule error recovery and targeted suggestions for specific mistakes.

[Provisional] The operator table is as follows, corresponding 1-to-1 to the precedence and associativity table in [Syntax](../01-spec/01-02-syntax.md), with higher numbers binding more tightly.

| Operator | Position | Left power | Right power | Corresponding precedence |
|---|---|---|---|---|
| `\|>` | Infix | 10 | 11 | 1 (left-associative) |
| `or` | Infix | 20 | 21 | 2 (left-associative) |
| `and` | Infix | 30 | 31 | 3 (left-associative) |
| `=` `<>` `<` `<=` `>` `>=` | Infix | 40 | 41 | 4 (non-associative) |
| `+` `-` | Infix | 50 | 51 | 5 (left-associative) |
| `*` `/` `div` `mod` | Infix | 60 | 61 | 6 (left-associative) |
| `-` `not` | Prefix | — | 70 | 7 |
| `(` | Postfix (call) | 80 | — | 8 |

Under the grammar's `Expr` rule, `return` and `try` consume the entire expression to their right (including pipes; "Returning `Result.Error` and `Option.None` to the caller (first release)" in [Syntax](../01-spec/01-02-syntax.md)). They are not placed in the operator table and are checked by the expression-parsing function before starting Pratt parsing.

The Pratt path reading `try` input receives a stop condition for `or return` at the same depth. Entering parentheses, arguments, or blocks restores normal expression scope so inner `try` expressions claim their own actions first. The stop point is decided by inspecting the current `or` and the next token. `or return` does not call ordinary `return` parsing and is parsed as a dedicated action requiring no value. Line breaks are separated by the general `return` rule without adding an `or`-specific exception.

For non-associative comparison operators, if the next token immediately after parsing the right operand is another comparison operator, a syntax error is reported suggesting rewriting in the form `a < b and b < c` ([Syntax](../01-spec/01-02-syntax.md)).

[Provisional] A `(` immediately after `QualUpper` is disambiguated by the following tokens: if followed by "lowercase identifier and `:`" or `..`, it is parsed as record construction (or a record pattern in pattern position); otherwise it is parsed as constructor application (or a constructor pattern; "Records (first release)" in [Syntax](../01-spec/01-02-syntax.md)). Declarations starting with `data` are parsed as algebraic data type declarations, and those starting with `type` as type aliases ("Programs and declarations" and "Type aliases (first release)" in the same chapter). A `type` declaration lacking `=` after its name and type parameters (legacy syntax listing constructors) is a syntax error ("Diagnostics for other-language syntax" below).

[Provisional] Binding statements are distinguished by leading `bind` or `shadow`. Which keyword was written is recorded in a field on the binding-statement node, and conditions for writing `bind` vs `shadow` are checked by name resolution ([Name resolution and module loading](02-04-resolver.md)). After `bind` or `shadow`, the parser reads a left-hand pattern, optional `:` and type, `<-`, and right-hand expression.

[Provisional] Branch lists of `match` and `handle` are parsed as follows ("Pattern matching" and "Effect declarations and handlers (first release)" in [Syntax](../01-spec/01-02-syntax.md)).

- The scrutinee expression after `match` is parsed with Pratt parsing; because `with` is not an operator, the expression stops before it, and anything other than `with` is a syntax error.
- The body of `handle` is parsed as a statement sequence; encountering `with` at statement start followed by `case` ends the body and begins the branch list, while `with` not followed by `case` begins a resource scope statement inside the body. Because line-break resolution discards line breaks right after `with` (rule 2 of "Line breaks as separators" in [Lexical structure](../01-spec/01-01-lexical.md)), one-token lookahead after `with` suffices.
- Branches begin with `case`. In `match` branches, the parser reads pattern alternatives, an optional `if` guard, and `->`. In `handle` clauses, it reads an operation name, parameter names or `_`, and `->`. After `->`, the body is parsed as a statement sequence ending when the token after `NEWLINE` is `case` or `end`. Because `case` cannot start a statement, one-token lookahead determines the end of the body.

[Decision] AST `TryAction` distinguishes `ImplicitReturn`, `Return { span }`, and `Die { span, message }`. The `Die` message is an arbitrary expression, and every expression traversal visits both the input and the message. Production and tests accept `Die` through the same public parser and action-parsing logic.

Message parentheses start on the same physical line as `die`. Outside parentheses, a physical line break right after `die` or the message's closing parenthesis takes precedence over next-token continuation. Direct `return` or `try` inside a message emits E0218 with `die_message` help under `EscapeContext::InDieMessage`, while an explicit inner `lambda` establishes a normal function boundary. Formatter role assignment also visits the message and prints message parentheses adjacent to `die`. Both production and tests check these `Die` paths through the same parser.

[Decision] `block` is a primary starter keyword, and `BlockExpr { id, span, body }` holds an existing `Block` as its `body`. Parsing reuses existing statement sequences, starter/terminator matching, and depth counting, preserving `return` targets and `lazy`/guard/clause contexts. Name resolution, type checking, constant-check traversals, origin-span collection, and formatting all descend into the inner statement sequence. Type checking and desugaring pass the same return type and position to existing `Block` handling without creating a new core term or `return` mark. Exchange 13/5 exports it as surface `block.body`.

### Context restrictions

[Provisional] Among restrictions not captured by the grammar alone, those decidable purely from syntactic context are checked by the parser, which threads context flags (whether inside a `handle` clause, `lazy` body, lambda body, `match` branch header, guard, whether top-level declarations have begun, and whether parsing standard library source) as parameters.

| Restriction | Check | Defining location |
|---|---|---|
| Position of `resume` | Accepted only directly inside a `handle` clause; rejected inside a lambda in a clause, inside a `lazy` body, inside a `match` guard (except inside a `handle` clause written in the guard), and outside clauses. Inside arguments of a placeholder call, presence of placeholders is unknown until arguments finish, so the type checker reports it | "Effect declarations and handlers (first release)" in [Syntax](../01-spec/01-02-syntax.md) |
| Position of `return` and `try` | Rejected inside `lazy` bodies and `match` branch guards except inside an inner `lambda … end lambda` body; the callee and arguments of a placeholder call within them do not fall under this exception | "`return`" in [Syntax](../01-spec/01-02-syntax.md), [Error handling](../01-spec/01-09-errors.md), "Pattern extensions (first release)" in [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md) |
| Order of `import` declarations | Any `import` declaration after at least one other top-level declaration is an error | "Modules and imports (first release)" in [Syntax](../01-spec/01-02-syntax.md) |
| Attributes | Name is `test`, `deprecated`, or `extensible` (plus `builtin` in standard library source); allowed declaration kinds; duplicates on one declaration; argument is a string literal without string interpolation; `@deprecated` argument string; `@extensible` allowed only on `data` and record declarations without arguments (E0817) | "Attributes (first release)" in [Syntax](../01-spec/01-02-syntax.md), "Standard library source syntax" below |
| `public`, `public(package)` | Cannot be attached to `implement` or functions inside it. A line break may appear between `public` and the modifier parentheses; only the identifier `package` is allowed inside the parentheses (anything else is E0253) | "Type classes (first release)" and "Modules and imports (first release)" in [Syntax](../01-spec/01-02-syntax.md) |
| Lowercase constraint names | Restricted to `equality` or `key` (plus `ordered` in standard library source; `ordered` in user source is an error explaining it is restricted to standard library source). Disallowed in superclass positions | Same as above, "Types of standard library functions" in [Type system](../01-spec/01-06-type-system.md) |
| Operation declarations | Cannot have `uses`; cannot declare effect variables in their type-parameter list | "Effect declarations and handlers (first release)" in [Syntax](../01-spec/01-02-syntax.md) |
| Record construction and patterns | At least one field is required; placeholders `_` cannot be written inside record construction | "Records (first release)" in [Syntax](../01-spec/01-02-syntax.md) |
| Lambda parameters | `_` cannot be written | "Lambdas" in [Syntax](../01-spec/01-02-syntax.md) |
| Placeholder `_` | Allowed only as a direct argument of a call | "Placeholders for partial application" in [Syntax](../01-spec/01-02-syntax.md) |
| Documentation comments | "Comments and documentation comments" above | "Documentation comments (first release)" in [Syntax](../01-spec/01-02-syntax.md) |

Duplicate clauses for the same operation in one `handle`, checking that the name in a `handle` `case` denotes an operation, and requiring `TaskGroup.open` to be called only as a `with` binding expression all depend on what names resolve to (since the same operation can be written qualified or unqualified and cannot be compared by spelling). The parser leaves these to the type checker ("Position checks" in [Type checker](02-05-typechecker.md)).

Restricting constant right-hand sides to constant expressions is also not decided by the parser. Because constant-expression functions such as `Map.fromList` need to be matched by their `Benitoite` namespace identity rather than spelling, name resolution and type checking check it ([Name resolution and module loading](02-04-resolver.md), [Type checker](02-05-typechecker.md)).

### Diagnostics from syntax rules

[Provisional] The following diagnostics from syntax rules are emitted by the parser.

- Misplaced file headers report E0252; unknown fields, duplicate entries, disallowed fields, missing `path`, and malformed versions or hashes report E0901–E0906; malformed `effects` records report E0929. Dependency alias `Benitoite` reports E0325, and block-closing errors use existing E0213 and E0214. File-kind placement errors and version checks are performed by the loading stage ([Packages](../06-tooling/06-09-packages.md)).
- Errors in `@external` argument count, target kind, type parameters, constraints, attribute combinations, or bodies report E0809–E0811, E0813, and E0814 ("External function declarations" in [Syntax](../01-spec/01-02-syntax.md)). `uses` errors are reported as E0812 and E0816 during type checking after expanding type aliases.
- Dots following values (`xs.map(f)`, `p.name`) are syntax errors suggesting `|>` ("Dot notation" in [Syntax](../01-spec/01-02-syntax.md)). When the token right of the dot is a lowercase name, field-accessor function forms (`Person.name(p)`, `p |> Person.name`) are also suggested ("Records (first release)" in the same chapter). Because the value's type is unknown, placeholder type names are shown in both suggestions.
- When a `NEWLINE` follows a `match` scrutinee and the next line begins with `with`, suggest writing `with` at the end of the preceding line ("Line breaks as separators" in [Lexical structure](../01-spec/01-01-lexical.md)).
- When the keyword after `end` does not match the closing block construct, report the expected construct name and opening span ("Blocks and statements" in [Syntax](../01-spec/01-02-syntax.md)).
- Writing empty parentheses after a constructor name in a type declaration (`Leaf()`) is a syntax error suggesting removing the parentheses ([Algebraic data types and pattern matching](../01-spec/01-05-data-types.md)).
- Writing a keyword in a name position reports that the word is a keyword and cannot be used as a name ("Keywords" in [Lexical structure](../01-spec/01-01-lexical.md)). When a keyword appearing in the legacy-name/alias table immediately follows `.` in a qualified name, E0216 looks up the table by the preceding segment's spelling and suggests replacing it with the right name ([Name resolution and module loading](02-04-resolver.md#errors-and-suggestions)); import aliases are not resolved.
- Comma-separated parenthesized expressions, types, or patterns (`(1, "one")`) are syntax errors suggesting `Pair`, `Triple`, or a `record` declaration depending on element count ("Tuples and `bind`/`shadow` patterns (first release)" in [Syntax](../01-spec/01-02-syntax.md)).

### Diagnostics for other-language syntax

[Provisional] Other-language syntax mistakes for which [Syntax](../01-spec/01-02-syntax.md) specifies suggestions are detected and reported at the following positions. Invalid-symbol error tokens ("Lexical errors" above) are reported once wherever the parser encounters them (including when skipping during error recovery), selecting a suggestion by context; when context does not decide, the suggestion from "Operators and delimiters" in [Lexical structure](../01-spec/01-01-lexical.md) is shown. Brace blocks, `fn`, `let`, `match target { pattern => expr }`, `case target of`, branch `when`, constructor-listing `type` declarations, and `:` before return types are also handled by this table.

| Syntax | Detection position | Suggestion | Defining location |
|---|---|---|---|
| `case 1 \| 2 ->` | `\|` in a `match` branch header | Separate alternatives with commas | "Pattern extensions (first release)" in [Syntax](../01-spec/01-02-syntax.md) |
| `type T = A \| B` | `\|` on the right-hand side of a type alias | `data` declaration listing one constructor per line | "Type aliases (first release)" in the same chapter |
| `try r or return extra` | Start of the value attached to the action | E0258: `or return` takes no value | "Returning `Result.Error` and `Option.None` to the caller (first release)" in the same chapter |
| Unparenthesized operator, call, or type application after explicit `try` | Following operator or opening token | E0259: parenthesize as `(try ... or return)` | Same as above |
| `try { … } catch` | `{` immediately after `try` | No exception-catching syntax exists; apply `try` to an expression returning `Result` or `Option` | "Returning `Result.Error` and `Option.None` to the caller (first release)" in the same chapter |
| `pattern => expr`, `pattern -> expr` | Pattern missing `case` at branch position, or `=>` instead of `->` in branch header | `case pattern ->` | "Pattern matching" in the same chapter |
| `switch`, `default:`, `break` | Statement-leading `switch` followed by an expression, `default` and `:` at branch position, or standalone `break` statement in a branch body | `match target with`, `case _ ->`, and that `break` is unnecessary | "Pattern matching" in the same chapter |
| `case p when c ->`, `case p where c ->` | `when` or `where` after a branch pattern | `if` guard | "Pattern extensions (first release)" in the same chapter |
| `1..=5`, `1..<5`, `1...5` | `=`, `<`, or `.` immediately after `..` without space in a range pattern | `1..5` syntax | Same as above |
| `lambda x: x + 1` | Name immediately after `lambda` | `lambda(x) return x + 1` | "Lambdas" in the same chapter |
| `import Text from "./lib/text.bnt"`, `import "./text.bnt"` | String literal and `from` after `import` | Name-based import syntax | "Modules and imports (first release)" in the same chapter |
| `implement Person … end implement` | No `[` after the name in `implement` | Write as top-level functions | "Type classes (first release)" in the same chapter |
| `with handler …` | Expression-position `with` not followed by `name =` or `case` | `handle … with case … -> … end handle` | "Effect declarations and handlers (first release)" in the same chapter |
| `Person(..p)`, `Person(..)` | Record construction or pattern with no fields | Use `p` directly or wildcard `_` | "Records (first release)" in the same chapter |
| `#[test]`, `[<Test>]`, `@Test` | `#` or `[` before a top-level declaration, or uppercase attribute name | `@test` syntax | "Attributes (first release)" in the same chapter |
| `type alias`, `typealias` | `alias` immediately after `type`, or `typealias` in top-level declaration position | `type Name = Type` | "Type aliases (first release)" in the same chapter |
| `/** … */`, `{-\| … -}`, `(** … *)`, `@doc` | `/`, `{`, or `(` in top-level declaration position, or attribute name `doc` | `///` syntax | "Documentation comments (first release)" in the same chapter |
| `fn f(x: T) -> R { … }`, `fn(x) { … }` | `fn` in top-level declaration position, or expression-position `fn` with parentheses immediately followed by `{` | `function f(x: T) -> R … end function`, `lambda(x) … end lambda` | "Programs and declarations" and "Lambdas" in the same chapter |
| `let x = e` | Statement-leading `let` immediately followed by a name or pattern and `=` | `bind x <- e`. Because the parser does not know whether the name is visible as a local name, also show `shadow x <- e` with its condition | "Blocks and statements" in the same chapter |
| `case target of` | `case` in expression position (outside branch lists) followed by an expression and `of` | `match target with` | "Pattern matching" in the same chapter |
| `when pattern:`, `when op(args):` | `when` in a `match` or `handle` branch position | `case pattern ->`, `case op(args) ->` | "Pattern matching" and "Effect declarations and handlers (first release)" in the same chapter |
| `type Shape` followed by listed constructors | No `=` after `type` name and type parameters | `data Shape … end data` | "Programs and declarations" in the same chapter |
| `function f(x: Integer): Integer`, `lambda(x): Integer …` | `:` immediately after parameter list `)` in function (including method and operation) declarations or lambdas | Replace `:` with `->` | "Programs and declarations" and "Lambdas" in the same chapter |

[Decision] On E0201 when `[` appears immediately after a name at statement end, guide that calls do not take type arguments, show how to annotate a binding's type, and show reading list elements with `List.get`. Count bracket nesting to find the matching `]`, and attach a replacement deleting `[...]` only when immediately followed by `(`. Rationale: For indexing forms such as `xs[0]`, simply deleting brackets does not fix the error.

[Decision] A `{` after a type is read as a brace-form refinement only when the token right after it can begin a predicate (a name including `record`, `_`, a numeric literal, `true`, `false`, `not`, or `-`) and a `|` or a comparison operator outside brackets follows on the same line before the matching `}`. The parser then reads the braces to the closing `}` with the brace-form reader, replaces the diagnostics produced inside by one E0263 over the whole type, and builds the same refinement node. Any other `{` after a type, such as in `function main() -> Unit { () }`, is a block brace and reports E0212 suggesting the matching `end`. The line-break decision and the lambda boundary scan use the same test, so `lambda() -> Unit { () }` is also a short lambda whose body starts with a block brace. A `where` after a type without `refinement` reports E0266 and skips its condition up to `,`, `)`, `]`, `<-`, `uses`, `return`, or `end` on the same line outside brackets and strings, or up to the `=` before the value of a constant. When the condition is a type-parameter constraint such as `T where T: Ord`, the help shows declaring it in the type-parameter brackets. In a lambda result type, a `where` not followed on the same line by the start of a value is not reported, since the short body can begin with the name `where`. A range shorthand `x in 0..10` at the end of a predicate reports E0201 with a help joining comparisons with `and`, and the rest of the predicate is skipped. Writing a value-parameterized alias without parentheses as a lambda return type reports E0201 or E0213 suggesting `-> (Bounded(...))`. Detecting `Point { x: ...` in expression position reports E0212 suggesting parentheses and named fields for record construction. Closing-brace recovery is unchanged (TODO-372 in docs/todo).

### Type parsing

[Decision] In type position, if `[` is immediately followed by `StringLit`, `StrStart`, or `IntLit`, it is parsed as a scope-argument candidate; otherwise it is parsed as type arguments. Scope elements accept literals (including booleans), string segments, identifiers, operators, and matched parentheses. Inside string interpolation, token kinds are unrestricted and only nesting balance is counted. Outside interpolation, declaration keywords or `(` after a completed element report E0201 on that token. Outside parentheses and interpolation, if the previous token is a closing literal, identifier, `)`, `]`, or `StrEnd`, and the next token lies on a later physical line and is none of `,`, `]`, or a binary operator, report E0201 on that next token so a missing closing bracket does not skip subsequent declarations through EOF.

[Decision] Types can be parenthesized (`"(" Type ")"`). `uses` attaches to the innermost immediately preceding function type, and the comma-separated list after `uses` is read greedily. Rationale: Without parentheses, neither the end of a `uses` list inside a type list nor which function type owns `uses` would be determined, and authors would have no way to disambiguate.

[Provisional] Type-parsing functions are structured as follows.

- A type starting with `(` parses the inner type, expects `)`, and creates a parenthesized type node denoting the same type as its inner type.
- A function type parses `function`, parameter type list, `->`, and return type, then if the next token is `uses`, reads it as that function type's `uses` list. If the return type is itself a function type, its parse consumes `uses` first, so `uses` attaches to the innermost function type.
- An element of a `uses` list is an effect reference (`EffectRef`) with a qualified name and optional type arguments or scope arguments (`Console.Write`, `IO.All`, `Failure.Fail[String]`, `File.Read["/data/**"]`). Argument syntax follows [Syntax](../01-spec/01-02-syntax.md#effect-declarations-and-handlers-first-release), preserving original scope-argument groups and element spans. After reading the first element, while the next token is `,` followed by an uppercase identifier, consume `,` and the next element; otherwise stop without consuming `,` so that `,` serves as an outer list separator.
- The parser does not check whether names in the list denote effects; non-effect names are reported by name resolution ([Name resolution and module loading](02-04-resolver.md)). However, if `[` immediately follows an unqualified second or later element (`function(function() -> Unit uses Console.Write, List[Integer]) -> Unit`), report syntax error E0209 suggesting parenthesizing the function type carrying `uses`. The primary span runs from the last read name through the matching `]`. Only for a function type that is an element of a type list (function-type parameters or type arguments), when both the start position and matching `]` are known, attach an edit inserting `(` at the start of the function type and `)` after the preceding effect; no edit is attached for declaration/lambda `uses`, declaration parameter/return types, record fields, or binding annotations. Search for the matching `]` does not cross an outer closing `)`, statement-ending newline, or `end`; if no matching `]` exists, the primary span is the single `[` character with no replacement. Rationale: To highlight the range including type arguments and offer an edit only when the resolution is certain.

Return types after `->` in function declarations follow the same rules: in `function f() -> function() -> Integer uses Console.Write ... end function`, `uses Console.Write` attaches to the returned function type, and `f` itself has no `uses`.

After reading a type name and any bracketed type arguments, the parser reads a following `(` as value arguments. If it read a scope-argument group instead of type arguments, it does not read value arguments. The parser does not decide whether the referenced type declares value parameters. A type starting with `refinement` creates a refinement node. The parser reads `(`, the binder as a lowercase identifier, `:`, the base type, `)`, and `where`, then the predicate as an expression. The node holds the base, the binder, and the predicate, and node IDs are assigned in the order of the base, the predicate, and the refinement.

- When `where` ends its line, the predicate is the long form. The parser opens a block for `refinement` and expects `end refinement` after the predicate, reporting E0214 when it is missing.
- Otherwise the predicate is the short form. When a token of the predicate lies on a later physical line, the parser reports E0264, and consumes an `end refinement` that follows as the closer of this type. An `end refinement` on the line of `where` closes the type. An `end refinement` at the start of the next line after a one-line predicate is also reported with E0264 and consumed, unless an enclosing long form is open, in which case it closes that long form.
- In two positions, the end of a short-form predicate is fixed before the predicate is read. In a lambda result type, it is the cut recorded by the lambda boundary scan. In the type of a constant, it is the `=` that separates the type from the value: before reading the type, the parser finds the first `=` outside parentheses, brackets, strings, and predicates closed with `end refinement` or ended by `uses`. An `=` inside an unclosed short-form predicate could be either the end of the type or a comparison; because this form is rejected with E0265, the choice only selects the recovery position. Comparisons do not chain, so a second comparison `=` in the same term is taken as the end of the type, and otherwise the last `=` in the predicate. While reading the predicate, the parser treats the token at the fixed end as a line end.
- When the type of a constant ends with a short-form refinement type, including the return type of a function type without `uses`, and `=` follows, the parser reports E0265 and reads the value. When the result type of a lambda ends with a short-form refinement type and a token other than `uses`, `return`, `end`, a line end, a comma, or a closing delimiter follows on the same line, the parser reports E0265. If the lambda boundary scan classified the lambda as short, the parser reads the short body from that token; otherwise it skips the rest of the line.

In the result type of a function, method, or operation declaration, a following `(` on the same physical line starts value arguments under this rule. Parameter annotations and function-type result types also use ordinary type parsing. For a lambda result type, the parser does not read value arguments after the outermost type name. Inside parentheses it resumes ordinary type parsing, so `-> (Bounded(n))` supplies a value argument.

In type parameter declarations `F[_]`, the count of `_` is stored in a field on the type parameter declaration node. Constraint lists are read separated by `&` ("Type classes (first release)" in [Syntax](../01-spec/01-02-syntax.md)).

[Decision] File-level `uses` does not use the E0209 recovery of function-type lists and reads effect references with type arguments or scope arguments in every position. It terminates at `NEWLINE` or `EOF`, with line breaks after commas following normal continuation rules. Empty lists, late declarations, and duplicates report E0261 while preserving subsequent declarations; a following `import` reports E0219 and following metadata reports E0252. A `uses` on the line after a bodyless external function is not absorbed as a body and recovers as a late file declaration.

[Decision] If the first token inside brackets can start a type, the bracketed list is held as type arguments; otherwise it is held as scope-argument candidates. Scope candidates distinguish string and port tokens, retaining interpolations, expressions, constant references, and similar items as invalid elements, which are dispatched to E0520 or E0513 after name resolution. Unmatched closing brackets emit ordinary syntax diagnostics.

Within a scope-argument candidate list, a matching pair of nested square brackets is retained as part of one candidate element. For example, in `uses File.Read[[secretPath]]`, the parser retains `[secretPath]` as one invalid element, including both inner brackets.

[Decision] String-only scope-argument groups expand one string per `UsesList.effects` atom, and alternating string-and-port groups expand one pair per atom; invalid or empty groups remain unexpanded. Because standard-name checking runs during name resolution, `Failure.Fail["a", "b"]` is not accepted as valid multiple atoms. Each atom has a unique node ID. `ScopeArgs` holds the original bracket span, the shared slice of all elements, and the element subrange used by that atom. Type-argument lists are not expanded. Rationale: To distinguish normalized atoms from original groups and element spans needed for diagnostics and formatting.

### AST

[Decision] The function AST inside `implement` retains the `@proofSteps` attribute and its span, and associates preceding documentation comments with the method. A type class default implementation does not retain attributes. The placement and argument diagnostics follow [Syntax](../01-spec/01-02-syntax.md#attributes-first-release).

[Decision] Named arguments are held in `Arg::Named(Box<NamedArg>)`, separating the label `Name` from the expression or placeholder `ArgValue` without conflating label and value spans. `FnType.param_names` holds names of the same length as the parameter type list. Parsing retains positional and named forms in the AST, deferring value-kind and type-dependent matching to later stages; the final distinction between records and direct data constructors is never decided from uppercase names alone.

[Decision] `LambdaExpr` records its ending form in `ending: LambdaEnding`: `Explicit { end_span: Span }` covers from `end` through the end of `lambda`, and `Omitted { body_end: BytePos }` records the exclusive end offset of the body. The parser builds `Explicit` for explicitly terminated forms and `Omitted` for short forms. Rationale: To preserve the ending style in formatting without changing body semantics. Lambdas created via syntax-error recovery also use `Explicit`; recovery from other-language lambdas lacking an explicit terminator uses a zero-length span at body end as a provisional terminator, and that AST carries diagnostics and never advances to checking or execution.

[Decision] The lambda variant of expressions is `Lambda(Box<LambdaExpr>)`. Rationale: To box lambda nodes carrying ending info and keep the size of statement and argument enums directly holding expressions small.

[Decision] Numeric literals distinguish unsuffixed integer/float nodes from suffixed `WidthInt` and `WidthFloat` nodes, which retain the token's digit string or text and suffix kind verbatim. `s64` and `f64` also retain their suffixes in the AST and are lowered to existing `Integer` and `Float` values after type checking. Parentheses and unary negation remain distinct nodes so the type checker can distinguish `-128s8` from `-(128s8)`. Rationale: To preserve suffix spelling in formatting and perform range checks restricted to direct negation in a later stage.

[Provisional] The AST directly reflects the grammar of [Syntax](../01-spec/01-02-syntax.md). Because it preserves written forms unchanged, the following constructs remain distinct AST nodes.

- Pipes `x |> e` (not expanded into calls)
- Calls containing placeholders (not expanded into lambdas)
- Parenthesized expressions `(e)`
- `else if` chains
- String interpolation, `try`, record updates, patterns in binding statements, and pattern alternatives and guards

Expansion of these constructs is performed by the type checker (when computing types) and desugaring (when building intermediate representations) according to [Syntax](../01-spec/01-02-syntax.md) and [Core calculus and desugaring](../01-spec/01-12-core-calculus.md). If the right-hand side of a pipe is a parenthesized expression node, it expands as `(e)(x)` by rule 2 regardless of contents. Whether rule 1 ("contains placeholders") applies is checked solely on direct arguments of the right-hand call.

[Decision] Binding sites, name uses, and declaration, attribute, type, statement, expression, and pattern nodes each carry a `span` and a node ID unique within a single check. Auxiliary lists and metadata attached to nodes (top-level declaration headers combining doc comments, attributes, and `public`, documentation comments, `uses` lists, string interpolation segments, range endpoints, attribute arguments, and qualified-name segments) carry only a `span` and no node ID. Node IDs are allocated from a per-check counter shared across all files parsed in one check (including standard library modules).

AST node kinds are as follows.

| Category | Nodes |
|---|---|
| Module | Module (one file), holding module documentation comment, header items list, `import` declarations list, original file-level effect declaration `file_uses: Option<UsesList>`, and top-level declarations list |
| File header | `language` line (version string and span), `dependency` and `package` blocks (name and field list). Items have node IDs; fields have name, string, and span with no node ID. Misplaced items are omitted from the list |
| Declarations | `import` declaration (name segments, `as` name), function declaration (including bodyless `@builtin` and `@external`), constant declaration, type declaration, data constructor declaration, type alias declaration, record declaration, field declaration, type class declaration (including superclasses), method declaration, implementation declaration, effect declaration, operation declaration, type parameter declaration (`effect` flag, `_` count for `F[_]`, constraint list), constraint (type class name or built-in constraint), parameter (function, lambda, method, or operation parameter), attribute |
| Types | Named type (qualified name and type arguments), function type (including `uses` list), parenthesized type, effect name in `uses` list (qualified name) |
| Statements | Binding statement (`bind` or `shadow`, pattern, type annotation), expression statement |
| Expressions | Literals (including `Decimal`), string interpolation (string segments and expressions), name (qualified name), `()`, parenthesized expression, list literal (element expressions and spread `..e` positions/expressions), call, placeholder, record construction (base expression for record update and field arguments), binary operation, unary operation, pipe, `if`, `match`, `match` branch (pattern alternatives, guard, body), lambda, `return`, `try`, block expression (statement-list body), `lazy`, `with` (binding list and body), `handle`, `handle` clause (operation name, parameter names or `_`, body), `resume` |
| Patterns | Wildcard, variable, literal (including leading `-`), `()`, constructor (qualified name, whether parentheses were written, arguments), record pattern (field patterns and whether `..` was written), range, list pattern (element patterns and `..` position with rest-binding variable) |
| Errors | Error declaration, error statement, error expression, error type, error pattern |

[Provisional] AST nodes also carry the following fields.

- `TryExpr` separately stores input `value` and `action`, distinguishing `TryAction::ImplicitReturn` from `Return { span }` (whose span runs from `or` through `return`). Traversal, type checking, and desugaring handle both actions explicitly, and the formatter preserves the author's choice.
- Top-level declarations store the `public` token span and `public(package)` parenthesis span (absent if unwritten), attribute list, and documentation comment. Constructor, field, method, operation, and implementation-function declarations also carry a documentation comment field.
- Qualified names are held as a sequence of segments (name and span per segment) with no length cap. What each segment denotes is determined by name resolution ("Resolution of qualified names" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)). Storing per-segment spans lets name resolution pinpoint which segment failed.

To serve as keys in name-resolution and type-checking tables, binding sites and name uses are separate nodes. Constructor patterns carry a flag recording whether parentheses were written even with zero arguments (so the type checker can report `Tree.Leaf()`; [Type checker](02-05-typechecker.md)). `with` bindings and `handle` clause parameter names are represented as binding sites just like the left-hand side of binding statements.

Error nodes are placed where syntax error recovery occurred. An AST containing error nodes is never passed to name resolution or later stages ("Stage progression when errors are found" in [Pipeline](02-01-pipeline.md)).

### Error recovery

[Provisional] After reporting a syntax error, the parser skips tokens until the next synchronization point and represents the skipped range as a single error node.

| Construct being parsed | Skip target |
|---|---|
| Header items and fields | Next `NEWLINE` or `end`. At `dependency name`, `package name`, or a top-level declaration start, exit as a missing terminator without skipping them. On a `language` line, look ahead: if the next `end` precedes any block start, top-level declaration, or EOF, emit E0901 as an unknown field; otherwise emit E0214 as a missing terminator and parse `language` as the next item |
| Top-level declarations | Line-leading `import`, `public`, `@`, `function`, `const`, `data`, `type`, `record`, `trait`, `implement`, or `effect` outside delimiters |
| `die` in attribute-name position | Report E0216 and consume `die`; if immediately followed by a declaration starter, leave it even on the same line, otherwise skip to the same synchronization point as block statements |
| Block statements, `match` branches, `handle` clauses, type declaration constructors, record fields, type class methods, effect operations, implementation function declarations | Next `NEWLINE` in the same block, closing `end` of that block, or invalid-symbol token `}` |
| Elements inside parentheses or brackets | Next `,` inside the same delimiters or the closing delimiter token |

While skipping, the parser tracks open and closed parentheses/brackets as well as block-opening keywords (`if` except after `else`, `lambda`, `match`, `lazy`, `handle`) and closing `end`, ignoring tokens inside nested delimiters or blocks as skip targets.

A `{` read as part of a block statement and not closed within that statement (for example `g() { ...` or `Point { x: 1, ...`, where no construct takes the brace as its block opener) is counted by the block. Braces that a construct reads are not counted: a `{` at the start of the block of `if`, `else`, `match`, `lambda`, `block`, `lazy`, `with`, `handle`, and a function body, with a `}` read as that construct's closer (including `}` before `else` of `if` and before a `with` of `handle` that starts the clauses, that is, a `with` whose next token after any line breaks is `case`, a `NEWLINE`, or a legacy `when …:` head; a resource binding `with r = … do` after that `}` is not read as the clauses), the braces of a brace-form refinement read for the recovery of E0263, and the braces of a skipped other-language form such as `fn (...) { ... }` or `try { ... }`. Braces inside a string interpolation, and braces already counted by an inner block, are not counted either. A later `}` in the same block is matched with a counted `{`: the parser reports E0212 for that `}` without the suggestion to close a construct with `end`, consumes it, and continues the block. Without this, the `}` would close the enclosing function or construct and the following statements and `end` would be reported again at the outer level. The `{` at the start of a construct's block is reported with E0212 and the suggestion to start the block with the construct's keyword. A `}` at the construct's closing position is reported with E0212 and the suggestion to close the construct with `end` and its name. In a one-line short lambda, a `}` on the same line after the body is read as the closer of the `{` at the start of the body and reported without the suggestion, since the short form has no closing keyword.

[Provisional] To suppress cascading syntax errors from a single mistake, after reporting a syntax error the parser suppresses further syntax errors until at least one token is successfully consumed. Reporting of invalid-symbol error tokens is exempt from this suppression.

### Nesting depth

[Provisional] The parser limits constructed AST depth to 1000. Depth is 0 at the module node and increments by 1 for each child node. Each of the following counts as 1 level.

- Nesting of expressions, types, patterns, and blocks (including each `if` in an `else if` chain).
- Each operator in a left-associative operator chain (`a + b + c`, `x |> f |> g`) and each call in a call chain (`f(a)(b)`). Although Pratt parsing reads these iteratively, the resulting tree grows deep to the left, so each step is counted.
- Each statement in a block. Although all statements are children of the block, the `i`-th statement (0-based) is counted at block depth plus `i + 1`, because desugaring turns blocks into nested core-calculus `let` expressions ([Core calculus and desugaring](../01-spec/01-12-core-calculus.md)).
- Each element of a list: list literal elements, call and constructor call arguments, record construction field arguments, string interpolation expressions, `with` bindings, `match` branches, and `handle` clauses. As with statements, the `i`-th element is counted at parent depth plus `i + 1`, because desugaring turns them into per-element core-calculus `let` nesting or decision-tree lowering turns them into `join` nesting (same chapter, [Intermediate representations and desugaring](02-06-ir-and-lowering.md)).
- Each pattern node. Pattern nodes within one `match` are counted across branches in order, across alternatives in order, and in preorder within each pattern, counting the `k`-th node (0-based) at `match` depth plus `k + 1`. Patterns on the left-hand side of binding statements are counted likewise relative to the binding statement. Because decision trees inspect and expand matrix columns one by one, tree depth is proportional to the number of positions inspected by a `match`'s patterns rather than raw pattern nesting depth.

When the limit is exceeded, a syntax error is reported at that location and parsing of the file aborts. Later stages traverse ASTs and their intermediate representations recursively. Aside from the constructs listed above (statements and list elements), nesting-creating desugarings and lowerings add only a constant number of levels per construct (pipe and placeholder expansion, `and` to `if`, `try` expansion, etc.). Recursion depth over ASTs and intermediate representations is therefore bounded by a constant multiple of this counted depth, and dropping ASTs and intermediate representations follows the same nesting depth. Any future lowering adding nesting proportional to element count is added to this counting rule.

The limit applies per-file to each AST. Although name resolution and type checking treat the whole program as a single unit ([Pipeline](02-01-pipeline.md)), iterating over modules is written as a loop so recursion depth does not grow with module count.

[Provisional] Type alias expansion has a separate limit from syntax depth. Because aliases can nest across declarations and substituting the same type argument into multiple positions multiplies type-tree nodes, per-file AST depth cannot bound it. Expanded types are capped at depth 1000 (root = 1) and 16,384 nodes. Type constructor applications, function types, and type parameters each count as one node, with function parameter and return types as children; duplicated shared targets are counted at each occurrence. Depth and node count after type-argument substitution are computed before copying, stopping and reporting E0208 as soon as either limit is exceeded. Alias dependencies are traversed with an explicit stack, caching expanded types from dependencies so declaration order never changes recursion depth or which types hit the limit.

[Provisional] Inferred types are subject to the same depth and node-count limits. Counting runs while building type trees across shared type-variable targets, stopping with E0208 when exceeded. Because resolving child type variables later enlarges parent types, the limit is also checked before transferring types to type-checker output. Boundary-type tests verify that types within the limits do not overflow the stack during unification, finalization, display, code generation, or dropping.

### Parser output

[Provisional] Parser output for one file consists of the following.

- AST (module node)
- List of comments
- List of diagnostics (restored deferred numeric-literal errors and syntax errors)

Non-deferred lexical errors belong to the tokenization diagnostic list. For each file, the loading stage orders diagnostics as that list, followed by restored numeric errors, followed by syntax errors. Interpolation symbol errors are included in parser diagnostics.

The loading stage determines the next modules to load from the resulting `import` declarations ([Source management and spans](02-02-source-and-spans.md)). If any file's diagnostics contain an error, processing stops after all files are parsed and does not advance to name resolution ([Pipeline](02-01-pipeline.md)).

[Decision] File-level effect declarations keep the original `UsesList` and UTF-8 byte span in `Module.file_uses` without copying into `FnDecl.uses`. Parsing returns the AST containing the declaration as written, and declaration collection in name resolution and type checking computes merged contracts from this original declaration. Syntax consumers (packages, formatter, inventory) read the original `Module.file_uses`, while type-checking consumers read merged contracts. Rationale: To separate source edit ranges from merged semantics.

### Uses

[Provisional] The AST is shared between the execution path (name resolution through desugaring) and the [Formatter](../06-tooling/06-03-formatter.md). In addition to parser output (AST and comment list), the formatter takes the sequence of tokens and line-break markers with spans produced by tokenization, because author line-break positions remain in that sequence rather than the AST. How each input is used is specified in "Input representation" in [Formatter](../06-tooling/06-03-formatter.md).

### Standard library source syntax

[Decision] Standard library source is written as modules using the same syntax as user modules. Built-in functions are declared as bodyless function declarations annotated with `@builtin("name")`. `@builtin` is allowed only in standard library source, and bodyless function declarations are allowed only when annotated with `@builtin` or `@external` ("External function declarations" in [Syntax](../01-spec/01-02-syntax.md)). Built-in function types are given by their declaration signatures. Rationale: So built-in functions have source declarations and documentation comments just like other functions.

[Provisional] The parser accepts a flag indicating whether the source being parsed is standard library source.

- A function declaration annotated with `@builtin` ends at its signature (return type and `uses` list) without a body or `end function`. The parser ends the declaration at the `NEWLINE` following the signature and creates a bodyless function declaration node. `@builtin` takes a single string literal argument.
- In standard library source, `@builtin` is accepted in addition to regular attribute names, and may be attached only to function declarations.
- In standard library source, the built-in constraint `ordered` representing types with order comparison operators is accepted in type parameter constraint positions ("Context restrictions" above).
- Writing `@builtin` in user source is a syntax error stating that `@builtin` is allowed only in standard library source. To reduce cascading errors, that declaration is parsed as a bodyless `@builtin` declaration.

How built-in function names are linked to implementations in the language implementation is specified in "Storing standard library source" in [Name resolution and module loading](02-04-resolver.md).
