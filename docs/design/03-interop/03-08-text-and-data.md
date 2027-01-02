# Text and data processing

## Purpose and scope

Specifies the scope, types, and functions of pure modules for text and data processing (`Benitoite.Path`, `Benitoite.Json`, `Benitoite.Regex`, `Benitoite.Csv`, `Benitoite.Time`, `Benitoite.Encoding`, and `Benitoite.Hash`).

Also identifies the crates used to implement each module.

## Background

All modules in this chapter are pure modules that perform no IO and are not included in the prelude. To use them, import them as `import Benitoite.Unofficial.Json` ("Namespace and prelude (first release)" in [Standard library](03-06-stdlib.md)). File reading and writing operations are performed by `File` in [IO modules](03-07-io-modules.md), while the modules in this chapter operate on strings and byte sequences read or written. How the standard library is built is specified in [Library structure](03-01-library-structure.md).

## Specification

The notation `f(a, b)` in function tables shows functions and their parameters. In actual code, ordinary functions taking multiple arguments are called with named arguments using their declared parameter names.

### Scope of each module

In the first release, all modules in this chapter are unofficial modules imported as `import Benitoite.Unofficial.Json` ("Standard modules and unofficial modules (first release)" in [Standard library](03-06-stdlib.md)). This chapter refers to them without `Unofficial` (`Benitoite.Json`).

[Provisional] Each module includes the following capabilities:

| Module | Capabilities | Implementation |
|---|---|---|
| `Benitoite.Path` | Joining paths, splitting into parent directory / file name / extension, normalization (removing `.` and `..`); string operations only, without reading the filesystem | Rust standard library |
| `Benitoite.Json` | Type representing JSON values, parsing from strings, stringifying (compact and pretty-printed) | `serde_json`, `serde_core` |
| `Benitoite.Regex` | Regular expression value type (construction returns `Result` because it can fail), matching, searching, replacing, splitting | `regex` |
| `Benitoite.Csv` | Parsing and formatting CSV | `csv-core` |
| `Benitoite.Time` | Time types, ISO 8601 formatting and parsing, display in UTC and with offsets | `jiff` |
| `Benitoite.Encoding` | Base64 encoding and decoding (between `Bytes` and `String`); hexadecimal conversion uses `Bytes.toHex` and `Bytes.fromHex` ([Standard library](03-06-stdlib.md)) | `base64` |
| `Benitoite.Hash` | SHA-256 | `sha2` |

- [Provisional] `Benitoite.Regex` uses an engine (`regex` crate) whose matching time is linear in input length. In exchange for omitting lookahead, lookbehind, and backreferences, this crate bounds worst-case matching time proportionally to the product of regex size and input length (`regex` crate README). Matching time therefore never explodes on user-supplied regular expressions.
- [Provisional] `Benitoite.Time` does not handle IANA time-zone names (such as `Asia/Tokyo`); time is handled only in UTC and with explicit offsets.
- Conversion to and from character encodings other than UTF-8 is excluded from the first release.

[Provisional] gzip, URL parsing, YAML/TOML/XML, and SQLite are excluded from the first release.

### Common rules

[Provisional] Rules common to all modules in this chapter are as follows:

- Types in this chapter are written qualified by module name (`Json.Value`, `Regex.Pattern`), constructors are also qualified by type name (`Json.Value.Null`), and record fields are accessed via functions in the type's module (`Json.ParseError.line(e)`).
- Failures caused by malformed input are returned as `Result.Error`. The failure value type is either a per-module `ParseError` or `ConversionError` record, or a human-readable reason `String`. Reason wording can vary across language implementation versions.
- String positions include their unit in their names ("String" in [Basic types semantics](../01-spec/01-04-types-basic.md)). Functions in this chapter returning byte offsets include `byte` in their names.
- All functions in this chapter are pure and carry no effects; only functions taking a function argument carry the callback's effect variable.

### Path

[Provisional] `Benitoite.Path` manipulates paths as `String` values using string operations alone. Because it does not read the filesystem, it neither resolves symbolic links nor checks whether a path exists. Separators and root syntax follow the rules of the OS running the language implementation (on Unix, `/`; on Windows, both `\` and `/` are separators and prefixes such as `C:` are part of the root).

| Function | Type | Value |
|---|---|---|
| `Path.join(base, child)` | `function(base: String, child: String) -> String` | Path joining `child` after `base` with a separator; does not duplicate a separator if `base` ends with one; returns `child` if `base` is empty or `child` is absolute |
| `Path.joinAll(parts)` | `function(parts: List[String]) -> String` | Path joining `parts` from front to back with `Path.join`; `""` for an empty list |
| `Path.parent(p)` | `function(p: String) -> Option[String]` | Path with its final component removed; `Option.None` for a root-only path or empty path |
| `Path.fileName(p)` | `function(p: String) -> Option[String]` | Final component; `Option.None` if ending in `..`, `.` alone, root only, or empty |
| `Path.stem(p)` | `function(p: String) -> Option[String]` | `Path.fileName(p)` without the last `.` and what follows; names starting with `.` and containing no other `.` (`.bashrc`) return the whole name |
| `Path.extension(p)` | `function(p: String) -> Option[String]` | Part of `Path.fileName(p)` after the last `.` (excluding `.`); `Option.None` if no extension |
| `Path.withExtension(p, extension)` | `function(p: String, extension: String) -> String` | Path with extension replaced by `extension`; removes extension if `extension` is `""`; returns unchanged if the path has no file name (empty, root, `.`, ending in `..`); runtime error (argument out of domain) if `extension` contains a separator |
| `Path.isAbsolute(p)` | `function(p: String) -> Boolean` | Whether the path is absolute |
| `Path.components(p)` | `function(p: String) -> List[String]` | List of components; absolute paths start with the root (`/` on Unix); `.` components and redundant separators are removed |
| `Path.normalize(p)` | `function(p: String) -> String` | Path with `.` components removed and `..` cancelling the preceding component; uncancelled `..` is kept in relative paths and dropped in absolute paths; returns `"."` if empty |

- Because `Path.normalize` cancels purely syntactically, paths containing symbolic links do not necessarily refer to the same filesystem location. Use `File.canonicalize` ([IO modules](03-07-io-modules.md)) for an absolute path with symbolic links resolved.
- When `child` is empty, `Path.join` appends a separator after `base` (`Path.join(base: "a", child: "")` is `"a/"`; if `base` is empty or already ends with a separator, `base` is returned unchanged).
- To convert a relative path to an absolute path, combine `Process.workingDirectory` ([IO modules](03-07-io-modules.md)) with `Path.join`.

### Json

[Provisional] `Benitoite.Json` represents JSON values with algebraic data type `Json.Value`.

```text
data Value
  Null
  Boolean(Boolean)
  Integer(Integer)
  Float(Float)
  String(String)
  Array(List[Value])
  Object(Map[String, Value])
end data

@extensible
record ParseError
  line: Integer
  column: Integer
  message: String
end record
```

[Decision] `Json.ParseError` is a record annotated with `@extensible`. Using `match` outside the standard library requires an unguarded variable or `_` branch covering future shapes, and `bind` destructuring with a record pattern is rejected. Construction, update, and getter contracts and current fields are unchanged. Compatibility for adding fields is not guaranteed ("Extensible types" in [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md)). Rationale: Applies the rule against assuming only known destructuring shapes to parse-failure types as well.

[Decision] The `Trait.Show` implementation for `Json.ParseError` resides in the `Json` module, which imports `Benitoite.Trait`. `Show.show` returns `ParseError.message` directly without adding line/column numbers or quotes.

- Numbers without a decimal point or exponent that fit in `Integer` become `Json.Value.Integer`; all other numbers become `Json.Value.Float`. Numbers exceeding `Float`'s range are parse errors. Integer vs. floating-point is determined from the original lexical form, so `-0` becomes `Json.Value.Integer(0)` and `-0.0` becomes `Json.Value.Float(-0.0)`. Numbers too small in magnitude that round to 0 are not errors and become signed zero `Json.Value.Float` (`1e-400` is `Json.Value.Float(0.0)`, `-1e-400` is `Json.Value.Float(-0.0)`), matching `Float.parse` ([Basic types semantics](../01-spec/01-04-types-basic.md)).
- Because objects are represented as `Map`, members are ordered by key order. When the input contains duplicate keys, the later member's value is used (matching `Map.fromList`). Any string is accepted as a key, and key names never alter how member values are parsed.
- When an input contains multiple errors, reading from the beginning reports the first error as `Json.ParseError`. Out-of-range numbers inside discarded duplicate-key values are still errors.
- `Json.Value` is an equality type; because it contains `Json.Value.Float`, it is not a key type.
- `line` and `column` are 1-based; `column` is the character position within the line plus 1. Error positions point to the character where the error was detected, except that numbers overflowing `Float` point to the first character of that number, and unexpected EOF errors (unclosed array, object, or string, or missing value) point immediately after the last character of input. Only LF is treated as a line break.

| Function | Type | Value |
|---|---|---|
| `Json.parse(text)` | `function(text: String) -> Result[Json.Value, Json.ParseError]` | Value parsed from `text` as JSON; leading and trailing whitespace allowed |
| `Json.stringify(value)` | `function(value: Json.Value) -> String` | Compact JSON string without whitespace |
| `Json.stringifyPretty(value)` | `function(value: Json.Value) -> String` | JSON string with newlines and 2-space indentation per nesting level |
| `Json.get(value, k)` | `function(value: Json.Value, k: String) -> Option[Json.Value]` | Value of member `k` if `value` is an object; `Option.None` if not an object or `k` is absent |
| `Json.at(value, index)` | `function(value: Json.Value, index: Integer) -> Option[Json.Value]` | Element at 0-based `index` if `value` is an array; `Option.None` if not an array or out of bounds |
| `Json.asString(value)` | `function(value: Json.Value) -> Option[String]` | Contents of `Json.Value.String` |
| `Json.asInteger(value)` | `function(value: Json.Value) -> Option[Integer]` | Contents of `Json.Value.Integer` |
| `Json.asFloat(value)` | `function(value: Json.Value) -> Option[Float]` | Contents of `Json.Value.Float`, or `Json.Value.Integer` converted to `Float` |
| `Json.asBoolean(value)` | `function(value: Json.Value) -> Option[Boolean]` | Contents of `Json.Value.Boolean` |
| `Json.asArray(value)` | `function(value: Json.Value) -> Option[List[Json.Value]]` | Contents of `Json.Value.Array` |
| `Json.asObject(value)` | `function(value: Json.Value) -> Option[Map[String, Json.Value]]` | Contents of `Json.Value.Object` |

- `Json.stringify` and `Json.stringifyPretty` write object members in key order, producing identical strings for identical values. Control characters, `"`, and `\` inside strings are escaped; all other characters are written verbatim.
- `Json.stringify` and `Json.stringifyPretty` always write finite `Float` values with a decimal point (`.`) or exponent (`1.0`, `-0.0`, `1e+300`, etc.) so re-parsing produces the same `Json.Value.Float`.
- JSON cannot represent NaN or infinity; `Json.stringify` and `Json.stringifyPretty` write those `Float` values as `null` rather than returning a failure so stringification works on any value.
- Because input is `String`, invalid UTF-8 never reaches `Json.parse`; invalid UTF-8 in a file causes `File.readText` to fail.

```text
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.Json

function totalAmount(path: String) -> Result[Integer, String] uses File.Read
  bind text <- try File.readText(path) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
  bind parsed <- try Json.parse(text) |> Result.mapError(r: _, f: lambda(error) return Json.ParseError.message(error)) or return
  bind items <- Json.asArray(parsed) |> Option.unwrapOr(o: _, fallback: [])
  return Result.Ok(List.fold(xs: items, initial: 0, f: lambda(acc, value)
    return match Json.get(value: value, k: "amount") with
      case Option.Some(Json.Value.Integer(n)) -> acc + n
      case otherFields -> acc
    end match
  end lambda))
end function
```

### Regex

[Provisional] `Benitoite.Regex` represents compiled regular expressions with opaque type `Regex.Pattern` and a single match with opaque type `Regex.Match`. `Regex.Match` holds the overall match and capture-group positions. Neither type is an equality type.

| Function | Type | Value |
|---|---|---|
| `Regex.compile(source)` | `function(source: String) -> Result[Regex.Pattern, String]` | Regular expression compiled from `source`, or `Result.Error` with a reason string on syntax error |
| `Regex.isMatch(pattern, text)` | `function(pattern: Regex.Pattern, text: String) -> Boolean` | Whether any part of `text` matches |
| `Regex.find(pattern, text)` | `function(pattern: Regex.Pattern, text: String) -> Option[Regex.Match]` | Leftmost match |
| `Regex.findAll(pattern, text)` | `function(pattern: Regex.Pattern, text: String) -> List[Regex.Match]` | List of non-overlapping matches from left to right |
| `Regex.matchText(m)` | `function(m: Regex.Match) -> String` | Matched substring |
| `Regex.matchByteStart(m)` | `function(m: Regex.Match) -> Integer` | Starting byte offset of matched substring |
| `Regex.matchByteEnd(m)` | `function(m: Regex.Match) -> Integer` | Ending byte offset of matched substring |
| `Regex.group(m, index)` | `function(m: Regex.Match, index: Integer) -> Option[String]` | Substring matched by capture group `index` (0 is the entire match); `Option.None` if the group does not exist or did not participate |
| `Regex.namedGroup(m, name)` | `function(m: Regex.Match, name: String) -> Option[String]` | Substring matched by named capture group `name` (`(?P<name>…)`) |
| `Regex.replaceFirst(pattern, text, replacement)` | `function(pattern: Regex.Pattern, text: String, replacement: String) -> String` | String with the first match replaced by `replacement` |
| `Regex.replaceAll(pattern, text, replacement)` | `function(pattern: Regex.Pattern, text: String, replacement: String) -> String` | String with all matches replaced by `replacement` |
| `Regex.replaceAllWith(pattern, text, f)` | `function[effect E](pattern: Regex.Pattern, text: String, f: function(matched: Regex.Match) -> String uses E) -> String uses E` | String with each match replaced by the result of passing it to `f` |
| `Regex.split(pattern, text)` | `function(pattern: Regex.Pattern, text: String) -> List[String]` | List of pieces split around matches |

- `Regex.matchByteStart` and `Regex.matchByteEnd` are byte offsets in the matched string ([Basic types semantics](../01-spec/01-04-types-basic.md)); the matched slice is the half-open interval `[matchByteStart, matchByteEnd)`, passable directly to `String.byteSlice`.
- Regular expression syntax is that of the `regex` crate: lookahead, lookbehind, and backreferences cannot be written, and flags such as case-insensitive matching are specified inline (`(?i)`).
- Worst-case matching time is proportional to input length times pattern size for single-match operations (`Regex.isMatch`, `Regex.find`, `Regex.replaceFirst`), and proportional to input length squared times pattern size for find-all operations (`Regex.findAll`, `Regex.replaceAll`, `Regex.replaceAllWith`, `Regex.split`), because each per-match search can scan to the end of the input (source: "Iterating over matches" in `regex` crate 1.13.1 docs). The language implementation imposes no limits on input length or match time; running find-all operations with both untrusted input and untrusted patterns can take quadratic time.
- `replacement` in `Regex.replaceFirst` and `Regex.replaceAll` is treated literally without expanding group references such as `$1`. Because `$` introduces string interpolation in Benitoite string literals, introducing reference syntax would cause writing mistakes; use `Regex.replaceAllWith` and `Regex.group` when replacing with capture groups.
- `Regex.findAll`, `Regex.replaceAll`, `Regex.replaceAllWith`, and `Regex.split` iterate via tail calls in standard library source. Each single search is performed by a private built-in function taking the full input and starting byte offset: `findAt` returns one `Match` with capture groups, and `spanAt` returns only the match range. Because the input is not sliced, surrounding context such as `\b` and `^` is preserved. An empty match at the exact ending offset of the previous match is discarded and search resumes from the next character boundary; at end of input, search stops with no match. All other public functions are implemented as built-in functions. Private built-in function `Regex.maxStringBytes` returns the language implementation's string size limit in bytes.
- Repeated matching checks interrupt requests and cancellation at calls between matches and switches tasks when the budget runs out, so Ctrl-C and `Task.withTimeout` cancellation take effect between matches ("Task switching" in [Virtual machine](../02-impl/02-08-vm.md)). Neither interruption nor cancellation is checked mid-search, and worst-case matching time is unchanged. Rationale: Moving iteration into source calls avoids task switching inside built-in functions while reusing existing switching rules.
- `Regex.replaceAllWith` passes each match to `f` from left to right as it is found ("Common rules for functions taking functions" in [Standard library](03-06-stdlib.md)). Replacement output joins slices between matches and replacement strings with `String.join` in chunks of 4,096 pieces, then joins the chunks once at the end; `Regex.replaceAll` uses the same assembly. Joining copies each piece's bytes twice, and slicing copies each input piece once, avoiding quadratic assembly time in the number of matches.
- If the result list of `Regex.findAll` or `Regex.split` exceeds 2^24 elements, `List.append` halts with resource exhaustion during assembly, reporting function name `List.append`. Cumulative replacement byte count is updated as each piece is appended, attempting to join once it exceeds 2^30 bytes, obtaining that limit from `Regex.maxStringBytes`. Rationale: Prevents divergence between the language implementation's constant and the standard library's check value. A chunk or final `String.join` halts with resource exhaustion, reporting function name `String.join`. In `Regex.replaceAllWith`, `f` is invoked on matches preceding the halt. Each `findAt` call creates only one `Match`, never allocating capture groups for all matches at once ("Single-operation value size limits" in [Runtime](../02-impl/02-09-runtime.md)).
- Error messages returned by `Regex.compile` are at most 4 KiB (4,096 bytes). Longer messages drop the full pattern and caret position, keeping the `regex parse error:` line, a `(pattern omitted; error message truncated)` line, and the final line (error kind) of the original message; if still too long, the final line is truncated on a character boundary to fit within 4 KiB. Shorter messages are unchanged. Rationale: Bounds diagnostic value size without adding a new limit on regex length itself. Temporary display strings constructed by the external crate before truncation are not bounded by this limit.
- Because regular expressions contain many backslashes, writing them as raw strings (`r"\d+"`; [Lexical structure](../01-spec/01-01-lexical.md)) is recommended.
- [Decision] Direct calls to `Regex.compile` perform additional checking on `source` when obtainable as a constant expression: malformed syntax reports `E0457`, and compile resource limits from the same `RegexBuilder` as runtime report `E0458`. `import` aliases are included. Dynamic arguments, local function values, holes, partial applications, higher-order calls, and pipes are checked at runtime. Additional checks exceeding extraction or construction budgets are likewise left to runtime ("Post-body checks" in [Type checker](../02-impl/02-05-typechecker.md)). Even after acceptance, `Result` and runtime checking are retained. To produce a failure value in examples, pass a normal function's `String` parameter to `Regex.compile(source)` and pass an invalid string to that function. No exceptions are made for tests or `match`.

```text
import Benitoite.Unofficial.Regex

function extractDates(text: String) -> Result[List[String], String]
  bind pattern <- try Regex.compile(r"\d{4}-\d{2}-\d{2}") or return
  return Result.Ok(Regex.findAll(pattern: pattern, text: text) |> List.map(xs: _, f: lambda(value) return Regex.matchText(value)))
end function
```

### Json.Codec

[Decision] `Benitoite.Unofficial.Json.Codec` provides pure conversions returning ordinary `Result`. `PathPart` has `Field(String)`, `Index(Integer)`, and `Key(String)`, and `ConversionError` is a public record with `path: List[PathPart]`, `expected: String`, `found: String`, and `reason: String`, annotated with `@extensible`. `Trait.Show` displays the outer-to-inner path together with `expected` and `found`, without automatically displaying `reason` or the full input value. Rationale: Lets callers inspect the location and kind of conversion failure without duplicating input contents.

Basic-type functions `encodeString/decodeString`, `encodeBoolean/decodeBoolean`, `encodeInteger/decodeInteger`, and `encodeFloat/decodeFloat` convert only the matching `Json.Value` constructors. No implicit conversion between `Integer` and `Float` is performed, and both encoding and decoding `Float` reject NaN and infinity.

| Function | Arguments and conversion |
|---|---|
| `encodeList[T]` / `decodeList[T]` | Takes `value` and pure `encode`/`decode`, processing in index order; prepends `Index` on the first failure |
| `encodeMap[T]` / `decodeMap[T]` | Processes a `String`-keyed `Map` in key order; prepends `Key` on the first failure |
| `encodeOption[T]` / `decodeOption[T]` | `None` maps to `Null` and `Some` converts the element; decoding maps `Null` to `None` |
| `decodeObject` | Extracts an `Object`; a kind mismatch returns `Error` with an empty path |
| `decodeField[T]` | Takes `members`, `key`, `decode`, and zero-parameter `decodeMissing`, calling only one based on key presence; prepends JSON key `Field` on failure |
| `missing[T]` | Returns `Error` for a missing required field; the caller attaches the field path |
| `rejectExtra` | Called after converting all fields; rejects the first key absent from `keys` in key order, using `Key` in the path and quoting/escaping the input key for display |
| `kind`, `error`, `prepend` | Returns a kind name without input contents, constructs a relative-path error, and prepends an outer path segment |

Functions passed to containers have contract name `value` and return `Result[..., ConversionError]`. Container conversions also return `Result` and stop converting remaining elements after the first failure. Missing fields and `Null` are configured separately; auto-generated `Option` fields treat both as `None`.

[Decision] The external derivation tool ([Generated-region management](../../../tools/derive/README.md)) generates ordinary functions of the form `encodePerson(value: Person) -> Result[Json.Value, Codec.ConversionError]` and `decodePerson(value: Json.Value) -> Result[Person, Codec.ConversionError]` for non-cyclic records without type parameters. They are placed in the same module as the type with matching visibility. Records in another module require specifying a target that has public generated functions.

Supported fields are combinations of the four basic types, records, `List`, `String`-keyed `Map`, and `Option` without loss of distinction. Automatic conversion is rejected for nested `Option` and for `Option` whose element type accepts `Null` as success. Unsupported types require a custom conversion for the entire field. `json.keys` renames JSON keys and rejects duplicate target keys.

Record fields are converted in declaration order, prepending JSON key `Field` on failure. Missing required fields, `Null`, and kind mismatches are rejected with no implicit defaults. After all fields succeed, extra keys are rejected in key order. Custom `encode`/`decode` are specified as a pair of pure monomorphic single-parameter functions, optionally with zero-parameter `decodeMissing` to customize missing-field handling. Ordinary type checking runs after generation as well. Failures returned by custom decoders carry relative paths, to which callers prepend `Field`.

[Decision] Records with outer field refinements, whole-record predicates, and refined aliases of records (such as `Window = refinement(s: Span) where Span.high(s) - Span.low(s) <= 10`) can also be JSON conversion targets. Generated modules import `Benitoite.Unofficial.Refinement`. Generated `decode` first converts all fields into an unrefined private `Raw` record and rejects extra keys. Only after all conversions succeed does it check fields in declaration order with `Refinement.check`, using already-checked preceding fields in dependent field conditions. Next it constructs the base record, checks any whole-record predicate, and—for a refined-alias target—checks the alias refinement last. No refinement check is skipped. Generated bodies for targets without refinements are unchanged.

Field check failures produce `ConversionError` with path `Field(<JSON key>)`, while whole-record and alias check failures use an empty path. `expected` is `Refinement.CheckError.expected`, `found` is the original JSON kind name, and `reason` is `"refinement not satisfied"`. For dependent fields, `expected` names preceding fields read by the predicate using the local names in generated `decode`. A local is always named after its field, so `high: refinement(h: Integer) where low <= h` reports `refinement(h: Integer) where low <= h`, also when fields are named like the generator's locals. The generator chooses its own lowercase names instead (the saved parameter, the Raw result and value, the `match` pattern variables, the check results, and the locals of the record-wide and alias checks): when such a name would equal a field name, the parameter `value`, or another generator name, `Self` is appended until it no longer clashes. The failure helper function is renamed the same way when it would equal a field name, a declaration of the source file, or another generated declaration. A field named `value` has the same name as the public parameter, so the generated body first binds the parameter to a generator name, reads the original JSON only through it, and binds the field with `shadow value`. A refinement binder is renamed by appending `Self` only when it equals the parameter `value` while the parameter is still visible. Ordinary conversion errors (including extra keys) are returned before refinement checks. Supported refinement predicates for derivation are boolean connectives and comparisons over self, preceding fields, record projections, `Integer`/`Boolean`/`String`/`Unit` constants, linear `Integer` arithmetic, and standard length/size measures. Unsupported terms and predicates (including floating-point classifications), refinements inside container elements or function types, and alias constraints are rejected with `derive.unsupported_refinement`. Rationale: Because refined values can only be constructed through refinement checks, reading all fields into an unrefined `Raw` record first establishes a clear ordering between ordinary conversion errors and refinement failures.

[Decision] For values of supported types, `decode(encode(x)) = Ok(x)` is the acceptance condition whenever custom conversions also satisfy round-tripping. Preserving arbitrary JSON lexical formatting, detecting duplicate keys, or preserving number representation across parse/stringify is not guaranteed. `ParseError` and `ConversionError` are distinct, and callers explicitly compose string parsing with value decoding. `Codec` does not require `Fail`; callers wanting typed failures invoke `Failure.fromResult` at use sites.

### Property generators for records

[Decision] The external derivation tool ("Property generation contracts" in [Generated-region management](../../../tools/derive/README.md#property-generation-contracts)) generates ordinary functions as generators for records with value type parameters and for self-recursive and mutually recursive records within the same module. Recursive edges are restricted to those passing type parameters in the same order and cover recursion through `List`, `Option`, and `String`-keyed `Map`. The non-cyclic monomorphic scope of JSON conversion is unchanged. Arbitrary `data`, higher-kinded types, recursion through functions or resources, cross-module cycles, and non-regular recursion changing type-argument shapes are excluded from automatic generation (without forbidding ordinary declarations or handwritten functions).

Generators take ordinary parameters for `Gen` of each used type parameter in declaration order, named `element`, `element2`, `element3`, ..., skipping unused phantom indices—for example, `genBox[T](element: Property.Gen[T]) -> Property.Gen[Box[T]]`. Phantom type arguments can be specified via a type annotation on the receiving `bind`. `equality`, needed only by shrinkers, is not required on generators. Rationale: Constructing values and comparing them are separate contracts, allowing non-comparable types to be generated.

[Decision] From resolved type trees in declaration inventory version 5, declaration identities, type-argument-annotated edges, and strongly connected components are computed once. Counting each record in a component as 1 node, summing minima of required record fields, and treating `None` and empty `List`/`Map` as 0 children, the minimal finite-base size is computed as a fixpoint. A refined `List` field with lower length bound `m` has minimal size `m` times the element's minimal size (0 if `m = 0`, even when elements have no finite base). An empty length interval reports `derive.empty_refinement`, and a non-simple-interval length refinement reports `derive.unsupported_refinement` when checking any target reaching that field. Cycles consisting solely of required fields are rejected before generation as having no finite base.

Each recursive component receives budget equal to its minimal size plus `max(size, 0)`. Internal helpers take budget and RNG state and return the value, actual nodes consumed, and next RNG state. After reserving minimal sizes for subsequent required fields/elements, children are generated and actual consumption (not the entire passed budget) is subtracted. `Option.Some` is chosen only when the child's minimal size fits, and `List`/`Map` lengths stay within remaining budget. Distinct recursive components use independent budgets, and non-recursive containers retain existing `size` semantics. Constructing child generators is deferred into `Gen.run` so creating a generator never recurses infinitely. RNG state threads in field and element order, generating `Map` keys before values. This budget bounds recursive node counts and does not guarantee string capacity or termination inside custom generators.

[Decision] Shrinkers accept `Shrinker` parameters for used type parameters in declaration order, omitting phantoms. `equality` required for shrinking standard `List`, `Option`, and `String`-keyed `Map` is propagated to outer signatures, without requiring it for type parameters used only in direct value fields. Recursive factories defer assembly until `candidates` is requested. After emitting recursive container deletions in field order, one field at a time is shrunk in declaration order; deletion order inside containers and leaf shrinking order follow standard `Property` rules. Required record fields shrink in place without adding rules replacing a parent with a same-typed child.

Standard generation rules emit neither self-candidates nor candidates increasing recursive node count, preserving existing leaf order at equal node count. Termination or cycling of custom shrinkers is not guaranteed, while `Property.check`'s `maxShrinks`, `maxShrinkWork`, and `limitReached` are preserved. For direct fields not requiring `equality` on type parameters, the passed `Shrinker` itself bears the contract of excluding self-candidates. Rationale: Preserves public signatures accepting ordinary shrinkers even for non-comparable types.

[Decision] `Show` and `Order` are also generated for records with value type parameters and regular self-recursive or mutually recursive records in the same module. Planned implementation headers are registered first, propagating field dictionary requirements to type-parameter constraints until a fixpoint. Phantoms incur no unnecessary constraints, and `Order` does not imply `equality`. `Show` uses type/field names in declaration order, `Order` uses lexicographic field order, and recursive fields use ordinary functions and `implement` without introducing new recursive dictionary core values. Display sizes or stack limits on deeply nested finite values and termination of custom dictionaries are not guaranteed.

### Csv

[Provisional] `Benitoite.Csv` reads and writes RFC 4180 CSV. Differences from RFC 4180 (accepted inputs and written line endings) are specified in the bullet points below. All values are treated as `String`; conversion to numbers uses `Integer.parse` and the like.

```text
@extensible
record ParseError
  line: Integer
  message: String
end record
```

[Decision] `Csv.ParseError` is also annotated with `@extensible`. External matching/binding requirements, construction/update/getter contracts, and guarantees on adding fields are identical to `Json.ParseError`.

[Decision] The `Trait.Show` implementation for `Csv.ParseError` resides in the `Csv` module, which imports `Benitoite.Trait`. `Show.show` returns `ParseError.message` directly without adding line numbers or quotes.

| Function | Type | Value |
|---|---|---|
| `Csv.parse(text)` | `function(text: String) -> Result[List[List[String]], Csv.ParseError]` | List of rows, each a list of fields |
| `Csv.parseWith(text, delimiter)` | `function(text: String, delimiter: Character) -> Result[List[List[String]], Csv.ParseError]` | `Csv.parse` using `delimiter` (such as `'\t'`) as separator |
| `Csv.parseWithHeader(text)` | `function(text: String) -> Result[List[Map[String, String]], Csv.ParseError]` | Treats the first row as headers and returns a list of maps from header name to field for remaining rows |
| `Csv.format(rows)` | `function(rows: List[List[String]]) -> String` | Formats `rows` as a CSV string |
| `Csv.formatWith(rows, delimiter)` | `function(rows: List[List[String]], delimiter: Character) -> String` | `Csv.format` using `delimiter` as separator |

- LF, CR LF, and bare CR line endings are all accepted. One leading BOM (U+FEFF) at the start of input is skipped. A trailing newline after the last row may be present or omitted. Newlines inside quoted fields and `""` (a single quote) are accepted.
- Parsing also accepts the following non-RFC 4180 inputs without error: quotes inside an unquoted field are read literally (`a"b` yields `a"b`), and characters other than delimiter, line ending, or quote following a closing quote are appended to the field (with subsequent quotes also read literally: `"abc"x` yields `abcx`, `"a"b"c` yields `ab"c`). The only quote error is an unclosed quote. Rationale: Matches the parsing behavior of the `csv-core` (0.1.13) crate used in the implementation (`csv_core::Reader` state transitions in `transition_nfa`, `src/reader.rs` of `csv-core` 0.1.13).
- An unclosed quote is a parse error. `line` is the 1-based line number where the erroneous record started; when a record spans multiple lines due to quoted newlines, `line` points to the starting line of the record containing the opening quote. Likewise, in `Csv.parseWithHeader`, when a multi-line record's field count differs from the header count, `line` points to the record's starting line.
- `Csv.parseWithHeader` treats duplicate header names and rows whose field count differs from the header as parse errors. In `Csv.parse`, field counts may vary between rows.
- `Csv.format` quotes fields containing the delimiter, quotes, CR, or LF. Line endings are LF (RFC 4180 uses CR LF, but consistency with script-processed files takes precedence). A row with a single empty field (`[""]`) is quoted as `""` (because `Csv.parse` skips blank lines, writing a blank line would drop the row on re-parsing). A row with zero fields (`[]`) is written as a blank line. If the first field of the first row starts with BOM, it is quoted so the BOM is not skipped on re-parsing.
- Passing a quote (`"`), CR, or LF as `delimiter` is a runtime error (argument out of domain; [Evaluation semantics](../01-spec/01-08-evaluation.md)).
- `delimiter` for `Csv.parseWith` and `Csv.formatWith` is restricted to ASCII characters; passing a non-ASCII character is a runtime error (argument out of domain). Rationale: Ensures output written by `Csv.formatWith` can be parsed back with the same delimiter by `Csv.parseWith`.

### Time

[Provisional] `Benitoite.Time` represents instants with `Time.Instant` and calendar dates/times with `Time.DateTime`. IANA time-zone names are not handled; offsets from UTC are specified in minutes. Current time and the local environment's offset are obtained from `Clock` ([IO modules](03-07-io-modules.md)).

```text
record Instant
  unixNanoseconds: Integer
end record

record DateTime
  year: Integer
  month: Integer
  day: Integer
  hour: Integer
  minute: Integer
  second: Integer
  nanosecond: Integer
  offsetMinutes: Integer
end record
```

- `Time.Instant` represents elapsed nanoseconds since 1970-01-01T00:00:00Z. Because it fits in `Integer`, representable times span roughly from year 1677 to 2262. Because all fields are `Integer`, `Time.Instant` and `Time.DateTime` are key types and can be used as `Map` keys.
- Compare instants by comparing `Time.Instant.unixNanoseconds(t)`.
- Leap seconds are not handled.

| Function | Type | Value |
|---|---|---|
| `Time.fromUnixSeconds(seconds)` | `function(seconds: Integer) -> Time.Instant` | Instant `seconds` seconds after 1970-01-01T00:00:00Z |
| `Time.fromUnixMilliseconds(milliseconds)` | `function(milliseconds: Integer) -> Time.Instant` | Instant `milliseconds` milliseconds after 1970-01-01T00:00:00Z |
| `Time.toUnixSeconds(t)` | `function(t: Time.Instant) -> Integer` | Elapsed seconds (floored toward negative infinity) |
| `Time.toUnixMilliseconds(t)` | `function(t: Time.Instant) -> Integer` | Elapsed milliseconds (floored toward negative infinity) |
| `Time.addMilliseconds(t, milliseconds)` | `function(t: Time.Instant, milliseconds: Integer) -> Time.Instant` | Instant `milliseconds` milliseconds after `t` |
| `Time.differenceMilliseconds(a, b)` | `function(a: Time.Instant, b: Time.Instant) -> Integer` | Elapsed milliseconds from `b` to `a` (`a - b`, floored toward negative infinity) |
| `Time.toDateTime(t, offsetMinutes)` | `function(t: Time.Instant, offsetMinutes: Integer) -> Time.DateTime` | Date and time of `t` at UTC offset `offsetMinutes` minutes |
| `Time.fromDateTime(dt)` | `function(dt: Time.DateTime) -> Result[Time.Instant, String]` | Instant represented by `dt`; non-existent dates (such as Feb 30) or out-of-range values return `Result.Error`, except out-of-range `offsetMinutes` is a runtime error (bullet below) |
| `Time.formatISO8601(t, offsetMinutes)` | `function(t: Time.Instant, offsetMinutes: Integer) -> String` | ISO 8601 string (`2026-09-28T12:34:56.789+09:00`); uses trailing `Z` when offset is 0; writes only needed fractional-second digits if non-zero |
| `Time.parseISO8601(text)` | `function(text: String) -> Result[Time.Instant, String]` | Instant represented by an ISO 8601 string; requires an offset (`+09:00`, etc.) or `Z`; accepted forms are detailed below |
| `Time.format(t, offsetMinutes, pattern)` | `function(t: Time.Instant, offsetMinutes: Integer, pattern: String) -> Result[String, String]` | String formatted per `pattern`; returns `Result.Error` if `pattern` contains an unknown specifier |

- When arithmetic such as `Time.addMilliseconds` exceeds the range of `Time.Instant`, it is a runtime error (same handling as `Integer` overflow; [Basic types semantics](../01-spec/01-04-types-basic.md)).
- `offsetMinutes` must be between -1439 and 1439 inclusive; passing a value outside this range is a runtime error. The same applies to `offsetMinutes` of `Time.DateTime` passed to `Time.fromDateTime`.
- `Time.parseISO8601` accepts the forms accepted by `jiff`'s `Timestamp` parser used in the implementation: in addition to the table example (`2026-09-28T12:34:56.789+09:00`), omitted minutes/seconds, basic format without separators, offsets with seconds (up to ±25:59:59), and annotations such as `[Asia/Tokyo]` (skipped without resolving time-zone names). Second `60` is parsed as `59`. Parsed times outside `Time.Instant`'s range return `Result.Error`.
- [Decision] `pattern` in `Time.format` uses strftime-style specifiers and accepts only the specifiers in the following table; patterns containing any unlisted specifier return `Result.Error`. Characters not starting with `%` are written verbatim.

  | Specifier | Output |
  |---|---|
  | `%Y` | Year, zero-padded to 4 digits (`0042`); negative years prefixed with `-` |
  | `%m`, `%d` | Month and day (2 digits, `01`–) |
  | `%H`, `%I` | Hour (`%H` 24-hour `00`–`23`, `%I` 12-hour `01`–`12`) |
  | `%p` | AM or PM (`AM`, `PM`) |
  | `%M`, `%S` | Minute and second (2 digits) |
  | `%f` | Fractional-second nanoseconds (9 digits) |
  | `%j` | Day of year (3 digits, `001`–`366`) |
  | `%a`, `%A` | English weekday name (`%a` is `Mon`, `%A` is `Monday`) |
  | `%b`, `%B` | English month name (`%b` is `Jan`, `%B` is `January`) |
  | `%z`, `%:z` | Offset (`%z` is `+0900`, `%:z` is `+09:00`) |
  | `%%` | `%` |

  Weekday and month names do not depend on locale settings. Implementations may use `jiff`'s formatting facility, validating `pattern` against the table before passing it.

### Encoding

[Provisional] `Benitoite.Encoding` converts between byte sequences and Base64 strings. Hexadecimal conversion uses `Bytes.toHex` and `Bytes.fromHex` ("Bytes and ByteOrder (first release)" in [Standard library](03-06-stdlib.md)) and is not placed in this chapter's modules. String-to-bytes conversion uses `String.toUTF8` and `String.fromUTF8`.

| Function | Type | Value |
|---|---|---|
| `Encoding.base64Encode(b)` | `function(b: Bytes) -> String` | Standard-alphabet (RFC 4648 Section 4) Base64 string with `=` padding |
| `Encoding.base64Decode(text)` | `function(text: String) -> Result[Bytes, String]` | Byte sequence decoded from standard-alphabet Base64; requires `=` padding; returns `Result.Error` on whitespace, newlines, or invalid input |
| `Encoding.base64UrlEncode(b)` | `function(b: Bytes) -> String` | URL- and filename-safe alphabet (RFC 4648 Section 5) Base64 string without padding |
| `Encoding.base64UrlDecode(text)` | `function(text: String) -> Result[Bytes, String]` | Byte sequence decoded from unpadded URL-safe Base64 |

### Hash

[Provisional] `Benitoite.Hash` computes SHA-256 hash values.

| Function | Type | Value |
|---|---|---|
| `Hash.sha256(b)` | `function(b: Bytes) -> Bytes` | SHA-256 hash value of `b` (32 bytes) |

Because `Hash.sha256` takes `Bytes`, hashing a file reads the entire file into one value and therefore cannot be used on files exceeding 1 GiB ("Single-operation value size limits" in [Runtime](../02-impl/02-09-runtime.md)). The first release provides no incremental hashing functions.

```text
import Benitoite.Unofficial.Hash

function fingerprint(text: String) -> String
  return Hash.sha256(String.toUTF8(text)) |> Bytes.toHex(_)
end function
```
