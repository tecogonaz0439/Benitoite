//! 先頭の部分の置き場所と、宣言した言語の版を検査する
//! （設計書 01-03「Dependency declarations and `package.bnt`」、06-09「Settings file checking」）。

use crate::diag::{DiagBuilder, DiagCode, Diagnostic, Help};
use crate::syntax::ast::{HeaderBlock, HeaderItem, LanguageDecl, Module};
use crate::syntax::header::LIMIT_FIELDS;
use crate::syntax::version::{Version, parse_version};

use super::{EntryForm, ModuleFs, ModuleKind, hash, settings, text};

/// ディレクトリの照合と入口の除外で共有する設定ファイルの名前。
pub const CONFIG_NAME: &str = "package.bnt";

/// 記述全体を保持し、読み込み時の検査が path・hash とその位置を参照できるようにする。
pub(super) struct Dependency {
    pub declaration: HeaderBlock,
    pub root: std::path::PathBuf,
    pub display_root: String,
    pub package_name: String,
    /// 依存の設定ファイルの ID。取り込んだモジュールが属するパッケージの識別にも使う。
    pub config: crate::base::ModuleId,
}

/// 記述に hash がある場合だけ計算し、値の位置とパッケージの名前を診断に添える。
pub(super) fn check_hash(dependency: &Dependency, fs: &dyn ModuleFs) -> Option<Diagnostic> {
    let field = dependency
        .declaration
        .fields
        .iter()
        .find(|field| field.name.text == text::HASH)?;
    // 書式の誤りは構文解析器が報告済みなので、計算の失敗や不一致を重ねない。
    if !crate::syntax::header::valid_hash(&field.value.value) {
        return None;
    }
    let builder = |code| {
        DiagBuilder::new(code)
            .arg("alias", &dependency.declaration.name.text)
            .arg("package", &dependency.package_name)
            .primary(field.value.span)
    };
    match hash::package_hash(fs, &dependency.root, hash::HashLimits::default()) {
        Ok(computed) => {
            if computed == field.value.value {
                None
            } else {
                Some(
                    builder(DiagCode::E0919)
                        .arg("expected", &field.value.value)
                        .arg("computed", computed)
                        .note("expected")
                        .note("computed")
                        .note("package")
                        .note("update")
                        .build(),
                )
            }
        }
        Err(error) => Some(hash_diagnostic(builder(DiagCode::E0920), error)),
    }
}

/// コマンドと読み込みで同じ規則のハッシュを計算する。
pub fn compute_hash(fs: &dyn ModuleFs, root: &std::path::Path) -> Result<String, hash::HashError> {
    hash::package_hash(fs, root, hash::HashLimits::default())
}

/// 公開宣言を読む対象を、ハッシュの走査と一致させる。
pub fn source_files(
    fs: &dyn ModuleFs,
    root: &std::path::Path,
) -> Result<Vec<std::path::PathBuf>, hash::HashError> {
    Ok(hash::package_files(fs, root, hash::HashLimits::default())?
        .into_iter()
        .filter(|(name, _)| {
            name.ends_with(".bnt") && name != CONFIG_NAME && !name.starts_with("wasm/")
        })
        .map(|(_, path)| path)
        .collect())
}

/// 計算できない理由を、値の位置がないコマンドでも同じ診断にする。
pub fn hash_diagnostic(diagnostic: DiagBuilder, error: hash::HashError) -> Diagnostic {
    let diagnostic = match error {
        hash::HashError::Symlink { path } => diagnostic.arg("path", path).note("symlink"),
        hash::HashError::Case { path, other } => diagnostic
            .arg("path", path)
            .arg("other", other)
            .note("case"),
        hash::HashError::Name { path } => diagnostic.arg("path", path).note("name"),
        hash::HashError::TooMany { limit } => {
            diagnostic.arg("limit", limit.to_string()).note("too_many")
        }
        hash::HashError::TooManyEntries { limit } => diagnostic
            .arg("limit", limit.to_string())
            .note("too_many_entries"),
        hash::HashError::TooLarge { limit } => {
            diagnostic.arg("limit", limit.to_string()).note("too_large")
        }
        hash::HashError::Read { path, reason } => diagnostic
            .arg("path", path)
            .arg("reason", reason.to_string())
            .note("read"),
    };
    diagnostic.note("package").build()
}

/// 依存の読み込みと外部の関数の照合で共有する、根と表示名の解決。
pub fn dependency_location(
    entry: &super::EntrySpec,
    fs: &dyn ModuleFs,
    block: &HeaderBlock,
) -> Option<std::io::Result<(std::path::PathBuf, String)>> {
    let path = block
        .fields
        .iter()
        .find(|field| field.name.text == text::PATH)?;
    let display_root = std::path::Path::new(&super::find::display_root(entry))
        .join(&path.value.value)
        .display()
        .to_string();
    Some(
        fs.canonicalize(&entry.root.join(&path.value.value))
            .map(|root| (root, display_root)),
    )
}

/// 検査済みの入口と設定の構文木から、依存の別名と根の表を作り直す。
pub fn dependency_roots(
    entry: &super::EntrySpec,
    fs: &dyn ModuleFs,
    modules: &super::ModuleTable,
    asts: &[Module],
) -> std::io::Result<std::collections::BTreeMap<String, (std::path::PathBuf, String)>> {
    let mut roots = std::collections::BTreeMap::new();
    for module in modules
        .iter()
        .filter(|module| matches!(module.kind, ModuleKind::Entry | ModuleKind::Config))
    {
        let ast = asts
            .get(usize::try_from(module.id.0).map_err(std::io::Error::other)?)
            .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
        for item in &ast.header {
            if let HeaderItem::Dependency(block) = item {
                // path の欠落は構文解析器が報告するので、I/O の失敗を重ねない。
                if let Some(location) = dependency_location(entry, fs, block) {
                    roots.insert(block.name.text.clone(), location?);
                }
            }
        }
    }
    Ok(roots)
}

struct BreakingChange {
    version: Version,
    summary: &'static str,
    help: &'static str,
}

// 今まで誤りだった書き方を加える変更は、既存のコードの互換性を壊さない。
const BREAKING_CHANGES: &[BreakingChange] = &[
    BreakingChange {
        version: Version(0, 0, 5),
        summary: text::NAMED_ARGUMENTS_CHANGE,
        help: text::NAMED_ARGUMENTS_MIGRATION,
    },
    BreakingChange {
        version: Version(0, 0, 6),
        summary: text::KEYWORDS_OPEN_TYPES_TRY_CHANGE,
        help: text::KEYWORDS_OPEN_TYPES_TRY_MIGRATION,
    },
    BreakingChange {
        version: Version(0, 0, 7),
        summary: text::LOADER_ENVIRONMENT_CHANGE,
        help: text::LOADER_ENVIRONMENT_MIGRATION,
    },
    BreakingChange {
        version: Version(0, 0, 8),
        summary: text::CHARACTER_COVERAGE_CHANGE,
        help: text::CHARACTER_COVERAGE_MIGRATION,
    },
    BreakingChange {
        version: Version(0, 0, 9),
        summary: text::CONSTANT_REGEX_CHANGE,
        help: text::CONSTANT_REGEX_MIGRATION,
    },
    BreakingChange {
        version: Version(0, 0, 10),
        summary: text::SYNTAX_BATCH4_CHANGE,
        help: text::SYNTAX_BATCH4_MIGRATION,
    },
    BreakingChange {
        version: Version(0, 0, 11),
        summary: text::SYNTAX_BATCH5_CHANGE,
        help: text::SYNTAX_BATCH5_MIGRATION,
    },
    BreakingChange {
        version: Version(0, 0, 12),
        summary: text::SYNTAX_BATCH6_CHANGE,
        help: text::SYNTAX_BATCH6_MIGRATION,
    },
    BreakingChange {
        version: Version(0, 0, 13),
        summary: text::SCOPED_EFFECT_OPERATIONS_CHANGE,
        help: text::SCOPED_EFFECT_OPERATIONS_HELP,
    },
    BreakingChange {
        version: Version(0, 0, 14),
        summary: text::REFINEMENT_RELEASE_CHANGE,
        help: text::REFINEMENT_RELEASE_MIGRATION,
    },
    BreakingChange {
        version: Version(0, 0, 15),
        summary: text::VERSION_0_15_CHANGE,
        help: text::VERSION_0_15_MIGRATION,
    },
];

pub(crate) use crate::syntax::header::keyword;

/// 根として読む場合と依存として読む場合で、設定ファイルの規則を共有する。
pub fn check_header(module: &Module, kind: ModuleKind) -> Vec<Diagnostic> {
    check_header_at(module, kind, false)
}

/// 単体とプロジェクトで、入口に書ける先頭の項目を分ける。
pub(super) fn check_entry_header(module: &Module, form: EntryForm) -> Vec<Diagnostic> {
    check_header_at(module, ModuleKind::Entry, form == EntryForm::SingleFile)
}

fn check_header_at(module: &Module, kind: ModuleKind, single_file_entry: bool) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let Some(current) = parse_version(env!("CARGO_PKG_VERSION")) else {
        diagnostics.push(super::internal_error(format!(
            "invalid interpreter version {:?}",
            env!("CARGO_PKG_VERSION")
        )));
        return diagnostics;
    };
    for item in &module.header {
        let (name, span) = keyword(item);
        match item {
            HeaderItem::Dependency(block) => {
                check_misplaced_limit_fields(block, text::DEPENDENCY_BLOCK, kind, &mut diagnostics);
            }
            HeaderItem::Package(block) => {
                check_misplaced_limit_fields(block, text::PACKAGE_BLOCK, kind, &mut diagnostics);
            }
            HeaderItem::Language(_) | HeaderItem::Limits(_) => {}
        }
        if single_file_entry && matches!(item, HeaderItem::Dependency(_)) {
            diagnostics.push(
                DiagBuilder::new(DiagCode::E0932)
                    .primary(span)
                    .help("project")
                    .build(),
            );
        } else if let HeaderItem::Limits(block) = item {
            if let Some(role) = settings::ConfigRole::of_kind(kind) {
                for field in &block.fields {
                    diagnostics.extend(settings::unknown_limit_field(field, role));
                }
            } else {
                let place = if kind == ModuleKind::Entry {
                    text::STARTING_FILE
                } else {
                    text::IMPORTED_MODULE
                };
                diagnostics.push(misplaced_limit(name, place, span).build());
            }
        } else if matches!(kind, ModuleKind::User | ModuleKind::Package) {
            diagnostics.push(
                DiagBuilder::new(if matches!(item, HeaderItem::Package(_)) {
                    DiagCode::E0910
                } else {
                    DiagCode::E0909
                })
                .arg("item", name)
                .primary(span)
                .build(),
            );
        } else {
            if let HeaderItem::Package(_) = item
                && !matches!(kind, ModuleKind::Config | ModuleKind::PackageConfig)
            {
                diagnostics.push(DiagBuilder::new(DiagCode::E0910).primary(span).build());
            }
            if let HeaderItem::Language(decl) = item
                && let Some(diagnostic) = check_language(decl, current, BREAKING_CHANGES)
            {
                diagnostics.push(diagnostic);
            }
        }
    }
    if matches!(kind, ModuleKind::Config | ModuleKind::PackageConfig) {
        if let Some(span) = module
            .imports
            .iter()
            .map(|item| item.span)
            .chain(module.decls.iter().map(|decl| decl.span))
            .chain(module.file_uses.iter().map(|uses| uses.span))
            .min_by_key(|span| span.start)
        {
            diagnostics.push(DiagBuilder::new(DiagCode::E0912).primary(span).build());
        }
        if let Some(block) = module.header.iter().find_map(|item| match item {
            HeaderItem::Package(block) => Some(block),
            HeaderItem::Language(_) | HeaderItem::Dependency(_) | HeaderItem::Limits(_) => None,
        }) {
            if !module
                .header
                .iter()
                .any(|item| matches!(item, HeaderItem::Language(_)))
            {
                diagnostics.push(
                    DiagBuilder::new(DiagCode::E0914)
                        .arg("package", &block.name.text)
                        .primary(block.name.span)
                        .build(),
                );
            }
            for item in &module.header {
                if matches!(item, HeaderItem::Dependency(_)) {
                    diagnostics.push(
                        DiagBuilder::new(DiagCode::E0915)
                            .arg("package", &block.name.text)
                            .primary(keyword(item).1)
                            .secondary(block.name.span, "package")
                            .build(),
                    );
                }
            }
        }
    }
    diagnostics
}

fn misplaced_limit(item: &str, place: &str, span: crate::base::Span) -> DiagBuilder {
    DiagBuilder::new(DiagCode::E0931)
        .arg("item", item)
        .arg("place", place)
        .primary(span)
}

fn check_misplaced_limit_fields(
    block: &HeaderBlock,
    place: &str,
    kind: ModuleKind,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for field in &block.fields {
        let name = field.name.text.as_str();
        if LIMIT_FIELDS.contains(&name) {
            let mut diagnostic = misplaced_limit(name, place, field.name.span);
            // 移す先で使えない欄に移動を案内しない（設計書 02-10「Suggestions」）。
            if settings::ConfigRole::of_kind(kind)
                .is_some_and(|role| role.allowed_fields().contains(&name))
            {
                diagnostic = diagnostic.help("limits");
            }
            diagnostics.push(diagnostic.build());
        }
    }
}

/// 同じ種類の設定を入口と設定ファイルの両方に書いた位置を示す。
pub(crate) fn check_overlap(entry: &Module, config: &Module, display: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for name in [text::LANGUAGE, text::DEPENDENCY] {
        let first = entry.header.iter().find(|item| keyword(item).0 == name);
        let other = config.header.iter().find(|item| keyword(item).0 == name);
        if let (Some(first), Some(other)) = (first, other) {
            diagnostics.push(
                DiagBuilder::new(DiagCode::E0911)
                    .arg("what", format!("`{name}`"))
                    .arg("file", display)
                    .primary(keyword(first).1)
                    .secondary(keyword(other).1, "other")
                    .build(),
            );
        }
    }
    diagnostics
}

fn check_language(
    decl: &LanguageDecl,
    current: Version,
    changes: &[BreakingChange],
) -> Option<Diagnostic> {
    // 書式の誤りは構文解析器が報告するので、ここでは重ねて報告しない。
    let version = parse_version(&decl.version.value)?;
    if version > current {
        return Some(
            DiagBuilder::new(DiagCode::E0907)
                .arg("version", version.to_string())
                .arg("current", current.to_string())
                .primary(decl.version.span)
                .build(),
        );
    }
    let mut applicable: Vec<_> = changes
        .iter()
        .filter(|change| version < change.version && change.version <= current)
        .collect();
    applicable.sort_by_key(|change| change.version);
    let first = applicable.first()?;
    let mut diagnostic = DiagBuilder::new(DiagCode::E0908)
        .arg("version", version.to_string())
        .arg("changed", first.version.to_string())
        .primary(decl.version.span)
        .build();
    // 各変更の引数を共有すると最後の文で上書きされるため、主文の構築後に項目を加える
    // （設計書 02-10「Internal representation of diagnostics」、06-09「Settings file checking」）。
    for change in applicable {
        diagnostic.notes.push(crate::diag::codes::fill_template(
            text::LANGUAGE_CHANGE,
            &[
                ("version", change.version.to_string()),
                ("summary", change.summary.to_owned()),
            ],
        ));
        diagnostic.helps.push(Help {
            message: change.help.to_owned(),
            edits: Vec::new(),
        });
    }
    Some(diagnostic)
}

#[cfg(test)]
// 互換性の表の並びに依存しない比較を確かめるため、比較が受け取る表だけを差し替える。
// テストの失敗は panic で表す（AGENTS.md「`#[allow]` を書いてよい箇所」）。
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::base::SourceKind;
    use crate::syntax::parser::test_support::parse_source;

    // 処理系の版の契約が壊れたリリースを、配布する前に検出する。
    #[test]
    fn interpreter_version_has_three_numbers() {
        assert!(parse_version(env!("CARGO_PKG_VERSION")).is_some());
    }

    #[test]
    fn version_format_and_order() {
        for value in ["0.0.0", "0.0.3", "1.10.2", "18446744073709551615.0.0"] {
            assert!(parse_version(value).is_some(), "{value}");
        }
        for value in [
            "",
            "1.2",
            "1.2.3.4",
            "01.2.3",
            "1.02.3",
            "1.2.03",
            "-1.0.0",
            "1.2.3-beta",
            "1.2.３",
            "1..3",
            "1.2.3 ",
            "18446744073709551616.0.0",
        ] {
            assert!(parse_version(value).is_none(), "{value}");
        }
        assert!(parse_version("1.10.0") > parse_version("1.2.99"));
        assert!(parse_version("2.0.0") > parse_version("1.99.99"));
    }

    #[test]
    fn version_check_reports_all_applicable_changes_in_version_order() {
        let (out, _) = parse_source("language \"0.0.3\"", SourceKind::User);
        let HeaderItem::Language(decl) = &out.module.header[0] else {
            panic!()
        };
        let changes = [
            BreakingChange {
                version: Version(0, 0, 6),
                summary: text::KEYWORDS_OPEN_TYPES_TRY_CHANGE,
                help: text::KEYWORDS_OPEN_TYPES_TRY_MIGRATION,
            },
            BreakingChange {
                version: Version(0, 0, 5),
                summary: text::NAMED_ARGUMENTS_CHANGE,
                help: text::NAMED_ARGUMENTS_MIGRATION,
            },
            BreakingChange {
                version: Version(0, 0, 9),
                summary: "future change",
                help: "future migration",
            },
            BreakingChange {
                version: Version(0, 0, 0),
                summary: "already included",
                help: "already migrated",
            },
        ];
        assert!(check_language(decl, Version(0, 0, 3), &changes).is_none());
        assert!(check_language(decl, Version(0, 0, 8), &[]).is_none());
        let diag = check_language(decl, Version(0, 0, 8), &changes).unwrap();
        assert_eq!(diag.code, Some(DiagCode::E0908));
        assert_eq!(
            diag.message,
            "this file was written for Benitoite 0.0.3, and the language changed incompatibly in 0.0.5"
        );
        let notes = [
            "0.0.5: calls with two or more parameters require named arguments; function types and higher-order contracts require parameter names, and function values must match those names in order",
            "0.0.6: `die` is reserved; IOErrorKind, NetworkErrorKind, Json.ParseError, and Csv.ParseError are @extensible; return values must start on the same physical line as `return`",
        ];
        let helps = [
            "see the 0.0.5 section of CHANGELOG.md for named arguments and named function types",
            "rename user-defined names spelled `die`; outside the defining package, add an unguarded `case other` or `case _` to cover future @extensible values in matches, and use a variable or `_` instead of destructuring them in bindings; record `..` covers only declared fields, while construction, updates, and getters keep their declared field contracts; start each return value on the same physical line as `return` (the value may continue across lines after it starts); use `try value or return`, `try value or die`, or `try value or die(message)` to make the failure action explicit; bare `try value` still returns failure from the innermost function or lambda; see CHANGELOG.md for migration details",
        ];
        assert_eq!(diag.notes, notes);
        assert_eq!(diag.helps.len(), 2);
        assert_eq!(
            diag.helps[0].message,
            "see the 0.0.5 section of CHANGELOG.md for named arguments and named function types"
        );
        assert!(diag.helps[0].edits.is_empty());
        assert_eq!(diag.helps[1].message, helps[1]);
        assert!(diag.helps[1].edits.is_empty());
        assert_eq!(diag.primary.unwrap().span, decl.version.span);
        assert_eq!(
            check_language(decl, Version(0, 0, 2), &changes)
                .unwrap()
                .code,
            Some(DiagCode::E0907)
        );

        for (version, current, first) in [
            ("0.0.0", Version(0, 0, 6), 0),
            ("0.0.3", Version(0, 0, 6), 0),
            ("0.0.4", Version(0, 0, 6), 0),
            ("0.0.5", Version(0, 0, 6), 1),
            ("0.0.6", Version(0, 0, 6), 2),
            ("0.0.7", Version(0, 0, 6), 2),
        ] {
            let (out, _) = parse_source(&format!("language \"{version}\""), SourceKind::User);
            let HeaderItem::Language(decl) = &out.module.header[0] else {
                panic!()
            };
            let diagnostic = check_language(decl, current, &changes);
            if version == "0.0.6" {
                assert!(diagnostic.is_none());
                continue;
            }
            let diagnostic = diagnostic.unwrap();
            assert_eq!(diagnostic.primary.unwrap().span, decl.version.span);
            assert!(diagnostic.secondary.is_empty());
            if version == "0.0.7" {
                assert_eq!(diagnostic.code, Some(DiagCode::E0907));
                assert_eq!(
                    diagnostic.message,
                    "this file needs Benitoite 0.0.7 or later, but this is Benitoite 0.0.6"
                );
                assert!(diagnostic.notes.is_empty());
                assert!(diagnostic.helps.is_empty());
                continue;
            }
            assert_eq!(diagnostic.code, Some(DiagCode::E0908));
            assert_eq!(
                diagnostic.message,
                format!(
                    "this file was written for Benitoite {version}, and the language changed incompatibly in {}",
                    if first == 0 { "0.0.5" } else { "0.0.6" }
                )
            );
            assert_eq!(diagnostic.notes, notes[first..]);
            assert_eq!(
                diagnostic.helps,
                helps[first..]
                    .iter()
                    .map(|message| Help {
                        message: (*message).to_owned(),
                        edits: Vec::new(),
                    })
                    .collect::<Vec<_>>()
            );
        }

        // 本番の変更表を使い、提供版の変更前後で案内の適用境界を確かめる。
        // 現在版より後の変更は出さない（設計書 06-09「Settings file checking」）。
        let notes = [
            notes[0],
            notes[1],
            "0.0.7: Command.environment rejects names starting with DYLD_ or LD_ (ASCII case-insensitive), including build-tool variables such as LD_RUN_PATH",
            "0.0.8: Character ranges covering all Unicode scalar values are exhaustive; a following catch-all is unreachable",
            "0.0.9: direct Regex.compile calls reject invalid constant sources with E0457 or E0458; direct Scope checks reject invalid known arguments with E0459 through E0462",
            "0.0.10: `block` is reserved; Integer ranges covering the full signed 64-bit domain are exhaustive and a following catch-all is unreachable",
            "0.0.11: derive uses inventory 3 and generator 3.1.0; try-actions uses inventory and manifest 2; package effect records now recognize prelude Log and file-level declarations",
            "0.0.12: each WASM Store limits live component handles to 100,000; excess allocation stops with R0906",
            "0.0.13: scoped operations were added to File.Read, File.Write, and Http.Connect; handlers that cover only their earlier operations, such as a handler with only an Http.send clause, are partial and leave the effect unhandled",
            "0.0.14: file targets do not read adjacent package.bnt and reject dependency declarations; ScopeError adds At; ten Range functions rename their parameter from value to checked; NonEmptyList is a refinement of List and can no longer be a type class implementation target; in a function declaration, a same-line opening parenthesis immediately following a result type name or its type arguments starts value arguments",
            "0.0.15: types without value parameters, including type aliases, reject empty value arguments `()` with E0402; component handle limits count allocated slots and active lends rather than live handles; WIT `map` types whose values contain a component handle, or whose keys are not integers, `bool`, `char`, or `string`, are rejected; external-function parameter and result types deeper than 97 are rejected",
        ];
        let helps = [
            helps[0],
            helps[1],
            "review explicit settings of DYLD_ and LD_ variables, including LD_RUN_PATH used by build tools; run and runAttached return IOErrorKind.InvalidInput before starting a child; inherited variables are unchanged; update the language declaration to the current version after reviewing the script, update dependency hashes, and see CHANGELOG.md for migration details",
            "review full-domain Character matches and remove unreachable branches or move their work into reachable branches; keep catch-alls for guarded Character ranges and Integer ranges; update E0601 character witness snapshots, language declarations to the current version, and dependency hashes; see the 0.0.8 section of CHANGELOG.md",
            "to test Result.Error, pass the pattern to a normal function whose parameters are used by Regex.compile or Scope checks; review constant patterns, language declarations and dependency hashes; see the 0.0.9 section of CHANGELOG.md",
            "rename identifiers spelled `block`; review full-domain Integer matches and remove unreachable branches or correct their intervals; keep catch-alls for guarded or incomplete ranges; review Log and SourceLocation prelude names, explicit Log permissions, width-specific numeric warnings under --deny-warnings, and derive version 3 records; update language declarations to the current version and dependency hashes after reviewing the source; see the 0.0.10 section of CHANGELOG.md",
            "recheck old derive records with a fresh preview that verifies source bodies and hashes, apply with its reviewed manifest hash, then check; regenerate and review old try-actions manifests; review Log records and package update effect additions and removals; update language declarations and dependency hashes after reviewing the source; see the 0.0.11 section of CHANGELOG.md",
            "review WASM guests and drop component handles they no longer need, including across stateful calls; review local interval warnings under --deny-warnings, inspection intervalAnalysis fields, and JSON/Property derive targets with file-level uses; update language declarations to the current version and dependency hashes after reviewing the source; see the 0.0.12 section of CHANGELOG.md",
            "the File.Read effect declares 13 operations, File.Write 16, and Http.Connect send and sendIn; a handler without every operation of an effect leaves that effect in the effect contract",
            "pass the project directory to run, check, or test when using settings or dependencies; add a ScopeError.At arm to matches that covered only the six earlier constructors; keep the absolute Path APIs for absolute paths and use the At APIs with explicit bases for relative paths; change value: to checked: in affected named Range calls and update corresponding function type parameter names; where the expected function type requires a parameter named value, wrap affected Range functions in a lambda with an annotated value parameter or a helper function with that parameter name; implement user-defined type classes for List instead of NonEmptyList and handle non-emptiness separately; annotate NonEmptyList types in invariant positions such as Reference and Set; replace partial applications of Property.integer that fix one bound, even in a pipe, with a lambda with an annotated parameter; rewrite host patterns naming only IPv4-mapped IPv6 addresses in IPv4 form to avoid W0405 under --deny-warnings; move a function body that starts with a parenthesis to the next line; review source and dependencies, then update language declarations to the current version and run benitoite package update to recompute dependency hashes; see the 0.0.14 section of CHANGELOG.md",
            "remove the empty value-argument parentheses from types without value parameters, for example write `NonEmptyList[Integer]` instead of `NonEmptyList[Integer]()`; drop unused guest handles knowing that the slot count does not decrease; replace WIT `map` types whose values contain a component handle or whose keys are not integers, `bool`, `char`, or `string`; simplify external-function parameter and result types deeper than 97, which report E1010",
        ];
        let change_versions = [
            "0.0.5", "0.0.6", "0.0.7", "0.0.8", "0.0.9", "0.0.10", "0.0.11", "0.0.12", "0.0.13",
            "0.0.14", "0.0.15",
        ];
        for (current_text, current, end) in [
            ("0.0.6", Version(0, 0, 6), 2),
            ("0.0.7", Version(0, 0, 7), 3),
            ("0.0.8", Version(0, 0, 8), 4),
            ("0.0.9", Version(0, 0, 9), 5),
            ("0.0.10", Version(0, 0, 10), 6),
            ("0.0.11", Version(0, 0, 11), 7),
            ("0.0.12", Version(0, 0, 12), 8),
            ("0.0.13", Version(0, 0, 13), 9),
            ("0.0.14", Version(0, 0, 14), 10),
            ("0.0.15", Version(0, 0, 15), 11),
        ] {
            for (version, first) in [
                ("0.0.0", 0),
                ("0.0.3", 0),
                ("0.0.4", 0),
                ("0.0.5", 1),
                ("0.0.6", 2),
                ("0.0.7", 3),
                ("0.0.8", 4),
                ("0.0.9", 5),
                ("0.0.10", 6),
                ("0.0.11", 7),
                ("0.0.12", 8),
                ("0.0.13", 9),
                ("0.0.14", 10),
                ("0.0.15", 11),
                ("99.0.0", 11),
            ] {
                let (out, _) = parse_source(&format!("language \"{version}\""), SourceKind::User);
                let HeaderItem::Language(decl) = &out.module.header[0] else {
                    panic!()
                };
                let diagnostic = check_language(decl, current, BREAKING_CHANGES);
                if version == current_text {
                    assert!(diagnostic.is_none());
                    continue;
                }
                let diagnostic = diagnostic.unwrap();
                assert_eq!(diagnostic.primary.unwrap().span, decl.version.span);
                assert!(diagnostic.secondary.is_empty());
                if parse_version(version).unwrap() > current {
                    assert_eq!(diagnostic.code, Some(DiagCode::E0907));
                    assert_eq!(
                        diagnostic.message,
                        format!(
                            "this file needs Benitoite {version} or later, but this is Benitoite {current_text}"
                        )
                    );
                    assert!(diagnostic.notes.is_empty());
                    assert!(diagnostic.helps.is_empty());
                    continue;
                }
                assert_eq!(diagnostic.code, Some(DiagCode::E0908));
                assert_eq!(
                    diagnostic.message,
                    format!(
                        "this file was written for Benitoite {version}, and the language changed incompatibly in {}",
                        change_versions[first]
                    )
                );
                assert_eq!(diagnostic.notes, notes[first..end]);
                assert_eq!(
                    diagnostic.helps,
                    helps[first..end]
                        .iter()
                        .map(|message| Help {
                            message: (*message).to_owned(),
                            edits: Vec::new(),
                        })
                        .collect::<Vec<_>>()
                );
            }
        }
    }
}
