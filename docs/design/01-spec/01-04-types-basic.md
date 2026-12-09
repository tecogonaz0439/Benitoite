# Basic types semantics

## Purpose and scope

This chapter specifies the value ranges, literal values, operator semantics, and runtime error conditions for the basic types: integers and floating-point numbers of each width, `String`, `Character`, `Boolean`, `Unit`, and `Decimal`. Bitwise operation functions are also specified here.

Among functions operating on basic types, those needed to define semantics (string functions handling positions and lengths, and type conversions) are specified in this chapter. The full list of other functions is specified in [Standard library](../03-interop/03-06-stdlib.md).

## Background

The lexical forms of literals are specified in [Lexical structure](01-01-lexical.md), and operator precedence and associativity are specified in [Syntax](01-02-syntax.md). Operator typing (how type inference handles `+` working on multiple types) is specified in [Type system](01-06-type-system.md), and expression evaluation order and how a program stops upon a runtime error are specified in [Evaluation semantics](01-08-evaluation.md).

An operation described in this chapter as "is a runtime error" halts the program without returning a value. There is no mechanism to catch runtime errors. [Decision] A function's type does not express in its type or effects whether the function can cause a runtime error. A runtime error terminates the process abnormally (crashes). Versions of arithmetic functions that return `Option` or `Result` on failure are not provided.

[Decision] Arithmetic runtime errors (integer overflow, `Decimal` overflow, division by zero) are handled in two stages:

- Checking before execution: the following cases, which are known with certainty before execution, are reported as warnings. Warnings do not halt checking or execution.
  - Direct calls to `div` or `mod` on any integer type, `floorDivide` or `floorModulo` on any integer module, or `/` on `Decimal` whose divisor is a constant expression ("Constants (first release)" in [Syntax](01-02-syntax.md)) evaluating to 0 (W0401). The dividend need not be a constant expression.
  - Operations that can overflow (`+`, `-`, `*`, `div` on any integer type; unary `-` on signed integers; direct calls to `floorDivide` or `absolute` on any integer module ([Standard library](../03-interop/03-06-stdlib.md)); `+`, `-`, `*`, `/` on `Decimal`) when all arguments are constant expressions and the calculation hits an overflow condition (W0402). This includes unsigned subtraction producing a result below 0 (such as `0u16 - 1u16`).
- At runtime: when a value is known only during execution (such as 0 or a large value held in a variable), it is a runtime error.

Here the integer modules are `Integer8`, `Integer16`, `Integer32`, `Integer`, `Integer64`, `UnsignedInteger16`, `UnsignedInteger32`, `UnsignedInteger64`, and `UnsignedInteger`. Direct calls to standard functions include import aliases. User-defined functions with the same name, calls through function values, placeholders, pipes, and `Byte` are excluded from these standard-function warnings.

[Decision] The language implementation may warn on the following failures when local interval analysis proves them with certainty within its budget. Arithmetic targets are the seven types `Integer8`, `Integer16`, `Integer32`, `Integer64`, `UnsignedInteger16`, `UnsignedInteger32`, and `UnsignedInteger64`, with the same rules applying to the aliases `Integer` and `UnsignedInteger`.

- Division by zero when the divisor of `div` or `mod` has the singleton interval `[0,0]` (W0401).
- Overflow for addition, subtraction, multiplication by a constant where either operand is a singleton interval, and unary negation on the four signed types, when the entire mathematical result interval lies outside the target type's value range (W0402).
- Out-of-domain shift amount on direct calls to shift functions in each integer module and the two modules `Byte` and `UnsignedInteger8` for `UnsignedInteger8` (alias `Byte`), when all arguments have normal values and the non-empty shift-amount interval is disjoint from `[0,w−1]` (W0404). `w` is the bit width of the shifted value (8 for `Byte`). This applies to `shiftLeft`, `shiftRight`, and `shiftRightUnsigned` for signed types, and `shiftLeft` and `shiftRight` for unsigned types and `Byte`. Import aliases resolving to the same standard declaration are included; user-defined functions of the same name, placeholders, pipes, and calls through function values are excluded. Bits discarded by left shift are not treated as overflow.

These warnings state that failure occurs if the operation or call is reached and all operands or arguments evaluate normally. They do not guarantee whole-program failure, reachability, or termination. Unknown values and exhausted analysis budget do not become new checking errors, and runtime checks are preserved. Rationale: Because local analysis operates within a budget, it does not require exhaustive warnings and reports provable failures before execution.

W0404 applies only to direct shift-amount arguments and does not apply to effect operations or HTTP record fields. Rationale: Because effect operations can be handled by language handlers, an argument outside the default implementation's domain does not necessarily cause the call to fail ([Effects](01-07-effects.md#user-defined-effects-and-handlers-first-release)).

Local analysis preserves intervals obtained from ordinary `bind` and `shadow`, narrows them using comparisons between a local variable of the same integer type and a constant, `if`, short-circuiting `and`/`or`, and `match` guards, and joins them into a closed interval containing the normal values of branches. `match` on `Integer64` uses literal, range, binding, and wildcard patterns; the other six types use only binding, wildcard, and guard patterns in accordance with existing pattern restrictions.

Result intervals that lie only partly outside the value range, or multi-value divisor intervals containing 0, do not produce new warnings from local analysis. Result intervals for general multiplication, division, and remainder default to the type's full range, and neither inter-variable correlations nor inter-procedural value propagation are tracked. `Byte` arithmetic and unsigned unary negation remain type errors. The constant-expression warning conditions above are preserved.

When independently analyzing direct children of unsupported syntax, outer local integer intervals may be forgotten and only facts inside that child used. When analyzing lambdas, `lazy`, or handler clauses as separate bodies, integer intervals for parameters and captured values start from the full range of their types. These warnings state failure if the target position of each analysis input is reached and its operands are obtained normally; they do not assert reachability of unknown parent syntax or calls to separate bodies. Ordinary `return` analyzes up to its operand and propagates no normal value afterward. `try`, `with`, `handle`, and `resume` do not propagate new integer facts outward from the parent value.

When evaluating a top-level constant actually halts with an arithmetic failure, it is a checking error (E0435) rather than a warning. Local-analysis warnings alone do not trigger E0435. `Float` and `Float32` operations do not cause runtime errors on division by zero or out-of-range results (below) and are excluded from these warnings. Cases where conversion functions return `Option.None` or `Range` checks return `Result.Error` are also excluded from these warnings.

The type `Option[T]` used in this chapter is defined by the prelude, with values `Option.Some(x)` and `Option.None` ([Algebraic data types and pattern matching](01-05-data-types.md), [Standard library](../03-interop/03-06-stdlib.md)).

## Specification

Notation such as `f(a, b)` in function tables indicates a function and its parameters. In actual code, ordinary functions taking two or more arguments are called with named arguments using their declared parameter names.

### List of types

[Decision] The canonical names, aliases, and default display names of numeric types are as follows. An alias denotes the same type and follows the same operational rules.

| Canonical name | Alias and default display name | Value range |
|---|---|---|
| `Integer8`, `Integer16`, `Integer32` | Canonical name | Signed integers of width `w` = 8, 16, 32 bits: −2^(w−1) through 2^(w−1) − 1 |
| `Integer64` | `Integer` | −2^63 through 2^63 − 1 |
| `UnsignedInteger8` | `Byte` | 0 through 255; has no arithmetic operations |
| `UnsignedInteger16`, `UnsignedInteger32` | Canonical name | Unsigned integers of width `w` = 16, 32 bits: 0 through 2^w − 1 |
| `UnsignedInteger64` | Alias `UnsignedInteger`; displayed as `UnsignedInteger64` | 0 through 2^64 − 1 |
| `Float32` | Canonical name | IEEE 754 single precision (`binary32`) |
| `Float64` | `Float` | IEEE 754 double precision (`binary64`) |

Rationale: To allow width-explicit names while preserving existing scripts and diagnostic/output display names. Below, 64-bit signed integer, double precision, and 8-bit unsigned integer are primarily written `Integer`, `Float`, and `Byte`.

[Decision] The basic types consist of the ten numeric types and the following five types:

| Type | Values |
|---|---|
| `String` | Sequences of Unicode scalar values |
| `Character` | A single Unicode scalar value |
| `Boolean` | `true` and `false` |
| `Unit` | `()` only |
| `Decimal` | 128-bit decimal numbers |

[Provisional] There are no implicit conversions among basic types. Mixing `Integer` and `Float` in an operation (`1 + 2.0`) is a type error, as is mixing `Decimal` with `Integer` or `Float`. Conversions are made explicit with the functions in "Type conversions" below. When an integer literal is written where a `Float` is expected (such as `x * 2` when `x` is `Float`), the diagnostic indicates writing `2.0`.

[Decision] Mixing numbers of different widths or signedness in operations, comparisons, or equality is also a type error. An unsuffixed `1` remains `Integer` even when `Integer32` is expected. Use the target suffix on literals and conversion functions on dynamic values.

### Integer

[Decision] `Integer` is a 64-bit signed integer with value range −2^63 through 2^63 − 1. If an arithmetic result exceeds this range, it is a runtime error; out-of-range values must not wrap around.

[Provisional] The value of an integer literal is the number represented by its token's digit sequence. An integer literal whose value exceeds the range of `Integer` is a type error. However, an expression applying unary `-` directly to an integer literal (`-9223372036854775808`) is range-checked including the sign.

[Provisional] The semantics of `Integer` operators are as follows, where `a` and `b` are `Integer` values:

| Expression | Value | Runtime error condition |
|---|---|---|
| `a + b`, `a - b`, `a * b` | Mathematical sum, difference, product | Result exceeds range |
| `-a` | Negated value | `a` is −2^63 |
| `a div b` | Quotient truncated toward 0 | `b` is 0; or `a` is −2^63 and `b` is −1 |
| `a mod b` | Mathematical integer `a − q × b`, where `q` is the quotient of `a` divided by `b` truncated toward 0 | `b` is 0 |

[Decision] Integer division is written `div` and remainder `mod`. `div` truncates toward 0, and the sign of `mod` matches `a` or is 0. For example, `-7 div 2` is `-3`, `-7 mod 2` is `-1`, and `7 mod -2` is `1`. When `a` is −2^63 and `b` is −1, although the quotient `q` exceeds the range of `Integer`, `a mod b` is `0` and is not a runtime error.

[Decision] `/` cannot be used on `Integer`. Using `/` on `Integer` is a type error, and the diagnostic suggests `div` (and notes converting with `Integer.toFloat` before using `/` when a real-number quotient is wanted).

[Provisional] Division and remainder rounding toward negative infinity are provided as functions:

| Function | Value | Runtime error condition |
|---|---|---|
| `Integer.floorDivide(a, b)` | Quotient rounded toward negative infinity | `b` is 0; or `a` is −2^63 and `b` is −1 |
| `Integer.floorModulo(a: a, b: b)` | Mathematical integer `a − q × b`, where `q` is the quotient of `a` divided by `b` rounded toward negative infinity; sign matches `b` or is 0 | `b` is 0 |

For example, `Integer.floorDivide(a: -7, b: 2)` is `-4`, and `Integer.floorModulo(a: -7, b: 2)` is `1`. When `a` is −2^63 and `b` is −1, `Integer.floorModulo(a: a, b: b)` is `0`.

[Provisional] Comparison operators on `Integer` (`=`, `<>`, `<`, `<=`, `>`, `>=`) compare numeric magnitude and equality.

There are no bitwise operators (such as bitwise AND or shifts); bitwise operations are provided as functions ("Bitwise operations (first release)" below).

[Decision] `Integer8`, `Integer16`, and `Integer32` have the same arithmetic and comparisons as `Integer` within their respective ranges above. `UnsignedInteger16`, `UnsignedInteger32`, and `UnsignedInteger64` have same-type `+`, binary `-`, `*`, `div`, `mod`, and comparisons. Results exceeding the range or unsigned subtraction below 0 are runtime errors and do not wrap. `/` cannot be used, and unary `-` cannot be used on unsigned types even for 0.

Signed `div` truncates toward 0, and `mod` has the sign of the left operand or is 0. For each signed width, minimum value `div -1` is a runtime error, while minimum value `mod -1` is 0. Unsigned `div` and `mod` return non-negative quotients and remainders. Division by 0 is a runtime error in all cases. `floorDivide` and `floorModulo` in each module round toward negative infinity like `Integer` for signed types and agree with `div` and `mod` for unsigned types. `absolute` is a runtime error on the minimum value for signed types and returns the original value for unsigned types.

Rationale: To keep division and arithmetic failure semantics unchanged when only the width changes.

[Decision] Suffixed integer literals are checked against the range of their type; `u64` can represent up to 2^64 − 1. A unary minus directly attached to a signed literal is checked including the sign, so `-128s8` is valid. Parenthesized `-(128s8)` is excluded from this exception and is an error because the inner literal is out of range. `-0u16` and `-1u8` are also static errors. Exponentiation and wrapping arithmetic functions are not provided.

Constant and range patterns cannot be used with `Integer8`, `Integer16`, `Integer32`, or any unsigned width; branch using bindings or wildcards with guards. The `s64` suffix follows the existing `Integer` pattern rules.

The following example illustrates boundary values of each width and alias identity. Output carries no suffixes.

```benitoite
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  bind a: Integer8 <- -128s8
  bind b: Integer16 <- -32768s16
  bind c: Integer32 <- -2147483648s32
  bind d: Integer64 <- -9223372036854775808s64
  bind e: UnsignedInteger8 <- 255u8
  bind f: UnsignedInteger16 <- 65535u16
  bind g: UnsignedInteger32 <- 4294967295u32
  bind h: UnsignedInteger <- 18446744073709551615u64
  Console.writeLine("${a}, ${b}, ${c}, ${Integer.toString(d)}")
  Console.writeLine("${Byte.toString(e)}, ${f}, ${g}, ${UnsignedInteger64.toString(h)}")
  Console.writeLine("${(-128s8) mod -1s8}, ${Integer8.floorModulo(a: -128s8, b: -1s8)}")
end function
```

```output
-128, -32768, -2147483648, -9223372036854775808
255, 65535, 4294967295, 18446744073709551615
0, 0
```

Parenthesized negation rejects an out-of-range positive literal:

```benitoite error
function main() -> Unit
  bind _ <- -(128s8)
end function
```

```diagnostic
E0447
integer literal is out of range for `Integer8`
```

Unsigned negation and `Byte` arithmetic are disallowed even for zero:

```benitoite error
function main() -> Unit
  bind _ <- -0u16
  bind _ <- 1u8 + 2u8
end function
```

```diagnostic
E0405
`-` cannot be applied to `UnsignedInteger16`
`+` cannot be applied to `Byte`
```

An unsuffixed integer literal is not narrowed to match a type annotation:

```benitoite error
function main() -> Unit
  bind n: Integer32 <- 1
end function
```

```diagnostic
E0401
```

Arithmetic overflow in `const` is a pre-execution error:

```benitoite error
const belowZero: UnsignedInteger16 = 0u16 - 1u16
function main() -> Unit
end function
```

```diagnostic
E0435
integer overflow
```

### Float

[Provisional] `Float` is an IEEE 754 double-precision (`binary64`) value, including positive and negative zero, positive and negative infinity, and NaN.

[Provisional] The value of a floating-point literal is the `Float` value nearest to the token's decimal number; on a tie, the value whose significand has least significant bit 0 is chosen. A floating-point literal whose magnitude exceeds the maximum finite value (rounding to infinity) is a type error.

[Provisional] The `Float` operators `+`, `-`, `*`, `/` and unary `-` follow IEEE 754 round half to even. Division by zero is not a runtime error and returns infinity or NaN per IEEE 754. `div` and `mod` cannot be used on `Float`.

[Provisional] Comparison operators on `Float` follow IEEE 754 comparison semantics:

- `0.0 = -0.0` is `true`.
- Comparing NaN with `=`, `<`, `<=`, `>`, or `>=` always yields `false`, and `<>` yields `true`. NaN is not equal to itself.

To test whether a value is NaN, use `Float.isNaN(x)`.

`Float` values cannot appear in patterns ([Syntax](01-02-syntax.md)).

[Decision] `Float32` is a `binary32` value including positive and negative zero, infinity, and NaN. Value creation and each result of `+`, `-`, `*`, and `/` are rounded using `binary32` round half to even; computation is not kept in double precision and operations are not contracted into fused multiply-add. Unary `-` flips the sign. Division by zero, special values, and comparison follow the same rules as `Float`, and finite operands producing infinity are not runtime errors. Preservation of extra NaN payload bits is not guaranteed.

Rationale: Fixing rounding after every operation aligns in-language computation and comparisons with single-precision semantics.

An `f32` literal is rounded directly from its decimal digit sequence to `binary32`. A literal rounding to infinity is a static error, while underflow to signed zero is accepted. Constant and range patterns on `Float32` are disallowed. The `f64` suffix follows the rules for `Float`.

In the following example, per-operation rounding leaves `16777216.0f32 + 1.0f32` equal to the original value, so the subsequent subtraction yields zero:

```benitoite
import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  bind single: Float32 <- (16777216.0f32 + 1.0f32) - 16777216.0f32
  bind double: Float64 <- 1.5f64
  Console.writeLine("${single}, ${Float.toString(double)}, ${0.1f32}, ${-0.0f32}")
  Console.writeLine("${Float32.isNaN(0.0f32 / 0.0f32)}, ${Float32.isInfinite(1.0f32 / 0.0f32)}")
  Console.writeLine("${Integer8.fromInteger(128) = Option.None}, ${UnsignedInteger64.fromDecimal(1.0m) = Option.Some(1u64)}")
end function
```

```output
0.0, 1.5, 0.1, -0.0
true, true
true, true
```

### String

[Decision] A `String` value is a sequence of Unicode scalar values (U+0000–U+D7FF and U+E000–U+10FFFF). A string can also be treated as the UTF-8 byte sequence encoding those scalar values. No `String` value can contain surrogates or invalid UTF-8 byte sequences. Strings are immutable.

[Decision] Operations that receive external bytes as a `String` (such as reading file contents) do not replace or drop invalid UTF-8 byte sequences. Operation behavior is specified in [Effects](01-07-effects.md).

String positions have two units, both 0-based:

- **Byte position**: position in the UTF-8 encoded byte sequence. Byte positions lying on a character boundary (start, end, or the first byte of any encoded scalar value) are called boundary positions.
- **Character position**: position in the sequence of scalar values.

[Decision] Functions handling positions or lengths include the unit in their names: `byte` for byte positions and `character` for character positions (unit words are never abbreviated). Unitless `String.length` is not provided; using nonexistent names such as `String.length` produces a diagnostic suggesting unit-bearing functions.

[Provisional] Functions handling positions and lengths are as follows. Ranges are half-open (including `start` and excluding `stop`).

| Function | Type | Value |
|---|---|---|
| `String.byteLength(s)` | `function(s: String) -> Integer` | Byte length of `s` |
| `String.byteSlice(s: s, start: start, stop: stop)` | `function(s: String, start: Integer, stop: Integer) -> Option[String]` | Substring from byte position `start` to `stop` |
| `String.characterCount(s)` | `function(s: String) -> Integer` | Number of scalar values in `s` |
| `String.characterAt(s: s, i: i)` | `function(s: String, i: Integer) -> Option[Character]` | Scalar value at character position `i` |
| `String.characterSlice(s: s, start: start, stop: stop)` | `function(s: String, start: Integer, stop: Integer) -> Option[String]` | Substring from character position `start` to `stop` |

[Decision] Functions taking positions return `Option.None` rather than causing a runtime error when a position is invalid. Invalid positions are:

- `String.characterAt(s: s, i: i)`: `i < 0` or `i >= String.characterCount(s)`.
- `String.byteSlice(s: s, start: start, stop: stop)`: `start < 0`, `stop < start`, `stop > String.byteLength(s)`, or `start` or `stop` is not a boundary position.
- `String.characterSlice(s: s, start: start, stop: stop)`: `start < 0`, `stop < start`, or `stop > String.characterCount(s)`.

[Decision] `String.byteLength` must return in time independent of string length. Functions whose names include `character` may take time proportional to string length.

String operations not using positions (splitting, line splitting, prefix checks, searching, replacement, conversion to `Character` sequences, and so on) are specified in [Standard library](../03-interop/03-06-stdlib.md).

[Decision] `a + b` concatenates `b` after `a`. Both sides must be `String`; concatenating `String` with another type using `+` is a type error, and the diagnostic suggests converting with `Integer.toString` or similar.

[Provisional] `=` and `<>` on `String` test equality of scalar value sequences without Unicode normalization (NFC "が" and NFD "か" + combining dakuten are not equal). `<`, `<=`, `>`, and `>=` compare lexicographically by scalar value, which agrees with lexicographical UTF-8 byte order.

### Character

[Provisional] A `Character` value is a single Unicode scalar value, written with character literals ([Lexical structure](01-01-lexical.md)).

[Provisional] Comparison operators on `Character` compare scalar values. Arithmetic operators cannot be used on `Character`, nor can `Character` and `String` be concatenated with `+`.

[Provisional] Conversion functions for `Character` are as follows:

| Function | Type | Value |
|---|---|---|
| `Character.toInteger(c)` | `function(c: Character) -> Integer` | Scalar value |
| `Character.fromInteger(n)` | `function(n: Integer) -> Option[Character]` | Scalar value `n`, or `Option.None` if `n` is not a valid scalar value |
| `Character.toString(c)` | `function(c: Character) -> String` | One-character string containing only `c` |

### Boolean

[Provisional] The values of `Boolean` are `true` and `false`.

| Expression | Value |
|---|---|
| `not a` | Negation of `a` |
| `a and b` | `false` without evaluating `b` if `a` is `false`; otherwise the value of `b` |
| `a or b` | `true` without evaluating `b` if `a` is `true`; otherwise the value of `b` |

`and` and `or` can skip evaluating their right-hand side (short-circuit evaluation); if `b` has external effects, those effects do not occur either.

[Provisional] Only `=` and `<>` can be used on `Boolean`; ordering comparisons such as `<` are not allowed.

### Unit

[Provisional] The only value of `Unit` is `()`. `=` and `<>` can be used on `Unit`, and `() = ()` is always `true`.

### Byte (first release)

[Decision] A `Byte` value is an integer from 0 through 255.

- `=`, `<>`, and ordering comparison operators (`<`, `<=`, `>`, `>=`) can be used on `Byte`, comparing numeric magnitude.
- Arithmetic operators (`+`, `-`, `*`, `/`, `div`, `mod`, unary `-`) cannot be used on `Byte`; convert with `Byte.toInteger` first to compute.
- Values can be written with `u8`-suffixed literals (`255u8`). `UnsignedInteger8` is the same type and does not enable arithmetic. There is no implicit conversion between `Byte` and `Integer`.

| Function | Type | Value |
|---|---|---|
| `Byte.fromInteger(n)` | `function(n: Integer) -> Option[Byte]` | `Byte` with value `n` if 0 ≤ `n` ≤ 255; otherwise `Option.None` |
| `Byte.toInteger(b)` | `function(b: Byte) -> Integer` | Value of `b` |
| `Byte.toString(b)` | `function(b: Byte) -> String` | Decimal string representation of `b` |

### Decimal (first release)

[Decision] A `Decimal` value is a number of the form `m / 10^e`, where `m` is an integer with −2^96 < `m` < 2^96 and `e` is an integer from 0 through 28. `e` is called the scale.

- The same number can be represented with different scales (`1.0m` has `m` = 10, `e` = 1; `1.00m` has `m` = 100, `e` = 2); they represent the same number and compare equal with `=`. Scale appears in `Decimal.toString`.
- Values with `m` = 0 carry no sign: `-0.0m` is the same value as `0.0m`.
- The maximum magnitude is (2^96 − 1) (approximately 7.9 × 10^28).

[Provisional] The value of a `Decimal` literal ([Lexical structure](01-01-lexical.md)) is the exact decimal number before the `m` suffix, with scale equal to the number of digits after the decimal point (0 if there is no decimal point); `1.50m` has scale 2. A literal with 29 or more digits after the decimal point, or whose value exceeds the range above, is a type error; no rounding is performed. Unary `-` applied directly to a `Decimal` literal is range-checked including the sign.

[Provisional] The semantics of `Decimal` operators are as follows, where `a` and `b` are `Decimal` values with scales `ea` and `eb`:

| Expression | Value | Result scale | Runtime error condition |
|---|---|---|---|
| `a + b`, `a - b` | Mathematical sum, difference | `max(ea, eb)` | Result unrepresentable even after rounding by the rule below |
| `a * b` | Mathematical product | `ea + eb` | Same as above |
| `a / b` | Mathematical quotient | See below | `b` is 0; or result unrepresentable even after rounding below |
| `-a` | Negated value | `ea` | None |

[Provisional] When an arithmetic result cannot be represented at the scale in the table above (scale exceeds 28 or `m` exceeds its range), the scale is reduced to the largest scale ≤ 28 for which `m` fits in range, rounding with round half to even (ties to even `m`). If `m` still exceeds range at scale 0, it is a runtime error.

[Provisional] The result of `a / b` is as follows:

- If the quotient can be represented exactly with scale ≤ 28 and `m` in range, take the representation with the smallest scale ≥ `max(ea − eb, 0)`. For example, `1.00m / 4m` is `0.25m`, `6.0m / 2m` is `3.0m`, and `6m / 2.0m` is `3m`.
- If it cannot be represented exactly, round with round half to even at the largest scale ≤ 28 for which `m` fits in range. For example, `1m / 3m` is `0.3333333333333333333333333333m` (scale 28).

[Provisional] Comparison operators on `Decimal` (`=`, `<>`, `<`, `<=`, `>`, `>=`) compare numeric magnitude and equality without comparing scale. `div` and `mod` cannot be used on `Decimal`.

`Decimal` values cannot appear in patterns ([Syntax](01-02-syntax.md)).

[Provisional] `Decimal` rounding functions and the prelude type `RoundingMode` ([Algebraic data types and pattern matching](01-05-data-types.md)) are as follows:

| Function | Type | Value |
|---|---|---|
| `Decimal.round(x, places, mode)` | `function(x: Decimal, places: Integer, mode: RoundingMode) -> Decimal` | `x` rounded to scale `places` using `mode`; if `x`'s scale is less than `places`, pads trailing zeros (`Decimal.round(x: 1.5m, places: 2, mode: mode)` is `1.50m`) |
| `Decimal.absolute(x)` | `function(x: Decimal) -> Decimal` | Absolute value, preserving `x`'s scale |

| `RoundingMode` constructor | Rounding rule |
|---|---|
| `RoundingMode.HalfToEven` | Nearest value; ties to even last digit |
| `RoundingMode.HalfAwayFromZero` | Nearest value; ties away from zero |
| `RoundingMode.TowardZero` | Toward zero (truncation) |
| `RoundingMode.TowardNegativeInfinity` | Toward negative infinity |
| `RoundingMode.TowardPositiveInfinity` | Toward positive infinity |

[Decision] If `places` in `Decimal.round` is not between 0 and 28 inclusive, it is a runtime error. If `m` after rounding or zero-padding exceeds range, it is also a runtime error.

### Bitwise operations (first release)

[Decision] Bitwise operations are provided as functions rather than operators. `Integer` values are treated as 64-bit two's-complement bit sequences.

| Function | Type | Value |
|---|---|---|
| `Integer.bitwiseAnd(a, b)` | `function(a: Integer, b: Integer) -> Integer` | Bitwise AND |
| `Integer.bitwiseOr(a, b)` | `function(a: Integer, b: Integer) -> Integer` | Bitwise OR |
| `Integer.bitwiseExclusiveOr(a, b)` | `function(a: Integer, b: Integer) -> Integer` | Bitwise XOR |
| `Integer.bitwiseNot(a)` | `function(a: Integer) -> Integer` | All bits inverted |
| `Integer.shiftLeft(a, n)` | `function(a: Integer, n: Integer) -> Integer` | Shifted left by `n` bits; high bits shifted out are discarded and low bits filled with 0 |
| `Integer.shiftRight(a, n)` | `function(a: Integer, n: Integer) -> Integer` | Shifted right by `n` bits; high bits filled with the sign bit (arithmetic shift) |
| `Integer.shiftRightUnsigned(a, n)` | `function(a: Integer, n: Integer) -> Integer` | Shifted right by `n` bits; high bits filled with 0 (logical shift) |

[Decision] In `Integer` shifts, if `n` is not between 0 and 63 inclusive, it is a runtime error. High bits discarded by `shiftLeft` do not cause an overflow runtime error.

`Byte` provides bitwise operations of the same names, treating values as 8-bit sequences:

| Function | Type | Value |
|---|---|---|
| `Byte.bitwiseAnd(a, b)`, `Byte.bitwiseOr(a, b)`, `Byte.bitwiseExclusiveOr(a, b)` | `function(a: Byte, b: Byte) -> Byte` | Same as the identically named `Integer` functions |
| `Byte.bitwiseNot(a)` | `function(a: Byte) -> Byte` | All 8 bits inverted |
| `Byte.shiftLeft(a, n)` | `function(a: Byte, n: Integer) -> Byte` | Shifted left by `n` bits; bits shifted past 8 bits are discarded |
| `Byte.shiftRight(a, n)` | `function(a: Byte, n: Integer) -> Byte` | Shifted right by `n` bits; high bits filled with 0 |

[Decision] In `Byte` shifts, if `n` is not between 0 and 7 inclusive, it is a runtime error.

[Decision] The six additional integer types also provide `bitwiseAnd`, `bitwiseOr`, `bitwiseExclusiveOr`, `bitwiseNot`, `shiftLeft`, and `shiftRight`, and the three signed types also provide `shiftRightUnsigned`. Binary bitwise operations have type `function(a: T, b: T) -> T`, inversion has type `function(a: T) -> T`, and shifts have type `function(a: T, n: Integer) -> T`, where `T` is each integer type and the shift amount is passed as `Integer`.

For width `w`, the shift amount must be between 0 and `w − 1` inclusive; out-of-range amounts are runtime errors. Left shift discards bits beyond width `w` and fills low bits with 0. Right shift fills high bits with the sign bit for signed types and 0 for unsigned types and `shiftRightUnsigned`. Signed values are treated as `w`-bit two's-complement bit sequences. Rationale: To distinguish bit-sequence truncation from arithmetic overflow.

### Type conversions

[Provisional] Conversion functions among basic types are as follows; fallible conversions return `Option`.

| Function | Type | Value |
|---|---|---|
| `Integer.toFloat(n)` | `function(n: Integer) -> Float` | Nearest `Float` value to `n` (round half to even) |
| `Float.truncate(x)` | `function(x: Float) -> Option[Integer]` | Integer truncated toward 0; `Option.None` if `x` is NaN, infinite, or exceeds `Integer` range |
| `Integer.toString(n)` | `function(n: Integer) -> String` | Decimal representation of `n`, with leading `-` for negative numbers |
| `Float.toString(x)` | `function(x: Float) -> String` | Representation per the rules below |
| `Integer.parse(s)` | `function(s: String) -> Option[Integer]` | Parsed decimal integer, or `Option.None` if malformed or out of range |
| `Float.parse(s)` | `function(s: String) -> Option[Float]` | Parsed decimal number rounded by the same rules as floating-point literals; `Option.None` if malformed or if a floating-point literal with that spelling would be a type error (rounding to infinity) |
| `Decimal.fromInteger(n)` | `function(n: Integer) -> Decimal` | Value equal to `n` with scale 0 |
| `Decimal.truncate(x)` | `function(x: Decimal) -> Option[Integer]` | Integer truncated toward 0; `Option.None` if out of `Integer` range |
| `Decimal.toFloat(x)` | `function(x: Decimal) -> Float` | Nearest `Float` value to `x` (round half to even) |
| `Decimal.fromFloat(x)` | `function(x: Float) -> Option[Decimal]` | The number represented by `Float.toString(x)` read as a `Decimal`. Scale is the number of digits after the decimal point after expanding any exponent (`Decimal.fromFloat(1.0e21)` has scale 0 `1000000000000000000000`; `Decimal.fromFloat(1.5e-7)` has scale 8 `0.00000015`; `Decimal.fromFloat(0.1)` has scale 1 `0.1`). If 29 or more digits follow the decimal point, rounds to scale 28 with round half to even. `Option.None` if `x` is NaN, infinite, or exceeds `Decimal` magnitude |
| `Decimal.toString(x)` | `function(x: Decimal) -> String` | Representation per the rules below |
| `Decimal.parse(s)` | `function(s: String) -> Option[Decimal]` | Parsed decimal number; `Option.None` if malformed or if a `Decimal` literal with that spelling would be a type error |

[Decision] Conversions for the additional numeric types are as follows. In the table, `T` ranges over `Integer8`, `Integer16`, `Integer32`, `UnsignedInteger16`, and `UnsignedInteger32`, and `U` ranges over those five plus `UnsignedInteger64`. Functions live in the module named after each type and are all pure.

| Function | Type | Value |
|---|---|---|
| `T.fromInteger(n)` | `function(n: Integer) -> Option[T]` | `Some` if `n` fits in `T`'s range; `None` if out of range |
| `T.toInteger(n)` | `function(n: T) -> Integer` | Exact value across the full domain |
| `U.parse(s)` | `function(s: String) -> Option[U]` | Same decimal lexical form as `Integer.parse`; unsigned types reject `-`; `None` if out of range |
| `U.toString(n)` | `function(n: U) -> String` | Decimal representation, leading `-` for negative values, no suffix |
| `U.toFloat(n)` | `function(n: U) -> Float` | `binary64` value via round half to even; exact across the full domain for all five `T` types |
| `UnsignedInteger64.fromInteger(n)` | `function(n: Integer) -> Option[UnsignedInteger64]` | `None` for negative values; exact value otherwise |
| `UnsignedInteger64.toInteger(n)` | `function(n: UnsignedInteger64) -> Option[Integer]` | `None` for ≥ 2^63; exact value otherwise |
| `UnsignedInteger64.toDecimal(n)` | `function(n: UnsignedInteger64) -> Decimal` | Exact value across the full domain with scale 0 |
| `UnsignedInteger64.fromDecimal(x)` | `function(x: Decimal) -> Option[UnsignedInteger64]` | `Some` if mathematically an integer in 0 through 2^64 − 1 (`1.0m` is accepted); `None` otherwise |
| `Float32.fromFloat(n)` | `function(n: Float) -> Option[Float32]` | Narrows via round half to even; `None` if a finite value rounds to infinity; existing infinity and NaN yield `Some`; preserves underflow to zero and sign of zero |
| `Float32.toFloat(n)` | `function(n: Float32) -> Float` | Exact widening of finite values, preserving sign of zero |
| `Float32.parse(s)` | `function(s: String) -> Option[Float32]` | Same lexical form as `Float.parse`, rounded directly to `binary32`; `None` if malformed or rounding to infinity |
| `Float32.toString(n)` | `function(n: Float32) -> String` | Representation per the rules below |
| `Float32.truncate(n)` | `function(n: Float32) -> Option[Integer]` | Truncates toward 0; `None` for NaN, infinity, or out of `Integer` range |

Rationale: Returning `Option` distinguishes conversion failure from arithmetic termination. Rather than providing every direct pairwise conversion across widths, conversions go through `Integer` and, for the full `u64` range, through `Decimal`.

To convert from `Float32` to a narrow integer, combine `truncate` and `fromInteger`. Direct conversion from `Float` to the upper half of `u64` is not provided. `Decimal.fromFloat` passes through decimal representation and is not an exact binary-integer-preserving conversion.

[Provisional] String interpolation ([Lexical structure](01-01-lexical.md)) embeds `String` values as-is, numeric values of each width, `Character`, and `Decimal` using their respective `toString` strings, and `Boolean` as `"true"` or `"false"`.

[Provisional] The representation produced by `Float.toString(x)` is as follows and always returns the same string for the same value:

- NaN is `NaN`, positive infinity is `Infinity`, and negative infinity is `-Infinity`.
- A finite value uses the decimal representation with the fewest significant digits that parses back to the original value via `Float.parse`; on a tie in digit count, the one closest to the original value is chosen.
- If the decimal exponent (`e` when writing significant digits as `d.ddd × 10^e`) satisfies −5 ≤ `e` < 21, write without an exponent with at least one digit after the decimal point (`1.0`, `0.001`, `123.45`). Otherwise write significand, `e`, exponent sign (`+` or `-`), and decimal exponent (`1.0e+21`, `1.5e-7`), with one digit before and at least one digit after the decimal point and no leading zeros in the exponent.
- Negative values and −0 carry a leading `-` (`-0.0`).

Every such representation (except NaN and infinity) is also valid as a floating-point literal.

[Decision] `Float32.toString` uses the shortest decimal representation that parses back to the original `binary32` value. Significant-digit selection, fixed/exponent cutoff, `NaN`/`Infinity`/`-Infinity`, and negative zero follow `Float.toString`, with no suffix. It does not use the shortest representation of the value widened to double precision. String interpolation and `Trait.Show` use the same representation. Rationale: To represent single-precision values identically regardless of display site.

[Provisional] `Decimal.toString(x)` consists of the sign of `x` (`-` only for negative values), the decimal integer part, and — when scale ≥ 1 — a decimal point followed by `scale` digits, with no exponent or `m` suffix. `Decimal.toString(1.50m)` is `"1.50"`, `Decimal.toString(-3m)` is `"-3"`, and `Decimal.toString(0.05m)` is `"0.05"`.

[Provisional] `Integer.parse` and `Float.parse` accept the decimal unsuffixed integer-literal form and floating-point-literal form, respectively, with an optional leading `-`. Suffixes, radix prefixes, `_` separators, leading `+`, and leading/trailing whitespace are rejected. `Float.parse` also accepts decimal integer-literal forms (`42`), and rejects `NaN` and `Infinity`. Representations too small in magnitude that round to 0 (`1e-9999`) are accepted as in floating-point literals and return signed zero (`Float.parse("-1e-9999")` is `Option.Some(-0.0)`).

[Provisional] `Decimal.parse` accepts the `Decimal`-literal form without the `m` suffix (`12`, `1.25`) with an optional leading `-`. As with `Integer.parse`, `_` separators, leading `+`, and leading/trailing whitespace are rejected. As with literals, integer parts starting with `0` other than `0` itself (`"01.5"`, `"007"`, `"-01.5"`) are rejected.
