# Resource management

## Purpose and scope

This chapter specifies resource scopes. It covers resource types, the syntax and semantics of `with`, the timing and order of release, release failure, and the use of released resources. Concrete resource types (such as files read or written line by line) and the functions that open them are specified in [IO modules](../03-interop/03-07-io-modules.md) and [Network modules](../03-interop/03-09-network.md).

## Background

In this chapter, a resource is something that needs to be closed or cleaned up when it is no longer needed. In addition to OS resources such as files and network connections, this includes a task group (`TaskGroup`), which requires waiting for the tasks started in it to finish. Memory reclamation is performed by the language implementation ([Runtime](../02-impl/02-09-runtime.md)) and is outside the scope of this chapter.

The semantics of `try` and the absence of exceptions are specified in [Error handling](01-09-errors.md). The procedure for stopping on runtime errors and resource exhaustion is specified in [Evaluation semantics](01-08-evaluation.md).

## Specification

### Resource types

[Decision] Only values of resource types defined by the standard library can be used as resources.

[Provisional] Resource types are opaque types and are not equality types. The first release provides no way to make a user-defined type a resource.

A task group (`TaskGroup`) is also a resource type; releasing it waits for all tasks started in the group to finish ([Concurrency](01-11-concurrency.md)).

[Provisional] Each resource type has one fixed release procedure. The release procedure for each resource type is specified in the standard library. A resource type may also provide a function (such as `close`) to release a resource without `with`. That function returns `Result[Unit, E]` for the resource type's failure type `E` (`IOError` for file resource types, `NetworkError` for network resource types), allowing a script to handle release failure.

[Decision] The effect of release is `State` for every resource type. Release functions are built-in functions whose effect is `State`, not effect operations. Because `State` cannot be handled by a handler ([Effects](01-07-effects.md)), release by `with` and by release functions is always actually performed by the language implementation, even inside any handler. Rationale: If release were an operation of a built-in effect (such as `File.Read`), an expression with no effects in its type inside a handler for that effect could close a real resource.

### `with` syntax

[Decision] `with x = e do ... end with` binds the resource value of `e` to `x`, evaluates the block, and releases `x` when leaving the block. Multiple bindings can be listed, as in `with a = e1, b = e2 do ... end with`.

```text
import Benitoite.Unofficial.IO.File

function copyHeader(src: String, dst: String) -> Result[Unit, String] uses File.Read, File.Write, State
  with input = try File.openReader(src) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return,
    output = try File.openWriter(path: dst, mode: File.WriteMode.Replace) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return do
    bind line <- try File.readLine(input) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error)) or return
    return File.writeLine(writer: output, text: Option.unwrapOr(o: line, fallback: "")) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error))
  end with
end function
```

The file resource types `File.Reader` and `File.Writer`, together with the functions that open, read, and write them, are specified in [IO modules](../03-interop/03-07-io-modules.md).

[Provisional] The rules for `with` are as follows:

- `with` is an expression; its value is the value of the block, and its type is the type of the block. The effects of `with` are the effects of the binding expressions and the body together with the release effect `State` (see "Resource types" above).
- The type of `e` must be a resource type. When opening a resource with an operation that can fail, extract the resource from `Result` with `try` or `match` before binding it.
- The scope of `x` is the body of the `with` block and any subsequent binding expressions `e`. In `with a = e1, b = e2`, `a` can be used in `e2`.
- Listed expressions `e1`, `e2`, ... are evaluated in the order written, and each is bound immediately after it is evaluated. If a `try` in an intermediate `e` exits the function, only the resources already bound up to that point are released.

The grammar is specified in "Resource scopes (first release)" in [Syntax](01-02-syntax.md).

### Release timing and order

[Provisional] Resources bound by `with` are released in the reverse order of binding in the following cases:

- When evaluation of the block finishes. The value of the block is determined before release.
- When a `return` or `try` inside the block exits the enclosing function or lambda call containing `with`. The expression of `return` is evaluated first, and then resources are released starting from the innermost `with`.
- When the program stops due to a runtime error or resource exhaustion. All currently open `with` resources are released from the innermost scope outward before stopping. Rationale: Writable resources can hold buffers in the language implementation; stopping without releasing them would lose buffered writes. The order of steps is specified in "Stopping on runtime errors" in [Evaluation semantics](01-08-evaluation.md).
- When a `Process.Exit` effect operation terminates the process with a specified exit status. All currently open `with` resources are released from the innermost scope outward before terminating ("High-impact operations (first release)" in [Effects](01-07-effects.md)).
- When a handler clause finishes without calling `resume`, discarding the remainder of the `handle` body. Any `with` resources opened in the body are released from the innermost scope outward ("User-defined effects and handlers (first release)" in [Effects](01-07-effects.md)).
- When a task is cancelled. Any `with` resources open in the cancelled task are released from the innermost scope outward before the task stops ("Cancellation" in [Concurrency](01-11-concurrency.md)).
- When the language implementation stops the program upon receiving an interrupt request (such as `SIGINT`; see [CLI](../06-tooling/06-01-cli.md)). All tasks are cancelled, and any `with` resources open in each task are released from the innermost scope outward before terminating.

[Decision] Release is not guaranteed when the execution environment exhausts a resource for which the language implementation does not set a limit.

The last expression of a `with` block and a `return` expression inside a `with` block are not in tail position, because release follows them ("Tail calls" in [Evaluation semantics](01-08-evaluation.md)).

### Release failure

[Decision] Even on a non-resuming abort caused by `Failure.raise`, `with` resources are released once each from the innermost scope outward. `toResult` returns its result after release completes. If release fails, the program stops with a runtime error and does not convert that failure into the original `E` or into `Result.Error`.

[Provisional] If release fails when leaving a block, it is a runtime error (resource release failure). Release of the remaining resources continues, and all failures are reported. Release failure during task cancellation or when a handler discards the remainder of its body is likewise a runtime error.

[Decision] If release fails while stopping due to a runtime error or resource exhaustion, the release failure is added to the report of the stopping cause; it does not replace the earlier runtime error.

[Decision] A chapter that defines a resource type may define an exception under which release failure for that resource type is not a runtime error. Regardless of the two rules above, release failure of an exceptional resource type is neither a runtime error nor reported at any release time; it is discarded. In the first release, the only exception is `Http.Exchange` ([Network modules](../03-interop/03-09-network.md)). Rationale: Clients disconnecting is a normal occurrence while running a server. Treating release failure as a runtime error would cause a runtime error in the request-handling task whenever a client disconnects, stopping the entire server.

To handle release failure within a script, call a release function such as `close` for the resource type at the end of the block and inspect the returned `Result`.

[Provisional] A resource on which a function such as `close` has been called is considered released even when `close` returns `Result.Error`. `with` never releases an already-released resource a second time.

[Decision] For a resource not bound by `with`, if the task that first requested its release (the task that first called a function such as `close`) is cancelled while waiting for release to complete, that release failure is neither returned to the cancelled task's continuation nor treated as a runtime error. Unless another call to `close` or a similar function receives it first, the failure is discarded. If the cancelled task calls `close` or a similar function on the same resource after entering cancellation, it returns `Result.Ok(())` as an already-released resource. If a task waiting for release is cancelled on a resource whose release was first requested by another task, that release failure is not discarded. Rationale: A failure that no other caller has received yet is discarded only when the continuation of the caller that first requested release is discarded by cancellation, so that a failure awaited by an uncancelled caller is not lost.

[Decision] For a resource bound by `with`, if the task that called a function such as `close` is cancelled while waiting for release, that release failure is treated as a release failure when leaving the resource's `with` block. When leaving that block due to cancellation of the calling task, it becomes a runtime error as a release failure during task cancellation. However, if any task calls a function such as `close` on the same resource before leaving the block, that call returns the failure as `Result.Error`, and the failure is not reported when leaving the block (an exception to "Use of released resources" below). Rationale: The failure is delivered once to a side that can receive it so that it is not missed.

### Use of released resources

[Provisional] A resource value can be returned out of a `with` block or captured in a lambda and thus remain accessible after release. Operating on a released resource is a runtime error (use of a released resource). However, release functions such as `close` are an exception: calling them on an already-released resource does nothing and returns `Result.Ok(())` (except when receiving an unreported failure from a cancelled `close`, as specified in "Release failure" above). The first release has no checking mechanism (such as linear types) to detect this.

[Provisional] A value of a resource type can also be bound without `with`, using a binding statement (`bind` or `shadow`). However, `TaskGroup` cannot be created outside a `with` binding ("Task groups" in [Concurrency](01-11-concurrency.md)). Such a value is not released until the program terminates unless the script releases it with a function such as `close`. Only resources bound by `with` are released when the program stops.
