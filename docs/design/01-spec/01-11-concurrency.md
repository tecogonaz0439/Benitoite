# Concurrency

## Purpose and scope

This chapter specifies the semantics, guarantees, and limitations of concurrent operations. Whether the VM is used from multiple threads is an implementation design matter handled in [Pipeline](../02-impl/02-01-pipeline.md).

Concurrency in the first release advances other computations while waiting for external operations (IO and network operations; [Effects](01-07-effects.md)) to complete; it does not include parallel computation across multiple CPU cores.

## Background

- Functions that start tasks propagate the started function's effects through an effect variable ([Type system](01-06-type-system.md)). Time-dependent operations carry `Clock.Time` from `Benitoite.IO.Clock`, and task-group operations carry the prelude effect `State` ([Effects](01-07-effects.md)).
- Evaluation order within a task follows [Evaluation semantics](01-08-evaluation.md).
- `TaskGroup` is a resource type and follows the `with` rules ([Resource management](01-10-resources.md)).
- Runtime errors cannot be caught ([Error handling](01-09-errors.md)).

## Specification

### Tasks

[Decision] A task is a computation progressing concurrently with other tasks. The program's call to `main` runs as the initial task. A task is started by passing a zero-argument function (`function() -> T uses E`) and runs as a call to that function; the function's return value is the task's result.

[Decision] Concurrency is structured. The only operations that start tasks are `Task.all`, `Task.allOk`, `Task.race`, `Task.withTimeout`, and `TaskGroup.spawn` below. Every started task has finished by one of the following points:

- When the call to `Task.all`, `Task.allOk`, `Task.race`, or `Task.withTimeout` finishes (for tasks started by those functions).
- When leaving the `with` binding a `TaskGroup` (for tasks started in that `TaskGroup`).

Thus no task remains unfinished when `main` finishes; there is no operation creating a task whose completion nobody awaits.

### Task switching

[Provisional] The first-release language implementation advances one task at a time, switching among tasks as follows:

- While a task is waiting for an external operation to complete, other runnable tasks are advanced.
- Even when a task keeps computing without performing external operations, the language implementation switches to other runnable tasks after executing a bounded amount of work, so runnable tasks are never starved indefinitely by another task's computation.

[Decision] Switching points are chosen by the language implementation. Programs must not depend on where switches occur, and the relative order of operations across two tasks is unspecified. However, operations performed after awaiting a task's result (`Task.await`, `Task.all`, and so on below) occur after all operations of the awaited task.

[Decision] The following operations occur atomically without interleaving with operations of other tasks:

- Mutable cell operations (`Reference.new`, `Reference.get`, `Reference.set`, `Reference.update`; [Effects](01-07-effects.md)).
- A single write to stdout or stderr (the string written by one call such as `Console.writeLine` is not interleaved with another task's output).

Operations within the same task occur in the order specified in [Evaluation semantics](01-08-evaluation.md).

### Functions that start tasks

[Provisional] Functions that start tasks and wait for their results are listed below; all belong to the prelude module `Task`. The effect `E` of the started function becomes an effect of the call. Because which task finishes first depends on timing and switching order, `Task.race` and `Task.withTimeout` also carry `Clock.Time` and `State` (`State` ensures that even if `handle` handles `Clock.Time`, calling them does not become pure). Although `Task` is in the prelude and needs no import, writing `Clock.Time` in a caller's `uses` requires importing `Benitoite.IO.Clock` (unnecessary when writing `uses IO.All`; [Effects](01-07-effects.md)). In the table, `actions` is a list of functions to start as tasks, and `action` is a single function.

| Function | Type | Value |
|---|---|---|
| `Task.all(actions)` | `function[T, effect E](actions: List[function() -> T uses E]) -> List[T] uses E` | Starts each function in `actions` as a task, waits for all to finish, and returns their results in the same order as `actions` |
| `Task.allOk(actions)` | `function[T, X, effect E](actions: List[function() -> Result[T, X] uses E]) -> Result[List[T], X] uses E` | Returns `Result.Ok` with the values in the order of `actions` if all tasks return `Result.Ok`; otherwise returns the `Result.Error` of the earliest task in `actions` that returned `Result.Error` (below) |
| `Task.race(actions)` | `function[T, effect E](actions: List[function() -> T uses E]) -> Option[T] uses Clock.Time, State, E` | `Option.Some` of the first task to finish, cancelling all others; `Option.None` if `actions` is empty |
| `Task.withTimeout(milliseconds: milliseconds, action: action)` | `function[T, effect E](milliseconds: Integer, action: function() -> T uses E) -> Option[T] uses Clock.Time, State, E` | Starts `action` and returns `Option.Some` of its result if it finishes before `milliseconds` ms elapse, else `Option.None`; cancels the task if it does not finish by the deadline and discards its result if it finishes at or after the deadline. Values `<= 0` are treated as 0 |

[Provisional] In `Task.withTimeout`, whether `action` finished before the deadline may be judged when the language implementation reads the clock after the task finishes; hence a task finishing just before the deadline can still yield `Option.None`.

[Decision] The result of `Task.allOk` does not depend on task-switching points. Rationale: A `Task.allOk` call with empty `E` is pure, and letting its result depend on switching order would violate the guarantee that pure functions return the same value for the same arguments ([Effects](01-07-effects.md)). When the `i`-th task in `actions` returns `Result.Error`, unfinished tasks after `i` are cancelled and tasks before `i` are awaited: if all tasks before `i` return `Result.Ok`, the `i`-th task's `Result.Error` is returned; if a task before `i` returns `Result.Error`, the same rule repeats for it. When no started task stops with a runtime error and `E` is empty, the result agrees with calling each function in `actions` in order and stopping at the first `Result.Error`. When a started task stops with a runtime error, switching order can affect whether `Result.Error` is returned or execution stops with a runtime error; likewise in `Task.all`, when multiple tasks can raise runtime errors, which error stops execution can depend on switching order.

[Provisional] The function that suspends the calling task to wait for time to pass is an operation of `Clock.Time` in `Benitoite.IO.Clock`, not in `Task`:

| Function | Type | Value |
|---|---|---|
| `Clock.sleep(milliseconds)` | `function(milliseconds: Integer) -> Unit uses Clock.Time` | Suspends the calling task for at least `milliseconds` ms while other tasks advance; returns immediately if `milliseconds <= 0` |

### Task groups

[Provisional] When the number of tasks to start is not known in advance (such as starting a task per incoming request), use a task group `TaskGroup`. `TaskGroup` is a resource type bound with `with` ([Resource management](01-10-resources.md)).

[Decision] Calling `TaskGroup.open()` is allowed only as a binding expression of `with` (`with group = TaskGroup.open() do`). Calling it anywhere else or referencing `TaskGroup.open` as a function value (passing it as an argument, binding with `bind`, and so on) is a type error suggesting binding with `with`. Rationale: Creating one outside `with` would let `main` exit without awaiting started tasks, breaking structured concurrency ("Tasks" above). Passing a `with`-bound `TaskGroup` as a function argument or capturing it in a lambda is allowed. `Task[T]` is a built-in opaque type representing a started task ([Type system](01-06-type-system.md)).

| Function | Type | Value |
|---|---|---|
| `TaskGroup.open()` | `function() -> TaskGroup uses State` | An empty task group |
| `TaskGroup.spawn(group: group, action: action)` | `function[T, effect E](group: TaskGroup, action: function() -> T uses E) -> Task[T] uses State, E` | Starts `action` as a task in `group` and returns without waiting for it to finish |
| `Task.await(task)` | `function[T](task: Task[T]) -> T uses State` | Waits for `task` to finish and returns its result (immediately if already finished); runtime error if `task` was cancelled ("Cancellation" below) |

[Provisional] Releasing a `TaskGroup` (upon leaving `with`) waits for all tasks started in the group to finish without cancelling them, discarding results of tasks not awaited with `Task.await`. Adding a task with `TaskGroup.spawn` to a released `TaskGroup` is a runtime error (use of a released resource).

[Decision] When releasing a `TaskGroup` during program shutdown (runtime error, resource exhaustion, `Process.exit`, or interrupt request), release does not wait for tasks started in the group; those tasks also stop under the same shutdown procedure ("Failure and shutdown" below). Rationale: If release waited for child tasks, the program could not stop as long as a child task did not stop.

A task may open another `TaskGroup` or call `Task.all` and similar functions; task groups can be nested.

### Cancellation

[Decision] While an external function is executing, task switching does not occur and `Task.withTimeout` cancellation does not take effect ([External functions](../03-interop/03-10-external-functions.md)); interrupt requests are still accepted during execution.

[Provisional] `Task.allOk`, `Task.race`, and `Task.withTimeout` cancel unfinished tasks. Cancellation behaves as follows:

- A cancelled task stops at the next point where the language implementation can switch that task. A task waiting on an external operation stops waiting and terminates. Cancelling a task that is awaiting tasks started by `Task.all` or similar also cancels those awaited tasks.
- Before stopping, all open `with` resources in the cancelled task are released from the innermost scope outward (release failures follow "Release failure" in [Resource management](01-10-resources.md)), and tasks started in any `TaskGroup` opened by that task are also cancelled.
- A cancelled task produces no result; its `return` and `try` return no value to callers.
- An external operation already begun by a cancelled task has not necessarily finished at cancellation; cancellation does not guarantee that the operation (writing a file, running a command, sending an HTTP request, and so on) did not occur.

[Decision] Calling `Task.await` on a cancelled task is a runtime error (awaiting a cancelled task; "Stopping on runtime errors" in [Evaluation semantics](01-08-evaluation.md)) in the awaiting task, whether the task had already finished cancelled or became cancelled while being awaited. This occurs when a `Task` value returned by `TaskGroup.spawn` escapes its `with` (for example via a `Reference`) and that `TaskGroup`'s task is later cancelled (by cancelling the task that opened the `TaskGroup`, or by a non-resuming handler clause in "Tasks and handlers" below).

The first release provides no function to cancel a task started with `TaskGroup.spawn` directly from user code.

[Decision] When `try e or die` in a child task proceeds to the default exit operation, it terminates the entire execution (not just the child) with status 1: other tasks are cancelled, lent resources are awaited for return, `with` resources are released, and output is flushed. Effects of external operations started before cancellation are not rolled back. If a language handler handles the exit operation, that handler's rules apply ([Error handling](01-09-errors.md#termination-action-on-failure)).

### Tasks and handlers

[Decision] A task started inside the body of a `handle` inherits that handler. Operations called in the task are handled by handlers active where the task was started, and clauses execute inside the task that called the operation.

- A `handle` does not finish until all tasks started inside its body (including those added to an outer `TaskGroup`) have finished, even when the body exits `handle` via early `return` or error-returning `try` (bare or `or return`).
- When a clause for an operation called by the task evaluating `handle` itself finishes without calling `resume`, unfinished tasks started inside the body are cancelled ("Cancellation" above).

[Decision] When an operation called inside a task is handled by an inherited handler (a `handle` whose evaluation started outside that task), that operation's clause must be a tail-resumptive clause. Rationale: Running a resumed continuation inside a child task yields the child task's result rather than the `handle` expression's value, leaving the meaning of clauses that inspect `resume`'s value or finish without calling `resume` undefined.

- A tail-resumptive clause is a clause where every exit of the clause body is a `resume(v)` in tail position and no `return` or error-returning `try` (bare or `or return`) appears in the clause (excluding inner lambdas). Tail-resumptiveness is determined syntactically per clause.
- A tail-resumptive clause runs inside the task that called the operation. Reaching `resume(v)` supplies `v` as the operation's result and resumes that task; the clause's own value is unused.
- If the clause is not tail-resumptive, it is not executed and a runtime error (inherited handler clause error) is raised.

```text
handle
  Task.all([lambda() return File.readText("a.txt")])
with
  case File.readText(path) ->
    resume(Result.Ok("text"))       // valid: tail-resumptive clause
end handle
```

[Decision] Because `Failure.raise` clauses are non-resuming, a child using a failure handler inherited from its parent raises the same inherited-handler runtime error. Calling `Failure.toResult` inside the child itself and returning `Result` as the task's result is allowed; `toResult` does not convert task stops or cancellations into `Result.Error`.

### Failure and shutdown

[Decision] A runtime error in any task stops the entire program following "Stopping on runtime errors" in [Evaluation semantics](01-08-evaluation.md). All open `with` resources in every task are released from the innermost scope outward; release order across tasks is unspecified. The same applies when terminating the process via a `Process.Exit` effect operation ("High-impact operations (first release)" in [Effects](01-07-effects.md)).

[Decision] When no task is runnable and no task is waiting on an external operation (reading stdin, the next `Http.accept` request, elapsed time in `Clock.sleep` or `Task.withTimeout`, and so on), if any task is waiting, it is a runtime error (task deadlock). Waiting tasks include tasks waiting for another task to finish (`Task.await`, `Task.all`, and similar calls, `handle` completion, or `with` completion on a `TaskGroup`) or waiting for another task's `Lazy` evaluation to finish. In this state nothing external can make any task progress — for example, when two tasks store `Task` handles in mutable cells and `Task.await` each other.

- The shutdown procedure is the same as for other runtime errors.
- The report lists each waiting task, what it is waiting for, and its source span; format is specified in [Diagnostics engine](../02-impl/02-10-diagnostics.md).
- As long as at least one task is waiting on an external operation, deadlock is not raised even if other tasks are mutually waiting.

To handle in-task failures at the call site, have task functions return `Result`; `Task.allOk` supports this pattern.

### Examples

The following example starts a task per incoming HTTP request. `Http.listen`, `Http.accept`, `Http.requestOf`, and `Http.respond` are functions in `Benitoite.Network.Http` ([Network modules](../03-interop/03-09-network.md)). `respondTo` is a user function building a response from a request; the file requires `import Benitoite.Unofficial.Network.Http`.

```text
function serve(listener: Http.Listener, group: TaskGroup) -> Result[Unit, NetworkError] uses Http.Listen, State
  bind exchange <- try Http.accept(listener) or return
  bind _ <- TaskGroup.spawn(group: group, action: lambda()
    with current = exchange do
      return Http.respond(exchange: current, response: respondTo(Http.requestOf(current)))
    end with
  end lambda)
  return serve(listener: listener, group: group)
end function

function main() -> Result[Unit, String] uses Http.Listen, State
  with listener = try Http.listen(host: "127.0.0.1", port: 8080) |> Result.mapError(r: _, f: lambda(error) return NetworkError.message(error)) or return,
    group = TaskGroup.open() do
    return serve(listener: listener, group: group) |> Result.mapError(r: _, f: lambda(error) return NetworkError.message(error))
  end with
end function
```

A server with the same behavior can also be written as a single call `Http.serve(host: "127.0.0.1", port: 8080, handler: lambda(request) return respondTo(request))`. While `Http.accept` waits for the next request, the language implementation advances already-started requests, and a long computation in one request does not block other requests or acceptance. Because release failure of `Http.Exchange` on leaving `with` is not a runtime error when a client disconnects, the server does not stop ([Network modules](../03-interop/03-09-network.md)).

The following example runs two commands concurrently and waits for both results. `Process.run` and `Process.command` are functions in `Benitoite.IO.Process` ("Process" in [IO modules](../03-interop/03-07-io-modules.md)). This expression has effect `Process.Run` and requires `import Benitoite.Unofficial.IO.Process`.

```text
bind outputs <- Task.all([
  lambda() return Process.run(Process.command(program: "git", arguments: ["status"])),
  lambda() return Process.run(Process.command(program: "git", arguments: ["log", "-1"]))
])
```
