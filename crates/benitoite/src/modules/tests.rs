//! 読み込みの段の契約の検査（設計書 02-02「Sources and file IDs」、
//! 02-04「Module lookup」「Dependency graph and cycle detection」）。
//! 探索規則・ID の対応・診断の位置と順・循環を公開の読み込みの結果で確かめる。
//! 既存の構文解析のテストでは届かない、複数のソースと外部のファイルシステムの境界を扱う。

// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use super::*;
use crate::base::{BytePos, FileId, SourceKind, Span};
use crate::diag::{DiagCode, Diagnostic, Edit};
use crate::prelude::STDLIB;
use memfs::{MemFs, load_files, load_project_files};

const MAIN: &str = "function main() -> Unit\n  return ()\nend function\n";

// 通常の CLI では二回の読み込みの間に変更を差し込めないため、実ファイルとローダで
// 設定の出現と差し替えを確かめる（設計書 06-04「Doc examples」）。
#[test]
fn doc_inherits_settings_observed_before_files_change() {
    use crate::cli::tools::doc_examples::VirtualInput;
    use std::fs;

    let project = test_support::Temporary::new();
    let root = &project.0;
    let dep = root.join("library");
    let settings = b"language \"0.0.14\"\r\npackage Library\r\nend package\r\n";
    fs::create_dir(&dep).unwrap();
    fs::write(dep.join("package.bnt"), settings).unwrap();
    fs::write(dep.join("Tools.bnt"), b"").unwrap();
    let hash = package::compute_hash(&RealFs, &dep).unwrap();
    let source = format!(
        "dependency Library\n  path \"library\"\n  hash \"{hash}\"\nend dependency\nimport Library.Tools\n",
    );
    let entry = EntrySpec {
        path: root.join("main.bnt"),
        display_name: String::from("main.bnt"),
        root: root.clone(),
        requested: root.clone(),
        form: EntryForm::Project,
    };
    fs::write(&entry.path, &source).unwrap();
    let loaded = load_program(&entry, &[], &RealFs, &mut IdGen::new());
    assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
    assert!(loaded.config_snapshot.is_none());
    let captured = load_program_with_config(
        &entry,
        &[],
        &RealFs,
        &mut IdGen::new(),
        ConfigInput::Capture,
    );
    assert!(
        captured.diagnostics.is_empty(),
        "{:?}",
        captured.diagnostics
    );
    let snapshot = captured.config_snapshot.unwrap();

    fs::write(
        root.join("package.bnt"),
        b"limits\n  proof-steps \"0\"\nend limits\n",
    )
    .unwrap();
    let input = VirtualInput::new(
        &entry,
        source.as_bytes(),
        source.as_bytes(),
        String::from("main.bnt:1:doc:1"),
        false,
    )
    .with_configs(&snapshot);
    let dependency_config = dep.join("package.bnt");
    for replacement in [Some(b"language \"99.0.0\"\n"), None] {
        if let Some(bytes) = replacement {
            fs::write(&dependency_config, bytes).unwrap();
        } else {
            fs::remove_file(&dependency_config).unwrap();
        }
        let replayed = load_program_with_config(
            &input.entry,
            &[],
            &input,
            &mut IdGen::new(),
            ConfigInput::Replay(&snapshot),
        );
        assert!(
            replayed.diagnostics.is_empty(),
            "{:?}",
            replayed.diagnostics
        );
        assert!(replayed.config_snapshot.is_none());
        assert!(
            replayed
                .modules
                .find(&module_path("Library.Tools"))
                .is_some()
        );
        let configs: Vec<_> = replayed
            .sources
            .iter()
            .filter(|(_, source)| source.name().ends_with("package.bnt"))
            .map(|(_, source)| (source.name(), source.text()))
            .collect();
        assert_eq!(configs, [("library/package.bnt", settings.as_slice())]);
    }
}

// 関門: File と Scope だけの利用では標準の型クラスを読み込まない。
// Scope の表示のために Trait への依存を戻す退行を、公開 loader の出力で捕まえる。
// 既存の表示の実行検査は、余分に読み込んでも成功する。差し込み口は増やさない。
#[test]
fn file_and_scope_do_not_load_standard_traits() {
    for imported in ["Benitoite.Unofficial.IO.File", "Benitoite.Unofficial.Scope"] {
        let source = format!("import {imported}\n{MAIN}");
        let (output, _) = load_files(&[("main.bnt", &source)]);
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        assert!(
            output
                .modules
                .find(&module_path("Benitoite.Scope"))
                .is_some()
        );
        assert!(
            output
                .modules
                .find(&module_path("Benitoite.Trait"))
                .is_none(),
            "{imported} loaded Trait"
        );
    }
}

// spec: 01-03 Dependency declarations and `package.bnt`
#[test]
fn language_versions_check_the_release_boundary_in_each_header_location() {
    for location in ["entry", "config", "dependency"] {
        for (version, expected) in [
            ("0.0.0", Some(DiagCode::E0908)),
            ("0.0.3", Some(DiagCode::E0908)),
            ("0.0.4", Some(DiagCode::E0908)),
            ("0.0.5", Some(DiagCode::E0908)),
            ("0.0.6", Some(DiagCode::E0908)),
            ("0.0.7", Some(DiagCode::E0908)),
            ("0.0.8", Some(DiagCode::E0908)),
            ("0.0.9", Some(DiagCode::E0908)),
            ("0.0.10", Some(DiagCode::E0908)),
            ("0.0.11", Some(DiagCode::E0908)),
            ("0.0.12", Some(DiagCode::E0908)),
            ("0.0.13", Some(DiagCode::E0908)),
            ("0.0.14", None),
            ("99.0.0", Some(DiagCode::E0907)),
        ] {
            let header = format!("language \"{version}\"\n");
            let entry_source = format!("{header}{MAIN}");
            let dependency_source = format!("{header}package Library\nend package\n");
            let files = match location {
                "entry" => vec![("main.bnt", entry_source.as_str())],
                "config" => vec![("main.bnt", MAIN), ("package.bnt", header.as_str())],
                _ => vec![
                    (
                        "main.bnt",
                        "dependency Library\npath \"deps/library\"\nend dependency\nfunction main() -> Unit\nreturn ()\nend function\n",
                    ),
                    ("deps/library/package.bnt", dependency_source.as_str()),
                ],
            };
            let (output, _) = if location == "entry" {
                load_files(&files)
            } else {
                load_project_files(&files)
            };
            assert_eq!(
                codes(&output),
                expected.into_iter().collect::<Vec<_>>(),
                "{location}: {version}"
            );
            assert_aligned(&output);
            let Some(code) = expected else {
                continue;
            };
            let diagnostic = &output.diagnostics[0];
            assert_eq!(primary_text(&output, diagnostic), format!("\"{version}\""));
            if code == DiagCode::E0908 {
                assert_eq!(
                    diagnostic.message,
                    format!(
                        "this file was written for Benitoite {version}, and the language changed incompatibly in {}",
                        match version {
                            "0.0.13" => "0.0.14",
                            "0.0.12" => "0.0.13",
                            "0.0.11" => "0.0.12",
                            "0.0.10" => "0.0.11",
                            "0.0.9" => "0.0.10",
                            "0.0.8" => "0.0.9",
                            "0.0.7" => "0.0.8",
                            "0.0.6" => "0.0.7",
                            "0.0.5" => "0.0.6",
                            _ => "0.0.5",
                        }
                    )
                );
                let first = match version {
                    "0.0.13" => 9,
                    "0.0.12" => 8,
                    "0.0.11" => 7,
                    "0.0.10" => 6,
                    "0.0.9" => 5,
                    "0.0.8" => 4,
                    "0.0.7" => 3,
                    "0.0.6" => 2,
                    "0.0.5" => 1,
                    _ => 0,
                };
                let notes = [
                    "0.0.5: calls with two or more parameters require named arguments; function types and higher-order contracts require parameter names, and function values must match those names in order",
                    "0.0.6: `die` is reserved; IOErrorKind, NetworkErrorKind, Json.ParseError, and Csv.ParseError are @extensible; return values must start on the same physical line as `return`",
                    "0.0.7: Command.environment rejects names starting with DYLD_ or LD_ (ASCII case-insensitive), including build-tool variables such as LD_RUN_PATH",
                    "0.0.8: Character ranges covering all Unicode scalar values are exhaustive; a following catch-all is unreachable",
                    "0.0.9: direct Regex.compile calls reject invalid constant sources with E0457 or E0458; direct Scope checks reject invalid known arguments with E0459 through E0462",
                    "0.0.10: `block` is reserved; Integer ranges covering the full signed 64-bit domain are exhaustive and a following catch-all is unreachable",
                    "0.0.11: derive uses inventory 3 and generator 3.1.0; try-actions uses inventory and manifest 2; package effect records now recognize prelude Log and file-level declarations",
                    "0.0.12: each WASM Store limits live component handles to 100,000; excess allocation stops with R0906",
                    "0.0.13: scoped operations were added to File.Read, File.Write, and Http.Connect; handlers that cover only their earlier operations, such as a handler with only an Http.send clause, are partial and leave the effect unhandled",
                    "0.0.14: file targets do not read adjacent package.bnt and reject dependency declarations; ScopeError adds At; ten Range functions rename their parameter from value to checked; NonEmptyList is a refinement of List and can no longer be a type class implementation target",
                ];
                let helps = [
                    "see the 0.0.5 section of CHANGELOG.md for named arguments and named function types",
                    "rename user-defined names spelled `die`; outside the defining package, add an unguarded `case other` or `case _` to cover future @extensible values in matches, and use a variable or `_` instead of destructuring them in bindings; record `..` covers only declared fields, while construction, updates, and getters keep their declared field contracts; start each return value on the same physical line as `return` (the value may continue across lines after it starts); use `try value or return`, `try value or die`, or `try value or die(message)` to make the failure action explicit; bare `try value` still returns failure from the innermost function or lambda; see CHANGELOG.md for migration details",
                    "review explicit settings of DYLD_ and LD_ variables, including LD_RUN_PATH used by build tools; run and runAttached return IOErrorKind.InvalidInput before starting a child; inherited variables are unchanged; update the language declaration to the current version after reviewing the script, update dependency hashes, and see CHANGELOG.md for migration details",
                    "review full-domain Character matches and remove unreachable branches or move their work into reachable branches; keep catch-alls for guarded Character ranges and Integer ranges; update E0601 character witness snapshots, language declarations to the current version, and dependency hashes; see the 0.0.8 section of CHANGELOG.md",
                    "to test Result.Error, pass the pattern to a normal function whose parameters are used by Regex.compile or Scope checks; review constant patterns, language declarations and dependency hashes; see the 0.0.9 section of CHANGELOG.md",
                    "rename identifiers spelled `block`; review full-domain Integer matches and remove unreachable branches or correct their intervals; keep catch-alls for guarded or incomplete ranges; review Log and SourceLocation prelude names, explicit Log permissions, width-specific numeric warnings under --deny-warnings, and derive version 3 records; update language declarations to the current version and dependency hashes after reviewing the source; see the 0.0.10 section of CHANGELOG.md",
                    "recheck old derive records with a fresh preview that verifies source bodies and hashes, apply with its reviewed manifest hash, then check; regenerate and review old try-actions manifests; review Log records and package update effect additions and removals; update language declarations and dependency hashes after reviewing the source; see the 0.0.11 section of CHANGELOG.md",
                    "review WASM guests and drop component handles they no longer need, including across stateful calls; review local interval warnings under --deny-warnings, inspection intervalAnalysis fields, and JSON/Property derive targets with file-level uses; update language declarations to the current version and dependency hashes after reviewing the source; see the 0.0.12 section of CHANGELOG.md",
                    "the File.Read effect declares 13 operations, File.Write 16, and Http.Connect send and sendIn; a handler without every operation of an effect leaves that effect in the effect contract",
                    "pass the project directory to run, check, or test when using settings or dependencies; add a ScopeError.At arm to matches that covered only the six earlier constructors; keep the absolute Path APIs for absolute paths and use the At APIs with explicit bases for relative paths; change value: to checked: in affected named Range calls and update corresponding function type parameter names; where the expected function type requires a parameter named value, wrap affected Range functions in a lambda with an annotated value parameter or a helper function with that parameter name; implement user-defined type classes for List instead of NonEmptyList and handle non-emptiness separately; annotate NonEmptyList types in invariant positions such as Reference and Set; replace partial applications of Property.integer that fix one bound, even in a pipe, with a lambda with an annotated parameter; rewrite host patterns naming only IPv4-mapped IPv6 addresses in IPv4 form to avoid W0405 under --deny-warnings; review source and dependencies, then update language declarations to the current version and run benitoite package update to recompute dependency hashes; see the 0.0.14 section of CHANGELOG.md",
                ];
                assert_eq!(diagnostic.notes, notes[first..]);
                assert_eq!(diagnostic.helps.len(), helps.len() - first);
                for (help, expected) in diagnostic.helps.iter().zip(&helps[first..]) {
                    assert_eq!(help.message, *expected);
                    assert!(help.edits.is_empty());
                }
            } else {
                assert_eq!(
                    diagnostic.message,
                    "this file needs Benitoite 99.0.0 or later, but this is Benitoite 0.0.14"
                );
                assert!(diagnostic.notes.is_empty());
                assert!(diagnostic.helps.is_empty());
            }
        }
    }
}

// spec: 01-03 Dependency declarations and `package.bnt`
#[test]
fn dependency_without_path_reports_only_the_missing_field() {
    let source = format!(
        "dependency Fuzzy\n  hash \"sha256:{}\"\nend dependency\n{MAIN}",
        "00".repeat(32)
    );
    let (output, _) = load_project_files(&[("main.bnt", &source)]);
    assert_eq!(codes(&output), vec![DiagCode::E0904]);
}

fn entry(display: &str, form: EntryForm) -> EntrySpec {
    let root = PathBuf::from("/root");
    let path = root.join("main.bnt");
    let requested = match form {
        EntryForm::SingleFile => PathBuf::from("main.bnt"),
        EntryForm::Project => root.clone(),
    };
    EntrySpec {
        path,
        display_name: display.to_owned(),
        root,
        requested,
        form,
    }
}

fn load(fs: &dyn ModuleFs, display: &str, form: EntryForm) -> LoadOutput {
    load_program(&entry(display, form), STDLIB, fs, &mut IdGen::new())
}

fn module_path(name: &str) -> ModulePath {
    ModulePath(name.split('.').map(str::to_owned).collect())
}

fn primary_text<'a>(output: &'a LoadOutput, diagnostic: &Diagnostic) -> &'a str {
    let span = diagnostic.primary.as_ref().unwrap().span;
    let source = output.sources.get(span.file).unwrap();
    std::str::from_utf8(&source.text()[span.start.0 as usize..span.end.0 as usize]).unwrap()
}

fn codes(output: &LoadOutput) -> Vec<DiagCode> {
    output
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.unwrap())
        .collect()
}

fn assert_aligned(output: &LoadOutput) {
    assert_eq!(output.sources.iter().count(), output.modules.modules.len());
    assert_eq!(output.asts.len(), output.modules.modules.len());
    assert_eq!(output.comments.len(), output.asts.len());
    for (index, module) in output.modules.iter().enumerate() {
        assert_eq!(module.id.0 as usize, index);
        assert_eq!(output.asts[index].file, module.id.file());
        assert_eq!(output.modules.get(module.id), Some(module));
        assert_eq!(output.modules.find(&module.name), Some(module));
    }
}

#[test]
fn prelude_order_kinds_and_clock_dependency() {
    let (output, ids) = load_files(&[("main.bnt", MAIN)]);
    assert!(output.diagnostics.is_empty(), "{:#?}", output.diagnostics);
    assert_aligned(&output);
    assert_eq!(output.modules.modules[0].name, ModulePath(vec![]));
    assert_eq!(output.modules.modules[0].kind, ModuleKind::Entry);
    let expected = [
        "Integer",
        "Float",
        "Decimal",
        "RoundingMode",
        "Byte",
        "Character",
        "String",
        "Boolean",
        "List",
        "Map",
        "Set",
        "Option",
        "Result",
        "Pair",
        "Triple",
        "IOError",
        "IOErrorKind",
        "Reference",
        "Lazy",
        "Task",
        "TaskGroup",
        "IO",
        "Assert",
        "Bytes",
        "ByteOrder",
        "NetworkError",
        "NetworkErrorKind",
        "Integer8",
        "Integer16",
        "Integer32",
        "Integer64",
        "UnsignedInteger8",
        "UnsignedInteger16",
        "UnsignedInteger32",
        "UnsignedInteger64",
        "UnsignedInteger",
        "Float32",
        "Float64",
        "SourceLocation",
        "Log",
    ];
    for (index, name) in expected.iter().enumerate() {
        let module = &output.modules.modules[index + 1];
        assert_eq!(module.name.dotted(), format!("Benitoite.{name}"));
        assert_eq!(module.kind, ModuleKind::Prelude);
    }
    assert!(
        output
            .modules
            .find(&module_path("Benitoite.Trait"))
            .is_none()
    );
    for name in ["IOError", "NetworkError"] {
        let module = output
            .modules
            .find(&module_path(&format!("Benitoite.{name}")))
            .unwrap();
        assert!(module.imports.is_empty());
        assert!(module.internal_dependencies.is_empty());
    }
    let clock = &output.modules.modules[expected.len() + 1];
    assert_eq!(clock.name.dotted(), "Benitoite.IO.Clock");
    assert_eq!(clock.kind, ModuleKind::Stdlib);
    let time = output.modules.modules.last().unwrap();
    assert_eq!(time.name.dotted(), "Benitoite.Time");
    assert_eq!(time.kind, ModuleKind::Stdlib);
    assert!(
        clock
            .imports
            .iter()
            .any(|edge| edge.target == Some(time.id))
    );
    let console = &output.modules.modules[expected.len() + 2];
    assert_eq!(console.name.dotted(), "Benitoite.IO.Console");
    assert_eq!(console.kind, ModuleKind::Stdlib);
    let log = output.modules.find(&module_path("Benitoite.Log")).unwrap();
    assert!(
        log.imports
            .iter()
            .any(|edge| edge.target == Some(console.id))
    );
    assert_eq!(output.modules.modules.len(), expected.len() + 4);
    assert!(ids.node_count() > output.asts.len() as u32);
    assert!(
        output
            .sources
            .iter()
            .skip(1)
            .all(|(_, source)| source.kind() == SourceKind::Prelude)
    );
}

#[test]
fn every_stdlib_source_and_its_imports_load_without_cycles() {
    // prelude も明示して取り込むので、その import から始まる循環を取り逃がさない。
    let imports = STDLIB
        .iter()
        .map(|source| format!("import {}\n", find::import_name(source)))
        .collect::<String>();
    let (output, _) = load_files(&[("main.bnt", &(imports + MAIN))]);
    assert!(output.diagnostics.is_empty(), "{:#?}", output.diagnostics);
    assert_eq!(output.modules.modules.len(), STDLIB.len() + 1);
    assert!(
        output
            .modules
            .iter()
            .all(|module| module.imports.iter().all(|edge| edge.target.is_some()))
    );
    assert_aligned(&output);
}

#[test]
fn fifo_order_identity_comments_and_display_names() {
    let source = format!(
        "// entry comment\nimport B\nimport A as Alias\nimport Benitoite.Unofficial.IO.Console\n{MAIN}"
    );
    let fs = MemFs::new(&[
        ("main.bnt", &source),
        ("A.bnt", "import C\nimport Lib.Common\n"),
        ("B.bnt", "import Lib.Common\nimport Lib.Common as Again\n"),
        ("C.bnt", ""),
        ("Lib/Common.bnt", "import Lib.Text\n"),
        ("Lib/Text.bnt", ""),
        ("Unused.bnt", "this must not be parsed"),
    ]);
    let output = load(&fs, "./app/main.bnt", EntryForm::SingleFile);
    let repeated = load(&fs, "./app/main.bnt", EntryForm::SingleFile);
    assert!(output.diagnostics.is_empty(), "{:#?}", output.diagnostics);
    assert_eq!(output.modules, repeated.modules);
    assert_eq!(output.diagnostics, repeated.diagnostics);
    assert_aligned(&output);
    let names: Vec<_> = output
        .modules
        .iter()
        .filter(|module| module.kind != ModuleKind::Prelude)
        .map(|module| module.name.dotted())
        .collect();
    assert_eq!(
        names,
        [
            "",
            "B",
            "A",
            "Benitoite.IO.Console",
            "Benitoite.IO.Clock",
            "Lib.Common",
            "C",
            "Benitoite.Time",
            "Lib.Text"
        ]
    );
    assert_eq!(output.comments[0].len(), 1);
    let common = output.modules.find(&module_path("Lib.Common")).unwrap();
    assert_eq!(
        output.sources.get(common.id.file()).unwrap().name(),
        "./app/Lib/Common.bnt"
    );
    let text = output.modules.find(&module_path("Lib.Text")).unwrap();
    assert_eq!(
        output.sources.get(text.id.file()).unwrap().name(),
        "./app/Lib/Text.bnt"
    );
    let b = output.modules.find(&module_path("B")).unwrap();
    assert_eq!(b.imports[0].target, Some(common.id));
    assert_eq!(b.imports[1].target, Some(common.id));
    let console = output
        .modules
        .find(&module_path("Benitoite.IO.Console"))
        .unwrap();
    assert_eq!(
        output.sources.get(console.id.file()).unwrap().name(),
        "<benitoite>/IO/Console.bnt"
    );
}

#[test]
fn missing_and_case_only_names_do_not_depend_on_fs_case_sensitivity() {
    for insensitive in [false, true] {
        let mut fs = MemFs::new(&[
            ("main.bnt", "import Lib.Text\nimport Lib.Missing\n"),
            ("Lib/text.bnt", ""),
        ]);
        fs.case_insensitive = insensitive;
        // 区別しない設定なら実際に開ける。それでも読み込みの段は一覧で拒む（02-04「Module lookup」）。
        assert_eq!(
            fs.read_file(Path::new("/root/Lib/Text.bnt")).is_ok(),
            insensitive
        );
        let output = load(&fs, "main.bnt", EntryForm::SingleFile);
        assert_eq!(codes(&output), [DiagCode::E0318, DiagCode::E0318]);
        assert_eq!(primary_text(&output, &output.diagnostics[0]), "Lib.Text");
        assert_eq!(
            output.diagnostics[0].notes,
            ["the directory has `text.bnt`, which differs only in upper and lower case"]
        );
        assert_eq!(primary_text(&output, &output.diagnostics[1]), "Lib.Missing");
        assert!(
            output.modules.modules[0]
                .imports
                .iter()
                .all(|edge| edge.target.is_none())
        );
    }
}

#[test]
fn user_similar_names_and_wrong_entry_kinds() {
    let fs = MemFs::new(&[
        (
            "main.bnt",
            "import Lib.Tex\nimport Lib.Dir\nimport Lib.File.Child\n",
        ),
        ("Lib/Text.bnt", ""),
        ("Lib/Texx.bnt", ""),
        ("Lib/Texy.bnt", ""),
        ("Lib/Texz.bnt", ""),
        ("Lib/Dir/Child.bnt", ""),
        ("Lib/File.bnt", ""),
    ]);
    let output = load(&fs, "main.bnt", EntryForm::SingleFile);
    assert_eq!(
        codes(&output),
        [DiagCode::E0318, DiagCode::E0318, DiagCode::E0318]
    );
    assert_eq!(
        output.diagnostics[0].notes,
        ["a similar module exists: Lib.Text, Lib.Texx, Lib.Texy, Lib.Texz"]
    );
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.helps.is_empty())
    );
    assert_eq!(
        primary_text(&output, &output.diagnostics[2]),
        "Lib.File.Child"
    );
}

#[test]
fn symbolic_links_enforce_root_and_entry_but_keep_named_module_identity() {
    let fs_files = [
        (
            "main.bnt",
            "import Lib.Out\nimport Main\nimport Lib.A\nimport Lib.B\nimport Linked.C\n",
        ),
        ("/outside/Evil.bnt", ""),
        ("Lib/Shared.bnt", ""),
        ("Lib/C.bnt", ""),
    ];
    let mut fs = MemFs::new(&fs_files);
    fs.add_link("Lib/Out.bnt", "/outside/Evil.bnt");
    fs.add_link("Main.bnt", "main.bnt");
    fs.add_link("Lib/A.bnt", "Shared.bnt");
    fs.add_link("Lib/B.bnt", "Shared.bnt");
    fs.add_link("Linked", "Lib");
    let output = load(&fs, "main.bnt", EntryForm::SingleFile);
    assert_eq!(codes(&output), [DiagCode::E0319, DiagCode::E0320]);
    assert_eq!(primary_text(&output, &output.diagnostics[0]), "Lib.Out");
    assert_eq!(
        output.diagnostics[0].notes,
        ["`Lib/Out.bnt` resolves to `/outside/Evil.bnt`, outside `/root`"]
    );
    assert_eq!(primary_text(&output, &output.diagnostics[1]), "Main");
    assert_eq!(
        output.diagnostics[1].notes,
        ["`Main` is the starting file of this program"]
    );
    let a = output.modules.find(&module_path("Lib.A")).unwrap();
    let b = output.modules.find(&module_path("Lib.B")).unwrap();
    assert_ne!(a.id, b.id);
    assert!(output.modules.find(&module_path("Linked.C")).is_some());
    assert_aligned(&output);
}

#[test]
fn stdlib_spelling_status_and_reserved_root_diagnostics() {
    for (name, key, suggestion) in [
        (
            "Benitoite.Unofficial.IO.Consol",
            "similar",
            "Benitoite.Unofficial.IO.Console",
        ),
        (
            "Benitoite.IO.Console",
            "unofficial",
            "Benitoite.Unofficial.IO.Console",
        ),
        ("Benitoite.Unofficial.Trait", "standard", "Benitoite.Trait"),
    ] {
        let source = format!("import {name} as Renamed\n{MAIN}");
        let (output, _) = load_files(&[("main.bnt", &source)]);
        assert_eq!(codes(&output), [DiagCode::E0321]);
        let diagnostic = &output.diagnostics[0];
        assert_eq!(primary_text(&output, diagnostic), name);
        let span = diagnostic.primary.as_ref().unwrap().span;
        assert_eq!(
            diagnostic.helps[0].edits,
            [Edit {
                span,
                replacement: suggestion.to_owned()
            }]
        );
        let expected = match key {
            "similar" => format!("a similar module exists: `{suggestion}`"),
            "unofficial" => format!(
                "this module is unofficial in this version and is imported as `{suggestion}`"
            ),
            "standard" => format!(
                "this module is a standard module in this version and is imported as `{suggestion}`"
            ),
            _ => unreachable!(),
        };
        assert_eq!(diagnostic.helps[0].message, expected);
        assert!(diagnostic.notes.is_empty());
    }
    let (output, _) = load_files(&[
        ("main.bnt", "import Benitoite.X\n"),
        ("Benitoite/X.bnt", ""),
    ]);
    assert_eq!(codes(&output), [DiagCode::E0321]);
    assert_eq!(primary_text(&output, &output.diagnostics[0]), "Benitoite.X");
    assert_eq!(
        output.diagnostics[0].notes,
        [
            "names that start with `Benitoite` always refer to the standard library, so `/root/Benitoite` cannot be imported"
        ]
    );
}

#[test]
fn stdlib_last_segment_candidates_precede_distance_and_require_uniqueness() {
    // 距離だけでは見つからないモジュールと、最後の段が曖昧な場合の契約を守る。
    let embedded = [
        StdlibModuleSource {
            path: &["IO", "Console"],
            prelude: false,
            unofficial: true,
            text: "",
        },
        StdlibModuleSource {
            path: &["Other", "Console"],
            prelude: false,
            unofficial: false,
            text: "",
        },
    ];
    for sources in [&embedded[..1], &embedded[..]] {
        let fs = MemFs::new(&[("main.bnt", "import Benitoite.CONSOLE as C")]);
        let output = load_program(
            &entry("main.bnt", EntryForm::SingleFile),
            sources,
            &fs,
            &mut IdGen::new(),
        );
        assert_eq!(codes(&output), [DiagCode::E0321]);
        let d = &output.diagnostics[0];
        assert!(d.notes.is_empty());
        assert_eq!(d.helps.len(), 1);
        if sources.len() == 1 {
            assert_eq!(d.helps[0].message, "use `Benitoite.Unofficial.IO.Console`");
            assert_eq!(
                d.helps[0].edits[0].replacement,
                "Benitoite.Unofficial.IO.Console"
            );
        } else {
            assert_eq!(
                d.helps[0].message,
                "use `Benitoite.Other.Console`, `Benitoite.Unofficial.IO.Console`"
            );
            assert!(d.helps[0].edits.is_empty());
        }
    }
}

#[test]
fn cycles_use_closing_spans_and_do_not_repeat_on_shared_paths() {
    let (output, _) = load_files(&[
        ("main.bnt", "import A\nimport B\nimport C\n"),
        ("A.bnt", "import B\n"),
        ("B.bnt", "import A\n"),
        ("C.bnt", "import C\n"),
    ]);
    assert_eq!(codes(&output), [DiagCode::E0322, DiagCode::E0322]);
    let first = &output.diagnostics[0];
    assert_eq!(first.notes, ["the cycle is A -> B -> A"]);
    let b = output.modules.find(&module_path("B")).unwrap();
    assert_eq!(
        first.primary.as_ref().unwrap().span,
        Span {
            file: b.id.file(),
            start: BytePos(7),
            end: BytePos(8)
        }
    );
    assert_eq!(first.secondary.len(), 1);
    let a = output.modules.find(&module_path("A")).unwrap();
    assert_eq!(
        first.secondary[0].span,
        Span {
            file: a.id.file(),
            start: BytePos(7),
            end: BytePos(8)
        }
    );
    assert_eq!(first.secondary[0].text, "part of the cycle");
    assert_eq!(output.diagnostics[1].notes, ["the cycle is C -> C"]);
    assert_eq!(primary_text(&output, &output.diagnostics[1]), "C");
    assert!(output.diagnostics[1].secondary.is_empty());
}

#[test]
fn dependency_chain_of_2000_modules_uses_no_rust_recursion() {
    let mut fs = MemFs::new(&[("main.bnt", "import M0\n")]);
    for index in 0..2000 {
        let next = (index + 1) % 2000;
        fs.add_file(
            format!("M{index}.bnt"),
            format!("import M{next}\n").into_bytes(),
        );
    }
    let output = load(&fs, "main.bnt", EntryForm::SingleFile);
    assert_eq!(codes(&output), [DiagCode::E0322]);
    assert_eq!(primary_text(&output, &output.diagnostics[0]), "M0");
    assert_eq!(output.diagnostics[0].secondary.len(), 1999);
    assert_aligned(&output);
}

#[test]
fn unreadable_entry_continues_prelude_without_reserving_an_id() {
    let output = load(&MemFs::default(), "missing.bnt", EntryForm::SingleFile);
    assert_eq!(codes(&output), [DiagCode::E0101]);
    assert!(output.diagnostics[0].primary.is_none());
    assert_eq!(output.modules.modules[0].id, ModuleId::of_file(FileId(0)));
    assert_eq!(output.modules.modules[0].name.dotted(), "Benitoite.Integer");
    assert!(
        output
            .modules
            .find(&module_path("Benitoite.IO.Clock"))
            .is_some()
    );
    assert_aligned(&output);
}

#[test]
fn size_limits_reject_sources_without_breaking_ids_or_import_order() {
    for (file_limit, total_limit, reason) in [
        (32, 100, text::SOURCE_TOO_LARGE),
        (64, 48, text::TOTAL_TOO_LARGE),
    ] {
        let mut fs = MemFs::new(&[
            ("main.bnt", "import Big\nimport Small\n"),
            ("Small.bnt", ""),
        ]);
        fs.add_file("Big.bnt", vec![b' '; 33]);
        let output = load::load_with_limits(
            &entry("main.bnt", EntryForm::SingleFile),
            &[],
            &fs,
            &mut IdGen::new(),
            file_limit,
            total_limit,
        );
        assert_eq!(codes(&output), [DiagCode::E0101]);
        assert_eq!(primary_text(&output, &output.diagnostics[0]), "Big");
        assert_eq!(
            output.diagnostics[0].primary.as_ref().unwrap().text,
            "the module is imported here"
        );
        assert_eq!(output.diagnostics[0].notes, [reason]);
        assert_eq!(output.modules.modules.len(), 2);
        assert_eq!(output.modules.modules[0].imports[0].target, None);
        assert_eq!(
            output.modules.modules[0].imports[1].target,
            Some(ModuleId::of_file(FileId(1)))
        );
        assert_aligned(&output);
    }
}

#[test]
fn syntax_and_lexical_errors_precede_import_errors_and_cycles() {
    let mut fs = MemFs::new(&[
        ("main.bnt", "import A\nimport Missing\n"),
        (
            "A.bnt",
            "import B\nimport Absent\nfunction f() -> Unit\n  bind x <-\nend function\n",
        ),
        ("B.bnt", "import A\n"),
    ]);
    fs.add_file("B.bnt", b"import A\n\xff".to_vec());
    let output = load(&fs, "main.bnt", EntryForm::SingleFile);
    let repeated = load(&fs, "main.bnt", EntryForm::SingleFile);
    assert_eq!(output.diagnostics, repeated.diagnostics);
    assert_eq!(output.modules, repeated.modules);
    assert_eq!(codes(&output).first(), Some(&DiagCode::E0318));
    assert_eq!(codes(&output).last(), Some(&DiagCode::E0322));
    let a = output.modules.find(&module_path("A")).unwrap();
    let a_diagnostics: Vec<_> = output
        .diagnostics
        .iter()
        .filter(|diag| {
            diag.code != Some(DiagCode::E0322)
                && diag.primary.as_ref().unwrap().span.file == a.id.file()
        })
        .collect();
    assert!(a_diagnostics.len() >= 2);
    assert_eq!(a_diagnostics.last().unwrap().code, Some(DiagCode::E0318));
    assert_eq!(
        output.diagnostics[output.diagnostics.len() - 2].code,
        Some(DiagCode::E0102)
    );
    assert_eq!(
        output.diagnostics.last().unwrap().notes,
        ["the cycle is A -> B -> A"]
    );
    assert_aligned(&output);
}

#[test]
fn entry_spec_retains_requested_form_and_root() {
    let dir = super::test_support::Temporary::new();
    std::fs::write(dir.0.join("main.bnt"), MAIN).unwrap();

    for requested_dir in [dir.0.clone(), dir.0.join(".")] {
        let main = requested_dir.join("main.bnt");
        let directory = crate::pipeline::entry_spec(&requested_dir).unwrap();
        let file = crate::pipeline::entry_spec(&main).unwrap();

        assert_eq!(directory.path, main);
        assert_eq!(file.path, main);
        assert_eq!(directory.form, EntryForm::Project);
        assert_eq!(file.form, EntryForm::SingleFile);
        // Path の比較では末尾の `.` が等価なので、元の綴りは OsStr で照合する。
        assert_eq!(directory.requested.as_os_str(), requested_dir.as_os_str());
        assert_eq!(directory.root.as_os_str(), requested_dir.as_os_str());
        assert_eq!(file.requested.as_os_str(), main.as_os_str());
        assert_eq!(file.root, dir.0);
    }
}

#[test]
fn real_fs_matches_memory_for_files_imports_and_missing_modules() {
    let dir = super::test_support::Temporary::new();
    let files = [
        ("main.bnt", "import Lib.Text\nimport Missing\n"),
        ("Lib/Text.bnt", ""),
    ];
    std::fs::create_dir(dir.0.join("Lib")).unwrap();
    for (path, source) in files {
        std::fs::write(dir.0.join(path), source).unwrap();
    }
    let real_entry = EntrySpec {
        path: dir.0.join("main.bnt"),
        display_name: "main.bnt".to_owned(),
        root: dir.0.clone(),
        requested: dir.0.join("main.bnt"),
        form: EntryForm::SingleFile,
    };
    let real = load_program(&real_entry, STDLIB, &RealFs, &mut IdGen::new());
    let memory = load(&MemFs::new(&files), "main.bnt", EntryForm::SingleFile);
    assert_eq!(real.modules, memory.modules);
    assert_eq!(real.asts, memory.asts);
    assert_eq!(real.diagnostics, memory.diagnostics);
    assert_eq!(codes(&real), [DiagCode::E0318]);
    assert_eq!(primary_text(&real, &real.diagnostics[0]), "Missing");
    std::fs::write(dir.0.join("main.bnt"), MAIN).unwrap();
    let one = load_program(&real_entry, STDLIB, &RealFs, &mut IdGen::new());
    let (expected, _) = load_files(&[("main.bnt", MAIN)]);
    assert_eq!(one.modules, expected.modules);
    assert_eq!(one.diagnostics, expected.diagnostics);

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/modules/f05_imports");
    let example = load_program(
        &EntrySpec {
            path: root.join("main.bnt"),
            display_name: "f05_imports/main.bnt".to_owned(),
            requested: root.join("main.bnt"),
            root,
            form: EntryForm::SingleFile,
        },
        STDLIB,
        &RealFs,
        &mut IdGen::new(),
    );
    assert!(example.diagnostics.is_empty(), "{:#?}", example.diagnostics);
    for name in ["Lib.Text", "Lib.Geometry.Shape", "Benitoite.IO.Console"] {
        assert!(example.modules.find(&module_path(name)).is_some());
    }
}

// ModuleFs だけを置き換えて、OS の失敗を決まった位置で起こす（07-03「Test design principles」）。
struct FailingFs {
    memory: MemFs,
    read: Option<PathBuf>,
    list: Option<PathBuf>,
    canonical: Option<PathBuf>,
}

impl ModuleFs for FailingFs {
    fn read_file(&self, path: &Path) -> io::Result<Vec<u8>> {
        if self.read.as_deref() == Some(path) {
            Err(io::Error::from(io::ErrorKind::PermissionDenied))
        } else {
            self.memory.read_file(path)
        }
    }
    fn list_dir(&self, path: &Path) -> io::Result<Vec<DirEntryName>> {
        if self.list.as_deref() == Some(path) {
            Err(io::Error::from(io::ErrorKind::PermissionDenied))
        } else {
            self.memory.list_dir(path)
        }
    }
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        if self.canonical.as_deref() == Some(path) {
            Err(io::Error::from(io::ErrorKind::PermissionDenied))
        } else {
            self.memory.canonicalize(path)
        }
    }
}

#[test]
fn io_failures_keep_each_import_and_continue_loading_readable_modules() {
    for (read, list, canonical, expected, count) in [
        (Some("/root/Lib/A.bnt"), None, None, DiagCode::E0101, 3),
        (None, Some("/root/Lib"), None, DiagCode::E0318, 3),
        (None, None, Some("/root"), DiagCode::E0318, 3),
        (None, None, Some("/root/Lib/A.bnt"), DiagCode::E0101, 3),
    ] {
        let fs = FailingFs {
            memory: MemFs::new(&[
                (
                    "main.bnt",
                    "import Lib.A\nimport B\nimport Lib.A as Again\n",
                ),
                ("Lib/A.bnt", ""),
                ("B.bnt", "import Lib.A\n"),
            ]),
            read: read.map(PathBuf::from),
            list: list.map(PathBuf::from),
            canonical: canonical.map(PathBuf::from),
        };
        let output = load(&fs, "main.bnt", EntryForm::SingleFile);
        assert_eq!(codes(&output), vec![expected; count]);
        assert!(output.modules.find(&module_path("Lib.A")).is_none());
        assert!(
            output
                .modules
                .find(&module_path("Benitoite.IO.Clock"))
                .is_some()
        );
        assert_aligned(&output);
        for (index, diagnostic) in output.diagnostics.iter().enumerate() {
            let expected_name = if canonical == Some("/root") && index == 1 {
                "B"
            } else {
                "Lib.A"
            };
            assert_eq!(primary_text(&output, diagnostic), expected_name);
            if expected == DiagCode::E0101 {
                assert_eq!(
                    diagnostic.primary.as_ref().unwrap().text,
                    "the module is imported here"
                );
                assert_eq!(
                    diagnostic.notes,
                    [io::Error::from(io::ErrorKind::PermissionDenied).to_string()]
                );
            }
        }
        assert_eq!(output.modules.modules[0].imports.len(), 3);
    }
}

#[test]
fn exact_size_boundaries_and_embedded_sources_count_toward_total() {
    let fs = MemFs::new(&[("main.bnt", "import A\n"), ("A.bnt", " ")]);
    let output = load::load_with_limits(
        &entry("main.bnt", EntryForm::SingleFile),
        &[],
        &fs,
        &mut IdGen::new(),
        9,
        10,
    );
    assert!(output.diagnostics.is_empty());
    assert_eq!(output.modules.modules.len(), 2);
    let embedded = [StdlibModuleSource {
        path: &["TestPrelude"],
        prelude: true,
        unofficial: false,
        text: " ",
    }];
    let output = load::load_with_limits(
        &entry("main.bnt", EntryForm::SingleFile),
        &embedded,
        &fs,
        &mut IdGen::new(),
        9,
        10,
    );
    assert_eq!(codes(&output), [DiagCode::E0101]);
    assert_eq!(primary_text(&output, &output.diagnostics[0]), "A");
    assert_eq!(output.diagnostics[0].notes, [text::TOTAL_TOO_LARGE]);
    assert_eq!(
        output.modules.modules[1].name.dotted(),
        "Benitoite.TestPrelude"
    );
    assert_aligned(&output);
}

// 設定ファイルにも同じ上限を適用し、読めなかったときには番号を振らない。
#[test]
fn settings_sources_count_toward_source_limits() {
    let fs = MemFs::new(&[("main.bnt", " "), ("package.bnt", "  ")]);
    for (file_limit, total_limit, reason) in [
        (2, 3, None),
        (1, 3, Some(text::SOURCE_TOO_LARGE)),
        (2, 2, Some(text::TOTAL_TOO_LARGE)),
    ] {
        let output = load::load_with_limits(
            &entry("main.bnt", EntryForm::Project),
            &[],
            &fs,
            &mut IdGen::new(),
            file_limit,
            total_limit,
        );
        assert_aligned(&output);
        if let Some(reason) = reason {
            assert_eq!(codes(&output), [DiagCode::E0101]);
            assert!(output.diagnostics[0].primary.is_none());
            assert_eq!(output.diagnostics[0].notes, [reason]);
            assert_eq!(output.asts.len(), 1);
        } else {
            assert!(output.diagnostics.is_empty());
            assert_eq!(output.asts.len(), 2);
        }
    }
}

#[test]
fn root_settings_do_not_come_from_parent_directories() {
    let fs = MemFs::new(&[
        ("project/main.bnt", MAIN),
        ("package.bnt", "language \"99.0.0\"\n"),
    ]);
    let entry = EntrySpec {
        path: "/root/project/main.bnt".into(),
        display_name: "project/main.bnt".into(),
        root: "/root/project".into(),
        requested: "/root/project".into(),
        form: EntryForm::Project,
    };
    let output = load_program(&entry, STDLIB, &fs, &mut IdGen::new());
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    assert_aligned(&output);
    assert!(
        !output
            .modules
            .iter()
            .any(|module| module.kind == ModuleKind::Config)
    );
}

// 設定ファイルが入ってもソースとモジュールの番号・読み込みの順を保つ契約を守る。
#[test]
fn config_is_a_module_between_entry_and_prelude_and_uses_exact_name() {
    for config_name in ["package.bnt", "Package.bnt"] {
        let (output, _) =
            load_project_files(&[("main.bnt", MAIN), (config_name, "language \"0.0.14\"\n")]);
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        assert_aligned(&output);
        if config_name == "package.bnt" {
            assert_eq!(output.modules.modules[1].kind, ModuleKind::Config);
            assert_eq!(
                output.modules.modules[1].name,
                ModulePath(vec!["package.bnt".into()])
            );
            assert_eq!(output.sources.get(FileId(1)).unwrap().name(), "package.bnt");
            assert!(output.asts[1].decls.is_empty());
            assert_eq!(output.modules.modules[2].kind, ModuleKind::Prelude);
        } else {
            assert_eq!(output.modules.modules[1].kind, ModuleKind::Prelude);
        }
    }
}

#[test]
fn config_cannot_be_a_starting_file() {
    let fs = MemFs::new(&[("/root/package.bnt", "language \"0.0.14\"\n")]);
    let entry = EntrySpec {
        path: "/root/package.bnt".into(),
        display_name: "package.bnt".into(),
        root: "/root".into(),
        requested: "/root/package.bnt".into(),
        form: EntryForm::SingleFile,
    };
    let output = load_program(&entry, STDLIB, &fs, &mut IdGen::new());
    assert_eq!(codes(&output), vec![DiagCode::E0913]);
    assert!(output.diagnostics[0].primary.is_none());
    assert!(output.sources.iter().next().is_none());
}

// 構文上の文字列を受理するだけでは、設定の形・範囲と依存側の置き場所を検査できない。
#[test]
fn project_limits_reject_every_invalid_entry_and_dependency_value() {
    const DEPENDENCY: &str = "dependency Dep\npath \"dep\"\nend dependency\n";
    const PACKAGE: &str = "language \"0.0.14\"\npackage Sample\nend package\n";
    for (path, prefix) in [("package.bnt", ""), ("dep/package.bnt", PACKAGE)] {
        let opening = format!("//! 日本語\n{prefix}");
        let before = format!("{opening}limits\n");
        let check =
            |source: &str, code: DiagCode, offset: usize, primary: &str, first: Option<usize>| {
                let fs = MemFs::new(&[
                    ("main.bnt", DEPENDENCY),
                    ("dep/package.bnt", PACKAGE),
                    (path, source),
                ]);
                let output = load_program(
                    &entry("main.bnt", EntryForm::Project),
                    &[],
                    &fs,
                    &mut IdGen::new(),
                );
                assert_eq!(codes(&output), [code], "{path}: {source}");
                let diagnostic = &output.diagnostics[0];
                let span = diagnostic.primary.as_ref().unwrap().span;
                assert_eq!(output.sources.get(span.file).unwrap().name(), path);
                assert_eq!(span.start.0, u32::try_from(offset).unwrap());
                assert_eq!(primary_text(&output, diagnostic), primary);
                if let Some(offset) = first {
                    assert_eq!(diagnostic.secondary.len(), 1);
                    let first = diagnostic.secondary[0].span;
                    assert_eq!(first.file, span.file);
                    assert_eq!(first.start.0, u32::try_from(offset).unwrap());
                    assert_eq!(first.end.0, u32::try_from(offset + primary.len()).unwrap());
                } else {
                    assert!(diagnostic.secondary.is_empty());
                }
                assert_aligned(&output);
            };
        for (key, malformed, out_of_range, valid) in [
            ("proof-steps", "+1", "18446744073709551616", "1"),
            ("max-call-stack", "1", "18014398509481984KiB", "1KiB"),
            ("wasm-memory", "1mib", "1048575", "1MiB"),
            ("wasm-fuel", "1.0", "18446744073709551616", "1"),
            ("wasm-transfer", "1 MB", "4294967297", "4GiB"),
        ] {
            let forbidden = !prefix.is_empty() && key != "proof-steps";
            for value in if forbidden {
                [valid, malformed, out_of_range]
            } else {
                [malformed, out_of_range, "0"]
            } {
                let literal = format!("\"{value}\"");
                let source = format!("{before}{key} {literal}\nend limits\n");
                if forbidden {
                    check(&source, DiagCode::E0931, before.len(), key, None);
                } else {
                    check(
                        &source,
                        DiagCode::E0930,
                        before.len() + key.len() + 1,
                        &literal,
                        None,
                    );
                }
            }
            let first_line = format!("{before}{key} \"{valid}\"\n");
            check(
                &format!("{first_line}{key} \"{valid}\"\nend limits\n"),
                DiagCode::E0902,
                first_line.len(),
                key,
                Some(before.len()),
            );
        }
        let first_block = format!("{before}proof-steps \"0\"\nend limits\n");
        check(
            &format!("{first_block}limits\nend limits\n"),
            DiagCode::E0902,
            first_block.len(),
            "limits",
            Some(opening.len()),
        );
        for (written, token, offset) in [(" 50", "50", 1), (" \"${1}\"", "\"${", 1), ("", "\n", 0)]
        {
            let key = format!("{before}proof-steps");
            check(
                &format!("{key}{written}\nwasm-fuel \"0\"\nend limits\n"),
                DiagCode::E0201,
                key.len() + offset,
                token,
                None,
            );
        }
    }
}

// 不在だけが省略できる。完全一致する項目が読めないときは設定の読み込みの誤りになる。
#[test]
fn unreadable_package_settings_are_not_treated_as_missing() {
    for (config, main, expected) in [
        ("package.bnt", MAIN, DiagCode::E0101),
        (
            "dep/package.bnt",
            "dependency Dep\npath \"dep\"\nend dependency\n",
            DiagCode::E0916,
        ),
    ] {
        for directory in [true, false] {
            let mut fs = MemFs::new(&[("main.bnt", main)]);
            if directory {
                fs.add_file(format!("{config}/child"), Vec::new());
            } else {
                fs.add_link(config, "missing.bnt");
            }
            let output = load_program(
                &entry("main.bnt", EntryForm::Project),
                &[],
                &fs,
                &mut IdGen::new(),
            );
            assert_eq!(codes(&output), [expected], "{config}, {directory}");
            assert_eq!(output.sources.iter().count(), 1);
            assert_aligned(&output);
        }
    }
}

// 上限の誤りで既存の依存ハッシュ照合を省くと、異なる失敗の原因が隠れる。
#[test]
fn invalid_dependency_limit_does_not_mask_a_hash_mismatch() {
    let main = format!(
        "dependency Dep\npath \"dep\"\nhash \"sha256:{}\"\nend dependency\n",
        "0".repeat(64),
    );
    let fs = MemFs::new(&[
        ("main.bnt", &main),
        (
            "dep/package.bnt",
            "language \"0.0.14\"\npackage Sample\nend package\nlimits\nproof-steps \"0\"\nend limits\n",
        ),
    ]);
    let output = load_program(
        &entry("main.bnt", EntryForm::Project),
        &[],
        &fs,
        &mut IdGen::new(),
    );
    assert_eq!(codes(&output), [DiagCode::E0919, DiagCode::E0930]);
    assert_eq!(primary_text(&output, &output.diagnostics[1]), "\"0\"");
    assert_aligned(&output);
}

// 関門: 設定を import の有無によらず先に読み、異なる依存のモジュールと ID の対応を守る。
// ゴールデンの出力からは読む順とソース表の対応を観察できない。
#[test]
fn dependency_configs_precede_prelude_and_imported_modules() {
    let fs = MemFs::new(&[
        ("main.bnt", "import One.Slug\nimport Two.Slug as Second\n"),
        (
            "package.bnt",
            "dependency One\n  path \"/library\"\nend dependency\ndependency Two\n  path \"../second\"\nend dependency\ndependency Unused\n  path \"/unused\"\nend dependency\nlimits\nproof-steps \"00018446744073709551615\"\nmax-call-stack \"0001KiB\"\nwasm-memory \"1048576\"\nwasm-fuel \"1\"\nwasm-transfer \"4GiB\"\nend limits\n",
        ),
        (
            "/library/package.bnt",
            "language \"0.0.14\"\npackage Textkit\nend package\nlimits\nproof-steps \"25000\"\nend limits\n",
        ),
        ("/library/Slug.bnt", "import Internal.Helper\n"),
        ("/library/Internal/Helper.bnt", ""),
        (
            "/second/package.bnt",
            "language \"0.0.14\"\npackage Textkit\nend package\nlimits\nend limits\n",
        ),
        ("/second/Slug.bnt", "import Internal.Helper\n"),
        ("/second/Internal/Helper.bnt", ""),
        (
            "/unused/package.bnt",
            "language \"0.0.14\"\npackage Unused\nend package\n",
        ),
        ("/unused/Unread.bnt", "this is deliberately not a module"),
    ]);
    let output = load(&fs, "project/main.bnt", EntryForm::Project);
    assert!(output.diagnostics.is_empty(), "{:#?}", output.diagnostics);
    assert_aligned(&output);
    let names: Vec<_> = output
        .modules
        .iter()
        .take(5)
        .map(|module| module.name.dotted())
        .collect();
    assert_eq!(
        names,
        [
            "",
            "package.bnt",
            "One.package.bnt",
            "Two.package.bnt",
            "Unused.package.bnt"
        ]
    );
    let entry_limits = &output.limits.entry;
    assert_eq!(entry_limits.proof_steps.unwrap().get(), u64::MAX);
    assert_eq!(entry_limits.wasm_fuel.unwrap().get(), 1);
    for (size, text, bytes) in [
        (&entry_limits.max_call_stack, "0001KiB", 1024),
        (&entry_limits.wasm_memory, "1048576", 1_048_576),
        (&entry_limits.wasm_transfer, "4GiB", 4_294_967_296),
    ] {
        let size = size.as_ref().unwrap();
        assert_eq!((size.text.as_str(), size.bytes.get()), (text, bytes));
    }
    assert_eq!(output.limits.dependencies.len(), 3);
    assert_eq!(output.limits.dependency_owners.len(), 4);
    for (alias, proof_steps) in [("One", Some(25_000)), ("Two", None), ("Unused", None)] {
        let config = output
            .modules
            .find(&ModulePath(vec![alias.into(), "package.bnt".into()]))
            .unwrap();
        assert_eq!(config.kind, ModuleKind::PackageConfig);
        assert_eq!(
            output.limits.dependencies.get(&config.id),
            Some(&settings::LimitOverrides {
                proof_steps: proof_steps.map(|steps| std::num::NonZeroU64::new(steps).unwrap()),
                ..settings::LimitOverrides::default()
            })
        );
    }
    for alias in ["One", "Two"] {
        let owner = output
            .modules
            .find(&ModulePath(vec![alias.into(), "package.bnt".into()]))
            .unwrap()
            .id;
        let slug = output
            .modules
            .find(&module_path(&format!("{alias}.Slug")))
            .unwrap();
        let helper = output
            .modules
            .find(&module_path(&format!("{alias}.Internal.Helper")))
            .unwrap();
        assert_eq!(slug.kind, ModuleKind::Package);
        assert_eq!(slug.imports[0].target, Some(helper.id));
        for module in [slug, helper] {
            assert_eq!(
                output.limits.dependency_owners.get(&module.id),
                Some(&owner)
            );
        }
    }
    assert_ne!(
        output.modules.find(&module_path("One.Slug")).unwrap().id,
        output.modules.find(&module_path("Two.Slug")).unwrap().id
    );
    assert!(output.modules.find(&module_path("Unused.Unread")).is_none());
    assert_eq!(
        output.sources.get(FileId(3)).unwrap().name(),
        "project/../second/package.bnt"
    );
}

// 関門: パッケージのルートディレクトリを境界とするリンクの検査と入口の取り込み禁止を守る。
// ファイルシステムのリンクだけを差し替え、本物の読み込みの段の診断を調べる。
#[test]
fn package_imports_keep_their_canonical_root_and_reject_the_entry() {
    // 入口自身は根のリンクから拒否する。依存から入口を指すリンクは根の境界で先に拒否する。
    for (package_link, target, expected) in [
        (true, "/outside/Target.bnt", DiagCode::E0319),
        (true, "/root/main.bnt", DiagCode::E0319),
        (false, "/root/main.bnt", DiagCode::E0320),
    ] {
        let main = if package_link {
            "dependency Lib\n  path \"deps/library\"\nend dependency\nimport Lib.Linked\n"
        } else {
            "import Linked\n"
        };
        let mut fs = MemFs::new(&[
            ("main.bnt", main),
            (
                "deps/library/package.bnt",
                "language \"0.0.14\"\npackage Library\nend package\n",
            ),
            ("/outside/Target.bnt", ""),
        ]);
        fs.add_link(
            if package_link {
                "deps/library/Linked.bnt"
            } else {
                "Linked.bnt"
            },
            target,
        );
        let output = load(&fs, "main.bnt", EntryForm::Project);
        assert_eq!(codes(&output), vec![expected]);
        assert_eq!(
            primary_text(&output, &output.diagnostics[0]),
            if package_link { "Lib.Linked" } else { "Linked" }
        );
        if package_link {
            assert!(output.diagnostics[0].message.contains("package root"));
        }
    }
}

// 関門: モジュール探索のルートディレクトリ外の依存と入口側のリンクが同じファイルを指すとき、依存として取り込む。
// 入口側のモジュールとして読む場合の境界検査を先に当てる退行を、読み込みの公開の結果で捕まえる。
#[test]
fn root_link_to_the_dependency_imports_the_package() {
    let mut fs = MemFs::new(&[
        (
            "main.bnt",
            "dependency Textkit\n  path \"../library\"\nend dependency\nimport Textkit.Slug\n",
        ),
        (
            "/library/package.bnt",
            "language \"0.0.14\"\npackage Textkit\nend package\n",
        ),
        ("/library/Slug.bnt", ""),
    ]);
    fs.add_link("Textkit", "/library");
    let output = load(&fs, "main.bnt", EntryForm::Project);
    assert!(output.diagnostics.is_empty(), "{:#?}", output.diagnostics);
    assert_eq!(
        output
            .modules
            .find(&module_path("Textkit.Slug"))
            .unwrap()
            .kind,
        ModuleKind::Package
    );
    assert_aligned(&output);
}

// 関門: 正規化した依存の根の重なりを、import の有無によらず拒否する。
// 同じファイルが別名ごとに読まれる退行を、読み込みの境界で捕まえる。
// spec: 01-03 Importing dependency packages
#[test]
fn overlapping_dependency_roots_are_rejected_before_imports() {
    for (first, second) in [
        ("/libs", "/libs"),
        ("/libs", "/libs/Nested"),
        ("/libs/Nested", "/libs"),
        ("/libs", "Linked"),
    ] {
        let main = format!(
            "dependency One\npath \"{first}\"\nend dependency\ndependency Two\npath \"{second}\"\nend dependency\nimport Two.Value\n"
        );
        let mut fs = MemFs::new(&[
            ("main.bnt", &main),
            (
                "/libs/package.bnt",
                "language \"0.0.14\"\npackage Libs\nend package\n",
            ),
            (
                "/libs/Nested/package.bnt",
                "language \"0.0.14\"\npackage Nested\nend package\n",
            ),
            ("/libs/Value.bnt", ""),
            ("/libs/Nested/Value.bnt", ""),
        ]);
        fs.add_link("Linked", "/libs");
        let output = load(&fs, "main.bnt", EntryForm::Project);
        assert_eq!(codes(&output), [DiagCode::E0922], "{main}");
        assert_eq!(
            primary_text(&output, &output.diagnostics[0]),
            format!("\"{second}\"")
        );
        assert_eq!(output.diagnostics[0].secondary.len(), 1);
        assert!(output.modules.find(&module_path("Two.Value")).is_none());
        assert_aligned(&output);
    }
}

// 関門: 根のリンクを通す診断でも、import に書ける候補にだけ編集を付ける。
// パスの構文の検査では届かない、正規化後の名前の提案を読み込みで確かめる。
// spec: 01-03 Importing dependency packages
#[test]
fn dependency_import_edits_only_use_valid_module_names() {
    for (tail, expected) in [
        ("Value.bnt", Some("Tk.Value")),
        ("impl/x.bnt", None),
        ("Bad-Name.bnt", None),
    ] {
        let mut fs = MemFs::new(&[
            (
                "main.bnt",
                "dependency Tk\npath \"/library\"\nend dependency\nimport Linked as Local\n",
            ),
            (
                "/library/package.bnt",
                "language \"0.0.14\"\npackage Library\nend package\n",
            ),
        ]);
        fs.add_file(format!("/library/{tail}"), vec![]);
        fs.add_link("Linked.bnt", format!("/library/{tail}"));
        let output = load(&fs, "main.bnt", EntryForm::Project);
        assert_eq!(codes(&output), [DiagCode::E0921]);
        let diag = &output.diagnostics[0];
        assert_eq!(diag.notes, ["package: `Library`"]);
        let edits: Vec<_> = diag.helps.iter().flat_map(|help| &help.edits).collect();
        assert_eq!(diag.helps.len(), usize::from(expected.is_some()));
        assert_eq!(edits.len(), usize::from(expected.is_some()));
        if let Some(expected) = expected {
            assert_eq!(edits[0].replacement, expected);
            assert_eq!(edits[0].span, diag.primary.as_ref().unwrap().span);
            assert_eq!(primary_text(&output, diag), "Linked");
        }
    }
}

// 関門: 二か所の依存の記述は E0911 だけで報告し、片方を消すと消える E0922 を重ねない。
// 二つの別名を使うため、別名の重複を飛ばす処理では通らない。
// spec: 01-03 Dependency declarations and `package.bnt`
#[test]
fn duplicate_dependency_locations_do_not_also_report_root_overlap() {
    for (main, config, duplicated, loaded_alias, skipped_alias) in [
        (
            "dependency One\npath \"deps/lib\"\nend dependency\nimport One.Value\n",
            "dependency Two\npath \"deps/lib\"\nend dependency\n",
            "dependency",
            "One",
            Some("Two"),
        ),
        (
            "language \"0.0.14\"\nimport Two.Value\n",
            "language \"0.0.14\"\ndependency Two\npath \"deps/lib\"\nend dependency\n",
            "language",
            "Two",
            None,
        ),
    ] {
        let fs = MemFs::new(&[
            ("main.bnt", main),
            ("package.bnt", config),
            (
                "deps/lib/package.bnt",
                "language \"0.0.14\"\npackage Library\nend package\n",
            ),
            ("deps/lib/Value.bnt", ""),
        ]);
        let output = load(&fs, "main.bnt", EntryForm::Project);
        assert_eq!(codes(&output), [DiagCode::E0911]);
        assert_eq!(primary_text(&output, &output.diagnostics[0]), duplicated);
        assert!(
            output
                .modules
                .find(&module_path(&format!("{loaded_alias}.Value")))
                .is_some()
        );
        if let Some(alias) = skipped_alias {
            assert!(
                output
                    .modules
                    .find(&ModulePath(vec![alias.into(), "package.bnt".into()]))
                    .is_none()
            );
        }
        assert_aligned(&output);
    }
}

#[test]
fn die_internal_dependencies_keep_source_spans_and_participate_in_cycles() {
    use crate::syntax::{lexer, newline, parser::parse};
    // prelude から Trait への辺はないため、明示 import で検査対象を読む。
    // Trait の AST から抽出した内部依存の自己循環も落とさない。
    let source = format!("import Benitoite.Trait\n{MAIN}");
    let (mut load, mut ids) = load_files(&[("main.bnt", &source)]);
    let trait_module = load
        .modules
        .iter()
        .find(|m| m.name.dotted() == "Benitoite.Trait")
        .unwrap()
        .id;
    let source =
        "function hidden() -> Integer\n try Option.Some(1) or die(\"context\")\nend function\n";
    let file = FileId(trait_module.0);
    let lexed = lexer::lex(file, source.as_bytes());
    let parsed = parse(
        file,
        SourceKind::User,
        source.as_bytes(),
        newline::resolve_newlines(lexed.tokens),
        lexed.comments,
        lexed.pending,
        &mut ids,
    );
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let requests = super::internal::requested(&parsed.module);
    assert_eq!(
        requests
            .iter()
            .map(|(path, _)| path.dotted())
            .collect::<Vec<_>>(),
        ["Benitoite.Trait", "Benitoite.IO.Process"]
    );
    let try_start = u32::try_from(source.find("try").unwrap()).unwrap();
    assert!(
        requests
            .iter()
            .all(|(_, span)| span.file == file && span.start == BytePos(try_start))
    );
    let span = requests[0].1;
    load.modules.modules[trait_module.0 as usize]
        .internal_dependencies
        .push(InternalDependency {
            target: trait_module,
            span,
        });
    let diags = super::cycle::detect(&load.modules, &load.asts);
    assert_eq!(diags.len(), 1, "{diags:?}");
    assert_eq!(diags[0].code, Some(DiagCode::E0322));
    assert_eq!(diags[0].primary.as_ref().unwrap().span, span);
    assert!(
        diags[0]
            .notes
            .iter()
            .any(|n| n.contains("Benitoite.Trait -> Benitoite.Trait"))
    );
    assert!(
        load.asts
            .iter()
            .all(|ast| ast.imports.iter().all(|i| i.span != span))
    );
}
