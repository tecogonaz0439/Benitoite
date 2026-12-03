# Security model

## Purpose and scope

This chapter specifies the scope of guarantees that the language implementation declares to users. It covers the threat model assumed by those guarantees, what effects and handlers each guarantee, what they do not guarantee, the conditions under which the guarantees hold, and the division of responsibilities with harnesses that run Agent Skills.

The first release guarantees only static checking of effects and has neither runtime permission control nor an OS sandbox. Isolation is delegated to the side that starts the language implementation (a harness sandbox, container, or OS permissions). Running the language implementation as a server (server mode) and the runtime permission control, OS sandbox, authentication, and audit logging added there are not included in the first release. Packages and external functions were added afterward as experimental features; this chapter specifies their guarantees as well.

## Background

Rules for effects and handlers are specified in [Effects](../01-spec/01-07-effects.md). "Placement of effects and permissions" in [Architecture overview](../00-overview/00-02-architecture.md) treats static tracking of effects, handlers, and runtime permission control as separate mechanisms. High-impact operations are restricted through effects rather than capability values. This chapter treats static tracking (effects) and runtime permission control separately ([Goals and design principles](../00-overview/00-01-goals.md)).

"Guarantee" in this chapter assumes that the language implementation is implemented according to the rules. Violations of guarantees caused by internal errors in the language implementation are addressed in [Compiler testing strategy](07-03-compiler-testing.md).

## Specification

### Threat model

[Decision] The guarantees in this chapter assume the following threat model. A threat model specifies which parties are trusted, what is protected, and where the trust boundary lies. Guarantees are limited to the scope of these assumptions.

#### Parties

| Party | Trusted | Assumed behavior |
|---|---|---|
| User | Trusted | Decides the task to perform and the operations permitted to the script |
| Coding agent (LLM and the harness running it) | Untrusted | Writes and runs scripts according to user instructions, but can make mistakes. Can follow instructions embedded in documents or web pages it reads (prompt injection) and attempt operations intended by an attacker |
| Script | Untrusted | Written primarily by an LLM, and can contain operations differing from the user's intent or operations injected by an attacker |
| Dependency package (local path directory) | Untrusted | Like a script, can contain operations differing from the user's intent. Contents are not verified unless `hash` is written; even when written, modification between verification and loading is not prevented |
| External-function component | Untrusted | Can contain invalid binaries or contents requiring large amounts of time and memory to compile. Even `check` compiles it with Cranelift |
| External inputs received by scripts (files, HTTP requests, external command output, environment variables) | Untrusted | Can contain malformed or malicious content |
| Other OS users on the same machine | Untrusted | Access to the user's files and processes is prevented by OS user isolation |
| Language implementation, crates it depends on (including Wasmtime), and the OS | Trusted | Assumed to operate according to the rules. Attacks exploiting bugs in them are outside the guarantees ("Division of responsibilities with harnesses" below) |

#### Assets to protect

- User files, especially those containing secrets (SSH keys, service credentials, and the like).
- Keeping externally acting operations (writing files, launching external commands, network communication) within what the user permits.

#### Trust boundary

[Decision] The trust boundary of the first release lies solely between the side that starts the language implementation (harness sandbox, container, or OS permissions) and the language implementation and script running inside it. The language implementation performs all script operations within the user's OS permissions. Effect checking shows before execution what kinds of operations a script can perform, but is not a boundary that stops operations by an untrusted script.

[Decision] When matching external-function declarations, untrusted components are compiled with Cranelift without instantiating them. The only limit on the compilation cost of the original component is the 256 MiB file-size cap. Boundary type expansion is capped at depth 100, 100,000 occurrences per root, and 1,000,000 total per check; adapter preparation is capped at 4,000,000 traversals per declaration; and generated adapter output is capped at 16 MiB excluding the original input. When computing package hashes, included files also have a 128 MiB total cap. Because no limits are set on compilation time or host memory usage, checking a malicious component can stall the language implementation for a long time or exhaust memory. Isolating resources during checking is also delegated to the side that starts the language implementation. Rationale: Current matching uses the compile-per-check method specified in [External functions](../03-interop/03-10-external-functions.md).

### What each mechanism guarantees

[Provisional] Including external functions and packages added after the first release alongside effects and handlers, declared guarantees are limited to the scope of the following table. A script can perform every operation permitted by the OS permissions of the user who started the language implementation.

| Mechanism | Guaranteed | Not guaranteed |
|---|---|---|
| Effects | Calling a function whose type's effects do not include built-in effect X does not cause the language implementation to perform an X operation. A function with empty effects (a pure function) performs no externally acting operations (IO or network operations). Scoped atoms represent static upper bounds on operation targets. For paths, those bounds are interpreted under the fixed per-run path bases and secret ranges (σ, the `PathEnv` specified in [Runtime](../02-impl/02-09-runtime.md#fixing-path-bases-and-preparing-execution)) | Unscoped atoms (`Top`) do not narrow targets. Even scoped atoms do not guarantee agreement between operation targets and underlying entities, operation authorization, or restrictions on content flow. `uses IO.All` permits `Top` for each grouped effect |
| Handlers | A handler only replaces handled operations with another computation, and the effects of its clause bodies appear in the type of the function containing `handle`. Thus using handlers does not break the effect guarantees above | That the computation substituted by a handler behaves the same as the original operation |
| External functions | Restricted to import-free WASM components. Functions whose declared types include external types are typed with `State`, and all others as pure functions; they perform no externally acting operations. Adapter memory and generated traversals are also included in Store limits, fuel, and interruption | Correctness of computed results or normal return. Results of functions using external types can depend on collection timing when a guest holds shared state. A stateful instance's linear memory limit is cumulative over its lifetime. Computations reaching the fuel limit halt. Transfer and construction budgets are logical quantities and do not guarantee a process-wide memory cap |
| Packages | A package's effects appear in the types of its public functions and are included in the caller's effect checking. Built-in operations reachable from `main` appear in its `uses`. Dependencies declaring `hash` have their contents verified on every load | That contents of dependencies without `hash` have not changed, correctness of computed results, or agreement between operation targets and underlying entities. External modification between hash verification and loading |

Effects are verified by checking before execution. The upper bounds on operation targets represented by scoped atoms hold only under the conditions below and within trusted implementations. Information-flow control is a mechanism that restricts flows of information (including implicit flows) in a program based on confidentiality or integrity policies on values, and is not implemented by the language implementation.

[Decision] The six `File.*In` operations use `R` obtained from the target argument `Scope.PathIn[R]`'s type in `File.Read[R]` or `File.Write[R]` and pass the same path string retained in the success value to the actual operation. The static range is an upper bound on that path string and does not guarantee isolation of real paths, symlink targets, or special files, nor operation authorization or success. Legacy string-based `File` entry points remain `Top`. Even when a complete handler eliminates the original effect, IO effects performed by its clauses on other paths remain visible outside ([IO modules](../03-interop/03-07-io-modules.md#file)).

[Decision] `At` resolves dynamic conditions, targets, and static indices using `σ` held by the passed `PathBases`, succeeding only when the same target belongs to both conditions. Static covering preserves path base names and does not equate path bases on the ground that they resolve to the same path at runtime. An unbound required static path base yields `R0302` before entry execution starts, and a dynamic resolution failure yields `At`'s `Error`; neither substitutes `cwd` or `Top` for the path base. Success guarantees only syntactic path membership under the fixed path base and does not restrict underlying file entities, symlink targets, post-check external modifications, or read/write authorization. `Process.Environment`, which issues `PathBases`, is not subtracted even by a handler covering all operations.

Paths registered by the launcher determine runtime path bases. Missing required bases yield R0302 before VM startup. Registration, fixing paths, and preflight reports do not grant permission or provide isolation. Even when a missing secrets-tree trunk can be registered, these mechanisms do not guarantee underlying file identity, prevent later changes, or grant read or write access. Isolation remains the responsibility of the harness and OS.

[Decision] `Refinement.check` checks the outer predicate of the expected type against the actual value and puts the same value in `Ok` only when it evaluates to true. Before returning the result of an external function, all nested refinements of its declared type are checked, halting with `R0602` if unsatisfied or unevaluable. These check conformance to declared type conditions and do not guarantee alignment with intent, external operation authorization, termination, or content information flow. Runtime refinement checking is distinct from runtime permission control.

[Decision] Pure `Http.checkRequestIn` extracts the effective host and port from the passed request's URL and checks membership against the explicit condition. The success value retains the same request record and endpoint, and `Http.requestInValue` returns that same record. `Top` is not a reason to skip dynamic checking. This check does not guarantee operation authorization, DNS resolution targets, network address or port translation (such as NAT64), communication success, or restrictions on transmitted content. Because endpoint ranges exclude scheme, they also do not guarantee restriction to a fixed origin ([Network modules](../03-interop/03-09-network.md#client)). Updating a projected record does not alter the original success value, and changing the URL requires re-checking.

[Decision] During HTTPS certificate verification, the OS can fetch intermediate certificates (AIA `caIssuers`) or revocation information (such as OCSP) from other destinations. This is standard behavior and is treated like DNS queries as secondary OS communication ([RFC 5280 §4.2.2.1](https://www.rfc-editor.org/rfc/rfc5280.html#section-4.2.2.1)). On macOS `SecTrust`, network fetching of missing intermediate certificates under the SSL policy is enabled by default, and trust evaluation can also involve communication for revocation checks (source: macOS 27.0 SDK `System/Library/Frameworks/Security.framework/Headers/SecTrust.h`, lines 260–289 `SecTrustSetNetworkFetchAllowed`/`SecTrustGetNetworkFetchAllowed`, lines 405–425 `SecTrustEvaluateWithError`). The Apple implementation of `rustls-platform-verifier 0.7.1` used by pinned `ureq 3.4.2`'s `PlatformVerifier` does not disable this fetching, and OS fetches bypass `ureq`'s resolver and proxy settings ([verifier implementation](https://docs.rs/crate/rustls-platform-verifier/0.7.1/source/src/verification/apple.rs)). Static endpoint ranges do not guarantee the destinations of these secondary communications any more than DNS resolution targets.

[Decision] `Http.sendIn` reads the retained request and endpoint, verifies the effective host/port of the outgoing URI and any explicit `Host` header, and performs neither redirects nor automatic connections to environment proxies; 3xx responses are returned as responses. The unit of target observation is one endpoint to which the program connects (the retained endpoint before DNS and OS translation). Secondary OS communication for DNS queries and TLS certificate verification is excluded from this observation. The number of connection attempts to multiple addresses obtained from name resolution and the address family of the socket peer are also separate from this single-target accounting. Legacy `Http.send` retains automatic following, and merely projecting a checked request to pass to the legacy entry point does not keep the program's connected endpoint to one.

[Decision] IPv4-mapped IPv6 addresses (`::ffff:0:0/96`) are rejected during target checking. They represent IPv4 nodes in the socket API ([RFC 4291 §2.5.5.2](https://www.rfc-editor.org/rfc/rfc4291.html#section-2.5.5.2), [RFC 3493 §3.7](https://www.rfc-editor.org/rfc/rfc3493.html#section-3.7)) and are separated from the behavior of network-deployed translators. Neither the NAT64 well-known prefix `64:ff9b::/96` nor per-network prefixes are additionally rejected, and agreement between a checked IPv6 endpoint and a translated IPv4 destination is not guaranteed ([RFC 6052 §2](https://www.rfc-editor.org/rfc/rfc6052.html#section-2), [RFC 6146 §1.2.1](https://www.rfc-editor.org/rfc/rfc6146.html#section-1.2.1)). IPv4-compatible IPv6 addresses are deprecated and not required of new implementations, so they are not included in the same additional rejection as IPv4-mapped forms ([RFC 4291 §2.5.5.1](https://www.rfc-editor.org/rfc/rfc4291.html#section-2.5.5.1)). Direct inputs keep the existing canonical-form requirement.

[Decision] `--allow-effects` on `run` and `test` checks before execution whether the declared upper bound of each checked target is included in the allowed set of built-in effects. Insufficiency is rejected with E0512 and exit status 2, and bounded `test` starts no test until preparation succeeds for all entry points. `run` compiles the checked program that was matched, and `test` retains the matched and compiled artifacts and executes them directly. Rationale: Keeps the checked contract aligned with the executed artifact and prevents earlier tests from performing external operations before a later entry point is rejected. Arguments and start conditions are specified in [CLI](../06-tooling/06-01-cli.md#pre-execution-effect-bound-checking).

Source identity between an inspection report and a subsequent run is not guaranteed. Report hashes do not pin execution inputs, and even when passing the report's set as the allowed set, execution proceeds if the newly checked contract fits within it. Changing write targets or contents while keeping the same `File.Write`, or changing the launched command while keeping the same `Process.Run`, cannot be rejected. Even in bounded `test`, a single-point snapshot excluding changes between per-entry preparations is not guaranteed. This static check is not a substitute for runtime permission control or isolation.

[Decision] Exit and host failure reporting from `try e or die` fall under `Process.Exit` and do not require `Console.Write`. If a handler replaces the exit operation, default exit and reporting do not occur, and the handled cause is not carried over to a later exit. Pure messages and `Show` also carry no termination guarantee, and type and effect checking do not guarantee that execution reaches `die`, that the result matches intent, or that external operations succeed. Cancellation and resource release do not roll back external operations already performed ([Error handling](../01-spec/01-09-errors.md#termination-action-on-failure)).

[Decision] Releasing a resource carries effect `State` for every resource type and cannot be handled by a handler. Releasing `File.Writer` flushes written contents, and releasing `Http.Exchange` sends a 500 status response if no response has been sent. These complete operations performed on an already-open resource and are not counted as "an X operation" in the table above. Consequently, even a function with only `uses State` can cause the language implementation to perform that flush or response when it releases a received resource.

[Decision] High-impact operations (launching external commands, exiting the process, writing files) are restricted by the `Process.Run`, `Process.Exit`, and `File.Write` effects ("High-impact operations (first release)" in [Effects](../01-spec/01-07-effects.md)). Because a lambda's effects appear in the lambda's type, any function taking a lambda that performs a high-impact operation also carries that effect in its type (for functions with effect variables, it appears in the caller's type). Whether a function can perform high-impact operations is visible from its type.

[Decision] Scripts do not declare permissions. What users review before execution are the effects in `uses` of `main` (or test functions in tests; "Pre-execution confirmation" in [Agent Skills support](../06-tooling/06-06-agent-skills.md)). Because modules declaring built-in effects cannot be imported under an alias with `as`, built-in effect names appearing in `uses` (such as `Console.Write` and `File.Write`) directly represent the operations that can be performed ("Modules and imports (first release)" in [Names, scope, and modules](../01-spec/01-03-names-modules.md)).

[Decision] In tests, built-in operations are substituted by handlers. Operations handled by a handler are not performed by the language implementation. Substitution does not add effects to the script.

### Conditions for guarantees to hold

[Provisional] For effects to hold as a guarantee, all three of the following conditions are required.

1. User code cannot perform an operation without passing type checking (there is no way to perform a built-in operation without its effect appearing in the type).
2. There is no path to obtain a reference to a resource outside what is permitted.
3. External operations requested by the program go through the same control point (the IO executor). Secondary OS communication for DNS and TLS verification lies outside the guarantees stated above.

For the target upper bounds represented by scoped atoms to hold, scoped IO is additionally required to use the same operation target retained in the checked value.

[Provisional] Within the current language scope including experimental features, these conditions are satisfied as follows:

- The language implementation executes only programs that have passed type checking ([Pipeline](../02-impl/02-01-pipeline.md)). Every function performing a built-in operation carries that operation's effect in its type.
- The language implementation identifies built-in modules and effects by which name they are in the `Benitoite` namespace, not by spelling. Even if a user declares a module or effect with the same spelling as a built-in, it is not treated as a built-in operation or effect.
- Scoped `File` operations use the same retained path, and `Http.sendIn` uses the retained request and endpoint. Agreement between these implementations and targets is a trust assumption corresponding to `io_target` in the formalization; Lean does not prove the correctness of string parsing or actual IO implementations ([Formal semantics and verification](07-04-formal-semantics.md#assumptions-of-the-formalization)).
- All standard library IO and network operations go through the IO executor ([Runtime](../02-impl/02-09-runtime.md)).
- User-specified external-function components have no imports and cannot call host functions. Only the synthesized adapter outer wrapper imports an internal failure-reporting function, through which it reports a numeric category, the requested amount, and the limit; it does not expose this function to the original guest and provides no entry point for connecting user host functions. It does not create a path for external actions bypassing the IO executor.

Within the current language scope, there is no path where condition 3 fails to hold. Operations performed inside a permitted external command are separately outside the language implementation's checking ("Division of responsibilities with harnesses" below).

### Division of responsibilities with harnesses

[Provisional] Language effects are positioned as a barrier against a script performing dangerous operations unintentionally. Isolation from hostile code is the responsibility of the sandbox of the harness running Agent Skills (containers or OS permissions). The design does not assume that the language alone forms a complete security boundary.

[Decision] The first-release language implementation has neither runtime permission control nor an OS sandbox. Consequently, what restricts what a script can touch in the first release is solely the side starting the language implementation (harness sandbox, container, or OS permissions). User documentation and the bundled Agent Skill state that isolation needs to rely on these. Rationale: The first release has only standalone mode, and runtime permission control and an OS sandbox are provided together with server mode, where they are configured.

[Decision] `Process.run` and `Process.runAttached` reject names starting with `DYLD_` or `LD_` specified in `Command.environment` ASCII case-insensitively, returning `IOErrorKind.InvalidInput` as a value before spawning the child. Empty values, overwrites with the same value, and `LD_RUN_PATH` are also covered; the message includes only the lexicographically first forbidden original name and omits the value. Existing invalid-input checks run first ([IO modules](../03-interop/03-07-io-modules.md#process)). This rule applies regardless of OS, without modifying or stripping inheritance from the parent, and `Process.shell` also continues inheriting. Permitting `Process.Run` still allows setting them via `env` or a shell, and this does not control pre-launch environment, `PATH`, command-specific settings, grandchild processes, or Windows DLL search as a whole. Isolation continues to be borne by the harness and OS.

The following are outside the language's guarantees and delegated to the harness:

- Defense against attacks exploiting bugs in the language implementation itself or vulnerabilities in libraries it depends on.
- Resource limits such as execution time, memory, and process count ([Script execution and embedding](../02-impl/02-11-embedding.md)).
- Restricting further operations performed by a permitted command. Permitting `git` (`Process.Run`) places everything `git` does outside the language implementation's checking; because `git` can invoke other programs such as hooks, credential helpers, diff drivers, and `ssh`, even a read operation cannot be called "read-only."
- Defense against attacks mutating the filesystem (such as swapping symlinks to exploit the gap between check time and use time).
