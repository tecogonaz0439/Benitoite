# IO modules

## Purpose and scope

Specifies the scope, functions, and effects of the IO modules under `Benitoite.IO` (`Console`, `File`, `Process`, `Clock`, and `Random`). Also covers APIs for launching external commands and running via a shell, as well as the independent `Log` operations and `SourceLocation`.

Modules performing network operations are not placed under `Benitoite.IO` and are specified in [Network modules](03-09-network.md).

In the first release, all modules in this chapter are unofficial modules imported as `import Benitoite.Unofficial.IO.Console` ("Standard modules and unofficial modules (first release)" in [Standard library](03-06-stdlib.md)). This chapter refers to modules by their names without `Unofficial` (`Benitoite.IO.Console`), while import examples use the import name. Usage after importing (`Console.writeLine`, `uses Console.Write`) does not depend on the import name.

## Background

Behavior of functions performing IO and IO failures are specified in [Effects](../01-spec/01-07-effects.md), resource types and `with` in [Resource management](../01-spec/01-10-resources.md), and tasks and waiting for elapsed time in [Concurrency](../01-spec/01-11-concurrency.md). All built-in functions performing IO go through the IO executor ([Library structure](03-01-library-structure.md), [Runtime](../02-impl/02-09-runtime.md)). The standard library namespace and prelude are specified in [Standard library](03-06-stdlib.md).

## Specification

The notation `f(a, b)` in function tables shows functions and their parameters. In actual code, ordinary functions taking multiple arguments are called with named arguments using their declared parameter names.

### Log and SourceLocation

[Decision] Unofficial `Benitoite.Unofficial.Log` and `Benitoite.Unofficial.SourceLocation` are included in the prelude while also permitting explicit `import`. The canonical effect name of `Log` is `Log`, excluded from `IO.All`. Ordinary type and effect rules apply to `Log` declarations and explicit user handlers.

| Type | Declaration |
|---|---|
| `Log.Level` | `Debug` / `Info` / `Warn` / `Error` |
| `Log.Value` | `Text(String)` / `Boolean(Boolean)` / `Integer(Integer)` / `UnsignedInteger(UnsignedInteger64)` / `Float(Float)` |
| `Log.Attribute` | `key: String`, `value: Log.Value` |
| `Log.Record` | `level: Log.Level`, `message: String`, `attributes: List[Log.Attribute]`, `location: SourceLocation.Location` |
| `SourceLocation.Location` | `file: String`, `line: Integer`, `column: Integer` |

[Decision] Operation `Log.emit(record: Log.Record) -> Unit uses Log` passes one record, and `Log.enabled(level: Log.Level) -> Boolean uses Log` queries whether a level is selected. Level `Error` does not imply termination. `Location` is an ordinary public record, so manually constructed locations are also accepted. Position rules for direct calls to `SourceLocation.here() -> SourceLocation.Location` follow "Source location expression" in [Names, scope, and modules](../01-spec/01-03-names-modules.md#source-location-expression).

[Decision] `Log.debug`, `info`, `warn`, and `error` are ordinary functions taking `message: String`, `attributes: List[Log.Attribute]`, and `location: SourceLocation.Location` and emitting a `Record` of the corresponding level. Their return type is `Unit` and their effect is `Log`. Arguments are evaluated as usual; values whose construction is to be avoided are constructed only when `Log.enabled` is true.

[Decision] `Log.ToLogValue[T]` is an ordinary type class with pure method `toLogValue(value: T) -> Log.Value`. `Log.attribute[T: Log.ToLogValue](key: String, value: T) -> Log.Attribute` invokes the conversion once. `String`, `Boolean`, `Integer`, `UnsignedInteger64`, and `Float` convert to `Text`, `Boolean`, `Integer`, `UnsignedInteger`, and `Float`, respectively. `Integer8`/`16`/`32`, `Byte` (`UnsignedInteger8`), and `UnsignedInteger16`/`32` widen to `Integer` (which fits all their values), and `Float32` widens to `Float`. No implicit conversion from arbitrary `Show` is performed.

| Ordinary standard handler | Type and behavior |
|---|---|
| `Log.withAttributes[T, effect E](attributes: List[Log.Attribute], body: function() -> T uses Log, E)` | `-> T uses Log, E`. Prepends shared attributes before each record's attributes, preserving duplicates and location, and re-emits outward. Also queries outward for `enabled` |
| `Log.withTextLogger[T, effect E](minimum: Log.Level, body: function() -> T uses Log, E)` | `-> T uses Console.Write, E`. Handles both operations, writing records at or above `minimum` to stderr in the default format |
| `Log.withSinks[T, effect E](sinks: List[Pair[Log.Level, (function(record: Log.Record) -> Unit uses E)]], body: function() -> T uses Log, E)` | `-> T uses E`. Passes each record at or above each `Pair`'s minimum level once to its sink function in list order |

[Decision] `enabled` in `withSinks` is true if at least one sink accepts the specified level; an empty list returns false and discards all records. If a sink fails or halts, ordinary sequential evaluation applies and subsequent sinks are not called. All three handlers use ordinary `handle` with a single `resume`, preserving outer effects of `body` and sinks. Existing restrictions also apply to capturing resources.

[Decision] The default handler handles only unhandled `Log` operations. `enabled` is true for `Info` and above, and `emit` writes records at `Info` and above to stderr, one record per line. Records intercepted by a user handler are not emitted again. Operations re-emitted from a clause search outside that handler. Declaring `Console.Write` is not required for default output.

The default format is `level=INFO source="app/Main.bnt:12:3" message="done" attr."count"=3`. `level`, `source`, and `message` come first, followed by attributes in list order, preserving duplicate attributes. The full location, message, attribute keys, and string values use the same quoting and escaping as JSON, keeping newlines and control characters on one line. `Boolean` is `true`/`false`, integers are decimal, finite `Float` uses the same round-trippable display as `Float.toString`, and non-finite `Float` is `nan`/`inf`/`-inf`. No timestamp is attached. This single-line format is not JSON.

[Decision] Public pure function `Log.formatRecord(record: Log.Record) -> String` formats one record into a string in the default format above. No trailing newline is added, and the passed level (including `Debug`) is formatted as given. Level filtering and output are the caller's responsibility. Rationale: Allows user sinks to use the same format and escaping as the default logger.

To write multiple records to an open file, capture a `File.Writer` opened once with `with` in the sink function and run the body of `withSinks` inside the same `with`. A text sink passes the result of `Log.formatRecord` to `File.writeLine`. Sink functions are not called after release. A successful write does not guarantee that flushing at release succeeds; write and release failures follow "File" in this chapter.

No standard JSON log format is specified, and the `Log` module does not depend on the `Json` module. For an example converting to JSON on the caller side, see "File and JSON log sinks" in [Benitoite Language Reference](../../reference/benitoite.md#file-and-json-log-sinks) (English).

Per-path runtime authorization is not controlled by combining `File.Writer` with `withSinks`. Before execution, harnesses verify the declared upper bound of effects remaining after handling.

[Decision] Default `emit` and `withTextLogger` share the same formatting routine as `formatRecord` and check the string size limit during formatting as well. Default `emit` passes the line including its newline in one piece to the same stderr buffer as `Console`, using the existing `Console` procedures for waiting, interruption, final flushing, and output failures. A stderr write failure is `R0202` and is not silently discarded.

### Modules and effects

[Decision] Functions performing IO reside in modules under `Benitoite.IO`. Each module declares built-in effects, and IO functions are operations of those effects. However, resource-releasing functions (`File.closeReader` and `File.closeWriter`) are built-in functions with effect `State` rather than operations. Each function's type and behavior are specified in this chapter, and all are implemented as built-in functions except `File.copy` and `Process.command`, which are standard library source functions. When and in what order IO occurs and how IO failures are handled are specified in [Effects](../01-spec/01-07-effects.md), and the task-sleeping semantics of `Clock.sleep` in [Concurrency](../01-spec/01-11-concurrency.md).

| Module | Effect | Functions |
|---|---|---|
| `Benitoite.IO.Console` | `Console.Write` | `Console.write`, `Console.writeLine`, `Console.writeError`, `Console.writeErrorLine` |
| Same as above | `Console.Read` | Functions reading standard input ("Scope of each module" below) |
| `Benitoite.IO.File` | `File.Read` | Functions taking a path to read ("File" below) |
| Same as above | `File.Write` | Functions taking a path to write ("File" below) |
| `Benitoite.IO.Process` | `Process.Environment` | `Process.arguments`, `Process.scriptDirectory`, `Process.workingDirectory`, `Process.environmentVariable` |
| Same as above | `Process.Run` | `Process.run`, `Process.runAttached`, `Process.shell` |
| Same as above | `Process.Exit` | `Process.exit` |
| `Benitoite.IO.Clock` | `Clock.Time` | `Clock.sleep` and functions reading the clock |
| `Benitoite.IO.Random` | `Random.Generate` | Random-number functions ("Scope of each module" below) |

The first release has no runtime permission control, and none of the functions in this chapter check permissions at runtime ("Distinguishing effect types from permission control" in [Effects](../01-spec/01-07-effects.md)). Scripts can perform any operation allowed by the OS permissions of the user who launched the language implementation.

[Provisional] `IOError` and `IOErrorKind` are prelude types; `IOError.message` is specified in [Effects](../01-spec/01-07-effects.md) and implemented as a built-in function. IO failures are returned as `Result.Error`. `Trait.Show` implementations for `IOError` and `NetworkError` live in `Benitoite.Trait`, where `Show.show` returns each type's `message` string directly ("Standard type classes (first release)" in [Standard library](03-06-stdlib.md)). `File.readText` returns `Result.Error` if the file contents are not valid UTF-8.

### Scope of each module

[Provisional] Each module includes the following capabilities; full function lists are specified in the sections below.

| Module | Capabilities |
|---|---|
| `Console` | Writing to standard output and standard error; reading standard input (line by line or in full) |
| `File` | Reading, writing, and appending files; listing directories, existence checks, file metadata, creating/removing/renaming/copying files and directories; resource types for line-by-line reading and writing |
| `Process` | Command-line arguments, environment variables, working directory, starting script's directory; launching external commands, shell execution, exiting with an exit status |
| `Clock` | Current time, measuring elapsed time, waiting for elapsed time |
| `Random` | Integer and floating-point random values, shuffling lists; pure seeded generators producing reproducible sequences |

Time value types are specified in `Benitoite.Time`, and path joining and splitting in `Benitoite.Path` ([Text and data processing](03-08-text-and-data.md)). `Clock` provides only operations that read the clock.

### Common rules

[Provisional] Functions in each module follow these rules:

- Paths are represented as `String`. Relative paths are resolved from the per-run base directory ([Effects](../01-spec/01-07-effects.md)). In CLI `run` and the test runner, the base directory is the working directory when the language implementation was launched ([Script execution and embedding](../02-impl/02-11-embedding.md)). Paths are constructed with functions in `Benitoite.Path`.
- Functions that can fail due to external state return `Result[T, IOError]`. When the OS rejects an operation, `IOErrorKind.PermissionDenied` is returned.
- Text is read and written as UTF-8. If read contents are not valid UTF-8, `Result.Error` with `IOErrorKind.InvalidUTF8` is returned.
- Line splitting splits on LF (U+000A) and strips one trailing CR (U+000D) from each line if present. Remaining characters after the last LF form a final line. Line values exclude line-ending characters. This matches `String.lines` ([Standard library](03-06-stdlib.md)) and applies both to whole-content functions (`File.readLines`, `Console.readAllLines`) and line-by-line functions (`Console.readLine`, `File.readLine`). Line-by-line functions return each line with trailing LF and one preceding CR (if present) stripped; if EOF is reached without LF, remaining characters (with one trailing CR stripped if present) are returned as a line, and the next call returns `Option.None`. The size limit for line-by-line functions ("Single-operation value size limits" in [Runtime](../02-impl/02-09-runtime.md)) counts content length excluding the line ending.
- Durations are represented as `Integer` in milliseconds (matching `Clock.sleep` and `Task.withTimeout`; [Concurrency](../01-spec/01-11-concurrency.md)).
- Functions listing names in a directory sort names lexicographically by UTF-8 bytes, independent of OS order, so directories with identical contents yield identical results.

### Console

[Provisional] Functions in `Benitoite.IO.Console` are as follows:

| Function | Type | Behavior |
|---|---|---|
| `Console.write(text)` | `function(text: String) -> Unit uses Console.Write` | Writes `text` to standard output |
| `Console.writeLine(text)` | `function(text: String) -> Unit uses Console.Write` | Writes `text` and LF to standard output |
| `Console.writeError(text)` | `function(text: String) -> Unit uses Console.Write` | Writes `text` to standard error |
| `Console.writeErrorLine(text)` | `function(text: String) -> Unit uses Console.Write` | Writes `text` and LF to standard error |
| `Console.readLine()` | `function() -> Result[Option[String], IOError] uses Console.Read` | Reads one line from standard input; `Option.None` at EOF |
| `Console.readAll()` | `function() -> Result[String, IOError] uses Console.Read` | Reads all remaining standard input |
| `Console.readAllLines()` | `function() -> Result[List[String], IOError] uses Console.Read` | Reads all remaining standard input and splits into lines |
| `Console.readAllBytes()` | `function() -> Result[Bytes, IOError] uses Console.Read` | Reads all remaining standard input without decoding characters |

- Write functions do not return `Result`; write failures are runtime errors ("IO failures" in [Effects](../01-spec/01-07-effects.md)).
- Read functions continue from the position read so far. Calling `Console.readAll` after reading some lines with `Console.readLine` returns only the remainder.
- Under the test runner, standard input is empty: `Console.readLine` returns `Result.Ok(Option.None)` and `Console.readAll` and similar functions return empty values. Output written to standard output and standard error is captured per test and included in the result ([Script execution and embedding](../02-impl/02-11-embedding.md)).

### File

[Provisional] Functions in `Benitoite.IO.File` taking a path are as follows:

| Function | Type | Behavior |
|---|---|---|
| `File.readText(path)` | `function(path: String) -> Result[String, IOError] uses File.Read` | Reads entire file contents as a string |
| `File.readBytes(path)` | `function(path: String) -> Result[Bytes, IOError] uses File.Read` | Reads entire file contents without decoding characters |
| `File.readLines(path)` | `function(path: String) -> Result[List[String], IOError] uses File.Read` | Reads entire file contents and splits into lines |
| `File.exists(path)` | `function(path: String) -> Result[Boolean, IOError] uses File.Read` | Whether the path target exists; `false` only when absent, `Result.Error` if it cannot be checked |
| `File.info(path)` | `function(path: String) -> Result[File.Info, IOError] uses File.Read` | File metadata; if the final component is a symbolic link, returns metadata of the link itself |
| `File.listDirectory(path)` | `function(path: String) -> Result[List[String], IOError] uses File.Read` | List of entry names (not paths) inside a directory, excluding `.` and `..`, sorted lexicographically by UTF-8 bytes |
| `File.walk(path)` | `function(path: String) -> Result[List[String], IOError] uses File.Read` | List of all files and directories under a directory as relative paths from `path`; does not follow symbolic links to directories |
| `File.canonicalize(path)` | `function(path: String) -> Result[String, IOError] uses File.Read` | Absolute path with symbolic links resolved |
| `File.writeText(path, text)` | `function(path: String, text: String) -> Result[Unit, IOError] uses File.Write` | Creates or replaces a file with contents `text` |
| `File.writeBytes(path, content)` | `function(path: String, content: Bytes) -> Result[Unit, IOError] uses File.Write` | Creates or replaces a file with contents `content` |
| `File.appendText(path, text)` | `function(path: String, text: String) -> Result[Unit, IOError] uses File.Write` | Appends `text` to the end of a file, creating it if absent |
| `File.appendBytes(path, content)` | `function(path: String, content: Bytes) -> Result[Unit, IOError] uses File.Write` | Appends `content` to the end of a file, creating it if absent |
| `File.createDirectory(path)` | `function(path: String) -> Result[Unit, IOError] uses File.Write` | Creates a directory and any missing parent directories; does nothing if the directory already exists |
| `File.remove(path)` | `function(path: String) -> Result[Unit, IOError] uses File.Write` | Removes a file, symbolic link, or empty directory |
| `File.removeTree(path)` | `function(path: String) -> Result[Unit, IOError] uses File.Write` | Removes a directory and everything under it; does not remove targets of symbolic links |
| `File.rename(from, to)` | `function(from: String, to: String) -> Result[Unit, IOError] uses File.Write` | Moves `from` to `to`, replacing an existing file at `to` |
| `File.copy(from, to)` | `function(from: String, to: String) -> Result[Unit, IOError] uses File.Read, File.Write` | Copies the contents of regular file `from` to `to`, replacing `to` if present |

[Decision] Operations taking a checked path are as follows. `R` in the table represents the same range determined from the target argument's type; it is not syntax for users to declare a range variable `R`. `File` imports `Scope` for signatures, but using only `File` and `Scope` does not load `Trait` ("Scope" in [Standard library](03-06-stdlib.md#scope)).

| Operation | Type | Behavior |
|---|---|---|
| `File.readTextIn(path)` | `function(path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]` | Reads entire contents of the stored path as a string |
| `File.readBytesIn(path)` | `function(path: Scope.PathIn[R]) -> Result[Bytes, IOError] uses File.Read[R]` | Reads entire contents of the stored path without decoding characters |
| `File.writeTextIn(path, text)` | `function(path: Scope.PathIn[R], text: String) -> Result[Unit, IOError] uses File.Write[R]` | Creates or replaces the file at the stored path with `text` |
| `File.appendTextIn(path, text)` | `function(path: Scope.PathIn[R], text: String) -> Result[Unit, IOError] uses File.Write[R]` | Appends `text` to the file at the stored path, creating it if absent |
| `File.writeBytesIn(path, content)` | `function(path: Scope.PathIn[R], content: Bytes) -> Result[Unit, IOError] uses File.Write[R]` | Creates or replaces the file at the stored path with `content` |
| `File.appendBytesIn(path, content)` | `function(path: Scope.PathIn[R], content: Bytes) -> Result[Unit, IOError] uses File.Write[R]` | Appends `content` to the file at the stored path, creating it if absent |

[Decision] These six operations use the path stored in a success value of `Scope.checkPathIn` or `Scope.checkPathInAt`, with the same reading, writing, appending, and failure handling as their string entry points. For example, `readTextIn` returns invalid UTF-8 as `IOErrorKind.InvalidUTF8` and does not convert IO failures into `Scope.ScopeError`. Range membership is a static upper bound on path strings, not a mechanism isolating real paths, symlink targets, or special files.

Based and `secrets` ranges `R` can also be passed to all six operations while preserving the same expression in both type and effect. The resolved absolute path held by `At` is passed to the actual operation without re-resolving against `cwd` at IO time.

```text
record Info
  kind: EntryKind
  size: Integer
  modified: Time.Instant
end record

data EntryKind
  RegularFile
  Directory
  SymbolicLink
  Other
end data
```

- `size` in `File.Info` is the byte count, and `modified` is the last modification time (`Time.Instant` from `Benitoite.Time`). `File.Info` and `File.EntryKind` belong to `Benitoite.IO.File` and are used as `File.Info.size(info)`.
- `File.walk` orders results lexicographically by comparing relative paths as UTF-8 byte sequences.
- `File.createDirectory` returns `IOErrorKind.AlreadyExists` if a regular file exists at the path. `File.remove` returns `IOErrorKind.DirectoryNotEmpty` for a non-empty directory.
- [Provisional] `File.copy` is a standard library source function calling `File.readBytes` and `File.writeBytes`. Because it reads the entire contents into a single `Bytes` value, the maximum copyable file size is 2^30 bytes (1 GiB); larger files halt with resource exhaustion just like `File.readBytes` ("Single-operation value size limits" in [Runtime](../02-impl/02-09-runtime.md)).

[Provisional] Resource types `File.Reader` and `File.Writer` are provided for reading and writing files line by line or in fixed-size chunks ([Resource management](../01-spec/01-10-resources.md)).

| Function | Type | Behavior |
|---|---|---|
| `File.openReader(path)` | `function(path: String) -> Result[File.Reader, IOError] uses File.Read` | Opens a file for reading |
| `File.readLine(reader)` | `function(reader: File.Reader) -> Result[Option[String], IOError] uses File.Read` | Reads one line; `Option.None` at EOF |
| `File.readChunk(reader, maximumBytes)` | `function(reader: File.Reader, maximumBytes: Integer) -> Result[Option[Bytes], IOError] uses File.Read` | Reads up to `maximumBytes` bytes; `Option.None` at EOF |
| `File.closeReader(reader)` | `function(reader: File.Reader) -> Result[Unit, IOError] uses State` | Closes the reader |
| `File.openWriter(path, mode)` | `function(path: String, mode: File.WriteMode) -> Result[File.Writer, IOError] uses File.Write` | Opens a file for writing; `WriteMode.Replace` creates or truncates, `WriteMode.Append` appends to the end |
| `File.write(writer, text)` | `function(writer: File.Writer, text: String) -> Result[Unit, IOError] uses File.Write` | Writes `text` |
| `File.writeLine(writer, text)` | `function(writer: File.Writer, text: String) -> Result[Unit, IOError] uses File.Write` | Writes `text` and LF |
| `File.writeChunk(writer, content)` | `function(writer: File.Writer, content: Bytes) -> Result[Unit, IOError] uses File.Write` | Writes `content` |
| `File.closeWriter(writer)` | `function(writer: File.Writer) -> Result[Unit, IOError] uses State` | Flushes written contents and closes |

```text
data WriteMode
  Replace
  Append
end data
```

- Release when bound by `with` performs the same processing as `File.closeReader` for `File.Reader` and `File.closeWriter` for `File.Writer`. `File.closeReader` and `File.closeWriter` are built-in functions with effect `State` rather than `File.Read`/`File.Write` operations, so handlers cannot handle them. The effect of release is `State` ([Resource management](../01-spec/01-10-resources.md)).
- Operations on a released `File.Reader` or `File.Writer` are runtime errors (use of a released resource; "Use of released resources" in [Resource management](../01-spec/01-10-resources.md)).
- If `maximumBytes` of `File.readChunk` is less than 1, it is a runtime error.
- [Decision] A `File.Writer` whose write (including an intermediate flush) fails enters a failed state and discards remaining buffered data. Subsequent calls to `File.write`, `File.writeLine`, and `File.writeChunk` write nothing and return the recorded `IOError` including its kind. `File.closeWriter` and `with` release close without flushing and return the same failure message as recorded, except that the kind returned by `File.closeWriter` is `IOErrorKind.Other`. Accordingly, even if a write's `Result.Error` was handled, releasing when leaving the `with` block becomes a release failure (runtime error); to handle it, call `File.closeWriter` at the end of the block and inspect the result ("Release failure" in [Resource management](../01-spec/01-10-resources.md)). Rationale: Prevents retrying remaining data after a failure so scripts never lose track of how much was written.
- [Decision] OS close errors when closing `File.Reader` or `File.Writer` are discarded by `File.closeReader`, `File.closeWriter`, and `with` release alike. `File.closeWriter` reports only flush failures and recorded write failures. Rationale: Rust's standard library provides no safe API for receiving close results, and [`File`'s `Drop`](https://doc.rust-lang.org/std/fs/struct.File.html) discards close errors.
- When a `File.Writer` bound with a binding statement and never released is dropped at the end of execution, unflushed contents are not flushed ("Resource tracking" in [Runtime](../02-impl/02-09-runtime.md)).

```text
import Benitoite.Unofficial.IO.File

function countLines(path: String) -> Result[Integer, IOError] uses File.Read, State
  with reader = try File.openReader(path) or return do
    return countFrom(reader: reader, count: 0)
  end with
end function

function countFrom(reader: File.Reader, count: Integer) -> Result[Integer, IOError] uses File.Read
  return match try File.readLine(reader) or return with
    case Option.Some(_) -> countFrom(reader: reader, count: count + 1)
    case Option.None -> Result.Ok(count)
  end match
end function
```

### Process

[Provisional] Functions in `Benitoite.IO.Process` are as follows:

| Function | Type | Behavior |
|---|---|---|
| `Process.arguments()` | `function() -> List[String] uses Process.Environment` | Sequence of command-line arguments ([Effects](../01-spec/01-07-effects.md)) |
| `Process.scriptDirectory()` | `function() -> String uses Process.Environment` | Absolute path of the starting script's directory |
| `Process.environmentVariable(name)` | `function(name: String) -> Result[Option[String], IOError] uses Process.Environment` | Environment variable value; `Option.None` if undefined |
| `Process.pathBases()` | `function() -> Scope.PathBases uses Process.Environment` | Issues an opaque value holding per-run fixed path bases and `secrets`; not an effect operation |
| `Process.workingDirectory()` | `function() -> Result[String, IOError] uses Process.Environment` | Absolute path of the working directory |
| `Process.command(program: program, arguments: arguments)` | `function(program: String, arguments: List[String]) -> Process.Command` | Creates a `Process.Command` with the default values below; pure function |
| `Process.run(command)` | `function(command: Process.Command) -> Result[Process.Output, IOError] uses Process.Run` | Launches a command, waits for it to finish, and returns collected standard output and standard error |
| `Process.runAttached(command)` | `function(command: Process.Command) -> Result[Integer, IOError] uses Process.Run` | Launches a command with standard input, output, and error connected to the script's, waits for completion, and returns exit status |
| `Process.shell(commandLine)` | `function(commandLine: String) -> Result[Process.Output, IOError] uses Process.Run` | Passes a string to the shell to run and returns results like `Process.run` |
| `Process.exit(code)` | `function[T](code: Integer) -> T uses Process.Exit` | Terminates execution with exit status `code`; never returns to caller |

[Decision] `Process.pathBases` is an ordinary built-in function and cannot be handled by `Process.Environment` operation clauses. Path base values are fixed at execution start and are not re-read from the OS or environment variables on each call. Because `Process.Environment` includes this issuance, it remains outside a handler even if `arguments`, `scriptDirectory`, `workingDirectory`, and `environmentVariable` are all handled.

```text
record Command
  program: String
  arguments: List[String]
  workingDirectory: Option[String]
  environment: Map[String, String]
  input: Option[String]
end record

record Output
  exitCode: Integer
  standardOutput: String
  standardError: String
end record
```

- `Process.command(program: program, arguments: arguments)` sets `workingDirectory` to `Option.None` (use base directory), `environment` to an empty map (pass the script's environment variables unchanged), and `input` to `Option.None` (pass nothing to standard input). Use record update (`Process.Command(..cmd, workingDirectory: Option.Some("./sub"))`) to change other fields.
- The base directory follows "Common rules" above. When `workingDirectory` specifies a relative path, it is resolved from the base directory.
- When `program` is a relative path containing `/` (such as `./tool`), it is resolved to an absolute path from the child's working directory (resolved `workingDirectory`, or the base directory if `Option.None`) before launching, launching the same file as `cd dir && ./tool` in a shell. Names containing no `/` are searched in the `PATH` environment variable.
- Entries in `environment` are added to the script's environment variables or override variables of the same name. However, if any explicitly specified name starts with `DYLD_` or `LD_` (ASCII case-insensitively), `Process.run` and `Process.runAttached` return `Result.Error(IOError)` before spawning the child. `IOError.kind` is `InvalidInput`, and the message includes only the lexicographically first forbidden original name and excludes its value. Empty values, overwriting with the same value, lowercase names, and `LD_RUN_PATH` read by build tools are also rejected. No Unicode normalization is performed. Rationale: Keeps acceptance of explicit loader variables uniform across callers and OSes.
- [Decision] Existing invalid-input checks (NUL, empty variable name, `=` in name, etc.) run before forbidden-name checks. Forbidden names are rejected before path absolutization and child spawning. No new diagnostic code or dedicated exit status is added, letting callers handle failure as a value.
- [Decision] Environment variables inherited from the parent are neither modified nor stripped even if their names are forbidden; `Process.shell` also continues inheriting them. Neither a way to clear inherited environment variables passed to children nor a distinct type for secret values such as API keys or passwords is provided. This input rule applies identically on Windows, though it does not guarantee control over all Windows DLL search behavior. Settings via `env` or a shell, pre-launch environment setup, `PATH`, program configuration, and grandchild process actions are not restricted ("Division of responsibilities with harnesses" in [Security model](../07-quality/07-01-security-model.md#division-of-responsibilities-with-harnesses)).
- If the command to launch is not found, `IOErrorKind.NotFound` is returned. A command exiting with a non-zero exit status still returns `Result.Ok`; inspect exit status via `exitCode`.
- In `Process.run` and `Process.shell`, if collected output is not valid UTF-8, `IOErrorKind.InvalidUTF8` is returned.
- [Decision] `Process.run` and `Process.shell` read standard output and standard error until EOF. Even after the child exits, if a grandchild process spawned by the child keeps them open, the call does not return. The same holds for `Process.runAttached` in the test runner (which captures output), but not for CLI `run`'s `Process.runAttached` (which does not capture output). `Task.withTimeout` can bound wait time, but timing out does not stop the launched process. Rationale: Reads until EOF so child output is not missed, waiting for both child exit and output collection just like [`Command::output`](https://doc.rust-lang.org/std/process/struct.Command.html#method.output).
- [Decision] When `input` is `Option.Some` in `Process.run` or `Process.runAttached`, if the child exits without reading all input and writing to its standard input fails (writing to a pipe with no reader, Rust's `std::io::ErrorKind::BrokenPipe`), it is not treated as an error; input is treated as finished at what was written, returning `Result.Ok` with the child's exit status and collected output.
- [Decision] On Unix, `exitCode` for a command terminated by a signal is 128 plus the signal number, matching the exit status a POSIX shell assigns to signal-terminated commands. Because Rust's standard library returns no exit code in this case (`ExitStatus::code()` is `None`), the language implementation computes it from the signal number (`ExitStatusExt::signal()`).
- [Decision] On Unix, `Process.shell` runs the string via `/bin/sh -c`. The `/bin/sh` implementation varies by OS and configuration: on macOS `/bin/sh` runs as bash, dash, or zsh depending on configuration, while on Debian `/bin/sh` is dash. A string passed to `Process.shell` therefore needs to stay within POSIX `sh`. The bundled Agent Skill instructs agents to write them accordingly ([Agent Skills support](../06-tooling/06-06-agent-skills.md)).
- `code` for `Process.exit` must be between 0 and 255 inclusive; values outside this range are runtime errors. Before exiting, open `with` resources are released ([Resource management](../01-spec/01-10-resources.md)) and output is flushed.
- In CLI `run`, `Process.exit` terminates the language implementation process. In the test runner, it does not terminate the language implementation process; it ends only that run and reports the test as failed ([Script execution and embedding](../02-impl/02-11-embedding.md)).
- Standard IO of a command launched by `Process.runAttached` connects to the same destinations as the script's standard IO (in the test runner, empty input and that run's output capture destination). However, if `input` in `Process.Command` is `Option.Some`, that string is fed as the child's standard input; standard output and standard error still connect to the script's destinations regardless of `input`.
- In the test runner's `Process.runAttached`, the language implementation collects the child's standard output and standard error and writes them to that run's output destination after the child finishes. If collected output is not valid UTF-8, invalid byte sequences are replaced with U+FFFD rather than returning `IOErrorKind.InvalidUTF8`. Collected output is subject to the same size limit as `Process.run` and `Process.shell`: if either standard output or standard error exceeds 2^30 bytes, execution halts with resource exhaustion ("Single-operation value size limits" in [Runtime](../02-impl/02-09-runtime.md)).

[Decision] `try e or die` calls this existing `Process.exit` with exit status 1, recording the cause, optional message, and source span in the termination result. Because the host reports after final output flushing, the only additional effect is `Process.Exit`, not `Console.Write`. The operation name and arguments passed to language handlers are identical to ordinary `exit`, and reports for handled calls are discarded. Use `Process.exit(code)` for arbitrary exit statuses ("Termination action on failure" in [Error handling](../01-spec/01-09-errors.md#termination-action-on-failure)).

### Clock

[Provisional] Functions in `Benitoite.IO.Clock` are as follows:

| Function | Type | Behavior |
|---|---|---|
| `Clock.now()` | `function() -> Time.Instant uses Clock.Time` | Current time; millisecond precision, so the lowest 6 digits of `unixNanoseconds` are 0 |
| `Clock.localOffsetMinutes()` | `function() -> Integer uses Clock.Time` | Local UTC offset in minutes at the current time (east positive) |
| `Clock.monotonicMilliseconds()` | `function() -> Integer uses Clock.Time` | Value for measuring elapsed time; starting point is unspecified and never decreases within a run |
| `Clock.sleep(milliseconds)` | `function(milliseconds: Integer) -> Unit uses Clock.Time` | Suspends the calling task ([Concurrency](../01-spec/01-11-concurrency.md)) |

- `Time.Instant` is a type in `Benitoite.Time` ([Text and data processing](03-08-text-and-data.md)).
- When the local UTC offset cannot be obtained from the OS (such as in a minimal container without time-zone settings), `Clock.localOffsetMinutes` returns 0 rather than a runtime error or `IOError`.
- Within the same process, system time-zone changes appear in `Clock.localOffsetMinutes` with up to a 5-minute delay ("Rust crates used" in [Library structure](03-01-library-structure.md#rust-crates-used)).
- Measure elapsed time by taking the difference of two `Clock.monotonicMilliseconds` values. Do not use `Clock.now` for elapsed time because the OS clock can jump backward on adjustment.

### Random

[Provisional] Functions in `Benitoite.IO.Random` are as follows:

| Function | Type | Behavior |
|---|---|---|
| `Random.integer(low, high)` | `function(low: Integer, high: Integer) -> Integer uses Random.Generate` | Integer >= `low` and < `high` |
| `Random.float()` | `function() -> Float uses Random.Generate` | Float >= 0.0 and < 1.0 |
| `Random.boolean()` | `function() -> Boolean uses Random.Generate` | `true` or `false` |
| `Random.shuffle(xs)` | `function[T](xs: List[T]) -> List[T] uses Random.Generate` | List with elements shuffled |
| `Random.choose(xs)` | `function[T](xs: List[T]) -> Option[T] uses Random.Generate` | One element; `Option.None` if empty |
| `Random.fromSeed(seed)` | `function(seed: Integer) -> Random.Generator` | Creates a generator from a seed; pure function |
| `Random.nextInteger(generator, low, high)` | `function(generator: Random.Generator, low: Integer, high: Integer) -> Pair[Integer, Random.Generator]` | Integer >= `low` and < `high`, and the next generator |
| `Random.nextFloat(generator)` | `function(generator: Random.Generator) -> Pair[Float, Random.Generator]` | Float >= 0.0 and < 1.0, and the next generator |
| `Random.shuffleWith(generator, xs)` | `function[T](generator: Random.Generator, xs: List[T]) -> Pair[List[T], Random.Generator]` | Shuffled list and the next generator |

- `Random.integer` and `Random.nextInteger` are runtime errors if `high` <= `low`.
- `Random.Generator` is an opaque type and not an equality type. Generator functions are pure functions with no effects, returning identical values from the same generator.
- The generator algorithm expands the seed with SplitMix64 and produces values with xoshiro256**. The conversion steps into target ranges are also fixed by the specification so the same seed yields the same sequence across language implementation versions. Below, x is the next 64-bit unsigned value returned by xoshiro256**:
  - The seed is reinterpreted as an unsigned 64-bit two's-complement value and fed to SplitMix64; the next 4 consecutive outputs of SplitMix64 form the xoshiro256** state. The hidden generator for `Random.Generate` is seeded with a 64-bit value from OS randomness.
  - Integer >= `low` and < `high`: compute width n = high − low as unsigned 64-bit. If x < 2^64 − (2^64 mod n), yield low + (x mod n); otherwise retry with the next x.
  - Float >= 0.0 and < 1.0: shift x right by 11 bits and multiply by 2^−53.
  - Boolean: `true` if the most-significant bit of x is 1.
  - Shuffling (`Random.shuffle`, `Random.shuffleWith`): for a list of length m, decrementing i from m − 1 down to 1, generate an integer j (0 <= j < i + 1) by the integer procedure above and swap elements at positions i and j.
  - Choosing an element (`Random.choose`): generate an integer >= 0 and < m by the procedure above and return the element at that position. On an empty list, x is not consumed.
- Operations of `Random.Generate` (`Random.integer`, etc.) use a hidden generator seeded from OS randomness at execution start. In tests, `Random.Generate` can be handled with a handler to fix values ("User-defined effects and handlers (first release)" in [Effects](../01-spec/01-07-effects.md)).

### Mapping between IOErrorKind and functions

`IOErrorKind` carries `@extensible`, so matching outside the standard library obeys the rules in "Extensible types" in [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md#extensible-types).

[Provisional] The main `IOErrorKind` values ([Error handling](../01-spec/01-09-errors.md)) that functions in each module can return are as follows. Any function can return `IOErrorKind.PermissionDenied` or `IOErrorKind.Other`.

| `IOErrorKind` | Main functions returning it |
|---|---|
| `NotFound` | `File` functions taking a path (except `File.exists`), `Process.run`, `Process.runAttached` (command not found) |
| `AlreadyExists` | `File.createDirectory` (a file exists at the path) |
| `IsDirectory` | `File` functions reading/writing file contents and `File.copy` (path points to a directory), `File.rename` (`from` is a file and `to` is a directory) |
| `NotDirectory` | `File.listDirectory`, `File.walk`, `File.removeTree`, paths where an intermediate component is a file |
| `DirectoryNotEmpty` | `File.remove` |
| `InvalidUTF8` | Text-reading functions, `Process.environmentVariable`, `Process.workingDirectory`, `Process.run`, `Process.shell`, and `File` functions returning names or paths (`File.listDirectory`, `File.walk`, `File.canonicalize` when returned names or paths are not valid UTF-8) |
| `InvalidInput` | Invalid arguments such as a path containing NUL, or names starting with `DYLD_` or `LD_` (ASCII case-insensitively) explicitly passed in `Command.environment` of `Process.run` or `Process.runAttached` |

### External commands and the shell

[Provisional] APIs for launching external commands directly and APIs for having a shell interpret a string are kept separate.

- Launching external commands (`Process.run`, `Process.runAttached`) explicitly specifies the command, argument list, working directory, and environment variables, launching without going through a shell. No word splitting or wildcard expansion is performed on arguments.
- Shell execution (`Process.shell`) passes a string to the system shell to interpret. Its effect is `Process.Run`. What gets executed is unknown until runtime and cannot be read from types.
- [Provisional] Syntactic or semantic compatibility with POSIX `sh` is not a goal.

Operations performed inside a launched command lie outside the language implementation's checking ("Division of responsibilities with harnesses" in [Security model](../07-quality/07-01-security-model.md)).

