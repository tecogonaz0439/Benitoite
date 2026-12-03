# Distribution

## Purpose and scope

Specifies how the language implementation is distributed to users. It covers release format and public repository layout, building from source, distribution licenses and third-party OSS copyright notices, and the compatibility policy.

The first release (`0.0.1`) releasing the first-release scope is a source-only release. Distributing executables (per-platform executables, distribution locations, installation procedures, and release testing) is excluded from the first release (TODO-073 in docs/todo). Mobile platforms and compiling the language implementation core to Wasm are excluded from the first release.

## Background

Versioning rules (major, minor, patch, and handling while the major version is 0) are specified in "Version and codename" in [Roadmap](../00-overview/00-03-roadmap.md). Following those rules, this chapter's compatibility policy specifies what may change in each release while the major version is 0.

The language implementation, standard library, and bundled Agent Skill are licensed under `MIT OR Apache-2.0`. Dependency crates and permitted licenses follow "Licenses of existing OSS dependencies" in [Roadmap](../00-overview/00-03-roadmap.md). The contents of the bundled Agent Skill and the installation subcommand are specified in [Agent Skills support](../06-tooling/06-06-agent-skills.md).

## Specification

### Release format and public repository

[Decision] The first release (`0.0.1`) is a source-only release and does not distribute executables. Its git tag is `v0.0.1`. Subsequent source-only releases are `0.0.2`, `0.0.3`, ..., and the first release distributing executables is `0.1.0` (the release table is in "Version and codename" in [Roadmap](../00-overview/00-03-roadmap.md)). The only way for users to install the language implementation in `0.0.x` releases is "Building from source" below. Rationale: Distributing executables requires release scripts for per-platform builds and tests, which were deferred until after the first release.

[Decision] This repository was made public on GitHub at the time of the first release (`0.0.1`). Design notes and commit email addresses are also public. The public repository has the following form:

- For the time being, the only public branch is `san_benito`.
- The public history was squashed: the first 5 commits were kept and all later commits were combined into a single commit. A copy of the pre-squash history is kept locally by the designer.
- Commit messages on `san_benito` are in English in principle. The title is written solely in English, and the body consists of English bullet points, a Japanese translation of the title, and Japanese bullet points, in that order. This does not apply to other branches.

Many commit hashes and tags referenced by pre-publication documents disappeared from the public history due to squashing. Those references are left unchanged; their targets reside in the pre-first-release development history kept only in the designer's local repository.

### Supported environments (first release)

[Decision] The language implementation targets the following environments. The first release neither distributes executables for each environment nor verifies them on each environment (TODO-073 in docs/todo).

| Environment | Rust target | Executable dependencies |
|---|---|---|
| macOS (arm64) | `aarch64-apple-darwin` | OS system libraries only; macOS 11.0 or later |
| Linux (x86_64) | `x86_64-unknown-linux-musl` | None (musl statically linked) |
| Linux (arm64) | `aarch64-unknown-linux-musl` | None (musl statically linked) |

- On Windows, the Linux executables above are used inside Linux on WSL2. Native Windows executables are not built in the first release.
- The Rust toolchain version used for building is pinned in `rust-toolchain.toml` in the repository.
- An executable built from source uses the host machine's default build target (glibc on Linux). Local builds during language implementation development may also use the default target.

### Building from source

[Decision] Building from source requires a C compiler in addition to the Rust toolchain: Xcode Command Line Tools on macOS and `cc` on Linux. Rationale: Wasmtime's `runtime` feature builds `helpers.c` on Unix ("Rust crates used" in [Library structure](../03-interop/03-01-library-structure.md)).

[Decision] Instructions for building and installing from source (`cargo install`) are written in the user-facing documentation.

- Generated files of the bundled Agent Skill (such as the grammar generated from the [Syntax](../01-spec/01-02-syntax.md) chapter) are produced by the generation tool and committed to the repository. Building the language implementation simply embeds them into the executable and does not read the design documents. Compiler tests verify that the generated files are up to date (matching what is generated from the current Syntax chapter, standard library source, and diagnostics tables). Rationale: Writing a separate extractor inside the build would duplicate how standard library source and diagnostics tables are read, risking divergence between the two.
- [Provisional] The installation procedure fetches the repository and points `cargo install --locked --path` at the language implementation crate directory. Publishing to crates.io is not performed in the first release.
- Source builds do not enable the `bundled-licenses` feature and therefore do not embed the third-party license listing ("License notices" below).

[Decision] `crates/benitoite/build.rs` validates the following explicit inputs and embeds `commit`, `dirty`, Cargo's `TARGET`, and each value's provenance into the executable. `--version=json` in [CLI](../06-tooling/06-01-cli.md) returns these embedded values and does not read the runtime environment or Git. Git is used only at build time for automatic `commit` collection and is not a runtime dependency.

| Input | Accepted values | When unspecified |
|---|---|---|
| `BENITOITE_BUILD_COMMIT` | 40 or 64 ASCII hexadecimal digits (normalized to lowercase), or `unknown` | Collected from Git; on failure, null with provenance `unknown` |
| `BENITOITE_BUILD_DIRTY` | `true`, `false`, or `unknown` | Not collected automatically; null with provenance `notCollected` |

Each explicit value has provenance `environment` per field. An explicit `unknown` also has this provenance with value null, distinguishing it from unspecified. When `commit` is explicitly specified, Git is neither invoked nor watched. Empty strings, leading/trailing whitespace, abbreviated IDs, non-UTF-8, and invalid values write the input name and allowed syntax to build standard error and abort the build with exit status 1, without falling back to Git values. `TARGET` is validated as a non-empty UTF-8 string containing no newlines and is not inferred from host information.

Git collection is restricted to the workspace two directories above `CARGO_MANIFEST_DIR`. It verifies that `.git` (a directory or worktree file) and `Cargo.toml` exist directly under it, that the real path of its `crates/benitoite` matches the crate, and that the real path of the repository root reported by Git matches the workspace. A parent repository's commit is never collected for an archive unpacked inside another repository. On missing/failing Git, missing HEAD, root mismatch, or invalid output, the build continues with `commit` set to null and provenance `unknown`, preserving any explicit `dirty` value.

Git is invoked with an argument array without going through a shell. `GIT_DIR`, `GIT_WORK_TREE`, `GIT_COMMON_DIR`, `GIT_INDEX_FILE`, `GIT_OBJECT_DIRECTORY`, and `GIT_ALTERNATE_OBJECT_DIRECTORIES` are removed from the child environment, and `--no-optional-locks` and `-c core.fsmonitor=false` are passed. The commit is obtained with `rev-parse --verify HEAD^{commit}`. Neither status nor index is read to auto-collect `dirty`.

[Decision] Build metadata is re-collected on changes to `build.rs` itself, the two explicit inputs, and—when auto-collecting `commit`—`HEAD`, the referenced branch ref, `packed-refs`, and the `HEAD` reflog (`logs/HEAD`). Git's metadata directories are resolved with `rev-parse --git-dir` and `--git-common-dir`, symbolic `HEAD` target with `symbolic-ref -q HEAD`, and actual ref path with `rev-parse --git-path`. `HEAD` and `logs/HEAD` use `--git-dir`, `packed-refs` uses the common git directory, and only existing files are watched. On detached `HEAD`, no branch ref is watched. The index, working tree, and whole repository directory are not watched. Rationale: Avoids rebuilding the crate on every ordinary source edit or unchanged build.

If watching `HEAD` cannot be registered, `commit` is set to null with provenance `unknown`. For a symbolic `HEAD`, failing to resolve the ref path or failing to register watches on both the ref and `packed-refs` is handled the same way. `commit` is also not collected if the git metadata directory cannot be resolved or if `reftable` exists in the common git directory.

This watching cannot detect Git state changes that do not modify registered files. When a loose ref is created from a packed ref without a `HEAD` reflog, when the first commit is created on an unborn branch, when Git is installed later, or when Git tracking is added to an unpacked archive, re-collect by changing an explicit input or performing a clean build of the package. Ordinary recompilation after Rust-source-only edits does not re-collect build metadata. `commit` is a self-reported value collected during that build, not proof of runtime Git state, whole-source identity, or executable trustworthiness. A null `dirty` value is not interpreted as "unmodified".

### License notices

[Decision] Third-party license notices (`THIRD_PARTY_LICENSES`) are produced and displayed as follows:

- `THIRD_PARTY_LICENSES` is generated on a development machine using `cargo-about` (`scripts/release/licenses.sh`). Because dependency crates can differ by build target, it is generated per target.
- [Provisional] `THIRD_PARTY_LICENSES` lists the name, version, license, copyright notice, and license text of each dependency crate included in the executable, plus the contents of any `NOTICE` file for Apache-2.0 crates ("Licenses of existing OSS dependencies" in [Roadmap](../00-overview/00-03-roadmap.md)).
- [Decision] For crates whose distributed package (crates.io package) license text has no copyright line, the crate's `Cargo.toml` `authors` are included as authors. For crates lacking a license file in the package, the standard SPDX text for that license is included along with `authors`. Texts are never fetched from upstream repositories, so `THIRD_PARTY_LICENSES` can be generated offline from the lockfile and already-fetched packages alone. Rationale: Keeps generation output independent of network state and upstream repository changes.
- [Decision] For crates whose `authors` is also empty, the `Cargo.toml` `repository` URL is included. For `graviola` and `rustls-graviola`, which lack both a license file and `authors`, the standard SPDX text for Apache-2.0 (among their permitted license options) and their `repository` URL are included.
- Builds with the `bundled-licenses` feature place the generated `THIRD_PARTY_LICENSES` under `licenses/` in the language implementation crate and embed it into the executable. `benitoite --licenses` writes the embedded listing to standard output ("Command-line forms" in [CLI](../06-tooling/06-01-cli.md)). The generated file is not tracked in the repository. Release scripts combining generation and embedding are excluded from the first release (TODO-073 in docs/todo).
- [Provisional] In builds without the `bundled-licenses` feature (development builds and builds from source), `--licenses` prints the language implementation's own license and notes that the build does not include the third-party license listing.
- The bundled Agent Skill directory also contains the Skill's license text ("Bundled Agent Skill layout" in [Agent Skills support](../06-tooling/06-06-agent-skills.md)).

[Decision] The language implementation's own copyright notice is written as follows:

- The copyright notice is `Copyright (c) 2026 tecogonaz and Benitoite contributors`, used in `LICENSE-MIT` and the repository README's copyright notice.
- The first-release (`0.0.1`) README does not state that most of the language implementation code was generated by LLMs or that the license applies to copyrightable portions (TODO-073 in docs/todo).

### Compatibility policy

[Decision] In `0.0.x` releases prior to `0.1.0`, any release may include breaking changes. Compatibility from `0.1.0` up to before `1.0.0` is as follows:

| Release | Example | What may change |
|---|---|---|
| Minor release | `0.1.0` to `0.2.0` | May include breaking changes to the language, standard library, CLI, or diagnostics |
| Patch release | `0.1.0` to `0.1.1` | Bug fixes only; no breaking changes |

- Bugs fixed in patch releases are behaviors where the language implementation disagrees with the specification. The specification (language, standard library, CLI, diagnostic codes, and JSON schemas) is not changed in patch releases. Scripts that relied on behavior disagreeing with the specification can stop working in a patch release.
- [Provisional] Diagnostic wording and suggestion contents are excluded from compatibility promises and may be revised in patch releases. Harnesses identify diagnostics by code and JSON fields rather than message wording.
- Breaking changes are recorded in `CHANGELOG` together with migration steps.
- Moving an unofficial module ("Standard modules and unofficial modules (first release)" in [Standard library](../03-interop/03-06-stdlib.md)) to standard changes its import name; this is a breaking change performed in a minor release. Unofficial modules are likewise not changed in patch releases.
- Retired diagnostic codes are never reused with a different meaning.
- [Decision] Language implementation release versions and machine-readable format versions are kept distinct. `formats` in `--version=json` returns format names provided by the executable mapped to their integer versions. Harnesses check both the required key and an integer version they understand rather than inferring capabilities from the language implementation's release version ordering. Format change rules and the list of provided formats are specified in "Version and supported format queries" in [CLI](../06-tooling/06-01-cli.md#version-and-supported-format-queries).
- Because the language implementation neither saves nor distributes compiled programs (bytecode) ([Pipeline](../02-impl/02-01-pipeline.md)), bytecode is excluded from 0.x compatibility.
- The bundled Agent Skill targets only the matching version of the language implementation. After updating the language implementation, re-run `benitoite skill install`.
