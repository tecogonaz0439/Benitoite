# Prior art index

## Purpose and scope

Lists the programming languages and language implementations referenced in designing Benitoite, together with the reasons for referencing them. This chapter records which idea in which language each decision derives from.

## Background

This chapter is organized into three parts:

1. **Philosophical influence**: Languages that influenced the overall direction of the language
2. **Language design references**: Languages referenced for individual language-specification decisions such as syntax, type system, effects, and data structures
3. **Language implementation and infrastructure prior art**: Languages and libraries consulted for the language implementation, plugins, and distribution

In addition, prior art for restricting what a script can access is listed in "Permission control and isolation prior art". Among external facts such as language history or author statements, those not verified from primary sources are noted as such in the text (verification is tracked in TODO-009 in docs/todo).

## Specification

### Philosophical influence

#### Perl

Perl is the language that most strongly influenced Benitoite's direction ([Goals and design principles](../00-overview/00-01-goals.md)).

Benitoite inherits the following two philosophies:

- **The three great virtues of a programmer (laziness, impatience, and hubris)**: The origin of Benitoite's motto "Laziness, Impatience, and Hubris — Again". The English spelling follows Perl's `perlglossary` documentation (based on the glossary of *Programming Perl*, 4th edition), which defines laziness, impatience, and hubris as the first, second, and third virtues of a programmer. Before exercising those three virtues, Perl users needed to pay the price of diligence to learn the language, patience to deal with debugging, and humility to doubt their own code. Benitoite shifts that burden onto checking by the language implementation and the LLM that writes code.
- **Make easy things easy and hard things possible**: Adopted as one of the design principles.

Alongside this, it inherits the following areas of strength:

- Treating text processing as a first-class feature of the language (regular expressions, line-oriented processing, string interpolation)
- Ability to run as one-liners
- Usable as glue connecting Unix commands

On the other hand, it does not inherit the following properties:

- Context-sensitive syntax and semantics whose meaning changes with context (scalar context vs. list context, implicit `$_`). Rationale: They cause errors for both LLMs and humans.
- TMTOWTDI (There's more than one way to do it). Rationale: When the author is an LLM, freedom in how to write turns into output variance, making diff inspection and post-change checking harder.

Perl's first version, 1.000, was released by Larry Wall on 1987-12-18 (Perl documentation `perlhist`). Perl's `perl(1)` documentation states that Perl was originally optimized for scanning arbitrary text files, extracting information, and printing reports based on that information, and in the author's opinion combines the best features of sed, awk, and sh.

### Language design references

Languages referenced for individual language-specification decisions are as follows. Results of surveying other languages for individual decisions are recorded in [Language surveys](08-03-language-surveys.md).

| Language | Points referenced | Related chapter |
|---|---|---|
| Python | "There is one way to do it", emphasis on readability, string interpolation (f-strings) | [Goals and design principles](../00-overview/00-01-goals.md) |
| Ruby | Everyday use of higher-order functions via blocks, emphasis on programmer enjoyment | |
| ML / OCaml | Hindley–Milner type inference, algebraic data types, pattern matching (including the `match target with` form), practical impure and strict approach | [Type system](../01-spec/01-06-type-system.md) |
| Haskell | Representing side effects in types | [Effects](../01-spec/01-07-effects.md) |
| Elm | Closed constraints (`number`, `comparable`) for typing operators without type classes, friendly error messages | [Type system](../01-spec/01-06-type-system.md) |
| Rust | Error message format (spans, source excerpts, `help:`), names of functions chaining `Option` and `Result` | [Diagnostics engine](../02-impl/02-10-diagnostics.md) |
| Lua 5 | Register-based bytecode VM | [Bytecode and code generation](../02-impl/02-07-bytecode.md) |
| Clojure | Making persistent data structures the standard | [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md) |
| Gleam | Small typed functional language with an appearance close to mainstream languages | [Syntax](../01-spec/01-02-syntax.md) |
| Koka | Splitting built-in IO into fine-grained effects (`console`, `fsys`, `net`, etc.) with `io` grouping them; user-defined effects and handlers | [Effects](../01-spec/01-07-effects.md) |
| Flix | Splitting built-in IO into fine-grained effects (`FileRead`, `FileWrite`, `Process`, etc.), each with a default handler that can be swapped for another handler in tests | [Effects](../01-spec/01-07-effects.md) |
| Pascal / Ada | `<>` for inequality, logical operators `and`, `or`, `not`, integer division and remainder `div` and `mod` (Pascal); closing blocks with the construct's name (such as Ada's `end if`; Ada syntax has not been verified from primary sources) | [Syntax](../01-spec/01-02-syntax.md) |

### Language implementation and infrastructure prior art

Prior art referenced for implementing the language implementation, plugins, and distribution is listed below. Among these, yaegi, gopher-lua/Tengo/goja, HashiCorp go-plugin, and wazero were referenced when the language implementation was planned to be written in Go.

| Prior art | Reason referenced |
|---|---|
| Babashka (Clojure) | Shell-friendly scripting FP, subset via SCI, single native-image binary, narrowed interop, pods |
| F# (`dotnet fsi`) | Host stdlib integration (though it does not automatically wrap .NET APIs into Option/Result); `MailboxProcessor` (F# facts in this row have not been verified from primary sources) |
| Scala (Ammonite / Scala CLI) | Impure FP + host stdlib + scripting |
| Haskell `turtle`/`shelly` | Process-execution DSL inside IO |
| Racket / Janet | Fast startup, batteries-included stdlib design. Racket is said to have coroutine/parallel thread APIs in addition to threads/places (not verified) |
| Roc (platform) / Gleam | Strict modern FP. The platform as a real example of effect delegation (not generalized) |
| Flix / Koka / Unison | Algebraic effects |
| OCaml 5 | Effect handlers, value restriction |
| yaegi | Go interpreter written in Go, `extract`, GC delegation |
| gopher-lua / Tengo / goja | Scripting languages written in Go (GC delegation, performance reference) |
| HashiCorp go-plugin / Extism / CNI | Plugin boundaries |
| wazero | cgo-free WASM runtime |

### Permission control and isolation prior art

Lists prior art for restricting what a script can access. The first release does not include runtime permission control or an OS sandbox. The prior art listed here serves as reference when considering those mechanisms and the question of whether all paths acting on the outside can pass through the same control ([Security model](../07-quality/07-01-security-model.md); TODO-324 and TODO-148 in docs/todo). The facts listed here were verified on 2026-09-26 from each project's official documentation and repository. The rows for Claude Code's sandbox, Landlock, and opencode's server were verified on 2026-09-29. Because opencode's server is not an isolation case, its Approach column is "—".

Approaches fall into the following three categories:

1. **Confining a child process with OS isolation**: Runs execution in an isolated child process and has the kernel deny operations outside the allowed range. Effective regardless of internal paths in the language implementation, and extends to spawned commands.
2. **Removing external interaction from the language**: The language itself has no IO and touches the outside only through functions or imports supplied by the host.
3. **Runtime permission checking**: The language implementation checks permission for each operation.

These cases serve as reference when considering combining Approach 3 with Approach 1 for server-mode permission control and adding a proxy for communication (TODO-324 and TODO-148 in docs/todo). The first release does not include server mode.

| Prior art | Approach | Reason referenced | Source |
|---|---|---|---|
| Nix | 1 | Executes build steps written as Nix expressions in an isolated environment. Visible to the build are only dependencies in the store and a temporary build directory, etc. On Linux, separates PID, mount, network, IPC, and UTS namespaces (fixed-output builds do not separate the network namespace so they can use the network). On macOS, uses Seatbelt profiles. Enabled by default only on Linux. Turning input declarations into isolation settings resembles the proposal to turn granted permissions into OS restrictions | [`sandbox` in nix.conf](https://nix.dev/manual/nix/latest/command-ref/conf-file.html), [macOS implementation](https://github.com/NixOS/nix/blob/master/src/libstore/darwin/build/darwin-derivation-builder.cc) |
| GNU Guix | 1 | A daemon executes build steps written in Scheme inside an unprivileged chroot. Only the store portions the step depends on and limited system directories enter the chroot. On GNU/Linux, it becomes a container separating mount, PID, network, and other namespaces | [Build Environment Setup](https://guix.gnu.org/manual/en/html_node/Build-Environment-Setup.html) |
| Bazel | 1 | Executes each step isolated with namespaces on Linux and `sandbox-exec` on macOS. Only declared inputs are placed in the working directory, but other files can still be read if their absolute paths are known. It is a mechanism to prevent hidden dependencies rather than a security boundary. Referenced as an example distinguishing isolation strength from purpose | [Sandboxing](https://bazel.build/docs/sandboxing) |
| Codex (OpenAI's agent harness) | 1 | Launches commands run by the agent in a child process isolated with Seatbelt on macOS and bubblewrap on Linux. On Linux, makes the entire filesystem read-only, makes only the writable range writable, and restores `.git` and similar paths within it to read-only. Isolation extends to spawned commands. Referenced for executing scripts in a restricted child process | [Sandboxing](https://learn.chatgpt.com/codex/sandboxing), [Linux sandbox README](https://github.com/openai/codex/blob/main/codex-rs/linux-sandbox/README.md) |
| Starlark | 2 | The language is deterministic and hermetic; by default user code cannot interact with the environment. The host application can supply additional built-in functions that can have side effects | [Starlark specification](https://github.com/bazelbuild/starlark/blob/master/spec.md) |
| Dhall | 2 | A total language whose only external interactions are imports from files, HTTP(S), and environment variables. Expressions imported from remote sources cannot import local files or environment variables | [Safety guarantees](https://docs.dhall-lang.org/discussions/Safety-guarantees.html) |
| Deno | 3 | The runtime allows only operations permitted with `--allow-read` and similar flags. Spawned subprocesses are not bound by Deno's permissions; in particular, allowing `deno` to be launched enables escaping restrictions. The documentation recommends combining with OS isolation for untrusted code. Referenced as an example showing Approach 3 alone cannot control operations beyond spawned commands. It is also a reference for supplementing this weakness with an OS sandbox | [Security and permissions](https://docs.deno.com/runtime/fundamentals/security/) |
| Claude Code's sandbox (sandbox-runtime) | 1 | Isolates commands run by the agent with Seatbelt on macOS and bubblewrap on Linux and WSL2. Network access is checked by destination domain through HTTP and SOCKS5 proxies placed outside the sandbox. Unix sockets are permitted per path on macOS and blocked with seccomp on Linux. Documentation acknowledges that domain fronting cannot be prevented because TLS payloads are not inspected. Referenced for routing communication through a daemon proxy in server mode | [Sandboxing](https://code.claude.com/docs/en/sandboxing), [sandbox-runtime](https://github.com/anthropic-experimental/sandbox-runtime) |
| Linux Landlock | 1 | Filesystem and TCP/UDP port restrictions that an unprivileged process can apply to itself and its descendants. Layered restrictions form an intersection. Restrictable operations grow across kernel versions. Referenced as a candidate mechanism for Linux in server mode | [Landlock](https://docs.kernel.org/userspace-api/landlock.html) |
| opencode server | — | Builds the TUI as a client of a simultaneously launched server. Runs a headless server with `opencode serve` and connects with `attach`. Referenced for separating daemon and client in server mode. Sandboxing is not documented | [Server](https://opencode.ai/docs/server/) |
