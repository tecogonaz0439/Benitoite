//! 読み込みの診断に埋め込む理由（設計書 02-02「Source size limits」、AGENTS.md「実装の規約」の「文言」）。

pub(super) const NAMED_ARGUMENTS_CHANGE: &str = "calls with two or more parameters require named arguments; function types and higher-order contracts require parameter names, and function values must match those names in order";
pub(super) const NAMED_ARGUMENTS_MIGRATION: &str =
    "see the 0.0.5 section of CHANGELOG.md for named arguments and named function types";
pub(super) const LANGUAGE_CHANGE: &str = "{version}: {summary}";

pub(super) const KEYWORDS_OPEN_TYPES_TRY_CHANGE: &str = "`die` is reserved; IOErrorKind, NetworkErrorKind, Json.ParseError, and Csv.ParseError are @extensible; return values must start on the same physical line as `return`";
pub(super) const KEYWORDS_OPEN_TYPES_TRY_MIGRATION: &str = "rename user-defined names spelled `die`; outside the defining package, add an unguarded `case other` or `case _` to cover future @extensible values in matches, and use a variable or `_` instead of destructuring them in bindings; record `..` covers only declared fields, while construction, updates, and getters keep their declared field contracts; start each return value on the same physical line as `return` (the value may continue across lines after it starts); use `try value or return`, `try value or die`, or `try value or die(message)` to make the failure action explicit; bare `try value` still returns failure from the innermost function or lambda; see CHANGELOG.md for migration details";

pub(super) const LOADER_ENVIRONMENT_CHANGE: &str = "Command.environment rejects names starting with DYLD_ or LD_ (ASCII case-insensitive), including build-tool variables such as LD_RUN_PATH";
pub(super) const LOADER_ENVIRONMENT_MIGRATION: &str = "review explicit settings of DYLD_ and LD_ variables, including LD_RUN_PATH used by build tools; run and runAttached return IOErrorKind.InvalidInput before starting a child; inherited variables are unchanged; update the language declaration to the current version after reviewing the script, update dependency hashes, and see CHANGELOG.md for migration details";

#[doc(hidden)]
pub const SOURCE_TOO_LARGE: &str = "the source file exceeds the size limit of 256 MiB";
#[doc(hidden)]
pub const TOTAL_TOO_LARGE: &str = "the total size of all sources exceeds the size limit of 512 MiB";

pub(super) use crate::syntax::header::{DEPENDENCY, HASH, LANGUAGE, PATH};

pub(super) const STARTING_FILE: &str = "a starting file";
pub(super) const IMPORTED_MODULE: &str = "an imported module";
pub(super) const DEPENDENCY_BLOCK: &str = "a `dependency` block";
pub(super) const PACKAGE_BLOCK: &str = "a `package` block";
pub(super) const DEPENDENCY_PACKAGE: &str = "a dependency package";

pub(super) const ROOT_DIRECTORY: &str = "the root directory";
pub(super) const PACKAGE_ROOT: &str = "the package root";
pub(super) const IO_NOT_FOUND: &str = "the path does not exist";
pub(super) const IO_PERMISSION_DENIED: &str = "permission denied";
pub(super) const IO_NOT_DIRECTORY: &str = "the path is not a directory";
pub(super) const IO_IS_DIRECTORY: &str = "the path is a directory";
pub(super) const IO_INVALID_INPUT: &str = "invalid file or path";
pub(super) const IO_INVALID_DATA: &str = "invalid file data";
pub(super) const IO_INTERRUPTED: &str = "the operation was interrupted";
pub(super) const IO_OTHER: &str = "file system operation failed";

pub(super) const IO_REASONS: &[(std::io::ErrorKind, &str)] = &[
    (std::io::ErrorKind::NotFound, IO_NOT_FOUND),
    (std::io::ErrorKind::PermissionDenied, IO_PERMISSION_DENIED),
    (std::io::ErrorKind::NotADirectory, IO_NOT_DIRECTORY),
    (std::io::ErrorKind::IsADirectory, IO_IS_DIRECTORY),
    (std::io::ErrorKind::InvalidInput, IO_INVALID_INPUT),
    (std::io::ErrorKind::InvalidData, IO_INVALID_DATA),
    (std::io::ErrorKind::Interrupted, IO_INTERRUPTED),
];

pub(super) const CHARACTER_COVERAGE_CHANGE: &str = "Character ranges covering all Unicode scalar values are exhaustive; a following catch-all is unreachable";
pub(super) const CHARACTER_COVERAGE_MIGRATION: &str = "review full-domain Character matches and remove unreachable branches or move their work into reachable branches; keep catch-alls for guarded Character ranges and Integer ranges; update E0601 character witness snapshots, language declarations to the current version, and dependency hashes; see the 0.0.8 section of CHANGELOG.md";

pub(super) const CONSTANT_REGEX_CHANGE: &str = "direct Regex.compile calls reject invalid constant sources with E0457 or E0458; direct Scope checks reject invalid known arguments with E0459 through E0462";
pub(super) const CONSTANT_REGEX_MIGRATION: &str = "to test Result.Error, pass the pattern to a normal function whose parameters are used by Regex.compile or Scope checks; review constant patterns, language declarations and dependency hashes; see the 0.0.9 section of CHANGELOG.md";

pub(super) const SYNTAX_BATCH4_CHANGE: &str = "`block` is reserved; Integer ranges covering the full signed 64-bit domain are exhaustive and a following catch-all is unreachable";
pub(super) const SYNTAX_BATCH4_MIGRATION: &str = "rename identifiers spelled `block`; review full-domain Integer matches and remove unreachable branches or correct their intervals; keep catch-alls for guarded or incomplete ranges; review Log and SourceLocation prelude names, explicit Log permissions, width-specific numeric warnings under --deny-warnings, and derive version 3 records; update language declarations to the current version and dependency hashes after reviewing the source; see the 0.0.10 section of CHANGELOG.md";

pub(super) const SYNTAX_BATCH5_CHANGE: &str = "derive uses inventory 3 and generator 3.1.0; try-actions uses inventory and manifest 2; package effect records now recognize prelude Log and file-level declarations";
pub(super) const SYNTAX_BATCH5_MIGRATION: &str = "recheck old derive records with a fresh preview that verifies source bodies and hashes, apply with its reviewed manifest hash, then check; regenerate and review old try-actions manifests; review Log records and package update effect additions and removals; update language declarations and dependency hashes after reviewing the source; see the 0.0.11 section of CHANGELOG.md";

pub(super) const SYNTAX_BATCH6_CHANGE: &str =
    "each WASM Store limits live component handles to 100,000; excess allocation stops with R0906";
pub(super) const SYNTAX_BATCH6_MIGRATION: &str = "review WASM guests and drop component handles they no longer need, including across stateful calls; review local interval warnings under --deny-warnings, inspection intervalAnalysis fields, and JSON/Property derive targets with file-level uses; update language declarations to the current version and dependency hashes after reviewing the source; see the 0.0.12 section of CHANGELOG.md";

pub(super) const SCOPED_EFFECT_OPERATIONS_CHANGE: &str = "scoped operations were added to File.Read, File.Write, and Http.Connect; handlers that cover only their earlier operations, such as a handler with only an Http.send clause, are partial and leave the effect unhandled";
pub(super) const SCOPED_EFFECT_OPERATIONS_HELP: &str = "the File.Read effect declares 13 operations, File.Write 16, and Http.Connect send and sendIn; a handler without every operation of an effect leaves that effect in the effect contract";

pub(super) const REFINEMENT_RELEASE_CHANGE: &str = "file targets do not read adjacent package.bnt and reject dependency declarations; ScopeError adds At; ten Range functions rename their parameter from value to checked; NonEmptyList is a refinement of List and can no longer be a type class implementation target; in a function declaration, a same-line opening parenthesis immediately following a result type name or its type arguments starts value arguments";
pub(super) const REFINEMENT_RELEASE_MIGRATION: &str = "pass the project directory to run, check, or test when using settings or dependencies; add a ScopeError.At arm to matches that covered only the six earlier constructors; keep the absolute Path APIs for absolute paths and use the At APIs with explicit bases for relative paths; change value: to checked: in affected named Range calls and update corresponding function type parameter names; where the expected function type requires a parameter named value, wrap affected Range functions in a lambda with an annotated value parameter or a helper function with that parameter name; implement user-defined type classes for List instead of NonEmptyList and handle non-emptiness separately; annotate NonEmptyList types in invariant positions such as Reference and Set; replace partial applications of Property.integer that fix one bound, even in a pipe, with a lambda with an annotated parameter; rewrite host patterns naming only IPv4-mapped IPv6 addresses in IPv4 form to avoid W0405 under --deny-warnings; move a function body that starts with a parenthesis to the next line; review source and dependencies, then update language declarations to the current version and run benitoite package update to recompute dependency hashes; see the 0.0.14 section of CHANGELOG.md";

pub(super) const VERSION_0_15_CHANGE: &str = "types without value parameters, including type aliases, reject empty value arguments `()` with E0402; component handle limits count allocated slots and active lends rather than live handles; WIT `map` types whose values contain a component handle, or whose keys are not integers, `bool`, `char`, or `string`, are rejected; external-function parameter and result types deeper than 97 are rejected";
pub(super) const VERSION_0_15_MIGRATION: &str = "remove the empty value-argument parentheses from types without value parameters, for example write `NonEmptyList[Integer]` instead of `NonEmptyList[Integer]()`; drop unused guest handles knowing that the slot count does not decrease; replace WIT `map` types whose values contain a component handle or whose keys are not integers, `bool`, `char`, or `string`; simplify external-function parameter and result types deeper than 97, which report E1010";
