//! 実装メソッドの上限を、型検査の束縛と表層の交換で照合する（設計書 07-04「Exchange format versions」）。

use super::{exchange, program};
use benitoite_core::pipeline::{self, CheckOptions};
use benitoite_core::proof::query::LimitSource;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

// 実入口のフィクスチャと全件比較のゴールデンが同じ入力を検査することを確かめる
// （設計書 07-03「Golden tests」）。どちらか片方だけの変更を検出する。
#[test]
fn method_proof_steps_golden_copies_match_fixtures() -> std::io::Result<()> {
    const FIXTURES: &str = "tests/fixtures/method-proof-steps";
    const GOLDEN: &str = "testdata/types";
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixtures = root.join(FIXTURES);
    let golden = root.join(GOLDEN);
    for path in [
        "method-proof-steps-owned.bnt",
        "method-proof-steps-owned.mode",
        "method-proof-steps-owned.exit",
        "method-proof-steps-project.mode",
        "method-proof-steps-project.exit",
        "method-proof-steps-project/main.bnt",
        "method-proof-steps-project/package.bnt",
        "method-proof-steps-project/dep/Lib.bnt",
        "method-proof-steps-project/dep/package.bnt",
        "method-proof-steps-duplicate.bnt",
        "method-proof-steps-duplicate.mode",
        "method-proof-steps-duplicate.exit",
        "method-proof-steps-zero.bnt",
        "method-proof-steps-zero.mode",
        "method-proof-steps-zero.exit",
        "trait-proof-steps.bnt",
        "trait-proof-steps.mode",
        "trait-proof-steps.exit",
    ] {
        assert!(
            fs::read(fixtures.join(path))? == fs::read(golden.join(path))?,
            "{path}"
        );
    }
    for name in [
        "method-proof-steps-duplicate",
        "method-proof-steps-zero",
        "trait-proof-steps",
    ] {
        let path = format!("{name}.diag.json");
        let original = fs::read_to_string(fixtures.join(&path))?;
        // 主位置・副位置・修正案の file だけを写し先へ置き換える。
        let source = format!(r#""file":"{FIXTURES}/{name}.bnt""#);
        let target = format!(r#""file":"{GOLDEN}/{name}.bnt""#);
        assert!(original.contains(&source), "{path}: missing fixture source");
        let expected = original.replace(&source, &target);
        assert!(
            fs::read(golden.join(&path))? == expected.as_bytes(),
            "{path}"
        );
    }
    Ok(())
}

#[test]
fn method_proof_steps_exchange_preserves_the_owning_body() {
    check_export(
        "method-proof-steps-owned.bnt",
        BTreeMap::from([
            (("root", "Measure[Unit].measure"), (9_000, "function")),
            (("root", "Measure[String].measure"), (100_000, "default")),
            (("root", "main"), (100_000, "default")),
        ]),
    );
}

#[test]
fn method_proof_steps_exchange_preserves_the_dependency_body() {
    check_export(
        "method-proof-steps-project",
        BTreeMap::from([
            (("root", "Measure[Unit].measure"), (17_000, "entryPackage")),
            (("root", "main"), (17_000, "entryPackage")),
            (("root", "probe"), (17_000, "entryPackage")),
            (
                ("package:Dep", "Measure[Unit].measure"),
                (9_000, "function"),
            ),
            (
                ("package:Dep", "Dep.Lib.probe"),
                (1_000, "dependencyPackage"),
            ),
        ]),
    );
}

fn check_export(entry: &str, mut expected: BTreeMap<(&str, &str), (u64, &str)>) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/method-proof-steps");
    let stdlib = exchange::complete_stdlib().unwrap();
    // 名前だけでは同名の実装を区別できない。単体は対象の型、project は所属と対象の型を照合する。
    let checked = benitoite_cli::cli::filesystem::check_path(
        &root.join(entry),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    )
    .unwrap();
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let p = checked.program.unwrap();
    let core = pipeline::desugar_checked(&p).unwrap();
    let (input, coverage) = program::typed_input("local", entry, &p, &core).unwrap();
    let (parts, _) = program::catalog_parts(&p, &core, &stdlib, input, coverage).unwrap();
    let impls = parts.corpus["impls"].as_array().unwrap();
    let (mut methods, mut supers) = (0, 0);
    for row in parts.corpus["definitions"].as_array().unwrap() {
        let inside = row["scope"].get("inScope").expect("in-scope definition");
        let surface = &inside["surface"];
        let effective = surface
            .get("effectiveProofSteps")
            .expect("effectiveProofSteps");
        let explicit = surface["header"]
            .get("proofSteps")
            .expect("header.proofSteps");
        let owner = surface["package"].as_str().unwrap();
        let (name, key) = row["name"].as_str().unwrap().rsplit_once(" (").unwrap();
        let key = key.strip_suffix(')').unwrap();
        assert_eq!(
            inside["core"]["header"].get("proofSteps"),
            Some(&Value::Null)
        );
        let nullable_key = |name| {
            let value = surface.get(name).expect("body key field");
            if value.is_null() {
                None
            } else {
                Some(value.as_str().expect("body key string"))
            }
        };
        let is_body = match (nullable_key("implementation"), nullable_key("method")) {
            (Some(implementation), Some(method_key)) => {
                let signatures: Vec<_> = impls
                    .iter()
                    .filter(|i| i["name"] == implementation)
                    .collect();
                let [signature] = signatures.as_slice() else {
                    panic!("{row}");
                };
                let target = signature["target"]["base"]["name"].as_str().unwrap();
                assert_eq!(name, format!("Measure[{target}].measure"));
                let classes: Vec<_> = parts.corpus["classes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|class| class["name"] == signature["cls"])
                    .collect();
                let [class] = classes.as_slice() else {
                    panic!("{signature}");
                };
                let [method] = class["methods"].as_array().unwrap().as_slice() else {
                    panic!("{class}");
                };
                assert_eq!(method["name"], method_key, "{row}");
                assert_eq!(method["header"].get("proofSteps"), Some(&Value::Null));
                methods += 1;
                true
            }
            (Some(implementation), None) => {
                assert_eq!(key, implementation);
                assert_eq!((explicit, effective), (&Value::Null, &Value::Null));
                supers += 1;
                false
            }
            (None, None) => true,
            (None, Some(_)) => panic!("method without implementation: {row}"),
        };
        if is_body {
            let case = expected
                .keys()
                .find(|&&(package, symbol)| (package, symbol) == (owner, name))
                .copied()
                .expect("unexpected body");
            let (value, source) = expected.remove(&case).unwrap();
            assert_eq!(effective, &json!(value), "{entry} {owner} {name}");
            let binding = core
                .defs
                .iter()
                .chain(core.impls.iter().flat_map(|i| &i.methods))
                .find(|d| format!("fn:{}", d.binding.0) == key)
                .expect("checked body")
                .binding;
            let selected = p.types.selected_body_proof_steps(binding).unwrap();
            assert_eq!(selected.value, value);
            let attribute = p.types.proof_steps.get(binding);
            let expected_source = match source {
                "function" => {
                    assert_eq!(explicit, &json!(value), "{entry} {owner} {name}");
                    let attr = attribute.expect("method attribute");
                    assert_eq!(attr.value, value);
                    let file = checked.sources.get(attr.span.file).unwrap();
                    let start = usize::try_from(attr.span.start.0).unwrap();
                    let end = usize::try_from(attr.span.end.0).unwrap();
                    assert_eq!(&file.text()[start..end], b"9000");
                    assert!(file.name().ends_with(if owner == "root" {
                        entry
                    } else {
                        "dep/Lib.bnt"
                    }));
                    LimitSource::Function(attr.span)
                }
                "default" => LimitSource::Default,
                "entryPackage" => LimitSource::EntryPackage,
                "dependencyPackage" => LimitSource::DependencyPackage,
                _ => panic!("unexpected limit source: {source}"),
            };
            if source != "function" {
                assert_eq!(explicit, &Value::Null, "{row}");
                assert!(attribute.is_none(), "{row}");
            }
            assert_eq!(selected.source, expected_source, "{row}");
        }
    }
    assert!(expected.is_empty(), "{entry}: {expected:?}");
    assert_eq!((methods, supers), (2, 2));
}

// 比較の書き出しでも、Rust の先頭の診断を証拠として残す。Lean 向けの本体は作らない
// （設計書 07-04「Connecting to full comparison including interval analysis」）。
#[test]
fn method_proof_steps_export_retains_the_rust_rejection() {
    let fixture = "tests/fixtures/method-proof-steps";
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
    for name in [
        "trait-proof-steps",
        "method-proof-steps-duplicate",
        "method-proof-steps-zero",
    ] {
        let source = format!("{fixture}/{name}.bnt");
        let expected: Value =
            serde_json::from_slice(&std::fs::read(root.join(format!("{name}.diag.json"))).unwrap())
                .unwrap();
        let checked = benitoite_cli::cli::filesystem::check_path(
            &root.join(format!("{name}.bnt")),
            CheckOptions {
                require_main: true,
                deny_warnings: false,
            },
        )
        .unwrap();
        let mut coverage = Vec::new();
        let row = super::export("local", &source, checked, None, &mut coverage);
        let code = expected["code"].as_str().unwrap();
        let primary = &expected["primary"];
        assert_eq!(primary["file"], source);
        assert_eq!(row["excluded"], json!([format!("Some({code})")]));
        assert_eq!(
            row["rustDiagnostic"],
            json!({
                "code":code, "location":{"source":source, "start":primary["start"]["offset"],
                "end":primary["end"]["offset"], "path":null, "index":null}
            })
        );
        assert_eq!(row["definitions"], json!([]));
        assert!(coverage.is_empty());
    }
}
