# Error handling

## Purpose and scope

This chapter specifies how failures are represented (`Result` and `Option`), the handling of exceptions and runtime errors, the `try` syntax for returning `Result.Error` and `Option.None` to the caller, the termination action on failure, the kinds of IO and network failures, and how errors from libraries wrapped by the standard library are mapped. It also specifies external function failures added as experimental after the first release.

## Background

The types and constructors of `Option` and `Result` are specified in [Algebraic data types and pattern matching](01-05-data-types.md), and prelude functions combining them in [Standard library](../03-interop/03-06-stdlib.md). IO failures and `IOError` are specified in [Effects](01-07-effects.md), and the stopping procedure for runtime errors in [Evaluation semantics](01-08-evaluation.md).

## Specification

### Representing failures

[Provisional] Failures are divided into three categories:

| Failure | Representation | Examples |
|---|---|---|
| Absence of a value | `Option.None` of `Option[T]` | First element of an empty list |
| Recoverable failure | `Result.Error` of `Result[T, E]` | Unreadable file (`Result[String, IOError]`) |
| Script bug or situation the language implementation cannot handle | Runtime error | Integer overflow, division by zero ([Basic types semantics](01-04-types-basic.md)) |

Failures that the caller should be able to handle differently depending on the failure are represented with `Option` or `Result`; prelude functions follow this division. Fallible IO and network functions return `Result`, whereas integer overflow and division by zero are runtime errors.

### Exceptions

[Decision] Mechanisms for throwing and catching exceptions (such as `throw` and `try { ... } catch`) are not provided. Runtime errors cannot be caught and halt the program via "Stopping on runtime errors" in [Evaluation semantics](01-08-evaluation.md).

Using user-defined effects and handlers ([Effects](01-07-effects.md)), one can abort a computation at the operation call site and handle the failure in the handler (the `Abort` example in [Type system](01-06-type-system.md)). Such operations appear as effects in the function's type and are type errors if unhandled; they cannot catch runtime errors.

Whether a function can cause recoverable failure is visible in its return type or its `Failure.Fail[E]` effect. [Decision] Whether a function can cause a runtime error does not appear in its type or effects; runtime errors terminate the process abnormally, and value-returning arithmetic variants are not provided.

### Typed failures and Result conversion

[Decision] Explicitly importing `Benitoite.Unofficial.Failure` makes the following functions available. Neither `Show` nor equality constraints are required on the error type `E`.

| Function | Type and behavior |
|---|---|
| `Failure.fromResult(result)` | `function[T, E](result: Result[T, E]) -> T uses Failure.Fail[E]`. Evaluates its argument once; returns the `Ok` value or passes the `Error` value to `raise` |
| `Failure.toResult(body)` | `function[T, E, effect Rest](body: function() -> T uses Failure.Fail[E], Rest) -> Result[T, E] uses Rest`. Calls `body` once inside a handler, returning `Ok` on success or `Error` on a caught failure |

[Decision] `Rest` in `toResult` carries the `NoFail` condition determined from its signature ([Type system](01-06-type-system.md#typed-failures-and-row-conditions)). Other effects and latent effects inside the returned value's type are not removed. When the error type cannot be determined, annotate the result binding or `body`'s function type; explicit type arguments cannot be written on function calls.

[Decision] The continuation after a failure is not executed. Putting an entire `List.map` inside `toResult`'s `body` aborts the `map` on the first failure and returns `Error` for the whole list; operations already performed are not rolled back. `return` and error-returning `try` inside `body` exit the innermost enclosing function or lambda as usual. Even if `body` returns a `Result`, returning normally wraps it in `Ok`.

[Decision] `toResult` does not catch `die`, `Process.Exit`, runtime errors, resource exhaustion, interrupts, cancellation, or external traps. `with` release and release failures during abort follow [Resource management](01-10-resources.md). Unhandled `Fail` cannot remain in a `lazy` body and is rejected by purity checking; using `toResult` inside the body to return a `Result` is allowed and saves that `Result` as the delayed value.

### `try` syntax for returning `Result.Error` and `Option.None` to the caller

[Decision] Prefix `try` is provided as syntax for returning `Result.Error` or `Option.None` directly to the caller. `try e or return` makes the same action explicit and has the same typing rules, exit target, and evaluation as bare `try e`. `or return` takes no value.

The meaning of bare `try e` remains fixed as returning failure to the caller and is never switched to termination based on the enclosing function's return type or position. In new idiomatic examples, reusable functions, libraries, and callbacks default to `or return`, while terminating entry points default to `or die`; entry points whose `main` returns `Result.Error` by contract or disallows `Process.Exit` also use `or return`.

The rules for `try e` and `try e or return` are as follows:

- The type of `e` in `try e` must be `Result[T, E]` or `Option[T]`, and must be determined to be one of the two by the time checking of the enclosing function body finishes; otherwise it is an error suggesting a type annotation.
- `try e` inside a lambda without a return-type annotation constrains the lambda's return type to `Result[U, E]` if `e` has type `Result[T, E]`, or `Option[U]` if `e` has type `Option[T]` (`U` a fresh type variable).
- If `e` evaluates to `Result.Ok(v)` or `Option.Some(v)`, the value of `try e` is `v`.
- If `e` evaluates to `Result.Error(x)`, `try e` exits the innermost enclosing function or lambda call returning `Result.Error(x)`; if `Option.None`, it likewise returns `Option.None`. Exiting the function behaves the same as `return` ("`return`" in [Syntax](01-02-syntax.md)).
- `try` on `Result` is allowed only when the innermost enclosing function or lambda has return type `Result[U, E]` with `E` equal to the error type of `e`. `try` on `Option` is allowed only when the return type is `Option[U]`.
- Different `Result.Error` types (such as `IOError` and `String`) are not converted automatically; convert with `Result.mapError` before using `try`. Diagnostics for this error suggest `Result.mapError`.
- `Result` and `Option` are not converted automatically either; convert `Option` to `Result` with `Option.okOr` and `Result` to `Option` with `Result.ok`. Diagnostics suggest these two functions.
- `try` cannot appear inside a `lazy` block except inside the body of an inner `lambda ... end lambda`; the callee and arguments of a placeholder-containing call inside `lazy` do not qualify for this exception ("Placeholders for partial application" in [Syntax](01-02-syntax.md)), because a `lazy` block is evaluated at a different time from the function that created it ("Explicit laziness (first release)" in [Evaluation semantics](01-08-evaluation.md)).

```text
import Benitoite.Unofficial.IO.File

function loadConfig(path: String) -> Result[Config, String] uses File.Read
  bind text <- try File.readText(path) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
  bind config <- try parseConfig(text) or return
  return Result.Ok(config)
end function
```

Syntax and precedence are as follows:

- `try` appears at the front of an expression and applies to the entire expression to its right (including pipes), binding looser than all operators. `try x |> f(b: a) or return` is `try f(a: x, b: a) or return`. Regardless of whether an action is written, `try f(x) + 1 or return` is `try (f(x) + 1) or return`. To add 1 to the result of `f(x)`, parenthesize with an explicit action as `(try f(x) or return) + 1`, or bind with `bind` first.
- `try` inside a function argument applies to that argument expression (`g(try f(x) or return)`). An explicit form's operand ends before `or return` at the same depth, and continuing with an outer operator requires parentheses `(try f(x) or return) + 1`. Line-break and action boundaries follow the `try` section of [Syntax](01-02-syntax.md).
- Writing `{` immediately after `try` is an error ("Returning `Result.Error` and `Option.None` to the caller (first release)" in [Syntax](01-02-syntax.md)), so that writing `try { ... } catch` produces a diagnostic explaining that exceptions do not exist.
- Postfix `?` is not provided; writing `e?` produces a diagnostic suggesting `try e or return`.

`try` is added to [Lexical structure](01-01-lexical.md) and [Syntax](01-02-syntax.md), and its semantics are specified as desugaring rules in [Core calculus and desugaring](01-12-core-calculus.md).

### Termination action on failure

[Decision] `try e or die` and `try e or die(message)` evaluate the input once and yield `v` for `Result.Ok(v)` or `Option.Some(v)`. On failure, they evaluate the optional explanation, display the cause, and invoke `Process.exit[T](1)` in order. The enclosing function or lambda may have any return type and is not constrained to `Result`/`Option`; `T` is the success type.

- The input must be standard `Result` or `Option` (E0440). The error type `E` of `Result` requires standard `Trait.Show`; a missing implementation is E0705 and a missing type-parameter constraint is E0706, with diagnostics suggesting implementing `Show` or converting with `Result.mapError`. `Option` does not require `Show`. Bare `try` and `or return` continue not to require `Show`.
- The action carries the `Process.Exit` effect (`uses IO.All` also includes this effect). Writing `uses Process.Exit` requires `import Benitoite.Unofficial.IO.Process`. Internal standard references do not add `Process` or `Trait` to user namespaces and are not shadowed by local `exit` or `show`. E0501 triggered by `die` guides toward `uses` and the needed `import`.
- The explanation must be a pure `String` expression: type mismatch is E0401, effects are E0511, direct `return`/`try` is E0218, and `resume` resuming an outer continuation is E0509; `return` inside an inner lambda follows ordinary rules. On success, neither the explanation nor `Show` is evaluated.
- The cause for `Result` is the output of `Show` (preserving quotes and escapes of `String`). The cause for `Option.None` is `expected a value, got Option.None`. Omitted explanation and empty string are distinguished, and an empty explanation still shows the cause. If the explanation or `Show` halts with a runtime error or similar, that stop takes precedence without adding a `die` report; purity does not guarantee termination.
- The default exit operation terminates execution with status 1. The host reports the explanation, cause, and source span once without requiring `Console.Write`. Cancelling all tasks, releasing resources, and flushing output follow the normal exit path, with release/flush failures noted without changing the exit status. Language handlers can handle it as an ordinary `Process.Exit`, and a handled call's report is not carried over to a later independent `exit`.

Rationale: To separate propagating failure in reusable functions from terminating with a cause at entry points via return-type and effect contracts.

### Kinds of IO failures

[Decision] The prelude provides `IOErrorKind` representing kinds of IO failures and the function `IOError.kind`. `IOErrorKind` is an algebraic data type with public constructors and is an equality type.

| Function | Type | Value |
|---|---|---|
| `IOError.kind(e)` | `function(e: IOError) -> IOErrorKind` | Kind of failure |

[Decision] `IOErrorKind` has the following 9 constructors. Which constructors each function can return is listed in "Mapping between IOErrorKind and functions" in [IO modules](../03-interop/03-07-io-modules.md).

| Constructor | Failure |
|---|---|
| `IOErrorKind.NotFound` | Target path or command to launch does not exist |
| `IOErrorKind.PermissionDenied` | OS denied the operation |
| `IOErrorKind.AlreadyExists` | Target to create already exists |
| `IOErrorKind.IsDirectory` | Directory supplied to an operation expecting a file |
| `IOErrorKind.NotDirectory` | Non-directory supplied to an operation expecting a directory |
| `IOErrorKind.DirectoryNotEmpty` | Non-empty directory supplied to an operation expecting an empty directory |
| `IOErrorKind.InvalidUTF8` | Read contents are not valid UTF-8 |
| `IOErrorKind.InvalidInput` | Argument cannot be passed to the OS (such as a path containing NUL) |
| `IOErrorKind.Other` | Anything not covered above |

```text
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.File

function readOrEmpty(path: String) -> String uses File.Read, Console.Write
  return match File.readText(path) with
    case Result.Ok(text) -> text
    case Result.Error(e) -> match IOError.kind(e) with
      case IOErrorKind.NotFound -> ""
      case otherKind ->
        Console.writeErrorLine(IOError.message(e))
        ""
    end match
  end match
end function
```

`IOError` itself is an opaque type and is not an equality type.

[Decision] Failures matching no specific constructor are represented by `IOErrorKind.Other`, with no separate constructor for unclassified failures. `IOErrorKind` carries `@extensible`, so matching from outside the standard library requires an unguarded variable or `_` pattern covering future shapes; `Other` is a known constructor and does not cover future shapes ("Extensible types" in [Algebraic data types and pattern matching](01-05-data-types.md)). Rationale: To enforce through type usage rules that user code does not assume only currently known failure kinds when new ones are added.

### Kinds of network failures (first release)

[Decision] Failures of network operations ([Network modules](../03-interop/03-09-network.md)) are represented by the prelude type `NetworkError` rather than `IOError`; fallible network functions return `Result[T, NetworkError]`. Like `IOError`, `NetworkError` is an opaque type and is not an equality type.

| Function | Type | Value |
|---|---|---|
| `NetworkError.kind(e)` | `function(e: NetworkError) -> NetworkErrorKind` | Kind of failure |
| `NetworkError.message(e)` | `function(e: NetworkError) -> String` | Human-readable failure reason (exact wording unspecified) |

[Decision] `NetworkErrorKind` is a prelude algebraic data type with public constructors and is an equality type, with the following 9 constructors. External matching requirements under `@extensible` and the handling of `Other` are the same as for `IOErrorKind`.

| Constructor | Failure |
|---|---|
| `NetworkErrorKind.HostNotFound` | Name resolution failed |
| `NetworkErrorKind.ConnectionRefused` | Connection was refused |
| `NetworkErrorKind.ConnectionReset` | Connection was reset mid-way |
| `NetworkErrorKind.TimedOut` | Operation timed out |
| `NetworkErrorKind.AddressInUse` | Listen address and port are already in use |
| `NetworkErrorKind.InvalidHTTPData` | Received data is not valid HTTP |
| `NetworkErrorKind.InvalidInput` | Malformed URL or address |
| `NetworkErrorKind.PermissionDenied` | OS denied the operation |
| `NetworkErrorKind.Other` | Anything not covered above, including TLS certificate verification failure |

`InvalidHTTPData` represents HTTP-specific failures, while the other constructors represent general network failures. A function returning both IO and network failures aligns them into one type with `Result.mapError`.

### Mapping errors from external libraries

[Decision] External function traps, component ABI violations, and instantiation failures other than resource limits are not converted to `Result.Error` and instead stop execution as runtime errors. Limits on fuel, memory, table elements, core instances/memories/tables, and value-transfer budgets stop execution as resource exhaustion. Declared `Result` return values are treated as ordinary values ([External functions](../03-interop/03-10-external-functions.md)). When a standard library function wraps a Rust crate, crate errors are specified as either that function's `Result` return type or a runtime error ([IO modules](../03-interop/03-07-io-modules.md), [Text and data processing](../03-interop/03-08-text-and-data.md)).
