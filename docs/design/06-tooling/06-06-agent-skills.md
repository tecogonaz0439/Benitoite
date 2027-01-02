# Agent Skills support


## Purpose and scope

This chapter specifies the Agent Skill bundled with the language implementation (a Skill for having coding agents write Benitoite scripts), covering:

- Skill layout and how each file is produced
- The `skill` subcommand for installing the Skill into user environments and retrieving bundled documents
- The pre-execution confirmation procedure that the Skill instructs agents to follow
- Skill evaluation methodology
- The role of language documentation for LLMs and the designer (the English language reference and Japanese translations)

Constrained decoding (such as using tree-sitter grammars) and efforts to enter model training corpora (such as `llms.txt`) are excluded from the first release.

## Background

[Decision] The first-release language implementation has neither runtime permission control nor an OS sandbox. Scripts can perform any operation permitted by the OS permissions of the user who launched the language implementation; restricting what scripts can touch is delegated to the launcher (harness sandbox, container, OS permissions; "Division of responsibilities with harnesses" in [Security model](../07-quality/07-01-security-model.md)).

Under the Agent Skills specification ([Specification](https://agentskills.io/specification), verified 2026-09-29), a Skill is a directory containing `SKILL.md`. `SKILL.md` consists of YAML frontmatter and a Markdown body; `name` and `description` in frontmatter are required. `name` uses lowercase ASCII letters, digits, and hyphens and matches the parent directory name. Optional fields include `license` and `metadata`. Agents read only `name` and `description` at startup, read the body of `SKILL.md` when deciding to use the Skill, and read other files such as `references/` on demand. The specification recommends keeping `SKILL.md` under 500 lines and splitting detailed reference materials into separate files.

For a Benitoite script supplied by a user-authored Skill, the harness can pass the script file or a project directory. Use the directory form when the script needs settings or dependencies. Use `Process.scriptDirectory()` to find files relative to the script itself ("Specifying directories (first release)" in [CLI](06-01-cli.md)). The Skill in this chapter is separate: it teaches agents how to write Benitoite.

## Specification

[Decision] The generated grammar explains both the Syntax chapter's grammar and conditions outside code blocks for named arguments, holes, and pipes. Standard library type displays preserve public parameter names and inner function types' parameter names. Whenever the Syntax chapter, standard library declarations, or diagnostics tables change, regenerate reference documents with the generator rather than editing generated files by hand.

### Bundled Agent Skill layout

[Decision] Failure-handling idioms distinguish `or die` (reporting the cause and exiting at an entry point) from `or return` (returning failures in reusable functions). Bare `try` remains fixed to returning semantics without warnings or automatic rewriting by the formatter. The Skill documents arbitrary return types for `die`, `Process.Exit`, `Result`'s `Show` constraint, description→display→exit order, non-evaluation on success, and display of the four standard failure types. Human-facing explanations of `Process.Exit` note that failure cause and description are reported to standard error. It also covers handling exit operations via handlers, test failure and continuation, and that static checking guarantees neither termination nor success of external operations.

[Decision] The bundled Agent Skill consists of a short hand-written `SKILL.md` and on-demand reference documents (files under `references/`). Rationale: Because agents read `SKILL.md`'s body when activating the Skill and other files only when needed, keeping the always-read portion short lets detailed materials be loaded on demand. The Skill name is `benitoite`, matching the command name.

| File | Contents | How produced |
|---|---|---|
| `SKILL.md` | Workflow steps and summary of key language rules, including "Pre-execution confirmation" below | Hand-written |
| Grammar | Complete EBNF grammar | Generated from "Full first-release grammar" in [Syntax](../01-spec/01-02-syntax.md), stripping annotations (`(* … *)`) |
| Standard library reference | Per-module declarations and descriptions of functions, types, and effects, marking each module's standard vs. unofficial status and import name (such as `import Benitoite.Unofficial.IO.Console`) | Generated from declaration types and documentation comments in standard library source |
| Diagnostic code explanations | Error meaning and common fixes for each diagnostic code | Generated from code descriptions in the language implementation's diagnostics tables ("Diagnostic codes" in [Diagnostics engine](../02-impl/02-10-diagnostics.md)) |
| Idioms | Patterns for common tasks (file IO, JSON/CSV processing, launching external commands, HTTP, testing, etc.) | Hand-written |
| Pre-execution inspection contracts (`references/inspection.md`) | Contracts needed for harness integration and JSON interpretation: version/build metadata, non-executing reports, effect bound checking, test summaries, and bundled document retrieval | Hand-written |
| Code exploration and renaming (`references/navigation.md`) | Use of `benitoite ide` ("`ide` command line" in [CLI](06-01-cli.md)): the operations, target forms, positions passed between operations, the meaning of `complete: false`, the `messages` kinds, the format names, and the guarantee of `rename` with the bindings it refuses | Hand-written |
| Common mistakes | Mistakes carrying over syntax from other languages and how to fix them | Hand-written |
| Comparison with familiar languages | Mapping between constructs/functions of other languages and Benitoite | Hand-written |
| License text | Text of the Skill's license (`MIT OR Apache-2.0`) | Copied from the language implementation repository's license files |

- [Decision] The Skill is written in English.
- [Decision] Generation is performed by a generator tool in `benitoite-cli`, committing generated outputs to the repository. Building the language implementation embeds both generated outputs and hand-written documents into the executable so the distributed Skill always matches the executable's version. Compiler tests verify that generated outputs match what is generated from the current Syntax chapter, standard library source, and diagnostics tables. The generator runs via `cargo run -p benitoite-cli --example gen_skill`.
- [Decision] Standard library source does not use file-level effect declarations, writing contracts via per-function `uses`. Existing tests parsing standard library source verify that no file-level declarations appear. Rationale: Ensures signatures extracted from source never omit effective contract effects and keeps standard contracts readable individually. This convention applies to bundled source without changing user declaration or `@builtin` syntax rules.
- [Decision] Standard library declarations are extracted starting at `public`, stripping function bodies and constant right-hand sides while keeping full type, effect, and type class declarations. Among attributes, only `@extensible` is emitted before `public` as written in source; `@builtin` and other attributes are omitted. Rationale: Shows type usage conditions in the reference while excluding language-implementation-internal directives.
- [Decision] Code examples in `SKILL.md` and hand-written idioms, common mistakes, and comparison docs are verified by compiler tests (`tests/skill_examples.rs` in `benitoite-cli`, sharing the checker used for language reference examples). Examples distinguish output-checked runnable examples, check-only examples, `test` examples, and expected-error examples; examples with expected output are executed and compared. Representative documentation-comment examples in standard library source are verified via the shared extractor and runner in `tests/stdlib_doc_examples.rs`; generated declaration listings are not collected as runnable examples. Public docs copied into generated reference docs preserve fence tags, indentation, and expectations.
- [Provisional] `SKILL.md` frontmatter contains `name: benitoite`, `description` stating when to use the Skill, `license: MIT OR Apache-2.0`, and the language implementation version under `metadata`.
- [Provisional] Reference documents focus on one topic per file, following the Agent Skills specification's recommendation.

[Provisional] `SKILL.md` contains the following:

1. Workflow steps, separated for scripts and tests. When a diagnostic code's meaning is unclear, consult the diagnostic code explanations document.
   - Scripts: write the script, check with ordinary `benitoite check`, read diagnostics and fix, repeating until checking passes. Immediately before "Pre-execution confirmation" below, run `benitoite check --report=json` once to obtain declared upper bounds, and after confirmation run with `benitoite run --allow-effects=<set>`. If the report fails, fix using ordinary checking and re-run the report before confirming.
   - Tests: because `check` treats files without `main` as errors (`main` under "Declaration checks" in [Type checker](../02-impl/02-05-typechecker.md)), do not use it on test files. Write tests, run ordinary `benitoite test --check`, read diagnostics and fix, repeating until checking passes. Immediately before confirmation, run `benitoite test --check --report=json` once to obtain the union of declared upper bounds of selected tests, and after confirmation run with `benitoite test --allow-effects=<set>`. If the report fails, fix using ordinary `test --check` and re-run the report before confirming.
2. Summary of key language rules: concise list of rules differing from other languages where LLMs easily err (closing blocks with `end`; writing local bindings as `bind x <- e` rather than `let`, and using `shadow x <- e` only when shadowing a visible local name; writing pattern-branching expressions as `match target with` and `case pattern -> body`, and handler clauses likewise with `with` and `case op(args) -> body`; writing return types after `->`; declaring algebraic data types with `data … end data`; qualifying `Option` and `Result` constructors by type name; importing IO modules; importing unofficial modules under `Benitoite.Unofficial`; declaring effects in function signatures with `uses`; etc.).
3. List of reference documents and when to read each: read the idioms and relevant standard module docs before writing; consult `references/inspection.md` when harness integration or report interpretation is needed, and `references/navigation.md` before exploring or renaming existing code with `benitoite ide`. `SKILL.md` also lists, for work in existing code, using `ide outline` and `ide doc` before opening files, `ide search-type` to find a function by the types it takes and returns, `ide references` before changing a declaration, `ide rename` with `--apply --expect=<previewId>` instead of editing text, `ide diagnostics` for modules without `main` and test files, `ide obligations` for E0474 and E0475, and `ide effects --effect=<name>` to find where an effect comes from.
4. Version check: agents compare `benitoite --version` against the version in `SKILL.md` frontmatter and tell the user to re-run `benitoite skill install` if they differ ("Compatibility policy" in [Distribution](../05-platform/05-01-distribution.md)). Machine-readable capabilities are checked via `formats` in `benitoite --version=json` rather than inferred from release numbers. To read bundled documents without installing, use `benitoite skill list` and `benitoite skill show <logical-name>`.

[Decision] The summary of key language rules notes that the 37 keywords cannot be used as names, distinguishing non-reserved and context-sensitive words: `die` cannot be used as a name or an expression on its own and is accepted only as a `try` failure action, whereas `extensible` is an ordinary identifier usable as an argumentless attribute on `data` and `record`. It points to common mistakes for the word list and repeats the distinction in the generated grammar's introduction. It also covers specifying the four standard failure types, requiring a catch-all branch when destructuring external records, and that construction, updates, and getters remain usable. Hand-written idioms note exhaustiveness vs. runtime differences after adding constructors, that adding record fields has no compatibility promise, and that WIT structural matching is not relaxed.

[Decision] The summary of key language rules instructs writing strings passed to `Process.shell` within POSIX `sh` without bash-specific constructs (such as arrays or `[[ ]]`), and preferring `Process.run` over `Process.shell` when shell features are unnecessary. Because `/bin/sh` varies by OS and configuration ("Process" in [IO modules](../03-interop/03-07-io-modules.md)), staying within POSIX `sh` keeps meaning identical across machines.

### Language documentation and Japanese translations

[Decision] Documentation for LLMs and users is written in English, and the English version is authoritative.

- The English language reference lives at `docs/reference/benitoite.md`, and its code examples are verified by compiler tests.
- For the designer to read, Japanese translations are created for `SKILL.md`, hand-written reference documents (idioms, pre-execution inspection contracts, code exploration and renaming, common mistakes, comparison with familiar languages), and the language reference. Generated reference documents are not translated. Japanese versions are LLM translations of the English versions.
- Each Japanese file starts with a header noting that it is a translation, the source version translated, that the English version is authoritative, and that it is not intended for agents.
- Japanese versions are kept outside the Skill directory and excluded from what `benitoite skill install` writes; `SKILL.md` never references Japanese versions.
- [Provisional] Japanese versions are placed under `docs/ja/`.

The design documents are maintained separately. The [English edition](../README.md) (`docs/design/`) is authoritative, and the [Japanese edition](../../ja/design/README.md) (`docs/ja/design/`) is its translation.

### Skill installation (first release)

[Decision] The bundled Agent Skill is embedded in the language implementation executable and written out to each agent's location via the `skill` subcommand. Rationale: Embedding the Skill in the executable guarantees that the distributed Skill matches that exact language implementation version.

```text
benitoite skill install   [--user | --project] [--agent <name>]...
benitoite skill uninstall [--user | --project] [--agent <name>]...
```

- `install` writes the embedded Skill to `benitoite/` inside the specified agent locations; `uninstall` removes Skills written by `install`.
- `--user` writes to user-level locations and `--project` writes under the working directory; `--user` is the default. `--project` does not search upward for a repository root.
- `--user` resolves destinations from the `HOME` environment variable. If `HOME` is missing or empty, not an absolute path, or not an existing directory, `install` and `uninstall` report an error and exit with exit status 1 without writing, removing, or creating any files or directories. If `HOME` is a symbolic link, it checks whether the target is a directory. Rationale: Prevents unintended installs or removals under a broken `HOME` or the working directory.
- `--agent` can be specified multiple times; omitting it writes to all agent locations in the table below. When distinct agents sharing a destination (`codex` and `opencode`) are specified, it writes once. Repeating the same `--agent` name or specifying both `--user` and `--project` is a usage error.

| `--agent` | `--user` | `--project` |
|---|---|---|
| `claude-code` | `~/.claude/skills/benitoite/` | `./.claude/skills/benitoite/` |
| `codex` | `~/.agents/skills/benitoite/` | `./.agents/skills/benitoite/` |
| `opencode` | `~/.agents/skills/benitoite/` | `./.agents/skills/benitoite/` |

Locations in the table are the Skill-loading paths verified in each agent's documentation (Claude Code: [Extend Claude with skills](https://code.claude.com/docs/en/skills); Codex CLI: [Build skills](https://learn.chatgpt.com/docs/build-skills); opencode: [Agent Skills](https://opencode.ai/docs/skills/), verified 2026-10-08). Because opencode reads both `.claude/skills` and `.agents/skills`, omitting `--agent` causes it to see the same-named Skill in two places. In opencode v2.0.21 source (`packages/core/src/config/plugin/compatibility.ts` at tag `v2.0.21`), `.claude` is read first and `.agents` second, keyed by Skill directory name so the later entry replaces the earlier one; thus both `benitoite` directories form one Skill using `.agents/skills/benitoite/`. Because `install` writes identical contents to both locations, the result is identical either way.

- If `benitoite/` already exists at the destination, it is replaced only if written by `install` (its `SKILL.md` frontmatter `metadata` has the language implementation version field); otherwise it fails without writing. `uninstall` likewise removes only installations written by `install`.
- When checking whether an installation was written by `install`, `SKILL.md` is read up to a 1 MiB cap only if it is a regular file and not a symbolic link. Symlinks, non-regular files such as FIFOs, and files exceeding the cap are treated as not written by `install`. Rationale: Avoids trusting symlink targets for replacement decisions and avoids blocking on FIFOs. Like source loading ("Sources and file IDs" in [Source management and spans](../02-impl/02-02-source-and-spans.md)), regularity is verified on the opened descriptor.
- Replacement writes to a temporary directory in the same parent directory and swaps via rename, leaving no partial Skill if interrupted. A forced kill midway can leave `.benitoite.install-<pid>` or `.benitoite.old-<pid>` in the parent directory; `install` and `uninstall` never remove leftovers belonging to other pids, and these leftovers do not affect `benitoite/`. Rationale: Avoids corrupting temporary directories of concurrent invocations.
- `install` and `uninstall` write written or removed directory paths to standard output. Terminal control characters in paths in these outputs and error reports are escaped just like diagnostic file display names ("Text format" in [Diagnostics engine](../02-impl/02-10-diagnostics.md)).
- Exit status is 0 on success; 1 if `--user` `HOME` fails the checks above, files cannot be written or removed, or an existing `benitoite/` is not replaced; 2 on usage error; and 3 on internal error.

How `skill` fits into the CLI (including execution omitting `run`) is specified in "`skill` command line (first release)" in [CLI](06-01-cli.md).

### Retrieving bundled documents

[Decision] Text `skill list` writes the logical names of all documents embedded in the executable to standard output in lexicographical order, one per line terminated by LF. `skill show <logical-name>` writes only that document's body to standard output without appending a trailing newline, allowing matching-version document retrieval without creating installation targets.

[Decision] `list` and `show` accept `--format=text|json`, defaulting to `text`. Only the `=` form is accepted, and the order of logical name and `--format` for `show` is unrestricted. Duplicates, unknown values, extra arguments, scope/agent options on retrieval, and `--format` on `install`/`uninstall` are usage errors.

[Decision] JSON output is a single object terminated by LF; object field order is not part of the contract. `list` has `schemaVersion:1`, `kind:skillList`, `producer`, and `documents` (array sorted lexicographically by logical name, each item having `name`, `byteLength`, and `contentHash`). `show` has `schemaVersion:1`, `kind:skillDocument`, `producer`, `name`, `byteLength`, `contentHash`, and `text`. `producer` holds the same language implementation name, version, and build metadata as inspection reports, defined in "Non-executing inspection report for main" in [CLI](06-01-cli.md).

[Decision] `byteLength` is the UTF-8 byte length of the version-substituted body, and `contentHash` is the SHA-256 of those exact bytes with `algorithm:"sha256"` and 64-character lowercase hexadecimal `value`. `list`, `show`, and `install` use the same body without appending a trailing newline before counting. Support is advertised by `[1]` for `formats.skillList` and `formats.skillDocument` in `--version=json`.

[Decision] Logical names are the exact relative names in the embedded listing `bundle::FILES`, covering all entries including license texts (`SKILL.md`, `references/stdlib/IO.File.md`, `LICENSE-MIT`, etc.). Separator is `/` and matching is case-sensitive. Omitting extensions and aliases are not accepted; empty names, leading `/`, empty segments, `.`/`..` segments, backslashes, and colons are rejected. Only exact matches against the listing are accepted, and inputs are never opened as OS paths.

[Decision] Retrieved bodies are produced by the same logic as `install`, replacing `{{benitoite-version}}` in `SKILL.md` with the language implementation version while leaving all other document bodies untouched. Neither `HOME`, working directory, nor installed documents are inspected, and no files or directories are created. The CLI resolves `HOME` only in the `install`/`uninstall` branch after shared argument parsing; public `run_skill(args, env, home)` uses the passed `home` for install/uninstall without falling back to environment variables, and `list`/`show` do not use `home` there either.

[Decision] Invalid or unknown names are usage errors that leave standard output empty and write explanations to standard error even under JSON format, never returning an empty success document: ``invalid Skill document name `{name}` `` for invalid names and ``unknown Skill document `{name}`; use `benitoite skill list` `` for unknown names. Exit status is 0 on success, 1 on output write failure, 2 on usage error, and 3 on internal error such as embedded-listing inconsistency. All logical names in the embedded listing are validated, never returning partial success if any name is invalid or duplicated.

### Pre-execution confirmation

[Decision] `SKILL.md` specifies the pre-execution confirmation procedure for agents before running scripts:

1. Before running a script for the first time, and whenever `main`'s effects expand beyond what was previously shown to the user, present the declared upper bounds from `main.effects` and `aggregateEffects` of a successful `check --report=json` in plain terms understandable to users (such as "writes files (`File.Write`)" or "runs external commands (`Process.Run`)"). When explaining code, also compare against `uses` signatures and include declared unused effects. For tests, use the union of selected tests' `effects` and `aggregateEffects` from a successful `test --check --report=json`.
2. Whenever effects include writing (`File.Write`), launching external commands (`Process.Run`), or networking (`Http.Connect`, `Http.Listen`), confirm with the user before executing.
3. `SKILL.md` states that the first-release language implementation does not restrict operations at runtime and recommends running inside the agent's sandbox.

The effects confirmed by this procedure are the upper bounds declared on `main` (or test functions for tests). A script passing checking performs no built-in operations absent from `main`'s `uses` ("Guarantees declared for the first release" in [Roadmap](../00-overview/00-03-roadmap.md)); the same holds for test functions and their `uses`. When signatures are read by hand, declarations changed after checking or editing can differ from the bound shown to the user. The following CLI facilities can be used to obtain declared upper bounds and verify pre-execution inclusion.

[Decision] Harnesses can use `check --report=json` for `main` and `test --check --report=json` for tests to obtain type-checked declared upper bounds, checking `formats` in `--version=json` for required formats. Use `aggregateEffects` for confirmation only after verifying a complete single JSON object, known format version and `kind`, `status:ok`, `complete:true`, and exit status 0. `expanded` holds the set of canonical names and optional `bounds` holds each atom's name and range, both representing declared upper bounds. This language implementation always emits `bounds` when emitting Effects and sets Effects to null as a whole if contract analysis is incomplete. Consumers read Effects lacking `bounds` (such as from older releases) as each name in `expanded` representing the upper bound over all targets of that kind. Partially succeeding reports or null are never treated as a successful empty set. Test unions retain `Assert.Check`. Effects are declared upper bounds rather than the minimal set used, and `shell` references are reference information across the entire checked program including dependencies and unreachable functions. Range shapes, `Top`, and empty Effects on doc `check`/`error` examples follow the Effects rules in "Non-executing inspection report for main" in [CLI](06-01-cli.md#non-executing-inspection-report-for-main).

`bounds` represents neither runtime permissions, entity isolation of paths, nor information-flow control. Handled user-defined effect names are never reintroduced into `expanded`, `bounds`, or `--allow-effects`. Diagnostic provenance explanations are not added to declared upper bounds or allowed sets. Pre-execution name checking does not use `bounds` ranges to restrict operations; it compares using all targets of each allowed name as the upper bound.

[Decision] The canonical-name set confirmed with the user can be passed comma-separated to `run --allow-effects=<set>` or `test --allow-effects=<set>` (`--allow-effects=` for the empty set). Even if pre-execution checking succeeds, exceeding the allowed set is rejected with E0512, and bounded `test` starts no tests until preparation succeeds for all entry points. Arguments and diagnostics are specified in "Pre-execution effect bound checking" in [CLI](06-01-cli.md#pre-execution-effect-bound-checking).

[Decision] Harnesses and the bundled Skill read the additional interval analysis field `intervalAnalysis` on the top-level report and each Target separately from `complete` of type/effect checking and contract extraction. `basis: localIntervals` and `coverage: all/some/none` describe analysis scope and do not participate in report acceptance. `complete: true` and `coverage: some` can coexist. Absence of warnings does not imply safety even with `all`, and unsupported syntax or budget caps can leave unanalyzed scope without warnings. Aggregates are retained after `--deny-warnings` rejection. Counts, phase stops, actual usage, and Target/doc-example aggregation follow "Additional interval analysis report" in [CLI](06-01-cli.md#additional-interval-analysis-report) and are explained in hand-written `references/inspection.md`; `SKILL.md` states acceptance rules and guarantee limits and points to that document without duplicating the detailed field table. Format 1 for `main`/ordinary `test`, format 2 for doc tests, existing required fields, and acceptance rules are preserved.

Harnesses explain local-analysis notes on W0401, W0402, and W0404 as failure if execution reaches the target location and evaluation of operands or all arguments finishes normally, never as guaranteed failure of the whole program. W0404 covers only direct arguments of pure shift functions and excludes effect operations and HTTP record fields. Unknown, unsupported, or budget-overflow results alone are not treated as requiring code edits or declared-bound changes. Analysis scope follows "Scope and guarantees of interval analysis" in [Type checker](../02-impl/02-05-typechecker.md#scope-and-guarantees-of-interval-analysis), and proof-vs-implementation comparison boundaries follow "Evaluation relation for the interval analysis target fragment" in [Formal semantics and verification](../07-quality/07-04-formal-semantics.md#evaluation-relation-for-the-interval-analysis-target-fragment).

The report and subsequent run are separate checks; passing a source hash or allowed set does not pin executed contents. Changing targets or contents while keeping the same effects cannot be rejected by static bound checking. Whether explanations and confirmation are presented to users depends on the harness; the language implementation does not enforce that procedure.

[Decision] Even with file-level declarations, verify a complete single JSON object, recognized `schemaVersion` and `kind`, `status:ok`, `complete:true`, and exit status 0 before presenting `expanded` and (if present) `bounds` of `targets[0].main.effects` to humans as the declared upper bound—the merged bound of individual `uses` and file-level declarations, not actual executed operations. Without `bounds`, read each name as the upper bound over all targets. Failures and unknowns are never turned into empty sets, and upper bounds are never auto-converted into allowances. The bundled Skill pins the language implementation's report specification versions for existing required fields and acceptance rules, and documents additional range fields in the `references/inspection.md` bundled with that executable. It shows putting pure callback or `Property` functions in a separate file without file-level declarations, and notes that `handle` inside `main` cannot undo file-level additions and that doc examples do not inherit outer declarations.

`package add` and `update` report built-in effects in a dependency's public contracts and changes from recorded effects ([Packages](06-09-packages.md)); this report does not replace the pre-execution confirmation defined here.

[Provisional] To make this procedure effective, `SKILL.md` also states:

- List fine-grained effects rather than `IO.All` in `main`'s `uses`; scripts declaring `IO.All` are treated as including writes and launching external commands.
- Include a mapping table from each built-in effect to user-facing descriptions (aligned with the built-in effects table in [Effects](../01-spec/01-07-effects.md)).
- When `Process.Run` is present, also show the names of commands to be launched, because actions of launched commands lie outside language-implementation checking ("Division of responsibilities with harnesses" in [Security model](../07-quality/07-01-security-model.md)).
- Because test functions run by `benitoite test` can also perform external operations, apply the same procedure to test function effects.

This procedure helps users understand operations and does not replace isolation; adherence depends on the agent and is not enforced by the language implementation. Effect names represent operation kinds, and scoped atoms also express upper bounds on path strings or endpoints, without guaranteeing external-command actions, symlink-resolved files, or DNS-resolved endpoints. The language implementation has no runtime permission control.

The development declaration reader `derive_inventory` neither checks nor executes bodies ("Declaration inventory for external derivation" in [Standard library](../03-interop/03-06-stdlib.md#declaration-inventory-for-external-derivation)); its exit status 0 never substitutes for `check`/`test --check` success or pre-execution effect bound confirmation.

When working with externally derived regions, inspect the tool's `preview` diff and proposed record, then `apply` with that `manifest` hash, and run the tool's `check` after ordinary `check` and `test` ("Management and verification of external derivation" in [Standard library](../03-interop/03-06-stdlib.md#management-and-verification-of-external-derivation)), because type checking alone cannot detect stale generated code that still compiles after type changes. JSON record conversions are provided via the derivation tool and `Json.Codec`, and `Property` record generators/shrinkers can be generated into the same region. JSON/Property derivation rejects targets with file-level `uses` up front. Types with type parameters pass `Gen`/`Shrinker` for used parameters in declaration order, never for phantom parameters. Regular recursive generators within the same module defer child generator construction into `Gen.run` per "Property generators for records" in [Text and data processing](../03-interop/03-08-text-and-data.md#property-generators-for-records); shrinkers defer recursive construction until candidates are requested and shrink one field at a time in field order after container deletions. `Show`/`Order` are also generated as ordinary constrained `implement` blocks. Declaration inventory and semantic hash use version 4, generation records and manifest/receipt envelopes use version 3, generation rules use `3.1.0-syntax-batch5`, and configuration uses version 1. Verify old bodies by hash before reviewing new `preview`, never reuse an old `manifest` for a new `apply`, do not expect a seed alone to reproduce older generation distributions, and keep JSON supported scope distinct. Test generated JSON round-trips from an ordinary `@test` via `Property.check`, attach generation record version and config hash when reporting counterexamples, and hand-write whole-type generators/shrinkers when cross-field invariants are needed beyond type structure.

[Decision] When including doc examples, pass `--doc` to both inspection reporting and execution, verify support for version 2 of `testCheckReport` and `testResults`, and review `aggregateEffects` covering only ordinary tests and `test`/`run` examples without adding `check`/`error` examples to execution permissions. Doc examples declare their own `import` and `uses` and cross public API boundaries. User `test` runs do not recursively collect imported or stdlib docs; representative bundled stdlib doc examples are tested during development.

### Skill evaluation

[Decision] The bundled Agent Skill is evaluated as follows:

- Prepare about 10 tasks with inputs and expected outputs, including the JSON aggregation task from the Roadmap's completion conditions ("Completion conditions" in [Roadmap](../00-overview/00-03-roadmap.md)), and covering file processing, CSV, launching external commands, HTTP, and writing tests.
- Evaluate on two or more harnesses; available harnesses and launch commands are configured in `tools/skill-eval/harnesses.json` (Claude Code, Codex CLI, Antigravity CLI, etc.). Give agents only the bundled Skill without other documentation or internet access.
- A task succeeds when the agent's script passes `check` within a fixed number of check-and-fix iterations (e.g., 10) and produces the expected output.
- Run multiple trials per task, recording pass rate and check-and-fix iteration counts along with language implementation, Skill, harness, and model versions.
- Place tasks and records under `tools/`, and write the evaluation procedure as a project skill.
- Use the same infrastructure to evaluate candidate syntaxes up through expected results by swapping Skills (TODO-017 in docs/todo).

[Provisional] Evaluation details are as follows:

- Tasks live in `tools/skill-eval/`, records under its `results/` subdirectory, and the procedure skill is named `skill-eval`.
- Check-and-fix iterations are counted as the number of times the agent launches the language implementation, using a wrapper command named `benitoite` on `PATH` that logs invocations.
- HTTP tasks connect to a local server started on the same machine by the evaluation tool.
- The Roadmap completion-condition JSON aggregation task is satisfied when a majority of trials succeed on each harness. Pass rates on other tasks are recorded as input for improving the Skill without setting a pass threshold.
