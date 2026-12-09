# Evaluation semantics

## Purpose and scope

This chapter specifies how values of expressions and functions are computed. In addition to strict evaluation, evaluation order, explicit laziness, and tail call guarantees, it covers function definition and application, argument arity and partial application (whether currying is used), recursion and mutual recursion, conditionals, local bindings, top-level evaluation and entry points, and program termination on runtime errors. Syntactic forms are handled in [Syntax](01-02-syntax.md), and name scopes in [Names, scope, and modules](01-03-names-modules.md).

Operations on mutable cells are specified in [Effects](01-07-effects.md), and resource-scope release is specified in [Resource management](01-10-resources.md).

## Background

[Decision] The semantics of surface programs are specified by the rules of [Core calculus and desugaring](01-12-core-calculus.md). The sections from "Strict evaluation" through "Tail calls" in this chapter summarize those rules in prose along the surface syntax; if they disagree, the core calculus is authoritative. The sections from "Program execution" onward specify rules outside the core calculus.

This chapter applies only to programs free of type errors; programs containing errors are not executed ([Type system](01-06-type-system.md)). Values and runtime error conditions of basic-type operations are specified in [Basic types semantics](01-04-types-basic.md), and when IO occurs and how IO functions behave are specified in [Effects](01-07-effects.md).

## Specification

### Strict evaluation

[Decision] Evaluation is strict. All arguments are evaluated to values before calling a function. The right-hand side of a binding statement (`bind` or `shadow`) is evaluated when execution reaches that statement.

To delay evaluation, wrap the computation in a zero-argument lambda and call it when needed. A lambda evaluates its body on every call; to evaluate once and reuse the result, use explicit laziness (next section).

```text
bind later <- lambda() return expensive(x)   // expensive is not called yet
later()                             // called here
```

The right operand of `and`/`or`, untaken branches of `if`, and unselected branch bodies of `match` are not evaluated.

### Explicit laziness (first release)

[Decision] `lazy b end lazy` constructs a `Lazy[T]` value without evaluating `b`. `Lazy.force(l)` evaluates `b` on the first call for `l`, caches the resulting value, and returns it; subsequent calls return the cached value without re-evaluating `b`.

- Because `b` has no effects ([Type system](01-06-type-system.md)), calling `Lazy.force` yields the same value regardless of when or how many times it is called.
- If evaluating `b` causes a runtime error, the program stops at the first `Lazy.force` call.
- Like a lambda, a `lazy` value can reference local bindings that were in scope when it was created.

```text
bind table <- lazy buildTable(rows) end lazy   // buildTable is not called yet
Lazy.force(table)                              // called once here
Lazy.force(table)                              // returns the cached value
```

Because the body of `lazy` has no effects, use a zero-argument lambda to delay IO.

### Constant values (first release)

[Decision] The value of a top-level constant is obtained by evaluating its constant expression under the operational semantics of [Basic types semantics](01-04-types-basic.md). The value is determined before program execution, so referencing a constant always yields the same value wherever and however many times it is evaluated. Any constant whose constant expression hits a runtime error condition is a type error ("Constant types (first release)" in [Type system](01-06-type-system.md)), so referencing a constant never causes a runtime error.

[Decision] The values of `Map.fromList`, `Set.fromList`, `Map.empty()`, and `Set.empty()` in constant expressions are the same as those of the corresponding functions in [Standard library](../03-interop/03-06-stdlib.md). Duplicate keys in `Map.fromList` (or duplicate elements in `Set.fromList`) are constant-checking errors; key equality is determined by key order, so `1.0m` and `1.00m` are the same key.

### Evaluation order

[Decision] Expressions are evaluated left to right in source order.

[Provisional] Evaluation order per construct is as follows:

| Expression | Evaluation order |
|---|---|
| Function call (including named arguments) | Evaluate the callee first, then each explicit argument expression once in source order; pass the obtained values to their corresponding declared positions and call |
| Constructor call `T.C(e1, ..., en)` | Evaluate `e1`, ..., `en` in order, then construct the value |
| Record construction `T(f1: e1, ..., fn: en)` | Evaluate `e1`, ..., `en` in the written order, then construct the value |
| Record update `T(..e, f1: e1, ...)` | Evaluate `e`, `e1`, ... in order, then construct the value |
| `return e` | Evaluate `e` and exit the innermost enclosing function or lambda call with that value ("`return`" in [Syntax](01-02-syntax.md)) |
| `try e`, `try e or return` ([Error handling](01-09-errors.md)) | Evaluate `e`; if `Result.Ok(v)` or `Option.Some(v)`, yield `v`; if `Result.Error` or `Option.None`, exit the innermost enclosing function or lambda call with that value |
| `try e or die(message)` (explanation optional) | Evaluate the input once; if successful, yield its inner value; on failure, evaluate the explanation, `Show` on the cause (a fixed string for `Option.None`), and `Process.exit(1)` in order. On success, neither explanation nor `Show` is evaluated |
| String interpolation `"...${e1}...${en}..."` | Evaluate `e1`, ..., `en` in order, then construct the string |
| Binary operator `e1 ⊕ e2` (except `and` and `or`) | Evaluate `e1`, then `e2`, then perform the operation |
| `e1 and e2`, `e1 or e2` | Evaluate `e1`, then evaluate `e2` only if needed ([Basic types semantics](01-04-types-basic.md)) |
| Unary `-e`, `not e` | Evaluate `e`, then perform the operation |
| List literal `[e1, ..., en]` | Evaluate `e1`, ..., `en` in order; a spread `..e` is also evaluated at its written position, splicing the elements of `e`'s list there. Like `List.concatenate`, a list literal with a spread computes the resulting length before allocating and stops without creating the value if it exceeds the limit ("Value too large" in "Resource exhaustion" below) |
| Pipe `e1 \|> e2` | Evaluate `e1`, then evaluate the expanded form of `e2` ([Syntax](01-02-syntax.md)); evaluation inside the expanded expression follows this table |
| Call containing placeholders | Only constructs a lambda without evaluating anything; the callee and non-placeholder arguments are evaluated on each call to the lambda ([Syntax](01-02-syntax.md)) |
| Lambda | Does not evaluate its body; only constructs a lambda value |
| `lazy b end lazy` | Does not evaluate `b`; only constructs a `Lazy` value |
| `with x1 = e1, ..., xn = en do b end with` | Evaluate `e1` and bind `x1`, ..., evaluate `en` and bind `xn`, evaluate `b`, and release `xn`, ..., `x1` in reverse order ([Resource management](01-10-resources.md)) |
| `handle b with case ... end handle` | Evaluate `b`; clause evaluation order when operations are called inside `b` is specified in "User-defined effects and handlers (first release)" in [Effects](01-07-effects.md) |
| Block | Evaluate statements top to bottom. Binding statements (`bind`, `shadow`) evaluate the right-hand side and bind the name; `bind` and `shadow` have identical evaluation semantics. Pattern binding statements evaluate the right-hand side, match the pattern, and bind its variables |
| `if` | Evaluate the condition, then evaluate only the selected branch's block |
| `match` | Evaluate the target expression once, then evaluate only the selected branch's body ([Algebraic data types and pattern matching](01-05-data-types.md)) |
| Name, literal, `()` | Yields the bound value or the value represented by the literal |

For example, `f(first: Console.writeLine("a"), second: g(Console.writeLine("b")))` outputs `a` followed by `b`. Reads and writes of mutable cells ([Effects](01-07-effects.md)) also occur in this order. `read() |> List.filter(p: nonEmpty)` evaluates `read()` before evaluating `List.filter` and `nonEmpty`.

If a runtime error occurs during evaluation, nothing after it is evaluated ("Stopping on runtime errors" below).

The language implementation may reorder evaluation only if observable behavior (the order and content of external operations and termination behavior) does not change.

[Decision] Given declared parameter names `a, b`, `makeFunction()(b: readB(), a: readA())` evaluates `makeFunction()`, `readB()`, and `readA()` in that order, then passes only the values into positions `a, b`. If evaluation stops mid-way or exits to the caller via `return` or `try`, subsequent expressions and the call are not executed. A succeeding `try` yields its inner value and continues evaluating remaining arguments. A pipe evaluates its left-hand side once first, then the callee expression on the right, then explicit arguments in source order. Creating a partial application evaluates neither the callee nor fixed arguments; they are evaluated in this order on each call to the resulting function.

### Function calls

[Decision] Operations on local builders evaluate ordinary arguments once each in source order, then execute against the builder's current contents. Even if argument evaluation is saved as a continuation and resumed, the same builder's contents are used. Exceeding the logical length limit is R0902, and failing to reserve a buffer whose logical length fits is R0907; both preserve the contents prior to failure. An immutable value obtained via `copy` does not change upon subsequent appends.

[Decision] Functions are not curried. The number of arguments in a call must equal the function's parameter count, checked by type checking ([Type system](01-06-type-system.md)). Functions with some arguments supplied are constructed using placeholders ([Syntax](01-02-syntax.md)).

[Provisional] Calling a function binds the evaluated argument values to the function's parameter names and evaluates its body block. Evaluating `return e` inside the body yields the value of `e` as the call's value without evaluating the remainder of the body. Reaching the end of the body without evaluating `return` yields `()` as the call's value.

- Top-level functions can call themselves and other top-level functions ([Names, scope, and modules](01-03-names-modules.md)). There is no language-defined limit on recursion or mutual recursion depth; resource limits are specified below.
- A lambda can reference local bindings that were in scope when it was created. Because bindings are immutable, the lambda uses the values from creation time.
- A lambda cannot reference itself by name (binding statements are not recursive); write recursive computations as top-level functions.

### Tail calls

[Decision] A function call in tail position (a tail call) does not grow the storage used to keep track of computations pending after returning, no matter how many times it repeats, regardless of the kind of callee (self, another top-level function, lambda, function value, constructor, or built-in function).

[Provisional] Tail position is defined as follows:

- The body block of a top-level function or lambda is in tail position.
- If the last statement of a block in tail position is an expression, that expression is in tail position.
- The `e` of a `return e` in tail position is in tail position. The `e` of a `return e` in the middle of a body (a `return` not in tail position) is not in tail position.
- Each branch block of an `if` in tail position, and each branch body of a `match` in tail position, is in tail position.
- The `e2` of `e1 and e2` or `e1 or e2` in tail position is in tail position.
- If a parenthesized expression `(e)` is in tail position, `e` is in tail position.
- For a pipe `e1 |> e2` in tail position, the call resulting from expanding it per [Syntax](01-02-syntax.md) is in tail position.

Calls in any other position (call arguments, operator operands, right-hand sides of binding statements, non-final statements and `return` expressions inside them, `if` conditions, `match` targets, list literal elements, inside `lazy` or `with` blocks, or inside `handle` bodies or clauses) are not tail calls.

```text
function sumTo(n: Integer, acc: Integer) -> Integer
  return match n = 0 with
    case true -> acc
    case false -> sumTo(n: n - 1, acc: acc + n)   // tail call
  end match
end function

function isEven(n: Integer) -> Boolean
  return match n = 0 with
    case true -> true
    case false -> isOdd(n - 1)           // tail call (mutual recursion)
  end match
end function

function isOdd(n: Integer) -> Boolean
  return n <> 0 and isEven(n - 1)                             // tail call
end function

function length(n: Integer) -> Integer
  return match n = 0 with
    case true -> 0
    case false -> 1 + length(n - 1)     // not a tail call
  end match
end function

function countDown(n: Integer, acc: Integer) -> Integer
  if n = 0 then
    return acc                                                // return in a non-final statement
  end if
  return countDown(n: n - 1, acc: acc + 1)                            // tail call
end function
```

### Program execution

[Provisional] A program is executed by calling the top-level function `main` once, following "Program entry point" in [Effects](01-07-effects.md). Top-level value definitions are disallowed; only declarations of functions, types, imports, `record`, `trait`, `effect`, `implement`, type aliases, and constants can appear at top level. None except constant declarations contain expressions to evaluate. Because constant expressions are evaluated before execution and cause neither runtime errors nor IO, nothing is evaluated before `main`. When `main` finishes, the program terminates according to its return value.

Termination is not guaranteed. Non-terminating recursion does not end, and the language implementation does not detect non-termination before execution.

### Stopping on runtime errors

[Provisional] Runtime errors consist of the following kinds:

| Kind | Operation where it occurs | Defining chapter |
|---|---|---|
| Integer overflow | `+`, `-`, `*` on `Integer`, `Integer8`, `Integer16`, `Integer32`, `UnsignedInteger16`, `UnsignedInteger32`, or `UnsignedInteger64` exceeding the type's range (including negative unsigned subtraction); unary `-` or module `absolute` on a signed width's minimum value; signed `div` or module `floorDivide` dividing the minimum value by −1; `Time.addMilliseconds` or similar exceeding `Time.Instant` range | [Basic types semantics](01-04-types-basic.md), [Standard library](../03-interop/03-06-stdlib.md), [Text and data processing](../03-interop/03-08-text-and-data.md) |
| `Decimal` overflow | Result of `+`, `-`, `*`, or `/` on `Decimal` out of range even after rounding | [Basic types semantics](01-04-types-basic.md) |
| Division by zero | Divisor 0 in `div` or `mod` on any integer type, `floorDivide` or `floorModulo` in any integer module, or `/` on `Decimal` | [Basic types semantics](01-04-types-basic.md) |
| Write failure | Writing to stdout or stderr fails | [Effects](01-07-effects.md) |
| Resource release failure | Release upon leaving a `with` block fails, excluding resource types whose release failure is not a runtime error (`Http.Exchange`) | [Resource management](01-10-resources.md), [Network modules](../03-interop/03-09-network.md) |
| Use of released resource | Operating on an already-released resource | [Resource management](01-10-resources.md) |
| External function trap | An external function halts with a trap | [External functions](../03-interop/03-10-external-functions.md) |
| Second resumption of continuation | Calling `resume` twice within one execution of a handler clause | [Effects](01-07-effects.md) |
| Inherited handler clause error | An operation called in a task is handled by an inherited handler whose clause is not tail-resumptive | [Concurrency](01-11-concurrency.md) |
| Argument out of domain | Passing an argument outside the accepted domain of a standard library function (`Decimal.round` places, shift amount for each integer width outside `0..w-1`, `File.readChunk` size, `Process.exit` status, `Random.integer` bounds, local-time UTC offset, port number, response status code, timeout duration, and so on); each function's chapter specifies its valid domain | [Basic types semantics](01-04-types-basic.md), [IO modules](../03-interop/03-07-io-modules.md), [Text and data processing](../03-interop/03-08-text-and-data.md), [Network modules](../03-interop/03-09-network.md) |
| Second response send | Calling `Http.respond` twice on the same `Http.Exchange` | [Network modules](../03-interop/03-09-network.md) |
| Task deadlock | No task is runnable and none is waiting on an external operation, while at least one task is waiting on another task or similar | [Concurrency](01-11-concurrency.md) |
| Awaiting a cancelled task | Calling `Task.await` on a cancelled task | [Concurrency](01-11-concurrency.md) |

In concurrent execution, a runtime error in any task stops the entire program; per-task resource release during shutdown is specified in [Concurrency](01-11-concurrency.md).

Runtime errors raised by prelude functions are also listed in the "Runtime errors" entries of [Standard library](../03-interop/03-06-stdlib.md). Command-line arguments that are not valid UTF-8 terminate before calling `main` rather than as a runtime error ("Program entry point" in [Effects](01-07-effects.md)). Diagnostic codes used in reports are specified in [Diagnostics engine](../02-impl/02-10-diagnostics.md).

[Provisional] When a runtime error occurs, the language implementation must follow these steps (termination by this procedure is called abnormal process termination, or crash):

1. Stop evaluation immediately; perform no evaluation or external operation that would follow the failing operation. Next, release all currently open `with` resources from the innermost scope outward ([Resource management](01-10-resources.md)). Any release failures are added to the report in step 3.
2. Flush all output written so far ([Effects](01-07-effects.md)).
3. Write to stderr the kind of runtime error, the source span of the expression that caused it, and the remaining call trace. When the failing expression lies inside standard library source, report the innermost call site in user source leading to it.
4. Exit with a failure exit status.

Step 1's release is also performed when stopping due to resource exhaustion.

[Decision] Write failure is an exception to this procedure. Rationale: Because the language implementation buffers writes and flushes them in batches, failure is not known until flushing. The language implementation may detect write failure after the write function call and stop upon detection; contrary to step 1, evaluations and external operations performed between the failed write and detection remain performed, and step 3's report carries no source span. Detection occurs at latest during flushing before program exit ("IO failures" in [Effects](01-07-effects.md)).

Runtime errors cannot be caught ("Exceptions" in [Error handling](01-09-errors.md)). [Decision] A function's type does not express whether it can cause a runtime error; a runtime error terminates the process abnormally (crashes) via the steps above.

The format of stderr output is specified in [Diagnostics engine](../02-impl/02-10-diagnostics.md), and specific exit status values in [CLI](../06-tooling/06-01-cli.md).

### Resource exhaustion

[Provisional] The language implementation may impose limits on the following resources. When a limit is reached, execution stops using the same procedure as runtime errors, writing the fact and kind of resource exhaustion to stderr.

| Kind of resource exhaustion | Limited resource |
|---|---|
| Call nesting too deep | Nesting depth of non-tail calls |
| Value too large | Byte size of a string, length of a list, or byte size of `Bytes` created in a single built-in or external function call (including input-reading operations). Built-in functions compute the resulting size before allocating and stop without creating the value if it exceeds the limit; input-reading operations whose size is unknown in advance stop once the amount read exceeds the limit |
| External function computation | Fuel for a single external function call |
| External function memory | Size of linear memory and tables, number of core instances, memories, and tables (per call, or across lifetime for stateful instances), and size of values passed as arguments and return value in a single call |
| Out of memory | Memory usage |

Because resource exhaustion conditions depend on the language implementation and execution environment, they do not appear in the execution rules of [Core calculus and desugaring](01-12-core-calculus.md). Whether limits are set and their concrete values are specified in the implementation design ([Runtime](../02-impl/02-09-runtime.md) and related chapters). Repeating tail calls does not deepen call nesting.

[Decision] Stopping via this procedure applies only when a limit set by the language implementation itself is reached. When the execution environment exhausts a resource for which the language implementation sets no limit (such as running out of memory), the language implementation may terminate without following this procedure; some output can go unflushed, and the exit status is unspecified by the language specification. Rationale: When the execution environment runs out of memory, the language implementation cannot guarantee an orderly shutdown from within.
